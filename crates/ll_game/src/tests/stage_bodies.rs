//! Placed bodies in the step: a seated stone's faces in the lion's
//! way, a balloon popped by its picture, the lake's cargo waiting
//! with its water, and a body never set down inside the level's own
//! face.

use super::*;

/// A stone that has come to rest is part of the rock, not only a
/// surface: `KAMIEN1.MOV` writes `SOLID` on `[A_STAND]` alone, and
/// the reference build's SOLID pushes a body out of its SIDES
/// (`ll_level.c::FUN_00053ae0`) as well as holding it up. The window
/// asked for exactly this — walking along the top of one stone, the
/// next one ahead has to BE there. So the pass that seats a boulder
/// has to put its faces into the same terrain the lion's move asks.
#[test]
fn seating_a_stone_puts_its_faces_in_the_lion_s_way() {
    use lion::{BODY_HALF, BODY_TOP};
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut boulders: Vec<Boulder> = manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| Boulder::is_boulder(object))
        .filter_map(|(object_index, object)| {
            let (width, height) = Boulder::standing_box(object, &manifest.sheets)?;
            Boulder::from_placed(object_index, object, (width, height), &terrain, world_height)
        })
        .collect();
    assert_eq!(boulders.len(), 3, "ZARIA.01 places three stones");

    // Walking into a WAITING stone is not stopped: `A_STOP` and `A_GO`
    // carry no SOLID word, so in the original neither is a body.
    let first = &boulders[0];
    assert!(first.side_walls(&manifest.objects[first.src_index]).is_none(), "a held stone presents no faces");
    assert_eq!(
        terrain.wall_ahead(
            first.centre - 80.0,
            first.centre - 50.0,
            BODY_HALF,
            first.foot_line - BODY_TOP,
            first.foot_line
        ),
        None,
        "and nothing in the level stops him there yet"
    );

    for boulder in boulders.iter_mut() {
        let object = &manifest.objects[boulder.src_index];
        assert!(boulder.release(object), "every stone names the switch its station answers");
    }
    // Worked loose and left to the machinery: the same pass that
    // makes its top ground adds its faces.
    let default_tunables = Tunables::default();
    let env = MachineryEnv { manifest: &manifest, world_height, column_speed: 0.0, props: &default_tunables };
    for _ in 0..(40.0 / PHYS_DT) as u32 {
        step_machinery(&mut boulders, &mut Vec::new(), &mut None, &mut terrain, &env);
    }
    for boulder in &boulders {
        let object = &manifest.objects[boulder.src_index];
        let faces =
            boulder.side_walls(object).unwrap_or_else(|| panic!("the route ends in its notch: x={}", boulder.centre));
        assert_eq!(faces.len(), 2, "both of its sides");
        assert!(
            faces.iter().all(|width| (width.bottom - boulder.foot_line).abs() < 0.01),
            "each face runs down to its feet"
        );
        // Walking at its side, on the ground it stands on, he is
        // stopped AT the face rather than walking through the rock.
        // Asked at that stone's OWN faces alone: the seated row leaves
        // gaps no lion-wide body stands clean in, and a body pressed
        // into the stone west of it is answered by that face first
        // (the push-hold of 2026-12-16) — the shared-terrain walk
        // below is where the whole row is asked together.
        let mut solo = Terrain::from_polylines(&[], world_height);
        solo.add_walls(&faces);
        let got = solo
            .wall_ahead(
                boulder.centre - 80.0,
                boulder.centre - 50.0,
                BODY_HALF,
                boulder.foot_line - BODY_TOP,
                boulder.foot_line,
            )
            .expect("the stone in front of him is in his way");
        let left = boulder.centre - boulder.width / 2.0;
        assert!((got - left).abs() < 0.01, "stopped at the face at {left:.0}, not {got:.0}");
        // Standing on its top he is not inside its own band: the face
        // starts AT the top, so he walks across and off the edge.
        let top = boulder.foot_line - boulder.height;
        assert_eq!(
            solo.wall_ahead(boulder.centre - 10.0, boulder.centre + 10.0, BODY_HALF, top - BODY_TOP, top),
            None,
            "the top of the stone he stands on is not a wall"
        );
    }

    // And the shared terrain is the one that answers the walk: at the
    // row's west end, where no seated neighbour stands, walking east
    // into the first stone is stopped at that first face.
    let westmost =
        boulders.iter().min_by(|this_stone, other| this_stone.centre.total_cmp(&other.centre)).expect("three stones");
    let first_left = westmost.centre - westmost.width / 2.0;
    let walked = terrain
        .wall_ahead(
            westmost.centre - 80.0,
            westmost.centre - 50.0,
            BODY_HALF,
            westmost.foot_line - BODY_TOP,
            westmost.foot_line,
        )
        .expect("the stone in front of him is in his way");
    assert!((walked - first_left).abs() < 0.01, "the shared terrain stops him at the row's first face");
}

