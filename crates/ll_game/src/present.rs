//! The picture this engine paints: every sprite builder, in one place
//! (moved out of `main.rs` intact, REFACTOR-PLAN P1). The physics owns
//! where things ARE; this module owns what they LOOK like — the sheet
//! and frame an action or a state draws (`sheet_frame`, the lion's
//! mirroring law), how placed art is anchored to the world
//! (`picture_at`, `actor_sprite`, the swimmer split at its water
//! line), the level's authored interface (`hud_sprites`), and the
//! framing of a spent life (`death_screen_sprites`). Nothing here
//! changes a body's place; the builders only answer "draw it".

use std::collections::BTreeMap;

use ll_cook::manifest::PlacedObject;
use ll_render::{Sprite, SpriteMode, TexId};

use crate::assets::{self, LevelAssets};
use crate::creatures;
use crate::follow::FollowCam;
use crate::items::{Inventory, ItemKind};
use crate::lion;
use crate::lion::{Animator, ENERGY_AT_START, Facing, Lion};
use crate::lion_sheet;
use crate::mechanics;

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
/// the authored 320x200 one (see `HUD_HALF` in the body): at the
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
) -> Vec<Sprite> {
    const SCREEN_W: f32 = 320.0;
    const SCREEN_H: f32 = 200.0;
    // The belt is authored for the original's full 320-px screen, but
    // this game's view shows 320 world px at 6× zoom only — at the
    // playing zooms the belt at 1:1 with that screen fills a third of
    // the picture. The user, 2026-11-30: "hud is too big in current
    // resolution, should be scaled down" — so the screen the belt is
    // measured against is HALF the authored one: the panel and the
    // head keep their authored shape and proportions, at half their
    // authored share of the picture, the same at every window size
    // and zoom.
    const HUD_HALF: f32 = 0.5;
    let mut out = Vec::new();

    // Art px -> world px for the CURRENT view; positions are kept
    // at their authored distance from the bottom edge and the near
    // side (the view may show less than the full 200 rows).
    let s = cam.view_w / SCREEN_W * HUD_HALF;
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

/// Row-ms per second of this engine's time: the unit every row duration
/// in a cooked record is written in (`lion::ROW_MS_PER_S` × 1000).
pub(crate) const ROW_MS_IN_S: f32 = 1_000.0 * lion::ROW_MS_PER_S;

/// The seconds a cut spends before its deflated half begins: its own
/// rows, at the clock they are played at. The picture is framed by that
/// and not by a count of rows, because the list this cut plays is longer
/// than the state's own and a row number is not a clock.
pub(crate) fn way_in_seconds(rows: &[(usize, u32)]) -> f32 {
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
