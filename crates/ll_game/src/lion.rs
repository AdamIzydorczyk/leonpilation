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

use ll_cook::manifest::StateTimeline;

use crate::combat::start_fight;
use crate::config::spawn_point;
use crate::entities::{start_chisel, start_wind};
use crate::gadgets::climb_zone;
use crate::items::ItemKind;
use crate::keymap::KeyAction;
use crate::level_build::world_size;
use crate::mechanics::{start_pry, water_this_tick};
use crate::playback::Animator;
use crate::playback::offered_climb_pace;
use crate::rows::{self, Tempo};
use crate::state::Game;
use crate::terrain::Terrain;
use crate::thrown::Thrown;
use crate::thrown::{start_throw, throw_hand};
use crate::tunables::Tunables;

/// Simulation step: 120 Hz. Twice typical vsync, so no render
/// interpolation is needed (physics never lags a rendered frame).
pub const PHYS_DT: f32 = 1.0 / 120.0;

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
/// (`main::offered_climb_pace` reads the art, and uses this as the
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Right,
    Left,
}

/// One physics tick of player intent, latched by the event loop between
/// frames (winit delivers presses as events; the fixed step consumes
/// them — `platformer` skill: record in Update, consume in the tick).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepInput {
    /// -1, 0, +1 horizontal intent.
    pub dir: i32,
    /// What the direction keys SAY, walking or not: normally `dir`,
    /// and a key held without any intent to move still says it. The
    /// fight's `FC` carry answers this, not `dir` (see
    /// `Lion::apply_fight_pull`); every other law of the body asks
    /// `dir`.
    pub push: i32,
    /// A fresh press this tick (true on exactly one tick per press).
    pub jump_pressed: bool,
    /// Jump key currently down.
    pub jump_held: bool,
    /// Up/Down currently held (ladder & rope climbing intent).
    pub up: bool,
    pub down: bool,
    /// A fresh equipment-cycle press this tick (handled by the HUD,
    /// not by the lion).
    pub equip_pressed: bool,
    /// A fresh "use the held tool" press this tick (the level's
    /// machinery answers it, not the lion's movement).
    pub use_pressed: bool,
    /// A fresh "let go with what I am carrying" press this tick
    /// (`K_ALT` of his records; the caller answers it with `A_RZUT`,
    /// exactly as it answers `use_pressed` with the attack states).
    pub throw_pressed: bool,
    /// The tool key currently down. The records raise their attack
    /// states at EVERY row of the running one on `K_FIRE`, and the
    /// reference build evaluates those conditions against the live
    /// key, not an edge (`ll_play.c::live_bits_with`) — so a held
    /// tool key keeps asking, and the chain of a state that chains
    /// runs on for as long as it is held (see `Lion::step`).
    pub use_held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    /// A life spent: the deflation (`A_DEAD`, `seq=death`). The state
    /// is asked for by nothing the lion does — it is what losing a life
    /// LOOKS like now (see `start_deflating`) — and its rows answer no
    /// key and no world until they have run: `A_DEAD(33)=AC_TIME` is
    /// the state's own end, its `|K_ANY` a skip the caller may honour
    /// sooner. Nothing of the platformer runs through it.
    Death,
    Walk,
    Air,
    Climb,
    /// Going into the water: the authored `A_WPAD` (`seq=wet`), entered
    /// only where the level says the water is. The body holds and keeps
    /// the direction he was going; the art runs. See `start_dive`.
    Dive,
    /// `A_WYJSCIE`, the way out — the state that carries the level's own
    /// exit point (`pos 1020,692`) and turns the body left (`ldir`).
    DiveOut,
    /// The authored look-up gesture (`A_LOOKUP`) while the up key is
    /// held on the ground away from a climbable — watching the heights,
    /// never a jump.
    LookUp,
    /// The authored crouch (`A_LOOKDOWN`, `seq=look_dn`) while the down
    /// key is held on the ground away from a climbable. Its own rows say
    /// what it is: `1,200 2,200 3,200 4,200 5,300,WAIT !K_DOWN 4,200
    /// 3,200 2,200 1,200` — he squats, holds while the key is held
    /// (`WAIT !K_DOWN`), and stands back up. This is also the stance his
    /// Down-held blow rises from (`A_LOOKDOWN(4)=K_FIRE,K_F1` starts
    /// `A_FIGHT_DOWN` from row 4 of exactly these rows), so the crouch is
    /// not decoration: it is the guard he attacks from.
    LookDown,
    /// The tool wind-up with nothing to work on (`A_KAMIEN_PR` with the
    /// stick, `A_KILOF_PR` with the pickaxe, `seq=stone` / `seq=use`):
    /// the tool key is held, the tool is in his hand, and neither the
    /// level's stone nor its rock answers here. His script raises these
    /// two states for exactly that case — `A_KAMIEN_PR(1)=K_FIRE,K_F3`
    /// and `A_KILOF_PR(1)=K_FIRE,K_F4`, with no target word in either
    /// condition — and both end the same two ways, `!K_FIRE` (the key
    /// let go) and `!K_F3`/`!K_F4` (the tool out of his hand). The art
    /// is the same sheet as the real gesture, wound up and back down
    /// again and nothing else: `0,300 1,300 2,300 3,300 2,300 1,300
    /// 0,300` — he lifts the tool, holds it there while the key is
    /// held, and lowers it.
    Wind,
    /// The Walkman: `[A_TO_BOR]`, sitting down with the radio. `[A_DRAP]`
    /// raises it on `AC_TIME` — his own standing state's clock running out
    /// (see `start_walkman`) — and the sitting is nothing but its rows:
    /// six of `idle` walking backwards settle him, and over its last five
    /// he takes the radio out, those rows naming the `borring` sheet frame
    /// by frame (`StateTimeline::art`) while `VOL_MUSIC` walks 170→40.
    /// `seq=idle` is the state's own word; the art of its last five rows
    /// is not, and that is the one case on this level where the two
    /// differ (`art_switches`).
    Walkman,
    /// `[A_BORRING]` — the level's own word for the wait, and the sheet
    /// his art comes from now. `sample=2` names `metal.wav`, the radio
    /// itself, and `smpauto` on its second row says WHERE in the state to
    /// ask it. Its rows loop (`12,0` back to row 4) and write no end.
    /// ENGINE READING (README): the wait holds until the player asks to
    /// go — a key of any kind, which is what the state's own `|K_ANY`
    /// raises, and the only reading that cannot trap the player in a pose
    /// the level gave no length to.
    Boring,
    /// `[A_BOR_END]`: putting it away. Three `borring` rows back down
    /// (frames 3, 2, 1) with `VOL_MUSIC` climbing 60→190, and its own
    /// `AC_BREAK_NEXT` straight back to `[A_DRAP]` — standing.
    BoringEnd,
    /// The authored stone gesture (`A_KAMIEN`, `seq=stone`): the lion
    /// works on something with the tool in hand. Feet planted, the
    /// gesture played once.
    Pry,
    /// The authored throw (`A_RZUT`, `seq=throw`): eight 300 ms rows,
    /// `F=0,0` (no push) under a `T=10,10` cap — he stands and lets go.
    /// His own raiser is `A_RZUT(1)=K_ALT`, and the record never says at
    /// which row the fruit leaves his hand: the picture answers that, and
    /// the caller releases it at the LAST row, the first one whose art has
    /// no fruit in it (see `start_throw`). The `_UP` variant
    /// no fruit in it (see `start_throw`). The `_UP` variant
    /// (`A_RZUT_UP`, `seq=i`) is the same ask on air, and `Action::ThrowUp`
    /// runs it.
    Throw,
    /// The same ask on air: `A_RZUT_UP` (`seq=i`), the record his
    /// script keeps for a throw asked between jumps. Nothing about
    /// the ask changes — the same press, the same bag, the release
    /// off the same last-row-of-the-art law — only the record run.
    ThrowUp,
    /// The authored pickaxe climb (`A_KILOF`, `seq=use`): he cuts holds
    /// in the rock and the state's own rows pull him up them. Only the
    /// level's `KILOF_PL` box starts it; only its `RECT` band ends it.
    Chisel,
    /// The authored attack on the ground — `A_FIGHT` (`seq=fight`) with
    /// the machete, `A_FG_PACKA` (`seq=fight2`) with the packa. His
    /// rows arm and disarm the hit (`ATC_ON`/`ATC_OFF`); the caller
    /// tests its strikes only while the window is open.
    Fight,
    /// The Down-held variant: `A_FIGHT_DOWN` (`seq=fight_dn`) /
    /// `A_FG_PACKA_DN` (`seq=fight2_dn`).
    FightDown,
    /// The airborne variant: `A_FIGHT_UP` (`seq=fight_up`) /
    /// `A_FG_PACKA_UP` (`seq=fight2_up`) — `F=180,0 G=0,55`, a slow
    /// hang while the strike runs. ENGINE READING: this engine keeps
    /// its own gravity law running through it rather than the state's
    /// own force pair.
    FightUp,
    /// `A_FIGHT_END` (`seq=fight`): the recovery the script hands to
    /// after the attack — the raised pose held (the authored 1800 ms
    /// row) and the way back down.
    FightEnd,
    /// `A_DOSTAL` (`seq=hit`): the hit reaction every one of his
    /// states raises (`A_DOSTAL(1)=AC_ENEMY_ATC`) — thrown back from
    /// what struck him (`I -320,-250`) and holding it until the strike
    /// lets go. See `hit_from`.
    Hit,
    /// `A_ODLOT` (`seq=end`): the departure. The level's last animal
    /// takes him and carries him off; his own record is the whole
    /// description — rows 1..19 under `lock` (`unlock` only at row 20),
    /// `G=0,0` so the body is not his to hold up, `T=30,30`, and one
    /// way out, its own length (`A_DEAD(32)=AC_BREAK_NEXT`). Nothing of
    /// the platformer runs while it plays. See `start_departure`.
    Departure,
    /// The balloon ride his own states author, read whole by
    /// `load_balloon_ride` and run by `step_ride` (the RAN.01 census
    /// answers 5 and 6). `[A_MA_KORONE]`: he wears the crown that was
    /// turned — the meet signal answered by HIS record, which is what
    /// opens the chain — and the state answers its side words for the
    /// walk to his balloon.
    BalloonWear,
    /// `[A_GO_TO_BALON_L/R]` (`G=400,0`, `T=90,90`): the walk to the
    /// balloon his own descriptor placed, toward the side it stands on.
    BalloonToBalloon,
    /// `[A_GO_BALON1 →] A_GO_BALON` (`uj11` rows 46→1, `LOCK`): the
    /// arrival's one-row hitch and the inflation, his records' length.
    BalloonBoard,
    /// `[A_FLY_WUL]` (`G=0,0`, `T=90,90`): the ride itself, steered by
    /// the four control keys through `A_UP_WUL`/`A_DOWN_WUL`/
    /// `A_LEFT_WUL`/`A_RIGHT_WUL` (`F=1000` thrust, per-axis caps),
    /// under the roof the level's own `sufity=` line draws.
    BalloonFly,
    /// `[A_START_LAD1]` (`G=0,200`): the descent the landing word asks
    /// for — `K_GEN2`, raised by a popped balloon's own `A_DEAD` row 6.
    BalloonLand,
    /// `[A_LADOW]` (`uj11` 1→46, ending `unlock,ldir`): set down, and
    /// the stand he called the balloon from.
    BalloonSetDown,
}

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
    /// see `Water::takes`.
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
    /// (`main::DEFLATION_CARRY_VIEW_PER_S`).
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
    /// caller every tick (`lib::answer_the_ground_the_levels_bird_waits_on`)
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

/// Which of the Walkman's three states is running. The two that end by
/// themselves carry the rows they have left; the wait carries the ticks it
/// has been running instead, because its rows are a loop with no end in
/// them and its `smpauto` row is asked at a tick of that count.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Walkman {
    /// `[A_TO_BOR]`, sitting down: rows of it left to run.
    Sitting(i64),
    /// `[A_BORRING]`, the radio playing: ticks since it began.
    Playing(i64),
    /// `[A_BOR_END]`, putting it away: rows of it left to run.
    Ending(i64),
}

/// Which state of the flight's own wait is running (`BoredWait`,
/// `Lion::start_bored_wait`, `Lion::step_bored_wait`). Like the
/// Walkman's, the one-shot states are counted in their own rows and
/// hand on when those rows end, and the wait knows no end but the
/// player's key and its own rows. The BODY keeps flying while this runs
/// — `ride_fly` asks nothing of the keys for these ticks — and only the
/// picture changes, to the states' own `uj01`/`uj06`/`uj07` art.
#[derive(Clone, Copy, Debug)]
enum Bored {
    /// `[A_BORING]`: rows of it left to run; the two branch words the
    /// entry writes are raised by the engine when they end.
    Entering { left: i64 },
    /// One of the two waits: the branch, the position within it, and the
    /// rows of the current state left to run.
    Waiting { branch: usize, at: usize, left: i64 },
}

/// The balloon ride a level's lion states author between them, read
/// whole at load or not at all — RAN.01 writes it end to end and the
/// engine runs it as written, inventing no gait and no step of its
/// own (the RAN.01 census answer 5, 2026-12-06). Every number the
/// ride runs by — the walk's `G=400,0`, the flight's `T=90,90
/// G=0,0`, each steer's `F=1000` thrust and per-axis cap, the
/// landing's `G=0,200` — is already carried on these timelines, in
/// `StateTimeline::physics`; the ride reads it from there.
#[derive(Clone, Debug)]
pub struct BalloonRide {
    /// The ground pose that answers the meet signal — and the pose
    /// the ride ends back at, the chain closing on the state that
    /// opened it.
    pub stand: StateTimeline,
    /// `[A_MA_KORONE]`: he wears the crown that was turned, and the
    /// balloon chain opens from inside it.
    pub wear: StateTimeline,
    /// The walks to his balloon, left and right: the wear state
    /// answers `K_GEN1` with one and `K_GEN2` with the other, and
    /// the records name them `_L` and `_R` (`A_GO_TO_BALON_L/_R`) —
    /// the engine asks the side of the balloon his own record placed
    /// and raises the matching word, and the names agree with the
    /// pairing.
    pub walk_left: StateTimeline,
    pub walk_right: StateTimeline,
    /// The boarding states between a walk and the flight, in the
    /// order the hand-offs write: `A_GO_TO_BALON_L(1)=K_GEN3 →
    /// A_GO_BALON1 → A_GO_BALON(1)=AC_BREAK_NEXT →` the flight. The
    /// two walks may reach it by different lengths (the `_L` walk
    /// plays one more arrival row than the `_R` one) but both must
    /// arrive at the SAME flight state, or the read refuses the chain.
    pub board_from_left: Vec<StateTimeline>,
    pub board_from_right: Vec<StateTimeline>,
    /// `[A_FLY_WUL]` — the ride: `G=0,0`, `T=90,90`, steered by the
    /// four control keys, left by the landing word alone.
    pub fly: StateTimeline,
    pub steer_up: StateTimeline,
    pub steer_down: StateTimeline,
    pub steer_left: StateTimeline,
    pub steer_right: StateTimeline,
    /// `[A_START_LAD1]`: the descent the landing word (`K_GEN2` —
    /// what a popped balloon's own `A_DEAD` raises from its row 6)
    /// asks for, `G=0,200`; and `[A_LADOW]`, whose rows end
    /// `unlock,ldir`, set him down and hand him back to the stand.
    pub land: StateTimeline,
    pub set_down: StateTimeline,
    /// THE PLACE THIS LEVEL MOORS THE BALLOON HIS CHAIN WALKS TO: the
    /// anchor point of its `lions_own` placement (RAN.01: `BAL_RAN` at
    /// (14 520,210)). `load_balloon_ride` reads the chain out of his states
    /// and sees no objects, so it leaves this none; the load that has both
    /// records in hand fills it (`world::level_records`), and his chain takes
    /// the line at the boarding's first row and at its last, where the arena
    /// has nothing to say: the arena is stated only while the level's bird
    /// holds his stage, and the walk back to his balloon is after that stage
    /// (the forty-third word, 2026-12-09). None for a level that moors no
    /// balloon of its own — there the boarding ends at the picture's foot as
    /// it always did.
    pub moor: Option<(f32, f32)>,
    /// THE WAIT THE FLIGHT WRITES FOR A PILOT WHO ANSWERS NOTHING: the
    /// chain his `A_FLY_WUL(1)=AC_TIME` edge opens (RAN.01: `[A_BORING]`
    /// and the two waits behind it, `docs/roadmap/v0.3-0.9.md` Pass XXIX).
    /// Read with the chain, by edges, or not at all — a flight that writes
    /// no such edge rides exactly as it did before this was read.
    pub bored: Option<BoredWait>,
}

/// The idle wait a ride's OWN flight state writes for a pilot who asks
/// nothing of the controls, read by edges exactly as the ride's chain is.
/// The entry is the state the flight's `AC_TIME` edge names; that entry
/// names two branches (`K_GEN1` and `K_GEN2`) and the record states no
/// raiser for those two words — which one runs is the engine's to raise,
/// and `Lion::step_bored_wait` says what it raises and why. Each branch
/// is the list of states its wait walks, in order: the hand-offs are the
/// edges as written (`AC_BREAK_NEXT`, or — RAN.01's `A_BOR_HUS` is the
/// one state that writes its continuation on no other word — the edge
/// only `|K_ANY` names), and every branch leads back to the flight.
/// Both of RAN.01's waits are carried in his bundle and were run by
/// nothing until the word of 2026-12-11: "uj06 animation should show up
/// when lion is not pressing keys for a while".
#[derive(Clone, Debug)]
pub struct BoredWait {
    /// `[A_BORING]`: one 300 ms row, and the two branch words it writes.
    pub entry: StateTimeline,
    /// The branches in the order the entry writes their words: RAN.01's
    /// `K_GEN1` answer is `[A_BORING1 → A_BOR_1 → A_BOR_HUS → A_BOR_END]`
    /// on `uj07`, and its `K_GEN2` answer is one long `[A_BORING2]` on
    /// `uj06` — the animation the word named.
    pub branches: [Vec<StateTimeline>; 2],
}

/// The ride the lion's own states author, followed as ONE chain of
/// bare signals and accepted only whole, back to the stand that
/// opened it: the stand answers `K_GEN1` with a wear state; the wear
/// answers `K_GEN1`/`K_GEN2` with two distinct walks; each walk
/// answers `K_GEN3` and its `AC_BREAK_NEXT` hand-offs lead to one
/// shared state that answers `K_UP`, `K_DOWN`, `K_FWD`, `K_BKWD` and
/// `K_GEN2` — the flight; the flight's `K_GEN2` leads to a landing
/// that answers `K_GEN2` again with the way off, and that hands
/// `AC_BREAK_NEXT` back to the stand (RAN.01 census answer 5, read
/// verbatim from `LEW.MOV`'s thirty states: `A_STAY → A_MA_KORONE →
/// A_GO_TO_BALON_L/R → [A_GO_BALON1 →] A_GO_BALON → A_FLY_WUL →
/// A_START_LAD1 → A_LADOW → A_STAY`). Measured over all thirteen
/// bundles: RAN.01 is the only lion whose states close this chain.
pub(crate) fn load_balloon_ride(anims: &[StateTimeline]) -> Option<BalloonRide> {
    fn answered<'a>(anims: &'a [StateTimeline], from: &StateTimeline, word: &str) -> Option<&'a StateTimeline> {
        let next =
            from.transitions.iter().find(|(_, _, condition)| condition == word).map(|(target, ..)| target.clone())?;
        anims.iter().find(|state| state.state == next)
    }
    fn is_flight(anims: &[StateTimeline], state: &StateTimeline) -> bool {
        ["K_UP", "K_DOWN", "K_FWD", "K_BKWD", "K_GEN2"].iter().all(|word| answered(anims, state, word).is_some())
    }
    fn boarding<'a>(
        anims: &'a [StateTimeline],
        walk: &StateTimeline,
    ) -> Option<(Vec<&'a StateTimeline>, &'a StateTimeline)> {
        let mut chain = vec![answered(anims, walk, "K_GEN3")?];
        for _ in 0..4 {
            let next = answered(anims, chain.last().unwrap(), "AC_BREAK_NEXT")?;
            if is_flight(anims, next) {
                return Some((chain, next));
            }
            chain.push(next);
        }
        None
    }
    // The wait the flight itself opens — `A_FLY_WUL(1)=AC_TIME →` its
    // `[A_BORING]`, which answers `K_GEN1` and `K_GEN2` with two waits.
    // Each branch is followed through the hand-offs as written: an
    // `AC_BREAK_NEXT` edge, or the edge only `|K_ANY` names when that is
    // how the record writes the state's continuation (`A_BOR_HUS` →
    // `A_BOR_END`); an edge back to the entry or the flight is a return,
    // not a continuation, and a branch's direction keys are ride keys,
    // honoured at runtime (`step_bored_wait`) and never followed here.
    fn bored(anims: &[StateTimeline], fly: &StateTimeline) -> Option<BoredWait> {
        let entry = answered(anims, fly, "AC_TIME")?;
        let (a, b) = (answered(anims, entry, "K_GEN1")?, answered(anims, entry, "K_GEN2")?);
        let branch = |head: &StateTimeline| -> Vec<StateTimeline> {
            let mut chain = vec![head.clone()];
            for _ in 0..8 {
                let Some(next) = chain.last().unwrap().transitions.iter().find_map(|(to, _, cond)| {
                    if !matches!(cond.as_str(), "AC_BREAK_NEXT" | "|K_ANY") || to == &fly.state || to == &entry.state {
                        return None;
                    }
                    anims.iter().find(|s| &s.state == to).cloned()
                }) else {
                    break; // the edge back to the flight: the wait ends there
                };
                if chain.iter().any(|s| s.state == next.state) {
                    return chain;
                }
                chain.push(next);
            }
            chain
        };
        Some(BoredWait { entry: entry.clone(), branches: [branch(a), branch(b)] })
    }
    for stand in anims {
        let Some(wear) = answered(anims, stand, "K_GEN1") else { continue };
        let (Some(walk_left), Some(walk_right)) = (answered(anims, wear, "K_GEN1"), answered(anims, wear, "K_GEN2"))
        else {
            continue;
        };
        if walk_left.state == walk_right.state {
            continue;
        }
        let (Some((left_board, fly)), Some((right_board, fly_right))) =
            (boarding(anims, walk_left), boarding(anims, walk_right))
        else {
            continue;
        };
        if !std::ptr::eq(fly, fly_right) {
            continue; // the two walks must reach the ONE flight state
        }
        let (Some(steer_up), Some(steer_down), Some(steer_left), Some(steer_right)) = (
            answered(anims, fly, "K_UP"),
            answered(anims, fly, "K_DOWN"),
            answered(anims, fly, "K_BKWD"),
            answered(anims, fly, "K_FWD"),
        ) else {
            continue;
        };
        let Some(land) = answered(anims, fly, "K_GEN2") else { continue };
        let Some(set_down) = answered(anims, land, "K_GEN2") else { continue };
        if answered(anims, set_down, "AC_BREAK_NEXT").is_some_and(|back| back.state == stand.state) {
            return Some(BalloonRide {
                stand: stand.clone(),
                wear: wear.clone(),
                walk_left: walk_left.clone(),
                walk_right: walk_right.clone(),
                board_from_left: left_board.into_iter().cloned().collect(),
                board_from_right: right_board.into_iter().cloned().collect(),
                fly: fly.clone(),
                steer_up: steer_up.clone(),
                steer_down: steer_down.clone(),
                steer_left: steer_left.clone(),
                steer_right: steer_right.clone(),
                land: land.clone(),
                set_down: set_down.clone(),
                // The chain is read out of his states alone; the place its
                // balloon is moored is another record's, and the load that
                // has it fills it in (`world::level_records`).
                moor: None,
                bored: bored(anims, fly),
            });
        }
    }
    None
}

