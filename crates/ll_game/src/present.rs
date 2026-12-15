//! The picture this engine paints: every sprite builder, in one place (moved
//! out of `main.rs` intact, docs/archive/REFACTOR-PLAN.md P1). The physics owns
//! where things ARE; this module owns what they LOOK like — the sheet and frame
//! an action or a state draws (`sheet_frame`, the lion's mirroring law), how
//! placed art is anchored to the world (`picture_at`, `actor_sprite`, the
//! swimmer split at its water line), the level's authored interface
//! (`hud_sprites`), and the framing of a spent life (`death_screen_sprites`).
//! Nothing here changes a body's place; the builders only answer "draw it".
//!
//! The frame ASSEMBLY came here too (2026-12-01):
//! the picture half of a frame — `build_frame` and its sprite passes
//! (`backdrop_sprites`, `placement_sprites`, `air_and_ground_sprites`,
//! `figure`, `foreground_sprites`, `gas_sprites`, `interface` — in that
//! order, which IS the draw order; the one plane the level's own `speed=`
//! word puts nearer than the world is painted by the pass after the
//! figure, see `is_the_foreground_plane`), the lion's animator and its sheet-reading
//! rules (`lion_playback`, `set_lion_playback`, `lion_sheet_name`,
//! `lion_sheet`, `lion_body`, `row_art_state`), and the parallax maths
//! (`backdrop_tiles`, `backdrop_anchor`, `plane_shift`). They sit as an
//! `impl Game` block here, at `Game`'s own module distance from
//! `state.rs`; the frame loop still calls them from the root.

use std::collections::{BTreeMap, HashMap};

use ll_cook::manifest::{BakedLayer, HudItem, PlacedObject, StateTimeline};
use ll_render::{Camera, Lens, Sprite, SpriteMode, TexId};

use crate::assets::{self, LevelAssets};
use crate::creatures;
use crate::follow::FollowCam;
use crate::gadgets::{ground_line_sprites, is_wall_target};
use crate::items::{Inventory, ItemKind};
use crate::level_build::{Owner, world_size};
use crate::lion::{self, Action, Facing, Lion, PHYS_DT};
use crate::mechanics;
use crate::playback::Animator;
use crate::playback::find_timeline;
use crate::powerups::Effect;
use crate::powerups::{ARMOR_BAND_PX, ARMOR_BEND_PX};
use crate::rows::{self, ROW_MS_IN_S, Tempo};
use crate::state::Game;
use crate::tunables::Tunables;
use crate::{draw_order, is_decor, rides_a_plane};

/// Half of a hurt body's blink cycle, in physics steps: one iteration
/// of the original's 50 ms engine clock, so the hit is visible for as
/// long as it is real — the window itself is the hurt reaction's own
/// rows (`Lion::hit_from`, `Creature::hit_by_lion`).
const BLINK_TICKS: u64 = (lion::ENGINE_ITERATION / PHYS_DT) as u64;

/// Half of the won crown part's blink cycle, in physics steps: four of
/// the engine's own 50 ms iterations. The belt's crown art carries no rows
/// — `crown.seq` is two pictures, the crown and the crown with a jewel set
/// in it — so no record gives this part a pace, and the only blink clock
/// this engine owns is the 50 ms beat above. The hurt blink's own half
/// period is far too quick to read as anything but damage, so the part
/// flashes on four of those beats (asked 2026-12-05: "restored crown part
/// should blinking"). The pace is the engine's; nothing here invents a
/// second clock.
const CROWN_BLINK_TICKS: u64 = 4 * BLINK_TICKS;

/// THE WON CROWN PICTURES ITSELF AND THEN GOES. The crown at the middle of
/// the view is the show of a part JUST won, not a banner the run carries:
/// it stands for six whole cycles of the blink above — 144 steps of the
/// engine's fixed beat, 2.4 s, long enough to read the part set and see
/// it flash twice — and then it is gone, and nothing draws a crown until
/// another part is won (`World::crown_won_at`, armed at the win itself).
/// CITED, NOT DROPPED: this repository drew it for the rest of the level,
/// from the first part won to the last frame (the user, 2026-12-08, at the
/// cooked `hud/korona.png` itself: "should dissapear after while, now not
/// disapearing"). No record states a length — `crown.seq` is two pictures
/// and carries no rows — so this length is the engine's, stated here beside
/// the blink clock it is built from, and it is one rule for every ask: the
/// level's own `AC_SHOW_CROWN` word and a stage's end both arm it the same
/// way and end the same way. The count itself is not kept on screen after
/// that: the belt places no counter crown of its own and this adds none,
/// which is what "disappear" asks for.
const CROWN_SHOW_TICKS: u64 = 6 * 2 * CROWN_BLINK_TICKS;

/// Whether the mid-screen crown stands at `phys_steps`: `won_at` is the
/// step the run's count last rose at (`None` when it never did), and the
/// show lasts `CROWN_SHOW_TICKS` from there.
fn crown_show_stands(won_at: Option<u64>, phys_steps: u64) -> bool {
    won_at.is_some_and(|won| phys_steps.saturating_sub(won) < CROWN_SHOW_TICKS)
}

/// The screen the belt and the level's screens were authored for: 320×200.
/// Every belt part's position and every screen canvas is written in these
/// pixels (`place` below keeps them at their authored distance from the
/// screen's edges), and a picture that belongs to the whole screen — the
/// won crown — is centred in them. Registered as an exception in the
/// engine-constant census: it is the records' canvas, not a knob.
const SCREEN_W: f32 = 320.0;
const SCREEN_H: f32 = 200.0;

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
pub(crate) fn parked_picture_rows(frame: &ll_cook::manifest::SpriteFrame) -> u32 {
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
    // every time it turned or struck (`ll_cook::manifest::FrameInk`; the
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
fn art_anchor(frame: &ll_cook::manifest::SpriteFrame) -> [i32; 2] {
    let (left, top, width, height) =
        frame.ink.map_or((0, 0, frame.width, frame.height), |ink| (ink.left, ink.top, ink.width, ink.height));
    [(left + width / 2) as i32, (top + height) as i32]
}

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
pub(crate) fn water_track(frames: &[ll_cook::manifest::SpriteFrame]) -> Vec<i32> {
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
        let prev = (0..frame_index).rev().find(|&probe| frames[probe].water_line.is_some());
        let next = (frame_index + 1..frame_count).find(|&probe| frames[probe].water_line.is_some());
        let ring_line = match (prev, next) {
            (Some(prev_ring), Some(next_ring)) => {
                let (prev_line, next_line) =
                    (frames[prev_ring].water_line.unwrap(), frames[next_ring].water_line.unwrap());
                let fraction = (frame_index - prev_ring) as f64 / (next_ring - prev_ring) as f64;
                (prev_line as f64 + (next_line - prev_line) as f64 * fraction).round() as i32
            }
            // Only one side (or neither): hold the ring level.
            (Some(prev_ring), None) => nearest(frame_index, prev_ring),
            (None, Some(next_ring)) => frames[next_ring].water_line.unwrap(),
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
    frame: &ll_cook::manifest::SpriteFrame,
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

/// Render of a swimmer: pin the frame's (possibly interpolated)
/// water-line row to the pond line at the placed spot — the whole
/// loop then reads as one continuous piece of water: fish leaping
/// out of a fixed hole, diving back in, settling.
#[allow(clippy::too_many_arguments)] // the record's own field list plus the properties this run resolved
pub(crate) fn swimmer_sprites(
    level: &LevelAssets,
    ring: i32,
    sheet_name: &str,
    frame_index: usize,
    mirrored: bool,
    centre: f32,
    water_line: f32,
    stretch: f32,
) -> Vec<Sprite> {
    let Some(frame) = sheet_frame(level, sheet_name, frame_index) else {
        return Vec::new();
    };
    let Some(tex) = level.sheets.get(sheet_name) else {
        return Vec::new();
    };
    let tex = *tex;
    swimmer_parts(frame, ring, centre, water_line, stretch)
        .into_iter()
        .map(|part| Sprite::anchored(tex, part.src, part.anchor, part.centre, part.foot_line, mirrored))
        .collect()
}

pub(crate) fn sheet_frame<'a>(
    level: &'a LevelAssets,
    sheet_name: &str,
    frame_index: usize,
) -> Option<&'a ll_cook::manifest::SpriteFrame> {
    let sheet = level.manifest.sheets.iter().chain(&level.manifest.unclaimed).find(|sheet| sheet.name == sheet_name)?;
    sheet.frames.get(frame_index.min(sheet.frames.len() - 1))
}

/// The size of the creature a frame paints — its ink, not its cell
/// (`ll_cook::manifest::FrameInk`, and the law this serves:
/// `docs/engine-conventions.md`, "A body is its ink, not its canvas").
/// A frame baked tight answers its own cell, so every animal the game
/// has always stood on its art keeps the body it has always had; the
/// four RAN.01 `.SEQ` sheets that carry a bird inside an element canvas
/// stop being bodies four times the size of the bird drawn in them.
pub(crate) fn frame_body(frame: &ll_cook::manifest::SpriteFrame) -> (i32, i32) {
    frame.ink.map_or((frame.width as i32, frame.height as i32), |ink| (ink.width as i32, ink.height as i32))
}

/// The interface, exactly as authored. The level's `belka.des`
/// belt (cooked into `manifest.hud`) names every part and its
/// top-left on the original 320x200 screen: the energy head
/// (`energia` on ZARIA, `glowa` on LONA.05, `gotowe` on RAN.01 — 10 or
/// 11 frames, the lion's face fading to a bald head as energy drains) and
/// the lives digits bottom-left (`cyfryd`, `litt`, `lit`, `cyfry_d` … one
/// ten-glyph strip under a dozen names, see `belt_part` and the role rules
/// below; since 2026-12-06 the glyphs are the same big strip in every
/// bundle, whatever a level's belt line
/// spells: `ll_cook::pipeline::INTERFACE_DIGITS`); bottom-right, ONE framed slot
/// picture: `ikoko` is the whole panel with its red fruit bowl, the
/// count digits are a separate digit-per-frame sheet (`cyfry_m`,
/// `litm`), and `tools` carries framed
/// slot images for the held tools. The reference frames settle
/// which shows when: with fruit in the pack the slot is the bowl
/// panel + the count ("03" over it); with a tool held the slot is
/// that tool's frame.
///
/// Like the original, the interface belongs to the SCREEN, not to
/// the world: it is authored for the picture the game shows, so it
/// scales with that picture and hangs at its authored distance from
/// the picture's bottom corners — identical proportion and layout at
/// any window size or zoom. The screen it is measured against is HALF
/// the authored 320x200 one (the caller passes the launch's
/// `hud_scale`; its default is `config::DEFAULT_HUD_SCALE`): at the
/// playing zooms the authored size filled a third of the picture, and
/// the user asked for it scaled down (2026-11-30). The head and the
/// digits are live: the `energia` sheet IS the energy meter (its ten
/// frames are the lion's face fading to a bald
/// head), and `cyfryd` counts the lives the level started with and the
/// ones his energy has since cost (reference PR-550: the level-start
/// verb lands energy 100 and 5 lives).
/// What the belt reads off the run: the numbers it shows and the
/// engine beat its one flashing part is counted in. Grouped because
/// they are one reading of one world — the belt's whole knowledge of
/// it — and not eight separate arguments.
/// `energy` is the health the run is spending RIGHT NOW, and `full` is
/// what its full looks like: his own energy and the level's `energia_at_
/// start` on foot and while a ride carries him, because it is the same
/// number either way — there is no balloon's health apart from his
/// (2026-12-11: "balloon shell and lion shouldnt have separated hp"; what
/// the pair used to carry apart, this level's shell of 1 357, is cited at
/// `config/levels.ron` and docs/JOURNAL.md). Asked as a pair, because the
/// meter is a share: showing the number against a different full would be
/// a second number, not the one at stake. `Lion::
/// health_at_stake` is the one place that decides it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HudReading {
    pub(crate) energy: f32,
    pub(crate) full: f32,
    pub(crate) lives: u32,
    pub(crate) crown_parts: u32,
    /// The step the last part was won at, or `None`. With `crown_parts`
    /// this decides whether the crown's show still stands — see
    /// `crown_show_stands`.
    pub(crate) crown_won_at: Option<u64>,
    pub(crate) phys_steps: u64,
}

/// A digit strip of the authored belt, by its name FAMILY: `cyfr*`
/// ("cyfry" — digits) and `lit*` ("little") are the interface's two
/// counters in every spelling this repository has read; no other belt
/// word is one — a head, a crown, a tool slot, a bowl never are. The
/// same test the cook applies to the art (`ll_cook::pipeline::digit_kind`).
fn is_digit_strip(sheet: &str) -> bool {
    let stem = sheet.strip_prefix("hud_").unwrap_or(sheet).to_ascii_lowercase();
    stem.starts_with("cyfr") || stem.starts_with("lit")
}

/// The belt's bottom row: every part of it stands at y=152..175 in the
/// twelve belts this repository has cooked, while the only other parts a
/// belt places — its crown pictures, at x=30..85 — stand at y=30..55.
const BELT_BOTTOM_ROW: i32 = 140;

/// Which belt part plays which of the three roles the interface draws:
/// the energy head, the lives digits, the fruit count. THE ROLES ARE READ
/// FROM THE PLACEMENT, NOT FROM THE SPELLING (2026-12-07, the RAN.01 film
/// reading, docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q7). Asking a list
/// of names was asking the spellings of two levels; the twelve belts this
/// repository has cooked spell the same three parts eleven other ways.
/// Measured across those twelve manifests on 2026-12-07: the head is
/// `energia` eight times, `glowa` (LONA.05) and `glowa1` (KADMAR.07) —
/// Polish for "head" — and `gotowe` once, at RAN.01, and in all twelve it
/// is the belt's LEFTMOST part on its bottom row (x=3..10). The digit
/// strips are `cyfry_d` seven times, plus `cyfryd`, `litt`, `lit`
/// (RAN.01), `litm` once as a LIVES strip and `litmm` once as a fruit
/// strip (KADMAR.07 spells them that way round); which counter one counts
/// is its PLACE, left or right of the screen's middle — the line `place`
/// already hugs the belt to. Asking the two names left ten of the twelve
/// levels with no lives number and three with no energy head, silently.
/// Both recordings of the 1996 build draw the head and the red lives digit
/// at RAN.01 at the places its own `belka1.des` gives them, (3,165) and
/// (40,175), and the head there is RAN's own `GOTOWE.SEQ` art — the meter
/// is the level's part and stays its part (docs/asset-pipeline.md §The
/// interface digits are one font moves only the glyphs). What this does
/// NOT reach, named rather than guessed: the fruit bowl's panel and the
/// tool slot are asked by their own names, because the belt places both at
/// exactly the same place (285,165) and no placement tells them apart —
/// LONA.05's `kula` and KARA.07's `igwiaz` variants wait for the level
/// that lists them.
fn belt_roles(level: &LevelAssets) -> (Option<&HudItem>, Option<&HudItem>, Option<&HudItem>) {
    let on_left = |left: i32| (left as f32) < SCREEN_W / 2.0;
    let digit_strip = |want_left: bool| {
        level.manifest.hud.iter().find(|part| is_digit_strip(&part.sheet) && on_left(part.left) == want_left)
    };
    let head = || {
        level
            .manifest
            .hud
            .iter()
            .filter(|part| on_left(part.left) && part.top >= BELT_BOTTOM_ROW && !is_digit_strip(&part.sheet))
            .min_by_key(|part| part.left)
    };
    (head(), digit_strip(true), digit_strip(false))
}

