//! Creature animation timeline, strike window, sound-row, and word-trigger helpers.

use ll_format::manifest::{ObjectAnim, StateTimeline};

use crate::rows::{self, TIME_FEED_SCALE};

pub(crate) fn timeline_of(anim: &ObjectAnim) -> StateTimeline {
    StateTimeline {
        state: anim.state.clone(),
        sheet: String::new(),
        timeline: anim.timeline.iter().map(|(frame_number, duration, _)| (*frame_number, *duration)).collect(),
        // No art switches: no object script of this level writes one, so
        // `ObjectAnim` has no such field (census: `ll_cook`'s
        // `examples/art_switches.rs`).
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        // The state's own jump words, kept with the row numbers this
        // engine plays them at: what to do with them is the caller's,
        // and for a body that is walking or dying it is "these rows
        // again" — see `Tempo::LegacyLoopFrom`.
        loops: anim.loops.clone(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // What this state says it sounds like, kept with the rows it is
        // asked from: which of them is heard is the caller's business.
        sound: anim.sound.clone(),
        time: anim.time,
        physics: None,
        pull: Vec::new(),
    }
}

/// Wall-clock length of one playthrough of a time-fed state, at the
/// row-clock playback scale (this is also the attack state's lifetime,
/// keeping the state timer and the animation in lockstep). The
/// arithmetic is the rows module's; what stays here is the animal's
/// own floor for a record that writes no durations — an animal law,
/// not a row-maths one.
pub(crate) fn anim_seconds(anim: &ObjectAnim, fallback: f32) -> f32 {
    let seconds = rows::object_span_seconds(anim, TIME_FEED_SCALE);
    if seconds <= 0.0 { fallback } else { seconds }
}

/// The row of an armed state the same animal's own ART reaches on, in
/// seconds of that state: the `contact:` the cooker measured off the
/// packed frames — how far each row's pose sits from the pose the animal
/// stands in. `None` when the state names no such row (its art never
/// moves, or the bundle predates the measurement).
///
/// This is the eye's ruling of 2026-11-30, on the rhinoceros: its record
/// arms the blow on row 3 of its nine attack rows and lets go on row 7,
/// and its art comes DOWN through rows 3, 4 and 5 — the horn's tip is at
/// ground level, in the lion's legs, only at row 4. A blow spent at the
/// arming row reached the lion a tenth of a second before the animal had
/// finished its swing ("the rhino's damage arrives before its attack
/// art"). The record says WHEN A BLOW MAY LAND; the art says WHERE IT
/// LANDS, and the two are the same row only when the art says so.
pub(super) fn art_opens(anim: &ObjectAnim) -> Option<f32> {
    let row = anim.contact?;
    (row < anim.timeline.len()).then(|| rows::object_row_start_seconds(anim, row, TIME_FEED_SCALE))
}

/// The part of an animal's own attack state when its blow is OUT, in
/// seconds: the rows between its `ATC_ON` and `ATC_OFF`, added up on
/// the same row clock `anim_seconds` runs the state at, so the hit and
/// the art open and shut together. Every attacking animal on this level
/// writes the pair, and they are NOT the same fraction of the state —
/// `[A_ATAK]` of `PAJAKZ.MOV` arms at `-7,400,ATC_ON` and lets go only
/// at `-12,400,ATC_OFF`, its last row (rows 6…11 of 12), while
/// `[A_ATAK]` of `LICHA3.MOV` arms at `-4,400` of eight rows (3…7).
/// The spider bites at the END of its state and the louse two rows
/// before its own end; pretending otherwise bit the lion a whole wind-up
/// before the spider had drawn its fangs out.
pub(super) fn strike_rows(anim: &ObjectAnim) -> Option<(f32, f32)> {
    let (from, to) = *anim.atc.first()?;
    let (start, end) = (
        rows::object_row_start_seconds(anim, from, TIME_FEED_SCALE),
        rows::object_row_start_seconds(anim, to + 1, TIME_FEED_SCALE),
    );
    (end > start).then_some((start, end))
}

/// The sound a state asks for and WHEN: its `sample=` names a row of the
/// level's list and `smpauto` names the row of its own timeline that asks,
/// which is turned into seconds of the state exactly as [`strike_rows`]
/// turns the reach window — the same clock the state's art plays at. An
/// animal's states each write one such row (`SEP.MOV`'s `[A_ATAK]` puts
/// its word on the same row as its `ATC_ON`; its `[A_DOSTAL]` one row in)
/// so the first is the one: a state that wrote two would be asking twice,
/// and that is a lion's fight state, not an animal's.
///
/// Asked at exactly that row — with one exception, an animal's ATTACK
/// word: the level does not agree with itself, `[A_ATAK]` of `SEP.MOV`
/// and `LICHA3.MOV` write `smpauto` on the row that arms `ATC_ON`,
/// while `PAJAKZ.MOV` and `NOS.MOV` write it on their FIRST row, with
/// the bite armed at rows 6 and 3. As written the hiss runs through the
/// whole wind-up and the rhino grunts 0.3 s before anything can reach
/// the lion — and asked again, the ear called that a desync, not the
/// level's timing: an earlier build moved such asks to the bite
/// (`27b16b9`), was reverted to the record (`e34959a`), and the record
/// lost to the ear when the game was played (`2026-11-30`). An ATTACK
/// is now heard by [`ask_at_strike`]. HURT and death are reactions —
/// `[A_DOSTAL]` of `NOS.MOV` bellows from its first row, which IS the
/// tick the blow lands — and a machine asks its own question of its
/// own rows (`gadgets::Gadget::step`); both stay exactly as written,
/// which is why this is crate-visible.
pub(crate) fn ask_at(anim: Option<&ObjectAnim>) -> Option<(u32, f32)> {
    let anim = anim?;
    let (row, rows) = anim.sound.clone()?;
    let at = rows.first().copied().unwrap_or(0);
    let row_ms: f32 = anim.timeline.iter().take(at).map(|(_, duration, _)| *duration as f32).sum();
    Some((row, rows::seconds_of_ms(row_ms, TIME_FEED_SCALE)))
}

/// The word of an ATTACK, caught up to the moment its own animation
/// strikes: asked at the LATER of the row the level wrote and the row
/// that opens `ATC_ON`. A state that wrote its word at the bite
/// (`SEP.MOV`, `LICHA3.MOV`) is untouched; one that wrote no `ATC_ON`
/// asks as written — there is no authored strike to catch it. ENGINE
/// LAW, and the user asked for it plainly: the attack sound belongs to
/// the moment the attack animation attacks.
pub(crate) fn ask_at_strike(anim: &ObjectAnim) -> Option<(u32, f32)> {
    let (row, at) = ask_at(Some(anim))?;
    Some((row, strike_rows(anim).map_or(at, |(from, _)| at.max(from))))
}

/// The `GEN …` words one state's rows write, at the seconds into the
/// state each of its own rows starts on — the same row clock
/// `strike_rows` and `sound_of_the_running_state` read these states on.
/// The cook carries these verbatim (`ObjectAnim::signals`); this only
/// turns the row number into the moment that row is playing.
pub(crate) fn words_at(anim: Option<&ObjectAnim>) -> Vec<(f32, String)> {
    anim.map(|anim| {
        anim.signals
            .iter()
            .map(|(row, word)| (rows::object_row_start_seconds(anim, *row, TIME_FEED_SCALE), word.clone()))
            .collect()
    })
    .unwrap_or_default()
}
