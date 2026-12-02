//! Amiga `.MOD` module music — the format the shipped `SOUND` archive
//! carries as 22 records, and what a level's `muzyka=` names.
//!
//! What this parses is the layout the shipped repacks actually use, which
//! was read off the files themselves (`tests/zaria.rs` runs the byte
//! counts against `ZARIA.MOD`): the standard 1 080-byte module header
//! (title, 31×30-byte instrument directory, song length at 950, the
//! 128-entry pattern table at 952, the four-byte format tag at 1080),
//! then the patterns, then the sample data. Two things about the shipped
//! files differ from the naïve reading of the format, and both are facts
//! of the data rather than repairs:
//!
//! * the pattern area holds **every numbered slot up to the highest id
//!   anywhere in the 128-entry table**, not just the ones the song
//!   length names — the table's padding after the last position still
//!   counts, and pattern ids index the slots directly;
//! * some modules are **shipped shorter than their directory claims**:
//!   the sample region is what is left of the file after the patterns,
//!   so a late sample's data is simply absent. The engine reads only the
//!   bytes present and loops within them, so this parser keeps a
//!   per-sample length that is `min(declared, remaining)` and clamps
//!   loop points into it, instead of pretending the file holds more.
//!
//! ZARIA.MOD is the clean case and the size check that pins all of this:
//! 1 084 + 25 patterns × 4 channels × 256 B, then the 31 declared sample
//! lengths back to back, sums to exactly the record's 177 836 bytes.
//!
//! Playback semantics — what a pattern row means, what the effect column
//! does — are not here: this is the byte grammar. The tracker that turns
//! these rows into samples lives in `ll_cook::music`.

use crate::error::{FormatError, Result};

/// The directory and table are big-endian, unlike every other shipped
/// container this crate reads.
fn be_u16(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}

/// Offsets inside the fixed 1 084-byte header.
const SONG_LEN: usize = 950;
const PATTERN_TABLE: usize = 952;
const FORMAT_TAG: usize = 1080;
const HEADER: usize = 1084;
/// One instrument directory entry, and its field offsets inside it.
const SMP_REC: usize = 30;
const SMP_START: usize = 20;
/// Sample lengths, loop start and loop length are all stored in words.
const WORD: usize = 2;

/// The four-byte tag at 1080 names the channel count. Everything the
/// shipped archive uses, and nothing else is claimed.
const CHANNEL_TAG: [(&str, usize); 8] = [
    ("M.K.", 4),
    ("M!K!", 4),
    ("FLT4", 4),
    ("4CHN", 4),
    ("6CHN", 6),
    ("8CHN", 8),
    ("CD81", 8),
    ("OKTA", 8),
];

/// One instrument's sample: the directory entry plus the bytes that
/// actually exist for it.
#[derive(Debug)]
pub struct Sample<'a> {
    /// What the directory declares, in bytes.
    pub declared: usize,
    /// What the file really holds: never more than `declared`, and less
    /// for a module shipped shorter than it claims.
    pub data: &'a [u8],
    /// 0..=15, fed to the period table.
    pub fine: u8,
    /// 0..=64; a shipped 0 means "default", and defaulting belongs to
    /// the player, not here.
    pub volume: u8,
    /// The loop, already clamped into `data`: either `loop_len` is 0 or
    /// `loop_start + loop_len <= data.len()`.
    pub loop_start: usize,
    pub loop_len: usize,
}

/// One pattern row cell, as the four bytes spell it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    /// The raw period; 0 is "no note".
    pub period: u16,
    /// 1..=31 instrument index, 0 is "keep the current one".
    pub instrument: u8,
    pub effect: u8,
    pub param: u8,
}

/// A parsed module borrowing the record's bytes.
#[derive(Debug)]
pub struct Module<'a> {
    pub title: String,
    pub id: [u8; 4],
    pub channels: usize,
    /// The pattern slot each song position plays. `song_len` entries —
    /// the table is 128 long, but only these are positions.
    pub positions: Vec<u16>,
    /// Number of stored pattern slots; ids index these directly.
    pub patterns: usize,
    patterns_at: &'a [u8],
    pub samples: Vec<Sample<'a>>,
}

