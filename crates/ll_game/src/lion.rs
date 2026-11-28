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

use crate::terrain::Terrain;

/// Simulation step: 120 Hz. Twice typical vsync, so no render
/// interpolation is needed (physics never lags a rendered frame).
pub const PHYS_DT: f32 = 1.0 / 120.0;

const JUMP_VELOCITY: f32 = 520.0;
const GRAVITY_RISE: f32 = 1200.0;
const GRAVITY_FALL: f32 = 1800.0; // 1.5x rise
const APEX_HANG: f32 = 0.5; // half gravity near the apex while held
const APEX_THRESHOLD: f32 = JUMP_VELOCITY * 0.4;
const MAX_FALL: f32 = 700.0; // 700 px/s * PHYS_DT = 5.8 px/tick, well under thin geometry
const JUMP_CUT: f32 = 0.45; // release while rising → tap hop

/// Hand-over-hand speed on a ladder/rope (px/s). A steady, controllable
/// climb — not the ballistic jump arc — that the climb animation feeds.
pub const CLIMB_SPEED: f32 = 150.0;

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
}

pub struct Animator {
    timeline: Vec<(usize, u32)>,
    tempo: Tempo,
    clock: f32,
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
    /// Uniform steps over a fixed cycle length, looping (walk: the one
    /// tempo that is tuned, not sourced).
    Cycle(f32),
}

impl Animator {
    /// Tuned walk tempo: one full cycle in ~0.5 s regardless of frame
    /// rate. (Other states play their source-durations timelines.)
    pub const WALK_CYCLE_SECONDS: f32 = 0.5;

    pub fn new() -> Self {
        Self { timeline: Vec::new(), tempo: Tempo::LegacyLoop, clock: 0.0 }
    }

    pub fn set_timeline(&mut self, timeline: &StateTimeline, tempo: Tempo) {
        if self.timeline != timeline.timeline {
            self.timeline = timeline.timeline.clone();
            self.clock = 0.0;
        }
        self.tempo = tempo;
    }

    /// Rewind to the start of the timeline (state re-entry, e.g. a new
    /// jump while still holding the previous one's last frame).
    pub fn restart(&mut self) {
        self.clock = 0.0;
    }

    /// Total cycle length in seconds for the current timeline+tempo.
    fn cycle_seconds(&self) -> f32 {
        match self.tempo {
            Tempo::LegacyLoop | Tempo::LegacyHold => {
                self.timeline.iter().map(|(_, d)| *d as f32).sum::<f32>() / 1000.0
            }
            Tempo::Cycle(t) => t,
        }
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
            return 0;
        }
        let total = self.cycle_seconds().max(1e-4);
        self.clock = if self.loops() {
            (self.clock + dt) % total
        } else {
            (self.clock + dt).min(total)
        };
        let step = self.uniform_step();
        let last = self.timeline.len() - 1;
        let mut acc = 0.0;
        let mut entry = 0;
        for (i, (_, d)) in self.timeline.iter().enumerate() {
            acc += step.unwrap_or(*d as f32 / 1000.0);
            entry = i;
            if self.clock < acc || i == last {
                break;
            }
        }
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
    /// The authored stone gesture (`A_KAMIEN`, `seq=stone`): the lion
    /// works on something with the tool in hand. Feet planted, the
    /// gesture played once.
    Pry,
    /// The authored pickaxe climb (`A_KILOF`, `seq=use`): he cuts holds
    /// in the rock and the state's own rows pull him up them. Only the
    /// level's `KILOF_PL` box starts it; only its `RECT` band ends it.
    Chisel,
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
    /// A pickaxe place the level offered this tick (see `ChiselZone`),
    /// set by the caller before each `step`; None otherwise.
    chisel: Option<ChiselZone>,
    /// Ticks left in the current pass of `A_KILOF`'s rows: >0 means he
    /// is cutting holds, and the platformer's laws are not running.
    chisel_ticks: i64,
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
    /// Ticks left of the tool gesture (`A_KAMIEN`, `BY_TIME`), and the
    /// ticks of it already played: the caller releases whatever the lion
    /// is working on when the gesture reaches the row where its art
    /// puts the tool into the thing. See `start_pry`.
    pry_ticks: i64,
    pry_done: i64,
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
}

