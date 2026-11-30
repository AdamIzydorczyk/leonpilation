//! The playable lion: fixed-step platformer physics + timeline animation.
//!
//! The physics runs on a fixed 120 Hz step (`PHYS_DT`), never on the
//! render `dt` — jump height, coyote time and the walk feel are identical
//! at any frame rate (`physics-tuning` skill). Feel constants derive from
//! the AUTHORED geometry of ZARIA.01, confirmed hop-by-hop in the
//! window: the HEIGHT floor is the shore → rock-terrace hop
//! `(782,555)-(843,549)` — up to ~128 px above the sloping shore,
//! the first hop the player takes ("jumping from shore, there is a
//! platform above"). The lake itself is crossed from the lake-edge
//! ledge `(953,654)→(1051,633)` (the user's 1030,630) onto the
//! mid-lake stone `(1115,662)` — from the low bank that stone is
//! out of range and that is fine. So: apex ~131 px in ~0.6 s (the
//! terrace demands ≥128); the crossing's length comes from air speed
//! (`AIR_INTENT`) capped so the mid-lake stone is reachable but is
//! never a one-jump skip past the NEXT stone — the stones are
//! steps. Solved *including* the apex hang:
//! with half gravity below 40% of launch speed, `t_apex =
//! 1.4·v0/g_rise` and `height = 1.16·v0²/(2·g_rise)` —
//! launch/gravity are scaled accordingly. These are clean tuned
//! values; the legacy `.MOV`/`speed=` hints stay in the manifest as
//! reference only.

use ll_cook::manifest::StateTimeline;

use crate::items::ItemKind;
use crate::terrain::Terrain;

/// Simulation step: 120 Hz. Twice typical vsync, so no render
/// interpolation is needed (physics never lags a rendered frame).
pub const PHYS_DT: f32 = 1.0 / 120.0;

const JUMP_VELOCITY: f32 = 520.0;
pub(crate) const GRAVITY_RISE: f32 = 1200.0;
pub(crate) const GRAVITY_FALL: f32 = 1800.0; // 1.5x rise
const APEX_HANG: f32 = 0.5; // half gravity near the apex while held
const APEX_THRESHOLD: f32 = JUMP_VELOCITY * 0.4;
const MAX_FALL: f32 = 700.0; // 700 px/s * PHYS_DT = 5.8 px/tick, well under thin geometry
const JUMP_CUT: f32 = 0.45; // release while rising → tap hop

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

/// The climb OUT at the top: a plain straight rise over the edge
/// (~13 px at constant speed) with the pose held — no exit animation
/// (the authored A_WYJSCIE is a water-egest gesture, wrong on a
/// ladder). Physics resumes right after: the lion lands on the
/// platform the ladder tops into, or falls if there is nothing.
const LIFT_SPEED: f32 = 110.0; // px/s
const LIFT_TICKS: i64 = 14;

/// Grace windows as whole ticks at 120 Hz (0.10 s / 0.117 s).
const COYOTE_TICKS: i64 = 12;
const BUFFER_TICKS: i64 = 14;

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
const HIT_IMPULSE_X: f32 = 320.0;
const HIT_IMPULSE_UP: f32 = 250.0;

// The law of the window a hit arms — how long a body is immune after a
// blow lands (`Lion::in_hit_window`) and how long it BLINKS
// (`Lion::blinking`, `Creature::blinking`). The two are the same length
// wherever the reaction can play: exactly the hit reaction's OWN rows,
// the same clock the `A_DOSTAL` art plays on, on both sides of a hit
// (`hit_from`, `hit_by_lion`). ENGINE LAW (2026-11-30, the user asked
// the immunity to be exactly the damage-taking animation, and the blink
// was that one window). The shipped game counted a separate gate there —
// the contact method's `[obj+0x102] = 0x1e` = 30, one per 50 ms
// iteration, PR-89 with its follow-up correcting the arm from 14 to 30 —
// but the readable data records no visual for that countdown, and the
// user's eye over the original binds the invisible window to the visible
// animation.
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
/// engine's own words is `|vx| ≤ WALK_EPS`. The fight does NOT ask it:
/// `[A_WALK]` raises the ground attacks itself, so a blow is not gated
/// on the body's speed (`start_fight`).
const WALK_EPS: f32 = 5.0;

/// How long a press kept through a swing stays answerable once the pose
/// that held it is over. A press made inside a swing is remembered while
/// the chain runs and becomes answerable the moment the machete is
/// away; it is then held this further long in case something else owns
/// the body at that instant — a blow taken, a wall. ENGINE TUNING: his
/// script never drops the press (`A_FIGHT(x)=K_FIRE`) and says nothing
/// about how long a press outlives its own moment; that is every 2D
/// action game's input-buffer question, and the answer here is a third
/// of a second.
const FIGHT_BUFFER_TICKS: i64 = 40;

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
const WATER_DIVE_DAMAGE: f32 = 10.0;

pub const RUN_SPEED: f32 = 100.0; // 80 felt sluggish next to the tuned jump,
                                    // 150 far too fast in earlier windows
const GROUND_ACCEL: f32 = RUN_SPEED / 0.08; // top speed in 0.08 s
const AIR_ACCEL: f32 = GROUND_ACCEL * 0.65;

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
const EXIT_GROUND_REACH: f32 = 40.0;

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

pub struct Animator {
    timeline: Vec<(usize, u32)>,
    tempo: Tempo,
    clock: f32,
    entry: usize,
}

/// How a timeline's per-entry durations (milliseconds in the source
/// data) map to wall-clock playback.
#[derive(Debug, Clone, Copy)]
pub enum Tempo {
    /// Source durations as-is (ms → s), looping. The data carries real
    /// timings: idle pose sequences ~15 s, jump arcs ~2 s — that pacing
    /// is the original feel, so it is used verbatim.
    LegacyLoop,
    /// Source durations, played once; the last entry is held (jump: a
    /// long hang must not replay the launch animation mid-flight).
    LegacyHold,
    /// Source durations, played once, and then cycled from entry `from`
    /// — the row the state's own `GOTO`/`GOTO_REL` word jumps back to.
    /// A state that writes one is saying "these rows again", and only
    /// those: `[A_DEAD]` of `SEP.MOV` ends `-12,400,GOTO_REL -3`, which
    /// is the bird hanging under its four parachute rows, never the
    /// standing and tumbling rows that opened the state. The rows before
    /// `from` play once, on the way in.
    LegacyLoopFrom(usize),
    /// The same, with the cycle bounded at BOTH ends: rows `from..to`
    /// repeat and nothing outside them ever comes back. A state's own
    /// jump names where the rows it wants again BEGIN — and the row that
    /// carries the jump is where they END. The rows after it are the way
    /// OUT, what the state would play if the loop were not taken, and a
    /// cycle that ran on to the end of the list played them: see
    /// `main::loop_rows` and the Walkman wait, whose reverse pass back to
    /// the bag made the radio seem to be put away once a cycle.
    LegacyLoopBetween(usize, usize),
    /// The row list at the state-feed clock: each row for the
    /// milliseconds the record writes, DIVIDED by [`ROW_MS_PER_S`] —
    /// the ÷4 every other authored state here runs at. Kept apart from
    /// `LegacyLoopFrom` because that one plays the milliseconds exactly
    /// as they read, and a state whose rows this engine runs at the
    /// feed scale — the work states, the climb — needs the clock they
    /// are timed against, not the ones the record wrote.
    /// `from` is the row its tail begins at: the rows before it are the
    /// way in, played once.
    StateFeedFrom(usize),
    /// Uniform steps over a fixed cycle length, looping (walk: the one
    /// tempo that is tuned, not sourced).
    Cycle(f32),
}

/// The row-ms the shipped records are written at, as a multiple of the
/// clock the states themselves run at: the `.MOV` rows are 4× the
/// state's own, so a row written `400` holds a quarter of a second of
/// this engine's time. One place for that number, because the clock and
/// the rows have to agree about it — `main::row_ticks` turns row-ms into
/// fixed-step ticks and `Tempo::StateFeedFrom` turns them into seconds.
pub const ROW_MS_PER_S: f32 = 4.0;

impl Animator {
    /// Tuned walk tempo: one full cycle in ~0.5 s regardless of frame
    /// rate. (Other states play their source-durations timelines.)
    pub const WALK_CYCLE_SECONDS: f32 = 0.5;

    pub fn new() -> Self {
        Self { timeline: Vec::new(), tempo: Tempo::LegacyLoop, clock: 0.0, entry: 0 }
    }

    pub fn set_timeline(&mut self, timeline: &StateTimeline, tempo: Tempo) {
        if self.timeline != timeline.timeline {
            self.timeline = timeline.timeline.clone();
            self.clock = 0.0;
            self.entry = 0;
        }
        self.tempo = tempo;
    }

    /// Rewind to the start of the timeline (state re-entry, e.g. a new
    /// jump while still holding the previous one's last frame).
    pub fn restart(&mut self) {
        self.clock = 0.0;
        self.entry = 0;
    }

    /// Which ROW of the timeline the last `advance` landed on. A state
    /// whose rows name their own art (`StateTimeline::art`) draws from
    /// this: its row list IS its picture, and a frame count cannot say
    /// which row is on screen.
    pub fn row(&self) -> usize {
        self.entry
    }

    /// Seconds ONE row of the current timeline runs for. A `Legacy*`
    /// tempo plays the milliseconds the record wrote exactly as they
    /// read; `StateFeedFrom` plays them at the state-feed clock
    /// ([`ROW_MS_PER_S`]), which is how every authored state whose length
    /// the level's physics decides is played here; `Cycle` ignores rows
    /// for uniform steps (`uniform_step`).
    fn row_seconds(&self, ms: u32) -> f32 {
        match self.tempo {
            Tempo::StateFeedFrom(_) => ms as f32 / 1_000.0 / ROW_MS_PER_S,
            _ => ms as f32 / 1_000.0,
        }
    }

    /// Total cycle length in seconds for the current timeline+tempo: the
    /// way-in plus ONE pass of the rows the state repeats. A cycle closed
    /// at the far end never plays the rows past its end at all, so they
    /// are not in the cycle.
    fn cycle_seconds(&self) -> f32 {
        let sum = |rows: &[(usize, u32)]| {
            rows.iter()
                .map(|(_, d)| self.row_seconds(*d))
                .sum::<f32>()
        };
        match self.tempo {
            Tempo::LegacyLoop | Tempo::LegacyHold | Tempo::LegacyLoopFrom(_)
            | Tempo::StateFeedFrom(_) => {
                sum(&self.timeline)
            }
            Tempo::LegacyLoopBetween(from, to) => {
                let to = to.min(self.timeline.len()).max(from + 1);
                sum(&self.timeline[..to])
            }
            Tempo::Cycle(t) => t,
        }
    }

    /// The window a looping state repeats — `[from, to)` — the seconds of
    /// timeline BEFORE it (the rows the state plays once, on the way in,
    /// and never again) and the seconds of the window itself. A state
    /// that wrote a jump repeats what its own row named
    /// (`Tempo::LegacyLoopFrom`); one whose cycle this engine had to
    /// close at the far end repeats exactly what it was given
    /// (`Tempo::LegacyLoopBetween`); anything else loops its whole row
    /// list.
    fn cycle_back(&self) -> Option<(usize, usize, f32, f32)> {
        let span_seconds = |range: std::ops::Range<usize>| {
            self.timeline
                .get(range)
                .unwrap_or(&[])
                .iter()
                .map(|(_, d)| self.row_seconds(*d))
                .sum::<f32>()
        };
        let (from, to) = match self.tempo {
            Tempo::LegacyLoop => (0, self.timeline.len()),
            Tempo::LegacyLoopFrom(from) | Tempo::StateFeedFrom(from) => (from, self.timeline.len()),
            Tempo::LegacyLoopBetween(from, to) => (from, to.min(self.timeline.len()).max(from + 1)),
            _ => return None,
        };
        if to <= 1 || from >= to {
            return None;
        }
        let (prefix, span) = (span_seconds(0..from), span_seconds(from..to));
        (prefix + span >= 1e-4 && prefix < self.cycle_seconds()).then_some((from, to, prefix, span))
    }

    /// Uniform per-entry step (Cycle), or None to use source durations.
    fn uniform_step(&self) -> Option<f32> {
        match self.tempo {
            Tempo::Cycle(t) => Some(t / self.timeline.len().max(1) as f32),
            _ => None,
        }
    }

    fn loops(&self) -> bool {
        !matches!(self.tempo, Tempo::LegacyHold)
    }

    /// Advance playback and return the frame index inside the sheet.
    pub fn advance(&mut self, dt: f32) -> usize {
        let entry = self.advance_entry(dt);
        self.timeline[entry].0
    }

    /// Like `advance`, but returns the timeline ENTRY index — placed
    /// objects keep per-entry data (the authored mirror flag) that a
    /// bare frame index cannot carry.
    pub fn advance_entry(&mut self, dt: f32) -> usize {
        if self.timeline.is_empty() {
            self.entry = 0;
            return 0;
        }
        let total = self.cycle_seconds().max(1e-4);
        let moved = self.clock + dt;
        self.clock = match self.cycle_back() {
            // A state that wrote "these rows again" plays its whole row
            // list once, on the way in, and from then on only the rows
            // it named — the standing frames of a death do not come back
            // after the parachute opened.
            Some((_, _, prefix, span)) => {
                let span = span.max(1e-4);
                if moved < total { moved } else { prefix + (moved - total) % span }
            }
            None if self.loops() => moved % total,
            None => moved.min(total),
        };
        let step = self.uniform_step();
        let last = self.timeline.len() - 1;
        let mut acc = 0.0;
        let mut entry = 0;
        for (i, (_, d)) in self.timeline.iter().enumerate() {
            acc += step.unwrap_or_else(|| self.row_seconds(*d));
            entry = i;
            if self.clock < acc || i == last {
                break;
            }
        }
        self.entry = entry;
        entry
    }

    #[cfg(test)]
    fn clock(&self) -> f32 {
        self.clock
    }
}

impl Default for Animator {
    fn default() -> Self {
        Self::new()
    }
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
    /// (`A_RZUT_UP`, `seq=i`) is the same ask on air and is not run yet.
    Throw,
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
}

pub struct Lion {
    /// Foot position (the sprite anchor), world pixels, y down.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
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
    climb_px_per_s: f32,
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
    /// `A_KILOF_PR` with the pickaxe): `Some(tool)` while the tool key
    /// is down, that tool is in his hand, and the level has neither a
    /// stone nor a rock here to work. See `Action::Wind` and
    /// `start_wind`.
    wind_tool: Option<ItemKind>,
    /// True only on ticks where a grip actually MOVES the body: the
    /// climb pose advances hand-over-hand while climbing and freezes —
    /// hanging on still must not cycle the animation.
    climbing_moving: bool,
    /// Ticks left of the climb-out rise (`LIFT_SPEED`): a straight
    /// vertical move over the top edge with the pose held, then the
    /// ordinary step resumes.
    lift_ticks: i64,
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
    /// Ticks left of the throw (`A_RZUT`, `BY_TIME`), and the ticks of it
    /// already played. The caller watches `throw_done` for the row the art
    /// lets go at: the fruit is released at the row where his hand is
    /// open and empty, never at the first row of the gesture. See
    /// `start_throw`.
    throw_ticks: i64,
    throw_done: i64,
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
/// caller builds the kit once per level at load (see `main.rs::FightKit`)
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
    /// The authored box, normalized (x1,y1) bottom-left-free: x1<x2 and
    /// y1<y2, world pixels, y down.
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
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
    /// Extra boxes on the same water, as `[x1,y1,x2,y2]` with `y1<y2`.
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
        let (x1, x2) = (rect[0].min(rect[2]) as f32, rect[0].max(rect[2]) as f32);
        let (y1, y2) = (rect[1].min(rect[3]) as f32, rect[1].max(rect[3]) as f32);
        Self {
            x1,
            y1,
            x2,
            y2,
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
        self.extra[self.n_extra] = [
            left.min(right),
            crest.min(pool) - BODY_TOP,
            left.max(right),
            crest.max(pool),
        ];
        self.n_extra += 1;
        true
    }

    /// Whether the LEVEL's own box contains the body at `x`, `feet_y`. The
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
    fn region_at(&self, x: f32, feet_y: f32) -> bool {
        let (px, py) = (x, feet_y - BODY_TOP / 2.0);
        px >= self.x1 && px <= self.x2 && py >= self.y1 && py <= self.y2
    }

