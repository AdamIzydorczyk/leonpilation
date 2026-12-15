//! Grown branches as ground: the surface its picture draws, the
//! touched branch that breaks off and grows back taking its ground
//! with it, the bare branch that holds long enough to walk off, and
//! the waiting branch asked to hang again.

use super::*;

/// The level's OWN ground, plus the three grown branches laid as the game
/// lays them — the terrain a player who has watered all three stands on.
fn zaria02_grown_terrain(level: &ll_format::manifest::Manifest) -> (Terrain, Vec<(usize, &PlacedObject)>) {
    let plants = zaria02_plants(level);
    let mut ground = zaria02_terrain(level);
    for (_, _, art) in &plants {
        ground.add_platforms(&[art.surface()]);
    }
    let laid = plants.iter().map(|(object_index, object, _)| (*object_index, *object)).collect();
    (ground, laid)
}

/// A GROWN PLANT'S PLATFORM IS THE BRANCH ITS PICTURE DRAWS, not the
/// `collide` line its record carries (2026-12-05, three reports at the same
/// level: "first branch is penetrable is imposible to walk on it from tree,
/// should be solid", "on second branch when lion walk from branch back to
/// tree it falls so it seem be partly penetrable", "same issue when lion
/// try walk back to tree from third branch on the top, its fall down").
/// The three plants at (1308,575), (1140,440) and (1138,275): read off the
/// sheets the renderer is handed, the record's line stands 18-25 px BELOW
/// the top edge of the arm the art draws, and for the first plant it runs
/// on the WRONG SIDE of its root at that — east over open air while the
/// drawn arm lies west, on top of the level's walkway. The drawn edge is
/// what meets the level's own ground: (1147,435) for the second plant and
/// (1145,269) for the third are exactly where their art's west end stands,
/// and the first plant's drawn arm comes down onto the walkway at 569.
/// So the surface is read from the picture, and the line the record wrote
/// stays the fallback for a plant with no picture to read (`plant_surface`,
/// `crate::plant_art` — the same reading `rope_art` set for the rope).
#[test]
fn a_grown_plants_surface_is_the_branch_its_picture_draws() {
    let level = zaria02();
    let authored = zaria02_terrain(&level);
    let props = Tunables::default();
    for (_i, object, art) in zaria02_plants(&level) {
        let surface = plant_surface(object, Some(&art));
        assert_ne!(
            surface, object.collision,
            "the plant at ({},{}) still lays the line its record wrote",
            object.pos.left, object.pos.top
        );
        let (from, to) = (surface.first().unwrap().left as f32, surface.last().unwrap().left as f32);
        // Every vertex of the surface is within the reach of the plant's own
        // art: it never reaches past the picture on either side.
        let (art_from, art_to) = (object.pos.left as f32 - 200.0, object.pos.left as f32 + 200.0);
        assert!(from >= art_from && to <= art_to, "the surface runs {from}..{to}, outside the art's reach");
        // Where the branch meets the level's ground, the two must be one
        // surface: the joint is at the level's line's END, and the record's
        // line put a 20 px step there (the reports' "partly penetrable").
        let west = surface[0];
        if let Some((_, level_y)) =
            authored.surface_below(west.left as f32 - 8.0, west.top as f32 - 40.0, west.top as f32 + 40.0)
        {
            assert!(
                (level_y - west.top as f32).abs() <= props.step_tol,
                "the branch at ({},{}) starts {} px from the level's ground under its west end — no foot crosses that",
                object.pos.left,
                object.pos.top,
                (level_y - west.top as f32).abs()
            );
        }
    }
    // The first plant specifically: its drawn arm lies WEST of the root its
    // record hangs its line east from, and it comes down onto the walkway
    // the level puts at (1294,569)-(1361,569) — the "tree" the report
    // walks from. Over that arm the record put NOTHING: the authored
    // terrain there is open air, which is what the report called
    // "penetrable".
    let (grown, _) = zaria02_grown_terrain(&level);
    let first =
        zaria02_plants(&level).into_iter().find(|(_, object, _)| object.pos.left == 1308).expect("the first plant");
    let surface = plant_surface(first.1, Some(&first.2));
    for across in [1_220.0, 1_250.0, 1_275.0] {
        let drawn = edge_at(&surface, across).expect("the drawn arm reaches this far");
        assert!(
            grown.surface_below(across, 400.0, 620.0).is_some_and(|(_, line)| (line - drawn).abs() <= props.step_tol),
            "at x={across} the branch its picture draws stands at {drawn:.0} and that is not the ground a body meets",
        );
        assert!(
            authored.surface_below(across, 400.0, 620.0).is_none(),
            "the level puts no ground at x={across}: this plant's own line runs east of its root, over open air",
        );
    }
    // And where the drawn arm reaches the walkway, the two are one surface:
    // a foot crosses the joint, it does not stop at it.
    let walkway = authored.surface_below(1_300.0, 540.0, 600.0).expect("the walkway at its own x").1;
    let branch = edge_at(&surface, 1_300.0).expect("the drawn branch reaches the walkway");
    assert!(
        (branch - walkway).abs() <= props.step_tol,
        "the drawn branch stands at {branch:.0} where the level's walkway stands at {walkway:.0}",
    );
}

