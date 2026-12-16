//! The level's plans: a hung cloud wall plays the rows its own
//! record writes, each plan drifts at its authored percent, backdrops
//! always cover the view, a plan taller than its world keeps its
//! floor, only a plan over the speed word is the front plane, and
//! the placements and set pieces hung on a drifting plan ride it.

use super::*;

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

fn plan(layer_width: u32, layer_height: u32, scroll: [u32; 2]) -> BakedLayer {
    BakedLayer {
        name: "plan".into(),
        depth: 0,
        png: String::new(),
        size: ll_format::manifest::SizeU32 { width: layer_width, height: layer_height },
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
    let (world_width, world_height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    assert_eq!((world_width, world_height), (7_500.0, 574.0), "the world this level's own records state");
    let near = manifest.layers.iter().find(|layer| layer.name == "plan1a").expect("the near plan the level draws");
    assert_eq!(
        (near.size.width, near.size.height, near.scroll),
        (6_720, 700, [130, 130]),
        "the plan this law is about, at its records"
    );
    let far = manifest.layers.iter().find(|layer| layer.name == "plan3").expect("the far plan the level draws");
    assert!((far.size.height as f32) < world_height, "and that plan has room to drift, so this rule must not touch it");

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
            "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "GLAZ", "KOTWICA",
            "KOTWICA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLAS", "KROPLAS",
            "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "OLEJ", "PLANT", "PLANT", "PLANT", "PLANT", "SKALA",
            "SKALA_A"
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
            assert!(at_wall < at_mark, "and the wall the mark is drawn on comes before it: {at_wall} then {at_mark}");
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
