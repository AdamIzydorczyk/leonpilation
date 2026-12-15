use super::*;
use crate::lion::ClimbZone;
use crate::lion::StepInput;
use crate::terrain::{Terrain, Wall};
use crate::tunables::Tunables;

// A box like the stowed ladder's art at (180, 510).
const LADDER: (f32, f32, f32, f32) = (190.0, 512.0, 232.0, 560.0);
use ll_format::manifest::{ObjectAnim, PointI32};

// How many wall faces the terrain is standing — the count half of the
// face-law questions, beside the question of which ones stand.
fn face_count(terrain: &Terrain) -> usize {
    terrain.wall_faces().count()
}

fn anim(state: &str, gate: Option<&str>, trans: &[(&str, &str)], tl: Vec<(usize, u32, bool)>) -> ObjectAnim {
    ObjectAnim {
        state: state.into(),
        sheet: "drab".into(),
        frame: tl.first().map_or(0, |(frame, _, _)| *frame as u32),
        mirrored: false,
        timeline: tl,
        atc: Vec::new(),
        contact: None,
        // The level's own word for what this state sounds like; these
        // fixtures are about the body, not the sound.
        sound: None,
        // The `time=` word is the box's own open-for; these fixtures are
        // about the body. (The schema fixture pins it below.)
        time: None,
        signals: Vec::new(),
        loops: Vec::new(),
        launch: Vec::new(),
        by_x: false,
        solid: None,
        gate: gate.map(str::to_string),
        transitions: trans.iter().map(|(state, condition)| (state.to_string(), condition.to_string())).collect(),
        physics: None,
    }
}

fn ladder() -> PlacedObject {
    PlacedObject {
        kind: "DRABINKA".into(),
        pos: PointI32 { left: 180, top: 510 },
        raw: false,
        collision: Vec::new(),
        anims: vec![
            anim("A_UP", Some("K_GEN1"), &[("A_DROP", "K_GEN1")], vec![(0, 0, false)]),
            anim("A_DROP", None, &[("A_DOWN", "AC_BREAK_NEXT")], (1..=9).map(|frame| (frame, 400, false)).collect()),
            anim("A_DOWN", Some("K_NEVER"), &[], vec![(10, 0, false)]),
        ],
        bounds: None,
        scope: vec![],
        damage: None,
        energy: None,
        power: None,
        sound: None,
        physics: None,
        group: None,
        attached_to: None,
        plane: None,
        params: vec![],
        lions_own: false,
    }
}

fn catapult() -> PlacedObject {
    PlacedObject {
        kind: "KATAPULT".into(),
        ..{
            let mut ladder = ladder();
            ladder.anims = vec![anim(
                "A_RUN",
                Some("K_GEN1"),
                &[],
                (0..10).map(|frame| (frame, if frame == 0 { 0 } else { 300 }, false)).collect(),
            )];
            ladder
        }
    }
}

/// A PALMA: one gated sway state (the real one is `A_RUN` with
/// gate `K_GEN1`, no transitions — a pure spring machine).
fn palm() -> PlacedObject {
    PlacedObject {
        kind: "PALMA".into(),
        ..{
            let mut ladder = ladder();
            ladder.anims = vec![anim("A_RUN", Some("K_GEN1"), &[], (0..14).map(|frame| (frame, 200, false)).collect())];
            ladder
        }
    }
}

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

