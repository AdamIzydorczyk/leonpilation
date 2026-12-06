//! A roped spring's PICTURE, read as a surface — the line its art
//! actually draws, per frame, and where each of its deflections bends.
//!
//! WHY THIS IS A MODULE AND NOT A CONSTANT (2026-12-04, at ZARIA.02's
//! rope, the user: "bumping surface shouldnt by flat it should follow
//! the line shape(be lower), in cooked graphic there are 3 rope
//! deflection formats that should be different dependly of possition").
//! A rope is the one machine in this game whose surface is a PICTURE
//! and not a record: the `collision` line its record writes is a two-
//! point array, and its art draws something else. Measured off the
//! cooked sheet, at EVERY x of the span this engine throws from the
//! drawn rope hangs 17-24 px below that array, and its depth varies
//! along the span (y≈252 at x=625, y≈259 at x=725, y≈256 at x=775).
//! Standing the body on the array is what made the lion float above
//! his rope. So the surface is not authored here at all: it is read
//! from the same PNG bytes the renderer is handed, once, when the
//! bundle loads.
//!
//! WHAT IS READ.
//!
//! - `surface(state, frame, x)` — the upper edge of the rope as that
//!   frame draws it, at world `x`. The upper edge and not the centre:
//!   that is where a body's feet rest, and it is the edge every other
//!   reading of this art takes — `SPRING_START`/`SPRING_STOP` are
//!   pinned against the drawn top edge, and that edge's straightness
//!   across the record's last point is what licensed reading the
//!   authored line on to it (`gadgets::SPRING_STOP`). The frame asked
//!   for is the one the machine's OWN row clock is playing, so the
//!   surface the body stands on and the picture the player sees are
//!   one reading, not two that have to be kept in step.
//! - `bend(state)` — the x where that state's art bends DEEPEST under a
//!   weight. The record keys three deflections (`A_JUMP1/2/3` =
//!   `K_GEN1/2/3`) on three sheets and they are three different shapes:
//!   measured off the sheets, their deepest rows hang by 77, 76 and 78
//!   px with their centres of deflection at x≈701, 712 and 721. Which
//!   of the three a landing asks is therefore a position question, and
//!   `gadgets::spring_the_rope` answers it from these numbers rather
//!   than from a typed table.
//!
//! The walk is the one thin art supports: at each column the rope is
//! followed by CONTINUITY — the run of ink nearest the previous
//! column's centre is the same rope — which is what walks through a
//! tie blob's wrapping and the 1-2 px gaps between its rows (the same
//! reading of those blobs `the_ropes_spring_span_is_what_its_art_draws`
//! takes). Nothing here knows a rope's shape: no parabola, no sag
//! depth, no span, no per-format table.

use std::collections::BTreeMap;

use image::RgbaImage;
use ll_cook::manifest::{Manifest, ObjectAnim, PlacedObject, SpriteFrame};

/// A pixel belongs to the drawn rope when it is this opaque. The cooked
/// sheets are flat art with hard edges; the number only separates ink
/// from the transparency around it, and it is the threshold the span
/// pin already reads this art at.
const INK: u8 = 40;

/// The least a frame has to hang below the rest picture before this
/// module calls it a deflection. The drawn line is 5-7 px thick and its
/// own rows differ by a couple of px; the rest and recoil frames of the
/// same sheet differ by less than 3. The real bends here are 27-78 px.
pub(crate) const MIN_BEND: f32 = 8.0;

/// One frame's rope: its upper edge, sampled at every column the frame
/// draws one. World coordinates, y down.
#[derive(Debug, Clone)]
pub struct DrawnRow {
    edge: Vec<(f32, f32)>,
}

impl DrawnRow {
    /// The rope's upper edge at `x`: the columns the art drew, joined by
    /// the straight run between them. `None` outside what it drew — the
    /// frame that has no rope at this x gives this engine no surface.
    pub fn at(&self, at_across: f32) -> Option<f32> {
        if self.edge.is_empty() || at_across < self.edge[0].0 || at_across > self.edge[self.edge.len() - 1].0 {
            return None;
        }
        let next = self.edge.partition_point(|point| point.0 <= at_across);
        if next == 0 {
            return Some(self.edge[0].1);
        }
        if next >= self.edge.len() {
            return Some(self.edge[self.edge.len() - 1].1);
        }
        let (from_across, from_line) = self.edge[next - 1];
        let (to_across, to_line) = self.edge[next];
        if to_across == from_across {
            return Some(to_line);
        }
        Some(from_line + (to_line - from_line) * (at_across - from_across) / (to_across - from_across))
    }

    /// The x-range this frame drew.
    pub fn spans(&self) -> Option<(f32, f32)> {
        Some((self.edge.first()?.0, self.edge.last()?.0))
    }
}

/// One rope placement's pictures, read once from its own sheets.
#[derive(Debug, Default)]
pub struct RopeArt {
    /// `(the state's index in the placement's anims, a frame that state
    /// draws)` → the line that frame shows. Keyed by frame because the
    /// row clock names frames: this type has to answer the same
    /// question the draw path is answering at the same tick.
    rows: BTreeMap<(usize, usize), DrawnRow>,
    /// State index → the x where that state's art bends deepest, taken
    /// from its deepest row. A state that bends nowhere — a rest state,
    /// a recoil — has no entry: there is no place its art could be the
    /// answer to.
    bends: BTreeMap<usize, f32>,
}