pub(crate) fn hud_sprites(
    inventory: &Inventory,
    level: &LevelAssets,
    camera: &FollowCam,
    read: &HudReading,
    hud_scale: f32,
) -> Vec<Sprite> {
    let (energy, full, lives, crown_parts, phys_steps) =
        (read.energy, read.full, read.lives, read.crown_parts, read.phys_steps);
    let crown_shown = crown_show_stands(read.crown_won_at, phys_steps);
    // `hud_scale` is the belt's share of the 320-px screen it was
    // authored for — the default, and the user story behind it
    // ("hud is too big in current resolution, should be scaled down",
    // 2026-11-30), is `config::DEFAULT_HUD_SCALE`. The panel and the
    // head keep their authored shape and proportions at that share,
    // the same at every window size and zoom.
    let mut out = Vec::new();

    // Art px -> world px for the CURRENT view; positions are kept
    // at their authored distance from the bottom edge and the near
    // side (the view may show less than the full 200 rows).
    let share = camera.view_width / SCREEN_W * hud_scale;
    let place = |authored_left: i32, authored_top: i32| -> (f32, f32) {
        let screen_left = if (authored_left as f32) < SCREEN_W / 2.0 {
            camera.left + authored_left as f32 * share
        } else {
            camera.left + camera.view_width - (SCREEN_W - authored_left as f32) * share
        };
        (screen_left, camera.top + camera.view_height - (SCREEN_H - authored_top as f32) * share)
    };
    let frame_sprite =
        |sheet: &str, frame_index: usize, offset: f32, authored_left: i32, authored_top: i32| -> Option<Sprite> {
            let (Some(&tex), Some(frame)) = (level.sheets.get(sheet), sheet_frame(level, sheet, frame_index)) else {
                return None;
            };
            let (screen_left, screen_top) = place(authored_left, authored_top);
            Some(Sprite {
                tex,
                src: [frame.left, frame.top, frame.width, frame.height],
                dst: [screen_left + offset, screen_top, frame.width as f32 * share, frame.height as f32 * share],
                mode: SpriteMode::Normal,
            })
        };
    // A number through one of the belt's digit sheets: one frame
    // per digit laid adjacent — exactly the "03" in the frames.
    let digits = |sheet: &str, label: &str, authored_left: i32, authored_top: i32| -> Vec<Sprite> {
        let mut row = Vec::new();
        let mut offset = 0.0;
        for glyph in label.chars() {
            let digit = usize::from(glyph as u8 - b'0');
            if let Some(sprite) = frame_sprite(sheet, digit, offset, authored_left, authored_top) {
                if let Some(frame) = sheet_frame(level, sheet, digit) {
                    offset += frame.width as f32 * share;
                }
                row.push(sprite);
            }
        }
        row
    };
    let placed_of = |sheet: &str| level.manifest.hud.iter().find(|part| part.sheet == sheet);
    // A BELT PART IS ASKED BY ITS ROLE, NOT BY ONE LEVEL'S ART NAME
    // (2026-12-05, the user, at ZARIA.02: "hud not works propertly, not
    // showing amount of lifes and seems not show coconuts, should works
    // same as zaria 1"). The cook writes every belt part's sheet under
    // the record stem the level's own `belka.des` names, and the 1996
    // data spells the SAME parts differently: ZARIA.01 carries the lives
    // digit strip as `CYFRYD.SEQ` and the fruit count as `CYFRY_M.SEQ`,
    // ZARIA.02 as `LIT`T.SEQ` and `LITM.SEQ` (`litt`/`litm` are "little
    // numbers" in Polish — the identical ten-glyph digit strips, 10
    // frames each, at their own authored positions). Asking one name
    // drew the numbers on one level and nothing at all on the other,
    // silently; the belt's shape, roles and cycle are the level-constant
    // law, only the art's name moves. `hud_crown`, which only ZARIA.02's
    // belt places, is asked by its own name because it IS the crown part —
    // one role, one name, and the level's word `AC_SHOW_CROWN` is what
    // asks it to draw (see the crown block below).
    // A FOLLOW-UP AT THE SAME BELT (2026-12-06, the user: "hud in zaria 1
    // have other font of lives and coconut counter that zaria 2, zaria 2
    // should have like zaria 1"): this role list stays exactly as it is,
    // because every level still names its digit sheets with its own word.
    // What moved is the art behind those names — the cook now bakes the
    // canonical big `CYFRYD`/`CYFRY_M` glyphs for every level's digits,
    // whatever its `belka.des` spells
    // (`ll_cook::pipeline::INTERFACE_DIGITS`). Nothing here needs to know:
    // the sheet keeps its name, and the level keeps its authored place.
    let belt_part = |roles: &[&str]| roles.iter().find_map(|role| placed_of(role));

    // The three parts the interface draws are found by the rules in
    // `belt_roles`, beside this function; the crown and the two slot
    // pictures keep their own asks, which is where their own words are.
    let (head_part, lives_part, fruit_part) = belt_roles(level);

    // Bottom-left: the energy head and the lives number. The head is
    // the meter itself — frame 0 is the whole face, and the sheet
    // walks to the bald head as the number goes to zero — so it reads
    // the live health straight across its frames. WHICH LIVE HEALTH is
    // the pair `HudReading` carries: the one health the run is losing,
    // whoever is holding the keys and whatever is carrying him — the user
    // asked for the head to move with every blow (2026-12-07: "taking
    // damage seems not works or hud lion head to show health not works",
    // and 2026-12-11, at RAN.01's sky: "on hud i dont see any demage when
    // birds hit baloon with lion"). Asked as a share of its own
    // full, never of a second constant. ENGINE READING: the original's
    // own step between frames is not in the readable data.
    if let Some(part) = head_part {
        let frame_count =
            level.manifest.sheets.iter().find(|sheet| sheet.name == part.sheet).map_or(10, |sheet| sheet.frames.len());
        let drained = (1.0 - energy / full.max(1.0)).clamp(0.0, 1.0);
        let frame_index = (drained * (frame_count - 1) as f32).round() as usize;
        out.extend(frame_sprite(&part.sheet, frame_index, 0.0, part.left, part.top));
    }
    if let Some(part) = lives_part {
        out.extend(digits(&part.sheet, &lives.to_string(), part.left, part.top));
    }

    // THE CROWN, ASKED FOR BY THE LEVEL'S OWN WORD
    // (2026-12-05, the user, at ZARIA.02's ending: "after defeat
    // crocodile should appears crown on the screen with first recovered
    // part before start animation", and the same hour: "crown should sow
    // in center part of screen, and restored crown part should blinking").
    // The part is not this engine's invention: ZARIA.02's belt lays
    // `crown.seq` out at (85,55) and writes the switch `crown=on` beside
    // it (`ll_format::des`, kept named in docs/asset-pipeline.md §Belt).
    // WHAT THAT PLACE IS, AND WHY THIS ONE DRAWS ELSEWHERE: the belt is a
    // strip hugged to the screen's bottom corners — `place()` keeps every
    // belt part at its authored distance from the bottom edge and the near
    // side — so (85,55) is a lower-left place, and the first version of
    // this drew the crown there. The user asked twice ("crown should sow
    // in center part of screen", then, at the picture: "crown after kill
    // crocodile should appears in the center of screen not in the left
    // down corner"), so the record's belt placement is what this overrides,
    // named here and in docs/gameplay-mechanics.md: the crown's own role
    // and art are the record's, its PLACE is the middle of the view.
    // It is drawn at the canvas' own scale (`view_width / SCREEN_W`), the size
    // the art holds in the 320×200 canvas the records write in — not at
    // the belt's share `share`: this is one picture about the whole level, not
    // a widget of the belt, and the belt's share has its own law
    // (`a_launch_hud_scale_scales_the_belt`).
    // Its crocodile writes `GEN AC_SHOW_CROWN` on the FIRST row of its
    // `[A_DEAD]` — the level asking for its crown before its dying art
    // has run a row, and its own ending (`AC_XCHG_LEVEL`) only on the
    // last. So the count this draws is the parts those words have asked
    // for, and the picture is the art's own two frames: frame 1 is the
    // crown with a jewel set in it, which is why the FIRST recovered part
    // is what appears first, and frame 0 — the crown with nothing set in
    // it — is never drawn as such, only as the other half of the blink
    // below. A count past the frames the art holds draws its last
    // picture: the art is the ceiling, and this engine adds no crown art
    // of its own. A level whose belt places no crown part draws none,
    // whatever its records ask; ZARIA.01's belt names none. AND THE SHOW
    // ENDS: this picture stands only while `crown_show_stands` says it does
    // — `CROWN_SHOW_TICKS` from the step that part was won at, the count
    // and the step armed together at the win (`World::crown_won_at`), and
    // the belt keeps no counter of its own for after it.
    // THE CROWN PICTURE IS THE GOLD CROWN, asked by the two names the
    // interface files spell it with. RAN.01's belt places BOTH: `hud_crown`
    // at (30,30) — a 292×91 picture whose own pixels are green (85,255,128
    // dominant) — and `hud_korona` at (80,30), the 296×93 gold crown with
    // its two frames of jewels set and unset (254,212,0 dominant). This
    // asked the first and the player was shown a green crown (the user,
    // 2026-12-08: "crown is green not yellow", then, naming the art this
    // repository already cooks: "it have cooked crown", at the cooked
    // picture beside this level's own belt). The gold one is what the
    // mid-screen crown is; a level that places no `hud_korona` — ZARIA.02,
    // ENA2, KARA.07 — keeps the picture its own belt does place, and their
    // gold and olive crowns are their own art, not this one's mistake.
    if let Some(part) = belt_part(&["hud_korona", "hud_crown"])
        && crown_parts > 0
        && crown_shown
        && let Some(sheet) = level.manifest.sheets.iter().find(|share| share.name == part.sheet)
        && !sheet.frames.is_empty()
        && let Some(&tex) = level.sheets.get(&part.sheet)
    {
        let parts = (crown_parts as usize).min(sheet.frames.len() - 1);
        // THE PART THAT WAS JUST WON IS THE PART THAT FLASHES: the two
        // frames this art holds are the crown with and without the jewel,
        // so the blink is the frames alternating, on the pace in
        // `CROWN_BLINK_TICKS`. Crown art with a single frame has nothing
        // to alternate and draws as it is.
        let blink = phys_steps % (2 * CROWN_BLINK_TICKS) >= CROWN_BLINK_TICKS;
        let frame = &sheet.frames[if blink { parts.saturating_sub(1) } else { parts }];
        // The middle of what the player sees, at the canvas' own scale —
        // see the block above for why this is not `place(part.left, part.top)`.
        let view_scale = camera.view_width / SCREEN_W;
        let (drawn_width, drawn_height) = (frame.width as f32 * view_scale, frame.height as f32 * view_scale);
        out.push(Sprite {
            tex,
            src: [frame.left, frame.top, frame.width, frame.height],
            dst: [
                camera.left + (camera.view_width - drawn_width) / 2.0,
                camera.top + (camera.view_height - drawn_height) / 2.0,
                drawn_width,
                drawn_height,
            ],
            mode: SpriteMode::Normal,
        });
    }

    // Bottom-right: ONE slot state at a time, as the reference
    // shows it — the fruit bowl with its count, or the SELECTED
    // piece of equipment. The lion starts the level equipped (the
    // slot holds the machete from the first HUD frame in the LP),
    // and the player cycles the kit; each item draws its framed
    // `tools` sheet icon exactly as authored — or nothing, where
    // this level's own placements give that frame to another thing
    // (`ItemKind::belt_slot_frame`, the owner's "reins shouldnt be
    // in equip on start, should be collectible" of 2026-12-14).
    // The belt places the bowl at exactly the tool frame's position,
    // so the fruit is one MORE entry of that cycle — carrying it
    // never overrides the key, or the switch would look dead.
    match inventory.selected() {
        Some(ItemKind::Coconut) => {
            let fruit = inventory.count(ItemKind::Coconut);
            if let Some(part) = placed_of("hud_ikoko") {
                out.extend(frame_sprite("hud_ikoko", 0, 0.0, part.left, part.top));
            }
            if let Some(part) = fruit_part {
                out.extend(digits(&part.sheet, &format!("{fruit:02}"), part.left, part.top));
            }
        }
        Some(tool) => {
            if let (Some(frame_index), Some(part)) = (tool.belt_slot_frame(&level.manifest), placed_of("hud_tools")) {
                out.extend(frame_sprite("hud_tools", frame_index, 0.0, part.left, part.top));
            }
        }
        None => {}
    }
    out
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

/// The first frame of the `death` sheet that is no longer a BODY but a
/// streak of one: the cooked frame boxes fall from 42 px tall (frame 19)
/// to 13 px (frame 20) and stay under 20 for the rest of the sheet.
/// Everything from here on in the cut is the lion with the air out of
/// him, and that half is what the user refused to leave in one place
/// (2026-11-30): "second part of animation shouldnt be centred, lion
/// without air should go right".
pub(crate) const DEFLATION_STREAK_FRAME: usize = 20;

/// How fast the deflated half of the cut carries him, as a share of the
/// PICTURE's width per SECOND of its own animation — the same unit the
/// camera is framed in (`follow::LEAD_VIEW`), because this cut is a
/// picture and a picture has no px of its own. Per second and not per
/// row: a cut held to a tune is longer by MORE COPIES of the same rows,
/// so a travel counted in rows changes speed with the number of copies,
/// and one measured against the length of the cut crawls. Per second it
/// is one speed at any length and at any pacing of the rows.
///
/// The record asks for no movement at all (`A_DEAD` writes no `m`/`FC`
/// word on any row, its body is `F=0,0 G=0,0`), but the record has
/// nothing to say about the cut's picture either, and the art says the
/// opposite of standing still: every streak frame puts his head at the
/// RIGHT edge of the box and streams his fur off to the left, which is
/// drawn to travel. Held on one vertical line it reads as a stamp.
pub(crate) const DEFLATION_CARRY_VIEW_PER_S: f32 = 0.045;

/// How far right that carry may take him, as a share of the picture's
/// width. It is reached with the longest cut this level has — the
/// deflation held to the length of its tune — so nothing about a spent
/// life rests in one place, and where he is going is past the edge of
/// the frame, which is where a lion blown clear of the picture goes. The
/// limit is not the cut: a shorter cut, the one heard without the tune,
/// never gets that far and stops with him still in the picture.
pub(crate) const DEFLATION_CARRY_VIEW: f32 = 0.6;

/// How far a moment of the cut has carried him, as a share of the
/// picture: `elapsed` is the seconds since the DEFLATED half began — his
/// animation's own clock, the rows at the pace they are played at — and
/// never since the life was spent, which put a jump on the screen two
/// seconds before the first streak frame ("now it doing some jump right
/// and walking in place", the user, 2026-11-30).
pub(crate) fn deflation_carry(elapsed: f32, tunables: &Tunables) -> f32 {
    (tunables.deflation_carry_view_per_s * elapsed.max(0.0)).min(tunables.deflation_carry_view)
}

/// The seconds a cut spends before its deflated half begins: its own
/// rows, at the clock they are played at. The picture is framed by that
/// and not by a count of rows, because the list this cut plays is longer
/// than the state's own and a row number is not a clock.
pub(crate) fn deflation_way_in_seconds(rows: &[(usize, u32)]) -> f32 {
    rows.iter()
        .take_while(|(frame, _)| *frame < DEFLATION_STREAK_FRAME)
        .map(|(_, duration)| *duration as f32)
        .sum::<f32>()
        / ROW_MS_IN_S
}

/// The spent life as the original presents it: a black screen with the
/// deflation at its centre — the animation and nothing else.
///
/// THREE laws of the picture. SIZE: one UNIFORM scale for every frame,
/// the original's screen as the measure (its frames are 63 px bodies in
/// a 200 px screen — the same fraction here, whatever the window).
/// Scaling each frame by its OWN box cannot work: the cooked frames are
/// TRIMMED, his outline tighter as he deflates (h 63→59), and a
/// per-frame scale makes him swell and shrink mid-cut — the bug this
/// reads. PLACEMENT: through each frame's OWN anchor — the same foot
/// line and body-centre the world draws him by — so his feet hold one
/// baseline and his centre holds one vertical line as the body sinks
/// between them. The whole animation box sits at the centre of the
/// screen, exactly as the original's death scene does. CARRY: that
/// vertical line belongs to the puffing-up half only. From the first
/// streak frame the body is carried right at the animation's own pace
/// ([`DEFLATION_CARRY_VIEW_PER_S`]) to a limit ([`DEFLATION_CARRY_VIEW`])
/// — the second half of this animation is a lion with no air in him
/// travelling, not standing ([`DEFLATION_STREAK_FRAME`]).
#[allow(clippy::too_many_arguments)] // the record's own field list plus the properties this run resolved
pub(crate) fn death_screen_sprites(
    level: &assets::LevelAssets,
    black: Option<TexId>,
    state_sheet: &str,
    rows: &[(usize, u32)],
    row: usize,
    elapsed: f32,
    view_width: f32,
    view_height: f32,
    tunables: &Tunables,
) -> Vec<Sprite> {
    let mut out = Vec::new();
    if let Some(black_tex) = black {
        out.push(Sprite {
            tex: black_tex,
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, view_width, view_height],
            mode: SpriteMode::Normal,
        });
    }
    // THE CUT DRAWS THE ART THE DYING STATE'S OWN RECORD NAMES (the user,
    // 2026-12-07, at RAN.01: "after death should appears animation of
    // death dedicated for this map"). A life is paid for with the level's
    // lion script's `A_DEAD` rows, and those rows are numbers in a sheet —
    // the sheet the record itself names is the only place they are the
    // pictures they are. Measured over the shipped bundles: ZARIA's lion
    // states name their `death` sheet themselves, so asking the record
    // moves nothing there; RAN.01's lion writes `A_DEAD`/`A_DEAD1` on `uj05_1`
    // — its own balloon-burst, 64 rows — and carries no sheet called
    // `death` at all, so on the level that asked for its death animation
    // the cut was a black screen with nothing on it. A sheet named `death`
    // stays the second ask: it is what a record that names no state falls
    // back to (`playback::find_timeline`'s own order, kept here as the
    // fallback it is).
    let Some(sheet) = [state_sheet, "death"]
        .into_iter()
        .find_map(|wanted| level.manifest.sheets.iter().find(|candidate| candidate.name == wanted))
    else {
        return out;
    };
    let Some(tex) = level.sheets.get(&sheet.name).copied() else {
        return out;
    };
    let Some(&(frame_index, _)) = rows.get(row).or(rows.last()) else {
        return out;
    };
    let Some(frame) = sheet.frames.get(frame_index.min(sheet.frames.len() - 1)) else {
        return out;
    };
    let dst = death_cut_placement(frame, sheet, elapsed, view_width, view_height, tunables);
    out.push(Sprite { tex, src: [frame.left, frame.top, frame.width, frame.height], dst, mode: SpriteMode::Normal });
    out
}

/// Where one frame of the cut stands in the picture's own coordinates:
/// the same size and placement law `death_screen_sprites` states, kept
/// apart from the sprite so the framing of a spent life can be read and
/// tested without a texture behind it.
pub(crate) fn death_cut_placement(
    frame: &ll_cook::manifest::SpriteFrame,
    sheet: &ll_cook::manifest::SpriteSheet,
    elapsed: f32,
    view_width: f32,
    view_height: f32,
    tunables: &Tunables,
) -> [f32; 4] {
    // One scale for every frame of the sheet — never `frame.height`-relative.
    let scale = view_height / 200.0;
    // The tallest body of the animation, centred on the screen; its
    // foot line is the baseline every frame stands on.
    let tallest = sheet.frames.iter().map(|candidate| candidate.height).max().unwrap_or(1) as f32 * scale;
    let feet = view_height / 2.0 + tallest / 2.0;
    // The deflated half of the cut travels; the puffing half holds the
    // centre, exactly as the original framed it — `elapsed` is negative
    // until the air is out of him, and a negative carry is no carry.
    let carried = deflation_carry(elapsed, tunables) * view_width;
    [
        view_width / 2.0 - frame.anchor.left as f32 * scale + carried,
        feet - frame.anchor.top as f32 * scale,
        frame.width as f32 * scale,
        frame.height as f32 * scale,
    ]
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
pub(crate) fn balloon_picture_hang(sheet: &ll_cook::manifest::SpriteSheet) -> Option<(i32, i32)> {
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
        None => ((frame.anchor.left, frame.anchor.top), (lion.centre, lion.foot_line)),
    };
    Some(
        Sprite::anchored(
            *tex,
            [frame.left, frame.top, frame.width, frame.height],
            [anchor.0, anchor.1],
            at.0,
            at.1,
            lion_mirrored(&sheet.name, lion.picture_facing()),
        )
        .with_mode(mode),
    )
}

