//! `.PCM` parallax layer codec: 8bpp **transparent overlay** layers built
//! from 80-px-wide column strips of tile-coded rows.
//!
//! Grammar (verified to self-check on every shipped layer):
//!
//! ```text
//! hdr    u16 height; u16 strip_count (width = strip_count*80); u16 tile_height (16 shipped)
//! strips strip_count x u32  offset of strip s inside the data blob
//! tiles  per strip: ceil(height/tile_height)-1 x u32, offsets of tiles
//!        1..G-1 relative to the strip's own base (tile 0 is implicit at 0)
//! data   raw (NOT RLE): tile g of strip s starts at data[strip[s]+tiles[g]],
//!        holding min(T, height-g*T) rows
//! row    an opcode stream that covers EXACTLY 20 dwords (= 80 px)
//! ```
//!
//! Row opcodes (opcode, then extra bytes; a dword paints up to 4 px p0..p3):
//!
//! ```text
//! 0      skip b1 dwords            1/2/4/8  single pixel p3/p2/p1/p0 = b1
//! 3 p2,p3   5 p1,p3   6 p1,p2   7 p1..p3  9 p0,p3  a p0,p2  b p0,p2,p3
//! c p0,p1   d p0,p1,p3            e p0,p1,p2          (each 4 bytes total)
//! f      copy b1 raw dwords        10  b1 dwords of pattern b2 b3 b2 b3
//! 11+    terminates the row (the opcode value is opcode-0x11 extra)
//! ```
//! Pixels never painted stay transparent.

use crate::byte::Cursor;
use crate::error::{FormatError, Result};

pub const STRIP_WIDTH: usize = 80;
const DWORDS_PER_ROW: usize = 20;

#[derive(Clone, Debug)]
pub struct PcmLayer {
    pub width: usize,
    pub height: usize,
    pub tile_height: usize,
    /// Palette indices; only meaningful where `painted` is set.
    pub indices: Vec<u8>,
    /// 1 = pixel painted (opaque), 0 = transparent.
    pub painted: Vec<u8>,
}

impl PcmLayer {
    pub fn decode(payload: &[u8]) -> Result<Self> {
        let mut cursor = Cursor::new(payload);
        let height = cursor.u16()? as usize;
        let strips = cursor.u16()? as usize;
        let tile_height = cursor.u16()? as usize;
        if height == 0 || strips == 0 || tile_height == 0 {
            return Err(FormatError::Malformed {
                what: "pcm header",
                at: 0,
                reason: format!("height={height} strips={strips} tile={tile_height}"),
            });
        }
        let width = strips * STRIP_WIDTH;
        let groups = height.div_ceil(tile_height);

        let mut strip_off = Vec::with_capacity(strips);
        for _ in 0..strips {
            strip_off.push(cursor.u32()? as usize);
        }
        let mut tile_off: Vec<Vec<usize>> = Vec::with_capacity(strips);
        for _ in 0..strips {
            let mut offsets = Vec::with_capacity(groups.saturating_sub(1));
            for _ in 1..groups {
                offsets.push(cursor.u32()? as usize);
            }
            tile_off.push(offsets);
        }

        let data_start = cursor.pos();
        let mut indices = vec![0u8; width * height];
        let mut painted = vec![0u8; width * height];
        for strip in 0..strips {
            let base = data_start + strip_off[strip];
            for group in 0..groups {
                let tile_base = if group == 0 { base } else { base + tile_off[strip][group - 1] };
                let rows = tile_height.min(height - group * tile_height);
                let mut tile_cur = Cursor::at(payload, tile_base);
                for row in 0..rows {
                    let row_index = group * tile_height + row;
                    let at = tile_cur.pos();
                    Self::decode_row(&mut tile_cur, &mut indices, &mut painted, width, strip * STRIP_WIDTH, row_index)
                        .map_err(|cause| with_at(cause, at))?;
                }
            }
        }
        Ok(PcmLayer { width, height, tile_height, indices, painted })
    }

