//! The playable lion: fixed-step platformer physics + timeline animation.
//!
//! The physics runs on a fixed 120 Hz step (`PHYS_DT`), never on the
//! render `dt` — jump height, coyote time and the walk feel are identical
//! at any frame rate (`physics-tuning` skill). Feel constants derive from
//! the AUTHORED geometry, measured hop-by-hop against it. The height
//! CEILING is ZARIA.02's walkway `(1294,569)-(1361,569)`: from the floor
//! `(0,690)…(1366,690)` a held jump must NOT land on it — 121 px up, and
//! that shelf is the watering can's own route, so a lion who hops onto it
//! from the ground never pours (the user, 2026-12-03: the jump "must be
//! slightly reduced to not make possible reach platform with pouring can
//! form ground"). Measured on the level: at launch 520 a standing held
//! jump stands the lion on that walkway from x=1300, 1330 and 1360; at
//! 490 it never does, from any of them, nor onto the plant's grown shape
//! at (1308,575) 115 px up. What the levels DO ask stays under the
//! ceiling by arc, not by luck: ZARIA.01's first hop takes off from up
//! the shore — (700,640) → (823,551), a +89 rise that needs ~113 px of
//! arc to clear the rock's edge, and 490 still lands it — and ZARIA.02's
//! steepest authored step is the terrace `(625,570)…(695,557)` from the
//! grown tree's top at 660: +103. The lake itself is crossed from the
//! lake-edge ledge `(953,654)→(1051,633)` (the user's 1030,630) onto the
//! mid-lake stone `(1115,662)` — from the low bank that stone is out of
//! range and that is fine. So: launch 490, arc 113 px (≥111 for the
//! shore hop, <121 for the walkway); the crossing's length comes from
//! air speed (`AIR_INTENT`) capped so the mid-lake stone is reachable but
//! is never a one-jump skip past the NEXT stone — the stones are steps.
//! Solved *including* the apex hang:
//! with half gravity below 40% of launch speed, `t_apex =
//! 1.4·v0/g_rise` and `height = 1.16·v0²/(2·g_rise)` —
//! launch/gravity are scaled accordingly. An earlier floor read the
//! terrace's worst-case ~128 px off the LOW shore and set launch 520
//! (arc ~131); the 2026-12-03 ruling above capped it instead — the route
//! jumps from up the shore, and the tower is the law. These are clean tuned
//! values; the legacy `.MOV`/`speed=` hints stay in the manifest as
//! reference only.

use crate::items::ItemKind;
use crate::playback::Animator;
#[cfg(test)]
use crate::terrain::Terrain;
use crate::tunables::Tunables;
#[cfg(test)]
use ll_format::manifest::StateTimeline;

mod game_glue;
mod step;
mod types;

pub use types::{Action, Blow, ChiselZone, ClimbZone, Facing, FightSpec, FightVariant, StepInput, Water};
use types::{Bored, Walkman, asked_to_go, keys_verb};

// The balloon ride and its states — the model, the phases, the arena and
// the ride's measured numbers — are a named part beside their owner, in
// `lion/ride.rs` (the same module-directory convention as `menu/` and
// `world/`; docs/architecture.md §Inside ll_game). These re-exports keep
// every path `lion::…` and every internal use of these names unchanged
// through the split — no caller, test or citation moved by it.
mod deflate;
mod ride;
use ride::Ride;
pub(crate) use ride::{Arena, load_balloon_ride, load_level_finish, load_mount_ride};
pub use ride::{
    BalloonRide, BoredWait, FinishLeg, LevelFinish, MOUNT_MEET_REACH_PX, MOUNT_RIDE_SPEED, MountRide,
    RIDE_FORWARD_BOOST_PX, RIDE_GROUND_REACH_PX, RIDE_IDLE_WAIT_SECONDS, RIDE_VERTICAL_BOOST_PX, RideSteer,
};
// The water that IS the level and the swim family that moves in it —
// the model, the gait, and the gait's engine-owned numbers — are a
// named part beside their owner, in `lion/swim.rs` (the same convention
// as the ride above). These re-exports keep every path `lion::…`.
mod swim;
use swim::Swimming;
pub(crate) use swim::load_swim_medium;
pub use swim::{SWIM_ACCEL, SWIM_DRAG, SWIM_GAIT_CYCLE_SECONDS, SWIM_SPEED, SwimMedium};
// The corridor that carries him — the band the level's own lane blocks
// measure, the pace that band asks, and the view that gives no ground
// back past its far wall — is a named part beside its owner, in
// `lion/current.rs` (the same convention as the three above).
mod current;
pub use current::CorridorCurrent;
// The weapon poses a level's lion states write and the shot they ask
// — the model, the running pose, and the ask its rows put out — are a
// named part beside their owner, in `lion/fire.rs` (the same
// convention as the two above; docs/architecture.md §Inside ll_game).
mod fire;
use fire::PoseRun;
pub(crate) use fire::{load_fire_family, states_the_tool_key_reaches};
mod ladder;
pub use fire::{FireFamily, Muzzle, MuzzleRead, ShotAsk, ShotAxis};
use ladder::Ladder;

/// Simulation step: 120 Hz. Twice typical vsync, so no render
/// interpolation is needed (physics never lags a rendered frame).
pub const PHYS_DT: f32 = 1.0 / 120.0;

pub const MAX_WATER_BOXES: usize = 12;

pub(crate) const JUMP_VELOCITY: f32 = 490.0;
pub(crate) const GRAVITY_RISE: f32 = 1200.0;
pub(crate) const GRAVITY_FALL: f32 = 1800.0; // 1.5x rise
/// THE HEIGHT HIS OWN HELD JUMP CARRIES HIS FEET — measured, not the
/// analytic `v²/2g`: `APEX_HANG` (half gravity near the top while the
/// key is held) lifts the sim above that formula's 100 px to 113. The
/// jump law's own test (`full_jump_reaches_the_designed_apex`) holds
/// the window 111…119 and names the two levels' geometry that keeps
/// it; this constant is that measurement, kept where the level code
/// can read it. It is not a property: it belongs to the jump's, not a
/// knob of its own — `tunables::the_shipped_files_are_the_codes_own_-
/// numbers` refuses a line for it. Its one reader is the ladder-reach
/// gate in `gadgets::gadget_touches` (2026-12-05: a ladder whose top
/// is more than this above where the lion jumped stays hanging, because
/// climbing it could not get him anywhere his jump could not).
pub(crate) const JUMP_APEX_PX: f32 = 113.0;
pub(crate) const APEX_HANG: f32 = 0.5; // half gravity near the apex while held
pub(crate) const APEX_THRESHOLD: f32 = JUMP_VELOCITY * 0.4;
/// The engine's one terminal fall speed: the lion's body and every
/// animal's cap their descent HERE (`creatures::step` asks for this
/// same value — one ceiling, not two). 700 px/s * PHYS_DT = 5.8
/// px/tick, well under thin geometry.
pub(crate) const MAX_FALL: f32 = 700.0;
pub(crate) const JUMP_CUT: f32 = 0.45; // release while rising → tap hop

/// The pace of a climb when the level gives the game nothing to measure
/// with: no climb rows, or rows whose art draws no pull at all.
///
/// It is the record's own number. `A_KILOF` — the pickaxe up the rock,
/// the only climb in any shipped level that writes its own lift — carries
/// `m 9,-40` on the row of its pull, and its rows run a pass per second:
/// forty px a pull, forty px a second. Measured off the frames of this
/// level's ladder and rope art, their own cycles draw 17 px in 0.55 s and
/// 25 px in 0.425 s — 31 px/s up a ladder, 59 up a rope — the same pace
/// (`playback::offered_climb_pace` reads the art, and uses this as the
/// floor under any measured pace; it is also what a bundle with no
/// climb art at all falls back to).
pub const CLIMB_PACE_FALLBACK_PX_PER_S: f32 = 40.0;

/// The climb OUT at the top of a ladder or rope is a hop, and this is
/// how far above the top of the rung column it carries him when the
/// level has no floor for him to reach (2026-12-04, the user: "every
/// ladder or other climbing scenario should works that after hands of
/// lion touch platform it should be throwed up slightly to reach
/// platform"). It is the height the climb-out used to be — a constant
/// 110 px/s over 14 ticks, 12.8 px, pose held — kept as the number the
/// level's own floor is measured AGAINST, not as a speed: the hop is
/// ballistic now, like every other throw in this game, so his air
/// control stays his on the way up. No record gives a climb an exit
/// gesture — the authored `A_WYJSCIE` is a water-egest pose, wrong on a
/// ladder — so nothing is lost by letting the in-air pose be what he
/// shows, which is what the level's springs already do.
pub(crate) const CLIMB_MOUNT_CLEAR: f32 = 13.0;

/// How far above the top of a climbable the engine looks for the floor
/// that climbable is hung to (px), and how high the climb-out hop is
/// allowed to carry him to it. THE CLIMB-OUT REACHES THE LEVEL'S FLOOR,
/// NOT A FIXED NUMBER (the same report as `CLIMB_MOUNT_CLEAR`): the
/// hop's height is this engine's clearance above whatever ground stands
/// nearest above the top of the rung column, asked of the level's own
/// ground within this reach. No `DRABINKA` or `LINA` record carries a
/// `collision` of its own — none in either level cooked here does — so
/// the level's ground is the only word any of them gives for where a
/// climb ends. 60 px sits above every mount in the two levels (their
/// ladders' tops already stand a few px ABOVE the floor line they lead
/// to, which is why the ask answers a gap of 0 there and the hop is
/// just the clearance) and below the one hard limit, which is his own
/// jump — 100 px — so a climb can never throw him past a jump.
pub const CLIMB_MOUNT_REACH: f32 = 60.0;

/// Grace windows as whole ticks at 120 Hz (0.10 s / 0.117 s).
pub(crate) const COYOTE_TICKS: i64 = 12;
pub(crate) const BUFFER_TICKS: i64 = 14;

/// The life the original starts a level with: energy 100 is the value
/// its own level-start verb stores for the lion (reference PR-550,
/// 0x50380 "lands energy 100"). The HUD's bottom-left head is the
/// authored ten-frame `hud_energia` sheet reading that number off his
/// face.
pub const ENERGY_AT_START: f32 = 100.0;

/// The damage the lion's body itself carries: 22 × 16/10 = 35, the
/// value the original mirrors for him at level start (PR-550, the
/// same read that settles the animals' authored `damage=` verbatim).
pub const LION_CONTACT_DAMAGE: f32 = 35.0;

/// `A_DOSTAL`'s own impulse word, `I -320,-250`: the body thrown away
/// from what struck it and up. Sign of x is this engine's (away from
/// the striker); the pair is the script's.
pub(crate) const HIT_IMPULSE_ACROSS: f32 = 320.0;
pub(crate) const HIT_IMPULSE_UP: f32 = 250.0;

/// The shortest window a landed blow arms — on EITHER body, his
/// (`Lion::hit_from`) and an animal's (`Creature::hit_by_lion`); where
/// a reaction's own rows run longer they remain the window. ENGINE LAW,
/// with the measured level numbers and the reason in
/// `docs/gameplay-mechanics.md` §Animals: as the records stand every
/// animal on this level is authored a longer immunity than the player,
/// and 90 steps (0.75 s) puts his window inside the band they already
/// run. Playability and consistency outrank his nine reaction rows
/// there; the rows still decide the reaction's ART and its throw-back.
/// A property (`tunables`, `hit_grace_ticks`), because a window this
/// visible is a window someone will want to set.
pub const HIT_GRACE_TICKS: i64 = 90;

// The law of the window a hit arms — how long a body is immune after a
// blow lands (`Lion::in_hit_window`) and how long it BLINKS
// (`Lion::blinking`, `Creature::blinking`). The two are the same length
// wherever the reaction can play: the hit reaction's OWN rows, at the
// same clock its `A_DOSTAL` art plays on, on both sides of a hit
// (`hit_from`, `hit_by_lion`) — and never shorter than
// `HIT_GRACE_TICKS`, the floor the records made unfair (that constant
// and `docs/gameplay-mechanics.md` §Animals carry the measured
// numbers). ENGINE LAW (2026-11-30, the user asked the immunity to be
// exactly the damage-taking animation, and the blink was that one
// window). The shipped game counted a separate gate there — the contact
// method's `[obj+0x102] = 0x1e` = 30, one per 50 ms iteration, PR-89
// with its follow-up correcting the arm from 14 to 30 — but the
// readable data records no visual for that countdown, and the user's eye
// over the original binds the invisible window to the visible animation.
//
// Three states keep his body and play no `A_DOSTAL` of their own, and
// there the two halves separate differently (the user, 2026-12-01, asked
// each way by name): up the rock with the pickaxe and at a boulder with
// the stick the blink DISAPPEARS — nothing but the tool pose is to be
// seen — while the immunity is stretched over the whole of that
// animation, so the gesture itself is his i-frame window; under water
// the pose is his own art and carries no other signal, so the window is
// still shown as a blink. A ladder, a rope, the ground: the blink ends
// with the immunity, at the reaction's own rows, "like in normal case".
// And a body that is already dying plays its death art with no blink on
// top of it (`Creature::blinking`), its window running on.

/// Physics ticks in one iteration of the original's 50 ms engine clock —
/// the blink's own period, half of it drawn and half of it not.
pub const ENGINE_ITERATION: f32 = 0.05;

/// The forward pull the fight states write, in this engine's px/s. `FC
/// dx,dy` asks for a velocity, not a step, and its units are the
/// original's velocity register: the walk settles that register at
/// `F·s/20 · 100/T` (PR-523/PR-529's measured law — `A_WALK`'s `F=45`
/// with the key word `±20` against a `T=25` damping is 180), and this
/// engine walks at RUN_SPEED. So one unit of a shipped `FC` is
/// RUN_SPEED/180 px/s here, which puts `A_FIGHT`'s `FC 100,0` at about
/// half a walk — a step into the blow, which is what its rows are for.
pub const FC_PX_PER_UNIT: f32 = RUN_SPEED / 180.0;

/// The speed that still counts as STANDING. A body under this is not
/// walking: `action()` draws Idle below it and Walk above it, and the
/// look-up and crouch states require it — so "standing still" in this
/// engine's own words is `|speed_across| ≤ WALK_EPS`. The fight does NOT ask it:
/// `[A_WALK]` raises the ground attacks itself, so a blow is not gated
/// on the body's speed (`start_fight`).
pub(crate) const WALK_EPS: f32 = 5.0;

