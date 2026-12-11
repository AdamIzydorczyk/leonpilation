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
//! The state-record readers joined this home (2026-12-01):
//! `find_timeline`/`look_timeline` answer which record a
//! state is, `object_state_timeline` which one a placement carries, and
//! the climb-pace reading (`climb_pace_px_per_s`, the OFFERED floor,
//! `offered_climb_pace`) and `stretch_deflation` are row lists measured
//! at row clocks — the animator's own question, asked of the records.
//! They were the binary root's helpers, then `level_build`'s; where a
//! row list is read, not where it is built, is their place.

use ll_cook::manifest::{Manifest, ObjectAnim, PlacedObject, StateTimeline, frame_at};

use crate::lion;
use crate::rows::{self, Tempo};
use crate::tunables::Tunables;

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
    fn row_seconds(&self, row_ms: u32) -> f32 {
        match self.tempo {
            Tempo::StateFeedFrom(_) => crate::rows::row_seconds(row_ms, crate::rows::TIME_FEED_SCALE),
            _ => crate::rows::row_seconds(row_ms, 1.0),
        }
    }

    /// Total cycle length in seconds for the current timeline+tempo: the
    /// way-in plus ONE pass of the rows the state repeats. A cycle closed
    /// at the far end never plays the rows past its end at all, so they
    /// are not in the cycle.
    fn cycle_seconds(&self) -> f32 {
        let sum = |rows: &[(usize, u32)]| rows.iter().map(|(_, row_ms)| self.row_seconds(*row_ms)).sum::<f32>();
        match self.tempo {
            Tempo::LegacyLoop | Tempo::LegacyHold | Tempo::LegacyLoopFrom(_) | Tempo::StateFeedFrom(_) => {
                sum(&self.timeline)
            }
            Tempo::LegacyLoopBetween(from, to) => {
                let to = to.min(self.timeline.len()).max(from + 1);
                sum(&self.timeline[..to])
            }
            Tempo::Cycle(seconds) => seconds,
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
            self.timeline.get(range).unwrap_or(&[]).iter().map(|(_, row_ms)| self.row_seconds(*row_ms)).sum::<f32>()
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
            Tempo::Cycle(seconds) => Some(seconds / self.timeline.len().max(1) as f32),
            _ => None,
        }
    }

    fn loops(&self) -> bool {
        !matches!(self.tempo, Tempo::LegacyHold)
    }

    /// Advance playback and return the frame index inside the sheet. A
    /// timeline with NO rows — a level whose lion script names none of the
    /// states this engine asks — draws no picture: the answer is frame 0,
    /// the same hold `advance_entry` makes.
    pub fn advance(&mut self, dt: f32) -> usize {
        let entry = self.advance_entry(dt);
        // RAN.01 is the level that found this: its lion script names his walk
        // `A_WALK_FWD` and his rest `A_STAY`, so `present::set_lion_playback`
        // was never handed a row list. Measured 2026-12-06 as a panic on
        // `--assets assets_cooked/ran-01 --steps 600 --script 'w2'`. What such
        // a level SHOULD draw is that level's own question, not an answer to be
        // guessed here. Pinned by
        // `a_timeline_with_no_rows_holds_at_no_picture_instead_of_reaching_for_one`.
        self.timeline.get(entry).map_or(0, |(frame, _)| *frame)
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
        let mut elapsed = 0.0;
        let mut entry = 0;
        for (index, (_, row_ms)) in self.timeline.iter().enumerate() {
            elapsed += step.unwrap_or_else(|| self.row_seconds(*row_ms));
            entry = index;
            if self.clock < elapsed || index == last {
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
    let index = entry.min(anim.timeline.len() - 1);
    frame_at(&anim.timeline, index).unwrap_or(fallback)
}

/// The authored `-n` frame marks art for the natural left-facing pose
/// (README: all animal art is authored mirrored, “its natural pose
/// faces left”): facing left it draws as authored, facing right it
/// flips. A caller whose body does not turn with travel — a swimmer's
/// spot loop turns the fish itself — asks with `false`.
pub(crate) fn draw_mirror(authored: bool, facing_right: bool) -> bool {
    authored == facing_right
}

pub(crate) fn find_timeline<'a>(anims: &'a [StateTimeline], state: &str, sheet: &str) -> Option<&'a StateTimeline> {
    anims.iter().find(|listed| listed.state == state).or_else(|| anims.iter().find(|listed| listed.sheet == sheet))
}

