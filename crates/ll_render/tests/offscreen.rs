//! Offscreen end-to-end test: upload → batch → render → read back.
//! Exercises the WGSL pipeline, ortho matrix, nearest sampling, alpha
//! blending, and the anchored placement / mirror math. Runs on any GPU
//! backend; skips cleanly when no adapter exists.

use ll_render::{Camera, Renderer, Sprite, SpriteMode};

const CANVAS_WIDTH: u32 = 64;
const CANVAS_HEIGHT: u32 = 32;

/// 4x4 checkerboard: top-left and bottom-right quarters opaque, others
/// transparent, so both blend and layout are observable.
fn checker() -> Vec<u8> {
    let mut pixels = vec![0u8; 4 * 4 * 4];
    for row in 0..4u32 {
        for col in 0..4u32 {
            let opaque = (col + row) % 2 == 0;
            let offset = ((row * 4 + col) as usize) * 4;
            if opaque {
                pixels[offset..offset + 4].copy_from_slice(&[255, 0, 255, 255]);
            }
        }
    }
    pixels
}

fn at(pixels: &[u8], across: u32, line: u32) -> [u8; 4] {
    let offset = ((line * CANVAS_WIDTH + across) as usize) * 4;
    [pixels[offset], pixels[offset + 1], pixels[offset + 2], pixels[offset + 3]]
}

/// A solid `width x height` picture of one colour.
fn solid_block(colour: [u8; 4], width: u32, height: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for chunk in pixels.chunks_mut(4) {
        chunk.copy_from_slice(&colour);
    }
    pixels
}

/// A 2x2 solid picture — the smallest batchable texture.
fn solid(colour: [u8; 4]) -> Vec<u8> {
    solid_block(colour, 2, 2)
}

#[test]
fn renders_anchored_and_mirrored_sprites() {
    let Ok(renderer_result) = pollster::block_on(Renderer::new()) else {
        eprintln!("skip: no GPU adapter");
        return;
    };
    let mut renderer = renderer_result;
    let target = renderer.create_render_target("test", CANVAS_WIDTH, CANVAS_HEIGHT);

    let tex = renderer.upload_rgba("checker", 4, 4, &checker());
    let full = [0u32, 0, 4, 4];

    // Unanchored: sprite drawn at world (10, 5) at 8x8 px (2x zoom).
    let plain = Sprite { tex, src: full, dst: [10.0, 5.0, 8.0, 8.0], mode: SpriteMode::Normal };
    // Anchored at its center, placed at (40, 20), mirrored.
    let mirrored = Sprite::anchored(tex, full, [2, 2], 40.0, 20.0, true);

    let camera = Camera::new(0.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32);
    renderer.draw(&target, &camera, &[plain, mirrored]);

    let rgba = renderer.read_rgba(&target).unwrap();

    // The 2x-scaled checker maps texture cell (x,y) to an 2x2 px block;
    // cell (0,0) is opaque → screen (10,5) must be magenta, (11,6) too,
    // and cell (1,0) transparent → screen (12,5) clear.
    assert_eq!(at(&rgba, 10, 5), [255, 0, 255, 255], "top-left cell");
    assert_eq!(at(&rgba, 11, 6), [255, 0, 255, 255], "inside same cell");
    assert_eq!(at(&rgba, 12, 5), [0, 0, 0, 0], "transparent cell stays clear");
    assert_eq!(at(&rgba, 9, 5), [0, 0, 0, 0], "outside the sprite stays clear");

    // Mirrored sprite: anchor (2,2) placed at (40,20). With a negative
    // width the quad spans [38,42] and texture columns run backwards:
    // src col 0 lands at screen x=41 (right of the anchor), col 3 at 38.
    // Screen rows: dy = 20-2 = 18, so row 18 = src row 0.
    assert_eq!(at(&rgba, 41, 18), [255, 0, 255, 255], "src col 0 mirrored to the right edge");
    assert_eq!(at(&rgba, 40, 18), [0, 0, 0, 0], "anchor stays exactly at x=40");
    assert_eq!(at(&rgba, 39, 18), [255, 0, 255, 255]);
    assert_eq!(at(&rgba, 38, 18), [0, 0, 0, 0], "src col 3 mirrored to the left edge");

    // Camera scroll: moving the camera right by 10 shifts world content
    // left on screen.
    renderer.draw(&target, &Camera::new(10.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32), &[plain]);
    let rgba = renderer.read_rgba(&target).unwrap();
    assert_eq!(at(&rgba, 0, 5), [255, 0, 255, 255], "world (10,5) now at screen (0,5)");
    // Texel 0 spans world [10,12) at 2x → screen [0,2); texel 1 is the
    // transparent one, starting at screen x=2.
    assert_eq!(at(&rgba, 1, 5), [255, 0, 255, 255], "texel 0 still under screen x=1");
    assert_eq!(at(&rgba, 2, 5), [0, 0, 0, 0], "transparent texel 1 starts at x=2");
}

