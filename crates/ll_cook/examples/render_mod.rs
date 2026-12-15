#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Debug tool: audition a tune the SHIPPED game names but no level does.
//!
//! The `SOUND` container carries 22 modules: 11 are the tunes each level's
//! own `.DES` names with `muzyka=`, and 11 are named by NOTHING in the
//! level data — `DEATD.MOD`, the per-chapter `…DEAD…`/`…DEA…` end tunes,
//! `MAPKA.MOD` (the map), `LOOSER.MOD` (the loser screen). Those belong to
//! the engine, so the cooked bundle has no reason to carry them and the
//! game cannot be run with them. This tool reads one straight out of the
//! container and renders it with this project's own module player
//! (`ll_format::modmusic`, checked bit-for-bit against the shipped game's),
//! so a tune can be HEARD before it is decided anything about it.
//!
//! usage: render_mod <SOUND container> <RECORD> [out.wav]

use ll_format::llrs::Container;
use ll_format::modmusic;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: render_mod <SOUND> <RECORD> [out.wav]");
    let record = args.next().expect("record name, e.g. DEATD.MOD");
    let out = args.next().unwrap_or_else(|| "/tmp/opencode/tune.wav".to_string());
    let bytes = std::fs::read(&path).unwrap();
    let container = Container::parse(&bytes).unwrap();
    let slot = container.find(&record).unwrap_or_else(|| panic!("{record} is not in {}", path));
    let raw = container.payload(slot).unwrap();
    let module = modmusic::Module::parse(raw).unwrap_or_else(|cause| panic!("{record}: {cause}"));
    let song = modmusic::render(&module);
    let frames = song.samples.len() / 2;
    println!(
        "{record}: {} channels, {} pattern slots, {} frames at {} Hz = {:.1} s of music, \
         restart at frame {}",
        module.channels,
        module.patterns,
        frames,
        modmusic::RATE,
        frames as f64 / modmusic::RATE as f64,
        song.loop_frame
    );
    let mut wav = wav_header(frames, modmusic::RATE);
    for sample in &song.samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(&out, wav).unwrap();
    println!("wrote {out}");
}

/// A 16-bit stereo WAV header for `frames` frames at `rate`.
fn wav_header(frames: usize, rate: u32) -> Vec<u8> {
    let data = frames * 4;
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&(1u16).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data as u32).to_le_bytes());
    out
}