/// How long a press kept through a swing stays answerable once the pose
/// that held it is over. A press made inside a swing is remembered while
/// the chain runs and becomes answerable the moment the machete is
/// away; it is then held this further long in case something else owns
/// the body at that instant — a blow taken, a wall. ENGINE TUNING: his
/// script never drops the press (`A_FIGHT(x)=K_FIRE`) and says nothing
/// about how long a press outlives its own moment; that is every 2D
/// action game's input-buffer question, and the answer here is a third
/// of a second.
pub(crate) const FIGHT_BUFFER_TICKS: i64 = 40;

/// What being taken into the water costs him. The readable data writes
/// no such number — the level's `DRECT,988,645;1340,750` is a box and
/// nothing else, no `.MOV`/`.DES` record gives one, and the reference
/// build spends the lion's energy in exactly three places: an animal's
/// `damage=`, the balloon's `+32`, and the `-1` for falling below the
/// level. So this is ENGINE LAW, and the user set its size on 2026-11-30
/// ("falling to water should give demage"): it was 5, half a frame of the
/// `hud_energia` face, and in play it read as nothing at all. Ten is the
/// number this level already uses for being hurt — the spider, the sep and
/// the rhino all write `damage=10` — and it is one whole frame of the
/// meter, so the water can be SEEN to have taken something. `start_dive`
/// pays it, once per plunge; the level's water is the only water there is.
pub(crate) const WATER_DIVE_DAMAGE: f32 = 10.0;

pub const RUN_SPEED: f32 = 100.0; // 80 felt sluggish next to the tuned jump,
// 150 far too fast in earlier windows
pub(crate) const GROUND_ACCEL: f32 = RUN_SPEED / 0.08; // top speed in 0.08 s
pub(crate) const AIR_ACCEL: f32 = GROUND_ACCEL * 0.65;

/// In-air directional speed — capped BELOW the authored `A_JUMP
/// F=180` deliberately. The compact arc (apex ~131 px, airtime
/// ~1 s) is height-floored by the terrace hop; the lake
/// crossing's length comes from this value instead: a run off the
/// lake-edge ledge near (1030,630) + held jump lands on the
/// mid-lake stone `(1115,662)` — but the maximum single leap
/// (full steering off the ledge's very edge) tops out around
/// x≈1190, so the mid-lake stone can be reached and OVERFLOWN
/// into the water, yet the next stone `(1214,624)` is never a
/// one-jump skip (window: "even reachable next stone on the
/// lake, but shouldn't be in one jump" — the stones are steps,
/// not overflyable). It stays above walk (110) so held jumps read
/// as propulsion, but far under the raw authored ratio (A_JUMP
/// F=180 vs A_WALK F=100 → 1.8x walk would clear the whole
/// lake). No glide: releasing the stick brakes in the air as
/// always, and short hops (rock →
/// palm-crown steps) stay gentle because of that.
pub const AIR_INTENT: f32 = 140.0;

/// Walk off a ledge / climb a step up to this height without jumping.
pub const STEP_TOL: f32 = 12.0;

/// How far from the ground a water exit may stand and still be set down
/// on it. ZARIA.01's `A_WYJSCIE` writes `pos 1020,692` — the left edge of
/// its pool, over water: the bank's ground line ends at (984,686), 36 px
/// to its left, and the state's frames are the lion climbing out. So the
/// authored point is read as "the near bank of the pool", and the nearest
/// authored ground within this reach is where he stands.
pub(crate) const EXIT_GROUND_REACH: f32 = 40.0;

/// Body half-width: keeps the lion's body inside the world rect.
pub const BODY_HALF: f32 = 32.0;

/// Body height above the feet, the band a standing wall has to overlap
/// to be in the way. The same window the climbable grab uses.
pub const BODY_TOP: f32 = 56.0;

const NEVER: i64 = -1_000_000_000;

/// No face is holding him — the value `Lion::walled_at` starts at and
/// returns to the moment his body is clear of a wall again.
const NO_WALL: f32 = f32::MAX;

pub struct Lion {
    /// Foot position (the sprite anchor), world pixels, y down.
    pub centre: f32,
    pub foot_line: f32,
    pub speed_across: f32,
    pub speed_down: f32,
    pub facing: Facing,
    /// Index of the terrain segment the feet are attached to.
    grounding: Option<usize>,
    animator: Animator,

    tick: i64,
    last_ground_tick: i64,
    last_press_tick: i64,
    prev_jump_held: bool,
    jump_cut: bool,
    /// True while in an external launch arc (catapult throw) — set by
    /// `launch`, cleared on any landing. Gadges like ladders only
    /// react to contact inside this arc, never to plain jumps.
    pub launched: bool,
    /// Horizontal base speed of an active launch arc (see `launched`):
    /// while airborne from a fling, air control steers AROUND this
    /// value instead of erasing it. Zero for ordinary jumps.
    launch_vx: f32,
    /// True while in the arc of a jump the player asked for: set as the
    /// jump is taken, cleared when the feet find ground again. An
    /// external fling (`launched`) is not a jump. This is what tells a
    /// body LEAPING across a fall's column from one FALLING into it —
    /// see `Water::column_at`.
    in_jump: bool,
    /// Which grown plant last let him go, and his feet have not found the
    /// level's own ground since — `None` when no plant holds his flight. A
    /// CHAIN OF BRANCHES IS CLIMBED IN ORDER (2026-12-05, the user at
    /// ZARIA.02's three `JBRANCH`es: "branches must be use in order, it is
    /// imposible to jump instantly form third branch, first must be jump from
    /// first to second, and from second to third, but it is possible to jump
    /// multiple time on same branch since jump to next, on fail lion must
    /// start on first"): each branch knows the branch that had to throw him
    /// here (`plant_throw::PlantThrow::previous`) and refuses a body whose
    /// last throw came from anywhere else — while a last throw from THIS
    /// branch is exactly what makes the second and third bounce on one branch
    /// possible. His feet on the level's own ground end the flight, and the
    /// chain starts again at its first branch: `gadgets::ends_the_flight`
    /// keeps that half, `gadgets::spring_the_jump` the ask.
    pub(crate) thrown_from: Option<usize>,