/// Which steer state the flight's OWN transitions open for a word, and
/// which direction that state pushes: the flight's key map is the only
/// source, so the pair the records wrote — `|K_ANY`-style rows are not
/// ride keys and answer nothing here — is what runs, not a notion of
/// which word means which direction.
impl BalloonRide {
    fn steer_for_word(&self, word: &str) -> Option<(RideSteer, &StateTimeline)> {
        let target = self.fly.transitions.iter().find(|(_, _, cond)| cond == word).map(|(target, ..)| target)?;
        for (which, state) in [
            (RideSteer::Up, &self.steer_up),
            (RideSteer::Down, &self.steer_down),
            (RideSteer::Left, &self.steer_left),
            (RideSteer::Right, &self.steer_right),
        ] {
            if state.state == *target {
                return Some((which, state));
            }
        }
        None
    }
}

/// Which way the held key is steering the ride right now: the state
/// the flight's record names for that key is drawn, and its `F`/`T`
/// numbers run — `K_UP` opens `[A_UP_WUL]` and nothing else does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RideSteer {
    Up,
    Down,
    Left,
    Right,
}

/// How far below a flying balloon the engine is willing to look for the
/// level's own walking ground when it asks whether the ride should be set
/// down (`Lion::ask_to_be_set_down`, and the stage law in
/// `lib::answer_the_ground_the_levels_bird_waits_on`). ENGINE LAW, and a
/// measured one: RAN.01's balloon line is y=252 and the arena's floor is
/// y=339 — 87 px — while `[A_START_LAD1]`'s own `G=0,200` under its cap
/// brings him down over seconds, not one tick. 400 px is that distance
/// with four times the room, so a ride that is climbing or high in its
/// own wave at the arena's face is still set down AT the face instead of
/// flown past it; and no ground of this level sits between the ride's
/// line and that far below it anywhere the arena's own bird is not
/// waiting (`Ride::Landing` is what reads the ground next, at its own
/// force and cap).
pub const RIDE_GROUND_REACH_PX: f32 = 400.0;

/// How long the pilot answers nothing before the flight's own
/// `A_FLY_WUL(1)=AC_TIME` edge opens: a named number at a cited record.
/// RAN.01 writes `time=90,120` beside that edge, and nothing in this
/// corpus states the unit of that pair — the only other `time=` word
/// this engine reads is a box's `A_WAIT`, and at its scale
/// (milliseconds, `entities::box_pop_seconds`) the wait would be 90 ms,
/// nobody's "a while". Read as tenths of a second the pair is 9.0 to
/// 12.0 s — the order of the only other wait this engine runs, the
/// Walkman's one pass of `[A_DRAP]`'s own rows, 14.5 s — so the engine
/// waits the first of the record's two numbers. The second is not run:
/// a wait drawn by chance between two numbers would make one `--script`
/// run differ from itself, and the measurement law says it may not
/// (docs/roadmap/v0.3-0.9.md, Pass XXIX).
pub const RIDE_IDLE_WAIT_SECONDS: f32 = 9.0;

/// What a HELD forward key is worth beyond the drive the level gives for
/// free, px/s. The record caps its forward state `[A_RIGHT_WUL]` at
/// `T=(90,1)` and the view runs at that same pace, so a player pressing
/// the state the record already runs automatically gains 0 px on screen —
/// the balloon only ever "pushed by the moving edge of screen" (the user,
/// 2026-12-08, at RAN.01 — the forward half of the 2026-12-08 "possibility
/// move forward and back", which the back key's edge had answered and this
/// had not). CITED, NOT DROPPED: `T=90` stays the DRIVE — the level's pace,
/// `Lion::ride_drive`, and the auto-forward state, unchanged. What the
/// player's held key adds is this engine's named number, and it is chosen
/// by measurement: 90 makes the key worth exactly the drive again (world
/// speed 180 against a view at 90), which takes `ran-01-ride-edge`'s east
/// leg — 14 297 px of flight — from ~159 s to ~80 s and moves the balloon
/// across the 640 px view in ~7 s. A held key is worth the same whether
/// the level drives the ride or a turned crown called it: one rule for
/// every case that meets it.
pub const RIDE_FORWARD_BOOST_PX: f32 = 90.0;

/// What the held UP or DOWN key is worth beyond its own state's cap,
/// px/s. The ride's steer states `[A_UP_WUL]`/`[A_DOWN_WUL]` cap at
/// `T=90` on that axis and the thrust (`F=1000`) reaches it in a tenth
/// of a second, so the only thing the player's vertical keys own today
/// is a 90 px/s wall — and the twenty-seventh word refused it (the
/// user, 2026-12-08, at RAN.01: "should be possible to faster move up
/// and down"). This engine's answer mirrored the forward boost above —
/// the same named number, the same doubling: 90 made a held vertical key
/// worth twice its state's cap, 180 px/s. That doubling was refused in
/// its turn (the user, 2026-12-10, at the same sky: "fying up and down
/// should be faster"), and the measure it is re-chosen against is the
/// level's own: the rider's line is held between y=96 (`flock_edge_-
/// buffer_px` plus his body's top, §THE SKY HAS THIS ENGINE'S OWN
/// CEILING — and its floor since the same sitting) and RAN.01's ground at
/// y=339, which is 243 px of sky; and that sky's danger is answered on
/// the volcano class's own row clock, rows of 500 ms
/// (§ONE CLOCK FOR THE PICTURE AND THE BODY). At 180 px/s the whole sky
/// takes 1.35 s and one row of that clock buys 90 px of movement; at 270
/// the sky takes 0.90 s and the row buys 135 px. THE NUMBER IS STILL THE
/// RECORD'S, not an invented one: 180 is this level's own vertical cap
/// twice over (`T=90` × 2), so a held key runs at three times its
/// state's cap while the state itself keeps `T=90`. CITED, NOT DROPPED:
/// `T=90` stays the cap of the states themselves and of everything the
/// LEVEL asks them for — a driven climb, a dive, an eagle's pass
/// crossing this same sky — and only a key the player holds in the
/// vertical direction rises above it, exactly as the forward key does
/// (`ride_fly`). Playability over the literal record (AGENTS.md
/// invariants), at the word's own axis.
pub const RIDE_VERTICAL_BOOST_PX: f32 = 180.0;

/// The arena of a level whose own bird writes a fight of his own, as the
/// caller said it for this tick (`Lion::arena`, set by
/// `lib::answer_the_ground_the_levels_bird_waits_on`). One reading of one
/// record — the ground the level authored under that bird — answers three
/// of the thirteenth word's orders at once (the user, 2026-12-08):
/// "since achive stage with volcanos throving lava auto camera move
/// should be stopped and camera should follow controled baloon (with no
/// possibility of go back)", "before boss fight when lion go out from
/// baloon it doing it in wrong place should at begining of platfrom", and
/// "lion shouldnt jump on the ground".
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arena {
    /// The place a ride is taken to and set down at, x: the beginning of
    /// the level's own plate (the west end of the polyline its ground
    /// record lays under its own bird — RAN.01: `ran.blk` at x=14 450…
    /// 14 950, y=339), a standing body's half inside it. Where a wall of
    /// the level's own still stands on such a plate the place moves to the
    /// first place it leaves free, flush at the face (`Terrain::first_-
    /// wall_from`; the same face `step_move` stops a body at): a body is
    /// never set down behind a face it could not walk through. The faces
    /// the level wrote INSIDE the plate are not built at all — the
    /// arena's limits are its two ends (`Terrain::take_walls_inside_arenas`).
    pub(crate) begin: f32,
    /// The line the arena's ground begins at, x: the west end of that
    /// plate, which no balloon crosses back over ("with no possibility of
    /// go back", 2026-12-08).
    pub(crate) west: f32,
    /// The line the arena's ground ends at, x: the east end of that same
    /// polyline. With `west` these are the two ends the arena's own law
    /// already named its limits ("the arena's limits are its two ends",
    /// the sixteenth word — and that word's own phrasing, "only limiting
    /// moving area", is what the thirtieth word, 2026-12-08, asked the
    /// lion's body to feel too: "movement area left and right should be
    /// limited during boss fight"). While the stage runs and his feet are
    /// on this plate, the walk answers these two lines as faces, a
    /// standing body's half inside each.
    pub(crate) east: f32,
    /// The line the arena's own ground stands at: the `y` that same
    /// polyline is drawn at (RAN.01: `ran.blk` at y=339). Said because the
    /// set-down's picture is a ladder drawn DOWN TO THE GROUND THE LEVEL
    /// DREW, and its last row stands him at its foot
    /// (`stand_at_the_ground_his_ladder_feet_reach`) — the level's own
    /// number, not a reach this engine keeps.
    pub(crate) ground_line: f32,
    /// The lion's feet are on that ground this tick.
    pub(crate) under_him: bool,
    /// THE LINE THIS LEVEL MOORS ITS OWN BALLOON AT over this plate — the
    /// `y` the level's own `lions_own` balloon placement states (RAN.01:
    /// the `BAL_RAN` at (14 520, 210), the same placement
    /// `level_build::the_mount_he_owns` gives his chain to walk to and
    /// `lib::answer_the_mounts_picture` takes out of the world while he
    /// rides and puts back when his chain ends). That `y` is the
    /// placement's ANCHOR point, "the same point a lion's own state art
    /// carries at his feet" (`level_build::the_line_the_levels_balloons_-
    /// hang_at`, where the law of that anchor is stated for the level's
    /// balloons) — so holding a ride at it hangs his balloon exactly where
    /// the level hangs its own, to the picture. `None` where the level
    /// moors nothing over this plate, and then the set-down stays what it
    /// was: `[A_START_LAD1]`'s own `G=0,200` to the ground.
    pub(crate) moor_line: Option<f32>,
}
/// Which of the player's verbs this input is asking, as a bit mask: the
/// forward/back push, the jump, the two vertical keys. `Ride::GettingOff`
/// carries the mask from the tick before, so "his own keys answer" means a
/// key going DOWN now — not one that was already down and carried him to
/// this arena. Nothing else asks it.
fn keys_verb(input: &StepInput) -> u8 {
    u8::from(input.push != 0)
        | (u8::from(input.jump_held) << 1)
        | (u8::from(input.up) << 2)
        | (u8::from(input.down) << 3)
}

/// Whether THIS input is a key at all — the reading of a state's
/// `|K_ANY`, "any key this engine has", in one place: the Walkman's
/// wait ends on it (`step_walkman`), and so does a ride's (`step_bored_-
/// wait`) — and what a pilot asking nothing is NOT, which is what starts
/// that ride's wait (`ride_fly`, the word of 2026-12-11).
fn asked_to_go(input: &StepInput) -> bool {
    input.push != 0
        || input.up
        || input.down
        || input.jump_pressed
        || input.use_pressed
        || input.use_held
        || input.throw_pressed
        || input.equip_pressed
}

/// The ride's phases, one per state of the chain, each counted in the
/// caller's ticks exactly as every other authored one-shot here is
/// (`docs/engine-conventions.md`'s feed-scale law keeps every row
/// count the caller's). `Walking` ends at the balloon's column and
/// `Landing` at the ground his landing word asked for — at his own arena,
/// at the mooring the level places its own balloon at; nothing else
/// leaves the ride.
#[derive(Clone, Copy, Debug)]
enum Ride {
    /// `[A_MA_KORONE]`: he puts on the crown that was turned. Its rows
    /// are its whole length; the side word (`K_GEN1`/`K_GEN2` — which
    /// side of him the balloon stands on) is raised the moment they end.
    Wearing { left: i64, toward_left: bool },
    /// `[A_GO_TO_BALON_L/R]` (`G=400,0` toward the balloon, `T=90`):
    /// walked at the state's own force and cap, toward the side decided
    /// when the chain was called. The records name no way out of the
    /// walk but arrival at the balloon's column — and this engine adds
    /// none; losing the ground ends it, because his script holds no air
    /// form of the walk.
    Walking { toward_left: bool },
    /// The boarding chain, index into `board_from_left`/`_right`:
    /// the arrival hitch and the inflation, each for its own rows.
    /// His balloon is drawn by his own art from here to the end of the
    /// chain — the placement waits for it there (`take_ride_ended`).
    Boarding { from_left: bool, index: usize, left: i64 },
    /// `[A_FLY_WUL]` (`G=0,0`, `T=90,90`) and whatever key-steered
    /// state is running, each with its own `F` and caps; the roof is
    /// the level's own `sufity=` line. Left by the landing word alone.
    Flying,
    /// `[A_START_LAD1]` (`G=0,200`): down at the state's own force
    /// under its own cap, until the ground answers — its `(1)=K_GEN2`
    /// row re-asks the landing word, so the ask must still stand. AT HIS
    /// OWN ARENA the answer is the level's own MOORING, not the ground:
    /// the descent ends at `Arena::moor_line` and the balloon stays in
    /// the air (`ride_land`; the forty-first word, 2026-12-09).
    Landing,
    /// `[A_LADOW]`, `unlock,ldir`: its rows, then the stand. The state
    /// writes no motion (`F=0,0`, `G=0,0`) and its OWN frames are the
    /// going-down: the ladder unfurls from the balloon and the lion
    /// climbs it to the ground, at an anchor row every frame keeps — so
    /// the ride holds and the ART brings him down (`ride_picture`, and
    /// at the end `stand_at_the_ground_his_ladder_feet_reach`).
    /// `held` is which keys were down on the tick before this one, which
    /// is what makes "his own keys answer" mean a key he is putting down
    /// NOW and not the one that carried him here.
    GettingOff { left: i64, held: u8 },
}

impl Ride {
    /// The state a phase IS to everything outside the lion: its own
    /// name, one per state of the chain, because the states are what
    /// the body and the picture ask about (`present::lion_playback`
    /// feeds the rows, `Lion::running_sheet` the art word).
    fn action(self) -> Action {
        match self {
            Ride::Wearing { .. } => Action::BalloonWear,
            Ride::Walking { .. } => Action::BalloonToBalloon,
            Ride::Boarding { .. } => Action::BalloonBoard,
            Ride::Flying => Action::BalloonFly,
            Ride::Landing => Action::BalloonLand,
            Ride::GettingOff { .. } => Action::BalloonSetDown,
        }
    }
}

/// Which of the lion's authored attack poses a fight runs as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FightVariant {
    Ground,
    Down,
    Up,
}

/// One blow of an attack: the rows that carry it.
///
/// A state's row list is not one blow, and its own rows say so.
/// `[A_FIGHT]` arms two strikes — `8,300,ATC_ON … 13,100,ATC_OFF`, then
/// a second wind-up and `17,100,ATC_ON` with the arm out again — and
/// `[A_FG_PACKA]` writes `15,200,GOTO 8`, its thrust run again. The
/// original asked ONE press to run the whole state and let the state
/// cycle itself; this engine answers one press per blow, because a player
/// who presses twice means two blows and a player who presses once means
/// one. `main.rs::state_blow_spans` reads that division off the rows at
/// load time; nothing here is invented.
#[derive(Clone, Debug)]
pub struct Blow {
    /// This blow's rows, as a list of their own: the caller plays and
    /// draws them exactly as it does a whole state's.
    pub timeline: StateTimeline,
    pub atk_ticks: i64,
    /// The strike windows of THIS blow, in ticks from its first row.
    pub windows: Vec<(i64, i64)>,
    /// Its `FC` rows, at the same clock and the same relative origin:
    /// the rows the state carries the body on, `(first tick, last tick,
    /// px/s)` in the state's own frame — positive is the way the pose
    /// faces (see `StateTimeline::pull`).
    pub pull: Vec<(i64, i64, f32)>,
}

impl Blow {
    /// The wall-clock length the caller plays these rows over: the same
    /// ÷4 clock the rows' own millisecond durations say, so the pose and
    /// the state's ticks end together.
    pub fn atk_seconds(&self) -> f32 {
        self.atk_ticks as f32 * PHYS_DT
    }
}

/// One attack as read off the state: the blows its rows write, in the
/// order they write them, and the authored end the state hands to. The
/// caller builds the kit once per level at load (see `combat::FightKit`)
/// and hands a spec to `Lion::start_fight`; press N answers blow N.
#[derive(Clone, Debug)]
pub struct FightSpec {
    pub variant: FightVariant,
    pub blows: Vec<Blow>,
    /// What the state does after its last blow, read from ITS OWN record:
    /// the rows it hides the weapon with, or the sheathe state its rows
    /// name. `None` — with `end_ticks` 0 — is the record saying the
    /// attack simply ends (the air poses hand back to the jump, the crouch
    /// poses stand back up). See `main.rs::fight_end`.
    pub end_timeline: Option<StateTimeline>,
    pub end_ticks: i64,
    /// Whether the state raises ITSELF on a fresh press, written into
    /// its own header at row `x` — `A_FIGHT(x)=K_FIRE` and the same
    /// line in the other three ground states. Where it is written, a
    /// press made inside the attack answers with one more blow, and
    /// the blows the state's own rows write are CYCLED through — its
    /// first animation, its second, its first again — as many times as
    /// pressed, and the hide comes only when the pressing stops. The
    /// air poses write no such line — `[A_FIGHT_UP]` ends at row 9
    /// into the jump — and so a press made inside an air swing is only
    /// a NEW attack, never a chained one. `main.rs::load_fight` reads
    /// the flag off the baked transitions; nothing here is invented.
    pub chain_on_press: bool,
    /// Whether the key being HELD — not a fresh press — keeps that chain
    /// going. ENGINE LAW, and the player's word: all four ground records
    /// write the same self-raiser (`A_FIGHT(x)=K_FIRE` as much as
    /// `A_FG_PACKA(x)=K_FIRE`) and the reference build matches it
    /// against the live key, so nothing in the data tells a key held
    /// down from presses in series. It is the feel of the two weapons
    /// that differs: the packa's rows are ONE thrust cycling back into
    /// the next (`15,200,GOTO 8`), so holding it swings on; the machete
    /// answers one press per blow, and a long press is one swing and the
    /// put-away. `chain_on_press` still decides whether presses chain.
    pub chain_on_hold: bool,
    /// What a cycle back to the FIRST blow plays instead of its full
    /// rows: the same strike cut to begin at the state's own first
    /// `ATC_ON` row, so the chain never replays the weapon being
    /// drawn out of the backpack (`main.rs::cycle_replay`). `None` —
    /// a state whose first blow begins at its strike already, or one
    /// that never chains at all. The FIRST press always plays the
    /// full rows: that attack IS the weapon coming out of the bag.
    pub cycle_replay: Option<Blow>,
}

impl FightSpec {
    pub fn end_seconds(&self) -> f32 {
        self.end_ticks as f32 * PHYS_DT
    }
}

/// The level's water, offered to the lion for one tick: the box its own
/// region line describes, plus the row lengths of the two states the
/// level's lion script runs inside it.
///
/// ZARIA.01 writes `DRECT,988,645;1340,750` in `ANI2.DES` — the only
/// `DRECT` in the shipped set — and it is the pool: its three falls pour
/// into that box. The water has no physics of its own (`WODA`'s contact
/// verb is a no-op, `ZWODOSPD` has no script); the box and the level's
/// own ground ARE the mechanism. The pool is roofed by its bank shelf
/// (y≈506, with a 30 px hole at x 1141..1171 for getting down) and
/// floored by the stones at x 1115..1183 the lion hops across, so a
/// falling body only reaches the box where there is no floor — the near
/// side, and past the stones.
#[derive(Debug, Clone, Copy)]
pub struct Water {
    /// The authored box, normalized: left<right and top<bottom, world
    /// pixels, y down.
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    /// Rows of `A_WPAD` / `A_WYJSCIE`, in fixed-step ticks, counted
    /// from the manifest by the caller.
    pub dive_ticks: i64,
    pub exit_ticks: i64,
    /// What the exit state commands the body, read by the caller from its
    /// own command rows: `pos 1020,692` (absolute world px) and `ldir`.
    /// Neither when the state writes neither.
    ///
    /// The two water states differ here, and the shipped records say so:
    /// `A_WPAD` writes no direction at all, so the fall in keeps whichever
    /// way the lion was going; `A_WYJSCIE` writes `ldir`, and the way out
    /// turns him left — the level's near bank, the only bank its own
    /// ground reaches from that point.
    pub exit_pos: Option<(f32, f32)>,
    pub exit_left: bool,
    /// Extra boxes on the same water, as `[left,top,right,bottom]` with `top < bottom`.
    ///
    /// ENGINE READING. ZARIA.01 puts a body of water at three heads and
    /// lets it fall: the three `wodospad` columns, from their crests at
    /// y≈302..312 down into the pool the authored box covers. Its lion
    /// script asks the same test for its dive everywhere — the ground
    /// query failing, moving down, the body in a region — and the level
    /// writes a region only at the pool's bottom, so a body that steps
    /// off one of those heads falls 300 px through falling water and is
    /// only taken into the water at the end of it. A running column is
    /// therefore offered as the same water, with its own authored x span
    /// and crest; a column whose stone has been planted is not, and then
    /// nothing is falling there. Nothing else is invented: the box changes
    /// only where the same authored trigger is asked. `push_column` says
    /// where such a box begins and ends.
    ///
    /// `Water` is `Copy` and carries them inline, so the count is capped;
    /// the shipped set needs 1 region + 3 columns.
    pub extra: [[f32; 4]; MAX_WATER_BOXES],
    pub n_extra: usize,
}

