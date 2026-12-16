//! The ceiling's drips: released on their rows' clock, falling on
//! their own numbers, pricing his touch at their picture.

use super::*;

/// Ask the level's dripping ceilings about one lion, on the rows their own
/// records wrote, the fall each drop's `physics=` gives it, and the ground it
/// answers where. The camera is the view the plan drifts against, exactly as
/// [`the_anchors_ask_at`] takes it; the terrain is the level's ground, which only
/// one question is asked of it — where a drop's own fall ends.
fn the_ceiling_asks_at(
    level: &LevelAssets,
    props: &Tunables,
    lion: &mut Lion,
    drips: &mut [crate::level_build::CeilingDrip],
    camera: Option<&crate::follow::FollowCam>,
    terrain: Option<&Terrain>,
) {
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut inventory = Inventory::default();
    let mut asked = false;
    let mut call_draw = crate::creatures::CallDraw::new(Some(0));
    let quiet = sound::Sound::default();
    let mut state = FightState {
        props,
        creatures: &mut Vec::new(),
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips,
        terrain,
        camera,
        storm: &mut crate::level_build::Storm::new(Some(0)),
        view_left: 0.0,
        view_right: f32::MAX,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut [],
        surprises: &mut [],
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut [],
        inventory: &mut inventory,
        object_anims: &mut [],
        hidden: &mut Vec::new(),
        left_behind: &mut Vec::new(),
        level_change_asked: &mut asked,
        call_draw: &mut call_draw,
        crown_parts: &mut 0,
        crown_won_at: &mut None,
        phys_steps: 0,
        lives: &mut 5,
        checkpoint: &mut (0.0, 0.0),
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_dripping_ceiling(lion, &mut state);
}

/// Release one drop from the (1655,30) generator, freshly built, with no terrain
/// to answer where it ends: the pins of the release, the fall and the ask never
/// need the end, and it is cleaner without it.
fn one_released_drip(level: &LevelAssets, props: &Tunables) -> (Vec<crate::level_build::CeilingDrip>, Lion) {
    let mut drips = crate::level_build::the_dripping_ceilings(&level.manifest);
    drips.retain(|drip| level.manifest.objects[drip.object].pos.left == 1655);
    assert_eq!(drips.len(), 1, "the one generator this test stands at");
    let far = (6_000.0, 300.0);
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(far.0, far.1, *props);
    lion.set_swim_medium(
        crate::lion::load_swim_medium(&level.manifest.animations).expect("ENA.03's water is read whole"),
    );
    lion.step(&crate::lion::StepInput::default(), &water, 7_500.0);
    // 26 rows × 500 ms is the swell the record wrote; its `AC_TIME` hand-off to
    // `A_GEN` is the release, and this is the physics clock the chain runs on.
    for _ in 0..1_561 {
        the_ceiling_asks_at(level, props, &mut lion, &mut drips, None, None);
    }
    assert_eq!(drips[0].released.len(), 1, "the swell releases its drop on the rows' own clock");
    (drips, lion)
}

/// THE CEILING DRIPS, ON ITS OWN RECORDS, AND THE DROP FALLS ON ITS OWN NUMBERS
/// (the owner, 2026-12-14: "should be implemented droped drops — dripping at
/// designated points, dealing damage on contact"). Read off ENA.03's shipped
/// bundle: seven `KROPLA` generators paired with the seven `KROPLAS` members the
/// records place at (0,0) — this engine hands each member to one generator, and
/// draws neither from the member's authored post. The swell runs its 26 × 500 ms
/// and releases at `A_GEN` (its `sample=` row-word asked at that row is the
/// sound test cannot hear at `--mute` levels and cannot miss); the fall obeys the
/// member's `F=0,0 T=0,20 G=0,100` verbatim — cap included, which a gravity-only
/// fall would outstrip in a fifth of the time; and at the level's own ground the
/// record's `A_DEAD` is asked, whose blank 1 s buries the body. The generator
/// never waits: two of its drops in the air is what its own numbers imply.
#[test]
fn the_ceiling_releases_on_its_rows_clock_and_the_drop_falls_on_its_own_numbers() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let drips = crate::level_build::the_dripping_ceilings(&level.manifest);
    assert_eq!(drips.len(), 7, "the seven ceiling points the level wrote");
    for drip in &drips {
        let generator = &level.manifest.objects[drip.object];
        assert_eq!(generator.plane, Some(2), "every one of them rides the level's nearest plan");
        let member = &level.manifest.objects[drip.member.expect("the family member the record handed it")];
        assert_eq!(
            (member.pos.left, member.pos.top),
            (0, 0),
            "the record does not place the members, it hands them over"
        );
    }

    let (mut drips, mut lion) = one_released_drip(&level, &props);
    assert_eq!(drips[0].state, 2, "`A_GEN` is where the chain stands at the release");

    // ITS OWN CAP: one second of fall past the release. At `G=0,100` alone a
    // body covers ~50 px in a second; at the record's `T=0,20` it covers ~18 —
    // the cap of its own row, not this engine's.
    for _ in 0..120 {
        the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, None);
    }
    let fallen = drips[0].released[0].fallen;
    assert!((17.0..20.5).contains(&fallen), "the record's cap, to its own second: {fallen} px");

    // THE RECORD'S OWN OVERLAP: the swell needs 13.1 s and the capped fall needs
    // ~26 s to that floor, so the next release comes while the first drop is
    // still in the air. Waiting would be this engine's word, not the record's.
    let first = drips[0].released[0].fallen;
    for _ in 0..1_570 {
        the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, None);
    }
    assert!(drips[0].released.len() >= 2, "a generator that releases does not wait for its own drop");
    assert!(drips[0].released[0].fallen > first, "and the first drop falls on");

    // THE END, WHERE THE LEVEL'S GROUND IS: with the level's own sea line asked,
    // the capped fall stands on it after ~26 s and the record's blank `A_DEAD`
    // row — 1 000 ms, no ink — buries it. This level's `ground` is one polyline
    // y=560→570; under these seven columns it is the only horizontal surface, and
    // `Terrain::surface_below` is the same swept query an animal's feet answer.
    let sea = Terrain::from_polylines(&level.manifest.ground.polylines, 574.0);
    let mut asked_to_end = false;
    for _ in 0..4_000 {
        let before = drips.iter().map(|drip| drip.released.len()).sum::<usize>();
        the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, Some(&sea));
        let after = &drips[0].released;
        if after.len() < before && !after.is_empty() {
            asked_to_end = true;
            break;
        }
    }
    assert!(asked_to_end, "the fall ends where the level's ground stands, and its `A_DEAD` row then lets the body go");
    let member = &level.manifest.objects[drips[0].member.unwrap()];
    // What the sea took is gone — the record's blank row drew it as nothing and
    // its 1 000 ms is spent. What is left of this generator is above that line,
    // still falling on its own numbers, and none of it rests anywhere else: the
    // level's walls are its barriers (x=0, x=5 170) and the `skala` pictures of
    // this stretch measure vertical faces, which are not surfaces.
    for drop in &drips[0].released {
        assert!(drop.ended.is_none(), "a drop whose end was asked is kept by no row once that row has run");
        let box_of_it = drips[0]
            .the_drops_box(member, &level.manifest, (1_655.0, 30.0 + drop.fallen))
            .expect("the drop's own picture is its box");
        assert!(box_of_it.3 < 560.0, "and what still falls is above the level's sea line, on its way to it");
    }
}

