//! The engine: loads a cooked bundle, runs the winit event loop,
//! animates and moves the lion, follows it with a proper 2D camera, and
//! walks the run through the boot chain, title card, menu and level
//! switch.
//!
//! This is the engine's library root. It declares every engine module
//! (`pub mod`), holds the run frame — `Args`, `App`, `World`, `Game`
//! and the `RunState` table — and exposes `run()`, the entry sequence
//! the binary calls: logger first, then `Args::parse()`, then the run.
//! The binary (`main.rs`) is the launcher and holds nothing else.
//!
//! Debug keys: arrows/A/D walk; G toggles the ground-polyline overlay;
//! R resets the lion; +/- change zoom; M hushes or restores the level's
//! tune; Esc quits.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use clap::Parser;
use ll_cook::manifest::{BakedLayer, Manifest, PlacedObject, StateTimeline, FILM_LEVEL_END};
use ll_format::is;
use ll_render::{
    Camera, FrameUnavailable, Lens, Renderer, Sprite, SpriteMode, TexId, WindowBinding,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowAttributes, WindowId};

pub mod assets;
pub mod combat;
pub mod config;
pub mod entities;
pub mod creatures;
pub mod gadgets;
pub mod inputs;
pub mod films;
pub mod follow;
pub mod items;
pub mod keymap;
pub mod level_build;
pub mod levels;
pub mod lion;
pub mod mechanics;
pub mod menu;
pub mod playback;
pub mod powerups;
pub mod present;
pub mod rows;
pub mod sound;
pub mod terrain;
pub mod thrown;
pub mod view;

use assets::LevelAssets;
use combat::{FightKit, load_fight, start_fight, step_fight};
use config::{Audio, Launch};
use creatures::{Creature, Phase};
use entities::{
    BALLOON_ENERGY, Balloon, Crown, SurpriseBox, WindUp, chisel_pass,
    level_balloons, level_chisel, level_crowns, level_surprises, load_wind_ups, start_chisel,
    start_wind,
};
use gadgets::Gadget;
use inputs::Script;
use items::{Inventory, ItemKind, WorldItem};
use keymap::{KeyAction, KeyMap};
use follow::FollowCam;
use lion::{
    Action, ChiselZone, ClimbZone, Facing, FightSpec, Lion,
    StepInput,
    Water, LION_CONTACT_DAMAGE, MAX_WATER_BOXES, PHYS_DT,
};
use level_build::{
    Owner, actors, level_falls, level_gadgets, level_walls, level_water, object_animator,
    ownership, palm_platforms,
};
use mechanics::{Boulder, Supply, Waterfall, body_push, solid_word};
use powerups::{Draw, Effect, Powers};
use present::{
    actor_sprite, build_water_tracks, column_sprites, death_screen_sprites, hud_sprites,
    left_behind_sprite, lion_sprite, object_sprite, object_state_sprite, plane_object_sprite,
    sheet_frame, shown_state_sprite, swimmer_sprites, deflation_way_in_seconds,
};
use playback::Animator;
use rows::Tempo;
use terrain::Terrain;
use thrown::{FLIGHT_GUARD, THROW_ARM, ThrowRecord, Thrown};
use view::{cam_view, frame_for, whole_level};

#[derive(Clone, Parser)]
#[command(name = "ll-game", about = "Lew Leon engine — ZARIA.01 vertical slice")]
pub struct Args {
    /// Cooked level bundle directory, raw: a bundle registered or
    /// not (the harness's door). The one level this game used to
    /// default to lives in the catalog now — `--level` picks a slug
    /// from `assets_cooked/levels.ron`, and silence takes that
    /// file's own default (`levels`). An `--assets` given here wins
    /// over both.
    #[arg(long)]
    assets: Option<PathBuf>,
    /// Which registered level to run: a slug from
    /// `assets_cooked/levels.ron`. Unknown slugs are refused with
    /// the names the catalog does have.
    #[arg(long, value_name = "SLUG")]
    level: Option<String>,
    /// The game's own source-data directory, where the boot screens
    /// (`LOGO.IS`, `INTRO_P.IS`, `PRAWA.IS` — `menu::chain`) stand
    /// as raw films: they belong to the GAME, not to a level bundle,
    /// so the cook never carried them. The name mirrors `ll-cook`'s
    /// own `--data`. It is the one place the launch reads the
    /// originals directly — `data/` is a gitignored local copy of the
    /// game (docs/provenance.md has their hashes), so on a machine
    /// without one, aim this at its `LEO/` directory or run with no
    /// boot screens: `--data` pointed at an empty directory runs the
    /// launch with no boot screens.
    #[arg(long, value_name = "DIR", default_value = "data", hide = true)]
    data: PathBuf,
    /// Key-map file (RON): rebinds the game's key actions by name —
    /// the actions and their shipped defaults are the data table in
    /// `keymap`, and an action the file does not name keeps its
    /// default binding. (P4: the key map is data, and this file is
    /// the door; more launch configuration arrives through the same
    /// one.)
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,
    /// Exit after this many FRAMES shown (automated verification). The
    /// frame loop is driven by the window, so this is a wall-clock
    /// bound: what it runs is a scenario's worth of physics, give or
    /// take a frame. `--steps` is the one that pins the simulation.
    #[arg(long)]
    frames: Option<u64>,
    /// Exit after exactly this many physics steps of the fixed 120 Hz
    /// step. With `--script` (whose keys are read per step) that makes
    /// a scenario and its `--shot` reproducible to the frame: what the
    /// picture shows at step N is the same in every run.
    #[arg(long)]
    steps: Option<u64>,
    /// Initial zoom: screen pixels per world pixel. The default is
    /// `config::DEFAULT_ZOOM`; the config file's `zoom` sits between
    /// the two — a flag always wins (see `config::Launch`).
    #[arg(long)]
    zoom: Option<f32>,
    /// Start with the ground overlay visible.
    #[arg(long)]
    ground: bool,
    /// Skip the background layers (plan*/backdrop) entirely — a test
    /// aid for checking placements, collision and the ground line
    /// without anything painted behind them. `B` toggles it live.
    #[arg(long)]
    no_bg: bool,
    /// Debug: synthesize walking right (no keyboard needed).
    #[arg(long, hide = true)]
    auto_walk: bool,
    /// Scripted input scenario for reproducible live tests (no
    /// keyboard): comma-separated steps `w<a>`/`a<a>`/`i<a>` (walk
    /// right/left/idle for <a> seconds) and `j<a>` (jump, key held
    /// <a>). Example — ride the opening catapult to the ladder:
    /// --script "w0.4,i0.2,j0.55,i2.5,w1.5". The run exits when
    /// the scenario plus a 2 s settle is done; combine with --shot
    /// to save the final frame.
    #[arg(long, value_name = "DSL")]
    script: Option<String>,
    /// Start the lion at this world position (feet at y) instead of
    /// the level spawn — scenario tests can begin at the interesting
    /// spot instead of replaying the whole opening chain. Combine
    /// with --script/--shot.
    #[arg(long, value_name = "X,Y", value_parser = parse_xy)]
    spawn: Option<(i32, i32)>,
    /// Test aid: start the level holding these things (`stick`,
    /// `pickaxe`, `machete`, `packa`, `coconut`, comma separated). A
    /// mechanism the level only reaches after a long walk still has to be
    /// verifiable from one command, like every other scenario here.
    #[arg(long, value_name = "ITEM", value_parser = parse_item, value_delimiter = ',', hide = true)]
    give: Vec<ItemKind>,
    /// Test aid: what the level's question-mark boxes hand over, named
    /// instead of drawn. A box otherwise draws at random from the
    /// effects this level can honour (`powerups::Effect::pool`), so a
    /// scenario that checks one of them asks for it by name here.
    #[arg(long, value_name = "EFFECT", value_parser = Effect::parse, hide = true)]
    power: Option<Effect>,
    /// Test aid: start the level under this effect instead of waiting
    /// for a box to hand it over. What an effect DOES has to be
    /// verifiable from one command like every other scenario here, and
    /// a box's draw is not a reproducible way to get one.
    #[arg(long, value_name = "EFFECT", value_parser = Effect::parse, hide = true)]
    under: Option<Effect>,
    /// Test aid: fix the order the question-mark boxes draw in. The
    /// draw is a seeded sequence, so a run of boxes is reproducible
    /// from the command line like every other scenario here.
    #[arg(long, value_name = "SEED", hide = true)]
    seed: Option<u64>,
    /// Test aid: start the level with this much life (0…100). The
    /// level's own number is its `manifest.gameplay` — every shipped
    /// level says the full 100 the original lands at level start; a
    /// balloon only answers below full, and so does the head in the
    /// interface, so the number has to be reachable from one command
    /// like every other scenario here.
    #[arg(long, value_name = "ENERGY", hide = true)]
    energy: Option<f32>,
    /// Test aid: start the level with this many of the lives the
    /// interface counts (the shipped count is the level's, 5), so
    /// the LAST life and the frame that follows it (P5: the main
    /// menu) are a scenario and not an errand through the level.
    /// A count past the shipped maximum (9) is taken as given; past
    /// it the level's extra-life rewards simply buy nothing, which
    /// is that law, not this flag's.
    #[arg(long, value_name = "LIVES", hide = true)]
    lives: Option<u32>,
    /// Test aid: frame the game with its title film even for a
    /// `--script`/`--steps` run, so the opening can be walked from
    /// one command without a player at the keys.
    #[arg(long, hide = true)]
    films_always: bool,
    /// Test aid: how fast the water of a running fall runs down its
    /// column, px/s — game feel is judged in the window, so it is
    /// settable from the command line. The level's own number is its
    /// `manifest.gameplay` (cooked at the art's own pattern,
    /// `mechanics::COLUMN_SPEED_PX_PER_S`); this asks for one run.
    #[arg(long, value_name = "PX_PER_S", hide = true)]
    water_speed: Option<f32>,
    /// Test aid: start with every waterfall of the level already closed,
    /// which is the state the three boulders reach once all three
    /// stations have been worked. The lake's supply is then cut on the
    /// first tick and whatever the level placed inside its water — the
    /// two `RYBA`, the `PAJAK` at the foot of the falls — comes out of
    /// it, so that part of the level is a scenario and not an errand.
    /// The level can say so itself (`manifest.gameplay.dry_falls`);
    /// this asks for one run, and `--dry-falls false` declines a
    /// level that did say it.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "true")]
    dry_falls: Option<bool>,
    /// Test aid: start the level with its ladders and ropes already let
    /// down — the state the level's own trigger reaches (the fling onto
    /// the opening ladder, a jump to a hanging rope). Climbing a rung has
    /// to be checkable from one command like every other part of this
    /// level, and on ZARIA.01 the route to the first rung runs through
    /// the catapult. The level can say so itself
    /// (`manifest.gameplay.climbs_down`); this asks for one run, and
    /// `--climbs-down false` declines a level that did say it.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "true")]
    climbs_down: Option<bool>,
    /// The game's difficulty word, set. The original doubles every
    /// question-mark box's authored `count=` when it is set
    /// (`0x3e64e: mov eax,ds:0xa9ab4; test eax,eax; 0x3e657: add
    /// ebx,ebx` — the flag is read out of the game's settings at
    /// `0x5e75b`), and the instruction book's line for it is "on the
    /// easy setting a box gives a second time". This engine has no
    /// options screen, so the word is given here — and a level can
    /// make it its own law (`manifest.gameplay.easy`); this asks for
    /// one run, `--easy false` declines a level that did.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "true")]
    easy: Option<bool>,
    /// Render one full-world still (every layer, object, the lion) to a
    /// PNG and exit — no window, for checking placement.
    #[arg(long, value_name = "PATH")]
    shot: Option<PathBuf>,
    /// With --shot: advance the creature simulation this many seconds
    /// before capturing, to check movement headlessly.
    #[arg(long, default_value_t = 0.0)]
    sim: f32,
    /// No sound. The level's own samples play through the machine's
    /// output device by default, and a scenario run in a loop from the
    /// shell does not have to be heard four times to be checked: this
    /// is the switch for that, and it is also what a machine with no
    /// output device gets anyway.
    #[arg(long)]
    mute: bool,
    /// Frame the WHOLE level at once: the view is the level's own
    /// rectangle, the camera cannot move past it, and it is drawn
    /// inside the 16:9 picture at the level's own proportions — the
    /// picture's margin takes the difference, nothing is stretched.
    /// This is what a fullscreen did by accident before the picture
    /// got its own shape, and the user asked to keep it as a choice,
    /// not as the default (2026-11-30: "i think that opening whole
    /// world at once should also be option, but as parametr on run
    /// not by defaul"). The zoom keys are idle in this mode: the
    /// frame IS the level.
    #[arg(long)]
    world_view: bool,
    /// Test aid: ask the window for this size instead of 1280×720. The
    /// game's picture is 16:9 whatever shape the window has, so a
    /// window of another shape (a fullscreen on a 16:10 panel, the
    /// case the user reported) has to be reachable from one command to
    /// be checked. With `--shot` the saved frame is then the WHOLE
    /// window — the picture and the black margin beside it — because
    /// that margin is what such a check is about.
    #[arg(long, value_name = "W,H", value_parser = parse_wh, hide = true)]
    window: Option<(u32, u32)>,
}

/// `--window W,H` value parser.
fn parse_wh(s: &str) -> Result<(u32, u32), String> {
    let (w, h) = s.split_once(',').ok_or_else(|| "expected W,H".to_owned())?;
    let (w, h) = (
        w.trim().parse::<u32>().map_err(|_| "bad W")?,
        h.trim().parse::<u32>().map_err(|_| "bad H")?,
    );
    if w < 64 || h < 64 {
        return Err("the window is at least 64x64".to_owned());
    }
    Ok((w, h))
}

/// `--spawn X,Y` value parser.
fn parse_xy(s: &str) -> Result<(i32, i32), String> {
    let (x, y) = s.split_once(',').ok_or_else(|| "expected X,Y".to_owned())?;
    Ok((
        x.trim().parse().map_err(|_| "bad X")?,
        y.trim().parse().map_err(|_| "bad Y")?,
    ))
}

/// `--give` value parser: the things the lion can be given, by the name
/// the HUD shows them under — the tools, and the fruit he throws.
fn parse_item(s: &str) -> Result<ItemKind, String> {
    [
        ItemKind::Machete,
        ItemKind::Packa,
        ItemKind::Pickaxe,
        ItemKind::Stick,
        ItemKind::Coconut,
    ]
    .into_iter()
    .find(|k| k.label().eq_ignore_ascii_case(s))
    .ok_or_else(|| format!("unknown tool {s}"))
}

/// Where the lion starts: the `--spawn` override (scenario tests
/// begin at the spot under test — no need to replay the opening
/// chain) or the authored level spawn.
fn spawn_point(args: &Args, level: &LevelAssets) -> (f32, f32) {
    args.spawn.map_or_else(
        || {
            let s = &level.manifest.level.spawn;
            (s.x as f32, s.y as f32)
        },
        |(x, y)| (x as f32, y as f32),
    )
}

/// The window side of a run: the window, the renderer that draws through it,
/// the shared pictures, and the configuration the game was launched with. `App`
/// outlives every level: `World::load` uploads a level's textures through this
/// renderer, and swapping a `World` in or out (docs/archive/REFACTOR-PLAN.md
/// P3's Exit) never recreates any of it.
struct App {
    args: Args,
    renderer: Option<Renderer>,
    window: Option<std::sync::Arc<Window>>,
    surface: Option<WindowBinding<'static>>,
    zoom: f32,
    show_ground: bool,
    /// Backdrop layers on/off (`--no-bg`, `B`): a test switch, so the
    /// ground line, placements and actors can be judged without
    /// anything painted behind them.
    show_bg: bool,
    debug_tex: Option<TexId>,
    /// A whole-screen black for the life's cutscene (the deflation,
    /// as the original plays it: black background, animation centred).
    black_tex: Option<TexId>,
    /// The ONE texture a cutscene film re-presents its frames into
    /// (with its size, so a same-sized film reuses it). The renderer's
    /// cache, kept between cuts like the shared textures above; which
    /// film is standing, if any, is `RunState`'s to say.
    film_tex: Option<(TexId, usize, usize)>,
    /// The key map: what a physical key MEANS (`keymap` is the data
    /// table of the shipped bindings; `--config` rebinds the actions
    /// it names). Like the rest of this side it outlives every level:
    /// keys are the launch's, not a level's.
    keys: KeyMap,
    /// Everything the run runs by, already resolved through
    /// default → file → flag (`config::Launch`): window shape, zoom,
    /// audio, HUD scale, the cut beats. Read by the parts that
    /// honour them; the live state those seed (this side's `zoom`)
    /// is above, this is what the run ASKED for.
    launch: Launch,
}

impl App {
    fn boot(args: Args) -> Self {
        Self {
            args,
            renderer: None,
            window: None,
            surface: None,
            zoom: 2.0,
            show_ground: false,
            show_bg: false,
            debug_tex: None,
            black_tex: None,
            film_tex: None,
            keys: KeyMap::defaults(),
            launch: Launch::default(),
        }
    }

    /// The part of `init` that owns no level: the window, the
    /// renderer it draws through, the two shared one-pixel textures,
    /// and the configuration copies. This is what survives a level
    /// reload — `World::load` below paints new textures through the
    /// renderer and never touches any of this.
    fn new(event_loop: &ActiveEventLoop, args: Args, launch: &Launch) -> Result<Self> {
        // The frame the launch asked for — its shape, or the default
        // that is exactly the picture's shape, so normally no margin
        // is ever drawn (`config::DEFAULT_WINDOW`). A window of
        // another shape is how the letterbox is checked.
        let (win_w, win_h) = launch.window.unwrap_or(config::DEFAULT_WINDOW);
        let window = std::sync::Arc::new(
            event_loop
                .create_window(
                    WindowAttributes::default()
                        .with_title("Lew Leon — ZARIA.01 (WIP)")
                        .with_inner_size(winit::dpi::PhysicalSize::new(win_w, win_h)),
                )
                .map_err(|e| anyhow::anyhow!("window: {e}"))?,
        );
        let mut renderer = pollster::block_on(Renderer::new())?;
        let mut surface = pollster::block_on(renderer.bind_window(window.clone()))?;
        let size = window.inner_size();
        renderer.configure(&mut surface, size.width, size.height);
        let debug_tex = renderer.upload_rgba("debug-px", 1, 1, &[255, 60, 60, 255]);
        let black_tex = renderer.upload_rgba("black-px", 1, 1, &[0, 0, 0, 255]);
        Ok(App {
            // config copies first: reading `args` would come after its
            // own move into the struct otherwise.
            zoom: launch.zoom,
            show_ground: args.ground,
            show_bg: !args.no_bg,
            args,
            renderer: Some(renderer),
            window: Some(window),
            surface: Some(surface),
            debug_tex: Some(debug_tex),
            black_tex: Some(black_tex),
            film_tex: None,
            keys: KeyMap::defaults(),
            launch: launch.clone(),
        })
    }
}

/// One level: everything this engine read out of the level's records —
/// the lion's authored states and their clocks, the animals, machines
/// and props placed on the map, the water and its machinery, and the
/// running state of them all. This is the unit that loads and unloads
/// as a whole (`World::load`, `World::boot`); the window it draws in
/// belongs to `App`, and the flow of the run across levels belongs to
/// `Game`.
struct World {
    level: Option<LevelAssets>,
    /// The level's own sound bank and the device it plays through
    /// (`sound`). Made when the level is made; a machine with no output
    /// device, or `--mute`, gets a quiet one, and nothing in the
    /// simulation is ever asked about it.
    sound: sound::Sound,
    lion: Option<Lion>,
    terrain: Option<Terrain>,
    cam: Option<FollowCam>,
    /// The ground the lion actually stands on (the level's polylines
    /// plus the authored palm crowns), kept for drawing as solid lines.
    ground_lines: Vec<Vec<ll_cook::manifest::PointI32>>,
    walk_timeline: Option<StateTimeline>,
    idle_timeline: Option<StateTimeline>,
    jump_timeline: Option<StateTimeline>,
    /// The lion's authored climb performances (A_WSP / A_WSP_LIN) and
    /// its authored look-up gesture (A_LOOKUP: Up held on the ground,
    /// away from a climbable, is watching — never a jump).
    ladder_timeline: Option<StateTimeline>,
    rope_timeline: Option<StateTimeline>,
    lookup_timeline: Option<StateTimeline>,
    lookdown_timeline: Option<StateTimeline>,
    /// The lion's Walkman, which only `[A_DRAP(1)]=AC_TIME` raises:
    /// `[A_TO_BOR]` sits him down, `[A_BORRING]` is the wait (the level's
    /// own word for it, and the sheet his art comes from), `[A_BOR_END]`
    /// puts it away. All three are `F=0,0 G=0,0` states whose rows are
    /// nothing but art, so their lengths ARE their rows at the clock that
    /// art plays at — and the wait has no length at all: see the `Boring`
    /// arm of `Lion::action`.
    walkman_sit: Option<StateTimeline>,
    walkman_play: Option<StateTimeline>,
    walkman_end: Option<StateTimeline>,
    walkman_sit_ticks: i64,
    walkman_end_ticks: i64,
    /// `[A_BORRING sample=2]` with `smpauto` on its second row: the row
    /// of this level's list it asks (`metal.wav`) and the tick of the
    /// state to ask it at. `None` once it has been asked — and one wait
    /// asks exactly once (`walkman_asked`).
    walkman_ask: Option<(u32, i64)>,
    walkman_asked: bool,
    /// The row `[A_BORRING]` asked as its SONG. Its first row writes
    /// `smp_loop 0` — the radio's tune LOOPS, from its first sample —
    /// so the ask stands, and the level's own music is OFF while it
    /// does: the level says as much itself (`VOL_MUSIC` walks 170→40
    /// down the sit and 60→190 back up the stand), and the user asked
    /// it plain (2026-11-30). `None` between waits.
    walkman_song: Option<u32>,
    /// How long he has stood still doing nothing, and the length of one
    /// pass of `[A_DRAP]`'s own rows — the wait `AC_TIME` ends. The level
    /// states the number — `[A_DRAP]`'s row list, whose sum
    /// `the_levels_stand_is_a_measured_wait_in_fixed_steps` pins — and
    /// this engine only reads it.
    standing_for: f32,
    standing_cycle: f32,
    /// The lion's authored stone gesture (A_KAMIEN, `seq=stone`) and
    /// the two tick counts read from its rows: how long it runs, and
    /// how far into it the art has the tool biting into the stone —
    /// that is the row where the work is actually done.
    pry_timeline: Option<StateTimeline>,
    pry_ticks: i64,
    pry_push_ticks: i64,
    /// The lion's authored throw (A_RZUT, `seq=throw`) with the two tick
    /// counts read from its rows: how long it runs, and how far into it
    /// its LAST row begins — the first row of the list whose art has no
    /// fruit in his hand, which is the row the fruit is let go at. The
    /// record names no release row; the picture does.
    throw_timeline: Option<StateTimeline>,
    throw_rows: i64,
    throw_release_rows: i64,
    /// The level's own record of the class it throws (`POCISK`): the
    /// flight state, the launch its rows write, and the smoke it turns
    /// into. None for a level that places nothing throwable.
    throw_record: Option<ThrowRecord>,
    /// The same class read per animal: the animals whose OWN record
    /// carried a `POCISK,…,0,0` line, and the record of the body that
    /// line is. Empty for a level whose animals carry nothing.
    ammo: BTreeMap<usize, ThrowRecord>,
    /// The bodies in the air this moment, fruit or egg, each with the
    /// record it flies under.
    thrown: Vec<Thrown>,
    /// One id per thrown body: `Creature::hit_by_lion` answers one hit
    /// per id, so one fruit reaches each animal it meets exactly once.
    throw_id: u32,
    /// The level's place for the pickaxe, read at load: the `KILOF_PL`
    /// box that raises the state, the `RECT` band at the top of the rock
    /// that ends it, and the step and the pass read out of the state's
    /// own rows. None for a level that places no such box. See
    /// `lion::ChiselZone`.
    chisel_zone: Option<ChiselZone>,
    /// The lion's authored pickaxe climb (A_KILOF, `seq=use`) and the
    /// wall-clock length of one pass of its rows.
    chisel_timeline: Option<StateTimeline>,
    chisel_seconds: f32,
    /// The lion's two authored wind-ups — the tool key answered with the
    /// tool held out at nothing (`A_KAMIEN_PR` with the stick,
    /// `A_KILOF_PR` with the pickaxe). Each is the rows of the real
    /// gesture up to the point of contact and back, on that gesture's
    /// own sheet; the map is keyed by the tool, because the tool is what
    /// the record's condition asks (`K_F3`/`K_F4`). Empty for a level
    /// whose lion script has no `_PR` state. See `lion::start_wind`.
    wind_ups: BTreeMap<ItemKind, WindUp>,
    /// The lion's own fight kit: every attack state his script holds —
    /// machete (`A_FIGHT` family) and packa (`A_FG_PACKA` family),
    /// each in its ground/down/up variants — with the row-derived
    /// clocks and the tick ranges of their authored `ATC_ON`…`ATC_OFF`
    /// windows, plus the recovery (`A_FIGHT_END`) and the hit
    /// reaction (`A_DOSTAL`). None for a level whose lion cannot fight.
    fight: Option<FightKit>,
    /// The attack running right now, with the row list and windows it
    /// was read with: the animation plays it, and the strike test reads
    /// its windows. `None` between attacks.
    active_fight: Option<FightSpec>,
    /// A copy of the blow the lion has ARMED for this frame, taken
    /// from `Lion::fight_blow_rows`: the picture follows the arm —
    /// full rows with the drawing-of-the-weapon opening on the first
    /// press, the cycle version without it on every cycle after —
    /// and copying is what keeps the drawer off the lion's borrow.
    armed_blow: Option<lion::Blow>,
    /// The hit reaction (A_DOSTAL, `seq=hit`), from the lion's own
    /// records: nine rows of 200 ms of the `hit` sheet.
    hit_timeline: Option<StateTimeline>,
    /// The lives the HUD counts. The original's ZARIA.01 LP frame
    /// starts at this many; a spent energy takes one, and what the
    /// number reaching zero does (the original exits the level) is
    /// still open here.
    lives: u32,
    /// The level's balloons (`BAL` placements, six on ZARIA.01): their
    /// points, and which have popped. The heal and pop rules are the
    /// reference build's shipped pickup path (PR-536): +32 clamped to
    /// 100, skipped at full energy — with the authored `bal_dym` pop.
    balloons: Vec<Balloon>,
    /// The balloons the level placed in its own water, held back while
    /// that water runs — the same law as `waiting_creatures`, and the
    /// reason it exists (the user, 2026-11-30: "baloon below water
    /// should appears after water dissapears same way like fishes and
    /// spider"). They join `balloons` when the supply is cut.
    waiting_balloons: Vec<Balloon>,
    /// The question-mark boxes (`SURPRISE`): authored pickups on the
    /// same pick verb as the fruit; see `entities::SurpriseBox`.
    surprises: Vec<SurpriseBox>,
    /// The draw those boxes hand from: which effect the next one gives
    /// (see `powerups`, where the pool and its reason are written).
    draw: Draw,
    /// What the lion is under right now, and how long: the effects a
    /// question-mark box handed over. See `powerups::Powers`.
    powers: Powers,
    /// The crowns (`KORONA`) and which have turned; see `entities::Crown`.
    crowns: Vec<Crown>,
    /// Where a lost life comes back: the level's start until he reaches
    /// a crown, that crown's spot afterwards. See `entities::Crown`.
    checkpoint: (f32, f32),
    /// The boulder the current gesture is working on, released at
    /// `pry_push_ticks`; nothing while no gesture is running.
    pry_target: Option<usize>,
    /// The level's water, read at load: its `DRECT` region with the row
    /// lengths of the two states its own lion script runs in it, and what
    /// the exit state commands (`pos 1020,692`, `ldir`). None for a level
    /// that places no water box. See `lion::Water`.
    water_box: Option<Water>,
    /// The lion's authored water states (A_WPAD `seq=wet`, A_WYJSCIE
    /// `seq=dry`).
    dive_timeline: Option<StateTimeline>,
    exit_timeline: Option<StateTimeline>,
    /// The lion's authored departure (`A_ODLOT`, `seq=end`) — the level's
    /// ending, raised by the one animal whose own death state is a hold
    /// (`creatures::Creature::death_holds`). A level whose lion has no
    /// such state has no ending; it just goes on.
    departure_timeline: Option<StateTimeline>,
    /// Its last row alone, held: what stays on screen once the ending
    /// has run out (see `Lion::departed`) — the two of them, gone.
    departure_end: Option<StateTimeline>,
    departure_ticks: i64,
    departure_seconds: f32,
    /// A spent life's deflation (`A_DEAD`, the `death` sheet): its rows
    /// as the level wrote them, the same rows this cut plays, and their
    /// length — the tick cost of a life, paid at the checkpoint before
    /// the run goes on (see `lose_a_life` and `Lion::start_deflating`).
    /// The rows are kept apart because the cut may be held to the length
    /// of the tune it is heard with (`stretch_deflation`), and that
    /// starts from the record, never from an already-held cut.
    death_rows: Option<StateTimeline>,
    death_timeline: Option<StateTimeline>,
    /// The row of this level's deflation its own `GOTO_REL` cycles back
    /// to (`rows::tail_loop_start`): the picture plays the puffing rows once,
    /// on the way in, and after that only the rows the record named.
    death_loop: usize,
    death_ticks: i64,
    death_seconds: f32,
    /// Wall-clock length of each water state, for playback at the row
    /// count the physics ran.
    dive_seconds: f32,
    exit_seconds: f32,
    /// Watching the end of `A_WYJSCIE`: both water states end only at
    /// their own length, and the one that ends hands back to the
    /// platformer (the authored `A_DRAP`).
    prev_diving_out: bool,
    prev_action: Option<Action>,
    /// The attack the last tick was playing (`Lion::fight_id` counts
    /// them): a new id is a new attack, and its rows start again.
    prev_fight_id: u32,
    /// Whether the strike window of the CURRENT blow was open last tick
    /// (`Lion::fight_hit_open`): the edge into it is the swing itself,
    /// which is the event the level's blade row answers.
    prev_hit_open: bool,
    /// Per-object playback state, parallel to `manifest.objects`
    /// (None for static pictures and for creatures — those own their
    /// `Creature` state, whose animator covers playback).
    object_anims: Vec<Option<Animator>>,
    /// Who drives each placement, computed once with the level
    /// (`level_build::ownership`): actors, machines, the lake, the
    /// boulders, crowns, plain — the one answer every pass below asks.
    object_owners: Vec<Owner>,
    /// Living creatures (bounds + BY_X physics placements), in manifest
    /// order of `src_index`.
    creatures: Vec<Creature>,
    /// The creatures the level placed in its own water, held back while
    /// that water runs (`Supply::lives_in_the_water`); they join
    /// `creatures` when the supply is cut.
    waiting_creatures: Vec<Creature>,
    /// Scripted set pieces (gated WAIT machines), manifest order too.
    gadgets: Vec<Gadget>,
    /// The level's machinery: the lake, its waterfalls and the
    /// boulders above them (`mechanics`).
    water: Option<Supply>,
    falls: Vec<Waterfall>,
    boulders: Vec<Boulder>,
    /// How fast the water of a running fall scrolls its column, px/s
    /// — the level's word (`manifest.gameplay.water_speed`) unless the
    /// command asked for one run; resolved once by `World::load` and
    /// read by `step_machines` ever after.
    water_speed: f32,
    /// Water-line track per swimmer sheet (see `water_track`).
    water_tracks: BTreeMap<String, Vec<i32>>,
    /// Collectibles on the map and what the lion has picked up (see
    /// the `items` module): every one is an authored placement, drawn
    /// by the object pipeline until it is taken.
    items: Vec<WorldItem>,
    inventory: Inventory,
    /// Manifest indexes of collected authored objects (fruit, tools)
    /// — they stop drawing once taken.
    hidden_objects: Vec<usize>,
    /// What a defeated animal left on the map: the index of a picture
    /// written inside that animal's own record, and where its body stood
    /// and which way it looked when it died. Such a picture is not an
    /// object standing at the coordinates its line names, and it is not
    /// a coat worn by the walking body — it belongs to the end of the
    /// animal, exactly where its last death frame lays it on the ground
    /// (see `left_behind_sprite`). The body itself is taken off the map
    /// once its `A_DEAD` has played, so this list is what keeps the
    /// picture there.
    left_behind: Vec<(usize, f32, f32, Facing)>,
}

impl World {
    fn boot(args: &Args) -> Self {
        Self {
            level: None,
            sound: sound::Sound::default(),
            lion: None,
            terrain: None,
            cam: None,
            ground_lines: Vec::new(),
            walk_timeline: None,
            idle_timeline: None,
            jump_timeline: None,
            ladder_timeline: None,
            rope_timeline: None,
            lookup_timeline: None,
            lookdown_timeline: None,
            walkman_sit: None,
            walkman_play: None,
            walkman_end: None,
            walkman_sit_ticks: 0,
            walkman_end_ticks: 0,
            walkman_ask: None,
            walkman_asked: false,
            walkman_song: None,
            standing_for: 0.0,
            standing_cycle: 0.0,
            pry_timeline: None,
            pry_ticks: 0,
            pry_push_ticks: 0,
            throw_timeline: None,
            throw_rows: 0,
            throw_release_rows: 0,
            throw_record: None,
            ammo: BTreeMap::new(),
            thrown: Vec::new(),
            throw_id: 1,
            chisel_zone: None,
            chisel_timeline: None,
            chisel_seconds: 0.0,
            wind_ups: BTreeMap::new(),
            fight: None,
            active_fight: None,
            armed_blow: None,
            hit_timeline: None,
            lives: START_LIVES,
            balloons: Vec::new(),
            waiting_balloons: Vec::new(),
            surprises: Vec::new(),
            draw: Draw::new(args.power, args.seed),
            powers: start_powers(args.under),
            crowns: Vec::new(),
            checkpoint: (0.0, 0.0),
            pry_target: None,
            water_box: None,
            dive_timeline: None,
            exit_timeline: None,
            departure_timeline: None,
            departure_end: None,
            departure_ticks: 0,
            departure_seconds: 0.0,
            death_rows: None,
            death_timeline: None,
            death_loop: 0,
            death_ticks: 0,
            death_seconds: 0.0,
            dive_seconds: 0.0,
            exit_seconds: 0.0,
            prev_diving_out: false,
            prev_action: None,
            prev_fight_id: 0,
            prev_hit_open: false,
            object_anims: Vec::new(),
            object_owners: Vec::new(),
            creatures: Vec::new(),
            waiting_creatures: Vec::new(),
            gadgets: Vec::new(),
            water: None,
            falls: Vec::new(),
            boulders: Vec::new(),
            water_speed: mechanics::COLUMN_SPEED_PX_PER_S,
            water_tracks: BTreeMap::new(),
            items: Vec::new(),
            inventory: Inventory::starting(),
            hidden_objects: Vec::new(),
            left_behind: Vec::new(),
        }
    }

    /// Everything `init` built from the level's records — the whole load of one
    /// level. It asks for a renderer and a zoom, not for a window: a level
    /// reload is one call, build a new `World` and swap it in, and the window
    /// stands (docs/archive/REFACTOR-PLAN.md P3 — the offscreen load test
    /// `a_level_comes_and_goes...` proves the headless half). `audio` is the
    /// launch's mix — the only sound a level load starts, through the bank its
    /// bundle names.
    fn load(args: &Args, zoom: f32, audio: &Audio, renderer: &mut Renderer) -> Result<Self> {
        let mut wd = World::boot(args);
        let level = assets::load(renderer, args.bundle())?;
        wd.water_tracks = build_water_tracks(&level);
        // The recorded run law is read at the door, once: a level
        // that contradicts itself stops the load, nothing half-read
        // runs (`api-parse-dont-validate`). The energy over-ask is
        // NOT refused here — `Lion::set_energy` holds its own bounds.
        let law = &level.manifest.gameplay;
        if law.climb_pace_min > law.climb_pace_max {
            anyhow::bail!(
                "{}: the climb band is empty (min {} above max {})",
                args.bundle().display(),
                law.climb_pace_min,
                law.climb_pace_max
            );
        }
        // The level's water, at the level's own pace — its word
        // first, the command's for one run (`Args::water_speed`).
        wd.water_speed = args
            .water_speed
            .unwrap_or(level.manifest.gameplay.water_speed);
        let (sx, sy) = spawn_point(args, &level);
        let mut lion = Lion::new(sx, sy);
        // The scenario's starting life when the command asks for
        // other than the level's own word (its `manifest.gameplay`,
        // see `Args::energy`).
        lion.set_energy(args.energy.unwrap_or(level.manifest.gameplay.energy_at_start));

        wd.walk_timeline = find_timeline(&level.manifest.animations, "A_WALK", "walk").cloned();
        // A_DRAP is the real idle performance: a long pose/breathing
        // loop (~15 s of source durations). There is no "A_IDLE" state.
        wd.idle_timeline = find_timeline(&level.manifest.animations, "A_DRAP", "idle").cloned();
        wd.jump_timeline = find_timeline(&level.manifest.animations, "A_JUMP", "jump").cloned();
        wd.ladder_timeline = find_timeline(&level.manifest.animations, "A_WSP", "climb").cloned();
        wd.rope_timeline =
            find_timeline(&level.manifest.animations, "A_WSP_LIN", "climb_r").cloned();
        wd.lookup_timeline =
            look_timeline(&level.manifest.animations, "A_LOOKUP", "look_up", None);
        wd.lookdown_timeline =
            look_timeline(&level.manifest.animations, "A_LOOKDOWN", "look_dn", Some(4));
        // The Walkman, and the wait it comes out of. `[A_DRAP]` writes
        // `A_TO_BOR(1)=AC_TIME`: when its own clock runs out and nothing
        // else has asked him for anything, he sits down with a radio. That
        // clock IS its row list — 30 rows of standing and breathing, which
        // the idle art cycles whole — so the wait the level states is one
        // pass of them, 14.5 s at their own pacing (pinned by
        // `the_levels_stand_is_a_measured_wait_in_fixed_steps`). `[A_TO_BOR]` and
        // `[A_BOR_END]` are art and nothing else (`F=0,0 G=0,0` on every
        // row), so their states run exactly as long as their rows play.
        wd.walkman_sit =
            find_timeline(&level.manifest.animations, "A_TO_BOR", "idle").cloned();
        wd.walkman_play =
            find_timeline(&level.manifest.animations, "A_BORRING", "borring").cloned();
        wd.walkman_end =
            find_timeline(&level.manifest.animations, "A_BOR_END", "borring").cloned();
        wd.walkman_sit_ticks = wd.walkman_sit.as_ref().map_or(0, rows::row_clock_ticks);
        wd.walkman_end_ticks = wd.walkman_end.as_ref().map_or(0, rows::row_clock_ticks);
        wd.standing_cycle = wd.idle_timeline.as_ref().map_or(0.0, rows::row_clock_seconds);
        // The stone gesture, at the same state-feed scale the climb
        // poses use (the .MOV rows are written 4× the state's own
        // clock): the whole gesture, and the row where the art has the
        // stick bite — frames 0..6 are the lion working at the stone,
        // frame 7 is the stone gone and the lion going over backwards.
        wd.pry_timeline = find_timeline(&level.manifest.animations, "A_KAMIEN", "stone").cloned();
        let (ticks, push) = wd.pry_timeline.as_ref().map_or((0, 0), |tl| {
            let feed_rows = |d: u32| rows::row_tick(d, rows::TIME_FEED_SCALE);
            let push: i64 = tl.timeline[..PRY_PUSH_ROW].iter().map(|(_, d)| feed_rows(*d)).sum();
            (tl.timeline.iter().map(|(_, d)| feed_rows(*d)).sum(), push)
        });
        wd.pry_ticks = ticks;
        wd.pry_push_ticks = push;
        // The throw (A_RZUT, `seq=throw`): eight 300 ms rows at the same
        // state-feed scale, and the tick its LAST row begins at. That row
        // — and not the first row of the gesture — is where the fruit
        // leaves the hand: frames 1..6 of the `throw` sheet still hold
        // the coconut (the exact 12×13 sprite is in frames 3, 4 and 5),
        // and the last two draw the arm finished with nothing in it.
        wd.throw_timeline =
            find_timeline(&level.manifest.animations, "A_RZUT", "throw").cloned();
        let (rows, release) = wd.throw_timeline
            .as_ref()
            .map_or((0, 0), throw_state_ticks);
        wd.throw_rows = rows;
        wd.throw_release_rows = release;
        // The thrown body is the level's own `POCISK`, the same class as
        // the fruit hanging on its trees: one script for the whole class,
        // so the first placement that writes a flight answers for all.
        wd.throw_record = ThrowRecord::find(&level.manifest.objects, "POCISK");
        if let (Some(tl), Some(r)) = (&wd.throw_timeline, &wd.throw_record) {
            let o = &level.manifest.objects[r.src_index];
            log::info!(
                "the lion's throw: {} rows of the `throw` sheet ({} physics ticks), the fruit \
                 let go {}/{} ticks in, flying the {} record at ({},{}) — its line \
                 ({:.0},{:.0}) at his arm's {:.0} px/s, {:.2}s of smoke when it lands",
                tl.timeline.len(),
                rows,
                release,
                rows,
                o.kind,
                o.pos.x,
                o.pos.y,
                r.launch.0,
                r.launch.1,
                THROW_ARM,
                r.smoke_seconds,
            );
        }
        // The place for the pickaxe, from the level's own boxes: the
        // `KILOF_PL` that raises its state and the `RECT` that ends it.
        // What one pass of the climb is worth is read out of the state's
        // own rows — the loop it writes and the `m 9,-40` inside it — so
        // the engine invents neither the reach of a pull nor its pace.
        wd.chisel_timeline =
            find_timeline(&level.manifest.animations, "A_KILOF", "use").cloned();
        let pass = wd.chisel_timeline.as_ref().and_then(chisel_pass);
        if let (Some(tl), Some(p)) = (wd.chisel_timeline.as_mut(), &pass) {
            // Keep only the rows the cycle actually runs. The authored
            // list continues past the `GOTO_REL` (the `GEN K_GEN1/K_GEN2`
            // rows the exit plays) and opens with the rdir/lock entry
            // rows; the state re-plays the loop span and nothing else
            // while it climbs, so that span alone is what the animator
            // may cycle — playing the whole list made the art walk into
            // poses it never reaches and stall a full second in them.
            tl.timeline = tl.timeline[p.from..=p.to].to_vec();
            tl.moves.retain(|(m, ..)| *m >= p.from && *m <= p.to);
            for m in &mut tl.moves {
                m.0 -= p.from;
            }
            tl.loops.clear();
        }
        wd.chisel_zone = match &pass {
            Some(p) => level_chisel(&level.manifest.regions).map(|mut z| {
                z.pass_ticks = p.ticks;
                z.chop_ticks = p.chop;
                z.step = p.step;
                z
            }),
            None => None,
        };
        wd.chisel_seconds = pass.as_ref().map_or(0.0, |p| p.ticks as f32 * PHYS_DT);
        if let Some(z) = &wd.chisel_zone {
            log::info!(
                "the level's place for the pickaxe: box ({:.0},{:.0};{:.0},{:.0}) up to y={:.0}, \
                 {} px a pull over {:.2} s, the blow at {:.2} s into each pull",
                z.x1,
                z.y1,
                z.x2,
                z.y2,
                z.end_y,
                z.step.1,
                wd.chisel_seconds,
                z.chop_ticks as f32 * PHYS_DT
            );
        }
        // The two tool wind-ups, from the same script: the answer to the
        // tool key when neither the level's stone nor its rock is here.
        // Both are the level's own states on the real gestures' own
        // sheets, so what a wind-up costs and looks like is read, never
        // guessed (see `lion::start_wind`).
        wd.wind_ups = load_wind_ups(&level.manifest.animations);
        log::info!(
            "the level's tool wind-ups: {}",
            if wd.wind_ups.is_empty() {
                "this level's lion has none — the tool key at nothing stays silent".to_string()
            } else {
                wd.wind_ups
                    .iter()
                    .map(|(tool, w)| {
                        format!(
                            "{} holds {} out for {:.2} s with {} rows of {}",
                            tool.label(),
                            w.state,
                            w.seconds,
                            w.timeline.timeline.len(),
                            w.timeline.sheet
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            }
        );
        // The lion's fight kit, from his own state records: both
        // weapons, the three poses each, and the windows their rows arm.
        wd.fight = load_fight(&level.manifest.animations);
        wd.hit_timeline = find_timeline(&level.manifest.animations, "A_DOSTAL", "hit").cloned();
        log::info!(
            "the lion's fight: {}",
            match &wd.fight {
                Some(f) => format!(
                    "{} hand(s), {} attack state(s)",
                    f.hands.len(),
                    f.hands
                        .iter()
                        .map(|(_, s)| s.iter().filter(|x| x.is_some()).count())
                        .sum::<usize>()
                ),
                None => "this level's lion has no attack states".into(),
            }
        );
        // The level's balloons, question-mark boxes and crowns, and the
        // lives the HUD counts: the original's level-start verb lands
        // energy 100 and 5 lives (reference PR-550). A life comes back
        // at the level's start until a crown marks somewhere else.
        wd.balloons = level_balloons(&level.manifest.objects);
        // The difficulty word: the level's own law unless the command
        // asked for one run (`Args::easy`, `manifest.gameplay.easy`).
        let easy = args.easy.unwrap_or(level.manifest.gameplay.easy);
        wd.surprises = level_surprises(&level.manifest.objects, easy);
        if !wd.surprises.is_empty() {
            let charges: Vec<String> =
                wd.surprises.iter().map(|b| b.charges.to_string()).collect();
            log::info!(
                "the level's question-mark boxes: {} wearing {} {}",
                wd.surprises.len(),
                charges.join(","),
                if easy {
                    "— the difficulty word has doubled what the level authored"
                } else {
                    "— exactly what the level authored"
                }
            );
        }
        wd.crowns = level_crowns(&level.manifest.objects);
        wd.checkpoint = spawn_point(args, &level);
        // The count the interface shows starts at the shipped number
        // (5) — or at the launch's test aid, which exists so the LAST
        // life and the frame that follows it (P5: the main menu) are
        // a scenario, not an errand through the level. Same shape as
        // `--energy` beside the level's own `energy_at_start`.
        wd.lives = args.lives.unwrap_or(START_LIVES);
        // The water, from the level's own records: the `DRECT` it places
        // over its pool, the two lion states that run there, and what the
        // exit state commands. A level that places no box has no dive.
        wd.dive_timeline = find_timeline(&level.manifest.animations, "A_WPAD", "wet").cloned();
        wd.exit_timeline = find_timeline(&level.manifest.animations, "A_WYJSCIE", "dry").cloned();
        // The ending: the lion's own departure state, at the same ÷4 row
        // clock its art plays at, so the two of them leave together.
        wd.departure_timeline =
            find_timeline(&level.manifest.animations, "A_ODLOT", "end").cloned();
        wd.departure_ticks =
            wd.departure_timeline.as_ref().map_or(0, |tl| {
                rows::state_ticks(tl, rows::TIME_FEED_SCALE)
            });
        wd.departure_seconds = wd.departure_ticks as f32 * PHYS_DT;
        // What a life costs, in rows: the deflation played once, plus the
        // looped rows up to the state's OWN exit — `A_DEAD(33)` on a
        // 31-row state is its tail loop once more (`loops: (30,27)`),
        // read from the transitions rather than invented. The state's
        // other exit, `|K_ANY`, is the skip key, not a clock. What a lost
        // life is HEARD with is a tune of its own (see
        // `ll_cook::manifest::Manifest::death_music`), so the cut is
        // stretched to that tune's length when the life is spent —
        // `stretch_deflation`, and the frame that starts the tune is the
        // frame that asks for it.
        wd.death_rows = find_timeline(&level.manifest.animations, "A_DEAD", "death").cloned();
        wd.death_timeline = wd.death_rows.clone();
        // The row its own `GOTO_REL` cycles back to: the cut's picture is
        // played once through the puffing half and then cycles those rows
        // and only those, however many copies the tune asks for.
        wd.death_loop = wd.death_rows
            .as_ref()
            .map_or(0, rows::tail_loop_start);
        wd.death_ticks = wd.death_timeline.as_ref().map_or(0, |t| {
            let all: u32 = t.timeline.iter().map(|(_, d)| *d).sum();
            let exit = t
                .transitions
                .iter()
                .find(|(st, _, cond)| st == &t.state && cond == "AC_TIME")
                .and_then(|(_, row, _)| row.as_deref()?.parse::<usize>().ok())
                .unwrap_or(t.timeline.len());
            let loop_start = rows::tail_loop_start(t);
            let extra: u32 = t
                .timeline
                .iter()
                .skip(loop_start)
                .take(exit.saturating_sub(t.timeline.len()))
                .map(|(_, d)| *d)
                .sum();
            rows::row_tick(all + extra, rows::TIME_FEED_SCALE)
        });
        wd.death_seconds = wd.death_ticks as f32 * PHYS_DT;
        // What stays on screen when those rows have run out: the last of
        // them, held. The state ends at `A_DEAD`, which is where the
        // shipped script stops asking about him; this engine has no
        // end-of-level to hand him to, so the last picture of the `end`
        // sheet — the two of them, gone — is what the level is left
        // showing.
        wd.departure_end = wd.departure_timeline.as_ref().map(|t| {
            let mut held = t.clone();
            held.timeline = t.timeline.last().map_or_else(Vec::new, |last| vec![*last]);
            held
        });
        wd.water_box = level_water(&level.manifest.animations, &level.manifest.regions);
        if let Some(w) = &wd.water_box {
            log::info!(
                "the level's water: box ({},{};{},{}), {} + {} rows, exit {:?}{}",
                w.x1,
                w.y1,
                w.x2,
                w.y2,
                w.dive_ticks,
                w.exit_ticks,
                w.exit_pos,
                if w.exit_left { ", turned left" } else { "" }
            );
            wd.dive_seconds = w.dive_ticks as f32 * PHYS_DT;
            wd.exit_seconds = w.exit_ticks as f32 * PHYS_DT;
        }
        // Placed objects animate their own baked idle loops in place;
        // whatever another body of this engine drives is kept away from
        // the generic playback by the one `Owner` table — computed
        // here, once, and asked by name everywhere else.
        wd.object_owners = ownership(&level.manifest.objects);
        wd.object_anims = level
            .manifest
            .objects
            .iter()
            .zip(&wd.object_owners)
            .map(|(o, owner)| object_animator(o, *owner))
            .collect();
        wd.creatures = actors(&level, &wd.object_owners);
        // Which of them the level gave something to throw. ZARIA.01 ends
        // both its bird records with `POCISK,jajo.ani,jajo.mov,0,0` — a
        // body of the fruit class, in that class's own egg art, standing
        // at the animal — and an animal whose record wrote no such line
        // has no ammunition and never throws.
        wd.ammo = wd.creatures
            .iter()
            .filter_map(|c| {
                let parent = level.manifest.objects[c.src_index].pos;
                ThrowRecord::carried_by(&level.manifest.objects, "POCISK", parent)
                    .map(|r| (c.src_index, r))
            })
            .collect();
        for c in &mut wd.creatures {
            if wd.ammo.contains_key(&c.src_index) {
                c.carries_thrown_body();
            }
        }
        if !wd.ammo.is_empty() {
            log::info!(
                "the level's animals carry {} thrown record(s): {}",
                wd.ammo.len(),
                wd.ammo
                    .keys()
                    .map(|i| format!("{} at ({},{})", kind_of(&level.manifest.objects, *i),
                        level.manifest.objects[*i].pos.x,
                        level.manifest.objects[*i].pos.y))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        wd.gadgets = level_gadgets(&level.manifest.objects, &wd.object_owners);
        // `--climbs-down`: the level's ladders and ropes, already let down
        // to the state their own trigger parks them in. Nothing else is
        // arranged by hand — the grip window, the pose and the climb are
        // the level's from the first tick.
        if args.climbs_down.unwrap_or(level.manifest.gameplay.climbs_down) {
            let mut let_down = 0;
            for g in wd.gadgets.iter_mut() {
                let obj = match level.manifest.objects.get(g.src_index) {
                    Some(o) => o,
                    None => continue,
                };
                let climbable = obj.kind.eq_ignore_ascii_case("LINA")
                    || obj.kind.eq_ignore_ascii_case("DRABINKA");
                if climbable && g.park(obj) {
                    let_down += 1;
                }
            }
            log::info!("--climbs-down: {let_down} ladder/rope let down at start");
        }
        // The level's walking surface, built first: the boulders of the
        // cliff head are placed ON it (their authored position is where
        // they are dropped from) and it is the route they roll along.
        let mut ground = level.manifest.ground.polylines.clone();
        ground.extend(palm_platforms(&level));
        let world_h = level.manifest.level.world_size.h as f32;
        let mut terrain = Terrain::from_polylines(&ground, world_h);
        // The level's own walls: the records of the file its `blokady=`
        // entry names (ZARIA.01: `zar.blk`). The original asks them of
        // every mover's box on every step, the lion's included, and its
        // lion answers by walking against the face (`A_ZABLOK(x)=
        // AC_BLOK`); they are the only walls this engine has.
        let walls = level_walls(&level);
        if log::log_enabled!(log::Level::Debug) && !walls.is_empty() {
            log::debug!(
                "the level's walls: {} records: {}",
                walls.len(),
                walls
                    .iter()
                    .map(|w| format!("x={} y={}..{}", w.x, w.top, w.bottom))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        terrain.add_walls(&walls);
        // The same lines the physics uses, for the test view.
        wd.ground_lines = ground;
        // The lake and the boulders above it: the level's own
        // machinery, built from the placements' boxes so the physics
        // bodies match the art.
        wd.water = level
            .manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| Supply::is_water(o))
            .and_then(|(i, o)| {
                let (w, h) = sheet_frame(&level, &o.anims[0].sheet, 0).map(|f| (f.w, f.h))?;
                Supply::from_placed(i, o, (w, h))
            });
        wd.boulders = level
            .manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| Boulder::is_boulder(o))
            .filter_map(|(i, o)| {
                // The body a boulder blocks and stands on is the pose it
                // comes to rest in — the frame its `A_STAND` state draws
                // once seated — not the tallest pose of its roll.
                let (w, h) = Boulder::standing_box(o, &level.manifest.sheets)?;
                Boulder::from_placed(i, o, (w, h), &terrain, world_h)
            })
            .collect();
        if log::log_enabled!(log::Level::Debug) && !wd.boulders.is_empty() {
            log::debug!(
                "the stones and the bodies they present: {}",
                wd.boulders
                    .iter()
                    .map(|b| format!(
                        "x={:.0} foot={:.0} body {:.0}x{:.0}",
                        b.x, b.foot_y, b.w, b.h
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        // The waterfalls: every `ZWODOSPD,…,wodospad.grp` header's
        // members are one authored set — the column, the flow over its
        // head, the splash at its foot. They are gathered by the header
        // that placed them, and their column is where its art is drawn,
        // so the boulder that lies across it is the one that closes it.
        wd.falls = level_falls(&level.manifest);
        // `--dry-falls`: the level as it stands after the three boulders
        // have been worked and seated. Nothing else is arranged by hand
        // — the supply is cut by the same first tick that cuts it in
        // play, and the creatures that wait in that water come out by
        // the same call.
        if args.dry_falls.unwrap_or(level.manifest.gameplay.dry_falls) {
            for f in wd.falls.iter_mut() {
                f.cut();
            }
        }
        // The creatures the level placed IN its own water are not there
        // while that water runs: the fish of the head and the spider at
        // the foot of its falls wait, unseen, until the supply is cut
        // (`Supply::lives_in_the_water`).
        if let Some(water) = &wd.water {
            let (dry, wet) = split_in_the_water(
                std::mem::take(&mut wd.creatures),
                |c: &Creature| c.src_index,
                &level.manifest.objects,
                water,
                &wd.falls,
                &mut wd.hidden_objects,
            );
            wd.creatures = dry;
            wd.waiting_creatures = wet;
        }
        // …and the balloons the level placed in that same water wait for
        // the supply to be cut exactly the same way (the user,
        // 2026-11-30: "baloon below water should appears after water
        // dissapears same way like fishes and spider"). One law, one
        // predicate, one release: see `split_in_the_water`.
        if let Some(water) = &wd.water {
            let (dry, wet) = split_in_the_water(
                std::mem::take(&mut wd.balloons),
                |b: &Balloon| b.src_index,
                &level.manifest.objects,
                water,
                &wd.falls,
                &mut wd.hidden_objects,
            );
            wd.balloons = dry;
            wd.waiting_balloons = wet;
            if !wd.waiting_balloons.is_empty() {
                log::info!(
                    "the level's balloons: {} hanging, {} waiting under its water",
                    wd.balloons.len(),
                    wd.waiting_balloons.len()
                );
            }
        }
        log::info!(
            "creatures alive: {}, waiting in the water: {}, gadgets armed: {}, lake: {}, waterfalls: {}, boulders on the cliff: {}",
            wd.creatures.len(),
            wd.waiting_creatures.len(),
            wd.gadgets.len(),
            if wd.water.is_some() { "running" } else { "none" },
            wd.falls.len(),
            wd.boulders.len()
        );
        // Collectibles for this level: every one read off the level's
        // own authored placements — `POCISK` fruit and the expanded
        // `GRABG` groups' `GRABOBJ` tools — drawn by the object
        // pipeline with their real sprites until collected. The HUD
        // needs nothing extra either: its art is the level's cooked
        // belt sheets (`manifest.hud`).
        wd.items = items::authored_pickups(&level.manifest);
        log::info!(
            "pickables on the map: {} (all authored); interface belt items: {}",
            wd.items.len(),
            level.manifest.hud.len()
        );
        // The level's OWN sounds: the samples it lists, opened on the
        // machine's output device, each played at the rate its own row
        // asked for (`sound`). Done here, with the level, because the
        // list is the level's — and never fatal: no device, or `--mute`,
        // leaves a quiet level the simulation cannot tell the difference
        // about.
        wd.sound = sound::Sound::open(args.bundle(), &level.manifest, args.mute, audio);
        let (ww, wh) = world_size(&level);
        let (vw, vh) = cam_view(args.world_view, zoom, (ww, wh));
        let cam = FollowCam::new(lion.x, lion.y, vw, vh, ww, wh);

        wd.level = Some(level);
        wd.lion = Some(lion);
        wd.terrain = Some(terrain);
        wd.cam = Some(cam);
        Ok(wd)
    }
}

/// The run: the window side (`app`), the level it plays (`world`),
/// and the state of the run itself (`run`) — the player's held keys
/// and pending presses, the loop's clocks, the music intentions, and
/// where the run stands: title card, level, ending, through
/// [`RunState`]. `frame` and `on_key` dispatch on that state.
struct Game {
    app: App,
    world: World,
    /// Whether the player wants the level's tune (the `M` key). An
    /// intention, not a world state: a level with no module or a run
    /// with `--mute` simply never starts anything, and the key still
    /// records what the player wants for the levels that can.
    music_on: bool,
    /// Whether the deflation's OWN tune is on the speakers. A world
    /// state, not an intention like `music_on`: it is the edge between
    /// one frame of a deflation and the next that starts and stops that
    /// tune, and remembering the edge is what makes it exactly one ask
    /// (see [`sound::Sound::play_death_music`]).
    death_music: bool,
    left_held: bool,
    up_held: bool,
    down_held: bool,
    right_held: bool,
    jump_held: bool,
    /// X key currently down (the fight chain reads it, see
    /// `StepInput::use_held`).
    use_held: bool,
    jump_latch: bool,
    /// Tab press awaiting the next physics tick (equipment cycle).
    equip_latch: bool,
    /// X press awaiting the next physics tick (use the held tool).
    use_latch: bool,
    /// T press awaiting the next physics tick (let go with the fruit).
    throw_latch: bool,
    phys_acc: f32,
    phys_steps: u64,
    last: Instant,
    frame_count: u64,
    /// Parsed `--script` scenario, when given.
    script: Option<Script>,
    /// Where the run itself stands — the one answer `frame` and `on_key`
    /// dispatch from, replacing the `title`/`film`/`run_ended` Options and the
    /// `win_film` flag (docs/archive/REFACTOR-PLAN.md P3); `RunState::Menu`
    /// (P5) is the state a framed launch stands on before and between levels.
    run: RunState,
    /// Recorded ONCE by `main`, before anything can move: this launch
    /// is the game starting itself — no level named, no scenario
    /// measured, no picture asked for. That is what opens with the
    /// frame (ROADMAP v0.2's chain: start → intro screens → menu →
    /// level); every other launch keeps the chain it always had,
    /// which is why a run through `Game::empty` (the tests) says no.
    framed_start: bool,
}

/// The green title card in view: the cooked still as one texture,
/// its authored size (the original's 320×200 — the shape the card
/// keeps in any window), and the seconds it has held. A still has
/// no audio to end it, so the card's beat is this engine's, and
/// any key cuts it short like every authored cut does.
/// The menu in view: the entries the catalog lists (implemented =
/// listed), each with its OWN picture uploaded where it carries one
/// (`None` rows draw the game's black screen — index 0 of a card,
/// the screen black itself), the cursor, and the seconds it has
/// held: a still frame's only clock is the wall's, the same a title
/// card keeps.
struct MenuFrame {
    entries: Vec<menu::Entry>,
    cards: Vec<Option<(TexId, u32, u32)>>,
    cursor: usize,
    held: f32,
}

struct TitleShow {
    tex: TexId,
    w: u32,
    h: u32,
    held: f32,
}

/// Where the run stands — the state table `frame` and `on_key` dispatch from
/// (docs/archive/REFACTOR-PLAN.md P3). A state here decides only what the
/// window belongs to and what a key means. It never owns a clock: a deflation's
/// and a departure's rows are the lion's own state, exactly as the engine's law
/// has always had them, and the `Deflating` and `LevelEnd` arms are a mirror
/// derived from that fact — `sync_run_state` derives it at the top of every
/// frame and key, so asking the state and asking the lion answer the same. The
/// combinations the old Option flags could not reach (a deflation under a title
/// card or a film, a film before the departure) stay unreachable: one state at
/// a time IS what they now say.
enum RunState {
    /// No window, no level: the shape `Game::empty` stands on until
    /// `resumed` runs `init`. `frame` and `on_key` do nothing here
    /// that a worldless run could notice.
    Boot,
    /// The GAME's own boot screens stand in front of the window,
    /// before the first level: `queue` is what remains of the chain
    /// (`menu::chain`) and `film` the one in view, if any. Any fresh
    /// key takes down the screen it stands on — the skip-on-key law
    /// of every authored cut, the title card's exactly (no
    /// seen-first beat: these open the game, they do not follow a
    /// fight). When the queue runs out the menu takes the window.
    BootScreens {
        queue: Vec<std::path::PathBuf>,
        film: Option<films::FilmPlayer>,
    },
    /// The menu owns the window, before the first level and between
    /// them (see [`MenuFrame`] and the `menu` module): the list is
    /// the catalog, and keys mean the selection, not the world.
    Menu(MenuFrame),
    /// The level's green title card in front of the window (see
    /// `show_title` and [`TitleShow`]): the simulation waits and the
    /// card is the whole frame. A still has no audio to end it, so
    /// its beat — or any key — is all that says when it is read.
    TitleCard(TitleShow),
    /// The level owns the window: keys mean the world.
    Playing,
    /// A spent life's deflation holds the world: the fixed step runs
    /// only its countdown, and any fresh key is the state's own
    /// named way out (`A_DEAD(33)=|K_ANY`).
    Deflating,
    /// The level is ending in its OWN two parts: the departure inside
    /// the world (`asked` false, `film` None), then — asked once,
    /// the tick its rows run out — the level's ending film standing
    /// in front of the window (`film` Some). Nothing is let go until
    /// both are down.
    LevelEnd { asked: bool, film: Option<films::FilmPlayer> },
    /// The ending has fully played (or the run was a measurement and
    /// never framed one): the window may go.
    Ended,
}

impl Args {
    /// The bundle this run loads, always resolved by the time
    /// anything reads it: `--assets` as given, or the catalog's
    /// answer (`levels`) stamped into `main`.
    fn bundle(&self) -> &std::path::Path {
        self.assets
            .as_deref()
            .expect("the launch resolves the level before anything loads one")
    }
}

impl Game {
    /// A game before a level: no world, no window, no picture. This is what a
    /// run stands on while a title card speaks, and the state `main()` hands to
    /// the event loop — `init` is what makes it a level. Named, and the ONLY
    /// way to build a Game, so a field can never be initialized in one place
    /// and forgotten in another (docs/archive/REFACTOR-PLAN.md P1: this
    /// replaces the ~110-field literal `main()` hand-wrote).
    ///
    /// Every value here is a field's own default or a documented
    /// constant; the ones that look like choices are not choices:
    /// `zoom` is the launch's, resolved by `config::Launch` and
    /// handed over by `App::new`, the clocks and cycles are filled
    /// from the level by `World::load`, and `music_on` is the
    /// player's intention, which a muted run simply never acts on.
    fn empty(args: Args) -> Self {
        // Boot is the three parts' empty states: `App::boot` has no
        // window yet, `World::boot` has no level, and the run-flow
        // fields below are the state a run starts in. `App::new` and
        // `World::load`, run by `init`, are what make the first two
        // real.
        let world = World::boot(&args);
        Self {
            app: App::boot(args),
            world,
            music_on: true,
            death_music: false,
            left_held: false,
            up_held: false,
            down_held: false,
            right_held: false,
            jump_held: false,
            use_held: false,
            jump_latch: false,
            equip_latch: false,
            use_latch: false,
            throw_latch: false,
            phys_acc: 0.0,
            phys_steps: 0,
            last: Instant::now(),
            frame_count: 0,
            script: None,
            run: RunState::Boot,
            framed_start: false,
        }
    }

    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        // Two halves now, in the order that builds them: the frame first, then
        // the level it shows (docs/archive/REFACTOR-PLAN.md P3). Built as
        // locals and committed together at the end: a failed load leaves no
        // half-built window standing behind the error, exactly as the
        // single-body `init` this replaced never committed anything until
        // everything had been built. Everything the run runs by, resolved ONCE
        // in one order — code default, then the `--config` file, then the
        // command line (`config::Launch`). A file that cannot be honoured stops
        // the launch here, before a window exists.
        let args = self.app.args.clone();
        // A launch that starts the GAME itself — `framed_start`,
        // recorded by `main` — opens on the frame: the menu stands
        // before any level exists, and the level comes from a key
        // there (ROADMAP v0.2: "from process start, through
        // intro/menu, into a level"). `--shot` and every measured
        // run are NOT this, and keep today's chain.
        let framed = self.framed_start;
        // (the resolve names its own failures — config path or file
        // position — so no second prefix here)
        let launch = Launch::resolve(&args).map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut app = App::new(event_loop, args, &launch)?;
        let script = app
            .args
            .script
            .as_deref()
            .map(Script::parse)
            .transpose()
            .map_err(|e| anyhow::anyhow!("--script: {e}"))?;
        // The launch's rebindings replace the keys of the actions
        // they name, whole; every action they never mention keeps
        // the shipped binding (`keymap`).
        if !launch.rebindings.is_empty() {
            app.keys
                .rebind(launch.rebindings.clone())
                .map_err(|e| anyhow::anyhow!("config: {e}"))?;
        }
        let renderer = app
            .renderer
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("init: App::new first"))?;
        if framed {
            self.app = app;
            self.script = script;
            self.last = Instant::now();
            // The v0.2 chain: process start → the GAME's own boot
            // screens → the menu. No chain (a `--data` with none)
            // opens on the menu directly.
            self.start_boot_screens();
            return Ok(());
        }
        let (args, zoom) = (&app.args, app.zoom);
        let world = World::load(args, zoom, &launch.audio, renderer)?;
        self.app = app;
        self.script = script;
        self.world = world;
        // The level's tune starts with the level — and the level
        // starts when its title card comes down: a launch that will
        // open with the card holds the tune back until the card is
        // gone (it comes up as the card does). `--mute` left
        // `self.world.sound` with no tune to start, and the M key can
        // bring it back after.
        if self.music_on && !self.plays_films() {
            self.world.sound.play_music();
        }
        self.last = Instant::now();
        // The level exists: the run is standing on it. The title
        // gate below may raise the card over it.
        self.run = RunState::Playing;
        // A player who starts this game for real sees the level's OWN
        // green title card first — "ZARIA I pierwsze kroki", authored
        // in the level's own block and cooked into the bundle — and
        // the level waits for it: the simulation never runs a tick
        // while the card stands (see `frame`). A run carrying a
        // `--script` or a `--steps` count is a measurement of the
        // level, not a start of the game: those never frame themselves,
        // and every pinned scenario stays exactly the picture it was.
        if self.plays_films() {
            self.show_title();
        }
        Ok(())
    }

    fn on_key(&mut self, event: &KeyEvent, event_loop: &ActiveEventLoop) {
        let PhysicalKey::Code(code) = event.physical_key else { return };
        let down = event.state == ElementState::Pressed;
        log::debug!("key {code:?} {}", if down { "down" } else { "up" });
        // A held key is NOT a key press. X11-style auto-repeat sends a
        // fresh Pressed event for every repeat of a key being held, and
        // those repeats were skipping every cutscene the moment it
        // appeared (the user, 2026-11-30: winning with a hand still on
        // the attack key ended the flight film before its first frame —
        // "saw the grab, no film"). Only a key that was not already
        // down counts as the press that takes a screen down.
        let fresh = down && !event.repeat;
        // A spent life is deflating (`A_DEAD(33)=|K_ANY`): the state's
        // own named way out is any key at all, and it belongs to the
        // deflation alone — the key that skips it is not also a jump.
        // The same state table `frame` dispatches from: the state
        // says what a key MEANS. A deflation's key is its record's
        // own exit and belongs to it alone — the key that skips a
        // cut is not also a jump.
        self.sync_run_state();
        // The ENDING film's one protection first, while the borrow is
        // one expression: it must be SEEN for the launch's ending
        // beat (`config::Launch::ending_beat`) before any key may
        // take it down (see the chain below).
        let end_film_unseen = matches!(
            &self.run,
            RunState::LevelEnd { asked: true, film: Some(f) }
                if f.held_secs() < self.app.launch.ending_beat
        );
        match self.run {
            // A boot screen is an authored cut like every other:
            // any NEW key takes it down and asks for the next
            // (held-key repeats are not presses — same law as the
            // title card's).
            RunState::BootScreens { .. } => {
                if fresh {
                    self.skip_boot("skipped");
                }
                return;
            }
            // The menu owns the window and its keys mean the
            // selection — the shipped map read for this state
            // (`menu`): the move keys move the cursor, the jump key
            // (Space, its only shipped binding) starts, Escape quits.
            // Nothing unmapped is heard here.
            RunState::Menu(_) => {
                if down && !event.repeat {
                    match self.app.keys.action(code) {
                        Some(KeyAction::MoveUp) => self.menu_cursor(true),
                        Some(KeyAction::MoveDown) => self.menu_cursor(false),
                        Some(KeyAction::Jump) => self.start_selected(),
                        Some(KeyAction::Quit) => event_loop.exit(),
                        _ => {}
                    }
                }
                return;
            }
            RunState::Deflating => {
                if fresh {
                    if let Some(lion) = &mut self.world.lion {
                        lion.skip_deflation();
                    }
                    // The hand-off goes through the mirror, not around
                    // it: the end of the last deflation means the MAIN
                    // MENU (P5), and the mirror is the one place that
                    // knows whether the lion's state still says
                    // deflating.
                    self.sync_run_state();
                }
                return;
            }
            // The title card is read or skipped, never watched through
            // with the world running underneath: any key takes it down,
            // as the original's chain lets you push through its screens.
            RunState::TitleCard(_) => {
                if fresh {
                    self.finish_title("skipped");
                }
                return;
            }
            // A film is played or skipped, never watched through with
            // the world running underneath: any key ends the one that
            // stands, as the original's chain lets you push through
            // its films — except the level's ENDING film, which gets
            // seen for at least a beat first: it starts seconds after
            // a fight the player is still pressing keys through, and
            // it is the level's last picture. This engine's number,
            // not a record's.
            RunState::LevelEnd { film: Some(_), .. } => {
                if fresh && !end_film_unseen {
                    self.finish_film("skipped");
                }
                return;
            }
            _ => {}
        }
        // The map, as data (`keymap`): this answers what the physical
        // key MEANS; what an intent DOES stays here, at the state it
        // changes. Every condition below is exactly the one the old
        // `match code` arm carried for that key — held, edge
        // (`!event.repeat`), or press-and-latch.
        let Some(action) = self.app.keys.action(code) else {
            return;
        };
        match action {
            // Walk and climb keys: the key's STATE is everything the
            // fixed step reads.
            KeyAction::MoveLeft => self.left_held = down,
            KeyAction::MoveRight => self.right_held = down,
            KeyAction::MoveUp => self.up_held = down,
            KeyAction::MoveDown => self.down_held = down,
            KeyAction::Jump => {
                self.jump_held = down;
                // Latch the press for the fixed step to consume: winit
                // delivers events between frames, physics runs in ticks
                // (`platformer` skill: record in Update, consume on tick).
                if down {
                    self.jump_latch = true;
                }
            }
            // The equipment cycle is an edge action (see
            // `KeyAction::Equip`): one switch per press.
            KeyAction::Equip => {
                if down && !event.repeat {
                    self.equip_latch = true;
                }
            }
            // The tool key: a press edge, and the hand stays on the
            // key (see `KeyAction::Use` — the `K_FIRE` law).
            KeyAction::Use => {
                self.use_held = down;
                if down && !event.repeat {
                    self.use_latch = true;
                }
            }
            // The throw key: a press only (see `KeyAction::Throw`).
            KeyAction::Throw => {
                if down && !event.repeat {
                    self.throw_latch = true;
                }
            }
            KeyAction::ToggleGround => {
                if down {
                    self.app.show_ground = !self.app.show_ground;
                }
            }
            KeyAction::ToggleBackdrop => {
                if down {
                    self.app.show_bg = !self.app.show_bg;
                    log::info!("background layers: {}", if self.app.show_bg { "on" } else { "off" });
                }
            }
            KeyAction::ZoomOut => {
                if down {
                    self.app.zoom = match self.app.zoom {
                        z if z > 4.0 => 4.0,
                        z if z > 2.0 => 2.0,
                        _ => 1.0,
                    };
                    self.set_view();
                }
            }
            KeyAction::ZoomIn => {
                if down {
                    self.app.zoom = match self.app.zoom {
                        z if z < 2.0 => 2.0,
                        z if z < 4.0 => 4.0,
                        _ => 6.0,
                    };
                    self.set_view();
                }
            }
            KeyAction::ResetLion => {
                if down {
                    self.reset_lion();
                }
            }
            // The WINDOW's shape and nothing else (see
            // `KeyAction::ToggleFullscreen`).
            KeyAction::ToggleFullscreen => {
                if down && !event.repeat
                    && let Some(window) = self.app.window.as_ref()
                {
                    let go = window.fullscreen().is_none();
                    window.set_fullscreen(
                        go.then_some(winit::window::Fullscreen::Borderless(None)),
                    );
                    log::info!("fullscreen: {}", if go { "on" } else { "off" });
                }
            }
            // The tune's own switch — sound, and sound never touches
            // the simulation (see `KeyAction::ToggleMusic`).
            KeyAction::ToggleMusic => {
                if down && !event.repeat {
                    self.music_on = !self.music_on;
                    if !self.world.sound.has_music() {
                        log::info!("music: this level names no tune");
                    } else if self.music_on {
                        self.world.sound.play_music();
                        log::info!("music: the level's tune plays again");
                    } else {
                        self.world.sound.stop_music();
                        log::info!("music: the level's tune is hushed");
                    }
                }
            }
            KeyAction::Quit => event_loop.exit(),
        }
    }

    /// The follow camera's view for the CURRENT zoom — and for nothing
    /// else. A window resize never comes through here: what the player
    /// sees is the zoom's (see `view::view_size`), so reshaping or
    /// fullscreening the window cannot move it.
    fn set_view(&mut self) {
        let Some(level) = self.world.level.as_ref() else { return };
        let (ww, wh) = world_size(level);
        let (vw, vh) = cam_view(self.app.args.world_view, self.app.zoom, (ww, wh));
        if let Some(cam) = self.world.cam.as_mut() {
            cam.set_view_size(vw, vh, ww, wh);
        }
    }

    fn reset_lion(&mut self) {
        let (Some(lion), Some(level)) = (&mut self.world.lion, &self.world.level) else { return };
        let (sx, sy) = spawn_point(&self.app.args, level);
        lion.respawn(sx, sy);
    }

    /// One frame of the run, in the order the parts already had it:
    /// a title card or a film standing in front of the window IS the
    /// frame; otherwise the fixed step runs, a spent life's audio
    /// edges are answered, the picture advances on the step's clock,
    /// the camera follows, the sprites are built, the window is given
    /// them, and a finished run does its last thing with the picture.
    fn frame(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();

        // The state table. A title card or a film standing in front
        // of the window IS the frame: no input reaches the world, no
        // physics runs, the level is not drawn; updating `last` above
        // keeps the first world frame after a cut honest about time,
        // and nothing accumulated while the cut spoke. `Playing`,
        // `Deflating` and `LevelEnd`-without-a-film all fall through
        // to the world below — deflation's frozen step and the
        // ending's unhurried one are the fixed step's own business
        // (`physics_tick`, `sim_stop`), not extra states of the loop.
        self.sync_run_state();
        match self.run {
            RunState::Boot => return,
            RunState::BootScreens { .. } => {
                self.frame_boot();
                return;
            }
            RunState::Menu(_) => {
                self.frame_menu(dt);
                return;
            }
            RunState::TitleCard(_) => {
                self.frame_title(dt);
                return;
            }
            RunState::LevelEnd { film: Some(_), .. } => {
                self.frame_film();
                return;
            }
            _ => {}
        }

        // Read before the field borrows below, and ONCE: the step the
        // run stops on must be the same number the loop stops at and
        // `done()` reports (see `sim_target`). One exception, said
        // once and read by both: a run whose level is ENDING must
        // finish that ending — the departure is rows of the same
        // fixed step, so a boundary landing mid-flight would freeze
        // the level's own last picture (see `ending_level`).
        let sim_stop = if self.ending_level() {
            u64::MAX
        } else {
            sim_target(self.app.args.steps.as_ref(), self.script.as_ref())
        };
        if self.world.level.is_none() || self.world.lion.is_none() || self.world.cam.is_none() {
            return;
        }

        // The phases of one frame, each asked of the state it owns.
        // --- simulate on the fixed 120 Hz step (`physics-tuning` skill:
        // forces and collisions only ever run at the fixed dt; rendering
        // presents once per vsync and never feeds the simulation).
        let before_steps = self.phys_steps;
        self.physics_tick(dt, sim_stop);
        // Re-derive the run's state right here, not only at the top
        // of the next frame: a deflation or a departure can start or
        // end INSIDE the loop above, and the code this replaced
        // re-probed the lion live at every read below it. Stale by
        // one frame, `ending_level()` lies to `done()` and a
        // `--steps` run whose last step is exactly the tick the level
        // ends on lets go of the window mid-departure — the guard
        // the comment above `sim_stop` promises.
        self.sync_run_state();
        self.death_music_audio();
        // Everything below this line — the lion's rows, every animal's,
        // the water of a fall, the armor's lens, the camera — belongs to
        // the world the loop above just ran, so it advances by exactly how
        // far that loop got. This is NOT a detail: paced by the wall
        // clock of the frame loop, the same scenario animated at the
        // frame rate of the machine, so two runs of one `--steps`
        // scenario ended on different pictures (which quietly broke the
        // promise `--steps` makes in its own help text — "what the
        // picture shows at step N is the same in every run" — and made
        // a hitch or a 144 Hz panel change how the game looks: the walk
        // tempo, a boulder's roll, a struck animal's blink among them).
        // On this clock the picture is a function of the simulation, and
        // `dt` keeps exactly one job: feeding the accumulator above.
        // Counted off `phys_steps`, not off `steps`: one float multiply
        // of the whole count is exact where summing `PHYS_DT` per step
        // drifts, so one frame of 6 steps and two frames of 3 give the
        // identical animation time to the bit.
        let sim_dt = (self.phys_steps - before_steps) as f32 * PHYS_DT;
        let Some((action, frame_idx)) = self.advance_playback(sim_dt) else {
            return;
        };
        self.follow_camera(sim_dt, action);
        let Some((camera, sprites, armor_lens)) = self.build_frame(action, frame_idx, sim_dt)
        else {
            return;
        };
        if !self.present(&camera, &sprites, &armor_lens) {
            return;
        }

        self.frame_count += 1;
        self.check_run_end(&camera, &sprites, &armor_lens);
    }

    /// The fixed step, as many ticks as this frame's time and the
    /// run's bound allow. Each tick reads the one-shot keys, steps the
    /// lion into the level, steps everything the world answers to, and
    /// only then counts the tick.
    fn physics_tick(&mut self, dt: f32, sim_stop: u64) -> u64 {
        self.phys_acc += dt;
        let before_steps = self.phys_steps;
        let mut steps = 0;
        while self.phys_acc >= PHYS_DT && steps < 8 && before_steps + steps < sim_stop {
            // The level WAITS for a spent life, exactly as the
            // original's black death scene waits: animals, water and
            // every prop hold their places while he deflates — only
            // his state's own countdown steps (its early return is
            // the whole step). The step counter still moves: the cut
            // costs a measured run its real seconds, which is what
            // the README's scenario notes say to budget for.
            if self.world.lion.as_ref().is_some_and(|l| l.deflating()) {
                if let (Some(level), Some(lion), Some(terrain)) =
                    (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
                {
                    let (ww, _) = world_size(level);
                    lion.step(&StepInput::default(), terrain, ww);
                }
                self.phys_steps += 1;
                self.phys_acc -= PHYS_DT;
                steps += 1;
                continue;
            }
            let input = self.tick_input();
            self.step_lion(&input);
            self.step_bodies();
            self.step_verbs(&input);
            self.step_machines();
            self.tick_audio_edges();
            self.phys_steps += 1;
            self.phys_acc -= PHYS_DT;
            steps += 1;
        }
        if steps == 8 {
            // After a long hitch, drop time rather than spiral into it.
            self.phys_acc = 0.0;
        }
        steps
    }

    /// Which way the keys point THIS tick: the one-shot latches read
    /// and cleared, the held flags read as they are, the scripted
    /// run's own record answering when there is one.
    fn tick_input(&mut self) -> StepInput {

        // Field-by-field borrows: input flags and world state are disjoint.
        let dir = if self.app.args.auto_walk {
            1
        } else {
            (self.right_held as i32) - (self.left_held as i32)
        };
            // `take_presses`). They are read here, not stored: the use key
            // once stayed latched, and one press of X then worked every
            // stone the lion walked up to.
            let (jump_pressed, equip_pressed, use_pressed, throw_pressed) = take_presses(
                &mut self.jump_latch,
                &mut self.equip_latch,
                &mut self.use_latch,
                &mut self.throw_latch,
            );
            let input = if let Some(sc) = &self.script {
                sc.input_at(self.phys_steps)
            } else if self.app.args.auto_walk {
                // Walk right, jump in a regular rhythm (headless smoke).
                StepInput {
                    dir: 1,
                    push: 1,
                    jump_pressed: self.phys_steps % 90 == 60,
                    jump_held: self.phys_steps % 90 >= 60 && self.phys_steps % 90 < 100,
                    up: false,
                    down: false,
                    equip_pressed: false, use_pressed: false, throw_pressed: false,
                    use_held: false,
                }
            } else {
                StepInput {
                    dir,
                    push: dir,
                    jump_pressed,
                    jump_held: self.jump_held,
                    up: self.up_held,
                    down: self.down_held,
                    equip_pressed,
                    use_pressed,
                    throw_pressed,
                    use_held: self.use_held,
                }
            };
            // Which way those keys point. Answered once, here, before
            // anything reads them, and nowhere else (`steer_input`).
        steer_input(&self.world.powers, input)
    }

    /// The lion into the level: the climbable, the water and the
    /// chisel box offered first, then his own step, then the level's
    /// word for each state the step opened, then the shore the flow
    /// keeps out of reach. The equip edge is answered here too, since
    /// that is where `lion` is borrowed to take the tool out of his
    /// hand. (Asking terrain here and not in `step_verbs` matches how
    /// the old loop body was nested; `init` sets level, lion, terrain
    /// and camera together or the run never draws a frame, so the two
    /// guards are one condition in practice.)
    fn step_lion(&mut self, input: &StepInput) {
        let (Some(level), Some(lion), Some(terrain)) =
            (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
        else {
            return;
        };
        let (ww, _) = world_size(level);
            if input.equip_pressed {
                let before = self.world.inventory.selected();
                self.world.inventory.cycle_selected();
                if before.is_some() && before != self.world.inventory.selected() {
                    // The tool out of his hand: the wind-up's other named
                    // exit, `A_KAMIEN_PR(1)=!K_F3` / `A_KILOF_PR(1)=!K_F4`.
                    // Whatever was in his hand, this key takes it away, so
                    // the pose that was holding it out stops with it.
                    lion.end_wind();
                }
                log::info!("equipment: {}", self.world.inventory.selected().map_or("none", ItemKind::label));
            }
                let from_x = lion.x;
                // The climbable is offered WITH the clock of the pose that
                // draws it: the climb then rises one pull per cycle of
                // those rows, so a hand keeps the grip it took
                // (`Lion::set_climb`, `lion::CLIMB_PULL_PX`).
                let zone = climb_zone(&self.world.gadgets, level, lion);
                // The climbable is offered WITH the pace it is taken at:
                // what the prop's own pose draws, never below the speed
                // this level's own data asks of a climb — its ladder
                // pose draws 31 px/s and that was called too slow, its
                // rope draws 59 and is left exactly there. The poses
                // keep their authored clocks in both cases
                // (`climb_pace_px_per_s` + `offered_climb_pace` →
                // `Lion::set_climb`).
                let pose = if zone.is_some_and(|z| z.rope) {
                    &self.world.rope_timeline
                } else {
                    &self.world.ladder_timeline
                };
                let pace = pose
                    .as_ref()
                    .map_or(0.0, |tl| offered_climb_pace(&level.manifest, tl));
                lion.set_climb(zone, pace);
                // The level's water, offered like a climbable is: the
                // lion's own states decide when he goes into it. Every
                // fall that still runs is part of that water this tick.
                lion.set_water(water_this_tick(self.world.water_box, &self.world.water, &self.world.falls));
                // And the level's place for the pickaxe, offered the same
                // way: the box decides when the lion's own state answers.
                lion.set_chisel(self.world.chisel_zone);
                // His own verbs, and the level's water: read as edges of
                // states the simulation already runs, so nothing here
                // decides whether a verb happened. Captured before the
                // step because the step is what changes them.
                let was = (lion.in_jump(), lion.diving(), lion.diving_out());
                lion.step(input, terrain, ww);
                // And answered with the level's OWN word for each, which
                // is the row its sound list names: row 1 is `jump.wav`;
                // row 4 is `wpad.wav` — "fall in", the same word the
                // authored `A_WPAD` this state is made of; and row 25 is
                // `lewzwody.wav` = `lew` + `wody`, the lion in the water,
                // which is the state `A_WYJSCIE` (the way out) actually
                // is. That last row is also the one row of the list asked
                // for a LOWER rate than the rest (13 400 against 16 400):
                // the sound of him in the water is pitched down, and the
                // asked-rate law in `sound` is what makes that audible
                // rather than a number in a manifest.
                if !was.0 && lion.in_jump() {
                    self.world.sound.play("jump.wav");
                }
                if !was.1 && lion.diving() {
                    self.world.sound.play("wpad.wav");
                }
                if !was.2 && lion.diving_out() {
                    self.world.sound.play("lewzwody.wav");
                }
                // The pickaxe at the rock: once per PULL, not once per
                // press. `A_KILOF`'s rows loop (`GOTO_REL 3`) and every
                // pass of them is one pull at the rock — the state's own
                // log says "N px a pull" — and row 8 of the level's list
                // is `kilof.wav`, named for the class this level puts that
                // tool under (`KILOF`), 108 ms long: one chip. Playing it
                // at the press and nowhere else is what made a five-pull
                // climb sound like one tap. And it is asked at the BLOW,
                // not the pass opening: the state's `m` word row is the
                // row that commands the lift and draws the pickaxe fully
                // into the rock, and its art cycles the retained rows at
                // uniform steps — so that row, `ChiselPass::chop`, IS the
                // visible blow. Asked at the opening, the chip rang 0.8 s
                // before the picture hit the wall (2026-11-30).
                if lion.just_chopped() {
                    self.world.sound.play("kilof.wav");
                }
                // Both water states end only at their own length
                // (`AC_BREAK_NEXT`), and the last one hands to `A_DRAP` —
                // the pose this engine already runs as the lion's ordinary
                // ground state, so the hand-back is the platformer taking
                // him again. Said out loud because it is where the level's
                // authored chain stops being the only thing running.
                if self.world.prev_diving_out && !lion.diving() {
                    log::info!(
                        "A_WYJSCIE ends after its {} rows: the lion is at ({:.0},{:.0}), {} px above the ground it can find",
                        lion.dive_done(),
                        lion.x,
                        lion.y,
                        terrain
                            .support(lion.x, lion.y, 12.0)
                            .map_or(-1.0, |(_, y)| y - lion.y)
                    );
                }
                self.world.prev_diving_out = lion.diving_out();
                // Running water keeps the shore out of reach: a step
                // into the flow is refused (a step out of it never is).
                if let Some(water) = &self.world.water
                    && !water.allows_step(from_x, lion.x, lion.y) {
                    lion.x = from_x;
                    lion.vx = 0.0;
                }
    }

    /// The bodies that answer to the lion's position: his animals,
    /// what they carry, what is in the air, the level's machinery and
    /// what the ground hands over.
    fn step_bodies(&mut self) {
        let (Some(level), Some(lion), Some(terrain)) =
            (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
        else {
            return;
        };
        let lion_pos = (lion.x, lion.y);
        let (_, wh) = world_size(level);
                // The level's ending is a cutscene: while the departure
                // runs, no animal chases or bites a lion who has left the
                // level. Only `Lion::start_departure` opens that window,
                // and only the level's last animal closes it.
                if !lion.departing() && !lion.departed() {
                    for c in &mut self.world.creatures {
                        c.step(PHYS_DT, terrain, lion_pos, lion.grounded(), wh);
                    }
                    // …and the animals that carry one let go of it at the
                    // row their own reach opens on. An egg is the level's
                    // own `POCISK` body — the art, the smoke and the cost
                    // come from the record the animal's line named — and
                    // what it is aimed at is the lion it was thrown at.
                    step_animal_throws(
                        &mut self.world.creatures,
                        &self.world.ammo,
                        &mut self.world.thrown,
                        &mut self.world.throw_id,
                        &level.manifest.objects,
                    );
                }
                // …and what is in the air meets them: a thrown body is a
                // body of the level's own `POCISK` class, flying its
                // record's launch, reaching with the window its rows arm.
                let hit_len = self.world.fight.as_ref().map_or(1, |f| f.hit_len).max(1);
                step_throws(
                    &mut self.world.thrown,
                    &mut self.world.creatures,
                    lion,
                    lion_body(level, lion, self.world.inventory.selected()),
                    hit_len,
                    &self.world.powers,
                    level,
                    terrain,
                    &self.world.sound,
                );
                tick_gadgets(&mut self.world.gadgets, level, lion, &self.world.sound);
                for it in &mut self.world.items {
                    if it.collect(lion.x, lion.y) {
                        let held = self.world.inventory.add(it.kind);
                        if let Some(i) = it.src_index {
                            self.world.hidden_objects.push(i);
                            // What the pickup sounds like is the level's
                            // answer for that object (`pickup_sound`):
                            // the tools name a row on their own member
                            // lines, the fruit names none and takes the
                            // level's sample for the art it is drawn with.
                            match pickup_sound(it.kind, level.manifest.objects[i].sound) {
                                Pickup::Authored(n) => self.world.sound.play_index(n),
                                Pickup::Named(name) => self.world.sound.play(name),
                                Pickup::Silent => {}
                            }
                            // An authored group is ONE set: picking up
                            // the tool takes its GWIAZDKI sparkles too.
                            self.world.hidden_objects
                                .extend(items::group_siblings(&level.manifest.objects, i));
                        }
                        log::info!(
                            "collected {} at ({:.0},{:.0}) — holding {held}",
                            it.kind.label(),
                            it.x,
                            it.y
                        );
                    }
                }
    }

    /// His verbs, answered in the level's own order: the use key
    /// (attack, then the rock, then a stone, then the tool held out),
    /// the throw key, and the boulder coming loose at its row.
    fn step_verbs(&mut self, input: &StepInput) {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return;
        };
                // The level's own machinery, last: it answers what the
                // lion did this tick. The use key starts the authored
                // stone gesture; the boulder comes loose at the row of
                // that gesture where its art has the stick bite.
                if input.use_pressed && self.world.pry_target.is_none() && !lion.chiselling() {
                    // A weapon in hand answers first: his own attack state.
                    // The pose is the one his script's raisers describe —
                    // `A_FIGHT(1)=K_FIRE,K_F1` on the ground, `A_FIGHT_DOWN
                    // (1)=…,K_DOWN,…` with Down held, `A_FIGHT_UP(1)=…,
                    // K_GEN1,…` on air — and the hand is the weapon he holds.
                    let fought = start_fight(
                        lion,
                        &self.world.fight,
                        &self.world.inventory,
                        input.down,
                        &mut self.world.active_fight,
                    );
                    if !fought {
                        // The pickaxe into the rock is asked NEXT: where the
                        // level's `KILOF_PL` box answers, that same key is
                        // `A_KILOF` — his own state, raised by that box and
                        // named for that tool (`A_KILOF(1)=K_FIRE,AC_KILOF,
                        // K_F4`) — and not a gesture at a stone.
                        if !start_chisel(lion, &mut self.world.inventory) {
                            let pry = self.world.pry_ticks;
                            self.world.pry_target = start_pry(
                                &self.world.boulders,
                                level,
                                lion,
                                &mut self.world.inventory,
                                pry,
                                &self.world.sound,
                            );
                            if self.world.pry_target.is_none() {
                                // Neither the rock nor a stone is here. His
                                // script's own second answer to this very
                                // press: the tool held out (`A_KAMIEN_PR`
                                // with the stick, `A_KILOF_PR` with the
                                // pickaxe) until the key is let go.
                                start_wind(lion, &self.world.wind_ups, &self.world.inventory);
                            }
                        }
                    }
                } else if lion.fight_queued()
                    && start_fight(
                        lion,
                        &self.world.fight,
                        &self.world.inventory,
                        input.down,
                        &mut self.world.active_fight,
                    )
                {
                    // A press made in the middle of a swing, answered now
                    // that the machete is back in the bag: the chain was
                    // never cut, and the player who pressed twice gets two
                    // swings (see `Lion::fight_queued`).
                    lion.fight_press_spent();
                    log::info!("the buffered press answers with the next swing");
                }
                // The throw key: his own `A_RZUT`, which his script
                // raises on `K_ALT` out of the standing states. What he
                // throws is the fruit in the bag, whatever his hand holds
                // — the record writes no tool condition and no
                // ammunition rule, so the bag is where "he has nothing to
                // throw" is answered. The fruit is NOT spent at the
                // press: it is spent at the row its own picture lets go,
                // so a throw cut short by a blow costs nothing.
                if input.throw_pressed && self.world.throw_rows > 0 {
                    start_throw(lion, &mut self.world.inventory, self.world.throw_rows);
                }
                if lion.throwing()
                    && lion.throw_done() == self.world.throw_release_rows
                    && let Some(record) = &self.world.throw_record
                {
                    if self.world.inventory.spend_fruit() {
                        let (hx, hy) = throw_hand(lion);
                        let id = self.world.throw_id;
                        self.world.throw_id += 1;
                        self.world.thrown.push(Thrown::new(record, (hx, hy), lion.facing, id));
                        // Row 7 is `rzut.wav` — `rzut`, "throw": the level's
                        // word for the act, and the act is this row, the one
                        // its own art has no fruit in.
                        self.world.sound.play("rzut.wav");
                        log::info!(
                            "the fruit leaves his hand at ({hx:.0},{hy:.0}): tick {} of the \
                             throw, the row its art has no fruit in it",
                            self.world.throw_release_rows
                        );
                    } else {
                        log::debug!(
                            "the hand opens on nothing at ({:.0},{:.0}): the bag is empty",
                            lion.x,
                            lion.y
                        );
                    }
                }
                if let Some(target) = self.world.pry_target {
                    if lion.pry_done() >= self.world.pry_push_ticks
                        && let Some(b) = self.world.boulders.iter_mut().find(|b| b.src_index == target)
                        && let Some(obj) = level.manifest.objects.get(target)
                        && b.release(obj)
                    {
                        log::info!("boulder at ({:.0},{:.0}) pried loose", b.x, b.foot_y);
                    }
                    if !lion.prying() {
                        self.world.pry_target = None;
                    }
                }
    }

    /// The level's machinery: falls, the lake, the boulders rolling,
    /// and what the lake answers when it stops flowing.
    fn step_machines(&mut self) {
        // The level's water pace, resolved once at load — taken
        // before the terrain borrow, like every read of a number.
        let column_speed = self.world.water_speed;
        let (Some(level), Some(terrain)) = (&self.world.level, &mut self.world.terrain) else {
            return;
        };
        let (_, wh) = world_size(level);
                if step_machinery(
                    &mut self.world.boulders,
                    &mut self.world.falls,
                    &mut self.world.water,
                    column_speed,
                    terrain,
                    &level.manifest,
                    wh,
                ) && self.world.water.as_ref().is_some_and(|w| !w.flowing())
                {
                    lake_answers_what_it_held(
                        &mut self.world.creatures,
                        &mut self.world.waiting_creatures,
                        &mut self.world.balloons,
                        &mut self.world.waiting_balloons,
                        &mut self.world.hidden_objects,
                    );
                }
    }

    /// The level heard and answered where it stands: the falls by
    /// distance, the power-ups' clocks, the fight's blow, the blade's
    /// row, and a life spent at the bottom of the map.
    fn tick_audio_edges(&mut self) {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return;
        };
            // The level's water, heard WHERE IT IS. There is ONE row for it
            // — `wodospad`, "waterfall", and `ZWODOSPD` is the class this
            // level places — for three authored columns, so it is one
            // standing sound, aimed at the nearest column that still flows
            // and turned down by how far off that water is (`sound::carry`:
            // full at 150 px, silence past 450, a slope between). At the
            // lion's own start the nearest water is 1 040 px away and the
            // falls are not heard at all; walking down to the pool is a
            // rise. Asking from the state every tick is the shape:
            // `stand`/`stand_off` are idempotent, so nothing here hunts the
            // tick a column was plugged and the sound cannot drift out of
            // step with the water. The lake has no row of its own in this
            // level's list, so the pool stays silent, and that is the
            // level's silence, not a gap here.
            let nearest = self.world.falls
                .iter()
                .filter(|f| f.flowing())
                .map(|f| f.water_distance(lion.x, lion.y))
                .min_by(f32::total_cmp);
            match nearest {
                Some(px) => self.world.sound.stand("wodospad.wav", sound::carry(px)),
                None => self.world.sound.stand_off("wodospad.wav"),
            }
            // The fight, then the balloons, the question-mark boxes and
            // the crowns, answered once both bodies have moved this tick.
            // The clocks of what the boxes handed over run on the same
            // fixed step, and a power-up that has run out is reported:
            // the player is meant to see it go.
            for gone in self.world.powers.tick() {
                log::info!("the lion is no longer under {}", gone.label());
            }
            step_fight(
                lion,
                &mut self.world.creatures,
                self.world.fight.as_ref(),
                &mut self.world.active_fight,
                &mut self.world.balloons,
                &mut self.world.surprises,
                &mut self.world.draw,
                &mut self.world.powers,
                &mut self.world.crowns,
                &mut self.world.inventory,
                &mut self.world.object_anims,
                &mut self.world.hidden_objects,
                &mut self.world.left_behind,
                &mut self.world.lives,
                &mut self.world.checkpoint,
                self.world.departure_ticks,
                self.world.death_ticks,
                &self.world.sound,
                level,
            );
            // The swing, at the row the state armed it. `Lion::fight_hit_open`
            // is the window the original's one law of damage opens
            // (`ATC_ON`…`ATC_OFF`), so its first tick IS the blow landing,
            // not a drawing detail — and row 0 of the level's list is
            // `miecz.wav`: `miecz`, sword. ENGINE READING: ZARIA.01's list
            // carries one row for a blade and no row for the machete or the
            // packa by name, and those are the two blades this level puts in
            // his hand, so the blade row answers the blade's blow. The other
            // blade-adjacent row, `metal` (1.64 s, a flat envelope), stays
            // unbound: nothing in the level or the code says what rings like
            // that, and guessing would be the engine's sound, not the level's.
            if !self.world.prev_hit_open && lion.fight_hit_open() {
                self.world.sound.play("miecz.wav");
            }
            self.world.prev_hit_open = lion.fight_hit_open();
            // Falling out of the bottom of the map is answered on the
            // tick it happens, like every other part of the world here.
            // It used to sit below the loop — once per FRAME — so the
            // lion kept falling for a few more steps on a slow frame
            // than on a fast one, and two runs of one `--steps`
            // scenario ended on different states with the same step
            // count (measured: the same `--script w6` from (300,650)
            // fell below the map at step 700 in both runs, was answered
            // at step 149 in one and 150 in the other, and their lion
            // ended 0.2 px apart at step 1100).
            if lion.fell_out_of_the_world(death_line(level)) {
                // Out of the world is not a free trip back: it costs the
                // life, exactly as running out of energy does, and the
                // reference is plain that this is the shipped law — its
                // own self-test on THIS level walks five falls and prints
                // `4,3,2,1,0` and then ends the run. Before this the pit
                // took nothing, so the level's one lethal feature was a
                // lift, and the lives the interface counts never moved.
                let (cx, cy) = self.world.checkpoint;
                lose_a_life(
                    &mut self.world.lives,
                    lion,
                    (cx, cy),
                    "down out of the level",
                    self.world.death_ticks,
                );
            }
    }

    fn death_music_audio(&mut self) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        // THE EDGES OF A SPENT LIFE OWN THE SPEAKERS (the user,
        // 2026-11-30: the deflation "should mute all other and play
        // own"). The tune a lost life plays starts the frame a life is
        // spent and is taken away the frame the deflation ends — by its
        // own rows or by the key that skips it — and while it runs
        // nothing else is asked: the step loop above takes its
        // deflating branch and asks for no water, no animal and no tune,
        // and `play_death_music` takes away the standing voices that
        // were already running. What plays afterwards is what the game
        // states from the world's state on every frame anyway — the
        // level's tune if the player has it on, the water of the nearest
        // fall — so nothing here is restored, only stopped.
        let deflating = lion.deflating();
        if deflating != self.death_music {
            self.death_music = deflating;
            if deflating {
                // The cut is heard with a tune of its own, so its rows
                // are given as much of their own loop as that tune needs
                // — the picture and the music end together, and every row
                // keeps the duration it was written with. Without a tune
                // the cut is the state's rows and nothing changes.
                if let Some(rows) = self.world.death_rows.clone() {
                    let tuned = stretch_deflation(&rows, self.world.sound.death_seconds().unwrap_or(0.0));
                    if tuned.timeline.len() > rows.timeline.len() {
                        let rows_count = tuned.timeline.len();
                        self.world.death_ticks = rows::state_ticks(&tuned, rows::TIME_FEED_SCALE);
                        self.world.death_seconds = self.world.death_ticks as f32 * PHYS_DT;
                        self.world.death_timeline = Some(tuned);
                        lion.start_deflating(self.world.death_ticks);
                        log::debug!(
                            "the deflation is held to its own tune: {} rows over {:.1} s",
                            rows_count,
                            self.world.death_seconds
                        );
                    }
                }
                self.world.sound.play_death_music();
            } else {
                log::debug!(
                    "the deflation is over: {} rows in {:.1} s",
                    self.world.death_timeline.as_ref().map_or(0, |t| t.timeline.len()),
                    self.world.death_seconds
                );
                self.world.sound.stop_death_music();
                if self.music_on {
                    self.world.sound.play_music();
                }
            }
        }
    }

    /// The picture of the world the step just ran: the lion's authored
    /// rows, then every animal's playback, on the step's clock. Returns
    /// the ACTION the step left him in and the animator's row — the
    /// draw pass draws THAT action's picture, whatever the sit trigger
    /// below may have started since: the sit's own rows begin on the
    /// NEXT frame, exactly as the one `action` read had it before this
    /// was split into phases.
    fn advance_playback(&mut self, sim_dt: f32) -> Option<(Action, usize)> {
        if self.world.lion.is_none() || self.world.level.is_none() {
            return None;
        }
        // --- animation follows the physical state
        // ONE read, before anything here may change a state: the sit
        // trigger starts `A_TO_BOR` and the radio answers the sit, but
        // neither may decide which picture THIS frame draws.
        let action = self.world.lion.as_ref().map(|l| l.action()).unwrap_or(Action::Idle);
        self.tick_sit_trigger(sim_dt);
        self.tick_radio();
        self.restart_fresh_pose(action);
        let (timeline, anim_dt) = self.lion_playback(action, sim_dt);
        let frame_idx = self.set_lion_playback(action, timeline, anim_dt);
        self.tick_creature_playback(action, sim_dt);
        Some((action, frame_idx))
    }

    /// `[A_DRAP]`'s own rows ending is what starts the sit: the
    /// standing state's clock running out raises `A_TO_BOR`.
    fn tick_sit_trigger(&mut self, sim_dt: f32) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        let action = lion.action();
        // ENGINE LAW, with the level's own number in it: `[A_DRAP]` raises
        // `A_TO_BOR` on `AC_TIME` — the standing state's clock running out
        // — and that clock is its rows, so the wait is one pass of
        // `[A_DRAP]`'s own rows (`self.world.standing_cycle`, 14.5 s at their pacing). Nothing else
        // counts: `[A_DRAP]` is the STANDING state, and walking, climbing,
        // fighting or looking about is some other state's rows.
        if action == Action::Idle {
            self.world.standing_for += sim_dt;
            if self.world.standing_cycle > 0.0 && self.world.standing_for >= self.world.standing_cycle {
                self.world.standing_for = 0.0;
                lion.start_walkman(self.world.walkman_sit_ticks, self.world.walkman_end_ticks);
                // Said out loud because the frame this happens ON is not
                // the frame that draws it: `advance_playback` read the
                // action before this trigger, so THIS frame still shows
                // the stand and the sit's rows begin on the next one.
                // The step count is the frame's (the step loop has run
                // its full batch by now), and the flow test
                // `a_standing_lion_sits_when_the_levels_own_rows_run_out`
                // reads this line against the state line of that same
                // frame to prove the order.
                log::debug!(
                    "the level's own wait ends at step {} on frame {}: the sit's \
                     rows begin next frame",
                    self.phys_steps,
                    self.frame_count
                );
            }
        } else {
            self.world.standing_for = 0.0;
        }
    }

    /// The radio: one ask at the row its own list names, then ONE
    /// standing voice while the sit runs, and the level's tune back up
    /// when it is put away.
    fn tick_radio(&mut self) {
        let Some(lion) = &self.world.lion else {
            return;
        };
        // on its SECOND row, which is row 2 of this level's list,
        // `metal.wav`. It is asked at the tick that row begins, on the
        // clock the state's art plays at, so the sound starts on the frame
        // that asks for it — the same pairing the animals' and machines'
        // rows get (see `creatures::ask_at`, `Gadget::just_asked`). The
        // ask is ONE ask; what it starts STANDS: the state's first row
        // writes `smp_loop 0`, so the song loops under the whole wait
        // (`Sound::stand_index`), and no other voice of it joins it.
        // While it runs the level's own tune is OFF — the level ducks
        // that tune for its radio in the numbers themselves (`VOL_MUSIC`
        // 170→120→80→40 down the sit, 60→110→190 back up the stand) and
        // the user asked the plain form of it (2026-11-30). The sit's
        // animation loops by its own rows (`12,0` back to its fourth),
        // so song and picture run the same loop until the player asks.
        if !lion.walkman_playing() {
            if let Some(n) = self.world.walkman_song.take() {
                // The radio is put away: its song goes with it, and the
                // tune comes back up — that is the level's `VOL_MUSIC`
                // walk, and it only comes back if the player has it on.
                if let Some(name) = self.world.sound.name_of(n) {
                    self.world.sound.stand_off(name);
                }
                if self.music_on {
                    self.world.sound.play_music();
                }
                log::debug!("sound: the radio is away and the level's tune plays again");
            }
            self.world.walkman_ask = None;
            self.world.walkman_asked = false;
        } else {
            if !self.world.walkman_asked && self.world.walkman_ask.is_none() {
                self.world.walkman_ask = self.world.walkman_play.as_ref().and_then(|tl| {
                    let (n, rows) = tl.sound.clone()?;
                    Some((n, rows::row_start_clock_ticks(tl, *rows.first()?)))
                });
            }
            if let Some((n, at)) = self.world.walkman_ask
                && lion.walkman_elapsed() >= at
            {
                self.world.walkman_ask = None;
                self.world.walkman_asked = true;
                self.world.walkman_song = Some(n);
                self.world.sound.stop_music();
                self.world.sound.stand_index(n, 1.0);
                log::debug!("sound: the radio stands, looping, and the level's tune is off");
            }
            if let Some(n) = self.world.walkman_song {
                // Standing law: ask it every tick, hear one voice.
                self.world.sound.stand_index(n, 1.0);
            }
        }
    }

    /// A fresh state — or a fresh blow of the same attack — replays
    /// its rows from row 0, and the ARMED blow is copied here so the
    /// animator plays exactly the rows the state is running.
    fn restart_fresh_pose(&mut self, action: Action) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        // A fresh attack replays from row 0 even when it is the pose he
        // is already holding: two presses of X are two attacks, and his
        // own state — not the animator's clock — says when one ends.
        let fresh_strike = lion.fighting() && self.world.prev_fight_id != lion.fight_id();
        if fresh_strike && lion.fight_blow_runs() > 1 {
            let (n, written) = (lion.fight_blow_runs() as usize, lion.fight_blow_count());
            if n > written {
                log::info!(
                    "the key chains blow {n} — cycling the {written} its own \
                     rows write, from the first again"
                );
            } else {
                log::info!(
                    "the key answers with blow {n} of {written} of the same \
                     attack, not a new one"
                );
            }
        }
        if fresh_strike
            || matches!(
                action,
                Action::Air
                    | Action::Climb
                    | Action::LookUp
                    | Action::LookDown
                    | Action::Wind
                    | Action::Pry
                    | Action::Throw
                    | Action::Chisel
                    | Action::Walkman
                    | Action::Boring
                    | Action::BoringEnd
                    | Action::Dive
                    | Action::DiveOut
                    | Action::Fight
                    | Action::FightDown
                    | Action::FightUp
                    | Action::FightEnd
                    | Action::Hit
                    | Action::Departure
                    | Action::Death
            )
                && self.world.prev_action != Some(action)
        {
            // Fresh jump or fresh grip: replay the state from frame 0
            // even if we held the previous state's last frame.
            lion.animator().restart();
        }
        self.world.prev_action = Some(action);
        self.world.prev_fight_id = lion.fight_id();
        // The picture follows the ARMED blow, not the spec's index:
        // whatever `arm_blow` picked — the full first blow with its
        // weapon-drawing opening on the first press, the cycle
        // version without it after — is copied here so the animator
        // plays exactly the rows the state is running.
        self.world.armed_blow = lion.fight_blow_rows().cloned();
    }

    /// The action → authored-row-list map: which timeline and which
    /// clock each state asks for; `set_lion_playback` is what feeds
    /// them to the animator. The picture follows the ARMED blow, not
    /// the spec's index — `restart_fresh_pose` copied exactly the rows
    /// the state is running, and this plays those.
    fn lion_playback(&mut self, action: Action, sim_dt: f32)
        -> (Option<(StateTimeline, Tempo)>, f32) {
        let Some(lion) = &mut self.world.lion else {
            return (None, 0.0);
        };
        let timeline = match action {
            Action::Walk => self.world.walk_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS))),
            Action::Idle => self.world.idle_timeline.as_ref().map(|t| (t, Tempo::LegacyLoop)),
            // Working on a boulder (A_KAMIEN): the authored row list,
            // played once across exactly the ticks the physics gave the
            // gesture, so the stick bites at the row the art does it.
            Action::Pry => self.world.pry_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.pry_ticks as f32 * PHYS_DT))),
            // The tool held out at nothing (`A_KAMIEN_PR` with the stick,
            // `A_KILOF_PR` with the pickaxe): the level's rows, played
            // once at the same ÷4 clock the real gesture runs at, and
            // then its LAST row held — which is the frame its first row
            // is, the tool out at nothing. The pose ends when the key
            // does, not when the art does (`Lion::step`).
            Action::Wind => lion
                .wind_tool()
                .and_then(|tool| self.world.wind_ups.get(&tool))
                .map(|w| (&w.timeline, Tempo::Cycle(w.seconds))),
            // Letting go (A_RZUT): the authored row list, played once
            // across exactly the ticks the physics were given for it — the
            // same pairing as the stone gesture, and what makes the fruit
            // leave the hand at the row the art opens it, not before.
            Action::Throw => self.world.throw_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.throw_rows as f32 * PHYS_DT))),
            // Cutting holds in the rock (A_KILOF): the authored row loop,
            // played once per pass — the same pass whose `m 9,-40` rows
            // moved him — so the chop and the pull end together.
            Action::Chisel => self.world.chisel_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.chisel_seconds))),
            // Sitting down with the radio (`A_TO_BOR`): its rows, once, at
            // the pacing they write — the state is nothing but its art, so
            // the two clocks are one and it ends where its rows end. Its
            // last five rows name the `borring` sheet, not `idle`;
            // `lion_sheet` draws the row he is on (`StateTimeline::art`).
            Action::Walkman => self.world.walkman_sit.as_ref().map(|t| (t, Tempo::LegacyHold)),
            // The wait (`A_BORRING`): its rows, repeating the rows its own
            // jump names and never the ones before them, at their own
            // pacing — he fiddles with the radio until he asks to go, which
            // is the only end the state has (`Lion::start_walkman`).
            Action::Boring => self.world.walkman_play.as_ref().map(|t| (t, rows::loop_rows(t))),
            // Putting it away (`A_BOR_END`): three rows back down, once,
            // and the standing state again.
            Action::BoringEnd => self.world.walkman_end.as_ref().map(|t| (t, Tempo::LegacyHold)),
            // In the water (A_WPAD / A_WYJSCIE): each state played once
            // across exactly the ticks its rows gave it, the same way the
            // stone gesture is played, so the art and the physics end
            // together. The body does not move while they run.
            Action::Dive => self.world.dive_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.dive_seconds))),
            // The ending (A_ODLOT): played once across exactly the ticks
            // its rows gave it, like every other authored one-shot here.
            // Its own record says the body is carried (`lock` on every
            // row, `G=0,0`), so it does not move while they run.
            Action::Death => {
                // Deflating: every row for the length its own record
                // wrote, at the ÷4 row clock like every other authored
                // state here — ONE pace from its first row to its last,
                // which is what reads as in time with the tune it is
                // heard with. Not stepped uniformly the way the
                // departure and the tool gestures are, because its row
                // list is longer than the state's own (`stretch_deflation`
                // adds copies to cover the tune): the rows its own
                // `GOTO_REL -3` names are the cycle, and the puffing
                // half before them is the way in, played once.
                let t = self.world.death_timeline.as_ref();
                t.map(|t| (t, Tempo::StateFeedFrom(self.world.death_loop)))
            }
            Action::Departure => {
                // While its rows run: played once across exactly the
                // ticks they gave. After them: its last row, held.
                let held = lion.departed();
                let t = if held {
                    self.world.departure_end.as_ref()
                } else {
                    self.world.departure_timeline.as_ref()
                };
                let tempo =
                    if held { Tempo::LegacyHold } else { Tempo::Cycle(self.world.departure_seconds) };
                t.map(|t| (t, tempo))
            }
            Action::DiveOut => self.world.exit_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.exit_seconds))),
            // Fighting: the rows of the blow now armed (`armed_blow`,
            // taken from the lion each frame), played once across
            // exactly the ticks those rows gave them — the same way
            // the stone gesture and the water states are played —
            // then the authored end the state's chain names. The
            // strike windows were converted at this same clock, so
            // the blow lands at the rows the art has the arm out.
            Action::Fight | Action::FightDown | Action::FightUp => self.world.armed_blow
                .as_ref()
                .map(|b| (&b.timeline, Tempo::Cycle(b.atk_seconds()))),
            // What the attack does after its last blow: the packa's own
            // hide rows, or the machete's sheathe. A spec that names
            // neither never reaches this pose (`Lion::start_fight` keeps
            // `fight_end` at 0), so there is nothing to draw.
            Action::FightEnd => self.world.active_fight
                .as_ref()
                .and_then(|s| s.end_timeline.as_ref().map(|t| (t, Tempo::Cycle(s.end_seconds())))),
            // The hit reaction (`A_DOSTAL`): his own nine rows, once.
            Action::Hit => self.world.hit_timeline
                .as_ref()
                .map(|t| (t, Tempo::LegacyHold)),
            Action::Air => self.world.jump_timeline
                .as_ref()
                .or(self.world.walk_timeline.as_ref())
                .map(|t| (t, Tempo::LegacyHold)),
            // Looking up (Up held on the ground, no climbable near):
            // the authored gesture — it rises, glances, and HOLDS the
            // glance while the key is held (`rows::look_tempo`: one pass at
            // the state-feed clock, then the last frame).
            Action::LookUp => self.world.lookup_timeline
                .as_ref()
                .or(self.world.idle_timeline.as_ref())
                .map(|t| (t, rows::look_tempo(t))),
            // Crouching (Down held on the ground, no climbable near):
            // his own `A_LOOKDOWN` rows — squat to row 5 and HOLD it:
            // the record writes `WAIT !K_DOWN` right there, and the
            // way-up rows belong to letting go, which leaves for Idle
            // (`look_timeline`). The physics do not change: the state
            // is `F=0,0 G=0,200`, feet planted, no walk in it.
            Action::LookDown => self.world.lookdown_timeline
                .as_ref()
                .or(self.world.idle_timeline.as_ref())
                .map(|t| (t, rows::look_tempo(t))),
            // Hand-over-hand: the authored rows at the state-feed clock,
            // exactly as the record wrote them (A_WSP: 300, eight rows of
            // 200, 300 = 2200 row-ms; A_WSP_LIN: 300 then seven of 200 =
            // 1700; at ÷4 that is 0.55 s and 0.425 s a cycle). The clock
            // is never retuned. The climb's PACE is a separate number,
            // measured off these same frames and never under the record's
            // own pace (`offered_climb_pace` → `Lion::set_climb`) — the
            // ladder pose draws 31 px/s and was called too slow, and what
            // carries the extra distance is travel per cycle, not a
            // faster pose.
            Action::Climb => if lion.climbing_rope() {
                &self.world.rope_timeline
            } else {
                &self.world.ladder_timeline
            }
            .as_ref()
            .map(|t| (t, Tempo::StateFeedFrom(0))),
        };
        // Climb poses advance only while the grip actually MOVES:
        // hanging still (or topping out) holds the pose instead of
        // cycling it — the animation runs when the lion climbs.
        let anim_dt = if action == Action::Climb && !lion.climbing_moving() {
            0.0
        } else {
            sim_dt
        };
        let owned = timeline.map(|(tl, tempo)| (tl.clone(), tempo));
        (owned, anim_dt)
    }

    fn set_lion_playback(
        &mut self,
        picture_action: Action,
        timeline: Option<(StateTimeline, Tempo)>,
        anim_dt: f32,
    ) -> usize {
        let Some(lion) = &mut self.world.lion else {
            return 0;
        };
        if let Some((tl, tempo)) = timeline {
            lion.animator().set_timeline(&tl, tempo);
        }
        let frame_idx = lion.animator().advance(anim_dt);
        // The log names the PICTURE, every frame, not every 60th: the
        // frame a transition lands on is the interesting one, and
        // 60-frame sampling walked past the sit's first picture and
        // reported the STATE instead (P1 review; read by
        // `a_standing_lion_sits_when_the_levels_own_rows_run_out`).
        {
            log::debug!(
                "frame {}: lion x={:.1} y={:.1} vy={:.0} action={:?} frame={frame_idx}",
                self.frame_count,
                lion.x,
                lion.y,
                lion.vy,
                picture_action
            );
        }
        frame_idx
    }

    /// The level's animals advance their authored rows on the same
    /// clock the lion's just ran on. A spent life holds all of them:
    /// the cutscene pauses the level, and its animals stand where the
    /// lion left them. (His OWN animator is NOT held here — the
    /// deflation is the one picture that runs.)
    fn tick_creature_playback(&mut self, action: Action, sim_dt: f32) {
        if action == Action::Death {
            return;
        }
        let Some(level) = &self.world.level else {
            return;
        };
            for c in &mut self.world.creatures {
                if let Some(obj) = level.manifest.objects.get(c.src_index) {
                    c.advance_playback(obj, sim_dt);
                }
            }
    }

    fn follow_camera(&mut self, sim_dt: f32, action: Action) {
        let (Some(level), Some(lion), Some(cam)) =
            (&self.world.level, &self.world.lion, &mut self.world.cam)
        else {
            return;
        };
        let (ww, wh) = world_size(level);
        // The camera follows, and when he LOOKS — the authored
        // look-up/look-down states — it shifts its top toward what he
        // is looking at, so the answer to the look is on screen. The
        // camera's own world clamp ends the shift at the map: at the
        // bottom of a level a look down moves nothing, because the
        // view already sits on its bottom edge.
        let look = match action {
            Action::LookUp => 1,
            Action::LookDown => -1,
            _ => 0,
        };
        cam.update(sim_dt, lion.x, lion.y, lion.vx, look, ww, wh);
    }

    /// The whole picture for this frame, back to front, and the camera
    /// it is seen through. Every pass below asks the same state for
    /// its sprites in the order the original draws them.
    fn build_frame(
        &mut self,
        action: Action,
        frame_idx: usize,
        sim_dt: f32,
    ) -> Option<(Camera, Vec<Sprite>, Option<Lens>)> {
        let mut sprites: Vec<Sprite> = Vec::new();
        // A body that was just hit is drawn every OTHER step: the blink
        // is what this engine shows of the countdown that keeps the next
        // blow off it (`Lion::blinking`), and its period is one
        // iteration of the original's own 50 ms engine clock — the clock
        // that countdown is counted on. Without it a hit is invisible
        // except in the interface.
        let blink_off = self.phys_steps % (2 * BLINK_TICKS) >= BLINK_TICKS;
        self.backdrop_sprites(&mut sprites, sim_dt);
        self.placement_sprites(&mut sprites, blink_off, sim_dt);
        self.air_and_ground_sprites(&mut sprites);
        let (armor_lens, death_cut) =
            self.figure_and_interface(&mut sprites, action, frame_idx, blink_off);
        let Some(cam) = &self.world.cam else {
            return None;
        };
        let camera = if death_cut {
            Camera::new(0.0, 0.0, cam.view_w, cam.view_h)
        } else {
            Camera::new(cam.left, cam.top, cam.view_w, cam.view_h)
        };
        Some((camera, sprites, armor_lens))
    }

    /// The painted planes, and the level's animals that RIDE one.
    fn backdrop_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        let (Some(level), Some(cam)) = (&self.world.level, &self.world.cam) else {
            return;
        };
        let (_, wh) = world_size(level);
        if self.app.show_bg {
            for (z, layer) in level.manifest.layers.iter().enumerate() {
                let Some(tex) = level.layers.get(&layer.name) else { continue };
                let (lw, lh) = (layer.size.w, layer.size.h);
                for [x, y] in backdrop_tiles(layer, cam, wh) {
                    sprites.push(Sprite {
                        tex: *tex,
                        src: [0, 0, lw, lh],
                        dst: [x, y, lw as f32, lh as f32],
                        mode: SpriteMode::Normal,
                    });
                }
                // The level's own animals that RIDE this plane. `plany=`
                // says which plane a placement cell belongs to, and the
                // engine runs each plane's art and then its objects —
                // so ZARIA.01's background snake and spider web, which
                // `ANI3.DES` places, draw with the mid plan and drift
                // at its 85/66 pace, not pinned to the world where they
                // read as props floating in the air (`plane_shift`).
                let shift = plane_shift(layer, cam);
                if layer.scroll != [100, 100] {
                    for (i, obj) in level.manifest.objects.iter().enumerate() {
                        if obj.plane != Some(z) || obj.raw || self.world.hidden_objects.contains(&i) {
                            continue;
                        }
                        let anim = &mut self.world.object_anims[i];
                        if let Some(spr) = plane_object_sprite(level, obj, anim, sim_dt, shift) {
                            sprites.push(spr);
                        }
                    }
                }
            }
        }
    }

    /// Every placement of the level, in the original's order
    /// (`draw_order`), each drawn through whatever body of this engine
    /// owns it (`level_build::Owner` answers who).
    fn placement_sprites(&mut self, sprites: &mut Vec<Sprite>, blink_off: bool, sim_dt: f32) {
        let Some(level) = &self.world.level else {
            return;
        };
        // Backdrop scenery first, interactive props/actors after
        // (see `draw_order`); within each group, manifest order.
        // Actors draw through their live Creature body; everything
        // else at the authored position.
        let order = draw_order(&level.manifest.objects);
        for &i in &order {
            if self.world.hidden_objects.contains(&i) {
                continue; // a collected authored object (fruit) is gone
            }
            let obj = &level.manifest.objects[i];
            // A picture the level authored inside an animal's own record
            // (the rhino's armour, `PICT,panc.seq` under `NOSOROG`) is
            // not a thing standing at the coordinates it names, and it is
            // not a coat worn by the body: it is what that animal leaves
            // at the place it is defeated, and it is drawn there and
            // nowhere else. See `attached_pictures`.
            if obj.attached_to.is_some() {
                if let Some(spr) = left_behind_sprite(level, obj, i, &self.world.left_behind) {
                    sprites.push(spr);
                }
                continue;
            }
            if !self.app.show_bg && is_decor(obj) {
                continue; // the test view: painted scenery out, as the layers are
            }
            // An object the level puts on one of its parallax planes
            // belongs with that plan and is drawn with it, above —
            // never pinned to the world at its raw coordinates.
            if rides_a_plane(&level.manifest.layers, obj).is_some() {
                continue;
            }
            // A waterfall whose head a boulder has taken stops being
            // drawn at all: the column, the flow and the splash of that
            // one authored set go together.
            if self.world.falls.iter().any(|f| f.has_member(i) && !f.flowing()) {
                continue;
            }
            // The column of a fall that still falls is one tall strip,
            // and what the level gives it is not frames but how far it
            // runs: its own rows slide down inside the same box and
            // start again at the top, which is water falling. The crest
            // over its head and the splash at its foot play their rows.
            if let Some(f) = self.world.falls.iter().find(|f| f.flowing() && f.is_column(i)) {
                sprites.extend(column_sprites(level, obj, f.column_scroll()));
                continue;
            }
            let anim = &mut self.world.object_anims[i];
            // A question-mark box in the middle of a pick is showing its
            // own `A_WAIT`, and that state has no picture of its own:
            // its one row is the pacing hold `0,100`, which on this
            // engine's rules keeps the last one drawn (`NO_ART_FRAME`).
            // So the box stands there holding still for the level's own
            // 350 ms — not wobbling its idle on, and not gone.
            if self.world.surprises.iter().any(|b| b.src_index == i && b.popping()) {
                if let Some(spr) = shown_state_sprite(level, obj, anim, 0.0, 0) {
                    sprites.push(spr);
                }
                continue;
            }
            if let Some(g) = self.world.gadgets.iter().find(|g| g.src_index == i) {
                let (frame, mirrored) = g.current_frame(obj);
                let state = g.state_index();
                if let Some(spr) = object_state_sprite(level, obj, state, frame, mirrored) {
                    sprites.push(spr);
                }
                continue;
            }
            // The lake draws its live state — the running strip and
            // the still pool are different sheets of the same box.
            if let Some(w) = self.world.water.as_mut().filter(|w| w.src_index == i) {
                let (frame, mirrored) = w.step_frame(obj, sim_dt);
                if let Some(spr) = object_state_sprite(level, obj, w.state_index(), frame, mirrored)
                {
                    sprites.push(spr);
                }
                continue;
            }
            // …and the boulders draw at their bodies, rolling.
            if let Some(b) = self.world.boulders.iter().find(|b| b.src_index == i) {
                let (frame, mirrored) = b.current_frame(obj);
                if let Some(spr) = actor_sprite(level, b.sheet(obj), frame, mirrored, b.x, b.foot_y) {
                    sprites.push(spr);
                }
                continue;
            }
            // …and a placement whose own body has moved it onto one of
            // the states it carries draws through THAT state: a crown
            // he has reached plays its `A_TWIST`, a balloon he has
            // popped plays its `A_DEAD` burst. The rows read here and
            // the rows the body started the animator on must be the
            // same rows: state 0 is the rest loop, and reading a
            // burst's row numbers out of it draws the balloon
            // wobbling where the level drew a burst of smoke.
            let shown = self.world.crowns
                .iter()
                .find(|c| c.src_index == i)
                .map(|c| c.showing(obj))
                .or_else(|| {
                    self.world.balloons
                        .iter()
                        .find(|b| b.src_index == i)
                        .map(|b| b.showing(obj))
                });
            if let Some(state) = shown {
                if let Some(spr) = shown_state_sprite(level, obj, anim, sim_dt, state) {
                    sprites.push(spr);
                }
                continue;
            }
            let creature = match self.world.object_owners.get(i) == Some(&Owner::Actor) {
                true => self.world.creatures.binary_search_by_key(&i, |c| c.src_index).ok(),
                false => None,
            };
            if let Some(c) = creature.map(|k| &self.world.creatures[k]) {
                if blink_off && c.blinking() {
                    continue; // the animal's own answer to a blow that landed
                }
                let (anim_i, frame, mirrored) = c.current_frame(obj);
                if creatures::is_swimmer(obj) {
                    let sheet = &obj.anims[anim_i].sheet;
                    let ring = self.world.water_tracks
                        .get(sheet)
                        .and_then(|t| t.get(frame))
                        .copied()
                        .unwrap_or(0);
                    sprites.extend(swimmer_sprites(
                        level, ring, sheet, frame, mirrored, c.x, c.y,
                    ));
                    continue;
                }
                if let Some(spr) =
                    actor_sprite(level, &obj.anims[anim_i].sheet, frame, mirrored, c.x, c.y)
                {
                    sprites.push(spr);
                }
                continue;
            }
            let (frame, mirrored) = match anim.as_mut() {
                Some(a) => {
                    let anim = obj.anims.first().unwrap();
                    let entry = a.advance_entry(sim_dt).min(anim.timeline.len() - 1);
                    let (_, _, m) = anim.timeline[entry];
                    (anim.timeline[entry].0, m)
                }
                None => (obj.anims.first().map_or(0, |a| a.frame as usize), false),
            };
            if let Some(spr) = object_sprite(level, obj, frame, mirrored) {
                sprites.push(spr);
            }
        }
    }

    /// What is in the air, and the ground as solid lines when the
    /// debug view asks for them.
    fn air_and_ground_sprites(&mut self, sprites: &mut Vec<Sprite>) {
        let Some(level) = &self.world.level else {
            return;
        };
        // What is in the air: the fruit the lion let go, flying the
        // record its own class carries, and the smoke it turned into
        // where it stopped. Drawn after the level and its animals so a
        // body that crosses them is never hidden by them.
        for t in &self.world.thrown {
            let obj = &level.manifest.objects[t.src_index()];
            let (anim, frame, mirrored) = t.frame_to_draw(obj);
            let (x, y) = t.pos();
            if let Some(spr) = actor_sprite(level, &obj.anims[anim].sheet, frame, mirrored, x, y) {
                sprites.push(spr);
            }
        }

        // The ground as SOLID lines: on with `G`, and always on when the
        // backdrops are off (`--no-bg`, `B`) — without the painted level
        // the ground line is the level, and the test view needs it.
        if (self.app.show_ground || !self.app.show_bg)
            && let Some(dtex) = self.app.debug_tex
        {
            sprites.extend(ground_line_sprites(&self.world.ground_lines, dtex));
        }
    }

    /// The figure himself — or the armor's lens — and the authored
    /// interface, then the picture of a spent life, which replaces
    /// everything above it.
    fn figure_and_interface(
        &mut self,
        sprites: &mut Vec<Sprite>,
        action: Action,
        frame_idx: usize,
        blink_off: bool,
    ) -> (Option<Lens>, bool) {
        let (Some(level), Some(lion), Some(cam)) = (&self.world.level, &mut self.world.lion, &self.world.cam)
        else {
            return (None, false);
        };
        // The figure himself — unless the armor is worn. Then he is not
        // drawn at all: his silhouette becomes a lens, and the world
        // behind him shows through it, pulled along the shape's edge.
        // The mark of the armor IS the bending (the user asked it so,
        // 2026-11-30); the ring of the level's own sparkles this engine
        // borrowed as a mark before that goes, and the mask needs no
        // visible body: the frame's alpha is the shape, outline mode or
        // not.
        let mut armor_lens = None;
        if !(blink_off && lion.blinking())
            && let Some(spr) = lion_sprite(
                level,
                lion,
                frame_idx,
                self.world.inventory.selected(),
                self.world.powers.lion_mode(),
            )
        {
            if self.world.powers.active(Effect::Invincibility) {
                armor_lens = Some(Lens {
                    mask: spr,
                    strength: ARMOR_BEND_PX,
                    band: ARMOR_BAND_PX,
                });
            } else {
                sprites.push(spr);
            }
        }

        // HUD: the authored interface — energy head + lives digits
        // bottom-left, the item slot bottom-right — every pixel and
        // position from this level's `belka.des` belt (see
        // `present::hud_sprites`).
        if action != Action::Death {
            sprites.extend(hud_sprites(
                &self.world.inventory,
                level,
                cam,
                lion.energy(),
                self.world.lives,
                self.app.launch.hud_scale,
            ));
        }

        // THE PICTURE OF A SPENT LIFE — as the original game shows it
        // (the user, 2026-11-30): not inside the world at all. The
        // screen goes black and the deflation plays at the CENTRE of
        // it, at the fraction of the picture its frames held on the
        // original's screen (see `present::death_screen_sprites`). The world
        // and its clock run on behind the black — the deflation is
        // physics ticks like any other state, and animals, water and
        // script keep their seconds — only the picture is the death's.
        let death_cut = action == Action::Death;
        if death_cut {
            // The cut's own rows and the row it is on, and the seconds
            // it has been running: his picture is framed by the
            // ANIMATION's clock — those rows at the pace they are played
            // at — and never by the length the tune gave the cut, which
            // says nothing about how fast a blown lion travels.
            let (rows, row, elapsed) =
                self.world.death_timeline
                    .as_ref()
                    .map_or((&[] as &[(usize, u32)], 0, 0.0), |t| {
                        (
                            &t.timeline[..],
                            lion.animator().row().min(t.timeline.len().saturating_sub(1)),
                            lion.deflation_seconds() - deflation_way_in_seconds(&t.timeline[..]),
                        )
                    });
            *sprites = death_screen_sprites(
                level,
                self.app.black_tex,
                rows,
                row,
                elapsed,
                cam.view_w,
                cam.view_h,
            );
        }
        (armor_lens, death_cut)
    }

    /// Hand the picture to the window. `false` = no surface to draw on,
    /// and the frame is over: no count, no end check.
    fn present(&mut self, camera: &Camera, sprites: &[Sprite], armor_lens: &Option<Lens>) -> bool {
        // --- present
        let (Some(renderer), Some(surface)) = (&mut self.app.renderer, &self.app.surface) else {
            return false;
        };
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                let size = self.app.window.as_ref().unwrap().inner_size();
                let (rect, _) = frame_for(
                    whole_level(&self.app.args, self.world.level.as_ref()),
                    self.app.zoom,
                    size.width,
                    size.height,
                );
                match &armor_lens {
                    Some(lens) => {
                        renderer.draw_to_window_with_lens(&frame, &rect, camera, sprites, lens)
                    }
                    None => renderer.draw_to_window(&frame, &rect, camera, sprites),
                }
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost) => {
                let size = self.app.window.as_ref().unwrap().inner_size();
                let Some(surface) = &mut self.app.surface else { return false };
                renderer.configure(surface, size.width, size.height);
            }
            Err(FrameUnavailable::Skipped) => {}
        }
        true
    }

    /// What a finished run does with its last picture: the `--shot`
    /// capture it asked for, and the level's own ending.
    fn check_run_end(&mut self, camera: &Camera, sprites: &[Sprite], armor_lens: &Option<Lens>) {
        // Last frame of a `--frames`/`--script` run with --shot:
        // save what the simulation ended looking like (visible check
        // of time-relative states, e.g. a mid-throw frame). A run that
        // asked for a window of another shape (`--window`, or the config
        // file's `window` section) saves the
        // WHOLE window instead: on such a surface the margin beside the
        // picture is part of what the player sees, and it is the thing
        // that check is about.
        if self.done()
            && let (Some(path), Some(renderer)) = (self.app.args.shot.clone(), &mut self.app.renderer)
        {
            let whole_window = self.app.launch.window.is_some();
            let (pw, ph) = if whole_window {
                let s = self.app.window.as_ref().unwrap().inner_size();
                (s.width.max(1), s.height.max(1))
            } else {
                (camera.view_width.max(1.0) as u32, camera.view_height.max(1.0) as u32)
            };
            let target = renderer.create_render_target("end-shot", pw, ph);
            if whole_window {
                let (rect, _) = frame_for(
                    whole_level(&self.app.args, self.world.level.as_ref()),
                    self.app.zoom,
                    pw,
                    ph,
                );
                match &armor_lens {
                    Some(lens) => renderer.draw_window_into_with_lens(
                        &target, &rect, camera, sprites, lens,
                    ),
                    None => renderer.draw_window_into(&target, &rect, camera, sprites),
                }
            } else {
                match &armor_lens {
                    Some(lens) => renderer.draw_with_lens(&target, camera, sprites, lens),
                    None => renderer.draw(&target, camera, sprites),
                }
            }
            match renderer.read_rgba(&target) {
                Ok(rgba) => {
                    let _ = image::save_buffer(&path, &rgba, pw, ph, image::ColorType::Rgba8);
                    log::info!("wrote {}/{}", path.display(), pw);
                }
                Err(e) => log::warn!("end-shot failed: {e}"),
            }
        }

        // The level ends with its OWN ending, in the original's two
        // parts: first the departure cutscene inside the world —
        // `A_ODLOT`, the vulture taking the lion and flying away
        // (2026-11-30, the user: "level should be ended by animation
        // with SEP") — then the level's own film, its named `.IS`
        // carrying the two of them over the jungle to the credits
        // (same conversation: "the animation that should appears at
        // end" — ZARIA1.IS was wrongly opening the level; its frames
        // are the flight). The two parts are ONE ending: the film is
        // asked for the tick its rows are done, with NO beat held on
        // the last one. That beat was a second protection against a
        // skip the first frame of a film cannot survive, and it is
        // paid for twice over — the film already asks to be SEEN for
        // `END_FILM_SEEN`, and a held key stopped being a press
        // (2026-11-30, after "saw the grab, no film"); what a still
        // in the middle of a flap reads as, held for two seconds, is
        // a stall: "the lag between the level's catch animation and
        // the end film". When the film is down — or in a measurement
        // run, which never frames itself, without one — the game
        // lets go of the window (ROADMAP: the end-of-run framing
        // comes with the menu and the next level).
        // The win chain belongs to the LevelEnd state: `asked` is its
        // once-only memory (the old `win_film` flag), and no branch
        // reads it after `Ended`. Same clauses, same frame-by-frame
        // walk: ask the film once, let go only when it stands down
        // (or was never in the bundle, or this is a measurement run
        // that frames nothing).
        if !self.world.lion.as_ref().is_some_and(|l| l.departed()) {
            return;
        }
        // `sync_run_state` runs at the top of every frame AND right
        // after `physics_tick`, so a lion that became departing — even
        // inside this frame's steps — stands in `LevelEnd` by here.
        // The arm below only answers states that never end a level.
        let (asked, film_down) = match &self.run {
            RunState::LevelEnd { asked, film } => (*asked, film.is_none()),
            _ => return,
        };
        if self.plays_films() && !asked {
            if let RunState::LevelEnd { asked, .. } = &mut self.run {
                *asked = true;
            }
            self.start_film(FILM_LEVEL_END);
        } else if !self.plays_films() {
            log::info!("the level's end has played: the game lets go of the window");
            self.world.sound.stop_music();
            self.run = RunState::Ended;
        } else if film_down {
            self.level_chain_on();
        }
    }

    /// The level is over and its ending has been seen — and a game
    /// that frames its levels keeps its chain (ROADMAP v0.2, the
    /// user's shape of 2026-11-30): the NEXT level the catalog
    /// lists after this one starts, and where the catalog lists
    /// none, the MAIN MENU takes the run. With only ZARIA.01
    /// registered there is no next today — the journal's own
    /// "Skipped until the menu and ZARIA.02 exist", now answered by
    /// the menu half of that sentence.
    fn level_chain_on(&mut self) {
        log::info!("the level's end has played: the game asks the catalog for the next");
        self.world.sound.stop_music();
        let next = levels::Catalog::load()
            .ok()
            .and_then(|c| levels::next(&c, self.app.args.bundle()).cloned());
        match next {
            Some(level) if self.start_level(&level.name, &level.path) => {}
            // No next, or a next that would not load: the menu,
            // which lists what CAN be played and says so.
            _ => self.show_menu(),
        }
    }

    /// Whether the run is standing on its level's ending: the
    /// departure running, or done and not yet let go. Every mode
    /// honours it — the level's own last animation plays out even
    /// under a step target — and no pinned scenario reaches it,
    /// because none of them beats the level's last animal.
    fn ending_level(&self) -> bool {
        matches!(self.run, RunState::LevelEnd { .. })
    }

    /// Derive `Deflating` and `LevelEnd` from the only clocks they
    /// describe — the lion's own state — at the top of every frame
    /// and key, which is exactly when the old code re-probed
    /// `lion.deflating()` and `lion.departing()`. The mirror is read
    /// from the fact, never kept beside it: the state owns its rows,
    /// the run only records what they mean for the window. The
    /// old code could not reach a deflation under a cut or a
    /// departure before the end; one state per run says so.
    fn sync_run_state(&mut self) {
        let (deflating, departing) = self.world.lion.as_ref().map_or(
            (false, false),
            |l| (l.deflating(), l.departing() || l.departed()),
        );
        match self.run {
            RunState::Playing if deflating => self.run = RunState::Deflating,
            RunState::Deflating if !deflating => {
                if self.world.lives == 0 && self.plays_films() {
                    // The last life the interface counts is spent and
                    // its deflation has run its own length (the cut
                    // belongs to the lion and outlives no one): the
                    // MAIN MENU takes him (ROADMAP v0.2, the shape
                    // the user set 2026-11-30: "losing ALL lives
                    // brings up the MAIN MENU"). A measured run has
                    // no frame to stand on and keeps its old law —
                    // the count simply stops — so every pinned
                    // scenario stays exactly the picture it was.
                    log::info!(
                        "the last life is spent: the game hands him to the main menu"
                    );
                    self.world.sound.stop_music();
                    // The deflation's OWN tune goes with him, and the
                    // edge that would bring it back is cleared: the
                    // same frame's `death_music_audio` would otherwise
                    // restart the level's tune a line after it was
                    // stopped, and a key-skipped cut leaves no frame
                    // to hear its death-music end. Nothing of a dead
                    // life plays under the menu.
                    self.world.sound.stop_death_music();
                    self.death_music = false;
                    self.show_menu();
                } else {
                    self.run = RunState::Playing;
                }
            }
            RunState::Playing | RunState::Deflating
                if departing => self.run = RunState::LevelEnd { asked: false, film: None },
            _ => {}
        }
    }

    /// Whether this launch may frame the game with films: only a
    /// start of the game itself. A `--script` or `--steps` run is a
    /// measurement of the level — its pinned pictures must not move
    /// — unless the hidden `--films-always` asks for the chain.
    fn plays_films(&self) -> bool {
        self.app.args.films_always
            || (self.app.args.script.is_none() && self.app.args.steps.is_none())
    }

    /// Stand the GAME's boot screens in front of the window: the
    /// chain's first file (the raw `.IS` the pinned reader decodes
    /// byte-exactly), presented by its OWN audio clock like every
    /// film here. They are silent: a film's speakers are the LEVEL's
    /// mixer (`sound` — the level names its sounds), and no level
    /// exists yet; the picture's clock is the film's own (the player
    /// counts the codec's blocks off the wall, the same count the
    /// audio would drive). A file that will not parse is passed over
    /// with a word, and an empty chain opens on the menu.
    fn start_boot_screens(&mut self) {
        let queue = menu::chain(self.app.args.data.as_path());
        if queue.is_empty() {
            self.show_menu();
            return;
        }
        self.run = RunState::BootScreens { queue, film: None };
        self.next_boot();
    }

    /// Ask for the next boot screen: the first queue entry that
    /// decodes stands; when none remain, the menu takes the window.
    fn next_boot(&mut self) {
        let RunState::BootScreens { queue, film } = &mut self.run else {
            return;
        };
        film.take();
        while let Some(path) = queue.first().cloned() {
            queue.remove(0);
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    log::warn!("the boot screen {} is not there: {e}", path.display());
                    continue;
                }
            };
            let name = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let Ok(stream) = is::Stream::parse(&bytes) else {
                log::warn!("the boot screen {} does not parse: passing", path.display());
                continue;
            };
            let (width, height) = (stream.width, stream.height);
            let Ok(movie) = stream.decode() else {
                log::warn!("the boot screen {} does not decode: passing", path.display());
                continue;
            };
            let player = films::FilmPlayer::new(&name, width, height, &movie);
            let Some(first) = player.first_rgba() else {
                log::warn!("the boot screen {} has no frames: passing", path.display());
                continue;
            };
            let Some(renderer) = &mut self.app.renderer else {
                return;
            };
            let tex = match self.app.film_tex {
                Some((t, w, h)) if w == width && h == height => {
                    renderer.update_rgba(t, &first);
                    t
                }
                _ => renderer.upload_rgba(&name, width as u32, height as u32, &first),
            };
            self.app.film_tex = Some((tex, width, height));
            log::info!("the film {name} starts: the game's own boot screen");
            *film = Some(player);
            return;
        }
        self.show_menu();
    }

    /// One frame of a boot screen: re-present as its clock turns,
    /// draw it into the whole window on black, and when its blocks
    /// are done ask for the next.
    fn frame_boot(&mut self) {
        let rgba = match &mut self.run {
            RunState::BootScreens { film, .. } => film.as_mut().and_then(|p| p.next_rgba()),
            _ => None,
        };
        if let Some(rgba) = rgba
            && let (Some(renderer), Some((tex, _, _))) =
                (self.app.renderer.as_mut(), self.app.film_tex)
        {
            renderer.update_rgba(tex, &rgba);
        }
        let over = match &self.run {
            RunState::BootScreens { film, .. } => film.as_ref().is_some_and(|p| p.finished()),
            _ => false,
        };
        let (Some(window), Some(surface), Some((tex, w, h))) = (
            self.app.window.clone(),
            &self.app.surface,
            self.app.film_tex,
        ) else {
            return;
        };
        let size = window.inner_size();
        let (rect, (sw, sh)) = frame_for(None, self.app.zoom, size.width, size.height);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        let [x, y, dw, dh] = films::fit(w as f32, h as f32, sw, sh);
        let mut sprites: Vec<Sprite> = Vec::new();
        if let Some(black) = self.app.black_tex {
            sprites.push(Sprite {
                tex: black,
                src: [0, 0, 1, 1],
                dst: [0.0, 0.0, sw, sh],
                mode: SpriteMode::Normal,
            });
        }
        sprites.push(Sprite {
            tex,
            src: [0, 0, w as u32, h as u32],
            dst: [x, y, dw, dh],
            mode: SpriteMode::Normal,
        });
        if let Some(renderer) = self.app.renderer.as_mut() {
            match renderer.begin_frame(surface) {
                Ok(frame) => {
                    renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                    renderer.end_frame(frame);
                }
                Err(
                    FrameUnavailable::Outdated
                    | FrameUnavailable::Lost
                    | FrameUnavailable::Skipped,
                ) => {}
            }
        }
        if over {
            self.skip_boot("ended");
        }
    }

    /// A boot screen is down — its blocks ran out, or a key took it.
    /// The next asks; the chain's end is the menu.
    fn skip_boot(&mut self, how: &str) {
        let RunState::BootScreens { film, .. } = &mut self.run else {
            return;
        };
        if let Some(player) = film.take() {
            log::info!("the boot screen {} {how}", player.name);
        }
        self.next_boot();
    }

    /// Put the menu in front of the window: the list is read from
    /// the catalog at that moment — what is playable right now, no
    /// more and no less (`menu`) — and each listed level's own card
    /// is uploaded where it carries one. An empty or unreadable
    /// catalog is impossible at this point (`main` already answered
    /// from it); a level whose card will not open keeps its row,
    /// drawn black, because a listed level is playable whatever
    /// picture it carries.
    fn show_menu(&mut self) {
        let catalog = match levels::Catalog::load() {
            Ok(c) => c,
            Err(e) => {
                // Reachable for exactly one launch: `main` reads the
                // catalog only when `--assets` is absent, so a raw-
                // bundle win from a tree without `levels.ron` gets
                // here. No list, no menu to stand on: the window's
                // law for an end that cannot be framed — let go.
                log::warn!("{e}: the game lets go of the window instead");
                self.run = RunState::Ended;
                return;
            }
        };
        let entries: Vec<menu::Entry> = catalog
            .levels
            .iter()
            .map(|l| menu::Entry {
                slug: l.slug.clone(),
                name: l.name.clone(),
                bundle: l.path.clone(),
            })
            .collect();
        // The card path is the level's own word (its manifest names
        // it), read here without loading any level.
        let cards: Vec<Option<(TexId, u32, u32)>> = entries
            .iter()
            .map(|e| {
                let manifest = match std::fs::read_to_string(e.bundle.join("manifest.ron")) {
                    Ok(t) => t,
                    Err(_) => return None,
                };
                let png = ron::from_str::<Manifest>(&manifest)
                    .ok()
                    .and_then(|m| m.title.map(|t| t.png))?;
                let img = match image::open(e.bundle.join(&png)) {
                    Ok(i) => i.to_rgba8(),
                    Err(_) => return None,
                };
                let (w, h) = img.dimensions();
                let renderer = self.app.renderer.as_mut()?;
                Some((renderer.upload_rgba(&format!("menu-{}", e.slug), w, h, &img.into_raw()), w, h))
            })
            .collect();
        log::info!(
            "the game's menu: {}",
            entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>().join(", ")
        );
        self.run = RunState::Menu(MenuFrame { entries, cards, cursor: 0, held: 0.0 });
    }

    /// The menu's frame: the game's black screen, the selected
    /// level's OWN picture as large as fits (the film's `fit`, the
    /// title card's presentation), and the selection framed by the
    /// black texture drawn thin — blinking at the wall's slow beat
    /// so a still screen still says WHERE it stands.
    fn frame_menu(&mut self, dt: f32) {
        let RunState::Menu(m) = &mut self.run else { return };
        m.held += dt;
        let card = m.cards.get(m.cursor).and_then(|c| *c);
        let (Some(window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        let size = window.inner_size();
        // No world to frame: the menu owns the whole window, so the
        // letterbox follows the window's own shape — deliberately NOT
        // the level-sized `--world-view` frame the title and films
        // ask for; there is no level's px here to honour.
        let (rect, (sw, sh)) = frame_for(None, self.app.zoom, size.width, size.height);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        let mut sprites: Vec<Sprite> = Vec::new();
        if let Some(black) = self.app.black_tex {
            sprites.push(Sprite {
                tex: black,
                src: [0, 0, 1, 1],
                dst: [0.0, 0.0, sw, sh],
                mode: SpriteMode::Normal,
            });
            if let Some(e) = m.entries.get(m.cursor) {
                log::trace!("the menu stands on {}", e.name);
            }
        }
        let band = match card {
            Some((tex, w, h)) => {
                sprites.push(Sprite {
                    tex,
                    src: [0, 0, w, h],
                    dst: films::fit(w as f32, h as f32, sw, sh),
                    mode: SpriteMode::Normal,
                });
                films::fit(w as f32, h as f32, sw, sh)
            }
            None => films::fit(320.0, 200.0, sw, sh),
        };
        // The selection bracket: thin black bars ALONG the chosen
        // picture's own top and bottom edges — inside it, where they
        // read against the card's own colours in every window shape
        // (drawn outside, they would fall in the black letterbox,
        // black on black), present half of each second.
        if let Some(black) = self.app.black_tex
            && m.held.rem_euclid(1.0) < 0.5
        {
            let [x, y, dw, bh] = band;
            let t = (sh * 0.004).max(2.0);
            for yy in [y, y + bh - t] {
                sprites.push(Sprite {
                    tex: black,
                    src: [0, 0, 1, 1],
                    dst: [x, yy, dw, t],
                    mode: SpriteMode::Normal,
                });
            }
        }
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(
                FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped,
            ) => {}
        }
    }

    fn menu_cursor(&mut self, up: bool) {
        let RunState::Menu(m) = &mut self.run else { return };
        m.cursor = menu::move_cursor(m.entries.len(), m.cursor, up);
        if let Some(e) = m.entries.get(m.cursor) {
            log::info!("the menu asks: {}", e.name);
        }
    }

    /// The asked level STARTS: the same two calls the P3 exit test
    /// pinned as the level switch — `World::load` through the window
    /// that stands, and the run put on it — and a level the game
    /// starts opens the way the game opens one: its own title card,
    /// its tune with the card down. A level that will not load keeps
    /// the menu standing and says why: the list came from the
    /// catalog, so the failure is the bundle, not the ask.
    fn start_selected(&mut self) {
        let RunState::Menu(m) = &self.run else { return };
        let Some(e) = m.entries.get(m.cursor).cloned() else { return };
        if self.start_level(&e.name, &e.bundle) {
            log::info!("the menu starts: {}", e.name);
        }
    }

    /// The one way a NEW level is started — from the menu or from
    /// the previous level's end, the same two calls P3 pinned as
    /// the level switch — and whether it stood. The run puts itself
    /// on it and opens it the way the game opens one: its own title
    /// card, its tune with the card down.
    fn start_level(&mut self, name: &str, bundle: &std::path::Path) -> bool {
        self.app.args.assets = Some(bundle.to_path_buf());
        let loaded = {
            let Some(renderer) = &mut self.app.renderer else { return false };
            World::load(&self.app.args, self.app.zoom, &self.app.launch.audio, renderer)
        };
        match loaded {
            Ok(world) => {
                self.world = world;
                // Presses and releases are swallowed while the frame
                // owns the window, so a key held at a death or at the
                // menu would still be "held" inside the new level and
                // a one-shot latch belongs to the run that ended.
                // Every held key and latch starts clear, exactly as a
                // fresh launch has them.
                self.left_held = false;
                self.up_held = false;
                self.down_held = false;
                self.right_held = false;
                self.jump_held = false;
                self.use_held = false;
                self.jump_latch = false;
                self.equip_latch = false;
                self.use_latch = false;
                self.throw_latch = false;
                self.run = RunState::Playing;
                self.show_title();
                true
            }
            Err(err) => {
                log::error!("{name} does not load: {err:#}");
                false
            }
        }
    }

    /// Put the level's OWN green title card in front of the window:
    /// the cooked still, as large as fits with its authored shape,
    /// centred — the same fit the films keep. The level waits
    /// (nothing steps while the card stands, see `frame`); the card
    /// comes down on its beat or on any key, and the level's tune
    /// comes up with it gone, exactly as with a film.
    fn show_title(&mut self) {
        let Some(png) = self.world.level
            .as_ref()
            .and_then(|l| l.manifest.title.as_ref())
            .map(|t| t.png.clone())
        else {
            log::info!("no title card in the bundle: the game opens unframed");
            return;
        };
        let path = self.app.args.bundle().join(&png);
        let img = match image::open(&path) {
            Ok(img) => img.to_rgba8(),
            Err(e) => {
                log::warn!("the title card {png} does not open: {e}");
                return;
            }
        };
        let (w, h) = img.dimensions();
        let Some(renderer) = &mut self.app.renderer else {
            return;
        };
        let tex = renderer.upload_rgba("title", w, h, &img.into_raw());
        log::info!("the level's title card stands: {png} at {w}x{h}");
        self.run = RunState::TitleCard(TitleShow { tex, w, h, held: 0.0 });
    }

    /// The title card's frame: the still drawn into the whole window
    /// like a film's presentation, and ended when its beat has run —
    /// the only clock a still can have is the wall's.
    fn frame_title(&mut self, dt: f32) {
        let RunState::TitleCard(show) = &mut self.run else { return };
        show.held += dt;
        let (tex, w, h) = (show.tex, show.w, show.h);
        let over = show.held >= self.app.launch.title_beat;
        let (Some(window), Some(renderer), Some(surface)) =
            (self.app.window.clone(), &mut self.app.renderer, &self.app.surface)
        else {
            return;
        };
        let size = window.inner_size();
        let (rect, (sw, sh)) = frame_for(
            whole_level(&self.app.args, self.world.level.as_ref()),
            self.app.zoom,
            size.width,
            size.height,
        );
        let [x, y, dw, dh] = films::fit(w as f32, h as f32, sw, sh);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        // BLACK first, the whole picture: the card's own screen is a
        // black one, and the band this picture's shape leaves beside
        // the card belongs to that screen, not to the level underneath.
        let card = Sprite {
            tex,
            src: [0, 0, w, h],
            dst: [x, y, dw, dh],
            mode: SpriteMode::Normal,
        };
        let sprites: Vec<Sprite> = match self.app.black_tex {
            Some(black) => vec![
                Sprite {
                    tex: black,
                    src: [0, 0, 1, 1],
                    dst: [0.0, 0.0, sw, sh],
                    mode: SpriteMode::Normal,
                },
                card,
            ],
            None => vec![card],
        };
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(
                FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped,
            ) => {}
        }
        if over {
            self.finish_title("has been read");
        }
    }

    /// The title card is down — its beat ran, or a key took it. The
    /// level's tune starts with the level it was holding back.
    fn finish_title(&mut self, how: &str) {
        if matches!(self.run, RunState::TitleCard(_)) {
            self.run = RunState::Playing;
            log::info!("the level's title card {how}");
            if self.music_on {
                self.world.sound.play_music();
            }
        }
    }

    /// Start the bundle's film for a role, if it carries one: decode
    /// it with the pinned reader, hand its audio to the level's mixer
    /// as one voice that ends with the film, put its first
    /// presentation in the window, and let the player's clock run.
    /// The level's tune stands down while the film speaks.
    fn start_film(&mut self, role: &str) {
        let Some(file) = self.world.level
            .as_ref()
            .and_then(|l| l.manifest.films.iter().find(|f| f.role == role))
            .map(|f| f.file.clone())
        else {
            log::info!("no {role} film in the bundle: the game runs unframed");
            return;
        };
        let path = self.app.args.bundle().join(&file);
        let Ok(bytes) = std::fs::read(&path) else {
            log::warn!("the film {file} is not where the bundle says: playing nothing");
            return;
        };
        let Ok(stream) = is::Stream::parse(&bytes) else {
            log::warn!("the film {file} does not parse: playing nothing");
            return;
        };
        let (width, height) = (stream.width, stream.height);
        let Ok(movie) = stream.decode() else {
            log::warn!("the film {file} does not decode: playing nothing");
            return;
        };
        let name = file.rsplit('/').next().unwrap_or(&file).trim_end_matches(".is").to_owned();
        let secs: f64 = movie
            .frames
            .iter()
            .map(|p| u64::from(p.hold.max(1)) as f64 / 70.0)
            .sum();
        log::info!(
            "the film {name} starts: {} presentations over {secs:.1} s of film",
            movie.frames.len(),
        );
        self.world.sound.stop_music();
        if !self.app.args.mute {
            self.world.sound.play_film(&name, &movie.audio, movie.channels);
        }
        let player = films::FilmPlayer::new(&name, width, height, &movie);
        let Some(first) = player.first_rgba() else {
            log::warn!("the film {name} has no frames: playing nothing");
            return;
        };
        let Some(renderer) = &mut self.app.renderer else {
            return;
        };
        let tex = match self.app.film_tex {
            Some((t, w, h)) if w == width && h == height => {
                renderer.update_rgba(t, &first);
                t
            }
            _ => renderer.upload_rgba(&name, width as u32, height as u32, &first),
        };
        self.app.film_tex = Some((tex, width, height));
        // The player belongs to the state that can stand a film.
        if let RunState::LevelEnd { film, .. } = &mut self.run {
            *film = Some(player);
        }
    }

    /// The film's own frame: re-present as its clock turns, draw it
    /// into the whole window, and end it when its audio is done. The
    /// level underneath is untouched — a film borrows the window, not
    /// the world. Only a level's OWN named film is triggered, by that
    /// level's win (its SEP flight to the credits); `KONIEC` rides the
    /// bundle for the GAME's end, which this build does not reach
    /// (2026-11-30, the user: no end-of-game film after this level).
    fn frame_film(&mut self) {
        let RunState::LevelEnd { film, .. } = &mut self.run else { return };
        if let Some(player) = film.as_mut()
            && let Some(rgba) = player.next_rgba()
            && let (Some(renderer), Some((tex, _, _))) =
                (&mut self.app.renderer, self.app.film_tex)
        {
            renderer.update_rgba(tex, &rgba);
        }
        let over = film.as_ref().is_some_and(films::FilmPlayer::finished);
        let (Some(window), Some(renderer), Some(surface), Some((tex, _, _)), Some((w, h))) = (
            self.app.window.clone(),
            &mut self.app.renderer,
            &self.app.surface,
            self.app.film_tex,
            film.as_ref().map(films::FilmPlayer::size),
        ) else {
            return;
        };
        let size = window.inner_size();
        let (rect, (sw, sh)) = frame_for(
            whole_level(&self.app.args, self.world.level.as_ref()),
            self.app.zoom,
            size.width,
            size.height,
        );
        let [x, y, dw, dh] = films::fit(w as f32, h as f32, sw, sh);
        let camera = Camera::new(0.0, 0.0, sw, sh);
        let sprites = [Sprite {
            tex,
            src: [0, 0, w as u32, h as u32],
            dst: [x, y, dw, dh],
            mode: SpriteMode::Normal,
        }];
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                renderer.draw_to_window(&frame, &rect, &camera, &sprites);
                renderer.end_frame(frame);
            }
            Err(
                FrameUnavailable::Outdated | FrameUnavailable::Lost | FrameUnavailable::Skipped,
            ) => {}
        }
        if over {
            self.finish_film("ended");
        }
    }

    /// A film is over — its audio ran out, or a key skipped it. The
    /// level's tune comes back with the level — except after the
    /// level's OWN ending film: there the game is letting go, and a
    /// frame of tune before the window closes is not a thing to hear.
    fn finish_film(&mut self, how: &str) {
        let RunState::LevelEnd { asked, film } = &mut self.run else { return };
        if let Some(player) = film.take() {
            log::info!("the film {} {how}", player.name);
            self.world.sound.stop_film(&player.name);
        }
        // A film that is NOT the level's ending hands the tune back
        // with the level; after the ending the game is letting go.
        if self.music_on && !*asked {
            self.world.sound.play_music();
        }
    }

    fn done(&self) -> bool {
        // A level that is winning plays its own ending out: no
        // frame count or step target cuts the departure short.
        if self.ending_level() {
            return false;
        }
        if self.app.args.frames.is_some_and(|max| self.frame_count >= max) {
            return true;
        }
        // The step boundary is the loop's to hold (`sim_target`), so by
        // the time this is read the count is exactly the target, and a
        // second capture of the same state draws the same picture.
        self.phys_steps >= sim_target(self.app.args.steps.as_ref(), self.script.as_ref())
    }
}

/// The settle after a scripted scenario, in physics ticks.
///
/// Two seconds of the fixed step, said AS a count and not as
/// `2.0 / PHYS_DT`: that division runs at f32, which answers
/// 240.00000003, and the plain `as u64` cast then truncates it back to
/// 239 — one tick of the scenario's own end decided by a rounding
/// error.
const SCRIPT_SETTLE_TICKS: u64 = 240;

/// The step a run stops ON — its end of the simulation.
///
/// Named once on purpose: two places each answering "have we reached the
/// end?" from their own comparison let the run stop one step SHORT of
/// the scripted end on some frames and exactly on it on others, so two
/// runs of one `--script` scenario ended a step apart — the lion a fifth
/// of a pixel elsewhere, the water of a fall on another row — and their
/// `--shot` files got different hashes. A free function of two fields
/// rather than a method: `frame` must read it before the simulation's
/// field borrows begin.
fn sim_target(steps: Option<&u64>, script: Option<&Script>) -> u64 {
    match steps {
        Some(&max) => max,
        // A scripted scenario ends on its own: scenario + settle.
        None => script.map_or(u64::MAX, |sc| sc.end_tick() + SCRIPT_SETTLE_TICKS),
    }
}

/// Offscreen full-world still: draws the whole level once and saves it,
/// so placements can be checked without a window or a playtest.
fn run_shot(args: &Args, path: &std::path::Path) -> anyhow::Result<()> {
    let mut renderer = pollster::block_on(Renderer::new())?;
    let level = assets::load(&mut renderer, args.bundle())?;
    let (ww, wh) = world_size(&level);
    let (sx, sy) = spawn_point(args, &level);
    let lion = Lion::new(sx, sy);

    let mut sprites: Vec<Sprite> = Vec::new();
    if !args.no_bg {
        // Same placement math as the window: a camera covering the whole
        // world is exactly what the still shows.
        let shot_cam = FollowCam::new(ww * 0.5, wh * 0.5, ww, wh, ww, wh);
        for layer in &level.manifest.layers {
            let Some(tex) = level.layers.get(&layer.name) else { continue };
            let (lw, lh) = (layer.size.w, layer.size.h);
            for [x, y] in backdrop_tiles(layer, &shot_cam, wh) {
                sprites.push(Sprite {
                    tex: *tex,
                    src: [0, 0, lw, lh],
                    dst: [x, y, lw as f32, lh as f32],
                    mode: SpriteMode::Normal,
                });
            }
        }
    }
    // Optional headless simulation: advance every creature on the fixed
    // step before capturing, so movement can be verified without a
    // window (`--sim 12`).
    let water_tracks = build_water_tracks(&level);
    let mut ground = level.manifest.ground.polylines.clone();
    ground.extend(palm_platforms(&level));
    let terrain = {
        let mut t = terrain::Terrain::from_polylines(
            &ground,
            level.manifest.level.world_size.h as f32,
        );
        t.add_walls(&level_walls(&level));
        t
    };
    // The same one build pass the window runs: ownership once, animals
    // through it.
    let owners = ownership(&level.manifest.objects);
    let mut creatures = actors(&level, &owners);
    let lion_pos = (lion.x, lion.y);
    let ticks = (args.sim / PHYS_DT).round() as u64;
    for t in 0..ticks {
        for c in &mut creatures {
            c.step(PHYS_DT, &terrain, lion_pos, true, wh);
            if let Some(obj) = level.manifest.objects.get(c.src_index) {
                c.advance_playback(obj, PHYS_DT);
            }
        }
        if t % 120 == 0 {
            log::debug!("sim t={:.1}s creatures={}", t as f32 * PHYS_DT, creature_states(&creatures, &level.manifest.objects));
        }
    }
    log::info!("sim done t={}s {}", args.sim, creature_states(&creatures, &level.manifest.objects));

    let order = draw_order(&level.manifest.objects);
    for &i in &order {
        let obj = &level.manifest.objects[i];
        if obj.attached_to.is_some() {
            // A picture authored inside an animal's own record belongs to
            // the end of that animal. Nothing is defeated in this headless
            // view — no lion, no blows — so nothing has been left behind.
            continue;
        }
        if args.no_bg && is_decor(obj) {
            continue; // the test view draws no painted scenery
        }
        if owners[i] == Owner::Actor {
            // Live body once simulated (`--sim`); the rest pose at the
            // authored position otherwise — the bottom-line anchor
            // reproduces the authored placement exactly.
            let c = creatures.iter().find(|c| c.src_index == i);
            let (anim_i, frame, mirrored, x, y) = match c {
                Some(c) => {
                    let (a, f, m) = c.current_frame(obj);
                    (a, f, m, c.x, c.y)
                }
                None => {
                    let anim_i = obj.anims.iter().position(|a| a.state == "A_RUN").unwrap_or(0);
                    let frame = creatures::rest_frame(obj);
                    let h = sheet_frame(&level, &obj.anims[anim_i].sheet, frame).map_or(0, |f| f.h);
                    // Rest pose faces left (the authored `-n` natural
                    // pose): drawn unflipped. Swimmers draw as
                    // authored, never flipped.
                    let mirrored = !creatures::is_swimmer(obj) && !obj.anims[anim_i].mirrored;
                    let foot = obj.pos.y as f32 + h as f32;
                    (anim_i, frame, mirrored, obj.pos.x as f32, foot)
                }
            };
            if creatures::is_swimmer(obj) {
                // Swimmers are pinned to the pond line through their
                // water track; `y` equals pos.y for a resting swimmer.
                let origin_y = c.map_or(obj.pos.y as f32, |_| y);
                let sheet = &obj.anims[anim_i].sheet;
                let ring = water_tracks
                    .get(sheet)
                    .and_then(|t| t.get(frame))
                    .copied()
                    .unwrap_or(0);
                sprites.extend(swimmer_sprites(&level, ring, sheet, frame, mirrored, x, origin_y));
                continue;
            }
            if let Some(spr) = actor_sprite(&level, &obj.anims[anim_i].sheet, frame, mirrored, x, y)
            {
                sprites.push(spr);
            }
            continue;
        }
        let anim = obj.anims.first();
        let (frame, mirrored) =
            anim.map_or((0, false), |a| (a.frame as usize, a.mirrored));
        if let Some(spr) = object_sprite(&level, obj, frame, mirrored) {
            sprites.push(spr);
        }
    }
    // Same test view as the window: with the backdrops off (or with
    // --ground asked for), the ground draws as solid lines.
    if args.no_bg || args.ground {
        let dtex = renderer.upload_rgba("debug-px", 1, 1, &[255, 60, 60, 255]);
        sprites.extend(ground_line_sprites(&ground, dtex));
    }
    // A whole-level picture has no effects running: it simulates nothing.
    if let Some(spr) = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal) {
        sprites.push(spr);
    }

    let (pw, ph) = (ww as u32, wh as u32);
    let target = renderer.create_render_target("shot", pw, ph);
    let camera = Camera::new(0.0, 0.0, ww, wh);
    renderer.draw(&target, &camera, &sprites);
    let rgba = renderer.read_rgba(&target)?;
    image::save_buffer(path, &rgba, pw, ph, image::ColorType::Rgba8)?;
    log::info!("wrote {}/{}", path.display(), pw);
    Ok(())
}

fn world_size(level: &LevelAssets) -> (f32, f32) {
    (
        level.manifest.level.world_size.w as f32,
        level.manifest.level.world_size.h as f32,
    )
}

/// The line a body has to fall past to be out of this level. The level's
/// own number, cooked from its own descriptor: ZARIA.01's `main_back=2` is
/// `plan1.pcm` at 2 240×700, and the line is 500 px below that picture —
/// y = 1 200, the value the reference's per-level census prints for it.
/// The engine adds nothing of its own here and, unlike the picture's
/// bottom edge, does not answer a body that is merely out of sight.
fn death_line(level: &LevelAssets) -> f32 {
    level.manifest.level.death_line as f32
}

/// The lion being out: one of the lives the interface counts is spent and
/// the next one starts again at the last spot he marked — the level's start
/// until he reaches a crown, that crown's spot after — with his energy
/// back at the level's start number, because that is what a NEW life is.
/// ENGINE READING, an authored one: the shipped counter starts at 5, the
/// death verb's `dec` has no floor, and the two stages the original splits
/// this over (the step that notices, the next step that spends) land in
/// the same tick here — one frame of this engine IS one step. What the
/// original does at the count's zero is its loop's exit into its own
/// game-over routine — and this engine now has that frame (P5): a run that
/// frames its levels hands the last deflation to the MAIN MENU (see
/// `sync_run_state`), so the count reaching zero is where the run's end
/// begins. A measured run frames nothing and keeps the old honest half:
/// the count simply stops, and the log says so.
/// Both ways out of a life are this one law: running out of energy, and
/// falling past the level's line. A pit is not free in this level.
fn lose_a_life(
    lives: &mut u32,
    lion: &mut Lion,
    at: (f32, f32),
    cause: &str,
    deflate_ticks: i64,
) {
    if *lives == 0 {
        log::warn!(
            "the lion is {cause} with no lives left: the count stops here; \
             his last deflation ends on the main menu (a measured run just \
             stops the count)"
        );
    } else {
        *lives -= 1;
        log::info!("the lion is {cause}: {} lives left", *lives);
    }
    lion.respawn(at.0, at.1);
    lion.restore_energy();
    // The life is paid for with the authored animation the user asked
    // for by its look (2026-11-30): the lion deflating "like a
    // balloon" — his own `A_DEAD` rows on the `death` sheet, run at
    // the checkpoint before the next life is asked to do anything.
    // Any key skips them (`|K_ANY` is in the state's own record).
    lion.start_deflating(deflate_ticks);
}

/// Advance the scripted set pieces and test the lion against them:
/// the catapult needs a landing from above, everything else fires
/// on body contact (ladders/ropes unroll, palms shake).
/// Scenery kinds draw BEFORE interactive content: the shipped bake
/// order lists the central palms (ANIPL2) after their coconuts
/// (ANI2, `kokos`), which hid the fruit behind the leaves. Palms,
/// backdrop pictures and water paint behind props and actors.
fn is_backdrop(obj: &ll_cook::manifest::PlacedObject) -> bool {
    matches!(obj.kind.as_str(), "PICT" | "ANIBACK" | "ANITAB" | "WODA" | "PALMA")
}

/// Draw order: backdrops first (each group keeps manifest order).
fn draw_order(objects: &[ll_cook::manifest::PlacedObject]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..objects.len()).collect();
    order.sort_by_key(|&i| !is_backdrop(&objects[i])); // stable sort
    order
}

/// Painted decoration that is not part of the level's gameplay: static
/// pictures and their animated cousins. ZARIA.01's includes backdrop
/// art placed as objects (`pict_plan3..pict_plan6`) and leaf clusters
/// (`pict_lisc0`), so it is scenery the same as the plan layers — just
/// delivered through the object pipeline. This is what the test view
/// (`--no-bg`, `B`) drops along with the layers.
///
/// Deliberately NOT here: palms (their crowns are the pond platforms
/// and they hold the fruit), water (the swimmers' lane), ladders,
/// ropes, the catapult, stones, fruit, tools and their sparkles — all
/// things the lion can stand on, take or use.
fn is_decor(obj: &ll_cook::manifest::PlacedObject) -> bool {
    matches!(obj.kind.as_str(), "PICT" | "ANIBACK" | "ANITAB")
}

/// The row of the authored stone gesture (`A_KAMIEN`, `seq=stone`) at
/// which its art stops working at the stone: rows 0..6 are the lion
/// bent over it with the stick, row 7 is the stone gone and the lion
/// going over backwards. That is the moment the boulder comes loose.
const PRY_PUSH_ROW: usize = 7;

/// The lion's use key (`X`) put to work on the level's machinery: the
/// tool in the slot goes against the ONE boulder he is standing at — on
/// the side it rolls away from, within reach, and only a stone that
/// authored a switch, never just any rock — and the authored gesture
/// for it starts. One press, one stone: the level places three, each
/// with its own stop x and its own waterfall to close, so the lion has
/// to work on every one of them where it stands. The stone itself
/// comes loose when the gesture reaches [`PRY_PUSH_ROW`].
fn start_pry(
    boulders: &[Boulder],
    level: &LevelAssets,
    lion: &mut Lion,
    inventory: &mut Inventory,
    gesture_ticks: i64,
    sound: &sound::Sound,
) -> Option<usize> {
    let facing_left = lion.facing == Facing::Left;
    let nearest = boulders
        .iter()
        .filter(|b| {
            // Only a stone that authored a switch answers: the lion is
            // answering that switch, not pushing any rock it walks into.
            b.held() && level.manifest.objects.get(b.src_index)
                .is_some_and(|o| Boulder::waits_for(o).is_some())
        })
        .filter_map(|b| b.pry_reach(lion.x, lion.y, facing_left).map(|r| (b, r)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(b, _)| b);
    let Some(b) = nearest else {
        log::debug!("nothing within reach to work on at ({:.0},{:.0})", lion.x, lion.y);
        return None;
    };
    let wanted = b.src_index;
    // The stick is the tool for this: it is the one of the lion's kit
    // whose authored group is a thing you put against a stone.
    if inventory.selected() != Some(ItemKind::Stick) {
        log::debug!(
            "{} is not the tool for a boulder",
            inventory.selected().map_or("nothing", ItemKind::label)
        );
        return None;
    }
    let (bx, by) = (b.x, b.foot_y);
    if !lion.start_pry(gesture_ticks) {
        return None;
    }
    log::info!("the lion works on the boulder at ({bx:.0},{by:.0})");
    // Row 24 is `lewglaz.wav` = `lew` + `głaz`: the lion AND the boulder,
    // a two-word row naming the pair — which is exactly this act, and the
    // only row in the list that names it. It answers the press that starts
    // the work, not the stone coming loose: the gesture is the event the
    // player performs.
    sound.play("lewglaz.wav");
    Some(wanted)
}

/// Where the fruit leaves the hand, measured off the last row of the
/// `throw` sheet: that frame is 84×53 with its anchor 51,52 inside it,
/// and the arm reaches the frame's right edge — 32 px forward of the
/// anchor, 33 above it. ENGINE reading: the record gives no release
/// point, the picture does; the ROW it belongs to is the record's own
/// (see `throw_state_ticks`).
const THROW_HAND: (f32, f32) = (32.0, -33.0);

fn throw_hand(lion: &Lion) -> (f32, f32) {
    let dir = if lion.facing == Facing::Right { 1.0 } else { -1.0 };
    (lion.x + THROW_HAND.0 * dir, lion.y + THROW_HAND.1)
}

/// The length of the throw in physics ticks, and the tick its LAST row
/// begins at. The .MOV rows are milliseconds at four times the state's
/// own clock (the same reading every other state here uses), and the
/// window plays the row list evenly across the ticks the lion's state
/// lasts — so the release tick is asked of the very animator the draw
/// path uses, and the physics and the picture cannot drift apart: the
/// fruit is let go at the first tick that draws the last frame, and not
/// one tick before it.
fn throw_state_ticks(tl: &StateTimeline) -> (i64, i64) {
    let feed_rows = |d: u32| rows::row_tick(d, rows::TIME_FEED_SCALE);
    let rows: i64 = tl.timeline.iter().map(|(_, d)| feed_rows(*d)).sum();
    let last = match tl.timeline.len() {
        0..=1 => return (rows, 0),
        n => n - 1,
    };
    if rows <= 0 {
        return (0, 0);
    }
    let mut a = Animator::new();
    a.set_timeline(tl, Tempo::Cycle(rows as f32 * PHYS_DT));
    let release = (1..=rows)
        .find(|_| a.advance_entry(PHYS_DT) == last)
        .unwrap_or(rows);
    (rows, release)
}

/// The throw asked for. He needs something to throw, and it is the fruit
/// in the bag rather than the thing in his hand: his script raises
/// `A_RZUT` on `A_RZUT(1)=K_ALT` with no tool condition and no
/// ammunition line anywhere, so the bag is the only place "he has nothing
/// in his hand" can be answered. The fruit itself is spent later, at the
/// row the hand opens (see the tick loop), so a gesture cut short by a
/// blow costs him nothing.
fn start_throw(lion: &mut Lion, inventory: &mut Inventory, rows: i64) -> bool {
    if inventory.count(ItemKind::Coconut) == 0 {
        log::debug!("nothing to throw at ({:.0},{:.0}): the bag is empty", lion.x, lion.y);
        return false;
    }
    if !lion.start_throw(rows) {
        return false;
    }
    log::info!("the lion draws back the fruit he carries, {} rows of A_RZUT", rows);
    true
}

/// What taking an item out of the level makes heard.
///
/// The level asks most of it itself: both tool groups write `sample=10`
/// on their member lines (`KIJ.GRP`, `KILOF.GRP`) and row 10 of this
/// level's list is `przedm.wav` — `przedmiot`, "object". The fruit asks
/// for NOTHING: ZARIA.01's 16 `POCISK` placements carry no `sample=`
/// word at all, which is why picking a coconut up was silent while a
/// pickaxe was not. The level still names the sound for it — row 9 of
/// its own list is `kokos.wav`, and that body's art is `kokos.ani`
/// (`pocisk_kokos`): the sample and the sprite are the SAME word, so
/// playing it is reading the level, not inventing a sound (the user,
/// 2026-11-30: "kokos.wav should be a sound of collecting
/// coconut(pocisk)"). An authored row always outranks that name.
enum Pickup {
    /// The row the object's own placement authored.
    Authored(u32),
    /// The level's sample under this name.
    Named(&'static str),
    /// As silent as the level left it.
    Silent,
}

fn pickup_sound(kind: ItemKind, authored: Option<u32>) -> Pickup {
    match authored {
        Some(n) => Pickup::Authored(n),
        None if matches!(kind, ItemKind::Coconut) => Pickup::Named("kokos.wav"),
        None => Pickup::Silent,
    }
}

/// One physics tick of everything in the air: the body flies under its
/// own record's launch, reaches an animal once (the same one-hit-per-id
/// law one machete blow uses, with the blow's force — it is his throw,
/// and it must reach what his arm reaches), and is spent by the meeting:
/// the reference's answer entry for `POCISK` ends by SPENDING the object.
/// Anything the air gives up is taken out here, smoke included.
/// What the animals that carry one let go of, at the row their own
/// reach opens on: the body is the record their own placement named —
/// its art, its smoke, its class — and what it costs the lion is the
/// animal's authored `damage=`, the same number its bite carries. The
/// animal's facing already answers which way: `Creature::step` turns it
/// toward the lion its attack is aimed at.
fn step_animal_throws(
    creatures: &mut [Creature],
    ammo: &BTreeMap<usize, ThrowRecord>,
    thrown: &mut Vec<Thrown>,
    next_id: &mut u32,
    objects: &[PlacedObject],
) {
    for c in creatures.iter_mut() {
        if !c.throw_due() {
            continue;
        }
        let Some(record) = ammo.get(&c.src_index) else {
            continue;
        };
        let (hx, hy) = c.throwing_hand();
        let id = *next_id;
        *next_id += 1;
        thrown.push(Thrown::aimed_at(
            record,
            (hx, hy),
            c.facing,
            c.throw_aim(),
            id,
            c.src_index,
            c.attack_damage(),
        ));
        let (ax, ay) = c.throw_aim();
        log::info!(
            "the {} at ({:.0},{:.0}) throws what its own record carries: a {} leaves it at \
             ({hx:.0},{hy:.0}), aimed at ({ax:.0},{ay:.0}), {:.0} off the lion",
            kind_of(objects, c.src_index),
            c.x,
            c.y,
            kind_of(objects, record.src_index),
            c.attack_damage(),
        );
    }
}

/// What is in the air meets what is on the ground. A thrown body is a
/// body of the level's own `POCISK` class; WHICH of the class's records
/// it flies under — the fruit hung on the trees, or the egg a bird's own
/// record carries — is the body's own `src_index`, and the art it draws
/// with comes from the same place.
// Passed field by field like the other step helpers: the caller holds
// `lion` borrowed, so no `&mut self` can reach this code.
#[allow(clippy::too_many_arguments)]
fn step_throws(
    thrown: &mut Vec<Thrown>,
    creatures: &mut [Creature],
    lion: &mut Lion,
    lion_box: Option<(f32, f32, f32, f32)>,
    hit_len: i64,
    powers: &Powers,
    level: &LevelAssets,
    terrain: &Terrain,
    sound: &sound::Sound,
) {
    let objects = &level.manifest.objects;
    let world = world_size(level);
    for t in thrown.iter_mut() {
        let obj = &objects[t.src_index()];
        let what = kind_of(objects, t.src_index());
        // The state that draws it runs on the physics clock, so the
        // smoke of a body that stopped is over in the same time whether
        // this run is live or recorded.
        t.advance_playback(obj, PHYS_DT);
        if t.flying() {
            let here = thrown_box(level, t);
            // An animal's throw is aimed at the lion; the lion's own
            // fruit is aimed at the animals, and the reference's answer
            // entry for `POCISK` spends it there.
            if t.thrower().is_some() {
                if let Some(lb) = lion_box
                    && t.damage() > 0.0
                    && boxes_hit(here, lb)
                {
                    // The body an animal threw is that animal's attack, so
                    // the same answer as its teeth: invisibility and the
                    // armor both take it, and it is spent either way.
                    if powers.takes_damage() && lion.hit_from(t.pos().0, t.damage(), hit_len) {
                        // His cry: the comment above is right that an
                        // animal's throw IS that animal's attack, so it is
                        // answered as its teeth are. Row 12, `au.wav`, the
                        // only cry in the list. NOT the fruit's row: what an
                        // animal carries is its own record's body (a bird's
                        // egg among them), and `kokos` is the coconut.
                        sound.play("au.wav");
                        log::info!(
                            "the thrown {what} reaches the lion at ({:.0},{:.0}): energy {:.0}",
                            t.pos().0,
                            t.pos().1,
                            lion.energy()
                        );
                    } else {
                        log::debug!(
                            "the thrown {what} reaches the lion at ({:.0},{:.0}) and takes nothing",
                            t.pos().0,
                            t.pos().1
                        );
                    }
                    t.spend();
                }
            } else {
                for c in creatures.iter_mut() {
                    if c.phase() == Phase::Dying || !boxes_hit(here, c.body_box()) {
                        continue;
                    }
                    let before = c.hp();
                    if !c.hit_by_lion(t.id(), LION_CONTACT_DAMAGE) {
                        continue;
                    }
                    log::info!(
                        "the thrown {what} reaches the {} at ({:.0},{:.0}): life {} -> {}{}",
                        kind_of(objects, c.src_index),
                        c.x,
                        c.y,
                        before,
                        c.hp(),
                        if c.phase() == Phase::Dying { ", it dies" } else { "" }
                    );
                    // The animal's own answer — being hit, or dying — is
                    // asked by its own state (`Creature::just_asked`), not
                    // from here. Nothing else speaks: the fruit's row was
                    // this engine's reading for the impact, and the ear
                    // refused it (2026-11-30) — a hit that answers with
                    // the thing's own name reads as a wrong sound, and
                    // the level writes no row for an impact.
                    t.spend();
                    break;
                }
            }
        }
        // The ground, the map's edge or the guard ends the flight; only
        // the animal it met is already reported above.
        let (was_flying, flown, x, y) = (t.flying(), t.flown(), t.pos().0, t.pos().1);
        t.step(PHYS_DT, terrain, world);
        if was_flying && !t.flying() {
            if x < 0.0 || x > world.0 || y > world.1 {
                log::info!(
                    "the thrown {what} is out of the level at ({x:.0},{y:.0}), {flown:.2} s \
                     into its flight — no ground took it"
                );
            } else if flown >= FLIGHT_GUARD {
                log::info!(
                    "the thrown {what} runs out of flight at ({x:.0},{y:.0}): the record ends \
                     nothing, so this engine does"
                );
            } else {
                // The ground stopping the lion's own fruit makes no
                // sound: no state and no placement names a row for an
                // impact, and the fruit's row played here was this
                // engine's reading — the ear refused it (2026-11-30),
                // since a thrown thing that sounds like its own name on
                // every landing reads as the wrong sound. The level's
                // silence is the answer; what was hit, if anything was,
                // says so with its own state's word.
                log::info!(
                    "the thrown {what} comes down at ({x:.0},{y:.0}), {flown:.2} s into its flight"
                );
            }
        }
    }
    thrown.retain(|t| t.alive());
}

/// The box a thrown body presents: the frame its own record draws, stood
/// on the body's point (bottom-centre, as every body here is measured).
/// The coconut's own picture is 12×13; what the record draws is what can
/// be met, exactly as it is for the lion (`lion_body`).
fn thrown_box(level: &LevelAssets, t: &Thrown) -> (f32, f32, f32, f32) {
    let obj = &level.manifest.objects[t.src_index()];
    let (anim, frame, _) = t.frame_to_draw(obj);
    let (x, y) = t.pos();
    let (w, h) = sheet_frame(level, &obj.anims[anim].sheet, frame)
        .map_or((12.0, 13.0), |f| (f.w as f32, f.h as f32));
    (x - w / 2.0, y - h, x + w / 2.0, y)
}

/// One physics tick of the cliff head: the boulders roll under their
/// authored words to the x each of their own placements names, a
/// boulder that stands up becomes ground (its `A_STAND` is authored
/// `SOLID`), the waterfall whose column it now lies across stops, and
/// when every fall of the level is closed the pool's own edge is
/// answered — its supply is cut, its art becomes the still pool, and
/// the shore opens. True when any of that happened this tick, which is
/// when the terrain has to be rebuilt: a seated boulder is one-way
/// ground AND the faces of its body. `column_speed` is
/// how fast the water of a fall that still runs moves — the level's
/// word (`World::water_speed`, resolved from `manifest.gameplay`),
/// cooked at the art's own pattern `COLUMN_SPEED_PX_PER_S`.
fn step_machinery(
    boulders: &mut [Boulder],
    falls: &mut [Waterfall],
    water: &mut Option<Supply>,
    column_speed: f32,
    terrain: &mut Terrain,
    manifest: &Manifest,
    world_h: f32,
) -> bool {
    if boulders.is_empty() {
        return false;
    }
    let mut new_ground = Vec::new();
    let mut new_faces = Vec::new();
    for b in boulders.iter_mut() {
        let Some(obj) = manifest.objects.get(b.src_index) else { continue };
        if b.step(obj, PHYS_DT, terrain, world_h) {
            if let Some(top) = b.platform() {
                new_ground.push(top);
            }
            // The same `SOLID` word that makes its top ground makes its
            // sides a wall: a stone that has come to rest is part of the
            // rock, and the next one along is IN FRONT of him, not under
            // his feet.
            if let Some(faces) = b.side_walls(obj) {
                new_faces.extend(faces);
            }
        }
    }
    if !new_ground.is_empty() {
        terrain.add_platforms(&new_ground);
    }
    if !new_faces.is_empty() {
        terrain.add_walls(&new_faces);
        log::info!(
            "the seated stones are part of the rock now: {} faces added",
            new_faces.len()
        );
    }
    let mut changed = false;
    for f in falls.iter_mut() {
        f.step(PHYS_DT, column_speed);
        if f.flowing() && boulders.iter().any(|b| f.plugged_by(b)) {
            changed |= f.cut();
        }
    }
    if !falls.is_empty()
        && falls.iter().all(|f| !f.flowing())
        && let Some(w) = water.as_mut()
        && let Some(obj) = manifest.objects.get(w.src_index)
    {
        w.cut(obj);
        changed = true;
    }
    changed
}

/// The lake answers its own creatures. With the supply cut, the ones it
/// placed under the water come out — the two fish of the head and the
/// spider at the foot of its falls — and are drawn and walk about from
/// then on. Held in manifest order, like every other live list here.
/// The supply is cut, and everything the level placed in its own water
/// comes back out of it: the fish of its pool and the spider at the foot
/// of its falls, and the balloons that hung under the lake (the user,
/// 2026-11-30: "baloon below water should appears after water dissapears
/// same way like fishes and spider"). One release for one law — see
/// `split_in_the_water`, which is what held them back at load. Both lists
/// go back in manifest order and their placements stop being hidden.
fn lake_answers_what_it_held(
    creatures: &mut Vec<Creature>,
    waiting: &mut Vec<Creature>,
    balloons: &mut Vec<Balloon>,
    waiting_balloons: &mut Vec<Balloon>,
    hidden: &mut Vec<usize>,
) {
    if waiting.is_empty() && waiting_balloons.is_empty() {
        return;
    }
    let let_go: Vec<usize> = waiting.iter().map(|c| c.src_index).collect();
    creatures.append(waiting);
    creatures.sort_by_key(|c| c.src_index);
    let free: Vec<usize> = waiting_balloons.iter().map(|b| b.src_index).collect();
    balloons.append(waiting_balloons);
    balloons.sort_by_key(|b| b.src_index);
    hidden.retain(|i| !let_go.contains(i) && !free.contains(i));
    log::info!(
        "the water is gone: {} creatures and {} balloons come out of it",
        let_go.len(),
        free.len()
    );
}

/// Splits things the level PLACED at a position into what stands and what
/// its own water hides while the supply runs. `Supply::lives_in_the_water`
/// is the one predicate for that — the level's region, or the column of
/// one of its falls — and it is the same question for a creature the level
/// set on a rock under a fall and for a balloon hanging in the middle of
/// its lake. The hidden placements go to `hidden`, which is how the object
/// pipeline stops drawing them; `src_index` says which placement each one
/// is.
fn split_in_the_water<T>(
    placed: Vec<T>,
    src_index: impl Fn(&T) -> usize,
    objects: &[PlacedObject],
    water: &Supply,
    falls: &[Waterfall],
    hidden: &mut Vec<usize>,
) -> (Vec<T>, Vec<T>) {
    let (mut dry, mut wet) = (Vec::new(), Vec::new());
    for p in placed {
        let i = src_index(&p);
        let in_water = objects
            .get(i)
            .is_some_and(|o| water.lives_in_the_water(&o.pos, falls));
        if in_water {
            hidden.push(i);
            wet.push(p);
        } else {
            dry.push(p);
        }
    }
    (dry, wet)
}

fn tick_gadgets(
    gadgets: &mut [Gadget],
    level: &LevelAssets,
    lion: &mut Lion,
    sound: &sound::Sound,
) {
    for g in gadgets {
        let Some(obj) = level.manifest.objects.get(g.src_index) else { continue };
        g.step(obj, PHYS_DT);
        // What a machine sounds like is written on its own state
        // (`sample=` + `smpauto`), so it ASKS, at the row and on the clock
        // its own art plays at: the ladder's `A_DROP` is `drab.wav` at its
        // second row, and `[A_RUN]` of `KATAPULT` asks the plant's own
        // `katapult.wav` at the seventh row of ten — the whip of the
        // throw, which is why the fling below no longer plays it. A machine
        // the level said nothing about (palms, rope, the parked crown) is
        // silent, and that is its silence.
        if let Some(row) = g.just_asked() {
            sound.play_index(row);
        }
        // The throw invokes at the END of the plant's animation —
        // and only while the lion is still on it. If he walked or
        // jumped off meanwhile, the cycle completes into nothing.
        if g.take_fling() {
            let still_on = gadget_box(level, obj, 0, obj.anims[0].mirrored).is_some_and(|b| {
                lion.x + 20.0 > b.0
                    && lion.x - 20.0 < b.2
                    && lion.y > b.1 - 40.0
                    && lion.y < b.1 + 60.0
            });
            if still_on {
                lion.launch(gadgets::FLING_VELOCITY, gadgets::FLING_DRIFT_X);
                log::info!("catapult fling at ({:.0},{:.0})", lion.x, lion.y);
            } else {
                log::debug!("catapult throw cancelled: the lion left the plant");
            }
            continue;
        }
        if g.winding() {
            // While the plant animates, its (moving) top is a
            // temporary one-way surface: the lion can stand on it —
            // natural idle pose, can walk or jump off like any
            // ground — and it carries him down through the bend.
            let (frame, mirrored) = g.current_frame(obj);
            let Some(b) = gadget_box(level, obj, frame, mirrored) else {
                continue;
            };
            if lion.vy >= 0.0
                && lion.x + 20.0 > b.0
                && lion.x - 20.0 < b.2
                && lion.y >= b.1 - 6.0
                && lion.y <= b.1 + 30.0
            {
                lion.y = b.1;
                lion.vy = 0.0;
                lion.set_temp_ground();
            }
            continue;
        }
        if !g.held() {
            continue;
        }
        let (frame, mirrored) = g.current_frame(obj);
        let Some(b) = gadget_box(level, obj, frame, mirrored) else { continue };
        // PALMA crowns answer the rising edge only — one brush is
        // exactly one sway cycle, standing on one never re-arms it.
        if !g.contact(obj, gadget_touches(&obj.kind, b, lion)) {
            continue;
        }
        if g.touch(obj) {
            log::info!("gadget {} triggered", obj.kind.to_lowercase());
        }
    }
    }

/// Who may trigger a gadget, per family:
/// - `KATAPULT`: only landing ON it from above (a fling, not a brush);
/// - `PALMA`: real body contact with the art box only — one sway
///   cycle per brush (edge-triggered, see `Gadget::contact`);
/// - `LINA` ropes: any body contact — you jump up and grab the rope,
///   and it drops down to the ground where you can climb it;
/// - `DRABINKA` ladders: contact only inside a catapult-launched arc
///   (the level's opening routes the lion through the throw), so a
///   running or ordinary jump must not unroll them.
fn gadget_touches(kind: &str, b: (f32, f32, f32, f32), lion: &Lion) -> bool {
    if kind.eq_ignore_ascii_case("KATAPULT") {
        return lion.vy > 0.0
            && lion.y > b.1 - 8.0
            && lion.y < b.1 + 24.0
            && (lion.x - (b.0 + b.2) / 2.0).abs() < ((b.2 - b.0) / 2.0 - 4.0).max(8.0);
    }
    if kind.eq_ignore_ascii_case("PALMA") {
        // Palms are platforms: their sway starts on REAL contact
        // only — body inside the art box, no halo — and
        // `Gadget::contact` fires exactly one sway cycle per brush.
        return lion.y > b.1
            && lion.y - 56.0 < b.3
            && lion.x + 20.0 > b.0
            && lion.x - 20.0 < b.2;
    }
    // Shared body-vs-box test; `slack_x` widens the horizontal span
    // (ladders/ropes are thin props — their trigger zone reaches
    // ~25 px beyond the art box so a gentle aimed hop taps them).
    let in_y = lion.y > b.1 - 58.0 && lion.y - 56.0 < b.3;
    let x_overlap = |slack_x: f32| {
        lion.x + 20.0 + slack_x > b.0 && lion.x - 20.0 - slack_x < b.2
    };
    if kind.eq_ignore_ascii_case("DRABINKA") {
        lion.launched && in_y && x_overlap(25.0)
    } else {
        in_y && x_overlap(25.0)
    }
}

/// The drawn art box of one frame at a placement — the exact geometry
/// of `Sprite::anchored`, mirroring included. Every trigger, climb
/// window and collision query uses this, so physics always matches
/// what is on screen.
fn frame_box(
    pos: ll_cook::manifest::PointI32,
    f: &ll_cook::manifest::SpriteFrame,
    mirrored: bool,
) -> (f32, f32, f32, f32) {
    let (x, y) = (pos.x as f32, pos.y as f32);
    let (ax, ay) = (f.source_anchor.x as f32, f.source_anchor.y as f32);
    // Mirroring follows `Sprite::anchored`: a flipped frame draws at
    // `pos + anchor - w .. pos + anchor`. Ignoring it leaves a
    // mirrored prop's physics ~one frame-width off its art.
    let l = if mirrored { x + ax - f.w as f32 } else { x - ax };
    (l, y - ay, l + f.w as f32, y - ay + f.h as f32)
}

/// The ground drawn as SOLID lines: the rectangles to draw, in world
/// coordinates. A segment is walked along its longer axis, one 1px cell
/// per step — the renderer draws axis-aligned rectangles, so a slanted
/// segment otherwise becomes the box between its endpoints, and ZARIA.01's
/// ground is mostly gentle slopes (49 of its 61 segments are diagonal),
/// which is what turns into a wall of blocks. Axis-aligned runs stay one
/// rectangle each.
fn ground_line_rects(polylines: &[Vec<ll_cook::manifest::PointI32>]) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    for poly in polylines {
        for w in poly.windows(2) {
            let (x1, y1) = (w[0].x as f32, w[0].y as f32);
            let (x2, y2) = (w[1].x as f32, w[1].y as f32);
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dx == 0.0 || dy == 0.0 {
                out.push([
                    x1.min(x2),
                    y1.min(y2),
                    dx.abs().max(1.0),
                    dy.abs().max(1.0),
                ]);
                continue;
            }
            let steps = dx.abs().max(dy.abs()) as u32;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                out.push([x1 + dx * t, y1 + dy * t, 1.0, 1.0]);
            }
        }
    }
    out
}

/// The solid ground lines as sprites over the debug pixel.
fn ground_line_sprites(polylines: &[Vec<ll_cook::manifest::PointI32>], tex: TexId) -> Vec<Sprite> {
    ground_line_rects(polylines)
        .into_iter()
        .map(|dst| Sprite {
            tex,
            src: [0, 0, 1, 1],
            dst,
            mode: SpriteMode::Normal,
        })
        .collect()
}

/// The drawn art box of a gadget's current frame — the same geometry
/// the renderer uses, so a mirrored prop's physics sits on its art.
fn gadget_box(
    level: &LevelAssets,
    obj: &ll_cook::manifest::PlacedObject,
    frame_idx: usize,
    mirrored: bool,
) -> Option<(f32, f32, f32, f32)> {
    let f = sheet_frame(level, &obj.anims[0].sheet, frame_idx)?;
    Some(frame_box(obj.pos, f, mirrored))
}

/// The climbable the lion can grip right now, if any: a ladder/rope
/// that has REACHED its extended (parked) state, whose rung column
/// the body is inside. (Palms are NOT climbables — the authored data
/// makes their crowns plain one-way platforms, jumped onto.) Feeds
/// `Lion::set_climb` each tick.
fn climb_zone(gadgets: &[Gadget], level: &LevelAssets, lion: &Lion) -> Option<ClimbZone> {
    gadgets.iter().find_map(|g| {
        let obj = level.manifest.objects.get(g.src_index)?;
        let rope = obj.kind.eq_ignore_ascii_case("LINA");
        if !rope && !obj.kind.eq_ignore_ascii_case("DRABINKA") {
            return None;
        }
        if !g.parked(obj) {
            return None; // still stowed or mid-unroll
        }
        let (frame, mirrored) = g.current_frame(obj);
        let (l, t, r, b) = gadget_box(level, obj, frame, mirrored)?;
        let z = ClimbZone { left: l, right: r, top: t, bottom: b, rope };
        in_reach(lion, &z).then_some(z)
    })
}

/// Offer window for every climbable — deliberately identical to the
/// grip window inside `Lion::step` (the lesson of the ladder parity
/// bug: a narrower offer silently eats grips).
fn in_reach(lion: &Lion, z: &ClimbZone) -> bool {
    lion.x > z.left - 18.0
        && lion.x < z.right + 18.0
        && lion.y > z.top - 6.0
        && lion.y - 56.0 < z.bottom + 6.0
}

/// One-line debug view of every live creature (kind @ x, foot y).
fn creature_states(creatures: &[Creature], objects: &[ll_cook::manifest::PlacedObject]) -> String {
    creatures
        .iter()
        .map(|c| {
            format!(
                "{}@({:.0},{:.0})",
                objects[c.src_index].kind.to_lowercase(),
                c.x,
                c.y
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where one authored backdrop layer sits for this camera: the list of
/// destination rectangles, in world coordinates, to draw its art over.
///
/// The authored `speed` percent per axis (`BakedLayer::scroll`) is how
/// fast the layer follows the camera: 100 pins it to the world (the
/// main backdrop), 39 lets it crawl at 39% of the camera's pace. The
/// two axes have separate numbers in the data (`39,40;85,66;100,100`),
/// so the backdrop drifts on both — sideways AND up/down, in both
/// directions, not only as the level scrolls right.
///
/// Two rules keep the picture whole while it drifts:
///
/// - a layer narrower than the view repeats sideways, because the
///   authored plans are smaller than the 2240px level;
/// - a backdrop never uncovers the top of the view. The plans were
///   painted with their ground lines aligned (the far one is 475px of
///   a 700px world), so pure bottom alignment would leave the sky
///   missing up high: instead the layer is pulled up to cover, which
///   is what the reference shows — the far layer's own sky band sits
///   at the top of the frame at ground level, and no band of repeated
///   jungle ever appears
///   (`reference/video/zax37/ZARIA.01.mkv`, the high-branch shots).
fn backdrop_tiles(layer: &BakedLayer, cam: &FollowCam, wh: f32) -> Vec<[f32; 2]> {
    let lw = layer.size.w as f32;
    let (x0, y0) = backdrop_anchor(layer, cam, wh);
    let first = ((cam.left - x0) / lw).floor() as i64;
    let last = ((cam.left + cam.view_w - x0) / lw).floor() as i64;
    (first..=last)
        .map(|k| [x0 + k as f32 * lw, y0])
        .collect()
}

/// A layer's own top-left for this camera: the camera position scaled
/// by `1.0 - authored speed` on each axis, with the never-uncovers-the-
/// top rule on the vertical one.
fn backdrop_anchor(layer: &BakedLayer, cam: &FollowCam, wh: f32) -> (f32, f32) {
    let [sx, sy] = layer.scroll;
    let (px, py) = (sx as f32 / 100.0, sy as f32 / 100.0);
    (
        cam.left * (1.0 - px),
        (wh - layer.size.h as f32 + cam.top * (1.0 - py)).min(cam.top),
    )
}

/// Where a placement that RIDES one of the level's parallax planes
/// stands for this camera: `(dx, dy)` to add to the position the level
/// wrote. The level says which plane a placement belongs to in
/// `plany=` and how fast that plane drifts in `speed=`, and the two
/// combine into the original's own law: an object placed at x on a
/// plane scrolling at 85% shows at `x - 0.85·camera`, which is what
/// the reference build measures for the background snake in ZARIA.01.
/// A plane that moves at the world's own pace is the world: nothing is
/// added, and a placement the level never put on a plane stays exactly
/// where it was placed.
///
/// This is the plane's drift only, without the bottom-alignment the
/// drawn plans get (`backdrop_anchor`): that keeps a short plan from
/// uncovering the sky and is this engine's choice; the object's
/// coordinates belong to the level's world, not to the plan image.
fn plane_shift(layer: &BakedLayer, cam: &FollowCam) -> (f32, f32) {
    let (px, py) = (
        layer.scroll[0] as f32 / 100.0,
        layer.scroll[1] as f32 / 100.0,
    );
    (cam.left * (1.0 - px), cam.top * (1.0 - py))
}

/// The plane a placement rides, when the level really put it on one:
/// `None` for the world, and for any plane that moves with the world.
fn rides_a_plane(layers: &[BakedLayer], obj: &PlacedObject) -> Option<usize> {
    let z = obj.plane?;
    layers
        .get(z)
        .filter(|l| l.scroll != [100, 100])
        .map(|_| z)
}

fn find_timeline<'a>(
    anims: &'a [StateTimeline],
    state: &str,
    sheet: &str,
) -> Option<&'a StateTimeline> {
    anims
        .iter()
        .find(|a| a.state == state)
        .or_else(|| anims.iter().find(|a| a.sheet == sheet))
}

/// The pace a climb may go at, read off the art that draws it: the pull
/// one cycle of the pose shows, over the clock those very rows run at.
///
/// A climbing hand keeps its grip while the body rises to it, so what a
/// row's successor climbs is exactly how much LOWER the gripping hand sits
/// above his feet in that successor: the top of a frame's art IS that hand
/// (`ll_cook` crops a frame to its ink and stands it on his feet), and the
/// drops around the whole cycle are that cycle's climb. Divide it by the
/// cycle's own seconds — the record's row-ms at the ÷4 state-feed clock,
/// the clock `Action::Climb` plays those rows at — and the picture pulls
/// itself up at the pace it draws. Nothing is invented: the reported
/// trouble was a body rising at 150 px/s on art that draws a third of
/// that, which reads as a lion climbing past his own hands (the user,
/// 2026-11-30: "animation of clawling is to slow").
///
/// The answer is also required to be a pace a player can steer — inside
/// the band of this level's other ways up (`manifest.gameplay`'s
/// climb pace) —
/// because art that measures outside it is art this engine should not
/// build a climb out of. `None` sends the climb to the record's own
/// climbing pace (`lion::CLIMB_PACE_FALLBACK_PX_PER_S`), as a bundle
/// with no climb art does.
/// The two look gestures as the game loads them. The rows are the
/// record's, in order, untouched — EXCEPT the crouch, whose list is a
/// there-and-back (squat to its deepest row, then the way up again):
/// the authored state writes `WAIT !K_DOWN` on that deepest row, which
/// says what a held Down MEANS — stay at the bottom of the squat
/// while the key is held — and the way-up rows belong to letting go,
/// which in this engine leaves for Idle. So `wait_at = Some(f)` cuts
/// the list at the first row drawing art frame `f` and ENDS it there:
/// the held state's last frame is the crouch itself. Look-up passes
/// `None` — its rows already end on the glance.
fn look_timeline(
    anims: &[StateTimeline],
    state: &str,
    art: &str,
    wait_at: Option<usize>,
) -> Option<StateTimeline> {
    let mut tl = find_timeline(anims, state, art).cloned()?;
    if let Some(frame) = wait_at
        && let Some(end) = tl.timeline.iter().position(|(f, _)| *f == frame)
    {
        tl.timeline.truncate(end + 1);
    }
    Some(tl)
}

fn climb_pace_px_per_s(manifest: &Manifest, tl: &StateTimeline) -> Option<f32> {
    let sheet = manifest.sheets.iter().find(|s| s.name == tl.sheet)?;
    let rows = &tl.timeline[rows::tail_loop_start(tl)..];
    let last = rows.last()?;
    if rows.len() < 2 {
        return None;
    }
    // The gripping hand's height above his feet, one frame of the cycle
    // at a time, the last row followed back round to the first.
    let hand_above_feet = |frame: usize| sheet.frames.get(frame).map(|f| f.anchor.y as f32);
    let mut pull = 0.0f32;
    let mut seconds = 0.0f64;
    let mut prev = hand_above_feet(last.0)?;
    for (frame, ms) in rows {
        let now = hand_above_feet(*frame)?;
        pull += (prev - now).max(0.0);
        prev = now;
        seconds += f64::from(*ms);
    }
    seconds /= 1_000.0 * f64::from(rows::TIME_FEED_SCALE);
    let pace = (pull > 0.0 && seconds > 0.0).then(|| (f64::from(pull) / seconds) as f32);
    // The band is the level's own law — `manifest.gameplay` carries
    // it and the field's doc says why these edges. This reads it.
    let band = manifest.gameplay.climb_pace_min..=manifest.gameplay.climb_pace_max;
    pace.filter(|p| band.contains(p))
}

/// The floor a climb is OFFERED at, whatever its art measures.
///
/// Its base is the level's own number: `A_KILOF`'s `m 9,-40`, forty px a
/// pull over a pass a second — the only climb in any shipped level that
/// writes its own lift (`lion::CLIMB_PACE_FALLBACK_PX_PER_S`). On top of
/// it sits five px the PLAYER asked for, on the ladder specifically
/// (the user, 2026-11-30: "ladders climbing is now to slow", "increase
/// ladder pace to 40"; then, 2026-12-01: "ladder climbing 5px faster").
/// 45 is therefore not a speed written beside an animation either: it is
/// the record's climb, and a player's five px over it.
///
/// Only a climb whose own art measures BELOW the floor is touched by it.
/// This level's ladder pose draws 31 px/s, so it is offered at the floor;
/// its rope pose draws 58.8 and keeps exactly that.
const OFFERED_CLIMB_FLOOR_PX_PER_S: f32 = lion::CLIMB_PACE_FALLBACK_PX_PER_S + 5.0;

/// The pace a climb is actually offered at: what the prop's own art
/// draws, and never below the floor above. This level's ladder pose draws
/// only ~31 px/s of its own, and the player called that too slow three
/// times over; its rope draws 58.8 and is left exactly there.
///
/// What gives way to reach the floor is distance per cycle, never the
/// pose: a climb's rows keep the clock the record wrote and the body
/// carries 1.45x what the hands draw. The original used that licence
/// harder — the reverse-engineering record measured its climb at ~100
/// source px/s on this same art, over 3x what these frames pull. A prop
/// whose art already draws more keeps its own measure exactly.
fn offered_climb_pace(manifest: &Manifest, tl: &StateTimeline) -> f32 {
    let measured = climb_pace_px_per_s(manifest, tl);
    measured.map_or(0.0, |p| p.max(OFFERED_CLIMB_FLOOR_PX_PER_S))
}

/// The deflation given enough of its own rows to cover the tune it is
/// heard with: the state's rows as the record wrote them, then its OWN
/// tail loop (`loops: (30,27)` — four rows of the settled balloon still
/// settling) repeated as many times more as the tune needs. Repeated,
/// never stretched: the balloon lets down at a pace its rows can hold and
/// the cut ends when its music does, instead of being seen to stop in the
/// middle of it (the user, 2026-11-30: the cut "seems be cutted, and
/// music is longer than animation"). A level with no such tune, or a
/// state with no tail loop of its own, is left exactly as the record
/// wrote it. The holding is capped at one minute of rows: a longer cue
/// belongs to a screen this engine does not have yet.
#[must_use]
fn stretch_deflation(tl: &StateTimeline, tune_seconds: f32) -> StateTimeline {
    const HELD_MS: u32 = 60_000;
    let mut stretched = tl.clone();
    let loop_at = rows::tail_loop_start(tl);
    if loop_at == 0 {
        return stretched;
    }
    let tail: Vec<(usize, u32)> = stretched
        .timeline
        .iter()
        .skip(loop_at)
        .copied()
        .collect();
    let tail_ms: u32 = tail.iter().map(|(_, d)| *d).sum();
    if tail_ms == 0 {
        return stretched;
    }
    // Row-ms at the ÷4 state clock: what `rows::state_ticks` turns into ticks.
    let written: u32 = stretched.timeline.iter().map(|(_, d)| *d).sum();
    let want_ms = (f64::from(tune_seconds) * 1_000.0 * f64::from(rows::TIME_FEED_SCALE)) as u64;
    let extra = want_ms.saturating_sub(u64::from(written)).div_ceil(u64::from(tail_ms));
    for _ in 0..extra.min(u64::from(HELD_MS / tail_ms)) {
        stretched.timeline.extend_from_slice(&tail);
    }
    stretched
}

/// The lives the HUD's bottom-left digits count. The original lands
/// this many at level start (reference PR-550 reads its level-start
/// verb: 5 lives, energy 100); what runs out at zero — the original
/// exits the level — is still open in this engine, so the number only
/// counts down.
const START_LIVES: u32 = 5;

/// The most the interface can count. `hud_cyfryd` is the authored
/// `cyfryd` digit strip — ten frames, the ten digits — and the number
/// it is asked to draw is this one value, so it is a single glyph: the
/// same strip counts the fruit in the belt two glyphs wide
/// (`hud_cyfry_m`, `format!("{fruit:02}")`), and the life count is not
/// that field. So a reward stops at nine (the user, 2026-11-30: "verify
/// that counter of lifes is caped at 9, if not fix it"): at nine an
/// extra life is refused exactly as a balloon at full energy is refused,
/// and the box that offered it goes on to hand over something else.
const MAX_LIVES: u32 = 9;

/// Half of a hurt body's blink cycle, in physics steps: one iteration
/// of the original's 50 ms engine clock, so the hit is visible for as
/// long as it is real — the window itself is the hurt reaction's own
/// rows (`Lion::hit_from`, `Creature::hit_by_lion`).
const BLINK_TICKS: u64 = (lion::ENGINE_ITERATION / PHYS_DT) as u64;

/// Where a lion's own picture's box is: the level asks `lion_body`, a
/// test answers with a plain box. It is asked again for every body in
/// his way, because an earlier push has already moved him and the next
/// meeting is measured from where he got to.
type LionBox<'a> = &'a dyn Fn(&Lion) -> Option<(f32, f32, f32, f32)>;

/// The animals' bodies against the lion's. WHICH states are bodies is
/// authored, state by state (`solid_word`); what a meeting does is the
/// reference build's own shape push (`body_push`). Out through the
/// side he is on, and only once the meeting is really a sideways one:
/// the boxes must overlap on BOTH axes, and the axis to separate along
/// is the shallower overlap. A meeting whose shallower side is the
/// vertical one is from above or below, and these bodies never hold
/// anyone up, so it moves nobody; only a body that does NOT give way
/// stops him dead (the original counts a velocity impulse there and
/// stops nothing).
///
/// And the blink's countdown keeps those bodies off him too, not just
/// the bites: a body that is not there to hurt him is not there to
/// shove him sideways either. The engine already says the blink means
/// nobody is home to be bitten; being dragged along by the animal that
/// just hit him while his own picture was visibly flickering is what
/// the player refused ("during i-frame phisical efect should also dont
/// touch not only give no demage", the user, 2026-11-30). The window
/// IS the reaction's rows — the same one `hit_from` armed — and the
/// moment it ends, bodies meet him again.
fn push_lion_off_bodies(
    lion: &mut Lion,
    creatures: &mut [Creature],
    objects: &[PlacedObject],
    body_of: LionBox<'_>,
) {
    if lion.in_hit_window() {
        return;
    }
    for c in creatures.iter_mut() {
        if c.phase() == Phase::Dying {
            continue;
        }
        // `solid_word` answers whether the state IS a hard body:
        // `Some(true)` for SOLID (neither side gives way), `Some(false)`
        // for SEMI_SOLID (it gives way), `None` for a state that is not
        // a body at all.
        let Some(is_solid) = objects
            .get(c.src_index)
            .and_then(|o| o.anims.get(c.active_anim()))
            .and_then(|a| solid_word(a.solid.as_deref()))
        else {
            continue;
        };
        let body = c.body_box();
        if lion.y <= body.1 {
            continue;
        }
        let here = match body_of(lion) {
            Some(b) => b,
            None => break,
        };
        let (over_x, over_y) = (
            (here.2 - body.0).min(body.2 - here.0),
            (here.3 - body.1).min(body.3 - here.1),
        );
        if over_x <= 0.0 || over_y <= 0.0 || over_x >= over_y {
            continue;
        }
        let r = if lion.x < c.x { -1.0 } else { 1.0 } * body_push(is_solid, over_x);
        if r == 0.0 {
            continue;
        }
        lion.x += r;
        if is_solid && (lion.vx > 0.0 && r < 0.0 || lion.vx < 0.0 && r > 0.0) {
            lion.vx = 0.0;
        }
    }
}

/// What a placement is called, for the log.
fn kind_of(objects: &[PlacedObject], src_index: usize) -> String {
    objects.get(src_index).map_or_else(
        || "creature".to_string(),
        |o| o.kind.to_lowercase(),
    )
}

/// What a box may hand over HERE, read off the level's own roster:
/// flight belongs to a propeller the level must place (`SMIGLO`, the
/// class the game's book draws as a prop on his head), and the shipped
/// rosters give that class to the KADMAR levels only — which is the
/// book's "this effect is only accessible in KADMAR I". ZARIA.01 places
/// no such prop, so its boxes change the lion and nothing else.
fn power_effects(objects: &[PlacedObject]) -> Vec<Effect> {
    let flights = objects.iter().any(|o| o.kind.eq_ignore_ascii_case("SMIGLO"));
    Effect::pool(flights)
}

/// Hand one effect over. `false` is the refusal the level's balloons
/// already meet at full energy — the lion cannot take it now — which is
/// what sends the draw on to the next effect rather than wasting the
/// box.
fn grant(effect: Effect, lion: &mut Lion, powers: &mut Powers, lives: &mut u32) -> bool {
    match effect {
        // "Health restoration (similarly to a balloon)": the level's own
        // balloon law, the same +32 and the same cap, on the same verb.
        Effect::Health => lion.heal(BALLOON_ENERGY),
        // "Additional live": one more of the lives the interface counts,
        // which is what a spent energy takes away again — until the
        // counter is full. At nine it is the balloon's refusal, not a
        // reward (see `MAX_LIVES`), and the box goes on to give what it
        // can give.
        Effect::ExtraLife => {
            if *lives >= MAX_LIVES {
                return false;
            }
            *lives += 1;
            true
        }
        // The three that run for a while and then leave him: raised on
        // the fixed step, so what the book calls ~7 s is exactly the
        // number of steps his own world moves on (`Effect::duration`
        // says where that number comes from).
        Effect::Invisibility | Effect::Invincibility | Effect::InvertedControls => {
            powers.raise(effect);
            true
        }
    }
}

/// The player's keys, as the world is allowed to answer them. The
/// inverted controls are handled HERE, once, before anything reads an
/// intent — the walk, the facing, and the aim and push that come with
/// them — so no other law has to know the effect exists, and the verbs
/// he presses (a jump, a swing, a throw) and the level's own ladders
/// and ropes are left exactly as they were pressed. ENGINE LAW in its
/// extent: the book names the effect and nothing readable says what it
/// covers (see `Effect::InvertedControls`).
fn steer_input(powers: &Powers, input: StepInput) -> StepInput {
    StepInput {
        dir: powers.steer(input.dir),
        push: powers.steer(input.push),
        ..input
    }
}

/// The effects the lion starts a level under. Only a test aid
/// (`--under`): what an effect DOES has to be verifiable from one
/// command like every other scenario here, and a box's draw is not a
/// reproducible way to be handed one.
fn start_powers(under: Option<Effect>) -> Powers {
    let mut powers = Powers::default();
    if let Some(effect) = under {
        powers.raise(effect);
        log::info!(
            "the lion starts the level under {} ({:.1} s)",
            effect.label(),
            effect.duration().unwrap_or(0.0)
        );
    }
    powers
}

/// How the armor bends the world: the lens pulls a background sample at
/// a silhouette edge this far, and the pull reaches this far in from the
/// edge, world px. ENGINE knobs — no level writes either, because no
/// level draws this effect. The numbers are this engine's, settled by
/// eye: the user compared the same frame at bends of 2, 4, 8, 12 and
/// 16 px and chose 4 — "4px seems looks best" (2026-11-30). A wider
/// band was kept so that even the small pull reads as a line along the
/// whole outline rather than a one-pixel nick. The middle of a figure
/// past the band always shows the world exactly itself.
const ARMOR_BEND_PX: f32 = 4.0;
const ARMOR_BAND_PX: f32 = 12.0;

/// What an animal leaves behind when it is ended on the spot: the
/// picture the level wrote inside it, placed where the animal fell and
/// facing as its own art was facing — the frame the picture takes the
/// place of. Both venues that end an animal owe the level this answer.
fn animal_left_behind(
    manifest: &Manifest,
    objects: &[PlacedObject],
    c: &Creature,
    left_behind: &mut Vec<(usize, f32, f32, Facing)>,
) {
    for (i, _) in attached_pictures(manifest, &objects[c.src_index]) {
        if !left_behind.iter().any(|(j, ..)| *j == i) {
            left_behind.push((i, c.x, c.y, c.facing));
            log::info!(
                "the {} leaves its picture at ({:.0},{:.0}), facing {:?}",
                kind_of(objects, c.src_index),
                c.x,
                c.y,
                c.facing
            );
        }
    }
}

/// Two rectangles answering to each other — the same test the original
/// runs for every hit and every pickup, the one its own code calls
/// `rect_class_answer` (reference: ported ll_level.c). Everything the
/// lion can pick up, pop or answer is reached through this one test —
/// his box and the box of the picture the level placed, no smaller and
/// no larger (see the balloons for why a single point is not a thing a
/// player can aim at).
fn boxes_hit(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.2 && a.2 > b.0 && a.1 < b.3 && a.3 > b.1
}

/// The sheet the lion's current state draws from. Every name here is
/// the one that state's record names: `seq=fight` for the machete and
/// `seq=fight2` for the packa, `seq=hit` for the reaction, and
/// `A_FIGHT_END`'s own `seq=fight` — which is also the packa's exit,
/// as its chain says.
fn lion_sheet_name(action: Action, rope: bool, held: Option<ItemKind>) -> &'static str {
    let packa = matches!(held, Some(ItemKind::Packa));
    match action {
        Action::Walk => "walk",
        Action::Idle => "idle",
        Action::Air => "jump",
        Action::Climb => {
            if rope { "climb_r" } else { "climb" }
        }
        Action::LookUp => "look_up",
        Action::LookDown => "look_dn",
        // The wind-ups are not their own art: `A_KAMIEN_PR` is `seq=stone`
        // and `A_KILOF_PR` is `seq=use` — the real gesture's sheet, wound
        // up and back down — so which of the two to draw is decided by the
        // tool the state was started with.
        Action::Wind if matches!(held, Some(ItemKind::Pickaxe)) => "use",
        Action::Wind => "stone",
        Action::Pry => "stone",
        Action::Throw => "throw",
        Action::Chisel => "use",
        Action::Dive => "wet",
        Action::DiveOut => "dry",
        Action::Departure => "end",
        Action::Death => "death",
        Action::Hit => "hit",
        // The Walkman. `[A_TO_BOR]`'s own word is `seq=idle` — he is
        // still standing when its rows begin — and `[A_BORRING]`/
        // `[A_BOR_END]` both say `seq=borring`, the sheet the wait lives
        // in. The sit's LAST five rows are the exception: they name
        // `borring` themselves, and `lion_sheet` draws the row he is on.
        Action::Walkman => "idle",
        Action::Boring | Action::BoringEnd => "borring",
        Action::FightEnd => "fight",
        Action::Fight if packa => "fight2",
        Action::Fight => "fight",
        Action::FightDown if packa => "fight2_dn",
        Action::FightDown => "fight_dn",
        Action::FightUp if packa => "fight2_up",
        Action::FightUp => "fight_up",
    }
}

/// The lion's state whose ROWS are its art rather than its own `seq=`. On
/// this level exactly one: `[A_TO_BOR]`, which sits him down over the
/// `idle` sheet and takes the radio out over `borring` (census: `cargo run
/// -p ll_cook --example art_switches` — no other state of his writes such
/// a row, and no object script of this level writes one either).
fn row_art_state(level: &LevelAssets, action: Action) -> Option<&StateTimeline> {
    match action {
        Action::Walkman => find_timeline(&level.manifest.animations, "A_TO_BOR", "idle"),
        _ => None,
    }
}

fn lion_sheet<'a>(
    level: &'a LevelAssets,
    lion: &Lion,
    held: Option<ItemKind>,
) -> Option<&'a ll_cook::manifest::SpriteSheet> {
    let find = |name: &str| level.manifest.sheets.iter().find(|s| s.name == name);
    // A state whose rows name their own art draws the ROW he is on: that
    // row list IS its picture, and its `seq=` only says where it starts.
    if let Some(tl) = row_art_state(level, lion.action())
        && let Some((name, _)) = tl.row_art(lion.anim_row())
        && let Some(sheet) = find(name)
    {
        return Some(sheet);
    }
    let name = lion_sheet_name(lion.action(), lion.climbing_rope(), held);
    find(name).or_else(|| find("walk"))
}

/// The lion's body as the world meets it: the frame his state draws,
/// put where his position puts it, inset so a thrown-out arm or a
/// machete is not a shoulder. ENGINE READING: the original measures
/// shape boxes and never writes their numbers (its law is only "the
/// enemy's shape box against the player's" — reference PR-139); the
/// drawn frame is the only box the level actually states.
fn lion_body(
    level: &LevelAssets,
    lion: &Lion,
    held: Option<ItemKind>,
) -> Option<(f32, f32, f32, f32)> {
    let f = lion_sheet(level, lion, held)?.frames.first()?;
    let (left, top) = (lion.x - f.anchor.x as f32, lion.y - f.anchor.y as f32);
    Some((
        left + 8.0,
        top + 6.0,
        left + f.w as f32 - 8.0,
        top + f.h as f32 - 2.0,
    ))
}

/// Where the lion's blow answers: the same reach an animal's attack
/// uses (`creatures::ATTACK_BOX`, this engine's reading of a state's
/// attack box), set out in front of him from his own body. What is
/// authored is that the state arms a hit, and that it is in front of
/// the one who made it.
fn lion_strike_box(body: (f32, f32, f32, f32), facing: Facing) -> (f32, f32, f32, f32) {
    let w = creatures::ATTACK_BOX.0;
    match facing {
        Facing::Right => (body.0, body.1 - 10.0, body.2 + w, body.3 + 10.0),
        Facing::Left => (body.0 - w, body.1 - 10.0, body.2, body.3 + 10.0),
    }
}

/// One of an object's own authored states as an animator timeline: the
/// balloon's pop is its `A_DEAD`, and the level's object art is stored
/// with a mirror flag the animator does not take.
fn object_state_timeline(obj: &PlacedObject, state: &str) -> Option<StateTimeline> {
    let a = obj.anims.iter().find(|x| x.state == state)?;
    Some(StateTimeline {
        state: a.state.clone(),
        sheet: a.sheet.clone(),
        timeline: a.timeline.iter().map(|(f, d, _)| (*f, *d)).collect(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // The object's own state says what it sounds like; an animator
        // playing those rows carries that with them.
        sound: a.sound.clone(),
        time: a.time,
        pull: Vec::new(),
    })
}

/// The water as it stands this tick: the level's authored region, and one
/// box per waterfall that still runs — the column's own authored x span
/// and crest, down to the surface of the pool it falls into. Same trigger,
/// same two states; the difference is only where the body is asked, and
/// `Lion::dive_carry_to` carries a body taken in there down to that pool
/// instead of holding it in mid-air. A fall whose stone has been planted
/// runs no water and offers no box. See `Water::extra`.
fn water_this_tick(
    authored: Option<Water>,
    pool: &Option<Supply>,
    falls: &[Waterfall],
) -> Option<Water> {
    let mut w = authored?;
    let Some(surface) = pool.as_ref().map(|p| p.top) else {
        return Some(w);
    };
    let mut offered = 0;
    for f in falls.iter().filter(|f| f.flowing()) {
        if w.push_column(f.left, f.top, f.right, surface) {
            offered += 1;
        } else {
            log::warn!(
                "this level offers more water boxes than {MAX_WATER_BOXES}: the rest of its falls are not water"
            );
            break;
        }
    }
    if offered > 0 && log::log_enabled!(log::Level::Trace) {
        log::trace!(
            "the falling water is offered as the same water: {} columns: {}",
            offered,
            w.extra[..w.n_extra]
                .iter()
                .map(|[x1, y1, _, y2]| format!("x={x1:.0} y={y1:.0}..{y2:.0}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Some(w)
}

/// The pictures one placement's own record carried, with the index each
/// is known by to the draw path. The level writes the rhino as
/// `NOSOROG,dummy,nos.mov,1700,600` followed by `damage=`, `bounds=`,
/// `scope=`, `energy=` and then `PICT,panc.seq,20,29` — an image at an
/// offset from that animal, not a picture at the world corner (20,29),
/// which is where reading it as a placement put it. Cooked, each carries
/// `attached_to` = its parent's position; this is who they belong to.
/// ZARIA.01 writes exactly one, under its one rhino.
///
/// Only images: the same ownership law also re-parents the `POCISK` line
/// a bird's record carries, and that is a body it throws, not a picture
/// it leaves behind (`thrown::ThrowRecord::carried_by` reads it).
fn attached_pictures<'a>(
    manifest: &'a Manifest,
    parent: &'a PlacedObject,
) -> impl Iterator<Item = (usize, &'a PlacedObject)> + 'a {
    manifest
        .objects
        .iter()
        .enumerate()
        .filter(move |(_, o)| {
            o.attached_to == Some(parent.pos) && o.kind.eq_ignore_ascii_case("PICT")
        })
}

/// The box a placement's own picture covers in the world. `pos` is the
/// frame's `source_anchor` point — that is how `object_state_sprite`
/// draws it and how the level's own fruit points are computed (see
/// `items::WorldItem::at`) — so the picture runs from `pos` back by
/// that anchor. It is the box the player SEES, which is why it is also
/// the box a thing he reaches answers to.
fn object_picture_box(manifest: &Manifest, obj: &PlacedObject) -> Option<(f32, f32, f32, f32)> {
    let anim = obj.anims.first()?;
    let sheet = manifest.sheets.iter().find(|s| s.name == anim.sheet)?;
    let f = sheet.frames.get(anim.frame as usize)?;
    let (left, top) = (
        obj.pos.x as f32 - f.source_anchor.x as f32,
        obj.pos.y as f32 - f.source_anchor.y as f32,
    );
    Some((left, top, left + f.w as f32, top + f.h as f32))
}

/// One physics tick of the one-shot keys: each is read AND cleared here,
/// so a press is exactly one tick and never a state that stays on. A latch
/// left set repeats its action at whatever the lion walks up to next — the
/// use key once was, and a single X then worked every stone on the cliff
/// without another press.
fn take_presses(
    jump: &mut bool,
    equip: &mut bool,
    use_key: &mut bool,
    throw_key: &mut bool,
) -> (bool, bool, bool, bool) {
    (
        std::mem::take(jump),
        std::mem::take(equip),
        std::mem::take(use_key),
        std::mem::take(throw_key),
    )
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.app.window.is_some() {
            return; // wayland re-entry
        }
        if let Err(e) = self.init(event_loop) {
            eprintln!("error: {e:#}");
            event_loop.exit();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => self.on_key(&event, event_loop),
            WindowEvent::Resized(size) => {
                // A resize reaches the SURFACE and stops there: the
                // picture's rectangle and the world it frames are
                // recomputed from the new size on every frame, and
                // what the player SEES does not depend on the window
                // at all (see `view::view_size`).
                if let (Some(renderer), Some(surface)) = (&self.app.renderer, &mut self.app.surface) {
                    renderer.configure(surface, size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                self.frame();
                if self.done() || matches!(self.run, RunState::Ended) {
                    event_loop.exit();
                } else if let Some(window) = &self.app.window {
                    // Wayland only sends the next RedrawRequested after we
                    // request it (tied to the compositor's frame callback);
                    // this keeps the loop running, vsync-paced, on every
                    // backend.
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

/// Whether a launch means the GAME starting itself: no level named
/// (`--level`/`--assets`), no bounded measurement asked — `--script`,
/// `--steps`, and `--frames` too, whose wall-clock bound is a
/// measurement like the others (README: "`--frames N` exits after N
/// presented frames"; the count only advances on the world path, so a
/// framed run could never reach it) — and no single picture asked
/// (`--shot`). Only that launch opens with the frame (P5); every
/// other keeps the chain it has always had.
fn opens_with_the_frame(args: &Args) -> bool {
    args.level.is_none()
        && args.assets.is_none()
        && args.shot.is_none()
        && args.script.is_none()
        && args.steps.is_none()
        && args.frames.is_none()
}

pub fn run() -> std::process::ExitCode {
    env_logger::init();
    let mut args = Args::parse();
    let game_frame = opens_with_the_frame(&args);
    // Which level the run loads is the catalog's answer, not a
    // string baked into `Args` (P4): `--assets` already names a raw
    // bundle; otherwise `--level`'s slug, or the catalog's own
    // default, decides — once, here, so every consumer downstream
    // (the offscreen `--shot` included) sees the same bundle.
    if args.assets.is_none() {
        match levels::Catalog::load().and_then(|c| levels::bundle(&args, &c)) {
            Ok(dir) => args.assets = Some(dir),
            Err(e) => {
                eprintln!("error: {e}");
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    if let Some(path) = &args.shot
        && args.frames.is_none()
        && args.script.is_none()
    {
        match run_shot(&args, path) {
            Ok(()) => return std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e:#}");
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    let give = args.give.clone();
    let mut game = Game::empty(args);
    game.framed_start = game_frame;
    for kind in &give {
        game.world.inventory.add(*kind);
    }
    let Ok(event_loop) = EventLoop::new() else {
        eprintln!("error: no display available");
        return std::process::ExitCode::FAILURE;
    };
    // The frame loop is driven by request_redraw (see RedrawRequested), so
    // the loop may sleep between events.
    event_loop.set_control_flow(ControlFlow::Wait);
    match event_loop.run_app(&mut game) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{attack_blows, fight_end, own_hide, state_blow_spans};
    use crate::entities::is_surprise_box;
    use crate::level_build::{is_crown, owner_of, ownership, palm_crowns};
    use crate::entities::{
        balloon_pop_seconds, box_pop_seconds, crown_twist_seconds,
    };
    use crate::lion::{ENERGY_AT_START, FightVariant};
    use crate::present::{
        DEFLATION_CARRY_VIEW, DEFLATION_CARRY_VIEW_PER_S, DEFLATION_STREAK_FRAME,
        SWIMMER_LEAP_STRETCH, column_pieces, death_cut_placement, fallen_picture_place,
        left_behind_at, lion_mirrored, swimmer_lift_px, swimmer_parts, water_track,
    };
    use crate::powerups::EFFECT_SECONDS;
    use std::collections::BTreeSet;
    use std::path::Path;

    /// The fruit is let go at the picture, not at the keypress: the tick
    /// the game releases on is the tick the window starts drawing the
    /// LAST frame of the `throw` sheet. Measured off the sheet, frames
    /// 0..6 of the gesture still carry the 12×13 fruit in the hand (it
    /// is the same sprite the level's trees hang), and the last two draw
    /// the arm finished with nothing in it — so the row the art opens
    /// the hand and the row the physics lets go are one row.
    #[test]
    fn the_fruit_is_let_go_as_the_last_picture_of_the_throw_begins() {
        let m = zaria();
        let tl = find_timeline(&m.animations, "A_RZUT", "throw")
            .cloned()
            .expect("A_RZUT rows");
        let (rows, release) = throw_state_ticks(&tl);
        assert_eq!(tl.timeline.len(), 8, "the authored gesture is eight rows");
        assert!(tl.timeline.iter().all(|(_, d)| *d == 300), "eight rows of 300 ms");
        assert_eq!(rows, 72, "…played at the state-feed scale this engine uses");
        assert!(
            (rows - 9..rows).contains(&release),
            "the hand opens inside the last row — the empty arm — and not before it"
        );

        // Driven exactly as the draw path drives a state, frame 7 — the
        // first empty hand — is on screen from precisely that tick and
        // from no earlier one. The release is read off the same row
        // clock on purpose: the two cannot drift apart.
        let mut a = Animator::new();
        a.set_timeline(&tl, Tempo::Cycle(rows as f32 * PHYS_DT));
        let mut first_empty_hand = None;
        for tick in 1..=rows {
            if a.advance(PHYS_DT) == tl.timeline.len() - 1 && first_empty_hand.is_none() {
                first_empty_hand = Some(tick);
            }
        }
        assert_eq!(
            first_empty_hand,
            Some(release),
            "the picture opens the hand at the tick the physics lets go"
        );
    }

    /// What the game plays on a pickup is read out of this level, and
    /// the reading only holds while the level says what it says today.
    /// The tools name a row on their own member lines (`KIJ.GRP`,
    /// `KILOF.GRP` → `sample=10` = `przedm.wav`, "object"); the fruit's
    /// 16 `POCISK` placements name NO row at all — that silence is what
    /// the user asked to fix (2026-11-30: "kokos.wav should be a sound
    /// of collecting coconut(pocisk)") — and the level's own row 9 is
    /// `kokos.wav`, the same word the fruit's art is built from
    /// (`kokos.ani`, sheet `pocisk_kokos`). Sample and sprite agree, so
    /// the sound is the level's, not one this engine invented.
    #[test]
    fn the_fruits_sample_is_its_own_art_word_and_its_placements_name_no_row() {
        let m = zaria();
        let fruit: Vec<&_> = m.objects.iter().filter(|o| o.kind == "POCISK").collect();
        assert!(
            fruit.len() >= 16 && fruit.iter().all(|o| o.sound.is_none()),
            "{} fruit placements, {} of them authoring a sound of their own",
            fruit.len(),
            fruit.iter().filter(|o| o.sound.is_some()).count()
        );
        let row = |n: u32| {
            m.sounds
                .iter()
                .find(|s| s.index == n)
                .map(|s| s.name.as_str())
                .unwrap_or("<no such row>")
        };
        assert_eq!(row(9), "kokos.wav", "the fruit's own row");
        assert_eq!(row(10), "przedm.wav", "the tools' authored row");
        assert!(
            m.objects
                .iter()
                .filter(|o| o.kind == "GRABOBJ")
                .all(|o| o.sound == Some(10)),
            "both tool placements still ask row 10 themselves"
        );
        assert!(
            m.sheets
                .iter()
                .any(|s| s.name == "pocisk_kokos" && s.png.contains("kokos")),
            "the fruit's art is named for the same word as that sample"
        );
    }

    /// The rule itself: an authored row outranks everything; the fruit
    /// with no row takes the level's `kokos.wav`; anything else stays as
    /// silent as the level left it.
    #[test]
    fn a_pickup_asks_the_levels_own_sound_for_that_object() {
        assert!(matches!(
            pickup_sound(ItemKind::Pickaxe, Some(10)),
            Pickup::Authored(10)
        ));
        assert!(matches!(
            pickup_sound(ItemKind::Coconut, None),
            Pickup::Named("kokos.wav")
        ));
        assert!(
            matches!(pickup_sound(ItemKind::Coconut, Some(10)), Pickup::Authored(10)),
            "a fruit placement that ever authors a row is heard, not the name"
        );
        assert!(matches!(pickup_sound(ItemKind::Stick, None), Pickup::Silent));
    }

    #[test]
    fn a_key_press_is_one_physics_tick_not_a_state() {
        // X is a press: one tick sees it and it is gone again. Latched, one
        // press would work every stone the lion walks up to, and the
        // level's three stations are meant to cost three presses.
        let (mut jump, mut equip, mut use_key, mut throw_key) = (false, false, false, false);
        assert_eq!(
            (false, false, false, false),
            take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key)
        );
        jump = true;
        use_key = true;
        throw_key = true;
        assert_eq!(
            (true, false, true, true),
            take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key)
        );
        assert_eq!(
            (false, false, false, false),
            take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key)
        );
        assert_eq!(
            (false, false, false, false),
            take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key)
        );
    }

    #[test]
    fn the_blow_spans_his_own_rows_write() {
        // The law `state_blow_spans` answers is the one his own rows
        // write. `[A_FIGHT]`: a wind-up, an armed strike (`8,300,ATC_ON
        // … 13,100,ATC_OFF`), one guard row, then a second wind-up and a
        // second armed strike — two blows, divided where the arm comes
        // back to the guard.
        let machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        assert_eq!(state_blow_spans(&machete), vec![(0, 11), (12, 18)]);

        // `A_FG_PACKA`: one armed thrust (`8,0,ATC_ON … 14,200,ATC_OFF`)
        // and `15,200,GOTO 8`, its own cycle running that thrust again.
        // The first press is the state up to that jump; the second takes
        // the cycle from the row the jump names. Neither runs the five
        // rows past it — those are the packa putting itself away, and
        // they belong to the end of the attack, not to a blow (`own_hide`).
        let packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
        assert_eq!(state_blow_spans(&packa), vec![(0, 15), (7, 15)]);

        // The air poses arm one strike and write no second pass: one
        // blow, and the pickaxe cut, which arms nothing, is one too.
        assert_eq!(state_blow_spans(&attack_rows(6, &[(2, 5)], &[])), vec![(0, 5)]);
        assert_eq!(state_blow_spans(&attack_rows(9, &[], &[])), vec![(0, 8)]);
    }

    #[test]
    fn a_state_hides_its_weapon_with_the_rows_past_its_own_loop() {
        // The packa: the thrust and its cycle, then `6,200 5,200 4,200
        // 3,200 2,200` — the rows it walks when the cycle is NOT taken,
        // which are the packa coming off his paw.
        let mut packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
        for (i, frame) in [5usize, 4, 3, 2, 1].iter().enumerate() {
            packa.timeline[16 + i].0 = *frame;
        }
        let hidden = own_hide(&packa).expect("rows of their own art past the loop");
        assert_eq!(
            hidden.timeline.iter().map(|(f, _)| *f).collect::<Vec<_>>(),
            vec![5, 4, 3, 2, 1],
            "its own rows, in the order its record wrote them"
        );
        assert!(
            hidden.atc.is_empty() && hidden.loops.is_empty() && hidden.pull.is_empty(),
            "the put-away fights nobody, cycles nothing and carries him nowhere"
        );

        // The machete's row past its loop is the frame it is already on
        // (`19,100` follows `19,200,FC 120,0`), so it hides nothing —
        // which is exactly why that record names a sheathe state instead.
        let mut machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        machete.timeline[19].0 = machete.timeline[18].0;
        assert!(own_hide(&machete).is_none(), "no picture of its own to hide with");

        // The crouch poses loop on their LAST row: there are no rows past
        // it, and their own lines stand him back up (`A_DRAP(1)=K_GEN1`).
        assert!(own_hide(&attack_rows(11, &[(6, 8)], &[(10, 6)])).is_none());
    }

    #[test]
    fn a_fight_ends_with_its_own_rows_or_with_the_state_it_names() {
        // The order is the record's: a state carrying its own put-away
        // ends with it; one that only names a sheathe state borrows that;
        // one naming neither simply stops.
        let mut sheathe = attack_rows(5, &[], &[]);
        sheathe.state = "A_FIGHT_END".to_string();
        let mut machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        machete.state = "A_FIGHT".to_string();
        machete.timeline[19].0 = machete.timeline[18].0;
        machete = hands_off_rows(machete, "A_FIGHT_END");

        let anims = vec![machete.clone(), sheathe.clone()];
        let (end, ticks) = fight_end(&machete, &anims).expect("the sheathe its line names");
        assert_eq!(end.timeline, sheathe.timeline, "the state it names, not its own rows");
        assert_eq!(ticks, rows::state_ticks(&sheathe, rows::TIME_FEED_SCALE), "played at its own row clock");

        let mut packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
        packa.state = "A_FG_PACKA".to_string();
        for (i, frame) in [5usize, 4, 3, 2, 1].iter().enumerate() {
            packa.timeline[16 + i].0 = *frame;
        }
        packa = hands_off_rows(packa, "A_DRAP");
        let (end, _) = fight_end(&packa, &anims).expect("its own put-away");
        assert_eq!(end.sheet, packa.sheet, "the hand it is holding, not the other one's");
        assert_eq!(end.timeline.len(), 5, "and only those rows");

        let mut plain = attack_rows(9, &[(2, 5)], &[]);
        plain.state = "A_KAMIEN".to_string();
        assert!(
            fight_end(&plain, &anims).is_none(),
            "a state writing neither ends at its last row"
        );
    }

    #[test]
    fn the_packa_puts_itself_away_and_the_machete_has_its_sheathe() {
        // Every hand used to be sent through the machete's `A_FIGHT_END`.
        // The records answer three different ways, and the cooked level is
        // the authority: the packa ends with rows of its own sheet, the
        // machete with the state its line names, the crouch and air poses
        // with nothing at all.
        let m = zaria();
        let kit = load_fight(&m.animations).expect("the level's lion writes fight states");
        let sheathe = find_timeline(&m.animations, "A_FIGHT_END", "fight").expect("its sheathe");
        let machete = kit
            .spec(ItemKind::Machete, FightVariant::Ground)
            .expect("the machete's ground blow");
        assert_eq!(
            machete.end_timeline.as_ref().map(|t| &t.timeline),
            Some(&sheathe.timeline),
            "the machete's own line names `A_FIGHT_END(1)=AC_BREAK_NEXT`"
        );

        let packa = kit
            .spec(ItemKind::Packa, FightVariant::Ground)
            .expect("the packa's ground thrust");
        let hidden = packa.end_timeline.as_ref().expect("the packa hides itself");
        assert_eq!(hidden.sheet, "fight2", "with art of the hand it is holding");
        assert_eq!(
            hidden.timeline.iter().map(|(f, _)| *f).collect::<Vec<_>>(),
            vec![5, 4, 3, 2, 1],
            "the rows past its own `GOTO`, walked back down the thrust"
        );
        assert!(packa.end_ticks > 0, "and they are played, not skipped");

        for (kind, variant) in [
            (ItemKind::Machete, FightVariant::Down),
            (ItemKind::Packa, FightVariant::Down),
            (ItemKind::Machete, FightVariant::Up),
            (ItemKind::Packa, FightVariant::Up),
        ] {
            let spec = kit.spec(kind, variant).expect("the pose the level writes");
            assert_eq!(
                spec.end_ticks, 0,
                "{kind:?} {variant:?}: its own lines stand him up or hand back \
                 to the jump — no sheathe art belongs to this pose"
            );
        }
    }

    #[test]
    fn his_ground_states_raise_themselves_on_a_press_and_his_air_ones_do_not() {
        // `chain_on_press` is read, not decided: the transition lines
        // are baked verbatim, and the flag is just the question
        // "does this state's own header raise THIS state from row `x`
        // on `K_FIRE`". All four ground states write that line
        // (`A_FIGHT(x)=K_FIRE`, `A_FIGHT_DOWN(x)=K_FIRE`,
        // `A_FG_PACKA(x)=K_FIRE`, `A_FG_PACKA_DN(x)=K_FIRE`); the two
        // air poses write no self-raiser at all and end at row 9 into
        // the jump (`A_JUMP(9)=AC_BREAK_NEXT`), so their attacks end
        // at themselves.
        let m = zaria();
        let kit = load_fight(&m.animations).expect("the level's lion writes fight states");
        for (kind, variant) in [
            (ItemKind::Machete, FightVariant::Ground),
            (ItemKind::Machete, FightVariant::Down),
            (ItemKind::Packa, FightVariant::Ground),
            (ItemKind::Packa, FightVariant::Down),
        ] {
            let spec = kit.spec(kind, variant).expect("the pose the level writes");
            assert!(
                spec.chain_on_press,
                "{kind:?} {variant:?} raises itself on a press in its own header"
            );
            // Whether a HELD key asks as well is NOT in the record — all
            // four write the same line — so this half is the player's
            // rule about the two weapons, stated as one (`FightSpec::
            // chain_on_hold`): the packa runs while the key is down, the
            // machete wants a press per blow.
            assert_eq!(
                spec.chain_on_hold,
                matches!(kind, ItemKind::Packa),
                "{kind:?} {variant:?}: holding the key chains the packa only"
            );
        }
        for (kind, variant) in [
            (ItemKind::Machete, FightVariant::Up),
            (ItemKind::Packa, FightVariant::Up),
        ] {
            let spec = kit.spec(kind, variant).expect("the pose the level writes");
            assert!(
                !spec.chain_on_press,
                "{variant:?} names no self-raiser — its rows end at themselves"
            );
        }
    }

    #[test]
    fn the_cycles_of_a_chain_begin_where_the_state_arms_its_strike() {
        // The opening rows of `[A_FIGHT]` draw frames of `seq=fight`
        // that show the lion reaching an EMPTY PAW behind his back and
        // pulling the machete out; `A_FG_PACKA` opens the same way,
        // the packa coming off his paw. Those rows belong to the
        // attack that starts when the weapon leaves the bag. A chain
        // cycle back to that blow plays the state's cycle version
        // instead — the same rows cut to begin at the state's own
        // first `ATC_ON`, the one marker that says the strike has
        // begun.
        let m = zaria();
        let kit = load_fight(&m.animations).expect("the level's lion writes fight states");
        for (kind, states) in [
            (ItemKind::Machete, ["A_FIGHT", "A_FIGHT_DOWN"]),
            (ItemKind::Packa, ["A_FG_PACKA", "A_FG_PACKA_DN"]),
        ] {
            for (variant, state) in [FightVariant::Ground, FightVariant::Down]
                .into_iter()
                .zip(states)
            {
                let tl =
                    find_timeline(&m.animations, state, "").expect("the state the level writes");
                let armed = tl.atc.first().expect("the state arms its strike").0;
                assert!(armed > 0, "{state} opens with rows before its strike");
                let spec = kit.spec(kind, variant).expect("the pose the level writes");
                let full = &spec.blows[0];
                assert_eq!(
                    full.timeline.timeline[0], tl.timeline[0],
                    "the FIRST press keeps the drawing-of-the-weapon opening"
                );
                let cycle = spec
                    .cycle_replay
                    .as_ref()
                    .expect("a chaining state has a cycle version of its first blow");
                assert_eq!(
                    cycle.timeline.timeline[0],
                    tl.timeline[armed],
                    "{state} {variant:?}: the cycle begins at the row the state's own \
                     `ATC_ON` arms — not at the reach into the backpack"
                );
                assert_eq!(
                    cycle.windows.first().map(|w| w.0),
                    Some(0),
                    "the cycle's strike is open from its first tick"
                );
                assert!(
                    cycle.atk_ticks < full.atk_ticks,
                    "and it is the shorter strike, not the whole opening state"
                );
            }
        }
        for kind in [ItemKind::Machete, ItemKind::Packa] {
            let spec = kit.spec(kind, FightVariant::Up).expect("the pose the level writes");
            assert!(
                spec.cycle_replay.is_none(),
                "the air poses never chain, so they have no cycle to trim"
            );
        }
    }

    /// The tool key at nothing is the record's OWN second answer, and the
    /// pose it answers with is this level's: ZARIA.01's lion script writes
    /// both wind-ups, on the real gestures' own sheets, and their only
    /// exits are the two key releases this engine obeys.
    #[test]
    fn the_level_writes_both_tool_wind_ups() {
        let m = zaria();
        let wind = load_wind_ups(&m.animations);
        assert_eq!(
            wind.keys().copied().collect::<Vec<_>>(),
            vec![ItemKind::Pickaxe, ItemKind::Stick],
            "the pickaxe's (`K_F4`) and the stick's (`K_F3`) — no other tool's"
        );
        for (tool, state, real_state, sheet, tool_key) in [
            (ItemKind::Stick, "A_KAMIEN_PR", "A_KAMIEN", "stone", "!K_F3"),
            (ItemKind::Pickaxe, "A_KILOF_PR", "A_KILOF", "use", "!K_F4"),
        ] {
            let w = wind.get(&tool).expect("the wind-up this level writes");
            assert_eq!(
                (w.state, w.timeline.sheet.as_str()),
                (state, sheet),
                "{state} is drawn from the real gesture's own `seq={sheet}`"
            );
            let real = find_timeline(&m.animations, real_state, "").expect("the real gesture");
            let got: Vec<usize> = w.timeline.timeline.iter().map(|(f, _)| *f).collect();
            assert_eq!(
                got,
                vec![0, 1, 2, 3, 2, 1, 0],
                "{state}: the tool raised toward the target and back down, the \
                 level's own rows verbatim — ending on the frame it began on, \
                 which is why holding its last row IS the pose"
            );
            let mut real_frames: Vec<usize> = real.timeline.iter().map(|(f, _)| *f).collect();
            real_frames.sort_unstable();
            real_frames.dedup();
            assert!(
                got.iter().all(|f| real_frames.contains(f)),
                "{state} draws ONLY frames {real_state} draws: it is that \
                 gesture begun and never reached, not a pose of this engine's"
            );
            let mut exits: Vec<(&str, &str)> = w
                .timeline
                .transitions
                .iter()
                .map(|(state, _, cond)| (state.as_str(), cond.as_str()))
                .collect();
            let mut want = vec![("A_DRAP", "!K_FIRE"), ("A_DRAP", tool_key)];
            want.sort_unstable();
            exits.sort_unstable();
            assert_eq!(
                exits, want,
                "and the only way out of it is the tool out of his hand \
                 ({tool_key}, the same word its raiser asks for) or the key let \
                 go — the two ends this engine obeys, and no others"
            );
            let authored_ms: u32 = w.timeline.timeline.iter().map(|(_, d)| *d).sum();
            assert_eq!(authored_ms, 2100, "seven rows of 300 ms as the level wrote them");
            assert!(
                (w.seconds - 0.525).abs() < 1e-3,
                "played at the state-feed ÷4 clock, {:.3} s — the same \
                 pace the real gesture at these same row widths runs at, not the \
                 authored 2.1 s",
                w.seconds
            );
        }
        // Which of the two is drawn follows the tool in his hand, exactly
        // as each state's `seq=` says.
        assert_eq!(lion_sheet_name(Action::Wind, false, Some(ItemKind::Stick)), "stone");
        assert_eq!(lion_sheet_name(Action::Wind, false, Some(ItemKind::Pickaxe)), "use");
    }

    #[test]
    fn each_blow_carries_its_own_windows_and_its_own_pull() {
        // Split at the guard row, the second blow's numbers are relative
        // to ITS first row: its `ATC_ON…ATC_OFF` pair still opens the
        // strike at the rows the art has the arm out, and only the `FC`
        // rows inside its own span carry him. Rows of 400 ms each are
        // exactly 5 ticks, so the expected numbers are plain.
        let mut tl = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        tl.pull = vec![(6, 100.0, 0.0), (12, 100.0, 0.0), (17, 120.0, 0.0)];
        let blows = attack_blows(&tl);
        let row = rows::row_tick(400, rows::TIME_FEED_SCALE);
        assert_eq!(blows.len(), 2);
        assert_eq!(blows[0].atk_ticks, 12 * row, "rows 0..=11");
        assert_eq!(blows[0].windows, vec![(5 * row, 11 * row)], "armed at its rows 5..=10");
        assert_eq!(blows[0].pull, vec![(6 * row, 7 * row, 100.0 * lion::FC_PX_PER_UNIT)]);
        assert_eq!(
            blows[1].atk_ticks,
            7 * row,
            "rows 12..=18: the row it loops from ends the blow"
        );
        assert_eq!(
            blows[1].windows,
            vec![(3 * row, 7 * row)],
            "its own pair, from its own row 3, held open to the last row of the blow \
             (`ATC_ON` with no `ATC_OFF` is armed until the state ends)"
        );
        assert_eq!(
            blows[1].pull,
            vec![
                (1, row, 100.0 * lion::FC_PX_PER_UNIT),
                (5 * row, 6 * row, 120.0 * lion::FC_PX_PER_UNIT),
            ]
        );
    }

    /// A cut that ends in the middle of its own music reads as a picture
    /// that was cut off (the user, 2026-11-30: the deflation "seems be
    /// cutted, and music is longer than animation"). It is held to the
    /// tune's length by REPEATING the state's own tail loop, never by
    /// stretching the rows: every row keeps the 400 ms it was written
    /// with, so the balloon lets down at the pace its rows ask for and
    /// then goes on settling until the tune ends. A level with no such
    /// tune, or a state with no loop of its own, keeps exactly the rows
    /// it wrote.
    #[test]
    fn the_deflation_is_held_to_the_length_of_its_own_tune() {
        let rows = attack_rows(31, &[], &[(30, 27)]);
        assert_eq!(
            stretch_deflation(&rows, 0.0).timeline,
            rows.timeline,
            "no tune, and the cut is the record's own rows"
        );
        let held = stretch_deflation(&rows, 14.8);
        assert!(held.timeline.len() > rows.timeline.len(), "the cut outlasts its own rows");
        assert_eq!(&held.timeline[..31], &rows.timeline[..], "its own rows come first");
        let tail = &rows.timeline[27..];
        let extra = &held.timeline[31..];
        assert_eq!(extra.len() % tail.len(), 0, "whole turns of its own loop, never part of one");
        assert!(extra.chunks(tail.len()).all(|c| c == tail), "and each turn is the record's rows");
        assert!(held.timeline.iter().all(|(_, d)| *d == 400), "no row is stretched");
        let seconds = rows::state_ticks(&held, rows::TIME_FEED_SCALE) as f32 * PHYS_DT;
        assert!(
            seconds >= 14.8 && seconds - 14.8 < 0.4,
            "the cut ends with the tune, within one turn of its loop: {seconds} s"
        );
        // A minute of held rows is the most this carries: a longer cue
        // belongs to a screen this engine does not have yet.
        let capped = stretch_deflation(&rows, 600.0).timeline.len();
        assert_eq!(capped, 31 + 4 * (60_000 / 1_600));
        // A state with no loop of its own has no more of itself to hold.
        assert_eq!(stretch_deflation(&attack_rows(9, &[], &[]), 14.8).timeline.len(), 9);
    }

    /// ONE PACE, end to end. The second half of a spent life's cut runs
    /// at the same tempo as its first: the user, at the running game
    /// (2026-11-30), after the settled half had been put on the tune's
    /// tones — "second part of animation after lost life is still to
    /// slow, mayby change strategy and try to sync it with first part".
    /// That is the trade written down: `death.mod` strikes every 720 ms
    /// and the settled loop of this animation is four rows, so a
    /// tone-locked loop runs each row at 360 ms while the rows that
    /// opened the cut run at 100 ms — a visible slow-motion switch half
    /// way through, which reads worse than any missed tone. The cut's
    /// LENGTH comes from repeating its own loop, never from holding its
    /// rows, so one pace carries from the first row to the last.
    #[test]
    fn a_lost_life_runs_at_one_pace_from_its_first_row_to_its_last() {
        let m = zaria();
        let tl = m
            .animations
            .iter()
            .find(|a| a.state == "A_DEAD")
            .expect("the deflation's rows");
        let held = stretch_deflation(tl, 14.8);
        assert!(
            held.timeline.len() > tl.timeline.len(),
            "the cut is still held to the length of its tune"
        );
        let one = held.timeline[0].1;
        assert!(one > 0, "the record's rows have a length");
        for (row, (_, d)) in held.timeline.iter().enumerate() {
            assert_eq!(*d, one, "row {row} runs at the cut's one pace");
        }
        // The deflated half included — it is the half that was slowed.
        let deflated = held
            .timeline
            .iter()
            .position(|(frame, _)| *frame >= DEFLATION_STREAK_FRAME)
            .expect("the deflation has its deflated half");
        assert!(
            held.timeline[deflated..].iter().all(|(_, d)| *d == one),
            "the settled half keeps the pace of the puffing half"
        );
    }

    /// A state's row list of `n` rows of 400 ms (exactly 5 ticks each),
    /// arming `atc` and writing `loops` — the shapes the lion's own
    /// attack states write, without their art.
    fn attack_rows(n: usize, atc: &[(usize, usize)], loops: &[(usize, usize)]) -> StateTimeline {
        StateTimeline {
            state: "A_TEST".to_string(),
            sheet: "fight".to_string(),
            timeline: (0..n).map(|i| (i % 8, 400)).collect(),
            art: Vec::new(),
            commands: Vec::new(),
            moves: Vec::new(),
            loops: loops.to_vec(),
            transitions: Vec::new(),
            pull: Vec::new(),
            atc: atc.to_vec(),
            // The level's own word for what this state sounds like; these
            // fixtures are about the body, not the sound.
            sound: None,
            // The `time=` word is the box's own open-for; these fixtures are
            // about the body. (The schema fixture pins it below.)
            time: None,
        }
    }

    /// The same rows with the one hand-off their record writes when they
    /// run out: `[A_FIGHT]` names `A_FIGHT_END`, `[A_FG_PACKA]` names
    /// `A_DRAP`. That line, not this engine, decides what an attack ends
    /// with.
    fn hands_off_rows(mut tl: StateTimeline, target: &str) -> StateTimeline {
        tl.transitions = vec![(
            target.to_string(),
            Some("1".to_string()),
            "AC_BREAK_NEXT".to_string(),
        )];
        tl
    }

    /// A state's own jump says which rows it wants again, and it says both
    /// ends of them: `[A_BORRING]` returns from its `12,0` marker to its
    /// fifth row, so the cycle is the dance he does with the headphones ON
    /// — never the five rows that follow the marker, the reverse pass back
    /// to the bag. Running them was the radio going back into his hands
    /// and out of sight once a cycle (the user, twice, 2026-11-30: "lion
    /// hiding headphones in loop", then "still badly looped, lion trying
    /// hide walkman during loop"). Pinned from the shipped record and from
    /// the picture the cycle actually draws.
    #[test]
    fn the_walkman_wait_cycles_only_the_rows_its_own_jump_asks() {
        let m = zaria();
        let tl = m
            .animations
            .iter()
            .find(|a| a.state == "A_BORRING")
            .expect("the level's Walkman wait");
        let (at, to) = tl.loops[0];
        let Tempo::LegacyLoopBetween(from, end) = rows::loop_rows(tl) else {
            panic!("the wait is a state that named its own cycle");
        };
        assert_eq!(
            (from, end),
            (to, at + 1),
            "the cycle is the jump's own span, not the rest of the list"
        );
        let cycle: Vec<usize> = tl.timeline[from..end].iter().map(|(f, _)| *f).collect();
        assert_eq!(cycle, vec![9, 10, 11, 12, 12], "the dance, at its own rows");
        let way_out: Vec<usize> = tl.timeline[end..].iter().map(|(f, _)| *f).collect();
        assert_eq!(
            way_out,
            vec![8, 7, 6, 5, 4],
            "the reverse pass back to the bag stays outside the cycle"
        );
        // …and the picture agrees: play the state at the clock it plays
        // them at, and once the wait is entered no frame of the way out
        // comes back — the radio stays off his hands and off his mind.
        let way_in = tl.timeline[..from]
            .iter()
            .map(|(_, d)| f64::from(*d) / 1000.0)
            .sum::<f64>();
        let mut anim = Animator::new();
        anim.set_timeline(tl, rows::loop_rows(tl));
        let mut shown = Vec::new();
        let mut clock = 0.0;
        for _ in 0..1_200 {
            let frame = anim.advance(0.05);
            clock += 0.05;
            if clock > way_in + 0.05 && way_out.contains(&frame) {
                shown.push(frame);
            }
        }
        assert!(shown.is_empty(), "the way-out frames came back: {shown:?}");
    }

    /// The second half of a spent life's cut travels, at a real pace, and
    /// it starts when the air goes out. The user, at the black screen
    /// (2026-11-30): "second part of animation shouldnt be centred, lion
    /// without air should go right"; then, at a travel spread over the
    /// length of the cut — "animation is ok, but it runing slower than
    /// animation indicate"; then, at a carry that began at the moment the
    /// life was spent and eased to a stop — "now it doing some jump right
    /// and walking in place". So: the puffing half keeps the centre line
    /// the original framed it by, the carry starts AT the first deflated
    /// row, and it goes at a picture-share per SECOND of the animation
    /// (`DEFLATION_CARRY_VIEW_PER_S`) whatever length the tune gave the
    /// cut and whatever pace its rows are held at.
    #[test]
    fn the_deflated_half_of_a_lost_life_s_cut_travels_at_its_own_pace() {
        let m = zaria();
        let sheet = m
            .sheets
            .iter()
            .find(|s| s.name == "death")
            .expect("the deflation's sheet");
        let tl = m
            .animations
            .iter()
            .find(|a| a.state == "A_DEAD")
            .expect("the deflation's rows");
        let (w, h) = (640.0, 360.0);
        let rows = &tl.timeline[..];
        // The cut's own clock: the seconds since the air went out, its
        // rows at the pace they are played at — the same arithmetic the
        // game's picture is framed by.
        let clock = |rows: &[(usize, u32)], row: usize| {
            let written: f32 = rows[..row].iter().map(|(_, d)| *d as f32).sum();
            written / rows::ROW_MS_IN_S - deflation_way_in_seconds(rows)
        };
        // Where the row a cut is on stands — his own centre line in the
        // picture.
        let centre = |rows: &[(usize, u32)], row: usize| {
            let (frame, _) = rows[row];
            let f = &sheet.frames[frame];
            let d = death_cut_placement(f, sheet, clock(rows, row), w, h);
            d[0] + f.anchor.x as f32 * (h / 200.0)
        };
        let first = rows
            .iter()
            .position(|(frame, _)| *frame >= DEFLATION_STREAK_FRAME)
            .expect("the deflation has its deflated half");
        // The puffing half: one centre line, the original's framing, and
        // NO JUMP — the row the air goes out at is still centred.
        for row in 0..=first {
            assert!(
                (centre(rows, row) - w / 2.0).abs() < 1e-3,
                "the puffing half holds the centre of the picture: row {row}"
            );
        }
        // And it travels: every second of the animation carries him the
        // same share of the picture, monotonically, to a limit. Measured
        // on ONE frame, so what is compared is the carry and not the
        // frame's own anchor.
        let one = |rows: &[(usize, u32)], row: usize| {
            let f = &sheet.frames[DEFLATION_STREAK_FRAME];
            death_cut_placement(f, sheet, clock(rows, row), w, h)[0]
        };
        let carried = |rows: &[(usize, u32)], row: usize| one(rows, row) - one(rows, first);
        for row in first + 1..rows.len() {
            let seconds = clock(rows, row) - clock(rows, row - 1);
            let step = carried(rows, row) - carried(rows, row - 1);
            assert!(
                (step - DEFLATION_CARRY_VIEW_PER_S * w * seconds).abs() < 1e-3,
                "row {row} carries him for its own seconds: {step}"
            );
        }
        assert!(
            carried(rows, rows.len() - 1) <= DEFLATION_CARRY_VIEW * w + 1e-3,
            "the carry stays inside the cut"
        );
        // THE LAW the second complaint asked for: the speed belongs to the
        // animation's clock, never to the number of its rows. The same
        // picture crossed at TWICE the row length travels at the same
        // speed — so a cut held to a tune cannot slow the lion down by
        // holding its rows, and a cut played at the rows' own pace cannot
        // speed him up.
        let slow: Vec<(usize, u32)> = tl
            .timeline
            .iter()
            .enumerate()
            .map(|(i, (frame, d))| (*frame, if i >= first { d * 2 } else { *d }))
            .collect();
        for half in 0..=(rows.len() - 1 - first) / 2 {
            assert!(
                (carried(&slow, first + half) - carried(rows, first + half * 2)).abs() < 1.0,
                "longer rows never speed the picture up: row {half}"
            );
        }
        // NO WALKING IN PLACE: held to its tune the cut runs long, and it
        // must still be carrying him at its LAST row — the limit is
        // reached with the cut, not halfway through it.
        let held = stretch_deflation(tl, 14.8);
        let held_rows = &held.timeline[..];
        let last = held_rows.len() - 1;
        let last_step = clock(held_rows, last) - clock(held_rows, last - 1);
        assert!(
            (one(held_rows, last) - one(held_rows, last - 1)
                - DEFLATION_CARRY_VIEW_PER_S * w * last_step)
                .abs()
                < 1e-3,
            "the last row of the longest cut still carries him"
        );
        // And the pace is a real one: a lion blown across the picture,
        // crossing most of it over the deflated half of the cut, at a
        // share of the picture per second you can see with the eye.
        let crossed = carried(held_rows, last) / w;
        let ran = clock(held_rows, last);
        assert!(
            crossed > 0.5,
            "the deflated half crosses the picture: {crossed}"
        );
        assert!(
            crossed / ran > 0.03,
            "a share of the picture a second is a walk, not a crawl: {}",
            crossed / ran
        );
    }

    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// P4's data path, pinned at the shipped bundle: the level RECORDS
    /// its own run law, at exactly the numbers the engine used to
    /// answer from its constants — so cooking and reading change
    /// nothing, which is what the golden anchors then prove again
    /// byte for byte. And the two numbers that become geometry:
    /// the catch row and the climb band, read the way the load and
    /// the climb read them.
    #[test]
    fn the_shipped_level_records_its_run_law_at_the_shipped_numbers() {
        let m = zaria();
        assert_eq!(m.gameplay, ll_cook::manifest::Gameplay::default());
        assert_eq!(
            m.gameplay.water_speed,
            mechanics::COLUMN_SPEED_PX_PER_S,
            "the recorded water default IS the engine's shipped pattern"
        );
        assert_eq!(m.level.death_line, 1200, "700-tall world + the level's 500 below");
        let band = m.gameplay.climb_pace_min..=m.gameplay.climb_pace_max;
        assert!(
            band.contains(&31.0) && band.contains(&58.8),
            "the level's ladder and rope climbs are still climbs"
        );
    }

    /// The engine knobs are ASKS (P4): a present flag asks for that
    /// run, `--flag false` declines a level whose `manifest.gameplay`
    /// said otherwise, and silence leaves `None` for the level's own
    /// word to answer. The bare flag still means yes — the golden
    /// scenarios pass it exactly that way.
    #[test]
    fn the_engine_knobs_are_asks_not_answers() {
        let asked = Args::parse_from([
            "ll-game",
            "--dry-falls",
            "--climbs-down",
            "--easy",
            "--energy",
            "30",
            "--water-speed",
            "90",
        ]);
        assert_eq!(asked.dry_falls, Some(true));
        assert_eq!(asked.climbs_down, Some(true));
        assert_eq!(asked.easy, Some(true));
        assert_eq!(asked.energy, Some(30.0));
        assert_eq!(asked.water_speed, Some(90.0));
        let declined =
            Args::parse_from(["ll-game", "--dry-falls", "false", "--easy", "false"]);
        assert_eq!(declined.dry_falls, Some(false), "a level that said yes can be declined");
        assert_eq!(declined.easy, Some(false));
        let quiet = Args::parse_from(["ll-game"]);
        assert_eq!(quiet.dry_falls, None, "silent: the level's word answers");
        assert_eq!(quiet.climbs_down, None);
        assert_eq!(quiet.easy, None);
        assert_eq!(quiet.energy, None);
        assert_eq!(quiet.water_speed, None);
    }

    /// The wait the sit starts on, pinned from the level's own rows
    /// (P1 review: the frame's picture must be the action the STEP left
    /// him in, and the only scenario long enough to show that — a lion
    /// standing past `[A_DRAP]`'s clock — is 14.5 s of standing, which
    /// no pinned scenario reaches). `init` sets `standing_cycle` from
    /// exactly this list and `tick_sit_trigger` fires when the
    /// step-counted standing reaches it; `row_clock_ticks` is the same
    /// rounding the level's other one-shot states use. The flow test
    /// `a_standing_lion_sits_when_the_levels_own_rows_run_out` walks up
    /// to this number.
    #[test]
    fn the_levels_stand_is_a_measured_wait_in_fixed_steps() {
        let m = zaria();
        let idle = find_timeline(&m.animations, "A_DRAP", "idle")
            .expect("A_DRAP is the standing state (there is no A_IDLE)");
        assert_eq!(
            (idle.timeline.len(), rows::row_clock_seconds(idle)),
            (30, 14.5),
            "30 rows of standing and breathing: the level's own number"
        );
        assert_eq!(rows::row_clock_ticks(idle), 1_740, "14.5 s at the fixed 120 Hz step");
    }

    /// The level writes ammunition: both its birds end their own records
    /// with `POCISK,jajo.ani,jajo.mov,0,0`, and the cook keeps such a
    /// line AT the animal that wrote it, with `attached_to` naming that
    /// animal. The class is the fruit's — same three states, same `F
    /// 1200,-300` flight word — but the art and the script are the
    /// egg's own, and the free-placed fruit the trees hang stays what
    /// the lion's throw reads.
    #[test]
    fn the_level_s_birds_carry_their_own_eggs() {
        let m = zaria();
        for kind in ["SEP", "SEP2"] {
            let bird = m
                .objects
                .iter()
                .find(|o| o.kind == kind)
                .unwrap_or_else(|| panic!("ZARIA.01 places a {kind}"));
            let egg = ThrowRecord::carried_by(&m.objects, "POCISK", bird.pos)
                .unwrap_or_else(|| panic!("{kind}'s own record carries a POCISK line"));
            let obj = &m.objects[egg.src_index];
            assert_eq!(obj.attached_to, Some(bird.pos), "it belongs to that bird");
            assert_eq!((obj.pos.x, obj.pos.y), (bird.pos.x, bird.pos.y), "…and stands with it");
            assert!(
                obj.anims.iter().any(|a| a.sheet == "pocisk_jajo"),
                "drawn from the egg art its own line names, not the coconut's"
            );
            assert_eq!(egg.launch, (1200.0, -300.0), "the flight word of the class");
            assert!(egg.smoke_seconds > 0.0, "and its own smoke: this JAJO.MOV writes it");
        }
        let fruit = ThrowRecord::find(&m.objects, "POCISK").expect("the trees hang fruit");
        assert!(
            m.objects[fruit.src_index].anims.iter().any(|a| a.sheet == "pocisk_kokos"),
            "the lion's throw still reads the free-placed record"
        );
        assert_eq!(
            m.objects
                .iter()
                .filter(|o| o.attached_to.is_some() && o.kind == "POCISK")
                .count(),
            2,
            "and only the two ammunition lines of the animals' records were re-parented"
        );
    }

    /// The pickaxe pull read off the level's own record: `A_KILOF`'s
    /// loop is rows 2..=11 (`GOTO_REL 3` at row 11), and its two `m`
    /// words sit at rows 10 and 12 — the row that commands the lift is
    /// the row its art draws fully extended into the rock, so the state
    /// itself says where the blow is. The animator cycles the retained
    /// span at uniform steps, so the chip belongs at that row's
    /// fraction of the pass, not at its opening: asked at the opening,
    /// it rang 0.8 s before the picture hit the wall (2026-11-30).
    #[test]
    fn the_pickaxe_pull_reads_its_blow_from_its_own_rows() {
        let m = zaria();
        let tl = find_timeline(&m.animations, "A_KILOF", "use")
            .expect("the level gives the pickaxe a state");
        let p = chisel_pass(tl).expect("and its rows describe a pull");
        assert_eq!((p.from, p.to), (2, 11), "the span its `GOTO_REL 3` keeps");
        assert_eq!(p.ticks, 120, "its own ms at the one named scale");
        assert_eq!(
            p.chop, 96,
            "the ninth row of ten: the `m 9,-40` row, at the uniform steps the art cycles at"
        );
    }

    /// A climb goes at the pace its own art pulls at, and this level's
    /// two climbs measure it: `A_WSP`'s ten rows sit the gripping hand
    /// 17 px LOWER above his feet across one cycle of its 2200 row-ms
    /// (0.55 s), and `A_WSP_LIN`'s eight rows 25 px across its 1700
    /// (0.425 s) — 31 px/s up a ladder, 59 px/s up a rope. Which is what
    /// the two props are actually worth: the ladder art repeats its rungs
    /// every 16-17 px, so one cycle of that pose climbs exactly one rung.
    ///
    /// The record says the same kind of thing read the other way: the one
    /// climb that writes its own lift, `A_KILOF`, carries `m 9,-40` on a
    /// pass of 120 ticks — 40 px a second, which
    /// `the_pickaxe_pull_reads_its_blow_from_its_own_rows` pins — between
    /// the two the art measures. Before this, a number written beside the
    /// animation sent the body up at 150 px/s on art that draws a third
    /// to a half of that, and the lion climbed past his own hands (the
    /// user, 2026-11-30: "animation of clawling is to slow").
    #[test]
    fn a_climb_goes_at_the_pace_its_own_art_pulls_at() {
        let m = zaria();
        for (state, art, want) in [
            ("A_WSP", "climb", 30.9f32),
            ("A_WSP_LIN", "climb_r", 58.8),
        ] {
            let tl = find_timeline(&m.animations, state, art).expect("the climb's rows");
            let pace = climb_pace_px_per_s(&m, tl).expect("and its frames draw a pull");
            assert!(
                (pace - want).abs() < 0.5,
                "{state} measures {pace} px/s, expected {want}"
            );
            let record = lion::CLIMB_PACE_FALLBACK_PX_PER_S;
            assert!(
                pace / record > 0.5 && pace / record < 2.0,
                "{state} at {pace} px/s is the record's own climbing pace \
                 ({record} px/s), not a multiple of it"
            );
        }
    }

    /// The pace each of this level's climbs is actually OFFERED at. The
    /// ladder pose measures 31 px/s and the player asked for 40 by name,
    /// with the original open in front of them: "ladders climbing is now
    /// to slow", then after checking the animation is fine as authored,
    /// "increase ladder pace to 40" (2026-11-30) — the level's own
    /// number, the pickaxe `m 9,-40` — and then five px more over it,
    /// "ladder climbing 5px faster" (2026-12-01). So the floor is the
    /// record's forty plus the player's five, and both halves of that
    /// arithmetic are written where the constant is.
    ///
    /// The other half of the law: a prop whose art already pulls harder
    /// keeps its own measure untouched (this level's rope at 58.8), and
    /// the extra distance is carried per cycle, never taken out of the
    /// rows — no pose is ever asked for more than twice what it draws,
    /// where the original asked ~3x.
    #[test]
    fn a_climb_is_never_offered_slower_than_the_level_asks_of_one() {
        let m = zaria();
        let ladder = find_timeline(&m.animations, "A_WSP", "climb").expect("the ladder pose");
        let rope = find_timeline(&m.animations, "A_WSP_LIN", "climb_r").expect("the rope pose");
        assert!(
            (offered_climb_pace(&m, ladder) - 45.0).abs() < 0.1,
            "the ladder was asked for the record's forty and the player's five, got {}",
            offered_climb_pace(&m, ladder)
        );
        assert!(
            (offered_climb_pace(&m, rope) - 58.8).abs() < 1.0,
            "art that draws faster than the floor keeps its own measure, got {}",
            offered_climb_pace(&m, rope)
        );
        for tl in [ladder, rope] {
            let drawn = climb_pace_px_per_s(&m, tl).expect("its frames draw a pull");
            let stretch = offered_climb_pace(&m, tl) / drawn;
            assert!(
                stretch < 2.0,
                "{} px/s asked of art drawing {drawn}: the original carried its \
                 own climb ~3x over, and past 2x the lion is climbing past his \
                 hands",
                offered_climb_pace(&m, tl)
            );
        }
    }

    /// The look gestures answer at the walk's rhythm, not at 4x it.
    /// The record writes its rows at the 4x state-feed clock and every
    /// state whose timing can be read against the record runs at it —
    /// these two were left at full source milliseconds, 1.7 s a glance
    /// and 1.9 s a crouch, while the walk the player was just steering
    /// runs a cycle in half a second (the user, 2026-11-30: "looking
    /// up, and looking down animations are to slow in relation to lion
    /// movement"). The rows are not touched and nothing is re-drawn:
    /// the same rows in the same order on the clock the record's own
    /// row grammar names (`rows::TIME_FEED_SCALE`).
    /// A held look key is ONE gesture, held — and it answers at the
    /// walk's rhythm. Both halves came from the same report and its
    /// follow-up (2026-11-30): "looking up, and looking down
    /// animations are to slow in relation to lion movement" — at full
    /// source milliseconds the crouch settled in ~1 s against a 0.5 s
    /// walk — and then "animation of looking up and looking down is
    /// looped": the cycle did not just repeat, every round took the
    /// crouch back THROUGH STANDING and the glance back THROUGH LEVEL
    /// EYES, a repeating wait returning to frames without the very
    /// thing it waits with. The authored word for the held crouch is
    /// one row of its own: `WAIT !K_DOWN`.
    #[test]
    fn a_held_look_gesture_holds_its_look_instead_of_cycling_it() {
        let m = zaria();
        for (state, art, what, wait_at, hold_frame) in [
            ("A_LOOKUP", "look_up", "looking up", None, 5),
            ("A_LOOKDOWN", "look_dn", "crouching", Some(4), 4),
        ] {
            let tl = look_timeline(&m.animations, state, art, wait_at)
                .expect("the level writes the gesture");
            // The frame a held key rests on is the look itself — the
            // crouch cut at its `WAIT` row, the glance already ending
            // on its glance.
            assert_eq!(
                tl.timeline.last().map(|(f, _)| *f),
                Some(hold_frame),
                "{what} must HOLD the look, not cycle through the sheet"
            );
            // One way in, at the state-feed clock, no slower than the
            // walk's cycle.
            let settle: f32 = tl.timeline.iter().map(|(_, ms)| *ms as f32).sum::<f32>()
                / 1_000.0
                / rows::TIME_FEED_SCALE;
            assert!(
                settle <= playback::Animator::WALK_CYCLE_SECONDS,
                "{what} settles in {settle} s — the walk the player was just \
                 steering cycles in {} and the gesture may not answer slower",
                playback::Animator::WALK_CYCLE_SECONDS
            );
            // And once in, nothing comes back: two seconds of a held
            // key shows the way-in rows exactly once, then the hold.
            let mut an = playback::Animator::new();
            an.set_timeline(&tl, rows::look_tempo(&tl));
            let rows: Vec<usize> = (0..240).map(|_| an.advance_entry(1.0 / 120.0)).collect();
            let last = tl.timeline.len() - 1;
            let first_hold = rows
                .iter()
                .position(|r| *r == last)
                .expect("the way in reaches its hold");
            assert_eq!(rows[0], 0, "{what} starts at the top of the way in");
            assert!(
                rows[first_hold..].iter().all(|r| *r == last),
                "{what} cycled back out of its hold after {first_hold} ticks: \
                 {:?}..{:?}",
                &rows[first_hold..first_hold + 6],
                &rows[rows.len() - 3..]
            );
            // …and the way in itself happened at most once — no frame
            // of the way in comes back once the hold has begun.
            assert!(
                !rows[first_hold..].contains(&0),
                "{what} returned to the top of its way in under a held key"
            );
        }
    }

    /// The level's own bird, on the level's own ground: beaten on its
    /// perch, it keeps its dying art for the whole way down and comes
    /// down on the path under the perch. The record's rows are the
    /// animation and the fall is longer than the animation, so the rows
    /// its last row asks to repeat are what the player is left looking
    /// at — never the walk frame the placement would otherwise stand in,
    /// and never a blink-out in mid-air.
    #[test]
    fn a_shot_bird_falls_and_keeps_its_own_parachute() {
        use crate::lion::LION_CONTACT_DAMAGE;
        let m = zaria();
        let world_h = m.level.world_size.h as f32;
        let terrain = Terrain::from_polylines(&m.ground.polylines, world_h);
        let (i, bird) = m
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| o.kind == "SEP")
            .expect("ZARIA.01 places a bird");
        let run = bird.anims.iter().position(|a| a.state == "A_RUN").unwrap();
        let sheet = m
            .sheets
            .iter()
            .find(|s| s.name == bird.anims[run].sheet)
            .expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(bird)];
        let mut c = Creature::from_placed(i, bird, (rest.w as i32, rest.h as i32))
            .expect("the bird is placed");
        for _ in 0..120 {
            c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, world_h);
        }
        let perch = c.y;
        for id in 1..=3 {
            // Each swing waits out the hurt window the last one armed
            // — exactly the reaction's own rows, blink and all.
            while c.blinking() {
                c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, world_h);
            }
            c.hit_by_lion(id, LION_CONTACT_DAMAGE);
        }
        assert_eq!(c.phase(), Phase::Dying, "three blows and it is beaten");

        let mut seen = Vec::new();
        let mut frames = Vec::new();
        for _ in 0..900 {
            c.advance_playback(bird, PHYS_DT);
            let (a, frame, _) = c.current_frame(bird);
            seen.push(bird.anims[a].state.clone());
            frames.push(frame);
            c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, world_h);
        }
        let other: Vec<&String> = seen.iter().filter(|s| s.as_str() != "A_DEAD").collect();
        assert!(other.is_empty(), "states seen while it fell: {other:?}");
        // It left its perch and the path under it took it: 165 px down,
        // and it is still not `dying_finished` until it is standing there.
        assert!(
            c.y > perch + 100.0 && c.y < world_h,
            "the perch at {perch:.0}, the body came down to {:.0}",
            c.y
        );

        let top = frames.iter().max().unwrap();
        let dead = bird
            .anims
            .iter()
            .find(|a| a.state == "A_DEAD")
            .expect("its death art is in the record");
        let baked = m
            .sheets
            .iter()
            .find(|s| s.name == dead.sheet)
            .map_or(0, |s| s.frames.len());
        assert!(
            *top < baked,
            "every frame it asks of its own death sheet exists: {top} of {baked}"
        );

        // …and the record says which of those frames to repeat: its last
        // row writes `GOTO_REL -3`, so the bird hangs under its
        // parachute over and over and never stands up again mid-air.
        assert_eq!(
            dead.loops,
            vec![(13, 10)],
            "the row its own last row jumps back to"
        );
        let hangs = dead.timeline[10].0;
        let late = &frames[frames.len() / 2..];
        assert!(
            late.iter().all(|f| *f >= hangs),
            "past its first pass it only hangs under the parachute: {late:?}"
        );
        assert!(
            late.contains(&dead.timeline[13].0),
            "and the last of those frames keeps drawing"
        );
    }

    /// The row each of this level's attacks lands on, measured by the
    /// cooker off the animal's own art: the rhinoceros row 4 of its nine
    /// — a row INSIDE the window its record arms, one after `ATC_ON`,
    /// where its horn is down at ground level. The level's other three
    /// attackers (spider, louse, bird) are pinned only to the weaker law:
    /// the measured row never falls outside the authored window, so the
    /// art can only ever narrow a blow, never invent one the record did
    /// not arm. (The user, 2026-11-30: "the rhino's damage arrives
    /// before its attack art".)
    #[test]
    fn every_attack_of_this_level_names_the_row_its_art_reaches_on() {
        let m = zaria();
        for kind in ["NOSOROG", "PAJAK", "LICHA", "SEP", "SEP2"] {
            let obj = m
                .objects
                .iter()
                .find(|o| o.kind == kind)
                .unwrap_or_else(|| panic!("ZARIA.01 places a {kind}"));
            let atk = obj
                .anims
                .iter()
                .find(|a| a.state == "A_ATAK")
                .unwrap_or_else(|| panic!("and {kind} attacks with its own state"));
            let (on, off) = *atk
                .atc
                .first()
                .unwrap_or_else(|| panic!("{kind}'s record arms its own window"));
            let row = atk.contact.expect("{kind}'s art moves: it names a row");
            assert!(
                on <= row && row <= off,
                "{kind}: the row its art reaches on ({row}) is inside the \
                 window its record arms ({on}…{off})"
            );
            if kind == "NOSOROG" {
                assert_eq!(
                    row, 4,
                    "the horn's tip is at ground level, in the lion's legs, \
                     one row after the record arms the blow"
                );
            }
        }
    }

    /// The rhinoceros's blow, on the level's own animal: its record arms
    /// `ATC_ON` on row 3 of nine rows of 400 ms, and its art comes down
    /// through rows 3…5 — the horn is at ground level, in the lion's
    /// legs, at row 4. So the blow is out 0.40 s into its 0.90 s state,
    /// not 0.30 s: a tenth of a second later, which is the difference
    /// between the lion being hurt and then watching a horn arrive.
    #[test]
    fn the_rhino_s_blow_lands_where_its_horn_arrives() {
        let m = zaria();
        let world_h = m.level.world_size.h as f32;
        let terrain = Terrain::from_polylines(&m.ground.polylines, world_h);
        let (i, rhino) = m
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| o.kind == "NOSOROG")
            .expect("ZARIA.01 places a rhinoceros");
        let run = rhino
            .anims
            .iter()
            .position(|a| a.state == "A_RUN")
            .expect("and it walks");
        let sheet = m
            .sheets
            .iter()
            .find(|s| s.name == rhino.anims[run].sheet)
            .expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(rhino)];
        let mut c = Creature::from_placed(i, rhino, (rest.w as i32, rest.h as i32))
            .expect("the rhinoceros is placed");

        // Stand the lion right in front of it: the reach that opens the
        // gesture is the rhino's own, and it is already covering him.
        let lion = (c.x + 30.0, c.y);
        let mut began = None;
        let mut bit = None;
        for tick in 0..200 {
            if c.attacking {
                let began = *began.get_or_insert(tick);
                if c.striking() && bit.is_none() {
                    bit = Some(tick - began);
                }
            }
            c.step(PHYS_DT, &terrain, lion, true, world_h);
        }
        let began = began.expect("it attacks what stands in its reach");
        let bit = bit.expect("and its blow goes out inside its own window");
        let into = (began + bit) as f32 * PHYS_DT;
        assert!(
            (into - 0.40).abs() < 0.02,
            "the blow is out 0.40 s into the state — row 4, where the \
             horn is down at the lion's legs — not the 0.30 s its \
             ATC_ON row alone would say: {into:.3} s"
        );
    }

    /// The blink is not only "no damage": while it runs the animals'
    /// bodies do not shove him either ("during i-frame phisical efect
    /// should also dont touch not only give no demage", the user,
    /// 2026-11-30). Asked on the level's own rhinoceros, whose states
    /// the record says ARE bodies (`SEMI_SOLID`): the same meeting that
    /// moves a lion who can be hurt leaves the one whose reaction is
    /// running exactly where he stands.
    #[test]
    fn a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him() {
        let m = zaria();
        let world_h = m.level.world_size.h as f32;
        let terrain = Terrain::from_polylines(&m.ground.polylines, world_h);
        let (i, rhino) = m
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| o.kind == "NOSOROG")
            .expect("ZARIA.01 places a rhinoceros");
        let run = rhino
            .anims
            .iter()
            .position(|a| a.state == "A_RUN")
            .expect("and it walks");
        let sheet = m
            .sheets
            .iter()
            .find(|s| s.name == rhino.anims[run].sheet)
            .expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(rhino)];
        let mut c = Creature::from_placed(i, rhino, (rest.w as i32, rest.h as i32))
            .expect("the rhinoceros is placed");
        for _ in 0..120 {
            c.step(PHYS_DT, &terrain, (c.x + 30.0, c.y), true, world_h);
        }
        assert_eq!(c.phase(), Phase::Alive, "it stands there, alive");
        let is_body = rhino
            .anims
            .get(c.active_anim())
            .and_then(|a| solid_word(a.solid.as_deref()));
        assert_eq!(
            is_body,
            Some(false),
            "and the state it shows is a body that gives way, exactly as its \
             record writes (`SEMI_SOLID` on `[A_RUN]`)"
        );

        // Stand him inside that body: 14 px of side overlap, his feet
        // on its floor line. The boxes overlap on both axes and the
        // shallower side is x — the one meeting that pushes at all.
        let body = c.body_box();
        let (x, y) = (body.2 - 4.0, body.3);
        let his_box = |l: &Lion| Some((l.x - 10.0, l.y - 30.0, l.x + 10.0, l.y));

        // A lion who can be hurt is moved out of it, away from the
        // animal he is pressed against.
        let mut free = Lion::new(x, y);
        assert!(!free.blinking(), "nothing is running yet");
        push_lion_off_bodies(&mut free, std::slice::from_mut(&mut c), &m.objects, &his_box);
        let moved = free.x - x;
        assert!(
            moved.abs() > 0.0 && moved.signum() == (x - c.x).signum(),
            "a body that gives way still moves a lion who can be hurt: {x} → {}",
            free.x,
        );

        // The same meeting, the same step, with his reaction's rows
        // running: he stays exactly where the blow left him.
        let mut blind = Lion::new(x, y);
        assert!(blind.hit_from(c.x, 10.0, 4), "the first blow lands");
        assert!(blind.blinking(), "and its rows ARE the window");
        // The blow's own knockback is not what is asked of here: put
        // him back inside the body and ask only the meeting.
        blind.x = x;
        push_lion_off_bodies(&mut blind, std::slice::from_mut(&mut c), &m.objects, &his_box);
        assert_eq!(blind.x, x, "the blink keeps the bodies off him, not just the bites");
    }

    #[test]
    fn the_crown_answers_the_meet_with_its_own_twist() {
        let m = zaria();
        let crowns = level_crowns(&m.objects);
        assert_eq!(crowns.len(), 1, "ZARIA.01 places one crown");
        let c = &crowns[0];
        let obj = &m.objects[c.src_index];

        // The record IS the law: the standing state is ONE frame held
        // behind `K_NEVER`, and its only way out is `A_TWIST` raised by
        // `K_GEN1` — contact with the lion, in the cook's own words for
        // that condition — so the touch is what answers it.
        let idle = &obj.anims[c.showing(obj)];
        assert_eq!(idle.state, "A_IDLE", "untouched, it shows its standing frame");
        assert_eq!(idle.timeline.len(), 1, "which is one frame");
        assert_eq!(idle.gate.as_deref(), Some("K_NEVER"), "held until the engine says");
        assert_eq!(idle.transitions, vec![("A_TWIST".into(), "K_GEN1".into())]);

        // And it is never taken: its `A_DEAD` names no art at all, so
        // what it does when reached cannot be a pickup.
        let dead = obj.anims.iter().find(|a| a.state == "A_DEAD").expect("authored A_DEAD");
        assert_eq!(dead.timeline[0].0, usize::MAX, "A_DEAD has no frame — the crown stays");

        // And the turning has no way out: `[A_TWIST]` writes no gate
        // and no transition line of its own. Reached, that IS the state
        // the crown is in, and its rows are what it does — which is why
        // it turns continuously after the touch, not once.
        let turning = obj.anims.iter().find(|a| a.state == "A_TWIST").expect("authored A_TWIST");
        assert_eq!(turning.gate, None, "the turning state is not gated");
        assert!(
            turning.transitions.is_empty(),
            "…and it leads nowhere: no way back to A_IDLE"
        );

        // One turn is the crown's own 31 rows of 200 ms, run at the row
        // clock the level's other time-fed states ride: that length is
        // when a turn ends, and the next one begins.
        let twist = obj.anims.iter().find(|a| a.state == "A_TWIST").expect("authored A_TWIST");
        assert_eq!(twist.timeline.len(), 31);
        assert!(twist.timeline.iter().all(|(_, d, _)| *d == 200), "200-row ticks of its own");
        let seconds = crown_twist_seconds(&m.objects, c.src_index);
        let authored = 31.0 * 0.2 / rows::TIME_FEED_SCALE;
        assert!((seconds - authored).abs() < 1e-3, "the rows' own length, at the row clock");

        // Driven as the draw path drives it, the animator walks those
        // rows inside exactly that time: it is an animation, not a
        // freeze and not a picture that never comes back.
        let tl = object_state_timeline(obj, "A_TWIST").expect("A_TWIST rows");
        let mut a = Animator::new();
        a.set_timeline(&tl, Tempo::Cycle(seconds));
        let frames: Vec<usize> = (0..(seconds / PHYS_DT) as usize)
            .map(|_| {
                let entry = a.advance_entry(PHYS_DT).min(tl.timeline.len() - 1);
                tl.timeline[entry].0
            })
            .collect();
        assert!(frames.first().is_some_and(|f| *f <= 1), "it starts from the standing frame");
        assert_eq!(frames.last(), Some(&30), "its last row is where the turn ends");
        assert!(frames.windows(2).all(|w| w[1] >= w[0]), "the rows run forwards");
        assert!(frames.iter().collect::<BTreeSet<_>>().len() >= 25, "and it really moves");

        // Past its last row it goes back to its first and turns again —
        // nothing in the record, and nothing here, stops it. Three more
        // turns, each the same authored length, are checked to be the
        // same 31 frames walked forward again.
        let more: Vec<usize> = (0..(3.0 * seconds / PHYS_DT) as usize)
            .map(|_| {
                let entry = a.advance_entry(PHYS_DT).min(tl.timeline.len() - 1);
                tl.timeline[entry].0
            })
            .collect();
        assert_eq!(
            more.iter().collect::<BTreeSet<_>>().len(),
            31,
            "the same 31 frames, every turn, for as long as the level runs"
        );
        // Where a row number goes DOWN is one turn ending and the next
        // beginning: three restarts in three turns, and each whole turn
        // in between walks all 31 rows, forward.
        let restarts: Vec<usize> = (1..more.len()).filter(|&i| more[i] < more[i - 1]).collect();
        assert_eq!(restarts.len(), 3, "one restart per turn — the turning repeats");
        for w in restarts.windows(2) {
            let turn = &more[w[0]..w[1]];
            assert!(
                turn.windows(2).all(|p| p[1] >= p[0]),
                "a turn walks its rows forward, not back and forth"
            );
            assert!(
                turn.iter().collect::<BTreeSet<_>>().len() >= 25,
                "and all the way round them, not a wobble on the first frames"
            );
        }

        // The meet is asked of the picture the player sees, which is
        // where the art is drawn: `pos` is the frame's `source_anchor`,
        // so the 26×22 crown covers (1498,600)-(1524,622) — the level
        // put it hanging above the path, and reaching it is a hop.
        assert_eq!(object_picture_box(&m, obj), Some((1498.0, 600.0, 1524.0, 622.0)));
    }

    /// A stone that has come to rest is part of the rock, not only a
    /// surface: `KAMIEN1.MOV` writes `SOLID` on `[A_STAND]` alone, and
    /// the reference build's SOLID pushes a body out of its SIDES
    /// (`ll_level.c::FUN_00053ae0`) as well as holding it up. The window
    /// asked for exactly this — walking along the top of one stone, the
    /// next one ahead has to BE there. So the pass that seats a boulder
    /// has to put its faces into the same terrain the lion's move asks.
    #[test]
    fn seating_a_stone_puts_its_faces_in_the_lion_s_way() {
        use lion::{BODY_HALF, BODY_TOP};
        let m = zaria();
        let world_h = m.level.world_size.h as f32;
        let mut terrain = Terrain::from_polylines(&m.ground.polylines, world_h);
        let mut boulders: Vec<Boulder> = m
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| Boulder::is_boulder(o))
            .filter_map(|(i, o)| {
                let (w, h) = Boulder::standing_box(o, &m.sheets)?;
                Boulder::from_placed(i, o, (w, h), &terrain, world_h)
            })
            .collect();
        assert_eq!(boulders.len(), 3, "ZARIA.01 places three stones");

        // Walking into a WAITING stone is not stopped: `A_STOP` and `A_GO`
        // carry no SOLID word, so in the original neither is a body.
        let first = &boulders[0];
        assert!(
            first.side_walls(&m.objects[first.src_index]).is_none(),
            "a held stone presents no faces"
        );
        assert_eq!(
            terrain.wall_ahead(
                first.x - 80.0,
                first.x - 50.0,
                BODY_HALF,
                first.foot_y - BODY_TOP,
                first.foot_y
            ),
            None,
            "and nothing in the level stops him there yet"
        );

        for b in boulders.iter_mut() {
            let obj = &m.objects[b.src_index];
            assert!(b.release(obj), "every stone names the switch its station answers");
        }
        // Worked loose and left to the machinery: the same pass that
        // makes its top ground adds its faces.
        for _ in 0..(40.0 / PHYS_DT) as u32 {
            step_machinery(
                &mut boulders,
                &mut Vec::new(),
                &mut None,
                0.0,
                &mut terrain,
                &m,
                world_h,
            );
        }
        for b in &boulders {
            let obj = &m.objects[b.src_index];
            let faces = b
                .side_walls(obj)
                .unwrap_or_else(|| panic!("the route ends in its notch: x={}", b.x));
            assert_eq!(faces.len(), 2, "both of its sides");
            assert!(
                faces.iter().all(|w| (w.bottom - b.foot_y).abs() < 0.01),
                "each face runs down to its feet"
            );
            // Walking at its side, on the ground it stands on, he is
            // stopped AT the face rather than walking through the rock.
            let got = terrain
                .wall_ahead(
                    b.x - 80.0,
                    b.x - 50.0,
                    BODY_HALF,
                    b.foot_y - BODY_TOP,
                    b.foot_y,
                )
                .expect("the stone in front of him is in his way");
            let left = b.x - b.w / 2.0;
            assert!(
                (got - left).abs() < 0.01,
                "stopped at the face at {left:.0}, not {got:.0}"
            );
            // Standing on its top he is not inside its own band: the face
            // starts AT the top, so he walks across and off the edge.
            let top = b.foot_y - b.h;
            assert_eq!(
                terrain.wall_ahead(b.x - 10.0, b.x + 10.0, BODY_HALF, top - BODY_TOP, top),
                None,
                "the top of the stone he stands on is not a wall"
            );
        }
    }

    /// …and no machine may run the crown. Its rest state really IS
    /// gated, so the data reads it as a wound set piece — but the
    /// machine draws the rest frame and waits, so the twist `entities::Crown`
    /// had started on the placement's own animator was never drawn:
    /// the crown marked its spot, said so in the log, and stood there
    /// still for the whole six seconds. One owner per placement, and
    /// its own record says the crown's is the body that raises
    /// `A_TWIST` on `K_GEN1`.
    #[test]
    fn the_crown_belongs_to_its_own_body_and_never_to_the_machine() {
        let m = zaria();
        let crown = &level_crowns(&m.objects)[0];
        let obj = &m.objects[crown.src_index];
        assert_eq!(
            obj.anims[crown.showing(obj)].gate.as_deref(),
            Some("K_NEVER"),
            "its standing state IS gated — that is why the machine claimed it"
        );
        assert!(
            level_gadgets(&m.objects, &ownership(&m.objects))
                .iter()
                .all(|g| g.src_index != crown.src_index),
            "and the machine does not have it"
        );

        // And nothing takes the crown back: the turning state is the
        // last state this placement has.
        let reached = Crown {
            turned: true,
            ..crown.clone()
        };
        assert_eq!(
            obj.anims[reached.showing(obj)].state,
            "A_TWIST",
            "reached, it is turning — and stays turning"
        );
    }

    /// The balloons the level placed in its own water wait for the supply
    /// to be cut — the same law, the same predicate, the same release as
    /// the fish of its pool and the spider at the foot of its falls (the
    /// user, 2026-11-30: "baloon below water should appears after water
    /// dissapears same way like fishes and spider"). Two of this level's
    /// six hang there: the near edge of the lake at (990,608) and the
    /// column of its middle fall at (1270,460).
    #[test]
    fn the_balloons_under_the_lake_wait_for_the_supply_with_the_rest_of_its_water() {
        let m = zaria();
        // The lake and its falls, built the way `init` builds them.
        let water = m
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| Supply::is_water(o))
            .and_then(|(i, o)| {
                let sheet = m.sheets.iter().find(|s| s.name == o.anims[0].sheet)?;
                let f = sheet.frames.first()?;
                Supply::from_placed(i, o, (f.w, f.h))
            })
            .expect("the level places its own supply");
        let falls = level_falls(&m);
        assert_eq!(falls.len(), 3, "the level's three falls are its water's heads");
        let mut hidden = Vec::new();
        let (dry, wet) = split_in_the_water(
            level_balloons(&m.objects),
            |b: &Balloon| b.src_index,
            &m.objects,
            &water,
            &falls,
            &mut hidden,
        );
        let waiting: Vec<(i32, i32)> = wet.iter().map(|b| (b.x as i32, b.y as i32)).collect();
        assert_eq!(waiting, vec![(1270, 460), (990, 608)], "in the water, they wait");
        assert_eq!(dry.len(), 4, "the four that hang in the air hang there");
        assert_eq!(
            hidden.len(),
            waiting.len(),
            "and the object pipeline is told to stop drawing them"
        );
        // The supply is cut: the water lets go of what it held, in the
        // level's own order, and their placements draw again.
        let mut balloons = dry;
        let mut waiting = wet;
        lake_answers_what_it_held(
            &mut Vec::new(),
            &mut Vec::new(),
            &mut balloons,
            &mut waiting,
            &mut hidden,
        );
        assert_eq!(balloons.len(), 6, "all six are hanging again");
        assert!(waiting.is_empty(), "nothing is left waiting");
        assert!(hidden.is_empty(), "and nothing is left hidden");
        assert!(
            balloons.windows(2).all(|w| w[0].src_index < w[1].src_index),
            "in the level's own order"
        );
    }

    /// A balloon of this level, popped: the burst is the placement's
    /// own `A_DEAD` (`bal_dym`, seven rows of 200 at the row clock),
    /// and it is a different sheet from the balloon that hangs. Drawn
    /// through state 0 — as this path used to draw every placement —
    /// the pop's row numbers pick frames out of the balloon's own
    /// wobble loop, so the player saw a shaking balloon, no burst.
    #[test]
    fn a_balloon_pops_with_its_own_burst_rows() {
        let m = zaria();
        let balloons = level_balloons(&m.objects);
        assert_eq!(balloons.len(), 6, "ZARIA.01 places six");
        for b in &balloons {
            let obj = &m.objects[b.src_index];
            assert_eq!(b.showing(obj), 0, "untouched, it hangs there");
            let popped = Balloon {
                popped: Some(balloon_pop_seconds(&m.objects, b.src_index)),
                ..b.clone()
            };
            let shown = popped.showing(obj);
            assert_eq!(obj.anims[shown].state, "A_DEAD", "popped, it is the burst");
            assert_eq!(obj.anims[shown].sheet, "bal_dym", "on its own sheet");
            assert_ne!(obj.anims[shown].sheet, obj.anims[0].sheet, "…not the balloon's");
        }
        // The pop keeps the placement visible for exactly the rows it
        // plays: the art and the state end together.
        let first = &m.objects[balloons[0].src_index];
        let rows = first
            .anims
            .iter()
            .find(|a| a.state == "A_DEAD")
            .expect("authored A_DEAD");
        let seconds = balloon_pop_seconds(&m.objects, balloons[0].src_index);
        let authored = rows.timeline.iter().map(|(_, d, _)| *d as f32).sum::<f32>()
            / 1000.0
            / rows::TIME_FEED_SCALE;
        assert!((seconds - authored).abs() < 1e-3, "the rows' own length, at the row clock");
    }

    /// The level wrote its question-mark box and its crown the SAME turn:
    /// 31 rows of 200 apiece, the box's `A_IDLE`, the crown's `A_TWIST`.
    /// The engine ran the crown's rows at the state-feed clock
    /// (`entities::crown_twist_seconds`) and a prop's rest loop at the milliseconds
    /// exactly as written, so the box turned four times slower than the
    /// crown whose turning it is (the user, 2026-11-30: "increasing
    /// rotation of question mark suprise box, to pace like activated
    /// checkpoint crown"). One clock for both, and the test asks the two
    /// where they stand after the same half second: the same row of their
    /// own turn — and the box on the old clock is nowhere near it.
    #[test]
    fn the_question_mark_box_turns_at_the_crown_turn_clock() {
        let m = zaria();
        let boxed = m
            .objects
            .iter()
            .find(|o| is_surprise_box(o))
            .expect("the level places its question-mark boxes");
        let (ci, crowned) = m
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| is_crown(o))
            .expect("the level places its crown");
        // The level's own words first: both turn the same picture, so
        // asking them to turn at the same pace asks nothing invented.
        let box_rows = &boxed.anims.iter().find(|a| a.state == "A_IDLE").unwrap();
        let crown_rows = &crowned.anims.iter().find(|a| a.state == "A_TWIST").unwrap();
        assert_eq!(
            box_rows.timeline.len(),
            crown_rows.timeline.len(),
            "the same number of rows of turn"
        );
        assert!(
            box_rows
                .timeline
                .iter()
                .zip(&crown_rows.timeline)
                .all(|(a, b)| a.1 == b.1),
            "each row of one as long as the same row of the other"
        );
        // The box as the game builds it now, the crown as `step_crowns`
        // builds it, and the box as this file built it before: the
        // milliseconds as written.
        let mut box_turns = object_animator(boxed, owner_of(boxed))
            .expect("the game's own classification hands a box an animator");
        let box_tl = object_state_timeline(boxed, "A_IDLE").expect("a box writes its turn");
        let mut box_slow = Animator::new();
        box_slow.set_timeline(&box_tl, Tempo::LegacyLoop);
        let mut crown_turns = Animator::new();
        let crown_tl = object_state_timeline(crowned, "A_TWIST").expect("a crown writes its turn");
        crown_turns.set_timeline(&crown_tl, Tempo::Cycle(crown_twist_seconds(&m.objects, ci)));
        assert_eq!(box_turns.row(), 0, "all three begin at their first row");
        for _ in 0..60 {
            box_turns.advance(PHYS_DT);
            box_slow.advance(PHYS_DT);
            crown_turns.advance(PHYS_DT);
        }
        let rows = box_rows.timeline.len();
        assert!(
            box_turns.row() > 0 && box_turns.row() < rows,
            "the box is mid-turn, not held at one end: row {} of {rows}",
            box_turns.row()
        );
        assert_eq!(
            box_turns.row(),
            crown_turns.row(),
            "the same row of the same turn in the same time: box {}, crown {}",
            box_turns.row(),
            crown_turns.row()
        );
        assert!(
            box_slow.row() * 4 < box_turns.row(),
            "the clock this file used before is the slow one: row {} against {}",
            box_slow.row(),
            box_turns.row()
        );
    }

    /// What this level's question-mark boxes may hand over is what its
    /// own roster supports: the effects that change the lion, and no
    /// flight, because the flying prop is not a class this level places
    /// (`power_effects`). And what each effect costs the lion is the
    /// level's own law, not a new one — health is the balloon's +32 with
    /// the same refusal at full energy.
    #[test]
    fn a_question_mark_box_hands_over_an_effect_and_never_a_fruit() {
        let m = zaria();
        assert_eq!(
            level_surprises(&m.objects, false).len(),
            2,
            "the level places its two boxes at (680,450) and (1720,250)"
        );
        assert_eq!(
            power_effects(&m.objects)
                .iter()
                .map(|e| e.label())
                .collect::<Vec<_>>(),
            vec![
                "health",
                "an extra life",
                "invisibility",
                "the predator's armor",
                "inverted controls"
            ],
            "no SMIGLO prop on this level, so no flight"
        );

        let mut lives = START_LIVES;
        let mut powers = Powers::default();
        let mut lion = Lion::new(300.0, 500.0);
        assert!(
            !grant(Effect::Health, &mut lion, &mut powers, &mut lives),
            "at full energy this is the balloon's refusal, not a reward"
        );
        lion.set_energy(50.0);
        assert!(
            grant(Effect::Health, &mut lion, &mut powers, &mut lives),
            "below full, the box's health is the balloon's own number"
        );
        assert!(
            (lion.energy() - (50.0 + BALLOON_ENERGY)).abs() < 1e-3,
            "the +32, not a new amount: {:.0}",
            lion.energy()
        );
        lion.set_energy(ENERGY_AT_START - 10.0);
        assert!(
            grant(Effect::Health, &mut lion, &mut powers, &mut lives)
                && lion.energy() == ENERGY_AT_START,
            "and the same cap holds him at full"
        );

        let before = lives;
        assert!(
            grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
            "a life is his to take whenever the box offers one"
        );
        assert_eq!(lives, before + 1, "the interface counts one more");

        // …and the three that run for a while: raised, they hold, and
        // they are what keeps an animal's bite off him.
        assert!(
            grant(Effect::Invisibility, &mut lion, &mut powers, &mut lives),
            "the book's list is what the box offers"
        );
        assert!(powers.active(Effect::Invisibility), "raised, it is on him");
        assert!(!powers.takes_damage(), "invisible, an animal takes nothing");
        assert_eq!(
            powers.steps_left(Effect::Invisibility),
            (EFFECT_SECONDS / PHYS_DT).round() as i64,
            "and it runs on the step the world moves on"
        );
        assert!(
            grant(Effect::InvertedControls, &mut lion, &mut powers, &mut lives),
            "…including the one that reaches the player's own hands"
        );
        assert!(
            powers.active(Effect::InvertedControls),
            "the inversion is on him as well, and it changes nothing else"
        );
    }

    /// The life counter is one authored digit — `hud_cyfryd`, the
    /// `cyfryd` strip asked for one value — so a reward stops at nine.
    /// At nine it is refused exactly as a balloon at full energy is
    /// refused, which sends the box on to what it CAN give rather than
    /// wasting the box (the user, 2026-11-30: "verify that counter of
    /// lifes is caped at 9, if not fix it").
    #[test]
    fn the_lives_the_interface_counts_stop_at_nine() {
        let mut lives = START_LIVES;
        let mut powers = Powers::default();
        let mut lion = Lion::new(300.0, 500.0);
        for count in START_LIVES..MAX_LIVES {
            assert!(
                grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
                "a life is his to take while the digit can show it: {count}"
            );
        }
        assert_eq!(lives, MAX_LIVES, "the counter fills its one digit");
        assert!(
            !grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
            "at nine the offer is refused, not wasted"
        );
        assert_eq!(lives, MAX_LIVES, "it never reaches a second glyph");
        // The cap is on the counter, not on the reward: one spent and
        // the box's offer is good again.
        lives -= 1;
        assert!(
            grant(Effect::ExtraLife, &mut lion, &mut powers, &mut lives),
            "at eight a life is his to take again"
        );
        assert_eq!(lives, MAX_LIVES, "and it fills the digit back up");
    }

    /// The whole of the inversion is one answer, given once, to the
    /// question "which way are his keys pointing". Everything else the
    /// player asks with is left exactly as it was pressed: a jump, a
    /// swing, a throw, the tool key he holds, and the up and down that
    /// take him along the level's own ladders and ropes.
    #[test]
    fn the_inversion_turns_his_steer_and_leaves_his_verbs_alone() {
        let pressed = StepInput {
            dir: 1,
            push: 1,
            jump_pressed: true,
            jump_held: true,
            up: true,
            down: true,
            equip_pressed: true,
            use_pressed: true,
            throw_pressed: true,
            use_held: true,
        };
        let powers = Powers::default();
        let as_pressed = steer_input(&powers, pressed);
        assert_eq!(
            as_pressed, pressed,
            "as normal, the world takes the keys exactly as they were pressed"
        );

        let mut turned = Powers::default();
        turned.raise(Effect::InvertedControls);
        let turned = steer_input(&turned, pressed);
        assert_eq!(
            (turned.dir, turned.push),
            (-1, -1),
            "turned, he walks the other way and his aim turns with him"
        );
        assert_eq!(
            (
                turned.jump_pressed,
                turned.jump_held,
                turned.up,
                turned.down,
                turned.equip_pressed,
                turned.use_pressed,
                turned.throw_pressed,
                turned.use_held
            ),
            (true, true, true, true, true, true, true, true),
            "and every other key is answered where it was pressed: the verbs \
             he asks for and the ladders and ropes of the level itself"
        );
    }


    /// What a question-mark box holds is authored ON THE BOX: the four
    /// words the class's own property reader reads (`PowerUp`). ZARIA.01
    /// writes them under each of its two placements, in the same roster
    /// record that places the box at (680,450).
    #[test]
    fn the_two_boxes_carry_their_authored_powerup_records() {
        let m = zaria();
        let boxes = level_surprises(&m.objects, false);
        assert_eq!(boxes.len(), 2, "ZARIA.01 places two boxes");
        let authored: Vec<(i32, &str, i32, i32)> = boxes
            .iter()
            .map(|b| {
                let power = m.objects[b.src_index]
                    .power
                    .as_ref()
                    .expect("the level wrote its boxes");
                (power.sample, power.effects.as_str(), power.count, power.div)
            })
            .collect();
        assert_eq!(
            authored,
            vec![(19, "CCA", 1, 1), (19, "CAFG", 1, 1)],
            "one pick each, no divisor, and the letters the level chose"
        );
        assert_eq!(
            level_surprises(&m.objects, false)
                .iter()
                .map(|b| b.charges)
                .collect::<Vec<_>>(),
            vec![1, 1],
            "and the game gives a box exactly the picks its record authored"
        );
        // The difficulty word doubles them — `0x3e657: mov ebx,[obj+0xf2];
        // add ebx,ebx` — which is the instruction book's second box.
        assert_eq!(
            level_surprises(&m.objects, true)
                .iter()
                .map(|b| b.charges)
                .collect::<Vec<_>>(),
            vec![2, 2],
            "the word doubles every box, as the original's reader does"
        );
        // And the pop a pick costs the box is the level's own `time=`
        // word, written on the box's `A_WAIT` state.
        for b in level_surprises(&m.objects, false) {
            assert!(
                (box_pop_seconds(&m.objects, b.src_index) - 0.35).abs() < 1e-6,
                "the box at ({:.0},{:.0}) pops for its own 350 ms",
                b.x,
                b.y
            );
        }
    }

    /// The cooked data is only half of it: nothing in the shipped levels
    /// says what those letters ARE, so what a box may hand over stays
    /// the instruction book's list (`powerups`), read off what the
    /// level's roster supports and not off the letters.
    #[test]
    fn the_authored_letters_are_carried_and_not_yet_believed() {
        let m = zaria();
        let letters: Vec<&str> = level_surprises(&m.objects, false)
            .iter()
            .map(|b| {
                m.objects[b.src_index]
                    .power
                    .as_ref()
                    .expect("the level wrote its boxes")
                    .effects
                    .as_str()
            })
            .collect();
        assert_eq!(
            letters,
            vec!["CCA", "CAFG"],
            "what each box may pick, as the level wrote it"
        );
        assert_eq!(
            power_effects(&m.objects),
            Effect::pool(false),
            "and the pool a box here draws from is the book's list, which is \
             what this level's roster supports — those six letters are carried \
             and not interpreted"
        );
    }

    /// The cycle the box's own record describes: `A_IDLE` answers the
    /// meet signal `K_GEN1` with `A_WAIT`, `A_WAIT` ends at `time=350`
    /// and goes back, and the pick verb spends one `count=` per meet and
    /// kills the box (`-1` in its energy) when the last one goes.
    #[test]
    fn a_box_uses_one_pick_at_a_time_and_ends_after_its_last() {
        let pop = 0.35;
        let mut box_ = SurpriseBox {
            src_index: 0,
            x: 680.0,
            y: 450.0,
            charges: 2,
            waiting: None,
        };
        box_.spend(pop);
        assert!(box_.popping(), "the meet starts its `A_WAIT`");
        assert_eq!(box_.charges, 1, "…and one pick is spent, not both");
        let mut steps = 0;
        while box_.popping() {
            assert!(!box_.tick(PHYS_DT), "a box with a charge left never ends mid-pop");
            steps += 1;
        }
        assert_eq!(
            steps,
            (pop / PHYS_DT).round() as u64,
            "…and the pop runs for the level's own 350 ms on the world's step"
        );
        assert_eq!(box_.charges, 1, "so it is ready again with one pick in it");
        box_.spend(pop);
        let mut ended = false;
        for _ in 0..(pop / PHYS_DT).round() as u64 + 1 {
            ended |= box_.tick(PHYS_DT);
        }
        assert!(ended, "the last pick's pop ends with the box gone");
        assert_eq!(box_.charges, 0, "and nothing is left in it to give");
        assert!(
            !box_.tick(PHYS_DT),
            "an empty, finished box does nothing at all, however often he reaches it"
        );
    }

    /// The meet that pops a balloon is his box against the box of the
    /// picture the level placed — the same test as the fruit, the
    /// tools, the crown and the question-mark boxes, no smaller and no
    /// larger. The reference build read ONE point of a balloon
    /// (`pos` + 10,10); this engine asks the picture, and one of the
    /// level's own placements is what that difference costs to play.
    #[test]
    fn a_balloon_is_popped_by_its_picture_and_not_by_a_point() {
        let m = zaria();
        let balloons = level_balloons(&m.objects);
        // The one east of the three rolling stones, at (1542,272).
        let east = balloons
            .iter()
            .find(|b| b.x > 1500.0 && b.y < 300.0)
            .expect("the one past the rolling stones");
        let picture = object_picture_box(&m, &m.objects[east.src_index]).expect("its picture");
        assert_eq!(
            (picture.2 - picture.0, picture.3 - picture.1),
            (24.0, 49.0),
            "a box he can be inside, not a point"
        );

        // The level's ground, read at its columns, says the authored
        // point is met by nothing: no surface of this level runs
        // within 60 px of it — the terrace is above it, the valley
        // floor 400 px below.
        let (px, py) = (east.x + 10.0, east.y + 10.0);
        let at_point = ground_at(&m, px);
        assert!(
            at_point.iter().all(|y| (y - py).abs() > 60.0),
            "nothing stands at the point: {at_point:?}"
        );
        // …and the surface the PICTURE hangs under ends one body's
        // height above its top: the ledge at (1402..1546, y≈231),
        // whose east end is 4 px inside the picture's own column.
        // Stepping off that ledge, he falls into the picture — that is
        // the meet the level placed, and the point asked past it.
        let ledge = ground_at(&m, picture.0 + 4.0)
            .into_iter()
            .filter(|y| *y < picture.1)
            .max_by(|a, b| a.total_cmp(b))
            .expect("the ledge it hangs under");
        assert!(
            picture.1 - ledge <= 41.0,
            "the drop off the ledge lands inside the picture: ledge {ledge}"
        );
    }

    /// The y of every ground segment of the level that runs across one
    /// column. Test-only on purpose: whether a placement can be
    /// reached is a fact about the cooked data, so it is asked of the
    /// cooked data, not of a hand-written pair of numbers.
    fn ground_at(m: &Manifest, x: f32) -> Vec<f32> {
        m.ground
            .polylines
            .iter()
            .flat_map(|poly| poly.windows(2))
            .filter_map(|s| {
                let (a, b) = (s[0], s[1]);
                let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
                if x < lo as f32 || x > hi as f32 || a.x == b.x {
                    return None;
                }
                let t = (x - a.x as f32) / (b.x - a.x) as f32;
                Some(a.y as f32 + t * (b.y - a.y) as f32)
            })
            .collect()
    }

    /// What drives a placement is decided by its record. The level's
    /// last vulture is the case that shows the difference: `SEP2`
    /// gates ONE row — its `A_DEAD`, behind `K_NEVER`, the death that
    /// holds — and the earlier reading, "any gated state makes a
    /// machine", claimed it for the set-piece machine. The draw path
    /// then asked the machine for a frame instead of the animal: the
    /// vulture stood on one still picture all through its own fight
    /// while its body went on hitting the lion. A machine is a
    /// placement whose REST state is gated, which is every real
    /// machine of this level and none of its animals.
    #[test]
    fn the_level_s_last_animal_is_never_run_as_a_machine() {
        let m = zaria();
        let machines = level_gadgets(&m.objects, &ownership(&m.objects));
        let armed = |kind: &str| {
            m.objects
                .iter()
                .enumerate()
                .any(|(i, o)| o.kind == kind && machines.iter().any(|g| g.src_index == i))
        };
        for kind in ["PALMA", "KATAPULT", "DRABINKA", "LINA", "POCISK"] {
            assert!(armed(kind), "{kind} rests behind a gate: a machine");
        }
        for kind in ["SEP", "SEP2", "NOSOROG", "RYBA", "PAJAK", "LICHA"] {
            assert!(!armed(kind), "{kind} answers through its own animal body");
        }
        let sep2 = m.objects.iter().find(|o| o.kind == "SEP2").expect("the level's last animal");
        assert!(creatures::is_actor(sep2), "and it is an animal the level placed");
        assert_eq!(
            sep2.anims.iter().find(|a| a.state == "A_ATAK").map(|a| a.timeline.len()),
            Some(12),
            "whose attack art exists and must be the thing drawn"
        );
    }

    /// What "answers through its own animal body" costs for the fish:
    /// the lake's `RYBA` records carry `damage=` and ONE art state,
    /// `A_RUN`. No attack state means no rows to spend the authored
    /// bite in, which is why the engine asks the body instead
    /// (`Creature::bites_on_contact`). Read from the data, because that
    /// rule is only right while the data stays this shape.
    /// Read from the cooked level, because when an animal's blow is out
    /// is its record's business and not this engine's: every animal of
    /// ZARIA.01 writes `ATC_ON`…`ATC_OFF` inside its own `A_ATAK`, and
    /// they are DIFFERENT fractions of the state — the spider's bite is
    /// the last six rows of twelve, the sep's rows 5…10 of twelve, the
    /// louse's rows 4…8 of eight, the rhino's rows 4…8 of nine. One
    /// shape cannot serve all of them, and the one this engine invented
    /// opened the spider's hit half a second before its art was out.
    #[test]
    fn the_level_s_animals_arm_their_bites_in_their_own_rows() {
        let m = zaria();
        let windows = |kind: &str| -> Vec<(usize, usize)> {
            m.objects
                .iter()
                .filter(|o| o.kind == kind)
                .map(|o| {
                    o.anims
                        .iter()
                        .find(|a| a.state == "A_ATAK")
                        .and_then(|a| a.atc.first().copied())
                        .unwrap_or_else(|| panic!("{kind}'s attack state arms no window"))
                })
                .collect()
        };
        for (kind, want) in [
            ("PAJAK", (6, 11)),
            ("SEP", (4, 9)),
            ("SEP2", (4, 9)),
            ("LICHA", (3, 7)),
            ("NOSOROG", (3, 7)),
        ] {
            let got = windows(kind);
            assert!(
                !got.is_empty() && got.iter().all(|w| *w == want),
                "{kind} arms {got:?}, its record writes {want:?}"
            );
        }
    }

    #[test]
    fn the_level_s_fish_have_authored_damage_and_no_attack_state() {
        let m = zaria();
        let fish: Vec<&PlacedObject> =
            m.objects.iter().filter(|o| creatures::is_swimmer(o)).collect();
        assert_eq!(fish.len(), 2, "the level places two, in its pool");
        for o in &fish {
            assert!(o.damage.is_some_and(|d| d > 0), "{} bites", o.kind);
            assert!(
                o.anims.iter().all(|a| a.state != "A_ATAK"),
                "{} has no attack rows to spend it in",
                o.kind
            );
        }
    }

    /// The picture authored inside an animal's own record is that animal's
    /// — the rhino's armour. Read as a placement of its own, its numbers
    /// put it at the world corner (20,29), 1700 px from the animal it
    /// belongs to. This is the cooked half of that; the draw half is the
    /// `--shot` check recorded in README.
    #[test]
    fn the_rhino_s_armour_is_authored_inside_the_rhino() {
        let m = zaria();
        let rhino = m
            .objects
            .iter()
            .find(|o| o.kind == "NOSOROG")
            .expect("ZARIA.01 places a rhino");
        let pics: Vec<(usize, &PlacedObject)> = attached_pictures(&m, rhino).collect();
        assert_eq!(pics.len(), 1, "and it carries exactly its own armour");
        let pic = pics[0].1;
        assert_eq!(
            (pic.pos.x, pic.pos.y),
            (rhino.pos.x + 20, rhino.pos.y + 29),
            "at the authored offset from the animal, not at the world corner"
        );
        assert_eq!(pic.attached_to, Some(rhino.pos), "and it says whose it is");
        assert_eq!(
            attached_pictures(&m, m.objects.iter().find(|o| o.kind == "SEP").unwrap())
                .count(),
            0,
            "a bird's carried body is ammunition, not a picture it leaves behind"
        );
        assert_eq!(
            m.objects.iter().filter(|o| o.attached_to.is_some()).count(),
            3,
            "one image and the two bodies the level's birds carry — nothing else re-parented"
        );
    }

    /// Where that picture belongs. The animal it is written under WALKS —
    /// the rhino patrols `bounds=1680,1950` from the post at 1700 — so
    /// the one place the picture can mean anything for the rest of the
    /// level is where the animal fell. And its place is the one its own
    /// death art draws: `A_DEAD` throws the body off and leaves the
    /// armour on the ground, and the picture's art sits pixel-for-pixel
    /// at (24, 66) inside frame 9 of `nosorog_0004` — the LAST frame
    /// that draws it, a 116x98 frame anchored bottom-centre, which puts
    /// that armour at the animal's feet, its 92 px of art spanning
    /// body-centre −34…+58 unmirrored. That is exactly what anchoring
    /// the picture at its own registration point, −20 for a
    /// left-facing animal (left edge −33) and mirrored +20 for a
    /// right-facing one (art −59…+33), draws — within a pixel, both
    /// ways, which is the authored `PICT,…,20,29` read for the facing
    /// the animal actually died in.
    #[test]
    fn the_rhino_s_picture_is_left_where_its_own_death_art_lays_it() {
        let m = zaria();
        let rhino = m
            .objects
            .iter()
            .find(|o| o.kind == "NOSOROG")
            .expect("ZARIA.01 places a rhino");
        let (pic_i, pic) = attached_pictures(&m, rhino).next().expect("and its own picture");
        assert_eq!(
            rhino.bounds,
            Some([1680, 1950]),
            "and the animal it belongs to walks a 270 px beat"
        );

        // While it walks the draw path holds nothing, so the picture is
        // not in the frame at all.
        assert_eq!(left_behind_at(&[], pic_i), None);

        // Beaten at the far end of that beat, lying where ITS FEET
        // stood, facing left: the picture lands as the last frame that
        // draws it draws it — at the feet' level, not at the absolute
        // height the line names.
        let (beaten_at, feet) = (1_930.0, 660.0);
        assert_eq!(
            left_behind_at(&[(pic_i, beaten_at, feet, Facing::Left)], pic_i),
            Some((beaten_at, feet, Facing::Left)),
            "the picture is found by the animal that carried it"
        );
        assert_eq!(
            left_behind_at(&[(pic_i + 1, beaten_at, feet, Facing::Left)], pic_i),
            None,
            "and by no other"
        );
        let (x, y, flipped) =
            fallen_picture_place(pic, beaten_at, feet, Facing::Left).expect("its own sheet");
        assert_eq!(
            x,
            beaten_at - 20.0,
            "left-facing draws the authored art as written — and its authored 20 px \
             to the LEFT, where the death frames put the armour; +20 is its back"
        );
        assert!(!flipped, "and unmirrored, exactly as those frames draw it");
        assert_eq!(y, feet, "bottom at the feet the body fell at, on any ground");
        assert_ne!(
            x, pic.pos.x as f32,
            "not at the coordinates its line names — that post is 230 px away"
        );
        let (x, _, flipped) =
            fallen_picture_place(pic, beaten_at, feet, Facing::Right).expect("the other face");
        assert_eq!(x, beaten_at + 20.0, "right-facing mirrors the whole of it");
        assert!(flipped, "and draws the armour mirrored, as the death frames do");
    }

    #[test]
    fn every_lion_state_names_a_sheet_the_cook_actually_writes() {
        // A name the cook never wrote silently falls back to the walk
        // art (`lion_sheet`'s last `or_else`) — and that is exactly how
        // "squatting not work" happened: LookDown was mapped to
        // `look_down` while the cooked sheet is `look_dn`, so the
        // crouch drew a standing walk. Every state, with both hands
        // empty and the packa held, must name a sheet of this level.
        let m = zaria();
        let names: Vec<&str> = m.sheets.iter().map(|s| s.name.as_str()).collect();
        for action in [
            Action::Walk,
            Action::Idle,
            Action::Air,
            Action::Climb,
            Action::LookUp,
            Action::LookDown,
            Action::Pry,
            Action::Chisel,
            Action::Dive,
            Action::DiveOut,
            Action::Departure,
            Action::Hit,
            Action::FightEnd,
            Action::Fight,
            Action::FightDown,
            Action::FightUp,
        ] {
            for held in [None, Some(ItemKind::Packa), Some(ItemKind::Machete)] {
                let sheet = lion_sheet_name(action, false, held);
                assert!(names.contains(&sheet), "{action:?} holding {held:?}: no sheet {sheet}");
            }
        }
        assert_eq!(
            lion_sheet_name(Action::LookDown, false, None),
            "look_dn",
            "the squat draws the crouch art, not the walk it once fell back to"
        );
    }

    #[test]
    fn the_way_out_of_the_water_is_the_only_lion_sheet_drawn_left_facing() {
        // Every other sheet of the lion's is drawn right-facing, so he
        // flips when he faces left — and since `A_WPAD` writes no direction
        // of its own, the fall in draws whichever way he was going.
        for sheet in
            ["walk", "idle", "jump", "climb", "climb_r", "look_up", "look_dn", "stone", "wet"]
        {
            assert!(lion_mirrored(sheet, Facing::Left), "{sheet}: flips when he faces left");
            assert!(!lion_mirrored(sheet, Facing::Right), "{sheet}: as authored when he faces right");
        }
        // `dry` is the exception: its frames put his muzzle on the LEFT of
        // each one, and `A_WYJSCIE` turns him left, so it is drawn as
        // authored then and mirrored only against that turn.
        assert!(!lion_mirrored("dry", Facing::Left), "the way out: as authored, facing left");
        assert!(lion_mirrored("dry", Facing::Right), "the way out: mirrored if he faces right");
    }

    fn wf(water_line: Option<i32>, h: u32) -> ll_cook::manifest::SpriteFrame {
        ll_cook::manifest::SpriteFrame {
            x: 0,
            y: 0,
            w: 10,
            h,
            anchor: ll_cook::manifest::PointI32 { x: 5, y: h as i32 },
            source_anchor: ll_cook::manifest::PointI32 { x: 5, y: 5 },
            water_line,
        }
    }

    #[test]
    fn water_track_interpolates_the_dive_between_rings() {
        // Ring at 93, a ring-less dive segment (the art has no water
        // there), then a ring at 15: the dive gets a virtual water
        // line that steps smoothly from one real ring to the next.
        let frames = vec![
            wf(Some(93), 100),
            wf(None, 16),
            wf(None, 20),
            wf(Some(15), 22),
        ];
        assert_eq!(water_track(&frames), vec![93, 67, 41, 15]);
    }

    #[test]
    fn water_track_holds_edges_and_falls_back_to_feet() {
        let frames = vec![wf(None, 10), wf(Some(20), 22), wf(None, 12)];
        assert_eq!(water_track(&frames), vec![20, 20, 20], "no interpolation past the ends");
        let dry = vec![wf(None, 13), wf(None, 20)];
        assert_eq!(water_track(&dry), vec![12, 19], "no rings at all: foot lines");
    }

    /// The taller leap the player asked for (2026-12-01: "fishes should
    /// jumb bit higher") is a stretch of the art's OWN rise, not a new
    /// animation: the lift is a fraction of the frame's ring row, so the
    /// top of each of the level's two leaps gains over twenty px while the
    /// frames that hold the fish at the surface — most of its loop — are
    /// not moved at all.
    #[test]
    fn the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not() {
        let m = zaria();
        let mut sheets = 0;
        for obj in m.objects.iter().filter(|o| creatures::is_swimmer(o)) {
            for anim in &obj.anims {
                let Some(sheet) = m.sheets.iter().find(|s| s.name == anim.sheet) else {
                    continue;
                };
                let track = water_track(&sheet.frames);
                let rest = *track.iter().min().expect("a swimmer sits at the surface");
                let apex = *track.iter().max().expect("a swimmer leaps");
                assert!(
                    swimmer_lift_px(rest) <= 2.5,
                    "{}: the fish at its own surface (ring {rest}) must not move",
                    sheet.name
                );
                assert!(
                    (swimmer_lift_px(apex) - apex as f32 * SWIMMER_LEAP_STRETCH).abs() < 0.01,
                    "{}: the top of its leap (ring {apex}) is stretched by the constant",
                    sheet.name
                );
                assert!(
                    swimmer_lift_px(apex) >= 20.0,
                    "{}: a {} px leap must visibly gain height, not {:.1}",
                    sheet.name,
                    apex,
                    swimmer_lift_px(apex)
                );
                sheets += 1;
            }
        }
        assert!(sheets >= 2, "both of the level's fish are checked");
        assert_eq!(swimmer_lift_px(0), 0.0, "a frame with no rise above the line lifts nothing");
        assert_eq!(swimmer_lift_px(-4), 0.0, "and one drawn below it lifts nothing");
    }

    /// And the taller leap must not lift the water with it (the user,
    /// same day, on the first version of this: "with fish high water
    /// discharge point is above water"). The ring row IS the surface —
    /// the splash the artist painted at it, the very ellipse the cook read
    /// as `water_line` — so the frame is split there: everything above the
    /// row rises with the leap, the row and what it paints stay exactly
    /// where the placement put them.
    #[test]
    fn the_fish_s_own_splash_stays_at_the_water_while_its_body_rises() {
        let f = wf(Some(94), 100);
        let parts = swimmer_parts(&f, 94, 10.0, 680.0);
        assert_eq!(parts.len(), 2, "the body and the surface are drawn apart");
        assert_eq!(parts[0].src, [0, 0, 10, 94], "the body is the rows above the ring");
        assert!(
            (parts[0].y - (680.0 - 94.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
            "and it is lifted with the leap: {}",
            parts[0].y
        );
        assert_eq!(parts[1].src, [0, 94, 10, 6], "the surface is the ring row and below it");
        assert_eq!(parts[1].anchor, [5, 0], "placed by its own top row, the ring itself");
        assert_eq!(parts[1].y, 680.0, "and that row never moves");

        // A frame at the surface has nothing above the line to lift, and
        // a frame whose ring is at its foot is all body: the split keeps
        // every one of its rows exactly once.
        let flat = swimmer_parts(&wf(Some(0), 13), 0, 0.0, 680.0);
        assert_eq!(flat.len(), 1, "nothing above the line to lift");
        assert_eq!(flat[0].src, [0, 0, 10, 13], "the whole frame at the line");
        assert_eq!(flat[0].y, 680.0, "and the surface never moves");
        let deep = swimmer_parts(&wf(None, 13), 20, 0.0, 680.0);
        assert_eq!(deep.len(), 1, "a ring past the foot: no surface slice to leave");
        assert_eq!(deep[0].src, [0, 0, 10, 13], "such a frame is drawn as one piece");
        assert_eq!(deep[0].anchor, [5, 20], "pinned by the virtual ring, as it always was");
        assert!(
            (deep[0].y - (680.0 - 20.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
            "and lifted by the rise that ring stands at, not by its own height: {}",
            deep[0].y
        );

        // Over the level's own fish: every row of every frame is still
        // drawn exactly once, and the row that paints the surface stays
        // on the water in every one of its frames.
        let m = zaria();
        let mut ringed = 0;
        for obj in m.objects.iter().filter(|o| creatures::is_swimmer(o)) {
            for anim in &obj.anims {
                let Some(sheet) = m.sheets.iter().find(|s| s.name == anim.sheet) else {
                    continue;
                };
                let track = water_track(&sheet.frames);
                for (i, f) in sheet.frames.iter().enumerate() {
                    let parts = swimmer_parts(f, track[i], 0.0, 680.0);
                    let mut rows: Vec<(u32, u32)> =
                        parts.iter().map(|p| (p.src[1], p.src[3])).collect();
                    rows.sort();
                    let mut at = f.y;
                    for (start, len) in rows {
                        assert_eq!(start, at, "{} frame {i}: rows tiled once, no gap", sheet.name);
                        at += len;
                    }
                    assert_eq!(at, f.y + f.h, "{} frame {i}: every row drawn once", sheet.name);
                    if f.water_line == Some(track[i]) && track[i] < f.h as i32 {
                        assert!(
                            parts.iter().any(|p| p.src[1] == f.y + f.water_line.unwrap() as u32
                                && p.anchor[1] == 0
                                && p.y == 680.0),
                            "{} frame {i}: its own surface row must not move",
                            sheet.name
                        );
                        ringed += 1;
                    }
                }
            }
        }
        assert!(ringed >= 20, "the frames that paint the surface are checked: {ringed}");
    }

    // A box like the stowed ladder's art at (180, 510).
    const LADDER: (f32, f32, f32, f32) = (190.0, 512.0, 232.0, 560.0);

    fn lion_on_ladder() -> Lion {
        Lion::new(210.0, 540.0)
    }

    #[test]
    fn a_walking_or_jumping_lion_never_triggers_the_ladder() {
        let lion = lion_on_ladder();
        assert!(!lion.launched);
        assert!(
            !gadget_touches("DRABINKA", LADDER, &lion),
            "body contact on the ground or from a plain jump must not unroll it"
        );

        // Even mid-jump past it: same answer.
        let mut jumping = lion_on_ladder();
        jumping.vy = -500.0;
        assert!(!gadget_touches("DRABINKA", LADDER, &jumping));
    }

    // A rope box like the stowed LINA's art at (525, 525).
    const ROPE: (f32, f32, f32, f32) = (541.0, 532.0, 565.0, 600.0);

    #[test]
    fn a_plain_jump_drops_the_rope_the_ladder_stays_stowed() {
        // The rope hangs over the route: tapping it on the way past
        // (no launch arc) is exactly what unrolls it. The ladder, at
        // the same spot in the same jump, does NOT move.
        let mut jumping = Lion::new(550.0, 590.0);
        jumping.vy = -300.0;
        assert!(!jumping.launched);
        assert!(gadget_touches("LINA", ROPE, &jumping));
        assert!(!gadget_touches("DRABINKA", LADDER, &jumping));
    }

    #[test]
    fn only_the_catapult_launch_arc_unrolls_the_ladder() {
        let mut lion = lion_on_ladder();
        lion.launch(gadgets::FLING_VELOCITY, gadgets::FLING_DRIFT_X);
        assert!(lion.launched, "the fling marks the arc");
        assert!(gadget_touches("DRABINKA", LADDER, &lion));
    }

    #[test]
    fn the_catapult_needs_a_landing_from_above() {
        let cat = (293.0, 566.0, 329.0, 642.0);
        let mut falling = Lion::new(310.0, 580.0); // feet just past the top edge
        falling.vy = 300.0;
        assert!(gadget_touches("KATAPULT", cat, &falling));
        let rising = Lion::new(310.0, 580.0);
        assert!(
            !gadget_touches("KATAPULT", cat, &rising),
            "running into the plant from the side does nothing"
        );
    }

    // The mid-map PALMA at (820,435): its unmirrored rest-frame art
    // box — the same geometry `gadget_box` yields and the renderer
    // draws. (The other two palms are the MIRRORED `palml` variant;
    // their boxes live on the other side of `pos`, see the
    // mirror test below.)
    const PALMA_BOX: (f32, f32, f32, f32) = (826.0, 447.0, 920.0, 551.0);

    #[test]
    fn the_palm_sway_starts_on_real_contact_not_near_it() {
        // Feet still above the crown: the old 58 px halo would have
        // rustled it already — now nothing happens until he touches.
        let above = Lion::new(873.0, 400.0);
        assert!(!gadget_touches("PALMA", PALMA_BOX, &above));
        // Just short of the crown's side: the old 25 px slack would
        // have answered too.
        let beside = Lion::new(960.0, 500.0);
        assert!(!gadget_touches("PALMA", PALMA_BOX, &beside));
        // A real brush starts it.
        let brushing = Lion::new(873.0, 460.0);
        assert!(gadget_touches("PALMA", PALMA_BOX, &brushing));
    }

    #[test]
    fn a_mirrored_frame_s_box_sits_on_the_other_side_of_its_position() {
        // The `palma_palm` rest frame: 94x104 anchored at (-6,-12),
        // and the `palml` placement at (965,335) drawn flipped.
        let pos = ll_cook::manifest::PointI32 { x: 965, y: 335 };
        let f = ll_cook::manifest::SpriteFrame {
            x: 0,
            y: 0,
            w: 94,
            h: 104,
            anchor: ll_cook::manifest::PointI32 { x: 47, y: 52 },
            source_anchor: ll_cook::manifest::PointI32 { x: -6, y: -12 },
            water_line: None,
        };
        assert_eq!(frame_box(pos, &f, false), (971.0, 347.0, 1065.0, 451.0));
        assert_eq!(frame_box(pos, &f, true), (865.0, 347.0, 959.0, 451.0));
        // The authored crown line (885,380)-(947,380) for this
        // placement lies inside the MIRRORED box — physics that
        // ignored the flip missed the drawn palm by ~100 px, which
        // is why only the first, unmirrored palm ever reacted.
        let flip = frame_box(pos, &f, true);
        assert!(flip.0 < 885.0 && 947.0 < flip.2);
    }

    #[test]
    fn spawn_arg_parses_a_world_point() {
        // `--spawn X,Y` lets a scenario start anywhere — the parser
        // accepts clean and spaced points, rejects everything else.
        assert_eq!(parse_xy("940,508"), Ok((940, 508)));
        assert_eq!(parse_xy(" -12, 690 "), Ok((-12, 690)));
        assert!(parse_xy("940").is_err());
        assert!(parse_xy("a,b").is_err());
    }

    /// A PALMA placement as the cook writes it — only the fields the
    /// ordering rule reads matter; the rest are inert.
    /// The test view (`--no-bg`, `B`) drops the painted scenery along
    /// with the backdrop layers, and nothing that the lion can stand on,
    /// take or use — including the backdrop art ZARIA.01 places as
    /// objects (`pict_plan*`) and its leaf clusters (`pict_lisc0`).
    #[test]
    fn painted_scenery_drops_out_but_every_interactable_stays() {
        let placed = |kind: &str| ll_cook::manifest::PlacedObject {
            kind: kind.into(),
            ..palm_at(0, [(0, 0), (1, 0)])
        };
        for kind in ["PICT", "ANIBACK", "ANITAB"] {
            assert!(is_decor(&placed(kind)), "{kind} is painted scenery");
        }
        for kind in [
            "PALMA",    // the pond platforms, and the fruit hangs on them
            "KORONA",   // a crown line: ground
            "WODA",     // the swimmers' lane
            "POCISK",
            "GRABOBJ",
            "KAMIEN",
            "GWIAZDKI", // a pickup's own sparkles
            "DRABINKA",
            "LINA",
            "KATAPULT",
            "LICHA",
            "RYBA",
            "PAJAK",
        ] {
            assert!(!is_decor(&placed(kind)), "{kind} belongs to the gameplay");
        }
    }

    fn palm_at(x: i32, crown: [(i32, i32); 2]) -> ll_cook::manifest::PlacedObject {
        let pt = |p: (i32, i32)| ll_cook::manifest::PointI32 { x: p.0, y: p.1 };
        ll_cook::manifest::PlacedObject {
            kind: "PALMA".into(),
            pos: ll_cook::manifest::PointI32 { x, y: 0 },
            raw: false,
            collision: crown.map(pt).to_vec(),
            anims: Vec::new(),
            bounds: None,
            scope: Vec::new(),
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: None,
            group: None,
            attached_to: None,
            plane: None,
            params: vec![],
        }
    }

    #[test]
    fn every_authored_palm_crown_is_ground() {
        // All THREE ZARIA.01 palms carry authored crown lines, and
        // all three hold the lion — the crowns ARE the pond route
        // (549 rock -> 475 -> 380 -> 320).
        let objects = [
            palm_at(820, [(838, 475), (900, 475)]),
            palm_at(965, [(885, 380), (947, 380)]),
            palm_at(1010, [(930, 320), (992, 320)]),
        ];
        let crowns = palm_crowns(&objects);
        assert_eq!(crowns.len(), 3, "every authored crown becomes terrain");
        assert_eq!(
            crowns[1],
            vec![
                ll_cook::manifest::PointI32 { x: 885, y: 380 },
                ll_cook::manifest::PointI32 { x: 947, y: 380 },
            ]
        );
        // A palm without an authored line contributes no platform.
        let mut bare = palm_at(700, [(1, 2), (3, 4)]);
        bare.collision = Vec::new();
        assert!(
            palm_crowns(std::slice::from_ref(&bare)).is_empty(),
            "no crown line, no platform"
        );
    }

    fn plan(w: u32, h: u32, scroll: [u32; 2]) -> BakedLayer {
        BakedLayer {
            name: "plan".into(),
            z: 0,
            png: String::new(),
            size: ll_cook::manifest::SizeU32 { w, h },
            scroll,
        }
    }

    /// ZARIA.01 says which of its planes its own animals ride:
    /// `plany=T|TA|TALAB` over `tlo=plan3,plan2,plan1` and
    /// `animacje=ani3.des,ani2.des,ani1.des`, which puts `ANI3.DES` —
    /// the background snake at (1613,415) and the web at (1280,390) —
    /// on layer 1, the mid plan, while everything the lion can meet
    /// rides the world. The cook keeps that; the engine then draws a
    /// plane's objects with the plane, at the level's own law:
    /// `1613 - 0.85·camera`, which is what the reference build measures
    /// for the snake — not at its raw coordinates, which left it
    /// hanging in the air above the rhino.
    #[test]
    fn the_background_animals_ride_the_plane_the_level_put_them_on() {
        let m = zaria();
        for x in [1613, 1280] {
            let o = m
                .objects
                .iter()
                .find(|o| o.kind == "ANIBACK" && o.pos.x == x)
                .expect("ZARIA.01 places both background animals");
            assert_eq!(rides_a_plane(&m.layers, o), Some(1), "ANI3.DES = cell 0 = the mid plan");
        }
        for kind in ["NOSOROG", "SEP2", "KORONA", "PALMA", "BAL"] {
            let o = m.objects.iter().find(|o| o.kind == kind).expect("placed by the level");
            assert_eq!(rides_a_plane(&m.layers, o), None, "{kind} rides the world");
        }

        // The drift itself, on the mid plan's authored 85/66.
        let cam = FollowCam::new(1700.0, 640.0, 340.0, 250.0, 2240.0, 700.0);
        let (dx, dy) = plane_shift(&m.layers[1], &cam);
        assert!(
            (dx - cam.left * 0.15).abs() < 0.01,
            "the mid plan lags the camera by 15% sideways"
        );
        assert!((dy - cam.top * 0.34).abs() < 0.01, "and by 34% up and down");
        // Composed: screen position = authored - 0.85·camera, the law
        // the reference build reads off the film for this one object.
        let screen_x = 1613.0 + dx - cam.left;
        assert!(
            (screen_x - (1613.0 - 0.85 * cam.left)).abs() < 0.01,
            "the snake stands where the level put it on its plane"
        );
        // The world plane adds nothing.
        assert_eq!(plane_shift(&m.layers[2], &cam), (0.0, 0.0));
    }

    /// ZARIA.01's own `speed=39,40;85,66;100,100`: every plan moves at
    /// its authored percent, so the backdrop drifts relative to the
    /// player on both axes — and the main backdrop (100,100) stays
    /// pinned to the world where it stands.
    #[test]
    fn each_plan_drifts_at_its_authored_percent() {
        let (ww, wh) = (2240.0, 700.0);
        let (far, main) = (plan(960, 475, [39, 40]), plan(2240, 700, [100, 100]));
        let from = FollowCam::new(600.0, 640.0, 640.0, 360.0, ww, wh);
        let to = FollowCam::new(1600.0, 200.0, 640.0, 360.0, ww, wh);
        let (dx, dy) = (to.left - from.left, to.top - from.top);
        assert!(dx > 0.0 && dy < 0.0, "the test camera moved right and up");

        for (layer, px) in [(&far, 0.39), (&main, 1.0)] {
            let (x0, _) = backdrop_anchor(layer, &from, wh);
            let (x1, _) = backdrop_anchor(layer, &to, wh);
            // Screen-relative, the layer follows the camera at its percent.
            let drift = (x1 - x0) - dx;
            assert!(
                (drift + dx * px).abs() < 0.01,
                "{} drifted {drift}, expected {}",
                layer.name,
                -dx * px
            );
        }
    }

    /// The vertical half of the same authored pair: where a plan has
    /// room to move, it drifts up and down at its percent (85,66 does
    /// here) — that is what makes the backdrop answer all four
    /// directions, not only the sideways scroll. On screen it must lag
    /// the camera at exactly 66%.
    #[test]
    fn a_plan_with_room_drifts_vertically_at_its_percent_too() {
        let (ww, wh) = (2240.0, 700.0);
        let mid = plan(960, 600, [85, 66]);
        // Cameras low in the level, where the mid plan is not held by
        // the never-uncovers-the-top rule.
        let from = FollowCam::new(600.0, 700.0, 640.0, 360.0, ww, wh);
        let to = FollowCam::new(600.0, 416.0, 640.0, 360.0, ww, wh);
        assert!(to.top < from.top, "the test camera moved up");
        let dy = to.top - from.top;

        let s0 = backdrop_anchor(&mid, &from, wh).1 - from.top;
        let s1 = backdrop_anchor(&mid, &to, wh).1 - to.top;
        assert!(
            ((s1 - s0) + dy * 0.66).abs() < 0.01,
            "the mid plan must lag the camera vertically at 66%: got {}, wanted {}",
            s1 - s0,
            -dy * 0.66
        );
    }

    /// A backdrop never leaves the view uncovered, whichever way the
    /// camera went: the tiles always span it sideways, and no layer
    /// starts below the top edge.
    #[test]
    fn backdrops_always_cover_the_view() {
        let (ww, wh) = (2240.0, 700.0);
        let plans = [plan(960, 475, [39, 40]), plan(960, 600, [85, 66])];
        for (tx, ty) in [
            (0.0, 700.0),    // bottom-left corner of the level
            (2240.0, 0.0),   // top-right corner
            (1120.0, 350.0), // mid-air centre
        ] {
            let cam = FollowCam::new(tx, ty, 640.0, 360.0, ww, wh);
            for layer in &plans {
                let tiles = backdrop_tiles(layer, &cam, wh);
                assert!(!tiles.is_empty(), "no tiles drawn for {}", layer.name);
                let left = tiles.iter().map(|t| t[0]).fold(f32::MAX, f32::min);
                let right = tiles
                    .iter()
                    .map(|t| t[0] + layer.size.w as f32)
                    .fold(0.0, f32::max);
                let top = tiles.iter().map(|t| t[1]).fold(f32::MAX, f32::min);
                assert!(
                    left <= cam.left + 0.01 && right >= cam.left + cam.view_w - 0.01,
                    "{} must span the view sideways",
                    layer.name
                );
                assert!(top <= cam.top + 0.01, "{} must not uncover the top", layer.name);
            }
        }
    }

    /// With the backdrops off the ground IS the level, so its lines have
    /// to be solid: every step of a slope covered, nothing drawn off the
    /// line. One rectangle per endpoint pair — the old draw — turns a
    /// slope into a filled block instead.
    #[test]
    fn ground_lines_are_solid_along_a_slope() {
        let pt = |x: i32, y: i32| ll_cook::manifest::PointI32 { x, y };
        let rects = ground_line_rects(&[vec![pt(0, 100), pt(40, 120), pt(40, 150)]]);
        // Every column of the slope has a cell, and that cell sits on the
        // line it belongs to.
        for x in 0..=40 {
            let cell = rects
                .iter()
                .find(|r| r[0] <= x as f32 && r[0] + r[2] > x as f32 && r[3] == 1.0);
            let Some([_, y, ..]) = cell else {
                panic!("gap in the line at x={x}");
            };
            let want = 100.0 + 20.0 * (x as f32 / 40.0);
            assert!((y - want).abs() <= 1.0, "cell at x={x} sits at {y}, off the line ({want})");
        }
        // Same down a vertical run.
        for y in 120..150 {
            assert!(
                rects.iter().any(|r| r[2] == 1.0 && r[1] <= y as f32 && r[1] + r[3] > y as f32),
                "gap in the vertical run at y={y}"
            );
        }
        // A flat run stays one rectangle — no need to walk it.
        let flat = ground_line_rects(&[vec![pt(0, 100), pt(300, 100)]]);
        assert_eq!(flat.len(), 1, "an axis-aligned run is one rectangle");
        assert_eq!(flat[0], [0.0, 100.0, 300.0, 1.0]);
    }

    #[test]
    fn a_column_of_water_is_tiled_from_its_own_repeat_at_any_scroll() {
        // The authored STRUMIEN strip and the repeat its art actually
        // repeats at (measured from the sheet; mechanics names it).
        const H: u32 = 349;
        const P: u32 = 27;
        assert_eq!(mechanics::COLUMN_PATTERN_PX, P);
        assert_eq!(mechanics::COLUMN_SPEED_PX_PER_S, P as f32 * 6.0);

        for scroll in [0.0f32, 0.4, 1.0, 37.7, 348.9, 349.0, 1_000.3, -25.0] {
            let mut pieces = column_pieces(H, P, scroll);
            pieces.sort_by(|a, b| a.2.total_cmp(&b.2));
            let mut at = 0.0f32;
            for (row, rows, dy) in pieces {
                assert!(
                    (dy - at).abs() < 0.001,
                    "scroll {scroll}: the column is left open at y={at}..{dy}"
                );
                assert!(
                    row + rows <= P,
                    "scroll {scroll}: source rows {row}..{} leave the strip's repeat",
                    row + rows
                );
                at = dy + rows as f32;
            }
            assert!(
                (at - H as f32).abs() < 0.001,
                "scroll {scroll}: the column is not covered (stopped at {at})"
            );
        }

        // A whole repeat of scroll is the same picture: the wrap happens
        // at the distance the art repeats at, so it cannot show.
        assert_eq!(column_pieces(H, P, P as f32), column_pieces(H, P, 0.0));
        assert_eq!(
            column_pieces(H, P, 1_000.3),
            column_pieces(H, P, 1_000.3 - 37.0 * P as f32)
        );
        // The water runs DOWN the column: one more pixel of scroll
        // shows, at every height, the row of the repeat that was one
        // pixel ABOVE that height before.
        let at0 = column_pieces(H, P, 0.0);
        assert_eq!(column_row_at(&at0, 0), 0, "no scroll draws the repeat from its top");
        for y in [1u32, 7, 26, 27, 100, H - 1] {
            let s1 = column_pieces(H, P, 1.0);
            assert_eq!(
                column_row_at(&s1, y),
                column_row_at(&at0, y - 1),
                "scroll +1 must carry the pattern down to y={y}, not up"
            );
        }
        // A frame shorter than the repeat still draws its whole box.
        let short = column_pieces(4, P, 13.0);
        assert_eq!(short.iter().map(|p| p.1).sum::<u32>(), 4);
    }

    /// A scripted scenario ends on exactly one step — the end of its
    /// last segment plus the 2 s settle — and the loop and `done()` read
    /// that same number. They used to answer the question separately,
    /// and the run then stopped one step short of the scripted end on
    /// some frames: two runs of one scenario, same `--steps`, ended with
    /// the lion 0.2 px apart.
    #[test]
    fn a_scripted_scenario_ends_on_one_exact_step() {
        let sc = Script::parse("e,e,x1.2,i0.2,x,i2").unwrap();
        let end = sc.end_tick();
        assert_eq!(SCRIPT_SETTLE_TICKS, 2 * 120, "2 s of the fixed step");
        assert_eq!(
            sim_target(None, Some(&sc)),
            end + SCRIPT_SETTLE_TICKS,
            "the settle is 2 s of the fixed step — a COUNT, and this is \
             the ONLY stop (the float form `2.0 / PHYS_DT as u64` truncates \
             to 239 and cut the scenario a tick short)"
        );
        assert_eq!(
            sim_target(Some(&1100), Some(&sc)),
            1100,
            "--steps wins, and it is the step the run stops ON"
        );
        assert_eq!(sim_target(None, None), u64::MAX, "playing has no end");
    }

    /// Which row of the strip's repeat a column tiling shows at height
    /// `y` inside the column's box.
    fn column_row_at(pieces: &[(u32, u32, f32)], y: u32) -> u32 {
        pieces
            .iter()
            .find(|(_, rows, dy)| *dy as u32 <= y && y < *dy as u32 + *rows)
            .map(|(row, ..)| *row)
            .expect("the column is drawn at every height")
    }

    /// The one pass that sorts placements (P0 characterization for the
    /// classification pass P1 asks for): scenery kinds come FIRST, and
    /// each group keeps the order the manifest writes — the overlap of
    /// the level's art is a property of the data, not of the sort.
    #[test]
    fn the_draw_order_puts_scenery_behind_and_keeps_authored_order() {
        let m = zaria();
        let back = m.objects.iter().filter(|o| is_backdrop(o)).count();
        assert!(
            back > 0 && back < m.objects.len(),
            "the real bundle has scenery and actors both"
        );
        let order = draw_order(&m.objects);
        let mut same = order.clone();
        same.sort();
        assert_eq!(
            same,
            (0..m.objects.len()).collect::<Vec<usize>>(),
            "one entry per placement"
        );
        let flags: Vec<bool> = order.iter().map(|&i| is_backdrop(&m.objects[i])).collect();
        let cut = flags.iter().position(|b| !*b).expect("an interactive placement");
        assert!(
            flags[..cut].iter().all(|b| *b) && flags[cut..].iter().all(|b| !*b),
            "backdrops keep the front; none slips in behind the actors"
        );
        for w in order.windows(2) {
            let (a, b) = (w[0], w[1]);
            if is_backdrop(&m.objects[a]) == is_backdrop(&m.objects[b]) {
                assert!(a < b, "inside a group the manifest's own order stands");
            }
        }
    }

    /// Belt art in hand, or nothing to say: skip like the ll_render
    /// offscreen tests skip without an adapter. The device stays alive
    /// with the returned assets — the TexIds are its ids.
    fn belt_bundle() -> Option<(Renderer, assets::LevelAssets)> {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            return None;
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let level = assets::load(&mut renderer, &dir).expect("the cooked bundle loads");
        Some((renderer, level))
    }

    /// The P3 review's boundary, pinned: a `--steps` run whose last
    /// step is exactly the tick the level's ending starts on must NOT
    /// let go of the window mid-departure. The code this guards
    /// against is a stale mirror: `done()` asks `ending_level()`, and
    /// what it must read is where the lion stands NOW — the code
    /// before the state machine re-probed the lion live at that read.
    /// `frame` re-syncs right after `physics_tick` for exactly this;
    /// here the pair (departing lion, `LevelEnd`) and `done()`'s
    /// answer are asked directly. No window, no device, no level.
    #[test]
    fn a_departure_started_inside_the_last_step_is_not_cut_short() {
        let mut game = Game::empty(Args::parse_from(["ll-game", "--steps", "120", "--mute"]));
        let mut lion = Lion::new(0.0, 0.0);
        assert!(lion.start_departure(40), "the level's end starts");
        game.world.lion = Some(lion);
        // The state mid-frame: the departure began INSIDE the physics
        // loop this frame, so the run has only the frame-top mirror.
        game.run = RunState::Playing;
        game.sync_run_state();
        assert!(
            matches!(game.run, RunState::LevelEnd { asked: false, film: None }),
            "the mirror follows the lion, not the frame boundary"
        );
        game.phys_steps = 120; // the run's boundary tick has passed
        assert!(!game.done(), "the level's own ending outranks the step count");
    }

    /// The menu is the catalog (P5 task 2, the catalog law): the
    /// rows are exactly the listed levels — names, bundles, cards —
    /// in the order the file has them, and the cursor's law is the
    /// `menu` module's. Built through the real renderer only to
    /// upload the cards; the list itself never touches them.
    #[test]
    fn the_menu_rows_are_exactly_the_registered_levels() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // the card uploads need an adapter, like `belt_bundle`
        };
        // The catalog is read where it stands — the workspace root,
        // the same cwd every recipe and the game itself run from.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let catalog = levels::Catalog::load().expect("the shipped catalog loads");
        let expected: Vec<(&str, &str)> =
            catalog.levels.iter().map(|l| (l.slug.as_str(), l.name.as_str())).collect();
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        let RunState::Menu(m) = &game.run else {
            panic!("a bare launch stands on the menu");
        };
        let got: Vec<(&str, &str)> =
            m.entries.iter().map(|e| (e.slug.as_str(), e.name.as_str())).collect();
        assert_eq!(got, expected, "implemented means listed");
        assert!(m.cards.iter().all(|c| c.is_some()), "the shipped levels carry their own pictures");
        // And the cursor walks them (the `menu` law, on the real list):
        // wrapping the list's length exactly once stands back at the start.
        game.menu_cursor(false);
        game.menu_cursor(true);
        let RunState::Menu(m) = &game.run else { panic!("still the menu") };
        assert_eq!(m.cursor, 0, "wrapping an equal number of times is standing still");
    }

    /// P5 task 1's promise end to end (offscreen, real renderer):
    /// the menu's answer to its confirm key is a PLAYING level —
    /// `World::load` through the standing window side, and the run
    /// put on it, exactly the two calls `a_level_comes_and_goes…`
    /// pinned as the level switch.
    #[test]
    fn a_menu_confirmation_starts_a_playing_level() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        game.show_menu();
        assert!(matches!(game.run, RunState::Menu(_)), "no level yet");
        game.start_selected();
        assert!(
            matches!(game.run, RunState::TitleCard(_) | RunState::Playing),
            "the asked level stands, framed by its own card"
        );
        assert!(game.world.level.is_some() && game.world.lion.is_some(), "the level is the run's now");
    }

    /// The chain edge of a death-out (P5, the v0.2 acceptance): the
    /// LAST deflation the interface counts ends on the MAIN MENU —
    /// the mirror, not a bypass. And the other law, kept on purpose:
    /// a measured run frames nothing and just stops the count, so
    /// every pinned scenario stays the picture it was.
    #[test]
    fn the_last_deflation_hands_the_window_to_the_main_menu() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(
            game.start_level("ZARIA.01", std::path::Path::new("assets_cooked/zaria-01")),
            "the level stands"
        );
        // The last life is spent and its cut has run its length: the
        // mirror's `Deflating → !deflating` edge with the count at zero.
        game.world.lives = 0;
        game.run = RunState::Deflating;
        game.sync_run_state();
        assert!(
            matches!(game.run, RunState::Menu(_)),
            "losing ALL lives brings up the MAIN MENU"
        );
        // And the measured half of the law: a run with a step target
        // frames no menu — the count simply stops and the run goes on.
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return;
        };
        let mut measured = Game::empty(Args::parse_from(["ll-game", "--mute", "--steps", "10"]));
        measured.app.renderer = Some(renderer);
        assert!(measured.start_level("ZARIA.01", std::path::Path::new("assets_cooked/zaria-01")));
        measured.world.lives = 0;
        measured.run = RunState::Deflating;
        measured.sync_run_state();
        assert!(
            matches!(measured.run, RunState::Playing),
            "a measured run keeps its old honest half"
        );
    }

    /// The chain edge of a win, with only one level registered (P5):
    /// the ending has been seen, the catalog lists nothing after
    /// ZARIA.01, so the MAIN MENU takes the run — the journal's
    /// "Skipped until the menu and ZARIA.02 exist", now answered by
    /// the half that exists. (The catalog's ORDER itself — next for
    /// first, none for last — is the `levels::next` unit test.)
    #[test]
    fn a_finished_level_with_no_next_returns_to_the_menu() {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level("ZARIA.01", std::path::Path::new("assets_cooked/zaria-01")));
        game.level_chain_on();
        assert!(
            matches!(game.run, RunState::Menu(_)),
            "no next in the catalog: the menu lists what CAN be played"
        );
        // And the menu it returns to still works: the same level the
        // run just finished stands there, startable again.
        game.start_selected();
        assert!(
            matches!(game.run, RunState::TitleCard(_) | RunState::Playing),
            "the menu a win returns to is a real menu"
        );
    }

    /// The frame belongs to the game starting itself and to nothing
    /// else: every aimed or bounded launch keeps the chain it has
    /// always had — including `--frames`, the wall-clock bound, a
    /// measurement like `--steps` whose counter only advances on the
    /// world path.
    #[test]
    fn only_the_game_starting_itself_opens_with_the_frame() {
        let framed = |extra: &[&str]| {
            opens_with_the_frame(&Args::parse_from(
                std::iter::once("ll-game").chain(extra.iter().copied()),
            ))
        };
        assert!(framed(&[]), "a bare launch is the game starting itself");
        for aimed in [
            ["--level", "zaria-01"].as_slice(),
            &["--assets", "somewhere"],
            &["--shot", "1,1"],
            &["--script", "i1"],
            &["--steps", "1"],
            &["--frames", "1"],
        ] {
            assert!(!framed(aimed), "{aimed:?} names its own chain");
        }
    }

    /// The chain's END is the menu (the exit phrase's middle edge,
    /// not a dead file): with a `--data` whose one boot screen does
    /// not parse, the screen is passed over with a word and the
    /// chain's end stands the menu over the catalog.
    #[test]
    fn the_end_of_the_boot_chain_is_the_menu() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::env::set_current_dir(&root).expect("run from the workspace root");
        let dir = std::env::temp_dir().join("leo-bogus-boot-chain");
        std::fs::create_dir_all(&dir).expect("a temp data dir");
        std::fs::write(dir.join("LOGO.IS"), b"not a film").expect("write the bogus screen");
        let mut game = Game::empty(Args::parse_from([
            "ll-game",
            "--mute",
            "--data",
            dir.to_str().unwrap(),
        ]));
        game.start_boot_screens();
        assert!(
            matches!(game.run, RunState::Menu(_)),
            "the unparseable screen is passed over and the menu stands"
        );
    }

    /// P3's Exit, made checkable: a level comes and goes while the
    /// window is nowhere in the picture. `World::load` asks a
    /// renderer and a zoom — not an `App`, not a window — and the
    /// second load is the point: the first `World` owned nothing the
    /// next one needs. A level switch (the menu, P5) is exactly these
    /// two calls with the window standing outside them.
    #[test]
    fn a_level_comes_and_goes_with_the_window_nowhere_in_it() {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        // `--mute`: loading a level opens its sound bank like the
        // game does; a unit test has no business asking for a device.
        let args =
            Args::parse_from(["ll-game", "--assets", dir.to_str().unwrap(), "--mute"]);
        let first =
            World::load(&args, Launch::default().zoom, &Audio::default(), &mut renderer)
                .expect("the level loads offscreen");
        assert!(first.level.is_some() && first.lion.is_some() && first.terrain.is_some());
        assert!(!first.creatures.is_empty(), "the level's animals come with it");
        let animals = first.creatures.len();
        drop(first);
        let again = World::load(&args, Launch::default().zoom, &Audio::default(), &mut renderer)
            .expect("a second load through the SAME renderer");
        assert_eq!(again.creatures.len(), animals, "one level reads the same every time");
        // And the renderer stands on, ready for the next picture.
        let _keep = renderer.upload_rgba("the-renderer-stands", 1, 1, &[0, 0, 0, 255]);
    }

    /// The belt law as a list (P0 characterization for the present
    /// module): the head first, then the lives digits, the corner slot
    /// LAST — later = on top is list position, so everything authored
    /// for the right half of the screen forms a suffix. The head is the
    /// energy meter (first frame at full, last at empty), lives are one
    /// frame per digit, the bowl is one more entry of the equipment
    /// cycle. And the launch's default share: authored px against
    /// HALF the authored screen (`config::DEFAULT_HUD_SCALE`),
    /// identical at any view size.
    #[test]
    fn the_belt_draws_head_lives_then_the_slot_at_half_the_authored_share() {
        let Some((_device, level)) = belt_bundle() else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let cam = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0);
        let scale = cam.view_w / 320.0 * 0.5;
        let inv = Inventory::starting();
        let sprites = hud_sprites(&inv, &level, &cam, ENERGY_AT_START, 5, config::DEFAULT_HUD_SCALE);
        assert!(!sprites.is_empty(), "the belt draws from the real bundle");
        let right = |s: &Sprite| s.dst[0] >= cam.left + cam.view_w / 2.0;
        let flags: Vec<bool> = sprites.iter().map(right).collect();
        let cut = flags
            .iter()
            .position(|r| *r)
            .expect("the held tool draws in the right corner");
        assert!(
            flags[..cut].iter().all(|r| !*r) && flags[cut..].iter().all(|r| *r),
            "the right half of the belt is a suffix: head and lives first, slot last"
        );
        for s in &sprites {
            assert!(
                (s.dst[2] - s.src[2] as f32 * scale).abs() < 0.01
                    && (s.dst[3] - s.src[3] as f32 * scale).abs() < 0.01,
                "every belt piece rides at the half-screen scale, whatever the view"
            );
        }
        let energia = level
            .manifest
            .sheets
            .iter()
            .find(|s| s.name == "hud_energia")
            .expect("the belt names its head sheet");
        assert_eq!(
            sprites[0].src,
            [energia.frames[0].x, energia.frames[0].y, energia.frames[0].w, energia.frames[0].h],
            "full energy is the sheet's first frame"
        );
        let drained = hud_sprites(&inv, &level, &cam, 0.0, 5, config::DEFAULT_HUD_SCALE);
        let last = energia.frames.last().expect("the meter has frames");
        assert_eq!(
            drained[0].src,
            [last.x, last.y, last.w, last.h],
            "an empty lion is the meter's last frame"
        );
        let twelve = hud_sprites(&inv, &level, &cam, ENERGY_AT_START, 12, config::DEFAULT_HUD_SCALE);
        assert_eq!(
            twelve.iter().filter(|s| !right(s)).count(),
            1 + 2,
            "the head and two digits for a two-digit lives count"
        );
        let mut fruit = Inventory::starting();
        fruit.add(ItemKind::Coconut);
        for _ in 0..8 {
            if fruit.selected() == Some(ItemKind::Coconut) {
                break;
            }
            fruit.cycle_selected();
        }
        assert_eq!(
            fruit.selected(),
            Some(ItemKind::Coconut),
            "the bowl is one more entry of the cycle, never an override"
        );
        let with_fruit = hud_sprites(&fruit, &level, &cam, ENERGY_AT_START, 5, config::DEFAULT_HUD_SCALE);
        assert_eq!(
            with_fruit.iter().filter(|s| right(s)).count(),
            1 + 2,
            "the slot is the bowl plus its zero-padded count"
        );
    }

    /// The launch's `hud_scale` IS the belt's share of the screen:
    /// at double the share every piece measures twice as wide —
    /// its distance from its corner doubles with it, because the
    /// whole placement math runs through one scale.
    #[test]
    fn a_launch_hud_scale_scales_the_belt() {
        let Some((_device, level)) = belt_bundle() else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let cam = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0);
        let inv = Inventory::starting();
        let base = hud_sprites(&inv, &level, &cam, ENERGY_AT_START, 5, config::DEFAULT_HUD_SCALE);
        let big =
            hud_sprites(&inv, &level, &cam, ENERGY_AT_START, 5, config::DEFAULT_HUD_SCALE * 2.0);
        assert_eq!(base.len(), big.len(), "the same belt, only bigger");
        for (a, b) in base.iter().zip(&big) {
            assert_eq!(a.src, b.src, "every piece stays itself");
            assert!(
                (b.dst[2] - a.dst[2] * 2.0).abs() < 0.01
                    && (b.dst[3] - a.dst[3] * 2.0).abs() < 0.01,
                "measure and corner-distance both double"
            );
        }
    }

    /// The deflated life's list: black the WHOLE view first, then the
    /// cut's frame over it (the picture is a black screen, the cut is
    /// what rides on it). And a placement at rest asks its own first
    /// state's sheet at the frame the draw path passes — the art stays
    /// the level's. Both need the bundle's art: skip without an adapter.
    #[test]
    fn the_deflation_blacks_out_before_its_cut_and_a_placement_asks_its_rest_frame() {
        let Some((mut renderer, level)) = belt_bundle() else {
            eprintln!("skip: no GPU adapter for the level's art");
            return;
        };
        let black = renderer.upload_rgba("black-test", 1, 1, &[0, 0, 0, 255]);
        let out = death_screen_sprites(&level, Some(black), &[(0, 0)], 0, 0.0, 640.0, 360.0);
        assert_eq!(out.len(), 2, "the black, then the cut on top of it");
        assert_eq!(out[0].src, [0, 0, 1, 1]);
        assert_eq!(out[0].dst, [0.0, 0.0, 640.0, 360.0], "black is the whole view");
        let death = level
            .manifest
            .sheets
            .iter()
            .find(|s| s.name == "death")
            .expect("the bundle carries the death cut");
        let f = death.frames.first().expect("the cut has frames");
        assert_eq!(out[1].src, [f.x, f.y, f.w, f.h]);
        let palm = level
            .manifest
            .objects
            .iter()
            .find(|o| o.kind == "PALMA" && !o.anims.is_empty())
            .expect("the level plants palms");
        let spr = object_sprite(&level, palm, 0, false).expect("the palm's art is in the bundle");
        let sheet = level
            .manifest
            .sheets
            .iter()
            .find(|s| s.name == palm.anims[0].sheet)
            .expect("the state names its sheet");
        let rest = sheet.frames.first().expect("the sheet has a first frame");
        assert_eq!(
            spr.src,
            [rest.x, rest.y, rest.w, rest.h],
            "the rest picture comes from the placement's own state sheet"
        );
    }
}
