//! The device side of the mixer: the asked rate, one read per
//! callback, the two bars, silence when a voice ends inside a
//! callback, channels and scales, the launch master and voice
//! bound, and the pan a stereo voice keeps.

use super::*;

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
