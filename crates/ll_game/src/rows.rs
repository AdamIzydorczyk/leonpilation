//! What a row list costs and at which clock it runs: the one home in
//! this crate for turning a state's authored durations into seconds or
//! fixed-step ticks, and for which rows a looping state repeats. The
//! numbers stay the level's, read as written; the scales that make
//! them run are parameters, named at every call — the two laws
//! deliberately kept apart are stated in `docs/engine-conventions.md`
//! (§The row clock has two feeds, §Loop words).
//!
//! Two clocks: the ART clock plays a state's rows at their face value
//! (`row_clock_*` — `[A_TO_BOR]` and the level's own stand are pure
//! picture, so their rows ARE their state's length); the state-feed
//! scale (`TIME_FEED_SCALE`) runs the states whose lengths the level's
//! physics decide, at the ÷4 the records' row grammar is written at.
//!
//! Two cycle windows, and which state asks for which is the engine's
//! law (`docs/engine-conventions.md`, §Loop words): `loop_rows` closes a
//! cycle at the row that carries its own jump — the Walkman's reverse
//! pass back to the bag must not come round with it — while
//! `span_loop` runs the cycle to the END of the list, because for the
//! animals and the water's life the authored trailing rest rows ARE
//! the pause between cycles.

use ll_format::manifest::{ObjectAnim, StateTimeline};

use crate::lion::PHYS_DT;

/// The row-ms the shipped records are written at, as a multiple of the
/// clock the states themselves run at: the `.MOV` rows are 4× the
/// state's own, so a row written `400` holds a quarter of a second of
/// this engine's time. One place for that number, because the clock
/// and the rows have to agree about it — `row_tick` turns row-ms into
/// fixed-step ticks and `Tempo::StateFeedFrom` turns them into
/// seconds. Object states were fed at this same ÷4 under the name
/// `creatures::TIME_FEED_SCALE`, cited as replaced, a documented tuning knob (raise it
/// to slow attacks/unrolls, lower it to speed them up); one name
/// covers both now, because a knob one must turn twice is the
/// two-owners bug class the feed-scale law closes (its home:
/// `docs/engine-conventions.md`, §The row clock has two feeds).
pub(crate) const TIME_FEED_SCALE: f32 = 4.0;

/// Row-ms per second of this engine's time: the unit every row duration
/// in a cooked record is written in (`TIME_FEED_SCALE` × 1000).
pub(crate) const ROW_MS_IN_S: f32 = 1_000.0 * TIME_FEED_SCALE;

/// How a timeline's per-entry durations (milliseconds in the source
/// data) map to wall-clock playback.
#[derive(Debug, Clone, Copy, PartialEq)]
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
    /// `loop_rows` and the Walkman wait, whose reverse pass back to
    /// the bag made the radio seem to be put away once a cycle.
    LegacyLoopBetween(usize, usize),
    /// The row list at the state-feed clock: each row for the
    /// milliseconds the record writes, DIVIDED by [`TIME_FEED_SCALE`] —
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

/// Seconds ONE row's milliseconds run for at a feed scale: `1.0` is the
/// record's face value — the art clock — and `TIME_FEED_SCALE` the ÷4
/// the work states and authored one-shots are timed at.
pub(crate) fn row_seconds(ms: u32, feed: f32) -> f32 {
    ms as f32 / 1_000.0 / feed
}

/// The same for row durations already added up. The sums are exact
/// (row-ms are small integers well under 2^24); the divide is where
/// the rounding happens.
pub(crate) fn seconds_of_ms(ms: f32, feed: f32) -> f32 {
    ms / 1_000.0 / feed
}

/// A span of row-ms at a feed scale, in fixed-step ticks — ONE
/// rounding, at the end. Where a law instead counts each row's ticks
/// and sums those (`row_tick` per row), that is the shape its tests
/// pin; both are kept exactly as written, each by its tests.
pub(crate) fn ms_to_ticks(ms: f32, feed: f32) -> i64 {
    (ms / feed / 1_000.0 / PHYS_DT).round() as i64
}

/// One row's milliseconds as fixed-step ticks, rounded for that row.
/// At `TIME_FEED_SCALE` this is the row clock the authored climb and
/// stone states' ticks are counted at (the `.MOV` rows are written 4×
/// the state's own clock).
pub(crate) fn row_tick(ms: u32, feed: f32) -> i64 {
    ms_to_ticks(ms as f32, feed)
}

/// One authored state's whole row list in fixed-step ticks, at the
/// given clock: pass `TIME_FEED_SCALE` for “the same ÷4 clock its
/// animation plays at, so the state and its art end together”.
pub(crate) fn state_ticks(tl: &StateTimeline, feed: f32) -> i64 {
    row_tick(tl.timeline.iter().map(|(_, hold)| *hold).sum(), feed)
}

