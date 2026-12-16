//! World sprite builders for placed objects, swimmers, actors, and the lion.

use std::collections::BTreeMap;

use ll_format::manifest::PlacedObject;
use ll_render::{Sprite, SpriteMode};

use crate::assets::LevelAssets;
use crate::creatures;
use crate::items::ItemKind;
use crate::lion::{Facing, Lion};
use crate::mechanics;
use crate::playback::Animator;
use crate::present::planes::lion_sheet;

/// Render of a placed level object at one animation frame, faithful to
/// the original blitter: the frame is drawn at `pos` minus its own
/// SOURCE anchor (0,0 when it has none — raw bitmaps land top-left),
/// mirrored when the authored frame number was negative. The normalized
/// foot anchor belongs to the lion's physics only, not to placements.
pub(crate) fn object_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    frame_index: usize,
    mirrored: bool,
) -> Option<Sprite> {
    object_state_sprite(level, object, 0, frame_index, mirrored)
}

/// A volcano, drawn at the row its own state chain has reached — a chain
/// the PHYSICS runs, because the body a player steers by and the picture
/// they see must be the same row of the same record
/// (`combat::step_the_volcano_cycle`). Nothing here advances a clock.
pub(crate) fn volcano_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    volcano: &crate::level_build::Volcano,
) -> Option<Sprite> {
    let (state_index, frame_index, mirrored) = volcano.shown_picture(object)?;
    object_state_sprite(level, object, state_index, frame_index, mirrored)
}

/// A chain-hung anchor, drawn at the row of its swing the physics reached — the
/// same shape as [`volcano_sprite`] and for the same reason: the picture and the
/// box the level's price is asked in are one row of one record
/// (`level_build::Anchor`, `combat::answer_the_chain_hung_anchors`). Nothing
/// here advances a clock.
pub(crate) fn anchor_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    anchor: &crate::level_build::Anchor,
) -> Option<Sprite> {
    let (state_index, frame_index, mirrored) = anchor.shown_picture(object)?;
    object_state_sprite(level, object, state_index, frame_index, mirrored)
}

/// THE LEVEL'S OWN LIGHTNING, drawn at the row its own chain reached — the same
/// shape as [`volcano_sprite`], because it is the same kind of record: a state
/// chain, not a strip to loop. A row of a frame the level drew with NO ink in
/// it is no sprite at all: the level left that column empty, and the lightning
/// is not there between its flashes (`level_build::Lightning`). The clock is
/// `combat::answer_the_lightning`, so the picture and the thunder the same row
/// asks cannot drift apart.
pub(crate) fn lightning_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    flash: &crate::level_build::Lightning,
) -> Option<Sprite> {
    let (state_index, frame_index, mirrored) = flash.shown_picture(object, &level.manifest)?;
    object_state_sprite(level, object, state_index, frame_index, mirrored)
}

/// An object that rides one of the level's parallax planes, drawn where that
/// plane puts it, with the picture its own rows reached. Two machineries walk
/// those rows, and this asks whichever of them owns the placement: a body of
/// this engine, for a placement the level placed as an animal on a plane
/// (RAN.01's 184 cloud pictures — `level_build::actors` and `Creature::
/// sit_in_the_picture`), and the generic placed-object animator for the
/// scenery no animal stands behind (ZARIA.01's background snake and web,
/// `ANI3.DES`). WHAT NEVER MOVES is WHERE it is drawn: the authored post,
/// shifted by the plane's drift. A picture the level hung on a plane stays
/// where the level hung it, and only its frames change (the user, 2026-12-10:
/// "clouds should be animated"; see the measured drift in the law,
/// docs/engine-conventions.md §A PLANE'S PICTURES MOVE THROUGH THEIR FRAMES,
/// NOT ALONG THE PLANE). Nothing of the level's behaviour runs on another
/// plane — the original's own collision pass refuses an object whose plane is
/// not the mover's — which is why only `raw`-free scenery is ever reached
/// here.
pub(crate) fn plane_object_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    anim: &mut Option<Animator>,
    body: Option<&creatures::Creature>,
    dt: f32,
    shift: (f32, f32),
) -> Option<Sprite> {
    let (frame, mirrored) = the_plane_pictures_frame(object, anim, body, dt)?;
    let mut sprite = object_sprite(level, object, frame, mirrored)?;
    sprite.dst[0] += shift.0;
    sprite.dst[1] += shift.1;
    Some(sprite)
}