/// How many boxes one level may offer as water in a tick: its authored
/// regions plus one per waterfall still running. See `Water::extra`.
pub const MAX_WATER_BOXES: usize = 12;

/// How fast a body taken into a running column goes down it: the rate
/// that column's own art scrolls at, from its `.grp`'s `speed=6`
/// (`mechanics::COLUMN_SPEED_PX_PER_S`). He travels with the water, not
/// with the platformer's gravity: the states that run say no force is on
/// the body at all.
const COLUMN_CARRY_PX_PER_S: f32 = crate::mechanics::COLUMN_SPEED_PX_PER_S;

impl Water {
    /// The region line's two corners, in the order they were authored.
    pub fn from_rect(rect: [i32; 4], dive_ticks: i64, exit_ticks: i64) -> Self {
        let (left, right) = (rect[0].min(rect[2]) as f32, rect[0].max(rect[2]) as f32);
        let (top, bottom) = (rect[1].min(rect[3]) as f32, rect[1].max(rect[3]) as f32);
        Self {
            left,
            top,
            right,
            bottom,
            dive_ticks,
            exit_ticks,
            exit_pos: None,
            exit_left: false,
            extra: [[0.0; 4]; MAX_WATER_BOXES],
            n_extra: 0,
        }
    }

    /// Offer one more box of the same water: a waterfall's column, from
    /// the crest its own placement names down to the pool it falls into
    /// (see `Water::extra`). False when the level has more than
    /// `MAX_WATER_BOXES` to offer.
    ///
    /// The top is lifted by a WHOLE body band above the crest, and the
    /// reason is the level's own ground under its falls. The point a region
    /// is tested against is the middle of the body band (see
    /// `Self::holds_body`), so a box that begins at the crest can only be
    /// entered by a body whose middle has already passed the crest — and
    /// ZARIA.01 puts the ground its heads are made of AT the crest of the
    /// first fall (both y=312), 2..3 px under the second (312 / 314..315)
    /// and 11 px under the third (302 / 313). A half-band lift therefore
    /// took only the third: the other two catch his feet a whole step
    /// before his middle reaches the water line, which is why walking off
    /// their heads did nothing. A full band is the smallest lift that
    /// answers all three at once: no body can reach that ground without
    /// its middle having crossed into the water first. Said in the open
    /// because it is the engine's body, not the level's geometry, that
    /// says where its falling water begins.
    pub fn push_column(&mut self, left: f32, crest: f32, right: f32, pool: f32) -> bool {
        if self.n_extra >= MAX_WATER_BOXES {
            return false;
        }
        self.extra[self.n_extra] = [left.min(right), crest.min(pool) - BODY_TOP, left.max(right), crest.max(pool)];
        self.n_extra += 1;
        true
    }

    /// Whether the LEVEL's own box contains the body at `centre`, `foot_line`. The
    /// point a region is tested against is the middle of the engine's own
    /// body band (`BODY_TOP` above the feet), which is what "the lion is in
    /// the water" means — his body is under it.
    ///
    /// ENGINE READING, and the two others were tried: the FEET (the anchor
    /// the ground query and the sprite use) put the dive above the level's
    /// own route — ZARIA.01's box starts at y=645 while the mid-lake
    /// stones it must be possible to hop between are topped at 655..662,
    /// so every jump arc over the lake dips through the box's top band a
    /// few px before landing and the crossing stops working. The HEAD
    /// (`BODY_TOP` above the feet) is never low enough: the box top is at
    /// 645, so the feet would have to reach 701 — past the world's bottom
    /// at 700 — and `A_WPAD` could never run at all.
    fn region_at(&self, centre: f32, foot_line: f32) -> bool {
        let (probe_across, probe_line) = (centre, foot_line - BODY_TOP / 2.0);
        probe_across >= self.left && probe_across <= self.right && probe_line >= self.top && probe_line <= self.bottom
    }

    /// Whether one of the engine's fall columns takes the body at `centre`,
    /// `foot_line` — see `Self::push_column` for the box and why it is lifted.
    ///
    /// A column is not a surface to stand in: it takes a body at rest in it
    /// as well as one falling through it, which is what stops the lion
    /// standing on the head of a fall that runs — he is in falling water
    /// there, and the only thing that answers is the water.
    ///
    /// `leaping` is whether the body is in the arc of a jump the player
    /// asked for (`Lion::in_jump`). The level never asks for this split and
    /// never had to: its only water region is the pool at the foot, and the
    /// one wall it puts inside a fall's column (`1299,341,118`) begins 28
    /// px BELOW the third crest, so at the crest the original walks and
    /// jumps across dry water. A column box has to begin a whole body band
    /// above its crest to take anybody at all, and a box that generous
    /// would eat every leap across the falls too — making the top of a
    /// waterfall an impassable hole instead of a place the level's own
    /// route crosses. So: stepping off a fall's head, or resting on it,
    /// takes him in; a leap takes him over.
    fn column_at(&self, centre: f32, foot_line: f32, leaping: bool) -> bool {
        if leaping {
            return false;
        }
        let (probe_across, probe_line) = (centre, foot_line - BODY_TOP / 2.0);
        self.extra[..self.n_extra].iter().any(|[left, top, right, bottom]| {
            probe_across >= *left && probe_across <= *right && probe_line >= *top && probe_line <= *bottom
        })
    }

    /// Whether the box the body is in is one of the engine's columns
    /// rather than the level's own region, and where such a body is
    /// carried to: the bottom of that column, which is the pool's own
    /// surface. The authored states put no force on the body (`F=0,0
    /// G=0,0`, their rows under `lock`) and the level never meant them
    /// to run in mid-air — its box is under the water line — so a body
    /// taken in at a fall's head goes DOWN with the water it just
    /// entered, at the rate that column's art scrolls, and the way out
    /// then runs where the level put it. ENGINE READING, named here and
    /// in `Lion::dive_carry_to`.
    fn carries_to(&self, centre: f32, foot_line: f32) -> Option<f32> {
        let (probe_across, probe_line) = (centre, foot_line - BODY_TOP / 2.0);
        if probe_across >= self.left
            && probe_across <= self.right
            && probe_line >= self.top
            && probe_line <= self.bottom
        {
            return None;
        }
        self.extra[..self.n_extra]
            .iter()
            .find(|[left, top, right, bottom]| {
                probe_across >= *left && probe_across <= *right && probe_line >= *top && probe_line <= *bottom
            })
            .map(|&[_left, _top, _right, bottom]| bottom)
    }
}

/// A climbable prop offered to the lion for one tick: the column of
/// a fully-extended ladder/rope — horizontal span `left..right` and
/// the rung run `top..bottom`. `rope` selects the A_WSP_LIN pose.
#[derive(Debug, Clone, Copy)]
pub struct ClimbZone {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub rope: bool,
}

/// A place the level offers for the pickaxe, offered for one tick like
/// [`ClimbZone`]. ZARIA.01 authors one, and it authors all three of the
/// numbers in it:
///
/// - the `KILOF_PL,1760,590;1832,620` box — the only thing that raises
///   the lion's `AC_KILOF`, and the original asks it the same way as its
///   other region boxes, with the extra term its class verb writes: the
///   lion must be FACING RIGHT, at the rock (ported/ll_level.c `case 3`).
/// - the `RECT,1820,380;1970,410` band at the top — `A_KILOF`'s own last
///   row reads `AC_RECT`, and what follows it in the script is the way
///   out: `A_JUMP_S(2)=AC_BREAK_NEXT`, the hop onto the ledge the level
///   draws there at `(1838,371)-(1925,347)`.
/// - the step one pass of the state's rows moves the body, verbatim from
///   its `10,300,m 9,-40` rows: an arm's length up the rock and a hand's
///   width across it.
#[derive(Debug, Clone, Copy)]
pub struct ChiselZone {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub end_line: f32,
    pub step: (f32, f32),
    /// How long one pass of the rows takes on this engine's clock: the
    /// rows' authored millisecond figures at a scale named in the loader
    /// (`KILOF_ROW_MS_SCALE`) — the one state whose ms the engine takes
    /// as its own law, because its rows are the travel itself.
    pub pass_ticks: i64,
    /// Ticks from the opening of a pass to its BLOW: the row that carries
    /// the state's `m` word — the one commanding the lift, drawn fully
    /// extended into the rock — at the uniform steps the animator cycles
    /// the retained rows at. `ChiselPass::chop` reads it off the state;
    /// a zone with no such row asks its chip at the pass opening, as
    /// before.
    pub chop_ticks: i64,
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

    /// Start a spent life's deflation: `ticks` is the length of the
    /// authored `A_DEAD` rows up to the state's own exit (the caller
    /// read them), which is what a life costs BEFORE the next one is
    /// asked to run. The lion arrives at it the way he arrives at the
    /// departure: whatever he was doing simply stops being what he
    /// does. His own script says the state answers no part of the
    /// platformer — `A_DEAD` raises no state of its own and ends on
    /// its own clock.
    pub fn start_deflating(&mut self, ticks: i64) {
        if self.departure_ticks > 0 || self.departed {
            // The level's own ending outranks a lost life — a zero-energy
            // win is won, and the departure holds the body (its rows say
            // `lock`).
            return;
        }
        if ticks <= 0 {
            // No rows: the life is simply spent, and the next life is
            // asked to run at once — the sky a driven ride was cut short
            // in included (`the_sky_is_paid_back`).
            self.the_sky_is_paid_back();
            return;
        }
        self.death_ticks = ticks;
        self.death_runs = 0;
        self.fight_phase = 0;
        self.hit_ticks = 0;
        self.pry_ticks = 0;
        self.throw_ticks = 0;
        self.chisel_ticks = 0;
        self.chisel_chop = false;
        self.dive_ticks = 0;
        self.walkman = None;
        self.climbing = false;
        self.wind_tool = None;
        self.wind_ticks = 0;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
    }

    /// Whether a spent life is still deflating.
    pub fn deflating(&self) -> bool {
        self.death_ticks > 0
    }

    /// `A_DEAD(33)=|K_ANY` — the state's own named way out is any key
    /// at all. A skip ends the deflation; the next life is asked to
    /// run right away — and the sky a driven ride was cut short in is
    /// paid back at this end of the cut exactly as at the other one
    /// (`the_sky_is_paid_back`).
    pub fn skip_deflation(&mut self) {
        self.death_ticks = 0;
        self.death_runs = 0;
        self.the_sky_is_paid_back();
    }

    /// THE CUT OF A SPENT LIFE ENDS TWO WAYS, AND THE SKY IS OWED BACK
    /// AT BOTH (the user, 2026-12-07, at stage one of the sky: "after
    /// death lion is not in baloon"). The state's own record writes both
    /// exits — its rows running out, and `A_DEAD(33)=|K_ANY` — so paying
    /// the ride at only the first was a law that held just for a run that
    /// touches no key. Measured: every scripted scenario re-opened the
    /// level's ride when the cut's rows ended, and a played run — a player
    /// who is still holding up or down, or who answers the black screen
    /// with a key, which is what the record invites — kept him on foot at
    /// the spot he marked. A level whose records carry no death rows at all
    /// (`start_deflating` with no ticks) owes it back at once, for the
    /// same reason.
    fn the_sky_is_paid_back(&mut self) {
        if !self.ride_owed {
            return;
        }
        // The level's driven ride re-opens at the spot he marked, and the
        // sky's cost goes on from the number the new life starts at — the
        // next life begins in the sky (what the recordings show of this
        // level, the film reading §Q2). The records, the roof and the
        // mount stayed with him through `respawn` for exactly this tick.
        self.ride_owed = false;
        self.ride_boarded = true;
        self.ride = Some(Ride::Flying);
        if let Some(kit) = &self.ride_records {
            log::info!("the cut of a life ends and the sky takes him again: {}", kit.fly.state);
        }
    }

    /// Seconds the deflation has been running: the fixed steps it has
    /// taken, which IS the clock its rows are played on. The cut's
    /// PICTURE is framed by this and never by the length of the cut,
    /// which belongs to the tune it is heard with
    /// (`main::deflation_carry`).
    #[must_use]
    pub fn deflation_seconds(&self) -> f32 {
        self.death_runs as f32 * PHYS_DT
    }

    /// Whether the view still owes him the place the engine put him at —
    /// said once by `respawn`, asked by the game's camera block and spent on
    /// the first frame it is asked there, where the law of it is written
    /// (`FollowCam::his_pictures_west_face`).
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

    /// The turned crown asking HIS record: `call_balloon` opens the ride
    /// the level's lion states author (the RAN.01 census answer 5/6), and
    /// takes the kit the load read whole — a level whose lion writes no
    /// such chain has no kit, and no ride is invented. The ask comes from
    /// `combat::answer_the_crowns`: the same meet signal, asked of
    /// whoever's record listens. The chain may be called standing on the
    /// ground and never in the middle of another state — its first link
    /// is the STAND answering `K_GEN1`, so every state that is not the
    /// stand refuses it, exactly as `start_walkman` refuses; unlike the
    /// radio it does not ask him to be still, because the crown is
    /// reached mid-walk and the records raise it there.
    ///
    /// And it may be called AGAIN. The ride is a cycle, not a run: the
    /// stand `[A_STAY]` answers `A_MA_KORONE(1)=K_GEN1` with no gate and
    /// no counter, so it answers the meet every time the meet stands, and
    /// the chain it opens ends at that same stand — `[A_LADOW]`'s one
    /// transition is `A_STAY(1)=AC_BREAK_NEXT`. Nothing in `LEW.RAN`
    /// spends a balloon or the chain, and the recordings show the cycle
    /// the way the states write it: land, walk, fly again (the film
    /// reading, docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q2,
    /// 2026-12-07). What this engine read before — a `ride_used` flag,
    /// "the record places it once" — was its own, and no record was
    /// cited, because none says it.
    pub fn call_balloon(
        &mut self,
        kit: &BalloonRide,
        mount_box: (f32, f32, f32, f32),
        roof: &[(f32, f32, f32)],
    ) -> bool {
        if self.ride.is_some()
            || self.death_ticks > 0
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
            || self.walkman.is_some()
            || !self.grounded()
        {
            return false;
        }
        let toward_left = (mount_box.0 + mount_box.2) * 0.5 < self.centre;
        self.ride_records = Some(kit.clone());
        self.ride_mount = Some(mount_box);
        self.ride_moor = kit.moor;
        self.ride_roof = roof.to_vec();
        self.landing_asked = false;
        self.ride_steer = None;
        self.ride_boarded = false;
        self.ride_auto = false;
        self.ride_of_the_level = false;
        self.ride_idle_for = 0.0;
        self.ride_bored = None;
        self.ride_bored_shown = 0;
        self.ride_owed = false;
        self.ride = Some(Ride::Wearing { left: rows::row_clock_ticks(&kit.wear).max(1), toward_left });
        // Standing still when the state opens, as every `_PR`-less
        // one-shot here is: the walk's own `G` puts the speed back.
        self.speed_across = 0.0;
        log::info!(
            "the turned crown asks his own record: {} puts it on and calls the balloon {}",
            kit.wear.state,
            if toward_left { "on his left" } else { "on his right" }
        );
        true
    }