    /// A ladder/rope the game offered this tick (its fully-extended
    /// rungs), set by the caller before each `step`; None otherwise.
    climb: Option<ClimbZone>,
    /// True while gripping a climbable (up/down held inside `climb`):
    /// constant vertical speed, no gravity. See `step`.
    climbing: bool,
    /// Which pose family the current climb uses (ladder vs rope).
    climbing_rope: bool,
    /// The climb's pace in px/s, handed over with the zone
    /// (`set_climb`): the pull the pose's own frames draw, over the
    /// clock those same rows run at. The climb has no pace of its own —
    /// a hand must keep the grip it took.
    climb_pace_px_per_second: f32,
    /// A pickaxe place the level offered this tick (see `ChiselZone`),
    /// set by the caller before each `step`; None otherwise.
    chisel: Option<ChiselZone>,
    /// Ticks left in the current pass of `A_KILOF`'s rows: >0 means he
    /// is cutting holds, and the platformer's laws are not running.
    chisel_ticks: i64,
    /// One-shot: set at the BLOW of EVERY pass of those rows — the row
    /// that carries the state's own `m` word, at `ChiselZone::chop_ticks`
    /// from the pass opening, the way the art cycles it — and taken
    /// by `just_chopped`. The pass is the pull the state's own rows write
    /// ("{} px a pull"), so this is where the level's `kilof` row belongs:
    /// 0.1 s of one chip off the rock, not of the key press that started
    /// the climb, and not before the picture hits the wall (2026-11-30).
    chisel_chop: bool,
    /// The tool held out at nothing (`A_KAMIEN_PR` with the stick,
    /// `A_KILOF_PR` with the pickaxe), or the one pour of the level's
    /// watering can (`A_KONEWKA`): `Some(tool)` while the pose runs.
    /// The two winds end differently because their records do: the
    /// `_PR` pair holds its last row until the tool key is let go
    /// (`!K_FIRE`), while `A_KONEWKA` names only `AC_BREAK_NEXT` —
    /// its rows run once and that is the state. `wind_ticks` counts
    /// down only for that second kind; 0 means the held pose.
    /// See `Action::Wind` and `start_wind`.
    wind_tool: Option<ItemKind>,
    wind_ticks: i64,
    /// True from the tick a watering-can pour starts until the level's
    /// machines have been asked with it (`take_pour_ask`, one tick).
    /// The press is the player's word — the same reading as the
    /// tool-press and blow edges that end the radio.
    pour_ask: bool,
    /// True only on ticks where a grip actually MOVES the body: the
    /// climb pose advances hand-over-hand while climbing and freezes —
    /// hanging on still must not cycle the animation.
    climbing_moving: bool,
    /// Up intent of the latest step: on the ground away from a
    /// climbable it becomes the look-up pose, never a jump — jump is
    /// the Space key alone.
    up_intent: bool,
    /// Down held: the crouch intent (`Action::LookDown`) — the same
    /// reading of that key the climb laws already make.
    down_intent: bool,
    /// The face he is pressed against, if any (`NO_WALL` when he is not
    /// at one). Only ever read to log a wall once per face instead of
    /// once per tick — see `met_a_wall`.
    walled_at: f32,
    /// The water the level offered this tick (its authored `DRECT`
    /// region), set by the caller before each `step` exactly like a
    /// climbable is. See `start_dive`.
    water: Option<Water>,
    /// Ticks of the authored `A_WPAD` (the plunge) and then of
    /// `A_WYJSCIE` (the way out) still to play, and the rows of the
    /// current one already played — the caller watches that to run the
    /// state's own commands, as with the stone gesture. See `start_dive`.
    dive_ticks: i64,
    exit_ticks: i64,
    exit_len: i64,
    dive_done: i64,
    /// Set when the dive was taken in one of the engine's fall columns
    /// rather than the level's own region: the y the body is carried to
    /// while `A_WPAD` runs, which is the pool that column falls into.
    /// `None` for the authored box, where the body holds exactly where
    /// the level's trigger found it, as the states' `lock` rows say.
    /// See `Water::carries_to`.
    dive_carry_to: Option<f32>,
    /// Whether the dive now running has already spent its cost (see
    /// `start_dive` and `WATER_DIVE_DAMAGE`). Set when the water takes
    /// him, cleared when both of its states are done, so one plunge is
    /// asked for once however many ticks it runs.
    dive_paid: bool,
    /// Ticks left of the tool gesture (`A_KAMIEN`, `BY_TIME`), and the
    /// ticks of it already played: the caller releases whatever the lion
    /// is working on when the gesture reaches the row where its art
    /// puts the tool into the thing. See `start_pry`.
    pry_ticks: i64,
    pry_done: i64,
    /// Ticks left of the throw (the ground record `A_RZUT` or its air
    /// record `A_RZUT_UP`, both `BY_TIME`), and the ticks of it already
    /// played. The caller watches `throw_done` for the row the art lets go
    /// at: the fruit is released at the row where his hand is open and
    /// empty, never at the first row of the gesture. `throw_release_at` is
    /// that row of the record THIS gesture runs — read off its own art —
    /// kept in the body so an air throw can never be released by the
    /// ground record's count. See `start_throw`.
    throw_ticks: i64,
    throw_done: i64,
    throw_release_at: i64,
    /// The lion's life. The original starts a level at energy 100 —
    /// the value its own level-start verb stores for the lion
    /// (reference PR-550, ported ll_level.c 0x50380) — and the HUD's
    /// bottom-left head is the ten-frame `hud_energia` sheet showing
    /// that number as his face. Drains by what creatures deal him;
    /// reaching 0 spends a life (the caller keeps the lives count).
    energy: f32,
    /// Invulnerability, in seconds: after a hit lands, the next one
    /// cannot for a beat. The reference build names the same gate
    /// (`hit_cd`); the length is this engine's tuning. It is stretched
    /// over the rest of an animation that keeps his body and plays no
    /// reaction of its own (`holds_body_ticks`), and it is what
    /// `push_lion_off_bodies` keeps bodies off him for.
    hurt_cd: f32,
    /// The visible half of that window: how many seconds the body is
    /// still to be drawn every other step. Equal to `hurt_cd` wherever
    /// the reaction plays — and zero at the pickaxe's climb up the rock,
    /// where the player asked for the pose and nothing over it (the
    /// user, 2026-12-01: "in case of using kilof on wall blink should
    /// dissapeard"). See `hit_from`; `blinking` reads this one.
    blink_cd: f32,
    /// The hit reaction (`A_DOSTAL`, `seq=hit`) in ticks: the authored
    /// nine rows of 200 ms, the `hit` sheet, the body thrown back from
    /// what struck him. His states raise it from every one of them
    /// (`A_DOSTAL(1)=AC_ENEMY_ATC`), which is why it interrupts even a
    /// fight. See `hit_from`.
    hit_ticks: i64,
    /// Which of the lion's authored attack states is running, and its
    /// phase: 0 none, 1 the attack (its own row list), 2 the authored
    /// end (`A_FIGHT_END`, the recovery the script names after the
    /// attack). The variant says which sheet the pose is — ground,
    /// down, up — chosen by what the lion was doing when he pressed,
    /// exactly as the script's raisers read (`A_FIGHT(1)=K_FIRE,K_F1`
    /// on the ground, `A_FIGHT_DOWN(1)=K_FIRE,K_DOWN,K_F1` with Down
    /// held, `A_FIGHT_UP(1)=K_FIRE,K_GEN1,K_F1` on air).
    fight_phase: u8,
    fight_variant: FightVariant,
    fight_atk: i64,
    fight_end: i64,
    /// Ticks played into the current attack: the caller asks
    /// `fight_hit_open()` at this count to test its own hits only at
    /// the rows between the state's authored `ATC_ON`/`ATC_OFF` pair.
    fight_elapsed: i64,
    fight_windows: Vec<(i64, i64)>,
    /// The rows this attack carries the body: `(first tick, last tick,
    /// px/s)`, straight from the state's `FC` words (see
    /// `StateTimeline::pull` and `FC_PX_PER_UNIT`). `A_FIGHT` is the only
    /// attack that writes any; the pose stands still where the state
    /// does not ask for a pull.
    fight_pull: Vec<(i64, i64, f32)>,
    /// Counts every started attack; a struck creature remembers the id
    /// so one swing lands at most one hit on it.
    fight_id: u32,
    /// The tick an attack key was pressed while a swing was already
    /// running. His script never drops that press — `A_FIGHT(x)=K_FIRE`
    /// raises the attack from any row of the state — and it is not
    /// answered by cutting the swing either: a blow stopped mid-row is
    /// a body holding a machete it is not swinging. It waits here for
    /// the row where one blow ends and the next begins, and if the
    /// state chains (see `fight_chain` below) that row answers it with
    /// one more swing. A state that does not chain, or a press made
    /// after the last blow was already answered, is stamped again the
    /// moment the chain is over and is answerable for
    /// `FIGHT_BUFFER_TICKS` — the same input buffer this engine already
    /// keeps for the jump key (`BUFFER_TICKS`), because a player who
    /// presses twice means two swings.
    fight_press_tick: i64,
    /// Whether the running attack's OWN state raises itself on a fresh
    /// press — `A_FIGHT(x)=K_FIRE`, `A_FIGHT_DOWN(x)=K_FIRE`,
    /// `A_FG_PACKA(x)=K_FIRE`, `A_FG_PACKA_DN(x)=K_FIRE`, written on
    /// row `x`, which is any row of the running state. Four of the six
    /// shipped attack states write it; the two air poses write no such
    /// line and end at themselves. It is carried from the spec
    /// (`FightSpec::chain_on_press`) because a press made inside a
    /// swing is answered by ANOTHER blow — the state's own blows
    /// cycled through, first animation, second, first again, as many
    /// times as the player keeps pressing, the weapon never going back
    /// to the bag between them.
    fight_chain: bool,
    /// Whether a key HELD DOWN (not only a fresh press) keeps that chain
    /// going. The four ground records write the same self-raiser for both
    /// weapons, so the data cannot tell a held key from presses in
    /// series; this is carried from the spec (`FightSpec::chain_on_hold`)
    /// and it is where the player's word about the two weapons lives —
    /// the packa's own rows thrust on into the next (`15,200,GOTO 8`) and
    /// it runs while the key is held, the machete answers one press per
    /// blow.
    fight_chain_hold: bool,
    /// What `fight_end` was when the attack started: a press that
    /// interrupts a half-played sheathe re-arms the attack, and the
    /// sheathe that follows the chained blow plays WHOLE, not with the
    /// rows the interrupted one had left.
    fight_end_len: i64,
    /// The cycle version of the running attack's first blow — its
    /// strike without the weapon-drawing opening (`FightSpec::
    /// cycle_replay`). The first press plays the full rows, the one
    /// time the weapon comes out of the bag; every cycle back to that
    /// blow plays these rows instead, or the full ones when the state
    /// has no such opening to skip.
    fight_cycle: Option<Blow>,
    /// The blow RUNNING right now, as its own row list: whatever
    /// `arm_blow` picked — full rows or cycle version — so the caller
    /// draws and only draws what the state armed, at its clock.
    fight_armed: Option<Blow>,
    /// The blows the running attack writes, and which one is running:
    /// the rows of `fight_blows[fight_blow]`, taken from the spec the
    /// caller handed to `start_fight`. A press that lands inside one
    /// blow advances this count instead of starting a new attack, so the
    /// pose goes on with the next blow of its own state.
    fight_blows: Vec<Blow>,
    fight_blow: usize,
    /// How many blows the running attack has ACTUALLY run: 1 is the
    /// first, and every chained re-arm adds one. Past
    /// `fight_blows.len()` the state's own row list has run out and
    /// the chain is on its loop rows — the number the caller logs,
    /// because "blow 3 of 2" is exactly the story.
    fight_blow_runs: u32,
    /// The rows of a lost life left to run: the deflation
    /// (`A_DEAD`), started by `start_deflating` when a life is spent
    /// and nothing else. The user asked for it by its look (2026-11-30):
    /// "Air is escaping from the lion side like from a balloon" — and
    /// that animation IS the authored state: the `death` sheet's 31 rows
    /// of him puffed out and going flat. It plays where the next life
    /// begins (the checkpoint), before the run goes on.
    death_ticks: i64,
    /// Fixed steps the deflation has run: the cut's own clock, spent one
    /// row at a time. Its PICTURE is framed by that clock and never by
    /// the length of the cut, which belongs to the tune it is heard with
    /// (`present::hud::DEFLATION_CARRY_VIEW_PER_S`).
    death_runs: i64,
    /// The rows of the departure (`A_ODLOT`) left to run: the level's
    /// ending, started by `start_departure` and nothing else.
    departure_ticks: i64,
    /// Those rows have run out: the animal that took him has carried
    /// him off, the level is over, and this body is not asked anything
    /// any more.
    departed: bool,
    /// The Walkman that is running, if one is: which of its three states
    /// and how far into it. `[A_DRAP]`'s own clock arms it and nothing
    /// else does — see `start_walkman`.
    walkman: Option<Walkman>,
    /// Rows of `[A_BOR_END]`, kept so the wait can be interrupted into
    /// the stand-up rather than out of the pose: his art has him sitting,
    /// and the only art that stands him back up is that state's.
    walkman_end_rows: i64,
    /// The balloon ride that is running, if one is: which phase of the
    /// chain (the RAN.01 census answers 5 and 6). Only `call_balloon`
    /// raises it — the turned crown's meet signal, asked of HIS record —
    /// and only setting down ends it.
    ride: Option<Ride>,
    /// The chain as the load read it, taken in when the ride is called
    /// and dropped when it ends: what runs is the records, with their
    /// own `F`/`T`/`G`, not numbers invented here.
    ride_records: Option<BalloonRide>,
    /// The balloon his own record placed — the picture box of that
    /// placement, carried with the chain: the walk reaches it, and once
    /// he has boarded it is his art and not the world's picture.
    ride_mount: Option<(f32, f32, f32, f32)>,
    /// THE PLACE THAT BALLOON IS MOORED — the placement's own anchor point,
    /// carried with the chain the same way its picture box is. The chain
    /// itself needs it (`stay_in_his_balloon_at_its_mooring`), and it asks
    /// while `ride_records` is borrowed out of him (`Ride::Wearing` hands
    /// them to the chain), so the line is taken once, at the ride's start.
    /// The one record of it is `BalloonRide::moor`.
    ride_moor: Option<(f32, f32)>,
    /// The roof the level's `sufity=` lines draw — `(left, right, top)`
    /// — asked only while the ride runs: the ride's top edge stops at
    /// them as the world's own walls stop its sides (the RAN.01 census
    /// answer 5).
    ride_roof: Vec<(f32, f32, f32)>,
    /// The first tick of `Boarding`, for the caller to take once: it is
    /// the word to take his balloon out of the world's picture
    /// (`reached_his_balloon`).
    ride_boarded: bool,
    /// The last tick of the chain, for the caller to take once: the word
    /// to put that balloon back. Raised when the set-down's rows run out
    /// and by the fall that ends a ride; the mount is never spent, so the
    /// same placement is walked to again — the cycle, `call_balloon`.
    ride_parked: bool,
    /// The sheet words the load resolved for his ground poses — the
    /// `uj09` RAN spells where ZARIA spells `walk` and `idle`. The body
    /// and the picture ask the state that runs for its sheet when the
    /// `seq=` words answer nothing (`running_sheet`); a resolved level
    /// carries `None` here and is asked nothing new.
    walk_sheet: Option<String>,
    idle_sheet: Option<String>,
    /// The water that IS this level: the swim family its lion states
    /// author, read whole at load by `load_swim_medium` (ENA.03, the
    /// v0.4 order 2026-12-12) or `None` for every level that is not.
    swim_medium: Option<SwimMedium>,
    /// The corridor this level measured from its own lane blocks and the
    /// dripping ceiling it hangs at its mouth (`level_build::corridor_current`,
    /// `lion::current`) — the water that carries him east, and the far
    /// wall past which his view gives no ground back. Said at the load
    /// like the medium; `None` for every level that draws no such corridor.
    levels_current: Option<CorridorCurrent>,
    /// Latched once his centre has passed that corridor's far wall: the
    /// way back stays closed after it was crossed, not re-asked from his
    /// centre every frame — the face law that holds him inside his own
    /// picture would otherwise hand the ask back the moment it held him
    /// west of the line (`lion::current`; the same one-way latching the
    /// lava band's two lines keep, docs/rendering-and-camera.md). Cleared
    /// only where the level names a place west of it (`Lion::respawn`).
    left_his_levels_corridor: bool,
    /// Which state of the family the gait is running, if he is in the
    /// water: one variant per state, each ended as its record ends it.
    /// `None` while his feet stand on an authored floor — which is
    /// what the family itself writes (`A_SWIM=AC_DUP →A_STAND`).
    swimming: Option<Swimming>,
    /// The stand his feet are met with, in ticks: `[A_SWIM(1)]=AC_DUP
    /// →A_STAND` is the word his gait writes when they reach the bottom,
    /// and the state it names (`0004` — eleven rows of art that starts
    /// folded and ends upright, measured at the sheet) is the landing.
    /// Set by that hand-off and counted on both paths (`step_stand`);
    /// `Lion::stand_playback` says what it draws and at which clock. A
    /// picture and its rows only — the body belongs to the ground laws
    /// from the tick the word fires.
    stand_ticks: i64,
    /// The bored chain that is drawing, if one is: which part of it,
    /// its rows left, and the stages still to come (`lion::ladder`).
    /// The gait's own `AC_TIME` word — its clock running out with
    /// nothing asked — is what arms it; every key, wound or state of
    /// the family that is not the gait ends it. His picture only: the
    /// action, the cell and the body stay the gait's throughout (the
    /// owner's list of 2026-12-14, items 5, 7 and 8).
    ladder: Option<Ladder>,
    /// Fixed steps the gait has run with nothing asked: one pass of
    /// its own rows is the record's entry word (`BoredLadder::
    /// entry_ticks`), read as ZARIA.01's standing clock is
    /// (`lib::tick_sit_trigger`). Reset by any ask, as the chain is.
    ladder_idle: i64,
    /// The chain's own draw — the same seeded xorshift as `FlockDraw`,
    /// `CallDraw` and the box draw, seeded by `seed_bored_draw` from
    /// the run's seed and kept a stream of its own on purpose.
    ladder_draw: u64,
    /// The spin his reversal draws, if one is running: ticks of it
    /// since the ask (`lion::swim::step_turn_spin`). The gait's
    /// `K_BKWD` word is what names it; its own rows end it, and
    /// nothing about his body is asked for it — only the drawn side
    /// lags the model's facing while its first rows run
    /// (`Lion::picture_facing`, the owner's settled word of 2026-12-14:
    /// *"it must not block"*).
    turn_run: Option<i64>,
    /// The mount this level placed and the arrival its own `ZONE`
    /// marks (`ride::load_mount_ride`, whole or not at all — ENA.03,
    /// the v0.4 order C4 2026-12-12). Said at the load like the
    /// medium; `None` for every level that writes no mount.
    his_mount: Option<MountRide>,
    /// The placement of the mount he is riding — the ride that reads
    /// (C4). `None` until the arrival answers the reins, and cleared
    /// by the respawn like every other ride ("the deflation runs
    /// above this in the step order and the respawn drops the ride
    /// with everything else").
    mounted: Option<usize>,
    /// What the belt's corner slot holds, said every tick by the caller
    /// (`tell_of_his_tool`) — the kit is the world's, what the key asks
    /// of it is the level's and the body's. THE SLOT IS PART OF THE ASK
    /// (the owner, 2026-12-14): *"when is selected harpoon x should
    /// invoke shot, if is selected reins x on seahorse should start
    /// animation"*. `lion::fire` reads the frame the held kind paints
    /// against the `K_F<n>` its pose rows name; `lion/ride` asks the
    /// reins by the kind itself, the only kind that can work its mount.
    held_tool: Option<ItemKind>,
    /// The meet's edge: said once so the world can take the placed
    /// mount out of the picture at the boarding (`take_mount_boarded`,
    /// the same reading as `ride_parked` for the balloon).
    mount_boarded: bool,
    /// The place the ride opened — the meet's own centre and foot line,
    /// said when the reins answer (`ride/step.rs`) and held while the
    /// getting-on rows run: the mount stands its ground while the pair
    /// climbs on, so the water carries the pair nowhere until the seated
    /// cycle is riding (`step_mount`, `Lion::still_boarding_the_mount`).
    boarded_at: Option<(f32, f32)>,
    /// The end this level's lion states write for it himself — the
    /// finish walk and the change it names (`ride::load_level_finish`,
    /// whole or not at all; the v0.4 order C6, ENA.03, 2026-12-12).
    /// Said at the load like the medium and the mount; `None` for
    /// every level whose lion writes no such pair.
    his_finish: Option<LevelFinish>,
    /// The finish walk while it runs: which leg, how many of its own
    /// ticks are left. No key raises it — the meet seats the pair and
    /// starts it (`ride::seat_the_pair_at_the_meet`, the getting-on
    /// frames first and the seated cycle after), and the level's OWN
    /// edge asks its one exit (`ride::step_mount`); while it runs no
    /// part of the platformer does (`step_finish`, the departure's own
    /// order).
    finishing: Option<FinishLeg>,
    /// Whether the walk has run its rows: the level's own word, said.
    /// The ending flow the other endings already use takes it from
    /// there (`combat::answer_the_levels_endings`, `walk_level_end`).
    level_finished: bool,
    /// The weapon family this level's lion states author, read whole
    /// at load by `load_fire_family` (ENA.03, the v0.4 order
    /// 2026-12-12) or `None` for every level whose lion names no
    /// tool-key state — those keep `load_fight`'s kit, which is what
    /// their records do write.
    fire_family: Option<std::sync::Arc<FireFamily>>,
    /// Which weapon pose the running state is under, if any: a pose
    /// is a picture and an ask only — the gait's or the walk's own
    /// step keeps moving the body every tick a pose runs (`lion/fire.rs`).
    firing: Option<PoseRun>,
    /// A shot the running pose asked at its own row and nobody has
    /// taken yet: the caller (`Game::step_lion`) launches the body
    /// and asks the sound the same row named — `take_pour_ask`'s
    /// one-shot shape.
    shot_ask: Option<ShotAsk>,
    /// A sample one of his OWN states asked at one of its rows and nobody
    /// has played yet: `sample=` on a state header names the row of this
    /// level's sound list and `smpauto` names the row that asks it
    /// (`ll_format::manifest::StateTimeline::sound`), the ask is the
    /// state's (`lion::swim`'s art cycle that draws its own bubbles), and
    /// the frame that owns the sound desk takes it — `take_row_sound_ask`,
    /// the same one-shot shape as `shot_ask` above.
    row_sound_ask: Option<u32>,
    /// `K_GEN2` asked and still standing — raised at a popped balloon's
    /// own `A_DEAD` row 6, spent when the state that sets him down
    /// begins, as `A_START_LAD1(1)=K_GEN2` re-asking it says.
    landing_asked: bool,
    /// The key steering the ride right now, or none: whichever state of
    /// the flight the key opens is the one that draws the picture and
    /// lends its caps.
    ride_steer: Option<RideSteer>,
    /// STAGE ONE OF THE SKY (the user, 2026-12-07, at RAN.01): the ride
    /// that LEVEL opens — the one that begins on the balloon at the spot
    /// its descriptor names, and every one that re-opens there after a
    /// spent life — drives itself east on its own. The drive is not an
    /// invented push: it is the flight's own `[A_RIGHT_WUL]` record
    /// (`F=1000,0` under its own `T=90`) asked by the engine instead of
    /// by `K_FWD`, and NOTHING held is that state (`ride_fly`). The four
    /// keys are the player's the whole time: holding `K_FWD`/`K_BKWD`
    /// takes the axis off the drive (the user, 2026-12-07, and again
    /// 2026-12-08: "control should give possibility move forward and back
    /// (still with auto move camera)"); what the engine keeps is the
    /// picture's pace, not his axis. A ride called from the crown
    /// keeps the four keys the records write.
    ride_auto: bool,
    /// Whether the ride carrying him is the one the LEVEL opened in its own
    /// sky (`open_ride_in_air`) — as opposed to a balloon he called at a
    /// turned crown. Asked by the arena's claim, which is on that ride and
    /// not on any other: the level's own ground is where its own ride ends,
    /// whoever is holding its keys when it gets there
    /// (`hold_his_ride_at_the_arena`).
    ride_of_the_level: bool,
    /// What the level's own bird's arena asks of this tick, said by the
    /// caller every tick (`crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`)
    /// because the arena is not a thing this body can know on its own: it
    /// is WHICH animal of the level waits on WHICH ground. `None` says
    /// none of that is near. See [`Arena`].
    arena: Option<Arena>,
    /// The line at which this level stops driving its ride, said by the
    /// caller every tick beside the arena (`Lion::tell_of_his_free_flight`)
    /// because it is not a thing this body can know on its own: it is
    /// WHERE the level's own lava-throwing volcanoes stand. From that line
    /// `ride_fly` leaves the ride to the player's four keys and
    /// `ride_drive` answers `None` with it. `None` says the level drives
    /// the whole of its sky.
    free_flight_from: Option<f32>,
    /// The line at which that same level takes its drive back — the east
    /// end of the ground its lava-throwing volcanoes stand on, said by the
    /// caller beside the line above (`Lion::tell_of_his_free_flight`).
    /// Past it `ride_fly` hands the ride back to the level's own
    /// `[A_RIGHT_WUL]` and `ride_drive` asks its pace again. `None` says
    /// the player keeps the ride to the level's edge.
    driven_again_from: Option<f32>,
    /// Whether he is standing in the sky the level is NOT driving — the
    /// band's west line read ONE WAY (`Lion::stands_in_his_levels_lava`).
    /// Crossing the west line sets it; only the east line clears it, so
    /// backing west of the west line again hands nothing back.
    ride_his_own_sky: bool,
    /// How long this flight has answered nothing at the controls — the
    /// clock his own `A_FLY_WUL(1)=AC_TIME` edge runs by, counted at the
    /// controls and not by what moves the picture: a ride the LEVEL
    /// drives is a waiting ride too, because the word the edge asks is
    /// whether the PLAYER answers (`RIDE_IDLE_WAIT_SECONDS`).
    ride_idle_for: f32,
    /// The flight's own wait running right now, if it is: its picture,
    /// its states and its ends (`BoredWait`, `Lion::step_bored_wait`).
    /// The body keeps flying while it runs.
    ride_bored: Option<Bored>,
    /// How many waits this ride has opened, which is what decides which
    /// of the two the entry offers runs next (`step_bored_wait`).
    ride_bored_shown: usize,
    /// The word that a ride was running when the life went with it, so
    /// the next one re-opens it at the marked spot when the deflation's
    /// rows run out — what the recordings show (land, lose the ride,
    /// fly again seconds later; the film reading §Q2) and what the
    /// stage design asks.
    ride_owed: bool,
    /// Said by `respawn`: the next life stands where the level's own mark
    /// stands, so the view owes that place. Asked and spent by the game's
    /// camera block, on the first frame it is asked there; the law is at
    /// that ask (`FollowCam::snap`, `FollowCam::his_pictures_west_face`).
    view_owed: bool,
    /// The game's properties this body runs by: the values resolved
    /// for the level that made it (`World::load`), handed to
    /// `Lion::new` there. The module's constants stay what they
    /// are — the DEFAULTS; the simulation reads this copy, so an
    /// override in `config/game.ron`, a level's section in
    /// `config/levels.ron`, or a `--tune` flag is what the lion
    /// actually jumps by. The exceptions (the fixed clock, the
    /// authored box) are still read as constants.
    props: Tunables,
}

