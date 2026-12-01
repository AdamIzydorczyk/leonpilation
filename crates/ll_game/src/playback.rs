//! The shared playback component: the “advance” half and the “frame +
//! mirror” half every living picture needs, kept as one law instead of
//! six.
//!
//! - `Animator` (moved here from `lion.rs` verbatim) is the row clock:
//!   a `Tempo` — which rows, at which clock — answering “which row
//!   now”. The lion, the animals, thrown bodies and the placed-object
//!   draw paths already drove this one type; it lives where its
//!   vocabulary lives (`rows::Tempo`), not in one of its users.
//! - `held_frame` is what every animal, thrown body, machine, water
//!   life and boulder draw path repeats: clamp the cursor to the row
//!   list, hold the current picture across the authored `NO_ART`
//!   pacing rows, and fall back to the record's own rest frame when
//!   it names no art at all.
//!
//! What differs per body is the FEED into `advance_entry` — physics
//! time for the lion, distance for `BY_X` walkers and boulders, the
//! row clock ×scale for time-fed states, a machine's own seconds —
//! and the feed stays with the caller: those are the laws that
//! genuinely differ (`docs/engine-conventions.md` keeps them named at
//! each one).
//!
//! The placed-object draw passes (`present::plane_object_sprite`,
//! `shown_state_sprite`, the placement pass) deliberately do NOT
//! resolve through `held_frame`: the shipped records reach those
//! paths with `NO_ART` rows and empty timelines (`SURPRISE A_WAIT`,
//! `ZARROW A_DEAD`, `PICT A_ZABLOK`), and those passes answer them
//! with the sheet's last frame — clamped at `picture_at` — not a
//! held picture. Unifying that is a picture change, not a tidy-up,
//! and would need its own decision.
//!
//! The state-record readers joined this home (structure plan Phase D,
//! 2026-12-01): `find_timeline`/`look_timeline` answer which record a
//! state is, `object_state_timeline` which one a placement carries, and
//! the climb-pace reading (`climb_pace_px_per_s`, the OFFERED floor,
//! `offered_climb_pace`) and `stretch_deflation` are row lists measured
//! at row clocks — the animator's own question, asked of the records.
//! They were the binary root's helpers, then `level_build`'s; where a
//! row list is read, not where it is built, is their place.

use ll_cook::manifest::{Manifest, ObjectAnim, PlacedObject, StateTimeline, frame_at};

use crate::lion;
use crate::rows::{self, Tempo};

pub struct Animator {
    timeline: Vec<(usize, u32)>,
    tempo: Tempo,
    clock: f32,
    entry: usize,
}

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
    /// (`rows::TIME_FEED_SCALE`), which is how every authored state whose length
    /// the level's physics decides is played here; `Cycle` ignores rows
    /// for uniform steps (`uniform_step`).
    fn row_seconds(&self, ms: u32) -> f32 {
        match self.tempo {
            Tempo::StateFeedFrom(_) => crate::rows::row_seconds(ms, crate::rows::TIME_FEED_SCALE),
            _ => crate::rows::row_seconds(ms, 1.0),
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
    pub(crate) fn clock(&self) -> f32 {
        self.clock
    }
}

impl Default for Animator {
    fn default() -> Self {
        Self::new()
    }
}

/// Which picture a row cursor draws right now, for a record whose rows
/// are the object's own animation (`ObjectAnim`): a cursor past the
/// end clamps to the last row, an authored `NO_ART` pacing row holds
/// the real frame before it — the pacing index is never itself
/// drawn — and a record with no rows at all presents the rest frame
/// its header names. This one resolve replaced the copy every living
/// draw path kept (`Creature::current_frame`, `Thrown::frame_to_draw`,
/// `Gadget::current_frame`, `Supply::step_frame`, `Boulder::current_frame`).
pub(crate) fn held_frame(anim: &ObjectAnim, entry: usize) -> (usize, bool) {
    let fallback = (anim.frame as usize, anim.mirrored);
    if anim.timeline.is_empty() {
        return fallback;
    }
    let e = entry.min(anim.timeline.len() - 1);
    frame_at(&anim.timeline, e).unwrap_or(fallback)
}

/// The authored `-n` frame marks art for the natural left-facing pose
/// (README: all animal art is authored mirrored, “its natural pose
/// faces left”): facing left it draws as authored, facing right it
/// flips. A caller whose body does not turn with travel — a swimmer's
/// spot loop turns the fish itself — asks with `false`.
pub(crate) fn draw_mirror(authored: bool, facing_right: bool) -> bool {
    authored == facing_right
}

pub(crate) fn find_timeline<'a>(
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
pub(crate) fn look_timeline(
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

pub(crate) fn climb_pace_px_per_s(manifest: &Manifest, tl: &StateTimeline) -> Option<f32> {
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
pub(crate) fn offered_climb_pace(manifest: &Manifest, tl: &StateTimeline) -> f32 {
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
pub(crate) fn stretch_deflation(tl: &StateTimeline, tune_seconds: f32) -> StateTimeline {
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

/// One of an object's own authored states as an animator timeline: the
/// balloon's pop is its `A_DEAD`, and the level's object art is stored
/// with a mirror flag the animator does not take.
pub(crate) fn object_state_timeline(obj: &PlacedObject, state: &str) -> Option<StateTimeline> {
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
