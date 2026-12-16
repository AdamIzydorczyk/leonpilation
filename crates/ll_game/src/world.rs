//! One level, owned: what this engine read out of the level's
//! records, and the running state of everything in it. `World` is
//! the unit that loads and unloads whole — `World::load` turns one
//! cooked bundle into the lion's authored states and their clocks,
//! the animals, machines and props on the map, the water and its
//! machinery; `World::boot` is the empty shape before a level is
//! read. The load stays ONE call in this module, answered per family —
//! the named parts of `world/level_records.rs` and `world/every_level.rs`
//! — in the order the records are asked, which is the order the load's own
//! law runs. The classification itself is `level_build`'s one pass and
//! the record readers this module calls; the window belongs to
//! `App`, the run across levels to `Game` and `flow`.
//! (This block was the middle of the binary root, beside `App`,
//! until 2026-12-01.)

mod every_level;
mod level_records;

use std::collections::BTreeMap;

use anyhow::Result;
use ll_format::manifest::StateTimeline;
use ll_render::Renderer;

use crate::assets::{self, LevelAssets};
use crate::combat::FightKit;
use crate::config::{Args, Launch, spawn_point};
use crate::creatures::{self, Creature};
use crate::entities::{Balloon, Crown, SurpriseBox, WindUp};
use crate::follow::FollowCam;
use crate::gadgets::Gadget;
use crate::harpoon;
use crate::items::{Inventory, ItemKind, WorldItem};
use crate::level_build::{Owner, Storm, seat_the_levels_own_bird, world_size};
use crate::lion::{self, Action, ChiselZone, Facing, FightSpec, Lion, Water};
use crate::mechanics::{self, Boulder, Supply, Waterfall};
use crate::playback::Animator;
use crate::powerups::START_LIVES;
use crate::powerups::start_powers;
use crate::powerups::{Draw, Powers};
use crate::present::build_water_tracks;
use crate::sound;
use crate::terrain::Terrain;
use crate::thrown::{THROW_ID_BASE, ThrowRecord, Thrown};
use crate::tunables::{self, Tunables};
use crate::view::camera_view;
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
    pub(crate) camera: Option<FollowCam>,
    /// The ground the lion actually stands on (the level's polylines
    /// plus the authored palm crowns), kept for drawing as solid lines.
    pub(crate) ground_lines: Vec<Vec<ll_format::manifest::PointI32>>,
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
    /// The balloon ride this level's lion states author between them —
    /// present only when the whole chain is, closed back to the pose
    /// that opened it (`lion::load_balloon_ride`; the RAN.01 census
    /// answer 5). A level whose lion writes no such chain runs no
    /// ride, and the engine invents none.
    pub(crate) balloon_ride: Option<lion::BalloonRide>,
    /// The balloon the level's LION descriptor placed (`BAL_RAN` at
    /// (14520,210) on RAN.01): the object his chain walks to, marked
    /// at the cook so shape never decides it (`level_build::
    /// the_mount_he_owns`). `None` for every lion whose record placed
    /// nothing — which is every lion but RAN's.
    pub(crate) balloon_mount: Option<usize>,
    /// The height a level that opens ON its balloon opens him at: the
    /// line the level hangs its own balloons at (`level_build::
    /// the_line_the_levels_balloons_hang_at` — RAN.01's `BAL` at
    /// (3424,252)). CITED OVERRIDE, stage one of the sky (the user,
    /// 2026-12-07): `lewran.des`'s own `pozycja=40,200` is a spot in
    /// the cloud wall the level places there — its 184 `chmury.des`
    /// members picture down to y=116 and the ride's box reaches 101 px
    /// above his feet — so the stage would open by losing the balloon to
    /// a cloud before the player has seen anything. The
    /// level's own balloon art states the height instead; the x stays
    /// the descriptor's. `None` for every level that places no balloon.
    pub(crate) balloon_line: Option<f32>,
    /// The roof the ride answers to: the level's own `sufity=` lines as
    /// `(left, right, top)` — RAN.01's single `20,100,28800` (the
    /// RAN.01 census answer 5, "the ride's roof is the level's own").
    /// Asked only while a ride flies, against the body band, the way
    /// `wall_ahead` asks a side wall.
    pub(crate) balloon_roof: Vec<(f32, f32, f32)>,
    /// The water that IS the level: the swim family its lion states
    /// author (`lion::load_swim_medium`, whole or not at all) and the
    /// `sufity=` spans that roof it. Measured over the staged bundles
    /// (2026-12-12): ENA.03 is the only lion that writes this family.
    /// `None` for every level that is not under water end to end.
    pub(crate) swim_medium: Option<lion::SwimMedium>,
    /// The corridor that carries him across this level's water — the
    /// band its own lane blocks and dripping ceiling measure
    /// (`level_build::corridor_current`, `lion::current`). Said to the
    /// body at the load like the medium; `None` for every level that
    /// draws no lane-block corridor.
    pub(crate) corridor_current: Option<lion::CorridorCurrent>,
    /// The mount this level places and the arrival its own `ZONE`
    /// marks (`lion::load_mount_ride`, whole or not at all — the
    /// v0.4 order C4, ENA.03, 2026-12-12; measured over the staged
    /// bundles: only ENA.03 writes a `ZONE`, and one `KONIK`).
    /// `None` for every level that places no mount; the ride itself
    /// is the body's (`Lion::mounted_on`), this is only the level's
    /// say that there is one to meet.
    pub(crate) mount_ride: Option<lion::MountRide>,
    /// The end this level's lion states write for it himself: the
    /// finish walk and the change it names (`lion::load_level_finish`,
    /// whole or not at all — the v0.4 order C6, ENA.03, 2026-12-12;
    /// measured over the staged bundles: only ENA.03's lion writes
    /// the pair). `None` for every level whose end asks another door.
    pub(crate) level_finish: Option<lion::LevelFinish>,
    /// The weapon poses this level's lion states author
    /// (`lion::load_fire_family`, whole halves or not at all), the
    /// unclaimed picture its bolt draws when the level carries one
    /// (`harpoon::find_bullet_art` — the kit is named by the same
    /// word the poses' own sound row names), and the bolts still in
    /// the water. Measured over the staged bundles (2026-12-12):
    /// ENA.03 is the only lion that writes poses at all.
    pub(crate) fire_family: Option<lion::FireFamily>,
    pub(crate) bolt_kit: Option<String>,
    pub(crate) bolts: Vec<harpoon::Bolt>,
    /// The next throw's gesture id — `throw_id`'s own law: one id per
    /// gesture, and `Creature::hit_by_lion` keeps its hit one hit.
    pub(crate) shot_id: u32,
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
    /// The flock's own chance: when the next sky bird flies in behind the
    /// view's right edge (see `creatures::FlockDraw`, same seed law).
    pub(crate) flock_draw: creatures::FlockDraw,
    /// The animals' own chance for calling: when each may start its own copy
    /// of its running state's word again (see `creatures::CallDraw`, same
    /// seed law, kept a stream apart from the flock's on purpose).
    pub(crate) call_draw: creatures::CallDraw,
    /// The storm: when one of the level's lightnings may appear, and how much
    /// light it still has to give the picture (`level_build::Storm`, drawn from
    /// the same seed). Empty levels' storms ask for nothing.
    pub(crate) storm: Storm,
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
    /// The ground of every arena this level owns: the two ends of the
    /// polyline its own fight-writing bird was seated on, read once at
    /// the load beside him (`level_build::actors` asks the same
    /// polyline for his circle). They are what bounds such a fight —
    /// the level's own wall records standing INSIDE one are not built
    /// (`Terrain::take_walls_inside_arenas`) and the faces its painted
    /// first layer draws there never stand up to a ride
    /// (`layer_art::PaintedGround::faces_outside_arenas`), because the
    /// picture at such a place is the level's scenery, not the arena's
    /// limit.
    pub(crate) arena_plates: Vec<(f32, f32)>,
    /// The line at which this level's own drive stops and the ride is the
    /// player's: the last crown the level hangs before the ground its
    /// volcano class stands on, or that ground's own west end where it hangs
    /// none there (`level_records::the_lava_bands_two_lines`). `None` where
    /// the level throws no burning lava: it drives its whole sky.
    pub(crate) free_flight_from: Option<f32>,
    /// The line at which that same level takes its drive back: the first
    /// crown it hangs east of its volcano band — the checkpoint past the
    /// volcanoes, east of the arena it set its ride down in front of; a
    /// band with no crown east of it is handed back at the band's own east
    /// end instead (`level_records::the_lava_bands_two_lines`). `None` where
    /// the level's band has nothing to hand back to — no band at all, or one
    /// whose east end stands no farther east than its own west end, which is
    /// the same sky as a band that runs to the level's edge.
    pub(crate) driven_again_from: Option<f32>,
    /// What the level's painted first layer lets a ride meet, once its
    /// arenas have been read: `PaintedGround::for_a_ride` without the
    /// faces standing inside an arena's own ground
    /// (`level_records::free_the_ground_of_his_arena`). The fight state
    /// asks THIS, not the layer's own list (`combat::
    /// answer_the_painted_faces`).
    pub(crate) ride_faces: Vec<crate::layer_art::Wall>,
    /// The volcano placements whose machine STANDS while it is quiet — the
    /// geysers and the rock of `level_build::the_volcanoes` — with what
    /// each rests at and whether its current eruption has burned anybody
    /// (`combat::answer_the_volcanoes`). Empty for a level that places no
    /// volcanoes, which is every level but the RAN ones.
    pub(crate) volcanoes: Vec<crate::level_build::Volcano>,
    /// The level's BURNING volcano placements — its `lawa` pictures, which
    /// stop nobody and cost the class's authored `damage=` when a body
    /// comes through an eruption of them (`combat::answer_the_volcanoes`).
    pub(crate) lava: Vec<crate::level_build::Volcano>,
    /// The level's volcano placements whose element is smoke (`dym`): no
    /// kind of body, and drawn AFTER the figure, so a balloon that flies
    /// into a plume is inside it and not in front of it (`present::
    /// smoke_over_the_figure`, the user, 2026-12-07: "balloon with lion
    /// should fly in back of smog/dym from volcanno not foreground").
    pub(crate) volcano_smoke: Vec<usize>,
    /// THE LEVEL'S OWN LIGHTNING: the placements whose state chains open on a
    /// row the level drew with no art in it, so they are NOT there between
    /// their flashes, and which ask their thunder at the flash
    /// (`level_build::Lightning`, `combat::answer_the_lightning`). Empty for a
    /// level that places none: measured over every bundle this cook carries,
    /// only RAN.01 does, 52 times.
    pub(crate) lightning: Vec<crate::level_build::Lightning>,
    /// THE CHAIN-HUNG ANCHORS: the level's `KOTWICA` pictures, let down on
    /// their chains, whose swing its own state rows are and whose metal is
    /// the only part of them that costs a body a blow
    /// (`level_build::Anchor`, `combat::answer_the_chain_hung_anchors`).
    /// Empty for a level that places none: measured over every bundle this
    /// cook carries, only ENA.03 does, twice.
    pub(crate) anchors: Vec<crate::level_build::Anchor>,
    /// THE DRIPPING CEILINGS: the level's `KROPLA` generators at its roof, their
    /// swell on the records' own row clock, and the `KROPLAS` drops each one
    /// releases falling to the level's ground on its own `physics=` numbers
    /// (`level_build::CeilingDrip`, `combat::answer_the_dripping_ceiling`). Empty
    /// for a level that places none: measured over every bundle this cook carries,
    /// only ENA.03 does, seven times, with seven members.
    pub(crate) drips: Vec<crate::level_build::CeilingDrip>,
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
    /// Whether this level's own records state an ending — the lion's
    /// departure rows (`A_ODLOT`, `seq=end`) or a placed object whose
    /// state writes the level's word to change the level
    /// (`level_build::states_its_own_end`, read with the level's other
    /// leaving records). Read once at load, because
    /// the order an end is asked in puts the records first: a level's
    /// states, then its regions, then its edge (the RAN.01 census
    /// answer 7, 2026-12-06). Only behind a `false` does the far face
    /// of the world answer at all — which is why ZARIA.01 and ZARIA.02
    /// end exactly as their acceptance pinned and RAN.01, which writes
    /// neither, ends at its own face.
    pub(crate) states_its_own_end: bool,
    /// The crown pieces this run has recovered, counted by the levels'
    /// own word: a `GEN AC_SHOW_CROWN` written on the rows of a dying
    /// animal asks for one (`Creature::words_of_the_running_state`;
    /// ZARIA.02's crocodile writes it on the FIRST row of its
    /// `[A_DEAD]`) — and by the one crown that is a stage's prize: the
    /// crown standing in the arena of a bird whose own record writes a
    /// fight is reached when that stage ends and restores a part itself
    /// (`answer_the_crowns`, RAN.01, the user 2026-12-08: "meantime on
    /// center appears crown with blinking restored crown part"). It is
    /// drawn by the belt's crown part — the two-frame
    /// `crown.seq` those same belts place, its second frame the crown
    /// with a jewel set in it (see `present::hud_sprites`). Asked
    /// 2026-12-05: "after defeat crocodile should appears crown on the
    /// screen with first recovered part before start animation".
    pub(crate) crown_parts: u32,
    /// The step the LAST of those parts was won at, or `None` while the
    /// run has won none. The count is what the interface draws; this is
    /// what ENDS its picture: the crown at the middle of the view is the
    /// show of a part just won, and it stands for
    /// `present::CROWN_SHOW_TICKS` from this step
    /// (docs/gameplay-mechanics.md §THE CROWN THE LEVEL ASKS FOR STANDS
    /// ON THE SCREEN; the user, 2026-12-08, at the cooked `hud/korona.png`
    /// itself: "should dissapear after while, now not disapearing"). Both
    /// halves are raised by the same act at the two places a part is won
    /// (`combat::answer_the_animals_rows`, where a level's own
    /// `AC_SHOW_CROWN` asks it, and `combat::answer_the_crowns`, where a
    /// stage's end pays it).
    pub(crate) crown_won_at: Option<u64>,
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
    // One literal for the whole world, field by field — what `boot` IS.
    // Splitting it would move defaults away from the struct they fill.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn boot(args: &Args) -> Self {
        Self {
            level: None,
            sound: sound::Sound::default(),
            lion: None,
            terrain: None,
            camera: None,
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
            balloon_ride: None,
            balloon_mount: None,
            balloon_line: None,
            balloon_roof: Vec::new(),
            swim_medium: None,
            corridor_current: None,
            mount_ride: None,
            level_finish: None,
            fire_family: None,
            bolt_kit: None,
            bolts: Vec::new(),
            shot_id: 0,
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
            flock_draw: creatures::FlockDraw::new(args.seed),
            call_draw: creatures::CallDraw::new(args.seed),
            storm: Storm::new(args.seed),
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
            arena_plates: Vec::new(),
            free_flight_from: None,
            driven_again_from: None,
            ride_faces: Vec::new(),
            volcanoes: Vec::new(),
            lava: Vec::new(),
            volcano_smoke: Vec::new(),
            lightning: Vec::new(),
            anchors: Vec::new(),
            drips: Vec::new(),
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
            states_its_own_end: false,
            crown_parts: 0,
            crown_won_at: None,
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
    // The load of one level, kept as ONE call in ONE file on purpose: a level
    // comes and goes in a single call while the window stands
    // (docs/archive/REFACTOR-PLAN.md P3; docs/architecture.md, "Inside
    // ll_game: the module families as they are" — world.rs is the unit
    // that loads and unloads whole). What it reads is answered per family,
    // in the order the records are asked, so each family's reading has one
    // named place and the order of the whole stays visible. (2026-12-06: the
    // body measured 353 NLOC at CCN 42, and every level's family added to it
    // — ENA.03's next one would; the split fell the numbers and moved no
    // line of law. The old sentence, "splitting the load into pieces would
    // put half of the level's records outside the one place that says what a
    // load is", still refuses pieces in ANOTHER CRATE — the parts sit in
    // this module's own child files, `world/level_records.rs` and
    // `world/every_level.rs`.)
    /// `carry` is what the run brings with it into this level — the lives
    /// its previous chapter left (`menu::carry_for`) and the scepters it
    /// has kept (`menu::kept_for`), or `Carry::default()` when nothing is
    /// brought. `--lives` outranks the lives it carries — a command's
    /// ask for one run is the stronger word.
    // Named per the size ratchet (its 102 NLOC sit over the shared 100):
    // this is the constructor clippy.toml and the note above say stays
    // whole — the one place that says what a load is, in the order the
    // records are asked. Its families' readings live in `world/`'s own
    // child files; what remains here is the order itself.
    pub(crate) fn load(args: &Args, launch: &Launch, renderer: &mut Renderer, carry: Carry) -> Result<Self> {
        let level = assets::load(renderer, args.bundle())?;
        Self::load_with_assets(args, launch, level, carry)
    }

    /// Build a full playable `World` without a GPU renderer or window, for
    /// fast deterministic headless CLI/test simulation.
    pub(crate) fn load_headless(args: &Args, launch: &Launch, carry: Carry) -> Result<Self> {
        let level = LevelAssets::load_headless(args.bundle())?;
        Self::load_with_assets(args, launch, level, carry)
    }

    #[allow(clippy::too_many_lines)]
    fn load_with_assets(args: &Args, launch: &Launch, mut level: LevelAssets, carry: Carry) -> Result<Self> {
        // The run's own shape, the same for every level: the order the
        // properties resolve in, and the launch's asks for this run.
        // Nothing here has read a level's records yet.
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
        if args.god {
            wd.powers.set_god_mode(true);
            log::info!("--god: lion takes no damage or life loss");
        }
        // The scenario starts holding these things (`Args::give`),
        // into THIS load's kit: the run's pre-level world is swapped
        // away by a level load, so a kit added before it was never
        // held (2026-12-02: the throw-and-climb scenario reached the
        // rock holding only the starting machete).
        // Initialize starting inventory with this level's belt layout before
        // applying CLI `--give` overrides so levels whose frame 1 belongs to
        // placed reins (ENA.03) do not expose an empty swatter slot at start.
        wd.inventory = Inventory::starting_for(crate::level::BeltLayout::from_manifest(&level.manifest));
        for kind in &args.give {
            wd.inventory.add(*kind);
        }
        wd.water_tracks = build_water_tracks(&level);
        // The recorded run law is read at the door, once: the one rule the
        // load refuses whatever the level is
        // (`every_level::refuse_a_self_contradicting_level_law`). The
        // energy over-ask is NOT refused here — `Lion::set_energy` holds
        // its own bounds.
        every_level::refuse_a_self_contradicting_level_law(args, &level)?;
        // The level's water, at the level's own pace — its word
        // first, the command's for one run (`Args::water_speed`).
        wd.water_speed = args.water_speed.unwrap_or(level.manifest.gameplay.water_speed);
        let (sx, sy) = spawn_point(args, &level);
        let mut lion = Lion::new(sx, sy, wd.tunables);
        // The bored chain his gait can open draws from THIS run's
        // stream, like the flocks, the calls and the boxes above: the
        // same `--seed` replays the same chain, and an unseeded run is
        // as varied as the sky (`lion::Lion::seed_bored_draw`).
        lion.seed_bored_draw(args.seed);
        // The scenario's starting life when the command asks for
        // other than the level's own word (its `manifest.gameplay`,
        // see `Args::energy`).
        lion.set_energy(args.energy.unwrap_or(level.manifest.gameplay.energy_at_start));

        // ——— What THIS level's records say, one named part per family,
        // in the order the load asks them — that order IS its law: the
        // animals are armed before the surface is built and caught after
        // it, and what the water holds is split only once the machinery
        // exists. No part names a level; each asks the bundle's manifest,
        // which is what keeps a new level its data and one catalog entry
        // (tests/level_seam.rs). The rules that answer the same way at
        // every level (`every_level::refuse_a_self_contradicting_level_law`,
        // `every_level::apply_carry`, `every_level::catch_the_buried_bodies`)
        // are named apart from them.

        level_records::read_the_lions_rows(&mut wd, &level);
        // STAGE ONE OF THE SKY (the user, 2026-12-07, at RAN.01): a
        // level whose lion states author a balloon ride — measured over
        // every bundle, only RAN's lion closes that chain — opens ON the
        // balloon: the descriptor's x at the level's own balloon line,
        // the flight driven by the engine on the record's own
        // `[A_RIGHT_WUL]` numbers, the shell full. The record it overrules
        // (the chain opens at a turned crown) is cited in
        // `Lion::open_ride_in_air`, never dropped.
        //
        // ASKED ONLY OF A RUN THAT BEGINS AT THE DESCRIPTOR'S SPOT. A
        // `--spawn` scenario names its own spot and begins ON FOOT at it:
        // the hatch exists to skip the opening chain (`config::spawn_point`),
        // and the opening ride IS this level's opening chain — a scenario
        // that was handed a balloon at its spawn point could not walk to
        // the crown it was spawned to test, and its own accepted routes
        // (the chain, the far face on foot) stopped meaning anything. The
        // chain a crown calls is how a scenario gets a balloon; the ride's
        // records stay read and armed either way (`read_the_lions_rows`).
        //
        // `--aboard` is THAT opening at an asked spot (the user,
        // 2026-12-09: "prepare of mechanism to make possible start level
        // in prefered state/position to not every time start from
        // begining"). It goes through this same call, not a second one,
        // because the whole point of the mechanism is that nothing about
        // the ride is different: it carries `lion::load_balloon_ride`'s
        // identity, and with
        // it the mooring law (`Arena::moor_line`, `Lion::levels_moor_
        // line`), the roof, the set-down the level asks over its own
        // bird, and the walk-back chain that follows — all of which a
        // hand-built "just put him in a balloon" would have had to invent
        // and would not have matched. What the word asks is the spot: the
        // line it gives is taken as given, exactly as `--spawn` takes an
        // asked spot, and the level's own physics answer from there. The
        // level's own balloon line is still corrected and still read
        // (`raise_the_opening_line_above_the_painted_ground`) — the run
        // simply does not stand him on it.
        if let Some(kit) = wd.balloon_ride.clone().filter(|_| args.spawn.is_none() || args.aboard.is_some()) {
            let mount = wd
                .balloon_mount
                .and_then(|index| crate::object_picture_box(&level.manifest, &level.manifest.objects[index]));
            // The height he opens at: the line the level hangs its own
            // balloons at (`World::balloon_line`, which cites the
            // descriptor `y` it stands over) — raised where that line
            // stands inside the ground the level's own picture draws for
            // this ride (`level_records::raise_the_opening_line_above_the_
            // painted_ground`, which cites the record it overrules). Asked
            // here, once, so the opening and the re-open at a death both
            // stand on the corrected line: `read_the_lions_fight` marks the
            // checkpoint from this same value.
            level_records::raise_the_opening_line_above_the_painted_ground(&mut wd, &level, lion.centre);
            match args.aboard {
                // …except where the run asked for its own spot: his feet
                // are already at the line it named (`config::spawn_point`
                // answers both words as one spot).
                Some((left, top)) => log::info!(
                    "--aboard: the ride opens at ({left},{top}) where the run asked, not at the level's own opening line"
                ),
                None => {
                    if let Some(line) = wd.balloon_line {
                        lion.foot_line = line;
                    }
                }
            }
            lion.open_ride_in_air(&kit, mount, &wd.balloon_roof);
        } else if args.aboard.is_some() {
            log::warn!(
                "--aboard was asked, and this level's lion states author no balloon ride: the run begins on foot where it asked"
            );
        }
        level_records::read_the_lions_tools(&mut wd, &level);
        level_records::read_the_lions_fight(&mut wd, &level);
        level_records::read_the_levels_props(&mut wd, args, &level);
        // What the level's run stands on: the count the interface shows
        // at its start and the chance the run kept — one call, in the
        // order the words rank (`every_level::apply_carry`).
        every_level::apply_carry(&mut wd, args, carry);
        level_records::read_the_lions_water_and_leaving(&mut wd, &level);
        level_records::read_the_levels_animals(&mut wd, args, &level);
        level_records::arm_the_levels_machines(&mut wd, args, &level);
        let mut terrain = level_records::build_the_ground_and_walls(&mut wd, &level);
        // THE LEVEL'S OWN BIRD, on his stone: asked with the ground built,
        // because the rock he sits is the level's own picture's to answer
        // (`level_build::seat_the_levels_own_bird`, the user, 2026-12-07:
        // "that model should sit on stone", "siting sep model is to low
        // should sit on rock not below").
        seat_the_levels_own_bird(&mut wd.creatures, &level.manifest, &level.painted_ground, &terrain);
        // …and the ground he waits on keeps its own free walk: the wall
        // records standing inside it are taken back out of the terrain
        // (`level_records::free_the_ground_of_his_arena`, the user,
        // 2026-12-08, at the lion stopped against a bush in that arena).
        level_records::free_the_ground_of_his_arena(&mut wd, &mut terrain, &level.painted_ground, &level);
        every_level::catch_the_buried_bodies(&mut wd, &terrain);
        level_records::build_the_levels_machinery(&mut wd, args, &level, &terrain);
        level_records::split_what_the_water_holds(&mut wd, &level);
        log::info!(
            "creatures alive: {}, waiting in the water: {}, gadgets armed: {}, lake: {}, waterfalls: {}, boulders on the cliff: {}",
            wd.creatures.len(),
            wd.waiting_creatures.len(),
            wd.gadgets.len(),
            if wd.water.is_some() { "running" } else { "none" },
            wd.falls.len(),
            wd.boulders.len()
        );
        level_records::read_the_pickables(&mut wd, &level);
        // The level's OWN sounds: the samples it lists, opened on the
        // machine's output device, each played at the rate its own row
        // asked for (`sound`). Done here, with the level, because the
        // list is the level's — and never fatal: no device, or `--mute`,
        // leaves a quiet level the simulation cannot tell the difference
        // about.
        wd.sound = sound::Sound::open(args.bundle(), &level.manifest, args.mute, audio);
        let (world_width, world_height) = world_size(&level);
        let (view_width, view_height) = camera_view(args.world_view, zoom, (world_width, world_height));
        let camera = FollowCam::new(
            lion.centre,
            lion.foot_line,
            view_width,
            view_height,
            world_width,
            world_height,
            wd.tunables,
        );

        // The words the resolved ground states spell for their own art.
        // The picture and the body box ask the RUNNING state for its sheet
        // when the `seq=` words answer nothing — RAN spells both ground
        // poses `uj09` — and the load is the one that said which state
        // runs. A level whose words resolve is answered by its own name
        // and nothing changes for it.
        lion.set_ground_picture(
            wd.walk_timeline.as_ref().map(|tl| tl.sheet.as_str()),
            wd.idle_timeline.as_ref().map(|tl| tl.sheet.as_str()),
        );
        // The water that IS this level, installed with the body. From
        // here the medium owns any tick his feet are off a floor —
        // the gait starts itself at the spawn, at a crown's respawn,
        // and at the press that leaves a bottom (`Lion::step_swimming`
        // carries the one law and its records).
        if let Some(medium) = &wd.swim_medium {
            lion.set_swim_medium(medium.clone());
        }
        // …and the corridor that carries him across that water, said to
        // the body the same way: from here the water asks a floor on any
        // eastward velocity inside its band, and past its far wall the
        // view gives no ground back (`lion::current`, the owner's word
        // at this stretch of 2026-12-16). The band is the level's
        // measure; the pace stays the run's resolved property.
        if let Some(band) = wd.corridor_current {
            lion.set_his_levels_current(band);
        }
        // …and the mount the level placed, told to the body the same
        // way: the placement and its marked arrival are the level's,
        // never a thing the body model carries (`Lion::set_his_mount`,
        // the v0.4 order C4 — the ride answers at the mark, and only
        // when the kit holds the reins, said every tick by the run).
        if let Some(mount) = &wd.mount_ride {
            lion.set_his_mount(mount.clone());
        }
        // …and the end his own rows state, told the same way: from
        // here the ride at the mark the level places hands him to that
        // walk, its legs run at their rows' own clocks, and their
        // ending is the level's word to change (`Lion::step_finish`,
        // the v0.4 order C6 — and the level's far face is shut to
        // ending while it does, `level_build::states_its_own_end`).
        if let Some(finish) = &wd.level_finish {
            lion.set_his_levels_finish(finish.clone());
        }
        // …and the weapon its poses write, installed the same way:
        // from here the running state's step carries the pose and its
        // ask, and the poses' own row zero puts a bolt in the water
        // (`Game::step_lion` takes the ask; `Lion::step_firing`
        // owns the picture).
        if let Some(family) = &wd.fire_family {
            lion.set_fire_family(family.clone());
        }
        // Weapon pose bitmaps were only needed to measure muzzle points during
        // `read_the_lions_rows`; free the CPU pixel buffers before gameplay.
        level.clear_weapon_pictures();

        wd.level = Some(level);
        wd.lion = Some(lion);
        wd.terrain = Some(terrain);
        wd.camera = Some(camera);
        Ok(wd)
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
