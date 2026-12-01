//! `.IS` cutscene decoding against the REAL shipped files. The numbers
//! here are this repository's own pins; they were read out of an
//! are this repository's own pins; they were read out of an
//! independent decoder of the same format — a python twin of the live
//! codec, traced from the game's own routine, kept outside this
//! repository — and they are what that decoder printed: a running
//! FNV-1a-64 (that decoder's seed and prime) over every presented
//! frame's indexed pixels and its palette, plus the presentation count,
//! audio length, total hold and derived channels. If any number moves,
//! a decode of a shipped cutscene changed.

mod common;

use common::{carried, input};

const DATA: u64 = 1_469_598_103_934_665_603;

fn fnv(bs: &[u8], h: u64) -> u64 {
    let mut h = h;
    for x in bs {
        h ^= u64::from(*x);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// One file's whole contract: hash over all presentations, their count,
/// band-decodes, concatenated audio, total holds, derived channels.
fn walk(path: &std::path::Path) -> (u64, usize, usize, usize, u64, usize) {
    let bytes = std::fs::read(path).unwrap().leak();
    let s = ll_format::is::Stream::parse(bytes).unwrap();
    let m = s.decode().unwrap();
    let mut h = DATA;
    for p in &m.frames {
        h = fnv(&p.indexed, h);
        h = fnv(&p.rgb, h);
    }
    let holds: u64 = m.frames.iter().map(|p| u64::from(p.hold)).sum();
    (h, m.frames.len(), m.decoded, m.audio.len(), holds, m.channels)
}

#[test]
fn the_rights_notice_decodes_frame_for_frame() {
    // 640x480, linear. No audio at all — every chunk is held by its
    // repeat count alone: the clock exists with or without PCM.
    let Some(p) = input("data/PRAWA.IS", "LEO/PRAWA.IS") else { return };
    let (h, pres, dec, audio, holds, ch) = walk(&p);
    assert_eq!((pres, dec, audio, holds as usize, ch), (220, 142, 0, 605, 1));
    assert_eq!(h, 0x4b64_c41e_c7cd_61ea);
}

#[test]
fn the_logo_movie_decodes_frame_for_frame() {
    // 640x480, stereo — and the one file here where chunks outnumber
    // frames (171 held presentations, 125 band-decodes: the original
    // holds some frames across chunks that carry only audio).
    let Some(p) = input("data/LOGO.IS", "LEO/LOGO.IS") else { return };
    let (h, pres, dec, audio, holds, ch) = walk(&p);
    assert_eq!((pres, dec, audio, holds as usize, ch), (171, 125, 703_080, 564, 2));
    assert_eq!(h, 0x3c0d_738f_11bf_8a33);
    assert_eq!(audio, holds as usize * 1260 - 7_560, "stereo blocks, minus a film's tail");
}

/// A chapter film, from the copy this repository carries: the cooked
/// bundle carries its films VERBATIM (docs/asset-pipeline.md's
/// "verbatim or baked" law), so the bytes pinned here are the
/// original's — `docs/provenance.md` names which one, by SHA-256. A
/// format test reading a bundle is reading the same bytes by the shorter
/// path, and it never depends on a second checkout.
fn carried_film(stem: &str) -> std::path::PathBuf {
    carried(&format!("assets_cooked/zaria-01/films/{stem}.is"))
}

#[test]
fn zaria1_the_chapter_film_decodes_frame_for_frame() {
    // The film of ZARIA's first chapter — the one named by the chapter
    // descriptor itself. 320x200 Mode X: the planar path, mono, and
    // every one of its 243 chunks decodes exactly the frame it shows.
    let (h, pres, dec, audio, holds, ch) = walk(&carried_film("zaria1"));
    assert_eq!((pres, dec, audio, holds as usize, ch), (243, 243, 1_219_680, 1_944, 1));
    assert_eq!(h, 0x7bc5_bdc4_a75a_2094);
    // The clock IS the audio: 1 944 blocks of 1/70 s hold 27.77 s, and
    // 1 219 680 bytes of s16 at 22 050 Hz run 27.66 s — a cutscene
    // ends when its audio does, and this is that arithmetic.
    assert_eq!(audio, 609_840 * 2, "609 840 mono samples");
}

#[test]
fn koniec_the_ending_decodes_frame_for_frame() {
    // The game's end film: 639 presentations, stereo, a fourth of a
    // megabyte per chunk of video — the largest file the codec walks.
    let (h, pres, dec, audio, holds, ch) = walk(&carried_film("koniec"));
    assert_eq!((pres, dec, audio, holds as usize, ch), (639, 568, 4_617_900, 3_670, 2));
    assert_eq!(h, 0xffa2_6ba0_ff89_d62f);
}
