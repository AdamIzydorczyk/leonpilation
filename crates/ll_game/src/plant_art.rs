//! A grown plant's PICTURE, read as the surface it lays — the top edge its
//! grown branch actually draws, in world coordinates.
//!
//! WHY THIS IS A MODULE AND NOT A CONSTANT (2026-12-05, at ZARIA.02's
//! three `JBRANCH` plants, the user: "first branch is penetrable is
//! imposible to walk on it from tree, should be solid", "on second branch
//! when lion walk from branch back to tree it falls so it seem be partly
//! penetrable", "same issue when lion try walk back to tree from third
//! branch on the top, its fall down"). The engine had been laying the
//! `collide` polyline each placement carries. Measured off the same sheets
//! the renderer is handed, that line is NOT the branch the player sees:
//!
//! - the two `jbranchs` plants at (1140,440) and (1138,275) draw their arm
//!   along the same span their record names, 18-25 px ABOVE it, and their
//!   west end stands exactly on the level's own ground line — (1147,435)
//!   for the one, (1145,269) for the other. Laying the record's line is
//!   what put a 20 px step between the level's ground and the branch, so
//!   walking back to the ground the branch grew out of dropped him;
//! - the `jbranch` plant at (1308,575) draws its arm WEST of its anchor
//!   (x 1189..1308, its top edge running 549 down to 572, where the
//!   level's walkway stands at 569) while its record's line runs EAST of
//!   that same anchor, over open air. The branch the player can see is the
//!   one he cannot walk on.
//!
//! So the surface a grown plant lays is read from the picture it settles
//! into, the same way `rope_art` reads a roped spring's line: one point per
//! column of the frame, the topmost ink in it, world-placed by the
//! renderer's own anchor rule (`docs/engine-conventions.md` §Sprite anchors
//! are subtracted). Nothing here knows a branch's shape: no per-placement
//! table, no offset, no mirror flag. The record's `collide` line stays what
//! a plant with no measurable picture falls back on — every test fixture,
//! and any bundle whose art this repository does not carry.
//!
//! The same sheets answer a second question, asked on 2026-12-05: "bouncable
//! branches shoud make posible throw up not only at part on end of branch
//! close leafs, from middle of branch to end should make bounce", then "first
//! lowest branch should be bouncable from middle to end, two shorter should
//! be bouncable on whole surface". A branch throws where its picture bends,
//! and the throw's own frames (`[A_WAIT] A_JUMP(1)=K_GEN2`) draw exactly
//! that: the arm moving down from near its root to its tip. `spring_span`
//! reads the run, so the long plant at (1308,575) throws over the part its
//! art moves (x 1190..1293) and not over the 15 px its art holds still at
//! the tree, while the short plants throw over all but the px where they are
//! joined to the level's own ground.

use std::collections::BTreeMap;

use image::RgbaImage;
use ll_format::manifest::{Manifest, PlacedObject, PointI32, SpriteFrame};

/// A pixel belongs to the drawn branch when it is this opaque — the same
/// ink threshold `rope_art` reads its rope at.
const INK: u8 = 40;

/// The most a simplified surface may stand from the drawn edge, in px. The
/// art's own edge steps 1-3 px between columns where leaves overlap the
/// arm; a body's feet follow any surface within one step (`lion::STEP_TOL`,
/// 12 px), so a line that keeps the drawn edge within 1.5 px is the drawn
/// edge for every question the engine asks it — and one segment per
/// handful of columns instead of one per column is what keeps the terrain's
/// ground list the size the level wrote it.
const SIMPLIFY_PX: f32 = 1.5;

/// The shortest span this module will call a surface. A stub of a few px is
/// a broken picture, not a platform: the caller falls back to the record.
const MIN_SPAN: f32 = 24.0;

/// The least the throw's picture must move the resting surface for this
/// module to call it a bend. 1 px: the sheets draw the arm moving by tens of
/// px where it throws and by nothing where it is joined to the tree, so the
/// number only has to stay above the sheet's own 1 px drawing noise.
const MIN_BEND: f32 = 1.0;

/// One plant's grown surface: its drawn top edge, simplified to its
/// vertices, in world coordinates (y down) — and the part of that surface
/// its own throw picture bends.
#[derive(Debug, Clone)]
pub struct PlantArt {
    edge: Vec<(f32, f32)>,
    bend: Option<(f32, f32)>,
}

