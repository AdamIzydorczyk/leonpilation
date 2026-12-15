//! The watering-can's reach: a tree that answers its own key and
//! whose trunk becomes ground, a pour that reaches exactly its own
//! distance, a sign that stands beside the branch it names, and the
//! palm brushed exactly once.

use super::*;

/// ZARIA.02's third water-raised machine, in the rhino's ground: the
/// `TREE` at (750,660) asks by its OWN name — `[A_TO_GROW]
/// A_GROW(1)=K_GEN2` — and grown, its authored `0,0;60,0` line is
/// ground. The engine asks with the record's key, never its own
/// (the user, 2026-12-03: "that puring close rigno should invoke
/// growing of tree_tree").
#[test]
fn the_tree_answers_the_pour_by_its_own_key_and_its_trunk_becomes_ground() {
    let object = tree();
    assert!(is_gadget(&object), "`[A_TO_GROW] A_GROW(1)=K_GEN2` is the same waiting");
    assert_eq!(pour_ask(&object, 0), "K_GEN2", "the key is read off the record that wrote it");
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).expect("the tree is built");
    assert!(gadget.held(), "its rest frame holds behind the keyed start");
    assert!(!gadget.answer(&object, "K_GEN1"), "it never wrote that key: no `K_GEN1` answer");
    assert!(gadget.answer(&object, "K_GEN2"), "the pour asks it by its own `K_GEN2`");
    assert_eq!(gadget.state_index(), 1, "its `A_GROW` rows are what play");
    let grow = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, grow * 2.0);
    assert_eq!(gadget.state_index(), 2, "`A_GROW` → `A_WAIT`: the grown tree stands grown");

    let mut ground = crate::terrain::Terrain::from_polylines(&[], 800.0);
    assert!(ground.surface_below(780.0, 600.0, 700.0).is_none(), "before it grows nothing is there");
    lay_grown_plant(&object, "A_GROW", 2, None, &mut ground);
    assert!(ground.surface_below(780.0, 600.0, 700.0).is_some(), "the authored `0,0;60,0` line is ground");
}

#[test]
fn a_pour_reaches_exactly_its_own_distance_and_no_terrace_above() {
    let box_at = (100.0, 0.0, 200.0, 100.0);
    assert!(pour_reaches((350.0, 50.0), box_at, 50.0, 150.0, POUR_UP), "a gap of exactly the reach");
    assert!(!pour_reaches((351.0, 50.0), box_at, 50.0, 150.0, POUR_UP), "one px further is out");
    assert!(pour_reaches((150.0, 50.0), box_at, 50.0, 1.0, POUR_UP), "inside the box is always in");
    // ZARIA.02's tower at x≈1300, the three placements and the line
    // the user drew (2026-12-03): the plant rooted at (1308,575)
    // answers the lion on the floor at (1340,690) — 115 px up, the
    // level's first pour ask — while the sign rooted at (1310,545)
    // and the ladder rooted at (1350,505) do NOT: "it shouldn't
    // catch object when it is far upper place of pouring".
    assert!(pour_reaches((1340.0, 690.0), (1290.0, 545.0, 1330.0, 585.0), 575.0, POUR_REACH, POUR_UP));
    assert!(!pour_reaches((1100.0, 690.0), (1290.0, 545.0, 1330.0, 585.0), 575.0, POUR_REACH, POUR_UP));
    assert!(!pour_reaches((1340.0, 690.0), (1290.0, 545.0, 1330.0, 585.0), 545.0, POUR_REACH, POUR_UP));
    assert!(!pour_reaches((1340.0, 690.0), (1330.0, 505.0, 1370.0, 551.0), 505.0, POUR_REACH, POUR_UP));
    // and up the route they DO answer: standing on the grown plant
    // at 575, the sign 30 px above and the ladder 70 px above are
    // watered as the level's route intends.
    assert!(pour_reaches((1340.0, 575.0), (1290.0, 545.0, 1330.0, 585.0), 545.0, POUR_REACH, POUR_UP));
    assert!(pour_reaches((1340.0, 575.0), (1330.0, 505.0, 1370.0, 551.0), 505.0, POUR_REACH, POUR_UP));
}

