//! LongSoft iNFOSTREAM `.IS` cutscene codec (v2.01) — the original's FMV
//! format: the attract intro (`INTRO_P.IS`), the boot chain (`LOGO.IS`,
//! `PRAWA.IS`), the chapter title films (`ZARIA1.IS` shares its name with
//! the `ZARIA1.DES` descriptor, which is the original's own naming: a
//! chapter's film is named after the chapter) and the endings.
//!
//! The file is a header and a chain of `LLRS`-framed chunks; each chunk
//! payload is a slice of ONE opcode stream, and frames, palette changes
//! and audio interleave inside it. The semantics here are the ones the
//! shipped codec was traced to run — the grammar below is the whole
//! format, and `tests/is.rs` pins a decode of every real file this repo
//! carries, frame-for-frame.
//!
//! # Header
//!
//! At 0x59 a `u16` width, 0x5B `u16` height, 0x5D one byte the original
//! labelled `fps` but which its DMA code uses as the INITIAL repeat
//! count (see the clock below). At 0x5F the chunk chain: each chunk is
//! `u32 kind, u32 total length (>= 7, counted from this header), u16
//! tail`, then `length - 7` bytes of payload. The walk stops at the first
//! header that does not fit — that is where every shipped file ends.
//!
//! # Frame grammar
//!
//! A full frame is `height/4` bands, decoded back to back. A band's
//! opcode stream is a budget of `width` pixels; every opcode spends its
//! length from the budget (except end-of-band), and the band ends when
//! the budget reaches zero. Four write cursors, one per SEGMENT, move
//! through the frame buffer: in a 640×480 file the buffer is linear and
//! the four segments are four consecutive rows of the band; in a
//! 320×200 Mode X file the buffer is planar (plane p at offset
//! `p·w·h/4`) and the cursors persist across bands — a frame row is
//! `4·plane_row + plane`, exactly the Mode X VGA layout.
//!
//! Opcodes: one byte `B`; `length = B & 7`, and when `B & 0x40` a second
//! byte extends it (`length = (length << 8) | next`). The mode is
//! `B & 0xB8`:
//!
//! - `0x00 SOLID`: one more byte, a value; fill `length` px in every
//!   segment.
//! - `0x08 LUT1`: a 2-byte table; `ceil(length/2)` data bytes; each bit
//!   of a data byte writes one pixel per segment, indexed BY the bit
//!   (set bit → table byte 1): high nibble bits drive segments 0..3,
//!   low nibble bits a second pixel column.
//! - `0x10 LUT2`: a 4-byte table; `length` data bytes; the 2-bit fields
//!   of each byte address the four segments.
//! - `0x18 LUT4`: a 16-byte table; `length` byte PAIRS; the four
//!   nibbles of each pair address the four segments, one pixel each
//!   (the budget still spends `length`, counting pairs — the
//!   original's arithmetic, kept exactly).
//! - `0x20 RAW`: literal, `4 × length` bytes, segment 0 first.
//! - `0x90 SKIP`: move the cursors +length, spending the budget.
//! - `0x88 EOB`: end the band early; the frame's band counter advances
//!   by `length` (min 1), and in a Mode X file the four cursors advance
//!   by `length × width` — skipping whole plane rows.
//! - any other mode: nothing, but the budget is still spent.
//!
//! # Control opcodes (same mode field), polled BETWEEN frames
//!
//! - `0xB0 ESC`: a `u32` follows; those bytes are the movie's audio —
//!   raw 16-bit signed little-endian PCM at 22 050 Hz — and the stream
//!   resumes after them.
//! - `0x98 RPT8` / `0xA8 RPT16`: reload the DMA repeat count (below).
//! - `0xA0 PAL`: a 768-byte VGA palette inline, 6-bit DAC triples;
//!   8-bit values are `v << 2` (verified against captured screen output).
//! - `0xB8 END`: the stream is over; a short tail of bytes follows and
//!   is not opcodes.
//!
//! # The clock: video walks at the audio's pace
//!
//! There is no fps in the file. The original fed audio to the Sound
//! Blaster in DMA blocks of exactly 315 samples (630 bytes mono, 1260
//! stereo) — 1/70 of a second — and its DMA interrupt counted the repeat
//! down, fetching the NEXT chunk when it reached zero; RPT8/RPT16 reload
//! it, and the header byte 0x5D is its initial value. So every chunk is
//! one frame on screen for its repeat count of 1/70-second blocks, and
//! every payload's audio region is exactly that many blocks: the pairing
//! `region bytes = repeat × 630` (mono) or `× 1260` (stereo) holds
//! chunk-for-chunk across the shipped files. A decode therefore reports
//! one [`Presentation`] per chunk — the frame the player shows — with
//! its hold in those 1/70 units, and the concatenated audio; the
//! channels follow from the totals (an audio byte count beyond
//! `holds × 630` can only be stereo). This is why nothing here guesses
//! a frame rate: [`is`]’s output IS the original's timing.