/// ZARIA.02's other shape of a wound machine, verbatim from its own
/// records (`JBRANCHL.MOV`, block ZARIA.02): no `WAIT` row — the
/// rest state's only start is keyed on the transition itself
/// (`[A_IDLE] A_GROW(1)=K_GEN1`), and the grown shape carries the
/// authored platform (`collide=0,0;45,-1;105,30;`).
fn plant() -> PlacedObject {
    PlacedObject {
        kind: "JBRANCH".into(),
        ..{
            let mut object = ladder();
            object.pos = PointI32 { left: 1308, top: 575 };
            object.collision = vec![
                PointI32 { left: 1308, top: 575 },
                PointI32 { left: 1353, top: 574 },
                PointI32 { left: 1413, top: 605 },
            ];
            object.anims = vec![
                anim("A_IDLE", None, &[("A_GROW", "K_GEN1")], vec![(0, 100, false)]),
                anim(
                    "A_GROW",
                    None,
                    &[("A_WAIT", "AC_BREAK_NEXT")],
                    (1..=5).map(|frame| (frame, 500, false)).collect(),
                ),
                anim("A_WAIT", None, &[("A_SHAKE", "K_GEN1"), ("A_JUMP", "K_GEN2")], vec![(5, 100, false)]),
                anim(
                    "A_JUMP",
                    None,
                    &[("A_WAIT", "AC_BREAK_NEXT")],
                    (6..=13).map(|frame| (frame, 100, false)).collect(),
                ),
                anim(
                    "A_SHAKE",
                    None,
                    &[("A_WAIT", "K_GEN1"), ("A_WAIT", "AC_BREAK_NEXT")],
                    ([(6, 500), (7, 500), (8, 500), (7, 500), (6, 500), (7, 500), (6, 500)])
                        .map(|(frame, ms)| (frame, ms, false))
                        .to_vec(),
                ),
            ];
            object
        }
    }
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

/// ZARIA.02's rope at (490,230), as its record reads: no `WAIT`
/// line, three gestures keyed to the level's three conditions on
/// the rest state, each six rows ending `AC_BREAK_NEXT` back to the
/// rest, and the drawn line carried in `collision`.
fn rope() -> PlacedObject {
    PlacedObject {
        kind: "JROPE".into(),
        ..{
            let mut object = ladder();
            object.pos = PointI32 { left: 490, top: 230 };
            object.collision = vec![PointI32 { left: 490, top: 235 }, PointI32 { left: 695, top: 230 }];
            let rows = || (1..=6).map(|frame| (frame, if frame <= 3 { 150 } else { 200 }, false)).collect();
            object.anims = vec![
                anim(
                    "A_IDLE",
                    None,
                    &[("A_JUMP1", "K_GEN1"), ("A_JUMP2", "K_GEN2"), ("A_JUMP3", "K_GEN3")],
                    vec![(0, 100, false), (0, 100, false)],
                ),
                anim("A_JUMP1", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                anim("A_JUMP2", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                anim("A_JUMP3", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
            ];
            object
        }
    }
}

/// The ask, up to the tick it lands: a body at `x` CROSSING the
/// rope's line with fall on him. `from_placed` at rest, one step
/// with his feet above the line (which asks nothing at any x), then
/// the crossing. `bend_middle` is where this fixture's picture
/// bends; x=500 and x=620 are its ties, where nothing bends.
fn crosses_the_line(object: &PlacedObject, across: f32, props: &Tunables) -> (Gadget, Lion) {
    let mut gadget = Gadget::from_placed(0, object, *props).expect("the rope is built");
    let mut lion = Lion::new(across, 210.0, *props);
    lion.speed_down = 400.0;
    spring_the_rope(&mut gadget, object, None, &mut lion, props);
    assert_eq!(gadget.state_index(), 0, "a body ABOVE the line is never the ask");
    lion.foot_line = 236.0;
    spring_the_rope(&mut gadget, object, None, &mut lion, props);
    (gadget, lion)
}

/// THE ROPED SPRING (the user, 2026-12-04: "line on the top should
/// work like trampoline, throw lion up sync with animation"). The
/// landing on the middle of the line asks `[A_IDLE] A_JUMP2(1)=
/// K_GEN2`; the rope keeps the lion on its line through the sag,
/// and the impulse arrives ON THE RECOIL ROW of its own gesture —
/// the row its art draws the head above the anchor — never before
/// it. Then the gesture re-arms on its own `AC_BREAK_NEXT`.
#[test]
fn the_rope_throws_the_lion_that_falls_on_the_middle_of_its_line() {
    let object = rope();
    assert!(is_gadget(&object), "the keyed `[A_IDLE] A_JUMP2(1)=K_GEN2` is the same winding-up");
    let props = Tunables::default();
    assert!(
        Gadget::from_placed(0, &object, props).is_some_and(|gadget| gadget.held()),
        "its rest frame holds behind the keyed starts"
    );

    // The ask is a body CROSSING the line with fall on him: above
    // the line nothing was asked, and the crossing reaches `A_JUMP2`.
    let across = bend_middle(&object, &props);
    let (mut gadget, mut lion) = crosses_the_line(&object, across, &props);
    assert_eq!(gadget.state_index(), 2, "the crossing asks `[A_IDLE] A_JUMP2(1)=K_GEN2`");
    assert!(gadget.winding(), "and the rope takes him: the throw waits for its own art");
    let surface_line = line_under(&object.collision, across, line_runs_to(&object.collision, props.spring_stop))
        .expect("the line is under him")
        .0;
    assert!(
        (lion.foot_line - surface_line).abs() < 0.01 && lion.speed_down == 0.0,
        "held on the line, not thrown on the landing tick"
    );

    // The rows play: through the bend nothing throws, and the
    // release lands on the record's own recoil row (row 5 of six).
    let sag: f32 = object.anims[2].timeline[..4].iter().map(|(_, delay, _)| row_seconds(*delay, TIME_FEED_SCALE)).sum();
    let recoil = row_seconds(200, TIME_FEED_SCALE);
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    let mut thrown_at = None;
    let mut clock = 0.0;
    while clock < cycle + PHYS_DT {
        gadget.step(&object, PHYS_DT);
        clock += PHYS_DT;
        if clock < sag {
            assert!(!gadget.take_fling(), "no throw while the line is still bending under him");
        }
        if gadget.take_fling() && thrown_at.is_none() {
            rope_throw(&gadget, &object, None, &mut lion, &props);
            thrown_at = Some(clock);
        }
    }
    let at = thrown_at.expect("the gesture throws once");
    assert!(
        (sag - PHYS_DT..sag + recoil + PHYS_DT).contains(&at),
        "let go on its recoil row, within the tick the clock steps at: {at:.3} s into a {cycle:.3} s cycle"
    );
    let lift = props.rope_bounce;
    assert_eq!(lion.speed_down, -lift, "and the throw is the rope's own bump at {lift} px/s");

    // The gesture ends back at the rest, so a rope that has thrown
    // is waiting for the next body — a trampoline re-arms.
    gadget.step(&object, cycle * 2.0);
    assert_eq!(gadget.state_index(), 0, "`A_JUMP2` → `A_IDLE` on its own `AC_BREAK_NEXT` row");
    assert!(gadget.held(), "and holds its rest frame for the next ask");
}

/// The rope mid-throw: the fixture crossed, was taken, and was run
/// through its own gesture to the impulse — the lion leaves it at
/// his feet on the line, going up at the rope's bump.
fn rope_mid_throw(object: &PlacedObject, props: &Tunables) -> (Gadget, Lion) {
    let (mut gadget, mut lion) = crosses_the_line(object, bend_middle(object, props), props);
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    for _ in 0..(cycle / PHYS_DT) as u32 + 2 {
        gadget.step(object, PHYS_DT);
        if gadget.take_fling() {
            rope_throw(&gadget, object, None, &mut lion, props);
            break;
        }
    }
    (gadget, lion)
}

/// ZARIA.02's OWN surface under its rope — what a body the line lets
/// go falls onto. The level wrote it: `(520,433)…(682,446)`.
fn floor_under_rope() -> Vec<PointI32> {
    vec![
        PointI32 { left: 520, top: 433 },
        PointI32 { left: 545, top: 430 },
        PointI32 { left: 566, top: 434 },
        PointI32 { left: 596, top: 444 },
        PointI32 { left: 682, top: 446 },
    ]
}

/// The part of the fixture rope's line that answers, in world x:
/// what `spring_start`..`spring_stop` covers of it. This is derived,
/// never typed: `the_ropes_spring_span_is_what_its_art_draws` below
/// is what ties it to the picture.
fn bouncable(object: &PlacedObject, props: &Tunables) -> std::ops::RangeInclusive<f32> {
    let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
    (left_edge + props.spring_start * (right_edge - left_edge))
        ..=(left_edge + props.spring_stop * (right_edge - left_edge))
}

/// The middle of that part of the line — where a run on the rope
/// starts, and what the fixtures cross it at.
fn bend_middle(object: &PlacedObject, props: &Tunables) -> f32 {
    let bounce = bouncable(object, props);
    (bounce.start() + bounce.end()) * 0.5
}

/// One physics tick in the order the engine runs it (`Game::frame`):
/// the body first, then the machines it stands among. Answers whether
/// the rope took him on this tick.
fn step_together(
    lion: &mut Lion,
    input: &StepInput,
    terrain: &Terrain,
    gadget: &mut Gadget,
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    props: &Tunables,
) -> bool {
    lion.step(input, terrain, 2240.0);
    let was = gadget.winding();
    gadget.step(object, PHYS_DT);
    if gadget.take_fling() {
        rope_throw(gadget, object, art, lion, props);
    } else if gadget.winding() {
        carry_on_rope(gadget, object, art, lion, props);
    } else {
        spring_the_rope(gadget, object, art, lion, props);
    }
    gadget.winding() && !was
}

/// What a run on the rope IS: the engine's own loop, `Lion::step`
/// with `input` held, the rope answering in the engine's own order,
/// over the ground the level wrote under it. Starts from the throw.
struct RopeRun {
    /// Where the line took him, in order — first the throw he starts
    /// from, then every further taking.
    caught: Vec<f32>,
    /// The highest point above the line any of it carried.
    apex: f32,
    /// Where the level's own ground caught him, `None` if the run
    /// never ended.
    floor: Option<f32>,
}

fn run_on_rope(
    object: &PlacedObject,
    art: Option<&crate::rope_art::RopeArt>,
    props: &Tunables,
    input: &StepInput,
) -> RopeRun {
    let (mut gadget, mut lion) = rope_mid_throw(object, props);
    let terrain = Terrain::from_polylines(&[floor_under_rope()], 600.0);
    let surface_line = line_under(&object.collision, lion.centre, line_runs_to(&object.collision, props.spring_stop))
        .expect("the line is under him")
        .0;
    let mut run = RopeRun { caught: vec![lion.centre], apex: 0.0, floor: None };
    for _ in 0..(12.0 / PHYS_DT) as u32 {
        if step_together(&mut lion, input, &terrain, &mut gadget, object, art, props) {
            run.caught.push(lion.centre);
        }
        run.apex = run.apex.max(surface_line - lion.foot_line);
        if lion.on_level_ground() {
            run.floor = Some(lion.foot_line);
            break;
        }
    }
    run
}

/// THE BUMP IS ALONG THE LINE, AND ITS HOLD IS A SURFACE, NOT A
/// PIN (the user, at this rope: "jumping on rope works only when
/// lion is in place, any move and fall down", and four reports later
/// the other half of it: "when im pressing button forward on rope
/// lion barerly moving forward" / "when lion is bumped up it should
/// works similar like during jump in air"). Both are about the same
/// mechanism and both are now true: the throw carries no sideways
/// speed — `A_JUMP2` is a line bending back up and has no sideways
/// half, so he leaves going straight up (`speed_across == 0` at the recoil
/// row) — and while its rows run his key answers, because what the
/// hold keeps under him is the authored LINE, not the x that took
/// him. Measured here at the engine's clock, from the middle of the
/// bend with a direction held the whole time: he walks 18 px along
/// the line through one hold and is let go at the x he reached
/// (659 → 641 here), with `speed_across == 0`; if he reaches the end of the
/// record's line first the cycle completes into nothing
/// (`rope_throw`'s own word) and the fall takes him.
#[test]
fn the_ropes_bump_is_vertical_and_its_hold_walks_with_him() {
    let object = rope();
    let props = Tunables::default();
    let (mut gadget, mut lion) = crosses_the_line(&object, bend_middle(&object, &props), &props);
    assert!(gadget.winding(), "the bend takes a body with a key on him the same as a still one");
    let caught_at = lion.centre;

    let terrain = Terrain::from_polylines(&[floor_under_rope()], 600.0);
    let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    let mut thrown = None;
    let mut walked: f32 = 0.0;
    for _ in 0..(cycle / PHYS_DT) as u32 + 2 {
        step_together(&mut lion, &walk, &terrain, &mut gadget, &object, None, &props);
        walked = walked.max(caught_at - lion.centre);
        if lion.speed_down < 0.0 {
            thrown = Some((lion.centre, lion.speed_across));
            break;
        }
    }
    assert!(walked >= 10.0, "a held key answered through the hold and moved him {:.0} px along the line", walked);
    let (at, vx) = thrown.expect("the gesture reaches its recoil row while he is still on the line");
    assert!(
        at < caught_at - 10.0,
        "he is let go where he has walked to, not where the line took him: {caught_at:.1} → {at:.1}"
    );
    assert_eq!(vx, 0.0, "the bump carries no sideways speed");
}

/// A LION WALKING ON A ROPE IS CARRIED ALONG IT, AND THE ENDS LET
/// HIM THROUGH (the user, 2026-12-04, several reports at one rope:
/// "jumping on rope works only when lion is in place, any move and
/// fall down", then "as long as index keeps bouncing around middle it
/// shouldnt fall", then "before first knot and after last knot line
/// should be penetrable and lion shouldnt bounce", and last "when im
/// pressing button forward on rope lion barerly moving forward"). At
/// the engine's own clock, over the level's own platform: the bend
/// takes him, his key answers through the hold, the line he was taken
/// on carries him to its end, and there the picture lets him through
/// and the level's ground takes him — the cycle completing into
/// nothing rather than throwing him off. Measured at these numbers:
/// taken at x≈659, thrown up 23 px, and down on the platform the
/// level wrote at y≈435. The tie end is the same law in the other
/// direction; `the_ropes_line_asks_nothing_where_its_picture_is_tied`
/// is that half.
#[test]
fn a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go() {
    let object = rope();
    let props = Tunables::default();
    let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
    let run = run_on_rope(&object, None, &props, &walk);
    let first = *run.caught.first().expect("the bend takes a falling body");
    let (_, at) = line_under(&object.collision, first, line_runs_to(&object.collision, props.spring_stop))
        .expect("the rope's line runs under its own taking");
    assert!(
        (props.spring_start..=props.spring_stop).contains(&at),
        "the taking at x={first:.0} is not on the part of the line that bends"
    );
    assert!(run.apex > 5.0, "the rope threw him: {:.0} px up", run.apex);
    let floor = run.floor.expect("the line ends and the level's own platform is under it — the walk ends on ground");
    assert!(floor > 400.0, "he came down at y={floor:.0}, not on the ground the level wrote under the rope");
}

/// …AND A LION WHO IS NOT WALKING IS NEVER DROPPED (the same second
/// report: "as long as i keeps bouncing around middle it shouldnt
/// fall"). Same loop, no key: the rope takes him, throws him, and
/// its own records re-arm it — the next fall asks it again, at the
/// same place, as long as the run goes on. His air is free now (the
/// 2026-12-04 law, `rope_throw`), and this is what says the free air
/// costs nothing when he asks nothing: standing, he is never dropped.
#[test]
fn a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it() {
    let object = rope();
    let props = Tunables::default();
    let run = run_on_rope(&object, None, &props, &StepInput::default());
    assert!(
        run.caught.len() >= 10,
        "standing on the bend he was taken {} times in twelve seconds — the rope should never let him go",
        run.caught.len()
    );
    assert!(run.floor.is_none(), "the level's ground never took him: y={:?}", run.floor);
}

/// …AND THE BUMP IS UNDER HIS OWN JUMP (the same report: "rope
/// trampoline throw lion to high"). A spring that out-throws a jump
/// is a launch: the player leaves the line instead of staying on it.
#[test]
fn the_ropes_bump_stays_under_his_own_jump() {
    let object = rope();
    let props = Tunables::default();
    let run = run_on_rope(&object, None, &props, &StepInput::default());
    assert!(run.apex > 5.0, "a bump, not a stand: {:.0} px up", run.apex);
    let jump_high = props.jump_velocity * props.jump_velocity / (2.0 * props.gravity_rise);
    assert!(
        run.apex < jump_high,
        "the rope carried him {:.0} px above its line, past the {jump_high:.0} px his own jump reaches",
        run.apex
    );
}

/// THE TIES ARE SILENT (the user, 2026-12-04: "in context o line
/// only middle part of them shoud throw lion, in place when it is
/// scraped, rest of line should not invoke animation and throwing",
/// and in play at the same rope: "before first knot and after last
/// knot line should be penetrable and lion shouldnt bounce"). Where
/// the picture is tied to its anchor, the same fall asks nothing at
/// all: no gesture, no hold, no throw. Where it BENDS it asks — the
/// same line, the same fixture.
#[test]
fn the_ropes_line_asks_nothing_where_its_picture_is_tied() {
    let object = rope();
    let props = Tunables::default();
    let cycle = rows::object_span_seconds(&object.anims[2], TIME_FEED_SCALE);
    let bend = bouncable(&object, &props);
    for across in [500.0, *bend.start() - 3.0] {
        let (mut gadget, mut lion) = crosses_the_line(&object, across, &props);
        for _ in 0..(cycle / PHYS_DT) as u32 + 4 {
            gadget.step(&object, PHYS_DT);
            spring_the_rope(&mut gadget, &object, None, &mut lion, &props);
            if gadget.take_fling() {
                rope_throw(&gadget, &object, None, &mut lion, &props);
            }
        }
        assert_eq!(gadget.state_index(), 0, "the fall at x={across} never asked its `A_JUMP2`");
        assert!(!gadget.winding(), "the fall at x={across} was never caught");
        assert!(lion.speed_down > 0.0, "the fall at x={across} is still falling — the picture let it through");
    }
    // And the bend of the same line does ask it: the ties are a part
    // of the line, not a different rule.
    let (gadget, _) = crosses_the_line(&object, bend_middle(&object, &props), &props);
    assert_eq!(gadget.state_index(), 2, "the bend of the same line asks");
}

/// The level itself, not a hand-written fixture: ZARIA.02's OWN rope
/// and its OWN ground. The bundle is the same cooked input
/// `the_ropes_spring_span_is_what_its_art_draws` already reads, and
/// the same one the accept recipe runs (`assets_cooked/zaria-02`).
fn zaria02() -> ll_format::manifest::Manifest {
    crate::level::cached_manifest("zaria-02")
}

/// The three sheets ZARIA.02's rope draws — decoded, the same bytes
/// `assets::load` hands the renderer. Decoded here by path because a
/// unit test has no window to upload into; the reading they are given
/// to is the load's own, and `the_ropes_surface_is_the_line_its_-
/// picture_draws` is what refuses the two drifting apart.
fn zaria02_sheets(level: &ll_format::manifest::Manifest) -> std::collections::BTreeMap<String, image::RgbaImage> {
    let direction = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let rope = zaria02_rope(level);
    let mut out = std::collections::BTreeMap::new();
    for anim in &rope.anims {
        if out.contains_key(&anim.sheet) {
            continue;
        }
        let Some(sheet) = level.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
            continue;
        };
        out.insert(
            sheet.name.clone(),
            image::open(direction.join(&sheet.png))
                .expect("the cooked rope sheet is an input this repository carries")
                .to_rgba8(),
        );
    }
    out
}

/// Read the level's OWN rope pictures the way the load does.
fn zaria02_rope_art(
    level: &ll_format::manifest::Manifest,
    pixels: &std::collections::BTreeMap<String, image::RgbaImage>,
) -> crate::rope_art::RopeArt {
    crate::rope_art::RopeArt::measure(level, zaria02_rope(level), pixels)
        .expect("ZARIA.02's rope draws a line this engine can stand on")
}

fn zaria02_rope(level: &ll_format::manifest::Manifest) -> &PlacedObject {
    level.objects.iter().find(|object| object.kind == "JROPE").expect("ZARIA.02 places its one JROPE")
}

/// One plant's own grown picture, measured: the sheets its states draw,
/// decoded by path — the same bytes `assets::load` hands the renderer, and
/// `PlantArt::measure` reading them is what `assets::read_plants` does at
/// load. `None` says the load's `warn`: this plant draws no surface this
/// engine can stand on, and its record's line is its ground.
fn plant_picture(level: &ll_format::manifest::Manifest, object: &PlacedObject) -> Option<crate::plant_art::PlantArt> {
    let direction = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let mut pixels = std::collections::BTreeMap::new();
    for anim in &object.anims {
        if pixels.contains_key(&anim.sheet) {
            continue;
        }
        if let Some(sheet) = level.sheets.iter().find(|sheet| sheet.name == anim.sheet) {
            pixels.insert(
                sheet.name.clone(),
                image::open(direction.join(&sheet.png))
                    .expect("the cooked plant sheet is an input this repository carries")
                    .to_rgba8(),
            );
        }
    }
    crate::plant_art::PlantArt::measure(level, object, &pixels)
}

/// ZARIA.02's three `JBRANCH` plants and the surfaces read from their own
/// grown pictures — what the load builds, for the plants this level's routes
/// stand on.
fn zaria02_plants(level: &ll_format::manifest::Manifest) -> Vec<(usize, &PlacedObject, crate::plant_art::PlantArt)> {
    level
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.kind == "JBRANCH")
        .filter_map(|(object_index, object)| plant_picture(level, object).map(|art| (object_index, object, art)))
        .collect()
}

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

/// The height a polyline stands at, at one x — `None` past either end.
fn edge_at(polyline: &[PointI32], across: f32) -> Option<f32> {
    polyline.windows(2).find_map(|edge| {
        let (from_point, to_point) = (edge[0], edge[1]);
        if from_point.left == to_point.left
            || across < from_point.left.min(to_point.left) as f32
            || across > from_point.left.max(to_point.left) as f32
        {
            return None;
        }
        let fraction = (across - from_point.left as f32) / (to_point.left as f32 - from_point.left as f32);
        Some(from_point.top as f32 + (to_point.top as f32 - from_point.top as f32) * fraction)
    })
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

/// Walks a body along whatever his feet are on until he reaches `to_x`, and
/// answers whether he got there without his feet leaving. 1200 ticks is two
/// seconds — further than any of these runs.
fn walk_along(lion: &mut Lion, terrain: &mut Terrain, world_width: f32, dir: i32, to_centre: f32) -> bool {
    for _ in 0..1200 {
        if (dir > 0 && lion.centre >= to_centre) || (dir < 0 && lion.centre <= to_centre) {
            return true;
        }
        let input = StepInput { dir, push: dir, ..StepInput::default() };
        lion.step(&input, terrain, world_width);
        if !lion.grounded() {
            return false;
        }
    }
    false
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

/// Every surface the level wrote — the rope's ties, the platform under
/// the line, the top path on the far side, the slope under it, the
/// valley floor. All of them, because the question is where the run
/// ENDS and that is a question about the whole level, not about one
/// hand-copied platform (`floor_under_rope`, which is that fixture).
fn zaria02_terrain(level: &ll_format::manifest::Manifest) -> Terrain {
    let (world_width, world_height) = (level.level.world_size.width as f32, level.level.world_size.height as f32);
    let ground = level.ground.polylines.clone();
    let walls = [
        Wall { face: 0.0, top: 0.0, bottom: world_height },
        Wall { face: world_width, top: 0.0, bottom: world_height },
    ];
    let mut terrain = Terrain::from_polylines(&ground, world_height);
    terrain.add_walls(&walls);
    terrain
}

/// A chain run on the level's OWN ground: drive `lion` with the
/// script in `script`, step the rope with him, and report where he
/// ends and every x the rope took him.
fn chain_run(
    object: &PlacedObject,
    level: &ll_format::manifest::Manifest,
    art: Option<&crate::rope_art::RopeArt>,
    props: &Tunables,
    script: &[(f32, i32, bool)],
) -> (Vec<f32>, f32, f32, bool) {
    let terrain = zaria02_terrain(level);
    let middle = {
        let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
        left_edge + (props.spring_start + props.spring_stop) * 0.5 * (right_edge - left_edge)
    };
    // He starts in the air above the middle of the bend, as the user
    // described it — standing before the rope, jumping onto its
    // middle — and falls the last metres himself.
    let mut gadget = Gadget::from_placed(0, object, *props).expect("the rope is built");
    let mut lion = Lion::new(middle, 150.0, *props);
    let mut caught = Vec::new();
    for &(seconds, dir, jump_now) in script {
        for index in 0..(seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir,
                push: dir,
                jump_pressed: jump_now && index == 0,
                jump_held: jump_now,
                ..StepInput::default()
            };
            if step_together(&mut lion, &input, &terrain, &mut gadget, object, art, props) {
                caught.push(lion.centre);
            }
        }
    }
    (caught, lion.centre, lion.foot_line, lion.on_level_ground())
}

/// THE CHAIN THE USER ASKED FOR, END TO END (2026-12-04: "lion
/// standing before jump to rope, it jumping to the midle, its bump 3
/// times and on end it is on next side of rope on branch"), and the
/// picture he drew of it a moment later — this rope's own
/// `jrope_bat1` art with a red line at each of its two free knots:
/// "it shows when should be in the middle arrea when lion should jump
/// on rope, it is similar to implemented". So the run is: fall on the
/// middle of the drawn bend, be bumped, hold toward the far side, be
/// bumped along the bend, and leave it at its last knot. Measured at
/// the engine's clock on ZARIA.02's OWN records: the fall asks at
/// x=711, the rope takes him there twice more, and the held direction
/// carries the takings right — 711, 711, 735, 795, the last one just
/// before the second knot where its picture stops sagging; one jump
/// from there and the level's own ground on the far side takes him at
/// x≈1138, y≈270 — the top path it writes as (859,283)…(1145,269),
/// which is the x its `JBRANCH` at (1138,275) stands at. The rope
/// therefore points at that branch: the chain from its middle to the
/// ground under its art is one held direction and one jump. What the
/// run must NOT do is come down on the rope's own tie, or past the
/// second knot while still ON the line — the pins for those are
/// `the_ropes_line_asks_nothing_where_its_picture_is_tied` and
/// `a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go`.
#[test]
fn the_ropes_bend_carries_him_across_to_the_ground_its_branch_stands_on() {
    let level = zaria02();
    let object = zaria02_rope(&level);
    let props = Tunables::default();
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let (caught, across, line, grounded) = chain_run(
        object,
        &level,
        Some(&art),
        &props,
        &[
            (1.2, 0, false), // stand: the bend takes him, again and again
            (1.6, 1, false), // hold toward the far side: the hold walks with him
            (0.4, 0, true),  // and one jump from the last knot, no key on him
            (2.4, 1, false), // …onto the ground past it, where its branch stands
        ],
    );
    assert!(grounded, "the run ends standing, not in the air: ({across:.1},{line:.1})");
    let took: Vec<String> = caught.iter().map(|value| format!("{value:.0}")).collect();
    assert!(
        caught.len() >= 3,
        "the rope took him {} times at [{}] — the chain asked for three bumps",
        caught.len(),
        took.join(", ")
    );
    let (from, to) =
        (line_runs_to(&object.collision, props.spring_start), line_runs_to(&object.collision, props.spring_stop));
    let span = from..=to;
    for taking in &caught {
        assert!(
            span.contains(taking),
            "a taking at x={taking:.0} is outside the part of the rope its picture bends ({from:.0}..{to:.0})"
        );
    }
    assert!(
        caught.last().unwrap() > &caught[0],
        "the bend did not carry him toward the far side: [{}]",
        took.join(", ")
    );
    // The far side, and the branch's own ground: the top path the level
    // wrote — and at this place, since 2026-12-05, the line its own
    // `JBRANCH` at (1138,275) laid during play (`Terrain::support`
    // §claims_at), which is what the branch is standing on. Not the
    // slope under it and not the valley floor.
    let third = level
        .objects
        .iter()
        .find(|object| object.kind == "JBRANCH" && object.pos.left == 1138)
        .expect("its third branch");
    let on_branch_ground =
        feet_exactly_on(top_path(&level), across, line) || feet_exactly_on(&third.collision, across, line);
    assert!(
        on_branch_ground,
        "he came down at ({across:.1},{line:.1}): not on the top path (859..1145) or its plant's line, where the \
         level'sheet `JBRANCH` stands",
    );
    assert!(
        across > 1100.0,
        "he was carried to across={across:.1} — the chain asked for the far side of its second knot",
    );
}

/// The ground ZARIA.02's `JBRANCH` at (1138,275) stands on: the top
/// path its records write from (859,283) to (1145,269).
fn top_path(level: &ll_format::manifest::Manifest) -> &[ll_format::manifest::PointI32] {
    level
        .ground
        .polylines
        .iter()
        .find(|polyline| polyline.first().is_some_and(|first| first.left == 859))
        .expect("ZARIA.02 writes its top path from (859,283)")
}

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

/// WHERE THE PICTURE BENDS IS WHAT THE ART DRAWS (2026-12-04, the
/// user at this rope: "before first knot and after last knot line
/// should be penetrable"). `SPRING_START` is not a typed number: it
/// is what ZARIA.02's own rope art says, so this reads the cooked
/// sheet back. `jrope_bat1` frame 0 is the line AT REST: the record
/// places it at pos (490,230) with `source_anchor` (14,·), so its
/// first column stands at world x=476. The thick blobs in it —
/// columns of ink far deeper than the drawn line's own 5-6 px — are
/// where it is tied and where its segments meet: x≈491-501,
/// 613-623, 799-805, 904-922. The level authored its surface as
/// x=490..695, so the FIRST of those knots stands inside the
/// record's own line, and everything left of it is the tie into the
/// ground polyline that ends at x=495. The part this engine throws
/// from therefore begins at that knot's far edge — and this refuses
/// the constant if either the art or the constant moves.
#[test]
fn the_ropes_spring_span_is_what_its_art_draws() {
    let sheet =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02/sheets/jrope_bat1.png");
    use image::GenericImageView as _;
    let img = image::open(&sheet).expect("the cooked rope sheet is an input this repository carries");
    let frame = image::imageops::crop_imm(&img, 0, 0, 460, 63);
    let deep = |across: u32| (0..63).filter(|line| frame.get_pixel(across, *line).0[3] > 40).count() >= 16;
    let mut blobs: Vec<(u32, u32)> = Vec::new();
    for across in 0..460 {
        if !deep(across) {
            continue;
        }
        match blobs.last_mut() {
            // A knot is read THROUGH the 1-2 px of line between the
            // rows of its wrapping, not as several knots.
            Some(blob) if across <= blob.1 + 4 => blob.1 = across,
            _ => blobs.push((across, across)),
        }
    }
    let knots: Vec<(u32, u32)> = blobs.iter().filter(|blob| blob.1 - blob.0 >= 4).copied().collect();
    assert!(knots.len() >= 3, "the drawn rope's knots are not there to measure: {blobs:?} in {}", sheet.display());
    // The frame's own `source_anchor` is (14,·) at pos (490,230), so
    // column 0 of the picture stands at world x=476.
    let world: Vec<(f32, f32)> =
        knots.iter().map(|(start, end)| (476.0 + *start as f32, 476.0 + *end as f32)).collect();

    // The blob standing ON the record's own first point is not a
    // knot: it is the line tied to the level's ground, whose polyline
    // ends at x=495. The first knot clear of that tie is the
    // boundary of what bends.
    let object = rope();
    let props = Tunables::default();
    let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
    let first_knot =
        world.iter().find(|(start, _)| *start > left_edge + 20.0 && *start < right_edge).copied().unwrap_or_else(
            || {
                panic!(
                    "no knot stands inside the line this level wrote ({left_edge}..{right_edge}): the picture reads {blobs:?} in {}",
                    sheet.display()
                )
            },
        );
    let asked_from = left_edge + props.spring_start * (right_edge - left_edge);
    assert!(
        (asked_from - first_knot.1).abs() <= 3.0,
        "the ask begins at x={asked_from:.1}, but the picture bends only past x={:.1} — its knots moved, or the constant did",
        first_knot.1
    );
    // …and the ask ENDS at the picture's next knot, which stands past the
    // point the record stopped writing (2026-12-04, the user's drawing of
    // this same picture with a red line at each free knot; the law is on
    // `SPRING_STOP` and the reading on `line_under`).
    let asked_to = left_edge + props.spring_stop * (right_edge - left_edge);
    let next_knot = world.iter().find(|(start, _)| *start > right_edge).copied().unwrap_or_else(|| {
        panic!(
            "no knot stands past this level's line end ({right_edge}): the picture reads {blobs:?} in {}",
            sheet.display()
        )
    });
    assert!(
        props.spring_stop > 1.0,
        "the record's line ends INSIDE the drawn sag, so its own far point cannot be the last thing the rope throws from"
    );
    assert!(
        (asked_to - next_knot.0).abs() <= 3.0,
        "the ask ends at x={asked_to:.1}, but the picture stops bending at x={:.1} — its knots moved, or the constant did",
        next_knot.0
    );
}

/// Which state of a rope a key of its rest state leads to — the record
/// writes the key on the rest state's side of the hand-back, so a
/// state never names the key that asks for it.
fn rope_state_for_key(object: &PlacedObject, key: &str) -> usize {
    let target = object.anims[0]
        .transitions
        .iter()
        .find(|(_, written_key)| written_key == key)
        .map(|(props, _)| props.clone())
        .unwrap_or_else(|| panic!("the record writes no key {key}"));
    object
        .anims
        .iter()
        .position(|anim| anim.state == target)
        .unwrap_or_else(|| panic!("the key {key} leads to `{target}`, which this record does not draw"))
}

/// THE SURFACE A ROPE GIVES IS THE LINE ITS OWN PICTURE DRAWS, not the
/// two-point array its record writes (2026-12-04, the user at this rope:
/// "bumping surface shouldnt by flat it should follow the line
/// shape(be lower)"). Measured off ZARIA.02's OWN sheets, at its OWN
/// record: the rest row hangs BELOW the authored line at every x of the
/// bend, and what the engine stands a body on is that drawn line, not
/// the straight one. The numbers are the picture's, asserted as this
/// repository's pin (cross-checked the same day): at across=711 the line the
/// record wrote is y=230 and the rope's art draws its upper edge at
/// y=253, so a lion let fall there must be caught at the picture, ~23 px
/// under the record. `rope_art::surface` is the only reading of it and
/// this pin is what refuses the two drifting apart.
#[test]
fn the_ropes_surface_is_the_line_its_picture_draws() {
    let level = zaria02();
    let object = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let props = Tunables::default();

    // The picture's own numbers first: what its rest row and its deepest
    // row are, against the line the record wrote.
    let (record_line, rest_line, bed_line) = the_pictures_line_hangs_below_the_records(object, &art);

    // The bed gives further still: the deepest row of the format that
    // answers there hangs below the rest line. That row, not a typed
    // sag, is how far a body may be carried down.
    let asked_state = rope_state_for_key(object, deflection_ask(object, Some(&art), 711.0));
    let bed_frame = (0..8usize)
        .max_by_key(|frame| art.row(asked_state, *frame).map_or(0.0, |row| row.at(711.0).unwrap_or(0.0)) as i32)
        .unwrap();
    let deepest_row =
        art.row(asked_state, bed_frame).and_then(|row| row.at(711.0)).expect("the format's deepest row reaches this x");
    assert!(
        (deepest_row - bed_line).abs() <= 0.01,
        "the format `{}` answering x=711 draws its deepest row at y={deepest_row:.0}; the bed read there was line={bed_line:.0}",
        object.anims[asked_state].state
    );

    // And the engine stands a body on THAT line and carries him along
    // it. A lion let fall at the middle of the bend with no key on him:
    // his feet start above the record's line, so only a surface below
    // the picture's rest line can catch him — and where he is caught,
    // and how far he is carried, is that surface, not the record's.
    let mut lion = Lion::new(711.0, rest_line - 3.0, props);
    let mut gadget = Gadget::from_placed(0, object, props).expect("the rope is built");
    spring_the_rope(&mut gadget, object, Some(&art), &mut lion, &props);
    assert!(!gadget.winding(), "a body above the line with no fall on him is never the ask");
    lion.speed_down = 60.0;
    lion.foot_line += 6.0; // six rows of fall, and his feet are through the picture's line
    spring_the_rope(&mut gadget, object, Some(&art), &mut lion, &props);
    assert!(
        gadget.winding(),
        "a body at y={:.0}, above the picture's rest line (y={rest_line:.0}), was not caught by it — the surface is not the picture's",
        lion.foot_line
    );
    assert!(
        (lion.foot_line - rest_line).abs() <= 1.0,
        "the rope caught him at y={:.0}; the picture draws its rest line at y={rest_line:.0} and the record's line is y={record_line:.0}",
        lion.foot_line
    );
    let mut deepest = lion.foot_line;
    for _ in 0..40 {
        carry_on_rope(&mut gadget, object, Some(&art), &mut lion, &props);
        deepest = deepest.max(lion.foot_line);
        gadget.step(object, PHYS_DT);
    }
    assert!(
        (deepest - bed_line).abs() <= 2.0,
        "the hold carried him to y={deepest:.0}; the row this cycle draws is y={bed_line:.0} — the hold is not following the picture"
    );
}

/// Reading the rope's OWN picture against the line its record wrote, at
/// the middle of the bend, and refusing if the picture stopped hanging:
/// returns the record's line, the picture's rest line and the lowest
/// row any of its deflections draws there — all y, at across=711. These are
/// the numbers `the_ropes_surface_is_the_line_its_picture_draws` then
/// asks the engine to stand a body on.
fn the_pictures_line_hangs_below_the_records(object: &PlacedObject, art: &crate::rope_art::RopeArt) -> (f32, f32, f32) {
    let rest = art.row(0, 0).expect("the rope's rest pose is the row its states bend from");
    // Every x the bend answers hangs under the authored line, by the
    // picture's own margin (never less than the 8 px the picture's
    // line-width noise is worth: MIN_BEND).
    let mut lowest = 0.0f32;
    for across in (624..=798).step_by(6) {
        let (authored, _) = line_under(&object.collision, across as f32, f32::INFINITY).expect("inside the line");
        let drawn = rest.at(across as f32).expect("inside the bend");
        assert!(
            drawn > authored + crate::rope_art::MIN_BEND,
            "at x={across} the picture hangs {drawn:.0} and the record's line {authored:.0}: the surface is the record's, not the picture's"
        );
        lowest = lowest.max(drawn - authored);
    }
    let record_line = line_under(&object.collision, 711.0, f32::INFINITY).unwrap().0;
    let rest_line = rest.at(711.0).unwrap();
    let bed_line = (0..object.anims.len())
        .flat_map(|state| (0..8usize).map(move |frame| (state, frame)))
        .filter_map(|(state, frame)| art.row(state, frame).and_then(|row| row.at(711.0)))
        .fold(rest_line, f32::max);
    // The pin's numbers, at the middle of the bend (2026-12-04, off the
    // cooked sheet): the record's line is y=230 there and the rope's own
    // art draws its upper edge at y=253.
    assert!(
        (record_line - 229.6).abs() <= 0.5 && (rest_line - 253.0).abs() <= 1.0,
        "the picture's rest line at across=711 read y={rest_line:.0} (the record's line: y={record_line:.0}) — the sheet or the reading moved"
    );
    assert!(lowest >= 20.0, "the deepest margin off the line is only {lowest:.0} px — the picture stopped hanging");
    assert!(
        bed_line - rest_line >= 20.0,
        "the deepest row this rope draws at across=711 is y={bed_line:.0}, its rest line y={rest_line:.0}: no bed to give"
    );
    (record_line, rest_line, bed_line)
}

fn tree() -> PlacedObject {
    PlacedObject {
        kind: "TREE".into(),
        ..{
            let mut object = ladder();
            object.pos = PointI32 { left: 750, top: 660 };
            object.collision = vec![PointI32 { left: 750, top: 660 }, PointI32 { left: 810, top: 660 }];
            object.anims = vec![
                anim("A_TO_GROW", None, &[("A_GROW", "K_GEN2")], vec![(0, 500, false)]),
                anim(
                    "A_GROW",
                    None,
                    &[("A_WAIT", "AC_BREAK_NEXT")],
                    (1..=8).map(|frame| (frame, 500, false)).collect(),
                ),
                anim("A_WAIT", None, &[("A_SHAKE", "AC_START")], vec![(9, 500, false)]),
                anim(
                    "A_SHAKE",
                    None,
                    &[("A_WAIT", "AC_TIME")],
                    vec![(10, 500, false), (11, 500, false), (12, 500, false), (9, 500, false)],
                ),
            ];
            object
        }
    }
}

/// THE THREE FORMATS ARE NOT ONE FORMAT — which of them answers is
/// decided by where he landed (2026-12-04, the same words: "in cooked
/// graphic there are 3 rope deflection formats that should be different
/// dependly of possition"). ZARIA.02 draws the same gesture at three
/// places in the bend and its record gives the three states three keys
/// with identical row timelines, so this choice cannot change any cycle
/// timing — it only chooses which picture the cycle draws. What the
/// engine asks for is the format whose drawn bend stands nearest the
/// landing, never a left-to-right order the art does not have.
#[test]
fn the_ropes_three_deflections_answer_three_places() {
    let level = zaria02();
    let object = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);

    // The three states of this level's rope, found by their keys, not
    // by index: index 1 of `anims` is `A_DEAD` here.

    let asked_by = |key: &str| (rope_state_for_key(object, key), key.to_string());
    let left = asked_by("K_GEN3");
    let middle = asked_by("K_GEN2");
    let right = asked_by("K_GEN1");
    assert_ne!(left.0, middle.0);
    assert_ne!(middle.0, right.0);

    // Each is the answer where its own bend stands, and nowhere else:
    // its sheet's deepest row bends at `bend(...)`, and that x is what
    // asks for it.
    for (across, state) in [(640.0f32, left.0), (712.0, middle.0), (770.0, right.0)] {
        let asked = deflection_ask(object, Some(&art), across);
        assert_eq!(
            Some(asked),
            Some(
                object.anims[0]
                    .transitions
                    .iter()
                    .find(|(props, _)| *props == object.anims[state].state)
                    .map(|(_, written_key)| written_key.as_str())
                    .unwrap()
            ),
            "at x={across} the engine asks {asked} — the format whose bend stands there draws state {state} (`{}`), bend {:?}",
            object.anims[state].state,
            art.bend(state)
        );
    }
    assert_ne!(deflection_ask(object, Some(&art), 640.0), deflection_ask(object, Some(&art), 770.0));
    assert_ne!(deflection_ask(object, Some(&art), 712.0), deflection_ask(object, Some(&art), 770.0));

    // The choice cannot move a cycle: the three rows are one timeline
    // and all three hands.
    let timeline = |index: usize| object.anims[index].timeline.clone();
    assert_eq!(timeline(left.0), timeline(middle.0));
    assert_eq!(timeline(middle.0), timeline(right.0));
    for index in [left.0, middle.0, right.0] {
        assert_eq!(
            object.anims[index].transitions.len(),
            1,
            "state {} hands back more than one way",
            object.anims[index].state
        );
        assert_eq!(
            object.anims[index].transitions[0].0, "A_IDLE",
            "state {} does not hand back to the rest state",
            object.anims[index].state
        );
    }

    // No art, no choice: the one key the level's second state answers.
    assert_eq!(deflection_ask(object, None, 712.0), "K_GEN2");
}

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

/// The exact-geometry reading — 2 px — the pins ask a fixture's line with.
/// The engine asks its two plant questions with the walking question, one
/// step (`crate::lion::STEP_TOL`); a pin that says "his feet are AT this
/// line" says it exactly.
fn feet_exactly_on(poly: &[PointI32], across: f32, line: f32) -> bool {
    feet_on_polyline(poly, across, line, 2.0)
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

#[test]
fn ladder_holds_until_touch_then_unrolls_and_parks_extended() {
    let object = ladder();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.held());
    assert_eq!(gadget.current_frame(&object).0, 0, "stowed frame while gated");

    assert!(gadget.touch(&object), "the ladder starts unrolling on contact");
    assert!(!gadget.held(), "A_UP -> A_DROP on K_GEN1");

    // Unroll plays at the row-clock scale (9 x 400 units / 4).
    let total = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    gadget.step(&object, total * 0.5);
    assert!(gadget.current_frame(&object).0 > 0, "mid-unroll frames advance");
    gadget.step(&object, total);
    assert!(gadget.held(), "A_DOWN gate (K_NEVER) parks it");
    assert_eq!(gadget.current_frame(&object).0, 10, "holds the fully extended frame");
    // Parked forever: touching does nothing.
    for _ in 0..3 {
        assert!(!gadget.touch(&object), "K_NEVER parks forever");
    }
    assert_eq!(gadget.current_frame(&object).0, 10);
}

/// The ladder's drop is not a thing this engine could name its way to:
/// `drab.wav` is row 6 of the level's list and nothing is called
/// `drab`, so no name law reached it and the ladder fell silent. Its
/// own `[A_DROP]` says it, at its SECOND row — one row in is where the
/// ladder has actually started to move.
#[test]
fn the_ladder_is_heard_where_its_own_drop_asks_it() {
    const DT: f32 = 1.0 / 120.0;
    let mut object = ladder();
    object.anims[1].sound = Some((6, vec![1]));
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.touch(&object), "the ladder starts unrolling on contact");
    assert_eq!(gadget.state_index(), 1, "its `A_DROP` rows are what play");
    assert_eq!(gadget.just_asked(), None, "nothing is asked before its row comes");
    let mut asked = Vec::new();
    for tick in 0..200_u32 {
        gadget.step(&object, DT);
        if let Some(row) = gadget.just_asked() {
            asked.push((tick, row));
        }
    }
    assert_eq!(asked.len(), 1, "one drop, one ask — not one per tick");
    let (tick, row) = asked[0];
    assert_eq!(row, 6, "`drab.wav`, the row its `[A_DROP]` names");
    let at = f64::from(tick + 1) / 120.0; // the clock of the step that asked it
    // The word rides the picture, and this picture runs at the
    // engine's let-down feed (`LETDOWN_SPEEDUP`): the second row of
    // nine 400 ms rows is 0.1 s on the ÷4 clock, and on the
    // let-down's own clock it is half that.
    let row2 = 400.0 / 4_000.0 / f64::from(Tunables::default().letdown_speedup);
    assert!(
        (row2 - 0.01..row2 + 0.01).contains(&at),
        "at its second row of nine 400 ms rows, at the let-down's own feed: \
         tick {tick} is {at:.3} sheet in, its second row is at {row2:.3} sheet"
    );
}

/// THE LET-DOWN RUNS ON THE ENGINE'S CLOCK (the user, 2026-12-04:
/// "ladder near sep have little lag since ladder roll down"). The
/// record's `[A_DROP]` rows — nine of them here, as in `DRAB.MOV` —
/// are the picture of a ladder coming down to a lion; the wait they
/// impose before anything is climbable is the complaint. The engine
/// re-clocks that one state: same frames, same order, same sound
/// row, in `1 / letdown_speedup` of the record's time — and the
/// park still lands on the LAST row, because that is the extended
/// art the rung column is.
#[test]
fn the_let_down_parks_on_the_records_last_row_at_the_engines_feed() {
    const DT: f32 = 1.0 / 120.0;
    let object = ladder();
    let props = Tunables::default();
    let record = rows::object_span_seconds(&object.anims[1], TIME_FEED_SCALE);
    let mut gadget = Gadget::from_placed(0, &object, props).unwrap();
    assert!(gadget.touch(&object), "the ask starts the let-down");
    let mut drawn = Vec::new();
    let mut parked_at = None;
    for tick in 0..(record / DT) as u32 + 20 {
        gadget.step(&object, DT);
        drawn.push(gadget.current_frame(&object).0);
        if gadget.parked(&object) {
            parked_at = Some(f64::from(tick) * f64::from(DT));
            break;
        }
    }
    let at = parked_at.expect("the let-down ends at its park");
    let want = f64::from(record / props.letdown_speedup);
    assert!(
        (want - f64::from(DT)..=want + f64::from(DT)).contains(&at),
        "parked at {at:.3} s against the record's {want:.3} s"
    );
    let rows = object.anims[1].timeline.len();
    for frame in 1..=rows {
        assert!(drawn.contains(&frame), "row {frame} of the let-down was skipped: its picture is not the record's");
    }
    assert_eq!(gadget.current_frame(&object).0, rows + 1, "and it holds the fully extended frame it always held");
}

/// The plant asks its own row too — and this is the level replacing an
/// ENGINE READING: the fling used to be answered by name (`katapult`
/// for the class `KATAPULT`) at the impulse, while `[A_RUN]` asks row
/// 3 at its SEVENTH row of ten, on the whip, before the lion is let
/// go. The same row, at the level's second.
#[test]
fn the_catapult_asks_its_own_row_on_the_whip_not_at_the_impulse() {
    const DT: f32 = 1.0 / 120.0;
    let mut object = catapult();
    object.anims[0].sound = Some((3, vec![6]));
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.touch(&object), "the plant starts its gesture");
    let total = f64::from(rows::object_span_seconds(&object.anims[0], TIME_FEED_SCALE));
    let mut asked = None;
    let mut flung_at = None;
    for tick in 0..200_u32 {
        gadget.step(&object, DT);
        if let Some(row) = gadget.just_asked() {
            assert!(asked.is_none(), "one cycle, one ask");
            asked = Some((tick, row));
        }
        if gadget.take_fling() && flung_at.is_none() {
            flung_at = Some(tick);
        }
    }
    let (tick, row) = asked.expect("the plant asks for its own row");
    assert_eq!(row, 3, "`katapult.wav`, the row its `[A_RUN]` names");
    let at = f64::from(tick) / 120.0;
    assert!(
        (0.36..0.45).contains(&at),
        "at its seventh row, which is {:.2} of its 0.68 s of rows: \
         tick {tick} is {at:.3} sheet in",
        at / total
    );
    let fling = flung_at.expect("and it does throw");
    assert!(
        tick < fling,
        "the whip is heard before the impulse: ask tick {tick}, \
         fling tick {fling}"
    );
}