    /// Whether one of the engine's fall columns takes the body at `x`,
    /// `feet_y` — see `Self::push_column` for the box and why it is lifted.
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
    fn column_at(&self, x: f32, feet_y: f32, leaping: bool) -> bool {
        if leaping {
            return false;
        }
        let (px, py) = (x, feet_y - BODY_TOP / 2.0);
        self.extra[..self.n_extra]
            .iter()
            .any(|[x1, y1, x2, y2]| px >= *x1 && px <= *x2 && py >= *y1 && py <= *y2)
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
    fn carries_to(&self, x: f32, feet_y: f32) -> Option<f32> {
        let (px, py) = (x, feet_y - BODY_TOP / 2.0);
        if px >= self.x1 && px <= self.x2 && py >= self.y1 && py <= self.y2 {
            return None;
        }
        self.extra[..self.n_extra]
            .iter()
            .find(|[x1, y1, x2, y2]| px >= *x1 && px <= *x2 && py >= *y1 && py <= *y2)
            .map(|&[_x1, _y1, _x2, y2]| y2)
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
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub end_y: f32,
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
    /// over the clock those rows run at (`px_per_s`; 0 = this level has
    /// no climb art to measure, and the climb falls back to the record's
    /// own climbing pace).
    ///
    /// The pace belongs to the caller because the pose belongs to the
    /// caller: the game picks `A_WSP` or `A_WSP_LIN` by which kind is
    /// gripped, and the body may only rise as far as those frames pull
    /// themselves up (the user, 2026-11-30: "animation of clawling is to
    /// slow" — at 150 px/s he passed his own hands twice over).
    pub fn set_climb(&mut self, zone: Option<ClimbZone>, px_per_s: f32) {
        self.climb = zone;
        self.climb_px_per_s = if px_per_s > 0.0 { px_per_s } else { CLIMB_PACE_FALLBACK_PX_PER_S };
    }

    /// The climb's rise per physics tick.
    fn climb_px_per_tick(&self) -> f32 {
        self.climb_px_per_s * PHYS_DT
    }

    /// Which climb pose the current climb draws (rope vs ladder).
    pub fn climbing_rope(&self) -> bool {
        self.climbing_rope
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
        let Some(z) = self.chisel else {
            return false;
        };
        if self.facing != Facing::Right || !self.grounded() {
            return false;
        }
        let (px, py) = (self.x, self.y - BODY_TOP / 2.0);
        px >= z.x1 && px <= z.x2 && py >= z.y1 && py <= z.y2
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
        let Some(z) = self.chisel else {
            return false;
        };
        if self.chisel_ticks > 0 || !self.chisel_here() || z.pass_ticks <= 0 {
            return false;
        }
        if self.diving() || self.pry_ticks > 0 || self.throwing() || self.climbing {
            return false;
        }
        self.chisel_ticks = z.pass_ticks;
        self.vx = 0.0;
        self.vy = 0.0;
        true
    }

    // ---- the tool held out at nothing (A_KAMIEN_PR / A_KILOF_PR) ------
    //
    /// The tool key answered by nothing: `A_KAMIEN_PR` with the stick in
    /// hand, `A_KILOF_PR` with the pickaxe. Both are raised by the level's
    /// own script from `[A_DRAP]` — standing still — with the tool's own
    /// key word and NOTHING else:
    ///
    /// ```text
    /// [A_DRAP] A_KAMIEN(1)   = K_FIRE,AC_STONE,K_F3     the stone answers
    /// [A_DRAP] A_KAMIEN_PR(1)= K_FIRE,         K_F3     nothing there
    /// [A_DRAP] A_KILOF(1)    = K_FIRE,AC_KILOF,K_F4     the rock answers
    /// [A_DRAP] A_KILOF_PR(1) = K_FIRE,         K_F4     nothing there
    /// ```
    ///
    /// So the wind-up is not this engine's courtesy: it is the record's
    /// own second answer to the same press, and the tool condition is
    /// written on it (`K_F3`/`K_F4`) — a machete in hand, or no tool at
    /// all, raises neither, exactly as pressing here does nothing for
    /// them. Both are refused off the ground and off a climb: their
    /// raiser is the standing state, and their records name no air or
    /// grip variant. What the pose is, its rows say: `0,300 1,300 2,300
    /// 3,300 2,300 1,300 0,300` on the real gesture's own sheet — he
    /// lifts the tool out toward what is not there, and the list ends
    /// back at frame 0, the tool held out. The caller plays it once and
    /// holds that last row while the key stays down; `end_wind` and the
    /// key's own release are the only ways out.
    pub fn start_wind(&mut self, tool: ItemKind) -> bool {
        if !matches!(tool, ItemKind::Stick | ItemKind::Pickaxe) {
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
        // His own feet: the state is planted work, like the gesture it
        // stands in for.
        self.vx = 0.0;
        true
    }

    /// Whether he is standing there with a tool out in his hand.
    pub fn wind_tool(&self) -> Option<ItemKind> {
        self.wind_tool
    }

    /// The tool out of his hand: the wind-up's second authored exit,
    /// `A_KAMIEN_PR(1)=!K_F3` and `A_KILOF_PR(1)=!K_F4`. The caller owns
    /// the kit, so it calls this when the tool is spent or cycled away;
    /// the first exit, `!K_FIRE`, is read from the key in `step`.
    pub fn end_wind(&mut self) {
        self.wind_tool = None;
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
        let Some(w) = self.water else { return false };
        // The states that raise `A_WPAD` are his walking, jumping and
        // falling ones — his fight states and the hit reaction do not
        // (the script simply never writes that raiser for them), so
        // attacking or reeling over the water stays dry.
        if self.diving()
            || self.pry_ticks > 0
            || self.throwing()
            || self.climbing
            || self.fighting()
            || self.hurting()
        {
            return false;
        }
        if w.dive_ticks <= 0 || w.exit_ticks <= 0 {
            return false;
        }
        self.dive_ticks = w.dive_ticks;
        self.exit_len = w.exit_ticks;
        self.exit_ticks = 0;
        self.dive_done = 0;
        self.dive_carry_to = w.carries_to(self.x, self.y);
        // `AC_ONAIR` is the ground query FAILING, so a dive is never an
        // attachment: the feet hold nothing until both states are over.
        self.grounding = None;
        self.launched = false;
        self.launch_vx = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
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
        let cost = if self.dive_paid {
            0.0
        } else {
            WATER_DIVE_DAMAGE
        };
        self.dive_paid = cost > 0.0;
        self.energy = (self.energy - cost).max(0.0);
        log::info!(
            "the lion goes into the water at ({:.0},{:.0}) facing {:?}{}{}",
            self.x,
            self.y,
            self.facing,
            match self.dive_carry_to {
                Some(to) => format!(", down the column to the pool at y={to:.0}"),
                None => String::new(),
            },
            if cost > 0.0 {
                format!(": energy {:.0}", self.energy)
            } else {
                String::new()
            }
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
        self.vx = 0.0;
        self.vy = 0.0;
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
        if ticks <= 0 || self.departure_ticks > 0 || self.departed {
            // No rows: the life is simply spent. And the level's own
            // ending outranks a lost life — a zero-energy win is won,
            // and the departure holds the body (its rows say `lock`).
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
        self.vx = 0.0;
        self.vy = 0.0;
    }

    /// Whether a spent life is still deflating.
    pub fn deflating(&self) -> bool {
        self.death_ticks > 0
    }

    /// `A_DEAD(33)=|K_ANY` — the state's own named way out is any key
    /// at all. A skip ends the deflation; the next life is asked to
    /// run right away.
    pub fn skip_deflation(&mut self) {
        self.death_ticks = 0;
        self.death_runs = 0;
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

    /// Whether the departure is running right now.
    pub fn departing(&self) -> bool {
        self.departure_ticks > 0
    }

    /// Whether the level is over: its ending state has played out.
    pub fn departed(&self) -> bool {
        self.departed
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
            || self.vx.abs() > WALK_EPS
            || sit_rows <= 0
            || end_rows <= 0
        {
            return false;
        }
        self.walkman = Some(Walkman::Sitting(sit_rows));
        self.walkman_end_rows = end_rows;
        // `F=0,0` on every row of all three states: nothing pushes him,
        // and he was standing still when the state was armed.
        self.vx = 0.0;
        log::info!("the lion sits down and takes out his radio");
        true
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
            Some(Walkman::Playing(t)) => t,
            _ => 0,
        }
    }

    /// Start the tool gesture: `ticks` is how long the authored state
    /// runs (its row list at its own pacing), so the caller that read
    /// the rows owns the timing. Only a lion standing still on the
    /// ground can begin one, and one gesture cannot be started twice.
    pub fn start_pry(&mut self, ticks: i64) -> bool {
        if self.pry_ticks > 0 || self.throwing() || !self.grounded() || self.climbing || ticks <= 0
        {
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

    /// Let go with what he is carrying: the rows run with the feet
    /// planted, and the caller watches `throw_done()` for the row that
    /// opens the hand. Asked for on air it is refused — his script keeps
    /// a separate record for that (`A_RZUT_UP`, `seq=i`), and its own
    /// exits hand the ground pose straight to `A_FALL_DOWN` the moment
    /// it is on air.
    pub fn start_throw(&mut self, rows: i64) -> bool {
        if self.throw_ticks > 0
            || self.pry_ticks > 0
            || self.hit_ticks > 0
            || self.fighting()
            || self.diving()
            || self.diving_out()
            || self.departing()
            || self.chiselling()
            || self.climbing
            || !self.grounded()
            || rows <= 0
        {
            return false;
        }
        self.throw_ticks = rows;
        self.throw_done = 0;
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
            || spec.blows.first().is_none_or(|b| b.atk_ticks <= 0)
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
        self.fight_end = if spec.variant == FightVariant::Up {
            0
        } else {
            spec.end_ticks
        };
        self.fight_end_len = self.fight_end;
        self.fight_blows = spec.blows.clone();
        self.fight_cycle = spec.cycle_replay.clone();
        self.fight_blow = 0;
        self.fight_blow_runs = 1;
        self.arm_blow();
        self.fight_id += 1;
        if spec.variant != FightVariant::Up {
            self.vx = 0.0;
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
            self.fight_cycle
                .clone()
                .or_else(|| self.fight_blows.get(self.fight_blow).cloned())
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
        self.fight_phase == 0 && self.tick - self.fight_press_tick <= FIGHT_BUFFER_TICKS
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
        self.fight_chain
            && (self.fight_press_tick != NEVER || (raw_use_held && self.fight_chain_hold))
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
        let Some((_, _, px)) = self
            .fight_pull
            .iter()
            .find(|(from, to, _)| {
                self.fight_elapsed >= *from && self.fight_elapsed <= *to
            })
        else {
            return;
        };
        let carried = *px * if self.facing == Facing::Right { 1.0 } else { -1.0 };
        if self.vx.abs() < carried.abs() {
            self.vx = carried;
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
        self.fight_phase == 1
            && self.fight_windows.iter().any(|(a, b)| {
                self.fight_elapsed >= *a && self.fight_elapsed <= *b
            })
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
        self.chisel_ticks
            .max(self.pry_ticks)
            .max(self.dive_ticks)
            .max(self.exit_ticks)
            .max(0)
    }

    /// Take a hit from the side of the world at `from_x`: energy down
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
    /// answered as anywhere else — the reaction, its blink, and its own
    /// window and no longer (the user, 2026-12-01: "this behavious
    /// should only touch case when item is used in proper places, using
    /// it in air not giving effect of immortality nor cancel
    /// blinking").
    pub fn hit_from(&mut self, from_x: f32, dmg: f32, len_ticks: i64) -> bool {
        if self.hurt_cd > 0.0 {
            return false;
        }
        self.energy = (self.energy - dmg).max(0.0);
        // The IMMUNITY is the animation his body is IN: the reaction's
        // own rows when the reaction can play, and the rest of the climb
        // or the plunge when one of THOSE keeps the body — a pickaxe
        // pull up the rock outlasts the reaction's rows, and the player
        // asked for that climb to be his i-frame window (the user,
        // 2026-12-01: "for whole animation character should have
        // i-frame(be immortal)").
        self.hurt_cd = len_ticks.max(self.holds_body_ticks()).max(1) as f32 * PHYS_DT;
        // The BLINK is not the same window there. A ladder, a rope, the
        // ground: it ends with the immunity, at the reaction's own rows,
        // as ever. At the rock and at the boulder his tool pose is the
        // only thing on screen, and the player asked for that pose and
        // nothing over it: the blink goes. Under water the pose is his
        // own and holds no other signal, so there the window is still
        // shown (`holds_body_ticks`).
        self.blink_cd = if self.chisel_ticks > 0 || self.pry_ticks > 0 {
            0.0
        } else {
            self.hurt_cd
        };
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
        self.hit_ticks = len_ticks.max(1);
        let away = if self.x - from_x > 0.5 {
            1.0
        } else if self.x - from_x < -0.5 {
            -1.0
        } else {
            // Dead on top of the striker: thrown off the way he faces.
            match self.facing {
                Facing::Right => -1.0,
                Facing::Left => 1.0,
            }
        };
        self.vx = away * HIT_IMPULSE_X;
        self.vy = -HIT_IMPULSE_UP;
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
    pub fn set_energy(&mut self, v: f32) {
        self.energy = v.clamp(0.0, ENERGY_AT_START);
    }

    /// The balloon's own rule: `+32`, clamped to the full 100, and
    /// skipped outright at full energy — the reference build's shipped
    /// pickup path (PR-536). Returns whether the number moved.
    pub fn heal(&mut self, amount: f32) -> bool {
        if self.energy >= ENERGY_AT_START {
            return false;
        }
        self.energy = (self.energy + amount).min(ENERGY_AT_START);
        true
    }

    pub fn out_of_energy(&self) -> bool {
        self.energy <= 0.0
    }

    /// A life that starts again starts as the level began: energy back
    /// to the start value, the hit grace cleared. The caller spends a
    /// life first — this only refills the number the HUD's head shows.
    pub fn restore_energy(&mut self) {
        self.energy = ENERGY_AT_START;
        self.hurt_cd = 0.0;
        self.blink_cd = 0.0;
    }

    /// True while the grip is actually moving the body — the climb
    /// animation advances only on these ticks (see `climbing_moving`).
    pub fn climbing_moving(&self) -> bool {
        self.climbing_moving
    }

    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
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
            climb: None,
            climbing: false,
            climbing_rope: false,
            climb_px_per_s: CLIMB_PACE_FALLBACK_PX_PER_S,
            wind_tool: None,
            climbing_moving: false,
            chisel: None,
            chisel_ticks: 0,
            chisel_chop: false,
            lift_ticks: 0,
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
            energy: ENERGY_AT_START,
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
        }
    }

    /// External launch (a catapult fling): override vertical velocity
    /// and leave the ground. Jump-cut and grace stamps are neutralized
    /// so the fling cannot be cut or chained into a coyote jump.
    pub fn launch(&mut self, speed: f32, drift_x: f32) {
        self.vy = -speed;
        self.vx = drift_x;
        self.launch_vx = drift_x;
        // A fling is not a jump (`Water::takes` reads the difference).
        self.in_jump = false;
        // Turn toward the throw's target (a catapult aims at the
        // ladder on its left); the player can still steer mid-arc.
        if drift_x < 0.0 {
            self.facing = Facing::Left;
        } else if drift_x > 0.0 {
            self.facing = Facing::Right;
        }
        self.grounding = None;
        self.jump_cut = true;
        self.launched = true;
        self.last_ground_tick = NEVER;
        self.last_press_tick = NEVER;
    }

    pub fn respawn(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.grounding = None;
        self.launched = false;
        self.launch_vx = 0.0;
        self.climbing = false;
        self.climbing_moving = false;
        self.lift_ticks = 0;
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

    /// Whether this body has fallen past the line its own level puts out
    /// of the world (`LevelInfo::death_line`). It is NOT the bottom of the
    /// picture: the level's own backdrop ends 500 px above it, so a body
    /// leaves what the player can see and keeps falling for half a screen
    /// before the level answers — which is what makes a pit read as a pit
    /// instead of a blink.
    pub fn fell_out_of_the_world(&self, line: f32) -> bool {
        self.y > line
    }

    pub fn action(&self) -> Action {
        if self.death_ticks > 0 {
            Action::Death
        } else if self.departure_ticks > 0 || self.departed {
            Action::Departure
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
            Action::Throw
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
        } else if self.grounded() && self.up_intent && self.vx.abs() <= WALK_EPS {
            Action::LookUp
        } else if self.grounded() && self.down_intent && self.vx.abs() <= WALK_EPS {
            Action::LookDown
        } else if !self.grounded() {
            Action::Air
        } else if self.vx.abs() > WALK_EPS {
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
            log::debug!(
                "a wall at {face:.0} stops him at ({:.0},{:.0})",
                self.x,
                self.y
            );
            self.walled_at = face;
        }
    }

    /// One fixed physics tick. Order follows the `platformer` skill's
    /// feel core: stamps → climb/jump → release cut → gravity → move.
    pub fn step(&mut self, input: &StepInput, terrain: &Terrain, world_w: f32) {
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

        // The tool held out at nothing ends on the live key, exactly as
        // its record writes it: `A_KAMIEN_PR(1)=!K_FIRE` and
        // `A_KILOF_PR(1)=!K_FIRE` — the moment the tool key is let go he
        // is standing normally again. Its other named exit, the tool out
        // of his hand (`!K_F3`/`!K_F4`), is the caller's (`end_wind`).
        // Losing the ground ends it too: these two states are raised out
        // of `[A_DRAP]`, standing still, and neither names an air form.
        if self.wind_tool.is_some() && (!raw_use_held || !self.grounded()) {
            self.wind_tool = None;
        }

        // The departure (`A_ODLOT`, `seq=end`) — the level's ending, and
        // the only state of his that no key of his own raises. Its rows
        // say what it is: `lock` on every row until the `unlock` at row
        // 20, `G=0,0` and `T=30,30`, so no part of the platformer is
        // running — the body here is being carried, and it has one way
        // out, its own length (`A_DEAD(32)=AC_BREAK_NEXT`).
        if self.departure_ticks > 0 {
            self.departure_ticks -= 1;
            self.vx = 0.0;
            self.vy = 0.0;
            if self.departure_ticks == 0 {
                self.departed = true;
            }
            return;
        }
        if self.death_ticks > 0 {
            // The deflation, at the same law as the departure: the
            // rows run, the body does nothing, and the record's own
            // exit (`AC_TIME` at the row the caller counted) is the
            // tick the next life is asked to run. His picture during
            // it is the black cut, not the world — what moves there is
            // the cut's own framing (`main::death_screen_sprites`).
            self.death_ticks -= 1;
            self.death_runs += 1;
            self.vx = 0.0;
            self.vy = 0.0;
            return;
        }
        if self.departed {
            // His state ends in `A_DEAD`, which in the shipped script is
            // where the level stops asking about him. ENGINE LAW: this
            // engine has no end-of-level to hand him to (see ROADMAP),
            // so the answer is that nothing is asked of him any more —
            // no input, no gravity, no grip. What stays on screen is the
            // last frame of the `end` sheet: the two of them, gone.
            return;
        }

        // In the water: `A_WPAD`, then the `A_WYJSCIE` it hands to. Both
        // are `F=0,0 G=0,0` with their rows under `lock`, so the laws of
        // the platformer are simply not running — no gravity, no walk, no
        // jump, no grip; the body stays where the trigger found it and
        // the art plays its rows. Neither state has any way out but its
        // own length (`AC_BREAK_NEXT`), and the one that ends hands to
        // `A_DRAP` — which is what this engine's ordinary ground state
        // already draws. The caller applies the exit state's commands.
        if self.dive_ticks > 0 {
            self.dive_ticks -= 1;
            self.dive_done += 1;
            // Taken in by one of the engine's columns, the body goes down
            // with that column's water until it reaches the pool; taken in
            // by the level's own region it holds, exactly as the states'
            // `lock` rows and their `G=0,0` say. See `Water::carries_to`.
            if let Some(to) = self.dive_carry_to {
                self.y = if self.y < to {
                    (self.y + COLUMN_CARRY_PX_PER_S * PHYS_DT).min(to)
                } else {
                    self.y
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
                if let Some((px, py)) = self.water.and_then(|w| w.exit_pos) {
                    // The authored point is at the left edge of the pool,
                    // over water: the level's own ground lines do not reach
                    // there — the bank's polyline ends at (984,686), 36 px
                    // to the left — and the state's frames are the lion
                    // hauling himself out. ENGINE READING: stand him on the
                    // nearest authored ground; if the level's ground is not
                    // that close, `pos` is applied exactly as written and
                    // physics answers the rest.
                    let (sx, sy) = match terrain.nearest_surface(px, py, EXIT_GROUND_REACH) {
                        Some((gx, gy)) if (gx - px, gy - py) != (0.0, 0.0) => {
                            log::info!(
                                "A_WYJSCIE's exit ({px:.0},{py:.0}) has no ground at its own x: standing on the authored bank at ({gx:.0},{gy:.0})"
                            );
                            (gx, gy)
                        }
                        _ => {
                            log::info!("A_WYJSCIE puts the lion at its authored exit ({px:.0},{py:.0})");
                            (px, py)
                        }
                    };
                    self.x = sx;
                    self.y = sy;
                }
                // That state's other command is the turn: `A_WYJSCIE`
                // writes `ldir`, and the way out always leaves him facing
                // left — the level's near bank is the only ground its own
                // lines reach from that point. `A_WPAD`, the fall in,
                // writes no direction at all and keeps whichever way he was
                // going: see `Water::exit_left`.
                if self.water.is_some_and(|w| w.exit_left) {
                    self.facing = Facing::Left;
                }
            }
            return;
        }
        if self.exit_ticks > 0 {
            self.exit_ticks -= 1;
            self.dive_done += 1;
            if self.exit_ticks == 0 {
                // Both water states are over: the next body of water he
                // is taken into asks for its own cost. See `dive_paid`.
                self.dive_paid = false;
            }
            return;
        }

        // Cutting holds in the rock (`A_KILOF`). Like the water states this
        // one runs `F=0,0 G=0,0`: the platformer's laws are not running,
        // and the motion is entirely in the rows — `10,300,m 9,-40`, which
        // the caller carries from the manifest as `ChiselZone::step`. The
        // state's own rows loop (`1,300,GOTO_REL 3`) and its last row
        // reads `AC_RECT,K_GEN1` against the `RECT` band the level places
        // at the top of the rock; what follows that exit in the script is
        // `A_JUMP_S(2)=AC_BREAK_NEXT`, the hop out. ENGINE READING: the
        // loop runs until his feet reach that band — that is the level's
        // own test, at this engine's clock for the rows, and the
        // displacement of one pass spread across the pass instead of in
        // one jump at its row. Nothing here chooses the height, the step
        // or the exit.
        if self.chisel_ticks > 0 {
            let Some(z) = self.chisel else {
                // The place was withdrawn mid-climb; a `CHECK_ALL` state
                // with nothing to answer it ends, like every other.
                self.chisel_ticks = 0;
                return;
            };
            let pass = z.pass_ticks as f32;
            self.x += z.step.0 / pass;
            self.y += z.step.1 / pass;
            self.chisel_ticks -= 1;
            // The blow of this pass: the tick at which the animator is on
            // the row the state's `m` word commands the lift — fully
            // extended into the rock, which is what the player sees hit.
            // The clamp only keeps an out-of-range zone honest; the
            // loader clamps `chop` inside the pass.
            let into_pass = z.pass_ticks - 1 - self.chisel_ticks;
            if into_pass == z.chop_ticks.clamp(0, z.pass_ticks - 1) {
                self.chisel_chop = true;
            }
            if self.y <= z.end_y {
                self.chisel_ticks = 0;
                // `A_JUMP_S`: his own jump, and the only way out the
                // state has at the top. Physics resumes; the ledge the
                // level draws there answers the landing.
                self.grounding = None;
                self.vy = -JUMP_VELOCITY;
                self.in_jump = true;
                log::info!(
                    "the lion cuts his way up the rock to ({:.0},{:.0}) and jumps out",
                    self.x,
                    self.y
                );
            } else if self.chisel_ticks == 0 {
                // One pass of the rows done: `GOTO_REL 3`, again — and
                // another pull at the rock, whose blow the next pass will
                // arm at its own `m` word.
                self.chisel_ticks = z.pass_ticks;
            }
            return;
        }

        // The Walkman. All three of its states run `F=0,0 G=0,0`, like the
        // water and the rock: the platformer's laws are not running and
        // the motion is entirely in the rows, so nothing here moves him.
        // Two things end the wait, and both are the player's — a key of
        // any kind stands him up (the reading of the state's own `|K_ANY`,
        // and the only one that cannot trap him in a pose the level gave
        // no length to), and being hit hands him to `A_DOSTAL`, the
        // reaction every one of his states raises. Canceling into the
        // stand-up rather than out of the pose is his art's doing: the
        // frames he is on have him sitting, and the only ones that put him
        // back up are `[A_BOR_END]`'s.
        if let Some(phase) = self.walkman {
            let asked_to_go = input.push != 0
                || input.up
                || input.down
                || input.jump_pressed
                || input.use_pressed
                || input.use_held
                || input.throw_pressed
                || input.equip_pressed;
            self.walkman = if self.hit_ticks > 0 || !self.grounded() {
                None
            } else {
                match phase {
                    Walkman::Sitting(_) if asked_to_go => {
                        Some(Walkman::Ending(self.walkman_end_rows))
                    }
                    Walkman::Sitting(1) => Some(Walkman::Playing(0)),
                    Walkman::Sitting(t) => Some(Walkman::Sitting(t - 1)),
                    Walkman::Playing(_) if asked_to_go => {
                        log::debug!("the radio is put away because he asked");
                        Some(Walkman::Ending(self.walkman_end_rows))
                    }
                    Walkman::Playing(t) => Some(Walkman::Playing(t + 1)),
                    Walkman::Ending(1) => None,
                    Walkman::Ending(t) => Some(Walkman::Ending(t - 1)),
                }
            };
            return;
        }

        // Being hit (`A_DOSTAL`) is counted here; the laws below keep
        // running through it — the state writes its own gravity pair
        // (`G=-50,55`), which this engine's laws approximate — and the
        // throw-back (`I -320,-250`) was already applied by `hit_from`.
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

        // Fighting: the state's own row list runs at the caller's
        // clock (the windows it armed were converted at the same one),
        // and its authored end follows the attack. The pose is planted
        // — feet set, no walk, no look-up — except the `_UP` variants,
        // which are the air poses and let the air body be. Three things
        // answer out of it:
        //
        // * a press of the attack key made inside a swing is remembered
        //   and answered at the row where one blow ends and its next
        //   begins — by the NEXT blow the state's rows write, or, when
        //   the state raises itself on a press (`FightSpec::
        //   chain_on_press`), by one more blow cycling the state's own
        //   blows in order; only a state that chains into nothing
        //   further keeps the press for `FIGHT_BUFFER_TICKS` after the
        //   chain, which is the same shape as the jump buffer below;
        // * the jump key and a step back away from the pose are answered
        //   by the player rather than the pose (`fight_gives_way`);
        // * and nothing else: the keys do not steer him while the pose
        //   runs, so a swing cannot be walked sideways.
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
                            self.fight_blow =
                                (self.fight_blow + 1) % self.fight_blows.len();
                            self.fight_blow_runs += 1;
                            self.fight_press_tick = NEVER;
                            self.arm_blow();
                            // A new blow may strike the same creature again;
                            // a new swing is exactly what that means.
                            self.fight_id += 1;
                            if self.fight_variant != FightVariant::Up {
                                self.vx = 0.0;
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
            },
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
                        self.vx = 0.0;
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
            },
            _ => {}
        }

        // Working on something with a tool in hand (`A_KAMIEN`): the
        // authored state is `BY_TIME` — the gesture runs its rows while
        // the feet stay planted at the stone. No walk, no jump, no
        // look-up; losing the ground ends it, as every `CHECK_ALL`
        // state does. The caller watches `pry_done` for the moment the
        // work is actually done.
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
        let input = if self.pry_ticks > 0 && self.grounded() && !self.climbing {
            self.pry_ticks -= 1;
            self.pry_done += 1;
            &planted
        } else if self.throw_ticks > 0 && self.grounded() && !self.climbing {
            // His arm is out and his feet are planted: the same
            // neutrality as the stone gesture. Losing the ground ends it
            // (`CHECK_ALL`), and the fruit was never let go.
            self.throw_ticks -= 1;
            self.throw_done += 1;
            &planted
        } else if self.hit_ticks > 0 || self.fighting() {
            // The hit throws the body and the attack plants the feet:
            // while either runs, the keys do not steer the lion. His
            // script says the same — the reaction is raised over every
            // state, and a fight state has no walk or jump in it.
            if self.fight_phase == 1
                && self.fight_variant != FightVariant::Up
                && self.grounded()
            {
                self.vx = 0.0;
            }
            &planted
        } else if self.wind_tool.is_some() {
            // Standing there with the tool out: planted work, like the
            // gesture it stands in for — no walk, no jump, no look-up.
            // His records for these two states name no arrow key and no
            // jump among their exits at all, only the key let go and the
            // tool out of his hand, so the keys may not steer him here.
            &planted
        } else {
            self.pry_ticks = 0;
            self.throw_ticks = 0;
            // A gesture that is over keeps no row count: the count is
            // the caller's way of watching a live one, and a stale value
            // must never look like a release row.
            self.throw_done = 0;
            input
        };

        // Climb-pose bookkeeping: the pose advances only while the
        // grip actually moves.
        self.climbing_moving = false;
        self.up_intent = input.up;
        self.down_intent = input.down;

        // The climb-out rise (top mount): a plain straight rise with
        // the pose held, no animation; then ordinary physics resumes,
        // landing on the top platform — or falling if there is none.
        if self.lift_ticks > 0 {
            self.lift_ticks -= 1;
            self.y -= LIFT_SPEED * PHYS_DT;
            if self.lift_ticks == 0 {
                self.climbing = false;
            }
            return;
        }

        // Ladder / rope climbing: the caller offers the rung column of
        // an extended gadget via `set_climb`. Grab it with up/down and
        // the ordinary laws swap for a steady hand-over-hand slide — one
        // pull per cycle of the pose that draws it, body gripped to the
        // column, no gravity — and holding still means hanging on. Let
        // go, walk off, or reach either end
        // and the platformer step resumes (the ladder ends sit ON the
        // floor/platform lines, so release there means standing).
        if let Some(z) = self.climb {
            // Same generous window the game used to OFFER the climbable
            // (see `climb_zone`): the grip then draws the body onto the
            // rung column, so a slightly-off stance still catches.
            let in_x = self.x > z.left - 18.0 && self.x < z.right + 18.0;
            let in_y = self.y > z.top - 6.0 && self.y - 56.0 < z.bottom + 6.0;
            let at_top = self.y <= z.top + 0.5;
            let at_bottom = self.y >= z.bottom - 0.5;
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
                self.vy = -JUMP_VELOCITY * 0.7;
                self.grounding = None;
                self.jump_cut = false;
                self.in_jump = true;
                self.last_press_tick = NEVER;
            } else if self.climbing && at_top && input.up {
                // Reaching the TOP while still pushing up ends the
                // climb: a climb-out — the plain little rise over the
                // edge (see `LIFT_SPEED`), pose held, no exit
                // animation. Normal physics resumes right after: the
                // lion lands on the platform the ladder tops into (the
                // ends sit exactly on its line), or falls if there is
                // nothing there.
                self.lift_ticks = LIFT_TICKS;
            } else if self.climbing && (at_top || at_bottom) && input.dir != 0 {
                // At either end, walking off steps onto that floor —
                // the ladder ends sit exactly on its floor line.
                self.climbing = false;
            } else {
                // Grab intent — with two exceptions. Near the TOP of an
                // extended ladder, Up never (re)grabs: the climb-out
                // already got him there, and this keeps its fall from
                // re-gripping itself into a bounce. And the grip does not
                // take him back while a hop he just left it for is still
                // RISING: his Up key is still down the whole way up, and
                // without this he is back on the rung the tick after he
                // let go, which reads as a jump that never happened.
                let rising_off = self.in_jump && self.vy < 0.0;
                let wants = (input.up || input.down)
                    && self.lift_ticks == 0
                    && !rising_off
                    && !(input.up && self.y <= z.top + STEP_TOL);
                if in_x && in_y && (wants || self.climbing) {
                    if !self.climbing {
                        // …and the pace it is taken at, because that is the
                        // one number of a climb a player can feel and the
                        // one this engine derives (from the prop's art and
                        // the record's own climb), so a report of a climb
                        // being too fast or slow has to be checkable.
                        log::info!(
                            "lion gripping the {} at ({:.0},{:.0}) at {:.0} px/s",
                            if z.rope { "rope" } else { "ladder" },
                            self.x,
                            self.y,
                            self.climb_px_per_s
                        );
                    }
                    self.climbing = true;
                    self.climbing_rope = z.rope;
                    self.grounding = None;
                    self.launched = false;
                    self.launch_vx = 0.0;
                    self.in_jump = false;
                    self.vx = 0.0;
                    let center = (z.left + z.right) * 0.5;
                    self.x = approach(self.x, center, 400.0 * PHYS_DT);
                    let dir = if input.up {
                        -1.0
                    } else if input.down {
                        1.0
                    } else {
                        0.0
                    };
                    let y_before = self.y;
                    self.y = (self.y + dir * self.climb_px_per_tick()).clamp(z.top, z.bottom);
                    self.climbing_moving = (self.y - y_before).abs() > 0.001;
                    self.prev_jump_held = input.jump_held;
                    return;
                } else {
                    self.climbing = false;
                }
            }
        } else {
            self.climbing = false;
        }

        // Grace-window bookkeeping: refresh coyote only while standing and
        // not rising; latch the press stamp on the press tick.
        if self.grounded() && self.vy >= 0.0 {
            self.last_ground_tick = self.tick;
        }
        if input.jump_pressed {
            self.last_press_tick = self.tick;
        }

        // Buffered/coyote jump: a press inside BUFFER_TICKS is honoured on
        // any tick we are back on (or still on) ground inside COYOTE_TICKS.
        if self.tick - self.last_press_tick <= BUFFER_TICKS
            && self.tick - self.last_ground_tick <= COYOTE_TICKS
        {
            self.vy = -JUMP_VELOCITY;
            self.grounding = None;
            self.jump_cut = false;
            self.in_jump = true;
            // Consume both windows: no double jump on the next tick.
            self.last_press_tick = NEVER;
            self.last_ground_tick = NEVER;
            if !input.jump_held {
                self.vy *= JUMP_CUT;
                self.jump_cut = true;
            }
        }

        // Releasing early while rising cuts the jump (fixed minimum hop).
        if self.prev_jump_held && !input.jump_held && self.vy < 0.0 && !self.jump_cut {
            self.vy *= JUMP_CUT;
            self.jump_cut = true;
        }
        self.prev_jump_held = input.jump_held;

        // Gravity: heavier on the fall, half near the apex while held.
        let mut g = if self.vy > 0.0 { GRAVITY_FALL } else { GRAVITY_RISE };
        if input.jump_held && self.vy.abs() < APEX_THRESHOLD {
            g *= APEX_HANG;
        }
        self.vy = (self.vy + g * PHYS_DT).min(MAX_FALL);

        // Horizontal: accelerate toward the intent (crisper on ground).
        // Inside a launch arc the intent steers around the fling's
        // base speed, so a catapult throw still lands where aimed.
        let thrust = if self.grounded() { RUN_SPEED } else { AIR_INTENT };
        let target_vx = self.launch_vx + input.dir as f32 * thrust;
        let accel = if self.grounded() { GROUND_ACCEL } else { AIR_ACCEL };
        self.vx = approach(self.vx, target_vx, accel * PHYS_DT);
        match input.dir {
            d if d < 0 => self.facing = Facing::Left,
            d if d > 0 => self.facing = Facing::Right,
            _ => {}
        }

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

        // Horizontal move, then surface follow or fall.
        let prev_y = self.y;
        let next_x = (self.x + self.vx * PHYS_DT).clamp(BODY_HALF, world_w - BODY_HALF);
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
        match terrain.wall_ahead(self.x, next_x, BODY_HALF, self.y - BODY_TOP, self.y) {
            Some(wx) if next_x > self.x => {
                self.x = wx - BODY_HALF;
                self.vx = 0.0;
                self.met_a_wall(wx);
            }
            Some(wx) => {
                self.x = wx + BODY_HALF;
                self.vx = 0.0;
                self.met_a_wall(wx);
            }
            None => {
                self.x = next_x;
                self.walled_at = NO_WALL;
            }
        }

        if self.grounding.is_some() {
            match terrain.support(self.x, prev_y, STEP_TOL) {
                // Slope follow / small steps: snap the feet onto the
                // surface within tolerance and stay grounded.
                Some((s, y)) => {
                    self.grounding = Some(s);
                    self.y = y;
                    self.vy = 0.0;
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
            self.y += self.vy * PHYS_DT;
            if self.vy > 0.0
                && let Some((s, y)) = terrain.surface_below(self.x, prev_y - 0.01, self.y)
            {
                self.y = y;
                self.vy = 0.0;
                self.grounding = Some(s);
                self.launched = false;
                self.launch_vx = 0.0;
                self.in_jump = false;
            }
        }

        // Into the water. The lion's own states carry this, not the
        // level: seven of them (`A_WALK`, `A_JUMP`, `A_JUMP_S`,
        // `A_PRE_JUMP`, `A_FALL_DOWN`, `A_TURN`, `A_DRAP`) all declare
        // `A_WPAD(1)=AC_ONAIR,AC_DRECT` — the ground query FAILING and
        // the body inside the level's `DRECT` — and the reference build's
        // reading of that raiser adds the second half of the gate,
        // `[asker+0xc6] > 0`: moving DOWN. In ZARIA.01 the pool is roofed
        // by its own bank shelf and floored by the stones the lion hops
        // across, so what puts a body through that test at the authored
        // box is a HOP THAT MISSES a stone — near side x 985..1114, past
        // the stones x 1184..1340. The caller also offers the columns of
        // the falls that still run (see `Water::extra`), which is what
        // puts the same test at the top of them. The water itself never
        // does anything.
        if let Some(w) = self.water {
            // The level's box keeps its states' gate: the ground query
            // failing and the body moving down.
            let in_the_pool = !self.grounded() && self.vy > 0.0 && w.region_at(self.x, self.y);
            // A fall's column does not: it is water, not a surface, so it
            // takes a body that lands in it and one that stands in it —
            // which is what stops him standing on the head of a fall that
            // runs. A body in the arc of a jump is the exception, and the
            // level's route along the tops of its falls is why.
            let in_a_column = w.column_at(self.x, self.y, self.in_jump);
            if in_the_pool || in_a_column {
                self.start_dive();
            }
        }
    }
}

/// Move `v` toward `target` by at most `max_delta` (constant-accel
/// ramp; shared by the lion and the creatures).
pub fn approach(v: f32, target: f32, max_delta: f32) -> f32 {
    (target - v).abs().min(max_delta).copysign(target - v) + v
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_temporary_support_stands_him_and_a_throw_faces_its_aim() {
        let mut lion = Lion::new(300.0, 610.0);
        assert!(matches!(lion.action(), Action::Air), "unsupported: the flying pose");
        lion.set_temp_ground();
        assert!(lion.grounded(), "a gadget's surface grounds him");
        assert!(matches!(lion.action(), Action::Idle), "grounded: the standing pose");
        lion.launch(420.0, -260.0);
        assert!(matches!(lion.facing, Facing::Left), "the throw turns him toward its target");
        assert!(matches!(lion.action(), Action::Air), "and he flies off it");
    }

    /// ENGINE LAW, not the original's number — the readable data spends
    /// the lion's energy in three places only and none of them is the
    /// water (`WATER_DIVE_DAMAGE`). What is tested is the shape of the
    /// rule: the level's water takes him, the cost is paid for that
    /// taking, and it is paid once however long the plunge runs.
    #[test]
    fn being_taken_into_the_water_costs_him_life_once_per_plunge() {
        let ground = Terrain::from_polylines(&[vec![pt(736, 694), pt(984, 686)]], 700.0);
        let mut pool = Water::from_rect([988, 645, 1340, 750], 30, 5);
        pool.exit_pos = Some((1020.0, 692.0));
        let pool = pool;
        let still = StepInput::default();
        let mut lion = Lion::new(1100.0, 620.0);
        let mut paid = 0.0;
        let mut before = lion.energy();
        let mut dived = false;
        for _ in 0..120 {
            lion.set_water(Some(pool));
            lion.step(&still, &ground, 2240.0);
            dived |= lion.diving();
            if lion.energy() < before {
                paid += before - lion.energy();
            }
            before = lion.energy();
        }
        assert!(dived, "the level's box took him");
        assert_eq!(paid, WATER_DIVE_DAMAGE, "one cost for one plunge");
        // …and the size is the level's own number for being hurt — the
        // spider, the sep and the rhino all write `damage=10`, and ten is
        // exactly one frame of the ten-frame `hud_energia` face the HUD
        // draws (5 was half a frame and rounded to no frame at all, which
        // is why it read as nothing: the user, 2026-11-30, "falling to
        // water should give demage").
        assert_eq!(
            lion.energy(),
            ENERGY_AT_START - 10.0,
            "one taking moves the meter one whole frame"
        );
    }

    /// The same money at the top of a fall: the column takes him, the
    /// column carries him down to the pool, and the way out runs — one
    /// state's work end to end, so one cost, not one at the crest and
    /// another at the water.
    #[test]
    fn a_fall_takes_him_at_its_head_and_asks_for_its_cost_once() {
        let ground = Terrain::from_polylines(
            &[vec![pt(1322, 283), pt(1460, 284)], vec![pt(736, 694), pt(984, 686)]],
            700.0,
        );
        let mut water = Water::from_rect([988, 645, 1340, 750], 30, 5);
        water.exit_pos = Some((1020.0, 692.0));
        assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0));
        let still = StepInput::default();
        let mut lion = Lion::new(1320.0, 283.0);
        let mut paid = 0.0;
        let mut before = lion.energy();
        let mut carried = false;
        for _ in 0..200 {
            lion.set_water(Some(water));
            lion.step(&still, &ground, 2240.0);
            carried |= lion.diving() && lion.y > 400.0;
            if lion.energy() < before {
                paid += before - lion.energy();
            }
            before = lion.energy();
        }
        assert!(carried, "the column took him at its head and carried him down it");
        assert_eq!(paid, WATER_DIVE_DAMAGE, "and asked for it once");
    }

    #[test]
    fn the_water_takes_him_only_where_the_level_puts_its_box() {
        // ZARIA.01's pool where it matters: the bank shelf at y≈506 with
        // its 30 px hole at x 1141..1171 (that is how the lion gets DOWN
        // into the pool), and the floor stones at x 1115..1183 he hops
        // between. Open water is what has no floor: the near side,
        // x 985..1114, and past the stones, x 1184..1340.
        let ground = Terrain::from_polylines(
            &[
                vec![pt(993, 506), pt(1141, 507)],
                vec![pt(1171, 506), pt(1305, 503)],
                vec![pt(1115, 662), pt(1183, 655)],
                vec![pt(736, 694), pt(984, 686)],
                vec![pt(1007, 646), pt(1051, 633)],
            ],
            700.0,
        );
        // The level's own numbers: `DRECT,988,645;1340,750`, the rows of
        // its two water states, and what the exit state commands.
        let mut pool = Water::from_rect([988, 645, 1340, 750], 10, 5);
        pool.exit_pos = Some((1020.0, 692.0));
        pool.exit_left = true;
        let pool = pool;
        let still = StepInput::default();

        // Down the hole in the shelf, box offered: the level's floor
        // stones catch the fall before his body is in the box, so he
        // stands at the bottom of the pool — the crossing is walkable.
        let mut lion = Lion::new(1156.0, 400.0);
        for _ in 0..120 {
            lion.set_water(Some(pool));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.grounded() && !lion.diving(), "the level's own ground answers first");
        assert!(lion.y > 650.0 && lion.y < 663.0, "stood on the pool floor: {:.0}", lion.y);

        // Off the end of the rising shore ledge and into the near side of
        // the pool, with no box offered: nothing is under him, and he goes
        // through the bottom of the world — what the engine did before.
        let mut lion = Lion::new(1055.0, 630.0);
        for _ in 0..120 {
            lion.set_water(None);
            lion.step(&still, &ground, 2240.0);
        }
        assert!(
            !lion.diving() && lion.y > 700.0,
            "no box offered: an ordinary fall through everything (x={:.0}, y={:.0})",
            lion.x,
            lion.y
        );

        // Off the ledge going LEFT with the box offered: he is falling
        // inside the level's box — `AC_ONAIR,AC_DRECT`, the entry condition
        // seven of his states declare — and the dive takes him there.
        let left = StepInput { dir: -1, push: -1, ..still };
        let mut lion = Lion::new(1055.0, 630.0);
        for _ in 0..120 {
            lion.set_water(Some(pool));
            lion.step(&left, &ground, 2240.0);
            if lion.diving() {
                break;
            }
        }
        assert!(lion.diving(), "the open water IS the mechanism");
        let taken = (lion.x, lion.y);
        assert!(taken.0 > 988.0 && taken.0 < 1114.0, "taken in the near side of the pool: {taken:?}");
        assert!(matches!(lion.facing, Facing::Left), "A_WPAD writes no direction: the fall in keeps its own");
        for _ in 0..8 {
            lion.step(&left, &ground, 2240.0);
        }
        assert_eq!((lion.x, lion.y), taken, "A_WPAD holds the body: only the art runs");
        assert!(matches!(lion.action(), Action::Dive));

        // Its rows end on their own, and the state it hands to runs its
        // commands first: the level's exit point.
        for _ in 0..2 {
            lion.step(&left, &ground, 2240.0);
        }
        assert!(lion.diving_out(), "A_WYJSCIE runs next");
        // Its command is `pos 1020,692`, at the left edge of the pool: no
        // polyline crosses there, and its bank ends 36 px to the left. The
        // engine stands him on that authored ground (see `EXIT_GROUND_REACH`).
        assert_eq!(
            (lion.x, lion.y),
            (984.0, 686.0),
            "the authored exit point, on the level's own bank"
        );
        // The state's other command is its own turn: `A_WYJSCIE` writes
        // `ldir` and the way out leaves him facing left. Here that is the
        // way he came; the case below is the one that shows the turn.
        assert!(matches!(lion.facing, Facing::Left), "the way out turns left");
        for _ in 0..5 {
            lion.step(&left, &ground, 2240.0);
        }
        assert!(!lion.diving(), "both states end at their own length");

        // The other way round, which is the case that says what each state
        // owns: `A_WPAD` writes no direction, so the fall in keeps the way
        // he was going; `A_WYJSCIE` then turns him left.
        let right = StepInput { dir: 1, push: 1, ..still };
        let mut lion = Lion::new(1055.0, 630.0);
        for _ in 0..120 {
            lion.set_water(Some(pool));
            lion.step(&right, &ground, 2240.0);
            if lion.diving() {
                break;
            }
        }
        assert!(lion.diving() && matches!(lion.facing, Facing::Right), "the fall in keeps its direction");
        for _ in 0..12 {
            lion.set_water(Some(pool));
            lion.step(&right, &ground, 2240.0);
        }
        assert!(lion.diving_out(), "A_WYJSCIE runs next");
        assert!(matches!(lion.facing, Facing::Left), "and the way out turns him left");
    }

    #[test]
    fn the_stone_gesture_is_planted_and_runs_its_own_length() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
        let stand = |dir: i32| StepInput {
            dir,
            push: dir,
            jump_pressed: false,
            jump_held: false,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        let mut lion = Lion::new(300.0, 599.0);
        for _ in 0..4 {
            lion.step(&stand(0), &ground, 2000.0);
        }
        assert!(lion.grounded());
        assert!(!lion.start_pry(0), "a gesture with no rows is not a gesture");
        assert!(lion.start_pry(20));
        assert!(matches!(lion.action(), Action::Pry), "the stone pose, not the walk");
        let x = lion.x;
        for _ in 0..10 {
            lion.step(&stand(1), &ground, 2000.0);
        }
        assert_eq!(lion.x, x, "the feet stay planted at the stone");
        assert_eq!(lion.pry_done(), 10, "and the gesture counts the rows it played");
        for _ in 0..10 {
            lion.step(&stand(0), &ground, 2000.0);
        }
        assert!(!lion.prying(), "it ends on its own, at its own length");
        // Losing the ground ends it too: nothing works on a stone in the air.
        assert!(lion.start_pry(20));
        lion.step(&stand(0), &Terrain::from_polylines(&[], 700.0), 2000.0);
        lion.step(&stand(0), &Terrain::from_polylines(&[], 700.0), 2000.0);
        assert!(!lion.prying(), "off the ground, the gesture is over");
    }

    /// The Walkman is his own three states in his own order: `[A_TO_BOR]`
    /// sits him down, `[A_BORRING]` is the wait, `[A_BOR_END]` stands him
    /// up. The two states around the wait run exactly the rows the caller
    /// read from them; the wait has no length in the level's records, so
    /// the player's key is the way out — and the stand-up, not the walk,
    /// is what follows a key, because the frames he is on have him sitting.
    #[test]
    fn the_walkman_sits_him_down_holds_until_asked_and_stands_him_up() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
        let still = StepInput::default();
        let walking = StepInput { dir: 1, push: 1, ..StepInput::default() };
        let mut lion = Lion::new(300.0, 599.0);
        for _ in 0..4 {
            lion.step(&still, &ground, 2000.0);
        }
        assert!(matches!(lion.action(), Action::Idle), "standing is the state this comes out of");
        assert!(!lion.start_walkman(0, 5), "a sitting state with no rows is no state");
        assert!(lion.start_walkman(4, 3), "a lion on his feet, doing nothing, may begin it");
        assert!(matches!(lion.action(), Action::Walkman), "the sitting, not the walk");
        for _ in 0..3 {
            lion.step(&still, &ground, 2000.0);
        }
        assert!(matches!(lion.action(), Action::Walkman), "three rows of it, and one to go");
        lion.step(&still, &ground, 2000.0);
        assert!(matches!(lion.action(), Action::Boring), "the wait, when the sitting is done");
        assert_eq!(lion.walkman_elapsed(), 0, "the wait starts at its first row");
        for _ in 0..50 {
            lion.step(&still, &ground, 2000.0);
        }
        assert!(matches!(lion.action(), Action::Boring), "its rows are a loop with no end written");
        assert_eq!(
            lion.walkman_elapsed(),
            50,
            "and the caller asks its row at a tick of that count"
        );
        let x = lion.x;
        lion.step(&walking, &ground, 2000.0);
        assert!(
            matches!(lion.action(), Action::BoringEnd),
            "a key stands him up: the pose he was in does not"
        );
        for _ in 0..2 {
            lion.step(&walking, &ground, 2000.0);
        }
        assert!(matches!(lion.action(), Action::BoringEnd), "three rows of stand-up, his own");
        lion.step(&walking, &ground, 2000.0);
        for _ in 0..10 {
            lion.step(&walking, &ground, 2000.0);
        }
        assert!(!matches!(lion.action(), Action::Walkman | Action::Boring | Action::BoringEnd));
        assert!(lion.x > x, "and then he goes: the wait did not keep him parked");
    }

    /// The tool key at nothing is not nothing: the level's script answers
    /// the same press with the tool held out (`A_KAMIEN_PR` for the
    /// stick, `A_KILOF_PR` for the pickaxe) and lets go of it when the
    /// key or the tool goes.
    #[test]
    fn the_tool_key_at_nothing_holds_the_tool_out_until_the_key_is_let_go() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
        let let_go = StepInput::default();
        let held = StepInput { use_held: true, ..StepInput::default() };

        let mut lion = Lion::new(300.0, 599.0);
        for _ in 0..4 {
            lion.step(&let_go, &ground, 2000.0);
        }
        assert!(lion.grounded(), "standing on the level's floor");
        assert!(
            !lion.start_wind(ItemKind::Machete),
            "a weapon in hand answers with his attack: neither wind-up's \
             raiser carries K_F1 or K_F2"
        );
        assert!(lion.start_wind(ItemKind::Stick), "`A_KAMIEN_PR(1)=K_FIRE,K_F3` — the stick");
        assert!(lion.wind_tool().is_some(), "the pose is running");
        assert!(matches!(lion.action(), Action::Wind), "the tool pose, not the idle");
        assert_eq!(
            lion.wind_tool(),
            Some(ItemKind::Stick),
            "and the state knows which tool it is drawn with (`seq=stone`)"
        );

        // Planted work, like the gesture it stands in for: the state's
        // record names no arrow key and no jump among its exits at all.
        let x = lion.x;
        let walking = StepInput { dir: 1, push: 1, use_held: true, ..StepInput::default() };
        for _ in 0..20 {
            lion.step(&walking, &ground, 2000.0);
        }
        assert!(
            lion.wind_tool().is_some() && lion.x == x,
            "the feet stay planted, however hard the arrow is held"
        );
        let jumping = StepInput {
            jump_pressed: true,
            jump_held: true,
            use_held: true,
            ..StepInput::default()
        };
        lion.step(&jumping, &ground, 2000.0);
        assert!(
            lion.grounded() && lion.wind_tool().is_some(),
            "and no jump comes out of a state that names none"
        );

        // The key let go is the first exit its record writes, `!K_FIRE`.
        lion.step(&let_go, &ground, 2000.0);
        assert!(lion.wind_tool().is_none(), "the key up ends it, on that tick");
        assert!(matches!(lion.action(), Action::Idle), "and he is standing normally again");

        // The other exit, the tool out of his hand (`!K_F3`/`!K_F4`),
        // belongs to the kit, so it is the caller's to call.
        assert!(lion.start_wind(ItemKind::Pickaxe), "`A_KILOF_PR(1)=K_FIRE,K_F4` — the pickaxe");
        assert_eq!(lion.wind_tool(), Some(ItemKind::Pickaxe), "drawn from `seq=use`");
        lion.end_wind();
        assert!(lion.wind_tool().is_none(), "the tool gone, the pose is over");

        // A blow ends it as well, and does not hand it back afterwards:
        // `[A_DOSTAL]` is raised out of EVERY state, and neither wind-up
        // names a way back into itself.
        assert!(lion.start_wind(ItemKind::Stick));
        lion.hit_from(lion.x + 40.0, 10.0, 20);
        lion.step(&held, &ground, 2000.0);
        assert!(lion.hit_ticks > 0, "the reaction is running");
        for _ in 0..30 {
            lion.step(&held, &ground, 2000.0);
        }
        assert!(
            lion.wind_tool().is_none(),
            "and the pose is not waiting when he stands back up"
        );

        // Not off the ground, and not back from a fall: his script raises
        // both states out of `[A_DRAP]` — standing still — and writes no
        // air form of either.
        let mut lion = Lion::new(300.0, 400.0);
        assert!(!lion.start_wind(ItemKind::Stick), "not on air");
        let mut lion = Lion::new(300.0, 599.0);
        for _ in 0..4 {
            lion.step(&let_go, &ground, 2000.0);
        }
        assert!(lion.start_wind(ItemKind::Stick));
        lion.respawn(300.0, 599.0);
        assert!(lion.wind_tool().is_none(), "a pose cut short by a fall is over");
    }

    #[test]
    fn a_leap_across_a_running_fall_is_not_the_water_and_a_step_off_is() {
        // The same fall as `the_top_of_a_running_fall_is_the_same_water`
        // and the level's own route along its top: the cliff at
        // (1322,283)-(1460,284), the head its ground makes at
        // (1261,313)-(1338,313) — a rock that spans the column at
        // x 1275..1325 — and the pool below. ZARIA.01 puts no wall and no
        // water region anywhere above a fall's head: its one column wall
        // (`1299,341,118`) begins 28 px under it. So the top is crossed,
        // and only a body that comes down IN the column is taken.
        let ground = Terrain::from_polylines(
            &[
                vec![pt(1322, 283), pt(1460, 284)],
                vec![pt(1261, 313), pt(1338, 313)],
                vec![pt(736, 694), pt(984, 686)],
            ],
            700.0,
        );
        let mut water = Water::from_rect([988, 645, 1340, 750], 300, 5);
        water.exit_pos = Some((1020.0, 692.0));
        water.exit_left = true;
        assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0));

        // A HOP across the column — the level's own route along the tops
        // of its falls. He walks left along the cliff and taps the jump
        // key at its edge (the ledge ends at x=1322): a short hop over the
        // falling water. What the test holds to is the arc: above the
        // crest of a running fall he is never the water, and he passes all
        // the way across the column in the air. Where the arc comes down is
        // the other test's business.
        let mut lion = Lion::new(1380.0, 283.0);
        let mut jumped = false;
        let mut over_the_column = false;
        for _ in 0..120 {
            let press = !jumped && lion.x <= 1340.0;
            jumped |= press;
            let input = StepInput {

                dir: -1,

                push: -1,
                jump_pressed: press,
                jump_held: false,
                ..StepInput::default()
            };
            lion.set_water(Some(water));
            lion.step(&input, &ground, 2240.0);
            if lion.y < 312.0 {
                assert!(
                    !lion.diving(),
                    "above the crest of a running fall the arc is his own: taken at ({:.0},{:.0})",
                    lion.x,
                    lion.y
                );
            }
            if !lion.grounded() && lion.x > 1275.0 && lion.x < 1325.0 {
                over_the_column = true;
            }
            if lion.diving() || (jumped && lion.grounded()) {
                break; // the crossing is made either way: this is where it ends
            }
        }
        assert!(over_the_column, "he was in the air over the column itself");

        // The same cliff, no jump: he walks off it into falling water, and
        // that is the level's way in.
        let mut lion = Lion::new(1420.0, 283.0);
        let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
        for _ in 0..130 {
            lion.set_water(Some(water));
            lion.step(&walk, &ground, 2240.0);
            if lion.diving() {
                break;
            }
        }
        assert!(lion.diving(), "a step off the top of a running fall is the water");
    }

    /// A fall's column is water, not a surface: what lands in it, and what
    /// stands in it, is taken.
    #[test]
    fn he_cannot_stand_in_the_water_of_a_running_fall() {
        // The third fall's head exactly as the level makes it: its rock at
        // (1261,313)-(1338,313), its column at x 1275..1325 pouring from
        // y=302. Feet first, straight down the middle of the column: the
        // level's ground answers there at y=313, and that is the one place
        // a body would otherwise be left standing IN falling water with
        // nothing to answer it.
        let ground = Terrain::from_polylines(&[vec![pt(1261, 313), pt(1338, 313)]], 700.0);
        let mut water = Water::from_rect([988, 645, 1340, 750], 300, 5);
        water.exit_pos = Some((1020.0, 692.0));
        water.exit_left = true;
        assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0));

        let mut lion = Lion::new(1300.0, 313.0);
        for _ in 0..20 {
            lion.set_water(Some(water));
            lion.step(&StepInput::default(), &ground, 2240.0);
        }
        assert!(
            lion.diving(),
            "a running fall takes what its column stands on: ({:.0},{:.0})",
            lion.x,
            lion.y
        );

        // The same rock with that fall closed — its column is not offered,
        // which is what planting the boulder does — is the level's own
        // ground, and nothing answers.
        let mut dry = Water::from_rect([988, 645, 1340, 750], 300, 5);
        dry.exit_pos = water.exit_pos;
        dry.exit_left = water.exit_left;
        let mut lion = Lion::new(1300.0, 313.0);
        for _ in 0..20 {
            lion.set_water(Some(dry));
            lion.step(&StepInput::default(), &ground, 2240.0);
        }
        assert!(
            lion.grounded() && !lion.diving(),
            "the head of a closed fall is stood on: ({:.0},{:.0})",
            lion.x,
            lion.y
        );
    }

    /// The level's `KILOF_PL` place: the pickaxe into the rock, the
    /// state's own rows up it, its own `RECT` band out of it.
    #[test]
    fn the_pickaxe_place_carries_him_up_the_rock_and_out() {
        // ZARIA.01's numbers, all three authored: the platform
        // `(1755,626)-(1814,619)` under the `KILOF_PL,1760,590;1832,620`
        // box, the ledge `(1838,371)-(1925,347)` at the top, and the
        // `RECT,1820,380;1970,410` band whose top the state reads. What a
        // pass is worth comes from its rows — the `m 9,-40` inside the
        // loop it writes — and is handed over as the caller hands it.
        let ground = Terrain::from_polylines(
            &[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]],
            700.0,
        );
        let zone = ChiselZone {
            x1: 1760.0,
            y1: 590.0,
            x2: 1832.0,
            y2: 620.0,
            end_y: 380.0,
            step: (9.0, -40.0),
            pass_ticks: 45,
            chop_ticks: 0,
        };
        let still = StepInput::default();
        let mut lion = Lion::new(1790.0, 620.0);
        for _ in 0..20 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.grounded() && lion.chisel_here(), "on the rock, in the box, facing it");
        assert!(lion.start_chisel(), "and the state takes him");

