// The sound module's law pins — the same module, moved out whole at
// the spelling docs/testing-and-harness.md §Where tests live gives an
// inline test module past ~600 lines (2026-12-16, the sound.rs size
// payment, docs/JOURNAL.md). `use super::*` still sees the private
// items; names, counts and output are unchanged.
use super::*;
use crate::tunables::Tunables;

/// The boot chain's ask, with no device in sight: a film's voice
/// stands on the mixer while its screen does and is gone when the
/// screen comes down — the chain plays its films' own PCM (the
/// `.IS` `ESC` regions) and never leaves a voice over the next
/// picture. A muted or device-less run (`Sound::default`) has no
/// voice to start at all, which is the same silence everywhere.
#[test]
fn a_film_voice_stands_till_its_screen_comes_down() {
    let sound = Sound { mixer: Some(Arc::new(Mutex::new(Mixer::new(2)))), rate: 44_100, ..Sound::default() };
    let pcm: Vec<u8> = (0..is::BLOCK_FRAMES).flat_map(|sample_index| (sample_index as i16).to_le_bytes()).collect();
    sound.play_film("logo", &pcm, 1);
    assert!(sound.film_playing("logo"), "the movie's voice stands while its screen does");
    sound.stop_film("logo");
    assert!(!sound.film_playing("logo"), "taking the screen down stops its voice");
    let quiet = Sound::default();
    quiet.play_film("logo", &pcm, 1);
    assert!(!quiet.film_playing("logo"), "a quiet run never has a voice to stop");
}

/// A one-shot voice and a standing one: the mixer's own shape, and the
/// only difference between them is the flag.
fn shot(data: Buffer) -> Voice {
    Voice {
        name: "t.wav".to_string(),
        data,
        at: 0,
        until: usize::MAX,
        channels: 1,
        loop_at: 0,
        standing: false,
        gain: 1.0,
        music: false,
    }
}
fn standing(data: Buffer) -> Voice {
    Voice {
        name: "t.wav".to_string(),
        data,
        at: 0,
        until: usize::MAX,
        channels: 1,
        loop_at: 0,
        standing: true,
        gain: 1.0,
        music: false,
    }
}

/// A sine at `hz` over `ms` milliseconds, sampled at `rate`.
fn tone(rate: u32, hz: f64, ms: u32) -> Vec<f32> {
    let frames = usize::try_from(rate * ms / 1_000).unwrap();
    let step = (2.0 * std::f64::consts::PI * hz) / f64::from(rate);
    (0..frames)
        .map(|frame_index| {
            let frame_index = f64::from(u32::try_from(frame_index).unwrap());
            (step * frame_index).sin() as f32
        })
        .collect()
}

/// Cycles per second, counted the only way that needs no FFT: the
/// zero crossings, across the buffer's own length.
fn measured_hz(wave: &[f32], rate: u32) -> f64 {
    let crossings =
        f64::from(u32::try_from(wave.windows(2).filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0)).count()).unwrap());
    crossings * f64::from(rate) / (2.0 * f64::from(u32::try_from(wave.len()).unwrap()))
}

