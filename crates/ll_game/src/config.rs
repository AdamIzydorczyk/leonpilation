//! The launch configuration as data (docs/archive/REFACTOR-PLAN.md P4 task 2).
//! Every knob a run starts with resolves in ONE place, in ONE order: the code's
//! default first, then the `--config` file, then the command line — a flag
//! always wins, and a key nobody names keeps its default. The key map's own
//! vocabulary (what an action is called, what a key name parses to) is
//! `keymap`'s; the FILE lives here.
//!
//! The launch surface itself lives here too: `Args`, the truth of every
//! flag of `ll-game`, with its value parsers and the spawn choice
//! (`spawn_point`). What the flags mean for a run is the CLI reference
//! in `docs/testing-and-harness.md`; this is the code they land in.
//! (This block was the head of the binary root until 2026-12-01.)
//!
//! The game's properties (the feel constants and their kind) join
//! the same order one layer further: code default < the global
//! properties file (`config/game.ron`) < the per-level section of
//! `config/levels.ron` < the command line (`--tune`) — the table,
//! the files' shape and the reversal of the older "law, not config"
//! rule are `tunables`' and the dated JOURNAL entry of 2026-12-02.
//! What stays out on purpose: per-level LAW (a level's water speed,
//! its death line) is the level's own `manifest.ron` section, not a
//! properties file — a level runs the same for every player who
//! asks for it, and the cooked bundle is the one authored source
//! for those numbers.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::Parser;
use winit::keyboard::KeyCode;

use crate::assets::LevelAssets;
use crate::items::ItemKind;
use crate::keymap::{self, KeyAction};
use crate::powerups::Effect;
use crate::sound;
use crate::tunables::{self, PropValue, Tunables};

