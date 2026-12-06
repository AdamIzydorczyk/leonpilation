// What sound the GAME's own boot movies carry, pinned 2026-12-02 —
// the day the owner said "logo and intro are not silent be construction"
// and this repository checked its own copy of the shipped cutscene
// reader against the shipped game's. The sound is INSIDE the `.IS`
// files (`ll_format::is`: the `ESC` regions are their PCM), so these
// numbers are the files' own, and the boot chain plays them
// (`sound::Sound::open_screen`). A run without the raw containers says
// so and passes (docs/testing-and-harness.md §Input roots).
use ll_format::is;

#[test]
fn the_boot_movies_carry_their_own_sound() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (name, bytes_of_audio, channels) in [
        // ~8 s of stereo at 22 050 Hz; ~192.7 s of mono. `PRAWA` —
        // the licence screen — carries none: its silence is the
        // record's, not an engine's.
        ("LOGO.IS", 703_080usize, 2usize),
        ("PRAWA.IS", 0, 1),
        ("INTRO_P.IS", 8_497_810, 1),
    ] {
        let Ok(data) = std::fs::read(root.join("data").join(name)) else {
            eprintln!(
                "skip: {name} is not here, and the boot sound lives inside the films' own files \
                 (docs/testing-and-harness.md §Input roots)"
            );
            return;
        };
        let movie = is::Stream::parse(&data)
            .and_then(|stream| stream.decode())
            .expect("{name} is one of the shipped boot files: it decodes");
        assert_eq!(
            (movie.audio.len(), movie.channels),
            (bytes_of_audio, channels),
            "{name} carries exactly the sound its own file holds"
        );
    }
}
