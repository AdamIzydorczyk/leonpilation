//! One level, owned: what this engine read out of the level's
//! records, and the running state of everything in it. `World` is
//! the unit that loads and unloads whole — `World::load` turns one
//! cooked bundle into the lion's authored states and their clocks,
//! the animals, machines and props on the map, the water and its
//! machinery; `World::boot` is the empty shape before a level is
//! read. The classification itself is `level_build`'s one pass and
//! the record readers this module calls; the window belongs to
//! `App`, the run across levels to `Game` and `flow`.
//! (This block was the middle of the binary root, beside `App`,
//! until 2026-12-01.)

use std::collections::BTreeMap;

use anyhow::Result;
use ll_cook::manifest::StateTimeline;
use ll_render::Renderer;

use crate::PRY_PUSH_ROW;
use crate::assets::{self, LevelAssets};
use crate::combat::{FightKit, load_fight};
use crate::config::{Args, Launch, spawn_point};
use crate::creatures::{self, Creature};
use crate::entities::{
    Balloon, Crown, SurpriseBox, WindUp, chisel_pass, level_balloons, level_chisel, level_crowns, level_surprises,
    load_wind_ups,
};
use crate::follow::FollowCam;
use crate::gadgets::Gadget;
use crate::items::{self, Inventory, ItemKind, WorldItem};
use crate::kind_of;
use crate::level_build::{
    Owner, actors, branch_ground, level_falls, level_gadgets, level_walls, level_water, object_animator, ownership,
    palm_platforms, split_in_the_water, throw_state_ticks, world_size,
};
use crate::lion::{self, Action, ChiselZone, Facing, FightSpec, Lion, PHYS_DT, Water};
use crate::mechanics::{self, Boulder, Supply, Waterfall};
use crate::playback::Animator;
use crate::playback::{find_timeline, look_timeline};
use crate::powerups::START_LIVES;
use crate::powerups::start_powers;
use crate::powerups::{Draw, Powers};
use crate::present::{build_water_tracks, sheet_frame};
use crate::rows;
use crate::sound;
use crate::terrain::Terrain;
use crate::thrown::{THROW_ARM, THROW_ID_BASE, ThrowRecord, Thrown};
use crate::tunables::{self, Tunables};
use crate::view::cam_view;
/// One level: everything this engine read out of the level's records —
/// the lion's authored states and their clocks, the animals, machines
/// and props placed on the map, the water and its machinery, and the
/// running state of them all. This is the unit that loads and unloads
/// as a whole (`World::load`, `World::boot`); the window it draws in
/// belongs to `App`, and the flow of the run across levels belongs to
/// `Game`.
pub(crate) struct World {
    pub(crate) level: Option<LevelAssets>,
    /// The level's own sound bank and the device it plays through
    /// (`sound`). Made when the level is made; a machine with no output
    /// device, or `--mute`, gets a quiet one, and nothing in the
    /// simulation is ever asked about it.
    pub(crate) sound: sound::Sound,
    pub(crate) lion: Option<Lion>,
    pub(crate) terrain: Option<Terrain>,
    pub(crate) cam: Option<FollowCam>,
    /// The ground the lion actually stands on (the level's polylines
    /// plus the authored palm crowns), kept for drawing as solid lines.
    pub(crate) ground_lines: Vec<Vec<ll_cook::manifest::PointI32>>,
    pub(crate) walk_timeline: Option<StateTimeline>,
    pub(crate) idle_timeline: Option<StateTimeline>,
    pub(crate) jump_timeline: Option<StateTimeline>,
    /// The lion's authored climb performances (A_WSP / A_WSP_LIN) and
    /// its authored look-up gesture (A_LOOKUP: Up held on the ground,
    /// away from a climbable, is watching — never a jump).
    pub(crate) ladder_timeline: Option<StateTimeline>,
    pub(crate) rope_timeline: Option<StateTimeline>,
    pub(crate) lookup_timeline: Option<StateTimeline>,
    pub(crate) lookdown_timeline: Option<StateTimeline>,
    /// The lion's Walkman, which only `[A_DRAP(1)]=AC_TIME` raises:
    /// `[A_TO_BOR]` sits him down, `[A_BORRING]` is the wait (the level's
    /// own word for it, and the sheet his art comes from), `[A_BOR_END]`
    /// puts it away. All three are `F=0,0 G=0,0` states whose rows are
    /// nothing but art, so their lengths ARE their rows at the clock that
    /// art plays at — and the wait has no length at all: see the `Boring`
    /// arm of `Lion::action`.
    pub(crate) walkman_sit: Option<StateTimeline>,
    pub(crate) walkman_play: Option<StateTimeline>,
    pub(crate) walkman_end: Option<StateTimeline>,
    pub(crate) walkman_sit_ticks: i64,
    pub(crate) walkman_end_ticks: i64,
    /// `[A_BORRING sample=2]` with `smpauto` on its second row: the row
    /// of this level's list it asks (`metal.wav`) and the tick of the
    /// state to ask it at. `None` once it has been asked — and one wait
    /// asks exactly once (`walkman_asked`).
    pub(crate) walkman_ask: Option<(u32, i64)>,
    pub(crate) walkman_asked: bool,
    /// The row `[A_BORRING]` asked as its SONG. Its first row writes
    /// `smp_loop 0` — the radio's tune LOOPS, from its first sample —
    /// so the ask stands, and the level's own music is OFF while it
    /// does: the level says as much itself (`VOL_MUSIC` walks 170→40
    /// down the sit and 60→190 back up the stand), and the user asked
    /// it plain (2026-11-30). `None` between waits.
    pub(crate) walkman_song: Option<u32>,
    /// How long he has stood still doing nothing, and the length of one
    /// pass of `[A_DRAP]`'s own rows — the wait `AC_TIME` ends. The level
    /// states the number — `[A_DRAP]`'s row list, whose sum
    /// `the_levels_stand_is_a_measured_wait_in_fixed_steps` pins — and
    /// this engine only reads it.
    pub(crate) standing_for: f32,
    pub(crate) standing_cycle: f32,
    /// The lion's authored stone gesture (A_KAMIEN, `seq=stone`) and
    /// the two tick counts read from its rows: how long it runs, and
    /// how far into it the art has the tool biting into the stone —
    /// that is the row where the work is actually done.
    pub(crate) pry_timeline: Option<StateTimeline>,
    pub(crate) pry_ticks: i64,
    pub(crate) pry_push_ticks: i64,
    /// The lion's authored throw (A_RZUT, `seq=throw`) with the two tick
    /// counts read from its rows: how long it runs, and how far into it
    /// its LAST row begins — the first row of the list whose art has no
    /// fruit in his hand, which is the row the fruit is let go at. The
    /// record names no release row; the picture does.
    pub(crate) throw_timeline: Option<StateTimeline>,
    pub(crate) throw_rows: i64,
    pub(crate) air_throw_timeline: Option<StateTimeline>,
    pub(crate) air_throw_rows: i64,
    pub(crate) air_throw_release_rows: i64,
    pub(crate) throw_release_rows: i64,
    /// The level's own record of the class it throws (`POCISK`): the
    /// flight state, the launch its rows write, and the smoke it turns
    /// into. None for a level that places nothing throwable.
    pub(crate) throw_record: Option<ThrowRecord>,
    /// The same class read per animal: the animals whose OWN record
    /// carried a `POCISK,…,0,0` line, and the record of the body that
    /// line is. Empty for a level whose animals carry nothing.
    pub(crate) ammo: BTreeMap<usize, ThrowRecord>,
    /// The bodies in the air this moment, fruit or egg, each with the
    /// record it flies under.
    pub(crate) thrown: Vec<Thrown>,
    /// One id per thrown body: `Creature::hit_by_lion` answers one hit
    /// per id, so one fruit reaches each animal it meets exactly once.
    pub(crate) throw_id: u32,
    /// The level's place for the pickaxe, read at load: the `KILOF_PL`
    /// box that raises the state, the `RECT` band at the top of the rock
    /// that ends it, and the step and the pass read out of the state's
    /// own rows. None for a level that places no such box. See
    /// `lion::ChiselZone`.
    pub(crate) chisel_zone: Option<ChiselZone>,
    /// The lion's authored pickaxe climb (A_KILOF, `seq=use`) and the
    /// wall-clock length of one pass of its rows.
    pub(crate) chisel_timeline: Option<StateTimeline>,
    pub(crate) chisel_seconds: f32,
    /// The lion's two authored wind-ups — the tool key answered with the
    /// tool held out at nothing (`A_KAMIEN_PR` with the stick,
    /// `A_KILOF_PR` with the pickaxe). Each is the rows of the real
    /// gesture up to the point of contact and back, on that gesture's
    /// own sheet; the map is keyed by the tool, because the tool is what
    /// the record's condition asks (`K_F3`/`K_F4`). Empty for a level
    /// whose lion script has no `_PR` state. See `lion::start_wind`.
    pub(crate) wind_ups: BTreeMap<ItemKind, WindUp>,
    /// The lion's own fight kit: every attack state his script holds —
    /// machete (`A_FIGHT` family) and packa (`A_FG_PACKA` family),
    /// each in its ground/down/up variants — with the row-derived
    /// clocks and the tick ranges of their authored `ATC_ON`…`ATC_OFF`
    /// windows, plus the recovery (`A_FIGHT_END`) and the hit
    /// reaction (`A_DOSTAL`). None for a level whose lion cannot fight.
    pub(crate) fight: Option<FightKit>,
    /// The attack running right now, with the row list and windows it
    /// was read with: the animation plays it, and the strike test reads
    /// its windows. `None` between attacks.
    pub(crate) active_fight: Option<FightSpec>,
    /// A copy of the blow the lion has ARMED for this frame, taken
    /// from `Lion::fight_blow_rows`: the picture follows the arm —
    /// full rows with the drawing-of-the-weapon opening on the first
    /// press, the cycle version without it on every cycle after —
    /// and copying is what keeps the drawer off the lion's borrow.
    pub(crate) armed_blow: Option<lion::Blow>,
    /// The hit reaction (A_DOSTAL, `seq=hit`), from the lion's own
    /// records: nine rows of 200 ms of the `hit` sheet.
    pub(crate) hit_timeline: Option<StateTimeline>,
    /// The lives the HUD counts. The original's ZARIA.01 LP frame
    /// starts at this many; a spent energy takes one, and what the
    /// number reaching zero does (the original exits the level) is
    /// still open here.
    pub(crate) lives: u32,
    /// The level's balloons (`BAL` placements, six on ZARIA.01): their
    /// points, and which have popped. The heal and pop rules are the
    /// reference build's shipped pickup path (PR-536): +32 clamped to
    /// 100, skipped at full energy — with the authored `bal_dym` pop.
    pub(crate) balloons: Vec<Balloon>,
    /// The balloons the level placed in its own water, held back while
    /// that water runs — the same law as `waiting_creatures`, and the
    /// reason it exists (the user, 2026-11-30: "baloon below water
    /// should appears after water dissapears same way like fishes and
    /// spider"). They join `balloons` when the supply is cut.
    pub(crate) waiting_balloons: Vec<Balloon>,
    /// The question-mark boxes (`SURPRISE`): authored pickups on the
    /// same pick verb as the fruit; see `entities::SurpriseBox`.
    pub(crate) surprises: Vec<SurpriseBox>,
    /// The draw those boxes hand from: which effect the next one gives
    /// (see `powerups`, where the pool and its reason are written).
    pub(crate) draw: Draw,
    /// What the lion is under right now, and how long: the effects a
    /// question-mark box handed over. See `powerups::Powers`.
    pub(crate) powers: Powers,
    /// The crowns (`KORONA`) and which have turned; see `entities::Crown`.
    pub(crate) crowns: Vec<Crown>,
    /// Where a lost life comes back: the level's start until he reaches
    /// a crown, that crown's spot afterwards. See `entities::Crown`.
    pub(crate) checkpoint: (f32, f32),
    /// The boulder the current gesture is working on, released at
    /// `pry_push_ticks`; nothing while no gesture is running.
    pub(crate) pry_target: Option<usize>,
    /// The level's water, read at load: its `DRECT` region with the row
    /// lengths of the two states its own lion script runs in it, and what
    /// the exit state commands (`pos 1020,692`, `ldir`). None for a level
    /// that places no water box. See `lion::Water`.
    pub(crate) water_box: Option<Water>,
    /// The lion's authored water states (A_WPAD `seq=wet`, A_WYJSCIE
    /// `seq=dry`).
    pub(crate) dive_timeline: Option<StateTimeline>,
    pub(crate) exit_timeline: Option<StateTimeline>,
    /// The lion's authored departure (`A_ODLOT`, `seq=end`) — the level's
    /// ending, raised by the one animal whose own death state is a hold
    /// (`creatures::Creature::death_holds`). A level whose lion has no
    /// such state has no ending; it just goes on.
    pub(crate) departure_timeline: Option<StateTimeline>,
    /// Its last row alone, held: what stays on screen once the ending
    /// has run out (see `Lion::departed`) — the two of them, gone.
    pub(crate) departure_end: Option<StateTimeline>,
    pub(crate) departure_ticks: i64,
    pub(crate) departure_seconds: f32,
    /// A spent life's deflation (`A_DEAD`, the `death` sheet): its rows
    /// as the level wrote them, the same rows this cut plays, and their
    /// length — the tick cost of a life, paid at the checkpoint before
    /// the run goes on (see `lose_a_life` and `Lion::start_deflating`).
    /// The rows are kept apart because the cut may be held to the length
    /// of the tune it is heard with (`stretch_deflation`), and that
    /// starts from the record, never from an already-held cut.
    pub(crate) death_rows: Option<StateTimeline>,
    pub(crate) death_timeline: Option<StateTimeline>,
    /// The row of this level's deflation its own `GOTO_REL` cycles back
    /// to (`rows::tail_loop_start`): the picture plays the puffing rows once,
    /// on the way in, and after that only the rows the record named.
    pub(crate) death_loop: usize,
    pub(crate) death_ticks: i64,
    pub(crate) death_seconds: f32,
    /// Wall-clock length of each water state, for playback at the row
    /// count the physics ran.
    pub(crate) dive_seconds: f32,
    pub(crate) exit_seconds: f32,
    /// Watching the end of `A_WYJSCIE`: both water states end only at
    /// their own length, and the one that ends hands back to the
    /// platformer (the authored `A_DRAP`).
    pub(crate) prev_diving_out: bool,
    pub(crate) prev_action: Option<Action>,
    /// The attack the last tick was playing (`Lion::fight_id` counts
    /// them): a new id is a new attack, and its rows start again.
    pub(crate) prev_fight_id: u32,
    /// Whether the strike window of the CURRENT blow was open last tick
    /// (`Lion::fight_hit_open`): the edge into it is the swing itself,
    /// which is the event the level's blade row answers.
    pub(crate) prev_hit_open: bool,
    /// Per-object playback state, parallel to `manifest.objects`
    /// (None for static pictures and for creatures — those own their
    /// `Creature` state, whose animator covers playback).
    pub(crate) object_anims: Vec<Option<Animator>>,
    /// Who drives each placement, computed once with the level
    /// (`level_build::ownership`): actors, machines, the lake, the
    /// boulders, crowns, plain — the one answer every pass below asks.
    pub(crate) object_owners: Vec<Owner>,
    /// Living creatures (bounds + BY_X physics placements), in manifest
    /// order of `src_index`.
    pub(crate) creatures: Vec<Creature>,
    /// `--no-creatures`: the launch left the level's animals out, so
    /// their placements draw nothing and no body of the engine has an
    /// animal to answer. A test word — it is never a property and never
    /// reaches a saved game (`config::Args::no_creatures`).
    pub(crate) no_creatures: bool,
    /// The creatures the level placed in its own water, held back while
    /// that water runs (`Supply::lives_in_the_water`); they join
    /// `creatures` when the supply is cut.
    pub(crate) waiting_creatures: Vec<Creature>,
    /// Scripted set pieces (gated WAIT machines), manifest order too.
    pub(crate) gadgets: Vec<Gadget>,
    /// The level's machinery: the lake, its waterfalls and the
    /// boulders above them (`mechanics`).
    pub(crate) water: Option<Supply>,
    pub(crate) falls: Vec<Waterfall>,
    pub(crate) boulders: Vec<Boulder>,
    /// How fast the water of a running fall scrolls its column, px/s
    /// — the level's word (`manifest.gameplay.water_speed`) unless the
    /// command asked for one run; resolved once by `World::load` and
    /// read by `step_machines` ever after.
    pub(crate) water_speed: f32,
    /// Water-line track per swimmer sheet (see `water_track`).
    pub(crate) water_tracks: BTreeMap<String, Vec<i32>>,
    /// Collectibles on the map and what the lion has picked up (see
    /// the `items` module): every one is an authored placement, drawn
    /// by the object pipeline until it is taken.
    pub(crate) items: Vec<WorldItem>,
    pub(crate) inventory: Inventory,
    /// Manifest indexes of collected authored objects (fruit, tools)
    /// — they stop drawing once taken.
    pub(crate) hidden_objects: Vec<usize>,
    /// What a defeated animal left on the map: the index of a picture
    /// written inside that animal's own record, and where its body stood
    /// and which way it looked when it died. Such a picture is not an
    /// object standing at the coordinates its line names, and it is not
    /// a coat worn by the walking body — it belongs to the end of the
    /// animal, exactly where its last death frame lays it on the ground
    /// (see `left_behind_sprite`). The body itself is taken off the map
    /// once its `A_DEAD` has played, so this list is what keeps the
    /// picture there.
    pub(crate) left_behind: Vec<(usize, f32, f32, Facing)>,
    /// The level's own word that it is done, raised by the combat pass
    /// when the death of an animal whose `A_DEAD` writes `GEN
    /// AC_XCHG_LEVEL` has run its rows (`Creature::death_asks_level_change`,
    /// ZARIA.02's crocodile — the census, docs/roadmap, 2026-12-03).
    /// The run-state mirror reads it exactly as it reads a departing
    /// lion (`lib::Game::sync_run_state`): one ending state, two ways
    /// the level can say it has one.
    pub(crate) level_change_asked: bool,
    /// The crown pieces this run has recovered, counted by the levels'
    /// own word: a `GEN AC_SHOW_CROWN` written on the rows of a dying
    /// animal asks for one (`Creature::words_of_the_running_state`;
    /// ZARIA.02's crocodile writes it on the FIRST row of its
    /// `[A_DEAD]`). It is drawn by the belt's crown part — the two-frame
    /// `crown.seq` those same belts place, its second frame the crown
    /// with a jewel set in it (see `present::hud_sprites`). Asked
    /// 2026-12-05: "after defeat crocodile should appears crown on the
    /// screen with first recovered part before start animation".
    pub(crate) crown_parts: u32,
    /// The scepters (`BERLO`) the lion has picked up. Each one is an
    /// extra chance: when the last life the interface counts is spent
    /// and this is not nil, the game stands its own green continuation
    /// ask — the screens bundle's `kontyn`, `czy grasz dalej?` — with
    /// this number on it, and answers TAK with the lion back at the
    /// spot the level marked, on its start lives, one scepter spent (see
    /// `flow::continue_the_run`, asked 2026-12-05:
    /// "berlo should be collectable, it give additional chance when
    /// lion lost all lifes, after that should appears green titles with
    /// continuation ask, amount of berlo and option yes or no … if
    /// player press yes should start level again with 5 lives and lost
    /// berlo", and the same day at the picture: "after chose yes to
    /// continue on use buawa lion should back to last checkpoint with 5
    /// lives"). The count belongs to the RUN, not to one level: it
    /// survives that level's continuation, and what a chapter's ending
    /// held is what the next chapter begins with — asked the same day
    /// as "bulawa should be passed to next levels". A level the run has
    /// never played through another begins with none: only a finished
    /// chapter hands its number on (`menu::kept_for`).
    pub(crate) berlo: u32,
    /// The game's properties as THIS level's run resolves them: the
    /// launch's base (code < global file), this level's section from
    /// `config/levels.ron`, and the `--tune` flags on top
    /// (`tunables::resolve_for`, run once by `load`). Every part of
    /// the simulation reads its numbers through here; a level with
    /// no section and a run with no flags holds the code's
    /// constants unchanged.
    pub(crate) tunables: Tunables,
}