#[test]
fn catapult_cocks_full_gesture_and_throws_at_its_end() {
    let object = catapult();
    let mut gadget = Gadget::from_placed(0, &object, Tunables::default()).unwrap();
    assert!(gadget.held());
    assert!(gadget.touch(&object), "the cat fires on contact…");
    assert!(gadget.winding(), "…but cocks first: no impulse yet");
    assert!(!gadget.take_fling());
    let total = rows::object_span_seconds(&object.anims[0], TIME_FEED_SCALE);
    gadget.step(&object, total * 0.7);
    assert!(gadget.winding(), "still through the bend: hold");
    assert!(!gadget.take_fling(), "no launch during the bend");
    gadget.step(&object, total * 0.15);
    assert!(gadget.take_fling(), "the impulse rides the upswing, before the settle");
    assert!(!gadget.take_fling(), "once only");
    gadget.step(&object, total);
    assert!(gadget.held(), "no transitions: the one-shot re-arms at rest");
    assert_eq!(gadget.current_frame(&object).0, 0);
    assert!(gadget.touch(&object), "and fires again — it is a trampoline");
}

/// A sky with no level in it: nothing under anything. The family tests
/// that are only about a body and an art box ask against this; the
/// ladder's own pins ask against the ground the level really puts
/// under it, because that ground is what the law reads.
fn no_ground() -> Terrain {
    Terrain::from_polylines(&[], 700.0)
}

