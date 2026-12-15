//! The machines of this engine and the states that stay unasked:
//! only the rest state being gated makes a machine, a plant waits
//! behind its keyed ask and answers only that, and every touch and
//! brush answers exactly once (§Who raises a condition in
//! docs/gameplay-mechanics.md).

use super::*;

/// A machine is a placement whose REST state is behind a gate. An
/// animal whose DEATH row is behind one (`SEP2`'s `A_DEAD`,
/// `K_NEVER` — the death that holds) is not: its own body drives
/// it, and a machine claiming it froze the last vulture of the
/// level on one standing frame.
#[test]
fn only_the_rest_state_being_gated_makes_a_machine() {
    let mut animal = ladder();
    animal.kind = "SEP2".into();
    animal.anims = vec![
        anim("A_RUN", None, &[("A_DOSTAL", "AC_ENEMY_ATC")], (0..11).map(|frame| (frame, 100, false)).collect()),
        anim("A_DEAD", Some("K_NEVER"), &[], vec![(0, 0, false)]),
    ];
    assert!(!is_gadget(&animal), "a gate on a later state is not a machine");
    assert!(Gadget::from_placed(0, &animal, Tunables::default()).is_none(), "…and nothing is built from it");
    assert!(is_gadget(&ladder()), "the ladder's `A_UP` waits behind `K_GEN1`: a machine");
}

/// The keyed-transition ask IS the winding-up: the plant holds its
/// rest frame, answers only the condition its own rows name, and
/// stays in any state its rows end in without a hand-off — the
/// grown plant stands at `A_WAIT` asking again, and the ZTABL's
/// `A_NUMBER` (no transitions at all) holds for the level.
#[test]
fn a_plant_waits_behind_its_keyed_ask_and_answers_only_that() {
    let object = plant();
    assert!(is_gadget(&object), "no gate, but `[A_IDLE] A_GROW(1)=K_GEN1` is the same waiting");
    let mut deco = object.clone();
    deco.kind = "PICT".into();
    assert!(!is_gadget(&deco), "the shape alone does not claim families this engine has not written");

    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).expect("the plant is built");
    assert!(gadget.held(), "its rest frame holds behind the keyed start");
    assert!(!gadget.answer(&object, "K_GEN2"), "nothing it never wrote is answered");
    assert!(gadget.answer(&object, "K_GEN1"), "the pour answers `[A_IDLE] A_GROW(1)=K_GEN1`");
    assert_eq!(gadget.state_index(), 1, "its `A_GROW` rows are what play");
    assert!(!gadget.held());

    let grow = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, grow * 2.0);
    assert_eq!(gadget.state_index(), 2, "`A_GROW` → `A_WAIT` on its `AC_BREAK_NEXT` row");
    let wait = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    gadget.step(&object, wait * 2.0);
    assert!(gadget.held(), "a grown plant whose rows end without a hand-off STAYS grown");
    assert_eq!(gadget.current_frame(&object).0, 5, "the grown frame");
    assert_eq!(gadget.state_index(), 2, "not rewound to the seedling: the rest frame is not a start line");

    assert!(gadget.answer(&object, "K_GEN2"), "`[A_WAIT] A_JUMP(1)=K_GEN2` answers the jump off it");
    assert_eq!(gadget.state_index(), 3);
}

