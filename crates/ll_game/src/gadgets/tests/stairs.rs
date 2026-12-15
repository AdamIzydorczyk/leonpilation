//! The branch stairs the level writes: a grown branch under the
//! level's ground standing as ground, the free arm of a branch that
//! throws, and the chain that stairs one branch at a time.

use super::*;

/// The level's own walkway over the first `JBRANCH`: the one ground
/// record drawn from (1294,569) to (1361,569).
fn walkway_ground(level: &ll_format::manifest::Manifest) -> &[ll_format::manifest::PointI32] {
    level
        .ground
        .polylines
        .iter()
        .find(|polyline| polyline.first().is_some_and(|first| first.left == 1294))
        .expect("ZARIA.02 draws its walkway from (1294,569)")
}

/// THE GROUND A PLAYER GREW IS THE GROUND AT THAT PLACE (2026-12-05,
/// the user: "only second branch is solid after grown and keep lion",
/// "third and first branch not react propertly on jump, it should throw
/// up when lion staying on them nad press jump"). ZARIA.02 stands its
/// first `JBRANCH` at (1308,575) with its laid shape — `(1308,575)
/// (1353,574) (1413,605)` — 6 px BELOW the can's walkway, the level's
/// own ground `(1294,569)-(1361,569)`; and its third at (1138,275)
/// with `(1138,291)…(1200,273)` under the top path `(859,283)…
/// (1145,269)` the rope chain lands a lion on — in the 7 px they
/// overlap the plant's line stands 19 px below the path's, and past
/// x=1145, where the path's own record stops, only the plant's line
/// continues. Asked as authored-only, a body walks the level's line
/// over the first plant and steps off the second's edge into nothing:
/// they hold nothing and spring nothing, and the level leaves exactly
/// one of its three — the second, over open air — usable. So
/// `Terrain::support` lets a surface laid during play claim the place
/// it stands in, within one step (`lion::STEP_TOL`);
/// `Terrain::surface_below` is untouched, so a falling body still
/// meets the level's own surface first and the plant's throw stays the
/// `A_JUMP` ask, not a hidden floor under the level's art.
///
/// Measured here on the level's OWN records: at x=1330, 6 px below the
/// walkway, the walking query answers the plant's line (y≈574.5) and
/// not the level's (569), so a body walking there stands ON the plant —
/// and stands there as on ground, holding. What the plant asks of a body
/// standing on it is nothing: the press is his own jump and its machine
/// does not move, because the ask is the contact after a fall
/// (`the_grown_branch_throws_the_lion_that_lands_on_it`; 2026-12-05, the
/// sentence that read a press on the surface as the plant's ask is struck
/// there, and this pin keeps only the ground half it was written for).
#[test]
fn a_grown_branch_under_the_levels_ground_is_the_ground_a_body_stands_on() {
    let level = zaria02();
    let props = Tunables::default();
    let mut terrain = zaria02_terrain(&level);
    let plants: Vec<&PlacedObject> = level.objects.iter().filter(|object| object.kind == "JBRANCH").collect();
    let world_width = level.level.world_size.width as f32;

    // The first: under the level's own walkway.
    let first =
        plants.iter().find(|object| object.pos.left == 1308 && object.pos.top == 575).expect("its first branch");
    let mut gadget = Gadget::from_placed(index_of(&plants, first), first, props).expect("the plant is built");
    assert!(gadget.answer(first, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
    grow_and_stand(&mut gadget, first, &mut terrain);
    assert!(feet_exactly_on(walkway_ground(&level), 1330.0, 569.0), "the level's walkway runs at y=569 there");
    let (_, claimed) =
        terrain.support(1330.0, 569.0, crate::lion::STEP_TOL).expect("the walking question is answered there");
    assert!(
        feet_exactly_on(&first.collision, 1330.0, claimed) && (claimed - 574.5).abs() < 0.5,
        "6 px under the walkway the walking query answers y={claimed:.1} — the level's line, not the plant's",
    );

    let mut lion = Lion::new(1330.0, 563.0, props);
    for _ in 0..(0.4 / PHYS_DT) as u32 {
        lion.step(&StepInput::default(), &terrain, world_width);
        spring_the_jump(&mut gadget, first, None, None, &mut lion, &props);
    }
    assert!(
        lion.grounded() && feet_exactly_on(&first.collision, lion.centre, lion.foot_line),
        "a body walking up to the walkway stands at ({:.1},{:.1}) — not on the plant's line, so it holds nothing",
        lion.centre,
        lion.foot_line
    );
    // And what the plant asks of a body standing on it: nothing. The walk is
    // answered by its line, the press is the lion's own jump, and its machine
    // stays in the rest state the water left it in (2026-12-05, the user at
    // this very branch: "branch should reacts not on jump but on contact after
    // fall, so it throw up not when lion standing on branch nad presing jump,
    // should after press jump normally go up, and bounce after hit surface of
    // branch" — the half of the 2026-12-04 trampoline law that read a press on
    // the surface as the plant's ask is struck, and what remains of it is
    // `the_grown_branch_throws_the_lion_that_lands_on_it`).
    let let_go = press_and_let_go(&mut lion, &mut gadget, first, &mut terrain, &props, world_width);
    assert!(
        let_go <= props.jump_velocity + 1.0,
        "a jump asked while standing on the plant let him go at {let_go:.0} px/s — the branch adds \
         nothing to a press: `{}` + `plant_spring` = {:.0} is the answer to a FALL onto its surface",
        "jump_velocity",
        props.jump_velocity + props.plant_spring
    );
    assert_eq!(
        first.anims[gadget.state_index()].state,
        "A_WAIT",
        "the press asked the plant's `{}` after all — it stands in {}",
        "A_JUMP",
        first.anims[gadget.state_index()].state
    );

    // The third: the level's top path stops at x=1145 and only the
    // plant's line goes on — the ground past its edge is his.
    let third =
        plants.iter().find(|object| object.pos.left == 1138 && object.pos.top == 275).expect("its third branch");
    terrain.add_platforms(std::slice::from_ref(&third.collision));
    let (_, line) = terrain
        .support(1190.0, 269.0, crate::lion::STEP_TOL)
        .expect("the walking question is answered where the level's path stops");
    assert!(
        feet_exactly_on(&third.collision, 1190.0, line),
        "the plant's line is not the ground past the path's edge: it answered line={line:.1}",
    );
}

/// WALKING A GROWN BRANCH IS STANDING ON IT, AND ITS FREE ARM ANSWERS THE FALL
/// ONTO IT — ITS ROOT NEVER DOES (2026-12-05, the user at these same three
/// plants: "bouncable branches shoud make posible throw up not only at part on
/// end of branch close leafs, from middle of branch to end should make bounce",
/// and the shape the next message gave it: "first lowest branch should be
/// bouncable from middle to end, two shorter should be bouncalbe on whole
/// surface"; the ASK is the one re-cut here, same day: "branch should reacts not
/// on jump but on contact after fall, so it throw up not when lion standing on
/// branch nad presing jump, should after press jump normally go up, and bounce
/// after hit surface of branch").
///
/// Two readings made the middle of that first branch refuse the throw. The walk
/// was being taken for a brush of the leaves — his feet stood 5 px into the
/// picture mid-step on a sloped surface, which the engine allows him on every
/// surface it has — so the branch spent its `A_SHAKE` rows refusing the jump
/// asked on it; and the throw was asked at every px of the surface, including
/// the end joined to the tree. The engine still asks its own throw only over the
/// run its picture bends, at two places on the plant at (1308,575): x=1250, the
/// middle of the arm its picture bends, and x=1300, its root end, which its
/// `A_JUMP` frames draw standing still. What changed is WHICH BODY ASKS: a press
/// on either place is his own jump and the machine stays `A_WAIT`, and the arm
/// answers when he comes back down onto it — thrown at the middle, and not at the
/// root even for a landing.
#[test]
fn walking_the_free_arm_of_a_grown_branch_and_pressing_is_thrown() {
    let level = zaria02();
    let props = Tunables::default();
    let world_width = level.level.world_size.width as f32;
    let plants = zaria02_plants(&level);
    let (index, object, art) =
        plants.iter().find(|(_, object, _)| object.pos.left == 1308 && object.pos.top == 575).expect("its first plant");
    let mut terrain = zaria02_terrain(&level);
    terrain.add_platforms(&[art.surface()]);
    let mut gadget = Gadget::from_placed(*index, object, props).expect("the plant is built");
    assert!(gadget.answer(object, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
    grow_and_stand(&mut gadget, object, &mut terrain);

    for (across, thrown) in [(1_250.0, true), (1_300.0, false)] {
        let surface = art.surface();
        let start = 1_345.0;
        let (_, floor) = terrain.surface_below(start, 500.0, 600.0).expect("the walkway the plant stands on");
        let mut lion = Lion::new(start, floor - 2.0, props);
        for _ in 0..30 {
            lion.step(&StepInput::default(), &terrain, world_width);
        }
        assert!(lion.grounded(), "on the walkway at x={start} he never settled");
        assert!(
            walk_along(&mut lion, &mut terrain, world_width, -1, across),
            "walking west along the arm to x={across} he lost his feet at ({:.0},{:.0})",
            lion.centre,
            lion.foot_line
        );
        let drawn = edge_at(&surface, lion.centre).expect("the arm its picture draws stands at this x");
        if thrown {
            assert!(
                feet_on_polyline(&surface, lion.centre, lion.foot_line, crate::lion::STEP_TOL),
                "walking west to x={:.0} he stands at y={:.1}; the branch its picture draws stands at \
                 {:.1} — the engine reads that walk as a brush of the leaves, and its `A_SHAKE` rows then \
                 refuse every jump asked on the arm",
                lion.centre,
                lion.foot_line,
                drawn
            );
        }
        // THE ENGINE'S TWO ASKS, APART: the press and the landing are different
        // bodies of work. His own jump is 490 px/s; the branch's answer, asked
        // by a landing, is that plus `plant_spring` — the floor, since this
        // fixture gives the plant no measured plan. A press that lifted him past
        // 490, or a branch that moved its state at a press, is the 2026-12-04
        // reading this sentence supersedes.
        let mut press_let_go = 0.0f32;
        let let_go = {
            let mut worst = 0.0f32;
            for index in 0..(1.5 / PHYS_DT) as u32 {
                let input = StepInput { jump_pressed: index == 0, jump_held: index < 12, ..StepInput::default() };
                lion.step(&input, &terrain, world_width);
                let was = object.anims[gadget.state_index()].state.clone();
                gadget.step(object, PHYS_DT);
                lay_grown_plant(object, &was, gadget.state_index(), Some(art), &mut terrain);
                spring_the_jump(&mut gadget, object, Some(art), None, &mut lion, &props);
                worst = worst.min(lion.speed_down);
                if index < (0.3 / PHYS_DT) as u32 {
                    press_let_go = press_let_go.min(lion.speed_down);
                    assert_eq!(
                        object.anims[gadget.state_index()].state,
                        "A_WAIT",
                        "the branch left its rest state while he stood on it and pressed, at x={across}"
                    );
                }
            }
            -worst
        };
        let press_let_go = -press_let_go;
        assert!(
            press_let_go <= props.jump_velocity + 1.0,
            "pressing at x={across} he let go at {press_let_go:.0} px/s — the branch added to his press; the \
             report asks that a press go up normally (his own jump is {:.0}) and the bounce come when he \
             hits the surface",
            props.jump_velocity,
        );
        let lifted = props.jump_velocity + props.plant_spring;
        if thrown {
            assert!(
                let_go > lifted - 60.0,
                "back down onto x={across}, the middle of the free arm, he let go at {let_go:.0} px/s — the \
                 branch answered nothing for the fall its picture bends for: its `A_JUMP` answer is {lifted:.0}",
            );
        } else {
            assert!(
                let_go <= props.jump_velocity + 1.0,
                "back down onto x={across}, the end its picture draws joined to the tree, he let go at \
                 {let_go:.0} px/sheet — the branch threw from its joint, which its `A_JUMP` frames draw \
                 standing still",
            );
        }
    }
}

/// THE STAIR THE LEVEL WRITES: the order of its three `JBRANCH` plants and the
/// strength of each throw, read by `plant_throw` and pinned here as the values
/// the level answers today (2026-12-05, at ZARIA.02's branches at (1308,575),
/// (1140,440) and (1138,275): "apply all behaviours of that branch to rest 2
/// branches, only check that strenght of throwing will be enought/not to big to
/// achive, from first branch second, from second third and from third platform
/// close to two parrots"; "third branch can throw lion out of up line of level,
/// but only that much as neccessary to achive next platform"; "branches must be
/// use in order, it is imposible to jump instantly form third branch, first must
/// be jump from first to second, and from second to third, but it is possible to
/// jump multiple time on same branch since jump to next, on fail lion must start
/// on first").
///
/// Nothing here is typed: not in this file, not in `config/levels.ron` (a
/// per-level section may never reach what a level's own record states, and this
/// is not even in a record — the record names a spring and never its size). The
/// answer, cross-checked 2026-12-05 at `jump_velocity=490`:
///
/// ```text
/// branch (1308,575) -> (1200,423): +106 px/s over his own jump, any arrival,
///                                   it is the stair's first step
/// branch (1140,440) -> (1198,258): +199 px/s, and only after (1308,575) threw
/// branch (1138,275) -> (1412,318): +605 px/s, and only after (1140,440) threw
/// ```
///
/// The first two carry `plant_throw::CHAIN_STEP_BUFFER_PX` — half a body of
/// height over the bare graze, because a step the stair continues from is a
/// step landed ON, not grazed ("first branch should throw bit higher", "first
/// and second branch should have little buffer of jump high", 2026-12-05);
/// the third is the stair's end, sized by its own report's "only that much as
/// neccessary to achive next platform" with no buffer.
///
/// Three different numbers for three different steps: 125 px and 165 px between
/// branches, and a 214 px crossing to the hill the two `PARROT`s patrol over —
/// the one throw in the level whose arc stands above the map's top edge, which
/// the user allowed and which a minimum takes no further than the hill. The last
/// target is the level's own ground, not another plant: a branch with no branch
/// above it is sized for the platform beyond it, which is the other half of "the
/// third to the platform close to two parrots".
#[test]
fn the_level_writes_its_branch_stair() {
    let level = zaria02();
    let (plans, [low, middle, top], pictures) = zaria02_stair(&level);

    // THE FIRST STEP ANSWERS ANY ARRIVAL; the later steps name the branch that
    // had to throw him there first. Same measurement, read from its other end.
    assert!(plans.contains_key(&low) && plans.contains_key(&middle) && plans.contains_key(&top));
    assert!(
        plans[&low].previous.is_none(),
        "the lowest branch waits for ({:?}) — the stair's first step answers any arrival",
        plans[&low].previous
    );
    assert_eq!(
        plans[&middle].previous,
        Some(low),
        "the middle branch waits for {:?} — its step belongs to the lowest branch's throw",
        plans[&middle].previous
    );
    assert_eq!(
        plans[&top].previous,
        Some(middle),
        "the top branch waits for {:?} — it is the third step, not an entrance",
        plans[&top].previous
    );

    // AND EACH ONE IS AIMED AT THE NEXT PLATFORM OF THE ROUTE, not at the
    // cheapest place in the level: the branch above it where the level places
    // one, and where it places none, the platform beyond the stair.
    let aims_at = |plan: &crate::plant_throw::PlantThrow, index: usize| {
        edge_at(&plant_surface(&level.objects[index], pictures.get(&index)), plan.target.0)
            .is_some_and(|line| (line - plan.target.1).abs() <= 1.0)
    };
    assert!(
        aims_at(&plans[&low], middle),
        "the lowest branch is sized for ({:.0},{:.0}), not for the branch above it",
        plans[&low].target.0,
        plans[&low].target.1
    );
    assert!(
        aims_at(&plans[&middle], top),
        "the middle branch is sized for ({:.0},{:.0}), not for the branch on top",
        plans[&middle].target.0,
        plans[&middle].target.1
    );
    assert!(
        !aims_at(&plans[&top], low)
            && !aims_at(&plans[&top], middle)
            && plans[&top].target.0 > 1_400.0
            && plans[&top].target.1 > 260.0,
        "the top branch is sized for ({:.0},{:.0}) — the report asks the platform close to the two parrots, the hill east of it",
        plans[&top].target.0,
        plans[&top].target.1
    );

    // THE SIZES, measured pins (2026-12-05, re-recorded the same day with the
    // chain-step buffer — the two steps the stair continues from, asked with
    // half a body over the graze a bare minimum draws, per "first and second
    // branch should have little buffer of jump high"; the last step stays a
    // bare minimum, per "only that much as neccessary"). If one moves,
    // re-measure with
    // `cargo test -q -p ll_game --lib branch_chain_probe -- --ignored --nocapture`
    // and re-record what the probe prints.
    for &(which, want) in &[(low, 106.0f32), (middle, 199.0), (top, 605.0)] {
        assert!(
            (plans[&which].extra_px_per_s - want).abs() <= 8.0,
            "the branch at ({},{}) is sized at +{:.0} px/s over his own jump, not +{want:.0} — this is a \
             measured pin (2026-12-05): if it moved, re-measure with `cargo test -q -polyline ll_game --lib \
             branch_chain_probe -- --ignored --nocapture` and re-record",
            level.objects[which].pos.left,
            level.objects[which].pos.top,
            plans[&which].extra_px_per_s,
        );
    }
}

/// THE STAIR CLIMBED, IN ORDER. The same law played out: a fall onto the lowest
/// branch, his own steering the whole way — no key pressed, because the branch
/// answers the contact after a fall and the line of his arc is his own — and the
/// first time he reaches the parrots' hill is the third branch's throw, which is
/// also the one throw in the level whose arc leaves the map's top edge ("third
/// branch can throw lion out of up line of level, but only that much as
/// neccessary to achive next platform"). A body that did not come along the
/// stair is refused at both later steps, and the same branch throws him as often
/// as he lands on it ("it is imposible to jump instantly form third branch",
/// "it is possible to jump multiple time on same branch since jump to next").
#[test]
fn the_branch_chain_stairs_one_branch_at_a_time() {
    let level = zaria02();
    let props = Tunables::default();
    let (plans, [low, middle, top], _) = zaria02_stair(&level);
    let names = |threw: &[usize]| -> Vec<i32> { threw.iter().map(|index| level.objects[*index].pos.top).collect() };
    let firsts = |threw: &[usize]| -> Vec<usize> {
        let mut seen: Vec<usize> = Vec::new();
        for index in threw {
            if !seen.contains(index) {
                seen.push(*index);
            }
        }
        seen
    };

    // THE STAIR, CLIMBED: lowest branch, middle branch, top branch, the hill —
    // each reached from the one before, and every landing a throw. (The script
    // reads at the buffer'd heights of 2026-12-05: the west walk that lands him
    // on the middle branch's west end, where the top branch's crossing starts
    // at the same place the probe's default run starts it.)
    let (threw, apex, (across, line), grounded) =
        chain_fall(&level, &props, (1_250.0, 500.0), "i0.75,a0.65,i2.9,w2.9", &plans);
    assert_eq!(
        firsts(&threw),
        [low, middle, top],
        "the stair was climbed in the order {names:?} — the report asks first to second and second to third, never into the top branch directly",
        names = names(&threw)
    );
    for (index, which) in threw.iter().enumerate().skip(1) {
        let asked_by = plans[which].previous;
        assert!(
            asked_by.is_none_or(|from| threw[index - 1] == from || threw[index - 1] == *which),
            "the branch at ({},{}) threw a body whose last throw came from ({},{}): {:?}",
            level.objects[*which].pos.left,
            level.objects[*which].pos.top,
            level.objects[threw[index - 1]].pos.left,
            level.objects[threw[index - 1]].pos.top,
            names(&threw),
        );
    }
    assert!(
        grounded && (1_400.0..1_560.0).contains(&across) && line < 340.0,
        "the stair ended at ({across:.0},{line:.0}) grounded={grounded} — the third branch was to reach the platform \
         close to the two parrots, the hill the level lays at (1412,318)..(1538,268)",
    );
    assert!(
        apex < plans[&top].target.1 && apex > -400.0,
        "the top branch's arc topped at y={apex:.0}: it must pass the hill's height ({:.0}) to land on it, and \
         the level'sheet top edge was allowed only as far as that needs",
        plans[&top].target.1,
    );

    // THE SAME BRANCH, AS OFTEN AS HE LANDS ON IT: no steering at all — up,
    // down, and up again off the same branch, until he is thrown to the next.
    let (threw, _, _, _) = chain_fall(&level, &props, (1_250.0, 500.0), "i4.0", &plans);
    assert!(
        threw.iter().filter(|index| **index == low).count() >= 2,
        "on one branch, no steering, he was thrown {names:?} — a branch that throws once is not a trampoline",
        names = names(&threw),
    );

    // AND A BODY THAT DID NOT COME ALONG THE STAIR IS NOT THROWN, at either of
    // the later steps: a short fall onto each, over the level's own ground, with
    // no throw behind him — the state a failed step leaves him in, which is why
    // the next attempt starts at the first branch ("on fail lion must start on
    // first").
    for (at, which) in [((1_160.0, 390.0), 440), ((1_160.0, 190.0), 275)] {
        let (threw, _, (_, line), grounded) = chain_fall(&level, &props, at, "i0.6", &plans);
        assert!(
            threw.is_empty(),
            "a fall onto the branch at y={which} with no stair behind it answered {names:?} — the later steps answer only the step before them",
            names = names(&threw)
        );
        assert!(grounded, "and he was not standing at y={line:.0} afterwards: the laid branch does not hold him");
    }

    // WHAT THE PROPERTY ALONE DOES: the same stair, the same script — ONE
    // number changed, the top branch's measured size replaced by
    // `plant_spring`, the other two left at what the level answered. The stair
    // still climbs; the crossing to the parrots' hill is not made. And the
    // first two steps ask LESS than the property (+106 and +199 against 200),
    // so the report's "not to big" is held as well as its "enought".
    let mut less = plans.clone();
    less.get_mut(&top).expect("the top branch is sized").extra_px_per_s = props.plant_spring;
    let (threw, _, (across, line), _) = chain_fall(&level, &props, (1_250.0, 500.0), "i0.75,a0.65,i2.9,w2.9", &less);
    assert_eq!(
        firsts(&threw),
        [low, middle, top],
        "with the top branch at `plant_spring` the stair was climbed {names:?} — the stair itself is not what that number is for",
        names = names(&threw)
    );
    assert!(
        !(1_400.0..1_560.0).contains(&across) || line >= 340.0,
        "with the top branch at `plant_spring` he still reached the parrots' hill at ({across:.0},{line:.0}) — the \
         measured +{:.0} px/sheet would then be asking more than the next platform needs",
        plans[&top].extra_px_per_s,
    );
}

/// THE STAIR AS THE LOAD READS IT: the plans `plant_throw::measure` writes for
/// this level, keyed by the placement index `Gadget::src_index` carries, and the
/// three branches in their order. Asked by both pins above — the one that pins
/// what the level writes and the one that climbs it.
fn zaria02_stair(
    level: &ll_format::manifest::Manifest,
) -> (
    std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
    [usize; 3],
    std::collections::BTreeMap<usize, crate::plant_art::PlantArt>,
) {
    let pictures: std::collections::BTreeMap<usize, crate::plant_art::PlantArt> =
        zaria02_plants(level).iter().map(|(index, _, art)| (*index, art.clone())).collect();
    let plans = crate::plant_throw::measure(level, &pictures);
    let index_at = |line: i32| -> usize {
        level
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "JBRANCH" && object.pos.top == line)
            .expect("the level stairs that branch")
            .0
    };
    (plans, [index_at(575), index_at(440), index_at(275)], pictures)
}
/// THE STAIR, ASKED THE LEVEL'S WAY. He is set down in free air at `(x,y)`:
/// the only thing a grown branch answers is the contact after a fall, so
/// nothing here presses the jump key, and `script` is the engine's own letters
/// (`probes::keys`) steering him. `plans` is what each branch is sized by —
/// the plan the load reads (`plant_throw::measure`), or an empty map to ask
/// what the floor alone does. What the run answers: the placements that threw
/// him, by their index in the level, in the order the level started them; the
/// top of his arc (its smallest y); where he finally stands, and whether he
/// stands. All three plants grown, the bare branch standing as the load lays
/// it: the same fixture the probes run, with their prints left out.
fn chain_fall(
    level: &ll_format::manifest::Manifest,
    props: &Tunables,
    (across, line): (f32, f32),
    script: &str,
    plans: &std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
) -> (Vec<usize>, f32, (f32, f32), bool) {
    let world_width = level.level.world_size.width as f32;
    let mut terrain = zaria02_terrain(level);
    let plants = zaria02_plants(level);
    let arts: Vec<crate::plant_art::PlantArt> = plants.iter().map(|(_, _, art)| art.clone()).collect();
    let bodies: Vec<&PlacedObject> = plants.iter().map(|(_, object, _)| *object).collect();
    let mut gadgets: Vec<Gadget> = Vec::new();
    for (gi, (index, object, _)) in plants.iter().enumerate() {
        let mut gadget = Gadget::from_placed(*index, object, *props).expect("the plant is built");
        assert!(gadget.answer(object, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
        for _ in 0..(30.0 / PHYS_DT) as u32 {
            let was = object.anims[gadget.state_index()].state.clone();
            gadget.step(object, PHYS_DT);
            lay_grown_plant(object, &was, gadget.state_index(), Some(&arts[gi]), &mut terrain);
            if object.anims[gadget.state_index()].state == "A_WAIT" && gadget.held() {
                break;
            }
        }
        terrain.add_platforms(std::slice::from_ref(&arts[gi].surface()));
        gadgets.push(gadget);
    }
    let bare = level.objects.iter().find(|object| object.kind == "BRANCH").expect("the level places one bare branch");
    terrain.add_platforms(std::slice::from_ref(&bare.collision));

    let in_play: Vec<(&PlacedObject, Option<&crate::plant_art::PlantArt>)> =
        bodies.iter().zip(arts.iter()).map(|(object, art)| (*object, Some(art))).collect();
    let mut lion = Lion::new(across, line, *props);
    let mut threw: Vec<usize> = Vec::new();
    let mut apex = line;
    for (seconds, dir, jump) in probes::keys(script) {
        for index in 0..(seconds / PHYS_DT) as u32 {
            let input =
                StepInput { dir, push: dir, jump_pressed: jump && index == 0, jump_held: jump, ..StepInput::default() };
            lion.step(&input, &terrain, world_width);
            ends_the_flight(&mut lion, &in_play);
            for (gi, object) in bodies.iter().enumerate() {
                let was = object.anims[gadgets[gi].state_index()].state.clone();
                gadgets[gi].step(object, PHYS_DT);
                lay_grown_plant(object, &was, gadgets[gi].state_index(), Some(&arts[gi]), &mut terrain);
                let index = gadgets[gi].src_index;
                spring_the_jump(&mut gadgets[gi], object, Some(&arts[gi]), plans.get(&index), &mut lion, props);
                if object.anims[gadgets[gi].state_index()].state == "A_JUMP" && was != "A_JUMP" {
                    threw.push(plants[gi].0);
                }
            }
            apex = apex.min(lion.foot_line);
        }
    }
    (threw, apex, (lion.centre, lion.foot_line), lion.grounded())
}

/// The index the level itself numbers a placed object by.
fn index_of(plants: &[&PlacedObject], object: &PlacedObject) -> usize {
    plants.iter().position(|polyline| std::ptr::eq(*polyline, object)).expect("the same object")
}

/// The water's ask, its rows, and the shape it stands with: play the
/// machine to rest and lay what it grew into the level's ground.
fn grow_and_stand(gadget: &mut Gadget, object: &PlacedObject, terrain: &mut Terrain) {
    for _ in 0..(30.0 / PHYS_DT) as u32 {
        let was = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        lay_grown_plant(object, &was, gadget.state_index(), None, terrain);
        if object.anims[gadget.state_index()].state == "A_WAIT" && gadget.held() {
            return;
        }
    }
    panic!("the plant never came to rest");
}

/// A jump pressed while standing: the fastest speed he lets go at.
fn press_and_let_go(
    lion: &mut Lion,
    gadget: &mut Gadget,
    object: &PlacedObject,
    terrain: &mut Terrain,
    props: &Tunables,
    world_width: f32,
) -> f32 {
    let mut let_go = 0.0f32;
    for index in 0..(1.5 / PHYS_DT) as u32 {
        let input = StepInput { jump_pressed: index == 0, jump_held: index < 12, ..StepInput::default() };
        lion.step(&input, terrain, world_width);
        let was = object.anims[gadget.state_index()].state.clone();
        gadget.step(object, PHYS_DT);
        lay_grown_plant(object, &was, gadget.state_index(), None, terrain);
        spring_the_jump(gadget, object, None, None, lion, props);
        let_go = let_go.min(lion.speed_down);
    }
    -let_go
}
