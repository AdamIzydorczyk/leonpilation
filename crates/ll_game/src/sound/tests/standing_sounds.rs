//! The sounds a level stands at: carry and no farther, the turn
//! down as the world moves away, a row's word one voice and its
//! animal's call two, the flock's bite, and the end of a level's
//! play taking every standing voice down.

use super::*;

/// What the level's water is worth at a distance: full at the water,
/// gone well before the next one, and a line between. ENGINE LAW —
/// nothing in the shipped data states a volume or a reach.
#[test]
fn a_standing_sound_carries_so_far_and_no_farther() {
    assert_eq!(carry(0.0, &Tunables::default()), 1.0, "in the water");
    assert_eq!(carry(HEARD_AT, &Tunables::default()), 1.0, "still the width of one column away");
    assert!((carry((HEARD_AT + HEARD_PAST) / 2.0, &Tunables::default()) - 0.5).abs() < 1e-6, "a walk is a slope");
    assert_eq!(carry(HEARD_PAST, &Tunables::default()), 0.0, "and it is gone, not a hum");
    assert_eq!(carry(5_000.0, &Tunables::default()), 0.0, "the far end of the level is silent");
}

/// Asking every tick with the lion walking is a fade, and asking with
/// him out of earshot starts nothing at all.
#[test]
fn a_standing_voice_is_turned_down_as_the_world_moves_away() {
    let desk = stage(&["wodospad.wav"]);
    desk.stand("wodospad.wav", carry(1_040.0, &Tunables::default()));
    assert!(desk.mixer.as_ref().unwrap().lock().unwrap().voices.is_empty(), "the level start");
    desk.stand("wodospad.wav", carry(100.0, &Tunables::default()));
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(live.voices.len(), 1, "heard when the water is near");
    assert!(live.voices[0].gain > 0.99, "close enough is full");
    drop(live);
    desk.stand("wodospad.wav", carry(300.0, &Tunables::default()));
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(live.voices.len(), 1, "one voice, whatever the distance");
    assert!((live.voices[0].gain - 0.5).abs() < 1e-6, "half-way is half as loud");
    drop(live);
    let mut out = vec![0.0f32; 4];
    desk.mixer.as_ref().unwrap().lock().unwrap().voices.iter().for_each(|_| {});
    let mut mixer = desk.mixer.as_ref().unwrap().lock().unwrap();
    mixer.fill(&mut out);
    assert!(out[0] > 0.0 && out[0] < 0.5 * MASTER + 1e-3, "and the mix hears that gain");
}

/// The rows that stand are the level saying a thing RUNS. It has a
/// length, not loop points, so the join is the raw one and the sound
/// is heard as running rather than as one clip.
#[test]
fn a_standing_voice_starts_again_rather_than_ending() {
    let mut mixer = Mixer::new(1);
    mixer.voices.push(standing(Arc::from(vec![0.5f32; 4])));
    let mut out = vec![0.0f32; 10];
    mixer.fill(&mut out);
    assert!(out.iter().all(|stage| *stage > 0.0), "the callback never runs out of it");
    assert_eq!(mixer.voices[0].at, 10 % 4, "the read position wrapped, and only the wraps");
    mixer.voices.retain(|voice| voice.standing || voice.at < voice.frames());
    assert_eq!(mixer.voices.len(), 1, "and it is never dropped for being at its end");
}

/// The caller asks from the state of the world every tick, so the two
/// calls have to be idempotent — and the standing sound must not be
/// dropped to make room for a one-shot.
#[test]
fn standing_is_asked_once_and_taken_away_by_name() {
    let desk = stage(&["wodospad.wav", "au.wav"]);
    for _ in 0..5 {
        desk.stand("wodospad.wav", 1.0);
    }
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(live.voices.len(), 1, "asking five times is one sound");
    assert!(live.voices[0].standing, "and it is the standing one");
    drop(live);
    for _ in 0..MAX_VOICES + 3 {
        desk.play("au.wav");
    }
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert!(live.voices.iter().any(|voice| voice.standing), "the water outlives the crowd");
    assert!(
        live.voices.iter().filter(|voice| !voice.standing).count() <= MAX_VOICES,
        "the one-shots are what gets capped"
    );
    drop(live);
    desk.stand_off("wodospad.wav");
    desk.stand_off("wodospad.wav");
    assert!(desk.mixer.as_ref().unwrap().lock().unwrap().voices.iter().all(|voice| !voice.standing));
}