/// The asked rate is a PITCH and a LENGTH at once — the second
/// number on the level's row is not metadata. Measured on a tone, so
/// the law above is checked against what a listener would hear.
#[test]
fn the_asked_rate_changes_the_length_and_the_pitch() {
    let src = tone(8_000, 200.0, 1_000);
    assert!((measured_hz(&src, 8_000) - 200.0).abs() < 1.0, "the test's own tone, first");

    // Asked at its own rate onto the same device: nothing to hear.
    let same = resample(&src, 8_000, 8_000);
    assert_eq!(same.len(), src.len(), "a matching rate is the identity");
    assert!((measured_hz(&same, 8_000) - 200.0).abs() < 1.0);
    assert!((same[0] - src[0]).abs() < 1e-3, "and it starts where the file starts");

    // An octave DOWN from the rate it was recorded at: the sound
    // lasts twice as long and the tone is half the frequency.
    let slow = resample(&src, 4_000, 8_000);
    assert_eq!(slow.len(), src.len() * 2, "it lasts frames/asked seconds, not frames/recorded seconds");
    assert!((measured_hz(&slow, 8_000) - 100.0).abs() < 1.0);

    // And UP, which is what every row of ZARIA.01 asks: a file
    // recorded at 8 000 played at 16 000. The frame count is the
    // same — the device rate and the asked rate agree — but the
    // device reads them twice as fast, so the sound is half as long
    // and an octave higher. This is the case the bank was recorded
    // for, and the reason the file's own header rate is not used.
    let up = resample(&src, 16_000, 16_000);
    assert_eq!(up.len(), src.len(), "the asked rate decides the length, not the device");
    assert!((measured_hz(&up, 16_000) - 400.0).abs() < 2.0);

    // The same asked rate onto a different device: the same seconds,
    // in that device's own frame count.
    let other = resample(&src, 16_000, 32_000);
    assert_eq!(other.len(), src.len() * 2, "one device frame per 1/16 000 s, either way");
    assert!((measured_hz(&other, 32_000) - 400.0).abs() < 2.0);

    // Nothing an empty input or a zero rate can turn into a panic.
    assert!(resample(&[], 16_000, 44_100).is_empty());
    assert!(resample(&src, 0, 44_100).is_empty());
    assert!(resample(&src, 16_000, 0).is_empty());
}

#[test]
fn a_voice_is_read_once_per_device_frame_and_dropped_on_the_next_callback() {
    let mut mixer = Mixer::new(1);
    mixer.voices.push(shot(Arc::from(tone(1_000, 50.0, 1_000))));
    let mut out = vec![0.0f32; 1_000];
    mixer.fill(&mut out);
    assert_eq!(mixer.voices[0].at, 1_000, "one frame of the sample per device frame, and no further");
    let peak = out.iter().fold(0.0f32, |peak_so_far, sample| peak_so_far.max(sample.abs()));
    assert!(peak > 0.0 && peak <= MASTER + 1e-3, "one voice peaks at the master gain");
    // Its end is noticed at the NEXT callback: the cost of mixing in
    // the callback itself, and one that no part of the world can see.
    let mut next = vec![0.0f32; 10];
    mixer.fill(&mut next);
    assert!(mixer.voices.is_empty(), "a finished voice is gone, not rewound");
    assert!(next.iter().all(|sample| *sample == 0.0), "and it leaves silence, not a repeat");
}

/// The OPCJE screen's two bars are two separate dials: a tune's
/// gain and the world's sounds' gain, each a multiplier the mixer
/// applies to every live voice. So a bar lowered WHILE a voice plays
/// is heard by the voice already playing — the whole reason the
/// levels live on the mixer and not on the ask that started a voice
/// (asked 2026-12-02: "audio isnt on/off there are sliders to
/// change volume").
#[test]
fn the_two_bars_move_tunes_and_the_worlds_sounds_apart() {
    let mut mixer = Mixer::new(1);
    let mut tune = standing(Arc::from(tone(1_000, 50.0, 1_000)));
    tune.music = true;
    let mut world = shot(Arc::from(tone(1_000, 50.0, 1_000)));
    world.name = "water.wav".to_string();
    mixer.voices.push(tune);
    mixer.voices.push(world);
    // One bar at silence, the other at half: what reaches the
    // speakers is ONE tone at half, not two summing.
    mixer.music_gain = 0.0;
    mixer.effects_gain = 0.5;
    let mut out = vec![0.0f32; 1_000];
    mixer.fill(&mut out);
    let peak = out.iter().fold(0.0f32, |peak_so_far, sample| peak_so_far.max(sample.abs()));
    let half = MASTER * 0.5;
    assert!((peak - half).abs() < 0.02, "the tune is silent and the water plays at half: peak {peak}, expected {half}");
}