/// THE SAME LAW AT THE OTHER PLANT THIS LEVEL GROWS. The `TREE` by the rhino
/// (2026-12-03, §the engine asks no machine by a key it never wrote) is a plant
/// like the branches, so the law is asked here too — and this pin says what
/// answering it does. `anipl2.des` writes `0,0;60,0;` for that placement, which
/// resolves to `(750,660)-(810,660)`: 100 px INSIDE the hill the level draws
/// under it, `(443,643)…(776,556)`. That was never ground to a body — the hill
/// takes him first — so the record's line was a surface buried in the ground,
/// the same "penetrable" nothing the 2026-12-05 branch reports refused.
///
/// What the picture draws is the crown: its top edge runs (694,554)…(811,565),
/// 4-23 px ABOVE that hill wherever the level has one, and east of the hill's
/// end at (776,556) the level has no surface at crown height at all — its
/// ground there is the lower slope at y≈677. So the crown is a real surface
/// where the record's line was nothing, and a small one: the rise from the
/// hill's line is 4-23 px — under the engine's 12 px step at the crown's west
/// end, over it over the rest, and his own jump carries it either way. No
/// accepted recipe and no golden anchor stands on this tree; what stays for the
/// window is whether the crown reads as the place to stand on it.
#[test]
fn the_rhinos_tree_lays_the_crown_its_picture_draws_and_its_line_as_fallback() {
    let level = zaria02();
    let tree =
        level.objects.iter().find(|object| object.kind == "TREE").expect("the level places the tree by the rhino");
    assert_eq!(
        tree.collision,
        vec![PointI32 { left: 750, top: 660 }, PointI32 { left: 810, top: 660 }],
        "the record's line lies inside the hill the level draws there"
    );
    let props = Tunables::default();
    let authored = zaria02_terrain(&level);

    // No art — a fixture, or a sheet this repository does not carry — and the
    // machine is still on its own record's line.
    assert_eq!(plant_surface(tree, None), tree.collision, "the fallback is the record's line");

    // With its own art, this plant draws a surface: the load would not say
    // otherwise, and neither does this.
    let art = plant_picture(&level, tree).expect("the tree's grown crown is measurable");
    let crown = plant_surface(tree, Some(&art));
    assert_ne!(crown, tree.collision, "the crown its picture draws is not the line it was written with");
    let (from, to) = (crown.first().unwrap().left, crown.last().unwrap().left);
    assert!(from < 750 && to > 810, "the drawn crown runs {from}..{to} — it does not reach past the tree's own art");

    // Over the hill the crown is the surface above the level's own line: never
    // below it (a crown measured into the hill would be dead ground again), and
    // never more than three steps floating over it (a crown measured higher is a
    // picture that stopped being this tree's).
    for across in [700.0, 720.0, 745.0] {
        let drawn = edge_at(&crown, across).expect("the drawn crown reaches this far");
        let hill = authored.surface_below(across, 400.0, 640.0).expect("the level's hill under its tree").1;
        assert!(
            drawn <= hill && hill - drawn <= 3.0 * props.step_tol,
            "at x={across} the picture draws {drawn:.0} against the level's {hill:.0}",
        );
    }
    // East of the hill's end the level puts nothing at crown height, and the
    // crown laid as the load lays it is the only ground there.
    let mut ground = zaria02_terrain(&level);
    ground.add_platforms(std::slice::from_ref(&crown));
    for across in [790.0, 805.0] {
        let drawn = edge_at(&crown, across).expect("the drawn crown reaches this far");
        assert!(
            authored.surface_below(across, 400.0, 640.0).is_none(),
            "the level's own ground at x={across} is not at crown height"
        );
        assert!(
            ground.surface_below(across, 400.0, 640.0).is_some_and(|(_, line)| (line - drawn).abs() <= props.step_tol),
            "at x={across} the crown its picture draws stands at {drawn:.0} and that is not the ground a body meets",
        );
    }
}