impl Lion {
    /// Offer (or withdraw) a climbable for the next tick, together with
    /// the pace of the pose that draws it — the pull its own frames show,
    /// over the clock those rows run at (a pace in px per second; 0 = this level has
    /// no climb art to measure, and the climb falls back to the record's
    /// own climbing pace).
    ///
    /// The pace belongs to the caller because the pose belongs to the
    /// caller: the game picks `A_WSP` or `A_WSP_LIN` by which kind is
    /// gripped, and the body may only rise as far as those frames pull
    /// themselves up (the user, 2026-11-30: "animation of clawling is to
    /// slow" — at 150 px/s he passed his own hands twice over).
    pub fn set_climb(&mut self, zone: Option<ClimbZone>, pace_px_per_second: f32) {
        self.climb = zone;
        self.climb_pace_px_per_second =
            if pace_px_per_second > 0.0 { pace_px_per_second } else { self.props.climb_pace_fallback_px_per_s };
    }

    /// The climb's rise per physics tick.
    fn climb_px_per_tick(&self) -> f32 {
        self.climb_pace_px_per_second * PHYS_DT
    }

    /// Which climb pose the current climb draws (rope vs ladder).
    pub fn climbing_rope(&self) -> bool {
        self.climbing_rope
    }

    /// True while his hand is on a rung — the grip state itself, whether
    /// or not he is moving along it. The level's animals read this as a
    /// lion who holds himself off their ground (`creatures::LionStance::
    /// Hanging`); `climbing_rope` only says which kind of rung it is and
    /// `climbing_moving` only whether he is sliding on it.
    pub fn gripping(&self) -> bool {
        self.climbing
    }

    /// Offer (or withdraw) a place for the pickaxe for the next tick.
    pub fn set_chisel(&mut self, zone: Option<ChiselZone>) {
        self.chisel = zone;
    }

    /// True while the lion is cutting holds in the rock (`A_KILOF`).
    /// True once, at the BLOW of each pass of `A_KILOF`'s rows — the
    /// row its own `m` word commands the lift, seen by the animator at
    /// `ChiselZone::chop_ticks` into the pass — for every pull at the
    /// rock, not the one press that started the climb (see `chisel_chop`).
    pub fn just_chopped(&mut self) -> bool {
        std::mem::replace(&mut self.chisel_chop, false)
    }

    pub fn chiselling(&self) -> bool {
        self.chisel_ticks > 0
    }

    /// Whether the place the level offered answers HIM right now — the
    /// terms the original's `KILOF_PL` class verb asks (ported/ll_level.c
    /// `case 3`): the box contains the body and the facing verb at
    /// `[obj+0x6d]` is positive, facing right, at the rock face. Feet
    /// planted is this engine's own term, because its version of the
    /// state moves the body by hand and there is nothing to hold him if
    /// he is in the air — and the level's own box is authored on a
    /// platform, where the lion stands.
    pub fn chisel_here(&self) -> bool {
        let Some(zone) = self.chisel else {
            return false;
        };
        if self.facing != Facing::Right || !self.grounded() {
            return false;
        }
        let (probe_across, probe_line) = (self.centre, self.foot_line - BODY_TOP / 2.0);
        probe_across >= zone.left && probe_across <= zone.right && probe_line >= zone.top && probe_line <= zone.bottom
    }

    /// Take `A_KILOF`: the lion puts the pickaxe into the rock and the
    /// state's own rows pull him up it. Like the water states it runs
    /// `F=0,0 G=0,0` — no force, no gravity, no walk, no jump — and its
    /// rows are the whole of the motion (see `step`). The tool has to be
    /// the one for it: the state's raiser is `A_KILOF(1)=K_FIRE,AC_KILOF,
    /// K_F4`, and `K_F4` is the pickaxe, exactly as `K_F3` is the stick
    /// for `A_KAMIEN`. The caller checks what is in his hand; this checks
    /// the place and the body.
    pub fn start_chisel(&mut self) -> bool {
        let Some(zone) = self.chisel else {
            return false;
        };
        if self.chisel_ticks > 0 || !self.chisel_here() || zone.pass_ticks <= 0 {
            return false;
        }
        if self.diving() || self.pry_ticks > 0 || self.throwing() || self.climbing {
            return false;
        }
        self.chisel_ticks = zone.pass_ticks;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        true
    }

    // ---- the tool at nothing, and the level's one pour -----------------
    //
    /// The tool key answered by nothing: `A_KAMIEN_PR` with the stick in
    /// hand, `A_KILOF_PR` with the pickaxe, and on ZARIA.02 `A_KONEWKA`
    /// with the watering can. All are raised by the level's own script
    /// from `[A_DRAP]` — standing still — with the tool's own key word
    /// and NOTHING else:
    ///
    /// ```text
    /// [A_DRAP] A_KAMIEN(1)   = K_FIRE,AC_STONE,K_F3     the stone answers
    /// [A_DRAP] A_KAMIEN_PR(1)= K_FIRE,         K_F3     nothing there
    /// [A_DRAP] A_KILOF(1)    = K_FIRE,AC_KILOF,K_F4     the rock answers
    /// [A_DRAP] A_KILOF_PR(1) = K_FIRE,         K_F4     nothing there
    /// [A_DRAP] A_KONEWKA(1)  = K_FIRE,         K_F3     the can, ZARIA.02
    /// ```
    ///
    /// So the wind-up is not this engine's courtesy: it is the record's
    /// own second answer to the same press, and the tool condition is
    /// written on it (`K_F3`/`K_F4`) — a machete in hand, or no tool at
    /// all, raises neither, exactly as pressing here does nothing for
    /// them. All are refused off the ground and off a climb: their
    /// raiser is the standing state, and their records name no air or
    /// grip variant. What the pose is, its rows say. The `_PR` pair
    /// runs `0,300 1,300 2,300 3,300 2,300 1,300 0,300` on the real
    /// gesture's own sheet — he lifts the tool out toward what is not
    /// there, and the list ends back at frame 0, the tool held out; the
    /// caller plays it once and holds that last row while the key stays
    /// down (`end_wind` and the key's own release are the only ways
    /// out). `A_KONEWKA` runs 9 rows of its own `water` sheet and names
    /// `AC_BREAK_NEXT` as its only exit: it is a pour, not a pose, and
    /// `run_ticks` (its row count, from `entities::load_wind_ups`)
    /// ends it — the state ends where its rows do.
    pub fn start_wind(&mut self, tool: ItemKind, run_ticks: i64) -> bool {
        if !matches!(tool, ItemKind::Stick | ItemKind::Pickaxe | ItemKind::WateringCan) {
            return false;
        }
        if self.wind_tool.is_some()
            || self.pry_ticks > 0
            || self.chisel_ticks > 0
            || self.throwing()
            || self.fighting()
            || self.hit_ticks > 0
            || self.diving()
            || self.diving_out()
            || self.departing()
            || self.climbing
            || !self.grounded()
        {
            return false;
        }
        self.wind_tool = Some(tool);
        self.wind_ticks = run_ticks.max(0);
        self.pour_ask = matches!(tool, ItemKind::WateringCan);
        // His own feet: the state is planted work, like the gesture it
        // stands in for.
        self.speed_across = 0.0;
        true
    }

    /// Whether he is standing there with a tool out in his hand.
    pub fn wind_tool(&self) -> Option<ItemKind> {
        self.wind_tool
    }

    /// Consumes the pour edge: true on the one tick a watering-can
    /// pose started. The caller (`gadgets::tick_gadgets`) asks the
    /// level's machines with it; nothing else reads it.
    pub fn take_pour_ask(&mut self) -> bool {
        std::mem::replace(&mut self.pour_ask, false)
    }

    /// The tool out of his hand: the wind-up's second authored exit,
    /// `A_KAMIEN_PR(1)=!K_F3` and `A_KILOF_PR(1)=!K_F4`. The caller owns
    /// the kit, so it calls this when the tool is spent or cycled away;
    /// the first exit, `!K_FIRE`, is read from the key in `step`, and a
    /// pour's own exit is its row count, counted there too.
    pub fn end_wind(&mut self) {
        self.wind_tool = None;
        self.wind_ticks = 0;
        self.pour_ask = false;
    }

    /// Offer (or withdraw) the level's water for the next tick: its
    /// authored `DRECT` region, and the row lengths of the two states
    /// the level's lion script runs in it.
    pub fn set_water(&mut self, water: Option<Water>) {
        self.water = water;
    }

    /// Start the authored dive: `A_WPAD`, and the `A_WYJSCIE` its
    /// `A_WYJSCIE(1)=AC_BREAK_NEXT` line hands to. Nothing else can be
    /// happening — you do not work a stone or grip a ladder on the way
    /// into the water — and the row counts are the caller's, read from
    /// the manifest, exactly as `start_pry`'s are.
    ///
    /// Both states declare `F=0,0 G=0,0`, and `A_WPAD`'s rows open with
    /// `lock` and close with `unlock`: the level puts no force on the
    /// lion in the water, so the body holds exactly where the trigger
    /// found it and only the art runs.
    pub fn start_dive(&mut self) -> bool {
        let Some(water) = self.water else { return false };
        // The states that raise `A_WPAD` are his walking, jumping and
        // falling ones — his fight states and the hit reaction do not
        // (the script simply never writes that raiser for them), so
        // attacking or reeling over the water stays dry.
        if self.diving() || self.pry_ticks > 0 || self.throwing() || self.climbing || self.fighting() || self.hurting()
        {
            return false;
        }
        if water.dive_ticks <= 0 || water.exit_ticks <= 0 {
            return false;
        }
        self.dive_ticks = water.dive_ticks;
        self.exit_len = water.exit_ticks;
        self.exit_ticks = 0;
        self.dive_done = 0;
        self.dive_carry_to = water.carries_to(self.centre, self.foot_line);
        // `AC_ONAIR` is the ground query FAILING, so a dive is never an
        // attachment: the feet hold nothing until both states are over.
        self.grounding = None;
        self.launched = false;
        self.launch_vx = 0.0;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        // The water costs him life. ENGINE LAW, and the readable data
        // does not write it: the level's `DRECT` box carries no number,
        // no `.MOV`/`.DES` record gives one, and the reference build
        // spends the lion's energy in exactly three places — an animal's
        // `damage=`, the balloon's `+32`, and `-1` for falling below the
        // level. What costs him is the level's own water taking him: its
        // region, or a waterfall's column, which is that same pool's
        // water reaching up the rock. The engine never makes water the
        // level did not write, so there is no taking that is free. The
        // size is the level's own number for being hurt — the spider, the
        // sep and the rhino all write `damage=10`, and ten is one whole
        // frame of the `hud_energia` face (the user, 2026-11-30:
        // "falling to water should give demage"). `dive_paid` is the
        // state's own record that this plunge has already spent it.
        let cost = if self.dive_paid { 0.0 } else { self.props.water_dive_damage };
        self.dive_paid = cost > 0.0;
        self.energy = (self.energy - cost).max(0.0);
        log::info!(
            "the lion goes into the water at ({:.0},{:.0}) facing {:?}{}{}",
            self.centre,
            self.foot_line,
            self.facing,
            match self.dive_carry_to {
                Some(to) => format!(", down the column to the pool at y={to:.0}"),
                None => String::new(),
            },
            if cost > 0.0 { format!(": energy {:.0}", self.energy) } else { String::new() }
        );
        true
    }