impl Game {
    /// The action → authored-row-list map: which timeline and which
    /// clock each state asks for; `set_lion_playback` is what feeds
    /// them to the animator. The picture follows the ARMED blow, not
    /// the spec's index — `restart_fresh_pose` copied exactly the rows
    /// the state is running, and this plays those.
    // One arm per pose the engine can be in: the record it plays and the
    // clock it plays it at. This body's length IS that list — moving a pose
    // out would take its rows away from the law that names them, which is
    // the same reason `World::boot` and the tunables tables stay whole.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn lion_playback(&mut self, action: Action, sim_dt: f32) -> (Option<(StateTimeline, Tempo)>, f32) {
        let Some(lion) = &mut self.world.lion else {
            return (None, 0.0);
        };
        // THE STAND HIS OWN FAMILY HANDS HIM AT THE BOTTOM (`[A_STAND]`,
        // the record `A_SWIM(1)=AC_DUP` names): asked once, before the
        // match, and answered only by the three ground poses below — the
        // poses the engine runs in that state's place. It outranks the
        // level's stand and the walk's cell because it is the RUNNING
        // state, and it is asked by no other pose: his walk, his blows
        // and his weapon poses are states with their own art. The picture
        // half asks the same order (`Lion::running_sheet`), so the rows
        // and the sheet can never disagree about what is playing.
        let stand = lion.stand_playback();
        let timeline = match action {
            Action::Walk => {
                self.world.walk_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS)))
            }
            // HIS OWN STAND, OR THE FRAME HE STANDS ON. A level that draws a
            // standing performance of its own (`[A_DRAP]`: 30 rows, 14.5 s of
            // it on ZARIA) is played from that record at its own pacing; a
            // level that draws none is answered as its AIR pose already is —
            // the walk's held frame, held, never run: those twelve rows of
            // 4–6 ms are a gait, not a stand. CITED, NOT DROPPED: ENA.03's
            // own `[A_IDLE]` stays unread — running its rows would walk him on
            // the spot at the bottom, the fault already refused for the crouch
            // drawn walking (§A held look gesture is played once, then held),
            // and `Lion::running_sheet` is the picture half of this answer.
            // FIRST of all, the stand the water's own family hands him
            // (`[A_STAND]`, above): at that moment it IS the RUNNING state,
            // and the order this engine asks the reaches in puts the running
            // state before the level's stand (§a lion's sheet is the word its
            // own state writes) — the picture half asks it the same way, the
            // level's own `seq=idle` sheet having been answered before
            // `Lion::running_sheet` is reached at all. Measured: no level
            // writes a stand of that kind AND this family, so the two cannot
            // be asked at the same moment.
            Action::Idle => stand
                .or_else(|| self.world.idle_timeline.as_ref().map(|timeline| (timeline, Tempo::LegacyLoop)))
                .or_else(|| self.world.walk_timeline.as_ref().map(|timeline| (timeline, Tempo::LegacyHold))),
            // Working on a boulder (A_KAMIEN): the authored row list,
            // played once across exactly the ticks the physics gave the
            // gesture, so the stick bites at the row the art does it.
            Action::Pry => self
                .world
                .pry_timeline
                .as_ref()
                .map(|timeline| (timeline, Tempo::Cycle(self.world.pry_ticks as f32 * PHYS_DT))),
            // The tool held out at nothing (`A_KAMIEN_PR` with the stick,
            // `A_KILOF_PR` with the pickaxe): the level's rows, played
            // once at the same ÷4 clock the real gesture runs at, and
            // then its LAST row held — which is the frame its first row
            // is, the tool out at nothing. The pose ends when the key
            // does, not when the art does (`Lion::step`).
            Action::Wind => lion
                .wind_tool()
                .and_then(|tool| self.world.wind_ups.get(&tool))
                .map(|walkman| (&walkman.timeline, Tempo::Cycle(walkman.seconds))),
            // Letting go (A_RZUT): the authored row list, played once
            // across exactly the ticks the physics were given for it — the
            // same pairing as the stone gesture, and what makes the fruit
            // leave the hand at the row the art opens it, not before.
            Action::Throw => self
                .world
                .throw_timeline
                .as_ref()
                .map(|timeline| (timeline, Tempo::Cycle(self.world.throw_rows as f32 * PHYS_DT))),
            // Letting go on air (A_RZUT_UP, the `i` sheet): the same
            // pairing with the physics — the row list played once across
            // exactly the ticks the gesture was given — and the fruit
            // leaves at this record's own empty-hand row.
            Action::ThrowUp => self
                .world
                .air_throw_timeline
                .as_ref()
                .map(|timeline| (timeline, Tempo::Cycle(self.world.air_throw_rows as f32 * PHYS_DT))),
            // Cutting holds in the rock (A_KILOF): the authored row loop,
            // played once per pass — the same pass whose `m 9,-40` rows
            // moved him — so the chop and the pull end together.
            Action::Chisel => {
                self.world.chisel_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(self.world.chisel_seconds)))
            }
            // Sitting down with the radio (`A_TO_BOR`): its rows, once, at
            // the pacing they write — the state is nothing but its art, so
            // the two clocks are one and it ends where its rows end. Its
            // last five rows name the `borring` sheet, not `idle`;
            // `lion_sheet` draws the row he is on (`StateTimeline::art`).
            Action::Walkman => self.world.walkman_sit.as_ref().map(|timeline| (timeline, Tempo::LegacyHold)),
            // The wait (`A_BORRING`): its rows, repeating the rows its own
            // jump names and never the ones before them, at their own
            // pacing — he fiddles with the radio until he asks to go, which
            // is the only end the state has (`Lion::start_walkman`).
            Action::Boring => self.world.walkman_play.as_ref().map(|timeline| (timeline, rows::loop_rows(timeline))),
            // Putting it away (`A_BOR_END`): three rows back down, once,
            // and the standing state again.
            Action::BoringEnd => self.world.walkman_end.as_ref().map(|timeline| (timeline, Tempo::LegacyHold)),
            // In the water (A_WPAD / A_WYJSCIE): each state played once
            // across exactly the ticks its rows gave it, the same way the
            // stone gesture is played, so the art and the physics end
            // together. The body does not move while they run.
            Action::Dive => {
                self.world.dive_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(self.world.dive_seconds)))
            }
            // The ending (A_ODLOT): played once across exactly the ticks
            // its rows gave it, like every other authored one-shot here.
            // Its own record says the body is carried (`lock` on every
            // row, `G=0,0`), so it does not move while they run.
            Action::Death => {
                // Deflating: every row for the length its own record
                // wrote, at the ÷4 row clock like every other authored
                // state here — ONE pace from its first row to its last,
                // which is what reads as in time with the tune it is
                // heard with. Not stepped uniformly the way the
                // departure and the tool gestures are, because its row
                // list is longer than the state's own (`stretch_deflation`
                // adds copies to cover the tune): the rows its own
                // `GOTO_REL -3` names are the cycle, and the puffing
                // half before them is the way in, played once.
                let timeline = self.world.death_timeline.as_ref();
                timeline.map(|timeline| (timeline, Tempo::StateFeedFrom(self.world.death_loop)))
            }
            Action::Departure => {
                // While its rows run: played once across exactly the
                // ticks they gave. After them: its last row, held.
                let held = lion.departed();
                let timeline =
                    if held { self.world.departure_end.as_ref() } else { self.world.departure_timeline.as_ref() };
                let tempo = if held { Tempo::LegacyHold } else { Tempo::Cycle(self.world.departure_seconds) };
                timeline.map(|timeline| (timeline, tempo))
            }
            // The balloon ride: the state the chain puts at this point
            // draws, at the clock that state itself carries
            // (`Lion::ride_playback`) — the walk art at the gait clock,
            // the one-shot states once across their own rows, the steers
            // looping their rows while the key holds. No word is asked
            // here: RAN spells all of these `uj*`, and the state that
            // runs IS the picture.
            Action::BalloonWear
            | Action::BalloonToBalloon
            | Action::BalloonBoard
            | Action::BalloonFly
            | Action::BalloonLand
            | Action::BalloonSetDown => lion.ride_playback(),
            // The swim gait: the state the running medium puts at this
            // point draws, at the clock that state itself carries
            // (`Lion::swim_playback`) — the gait and its art pair at
            // their face value like the idle, the steers at the walk's
            // tuned cycle like the walk, the way in once across its
            // counted rows. ENA spells every sheet as a number; the
            // state that runs IS the picture.
            Action::ToSwim | Action::Swim | Action::SwimTurnBack | Action::SwimUp | Action::SwimDown => {
                lion.swim_playback()
            }
            // A weapon pose: the pose the running state is under
            // draws, at the clock its own records carry
            // (`Lion::fire_playback`) — every pose at its face
            // value, the water trio's self-line being the re-loop a
            // held key asks for and the walk pair's rows being one
            // shot. No `seq=` word names these states; the pose
            // that runs IS the picture.
            Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand => {
                lion.fire_playback()
            }
            // The level's own ending walk: the leg that runs draws,
            // at the clock its own rows gave it (`Lion::finish_playback`)
            // — the finish and the change once across their rows, the
            // change's last frame held while the ending flow takes the
            // run (the departure's reading). ENA spells neither with a
            // `seq=` word; the state that runs IS the picture.
            Action::FinishLevel | Action::ChangeLevel => lion.finish_playback(),
            Action::DiveOut => {
                self.world.exit_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(self.world.exit_seconds)))
            }
            // Fighting: the rows of the blow now armed (`armed_blow`,
            // taken from the lion each frame), played once across
            // exactly the ticks those rows gave them — the same way
            // the stone gesture and the water states are played —
            // then the authored end the state's chain names. The
            // strike windows were converted at this same clock, so
            // the blow lands at the rows the art has the arm out.
            Action::Fight | Action::FightDown | Action::FightUp => {
                self.world.armed_blow.as_ref().map(|blow| (&blow.timeline, Tempo::Cycle(blow.atk_seconds())))
            }
            // What the attack does after its last blow: the packa's own
            // hide rows, or the machete's sheathe. A spec that names
            // neither never reaches this pose (`Lion::start_fight` keeps
            // `fight_end` at 0), so there is nothing to draw.
            Action::FightEnd => self.world.active_fight.as_ref().and_then(|strike| {
                strike.end_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(strike.end_seconds())))
            }),
            // The hit reaction (`A_DOSTAL`): his own nine rows, once.
            // A medium that names its reaction by its own word —
            // ENA.03's `[A_HIT]` on `0016a`, read into the swim
            // family — is asked FIRST: the family's window, the
            // family's clock (the owner's list of 2026-12-14, item 9:
            // *"should be added animation of getting hit"* — the
            // mechanism already answered, this feeds the rows).
            Action::Hit => lion
                .hit_playback()
                .or_else(|| self.world.hit_timeline.as_ref().map(|timeline| (timeline, Tempo::LegacyHold))),
            Action::Air => self
                .world
                .jump_timeline
                .as_ref()
                .or(self.world.walk_timeline.as_ref())
                .map(|timeline| (timeline, Tempo::LegacyHold)),
            // Looking up (Up held on the ground, no climbable near):
            // the authored gesture — it rises, glances, and HOLDS the
            // glance while the key is held (`rows::look_tempo`: one pass at
            // the state-feed clock, then the last frame). A level that draws
            // no look of its own is answered the ground it DOES have — the
            // stand his own family hands him at a seabed, then his stand, and
            // behind it the frame his walk stands on. That is the
            // reach `Action::Air` takes above and `Lion::running_sheet` takes
            // for the picture: one answer, never two. A pose may be played
            // from the level's stand, but it may never ask NOTHING: measured
            // at ENA.03, which writes no `A_LOOK_UP`, no `[A_DRAP]` and no
            // `seq=` sheet for any pose of his, these two empty reaches and
            // the empty one in `running_sheet` are what made a lion standing
            // on that level's seabed invisible.
            Action::LookUp => self
                .world
                .lookup_timeline
                .as_ref()
                .map(|timeline| (timeline, rows::look_tempo(timeline)))
                .or(stand)
                .or_else(|| {
                    self.world
                        .idle_timeline
                        .as_ref()
                        .or(self.world.walk_timeline.as_ref())
                        .map(|timeline| (timeline, rows::look_tempo(timeline)))
                }),
            // Crouching (Down held on the ground, no climbable near):
            // his own `A_LOOKDOWN` rows — squat to row 5 and HOLD it:
            // the record writes `WAIT !K_DOWN` right there, and the
            // way-up rows belong to letting go, which leaves for Idle
            // (`look_timeline`). The physics do not change: the state
            // is `F=0,0 G=0,200`, feet planted, no walk in it. The down key
            // is also how a body sinks in water, so this is the pose a player
            // of ENA.03 is HOLDING when he reaches its seabed — and the stand
            // his own family hands him there (`stand`, above) is what plays
            // while its rows run, before this pose's empty reaches.
            Action::LookDown => self
                .world
                .lookdown_timeline
                .as_ref()
                .map(|timeline| (timeline, rows::look_tempo(timeline)))
                .or(stand)
                .or_else(|| {
                    self.world
                        .idle_timeline
                        .as_ref()
                        .or(self.world.walk_timeline.as_ref())
                        .map(|timeline| (timeline, rows::look_tempo(timeline)))
                }),
            // Hand-over-hand: the authored rows at the state-feed clock,
            // exactly as the record wrote them (A_WSP: 300, eight rows of
            // 200, 300 = 2200 row-ms; A_WSP_LIN: 300 then seven of 200 =
            // 1700; at ÷4 that is 0.55 strike and 0.425 strike a cycle). The clock
            // is never retuned. The climb's PACE is a separate number,
            // measured off these same frames and never under the record's
            // own pace (`offered_climb_pace` → `Lion::set_climb`) — the
            // ladder pose draws 31 px/strike and was called too slow, and what
            // carries the extra distance is travel per cycle, not a
            // faster pose.
            Action::Climb => if lion.climbing_rope() { &self.world.rope_timeline } else { &self.world.ladder_timeline }
                .as_ref()
                .map(|timeline| (timeline, Tempo::StateFeedFrom(0))),
        };
        // Climb poses advance only while the grip actually MOVES:
        // hanging still (or topping out) holds the pose instead of
        // cycling it — the animation runs when the lion climbs.
        let anim_dt = if action == Action::Climb && !lion.climbing_moving() { 0.0 } else { sim_dt };
        let owned = timeline.map(|(tl, tempo)| (tl.clone(), tempo));
        (owned, anim_dt)
    }

    pub(crate) fn set_lion_playback(
        &mut self,
        picture_action: Action,
        timeline: Option<(StateTimeline, Tempo)>,
        anim_dt: f32,
    ) -> usize {
        let Some(lion) = &mut self.world.lion else {
            return 0;
        };
        if let Some((tl, tempo)) = timeline {
            lion.animator().set_timeline(&tl, tempo);
        }
        let frame_index = lion.animator().advance(anim_dt);
        // The log names the PICTURE, every frame, not every 60th: the
        // frame a transition lands on is the interesting one, and
        // 60-frame sampling walked past the sit's first picture and
        // reported the STATE instead (P1 review; read by
        // `a_standing_lion_sits_when_the_levels_own_rows_run_out`).
        {
            log::debug!(
                "frame {}: lion x={:.1} y={:.1} vy={:.0} action={:?} frame={frame_index}",
                self.frame_count,
                lion.centre,
                lion.foot_line,
                lion.speed_down,
                picture_action
            );
        }
        frame_index
    }

    /// The whole picture for this frame, back to front, and the camera
    /// it is seen through. Every pass below asks the same state for
    /// its sprites in the order the original draws them.
    pub(crate) fn build_frame(
        &mut self,
        action: Action,
        frame_index: usize,
        sim_dt: f32,
    ) -> Option<(Camera, Vec<Sprite>, Option<Lens>)> {
        let mut sprites: Vec<Sprite> = Vec::new();
        // A body that was just hit is drawn every OTHER step: the blink
        // is what this engine shows of the countdown that keeps the next
        // blow off it (`Lion::blinking`), and its period is one
        // iteration of the original's own 50 ms engine clock — the clock
        // that countdown is counted on. Without it a hit is invisible
        // except in the interface.
        let blink_off = self.phys_steps % (2 * BLINK_TICKS) >= BLINK_TICKS;
        self.backdrop_sprites(&mut sprites, sim_dt);
        self.placement_sprites(&mut sprites, blink_off, sim_dt);
        self.air_and_ground_sprites(&mut sprites);
        let armor_lens = self.figure(&mut sprites, frame_index, blink_off);
        // THE NEAR PLAN IS THE FOREGROUND PLAN: a plane the level's own
        // `speed=` word puts nearer than the world paints over everything
        // the world holds — its animals, its props and the lion himself
        // (`foreground_sprites`, `is_the_foreground_plane`). The gas, the
        // storm's light and the belt that follow are atmosphere and
        // interface, never behind anything in the level, and they stay so.
        self.foreground_sprites(&mut sprites, sim_dt);
        // THE LEVEL'S GAS LAST among its own art: smoke is what the air in
        // its volcano stage IS, so the figure inside a plume is seen
        // through it, not in front of it (`gas_sprites`). The interface
        // that follows is never behind anything, not even smoke.
        self.gas_sprites(&mut sprites, sim_dt);
        // THE STORM'S LIGHT goes over the level's own art and under the
        // interface: a bolt brightens the sky and everything in it, never the
        // HUD that counts the lion's lives.
        self.the_storms_light(&mut sprites);
        let death_cut = self.interface(&mut sprites, action);
        let Some(camera) = &self.world.camera else {
            return None;
        };
        let view = if death_cut {
            Camera::new(0.0, 0.0, camera.view_width, camera.view_height)
        } else {
            Camera::new(camera.left, camera.top, camera.view_width, camera.view_height)
        };
        Some((view, sprites, armor_lens))
    }

    /// The planes that stand BEHIND the level's actors, and the pictures
    /// the level hung on them.
    pub(crate) fn backdrop_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        self.paint_planes(sprites, Planes::BehindTheActors, sim_dt);
    }

    /// THE NEAR PLAN IS THE FOREGROUND PLANE (**ENGINE LAW**, 2026-12-15,
    /// at his own picture: "that texture should be foreground, currently
    /// other elements overlap it" — the X was on
    /// `assets_cooked/ena-03/layers/plan1a.png`). The level says which of
    /// its planes is the near one in the word it already writes for the
    /// picture: `speed=` is a percent of the camera, and a percent OVER
    /// 100 makes that plan slide past the world faster than the world
    /// does, which is what nearer means in a parallax picture
    /// (`plane_shift`). ENA.03 is the only level this repository carries
    /// that writes one — `speed=59,59;100,100;130,130` for
    /// `plan3,plan2a,plan1a` — and `docs/asset-pipeline.md` keeps the
    /// `tlo=` list's order, so its near plan is also the last plane its
    /// records name. Its art is where the level paints its own seabed: 68%
    /// of the sheet's ink lies in the lion's lane (world y 400..573) and
    /// the front strip runs the whole 6 720 px of the sheet, so the ask is
    /// the plane, not a band of it. It is therefore painted as the
    /// picture's front: after every animal, prop and the lion himself, and
    /// together with the placements the level hung on it (`plany=` — the
    /// wall and its target, the głaz under it, four plants, the chain-hung
    /// metal, the dripping ceiling and what it releases), because a plane's
    /// picture is ONE picture. Boxes, prices and physics are untouched:
    /// this moves paint and nothing else, and it is asked of the record,
    /// so the other three staged bundles paint exactly as they did
    /// (`is_the_foreground_plane` answers false for all nine of their
    /// planes — pinned below). Law and the measured numbers:
    /// docs/rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE.
    pub(crate) fn foreground_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        self.paint_planes(sprites, Planes::InFrontOfTheActors, sim_dt);
    }

    /// One pass over the level's planes, in the order the `tlo=` list
    /// names them: a plane's picture is ONE picture — its sheet, tiled
    /// across the view, and then the placements the level hung on it at
    /// that plane's drift. Which planes a pass paints is the level's own
    /// `speed=` word answering (`is_the_foreground_plane`), never this
    /// engine's taste.
    fn paint_planes(&mut self, sprites: &mut Vec<Sprite>, which: Planes, sim_dt: f32) {
        if !self.app.show_bg {
            return;
        }
        let Some(level) = &self.world.level else {
            return;
        };
        for position in planes_of(&level.manifest.layers, which) {
            self.plane_picture(sprites, position);
            self.plane_riders(sprites, position, sim_dt);
        }
    }

    /// A plane's own sheet, tiled across this view (`backdrop_tiles`).
    fn plane_picture(&self, sprites: &mut Vec<Sprite>, position: usize) {
        let (Some(level), Some(camera)) = (&self.world.level, &self.world.camera) else {
            return;
        };
        let Some(layer) = level.manifest.layers.get(position) else {
            return;
        };
        let Some(tex) = level.layers.get(&layer.name) else {
            return;
        };
        let (_, world_height) = world_size(level);
        let (layer_width, layer_height) = (layer.size.width, layer.size.height);
        for [left, top] in backdrop_tiles(layer, camera, world_height) {
            sprites.push(Sprite {
                tex: *tex,
                src: [0, 0, layer_width, layer_height],
                dst: [left, top, layer_width as f32, layer_height as f32],
                mode: SpriteMode::Normal,
            });
        }
    }

    /// The pictures the level hung on this plane. `plany=` says which
    /// plane a placement cell belongs to, and the engine runs each plane's
    /// art and then its objects — so ZARIA.01's background snake and
    /// spider web, which `ANI3.DES` places, draw with the mid plan and
    /// drift at its 85/66 pace, not pinned to the world where they read as
    /// props floating in the air (`plane_shift`).
    fn plane_riders(&mut self, sprites: &mut Vec<Sprite>, position: usize, sim_dt: f32) {
        let (Some(level), Some(camera)) = (&self.world.level, &self.world.camera) else {
            return;
        };
        let Some(layer) = level.manifest.layers.get(position) else {
            return;
        };
        if layer.scroll == [100, 100] {
            // A plane that moves at the world's own pace IS the world:
            // nothing drifts and nothing rides (`plane_shift`,
            // `rides_a_plane`).
            return;
        }
        let shift = plane_shift(layer, camera);
        // Who walks this plane's pictures' rows. The level's own
        // animals hung on a plane have bodies of this engine
        // standing behind them (`level_build::actors`), and their
        // rows are their records' timelines; everything else on a
        // plane is drawn by the generic placed-object animator
        // below. Named once per plane here, because the answer is
        // per placement, not per frame.
        let bodies: HashMap<usize, usize> =
            self.world.creatures.iter().enumerate().map(|(at, animal)| (animal.src_index, at)).collect();
        // THE MARK ON A PICTURE PAINTS AFTER THE PICTURE IT IS ON. A wall set
        // piece's target is drawn ON its wall's own art — measured 2026-12-15,
        // the two sheets carry the same colour at every one of the 3 119 px
        // where their ink overlaps — so the mark must be pushed after the wall
        // it sits on, whichever order the level lists them in: `ena-03-wall`
        // asks for the mark's flash and its walking frames, and with the wall
        // pushed later the accepted picture carried the WALL's colour at all
        // 80 px where the two sheets disagree. Only the mark defers; the order
        // among everything else on the plan stays the level's own.
        let riders = plane_paint_order(&level.manifest.objects, &self.world.hidden_objects, position);
        for index in riders {
            let object = &level.manifest.objects[index];
            // A chain-hung anchor draws the row of its own swing the
            // PHYSICS reached — the one row its metal's box is asked
            // at (`level_build::Anchor`, `combat::answer_the_chain_-
            // hung_anchors`), the same law the volcanoes and the
            // lightning are drawn on.
            if let Some(anchor) = self.world.anchors.iter().find(|anchor| anchor.object == index) {
                if let Some(mut sprite) = anchor_sprite(level, object, anchor) {
                    sprite.dst[0] += shift.0;
                    sprite.dst[1] += shift.1;
                    sprites.push(sprite);
                }
                continue;
            }
            // A DRIPPING CEILING draws the row of its swell the PHYSICS
            // reached, and every drop it has released at the place that
            // fall has reached — one row, one clock, the anchors' law
            // again. The drops draw with their generator, in the plane
            // pass, where the plan they were released from stands them:
            // this is the pass a falling drop is drawn in, and paint
            // order is a picture question only — the price of a drop is
            // asked in the physics, at the same row this draws
            // (`level_build::CeilingDrip`, `combat::answer_the_drip*-
            // ping_ceiling`).
            if let Some(drip) = self.world.drips.iter().find(|drip| drip.object == index) {
                if let Some((state_index, frame, mirrored)) = drip.shown_picture(object, &level.manifest)
                    && let Some(mut sprite) = object_state_sprite(level, object, state_index, frame, mirrored)
                {
                    sprite.dst[0] += shift.0;
                    sprite.dst[1] += shift.1;
                    sprites.push(sprite);
                }
                if let Some(member_index) = drip.member {
                    let member = &level.manifest.objects[member_index];
                    let post = (object.pos.left as f32 + shift.0, object.pos.top as f32 + shift.1);
                    for drop in &drip.released {
                        // A drop whose `A_DEAD` was asked draws nothing:
                        // the row it stands on has no ink in it, as the
                        // level drew it.
                        let Some((state_index, frame, mirrored)) =
                            drip.shown_drop_picture(drop, member, &level.manifest)
                        else {
                            continue;
                        };
                        if let Some(sprite) =
                            picture_at(level, member, state_index, frame, mirrored, (post.0, post.1 + drop.fallen))
                        {
                            sprites.push(sprite);
                        }
                    }
                }
                continue;
            }
            // A family member handed to a generator is not a prop at its
            // authored post either — the record does not place it, it hands
            // it to the generator. CITED: drawing these at (0,0) stacked
            // seven frozen drops at the world corner, and that is the bug
            // the machine above replaces.
            if self.world.drips.iter().any(|drip| drip.member == Some(index)) {
                continue;
            }
            // A placement this engine runs as a MACHINE draws the state its
            // machine reached — the same read `placement_sprites` makes below,
            // not its first frame. CITED, because this is where ENA.03's set
            // piece had lost its animation: the wall and its mark ride that
            // level's near plan (`plany=`), and since 2026-12-15 the near
            // plan's riders paint in this pass; the path below is the generic
            // placed-object animator, which has no animator to ask for a
            // machine-owned placement (`object_animator` refuses one) and fell
            // back to the authored first row. Measured 2026-12-15 at the
            // controls with the wall's chain run to its end — three bolts,
            // `A_RUN → A_DESTROY → A_IDLE` in the log — the picture still
            // carried 2 001/2 017 sampled ink px of the STANDING wall's frame
            // and 9/501 of the rubble's: the collapse was never drawn.
            // NO OTHER STAGED LEVEL IS REACHED HERE: a placement on a plan
            // that moves at the world's own pace does not ride it
            // (`rides_a_plane`), and RAN.01/ZARIA.01/ZARIA.02 put every
            // machine they claim on exactly that plan (their `plan1` at
            // `speed=100,100`), so they are drawn by the pass below, as they
            // have been. The census of 2026-12-15 over all four cooked
            // manifests: the only claimed machines on a drifting plan are
            // these two.
            if let Some(gadget) = self.world.gadgets.iter().find(|gadget| gadget.src_index == index) {
                let (frame, mirrored) = gadget.current_frame(object);
                if let Some(mut sprite) = object_state_sprite(level, object, gadget.state_index(), frame, mirrored) {
                    sprite.dst[0] += shift.0;
                    sprite.dst[1] += shift.1;
                    sprites.push(sprite);
                }
                continue;
            }
            let body = bodies.get(&index).map(|at| &self.world.creatures[*at]);
            let anim = &mut self.world.object_anims[index];
            if let Some(sprite) = plane_object_sprite(level, object, anim, body, sim_dt, shift) {
                sprites.push(sprite);
            }
        }
    }

    /// Every placement of the level, in the original's order
    /// (`draw_order`), each drawn through whatever body of this engine
    /// owns it (`level_build::Owner` answers who).
    // Every placement of the level pushed as a sprite in the original's
    // order, through whichever body owns it: the push order IS the draw
    // order (docs/rendering-and-camera.md, "Draw order is exactly
    // sprite-push order"), so the sequence and the branches that answer
    // for each owner belong in one function.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn placement_sprites(&mut self, sprites: &mut Vec<Sprite>, blink_off: bool, sim_dt: f32) {
        let Some(level) = &self.world.level else {
            return;
        };
        // Backdrop scenery first, interactive props/actors after
        // (see `draw_order`); within each group, manifest order.
        // Actors draw through their live Creature body; everything
        // else at the authored position.
        let order = draw_order(&level.manifest.objects);
        for &object_index in &order {
            if self.world.hidden_objects.contains(&object_index) {
                continue; // a collected authored object (fruit) is gone
            }
            if self.world.volcano_smoke.contains(&object_index) {
                continue; // the level's gas is drawn over the figure (`gas_sprites`)
            }
            let object = &level.manifest.objects[object_index];
            // THE LEVEL'S OWN BALLOON, PARKED: drawn at its mooring line
            // with its ladder NOT let down — the ladder belongs to the
            // states that let it down (`parked_balloon_sprite`). This asks
            // only which placement the level moors its lion's balloon at,
            // never whether he is riding it: the word is about the balloon
            // standing there while he walks to it.
            if self.world.balloon_mount == Some(object_index) {
                if let Some(rows) = object.anims.first()
                    && let Some(sprite) = parked_balloon_sprite(level, object, 0, rows.frame as usize, rows.mirrored)
                {
                    sprites.push(sprite);
                }
                continue;
            }
            // A volcano is drawn at the state ITS OWN RECORDS' CHAIN has
            // reached, which the physics is what runs: the column that is on
            // screen is the column that is standing, and the vent that is on
            // screen is the vent the lion can be held out at.
            if let Some(volcano) =
                self.world.volcanoes.iter().chain(self.world.lava.iter()).find(|asked| asked.object == object_index)
            {
                if let Some(sprite) = volcano_sprite(level, object, volcano) {
                    sprites.push(sprite);
                }
                continue;
            }
            // THE LEVEL'S OWN LIGHTNING is drawn at the row its own chain
            // reached, and a row the level drew with no ink in it draws
            // nothing (`lightning_sprite`).
            if let Some(flash) = self.world.lightning.iter().find(|flash| flash.object == object_index) {
                if let Some(sprite) = lightning_sprite(level, object, flash) {
                    sprites.push(sprite);
                }
                continue;
            }
            // A picture the level authored inside an animal's own record
            // (the rhino's armour, `PICT,panc.seq` under `NOSOROG`) is
            // not a thing standing at the coordinates it names, and it is
            // not a coat worn by the body: it is what that animal leaves
            // at the place it is defeated, and it is drawn there and
            // nowhere else. See `attached_pictures`.
            if object.attached_to.is_some() {
                if let Some(sprite) = left_behind_sprite(level, object, object_index, &self.world.left_behind) {
                    sprites.push(sprite);
                }
                continue;
            }
            if !self.app.show_bg && is_decor(object) {
                continue; // the test view: painted scenery out, as the layers are
            }
            // An object the level puts on one of its parallax planes
            // belongs with that plan and is drawn with it, above —
            // never pinned to the world at its raw coordinates.
            if rides_a_plane(&level.manifest.layers, object).is_some() {
                continue;
            }
            // A waterfall whose head a boulder has taken stops being
            // drawn at all: the column, the flow and the splash of that
            // one authored set go together.
            if self.world.falls.iter().any(|fall| fall.has_member(object_index) && !fall.flowing()) {
                continue;
            }
            // The column of a fall that still falls is one tall strip,
            // and what the level gives it is not frames but how far it
            // runs: its own rows slide down inside the same box and
            // start again at the top, which is water falling. The crest
            // over its head and the splash at its foot play their rows.
            if let Some(fall) = self.world.falls.iter().find(|fall| fall.flowing() && fall.is_column(object_index)) {
                sprites.extend(column_sprites(level, object, fall.column_scroll()));
                continue;
            }
            let anim = &mut self.world.object_anims[object_index];
            // A question-mark box in the middle of a pick is showing its
            // own `A_WAIT`, and that state has no picture of its own:
            // its one row is the pacing hold `0,100`, which on this
            // engine's rules keeps the last one drawn (`NO_ART_FRAME`).
            // So the box stands there holding still for the level's own
            // 350 ms — not wobbling its idle on, and not gone.
            if self.world.surprises.iter().any(|surprise| surprise.src_index == object_index && surprise.popping()) {
                if let Some(sprite) = shown_state_sprite(level, object, anim, 0.0, 0) {
                    sprites.push(sprite);
                }
                continue;
            }
            if let Some(gadget) = self.world.gadgets.iter().find(|gadget| gadget.src_index == object_index) {
                let (frame, mirrored) = gadget.current_frame(object);
                let state = gadget.state_index();
                if let Some(sprite) = object_state_sprite(level, object, state, frame, mirrored) {
                    sprites.push(sprite);
                }
                continue;
            }
            // The lake draws its live state — the running strip and
            // the still pool are different sheets of the same box.
            if let Some(water) = self.world.water.as_mut().filter(|water| water.src_index == object_index) {
                let (frame, mirrored) = water.step_frame(object, sim_dt);
                if let Some(sprite) = object_state_sprite(level, object, water.state_index(), frame, mirrored) {
                    sprites.push(sprite);
                }
                continue;
            }
            // …and the boulders draw at their bodies, rolling.
            if let Some(boulder) = self.world.boulders.iter().find(|boulder| boulder.src_index == object_index) {
                let (frame, mirrored) = boulder.current_frame(object);
                if let Some(sprite) =
                    actor_sprite(level, boulder.sheet(object), frame, mirrored, boulder.centre, boulder.foot_line)
                {
                    sprites.push(sprite);
                }
                continue;
            }
            // …and a placement whose own body has moved it onto one of
            // the states it carries draws through THAT state: a crown
            // he has reached plays its `A_TWIST`, a balloon he has
            // popped plays its `A_DEAD` burst. The rows read here and
            // the rows the body started the animator on must be the
            // same rows: state 0 is the rest loop, and reading a
            // burst's row numbers out of it draws the balloon
            // wobbling where the level drew a burst of smoke.
            // …and a crown the level stood behind its wall draws NOTHING
            // before that wall has come down — not a dimmed copy, not the
            // same picture with a hole in it: the pass does not reach it
            // (`entities::Crown::waits_for_wall`, opened by
            // `entities::open_the_fallen_walls_crowns` the tick the
            // wall's chain ends). His words of 2026-12-15, at the wall:
            // "a crown with a checkpoint should appear… currently the
            // crown is visible at all times".
            if self.world.crowns.iter().any(|crown| crown.src_index == object_index && crown.waits_behind_a_wall()) {
                continue;
            }
            let shown = self
                .world
                .crowns
                .iter()
                .find(|crown| crown.src_index == object_index)
                .map(|crown| crown.showing(object))
                .or_else(|| {
                    self.world
                        .balloons
                        .iter()
                        .find(|balloon| balloon.src_index == object_index)
                        .map(|balloon| balloon.showing(object))
                });
            if let Some(state) = shown {
                if let Some(sprite) = shown_state_sprite(level, object, anim, sim_dt, state) {
                    sprites.push(sprite);
                }
                continue;
            }
            if self.world.object_owners.get(object_index) == Some(&Owner::Actor) {
                // `--no-creatures`: no body, and NO picture in its place
                // either (asked 2026-12-05: "--no-creatures should also
                // disapears models of creatures, currently texture still
                // left in game"). An animal's placement is not a prop with
                // an actor bolted on: the one word that takes the animal
                // out of the run takes its picture with it, so the level
                // reads as a level with nothing moving in it. Falling
                // through to the prop path below drew its first frame at
                // its authored spot — a texture standing in for a body
                // the launch had just said was out.
                if self.world.no_creatures {
                    continue;
                }
                // EVERY body this placement stands for, drawn. A
                // generator's strip runs more birds than the level placed
                // (`level_build::birds_of_a_strip`), and each copy carries
                // its member's own record and the SAME `src_index` — so one
                // placement can own ten bodies, and `World::step_bodies`
                // asks every one of them. Reading only one of them (a
                // `binary_search` for the index) drew one bird while ten
                // flew: the body the balloon met had no picture at all,
                // which is what the player saw as damage out of nowhere
                // (2026-12-08: "baloon not touching flying bird but demage
                // was counted" — and the same reason the density words of
                // 2026-12-07 and -08 kept reading as too few birds: the
                // stream's extra birds were real bodies and invisible). The
                // list is built placement by placement in manifest order
                // (`level_build::animals`) and the one later append re-sorts
                // it (`lake_answers_what_it_held`), so a placement's bodies
                // are contiguous here and a pair of partition points finds
                // the whole run.
                let bodies =
                    &self.world.creatures[body_slots(&self.world.creatures, object_index, |body| body.src_index)];
                for animal in bodies {
                    if !animal.in_the_picture(self.world.camera.as_ref().map_or(0.0, |camera| camera.left)) {
                        // The level's own bird, before its end stage: no
                        // picture at all, not a hidden body
                        // (`Creature::in_the_picture`, the user, 2026-12-07:
                        // "yellow bird should appears at the end and it is
                        // boss shouldnt appears before").
                        continue;
                    }
                    if blink_off && animal.blinking() {
                        continue; // the animal's own answer to a blow that landed
                    }
                    let (anim_index, frame, mirrored) = animal.current_frame(object);
                    if creatures::is_swimmer(object) {
                        let sheet = &object.anims[anim_index].sheet;
                        let ring =
                            self.world.water_tracks.get(sheet).and_then(|track| track.get(frame)).copied().unwrap_or(0);
                        sprites.extend(swimmer_sprites(
                            level,
                            ring,
                            sheet,
                            frame,
                            mirrored,
                            animal.centre,
                            animal.foot_line,
                            self.world.tunables.swimmer_leap_stretch,
                        ));
                        continue;
                    }
                    if let Some(sprite) = actor_sprite(
                        level,
                        &object.anims[anim_index].sheet,
                        frame,
                        mirrored,
                        animal.centre,
                        animal.foot_line,
                    ) {
                        sprites.push(sprite);
                    }
                }
                if !bodies.is_empty() {
                    continue;
                }
                // An animal this engine never armed (the one case
                // `actors()` leaves out) still draws the picture its
                // record placed — the fallback under the actor path,
                // unchanged.
            }
            push_placed_picture(level, object, anim, sprites, sim_dt);
        }
    }

    /// THE STORM LITS THE WHOLE PICTURE while one of the level's lightnings
    /// stands: the brightness of everything the level drew goes up. That is the
    /// word for it, 2026-12-10 — "should be flash effect on whole screen", and
    /// when asked what a flash effect meant, "brightes of screen should be
    /// increase for lighting appears". The level drew no whole-screen light, so
    /// this is the one white pixel of `assets::LevelAssets::light_px` laid
    /// across the view and kept at the strength the storm carries: full at the
    /// strike, out by the end of the record's own flash
    /// (`level_build::Lightning::the_strikes_length_seconds`). The length is the
    /// striking placement's rows, and the fade is the shape those rows already
    /// have — their ink stands for one row and their next row draws none — so
    /// nothing about the light is invented but the fact that the sky can light
    /// the screen, which is what the word asked for.
    pub(crate) fn the_storms_light(&self, out: &mut Vec<Sprite>) {
        let strength = self.world.storm.how_lit();
        if strength <= 0.0 {
            return;
        }
        let (Some(level), Some(camera)) = (&self.world.level, &self.world.camera) else {
            return;
        };
        out.push(Sprite {
            tex: level.light_px,
            src: [0, 0, 1, 1],
            dst: [camera.left, camera.top, camera.view_width, camera.view_height],
            mode: SpriteMode::Lit(strength),
        });
    }

    /// THE LEVEL'S GAS, OVER THE FIGURE (the user, 2026-12-07, at the
    /// volcano stage: "balloon with lion should fly in back of smog/dym
    /// from volcanno not foreground"). A `dym` placement is the class's own
    /// word for smoke, and the level names that list itself:
    /// `animacje=none,wulkany.des,dymy.des`. This engine already says the
    /// smoke is no kind of body (`level_build::the_volcanoes`: "gas is not
    /// a thing to fly into") — and it is not behind the player either: gas
    /// is what the air there IS, so a balloon that flies into a plume is
    /// seen INSIDE it. Asked after the figure for exactly that reason, and
    /// before the interface, which is never behind anything. Measured over
    /// every staged bundle, only ran-01 holds the element — 102 of its 133
    /// `DNGANI` placements; the class's art elsewhere is `fire`, `miecz`
    /// and numbered members — so no other level's picture moves.
    pub(crate) fn gas_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        if self.world.volcano_smoke.is_empty() {
            return;
        }
        let Some(level) = &self.world.level else {
            return;
        };
        for object_index in self.world.volcano_smoke.clone() {
            let (Some(object), Some(anim)) =
                (level.manifest.objects.get(object_index), self.world.object_anims.get_mut(object_index))
            else {
                continue;
            };
            push_placed_picture(level, object, anim, sprites, sim_dt);
        }
    }

    /// What is in the air, and the ground as solid lines when the
    /// debug view asks for them.
    pub(crate) fn air_and_ground_sprites(&mut self, sprites: &mut Vec<Sprite>) {
        let Some(level) = &self.world.level else {
            return;
        };
        // What is in the air: the fruit the lion let go, flying the
        // record its own class carries, and the smoke it turned into
        // where it stopped. Drawn after the level and its animals so a
        // body that crosses them is never hidden by them.
        for thrown in &self.world.thrown {
            let object = &level.manifest.objects[thrown.src_index()];
            let (anim, frame, mirrored) = thrown.frame_to_draw(object);
            let (centre, foot_line) = thrown.pos();
            if let Some(sprite) = actor_sprite(level, &object.anims[anim].sheet, frame, mirrored, centre, foot_line) {
                sprites.push(sprite);
            }
        }
        // …and the bolts of a level whose lion throws what no record
        // places: drawn from the unclaimed kit the load named
        // (`harpoon::find_bullet_art`), the frame the direction says.
        for bolt in &self.world.bolts {
            let Some(kit) = self.world.bolt_kit.as_deref() else { continue };
            let (centre, line, axis) = bolt.pose();
            let frame = crate::harpoon::bullet_frame(axis);
            if let Some(sprite) = actor_sprite(level, kit, frame, false, centre, line) {
                sprites.push(sprite);
            }
        }

        // The ground as SOLID lines: on with `G`, and always on when the
        // backdrops are off (`--no-bg`, `B`) — without the painted level
        // the ground line is the level, and the test view needs it.
        if (self.app.show_ground || !self.app.show_bg)
            && let Some(dtex) = self.app.debug_tex
        {
            sprites.extend(ground_line_sprites(&self.world.ground_lines, dtex));
        }
    }

    /// The figure himself — or the armor's lens, when the mask is worn.
    /// Split from the interface because the level's GAS is drawn between
    /// them: a plume of the level's own smoke is in front of the figure it
    /// covers (`gas_sprites`, the user, 2026-12-07), while the interface is
    /// never behind anything.
    pub(crate) fn figure(&mut self, sprites: &mut Vec<Sprite>, frame_index: usize, blink_off: bool) -> Option<Lens> {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return None;
        };
        // THE MOUNT HE RIDES STANDS AT HIS FEET: the placement went
        // out of the world at the meet (`take_mount_boarded`), and
        // the ride draws its picture from the mount's own machine —
        // the live state and frame of the `A_RUN` rows kept running
        // by `gadgets::keep_the_mount_running` — hung from his body
        // the way an animal's art hangs from an animal
        // (`actor_sprite`, the ink-not-canvas law). Drawn FIRST: he
        // rides the animal, so the animal's picture stands under his
        // and his ink reads over it. The blink belongs to HIS body,
        // not to the mount — the i-frame flickers the lion, and the
        // ride he is on stays in the picture.
        if let Some(src) = lion.mounted_on()
            // The seated pair is ONE picture: when the level states its
            // end in that art (the meet seated him, 2026-12-13) his own
            // rows' cells carry the animal, and no separate mount may
            // stand at his feet under it.
            && !lion.ride_draws_his_own_pair()
            && let Some(gadget) = self.world.gadgets.iter().find(|gadget| gadget.src_index == src)
            && let Some(object) = level.manifest.objects.get(src)
        {
            let (frame, mirrored) = gadget.current_frame(object);
            let sheet = object.anims[gadget.state_index()].sheet.as_str();
            if let Some(sprite) = actor_sprite(level, sheet, frame, mirrored, lion.centre, lion.foot_line) {
                sprites.push(sprite);
            }
        }
        // The figure himself — unless the armor is worn. Then he is not
        // drawn at all: his silhouette becomes a lens, and the world
        // behind him shows through it, pulled along the shape's edge.
        // The mark of the armor IS the bending (the user asked it so,
        // 2026-11-30); the ring of the level's own sparkles this engine
        // borrowed as a mark before that goes, and the mask needs no
        // visible body: the frame's alpha is the shape, outline mode or
        // not.
        let mut armor_lens = None;
        if !(blink_off && lion.blinking())
            && let Some(sprite) =
                lion_sprite(level, lion, frame_index, self.world.inventory.selected(), self.world.powers.lion_mode())
        {
            if self.world.powers.active(Effect::Invincibility) {
                armor_lens = Some(Lens { mask: sprite, strength: ARMOR_BEND_PX, band: ARMOR_BAND_PX });
            } else {
                sprites.push(sprite);
            }
        }
        armor_lens
    }

    /// The authored interface, then the picture of a spent life, which
    /// replaces everything above it.
    pub(crate) fn interface(&mut self, sprites: &mut Vec<Sprite>, action: Action) -> bool {
        let (Some(level), Some(lion), Some(camera)) = (&self.world.level, &mut self.world.lion, &self.world.camera)
        else {
            return false;
        };
        // HUD: the authored interface — energy head + lives digits
        // bottom-left, the item slot bottom-right — every pixel and
        // position from this level's `belka.des` belt (see
        // `present::hud_sprites`).
        if action != Action::Death {
            // The meter reads whichever health the run is spending: the
            // balloon shell while a ride carries him, his own energy on
            // foot (`Lion::health_at_stake`).
            let (energy, full) = lion.health_at_stake();
            let read = HudReading {
                energy,
                full,
                lives: self.world.lives,
                crown_parts: self.world.crown_parts,
                crown_won_at: self.world.crown_won_at,
                phys_steps: self.phys_steps,
            };
            sprites.extend(hud_sprites(&self.world.inventory, level, camera, &read, self.app.launch.hud_scale));
        }

        // THE PICTURE OF A SPENT LIFE — as the original game shows it
        // (the user, 2026-11-30): not inside the world at all. The
        // screen goes black and the deflation plays at the CENTRE of
        // it, at the fraction of the picture its frames held on the
        // original's screen (see `present::death_screen_sprites`). The world
        // and its clock run on behind the black — the deflation is
        // physics ticks like any other state, and animals, water and
        // script keep their seconds — only the picture is the death's.
        let death_cut = action == Action::Death;
        if death_cut {
            // The cut's own rows and the row it is on, and the seconds
            // it has been running: his picture is framed by the
            // ANIMATION's clock — those rows at the pace they are played
            // at — and never by the length the tune gave the cut, which
            // says nothing about how fast a blown lion travels.
            let (rows, row, elapsed, state_sheet) =
                self.world.death_timeline.as_ref().map_or((&[] as &[(usize, u32)], 0, 0.0, ""), |timeline| {
                    (
                        &timeline.timeline[..],
                        lion.animator().row().min(timeline.timeline.len().saturating_sub(1)),
                        lion.deflation_seconds() - deflation_way_in_seconds(&timeline.timeline[..]),
                        timeline.sheet.as_str(),
                    )
                });
            *sprites = death_screen_sprites(
                level,
                self.app.black_tex,
                state_sheet,
                rows,
                row,
                elapsed,
                camera.view_width,
                camera.view_height,
                &self.world.tunables,
            );
        }
        death_cut
    }
}