/// THE WALK THE THREE REPORTS ASK FOR: a lion on the level's ground, the
/// branch grown out of it, and the walk onto the branch and back. The
/// claims are the feet, not the query: he must never lose the surface, on
/// either side of the joint.
#[test]
fn walking_onto_a_grown_branch_and_back_never_lets_his_feet_go() {
    let level = zaria02();
    let (mut ground, _) = zaria02_grown_terrain(&level);
    let props = Tunables::default();
    let world_width = level.level.world_size.width as f32;
    // The three joints, from the ground the level puts BESIDE each: the two
    // `jbranchl` plants out of the hill and top path they grew out of
    // (their reports both read "when lion walk from branch back to tree it
    // falls"), and the first plant off its walkway — west, along the arm
    // its art draws, which is the arm the report called penetrable.
    for (start_x, target_x, back_to, from_y) in
        [(1_130.0, 1_190.0, 1_080.0, 400.0f32), (1_130.0, 1_190.0, 1_080.0, 230.0), (1_340.0, 1_240.0, 1_345.0, 500.0)]
    {
        let line = ground
            .surface_below(start_x, from_y, from_y + 120.0)
            .unwrap_or_else(|| panic!("the level puts no ground at ({start_x},{from_y}) — the fixture drifted"))
            .1;
        let mut lion = Lion::new(start_x, line - 2.0, props);
        for _ in 0..30 {
            lion.step(&StepInput::default(), &ground, world_width);
        }
        assert!(lion.grounded(), "he never settled on the level's ground at ({start_x},{line:.0})");
        let there = walk_along(&mut lion, &mut ground, world_width, if target_x > start_x { 1 } else { -1 }, target_x);
        assert!(there, "walking to {target_x} he lost his feet at ({:.0},{:.0})", lion.centre, lion.foot_line);
        let back = walk_along(&mut lion, &mut ground, world_width, if back_to > target_x { 1 } else { -1 }, back_to);
        assert!(back, "walking back to {back_to} he lost his feet at ({:.0},{:.0})", lion.centre, lion.foot_line);
    }
}

/// ZARIA.02's bare `BRANCH` — the one its parrots' hill ends on — read from
/// the bundle the game loads: (1532,279), the ground line `(1532,269)-
/// (1612,269)`, and the states `BRANCH.MOV` writes with the one state the
/// cook could not carry (`A_TO_GROW`, no `seq=` line) missing from the list.
fn zaria02_branch(level: &ll_format::manifest::Manifest) -> &PlacedObject {
    level.objects.iter().find(|object| object.kind == "BRANCH").expect("the level places the branch by its parrots")
}

