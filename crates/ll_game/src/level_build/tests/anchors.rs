//! The chain-hung anchor: the part of its picture that is the
//! metal stands at the end away from its chain, at the metal's own size.

use super::*;

/// THE CHAIN-HUNG ANCHORS: what part of their picture a body is asked
/// against (the owner named the element on 2026-12-13, and on 2026-12-16
/// reported that these two reach too far — the report that set the box to the
/// metal's own size). Read off ENA.03's shipped bundle, the only level that
/// hangs any: the box is the metal at the end of the picture away from the
/// ring the picture is drawn by, at the metal's measured size, at every row of
/// the swing the level wrote — and the ring, which is where the chain hangs
/// from, is never inside one.
#[test]
fn the_anchors_part_of_the_picture_is_the_metal_at_the_end_away_from_its_chain() {
    let manifest = ena_03();
    let anchors = the_chain_hung_anchors(&manifest);
    assert_eq!(anchors.len(), 2, "the two `KOTWICA` placements, and no other kind");
    let ring_inside = |box_: (f32, f32, f32, f32), ring: (f32, f32)| {
        ring.0 >= box_.0 && ring.0 <= box_.2 && ring.1 >= box_.1 && ring.1 <= box_.3
    };
    for anchor in &anchors {
        let object = &manifest.objects[anchor.object];
        let ring = (object.pos.left as f32, object.pos.top as f32);
        let rows = object.anims[0].timeline.len();
        assert!(rows > 30, "the swing is the level's own state, not a still picture");
        for row in 0..rows {
            let asked = Anchor { row, ..anchor.clone() };
            let metal =
                asked.the_anchors_part_of_the_picture(object, &manifest).expect("every row of the swing draws ink");
            let picture = crate::placed_picture_box(&manifest, object, 0, object.anims[0].timeline[row].0)
                .expect("the row's own picture, placed as the draw places it");
            assert!(
                metal.0 >= picture.0 && metal.1 >= picture.1 && metal.2 <= picture.2 && metal.3 <= picture.3,
                "row {row}'s metal box is not inside the picture that row draws"
            );
            assert!(
                (metal.2 - metal.0) * (metal.3 - metal.1) < (picture.2 - picture.0) * (picture.3 - picture.1),
                "row {row} prices the whole picture, chain and all"
            );
            assert!(!ring_inside(metal, ring), "row {row} prices the ring the chain hangs at");
            // THE BOX IS THE METAL, NEVER THE CELL. Measured off the frames of
            // both swings (2026-12-16): the anchor's own body — what a 9×9 block
            // of its ink fits inside — spans at most 61 px on a side across the
            // 36 rows of the swing, so no row may ask a body in a wider box than
            // `ANCHOR_METAL_SIDE_PX`, whatever the canvas of that row's cell is.
            let (across, down) = (metal.2 - metal.0, metal.3 - metal.1);
            assert!(
                across <= ANCHOR_METAL_SIDE_PX && down <= ANCHOR_METAL_SIDE_PX,
                "row {row} asks its blow in a {across:.0}×{down:.0} box, wider than the metal's {}",
                ANCHOR_METAL_SIDE_PX
            );
        }
    }
    // The exact numbers, measured on the shipped frames. The (1580,50)
    // anchor's first frame is a 254×111 cell drawn by its (253,4) ring, and the
    // metal its ink draws there is a 58×52 body at the end away from that ring
    // (`kotwica_0001` frame 0, pixels of the baked sheet, 2026-12-16) — so the
    // ask is the 60×60 stood at that corner, not the 111×111 the cell's narrow
    // side used to answer. The (1400,50) one is a 180×57 cell drawn by its
    // (178,24) ring and is no taller than the metal, so its 57×57 stands as it
    // did.
    let at = |post: (i32, i32)| {
        anchors
            .iter()
            .find(|anchor| {
                let pos = manifest.objects[anchor.object].pos;
                (pos.left, pos.top) == post
            })
            .expect("the level hangs an anchor there")
    };
    let high = at((1580, 50));
    assert_eq!(
        high.the_anchors_part_of_the_picture(&manifest.objects[high.object], &manifest),
        Some((1327.0, 97.0, 1387.0, 157.0)),
        "the metal of the first swing, at its opening row"
    );
    let low = at((1400, 50));
    assert_eq!(
        low.the_anchors_part_of_the_picture(&manifest.objects[low.object], &manifest),
        Some((1222.0, 26.0, 1279.0, 83.0)),
        "the metal of the second swing, at its opening row"
    );
    // And the box belongs to the row: the first anchor's sixth row is a
    // 128×247 cell hung from its (123,1) ring, so its metal has moved to the
    // bottom of the picture — at the metal's own size, where its ink stands
    // (frame 5's body measures 50×61 at that row) — a box that stood still
    // through the swing would price the air where the metal is not.
    let swung = Anchor { row: 5, ..high.clone() };
    let moved = swung.the_anchors_part_of_the_picture(&manifest.objects[high.object], &manifest).expect("its metal");
    assert_eq!(moved, (1457.0, 236.0, 1517.0, 296.0), "the metal of the sixth row, at its own size");
    assert!(moved.3 > 250.0, "row 5 hangs the metal below where row 0 stood it: {moved:?}");
}

/// ENA.03, the open-water level: the one bundle that hangs its anchors.
fn ena_03() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}