/// The meet that pops a balloon is his box against the box of the
/// picture the level placed — the same test as the fruit, the
/// tools, the crown and the question-mark boxes, no smaller and no
/// larger. The reference build read ONE point of a balloon
/// (`pos` + 10,10); this engine asks the picture, and one of the
/// level's own placements is what that difference costs to play.
#[test]
fn a_balloon_is_popped_by_its_picture_and_not_by_a_point() {
    let manifest = zaria();
    let balloons = level_balloons(&manifest.objects);
    // The one east of the three rolling stones, at (1542,272).
    let east = balloons
        .iter()
        .find(|balloon| balloon.centre > 1500.0 && balloon.foot_line < 300.0)
        .expect("the one past the rolling stones");
    let picture = object_picture_box(&manifest, &manifest.objects[east.src_index]).expect("its picture");
    assert_eq!((picture.2 - picture.0, picture.3 - picture.1), (24.0, 49.0), "a box he can be inside, not a point");

    // The level's ground, read at its columns, says the authored
    // point is met by nothing: no surface of this level runs
    // within 60 px of it — the terrace is above it, the valley
    // floor 400 px below.
    let (probe_across, probe_line) = (east.centre + 10.0, east.foot_line + 10.0);
    let at_point = ground_at(&manifest, probe_across);
    assert!(
        at_point.iter().all(|surface_line| (surface_line - probe_line).abs() > 60.0),
        "nothing stands at the point: {at_point:?}"
    );
    // …and the surface the PICTURE hangs under ends one body's
    // height above its top: the ledge at (1402..1546, y≈231),
    // whose east end is 4 px inside the picture's own column.
    // Stepping off that ledge, he falls into the picture — that is
    // the meet the level placed, and the point asked past it.
    let ledge = ground_at(&manifest, picture.0 + 4.0)
        .into_iter()
        .filter(|surface_line| *surface_line < picture.1)
        .max_by(|from_point, to_point| from_point.total_cmp(to_point))
        .expect("the ledge it hangs under");
    assert!(picture.1 - ledge <= 41.0, "the drop off the ledge lands inside the picture: ledge {ledge}");
}