    /// Whether a water state is running — the plunge, or the way out.
    pub fn diving(&self) -> bool {
        self.dive_ticks > 0 || self.exit_ticks > 0
    }

    /// True while `A_WYJSCIE` runs: the state that carries the level's
    /// own exit point.
    pub fn diving_out(&self) -> bool {
        self.dive_ticks == 0 && self.exit_ticks > 0
    }

    /// Rows of the running water state already played, for the same
    /// reason as `pry_done`: an authored state does its work at a
    /// particular row, and this is how a caller sees that row.
    pub fn dive_done(&self) -> i64 {
        self.dive_done
    }

    /// Start the departure: `ticks` is the length of the authored
    /// `A_ODLOT` row list, which only the caller that read those rows
    /// can know. This one answers no state of its own — the level's
    /// last animal is what raises it, and the lion may be mid-swing,
    /// mid-air or reeling when it does; the record's `lock` rows say the
    /// body is being carried, so what it was doing simply stops being
    /// what it does.
    pub fn start_departure(&mut self, ticks: i64) -> bool {
        if self.departure_ticks > 0 || self.departed || ticks <= 0 {
            return false;
        }
        self.departure_ticks = ticks;
        // `2,300,RDIR` — the state's own direction word, on its second
        // row: the pair turns right and goes off that way. His facing is
        // set here so the frames are drawn the way the record turns them.
        self.facing = Facing::Right;
        self.fight_phase = 0;
        self.hit_ticks = 0;
        self.pry_ticks = 0;
        // …and so does the stand his feet were met with: the level is
        // over, and its arrival's art is not to be played over the ending.
        self.stand_ticks = 0;
        self.throw_ticks = 0;
        self.chisel_ticks = 0;
        self.chisel_chop = false;
        // The ending outranks the radio too: the level is over.
        self.walkman = None;
        self.climbing = false;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        true
    }

    #[must_use]
    pub fn view_is_owed(&self) -> bool {
        self.view_owed
    }

    /// The view has come to that place: the ask is spent, and from here
    /// the view answers its own law again.
    pub fn the_view_is_paid(&mut self) {
        self.view_owed = false;
    }

    /// Whether the departure is running right now.
    pub fn departing(&self) -> bool {
        self.departure_ticks > 0
    }

    /// Whether the level is over: its ending state has played out.
    pub fn departed(&self) -> bool {
        self.departed
    }

    /// Whether his body band reaches the far face of the world the
    /// level itself states — `blokady=`'s last face and the level's own
    /// rectangle, which the cook carries as the bundle's `world_size`
    /// (docs/roadmap/v0.3-0.9.md, the RAN.01 census answer 7).
    /// `step_move` clamps the band to exactly this face — the world's
    /// own, or a wall standing on it — so reaching it is one
    /// comparison, never a margin this engine invents.
    pub(crate) fn reached_the_levels_far_face(&self, world_width: f32) -> bool {
        self.centre + BODY_HALF >= world_width
    }

    // ---- the Walkman ---------------------------------------------------
    //
    // His script has a standing state (`A_DRAP`, `seq=idle`) and it says
    // what to do when nothing else has asked him for anything for as long
    // as that state's rows run: `[A_DRAP(1)]=AC_TIME` raises `[A_TO_BOR]`,
    // which sits him down and takes a radio out — the rows of its last
    // five name the `borring` sheet one frame at a time, the only such
    // rows on this level (`StateTimeline::art`) — and hands to
    // `[A_BORRING]`, whose `sample=2` is `metal.wav` and whose `smpauto`
    // sits on its second row. `[A_BOR_END]` puts it away and goes back to
    // `[A_DRAP]`. `smp_loop 0` on `[A_BORRING]`'s first row and the
    // `VOL_MUSIC` numbers are carried in the level's own records and read
    // by nothing here yet.
    //
    // ENGINE LAW, and it is the playability law: the wait ends when the
    // player asks. `[A_BORRING]`'s rows loop (`12,0` back to its fourth)
    // and write no length; the only key word in the state is `|K_ANY`,
    // which this engine reads as any key it has. Sitting down and standing
    // up keep their authored lengths — they are the art of the thing.

    /// Sit down and take out the radio: `sit_rows` and `end_rows` are the
    /// rows of `[A_TO_BOR]` and `[A_BOR_END]` at the clock the caller
    /// plays their art at, so the states end exactly where their rows end.
    /// Only a lion standing still on the ground, doing nothing, is asked
    /// — which is exactly the state `[A_DRAP]` is in when its clock runs
    /// out, and the only one its `AC_TIME` is written for.
    pub fn start_walkman(&mut self, sit_rows: i64, end_rows: i64) -> bool {
        if self.walkman.is_some()
            || self.departure_ticks > 0
            || self.departed
            || self.dive_ticks > 0
            || self.diving_out()
            || self.chisel_ticks > 0
            || self.hit_ticks > 0
            || self.fight_phase != 0
            || self.pry_ticks > 0
            || self.throwing()
            || self.climbing
            || self.wind_tool.is_some()
            || !self.grounded()
            || self.speed_across.abs() > self.props.walk_eps
            || sit_rows <= 0
            || end_rows <= 0
        {
            return false;
        }
        self.walkman = Some(Walkman::Sitting(sit_rows));
        self.walkman_end_rows = end_rows;
        // `F=0,0` on every row of all three states: nothing pushes him,
        // and he was standing still when the state was armed.
        self.speed_across = 0.0;
        log::info!("the lion sits down and takes out his radio");
        true
    }

    /// The one place a blow's price comes off: his own energy. `hit_from`
    /// pays here for a body he is standing in and `hit_in_the_air` for a
    /// body a balloon is carrying, because there is ONE health in this
    /// game and no second ledger to choose between (`Lion::health_at_-
    /// stake` shows the same number to the belt either way).
    fn pay_a_blow(&mut self, damage: f32) {
        self.energy = (self.energy - damage).max(0.0);
    }

    /// A blow in the air pays the SAME health as a blow on the ground, at
    /// the same price and the same window. THERE IS NO BALLOON'S HEALTH
    /// (the user, 2026-12-11, at the belt of RAN.01: "on hud i dont see
    /// any demage when birds hit baloon with lion", then "lion should have
    /// 100 HP, and demage should be adjusted to it", then "balloon shell
    /// and lion shouldnt have separated hp"). Measured at that level's own
    /// accepted route before anything changed: 42 blows of the flock, each
    /// one the record's own 20, off a second pool of 1 357 — 1.47% a
    /// blow, and the belt's head is a ten-frame sheet, nine steps of
    /// 11.1%. The head could not show a blow because the number it was
    /// asked for was a thirteenth of the size of one.
    ///
    /// WHAT THAT ORDERS AWAY IS CITED, NOT DROPPED. This engine put a
    /// second pool under a ride on 2026-12-07, at `lion::RIDE_SHELL_-
    /// ENERGY` = 100 (`config/levels.ron` raised it here to 1 357 on this
    /// level's own arithmetic), because the head was then drawing his
    /// energy while the run spent something else (the user, same day:
    /// "taking damage seems not works or hud lion head to show health not
    /// works"). No record ever stated a balloon's life: RAN.01's own
    /// balloon placement — `BAL_RAN` at (14 520,210), the one his leaf
    /// names — carries no `energy=` and is cooked as `energy: None`. What
    /// the records do state is one scale, and it is the one both bodies
    /// pay on now: the reference build's level-start verb lands energy 100
    /// (`ENERGY_AT_START`, PR-550).
    ///
    /// THE LEDGER DOES NOT MOVE; THE PRICE OF A BLOW DOES, AND ONLY WHERE
    /// A LEVEL ASKS. Asked first what the sky should cost against one pool
    /// of 100, the word was the record's prices unchanged; measured with
    /// one pool, that answer spends the level — its accepted flight to its
    /// own arena pays 1 005 of them and its own lifeline answers 292, so
    /// the first flock ends five lives at x≈1 744 and the arena is never
    /// reached. The same word's other half is what stands now: "demage
    /// should be adjusted to it" — the records keep their `damage=` and
    /// RAN.01 states what they cost its run, a bird 10 and a volcano 16,
    /// one frame of the belt's head each. The law, the numbers and the
    /// measurement are at `combat::DAMAGE_PRICE_SCALE`.
    ///
    /// What this keeps of `hit_from` is the payment and the window: the
    /// same grace floor — the ride's counters tick and no hit pose
    /// interrupts it, as `step_ride` already states. What it drops,
    /// cited: the throw-back `hit_from` takes from the reaction record
    /// (`I -320,-250`) — the flight's own states ARE its physics, and a
    /// balloon blown off its drive is a stage rule the records do not
    /// write.
    ///
    /// THE BLINK IS THE PICTURE OF A BLOW THAT PAID, WHEREVER ITS PRICE
    /// IS PAID (the user, twice the same day, 2026-12-08: "lion in baloon
    /// blinking for some reason in intervals i should only when get
    /// demage", and "blinking on hit not works"). The first refused a blow
    /// that was invisible AS a blow; what was written then took the blink
    /// off every blow a ride paid, which is the second. The order this
    /// function already keeps answers both: a meet the window keeps off
    /// pays nothing and writes NOTHING — no window, no blink, no sound —
    /// and a meet that pays writes the blink for the window it armed, as
    /// `hit_from` does. Every blink therefore answers to a line in the
    /// log where the energy really paid; nothing else lights it. What the
    /// flicker hides is the one frame the ride is drawn from —
    /// `present::lion_sheet` gives the balloon and the lion in it as one
    /// picture — which is the body his body is IN.
    pub fn hit_in_the_air(&mut self, from_centre: f32, damage: f32, for_ticks: i64) -> bool {
        let _ = from_centre; // no throw-back: the drive keeps its line
        self.price_without_throw(damage, for_ticks)
    }

    /// THE PRICE WITH NO THROW-BACK — the half of a blow a ride and a
    /// give-up school both take and neither gives: the health is spent,
    /// the window is armed, the reaction's rows are shown, and NOTHING
    /// MOVES HIM. The ride had this law first (`hit_in_the_air`, RAN.01's
    /// belt of 2026-12-11: "balloon shell and lion shouldnt have separated
    /// hp" — the same ledger, and the drive keeps its line); the give-up
    /// school joins it by the owner's order of 2026-12-14, asked which a
    /// clam's touch should do once its price no longer ended the level:
    /// a body that gives up does not throw a lion 100 px down its own
    /// opening (`Creature::prices_without_a_throw`, `is_a_giving_up_-
    /// school`). No impulse, no cancelling of the tool, the throw or the
    /// radio — those belong to the reaction `hit_from` raises, and this is
    /// not a reaction.
    pub(crate) fn price_without_throw(&mut self, damage: f32, for_ticks: i64) -> bool {
        if self.hurt_cd > 0.0 || damage <= 0.0 {
            // A body that takes nothing is not a blow: no window spent and
            // nothing to blink — the same order the volcano law already
            // keeps for the lion on foot (`answer_the_volcanoes`: no cost,
            // no blow).
            return false;
        }
        self.pay_a_blow(damage);
        // THE FULL PASS OF THE REACTION belongs to the form that throws
        // (`hit_from`, the owner's ask of 2026-12-16 that the animation
        // stand fully WHEN ITS PUSH EFFECT IS INVOKED). This form pushes
        // nothing, so the picture it shows is the caller's window, as
        // ever — the school's ladder and the ride's line stay what they
        // are.
        self.hurt_cd = for_ticks.max(self.props.hit_grace_ticks).max(1) as f32 * PHYS_DT;
        self.blink_cd = self.hurt_cd;
        self.hit_ticks = for_ticks.max(1);
        true
    }

    /// What the belt's head shows: the health the run is spending and its
    /// full. One pair, from one number, whoever is holding the keys and
    /// whatever is carrying him (`hit_in_the_air` pays the same ledger
    /// `hit_from` does) — so the head moves for every blow the run pays,
    /// which is what the word of 2026-12-11 asked for. The pair, not one
    /// number: the meter is a share of ITS full, and the full is a
    /// tunable a scenario may move (`--energy`, `--tune energy_at_start`).
    pub fn health_at_stake(&self) -> (f32, f32) {
        (self.energy, self.props.energy_at_start)
    }