#[derive(Clone, Parser)]
#[command(name = "ll-game", about = "Lew Leon engine — ZARIA.01 vertical slice")]
pub struct Args {
    /// Cooked level bundle directory, raw: a bundle registered or
    /// not (the harness's door). The one level this game used to
    /// default to lives in the catalog now — `--level` picks a slug
    /// from `config/catalog.ron`, and silence takes that
    /// file's own default (`levels`). An `--assets` given here wins
    /// over both.
    #[arg(long)]
    pub(crate) assets: Option<PathBuf>,
    /// Which registered level to run: a slug from
    /// `config/catalog.ron`. Unknown slugs are refused with
    /// the names the catalog does have.
    #[arg(long, value_name = "SLUG")]
    pub(crate) level: Option<String>,
    /// NOT a flag — the launch's answer, kept beside the bundle it
    /// resolved to: which listed level this run stands on, by its
    /// slug. `run()` stamps it once, `start_level` restamps it
    /// whenever the game itself moves to another level, and it is
    /// `None` for a raw `--assets` bundle the catalog does not list.
    /// The level chain follows THIS, because a level has one identity
    /// however the spelling of its bundle's path changed (`levels`).
    #[arg(skip)]
    pub(crate) slug: Option<String>,
    /// The game's own source-data directory, where the boot screens
    /// (`LOGO.IS`, `PRAWA.IS`, `INTRO_P.IS` — `menu::chain`) stand as
    /// raw films. Since the screens bundle is cooked
    /// (`ll-cook screens`, 2026-12-03) this is the FALLBACK for the
    /// media that belongs to the game rather than to a level: the
    /// launch reads that bundle — `--screens` — first, and only
    /// without it falls back to these raw originals, which are a
    /// gitignored local copy of the game (docs/provenance.md has their
    /// hashes). On a machine with neither, aim this at its `LEO/`
    /// directory or run with no boot screens: `--data` pointed at an
    /// empty directory runs the launch with no boot screens.
    #[arg(long, value_name = "DIR", default_value = "data", hide = true)]
    pub(crate) data: PathBuf,
    /// The cooked bundle of the media no level owns — the boot chain,
    /// the credits film, and from the same bundle the map's pictures:
    /// the one place the launch reads the game's own screens (`menu`).
    /// It is carried like any other bundle, so a clone has them; aim
    /// this elsewhere (or at an empty directory) to run without them.
    #[arg(long, value_name = "DIR", default_value = "assets_cooked/screens", hide = true)]
    pub(crate) screens: PathBuf,
    /// Key-map file (RON): rebinds the game's key actions by name —
    /// the actions and their shipped defaults are the data table in
    /// `keymap`, and an action the file does not name keeps its
    /// default binding. (P4: the key map is data, and this file is
    /// the door; more launch configuration arrives through the same
    /// one.)
    #[arg(long, value_name = "PATH")]
    pub(crate) config: Option<PathBuf>,
    /// Tune one game property for this run: `--tune name=value`,
    /// repeatable. The names and their kinds are the one table in
    /// `tunables`; the value a name takes overrides both properties
    /// files and both are below the code's constant (see
    /// `tunables`). An unknown name stops the launch with its own
    /// words, like every other refused input here.
    #[arg(long, value_name = "NAME=VALUE")]
    pub(crate) tune: Vec<String>,
    /// Exit after this many FRAMES shown (automated verification). The
    /// frame loop is driven by the window, so this is a wall-clock
    /// bound: what it runs is a scenario's worth of physics, give or
    /// take a frame. `--steps` is the one that pins the simulation.
    #[arg(long)]
    pub(crate) frames: Option<u64>,
    /// Exit after exactly this many physics steps of the fixed 120 Hz
    /// step. With `--script` (whose keys are read per step) that makes
    /// a scenario and its `--shot` reproducible to the frame: what the
    /// picture shows at step N is the same in every run.
    #[arg(long)]
    pub(crate) steps: Option<u64>,
    /// Initial zoom: screen pixels per world pixel. The default is
    /// `config::DEFAULT_ZOOM`; the config file's `zoom` sits between
    /// the two — a flag always wins (see `config::Launch`).
    #[arg(long)]
    pub(crate) zoom: Option<f32>,
    /// Start with the ground overlay visible.
    #[arg(long)]
    pub(crate) ground: bool,
    /// Skip the background layers (plan*/backdrop) entirely — a test
    /// aid for checking placements, collision and the ground line
    /// without anything painted behind them. `B` toggles it live.
    #[arg(long)]
    pub(crate) no_bg: bool,
    /// Leave the level's animals out of the run: none of them is armed,
    /// so nothing is drawn at their placements, nothing walks, and
    /// nothing answers the lion. A test aid for routes and gadgets —
    /// the rope, the climbs, the water — where an animal on the way is
    /// only noise; the run says how many it left off. A launch word
    /// only: never a property, never stored progress, never a level's
    /// own word. A level whose route asks for a defeated animal does not
    /// reach its end with this on, and that is the point of it.
    #[arg(long)]
    pub(crate) no_creatures: bool,
    /// Debug: synthesize walking right (no keyboard needed).
    #[arg(long, hide = true)]
    pub(crate) auto_walk: bool,
    /// Scripted input scenario for reproducible live tests (no
    /// keyboard): comma-separated steps `w<a>`/`a<a>`/`i<a>` (walk
    /// right/left/idle for <a> seconds) and `j<a>` (jump, key held
    /// <a>). Example — ride the opening catapult to the ladder:
    /// --script "w0.4,i0.2,j0.55,i2.5,w1.5". The run exits when
    /// the scenario plus a 2 s settle is done; combine with --shot
    /// to save the final frame.
    #[arg(long, value_name = "DSL")]
    pub(crate) script: Option<String>,
    /// Start the lion at this world position (feet at y) instead of
    /// the level spawn — scenario tests can begin at the interesting
    /// spot instead of replaying the whole opening chain. Combine
    /// with --script/--shot.
    #[arg(long, value_name = "X,Y", value_parser = parse_xy)]
    pub(crate) spawn: Option<(i32, i32)>,
    /// Test aid: begin the run ABOARD his own balloon at this world
    /// position (feet at y) instead of on foot at the level's opening
    /// (asked 2026-12-09: "prepare of mechanism to make possible start
    /// level in prefered state/position to not every time start from
    /// begining"). This is the level's own opening, at a spot the run
    /// names: `world::load` calls `Lion::open_ride_in_air` for it exactly
    /// as the level's first frames do, so what comes with it is the
    /// level's and unchanged — the ride's identity (`lion::load_balloon_ride`
    /// and the `lions_own` placement it carries),
    /// its records, its roof, its shell at the level's own number, the
    /// mooring and set-down laws that hang off that identity. What this
    /// asks is only WHERE the run begins, which is what `--spawn` asks on
    /// foot; the asked line is taken as given and the level's own physics
    /// answer from there. A level whose lion states author no balloon ride
    /// says so at `warn` and begins on foot where asked, like every other
    /// record this engine could not find. One run has one beginning, so
    /// this and `--spawn` refuse each other at the launch.
    #[arg(long, value_name = "X,Y", value_parser = parse_xy, conflicts_with = "spawn")]
    pub(crate) aboard: Option<(i32, i32)>,
    /// Test aid: start the level holding these things (`stick`,
    /// `pickaxe`, `machete`, `watering can`, `packa`, `coconut`,
    /// comma separated). A mechanism the level only reaches after a
    /// long walk still has to be
    /// verifiable from one command, like every other scenario here.
    #[arg(long, value_name = "ITEM", value_parser = parse_item, value_delimiter = ',', hide = true)]
    pub(crate) give: Vec<ItemKind>,
    /// Test aid: what the level's question-mark boxes hand over, named
    /// instead of drawn. A box otherwise draws at random from the
    /// effects this level can honour (`powerups::Effect::pool`), so a
    /// scenario that checks one of them asks for it by name here.
    #[arg(long, value_name = "EFFECT", value_parser = Effect::parse, hide = true)]
    pub(crate) power: Option<Effect>,
    /// Test aid: start the level under this effect instead of waiting
    /// for a box to hand it over. What an effect DOES has to be
    /// verifiable from one command like every other scenario here, and
    /// a box's draw is not a reproducible way to get one.
    #[arg(long, value_name = "EFFECT", value_parser = Effect::parse, hide = true)]
    pub(crate) under: Option<Effect>,
    /// Test aid: fix the order the question-mark boxes draw in. The
    /// draw is a seeded sequence, so a run of boxes is reproducible
    /// from the command line like every other scenario here.
    #[arg(long, value_name = "SEED", hide = true)]
    pub(crate) seed: Option<u64>,
    /// Test aid: start the level with this much life (0…100). The
    /// level's own number is its `manifest.gameplay` — every shipped
    /// level says the full 100 the original lands at level start; a
    /// balloon only answers below full, and so does the head in the
    /// interface, so the number has to be reachable from one command
    /// like every other scenario here.
    #[arg(long, value_name = "ENERGY", hide = true)]
    pub(crate) energy: Option<f32>,
    /// Test aid: start the level with this many of the lives the
    /// interface counts (the shipped count is the level's, 5), so
    /// the LAST life and the frame that follows it (P5: the main
    /// menu) are a scenario and not an errand through the level.
    /// A count past the shipped maximum (9) is taken as given; past
    /// it the level's extra-life rewards simply buy nothing, which
    /// is that law, not this flag's. The map's memory of the chapter
    /// before (`menu::carry_for`) is the other way a level starts
    /// below the shipped count, and a number given here outranks it:
    /// the command asks for one run.
    #[arg(long, value_name = "LIVES", hide = true)]
    pub(crate) lives: Option<u32>,
    /// Where the map's memory stands: the file the game's own walk
    /// writes its progress to and reads back at its start, so the map
    /// a new process opens stands where the last one left off (asked
    /// 2026-12-02: "when i exit game and back to them if i choose
    /// zaria 2 i should start with 2 lives"). `DEFAULT_SAVE` is the
    /// path when this says nothing. Only a launch that opens with the
    /// frame reads or writes it — a measured run never touches it, and
    /// pointing this at a new path is how a run declines to remember.
    #[arg(long, value_name = "PATH")]
    pub(crate) save: Option<PathBuf>,
    /// Test aid: frame the game with its title film even for a
    /// `--script`/`--steps` run, so the opening can be walked from
    /// one command without a player at the keys.
    #[arg(long, hide = true)]
    pub(crate) films_always: bool,
    /// Test aid: how fast the water of a running fall runs down its
    /// column, px/s — game feel is judged in the window, so it is
    /// settable from the command line. The level's own number is its
    /// `manifest.gameplay` (cooked at the art's own pattern,
    /// `mechanics::COLUMN_SPEED_PX_PER_S`); this asks for one run.
    #[arg(long, value_name = "PX_PER_S", hide = true)]
    pub(crate) water_speed: Option<f32>,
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
    pub(crate) dry_falls: Option<bool>,
    /// Test aid: start the level with its ladders and ropes already let
    /// down — the state the level's own trigger reaches (the fling onto
    /// the opening ladder, a jump to a hanging rope). Climbing a rung has
    /// to be checkable from one command like every other part of this
    /// level, and on ZARIA.01 the route to the first rung runs through
    /// the catapult. The level can say so itself
    /// (`manifest.gameplay.climbs_down`); this asks for one run, and
    /// `--climbs-down false` declines a level that did say it.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "true")]
    pub(crate) climbs_down: Option<bool>,
    /// The game's difficulty word, set. The original doubles every
    /// question-mark box's authored `count=` when it is set
    /// (`0x3e64e: mov eax,ds:0xa9ab4; test eax,eax; 0x3e657: add
    /// ebx,ebx` — the flag is read out of the game's settings at
    /// `0x5e75b`), and the instruction book's line for it is "on the
    /// easy setting a box gives a second time". The OPCJE screen can
    /// set the word too (2026-12-02); this asks for one run from the
    /// command, `--easy false` declines a level that did, and the
    /// screen's toggle lands on the same live word.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "true")]
    pub(crate) easy: Option<bool>,
    /// Render one full-world still (every layer, object, the lion) to a
    /// PNG and exit — no window, for checking placement.
    #[arg(long, value_name = "PATH")]
    pub(crate) shot: Option<PathBuf>,
    /// With --shot: advance the creature simulation this many seconds
    /// before capturing, to check movement headlessly.
    #[arg(long, default_value_t = 0.0)]
    pub(crate) sim: f32,
    /// No sound. The level's own samples play through the machine's
    /// output device by default, and a scenario run in a loop from the
    /// shell does not have to be heard four times to be checked: this
    /// is the switch for that, and it is also what a machine with no
    /// output device gets anyway.
    #[arg(long)]
    pub(crate) mute: bool,
    /// The map's temporary word: every chapter the CATALOG lists answers
    /// as if the run had won its way to it (asked 2026-12-02: "add
    /// option to unlock all temporarly by command/property"). It
    /// changes no stored progress — the run's memory stays the run's —
    /// and it compiles nothing: a chapter this engine has not built
    /// still answers that it is not built. `--unlock-all` asks it; a
    /// `--config` file may name `unlock_all` instead.
    #[arg(long)]
    pub(crate) unlock_all: bool,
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
    pub(crate) world_view: bool,
    /// Test aid: ask the window for this size instead of 1280×720. The
    /// game's picture is 16:9 whatever shape the window has, so a
    /// window of another shape (a fullscreen on a 16:10 panel, the
    /// case the user reported) has to be reachable from one command to
    /// be checked. With `--shot` the saved frame is then the WHOLE
    /// window — the picture and the black margin beside it — because
    /// that margin is what such a check is about.
    #[arg(long, value_name = "W,H", value_parser = parse_wh, hide = true)]
    pub(crate) window: Option<(u32, u32)>,
}

