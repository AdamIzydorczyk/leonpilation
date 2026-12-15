//! Sprite sheets: the frames of one object assembled, the rest pose
//! its manifest names, pose shifts and contact rows.

use crate::cook::{CookError, find_leaf_record, find_record, payload};
use crate::manifest::{self, ObjectAnim, PointI32, SizeU32, SpriteFrame, SpriteSheet};
use ll_format::seq;
use std::collections::{BTreeMap, BTreeSet};

use super::anim::BakeCtx;
use super::belt::ink_box;
use super::pixels::write_png;

/// Bake one `.SEQ` into a sheet PNG. `poses` collects, per baked frame,
/// the ink of that frame as offsets from its own anchor — the pose the
/// object draws there, which is what `contact_row` below compares. Only
/// the object sheets need it; the lion's pass and the layer pass pass an
/// empty map they never read.
// One `.SEQ` rendered into one strip PNG, one full source canvas per
// frame, because the anchor and mirror math has to stay exact
// (docs/engine-conventions.md, "Sprite anchors are subtracted, and two
// anchors are kept").
#[allow(clippy::too_many_lines)]
pub(super) fn bake_sheet(
    ctx: &BakeCtx<'_>,
    leaf: &str,
    stem: &str,
    sheet_name: &str,
    poses: &mut BTreeMap<String, Vec<(i32, i32)>>,
) -> Result<SpriteSheet, CookError> {
    let name = format!("{stem}.seq");
    // Leaf-scoped first (the original's join), flat scan only as fallback.
    let found = find_leaf_record(ctx.anim_cd, ctx.opts.level, leaf, &name)
        .map(|picture| (ctx.anim_cd, picture))
        .or_else(|_| find_leaf_record(ctx.anim_hd, ctx.opts.level, leaf, &name).map(|picture| (ctx.anim_hd, picture)))
        .or_else(|_| find_record(ctx.anim_cd, ctx.opts.level, &name).map(|picture| (ctx.anim_cd, picture)))
        .or_else(|_| find_record(ctx.anim_hd, ctx.opts.level, &name).map(|picture| (ctx.anim_hd, picture)))
        .map_err(|_| CookError::Format { what: name.clone(), message: "not found in either ANIMACJE tree".into() })?;
    let blob = seq::SeqBlob::parse(payload(found.0, &found.1)?)
        .map_err(|cause| CookError::Format { what: name, message: cause.to_string() })?;

    let frames = blob.frames();
    let mut canvas_width = 0usize;
    let mut height = 0usize;
    let mut rendered = Vec::with_capacity(frames.len());
    for frame in frames {
        let picture = blob
            .render(frame)
            .map_err(|cause| CookError::Format { what: format!("{stem}.seq"), message: cause.to_string() })?;
        canvas_width += picture.width;
        height = height.max(picture.height);
        rendered.push((picture, frame));
    }

    // A `.SEQ` whose every element declares no shape rows has no canvas
    // to draw on. The original holds such records — the `ANIBACK` cells
    // of the `dymy.des`/`wulkany.des` lists of RAN.01 and SADES.06 name
    // `EDGE####.SEQ` elements with no rows at all — and no canvas is no
    // art to draw: it is an art hole, and every caller already answers an
    // art hole by passing that state over. Writing a zero-height PNG for
    // it would only put a file nothing can decode into the bundle.
    //
    // NOT the same case as a frame that declares rows and paints none of
    // them (`LINA.SEQ` of ENA2, `FAKE.SEQ` of KADMAR2: every row is a
    // full-width gap). There the geometry — width, height, anchor — is
    // real, so the sheet bakes as a transparent canvas and the object
    // naming it stays in the level: dropping those would take climbable
    // ropes and light holders out of two levels to say what a
    // transparent picture already says.
    if canvas_width == 0 || height == 0 {
        return Err(CookError::Format {
            what: format!("{leaf}/{stem}.seq"),
            message: "no element declares a shape: no canvas to bake".into(),
        });
    }

    let mut rgba = vec![0u8; canvas_width * height * 4];
    let mut placed = Vec::with_capacity(rendered.len());
    let mut column_offset = 0usize;
    for (picture, frame) in &rendered {
        for row in 0..picture.height {
            for column in 0..picture.width {
                let pixel_index = row * picture.width + column;
                if picture.mask[pixel_index] == 0 {
                    continue;
                }
                let [red, green, blue] = ctx.palette[picture.indices[pixel_index] as usize];
                let dst = (row * canvas_width + column_offset + column) * 4;
                rgba[dst..dst + 4].copy_from_slice(&[red, green, blue, 255]);
            }
        }
        // The source anchor.left (the body origin, used for centring and
        // mirroring) is kept. The source anchor.top is a body-mid origin
        // (a constant ~31 in LEO data) while the art is packed to the
        // feet, so we normalize anchor.top to the foot line: the last row
        // from the bottom that holds opaque pixels, +1 — drawing with
        // the feet at the ground line then places the lion exactly on
        // the terrain.
        // A frame that declares no shape rows (`shape_rows <= 0`) renders
        // to nothing, and a sheet may hold one between frames that do
        // carry art (only a sheet whose EVERY element is like that has no
        // canvas — see the rule above). There is no foot line to find in
        // such a frame; the old reading subtracted from a zero height and
        // panicked on the first one, which is what stopped RAN.01 and
        // SADES.06 cooking at all.
        let foot_row = (0..picture.height)
            .rev()
            .find(|row| (0..picture.width).any(|column| picture.mask[row * picture.width + column] != 0))
            .unwrap_or(picture.height.saturating_sub(1));
        let anchor_across = frame.anchor.map_or(picture.width as i32 / 2, |anchor| anchor[0]);
        // Water-life frames: the bright-teal ring ellipse the art
        // paints at the pond surface (a palette signature: high G+B,
        // low R). Find it from the bottom up: the ring is the widest
        // teal band near the frame bottom; its top row is the water
        // line of that frame. Frames without a ring get None (the
        // game falls back to their foot line).
        let water_line = {
            let mut counts = vec![0u32; picture.height];
            for (row, tally) in counts.iter_mut().enumerate() {
                for column in 0..picture.width {
                    let pixel_index = row * picture.width + column;
                    if picture.mask[pixel_index] == 0 {
                        continue;
                    }
                    let [red, green, blue] = ctx.palette[picture.indices[pixel_index] as usize];
                    if green > 140 && blue > 140 && red < 80 {
                        *tally += 1;
                    }
                }
            }
            counts.iter().any(|&count| count >= 6).then(|| {
                let base = (0..picture.height).rev().find(|&row| counts[row] >= 3).unwrap_or(0);
                let mut top = base;
                while top > 0 && counts[top - 1] >= 1 {
                    top -= 1;
                }
                top as i32
            })
        };
        let mut pose = Vec::new();
        for row in 0..picture.height {
            for column in 0..picture.width {
                if picture.mask[row * picture.width + column] != 0 {
                    pose.push((column as i32 - anchor_across, row as i32 - foot_row as i32));
                }
            }
        }
        poses.insert(format!("{sheet_name}:{}", placed.len()), pose);
        placed.push(SpriteFrame {
            left: column_offset as u32,
            top: 0,
            width: picture.width as u32,
            height: picture.height as u32,
            ink: ink_box(&picture.mask, picture.width, picture.height),
            anchor: PointI32 { left: anchor_across, top: foot_row as i32 + 1 },
            source_anchor: frame
                .anchor
                .map_or(PointI32 { left: 0, top: 0 }, |anchor| PointI32 { left: anchor[0], top: anchor[1] }),
            water_line,
        });
        column_offset += picture.width;
    }

    // sheet_name (not stem) keys the PNG: the same stem exists in several
    // leaves (LICHA and SEP both own move.SEQ) and each needs its file.
    let rel = format!("sheets/{sheet_name}.png");
    write_png(&ctx.level_dir.join(&rel), canvas_width, height, &rgba)?;
    Ok(SpriteSheet {
        name: sheet_name.to_owned(),
        png: rel,
        size: SizeU32 { width: canvas_width as u32, height: height as u32 },
        frames: placed,
    })
}