/// The level's own hill line under its parrots, `(1412,318)…(1538,268)`, at
/// one x — the ground that must keep holding the lion while the branch
/// planted at its east end breaks off and regrows.
fn branch_hill(terrain: &Terrain, across: f32) -> bool {
    terrain.surface_below(across, 200.0, 320.0).is_some_and(|(_, line)| (line - 268.7).abs() <= 0.5)
}

/// Runs the engine's own order for a branch: `Gadget::step`, then the
/// cycle-driver with the body's answer the caller measured.
fn run_branch(
    object: &PlacedObject,
    gadget: &mut Gadget,
    terrain: &mut Terrain,
    props: &Tunables,
    ticks: u32,
    touching: bool,
) {
    for _ in 0..ticks {
        let was = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        branch_cycle(gadget, object, &was, touching, terrain, props);
    }
}

/// THE BRANCH BY THE PARROTS IS GROUND, AND A BODY STANDING ON IT BREAKS IT
/// OFF AFTER A WHILE — THEN THE RECORD GROWS IT BACK (2026-12-05, the user:
/// "near parrots is branch without leafs it should be solid and after while
/// of touching it should fall down with animation branch_branch.png"). Run on
/// the level's own record and its own line, on top of the level's own
/// ground: the ask, the hold the record could not carry (`time=10,30` —
/// `ll_format::mov` carries one `Option<u32>`, so the engine's
/// `branch_hold_ticks` stands in, cited on `tend_branch`), the ground going
/// with `A_BREAK` and coming back with its regrowth, and the hand-off to
/// `A_TO_GROW` — a state the cook has no sheet for — continued into `A_GROW`
/// because that is what `[A_TO_GROW]`'s own only line said. The level's hill
/// line, which ends 1 px from this branch's, holds the lion throughout: a
/// machine takes back its own ground, never the level's.
#[test]
fn touched_branch_breaks_off_and_grows_back_taking_its_ground_with_it() {
    let level = zaria02();
    let object = zaria02_branch(&level);
    let props = Tunables::default();
    assert!(is_gadget(object), "the rest state's `A_WAIT(1)=AC_START` is a wound machine");
    assert_eq!(
        object.collision,
        vec![PointI32 { left: 1532, top: 269 }, PointI32 { left: 1612, top: 269 }],
        "the ground is the line the record wrote, continued east from the hill's (1538,268)",
    );
    assert!(
        object.anims.iter().all(|anim| anim.state != "A_TO_GROW"),
        "the bundle carries no art for that state — the law's premise"
    );

    let mut terrain = zaria02_terrain(&level);
    terrain.add_platforms(std::slice::from_ref(&object.collision));
    let mut gadget = Gadget::from_placed(0, object, props).expect("the branch is built");
    assert!(gadget.held(), "`[A_IDLE] A_WAIT(1)=AC_START` — the rest state waits for a body");

    // Solid, as asked: standing on it, its line is the ground his feet meet.
    assert_eq!(terrain.surface_below(1_580.0, 200.0, 320.0).map(|(_, line)| line), Some(269.0));
    // The level's own hill, 1 px off this branch's west end: a different
    // segment, and the one that holds the lion there.
    assert!(branch_hill(&terrain, 1_536.0), "the level's hill line, not the branch, is the ground there");

    run_branch(object, &mut gadget, &mut terrain, &props, 1, true);
    assert_eq!(object.anims[gadget.state_index()].state, "A_WAIT", "the body's touch answers `AC_START`");
    run_branch(object, &mut gadget, &mut terrain, &props, 60, true);
    assert_eq!(
        object.anims[gadget.state_index()].state,
        "A_WAIT",
        "a touched branch holds: `time=10,30` asked for a while"
    );
    assert_eq!(
        terrain.surface_below(1_580.0, 200.0, 320.0).map(|(_, line)| line),
        Some(269.0),
        "still ground while it waits"
    );

    // A lion who keeps walking is off an 80 px branch at `run_speed` in 0.8 s
    // — 96 ticks. The hold is three of those crossings (300 ticks, 2.5 s), so
    // he may walk its length, stop, and aim the jump off its far end
    // (`gadgets::BRANCH_HOLD_TICKS`); the state's own one row of 100 adds six
    // more ticks (floored at `step`'s 0.05 s), so the break comes near 306.
    run_branch(object, &mut gadget, &mut terrain, &props, 200, true);
    assert_eq!(
        object.anims[gadget.state_index()].state,
        "A_WAIT",
        "it holds past the crossing of it: the while is the named property, not the branch's width"
    );
    run_branch(object, &mut gadget, &mut terrain, &props, 60, true);
    assert_eq!(
        object.anims[gadget.state_index()].state,
        "A_BREAK",
        "its `AC_TIME` break comes after the while of being touched"
    );
    assert!(terrain.surface_below(1_580.0, 200.0, 320.0).is_none(), "the branch's 80 px of ground fell with it");
    assert!(branch_hill(&terrain, 1_536.0), "the level's own hill is not displaced by the break");

    // `A_BREAK`'s six rows of 200 end `AC_BREAK_NEXT` → a state that is not
    // in the bundle. The chain's next link is the record's own.
    run_branch(object, &mut gadget, &mut terrain, &props, 40, true);
    assert_eq!(
        object.anims[gadget.state_index()].state,
        "A_GROW",
        "the dropped `A_TO_GROW` continues into the state its own line named"
    );
    run_branch(object, &mut gadget, &mut terrain, &props, 60, true);
    assert_eq!(object.anims[gadget.state_index()].state, "A_IDLE", "`[A_GROW] A_IDLE(1)=AC_BREAK_NEXT` brings it back");
    assert_eq!(
        terrain.surface_below(1_580.0, 200.0, 320.0).map(|(_, line)| line),
        Some(269.0),
        "and its ground is ground again"
    );
    // …and it does not break again under a body that never moved: one stand,
    // one fall, `Gadget::contact`'s edge.
    run_branch(object, &mut gadget, &mut terrain, &props, 200, true);
    assert_eq!(
        object.anims[gadget.state_index()].state,
        "A_IDLE",
        "the regrown branch waits for a body that left and came back"
    );
}