/// `--window W,H` value parser.
fn parse_wh(value: &str) -> Result<(u32, u32), String> {
    let (width, height) = value.split_once(',').ok_or_else(|| "expected W,H".to_owned())?;
    let (width, height) =
        (width.trim().parse::<u32>().map_err(|_| "bad W")?, height.trim().parse::<u32>().map_err(|_| "bad H")?);
    if width < 64 || height < 64 {
        return Err("the window is at least 64x64".to_owned());
    }
    Ok((width, height))
}

/// `--spawn X,Y` value parser.
fn parse_xy(value: &str) -> Result<(i32, i32), String> {
    let (left, top) = value.split_once(',').ok_or_else(|| "expected X,Y".to_owned())?;
    Ok((left.trim().parse().map_err(|_| "bad X")?, top.trim().parse().map_err(|_| "bad Y")?))
}

/// `--give` value parser: the things the lion can be given, by the name
/// the HUD shows them under — the tools, and the fruit he throws.
fn parse_item(asked: &str) -> Result<ItemKind, String> {
    [ItemKind::Machete, ItemKind::Packa, ItemKind::Pickaxe, ItemKind::Stick, ItemKind::WateringCan, ItemKind::Coconut]
        .into_iter()
        .find(|item| item.label().eq_ignore_ascii_case(asked))
        .ok_or_else(|| format!("unknown tool {asked}"))
}