impl RopeArt {
    /// Read one roped spring's pictures. `pixels` answers a sheet NAME
    /// with its decoded bytes — the same image the renderer was handed,
    /// decoded once per sheet by the caller. `None` when the placement
    /// draws no line at all: every test fixture is that case, and so is
    /// a record whose art gives nothing to follow. The engine then runs
    /// on the line the record wrote (`gadgets::line_under`), which is
    /// all it has.
    pub fn measure(manifest: &Manifest, object: &PlacedObject, pixels: &BTreeMap<String, RgbaImage>) -> Option<Self> {
        let rest = object.anims.first()?;
        let rest_row = drawn(manifest, pixels, object, rest, rest.frame as usize)?;
        let mut art = Self::default();
        art.rows.insert((0, rest.frame as usize), rest_row.clone());
        for (state, anim) in object.anims.iter().enumerate() {
            let frames =
                std::iter::once(anim.frame as usize).chain(anim.timeline.iter().map(|(row_frame, _, _)| *row_frame));
            for frame in frames {
                if art.rows.contains_key(&(state, frame)) {
                    continue;
                }
                if let Some(row) = drawn(manifest, pixels, object, anim, frame) {
                    art.rows.insert((state, frame), row);
                }
            }
            if let Some(at) = art.deepest_bend(state, &rest_row) {
                art.bends.insert(state, at);
            }
        }
        Some(art)
    }

    /// The line the machine's live state draws right now, at `x`.
    pub fn surface(&self, state: usize, frame: usize, at_across: f32) -> Option<f32> {
        self.rows.get(&(state, frame))?.at(at_across)
    }

    /// Where a state's art bends deepest, as world x.
    pub fn bend(&self, state: usize) -> Option<f32> {
        self.bends.get(&state).copied()
    }

    /// The whole drawn line of one frame — for the picture pin, which
    /// asks what a frame shows.
    pub fn row(&self, state: usize, frame: usize) -> Option<&DrawnRow> {
        self.rows.get(&(state, frame))
    }

    /// The centre of a state's deflection below the rest picture, taken
    /// at the row that hangs deepest, weighted by how far each column
    /// moved. The knots do not move, so they carry no weight and the
    /// centre lands on the part of the line that does.
    fn deepest_bend(&self, state: usize, rest: &DrawnRow) -> Option<f32> {
        let mut best: Option<(f32, f32)> = None;
        for ((state_, _), row) in self.rows.iter() {
            if *state_ != state {
                continue;
            }
            let (Some((from, to)), Some((_, _))) = (row.spans(), rest.spans()) else { continue };
            let (mut weight, mut moment, mut peak) = (0.0f32, 0.0f32, 0.0f32);
            for across in from as i32..=to as i32 {
                let across = across as f32;
                let (Some(drew), Some(now)) = (row.at(across), rest.at(across)) else { continue };
                let down = drew - now;
                peak = peak.max(down);
                if down > 0.0 {
                    weight += down;
                    moment += across * down;
                }
            }
            if peak <= MIN_BEND || weight <= 0.0 {
                continue;
            }
            if best.is_none_or(|(settled_peak, _)| peak > settled_peak) {
                best = Some((peak, moment / weight));
            }
        }
        best.map(|(_, at)| at)
    }
}

/// Follow one frame's rope across its columns and return its upper edge.
/// The first inked column takes its topmost run — a rope's left end is
/// its tie, and nothing but the rope is drawn above it — and from there
/// the run nearest the previous column's centre is the same rope, which
/// is what walks through a tie blob and out the other side.
fn drawn(
    manifest: &Manifest,
    pixels: &BTreeMap<String, RgbaImage>,
    object: &PlacedObject,
    anim: &ObjectAnim,
    frame: usize,
) -> Option<DrawnRow> {
    let sheet = manifest.sheets.iter().find(|listed| listed.name == anim.sheet)?;
    let sheet_frame: &SpriteFrame = sheet.frames.get(frame)?;
    let image = pixels.get(&sheet.name)?;
    // The renderer's own rule (docs/engine-conventions.md §Sprite
    // anchors are subtracted): a frame's pixel (0,0) stands at
    // `pos - source_anchor`. Every world number here comes from that,
    // so the surface IS the picture, at the place the picture is drawn:
    // a re-cook that moves the art moves the surface with it.
    let (origin_across, origin_line) =
        (object.pos.left - sheet_frame.source_anchor.left, object.pos.top - sheet_frame.source_anchor.top);
    let mut edge: Vec<(f32, f32)> = Vec::new();
    let mut prev: Option<i32> = None;
    for col in 0..sheet_frame.width {
        let (pixel_left, pixel_top) = (sheet_frame.left + col, sheet_frame.top);
        if pixel_left >= image.width() || pixel_top >= image.height() {
            break;
        }
        let mut runs: Vec<(i32, i32)> = Vec::new();
        let mut row = 0u32;
        while row < sheet_frame.height {
            if ink(image, pixel_left, pixel_top + row) {
                let start = row;
                while row + 1 < sheet_frame.height && ink(image, pixel_left, pixel_top + row + 1) {
                    row += 1;
                }
                runs.push((start as i32, row as i32));
            }
            row += 1;
        }
        if runs.is_empty() {
            continue;
        }
        let run = match prev {
            None => runs[0],
            Some(was) => *runs
                .iter()
                .min_by_key(|(run_start, run_end)| (run_start + run_end - 2 * was).abs())
                .expect("a column with ink has a run"),
        };
        prev = Some((run.0 + run.1) / 2);
        edge.push(((origin_across + col as i32) as f32, (origin_line + run.0) as f32));
    }
    if edge.is_empty() { None } else { Some(DrawnRow { edge }) }
}

/// Whether one pixel of an uploaded sheet is part of the art.
fn ink(image: &RgbaImage, pixel_left: u32, pixel_top: u32) -> bool {
    image.get_pixel(pixel_left, pixel_top).0[3] > INK
}