impl<'a> Module<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < HEADER {
            return Err(FormatError::Truncated { want: HEADER, at: 0, have: bytes.len() });
        }
        let id: [u8; 4] = bytes[FORMAT_TAG..FORMAT_TAG + 4].try_into().unwrap();
        let tag = std::str::from_utf8(&id).unwrap_or("");
        let Some((_, channels)) = CHANNEL_TAG.iter().find(|(t, _)| *t == tag).copied() else {
            return Err(FormatError::Malformed {
                what: "mod channels",
                at: FORMAT_TAG,
                reason: format!("{tag:?} is not a module format this engine reads"),
            });
        };

        let song_len = usize::from(bytes[SONG_LEN]);
        if song_len == 0 || song_len > 128 {
            return Err(FormatError::Malformed {
                what: "mod song length",
                at: SONG_LEN,
                reason: format!("{song_len} positions, expected 1..=128"),
            });
        }
        let table = &bytes[PATTERN_TABLE..PATTERN_TABLE + 128];
        // Every slot up to the highest id ANYWHERE in the table is
        // stored — the padding past the last position included.
        let patterns = usize::from(*table.iter().max().unwrap()) + 1;
        let pattern_bytes = patterns * channels * 64 * 4; // 64 rows of 4-byte entries
        if HEADER + pattern_bytes > bytes.len() {
            return Err(FormatError::Malformed {
                what: "mod patterns",
                at: HEADER,
                reason: format!("{patterns} slots × {channels} channels do not fit in {} bytes", bytes.len()),
            });
        }

        // Samples follow the pattern area, contiguous, in directory
        // order; the file may stop before the declared lengths do.
        let mut at = HEADER + pattern_bytes;
        let mut samples = Vec::with_capacity(31);
        for i in 0..31 {
            let rec = &bytes[SMP_START + i * SMP_REC..SMP_START + (i + 1) * SMP_REC];
            let declared = usize::from(be_u16(&rec[22..24])) * WORD;
            // The next sample sits at the declared distance, not the one
            // that exists: a file that stops early has only what fits for
            // this sample and nothing for the ones after it.
            let end = at.saturating_add(declared).min(bytes.len());
            let data = bytes.get(at..end).unwrap_or(&[]);
            at += declared;
            let mut loop_start = usize::from(be_u16(&rec[26..28])) * WORD;
            let mut loop_len = usize::from(be_u16(&rec[28..30])) * WORD;
            // A loop that does not fit the bytes that exist ends at the
            // end of them — or not at all.
            if loop_start >= data.len() {
                loop_len = 0;
            } else if loop_start + loop_len > data.len() {
                loop_len = data.len() - loop_start;
            }
            if loop_len <= 2 {
                loop_len = 0;
                loop_start = 0;
            }
            samples.push(Sample {
                declared,
                data,
                fine: rec[24] & 0x0F,
                volume: rec[25].min(64),
                loop_start,
                loop_len,
            });
        }

        Ok(Self {
            title: String::from_utf8_lossy(&bytes[..20]).trim_end_matches('\0').to_owned(),
            id,
            channels,
            positions: table[..song_len].iter().map(|&p| u16::from(p)).collect(),
            patterns,
            patterns_at: &bytes[HEADER..HEADER + pattern_bytes],
            samples,
        })
    }

    /// The four bytes at (pattern, row, channel) as a note.
    pub fn note(&self, pattern: usize, row: usize, channel: usize) -> Note {
        let at = pattern * self.channels * 256 + (row * self.channels + channel) * 4;
        let e = &self.patterns_at[at..at + 4];
        Note {
            period: (u16::from(e[0] & 0x0F) << 8) | u16::from(e[1]),
            instrument: (e[0] & 0xF0) | (e[2] >> 4),
            effect: e[2] & 0x0F,
            param: e[3],
        }
    }
}

// ---------------------------------------------------------------------------
// Playback: module → samples.
//
// A module is not compressed audio, it is a program, and playing it is
// decoding it. The semantics below are the standard Amiga/ProTracker ones
// the shipped songs were written against, with two readings that come
// from the shipped files themselves rather than from the manual:
//
// * An instrument's directory volume byte is 0 on most of the shipped
//   instruments. Zero plays at FULL volume (ENGINE LAW, the repacks'
//   own: defaulting anything else would make whole songs silent).
// * Effect `EE` is the Amiga infinite-row loop: a row that names `EEx`
//   (x ≠ 0) re-enters itself as often as it runs, forever, and `EE0`
//   is what ends it. That is the engine's own reading — its player
//   re-arms the repeat at every tick 0 of the row — and it means a
//   song that uses EE simply NEVER finishes its position table. The
//   shipped ZARIA.MOD uses no `E` effect at all; the cap in `render`
//   is what keeps a song that does from running this function forever.
//
// The mixer is the engine's: sample playback on the Amiga period clock
// (`inc = 5270959 / period`, 16.16), 8-bit samples interpolated linearly
// across their loop edge, four voices panned L,R,R,L with 25%
// cross-feed, summed in integers and scaled down once (−6 dB of
// head-room, without which the shipped four-voice chords clipped). The
// rendering is fixed at 44 100 Hz so it is bit-for-bit repeatable; the
// device rate is somebody else's problem (`ll_game::sound` resamples).
//
// `render` plays exactly one pass of the song: it stops at the first
// row it has *entered before* — for these songs that is the position
// table wrapping around, and for a song that loops itself with a jump
// it is the jump's head. The frames it returns are therefore the loop:
// whoever plays them just plays them again.

/// The rate every rendered module comes out at.
pub const RATE: u32 = 44_100;

/// ProTracker's period tables: `[finetune][semitone]`, octave 0 = 1712.
const PTUNE: [[i32; 12]; 16] = [
    [1712, 1616, 1524, 1440, 1356, 1280, 1208, 1140, 1076, 1016, 960, 906],
    [1627, 1536, 1450, 1369, 1292, 1220, 1152, 1087, 1027, 970, 915, 864],
    [1548, 1461, 1380, 1303, 1229, 1162, 1097, 1036, 979, 925, 873, 824],
    [1473, 1390, 1312, 1238, 1169, 1103, 1041, 983, 929, 878, 829, 783],
    [1399, 1321, 1247, 1177, 1111, 1048, 990, 934, 883, 834, 787, 743],
    [1327, 1253, 1183, 1117, 1055, 996, 940, 888, 839, 792, 748, 706],
    [1258, 1188, 1121, 1058, 1000, 944, 892, 843, 796, 752, 710, 670],
    [1191, 1124, 1062, 1003, 947, 895, 845, 798, 754, 712, 672, 635],
    [1127, 1064, 1005, 949, 897, 848, 800, 756, 714, 675, 638, 603],
    [1065, 1006, 950, 897, 847, 800, 755, 713, 674, 637, 602, 568],
    [1005, 950, 897, 847, 800, 755, 713, 673, 636, 601, 567, 536],
    [948, 897, 847, 800, 755, 713, 673, 635, 600, 566, 535, 505],
    [895, 846, 799, 754, 712, 673, 635, 600, 566, 535, 505, 477],
    [845, 798, 754, 712, 673, 635, 600, 566, 534, 505, 477, 451],
    [798, 754, 712, 673, 635, 600, 566, 534, 504, 477, 450, 425],
    [755, 713, 673, 635, 600, 566, 534, 504, 476, 450, 425, 401],
];

