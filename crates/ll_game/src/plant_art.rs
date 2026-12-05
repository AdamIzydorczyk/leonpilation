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

use std::collections::BTreeMap;

use image::RgbaImage;
use ll_cook::manifest::{Manifest, PlacedObject, PointI32, SpriteFrame};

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

/// One plant's grown surface: its drawn top edge, simplified to its
/// vertices, in world coordinates (y down).
#[derive(Debug, Clone)]
pub struct PlantArt {
    edge: Vec<(f32, f32)>,
}

impl PlantArt {
    /// Read one plant's grown picture. `pixels` answers a sheet NAME with
    /// its decoded bytes — the same image the renderer was handed, decoded
    /// once per sheet by the caller. `None` when there is nothing to
    /// follow: a fixture, a sheet this bundle does not carry, a frame that
    /// draws no branch. The engine then lays the line the record wrote
    /// (`gadgets::plant_surface`), which is all it has.
    pub fn measure(manifest: &Manifest, obj: &PlacedObject, pixels: &BTreeMap<String, RgbaImage>) -> Option<Self> {
        let grown = grown_state(manifest, obj)?;
        let sheet = manifest.sheets.iter().find(|s| s.name == grown.sheet)?;
        let frame: &SpriteFrame = sheet.frames.get(grown.frame as usize)?;
        let img = pixels.get(&sheet.name)?;
        let edge = top_edge(img, obj, frame);
        if edge.len() < 2 {
            return None;
        }
        let (from, to) = (edge.first()?.0, edge.last()?.0);
        if to - from < MIN_SPAN {
            return None;
        }
        Some(Self { edge: simplify(&edge, SIMPLIFY_PX) })
    }

    /// The surface as the terrain wants it: the drawn edge's vertices, in
    /// whole px — the units the level's own ground lines are written in.
    pub fn surface(&self) -> Vec<PointI32> {
        self.edge.iter().map(|(x, y)| PointI32 { x: x.round() as i32, y: y.round() as i32 }).collect()
    }
}

/// THE STATE A PLANT IS GROWN IN: the one its own `A_GROW` hands off to
/// (`[A_GROW] A_WAIT(1)=AC_BREAK_NEXT` in `JBRANCHR.MOV` and
/// `JBRANCHL.MOV`), and the picture it settles on is the grown shape the
/// level raised the lion up to. Not `A_GROW` itself: those rows are the
/// arm still coming out, and a surface that moved with them would be a
/// moving platform mid-grow.
fn grown_state<'a>(manifest: &Manifest, obj: &'a PlacedObject) -> Option<&'a ll_cook::manifest::ObjectAnim> {
    let grow = obj.anims.iter().find(|a| a.state == "A_GROW")?;
    let named = grow
        .transitions
        .iter()
        .find(|(_, c)| c == "AC_BREAK_NEXT")
        .and_then(|(t, _)| obj.anims.iter().find(|a| &a.state == t))
        .or_else(|| obj.anims.iter().find(|a| a.state == "A_WAIT"));
    // The frame the settled state draws is its own; a state whose rows name
    // another frame of the same sheet is not the grown shape yet.
    named.filter(|a| manifest.sheets.iter().any(|s| s.name == a.sheet))
}

/// Follow one frame's art down every column and take its upper edge: the
/// topmost inked run of each column the frame draws. Unlike a rope's line
/// there is nothing to follow by continuity — a branch is one solid blob
/// from its trunk to its leaves, and its upper edge is what a body's feet
/// rest on.
fn top_edge(img: &RgbaImage, obj: &PlacedObject, frame: &SpriteFrame) -> Vec<(f32, f32)> {
    // The renderer's own rule: a frame's pixel (0,0) stands at
    // `pos - source_anchor`, so the surface IS the picture, at the place
    // the picture is drawn — a re-cook that moves the art moves the
    // surface with it, and the walkway the level puts under this plant's
    // first frame meets it without anyone typing a number.
    let (ox, oy) = (obj.pos.x as f32 - frame.source_anchor.x as f32, obj.pos.y as f32 - frame.source_anchor.y as f32);
    let mut pts = Vec::new();
    for col in 0..frame.w {
        let (px, py) = (frame.x + col, frame.y);
        if px >= img.width() || py >= img.height() {
            break;
        }
        for row in 0..frame.h {
            if img.get_pixel(px, py + row).0[3] > INK {
                pts.push((ox + col as f32, oy + row as f32));
                break;
            }
        }
    }
    pts
}

/// Ramer-Douglas-Peucker: keep the endpoints and the point that stands
/// furthest from the line between them, until every kept run stands no
/// further than `tol` from the drawn edge.
fn simplify(pts: &[(f32, f32)], tol: f32) -> Vec<(f32, f32)> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let mut worst = 0.0f32;
    let mut at = 0usize;
    for (i, p) in pts.iter().enumerate().skip(1).take(pts.len() - 2) {
        let d = perpendicular(*p, a, b);
        if d > worst {
            worst = d;
            at = i;
        }
    }
    if worst <= tol {
        return vec![a, b];
    }
    let mut out = simplify(&pts[..=at], tol);
    out.extend(simplify(&pts[at..], tol).into_iter().skip(1));
    out
}

/// Distance from `p` to the segment `a→b`.
fn perpendicular(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    if len < f32::EPSILON {
        return ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    }
    ((p.0 - a.0) * dy - (p.1 - a.1) * dx).abs() / len
}
