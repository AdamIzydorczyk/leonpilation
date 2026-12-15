//! Playing a cutscene film. The reader (`ll_format::is`) and the bundle
//! carriage (`ll_cook::pipeline::bake_films`) are done elsewhere; this
//! is the half that stands in front of the window.
//!
//! THE CLOCK IS THE FILM'S OWN AUDIO — no frame rate is invented here.
//! A `.IS` presentation holds for whole DMA blocks of 1/70 s (the
//! codec has no fps; see its module docs), so a playing film counts
//! blocks from the instant its audio voice started and shows the
//! presentation that owns the current block. The audio goes through
//! the level's own mixer (`sound::Sound::play_film`), so wall-clock
//! blocks and heard blocks are the same count; the film is over when
//! its blocks are, because a film ends when its audio does.
//!
//! The picture reuses ONE texture (`Renderer::update_rgba`): a film
//! presents hundreds of frames through the same rectangle, and
//! keeping a texture per frame would be hundreds of textures for one
//! movie.

use std::sync::Arc;
use std::time::Instant;

use ll_format::is::{Movie, Presentation};

/// Blocks per second in a film's clock — the DMA block the codec
/// counts its holds in (`ll_format::is`), not an engine fps.
const BLOCKS_PER_SECOND: f64 = 70.0;

/// Clock source driving a [`FilmPlayer`]: real wall time during interactive
/// playback, or an injectable manual clock for deterministic headless tests.
enum FilmClock {
    Wall(Instant),
    Manual(f64),
}

impl FilmClock {
    fn elapsed_secs(&self) -> f64 {
        match self {
            Self::Wall(started) => started.elapsed().as_secs_f64(),
            Self::Manual(secs) => *secs,
        }
    }
}

/// A film in play.
pub struct FilmPlayer {
    pub name: String,
    width: usize,
    height: usize,
    movie: Arc<Movie>,
    /// The block each presentation starts on — the prefix sum of the
    /// holds, which is exactly the codec's presentation contract read
    /// as a clock. A zero hold reads as a one-block hold: a frame
    /// shown for no time at all was still meant to be shown.
    starts: Vec<u64>,
    /// The film's whole length in blocks: past it the film is over.
    blocks: u64,
    index: usize,
    clock: FilmClock,
    /// Reusable RGBA staging buffer filled in-place on frame transitions so
    /// cutscene playback performs zero per-frame heap allocations.
    rgba_buf: Vec<u8>,
}

impl FilmPlayer {
    pub fn new(name: &str, width: usize, height: usize, movie: Arc<Movie>) -> Self {
        Self::with_clock(name, width, height, movie, FilmClock::Wall(Instant::now()))
    }

    /// Build a film player driven by an explicit manual clock (starting at 0 s)
    /// for deterministic headless playback tests.
    #[allow(dead_code)]
    pub fn with_manual_clock(name: &str, width: usize, height: usize, movie: Arc<Movie>) -> Self {
        Self::with_clock(name, width, height, movie, FilmClock::Manual(0.0))
    }

    fn with_clock(name: &str, width: usize, height: usize, movie: Arc<Movie>, clock: FilmClock) -> Self {
        let mut starts = Vec::with_capacity(movie.frames.len());
        let mut at = 0u64;
        for frame in &movie.frames {
            starts.push(at);
            at += u64::from(frame.hold.max(1));
        }
        Self {
            name: name.to_owned(),
            width,
            height,
            movie,
            starts,
            blocks: at,
            index: 0,
            clock,
            rgba_buf: Vec::with_capacity(width.saturating_mul(height).saturating_mul(4)),
        }
    }