/// A WORD A PLACED STATE ASKS ON ITS ROWS IS ONE VOICE, NOT ONE VOICE PER
/// PLACEMENT (`Sound::play_row_word`; the law: `docs/engine-conventions.md`,
/// §A STATE'S ROW WORD IS ASKED AT THE ROW ITS RECORD NAMES IT). The level
/// places the same state many times and at the same offset: RAN.01 writes
/// `sample=0 smpauto` on the rows of 71 of its lightning and places 52 of
/// them along its 28 800 px with nothing written between them, so on the tick
/// a bolt begins every one of them that is in the picture asks the same 1.6 s
/// thunder at the same moment — and its two flocks write `sample=1 smpauto` on
/// a row of `[A_RUN]`, a row their run states come round to three times a
/// second. Asked as separate voices that is not weather and not a flock, it is
/// a wall of noise, so a word that is already sounding is not asked again. An
/// EVENT ask (`play_index`) is not this: one thing that happened is one voice.
#[test]
fn a_rows_word_is_one_voice_and_is_asked_again_once_it_has_ended() {
    // The stage's list carries its positions, exactly as a cooked level's
    // does: row 0 of RAN.01's list is its thunder, row 1 its birds, and its
    // records address them by those numbers.
    let desk = stage(&["grzmot.wav", "ptactwo.wav"]);
    // The in-phase placements, all reaching their bolt on one tick.
    for _ in 0..50 {
        desk.play_row_word(0);
    }
    {
        let live = desk.mixer.as_ref().unwrap().lock().unwrap();
        assert_eq!(live.voices.len(), 1, "fifty asks for a word that is sounding are one voice");
        assert_eq!(live.voices[0].name, "grzmot.wav");
        assert!(!live.voices[0].standing, "and it ends: these records write `smpauto`, not `smp_loop`");
    }
    // A different sample asked at the same moment is not silenced by it.
    desk.play_row_word(1);
    assert_eq!(desk.mixer.as_ref().unwrap().lock().unwrap().voices.len(), 2, "different words, different voices");
    // Play both samples out and ask again: the word has been heard, so the
    // next ask is a new one. The weather keeps its own rhythm, not one clap.
    let mut out = vec![0.0f32; 16];
    {
        let mut mixer = desk.mixer.as_ref().unwrap().lock().unwrap();
        // The stage's rows are [`STAGE_FRAMES`] frames (see [`stage`]), so a
        // row's own length is what plays a voice out — not two blocks.
        for _ in 0..(STAGE_FRAMES / 16) {
            mixer.fill(&mut out);
        }
        assert!(mixer.voices.iter().all(|voice| voice.at >= voice.frames()), "both have been played out");
        // A real callback outlives the frames a voice ends in, and the next
        // block is what lets it go (`Mixer::fill`'s first line).
        mixer.fill(&mut out);
        assert!(mixer.voices.is_empty(), "and the mixer has let them go");
    }
    desk.play_row_word(0);
    assert_eq!(
        desk.mixer.as_ref().unwrap().lock().unwrap().voices.len(),
        1,
        "asked after its end, the word is heard again"
    );
    // And the event law still holds next to it: two things that happened are
    // two voices of the same sample.
    desk.play_index(0);
    desk.play_index(0);
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(live.voices.iter().filter(|voice| voice.name == "grzmot.wav").count(), 3, "an event is an event");
}

/// THE SAME WORD, TWO LAWS: what a PLACED STATE says is one voice
/// (`play_row_word`, the pin above), and what an ANIMAL says is its own
/// voice — up to `ANIMAL_CALL_VOICES` copies of one call at once, which
/// is the texture of birds calling over each other and the bound against
/// a wall of them (the next word about the same sky, 2026-12-10: "currently sounds
/// of birds sounds like looped"). `play_row_word_voice` answers whether
/// it started, and a refused ask leaves the mix exactly as it was. This cap
/// is the class of record whose call stands on a RUNNING state's rows with no
/// attack to catch it; a call the engine catches at a bite is one voice the
/// flock carries on, and that is the test below.
#[test]
fn a_placed_word_stays_one_voice_while_an_animals_call_answers_two() {
    let desk = stage(&["ptactwo.wav"]);
    for _ in 0..50 {
        desk.play_row_word(0);
    }
    assert_eq!(sounding(&desk).len(), 1, "fifty asks for a placed state's word are one voice");
    let flock = stage(&["ptactwo.wav"]);
    assert!(flock.play_row_word_voice(0, 2), "a bird may start its own copy");
    assert!(flock.play_row_word_voice(0, 2), "and another bird its own, over it");
    assert!(!flock.play_row_word_voice(0, 2), "a third is refused — two copies of one call at most");
    assert_eq!(sounding(&flock).len(), 2, "two birds' own copies, and the cap held");
}

