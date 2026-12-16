//! The boot chain's ask, with no device in sight: a film's voice
//! stands on the mixer while its screen does and is gone when
//! the screen comes down.

use super::*;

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