    /// Open the level's ride IN THE AIR: the level itself puts him on
    /// his balloon at the spot its descriptor names, and the flight runs
    /// driven — STAGE ONE OF THE SKY (the user, 2026-12-07, at RAN.01:
    /// "balloon should go forward without pressing button, only possible
    /// is controlling up and down"). The record it overrules, cited and
    /// never dropped: RAN's own chain opens the ride at a turned crown,
    /// walked to at `A_GO_TO_BALON` (`G=400,0`), and §ON FILM Q1 first
    /// kept that opening at the spawn the descriptor states; the both
    /// recordings' first frames show the balloon aloft, and the user's
    /// word is the product law (playability over the literal reading,
    /// AGENTS.md invariants). Nothing here invents motion: the drive is
    /// `[A_RIGHT_WUL]`'s own `F=1000,0` under its own `T=90`, asked by
    /// the engine instead of `K_FWD`, and the roof, the corridor and the
    /// way down are the records' exactly as `call_balloon` runs them.
    /// The mount goes out of the world's picture on the first tick, as
    /// at a boarding (`take_ride_boarded`).
    pub fn open_ride_in_air(
        &mut self,
        kit: &BalloonRide,
        mount_box: Option<(f32, f32, f32, f32)>,
        roof: &[(f32, f32, f32)],
    ) {
        self.ride_records = Some(kit.clone());
        self.ride_mount = mount_box;
        self.ride_moor = kit.moor;
        self.ride_roof = roof.to_vec();
        self.landing_asked = false;
        self.ride_steer = None;
        self.ride_auto = true;
        self.ride_of_the_level = true;
        self.ride_idle_for = 0.0;
        self.ride_bored = None;
        self.ride_bored_shown = 0;
        self.ride_owed = false;
        // His balloon is drawn by HIS art from the first tick, exactly
        // as it is from the arrival hitch of a walked chain.
        self.ride_boarded = true;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        self.grounding = None;
        self.ride = Some(Ride::Flying);
        log::info!(
            "the level opens on his own balloon: {} runs driven, {} up and down steer him, and his one health stands at {}",
            kit.fly.state,
            kit.steer_up.state,
            self.energy as i64
        );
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
        if self.hurt_cd > 0.0 || damage <= 0.0 {
            // A body that takes nothing is not a blow: no window spent and
            // nothing to blink — the same order the volcano law already
            // keeps for the lion on foot (`answer_the_volcanoes`: no cost,
            // no blow).
            return false;
        }
        self.pay_a_blow(damage);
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

    /// Whether the balloon ride is what carries him: the meet law of the
    /// balloons asks this (while riding, a balloon he reaches pops
    /// whatever his energy — a ride that cannot end is unplayable), and
    /// so does every reader that must not ask a riding lion to jump.
    pub fn riding(&self) -> bool {
        self.ride.is_some()
    }

    /// Whether the ride carrying him is one the LEVEL opened and drives —
    /// stage one of the sky (see `open_ride_in_air`). What that changes
    /// is who asks the forward word and what may end the ride: a driven
    /// ride ends at a spent life or the level's edge, never at a pickup it
    /// flies past.
    pub fn ride_driven(&self) -> bool {
        self.ride.is_some() && self.ride_auto
    }

    /// Whether the ride carrying him is the one the LEVEL opened in its own
    /// sky (`open_ride_in_air`) rather than a balloon he called at a turned
    /// crown — WHICH ride it is, for its whole life. Asked by the arena's
    /// claim, which is on that ride and not on any other, and named by the
    /// balloon meet when it refuses that meet's landing word, so the log
    /// says which ride the record is being refused at. (The meet used to
    /// branch on this and end only the called ride, on its record's
    /// `A_DEAD` word; the word of 2026-12-10 — "Never end the ride at a
    /// balloon" — made the meet one rule for both, and what ends either
    /// chain is the level's own: the plate, the crowns, the far face.) It
    /// is NOT [`Lion::ride_driven`]: since the volcano band
    /// hands the level's own ride to the player's keys
    /// (`whose_hands_his_ride_is_in`), that ride is not being driven inside
    /// the band, and the meet that read itself off the driving set a health
    /// balloon's ride down in the middle of the erupting volcanoes (the user,
    /// 2026-12-09: "i pressing key down to fly in direction of healt restore
    /// baloon, and after that lion go out") — the first of the two readings
    /// that word refused, and the second refused the rest of it. Pinned by
    /// `combat::tests::a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`.
    pub(crate) fn ride_is_the_levels_own(&self) -> bool {
        self.ride.is_some() && self.ride_of_the_level
    }

    /// What the level's own drive asks the VIEW to run at, while a drive
    /// the level opened is flying: the pace the ride's OWN record caps
    /// its forward state at — `[A_RIGHT_WUL]`'s `F=1000,0` under its
    /// `T=90` — and whether the level is holding the ride: a drive that
    /// is asked and answers with no forward speed is a drive against a
    /// face of the level's ground, and the view stops with it instead of
    /// pushing the ride through the rock (`follow::FollowCam::
    /// set_levels_drive`). A ride a crown called has no pace of its
    /// own — the player's keys run it and the view follows him there as
    /// it does on foot.
    pub fn ride_drive(&self) -> Option<(f32, bool)> {
        if !self.ride_auto || !matches!(self.ride, Some(Ride::Flying)) {
            return None;
        }
        // THE DRIVE ENDS WHERE THE LEVEL'S ARENA BEGINS. The level's own
        // bird waits on authored ground; the line that ground begins at is
        // the level's, and from there the picture has one thing to look at
        // — the balloon the player is steering (the user, 2026-12-08:
        // "since achive stage with volcanos throving lava auto camera move
        // should be stopped and camera should follow controled baloon").
        // CITED, NOT DROPPED: the drive is `[A_RIGHT_WUL]`'s own record,
        // and its rows run for a ride the arena has not taken; the arena
        // answers its `K_FWD` with nothing.
        if self.arena.is_some() {
            return None;
        }
        // …AND THE DRIVE ENDS AT THE CROWN THE LEVEL HANGS BEFORE ITS
        // VOLCANOES, one stage earlier than its arena, and starts again at
        // the crown it hangs past them: `whose_hands_his_ride_is_in` puts the
        // ride in the player's
        // hands between those two lines and back in the level's past them,
        // so `ride_auto` — and this answer — follow the band. The user asked
        // for exactly that picture (2026-12-08: "before volcanos with lava
        // segment autoscroll level should stop", and after a first reading
        // that stopped only at the arena: "camera still autoscroll on
        // vulcanos with lava segment"; and the same day for the far end:
        // "next auto camera move should back after end of vulcanos with
        // lava"). The lines are the level's own record —
        // `world::level_records::the_lava_bands_two_lines` reads them as the
        // crowns it hangs at the ends of that ground: RAN.01's `KORONA` at
        // x=12 760, 170 px before its first volcano machine, and its
        // `KORONA` at x=16 100, 165 px past its last (the user's next words
        // of the same sitting named those landmarks: "precisly after first
        // crown checkpoint after vulcans auto scroll should back", and "it
        // works in wrong place, to late, camera scroling now stop near to
        // baloon during vulcano eruption, should earlier, before checkpoint
        // crown").
        // CITED, NOT DROPPED: `[A_RIGHT_WUL]`'s rows run to the level's
        // own edge and are not touched here; what is taken is who ASKS
        // them. A held forward key is worth the drive again
        // (`RIDE_FORWARD_BOOST_PX`, this repository's fifteenth word), so
        // the band is crossed at the same pace — by the player.
        let pace = self.ride_records.as_ref()?.steer_right.physics.as_ref()?.cap[0].abs();
        Some((pace, self.speed_across == 0.0))
    }

    /// What the level's own bird's arena asks of this tick — said by the
    /// caller every tick, which is the only party that can know it: it is
    /// which animal of the level waits on which ground. `None` takes the
    /// ask back. See [`Arena`].
    pub(crate) fn tell_of_the_arena(&mut self, arena: Option<Arena>) {
        self.arena = arena;
    }

    /// Say where this level stops driving the ride and where it starts
    /// again: the two crowns it hangs at the ends of the ground its own
    /// volcano class stands on (`world::level_records`, which reads the
    /// level's placements). Said by the caller, like the arena, because a
    /// level's placements are not a thing this body carries.
    pub(crate) fn tell_of_his_free_flight(&mut self, from: Option<f32>, until: Option<f32>) {
        self.free_flight_from = from;
        self.driven_again_from = until;
    }

    /// The arena's claim on the balloon's x while it holds one:
    /// `(the place it is taken to and set down at, the line it does not
    /// cross back over)`. Asked by the ride itself — `hold_his_ride_at_the_arena`,
    /// which is the only thing that speaks about the x the arena owns, and
    /// `ride_fly`, which asks how far its own forward state may run.
    pub(crate) fn arena_claims_his_ride(&self) -> Option<(f32, f32)> {
        self.arena.map(|arena| (arena.begin, arena.west))
    }

    /// Whether the ride the level drove has reached the place the arena
    /// set it down at — the only place the engine then asks its landing
    /// word (`ask_to_be_set_down`, and the caller that raises it).
    pub(crate) fn ride_at_the_arena_beginning(&self) -> bool {
        self.arena.is_some_and(|arena| self.centre >= arena.begin)
    }

    /// Whether the lion's feet stand on the ground of the level's own
    /// bird's arena. There the stage is fought on foot — walk, strike and
    /// throw — and no jump and no look (the user, 2026-12-08: "lion
    /// shouldnt jump on the ground", and 2026-12-10: "lion during boss
    /// fight shouldnt have possibility of jump and looking up and down";
    /// read where they were said, at the volcano stage — the hop refuses
    /// at `step_bodies`, the look keys at `step_climb`).
    pub(crate) fn stands_on_the_levels_arena(&self) -> bool {
        self.arena.is_some_and(|arena| arena.under_him)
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
        if let Some((tl, _)) = self.ride_playback() {
            return Some(tl.sheet.as_str());
        }
        match self.action() {
            // The air art of a level with no authored jump pose IS the
            // walk's held frame — the same pairing `lion_playback`
            // feeds for `Action::Air`.
            Action::Walk | Action::Air => self.walk_sheet.as_deref(),
            Action::Idle => self.idle_sheet.as_deref(),
            _ => None,
        }
    }

    /// Whether the picture running right now IS his balloon's own drawing
    /// — the one the ride chain runs the balloon through: `[A_LADOW]`,
    /// the set-down, and `[A_GO_BALON]`, the boarding state whose 46 rows
    /// are the same drawing run backwards (`ride_playback`, and the forty-
    /// second word's law at `present::parked_balloon_sprite`: "the ladder
    /// is not part of a parked balloon: it is the thing that goes DOWN
    /// when he leaves and comes back up when he boards, and both of those
    /// are HIS states"). The two states name ONE sheet in the
    /// level's own record (`RAN.01: uj11`), so the sheet the running state
    /// carries answers it and no state name is written here. His own body
    /// art — the flight's `A_FLY_WUL`, the crown, the walks to the
    /// balloon — is not the balloon's picture and keeps the foot line.
    pub(crate) fn runs_his_balloons_picture(&self, sheet: &str) -> bool {
        self.ride.is_some()
            && self
                .ride_records
                .as_ref()
                .is_some_and(|records| !records.set_down.sheet.is_empty() && records.set_down.sheet == sheet)
    }

    /// Whether he is standing OUTSIDE his balloon while its picture runs.
    /// The boarding chain — `[A_GO_BALON1]`, then `[A_GO_BALON]` — is the
    /// half he walks to it on foot: its rows are counted while his feet are
    /// still the level's plate, and the lift to the mooring either runs at
    /// the ride's own pace or answers nothing at all, because the arena that
    /// states the mooring stops being stated once the level's bird is down
    /// (`lib::the_plate_the_levels_bird_waits_on` asks the bird's own stage,
    /// measured: the boarding after his fight runs with no arena at all). The
    /// balloon is not with him in those rows: it stands where the level
    /// moored it — `Arena::moor_line` says that to the physics,
    /// `assets::LevelAssets::balloon_moor` to the picture. So the balloon's
    /// picture hangs at its mooring here, and hung at his feet instead it
    /// drew the ladder and the rope's anchor inside the rock under him (the
    /// forty-third word, 2026-12-09: "second animation is below map").
    pub(crate) fn stands_outside_his_balloon(&self) -> bool {
        matches!(self.ride, Some(Ride::Boarding { .. }))
    }

    /// The words the load resolved with his ground states — carried to
    /// the body and the picture exactly as their rows were.
    pub(crate) fn set_ground_picture(&mut self, walk: Option<&str>, idle: Option<&str>) {
        self.walk_sheet = walk.map(str::to_owned);
        self.idle_sheet = idle.map(str::to_owned);
    }

    /// A signal word from an object's own state — the popped balloon's
    /// `A_DEAD` writes `GEN K_GEN2` at its row 6 on RAN.01. It reaches
    /// only a chain whose flight names that word as the way to the
    /// landing, and it LATCHES: the flight asks `(1)=K_GEN2`, the
    /// landing asks `(1)=K_GEN2` again, and nothing but `[A_LADOW]`
    /// clears it — the key-map law these conditions have always run by.
    pub(crate) fn balloon_signal(&mut self, word: &str) {
        if let Some(records) = &self.ride_records
            && records.fly.transitions.iter().any(|(target, _, cond)| cond == word && *target == records.land.state)
        {
            self.landing_asked = true;
        }
    }

    /// The level's own walking ground rises under a ride that is carrying
    /// him, and the level's own bird — the one whose leaf writes a fight
    /// of its own — waits ahead on it: the engine asks the flight's OWN
    /// landing word, and the chain lands him and lets him out. RAN.01's
    /// stage is what this is for (the user, 2026-12-07: "The camera
    /// should also stop before the boss fight; in the middle of the lava
    /// volcanoes, the character should get out of the balloon").
    ///
    /// CITED, NOT DROPPED: that flight's record leads `[A_FLY_WUL]` to
    /// `[A_START_LAD1]` on `K_GEN2`, a word the shipped records raise from
    /// the popped balloon's `A_DEAD` row 6 — a raiser this engine now refuses
    /// for any lion who is riding, since the word of 2026-12-10 ("Never end
    /// the ride at a balloon", §A HEALTH BALLOON ENDS NO RIDE in
    /// docs/engine-conventions.md); the balloon's pop keeps its rows, its art
    /// and its spend, and raises the word only at a lion on foot. So while a
    /// ride carries him this is the word's raiser. The word, the landing
    /// state and the
    /// set-down stay the record's to the row; what is this engine's is
    /// raising it, exactly as `ride_fly` already raises the flight's own
    /// `[A_RIGHT_WUL]` when nothing is held. Nothing here reads the
    /// ground: the caller asks this when the level's own ground and its
    /// own bird answer together, and `[A_START_LAD1]`'s own `G=0,200`
    /// is what brings him down to it. Answers `true` the once it raises
    /// the word — the caller says its piece on that, not every tick it
    /// asks again while the descent runs.
    pub(crate) fn ask_to_be_set_down(&mut self) -> bool {
        let Some(records) = &self.ride_records else { return false };
        if !matches!(self.ride, Some(Ride::Flying)) || self.landing_asked {
            return false;
        }
        let Some((_, _, word)) = records.fly.transitions.iter().find(|(target, _, _)| *target == records.land.state)
        else {
            return false;
        };
        log::info!(
            "the level's own ground and its own bird are under the ride at ({:.0},{:.0}): the flight's own \
             word {word} lands him",
            self.centre,
            self.foot_line
        );
        self.landing_asked = true;
        true
    }

    /// Take the word that his balloon is now drawn by HIS art, not the
    /// placement's still picture: set at the boarding, read once by the
    /// caller, which takes the placement out of the world.
    pub(crate) fn take_ride_boarded(&mut self) -> bool {
        std::mem::take(&mut self.ride_boarded)
    }

    /// Take the word that his balloon is the world's picture again: set
    /// when the chain ends — the set-down's rows running out, or the fall
    /// that ends a ride for good — read once by the caller, which puts
    /// the placement back. The cycle needs it: the next ride is walked to
    /// the same balloon (`call_balloon`).
    pub(crate) fn take_ride_ended(&mut self) -> bool {
        std::mem::take(&mut self.ride_parked)
    }

    /// The state the ride is drawing right now, with the clock it draws
    /// at: the walk art cycles at the gait clock like every `walk` here,
    /// the one-shot states (the crown, the inflation, the way off) run
    /// their rows once across the ticks the phase gave them, and the
    /// steers loop their own rows while their key holds — no art is
    /// invented, and the sheet each state names is in its record.
    pub(crate) fn ride_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let phase = self.ride?;
        let records = self.ride_records.as_ref()?;
        Some(match phase {
            // One row of the crown going on: its row, held.
            Ride::Wearing { .. } => (&records.wear, Tempo::LegacyHold),
            Ride::Walking { toward_left } => {
                let walk = if toward_left { &records.walk_left } else { &records.walk_right };
                (walk, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS))
            }
            Ride::Boarding { from_left, index, .. } => {
                let chain = if from_left { &records.board_from_left } else { &records.board_from_right };
                // The boarding rows play at the clock `ride_board` counts
                // the state at — the state feed, `rows::feed_clock_ticks` —
                // so the balloon going up and the lion being aboard end on
                // one tick, as the set-down's half does.
                (chain.get(index)?, rows::Tempo::StateFeedFrom(0))
            }
            Ride::Flying => match (self.ride_bored, records.bored.as_ref()) {
                // The wait's state IS the picture: its rows, once, at
                // their own milliseconds — the same one clock a state
                // whose rows are only art runs by everywhere else
                // (`rows::row_clock_ticks` counts the wear and the sit
                // the same way, §A state's rows are its clock, and the
                // word of 2026-12-11 adds this chain to it).
                (Some(b), Some(bored)) => match b {
                    Bored::Entering { .. } => (&bored.entry, rows::Tempo::LegacyHold),
                    Bored::Waiting { branch, at, .. } => {
                        (bored.branches.get(branch)?.get(at)?, rows::Tempo::LegacyHold)
                    }
                },
                _ => match self.ride_steer {
                    Some(which) => {
                        let steer = match which {
                            RideSteer::Up => &records.steer_up,
                            RideSteer::Down => &records.steer_down,
                            RideSteer::Left => &records.steer_left,
                            RideSteer::Right => &records.steer_right,
                        };
                        (steer, rows::loop_rows(steer))
                    }
                    None => (&records.fly, Tempo::LegacyHold),
                },
            },
            Ride::Landing => (&records.land, Tempo::LegacyHold),
            // The picture of the set-down plays at the clock its state's
            // ticks are counted at — the ÷4 `ride_land` explains for the
            // forty-first word — each row for the milliseconds the record
            // writes divided by that scale, which is what `Tempo::State-
            // FeedFrom` is: one clock for a state and its art, the law
            // §Row grammar: `.MOV` numbers, mirroring, and the row clock
            // keeps. The same reading `lion_sprite` already gives the
            // climb's own ladder rows (`Action::Climb`), and `look_tempo`
            // is the same clock again for the look gestures.
            Ride::GettingOff { .. } => (&records.set_down, rows::Tempo::StateFeedFrom(0)),
        })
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
        // own rows when the reaction can play, and the rest of the climb
        // or the plunge when one of THOSE keeps the body — a pickaxe
        // pull up the rock outlasts the reaction's rows, and the player
        // asked for that climb to be his i-frame window (the user,
        // 2026-12-01: "for whole animation character should have
        // i-frame(be immortal)").
        self.hurt_cd = for_ticks.max(self.holds_body_ticks()).max(self.props.hit_grace_ticks).max(1) as f32 * PHYS_DT;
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
        self.hit_ticks = for_ticks.max(1);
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
        // A fling is not a jump (`Water::takes` reads the difference).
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
    /// (2026-12-03). A bounce is neither a jump nor a fling: `Water::takes`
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
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        self.grounding = None;
        self.launched = false;
        self.launch_vx = 0.0;
        self.climbing = false;
        self.climbing_moving = false;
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

    /// One fixed physics tick. Order follows the `platformer` skill's
    /// feel core: stamps → climb/jump → release cut → gravity → move.
    pub fn step(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) {
        self.tick += 1;
        // What the direction keys actually say, kept before the
        // fighting and stone-work states replace `input` with their
        // planted shadow. The FC carry asks THIS, not the shadow — the
        // player holding a direction is what the carry answers to.
        let raw_dir = input.push;
        // The tool key's state likewise (see `StepInput::use_held`):
        // the chain junctions below ask the live key, exactly as the
        // records' raisers are written at EVERY row of the running
        // state and the reference build matches them against it.
        let raw_use_held = input.use_held;

        // The tool states end the way their records end. The `_PR`
        // pair on the live key — `A_KAMIEN_PR(1)=!K_FIRE` and
        // `A_KILOF_PR(1)=!K_FIRE`, the moment the tool key is let go he
        // is standing normally again; its other named exit, the tool
        // out of his hand (`!K_F3`/`!K_F4`), is the caller's
        // (`end_wind`). `A_KONEWKA` names only `AC_BREAK_NEXT`: it runs
        // its rows once and ends there, whoever still holds the key —
        // which is why the pour counts its own ticks. Losing the
        // ground ends either: all three are raised out of `[A_DRAP]`,
        // standing still, and none names an air form.
        if self.wind_tool.is_some() {
            if self.wind_ticks > 0 {
                self.wind_ticks -= 1;
                if self.wind_ticks == 0 || !self.grounded() {
                    self.wind_tool = None;
                }
            } else if !raw_use_held || !self.grounded() {
                self.wind_tool = None;
            }
        }

        // One verb answers one tick: the first state that owns the tick
        // answers it alone, in the order the records raise them. The
        // clock and the rows stay out here — every step below counts
        // only the caller's ticks, and none of them converts a row
        // count itself (the feed-scale law of `docs/engine-conventions.md`
        // keeps every `rows::` call naming its scale, and every such
        // call is the caller's).
        if self.step_departure() {
            return;
        }
        if self.step_deflation() {
            return;
        }
        if self.step_departed() {
            return;
        }
        if self.step_swim(terrain) {
            return;
        }
        if self.step_chisel() {
            return;
        }
        if self.step_walkman(input) {
            return;
        }
        if self.step_ride(input, terrain, world_width) {
            return;
        }

        self.step_hit();

        self.step_fight_hand(input, raw_use_held);

        let input = self.step_gestures(input);

        if self.step_climb(&input, terrain) {
            return;
        }

        self.step_jump(&input);

        self.step_walk(&input);

        // The one motion a state asks for out of the pose itself: the
        // `FC` rows of the blow. Asked after the keys have had their
        // say and immediately before the body moves — the pose is
        // planted, this is the only thing that carries him, and only
        // for the rows that write the word. The RAW key state goes in:
        // by this point `input` is the planted shadow, and whether the
        // player still holds a direction toward the blow is the only
        // thing that decides whether the carry runs (see
        // `apply_fight_pull`).
        self.apply_fight_pull(raw_dir);

        self.step_move(terrain, world_width);

        self.step_dive();
    }

    /// The departure (`A_ODLOT`, `seq=end`) — the level's ending, and
    /// the only state of his that no key of his own raises. Its rows
    /// say what it is: `lock` on every row until the `unlock` at row
    /// 20, `G=0,0` and `T=30,30`, so no part of the platformer is
    /// running — the body here is being carried, and it has one way
    /// out, its own length (`A_DEAD(32)=AC_BREAK_NEXT`).
    fn step_departure(&mut self) -> bool {
        if self.departure_ticks > 0 {
            self.departure_ticks -= 1;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            if self.departure_ticks == 0 {
                self.departed = true;
            }
            return true;
        }
        false
    }

    /// The deflation, at the same law as the departure: the rows run,
    /// the body does nothing, and the record's own exit (`AC_TIME` at
    /// the row the caller counted) is the tick the next life is asked
    /// to run. His picture during it is the black cut, not the world —
    /// what moves there is the cut's own framing
    /// (`present::death_screen_sprites`).
    fn step_deflation(&mut self) -> bool {
        if self.death_ticks > 0 {
            self.death_ticks -= 1;
            self.death_runs += 1;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            if self.death_ticks == 0 {
                // The rows ran out: this is one of the two ends the cut's
                // own record writes, and the sky a driven ride was cut
                // short in is paid back here exactly as at the other one
                // (the user, 2026-12-07; what the recordings show of this
                // level, the film reading §Q2; the why in
                // `the_sky_is_paid_back`).
                self.the_sky_is_paid_back();
            }
            return true;
        }
        false
    }

    /// His state ends in `A_DEAD`, which in the shipped script is where
    /// the level stops asking about him. ENGINE LAW: this engine has no
    /// end-of-level to hand him to (the framing:
    /// `docs/roadmap/v0.2.md`), so the answer is that nothing is
    /// asked of him any more — no input, no gravity, no
    /// grip. What stays on screen is the last frame of the `end`
    /// sheet: the two of them, gone.
    fn step_departed(&mut self) -> bool {
        self.departed
    }

    /// In the water: `A_WPAD`, then the `A_WYJSCIE` it hands to. Both
    /// are `F=0,0 G=0,0` with their rows under `lock`, so the laws of
    /// the platformer are simply not running — no gravity, no walk, no
    /// jump, no grip; the body stays where the trigger found it and
    /// the art plays its rows. Neither state has any way out but its
    /// own length (`AC_BREAK_NEXT`), and the one that ends hands to
    /// `A_DRAP` — which is what this engine's ordinary ground state
    /// already draws. The caller applies the exit state's commands.
    fn step_swim(&mut self, terrain: &Terrain) -> bool {
        if self.dive_ticks > 0 {
            self.dive_ticks -= 1;
            self.dive_done += 1;
            // Taken in by one of the engine's columns, the body goes down
            // with that column's water until it reaches the pool; taken in
            // by the level's own region it holds, exactly as the states'
            // `lock` rows and their `G=0,0` say. See `Water::carries_to`.
            if let Some(to) = self.dive_carry_to {
                self.foot_line = if self.foot_line < to {
                    (self.foot_line + COLUMN_CARRY_PX_PER_S * PHYS_DT).min(to)
                } else {
                    self.foot_line
                };
            }
            if self.dive_ticks == 0 {
                self.dive_done = 0;
                self.dive_carry_to = None;
                self.exit_ticks = self.exit_len;
                // The state's own first rows are commands, not art, and
                // they run before its first frame: `pos 1020,692` puts the
                // lion back at the near bank of its pool. Nothing in the
                // engine chose that place.
                if let Some((exit_across, exit_line)) = self.water.and_then(|water| water.exit_pos) {
                    // The authored point is at the left edge of the pool,
                    // over water: the level's own ground lines do not reach
                    // there — the bank's polyline ends at (984,686), 36 exit_across
                    // to the left — and the state's frames are the lion
                    // hauling himself out. ENGINE READING: stand him on the
                    // nearest authored ground; if the level's ground is not
                    // that close, `pos` is applied exactly as written and
                    // physics answers the rest.
                    let (start_across, start_line) = match terrain.nearest_surface(
                        exit_across,
                        exit_line,
                        self.props.exit_ground_reach,
                    ) {
                        Some((bank_across, bank_line))
                            if (bank_across - exit_across, bank_line - exit_line) != (0.0, 0.0) =>
                        {
                            log::info!(
                                "A_WYJSCIE's exit ({exit_across:.0},{exit_line:.0}) has no ground at its own x: standing on the authored bank at ({bank_across:.0},{bank_line:.0})"
                            );
                            (bank_across, bank_line)
                        }
                        _ => {
                            log::info!(
                                "A_WYJSCIE puts the lion at its authored exit ({exit_across:.0},{exit_line:.0})"
                            );
                            (exit_across, exit_line)
                        }
                    };
                    self.centre = start_across;
                    self.foot_line = start_line;
                }
                // That state's other command is the turn: `A_WYJSCIE`
                // writes `ldir`, and the way out always leaves him facing
                // left — the level's near bank is the only ground its own
                // lines reach from that point. `A_WPAD`, the fall in,
                // writes no direction at all and keeps whichever way he was
                // going: see `Water::exit_left`.
                if self.water.is_some_and(|water| water.exit_left) {
                    self.facing = Facing::Left;
                }
            }
            return true;
        }
        if self.exit_ticks > 0 {
            self.exit_ticks -= 1;
            self.dive_done += 1;
            if self.exit_ticks == 0 {
                // Both water states are over: the next body of water he
                // is taken into asks for its own cost. See `dive_paid`.
                self.dive_paid = false;
            }
            return true;
        }
        false
    }

    /// Cutting holds in the rock (`A_KILOF`). Like the water states this
    /// one runs `F=0,0 G=0,0`: the platformer's laws are not running,
    /// and the motion is entirely in the rows — `10,300,m 9,-40`, which
    /// the caller carries from the manifest as `ChiselZone::step`. The
    /// state's own rows loop (`1,300,GOTO_REL 3`) and its last row
    /// reads `AC_RECT,K_GEN1` against the `RECT` band the level places
    /// at the top of the rock; what follows that exit in the script is
    /// `A_JUMP_S(2)=AC_BREAK_NEXT`, the hop out. ENGINE READING: the
    /// loop runs until his feet reach that band — that is the level's
    /// own test, at this engine's clock for the rows, and the
    /// displacement of one pass spread across the pass instead of in
    /// one jump at its row. Nothing here chooses the height, the step
    /// or the exit.
    fn step_chisel(&mut self) -> bool {
        if self.chisel_ticks > 0 {
            let Some(zone) = self.chisel else {
                // The place was withdrawn mid-climb; a `CHECK_ALL` state
                // with nothing to answer it ends, like every other.
                self.chisel_ticks = 0;
                return true;
            };
            let pass = zone.pass_ticks as f32;
            self.centre += zone.step.0 / pass;
            self.foot_line += zone.step.1 / pass;
            self.chisel_ticks -= 1;
            // The blow of this pass: the tick at which the animator is on
            // the row the state's `m` word commands the lift — fully
            // extended into the rock, which is what the player sees hit.
            // The clamp only keeps an out-of-range zone honest; the
            // loader clamps `chop` inside the pass.
            let into_pass = zone.pass_ticks - 1 - self.chisel_ticks;
            if into_pass == zone.chop_ticks.clamp(0, zone.pass_ticks - 1) {
                self.chisel_chop = true;
            }
            if self.foot_line <= zone.end_line {
                self.chisel_ticks = 0;
                // `A_JUMP_S`: his own jump, and the only way out the
                // state has at the top. Physics resumes; the ledge the
                // level draws there answers the landing.
                self.grounding = None;
                self.speed_down = -self.props.jump_velocity;
                self.in_jump = true;
                log::info!(
                    "the lion cuts his way up the rock to ({:.0},{:.0}) and jumps out",
                    self.centre,
                    self.foot_line
                );
            } else if self.chisel_ticks == 0 {
                // One pass of the rows done: `GOTO_REL 3`, again — and
                // another pull at the rock, whose blow the next pass will
                // arm at its own `m` word.
                self.chisel_ticks = zone.pass_ticks;
            }
            return true;
        }
        false
    }