/// WHICH PICTURE a plane-riding placement shows, and mirrored how — the
/// question asked separately from the sprite so that it can be answered of the
/// records, with no textures loaded. See [`plane_object_sprite`] for the whole
/// law. With no body and no animator the answer is the first state's still
/// frame: that is the fallback that left RAN.01's 184-picture cloud wall
/// standing frozen, and it is pinned below as what it is, not dropped.
pub(crate) fn the_plane_pictures_frame(
    object: &PlacedObject,
    anim: &mut Option<Animator>,
    body: Option<&creatures::Creature>,
    dt: f32,
) -> Option<(usize, bool)> {
    if let Some(body) = body {
        // A body of this engine walks this placement's rows: ask it what its
        // rows reached. The position stays the plane's (the caller's `shift`
        // of the authored post) — the level hung the picture where it hung it,
        // and only its frames move (`Creature::its_rows_picture`).
        let (_, frame, mirrored) = body.its_rows_picture(object);
        return Some((frame, mirrored));
    }
    if let Some(animator) = anim.as_mut() {
        let rows = object.anims.first()?;
        let entry = animator.advance_entry(dt).min(rows.timeline.len().saturating_sub(1));
        let (frame, _, mirror_flag) = rows.timeline.get(entry).or(rows.timeline.first())?;
        return Some((*frame, *mirror_flag));
    }
    Some((object.anims.first().map_or(0, |anim_entry| anim_entry.frame as usize), false))
}

/// Splits the column's scroll into the pieces to draw: `(first source
/// row, rows, offset below the top of the box)`. The column is built
/// from the strip's own pattern repeat tiled end to end — that is the
/// distance the art repeats at, so the joins carry on with the chevrons
/// in step instead of throwing them a chevron out of phase, and the
/// pieces abut exactly: the box is covered with no gap and no overlap.
/// The band runs DOWNWARD as the scroll grows: the row shown at a given
/// height is the one `scroll` px ABOVE it, which is water falling.
pub(crate) fn column_pieces(frame_height: u32, pattern_px: u32, scroll: f32) -> Vec<(u32, u32, f32)> {
    let repeat_len = pattern_px.clamp(1, frame_height.max(1));
    let phase = scroll.rem_euclid(repeat_len as f32).floor() as i64;
    let mut pieces = Vec::new();
    let mut at = 0i64;
    while at < i64::from(frame_height) {
        // The row of the strip's repeat that belongs at this dst row.
        let row = (at - phase).rem_euclid(i64::from(repeat_len));
        let rows = (i64::from(repeat_len) - row).min(i64::from(frame_height) - at) as u32;
        pieces.push((row as u32, rows, at as f32));
        at += i64::from(rows);
    }
    pieces
}

/// The column of a running waterfall: one tall strip with no frames, so
/// its water is the strip's OWN pattern run down the column and started
/// again — inside the column's own box, which is what makes it read as
/// falling water rather than a picture that drifts off the head of the
/// fall and jumps back (`Waterfall::column_scroll`).
pub(crate) fn column_sprites(level: &LevelAssets, object: &PlacedObject, scroll: f32) -> Vec<Sprite> {
    let Some(anim) = object.anims.first() else { return Vec::new() };
    let Some(sheet) = level.manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
        return Vec::new();
    };
    let Some(tex) = level.sheets.get(&sheet.name) else { return Vec::new() };
    let Some(frame) = sheet.frames.first() else { return Vec::new() };
    // Where the placement puts the strip: its authored position minus the
    // frame's source anchor, exactly as every other placed object draws.
    let (left, top) = (
        object.pos.left as f32 - frame.source_anchor.left as f32,
        object.pos.top as f32 - frame.source_anchor.top as f32,
    );
    column_pieces(frame.height, mechanics::COLUMN_PATTERN_PX, scroll)
        .into_iter()
        .map(|(row, rows, offset_down)| Sprite {
            tex: *tex,
            src: [frame.left, frame.top + row, frame.width, rows],
            dst: [left, top + offset_down, frame.width as f32, rows as f32],
            mode: SpriteMode::Normal,
        })
        .collect()
}

/// The same, drawing one of the object's other script states: the lake
/// and the boulders pick their sheet from the state their machine is
/// in, and those states have different sheets.
pub(crate) fn object_state_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    anim_index: usize,
    frame_index: usize,
    mirrored: bool,
) -> Option<Sprite> {
    picture_at(level, object, anim_index, frame_index, mirrored, (object.pos.left as f32, object.pos.top as f32))
}

/// The same picture `object_state_sprite` draws, at a place this engine
/// gives it rather than the one the level wrote. The frame, its anchor
/// and the state it is read from are still the placement's own — that
/// is the point: the art stays the level's even where the place is not.
pub(crate) fn picture_at(
    level: &LevelAssets,
    object: &PlacedObject,
    anim_index: usize,
    frame_index: usize,
    mirrored: bool,
    at: (f32, f32),
) -> Option<Sprite> {
    let sheet = level.manifest.sheets.iter().find(|sheet| sheet.name == object.anims[anim_index].sheet)?;
    let tex = level.sheets.get(&sheet.name)?;
    let frame = sheet.frames.get(frame_index.min(sheet.frames.len().checked_sub(1)?))?;
    Some(Sprite::anchored(
        *tex,
        [frame.left, frame.top, frame.width, frame.height],
        [frame.source_anchor.left, frame.source_anchor.top],
        at.0,
        at.1,
        mirrored,
    ))
}