/// The one way a placement this engine does not drive is drawn: its own
/// animator's next row — or its authored first frame where it has no
/// animator — through `object_sprite`, at its authored position. The
/// placement pass and the gas pass both end here, so the two cannot drift
/// apart on what row a placement is showing.
fn push_placed_picture(
    level: &crate::assets::LevelAssets,
    object: &ll_cook::manifest::PlacedObject,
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

/// Where one authored backdrop layer sits for this camera: the list of
/// destination rectangles, in world coordinates, to draw its art over.
///
/// The authored `speed` percent per axis (`BakedLayer::scroll`) is how
/// fast the layer follows the camera: 100 pins it to the world (the
/// main backdrop), 39 lets it crawl at 39% of the camera's pace. The
/// two axes have separate numbers in the data (`39,40;85,66;100,100`),
/// so the backdrop drifts on both — sideways AND up/down, in both
/// directions, not only as the level scrolls right.
///
/// Two rules keep the picture whole while it drifts:
///
/// - a layer narrower than the view repeats sideways, because the
///   authored plans are smaller than the 2240px level;
/// - a backdrop never uncovers the top of the view. The plans were
///   painted with their ground lines aligned (the far one is 475px of
///   a 700px world), so pure bottom alignment would leave the sky
///   missing up high: instead the layer is pulled up to cover, which
///   is what the reference shows — the far layer's own sky band sits
///   at the top of the frame at ground level, and no band of repeated
///   jungle ever appears
///   (`reference/video/zax37/ZARIA.01.mkv`, the high-branch shots).
pub(crate) fn backdrop_tiles(layer: &BakedLayer, camera: &FollowCam, world_height: f32) -> Vec<[f32; 2]> {
    let layer_width = layer.size.width as f32;
    let (left, top) = backdrop_anchor(layer, camera, world_height);
    let first = ((camera.left - left) / layer_width).floor() as i64;
    let last = ((camera.left + camera.view_width - left) / layer_width).floor() as i64;
    (first..=last).map(|tile_index| [left + tile_index as f32 * layer_width, top]).collect()
}

/// A layer's own top-left for this camera: the camera position scaled
/// by `1.0 - authored speed` on each axis, with the never-uncovers-the-
/// top rule on the vertical one — and the room rule below it, which
/// decides whether that vertical term may move this picture at all.
pub(crate) fn backdrop_anchor(layer: &BakedLayer, camera: &FollowCam, world_height: f32) -> (f32, f32) {
    let [authored_across, authored_down] = layer.scroll;
    let (fraction_across, fraction_down) = (authored_across as f32 / 100.0, authored_down as f32 / 100.0);
    let floor_line = world_height - layer.size.height as f32;
    (
        camera.left * (1.0 - fraction_across),
        if the_level_leaves_this_plan_no_vertical_room(layer, world_height) {
            // Pinned to the world's floor: this is where the level's own
            // picture paints its ground, and no camera position may lift it.
            floor_line
        } else {
            (floor_line + camera.top * (1.0 - fraction_down)).min(camera.top)
        },
    )
}

/// THE ROOM RULE (the owner, 2026-12-13: "seem be to high, looks like
/// that texture is above ground, is visible empty space below"). A plan
/// the level drew as tall as its own world or taller has nowhere to
/// drift: the room is the difference between the two, and it is none.
/// Such a plan keeps its bottom on the world's floor, where its own art
/// paints the ground, at every camera position; the authored vertical
/// percent is honoured wherever the level's own heights leave room for it
/// and nowhere they do not. CITED, NOT DROPPED:
/// ENA.03 writes `speed=59,59;100,100;130,130` for `plan3,plan2a,plan1a`,
/// and 130 is a real number the level authored — it is why its chain-hung
/// anchors drift at all (`combat::answer_the_chain_hung_anchors`). This
/// engine ran that percent on the vertical axis of a 700 px plan standing
/// in a 574 px world, which lifts the plan up to 64 px off the floor at
/// the lowest the default 1280x720 view goes (0.3 × the 214 px of camera
/// travel that view has): the level's painted seabed hung above its own
/// ground line with the mid plan bare underneath it. The authored number
/// keeps its horizontal half, and it keeps its vertical half for what the
/// level PLACED on that plan (`plane_shift`, where the alternative was
/// tried and measured); what it cannot buy a plan is room the level never
/// gave it, and that is only ever the plan's own picture.
fn the_level_leaves_this_plan_no_vertical_room(layer: &BakedLayer, world_height: f32) -> bool {
    layer.size.height as f32 >= world_height
}

/// Where a placement that RIDES one of the level's parallax planes
/// stands for this camera: `(dx, dy)` to add to the position the level
/// wrote. The level says which plane a placement belongs to in
/// `plany=` and how fast that plane drifts in `speed=`, and the two
/// combine into the original's own law: an object placed at x on a
/// plane scrolling at 85% shows at `x - 0.85·camera`, which is what
/// the reference build measures for the background snake in ZARIA.01.
/// A plane that moves at the world's own pace is the world: nothing is
/// added, and a placement the level never put on a plane stays exactly
/// where it was placed.
///
/// This is the plane's drift ONLY, and the two rules above that place a
/// plan's PICTURE — the bottom-alignment and the room rule — do NOT reach
/// here: where a plan's picture stands is one question, where the level
/// PLACED something on that plan another. So the authored percent runs
/// here on both axes, at every plan and every camera, and a body meets the
/// anchor, the snake or the web AT THE STANDING THIS FUNCTION GIVES IT,
/// which is where the draw puts that same picture: an object's picture
/// always moves with its own box, whatever the plan under it does. CITED,
/// NOT DROPPED, the asymmetry the room rule of 2026-12-13 leaves: on
/// ENA.03 its plan's art stands still while the chain-hung anchors that
/// ride it still drift at the authored 130%. Pinning the two together was
/// tried and measured, and it puts that anchor's metal into the lane every
/// accepted route of this level swims — no route of this level reaches its
/// mount any more. No record asks for that and the word was about a
/// texture, so the drift stands; if his own play at the window says those
/// anchors hang wrong over a still seabed, that word moves them.
pub(crate) fn plane_shift(layer: &BakedLayer, camera: &FollowCam) -> (f32, f32) {
    let (fraction_across, fraction_down) = (layer.scroll[0] as f32 / 100.0, layer.scroll[1] as f32 / 100.0);
    (camera.left * (1.0 - fraction_across), camera.top * (1.0 - fraction_down))
}

/// THE NEAR PLANE, AS THE LEVEL SAYS IT (**ENGINE LAW** of 2026-12-15,
/// docs/rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE).
/// `speed=` is a share of the camera, and this engine already reads it
/// both ways: under 100 the plan slides slower than the world and stands
/// behind what the world holds, at 100 it moves with the world and is the
/// world (`rides_a_plane`). OVER 100 is the third case, and it has a
/// plain meaning — the plan slides past the world FASTER than the world
/// does, which in a parallax picture is what nearer than the world is.
/// So the answer is the record's own number and nothing else: no level
/// name, no plane name, no artist's taste. Measured across the staged
/// bundles the day this law was written: ENA.03 writes
/// `speed=59,59;100,100;130,130`, and `plan1a` is its one plane over 100;
/// RAN.01 writes 40/80, 70/70, 100/100, ZARIA.01 39/40, 85/66, 100/100
/// and ZARIA.02 39/40, 70/66, 100/100 — nine planes, none over 100, so
/// their pictures cannot move under this law. The other way of scoping
/// it — the LAST plane in the `tlo=` list is the front plane — was
/// measured too and rejected: every staged bundle lists a last plane, and
/// three of them list it AT the world's pace, so that scope would paint
/// ZARIA.01's and RAN.01's main backdrop over their own actors and move
/// their accepted pictures for a word ENA.03 alone spoke.
pub(crate) fn is_the_foreground_plane(layer: &BakedLayer) -> bool {
    layer.scroll.iter().any(|&pace| pace > 100)
}

/// Which half of the level's planes one paint pass answers for: the ones
/// behind the actors, or the near plane the level's own `speed=` puts in
/// front of them (`is_the_foreground_plane`). Asked by the window
/// (`Game::paint_planes`) and by the windowless still
/// (`harness::shot_sprites`), so the two pictures order their planes the
/// same way.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Planes {
    BehindTheActors,
    InFrontOfTheActors,
}

/// Which of the level's planes a pass paints, in the order the `tlo=`
/// list names them. Asked of the records alone, so the answer can be read
/// at a manifest — and so that the window and the windowless still cannot
/// order a level's planes differently.
pub(crate) fn planes_of(layers: &[BakedLayer], which: Planes) -> Vec<usize> {
    let in_front = which == Planes::InFrontOfTheActors;
    layers
        .iter()
        .enumerate()
        .filter(|(_, layer)| is_the_foreground_plane(layer) == in_front)
        .map(|(position, _)| position)
        .collect()
}

/// THE ORDER ONE PLAN'S PICTURES ARE PUSHED IN — the level's own manifest
/// order, with ONE exception. A wall set piece's marked target is the mark
/// drawn ON its wall's own picture: measured 2026-12-15 over the two cooked
/// sheets, they carry the same colour at every one of the 3 119 px where
/// their ink overlaps, and at the 80 px where they disagree the accepted
/// picture carried the WALL's colour at all 80 — the mark was there and
/// painted under, which is the owner's "currently the object is transparent"
/// (his list of 2026-12-15, item 12). So the mark is pushed after the wall
/// it is drawn on. `sort_by_key` is stable, so nothing else moves and no
/// other order on the plan changes; and the scope is the family, not the
/// level — `is_wall_target` is `SKALA_A`, which no staged level but ENA.03
/// places (`gadgets::tests::the_wall_answers_the_bolt_and_never_the_lions_-
/// body`), so the picture of every other plan in this repository is the
/// manifest's own order, pinned below.
pub(crate) fn plane_paint_order(objects: &[PlacedObject], hidden: &[usize], position: usize) -> Vec<usize> {
    let mut riders: Vec<usize> = objects
        .iter()
        .enumerate()
        .filter(|(index, object)| object.plane == Some(position) && !object.raw && !hidden.contains(index))
        .map(|(index, _)| index)
        .collect();
    riders.sort_by_key(|index| usize::from(is_wall_target(&objects[*index].kind)));
    riders
}

/// The sheet the lion's current state draws from. Every name here is
/// the one that state's record names: `seq=fight` for the machete and
/// `seq=fight2` for the packa, `seq=hit` for the reaction, and
/// `A_FIGHT_END`'s own `seq=fight` — which is also the packa's exit,
/// as its chain says.
pub(crate) fn lion_sheet_name(action: Action, rope: bool, held: Option<ItemKind>) -> &'static str {
    let packa = matches!(held, Some(ItemKind::Packa));
    match action {
        Action::Walk => "walk",
        Action::Idle => "idle",
        Action::Air => "jump",
        Action::Climb => {
            if rope {
                "climb_r"
            } else {
                "climb"
            }
        }
        Action::LookUp => "look_up",
        Action::LookDown => "look_dn",
        // The wind-ups are not their own art: `A_KAMIEN_PR` is `seq=stone`
        // and `A_KILOF_PR` is `seq=use` — the real gesture's sheet, wound
        // up and back down — so which of the two to draw is decided by
        // the tool the state was started with. ZARIA.02's `A_KONEWKA`
        // names `seq=water`, its own sheet of the can at the shoulder.
        Action::Wind if matches!(held, Some(ItemKind::Pickaxe)) => "use",
        Action::Wind if matches!(held, Some(ItemKind::WateringCan)) => "water",
        Action::Wind => "stone",
        Action::Pry => "stone",
        Action::Throw => "throw",
        // The air throw is the `i` sheet — his record's `seq=i`, the
        // `i.png` the level carries (the user, 2026-12-03: "throwing
        // animation is in i.png").
        Action::ThrowUp => "i",
        Action::Chisel => "use",
        Action::Dive => "wet",
        Action::DiveOut => "dry",
        Action::Departure => "end",
        Action::Death => "death",
        Action::Hit => "hit",
        // The Walkman. `[A_TO_BOR]`'s own word is `seq=idle` — he is
        // still standing when its rows begin — and `[A_BORRING]`/
        // `[A_BOR_END]` both say `seq=borring`, the sheet the wait lives
        // in. The sit's LAST five rows are the exception: they name
        // `borring` themselves, and `lion_sheet` draws the row he is on.
        Action::Walkman => "idle",
        Action::Boring | Action::BoringEnd => "borring",
        Action::FightEnd => "fight",
        Action::Fight if packa => "fight2",
        Action::Fight => "fight",
        Action::FightDown if packa => "fight2_dn",
        Action::FightDown => "fight_dn",
        Action::FightUp if packa => "fight2_up",
        Action::FightUp => "fight_up",
        // A ride state names its OWN art word in its own record — RAN
        // spells them `uj01`, `uj11`, `uj02a` — so there is no second
        // name to ask here: the word the running state carries is what
        // `lion_sheet` falls back to (`Lion::running_sheet`).
        Action::BalloonWear
        | Action::BalloonToBalloon
        | Action::BalloonBoard
        | Action::BalloonFly
        | Action::BalloonLand
        | Action::BalloonSetDown => "",
        // The swim family names its OWN sheets by number (ENA spells
        // `0001` for the gait, `1001` for the other cycle) and writes
        // no `seq=` word for any of them: the state the gait runs IS
        // the picture, by the same `Lion::running_sheet` law.
        Action::ToSwim | Action::Swim | Action::SwimTurnBack | Action::SwimUp | Action::SwimDown => "",
        // The weapon poses likewise name their OWN sheets — ENA spells
        // them on the walk and aim sheets of `0013`–`0015`/`0023` —
        // and write no `seq=` word: the pose that runs IS the
        // picture, by the same `Lion::running_sheet` law.
        Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand => "",
        // The ending walk names its OWN sheets the same way — its
        // states carry their art on their rows, no `seq=` word — by
        // the same `Lion::running_sheet` law.
        Action::FinishLevel | Action::ChangeLevel => "",
    }
}

