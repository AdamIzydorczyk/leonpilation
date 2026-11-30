//! RIFF/WAVE payloads — the sound the original ships.
//!
//! Every `*.WAV` slot of the `SOUND` llrs container holds a plain
//! RIFF/WAVE file, stored verbatim in the slot's bytes: 269 of that
//! archive's 291 records, the other 22 being `*.MOD` tracker modules.
//!
//! Grammar, read across all 269 shipped payloads:
//!
//! ```text
//! 0x00  "RIFF" u32 riff_size "WAVE"
//! then chunks:  fourcc u32 len <len bytes> [pad byte when len is odd]
//!   "fmt " 16 bytes: u16 format, u16 channels, u32 rate,
//!                    u32 byte_rate, u16 block_align, u16 bits
//!   "data" the samples, interleaved by channel
//! ```
//!
//! What the shipped files actually are: PCM (`format = 1`) MONO in all
//! 269 — 8-bit in 262 of them, 16-bit in 7 — recorded at 16 000 Hz
//! (114), 16 726 Hz (61), 11 025 Hz (56), 22 050 Hz (25), 11 111 Hz
//! (5), 8 000/8 363 Hz (3 each), 6 000 Hz (1), and exactly ONE file at
//! 16 400 Hz. That last number is what every level's sound list asks to
//! play at: the bank was recorded to match the list. And 8-bit PCM here
//! is UNSIGNED — `0x80` is silence, measured over the whole bank (every
//! file's samples sit centred on `0x80`), which is the one thing about
//! this format a player HEARS if it is read as signed: a click on every
//! sound. No `extensible` (`0xfffe`) or IEEE-float (`3`) file ships.
//!
//! The chunk list is walked, not assumed: `fmt ` sits at offset 12 in
//! every shipped file, but a `LIST` (and in 25 files a `cue `+`LIST`)
//! follows the samples legally. TWO files (`OGIEN1.WAV`, `K2KROK1.WAV`)
//! write a `LIST` length that is nonsense — 2.68 GB and 2.32 GB in a
//! 15 kB file — so a chunk claiming more than the payload holds is
//! CLAMPED to the payload end and skipped rather than being an error:
//! `fmt ` and `data` come before it in every shipped file, and losing a
//! usable sound over a corrupt trailer is the wrong trade. A file with
//! no `fmt ` or no `data` IS an error, and the two bad files are named
//! in the test suite so the clamping stays a known decision about real
//! data instead of a quiet one.

use crate::error::{FormatError, Result};

/// Plain integer PCM — every shipped sound.
pub const PCM_INT: u16 = 1;
/// IEEE float PCM. Named because it is ordinary RIFF; no shipped file
/// uses it, and reading such a file as [`PCM_INT`] would be a silent lie.
pub const PCM_FLOAT: u16 = 3;

/// How one sample of a channel is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleKind {
    /// PCM. 8-bit is unsigned, 16-bit signed — the WAV convention.
    Int,
    /// IEEE float (`format = 3`).
    Float,
}

/// The `fmt ` chunk: what the samples are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// `format`: [`PCM_INT`] or [`PCM_FLOAT`].
    pub format: u16,
    pub channels: u16,
    /// The file's own recorded rate, Hz. What the level asks it to play
    /// AT is a SECOND number — the level's sound list names each entry
    /// with a rate of its own (ZARIA.01 asks 16 400 Hz for all 26 of
    /// its sounds but the lion-in-water one, which it asks at
    /// 13 400 Hz), whatever the file was recorded at.
    pub rate: u32,
    pub byte_rate: u32,
    pub block_align: u16,
    pub bits: u16,
}

impl AudioFormat {
    /// How the samples must be read.
    ///
    /// An `extensible` (`0xfffe`) header carries its real subtype in an
    /// extension this parser does not read, so it would be reported as
    /// `Int`; no shipped file is `extensible`, and if one ever is, this
    /// is the place that has to grow.
    pub fn sample_kind(&self) -> SampleKind {
        if self.format == PCM_FLOAT { SampleKind::Float } else { SampleKind::Int }
    }

    /// Bytes per sample of one channel.
    pub fn bytes_per_sample(&self) -> usize {
        usize::from(self.bits / 8)
    }
}

/// A parsed WAVE payload. Borrows the bytes it was parsed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wave<'a> {
    pub format: AudioFormat,
    /// The `data` chunk's bytes: the samples, interleaved by channel.
    pub data: &'a [u8],
}

