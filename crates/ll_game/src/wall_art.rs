//! A `SOLID` word's PICTURE, read as the faces it stands — the side edges
//! a plant, rock or stone actually draws, stepped down the height of its
//! own art, in world coordinates.
//!
//! WHY THIS IS A MODULE AND NOT A BOX (2026-12-14, at the owner's window,
//! ENA.03's opening: the coral at (305,610) was "too thick" and he could
//! not reach the reins the level hangs inside it). The face law of
//! 2026-12-12 stood the two side faces of the state's picture BOX. Measured
//! off the shipped sheet that box is not the plant: `aniback_krzak` is 166 px
//! wide and draws coral 44-79 px wide at the lion's line — at foot 500 the
//! ink runs x=265..329 while the faces stood x=209 and x=375, so a body was
//! stopped 57-68 px of open water short of anything he can see. The box is
//! the frame the artist was handed, not the shape in it; the same reading of
//! `skala_0001` gives faces at x=1807..1945 around rock drawn at
//! x=1866..1907. The thickness is what the owner is objecting to, and the
//! picture is what says how thick it should be.
//!
//! So the faces are read from the picture, the way `plant_art` reads a
//! grown branch's surface, `rope_art` a roped line, and `layer_art` the
//! faces a painted layer stands: for every row of the state's frame, the
//! outermost ink on each side; a face speaks for the run of rows whose edge
//! stays within `EDGE_TOL` of it, and no face speaks for more than
//! `MAX_SPAN` rows. Nothing here knows a plant's or a rock's shape: no
//! per-placement table, no offset, no per-family exception. Where the art
//! gives nothing to read — a test fixture, a sheet this bundle does not
//! carry — the caller stands the box it has always stood (`gadgets::
//! wall_faces`), which is all it has.
//!
//! THE SHAPE THIS KEEPS: the wall stays as TALL as the picture. The plant's
//! faces still begin at its topmost ink (y=206) and still reach its foot
//! (y=611), below the line a body stands on at the sand, so the opening at
//! ENA.03 is
//! still crossed over the top and still paid for at the school the level
//! hung there — the owner's own condition on this change ("the wall can be
//! as thin as possible, but it should be tall enough that the oysters can't
//! be easily bypassed", 2026-12-14). Only the thickness moves, and it moves
//! to what was drawn.

use std::collections::BTreeMap;

use image::RgbaImage;
use ll_format::manifest::{Manifest, ObjectAnim, PlacedObject, SpriteFrame};

use crate::{lion, terrain::Wall};

/// A pixel belongs to the drawn picture when it is this opaque — the same
/// ink threshold `plant_art`, `rope_art` and `layer_art` read their art at.
const INK: u8 = 40;

/// The most a face may stand outside the edge the picture draws before the
/// face steps in with it, in px. Measured off ENA.03's coral: its edge
/// jitters 1-10 px from row to row where the fronds overlap the stem and
/// steps 10-40 px where the silhouette really narrows. A face that keeps the
/// drawn edge within 8 px is the drawn edge for every question a 64 px body
/// asks it, and it is the difference between eight faces down a plant and
/// four hundred.
const EDGE_TOL: f32 = 8.0;

/// The tallest run one face may speak for, in rows — a body's own height
/// (`lion::BODY_TOP`). A longer run would let the widest point of the
/// picture wall water a body never meets: the coral's base spreads east to
/// x=374 in its last buried rows, and an unbounded run would stand that face
/// over the 128 rows above it, which is the thickness this module exists to
/// take away.
const MAX_SPAN: usize = lion::BODY_TOP as usize;

/// Which side of the picture a run of rows is being read for. The two sides
/// are one walk with the directions exchanged: the west face steps in when
/// the edge moves EAST past the tolerance, the east face when it moves WEST.
#[derive(Clone, Copy)]
enum Side {
    West,
    East,
}

/// One placement's faces, by state NAME — the name the row machine hands
/// `reface_wall` and the name a state boundary is logged by. A state that
/// draws nothing to stand has no entry.
#[derive(Debug, Clone, Default)]
pub struct WallArt {
    faces: BTreeMap<String, Vec<Wall>>,
}