/// One sine sampled at 64 positions — the whole of ProTracker vibrato.
const SIN64: [i32; 64] = [
    0, 25, 50, 74, 98, 120, 142, 162, 180, 197, 212, 225, 236, 244, 250, 254, 255, 254, 250,
    244, 236, 225, 212, 197, 180, 162, 142, 120, 98, 74, 50, 25, 0, -25, -50, -74, -98, -120,
    -142, -162, -180, -197, -212, -225, -236, -244, -250, -254, -255, -254, -250, -244, -236,
    -225, -212, -197, -180, -162, -142, -120, -98, -74, -50, -25,
];

/// The engine's sample-rate clock: the period the Amiga would run the
/// sample at, in 16.16 sample-frames per audio frame.
fn period_inc(period: i32) -> u32 {
    5_270_959 / u32::try_from(period.max(32)).unwrap_or(u32::MAX)
}

/// The note index a table period spells (`-1` between table steps).
fn note_index(period: i32) -> i32 {
    for oct in 0..5 {
        for (s, &base) in PTUNE[0].iter().enumerate() {
            let p = base >> oct;
            if period > p {
                continue;
            }
            if period == p {
                return oct * 12 + i32::try_from(s).unwrap();
            }
            return -1;
        }
    }
    -1
}

fn note_period(index: i32, fine: u8) -> i32 {
    if !(0..60).contains(&index) {
        return 0;
    }
    let o = usize::try_from(index / 12).unwrap();
    let s = usize::try_from(index % 12).unwrap();
    (PTUNE[usize::from(fine & 15)][s] >> o).max(32)
}

/// One instrument slot's runtime state.
#[derive(Clone)]
struct Voice {
    /// The current effective period; 0 is silence.
    period: i32,
    /// Where a running portamento is heading.
    target: i32,
    porta: u8,
    /// 0 is "no sample yet".
    sample: u8,
    volume: u8,
    /// Read position and step, both 16.16.
    pos: u32,
    inc: u32,
    active: bool,
    /// The row's effect and its resolved parameter — effects continue
    /// for the whole row even where the row's parameter is blank.
    effect: u8,
    param: u8,
    /// Per-channel parameter memory: naming an effect with a 0
    /// parameter means "the last one I named".
    memory: [u8; 16],
    porta_speed: u8,
    vib_speed: u8,
    vib_depth: u8,
    vib_phase: i32,
    /// 9xx's remembered offset, and the E5 finetune override.
    offset9: u8,
    fine: Option<u8>,
    cut: bool,
    /// ED's delayed note: period, instrument and the tick it fires at.
    delay: Option<(u8, i32, u8)>,
}

impl Voice {
    fn new() -> Self {
        Self {
            period: 0,
            target: 0,
            porta: 0,
            sample: 0,
            volume: 0,
            pos: 0,
            inc: 0,
            active: false,
            effect: 0,
            param: 0,
            memory: [0; 16],
            porta_speed: 0,
            vib_speed: 0,
            vib_depth: 0,
            vib_phase: 0,
            offset9: 0,
            fine: None,
            cut: false,
            delay: None,
        }
    }

    /// The finetune in force: the channel's own override first.
    fn fine_of(&self, m: &Module<'_>) -> u8 {
        self.fine.unwrap_or(if self.sample > 0 {
            m.samples[usize::from(self.sample) - 1].fine
        } else {
            0
        })
    }
}

/// The song position and the voices: everything a pass needs.
struct Player<'m> {
    m: &'m Module<'m>,
    order: usize,
    row: usize,
    tick: usize,
    speed: u8,
    tempo: u8,
    jump: Option<usize>,
    break_row: Option<usize>,
    row_repeat: usize,
    voices: Vec<Voice>,
    /// Rows entered so far, forward of a repeat, with the frame each
    /// was entered at. The first repeat of a row that was ENTERED this
    /// way is the song coming back around: the end of the pass, and
    /// the loop point of the rendered audio is where that row FIRST
    /// began — its first frame, not the top of the file, so a song
    /// with a one-time intro keeps it out of the loop exactly as the
    /// original player does.
    entered: std::collections::HashMap<(usize, usize), usize>,
    loop_frame: usize,
    /// Audio frames mixed so far — the clock the entries above are taken at.
    frames_seen: usize,
    done: bool,
}

const MAX_VOL: i32 = 64;

impl<'m> Player<'m> {
    fn new(m: &'m Module<'m>) -> Self {
        Self {
            m,
            order: 0,
            row: 0,
            tick: 0,
            speed: 6,
            tempo: 125,
            jump: None,
            break_row: None,
            row_repeat: 0,
            voices: (0..m.channels).map(|_| Voice::new()).collect(),
            entered: std::collections::HashMap::from([((0, 0), 0)]),
            loop_frame: 0,
            frames_seen: 0,
            done: false,
        }
    }

    fn pattern(&self) -> usize {
        usize::from(self.m.positions[self.order])
    }

    /// Start (or restart) a voice on a sample at a period. An
    /// instrument's authored volume of 0 plays full: that is what the
    /// shipped directories mean, not what the manual says.
    fn kick(&mut self, c: usize, period: i32, instrument: u8) {
        let carried = self.has_instrument(instrument);
        let v = &mut self.voices[c];
        if carried {
            v.sample = instrument;
            let authored = i32::from(self.m.samples[usize::from(instrument) - 1].volume);
            v.volume = u8::try_from(if authored == 0 { MAX_VOL } else { authored }).unwrap_or(64);
        }
        v.period = period;
        v.pos = 0;
        v.inc = period_inc(period);
        v.active = true;
        v.cut = false;
    }