use crate::{FormatError, Result};

const HDR_W: usize = 0x59;
const HDR_H: usize = 0x5B;
const HDR_REPEAT: usize = 0x5D;
const CHUNKS: usize = 0x5F;

// Frame opcodes (`B & 0xB8` field).
const OP_SOLID: u8 = 0x00;
const OP_LUT1: u8 = 0x08;
const OP_LUT2: u8 = 0x10;
const OP_LUT4: u8 = 0x18;
const OP_RAW: u8 = 0x20;
const OP_EOB: u8 = 0x88;
const OP_SKIP: u8 = 0x90;

// Control opcodes.
const OP_RPT8: u8 = 0x98;
const OP_PAL: u8 = 0xA0;
const OP_RPT16: u8 = 0xA8;
const OP_ESC: u8 = 0xB0;
const OP_END: u8 = 0xB8;

/// The PCM inside every `ESC` region, and the only audio a `.IS` has:
/// the DMA clock the video counts on is the sample clock.
pub const AUDIO_RATE: u32 = 22_050;
/// One DMA block: the audio one 1/70-second video tick occupies.
pub const BLOCK_FRAMES: usize = 315;
/// A mono block's bytes; stereo is twice this, and per-file channels are
/// derived from the totals (see [`Movie::channels`]).
pub const BLOCK_BYTES_MONO: usize = 2 * BLOCK_FRAMES;

/// One presented frame of a `.IS`: the frame buffer state after one
/// chunk, in display order, with the palette in force when it was shown
/// and how long the audio clock holds it.
#[derive(Debug, Clone)]
pub struct Presentation {
    /// `width × height` 8-bit palette indices, rows top to bottom (the
    /// Mode X planes of 320×200 files already un-interleaved).
    pub indexed: Vec<u8>,
    /// The palette in 8-bit RGB triples (`v << 2` of the stream's 6-bit
    /// DAC values), as it stands when this frame is presented.
    pub rgb: [u8; 768],
    /// How long this frame holds, in units of 1/70 second — the DMA
    /// repeat count in force for its chunk.
    pub hold: u32,
}

/// A whole decoded cutscene.
#[derive(Debug, Clone)]
pub struct Movie {
    /// One entry per chunk, in play order — the presentation contract of
    /// the original's player, which fetches one chunk per audio block
    /// count. A chunk that decoded no new frame repeats the state its
    /// predecessor left, exactly as the real one keeps the framebuffer.
    pub frames: Vec<Presentation>,
    /// The concatenated `ESC` audio: 16-bit signed little-endian at
    /// [`AUDIO_RATE`], [`Movie::channels`] wide.
    pub audio: Vec<u8>,
    /// 1 or 2, derived: a byte count above `sum(holds) × 630` can only
    /// be stereo (measured across the shipped files: `INTRO_P`, `PRAWA`
    /// and `ZARIA1` mono; `LOGO` and `KONIEC` stereo).
    pub channels: usize,
    /// Band-driver frame decodes — ≥ `frames.len()` when a chunk payload
    /// holds several frames or a chunk holds none. Reported, not used:
    /// the presentation list is the playable contract.
    pub decoded: usize,
}