impl PlantArt {
    /// Read one plant's grown picture. `pixels` answers a sheet NAME with
    /// its decoded bytes — the same image the renderer was handed, decoded
    /// once per sheet by the caller. `None` when there is nothing to
    /// follow: a fixture, a sheet this bundle does not carry, a frame that
    /// draws no branch. The engine then lays the line the record wrote
    /// (`gadgets::plant_surface`), which is all it has.
    pub fn measure(manifest: &Manifest, object: &PlacedObject, pixels: &BTreeMap<String, RgbaImage>) -> Option<Self> {
        let grown = grown_state(manifest, object)?;
        let sheet = manifest.sheets.iter().find(|listed| listed.name == grown.sheet)?;
        let frame: &SpriteFrame = sheet.frames.get(grown.frame as usize)?;
        let image = pixels.get(&sheet.name)?;
        let edge = top_edge(image, object, frame);
        if edge.len() < 2 {
            return None;
        }
        let (from, to) = (edge.first()?.0, edge.last()?.0);
        if to - from < MIN_SPAN {
            return None;
        }
        let edge = simplify(&edge, SIMPLIFY_PX);
        let bend = bend_span(manifest, object, pixels, &edge);
        Some(Self { edge, bend })
    }

    /// The surface as the terrain wants it: the drawn edge's vertices, in
    /// whole px — the units the level's own ground lines are written in.
    pub fn surface(&self) -> Vec<PointI32> {
        self.edge
            .iter()
            .map(|(across, line)| PointI32 { left: across.round() as i32, top: line.round() as i32 })
            .collect()
    }

    /// THE PART OF THE SURFACE THAT THROWS — `(west, east)` in world px,
    /// read from the plant's own throw picture: the widest run where its
    /// `A_JUMP` frames draw the arm BELOW the surface it rests on, joined
    /// over the rows of its own gesture. A branch is fixed at the tree and
    /// free at its end, and its art draws exactly that: the ZARIA.02 plant
    /// at (1308,575) bends from x=1190 to x=1293 of the 1189..1308 it lays
    /// — the root end, where the level's own walkway stands, does not move —
    /// while the short plants at (1140,440) and (1138,275) bend from x=1149
    /// and x=1147 to their far tips. `None` when its art draws no throw
    /// (`A_JUMP` absent or not in this bundle): the caller asks the whole
    /// surface, as it did before the bend was read.
    pub fn spring_span(&self) -> Option<(f32, f32)> {
        self.bend
    }
}

/// THE STATE A THROWN LION ASKS: the one the plant's settled state keys to
/// the spring's own condition — `[A_WAIT] A_JUMP(1)=K_GEN2` in both of this
/// game's `JBRANCH` records, the same line `gadgets::spring_the_jump`
/// answers. Named, never assumed: a record that spells the ask differently
/// or draws no such state simply has no measured bend.
fn throw_state<'a>(
    manifest: &Manifest,
    object: &'a PlacedObject,
    grown: &ll_format::manifest::ObjectAnim,
) -> Option<&'a ll_format::manifest::ObjectAnim> {
    let named = grown
        .transitions
        .iter()
        .find(|(_, command)| command == "K_GEN2")
        .and_then(|(target, _)| object.anims.iter().find(|listed| &listed.state == target))?;
    // A mirrored frame's ink does not stand where its box does, and a sheet
    // this bundle does not carry has nothing to read: either way there is no
    // bend to measure, and the caller asks the whole surface.
    (!named.mirrored && manifest.sheets.iter().any(|sheet| sheet.name == named.sheet)).then_some(named)
}

/// The run of the resting surface the throw's picture moves down, joined
/// over every row of that gesture. See `PlantArt::spring_span`.
fn bend_span(
    manifest: &Manifest,
    object: &PlacedObject,
    pixels: &BTreeMap<String, RgbaImage>,
    edge: &[(f32, f32)],
) -> Option<(f32, f32)> {
    let grown = grown_state(manifest, object)?;
    let throw_at = throw_state(manifest, object, grown)?;
    let sheet = manifest.sheets.iter().find(|listed| listed.name == throw_at.sheet)?;
    let image = pixels.get(&sheet.name)?;
    let surface_at = |across: f32| {
        edge.windows(2).find_map(|segment| {
            let (from, to) = (segment[0], segment[1]);
            if from.0 == to.0 || across < from.0.min(to.0) || across > from.0.max(to.0) {
                return None;
            }
            let fraction = (across - from.0) / (to.0 - from.0);
            Some(from.1 + (to.1 - from.1) * fraction)
        })
    };
    let mut span: Option<(f32, f32)> = None;
    for (frame_no, _, _) in &throw_at.timeline {
        let Some(frame) = sheet.frames.get(*frame_no) else { continue };
        let mut run: Option<(f32, f32)> = None;
        for (across, line) in top_edge(image, object, frame) {
            if line - surface_at(across).unwrap_or(f32::MAX) >= MIN_BEND {
                match run {
                    Some((west, _)) => run = Some((west, across)),
                    None => run = Some((across, across)),
                }
            }
        }
        if let Some((west, east)) = run {
            match &mut span {
                Some((span_west, span_east)) => {
                    *span_west = span_west.min(west);
                    *span_east = span_east.max(east);
                }
                None => span = Some((west, east)),
            }
        }
    }
    span
}