    /// The sheet the state RUNNING right now names as its art. The
    /// `seq=`-word lookup in `present::lion_sheet` answers every level
    /// this engine has accepted; a level whose lion states spell their
    /// sheets themselves (RAN.01: `uj09` for the ground poses,
    /// `uj01`/`uj02a`/`uj11` for the ride) is drawn and boxed by the
    /// word the state carries — the ride by its chain, which says its
    /// own state every tick, the ground poses by what the load resolved
    /// for them. This is the same law the walk itself was read by:
    /// the records say what they are (`docs/engine-conventions.md`,
    /// §The lion's rows may name themselves by no word this engine asks
    /// by, and §A lion's sheet is the word its own state writes).
    pub(crate) fn running_sheet(&self) -> Option<&str> {
        // The end his rows state outranks every running family: while
        // the finish walk runs its own leg IS the picture, even where
        // a ride or the gait ran a moment before (`Lion::action`'s
        // same order).
        if let Some((tl, _)) = self.finish_playback() {
            return Some(tl.sheet.as_str());
        }
        if let Some((tl, _)) = self.ride_playback() {
            return Some(tl.sheet.as_str());
        }
        // THE PICTURE ASKS THE ORDER `Lion::action()` STATES — reaction,
        // pose, gait — because `present::lion_playback` feeds the ROWS by
        // that very order and the two halves can never disagree. Asked in
        // the other order, a weapon pose run UNDER this family drew the
        // gait's art while its rows ran: the frames advanced along the
        // pose's row list over the gait's sheet, so ENA's aim poses
        // (`0014`/`0015`) never stood (the owner's word of 2026-12-16 and
        // the pin `the_pose_run_under_the_gait_draws_its_own_pose_art`).
        // A pose cannot answer here against a reaction that outranks it:
        // a blow taken ends the pose (`step_firing`), so the reaction's
        // own arm below is reached with no pose running. The body under a
        // pose is a separate question and keeps its own answer
        // (`gait_body_sheet`).
        if let Some((tl, _)) = self.fire_playback() {
            return Some(tl.sheet.as_str());
        }
        if let Some((tl, _)) = self.swim_playback() {
            return Some(tl.sheet.as_str());
        }
        match self.action() {
            // The air art of a level with no authored jump pose IS the
            // walk's held frame — the same pairing `lion_playback`
            // feeds for `Action::Air`.
            Action::Walk | Action::Air => self.walk_sheet.as_deref(),
            // THE BLOW HE TAKES is the reaction his own states name. ENA.03
            // spells it `[A_HIT]` on `0016a`; the load reads it from the
            // `AC_ENEMY_ATC` word its family writes and hands it to the swim
            // family (`world::level_records::read_the_lions_fight`), which is
            // where this engine keeps it. The reaction's ROWS are already
            // played from that record, so its picture asks it too. This arm
            // is still reached only with no family running — but the sentence
            // it used to carry, *"a blow taken in the water keeps the gait's
            // picture"*, is changed: the owner's list of 2026-12-14 (item 9,
            // *"should be added animation of getting hit"*) and the family
            // itself now answer it — `swim_playback` puts the reaction over
            // the gait while the mechanism's window runs, the body staying
            // the water's every tick. A level that spells its
            // reaction by no name this engine asks AND carries no family is
            // answered its ground picture, as that pose was before this
            // record was read: the reach never answers NOTHING.
            Action::Hit => self.hit_sheet().or_else(|| self.ground_picture()),
            // THE STAND HIS OWN FAMILY HANDS HIM at the bottom of the water,
            // while its rows run: `[A_STAND]`, the record `A_SWIM(1)=AC_DUP`
            // names, is the state his feet are met with and the owner called
            // it what it is (2026-12-14: *"i dont see animation of 'landing'
            // at the bottom"*). Asked by the three poses the engine runs in
            // that state's place — the stand and the two looks, one of which
            // is the key a player holds while he sinks — and by no other:
            // his walk, his blows and his weapon poses are states with their
            // own art, in the order `Lion::action` already gives them.
            // `present::lion_playback` plays their rows from the same record
            // at the same clock, so the two halves never disagree.
            Action::Idle | Action::LookUp | Action::LookDown => {
                self.stand_playback().map(|(tl, _)| tl.sheet.as_str()).or_else(|| self.ground_picture())
            }
            // AND EVERY OTHER GROUND POSE a level draws no art of its own is
            // his ground picture: the stand, and behind it the frame he stands
            // on (`Lion::ground_picture`, the one place that order is written).
            // The deflation and the rest are the ENGINE's poses, not states
            // such a level writes — `lion_playback`
            // already plays their rows from the level's stand and walk — and a
            // picture that asked no sheet then drew NOTHING. Measured at
            // ENA.03, where both of its ground reaches are empty (no `A_DRAP`,
            // no `idle`/`look_dn` sheet — its lion states spell their sheets by
            // number): a lion who reached the seabed was invisible, and with no
            // picture he had no body either, `present::lion_body` answering
            // None and every `combat` ask with it, so the fauna of the level
            // that IS water swam through him while he stood on its bottom.
            // CITED, NOT DROPPED: the `seq=`-word table still answers first,
            // and every accepted level reaches it — `present::tests` keeps that
            // true of ZARIA's, so this reach can no longer hide a mistyped
            // name. What the level's rows end with is unchanged: the look is
            // still held at its last row and a reaction still plays once; only
            // the SHEET of a pose the level never drew is his ground picture,
            // and it is the same cell his walk stands on, so the body the
            // world meets does not change with the pose (§one state, one body,
            // `Lion::gait_body_sheet`).
            _ => self.ground_picture(),
        }
    }

    /// THE GROUND PICTURE of a level that spells its lion's art itself: the
    /// stand the load resolved for him, and behind it the frame his walk
    /// stands on. One place for that order, because three arms of
    /// `running_sheet` ask it and `present::lion_playback` plays their rows in
    /// the same order — the picture and the rows cannot disagree about what he
    /// is wearing, and the body box is drawn from the same cell
    /// (`present::lion_body`).
    fn ground_picture(&self) -> Option<&str> {
        self.idle_sheet.as_deref().or(self.walk_sheet.as_deref())
    }

    /// The reaction this level's own states raise and the sheet it names —
    /// held here because the swim family is what carries it (`SwimMedium::hit`,
    /// the record read from the family's `AC_ENEMY_ATC` words). Asked only
    /// while the reaction runs: see the `Action::Hit` arm of `running_sheet`.
    fn hit_sheet(&self) -> Option<&str> {
        if self.hit_ticks == 0 {
            return None;
        }
        self.swim_medium.as_ref().and_then(|medium| medium.hit.as_ref()).map(|reaction| reaction.sheet.as_str())
    }

    /// The words the load resolved with his ground states — carried to
    /// the body and the picture exactly as their rows were.
    pub(crate) fn set_ground_picture(&mut self, walk: Option<&str>, idle: Option<&str>) {
        self.walk_sheet = walk.map(str::to_owned);
        self.idle_sheet = idle.map(str::to_owned);
    }

    /// Whether the WAIT (`[A_BORRING]`) is what is running: the only one
    /// of the three that asks for a sound.
    pub fn walkman_playing(&self) -> bool {
        matches!(self.walkman, Some(Walkman::Playing(_)))
    }

    /// Ticks the wait has been running. The caller asks the state's
    /// `smpauto` row at a tick of this count — the same clock the state's
    /// art plays at, so the radio starts on the row that asks for it.
    pub fn walkman_elapsed(&self) -> i64 {
        match self.walkman {
            Some(Walkman::Playing(tick)) => tick,
            _ => 0,
        }
    }

    /// Start the tool gesture: `ticks` is how long the authored state
    /// runs (its row list at its own pacing), so the caller that read
    /// the rows owns the timing. Only a lion standing still on the
    /// ground can begin one, and one gesture cannot be started twice.
    pub fn start_pry(&mut self, ticks: i64) -> bool {
        if self.pry_ticks > 0 || self.throwing() || !self.grounded() || self.climbing || ticks <= 0 {
            return false;
        }
        self.pry_ticks = ticks;
        self.pry_done = 0;
        // A tool in his hand answers before the radio does: the press is
        // the player asking for a thing to be done, and a pose he can
        // cancel with it does not get to finish first.
        self.walkman = None;
        true
    }

    /// Whether a tool gesture is still being played.
    pub fn prying(&self) -> bool {
        self.pry_ticks > 0
    }

    /// Rows of the gesture already played: the caller releases the thing
    /// being worked on at the row where the art does it.
    pub fn pry_done(&self) -> i64 {
        self.pry_done
    }

    // ---- throwing ------------------------------------------------------
    //
    // `A_RZUT` (`seq=throw`) is authored the way the stone gesture is:
    // `control=BY_TIME|CHECK_ALL|FRAME_REV`, `F=0,0` (nothing pushes
    // him), `T=10,10` (the body is not his to run with), eight 300 ms
    // rows and no loop. What it does with the fruit is not in the
    // record at all — the record only says `A_RZUT(1)=K_ALT` raises it —
    // so the engine reads the release off the picture: the last row of
    // the list is the first one whose art has no fruit in it, and that
    // is the row the caller lets go on.

    /// Let go with what he is carrying: on the ground the rows run with
    /// the feet planted, on air they are the air record's rows — the
    /// caller watches `throw_done()` against `throw_release_at()` for the
    /// row that opens the hand. His script keeps the two records
    /// (`A_RZUT`, `seq=throw` on the ground; `A_RZUT_UP`, `seq=i` on
    /// air); which one the ask runs is the caller's reading of the
    /// ground, and `release_at` is that record's own let-go row.
    pub fn start_throw(&mut self, rows: i64, release_at: i64) -> bool {
        if self.throw_ticks > 0
            || self.pry_ticks > 0
            || self.hit_ticks > 0
            || self.fighting()
            || self.diving()
            || self.diving_out()
            || self.departing()
            || self.chiselling()
            || self.climbing
            || rows <= 0
        {
            return false;
        }
        self.throw_ticks = rows;
        self.throw_done = 0;
        self.throw_release_at = release_at;
        // Letting go with anything ends the radio: same reading as the
        // tool above, the press is the player's word.
        self.walkman = None;
        true
    }

    /// Whether a throw is still being played.
    pub fn throwing(&self) -> bool {
        self.throw_ticks > 0
    }

    /// Rows of the throw already played, for the same reason as
    /// `pry_done()`: the picture, not the caller, says which row lets go.
    pub fn throw_done(&self) -> i64 {
        self.throw_done
    }

    /// The row of THIS gesture's record where the hand opens empty — the
    /// ground record's or the air record's, whichever `start_throw` was
    /// given.
    pub fn throw_release_at(&self) -> i64 {
        self.throw_release_at
    }

    // ---- fighting and being hit -----------------------------------------
    //
    // The lion's whole fight family is authored — `A_FIGHT` (`seq=fight`)
    // and the packa's `A_FG_PACKA` (`seq=fight2`), their `_DOWN`/`_UP`
    // variants chosen exactly as the raisers read (`K_DOWN` held, or on
    // air), `A_FIGHT_END` as the recovery, and `A_DOSTAL` (`seq=hit`)
    // as the reaction his script raises from EVERY state. Only the clock
    // is this engine's: one authored row list at the state-feed ÷4
    // scale, and the ATC window converted to ticks at the same scale,
    // so the strike lands at the rows the state arms it.

    /// Take an attack: the state's own rows run, feet planted on the
    /// ground (the pose is planted; the `_UP` variant keeps the air
    /// body), and the caller strikes only while `fight_hit_open()`
    /// says the authored window is open.
    ///
    /// A ground attack starts out of the WALK as well as out of standing
    /// still, because his own script raises it from there: `[A_WALK]`
    /// writes `A_FIGHT(1)=K_FIRE,K_F1` and `A_FG_PACKA(1)=K_FIRE,K_F2`
    /// beside the same lines in `[A_DRAP]`. The record does not know
    /// which key came first, so neither may this one: arrow-then-tool and
    /// tool-then-arrow both answer. The pose plants the feet — the
    /// stride's own speed goes on entry, exactly as a chained next blow
    /// drops it — and what moves him through the swing is that state's
    /// `FC` rows and nothing else (`apply_fight_pull`). The air `_UP`
    /// poses keep the air body: their records raise them on air only.
    pub fn start_fight(&mut self, spec: &FightSpec) -> bool {
        if self.hit_ticks > 0
            || self.diving()
            || self.diving_out()
            || self.pry_ticks > 0
            || self.throwing()
            || self.climbing
            || self.chisel_ticks > 0
            || self.departure_ticks > 0
            || self.departed
            || spec.blows.first().is_none_or(|blow| blow.atk_ticks <= 0)
        {
            return false;
        }
        if self.fight_phase != 0 {
            // A second press inside a running swing is his own raiser —
            // `A_FIGHT(x)=K_FIRE`, `A_FIGHT_DOWN(x)=K_FIRE`,
            // `A_FG_PACKA(x)=K_FIRE`, `A_FG_PACKA_DN(x)=K_FIRE` — so
            // the press is never dropped. It is not answered by cutting
            // the swing either: a blow cut in the middle is a body
            // holding a machete it is not swinging. The press is
            // stamped here and answered at the row where one blow ends
            // and its next begins (`step`), or — when the running
            // state writes no more blow to chain into — kept for
            // `fight_queued`.
            self.fight_press_tick = self.tick;
            return false;
        }
        self.fight_press_tick = NEVER;
        self.fight_phase = 1;
        // A blow answers before the radio does, exactly as the tool
        // gesture does: the press is the player asking for a thing to be
        // done, and a pose he can cancel with it does not finish first.
        self.walkman = None;
        self.fight_chain = spec.chain_on_press;
        self.fight_chain_hold = spec.chain_on_hold;
        self.fight_variant = spec.variant;
        // The `_UP` poses have no recovery of their own to chain into:
        // `[A_FIGHT_UP]`'s last rows hand straight back to the jump
        // (`A_FIGHT_UP(9)=AC_BREAK_NEXT` → A_JUMP), so the air attack
        // ends with the air attack. Only the ground poses name
        // `A_FIGHT_END` (`A_FIGHT(1)=AC_BREAK_NEXT`).
        self.fight_end = if spec.variant == FightVariant::Up { 0 } else { spec.end_ticks };
        self.fight_end_len = self.fight_end;
        self.fight_blows = spec.blows.clone();
        self.fight_cycle = spec.cycle_replay.clone();
        self.fight_blow = 0;
        self.fight_blow_runs = 1;
        self.arm_blow();
        self.fight_id += 1;
        if spec.variant != FightVariant::Up {
            self.speed_across = 0.0;
        }
        true
    }

    /// Puts the lion at the rows of the blow `fight_blow` names: its
    /// length, the strike windows those rows arm, and the rows that carry
    /// him. Every count is relative to that blow's first row, which is
    /// what lets a second blow start at a row in the middle of the
    /// state's list and still be read by the same laws.
    fn arm_blow(&mut self) {
        // Cycling back to the FIRST blow plays the cycle version when
        // the state has one: the same strike, without the rows that
        // draw the weapon out of the bag — that belongs to the attack
        // that starts the chain, and to that one only.
        let cycling = self.fight_blow == 0 && self.fight_blow_runs > 1;
        let blow = if cycling {
            self.fight_cycle.clone().or_else(|| self.fight_blows.get(self.fight_blow).cloned())
        } else {
            self.fight_blows.get(self.fight_blow).cloned()
        };
        let Some(blow) = blow else {
            self.fight_armed = None;
            self.fight_atk = 0;
            self.fight_windows.clear();
            self.fight_pull.clear();
            return;
        };
        self.fight_armed = Some(blow.clone());
        self.fight_atk = blow.atk_ticks;
        self.fight_elapsed = 0;
        self.fight_windows = blow.windows;
        self.fight_pull = blow.pull;
    }

    /// Which blow of the running attack this is: 0 is the first. The
    /// caller draws the rows of that one — `fight_blow_rows`, which
    /// is exactly what `arm_blow` armed, cycle version and all.
    pub fn fight_blow(&self) -> usize {
        self.fight_blow
    }

    /// The blow running right now: its own rows and their length. The
    /// caller plays and draws THESE, never the spec's by index — the
    /// first press drew the weapon out of the bag, a cycle replays
    /// the strike alone, and the picture must be the one the state
    /// actually armed.
    pub fn fight_blow_rows(&self) -> Option<&Blow> {
        (self.fight_phase == 1).then_some(self.fight_armed.as_ref())?
    }