fn lion_on_ladder() -> Lion {
    Lion::new(210.0, 540.0, Tunables::default())
}
#[test]
fn a_body_that_never_meets_the_ladder_asks_nothing() {
    // Short of it from below, or level with it past the side: the
    // geometry is the whole rule, and no amount of movement turns a
    // miss into an ask.
    let under = Lion::new(210.0, 620.0, Tunables::default());
    assert!(!gadget_touches("DRABINKA", LADDER, &under, &no_ground()), "feet 60 px past its bottom: nothing");
    let past = Lion::new(330.0, 536.0, Tunables::default());
    assert!(!gadget_touches("DRABINKA", LADDER, &past, &no_ground()), "beside it, past the slack: nothing");

    // The SEP ladder from the platform under it: standing on that
    // ledge leaves him 89 px short of the stowed bundle, and the
    // engine does not reach for him.
    let mut standing = Lion::new(210.0, 384.0, Tunables::default());
    standing.set_temp_ground();
    assert!(!gadget_touches("DRABINKA", SEP_LADDER, &standing, &no_ground()));
}

#[test]
fn the_jump_from_the_platform_below_rolls_down_the_ladder_under_the_sep() {
    let level = zaria02();
    let ground = zaria02_terrain(&level);
    // The user's route, and the level's geometry agrees (2026-12-04:
    // "ladder should roll down by jump from platform below in case of
    // ladder below sep"): the held jump from the ledge at 384 carries
    // his feet to 271 — the apex this build measures, 113 px — inside
    // the bundle at (190,247)-(295). That is the ask; and once the
    // ladder has come down to 339 the same platform is inside its
    // rungs.
    let mut reaching = Lion::new(210.0, 271.0, Tunables::default());
    reaching.speed_down = -20.0;
    assert!(gadget_touches("DRABINKA", SEP_LADDER, &reaching, &ground));
    let grip = Lion::new(210.0, 384.0, Tunables::default());
    let zone = ClimbZone {
        left: SEP_LADDER_DOWN.0,
        right: SEP_LADDER_DOWN.2,
        top: SEP_LADDER_DOWN.1,
        bottom: SEP_LADDER_DOWN.3,
        rope: false,
    };
    assert!(in_reach(&grip, &zone), "and the ladder that came down is grippable from the platform that asked it");
}

#[test]
fn a_lion_standing_at_its_foot_pulls_it_down() {
    let level = zaria02();
    let ground = zaria02_terrain(&level);
    // The same test at the height the ladder hangs: ZARIA.02's one at
    // (1350,505) is stowed across the walkway at 569, so standing on
    // that walkway is the ask (the first report of this, the same
    // day: "ladder near sep still not roll down on touch"). The across is on
    // the level's own line: the walkway runs to 1361, and the ground a
    // body stands on is what the ask reads (`the_ladder_across_the_
    // walkway_is_not_asked_from_the_valley_floor_under_it`).
    let mut lion = Lion::new(1350.0, 569.0, Tunables::default());
    lion.set_temp_ground();
    assert!(lion.grounded());
    assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &lion, &ground));

    // And the plain body contact at a ladder hung to walking height.
    let mut at_foot = lion_on_ladder();
    at_foot.set_temp_ground();
    assert!(gadget_touches("DRABINKA", LADDER, &at_foot, &no_ground()));
}

// ZARIA.02's ladder under the SEP's ledge, at the placement the level
// writes (180,245): the rest frame of `drabinka_drabk` (42x48,
// `source_anchor (-10,-2)`) is the bundle its stowed art draws, and
// its parked frame — `A_DOWN`, frame 10, 42x92 — the column it hangs.
// The ground the level puts under it is the line (117,384)…(456,399).
const SEP_LADDER: (f32, f32, f32, f32) = (190.0, 247.0, 232.0, 295.0);
const SEP_LADDER_DOWN: (f32, f32, f32, f32) = (192.0, 247.0, 234.0, 339.0);
// The other one, (1350,505), hung from the edge of the upper terrace:
// stowed (1360,507)-(1402,555), and to 675 once down — across the
// walkway the level puts at (1294,569)-(1361,569).
const TERRACE_LADDER: (f32, f32, f32, f32) = (1360.0, 507.0, 1402.0, 555.0);

// The third one, (1590,490), hung from the ridge `(1368,513)…
// (1656,509)` behind the snake at (2050,450): the same rest frame of
// `drabinka_drabk` at that `pos` is the stowed bundle it draws, and
// the level's valley floor under it is `(1596,687)…(2289,691)`.
const SNAKE_LADDER: (f32, f32, f32, f32) = (1600.0, 492.0, 1642.0, 540.0);
#[test]
fn the_ladder_behind_the_snake_is_asked_from_the_ridge_it_hangs_from() {
    // 2026-12-05, the user: "ladder behind snake still fallen on jump
    // from ground". Read off the level's OWN ground: the ridge this
    // ladder hangs onto runs THROUGH its art (y≈494 at its own x),
    // while the nearest surface below its bundle is the valley floor
    // at 687 — 147 px, past the one held jump (`lion::JUMP_APEX_PX`,
    // the measured 113 px, pinned by the jump law's own test) that
    // could reach it. It hangs over a fall: a body under it asks
    // nothing, and only a body at the level it hangs from is answered.
    // ZARIA.02's other two ladders stand 93 px and 14 px above the
    // platforms the level puts under them and answer as the 2026-12-04
    // reports asked ("ladder should roll down by jump from platform
    // below in case of ladder below sep"). Which body may ask with that
    // ground — its own, not any ground under the ladder — is the next
    // test, from the same day's next report.
    let props = Tunables::default();
    let ground = zaria02_terrain(&zaria02());
    // The ground each of the three hangs over, at a body standing on it.
    assert!(
        !stands_on_the_platform_it_hangs_over(SNAKE_LADDER, &Lion::new(1621.0, 687.0, props), &ground),
        "the valley floor stands within one jump under this bundle — the law's reading of the level changed",
    );
    assert!(
        stands_on_the_platform_it_hangs_over(SEP_LADDER, &Lion::new(210.0, 388.0, props), &ground),
        "the level puts its platform 93 px under this one"
    );
    assert!(
        stands_on_the_platform_it_hangs_over(TERRACE_LADDER, &Lion::new(1330.0, 569.0, props), &ground),
        "and the walkway 14 px under that one"
    );

    // The two levels of the level, at this ladder's own x.
    let (_, valley) = ground.surface_below(1621.0, 600.0, 900.0).expect("the level's valley floor");
    let (_, ridge) = ground.surface_below(1621.0, 0.0, 600.0).expect("the ridge it hangs from");
    assert!(valley - SNAKE_LADDER.3 > 113.0, "the valley is {valley:.0} — more than one jump under its bottom");
    for line in [valley, valley - 60.0, valley - 113.0] {
        let mut under = Lion::new(1621.0, line, props);
        under.speed_down = if line > valley - 10.0 { -props.jump_velocity } else { -20.0 };
        assert!(
            !gadget_touches("DRABINKA", SNAKE_LADDER, &under, &ground),
            "a body at ({:.0},{line:.0}) — its own jump off the valley floor — rolled this ladder down",
            under.centre,
        );
    }
    // Met AT the ridge it hangs from, it answers: standing on it, and
    // in its art just off it.
    let standing = Lion::new(1621.0, ridge, props);
    assert!(
        gadget_touches("DRABINKA", SNAKE_LADDER, &standing, &ground),
        "a lion on the ridge at {ridge:.0} is met by it"
    );
    let hop = Lion::new(1621.0, ridge - 40.0, props);
    assert!(gadget_touches("DRABINKA", SNAKE_LADDER, &hop, &ground), "and a body in its art off that ridge");
    // The two routes of 2026-12-04, on the level's own ground: the
    // apex of a jump off the SEP's platform is inside its ladder's
    // art, and standing on the walkway asks the ladder the level
    // hangs across it.
    let (_, plat) = ground.surface_below(210.0, 300.0, 500.0).expect("the platform under the SEP's ladder");
    let sep = Lion::new(210.0, plat - 113.0, props);
    assert!(gadget_touches("DRABINKA", SEP_LADDER, &sep, &ground), "its platform's jump still rolls it down");
    let walk = Lion::new(1350.0, 569.0, props);
    assert!(
        gadget_touches("DRABINKA", TERRACE_LADDER, &walk, &ground),
        "standing on the walkway still pulls its ladder down"
    );
}

/// THE PLATFORM A LADDER HANGS ACROSS IS THE ONE UNDER THE BODY THAT ASKS
/// IT (2026-12-05, the user at the same level: "ladder behind snake still
/// fall down when lion jump to it direction"). Behind the snake at
/// (1190,650) — the snake the level puts beside its watering can, the
/// `GRABOBJ` at (1250,670) — stands the ladder at (1350,505), hung across
/// the walkway `(1294,569)-(1361,569)`. The walkway lies 14 px under the
/// stowed bundle, so 2026-12-04's law answers a lion standing on IT; what
/// that law never said is that a lion anywhere near the ladder answers it.
/// The valley floor under that walkway is 121 px lower again, and a lion
/// jumping off the valley floor is not at the level the ladder hangs
/// across: the level put its route one storey above him. The reading this
/// narrows is the same 2026-12-04 sentence: "the platform below, where the
/// level put one within a jump" is the platform UNDER THE BODY, not any
/// platform under the ladder.
#[test]
fn the_ladder_across_the_walkway_is_not_asked_from_the_valley_floor_under_it() {
    let level = zaria02();
    let ground = zaria02_terrain(&level);
    let props = Tunables::default();
    // The two levels at this ladder's own column: the walkway it hangs
    // across, and the valley floor 121 px under that.
    let (_, walk) = ground.surface_below(1330.0, 500.0, 600.0).expect("the walkway it hangs across");
    let (_, valley) = ground.surface_below(1330.0, 600.0, 800.0).expect("the valley floor under it");
    assert!(valley - walk > 100.0, "the level's two levels here are {:.0} px apart", valley - walk);

    // His held jump off the valley floor carries his feet INTO this ladder's
    // art — the geometry meets him at the apex — and that is what rolled it
    // down. The ground he stands on is what refuses.
    for line in [valley - 80.0, valley - 95.0, valley - 113.0] {
        let mut lion = Lion::new(1380.0, line, props);
        lion.speed_down = -20.0;
        assert!(
            !stands_on_the_platform_it_hangs_over(TERRACE_LADDER, &lion, &ground),
            "the ground under a body at ({:.0},{line:.0}) is its own valley floor, not the walkway",
            lion.centre,
        );
        assert!(
            !gadget_touches("DRABINKA", TERRACE_LADDER, &lion, &ground),
            "a body at ({:.0},{line:.0}) — its own jump off the valley floor — rolled this ladder down",
            lion.centre,
        );
    }
    // The walkway IS the platform it hangs across: standing on it asks, and
    // so does the jump off it — 2026-12-04's route, unchanged. (The x is
    // ON the walkway: the level's line ends at 1361, and a body past its
    // edge stands on nothing.)
    let walk_lion = Lion::new(1350.0, walk, props);
    assert!(stands_on_the_platform_it_hangs_over(TERRACE_LADDER, &walk_lion, &ground));
    assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &walk_lion, &ground));
    let mut hop = Lion::new(1330.0, walk - 60.0, props);
    hop.speed_down = -20.0;
    assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &hop, &ground), "and the jump off that walkway");
}

// A rope box like the stowed LINA's art at (525, 525).
const ROPE: (f32, f32, f32, f32) = (541.0, 532.0, 565.0, 600.0);
#[test]
fn a_jump_tap_asks_the_rope_and_the_ladder_alike() {
    // Both hang over a route and both are asked by tapping them on the
    // way up — one rule for the two climbables. (The ladder's
    // arc-only reading is what this replaces; `gadget_touches` carries
    // the records it overrode.)
    let mut at_rope = Lion::new(550.0, 590.0, Tunables::default());
    at_rope.speed_down = -300.0;
    assert!(!at_rope.launched);
    assert!(gadget_touches("LINA", ROPE, &at_rope, &no_ground()));
    let mut at_ladder = lion_on_ladder();
    at_ladder.speed_down = -300.0;
    assert!(gadget_touches("DRABINKA", LADDER, &at_ladder, &no_ground()));
}
#[test]
fn the_catapult_launch_arc_unrolls_the_ladder_too() {
    let mut lion = lion_on_ladder();
    let props = Tunables::default();
    lion.launch(props.fling_velocity, props.fling_drift_across);
    assert!(lion.launched, "the fling marks the arc");
    assert!(gadget_touches("DRABINKA", LADDER, &lion, &no_ground()));
}
#[test]
fn the_catapult_needs_a_landing_from_above() {
    let cat = (293.0, 566.0, 329.0, 642.0);
    let mut falling = Lion::new(310.0, 580.0, Tunables::default()); // feet just past the top edge
    falling.speed_down = 300.0;
    assert!(gadget_touches("KATAPULT", cat, &falling, &no_ground()));
    let rising = Lion::new(310.0, 580.0, Tunables::default());
    assert!(
        !gadget_touches("KATAPULT", cat, &rising, &no_ground()),
        "running into the plant from the side does nothing"
    );
}