/// A moored balloon stands at its mooring WITHOUT its ladder: the frame
/// is drawn down to its OWN join line — `source_anchor.y`, the row the
/// level's art hangs the ladder from — and not to the foot of the ladder
/// below it (the forty-second word, 2026-12-09, at this same balloon:
/// "baloon not parked in air during animation"). The level's picture
/// says the same in two places: `bal_ran_uj11a` frame 0 is 62 × 206 with
/// `source_anchor.y = 102`, one row below the envelope and 104 rows of
/// ladder above nothing; and the lion's own `uj07` rows run 64 × 108 —
/// no ladder — for the states where the balloon is simply standing, then
/// grow to 173 when it lets one down. The ladder is not part of a parked
/// balloon: it is the thing that goes DOWN when he leaves and comes back
/// up when he boards, and both of those are HIS states — `[A_LADOW]` and
/// `[A_GO_BALON]`, 46 rows each of the same drawing run backwards
/// (`lion::ride_playback`). CITED, NOT DROPPED: the placement's full
/// frame, ladder and all, is still the record's picture and still what
/// its box answers (`placed_picture_box` reads the whole frame); nothing
/// is drawn here that the sheet does not carry, and no number is asked
/// that the frame does not write.
pub(crate) fn parked_balloon_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    anim_index: usize,
    frame_index: usize,
    mirrored: bool,
) -> Option<Sprite> {
    let sheet = level.manifest.sheets.iter().find(|sheet| sheet.name == object.anims[anim_index].sheet)?;
    let tex = level.sheets.get(&sheet.name)?;
    let frame = sheet.frames.get(frame_index.min(sheet.frames.len().checked_sub(1)?))?;
    let rows = parked_picture_rows(frame);
    Some(Sprite::anchored(
        *tex,
        [frame.left, frame.top, frame.width, rows],
        [frame.source_anchor.left, frame.source_anchor.top],
        object.pos.left as f32,
        object.pos.top as f32,
        mirrored,
    ))
}

/// How many rows of a frame a parked balloon draws: its own join line,
/// `source_anchor.y`, and never past the frame. Pure geometry — the same
/// reading `parked_balloon_sprite` draws with, readable off a manifest
/// with no device behind it.
pub(crate) fn parked_picture_rows(frame: &ll_format::manifest::SpriteFrame) -> u32 {
    frame.source_anchor.top.max(1).min(frame.height as i32) as u32
}

/// Where the picture a defeated animal left lies. The animal's own
/// art answers where: `A_DEAD` ends by throwing the body off and
/// leaving the armour on the ground — the picture's art fits into
/// frame 9 of `nosorog_0004`, the LAST frame that still draws it,
/// pixel-for-pixel at that frame's own art (template match error a
/// shade over 13/255; the frames past it are streaks and dust) —
/// its bottom on the frame's bottom edge, which is exactly where
/// the creature is anchored (`actor_sprite`), and its registration
/// point the authored 20 px off the body. This engine draws an
/// animal's frames mirrored when it faces right (`Creature::
/// current_frame`), so the picture follows the same law: at the
/// place the body fell, at the level its feet stood, offset and
/// oriented as the death frames offset and orient it for THAT face.
/// ENGINE LAW is only the reading — that the picture belongs to the
/// END of the animal's art, not to its back mid-death, and not to
/// the coordinates its line names, which say where it was DROPPED
/// and not where it was standing when the blow landed.
pub(crate) fn fallen_picture_place(
    picture: &PlacedObject,
    at_centre: f32,
    foot_line: f32,
    facing: Facing,
) -> Option<(f32, f32, bool)> {
    let parent = picture.attached_to?;
    let offset = (picture.pos.left - parent.left) as f32;
    // Facing left draws the authored art as written and the offset
    // with it; facing right mirrors both, which keeps the authored
    // +20 and matches what was drawn there all along.
    let (left, flipped) = match facing {
        Facing::Left => (at_centre - offset, false),
        Facing::Right => (at_centre + offset, true),
    };
    Some((left, foot_line, flipped))
}

/// One of those pictures, drawn where the animal fell: exactly where
/// the last frame of its death art lays the thing it carried — on the
/// ground at its feet, on the side it was facing, in that frame's own
/// orientation (`fallen_picture_place`).
pub(crate) fn fallen_picture_sprite(
    level: &LevelAssets,
    picture: &PlacedObject,
    at_centre: f32,
    foot_line: f32,
    facing: Facing,
) -> Option<Sprite> {
    let (left, top, flipped) = fallen_picture_place(picture, at_centre, foot_line, facing)?;
    let sheet = picture.anims.first()?.sheet.as_str();
    let frame = sheet_frame(level, sheet, 0)?;
    Some(Sprite::anchored(
        *level.sheets.get(sheet)?,
        [frame.left, frame.top, frame.width, frame.height],
        [frame.source_anchor.left, frame.height as i32],
        left,
        top,
        flipped,
    ))
}

