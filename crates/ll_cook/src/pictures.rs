//! Packing one legacy picture into one sheet PNG — the form every
//! bundle's art takes.
//!
//! Two packings, because the originals are two kinds of thing: a `.SEQ`
//! is a chain of frames, and it is packed as a horizontal strip, one
//! full source canvas per frame, so the anchor and mirror math stays
//! exact (docs/engine-conventions.md, "Sprite anchors are subtracted,
//! and two anchors are kept"); a `.PCX` or a `.PCM` is one whole
//! picture, and is a one-frame sheet.
//!
//! The level's actors keep the anchors the sprite bakers normalise — a
//! foot line, a water ring. Art that nothing places keeps the anchor the
//! record authored, in both fields: there is no body standing on a foot
//! line here, and inventing one would be a law of ours, not the data's.

use crate::cook::CookError;
use crate::manifest::{PointI32, SpriteFrame};
use ll_format::seq;

/// A picture, packed: its canvas and the frame boxes inside it.
pub(crate) struct Drawn {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub frames: Vec<SpriteFrame>,
}

/// A `.SEQ` as a strip, one full source canvas per frame.
pub(crate) fn seq_strip(blob: &seq::SeqBlob<'_>, name: &str, palette: &[[u8; 3]]) -> Result<Drawn, CookError> {
    let rendered = blob
        .frames()
        .iter()
        .map(|frame| blob.render(frame))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| CookError::Format { what: name.to_owned(), message: error.to_string() })?;
    let strip_width: usize = rendered.iter().map(|picture| picture.width).sum();
    let strip_height: usize = rendered.iter().map(|picture| picture.height).max().unwrap_or(0);
    let mut rgba = vec![0u8; strip_width * strip_height * 4];
    let mut frames = Vec::with_capacity(rendered.len());
    let mut strip_column = 0usize;
    for (picture, frame) in rendered.iter().zip(blob.frames()) {
        for row in 0..picture.height {
            for column in 0..picture.width {
                let src = row * picture.width + column;
                if picture.mask[src] == 0 {
                    continue;
                }
                let [red, green, blue] = palette[picture.indices[src] as usize];
                let dst = (row * strip_width + strip_column + column) * 4;
                rgba[dst..dst + 4].copy_from_slice(&[red, green, blue, 255]);
            }
        }
        frames.push(one(strip_column, 0, picture.width, picture.height, frame.anchor));
        strip_column += picture.width;
    }
    Ok(Drawn { width: strip_width, height: strip_height, rgba, frames })
}

/// One indexed picture — a decoded `.PCX` or `.PCM` — as a one-frame sheet.
pub(crate) fn whole(width: usize, height: usize, rgba: Vec<u8>) -> Drawn {
    Drawn { width, height, rgba, frames: vec![one(0, 0, width, height, None)] }
}

/// One frame box at its place in the packed canvas, carrying the anchor
/// the record authored (`None` — a whole picture, or a frame that writes
/// no anchor — is the origin).
pub(crate) fn one(left: usize, top: usize, width: usize, height: usize, anchor: Option<[i32; 2]>) -> SpriteFrame {
    let anchor =
        anchor.map_or(PointI32 { left: 0, top: 0 }, |authored| PointI32 { left: authored[0], top: authored[1] });
    SpriteFrame {
        left: left as u32,
        top: top as u32,
        width: width as u32,
        height: height as u32,
        // A whole bitmap is its cell: there is no smaller art to claim.
        ink: None,
        source_anchor: anchor,
        anchor,
        water_line: None,
    }
}
