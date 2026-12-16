//! A flock the level authored blows with: its draw walks the head.

use super::*;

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
        let sprites =
            hud_sprites(&inv, &level, &camera, &a_belt_reading(left, ENERGY_AT_START, 5), config::DEFAULT_HUD_SCALE);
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
                head.frames.iter().position(|frame| sprite.src == [frame.left, frame.top, frame.width, frame.height])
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