/// A parsed `.IS`: the header and the chunk table, not yet decoded.
#[derive(Debug, Clone)]
pub struct Stream<'a> {
    bytes: &'a [u8],
    pub width: usize,
    pub height: usize,
    /// The header's initial DMA repeat count (the byte the format
    /// labelled `fps`; see the module docs).
    pub initial_repeat: u32,
    /// A 320-wide file is the planar Mode X layout; otherwise linear.
    modex: bool,
    chunks: Vec<(usize, usize)>,
}

impl<'a> Stream<'a> {
    /// Index the header and the chunk chain. Every shipped `.IS` parses;
    /// the walk stops where the original's would, at a chunk header that
    /// does not fit inside the bytes.
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < CHUNKS {
            return Err(FormatError::Truncated { want: CHUNKS, at: 0, have: bytes.len() });
        }
        let width = u16::from_le_bytes([bytes[HDR_W], bytes[HDR_W + 1]]) as usize;
        let height = u16::from_le_bytes([bytes[HDR_H], bytes[HDR_H + 1]]) as usize;
        if width == 0 || height == 0 || !height.is_multiple_of(4) {
            return Err(FormatError::Malformed {
                what: "IS dimensions",
                at: HDR_W,
                reason: format!("{width}x{height}"),
            });
        }
        let initial_repeat = u32::from(bytes[HDR_REPEAT]);
        let mut chunks = Vec::new();
        let mut p = CHUNKS;
        while p + 7 <= bytes.len() {
            // u8 kind, u32 total length (from this header), u16 tail.
            let len = u32::from_le_bytes([
                bytes[p + 1],
                bytes[p + 2],
                bytes[p + 3],
                bytes[p + 4],
            ]) as usize;
            if len < 7 || p + len > bytes.len() {
                break;
            }
            chunks.push((p + 7, len - 7));
            p += len;
        }
        Ok(Self { bytes, width, height, initial_repeat, modex: width == 320, chunks })
    }

    /// Decode the whole stream: every chunk walked in play order against
    /// one persistent frame buffer and palette, exactly as the original's
    /// player fed them one at a time.
    pub fn decode(&self) -> Result<Movie> {
        let n = self.width * self.height;
        let mut d = Decoder {
            bytes: self.bytes,
            fb: vec![0u8; n],
            width: self.width,
            height: self.height,
            modex: self.modex,
        };
        let mut frames = Vec::with_capacity(self.chunks.len());
        let mut audio = Vec::new();
        let mut repeat = self.initial_repeat;
        let mut pal = [0u8; 768];
        let mut decoded = 0usize;
        for &(ps, pl) in &self.chunks {
            let mut pos = ps;
            let stop = ps + pl;
            while pos < stop {
                let b = *d.byte(pos)?;
                match b & 0xB8 {
                    OP_ESC => {
                        let len = u32::from_le_bytes([
                            *d.byte(pos + 1)?,
                            *d.byte(pos + 2)?,
                            *d.byte(pos + 3)?,
                            *d.byte(pos + 4)?,
                        ]) as usize;
                        let at = pos + 5;
                        if at + len > self.bytes.len() {
                            return Err(FormatError::Truncated {
                                want: len,
                                at,
                                have: self.bytes.len() - at,
                            });
                        }
                        audio.extend_from_slice(&self.bytes[at..at + len]);
                        pos = at + len;
                    }
                    OP_END => break,
                    OP_RPT8 => {
                        repeat = u32::from(*d.byte(pos + 1)?);
                        pos += 2;
                    }
                    OP_RPT16 => {
                        let r = u16::from_le_bytes([*d.byte(pos + 1)?, *d.byte(pos + 2)?]);
                        repeat = u32::from(r);
                        pos += 3;
                    }
                    OP_PAL => {
                        let at = pos + 1;
                        if at + 768 > self.bytes.len() {
                            return Err(FormatError::Truncated {
                                want: 768,
                                at,
                                have: self.bytes.len() - at,
                            });
                        }
                        pal.copy_from_slice(&self.bytes[at..at + 768]);
                        pos += 769;
                    }
                    _ => {
                        pos = d.frame(pos)?;
                        decoded += 1;
                    }
                }
            }
            let mut rgb = [0u8; 768];
            for (o, v) in rgb.iter_mut().zip(pal.iter()) {
                *o = *v << 2;
            }
            let indexed = if self.modex { d.uninterleave(&d.fb) } else { d.fb.clone() };
            frames.push(Presentation { indexed, rgb, hold: repeat });
        }
        let holds: u64 = frames.iter().map(|p| u64::from(p.hold)).sum();
        let mono_limit = holds.saturating_mul(u64::try_from(BLOCK_BYTES_MONO).unwrap_or(u64::MAX));
        let stereo = u64::try_from(audio.len()).unwrap_or(u64::MAX) > mono_limit;
        let channels = usize::from(stereo) + 1;
        Ok(Movie { frames, audio, channels, decoded })
    }
}