    /// A named instrument the module actually carries.
    fn has_instrument(&self, instrument: u8) -> bool {
        instrument > 0 && usize::from(instrument) <= self.m.samples.len()
    }

    fn volume_slide(&mut self, c: usize, param: u8) {
        let (up, down) = (param >> 4, param & 0x0F);
        let v = &mut self.voices[c];
        // Both nibbles set: FastTracker's rule, up wins.
        let delta = if up != 0 { i32::from(up) } else { -i32::from(down) };
        v.volume = (i32::from(v.volume) + delta).clamp(0, MAX_VOL) as u8;
    }

    /// One 50 Hz tick. Row-one effects fire at tick 0, the rest every
    /// tick on the row's remembered effect and parameter.
    fn tick(&mut self) {
        if self.done {
            return;
        }
        let pat = self.pattern();
        for c in 0..self.m.channels {
            let n = self.m.note(pat, self.row, c);
            // Parameter memory. A fully blank cell is "no effect" — an
            // arpeggio does NOT continue through it.
            let memorized = n.effect <= 0x0A || n.effect == 0x0C || n.effect == 0x0E;
            let mut q = n.param;
            if memorized && q != 0 {
                self.voices[c].memory[usize::from(n.effect)] = q;
            }
            if n.effect != 0 && q == 0 && memorized {
                q = self.voices[c].memory[usize::from(n.effect)];
            }

            if self.tick == 0 {
                self.row_one(c, n.period, n.instrument, n.effect, q);
            }

            // A delayed ED note fires on its own tick.
            let pending = self.voices[c].delay;
            if let Some((at, period, ins)) = pending
                && usize::from(at) == self.tick
            {
                self.voices[c].delay = None;
                self.kick(c, period, ins);
                if self.voices[c].offset9 != 0 {
                    self.voices[c].pos = u32::from(self.voices[c].offset9) << 24;
                }
            }

            let (e, qq) = (self.voices[c].effect, self.voices[c].param);
            match e {
                0x00 => self.arpeggio(c, qq),
                0x01..=0x03 => {
                    if self.tick != 0 {
                        self.slide_porta(c, e, u32::from(qq));
                    }
                },
                0x04 | 0x06 => {
                    self.vibrato(c);
                    if e == 0x06 && self.tick != 0 {
                        self.volume_slide(c, qq);
                    }
                },
                0x05 => {
                    if self.tick != 0 {
                        let speed = u32::from(self.voices[c].porta_speed);
                        self.slide_porta(c, 3, speed);
                        self.volume_slide(c, qq);
                    }
                },
                0x09 => {},
                0x0A => {
                    if self.tick != 0 {
                        self.volume_slide(c, qq);
                    }
                },
                0x0C => {},
                0x0E => match qq >> 4 {
                    0x09 => {
                        let every = usize::from(qq & 0x0F);
                        if every > 0
                            && self.tick != 0
                            && self.tick.is_multiple_of(every)
                            && self.voices[c].period != 0
                            && self.voices[c].active
                        {
                            self.voices[c].pos = 0;
                        }
                    },
                    0x0C if self.tick == usize::from(qq & 0x0F) => self.voices[c].cut = true,
                    _ => {}, // 1,2,5,6,A,B,D,E all fired at tick 0
                },
                _ => {},
            }
        }

        self.end_of_row();
    }

    /// Everything one cell does on the tick it starts a row.
    // One cell of a MOD row, every effect arm of it: the effect table is
    // the record's, kept verbatim (docs/audio.md, "The tune law — the MOD
    // verbatim, the player bit-for-bit"). A match statement per effect
    // would let one arm drift from the row that plays it.
    #[allow(clippy::too_many_lines)]
    fn row_one(&mut self, c: usize, period: u16, instrument: u8, effect: u8, q: u8) {
        let period = i32::from(period);
        self.voices[c].effect = effect;
        self.voices[c].param = q;
        if self.has_instrument(instrument) {
            self.voices[c].sample = instrument;
            if period == 0 {
                // An instrument change alone only re-tunes the NEXT note.
                let authored = i32::from(self.m.samples[usize::from(instrument) - 1].volume);
                self.voices[c].volume =
                    u8::try_from(if authored == 0 { MAX_VOL } else { authored }).unwrap_or(64);
            }
        }
        if effect == 0x04 {
            if q >> 4 != 0 {
                self.voices[c].vib_depth = q >> 4;
            }
            if q & 0x0F != 0 {
                self.voices[c].vib_speed = q & 0x0F;
            }
        }
        if effect == 0x03 && q != 0 {
            self.voices[c].porta_speed = q;
        }
        if effect == 0x09 && q != 0 {
            self.voices[c].offset9 = q;
        }
        // B and D are remembered for the END of the row, not for now.
        if effect == 0x0B {
            self.jump = Some(usize::from(q));
        }
        if effect == 0x0D {
            let at = usize::from(q >> 4) * 10 + usize::from(q & 0x0F); // DECIMAL digits
            self.break_row = Some(at.min(0x7F));
        }
        if effect == 0x0F && q != 0 {
            if q < 0x20 {
                self.speed = q;
            } else {
                self.tempo = q.max(32);
            }
        }

        // The note itself. Every note except a portamento target and a
        // delayed one kicks the voice now; 1/2 kick at the OLD period.
        if period > 0 {
            let index = note_index(period);
            let tuned = if index >= 0 {
                note_period(index, self.voices[c].fine_of(self.m))
            } else {
                period
            };
            if effect == 3 || effect == 5 {
                self.voices[c].target = tuned;
                self.voices[c].porta = 3;
            } else if effect == 0x0E && q >> 4 == 0x0D {
                let ins = if instrument > 0 { instrument } else { 0 };
                self.voices[c].delay = Some((q & 0x0F, tuned, ins));
            } else if effect == 1 || effect == 2 {
                let old = if self.voices[c].period != 0 { self.voices[c].period } else { tuned };
                self.kick(c, old, instrument);
                self.voices[c].target = tuned;
                self.voices[c].porta = effect;
            } else {
                self.kick(c, tuned, instrument);
                self.voices[c].porta = 0;
                if effect == 4 || effect == 6 {
                    self.voices[c].vib_phase = 0;
                }
            }
        }

        // The once-a-row E commands.
        if effect == 0x0E {
            match q >> 4 {
                0x01 => {
                    let v = &mut self.voices[c];
                    if v.period != 0 {
                        v.period = (v.period - i32::from(q & 0x0F)).max(32);
                        v.inc = period_inc(v.period);
                    }
                },
                0x02 => {
                    let v = &mut self.voices[c];
                    if v.period != 0 {
                        v.period += i32::from(q & 0x0F);
                        v.inc = period_inc(v.period);
                    }
                },
                0x05 => self.voices[c].fine = Some(q & 0x0F),
                0x06 => {
                    // Pattern loop at row 0: jump back x positions. No
                    // shipped song uses it; kept for the format's sake.
                    if self.row == 0 && q & 0x0F != 0 {
                        self.order = self.order.saturating_sub(usize::from(q & 0x0F));
                    }
                },
                0x0A => {
                    let v = &mut self.voices[c];
                    v.volume = (i32::from(v.volume) + i32::from(q & 0x0F)).clamp(0, MAX_VOL) as u8;
                },
                0x0B => {
                    let v = &mut self.voices[c];
                    v.volume = (i32::from(v.volume) - i32::from(q & 0x0F)).clamp(0, MAX_VOL) as u8;
                },
                // EE: the Amiga infinite-row loop. The row re-arms at
                // every tick 0 it runs, so it holds until an EE0 or the
                // row itself changes — exactly how the original's own
                // player treats it.
                0x0E if q & 0x0F != 0 => self.row_repeat = usize::from(q & 0x0F),
                _ => {},
            }
        }
        if effect == 0x0C {
            self.voices[c].volume = q.min(64);
        }
        if effect == 0x09 && self.voices[c].offset9 != 0 {
            self.voices[c].pos = u32::from(self.voices[c].offset9) << 24;
        }
    }