/// The walk and the stand of a level whose lion script names them by
/// neither word this engine asks by — the reading RAN.01 forces
/// (measured over the thirteen bundles 2026-12-06: `uj09` rows, states
/// named `A_STAY`/`A_WALK_FWD`/`A_WALK_BKWD`; every other record answers
/// the primary names or has no walk at all). The records still say what
/// they are, in the shape of the key map: one pose answers `K_FWD` and
/// `K_BKWD` with two states, each of those answers its own release
/// (`!K_FWD`, `!K_BKWD`) back to that pose, and none of the three
/// answers `K_UP` or `K_DOWN` — that exclusion is not decoration, it is
/// RAN's own: its AIR pair (`A_FLY_WUL` and its steers) answers the two
/// direction keys in exactly this shape and is a ride, not a walk, and
/// the ride is read from its own chain (the RAN.01 census answer 5).
pub(crate) fn walked_and_standing(anims: &[StateTimeline]) -> Option<(&StateTimeline, &StateTimeline)> {
    fn answers<'a>(state: &'a StateTimeline, word: &str) -> Option<&'a str> {
        state
            .transitions
            .iter()
            .find(|(_, _, condition)| condition.as_str() == word)
            .map(|(target, ..)| target.as_str())
    }
    let named = |name: &str| anims.iter().find(|listed| listed.state == name);
    let steers_up_or_down = |state: &StateTimeline| {
        state.transitions.iter().any(|(_, _, condition)| {
            condition.split(',').any(|word| matches!(word.trim(), "K_UP" | "K_DOWN" | "!K_UP" | "!K_DOWN"))
        })
    };
    for stand in anims {
        let (Some(forward), Some(backward)) = (answers(stand, "K_FWD"), answers(stand, "K_BKWD")) else {
            continue;
        };
        if forward == backward {
            continue;
        }
        let (Some(forward), Some(backward)) = (named(forward), named(backward)) else { continue };
        if [stand, forward, backward].iter().any(|state| steers_up_or_down(state)) {
            continue;
        }
        // Both walks answer their release back to the same pose: that
        // pose IS the stand the pair was walked from.
        if answers(forward, "!K_FWD") == Some(stand.state.as_str())
            && answers(backward, "!K_BKWD") == Some(stand.state.as_str())
        {
            return Some((forward, stand));
        }
    }
    None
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
/// which in this engine leaves for Idle. So `wait_at = Some(frame)` cuts
/// the list at the first row drawing that art frame and ENDS it there:
/// the held state's last frame is the crouch itself. Look-up passes
/// `None` — its rows already end on the glance.
pub(crate) fn look_timeline(
    anims: &[StateTimeline],
    state: &str,
    art: &str,
    wait_at: Option<usize>,
) -> Option<StateTimeline> {
    let mut timeline = find_timeline(anims, state, art).cloned()?;
    if let Some(frame) = wait_at
        && let Some(end) = timeline.timeline.iter().position(|(frame_index, _)| *frame_index == frame)
    {
        timeline.timeline.truncate(end + 1);
    }
    Some(timeline)
}

pub(crate) fn climb_pace_px_per_s(manifest: &Manifest, timeline: &StateTimeline) -> Option<f32> {
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == timeline.sheet)?;
    let rows = &timeline.timeline[rows::tail_loop_start(timeline)..];
    let last = rows.last()?;
    if rows.len() < 2 {
        return None;
    }
    // The gripping hand's height above his feet, one frame of the cycle
    // at a time, the last row followed back round to the first.
    let hand_above_feet = |frame: usize| sheet.frames.get(frame).map(|cell| cell.anchor.top as f32);
    let mut pull = 0.0f32;
    let mut seconds = 0.0f64;
    let mut prev = hand_above_feet(last.0)?;
    for (frame_index, row_ms) in rows {
        let now = hand_above_feet(*frame_index)?;
        pull += (prev - now).max(0.0);
        prev = now;
        seconds += f64::from(*row_ms);
    }
    seconds /= 1_000.0 * f64::from(rows::TIME_FEED_SCALE);
    let pace = (pull > 0.0 && seconds > 0.0).then(|| (f64::from(pull) / seconds) as f32);
    // The band is the level's own law — `manifest.gameplay` carries
    // it and the field's doc says why these edges. This reads it.
    let band = manifest.gameplay.climb_pace_min..=manifest.gameplay.climb_pace_max;
    pace.filter(|pace| band.contains(pace))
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
pub(crate) const OFFERED_CLIMB_FLOOR_PX_PER_S: f32 = lion::CLIMB_PACE_FALLBACK_PX_PER_S + 5.0;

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
pub(crate) fn offered_climb_pace(manifest: &Manifest, timeline: &StateTimeline, props: &Tunables) -> f32 {
    let measured = climb_pace_px_per_s(manifest, timeline);
    measured.map_or(0.0, |pace| pace.max(props.offered_climb_floor_px_per_s))
}