/// ZARIA.02 is the only level the records lay a number beside a branch, and
/// it lays the pair three times over: `ZTABL` (1310,545) stands 30 px above
/// `JBRANCH` (1308,575), (1090,390) 71 px from (1140,440), and (1090,235)
/// 63 px from (1138,275) — while the NEXT branch of every one of those
/// stands 125 px away or further. The pairing is the record's own;
/// `paired_branch` reads it, and `SIGN_BRANCH_PX` is only the bound that
/// reading needs — it sits in the gap between 71 and 125.
///
/// And the number answers with ITS branch (the user, 2026-12-05: "number
/// sign next to branch should appears after use water can next to it,
/// currently using can on branch 3 shows number 3 on top and number 2 next
/// to branch below"). Standing on the middle branch and pouring at the top
/// one, the water reached the top branch, the sign beside it, AND the sign
/// beside the branch under his boots — the lower branch was never watered,
/// so its number stays dark. One watered branch, one number.
#[test]
fn a_signs_number_answers_with_the_branch_it_stands_beside() {
    let manifest = zaria02();
    let at = |kind: &str, across: i32, line: i32| {
        manifest
            .objects
            .iter()
            .position(|object| object.kind == kind && object.pos.left == across && object.pos.top == line)
            .unwrap_or_else(|| panic!("the level lays {kind} at ({across},{line})"))
    };
    let (top, middle, lower) = (at("JBRANCH", 1138, 275), at("JBRANCH", 1140, 440), at("JBRANCH", 1308, 575));
    let (upper_sign, middle_sign, lower_sign) =
        (at("ZTABL", 1090, 235), at("ZTABL", 1090, 390), at("ZTABL", 1310, 545));
    let branches = [top, middle, lower];
    let distance = |first_index: usize, second_index: usize| {
        let (first, second) = (&manifest.objects[first_index], &manifest.objects[second_index]);
        ((first.pos.left - second.pos.left) as f32).hypot((first.pos.top - second.pos.top) as f32)
    };

    // The record's pairing, and the gap the bound sits in: every sign's own
    // branch is the nearest of the three, and the next one is 125 px away or
    // further. That is what makes the pairing the record's and not a guess.
    let mut paired = 0.0f32;
    let mut unpaired = f32::MAX;
    for sign in [upper_sign, middle_sign, lower_sign] {
        let mut near = branches.map(|branch| (distance(sign, branch), branch)).to_vec();
        near.sort_by(|left, right| left.0.total_cmp(&right.0));
        paired = paired.max(near[0].0);
        unpaired = unpaired.min(near[1].0);
    }
    assert!(
        paired <= SIGN_BRANCH_PX && SIGN_BRANCH_PX < unpaired,
        "the bound sits in the record's own gap: the furthest pair it wrote is {paired:.0} px, \
         the nearest pair it never wrote is {unpaired:.0} px"
    );
    assert_eq!(paired_branch(&manifest.objects, &manifest.objects[upper_sign]), Some(top));
    assert_eq!(paired_branch(&manifest.objects, &manifest.objects[middle_sign]), Some(middle));
    assert_eq!(paired_branch(&manifest.objects, &manifest.objects[lower_sign]), Some(lower));

    // The pour the report describes: his feet on the middle branch, the
    // water on the top one. What the reach covers is the top branch and
    // BOTH signs — and the branch under his feet is never in the water at
    // all (`a_plant_the_lion_stands_on_is_never_one_the_water_lands_on`).
    let reached: std::collections::BTreeSet<usize> = [top, upper_sign, middle_sign].into_iter().collect();
    assert!(
        the_pour_asks(&manifest.objects[upper_sign], &manifest.objects, upper_sign, &reached),
        "the top branch was watered: its number appears"
    );
    assert!(
        !the_pour_asks(&manifest.objects[middle_sign], &manifest.objects, middle_sign, &reached),
        "the sign beside the branch he is standing on answers nothing: that branch was not watered"
    );
    let reached: std::collections::BTreeSet<usize> = [middle, middle_sign].into_iter().collect();
    assert!(
        the_pour_asks(&manifest.objects[middle_sign], &manifest.objects, middle_sign, &reached),
        "water the middle branch and its own number is the one that appears"
    );
    // A plant is asked by the water on itself, sign law or no sign law.
    let reached: std::collections::BTreeSet<usize> = [middle].into_iter().collect();
    assert!(the_pour_asks(&manifest.objects[middle], &manifest.objects, middle, &reached), "the branch itself answers");
}