/// Where this picture's animal was defeated, if it was: the picture is
/// known by its index, and nothing answers before the blow that beat the
/// animal is recorded.
pub(crate) fn left_behind_at(left_behind: &[(usize, f32, f32, Facing)], index: usize) -> Option<(f32, f32, Facing)> {
    left_behind
        .iter()
        .find(|(body_index, ..)| *body_index == index)
        .map(|(_, centre, foot_line, facing)| (*centre, *foot_line, *facing))
}

/// The picture this placement is, if the animal whose record carried it
/// was defeated here. Both draw paths (the window and the one-frame
/// `--shot` view) ask this one question, and while the animal is still
/// walking the answer is that nothing is drawn: the record's picture
/// belongs to the end of the animal's art, not to its back and not to
/// the coordinates it names.
pub(crate) fn left_behind_sprite(
    level: &LevelAssets,
    picture: &PlacedObject,
    index: usize,
    left_behind: &[(usize, f32, f32, Facing)],
) -> Option<Sprite> {
    let (at_across, at_line, facing) = left_behind_at(left_behind, index)?;
    fallen_picture_sprite(level, picture, at_across, at_line, facing)
}

/// A placement that one of this engine's own bodies has moved onto one
/// of its authored states — a crown into `A_TWIST`, a balloon into the
/// `A_DEAD` burst: draw the row its animator has reached, read out of
/// the state it is SHOWING. The state index is part of the answer, not
/// a detail: rows are numbers inside a sheet, and the same row number
/// in another state of the same placement is a different picture. The
/// balloon's burst is that mistake made visible — its `A_DEAD` rows
/// played against the balloon's own wobbling frames, and the pop the
/// player saw was the balloon, shaking.
pub(crate) fn shown_state_sprite(
    level: &LevelAssets,
    object: &PlacedObject,
    anim: &mut Option<Animator>,
    dt: f32,
    state: usize,
) -> Option<Sprite> {
    let rows = object.anims.get(state)?;
    let entry = anim.as_mut().map_or(0, |animator| animator.advance_entry(dt));
    let entry = entry.min(rows.timeline.len().saturating_sub(1));
    let (frame, _, mirrored) = *rows.timeline.get(entry).or(rows.timeline.first())?;
    object_state_sprite(level, object, state, frame, mirrored)
}

/// Render of a living creature: same art as a placement, but anchored
/// at the frame's BOTTOM line at the physics body — grounded art stands
/// on the terrain whatever the element's own anchor says. At rest this
/// reproduces the authored placement exactly (`pos.top + h - h`).
pub(crate) fn actor_sprite(
    level: &LevelAssets,
    sheet_name: &str,
    frame_index: usize,
    mirrored: bool,
    centre: f32,
    foot_line: f32,
) -> Option<Sprite> {
    let frame = sheet_frame(level, sheet_name, frame_index)?;
    // A BODY IS ITS INK, NOT ITS CANVAS. The picture hangs from the foot
    // of the art it paints, not of the rectangle that carries it: a
    // `.SEQ` element can declare a canvas bigger than its creature —
    // RAN.01's `gptak_ra_nowy01` frames are 200×151 with a 45×30 bird
    // inside — and hanging THAT from the body put the bird 66 px to one
    // side and 73 px above it, so the animal jumped a fifth of the screen
    // every time it turned or struck (`ll_format::manifest::FrameInk`; the
    // law: `docs/engine-conventions.md`, "A body is its ink, not its
    // canvas"). A frame baked tight — every lion, boss and animal of this
    // game except four `.SEQ` records of RAN.01 — answers its own cell,
    // and its picture stands where it always stood.
    Some(Sprite::anchored(
        *level.sheets.get(sheet_name).or_else(|| level.unclaimed.get(sheet_name))?,
        [frame.left, frame.top, frame.width, frame.height],
        art_anchor(frame),
        centre,
        foot_line,
        mirrored,
    ))
}

/// The point of a frame that stands on the body: the foot-centre of the
/// art it paints (`None` ink is a whole picture, so its cell is its
/// art). `Sprite::anchored` mirrors across the frame width, which mirrors
/// this point with it — so the animal's picture is centred on its body
/// whichever way it faces. `frame_body` reads the same rectangle for the
/// body itself; the two are one law in two directions.
pub(super) fn art_anchor(frame: &ll_format::manifest::SpriteFrame) -> [i32; 2] {
    let (left, top, width, height) = art_rect(frame);
    [(left + width / 2) as i32, (top + height) as i32]
}

/// The art inside a frame, as one rectangle: the ink where the bake walked
/// it, the whole cell where there is no ink to walk (`None` ink says the
/// cell IS the art). [`art_anchor`] and [`art_centre`] are the two points
/// a picture is hung by, and both are read off this one rectangle.
fn art_rect(frame: &ll_format::manifest::SpriteFrame) -> (u32, u32, u32, u32) {
    frame.ink.map_or((0, 0, frame.width, frame.height), |ink| (ink.left, ink.top, ink.width, ink.height))
}