/// The tick at which one row of an authored state's row list begins —
/// the sum of the rows before it, at the given clock. A raiser written
/// as `STATE(n)=…` opens at exactly this tick of the state it is
/// written in.
pub(crate) fn row_start_ticks(tl: &StateTimeline, row: usize, feed: f32) -> i64 {
    row_tick(tl.timeline.iter().take(row).map(|(_, hold)| *hold).sum(), feed)
}

/// A state's rows at the clock their ART plays at: the milliseconds each
/// row writes, summed, in seconds. `Tempo::LegacyHold` and `LegacyLoop`
/// play a row list at exactly these durations, so for a state whose rows
/// are nothing but art — `[A_TO_BOR]` and `[A_BOR_END]`, `F=0,0 G=0,0` on
/// every row, with no force, target or command in any of them — this is
/// also how long the STATE runs. Art and state one clock, and that is what
/// lets the state's `smpauto` row land on the frame that asks for it.
/// The work states are the other case: their lengths the level's physics
/// decide, and their rows are read at the ÷4 state-feed scale
/// (`row_tick`, `TIME_FEED_SCALE`).
pub(crate) fn row_clock_seconds(tl: &StateTimeline) -> f32 {
    tl.timeline.iter().map(|(_, hold)| *hold as f32).sum::<f32>() / 1_000.0
}

/// The same in fixed-step ticks.
pub(crate) fn row_clock_ticks(tl: &StateTimeline) -> i64 {
    (row_clock_seconds(tl) / PHYS_DT).round() as i64
}

/// A state's whole row list at the STATE-FEED clock — the ÷4 every
/// authored state whose length its own physics decide is counted at
/// (`TIME_FEED_SCALE`, §Row grammar: `.MOV` numbers, mirroring, and the
/// row clock). Named next to `row_clock_ticks` because the pair IS the
/// question every caller of the two asks: at which of the two clocks this
/// state runs. A balloon's own chain — `[A_LADOW]` down, `[A_GO_BALON]`
/// up — is stated at this one (the forty-first and forty-second words,
/// 2026-12-09), and its picture plays at it with the same call
/// (`Tempo::StateFeedFrom`).
pub(crate) fn feed_clock_seconds(tl: &StateTimeline) -> f32 {
    tl.timeline.iter().map(|(_, hold)| *hold as f32).sum::<f32>() / 1_000.0 / TIME_FEED_SCALE
}

/// The same in fixed-step ticks.
pub(crate) fn feed_clock_ticks(tl: &StateTimeline) -> i64 {
    (feed_clock_seconds(tl) / PHYS_DT).round() as i64
}

/// The tick one of a state's rows BEGINS at, at that same art clock —
/// where a `smpauto` row asks.
pub(crate) fn row_start_clock_ticks(tl: &StateTimeline, row: usize) -> i64 {
    (tl.timeline.iter().take(row).map(|(_, hold)| *hold as f32).sum::<f32>() / 1000.0 / PHYS_DT).round() as i64
}

/// Wall-clock length of one playthrough of a time-fed object state at a
/// feed scale. `creatures::anim_seconds` is this at `TIME_FEED_SCALE`
/// with the animals' own floor for records that write no durations —
/// that floor stays on the creature side, an animal law and not a
/// row-maths one.
pub(crate) fn object_span_seconds(anim: &ObjectAnim, feed: f32) -> f32 {
    seconds_of_ms(anim.timeline.iter().map(|(_, hold, _)| *hold as f32).sum(), feed)
}

/// The seconds of a state at which a given row of its own timeline starts
/// to be drawn — the row clock its art plays at, so anything measured
/// this way lands on the same tick the frame it describes appears. This
/// is the clock the animals' `advance_playback` runs at;
/// `creatures::row_clock`, cited as replaced named it for the object side until this home.
pub(crate) fn object_row_start_seconds(anim: &ObjectAnim, row: usize, feed: f32) -> f32 {
    seconds_of_ms(anim.timeline.iter().take(row).map(|(_, hold, _)| *hold as f32).sum(), feed)
}

/// THE SAMPLE THIS ROW ASKS, if this row of a placed state chain asks one.
/// `sample=N` names a row of the level's own sound list; the rows that ask it
/// are the ones the record writes (`smpauto`), and a state that names a sample
/// and writes no such row asks it at its FIRST row — the reading the manifest
/// already states for the lion's own states (`StateTimeline::sound`), applied
/// here to a placement's.
///
/// Every machinery in this engine that runs a placed state chain asks through
/// this one function — `combat::answer_the_lightning`,
/// `combat::answer_the_volcanoes`, `Creature::advance_playback` and the stage
/// machine in `creatures::fight` — so no two of them can disagree about WHEN a
/// word the level wrote is said. What they ask is the same `just_asked` →
/// `Sound::play_index` path the animals' attacks, hurts and deaths already use.
pub(crate) fn the_sample_this_row_asks(anim: &ObjectAnim, row: usize) -> Option<u32> {
    let (sample, rows) = anim.sound.as_ref()?;
    if rows.is_empty() {
        return (row == 0).then_some(*sample);
    }
    rows.contains(&row).then_some(*sample)
}