/// The deflation given enough of its own rows to cover the tune it is
/// heard with: the state's rows as the record wrote them, then its OWN
/// tail loop (`loops: (30,27)` — four rows of the settled balloon still
/// settling) repeated as many times more as the tune needs. Repeated,
/// never stretched: the balloon lets down at a pace its rows can hold and
/// the cut ends when its music does, instead of being seen to stop in the
/// middle of it (the user, 2026-11-30: the cut "seems be cutted, and
/// music is longer than animation"). A level with no such tune is left
/// exactly as the record wrote it. The holding is capped at one minute of
/// rows: a longer cue belongs to a screen this engine does not have yet.
///
/// THE LAST TURN IS CUT WHERE THE TUNE ENDS. Whole turns only, and the
/// cut always ran past the tune by up to a whole turn of the loop — the
/// shipped numbers were 151 rows over 15.1 s against a tune of 14.0 s —
/// and the tune, which stands, loops at its first frame: the death
/// jingle started again under its own picture (the user, 2026-12-10:
/// "death animation have wrong sound"). A jingle is one play; taking the
/// last turn only as far as the tune reaches — the loop's own rows in
/// the record's own order, its final row ending on the tune's last
/// frame — lands the two together instead. Nothing is added to reach the
/// tune beyond the state's own rows, and no row runs slower than the pace
/// the record wrote it at.
///
/// A STATE THAT WRITES NO LOOP OF ITS OWNS holds its LAST picture, which
/// is what its own record does: RAN.01's `[A_DEAD]` runs 63 rows at
/// 250 ms and its last one at 1 220 ms — five rows' length spent on the
/// settled frame. That is where this state's cut is held to the tune, and
/// it is the same cut in both shapes: what the player sees is the balloon
/// done settling, and what they hear is one play of the jingle.
#[must_use]
pub(crate) fn stretch_deflation(timeline: &StateTimeline, tune_seconds: f32) -> StateTimeline {
    const HELD_MS: u64 = 60_000;
    let mut stretched = timeline.clone();
    // Row-ms at the ÷4 state clock: what `rows::state_ticks` turns into ticks.
    let written: u64 = stretched.timeline.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
    let missing = tune_row_ms(tune_seconds).saturating_sub(written).min(HELD_MS);
    if missing == 0 {
        return stretched;
    }
    let loop_at = rows::tail_loop_start(timeline);
    // `tail_loop_start` answers 0 for a state that writes no loop of its
    // own, which is not the same as a loop starting at row 0: asked as a
    // tail, it is no tail at all.
    let tail: Vec<(usize, u32)> = if loop_at == 0 { Vec::new() } else { stretched.timeline[loop_at..].to_vec() };
    let tail_ms: u64 = tail.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
    if tail_ms == 0 {
        if let Some(last) = stretched.timeline.last_mut() {
            last.1 = last.1.saturating_add(u32::try_from(missing).unwrap_or(u32::MAX));
        }
        return stretched;
    }
    let turns = missing / tail_ms;
    for _ in 0..turns {
        stretched.timeline.extend_from_slice(&tail);
    }
    // …and the turn that would pass the tune is taken only as far as the
    // tune reaches: its rows in the record's order, the last of them
    // ending on the tune's last frame. That is what keeps the jingle to
    // one play.
    let rest = (missing - turns * tail_ms) as u32;
    let mut spent = 0_u32;
    for &(frame, row_ms) in &tail {
        let take = row_ms.min(rest - spent);
        if take == 0 {
            break;
        }
        stretched.timeline.push((frame, take));
        spent += take;
        if spent >= rest {
            break;
        }
    }
    stretched
}

