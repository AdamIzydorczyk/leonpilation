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
pub(crate) fn seq_strip(blob: &seq::SeqBlob<'_>, name: &str, pal: &[[u8; 3]]) -> Result<Drawn, CookError> {
    let rendered = blob
        .frames()
        .iter()
        .map(|f| blob.render(f))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| CookError::Format { what: name.to_owned(), message: e.to_string() })?;
    let w: usize = rendered.iter().map(|r| r.width).sum();
    let h: usize = rendered.iter().map(|r| r.height).max().unwrap_or(0);
    let mut rgba = vec![0u8; w * h * 4];
    let mut frames = Vec::with_capacity(rendered.len());
    let mut x_off = 0usize;
    for (r, f) in rendered.iter().zip(blob.frames()) {
        for y in 0..r.height {
            for x in 0..r.width {
                let src = y * r.width + x;
                if r.mask[src] == 0 {
                    continue;
                }
                let [p, q, s] = pal[r.indices[src] as usize];
                let dst = (y * w + x_off + x) * 4;
                rgba[dst..dst + 4].copy_from_slice(&[p, q, s, 255]);
            }
        }
        frames.push(one(x_off, 0, r.width, r.height, f.anchor));
        x_off += r.width;
    }
    Ok(Drawn { width: w, height: h, rgba, frames })
}

/// One indexed picture — a decoded `.PCX` or `.PCM` — as a one-frame sheet.
pub(crate) fn whole(w: usize, h: usize, rgba: Vec<u8>) -> Drawn {
    Drawn { width: w, height: h, rgba, frames: vec![one(0, 0, w, h, None)] }
}

/// One frame box at its place in the packed canvas, carrying the anchor
/// the record authored (`None` — a whole picture, or a frame that writes
/// no anchor — is the origin).
pub(crate) fn one(x: usize, y: usize, w: usize, h: usize, anchor: Option<[i32; 2]>) -> SpriteFrame {
    let anchor = anchor.map_or(PointI32 { left: 0, top: 0 }, |a| PointI32 { left: a[0], top: a[1] });
    SpriteFrame {
        left: x as u32,
        top: y as u32,
        width: w as u32,
        height: h as u32,
        source_anchor: anchor,
        anchor,
        water_line: None,
    }
}
