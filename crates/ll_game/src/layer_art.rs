//! The level's FIRST backdrop layer, read as the ground it paints: the
//! top edge its picture actually draws, in world coordinates.
//!
//! WHY THIS IS A MODULE AND NOT A CONSTANT (2026-12-07, at RAN.01, the
//! user: "not all volcanos are solid … all first layer should be solid",
//! with a picture of the balloon standing inside a painted cone). The
//! volcano law (`level_build::volcano_bodies`) made the eruption's own
//! placements bodies, and it is right as far as it goes — but RAN.01's
//! sky is not built out of volcano placements. It is built out of
//! `plan1.png`: one 3200×400 picture, tiled nine times across the
//! level's 28 880 px, drawn at the world's own pace (`speed=100,100`,
//! which is what makes it part of the world rather than parallax). Its
//! flat plate tops agree with the records' ground polylines within ~2 px
//! (median drawn top y=307 against the walk line at ~314) — and its
//! cones stand ABOVE that line: at 65.7% of the columns the picture
//! stands above the walk line, by a median 69 px and up to 217 px. The
//! lion and the balloon were flying through those cones, which is what
//! the report says should not happen.
//!
//! WHAT THIS MAKES SOLID, and for whom, is the user's answer to the
//! question I asked when the difference showed up, and his correction of
//! it the same day at the level's end (2026-12-07: "solid on fly, on foot
//! solid only platform to final boss fight at the end of level", then
//! "lion should be on foot only on last stage with boss fight, it
//! shouldnt have access to rest of map after that, if he leave boss fight
//! platform should fall down"). The cone field is GROUND FOR A RIDE — a
//! wall, everywhere the picture is drawn — and it is ground for a lion on
//! foot NOWHERE. The second sentence supersedes the first's second half,
//! and it is the one that keeps the level's shape: the walking ground of
//! its end stage is the level's own `platformy=` ground, which lays 17 of
//! its 153 lines east of x=25 600, the two widest 500 px each at y=399 —
//! the arena its own records author for the end. Laying the painted tops
//! as walking surfaces there instead turned that arena into a continuous
//! stroll across 3 280 px of cone flanks in 1 926 fragments, which is not
//! what "if he leave boss fight platform should fall down" describes and
//! gave the lion the whole of the map under his feet, which the same
//! answer refuses. Cited, not dropped: the first-day half of that
//! sentence asked for the painted ground on foot at the level's end; the
//! measurement above is why the second half is the one applied.
//!
//! The ride half is asked as WALLS, every tick, at the controls
//! (`combat::answer_the_painted_faces`): a cone the artist painted is a
//! cone the balloon cannot fly through. It is asked as walls and not as a
//! floor because the user refused the floor the next day's play showed me:
//! "baloon shoudnt can land, in first phase should be can to block but it
//! can not say on the top of terrain". A balloon may be stopped by the
//! mountain and must never come to rest on it, so the same
//! `separate_from_body` the animals' bodies and the volcano faces answer
//! is the whole of it — a shape push out of the rock, no standing.
//!
//! What the last-repetition line IS, now, is the level's END STAGE — the
//! one number `the_last_repetition` answers, which holds the level's
//! end-guard bird out of the picture until the view comes there. Boxes
//! were measured for the foot half too and refused, on the same arithmetic
//! as before: at the walking line the picture's cones are in the way of
//! 2 216 of the last tile's 3 111 columns, in runs up to 547 px, and the
//! lion's jump carries his feet 56 — read as walls the last stretch could
//! not be crossed at all, and this level ends at its far face.
//!
//! The reading is the one `rope_art` and `plant_art` already use for a
//! rope's line and a branch's platform: one point per column of the
//! picture, the topmost ink in it, world-placed by the renderer's own
//! tiling rule (`present::backdrop_tiles`, whose authoring is described
//! in `docs/engine-conventions.md` §Backdrop). Nothing here knows a
//! mountain's shape: no per-level table, no offset, no hand-laid line. A
//! level whose first layer does not map onto its world one-to-one is a
//! level whose picture is scenery, and this returns nothing for it.

use std::collections::BTreeMap;
use std::path::Path;

use image::RgbaImage;
use ll_format::manifest::{BakedLayer, Manifest};