/// THE STATE A PLANT IS GROWN IN: the one its own `A_GROW` hands off to
/// (`[A_GROW] A_WAIT(1)=AC_BREAK_NEXT` in `JBRANCHR.MOV` and
/// `JBRANCHL.MOV`), and the picture it settles on is the grown shape the
/// level raised the lion up to. Not `A_GROW` itself: those rows are the
/// arm still coming out, and a surface that moved with them would be a
/// moving platform mid-grow.
fn grown_state<'a>(manifest: &Manifest, object: &'a PlacedObject) -> Option<&'a ll_format::manifest::ObjectAnim> {
    let grow = object.anims.iter().find(|listed| listed.state == "A_GROW")?;
    let named = grow
        .transitions
        .iter()
        .find(|(_, command)| command == "AC_BREAK_NEXT")
        .and_then(|(target, _)| object.anims.iter().find(|listed| &listed.state == target))
        .or_else(|| object.anims.iter().find(|listed| listed.state == "A_WAIT"));
    // The frame the settled state draws is its own; a state whose rows name
    // another frame of the same sheet is not the grown shape yet.
    named.filter(|settled| manifest.sheets.iter().any(|sheet| sheet.name == settled.sheet))
}

/// Follow one frame's art down every column and take its upper edge: the
/// topmost inked run of each column the frame draws. Unlike a rope's line
/// there is nothing to follow by continuity — a branch is one solid blob
/// from its trunk to its leaves, and its upper edge is what a body's feet
/// rest on.
fn top_edge(image: &RgbaImage, object: &PlacedObject, frame: &SpriteFrame) -> Vec<(f32, f32)> {
    // The renderer's own rule: a frame's pixel (0,0) stands at
    // `pos - source_anchor`, so the surface IS the picture, at the place
    // the picture is drawn — a re-cook that moves the art moves the
    // surface with it, and the walkway the level puts under this plant's
    // first frame meets it without anyone typing a number.
    let (origin_across, origin_line) = (
        object.pos.left as f32 - frame.source_anchor.left as f32,
        object.pos.top as f32 - frame.source_anchor.top as f32,
    );
    let mut edge_points = Vec::new();
    for col in 0..frame.width {
        let (pixel_left, pixel_top) = (frame.left + col, frame.top);
        if pixel_left >= image.width() || pixel_top >= image.height() {
            break;
        }
        for row in 0..frame.height {
            if image.get_pixel(pixel_left, pixel_top + row).0[3] > INK {
                edge_points.push((origin_across + col as f32, origin_line + row as f32));
                break;
            }
        }
    }
    edge_points
}

/// Ramer-Douglas-Peucker: keep the endpoints and the point that stands
/// furthest from the line between them, until every kept run stands no
/// further than `tolerance` from the drawn edge.
fn simplify(points: &[(f32, f32)], tolerance: f32) -> Vec<(f32, f32)> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut worst = 0.0f32;
    let mut at = 0usize;
    for (index, point) in points.iter().enumerate().skip(1).take(points.len() - 2) {
        let distance = perpendicular(*point, first, last);
        if distance > worst {
            worst = distance;
            at = index;
        }
    }
    if worst <= tolerance {
        return vec![first, last];
    }
    let mut kept = simplify(&points[..=at], tolerance);
    kept.extend(simplify(&points[at..], tolerance).into_iter().skip(1));
    kept
}

/// Distance from `point` to the segment `from`→`to`.
fn perpendicular(point: (f32, f32), from: (f32, f32), to: (f32, f32)) -> f32 {
    let (run_across, run_line) = (to.0 - from.0, to.1 - from.1);
    let length = (run_across * run_across + run_line * run_line).sqrt();
    if length < f32::EPSILON {
        return ((point.0 - from.0).powi(2) + (point.1 - from.1).powi(2)).sqrt();
    }
    ((point.0 - from.0) * run_line - (point.1 - from.1) * run_across).abs() / length
}