/// THE FLOCK HOLDS ONE CALL: A BITE OPENS THE ROW'S VOICE AND THE NEXT BITE
/// CARRIES IT ON — one voice with its end moved later, never a second copy of
/// the sample (the user's fourth word about the same sky, 2026-12-10: "bird
/// sound starts at attack and is continued bit longer after that … if other
/// bird attack meantime continue bird sound … dead bird, end of sound or
/// continue if meantime appears attack"). And the call ends with the animal
/// that holds it: `end_row_word` takes the voice down at the read position,
/// the same hard end every window has. Which bird holds it is not the mix's
/// business — that is `creatures::Creature::the_call_a_dying_animal_takes_-
/// with_it`, and the fight between them is `combat::answer_the_animals_rows`.
#[test]
fn a_flock_bite_carries_the_call_on_and_the_bird_that_holds_it_ends_it() {
    let flock = stage(&["ptactwo.wav"]);
    // A bite opens the row's voice, from the place in the recording the bird
    // asked from, for the seconds of its own attack plus its re-arm.
    assert!(matches!(flock.hold_row_word_window(0, 1.0, 2.0), CallVoice::Started), "the first bite starts the call");
    let (name, from, first_end) = windows(&flock).into_iter().next().expect("the voice that bite opened");
    assert_eq!(
        (name.as_str(), from, first_end),
        ("ptactwo.wav", STAGE_RATE as usize, STAGE_RATE as usize * 2),
        "…of the row, from the asked place, to the asked end, in frames of the stage's rate"
    );
    // A second bite while that voice is sounding starts nothing: it carries
    // the same one on, for as long as its own attack and re-arm run.
    assert!(matches!(flock.hold_row_word_window(0, 2.0, 3.5), CallVoice::Carried), "another bird's bite carries it on");
    assert_eq!(sounding(&flock).len(), 1, "one voice, whatever the flock does — this path has no copies to count");
    let (name, from, carried) = windows(&flock).into_iter().next().expect("the same voice");
    assert_eq!(
        (name.as_str(), from),
        ("ptactwo.wav", STAGE_RATE as usize),
        "…the same voice from the same place in the recording: a carry does not move where the call is read from"
    );
    assert_eq!(carried, STAGE_RATE as usize * 7 / 2, "…and its end has moved to the second bite's");
    // A call that nothing carries on ENDS at its own window, by itself: the
    // tail is the attack and its re-arm, never the row it was read from. This
    // is the "long loop" of the word before this one, pinned at the mixer —
    // asked once and left alone, the row is not still sounding.
    let left_alone = stage(&["ptactwo.wav"]);
    assert!(matches!(left_alone.hold_row_word_window(0, 1.0, 2.0), CallVoice::Started), "a bite opens it");
    play_out_voices(&left_alone);
    assert!(
        sounding(&left_alone).is_empty(),
        "…and it plays out and is gone: nothing in this engine loops a flock's row"
    );

    // The animal that holds the call dies: the sound ends with it.
    assert!(flock.end_row_word(0), "the call the bird held is taken down");
    assert_eq!(sounding(&flock).len(), 0, "nothing plays on out of an animal that is gone");
    assert!(!flock.end_row_word(0), "and there is nothing to take down a second time");
    // A window that has read all it has to say is not a call to carry on: a
    // bite after it opens a fresh one. Asked on a desk whose mixer has been
    // filled past that window, so the answer does not depend on which block
    // the reaper takes the spent voice out on.
    let spent = stage(&["ptactwo.wav"]);
    assert!(
        matches!(spent.hold_row_word_window(0, 0.0, 0.25), CallVoice::Started),
        "a window of two frames of the row"
    );
    {
        let mut out = [0.0f32; 16];
        let mut live =
            spent.mixer.as_ref().expect("the stage's mixer").lock().unwrap_or_else(|poison| poison.into_inner());
        live.fill(&mut out);
    }
    assert!(windows(&spent).iter().all(|(_, at, stops)| stops <= at), "that window has read all of itself");
    assert!(
        matches!(spent.hold_row_word_window(0, 1.0, 2.0), CallVoice::Started),
        "…so the next bite opens a fresh call rather than carrying a spent one"
    );
    // A row the level's list does not carry is silence, and owns nothing.
    assert!(matches!(flock.hold_row_word_window(7, 0.0, 1.0), CallVoice::Silent), "no such row, no voice");
}