/// A pixel belongs to the painted ground when it is this opaque — the
/// same ink threshold `rope_art` and `plant_art` read their pictures at.
const INK: u8 = 40;

/// The most a wall's edge may move inside itself, in px. A flat stretch
/// of the painted ground is level to ±1 px; a cone's flank steps a few
/// px per column. Holding a run only while its own drawn top stays
/// inside this band — and making the wall from the LOWEST row of that
/// band — is what turns the edge into a handful of walls without ever
/// standing higher than the picture: the worst case is the ride grazing
/// `FLATTEN` px into a flank it could see coming, never a wall of rock
/// the artist did not draw.
const FLATTEN: i32 = 8;

/// One wall spans at most this many columns, so a long flat plate stays
/// a few walls and the per-tick question stays small.
const SEGMENT: usize = 256;

/// A wall the ride may meet: `(left, top, right, bottom)` in world px,
/// the same box shape `combat::answer_the_volcanoes` asks at their vents.
pub(crate) type Wall = [f32; 4];

/// What this level's painted first layer stands, and where the level's
/// own last picture repetition begins. Both come from one reading of one
/// picture.
pub struct PaintedGround {
    /// Every face the picture draws, anywhere in the level, sorted by the
    /// height of their top. Asked of a ride only
    /// (`combat::answer_the_painted_faces`), and asked as a wall: the
    /// ride is never stood on top of one. It is asked of a RIDE and of
    /// nothing else — the painted layer is not ground a lion walks, and
    /// it lays no surface for him anywhere (`world::level_records::
    /// build_the_ground_and_walls`, the user's correction of 2026-12-07:
    /// "lion should be on foot only on last stage with boss fight, it
    /// shouldnt have access to rest of map after that, if he leave boss
    /// fight platform should fall down"). The walking ground of the last
    /// stage is the level's own `platformy=` ground, which is where its
    /// widest authored plates are (RAN.01: 17 of its 153 lines, all east
    /// of x=25 600, the two widest 500 px each at y=399).
    pub for_a_ride: Vec<Wall>,
    /// The x the level's LAST repetition of its first-layer picture
    /// begins at — the line this repository calls the level's end stage,
    /// because it is the only part of such a level that is not a repeat
    /// of the same picture, and the part its own ground records lay their
    /// last plates in. `None` for a level whose picture is placed once,
    /// which is every other level here: such a level has no last stage to
    /// stand apart (see [`the_last_repetition`]).
    pub end_stage: Option<f32>,
}

/// The walls this level's painted first layer stands, and where that
/// level's own end stage begins: the front-most backdrop layer that
/// follows the world at the world's own pace (`speed=100,100` — a layer
/// that drifts is scenery, not ground) and whose picture maps one-to-one
/// onto the world vertically. No walls for a level with no such layer,
/// which is every level whose first layer is parallax, or for a picture
/// this engine cannot place in its world.
#[cfg(test)]
pub(crate) fn painted_ground(manifest: &Manifest, dir: &Path) -> PaintedGround {
    painted_ground_with_cache(manifest, dir, &BTreeMap::new())
}

/// Same reading as [`painted_ground`], reusing already-decoded layer images
/// from `cached_layers` so the bundle load decodes each PNG once.
pub(crate) fn painted_ground_with_cache(
    manifest: &Manifest,
    dir: &Path,
    cached_layers: &BTreeMap<String, RgbaImage>,
) -> PaintedGround {
    let end_stage = the_last_repetition(manifest).map(|line| line as f32);
    let Some(layer) = the_layer_that_is_the_world(manifest) else {
        return PaintedGround { for_a_ride: Vec::new(), end_stage };
    };
    let decoded;
    let picture = match cached_layers.get(&layer.name) {
        Some(image) => image,
        None => {
            let Some(image) = read_picture(dir, layer) else {
                return PaintedGround { for_a_ride: Vec::new(), end_stage };
            };
            decoded = image;
            &decoded
        }
    };
    let edges = drawn_tops(picture);
    let (world_width, world_height) = (manifest.level.world_size.width as usize, manifest.level.world_size.height);
    PaintedGround { for_a_ride: walls_from_edges(edges.as_deref(), world_width, world_height as f32), end_stage }
}

