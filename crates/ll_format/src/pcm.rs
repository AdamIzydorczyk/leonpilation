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
//! Row opcodes (op, then extra bytes; a dword paints up to 4 px p0..p3):
//!
//! ```text
//! 0      skip b1 dwords            1/2/4/8  single pixel p3/p2/p1/p0 = b1
//! 3 p2,p3   5 p1,p3   6 p1,p2   7 p1..p3  9 p0,p3  a p0,p2  b p0,p2,p3
//! c p0,p1   d p0,p1,p3            e p0,p1,p2          (each 4 bytes total)
//! f      copy b1 raw dwords        10  b1 dwords of pattern b2 b3 b2 b3
//! 11+    terminates the row (the opcode value is op-0x11 extra)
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
        let mut cur = Cursor::new(payload);
        let height = cur.u16()? as usize;
        let strips = cur.u16()? as usize;
        let tile_height = cur.u16()? as usize;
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
            strip_off.push(cur.u32()? as usize);
        }
        let mut tile_off: Vec<Vec<usize>> = Vec::with_capacity(strips);
        for _ in 0..strips {
            let mut t = Vec::with_capacity(groups.saturating_sub(1));
            for _ in 1..groups {
                t.push(cur.u32()? as usize);
            }
            tile_off.push(t);
        }

        let data_start = cur.pos();
        let mut indices = vec![0u8; width * height];
        let mut painted = vec![0u8; width * height];
        for s in 0..strips {
            let base = data_start + strip_off[s];
            for g in 0..groups {
                let tile_base = if g == 0 { base } else { base + tile_off[s][g - 1] };
                let rows = tile_height.min(height - g * tile_height);
                let mut tcur = Cursor::at(payload, tile_base);
                for r in 0..rows {
                    let y = g * tile_height + r;
                    let at = tcur.pos();
                    Self::decode_row(&mut tcur, &mut indices, &mut painted, width, s * STRIP_WIDTH, y)
                        .map_err(|e| with_at(e, at))?;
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
        cur: &mut Cursor<'_>,
        indices: &mut [u8],
        painted: &mut [u8],
        canvas_w: usize,
        x0: usize,
        y: usize,
    ) -> Result<()> {
        let mut covered = 0usize;
        // Paint pixel p of the dword at `covered`.
        macro_rules! paint {
            ($p:expr, $v:expr) => {{
                let x = x0 + covered * 4 + $p;
                if x < canvas_w {
                    indices[y * canvas_w + x] = $v;
                    painted[y * canvas_w + x] = 1;
                }
            }};
        }
        loop {
            let at = cur.pos();
            let raw_op = cur.u8()?;
            // Opcodes 0x11..0x1f are the ordinary codes with the row-end
            // bit set; the row must land on exactly 20 dwords at that op.
            let end = raw_op >= 0x11;
            let op = if end { raw_op - 0x11 } else { raw_op };
            if op > 0x10 {
                return Err(FormatError::Malformed {
                    what: "pcm opcode",
                    at,
                    reason: format!("bad opcode {raw_op:02x}"),
                });
            }
            let fail_at = |reason: String| -> FormatError {
                FormatError::Malformed { what: "pcm row", at, reason }
            };
            match op {
                0 => {
                    let b1 = cur.u8()? as usize;
                    covered += b1;
                }
                1 => {
                    let v = cur.u8()?;
                    paint!(3, v);
                    covered += 1;
                }
                2 | 4 | 8 => {
                    let p = match op {
                        2 => 2,
                        4 => 1,
                        _ => 0,
                    };
                    let v = cur.u8()?;
                    paint!(p, v);
                    covered += 1;
                }
                // Multi-pixel opcodes: bit 0..3 of `op` select p3,p2,p1,p0;
                // which payload byte feeds each pixel is an explicit table.
                0x3 => {
                    let b = cur.bytes(3)?;
                    let (b2, b3) = (b[1], b[2]);
                    paint!(2, b2);
                    paint!(3, b3);
                    covered += 1;
                }
                0x5 | 0x6 | 0x7 | 0x9 | 0xa | 0xb | 0xc | 0xd | 0xe => {
                    let b = cur.bytes(3)?;
                    let (b1, b2, b3) = (b[0], b[1], b[2]);
                    let pixel_table: &[(usize, u8)] = match op {
                        0x5 => &[(1, b1), (3, b3)],
                        0x6 => &[(1, b1), (2, b2)],
                        0x7 => &[(1, b1), (2, b2), (3, b3)],
                        0x9 => &[(0, b1), (3, b2)],
                        0xa => &[(0, b1), (2, b3)],
                        0xb => &[(0, b1), (2, b2), (3, b3)],
                        0xc => &[(0, b2), (1, b3)],
                        0xd => &[(0, b2), (1, b3), (3, b1)],
                        0xe => &[(0, b1), (1, b2), (2, b3)],
                        _ => unreachable!(),
                    };
                    for &(p, v) in pixel_table {
                        paint!(p, v);
                    }
                    covered += 1;
                }
                0xf => {
                    let b1 = cur.u8()? as usize;
                    for _ in 0..b1 {
                        for p in 0..4 {
                            let v = cur.u8()?;
                            let x = x0 + covered * 4 + p;
                            if x < canvas_w {
                                indices[y * canvas_w + x] = v;
                                painted[y * canvas_w + x] = 1;
                            }
                        }
                        covered += 1;
                    }
                }
                0x10 => {
                    let b1 = cur.u8()? as usize;
                    let b2 = cur.u8()?;
                    let b3 = cur.u8()?;
                    for _ in 0..b1 {
                        paint!(0, b2);
                        paint!(1, b3);
                        paint!(2, b2);
                        paint!(3, b3);
                        covered += 1;
                    }
                }
                _ => unreachable!(),
            }
            // An op carrying the end bit closes the row: it must land the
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

fn with_at(e: crate::FormatError, at: usize) -> crate::FormatError {
    match e {
        crate::FormatError::Truncated { want, at: _, have } => {
            crate::FormatError::Truncated { want, at, have }
        }
        other => other,
    }
}