/// The end of a level's playing is the end of everything its world
/// asked to stand: the tune, the water, a radio still sitting. A
/// menu is not a place any of them belongs (asked 2026-12-03: the
/// walkman's song outlived the level and played under the main
/// menu, because leaving through the ask screen stopped only the
/// tune). One-shots are unaffected — each ends with its own buffer.
#[test]
fn the_end_of_a_levels_playing_takes_every_standing_voice_down() {
    let mut desk = stage(&["wodospad.wav", "metal.wav", "au.wav"]);
    // The radio asks by its row index, as `[A_BORRING sample=…]`
    // writes: stand it the way the state does.
    let row = desk.by_name.get("metal.wav").cloned().expect("the row is there");
    desk.by_index.insert(1, row);
    desk.stand("wodospad.wav", 1.0);
    desk.stand_index(1, 1.0);
    desk.play("au.wav");
    {
        let live = desk.mixer.as_ref().unwrap().lock().unwrap();
        assert_eq!(live.voices.iter().filter(|voice| voice.standing).count(), 2, "the water and the radio both stand");
        assert_eq!(
            live.voices.iter().filter(|voice| voice.name == "metal.wav").count(),
            1,
            "the row is stood by its index"
        );
    }
    desk.stand_all_off();
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert!(live.voices.iter().all(|voice| !voice.standing), "both stand down at once");
    assert!(live.voices.iter().any(|voice| !voice.standing), "and the one-shot of the last frame is its own business");
    drop(live);
    desk.stand_all_off();
    assert!(
        desk.mixer.as_ref().unwrap().lock().unwrap().voices.iter().all(|voice| !voice.standing),
        "a second taking-down is nothing new"
    );
}

/// A bank answers every name question even when it is the silent kind,
/// and a row the level does not have is never invented.
#[test]
fn a_quiet_level_still_refuses_a_row_it_does_not_have() {
    let desk = bank(&["pajakat.wav"]);
    desk.stand("wodospad.wav", 1.0);
    desk.stand_off("wodospad.wav");
    assert!(desk.mixer.is_none(), "no device, no voice, no change");
}

/// What the game plays on a pickup is read out of this level, and
/// the reading only holds while the level says what it says today.
/// The tools name a row on their own member lines (`KIJ.GRP`,
/// `KILOF.GRP` → `sample=10` = `przedm.wav`, "object"); the fruit's
/// 16 `POCISK` placements name NO row at all — that silence is what
/// the user asked to fix (2026-11-30: "kokos.wav should be a sound
/// of collecting coconut(pocisk)") — and the level's own row 9 is
/// `kokos.wav`, the same word the fruit's art is built from
/// (`kokos.ani`, sheet `pocisk_kokos`). Sample and sprite agree, so
/// the sound is the level's, not one this engine invented.
#[test]
fn the_fruits_sample_is_its_own_art_word_and_its_placements_name_no_row() {
    let manifest = zaria();
    let fruit: Vec<&_> = manifest.objects.iter().filter(|object| object.kind == "POCISK").collect();
    assert!(
        fruit.len() >= 16 && fruit.iter().all(|object| object.sound.is_none()),
        "{} fruit placements, {} of them authoring a sound of their own",
        fruit.len(),
        fruit.iter().filter(|object| object.sound.is_some()).count()
    );
    let row = |index: u32| {
        manifest
            .sounds
            .iter()
            .find(|sheet| sheet.index == index)
            .map(|sheet| sheet.name.as_str())
            .unwrap_or("<no such row>")
    };
    assert_eq!(row(9), "kokos.wav", "the fruit's own row");
    assert_eq!(row(10), "przedm.wav", "the tools' authored row");
    assert!(
        manifest.objects.iter().filter(|object| object.kind == "GRABOBJ").all(|object| object.sound == Some(10)),
        "both tool placements still ask row 10 themselves"
    );
    assert!(
        manifest.sheets.iter().any(|sheet| sheet.name == "pocisk_kokos" && sheet.png.contains("kokos")),
        "the fruit's art is named for the same word as that sample"
    );
}