/// The lion's state whose ROWS are its art rather than its own `seq=`. On
/// this level exactly one: `[A_TO_BOR]`, which sits him down over the
/// `idle` sheet and takes the radio out over `borring` (census: `cargo run
/// -p ll_cook --example art_switches` — no other state of his writes such
/// a row, and no object script of this level writes one either).
pub(crate) fn row_art_state(level: &LevelAssets, action: Action) -> Option<&StateTimeline> {
    match action {
        Action::Walkman => find_timeline(&level.manifest.animations, "A_TO_BOR", "idle"),
        _ => None,
    }
}

pub(crate) fn lion_sheet<'a>(
    level: &'a LevelAssets,
    lion: &Lion,
    held: Option<ItemKind>,
) -> Option<&'a ll_cook::manifest::SpriteSheet> {
    let find = |name: &str| level.manifest.sheets.iter().find(|sheet| sheet.name == name);
    // A state whose rows name their own art draws the ROW he is on: that
    // row list IS its picture, and its `seq=` only says where it starts.
    if let Some(tl) = row_art_state(level, lion.action())
        && let Some((name, _)) = tl.row_art(lion.anim_row())
        && let Some(sheet) = find(name)
    {
        return Some(sheet);
    }
    let name = lion_sheet_name(lion.action(), lion.climbing_rope(), held);
    // Before the old `walk` reach: the sheet the state RUNNING names. The
    // load already said which of his records is the walk and which the
    // stand (RAN.01: both spell themselves `uj09`), the ride states carry
    // their own words every tick, and a level that answers the `seq=`
    // words of this engine — every accepted one — never gets here, which
    // its goldens keep proven unchanged.
    find(name).or_else(|| lion.running_sheet().and_then(find)).or_else(|| find("walk"))
}

/// The lion's body as the world meets it: the frame his state draws,
/// put where his position puts it, inset so a thrown-out arm or a
/// machete is not a shoulder. His BODY, always: while his balloon's
/// picture is running the drawn frame carries the envelope, the rope and
/// the ladder too, and none of those are anything the world can hit —
/// the same line `parked_balloon_sprite` draws scenery at and the body
/// does not take (the forty-third word, 2026-12-09). ENGINE READING: the original measures
/// shape boxes and never writes their numbers (its law is only "the
/// enemy's shape box against the player's" — reference PR-139); the
/// drawn frame is the only box the level actually states.
/// The range of bodies one placement stands for. The animals list is
/// built placement by placement in manifest order and a generator's
/// copies are appended right behind their member, so one `src_index`
/// owns a contiguous run and a pair of partition points finds all of
/// them — every bird the flock streams over that strip, not one of
/// them. The draw asks it at `placement_sprites`; the meets already
/// ask every body.
pub(crate) fn body_slots<T>(bodies: &[T], object_index: usize, src_of: impl Fn(&T) -> usize) -> std::ops::Range<usize> {
    bodies.partition_point(|body| src_of(body) < object_index)
        ..bodies.partition_point(|body| src_of(body) <= object_index)
}