// The mid-map PALMA at (820,435): its unmirrored rest-frame art
// box — the same geometry `gadget_box` yields and the renderer
// draws. (The other two palms are the MIRRORED `palml` variant;
// their boxes live on the other side of `pos`, see the
// mirror test below.)
const PALMA_BOX: (f32, f32, f32, f32) = (826.0, 447.0, 920.0, 551.0);
#[test]
fn the_palm_sway_starts_on_real_contact_not_near_it() {
    // Feet still above the crown: the old 58 px halo would have
    // rustled it already — now nothing happens until he touches.
    let above = Lion::new(873.0, 400.0, Tunables::default());
    assert!(!gadget_touches("PALMA", PALMA_BOX, &above, &no_ground()));
    // Just short of the crown's side: the old 25 px slack would
    // have answered too.
    let beside = Lion::new(960.0, 500.0, Tunables::default());
    assert!(!gadget_touches("PALMA", PALMA_BOX, &beside, &no_ground()));
    // A real brush starts it.
    let brushing = Lion::new(873.0, 460.0, Tunables::default());
    assert!(gadget_touches("PALMA", PALMA_BOX, &brushing, &no_ground()));
}
/// With the backdrops off the ground IS the level, so its lines have
/// to be solid: every step of a slope covered, nothing drawn off the
/// line. One rectangle per endpoint pair — the old draw — turns a
/// slope into a filled block instead.
#[test]
fn ground_lines_are_solid_along_a_slope() {
    let pt = |across: i32, line: i32| ll_format::manifest::PointI32 { left: across, top: line };
    let rects = ground_line_rects(&[vec![pt(0, 100), pt(40, 120), pt(40, 150)]]);
    // Every column of the slope has a cell, and that cell sits on the
    // line it belongs to.
    for across in 0..=40 {
        let cell =
            rects.iter().find(|rect| rect[0] <= across as f32 && rect[0] + rect[2] > across as f32 && rect[3] == 1.0);
        let Some([_, line, ..]) = cell else {
            panic!("gap in the line at x={across}");
        };
        let want = 100.0 + 20.0 * (across as f32 / 40.0);
        assert!((line - want).abs() <= 1.0, "cell at x={across} sits at {line}, off the line ({want})");
    }
    // Same down a vertical run.
    for line in 120..150 {
        assert!(
            rects.iter().any(|rect| rect[2] == 1.0 && rect[1] <= line as f32 && rect[1] + rect[3] > line as f32),
            "gap in the vertical run at y={line}"
        );
    }
    // A flat run stays one rectangle — no need to walk it.
    let flat = ground_line_rects(&[vec![pt(0, 100), pt(300, 100)]]);
    assert_eq!(flat.len(), 1, "an axis-aligned run is one rectangle");
    assert_eq!(flat[0], [0.0, 100.0, 300.0, 1.0]);
}

// ————— THE WALL AND ITS MARKED TARGET (the v0.4 order's C2b) —————

/// ENA.03's bundle: the set piece's faces are its records' art boxes
/// to the pixel, so the pins read the real cooked records, the same
/// input the load takes.
fn ena03_records() -> crate::assets::LevelAssets {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let manifest: ll_format::manifest::Manifest = ron::from_str(
        &std::fs::read_to_string(dir.join("manifest.ron"))
            .expect("the cooked ENA.03 bundle is an input this repository carries"),
    )
    .expect("the cooked manifest reads");
    // The faces this level stands are read from its own sheets, exactly as
    // `assets::load` reads them — the pictures are the law being pinned, so
    // the fixture carries them.
    let wall_pictures = crate::assets::read_walls(&manifest, &dir);
    crate::assets::LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: Default::default(),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures,
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        painted_ground: Default::default(),
    }
}

/// Who owns each of ENA.03's pictures — the face law asks the owner to
/// know which body answers a picture, so the tests ask the same reading
/// the load does.
fn ena03_owners(level: &crate::assets::LevelAssets) -> Vec<crate::level_build::Owner> {
    crate::level_build::ownership(
        &level.manifest.objects,
        crate::level_build::the_air_the_level_authors(&level.manifest),
        crate::level_build::the_water_the_level_authors(&level.manifest),
    )
}

/// THE SET PIECE IS NAMED BY KIND, AND NOTHING ELSE IS CLAIMED WITH IT:
/// the wall's claim is its own gate word, the target's is the family
/// name — its shape (a first state keyed to start) is the same one
/// ZARIA.02's plants write, and shape alone would claim animals and
/// props this engine drives elsewhere. Measured over the whole bundle,
/// exactly these two placements are machines: the `GLAZ` glass face
/// draws `SOLID2` but writes no gate and no keyed line, and the
/// painted `ANIBACK` rocks write nothing an ask answers — neither is
/// claimed, neither stands a face.
#[test]
fn the_wall_and_its_marked_target_are_named_families_the_glass_beside_them_is_not() {
    let level = ena03_records();
    let placed = |kind: &str| {
        level
            .manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .unwrap_or_else(|| panic!("ENA places its {kind} (the records name it)"))
    };
    assert!(
        is_gadget(placed("SKALA")),
        "the crumble-owning wall waits behind its own `K_GEN1` gate: a machine by its record"
    );
    assert!(
        is_gadget(placed("SKALA_A")),
        "the marked target's keyed chain is the second spelling, claimed by the family name"
    );
    assert!(!is_gadget(placed("GLAZ")), "the glass writes a `SOLID` word and no ask — it stays picture");
    assert!(!is_gadget(placed("ANIBACK")), "the painted rocks answer nothing and are nothing");
    // The engine's own machine list, not the shape alone: `KORONA`
    // reads as a machine by shape — its `A_IDLE` really is gated —
    // and `level_build::level_gadgets` already knows that one belongs
    // to `Crown`. What this level arms as machines is the wall, its
    // marked target, and the mount the reins answer (the C4 family).
    // Staying out of that list is not the same as standing nothing: the
    // glass and the painted things own no ask, and the `SOLID2` words
    // they do write stand faces all the same — the face law below owns
    // that half, and it asks the word, not the machine list.
    let air = crate::level_build::the_air_the_level_authors(&level.manifest);
    let owners = crate::level_build::ownership(
        &level.manifest.objects,
        air,
        crate::level_build::the_water_the_level_authors(&level.manifest),
    );
    let claimed = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default())
        .into_iter()
        .map(|gadget| level.manifest.objects[gadget.src_index].kind.to_lowercase())
        .collect::<Vec<_>>();
    assert_eq!(
        claimed,
        vec!["konik", "skala_a", "skala"],
        "the wall, its marked target and the mount are the level's whole machine list — the crown reads as a machine by shape but `level_gadgets` already gives it to `Crown`, and no glass, rock or painted thing appears at all"
    );
}

/// THE WALL STANDS THE FACES ITS STATES WRITE, AND THE FACES FOLLOW
/// THE STATES (the C2b law): `SKALA` at (1896,704) rests on `A_RUN` —
/// a `SOLID2` state whose 138×488 picture hangs at source anchor
/// (89,667), so its box is x=1807..1945, y=37..525. While a wall rock
/// STANDS — any state before the last — its faces are the COLUMN the
/// art frames: two faces from the top of the map to the bottom of the
/// picture (`close_the_column`, the owner's blocking ruling of
/// 2026-12-15, docs/JOURNAL.md — the silhouette's stepped waist used
/// to let a body wrap around it and a 17 px gap to the roof let him
/// rise over it). The EAST line is the art's own outer edge, x=1945;
/// the WEST line is the west edge of the `RBLOK` stair the level stands
/// in front of the wall, x=1563 — the passage as the level draws it
/// closed, not the 138 px the one picture happens to be (`stair_west_-
/// line`, the owner's three blocking lines at this wall of the same
/// day, docs/JOURNAL.md; every stair NO wall stands in still holds
/// nothing). A met bolt answers its gate; the wall then LOOSENS one row
/// of its own standing cycle per bolt — parked at its `A_RUN` rows, the
/// base slab out a little further at every tap and the closed column
/// standing all the while — and only the fifth bolt takes the record's
/// hand-off to `A_DESTROY` (the wider 198×441 crumble, its box
/// x=1815..2013, y=83..524 — its `sample=` row asks `walisie.wav` at
/// its first row, the sound law this engine already runs), and that
/// fall runs with no cut in it (`WALL_CRUMBLE_SHOTS`, the law and its
/// measurement at this art of the same day — pinned by
/// `the_wall_loosens_one_row_per_bolt_until_the_fifth_brings_the_-
/// fall` beside this one). `A_IDLE` — the 324×183 rubble,
/// x=1716..2040, top y=519 — is the terminal picture: it is down, so
/// its own 17 faces stand at the pile's slope (x=1892 at its crown)
/// and at its buried base (x=1716 from y=610), and the passage is open
/// above them. Every boundary swaps exactly the faces of the state it
/// lands on, no face accumulating, none left behind. After the crumble
/// a body at the water's line swims through where the wall stood; at
/// the crown of the rubble pile the body is still stopped, as the
/// picture says it is.
#[test]
fn the_wall_stands_the_faces_its_states_write_and_they_follow_it_state_by_state() {
    let level = ena03_records();
    let rock = level.manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA places its wall");
    let object = &level.manifest.objects[rock];
    let mut gadgets = vec![Gadget::from_placed(rock, object, Tunables::default()).expect("the wall is a machine")];
    let mut terrain =
        Terrain::from_polylines(&level.manifest.ground.polylines, level.manifest.level.world_size.height as f32);
    // Only the machine's half of the face law is under test here, so the
    // owner table says every picture is a machine's: the level's other
    // `SOLID2` pictures (the glass, the coral, the głaz at the wall's
    // foot) belong to no machine in that table and are armed nowhere, and
    // the faces below are the wall's alone. `the_solid_word_stands_faces_…`
    // below pins the whole level's table.
    let owners = vec![crate::level_build::Owner::Machine; level.manifest.objects.len()];
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    // The one reading of the swap law, asked at every boundary below: the
    // faces standing in the terrain are exactly the live state's, and no
    // others. Compared sorted, because the faces are built top-down down
    // each side of the picture.
    let stood = |terrain: &Terrain| {
        let mut faces = terrain.wall_faces().collect::<Vec<_>>();
        faces.sort_by(|left, right| left.total_cmp(right));
        faces
    };
    let of_state = |state: usize| {
        let mut faces = wall_faces(&level, rock, object, state).iter().map(|face| face.face).collect::<Vec<_>>();
        faces.sort_by(|left, right| left.total_cmp(right));
        faces
    };
    assert_eq!(
        stood(&terrain),
        of_state(0),
        "the rest state stands its closed column — two faces at the art's outer edges — and nothing else"
    );
    assert_eq!(
        (of_state(0).len(), of_state(0).first(), of_state(0).last()),
        (2, Some(&1_563.0), Some(&1_945.0)),
        "…the two lines the column law carries up: west x=1563, the west edge of the `RBLOK` stair the level stands in front of the wall (`stair_west_line`, the owner's blocking scenarios of 2026-12-15), and east x=1945, the row where the ink reaches the frame — the picture's own west edge x=1807, its 44 drawn silhouette edges (x=1866 at the middle of its height, x=1823..1830 at the stepped waist) and the stair steps drawn at x=1823..1997 on the far side all stand INSIDE these two, and the column meets a body at every line between them (measured 2026-12-14 for the drawing, 2026-12-15 for the blocking word and the same day for the width)"
    );
    assert_eq!(
        terrain.wall_ahead(1400.0, 1880.0, 20.0, 200.0, 250.0),
        Some(1_563.0),
        "at the middle of its height the water lane is stopped at the column's west line — the west edge of the stair the wall stands in, not the art's x=1807 and nowhere near the silhouette's x=1866 the lion used to wrap"
    );
    assert_eq!(
        terrain.wall_ahead(2050.0, 1900.0, 20.0, 200.0, 250.0),
        Some(1945.0),
        "…and the column's east line at the same height, the frame edge the ink is drawn to at y=356..412"
    );

    // The whole chain, asked one engine tick at a time — step, swap
    // faces, record — through both bolts: the first runs the crumble to
    // its stage hold, the next to the rubble. At every boundary the
    // faces standing must be exactly the live state's.
    let walk_to = |gadgets: &mut Vec<Gadget>, terrain: &mut Terrain, asked: &dyn Fn(&Gadget, &str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[gadgets[0].state_index()].state.clone();
            gadgets[0].step(object, PHYS_DT);
            reface_wall(&mut gadgets[0], &was, object, &level, terrain);
            let standing = object.anims[gadgets[0].state_index()].state.clone();
            if standing != was {
                assert_eq!(
                    stood(terrain),
                    of_state(gadgets[0].state_index()),
                    "every boundary stands exactly {standing}'s own faces — none left behind, none doubled"
                );
            }
            if asked(&gadgets[0], standing.as_str()) {
                return;
            }
        }
    };
    assert!(gadgets[0].answer_shot(object), "a met bolt answers the gate");
    walk_to(&mut gadgets, &mut terrain, &|gadget: &Gadget, standing: &str| standing == "A_RUN" && gadget.wall_parked);
    assert_eq!(
        stood(&terrain),
        of_state(gadgets[0].state_index()),
        "a wall PARKED MID-LOOSENING stands its standing state's column — the faces follow the states, and a park inside a state changes nothing"
    );
    // The owner's count of 2026-12-15 (docs/JOURNAL.md): the way opens
    // after FIVE met bolts — the first four park the wall one row deeper
    // into its own loosening each, the fifth takes the record's
    // hand-off and the fall runs as the record wrote it.
    for tap in 2..=5 {
        assert!(gadgets[0].answer_shot(object), "tap {tap} asks the next row of the wall's own cycle");
    }
    walk_to(&mut gadgets, &mut terrain, &|_: &Gadget, standing: &str| standing == "A_IDLE");
    assert_eq!(
        face_count(&terrain),
        17,
        "…and the wall that came down owns nothing above the pile: the rubble's 17 drawn edges stand, the column's two are taken back"
    );
    assert_eq!(
        terrain.wall_ahead(1750.0, 1850.0, 20.0, 400.0, 470.0),
        None,
        "the passage at the wall's own line is open now"
    );
    assert_eq!(
        terrain.wall_ahead(1750.0, 1900.0, 20.0, 520.0, 545.0),
        Some(1892.0),
        "and the rubble still fences a body at the crown of its slope, where the pile is drawn — its wide x=1716 base stands from y=610, under the level's sand"
    );
}

/// THE WALL LOOSENS ONE ROW OF ITS OWN CYCLE PER BOLT, AND THE FIFTH
/// BRINGS THE FALL (the law at this wall of 2026-12-15, docs/JOURNAL.md:
/// `WALL_CRUMBLE_SHOTS` counts the bolts, and the sheet the level ships
/// says what each of them may show). The first met bolt PARKS the wall's
/// row clock at the first row of its STANDING cycle that moves the base:
/// the engine's own park flag stands, the picture answers the same frame
/// frame after frame, and the faces keep the closed column. Each later
/// bolt takes the next row of that cycle and parks there, so the four
/// holds stand rows 2, 3, 4 and 6 of the record's seven (`loosen_row`) —
/// the slab out a little further every time, the tower standing. The
/// fifth lets that cycle finish and the `AC_BREAK_NEXT` the record wrote
/// carries the wall through `A_DESTROY` to `A_IDLE` with no hold
/// anywhere; the pile's own faces come at that last boundary and the
/// column's two go with it.
#[test]
fn the_wall_loosens_one_row_per_bolt_until_the_fifth_brings_the_fall() {
    let level = ena03_records();
    let rock = level.manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA places its wall");
    let object = &level.manifest.objects[rock];
    let mut gadgets = vec![Gadget::from_placed(rock, object, Tunables::default()).expect("the wall is a machine")];
    let mut terrain =
        Terrain::from_polylines(&level.manifest.ground.polylines, level.manifest.level.world_size.height as f32);
    let owners = vec![crate::level_build::Owner::Machine; level.manifest.objects.len()];
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    assert!(gadgets[0].answer_shot(object), "a met bolt answers the gate");
    // One walked clock, asked until a condition holds, recording the
    // face count at every state boundary it walks through.
    let mut face_counts = Vec::new();
    let walk = |walked: &mut Vec<Gadget>,
                faces: &mut Terrain,
                counts: &mut Vec<usize>,
                asked: &dyn Fn(&Gadget, &str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[walked[0].state_index()].state.clone();
            walked[0].step(object, PHYS_DT);
            reface_wall(&mut walked[0], &was, object, &level, faces);
            let standing = object.anims[walked[0].state_index()].state.clone();
            if standing != was {
                counts.push(face_count(faces));
            }
            if asked(&walked[0], standing.as_str()) {
                return;
            }
        }
    };
    let park_is_asked = |gadget: &Gadget, standing: &str| standing == "A_RUN" && gadget.wall_parked;
    walk(&mut gadgets, &mut terrain, &mut face_counts, &park_is_asked);
    let held = gadgets[0].current_frame(object).0;
    // The frames the taps park the wall at, asked of the record's own
    // standing rows (`loosen_row` shares them out first..last).
    let standing_rows = object.anims[gadgets[0].state_index()].timeline.clone();
    let frame_at_row =
        |row: usize| ll_format::manifest::frame_at(&standing_rows, row).expect("the record writes its rows").0;
    assert_eq!(
        held,
        frame_at_row(2),
        "THE FIRST BOLT MOVES THE BASE STONE AND NOTHING ELSE: it parks the wall at the first row of its OWN cycle that differs from the standing picture — the rows before it draw the wall intact (measured over `skala_0001` on 2026-12-15: frame 1 differs from frame 0 by zero px), and the tower only breaks at the first row of `A_DESTROY`, which no tap before the fifth reaches (the owner's correction at this wall of the same day, docs/JOURNAL.md)"
    );
    assert_eq!(
        face_counts,
        Vec::<usize>::new(),
        "the wall never left its standing state — no boundary, nothing swapped, the column still closed"
    );
    for _ in 0..300 {
        gadgets[0].step(object, PHYS_DT);
        assert_eq!(
            gadgets[0].current_frame(object).0,
            held,
            "the same picture, frame after frame, until another bolt asks the next row"
        );
    }
    // The owner's count of 2026-12-15 (docs/JOURNAL.md): the way opens
    // after FIVE met bolts — the first four park one row deeper into the
    // wall's own loosening each.
    let mut loosen_frames = vec![held];
    for tap in 2..=4 {
        assert!(gadgets[0].answer_shot(object), "tap {tap} asks the next row of the wall's own cycle");
        walk(&mut gadgets, &mut terrain, &mut face_counts, &park_is_asked);
        assert!(gadgets[0].wall_parked, "tap {tap} of the owner's five parks there, the column still closed");
        loosen_frames.push(gadgets[0].current_frame(object).0);
    }
    assert_eq!(
        loosen_frames,
        (0..4).map(|tap| frame_at_row(loosen_row(standing_rows.len(), tap, 4))).collect::<Vec<_>>(),
        "THE FOUR HOLDS STAND ROWS 2, 3, 4 AND 6 OF THE RECORD'S {} — the rows of its own STANDING cycle, shared first..last, so the base slab is out a little further at every tap and the last hold is that cycle's closing picture (`loosen_row`, the owner's correction at this wall of the same day)",
        standing_rows.len()
    );
    assert!(gadgets[0].answer_shot(object), "the fifth bolt asks the wall's own hand-off");
    assert!(!gadgets[0].wall_parked, "and nothing stands between it and the record's fall");
    let saw_the_fall = std::cell::Cell::new(false);
    walk(&mut gadgets, &mut terrain, &mut face_counts, &|_: &Gadget, standing: &str| {
        saw_the_fall.set(saw_the_fall.get() || standing == "A_DESTROY");
        standing == "A_IDLE"
    });
    assert!(
        saw_the_fall.get(),
        "the fifth bolt's hand-off is the record's own: its crumble rows run whole, with no engine hold cut into them"
    );
    assert_eq!(
        face_counts,
        vec![2, 17],
        "the closed column through the whole loosening, the pile's own 17 faces only once the fifth bolt has run the fall — the faces change at the record's two boundaries and nowhere else"
    );
}