/// Where the lion starts: the spot the run named — `--spawn`, on foot,
/// or `--aboard`, in his balloon (`world::load` opens the ride there) —
/// scenario tests begin at the spot under test instead of replaying the
/// opening chain — or the authored level spawn. Both words name ONE spot:
/// a ride carries him, so the position of the run and the position of the
/// balloon are the same question, which is why the launch refuses to be
/// asked two of them.
pub(crate) fn spawn_point(args: &Args, level: &LevelAssets) -> (f32, f32) {
    args.spawn.or(args.aboard).map_or_else(
        || {
            let spawn = &level.manifest.level.spawn;
            (spawn.left as f32, spawn.top as f32)
        },
        |(left, top)| (left as f32, top as f32),
    )
}

impl Args {
    /// The bundle this run loads, always resolved by the time
    /// anything reads it: `--assets` as given, or the catalog's
    /// answer (`levels`) stamped by `run`.
    pub(crate) fn bundle(&self) -> &std::path::Path {
        self.assets.as_deref().expect("the launch resolves the level before anything loads one")
    }
}

/// What every mixed sample is multiplied by, and the concurrent
/// voice bound. A mixer with no launch input (`Mixer::new`,
/// `Audio::default`) sits at `sound`'s shipped defaults; `merge`
/// fills anything the file names over them.
#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    /// What every mixed sample is multiplied by.
    pub master: f32,
    /// Concurrent voices before the oldest gives way.
    pub voices: usize,
}