#[test]
fn outline_mode_keeps_the_edge_and_drops_the_inside() {
    let Ok(renderer_result) = pollster::block_on(Renderer::new()) else {
        eprintln!("skip: no GPU adapter");
        return;
    };
    let mut renderer = renderer_result;
    let target = renderer.create_render_target("outline", CANVAS_WIDTH, CANVAS_HEIGHT);
    // One solid block of art, and inside it an 8x8 square drawn as a
    // frame's source rect: the texel just past its right edge is OPAQUE
    // art of the same sheet, so a naive neighbour probe would see a
    // neighbouring frame and call the edge an interior.
    let block = renderer.upload_rgba("block", 16, 16, &solid_block([255, 0, 255, 255], 16, 16));
    let frame = [4u32, 4, 8, 8];
    let at_frame = Sprite { tex: block, src: frame, dst: [0.0, 0.0, 8.0, 8.0], mode: SpriteMode::Normal };
    renderer.draw(&target, &Camera::new(0.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32), &[at_frame]);
    let rgba = renderer.read_rgba(&target).unwrap();
    // The frame's texels 4..12 land on pixels 0..8.
    assert_eq!(at(&rgba, 0, 0), [255, 0, 255, 255], "normal mode paints the whole frame");
    assert_eq!(at(&rgba, 1, 1), [255, 0, 255, 255], "including its inside");

    let outline = Sprite { mode: SpriteMode::Outline, ..at_frame };
    renderer.draw(&target, &Camera::new(0.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32), &[outline]);
    let rgba = renderer.read_rgba(&target).unwrap();
    assert_eq!(at(&rgba, 0, 0), [255, 0, 255, 255], "top-left corner of the shape");
    assert_eq!(at(&rgba, 0, 6), [255, 0, 255, 255], "its left edge");
    assert_eq!(
        at(&rgba, 7, 6),
        [255, 0, 255, 255],
        "its right edge, though the next texel of that sheet is opaque art"
    );
    assert_eq!(at(&rgba, 3, 0), [255, 0, 255, 255], "and its top edge");
    assert_eq!(at(&rgba, 3, 7), [255, 0, 255, 255], "and its bottom edge");
    assert_eq!(at(&rgba, 2, 2), [0, 0, 0, 0], "the inside of the shape is gone");
    assert_eq!(at(&rgba, 4, 4), [0, 0, 0, 0], "every inside pixel, not just the middle");

    // A body with transparent space around it: its own outline stands
    // where the body ends, and nothing appears out in the space.
    let mut body = vec![0u8; 8 * 8 * 4];
    for row in 1..7u32 {
        for col in 1..7u32 {
            let offset = ((row * 8 + col) as usize) * 4;
            body[offset..offset + 4].copy_from_slice(&[0, 255, 0, 255]);
        }
    }
    let blob = renderer.upload_rgba("blob", 8, 8, &body);
    let blob = Sprite { tex: blob, src: [0, 0, 8, 8], dst: [32.0, 0.0, 8.0, 8.0], mode: SpriteMode::Outline };
    renderer.draw(&target, &Camera::new(0.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32), &[blob]);
    let rgba = renderer.read_rgba(&target).unwrap();
    assert_eq!(at(&rgba, 33, 4), [0, 255, 0, 255], "the body's own edge pixel");
    assert_eq!(at(&rgba, 34, 4), [0, 0, 0, 0], "its inside is not drawn");
    assert_eq!(at(&rgba, 32, 4), [0, 0, 0, 0], "and the transparent space stays empty");
}