/// The trampoline law on the same `A_JUMP` the jump-off ask uses: a
/// LANDING on the grown shape asks it and the branch throws him with
/// the pair this engine already named (`jump_velocity` +
/// `plant_spring` = 650 px/s, above the catapult's 420); a step onto
/// the same shape asks nothing, and the gesture re-arms because its
/// own rows end back at `A_WAIT`. (The user, 2026-12-04: "branches
/// (jbranch_jbranch.png) should works as trempoline, similar like
/// catapolt mechanism on begining of zaria 1, but throwing higher".)
#[test]
fn the_grown_branch_throws_the_lion_that_lands_on_it() {
    let object = plant();
    let props = Tunables::default();
    let mut gadget = Gadget::from_placed(0, &object, props).expect("the plant is built");
    assert!(gadget.answer(&object, "K_GEN1"), "the pour grows it");
    let grow = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, grow * 2.0);
    assert_eq!(gadget.state_index(), 2, "`A_GROW` → `A_WAIT` on its own hand-off");
    let wait = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    gadget.step(&object, wait * 2.0);
    assert!(gadget.held(), "the grown branch holds `A_WAIT`, asking again");

    // A step onto its own laid line asks nothing: no fall, no throw.
    let mut walked = Lion::new(1400.0, 598.0, props);
    walked.set_temp_ground();
    spring_the_jump(&mut gadget, &object, None, None, &mut walked, &props);
    assert_eq!(gadget.state_index(), 2, "a step onto the branch is not the ask");
    assert!(walked.speed_down >= 0.0, "and it throws nobody");

    // The landing: fall on him the tick before, feet on the line now.
    let mut falling = Lion::new(1400.0, 560.0, props);
    falling.speed_down = 300.0;
    spring_the_jump(&mut gadget, &object, None, None, &mut falling, &props);
    let mut landed = Lion::new(1400.0, 598.0, props);
    landed.set_temp_ground();
    spring_the_jump(&mut gadget, &object, None, None, &mut landed, &props);
    assert_eq!(gadget.state_index(), 3, "the landing asks `[A_WAIT] A_JUMP(1)=K_GEN2`");
    let lift = props.jump_velocity + props.plant_spring;
    assert_eq!(landed.speed_down, -lift, "and the branch lets go upward at {lift} px/s");
    assert!(lift > props.fling_velocity, "higher than the cat, as asked: {lift} against {}", props.fling_velocity);
    let rows = rows::object_span_seconds(&object.anims[3], TIME_FEED_SCALE);
    gadget.step(&object, rows * 2.0);
    assert_eq!(gadget.state_index(), 2, "`A_JUMP` → `A_WAIT` on its own hand-off: a trampoline re-arms");
    gadget.step(&object, wait * 2.0);
    assert!(gadget.held(), "and holds the grown frame again for the next ask");

    // THE PRESS IS NOT THE ASK (2026-12-05, at the branch by the water-can
    // sign: "branch should reacts not on jump but on contact after fall, so
    // it throw up not when lion standing on branch nad presing jump, should
    // after press jump normally go up, and bounce after hit surface of
    // branch"). Standing on the grown branch and letting go neither costs him
    // anything nor buys him anything: his own jump at his own `jump_velocity`,
    // and the branch still in its rest state. The 2026-12-03 reading — the
    // jump off it carries the spring — is struck with it, and so is the
    // contact memory that made that ask possible, `Gadget::stood_on`, cited as replaced.
    let mut stood = Lion::new(1400.0, 598.0, props);
    stood.set_temp_ground();
    spring_the_jump(&mut gadget, &object, None, None, &mut stood, &props);
    assert!(stood.speed_down >= 0.0, "standing on it asks nothing");
    let mut leaping = Lion::new(1400.0, 590.0, props);
    leaping.speed_down = -props.jump_velocity;
    spring_the_jump(&mut gadget, &object, None, None, &mut leaping, &props);
    assert_eq!(
        leaping.speed_down, -props.jump_velocity,
        "the jump off it is HIS jump — {lift} px/s is the landing's, not his"
    );
    assert_eq!(gadget.state_index(), 2, "and the branch answers nothing: still `A_WAIT`, not mid-`A_JUMP`");
}

/// THE LEAVES' SHAKE IS THE TOUCH'S OWN ASK (2026-12-04, the user:
/// "first plant (near rihno) should react on touch by animation of
/// moving leafs", and "branches should react on touch using
/// animation"). Like every ask in this engine it answers one named
/// line — here the one AIMED AT `A_SHAKE`. The target names the ask,
/// not the condition: `JBRANCH` keyed its line `K_GEN1` (the same key
/// the can uses on the `A_GROW` line — two asks answered apart, the
/// touch never grows anything) and `TREE` keyed its line `AC_START`,
/// a spelling no key of the level is; both are read from the record
/// that wrote them. A rest state that wrote no `A_SHAKE` line — the
/// seedling, the stump — is asked nothing. `[A_SHAKE]` comes home on
/// the record's own hand-off (`JBRANCH` on its `AC_BREAK_NEXT` break,
/// `TREE` on its `AC_TIME` clock-end) and answers the next brush as
/// the trampoline answers the next landing.
#[test]
fn a_body_touch_asks_a_grown_plants_shake_and_never_its_growth() {
    let object = plant();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).expect("the plant is built");
    assert!(!gadget.shake(&object), "the seedling wrote no `A_SHAKE` line: the touch asks nothing of it");
    assert_eq!(gadget.state_index(), 0, "and the touch started no growth either — that ask stays the can's");

    assert!(gadget.answer(&object, "K_GEN1"), "the pour grows it");
    let grow = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, grow * 2.0);
    let wait = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    gadget.step(&object, wait * 2.0);
    assert!(gadget.held(), "the grown branch holds `A_WAIT`");

    assert!(gadget.shake(&object), "the brush answers `[A_WAIT] A_SHAKE(1)=K_GEN1`");
    assert_eq!(gadget.state_index(), 4, "the leaf rows — not the `A_JUMP` bend, not another growth");
    let shake = rows::object_span_seconds(&object.anims[4], TIME_FEED_SCALE);
    gadget.step(&object, shake * 2.0);
    assert_eq!(gadget.state_index(), 2, "`[A_SHAKE] A_WAIT=AC_BREAK_NEXT` comes home on its own edge");
    gadget.step(&object, wait * 2.0);
    assert!(gadget.held(), "and the branch waits for the next ask");
    assert!(gadget.shake(&object), "the same line answers again — one gesture per brush");
}