/// A PLANT UNDER HIS BOOTS IS NOT ONE THE WATER LANDS ON. `the_water_lands_on`
/// keeps every plant of the can's family the reach covers except the one his
/// feet are on — asked with the same line the chain law and the throw law
/// read (`feet_on_polyline`, `crate::lion::STEP_TOL`), so the two questions
/// can never disagree. A branch he is standing on is not a branch he is
/// pouring on: that is the half of the 2026-12-05 report the number beside
/// the lower branch came from.
#[test]
fn a_plant_the_lion_stands_on_is_never_one_the_water_lands_on() {
    let object = plant();
    let props = Tunables::default();
    let line = plant_surface(&object, None);
    assert!(line.len() >= 2, "its authored line is the surface he stands on");
    let standing = Lion::new(1330.0, 574.5, props);
    assert!(
        feet_on_this_plant(&standing, &object, None),
        "his feet are on its line at x=1330: this plant is the ground he is on, not a plant he is watering"
    );
    let above = Lion::new(1330.0, 534.5, props);
    assert!(
        !feet_on_this_plant(&above, &object, None),
        "40 px up the same x is a pour, not a stand: 40 px is past one step ({})",
        crate::lion::STEP_TOL
    );
    let short = Lion::new(1200.0, 574.5, props);
    assert!(!feet_on_this_plant(&short, &object, None), "and the line ends where its record ends");
}

#[test]
fn the_grown_shape_reads_as_the_ground_it_was_laid_as() {
    let poly = plant().collision;
    // On the authored top: flat run at (1330, ~574.7), slope at (1390, ~593.2).
    assert!(feet_exactly_on(&poly, 1330.0, 574.5), "feet on the flat run stand on it");
    assert!(feet_exactly_on(&poly, 1390.0, 594.0), "feet on the slope stand on it");
    assert!(!feet_exactly_on(&poly, 1330.0, 600.0), "feet 25 px below the shape are on the floor, not it");
    assert!(!feet_exactly_on(&poly, 1500.0, 605.0), "past its end it is not there");
}

/// `gadget_touches` is the `touch()` path — growth, ladders, ropes,
/// palms. On it no body asks a plant or a sign: their growth is the
/// pour's. A plant's OTHER body ask, its leaves' shake, answers a
/// different line and is asked in `answer_a_body` — pinned by
/// `a_body_touch_asks_a_grown_plants_shake_and_never_its_growth`.
#[test]
fn no_body_touches_a_plant_or_a_sign_their_growth_stays_the_pours() {
    let props = Tunables::default();
    let mut lion = Lion::new(1310.0, 570.0, props);
    assert!(!gadget_touches("JBRANCH", (1290.0, 545.0, 1330.0, 585.0), &lion, &no_ground()), "standing in it: nothing");
    lion.launch(props.fling_velocity, props.fling_drift_across);
    assert!(
        !gadget_touches("ZTABL", (1290.0, 545.0, 1330.0, 585.0), &lion, &no_ground()),
        "not even a launched arc — the can owns these asks"
    );
}

/// …and the can owns only its own machines. ZARIA.02's hanging
/// `POCISK` fruit wait behind the same `K_GEN1` its sign and plants
/// do, so an ungated pour puts fruit in flight and calls machines
/// the level never watered (the user, 2026-12-03: pouring where
/// nothing of the puzzle stands "should do nothing"). The ladders
/// left this list on 2026-12-04 — a ladder is the lion's, his body
/// asks it (`the_jump_from_the_platform_below_rolls_down_the_ladder_under_the_SEP`);
/// the superseded reading is quoted on `is_cans_machine`.
#[test]
fn the_can_answers_only_its_own_machines_and_no_other_placement() {
    for kind in ["JBRANCH", "TREE", "ZTABL"] {
        assert!(is_cans_machine(kind), "{kind} is the can's own machine");
    }
    for kind in ["DRABINKA", "POCISK", "BAL", "PALMA", "KATAPULT", "LINA", "SEP", "SURPRISE"] {
        assert!(!is_cans_machine(kind), "{kind} is wound for another body and another key");
    }
}

#[test]
fn a_palm_answers_one_brush_with_exactly_one_sway() {
    let object = palm();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.contact(&object, true), "entering contact fires");
    assert!(!gadget.contact(&object, true), "staying in contact never re-arms it");
    assert!(!gadget.contact(&object, false));
    assert!(gadget.contact(&object, true), "a new brush fires again");
}

#[test]
fn every_other_machine_answers_while_contact_lasts() {
    let object = ladder();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.contact(&object, true));
    assert!(gadget.contact(&object, true), "level semantics, not edges");
}