impl Lion {
    /// Offer (or withdraw) a climbable for the next tick.
    pub fn set_climb(&mut self, zone: Option<ClimbZone>) {
        self.climb = zone;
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
        if self.diving() || self.pry_ticks > 0 || self.climbing {
            return false;
        }
        self.chisel_ticks = z.pass_ticks;
        self.vx = 0.0;
        self.vy = 0.0;
        true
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
        if self.diving() || self.pry_ticks > 0 || self.climbing {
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
        log::info!(
            "the lion goes into the water at ({:.0},{:.0}) facing {:?}{}",
            self.x,
            self.y,
            self.facing,
            match self.dive_carry_to {
                Some(to) => format!(", down the column to the pool at y={to:.0}"),
                None => String::new(),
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

    /// Start the tool gesture: `ticks` is how long the authored state
    /// runs (its row list at its own pacing), so the caller that read
    /// the rows owns the timing. Only a lion standing still on the
    /// ground can begin one, and one gesture cannot be started twice.
    pub fn start_pry(&mut self, ticks: i64) -> bool {
        if self.pry_ticks > 0 || !self.grounded() || self.climbing || ticks <= 0 {
            return false;
        }
        self.pry_ticks = ticks;
        self.pry_done = 0;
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
            climbing_moving: false,
            chisel: None,
            chisel_ticks: 0,
            lift_ticks: 0,
            up_intent: false,
            water: None,
            dive_ticks: 0,
            exit_ticks: 0,
            exit_len: 0,
            dive_done: 0,
            dive_carry_to: None,
            pry_ticks: 0,
            pry_done: 0,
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
        // A dive that was cut short by falling out of the world is over;
        // its rows must not still be running at the spawn.
        self.dive_ticks = 0;
        self.exit_ticks = 0;
        self.dive_done = 0;
        self.dive_carry_to = None;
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

    /// Stand on a temporary support — a gadget's animated surface
    /// (the catapult plant while its throw cycle plays). The caller
    /// re-applies it each tick while active, exactly like terrain
    /// re-grounds every step; walking or jumping off breaks it
    /// naturally. The sentinel index never matches a terrain
    /// segment, so the ordinary grounded-follow just lets go.
    pub fn set_temp_ground(&mut self) {
        self.grounding = Some(usize::MAX);
    }

    pub fn fell_out_of_the_world(&self, world_h: f32) -> bool {
        self.y > world_h
    }

    pub fn action(&self) -> Action {
        if self.dive_ticks > 0 {
            Action::Dive
        } else if self.diving_out() {
            Action::DiveOut
        } else if self.chisel_ticks > 0 {
            Action::Chisel
        } else if self.pry_ticks > 0 {
            Action::Pry
        } else if self.climbing {
            Action::Climb
        } else if self.grounded() && self.up_intent && self.vx.abs() <= 5.0 {
            Action::LookUp
        } else if !self.grounded() {
            Action::Air
        } else if self.vx.abs() > 5.0 {
            Action::Walk
        } else {
            Action::Idle
        }
    }

    pub fn animator(&mut self) -> &mut Animator {
        &mut self.animator
    }

    /// One fixed physics tick. Order follows the `platformer` skill's
    /// feel core: stamps → climb/jump → release cut → gravity → move.
    pub fn step(&mut self, input: &StepInput, terrain: &Terrain, world_w: f32) {
        self.tick += 1;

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
                // One pass of the rows done: `GOTO_REL 3`, again.
                self.chisel_ticks = z.pass_ticks;
            }
            return;
        }

        // Working on something with a tool in hand (`A_KAMIEN`): the
        // authored state is `BY_TIME` — the gesture runs its rows while
        // the feet stay planted at the stone. No walk, no jump, no
        // look-up; losing the ground ends it, as every `CHECK_ALL`
        // state does. The caller watches `pry_done` for the moment the
        // work is actually done.
        let planted = StepInput {
            dir: 0,
            jump_pressed: false,
            jump_held: false,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
        };
        let input = if self.pry_ticks > 0 && self.grounded() && !self.climbing {
            self.pry_ticks -= 1;
            self.pry_done += 1;
            &planted
        } else {
            self.pry_ticks = 0;
            input
        };

        // Climb-pose bookkeeping: the pose advances only while the
        // grip actually moves.
        self.climbing_moving = false;
        self.up_intent = input.up;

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
        // the ordinary laws swap for a steady hand-over-hand slide at
        // CLIMB_SPEED, body gripped to the column, no gravity — hold
        // still and you hang on. Let go, walk off, or reach either end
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
            if input.jump_pressed && self.climbing && !(input.up || input.down) {
                // A pure jump press (Space) while gripping hops off the
                // rung. Up/Down doubles as the jump key, so re-pressing
                // it mid-climb keeps the grip — tapping Up climbs.
                self.climbing = false;
                self.vy = -JUMP_VELOCITY * 0.7;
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
                // Grab intent — with one exception: near the TOP of an
                // extended ladder, Up never (re)grabs: the climb-out
                // already got the lion there, and this keeps its fall
                // from re-gripping itself into a bounce. Down still
                // grabs, and Up below the top zone climbs normally.
                let wants = (input.up || input.down)
                    && self.lift_ticks == 0
                    && !(input.up && self.y <= z.top + STEP_TOL);
                if in_x && in_y && (wants || self.climbing) {
                    if !self.climbing {
                        log::info!(
                            "lion gripping the {} at ({:.0},{:.0})",
                            if z.rope { "rope" } else { "ladder" },
                            self.x,
                            self.y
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
                    self.y = (self.y + dir * CLIMB_SPEED * PHYS_DT).clamp(z.top, z.bottom);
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
            }
            Some(wx) => {
                self.x = wx + BODY_HALF;
                self.vx = 0.0;
            }
            None => self.x = next_x,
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
        let left = StepInput { dir: -1, ..still };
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
        let right = StepInput { dir: 1, ..still };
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
            jump_pressed: false,
            jump_held: false,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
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
        let walk = StepInput { dir: -1, ..StepInput::default() };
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
        let walk = StepInput { dir: 1, ..StepInput::default() };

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

        let input = StepInput { dir: 1, jump_pressed: false, jump_held: false, up: false, down: false, equip_pressed: false, use_pressed: false };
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
                jump_pressed: i == 0,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false,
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
                jump_pressed: i == 0,
                jump_held: i == 0, // released immediately: tap hop
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false,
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
                let input = StepInput { dir: 1, jump_pressed: press, jump_held: held, up: false, down: false, equip_pressed: false, use_pressed: false };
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
            let input = StepInput { dir: 0, jump_pressed: press, jump_held: true, up: false, down: false, equip_pressed: false, use_pressed: false };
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
            commands: Vec::new(),
            moves: Vec::new(),
            loops: Vec::new(),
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
            commands: Vec::new(),
            moves: Vec::new(),
            loops: Vec::new(),
        }
    }

    // A ladder column over the flat floor: rungs x 190..232, y 510..680.
    fn ladder_zone() -> ClimbZone {
        ClimbZone { left: 190.0, right: 232.0, top: 510.0, bottom: 680.0, rope: false }
    }

    #[test]
    fn climbing_up_a_ladder_moves_at_climb_speed_not_a_jump() {
        let mut lion = Lion::new(210.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let up =
            StepInput { dir: 0, jump_pressed: false, jump_held: false, up: true, down: false, equip_pressed: false, use_pressed: false };
        for _ in 0..60 {
            lion.set_climb(Some(ladder_zone()));
            lion.step(&up, &terrain, 2240.0);
        }
        // 0.5 s hand-over-hand: ~75 px up, on the rungs, never a jump arc.
        assert!((lion.y - (680.0 - 75.0)).abs() < 6.0, "y={}", lion.y);
        assert_eq!(lion.action(), Action::Climb);
        assert_eq!(lion.x, 211.0, "gripped to the rung column centre");
        assert!(!lion.grounded());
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
            StepInput { dir: 0, jump_pressed: false, jump_held: false, up: true, down: false, equip_pressed: false, use_pressed: false };
        for _ in 0..60 {
            lion.set_climb(Some(ladder_zone()));
            lion.step(&up, &terrain, 2240.0);
        }
        assert!(!lion.climbing, "the climb ended at the top");
        assert!(lion.grounded(), "standing on the upper platform");
        assert!((lion.y - 520.0).abs() < 1.0, "y={}", lion.y);
        assert_ne!(lion.action(), Action::Climb);
        // Key stays held: no re-grip, no bounce — the lion simply stands.
        for _ in 0..120 {
            lion.set_climb(Some(ladder_zone()));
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
            StepInput { dir: 0, jump_pressed: false, jump_held: false, up: true, down: false, equip_pressed: false, use_pressed: false };
        lion.set_climb(Some(ladder_zone()));
        lion.step(&up, &terrain, 2240.0);
        assert!(lion.climbing_moving(), "hand-over-hand while pushing up");
        for _ in 0..5 {
            lion.set_climb(Some(ladder_zone()));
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
            StepInput { dir: 0, jump_pressed: false, jump_held: false, up: true, down: false, equip_pressed: false, use_pressed: false };
        lion.set_climb(Some(ladder_zone()));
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
            StepInput { dir: 0, jump_pressed: false, jump_held: false, up: true, down: false, equip_pressed: false, use_pressed: false };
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
    fn space_jumps_while_up_never_does() {
        let mut lion = Lion::new(500.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let space =
            StepInput { dir: 0, jump_pressed: true, jump_held: true, up: false, down: false, equip_pressed: false, use_pressed: false };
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
                jump_pressed: i == 35,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false,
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
                dir: 1, // full steering all the way = the maximum leap
                jump_pressed: i == 12,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false,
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
                jump_pressed: i == 30,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false,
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
                jump_pressed: i == 0,
                jump_held: true,
                up: false,
                down: false,
                equip_pressed: false, use_pressed: false,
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

    #[test]
    fn re_pressing_up_keeps_the_grip_a_space_press_hops_off() {
        let mut lion = Lion::new(210.0, 680.0);
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let up_press =
            StepInput { dir: 0, jump_pressed: true, jump_held: true, up: true, down: false, equip_pressed: false, use_pressed: false };
        for _ in 0..3 {
            lion.set_climb(Some(ladder_zone()));
            lion.step(&up_press, &terrain, 2240.0); // a press alongside Up never ejects
        }
        assert_eq!(lion.action(), Action::Climb, "tapping Up to climb keeps the grip");
        let space =
            StepInput { dir: 0, jump_pressed: true, jump_held: true, up: false, down: false, equip_pressed: false, use_pressed: false };
        lion.set_climb(Some(ladder_zone()));
        lion.step(&space, &terrain, 2240.0);
        assert_ne!(lion.action(), Action::Climb, "Space hops off the rung");
        assert!(lion.vy < 0.0);
    }
}