/// THE MARK FLASHES AT THE ROWS IT WRITES, UNTIL A BOLT ANSWERS ITS LINE
/// (his list of 2026-12-15, his wall element: *"Before the first shot, the
/// target should flash"*). Nothing of ours is timed: `SKALA_A`'s first state
/// IS the flash — four rows, `[(0,2400),(1,200),(0,2400),(2,200)]`, and the
/// two bright frames are bright in the sheet itself (measured 2026-12-15:
/// frame 1 recolours 116 px to (84,84,170) and frame 2 92 px to (112,74,101)
/// over the (22,37,71) they sit on). What this engine adds is only the
/// reading his word asks for: the mark writes NO gate word anywhere — its
/// wall parks behind `WAIT K_GEN1`, the mark does not — so the mark is not
/// held at the load, and the state it is waiting in RE-ARMS at the end of
/// its rows instead of parking, because its only way forward is a bolt on
/// its keyed line. CITED AS THE BOUNDARY, and the boundary is the family:
/// every other machine this engine runs keeps the opposite law — the sign's
/// answer number, the branch's shake, the catapult's cock and the wall's own
/// gated `A_RUN` all wait at a parked frame — and `SKALA_A` is placed by
/// ENA.03 alone (`the_wall_and_its_marked_target_are_named_families_the_glass_-
/// beside_them_is_not`).
#[test]
fn the_marked_target_flashes_at_the_rows_it_writes_until_a_bolt_answers() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let which = |kind: &str| {
        gadgets
            .iter()
            .position(|gadget| level.manifest.objects[gadget.src_index].kind.eq_ignore_ascii_case(kind))
            .expect("the level places it")
    };
    let (rock, mark) = (which("SKALA"), which("SKALA_A"));
    let object = &level.manifest.objects[gadgets[mark].src_index];
    let anim = &object.anims[0];
    assert_eq!(anim.state, "A_RUN1", "the state this level starts its mark in");
    assert!(anim.gate.is_none(), "…and the record writes no gate word to park it");
    assert_eq!(
        anim.timeline.iter().map(|(frame, ms, _)| (*frame, *ms)).collect::<Vec<_>>(),
        vec![(0, 2400), (1, 200), (0, 2400), (2, 200)],
        "the flash is its rows, at the level's row feed: 5 200 ms of record is 1.3 s of the row clock"
    );

    // NOT PARKED AT THE LOAD — and its wall still is.
    assert!(!gadgets[mark].held(), "the mark's rows run from the first frame of the run");
    assert!(gadgets[rock].held(), "…while the wall behind it waits behind its own `WAIT K_GEN1`");

    // EVERY ROW DRAWN AT ITS OWN SECOND, the row clock the row machine
    // already runs its sounds and hand-offs at — and then past the end of
    // the rows, where a mark whose next line has not been met starts again
    // instead of resting.
    let feed = TIME_FEED_SCALE;
    let span = rows::object_span_seconds(anim, feed);
    let the_seconds: Vec<f32> = (0..anim.timeline.len())
        .map(|row| rows::object_row_start_seconds(anim, row, feed) + 0.01)
        .chain(std::iter::once(span + 0.25))
        .collect();
    let mut clock = 0.0_f32;
    let mut drawn = Vec::new();
    for seconds in the_seconds {
        while clock < seconds {
            gadgets[mark].step(object, PHYS_DT);
            clock += PHYS_DT;
        }
        drawn.push(gadgets[mark].current_frame(object).0);
    }
    let past_the_end = drawn.pop();
    assert_eq!(drawn, vec![0, 1, 0, 2], "dark, bright, dark, bright — each row at the second its own rows state");
    assert_eq!(past_the_end, Some(0), "past the end of its rows the mark is on row 0 again, not parked at one");
    assert!(!gadgets[mark].held(), "…and it is still waiting for the ask, not resting");
    assert_eq!(
        object.anims[gadgets[mark].state_index()].state,
        "A_RUN1",
        "in the same state — the flash has no exit but the bolt's line"
    );

    // THE ASK IS ANSWERED AT ANY POINT OF THE FLASH.
    assert!(gadgets[mark].answer_shot(object), "a bolt that meets it mid-flash is answered");
    assert_eq!(
        object.anims[gadgets[mark].state_index()].state,
        "A_MOVE1",
        "…and walks the one line the record keyed to that ask"
    );
}

/// ONLY THE BOLT ASKS THEM: the engine's `K_GEN1` is usually the
/// lion's meet — the `KONIK`'s `K_GEN1` IS the ride's ask, and that
/// law stands untouched — but this family's ask is the shot (the
/// owner: "the marked target, SHOT until one block crumbles"). The
/// body against the rock opens nothing; one met bolt, one answer.
#[test]
fn the_wall_answers_the_bolt_and_never_the_lions_body() {
    let level = ena03_records();
    let object = level.manifest.objects.iter().find(|object| object.kind == "SKALA").expect("ENA places its wall");
    let mut gadget = Gadget::from_placed(1, object, Tunables::default()).expect("the wall is a machine");
    assert!(gadget.held(), "it waits behind its own gate word");
    assert!(!gadget.touch(object), "the body's `K_GEN1` ask is replaced HERE: the rock does not answer a brush");
    assert!(gadget.held(), "…and it stays waiting");
    assert!(gadget.answer_shot(object), "a bolt that meets it answers the gate");
    assert!(!gadget.held(), "the wall's own cycle answers from this press");
    assert!(gadget.wall_parked, "…and stands parked at the first row of its own loosening");
    // EVERY met bolt is answered, one row of that cycle at a time, until
    // the fifth takes the fall (the owner's count and his correction at
    // this wall, 2026-12-15, docs/JOURNAL.md). CITED AS REPLACED: this
    // asked for one met bolt and one answer, which was the parked-machine
    // refusal — it still stands for every other family, and `answer_shot`
    // sends a wall to its own law first.
    for tap in 2..=5 {
        assert!(gadget.answer_shot(object), "tap {tap} is the same met ask, answered");
    }
    assert!(!gadget.wall_parked, "the fifth leaves nothing between the wall and its fall");
}

/// THE MARKED TARGET WALKS ITS ONE KEYED LINE AND THEN IS GONE: every
/// start of `SKALA_A`'s chain is keyed `K_GEN1` — the claim's second
/// spelling — so a met bolt walks one line, a chain mid-move answers
/// nothing, and the `AC_BREAK_NEXT` edge that would carry the chain to a
/// second flash ends the picture instead: the mark is out of the level,
/// never drawn, never asked, standing no face (the owner's ruling at
/// the wall, 2026-12-15: a marked plate disappears after its first
/// shot, docs/JOURNAL.md). CITED,
/// NOT DROPPED: the record's chain continues — `[A_RUN2] A_MOVE2(1)=
/// K_GEN1 → [A_RUN3]` is a second line for a second bolt — and this
/// engine runs one line and retires the machine; a mark no bolt ever met
/// keeps flashing, since the retirement edge stands only at a line a bolt
/// walked. It writes no `SOLID` word in any state, so it never stands a
/// face: it is aimed at, never met.
///
/// CITED AS CHANGED, not dropped: this pin first read the mark as a
/// PARKED machine — `assert!(gadget.held(), "a first state keyed to start
/// is the same waiting")` — because the record keys its chain and this
/// engine read a keyed first line as a wait. The flash law of 2026-12-15
/// (docs/JOURNAL.md — the target must flash before the first shot) is the
/// correction, and it is a reading of the same records: the mark writes
/// no `WAIT` gate word anywhere and its waiting states' rows loop, so
/// neither the load nor a waiting state is held. What this pin owns and
/// keeps untouched is the rest: the keyed line, nothing answered
/// mid-move, and nothing answered after the mark is gone.
#[test]
fn the_marked_target_walks_its_keyed_lines_and_then_answers_nothing() {
    let level = ena03_records();
    let index =
        level.manifest.objects.iter().position(|object| object.kind == "SKALA_A").expect("ENA places its target");
    let object = &level.manifest.objects[index];
    let mut gadget =
        Gadget::from_placed(index, object, Tunables::default()).expect("the target is claimed by the family name");
    let state = |gadget: &Gadget| object.anims[gadget.state_index()].state.clone();
    assert!(
        !gadget.held(),
        "a first state keyed to start is NOT a wait: the mark writes no gate word, and its rows run (the flash law above)"
    );

    assert!(gadget.answer_shot(object), "the first met bolt: `[A_RUN1] A_MOVE1(1)=K_GEN1`");
    assert_eq!(state(&gadget), "A_MOVE1");
    assert!(!gadget.answer_shot(object), "a rock mid-move answers nothing");

    for _ in 0..2_000 {
        gadget.step(object, PHYS_DT);
        if gadget.gone() {
            break;
        }
    }
    assert!(
        gadget.gone(),
        "the `AC_BREAK_NEXT` edge that would carry the chain to `[A_RUN2]` retires the mark instead — its one line ran, and the owner's word says that part disappears after the first shot"
    );
    assert_eq!(state(&gadget), "A_MOVE1", "…and it ends AT the line it ran, not at the next flash");
    for _ in 0..2_000 {
        gadget.step(object, PHYS_DT);
    }
    assert_eq!(
        state(&gadget),
        "A_MOVE1",
        "a gone machine is stepped no more: no rows run, nothing is asked by anything"
    );
    assert!(!gadget.answer_shot(object), "…and no second bolt meets it: it is out of the level");
    assert!(!gadget.answer_shot(object), "asked again, still nothing");

    assert!(
        wall_faces(&level, index, object, gadget.state_index()).is_empty(),
        "no state of the target writes a `SOLID` word: it stands no face"
    );
    let mut armed = vec![gadget];
    let mut terrain = Terrain::from_polylines(&[], 574.0);
    let owners = vec![crate::level_build::Owner::Machine; level.manifest.objects.len()];
    arm_the_wall_faces(&mut armed, &owners, &level, &mut terrain);
    assert_eq!(terrain.wall_faces().count(), 0, "and the load stands nothing for it");
}

// The measurements this module's laws are argued from are in
// `tests/probes.rs` — they print, they do not assert, and they are run
// by hand (`-- --ignored --nocapture`); a pin is a refusal, a probe is
// a number.
mod probes;

// ————— THE MOUNT AND ITS ARRIVAL (the v0.4 order's C4) —————

/// THE MOUNT AND ITS ARRIVAL ARE READ WHOLE FROM THE RECORDS: the
/// `KONIK`'s placement box comes off its own `A_RUN` frame's anchor
/// (the point its art stands on), and the arrival is the `ZONE` the
/// level places at the mount's reach east, in its band — not the
/// corridor's zone, which stands AT the far wall and asks what the
/// (E) step will read. Whole or not at all: ENA.03 is the only
/// bundle that writes either part, and its pair reads to the pixel.
#[test]
fn the_mount_and_its_arrival_are_read_whole_from_the_level() {
    let level = ena03_records();
    let mount = crate::lion::load_mount_ride(&level.manifest).expect("ENA.03 places its mount and marks its arrival");
    let konik =
        level.manifest.objects.iter().position(|object| object.kind == "KONIK").expect("the level names its mount");
    assert_eq!(mount.object, konik, "the ride belongs to the placement, by index");
    // (5 044,444,5 056,456): the authored corners, ordered.
    assert_eq!(mount.zone, (5044.0, 444.0, 5056.0, 456.0), "the arrival is the level's `ZONE`, not an invented one");
    // The corridor's zone (5 170,0,5 300,1000) stands 157 px east of
    // the mount's box, outside the reach this reading keeps — it is
    // NOT chosen, and it stays unnamed at the ride.
    let zones = level
        .manifest
        .regions
        .iter()
        .filter(|region| region.kind == "ZONE")
        .map(|region| region.rect)
        .collect::<Vec<_>>();
    assert_eq!(zones.len(), 2, "the level writes two marks and this law reads one");
    // THE FURTHER MARK IS THE BOX THE LEVEL ITSELF STANDS IN ITS
    // CORRIDOR: of ENA.03's six `SURPRISE` placements exactly one is
    // east of this mount — (6 515,160), on the chain — and that column,
    // not the world's face at x=7 500, is where the ride ends
    // (`lion::ride::MountRide::arrival`, 2026-12-13, the owner's word
    // for the ending and the recording he named with it).
    assert_eq!(
        mount.arrival,
        Some(6515.0),
        "the ride's arrival is a placement the level wrote, not a point this engine chose"
    );
    // And a level that places nothing east of its mount states no further
    // mark: the ride keeps the face it states, exactly as the C6 reading
    // shipped it.
    let mut no_box = level.manifest.clone();
    no_box.objects.retain(|object| !(object.kind == "SURPRISE" && object.pos.left >= 5056));
    assert_eq!(
        crate::lion::load_mount_ride(&no_box).expect("the mount and its mark still read whole").arrival,
        None,
        "nothing east of the mark: no further mark is read, and the face stands"
    );
    // A level with the mount and no zone asks no ride: whole or not
    // at all, like the balloon's chain.
    let mut bare = level.manifest.clone();
    bare.regions.retain(|region| region.kind != "ZONE");
    assert!(crate::lion::load_mount_ride(&bare).is_none(), "a mount with no marked arrival is not a ride");
}

/// THE MOUNT IS A MACHINE THE RIDER ALONE ASKS: claimed by family
/// name, held at its first state's first row at the load — its
/// `A_RUN` frame is the picture a rider meets — and asked NOTHING by
/// a body brushing it (`body_never_asks`) and NOTHING by a bolt
/// (only the wall family's keyed lines answer shots). Its keyed line
/// `[A_RUN] A_IDLE=K_GEN1` is the C2b comment's "ride's ask": it is
/// raised at the arrival, in `Lion::step_ride`, not at a contact
/// edge.
#[test]
fn the_mount_is_a_machine_asked_only_by_the_arrival() {
    let level = ena03_records();
    let (index, konik) =
        level.manifest.objects.iter().enumerate().find(|(_, o)| o.kind == "KONIK").expect("the level names its mount");
    assert!(
        is_gadget(konik),
        "its first state keys its only exit to the level's ask — the spelled-on-the-transition machine"
    );
    let mut machine = Gadget::from_placed(index, konik, Tunables::default()).expect("claimed as a machine");
    assert!(machine.held(), "wound at the load: its `A_RUN` first row is the picture the arrival faces");
    assert_eq!(machine.state_index(), 0, "held on its `A_RUN` — the state the ride runs");
    let lion = crate::lion::Lion::new(5000.0, 500.0, Tunables::default());
    let water = crate::terrain::Terrain::from_polylines(&[], 574.0);
    let body = (5000.0, 444.0, 5028.0, 500.0);
    assert!(!gadget_touches(&konik.kind, body, &lion, &water), "a swimming body passing the box asks nothing");
    assert!(!machine.touch(konik), "the contact edge never starts this machine");
    assert!(!machine.answer_shot(konik), "no record asks a harpoon of the animal — the shot law is the wall family's");
    assert!(machine.held(), "and it stays wound: the arrival is the only ask");
    // The ride's picture: the named start the record itself writes
    // for `A_RUN` works, and the row machine runs it.
    assert!(machine.start_named(konik, "A_RUN"), "the chain's link is the record's own state name");
    machine.step(konik, PHYS_DT);
    assert!(!machine.held(), "the ride's picture is running");
}

