#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Scratch tool (not part of the harness): write the frames of a cooked
//! `.IS` film as PNGs and print its own playback clock, so a recording of
//! the 1996 build can be compared against the file the bundle carries.
//!
//! `cargo run -q -p ll_cook --example film_frames -- <film.is> <out-dir> [every-nth]`
use image::RgbaImage;
use ll_format::is::Stream;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let (path, out) = (args.get(1).expect("film.is"), args.get(2).expect("out dir"));
    let every: usize = args.get(3).map(|s| s.parse()).unwrap_or(Ok(1))?.max(1);
    std::fs::create_dir_all(out)?;
    let bytes = std::fs::read(path)?;
    let stream = Stream::parse(&bytes)?;
    let movie = stream.decode()?;
    let mut at = 0.0_f64;
    let mut written = 0usize;
    for (i, frame) in movie.frames.iter().enumerate() {
        let seconds = at;
        at += f64::from(frame.hold) / 70.0;
        if i % every != 0 {
            continue;
        }
        let mut img = RgbaImage::new(stream.width as u32, stream.height as u32);
        for (x, y, px) in img.enumerate_pixels_mut() {
            let index = usize::from(frame.indexed[y as usize * stream.width + x as usize]) * 3;
            *px = image::Rgba([frame.rgb[index], frame.rgb[index + 1], frame.rgb[index + 2], 255]);
        }
        img.save(format!("{out}/f{i:04}.png"))?;
        println!("frame {i} at {seconds:.2}..{at:.2} s (hold {})", frame.hold);
        written += 1;
    }
    println!(
        "{path}: {}x{} — {} presentations, {written} written, {at:.2} s of its own clock, {} decoded, audio {} bytes",
        stream.width,
        stream.height,
        movie.frames.len(),
        movie.decoded,
        movie.audio.len()
    );
    Ok(())
}