/// The balloons the level placed in its own water wait for the supply
/// to be cut — the same law, the same predicate, the same release as
/// the fish of its pool and the spider at the foot of its falls (the
/// user, 2026-11-30: "baloon below water should appears after water
/// dissapears same way like fishes and spider"). Two of this level's
/// six hang there: the near edge of the lake at (990,608) and the
/// column of its middle fall at (1270,460).
#[test]
fn the_balloons_under_the_lake_wait_for_the_supply_with_the_rest_of_its_water() {
    let manifest = zaria();
    // The lake and its falls, built the way `init` builds them.
    let water = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| Supply::is_water(object))
        .and_then(|(object_index, object)| {
            let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[0].sheet)?;
            let frame = sheet.frames.first()?;
            Supply::from_placed(object_index, object, (frame.width, frame.height))
        })
        .expect("the level places its own supply");
    let falls = level_falls(&manifest);
    assert_eq!(falls.len(), 3, "the level's three falls are its water's heads");
    let mut hidden = Vec::new();
    let (dry, wet) = split_in_the_water(
        level_balloons(&manifest.objects),
        |balloon: &Balloon| balloon.src_index,
        &manifest.objects,
        &water,
        &falls,
        &mut hidden,
    );
    let waiting: Vec<(i32, i32)> =
        wet.iter().map(|balloon| (balloon.centre as i32, balloon.foot_line as i32)).collect();
    assert_eq!(waiting, vec![(1270, 460), (990, 608)], "in the water, they wait");
    assert_eq!(dry.len(), 4, "the four that hang in the air hang there");
    assert_eq!(hidden.len(), waiting.len(), "and the object pipeline is told to stop drawing them");
    // The supply is cut: the water lets go of what it held, in the
    // level's own order, and their placements draw again.
    let mut balloons = dry;
    let mut waiting = wet;
    lake_answers_what_it_held(&mut Vec::new(), &mut Vec::new(), &mut balloons, &mut waiting, &mut hidden);
    assert_eq!(balloons.len(), 6, "all six are hanging again");
    assert!(waiting.is_empty(), "nothing is left waiting");
    assert!(hidden.is_empty(), "and nothing is left hidden");
    assert!(balloons.windows(2).all(|pair| pair[0].src_index < pair[1].src_index), "in the level's own order");
}

/// The set-down's place is a place the level's ground is free to stand a
/// body on — asked once, of every place the reading reaches for. Built
/// from RAN.01's own records: its `ran.blk` plate at x=14 450…14 950
/// y=339 and the two barrier rows standing on it, `14500,280,100` (the
/// volcano's face) and `14742,280,100` (the rock its bird sits on), and
/// the crown the level stood at x=14 520 (the forty-third word,
/// 2026-12-09: "also lion should be limited to that path on ground").
#[test]
fn a_body_is_never_set_down_inside_the_levels_own_face() {
    let point = |across: i32, line: i32| ll_format::manifest::PointI32 { left: across, top: line };
    let mut arena = Terrain::from_polylines(&[vec![point(14_450, 339), point(14_950, 339)]], 400.0);
    arena.add_walls(&[
        crate::terrain::Wall { face: 14_500.0, top: 280.0, bottom: 380.0 },
        crate::terrain::Wall { face: 14_742.0, top: 280.0, bottom: 380.0 },
    ]);
    let bird = 14_800.0;
    let free = |asked| a_place_the_ground_is_free_to_stand_at(&arena, asked, 339.0, bird);
    // The plate's own beginning: its west end with a body's half stands
    // inside the volcano's face, so the first free place is asked for —
    // x=14 532, which is that walk's west end as well.
    assert_eq!(free(14_482.0), 14_532.0, "the volcano's face with a body's half");
    // The crown's exact column, 20 px east of that same face: a standing
    // body reaches 32 px each side of its anchor, so the crown is met at
    // the first place its own face leaves free, 12 px along the ground.
    assert_eq!(free(14_520.0), 14_532.0, "the crown is met where the level's ground is free");
    // A place no face touches answers itself — the middle of the arena is
    // walkable ground, and the rule does not move a body that is clear.
    assert_eq!(free(14_600.0), 14_600.0, "free ground answers itself");
    // The rock's face stops a body the same way from the east side…
    assert_eq!(free(14_720.0), 14_774.0, "and the rock's face leaves the same place free");
    // …and the bird is the limit: asked never past him, a place by the
    // rock is left exactly where it was rather than set down past him.
    assert_eq!(
        a_place_the_ground_is_free_to_stand_at(&arena, 14_720.0, 339.0, 14_742.0),
        14_720.0,
        "never past the bird the arena belongs to"
    );
}