    /// The Walkman. All three of its states run `F=0,0 G=0,0`, like the
    /// water and the rock: the platformer's laws are not running and
    /// the motion is entirely in the rows, so nothing here moves him.
    /// Two things end the wait, and both are the player's — a key of
    /// any kind stands him up (the reading of the state's own `|K_ANY`,
    /// and the only one that cannot trap him in a pose the level gave
    /// no length to), and being hit hands him to `A_DOSTAL`, the
    /// reaction every one of his states raises. Canceling into the
    /// stand-up rather than out of the pose is his art's doing: the
    /// frames he is on have him sitting, and the only ones that put him
    /// back up are `[A_BOR_END]`'s.
    fn step_walkman(&mut self, input: &StepInput) -> bool {
        if let Some(phase) = self.walkman {
            let asked = asked_to_go(input);
            self.walkman = if self.hit_ticks > 0 || !self.grounded() {
                None
            } else {
                match phase {
                    Walkman::Sitting(_) if asked => Some(Walkman::Ending(self.walkman_end_rows)),
                    Walkman::Sitting(1) => Some(Walkman::Playing(0)),
                    Walkman::Sitting(tick) => Some(Walkman::Sitting(tick - 1)),
                    Walkman::Playing(_) if asked => {
                        log::debug!("the radio is put away because he asked");
                        Some(Walkman::Ending(self.walkman_end_rows))
                    }
                    Walkman::Playing(tick) => Some(Walkman::Playing(tick + 1)),
                    Walkman::Ending(1) => None,
                    Walkman::Ending(tick) => Some(Walkman::Ending(tick - 1)),
                }
            };
            return true;
        }
        false
    }

    /// The balloon ride, run as the chain of states the level's lion
    /// wrote: one phase per state, each with the numbers THAT state's
    /// record carries (`F`/`T`/`G` in `StateTimeline::physics`) and every
    /// row count the caller's, as everywhere else
    /// (docs/engine-conventions.md, the feed-scale law). While the ride
    /// runs his own ride states ARE the physics and the picture: the hit
    /// counters tick (a blow still spends his energy — `combat` answers
    /// that — and the balloon carries him through the pose), the
    /// platformer's keys reach only the flight, whose steering the
    /// flight's own transitions decide, and death is the one thing that
    /// outranks the chain: the deflation runs above this in the step
    /// order and the respawn drops the ride with everything else.
    fn step_ride(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) -> bool {
        let Some(phase) = self.ride else {
            return false;
        };
        let Some(records) = self.ride_records.take() else {
            self.ride = None;
            return false;
        };
        // Anything but the flight ends the wait: the picture belongs to
        // the new state from its first tick, and the wait's clock starts
        // again at the next flight.
        if !matches!(phase, Ride::Flying) {
            self.ride_bored = None;
            self.ride_idle_for = 0.0;
        }
        // The hit counters tick while the ride runs — i-frames and the
        // blink keep their clocks — but no hit pose interrupts the
        // balloon: his own ride states are the only art that carries him.
        // The blow itself, and what it costs, `combat` answers.
        self.step_hit();
        // IN HIS BALLOON HIS MODEL IS TURNED THE WAY ITS PICTURE IS
        // DRAWN: right, whatever way he is going. His ride's states name
        // ONE sheet for the hover and for both horizontal steers — at
        // RAN.01 `A_FLY_WUL`, `A_LEFT_WUL` and `A_RIGHT_WUL` all read
        // `uj01` (manifest.ron:12685,12949,12986) — the record carries no
        // turned art of a balloon, and its picture has one reading: the
        // direction of travel is carried by the motion, which the flight's
        // own `F`/`G` rows state, and the engine's mirror would only flip
        // a picture that was drawn to be read one way (the user, at
        // RAN.01, the forty-third word, first "direction of model is wrong
        // after back to air, lion is turn left" and then the law itself:
        // "lion on air should always be turned right"). Asked of every
        // phase whose art IS the balloon — the boarding, the flight, the
        // landing and the set-down — because that is one picture and not
        // four. The walk to it is on the level's ground and faces the way
        // it walks (`ride_walk`), the crown he puts on to call it stands
        // him as he came, and once his feet are back on the ground his own
        // states turn him as anywhere else (`step_walk`): this is the ride
        // and nothing else.
        if matches!(phase, Ride::Boarding { .. } | Ride::Flying | Ride::Landing | Ride::GettingOff { .. }) {
            self.facing = Facing::Right;
        }
        match phase {
            Ride::Wearing { left, toward_left } => {
                if left > 1 {
                    self.ride = Some(Ride::Wearing { left: left - 1, toward_left });
                } else {
                    // The wear state's side words — `A_MA_KORONE(1)=
                    // K_GEN1,K_GEN2`, which side of him the balloon stands
                    // on — raised by the engine asking which side it is on.
                    self.ride = Some(Ride::Walking { toward_left });
                }
            }
            Ride::Walking { toward_left } => self.ride_walk(&records, toward_left, terrain, world_width),
            Ride::Boarding { from_left, index, left } => {
                self.ride_board(&records, from_left, index, left, world_width);
            }
            Ride::Flying => self.ride_fly(&records, input, terrain, world_width),
            Ride::Landing => self.ride_land(&records, input, terrain, world_width),
            Ride::GettingOff { left, held } => {
                self.speed_across = 0.0;
                // HIS KEYS OUTRANK THE SETTLING ART (the user, 2026-12-08:
                // "lion before boss to slow going out of balloon so boss
                // start to throw pocisk before lion is on ground").
                // `[A_LADOW]` writes 46 rows of 400 ms, and RAN.01's bird is
                // raised by his FEET on the plate, not by the end of those
                // rows (`lib::answer_the_ground_the_levels_bird_waits_on`,
                // the thirteenth word), so the fight was already throwing at
                // him while he could still do nothing. CITED, NOT DROPPED:
                // those rows still run, at their own clock, for anyone who
                // lets them; what answers here is the player. The first
                // verb he asks ends the set-down and the stand runs him
                // from that tick — the same end the rows reach on their
                // own, one law, one end state.
                //
                // A VERB HE ASKS, not a key he happens to be holding: the
                // ride is brought to this arena under a held forward key
                // (`ran-01-sky`'s own last leg is that key), so a key that
                // was already down when the word was raised asks nothing
                // new — the forty-first word's ladder would never be seen
                // in play. `held` is the mask as of the tick before this
                // one; a bit that was not in it is a key going down now.
                let now = keys_verb(input);
                let asked = now & !held != 0;
                if left > 1 && !asked {
                    self.ride = Some(Ride::GettingOff { left: left - 1, held: now });
                } else {
                    if asked && left > 1 {
                        log::info!(
                            "his own keys answer before {} has run its rows: he stands at ({:.0},{:.0})",
                            records.set_down.state,
                            self.centre,
                            self.foot_line
                        );
                    }
                    // The chain closes on the state that opened it: the
                    // stand runs him from here, his balloon goes back to
                    // the world's picture, and nothing of the ride stays
                    // on him — so the stand can answer the meet again and
                    // open the same chain (`call_balloon`). A ride the
                    // level drove is set down like any other: from the
                    // ground up, the chain the records write answers the
                    // next crown, keys and all (stage two's control is
                    // the next work; nothing here reaches past this set-
                    // down).
                    self.ride = None;
                    self.ride_auto = false;
                    self.ride_parked = true;
                    // …and his feet are on the level's ground from that
                    // tick, at the foot of the ladder his own rows drew
                    // (`stand_at_the_ground_his_ladder_feet_reach`). The
                    // bird's stage is raised by his feet on this plate,
                    // so this is the tick his fight begins on.
                    self.stand_at_the_ground_his_ladder_feet_reach(terrain);
                }
            }
        }
        // The arena's claim is on the whole ride the level drove, not on
        // its flying phase only — see `hold_his_ride_at_the_arena`. The
        // claim on its LINE belongs to the set-down alone (`ride_land`,
        // `hold_his_ride_at_the_mooring`): while the level's four keys are
        // the player's, his dive down below that line is his own.
        if self.ride.is_some() {
            self.hold_his_ride_at_the_arena();
        }
        if self.ride.is_some() {
            self.ride_records = Some(records);
        } else {
            self.ride_mount = None;
            self.ride_roof.clear();
            self.ride_steer = None;
        }
        true
    }

    /// `[A_GO_TO_BALON_L/R]`: walked at the state's own `G` — the record
    /// writes `G=400,0` on BOTH walks, so the direction is which side the
    /// balloon is on (the `_L`/`_R` pair the wear state answers, and the
    /// names agree) — capped at its own `T`, and ended standing in the
    /// balloon's column: that is the walk's only named exit (`K_GEN3`
    /// asks at the balloon it walked to), and the walk's losing the
    /// ground un-authorizes the chain, because no air form of it exists.
    fn ride_walk(&mut self, records: &BalloonRide, toward_left: bool, terrain: &Terrain, world_width: f32) {
        let walk = if toward_left { &records.walk_left } else { &records.walk_right };
        let (push, cap) = walk
            .physics
            .as_ref()
            .map_or((0.0, 0.0), |ph| (ph.gravity[0].abs().max(ph.accel[0].abs()), ph.cap[0].max(0.0)));
        let target = if toward_left { -cap } else { cap };
        if self.speed_across < target {
            self.speed_across = (self.speed_across + push * PHYS_DT).min(target);
        } else if self.speed_across > target {
            self.speed_across = (self.speed_across - push * PHYS_DT).max(target);
        }
        self.facing = if toward_left { Facing::Left } else { Facing::Right };
        self.step_move(terrain, world_width);
        if !self.grounded() {
            log::info!("the walk to his balloon lost the ground: the chain opens again from the stand");
            self.ride = None;
            return;
        }
        if let Some((left, _, right, _)) = self.ride_mount
            && self.centre + BODY_HALF >= left
            && self.centre - BODY_HALF <= right
        {
            // Reached. The still picture of his balloon goes with this
            // word: from the arrival hitch on, the balloon is drawn by
            // HIS art, and it comes back when the chain ends
            // (`take_ride_ended`). The record places it once and this
            // engine takes it at its word: one mount, walked to as many
            // times as the stand is asked.
            self.ride_boarded = true;
            self.speed_across = 0.0;
            // AND HE STEPS INTO IT AT ITS MOORING, from the first row of
            // the boarding chain — not at the end. His inflation states
            // draw the balloon WITH his body (`uj11`'s rows are the same
            // 62 × 107…206 balloon, ladder included, hung below him), so a
            // body left on the plate for 46 rows brings his level's balloon
            // DOWN to the bushes and then hands it back 129 px higher when
            // the state ends — the forty-second word's "anchor back still
            // seems bring baloon down", seen from the other side of the
            // same picture. The mooring is one line for the whole cycle:
            // the set-down holds the ride at it, the parked balloon is
            // drawn to it (`present::parked_balloon_sprite`) and the
            // boarding stands him at it. Where no mooring is told nothing
            // moves here, and the chain ends at the picture's foot as it
            // always did.
            self.stay_in_his_balloon_at_its_mooring();
            let chain = if toward_left { &records.board_from_left } else { &records.board_from_right };
            // The boarding chain is stated at the state-feed clock, the
            // same one its other half runs at — `ride_board` carries the
            // forty-second word.
            self.ride = Some(Ride::Boarding {
                from_left: toward_left,
                index: 0,
                left: chain.first().map_or(1, rows::feed_clock_ticks).max(1),
            });
        }
    }

    /// THE LINE HIS FEET STAND AT WHILE HE IS IN HIS BALLOON: the line his
    /// level moors that balloon at — its own `y`, the feet point of its own
    /// art. Asked of the arena while the level's bird holds his stage
    /// (`Arena::moor_line`), and of the chain's own balloon (`ride_moor`,
    /// carried from `BalloonRide::moor` when the ride opens), which is the
    /// half the arena never sees: the walk back to his balloon is after the
    /// bird has flown out. Asked at the boarding's first row and at its last,
    /// so the body, its own art and the level's picture are the same
    /// balloon at the same place for the whole state. Answers `None` where
    /// no mooring is told — there the picture's foot answers, at the
    /// chain's end only, exactly as before.
    fn stay_in_his_balloon_at_its_mooring(&mut self) -> Option<f32> {
        let line = self.balloon_mooring_line().or_else(|| self.his_balloons_moor().map(|(_, line)| line))?;
        self.foot_line = line;
        self.speed_down = 0.0;
        self.grounding = None;
        Some(line)
    }

    /// The boarding states, one after the other, each for its own rows
    /// (`A_GO_BALON1`'s one-row arrival hitch is the left walk's only
    /// difference from the right one — the chain runs it as written),
    /// and at the last one's end he is in the balloon: the body reaches
    /// the picture his own record placed there. The inflation writes no
    /// motion — its `M` rows are not carried, its ART is the balloon
    /// going up — so the state's end is where he is aboard.
    ///
    /// BOTH HALVES OF THE CYCLE ON ONE CLOCK, the forty-second word,
    /// 2026-12-09: "[…]animation of back to ballon after fight is too
    /// slow". `[A_GO_BALON]` writes 46 rows of 400 ms — the same row list
    /// `[A_LADOW]` writes, run backwards, and 2 208 ticks of the lion
    /// standing at his balloon at their face value. The set-down half was
    /// stated at `rows::TIME_FEED_SCALE` forty-first word ago; this is the
    /// same cycle's other half, so it is stated at that same one and its
    /// picture plays at it too (`ride_playback`). CITED, NOT DROPPED: the
    /// 46 rows still run, in order, once, and the level's own sky is not
    /// waiting on either half — a run that opens on the balloon is opened
    /// ABOARD it (`open_ride_in_air`), so no ride's own inflation was ever
    /// the pace its accepted routes carried, and nothing queues behind this
    /// state but the lion.
    fn ride_board(&mut self, records: &BalloonRide, from_left: bool, index: usize, left: i64, world_width: f32) {
        let chain = if from_left { &records.board_from_left } else { &records.board_from_right };
        if left > 1 {
            self.ride = Some(Ride::Boarding { from_left, index, left: left - 1 });
            return;
        }
        if index + 1 < chain.len() {
            self.ride = Some(Ride::Boarding {
                from_left,
                index: index + 1,
                left: rows::state_ticks(&chain[index + 1], rows::TIME_FEED_SCALE).max(1),
            });
            return;
        }
        if let Some((left, _top, right, bottom)) = self.ride_mount {
            self.centre = ((left + right) * 0.5).clamp(BODY_HALF, world_width - BODY_HALF);
            // …AND HE IS ABOARD AT THE LINE HIS LEVEL MOORS THAT BALLOON
            // AT, not at the foot of the picture: the placement's `y` IS
            // that line, and since the forty-second word the parked
            // balloon is DRAWN down to its own join (`present::parked_-
            // balloon_sprite`), so its body's foot and the ride's feet are
            // one line — the same line the set-down holds the balloon at
            // and the same line the boarding stood him at a state ago.
            // With no mooring told the picture's foot answers, as it did.
            // …and the foot of the picture answers ONLY where no mooring is
            // told at all: the forty-third word, 2026-12-09, measured this
            // engine standing him there at its own moored balloon, because
            // the arena had stopped answering and the lift above had
            // therefore done nothing. Where the lift answered, its line IS
            // the answer — the line his level's placement states and the
            // same rows his last frame draws the balloon at.
            if self.stay_in_his_balloon_at_its_mooring().is_none() {
                self.foot_line = bottom;
            }
        }
        self.grounding = None;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        log::info!("the inflation runs out and he is aboard: {}", records.fly.state);
        self.ride = Some(Ride::Flying);
    }

    /// WHICH SKY HE STANDS IN: `Some(true)` is the stretch the level hands
    /// to him — from the last crown it hangs before its volcanoes to the
    /// first one past them — `Some(false)` is the level's own sky, and
    /// `None` is a level that throws no burning lava at
    /// all, a sky the level drives end to
    /// end (`World::free_flight_from`, `World::driven_again_from`,
    /// both read by `level_records::the_lava_bands_two_lines`).
    /// [`Lion::whose_hands_his_ride_is_in`] asks it for the ride and the
    /// frame loop (`lib::follow_camera`) asks it for the view that follows
    /// him: ONE reading, so the two can never disagree about where the
    /// band is.
    /// THOSE LINES ARE READ ONE-WAY, which is the same order as the view
    /// they arm: the picture inside that stretch never gives ground back
    /// (`follow::FollowCam::keep_his_ground`), so the player CAN back up to
    /// the picture's left edge — and west of the west line again. Backing
    /// there must not hand the ride back to the level, because the level's
    /// drive would start running the picture again while the balloon sat
    /// pinned at that edge (the user, 2026-12-09: "when baloon touch left
    /// edge of screen autoscrolling seems be enabled as long as long it
    /// touching it"). Only the east crown — the landmark that same user
    /// named for the hand-back ("precisly after first crown checkpoint after
    /// vulcans auto scroll should back") — takes the sky back. CITED, NOT
    /// DROPPED: the west line still ends the drive where the level hangs it,
    /// and a sky west of it that was never crossed is the level's, exactly
    /// as before; what is one-way is the HANDING BACK, because the picture
    /// of that stretch is one-way.
    pub(crate) fn stands_in_his_levels_lava(&mut self) -> Option<bool> {
        let from = self.free_flight_from?;
        let past_his_own_flight = self.centre >= from;
        let at_his_east_line = self.driven_again_from.is_some_and(|until| self.centre >= until);
        if past_his_own_flight && !at_his_east_line {
            self.ride_his_own_sky = true;
        } else if at_his_east_line {
            self.ride_his_own_sky = false;
        }
        Some(self.ride_his_own_sky)
    }

    /// WHOSE HANDS THIS RIDE IS IN, asked at the top of every flight tick,
    /// and said back as the answer for the tick: `true` is the player's own
    /// four keys, `false` the level's `[A_RIGHT_WUL]` driving it. THE TWO
    /// LINES ARE THE LEVEL'S OWN CROWNS, one at each end of the ground its
    /// volcano class stands on (`world::level_records::the_lava_bands_two_lines`;
    /// RAN.01 hangs a `KORONA` at x=12 760, 170 px before its first volcano
    /// machine, and another at x=16 100, 165 px past its last — the first is
    /// some 1 690 px west of the arena plate, the second east of that plate
    /// and of the bird it stands on). One
    /// answer for every ride of such a level — a ride the level opened and a
    /// ride the lion's own chain called are placed by the same lines, since
    /// the lines are about the level's ground, not about who boarded.
    ///
    /// FROM THE WEST END THE RIDE IS THE PLAYER'S: the picture has one
    /// thing to look at, this balloon (the user, 2026-12-08: "before
    /// volcanos with lava segment autoscroll level should stop", and "camera
    /// still autoscroll on vulcanos with lava segment", the second of those
    /// refusing a first reading that ended only the VIEW's pace and left the
    /// balloon driven). PAST THE EAST END THE LEVEL DRIVES AGAIN (the same
    /// day's next word: "next auto camera move should back after end of
    /// vulcanos with lava (vulcanos after boss fight)"). CITED, NOT DROPPED
    /// in both directions: the word that ended the drive at the arena
    /// ("since achive stage with volcanos throving lava auto camera move
    /// should be stopped and camera should follow controled baloon") stands
    /// for the band it describes, and `ride_drive` answers its arena half
    /// whatever this says — while the level's bird waits on his plate the
    /// view keeps the picture on the balloon. `[A_RIGHT_WUL]` and its
    /// `T=90` are the level's record and run unchanged for every key the
    /// player holds; what moves is who ASKS them.
    fn whose_hands_his_ride_is_in(&mut self) -> bool {
        // THE ASK BELONGS TO A LEVEL THAT STATES THE BAND at all: a level
        // that places no lava-throwing volcano drives its whole sky, and
        // then nothing here changes what is held. Inside the band the ride
        // is the player's — whether the level opened it or his own chain
        // did, which is the same answer the band has always given.
        let Some(his_own_flight) = self.stands_in_his_levels_lava() else {
            return !self.ride_auto;
        };
        // THE CHANGE, not the state, is what the level says about: the flag
        // holds whose hands the ride is in, so a line is written once, at
        // the crossing.
        let driven_by_the_level = !his_own_flight;
        if driven_by_the_level != self.ride_auto {
            if his_own_flight {
                log::info!(
                    "the crown before the level's own volcanoes stands at x={:.0}: its drive ends here — the \
                     picture stays on this balloon and its four keys are the player's",
                    self.free_flight_from.unwrap_or_default()
                );
            } else {
                log::info!(
                    "the crown past the level's own lava stands at x={:.0}: its drive takes this balloon again — \
                     the view runs at its pace",
                    self.driven_again_from.unwrap_or_default()
                );
            }
        }
        self.ride_auto = driven_by_the_level;
        his_own_flight
    }