/// The walk: frame bands over one persistent framebuffer.
struct Decoder<'a> {
    bytes: &'a [u8],
    fb: Vec<u8>,
    width: usize,
    height: usize,
    modex: bool,
}

impl<'a> Decoder<'a> {
    fn byte(&self, at: usize) -> Result<&u8> {
        self.bytes.get(at).ok_or(FormatError::Truncated {
            want: 1,
            at,
            have: self.bytes.len(),
        })
    }

    /// The band's four segment start offsets in the framebuffer.
    fn seg_bases(&self, band: usize) -> [usize; 4] {
        if self.modex {
            let q = self.width * self.height / 4;
            [0, 1, 2, 3].map(|i| i * q + band * self.width)
        } else {
            [0, 1, 2, 3].map(|i| (band * 4 + i) * self.width)
        }
    }

    /// Write `src` (or a repeated byte) into the segment at `at`.
    /// A band that overruns the frame buffer is real in the shipped
    /// files (`LOGO.IS` runs one byte past the end); the reference
    /// decoder's slice writes accept it into scratch it never shows, so
    /// here the over-run pixels are dropped and the cursors move on —
    /// the frame stays the frame.
    fn put(&mut self, at: usize, src: &[u8], fill: Option<u8>, len: usize) -> Result<()> {
        let total = self.fb.len();
        let end = at.saturating_add(len).min(total);
        if at >= end {
            return Ok(());
        }
        let dst = &mut self.fb[at..end];
        match src {
            [] => dst.fill(fill.unwrap_or(0)),
            _ => dst.copy_from_slice(&src[..end - at]),
        }
        Ok(())
    }