/// The point at the CENTRE of a frame's art, for a body whose position IS
/// its middle: a bolt in flight owns no foot line, so the picture hangs
/// with its own middle on the line it flies (`bolt_sprite`).
fn art_centre(frame: &ll_format::manifest::SpriteFrame) -> [i32; 2] {
    let (left, top, width, height) = art_rect(frame);
    [(left + width / 2) as i32, (top + height / 2) as i32]
}

/// Render of a harpoon bolt — the one thrown body in this engine that no
/// record places, drawn from the unclaimed kit the load named
/// (`harpoon::find_bullet_art`). It does NOT go through [`actor_sprite`],
/// and the difference is the whole of the picture: `actor_sprite` hangs a
/// body from the foot of its art, which is the law for a body that stands
/// on ground or on a foot line. A bolt has no foot line — its `line` is
/// the flight line, the middle of the box it meets things with
/// (`harpoon::Bolt::reach`, which states that the bolt meets what its
/// picture touches). Standing a 5 px bar ON that line drew the bar wholly
/// above the line it flies, so the shot read as leaving from above the
/// harpoon the pose holds rather than out of its point — the owner's word
/// at the picture on 2026-12-16, docs/JOURNAL.md, correcting the same
/// off-the-art reading he asked for on 2026-12-14. Hanging the art by its
/// centre puts the drawn bar on the line the collision already asks:
/// picture and box one shape again, the law of docs/engine-conventions.md
/// §A body is its ink, not its canvas read in the other direction.
///
/// `picture` is what `harpoon::bullet_picture` answers for the shot's
/// axis, and `at` is the bolt's own place: the two are passed as the
/// pairs the caller already holds (the parameter law of AGENTS.md).
pub(crate) fn bolt_sprite(level: &LevelAssets, kit: &str, picture: BulletPicture, at: BoltPlace) -> Option<Sprite> {
    let (frame_index, mirrored) = picture;
    let (centre, line) = at;
    let frame = sheet_frame(level, kit, frame_index)?;
    Some(Sprite::anchored(
        *level.sheets.get(kit).or_else(|| level.unclaimed.get(kit))?,
        [frame.left, frame.top, frame.width, frame.height],
        art_centre(frame),
        centre,
        line,
        mirrored,
    ))
}

/// The frame a bolt draws and the side it draws it on: exactly what
/// `harpoon::bullet_picture` answers for a shot's axis.
type BulletPicture = (usize, bool);

/// Where a bolt is: its centre along the picture and the line it flies.
type BoltPlace = (f32, f32);

/// One water-line track per sheet any swimmer object draws from.
pub(crate) fn build_water_tracks(level: &LevelAssets) -> BTreeMap<String, Vec<i32>> {
    let mut tracks = BTreeMap::new();
    for object in &level.manifest.objects {
        if !creatures::is_swimmer(object) {
            continue;
        }
        for anim in &object.anims {
            if tracks.contains_key(&anim.sheet) {
                continue;
            }
            if let Some(sheet) = level.manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) {
                tracks.insert(sheet.name.clone(), water_track(&sheet.frames));
            }
        }
    }
    tracks
}

/// Water-line track for one swimmer sheet: the ring row per frame
/// where the art has a ring (`water_line`, baked by the cook), and
/// for ring-less frames (the head-down dive after the leap was
/// drawn without water) the ring position INTERPOLATED between the
/// neighbouring ringed frames. A virtual line may sit below the
/// frame (row > h) — that's exactly the art lifting off the water
/// for the dive. Frames before/after the first/last ring copy it;
/// a sheet with no rings at all falls back to the foot line.
pub(crate) fn water_track(frames: &[ll_format::manifest::SpriteFrame]) -> Vec<i32> {
    let frame_count = frames.len();
    let nearest = |frame_index: usize, ring_index: usize| {
        frames[ring_index].water_line.unwrap_or(frames[frame_index].height as i32 - 1)
    };
    let mut track = Vec::with_capacity(frame_count);
    for frame_index in 0..frame_count {
        if let Some(ring_line) = frames[frame_index].water_line {
            track.push(ring_line);
            continue;
        }
        let prev = (0..frame_index).rev().find_map(|probe| frames[probe].water_line.map(|line| (probe, line)));
        let next = (frame_index + 1..frame_count).find_map(|probe| frames[probe].water_line.map(|line| (probe, line)));
        let ring_line = match (prev, next) {
            (Some((prev_ring, prev_line)), Some((next_ring, next_line))) => {
                let fraction = (frame_index - prev_ring) as f64 / (next_ring - prev_ring) as f64;
                (prev_line as f64 + (next_line - prev_line) as f64 * fraction).round() as i32
            }
            // Only one side (or neither): hold the ring level.
            (Some((prev_ring, _)), None) => nearest(frame_index, prev_ring),
            (None, Some((_, next_line))) => next_line,
            (None, None) => frames[frame_index].height as i32 - 1,
        };
        track.push(ring_line);
    }
    track
}

