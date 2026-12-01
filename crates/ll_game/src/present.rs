//! The picture this engine paints: every sprite builder, in one place (moved
//! out of `main.rs` intact, docs/archive/REFACTOR-PLAN.md P1). The physics owns
//! where things ARE; this module owns what they LOOK like — the sheet and frame
//! an action or a state draws (`sheet_frame`, the lion's mirroring law), how
//! placed art is anchored to the world (`picture_at`, `actor_sprite`, the
//! swimmer split at its water line), the level's authored interface
//! (`hud_sprites`), and the framing of a spent life (`death_screen_sprites`).
//! Nothing here changes a body's place; the builders only answer "draw it".
//!
//! The frame ASSEMBLY came here too (structure plan Phase D, 2026-12-01):
//! the picture half of a frame — `build_frame` and its sprite passes
//! (`backdrop_sprites`, `placement_sprites`, `air_and_ground_sprites`,
//! `figure_and_interface`), the lion's animator and its sheet-reading
//! rules (`lion_playback`, `set_lion_playback`, `lion_sheet_name`,
//! `lion_sheet`, `lion_body`, `row_art_state`), and the parallax maths
//! (`backdrop_tiles`, `backdrop_anchor`, `plane_shift`). They sit as an
//! `impl Game` block here, at `Game`'s own module distance from
//! `state.rs`; the frame loop still calls them from the root.

use std::collections::BTreeMap;

use ll_cook::manifest::{BakedLayer, PlacedObject, StateTimeline};
use ll_render::{Camera, Lens, Sprite, SpriteMode, TexId};

use crate::assets::{self, LevelAssets};
use crate::creatures;
use crate::follow::FollowCam;
use crate::items::{Inventory, ItemKind};
use crate::lion::{self, Action, ENERGY_AT_START, Facing, Lion, PHYS_DT};
use crate::playback::Animator;
use crate::level_build::{world_size, Owner};
use crate::playback::find_timeline;
use crate::rows::{self, ROW_MS_IN_S, Tempo};
use crate::state::Game;
use crate::gadgets::ground_line_sprites;
use crate::powerups::{ARMOR_BAND_PX, ARMOR_BEND_PX};
use crate::{draw_order, is_decor, rides_a_plane};
use crate::mechanics;
use crate::powerups::Effect;

/// Half of a hurt body's blink cycle, in physics steps: one iteration
/// of the original's 50 ms engine clock, so the hit is visible for as
/// long as it is real — the window itself is the hurt reaction's own
/// rows (`Lion::hit_from`, `Creature::hit_by_lion`).
const BLINK_TICKS: u64 = (lion::ENGINE_ITERATION / PHYS_DT) as u64;

/// Render of a placed level object at one animation frame, faithful to
/// the original blitter: the frame is drawn at `pos` minus its own
/// SOURCE anchor (0,0 when it has none — raw bitmaps land top-left),
/// mirrored when the authored frame number was negative. The normalized
/// foot anchor belongs to the lion's physics only, not to placements.
pub(crate) fn object_sprite(
    level: &LevelAssets,
    obj: &PlacedObject,
    frame_idx: usize,
    mirrored: bool,
) -> Option<Sprite> {
    object_state_sprite(level, obj, 0, frame_idx, mirrored)
}

/// An object that rides one of the level's parallax planes, drawn where
/// that plane puts it: its own first state at its authored pacing, the
/// same picture the main object pass draws, shifted by the plane's
/// drift. Nothing of the level's behaviour runs on another plane —
/// the original's own collision pass refuses an object whose plane is
/// not the mover's — which is why only `raw`-free scenery (the
/// background snake, the web) is ever reached here.
pub(crate) fn plane_object_sprite(
    level: &LevelAssets,
    obj: &PlacedObject,
    anim: &mut Option<Animator>,
    dt: f32,
    shift: (f32, f32),
) -> Option<Sprite> {
    let (frame, mirrored) = match anim.as_mut() {
        Some(a) => {
            let rows = obj.anims.first()?;
            let entry = a
                .advance_entry(dt)
                .min(rows.timeline.len().saturating_sub(1));
            let (frame, _, m) = rows.timeline.get(entry).or(rows.timeline.first())?;
            (*frame, *m)
        }
        None => (obj.anims.first().map_or(0, |a| a.frame as usize), false),
    };
    let mut spr = object_sprite(level, obj, frame, mirrored)?;
    spr.dst[0] += shift.0;
    spr.dst[1] += shift.1;
    Some(spr)
}