#[test]
fn batches_multiple_textures_without_artifacts() {
    let Ok(renderer_result) = pollster::block_on(Renderer::new()) else {
        eprintln!("skip: no GPU adapter");
        return;
    };
    let mut renderer = renderer_result;
    let target = renderer.create_render_target("test2", CANVAS_WIDTH, CANVAS_HEIGHT);
    let red = renderer.upload_rgba("red", 2, 2, &solid([255, 0, 0, 255]));
    let blue = renderer.upload_rgba("blue", 2, 2, &solid([0, 0, 255, 255]));

    let sprites = [
        Sprite { tex: red, src: [0, 0, 2, 2], dst: [0.0, 0.0, 16.0, 16.0], mode: SpriteMode::Normal },
        Sprite { tex: blue, src: [0, 0, 2, 2], dst: [4.0, 4.0, 16.0, 16.0], mode: SpriteMode::Normal }, // drawn over red
        Sprite { tex: red, src: [0, 0, 2, 2], dst: [48.0, 0.0, 16.0, 16.0], mode: SpriteMode::Normal }, // same tex again
    ];
    renderer.draw(&target, &Camera::new(0.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32), &sprites);
    let rgba = renderer.read_rgba(&target).unwrap();
    assert_eq!(at(&rgba, 1, 1), [255, 0, 0, 255], "red under the overlap");
    assert_eq!(at(&rgba, 8, 8), [0, 0, 255, 255], "blue on top (draw order kept)");
    assert_eq!(at(&rgba, 50, 1), [255, 0, 0, 255], "second red batch intact");
}

/// A whole-world picture is the SAME picture in tiles (the law:
/// docs/rendering-and-camera.md §A whole-world picture is ONE image,
/// whatever the card). The `--shot` path draws any level wider than a
/// device's 2D-texture ceiling as tiles inside it and stitches the
/// pieces; this pins the identity that makes that sound — the stitch
/// and the one pass compared byte for byte. The 40×20 "ceiling" is
/// far under any real card's, so this exercises the seams: sprites
/// crossing a column boundary, a row boundary, both, and one wholly
/// inside a later tile.
#[test]
fn a_tiled_picture_is_the_same_picture() {
    let Ok(renderer_result) = pollster::block_on(Renderer::new()) else {
        eprintln!("skip: no GPU adapter");
        return;
    };
    let mut renderer = renderer_result;
    let checker_tex = renderer.upload_rgba("checker", 4, 4, &checker());
    let solid_tex = renderer.upload_rgba("solid", 2, 2, &solid([0, 255, 0, 255]));
    let full = [0u32, 0, 4, 4];
    let sprites = [
        Sprite { tex: solid_tex, src: [0, 0, 2, 2], dst: [0.0, 0.0, 64.0, 32.0], mode: SpriteMode::Normal },
        Sprite { tex: checker_tex, src: full, dst: [38.0, 5.0, 8.0, 8.0], mode: SpriteMode::Normal }, // column seam at 40
        Sprite { tex: checker_tex, src: full, dst: [12.0, 18.0, 8.0, 8.0], mode: SpriteMode::Normal }, // row seam at 20
        Sprite { tex: checker_tex, src: full, dst: [37.0, 17.0, 6.0, 6.0], mode: SpriteMode::Normal }, // both seams
        Sprite { tex: checker_tex, src: full, dst: [50.0, 24.0, 8.0, 8.0], mode: SpriteMode::Normal }, // wholly in a later tile
    ];

    // The one pass, whole.
    let whole = renderer.create_render_target("whole", CANVAS_WIDTH, CANVAS_HEIGHT);
    renderer.draw(&whole, &Camera::new(0.0, 0.0, CANVAS_WIDTH as f32, CANVAS_HEIGHT as f32), &sprites);
    let single = renderer.read_rgba(&whole).unwrap();

    // The same sprites, as tiles, stitched — the exact loop `--shot` runs.
    let (ceiling_w, ceiling_h) = (40u32, 20u32);
    let mut stitched = vec![0u8; (CANVAS_WIDTH * CANVAS_HEIGHT * 4) as usize];
    for tile_top in (0..CANVAS_HEIGHT).step_by(ceiling_h as usize) {
        for tile_left in (0..CANVAS_WIDTH).step_by(ceiling_w as usize) {
            let wide = (CANVAS_WIDTH - tile_left).min(ceiling_w);
            let high = (CANVAS_HEIGHT - tile_top).min(ceiling_h);
            let target = renderer.create_render_target("tile", wide, high);
            let camera = Camera::new(tile_left as f32, tile_top as f32, wide as f32, high as f32);
            renderer.draw(&target, &camera, &sprites);
            let tile = renderer.read_rgba(&target).unwrap();
            for line in 0..high {
                let from = line as usize * wide as usize * 4;
                let into = ((tile_top + line) as usize * CANVAS_WIDTH as usize + tile_left as usize) * 4;
                stitched[into..into + wide as usize * 4].copy_from_slice(&tile[from..from + wide as usize * 4]);
            }
        }
    }
    assert_eq!(stitched, single, "the stitch IS the one pass: seams, overlaps and blend order byte for byte");
}