impl Default for Audio {
    fn default() -> Self {
        Self { master: sound::MASTER, voices: sound::MAX_VOICES }
    }
}

/// What a run runs by: every launch knob, already resolved through
/// the order above. Built once (`Launch::resolve`), read by the parts
/// that honour them — `App` (window, zoom), `sound` (audio), the
/// presentation (HUD scale), the flow (the beats), `on_key` (the
/// rebindings).
#[derive(Clone)]
pub struct Launch {
    /// A window of another shape than the picture's, or `None` for
    /// the default. The game's picture keeps ITS 16:9 shape either
    /// way; this only asks what panel to draw it into.
    pub window: Option<(u32, u32)>,
    /// Screen pixels per world pixel, the zoom the run starts at.
    pub zoom: f32,
    pub audio: Audio,
    /// How big the authored HUD sits in the picture (see
    /// `DEFAULT_HUD_SCALE`).
    pub hud_scale: f32,
    /// How long the level's title card stands before the level is
    /// handed the window (see `DEFAULT_TITLE_BEAT`).
    pub title_beat: f32,
    /// The least time the level's ENDING film stays up before a key
    /// may end it (see `DEFAULT_ENDING_BEAT`).
    pub ending_beat: f64,
    /// Actions whose keys the file named, ready for `KeyMap::rebind`.
    pub rebindings: BTreeMap<KeyAction, Vec<KeyCode>>,
    /// The game's properties below the level layer: the code's
    /// constants with the global properties file applied. The
    /// per-level section and the `--tune` flags sit on top of this
    /// at the level's load — `tunables::resolve_for`.
    pub tunables: Tunables,
    /// The `--tune` flags, name-ordered, replayed last (above the
    /// per-level section, which cannot override a flag).
    pub tune_flags: BTreeMap<String, PropValue>,
    /// The map's temporary word (see `Args::unlock_all`): every listed
    /// chapter answers as if reached, for this run only. Nothing under
    /// the code's named properties — it is a launch knob like the
    /// window shape, not a level tunable.
    pub unlock_all: bool,
}

/// The map's memory stands here when `--save` says nothing else: a
/// file the game writes for itself, beside the other local roots this
/// repository does not carry (`data/`, `assets_cooked/`). Nothing here
/// authored it and nothing here pins its bytes — it is what the run
/// did, and a clone without one simply starts at the beginning.
pub const DEFAULT_SAVE: &str = "saves/progress.ron";

/// The default frame is 1280×720 — exactly the picture's shape, so
/// normally no margin is ever drawn. A window of another shape
/// (`--window`, or the file's `window` section) is how the letterbox
/// is checked, and what a fullscreen on a panel of another shape
/// becomes.
pub const DEFAULT_WINDOW: (u32, u32) = (1280, 720);