/// THE BARE BRANCH HOLDS LONG ENOUGH TO BE WALKED AND JUMPED OFF (2026-12-05,
/// at the same two parrots: "branch near 2 parrots should give more time
/// before fall, it should make achivable next tree close of berlo using
/// standard jump"). The while is measured as the level's own crossing, not as a
/// feeling: the branch is 80 px and `run_speed` is 100 px/s, and the jump off
/// its far end is his own — no plant, no spring, no help. He steps on at its
/// west end, walks the whole length, stops to aim, and jumps east. The branch is
/// still holding at the let-go, and the ground he comes down on is the level's
/// own: the branch the `BERLO` at (1920,190) hangs its coconuts over, the
/// polyline `(1718,215)…(1820,242)` written in its own ground record.
#[test]
fn the_bare_branch_holds_long_enough_to_walk_off_and_jump_to_the_berlo() {
    let level = zaria02();
    let object = zaria02_branch(&level);
    let props = Tunables::default();
    let world_width = level.level.world_size.width as f32;
    let mut terrain = zaria02_terrain(&level);
    terrain.add_platforms(std::slice::from_ref(&object.collision));
    let mut gadget = Gadget::from_placed(0, object, props).expect("the branch is built");

    let mut lion = Lion::new(1_536.0, 266.0, props);
    for _ in 0..30 {
        lion.step(&StepInput::default(), &terrain, world_width);
    }
    assert!(lion.grounded(), "he never settled on the hill at the branch's west end");

    // The whole length of it, with the machine stepped as the engine steps it:
    // a body on the branch the whole way.
    let touched = |lion: &Lion| lion.grounded() && lion.centre > 1_532.0 && lion.centre < 1_612.0;
    for _ in 0..200 {
        if lion.centre >= 1_606.0 {
            break;
        }
        lion.step(&StepInput { dir: 1, push: 1, ..StepInput::default() }, &terrain, world_width);
        let was = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        branch_cycle(&mut gadget, object, &was, touched(&lion), &mut terrain, &props);
    }
    assert!(lion.centre >= 1_606.0, "walking east he reached only x={:.0} — the far end stands at 1612", lion.centre);
    assert!(lion.grounded(), "walking its length he lost his feet at ({:.0},{:.0})", lion.centre, lion.foot_line);
    assert_eq!(
        object.anims[gadget.state_index()].state,
        "A_WAIT",
        "walking the branch's whole length already broke it — the hold must outlast the crossing of it"
    );

    // He stops on it and aims.
    for _ in 0..30 {
        lion.step(&StepInput::default(), &terrain, world_width);
        let was = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        branch_cycle(&mut gadget, object, &was, touched(&lion), &mut terrain, &props);
    }
    assert_eq!(object.anims[gadget.state_index()].state, "A_WAIT", "standing at its far end, still holding");
    assert_eq!(
        terrain.surface_below(1_606.0, 200.0, 320.0).map(|(_, line)| line),
        Some(269.0),
        "and still ground under him"
    );

    // The standard jump: his own `jump_velocity`, held, east.
    for step_index in 0..(2.5 / PHYS_DT) as u32 {
        let input = StepInput {
            dir: 1,
            push: 1,
            jump_pressed: step_index == 0,
            jump_held: step_index < (0.8 / PHYS_DT) as u32,
            ..StepInput::default()
        };
        lion.step(&input, &terrain, world_width);
        let was = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        branch_cycle(&mut gadget, object, &was, touched(&lion), &mut terrain, &props);
        if step_index > 30 && lion.grounded() {
            break;
        }
    }
    let berlo = berlo_branch(&level);
    assert!(
        feet_exactly_on(berlo, lion.centre, lion.foot_line),
        "from the bare branch's far end a standard jump left him at ({:.1},{:.1}) — not on the branch \
         the BERLO stands on, ({},{})..({},{})",
        lion.centre,
        lion.foot_line,
        berlo[0].left,
        berlo[0].top,
        berlo[1].left,
        berlo[1].top
    );
}