impl World {
    pub(crate) fn boot(args: &Args) -> Self {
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
            air_throw_timeline: None,
            air_throw_rows: 0,
            air_throw_release_rows: 0,
            throw_release_rows: 0,
            throw_record: None,
            ammo: BTreeMap::new(),
            thrown: Vec::new(),
            throw_id: THROW_ID_BASE,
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
            powers: Powers::default(),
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
            no_creatures: false,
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
            level_change_asked: false,
            crown_parts: 0,
            berlo: 0,
            tunables: Tunables::default(),
        }
    }

    /// Everything `init` built from the level's records — the whole load of one
    /// level. It asks for a renderer and a zoom, not for a window: a level
    /// reload is one call, build a new `World` and swap it in, and the window
    /// stands (docs/archive/REFACTOR-PLAN.md P3 — the offscreen load test
    /// `a_level_comes_and_goes...` proves the headless half). `audio` is the
    /// launch's mix — the only sound a level load starts, through the bank its
    /// bundle names.
    // The load of one level, kept as ONE constructor on purpose: a level
    // comes and goes in a single call while the window stands
    // (docs/archive/REFACTOR-PLAN.md P3; docs/architecture.md, "Inside
    // ll_game: the module families as they are" — world.rs is the unit
    // that loads and unloads whole). Splitting the load into pieces would
    // put half of the level's records outside the one place that says
    // what a load is.
    #[allow(clippy::too_many_lines)]
    /// `carry` is what the run brings with it into this level — the lives
    /// its previous chapter left (`menu::carry_for`) and the scepters it
    /// has kept (`menu::kept_for`), or `Carry::default()` when nothing is
    /// brought. `--lives` outranks the lives it carries — a command's
    /// ask for one run is the stronger word.
    pub(crate) fn load(args: &Args, launch: &Launch, renderer: &mut Renderer, carry: Carry) -> Result<Self> {
        let zoom = launch.zoom;
        let audio = &launch.audio;
        let mut wd = World::boot(args);
        // This level's properties, resolved once at its load and
        // keyed by its slug — the catalog's key, what `--level`
        // picked (stamped on `args.slug`), or the bundle
        // directory's own name when `--assets` aimed straight at
        // one. A level with no section, a repo with no file: the
        // code's constants, unchanged.
        let slug = args.slug.clone().unwrap_or_else(|| tunables::slug_of(args.bundle()));
        wd.tunables = tunables::resolve_for(launch, &slug).map_err(anyhow::Error::msg)?;
        // A scenario's opening power is raised with THIS level's
        // resolved properties, so `--tune effect_seconds=…` reaches it.
        wd.powers = start_powers(args.under, &wd.tunables);
        // The scenario starts holding these things (`Args::give`),
        // into THIS load's kit: the run's pre-level world is swapped
        // away by a level load, so a kit added before it was never
        // held (2026-12-02: the throw-and-climb scenario reached the
        // rock holding only the starting machete).
        for kind in &args.give {
            wd.inventory.add(*kind);
        }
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
        wd.water_speed = args.water_speed.unwrap_or(level.manifest.gameplay.water_speed);
        let (sx, sy) = spawn_point(args, &level);
        let mut lion = Lion::new(sx, sy, wd.tunables);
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
        wd.rope_timeline = find_timeline(&level.manifest.animations, "A_WSP_LIN", "climb_r").cloned();
        wd.lookup_timeline = look_timeline(&level.manifest.animations, "A_LOOKUP", "look_up", None);
        wd.lookdown_timeline = look_timeline(&level.manifest.animations, "A_LOOKDOWN", "look_dn", Some(4));
        // The Walkman, and the wait it comes out of. `[A_DRAP]` writes
        // `A_TO_BOR(1)=AC_TIME`: when its own clock runs out and nothing
        // else has asked him for anything, he sits down with a radio. That
        // clock IS its row list — 30 rows of standing and breathing, which
        // the idle art cycles whole — so the wait the level states is one
        // pass of them, 14.5 s at their own pacing (pinned by
        // `the_levels_stand_is_a_measured_wait_in_fixed_steps`). `[A_TO_BOR]` and
        // `[A_BOR_END]` are art and nothing else (`F=0,0 G=0,0` on every
        // row), so their states run exactly as long as their rows play.
        wd.walkman_sit = find_timeline(&level.manifest.animations, "A_TO_BOR", "idle").cloned();
        wd.walkman_play = find_timeline(&level.manifest.animations, "A_BORRING", "borring").cloned();
        wd.walkman_end = find_timeline(&level.manifest.animations, "A_BOR_END", "borring").cloned();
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
        // The lion's throw: both records his script writes the same ask
        // in — the standing gesture and its ask on air — and the
        // `POCISK` body they throw. Read in one place, because the
        // second is the first's ask taken off the ground.
        read_throw(&mut wd, &level);
        // The place for the pickaxe, from the level's own boxes: the
        // `KILOF_PL` that raises its state and the `RECT` that ends it.
        // What one pass of the climb is worth is read out of the state's
        // own rows — the loop it writes and the `m 9,-40` inside it — so
        // the engine invents neither the reach of a pull nor its pace.
        wd.chisel_timeline = find_timeline(&level.manifest.animations, "A_KILOF", "use").cloned();
        let pass = wd.chisel_timeline.as_ref().and_then(|tl| chisel_pass(tl, &wd.tunables));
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
        // The tool states the level writes for its tool key at nothing,
        // from the same script: the answer when neither the level's
        // stone nor its rock is here — and on ZARIA.02 the one pour of
        // its watering can. All are the level's own states on their own
        // sheets, so what they cost and look like is read, never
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
                        if w.runs_out {
                            format!(
                                "{} works {} once: {} rows over {:.2} s, ending where its rows do",
                                tool.label(),
                                w.state,
                                w.timeline.timeline.len(),
                                w.seconds
                            )
                        } else {
                            format!(
                                "{} holds {} out for {:.2} s with {} rows of {}",
                                tool.label(),
                                w.state,
                                w.seconds,
                                w.timeline.timeline.len(),
                                w.timeline.sheet
                            )
                        }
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
                    f.hands.iter().map(|(_, s)| s.iter().filter(|x| x.is_some()).count()).sum::<usize>()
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
            let charges: Vec<String> = wd.surprises.iter().map(|b| b.charges.to_string()).collect();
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
        // What the level's run stands on: the count the interface shows
        // at its start and the chance the run kept — one call, in the
        // order the words rank (`apply_carry`).
        apply_carry(&mut wd, args, carry);
        // The water, from the level's own records: the `DRECT` it places
        // over its pool, the two lion states that run there, and what the
        // exit state commands. A level that places no box has no dive.
        wd.dive_timeline = find_timeline(&level.manifest.animations, "A_WPAD", "wet").cloned();
        wd.exit_timeline = find_timeline(&level.manifest.animations, "A_WYJSCIE", "dry").cloned();
        // The ending: the lion's own departure state, at the same ÷4 row
        // clock its art plays at, so the two of them leave together.
        wd.departure_timeline = find_timeline(&level.manifest.animations, "A_ODLOT", "end").cloned();
        wd.departure_ticks =
            wd.departure_timeline.as_ref().map_or(0, |tl| rows::state_ticks(tl, rows::TIME_FEED_SCALE));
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
        wd.death_loop = wd.death_rows.as_ref().map_or(0, rows::tail_loop_start);
        wd.death_ticks = wd.death_timeline.as_ref().map_or(0, |t| {
            let all: u32 = t.timeline.iter().map(|(_, d)| *d).sum();
            let exit = t
                .transitions
                .iter()
                .find(|(st, _, cond)| st == &t.state && cond == "AC_TIME")
                .and_then(|(_, row, _)| row.as_deref()?.parse::<usize>().ok())
                .unwrap_or(t.timeline.len());
            let loop_start = rows::tail_loop_start(t);
            let extra: u32 =
                t.timeline.iter().skip(loop_start).take(exit.saturating_sub(t.timeline.len())).map(|(_, d)| *d).sum();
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
            .map(|(o, owner)| object_animator(o, *owner, wd.tunables.fallback_state_seconds))
            .collect();
        wd.creatures = actors(&level, &wd.object_owners, wd.tunables);
        // `--no-creatures`: the animals stay unarmed, so nothing walks, throws
        // or is drawn, and the count left out is said — such a run has to look
        // like one, not like a level that never had animals.
        wd.no_creatures = args.no_creatures;
        if wd.no_creatures {
            log::info!("--no-creatures: {} animals the level placed are out of this run", wd.creatures.len());
            wd.creatures.clear();
        }
        // Which of them the level gave something to throw. ZARIA.01 ends
        // both its bird records with `POCISK,jajo.ani,jajo.mov,0,0` — a
        // body of the fruit class, in that class's own egg art, standing
        // at the animal — and an animal whose record wrote no such line
        // has no ammunition and never throws.
        wd.ammo = wd
            .creatures
            .iter()
            .filter_map(|c| {
                let parent = level.manifest.objects[c.src_index].pos;
                ThrowRecord::carried_by(&level.manifest.objects, "POCISK", parent, &wd.tunables)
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
                    .map(|i| format!(
                        "{} at ({},{})",
                        kind_of(&level.manifest.objects, *i),
                        level.manifest.objects[*i].pos.x,
                        level.manifest.objects[*i].pos.y
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        wd.gadgets = level_gadgets(&level.manifest.objects, &wd.object_owners, wd.tunables);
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
                let climbable = obj.kind.eq_ignore_ascii_case("LINA") || obj.kind.eq_ignore_ascii_case("DRABINKA");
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
        // …and the branch the level's hill ends on, which its own record
        // breaks off and regrows (`level_build::branch_ground`).
        ground.extend(branch_ground(&level));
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
                walls.iter().map(|w| format!("x={} y={}..{}", w.x, w.top, w.bottom)).collect::<Vec<_>>().join(", ")
            );
        }
        terrain.add_walls(&walls);
        // The same lines the physics uses, for the test view.
        wd.ground_lines = ground;
        // Some levels' animal records place their bodies under their own
        // ground (see `creatures::catch_in_the_ground`); the level's
        // surface catches them here, at load, once — before the water
        // split, the counts, or a single step is taken.
        for c in &mut wd.creatures {
            creatures::catch_in_the_ground(c, &terrain);
        }
        // The lake and the boulders above it: the level's own
        // machinery, built from the placements' boxes so the physics
        // bodies match the art.
        wd.water = level.manifest.objects.iter().enumerate().find(|(_, o)| Supply::is_water(o)).and_then(|(i, o)| {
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
                    .map(|b| format!("x={:.0} foot={:.0} body {:.0}x{:.0}", b.x, b.foot_y, b.w, b.h))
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
        let cam = FollowCam::new(lion.x, lion.y, vw, vh, ww, wh, wd.tunables);

        wd.level = Some(level);
        wd.lion = Some(lion);
        wd.terrain = Some(terrain);
        wd.cam = Some(cam);
        Ok(wd)
    }
}

/// The count the interface shows when a level starts, in the order the
/// words rank. The command's `--lives` first: it exists so the LAST
/// life and the frame that follows it are a scenario, not an errand
/// through the level, and it asks for one run (same shape as
/// `--energy` beside the level's own `energy_at_start`). Then `carry` —
/// the map's memory of the chapter BEFORE this one, the lives that
/// ending left (`menu::carry_for`, handed down by `flow`; asked
/// 2026-12-02: "if i finish zaria 1 with 2 lives zaria 2 starts with 2
/// lives"). The level's own `start_lives` last, which is what the
/// first chapter and every chapter whose predecessor was never finished
/// stand on. The rare middle case is named in the log, so a play reads:
/// a level that starts below its own count says whose number it wears.
/// The lion's throw, read from the two records his own script writes
/// the same ask in. The standing gesture (`A_RZUT`, `seq=throw`) is
/// eight 300 ms rows at the state-feed scale, and the tick its LAST row
/// begins at is where the fruit leaves the hand: frames 1..6 of the
/// `throw` sheet still hold the coconut (the exact 12×13 sprite is in
/// frames 3, 4 and 5), and the last two draw the arm finished with
/// nothing in it. His air ask (`A_RZUT_UP`, the `i` sheet) is the same
/// ask between jumps — its own row list at 200 ms and its own release
/// row, read off its own art by the same last-row law. A level whose
/// records carry no `i` sheet has no air throw and says nothing.
fn read_throw(wd: &mut World, level: &LevelAssets) {
    wd.throw_timeline = find_timeline(&level.manifest.animations, "A_RZUT", "throw").cloned();
    let (rows, release) = wd.throw_timeline.as_ref().map_or((0, 0), throw_state_ticks);
    wd.throw_rows = rows;
    wd.throw_release_rows = release;
    wd.air_throw_timeline = find_timeline(&level.manifest.animations, "A_RZUT_UP", "i").cloned();
    let (air_rows, air_release) = wd.air_throw_timeline.as_ref().map_or((0, 0), throw_state_ticks);
    wd.air_throw_rows = air_rows;
    wd.air_throw_release_rows = air_release;
    // The thrown body is the level's own `POCISK`, the same class as
    // the fruit hanging on its trees: one script for the whole class,
    // so the first placement that writes a flight answers for all.
    wd.throw_record = ThrowRecord::find(&level.manifest.objects, "POCISK", &wd.tunables);
    if let (Some(tl), Some(r)) = (&wd.throw_timeline, &wd.throw_record) {
        let o = &level.manifest.objects[r.src_index];
        log::info!(
            "the lion's throw: {} rows of the `throw` sheet ({} physics ticks), the fruit let go \
             {}/{} ticks in, flying the {} record at ({},{}) — its line ({:.0},{:.0}) at his \
             arm's {:.0} px/s, {:.2}s of smoke when it lands",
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
    if let (Some(tl), Some(r)) = (&wd.air_throw_timeline, &wd.throw_record) {
        log::info!(
            "the lion's throw on air: {} rows of the `i` sheet ({} physics ticks), the fruit let \
             go {}/{} ticks in, on the same {} flight the ground gesture throws",
            tl.timeline.len(),
            air_rows,
            air_release,
            air_rows,
            level.manifest.objects[r.src_index].kind,
        );
    }
}

/// What a level load may inherit from the run that begins it. Two
/// numbers, both the run's and neither the level's: the lives the
/// chapter before left at its ending (`menu::carry_for`, asked
/// 2026-12-02) and the scepters the run has kept (`menu::kept_for`,
/// asked 2026-12-05: "bulawa should be passed to next levels"). One
/// record, because both are read at the same edge — a chapter begin —
/// from the same map memory, and `Default` says what a level begun with
/// nothing carried holds: no carried lives (so the level's own number
/// stands) and no scepter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Carry {
    pub(crate) lives: Option<u32>,
    pub(crate) berlo: u32,
}

/// The two numbers a run brings into a level, set into its world — the
/// one place a count enters a world. The lives follow the order the words
/// rank, which is `lives_at_start`'s to state. The chance the run kept
/// stands above nothing: no level's records and no launch word name a
/// starting scepter — a chance is only ever something the lion picks
/// up — so what the chapter before held at its ending is the whole
/// answer, and a level begun with nothing carried holds none (asked
/// 2026-12-05: "bulawa should be passed to next levels").
fn apply_carry(wd: &mut World, args: &Args, carry: Carry) {
    wd.lives = lives_at_start(args, wd.tunables.start_lives, carry.lives);
    wd.berlo = carry.berlo;
    if carry.berlo > 0 {
        log::info!("the run carries {} berlo into this level", carry.berlo);
    }
}

fn lives_at_start(args: &Args, start_lives: u32, carry: Option<u32>) -> u32 {
    if let (None, Some(carry)) = (args.lives, carry) {
        log::info!("the level starts on {carry} lives — what the chapter before left, remembered by the map");
    }
    args.lives.or(carry).unwrap_or(start_lives)
}