    /// Decode one full frame from `pos`; returns the stream position
    /// after it. The grammar and its arithmetic (budgets, cursors,
    /// EOB band skips) follow the module docs exactly, including the
    /// LUT4 budget counting pairs.
    // One frame of the cutscene codec, start to end: the budgets, the
    // cursors and the EOB band skips are the grammar this module's docs
    // record, and the picture they produce is what the golden anchors pin
    // (docs/asset-pipeline.md, "The `.IS` cutscene codec — the format, and
    // its clock"). Split it and the arithmetic is read across pieces.
    #[allow(clippy::too_many_lines)]
    fn frame(&mut self, mut pos: usize) -> Result<usize> {
        // A frame always starts at band 0's segment bases; the 640 path
        // re-bases from the band index every band, the Mode X cursors
        // then persist and advance on their own.
        let mut seg = self.seg_bases(0);
        let mut band = 0usize;
        while band < self.height / 4 {
            if !self.modex {
                seg = self.seg_bases(band);
            }
            let mut budget = self.width as i64;
            let mut eob = 0usize;
            while budget > 0 {
                let b = *self.byte(pos)?;
                pos += 1;
                let mut len = usize::from(b & 7);
                if b & 0x40 != 0 {
                    len = (len << 8) | usize::from(*self.byte(pos)?);
                    pos += 1;
                }
                match b & 0xB8 {
                    OP_SOLID => {
                        let v = *self.byte(pos)?;
                        pos += 1;
                        for s in seg.iter_mut() {
                            self.put(*s, &[], Some(v), len)?;
                            *s += len;
                        }
                    }
                    OP_LUT1 => {
                        let t = [*self.byte(pos)?, *self.byte(pos + 1)?];
                        pos += 2;
                        for _ in 0..len / 2 {
                            let c = *self.byte(pos)?;
                            pos += 1;
                            for (i, s) in seg.iter_mut().enumerate() {
                                let hi = if c & (1 << (7 - i)) != 0 { t[1] } else { t[0] };
                                self.put(*s, &[hi], None, 1)?;
                                *s += 1;
                            }
                            for (i, s) in seg.iter_mut().enumerate() {
                                let lo = if c & (1 << (3 - i)) != 0 { t[1] } else { t[0] };
                                self.put(*s, &[lo], None, 1)?;
                                *s += 1;
                            }
                        }
                        if len % 2 == 1 {
                            let c = *self.byte(pos)?;
                            pos += 1;
                            for (i, s) in seg.iter_mut().enumerate() {
                                let hi = if c & (1 << (7 - i)) != 0 { t[1] } else { t[0] };
                                self.put(*s, &[hi], None, 1)?;
                                *s += 1;
                            }
                        }
                    }
                    OP_LUT2 => {
                        let t = [
                            *self.byte(pos)?,
                            *self.byte(pos + 1)?,
                            *self.byte(pos + 2)?,
                            *self.byte(pos + 3)?,
                        ];
                        pos += 4;
                        for _ in 0..len {
                            let c = *self.byte(pos)?;
                            pos += 1;
                            for (i, s) in seg.iter_mut().enumerate() {
                                self.put(*s, &[t[usize::from((c >> (6 - 2 * i)) & 3)]], None, 1)?;
                                *s += 1;
                            }
                        }
                    }
                    OP_LUT4 => {
                        if pos + 16 > self.bytes.len() {
                            return Err(FormatError::Truncated {
                                want: 16,
                                at: pos,
                                have: self.bytes.len() - pos,
                            });
                        }
                        let t = &self.bytes[pos..pos + 16];
                        pos += 16;
                        for _ in 0..len {
                            let u = *self.byte(pos)?;
                            let v = *self.byte(pos + 1)?;
                            pos += 2;
                            let px = [
                                t[usize::from(u >> 4)],
                                t[usize::from(u & 15)],
                                t[usize::from(v >> 4)],
                                t[usize::from(v & 15)],
                            ];
                            for (i, s) in seg.iter_mut().enumerate() {
                                self.put(*s, &[px[i]], None, 1)?;
                                *s += 1;
                            }
                        }
                    }
                    OP_RAW => {
                        for s in seg.iter_mut() {
                            let src = self.bytes.get(pos..pos + len).ok_or(FormatError::Truncated {
                                want: len,
                                at: pos,
                                have: self.bytes.len().saturating_sub(pos),
                            })?;
                            self.put(*s, src, None, len)?;
                            *s += len;
                            pos += len;
                        }
                    }
                    OP_SKIP => {
                        for s in seg.iter_mut() {
                            *s += len;
                        }
                    }
                    OP_EOB => {
                        eob = len;
                        if self.modex {
                            for s in seg.iter_mut() {
                                *s += len.max(1) * self.width;
                            }
                        }
                        break;
                    }
                    _ => {}
                }
                budget -= i64::try_from(len).unwrap_or(i64::MAX);
            }
            band += if eob == 0 { 1 } else { eob.max(1) };
        }
        Ok(pos)
    }

