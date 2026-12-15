//! The helper tier's picture laws: backdrop and decor drop out and
//! every interactable stays, the draw order keeps scenery behind and
//! the authored order intact, a mirrored frame's box sits on the
//! other side, and background animals ride the plane the level put
//! them on.

use super::*;

#[test]
fn a_mirrored_frame_s_box_sits_on_the_other_side_of_its_position() {
    // The `palma_palm` rest frame: 94x104 anchored at (-6,-12),
    // and the `palml` placement at (965,335) drawn flipped.
    let authored_point = ll_format::manifest::PointI32 { left: 965, top: 335 };
    let frame = ll_format::manifest::SpriteFrame {
        left: 0,
        top: 0,
        width: 94,
        height: 104,
        ink: None,
        anchor: ll_format::manifest::PointI32 { left: 47, top: 52 },
        source_anchor: ll_format::manifest::PointI32 { left: -6, top: -12 },
        water_line: None,
    };
    assert_eq!(frame_box(authored_point, &frame, false), (971.0, 347.0, 1065.0, 451.0));
    assert_eq!(frame_box(authored_point, &frame, true), (865.0, 347.0, 959.0, 451.0));
    // The authored crown line (885,380)-(947,380) for this
    // placement lies inside the MIRRORED box — physics that
    // ignored the flip missed the drawn palm by ~100 px, which
    // is why only the first, unmirrored palm ever reacted.
    let mirrored_box = frame_box(authored_point, &frame, true);
    assert!(mirrored_box.0 < 885.0 && 947.0 < mirrored_box.2);
}

/// A PALMA placement as the cook writes it — only the fields the
/// ordering rule reads matter; the rest are inert.
/// The test view (`--no-bg`, `B`) drops the painted scenery along
/// with the backdrop layers, and nothing that the lion can stand on,
/// take or use — including the backdrop art ZARIA.01 places as
/// objects (`pict_plan*`) and its leaf clusters (`pict_lisc0`).
#[test]
fn painted_scenery_drops_out_but_every_interactable_stays() {
    let placed = |kind: &str| ll_format::manifest::PlacedObject { kind: kind.into(), ..palm_at(0, [(0, 0), (1, 0)]) };
    for kind in ["PICT", "ANIBACK", "ANITAB"] {
        assert!(is_decor(&placed(kind)), "{kind} is painted scenery");
    }
    for kind in [
        "PALMA",  // the pond platforms, and the fruit hangs on them
        "KORONA", // a crown line: ground
        "WODA",   // the swimmers' lane
        "POCISK", "GRABOBJ", "KAMIEN", "GWIAZDKI", // a pickup's own sparkles
        "DRABINKA", "LINA", "KATAPULT", "LICHA", "RYBA", "PAJAK",
    ] {
        assert!(!is_decor(&placed(kind)), "{kind} belongs to the gameplay");
    }
}

/// ZARIA.01 says which of its planes its own animals ride:
/// `plany=T|TA|TALAB` over `tlo=plan3,plan2,plan1` and
/// `animacje=ani3.des,ani2.des,ani1.des`, which puts `ANI3.DES` —
/// the background snake at (1613,415) and the web at (1280,390) —
/// on layer 1, the mid plan, while everything the lion can meet
/// rides the world. The cook keeps that; the engine then draws a
/// plane's objects with the plane, at the level's own law:
/// `1613 - 0.85·camera`, which is what the reference build measures
/// for the snake — not at its raw coordinates, which left it
/// hanging in the air above the rhino.
#[test]
fn the_background_animals_ride_the_plane_the_level_put_them_on() {
    let manifest = zaria();
    for across in [1613, 1280] {
        let object = manifest
            .objects
            .iter()
            .find(|object| object.kind == "ANIBACK" && object.pos.left == across)
            .expect("ZARIA.01 places both background animals");
        assert_eq!(rides_a_plane(&manifest.layers, object), Some(1), "ANI3.DES = cell 0 = the mid plan");
    }
    for kind in ["NOSOROG", "SEP2", "KORONA", "PALMA", "BAL"] {
        let object = manifest.objects.iter().find(|object| object.kind == kind).expect("placed by the level");
        assert_eq!(rides_a_plane(&manifest.layers, object), None, "{kind} rides the world");
    }

    // The drift itself, on the mid plan's authored 85/66.
    let camera = FollowCam::new(1700.0, 640.0, 340.0, 250.0, 2240.0, 700.0, Tunables::default());
    let (shift_across, shift_down) = plane_shift(&manifest.layers[1], &camera);
    assert!((shift_across - camera.left * 0.15).abs() < 0.01, "the mid plan lags the camera by 15% sideways");
    assert!((shift_down - camera.top * 0.34).abs() < 0.01, "and by 34% up and down");
    // Composed: screen position = authored - 0.85·camera, the law
    // the reference build reads off the film for this one object.
    let screen_across = 1613.0 + shift_across - camera.left;
    assert!(
        (screen_across - (1613.0 - 0.85 * camera.left)).abs() < 0.01,
        "the snake stands where the level put it on its plane"
    );
    // The world plane adds nothing.
    assert_eq!(plane_shift(&manifest.layers[2], &camera), (0.0, 0.0));
}
/// The one pass that sorts placements (P0 characterization for the
/// classification pass P1 asks for): scenery kinds come FIRST, and
/// each group keeps the order the manifest writes — the overlap of
/// the level's art is a property of the data, not of the sort.
#[test]
fn the_draw_order_puts_scenery_behind_and_keeps_authored_order() {
    let manifest = zaria();
    let back = manifest.objects.iter().filter(|object| is_backdrop(object)).count();
    assert!(back > 0 && back < manifest.objects.len(), "the real bundle has scenery and actors both");
    let order = draw_order(&manifest.objects);
    let mut same = order.clone();
    same.sort();
    assert_eq!(same, (0..manifest.objects.len()).collect::<Vec<usize>>(), "one entry per placement");
    let flags: Vec<bool> = order.iter().map(|&index| is_backdrop(&manifest.objects[index])).collect();
    let cut = flags.iter().position(|is_back| !*is_back).expect("an interactive placement");
    assert!(
        flags[..cut].iter().all(|is_back| *is_back) && flags[cut..].iter().all(|is_back| !*is_back),
        "backdrops keep the front; none slips in behind the actors"
    );
    for pair in order.windows(2) {
        let (first, is_back) = (pair[0], pair[1]);
        if is_backdrop(&manifest.objects[first]) == is_backdrop(&manifest.objects[is_back]) {
            assert!(first < is_back, "inside a group the manifest's own order stands");
        }
    }
}