    // One row of a `.PCM` strip: the opcodes must cover EXACTLY 20
    // dwords, which is the row grammar in this module's docs and the
    // reason a bad layer fails at a byte offset instead of drawing wrong
    // (docs/rendering-and-camera.md, "BACKDROP / PARALLAX — the depth
    // drift is the level's own data").
    #[allow(clippy::too_many_lines)]
    fn decode_row(
        cursor: &mut Cursor<'_>,
        indices: &mut [u8],
        painted: &mut [u8],
        canvas_width: usize,
        strip_left: usize,
        row_index: usize,
    ) -> Result<()> {
        let mut covered = 0usize;
        // Paint pixel `pixel` of the dword at `covered`.
        macro_rules! paint {
            ($pixel:expr, $value:expr) => {{
                let across = strip_left + covered * 4 + $pixel;
                if across < canvas_width {
                    indices[row_index * canvas_width + across] = $value;
                    painted[row_index * canvas_width + across] = 1;
                }
            }};
        }
        loop {
            let at = cursor.pos();
            let raw_opcode = cursor.u8()?;
            // Opcodes 0x11..0x1f are the ordinary codes with the row-end
            // bit set; the row must land on exactly 20 dwords at that opcode.
            let end = raw_opcode >= 0x11;
            let opcode = if end { raw_opcode - 0x11 } else { raw_opcode };
            if opcode > 0x10 {
                return Err(FormatError::Malformed {
                    what: "pcm opcode",
                    at,
                    reason: format!("bad opcode {raw_opcode:02x}"),
                });
            }
            let fail_at = |reason: String| -> FormatError { FormatError::Malformed { what: "pcm row", at, reason } };
            match opcode {
                0 => {
                    let skip = cursor.u8()? as usize;
                    covered += skip;
                }
                1 => {
                    let value = cursor.u8()?;
                    paint!(3, value);
                    covered += 1;
                }
                2 | 4 | 8 => {
                    let pixel = match opcode {
                        2 => 2,
                        4 => 1,
                        _ => 0,
                    };
                    let value = cursor.u8()?;
                    paint!(pixel, value);
                    covered += 1;
                }
                // Multi-pixel opcodes: bit 0..3 of `opcode` select p3,p2,p1,p0;
                // which payload byte feeds each pixel is an explicit table.
                0x3 => {
                    let payload = cursor.bytes(3)?;
                    let (second, third) = (payload[1], payload[2]);
                    paint!(2, second);
                    paint!(3, third);
                    covered += 1;
                }
                0x5 | 0x6 | 0x7 | 0x9 | 0xa | 0xb | 0xc | 0xd | 0xe => {
                    let payload = cursor.bytes(3)?;
                    let (first, second, third) = (payload[0], payload[1], payload[2]);
                    let pixel_table: &[(usize, u8)] = match opcode {
                        0x5 => &[(1, first), (3, third)],
                        0x6 => &[(1, first), (2, second)],
                        0x7 => &[(1, first), (2, second), (3, third)],
                        0x9 => &[(0, first), (3, second)],
                        0xa => &[(0, first), (2, third)],
                        0xb => &[(0, first), (2, second), (3, third)],
                        0xc => &[(0, second), (1, third)],
                        0xd => &[(0, second), (1, third), (3, first)],
                        0xe => &[(0, first), (1, second), (2, third)],
                        _ => unreachable!(),
                    };
                    for &(pixel, value) in pixel_table {
                        paint!(pixel, value);
                    }
                    covered += 1;
                }
                0xf => {
                    let runs = cursor.u8()? as usize;
                    for _ in 0..runs {
                        for pixel in 0..4 {
                            let value = cursor.u8()?;
                            let across = strip_left + covered * 4 + pixel;
                            if across < canvas_width {
                                indices[row_index * canvas_width + across] = value;
                                painted[row_index * canvas_width + across] = 1;
                            }
                        }
                        covered += 1;
                    }
                }
                0x10 => {
                    let runs = cursor.u8()? as usize;
                    let first = cursor.u8()?;
                    let second = cursor.u8()?;
                    for _ in 0..runs {
                        paint!(0, first);
                        paint!(1, second);
                        paint!(2, first);
                        paint!(3, second);
                        covered += 1;
                    }
                }
                _ => unreachable!(),
            }
            // An opcode carrying the end bit closes the row: it must land the
            // row on exactly 20 dwords.
            if end {
                if covered != DWORDS_PER_ROW {
                    return Err(fail_at(format!(
                        "end-bit opcode at {at:02x} leaves {covered} of {DWORDS_PER_ROW} dwords"
                    )));
                }
                return Ok(());
            }
            if covered > DWORDS_PER_ROW {
                return Err(fail_at(format!("row covers more than {DWORDS_PER_ROW} dwords")));
            }
        }
    }
}

fn with_at(error: crate::FormatError, at: usize) -> crate::FormatError {
    match error {
        crate::FormatError::Truncated { want, at: _, have } => crate::FormatError::Truncated { want, at, have },
        other => other,
    }
}