/// A DROP PRICES HIS TOUCH, AT ITS PICTURE AND ONCE PER TOUCH — and holds him
/// not one pixel (the owner, 2026-12-14: "dealing damage on contact"). The
/// number is this repository's standing one for a hazard the records left
/// unpriced — `creatures::UNPRICED_HAZARD_PRICE`, the SAME constant the `RBLOK`
/// lanes and the chain-hung `KOTWICA` anchors pay at this level's scale
/// (measured 2026-12-13 as 30 at ENA.03's scale of 1.0), not a new number. The
/// ask is the picture — the drop's own frame, at the post the generator owns and
/// the fall has reached — and one touch pays once, re-arming when the touch ends
/// (`Anchor::met`, `Creature::open_touch_window`). The plan it rides is where it
/// stands: the anchors' law, asked of the same `plane_shift`. And it is no body
/// at all: the members stay outside `creatures::is_actor` — no locomotion, no
/// armed strike — so neither the land word-law nor the 2026-12-14 water law has
/// a body of this family to answer, and the price changes no pixel of his line.
#[test]
fn a_drip_prices_his_touch_at_its_picture_and_holds_him_not_one_pixel() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let water = Terrain::from_polylines(&[], 574.0);
    let at = |across: f32, depth: f32| -> Lion {
        let mut lion = Lion::new(across, depth, props);
        lion.set_swim_medium(
            crate::lion::load_swim_medium(&level.manifest.animations).expect("ENA.03's water is read whole"),
        );
        lion.step(&crate::lion::StepInput::default(), &water, 7_500.0);
        lion
    };

    // NOT AN ANIMAL: the load's own question, answered of the record. A drop has
    // no locomotion and no armed strike window, so `is_actor` refuses it on any
    // level, water included — which is exactly why the body laws of this engine,
    // land and water alike, have nothing of this family to stand.
    let built = crate::level_build::the_dripping_ceilings(&level.manifest);
    let member_object = &level.manifest.objects[built[0].member.expect("a member for the first generator")];
    assert!(!crate::creatures::is_actor(member_object, None, Some([0, 7_500])), "a drop is no animal anywhere");

    let (mut drips, _) = one_released_drip(&level, &props);
    // This test asks the drop at a place of its fall; one tick of the clock
    // after release is the record's, the standing is the test's.
    drips[0].released[0].fallen = 250.0;
    let drop_box = drips[0]
        .the_drops_box(member_object, &level.manifest, (1_655.0, 280.0))
        .expect("the drop's picture, at the post its generator owns");

    // AT THE DROP: the level's unpriced-hazard number, the same 30 the anchors
    // are pinned at — and his body exactly where it was: a drop prices, and
    // holds nothing.
    let centre = ((drop_box.0 + drop_box.2) * 0.5, (drop_box.1 + drop_box.3) * 0.5);
    let mut lion = at(centre.0, centre.1);
    let his_box = lion_body(&level, &lion, None).expect("the gait the level states draws a body");
    assert!(boxes_hit(his_box, drop_box), "the gait stands in the drop: his {his_box:?} vs the drop {drop_box:?}");
    let (stood_at, stood_depth, energy) = (lion.centre, lion.foot_line, lion.energy());
    let (kept_across, kept_down) = (lion.speed_across, lion.speed_down);
    the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, None);
    assert_eq!(energy - lion.energy(), 30.0, "the same constant the unpriced `RBLOK` and `KOTWICA` hazards pay");
    assert_eq!(
        (lion.centre, lion.foot_line),
        (stood_at, stood_depth),
        "the drop is asked as a price and never as a body"
    );
    // AND IT THROWS HIM NOTHING (2026-12-16, the owner's word that a drop
    // must not invoke the push effect — the one rule at
    // `combat::answer_blow`, the touch form `Lion::price_without_throw`):
    // the speed he stood with is the speed he keeps. CITED: until that
    // word the drop asked `hit_from`, whose impulse this assert would
    // have refused.
    assert_eq!(
        (lion.speed_across, lion.speed_down),
        (kept_across, kept_down),
        "…and the falling picture moves his velocity not one number"
    );

    // ONE TOUCH, ONE PRICE: a second body in the same touch pays nothing — the
    // drop's own memory (`met`), not his window, is what refuses.
    let mut again = at(centre.0, centre.1);
    let kept = again.energy();
    the_ceiling_asks_at(&level, &props, &mut again, &mut drips, None, None);
    assert_eq!(again.energy(), kept, "one touch of one drop is not paid twice");

    // THE TOUCH ENDED: a body out of the drop's box re-arms the next touch —
    // the same re-arming a touch-biting animal's has.
    let mut bystander = at(centre.0, centre.1 + 400.0);
    the_ceiling_asks_at(&level, &props, &mut bystander, &mut drips, None, None);
    let mut back = at(centre.0, centre.1);
    let before = back.energy();
    the_ceiling_asks_at(&level, &props, &mut back, &mut drips, None, None);
    assert_eq!(before - back.energy(), 30.0, "and the next touch pays again");

    // THE PLAN IT RIDES IS WHERE IT STANDS: at a view the plan has moved, the
    // drop is asked at its new standing and not at its old — the picture the
    // player sees and the box the price is asked at are the one post
    // (`plane_shift`, the anchors' measured law).
    let view = crate::follow::FollowCam::new(1_480.0, 300.0, 960.0, 540.0, 7_500.0, 574.0, props);
    let shift = crate::present::plane_shift(&level.manifest.layers[2], &view);
    assert!(shift.0.abs() > 50.0, "and the plan this generator rides has moved it: {shift:?}");
    let (mut drips, _) = one_released_drip(&level, &props);
    drips[0].released[0].fallen = 250.0;
    let mut stayed = at(centre.0, centre.1);
    let full = stayed.energy();
    the_ceiling_asks_at(&level, &props, &mut stayed, &mut drips, Some(&view), None);
    assert_eq!(stayed.energy(), full, "the drop no longer stands where he does");
    let mut with_the_plan = at(centre.0 + shift.0, centre.1 + shift.1);
    let before = with_the_plan.energy();
    the_ceiling_asks_at(&level, &props, &mut with_the_plan, &mut drips, Some(&view), None);
    assert_eq!(before - with_the_plan.energy(), 30.0, "and he pays where the plan stands the drop");
}