/// A little more height than the art draws (the user, 2026-12-01:
/// "fishes should jumb bit higher"). The extra is taken ONLY off the
/// frame's own rise above the water line — `ring` rows of fish above
/// the ring, so stretching `ring` stretches the leap and nothing else:
/// the frame that has the fish sitting at the surface (this level:
/// `ring` 9) moves 2 px and is unchanged to the eye, the apex frame
/// (94) moves 23. The authored curve, its phases and its row clock are
/// untouched — the same licence the climb takes on travel per cycle,
/// and the one the physics does NOT take: the fish's body stays exactly
/// where the placement and its own numbers put it, this is the picture.
///
/// And the lift never touches the water itself. The ring row IS the
/// surface — the splash the artist painted at it, the same ellipse the
/// cook read as `water_line` — so a frame is drawn in two parts, the
/// art above that row lifted and the row and what it paints pinned
/// where the placement pinned it (the user, same day, on the first
/// version of this: "with fish high water discharge point is above
/// water"). The leap's own art already separates the fish from its
/// splash, so nothing is cut: what rises is the fish, what stays is the
/// water.
pub(crate) const SWIMMER_LEAP_STRETCH: f32 = 0.25;

/// The lift one swimmer frame asks for, in world px above the line its
/// ring is pinned to. A frame drawn below the line (a negative ring)
/// lifts nothing.
pub(crate) fn swimmer_lift_px(ring: i32, stretch: f32) -> f32 {
    ring.max(0) as f32 * stretch
}

/// One part of a swimmer frame: the rows it takes from the sheet and
/// the world point its anchor is placed at.
pub(crate) struct SwimmerPart {
    pub(crate) src: [u32; 4],
    pub(crate) anchor: [i32; 2],
    pub(crate) centre: f32,
    pub(crate) foot_line: f32,
}

/// Split a swimmer frame at its water line: the body ABOVE the row the
/// frame is pinned by, lifted with the leap, and the surface itself —
/// that row and the art painted at it — left exactly where it stands.
///
/// A frame whose ring does not fall inside its own rows (a ring-less
/// dive frame, which `water_track` gives a virtual ring that can stand
/// past its foot) paints no surface at all, so there is nothing here to
/// leave at the water: it is drawn as one piece, exactly as before, and
/// lifted by the rise its virtual ring stands at.
pub(crate) fn swimmer_parts(
    frame: &ll_format::manifest::SpriteFrame,
    ring: i32,
    centre: f32,
    water_line: f32,
    stretch: f32,
) -> Vec<SwimmerPart> {
    let frame_height = frame.height as i32;
    let lift = swimmer_lift_px(ring, stretch);
    if !(0..frame_height).contains(&ring) {
        return vec![SwimmerPart {
            src: [frame.left, frame.top, frame.width, frame.height],
            anchor: [frame.source_anchor.left, ring],
            centre,
            foot_line: water_line - lift,
        }];
    }
    let mut parts = Vec::with_capacity(2);
    if ring > 0 {
        parts.push(SwimmerPart {
            src: [frame.left, frame.top, frame.width, ring as u32],
            anchor: [frame.source_anchor.left, ring],
            centre,
            foot_line: water_line - lift,
        });
    }
    parts.push(SwimmerPart {
        src: [frame.left, frame.top + ring as u32, frame.width, (frame_height - ring) as u32],
        anchor: [frame.source_anchor.left, 0],
        centre,
        foot_line: water_line,
    });
    parts
}

/// Parameters describing a leaping pond swimmer frame to draw.
pub(crate) struct SwimmerDraw<'a> {
    pub ring: i32,
    pub sheet_name: &'a str,
    pub frame_index: usize,
    pub mirrored: bool,
    pub centre: f32,
    pub water_line: f32,
    pub stretch: f32,
}

/// Render of a swimmer: pin the frame's (possibly interpolated)
/// water-line row to the pond line at the placed spot — the whole
/// loop then reads as one continuous piece of water: fish leaping
/// out of a fixed hole, diving back in, settling.
pub(crate) fn swimmer_sprites(level: &LevelAssets, draw: &SwimmerDraw<'_>) -> Vec<Sprite> {
    let Some(frame) = sheet_frame(level, draw.sheet_name, draw.frame_index) else {
        return Vec::new();
    };
    let Some(tex) = level.sheets.get(draw.sheet_name) else {
        return Vec::new();
    };
    let tex = *tex;
    swimmer_parts(frame, draw.ring, draw.centre, draw.water_line, draw.stretch)
        .into_iter()
        .map(|part| Sprite::anchored(tex, part.src, part.anchor, part.centre, part.foot_line, draw.mirrored))
        .collect()
}