    /// How many blows the running attack writes.
    pub fn fight_blow_count(&self) -> usize {
        self.fight_blows.len()
    }

    /// How many blows the running attack has ACTUALLY run: past
    /// `fight_blow_count` the chain is cycling its own blows again —
    /// which is what "three presses, three swings" looks like from
    /// the inside.
    pub fn fight_blow_runs(&self) -> u32 {
        self.fight_blow_runs
    }

    /// Whether a press of the attack key made inside a swing is still
    /// waiting to be answered: the chain has to be over (`fight_phase`
    /// back to 0) and the press no older than `FIGHT_BUFFER_TICKS`.
    /// The caller then starts the attack his stance asks for, and calls
    /// `fight_press_spent` so one press is never answered twice.
    pub fn fight_queued(&self) -> bool {
        self.fight_phase == 0 && self.tick - self.fight_press_tick <= self.props.fight_buffer_ticks
    }

    /// The buffered press has been answered.
    pub fn fight_press_spent(&mut self) {
        self.fight_press_tick = NEVER;
    }

    /// The attack ends where he stands: no pose, no sheathe, no press
    /// left waiting. The laws below run on the same tick, so whatever
    /// the player asked for — the jump, the step back — is what happens.
    fn end_fight(&mut self) {
        self.fight_phase = 0;
        self.fight_blows.clear();
        self.fight_cycle = None;
        self.fight_armed = None;
        self.fight_blow = 0;
        self.fight_blow_runs = 0;
        self.fight_atk = 0;
        self.fight_end = 0;
        self.fight_end_len = 0;
        self.fight_chain = false;
        self.fight_elapsed = 0;
        self.fight_windows.clear();
        self.fight_pull.clear();
        self.fight_press_tick = NEVER;
    }

    /// Whether the running pose gives way to the player this tick.
    ///
    /// The jump key is his own: `[A_FIGHT]` raises `A_JUMP_S(1)=K_JUMP`
    /// and `[A_FG_PACKA]` the same — the state names its way out into
    /// the jump family. The step back is this engine's, and a wider
    /// reading on purpose: those raisers are written on row 1 only,
    /// which in the window is a swing you cannot get out of, and the
    /// standing rule here is that a good implementation outranks a
    /// faithful one. So the jump key answers at any row, and so does the
    /// direction key on the side he is NOT facing — which is what a step
    /// back means to this body, since the keys do not steer him while
    /// the pose runs and his facing does not follow them: holding that
    /// key is a decision, not a drift.
    fn fight_gives_way(&self, input: &StepInput) -> bool {
        let facing_left = self.facing == Facing::Left;
        input.jump_pressed || (input.dir != 0 && (input.dir > 0) == facing_left)
    }

    /// Whether the chain is still being ASKED at a junction between two
    /// blows of the same attack. A press made inside the swing always
    /// counts (`fight_press_tick`). The key merely being held counts only
    /// for a weapon whose spec says holding it asks — ENGINE LAW at the
    /// player's word, see `FightSpec::chain_on_hold` and the field
    /// `fight_chain_hold` that carries it: the packa runs while the key
    /// is down, the machete needs a press per blow.
    fn chain_asked(&self, raw_use_held: bool) -> bool {
        self.fight_chain && (self.fight_press_tick != NEVER || (raw_use_held && self.fight_chain_hold))
    }

    /// The `FC` rows of the attack now running: the blow carries the
    /// body. Called after the pose has planted its feet and before the
    /// body is moved — the state's own rows are the only thing that
    /// lifts them (see `StateTimeline::pull` for which states write the
    /// word and `FC_PX_PER_UNIT` for its units). It is a FLOOR, not a
    /// veto: it never takes speed away, only gives what the row asked
    /// for, so a body already moving faster keeps its speed.
    ///
    /// The carry runs only while the player HOLDS a direction toward
    /// the side he is facing — `raw_dir` is what his keys actually
    /// say, not the planted shadow the pose runs on. ENGINE LAW, and
    /// the player asked for it: the rows write the word unconditionally,
    /// but an attack that slides the lion forward on its own reads as
    /// the animal lunging without being asked; pressing toward the
    /// blow is what asks. A key held against the facing already answers
    /// as the step back (`fight_gives_way`), and the air `_UP` rows
    /// carry with the air body as their own records raise them.
    fn apply_fight_pull(&mut self, raw_dir: i32) {
        if self.fight_phase != 1 || self.fight_variant == FightVariant::Up {
            return;
        }
        if raw_dir == 0 || (raw_dir > 0) != (self.facing == Facing::Right) {
            return;
        }
        let Some((_, _, pull_speed)) =
            self.fight_pull.iter().find(|(from, to, _)| self.fight_elapsed >= *from && self.fight_elapsed <= *to)
        else {
            return;
        };
        let carried = *pull_speed * if self.facing == Facing::Right { 1.0 } else { -1.0 };
        if self.speed_across.abs() < carried.abs() {
            self.speed_across = carried;
        }
    }

    /// Whether an attack or its end is being played.
    pub fn fighting(&self) -> bool {
        self.fight_phase != 0
    }

    /// True while the CURRENT attack sits at rows its own state armed
    /// with `ATC_ON`…`ATC_OFF`: the only ticks a strike may land, the
    /// original's one law of damage ("a bare touch never hurts").
    pub fn fight_hit_open(&self) -> bool {
        self.fight_phase == 1 && crate::combat::blow_is_out(self.fight_elapsed, &self.fight_windows)
    }

    /// Counts every started attack; a struck creature remembers the id
    /// so one swing never hits it twice.
    pub fn fight_id(&self) -> u32 {
        self.fight_id
    }

    /// The rest of the run of whatever is holding his body right now: a
    /// pass of the pickaxe's climb up the rock (`A_KILOF`), the stick's
    /// gesture at a boulder (`A_KAMIEN`), or his own plunge into and out
    /// of the water (`A_WPAD`, `A_WYJSCIE`). Those states keep the body —
    /// the pickaxe writes no `A_DOSTAL` exit at all, the stick's answer
    /// is the same one the player asked for (see `hit_from`), the water
    /// runs its rows under `lock` — so a hit that lands during one is
    /// paid for in energy and answered by no reaction of its own. Their
    /// own rows are therefore what the immunity has to cover, and it is
    /// counted against them (`hit_from`). What a player SEES of that
    /// window is a separate question, answered state by state there.
    fn holds_body_ticks(&self) -> i64 {
        self.chisel_ticks.max(self.pry_ticks).max(self.dive_ticks).max(self.exit_ticks).max(0)
    }

    /// Take a hit from the side of the world at `from_centre`: energy down
    /// by what the striker carries, then — unless he was at his tool or
    /// in the water — `A_DOSTAL`: the throw-back and the pose, until its
    /// rows end. The pickaxe climb is the script's own exception:
    /// `[A_KILOF]` writes no `A_DOSTAL` exit, and the reference build
    /// measured the original keeping right on climbing through a rhino
    /// hit. The stone gesture (`[A_KAMIEN]`, the stick at a boulder) is
    /// answered the same way because the player asked the two tools to
    /// behave alike (2026-12-01: "same behaviour like with kilof should
    /// be with stick") — it does name an `A_DOSTAL` exit at its first
    /// row, and playability outranks that here: a blow at the stone
    /// costs energy and the work on the boulder goes on. The water
    /// states are answered for the third reason: they are `F=0,0 G=0,0`
    /// with their rows under `lock`, so no other state can own the body
    /// while they run — and a thing that lives in the water can only
    /// ever reach him there. In every case the energy still drops: the
    /// original's hit line ("damage 10 -> lion energy 90") is
    /// the same whether the reaction runs. None of this reaches a tool
    /// swung at NOTHING (`A_KAMIEN_PR`/`A_KILOF_PR`) or held out off the
    /// ground: those never became an act on anything, so a blow there is
    /// answered as anywhere else — the reaction, its blink, and its
    /// window: the reaction's rows, never shorter than the grace floor
    /// (`HIT_GRACE_TICKS`), and no longer than what is holding the body
    /// (the user, 2026-12-01: "this behavious should only touch case
    /// when item is used in proper places, using it in air not giving
    /// effect of immortality nor cancel blinking").
    pub fn hit_from(&mut self, from_centre: f32, damage: f32, for_ticks: i64) -> bool {
        if self.hurt_cd > 0.0 {
            return false;
        }
        self.pay_a_blow(damage);
        // The IMMUNITY is the animation his body is IN: the reaction's
        // own rows when the reaction can play — at the water, the
        // family's own `[A_HIT]` pass, the caller's number never shorter
        // (`Lion::his_families_reaction_ticks`, the owner's ask of
        // 2026-12-16 that the reaction stand fully) — and the rest of the climb
        // or the plunge when one of THOSE keeps the body — a pickaxe
        // pull up the rock outlasts the reaction's rows, and the player
        // asked for that climb to be his i-frame window (the user,
        // 2026-12-01: "for whole animation character should have
        // i-frame(be immortal)").
        let reaction = for_ticks.max(self.his_families_reaction_ticks());
        self.hurt_cd = reaction.max(self.holds_body_ticks()).max(self.props.hit_grace_ticks).max(1) as f32 * PHYS_DT;
        // The BLINK is not the same window there. A ladder, a rope, the
        // ground: it ends with the immunity, at the reaction's own rows,
        // as ever. At the rock and at the boulder his tool pose is the
        // only thing on screen, and the player asked for that pose and
        // nothing over it: the blink goes. Under water the pose is his
        // own and holds no other signal, so there the window is still
        // shown (`holds_body_ticks`).
        self.blink_cd = if self.chisel_ticks > 0 || self.pry_ticks > 0 { 0.0 } else { self.hurt_cd };
        if self.chisel_ticks > 0 || self.pry_ticks > 0 || self.diving() || self.diving_out() {
            return true; // hit, but the tool or the water keeps the body
        }
        // Every other state hands to the reaction; it cancels whatever
        // else was running.
        self.fight_phase = 0;
        self.pry_ticks = 0;
        // …and a blow ends the tool held out at nothing. His script
        // raises this reaction out of EVERY state, both wind-ups
        // included, and neither of them names a way back into itself:
        // the only way he lifts the tool again is the key, pressed again.
        self.wind_tool = None;
        // A throw cut before its last row never let go of anything: the
        // caller's release watch needs a live gesture, and this one is
        // over — no fruit is spent.
        self.throw_ticks = 0;
        self.throw_done = 0;
        // …and the radio is put away by the same blow: his script raises
        // this reaction out of every state, and the Walkman is one of them.
        self.walkman = None;
        self.hit_ticks = reaction.max(1);
        let away = if self.centre - from_centre > 0.5 {
            1.0
        } else if self.centre - from_centre < -0.5 {
            -1.0
        } else {
            // Dead on top of the striker: thrown off the way he faces.
            match self.facing {
                Facing::Right => -1.0,
                Facing::Left => 1.0,
            }
        };
        self.speed_across = away * self.props.hit_impulse_across;
        self.speed_down = -self.props.hit_impulse_up;
        self.grounding = None;
        true
    }

    /// Whether the hit reaction is being played.
    pub fn hurting(&self) -> bool {
        self.hit_ticks > 0
    }

    /// Whether the body is inside the countdown a landed hit arms — the
    /// window in which no second blow reaches him and no body shoves him
    /// sideways. The shipped game counts the same gate (`hit_cd`); what
    /// it looks like is the engine's reading (see the file header).
    pub fn in_hit_window(&self) -> bool {
        self.hurt_cd > 0.0
    }

    /// Whether he is being drawn every OTHER step right now: the one
    /// visible half of the window a hit arms, so a blow that took energy
    /// is not invisible until the interface's head changes. Its length is
    /// the reaction's own rows — except at the rock and the boulder,
    /// where his tool gesture is the only thing on screen and the player
    /// asked for the pose and nothing over it (`hit_from`).
    pub fn blinking(&self) -> bool {
        self.blink_cd > 0.0
    }

    pub fn energy(&self) -> f32 {
        self.energy
    }

    /// Start him at a given life. The level's own number is
    /// `ENERGY_AT_START`; a scenario may ask for less (the game's
    /// `--energy`), and the number never leaves 0…full.
    pub fn set_energy(&mut self, value: f32) {
        self.energy = value.clamp(0.0, self.props.energy_at_start);
    }

    /// The balloon's own rule: `+32`, clamped to the full 100, and
    /// skipped outright at full energy — the reference build's shipped
    /// pickup path (PR-536). Returns whether the number moved.
    pub fn heal(&mut self, amount: f32) -> bool {
        if self.energy >= self.props.energy_at_start {
            return false;
        }
        self.energy = (self.energy + amount).min(self.props.energy_at_start);
        true
    }

    pub fn out_of_energy(&self) -> bool {
        self.energy <= 0.0
    }

    /// A life that starts again starts as the level began: energy back
    /// to the start value, the hit grace cleared. The caller spends a
    /// life first — this only refills the number the HUD's head shows.
    pub fn restore_energy(&mut self) {
        self.energy = self.props.energy_at_start;
        self.hurt_cd = 0.0;
        self.blink_cd = 0.0;
    }

    /// True while the grip is actually moving the body — the climb
    /// animation advances only on these ticks (see `climbing_moving`).
    pub fn climbing_moving(&self) -> bool {
        self.climbing_moving
    }

