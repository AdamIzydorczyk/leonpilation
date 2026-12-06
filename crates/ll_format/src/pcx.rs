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
            return Err(FormatError::Truncated { want: HEADER_LEN + PALETTE_LEN, at: 0, have: payload.len() });
        }
        let mut cursor = Cursor::at(payload, 0);
        let manufacturer = cursor.u8()?;
        if manufacturer != 0x0A {
            return Err(FormatError::Malformed {
                what: "pcx header",
                at: 0,
                reason: format!("manufacturer byte {manufacturer:02x}, expected 0x0a"),
            });
        }
        let _version = cursor.u8()?;
        let _encoding = cursor.u8()?;
        let bpp = cursor.u8()?;
        if bpp != 8 {
            return Err(FormatError::Malformed {
                what: "pcx header",
                at: 3,
                reason: format!("bits-per-pixel {bpp}, expected 8"),
            });
        }
        let _x_min = cursor.u16()?;
        let _y_min = cursor.u16()?;
        let x_max = cursor.u16()? as usize;
        let y_max = cursor.u16()? as usize;
        let width = x_max + 1;
        let height = y_max + 1;
        // @12..16 aspect, @16..64 colormap, @64 palette info,
        // @65 planes, @66..68 bytes-per-line (stride).
        cursor.bytes(53)?;
        let planes = cursor.u8()?;
        let stride = cursor.u16()? as usize;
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
        let mut cursor = Cursor::at(payload, HEADER_LEN);
        let mut column = 0usize;
        let mut row = 0usize;
        // Decode until the rows are full; junk after the stream is ignored.
        while row < height && cursor.pos() < rle_end {
            let encoded = match cursor.u8() {
                Ok(byte) => byte,
                Err(_) => break, // ran into the palette region without more data
            };
            if cursor.pos() > rle_end {
                break;
            }
            let (count, single) =
                if encoded & 0xC0 == 0xC0 { (encoded as usize & 0x3F, None) } else { (1, Some(encoded)) };
            let shade = match single {
                Some(one) => one,
                None => cursor.u8()?,
            };
            for _ in 0..count {
                if column < width {
                    indices[row * width + column] = shade;
                }
                column += 1;
                if column == stride {
                    column = 0;
                    row += 1;
                }
            }
        }
        let mut palette = [0u8; PALETTE_LEN];
        palette.copy_from_slice(&payload[payload.len() - PALETTE_LEN..]);
        Ok(PcxImage { width, height, indices, palette })
    }
}