    /// Mode X planes to display order: plane row r is frame row `4r + p`.
    fn uninterleave(&self, fb: &[u8]) -> Vec<u8> {
        let w = self.width;
        let q = w * self.height / 4;
        let mut out = vec![0u8; fb.len()];
        for p in 0..4 {
            for r in 0..self.height / 4 {
                let src = p * q + r * w;
                out[(4 * r + p) * w..(4 * r + p) * w + w].copy_from_slice(&fb[src..src + w]);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal file: one chunk whose payload is `ops`, for the shapes
    /// these tests need. `w=640 h=8` keeps a band tiny and inspectable.
    fn file(w: u16, h: u16, initial_repeat: u8, ops: &[u8]) -> Vec<u8> {
        let mut b = vec![0u8; CHUNKS + 7 + ops.len()];
        b[HDR_W..HDR_W + 2].copy_from_slice(&w.to_le_bytes());
        b[HDR_H..HDR_H + 2].copy_from_slice(&h.to_le_bytes());
        b[HDR_REPEAT] = initial_repeat;
        let total = u32::try_from(7 + ops.len()).unwrap();
        b[CHUNKS + 1..CHUNKS + 5].copy_from_slice(&total.to_le_bytes());
        b[CHUNKS + 7..].copy_from_slice(ops);
        b
    }

    /// SOLID fills all four segments of every band; EOB ends a band
    /// early and advances the band counter by its length; a 2-byte
    /// length encodes as (low 3 bits << 8) | byte. The clock: the
    /// chunk's hold is the header's initial repeat.
    #[test]
    fn solid_bands_eob_and_the_clock() {
        // SOLID, len 640 = (2 << 8) | 128: paint the whole first band
        // (4 rows) with 3; then EOB len 2 skips the second band.
        let ops = vec![0x40 | 0x02, 128, 3, 0x88 | 2];
        let f = file(640, 8, 5, &ops);
        let s = Stream::parse(&f).unwrap();
        let m = s.decode().unwrap();
        assert_eq!(m.frames.len(), 1);
        assert_eq!(m.frames[0].hold, 5, "the initial repeat is the clock");
        let rows: Vec<Vec<u8>> = m.frames[0].indexed.chunks(640).map(<[u8]>::to_vec).collect();
        assert!(rows[..4].iter().all(|r| r.iter().all(|v| *v == 3)), "band 0 painted, 4 rows");
        assert!(rows[4..].iter().all(|r| r.iter().all(|v| *v == 0)), "the skipped band did not");
    }

    /// LUT1 expansion, including its bit-by-index rule — a set bit
    /// picks the SECOND table byte, and the high nibble's four bits
    /// address the four segments, the low nibble a second column.
    #[test]
    fn lut1_expansion() {
        // LUT1, len 8 = mode 0x08 | 0x40 | (0 << 8) | 8: table [10,
        // 11]; len/2 = 4 data bytes, each 0xF0.
        let mut ops = vec![0x08 | 0x40, 8, 10, 11];
        ops.extend_from_slice(&[0xF0; 4]);
        ops.push(0x88 | 1); // EOB ends the only band early
        let f = file(640, 4, 1, &ops);
        let m = Stream::parse(&f).unwrap().decode().unwrap();
        for seg in 0..4 {
            let at = seg * 640;
            // The bit (7 - seg) picks column 0 of every segment and the
            // bit (3 - seg) picks its column 1 — 0xF0 paints [11, 10].
            assert_eq!(
                &m.frames[0].indexed[at..at + 8],
                &[11, 10, 11, 10, 11, 10, 11, 10],
                "segment {seg}"
            );
        }
    }

    /// The control stream: ESC regions concatenate into the movie's
    /// audio, PAL is the palette from then on (scaled to 8-bit), and
    /// END stops the chunk without reading its tail.
    #[test]
    fn audio_palette_and_end() {
        let mut ops = vec![OP_ESC];
        ops.extend_from_slice(&4u32.to_le_bytes());
        ops.extend_from_slice(&[0x01, 0x02, 0x03, 0x04]);
        ops.push(OP_PAL);
        ops.extend_from_slice(&[6u8; 768]);
        // Paint everything so the palette is observable: SOLID len 640.
        ops.extend_from_slice(&[0x40 | 0x02, 128, 7, OP_END]);
        let f = file(640, 4, 2, &ops);
        let m = Stream::parse(&f).unwrap().decode().unwrap();
        assert_eq!(m.audio, vec![1, 2, 3, 4]);
        assert_eq!(m.frames[0].rgb[0], 6 << 2, "6-bit DAC to 8-bit");
        assert!(m.frames[0].indexed.iter().all(|v| *v == 7));
        assert_eq!(m.channels, 1, "4 bytes over 2 holds is not stereo");
    }
}