impl<'a> Wave<'a> {
    /// Reads a whole RIFF/WAVE payload.
    ///
    /// # Errors
    ///
    /// [`FormatError::Malformed`] when the bytes are not `RIFF`/`WAVE`,
    /// when `fmt ` or `data` is missing, or when `fmt ` is short. Chunk
    /// lengths beyond the payload end are clamped, see the module doc.
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < 12 || bytes[0..4] != *b"RIFF" || bytes[8..12] != *b"WAVE" {
            return Err(FormatError::Malformed {
                what: "wave",
                at: 0,
                reason: format!("not RIFF/WAVE: {bytes:02X?}"),
            });
        }
        let mut fmt: Option<AudioFormat> = None;
        let mut data: Option<&'a [u8]> = None;
        let mut p = 12usize;
        while p + 8 <= bytes.len() {
            let id: [u8; 4] = bytes[p..p + 4].try_into().expect("four bytes");
            let len = u32::from_le_bytes([bytes[p + 4], bytes[p + 5], bytes[p + 6], bytes[p + 7]])
                as usize;
            let body_start = p + 8;
            // Saturating and clamped, see the module doc: the two files
            // with a GB-sized `LIST` length must not cost the caller
            // their samples (nor wrap on a 32-bit target).
            let body_end = body_start.saturating_add(len).min(bytes.len());
            let body = &bytes[body_start..body_end];
            if id == *b"fmt " {
                fmt = Some(parse_fmt(body, body_start)?);
            } else if id == *b"data" && data.is_none() {
                data = Some(body);
            }
            // An odd-length chunk carries a pad byte that is not part of
            // its body.
            p = body_end + (len & 1);
        }
        let format = fmt.ok_or(FormatError::Malformed {
            what: "wave",
            at: 12,
            reason: "no fmt chunk".into(),
        })?;
        let data = data.ok_or(FormatError::Malformed {
            what: "wave",
            at: 12,
            reason: "no data chunk".into(),
        })?;
        Ok(Self { format, data })
    }

    /// Sample frames in the payload (one frame = all channels).
    pub fn frames(&self) -> usize {
        let stride = self.format.bytes_per_sample() * usize::from(self.format.channels);
        self.data.len().checked_div(stride).unwrap_or(0)
    }

    /// Length in seconds at the file's OWN rate. Playing it at the rate
    /// the level asks for divides that by the ratio.
    pub fn duration_seconds(&self) -> f32 {
        if self.format.rate == 0 {
            return 0.0;
        }
        self.frames() as f32 / self.format.rate as f32
    }

    /// Decodes mono PCM to `-1.0..=1.0`, the form the audio output wants.
    ///
    /// 8-bit is unsigned (`0x80` silence), 16-bit signed — the WAV
    /// convention, and the two widths the shipped bank uses (262 and 7
    /// files). `None` for anything else, stereo included: a sound this
    /// engine cannot decode is reported by its caller, not guessed at.
    pub fn to_f32_samples(&self) -> Option<Vec<f32>> {
        if self.format.sample_kind() != SampleKind::Int || self.format.channels != 1 {
            return None;
        }
        match self.format.bits {
            8 => Some(
                self.data
                    .iter()
                    .map(|&b| (i16::from(b) - 128) as f32 / 128.0)
                    .collect(),
            ),
            16 => Some(
                self.data
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0)
                    .collect(),
            ),
            _ => None,
        }
    }

    /// Decodes 16-bit signed PCM of ANY channel count to interleaved
    /// `-1.0..=1.0` — the form a rendered music track is written in.
    /// The sounds the level authored stay mono and go through
    /// [`Self::to_f32_samples`]; this is for what this engine itself
    /// writes, where stereo is the point (the MOD mix pans L,R,R,L).
    ///
    /// # Errors
    ///
    /// Not an error branch: `None` for any width or kind other than
    /// 16-bit integer PCM.
    #[must_use]
    pub fn to_f32_interleaved(&self) -> Option<Vec<f32>> {
        if self.format.sample_kind() != SampleKind::Int || self.format.bits != 16 {
            return None;
        }
        Some(
            self.data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32_768.0)
                .collect(),
        )
    }
}

/// Writes 16-bit signed PCM as a plain RIFF/WAVE: the shortest grammar
/// this module's own parser reads, with no optional chunks. This is the
/// only shape this engine ever writes — sound it plays comes from the
/// shipped files verbatim, and only what the cooker renders (a music
/// track) is written here.
#[must_use]
pub fn encode(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let channels = usize::from(channels.max(1));
    let data_len = samples.len() * 2;
    let block_align = (channels * 2) as u16;
    let mut out = Vec::with_capacity(44 + data_len);
    let put32 = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    let put16 = |out: &mut Vec<u8>, v: u16| out.extend_from_slice(&v.to_le_bytes());
    out.extend_from_slice(b"RIFF");
    put32(&mut out, 36 + data_len as u32);
    out.extend_from_slice(b"WAVEfmt ");
    put32(&mut out, 16);
    put16(&mut out, PCM_INT);
    put16(&mut out, channels as u16);
    put32(&mut out, rate);
    put32(&mut out, rate * u32::from(block_align));
    put16(&mut out, block_align);
    put16(&mut out, 16);
    out.extend_from_slice(b"data");
    put32(&mut out, data_len as u32);
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

fn parse_fmt(body: &[u8], at: usize) -> Result<AudioFormat> {
    if body.len() < 16 {
        return Err(FormatError::Malformed {
            what: "wave fmt",
            at,
            reason: format!("{} bytes, need 16", body.len()),
        });
    }
    let u16at = |o: usize| u16::from_le_bytes([body[o], body[o + 1]]);
    let u32at = |o: usize| u32::from_le_bytes([body[o], body[o + 1], body[o + 2], body[o + 3]]);
    Ok(AudioFormat {
        format: u16at(0),
        channels: u16at(2),
        rate: u32at(4),
        byte_rate: u32at(8),
        block_align: u16at(12),
        bits: u16at(14),
    })
}