        let mut launched = None;
        for _ in 0..400 {
            lion.step(&still, &ground, 2240.0);
            if !lion.chiselling() {
                launched = Some(lion.vy);
                break;
            }
        }
        let vy = launched.expect("the climb ends at the level's own band");
        assert!(lion.y <= 380.0 + 0.01, "up to the band the state reads: {:.0}", lion.y);
        assert!(vy < 0.0, "and out through `A_JUMP_S`, his own jump: vy={vy:.0}");

        // The ledge the level draws there is the landing: the state's
        // exit hops straight up out of the cut, and the rock at the top
        // answers the fall. Nothing about the height, the place or the
        // exit is the engine's.
        for _ in 0..200 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
            if lion.grounded() {
                break;
            }
        }
        assert!(lion.grounded(), "he comes down on the rock at the top");
        assert!(
            (347.0..=371.0).contains(&lion.y) && lion.x > 1838.0 && lion.x < 1925.0,
            "on the authored ledge: ({:.0},{:.0})",
            lion.x,
            lion.y
        );
    }

    /// The place answers on the level's terms and the lion's: inside the
    /// box, facing the rock, feet on something.
    #[test]
    fn only_the_rock_he_faces_answers_the_pickaxe() {
        let ground = Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)]], 700.0);
        let zone = ChiselZone {
            x1: 1760.0,
            y1: 590.0,
            x2: 1832.0,
            y2: 620.0,
            end_y: 380.0,
            step: (9.0, -40.0),
            pass_ticks: 45,
            chop_ticks: 0,
        };
        let still = StepInput::default();
        let settle = |lion: &mut Lion| {
            for _ in 0..20 {
                lion.set_chisel(Some(zone));
                lion.step(&still, &ground, 2240.0);
            }
        };

        let mut lion = Lion::new(1790.0, 620.0);
        settle(&mut lion);
        lion.facing = Facing::Left;
        assert!(!lion.chisel_here() && !lion.start_chisel(), "the rock is the other way");

        let mut lion = Lion::new(1700.0, 620.0);
        settle(&mut lion);
        assert!(!lion.chisel_here(), "no authored box reaches him here");
        assert!(!lion.start_chisel(), "so nothing answers");

        // The box the level authors sits on a platform: it is the level's
        // own ground that answers him there, so nothing is asked of a body
        // in the air.
        let mut lion = Lion::new(1790.0, 500.0);
        for _ in 0..5 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(!lion.grounded(), "in the air at the box");
        assert!(!lion.chisel_here(), "and the state is not raised on air");
    }

    #[test]
    fn the_top_of_a_running_fall_is_the_same_water() {
        // ZARIA.01's third fall as its own records place it: the head its
        // ground line makes at (1261,313)-(1338,313), the bank shelf under
        // it at y≈503, the column its `wodospad` members draw at x
        // 1275..1325 with its crest at y=302, and the pool it falls into —
        // the level's one authored box, whose surface its own WODA art
        // puts at y=608.
        let ground = Terrain::from_polylines(
            &[
                vec![pt(1261, 313), pt(1338, 313)],
                vec![pt(1171, 506), pt(1305, 503)],
                vec![pt(736, 694), pt(984, 686)],
            ],
            700.0,
        );
        let mut water = Water::from_rect([988, 645, 1340, 750], 300, 5);
        water.exit_pos = Some((1020.0, 692.0));
        water.exit_left = true;
        assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0), "a running fall offers its column");

        // BESIDE the water the head is still the level's ground: its rock
        // runs from 1261 to 1338 and its column only from 1275 to 1325, so
        // the strip at either end is stood on and walked along — that is
        // the level's route along the tops of its falls.
        let still = StepInput::default();
        let mut lion = Lion::new(1265.0, 313.0);
        for _ in 0..5 {
            lion.set_water(Some(water));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.grounded() && !lion.diving(), "the rock beside a fall is walked on");

        // IN it is not: the column is water, not a surface, and that is the
        // one place the level's ground and its falling water are the same
        // place. See `he_cannot_stand_in_the_water_of_a_running_fall`.

        // A fall INTO that column — over the lip, off the ledge above — is
        // the same water: `AC_ONAIR,AC_DRECT`, `A_WPAD`, and he never
        // stands on the head's ground under him.
        let mut lion = Lion::new(1300.0, 250.0);
        let mut taken = None;
        for _ in 0..60 {
            lion.set_water(Some(water));
            lion.step(&still, &ground, 2240.0);
            if lion.diving() {
                taken = Some(lion.y);
                break;
            }
        }
        let taken = taken.expect("falling into the column takes him into the water");
        assert!(taken < 313.0, "taken in the falling water, not on the head: {taken:.0}");

        // And he goes DOWN it, with that column's own water, to the pool
        // the level's box covers — the authored states put no force on the
        // body, so this is the engine carrying him, not the platformer.
        for _ in 0..299 {
            lion.set_water(Some(water));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.diving(), "A_WPAD still running its rows");
        assert!(
            (lion.y - 608.0).abs() < 0.01,
            "carried to the pool's own surface and no further: {:.0}",
            lion.y
        );

        // The way out then runs where the level puts it, exactly as from
        // the lake: its `pos` and its turn.
        lion.set_water(Some(water));
        lion.step(&still, &ground, 2240.0);
        assert!(lion.diving_out());
        assert_eq!(
            (lion.x, lion.y),
            (984.0, 686.0),
            "the way out of the column is the level's own exit"
        );
        assert!(matches!(lion.facing, Facing::Left), "the way out turns left");
    }

    #[test]
    fn the_level_walls_stop_the_walk_at_their_faces_and_are_crossed_above() {
        use crate::terrain::Wall;
        // ZARIA.01's `zar.blk` through the engine's load path. The record
        // `1299,341,118` stands inside the third waterfall's column: the
        // bank shelf the level draws under it runs at y≈503..506, and the
        // head it pours from is its ground at y=313 — 28 px above the
        // wall's top. So the wall stops the walk along the bank and the
        // top of the fall is walked across.
        let mut ground = Terrain::from_polylines(
            &[
                vec![pt(1171, 506), pt(1305, 503)],
                vec![pt(1261, 313), pt(1338, 313)],
            ],
            700.0,
        );
        ground.add_walls(&[Wall { x: 1299.0, top: 341.0, bottom: 459.0 }]);
        let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };

        let mut lion = Lion::new(1240.0, 504.0);
        for _ in 0..200 {
            lion.step(&walk, &ground, 2240.0);
        }
        assert!(
            lion.x <= 1299.0 - BODY_HALF + 0.01,
            "stopped at the wall's face, not through it: {}",
            lion.x
        );

        // Above its top the wall is not in the way: the level's own route
        // along the heads of its falls. A third of a second of walking
        // right, and he is over the column and still on the head's rock.
        let mut lion = Lion::new(1270.0, 313.0);
        for _ in 0..60 {
            lion.step(&walk, &ground, 2240.0);
        }
        assert!(lion.x > 1299.0, "walked over it, on the head's rock: {}", lion.x);
        assert!(lion.grounded(), "and still standing on it");
    }
    use super::*;
    use ll_cook::manifest::PointI32;

    fn pt(x: i32, y: i32) -> PointI32 {
        PointI32 { x, y }
    }

    fn flat_terrain() -> Terrain {
        Terrain::from_polylines(&[vec![pt(-100, 680), pt(5000, 680)]], 700.0)
    }

    fn settle(lion: &mut Lion, terrain: &Terrain) {
        let input = StepInput::default();
        for _ in 0..60 {
            lion.step(&input, terrain, 2240.0);
        }
        assert!(lion.grounded(), "settle failed at x={}, y={}, vy={}", lion.x, lion.y, lion.vy);
    }

    #[test]
    fn lands_and_walks_on_the_ground() {
        let mut lion = Lion::new(100.0, 640.0); // spawn slightly above ground
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        assert!((lion.y - 680.0).abs() < 0.01);

        let input = StepInput {
     dir: 1,
     push: 1,
     jump_pressed: false,
     jump_held: false,
     up: false,
     down: false,
     equip_pressed: false,
     use_pressed: false,
     use_held: false,
     throw_pressed: false,
 };
        for _ in 0..30 {
            lion.step(&input, &terrain, 2240.0);
        }
        // 0.25 s at 100 px/s from rest: 10-tick accel ramp, then top
        // speed → ~21 px of travel.
        assert!((lion.x - 120.7).abs() < 2.0);
        assert!(lion.grounded());
        assert_eq!(lion.action(), Action::Walk);
    }

    #[test]
    fn full_jump_reaches_the_designed_apex() {
        let mut lion = Lion::new(500.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let start_y = lion.y;
        let mut apex = start_y;
        for i in 0..230 {
            let input = StepInput {

                dir: 0,

                push: 0,
                jump_pressed: i == 0,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false, throw_pressed: false, use_held: false,
            };
            lion.step(&input, &terrain, 2240.0);
            apex = apex.min(lion.y);
        }
        let height = start_y - apex;
        // Design target ~131 px apex (the authored shore→rock-terrace
        // hop demands a ~128 px rise — this is the floor plus a
        // landable margin); ±5% tolerance.
        assert!((124.0..=138.0).contains(&height), "apex height was {height}");
        assert!(lion.grounded(), "lands back on the floor");
    }

    #[test]
    fn tap_hop_is_about_a_quarter_of_the_full_jump() {
        let mut lion = Lion::new(500.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let start_y = lion.y;

        let mut apex = start_y;
        for i in 0..140 {
            let input = StepInput {

                dir: 0,

                push: 0,
                jump_pressed: i == 0,
                jump_held: i == 0, // released immediately: tap hop
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false, throw_pressed: false, use_held: false,
            };
            lion.step(&input, &terrain, 2240.0);
            apex = apex.min(lion.y);
        }
        let height = start_y - apex;
        assert!((18.0..34.0).contains(&height), "tap hop was {height} px");
    }

    #[test]
    fn coyote_time_graces_the_ledge_escape_for_12_ticks() {
        let edge = Terrain::from_polylines(&[vec![pt(-100, 680), pt(400, 680)]], 700.0);

        let try_after = |grace_ticks: i64| {
            let mut lion = Lion::new(300.0, 680.0);
            // last grounded step, then press exactly `grace_ticks` after
            // the last ground refresh — measuring against the same stamp
            // the physics uses.
            let mut last_g: Option<i64> = None;
            let mut press_at: Option<i64> = None;
            let mut apex = 680.0f32;
            for i in 0..300 {
                if lion.grounding.is_some() {
                    last_g = Some(i as i64);
                }
                let press = lion.grounding.is_none()
                    && last_g.is_some_and(|g| i as i64 - g == grace_ticks)
                    && press_at.is_none();
                if press {
                    press_at = Some(i as i64);
                }
                let held = press_at.is_some_and(|p| i as i64 <= p + 40);
                let input = StepInput {
     dir: 1,
     push: 1,
     jump_pressed: press,
     jump_held: held,
     up: false,
     down: false,
     equip_pressed: false,
     use_pressed: false,
     use_held: false,
     throw_pressed: false,
 };
                lion.step(&input, &edge, 2240.0);
                if press_at.is_some() {
                    apex = apex.min(lion.y);
                }
            }
            680.0 - apex
        };

        assert!(try_after(10) > 40.0, "10 ticks after the ledge: jump must work");
        assert!(try_after(12) > 40.0, "12 ticks (the exact window): jump must work");
        assert!(try_after(13) < 1.0, "13 ticks: grace is over, no jump");
    }

    #[test]
    fn buffered_press_fires_on_landing() {
        let terrain = flat_terrain();
        let mut lion = Lion::new(500.0, 500.0); // falling from a height

        let mut pressed = false;
        let mut landed_y = 0.0;
        let mut min_y_after_landing = f32::MAX;
        for _ in 0..400 {
            // Press a few ticks before contact: the buffer must survive
            // the remaining fall and fire on the landing tick.
            let press = !pressed && lion.vy > 0.0 && (680.0 - lion.y) <= 10.0;
            let input = StepInput {
     dir: 0,
     push: 0,
     jump_pressed: press,
     jump_held: true,
     up: false,
     down: false,
     equip_pressed: false,
     use_pressed: false,
     use_held: false,
     throw_pressed: false,
 };
            lion.step(&input, &terrain, 2240.0);
            pressed |= press;
            if landed_y == 0.0 && lion.grounded() {
                landed_y = lion.y;
            } else if landed_y > 0.0 {
                min_y_after_landing = min_y_after_landing.min(lion.y);
            }
        }
        assert!(pressed, "the press should have fired near contact");
        assert!(landed_y > 0.0, "the lion should have landed");
        let rise = landed_y - min_y_after_landing;
        // Held through the buffer window → full jump, not the cut hop.
        assert!(rise > 60.0, "buffered press must jump after landing (rose {rise})");
    }

    #[test]
    fn falling_below_the_world_is_death() {
        let pit = Terrain::from_polylines(&[], 700.0);
        let mut lion = Lion::new(500.0, 600.0);
        let input = StepInput::default();
        for _ in 0..60 {
            lion.step(&input, &pit, 2240.0);
        }
        assert!(lion.fell_out_of_the_world(700.0));
    }

    #[test]
    fn walk_timeline_uses_source_frame_order() {
        let mut a = Animator::new();
        a.set_timeline(&walk(), Tempo::Cycle(0.4));
        assert_eq!(a.advance(0.0), 9);
        assert_eq!(a.advance(0.1), 10);
        assert_eq!(a.advance(0.1), 11);
        assert_eq!(a.advance(0.2), 9); // exactly one cycle later: wraps
    }

    #[test]
    fn legacy_tempos_use_source_durations() {
        // 0.1s, 0.1s, 0.3s per entry (units are milliseconds).
        let tl = StateTimeline {
            state: "A_TEST".into(),
            sheet: "x".into(),
            timeline: vec![(4, 100), (5, 100), (6, 300)],
            art: Vec::new(),
            commands: Vec::new(),
            moves: Vec::new(),
            loops: Vec::new(),
            transitions: Vec::new(),
            atc: Vec::new(),
            // The level's own word for what this state sounds like; these
            // fixtures are about the body, not the sound.
            sound: None,
            // The `time=` word is the box's own open-for; these fixtures are
            // about the body. (The schema fixture pins it below.)
            time: None,
            pull: Vec::new(),
        };
        let mut a = Animator::new();
        a.set_timeline(&tl, Tempo::LegacyHold);
        assert_eq!(a.advance(0.05), 4); // t=0.05, entry 1 [0, 0.1)
        assert_eq!(a.advance(0.05), 5); // t=0.10, entry 2 [0.1, 0.2)
        assert_eq!(a.advance(0.10), 6); // t=0.20, entry 3 [0.2, 0.5)
        assert_eq!(a.advance(5.0), 6); // holds the last entry, never replays

        let mut b = Animator::new();
        b.set_timeline(&tl, Tempo::LegacyLoop);
        b.advance(0.5); // completes the cycle exactly → wraps to the start
        assert_eq!(b.advance(0.01), 4);
    }

    #[test]
    fn playback_is_frame_rate_independent() {
        let clock_at = |dt: f32| {
            let mut a = Animator::new();
            a.set_timeline(&walk(), Tempo::Cycle(0.8));
            let steps = (1.2 / dt).round() as usize;
            for _ in 0..steps {
                a.advance(dt);
            }
            a.clock()
        };
        let (slow, fast) = (clock_at(1.0 / 30.0), clock_at(1.0 / 120.0));
        let raw = (slow - fast).abs();
        let circ = raw.min(0.8 - raw);
        assert!(circ < 1e-3, "cycle position diverges: {slow} vs {fast}");
    }

    fn timeline() -> Vec<(usize, u32)> {
        vec![(9, 6), (10, 6), (11, 6), (12, 6)]
    }

    fn walk() -> StateTimeline {
        StateTimeline {
            state: "A_WALK".into(),
            sheet: "walk".into(),
            timeline: timeline(),
            art: Vec::new(),
            commands: Vec::new(),
            moves: Vec::new(),
            loops: Vec::new(),
            transitions: Vec::new(),
            atc: Vec::new(),
            // The level's own word for what this state sounds like; these
            // fixtures are about the body, not the sound.
            sound: None,
            // The `time=` word is the box's own open-for; these fixtures are
            // about the body. (The schema fixture pins it below.)
            time: None,
            pull: Vec::new(),
        }
    }

    // A ladder column over the flat floor: rungs x 190..232, y 510..680.
    /// The climb's pace, handed over with the zone exactly as the game
    /// does it: the pull the pose's frames draw over the clock of those
    /// rows. What the pose draws is the level's art, not this module's
    /// business — `main::offered_climb_pace` reads it; the lion only
    /// ever rises at the number he is given.
    const CLIMB_PACE: f32 = 80.0;

    fn ladder_zone() -> ClimbZone {
        ClimbZone { left: 190.0, right: 232.0, top: 510.0, bottom: 680.0, rope: false }
    }

    #[test]
    fn a_climb_rises_at_the_pace_its_pose_is_given() {
        let mut lion = Lion::new(210.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let up =
            StepInput {
                dir: 0,
                push: 0,
                jump_pressed: false,
                jump_held: false,
                up: true,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
        for _ in 0..60 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&up, &terrain, 2240.0);
        }
        // 0.5 s of the grip at the pace he was given: 40 px, hand over
        // hand, on the rungs — never a jump arc, and never the 75 px this
        // climb moved while its speed and its animation were two unrelated
        // numbers, which put the lion past his own hands twice over.
        assert!(
            (lion.y - (680.0 - CLIMB_PACE * 0.5)).abs() < 3.0,
            "y={}",
            lion.y
        );
        assert_eq!(lion.action(), Action::Climb);
        assert_eq!(lion.x, 211.0, "gripped to the rung column centre");
        assert!(!lion.grounded());
        // Half a second MORE of the same grip is half a pull more: the
        // rise is the pace over the time, so a pose cannot be outrun and
        // a climb cannot be stalled by a frame boundary.
        for _ in 0..60 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&up, &terrain, 2240.0);
        }
        assert!(
            (lion.y - (680.0 - CLIMB_PACE)).abs() < 4.0,
            "a whole second of the grip is one whole pace: y={}",
            lion.y
        );
    }

    /// Space is a jump OFF a rung even while the climb key is held down.
    /// A player holding Up on a ladder presses Space with the other hand
    /// and means it, and the record agrees: `[A_WSP]` names
    /// `A_PRE_JUMP(1)=K_JUMP`, the climb state's own jump exit. The engine
    /// used to require the direction keys to be UP, which swallowed the
    /// press entirely (the user, 2026-11-30: "when lion catch ladder/rope
    /// i cant jump when is pressed up or down button"). What that guard
    /// really had to stop — the same Up re-grabbing the rung on the very
    /// next tick — is now answered where the grip is asked for: no grip
    /// while the hop he just left it for is still rising. Coming down
    /// inside the column with Up still held, he takes the rung again.
    #[test]
    fn a_jump_off_a_rung_works_with_the_climb_key_held() {
        for climb_key_held in [true, false] {
            let mut lion = Lion::new(210.0, 680.0);
            let terrain = flat_terrain();
            settle(&mut lion, &terrain);
            let grip =
                StepInput {
                    dir: 0,
                    push: 0,
                    jump_pressed: false,
                    jump_held: false,
                    up: true,
                    down: false,
                    equip_pressed: false,
                    use_pressed: false,
                    use_held: false,
                    throw_pressed: false,
                };
            for _ in 0..30 {
                lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
                lion.step(&grip, &terrain, 2240.0);
            }
            assert!(lion.climbing, "the grip is what a climb key does");
            let held_y = lion.y;
            // The press, with the climb key still down (the reported case)
            // and with it released (the case that worked before).
            let press =
                StepInput {
                    jump_pressed: true,
                    jump_held: true,
                    up: climb_key_held,
                    ..grip
                };
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&press, &terrain, 2240.0);
            assert!(
                !lion.climbing && lion.vy < 0.0,
                "the press must leave the rung and rise, with Up held = {climb_key_held}: \
                 climbing={} vy={}",
                lion.climbing,
                lion.vy
            );
            let launched = lion.vy;
            // Rising, the rung does not take him back: he is off it.
            for _ in 0..12 {
                lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
                lion.step(&grip, &terrain, 2240.0);
            }
            assert!(
                !lion.climbing && lion.y < held_y - 10.0,
                "a hop off a rung is a hop, not a shiver on the same rung: \
                 y={} from {} climbing={}",
                lion.y,
                held_y,
                lion.climbing
            );
            assert!(
                launched.abs() > JUMP_VELOCITY * 0.5,
                "the hop is a jump off the rung, not a climb: vy={launched}"
            );
        }
    }

    #[test]
    fn the_top_of_a_climb_ends_with_a_climb_out_onto_the_platform() {
        // Ladders/ropes top out exactly on the platform they belong to;
        // pushing up at the top ENDS the climb with a plain little rise
        // over the edge (no gesture) — never the climb pose cycling in
        // mid-air, never a re-grip bounce while the key stays held.
        let mut lion = Lion::new(210.0, 520.0);
        let terrain = Terrain::from_polylines(
            &[
                vec![pt(-100, 680), pt(5000, 680)],
                // The platform line sits a few px below the ladder top,
                // exactly as the real ZARIA upper platform does.
                vec![pt(150, 520), pt(600, 520)],
            ],
            700.0,
        );
        let up =
            StepInput {
                dir: 0,
                push: 0,
                jump_pressed: false,
                jump_held: false,
                up: true,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
        for _ in 0..60 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&up, &terrain, 2240.0);
        }
        assert!(!lion.climbing, "the climb ended at the top");
        assert!(lion.grounded(), "standing on the upper platform");
        assert!((lion.y - 520.0).abs() < 1.0, "y={}", lion.y);
        assert_ne!(lion.action(), Action::Climb);
        // Key stays held: no re-grip, no bounce — the lion simply stands.
        for _ in 0..120 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&up, &terrain, 2240.0);
        }
        assert!(!lion.climbing);
        assert!((lion.y - 520.0).abs() < 1.0);
    }

    #[test]
    fn the_climb_pose_freezes_while_the_grip_hangs_still() {
        // The climb animation advances only while the grip moves.
        let mut lion = Lion::new(210.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let up =
            StepInput {
                dir: 0,
                push: 0,
                jump_pressed: false,
                jump_held: false,
                up: true,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
        assert!(lion.climbing_moving(), "hand-over-hand while pushing up");
        for _ in 0..5 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert!(lion.climbing, "still gripping the ladder");
        assert!(!lion.climbing_moving(), "hanging on still: the pose must hold");
    }

    #[test]
    fn a_grip_catches_from_the_offer_window_not_just_the_art_column() {
        // The game OFFERS the climbable ±18 px around the rungs
        // (`climb_zone`); the grip in `step` must accept the same
        // window — a narrower one silently ate grips at the foot.
        let mut lion = Lion::new(175.0, 680.0); // 15 px left of `left`
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let up =
            StepInput {
                dir: 0,
                push: 0,
                jump_pressed: false,
                jump_held: false,
                up: true,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
        assert_eq!(lion.action(), Action::Climb);
    }

    #[test]
    fn up_on_the_ground_is_a_look_up_not_a_jump() {
        // Jump is the Space key alone. Up held on the ground away from
        // a climbable plays the authored look-up pose — no lift, no
        // horizontal change, and it stops the moment the key is released.
        let mut lion = Lion::new(500.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let up =
            StepInput {
                dir: 0,
                push: 0,
                jump_pressed: false,
                jump_held: false,
                up: true,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
        for _ in 0..20 {
            lion.step(&up, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::LookUp);
        assert!(lion.grounded(), "looking up is not a jump");
        assert_eq!(lion.vy, 0.0);
        for _ in 0..5 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Idle);
    }

    #[test]
    fn down_on_the_ground_is_the_authored_crouch() {
        // Down held on the ground, away from a climbable, is his own
        // `A_LOOKDOWN`: he settles, stays, and stands the moment the key
        // is let go. Nothing moves — the state is `F=0,0 G=0,200`, feet
        // planted — and it is not a way to walk: a direction key with
        // Down held walks, because the state has no walk in it.
        let mut lion = Lion::new(500.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let down = StepInput {

            dir: 0,

            push: 0,
            jump_pressed: false,
            jump_held: false,
            up: false,
            down: true,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        for _ in 0..20 {
            lion.step(&down, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::LookDown);
        assert!(lion.grounded(), "the crouch keeps his feet on the floor");
        assert_eq!((lion.x, lion.vy), (500.0, 0.0), "and puts him nowhere");
        for _ in 0..5 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Idle, "the crouch ends with the key");
        let mut walk = down;
        walk.dir = 1;
        for _ in 0..5 {
            lion.step(&walk, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Walk, "Down is not a crouch-walk");
    }

    #[test]
    fn space_jumps_while_up_never_does() {
        let mut lion = Lion::new(500.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let space =
            StepInput {
                dir: 0,
                push: 0,
                jump_pressed: true,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
        lion.step(&space, &terrain, 2240.0);
        assert!(!lion.grounded(), "Space is the jump key");
        assert!(lion.vy < 0.0);
    }

    #[test]
    fn the_authored_lake_crossing_steps_off_the_lake_edge_ledge() {
        // The AUTHORED lake edge is not the low bank: the shore
        // steps UP as a ledge — `(953,654)→(994,644)→(1007,646)→
        // (1051,633)` (the point the user calls 1030,630) — and the
        // crossing to the mid-lake stone `(1115,662)` is taken from
        // that ledge. From the low bank the stone is out of range
        // and is not the authored route.
        let terrain = Terrain::from_polylines(
            &[
                vec![pt(624, 673), pt(984, 686)],                    // low bank
                vec![pt(953, 654), pt(994, 644), pt(1007, 646), pt(1051, 633)], // lake ledge
                vec![pt(1115, 662), pt(1183, 655)],                  // mid-lake stone
            ],
            700.0,
        );
        // Reach the ledge (the level delivers it from the crown side,
        // hopping down onto it), then hold the run AND the jump
        // through the whole arc — the natural long jump. `AIR_INTENT`
        // is what carries the gap; a walk-speed leap lands in the
        // water short of the stone.
        let mut lion = Lion::new(1000.0, 600.0);
        settle(&mut lion, &terrain);
        assert!(lion.grounded());
        assert!(lion.y < 650.0, "should be standing on the ledge, y={}", lion.y);
        for i in 0..160 {
            let jump = StepInput {

                dir: 1,

                push: 1,
                jump_pressed: i == 35,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false, throw_pressed: false, use_held: false,
            };
            lion.step(&jump, &terrain, 2240.0);
        }
        for _ in 0..90 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert!(lion.grounded(), "still in the air at x={}", lion.x);
        assert!(
            lion.x > 1115.0 && lion.x < 1183.0,
            "missed the mid-lake stone: x={}",
            lion.x
        );
    }

    #[test]
    fn one_leap_can_skip_the_mid_lake_stone_into_the_water_but_not_reach_the_next_one() {
        // The stones are STEPS: the max single leap off the ledge's
        // edge overshoots the mid-lake stone into the water, but
        // must never clear the whole lake to `(1214,624)` — that was
        // the AIR_INTENT=180 window complaint ("even reachable the
        // next stone on the lake, but shouldn't in one jump").
        let terrain = Terrain::from_polylines(
            &[
                vec![pt(953, 654), pt(994, 644), pt(1007, 646), pt(1051, 633)], // lake ledge
                vec![pt(1115, 662), pt(1183, 655)],                  // mid-lake stone
                vec![pt(1214, 624), pt(1249, 623)],                  // next stone
            ],
            700.0,
        );
        let mut lion = Lion::new(1040.0, 600.0);
        settle(&mut lion, &terrain);
        assert!(lion.grounded());
        for i in 0..170 {
            let jump = StepInput {

                dir: 1,

                push: 1, // full steering all the way = the maximum leap
                jump_pressed: i == 12,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false, throw_pressed: false, use_held: false,
            };
            lion.step(&jump, &terrain, 2240.0);
            if !lion.grounded() && lion.y > 672.0 {
                break; // in the water — the leap ended short of the next stone
            }
        }
        assert!(!lion.grounded(), "landed at x={}, y={} — the lake was skipped in one leap", lion.x, lion.y);
        assert!(lion.x < 1214.0, "reached the next stone in one leap: x={}", lion.x);
    }

    #[test]
    fn the_authored_climb_route_hops_shore_to_the_rock_terrace() {
        // The route as played in the window: from the shore you jump
        // UP to the rock terrace `(782,555)-(843,549)` — a ~128 px
        // rise at its right end, which (with the lake-ledge crossing
        // test above) pins the apex floor. The terrace→crown hops
        // are in `the_lion_lands_on_a_palm_crown…`.
        let terrain = Terrain::from_polylines(
            &[
                vec![pt(624, 673), pt(984, 686)],                    // shore/bank
                vec![pt(782, 555), pt(843, 549)],                    // rock terrace
            ],
            700.0,
        );
        // 1. Shore -> terrace: short run-up, and the direction is
        //    only HELD for the first part of the arc — the air brake
        //    drops the rest of it straight onto the terrace.
        let mut lion = Lion::new(700.0, 640.0);
        settle(&mut lion, &terrain);
        assert!(lion.grounded());
        for i in 0..140 {
            let step = StepInput {
                dir: if i < 85 { 1 } else { 0 }, // run 30, steer 55 more
                push: if i < 85 { 1 } else { 0 },
                jump_pressed: i == 30,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false, throw_pressed: false, use_held: false,
            };
            lion.step(&step, &terrain, 2240.0);
        }
        assert!(lion.grounded(), "never reached the terrace at x={}, y={}", lion.x, lion.y);
        assert!((lion.y - 552.0).abs() < 3.0, "not on the terrace: y={}", lion.y);
        assert!(lion.x > 782.0 && lion.x < 843.0, "terrace landing x={}", lion.x);
    }

    #[test]
    fn the_lion_lands_on_a_palm_crown_and_stands_there() {
        // The AUTHORED pair: the rock terrace `(782,555)-(843,549)`
        // and the mid-map PALMA's baked crown platform
        // `(838,475)-(900,475)`. The two overlap in x at 838..843 —
        // the canonical hop is a near-vertical rise from the rock's
        // edge with a whisper of rightward drift, then brake.
        let terrain = Terrain::from_polylines(
            &[
                vec![pt(782, 555), pt(843, 549)], // rock terrace
                vec![pt(838, 475), pt(900, 475)], // palm crown platform
            ],
            700.0,
        );
        let mut lion = Lion::new(825.0, 549.0);
        for _ in 0..30 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert!(lion.grounded());
        // Press once, hold the jump through the rise (releasing early
        // CUTS it — the variable-height mechanic), steering right for
        // only its first 10 ticks: the ramp keeps drift ~25 px and
        // momentum coasts the arc onto the crown's left half.
        for i in 0..60 {
            let step = StepInput {
                dir: if i < 20 { 1 } else { 0 },
                push: if i < 20 { 1 } else { 0 },
                jump_pressed: i == 0,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false, throw_pressed: false, use_held: false,
            };
            lion.step(&step, &terrain, 2240.0);
        }
        for _ in 0..120 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert!(lion.grounded(), "not on the palm crown: x={}, y={}", lion.x, lion.y);
        assert!((lion.y - 475.0).abs() < 1.0, "y={}", lion.y);
        assert!(lion.x > 838.0 && lion.x < 900.0, "x={}", lion.x);
    }

    // (Retired here was `re_pressing_up_keeps_the_grip_a_space_press_hops_off`:
    // it pinned a `jump_pressed` alongside `up: true` never ejecting, because
    // "Up doubles as the jump key". That state cannot occur in this game's
    // mapping — Space is the ONLY jump key (see `main`'s keyboard map) — and
    // a jump press WITH a climb key held is exactly the gesture of a player
    // reaching for a hop off a rung. The record names the gesture too:
    // `[A_WSP]` carries `A_PRE_JUMP(1)=K_JUMP` as its own jump exit. The
    // player reported the swallow it caused (2026-11-30: "when lion catch
    // ladder/rope i cant jump when is pressed up or down button");
    // `a_jump_off_a_rung_works_with_the_climb_key_held` now pins both
    // halves instead — Up alone keeps the grip, the jump key takes him off
    // the rung whatever the climb keys are doing.)

    // --- the fight ------------------------------------------------------
    //
    // The clocks below are the tick counts `main.rs` derives from the
    // real `A_FIGHT`/`A_FIGHT_END` row lists; what is under test is the
    // law those numbers carry: the blow is only out at the rows the
    // state armed, the reaction it takes is its own `A_DOSTAL`, and
    // energy moves only through those two.

    fn fight_spec(windows: Vec<(i64, i64)>) -> FightSpec {
        fight_of(vec![blow(24, windows)])
    }

    /// One blow of a test attack: `ticks` of rows, its strike open at
    /// `windows`, and no pull of its own.
    fn blow(ticks: i64, windows: Vec<(i64, i64)>) -> Blow {
        Blow { timeline: walk(), atk_ticks: ticks, windows, pull: Vec::new() }
    }

    /// An attack writing those blows, and the 12-tick end its chain
    /// names after them. Nothing chains on a press unless a test says
    /// so — that is the air poses' shape, and the plain fixture keeps
    /// it, so the tests below ask for the chaining states on purpose.
    fn fight_of(blows: Vec<Blow>) -> FightSpec {
        FightSpec {
            variant: FightVariant::Ground,
            blows,
            end_timeline: Some(walk()),
            end_ticks: 12,
            chain_on_press: false,
            chain_on_hold: false,
            cycle_replay: None,
        }
    }

    #[test]
    fn his_blow_is_out_only_at_the_rows_his_state_arms_it() {
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        assert_eq!(lion.energy(), ENERGY_AT_START, "the level starts him full");
        let spec = fight_spec(vec![(5, 10)]);
        assert!(lion.start_fight(&spec), "feet planted and nothing else running");

        let still = StepInput::default();
        for _ in 0..4 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Fight, "the pose his state names");
        assert!(!lion.fight_hit_open(), "before its `ATC_ON` row the blow is not out");
        for _ in 0..2 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.fight_hit_open(), "between `ATC_ON` and `ATC_OFF` it is");
        for _ in 0..18 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::FightEnd, "the state's own end follows the attack");
        assert!(!lion.fight_hit_open(), "the end is a pose, not a second blow");
        for _ in 0..13 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Idle, "and when its rows are done, so is the fight");
    }

    #[test]
    fn a_press_inside_a_swing_waits_for_the_sheathe_and_lands_next() {
        // A state that writes no self-raiser — the shape of the two
        // air poses, which `[A_FIGHT_UP]` ends at row 9 into the jump
        // — never drops a press either, but has nothing to chain
        // into. The press is kept in a buffer and answered the moment
        // the chain is over: the same answer this engine already
        // gives the jump key. (For the four ground states, which DO
        // raise themselves, see `three_presses_in_series_are_three`.)
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let spec = fight_spec(vec![(5, 10)]);
        let still = StepInput::default();
        assert!(lion.start_fight(&spec));
        for _ in 0..7 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.fight_hit_open(), "the first swing is mid-window");
        let first = lion.fight_id();
        assert!(
            !lion.start_fight(&spec),
            "the press is remembered, not spent on a swing already running"
        );
        assert_eq!(lion.fight_id(), first, "the first swing keeps its rows");
        assert!(!lion.fight_queued(), "while a swing runs the press cannot land");
        // The rest of the attack (17 ticks) and the whole sheathe
        // (12): the chain ends, and the press is still alive.
        for _ in 0..17 + 12 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(!lion.fighting(), "machete away");
        assert!(lion.fight_queued(), "the press is still held");
        assert!(lion.start_fight(&spec), "so now it is answered");
        assert_ne!(lion.fight_id(), first, "as its own swing");
        assert!(!lion.fight_queued(), "and answered once, not twice");
    }

    #[test]
    fn presses_inside_one_swing_answer_exactly_one_more_swing() {
        // Mashing during a swing is not lost and not multiplied: the
        // presses are one intent, kept while the pose runs, and answered
        // once when the machete is back in the bag. A press made while
        // nothing runs starts its own swing, as ever.
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let spec = fight_spec(vec![(5, 10)]);
        let still = StepInput::default();
        assert!(lion.start_fight(&spec));
        let first = lion.fight_id();
        for _ in 0..5 {
            lion.step(&still, &terrain, 2240.0);
        }
        for _ in 0..3 {
            assert!(!lion.start_fight(&spec), "the press is kept, not spent");
        }
        assert_eq!(lion.fight_id(), first, "the first swing keeps its rows");
        // The rest of the attack and the whole sheathe: one answer.
        for _ in 0..19 + 12 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(!lion.fighting(), "machete away");
        assert!(lion.fight_queued(), "the press is held to exactly this moment");
        assert!(lion.start_fight(&spec), "answered once");
        assert_ne!(lion.fight_id(), first, "as its own swing");
        for _ in 0..24 + 12 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(!lion.fighting(), "the second chain ran to its end");
        assert!(!lion.fight_queued(), "and nothing left over from the mashing");
    }

    #[test]
    fn three_presses_in_series_are_three_blows_in_series() {
        // The four ground states raise THEMSELVES on a press at any
        // row — `A_FIGHT(x)=K_FIRE` and its three twins — and their
        // own rows hold a loop continuation (`19,100,GOTO 11`,
        // `15,200,GOTO 8`). So a press answers the NEXT blow their
        // rows write, and past that the cycle runs again: the first
        // blow's animation, then the second's — repeating only the
        // last is one animal stuck on half its swing. Three presses
        // in series are three swings in series, no sheathe between,
        // and the bag comes out only when the pressing stops. (ENGINE
        // LAW: the record writes the continuation ONCE but the raiser
        // at EVERY row.)
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
        spec.chain_on_press = true;
        let still = StepInput::default();
        assert!(lion.start_fight(&spec));
        assert_eq!(lion.fight_blow_runs(), 1, "the first press is the first blow");
        // Press #2, made mid-swing: kept, never spent on the swing
        // already running, answered at its end row.
        for _ in 0..5 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(!lion.start_fight(&spec), "the press is kept, not spent");
        for _ in 0..19 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.fighting(), "blow one is done, the chain is not");
        assert_eq!(lion.fight_blow(), 1, "its own rows name the next blow — that one is taken");
        assert_eq!(lion.action(), Action::Fight, "no sheathe in the middle of a chain");
        // Press #3, mid its second blow: the rows name no further
        // blow, but the state raises itself — so the cycle of its own
        // blows runs again, FROM THE FIRST. The lengths tell which
        // animation is playing: the first blow is 24 ticks, the second
        // 16, and at 16 ticks in it must not have changed over yet.
        assert!(!lion.start_fight(&spec), "kept again, as ever");
        for _ in 0..16 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(
            lion.fight_blow_runs(),
            3,
            "a third blow in series, past the two its rows write"
        );
        assert_eq!(lion.fight_blow(), 0, "cycled back to the FIRST blow's animation");
        assert_eq!(lion.action(), Action::Fight, "no sheathe in the cycle either");
        // The lengths say which animation is playing: sixteen ticks in,
        // a second-animation cycle would already be over.
        for _ in 0..16 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(
            lion.fight_blow_runs(),
            3,
            "16 ticks in and it has NOT cycled over: its length is the first blow's 24"
        );
        // Press #4, made inside the cycled first blow: answered at its
        // end by the SECOND animation again.
        assert!(!lion.start_fight(&spec), "kept a fourth time");
        for _ in 0..8 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow_runs(), 4, "the fourth press answers too");
        assert_eq!(lion.fight_blow(), 1, "and the cycle moves to the second animation");
        for _ in 0..16 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::FightEnd, "when the pressing stops, the bag comes out");
        for _ in 0..12 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Idle, "the hide played whole, and the fight is over");
    }

    #[test]
    fn a_held_key_asks_the_chain_on_and_a_release_ends_it() {
        // The weapon whose spec says holding it asks — the packa. Its
        // raiser (`A_FG_PACKA(x)=K_FIRE`) is written at EVERY row and the
        // reference build matches such a line against the LIVE key, not an
        // edge (`ll_play.c::live_bits_with`), so holding the key down
        // through the end of a blow is still asking, and the next authored
        // blow answers. Releasing before the next junction is the asking
        // stopping: the blow running finishes, the hide runs, done. Same
        // fixture as the presses-in-series test, one key held instead of
        // pressed.
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
        spec.chain_on_press = true;
        spec.chain_on_hold = true;
        let held = StepInput {
            use_held: true,
            ..StepInput::default()
        };
        let still = StepInput::default();
        // Started by a press (the caller's edge); the key stays down.
        assert!(lion.start_fight(&spec));
        for _ in 0..24 + 16 + 16 {
            lion.step(&held, &terrain, 2240.0);
        }
        assert!(lion.fighting(), "the hold keeps the chain running");
        assert_eq!(
            lion.fight_blow_runs(),
            3,
            "blow one, blow two, the cycle begun — every junction asked by the key itself"
        );
        assert_eq!(lion.fight_blow(), 0, "cycled back to the first animation");
        // Let go mid-cycle, before the next junction: the running blow
        // finishes and the hide comes. The cycle's first blow is 24
        // rows and 56 steps in it sits 16 rows deep, so its end row —
        // the next junction — is 8 steps away: step to it with the
        // key held, THEN release; the release before any further
        // junction ends the chain.
        for _ in 0..8 {
            lion.step(&held, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow_runs(), 4, "the held key answers that junction too");
        // The released blow (16 rows) runs out, its hide (12) starts,
        // and after the hide the fight is simply over.
        for _ in 0..16 + 6 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(
            lion.action(),
            Action::FightEnd,
            "released before the next row: the bag comes out"
        );
        for _ in 0..6 + 8 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(!lion.fighting(), "and the hide ran whole");
    }

    #[test]
    fn a_held_key_does_not_run_the_machete_like_the_packa() {
        // The other half of the rule above, at the player's word: the
        // machete answers the same for a long press and for a key stroke,
        // and it should not run like the packa. A spec that does not
        // answer a held key (`chain_on_hold` false — what `load_fight`
        // builds for the machete) plays the ONE attack its rows write and
        // sheathes it however long the key stays down; a fresh press after
        // that is a new attack, because presses are never refused.
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
        spec.chain_on_press = true;
        let held = StepInput {
            use_held: true,
            ..StepInput::default()
        };
        assert!(lion.start_fight(&spec), "started by the press edge");
        for _ in 0..24 {
            lion.step(&held, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow_runs(), 1, "its first blow, and no second one");
        assert_eq!(
            lion.action(),
            Action::FightEnd,
            "the key is still down and the bag comes out anyway"
        );
        for _ in 0..12 {
            lion.step(&held, &terrain, 2240.0);
        }
        assert!(!lion.fighting(), "one long press is one attack");
        assert!(lion.start_fight(&spec), "a press is still a new attack");
    }

    #[test]
    fn the_cycles_of_a_chain_drop_the_drawing_of_the_weapon() {
        // `[A_FIGHT]` opens with the machete coming out of the bag —
        // `1,300 2,300 3,300` reach behind the lion's back — and that
        // opening belongs to the FIRST attack only. A cycle back to
        // that blow plays the state's cycle version (`FightSpec::
        // cycle_replay`: its strike from its own first `ATC_ON` row),
        // which here is SHORTER than the full rows. The timings say
        // which one ran: 24 ticks for the opening press, 8 for every
        // cycle after it.
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
        spec.chain_on_press = true;
        spec.cycle_replay = Some(blow(8, vec![(0, 3)]));
        let still = StepInput::default();
        assert!(lion.start_fight(&spec));
        // First press: the FULL first blow — this is the moment the
        // weapon leaves the bag, and its rows play.
        for _ in 0..23 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow_runs(), 1, "23 ticks in and the full opening still runs");
        assert!(!lion.start_fight(&spec), "the second press waits");
        lion.step(&still, &terrain, 2240.0);
        assert_eq!(lion.fight_blow_runs(), 2, "answered by the second blow at its end");
        // Cycle #1 back to the first blow: the cycle version, 8 ticks.
        assert!(!lion.start_fight(&spec), "the third press waits");
        for _ in 0..7 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow(), 1, "still the second blow, 7 ticks into its 16");
        for _ in 0..9 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow(), 0, "cycled to the first blow");
        assert_eq!(lion.fight_blow_runs(), 3);
        for _ in 0..7 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow_runs(), 3, "7 ticks into a cycle of the first blow");
        assert!(!lion.start_fight(&spec), "the fourth press waits");
        lion.step(&still, &terrain, 2240.0);
        assert_eq!(
            lion.fight_blow_runs(),
            4,
            "the cycle lasted 8 ticks, not the full 24 — the drawing did not play again"
        );
        // And let go: the chain ends with its hide like any other.
        for _ in 0..16 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::FightEnd, "the bag comes out when the pressing stops");
    }

    #[test]
    fn a_press_during_the_sheathe_comes_straight_back_out() {
        // `[A_FIGHT_END]` writes `A_FIGHT(6)=K_FIRE,K_F1` in its own
        // header: the sheathe itself raises the attack back. A press
        // made while the weapon is going back answers from the
        // sheathe — the chain goes on, and the hide that follows the
        // new blow plays WHOLE, not with the rows this one left.
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let mut spec = fight_of(vec![blow(24, vec![(5, 10)])]);
        spec.chain_on_press = true;
        let still = StepInput::default();
        assert!(lion.start_fight(&spec));
        // One whole blow with NO press waiting at its end: the state
        // walks past its loop row into the hide.
        for _ in 0..24 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::FightEnd, "the sheathe runs");
        for _ in 0..4 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(
            !lion.start_fight(&spec),
            "a press inside the sheathe is kept, not spent on a new attack"
        );
        lion.step(&still, &terrain, 2240.0);
        assert_eq!(lion.action(), Action::Fight, "and the sheathe answers it straight back out");
        assert_eq!(lion.fight_blow_runs(), 2, "one more blow at the loop row");
        // Let it run out: the hide after the chained blow is the
        // whole 12-row picture, not the 8 rows the first left.
        for _ in 0..24 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::FightEnd, "the hide again");
        for _ in 0..11 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(
            lion.action(),
            Action::FightEnd,
            "eleven ticks in it still runs: re-started whole, not resumed"
        );
        for _ in 0..2 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::Idle, "and then the fight is over");
    }

    #[test]
    fn one_press_is_one_blow_and_the_next_press_the_blow_after_it() {
        // His states write more than one blow: `[A_FIGHT]` arms two
        // strikes (`8,300,ATC_ON … 13,100,ATC_OFF`, then a second
        // wind-up and `17,100,ATC_ON`) and `A_FG_PACKA` writes
        // `15,200,GOTO 8` to run its thrust again. One press answers ONE
        // of them; the rows the state writes after that blow are not
        // played unless he asks for them. The next press is answered at
        // the row where the first blow ends — the same pose, no sheathe
        // stitched between — and a press made after the LAST blow starts
        // a fresh attack, as ever.
        let terrain = flat_terrain();
        let still = StepInput::default();
        let mut two_blows = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
        // The two-blow shapes in this level — `[A_FIGHT]` with its two
        // armed windows, `[A_FG_PACKA]` with its `GOTO` — are exactly
        // the four states that also raise themselves (`A_FIGHT(x)=
        // K_FIRE`), so this fixture carries that too.
        two_blows.chain_on_press = true;

        // One press: one blow, then the machete away.
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        assert!(lion.start_fight(&two_blows));
        for _ in 0..24 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_blow(), 0, "one press runs one blow, whatever rows are left");
        assert_eq!(lion.action(), Action::FightEnd, "and then sheathes");

        // Two presses: the second answers with the state's own next
        // blow, at the row the first one ended.
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        assert!(lion.start_fight(&two_blows), "the first press starts the first blow");
        for _ in 0..10 {
            lion.step(&still, &terrain, 2240.0);
        }
        let pressed = lion.start_fight(&two_blows);
        assert!(!pressed, "a press inside a swing waits, it does not start another");
        assert_eq!(lion.fight_blow(), 0, "the first swing is still running to its end");
        for _ in 0..14 {
            lion.step(&still, &terrain, 2240.0);
        }
        let next = lion.fight_blow();
        assert_eq!(next, 1, "the press is answered by the next blow of the attack");
        assert_eq!(lion.action(), Action::Fight, "the pose goes on — no sheathe between blows");
        assert_eq!(lion.fight_blow_count(), 2, "and this attack writes no third");
        for _ in 0..3 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.fight_hit_open(), "the second blow is out at the rows IT armed");
        for _ in 0..13 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.action(), Action::FightEnd, "the last blow is followed by the end");
        for _ in 0..13 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(!lion.fighting(), "and the fight is over");
    }

    #[test]
    fn a_jump_or_a_step_back_answers_out_of_the_swing() {
        // A swing is not a commitment he cannot leave. His own state
        // names the way out (`A_FIGHT(1)=K_JUMP` raises `A_JUMP_S`,
        // `A_FG_PACKA(1)=K_JUMP` the same); this engine answers that
        // key at any row of the pose, and the direction key on the far
        // side of his facing with it — the step back. Neither leaves a
        // sheathe running behind him.
        let terrain = flat_terrain();
        let still = StepInput::default();
        let spec = fight_spec(vec![(5, 10)]);

        // The jump key, in the middle of the rows.
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        assert!(lion.start_fight(&spec));
        for _ in 0..6 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.fighting(), "the swing is running");
        let space = StepInput {

            dir: 0,

            push: 0,
            jump_pressed: true,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        lion.step(&space, &terrain, 2240.0);
        assert!(!lion.fighting(), "the jump answers out of the pose");
        assert!(lion.vy < 0.0, "and he is leaving the ground");
        assert_eq!(lion.action(), Action::Air);

        // The step back: he faces right, and holds left.
        let mut lion = Lion::new(300.0, 640.0);
        let right = StepInput { dir: 1, push: 1, ..still };
        for _ in 0..10 {
            lion.step(&right, &terrain, 2240.0);
        }
        assert_eq!(lion.facing, Facing::Right, "walking right faces right");
        let x0 = lion.x;
        assert!(lion.start_fight(&spec), "the attack plants him");
        for _ in 0..6 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.fighting() && lion.x == x0, "and holds him there");
        let back = StepInput { dir: -1, push: -1, ..still };
        lion.step(&back, &terrain, 2240.0);
        assert!(!lion.fighting(), "the step back answers out of the pose");
        for _ in 0..10 {
            lion.step(&back, &terrain, 2240.0);
        }
        assert!(lion.x < x0, "and he walks back the way he faced the swing");
    }

    #[test]
    fn a_blow_starts_out_of_the_walk_and_plants_the_feet() {
        // Both orders of the keys answer, because his script does not
        // know which came first: `[A_DRAP]` and `[A_WALK]` write the same
        // raisers (`A_FIGHT(1)=K_FIRE,K_F1`, `A_FG_PACKA(1)=K_FIRE,K_F2`).
        // So a press while walking starts the ground pose — and the pose is
        // still planted: the stride's speed goes at the entry, exactly as
        // a chained next blow drops it, and what moves him through the
        // swing after that is the state's own `FC` rows
        // (`the_blow_carries_him_only_while_a_key_toward_it_is_held`).
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        let spec = fight_spec(vec![(5, 10)]);
        let still = StepInput::default();

        // Walking: past the Idle/Walk line for certain.
        let forward = StepInput { dir: 1, push: 1, ..still };
        for _ in 0..20 {
            lion.step(&forward, &terrain, 2240.0);
        }
        assert!(lion.vx.abs() > 5.0, "he is walking: vx {}", lion.vx);
        assert!(lion.start_fight(&spec), "arrow first, tool second: the blow starts");
        assert_eq!(lion.action(), Action::Fight);
        assert_eq!(lion.vx, 0.0, "and the pose plants his feet as it begins");
    }

    #[test]
    fn the_air_blow_keeps_its_air_body() {
        // The `_UP` poses are raised on air by their own records, and the
        // ground poses plant the feet: an air swing keeps whatever speed
        // the body already has (`start_fight` zeroes `vx` for the ground
        // variants only).
        let mut lion = Lion::new(300.0, 400.0); // mid-jump, falling
        lion.vx = 30.0; // plainly faster than the standing line
        let spec = FightSpec {
            variant: FightVariant::Up,
            ..fight_spec(vec![(3, 8)])
        };
        assert!(!lion.grounded(), "on air");
        assert!(lion.start_fight(&spec), "the air pose takes the air body");
        assert_eq!(lion.action(), Action::FightUp);
        assert_eq!(lion.vx, 30.0, "and none of it is taken away");
    }

    #[test]
    fn the_blow_carries_him_only_while_a_key_toward_it_is_held() {
        // `A_FIGHT` writes its step into its art rows — `9,300,FC 100,0`
        // `10,500,FC 90,0` `11,500,FC 90,0` `15,300,FC 100,0` `19,200,
        // FC 120,0` — and a state that writes none (the `_UP` poses, the
        // pickaxe cut) stands its ground. The engine carries the body on
        // those rows only, and nowhere else: here the pull is pinned to
        // eight ticks of a test state, so the distance it adds is those
        // eight ticks and nothing more. And the carry answers the key:
        // it runs while a direction toward the facing is HELD, and not
        // otherwise — "character should go forward during attacking
        // only when is pressed directional arrow" — so the same rows
        // that slide him with the key held plant him feet-fast without
        // it.
        let terrain = flat_terrain();
        let still = StepInput::default();
        fn walking_right(terrain: &Terrain) -> Lion {
            // Faces him right first, so the right key is the key TOWARD
            // the blow and the left key is the step back.
            let mut lion = Lion::new(300.0, 640.0);
            settle(&mut lion, terrain);
            let key = StepInput { dir: 1, push: 1, ..StepInput::default() };
            for _ in 0..10 {
                lion.step(&key, terrain, 2240.0);
            }
            assert_eq!(lion.facing, Facing::Right, "walking right faces right");
            lion
        }

        let mut walk_in = walking_right(&terrain);
        settle(&mut walk_in, &terrain); // stand him, but keep the facing
        assert_eq!(walk_in.facing, Facing::Right);
        let x_at = walk_in.x;
        let planted = fight_spec(vec![(5, 10)]);
        assert!(walk_in.start_fight(&planted), "a standing body may start");
        let mut lion = walk_in;
        for _ in 0..24 + 11 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_phase, 2, "the plain pose ran to its last row");
        assert_eq!(lion.x, x_at, "a state with no `FC` row does not step");

        let mut stepping = fight_spec(vec![(5, 10)]);
        // The units are the state's own: 100 of `FC` is half a walk.
        stepping.blows[0].pull = vec![(5, 12, FC_PX_PER_UNIT * 100.0)];

        // No key at all: the rows run, the feet stay down.
        let mut lion = walking_right(&terrain);
        settle(&mut lion, &terrain);
        let x_at = lion.x;
        assert!(lion.start_fight(&stepping));
        for _ in 0..24 + 11 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_phase, 2, "the pose ran its rows to the last one");
        assert_eq!(
            lion.x, x_at,
            "unasked, the blow plants him: no press, no carry"
        );

        // The key toward the facing: now the rows carry him their full
        // length — and nothing beyond it, because the pose's planted
        // shadow still owns the keys while its rows run. Measured at
        // the pose's own last row: a step PAST it is ordinary walking
        // again, and this is the test of what the pose carries.
        let mut lion = walking_right(&terrain);
        settle(&mut lion, &terrain);
        let x_at = lion.x;
        assert!(lion.start_fight(&stepping));
        let toward = StepInput { dir: 1, push: 1, ..still };
        // The fixture's rows: 24 ticks of the blow, and its end's
        // first 11. The LAST end step is then a step with the body
        // still inert (the pose ends mid-step on it) — one step more
        // would be ordinary walking on the still-held key, and this
        // measures the pose's carry alone.
        for _ in 0..24 + 11 {
            lion.step(&toward, &terrain, 2240.0);
        }
        assert_eq!(lion.fight_phase, 2, "the end pose is on its last row");
        let carried = lion.x - x_at;
        let expected = FC_PX_PER_UNIT * 100.0 * 8.0 * PHYS_DT;
        assert!(
            (carried - expected).abs() < 0.05,
            "the `FC` rows carry him exactly their length: {carried} vs {expected}"
        );
    }

    #[test]
    fn an_air_attack_ends_at_itself_and_not_in_the_ground_recovery() {
        // The `_UP` poses name no end state: `[A_FIGHT_UP]`'s last rows
        // hand back to the jump (`A_FIGHT_UP(9)=AC_BREAK_NEXT` → A_JUMP).
        // Playing the ground `A_FIGHT_END` there was the air attack
        // holding a crouching pose in mid-air.
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 400.0); // mid-jump, falling
        let spec = FightSpec {
            variant: FightVariant::Up,
            ..fight_spec(vec![(3, 8)])
        };
        let still = StepInput::default();
        assert!(lion.start_fight(&spec));
        assert_eq!(lion.action(), Action::FightUp, "the air pose his state names");
        for _ in 0..24 {
            lion.step(&still, &terrain, 2240.0);
        }
        assert!(lion.vy > 0.0, "the air body keeps falling through the pose");
        assert!(!lion.fighting(), "and the state ends at its own last row");
        assert_ne!(lion.action(), Action::FightEnd, "no ground recovery follows it");
    }

    #[test]
    fn a_hit_takes_energy_and_answers_with_his_own_dostal() {
        let terrain = flat_terrain();
        let mut lion = Lion::new(300.0, 640.0);
        settle(&mut lion, &terrain);
        // The authored `damage=` of a rhino standing at his right hand.
        assert!(lion.hit_from(340.0, 10.0, 24), "a strike that reaches him lands");
        assert_eq!(lion.energy(), 90.0);
        assert_eq!(lion.action(), Action::Hit, "and his script's answer is the reaction");
        assert!(lion.vx < 0.0, "the `I -320,-250` throws him away from the striker");

        // The reference build's own gate (PR-539's `hit_cd`): while the
        // reaction runs, no second hit lands — one blow, one loss.
        let mut steps = 0;
        while steps < 20 {
            assert!(!lion.hit_from(340.0, 10.0, 24), "step {steps}: the grace holds");
            lion.step(&StepInput::default(), &terrain, 2240.0);
            steps += 1;
        }
        assert_eq!(lion.energy(), 90.0, "one blow takes one bite");

        // The window's length is the reaction's own rows, not a feel:
        // this engine arms the immunity for exactly the `len_ticks` its
        // `A_DOSTAL` art is counted on, and the blink spans that one
        // window (2026-11-30, the user; the shipped game counted a
        // separate 30-iteration gate there, but the readable data
        // records no visual for it).
        let mut extra = 0;
        while !lion.hit_from(340.0, 10.0, 24) {
            assert!(lion.blinking(), "the blink is the same window");
            lion.step(&StepInput::default(), &terrain, 2240.0);
            extra += 1;
            assert!(extra < 200, "the window is the reaction's rows, not longer");
        }
        let held = (steps + extra) as f32 * PHYS_DT;
        assert!(
            (held - 24.0 * PHYS_DT).abs() < 2.0 * PHYS_DT,
            "it holds exactly the reaction's 24 ticks: {held:.3}s"
        );
        assert_eq!(lion.energy(), 80.0, "and out of it the next bite lands");
    }

        /// The level's `kilof` row is one chip of 0.1 s and `A_KILOF`'s rows
    /// loop: a climb is MANY pulls at the rock, so the sound is asked once
    /// per pass of those rows. Playing it at the press and nowhere else made
    /// a six-pull climb sound like one tap. And it is asked at the pass's
    /// BLOW — `chop_ticks` in, where the state's `m` word commands the
    /// lift and its art is fully extended into the rock — not at the pass
    /// opening: the ear heard the chip before the picture hit the wall
    /// (2026-11-30).
    #[test]
    fn every_pull_at_the_rock_is_heard() {
        let ground = Terrain::from_polylines(
            &[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]],
            700.0,
        );
        let zone = ChiselZone {
            x1: 1760.0,
            y1: 590.0,
            x2: 1832.0,
            y2: 620.0,
            end_y: 380.0,
            step: (9.0, -40.0),
            pass_ticks: 45,
            // The authored figure for ZARIA.01 is 96 of 120 — the ninth row
            // of the ten its loop keeps — but this fixture is the generic
            // zone, so any offset must be honored the same way.
            chop_ticks: 18,
        };
        let still = StepInput::default();
        let mut lion = Lion::new(1790.0, 620.0);
        for _ in 0..20 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.start_chisel(), "the cut begins");
        let mut at: Vec<i64> = Vec::new();
        for tick in 0..400_i64 {
            lion.step(&still, &ground, 2240.0);
            if lion.just_chopped() {
                at.push(tick);
            }
            if !lion.chiselling() {
                break;
            }
        }
        assert!(at.len() >= 5, "this climb is {} pulls at the rock", at.len());
        // Not the press: the press arms nothing. The first chip is the
        // first pass's blow, 18 ticks into it, and every pass after it
        // asks at the same place in itself — exact, not approximate,
        // because the arming is one piece of arithmetic per pass.
        assert_eq!(at[0], zone.chop_ticks, "asked at the blow of the first pull");
        let gaps: Vec<i64> = at.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(
            gaps.iter().all(|g| *g == zone.pass_ticks),
            "one sound per pass of its rows, at its blow: {gaps:?}"
        );
    }

