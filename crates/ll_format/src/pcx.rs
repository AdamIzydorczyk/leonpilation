//! Standard 8-bit RLE PCX images as shipped in the containers.
//!
//! Verified decode rule for the game's files: standard 128-byte PCX header,
//! RLE data starts at offset 128, the VGA palette is the LAST 768 bytes of
//! the payload (no `0x0C` trailer marker), a few junk bytes may trail the
//! RLE stream and are never reached. Rows are counted at the declared
//! byte-per-line stride (even-padded), and only the first `w` bytes of each
//! row are kept.

use crate::byte::Cursor;
use crate::error::{FormatError, Result};

pub const HEADER_LEN: usize = 128;
pub const PALETTE_LEN: usize = 768;

#[derive(Clone, Debug)]
pub struct PcxImage {
    pub width: usize,
    pub height: usize,
    /// 8-bit palette indices, row-major, `width * height`.
    pub indices: Vec<u8>,
    /// RGB triplet bytes (768), straight from the payload tail.
    pub palette: [u8; PALETTE_LEN],
}

impl PcxImage {
    pub fn decode(payload: &[u8]) -> Result<Self> {
        if payload.len() < HEADER_LEN + PALETTE_LEN {
            return Err(FormatError::Truncated {
                want: HEADER_LEN + PALETTE_LEN,
                at: 0,
                have: payload.len(),
            });
        }
        let mut cur = Cursor::at(payload, 0);
        let manufacturer = cur.u8()?;
        if manufacturer != 0x0A {
            return Err(FormatError::Malformed {
                what: "pcx header",
                at: 0,
                reason: format!("manufacturer byte {manufacturer:02x}, expected 0x0a"),
            });
        }
        let _version = cur.u8()?;
        let _encoding = cur.u8()?;
        let bpp = cur.u8()?;
        if bpp != 8 {
            return Err(FormatError::Malformed {
                what: "pcx header",
                at: 3,
                reason: format!("bits-per-pixel {bpp}, expected 8"),
            });
        }
        let _x_min = cur.u16()?;
        let _y_min = cur.u16()?;
        let x_max = cur.u16()? as usize;
        let y_max = cur.u16()? as usize;
        let width = x_max + 1;
        let height = y_max + 1;
        // @12..16 aspect, @16..64 colormap, @64 palette info,
        // @65 planes, @66..68 bytes-per-line (stride).
        cur.bytes(53)?;
        let planes = cur.u8()?;
        let stride = cur.u16()? as usize;
        if planes != 1 {
            return Err(FormatError::Malformed {
                what: "pcx header",
                at: 65,
                reason: format!("planes={planes}, expected 1"),
            });
        }

        if stride < width || width == 0 || height == 0 {
            return Err(FormatError::OutOfRange {
                what: "pcx dimensions",
                at: 4,
                value: (width * 0x1_0000 + height) as i64,
            });
        }

        let rle_end = payload.len() - PALETTE_LEN;
        let mut indices = vec![0u8; width * height];
        let mut cur = Cursor::at(payload, HEADER_LEN);
        let mut x = 0usize;
        let mut y = 0usize;
        // Decode until the rows are full; junk after the stream is ignored.
        while y < height && cur.pos() < rle_end {
            let n = if cur.remaining() > rle_end - cur.pos() {
                rle_end - cur.pos()
            } else {
                cur.remaining()
            };
            let _ = n;
            let byte = match cur.u8() {
                Ok(b) => b,
                Err(_) => break, // ran into the palette region without more data
            };
            if cur.pos() > rle_end {
                break;
            }
            let (count, single) = if byte & 0xC0 == 0xC0 {
                (byte as usize & 0x3F, None)
            } else {
                (1, Some(byte))
            };
            let value = match single {
                Some(v) => v,
                None => cur.u8()?,
            };
            for _ in 0..count {
                if x < width {
                    indices[y * width + x] = value;
                }
                x += 1;
                if x == stride {
                    x = 0;
                    y += 1;
                }
            }
        }
        let mut palette = [0u8; PALETTE_LEN];
        palette.copy_from_slice(&payload[payload.len() - PALETTE_LEN..]);
        Ok(PcxImage { width, height, indices, palette })
    }
}