/// The rows a looping state repeats: the ones its own row named — from the
/// row its jump returns to, up to and including the row that carries the
/// jump — and never the rows before them or after it. The reading the
/// lion's states get, with the end drawn by the jump itself instead of by
/// the end of the list; the objects' states read the same words as a span
/// (`span_loop`), and that difference is the engine's, kept open on
/// purpose — both windows, and the re-record condition for fusing one,
/// are stated in `docs/engine-conventions.md`, §Loop words.
///
/// The end matters on this level's one free-running wait. `[A_BORRING]`
/// writes `12,0` — frame 12 for no time at all, a marker — returning to its
/// fifth row, and the five rows that follow the marker are the reverse pass
/// back to the bag: frames 8,7,6,5,4 of `borring`, the radio from his mouth
/// back into his hands. A cycle that runs on to the end of the list plays
/// those, so the radio went back into his hands and out of sight once every
/// cycle — which the user named twice (2026-11-30): the walkman animation
/// "is badly looped, lion hiding headphones in loop", and after the first
/// cut "still badly looped, lion trying hide walkman during loop". What the
/// jump asks again is the dance he does with the headphones ON (frames
/// 9…12); the reverse pass is the way OUT, the rows the state would play if
/// the loop were not taken. The level writes it the same way everywhere:
/// `[A_FG_PACKA]` returns at its row 15 to row 7 and only then has
/// 5,4,3,2,1, and `[A_KILOF]` returns at row 11 to row 2 and only then has
/// the thirteen rows of letting go.
pub(crate) fn loop_rows(tl: &StateTimeline) -> Tempo {
    let authored =
        tl.loops.iter().find(|(at, to)| *at < tl.timeline.len() && *to > 0 && *to < tl.timeline.len()).copied();
    let Some((at, from)) = authored else {
        return Tempo::LegacyLoop;
    };
    if at + 1 >= tl.timeline.len() {
        // Nothing follows the jump: the cycle is the tail of the list,
        // which is exactly what `LegacyLoopFrom` says.
        return Tempo::LegacyLoopFrom(from);
    }
    Tempo::LegacyLoopBetween(from, (at + 1).max(from + 1))
}

/// The objects' cycle window — the OLD span law, and still the animals'
/// and the water life's: a state that names the rows to repeat gets
/// exactly those rows back and everything to the END of the list, never
/// the rows before them; a state that names none cycles as a whole, as
/// it always did. `[A_DEAD]` of `SEP.MOV` is the case that shows:
/// `-12,400,GOTO_REL -3` is the bird hanging under its parachute over
/// and over, and pretending the whole list was the cycle played its
/// standing frames again while it fell. The window runs on to the end
/// because the loops' authored trailing `0,4400`-style rest rows
/// (preserved as `NO_ART` holds) set the pause between cycles.
pub(crate) fn span_loop(tl: &StateTimeline) -> Tempo {
    tl.loops
        .iter()
        .find(|(_, to)| *to > 0 && *to < tl.timeline.len())
        .map_or(Tempo::LegacyLoop, |(_, to)| Tempo::LegacyLoopFrom(*to))
}

/// The row a state's own tail loop begins at, in its own row list: the
/// `GOTO` / `GOTO_REL` word its script wrote names that row (`loops`),
/// and the rows before it are the way in, played once. `0` is a state
/// that wrote no such word — one that repeats its whole row list.
///
/// A row list this engine has LENGTHENED still answers correctly: the
/// rows the loop names keep the numbers they had, because extra copies
/// are only ever appended after them.
#[must_use]
pub(crate) fn tail_loop_start(tl: &StateTimeline) -> usize {
    tl.loops.iter().find(|(_, to)| *to < tl.timeline.len()).map_or(0, |(_, to)| *to)
}

/// A look gesture plays its rows ONCE, at the state-feed clock
/// (`TIME_FEED_SCALE` — the 4x the record's row grammar is written at,
/// the same clock the climb and the work states run at: full-source
/// milliseconds put a glance at 1.7 s, 4x the walk the player was
/// just steering, and that was the lag reported: "looking up, and
/// looking down animations are to slow in relation to lion movement",
/// 2026-11-30), and then HOLDS the last frame for as long as the key
/// is held. `StateFeedFrom` with `from` on the last row is exactly
/// that grammar: the rows before it are the way in, played once, and
/// only that frame comes back. The endless cycle the player rejected
/// ("animation of looking up and looking down is looped",
/// 2026-11-30) did more than repeat: every round took the crouch back
/// THROUGH STANDING and the glance back THROUGH LEVEL EYES — a
/// repeating wait returning to frames without the very thing it waits
/// with, the fault already refused for the Walkman. The authored word
/// for the held crouch is one row long: `WAIT !K_DOWN`.
pub(crate) fn look_tempo(tl: &StateTimeline) -> Tempo {
    Tempo::StateFeedFrom(tl.timeline.len() - 1)
}