#[test]
    fn the_pickaxe_climb_goes_on_while_the_rhino_takes_its_bite() {
        // The reference build measured the original doing exactly this:
        // "damage 10 -> lion energy 90" mid-climb, the climb unbroken.
        // `[A_KILOF]` is the one lion state that writes no `A_DOSTAL`
        // exit, and this engine reads that as the climb not stopping.
        let ground = Terrain::from_polylines(
            &[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]],
            700.0,
        );
        let zone = ChiselZone {
            x1: 1760.0,
            y1: 590.0,
            x2: 1832.0,
            y2: 620.0,
            end_y: 380.0,
            step: (9.0, -40.0),
            pass_ticks: 45,
            chop_ticks: 0,
        };
        let still = StepInput::default();
        let mut lion = Lion::new(1790.0, 620.0);
        for _ in 0..20 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.start_chisel(), "the cut begins");
        for _ in 0..10 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        let (y0, energy0) = (lion.y, lion.energy());
        assert!(lion.chiselling() && y0 < 620.0, "and he is up the rock");
        assert!(lion.hit_from(1790.0, 10.0, 24), "the rhino's bite lands");
        assert_eq!(lion.energy(), energy0 - 10.0, "the number moves as the original's line says");
        assert!(lion.chiselling() && !lion.hurting(), "the climb does not stop");
        // …and there is NO blink at the rock: his climb pose is the only
        // thing on screen and the player asked for that pose and nothing
        // over it (the user, 2026-12-01: "in case of using kilof on wall
        // blink should dissapeard"). What the bite leaves him instead is
        // the invisible half — the immunity, for the whole of the
        // animation that hid the reaction ("for whole animation
        // character should have i-frame(be immortal)").
        let left = lion.chisel_ticks;
        assert!(left > 24, "this test needs a climb outlasting the reaction: {left} ticks left");
        let mut rows = 0;
        while lion.chiselling() && rows < left + 3 * zone.pass_ticks {
            assert!(!lion.blinking(), "row {rows} of the climb, and blinking");
            assert!(lion.in_hit_window(), "row {rows}: the climb is the i-frame window");
            assert!(
                !lion.hit_from(1790.0, 10.0, 24),
                "row {rows}: and no second bite reaches him up the rock"
            );
            rows += 1;
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(
            rows > left + zone.pass_ticks,
            "the window held past the pass it was armed in: {rows} of {} rows",
            left + 3 * zone.pass_ticks
        );
        assert!(lion.chiselling(), "and the climb outlasted the reaction it was paid for");
        for _ in 0..6 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(!lion.blinking(), "no blink at the rock, at all");
        for _ in 0..20 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.y < y0, "still climbing: y={} was {}", lion.y, y0);
    }

    /// The same answer in the water. A bite there can only ever come
    /// from what lives there — the level's fish — and `A_WPAD` runs
    /// `F=0,0 G=0,0` with its rows under `lock`: no other state may
    /// take the body while it does. So the energy is paid and the
    /// plunge goes on, exactly as mid-climb.
    #[test]
    fn a_bite_in_the_water_is_paid_for_and_never_cuts_the_plunge() {
        let ground = Terrain::from_polylines(&[vec![pt(736, 694), pt(984, 686)]], 700.0);
        let mut pool = Water::from_rect([988, 645, 1340, 750], 300, 5);
        pool.exit_pos = Some((1020.0, 692.0));
        let still = StepInput::default();
        let mut lion = Lion::new(1090.0, 620.0);
        for _ in 0..40 {
            lion.set_water(Some(pool));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.diving(), "the pool takes him: A_WPAD is running");
        let before = lion.energy();
        assert!(lion.hit_from(1090.0, 20.0, 24), "the fish's authored 20 lands");
        assert_eq!(lion.energy(), before - 20.0, "and it is paid for");
        assert!(!lion.hurting(), "the water keeps the body: no throw-back");
        // Under water the window IS still shown: the dive pose is his own
        // art and carries no other signal that a bite landed, so the
        // blink spans the rest of the plunge (`hit_from`,
        // `holds_body_ticks`) — the answer the player asked for at the
        // rock and the boulder, where the tool pose says the act itself,
        // is the opposite one (no blink), and a ladder or a rope keeps
        // the ordinary one.
        let left = lion.dive_ticks.max(lion.exit_ticks);
        assert!(left > 24, "the plunge outlasts the reaction: {left} rows left");
        for row in 0..left {
            assert!(lion.blinking(), "row {row} of the {left} under water, and not blinking");
            lion.set_water(Some(pool));
            lion.step(&still, &ground, 2240.0);
        }
        assert!(lion.diving() || lion.diving_out(), "the plunge is not cut short by the bite");
    }

    /// The stick's gesture at a boulder answers a blow the way the
    /// pickaxe's climb at the rock does — the work goes on, the pose is
    /// shown without a blink over it, and the rest of the gesture is the
    /// i-frame window (the user, 2026-12-01: "same behaviour like with
    /// kilof should be with stick"). `[A_KAMIEN]` does name an
    /// `A_DOSTAL` exit at its first row; the player's eye over the two
    /// tools outranks that record here.
    #[test]
    fn the_stick_gesture_at_a_boulder_answers_a_blow_like_the_pickaxe() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
        let still = StepInput::default();
        let mut lion = Lion::new(300.0, 599.0);
        for _ in 0..4 {
            lion.step(&still, &ground, 2000.0);
        }
        let gesture = 100;
        assert!(lion.start_pry(gesture), "the stick is in the stone");
        let energy0 = lion.energy();
        assert!(lion.hit_from(340.0, 10.0, 24), "the blow lands");
        assert_eq!(lion.energy(), energy0 - 10.0, "and is paid for");
        for row in 0..lion.pry_ticks {
            assert!(lion.prying(), "row {row}: the work on the boulder goes on");
            assert!(!lion.blinking(), "row {row} of the work, and blinking");
            assert!(lion.in_hit_window(), "row {row}: the gesture is the i-frame window");
            assert!(
                !lion.hit_from(340.0, 10.0, 24),
                "row {row}: no second blow reaches him at the stone"
            );
            lion.step(&still, &ground, 2000.0);
        }
        // Out of the gesture he answers a blow as anywhere else — the
        // window went with the gesture it was measured on, so a few more
        // ticks and the next one lands.
        assert!(!lion.prying(), "the gesture ended at its own length");
        assert!(!lion.blinking(), "and no blink was seen at the stone");
        for _ in 0..6 {
            lion.step(&still, &ground, 2000.0);
        }
        assert!(!lion.in_hit_window(), "and the window ended with the gesture");
        assert!(lion.hit_from(340.0, 10.0, 24), "the next one lands");
        assert_eq!(lion.action(), Action::Hit, "the reaction, as on open ground");
        assert!(lion.blinking(), "and its blink");
    }

    /// A tool held out at NOTHING is not an act on anything, so it buys
    /// no i-frames and its pose does not hide the hit reaction: the blow
    /// is answered as on open ground, with the reaction and its blink,
    /// and the window is the reaction's rows and no longer (the user,
    /// 2026-12-01: "this behavious should only touch case when item is
    /// used in proper places, using it in air not giving effect of
    /// immortality nor cancel blinking").
    #[test]
    fn a_tool_held_out_at_nothing_is_hit_like_anything_else() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
        let still = StepInput::default();
        let mut lion = Lion::new(300.0, 599.0);
        for _ in 0..4 {
            lion.step(&still, &ground, 2000.0);
        }
        // The pose is held by the key — `A_KILOF_PR(1)=!K_FIRE` is its
        // first way out, so the caller's held key is what keeps it up.
        let hold = StepInput {
            use_held: true,
            ..StepInput::default()
        };
        assert!(lion.start_wind(ItemKind::Pickaxe), "the pickaxe out at nothing");
        for _ in 0..10 {
            lion.step(&hold, &ground, 2000.0);
        }
        assert!(lion.wind_tool().is_some(), "the pose is still running");
        let energy0 = lion.energy();
        assert!(lion.hit_from(340.0, 10.0, 24), "the blow lands");
        assert_eq!(lion.energy(), energy0 - 10.0);
        assert_eq!(lion.action(), Action::Hit, "and his answer is the reaction");
        assert!(lion.blinking(), "the blink, as anywhere else");
        let mut steps = 0;
        while !lion.hit_from(340.0, 10.0, 24) {
            lion.step(&hold, &ground, 2000.0);
            steps += 1;
            assert!(steps < 200, "the window is the reaction's rows");
        }
        // The gesture's own length (40 ticks here) is not a window: the
        // second blow landed well before it would have run out.
        assert!(steps < 40, "the tool at nothing bought him nothing: {steps} ticks");
        assert!(lion.wind_tool().is_none(), "and a blow ends the tool held out");
    }

    #[test]
    fn a_balloon_fills_him_to_full_and_never_past_it() {
        // The reference build's shipped pickup path (PR-536): at full
        // energy the balloon is skipped outright, and the +32 it gives
        // stops at the full 100.
        let mut lion = Lion::new(300.0, 600.0);
        assert!(!lion.heal(32.0), "full already: the pickup does not happen");
        assert!(lion.hit_from(340.0, 60.0, 24));
        assert_eq!(lion.energy(), 40.0);
        assert!(lion.heal(32.0));
        assert_eq!(lion.energy(), 72.0);
        assert!(lion.heal(32.0));
        assert_eq!(lion.energy(), ENERGY_AT_START, "and never past the full");
        assert!(!lion.heal(32.0), "full again: skipped again");
    }

    /// The level's ending: `A_ODLOT` runs the platformer out. Every row
    /// of it is under `lock` with `G=0,0` and `T=30,30`, so while the
    /// animal carries him off nothing of his own is answered — no walk,
    /// no jump, no swing, no falling — and the only way out is the
    /// length of those rows. `2,300,RDIR` turns the pair right.
    #[test]
    fn the_departure_runs_the_platformer_out() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
        let still = StepInput::default();
        let left = StepInput { dir: -1, push: -1, ..still };
        let mut lion = Lion::new(400.0, 599.0);
        for _ in 0..30 {
            lion.step(&left, &ground, 2000.0);
        }
        assert!(lion.grounded() && lion.vx < 0.0, "walking when the animal takes him");

        // The level's last animal raises this one; no key of his does.
        assert!(lion.start_departure(93));
        assert_eq!(lion.action(), Action::Departure);
        assert!(matches!(lion.facing, Facing::Right), "`2,300,RDIR`: the pair turns right");

        // Held down through every row: the body is being carried.
        let carried = StepInput {
            dir: 1,
            push: 1,
            jump_pressed: true,
            jump_held: true,
            ..still
        };
        let taken = (lion.x, lion.y);
        for _ in 0..92 {
            lion.step(&carried, &ground, 2000.0);
            assert_eq!((lion.x, lion.y), taken, "no key and no weight runs here");
            assert_eq!(lion.action(), Action::Departure);
        }
        assert!(!lion.start_fight(&fight_spec(vec![(6, 12)])), "no swing either");
        lion.step(&carried, &ground, 2000.0);
        assert!(lion.departed(), "the state's own length is the only way out");

        // What is left after it: the last picture, held. The shipped
        // script ends at `A_DEAD`, and this engine has no end-of-level
        // to hand him to, so nothing is asked of him any more.
        for _ in 0..600 {
            lion.step(&carried, &ground, 2000.0);
        }
        assert_eq!((lion.x, lion.y), taken, "the two of them, gone");
        assert_eq!(lion.action(), Action::Departure);
        assert!(!lion.start_departure(93), "and it is not asked twice");
    }

    /// What a life costs, as the user asked to see it (2026-11-30):
    /// "Air is escaping from the lion side like from a balloon". That
    /// is the authored `A_DEAD`: its rows run, the platformer answers
    /// none of them, and the state's own length — the caller's count
    /// up to `AC_TIME` — is the only way out, with a key (the record's
    /// `|K_ANY`) cutting it short.
    #[test]
    fn a_lost_life_deflates_him_before_the_next_one_runs() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
        let still = StepInput::default();
        let mut lion = Lion::new(400.0, 599.0);
        let run = StepInput { dir: 1, push: 1, jump_held: true, ..still };
        for _ in 0..30 {
            lion.step(&run, &ground, 2000.0);
        }
        assert!(lion.grounded() && lion.vx > 0.0, "running when the life is spent");

        lion.start_deflating(60);
        assert!(lion.deflating());
        assert_eq!(lion.action(), Action::Death, "the picture is the deflation");
        let flat = (lion.x, lion.y);
        for _ in 0..59 {
            lion.step(&run, &ground, 2000.0);
            assert_eq!((lion.x, lion.y), flat, "no key and no weight runs here");
            assert_eq!(lion.action(), Action::Death);
        }
        lion.step(&run, &ground, 2000.0);
        assert!(!lion.deflating(), "the state's own length is one way out");

        // And the next life runs again.
        for _ in 0..10 {
            lion.step(&run, &ground, 2000.0);
        }
        assert_ne!((lion.x, lion.y), flat, "he is asked to move again");
        assert_ne!(lion.action(), Action::Death);
    }

    /// `A_DEAD(33)=|K_ANY`: the state names any key as its way out.
    #[test]
    fn a_key_skips_the_deflation() {
        let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
        let still = StepInput::default();
        let mut lion = Lion::new(400.0, 599.0);
        lion.start_deflating(600);
        assert!(lion.deflating());
        lion.skip_deflation();
        assert!(!lion.deflating(), "the key is the record's own exit");
        lion.step(&still, &ground, 2000.0);
        assert_ne!(lion.action(), Action::Death, "and the next life answers right away");
    }

    /// `A_RZUT` is a gesture with a row list of its own: it runs exactly
    /// those rows, with the feet planted and the body nowhere nearer the
    /// target than it was, and then his arm is back. The caller watches
    /// `throw_done` for the row it lets go at, so the count is part of
    /// the contract, not an implementation detail.
    #[test]
    fn the_throw_gesture_runs_the_rows_its_record_writes() {
        let terrain = flat_terrain();
        let mut lion = Lion::new(400.0, 640.0);
        settle(&mut lion, &terrain);
        let (x0, y0) = (lion.x, lion.y);

        assert!(lion.start_throw(72), "on the ground, asked once, it starts");
        assert_eq!(lion.action(), Action::Throw);
        let mut steps = 0;
        while lion.throwing() && steps < 400 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
            steps += 1;
            assert_eq!(lion.throw_done(), steps, "the count is the rows it has played");
            assert!(lion.grounded(), "the gesture never leaves the ground");
        }
        assert_eq!(steps, 72, "the rows the record writes are the rows it runs");
        assert!(!lion.throwing());
        assert_eq!(lion.action(), Action::Idle, "then his arm is back");
        assert_eq!((lion.x, lion.y), (x0, y0), "he throws standing still");
        lion.step(&StepInput::default(), &terrain, 2240.0);
        assert_eq!(lion.throw_done(), 0, "a finished gesture keeps no count");

        // Asked again while it is running, it is not a longer gesture.
        assert!(lion.start_throw(72));
        assert!(!lion.start_throw(72), "one gesture at a time");
        lion.step(&StepInput::default(), &terrain, 2240.0);
        assert!(lion.throwing());

        // Off the ground his script keeps a different record (`A_RZUT_UP`)
        // and the ground pose hands itself to `A_FALL_DOWN` on air, so
        // the walk-and-throw ask is refused rather than answered wrong.
        let mut air = Lion::new(400.0, 640.0);
        settle(&mut air, &terrain);
        let jump = StepInput {
            dir: 1,
            push: 1,
            jump_pressed: true,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        for _ in 0..20 {
            air.step(&jump, &terrain, 2240.0);
        }
        assert!(!air.grounded(), "he is off the ground");
        assert!(!air.start_throw(72), "and the throw is refused");
    }

    /// A blow is raised over every state (`AC_ENEMY_ATC` out of `A_RZUT`
    /// in his own record): the gesture stops, and its release count goes
    /// with it — the fruit was never let go, so it is still in the bag.
    #[test]
    fn a_blow_cancels_a_throw_before_the_hand_opens() {
        let terrain = flat_terrain();
        let mut lion = Lion::new(400.0, 640.0);
        settle(&mut lion, &terrain);
        assert!(lion.start_throw(72));
        for _ in 0..30 {
            lion.step(&StepInput::default(), &terrain, 2240.0);
        }
        assert_eq!(lion.throw_done(), 30, "the count is where the caller can see it");
        assert!(lion.hit_from(500.0, LION_CONTACT_DAMAGE, 24));
        assert!(!lion.throwing(), "the blow answers the gesture");
        assert_eq!(lion.action(), Action::Hit);
        assert_eq!(lion.throw_done(), 0, "so no later tick can let go of anything");

        // The other states answer the same way: a throw is not asked for
        // in the middle of another one, and does not start over a blow.
        assert!(!lion.start_throw(72), "not while he is reeling");
    }

    #[test]
    fn zero_energy_is_the_spent_life_and_the_next_one_starts_full() {
        let mut lion = Lion::new(300.0, 600.0);
        assert!(lion.hit_from(340.0, LION_CONTACT_DAMAGE * 3.0, 24));
        assert!(lion.out_of_energy(), "past the full 100 is out");
        lion.restore_energy();
        assert_eq!(lion.energy(), ENERGY_AT_START, "a new life starts as the level began");
        assert!(!lion.out_of_energy());
    }
}