pub(crate) fn sheet_frame<'a>(
    level: &'a LevelAssets,
    sheet_name: &str,
    frame_index: usize,
) -> Option<&'a ll_format::manifest::SpriteFrame> {
    let sheet = level.manifest.sheets.iter().chain(&level.manifest.unclaimed).find(|sheet| sheet.name == sheet_name)?;
    sheet.frames.get(frame_index.min(sheet.frames.len() - 1))
}

/// The size of the creature a frame paints — its ink, not its cell
/// (`ll_format::manifest::FrameInk`, and the law this serves:
/// `docs/engine-conventions.md`, "A body is its ink, not its canvas").
/// A frame baked tight answers its own cell, so every animal the game
/// has always stood on its art keeps the body it has always had; the
/// four RAN.01 `.SEQ` sheets that carry a bird inside an element canvas
/// stop being bodies four times the size of the bird drawn in them.
pub(crate) fn frame_body(frame: &ll_format::manifest::SpriteFrame) -> (i32, i32) {
    frame.ink.map_or((frame.width as i32, frame.height as i32), |ink| (ink.width as i32, ink.height as i32))
}

/// Which way a lion frame is flipped: every sheet of his is drawn
/// RIGHT-facing — `walk`, `idle`, `jump`, `climb`, `look_up`, `stone`, and
/// `wet`, the fall in — except `dry`, the way out of the water, whose
/// frames put his muzzle on the LEFT of each one. So `dry` flips when he
/// faces right and every other sheet flips when he faces left, and the
/// direction on screen is then the body's own, which is what the two water
/// states each say about it: `A_WPAD` writes no direction and keeps the one
/// of the fall, `A_WYJSCIE` writes `ldir` and turns him left.
///
/// The `.MOV` row signs are no guide to any of this: `A_KAMIEN` writes
/// every row negative from a right-facing sheet, and `A_WYJSCIE`'s negative
/// rows and `A_WPAD`'s positive ones come from sheets facing opposite ways.
pub(crate) fn lion_mirrored(sheet_name: &str, facing: Facing) -> bool {
    (facing == Facing::Left) != (sheet_name == "dry")
}

/// The lion himself. `mode` is how his pixels reach the screen: the
/// invisible lion is the same frame drawn as its outline and nothing
/// else, which is how the game's book describes that effect ("Leon is
/// completely invisible except for the character's outline") — see
/// `Powers::lion_mode` for when that is asked for, and
/// `ll_render::SpriteMode::Outline` for what it does to the pixels. No
/// level places a picture for it (ZARIA.01's roster has no power-up
/// prop), so his own pixels are the only art there is to draw it with.
/// THE POINT A BALLOON PICTURE HANGS FROM, as its own sheet states it:
/// the anchor of the frame whose art is that balloon with NOTHING hanging
/// below it — for RAN.01's `uj11` the 62 × 107 cell at (29,105): the
/// envelope, the basket, and the lion standing in that basket. Every other
/// cell of the sheet is the same balloon with more hanging under it — the
/// rope and its anchor, the ladder, and him coming down the ladder — and
/// none of that may move the balloon. The sheet says so itself: every cell
/// keeps the envelope at row 0 and walks its stated anchor from 105 down to
/// 198 to follow HIM, and its stated across from 29 to 68 as he steps right
/// inside the art. So the per-frame anchor is where the LION stands in the
/// picture, never where the balloon hangs — and drawing the frames at their
/// own anchors moved the balloon up to 39 px left, twice in one set-down
/// (the forty-third word, 2026-12-09: "first animation moving bit left").
/// The same reading one row of the same drawing away is `parked_picture_-
/// rows`, which cuts the moored balloon at its join for the same reason.
/// Nothing here draws a row the sheet lacks.
pub(crate) fn balloon_picture_hang(sheet: &ll_format::manifest::SpriteSheet) -> Option<(i32, i32)> {
    let rest = sheet.frames.iter().min_by_key(|frame| (frame.height, frame.width))?;
    (rest.source_anchor.left != 0 || rest.source_anchor.top != 0)
        .then_some((rest.source_anchor.left, rest.source_anchor.top))
}