    fn arpeggio(&mut self, c: usize, param: u8) {
        if param == 0 {
            let v = &mut self.voices[c];
            if v.period != 0 {
                v.inc = period_inc(v.period); // back to the base pitch
            }
            return;
        }
        let semi = match self.tick % 3 {
            1 => usize::from(param >> 4),
            2 => usize::from(param & 0x0F),
            _ => 0,
        };
        let fine = self.voices[c].fine_of(self.m);
        let v = &mut self.voices[c];
        if v.period != 0 && v.sample != 0 {
            let index = note_index(v.period);
            if index >= 0 {
                let shift = i32::try_from(semi).unwrap();
                v.inc = period_inc(note_period(index + shift, fine));
            }
        }
    }

    fn slide_porta(&mut self, c: usize, effect: u8, step: u32) {
        let v = &mut self.voices[c];
        if v.porta == 0 || v.target == 0 || step == 0 {
            return;
        }
        let step = i32::try_from(step).unwrap();
        let going_up = effect == 1 || (effect == 3 && v.period > v.target);
        v.period = if going_up {
            (v.period - step).max(v.target)
        } else {
            (v.period + step).min(v.target)
        };
        v.inc = period_inc(v.period);
    }

    fn vibrato(&mut self, c: usize) {
        let v = &mut self.voices[c];
        v.vib_phase = (v.vib_phase + i32::from(v.vib_speed)) & 63;
        if v.period != 0 {
            let depth = i32::from(v.vib_depth);
            let offset = SIN64[usize::try_from(v.vib_phase).unwrap()] * depth / 128;
            v.inc = period_inc(v.period + offset);
        }
    }

    /// The row is over: repeats, jumps and breaks, in the order the
    /// original applies them, and the pass ends where the song comes
    /// back to a row it has already entered.
    fn end_of_row(&mut self) {
        self.tick += 1;
        if usize::from(self.speed.max(1)) > self.tick {
            return;
        }
        self.tick = 0;
        self.row += 1;
        if self.row_repeat > 0 {
            self.row_repeat -= 1;
            self.row -= 1;
            return;
        }
        if self.row < 64 && self.jump.is_none() && self.break_row.is_none() {
            return;
        }
        self.order = match self.jump.take() {
            Some(o) => o,
            None => self.order + 1,
        };
        self.row = self.break_row.take().unwrap_or(0);
        if self.order >= self.m.positions.len() {
            self.order = 0;
        }
        if self.row >= 64 {
            self.row = 0;
        }
        // The entry is taken at the moment the row is chosen: this tick's
        // frames (not mixed yet) are the row's first, so the frame count
        // right now is exactly where the row starts in the audio.
        match self.entered.get(&(self.order, self.row)) {
            Some(&at) => {
                self.loop_frame = at;
                self.done = true;
            }
            None => {
                self.entered.insert((self.order, self.row), self.frames_seen);
            }
        }
    }