/// The pose an actor stands in: the first real art frame of its standing
/// state. The same reading the engine uses for what to draw an object
/// that is doing nothing (`ll_game::creatures::rest_frame`): A_RUN when
/// the script has one, the first state otherwise, authored `0,duration`
/// pacing rows skipped.
pub(super) fn rest_pose_key(anims: &[ObjectAnim]) -> String {
    let Some(anim) = anims.iter().find(|anim| anim.state == "A_RUN").or_else(|| anims.first()) else {
        return String::new();
    };
    let frame = anim
        .timeline
        .iter()
        .find(|(frame, _, _)| *frame != manifest::NO_ART_FRAME)
        .map_or(anim.frame as usize, |(frame, _, _)| *frame);
    format!("{}:{}", anim.sheet, frame)
}

/// How far one pose sits from another: the share of the smaller of the two
/// that the two do not cover together. Zero is the same pose; one is an
/// arm's-length swing of the body; two would be no shared ink at all. This
/// is a pose comparison, not a picture comparison — the palette and the
/// sheet a frame came from do not enter it, so a state may be measured
/// against a rest pose baked from a different sheet.
pub(super) fn pose_shift(first: &[(i32, i32)], second: &[(i32, i32)]) -> f64 {
    if first.is_empty() || second.is_empty() {
        return 0.0;
    }
    let owned: BTreeSet<(i32, i32)> = first.iter().copied().collect();
    let shared = second.iter().filter(|pose| owned.contains(pose)).count();
    (first.len() + second.len() - 2 * shared) as f64 / first.len().min(second.len()) as f64
}