/// WHETHER THE CUT IS HELD LONGER THAN THE RECORD WROTE IT — the ask the
/// game makes before it hands a deflation the stretched rows. It is asked
/// in milliseconds, not in rows: a state that repeats a tail loop GAINS
/// ROWS, while a state that writes no loop of its own gains one row's
/// LENGTH and no row at all (RAN.01's `[A_DEAD]`, held on its settled
/// frame, §the tune a lost life plays in docs/audio.md). Asked by row
/// count, that second hold was never applied — measured at the level on
/// 2026-12-10: "the deflation is over: 64 rows in 4.2 s" while its own
/// tune plays 7.4 s, the jingle cut off in the middle of its first play,
/// the same fault the last Pass closed for the levels that DO write a loop
/// (the user, the same day: "still is invoked wrong sound on death").
#[must_use]
pub(crate) fn deflation_was_held(written: &StateTimeline, held: &StateTimeline) -> bool {
    written_row_ms(written) < written_row_ms(held)
}

/// A row list's whole length in ms at the ÷4 state clock — the same sum
/// `stretch_deflation` measures its hold against.
fn written_row_ms(timeline: &StateTimeline) -> u64 {
    timeline.timeline.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum()
}

/// The row-ms one play of a tune needs at the ÷4 state clock — the number
/// `stretch_deflation` lands the cut on, and the number a test checks the
/// cut against so the tune cannot be seen to start again.
#[must_use]
pub(crate) fn tune_row_ms(tune_seconds: f32) -> u64 {
    (f64::from(tune_seconds) * 1_000.0 * f64::from(rows::TIME_FEED_SCALE)) as u64
}