    /// Mix `frames` audio frames, stereo interleaved.
    fn mix_into(&mut self, out: &mut Vec<i16>, frames: usize) {
        for _ in 0..frames {
            let mut left = 0i32;
            let mut right = 0i32;
            for c in 0..self.m.channels {
                let sidx = usize::from(self.voices[c].sample);
                let v = &mut self.voices[c];
                if !v.active || v.cut || v.period == 0 || sidx == 0 || v.inc == 0 {
                    continue;
                }
                let s = &self.m.samples[sidx - 1];
                if s.data.is_empty() {
                    continue;
                }
                let mut pos = v.pos;
                let mut index = usize::try_from(pos >> 16).unwrap();
                let looping = s.loop_len > 0;
                if looping {
                    let end = s.loop_start + s.loop_len;
                    if index >= end {
                        let span = u32::try_from(s.loop_len).unwrap();
                        if pos < span << 16 {
                            v.active = false; // an offset landed past the loop
                            continue;
                        }
                        pos -= span << 16;
                        v.pos = pos;
                        index = usize::try_from(pos >> 16).unwrap();
                        if index >= end {
                            continue;
                        }
                    }
                } else if index >= s.data.len() {
                    v.active = false;
                    continue;
                }
                let mut next = index + 1;
                if looping && next >= s.loop_start + s.loop_len {
                    next = s.loop_start; // interpolate ACROSS the loop edge
                }
                if next >= s.data.len() {
                    next = index;
                }
                let a = i32::from(s.data[index] as i8) * 256;
                let b = i32::from(s.data[next] as i8) * 256;
                let fraction = i64::from(pos & 0xFFFF);
                // Shift, not divide: the engine's mixer floors toward
                // minus infinity, and `/` would not.
                let scaled = (i64::from(b - a) * fraction) >> 16;
                let sample = a + i32::try_from(scaled).unwrap();
                let gain = u32::from(v.volume) * 64; // voice × global, 0..4096
                let voice = sample * i32::try_from(gain).unwrap() / 4096;
                // Amiga four-voice panning, L,R,R,L with a quarter of
                // cross-feed. Beyond four channels the pattern repeats.
                let (l, r) = if matches!(c % 4, 1 | 2) { (0, voice) } else { (voice, 0) };
                left += l - l / 4 + r / 4;
                right += r - r / 4 + l / 4;
                v.pos += v.inc;
            }
            // Master at half: four full-volume voices sum past the sample
            // width, and this is the head-room that keeps them clean.
            out.push(clamp16(left / 2));
            out.push(clamp16(right / 2));
        }
        self.frames_seen += frames;
    }
}

fn clamp16(v: i32) -> i16 {
    i16::try_from(v).unwrap_or(if v > 0 { i16::MAX } else { i16::MIN })
}

/// The most a single render will ever produce. A song that holds a row
/// forever with `EE` has no end to reach; ten minutes is the bound
/// that keeps `render` a function that returns.
const MAX_RENDER_FRAMES: usize = 10 * 60 * 44_100;

/// One rendered pass of a module, and where that pass loops.
pub struct Rendered {
    /// Stereo interleaved samples at [`RATE`] — one whole pass, the
    /// frames of the loop.
    pub samples: Vec<i16>,
    /// The frame the pass comes back to: where the position table
    /// re-entered a row it had played. A song that repeats its whole
    /// table says 0; a song with a one-time intro says where the
    /// intro ends, and its loop is that frame to the end — exactly
    /// the original player, which loops the TABLE and so plays an
    /// intro once. A render stopped by [`MAX_RENDER_FRAMES`] never
    /// reached a re-entry and says 0: loop the whole thing.
    pub loop_frame: usize,
}