/// Name of the world-paced backdrop layer that [`painted_ground`] measures, if
/// this manifest authors one. Used by `assets` to retain that single decoded
/// layer across GPU upload instead of reading the PNG from disk twice.
pub(crate) fn painted_ground_layer_name(manifest: &Manifest) -> Option<&str> {
    the_layer_that_is_the_world(manifest).map(|layer| layer.name.as_str())
}

impl Default for PaintedGround {
    /// A level with no such layer, or a picture this engine cannot place:
    /// nothing stands, and no end stage the level's own picture draws.
    fn default() -> Self {
        Self { for_a_ride: Vec::new(), end_stage: None }
    }
}

impl PaintedGround {
    /// THE ARENA'S OWN GROUND IS NOT FENCED BY THE PICTURE ON IT, asked of
    /// what a ride may meet: splits this layer's faces into the ones that
    /// stand on the level's own and the ones that stand INSIDE the ground
    /// of one of its stage arenas, which the arena does not fence its
    /// lion with. The same law as `Terrain::take_walls_inside_arenas`,
    /// read of the other record kind — the user's sixteenth word named
    /// both in one sentence (2026-12-08: "mayby during fight disable solid
    /// foregraund, and only limiting moving area"), and the picture is the
    /// foreground. CITED, NOT DROPPED: the level's first layer does stand
    /// up to a ride everywhere else, and its cones are what
    /// `combat::answer_the_painted_faces` was read for (2026-12-07:
    /// "baloon shoudnt can land, in first phase should be can to block");
    /// the arena's plate is where that reading stops, and what bounds the
    /// fight there is the pair of faces the level stands at that ground's
    /// ends (`world::level_records::his_arena_bounds`). A face belongs to
    /// the plate
    /// its own column stands on — the middle of its span, not its edge, so
    /// a face drawn across the plate's end keeps its claim on the world
    /// outside it.
    pub(crate) fn faces_outside_arenas(&self, plates: &[(f32, f32)]) -> (Vec<Wall>, Vec<Wall>) {
        self.for_a_ride.iter().cloned().partition(|face| {
            let across = (face[0] + face[2]) * 0.5;
            !plates.iter().any(|(west, east)| across >= *west && across <= *east)
        })
    }

    /// The highest face the layer stands across a world span: the smallest
    /// `top` among the walls that overlap `[left, right]`. It answers the
    /// question `combat::answer_the_painted_faces` asks a ride every tick —
    /// a face stands in the ride where `top` is above its foot line — so
    /// its answer is the LOWEST line a ride may hold across that span: a
    /// foot line at or above it meets none of them. `None` where the layer
    /// draws nothing across the span: open sky.
    pub(crate) fn the_highest_face_across(&self, left: f32, right: f32) -> Option<f32> {
        self.for_a_ride.iter().filter(|wall| wall[0] < right && wall[2] > left).map(|wall| wall[1]).reduce(f32::min)
    }
}

/// Where the level's end stage begins: the x its last repetition of its
/// own first-layer picture starts at — the largest multiple of the
/// picture's width that still leaves a whole picture inside the world.
/// RAN.01 draws `plan1.png` 3200 px wide and its world is 28 880 px, so
/// nine pictures go across it and the last whole one starts at x=25 600.
/// That stretch is the level's END STAGE: the only part of such a level
/// that is not a repeat of the same picture, and the part where its own
/// `platformy=` ground lays its last and widest plates (17 of RAN.01's
/// 153 lines, the two widest 500 px each at y=399) — which is where its
/// own ground record puts its boss fight, and where the user's lion on
/// foot belongs (2026-12-07: "lion should be on foot only on last stage
/// with boss fight, it shouldnt have access to rest of map after that, if
/// he leave boss fight platform should fall down"). Two consequences are
/// asked of this one number: the level's end-guard bird is held out of
/// the picture until the view comes here (`level_build::actors`), and the
/// load's log says where the stage begins.
///
/// `None` for a level whose picture is not repeated. A picture exactly as
/// wide as its world is placed once, by the same rule the renderer draws
/// it by, and it is that level's backdrop: such a level has no last
/// screen of ground standing apart from the rest of its world, and its
/// acceptance has pinned its own polylined ground since 2026-12-02.
/// ZARIA.01, ZARIA.02 and TUNGA.11 are all of that shape — one picture,
/// one world — which is why the end stage is a repetition rule and not a
/// fraction of the world.
pub(crate) fn the_last_repetition(manifest: &Manifest) -> Option<usize> {
    let (world_width, picture_width) =
        (manifest.level.world_size.width as usize, the_layer_that_is_the_world(manifest)?.size.width as usize);
    if picture_width == 0 || world_width < 2 * picture_width {
        return None;
    }
    Some(((world_width - picture_width) / picture_width) * picture_width)
}

