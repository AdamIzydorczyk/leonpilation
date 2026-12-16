//! The chain-hung anchors: the metal priced, never the chain.

use super::*;

/// Ask the level's chain-hung anchors about one lion, on the rows their own
/// swings have reached: nothing else of the level is asked, so whatever costs
/// him energy is one of the anchors the test named. `camera` is the view a run
/// has — the level's drifting plans stand their objects against it, and `None`
/// is a run with no view, where each anchor stands at its authored post.
/// `props` are the properties a run resolved for this level: the price the
/// metal asks is the level's number at the level's own scale.
fn the_anchors_ask_at(
    level: &LevelAssets,
    props: &Tunables,
    lion: &mut Lion,
    anchors: &mut [crate::level_build::Anchor],
    camera: Option<&crate::follow::FollowCam>,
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
        anchors,
        drips: &mut [],
        terrain: None,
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
    answer_the_chain_hung_anchors(lion, &mut state);
}

/// The level's own body, at a place a run stands it: ENA.03's swim family, in
/// the water the level is, stepped once so its gait's own picture is the one
/// the load reads. No `walk` picture is invented for a level that lays no
/// ground anywhere.
fn the_swimming_body(level: &LevelAssets, props: &Tunables, across: f32, depth: f32) -> Lion {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(across, depth, *props);
    let medium = crate::lion::load_swim_medium(&level.manifest.animations).expect("ENA.03's water is read whole");
    lion.set_swim_medium(medium);
    lion.step(&crate::lion::StepInput::default(), &water, 7_500.0);
    lion
}