/// The ground the `BERLO` at (1920,190) hangs over: the level's own polyline
/// `(1718,215)…(1820,242)`, the branch under its coconuts.
fn berlo_branch(level: &ll_format::manifest::Manifest) -> &[ll_format::manifest::PointI32] {
    level
        .ground
        .polylines
        .iter()
        .find(|polyline| polyline.first().is_some_and(|first| first.left == 1_718 && first.top == 215))
        .expect("ZARIA.02 writes the branch under its BERLO from (1718,215)")
}

/// THE OTHER EDGE OF THE SAME ASK: a body that walks off a branch that has
/// not broken asks `AC_OFF`, and the branch hangs again — `[A_WAIT]` writes
/// both lines, and a level whose branch snapped off behind a lion who only
/// brushed it would be a record half-read.
#[test]
fn a_body_leaving_a_waiting_branch_asks_it_to_hang_again() {
    let level = zaria02();
    let object = zaria02_branch(&level);
    let props = Tunables::default();
    let mut terrain = zaria02_terrain(&level);
    terrain.add_platforms(std::slice::from_ref(&object.collision));
    let mut gadget = Gadget::from_placed(0, object, props).expect("the branch is built");
    run_branch(object, &mut gadget, &mut terrain, &props, 1, true);
    assert_eq!(object.anims[gadget.state_index()].state, "A_WAIT");
    run_branch(object, &mut gadget, &mut terrain, &props, 20, false);
    assert_eq!(object.anims[gadget.state_index()].state, "A_IDLE", "its `A_IDLE` answers `AC_OFF`");
    assert_eq!(
        terrain.surface_below(1_580.0, 200.0, 320.0).map(|(_, line)| line),
        Some(269.0),
        "the ground never went"
    );
    // And it is armed again: the next stand is a new ask.
    run_branch(object, &mut gadget, &mut terrain, &props, 1, true);
    assert_eq!(object.anims[gadget.state_index()].state, "A_WAIT", "the edge re-arms");
}