/// THE `SOLID` WORD STANDS THE FACES, WHATEVER THE PICTURE IS (the law's
/// correction of 2026-12-12, at the owner's window: "walls doesnt works").
/// ENA.03 marks five of its pictures `SOLID2` — the wall it threads, the
/// głaz stone at that wall's foot, the oil film at the water's line, the
/// coral plant at (305,610) and the ship's art at (1 467,0). Three stand
/// faces from the picture their own state draws (`wall_art`) — and the
/// standing wall stands the COLUMN its art frames, top of the map to
/// bottom of the picture, at the outermost edges the drawing reaches
/// (the owner's blocking ruling of 2026-12-15, docs/JOURNAL.md; see
/// `close_the_column`); two are the level's painted atmosphere and stand
/// nothing.
/// The plant is the owner's correction of 2026-12-13 at his window: his
/// list refused it by name that same day ("the first one is not solid")
/// and his later word stood it — "here lion should be blocked, find best
/// way to do it, solid plant is option" (`is_a_solid_plant`). The foot
/// stone is the point: the rock's faces stop at y=525 and the sand
/// runs at y≈560, so on the rock's faces alone a body at the ground line
/// walks through a 35 px gap under a wall that is drawn whole; the głaz's
/// record — its picture's box is x=1734..1958, y=499..705 — is what the
/// level wrote to close it, and its own drawn edges (x=1734 at the sand,
/// x=1781 at y=499..555) are what a body meets.
/// The two that stay refused are named at the level's own records (each
/// at `is_painted_atmosphere`): the ship's art spans x=1288..1630 from
/// the surface to y=481 and would wall the mid corridor; the oil film is
/// the water's own line at x=1619..2241 and closes the only lane the
/// level's eight `RBLOK` staircases leave. The plant's own consequence,
/// read before the word stood and kept with it: its box holds the
/// level's TOOL (the reins at (330,500)) and starts its lion west of it,
/// and the way in is now over the top — the faces stop at y=206. The
/// faces follow the art, so the tool sits in open water beside the stem
/// and is reached from there (the owner's "too thick… i cant reach the
/// reins", 2026-12-14; see §A `SOLID` WORD STANDS ITS FACES). The
/// seated stone keeps its own law apart from all of them: its faces come
/// when it comes to rest (`Boulder::side_walls`), so the load stands none
/// of them here.
#[test]
#[allow(clippy::too_many_lines)]
// This pin IS the armed list: it reads every face the load stands at the
// bundle, kind by kind, and the edges of the bands a body meets at the
// opening lane. Shortening it would mean the pin no longer covers the whole
// reading the law makes.
fn the_solid_word_stands_faces_whatever_the_picture_is() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let rock = level.manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA places its wall");
    let object = &level.manifest.objects[rock];
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let mut stood = terrain.wall_faces().collect::<Vec<_>>();
    stood.sort_by(|a, b| a.total_cmp(b));
    assert_eq!(
        stood.len(),
        39,
        "the wall's picture closes its column — two faces, x=1563 west (the west edge of the `RBLOK` stair the level stands in front of the wall, `stair_west_line`) and x=1945 east (its art's outer edge), the whole height of the passage (the owner's blocking ruling of 2026-12-15 and the same day's scenarios at this wall) — its foot stone stands 10 and the coral the owner named 27, the edges each of those states draws — and nothing at all for the two that stay painted atmosphere: the ship at x=1288..1630, the oil film at x=1619..2241"
    );

    // THE SAME WORD, ASKED PICTURE BY PICTURE: the three the owner has
    // named stand their art's edges, the two he has not stand nothing.
    let stands = |kind: &str| {
        level
            .manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.kind == kind)
            .map(|(index, object)| wall_faces(&level, index, object, 0).len())
            .sum::<usize>()
    };
    assert_eq!(
        stands("SKALA"),
        2,
        "the wall the level threads: a standing wall rock closes its whole column — two faces at the outer edges `skala_0001` draws anywhere on it, from the top of the map to the bottom of its art (`close_the_column`, his 2026-12-15 word that the wall must block)"
    );
    assert_eq!(stands("GLAZ"), 10, "the foot stone at its foot: `glaz_glaz` as it is drawn");
    assert_eq!(
        stands("OLEJ"),
        0,
        "the oil film at the water's line writes the word and stands nothing (`is_painted_atmosphere`)"
    );
    assert_eq!(
        stands("ANIBACK"),
        27,
        "…and of the level's `ANIBACK` pictures only the coral at (305,610) is raised out of that refusal (`is_a_solid_plant`): its 27 faces. The ship's art at (1 467,0) stays paint."
    );

    // THE WALL IS AS THICK AS THE PLANT AND AS TALL AS ITS PICTURE — the
    // owner's two conditions at his window, 2026-12-14: "the wall can be
    // as thin as possible, but it should be tall enough that the oysters
    // can't be easily bypassed", "and the wall should align with the
    // plant's stem". Read at the bands a body is asked at.
    let plant = level
        .manifest
        .objects
        .iter()
        .position(super::is_a_solid_plant)
        .expect("the coral at (305,610) is the one picture the owner named");
    let faces = wall_faces(&level, plant, &level.manifest.objects[plant], 0);
    assert_eq!(
        faces.len(),
        27,
        "one `A_RUN` state drawing `aniback_krzak`, a 166×406 picture, walked down both its sides: 13 faces west, 14 east (`wall_art`); the frame box stood two"
    );
    let tallest = (
        faces.iter().map(|face| face.top).fold(f32::MAX, f32::min),
        faces.iter().map(|face| face.bottom).fold(f32::MIN, f32::max),
    );
    assert_eq!(
        tallest,
        (206.0, 611.0),
        "…and the wall keeps the height the art draws, topmost ink at y=206 to the foot at y=611, past the level's sand at y≈560: the opening is still crossed over the top and still priced by the school the level hung there"
    );
    let at_line = |head: f32, feet: f32| {
        let mut edges =
            faces.iter().filter(|face| face.top < feet && face.bottom > head).map(|face| face.face).collect::<Vec<_>>();
        edges.sort_by(|left, right| left.total_cmp(right));
        edges
    };
    assert_eq!(
        at_line(444.0, 500.0),
        vec![252.0, 261.0, 270.0, 308.0, 314.0, 329.0],
        "at the tool's own line the wall is the stem the art draws: the edges live at that band are x=252..270 on the west and x=308..329 on the east, around 64 px of ink (measured 2026-12-14). The frame's box stood x=209 and x=375 there — 166 px of faces for one plant — and that is the thickness the owner was at when he said it was too thick"
    );
    assert_eq!(
        at_line(514.0, 570.0),
        vec![270.0, 279.0, 308.0, 325.0],
        "…and at the seabed it is 55 px of coral, x=270..325, which is the plant's drawn base"
    );

    // The wall is as thick as the level draws it closed. The column law
    // of 2026-12-15 stands the standing rock at its art's outermost
    // edges, x=1945 east, and since the same day's blocking scenarios
    // its WEST line is the west edge of the `RBLOK` stair the level
    // stands in front of the wall, x=1563 (`stair_west_line`) — at EVERY
    // line of its passage; the rock's faces still stop at y=524 and 35 px
    // of open water run to the sand, and the głaz the level set at its
    // foot stands faces from y=499 to 705 and 73 px west of its own
    // picture — that is what a body INSIDE the column meets at the sand.
    let mut rock_only = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    rock_only.add_walls(&wall_faces(&level, rock, object, 0));
    assert_eq!(
        rock_only.wall_ahead(1_500.0, 1_800.0, 20.0, 500.0, 556.0),
        Some(1_563.0),
        "the rock alone stops a body at the sand line — its column's west line, the west edge of the stair the wall stands in, held at every height now"
    );
    assert_eq!(
        terrain.wall_ahead(1_600.0, 1_800.0, 20.0, 500.0, 556.0),
        Some(1_734.0),
        "…and inside that column the foot stone the level set there is met first: the wall holds at x=1734 at the sand, as its two pictures draw it (the głaz's ink reaches its frame's west edge only at the sand line — at y=499..555 the same probe is met at x=1781)"
    );
    assert_eq!(
        terrain.wall_ahead(1990.0, 1920.0, 20.0, 500.0, 556.0),
        Some(1945.0),
        "…and the same from the east, where the rubble of a crumbled wall will stand — the column's east line, met before the foot stone's drawn edge at x=1939 (the column law of 2026-12-15, asked at the sand line too)"
    );
    assert_eq!(
        terrain.wall_ahead(1_400.0, 1_900.0, 20.0, 60.0, 100.0),
        Some(1_563.0),
        "at the water's line it is the column that holds: the stair-line face, x=1563, at the surface too — before the column law the same probe was met at the silhouette's x=1861 and a swimming lion could wrap the stepped waist or rise past the picture's top (measured 2026-12-15; the owner's ruling that the wall must block, and the same day's word that the block stands where the level draws the passage closed, not at the art's edge)"
    );

    // TWO PAINTED PICTURES HOLD NOBODY, each at the measurement that
    // says why. The oil film is the water's own line —
    // its box begins 10 px ABOVE the level's roof record at y=20 — and
    // standing it would close the one lane the level's staircases leave:
    // a body at the surface line, top at y=20 and foot at 76, threads the
    // gap between the world's edge and the crown step at (2 600,50..81),
    // and with the oil stood it stops at x=1587, 32 px short of the first
    // of them. Measured 2026-12-12, same reading in the run.
    assert_eq!(
        terrain.wall_ahead(1550.0, 1700.0, 32.0, 20.0, 76.0),
        None,
        "the surface line runs through the oil the level drew at the same word: the level's own lane is open"
    );

    // THE PLANT STANDS, at the owner's word of 2026-12-13 — "here lion
    // should be blocked, find best way to do it, solid plant is option" —
    // and the lane it walls is the level's own opening: the lion starts at
    // x=105.9 and the tool the level hands him stands INSIDE the plant's
    // box at (330,500). Read off the shipped art — one `A_RUN` state
    // drawing `aniback_krzak`, a 166×406 picture hung from its (305,610)
    // ring — the faces follow that picture down both its sides, 13 west and
    // 14 east, and the way round is what the art's own top edge says:
    // above y=206 nothing holds anybody. The faces hugging the stem are also
    // what make the tool reachable: a body held against the stem's east face
    // at x=329 spans x=329..393, and the tool's box (x=323..343) lies
    // inside it — while the box faces held the same body at x=375..439, with
    // the tool buried inside a wall it could never cross (the owner's "too
    // thick… i cant reach the reins", 2026-12-14).
    assert_eq!(
        terrain.wall_ahead(120.0, 300.0, 32.0, 444.0, 500.0),
        Some(252.0),
        "the plant the owner named holds the opening lane at its drawn west face — a body pushed east from the spawn comes to rest at centre 220, where the box left it at 177"
    );
    assert_eq!(
        terrain.wall_ahead(420.0, 120.0, 32.0, 444.0, 500.0),
        Some(329.0),
        "…and at the stem's drawn east face, from the tool side out — x=329, not the frame's x=375; this is the face the accepted route stands against when it takes the tool"
    );
    assert_eq!(
        terrain.wall_ahead(120.0, 420.0, 32.0, 144.0, 200.0),
        None,
        "…and over the top of its faces the water is open: that is the way the opening goes now"
    );
    assert_eq!(
        terrain.wall_ahead(120.0, 300.0, 32.0, 528.0, 560.0),
        Some(270.0),
        "the same at the seabed line — held east at the sand the body comes to rest at centre 238 (270 − `lion::BODY_HALF`), against the drawn base of the stem; the box held it at 177 at every depth, which is what the routes of `scripts/recipes/ena-03.sh` measured before the picture was read"
    );
    // The ship drawn across the mid corridor keeps the same `SOLID2`
    // word and the same refusal — the owner has not named it, and
    // measured (2026-12-12) with it standing, a body pushing east at
    // y=300 stopped at x=1592 and the level's own ride never reached its
    // mount at x=4 996. The ask stops short of x=1 500: past that line
    // the wall's column answers first, since the owner's scenarios at
    // this wall of 2026-12-15 carry its west face to the stair the wall
    // stands in (`stair_west_line`, x=1 563).
    assert_eq!(
        terrain.wall_ahead(1200.0, 1500.0, 32.0, 268.0, 324.0),
        None,
        "the ship the level drew at the same word holds nobody: it is scenery in a swim corridor, and its name has not been asked"
    );
    assert_eq!(
        terrain.wall_ahead(1200.0, 1700.0, 32.0, 268.0, 324.0),
        Some(1_563.0),
        "…and the only face that does answer that wider ask is the wall's column, not the ship"
    );

    // The seated stone keeps its own law: ZARIA.01's three `KAMIEN`
    // write `SOLID` on `[A_STAND]`, and the load stands no face for a
    // picture the boulder law settles on its own.
    let zaria = zaria01_records();
    let zaria_owners = crate::level_build::ownership(
        &zaria.manifest.objects,
        crate::level_build::the_air_the_level_authors(&zaria.manifest),
        crate::level_build::the_water_the_level_authors(&zaria.manifest),
    );
    let mut zaria_gadgets =
        crate::level_build::level_gadgets(&zaria.manifest.objects, &zaria_owners, Tunables::default());
    let mut zaria_terrain =
        Terrain::from_polylines(&zaria.manifest.ground.polylines, zaria.manifest.level.world_size.height as f32);
    arm_the_wall_faces(&mut zaria_gadgets, &zaria_owners, &zaria, &mut zaria_terrain);
    assert_eq!(
        zaria_terrain.wall_faces().count(),
        0,
        "no face is stood at the load for a stone the boulder law settles on its own"
    );
}

/// THE WALL CLOSES THE CORRIDOR AT EVERY LINE HE CAN REACH. The owner's
/// twelfth element (2026-12-15): this element must block the path ahead
/// and be impossible to bypass, from above or below (his words stand at
/// docs/JOURNAL.md). The first reading of this pin stopped the lion at
/// the wall's DRAWN silhouette and called the ceiling record the closer
/// of the top gap — and at the controls that year a lion wrapped the
/// stepped waist or rose past the picture's top, which is that ask
/// refusing. What closes the passage now is the column law of
/// 2026-12-15 (`close_the_column`, `wall_faces`):
///
/// - the wall, while it stands, holds two faces from the TOP OF THE MAP
///   to the bottom of its art (last drawn row y=524): x=1 945 east, the
///   outer edge its `A_RUN`/`A_DESTROY` pictures draw, and x=1 563 west,
///   the west edge of the `RBLOK` stair the level stands in front of
///   that column (`stair_west_line` — the same day's follow-up at this
///   wall: the passage the level draws closed is ~430 px wide and one
///   138 px picture is not the whole of it), so neither the 17 px of
///   water above the picture nor the silhouette's steps are a way round;
///   and
/// - the głaz the level set at its foot, 10 faces from y=499 to y=705 —
///   the wall's column and its foot stone together stand one wall from
///   the map top to below
///   the sand.
///
/// The level's own `ceilings` record — ENA.03 writes one line, `x=0
/// y=20 width=6720`, over the whole corridor the wall stands in — still
/// holds his HEAD at its line, so his feet can never come above y=76;
/// it stands behind the column now, and the column answers the two runs
/// that got across at foot lines 20 and 30 when `--spawn` put a body
/// above the ceiling's own line.
///
/// AT THE CONTROLS (every animal out of the way — `--no-creatures`, so
/// only the terrain the records stand answers him): held east from
/// x=1 350 for 6 s at foot lines 450 and 520 he is stopped at the
/// column's west face, centre x=1 531, both times (measured 2026-12-15,
/// the owner's three scenarios at this wall; his third line, y=100, is
/// the upper passage, whose own current carries a body west before any
/// face answers, so the sweep below is what stands that line). Held
/// west from x=2 000 at foot lines 100 and 300 he is stopped at the
/// column's east face, centre x=1 977, every time. The older sweep —
/// east from x=1 700 and west from x=2 150 at foot lines 30, 40, 60, 90,
/// 120, 150, 200, 250, 300, 350, 400, 450, 480, 500, 520, 540 and 556 —
/// is met every time too, inside the column at the foot stone's
/// 1 734/1 781 at the sand and at the column's 1 945 from the east;
/// the two lines the old reading let cross are closed. His own word for
/// why this is asked, from the same list's plant ruling one day earlier:
/// a wall may be as thin as its pictures make it, but it has to be tall
/// enough that what stands behind it cannot be walked round.
#[test]
fn the_wall_closes_the_corridor_at_every_line_he_can_reach() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let (body_half, body_top) = (crate::lion::BODY_HALF, crate::lion::BODY_TOP);

    // THE TWO PICTURES THAT STAND IT, at their own edges.
    let drawn = |kind: &str| {
        let index = level.manifest.objects.iter().position(|object| object.kind == kind).expect("the level places it");
        let faces = wall_faces(&level, index, &level.manifest.objects[index], 0);
        (
            faces.iter().map(|face| face.top).fold(f32::MAX, f32::min),
            faces.iter().map(|face| face.bottom).fold(f32::MIN, f32::max),
            faces.len(),
        )
    };
    assert_eq!(
        drawn("SKALA"),
        (0.0, 524.0, 2),
        "the wall's standing `A_RUN` picture closes its column: two faces, the stair-line west edge and the art's east edge, from the top of the map (y=0) to its last drawn row at 524"
    );
    assert_eq!(
        drawn("GLAZ"),
        (499.0, 704.0, 10),
        "…and the foot stone the level set under it, 10 more, y=499 to below the sand"
    );

    // THE LEVEL'S OWN CEILING, read off its records: one line at y=20
    // across 6 720 px, which covers the wall's columns (x=1 807..1 945)
    // and is therefore the highest his head may stand where the wall is.
    let ceilings = level.manifest.ceilings.iter().map(|line| (line.left, line.top, line.width)).collect::<Vec<_>>();
    assert_eq!(ceilings, vec![(0, 20, 6_720)], "the one ceiling line this level writes");
    assert_eq!((body_top, body_half), (56.0, 32.0), "a body of this engine is 64 px wide and 56 px tall");
    let his_highest_feet = ceilings[0].1 as f32 + body_top;
    assert_eq!(
        his_highest_feet, 76.0,
        "the ceiling line plus his own height is where his feet stop: 39 px below the top of the wall's art"
    );

    // EVERY LINE HE CAN REACH, BOTH WAYS. `wall_ahead` is exactly the
    // question a body asks: a face answers only if it spans part of the
    // head-to-feet band, so `None` would be an open lane. The spans asked
    // reach past the set piece on both sides — 600 px of approach and
    // 350 px beyond, the column's 382 px and the foot stone's 224
    // covered — so an open lane anywhere in it is reported.
    let met_from_the_west = |feet: f32| terrain.wall_ahead(1_400.0, 2_000.0, body_half, feet - body_top, feet);
    let met_from_the_east = |feet: f32| terrain.wall_ahead(2_200.0, 1_850.0, body_half, feet - body_top, feet);
    // …and from INSIDE the column: what the foot stone the level set at
    // the wall's foot stands, with none of the column's own faces near.
    let met_inside_the_column = |feet: f32| terrain.wall_ahead(1_600.0, 1_800.0, body_half, feet - body_top, feet);
    let mut lanes = Vec::new();
    let mut feet = his_highest_feet;
    while feet <= 556.0 {
        let (west, east) = (met_from_the_west(feet), met_from_the_east(feet));
        if west.is_none() || east.is_none() {
            lanes.push((feet, west, east));
        }
        feet += 20.0;
    }
    assert!(
        lanes.is_empty(),
        "no open lane from the ceiling's own line to the seabed, and every line between: {lanes:?}"
    );

    // AND WHAT HOLDS HIM IS THIS SET PIECE AND THE STAIR IT STANDS IN,
    // at every one of those lines: the face that answers stands at a
    // drawn edge of the wall's column (x=1 563…1 945) or of the foot
    // stone under it (x=1 734…1 958) — no face this engine added around
    // them.
    let held_by_the_set_piece = |feet: f32| {
        [met_from_the_west(feet), met_from_the_east(feet)]
            .into_iter()
            .map(|met| met.expect("asked above: every line is met"))
            .filter(|face| (1_563.0..=1_958.0).contains(face))
            .count()
    };
    let mut feet = his_highest_feet;
    while feet <= 556.0 {
        assert_eq!(
            held_by_the_set_piece(feet),
            2,
            "foot line {feet}: both approaches are met by the wall's column or its foot stone, at their drawn edges"
        );
        feet += 20.0;
    }

    // THE FACES THAT ANSWER, at the two extremes — so the sweep above
    // cannot pass on some face that stopped existing.
    assert_eq!(
        met_from_the_west(76.0),
        Some(1_563.0),
        "at the highest line the ceiling leaves, the column holds him at its west line — the west edge of the stair the wall stands in"
    );
    assert_eq!(met_from_the_east(76.0), Some(1945.0), "…and at its outer east line from that side");
    assert_eq!(
        met_from_the_west(556.0),
        Some(1_563.0),
        "at the seabed the same column holds him first — its faces reach y=524, below the foot of the stair"
    );
    assert_eq!(
        met_inside_the_column(556.0),
        Some(1_734.0),
        "…and the foot stone the level set there holds a body that is already inside the column"
    );
    assert_eq!(
        met_from_the_east(556.0),
        Some(1_945.0),
        "…and the column's east line, met before the stone's 1 939 from that side"
    );

    // AND NO LANE AT ALL, not even the two the old reading let a
    // `--spawn`-placed body take: a body at foot y=34 — above the
    // picture's own top, above the ceiling line it can never swim to —
    // is met by the column too, because the column stands from the top
    // of the map, not from the top of the art. The owner's ruling was
    // that the wall is impossible to bypass, from above or from below
    // (2026-12-15, docs/JOURNAL.md); the 17 px
    // gap the 1996 records leave between picture and roof is exactly
    // what this cites and overrides.
    assert_eq!(
        met_from_the_west(34.0),
        Some(1_563.0),
        "a body whose feet stand at y=34, above every face the old face law drew, is met by the column"
    );
    assert_eq!(met_from_the_east(34.0), Some(1945.0), "…from either side");
    assert!(
        his_highest_feet > 37.0,
        "the level's own ceiling keeps his feet 39 px below the top of the art — and the column is what holds the 17 px above it"
    );
}