pub(crate) fn lion_body(level: &LevelAssets, lion: &Lion, held: Option<ItemKind>) -> Option<(f32, f32, f32, f32)> {
    // THE GAIT'S BODY IS THE GAIT'S OWN, IN BOTH OF ITS ART CYCLES: the
    // pair is one state's picture and the cycle that draws half the
    // time is a cell 31 px taller than his body, so the world asks the
    // gait's own cell while the gait runs
    // (`Lion::gait_body_sheet` carries the records, the numbers and the
    // balloon's precedent). Every other state of his — the way in, the
    // steers, the ground poses, the ride — is a state of its own and is
    // met as the frame it draws.
    let find = |name: &str| level.manifest.sheets.iter().find(|sheet| sheet.name == name);
    let sheet = lion.gait_body_sheet().and_then(find).or_else(|| lion_sheet(level, lion, held))?;
    let frame = sheet.frames.first()?;
    let (left, top) = (lion.centre - frame.anchor.left as f32, lion.foot_line - frame.anchor.top as f32);
    Some((left + 8.0, top + 6.0, left + frame.width as f32 - 8.0, top + frame.height as f32 - 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::{ENERGY_AT_START, PHYS_DT, StepInput};
    use crate::terrain::Terrain;
    use crate::tunables::Tunables;

    /// A ground line's point, as the level's own records spell one.
    fn pt(across: i32, line: i32) -> ll_cook::manifest::PointI32 {
        ll_cook::manifest::PointI32 { left: across, top: line }
    }

    use crate::attached_pictures;
    use crate::config;
    use crate::playback::stretch_deflation;
    use ll_cook::manifest::Manifest;
    use ll_render::Renderer;
    use std::path::Path;
    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// The other bundle this pin needs: the cloud wall is RAN.01's.
    fn ran_01() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// THE CLOUD WALL PLAYS THE ROWS ITS OWN RECORD WRITES (the user,
    /// 2026-12-10: "clouds should be animated"). RAN.01 hangs 184 `chmury.des`
    /// pictures on its `plan2` plane — scroll (70,70) — and the level's own
    /// read stands a body of this engine behind every one of them
    /// (`level_build::actors`, then `Creature::sit_in_the_picture`), which both
    /// takes them out of the melee and walks their rows. But the draw asked
    /// `world.object_anims`, and `level_build::object_animator` answers `None`
    /// for an Actor-owned placement — so the plane pass fell to its fallback,
    /// the first frame of the first state, and the level's whole cloud wall
    /// stood frozen at frame 0 for as long as you looked at it: 184 placements
    /// whose records write 21 rows (90 of them 12 rows) at 500 ms each, drawn
    /// as one still picture.
    ///
    /// WHAT THIS PINS is the question `the_plane_pictures_frame` answers, and
    /// both of its readings: the frozen one, kept as the cited fallback it is,
    /// and the rows. The picture's POSITION is not in question here and does
    /// not move: the wall stays where the level hung it, at the authored post
    /// plus the plane's own drift, because the records' own bounds say the
    /// drift is the plane's, not each cloud's (see the law,
    /// docs/engine-conventions.md §A PLANE'S PICTURES MOVE THROUGH THEIR
    /// FRAMES, NOT ALONG THE PLANE).
    #[test]
    fn the_clouds_the_level_hung_on_its_plane_play_their_own_rows() {
        let manifest = ran_01();
        let (object_index, cloud) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "ZWIERZ" && object.plane == Some(1))
            .expect("RAN.01 hangs its cloud wall on its `plan2` plane");
        assert_eq!(crate::rides_a_plane(&manifest.layers, cloud), Some(1), "and the engine agrees it rides that plane");
        assert_eq!(manifest.layers[1].scroll, [70, 70], "whose own scroll is the wall's pace");
        let rows = cloud.anims.get(crate::creatures::run_anim_index(cloud)).expect("the cloud's own state");
        assert!(
            rows.timeline.len() > 1 && rows.timeline.iter().any(|(_, ms, _)| *ms > 0),
            "the record is a run of rows, not a still picture: {} rows",
            rows.timeline.len()
        );
        let named: Vec<usize> = rows.timeline.iter().map(|(frame, _, _)| *frame).collect();
        assert!(named.iter().any(|frame| *frame != named[0]), "and they name more than one frame: {named:?}");

        // THE FROZEN PATH, cited rather than dropped: with no body and no
        // animator the answer is the first state's still frame, forever. This
        // is what every one of the 184 drew before the word.
        let mut no_animator = None;
        for _ in 0..200 {
            assert_eq!(the_plane_pictures_frame(cloud, &mut no_animator, None, PHYS_DT), Some((named[0], false)));
        }

        // THE ROWS. The body the level's own read stands behind the placement
        // (`level_build::actors` builds it from this same record), walked on
        // the one call the game and the headless sim both use for it.
        let sheet = manifest
            .sheets
            .iter()
            .find(|baked| baked.name == rows.sheet)
            .expect("the cloud's sheet is baked into the bundle");
        let rest = &sheet.frames[crate::creatures::rest_frame(cloud)];
        let mut animal = crate::creatures::Creature::from_placed(
            object_index,
            cloud,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
            None,
        )
        .expect("a cloud the level placed is an actor, and the level put it in its picture");
        animal.sit_in_the_picture();
        let mut seen: Vec<usize> = Vec::new();
        let mut asked: Vec<(usize, bool)> = Vec::new();
        for _ in 0..rows.timeline.len() * 40 {
            animal.advance_playback(cloud, PHYS_DT);
            let (frame, mirrored) =
                the_plane_pictures_frame(cloud, &mut no_animator, Some(&animal), PHYS_DT).expect("the wall draws");
            if !seen.contains(&frame) {
                seen.push(frame);
            }
            asked.push((frame, mirrored));
        }
        assert!(
            seen.len() >= rows.timeline.len() - 2,
            "the wall walks its record's frames, not one of them: {} of {} seen",
            seen.len(),
            rows.timeline.len()
        );
        for (frame, mirrored) in &asked {
            let on_row = rows.timeline.iter().find(|(named_frame, _, _)| *named_frame == *frame);
            assert!(on_row.is_some(), "the wall draws {} which its record never names", frame);
            // The row's OWN mirror flag, not the body's travel: the picture
            // never moves, so there is no direction for it to face along.
            assert_eq!(*mirrored, on_row.expect("the row again, just asked").2, "mirrored as the row authored it");
        }

        // THE DIFFERENCE THAT MATTERS, pinned so it cannot be "tidied" back:
        // the same body asked the way a fighting animal is asked
        // (`current_frame`) mirrors by which way it travels, and a cloud built
        // facing its art's natural way — left, `creatures::from_placed`'s own
        // default — would answer the OPPOSITE mirror on every row this record
        // leaves unflipped. The wall would have spent the game facing the way
        // the level did not draw it.
        let (drawn_frame, drawn_mirror) =
            the_plane_pictures_frame(cloud, &mut no_animator, Some(&animal), PHYS_DT).expect("the wall draws");
        let (_, body_frame, body_mirror) = animal.current_frame(cloud);
        assert_eq!(body_frame, drawn_frame, "the frames are the body's, either way");
        assert_ne!(
            body_mirror, drawn_mirror,
            "and the mirror is not: the animal's is its travel ({body_mirror}), the wall's is its row ({drawn_mirror})"
        );
    }

    /// THE PICTURE STANDS ON THE BIRD, NOT ON THE CANVAS AROUND IT (the
    /// user, 2026-12-10: "animation of red bird is broken
    /// ([gptak_ra_nowy01.png] probably that)"). `gptak_ra_nowy01`'s rest
    /// frame is a 200×151 element canvas painting a 45×30 bird at
    /// (144,48): hanging the CELL from the body put that bird 66 px east
    /// of the body it fights with — and 66 px WEST of it the moment the
    /// frame mirrored, a fifth of the screen of jump every time the animal
    /// turned. `art_anchor` hangs the art instead, which is the same
    /// picture as every frame baked around its creature. Asked with the
    /// renderer's own placement maths, so the pin is the rectangle that
    /// reaches the screen.
    #[test]
    fn the_painted_bird_stands_on_its_body_whichever_way_it_faces() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let canvas = manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == "gptak_ra_nowy01")
            .and_then(|sheet| sheet.frames.get(3))
            .expect("the red bird's rest frame is baked");
        let ink = canvas.ink.expect("the bake walked its own pixels");
        let (centre, foot_line) = (4000.0f32, 240.0f32);

        for mirrored in [false, true] {
            let sprite = Sprite::anchored(
                TexId::zero(),
                [canvas.left, canvas.top, canvas.width, canvas.height],
                art_anchor(canvas),
                centre,
                foot_line,
                mirrored,
            );
            // Where the frame's cell landed…
            let (left, right) = if sprite.dst[2] < 0.0 {
                (sprite.dst[0] + sprite.dst[2], sprite.dst[0])
            } else {
                (sprite.dst[0], sprite.dst[0] + sprite.dst[2])
            };
            // …and where the bird inside it is, flipped with the cell.
            let (art_x, art_y, art_w, art_h) = (ink.left as f32, ink.top as f32, ink.width as f32, ink.height as f32);
            let (art_left, art_right) =
                if mirrored { (right - art_x - art_w, right - art_x) } else { (left + art_x, left + art_x + art_w) };
            // The law, in whole pixels: the bird's box is SYMMETRIC about
            // the body's centre line and its feet are on the body's line.
            // The anchor is a whole pixel, so a 45-px bird can sit one px
            // off true centre; the symmetry is what the break destroyed —
            // before it the box hung 66 px to one side, and jumped 133 px
            // when the frame mirrored.
            let off_centre = (art_left + art_right - 2.0 * centre).abs();
            assert!(
                off_centre <= 1.0 && art_right - art_left == art_w && sprite.dst[1] + art_y + art_h == foot_line,
                "the bird, mirrored={mirrored}, stands centred on its body with its feet on its line; it sat {off_centre} px off centre and {art_w}×{art_h} with its feet at {}",
                sprite.dst[1] + art_y + art_h
            );
        }

        // The frame baked around its art is unchanged by the law: its ink
        // IS its cell, so its anchor is the cell's foot-centre it has
        // always used.
        let tight = manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == "gptak_ra_uj01")
            .and_then(|sheet| sheet.frames.get(3))
            .expect("the other member's rest frame is baked");
        let as_cell = art_anchor(&ll_cook::manifest::SpriteFrame { ink: None, ..tight.clone() });
        let hangs = art_anchor(tight);
        assert!(
            hangs[0].abs_diff(as_cell[0]) <= 1 && hangs[1].abs_diff(as_cell[1]) <= 1,
            "a frame baked within a pixel of its art hangs where it always hung: {hangs:?} against {as_cell:?}"
        );
    }
    /// The second half of a spent life's cut travels, at a real pace, and
    /// it starts when the air goes out. The user, at the black screen
    /// (2026-11-30): "second part of animation shouldnt be centred, lion
    /// without air should go right"; then, at a travel spread over the
    /// length of the cut — "animation is ok, but it runing slower than
    /// animation indicate"; then, at a carry that began at the moment the
    /// life was spent and eased to a stop — "now it doing some jump right
    /// and walking in place". So: the puffing half keeps the centre line
    /// the original framed it by, the carry starts AT the first deflated
    /// row, and it goes at a picture-share per SECOND of the animation
    /// (`DEFLATION_CARRY_VIEW_PER_S`) whatever length the tune gave the
    /// cut and whatever pace its rows are held at.
    #[test]
    fn the_deflated_half_of_a_lost_life_s_cut_travels_at_its_own_pace() {
        let manifest = zaria();
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == "death").expect("the deflation's sheet");
        let timeline =
            manifest.animations.iter().find(|timeline| timeline.state == "A_DEAD").expect("the deflation's rows");
        let (view_width, view_height) = (640.0, 360.0);
        let rows = &timeline.timeline[..];
        // The cut's own clock: the seconds since the air went out, its
        // rows at the pace they are played at — the same arithmetic the
        // game's picture is framed by.
        let clock = |rows: &[(usize, u32)], row: usize| {
            let written: f32 = rows[..row].iter().map(|(_, duration)| *duration as f32).sum();
            written / rows::ROW_MS_IN_S - deflation_way_in_seconds(rows)
        };
        // Where the row timeline cut is on stands — his own centre line in the
        // picture.
        let centre = |rows: &[(usize, u32)], row: usize| {
            let (frame_index, _) = rows[row];
            let frame = &sheet.frames[frame_index];
            let duration =
                death_cut_placement(frame, sheet, clock(rows, row), view_width, view_height, &Tunables::default());
            duration[0] + frame.anchor.left as f32 * (view_height / 200.0)
        };
        let first = rows
            .iter()
            .position(|(frame_index, _)| *frame_index >= DEFLATION_STREAK_FRAME)
            .expect("the deflation has its deflated half");
        // The puffing half: one centre line, the original's framing, and
        // NO JUMP — the row the air goes out at is still centred.
        for row in 0..=first {
            assert!(
                (centre(rows, row) - view_width / 2.0).abs() < 1e-3,
                "the puffing half holds the centre of the picture: row {row}"
            );
        }
        // And it travels: every second of the animation carries him the
        // same share of the picture, monotonically, to timeline limit. Measured
        // on ONE frame, so what is compared is the carry and not the
        // frame's own anchor.
        let one = |rows: &[(usize, u32)], row: usize| {
            let frame = &sheet.frames[DEFLATION_STREAK_FRAME];
            death_cut_placement(frame, sheet, clock(rows, row), view_width, view_height, &Tunables::default())[0]
        };
        let carried = |rows: &[(usize, u32)], row: usize| one(rows, row) - one(rows, first);
        for row in first + 1..rows.len() {
            let seconds = clock(rows, row) - clock(rows, row - 1);
            let step = carried(rows, row) - carried(rows, row - 1);
            assert!(
                (step - DEFLATION_CARRY_VIEW_PER_S * view_width * seconds).abs() < 1e-3,
                "row {row} carries him for its own seconds: {step}"
            );
        }
        assert!(
            carried(rows, rows.len() - 1) <= DEFLATION_CARRY_VIEW * view_width + 1e-3,
            "the carry stays inside the cut"
        );
        // THE LAW the second complaint asked for: the speed belongs to the
        // animation's clock, never to the number of its rows. The same
        // picture crossed at TWICE the row length travels at the same
        // speed — so timeline cut held to timeline tune cannot slow the lion down by
        // holding its rows, and timeline cut played at the rows' own pace cannot
        // speed him up.
        let slow: Vec<(usize, u32)> = timeline
            .timeline
            .iter()
            .enumerate()
            .map(|(row_index, (frame_index, duration))| {
                (*frame_index, if row_index >= first { duration * 2 } else { *duration })
            })
            .collect();
        for half in 0..=(rows.len() - 1 - first) / 2 {
            assert!(
                (carried(&slow, first + half) - carried(rows, first + half * 2)).abs() < 1.0,
                "longer rows never speed the picture up: row {half}"
            );
        }
        // NO WALKING IN PLACE: held to its tune the cut runs long, and it
        // must still be carrying him at its LAST row — the limit is
        // reached with the cut, not halfway through it.
        let held = stretch_deflation(timeline, 14.8);
        let held_rows = &held.timeline[..];
        let last = held_rows.len() - 1;
        let last_step = clock(held_rows, last) - clock(held_rows, last - 1);
        assert!(
            (one(held_rows, last) - one(held_rows, last - 1) - DEFLATION_CARRY_VIEW_PER_S * view_width * last_step)
                .abs()
                < 1e-3,
            "the last row of the longest cut still carries him"
        );
        // And the pace is timeline real one: timeline lion blown across the picture,
        // crossing most of it over the deflated half of the cut, at timeline
        // share of the picture per second you can see with the eye.
        let crossed = carried(held_rows, last) / view_width;
        let ran = clock(held_rows, last);
        assert!(crossed > 0.5, "the deflated half crosses the picture: {crossed}");
        assert!(crossed / ran > 0.03, "a share of the picture a second is a walk, not a crawl: {}", crossed / ran);
    }
    /// Where that picture belongs. The animal it is written under WALKS —
    /// the rhino patrols `bounds=1680,1950` from the post at 1700 — so
    /// the one place the picture can mean anything for the rest of the
    /// level is where the animal fell. And its place is the one its own
    /// death art draws: `A_DEAD` throws the body off and leaves the
    /// armour on the ground, and the picture's art sits pixel-for-pixel
    /// at (24, 66) inside frame 9 of `nosorog_0004` — the LAST frame
    /// that draws it, a 116x98 frame anchored bottom-centre, which puts
    /// that armour at the animal's feet, its 92 px of art spanning
    /// body-centre −34…+58 unmirrored. That is exactly what anchoring
    /// the picture at its own registration point, −20 for a
    /// left-facing animal (left edge −33) and mirrored +20 for a
    /// right-facing one (art −59…+33), draws — within a pixel, both
    /// ways, which is the authored `PICT,…,20,29` read for the facing
    /// the animal actually died in.
    #[test]
    fn the_rhino_s_picture_is_left_where_its_own_death_art_lays_it() {
        let manifest = zaria();
        let rhino = manifest.objects.iter().find(|object| object.kind == "NOSOROG").expect("ZARIA.01 places a rhino");
        let (picture_index, picture) = attached_pictures(&manifest, rhino).next().expect("and its own picture");
        assert_eq!(rhino.bounds, Some([1680, 1950]), "and the animal it belongs to walks a 270 px beat");

        // While it walks the draw path holds nothing, so the picture is
        // not in the frame at all.
        assert_eq!(left_behind_at(&[], picture_index), None);

        // Beaten at the far end of that beat, lying where ITS FEET
        // stood, facing left: the picture lands as the last frame that
        // draws it draws it — at the feet' level, not at the absolute
        // height the line names.
        let (beaten_at, feet) = (1_930.0, 660.0);
        assert_eq!(
            left_behind_at(&[(picture_index, beaten_at, feet, Facing::Left)], picture_index),
            Some((beaten_at, feet, Facing::Left)),
            "the picture is found by the animal that carried it"
        );
        assert_eq!(
            left_behind_at(&[(picture_index + 1, beaten_at, feet, Facing::Left)], picture_index),
            None,
            "and by no other"
        );
        let (left, top, flipped) = fallen_picture_place(picture, beaten_at, feet, Facing::Left).expect("its own sheet");
        assert_eq!(
            left,
            beaten_at - 20.0,
            "left-facing draws the authored art as written — and its authored 20 px \
             to the LEFT, where the death frames put the armour; +20 is its back"
        );
        assert!(!flipped, "and unmirrored, exactly as those frames draw it");
        assert_eq!(top, feet, "bottom at the feet the body fell at, on any ground");
        assert_ne!(left, picture.pos.left as f32, "not at the coordinates its line names — that post is 230 px away");
        let (left, _, flipped) = fallen_picture_place(picture, beaten_at, feet, Facing::Right).expect("the other face");
        assert_eq!(left, beaten_at + 20.0, "right-facing mirrors the whole of it");
        assert!(flipped, "and draws the armour mirrored, as the death frames do");
    }
    #[test]
    fn every_lion_state_names_a_sheet_the_cook_actually_writes() {
        // A name the cook never wrote silently falls back to the walk
        // art (`lion_sheet`'s last `or_else`) — and that is exactly how
        // "squatting not work" happened: LookDown was mapped to
        // `look_down` while the cooked sheet is `look_dn`, so the
        // crouch drew a standing walk. Every state, with both hands
        // empty and the packa held, must name a sheet of this level.
        let manifest = zaria();
        let names: Vec<&str> = manifest.sheets.iter().map(|sheet| sheet.name.as_str()).collect();
        for action in [
            Action::Walk,
            Action::Idle,
            Action::Air,
            Action::Climb,
            Action::LookUp,
            Action::LookDown,
            Action::Pry,
            Action::Chisel,
            Action::Dive,
            Action::DiveOut,
            Action::Departure,
            Action::Hit,
            Action::FightEnd,
            Action::Fight,
            Action::FightDown,
            Action::FightUp,
        ] {
            for held in [None, Some(ItemKind::Packa), Some(ItemKind::Machete)] {
                let sheet = lion_sheet_name(action, false, held);
                assert!(names.contains(&sheet), "{action:?} holding {held:?}: no sheet {sheet}");
            }
        }
        assert_eq!(
            lion_sheet_name(Action::LookDown, false, None),
            "look_dn",
            "the squat draws the crouch art, not the walk it once fell back to"
        );
    }

    /// THE OTHER HALF OF THAT PIN — a level whose lion states name their
    /// sheets by NUMBER, so the `seq=`-word table above answers nothing.
    /// ENA.03 is that level: it writes no `A_DRAP`, no `idle`, no `look_dn`,
    /// and the engine's own ground poses — standing with nothing asked, and
    /// the two looks, one of which is the key a player holds while he sinks
    /// to the seabed — ask exactly those names. Measured at the shipped
    /// bundle before this was fixed, `lion_sheet` answered NONE for all three:
    /// a lion who reached the bottom of the level that is all water was
    /// invisible, and with no picture `lion_body` answered None too, so every
    /// `combat` ask bailed out and the fauna swam through him where he stood.
    /// What the level does draw for standing is the cell its own walk is
    /// spelled on: `[A_IDLE]` is spelled on `[A_WALK]`'s sheet (`0017`) and
    /// opens its rows on frame 0 — so the picture and the body are that cell,
    /// the same one he walks on, and the fix cannot trade a pose for a
    /// different body (`Lion::gait_body_sheet`'s one-state-one-body line).
    #[test]
    fn a_lion_standing_at_the_bottom_of_a_water_level_draws_and_keeps_his_body() {
        let Some((_device, level)) = belt_bundle_at("ena-03") else {
            eprintln!("skip: no GPU adapter for ENA.03's art");
            return;
        };
        let walk = find_timeline(&level.manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
        let cell = {
            let frame =
                &level.manifest.sheets.iter().find(|s| s.name == walk.sheet).expect("the walk's own sheet").frames[0];
            (frame.width, frame.height)
        };
        assert_eq!(
            find_timeline(&level.manifest.animations, "A_DRAP", "idle"),
            None,
            "this level writes no stand this engine asks by — that is the whole bug"
        );

        // His feet on the seabed and nothing asked: the ground state.
        let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
        let mut lion = Lion::new(3000.0, 564.0, Tunables::default());
        lion.set_ground_picture(Some(&walk.sheet), None);
        for _ in 0..40 {
            lion.step(&StepInput::default(), &floor, 7500.0);
        }
        for (asked, what) in [
            (StepInput::default(), Action::Idle),
            (StepInput { up: true, ..StepInput::default() }, Action::LookUp),
            (StepInput { down: true, ..StepInput::default() }, Action::LookDown),
        ] {
            for _ in 0..10 {
                lion.step(&asked, &floor, 7500.0);
            }
            assert_eq!(lion.action(), what, "the key asked at the bottom is the ground pose it asks");
            let sprite = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal)
                .unwrap_or_else(|| panic!("{what:?}: standing on his seabed draws the level's own ground picture"));
            assert_eq!(
                (sprite.src[2], sprite.src[3]),
                cell,
                "{what:?}: drawn on the cell the level spells its walk and its stand on"
            );
            assert!(
                lion_body(&level, &lion, None).is_some(),
                "{what:?}: a body the world can meet, not just a picture"
            );
        }
    }

    /// THE ARRIVAL AT THAT SAME SEABED IS NOT A SNAP INTO THE STAND. The
    /// family's own hand-off word — `A_SWIM(1)=AC_DUP →A_STAND` — names the
    /// state his feet are met with, and the owner asked for it by what it
    /// looks like (2026-12-14: *"i dont see animation of 'landing' at the
    /// bottom"*). Read at the shipped bundle: at that moment his picture
    /// comes from `[A_STAND]`'s cells — art that begins folded and ends
    /// upright — and he keeps a body the world can meet while it plays; when
    /// its rows are out he stands on the cell his walk is spelled on, which
    /// is the pin above. The no-GPU half of this law, the state and its
    /// clock and what outranks it, is
    /// `lion::tests::the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names`.
    #[test]
    fn a_lion_arriving_at_the_bottom_of_a_water_level_draws_the_stand_his_word_names() {
        let Some((_device, level)) = belt_bundle_at("ena-03") else {
            eprintln!("skip: no GPU adapter for ENA.03's art");
            return;
        };
        let walk = find_timeline(&level.manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
        let medium = crate::lion::load_swim_medium(&level.manifest.animations)
            .expect("ENA's family is read from the shipped bundle");
        let (stand_sheet, stand_rows) = medium
            .stand
            .as_ref()
            .map(|state| (state.sheet.clone(), state.timeline.len()))
            .expect("the stand the family's own hand-off word names");
        assert_eq!(stand_rows, 11, "one pass of eleven rows, as this level spells it");

        // The way a player gets there: the down key sinks a body in this
        // medium, and the bottom answers with the family's `AC_DUP`.
        let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
        let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
        lion.set_ground_picture(Some(&walk.sheet), None);
        lion.set_swim_medium(medium);
        // Down to the seabed, and stopped at the tick his feet get there:
        // the performance asked about here lasts one pass of its rows.
        let mut sinking = 0;
        while !lion.grounded() && sinking < 900 {
            lion.step(&StepInput { down: true, ..StepInput::default() }, &floor, 7500.0);
            sinking += 1;
        }
        assert!(lion.grounded(), "his feet are on the level's seabed");
        assert!(lion.stand_playback().is_some(), "and the stand that word names is what is running");

        // Drawn from the stand's cells and no others — and with a body, so
        // the fauna of this level meets a lion, not the water.
        let drawn_at = |sheet: &str| {
            let sprite = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal).expect("a picture is drawn");
            level
                .manifest
                .sheets
                .iter()
                .find(|s| s.name == sheet)
                .expect("the level carries that art")
                .frames
                .iter()
                .any(|f| {
                    [sprite.src[0], sprite.src[1], sprite.src[2], sprite.src[3]] == [f.left, f.top, f.width, f.height]
                })
        };
        assert!(drawn_at(&stand_sheet), "the arrival draws `[A_STAND]`, the record the word names");
        assert!(!drawn_at(&walk.sheet), "…and not the ground picture he is not standing in yet");
        assert!(lion_body(&level, &lion, None).is_some(), "a body the world can meet, while the art runs");

        // Out of its rows he is where the pin above leaves him: the cell his
        // walk stands on, which is the one body a level of this shape has.
        for _ in 0..120 {
            lion.step(&StepInput::default(), &floor, 7500.0);
        }
        assert!(lion.stand_playback().is_none(), "one pass of the arrival, and no more");
        let cell = {
            let frame =
                &level.manifest.sheets.iter().find(|s| s.name == walk.sheet).expect("the walk's own sheet").frames[0];
            (frame.width, frame.height)
        };
        let sprite = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal)
            .expect("standing on his seabed draws the level's own ground picture");
        assert_eq!((sprite.src[2], sprite.src[3]), cell, "back to the cell his walk is spelled on");
    }

    #[test]
    fn the_way_out_of_the_water_is_the_only_lion_sheet_drawn_left_facing() {
        // Every other sheet of the lion's is drawn right-facing, so he
        // flips when he faces left — and since `A_WPAD` writes no direction
        // of its own, the fall in draws whichever way he was going.
        for sheet in ["walk", "idle", "jump", "climb", "climb_r", "look_up", "look_dn", "stone", "wet"] {
            assert!(lion_mirrored(sheet, Facing::Left), "{sheet}: flips when he faces left");
            assert!(!lion_mirrored(sheet, Facing::Right), "{sheet}: as authored when he faces right");
        }
        // `dry` is the exception: its frames put his muzzle on the LEFT of
        // each one, and `A_WYJSCIE` turns him left, so it is drawn as
        // authored then and mirrored only against that turn.
        assert!(!lion_mirrored("dry", Facing::Left), "the way out: as authored, facing left");
        assert!(lion_mirrored("dry", Facing::Right), "the way out: mirrored if he faces right");
    }

    /// A water-line track's test frame: a ring row (`water_line=Some`) or a
    /// frame with no ring (`None`), `frame_height` tall, its art filling its
    /// cell — the shape `build_water_tracks` reads off a swimmer's sheet.
    fn wf(water_line: Option<i32>, frame_height: u32) -> ll_cook::manifest::SpriteFrame {
        ll_cook::manifest::SpriteFrame {
            left: 0,
            top: 0,
            width: 10,
            height: frame_height,
            ink: None,
            anchor: ll_cook::manifest::PointI32 { left: 5, top: frame_height as i32 },
            source_anchor: ll_cook::manifest::PointI32 { left: 5, top: 5 },
            water_line,
        }
    }
    #[test]
    fn water_track_interpolates_the_dive_between_rings() {
        // Ring at 93, a ring-less dive segment (the art has no water
        // there), then a ring at 15: the dive gets a virtual water
        // line that steps smoothly from one real ring to the next.
        let frames = vec![wf(Some(93), 100), wf(None, 16), wf(None, 20), wf(Some(15), 22)];
        assert_eq!(water_track(&frames), vec![93, 67, 41, 15]);
    }
    #[test]
    fn water_track_holds_edges_and_falls_back_to_feet() {
        let frames = vec![wf(None, 10), wf(Some(20), 22), wf(None, 12)];
        assert_eq!(water_track(&frames), vec![20, 20, 20], "no interpolation past the ends");
        let dry = vec![wf(None, 13), wf(None, 20)];
        assert_eq!(water_track(&dry), vec![12, 19], "no rings at all: foot lines");
    }
    /// The taller leap the player asked for (2026-12-01: "fishes should
    /// jumb bit higher") is a stretch of the art's OWN rise, not a new
    /// animation: the lift is a fraction of the frame's ring row, so the
    /// top of each of the level's two leaps gains over twenty px while the
    /// frames that hold the fish at the surface — most of its loop — are
    /// not moved at all.
    #[test]
    fn the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not() {
        let manifest = zaria();
        let mut sheets = 0;
        for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
            for anim in &object.anims {
                let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                    continue;
                };
                let track = water_track(&sheet.frames);
                let rest = *track.iter().min().expect("a swimmer sits at the surface");
                let apex = *track.iter().max().expect("a swimmer leaps");
                assert!(
                    swimmer_lift_px(rest, Tunables::default().swimmer_leap_stretch) <= 2.5,
                    "{}: the fish at its own surface (ring {rest}) must not move",
                    sheet.name
                );
                assert!(
                    (swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch)
                        - apex as f32 * SWIMMER_LEAP_STRETCH)
                        .abs()
                        < 0.01,
                    "{}: the top of its leap (ring {apex}) is stretched by the constant",
                    sheet.name
                );
                assert!(
                    swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch) >= 20.0,
                    "{}: a {} px leap must visibly gain height, not {:.1}",
                    sheet.name,
                    apex,
                    swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch)
                );
                sheets += 1;
            }
        }
        assert!(sheets >= 2, "both of the level's fish are checked");
        assert_eq!(
            swimmer_lift_px(0, Tunables::default().swimmer_leap_stretch),
            0.0,
            "a frame with no rise above the line lifts nothing"
        );
        assert_eq!(
            swimmer_lift_px(-4, Tunables::default().swimmer_leap_stretch),
            0.0,
            "and one drawn below it lifts nothing"
        );
    }
    /// And the taller leap must not lift the water with it (the user,
    /// same day, on the first version of this: "with fish high water
    /// discharge point is above water"). The ring row IS the surface —
    /// the splash the artist painted at it, the very ellipse the cook read
    /// as `water_line` — so the frame is split there: everything above the
    /// row rises with the leap, the row and what it paints stay exactly
    /// where the placement put them.
    #[test]
    fn the_fish_s_own_splash_stays_at_the_water_while_its_body_rises() {
        let frame = wf(Some(94), 100);
        let parts = swimmer_parts(&frame, 94, 10.0, 680.0, Tunables::default().swimmer_leap_stretch);
        assert_eq!(parts.len(), 2, "the body and the surface are drawn apart");
        assert_eq!(parts[0].src, [0, 0, 10, 94], "the body is the rows above the ring");
        assert!(
            (parts[0].foot_line - (680.0 - 94.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
            "and it is lifted with the leap: {}",
            parts[0].foot_line
        );
        assert_eq!(parts[1].src, [0, 94, 10, 6], "the surface is the ring row and below it");
        assert_eq!(parts[1].anchor, [5, 0], "placed by its own top row, the ring itself");
        assert_eq!(parts[1].foot_line, 680.0, "and that row never moves");

        // A frame at the surface has nothing above the line to lift, and
        // a frame whose ring is at its foot is all body: the split keeps
        // every one of its rows exactly once.
        let flat = swimmer_parts(&wf(Some(0), 13), 0, 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
        assert_eq!(flat.len(), 1, "nothing above the line to lift");
        assert_eq!(flat[0].src, [0, 0, 10, 13], "the whole frame at the line");
        assert_eq!(flat[0].foot_line, 680.0, "and the surface never moves");
        let deep = swimmer_parts(&wf(None, 13), 20, 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
        assert_eq!(deep.len(), 1, "a ring past the foot: no surface slice to leave");
        assert_eq!(deep[0].src, [0, 0, 10, 13], "such a frame is drawn as one piece");
        assert_eq!(deep[0].anchor, [5, 20], "pinned by the virtual ring, as it always was");
        assert!(
            (deep[0].foot_line - (680.0 - 20.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
            "and lifted by the rise that ring stands at, not by its own height: {}",
            deep[0].foot_line
        );

        // Over the level's own fish: every row of every frame is still
        // drawn exactly once, and the row that paints the surface stays
        // on the water in every one of its frames.
        let manifest = zaria();
        let mut ringed = 0;
        for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
            for anim in &object.anims {
                let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                    continue;
                };
                let track = water_track(&sheet.frames);
                for (frame_index, frame) in sheet.frames.iter().enumerate() {
                    let parts =
                        swimmer_parts(frame, track[frame_index], 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
                    let mut rows: Vec<(u32, u32)> = parts.iter().map(|part| (part.src[1], part.src[3])).collect();
                    rows.sort();
                    let mut at = frame.top;
                    for (start, len) in rows {
                        assert_eq!(start, at, "{} frame {frame_index}: rows tiled once, no gap", sheet.name);
                        at += len;
                    }
                    assert_eq!(
                        at,
                        frame.top + frame.height,
                        "{} frame {frame_index}: every row drawn once",
                        sheet.name
                    );
                    if frame.water_line == Some(track[frame_index]) && track[frame_index] < frame.height as i32 {
                        assert!(
                            parts.iter().any(|part| part.src[1] == frame.top + frame.water_line.unwrap() as u32
                                && part.anchor[1] == 0
                                && part.foot_line == 680.0),
                            "{} frame {frame_index}: its own surface row must not move",
                            sheet.name
                        );
                        ringed += 1;
                    }
                }
            }
        }
        assert!(ringed >= 20, "the frames that paint the surface are checked: {ringed}");
    }
    fn plan(layer_width: u32, layer_height: u32, scroll: [u32; 2]) -> BakedLayer {
        BakedLayer {
            name: "plan".into(),
            depth: 0,
            png: String::new(),
            size: ll_cook::manifest::SizeU32 { width: layer_width, height: layer_height },
            scroll,
        }
    }
    /// ZARIA.01's own `speed=39,40;85,66;100,100`: every plan moves at
    /// its authored percent, so the backdrop drifts relative to the
    /// player on both axes — and the main backdrop (100,100) stays
    /// pinned to the world where it stands.
    #[test]
    fn each_plan_drifts_at_its_authored_percent() {
        let (world_width, world_height) = (2240.0, 700.0);
        let (far, main) = (plan(960, 475, [39, 40]), plan(2240, 700, [100, 100]));
        let from = FollowCam::new(600.0, 640.0, 640.0, 360.0, world_width, world_height, Tunables::default());
        let to = FollowCam::new(1600.0, 200.0, 640.0, 360.0, world_width, world_height, Tunables::default());
        let (delta_across, delta_down) = (to.left - from.left, to.top - from.top);
        assert!(delta_across > 0.0 && delta_down < 0.0, "the test camera moved right and up");

        for (layer, percent) in [(&far, 0.39), (&main, 1.0)] {
            let (left, _) = backdrop_anchor(layer, &from, world_height);
            let (right_edge, _) = backdrop_anchor(layer, &to, world_height);
            // Screen-relative, the layer follows the camera at its percent.
            let drift = (right_edge - left) - delta_across;
            assert!(
                (drift + delta_across * percent).abs() < 0.01,
                "{} drifted {drift}, expected {}",
                layer.name,
                -delta_across * percent
            );
        }
    }
    /// The vertical half of the same authored pair: where a plan has
    /// room to move, it drifts up and down at its percent (85,66 does
    /// here) — that is what makes the backdrop answer all four
    /// directions, not only the sideways scroll. On screen it must lag
    /// the camera at exactly 66%.
    #[test]
    fn a_plan_with_room_drifts_vertically_at_its_percent_too() {
        let (world_width, world_height) = (2240.0, 700.0);
        let mid = plan(960, 600, [85, 66]);
        // Cameras low in the level, where the mid plan is not held by
        // the never-uncovers-the-top rule.
        let from = FollowCam::new(600.0, 700.0, 640.0, 360.0, world_width, world_height, Tunables::default());
        let to = FollowCam::new(600.0, 416.0, 640.0, 360.0, world_width, world_height, Tunables::default());
        assert!(to.top < from.top, "the test camera moved up");
        let delta_down = to.top - from.top;

        let start_offset = backdrop_anchor(&mid, &from, world_height).1 - from.top;
        let end_offset = backdrop_anchor(&mid, &to, world_height).1 - to.top;
        assert!(
            ((end_offset - start_offset) + delta_down * 0.66).abs() < 0.01,
            "the mid plan must lag the camera vertically at 66%: got {}, wanted {}",
            end_offset - start_offset,
            -delta_down * 0.66
        );
    }
    /// A backdrop never leaves the view uncovered, whichever way the
    /// camera went: the tiles always span it sideways, and no layer
    /// starts below the top edge.
    #[test]
    fn backdrops_always_cover_the_view() {
        let (world_width, world_height) = (2240.0, 700.0);
        let plans = [plan(960, 475, [39, 40]), plan(960, 600, [85, 66])];
        for (tx, ty) in [
            (0.0, 700.0),    // bottom-left corner of the level
            (2240.0, 0.0),   // top-right corner
            (1120.0, 350.0), // mid-air centre
        ] {
            let camera = FollowCam::new(tx, ty, 640.0, 360.0, world_width, world_height, Tunables::default());
            for layer in &plans {
                let tiles = backdrop_tiles(layer, &camera, world_height);
                assert!(!tiles.is_empty(), "no tiles drawn for {}", layer.name);
                let left = tiles.iter().map(|tile| tile[0]).fold(f32::MAX, f32::min);
                let right = tiles.iter().map(|tile| tile[0] + layer.size.width as f32).fold(0.0, f32::max);
                let top = tiles.iter().map(|tile| tile[1]).fold(f32::MAX, f32::min);
                assert!(
                    left <= camera.left + 0.01 && right >= camera.left + camera.view_width - 0.01,
                    "{} must span the view sideways",
                    layer.name
                );
                assert!(top <= camera.top + 0.01, "{} must not uncover the top", layer.name);
            }
        }
    }
    #[test]
    fn a_column_of_water_is_tiled_from_its_own_repeat_at_any_scroll() {
        // The authored STRUMIEN strip and the repeat its art actually
        // repeats at (measured from the sheet; mechanics names it).
        const STRIP_HEIGHT: u32 = 349;
        const REPEAT_PX: u32 = 27;
        assert_eq!(mechanics::COLUMN_PATTERN_PX, REPEAT_PX);
        assert_eq!(mechanics::COLUMN_SPEED_PX_PER_S, REPEAT_PX as f32 * 6.0);

        for scroll in [0.0f32, 0.4, 1.0, 37.7, 348.9, 349.0, 1_000.3, -25.0] {
            let mut pieces = column_pieces(STRIP_HEIGHT, REPEAT_PX, scroll);
            pieces.sort_by(|first_piece, second_piece| first_piece.2.total_cmp(&second_piece.2));
            let mut at = 0.0f32;
            for (row, rows, dy) in pieces {
                assert!((dy - at).abs() < 0.001, "scroll {scroll}: the column is left open at y={at}..{dy}");
                assert!(
                    row + rows <= REPEAT_PX,
                    "scroll {scroll}: source rows {row}..{} leave the strip's repeat",
                    row + rows
                );
                at = dy + rows as f32;
            }
            assert!(
                (at - STRIP_HEIGHT as f32).abs() < 0.001,
                "scroll {scroll}: the column is not covered (stopped at {at})"
            );
        }

        // A whole repeat of scroll is the same picture: the wrap happens
        // at the distance the art repeats at, so it cannot show.
        assert_eq!(
            column_pieces(STRIP_HEIGHT, REPEAT_PX, REPEAT_PX as f32),
            column_pieces(STRIP_HEIGHT, REPEAT_PX, 0.0)
        );
        assert_eq!(
            column_pieces(STRIP_HEIGHT, REPEAT_PX, 1_000.3),
            column_pieces(STRIP_HEIGHT, REPEAT_PX, 1_000.3 - 37.0 * REPEAT_PX as f32)
        );
        // The water runs DOWN the column: one more pixel of scroll
        // shows, at every height, the row of the repeat that was one
        // pixel ABOVE that height before.
        let at0 = column_pieces(STRIP_HEIGHT, REPEAT_PX, 0.0);
        assert_eq!(column_row_at(&at0, 0), 0, "no scroll draws the repeat from its top");
        for height in [1u32, 7, 26, 27, 100, STRIP_HEIGHT - 1] {
            let scrolled = column_pieces(STRIP_HEIGHT, REPEAT_PX, 1.0);
            assert_eq!(
                column_row_at(&scrolled, height),
                column_row_at(&at0, height - 1),
                "scroll +1 must carry the pattern down to y={height}, not up"
            );
        }
        // A frame shorter than the repeat still draws its whole box.
        let short = column_pieces(4, REPEAT_PX, 13.0);
        assert_eq!(short.iter().map(|piece| piece.1).sum::<u32>(), 4);
    }
    /// Which row of the strip's repeat a column tiling shows at height
    /// `height` inside the column's box.
    fn column_row_at(pieces: &[(u32, u32, f32)], height: u32) -> u32 {
        pieces
            .iter()
            .find(|(_, rows, top)| *top as u32 <= height && height < *top as u32 + *rows)
            .map(|(row, ..)| *row)
            .expect("the column is drawn at every height")
    }
    /// Belt art in hand, or nothing to say: skip like the ll_render
    /// offscreen tests skip without an adapter. The device stays alive
    /// with the returned assets — the TexIds are its ids.
    fn belt_bundle() -> Option<(Renderer, assets::LevelAssets)> {
        belt_bundle_at("zaria-01")
    }
    fn belt_bundle_at(slug: &str) -> Option<(Renderer, assets::LevelAssets)> {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            return None;
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
        let level = assets::load(&mut renderer, &dir).expect("the cooked bundle loads");
        Some((renderer, level))
    }
    /// The belt's own placement math, for the tests that ask where a part
    /// stands: the same hug to the screen's bottom corners `hud_sprites`
    /// runs, at a launch's share of the 320×200 canvas. A test that
    /// expects a part somewhere ELSE — the won crown stands in the
    /// middle — says what the record's place was by this, and names the
    /// ask that overrode it.
    fn belt_place(camera: &FollowCam, hud_scale: f32) -> impl Fn(i32, i32) -> (f32, f32) {
        let share = camera.view_width / SCREEN_W * hud_scale;
        move |authored_left: i32, authored_top: i32| {
            let screen_left = if (authored_left as f32) < SCREEN_W / 2.0 {
                camera.left + authored_left as f32 * share
            } else {
                camera.left + camera.view_width - (SCREEN_W - authored_left as f32) * share
            };
            (screen_left, camera.top + camera.view_height - (SCREEN_H - authored_top as f32) * share)
        }
    }
    /// The belt law as a list (P0 characterization for the present
    /// module): the head first, then the lives digits, the corner slot
    /// LAST — later = on top is list position, so everything authored
    /// for the right half of the screen forms a suffix. The head is the
    /// energy meter (first frame at full, last at empty), lives are one
    /// frame per digit, the bowl is one more entry of the equipment
    /// cycle. And the launch's default share: authored px against
    /// HALF the authored screen (`config::DEFAULT_HUD_SCALE`),
    /// identical at any view size.
    /// The reading a belt test asks with: the run's numbers in the shape
    /// `hud_sprites` is handed. Nothing has been won — true of every belt
    /// test that is not about the crown, which name the crown's own halves
    /// (`crown_parts`, `crown_won_at`) themselves.
    fn a_belt_reading(energy: f32, full: f32, lives: u32) -> HudReading {
        HudReading { energy, full, lives, crown_parts: 0, crown_won_at: None, phys_steps: 0 }
    }

    #[test]
    fn the_belt_draws_head_lives_then_the_slot_at_half_the_authored_share() {
        let Some((_device, level)) = belt_bundle() else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let scale = camera.view_width / 320.0 * 0.5;
        let inv = Inventory::starting();
        let sprites = hud_sprites(
            &inv,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        );
        assert!(!sprites.is_empty(), "the belt draws from the real bundle");
        let right = |sprite: &Sprite| sprite.dst[0] >= camera.left + camera.view_width / 2.0;
        let flags: Vec<bool> = sprites.iter().map(right).collect();
        let cut = flags.iter().position(|held| *held).expect("the held tool draws in the right corner");
        assert!(
            flags[..cut].iter().all(|held| !*held) && flags[cut..].iter().all(|held| *held),
            "the right half of the belt is a suffix: head and lives first, slot last"
        );
        for sprite in &sprites {
            assert!(
                (sprite.dst[2] - sprite.src[2] as f32 * scale).abs() < 0.01
                    && (sprite.dst[3] - sprite.src[3] as f32 * scale).abs() < 0.01,
                "every belt piece rides at the half-screen scale, whatever the view"
            );
        }
        let energia = level
            .manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == "hud_energia")
            .expect("the belt names its head sheet");
        assert_eq!(
            sprites[0].src,
            [energia.frames[0].left, energia.frames[0].top, energia.frames[0].width, energia.frames[0].height],
            "full energy is the sheet's first frame"
        );
        let drained = hud_sprites(&inv, &level, &camera, &a_belt_reading(0.0, 0.0, 5), config::DEFAULT_HUD_SCALE);
        let last = energia.frames.last().expect("the meter has frames");
        assert_eq!(
            drained[0].src,
            [last.left, last.top, last.width, last.height],
            "an empty lion is the meter's last frame"
        );
        let twelve = hud_sprites(
            &inv,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 12),
            config::DEFAULT_HUD_SCALE,
        );
        assert_eq!(
            twelve.iter().filter(|sprite| !right(sprite)).count(),
            1 + 2,
            "the head and two digits for a two-digit lives count"
        );
        let mut fruit = Inventory::starting();
        fruit.add(ItemKind::Coconut);
        for _ in 0..8 {
            if fruit.selected() == Some(ItemKind::Coconut) {
                break;
            }
            fruit.cycle_selected();
        }
        assert_eq!(
            fruit.selected(),
            Some(ItemKind::Coconut),
            "the bowl is one more entry of the cycle, never an override"
        );
        let with_fruit = hud_sprites(
            &fruit,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        );
        assert_eq!(
            with_fruit.iter().filter(|sprite| right(sprite)).count(),
            1 + 2,
            "the slot is the bowl plus its zero-padded count"
        );
    }
    /// The same belt law on the level that SPELLS its digit strips
    /// differently: ZARIA.02's `belka.des` names `LIT`T/`LIT`M where
    /// ZARIA.01 names `CYFRYD`/`CYFRY_M` (both "digits", the same
    /// ten-glyph strips). The roles are the level-constant law, so the
    /// lives number and the fruit count draw here exactly as they do
    /// there — one digit per frame at the authored place. Since 2026-12-06
    /// the glyphs are the same too: the cook bakes the canonical big
    /// digits for every level (`ll_cook::pipeline::INTERFACE_DIGITS`,
    /// "zaria 2 should have like zaria 1"), and this test reads whatever
    /// frames the bundle carries, so it pins the drawing law either way.
    /// The belt's crown part — the one part this
    /// level alone places — is another law and another test,
    /// `the_crown_a_level_word_wins_stands_in_the_middle_and_blinks`.
    #[test]
    fn the_belt_of_the_level_that_names_its_digits_differently_draws_the_same_numbers() {
        let Some((_device, level)) = belt_bundle_at("zaria-02") else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let placed = |name: &str| level.manifest.hud.iter().find(|part| part.sheet == name);
        let lives_sheet = placed("hud_litt").expect("this belt names its lives digits `litt`");
        assert!(placed("hud_cyfryd").is_none(), "this bundle carries no `cyfryd` at all");
        let inv = Inventory::starting();
        let sprites = hud_sprites(
            &inv,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        );
        let head = placed("hud_energia").expect("this belt names its head");
        let share = camera.view_width / 320.0 * config::DEFAULT_HUD_SCALE;
        let at = |authored_left: i32, authored_top: i32| {
            let screen_left = if (authored_left as f32) < 160.0 {
                camera.left + authored_left as f32 * share
            } else {
                camera.left + camera.view_width - (320.0 - authored_left as f32) * share
            };
            (screen_left, camera.top + camera.view_height - (200.0 - authored_top as f32) * share)
        };
        let (_, lives_line) = at(lives_sheet.left, lives_sheet.top);
        let lives: Vec<&Sprite> = sprites.iter().filter(|sprite| (sprite.dst[1] - lives_line).abs() < 0.01).collect();
        assert_eq!(lives.len(), 1, "five lives is one digit of this level's own `litt` strip");
        assert_eq!(lives[0].dst[0], at(lives_sheet.left, lives_sheet.top).0, "at the authored place");
        let strip = level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_litt").expect("the strip is cooked");
        let digit_five = &strip.frames[5];
        assert_eq!(
            lives[0].src,
            [digit_five.left, digit_five.top, digit_five.width, digit_five.height],
            "the digit is the fifth frame of the strip"
        );
        let (_, head_line) = at(head.left, head.top);
        assert!(
            sprites.iter().any(|sprite| (sprite.dst[1] - head_line).abs() < 0.01),
            "the head draws at this belt's own y"
        );
        let mut fruit = Inventory::starting();
        fruit.add(ItemKind::Coconut);
        for _ in 0..8 {
            if fruit.selected() == Some(ItemKind::Coconut) {
                break;
            }
            fruit.cycle_selected();
        }
        assert_eq!(fruit.selected(), Some(ItemKind::Coconut), "the bowl is one entry of the cycle here too");
        let with_fruit = hud_sprites(
            &fruit,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        );
        let count = placed("hud_litm").expect("this belt names its fruit digits `litm`");
        let (_, cy) = at(count.left, count.top);
        assert_eq!(
            with_fruit.iter().filter(|sprite| (sprite.dst[1] - cy).abs() < 0.01).count(),
            2,
            "the count is the zero-padded pair over the bowl, as on zaria-01"
        );
    }

    /// ONE OF THE FLOCK'S AUTHORED BLOWS WALKS THE HEAD (the user,
    /// 2026-12-11, at this level's sky: "on hud i dont see any demage when
    /// birds hit baloon with lion"). Measured before that word: the belt
    /// drew the run's share of a second full this level's section had
    /// raised to 1 357, so one bird's authored `damage=20` was 1.47% of the
    /// meter — and `hud/gotowe.png`, this belt's own head, is ten frames of
    /// a lion's face, nine steps of 11.1%. At the accepted route the head
    /// moved at blows 4, 12, 19, 27, 34 and 42 and not at the hit that had
    /// just been taken. Asked now of this level's own belt art and its own
    /// prices: the first frame at full, a further frame at one authored 20,
    /// and the last frame at five of them. The arithmetic is the records';
    /// the art is the level's; and it is one meter, whoever is carrying him
    /// (`Lion::health_at_stake`).
    #[test]
    fn one_of_the_flocks_authored_blows_walks_the_head() {
        let Some((_device, level)) = belt_bundle_at("ran-01") else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let inv = Inventory::starting();
        let head = level
            .manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == "hud_gotowe")
            .expect("this belt draws its head from its own `gotowe` strip");
        assert_eq!(head.frames.len(), 10, "the level's own meter is ten frames of a face");
        let frame_shown = |left: f32| -> usize {
            let sprites = hud_sprites(
                &inv,
                &level,
                &camera,
                &a_belt_reading(left, ENERGY_AT_START, 5),
                config::DEFAULT_HUD_SCALE,
            );
            // WHICH FRAME OF THE SHEET THE BELT DRAWS — asked of the one
            // sprite whose src is one of the head's frames. (This helper
            // first read `position()` over the sprite row, which is the
            // head's PLACE in the row — always 0 — and never the frame;
            // on every machine without a GPU adapter the test above
            // skipped, so only a machine with one (the AMD iGPU,
            // 2026-12-12) ever ran it, and the row is where the head
            // stands at any health.)
            sprites
                .iter()
                .find_map(|sprite| {
                    head.frames
                        .iter()
                        .position(|frame| sprite.src == [frame.left, frame.top, frame.width, frame.height])
                })
                .expect("the belt draws this level's head")
        };
        assert_eq!(frame_shown(ENERGY_AT_START), 0, "a full run is the sheet's first frame");
        assert!(
            frame_shown(ENERGY_AT_START - 20.0) > 0,
            "one of this level's authored 20s moves the head — the whole point of the word"
        );
        assert_eq!(
            frame_shown((ENERGY_AT_START - 5.0 * 20.0).max(0.0)),
            head.frames.len() - 1,
            "five of them is the last frame of the sheet"
        );
    }

    /// THE BELT'S ROLES SURVIVE EVERY SPELLING THIS REPOSITORY COOKS —
    /// the pin for the role rules in `hud_sprites`. Three bundles, three
    /// spellings of the same two parts: ZARIA.01 `energia`/`cyfryd`,
    /// ZARIA.02 `energia`/`litt`, RAN.01 `gotowe`/`lit`. RAN.01 is the
    /// case the game's own recordings made visible: both of them draw a
    /// lion's head and a red lives digit at the bottom-left of RAN.01, at
    /// the places its own `belka1.des` gives those parts — (3,165) and
    /// (40,175), the same places and roles ZARIA.02's belt gives its
    /// `energia` and `litt` (the film reading, docs/roadmap/v0.3-0.9.md
    /// §ON FILM, RAN.01, Q7, 2026-12-07). On the tree before the role
    /// rules RAN.01 drew neither, because the asks were the two ZARIA
    /// names; the head it does draw is its own `GOTOWE.SEQ` art, which is
    /// the meter's own law — only the digit GLYPHS are the game's one font.
    #[test]
    fn every_belt_spelling_draws_its_head_and_its_lives_number() {
        for (slug, head_sheet, lives_sheet) in [
            ("zaria-01", "hud_energia", "hud_cyfryd"),
            ("zaria-02", "hud_energia", "hud_litt"),
            ("ran-01", "hud_gotowe", "hud_lit"),
        ] {
            let Some((_device, level)) = belt_bundle_at(slug) else {
                eprintln!("skip: no GPU adapter for the belt art");
                return;
            };
            let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
            let placed = |name: &str| level.manifest.hud.iter().find(|part| part.sheet == name);
            let head = placed(head_sheet).expect("this belt places its head");
            let lives = placed(lives_sheet).expect("this belt places its lives digits");
            let at = belt_place(&camera, config::DEFAULT_HUD_SCALE);
            let sprites = hud_sprites(
                &Inventory::starting(),
                &level,
                &camera,
                &HudReading {
                    energy: ENERGY_AT_START,
                    full: ENERGY_AT_START,
                    lives: 5,
                    crown_parts: 0,
                    crown_won_at: None,
                    phys_steps: 0,
                },
                config::DEFAULT_HUD_SCALE,
            );
            let (_, head_line) = at(head.left, head.top);
            assert!(
                sprites.iter().any(|sprite| (sprite.dst[1] - head_line).abs() < 0.01),
                "{slug}: the energy head draws at this belt's own line"
            );
            let (lives_left, lives_line) = at(lives.left, lives.top);
            let digits: Vec<&Sprite> =
                sprites.iter().filter(|sprite| (sprite.dst[1] - lives_line).abs() < 0.01).collect();
            assert_eq!(digits.len(), 1, "{slug}: five lives is one digit of this level's own strip");
            assert_eq!(digits[0].dst[0], lives_left, "{slug}: the lives digit stands at the authored place");
        }
    }

    /// THE CORNER SLOT PAINTS NOTHING WHERE THE PICTURE BELONGS TO A THING
    /// THIS LEVEL PLACES AND THE RUN HAS NOT PICKED UP — the drawing half of
    /// "reins shouldnt be in equip on start, should be collectible"
    /// (2026-12-14, his picture: ENA.03's belt at the level's first moment).
    /// Asked what the empty slot should show instead — the swatter's icon
    /// borrowed from ZARIA.01's sheet, or nothing — the owner answered
    /// NOTHING, and this is that answer at the drawing: ENA.03's own
    /// `hud/tools.png` paints two frames, a red-tipped shaft and a looped
    /// strap, and the strap is the shape of its one `grabobj_lejce` at
    /// (330,500); before that pickup the starting swatter was showing a pair of
    /// reins. Measured at the two bundles that place a framed slot: at ENA.03
    /// the slot holds the machete's frame and nothing else, while at ZARIA.01
    /// the swatter's frame IS its own art's frame 1 and still draws — the law
    /// is about the picture the level places, not about the level. ZARIA.02
    /// places only its watering can, and that frame pictures the can; RAN.01's
    /// belt names no framed slot at all, so neither is reached. The record-side
    /// statement of the same boundary, with its full table, is at
    /// `items::tests::the_belt_slot_pictures_only_the_thing_a_levels_records_-
    /// place_at_that_frame`.
    #[test]
    fn the_belt_slot_paints_nothing_before_the_thing_it_places_is_carried() {
        let Some((_device, level)) = belt_bundle_at("ena-03") else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1500.0, 500.0, 640.0, 360.0, 7500.0, 1000.0, Tunables::default());
        // What the corner of the belt paints, stated as the source rectangles
        // this level's own `hud/tools.png` table carries. Nothing else draws
        // in the right half of the view at a level's first moment: the bowl
        // and its count wait for the fruit, the crown waits for the win.
        let corner = |level: &LevelAssets, inventory: &Inventory| -> Vec<[u32; 4]> {
            let right = |sprite: &Sprite| sprite.dst[0] >= camera.left + camera.view_width / 2.0;
            hud_sprites(
                inventory,
                level,
                &camera,
                &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
                config::DEFAULT_HUD_SCALE,
            )
            .iter()
            .filter(|sprite| right(sprite))
            .map(|sprite| sprite.src)
            .collect()
        };
        let frame_at = |level: &LevelAssets, index: usize| -> [u32; 4] {
            let frame = sheet_frame(level, "hud_tools", index).expect("this belt paints its own frames");
            [frame.left, frame.top, frame.width, frame.height]
        };
        // THE LEVEL'S FIRST MOMENT: the machete keeps its own picture…
        assert_eq!(
            corner(&level, &Inventory::starting()),
            [frame_at(&level, 0)],
            "the corner shows the machete and nothing else"
        );
        // …and the swatter, whose frame this level gave to the reins, is
        // shown NOTHING: the equipment key still reaches it, the slot waits.
        let mut swatter = Inventory::starting();
        swatter.cycle_selected();
        assert_eq!(swatter.selected(), Some(ItemKind::Packa), "the key reaches the swatter as it always did");
        assert!(corner(&level, &swatter).is_empty(), "and this level gives it no picture: the slot waits");
        // AFTER THE PICKUP the cycle is the level's own — the strap, not the
        // swatter — and the frame that was empty draws the thing it is.
        let mut carried = Inventory::starting();
        carried.add(ItemKind::Reins);
        assert_eq!(carried.selected(), Some(ItemKind::Machete), "a pickup never moves the slot");
        carried.cycle_selected();
        assert_eq!(carried.selected(), Some(ItemKind::Reins), "the reins are in the cycle once carried");
        assert_eq!(corner(&level, &carried), [frame_at(&level, 1)], "and their own frame is what stands there");

        // THE OTHER SIDE, AT THE LEVEL THE OWNER NAMED AS THE MODEL: here the
        // swatter's frame is this level's own art and its records place
        // nothing at that frame, so the slot keeps drawing it exactly as it did.
        let Some((_device, zaria)) = belt_bundle_at("zaria-01") else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let mut holding = Inventory::starting();
        holding.cycle_selected();
        assert_eq!(holding.selected(), Some(ItemKind::Packa), "this level's cycle still holds the swatter");
        assert_eq!(
            corner(&zaria, &holding),
            [frame_at(&zaria, 1)],
            "ZARIA.01 draws its own swatter — its records place nothing there"
        );
    }

    /// THE CROWN A LEVEL WORD WINS — where it stands and how it
    /// flashes. ZARIA.02's crocodile writes `GEN AC_SHOW_CROWN` on the
    /// FIRST row of its `[A_DEAD]` and its `belka.des` lays `crown.seq`
    /// out beside the `crown=on` switch, so the part, the moment and the
    /// art are the level's (asked 2026-12-05: "after defeat crocodile
    /// should appears crown on the screen with first recovered part").
    /// THE PLACE IS NOT THAT PLACE. A belt is a strip hugged to the
    /// screen's bottom corners, so the record's (85,55) is a lower-left
    /// spot, and the same hour's ask — "crown should sow in center part
    /// of screen", then at the picture: "crown after kill crocodile
    /// should appears in the center of screen not in the left down
    /// corner" — is what moves it to the middle of the view, at the
    /// canvas' own scale. The record's place is read back below and
    /// asserted to be somewhere else: an override is named, not hidden.
    #[test]
    fn the_crown_a_level_word_wins_stands_in_the_middle_and_blinks() {
        let Some((_device, level)) = belt_bundle_at("zaria-02") else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let placed = |name: &str| level.manifest.hud.iter().find(|drawn_height| drawn_height.sheet == name);
        let at = belt_place(&camera, config::DEFAULT_HUD_SCALE);
        let inv = Inventory::starting();
        let crown =
            level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_crown").expect("this belt lays its crown out");
        let (bare, part) = (&crown.frames[0], &crown.frames[1]);
        let (bare_src, part_src) =
            ([bare.left, bare.top, bare.width, bare.height], [part.left, part.top, part.width, part.height]);
        let reads = |parts: u32, won_at: Option<u64>, steps: u64| {
            hud_sprites(
                &inv,
                &level,
                &camera,
                &HudReading {
                    energy: ENERGY_AT_START,
                    full: ENERGY_AT_START,
                    lives: 5,
                    crown_parts: parts,
                    crown_won_at: won_at,
                    phys_steps: steps,
                },
                config::DEFAULT_HUD_SCALE,
            )
        };
        // NOTHING WON, NOTHING DRAWN: with no level word spent the crown
        // is not part of the belt at all.
        let none = reads(0, None, 0);
        assert!(
            none.iter().all(|sprite| sprite.src != bare_src),
            "no part won: the crown draws under no name and at no place"
        );
        // ONE PART WON — the crown appears WITH that part set in it: the
        // second frame of `crown.seq` is the crown with a jewel, the
        // first is the crown with nothing in it, and the first is what no
        // code draws on its own.
        let won = reads(1, Some(0), 0);
        let drawn: Vec<&Sprite> = won.iter().filter(|sprite| sprite.src == part_src).collect();
        assert_eq!(drawn.len(), 1, "the crown draws exactly once, with its first part");
        // AND IT STANDS IN THE MIDDLE OF THE SCREEN: the centre of the
        // view, at the size the art holds in the 320x200 canvas the
        // records write in — not at the belt's share of it.
        let view_scale = camera.view_width / SCREEN_W;
        let (drawn_width, drawn_height) = (part.width as f32 * view_scale, part.height as f32 * view_scale);
        let (drawn_left, drawn_top) = (drawn[0].dst[0], drawn[0].dst[1]);
        assert!(
            (drawn_left - (camera.left + (camera.view_width - drawn_width) / 2.0)).abs() < 0.01
                && (drawn_top - (camera.top + (camera.view_height - drawn_height) / 2.0)).abs() < 0.01,
            "the crown's centre is the view's centre: drawn at ({drawn_left},{drawn_top}) size {drawn_width}x{drawn_height} in a {}x{} view",
            camera.view_width,
            camera.view_height
        );
        let belt = placed("hud_crown").expect("this belt lays its crown out");
        let (bx, by) = at(belt.left, belt.top);
        assert!(
            drawn_left != bx || drawn_top != by,
            "the belt's own place ({bx},{by}) is not where it stands — the ask overrode it, and that is said here, not hidden"
        );
        // AND THE PART THAT WAS JUST WON FLASHES: half of the blink cycle
        // on, the same crown draws the frame without it — the two
        // pictures the art holds, alternating, never both at once.
        // ("restored crown part should blinking", same hour.)
        let flashed = reads(1, Some(0), CROWN_BLINK_TICKS);
        let now: Vec<&Sprite> = flashed.iter().filter(|sprite| sprite.src == bare_src).collect();
        assert_eq!(now.len(), 1, "half a cycle on: the crown draws without the part");
        assert_eq!(now[0].dst, drawn[0].dst, "in the same place, the same size");
        assert!(flashed.iter().all(|sprite| sprite.src != part_src), "never both frames at once");
        // AND THE SHOW ENDS. It is the picture of a part JUST won, not a
        // banner the run carries: it stands for `CROWN_SHOW_TICKS` from the
        // step that part was won at, and then nothing draws it — under
        // either frame, at either place ("should dissapear after while, now
        // not disapearing", at the cooked `hud/korona.png` itself,
        // 2026-12-08). The step is the one the win itself records
        // (`World::crown_won_at`), so no reader has to be told twice.
        let last = reads(1, Some(0), CROWN_SHOW_TICKS - 1);
        assert!(
            last.iter().any(|sprite| sprite.src == part_src || sprite.src == bare_src),
            "the show stands to its last step"
        );
        let gone = reads(1, Some(0), CROWN_SHOW_TICKS);
        assert!(
            gone.iter().all(|sprite| sprite.src != part_src && sprite.src != bare_src),
            "a while later the crown is gone; the belt keeps no counter of its own and this adds none"
        );
        // A LATER PART WON ARMS THE SAME SHOW — one rule for every ask, a
        // level's own `AC_SHOW_CROWN` word or a stage's end alike.
        let again = reads(2, Some(CROWN_SHOW_TICKS + 40), CROWN_SHOW_TICKS + 40);
        assert!(
            again.iter().any(|sprite| sprite.src == part_src || sprite.src == bare_src),
            "the second part stands, from its own step"
        );
        let over = reads(2, Some(CROWN_SHOW_TICKS + 40), CROWN_SHOW_TICKS + 40 + CROWN_SHOW_TICKS);
        assert!(
            over.iter().all(|sprite| sprite.src != part_src && sprite.src != bare_src),
            "and ends the same length later"
        );
    }

    /// The launch's `hud_scale` IS the belt's share of the screen:
    /// at double the share every piece measures twice as wide —
    /// its distance from its corner doubles with it, because the
    /// whole placement math runs through one scale.
    #[test]
    fn a_launch_hud_scale_scales_the_belt() {
        let Some((_device, level)) = belt_bundle() else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let inv = Inventory::starting();
        let base = hud_sprites(
            &inv,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        );
        let big = hud_sprites(
            &inv,
            &level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE * 2.0,
        );
        assert_eq!(base.len(), big.len(), "the same belt, only bigger");
        for (base_piece, big_piece) in base.iter().zip(&big) {
            assert_eq!(base_piece.src, big_piece.src, "every piece stays itself");
            assert!(
                (big_piece.dst[2] - base_piece.dst[2] * 2.0).abs() < 0.01
                    && (big_piece.dst[3] - base_piece.dst[3] * 2.0).abs() < 0.01,
                "measure and corner-distance both double"
            );
        }
    }
    /// The deflated life's list: black the WHOLE view first, then the
    /// cut's frame over it (the picture is a black screen, the cut is
    /// what rides on it). And a placement at rest asks its own first
    /// state's sheet at the frame the draw path passes — the art stays
    /// the level's. Both need the bundle's art: skip without an adapter.
    #[test]
    fn the_deflation_blacks_out_before_its_cut_and_a_placement_asks_its_rest_frame() {
        let Some((mut renderer, level)) = belt_bundle() else {
            eprintln!("skip: no GPU adapter for the level's art");
            return;
        };
        let black = renderer.upload_rgba("black-test", 1, 1, &[0, 0, 0, 255]);
        let out =
            death_screen_sprites(&level, Some(black), "death", &[(0, 0)], 0, 0.0, 640.0, 360.0, &Tunables::default());
        assert_eq!(out.len(), 2, "the black, then the cut on top of it");
        assert_eq!(out[0].src, [0, 0, 1, 1]);
        assert_eq!(out[0].dst, [0.0, 0.0, 640.0, 360.0], "black is the whole view");
        let death =
            level.manifest.sheets.iter().find(|sheet| sheet.name == "death").expect("the bundle carries the death cut");
        let frame = death.frames.first().expect("the cut has frames");
        assert_eq!(out[1].src, [frame.left, frame.top, frame.width, frame.height]);
        // The ask is the SHEET THE DYING STATE NAMES; a level whose lion
        // script carries no death sheet at all (`uj05_1`, RAN.01) draws
        // its own animation. A name that answers nothing is the fallback:
        // the level's `death` sheet, exactly as before (the why is in
        // `death_screen_sprites`; the user, 2026-12-07).
        let own_sheet = level
            .manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name != "death")
            .map(|sheet| sheet.name.clone())
            .expect("the bundle has another sheet to name");
        let own = death_screen_sprites(
            &level,
            Some(black),
            &own_sheet,
            &[(0, 0)],
            0,
            0.0,
            640.0,
            360.0,
            &Tunables::default(),
        );
        assert_eq!(own.len(), 2, "the map's own death art is drawn, not a black screen");
        assert_ne!(own[1].src, out[1].src, "and it is that sheet's picture, not the level's generic cut");
        let fallback = death_screen_sprites(
            &level,
            Some(black),
            "no-sheet-this-level-carries",
            &[(0, 0)],
            0,
            0.0,
            640.0,
            360.0,
            &Tunables::default(),
        );
        assert_eq!(fallback.len(), 2, "a state that names nothing still gets the level's death cut");
        assert_eq!(fallback[1].src, out[1].src, "and it is the same frame the level was cut with before");
        let palm = level
            .manifest
            .objects
            .iter()
            .find(|object| object.kind == "PALMA" && !object.anims.is_empty())
            .expect("the level plants palms");
        let sprite = object_sprite(&level, palm, 0, false).expect("the palm's art is in the bundle");
        let sheet = level
            .manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == palm.anims[0].sheet)
            .expect("the state names its sheet");
        let rest = sheet.frames.first().expect("the sheet has a first frame");
        assert_eq!(
            sprite.src,
            [rest.left, rest.top, rest.width, rest.height],
            "the rest picture comes from the placement's own state sheet"
        );
    }

    /// A generator's strip runs MORE bodies than the level placed, and
    /// every copy carries the member's `src_index` (`level_build::
    /// birds_of_a_strip`). The draw must find the whole run: reading one
    /// body per placement (the `binary_search` this replaced) left the
    /// stream's other birds invisible, and a meet with one of them read
    /// to the player as damage out of nowhere (2026-12-08: "baloon not
    /// touching flying bird but demage was counted"). The animals list
    /// is built in manifest order, so the run is contiguous and two
    /// partition points hold.
    #[test]
    fn one_placement_finds_every_body_it_stands_for() {
        let flock = [3usize, 3, 3, 3, 3, 9, 12, 12];
        assert_eq!(body_slots(&flock, 3, |body| *body), 0..5, "the strip's five copies, all of them");
        assert_eq!(body_slots(&flock, 9, |body| *body), 5..6, "a placed body alone is its own run");
        assert_eq!(body_slots(&flock, 12, |body| *body), 6..8, "the run at the end of the list");
        assert_eq!(body_slots(&flock, 7, |body| *body), 5..5, "a placement with no body draws its own picture");
        assert_eq!(body_slots(&[] as &[usize], 7, |body| *body), 0..0, "and an empty list is no run at all");
    }

    /// THE LEVEL'S OWN BALLOON, PARKED, STANDS IN THE AIR (the user,
    /// 2026-12-09, at the same boss, of the walk back to his balloon after
    /// the fight: "baloon not parked in air during animation", and asked
    /// which picture he means, "assets_cooked/ran-01/sheets/uj07.png as in
    /// that animation, first no ladder on air"). RAN.01's `BAL_RAN` frame
    /// is 62 × 206 with `source_anchor.y = 102` — 104 rows of ladder under
    /// the body — and drawn to its foot it reaches y=314, five px above the
    /// plate at y=339: a balloon standing ON the bushes. Drawn to its own
    /// join it is 102 rows, its body's foot at the mooring line y=210, the
    /// air the level placed it in. `uj07`, the lion's own sheet for the
    /// states where the balloon simply stands, is the same reading: rows
    /// 0…6 are 64 × 108 with no ladder and rows 7 onward grow to 173 as one
    /// is let down. CITED, NOT DROPPED: the full 206-row frame is still the
    /// record's picture and still what the placement's box answers
    /// (`placed_picture_box`) — this is the drawing of a PARKED balloon, and
    /// the ladder is drawn by the states that let it down, `[A_LADOW]` and
    /// `[A_GO_BALON]`.
    #[test]
    fn the_levels_own_balloon_is_parked_in_the_air_without_its_ladder() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let mount = crate::level_build::the_mount_he_owns(&manifest).expect("RAN.01 places its lion's balloon");
        let object = &manifest.objects[mount];
        assert_eq!(
            object.pos,
            ll_cook::manifest::PointI32 { left: 14_520, top: 210 },
            "…over its bird's plate, at its own line"
        );
        let frame = object.anims.first().expect("the placement's own picture");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == frame.sheet).expect("the sheet its own line names");
        let drawn = &sheet.frames[frame.frame as usize];
        assert_eq!((drawn.width, drawn.height), (62, 206), "the frame as the level drew it: body AND ladder");
        assert_eq!(drawn.source_anchor, ll_cook::manifest::PointI32 { left: 13, top: 102 }, "and its own join line");
        let parked = parked_picture_rows(drawn);
        assert_eq!(parked, 102, "parked, it draws down to that join and no further");
        assert_eq!(
            (object.pos.top as f32 - drawn.source_anchor.top as f32 + i32::try_from(parked).unwrap_or(0) as f32),
            210.0,
            "…so its body's foot is the mooring line the ride is set down AT, in the air"
        );
        assert_eq!(
            crate::placed_picture_box(&manifest, object, 0, frame.frame as usize)
                .map(|(_left, top, _right, bottom)| (top, bottom)),
            Some((108.0, 314.0)),
            "and its box is still the whole picture: the ladder is drawn elsewhere, never hidden from the level's records"
        );
        // The same reading the lion's own sheet writes for the states
        // where the balloon is simply standing: `uj07` rows 0…6 carry no
        // ladder at all — 108 rows of balloon — and only from row 7 does
        // one grow down to 173. A parked balloon is never taller than
        // those, whatever sheet it is drawn from.
        let no_ladder = manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == "uj07")
            .map(|sheet| sheet.frames.iter().map(|candidate| candidate.height).min().unwrap_or(0))
            .expect("the level carries the lion's own standing sheet");
        assert!(
            no_ladder >= 100 && parked <= no_ladder,
            "a parked balloon ({parked} rows) is no taller than the level's own no-ladder rows ({no_ladder})"
        );
    }

    /// THE BALLOON HE GETS OUT OF HANGS FROM ITS OWN REST CELL, AT ITS
    /// MOORING (the forty-third word, 2026-12-09, at this same boss: "still
    /// anchor bring baloon down, and still animation of geting out of baloon
    /// [uj11] is executing to high" — and, in play, "first animation moving
    /// bit left, second animation is below map"). `uj11` is the balloon's
    /// picture, run forwards by `[A_LADOW]` and back by `[A_GO_BALON]`: its
    /// rest cell is 62 × 107 with its anchor at (29,105) — the envelope, the
    /// basket, and the lion IN that basket — and every later cell keeps the
    /// envelope at row 0 while it grows to 207 rows and walks its OWN anchor
    /// to (68,198) to follow HIM down the ladder. So that anchor is where
    /// the LION stands in the art, never where the BALLOON hangs, and the
    /// foot anchor the cook derives is the rope's anchor symbol at the
    /// picture's foot. Measured with the picture hung at his body: its top
    /// at y=4, 101 px above the air the flight's art and the parked
    /// placement both stand it in; the ladder's foot in mid-air over the
    /// plate; the balloon slid up to 39 px sideways by the cells that show
    /// him stepped out of the basket; and at the start of the boarding —
    /// which opens while he is still walking to the balloon ON the level's
    /// ground — the whole picture below that ground. Hung from its own rest
    /// cell at the mooring the level states (`BAL_RAN` at (14 520,210), the
    /// same y the arena takes as `Arena::moor_line`), the picture's foot is
    /// y=312: the level's own 27 px above its plate at y=339, the gap the
    /// forty-first word's law cites, and the balloon moves in neither axis
    /// for the whole of both states.
    #[test]
    fn the_balloon_he_gets_out_of_hangs_from_its_own_rest_cell_at_its_mooring() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let ride = crate::lion::load_balloon_ride(&manifest.animations)
            .expect("RAN.01 is the lion whose states close the chain");
        assert_eq!(ride.set_down.sheet, "uj11", "the set-down carries its own art word");
        // The same drawing is the end of both boarding chains — which is
        // all `Lion::runs_his_balloons_picture` asks of the records: the
        // sheet the running state names, never a state name written here.
        let boards = ride
            .board_from_left
            .iter()
            .chain(ride.board_from_right.iter())
            .filter(|state| state.sheet == ride.set_down.sheet)
            .count();
        assert!(boards > 0, "…and a boarding state names that same drawing");
        for state in [&ride.wear, &ride.walk_left, &ride.walk_right, &ride.fly, &ride.land] {
            assert_ne!(
                state.sheet, ride.set_down.sheet,
                "{} runs his body art, not the balloon's picture",
                state.state
            );
        }
        let sheet = manifest
            .sheets
            .iter()
            .find(|sheet| sheet.name == "uj11")
            .expect("the level carries the balloon's own picture");
        let hang = balloon_picture_hang(sheet).expect("the sheet states the point its balloon hangs from");
        assert_eq!(hang, (29, 105), "its rest cell: across at the basket, 105 rows below the envelope");
        assert_eq!(
            sheet.frames.iter().map(|frame| (frame.width, frame.height)).min(),
            Some((62, 107)),
            "and that is the one cell with nothing hanging below the basket"
        );
        // What the per-frame anchors do is exactly what the rule refuses:
        // the cells walk with the LION inside the art.
        let (down, across) = sheet.frames.iter().fold((0, 0), |walked, frame| {
            (walked.0.max(frame.source_anchor.top - hang.1), walked.1.max((frame.source_anchor.left - hang.0).abs()))
        });
        assert!(
            (90..=100).contains(&down) && (35..=45).contains(&across),
            "{down} rows down and {across} px across of it — the too-high and the sideways slide the word names"
        );
        let mount = crate::level_build::the_mount_he_owns(&manifest).expect("RAN.01 places its lion's balloon");
        let (moor_across, moor_line) =
            (manifest.objects[mount].pos.left as f32, manifest.objects[mount].pos.top as f32);
        assert_eq!(
            (moor_across, moor_line),
            (14_520.0, 210.0),
            "the line the ride is set down AT is the placement's own"
        );
        let tallest = sheet.frames.iter().map(|frame| frame.height).max().unwrap_or(0);
        assert_eq!(
            moor_line - hang.1 as f32,
            105.0,
            "hung as the rule says, every cell's row 0 — the envelope's top — is at y=105"
        );
        assert_eq!(
            moor_line - hang.1 as f32 + tallest as f32,
            312.0,
            "…and the rope's anchor at the picture's foot is y=312, 27 px above the level's own plate at y=339"
        );
        // Hung at his body instead — which is what this engine did — the
        // same frames stand the balloon in the top of the view.
        let feet = sheet.frames.iter().map(|frame| frame.anchor.top).max().unwrap_or(0);
        assert_eq!(moor_line - feet as f32, 4.0, "at the foot anchor its top is 101 px above the air it is moored in");
    }

    /// THE UNCLAIMED KIT REACHES THE PICTURE BY THE SAME LOOKUP: the
    /// harpoon bolt's art is carried unclaimed — no object or state
    /// names its sheet (the census answer 5) — so the one frame-meta
    /// lookup every actor draw walks through, `sheet_frame`, is what
    /// has to reach it. ENA's `pocisk_harpun` is the one such kit
    /// this repository carries (measured 2026-12-12); its two frames
    /// are the 12×5 bar and the 12×13 vertical the bolt draws per
    /// axis. A sheet the bundle carries nowhere is still nothing.
    #[test]
    fn the_frame_lookup_reaches_the_kits_no_object_and_no_state_name() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        assert!(
            !manifest.sheets.iter().any(|sheet| sheet.name == "pocisk_harpun"),
            "the kit is unclaimed — no `obj`/state word reaches it",
        );
        let level = LevelAssets {
            manifest,
            light_px: ll_render::TexId::zero(),
            layers: Default::default(),
            sheets: Default::default(),
            screens_art: Default::default(),
            unclaimed: Default::default(),
            rope_pictures: Default::default(),
            plant_pictures: Default::default(),
            wall_pictures: Default::default(),
            weapon_pictures: Default::default(),
            plant_throws: Default::default(),
            painted_ground: Default::default(),
        };
        let bar = sheet_frame(&level, "pocisk_harpun", 0).expect("the bolt kit the load named, by its name");
        assert_eq!((bar.width, bar.height), (12, 5), "the horizontal bar, the shot's own frame");
        let vertical = sheet_frame(&level, "pocisk_harpun", 1).expect("the kit's second frame");
        assert_eq!(
            (vertical.width, vertical.height),
            (12, 13),
            "the vertical bar, for the straight-up and straight-down poses"
        );
        assert!(sheet_frame(&level, "pocisk_nie_istnieje", 0).is_none(), "no such sheet is still nothing");
    }
    /// THE ROOM RULE AT THE REAL BUNDLE (the owner, 2026-12-13: "seem be
    /// to high, looks like that texture is above ground, is visible empty
    /// space below"). ENA.03 draws its nearest plan `plan1a.pcm` 6 720×700
    /// and its own `world_size` is 7 500×574: the plan is 126 px TALLER
    /// than the world it stands in, and `speed=` puts it at 130% on both
    /// axes. There is no room in that pair for a vertical drift, and the
    /// level's painted seabed is the only ground this level's picture has.
    /// So the plan keeps its bottom on the world's floor at every camera,
    /// and its authored sideways half is untouched. What the level PLACED on
    /// that plan keeps the whole authored percent — its drift is a separate
    /// law (`plane_shift`), and this level's accepted routes measure that it
    /// stays so. The plan that DOES have room — `plan3` at 960×420 — keeps
    /// drifting at its authored 59%: the rule is asked of the room, never of
    /// the level.
    #[test]
    fn a_plan_the_level_made_taller_than_its_world_keeps_its_floor_at_every_view() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let (world_width, world_height) =
            (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
        assert_eq!((world_width, world_height), (7_500.0, 574.0), "the world this level's own records state");
        let near = manifest.layers.iter().find(|layer| layer.name == "plan1a").expect("the near plan the level draws");
        assert_eq!(
            (near.size.width, near.size.height, near.scroll),
            (6_720, 700, [130, 130]),
            "the plan this law is about, at its records"
        );
        let far = manifest.layers.iter().find(|layer| layer.name == "plan3").expect("the far plan the level draws");
        assert!(
            (far.size.height as f32) < world_height,
            "and that plan has room to drift, so this rule must not touch it"
        );

        // Where the default launch can put the view: 640×360 world px (the
        // default 1280x720 window at the default zoom), its centre at the
        // level's floor, mid-height and ceiling. `FollowCam` clamps those to
        // the map, so the view's own top is 214, 120 and 0 px — the 214 is
        // the deepest the default window goes, and the case this rule is about.
        let views = [574.0, 300.0, 0.0];
        for line in views {
            let view = FollowCam::new(2_000.0, line, 640.0, 360.0, world_width, world_height, Tunables::default());
            let (across, top) = backdrop_anchor(near, &view, world_height);
            assert_eq!(
                top,
                world_height - 700.0,
                "the near plan stands pinned to the world's floor at view top {}",
                view.top
            );
            assert!(top + 700.0 >= world_height, "its art reaches the world's floor at view top {}", view.top);
            assert!(top <= view.top, "and it still covers the top of the view");
            assert_eq!(across, view.left * (1.0 - 1.3), "the authored 130% keeps its sideways half");
            let (shift_across, shift_down) = plane_shift(near, &view);
            assert_eq!(
                (shift_across, shift_down),
                (view.left * (1.0 - 1.3), view.top * (1.0 - 1.3)),
                "what the level PLACED on the plan keeps both halves of its authored \
                 percent, at view top {}",
                view.top
            );
            assert_eq!(shift_across, across, "and it drifts with the plan sideways");
            // The plan that has room still moves at its authored percent.
            if view.top > 0.0 {
                assert_ne!(
                    backdrop_anchor(far, &view, world_height).1,
                    world_height - far.size.height as f32,
                    "the far plan drifts, view top {}",
                    view.top
                );
            }
        }
    }

    /// A staged bundle's manifest, read the way the game reads it. The
    /// scope of a picture law can only be measured over every level this
    /// repository ships, so a scope pin asks all of them by slug.
    fn staged(slug: &str) -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// ONLY THE PLAN WHOSE OWN `speed=` IS OVER 100 IS THE PICTURE'S FRONT
    /// PLANE (**ENGINE LAW** of 2026-12-15, the scope half of it; law and
    /// measurements at docs/rendering-and-camera.md §THE NEAR PLAN IS THE
    /// FOREGROUND PLANE). `speed=` is a share of the camera and this engine
    /// already reads it in two cases — under 100 the plan is behind the
    /// world, at 100 it IS the world; this asks the third case its own
    /// number states, over 100, and takes the answer from the record and
    /// nowhere else: no level name, no plane name. Measured across the four
    /// staged bundles the day the law was written, the numbers below are
    /// those measurements. ENA.03's `plan1a` at (130,130) is the only front
    /// plane any of them writes, which is why the accepted pictures of the
    /// other three cannot move under this law — and why the other scoping
    /// that was tried, "the LAST plan in the `tlo=` list is the front one",
    /// is refused here: all four bundles list a last plan, three of them at
    /// the world's own pace, so that scope repaints ZARIA.01 and RAN.01 for
    /// a word only ENA.03 spoke.
    #[test]
    fn only_the_plan_whose_own_speed_is_over_100_is_the_pictures_front_plane() {
        let the_staged_records = [
            ("ena-03", vec![[59, 59], [100, 100], [130, 130]], vec![2usize]),
            ("ran-01", vec![[40, 80], [70, 70], [100, 100]], vec![]),
            ("zaria-01", vec![[39, 40], [85, 66], [100, 100]], vec![]),
            ("zaria-02", vec![[39, 40], [70, 66], [100, 100]], vec![]),
        ];
        for (slug, the_speeds, the_front_ones) in the_staged_records {
            let manifest = staged(slug);
            let speeds: Vec<[u32; 2]> = manifest.layers.iter().map(|layer| layer.scroll).collect();
            assert_eq!(speeds, the_speeds, "{slug}: the `speed=` words its own records write");
            assert_eq!(
                planes_of(&manifest.layers, Planes::InFrontOfTheActors),
                the_front_ones,
                "{slug}: which of its planes paints over its actors"
            );
            let every_other_one: Vec<usize> =
                (0..manifest.layers.len()).filter(|at| !the_front_ones.contains(at)).collect();
            assert_eq!(
                planes_of(&manifest.layers, Planes::BehindTheActors),
                every_other_one,
                "{slug}: a plane is painted by exactly one pass"
            );
            for layer in &manifest.layers {
                assert_eq!(
                    is_the_foreground_plane(layer),
                    layer.scroll.iter().any(|&pace| pace > 100),
                    "{}: the answer is the record's number, on either axis, and nothing else",
                    layer.name
                );
            }
        }
    }

    /// WHAT COMES WITH THE FRONT PLANE IS WHAT THE LEVEL HUNG ON IT. The
    /// plane's picture is ONE picture — its art and then the placements its
    /// own `plany=` puts on it — so moving the plane in front moves those
    /// placements with it, and nothing else. ENA.03 hangs 32 placements on
    /// `plan1a`: the wall (`SKALA`) and its target (`SKALA_A`), the głaz
    /// under it, four `PLANT`s, eight `ANIBACK`s, the oil film, the two
    /// chain-hung anchors, and the dripping ceiling with the drops it was
    /// handed — the second item-13 law's own machinery, which is why those
    /// drops still draw with the ceiling they fall from. Paint only: every
    /// one of these keeps its box, its rows and its price where they are
    /// (`combat::answer_the_chain_hung_anchors`,
    /// `combat::answer_the_dripping_ceiling` are not asked here at all).
    #[test]
    fn the_placements_that_come_with_the_front_plane_are_the_ones_hung_on_it() {
        fn hung_on_the_front_plane(manifest: &Manifest) -> Vec<&str> {
            let front = planes_of(&manifest.layers, Planes::InFrontOfTheActors);
            let mut kinds: Vec<&str> = manifest
                .objects
                .iter()
                .filter(|object| rides_a_plane(&manifest.layers, object).is_some_and(|plane| front.contains(&plane)))
                .map(|object| object.kind.as_str())
                .collect();
            kinds.sort_unstable();
            kinds
        }
        let the_level_that_writes_one = staged("ena-03");
        let ena_03 = hung_on_the_front_plane(&the_level_that_writes_one);
        assert_eq!(
            ena_03,
            [
                "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "GLAZ",
                "KOTWICA", "KOTWICA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLAS",
                "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "OLEJ", "PLANT", "PLANT", "PLANT",
                "PLANT", "SKALA", "SKALA_A"
            ],
            "the 32 placements ENA.03 hangs on its near plan — its wall, its ceiling and its plants"
        );
        for slug in ["ran-01", "zaria-01", "zaria-02"] {
            assert!(
                hung_on_the_front_plane(&staged(slug)).is_empty(),
                "{slug} writes no front plane, so it defers nothing"
            );
        }
    }

    /// THE MARK ON A PICTURE PAINTS AFTER THE PICTURE IT IS ON, AND NOTHING
    /// ELSE MOVES (the scope half of the picture law at
    /// docs/rendering-and-camera.md §THE MARK ON A PICTURE PAINTS AFTER IT;
    /// `plane_paint_order`). The order of one plan's pictures is the level's
    /// own, and this engine moves exactly one kind in it: a wall's marked
    /// target, which is the mark drawn on the wall's own art (measured
    /// 2026-12-15 — the two sheets agree at all 3 119 px of overlapping ink,
    /// and the accepted picture carried the wall's colour at all 80 px where
    /// they disagree). Of the four staged bundles only ENA.03 places that
    /// kind, so the other three are pinned here at their untouched manifest
    /// order: their pictures cannot move under this rule.
    #[test]
    fn the_mark_on_a_walls_picture_paints_after_the_wall() {
        for slug in ["ena-03", "ran-01", "zaria-01", "zaria-02"] {
            let manifest = staged(slug);
            let marks: Vec<usize> = manifest
                .objects
                .iter()
                .enumerate()
                .filter(|(_, object)| is_wall_target(&object.kind))
                .map(|(index, _)| index)
                .collect();
            for position in 0..manifest.layers.len() {
                let the_levels_own_order: Vec<usize> = manifest
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, object)| object.plane == Some(position) && !object.raw)
                    .map(|(index, _)| index)
                    .collect();
                let order = plane_paint_order(&manifest.objects, &[], position);
                assert_eq!(
                    order.len(),
                    the_levels_own_order.len(),
                    "{slug} plan {position}: the same placements, none added and none dropped"
                );
                assert_eq!(
                    order.iter().filter(|index| !marks.contains(index)).copied().collect::<Vec<_>>(),
                    the_levels_own_order.iter().filter(|index| !marks.contains(index)).copied().collect::<Vec<_>>(),
                    "{slug} plan {position}: nothing but a mark moves, and it keeps the level's order among the rest"
                );
                if marks.is_empty() {
                    assert_eq!(
                        order, the_levels_own_order,
                        "{slug} places no wall's mark, so its plan is the manifest's own order"
                    );
                    continue;
                }
                if !the_levels_own_order.contains(&marks[0]) {
                    // This plan does not carry the mark: it is the level's
                    // own order, whatever plan this is.
                    assert_eq!(order, the_levels_own_order, "{slug} plan {position}: the mark is not on it");
                    continue;
                }
                assert_eq!(marks.len(), 1, "{slug}: ENA.03 places exactly one mark");
                let mark = marks[0];
                assert_eq!(order.last(), Some(&mark), "{slug}: the mark is pushed after every picture on its plan");
                let wall =
                    manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA.03 places its wall");
                let (at_wall, at_mark) = (
                    order.iter().position(|index| *index == wall).expect("the wall is on the plan"),
                    order.iter().position(|index| *index == mark).expect("the mark is on the plan"),
                );
                assert!(
                    at_wall < at_mark,
                    "and the wall the mark is drawn on comes before it: {at_wall} then {at_mark}"
                );
            }
        }
    }

    /// ONLY ENA.03'S SET PIECE IS A MACHINE THAT RIDES A PLAN. A placement on
    /// a plan that moves at the world's own pace does not ride it
    /// (`rides_a_plane`), and RAN.01, ZARIA.01 and ZARIA.02 claim every
    /// machine they place on exactly that plan — their `plan1` at
    /// `speed=100,100` — so those machines are drawn by the placement pass,
    /// as they have always been. Measured 2026-12-15 over all four cooked
    /// manifests, the only claimed machines on a drifting plan are ENA.03's
    /// wall and its mark; that is the boundary of the read
    /// `Game::plane_riders` now makes (a machine draws the state its machine
    /// reached, `Gadget::current_frame`), so no other level's picture moves
    /// with it.
    #[test]
    fn only_the_set_pieces_of_a_wall_ride_a_drifting_plan() {
        for slug in ["ena-03", "ran-01", "zaria-01", "zaria-02"] {
            let manifest = staged(slug);
            let riders: Vec<&str> = manifest
                .objects
                .iter()
                .filter(|object| rides_a_plane(&manifest.layers, object).is_some() && crate::gadgets::is_gadget(object))
                .map(|object| object.kind.as_str())
                .collect();
            let expected: &[&str] = if slug == "ena-03" { &["SKALA_A", "SKALA"] } else { &[] };
            assert_eq!(
                riders, expected,
                "{slug}: which of its machines rides a plan that does not move at the world's pace"
            );
        }
    }
}