    /// Advance a manual-clock player by `dt` seconds. No-op for wall-clock players.
    #[allow(dead_code)]
    pub fn advance_secs(&mut self, dt: f64) {
        if let FilmClock::Manual(secs) = &mut self.clock {
            *secs = (*secs + dt).max(0.0);
        }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Which presentation belongs to a block: the last one that started
    /// at or before it. Pure on purpose — the whole law of the film's
    /// clock, testable without a wall clock.
    pub fn presentation_at(&self, block: u64) -> usize {
        match self.starts.partition_point(|&start| start <= block) {
            0 => 0,
            n => n - 1,
        }
    }

    pub fn finished(&self) -> bool {
        self.elapsed_blocks() >= self.blocks
    }

    /// How long the player has had it in view, in seconds. The window
    /// guard asks whether a film has been SEEN at all before a key
    /// may end it.
    pub fn held_secs(&self) -> f64 {
        self.clock.elapsed_secs()
    }

    fn elapsed_blocks(&self) -> u64 {
        (self.clock.elapsed_secs() * BLOCKS_PER_SECOND) as u64
    }

    /// The next frame's pixels, ready for `update_rgba`, and `None`
    /// while the frame already up keeps holding.
    pub fn next_rgba(&mut self) -> Option<&[u8]> {
        let target = self.presentation_at(self.elapsed_blocks());
        if target == self.index {
            return None;
        }
        let frame = self.movie.frames.get(target)?;
        self.index = target;
        write_rgba_into(frame, &mut self.rgba_buf);
        Some(&self.rgba_buf)
    }

    /// The pixels to start on — the first presentation, before the
    /// first `next_rgba` could ever report a change.
    pub fn first_rgba(&mut self) -> Option<&[u8]> {
        let frame = self.movie.frames.first()?;
        write_rgba_into(frame, &mut self.rgba_buf);
        Some(&self.rgba_buf)
    }
}

/// Write a presentation's palette-expanded RGBA bytes into a caller-owned
/// scratch buffer, reusing its capacity across frames.
pub fn write_rgba_into(presentation: &Presentation, out: &mut Vec<u8>) {
    out.clear();
    out.reserve(presentation.indexed.len() * 4);
    for &palette_index in &presentation.indexed {
        let colour = usize::from(palette_index) * 3;
        out.extend_from_slice(&[
            presentation.rgb[colour],
            presentation.rgb[colour + 1],
            presentation.rgb[colour + 2],
            255,
        ]);
    }
}

/// A presentation's pixels: its palette indices through the palette in
/// force when the codec showed it (the decoder carries that palette
/// per frame precisely so a player never has to track it).
pub fn rgba(presentation: &Presentation) -> Vec<u8> {
    let mut out = Vec::with_capacity(presentation.indexed.len() * 4);
    write_rgba_into(presentation, &mut out);
    out
}

/// Where a film of `film_width`×`film_height` lands in a
/// `window_width`×`window_height` window: as large as fits, centred,
/// the band beside it left to the frame's own background. The film
/// keeps the shape the codec decoded — no stretch the original never
/// showed.
#[must_use]
pub fn fit(film_width: f32, film_height: f32, window_width: f32, window_height: f32) -> [f32; 4] {
    let scale = (window_width / film_width).min(window_height / film_height);
    let (band_width, band_height) = (film_width * scale, film_height * scale);
    [(window_width - band_width) / 2.0, (window_height - band_height) / 2.0, band_width, band_height]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(holds: &[u32]) -> Vec<Presentation> {
        holds.iter().map(|&hold| Presentation { indexed: vec![0, 1], rgb: [0; 768], hold }).collect()
    }

    fn player(holds: &[u32]) -> FilmPlayer {
        let movie = Arc::new(Movie { frames: frames(holds), audio: Vec::new(), channels: 1, decoded: holds.len() });
        FilmPlayer::with_manual_clock("test", 2, 1, movie)
    }

    /// The clock law: a presentation owns exactly its holds of blocks,
    /// in order; the block past the last hold belongs to no frame —
    /// the film is over.
    #[test]
    fn a_presentation_owns_its_holds_of_blocks() {
        // holds 3,1,2 → blocks [0..3), [3..4), [4..6)
        let player = player(&[3, 1, 2]);
        assert_eq!(player.blocks, 6);
        for block in 0..3 {
            assert_eq!(player.presentation_at(block), 0, "block {block} is frame 0's");
        }
        assert_eq!(player.presentation_at(3), 1);
        for block in 4..6 {
            assert_eq!(player.presentation_at(block), 2, "block {block} is frame 2's");
        }
    }

    /// A zero hold still shows its frame for one block: the decode is
    /// the presentation contract, and a frame no block owned would be
    /// a frame silently dropped.
    #[test]
    fn a_zero_hold_still_shows_its_frame() {
        let player = player(&[2, 0, 2]);
        assert_eq!(player.presentation_at(2), 1, "the zero-hold frame is shown");
        assert_eq!(player.presentation_at(3), 2);
    }

    /// A presentation's pixels are its indices through its own palette:
    /// the frame shows what the codec saw when it showed it.
    #[test]
    fn the_pixels_are_the_indices_through_the_palette_in_force() {
        let mut frame = Presentation { indexed: vec![1, 0], rgb: [0; 768], hold: 1 };
        frame.rgb[0..3].copy_from_slice(&[10, 20, 30]);
        frame.rgb[3..6].copy_from_slice(&[1, 2, 3]);
        assert_eq!(rgba(&frame), vec![1, 2, 3, 255, 10, 20, 30, 255], "index 1 first, then 0, each opaque");
    }

    /// The fit: as large as fits, centred, shape kept. 320×200 into a
    /// 1280×720 window fills the height and bands the sides; a window
    /// of the film's own size leaves it exactly where it is.
    #[test]
    fn the_film_fills_the_window_it_fits_without_losing_its_shape() {
        let check = |got: [f32; 4], want: [f32; 4]| {
            for (got_edge, wanted_edge) in got.iter().zip(want) {
                assert!((got_edge - wanted_edge).abs() < 1e-3, "{got:?} != {want:?}");
            }
        };
        check(fit(320.0, 200.0, 1280.0, 720.0), [64.0, 0.0, 1152.0, 720.0]);
        check(fit(640.0, 480.0, 800.0, 600.0), [0.0, 0.0, 800.0, 600.0]);
        check(fit(320.0, 200.0, 320.0, 200.0), [0.0, 0.0, 320.0, 200.0]);
    }
}