/// The row of an armed state's own window where its ART is OUT: the row a
/// blow belongs on. Every comparison is against the animal's standing pose,
/// so a walk cycle's own bob never reads as a swing. None if the state
/// arms no window, draws no art, or never moves its pose.
///
/// THE PICTURE SAYS IT TWO WAYS AND THE EARLIER WAY WINS (2026-12-05, at
/// ZARIA.02's snake: "check that snake attack is synced with animation and
/// demage is taken when animation is extended as far as possible during the
/// attack, same bahaviour like all mlee atackikng animals should have").
/// Each way names the row where ITS OWN measure peaks; the earlier of the
/// two is the row a blow belongs on, because any later row is a pose
/// already coming back. This only ever holds a blow back — the window the
/// record armed still bounds what is answered.
///
/// - ITS REACH — the ink the pose puts OUTSIDE the silhouette the animal
///   stands in, measured sideways from where it stands. This is the strike
///   itself: a snake's head, a bird's beak, a crocodile's jaw. Asked
///   alone, the old comparison answered the snake one row late: its head
///   stands out at x=−92 px on row 5 of its ten 400 ms attack rows and is
///   back at −72 on row 6, and the row named was 6 — the bite landed as
///   the head came IN.
/// - ITS CHANGE — how far the pose has moved from the pose it stands in
///   ([`pose_shift`]). This answers for a blow that IS the body arriving,
///   where nothing reaches outside the standing silhouette: the
///   rhinoceros's horn comes DOWN into the lion's legs, and the row a
///   person read off that animation on 2026-11-30 is what this finds.
///
/// Taking the earlier of the two leaves every row someone has checked in
/// play where it stands — the rhinoceros's 4 of nine, the bird's 5, the
/// crocodile's 7, the spider's 6 — and moves the ones where the picture
/// had already started coming back. That is a measurement, not a scale:
/// the game keeps reading one row, the same `contact:` field, and the
/// window stays the record's (`ATC_ON`…`ATC_OFF` bound what is measured,
/// and the row can only ever narrow it).
pub(super) fn contact_row(
    poses: &BTreeMap<String, Vec<(i32, i32)>>,
    rest: &[(i32, i32)],
    anim: &ObjectAnim,
) -> Option<usize> {
    let (from, to) = *anim.atc.first()?;
    if rest.is_empty() || anim.timeline.is_empty() {
        return None;
    }
    let to = to.min(anim.timeline.len() - 1);
    let standing: BTreeSet<(i32, i32)> = rest.iter().copied().collect();
    let stands_wide = rest.iter().map(|(across, _)| across.abs()).max()?;
    let mut reached: Option<(usize, i32)> = None;
    let mut changed: Option<(usize, f64)> = None;
    for row in from.min(to)..=to {
        let frame = anim.timeline[row].0;
        if frame == manifest::NO_ART_FRAME {
            continue;
        }
        let pose = poses.get(&format!("{}:{}", anim.sheet, frame))?;
        let out =
            pose.iter().filter(|pose| !standing.contains(pose)).map(|(across, _)| across.abs()).max().unwrap_or(0);
        if reached.is_none_or(|(_, best)| out > best) {
            reached = Some((row, out));
        }
        let shift = pose_shift(rest, pose);
        if changed.is_none_or(|(_, best)| shift > best) {
            changed = Some((row, shift));
        }
    }
    let reaching = reached.filter(|(_, out)| *out > stands_wide).map(|(row, _)| row);
    let moving = changed.filter(|(_, shift)| *shift > 0.0).map(|(row, _)| row);
    [reaching, moving].into_iter().flatten().min()
}