/// WITH THE WALL DOWN THE PASSAGE IS OPEN, AND WHERE IT IS STILL SHUT IS
/// THE LEVEL'S OWN NUMBER (his list of 2026-12-15, his wall element:
/// *"…eventually the entire structure should collapse, unlocking the
/// passage"*). THE DECISION, STATED: a fallen wall DOES still stand faces —
/// its `A_IDLE` writes `SOLID2` like every other state of this machine, and
/// the face law of 2026-12-14 takes a machine's faces from its states' own
/// words, so refusing this one word would be an engine choice about a record
/// that was never contradicted (`the_wall_stands_the_faces_its_states_write_-
/// and_they_follow_it_state_by_state` keeps that law, and the walls a body
/// meets are the same in every case that meets it). What the owner's word
/// asks is answered by what the records stand, and it is measurable: the
/// rubble the wall's own picture draws tops out at y=519 and the `GLAZ` the
/// level set at its foot at y=499, so everything above the foot stone is
/// open water — 423 px of it, from the ceiling's own line down — and the
/// last band at the sand stays shut, shut by the level's stone and not by
/// the fallen wall (the owner's same-day word that the way the fall opens
/// is the water above that stone, docs/JOURNAL.md). AT THE CONTROLS, the
/// passage opens: with
/// every animal out of the way and the wall standing, the climb-and-run
/// route `--spawn 1500,500 --script u3.0,w25.0` rises to foot line 223 and
/// is held at centre 1 531 at every line it tries — the column's west face
/// at the west edge of the `RBLOK` stair the wall stands in
/// (`stair_west_line`, measured 2026-12-15) — and
/// never gets past the set piece. The SAME KEYS after five bolts at the
/// mark walk the wall to its rubble (`w3.0,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,`
/// `x0.5,i1.5,x0.5,i3.0,`
/// in front of them): the only stop in the whole run is the foot stone at
/// x=1 781 before the climb, and the body runs east through the lane its
/// fall opened — 2 250 px of it in the 25 s the script holds the key, from
/// the very line the standing wall held him at. No anchor holds that
/// route, so it is measured
/// here and in the log, not re-recorded; the picture anchors this engine
/// keeps were checked and not one line or picture moved.
#[test]
fn a_fallen_wall_leaves_the_passage_open_above_the_foot_stone_the_level_set() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let (body_half, body_top) = (crate::lion::BODY_HALF, crate::lion::BODY_TOP);
    // The highest foot line he may stand is the level's own ceiling line
    // plus his own height — the same read `the_wall_closes_the_corridor_-
    // at_every_line_he_can_reach` makes, and the lowest line this level's
    // ground lets him stand at is the sand at y≈560.
    let ceilings_top = level.manifest.ceilings.iter().map(|line| line.top as f32).fold(f32::MAX, f32::min);
    assert_eq!(ceilings_top, 20.0, "the one ceiling line this level writes, over the wall's own columns");
    let rock = gadgets
        .iter()
        .position(|gadget| level.manifest.objects[gadget.src_index].kind == "SKALA")
        .expect("the level places its wall");

    // BREAK IT: a met bolt answers the gate, and the wall's own cycle
    // loosens one row per bolt until the fifth takes the hand-off that
    // runs the crumble to the rubble, the faces swapping state by state.
    // One walked clock, asked once: run to a stop.
    let object = &level.manifest.objects[gadgets[rock].src_index];
    assert!(gadgets[rock].answer_shot(object), "one met bolt is the wall's whole ask");
    let state = |gadgets: &[Gadget]| {
        level.manifest.objects[gadgets[rock].src_index].anims[gadgets[rock].state_index()].state.clone()
    };
    let mut walk = |gadgets: &mut Vec<Gadget>, stop: &dyn Fn(&str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[gadgets[rock].state_index()].state.clone();
            gadgets[rock].step(object, PHYS_DT);
            crate::gadgets::reface_wall(&mut gadgets[rock], &was, object, &level, &mut terrain);
            if stop(state(&*gadgets).as_str()) {
                break;
            }
        }
    };
    assert_eq!(
        state(&gadgets),
        "A_RUN",
        "one bolt loosens the BASE AND HOLDS THERE: the wall stands one row deeper in its own cycle and the way stays shut (`WALL_CRUMBLE_SHOTS`, the owner's count and his correction at this wall of 2026-12-15)"
    );
    assert!(gadgets[rock].wall_parked, "…parked at that row, the park itself the ask of the next bolt");
    // …and the owner's count of the same day is FIVE met bolts: the
    // first four park one row deeper into that loosening each, the fifth
    // takes the hand-off the record wrote and the way opens
    // (docs/JOURNAL.md).
    for tap in 2..=5 {
        assert!(gadgets[rock].answer_shot(object), "tap {tap} asks the wall's next row");
    }
    walk(&mut gadgets, &|standing: &str| standing == "A_IDLE");
    assert_eq!(
        state(&gadgets),
        "A_IDLE",
        "loosen, loosen, loosen, loosen, then the record's own fall to the rubble — the states its records wrote, one row per bolt"
    );

    // EVERY LINE HE CAN REACH, BOTH WAYS — and the line where the answer
    // changes is the top of the foot stone the level set, y=499. The spans
    // asked are the corridor pin's own: 300 px of travel from the west and
    // 350 from the east, covering the set piece's 151 px of wall and the
    // 224 px the foot stone spans, so an open lane anywhere in it is reported.
    let met_from_the_west = |feet: f32| terrain.wall_ahead(1_700.0, 2_000.0, body_half, feet - body_top, feet);
    let met_from_the_east = |feet: f32| terrain.wall_ahead(2_200.0, 1_850.0, body_half, feet - body_top, feet);
    assert_eq!(
        (met_from_the_west(499.0), met_from_the_east(499.0)),
        (None, None),
        "at the foot stone's own top edge nothing holds him: his feet may stand there, and no face spans his band"
    );
    assert_eq!(
        (met_from_the_west(500.0), met_from_the_east(500.0)),
        (Some(1_781.0), Some(1_902.0)),
        "one px lower and what holds him is the stone the level set under the wall — the wall's own faces are gone from that answer"
    );

    // 22 OF THE 25 LINES HE CAN REACH ARE OPEN WATER, from the ceiling's
    // own line (the highest foot he may stand, 20 + 56) down to the foot
    // stone's top edge; the last three are shut by the level's stone.
    let mut open_lines = 0;
    let mut feet = ceilings_top + body_top;
    while feet <= 556.0 {
        let met = (met_from_the_west(feet), met_from_the_east(feet));
        if feet <= 499.0 {
            assert_eq!(
                met,
                (None, None),
                "foot line {feet}: the passage is open — the fallen wall stands nothing that spans it"
            );
            open_lines += 1;
        } else {
            let (west, east) = met;
            assert!(
                west.is_some() && east.is_some(),
                "foot line {feet}: the last band at the sand is still shut, and by the level's own stone: {met:?}"
            );
        }
        feet += 20.0;
    }
    assert_eq!(open_lines, 22, "22 of the 25 lines he can reach are open water once the wall is down");
    assert_eq!(
        (met_from_the_west(520.0), met_from_the_west(556.0)),
        (Some(1_781.0), Some(1_734.0)),
        "the three shut lines hold him at the foot stone's drawn edges, x=1 734..1 959 — exactly where the corridor pin measured the same stone before the wall fell"
    );
}

/// WHAT STANDS IN THE SET PIECE'S COLUMNS AFTER THE FALL IS WHAT THE
/// LEVEL DREW UNDER THE WALL: the rubble its `A_IDLE` picture draws (17
/// faces, x=1 716..2 040 y=519..701, pinned state by state elsewhere)
/// and the głaz it placed (10 faces, y=499..704) — 27 faces, and none
/// of the standing wall's closed-column faces left in the answer. The
/// companion of `a_fallen_wall_leaves_the_passage_open_above_the_foot_-
/// stone_the_level_set`, split at the claim: that one asks what a body
/// meets after the fall, this one what the terrain stands.
#[test]
fn the_fallen_wall_stands_only_its_pile_and_the_levels_own_stone_in_its_columns() {
    let level = ena03_records();
    let owners = ena03_owners(&level);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, Tunables::default());
    let height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&level.manifest.ground.polylines, height);
    arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let rock = gadgets
        .iter()
        .position(|gadget| level.manifest.objects[gadget.src_index].kind == "SKALA")
        .expect("the level places its wall");
    let object = &level.manifest.objects[gadgets[rock].src_index];
    // Walk engine ticks until the asked condition holds: the wall PARKED
    // mid-loosening in its own standing cycle (the park is what the next
    // bolt asks), then the rubble.
    let walk_until = |gadgets: &mut Vec<Gadget>, terrain: &mut Terrain, asked: &dyn Fn(&Gadget, &str) -> bool| {
        for _ in 0..6_000 {
            let was = object.anims[gadgets[rock].state_index()].state.clone();
            gadgets[rock].step(object, PHYS_DT);
            crate::gadgets::reface_wall(&mut gadgets[rock], &was, object, &level, terrain);
            let standing = object.anims[gadgets[rock].state_index()].state.clone();
            if asked(&gadgets[rock], standing.as_str()) {
                return;
            }
        }
    };
    assert!(gadgets[rock].answer_shot(object), "one met bolt is the wall's whole ask");
    walk_until(&mut gadgets, &mut terrain, &|gadget: &Gadget, standing: &str| {
        standing == "A_RUN" && gadget.wall_parked
    });
    // Five met bolts to the ground (the owner's count of 2026-12-15,
    // docs/JOURNAL.md): the first four park one row deeper into the
    // wall's own loosening each, the fifth takes its hand-off to the fall.
    for tap in 2..=5 {
        assert!(gadgets[rock].answer_shot(object), "tap {tap} asks the wall's next row");
    }
    walk_until(&mut gadgets, &mut terrain, &|_: &Gadget, standing: &str| standing == "A_IDLE");
    let place = gadgets[rock].src_index;
    let stone =
        level.manifest.objects.iter().position(|object| object.kind == "GLAZ").expect("the level sets its foot stone");
    let edges = |index: usize, state: usize| {
        let mut faces = wall_faces(&level, index, &level.manifest.objects[index], state)
            .iter()
            .map(|wall| wall.face)
            .collect::<Vec<_>>();
        faces.sort_by(|left, right| left.total_cmp(right));
        faces
    };
    assert_eq!(edges(place, 3).len(), 17, "the rubble its rest state draws");
    assert_eq!(edges(stone, 0).len(), 10, "the foot stone the level set");
    let mut should_stand = edges(place, 3);
    should_stand.extend(edges(stone, 0));
    should_stand.sort_by(|left, right| left.total_cmp(right));
    let mut in_his_columns =
        terrain.wall_faces().filter(|face| *face >= 1_700.0 && *face <= 2_100.0).collect::<Vec<_>>();
    in_his_columns.sort_by(|left, right| left.total_cmp(right));
    assert_eq!(
        in_his_columns, should_stand,
        "the faces in the set piece's columns after the fall are the rubble's and the level's stone, exactly — the standing wall's closed column is taken back at its last boundary and none of it outlives the state"
    );
    assert_eq!(
        edges(place, 0).len(),
        2,
        "…and the state that stood them is the wall's `A_RUN` picture, still the same record — read through the column law, its two lines at the art's outer edges"
    );
    let the_rubble = edges(place, 3);
    assert!(
        the_rubble.iter().all(|face| *face >= 1_716.0 && *face <= 2_040.0),
        "every face the fallen wall keeps is inside the picture it draws: {the_rubble:?}"
    );
}

/// THE EXCEPTION TO THE REFUSED FAMILY REACHES EXACTLY ONE PLACEMENT IN
/// THIS REPOSITORY. Measured over every bundle this repository carries
/// (2026-12-13): `is_a_solid_plant` answers to one placement, ENA.03's
/// coral at (305,610). The other worded `ANIBACK` pictures — three of
/// SADES.06's, five of TUNGA.11's, and ENA.03's own ship — draw other
/// art and stay paint. The owner names his elements one at a time ("i
/// will tell what should be solid step by step", 2026-12-13); this says
/// the law does not run ahead of the naming.
#[test]
fn only_the_plant_the_owner_named_is_raised_out_of_the_refused_family() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut named = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: ll_format::manifest::Manifest = ron::from_str(&text).expect("manifest.ron parses");
        for object in &manifest.objects {
            if super::is_a_solid_plant(object) {
                named.push(format!(
                    "{} ({},{})",
                    dir.file_name().expect("a bundle name").to_string_lossy(),
                    object.pos.left,
                    object.pos.top
                ));
            }
        }
    }
    assert_eq!(named, vec!["ena-03 (305,610)".to_string()], "one element has been named, and the law stands that one");
}

/// ZARIA.01's bundle, for the exception beside the law above.
fn zaria01_records() -> crate::assets::LevelAssets {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01/manifest.ron");
    let manifest: ll_format::manifest::Manifest = ron::from_str(
        &std::fs::read_to_string(&path).expect("the cooked ZARIA.01 bundle is an input this repository carries"),
    )
    .expect("the cooked manifest reads");
    crate::assets::LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: Default::default(),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures: Default::default(),
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        painted_ground: Default::default(),
    }
}