impl WallArt {
    /// Read one placement's pictures. `pixels` answers a sheet NAME with its
    /// decoded bytes — the same image the renderer was handed, decoded once
    /// per sheet by the caller. Every state that writes the `SOLID` word is
    /// read at the frame that state names: the same picture
    /// `gadgets::state_box` draws and has always asked its physics of.
    /// `None` when there is nothing to read: a fixture, a sheet this bundle
    /// does not carry, a state that draws no ink. The engine then stands the
    /// box, as it did before this module existed.
    pub fn measure(manifest: &Manifest, object: &PlacedObject, pixels: &BTreeMap<String, RgbaImage>) -> Option<Self> {
        let mut art = Self::default();
        for anim in &object.anims {
            if crate::mechanics::solid_word(anim.solid.as_deref()) != Some(true) || art.faces.contains_key(&anim.state)
            {
                continue;
            }
            let (Some(sheet), Some(image)) =
                (manifest.sheets.iter().find(|listed| listed.name == anim.sheet), pixels.get(&anim.sheet))
            else {
                continue;
            };
            let Some(frame) = sheet.frames.get(anim.frame as usize) else {
                continue;
            };
            let faces = drawn_faces(object, anim, frame, image);
            if !faces.is_empty() {
                art.faces.insert(anim.state.clone(), faces);
            }
        }
        (!art.faces.is_empty()).then_some(art)
    }

    /// The faces the state named `state` draws, in world coordinates.
    pub fn faces_for(&self, state: &str) -> Option<&[Wall]> {
        self.faces.get(state).map(Vec::as_slice)
    }
}

/// The two side faces one frame draws. The frame is placed by the
/// renderer's own rule — `frame_box`, anchors subtracted, mirroring
/// followed — so the faces ARE the picture where the picture is drawn, and a
/// re-cook that moves the art moves the wall with it.
fn drawn_faces(object: &PlacedObject, anim: &ObjectAnim, frame: &SpriteFrame, image: &RgbaImage) -> Vec<Wall> {
    let (left, top, right, _) = crate::frame_box(object.pos, frame, anim.mirrored);
    // The outer ink edge of every row the frame draws. A pixel at column c
    // covers `left + c .. left + c + 1`, and a mirrored frame covers the same
    // width read backwards. The face stands on the pixel's OUTER boundary:
    // never inside the ink it stands for.
    let mut west = vec![None; frame.height as usize];
    let mut east = vec![None; frame.height as usize];
    for row in 0..frame.height {
        for col in 0..frame.width {
            let (pixel_left, pixel_top) = (frame.left + col, frame.top + row);
            if pixel_left >= image.width() || pixel_top >= image.height() {
                continue;
            }
            if image.get_pixel(pixel_left, pixel_top).0[3] <= INK {
                continue;
            }
            let (from, to) = if anim.mirrored {
                (right - col as f32 - 1.0, right - col as f32)
            } else {
                (left + col as f32, left + col as f32 + 1.0)
            };
            let at = row as usize;
            west[at] = Some(west[at].map_or(from, |edge: f32| edge.min(from)));
            east[at] = Some(east[at].map_or(to, |edge: f32| edge.max(to)));
        }
    }
    let mut faces = side_faces(&west, Side::West, top);
    faces.extend(side_faces(&east, Side::East, top));
    faces
}

/// The walk both sides take: one face per run of rows whose edge stays
/// within `EDGE_TOL` of it, and no face over `MAX_SPAN` rows. A row that
/// draws nothing ends the run — nothing drawn, nothing to stand. An OUTWARD
/// excursion of the edge is covered by the run it falls in, so a face never
/// stands inside the picture it guards; an INWARD step of more than
/// `EDGE_TOL` ends the run and starts the next one, and that is what makes
/// the wall narrow where the picture narrows — the stem.
fn side_faces(edges: &[Option<f32>], side: Side, origin_line: f32) -> Vec<Wall> {
    let mut faces = Vec::new();
    let mut run: Option<(usize, f32)> = None;
    // The past-the-end row closes whatever is open, exactly as a blank row
    // does: `bottom` is the first row a face does NOT stand for.
    for (row, edge) in edges.iter().copied().enumerate().chain(std::iter::once((edges.len(), None))) {
        let Some((start, face)) = run else {
            if let Some(edge) = edge {
                run = Some((row, edge));
            }
            continue;
        };
        let Some(edge) = edge else {
            faces.push(face_at(face, origin_line, start, row));
            run = None;
            continue;
        };
        let stepped_in = match side {
            Side::West => edge - face > EDGE_TOL,
            Side::East => face - edge > EDGE_TOL,
        };
        if stepped_in || row - start >= MAX_SPAN {
            faces.push(face_at(face, origin_line, start, row));
            run = Some((row, edge));
        } else {
            let covered = match side {
                Side::West => face.min(edge),
                Side::East => face.max(edge),
            };
            run = Some((start, covered));
        }
    }
    faces
}

/// One face, placed: its band is the rows it speaks for, its across is the
/// outermost ink of those rows.
fn face_at(face: f32, origin_line: f32, start: usize, end: usize) -> Wall {
    Wall { face, top: origin_line + start as f32, bottom: origin_line + end as f32 }
}