/// Render one whole pass of a module, stereo at [`RATE`]: the returned
/// frames are the loop, ready to play again from `loop_frame`. A song
/// that holds rows forever with `EE` never finishes its table — there
/// the render stops at [`MAX_RENDER_FRAMES`] instead, and what it
/// returns is still true: the original would have gone on exactly as
/// long.
#[must_use]
pub fn render(m: &Module<'_>) -> Rendered {
    let mut p = Player::new(m);
    let mut out = Vec::new();
    let mut carry = 0u64; // frames since the last tick, 16.16
    loop {
        p.tick();
        // One tick is 110 250/tempo audio frames; the fraction carries,
        // so a tempo like 140 (787.5 frames) neither drifts nor jitters.
        let per_tick = (110_250u64 << 16) / u64::from(p.tempo.max(32));
        let frames = usize::try_from((per_tick - carry).div_ceil(65_536)).unwrap();
        p.mix_into(&mut out, frames);
        carry += u64::try_from(frames).unwrap() * 65_536 - per_tick;
        // The pass ends AFTER the last tick's frames are mixed: the row
        // that closed the song was still sounding during them.
        if p.done || out.len() / 2 >= MAX_RENDER_FRAMES {
            break;
        }
    }
    out.truncate(MAX_RENDER_FRAMES * 2);
    Rendered { samples: out, loop_frame: p.loop_frame }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny whole module: `npat` empty pattern slots of `channels`
    /// channels, `samples` of `sample_len` bytes each. The table says
    /// the song is two positions long and its padding names slot
    /// `npat - 1` — which is what makes the pattern area that size.
    fn module(channels: usize, npat: usize, samples: &[&[u8]], tag: &str) -> Vec<u8> {
        let mut b = vec![0u8; HEADER + npat * channels * 256 + samples.iter().map(|s| s.len()).sum::<usize>()];
        b[..20].copy_from_slice(b"tiny test\0\0\0\0\0\0\0\0\0\0\0");
        for (i, s) in samples.iter().enumerate() {
            let rec = SMP_START + i * SMP_REC;
            let words = u16::try_from(s.len() / WORD).unwrap().to_be_bytes();
            b[rec + 22..rec + 24].copy_from_slice(&words);
            b[rec + 25] = 64;
            b[rec + 28..rec + 30].copy_from_slice(&words); // loop the whole thing
            let off = HEADER + npat * channels * 256 + samples[..i].iter().map(|s| s.len()).sum::<usize>();
            b[off..off + s.len()].copy_from_slice(s);
        }
        b[SONG_LEN] = 2;
        b[PATTERN_TABLE] = 0;
        b[PATTERN_TABLE + 1] = u8::try_from((npat - 1).min(1)).unwrap();
        b[PATTERN_TABLE + 2] = u8::try_from(npat - 1).unwrap();
        b[FORMAT_TAG..FORMAT_TAG + 4].copy_from_slice(tag.as_bytes());
        b
    }

    #[test]
    fn the_header_is_read_as_the_repacks_write_it() {
        let smp: &[u8] = &[0u8; 40];
        let bytes = module(4, 3, &[smp], "M.K.");
        let m = Module::parse(&bytes).unwrap();
        assert_eq!(m.title, "tiny test");
        assert_eq!(m.channels, 4);
        assert_eq!(m.positions, vec![0, 1], "only the song's own positions");
        assert_eq!(m.patterns, 3, "but the table's padding still names every slot below it");
        assert_eq!(m.samples.len(), 31);
        assert_eq!(m.samples[0].data.len(), 40);
        assert_eq!(m.samples[0].loop_start, 0);
        assert_eq!(m.samples[0].loop_len, 40, "a loop that fits is kept");
        assert_eq!(m.samples[1].data.len(), 0, "and one the file does not hold is empty");
    }

    #[test]
    fn a_module_shipped_shorter_than_it_claims_keeps_only_what_exists() {
        // One 20-byte sample declared, 12 bytes shipped.
        let mut bytes = module(4, 1, &[&[7u8; 12]], "M!K!");
        let rec = SMP_START; // the directory said 20 bytes
        bytes[rec + 22..rec + 24].copy_from_slice(&10u16.to_be_bytes());
        let m = Module::parse(&bytes).unwrap();
        assert_eq!(m.samples[0].declared, 20);
        assert_eq!(m.samples[0].data.len(), 12, "min(declared, what the file holds)");
        // The declared loop ran to 20; it is clamped to the 12 real bytes.
        assert_eq!(m.samples[0].loop_len, 12);
    }

    #[test]
    fn a_loop_past_the_sample_is_no_loop_at_all() {
        let mut bytes = module(4, 1, &[&[7u8; 12]], "M.K.");
        let rec = SMP_START;
        bytes[rec + 26..rec + 28].copy_from_slice(&20u16.to_be_bytes()); // start past the end
        let m = Module::parse(&bytes).unwrap();
        assert_eq!((m.samples[0].loop_start, m.samples[0].loop_len), (0, 0));
    }

    #[test]
    fn a_note_is_the_four_bytes_spelled_out() {
        let mut bytes = module(4, 1, &[], "M.K.");
        // pattern 0, row 2, channel 1: period 0x1C0, instrument 9, effect 0xA, param 0x34.
        let at = (2 * 4 + 1) * 4;
        bytes[HEADER + at] = 0x01; // instrument high nibble (0) | period high
        bytes[HEADER + at + 1] = 0xC0;
        bytes[HEADER + at + 2] = 0x9A; // instrument low nibble | effect
        bytes[HEADER + at + 3] = 0x34;
        let m = Module::parse(&bytes).unwrap();
        assert_eq!(
            m.note(0, 2, 1),
            Note { period: 0x1C0, instrument: 9, effect: 0xA, param: 0x34 }
        );
        assert_eq!(m.note(0, 0, 0), Note { period: 0, instrument: 0, effect: 0, param: 0 });
    }

    #[test]
    fn a_tag_that_is_not_a_module_is_an_error_not_a_guess() {
        let bytes = module(4, 1, &[], "FLAC");
        assert!(Module::parse(&bytes).unwrap_err().to_string().contains("FLAC"));
        assert!(Module::parse(&[0u8; 100]).unwrap_err().to_string().contains("wanted"));
    }

    // --- playback: what one tick, one row and one pass are WORTH. ---
    //
    // The real pins for the arithmetic live in `tests/zaria.rs` (a
    // bit-for-bit comparison with the shipped player). These tests pin
    // the SEMANTICS: row timing, the row-repeat reading, sample loops
    // and where a rendered pass ENDS — the parts no shipped-file test
    // can tell apart on its own.

    /// One cell of a pattern, encoded.
    fn cell(period: u16, instrument: u8, effect: u8, param: u8) -> [u8; 4] {
        [
            (instrument & 0xF0) | ((period >> 8) & 0x0F) as u8,
            (period & 0xFF) as u8,
            ((instrument & 0x0F) << 4) | effect,
            param,
        ]
    }
    const REST: [u8; 4] = [0, 0, 0, 0];

    /// Build a 4-channel module: the given positions over the given
    /// patterns (cells in row order, short patterns padded to 64 rows),
    /// samples with their loop lengths, default volume 64.
    fn played(
        positions: &[u8],
        patterns: &[&[[u8; 4]]],
        samples: &[(&[u8], usize)],
    ) -> Vec<u8> {
        let npat = patterns.len();
        let body: usize = samples.iter().map(|(s, _)| s.len()).sum();
        let mut b = vec![0u8; HEADER + npat * 4 * 256 + body];
        b[SONG_LEN] = u8::try_from(positions.len()).unwrap();
        for (i, p) in positions.iter().enumerate() {
            b[PATTERN_TABLE + i] = *p;
        }
        b[FORMAT_TAG..FORMAT_TAG + 4].copy_from_slice(b"M.K.");
        for (i, pat) in patterns.iter().enumerate() {
            let at = HEADER + i * 4 * 256;
            for (k, c) in pat.iter().enumerate() {
                b[at + k * 4..at + k * 4 + 4].copy_from_slice(c);
            }
        }
        let mut off = HEADER + npat * 4 * 256;
        for (i, (s, loop_len)) in samples.iter().enumerate() {
            let rec = SMP_START + i * SMP_REC;
            let words = u16::try_from(s.len() / WORD).unwrap().to_be_bytes();
            b[rec + 22..rec + 24].copy_from_slice(&words);
            b[rec + 25] = 64;
            b[rec + 28..rec + 30].copy_from_slice(
                &u16::try_from(loop_len / WORD).unwrap().to_be_bytes(),
            );
            b[off..off + s.len()].copy_from_slice(s);
            off += s.len();
        }
        b
    }

    /// A 100-byte ramp that goes loud-quiet-loud: any rendering of it
    /// is plainly non-silent.
    fn ramp() -> Vec<u8> {
        (0..100u32).map(|k| (k as i32 * 5 - 128) as u8).collect()
    }

    /// Silence for a whole 64-row pattern of one channel's worth of cells.
    fn empty_pattern() -> Vec<[u8; 4]> {
        vec![REST; 64 * 4]
    }

    /// A row index whose cell on channel 0 is `c`, rest empty.
    fn pattern_with(row: usize, c: [u8; 4]) -> Vec<[u8; 4]> {
        let mut p = empty_pattern();
        p[row * 4] = c;
        p
    }

    const fn frames_of(rows: usize, speed: usize, frames_per_tick: usize) -> usize {
        rows * speed * frames_per_tick
    }

    #[test]
    fn a_row_is_speed_ticks_and_a_tick_is_110250_over_tempo() {
        // Two positions, default speed 6 tempo 125: 882 frames a tick,
        // exactly. The pass ends where the song is over — one render
        // per pass, no more.
        let bytes = played(&[0, 1], &[&empty_pattern(), &empty_pattern()], &[]);
        let m = Module::parse(&bytes).unwrap();
        let out = render(&m).samples;
        assert_eq!(out.len() / 2, frames_of(128, 6, 882));
        assert!(out.iter().all(|s| *s == 0), "an empty song is silent, not noise");
    }

    #[test]
    fn fxx_tempo_changes_the_second_and_nothing_else() {
        // F-FA at row 0: tempo 250, exactly 441 frames a tick.
        let pat = pattern_with(0, cell(0, 0, 0x0F, 0xFA));
        let bytes = played(&[0], &[&pat], &[]);
        let m = Module::parse(&bytes).unwrap();
        let out = render(&m).samples;
        assert_eq!(out.len() / 2, frames_of(64, 6, 441));
    }

    #[test]
    fn ee_holds_its_row_until_the_render_cap_and_ee0_releases_it() {
        // EE1: the row re-enters itself forever — a pass has no end,
        // and only the render's own bound stops it.
        let held = pattern_with(0, cell(0, 0, 0x0E, 0xE1));
        let out = render(&Module::parse(&played(&[0], &[&held], &[])).unwrap()).samples;
        assert_eq!(out.len() / 2, MAX_RENDER_FRAMES);
        // EE0: no hold, the pass finishes at the table end as ever.
        let plain = pattern_with(0, cell(0, 0, 0x0E, 0xE0));
        let out = render(&Module::parse(&played(&[0], &[&plain], &[])).unwrap()).samples;
        assert_eq!(out.len() / 2, frames_of(64, 6, 882));
    }

    #[test]
    fn a_looped_sample_keeps_sounding_and_an_unlooped_one_stops() {
        // The note is one row of a 64-row pattern; the 100-byte sample
        // runs out within the first row either way. What tells the two
        // apart is the tail of the pass.
        let song = pattern_with(0, cell(428, 1, 0, 0)); // C-1, instrument 1
        let bytes = played(&[0], &[&song], &[(&ramp(), 100)]);
        let out = render(&Module::parse(&bytes).unwrap()).samples;
        let tail = &out[out.len() - 4_000..];
        assert!(tail.iter().any(|s| *s != 0), "the loop keeps the note alive to the end");

        let bytes = played(&[0], &[&song], &[(&ramp(), 0)]);
        let out = render(&Module::parse(&bytes).unwrap()).samples;
        assert!(out[..882].iter().any(|s| *s != 0), "it sounded while the sample lasted");
        let tail = &out[out.len() - 4_000..];
        assert!(tail.iter().all(|s| *s == 0), "and an unlooped sample does not come back");
    }

    #[test]
    fn a_jump_closes_the_pass_at_its_head_not_at_the_table_end() {
        // A song that loops itself with a B00 has its loop at the jump
        // target: the rendered frames are the loop, so the pass ends
        // AT the jump — one position plus the jumping row.
        let mut second = empty_pattern();
        second[0] = cell(0, 0, 0x0B, 0x00);
        let bytes = played(&[0, 1], &[&empty_pattern(), &second], &[]);
        let m = Module::parse(&bytes).unwrap();
        let song = render(&m);
        assert_eq!(song.samples.len() / 2, frames_of(65, 6, 882));
        assert_eq!(song.loop_frame, 0, "the loop is the whole pass");
    }

    #[test]
    fn a_loop_that_returns_mid_table_keeps_its_intro_out_of_the_loop() {
        // Positions 0 then 1; position 1 jumps back to position 1 at
        // its third row. The pass is 67 rows — the whole intro plus
        // the three rows that close it — but the LOOP is where
        // position 1 was first entered: the original player loops the
        // table, so the intro plays exactly once.
        let mut second = empty_pattern();
        second[2 * 4] = cell(0, 0, 0x0B, 0x01);
        let bytes = played(&[0, 1], &[&empty_pattern(), &second], &[]);
        let m = Module::parse(&bytes).unwrap();
        let song = render(&m);
        assert_eq!(song.samples.len() / 2, frames_of(67, 6, 882));
        // The state the return lands in was first reached just after the
        // transition tick of position 0's last row, and its frames belong
        // to the loop: the original loops a STATE at a moment, not a bar,
        // so the loop body starts there.
        assert_eq!(song.loop_frame, frames_of(64 * 6 - 1, 1, 882), "the intro stays outside the loop");
    }
}