/// Splits the column's scroll into the pieces to draw: `(first source
/// row, rows, offset below the top of the box)`. The column is built
/// from the strip's own pattern repeat tiled end to end — that is the
/// distance the art repeats at, so the joins carry on with the chevrons
/// in step instead of throwing them a chevron out of phase, and the
/// pieces abut exactly: the box is covered with no gap and no overlap.
/// The band runs DOWNWARD as the scroll grows: the row shown at a given
/// height is the one `scroll` px ABOVE it, which is water falling.
pub(crate) fn column_pieces(frame_h: u32, pattern_px: u32, scroll: f32) -> Vec<(u32, u32, f32)> {
    let p = pattern_px.clamp(1, frame_h.max(1));
    let phase = scroll.rem_euclid(p as f32).floor() as i64;
    let mut pieces = Vec::new();
    let mut at = 0i64;
    while at < i64::from(frame_h) {
        // The row of the strip's repeat that belongs at this dst row.
        let row = (at - phase).rem_euclid(i64::from(p));
        let rows = (i64::from(p) - row).min(i64::from(frame_h) - at) as u32;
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
pub(crate) fn column_sprites(level: &LevelAssets, obj: &PlacedObject, scroll: f32) -> Vec<Sprite> {
    let Some(anim) = obj.anims.first() else { return Vec::new() };
    let Some(sheet) = level.manifest.sheets.iter().find(|s| s.name == anim.sheet) else {
        return Vec::new();
    };
    let Some(tex) = level.sheets.get(&sheet.name) else { return Vec::new() };
    let Some(f) = sheet.frames.first() else { return Vec::new() };
    // Where the placement puts the strip: its authored position minus the
    // frame's source anchor, exactly as every other placed object draws.
    let (x, y) = (
        obj.pos.x as f32 - f.source_anchor.x as f32,
        obj.pos.y as f32 - f.source_anchor.y as f32,
    );
    column_pieces(f.h, mechanics::COLUMN_PATTERN_PX, scroll)
        .into_iter()
        .map(|(row, rows, dy)| Sprite {
            tex: *tex,
            src: [f.x, f.y + row, f.w, rows],
            dst: [x, y + dy, f.w as f32, rows as f32],
            mode: SpriteMode::Normal,
        })
        .collect()
}

/// The same, drawing one of the object's other script states: the lake
/// and the boulders pick their sheet from the state their machine is
/// in, and those states have different sheets.
pub(crate) fn object_state_sprite(
    level: &LevelAssets,
    obj: &PlacedObject,
    anim_idx: usize,
    frame_idx: usize,
    mirrored: bool,
) -> Option<Sprite> {
    picture_at(
        level,
        obj,
        anim_idx,
        frame_idx,
        mirrored,
        (obj.pos.x as f32, obj.pos.y as f32),
    )
}

/// The same picture `object_state_sprite` draws, at a place this engine
/// gives it rather than the one the level wrote. The frame, its anchor
/// and the state it is read from are still the placement's own — that
/// is the point: the art stays the level's even where the place is not.
pub(crate) fn picture_at(
    level: &LevelAssets,
    obj: &PlacedObject,
    anim_idx: usize,
    frame_idx: usize,
    mirrored: bool,
    at: (f32, f32),
) -> Option<Sprite> {
    let sheet = level.manifest.sheets.iter().find(|s| s.name == obj.anims[anim_idx].sheet)?;
    let tex = level.sheets.get(&sheet.name)?;
    let idx = frame_idx.min(sheet.frames.len().checked_sub(1)?);
    let f = sheet.frames.get(idx)?;
    Some(Sprite::anchored(
        *tex,
        [f.x, f.y, f.w, f.h],
        [f.source_anchor.x, f.source_anchor.y],
        at.0,
        at.1,
        mirrored,
    ))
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
    pic: &PlacedObject,
    at_x: f32,
    foot_y: f32,
    facing: Facing,
) -> Option<(f32, f32, bool)> {
    let parent = pic.attached_to?;
    let dx = (pic.pos.x - parent.x) as f32;
    // Facing left draws the authored art as written and the offset
    // with it; facing right mirrors both, which keeps the authored
    // +20 and matches what was drawn there all along.
    let (x, flipped) = match facing {
        Facing::Left => (at_x - dx, false),
        Facing::Right => (at_x + dx, true),
    };
    Some((x, foot_y, flipped))
}

/// One of those pictures, drawn where the animal fell: exactly where
/// the last frame of its death art lays the thing it carried — on the
/// ground at its feet, on the side it was facing, in that frame's own
/// orientation (`fallen_picture_place`).
pub(crate) fn fallen_picture_sprite(
    level: &LevelAssets,
    pic: &PlacedObject,
    at_x: f32,
    foot_y: f32,
    facing: Facing,
) -> Option<Sprite> {
    let (x, y, flipped) = fallen_picture_place(pic, at_x, foot_y, facing)?;
    let sheet = pic.anims.first()?.sheet.as_str();
    let f = sheet_frame(level, sheet, 0)?;
    Some(Sprite::anchored(
        *level.sheets.get(sheet)?,
        [f.x, f.y, f.w, f.h],
        [f.source_anchor.x, f.h as i32],
        x,
        y,
        flipped,
    ))
}

/// Where this picture's animal was defeated, if it was: the picture is
/// known by its index, and nothing answers before the blow that beat the
/// animal is recorded.
pub(crate) fn left_behind_at(
    left_behind: &[(usize, f32, f32, Facing)],
    index: usize,
) -> Option<(f32, f32, Facing)> {
    left_behind
        .iter()
        .find(|(i, ..)| *i == index)
        .map(|(_, x, y, facing)| (*x, *y, *facing))
}

/// The picture this placement is, if the animal whose record carried it
/// was defeated here. Both draw paths (the window and the one-frame
/// `--shot` view) ask this one question, and while the animal is still
/// walking the answer is that nothing is drawn: the record's picture
/// belongs to the end of the animal's art, not to its back and not to
/// the coordinates it names.
pub(crate) fn left_behind_sprite(
    level: &LevelAssets,
    pic: &PlacedObject,
    index: usize,
    left_behind: &[(usize, f32, f32, Facing)],
) -> Option<Sprite> {
    let (at_x, foot_y, facing) = left_behind_at(left_behind, index)?;
    fallen_picture_sprite(level, pic, at_x, foot_y, facing)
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
    obj: &PlacedObject,
    anim: &mut Option<Animator>,
    dt: f32,
    state: usize,
) -> Option<Sprite> {
    let rows = obj.anims.get(state)?;
    let entry = anim.as_mut().map_or(0, |a| a.advance_entry(dt));
    let entry = entry.min(rows.timeline.len().saturating_sub(1));
    let (frame, _, mirrored) = *rows.timeline.get(entry).or(rows.timeline.first())?;
    object_state_sprite(level, obj, state, frame, mirrored)
}

/// Render of a living creature: same art as a placement, but anchored
/// at the frame's BOTTOM line at the physics body — grounded art stands
/// on the terrain whatever the element's own anchor says. At rest this
/// reproduces the authored placement exactly (`pos.y + h - h`).
pub(crate) fn actor_sprite(
    level: &LevelAssets,
    sheet_name: &str,
    frame_idx: usize,
    mirrored: bool,
    x: f32,
    foot_y: f32,
) -> Option<Sprite> {
    let f = sheet_frame(level, sheet_name, frame_idx)?;
    Some(Sprite::anchored(
        *level.sheets.get(sheet_name)?,
        [f.x, f.y, f.w, f.h],
        [(f.w / 2) as i32, f.h as i32],
        x,
        foot_y,
        mirrored,
    ))
}

/// One water-line track per sheet any swimmer object draws from.
pub(crate) fn build_water_tracks(level: &LevelAssets) -> BTreeMap<String, Vec<i32>> {
    let mut tracks = BTreeMap::new();
    for obj in &level.manifest.objects {
        if !creatures::is_swimmer(obj) {
            continue;
        }
        for anim in &obj.anims {
            if tracks.contains_key(&anim.sheet) {
                continue;
            }
            if let Some(sheet) = level.manifest.sheets.iter().find(|sh| sh.name == anim.sheet) {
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
    let n = frames.len();
    let nearest = |i: usize, from: usize| frames[from].water_line.unwrap_or(frames[i].h as i32 - 1);
    let mut track = Vec::with_capacity(n);
    for i in 0..n {
        if let Some(wl) = frames[i].water_line {
            track.push(wl);
            continue;
        }
        let prev = (0..i).rev().find(|&j| frames[j].water_line.is_some());
        let next = (i + 1..n).find(|&j| frames[j].water_line.is_some());
        let wl = match (prev, next) {
            (Some(p), Some(q)) => {
                let (a, b) = (frames[p].water_line.unwrap(), frames[q].water_line.unwrap());
                let t = (i - p) as f64 / (q - p) as f64;
                (a as f64 + (b - a) as f64 * t).round() as i32
            }
            // Only one side (or neither): hold the ring level.
            (Some(p), None) => nearest(i, p),
            (None, Some(q)) => frames[q].water_line.unwrap(),
            (None, None) => frames[i].h as i32 - 1,
        };
        track.push(wl);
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
pub(crate) fn swimmer_lift_px(ring: i32) -> f32 {
    ring.max(0) as f32 * SWIMMER_LEAP_STRETCH
}

/// One part of a swimmer frame: the rows it takes from the sheet and
/// the world point its anchor is placed at.
pub(crate) struct SwimmerPart {
    pub(crate) src: [u32; 4],
    pub(crate) anchor: [i32; 2],
    pub(crate) x: f32,
    pub(crate) y: f32,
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
    x: f32,
    water_y: f32,
) -> Vec<SwimmerPart> {
    let h = frame.h as i32;
    let lift = swimmer_lift_px(ring);
    if !(0..h).contains(&ring) {
        return vec![SwimmerPart {
            src: [frame.x, frame.y, frame.w, frame.h],
            anchor: [frame.source_anchor.x, ring],
            x,
            y: water_y - lift,
        }];
    }
    let mut parts = Vec::with_capacity(2);
    if ring > 0 {
        parts.push(SwimmerPart {
            src: [frame.x, frame.y, frame.w, ring as u32],
            anchor: [frame.source_anchor.x, ring],
            x,
            y: water_y - lift,
        });
    }
    parts.push(SwimmerPart {
        src: [frame.x, frame.y + ring as u32, frame.w, (h - ring) as u32],
        anchor: [frame.source_anchor.x, 0],
        x,
        y: water_y,
    });
    parts
}

/// Render of a swimmer: pin the frame's (possibly interpolated)
/// water-line row to the pond line at the placed spot — the whole
/// loop then reads as one continuous piece of water: fish leaping
/// out of a fixed hole, diving back in, settling.
pub(crate) fn swimmer_sprites(
    level: &LevelAssets,
    ring: i32,
    sheet_name: &str,
    frame_idx: usize,
    mirrored: bool,
    x: f32,
    water_y: f32,
) -> Vec<Sprite> {
    let Some(f) = sheet_frame(level, sheet_name, frame_idx) else {
        return Vec::new();
    };
    let Some(tex) = level.sheets.get(sheet_name) else {
        return Vec::new();
    };
    let tex = *tex;
    swimmer_parts(f, ring, x, water_y)
        .into_iter()
        .map(|p| Sprite::anchored(tex, p.src, p.anchor, p.x, p.y, mirrored))
        .collect()
}

pub(crate) fn sheet_frame<'a>(
    level: &'a LevelAssets,
    sheet_name: &str,
    frame_idx: usize,
) -> Option<&'a ll_cook::manifest::SpriteFrame> {
    let sheet = level.manifest.sheets.iter().find(|s| s.name == sheet_name)?;
    sheet.frames.get(frame_idx.min(sheet.frames.len() - 1))
}

/// The interface, exactly as authored. The level's `belka.des`
/// belt (cooked into `manifest.hud`) names every part and its
/// top-left on the original 320x200 screen: the energy head
/// (`energia` — 10 frames, the lion's face fading to a bald head
/// as energy drains) and the lives digits (`cyfryd`) bottom-left;
/// bottom-right, ONE framed slot picture: `ikoko` is the whole
/// panel with its red fruit bowl, the count digits are a separate
/// digit-per-frame sheet (`cyfry_m`), and `tools` carries framed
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
pub(crate) fn hud_sprites(
    inventory: &Inventory,
    level: &LevelAssets,
    cam: &FollowCam,
    energy: f32,
    lives: u32,
    hud_scale: f32,
) -> Vec<Sprite> {
    const SCREEN_W: f32 = 320.0;
    const SCREEN_H: f32 = 200.0;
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
    let s = cam.view_w / SCREEN_W * hud_scale;
    let place = |x: i32, y: i32| -> (f32, f32) {
        let sx = if (x as f32) < SCREEN_W / 2.0 {
            cam.left + x as f32 * s
        } else {
            cam.left + cam.view_w - (SCREEN_W - x as f32) * s
        };
        (sx, cam.top + cam.view_h - (SCREEN_H - y as f32) * s)
    };
    let frame_sprite = |sheet: &str, frame: usize, dx: f32, x: i32, y: i32| -> Option<Sprite> {
        let (Some(&tex), Some(f)) = (level.sheets.get(sheet), sheet_frame(level, sheet, frame))
        else {
            return None;
        };
        let (sx, sy) = place(x, y);
        Some(Sprite {
            tex,
            src: [f.x, f.y, f.w, f.h],
            dst: [sx + dx, sy, f.w as f32 * s, f.h as f32 * s],
            mode: SpriteMode::Normal,
        })
    };
    // A number through one of the belt's digit sheets: one frame
    // per digit laid adjacent — exactly the "03" in the frames.
    let digits = |sheet: &str, label: &str, x: i32, y: i32| -> Vec<Sprite> {
        let mut row = Vec::new();
        let mut dx = 0.0;
        for ch in label.chars() {
            let d = usize::from(ch as u8 - b'0');
            if let Some(spr) = frame_sprite(sheet, d, dx, x, y) {
                if let Some(f) = sheet_frame(level, sheet, d) {
                    dx += f.w as f32 * s;
                }
                row.push(spr);
            }
        }
        row
    };
    let placed_of = |sheet: &str| level.manifest.hud.iter().find(|h| h.sheet == sheet);

    // Bottom-left: the energy head and the lives number. The head is
    // the meter itself — frame 0 is the whole face, and the sheet
    // walks to the bald head as the number goes to zero — so it reads
    // the live energy straight across its frames. ENGINE READING: the
    // original's own step between frames is not in the readable data.
    if let Some(p) = placed_of("hud_energia") {
        let n = level
            .manifest
            .sheets
            .iter()
            .find(|s| s.name == "hud_energia")
            .map_or(10, |s| s.frames.len());
        let drained = (1.0 - energy / ENERGY_AT_START).clamp(0.0, 1.0);
        let frame = (drained * (n - 1) as f32).round() as usize;
        out.extend(frame_sprite("hud_energia", frame, 0.0, p.x, p.y));
    }
    if let Some(p) = placed_of("hud_cyfryd") {
        out.extend(digits("hud_cyfryd", &lives.to_string(), p.x, p.y));
    }

    // Bottom-right: ONE slot state at a time, as the reference
    // shows it — the fruit bowl with its count, or the SELECTED
    // piece of equipment. The lion starts the level equipped (the
    // slot holds the machete from the first HUD frame in the LP),
    // and the player cycles the kit; each item draws its framed
    // `tools` sheet icon exactly as authored (`ItemKind::tools_frame`).
    // The belt places the bowl at exactly the tool frame's position,
    // so the fruit is one MORE entry of that cycle — carrying it
    // never overrides the key, or the switch would look dead.
    match inventory.selected() {
        Some(ItemKind::Coconut) => {
            let fruit = inventory.count(ItemKind::Coconut);
            if let Some(p) = placed_of("hud_ikoko") {
                out.extend(frame_sprite("hud_ikoko", 0, 0.0, p.x, p.y));
            }
            if let Some(p) = placed_of("hud_cyfry_m") {
                out.extend(digits("hud_cyfry_m", &format!("{fruit:02}"), p.x, p.y));
            }
        }
        Some(tool) => {
            if let (Some(frame), Some(p)) = (tool.tools_frame(), placed_of("hud_tools")) {
                out.extend(frame_sprite("hud_tools", frame, 0.0, p.x, p.y));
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
pub(crate) fn deflation_carry(elapsed: f32) -> f32 {
    (DEFLATION_CARRY_VIEW_PER_S * elapsed.max(0.0)).min(DEFLATION_CARRY_VIEW)
}

/// The seconds a cut spends before its deflated half begins: its own
/// rows, at the clock they are played at. The picture is framed by that
/// and not by a count of rows, because the list this cut plays is longer
/// than the state's own and a row number is not a clock.
pub(crate) fn deflation_way_in_seconds(rows: &[(usize, u32)]) -> f32 {
    rows.iter()
        .take_while(|(frame, _)| *frame < DEFLATION_STREAK_FRAME)
        .map(|(_, d)| *d as f32)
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
pub(crate) fn death_screen_sprites(
    level: &assets::LevelAssets,
    black: Option<TexId>,
    rows: &[(usize, u32)],
    row: usize,
    elapsed: f32,
    view_w: f32,
    view_h: f32,
) -> Vec<Sprite> {
    let mut out = Vec::new();
    if let Some(t) = black {
        out.push(Sprite {
            tex: t,
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, view_w, view_h],
            mode: SpriteMode::Normal,
        });
    }
    let (Some(tex), Some(sheet)) = (
        level.sheets.get("death").copied(),
        level.manifest.sheets.iter().find(|s| s.name == "death"),
    ) else {
        return out;
    };
    let Some(&(frame_idx, _)) = rows.get(row).or(rows.last()) else {
        return out;
    };
    let Some(f) = sheet.frames.get(frame_idx.min(sheet.frames.len() - 1)) else {
        return out;
    };
    let dst = death_cut_placement(f, sheet, elapsed, view_w, view_h);
    out.push(Sprite {
        tex,
        src: [f.x, f.y, f.w, f.h],
        dst,
        mode: SpriteMode::Normal,
    });
    out
}

/// Where one frame of the cut stands in the picture's own coordinates:
/// the same size and placement law `death_screen_sprites` states, kept
/// apart from the sprite so the framing of a spent life can be read and
/// tested without a texture behind it.
pub(crate) fn death_cut_placement(
    f: &ll_cook::manifest::SpriteFrame,
    sheet: &ll_cook::manifest::SpriteSheet,
    elapsed: f32,
    view_w: f32,
    view_h: f32,
) -> [f32; 4] {
    // One scale for every frame of the sheet — never `f.h`-relative.
    let scale = view_h / 200.0;
    // The tallest body of the animation, centred on the screen; its
    // foot line is the baseline every frame stands on.
    let tallest = sheet.frames.iter().map(|fr| fr.h).max().unwrap_or(1) as f32 * scale;
    let feet = view_h / 2.0 + tallest / 2.0;
    // The deflated half of the cut travels; the puffing half holds the
    // centre, exactly as the original framed it — `elapsed` is negative
    // until the air is out of him, and a negative carry is no carry.
    let carried = deflation_carry(elapsed) * view_w;
    [
        view_w / 2.0 - f.anchor.x as f32 * scale + carried,
        feet - f.anchor.y as f32 * scale,
        f.w as f32 * scale,
        f.h as f32 * scale,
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
pub(crate) fn lion_sprite(
    level: &LevelAssets,
    lion: &Lion,
    frame_idx: usize,
    held: Option<ItemKind>,
    mode: SpriteMode,
) -> Option<Sprite> {
    let sheet = lion_sheet(level, lion, held)?;
    let tex = level.sheets.get(&sheet.name)?;
    let idx = frame_idx.min(sheet.frames.len() - 1);
    let f = sheet.frames.get(idx)?;
    Some(
        Sprite::anchored(
            *tex,
            [f.x, f.y, f.w, f.h],
            [f.anchor.x, f.anchor.y],
            lion.x,
            lion.y,
            lion_mirrored(&sheet.name, lion.facing),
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
    pub(crate) fn lion_playback(&mut self, action: Action, sim_dt: f32)
        -> (Option<(StateTimeline, Tempo)>, f32) {
        let Some(lion) = &mut self.world.lion else {
            return (None, 0.0);
        };
        let timeline = match action {
            Action::Walk => self.world.walk_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS))),
            Action::Idle => self.world.idle_timeline.as_ref().map(|t| (t, Tempo::LegacyLoop)),
            // Working on a boulder (A_KAMIEN): the authored row list,
            // played once across exactly the ticks the physics gave the
            // gesture, so the stick bites at the row the art does it.
            Action::Pry => self.world.pry_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.pry_ticks as f32 * PHYS_DT))),
            // The tool held out at nothing (`A_KAMIEN_PR` with the stick,
            // `A_KILOF_PR` with the pickaxe): the level's rows, played
            // once at the same ÷4 clock the real gesture runs at, and
            // then its LAST row held — which is the frame its first row
            // is, the tool out at nothing. The pose ends when the key
            // does, not when the art does (`Lion::step`).
            Action::Wind => lion
                .wind_tool()
                .and_then(|tool| self.world.wind_ups.get(&tool))
                .map(|w| (&w.timeline, Tempo::Cycle(w.seconds))),
            // Letting go (A_RZUT): the authored row list, played once
            // across exactly the ticks the physics were given for it — the
            // same pairing as the stone gesture, and what makes the fruit
            // leave the hand at the row the art opens it, not before.
            Action::Throw => self.world.throw_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.throw_rows as f32 * PHYS_DT))),
            // Cutting holds in the rock (A_KILOF): the authored row loop,
            // played once per pass — the same pass whose `m 9,-40` rows
            // moved him — so the chop and the pull end together.
            Action::Chisel => self.world.chisel_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.chisel_seconds))),
            // Sitting down with the radio (`A_TO_BOR`): its rows, once, at
            // the pacing they write — the state is nothing but its art, so
            // the two clocks are one and it ends where its rows end. Its
            // last five rows name the `borring` sheet, not `idle`;
            // `lion_sheet` draws the row he is on (`StateTimeline::art`).
            Action::Walkman => self.world.walkman_sit.as_ref().map(|t| (t, Tempo::LegacyHold)),
            // The wait (`A_BORRING`): its rows, repeating the rows its own
            // jump names and never the ones before them, at their own
            // pacing — he fiddles with the radio until he asks to go, which
            // is the only end the state has (`Lion::start_walkman`).
            Action::Boring => self.world.walkman_play.as_ref().map(|t| (t, rows::loop_rows(t))),
            // Putting it away (`A_BOR_END`): three rows back down, once,
            // and the standing state again.
            Action::BoringEnd => self.world.walkman_end.as_ref().map(|t| (t, Tempo::LegacyHold)),
            // In the water (A_WPAD / A_WYJSCIE): each state played once
            // across exactly the ticks its rows gave it, the same way the
            // stone gesture is played, so the art and the physics end
            // together. The body does not move while they run.
            Action::Dive => self.world.dive_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.dive_seconds))),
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
                let t = self.world.death_timeline.as_ref();
                t.map(|t| (t, Tempo::StateFeedFrom(self.world.death_loop)))
            }
            Action::Departure => {
                // While its rows run: played once across exactly the
                // ticks they gave. After them: its last row, held.
                let held = lion.departed();
                let t = if held {
                    self.world.departure_end.as_ref()
                } else {
                    self.world.departure_timeline.as_ref()
                };
                let tempo =
                    if held { Tempo::LegacyHold } else { Tempo::Cycle(self.world.departure_seconds) };
                t.map(|t| (t, tempo))
            }
            Action::DiveOut => self.world.exit_timeline
                .as_ref()
                .map(|t| (t, Tempo::Cycle(self.world.exit_seconds))),
            // Fighting: the rows of the blow now armed (`armed_blow`,
            // taken from the lion each frame), played once across
            // exactly the ticks those rows gave them — the same way
            // the stone gesture and the water states are played —
            // then the authored end the state's chain names. The
            // strike windows were converted at this same clock, so
            // the blow lands at the rows the art has the arm out.
            Action::Fight | Action::FightDown | Action::FightUp => self.world.armed_blow
                .as_ref()
                .map(|b| (&b.timeline, Tempo::Cycle(b.atk_seconds()))),
            // What the attack does after its last blow: the packa's own
            // hide rows, or the machete's sheathe. A spec that names
            // neither never reaches this pose (`Lion::start_fight` keeps
            // `fight_end` at 0), so there is nothing to draw.
            Action::FightEnd => self.world.active_fight
                .as_ref()
                .and_then(|s| s.end_timeline.as_ref().map(|t| (t, Tempo::Cycle(s.end_seconds())))),
            // The hit reaction (`A_DOSTAL`): his own nine rows, once.
            Action::Hit => self.world.hit_timeline
                .as_ref()
                .map(|t| (t, Tempo::LegacyHold)),
            Action::Air => self.world.jump_timeline
                .as_ref()
                .or(self.world.walk_timeline.as_ref())
                .map(|t| (t, Tempo::LegacyHold)),
            // Looking up (Up held on the ground, no climbable near):
            // the authored gesture — it rises, glances, and HOLDS the
            // glance while the key is held (`rows::look_tempo`: one pass at
            // the state-feed clock, then the last frame).
            Action::LookUp => self.world.lookup_timeline
                .as_ref()
                .or(self.world.idle_timeline.as_ref())
                .map(|t| (t, rows::look_tempo(t))),
            // Crouching (Down held on the ground, no climbable near):
            // his own `A_LOOKDOWN` rows — squat to row 5 and HOLD it:
            // the record writes `WAIT !K_DOWN` right there, and the
            // way-up rows belong to letting go, which leaves for Idle
            // (`look_timeline`). The physics do not change: the state
            // is `F=0,0 G=0,200`, feet planted, no walk in it.
            Action::LookDown => self.world.lookdown_timeline
                .as_ref()
                .or(self.world.idle_timeline.as_ref())
                .map(|t| (t, rows::look_tempo(t))),
            // Hand-over-hand: the authored rows at the state-feed clock,
            // exactly as the record wrote them (A_WSP: 300, eight rows of
            // 200, 300 = 2200 row-ms; A_WSP_LIN: 300 then seven of 200 =
            // 1700; at ÷4 that is 0.55 s and 0.425 s a cycle). The clock
            // is never retuned. The climb's PACE is a separate number,
            // measured off these same frames and never under the record's
            // own pace (`offered_climb_pace` → `Lion::set_climb`) — the
            // ladder pose draws 31 px/s and was called too slow, and what
            // carries the extra distance is travel per cycle, not a
            // faster pose.
            Action::Climb => if lion.climbing_rope() {
                &self.world.rope_timeline
            } else {
                &self.world.ladder_timeline
            }
            .as_ref()
            .map(|t| (t, Tempo::StateFeedFrom(0))),
        };
        // Climb poses advance only while the grip actually MOVES:
        // hanging still (or topping out) holds the pose instead of
        // cycling it — the animation runs when the lion climbs.
        let anim_dt = if action == Action::Climb && !lion.climbing_moving() {
            0.0
        } else {
            sim_dt
        };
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
        let frame_idx = lion.animator().advance(anim_dt);
        // The log names the PICTURE, every frame, not every 60th: the
        // frame a transition lands on is the interesting one, and
        // 60-frame sampling walked past the sit's first picture and
        // reported the STATE instead (P1 review; read by
        // `a_standing_lion_sits_when_the_levels_own_rows_run_out`).
        {
            log::debug!(
                "frame {}: lion x={:.1} y={:.1} vy={:.0} action={:?} frame={frame_idx}",
                self.frame_count,
                lion.x,
                lion.y,
                lion.vy,
                picture_action
            );
        }
        frame_idx
    }

    /// The whole picture for this frame, back to front, and the camera
    /// it is seen through. Every pass below asks the same state for
    /// its sprites in the order the original draws them.
    pub(crate) fn build_frame(
        &mut self,
        action: Action,
        frame_idx: usize,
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
        let (armor_lens, death_cut) =
            self.figure_and_interface(&mut sprites, action, frame_idx, blink_off);
        let Some(cam) = &self.world.cam else {
            return None;
        };
        let camera = if death_cut {
            Camera::new(0.0, 0.0, cam.view_w, cam.view_h)
        } else {
            Camera::new(cam.left, cam.top, cam.view_w, cam.view_h)
        };
        Some((camera, sprites, armor_lens))
    }

    /// The painted planes, and the level's animals that RIDE one.
    pub(crate) fn backdrop_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        let (Some(level), Some(cam)) = (&self.world.level, &self.world.cam) else {
            return;
        };
        let (_, wh) = world_size(level);
        if self.app.show_bg {
            for (z, layer) in level.manifest.layers.iter().enumerate() {
                let Some(tex) = level.layers.get(&layer.name) else { continue };
                let (lw, lh) = (layer.size.w, layer.size.h);
                for [x, y] in backdrop_tiles(layer, cam, wh) {
                    sprites.push(Sprite {
                        tex: *tex,
                        src: [0, 0, lw, lh],
                        dst: [x, y, lw as f32, lh as f32],
                        mode: SpriteMode::Normal,
                    });
                }
                // The level's own animals that RIDE this plane. `plany=`
                // says which plane a placement cell belongs to, and the
                // engine runs each plane's art and then its objects —
                // so ZARIA.01's background snake and spider web, which
                // `ANI3.DES` places, draw with the mid plan and drift
                // at its 85/66 pace, not pinned to the world where they
                // read as props floating in the air (`plane_shift`).
                let shift = plane_shift(layer, cam);
                if layer.scroll != [100, 100] {
                    for (i, obj) in level.manifest.objects.iter().enumerate() {
                        if obj.plane != Some(z) || obj.raw || self.world.hidden_objects.contains(&i) {
                            continue;
                        }
                        let anim = &mut self.world.object_anims[i];
                        if let Some(spr) = plane_object_sprite(level, obj, anim, sim_dt, shift) {
                            sprites.push(spr);
                        }
                    }
                }
            }
        }
    }

    /// Every placement of the level, in the original's order
    /// (`draw_order`), each drawn through whatever body of this engine
    /// owns it (`level_build::Owner` answers who).
    pub(crate) fn placement_sprites(&mut self, sprites: &mut Vec<Sprite>, blink_off: bool, sim_dt: f32) {
        let Some(level) = &self.world.level else {
            return;
        };
        // Backdrop scenery first, interactive props/actors after
        // (see `draw_order`); within each group, manifest order.
        // Actors draw through their live Creature body; everything
        // else at the authored position.
        let order = draw_order(&level.manifest.objects);
        for &i in &order {
            if self.world.hidden_objects.contains(&i) {
                continue; // a collected authored object (fruit) is gone
            }
            let obj = &level.manifest.objects[i];
            // A picture the level authored inside an animal's own record
            // (the rhino's armour, `PICT,panc.seq` under `NOSOROG`) is
            // not a thing standing at the coordinates it names, and it is
            // not a coat worn by the body: it is what that animal leaves
            // at the place it is defeated, and it is drawn there and
            // nowhere else. See `attached_pictures`.
            if obj.attached_to.is_some() {
                if let Some(spr) = left_behind_sprite(level, obj, i, &self.world.left_behind) {
                    sprites.push(spr);
                }
                continue;
            }
            if !self.app.show_bg && is_decor(obj) {
                continue; // the test view: painted scenery out, as the layers are
            }
            // An object the level puts on one of its parallax planes
            // belongs with that plan and is drawn with it, above —
            // never pinned to the world at its raw coordinates.
            if rides_a_plane(&level.manifest.layers, obj).is_some() {
                continue;
            }
            // A waterfall whose head a boulder has taken stops being
            // drawn at all: the column, the flow and the splash of that
            // one authored set go together.
            if self.world.falls.iter().any(|f| f.has_member(i) && !f.flowing()) {
                continue;
            }
            // The column of a fall that still falls is one tall strip,
            // and what the level gives it is not frames but how far it
            // runs: its own rows slide down inside the same box and
            // start again at the top, which is water falling. The crest
            // over its head and the splash at its foot play their rows.
            if let Some(f) = self.world.falls.iter().find(|f| f.flowing() && f.is_column(i)) {
                sprites.extend(column_sprites(level, obj, f.column_scroll()));
                continue;
            }
            let anim = &mut self.world.object_anims[i];
            // A question-mark box in the middle of a pick is showing its
            // own `A_WAIT`, and that state has no picture of its own:
            // its one row is the pacing hold `0,100`, which on this
            // engine's rules keeps the last one drawn (`NO_ART_FRAME`).
            // So the box stands there holding still for the level's own
            // 350 ms — not wobbling its idle on, and not gone.
            if self.world.surprises.iter().any(|b| b.src_index == i && b.popping()) {
                if let Some(spr) = shown_state_sprite(level, obj, anim, 0.0, 0) {
                    sprites.push(spr);
                }
                continue;
            }
            if let Some(g) = self.world.gadgets.iter().find(|g| g.src_index == i) {
                let (frame, mirrored) = g.current_frame(obj);
                let state = g.state_index();
                if let Some(spr) = object_state_sprite(level, obj, state, frame, mirrored) {
                    sprites.push(spr);
                }
                continue;
            }
            // The lake draws its live state — the running strip and
            // the still pool are different sheets of the same box.
            if let Some(w) = self.world.water.as_mut().filter(|w| w.src_index == i) {
                let (frame, mirrored) = w.step_frame(obj, sim_dt);
                if let Some(spr) = object_state_sprite(level, obj, w.state_index(), frame, mirrored)
                {
                    sprites.push(spr);
                }
                continue;
            }
            // …and the boulders draw at their bodies, rolling.
            if let Some(b) = self.world.boulders.iter().find(|b| b.src_index == i) {
                let (frame, mirrored) = b.current_frame(obj);
                if let Some(spr) = actor_sprite(level, b.sheet(obj), frame, mirrored, b.x, b.foot_y) {
                    sprites.push(spr);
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
            let shown = self.world.crowns
                .iter()
                .find(|c| c.src_index == i)
                .map(|c| c.showing(obj))
                .or_else(|| {
                    self.world.balloons
                        .iter()
                        .find(|b| b.src_index == i)
                        .map(|b| b.showing(obj))
                });
            if let Some(state) = shown {
                if let Some(spr) = shown_state_sprite(level, obj, anim, sim_dt, state) {
                    sprites.push(spr);
                }
                continue;
            }
            let creature = match self.world.object_owners.get(i) == Some(&Owner::Actor) {
                true => self.world.creatures.binary_search_by_key(&i, |c| c.src_index).ok(),
                false => None,
            };
            if let Some(c) = creature.map(|k| &self.world.creatures[k]) {
                if blink_off && c.blinking() {
                    continue; // the animal's own answer to a blow that landed
                }
                let (anim_i, frame, mirrored) = c.current_frame(obj);
                if creatures::is_swimmer(obj) {
                    let sheet = &obj.anims[anim_i].sheet;
                    let ring = self.world.water_tracks
                        .get(sheet)
                        .and_then(|t| t.get(frame))
                        .copied()
                        .unwrap_or(0);
                    sprites.extend(swimmer_sprites(
                        level, ring, sheet, frame, mirrored, c.x, c.y,
                    ));
                    continue;
                }
                if let Some(spr) =
                    actor_sprite(level, &obj.anims[anim_i].sheet, frame, mirrored, c.x, c.y)
                {
                    sprites.push(spr);
                }
                continue;
            }
            let (frame, mirrored) = match anim.as_mut() {
                Some(a) => {
                    let anim = obj.anims.first().unwrap();
                    let entry = a.advance_entry(sim_dt).min(anim.timeline.len() - 1);
                    let (_, _, m) = anim.timeline[entry];
                    (anim.timeline[entry].0, m)
                }
                None => (obj.anims.first().map_or(0, |a| a.frame as usize), false),
            };
            if let Some(spr) = object_sprite(level, obj, frame, mirrored) {
                sprites.push(spr);
            }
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
        for t in &self.world.thrown {
            let obj = &level.manifest.objects[t.src_index()];
            let (anim, frame, mirrored) = t.frame_to_draw(obj);
            let (x, y) = t.pos();
            if let Some(spr) = actor_sprite(level, &obj.anims[anim].sheet, frame, mirrored, x, y) {
                sprites.push(spr);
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

    /// The figure himself — or the armor's lens — and the authored
    /// interface, then the picture of a spent life, which replaces
    /// everything above it.
    pub(crate) fn figure_and_interface(
        &mut self,
        sprites: &mut Vec<Sprite>,
        action: Action,
        frame_idx: usize,
        blink_off: bool,
    ) -> (Option<Lens>, bool) {
        let (Some(level), Some(lion), Some(cam)) = (&self.world.level, &mut self.world.lion, &self.world.cam)
        else {
            return (None, false);
        };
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
            && let Some(spr) = lion_sprite(
                level,
                lion,
                frame_idx,
                self.world.inventory.selected(),
                self.world.powers.lion_mode(),
            )
        {
            if self.world.powers.active(Effect::Invincibility) {
                armor_lens = Some(Lens {
                    mask: spr,
                    strength: ARMOR_BEND_PX,
                    band: ARMOR_BAND_PX,
                });
            } else {
                sprites.push(spr);
            }
        }

        // HUD: the authored interface — energy head + lives digits
        // bottom-left, the item slot bottom-right — every pixel and
        // position from this level's `belka.des` belt (see
        // `present::hud_sprites`).
        if action != Action::Death {
            sprites.extend(hud_sprites(
                &self.world.inventory,
                level,
                cam,
                lion.energy(),
                self.world.lives,
                self.app.launch.hud_scale,
            ));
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
            let (rows, row, elapsed) =
                self.world.death_timeline
                    .as_ref()
                    .map_or((&[] as &[(usize, u32)], 0, 0.0), |t| {
                        (
                            &t.timeline[..],
                            lion.animator().row().min(t.timeline.len().saturating_sub(1)),
                            lion.deflation_seconds() - deflation_way_in_seconds(&t.timeline[..]),
                        )
                    });
            *sprites = death_screen_sprites(
                level,
                self.app.black_tex,
                rows,
                row,
                elapsed,
                cam.view_w,
                cam.view_h,
            );
        }
        (armor_lens, death_cut)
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
pub(crate) fn backdrop_tiles(layer: &BakedLayer, cam: &FollowCam, wh: f32) -> Vec<[f32; 2]> {
    let lw = layer.size.w as f32;
    let (x0, y0) = backdrop_anchor(layer, cam, wh);
    let first = ((cam.left - x0) / lw).floor() as i64;
    let last = ((cam.left + cam.view_w - x0) / lw).floor() as i64;
    (first..=last)
        .map(|k| [x0 + k as f32 * lw, y0])
        .collect()
}

/// A layer's own top-left for this camera: the camera position scaled
/// by `1.0 - authored speed` on each axis, with the never-uncovers-the-
/// top rule on the vertical one.
pub(crate) fn backdrop_anchor(layer: &BakedLayer, cam: &FollowCam, wh: f32) -> (f32, f32) {
    let [sx, sy] = layer.scroll;
    let (px, py) = (sx as f32 / 100.0, sy as f32 / 100.0);
    (
        cam.left * (1.0 - px),
        (wh - layer.size.h as f32 + cam.top * (1.0 - py)).min(cam.top),
    )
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
/// This is the plane's drift only, without the bottom-alignment the
/// drawn plans get (`backdrop_anchor`): that keeps a short plan from
/// uncovering the sky and is this engine's choice; the object's
/// coordinates belong to the level's world, not to the plan image.
pub(crate) fn plane_shift(layer: &BakedLayer, cam: &FollowCam) -> (f32, f32) {
    let (px, py) = (
        layer.scroll[0] as f32 / 100.0,
        layer.scroll[1] as f32 / 100.0,
    );
    (cam.left * (1.0 - px), cam.top * (1.0 - py))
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
            if rope { "climb_r" } else { "climb" }
        }
        Action::LookUp => "look_up",
        Action::LookDown => "look_dn",
        // The wind-ups are not their own art: `A_KAMIEN_PR` is `seq=stone`
        // and `A_KILOF_PR` is `seq=use` — the real gesture's sheet, wound
        // up and back down — so which of the two to draw is decided by the
        // tool the state was started with.
        Action::Wind if matches!(held, Some(ItemKind::Pickaxe)) => "use",
        Action::Wind => "stone",
        Action::Pry => "stone",
        Action::Throw => "throw",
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
    let find = |name: &str| level.manifest.sheets.iter().find(|s| s.name == name);
    // A state whose rows name their own art draws the ROW he is on: that
    // row list IS its picture, and its `seq=` only says where it starts.
    if let Some(tl) = row_art_state(level, lion.action())
        && let Some((name, _)) = tl.row_art(lion.anim_row())
        && let Some(sheet) = find(name)
    {
        return Some(sheet);
    }
    let name = lion_sheet_name(lion.action(), lion.climbing_rope(), held);
    find(name).or_else(|| find("walk"))
}

/// The lion's body as the world meets it: the frame his state draws,
/// put where his position puts it, inset so a thrown-out arm or a
/// machete is not a shoulder. ENGINE READING: the original measures
/// shape boxes and never writes their numbers (its law is only "the
/// enemy's shape box against the player's" — reference PR-139); the
/// drawn frame is the only box the level actually states.
pub(crate) fn lion_body(
    level: &LevelAssets,
    lion: &Lion,
    held: Option<ItemKind>,
) -> Option<(f32, f32, f32, f32)> {
    let f = lion_sheet(level, lion, held)?.frames.first()?;
    let (left, top) = (lion.x - f.anchor.x as f32, lion.y - f.anchor.y as f32);
    Some((
        left + 8.0,
        top + 6.0,
        left + f.w as f32 - 8.0,
        top + f.h as f32 - 2.0,
    ))
}

