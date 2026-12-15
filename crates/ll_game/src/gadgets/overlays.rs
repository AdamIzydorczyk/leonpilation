//! Debug wireframe and collision overlay sprite builders for ground polylines
//! and actor/gadget hitboxes.

use crate::assets::LevelAssets;
use ll_render::{Sprite, SpriteMode, TexId};

/// The ground drawn as SOLID lines: the rectangles to draw, in world
/// coordinates. A segment is walked along its longer axis, one 1px cell
/// per step — the renderer draws axis-aligned rectangles, so a slanted
/// segment otherwise becomes the box between its endpoints, and ZARIA.01's
/// ground is mostly gentle slopes (49 of its 61 segments are diagonal),
/// which is what turns into a wall of blocks. Axis-aligned runs stay one
/// rectangle each.
pub(crate) fn ground_line_rects(polylines: &[Vec<ll_format::manifest::PointI32>]) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    for polyline in polylines {
        for segment in polyline.windows(2) {
            let (from_across, from_line) = (segment[0].left as f32, segment[0].top as f32);
            let (to_across, to_line) = (segment[1].left as f32, segment[1].top as f32);
            let (run_across, run_down) = (to_across - from_across, to_line - from_line);
            if run_across == 0.0 || run_down == 0.0 {
                out.push([
                    from_across.min(to_across),
                    from_line.min(to_line),
                    run_across.abs().max(1.0),
                    run_down.abs().max(1.0),
                ]);
                continue;
            }
            let step_count = run_across.abs().max(run_down.abs()) as u32;
            for step_number in 0..=step_count {
                let fraction = step_number as f32 / step_count as f32;
                out.push([from_across + run_across * fraction, from_line + run_down * fraction, 1.0, 1.0]);
            }
        }
    }
    out
}

/// The solid ground lines as sprites over the debug pixel.
pub(crate) fn ground_line_sprites(polylines: &[Vec<ll_format::manifest::PointI32>], tex: TexId) -> Vec<Sprite> {
    ground_line_rects(polylines)
        .into_iter()
        .map(|dst| Sprite { tex, src: [0, 0, 1, 1], dst, mode: SpriteMode::Normal })
        .collect()
}

/// Draw 1px wireframe boxes around `(left, top, right, bottom)` rectangles
/// using the shared debug pixel texture (`--hitboxes`).
pub(crate) fn wireframe_box_sprites(boxes: &[(f32, f32, f32, f32)], tex: TexId) -> Vec<Sprite> {
    let mut sprites = Vec::with_capacity(boxes.len() * 4);
    for &(left, top, right, bottom) in boxes {
        let width = (right - left).max(1.0);
        let height = (bottom - top).max(1.0);
        let edges = [
            [left, top, width, 1.0],
            [left, (bottom - 1.0).max(top), width, 1.0],
            [left, top, 1.0, height],
            [(right - 1.0).max(left), top, 1.0, height],
        ];
        for dst in edges {
            sprites.push(Sprite { tex, src: [0, 0, 1, 1], dst, mode: SpriteMode::Normal });
        }
    }
    sprites
}

/// Collect wireframe debug boxes for the lion, living creatures, trigger/water
/// regions, and level walls/ceilings (`--hitboxes`).
pub(crate) fn hitbox_overlay_sprites(
    level: &LevelAssets,
    lion_box: Option<(f32, f32, f32, f32)>,
    creatures: &[crate::creatures::Creature],
    tex: TexId,
) -> Vec<Sprite> {
    let mut boxes = Vec::new();
    if let Some(body) = lion_box {
        boxes.push(body);
    }
    for creature in creatures {
        if creature.phase() != crate::creatures::Phase::Dying {
            boxes.push(creature.body_box());
        }
    }
    for region in &level.manifest.regions {
        let [x1, y1, x2, y2] = region.rect;
        boxes.push((x1.min(x2) as f32, y1.min(y2) as f32, x1.max(x2) as f32, y1.max(y2) as f32));
    }
    for wall in &level.manifest.walls {
        boxes.push((wall.left as f32, wall.top as f32, wall.left as f32 + 2.0, (wall.top + wall.length) as f32));
    }
    for ceiling in &level.manifest.ceilings {
        boxes.push((
            ceiling.left as f32,
            ceiling.top as f32,
            (ceiling.left + ceiling.width) as f32,
            ceiling.top as f32 + 2.0,
        ));
    }
    wireframe_box_sprites(&boxes, tex)
}
