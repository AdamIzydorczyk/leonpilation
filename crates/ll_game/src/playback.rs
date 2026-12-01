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

use ll_cook::manifest::{ObjectAnim, StateTimeline, frame_at};

use crate::rows::Tempo;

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