/// The starting zoom — screen pixels per world pixel. The zoom keys
/// step from here through the ladder in `view::view_key` (`--world-view`
/// makes them idle).
pub const DEFAULT_ZOOM: f32 = 2.0;

/// How big the HUD sits, as a share of the 320-px screen its art was
/// authored for. The belt is authored for the original's full 320-px
/// screen, but this game's view shows 320 world px at 6× zoom only —
/// at the playing zooms the belt at 1:1 with that screen fills a
/// third of the picture. The user, 2026-11-30: "hud is too big in
/// current resolution, should be scaled down" — so the default is
/// HALF the authored share: the panel and the head keep their
/// authored shape and proportions at half their share of the
/// picture, the same at every window size and zoom.
pub const DEFAULT_HUD_SCALE: f32 = 0.5;

/// The beat the green title card is held before the level is handed
/// the window — long enough to read the chapter's name. This
/// engine's number, not a record's (nothing in the data says how
/// long the original held its card); any key cuts it short, as it
/// does every authored cut here.
pub const DEFAULT_TITLE_BEAT: f32 = 4.0;

/// The least time the level's ENDING film stays up before a key may
/// end it. It begins seconds after a fight the player is still keyed
/// up in, and it is the level's last picture, so it gets seen for a
/// beat first. This engine's number, not a record's.
pub const DEFAULT_ENDING_BEAT: f64 = 2.0;

impl Default for Launch {
    fn default() -> Self {
        Self {
            window: None,
            zoom: DEFAULT_ZOOM,
            audio: Audio::default(),
            hud_scale: DEFAULT_HUD_SCALE,
            title_beat: DEFAULT_TITLE_BEAT,
            ending_beat: DEFAULT_ENDING_BEAT,
            rebindings: BTreeMap::new(),
            tunables: Tunables::default(),
            tune_flags: BTreeMap::new(),
            unlock_all: false,
        }
    }
}

impl Launch {
    /// Resolve everything: read the `--config` file if one was asked
    /// for, then merge (default → file → command line). A file that
    /// cannot be honoured stops the launch with its own words.
    pub fn resolve(args: &Args) -> Result<Self, String> {
        let file = match &args.config {
            Some(path) => {
                let text = std::fs::read_to_string(path).map_err(|cause| format!("{}: {cause}", path.display()))?;
                parse_file(&text)?
            }
            None => ConfigFile::default(),
        };
        // The properties layers the launch can already know: the
        // global file, and the flags (validated against the table
        // now, so a bad one stops the launch rather than the load).
        let props = tunables::read_global_file()?;
        let mut tune_flags = BTreeMap::new();
        for flag in &args.tune {
            let (name, value) = tunables::parse_flag(flag)?;
            tune_flags.insert(name, value);
        }
        Ok(merge(args, &file, &props, tune_flags))
    }
}

/// The merge itself, apart from any disk: what the command line left
/// unnamed the file may name, and what neither names keeps the code
/// default — and the properties base is the code's constants with
/// the global properties layer applied (the per-level section and
/// the flags above it are `tunables::resolve_for`'s, at the load).
fn merge(
    args: &Args,
    file: &ConfigFile,
    props: &BTreeMap<String, PropValue>,
    tune_flags: BTreeMap<String, PropValue>,
) -> Launch {
    let mut tune = Tunables::default();
    tunables::apply_layer(&mut tune, props).expect("resolve validated the global layer");
    let audio_defaults = Audio::default();
    let audio = match &file.audio {
        Some(file_audio) => Audio {
            master: file_audio.master.unwrap_or(audio_defaults.master),
            voices: file_audio.voices.unwrap_or(audio_defaults.voices),
        },
        None => audio_defaults,
    };
    Launch {
        window: args.window.or_else(|| file.window.as_ref().map(|window| (window.width, window.height))),
        zoom: args.zoom.or(file.zoom).unwrap_or(DEFAULT_ZOOM),
        audio,
        hud_scale: file.hud_scale.unwrap_or(DEFAULT_HUD_SCALE),
        title_beat: file.title_beat.unwrap_or(DEFAULT_TITLE_BEAT),
        ending_beat: file.ending_beat.unwrap_or(DEFAULT_ENDING_BEAT),
        rebindings: keymap::parse_binding_map(&file.bindings).expect("parse_file already parsed the bindings"),
        tunables: tune,
        tune_flags,
        unlock_all: args.unlock_all || file.unlock_all.unwrap_or(false),
    }
}