/// THE CHAIN-HUNG ANCHORS HURT, AT THE METAL AND NOT THE CHAIN (the owner,
/// 2026-12-13: "he takes dmg for hit but only for the hit in the anchor
/// part… they moving and hurt but only by touch anchor part not chain"). Read
/// off ENA.03's shipped bundle: the (1400,50) anchor's opening row draws a
/// 180×57 picture whose metal is the 57×57 at the end away from its ring (that
/// picture is no taller than the metal, so the box is the metal's own size), so a
/// body in the metal pays the level's own number for a hazard it did not price
/// — 30 (`creatures::UNPRICED_HAZARD_PRICE` at this level's scale of 1.0) —
/// while a body in the chain of the same picture pays nothing. One touch pays
/// once, and the next touch pays again: the same re-arming as a touch-biting
/// animal. The body is the gait this level is played with — ENA.03 lays no
/// ground anywhere and its whole corridor is the medium — read from its own
/// states, exactly as the load reads it.
#[test]
fn the_chain_hung_anchor_prices_its_metal_and_never_its_chain() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let mut anchors = crate::level_build::the_chain_hung_anchors(&level.manifest);
    anchors.retain(|anchor| level.manifest.objects[anchor.object].pos.left == 1400);
    assert_eq!(anchors.len(), 1, "the one anchor this test stands at");
    let object = &level.manifest.objects[anchors[0].object];
    let metal = anchors[0].the_anchors_part_of_the_picture(object, &level.manifest).expect("its metal");
    assert_eq!(metal, (1222.0, 26.0, 1279.0, 83.0), "the 57×57 of that picture that is metal");
    let picture = placed_picture_box(&level.manifest, object, 0, 0).expect("the picture that row draws");

    let his_box = |lion: &Lion| lion_body(&level, lion, None).expect("the gait the level states draws a body");

    // AT THE METAL: the price, and the level's own number for a hazard it did
    // not price.
    let mut lion = the_swimming_body(&level, &props, (metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    assert!(boxes_hit(his_box(&lion), metal), "the gait stands in the metal of the picture");
    let before = lion.energy();
    the_anchors_ask_at(&level, &props, &mut lion, &mut anchors, None);
    assert_eq!(before - lion.energy(), 30.0, "the metal of the anchor costs the level's unpriced-hazard number");

    // ONE TOUCH, ONE PRICE: a second body in the same metal of the same row —
    // his own hit window answers nothing here, so what refuses the price is the
    // anchor's memory that this touch is already paid (`Anchor::met`).
    let mut again = the_swimming_body(&level, &props, (metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    let paid = again.energy();
    the_anchors_ask_at(&level, &props, &mut again, &mut anchors, None);
    assert_eq!(again.energy(), paid, "one touch of one swing is not paid twice, by anyone");

    // ON THE CHAIN AND NOT THE METAL: inside the 180×57 picture, away from its
    // metal — the chain takes nothing, and the touch that ended has re-armed
    // the next one.
    let mut on_the_chain = the_swimming_body(&level, &props, object.pos.left as f32 - 40.0, (metal.1 + metal.3) * 0.5);
    let chain_of_him = his_box(&on_the_chain);
    assert!(boxes_hit(chain_of_him, picture), "he stands inside that picture");
    assert!(!boxes_hit(chain_of_him, metal), "and nowhere in its metal");
    let untouched = on_the_chain.energy();
    the_anchors_ask_at(&level, &props, &mut on_the_chain, &mut anchors, None);
    assert_eq!(on_the_chain.energy(), untouched, "the chain of the picture takes nothing from a body");

    // THE PLAN THEY RIDE IS WHERE THEY STAND: both anchors ride ENA.03's
    // `plan1a`, which scrolls at 130/130, so a view at x=1 000 stands them
    // away from their authored posts. A body at the metal this test just used
    // pays nothing to a view that has moved it away, and pays at the metal's
    // new standing — where the picture draws it.
    let view = crate::follow::FollowCam::new(1_480.0, 300.0, 960.0, 540.0, 7_500.0, 574.0, props);
    assert_eq!(view.left, 1_000.0, "a view centred at x=1 480 of a 7 500-wide world stands at x=1 000");
    let shift = crate::present::plane_shift(&level.manifest.layers[2], &view);
    assert!(shift.0.abs() > 50.0, "and the plan the anchors ride has moved them: {shift:?}");
    assert_eq!(
        shift.1,
        view.top * (1.0 - 1.3),
        "on BOTH axes: the room rule pins a plan's own picture where the level left it no \
         room, and asks nothing of what the level placed on that plan"
    );
    let mut stayed = the_swimming_body(&level, &props, (metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    let still_full = stayed.energy();
    the_anchors_ask_at(&level, &props, &mut stayed, &mut anchors, Some(&view));
    assert_eq!(stayed.energy(), still_full, "the metal no longer stands where he does");
    let mut with_the_plan =
        the_swimming_body(&level, &props, (metal.0 + metal.2) * 0.5 + shift.0, (metal.1 + metal.3) * 0.5 + shift.1);
    let before = with_the_plan.energy();
    the_anchors_ask_at(&level, &props, &mut with_the_plan, &mut anchors, Some(&view));
    assert_eq!(before - with_the_plan.energy(), 30.0, "and he pays where the plan stands the anchor");

    // THE SWING RUNS ON THIS CLOCK, AND THE BOX BELONGS TO THE ROW IT REACHED:
    // asked about a body nowhere near the picture, the rows the level wrote
    // still move — the same rows the draw asks (`present::anchor_sprite`) — and
    // the metal the next body is asked against has moved with them.
    let first = anchors[0].row;
    let mut out_of_the_picture = the_swimming_body(&level, &props, 6_000.0, 300.0);
    for _ in 0..60 {
        the_anchors_ask_at(&level, &props, &mut out_of_the_picture, &mut anchors, None);
    }
    assert_ne!(
        anchors[0].row, first,
        "one second of the physics clock moves the chain-hung picture along its own rows"
    );
    let swung = anchors[0].the_anchors_part_of_the_picture(object, &level.manifest).expect("its metal on the new row");
    assert_ne!(swung, metal, "the metal of the new row is not the metal of the old one: {metal:?} → {swung:?}");
}

/// THE REACH STOPS AT THE METAL, NOT AT THE EDGE OF THE PICTURE'S CANVAS (the
/// owner's report of 2026-12-16: these two reach too far; the boxes are too
/// big). Read off the (1580,50) placement's opening row — a 254×111 cell drawn
/// by its (253,4) ring, so its metal hangs at the far corner and 254 px of the
/// cell's canvas is chain and air: the ask is the metal's own 60×60
/// (`level_build::ANCHOR_METAL_SIDE_PX`, the size the ink of both swings
/// measures), so a body at the top of that same picture — the canvas the row
/// used to price at 111×111 — pays nothing, and a body at its metal pays the
/// level's price. That canvas-wide box is what the reach was.
#[test]
fn the_anchor_asks_at_the_metal_and_never_at_the_cells_canvas() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let mut anchors = crate::level_build::the_chain_hung_anchors(&level.manifest);
    anchors.retain(|anchor| level.manifest.objects[anchor.object].pos.left == 1580);
    assert_eq!(anchors.len(), 1, "the one anchor this test stands at");
    let object = &level.manifest.objects[anchors[0].object];
    let metal = anchors[0].the_anchors_part_of_the_picture(object, &level.manifest).expect("its metal");
    assert_eq!(metal, (1327.0, 97.0, 1387.0, 157.0), "the metal's own size, at the end away from the ring");
    let picture = placed_picture_box(&level.manifest, object, 0, 0).expect("the picture that row draws");
    let his_box = |lion: &Lion| lion_body(&level, lion, None).expect("the gait the level states draws a body");

    // AT THE METAL: he pays.
    let mut on_the_metal = the_swimming_body(&level, &props, (metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    let paid = on_the_metal.energy();
    the_anchors_ask_at(&level, &props, &mut on_the_metal, &mut anchors, None);
    assert_eq!(paid - on_the_metal.energy(), 30.0, "the metal of the anchor costs the level's unpriced-hazard number");

    // THE SAME COLUMN, THE CANVAS ABOVE THE METAL: the top of that row's cell,
    // where the cell-wide box used to stand its price. The body is inside the
    // picture and nowhere in its metal, so this row asks nothing.
    let mut in_the_canvas = the_swimming_body(&level, &props, (metal.0 + metal.2) * 0.5, picture.1 + 4.0);
    let asked = his_box(&in_the_canvas);
    assert!(boxes_hit(asked, picture), "he stands inside that picture");
    assert!(!boxes_hit(asked, metal), "and nowhere in its metal: {metal:?} vs {asked:?}");
    let untouched = in_the_canvas.energy();
    the_anchors_ask_at(&level, &props, &mut in_the_canvas, &mut anchors, None);
    assert_eq!(in_the_canvas.energy(), untouched, "the canvas of the picture takes nothing from a body");
}