#[test]
fn a_voice_that_ends_inside_a_callback_leaves_the_rest_of_it_silent() {
    // The case the first version of `fill` got wrong: a real callback
    // is a block of frames, and sounds end in the middle of one. The
    // audio thread panicked on the frame past the end.
    let mut mixer = Mixer::new(1);
    mixer.voices.push(shot(Arc::from(vec![0.5f32; 4])));
    let mut out = vec![0.0f32; 10];
    mixer.fill(&mut out);
    assert_eq!(&out[..4], &[0.5 * MASTER; 4], "its four frames play");
    assert!(
        out[4..].iter().all(|sample| *sample == 0.0),
        "and the callback's remaining six frames hold nothing from it"
    );
    assert_eq!(mixer.voices[0].at, 10, "the read position still walks the callback");
}

#[test]
fn mono_reaches_every_channel_of_a_stereo_device_at_one_gain() {
    let mut mixer = Mixer::new(2);
    mixer.voices.push(shot(Arc::from(vec![0.5f32; 8])));
    let mut out = vec![0.0f32; 10];
    mixer.fill(&mut out);
    assert_eq!(out[0], out[1], "mono in, both channels out");
    assert!((out[0] - 0.5 * MASTER).abs() < 1e-3, "scaled once per frame, not once per channel");
    // Ten samples of a stereo device is five frames: the voice moved
    // five, not ten.
    assert_eq!(mixer.voices[0].at, 5);
}

#[test]
fn voices_add_up_and_never_wrap_past_the_device() {
    let mut mixer = Mixer::new(1);
    let loud: Buffer = Arc::from(vec![1.0f32; 8]);
    for _ in 0..4 {
        mixer.voices.push(shot(Arc::clone(&loud)));
    }
    let mut out = vec![0.0f32; 8];
    mixer.fill(&mut out);
    assert!(out.iter().all(|sample| sample.abs() <= 0.999_5), "no wrap into silence or into a click");
    assert!(
        out[0] > 0.99 && out[0] <= 0.999_5,
        "four full-scale voices add up to more than one — and the ceiling, not the \
         sample width, is what stops them"
    );
}

/// The same mix into a 16-bit device: in the device's own scale, and
/// still no wrap.
#[test]
fn the_same_mix_reaches_a_16_bit_device_in_its_own_scale() {
    let mut mixer = Mixer::new(1);
    mixer.voices.push(shot(Arc::from(vec![0.5f32; 4])));
    let mut out = vec![0i16; 4];
    mixer.fill(&mut out);
    let expected = 0.5 * f64::from(MASTER) * f64::from(i16::MAX);
    let got = f64::from(out[0]);
    assert!(
        (got - expected).abs() < expected * 0.02,
        "the device's own scale, not a second gain: {got} against {expected}"
    );
    assert!(out.iter().all(|sample| *sample > 0), "not silence, not a wrap past the maximum");
}

/// The quiet level is a real state, not a missing one: every call the
/// game makes on it is allowed and does nothing.
#[test]
fn a_level_with_no_device_answers_everything_with_silence() {
    let quiet = Sound::default();
    quiet.play_index(18);
    quiet.play_index(999);
    assert!(quiet.by_index.is_empty());
    assert!(quiet.mixer.is_none());
    assert_eq!(quiet.ms_of(441), 0);
}

/// A bank of row NAMES with no device behind it: the level's naming
/// law is a name question, and answering it must not need a sound card.
fn bank(names: &[&str]) -> Sound {
    Sound {
        by_name: names
            .iter()
            .map(|name| {
                // Eight frames of a flat level, so the same bank can
                // also be asked what gets started and stopped.
                let sample = Sample { name: (*name).to_string(), data: Arc::from(vec![0.5f32; 8]) };
                ((*name).to_string(), Arc::new(sample))
            })
            .collect(),
        ..Sound::default()
    }
}