/// The walls of one drawn surface: `edges` is the top row of every
/// column of the picture, and the world repeats that picture sideways,
/// so the world's column x reads the picture's column `x mod width` —
/// the same mapping `present::backdrop_tiles` draws. Nothing else here
/// knows the level: the width and the bottom are what the manifest says.
fn walls_from_edges(edges: Option<&[Option<i32>]>, world_width: usize, bottom: f32) -> Vec<Wall> {
    let Some(edges) = edges else {
        return Vec::new();
    };
    let surface = |x: usize| edges[x % edges.len()];
    // A run is `(first column, one past the last, highest row it covers,
    // lowest row it covers)`.
    let mut walls = Vec::new();
    let mut run: Option<(usize, usize, i32, i32)> = None;
    let close = |run: Option<(usize, usize, i32, i32)>, walls: &mut Vec<Wall>| {
        if let Some((start, end, _, bottom_row)) = run {
            walls.push([start as f32, bottom_row as f32, end as f32, bottom]);
        }
    };
    for x in 0..world_width {
        let Some(top) = surface(x) else {
            close(run.take(), &mut walls);
            continue;
        };
        match run {
            // A run holds while its own drawn top stays inside
            // `FLATTEN` px of itself — which keeps a flat plate one wall
            // and ends a wall at a cone's flank instead of carrying the
            // cone's height across the ground beside it. The wall is
            // built from the LOWEST row of the run, so it never stands
            // higher than any part of the picture it covers.
            Some((start, _, high, deep)) if top.max(deep) - top.min(high) <= FLATTEN && x - start < SEGMENT => {
                run = Some((start, x + 1, high.min(top), deep.max(top)));
            }
            Some(previous) => {
                close(Some(previous), &mut walls);
                run = Some((x, x + 1, top, top));
            }
            None => run = Some((x, x + 1, top, top)),
        }
    }
    close(run.take(), &mut walls);
    // Sorted by the height of their top, lowest y first, so the question
    // at the controls (`combat::answer_the_painted_faces`) can stop at
    // the first face that hangs below the ride's own foot line: above
    // the painted ground a ride meets a handful of faces, not the map.
    walls.sort_by(|a, b| a[1].partial_cmp(&b[1]).unwrap_or(std::cmp::Ordering::Equal));
    walls
}

/// The layer that IS the world's ground: the front-most one authored to
/// follow the camera at the world's own pace. Both axes at 100% is the
/// level's own word for it — the drift line is `speed=39,40;85,66;
/// 100,100`, one entry per layer, and only the last of them stands
/// still in the world.
fn the_layer_that_is_the_world(manifest: &Manifest) -> Option<&BakedLayer> {
    manifest
        .layers
        .iter()
        .filter(|layer| layer.scroll == [100, 100])
        // Its picture has to map onto the world one pixel per pixel,
        // which is what its authored height says it does. A layer of a
        // different height is placed by the renderer's cover rule, and a
        // surface read from it would not be the picture the player sees.
        .filter(|layer| layer.size.height == manifest.level.world_size.height)
        .max_by_key(|layer| layer.depth)
}

fn read_picture(dir: &Path, layer: &BakedLayer) -> Option<RgbaImage> {
    crate::assets::decode_png(&dir.join(&layer.png)).ok()
}

/// The topmost ink row of every column, or `None` for a column the
/// artist left clear. `None` for a picture with no ink at all: a blank
/// layer says nothing about the ground and is not read as one.
fn drawn_tops(picture: &RgbaImage) -> Option<Vec<Option<i32>>> {
    let (width, height) = picture.dimensions();
    let rows: Vec<Option<i32>> = (0..width as usize)
        .map(|column| (0..height).find(|row| picture.get_pixel(column as u32, *row).0[3] >= INK).map(|row| row as i32))
        .collect();
    rows.iter().any(Option::is_some).then_some(rows)
}

#[cfg(test)]
mod tests;
