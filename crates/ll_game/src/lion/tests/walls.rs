//! The level's walls and SOLID faces — what stops the walk at its
//! faces and what is never a wall (§Walls and SOLID in
//! docs/gameplay-mechanics.md).

use super::*;

#[test]
fn the_level_walls_stop_the_walk_at_their_faces_and_are_crossed_above() {
    use crate::terrain::Wall;
    // ZARIA.01's `zar.blk` through the engine's load path. The record
    // `1299,341,118` stands inside the third waterfall's column: the
    // bank shelf the level draws under it runs at y≈503..506, and the
    // head it pours from is its ground at y=313 — 28 px above the
    // wall's top. So the wall stops the walk along the bank and the
    // top of the fall is walked across.
    let mut ground =
        Terrain::from_polylines(&[vec![pt(1171, 506), pt(1305, 503)], vec![pt(1261, 313), pt(1338, 313)]], 700.0);
    ground.add_walls(&[Wall { face: 1299.0, top: 341.0, bottom: 459.0 }]);
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };

    let mut lion = Lion::new(1240.0, 504.0, Tunables::default());
    for _ in 0..200 {
        lion.step(&walk, &ground, 2240.0);
    }
    assert!(lion.centre <= 1299.0 - BODY_HALF + 0.01, "stopped at the wall's face, not through it: {}", lion.centre);

    // Above its top the wall is not in the way: the level's own route
    // along the heads of its falls. A third of a second of walking
    // right, and he is over the column and still on the head's rock.
    let mut lion = Lion::new(1270.0, 313.0, Tunables::default());
    for _ in 0..60 {
        lion.step(&walk, &ground, 2240.0);
    }
    assert!(lion.centre > 1299.0, "walked over it, on the head's rock: {}", lion.centre);
    assert!(lion.grounded(), "and still standing on it");
}

#[test]
fn the_arena_plate_is_walked_end_to_end_and_its_pictures_are_not_walls() {
    use crate::terrain::Wall;
    // RAN.01's arena, at the same records' numbers. `ran.blk` lays the
    // plate its own bird waits on at x=14 450…14 950, y=339, and writes
    // two more barrier records STANDING ON it — `14500,280,100` and
    // `14742,280,100`, each exactly a standing body's height — at the two
    // columns where the level's own first layer paints a low branching
    // bush. That is the sixteenth word, at the lion stopped against the
    // bush in the boss's arena: "bushes should be penetrable", and the
    // shape of the answer in the same words: "problem is only during boss
    // fight, bush blocking lion, mayby during fight disable solid
    // foregraund, and only limiting moving area" (2026-12-08). Built as
    // written, the 500 px of ground the level drew is three walks of 50,
    // 212 and 208 px and the lion set down between the two faces never
    // reaches the bird he is fighting. `Terrain::take_walls_inside_arenas`
    // is what leaves those two out and keeps the world's own faces — asked
    // with the PLATE's ends, as this test asks it. The load no longer asks
    // that way: it first reads those two faces as the arena's own ends
    // (`world::level_records::his_arena_bounds`) and asks with them, so
    // they stand and only a face strictly inside them goes
    // (`terrain::tests::an_arena_keeps_its_own_ends_and_lets_go_only_what_stands_inside_them`,
    // the forty-third word, 2026-12-09).
    let plate = vec![pt(14_450, 339), pt(14_950, 339)];
    let records = vec![
        Wall { face: -1.0, top: 0.0, bottom: 450.0 },
        Wall { face: 14_500.0, top: 280.0, bottom: 380.0 },
        Wall { face: 14_742.0, top: 280.0, bottom: 380.0 },
        Wall { face: 28_880.0, top: 0.0, bottom: 400.0 },
    ];
    let arena_plate = [(14_450.0, 14_950.0)];
    let mut built = Terrain::from_polylines(std::slice::from_ref(&plate), 400.0);
    built.add_walls(&records);
    let inside_his_arena = built.take_walls_inside_arenas(&arena_plate);
    assert_eq!(
        inside_his_arena.iter().map(|wall| wall.face).collect::<Vec<_>>(),
        vec![14_500.0, 14_742.0],
        "the two faces standing on the arena's own ground"
    );
    assert_eq!(built.wall_faces().collect::<Vec<_>>(), vec![-1.0, 28_880.0], "every other face stands as it did");
    let mut nowhere = Terrain::from_polylines(std::slice::from_ref(&plate), 400.0);
    nowhere.add_walls(&records);
    assert!(nowhere.take_walls_inside_arenas(&[]).is_empty(), "a level with no arena keeps every wall it wrote");
    assert_eq!(nowhere.wall_faces().collect::<Vec<_>>(), vec![-1.0, 14_500.0, 14_742.0, 28_880.0]);

    // The walk, on the ground the load now builds: the plate's own
    // beginning to past the bird's post, one walk, still on the level's
    // ground. `arena.begin` is where the ride sets him down
    // (`lib::the_plate_the_levels_bird_waits_on`) — the plate's west end
    // with a standing body's half.
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let mut lion = Lion::new(14_450.0 + BODY_HALF, 339.0, Tunables::default());
    // Asked to the bird's own post, x=14 800, and no further: past the
    // plate's east end the level's ground is simply gone, and the walk
    // this word is about is the ground the level drew.
    let mut asked = 0;
    while lion.centre < 14_800.0 && asked < 3_000 {
        lion.step(&walk, &built, 28_900.0);
        asked += 1;
    }
    assert!(lion.centre > 14_742.0 + BODY_HALF, "walked through where the bush stands: {}", lion.centre);
    assert!(lion.grounded(), "and still on the level's plate: {}", lion.foot_line);

    // The same walk against the records as written: stopped at the face,
    // which is what the word is about. CITED, NOT DROPPED — these two
    // rows are the level's, and what the arena keeps instead is the
    // plate's own two ends.
    let mut as_written = Terrain::from_polylines(&[plate], 400.0);
    as_written.add_walls(&records);
    let mut lion = Lion::new(14_532.0, 339.0, Tunables::default());
    for _ in 0..3_000 {
        lion.step(&walk, &as_written, 28_900.0);
    }
    assert!(
        (lion.centre - (14_742.0 - BODY_HALF)).abs() < 0.01,
        "the face the records write stopped him: {}",
        lion.centre
    );
}