    /// `[A_FLY_WUL]` steered: which state the flight's OWN transitions
    /// open for the held keys is read off the flight's record in its own
    /// row order, and the state that opens runs with its `F` (the
    /// records write its magnitude unsigned — `A_UP_WUL F=0,1000` pushes
    /// UP, the direction is the key that opened it) under its per-axis
    /// caps (`T=11,90` is what holds the drift while he climbs). The
    /// flight itself has `G=0,0`: the balloon neither falls nor slows on
    /// its own; the landing word — raised at the level's own ground and bird
    /// under this balloon (`ask_to_be_set_down`), and never at a health
    /// balloon's pop since the word of 2026-12-10 — is the way out of the
    /// sky.
    fn ride_fly(&mut self, records: &BalloonRide, input: &StepInput, terrain: &Terrain, world_width: f32) {
        // The arena's claim on this balloon's x, read once: `(the place it
        // is taken to and set down at, the line it does not cross back
        // over)`. It decides two things below — whether nothing-held is
        // `[A_RIGHT_WUL]`, and where the x ends up.
        let arena = self.arena_claims_his_ride();
        // WHOSE HANDS THE RIDE IS IN, asked at the top of every flight
        // tick: the level's `[A_RIGHT_WUL]` up to the west end of the
        // ground its own lava stands on, this balloon's own player between
        // those two ends, the level's again past its east end. The answer
        // is kept on the ride itself (`ride_auto`), which is what the
        // steering below and `ride_drive` both read.
        self.whose_hands_his_ride_is_in();
        // Short of the place the arena set down at, the ride is still
        // driven there by its own record's forward state; at it, the drive
        // answers `K_FWD` with nothing.
        let driven_to_the_arena = arena.is_some_and(|(begin, _)| self.centre < begin);
        if self.landing_asked {
            log::info!("the popped balloon's word lands him: {}", records.land.state);
            self.ride_steer = None;
            self.ride_bored = None;
            self.ride = Some(Ride::Landing);
            return;
        }
        // THE WAIT OF A PILOT WHO ANSWERS NOTHING, then the keys: while
        // the wait runs they belong to `step_bored_wait`, which knows
        // which of its states honour them (`ride_wait_clock`).
        self.ride_wait_clock(records, input);
        let mut asked: Option<(RideSteer, &StateTimeline)> = None;
        if self.ride_bored.is_none() {
            for (_, _, cond) in records.fly.transitions.iter() {
                let held = match cond.as_str() {
                    "K_UP" => input.up,
                    "K_DOWN" => input.down,
                    // THE BALLOON STEERS ALL FOUR WAYS (the user,
                    // 2026-12-07: "change make possible to move baloon in
                    // all direction during camera move … camera should move
                    // forward in own pace and meantime should be possible
                    // move baloon independly"). CITED, NOT DROPPED: this
                    // stage's first law closed these two gates — "balloon
                    // should go forward without pressing button, only
                    // possible is controlling up and down" (2026-12-07) —
                    // and the forward half of that still holds, unchanged:
                    // nothing held IS `[A_RIGHT_WUL]`, below. What moved is
                    // who carries the forward pace: it is the VIEW that runs
                    // at the ride record's own pace now
                    // (`follow::FollowCam::set_levels_drive`), so the ride's
                    // own horizontal keys are the player's again.
                    "K_FWD" => input.push > 0,
                    "K_BKWD" => input.push < 0,
                    _ => false,
                };
                if held {
                    asked = records.steer_for_word(cond);
                    if asked.is_some() {
                        break;
                    }
                }
            }
        }
        // While the wait runs, `asked` stays none: the keys were answered
        // by `step_bored_wait` above, and the flight below is flown with
        // nothing held — a ride the level drives keeps its drive, and a
        // ride the player holds nothing for keeps its standstill clamp.
        let (which, state) = match asked {
            Some((which, state)) => {
                self.ride_steer = Some(which);
                (Some(which), state)
            }
            // Nothing held on a driven ride IS `[A_RIGHT_WUL]`: the
            // engine asks the state the record reserves for `K_FWD`, so
            // the art, the `F=1000,0` and the cap all stay the
            // record's — only the raiser of the word is the engine
            // (`open_ride_in_air`, the user 2026-12-07: "balloon should
            // go forward without pressing button"). The arena is the one
            // place that word is bounded: the engine raises it only until
            // the balloon has reached the beginning of the ground the
            // level's own bird waits on, and not past it (see the hold
            // below and `ride_drive`).
            None if self.ride_auto && (!arena.is_some() || driven_to_the_arena) => {
                self.ride_steer = Some(RideSteer::Right);
                (Some(RideSteer::Right), &records.steer_right)
            }
            None => {
                self.ride_steer = None;
                (None, &records.fly)
            }
        };
        let (accel, cap, gravity) =
            state.physics.as_ref().map_or(([0.0; 2], [0.0; 2], [0.0; 2]), |ph| (ph.accel, ph.cap, ph.gravity));
        let push = accel[0].abs().max(accel[1].abs());
        let (mut push_x, push_y) = match which {
            Some(RideSteer::Up) => (0.0, -push),
            Some(RideSteer::Down) => (0.0, push),
            Some(RideSteer::Left) => (-push, 0.0),
            Some(RideSteer::Right) => (push, 0.0),
            None => (0.0, 0.0),
        };
        let (mut cap_x, mut cap_y) = self.caps_his_own_keys_ask(which, input, cap);
        // THE DRIVE IS KEPT IN TWO CASES AND ONLY TWO: the level's own sky,
        // where nothing the player asked of x answers it, and a ride the
        // ARENA is still bringing to the beginning of the ground its own
        // bird waits on — that one is what lands him at the place the level
        // stood its crown on, and it is the level's drive, not the balloon's
        // own drift, that carries him there (the twentieth and thirteenth
        // words, 2026-12-07/08; `hold_his_ride_at_the_arena` pins the balloon
        // at that beginning). At the beginning there is no drive to keep —
        // the hold below pins the balloon there, and a body the level holds
        // has no drive in it (the code above already answers `K_FWD` with
        // nothing; this is the same answer, not a second one). A ride in the
        // player's own hands between the ends of the level's lava band keeps
        // nothing of it.
        let driven_now = (arena.is_none() && self.ride_auto) || (arena.is_some() && driven_to_the_arena);
        if driven_now && !matches!(which, Some(RideSteer::Right) | Some(RideSteer::Left)) {
            // A driven climb or dive keeps its drive: the vertical
            // state's own `T` caps the rise, and the forward line stays
            // `[A_RIGHT_WUL]`'s `F` under its own `T` — the numbers are
            // the records' to the digit. CITED, NOT DROPPED: this is
            // where "the player has one axis, the level keeps the other"
            // lived (2026-12-07, the same word that opened the ride);
            // the level keeps its axis now, and it is the VIEW that
            // carries the pace (`follow::FollowCam::set_levels_drive`),
            // so a
            // player who takes the horizontal key takes it for real and
            // is not answered by the drive pushing back.
            if let Some(ph) = records.steer_right.physics.as_ref().copied() {
                push_x = ph.accel[0] + ph.gravity[0];
                cap_x = cap_x.max(ph.cap[0].abs());
            }
        }
        // NOTHING HELD IN A SKY THE LEVEL IS NOT DRIVING STANDS THE BALLOON.
        // His flight state carries `cap=(90,90)` under `F=(0,0)` and `G=0,0`
        // — the record's letter for a ride no key asks: no thrust, no fall,
        // and whatever forward speed it already had kept. So a ride the level
        // had been driving sailed on at the level's own 90 px/s after its
        // drive ended at the lava band, and the view that follows the balloon
        // ran at that pace with nothing touched at the controls: the picture
        // changed not at all at the line. The word at that picture outranks
        // the letter here (2026-12-08: "still camera auto scrolling after
        // reach vulcanos with lava", said after that drive was ended there) —
        // a ride the player holds nothing for, in a sky the level is not
        // driving and no arena is bringing, stands in the sky, and only his
        // own keys start it again. CITED, NOT DROPPED: `G=0,0` keeps the ride
        // the level drives, and keeps this balloon's vertical axis — no key
        // asked, no fall and no sink, the record's and untouched; what this
        // takes is the FORWARD drift of a ride that is the player's own, the
        // one thing in that sky that can move the picture. The record's cap
        // stays the cap of every state it is written for: a held key, a
        // driven ride, an arena's bringing — this is a clamp of 0 on the one
        // case above, asked at the same place the drive is answered.
        // AND THE SAME LAW AXIS BY AXIS (the user, 2026-12-09: "i meaning
        // when i stop pressing key baloon moves up and down after press"):
        // one press is not a held key, and a ride the player has let go of
        // stands on the axis he let go of — so the clamp is asked of each
        // axis by that axis's own keys, not of the whole ride by the state
        // one of them opened. A held forward key leaving a vertical speed
        // behind is the same hole as a held UP leaving a forward one, and it
        // is the same one-line answer.
        if !self.ride_auto && arena.is_none() {
            if input.push == 0 {
                cap_x = 0.0;
            }
            if !input.up && !input.down {
                cap_y = 0.0;
            }
        }
        self.speed_across = (-cap_x).max(self.speed_across + (push_x + gravity[0]) * PHYS_DT).min(cap_x);
        self.speed_down = (-cap_y).max(self.speed_down + (push_y + gravity[1]) * PHYS_DT).min(cap_y);
        self.centre = (self.centre + self.speed_across * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        self.foot_line += self.speed_down * PHYS_DT;
        self.hold_his_ride_under_the_sky();
        self.hold_his_ride_on_his_levels_ground(terrain);
    }

    /// The clock the flight's own `A_FLY_WUL(1)=AC_TIME` edge runs by,
    /// advanced one tick (the word of 2026-12-11: "uj06 animation should
    /// show up when lion is not pressing keys for a while"). Counted at
    /// the controls, not by what moves the picture: a pilot who answers
    /// nothing for `RIDE_IDLE_WAIT_SECONDS` opens the wait even on a ride
    /// the LEVEL drives — what the edge asks is whether the PLAYER
    /// answers. While a wait runs its ticks belong to `step_bored_wait`;
    /// `ride_fly` then flies the body exactly as a flight with no key
    /// held, and a ride the level drives keeps its drive.
    fn ride_wait_clock(&mut self, records: &BalloonRide, input: &StepInput) {
        if self.ride_bored.is_some() {
            self.step_bored_wait(records, input);
        } else if asked_to_go(input) {
            self.ride_idle_for = 0.0;
        } else {
            self.ride_idle_for += PHYS_DT;
            if self.ride_idle_for >= RIDE_IDLE_WAIT_SECONDS
                && let Some(bored) = records.bored.as_ref()
            {
                self.start_bored_wait(bored);
            }
        }
    }

    /// Open the flight's own wait: `[A_BORING]`, its rows, once. Said
    /// out loud at `info` because a wait that starts with nobody seeing
    /// it is indistinguishable from one that never was — and the accept
    /// anchors read these lines.
    fn start_bored_wait(&mut self, bored: &BoredWait) {
        self.ride_bored_shown += 1;
        self.ride_bored = Some(Bored::Entering { left: rows::row_clock_ticks(&bored.entry).max(1) });
        self.ride_steer = None;
        log::info!(
            "the ride has answered no key for {:.0} s: his own wait opens on {}",
            RIDE_IDLE_WAIT_SECONDS,
            bored.entry.state
        );
    }

    /// Walk the wait one physics tick: rows counted at their own
    /// milliseconds, the hand-offs raised where the record puts them,
    /// and the player's key honoured exactly where the state writes an
    /// edge for it. THE WAIT ENDS WHEN THE PLAYER ASKS — the
    /// playability law the Walkman's `[A_BORRING]` already states for its
    /// `|K_ANY` — and this level's chain says where that word is written
    /// and where it is not: `[A_BORING1]` and `[A_BOR_HUS]` answer
    /// `|K_ANY`, `[A_BORING2]` answers the four direction words with the
    /// ride states they name, and `[A_BOR_1]` writes no key at all, so
    /// its four and a half seconds are not interruptible and the record
    /// is cited saying so. `[A_BOR_HUS]` writes its way on to
    /// `[A_BOR_END]` on `|K_ANY` and on no other word, and it writes no
    /// length after its rows: held forever at its last frame it would
    /// trap the pilot in a pose the level gave no end to, so its rows
    /// running out raises that same edge — the `AC_TIME` reading this
    /// engine keeps everywhere (§Row grammar: a state's own clock),
    /// cited at the edge rather than dropped.
    ///
    /// The two branch words the entry writes — `A_BORING1(1)=K_GEN1`,
    /// `A_BORING2(1)=K_GEN2` — name no raiser, so raising them is the
    /// engine's: it alternates. Both waits are the record's, neither is
    /// its favourite, and a fixed order is no coin at all — it also keeps
    /// one `--script` run identical to itself, which the first number
    /// drawn by chance would not. The first wait a ride opens is the
    /// `K_GEN2` one, `[A_BORING2]` on `uj06`: it is the animation the
    /// word of 2026-12-11 asked for, and it ends by its own rows, so a
    /// player who does nothing sees it and gets the balloon back.
    fn step_bored_wait(&mut self, records: &BalloonRide, input: &StepInput) {
        let Some(bored) = records.bored.as_ref() else {
            self.ride_bored = None;
            return;
        };
        let Some(phase) = self.ride_bored else {
            return;
        };
        let current = match phase {
            Bored::Entering { .. } => &bored.entry,
            Bored::Waiting { branch, at, .. } => &bored.branches[branch][at],
        };
        // A key, at the state that is running: its OWN edges decide.
        if asked_to_go(input) {
            // A direction word named by this state leads to the ride
            // state it names: end the wait and the flight's own scan,
            // still this tick, opens that very state with that very key.
            let rides_key = (input.push > 0 && current.transitions.iter().any(|(_, _, c)| c == "K_FWD"))
                || (input.push < 0 && current.transitions.iter().any(|(_, _, c)| c == "K_BKWD"))
                || (input.up && current.transitions.iter().any(|(_, _, c)| c == "K_UP"))
                || (input.down && current.transitions.iter().any(|(_, _, c)| c == "K_DOWN"));
            if rides_key {
                self.end_bored_wait(&format!("his {} opens the ride state its record names", current.state));
                return;
            }
            // `|K_ANY`: the walkman's reading, any key this engine has.
            if let Some((to, _, _)) = current.transitions.iter().find(|(_, _, c)| c == "|K_ANY") {
                if to == &records.fly.state {
                    self.end_bored_wait(&format!("{} ends at any key", current.state));
                    return;
                }
                // The edge leads on inside the wait — `[A_BOR_HUS]` to
                // its `[A_BOR_END]`. Follow it now.
                if let Bored::Waiting { branch, .. } = phase
                    && let Some(at) = bored.branches[branch].iter().position(|s| &s.state == to)
                {
                    self.ride_bored = Some(Bored::Waiting {
                        branch,
                        at,
                        left: rows::row_clock_ticks(&bored.branches[branch][at]).max(1),
                    });
                    log::info!("any key hands his wait on: {}", to);
                    return;
                }
            }
            // This state writes no word for any key — `[A_BOR_1]` is the
            // one of this set. It runs on; the record says so.
        }
        match phase {
            Bored::Entering { left } => {
                if left > 1 {
                    self.ride_bored = Some(Bored::Entering { left: left - 1 });
                    return;
                }
                let branch = if self.ride_bored_shown % 2 == 1 { 1 } else { 0 };
                let head = &bored.branches[branch][0];
                self.ride_bored = Some(Bored::Waiting { branch, at: 0, left: rows::row_clock_ticks(head).max(1) });
                log::info!("his wait goes on: {}", head.state);
            }
            Bored::Waiting { branch, at, left } => {
                if left > 1 {
                    self.ride_bored = Some(Bored::Waiting { branch, at, left: left - 1 });
                    return;
                }
                let next = bored.branches[branch].get(at + 1);
                match next {
                    Some(next) => {
                        self.ride_bored =
                            Some(Bored::Waiting { branch, at: at + 1, left: rows::row_clock_ticks(next).max(1) });
                        log::info!("his wait hands on: {}", next.state);
                    }
                    None => {
                        self.end_bored_wait(&format!("{}.{} runs its rows out", current.state, "(1)=AC_BREAK_NEXT"))
                    }
                }
            }
        }
    }

    /// Back to the flight, with the wait's clock starting again. Said
    /// out loud, like its start: the pair of lines is what the anchors
    /// and the ear have to go on.
    fn end_bored_wait(&mut self, why: &str) {
        if self.ride_bored.take().is_some() {
            self.ride_idle_for = 0.0;
            self.ride_steer = None;
            log::info!("the wait ends: {why}");
        }
    }

    /// THE SKY HAS A FLOOR AS WELL AS ITS CEILING (the user, 2026-12-10:
    /// "it is possible to fly below map"). Measured on the shipped level
    /// before this word, with the probe
    /// `lion::tests::the_floor_under_a_ride_and_the_distance_a_held_down_
    /// key_gives_it`: a held DOWN key carried the balloon from its own
    /// line at y=210 to y=1 094 in ten seconds — through the bottom of the
    /// picture the level frames (y=400) at 2.2 s, and through the level's
    /// own ground (which stands at y=339…399 under every sampled column of
    /// this level but one) as if that ground were paint, until the level's
    /// own death line at y=900 answered it. THE FLOOR IS THE LEVEL'S, not
    /// a number of this engine's: it is the SURFACE OF ITS OWN COLUMN —
    /// the same `surface_below` query `Ride::Landing` and
    /// `[A_START_LAD1]`'s descent already ask, made from the top of the
    /// sky the ride is let into, so it answers the HIGHEST ground of that
    /// column and the balloon never flies inside a hill — AND the
    /// FRAME'S OWN BOTTOM (`world_size.h`, carried by the terrain built
    /// from it) less the bird-free edge band `creatures::FLOCK_EDGE_
    /// BUFFER_PX`: the
    /// exact sky every drawn flight line of this level is already clamped
    /// inside (`Creature::band_for_line`, the user's own "there should be
    /// some buffer on bottom and on top of level without birds 40px"). The
    /// second line is not decoration: this level's ground runs out for a
    /// few dozen px near x=4 530, where its plates step down, and a ride
    /// over a gap has no surface to stand on — the frame is what keeps it
    /// in the picture. Asked of the flight only: the descent, the set-down
    /// and the mooring keep their own lines, the arena's mooring at y=210
    /// above this level's ground at y=339 exactly as §THE ARENA IS THE
    /// PLATE THE LEVEL LAID UNDER HIS STONE states. CITED, NOT DROPPED:
    /// this clamps the rider's LINE, not the whole balloon — the birds are
    /// clamped whole-body and this body is not, because the level itself
    /// places its balloon with its ladder drawn down through the ground it
    /// moors it over, so art past the frame's bottom is the level's own
    /// picture and what must not leave the frame is the body the player
    /// steers. And every state keeps its own `F`/`T`: this is a clamp at
    /// the level's surface, not a slower descent.
    fn hold_his_ride_on_his_levels_ground(&mut self, terrain: &Terrain) {
        let mut floor = terrain.world_bottom() - self.props.flock_edge_buffer_px;
        if let Some((_, under)) = terrain.surface_below(self.centre, self.props.flock_edge_buffer_px, f32::MAX) {
            floor = floor.min(under);
        }
        if self.foot_line > floor {
            self.foot_line = floor;
            self.speed_down = self.speed_down.min(0.0);
        }
    }

    /// THE CAPS HIS OWN KEYS ASK FOR, on both axes. A HELD forward key is
    /// worth more than the drive: the record's own `T=90` caps the state —
    /// the drive's pace and the view's pace both stay that — and only a key
    /// the PLAYER holds rises above it, because otherwise pressing the key
    /// that opens the state the engine already runs for free is worth 0 px
    /// on screen (the user, 2026-12-08: "when i trying press button to move
    /// forward ballon not run forward, it is only 'pushed' by moving edge of
    /// screen"). THE SAME ASK ON THE OTHER AXIS (the twenty-seventh word,
    /// the same day: "should be possible to faster move up and down"): the
    /// steer states run `F=(0,1000)` under `T=(·,90)`, which reaches its cap
    /// in a tenth of a second, so the only thing a held Up or Down key owned
    /// was that 90 px/s wall. This engine's answer is its own forward law,
    /// mirrored — a key the PLAYER holds rises above its state's cap by the
    /// named `RIDE_VERTICAL_BOOST_PX`. CITED, NOT DROPPED: `T=90` stays the
    /// cap of the STATES themselves — a driven climb, a dive, anything the
    /// level asks of them — and an unheld ride keeps it; only the held key
    /// pays for more, and the pin
    /// `the_rides_keys_answer_with_the_records_own_thrust_and_caps` asks
    /// those numbers with both properties at 0.
    fn caps_his_own_keys_ask(&self, which: Option<RideSteer>, input: &StepInput, cap: [f32; 2]) -> (f32, f32) {
        let (mut cap_x, mut cap_y) = (cap[0].abs(), cap[1].abs());
        if matches!(which, Some(RideSteer::Right)) && input.push > 0 {
            cap_x += self.props.ride_forward_boost_px;
        }
        if matches!(which, Some(RideSteer::Up | RideSteer::Down)) {
            cap_y += self.props.ride_vertical_boost_px;
        }
        (cap_x, cap_y)
    }

    /// THE ROOF IS THE LEVEL'S OWN (`ran.suf` = `20,100,28800`, the
    /// RAN.01 census answer 5): the ride's top edge asks the BODY
    /// BAND against the ceiling line, as `wall_ahead` asks the band
    /// against a side wall. The side faces are the world's own; the
    /// interior walls are not asked here — the answer's roof is the
    /// one the level wrote for the air, and the ground below is the
    /// one the landing asks for.
    /// AND THE SKY HAS THIS ENGINE'S OWN CEILING (the twenty-eighth
    /// word, 2026-12-08: "mayby it is possible to fly higher and
    /// extend up spawn area of birds?"). The height is not invented:
    /// it is the sky the level already frames for its own birds — the
    /// whole picture less the bird-free edge band
    /// (`self.props.flock_edge_buffer_px`,
    /// the same band `Creature::band_for_line` clamps every drawn
    /// flight line into since the twentieth word, and for the same
    /// reason: the level frames a whole body). The flock's spawn area
    /// always reached this sky; only the rider could not, because a
    /// painted line held him below it. CITED, NOT DROPPED: RAN.01's
    /// `ran.suf` writes `20,100,28800`, a ceiling at y=100 — 60 px
    /// below that edge. It stays as paint, and it stays in the records
    /// the ride is handed; what this word refuses is a level's line
    /// holding the rider below the sky his own stream of birds flies,
    /// so the line is asked at no lower than the edge. A line ABOVE
    /// the edge is moot rather than respected — nothing this game
    /// frames, no bird and no rider, flies outside the band.
    fn hold_his_ride_under_the_sky(&mut self) {
        let sky_top = self.props.flock_edge_buffer_px;
        for (left, right, top) in self.ride_roof.clone() {
            let top = top.min(sky_top);
            if self.centre > left && self.centre < right && self.foot_line - BODY_TOP < top {
                self.foot_line = top + BODY_TOP;
                self.speed_down = self.speed_down.max(0.0);
            }
        }
        if self.foot_line - BODY_TOP < sky_top {
            self.foot_line = sky_top + BODY_TOP;
            self.speed_down = self.speed_down.max(0.0);
        }
    }

    /// THE ARENA TAKES THE RIDE TO THE BEGINNING OF ITS OWN GROUND AND
    /// KEEPS HIM THERE. Not a wall asked of his body: the arena's
    /// beginning is a place the level authored, and what it asks is where
    /// the lion is let out. A ride the LEVEL drove is carried there by its
    /// own forward state (`A_RIGHT_WUL`, in `ride_fly`), held at it when
    /// it arrives, and never let back past the ground the arena stands on
    /// — one line for "with no possibility of go back" and "should at
    /// begining of platfrom" (the user, 2026-12-08), because both name
    /// the same place. Asked of EVERY phase of the ride, the descent and
    /// the set-down included: `[A_RIGHT_WUL]`'s own `T=90` is still in
    /// `speed_across` when `[A_START_LAD1]` begins, and a body carried
    /// down at 90 px/s walks 178 px forward before it touches the ground —
    /// which is the lion coming out in the middle of the platform, not at
    /// its beginning. CITED, NOT DROPPED: his flight's states still move
    /// him on every axis the keys open and with their own `F`/`T`; the
    /// claim is on the x the arena owns, nothing else, and the descent
    /// stays `[A_START_LAD1]`'s own force (`ask_to_be_set_down`, then
    /// `ride_land`). A ride the lion called at a turned crown is not
    /// claimed: the arena's claim is on the ride the LEVEL opened into it —
    /// asked of that, not of who is driving it, because the level may have
    /// handed its own ride to the player on the way (`free_flight_from`,
    /// `ride_fly`) and the ground it belongs to does not change.
    fn hold_his_ride_at_the_arena(&mut self) {
        let (Some((begin, west)), true) = (self.arena_claims_his_ride(), self.ride_of_the_level) else {
            return;
        };
        if self.centre > begin {
            self.centre = begin;
            self.speed_across = 0.0;
        } else if self.centre < west {
            self.centre = west;
            self.speed_across = 0.0;
        }
    }

    /// The line this arena moors its own balloon at, when it moors one
    /// over its own plate AND this is the ride the LEVEL opened into that
    /// sky — the same pairing `hold_his_ride_at_the_arena` asks before it
    /// claims his place. A balloon the lion called at a turned crown
    /// answers nothing here: the chain it ends is the popped one's, on the
    /// ground it was called at.
    fn levels_moor_line(&self) -> Option<f32> {
        self.ride_of_the_level.then(|| self.arena.and_then(|arena| arena.moor_line)).flatten()
    }

    /// THE LINE THE LEVEL'S OWN BALLOON STANDS AT, whichever chain brought
    /// him to it. Where `levels_moor_line` asks which ride the level
    /// opened into its sky — the set-down's question, the fortieth word's
    /// flag — this asks only whether this level moors a balloon over the
    /// plate it fights its bird on, because a moored balloon is moored:
    /// the forty-second word (2026-12-09) asks him to BOARD the balloon
    /// that stands in the air, after his stage is over
    /// ("…baloon not parked in air during animation"), and the level states
    /// that air by the same `BAL` placement — `Arena::moor_line`, its own
    /// `y`. A level that moors nothing over its plate answers nothing, and
    /// the boarding keeps the picture box's foot exactly as it always did.
    fn balloon_mooring_line(&self) -> Option<f32> {
        self.arena.and_then(|arena| arena.moor_line)
    }

    /// THE PLACE HIS LEVEL MOORS THE BALLOON HIS OWN CHAIN WALKS TO —
    /// the `lions_own` placement's own anchor point, taken from the ride's
    /// records when the chain opens (`BalloonRide::moor`; the arena answers
    /// the same placement as `moor_line`). The arena
    /// answers it only while the level's bird holds his stage, because that
    /// is what an arena is; and his chain walks back to that balloon AFTER
    /// the stage, where the arena says nothing at all. Measured at RAN.01
    /// (the forty-third word, 2026-12-09): the boarding chain ran its 46 rows
    /// with no mooring told, and its last word stood him at the foot of the
    /// picture — y=314, 104 px below the line the same rows had just drawn
    /// his balloon at — "baloon with lion when controls back is on the
    /// ground, not in place where animation was finished".
    pub(crate) fn his_balloons_moor(&self) -> Option<(f32, f32)> {
        self.ride_moor
    }

    /// THE SAME CLAIM, ON THE LINE: when this arena moors its own balloon
    /// over its own plate (`Arena::moor_line`), the ride is brought to
    /// that line. LIFTING ONLY: bringing a descent down to the line is
    /// `[A_START_LAD1]`'s own `G=0,200` under its own `T=90,90`, which is
    /// the state the record wrote for exactly that (`ride_land`); this
    /// only ever raises a ride that came to its arena BELOW the line its
    /// own level stands its balloon at, and does it at that same stated
    /// pace — `[A_FLY_WUL]` and `[A_START_LAD1]` write the same `T=90,90`,
    /// read from the record, never a number this engine keeps. A level
    /// that moors nothing lifts nothing.
    ///
    /// WHY THE RIDE IS HELD AND NOT SETTLED (the user, 2026-12-09:
    /// "baloon should stay in air"): the level's own balloon picture at
    /// this plate is that placement, and his ride's set-down art is the
    /// same 62×206 sheet at the same anchor row — the engine hides the
    /// placement while he rides and hands it back at the end of his chain
    /// (`lib::answer_the_mounts_picture`), so one line for both, or the
    /// balloon visibly moves at the hand-back. Holding it is also what the
    /// record's own set-down asks: `[A_LADOW]` writes `F=0,0 G=0,0`, no
    /// motion at all, and its frames carry the ladder down by themselves
    /// (`Ride::GettingOff`).
    fn hold_his_ride_at_the_mooring(&mut self, records: &BalloonRide) {
        let Some(line) = self.levels_moor_line() else { return };
        if self.foot_line <= line {
            return;
        }
        let pace = records.fly.physics.as_ref().map_or(0.0, |ph| ph.cap[1].max(0.0));
        let step = pace * PHYS_DT;
        self.foot_line = if self.foot_line - line <= step { line } else { self.foot_line - step };
        self.speed_down = 0.0;
    }

    /// Whether the ride is standing at its level's mooring this tick —
    /// the answer that ends `[A_START_LAD1]` where a mooring is told, in
    /// place of the ground (`ride_land`). Exact, because `ride_land`
    /// meets the line exactly.
    fn at_his_levels_mooring(&self) -> bool {
        self.levels_moor_line().is_some_and(|line| (self.foot_line - line).abs() < 0.001)
    }

    /// THE CHAIN ENDS WITH HIM STANDING: `[A_LADOW]`'s last row draws him
    /// at the foot of his own ladder, so the body goes to the level's
    /// ground the ladder is reaching — the plate `ran.blk` lays at y=339.
    /// How far the ladder reaches is the level's own answer when one is
    /// told (`Arena::ground_line`); with no arena, it is the same reach
    /// that ends a ride at level ground anywhere else in this game
    /// (`props.ride_ground_reach_px`). The stand's own `[A_STAY]` writes
    /// `G=0,0`, no falling in it, so this is the one place the descent can
    /// be finished: a body left at the mooring would stand there in the
    /// air for the rest of the level. A body the ground already holds is
    /// left exactly where it is, and a body over no ground at all is left
    /// to fall the way the stand itself falls.
    fn stand_at_the_ground_his_ladder_feet_reach(&mut self, terrain: &Terrain) {
        if self.grounding.is_some() {
            return;
        }
        let down_to = self.arena.map_or(self.foot_line + self.props.ride_ground_reach_px, |arena| arena.ground_line);
        let Some((surface, line)) = terrain.surface_below(self.centre, self.foot_line - 0.01, down_to) else {
            return;
        };
        self.foot_line = line;
        self.speed_down = 0.0;
        self.grounding = Some(surface);
    }

    /// `[A_START_LAD1]`: `G=0,200` under its own cap, and its
    /// `(1)=K_GEN2` row asks the landing word again — the ask must
    /// still stand when the descent ends. The word goes at
    /// `[A_LADOW]`, which ends `unlock,ldir`: he is down and out.
    ///
    /// WHERE THE DESCENT ENDS IS WHERE HIS LEVEL MOORS THAT BALLOON (the
    /// user, 2026-12-09, at RAN.01's boss: "currently baloon first land
    /// on groud and when lion throw ladder baloon rises, baloon should
    /// stay in air and ladder should reach ground"). Measured before this
    /// law: the chain let `[A_START_LAD1]` carry the body to the plate at
    /// y=339, and `[A_LADOW]`'s frames are drawn at the body's anchor, so
    /// the balloon's own art stood ON the rock — its ladder rows drawn
    /// under the ground — and at the last row the level's OWN moored
    /// balloon (`BAL_RAN` at (14 520,210), which `lib::answer_the_mounts_-
    /// picture` has been hiding since he boarded) came back 129 px higher:
    /// the balloon landing, then rising, exactly as the word says. So the
    /// descent ends at `Arena::moor_line`, the line that placement states,
    /// and the set-down runs there: `[A_LADOW]`'s frames keep their anchor
    /// at row 105 while their height grows from 107 to 206 — the record's
    /// own picture is the ladder going down to the level's ground and the
    /// lion coming down it, the balloon never moving. CITED, NOT DROPPED:
    /// `G=0,200` still brings him down, its `T=90,90` still caps that
    /// descent, and `(1)=K_GEN2` still re-asks the word; a set-down with
    /// no mooring told — a balloon that popped anywhere else in the level,
    /// a level that moors nothing at its arena — ends at the ground as it
    /// always did, which is what the chain's own test pins. The level's
    /// own moored art reaches y=312 and its `ran.blk` plate stands at
    /// y=339, 27 px below its ladder's foot: that gap is the level's own
    /// drawing, and this engine keeps the level's line for the balloon and
    /// the level's ground for the body (`stand_at_the_ground_his_ladder_-
    /// feet_reach`), which is the reading that leaves neither of them in
    /// the wrong place.
    fn ride_land(&mut self, records: &BalloonRide, input: &StepInput, terrain: &Terrain, world_width: f32) {
        let (push, cap_x, cap_y) = records
            .land
            .physics
            .as_ref()
            .map_or((0.0, 0.0, 0.0), |ph| (ph.gravity[1].max(0.0), ph.cap[0].max(0.0), ph.cap[1].max(0.0)));
        self.speed_down = (self.speed_down + push * PHYS_DT).min(cap_y);
        self.speed_across = (-cap_x).max(self.speed_across).min(cap_x);
        let above = self.levels_moor_line().is_some_and(|line| self.foot_line < line);
        self.step_move(terrain, world_width);
        if let Some(line) = self.levels_moor_line() {
            if above && self.foot_line >= line {
                // THE LINE IS MET, NEVER PASSED: `[A_START_LAD1]`'s own
                // descent crossed it on this tick, so it is met exactly —
                // which is what answers the state here (`at_his_levels_
                // mooring`), in place of the ground.
                self.foot_line = line;
                self.speed_down = 0.0;
            } else {
                // …and a ride that came to its arena BELOW its level's
                // balloon is raised to its mooring at the ride's own pace
                // before the ladder is asked to go down.
                self.hold_his_ride_at_the_mooring(records);
            }
        }
        let moored = self.at_his_levels_mooring();
        // WHERE A MOORING IS TOLD, THE MOORING IS THE ANSWER — a ride that
        // was flown down onto its own deck is lifted back to it
        // (`hold_his_ride_at_the_mooring`) before its ladder is asked to go
        // down, so the balloon is never set on the rock at the plate its own
        // level stands it at. Everywhere else the ground answers, as it
        // always did.
        let answered = if self.levels_moor_line().is_some() { moored } else { self.grounded() };
        if answered && self.landing_asked {
            self.landing_asked = false;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            log::info!(
                "{}: {}",
                if moored {
                    "the level's own balloon stands over this plate: the ride is set down AT its mooring and its ladder goes down to the ground"
                } else {
                    "the ground answers and he steps out"
                },
                records.set_down.state
            );
            // ITS ROWS AT THE CLOCK EVERY OTHER AUTHORED STATE HERE RUNS
            // AT. `[A_LADOW]` writes 46 rows of 400 ms — 18.4 s at the
            // face value — and this engine runs them at `TIME_FEED_SCALE`,
            // the ÷4 the `.MOV` row grammar is written at (rows.rs §the
            // two feeds), the same reading `look_tempo` gives the look
            // gestures after the same complaint about the same feel. CITED,
            // NOT DROPPED: every row still runs, in order, once; the state
            // and its art still end on the same tick. The word is the
            // forty-first (2026-12-09): "at begining of boss fight
            // animation of lion that leaving baloon jest to slow".
            self.ride = Some(Ride::GettingOff {
                left: rows::state_ticks(&records.set_down, rows::TIME_FEED_SCALE).max(1),
                held: keys_verb(input),
            });
        }
    }

    /// THE ARENA HOLDS HIS WALK TO ITS TWO ENDS WHILE HIS STAGE RUNS
    /// (the thirtieth word, 2026-12-08: "movement area left and right
    /// should be limited during boss fight"). The arena's own law already
    /// says its limits are the two ends of the plate the level drew —
    /// the sixteenth word took the level's inner faces out and named
    /// exactly these ends instead, in the same words ("only limiting
    /// moving area"); the balloon has answered its claim since the
    /// thirteenth. What was missing was the lion's body on foot: while
    /// the stage waits or runs and his feet are on that plate, the ends
    /// answer his walk as standing faces answer any other — a body's
    /// half inside each end, speed to zero at the line, no pose asked
    /// (these are not the level's wall records; no `AC_BLOK` stands
    /// here). When the stage ends the arena is not told any more and
    /// the level's ground runs its own life again. A walk that meets one
    /// of these lines is at the line, exactly as a walk that meets a
    /// standing wall is at its face — never a refusal of the move.
    fn held_to_his_arena(&mut self) {
        if let Some(arena) = self.arena.filter(|arena| arena.under_him) {
            let (west, east) = (arena.west + BODY_HALF, arena.east - BODY_HALF);
            if self.centre < west || self.centre > east {
                self.centre = self.centre.clamp(west, east);
                self.speed_across = 0.0;
            }
        }
    }

    /// Horizontal move, then surface follow or fall.
    fn step_move(&mut self, terrain: &Terrain, world_width: f32) {
        let prev_foot_line = self.foot_line;
        let next_centre = (self.centre + self.speed_across * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        // A standing wall stops the body at its face instead of letting it
        // through. Every wall here is the level's own: the records of the
        // file its `blokady=` entry names (ZARIA.01: the world's faces,
        // one wall inside the third waterfall's column, three at the
        // cliff top behind the boulders). The original asks them the same
        // way every step, of every mover's box, and moves the body out to
        // the face of the first one that answers — flush at `x -/+ 1`,
        // never a refusal of a 1 px move — then raises `AC_BLOK`, which
        // the lion's `A_WALK` answers with `A_ZABLOK(x)`: walk against it,
        // no force, until a key turns him or the ground goes. Stopping at
        // the face is that same settled end state; the walk-in-place pose
        // of `A_ZABLOK` is not implemented yet. (The original's box is the
        // frame being DRAWN; this engine asks its own body band, which is
        // what its ground and its sprite use.)
        match terrain.wall_ahead(self.centre, next_centre, BODY_HALF, self.foot_line - BODY_TOP, self.foot_line) {
            Some(wx) if next_centre > self.centre => {
                self.centre = wx - BODY_HALF;
                self.speed_across = 0.0;
                self.met_a_wall(wx);
            }
            Some(wx) => {
                self.centre = wx + BODY_HALF;
                self.speed_across = 0.0;
                self.met_a_wall(wx);
            }
            None => {
                self.centre = next_centre;
                self.walled_at = NO_WALL;
            }
        }
        self.held_to_his_arena();

        if self.grounding.is_some() {
            match terrain.support(self.centre, prev_foot_line, self.props.step_tol) {
                // Slope follow / small steps: snap the feet onto the
                // surface within tolerance and stay grounded.
                Some((surface, surface_line)) => {
                    self.grounding = Some(surface);
                    self.foot_line = surface_line;
                    self.speed_down = 0.0;
                    self.in_jump = false;
                }
                // Walked off a ledge: coyote time now owns the grace.
                None => self.grounding = None,
            }
        }

        // Vertical integration with a swept one-way landing: a segment is
        // hit if it lies between the previous and new feet position. The
        // band starts a hair above the feet so a body resting exactly on
        // a surface (or sinking onto it by an epsilon) still lands.
        if !self.grounded() {
            self.foot_line += self.speed_down * PHYS_DT;
            if self.speed_down > 0.0
                && let Some((surface, surface_line)) =
                    terrain.surface_below(self.centre, prev_foot_line - 0.01, self.foot_line)
            {
                self.foot_line = surface_line;
                self.speed_down = 0.0;
                self.grounding = Some(surface);
                self.launched = false;
                self.launch_vx = 0.0;
                self.in_jump = false;
            }
        }
    }

    /// Into the water. The lion's own states carry this, not the
    /// level: seven of them (`A_WALK`, `A_JUMP`, `A_JUMP_S`,
    /// `A_PRE_JUMP`, `A_FALL_DOWN`, `A_TURN`, `A_DRAP`) all declare
    /// `A_WPAD(1)=AC_ONAIR,AC_DRECT` — the ground query FAILING and
    /// the body inside the level's `DRECT` — and the reference build's
    /// reading of that raiser adds the second half of the gate,
    /// `[asker+0xc6] > 0`: moving DOWN. In ZARIA.01 the pool is roofed
    /// by its own bank shelf and floored by the stones the lion hops
    /// across, so what puts a body through that test at the authored
    /// box is a HOP THAT MISSES a stone — near side x 985..1114, past
    /// the stones x 1184..1340. The caller also offers the columns of
    /// the falls that still run (see `Water::extra`), which is what
    /// puts the same test at the top of them. The water itself never
    /// does anything.
    fn step_dive(&mut self) {
        if let Some(water) = self.water {
            // The level's box keeps its states' gate: the ground query
            // failing and the body moving down.
            let in_the_pool = !self.grounded() && self.speed_down > 0.0 && water.region_at(self.centre, self.foot_line);
            // A fall's column does not: it is water, not a surface, so it
            // takes a body that lands in it and one that stands in it —
            // which is what stops him standing on the head of a fall that
            // runs. A body in the arc of a jump is the exception, and the
            // level's route along the tops of its falls is why.
            let in_a_column = water.column_at(self.centre, self.foot_line, self.in_jump);
            if in_the_pool || in_a_column {
                self.start_dive();
            }
        }
    }

    /// Being hit (`A_DOSTAL`) is counted here; the laws below keep
    /// running through it — the state writes its own gravity pair
    /// (`G=-50,55`), which this engine's laws approximate — and the
    /// throw-back (`I -320,-250`) was already applied by `hit_from`.
    fn step_hit(&mut self) {
        if self.hit_ticks > 0 {
            self.hit_ticks -= 1;
        }
        // A blow that landed AT THE ROCK OR THE BOULDER is answered by no
        // reaction, so its window is the act itself: it does not run out
        // while that pose is still playing — the pickaxe's climb re-arms
        // a pass at its own `AC_RECT,K_GEN1` row, and the player asked
        // for the whole animation to be the i-frame window (the user,
        // 2026-12-01: "for whole animation character should have
        // i-frame(be immortal)"). Only a blow arms it: a tool held out
        // at nothing has no window to hold (`hit_from`).
        let at_the_tool = self.chisel_ticks > 0 || self.pry_ticks > 0;
        let armed = self.hurt_cd > 0.0;
        self.hurt_cd = (self.hurt_cd - PHYS_DT).max(0.0);
        if armed && at_the_tool {
            self.hurt_cd = PHYS_DT;
        }
        self.blink_cd = (self.blink_cd - PHYS_DT).max(0.0);
    }

    /// Fighting: the state's own row list runs at the caller's
    /// clock (the windows it armed were converted at the same one),
    /// and its authored end follows the attack. The pose is planted
    /// — feet set, no walk, no look-up — except the `_UP` variants,
    /// which are the air poses and let the air body be. Three things
    /// answer out of it:
    ///
    /// * a press of the attack key made inside a swing is remembered
    ///   and answered at the row where one blow ends and its next
    ///   begins — by the NEXT blow the state's rows write, or, when
    ///   the state raises itself on a press (`FightSpec::
    ///   chain_on_press`), by one more blow cycling the state's own
    ///   blows in order; only a state that chains into nothing
    ///   further keeps the press for `FIGHT_BUFFER_TICKS` after the
    ///   chain, which is the same shape as the jump buffer below;
    /// * the jump key and a step back away from the pose are answered
    ///   by the player rather than the pose (`fight_gives_way`);
    /// * and nothing else: the keys do not steer him while the pose
    ///   runs, so a swing cannot be walked sideways.
    fn step_fight_hand(&mut self, input: &StepInput, raw_use_held: bool) {
        match self.fight_phase {
            1 => {
                if self.fight_gives_way(input) {
                    self.end_fight();
                    log::info!("the swing gives way: the key answers, not the pose");
                } else {
                    self.fight_elapsed += 1;
                    self.fight_atk -= 1;
                    if self.fight_atk <= 0 {
                        // The rows of THIS blow are done. A waiting
                        // press and a state that raises itself on one —
                        // `A_FIGHT(x)=K_FIRE`, written at row `x`, any
                        // row of the attack already running — answer
                        // each other here, at the row where one blow
                        // ends and its next begins: the pose goes on,
                        // there is no sheathe in between, and the
                        // picture is one animal swinging on and on
                        // rather than attacks stitched together past a
                        // bag. The chain cycles the blows the state's
                        // OWN list writes — first one, second one,
                        // first one again — because that pair IS its
                        // attack animation, and repeating only the
                        // last is one animal stuck on half its swing.
                        // Asking is a PRESS (`fight_press_tick`), and for
                        // the packa the key being DOWN as well: its
                        // raiser is written at EVERY row of the running
                        // state (`A_FG_PACKA(x)=K_FIRE`) and the
                        // reference build matches such conditions against
                        // the live key, not an edge (`ll_play.c::
                        // live_bits_with`). The machete's record writes
                        // the same line, so the data cannot tell a held
                        // key from presses in series, and there the
                        // player's word decides: one press per blow
                        // (`chain_asked`, `FightSpec::chain_on_hold`).
                        // ENGINE LAW is also the count: the record writes
                        // its loop jump once (`[A_FIGHT]`'s `19,100,
                        // GOTO 11` is followed by a plain `19,100`, so
                        // its rows cycle twice and stop), and this engine
                        // keeps cycling the authored blows as long as the
                        // asking goes on. The weapon goes back to the bag
                        // when it stops.
                        if self.chain_asked(raw_use_held) {
                            self.fight_blow = (self.fight_blow + 1) % self.fight_blows.len();
                            self.fight_blow_runs += 1;
                            self.fight_press_tick = NEVER;
                            self.arm_blow();
                            // A new blow may strike the same creature again;
                            // a new swing is exactly what that means.
                            self.fight_id += 1;
                            if self.fight_variant != FightVariant::Up {
                                self.speed_across = 0.0;
                            }
                        } else {
                            // An air pose ends at itself — its own state
                            // hands back to the jump — so no recovery
                            // follows it.
                            self.fight_phase = if self.fight_end > 0 { 2 } else { 0 };
                            self.fight_elapsed = 0;
                            if self.fight_phase == 0 && self.fight_press_tick != NEVER {
                                self.fight_press_tick = self.tick;
                            }
                        }
                    }
                }
            }
            2 => {
                if self.fight_gives_way(input) {
                    // The sheathe gives way too: a player who wants the
                    // machete back in the bag and his feet somewhere else
                    // gets both, instead of standing with the weapon
                    // raised while its rows run out.
                    self.end_fight();
                } else if self.chain_asked(raw_use_held) {
                    // The sheathe answers a PRESS as well, and says so
                    // itself: `[A_FIGHT_END]` raises `A_FIGHT(6)=
                    // K_FIRE,K_F1` — the weapon coming straight back
                    // out of the bag. Held-key or press-per-blow is the
                    // same rule as between two blows (`chain_asked`).
                    // The chain goes on — one more blow, next in the
                    // cycle of the ones its own rows write — and the
                    // hide that follows plays WHOLE (`fight_end_len`),
                    // not with the rows this interrupted one had left:
                    // the picture is another swing, not one half-sheathe
                    // stitched to another.
                    self.fight_phase = 1;
                    self.fight_end = self.fight_end_len;
                    self.fight_blow = (self.fight_blow + 1) % self.fight_blows.len();
                    self.fight_blow_runs += 1;
                    self.fight_press_tick = NEVER;
                    self.arm_blow();
                    self.fight_id += 1;
                    if self.fight_variant != FightVariant::Up {
                        self.speed_across = 0.0;
                    }
                } else {
                    self.fight_elapsed += 1;
                    self.fight_end -= 1;
                    if self.fight_end <= 0 {
                        self.fight_phase = 0;
                        if self.fight_press_tick != NEVER {
                            self.fight_press_tick = self.tick;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Working on something with a tool in hand (`A_KAMIEN`): the
    /// authored state is `BY_TIME` — the gesture runs its rows while
    /// the feet stay planted at the stone. No walk, no jump, no
    /// look-up; losing the ground ends it, as every `CHECK_ALL`
    /// state does. The caller watches `pry_done` for the moment the
    /// work is actually done.
    fn step_gestures(&mut self, input: &StepInput) -> StepInput {
        let planted = StepInput {
            dir: 0,

            push: 0,
            jump_pressed: false,
            jump_held: false,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        if self.pry_ticks > 0 && self.grounded() && !self.climbing {
            self.pry_ticks -= 1;
            self.pry_done += 1;
            planted
        } else if self.throw_ticks > 0 && !self.climbing {
            // On the ground: his arm is out and his feet are planted,
            // the same neutrality as the stone gesture. On air the ask
            // runs the air record (`A_RZUT_UP`, `seq=i`), and the body
            // keeps flying under the keys — the row list only counts,
            // like every `Air` frame. Losing the ground mid-gesture ends
            // the planted pose (`CHECK_ALL`), and the fruit was never
            // let go.
            self.throw_ticks -= 1;
            self.throw_done += 1;
            if self.grounded() { planted } else { *input }
        } else if self.hit_ticks > 0 || self.fighting() {
            // The hit throws the body and the attack plants the feet:
            // while either runs, the keys do not steer the lion. His
            // script says the same — the reaction is raised over every
            // state, and a fight state has no walk or jump in it.
            if self.fight_phase == 1 && self.fight_variant != FightVariant::Up && self.grounded() {
                self.speed_across = 0.0;
            }
            planted
        } else if self.wind_tool.is_some() {
            // Standing there with the tool out: planted work, like the
            // gesture it stands in for — no walk, no jump, no look-up.
            // His records for these two states name no arrow key and no
            // jump among their exits at all, only the key let go and the
            // tool out of his hand, so the keys may not steer him here.
            planted
        } else {
            self.pry_ticks = 0;
            self.throw_ticks = 0;
            // A gesture that is over keeps no row count: the count is
            // the caller's way of watching a live one, and a stale value
            // must never look like a release row.
            self.throw_done = 0;
            *input
        }
    }

    /// Climb-pose bookkeeping: the pose advances only while the
    /// grip actually moves.
    fn step_climb(&mut self, input: &StepInput, terrain: &Terrain) -> bool {
        self.climbing_moving = false;
        // THE ARENA TAKES THE LOOK KEYS WITH THE HOP (the user,
        // 2026-12-10, at the same stage: "lion during boss fight
        // shouldnt have possibility of jump and looking up and down").
        // The hop already refuses on his plate — the twentieth word's
        // "lion shouldnt jump on the ground" (2026-12-08), cited at
        // `step_bodies`; the look was the half left open. On the level's
        // bird's ground up/down ask a pose and nothing else — no rope
        // grips that ground, the stage reads what his body DOES, not
        // which way he tilts it, and the camera there is the arena's,
        // held. One condition, one rule, with the hop's.
        let (up, down) = if self.stands_on_the_levels_arena() { (false, false) } else { (input.up, input.down) };
        self.up_intent = up;
        self.down_intent = down;

        // Ladder / rope climbing: the caller offers the rung column of
        // an extended gadget via `set_climb`. Grab it with up/down and
        // the ordinary laws swap for a steady hand-over-hand slide — one
        // pull per cycle of the pose that draws it, body gripped to the
        // column, no gravity — and holding still means hanging on. Let
        // go, walk off, or reach either end
        // and the platformer step resumes (the ladder ends sit ON the
        // floor/platform lines, so release there means standing).
        if let Some(zone) = self.climb {
            // Same generous window the game used to OFFER the climbable
            // (see `climb_zone`): the grip then draws the body onto the
            // rung column, so a slightly-off stance still catches.
            let inside_across = self.centre > zone.left - 18.0 && self.centre < zone.right + 18.0;
            let inside_line = self.foot_line > zone.top - 6.0 && self.foot_line - 56.0 < zone.bottom + 6.0;
            let at_top = self.foot_line <= zone.top + 0.5;
            let at_bottom = self.foot_line >= zone.bottom - 0.5;
            if input.jump_pressed && self.climbing {
                // Space lets go of the rung and he jumps, WHATEVER the
                // direction keys are doing. A player holding Up on a
                // ladder presses Space with the other hand and means it:
                // the record says the same, `[A_WSP]` row 1 raising
                // `A_PRE_JUMP(1)=K_JUMP` — the climb state's own jump exit.
                // Excluding Up/Down here used to swallow that press, which
                // is what "when lion catch ladder/rope i cant jump when is
                // pressed up or down button" reported (2026-11-30). What
                // the exclusion was really protecting against — Up held
                // re-grabbing the same rung on the very next tick — is
                // answered where the grip is asked for, below.
                self.climbing = false;
                self.speed_down = -self.props.jump_velocity * 0.7;
                self.grounding = None;
                self.jump_cut = false;
                self.in_jump = true;
                self.last_press_tick = NEVER;
            } else if self.climbing && at_top && input.up {
                // Reaching the TOP while still pushing up ends the
                // climb: the climb-out hop onto the level's floor
                // (`climb_out`). Physics resumes on the same tick: the
                // lion lands on the platform the ladder tops into, or
                // falls if there is nothing there.
                self.climb_out(terrain);
            } else if self.climbing && (at_top || at_bottom) && input.dir != 0 {
                // At either end, walking off steps onto that floor —
                // the ladder ends sit exactly on its floor line. At the
                // TOP the same climb-out answers: the player who walks
                // off a climb means the same platform as the one who
                // keeps pushing Up, and the direction key he is holding
                // is exactly what the hop's air control steers with.
                self.climbing = false;
                if at_top {
                    self.climb_out(terrain);
                }
            } else {
                // Grab intent — with two exceptions. Near the TOP of an
                // extended ladder, Up never (re)grabs: the climb-out hop
                // already got him there, and this keeps its fall back
                // past the top from re-gripping itself into a bounce.
                // And the grip does not take him back while a hop he
                // just left it for is still RISING: his Up key is still
                // down the whole way up, and without this he is back on
                // the rung the tick after he let go, which reads as a
                // jump that never happened.
                let rising_off = self.in_jump && self.speed_down < 0.0;
                let wants = (input.up || input.down)
                    && !rising_off
                    && !(input.up && self.foot_line <= zone.top + self.props.step_tol);
                if inside_across && inside_line && (wants || self.climbing) {
                    if !self.climbing {
                        // …and the pace it is taken at, because that is the
                        // one number of a climb a player can feel and the
                        // one this engine derives (from the prop's art and
                        // the record's own climb), so a report of a climb
                        // being too fast or slow has to be checkable.
                        log::info!(
                            "lion gripping the {} at ({:.0},{:.0}) at {:.0} px/s",
                            if zone.rope { "rope" } else { "ladder" },
                            self.centre,
                            self.foot_line,
                            self.climb_pace_px_per_second
                        );
                    }
                    self.climbing = true;
                    self.climbing_rope = zone.rope;
                    self.grounding = None;
                    self.launched = false;
                    self.launch_vx = 0.0;
                    self.in_jump = false;
                    self.speed_across = 0.0;
                    let center = (zone.left + zone.right) * 0.5;
                    self.centre = approach(self.centre, center, 400.0 * PHYS_DT);
                    let dir = if input.up {
                        -1.0
                    } else if input.down {
                        1.0
                    } else {
                        0.0
                    };
                    let y_before = self.foot_line;
                    self.foot_line = (self.foot_line + dir * self.climb_px_per_tick()).clamp(zone.top, zone.bottom);
                    self.climbing_moving = (self.foot_line - y_before).abs() > 0.001;
                    self.prev_jump_held = input.jump_held;
                    return true;
                } else {
                    self.climbing = false;
                }
            }
        } else {
            self.climbing = false;
        }
        false
    }

    /// THE CLIMB-OUT IS A HOP TO THE LEVEL'S FLOOR (2026-12-04, the
    /// user: "every ladder or other climbing scenario should works that
    /// after hands of lion touch platform it should be throwed up
    /// slightly to reach platform"). Every climb ends the same way: the
    /// moment his hands are at the top of the rung column he is thrown
    /// up. How far is read off the level, not typed — the engine asks
    /// the level's own ground for the floor nearest the top of the
    /// column (`Terrain::nearest_surface`, within `climb_mount_reach`)
    /// and makes the hop carry him `climb_mount_clear` CLEAR of it;
    /// where there is no such floor above him — a rope hung over open
    /// air, or the top whose line his feet already stand over, which is
    /// what every ladder in both levels cooked here does — the ask
    /// answers nothing and the hop is the clearance alone. A climbable
    /// carries no `collision` of its own in any record here, so the
    /// level's ground is the only word any of them gives for where a
    /// climb ends. The throw is `Lion::bounce`, the same one the
    /// level's springs use: his horizontal motion and air control stay
    /// his — the direction key he is holding steers him onto the ledge —
    /// and the height is capped at his own jump, because a mount is
    /// below a jump by definition and a floor higher than that is the
    /// level's question, not the climb's.
    fn climb_out(&mut self, terrain: &Terrain) {
        let gap = terrain
            .nearest_surface(self.centre, self.foot_line, self.props.climb_mount_reach)
            .map_or(0.0, |(_, fy)| (self.foot_line - fy).max(0.0));
        let up =
            (2.0 * self.props.gravity_rise * (gap + self.props.climb_mount_clear)).sqrt().min(self.props.jump_velocity);
        // The height the hop actually carries, so a report of a mount
        // being too low or too high has one number to check.
        let height = up * up / (2.0 * self.props.gravity_rise);
        log::info!(
            "the climb-out: {} px of floor above the top of the climb — thrown up at {up:.0} px/s, {height:.0} px up",
            gap.round()
        );
        self.climbing = false;
        self.bounce(up);
    }

    /// Grace-window bookkeeping: refresh coyote only while standing and
    /// not rising; latch the press stamp on the press tick.
    fn step_jump(&mut self, input: &StepInput) {
        if self.grounded() && self.speed_down >= 0.0 {
            self.last_ground_tick = self.tick;
        }
        if input.jump_pressed {
            self.last_press_tick = self.tick;
        }

        // Buffered/coyote jump: a press inside BUFFER_TICKS is honoured on
        // any tick we are back on (or still on) ground inside COYOTE_TICKS.
        // NOT ON THE ARENA'S GROUND (the user, 2026-12-08: "lion shouldnt
        // jump on the ground", said at the volcano stage): there the stage
        // is fought on foot — walk, strike, throw — and while his feet
        // stand on that plate the jump window is closed. ONE TICK OF IT IS
        // NOT: the arena is told after the figure is stepped
        // (`step_bodies` asks the ground after `lion.step`), so on the very
        // tick he lands on the plate the arena he is standing in is not
        // known yet and a press made outside it still earns its hop — the
        // coyote and buffer windows working as written, a key pressed before
        // the arena not swallowed by arriving in it. From the next tick the
        // plate refuses him, which is what
        // `lion::tests::the_arena_of_the_levels_own_bird_refuses_him_a_hop`
        // keeps.
        // CITED, NOT DROPPED: his own script authors the jump out of the
        // walk (`A_PRE_JUMP(1)=K_JUMP`, and `A_JUMP`'s rows), and every
        // other level here keeps that; the arena of the level's own bird
        // is the one place the player asked for it closed.
        if !self.stands_on_the_levels_arena()
            && self.tick - self.last_press_tick <= self.props.buffer_ticks
            && self.tick - self.last_ground_tick <= self.props.coyote_ticks
        {
            self.speed_down = -self.props.jump_velocity;
            self.grounding = None;
            self.jump_cut = false;
            self.in_jump = true;
            // Consume both windows: no double jump on the next tick.
            self.last_press_tick = NEVER;
            self.last_ground_tick = NEVER;
            if !input.jump_held {
                self.speed_down *= self.props.jump_cut;
                self.jump_cut = true;
            }
        }

        // Releasing early while rising cuts the jump (fixed minimum hop).
        if self.prev_jump_held && !input.jump_held && self.speed_down < 0.0 && !self.jump_cut {
            self.speed_down *= self.props.jump_cut;
            self.jump_cut = true;
        }
        self.prev_jump_held = input.jump_held;
    }

    /// Gravity: heavier on the fall, half near the apex while held.
    fn step_walk(&mut self, input: &StepInput) {
        let mut gravity = if self.speed_down > 0.0 { self.props.gravity_fall } else { self.props.gravity_rise };
        if input.jump_held && self.speed_down.abs() < self.props.apex_threshold {
            gravity *= self.props.apex_hang;
        }
        self.speed_down = (self.speed_down + gravity * PHYS_DT).min(self.props.max_fall);

        // Horizontal: accelerate toward the intent (crisper on ground).
        // Inside a launch arc the intent steers around the fling's
        // base speed, so a catapult throw still lands where aimed. A
        // rope's throw is the same air: `bounce` is the one law, and the
        // player's intent is his own (the user, 2026-12-04, at the rope:
        // "when lion is bumped up it should works similar like during
        // jump in air").
        let thrust = if self.grounded() { self.props.run_speed } else { self.props.air_intent };
        let target_vx = self.launch_vx + input.dir as f32 * thrust;
        let accel = if self.grounded() { self.props.ground_accel } else { self.props.air_accel };
        self.speed_across = approach(self.speed_across, target_vx, accel * PHYS_DT);
        match input.dir {
            d if d < 0 => self.facing = Facing::Left,
            d if d > 0 => self.facing = Facing::Right,
            _ => {}
        }
    }
}

/// Move `v` toward `target` by at most `max_delta` (constant-accel
/// ramp; shared by the lion and the creatures).
pub fn approach(value: f32, target: f32, max_delta: f32) -> f32 {
    (target - value).abs().min(max_delta).copysign(target - value) + value
}

/// The lion's half of the fixed step, as `Game` methods:
/// the verbs the input asks him for, his body through the level, and
/// the fresh pose a spent life starts in. They sit at `Lion`'s side so
/// the feel laws above and the steps that obey them are read together.
impl Game {
    /// The window's key as the lion hears it: the walk keys' STATE,
    /// the jump's press-and-hold, and the three edge keys — the
    /// latches and held states the fixed step reads. What these
    /// intents DO lives here, at the verbs that consume them
    /// (here since 2026-12-01); the dispatch that routes a `KeyAction`
    /// stays with the state that owns the window, and `keymap` stays
    /// the table of what a key can mean. `down` is the key's live
    /// STATE, `fresh` the root's press edge (`down && !event.repeat`,
    /// auto-repeat is not a press — see `on_key`).
    // The arms keep the exact shape every `on_key` map dispatch gave
    // them: the STATE arms act on `down`, the edge arms on `fresh`.
    // The guard form would fold the two laws into one arm header.
    #[allow(clippy::collapsible_match)]
    pub(crate) fn lion_key(&mut self, action: KeyAction, down: bool, fresh: bool) {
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
                if fresh {
                    self.equip_latch = true;
                }
            }
            // The tool key: a press edge, and the hand stays on the
            // key (see `KeyAction::Use` — the `K_FIRE` law).
            KeyAction::Use => {
                self.use_held = down;
                if fresh {
                    self.use_latch = true;
                }
            }
            // The throw key: a press only (see `KeyAction::Throw`).
            KeyAction::Throw => {
                if fresh {
                    self.throw_latch = true;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn reset_lion(&mut self) {
        let (Some(lion), Some(level)) = (&mut self.world.lion, &self.world.level) else { return };
        let (spawn_centre, spawn_line) = spawn_point(&self.app.args, level);
        lion.respawn(spawn_centre, spawn_line);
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
    pub(crate) fn step_lion(&mut self, input: &StepInput) {
        let (Some(level), Some(lion), Some(terrain)) =
            (&self.world.level, &mut self.world.lion, &mut self.world.terrain)
        else {
            return;
        };
        let (world_width, _) = world_size(level);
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
        let from_centre = lion.centre;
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
        let pose =
            if zone.is_some_and(|zone| zone.rope) { &self.world.rope_timeline } else { &self.world.ladder_timeline };
        let pace = pose.as_ref().map_or(0.0, |tl| offered_climb_pace(&level.manifest, tl, &self.world.tunables));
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
        lion.step(input, terrain, world_width);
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
                lion.centre,
                lion.foot_line,
                terrain
                    .support(lion.centre, lion.foot_line, 12.0)
                    .map_or(-1.0, |(_, ground_line)| ground_line - lion.foot_line)
            );
        }
        self.world.prev_diving_out = lion.diving_out();
        // Running water keeps the shore out of reach: a step
        // into the flow is refused (a step out of it never is).
        if let Some(water) = &self.world.water
            && !water.allows_step(from_centre, lion.centre, lion.foot_line)
        {
            lion.centre = from_centre;
            lion.speed_across = 0.0;
        }
    }

    /// His verbs, answered in the level's own order: the use key
    /// (attack, then the rock, then a stone, then the tool held out),
    /// the throw key, and the boulder coming loose at its row.
    pub(crate) fn step_verbs(&mut self, input: &StepInput) {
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
            let fought =
                start_fight(lion, &self.world.fight, &self.world.inventory, input.down, &mut self.world.active_fight);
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
                        &self.world.tunables,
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
            && start_fight(lion, &self.world.fight, &self.world.inventory, input.down, &mut self.world.active_fight)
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
        if input.throw_pressed {
            // The ground record runs on the ground, the air record
            // (`A_RZUT_UP`) between jumps — the same press, the same
            // bag, the release read off the record that actually runs.
            let (rows, release) = if lion.grounded() {
                (self.world.throw_rows, self.world.throw_release_rows)
            } else {
                (self.world.air_throw_rows, self.world.air_throw_release_rows)
            };
            if rows > 0 {
                start_throw(lion, &mut self.world.inventory, rows, release);
            }
        }
        if lion.throwing()
            && lion.throw_done() == lion.throw_release_at()
            && let Some(record) = &self.world.throw_record
        {
            if self.world.inventory.spend_fruit() {
                let (hand_across, hand_line) = throw_hand(lion);
                let id = self.world.throw_id;
                self.world.throw_id += 1;
                self.world.thrown.push(Thrown::new(
                    record,
                    (hand_across, hand_line),
                    lion.facing,
                    id,
                    self.world.tunables,
                ));
                // Row 7 is `rzut.wav` — `rzut`, "throw": the level's
                // word for the act, and the act is this row, the one
                // its own art has no fruit in.
                self.world.sound.play("rzut.wav");
                log::info!(
                    "the fruit leaves his hand at ({hand_across:.0},{hand_line:.0}): tick {} of the \
                             throw, the row its art has no fruit in it",
                    lion.throw_release_at()
                );
            } else {
                log::debug!(
                    "the hand opens on nothing at ({:.0},{:.0}): the bag is empty",
                    lion.centre,
                    lion.foot_line
                );
            }
        }
        if let Some(target) = self.world.pry_target {
            if lion.pry_done() >= self.world.pry_push_ticks
                && let Some(boulder) = self.world.boulders.iter_mut().find(|boulder| boulder.src_index == target)
                && let Some(object) = level.manifest.objects.get(target)
                && boulder.release(object)
            {
                log::info!("boulder at ({:.0},{:.0}) pried loose", boulder.centre, boulder.foot_line);
            }
            if !lion.prying() {
                self.world.pry_target = None;
            }
        }
    }

    /// A fresh state — or a fresh blow of the same attack — replays
    /// its rows from row 0, and the ARMED blow is copied here so the
    /// animator plays exactly the rows the state is running.
    pub(crate) fn restart_fresh_pose(&mut self, action: Action) {
        let Some(lion) = &mut self.world.lion else {
            return;
        };
        // A fresh attack replays from row 0 even when it is the pose he
        // is already holding: two presses of X are two attacks, and his
        // own state — not the animator's clock — says when one ends.
        let fresh_strike = lion.fighting() && self.world.prev_fight_id != lion.fight_id();
        if fresh_strike && lion.fight_blow_runs() > 1 {
            let (blow_runs, written) = (lion.fight_blow_runs() as usize, lion.fight_blow_count());
            if blow_runs > written {
                log::info!(
                    "the key chains blow {blow_runs} — cycling the {written} its own \
                     rows write, from the first again"
                );
            } else {
                log::info!(
                    "the key answers with blow {blow_runs} of {written} of the same \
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
                    | Action::ThrowUp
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
            ) && self.world.prev_action != Some(action)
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
}

#[cfg(test)]
mod tests;
