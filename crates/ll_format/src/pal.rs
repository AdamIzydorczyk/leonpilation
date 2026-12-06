//! VGA palettes shipped as raw 768-byte records (e.g. a level's `*.PAL`).
//!
//! Two dialects occur in the shipped trees, byte-identical in size: 6-bit
//! triplets (all values 0..63) and full 8-bit triplets already scaled
//! (verified: the HD `ZAR.PAL` equals the `PLAN*.PCX` embedded palettes
//! byte for byte). [`parse`] detects the dialect by observed range and
//! scales only when every value fits 6-bit — a documented heuristic,
//! reported via [`Palette::scaled_from_6bit`].

use crate::error::{FormatError, Result};

pub const PALETTE_LEN: usize = 768;
pub const COLORS: usize = 256;

#[derive(Clone, Debug)]
pub struct Palette {
    pub rgb: [[u8; 3]; COLORS],
    /// True when the source values were 6-bit and got scaled to 8-bit.
    pub scaled_from_6bit: bool,
}

pub fn parse(raw: &[u8]) -> Result<Palette> {
    if raw.len() < PALETTE_LEN {
        return Err(FormatError::Truncated { want: PALETTE_LEN, at: 0, have: raw.len() });
    }
    let scaled_from_6bit = raw[..PALETTE_LEN].iter().all(|&value| value <= 63);
    let mut rgb = [[0u8; 3]; COLORS];
    for colour in 0..COLORS {
        for component in 0..3 {
            let value = raw[colour * 3 + component] as u32;
            rgb[colour][component] = if scaled_from_6bit { (value * 255 / 63) as u8 } else { value as u8 };
        }
    }
    Ok(Palette { rgb, scaled_from_6bit })
}