/// How many voices a desk is holding, and of what: what a placed state's word
/// did to the mix, which the combat tests ask too. A free function because
/// `mixer` is the module's own — no production code ever reads it back.
pub(crate) fn sounding(desk: &Sound) -> Vec<String> {
    desk.mixer.as_ref().map_or_else(Vec::new, |mixer| {
        let mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer.voices.iter().map(|voice| voice.name.clone()).collect()
    })
}

/// Plays the stage's one-shot voices out: `Mixer::fill` lets a played-out
/// voice go on its next block, so the blocks are filled until the mix holds
/// nothing that is not standing. The bound is the test's own safety — a
/// voice that never ends is a mixer bug, and it fails here with a name
/// rather than as a hang. A test that asks what happens when a voice frees
/// (an animal's call ending, the next one's turn) ends the voices this way,
/// with no sound card behind it.
pub(crate) fn play_out_voices(desk: &Sound) {
    let Some(mixer) = &desk.mixer else { return };
    let mut out = vec![0.0f32; 16];
    let mut mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
    for _ in 0..(STAGE_FRAMES / 16 + 2) {
        mixer.fill(&mut out);
        if mixer.voices.iter().all(|voice| voice.standing) {
            return;
        }
    }
    let still = mixer.voices.iter().map(|voice| voice.name.clone()).collect::<Vec<_>>();
    panic!("the stage's one-shot voices never played out: {still:?}");
}

/// The same bank with a mixer behind it, and with the list's own
/// positions: a cooked level's `sample=N` addresses its list BY INDEX,
/// so a stage that answers a word by index needs the same table the
/// level has. Stands for the combat tests too — which ask what a placed
/// state's word does to the mix, with no sound card behind it.
///
/// Its rows are [`STAGE_FRAMES`] frames at [`STAGE_RATE`] — four seconds
/// of a row — where the bare [`bank`] holds eight. That length is the
/// whole point for the animal-call law: the longest call window any
/// shipped record asks is RAN.01's flock at 1.23 s of its own attack plus
/// its 0.8 s of re-arm, and a one-second row could never show a window
/// being cut or carried on at all. The frames
/// are still whole seconds of the rate, so a window asked in seconds
/// lands on whole frames and is countable
/// ([`Sound::hold_row_word_window`], [`windows]).
pub(crate) fn stage(names: &[&str]) -> Sound {
    let rows: Vec<Arc<Sample>> = names
        .iter()
        .map(|name| Arc::new(Sample { name: (*name).to_string(), data: Arc::from(vec![0.5f32; STAGE_FRAMES]) }))
        .collect();
    Sound {
        by_name: rows.iter().map(|sample| (sample.name.clone(), Arc::clone(sample))).collect(),
        by_index: rows.iter().enumerate().map(|(index, sample)| (index as u32, Arc::clone(sample))).collect(),
        mixer: Some(Arc::new(Mutex::new(Mixer::new(1)))),
        rate: STAGE_RATE,
        ..Sound::default()
    }
}

/// The device rate of [`stage`]: eight frames of its rows are one second
/// of them. Named so a test asks for a window in seconds and reads whole
/// frames back.
pub(crate) const STAGE_RATE: u32 = 8;

/// The frames a row of [`stage`] holds: four seconds at [`STAGE_RATE`],
/// longer than any call window the shipped records ask.
pub(crate) const STAGE_FRAMES: usize = STAGE_RATE as usize * 4;

/// The one-shot voices a desk is holding, with the window each was asked
/// for — (name, first frame, the frame it ends at). The row-word tests ask
/// what was started; the call tests ask HOW MUCH of it was started.
pub(crate) fn windows(desk: &Sound) -> Vec<(String, usize, usize)> {
    desk.mixer.as_ref().map_or_else(Vec::new, |mixer| {
        let mixer = mixer.lock().unwrap_or_else(|poison| poison.into_inner());
        mixer
            .voices
            .iter()
            .filter(|voice| !voice.standing)
            .map(|voice| (voice.name.clone(), voice.at, voice.stops_at()))
            .collect()
    })
}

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