/// The `--config` file's shape, in RON. Every section is optional —
/// naming nothing changes nothing (`serde-default-compat`) — and a
/// name outside this shape is refused out loud, never guessed past
/// (`serde-deny-unknown-fields`, `api-parse-dont-validate`). The
/// file names this struct:
/// `ConfigFile(window: Some(WindowSection(width: 1600, height: 900)),
/// zoom: Some(2.0), audio: Some(AudioSection(master: Some(0.8))),
/// hud_scale: Some(0.5), title_beat: Some(4.0),
/// ending_beat: Some(2.0), unlock_all: Some(true),
/// bindings: { "jump": ["KeyJ"] })` —
/// RON spells an optional value explicitly; a section that is not
/// written at all is the same as `None`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    #[serde(default)]
    bindings: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    window: Option<WindowSection>,
    #[serde(default)]
    zoom: Option<f32>,
    #[serde(default)]
    audio: Option<AudioSection>,
    #[serde(default)]
    hud_scale: Option<f32>,
    #[serde(default)]
    title_beat: Option<f32>,
    #[serde(default)]
    ending_beat: Option<f64>,
    #[serde(default)]
    unlock_all: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WindowSection {
    width: u32,
    height: u32,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AudioSection {
    #[serde(default)]
    master: Option<f32>,
    #[serde(default)]
    voices: Option<usize>,
}

/// Parse the config text — the binding vocabulary is parsed through
/// `keymap` at the same moment, so the whole file is either honoured
/// whole or refused whole.
fn parse_file(text: &str) -> Result<ConfigFile, String> {
    let file: ConfigFile = ron::from_str(text).map_err(|cause| format!("config: {cause}"))?;
    if let Some(window) = &file.window
        && (window.width < 64 || window.height < 64)
    {
        // The same floor `--window` holds: a window asked for has to
        // be able to hold a picture.
        return Err("the window is at least 64x64".to_owned());
    }
    keymap::parse_binding_map(&file.bindings).map(|_| ())?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn args(argv: &[&str]) -> Args {
        Args::parse_from(std::iter::once("ll-game").chain(argv.iter().copied()))
    }

    /// The empty properties layers, for the merge's own tests (the
    /// files are `tunables`' tests).
    fn no_props() -> BTreeMap<String, PropValue> {
        BTreeMap::new()
    }

    /// Every default is the number the game has always run by — the
    /// file exists to change them, never to move them.
    #[test]
    fn the_defaults_are_the_shipped_numbers() {
        let merged = merge(&args(&[]), &ConfigFile::default(), &no_props(), BTreeMap::new());
        assert_eq!(merged.window, None, "the picture's own shape by default");
        assert_eq!(merged.zoom, DEFAULT_ZOOM);
        assert_eq!(merged.audio.master, sound::MASTER);
        assert_eq!(merged.audio.voices, sound::MAX_VOICES);
        assert_eq!(merged.hud_scale, DEFAULT_HUD_SCALE);
        assert_eq!(merged.title_beat, DEFAULT_TITLE_BEAT);
        assert_eq!(merged.ending_beat, DEFAULT_ENDING_BEAT);
        assert!(merged.rebindings.is_empty());
    }

    /// The order is the whole law of this module: the file fills
    /// what the command line left unnamed, and never replaces what
    /// it said.
    #[test]
    fn a_flag_outranks_the_file_and_the_file_outranks_the_default() {
        let file = parse_file(
            r#"ConfigFile(
               window: Some(WindowSection(width: 1600, height: 900)),
               zoom: Some(3.0),
               audio: Some(AudioSection(master: Some(0.25), voices: Some(4))),
               hud_scale: Some(0.75), title_beat: Some(1.5),
               ending_beat: Some(0.5))"#,
        )
        .expect("the full shape parses");
        let only_file = merge(&args(&[]), &file, &no_props(), BTreeMap::new());
        assert_eq!(only_file.window, Some((1600, 900)));
        assert_eq!(only_file.zoom, 3.0);
        assert_eq!(only_file.audio.master, 0.25);
        assert_eq!(only_file.audio.voices, 4);
        assert_eq!(only_file.hud_scale, 0.75);
        assert_eq!(only_file.title_beat, 1.5);
        assert_eq!(only_file.ending_beat, 0.5);
        let with_flags = merge(&args(&["--zoom", "4.0", "--window", "800,600"]), &file, &no_props(), BTreeMap::new());
        assert_eq!(with_flags.zoom, 4.0, "the flag wins");
        assert_eq!(with_flags.window, Some((800, 600)), "the flag wins");
        assert_eq!(with_flags.title_beat, 1.5, "what no flag speaks for, the file still fills");
    }

    /// A temporary word, both doors: `--unlock-all` says it, and a
    /// `--config` file may name `unlock_all` instead (asked
    /// 2026-12-02: "add option to unlock all temporarly by
    /// command/property"). The default is the map keeping the run's
    /// own way; either door opens it for this run only — it is a
    /// launch word, never stored progress.
    #[test]
    fn unlock_all_comes_from_the_command_or_the_file() {
        let merged = merge(&args(&[]), &ConfigFile::default(), &no_props(), BTreeMap::new());
        assert!(!merged.unlock_all, "by default the map keeps the run's own way");
        let by_flag = merge(&args(&["--unlock-all"]), &ConfigFile::default(), &no_props(), BTreeMap::new());
        assert!(by_flag.unlock_all, "the command's word opens the listed chapters");
        let file = parse_file("ConfigFile(unlock_all: Some(true))").expect("the property parses");
        let by_file = merge(&args(&[]), &file, &no_props(), BTreeMap::new());
        assert!(by_file.unlock_all, "so does the file's");
        let off = parse_file("ConfigFile(unlock_all: Some(false))").expect("a declined word parses");
        assert!(!merge(&args(&[]), &off, &no_props(), BTreeMap::new()).unlock_all, "a file may keep it closed");
    }

    /// The one file, every section, the binding vocabulary honoured
    /// beside the rest — the file is parsed whole or refused whole.
    #[test]
    fn one_config_names_everything_and_the_bindings_come_too() {
        let file =
            parse_file(r#"ConfigFile(zoom: Some(2.0), bindings: { "jump": ["KeyJ"], "use_tool": ["KeyX", "KeyC"] })"#)
                .expect("bindings ride the same file");
        let merged = merge(&args(&[]), &file, &no_props(), BTreeMap::new());
        assert_eq!(merged.rebindings.len(), 2, "both rebindings survive the merge");
        assert_eq!(merged.zoom, 2.0);
        assert_eq!(merged.audio, Audio::default(), "unnamed sections keep their defaults");
    }

    /// A file outside the shape says no: no unknown sections or
    /// keys, no tiny window, no unknown action or key. The whole
    /// vocabulary is one boundary.
    #[test]
    fn a_file_outside_the_shape_is_refused_out_loud() {
        assert!(parse_file(r#"ConfigFile(zooms: Some(2.0))"#).is_err(), "unknown key");
        assert!(
            parse_file(r#"ConfigFile(window: Some(WindowSection(width: 8, height: 600)))"#).is_err(),
            "a window that cannot hold a picture"
        );
        assert!(
            parse_file(r#"ConfigFile(audio: Some(AudioSection(vol: Some(0.5))))"#).is_err(),
            "no guessing past `vol`"
        );
        assert!(parse_file(r#"ConfigFile(bindings: { "fly": ["KeyJ"] })"#).is_err());
        assert!(parse_file(r#"ConfigFile(window: Some(WindowSection(width: 1280)))"#).is_err(), "a half window");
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
        let declined = Args::parse_from(["ll-game", "--dry-falls", "false", "--easy", "false"]);
        assert_eq!(declined.dry_falls, Some(false), "a level that said yes can be declined");
        assert_eq!(declined.easy, Some(false));
        let quiet = Args::parse_from(["ll-game"]);
        assert_eq!(quiet.dry_falls, None, "silent: the level's word answers");
        assert_eq!(quiet.climbs_down, None);
        assert_eq!(quiet.easy, None);
        assert_eq!(quiet.energy, None);
        assert_eq!(quiet.water_speed, None);
    }
}
