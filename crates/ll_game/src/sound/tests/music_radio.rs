//! The level's own music: a music voice looping at its seam, the
//! radio song standing while the tune stands down for it, the key
//! that hushes it, a lost life owning the speakers, and a tune
//! rendered at load with a broken one only a warning.

use super::*;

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