/// One of an object's own authored states as an animator timeline: the
/// balloon's pop is its `A_DEAD`, and the level's object art is stored
/// with a mirror flag the animator does not take.
pub(crate) fn object_state_timeline(object: &PlacedObject, state: &str) -> Option<StateTimeline> {
    let authored = object.anims.iter().find(|listed| listed.state == state)?;
    Some(StateTimeline {
        state: authored.state.clone(),
        sheet: authored.sheet.clone(),
        timeline: authored.timeline.iter().map(|(frame_index, row_ms, _)| (*frame_index, *row_ms)).collect(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // The object's own state says what it sounds like; an animator
        // playing those rows carries that with them.
        sound: authored.sound.clone(),
        time: authored.time,
        physics: None,
        pull: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::PHYS_DT;
    use crate::present::DEFLATION_STREAK_FRAME;
    use std::path::Path;

    /// NO ROWS IS NO PICTURE, AND IT IS NOT A PANIC. Measured on the records
    /// 2026-12-06: `--assets assets_cooked/ran-01 --steps 600 --script 'w2'`
    /// ended the run at `index out of bounds: the len is 0 but the index is 0`
    /// in `Animator::advance`. RAN.01's lion script names his walk `A_WALK_FWD`
    /// and his rest `A_STAY` — not the names this engine asks — so
    /// `present::set_lion_playback` was never handed a timeline and the frame
    /// loop asked an empty one to advance. `advance_entry` already answers that
    /// case (it holds at entry 0); `advance` asks it the same way. What a level
    /// whose lion rows are unknown SHOULD draw is that level's own question
    /// (docs/roadmap/v0.3-0.9.md, the RAN.01 and ENA.03 notes); a run ending
    /// at a panic answers nothing.
    #[test]
    fn a_timeline_with_no_rows_holds_at_no_picture_instead_of_reaching_for_one() {
        let mut animator = Animator::new();
        assert_eq!(animator.advance(0.1), 0, "no rows: the picture is no frame");
        assert_eq!(animator.advance_entry(0.1), 0, "and no row either");
        assert_eq!(animator.row(), 0, "and no clock ran anywhere");
        // The ordinary path is untouched: the moment there are rows, they play.
        let rows = attack_rows(2, &[], &[]);
        animator.set_timeline(&rows, Tempo::LegacyLoop);
        assert_eq!(animator.advance(0.05), rows.timeline[0].0, "the first row, as before");
        assert_eq!(animator.advance(0.4), rows.timeline[1].0, "and the next row, as before");
    }

    /// THE PAIR THE KEYS WRITE IS THE WALK. RAN.01's lion names his
    /// ground poses `A_STAY`, `A_WALK_FWD` and `A_WALK_BKWD` on a sheet
    /// called `uj09` — neither word this engine asks by — but the records
    /// still say what they are, in the shape of the key map: the stand
    /// answers `K_FWD`/`K_BKWD` with two states, each of those answers
    /// its release (`!K_FWD`, `!K_BKWD`) back to the stand, and none of
    /// the three answers the up key — RAN's AIR pair (`A_FLY_WUL` and
    /// its steers) answers `K_FWD`/`K_BKWD` in exactly the same shape
    /// and is caught by this reading too, so the reading refuses any
    /// triple whose states answer `K_UP`/`K_DOWN`: a state steered up
    /// and down is a ride, and the ride is read from its own chain
    /// (the RAN.01 census answer 5, 2026-12-06). Measured over all
    /// thirteen bundles: RAN.01 is the only record that reaches here.
    #[test]
    fn the_walking_pair_the_direction_keys_write_is_that_levels_walk_and_stand() {
        let pose = |name: &str, transitions: &[(&str, &str)]| {
            let mut tl = attack_rows(12, &[], &[]);
            tl.state = name.to_string();
            tl.sheet = "uj09".to_string();
            tl.transitions = transitions
                .iter()
                .map(|(target, condition)| (target.to_string(), Some("1".to_string()), condition.to_string()))
                .collect();
            tl
        };
        // In the order RAN's script writes them, the air pair first.
        let anims = [
            pose(
                "A_FLY_WUL",
                &[("A_DOWN_WUL", "K_DOWN"), ("A_UP_WUL", "K_UP"), ("A_RIGHT_WUL", "K_FWD"), ("A_LEFT_WUL", "K_BKWD")],
            ),
            pose(
                "A_LEFT_WUL",
                &[("A_FLY_WUL", "!K_BKWD"), ("A_UP_WUL", "K_UP"), ("A_RIGHT_WUL", "K_FWD"), ("A_START_LAD1", "K_GEN2")],
            ),
            pose(
                "A_RIGHT_WUL",
                &[("A_FLY_WUL", "!K_FWD"), ("A_UP_WUL", "K_UP"), ("A_LEFT_WUL", "K_BKWD"), ("A_START_LAD1", "K_GEN2")],
            ),
            pose("A_STAY", &[("A_WALK_BKWD", "K_BKWD"), ("A_WALK_FWD", "K_FWD"), ("A_MA_KORONE", "K_GEN1")]),
            pose("A_WALK_BKWD", &[("A_WALK_FWD", "K_FWD"), ("A_STAY", "!K_BKWD"), ("A_MA_KORONE", "K_GEN1")]),
            pose("A_WALK_FWD", &[("A_WALK_BKWD", "K_BKWD"), ("A_STAY", "!K_FWD"), ("A_MA_KORONE", "K_GEN1")]),
        ];
        let (walk, stand) = walked_and_standing(&anims).expect("the pair the keys write answers the reading");
        assert_eq!((walk.state.as_str(), walk.sheet.as_str()), ("A_WALK_FWD", "uj09"), "the forward gait is the walk");
        assert_eq!(stand.state, "A_STAY", "and the pose both releases answer is the stand");
        // A level whose records answer the primary words (or own a walk
        // that turns instead of reversing, ZARIA's `A_WALK(1)=K_BKWD →
        // A_TURN`) is not re-read: its stand answers the up key with a
        // look, and no release answers a second walk back to it.
        let zaria = vec![
            pose("A_DRAP", &[("A_TURN", "K_BKWD"), ("A_WALK", "K_FWD"), ("A_LOOKUP", "K_UP")]),
            pose("A_TURN", &[("A_DRAP", "AC_BREAK_NEXT"), ("A_DRAP", "AC_BREAK_PREV")]),
            pose("A_WALK", &[("A_TURN", "K_BKWD"), ("A_JUMP", "K_JUMP")]),
        ];
        assert!(walked_and_standing(&zaria).is_none(), "a walk that turns answers this reading with nothing");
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
    ///
    /// AND THE CUT ENDS ON THE TUNE, NOT PAST IT. The tune STANDS — it
    /// loops at its first frame like the level's own tune does — so a cut
    /// that runs past one play of it hears that play start again: held to
    /// whole turns of its loop, the shipped deflation ran 151 rows over
    /// 15.1 s against a tune of 14.0 s, and the death jingle restarted
    /// under its own picture (the user, 2026-12-10: "death animation have
    /// wrong sound"). The last turn is taken only as far as the tune
    /// reaches, which lands the two on the same frame.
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
        let extra = &held.timeline[31..];
        let tail = &rows.timeline[27..];
        assert_eq!(
            extra.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum::<u64>(),
            tune_row_ms(14.8) - u64::from(rows.timeline.iter().map(|(_, row_ms)| *row_ms).sum::<u32>()),
            "the cut runs to the tune's length and no further"
        );
        assert!(
            extra.len() >= tail.len() && extra[..extra.len() - 1].chunks(tail.len()).all(|chunk| chunk == tail),
            "the turns added are the record's own loop rows, in its own order"
        );
        assert!(
            extra.last().expect("the held rows end somewhere") <= tail.last().expect("so does the record's loop"),
            "only the row the tune ends on is shorter, and never longer, than the record wrote it"
        );
        let seconds = rows::state_ticks(&held, rows::TIME_FEED_SCALE) as f32 * PHYS_DT;
        assert!(
            seconds < 14.8 + 0.1,
            "one play of the tune, never a second: the cut ends on its last frame, {seconds} s"
        );
        // A minute of held rows is the most this carries: a longer cue
        // belongs to a screen this engine does not have yet.
        let capped = stretch_deflation(&rows, 600.0).timeline;
        let held_ms: u32 = capped.iter().skip(31).map(|(_, row_ms)| *row_ms).sum();
        assert_eq!(held_ms, 60_000, "and the cap is reached on whole rows, not past it");
        // A state with no loop of its own has no more of itself to hold.
        assert_eq!(stretch_deflation(&attack_rows(9, &[], &[]), 14.8).timeline.len(), 9);
    }
    /// ONE PLAY, MEASURED ON THE SHIPPED FILES. The tune a lost life is
    /// heard with STANDS — it loops at its first frame, like the level's
    /// own tune does — so the cut may only touch its end by landing
    /// there. Held to whole turns of the state's loop, the shipped
    /// deflation ran 151 rows over 15.1 s against this file's 14 s, and
    /// the jingle started again under the picture it belongs to (the
    /// user, 2026-12-10: "death animation have wrong sound"). Every
    /// number here is the bundle's: ZARIA.01's `[A_DEAD]` rows, and the
    /// `death.mod` its manifest names for a spent life.
    #[test]
    fn the_held_deflation_ends_where_one_play_of_the_shipped_tune_ends() {
        let manifest = zaria();
        let rows = manifest.animations.iter().find(|listed| listed.state == "A_DEAD").expect("the deflation's rows");
        let track = manifest.death_music.as_ref().expect("the bundle carries the tune a lost life plays");
        let bytes =
            std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01").join(&track.file))
                .expect("the tune the manifest names is in the bundle");
        let module = ll_format::modmusic::Module::parse(&bytes).expect("the shipped tune parses");
        let song = ll_format::modmusic::render(&module);
        let tune_seconds = song.samples.len() as f32 / 2.0 / ll_format::modmusic::RATE as f32;
        assert!(tune_seconds > 10.0, "the jingle a lost life plays is {tune_seconds} s of music, not a blip");

        let want = tune_row_ms(tune_seconds);
        let written: u64 = rows.timeline.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
        assert!(written < want, "the state's own rows are shorter than its tune — that is why the cut is held");
        let tail_ms: u64 =
            rows.timeline[rows::tail_loop_start(rows)..].iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
        assert!(tail_ms > 0, "and the state writes a tail loop of its own to hold on");

        let held = stretch_deflation(rows, tune_seconds);
        let held_ms: u64 = held.timeline.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
        assert_eq!(held_ms, want, "the cut runs to the tune's last frame, to the row-ms, and no further");
        // The measure of the change: whole turns of the loop would have
        // carried the cut past the tune by up to a turn of it, and the
        // standing tune would have begun again inside the picture.
        let whole_turns = written + (want - written).div_ceil(tail_ms) * tail_ms;
        assert!(
            whole_turns > want,
            "whole turns would run {} ms of cut past the tune's {} ms — the restart this replaces",
            whole_turns,
            want
        );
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
        let manifest = zaria();
        let timeline =
            manifest.animations.iter().find(|listed| listed.state == "A_DEAD").expect("the deflation's rows");
        let held = stretch_deflation(timeline, 14.8);
        assert!(held.timeline.len() > timeline.timeline.len(), "the cut is still held to the length of its tune");
        let one = held.timeline[0].1;
        assert!(one > 0, "the record's rows have a length");
        let (last, to_the_last) = held.timeline.split_last().expect("the cut has rows");
        for (row, (_, row_ms)) in to_the_last.iter().enumerate() {
            assert_eq!(*row_ms, one, "row {row} runs at the cut's one pace");
        }
        assert!(
            last.1 > 0 && last.1 <= one,
            "and only the row the tune's last frame falls on runs short — never long, never slower"
        );
        // The deflated half included — it is the half that was slowed.
        let deflated = held
            .timeline
            .iter()
            .position(|(frame, _)| *frame >= DEFLATION_STREAK_FRAME)
            .expect("the deflation has its deflated half");
        assert!(
            held.timeline[deflated..].iter().all(|(_, row_ms)| *row_ms <= one),
            "the settled half keeps the pace of the puffing half"
        );
    }
    /// A CUT THAT WRITES NO LOOP OF ITS OWN IS HELD ON ITS LAST PICTURE.
    /// RAN.01's `[A_DEAD]` is 63 rows at 250 ms and a last one at
    /// 1 220 ms, and no `loops` line at all: the record itself ends by
    /// sitting on the settled frame. Left alone, that cut runs 4.2 s and
    /// the jingle it is heard with — the common one then, 14 s — was cut
    /// off in the middle of its first play (the user, 2026-12-10:
    /// "death animation have wrong sound") — so the state's own last row
    /// carries the rest of it, which is the same holding the levels that
    /// DO write a loop get, in the shape their own records use. The tune
    /// is read off the bundle, so this pin asks whichever the chapter
    /// owns: at the same sitting's later word RAN's own 7 s jingle
    /// answers there (`bake_laws`), and the cut is still held to one play
    /// of it and no further.
    #[test]
    fn a_state_that_writes_no_loop_is_held_on_its_own_last_picture() {
        let manifest = ran_01();
        let rows = manifest.animations.iter().find(|listed| listed.state == "A_DEAD").expect("RAN's deflation rows");
        assert!(rows.loops.is_empty(), "the record writes no loop of its own");
        let (settled, settled_ms) = *rows.timeline.last().expect("its rows end somewhere");
        assert_eq!(
            (settled, settled_ms),
            (63, 1_220),
            "and it ends by holding its settled frame, its own record's shape"
        );
        let track = manifest.death_music.as_ref().expect("RAN's bundle carries the tune a lost life plays");
        let bytes =
            std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01").join(&track.file))
                .expect("the tune the manifest names is in the bundle");
        let module = ll_format::modmusic::Module::parse(&bytes).expect("the shipped tune parses");
        let song = ll_format::modmusic::render(&module);
        let tune_seconds = song.samples.len() as f32 / 2.0 / ll_format::modmusic::RATE as f32;
        let written: u64 = rows.timeline.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
        assert!(written < tune_row_ms(tune_seconds), "the state's own rows run out before its tune does");
        let held = stretch_deflation(rows, tune_seconds);
        assert_eq!(
            held.timeline.len(),
            rows.timeline.len(),
            "no rows invented: the state's own rows, one of them longer"
        );
        let (last, head) = held.timeline.split_last().expect("the held cut has rows");
        assert_eq!(
            head,
            &rows.timeline[..rows.timeline.len() - 1],
            "every row before the last keeps the ms it was written with"
        );
        assert_eq!(last.0, settled, "and the cut waits on the settled frame the record ends on");
        assert!(last.1 > settled_ms, "held past the record's own 1 220 ms — a hold this state writes for itself");
        let held_ms: u64 = held.timeline.iter().map(|(_, row_ms)| u64::from(*row_ms)).sum();
        assert_eq!(held_ms, tune_row_ms(tune_seconds), "to the tune's last frame, and no further");
    }
    /// THE HOLD IS APPLIED WHETHER IT ADDS ROWS OR ADDS LENGTH TO ONE
    /// ROW. The game asks `deflation_was_held` before it hands a
    /// deflation the stretched rows, and that ask is in milliseconds:
    /// ZARIA.01's `[A_DEAD]` repeats its tail loop and gains rows, RAN.01's
    /// writes no loop and gains only the length of its settled one. Asked
    /// by row count — which is how the game asked it until 2026-12-10 — the
    /// second hold was never applied, and the level's own log said so: "the
    /// deflation is over: 64 rows in 4.2 s" while the tune its bundle names
    /// plays 7.4 s. That is the user's word, the same day: "still is invoked
    /// wrong sound on death" — the jingle was cut off in the middle of its
    /// first play. Both shapes, off the shipped bundles.
    #[test]
    fn the_hold_is_applied_whether_it_adds_rows_or_adds_length_to_one_row() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
        for (slug, manifest) in [("zaria-01", zaria()), ("ran-01", ran_01())] {
            let dir = root.join(slug);
            let rows =
                manifest.animations.iter().find(|listed| listed.state == "A_DEAD").expect("the deflation's rows");
            let tune_seconds = tune_seconds_of(&dir, &manifest);
            let held = stretch_deflation(rows, tune_seconds);
            assert!(
                deflation_was_held(rows, &held),
                "{slug}: a cut shorter than its own tune is held — and the game has to SEE that hold, in ms"
            );
            assert_eq!(
                held.timeline.len() > rows.timeline.len(),
                !rows.loops.is_empty(),
                "{slug}: the loop-writing state gains rows, the one that writes no loop gains length and no row"
            );
            assert!(
                !deflation_was_held(rows, &stretch_deflation(rows, 0.0)),
                "{slug}: no tune to hold to, no hold — the cut stays the record's own length"
            );
        }
    }

    /// One play of the tune the bundle names, in seconds, read off the
    /// file its manifest points at — the way the game reads it at load.
    fn tune_seconds_of(dir: &Path, manifest: &Manifest) -> f32 {
        let track = manifest.death_music.as_ref().expect("the bundle carries the tune a lost life plays");
        let bytes = std::fs::read(dir.join(&track.file)).expect("the tune the manifest names is in the bundle");
        let module = ll_format::modmusic::Module::parse(&bytes).expect("the shipped tune parses");
        let song = ll_format::modmusic::render(&module);
        song.samples.len() as f32 / 2.0 / ll_format::modmusic::RATE as f32
    }
    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// RAN.01 the same way: the level whose lion script spells its
    /// deflation without a loop line, asked off its own shipped bundle.
    fn ran_01() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// A state's row list of `row_count` rows of 400 ms (exactly 5 ticks each),
    /// arming `atc` and writing `loops` — the shapes the lion's own
    /// attack states write, without their art.
    fn attack_rows(row_count: usize, atc: &[(usize, usize)], loops: &[(usize, usize)]) -> StateTimeline {
        StateTimeline {
            state: "A_TEST".to_string(),
            sheet: "fight".to_string(),
            timeline: (0..row_count).map(|frame_index| (frame_index % 8, 400)).collect(),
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
            physics: None,
        }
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
        let manifest = zaria();
        for (state, art, want) in [("A_WSP", "climb", 30.9f32), ("A_WSP_LIN", "climb_r", 58.8)] {
            let timeline = find_timeline(&manifest.animations, state, art).expect("the climb's rows");
            let pace = climb_pace_px_per_s(&manifest, timeline).expect("and its frames draw a pull");
            assert!((pace - want).abs() < 0.5, "{state} measures {pace} px/s, expected {want}");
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
        let manifest = zaria();
        let ladder = find_timeline(&manifest.animations, "A_WSP", "climb").expect("the ladder pose");
        let rope = find_timeline(&manifest.animations, "A_WSP_LIN", "climb_r").expect("the rope pose");
        assert!(
            (offered_climb_pace(&manifest, ladder, &Tunables::default()) - 45.0).abs() < 0.1,
            "the ladder was asked for the record's forty and the player's five, got {}",
            offered_climb_pace(&manifest, ladder, &Tunables::default())
        );
        assert!(
            (offered_climb_pace(&manifest, rope, &Tunables::default()) - 58.8).abs() < 1.0,
            "art that draws faster than the floor keeps its own measure, got {}",
            offered_climb_pace(&manifest, rope, &Tunables::default())
        );
        for timeline in [ladder, rope] {
            let drawn = climb_pace_px_per_s(&manifest, timeline).expect("its frames draw a pull");
            let stretch = offered_climb_pace(&manifest, timeline, &Tunables::default()) / drawn;
            assert!(
                stretch < 2.0,
                "{} px/s asked of art drawing {drawn}: the original carried its \
                 own climb ~3x over, and past 2x the lion is climbing past his \
                 hands",
                offered_climb_pace(&manifest, timeline, &Tunables::default())
            );
        }
    }
}