pub(crate) fn lion_sprite(
    level: &LevelAssets,
    lion: &Lion,
    frame_index: usize,
    held: Option<ItemKind>,
    mode: SpriteMode,
) -> Option<Sprite> {
    let sheet = lion_sheet(level, lion, held)?;
    let tex = level.sheets.get(&sheet.name)?;
    let frame = sheet.frames.get(frame_index.min(sheet.frames.len() - 1))?;
    // HIS BALLOON'S PICTURE HANGS, HIS OWN ART STANDS: the states that run
    // the balloon's own drawing are drawn from the point that drawing states
    // for the balloon itself, AT THE PLACE THE LEVEL MOORS THAT BALLOON —
    // the forty-third word, 2026-12-09, at this same balloon: "still anchor
    // bring baloon down, and still animation of geting out of baloon
    // [uj11] is executing to high", then "first animation moving bit left,
    // second animation is below map". Measured before this: `[A_LADOW]`'s
    // rows were drawn with the LADDER'S FOOT at his body, so the envelope
    // sat 100 px above the line the flight's art and the moored placement
    // both put it at and the rope's anchor ended in mid-air over the plate;
    // the cells' own anchors then walked the balloon 39 px left as the lion
    // stepped inside the art; and the boarding, which begins while his body
    // is still walking up to the balloon on the level's ground, dragged the
    // whole picture below that ground. Every other state keeps the foot
    // line, which is what every accepted level stands on.
    let hang = if lion.runs_his_balloons_picture(&sheet.name) { balloon_picture_hang(sheet) } else { None };
    // HIS LEVEL'S END SHEET IS ONE PICTURE AT ONE PLACE. The rows of an
    // `A_FINISH_LEVEL`/`A_CHANGE_LEVEL` pair carry origins recorded for a
    // screen-space sequence, not for a body — measured at ENA.03's `0021`
    // they run from +48 px to −11 and back to +50 across one animation —
    // so drawn each at its own origin the ANIMAL in that art stands up to
    // 50 px off the body the ride drives and jumps sideways between rows
    // (the owner at the window, 2026-12-16: the lion hangs in the water
    // apart from the seahorse, the two out of sync). Every row is drawn
    // instead at the registration of the row the ride runs
    // (`LevelFinish::pair_registration`): the animal stays exactly at the
    // ride's place and only the lion's climbing moves. The vertical is
    // the row's own — measured the same day, each row's own origin
    // already stands at its own ink's bottom, which is one consistent
    // registration already.
    let pair_registration =
        if lion.running_his_levels_end_on(&sheet.name) { lion.his_levels_end_registration() } else { None };
    let own_anchor = match pair_registration {
        Some(across) => (across, frame.anchor.top),
        None => (frame.anchor.left, frame.anchor.top),
    };
    // The ACROSS he is drawn at is his own column while he is in the
    // balloon — the flight's art is centred on him and the ride is held at
    // the mooring by its own law — and the mooring's own column when he is
    // outside it, which is the point `parked_balloon_sprite` draws the same
    // placement at.
    let (anchor, at) = match hang {
        Some(hang) if lion.stands_outside_his_balloon() => {
            (hang, lion.his_balloons_moor().unwrap_or((lion.centre, lion.foot_line)))
        }
        Some(hang) => (hang, (lion.centre, lion.foot_line)),
        None => (own_anchor, (lion.centre, lion.foot_line)),
    };
    Some(
        Sprite::anchored(
            *tex,
            [frame.left, frame.top, frame.width, frame.height],
            [anchor.0, anchor.1],
            at.0,
            at.1,
            his_picture_is_mirrored(lion, &sheet.name),
        )
        .with_mode(mode),
    )
}

/// WHICH WAY A LION PICTURE IS TURNED on this frame. The general law is
/// `lion_mirrored` — every sheet of his is authored right-facing except
/// `dry`. The one exception to that exception is a level that states its
/// OWN ending as a pair riding its mount: those `A_FINISH_LEVEL`/
/// `A_CHANGE_LEVEL` cells are authored left-facing (`Lion::running_-
/// his_levels_end_on`, measured at ENA.03's `0021`/`0022`, 2026-12-16),
/// so they are flipped to face the way the ride actually runs — the
/// level's right edge — instead of drawn sliding backwards against it
/// (the owner, at the window: the model should be turned to the direction
/// of the level's right edge).
fn his_picture_is_mirrored(lion: &Lion, sheet: &str) -> bool {
    if lion.running_his_levels_end_on(sheet) {
        return lion.picture_facing() == Facing::Right;
    }
    lion_mirrored(sheet, lion.picture_facing())
}

/// The one way a placement this engine does not drive is drawn: its own
/// animator's next row — or its authored first frame where it has no
/// animator — through `object_sprite`, at its authored position. The
/// placement pass and the gas pass both end here, so the two cannot drift
/// apart on what row a placement is showing.
pub(super) fn push_placed_picture(
    level: &crate::assets::LevelAssets,
    object: &ll_format::manifest::PlacedObject,
    anim: &mut Option<crate::playback::Animator>,
    sprites: &mut Vec<Sprite>,
    sim_dt: f32,
) {
    let (frame, mirrored) = match anim.as_mut() {
        Some(animator) => {
            let Some(anim) = object.anims.first() else { return };
            let entry = animator.advance_entry(sim_dt).min(anim.timeline.len() - 1);
            let (_, _, mirror_flag) = anim.timeline[entry];
            (anim.timeline[entry].0, mirror_flag)
        }
        None => (object.anims.first().map_or(0, |anim_entry| anim_entry.frame as usize), false),
    };
    if let Some(sprite) = object_sprite(level, object, frame, mirrored) {
        sprites.push(sprite);
    }
}