    // One body built field by field, beside the struct it fills — the
    // same reason `world::World::boot` carries its allow: splitting a
    // constructor would move a default away from the field it sets.
    #[allow(clippy::too_many_lines)]
    pub fn new(centre: f32, foot_line: f32, props: Tunables) -> Self {
        Self {
            centre,
            foot_line,
            speed_across: 0.0,
            speed_down: 0.0,
            facing: Facing::Right,
            grounding: None,
            animator: Animator::new(),
            tick: 0,
            last_ground_tick: NEVER,
            last_press_tick: NEVER,
            prev_jump_held: false,
            jump_cut: false,
            launched: false,
            launch_vx: 0.0,
            in_jump: false,
            thrown_from: None,
            climb: None,
            climbing: false,
            climbing_rope: false,
            climb_pace_px_per_second: props.climb_pace_fallback_px_per_s,
            wind_tool: None,
            wind_ticks: 0,
            pour_ask: false,
            climbing_moving: false,
            chisel: None,
            chisel_ticks: 0,
            chisel_chop: false,
            up_intent: false,
            down_intent: false,
            walled_at: NO_WALL,
            water: None,
            dive_ticks: 0,
            exit_ticks: 0,
            exit_len: 0,
            dive_done: 0,
            dive_carry_to: None,
            dive_paid: false,
            pry_ticks: 0,
            pry_done: 0,
            throw_ticks: 0,
            throw_done: 0,
            throw_release_at: 0,
            energy: props.energy_at_start,
            hurt_cd: 0.0,
            blink_cd: 0.0,
            hit_ticks: 0,
            fight_phase: 0,
            fight_variant: FightVariant::Ground,
            fight_atk: 0,
            fight_end: 0,
            fight_elapsed: 0,
            fight_windows: Vec::new(),
            fight_pull: Vec::new(),
            fight_id: 0,
            fight_press_tick: NEVER,
            fight_chain: false,
            fight_chain_hold: false,
            fight_end_len: 0,
            fight_blows: Vec::new(),
            fight_cycle: None,
            fight_armed: None,
            fight_blow: 0,
            fight_blow_runs: 0,
            death_ticks: 0,
            death_runs: 0,
            departure_ticks: 0,
            departed: false,
            walkman: None,
            walkman_end_rows: 0,
            ride: None,
            ride_records: None,
            ride_mount: None,
            ride_moor: None,
            ride_roof: Vec::new(),
            ride_boarded: false,
            ride_parked: false,
            landing_asked: false,
            ride_steer: None,
            ride_auto: false,
            ride_of_the_level: false,
            arena: None,
            free_flight_from: None,
            driven_again_from: None,
            ride_his_own_sky: false,
            ride_idle_for: 0.0,
            ride_bored: None,
            ride_bored_shown: 0,
            ride_owed: false,
            view_owed: false,
            walk_sheet: None,
            idle_sheet: None,
            swim_medium: None,
            levels_current: None,
            left_his_levels_corridor: false,
            swimming: None,
            stand_ticks: 0,
            ladder: None,
            ladder_idle: 0,
            ladder_draw: 0x2d65 | 1,
            turn_run: None,
            his_mount: None,
            mounted: None,
            held_tool: None,
            mount_boarded: false,
            boarded_at: None,
            his_finish: None,
            finishing: None,
            level_finished: false,
            fire_family: None,
            firing: None,
            shot_ask: None,
            row_sound_ask: None,
            props,
        }
    }

    /// External launch (a catapult fling): override vertical velocity
    /// and leave the ground. Jump-cut and grace stamps are neutralized
    /// so the fling cannot be cut or chained into a coyote jump.
    pub fn launch(&mut self, speed: f32, drift_across: f32) {
        self.speed_down = -speed;
        self.speed_across = drift_across;
        self.launch_vx = drift_across;
        // A fling is not a jump (`Water::column_at` reads the difference).
        self.in_jump = false;
        // Turn toward the throw's target (a catapult aims at the
        // ladder on its left); the player can still steer mid-arc.
        if drift_across < 0.0 {
            self.facing = Facing::Left;
        } else if drift_across > 0.0 {
            self.facing = Facing::Right;
        }
        self.grounding = None;
        self.jump_cut = true;
        self.launched = true;
        self.last_ground_tick = NEVER;
        self.last_press_tick = NEVER;
    }

    /// A surface throws him up — the branch of a grown plant, the level's
    /// trampoline (2026-12-04, the user: "branches (jbranch_jbranch.png)
    /// should works as trempoline, similar like catapolt mechanism on
    /// begining of zaria 1, but throwing higher"). Unlike `launch` this
    /// carries no arc of its own: his horizontal motion stays his and air
    /// control stays his — the same control the plant's spring law keeps
    /// (2026-12-03). A bounce is neither a jump nor a fling: `Water::column_at`
    /// reads those three apart, and the jump-cut cannot shorten what he
    /// never asked for.
    pub fn bounce(&mut self, up: f32) {
        self.speed_down = -up;
        self.in_jump = false;
        self.grounding = None;
        self.jump_cut = true;
        self.last_ground_tick = NEVER;
    }

    pub fn respawn(&mut self, centre: f32, foot_line: f32) {
        self.centre = centre;
        self.foot_line = foot_line;
        // The engine put him there, at the mark the level's own crown
        // turned at — so the view comes to it. Said here, asked at the
        // camera; the law is at that ask.
        self.view_owed = true;
        // …and that place is where the view stands, corridor law included:
        // a life sent back west of the corridor's far wall is a life in the
        // level's teaching water again, and the way-back latch starts over
        // from there (`lion::current`, and §THE PLACE THE LEVEL NAMED IS
        // WHERE ITS VIEW STANDS in docs/rendering-and-camera.md).
        self.left_his_levels_corridor = false;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        self.grounding = None;
        self.launched = false;
        self.launch_vx = 0.0;
        self.climbing = false;
        self.climbing_moving = false;
        // A gait in a medium the level authored starts again from the
        // place the level put him at: if that place has no floor, the
        // next tick's own rule puts him back in the water; if it does,
        // he stands there like any other level's next life does.
        self.swimming = None;
        // A chain belongs to a running gait: the new life's idle clock
        // starts fresh, as the ride's wait does below.
        self.ladder = None;
        self.ladder_idle = 0;
        self.turn_run = None;
        // The mount ride is a ride: the crown's respawn drops it with
        // everything else (the balloon's law above, the same words).
        // The level's mount and its zone stay — the new life may
        // reach the marked arrival with the reins again, and the
        // reins themselves are the kit's, not this model's.
        self.mounted = None;
        self.mount_boarded = false;
        self.boarded_at = None;
        // A finish walk belongs to the ride that raised it; the
        // respawn starts neither. (The door it raises ends the level
        // when it completes, so a new life only ever meets an
        // unfinished walk — the same honesty the mount's words above
        // keep.)
        self.finishing = None;
        // A pose belongs to the gait or the walk it was raised from;
        // the respawn starts neither, and a half-finished ask must
        // not put a bolt into the water the new life has not thrown.
        self.firing = None;
        self.shot_ask = None;
        self.row_sound_ask = None;
        self.up_intent = false;
        self.down_intent = false;
        // A dive that was cut short by falling out of the world is over;
        // its rows must not still be running at the spawn.
        self.dive_ticks = 0;
        self.exit_ticks = 0;
        self.dive_done = 0;
        self.dive_carry_to = None;
        // An attack or a hit reaction cut short dies with the fall.
        self.hit_ticks = 0;
        // …and so does an arrival at the bottom: the spawn puts him on his
        // feet, not in the middle of his stand (`Lion::stand_playback`).
        self.stand_ticks = 0;
        self.hurt_cd = 0.0;
        self.blink_cd = 0.0;
        self.fight_phase = 0;
        // …and so does a throw: the fruit was not let go, and no fruit
        // was spent, so nothing is left hanging in the world.
        self.throw_ticks = 0;
        // …and so does the radio: he was sitting when he sat down, and
        // the spawn puts him back on his feet.
        self.walkman = None;
        // A pose cut short by falling out of the world does not come
        // back with him either — neither does the tool held out.
        self.wind_tool = None;
        // And neither does a balloon ride: the spawn puts him back on his
        // feet, and the ride's own fields — its records, the balloon's
        // picture, the roof, the landing word — belong to the sky he did
        // not survive. His balloon is not spent with him: a ride that had
        // taken his balloon out of the world gives it back at the spawn,
        // so the level still has the mount and the stand can be asked to
        // walk to it again (§the cycle, `call_balloon`).
        // ONE exception, the user's law of the sky (2026-12-07): when
        // the LEVEL opened the ride — the ride that drives itself from
        // the level's own start — the next life owes that sky, and the
        // records, roof and mount stay with him so the re-opening has
        // them when the deflation's rows run out (`step_deflation`,
        // `open_ride_in_air`'s law). A ride he called from the crown
        // still goes with the fall, cycle and all, exactly as §Q2's
        // walked-and-flew-again recordings describe that one.
        if self.ride_auto {
            self.ride_owed = self.ride.is_some();
        } else {
            self.ride_parked |= self.ride.is_some();
            self.ride_records = None;
            self.ride_mount = None;
            self.ride_moor = None;
            self.ride_roof = Vec::new();
        }
        self.ride = None;
        self.ride_steer = None;
        self.ride_bored = None;
        self.ride_idle_for = 0.0;
        self.ride_boarded = false;
        self.landing_asked = false;
        self.fight_blows.clear();
        self.fight_cycle = None;
        self.fight_armed = None;
        self.fight_blow = 0;
        // The level's ending does not come back with him: the departure
        // and the answer it leaves (`departed`) both go with the fall.
        self.departure_ticks = 0;
        self.departed = false;
        // Stale grace stamps must not fire a phantom jump at the spawn.
        self.last_ground_tick = NEVER;
        self.last_press_tick = NEVER;
        self.prev_jump_held = false;
        self.jump_cut = false;
        self.in_jump = false;
    }

    pub fn grounded(&self) -> bool {
        self.grounding.is_some()
    }

    /// True while the body is in the arc of a jump it asked for — his own
    /// verb, not any fall. The level's water already asks for this split
    /// inside `step` (`Water::column_at`: a leap crosses the head of a
    /// fall, a step does not), and the sound list asks for it too: ZARIA.01
    /// writes a row named `jump` for exactly this and nothing else, so the
    /// one who knows which leaving-the-ground he chose is the lion.
    pub fn in_jump(&self) -> bool {
        self.in_jump
    }

    /// Stand on a temporary support — a gadget's animated surface
    /// (the catapult plant while its throw cycle plays). The caller
    /// re-applies it each tick while active, exactly like terrain
    /// re-grounds every step; walking or jumping off breaks it
    /// naturally. The sentinel index never matches a terrain
    /// segment, so the ordinary grounded-follow just lets go.
    pub fn set_temp_ground(&mut self) {
        self.grounding = Some(usize::MAX);
    }

    /// Stands on the level's OWN ground — terrain, a platform, a creature —
    /// and not on a gadget's temporary support (`set_temp_ground`, whose
    /// sentinel index is never a terrain segment). A machine holding him
    /// needs that difference: the roped spring keeps asking along its whole
    /// line while it is the only thing under him, and the chain ends when
    /// the level takes him back (`gadgets::spring_the_rope`).
    pub fn on_level_ground(&self) -> bool {
        self.grounding.is_some_and(|support| support != usize::MAX)
    }

    /// Whether this body has fallen past the line its own level puts out
    /// of the world (`LevelInfo::death_line`). It is NOT the bottom of the
    /// picture: the level's own backdrop ends 500 px above it, so a body
    /// leaves what the player can see and keeps falling for half a screen
    /// before the level answers — which is what makes a pit read as a pit
    /// instead of a blink.
    pub fn fell_out_of_the_world(&self, line: f32) -> bool {
        self.foot_line > line
    }

    pub fn action(&self) -> Action {
        // THE LEVEL'S OWN ENDING WALK OUTRANKS EVERYTHING: the ride
        // reaching the mark the level places raised it and nothing else
        // answers it — not a blow, not the deflation, not a key of
        // his. Its legs are his picture while they run, and their
        // ending IS the level's end (`step_mount`, `step_finish`).
        if let Some(leg) = self.finishing {
            return match leg {
                FinishLeg::Finish(_) => Action::FinishLevel,
                FinishLeg::Change(_) => Action::ChangeLevel,
            };
        }
        if self.death_ticks > 0 {
            Action::Death
        } else if self.departure_ticks > 0 || self.departed {
            Action::Departure
        } else if let Some(phase) = self.ride {
            // The ride answers ahead of the hit, the air and the stand:
            // while it runs its states are his body and his picture, and
            // the flight's air is not the platformer's `Air` pose.
            phase.action()
        } else if self.dive_ticks > 0 {
            Action::Dive
        } else if self.diving_out() {
            Action::DiveOut
        } else if self.chisel_ticks > 0 {
            Action::Chisel
        } else if self.hit_ticks > 0 {
            Action::Hit
        } else if let Some(run) = self.firing {
            // A weapon pose the gait or the ground state is under IS
            // his state to the picture and to the shot ask — but only
            // while its raiser runs: `step_firing` ends the pose the
            // moment the body leaves that state or a blow takes it
            // (the reaction's record hands back to the gait, never
            // to a pose, which is why `Action::Hit` already outranks
            // this arm above).
            run.action()
        } else if let Some(gait) = self.swimming {
            // In the medium the gait IS the body: while it runs its
            // states are his pose. A blow taken still outranks it —
            // every state of the family raises `AC_ENEMY_ATC`, and the
            // reaction's own record hands `AC_BREAK_NEXT` back to the
            // gait, which is what `step_swimming` keeps running under
            // the reaction.
            gait.action()
        } else if self.fight_phase == 2 {
            Action::FightEnd
        } else if self.fight_phase == 1 {
            match self.fight_variant {
                FightVariant::Ground => Action::Fight,
                FightVariant::Down => Action::FightDown,
                FightVariant::Up => Action::FightUp,
            }
        } else if self.pry_ticks > 0 {
            Action::Pry
        } else if self.throw_ticks > 0 {
            if self.grounded() { Action::Throw } else { Action::ThrowUp }
        } else if self.climbing {
            Action::Climb
        } else if self.wind_tool.is_some() {
            Action::Wind
        } else if let Some(phase) = self.walkman {
            match phase {
                Walkman::Sitting(_) => Action::Walkman,
                Walkman::Playing(_) => Action::Boring,
                Walkman::Ending(_) => Action::BoringEnd,
            }
        } else if self.grounded() && self.up_intent && self.speed_across.abs() <= self.props.walk_eps {
            Action::LookUp
        } else if self.grounded() && self.down_intent && self.speed_across.abs() <= self.props.walk_eps {
            Action::LookDown
        } else if !self.grounded() {
            Action::Air
        } else if self.speed_across.abs() > self.props.walk_eps {
            Action::Walk
        } else {
            Action::Idle
        }
    }

    pub fn animator(&mut self) -> &mut Animator {
        &mut self.animator
    }

    /// Which row of the state's own row list is on screen right now. For
    /// the one state whose rows name another sheet — `[A_TO_BOR]`, sitting
    /// down with the radio — this IS the picture (`StateTimeline::row_art`).
    pub fn anim_row(&self) -> usize {
        self.animator.row()
    }

    /// A face stopped him this tick. Said ONCE per face and not once per
    /// tick — he is against it every tick he keeps walking into it, and
    /// what a `--script` run has to answer is which face it was and where
    /// he came to rest at it.
    fn met_a_wall(&mut self, face: f32) {
        if (self.walled_at - face).abs() >= 0.01 {
            log::debug!("a wall at {face:.0} stops him at ({:.0},{:.0})", self.centre, self.foot_line);
            self.walled_at = face;
        }
    }
}

/// Move `v` toward `target` by at most `max_delta` (constant-accel
/// ramp; shared by the lion and the creatures).
pub fn approach(value: f32, target: f32, max_delta: f32) -> f32 {
    (target - value).abs().min(max_delta).copysign(target - value) + value
}

#[cfg(test)]
mod tests;