/// The master gain belongs to the mixer now — the launch's
/// `audio.master` (`config::Audio`) rules the peak, not the
/// module's constant. The constant is only the default.
#[test]
fn a_launch_master_rules_the_mix() {
    let mut mixer = Mixer { master: 0.25, ..Mixer::new(1) };
    mixer.voices.push(shot(Arc::from(tone(1_000, 50.0, 1_000))));
    let mut out = vec![0.0f32; 50];
    mixer.fill(&mut out);
    let peak = out.iter().fold(0.0f32, |peak_so_far, sample| peak_so_far.max(sample.abs()));
    assert!(peak > 0.0 && peak <= 0.25 + 1e-3, "the launch's master caps the peak, not the shipped one");
}

/// The voice bound belongs to the mixer too: the launch's
/// `audio.voices` is what holds the crowd, and it is honoured
/// over the module default.
#[test]
fn a_launch_voice_bound_is_what_holds_the_crowd() {
    let desk = stage(&["au.wav"]);
    {
        let mut live = desk.mixer.as_ref().unwrap().lock().unwrap();
        live.max_voices = 2;
    }
    for _ in 0..6 {
        desk.play("au.wav");
    }
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(
        live.voices.iter().filter(|voice| !voice.standing).count(),
        2,
        "capped at the launch's number, not the shipped one"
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

/// A stereo voice — only the music ever is one — keeps its sides
/// apart, because the module's L,R,R,L pan is authored; a mono
/// sound still reaches both ears, which is what it always did.
#[test]
fn a_stereo_voice_keeps_its_pan_and_a_mono_one_reaches_both_ears() {
    let mut mixer = Mixer::new(2);
    let mut voice = shot(Arc::from(vec![0.5f32; 2]));
    voice.channels = 2;
    voice.data = Arc::from(vec![0.5f32, 0.0, 0.5, 0.0]); // all left
    mixer.voices.push(voice);
    mixer.voices.push(shot(Arc::from(vec![0.25f32; 2]))); // mono: both
    let mut out = vec![0.0f32; 4];
    mixer.fill(&mut out);
    let eps = 1e-6;
    assert!((out[0] - (0.75 * MASTER)).abs() < eps, "left is the panned plus the mono");
    assert!((out[1] - (0.25 * MASTER)).abs() < eps, "right is the mono only");
    assert!((out[2] - (0.75 * MASTER)).abs() < eps, "frame 2, same image");
    assert!((out[3] - (0.25 * MASTER)).abs() < eps);
}

/// A one-channel device is not a dropped half: the mean of the
/// sides is what mono output means.
#[test]
fn a_mono_device_gets_the_mean_not_the_left_half() {
    let mut mixer = Mixer::new(1);
    let mut voice = shot(Arc::from(vec![0.5f32; 2]));
    voice.channels = 2;
    voice.data = Arc::from(vec![0.5f32, 0.1, 0.5, 0.1]);
    mixer.voices.push(voice);
    let mut out = vec![0.0f32; 2];
    mixer.fill(&mut out);
    let mean = 0.3 * MASTER;
    assert!(out.iter().all(|sample| (sample - mean).abs() < 1e-6), "both sides, averaged");
}

/// The tune's loop is where its OWN table comes back, not frame 0:
/// an intro plays once, the body round again.
#[test]
fn a_music_voice_loops_at_its_seam_not_at_the_start() {
    let mut mixer = Mixer::new(1);
    // Samples that name their own frame, so the wrap is readable.
    // `as` because 0..4 is exactly representable — there is nothing to lose.
    let data: Vec<f32> = (0..4).map(|index| index as f32 / 10.0).collect();
    let mut voice = standing(Arc::from(data));
    voice.loop_at = 2;
    mixer.voices.push(voice);
    let mut out = vec![0.0f32; 10];
    mixer.fill(&mut out);
    let want: Vec<f32> = [0u32, 1, 2, 3, 2, 3, 2, 3, 2, 3].iter().map(|index| *index as f32 / 10.0 * MASTER).collect();
    for (got, want) in out.iter().zip(&want) {
        assert!((got - want).abs() < 1e-6, "the intro (0,1) plays once");
    }
}

/// The radio's song STANDS and the tune stands down for it: asked
/// by its row index, `metal.wav` loops from its first frame — the
/// state's own `smp_loop 0` word — and fifty ticks of asking are
/// one voice. The level's `.MOD` is off for the whole sit and
/// comes back when the radio does, which is the plain form of the
/// level's own `VOL_MUSIC` walk and the user's ruling (2026-11-30).
#[test]
fn the_radio_song_stands_and_the_tune_stands_down_for_it() {
    let mut desk = stage(&["metal.wav"]);
    // The walkman asks by the INDEX its row carries — row 2 of the
    // level's list, exactly as `[A_BORRING sample=2]` writes.
    let row = desk.by_name.get("metal.wav").cloned().expect("the row is there");
    desk.by_index.insert(2, row);
    desk.music = Some(Arc::new(Music {
        name: "zaria.mod".to_string(),
        data: Arc::from(vec![0.25f32; 8]),
        channels: 2,
        loop_at: 0,
    }));
    desk.play_music(); // the tune rides the level, until the sit asks
    desk.stop_music(); // the radio's ask takes it off
    for _ in 0..50 {
        desk.stand_index(2, 1.0); // every tick of the wait
    }
    {
        let live = desk.mixer.as_ref().unwrap().lock().unwrap();
        assert_eq!(live.voices.len(), 1, "fifty asks of a standing row are one voice");
        let voice = &live.voices[0];
        assert!(voice.standing, "the song stands for the wait");
        assert_eq!(
            (voice.name.as_str(), voice.loop_at),
            ("metal.wav", 0),
            "`smp_loop 0` — round again from its first frame"
        );
    }
    // Put away: the song goes with the radio, the tune comes back.
    let name = desk.name_of(2).expect("the row answers to its name").to_string();
    desk.stand_off(&name);
    let away = desk.mixer.as_ref().unwrap().lock().unwrap().voices.is_empty();
    assert!(away, "one word, one voice, one way out");
    desk.play_music();
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(live.voices.len(), 1, "the level's tune plays again");
    assert!(live.voices[0].standing && live.voices[0].name == "zaria.mod");
}

/// The tune is started with the level and hushed and restored by
/// one key: asking again is one tune, and a level with no module
/// has nothing to hush.
#[test]
fn the_tune_starts_with_the_level_and_the_key_hushes_it() {
    let mut desk = stage(&[]);
    assert!(!desk.has_music(), "this level named no module");
    desk.play_music();
    desk.stop_music();
    assert!(desk.mixer.as_ref().unwrap().lock().unwrap().voices.is_empty());
    desk.music = Some(Arc::new(Music {
        name: "zaria.mod".to_string(),
        data: Arc::from(vec![0.25f32; 8]),
        channels: 2,
        loop_at: 2,
    }));
    assert!(desk.has_music());
    for _ in 0..3 {
        desk.play_music();
    }
    let live = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(live.voices.len(), 1, "asking three times is one tune");
    assert!(live.voices[0].standing && live.voices[0].loop_at == 2, "and it loops at its seam");
    drop(live);
    desk.play_music();
    assert_eq!(desk.mixer.as_ref().unwrap().lock().unwrap().voices.len(), 1);
    desk.stop_music();
    desk.stop_music();
    let empty = desk.mixer.as_ref().unwrap().lock().unwrap().voices.is_empty();
    assert!(empty, "twice hushes it once");
}

/// A spent life OWNS the speakers (the user, 2026-11-30: the
/// deflation "should mute all other and play own"). Its tune takes
/// the level's tune and the world's standing water off the mix, and
/// while it runs every other ask is silence — the level keeps
/// stating its states, because it does not know a cut is running,
/// and the answer to a statement that is not the owner's is silence,
/// not an error. Taking the tune away hands the speakers back and
/// the level is heard again the moment it states itself.
#[test]
fn a_lost_life_owns_the_speakers() {
    let mut desk = stage(&["wodospad.wav"]);
    desk.music = Some(Arc::new(Music {
        name: "zaria.mod".to_string(),
        data: Arc::from(vec![0.25f32; 8]),
        channels: 2,
        loop_at: 2,
    }));
    desk.death = Some(Arc::new(Music {
        name: "death.mod".to_string(),
        data: Arc::from(vec![0.5f32; 8]),
        channels: 2,
        loop_at: 0,
    }));
    desk.play_music();
    desk.stand("wodospad.wav", 1.0);
    let level = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(level.voices.len(), 2, "the level and its water, as usual");
    drop(level);
    desk.play_death_music();
    let alone = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(alone.voices.len(), 1, "the deflation plays alone");
    assert_eq!(alone.voices[0].name, "death.mod");
    drop(alone);
    for _ in 0..3 {
        desk.play_music();
        desk.stand("wodospad.wav", 1.0);
        desk.play("wodospad.wav");
    }
    let still = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(still.voices.len(), 1, "and the level's asks change nothing");
    drop(still);
    desk.stop_death_music();
    assert!(desk.mixer.as_ref().unwrap().lock().unwrap().voices.is_empty(), "the cut's tune goes");
    desk.play_music();
    desk.stand("wodospad.wav", 1.0);
    let back = desk.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(back.voices.len(), 2, "the level is heard again");
    drop(back);
    // A bundle with no such tune — `--mute`, or a cook before this
    // one — leaves the level exactly as it was, cut and all.
    let quiet = stage(&["wodospad.wav"]);
    quiet.stand("wodospad.wav", 1.0);
    quiet.play_death_music();
    quiet.stop_death_music();
    let untouched = quiet.mixer.as_ref().unwrap().lock().unwrap();
    assert_eq!(untouched.voices.len(), 1, "the water was never touched");
}

/// The smallest module this engine's own reader accepts — one
/// position, one empty pattern, no samples — loaded through
/// `load_music`: it renders to the full silent pass at the device
/// rate, and unreadable bytes are a warning, never a broken level.
#[test]
fn a_tune_is_rendered_at_load_and_a_broken_one_is_only_a_warning() {
    let dir = std::env::temp_dir().join("leo-sound-music-test");
    std::fs::create_dir_all(&dir).unwrap();
    // The repacks' own header layout, exactly as `ll_format` reads it.
    let mut bytes = vec![0u8; 1084 + 1024];
    bytes[950] = 1;
    bytes[952] = 0;
    bytes[1080..1084].copy_from_slice(b"M.K.");
    std::fs::write(dir.join("t.mod"), &bytes).unwrap();
    let track = MusicTrack { name: "t.mod".into(), file: "t.mod".into() };
    let music = load_music(&dir, Some(&track), modmusic::RATE).expect("it renders");
    // One position of 64 silent rows at default speed and tempo:
    // every frame of the pass, at the device's own rate.
    assert_eq!(music.data.len(), 64 * 6 * 882 * 2, "the whole pass, stereo, at the device rate");
    assert!(music.data.iter().all(|sample| *sample == 0.0), "an empty song is silence, not noise");
    assert_eq!(music.loop_at, 0, "and its loop is the whole pass");
    assert!(load_music(&dir, None, modmusic::RATE).is_none(), "a level with no music has none");
    let gone = MusicTrack { name: "x".into(), file: "gone.mod".into() };
    assert!(load_music(&dir, Some(&gone), modmusic::RATE).is_none(), "unreadable bytes");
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
/// A state's row list of `n` rows of 400 ms (exactly 5 ticks each),
/// arming `atc` and writing `loops` — the shapes the lion's own
/// attack states write, without their art.
/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}