#[test]
fn the_rhinos_tree_answers_the_touch_its_own_ac_start_line_names() {
    let object = tree();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).expect("the tree is built");
    assert!(!gadget.shake(&object), "the stump wrote no `A_SHAKE` line");
    assert!(gadget.answer(&object, "K_GEN2"), "the can's water for THIS plant is spelled `K_GEN2`");
    let grow = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, grow * 2.0);
    let wait = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    gadget.step(&object, wait * 2.0);
    assert!(gadget.held(), "the grown tree holds `A_WAIT`");

    assert!(
        gadget.shake(&object),
        "its `[A_WAIT] A_SHAKE(1)=AC_START` line is answered by the touch — the target names the ask, and the engine asks by no key the record did not write"
    );
    assert_eq!(gadget.state_index(), 3, "the leaf rows");
    let shake = rows::object_span_seconds(&object.anims[3], TIME_FEED_SCALE);
    gadget.step(&object, shake * 2.0);
    assert_eq!(
        gadget.state_index(),
        2,
        "`[A_SHAKE] A_WAIT(1)=AC_TIME` — the state's own clock running out is a hand-off this engine follows"
    );
    gadget.step(&object, wait * 2.0);
    assert!(gadget.shake(&object), "and it waits, and answers, again");
}

/// WHERE the brush counts: off the plant's own laid shape. The user's
/// own answer at the fourth report ("branches should react on touch…")
/// was that a landing is NOT this ask — jumping on a grown branch
/// keeps asking its `A_JUMP` bend and throw alone. So a body standing
/// on the shape `lay_grown_plant` laid is `spring_the_jump`'s ground,
/// never a brush of the leaves.
#[test]
fn a_plant_is_brushed_off_its_line_never_while_standing_on_it() {
    let object = plant();
    let props = Tunables::default();
    // The grown picture, as its frame box draws it around the plant's
    // root at (1308,575) — a box the test only needs to be real-sized.
    let art = (1300.0, 545.0, 1430.0, 625.0);

    let mut on_it = Lion::new(1353.0, 574.0, props);
    on_it.set_temp_ground();
    assert!(
        !plant_body_asks(art, &object.collision, &on_it),
        "standing on the laid line is the trampoline's ground, not a brush"
    );

    let mut brushing = Lion::new(1353.0, 610.0, props);
    brushing.speed_down = 200.0;
    assert!(
        plant_body_asks(art, &object.collision, &brushing),
        "a body in the picture, off its own line, brushes the leaves"
    );

    let mut under = Lion::new(1353.0, 700.0, props);
    under.set_temp_ground();
    assert!(!plant_body_asks(art, &object.collision, &under), "a walk beneath the picture asks nothing");
    assert!(
        !plant_body_asks(art, &object.collision, &Lion::new(1500.0, 574.0, props)),
        "nor does a body wide of the picture"
    );
}

/// One brush, one gesture — the palm's edge law now holds the plant
/// too: walking along under a branch is one contact, and its leaves
/// move once, not every tick the body overlaps the art.
#[test]
fn one_brush_of_a_plant_is_exactly_one_shake() {
    let object = plant();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.contact(&object, true), "entering contact fires");
    assert!(!gadget.contact(&object, true), "staying in contact never re-arms the leaves");
    assert!(!gadget.contact(&object, false));
    assert!(gadget.contact(&object, true), "a new brush fires again");
}
