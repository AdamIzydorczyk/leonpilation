//! The mount ride (the v0.4 order, C4).

use super::*;

// ── The mount ride (the v0.4 order, C4) ────────────────────────────

/// THE MOUNT ANSWERS THE REINS IN HIS HAND, ASKED WITH THE KEY, AND
/// NOTHING ELSE RIDES: the arrival is the level's `ZONE`, the slot is
/// the player's and the key is his — each half asked of its own owner,
/// and the ride opens only at their meeting. A body at the mark with
/// empty hands asks nothing; the reins carried and selected with the
/// key held still ask nothing until the key is pressed; and the key
/// with another slot in hand asks nothing either. The mark itself
/// answers once, not every tick after.
#[test]
fn the_mount_answers_the_reins_at_the_mark_and_an_empty_hands_arrival_is_refused() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark());
    // At the mark, hands empty: nothing mounts. (Said from the
    // caller's side, as `step_bodies` says it every tick.)
    lion.tell_of_his_tool(None);
    for _ in 0..10 {
        lion.step(&the_key_at_the_mark(), &water, 7500.0);
    }
    assert_eq!(lion.mounted_on(), None, "the mark asks the reins too — arrival and the key are not the ask");
    // The reins in his hand, and the key pressed every tick except
    // one: the carry alone and the key alone each ask nothing, and
    // only their meeting opens the ride.
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    lion.step(&StepInput::default(), &water, 7500.0);
    assert_eq!(lion.mounted_on(), None, "carrying them is not using them — the key is the gesture");
    lion.step(&the_key_at_the_mark(), &water, 7500.0);
    assert_eq!(lion.mounted_on(), Some(77), "the reins in his hand, asked with the key: the ride opens");
    // The meet's edge fires once, for the picture's hand-off.
    assert_eq!(lion.take_mount_boarded(), Some(77), "the placed mount goes out of the world once");
    assert_eq!(lion.take_mount_boarded(), None, "and not again");
    assert_eq!(
        lion.ride_drive(),
        Some((lion.props.mount_ride_speed, Some(lion.props.mount_ride_carry_view))),
        "the level holds the view's pace — and holds the seated pair at the MIDDLE of its picture, \
         the owner's word at the seahorse of 2026-12-16 (`follow::MOUNT_RIDE_CARRY_VIEW`)"
    );
}

/// THE MEET IS ASKED AT THE ENGINE'S REACH AROUND THE MARK, NOT AT
/// THE MARK'S OWN TWELVE PIXELS (the owner, 2026-12-16: the
/// interaction area for the reins should be increased — and the
/// measurement it answers: this level's water floats a swimming lion
/// at a foot line ABOVE the zone's top, so the exact-extent ask could
/// not be met at the surface). A body above the mark's band, beside
/// it, and below it — each outside the authored extent and inside
/// mount_meet_reach_px — is met; a body a clear screen west is not.
#[test]
fn the_reins_answer_across_the_marks_reach_and_not_past_it() {
    let water = Terrain::from_polylines(&[], 574.0);
    // Above the band: where the surface floats this level's swimmer.
    let mut at_the_surface = Lion::new(5050.0, 430.0, Tunables::default());
    at_the_surface.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    at_the_surface.set_his_mount(ena_mount_mark());
    at_the_surface.tell_of_his_tool(Some(ItemKind::Reins));
    at_the_surface.step(&the_key_at_the_mark(), &water, 7500.0);
    assert_eq!(
        at_the_surface.mounted_on(),
        Some(77),
        "a body floated a px above the mark's own top is AT the mark now"
    );
    // West of the mark, at the level's own swim line: the corridor's
    // approach meets without hunting for a pixel.
    let mut on_the_approach = Lion::new(4960.0, 470.0, Tunables::default());
    on_the_approach.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    on_the_approach.set_his_mount(ena_mount_mark());
    on_the_approach.tell_of_his_tool(Some(ItemKind::Reins));
    on_the_approach.step(&the_key_at_the_mark(), &water, 7500.0);
    assert_eq!(on_the_approach.mounted_on(), Some(77), "the reach opens west of the authored extent too");
    // A clear screen west, with the same press: no mount anywhere near.
    let mut away = Lion::new(4700.0, 470.0, Tunables::default());
    away.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    away.set_his_mount(ena_mount_mark());
    away.tell_of_his_tool(Some(ItemKind::Reins));
    for _ in 0..10 {
        away.step(&the_key_at_the_mark(), &water, 7500.0);
    }
    assert_eq!(away.mounted_on(), None, "the reach is the engine's reach, not an open sea");
}

/// THE RIDE CARRIES HIM EAST THROUGH THE WALL, AND THE SEABED NEVER
/// SETS HIM DOWN: the drive is the constant its header cites
/// (`MOUNT_RIDE_SPEED`, cited absence), the wall ENA.03 builds at
/// x=5 170 across the whole height stands for every other body and
/// is passed by this one, and feet finding the bottom stop the feet
/// only — `AC_DUP`'s stand belongs to a body that swims by itself.
#[test]
fn the_ride_carries_him_through_the_wall_the_level_builds_and_never_stands_at_the_bottom() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    // He arrives swimming — the gait is running before the meet, as
    // it is in the level.
    let mut lion = Lion::new(4990.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark());
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    // The reins in his hand and the key pressed on every one of these
    // steps: the meet asks the press, and it is the mark that decides
    // which press answers — so a test that swims through the zone holds
    // the press out and lets the level's box do the asking. The swim
    // key drives him east to the mark (the control order of 2026-12-16);
    // the reins key stays the mount's own ask.
    let swim = StepInput { dir: 1, push: 1, jump_held: true, use_pressed: true, ..StepInput::default() };
    for _ in 0..60 {
        lion.step(&swim, &sea, 7500.0);
    }
    assert_eq!(lion.mounted_on(), Some(77), "the swim reaches the mark and the mount answers");
    // The ride: east at the constant, every tick, whatever keys do
    // and whatever face stands in the way.
    let (mut x0, mut y0) = (lion.centre, lion.foot_line);
    let per_tick = lion.props.mount_ride_speed * PHYS_DT;
    let hold = StepInput::default();
    for _ in 0..200 {
        lion.step(&hold, &sea, 7500.0);
        assert_eq!(
            lion.mounted_on(),
            Some(77),
            "no mark the level wrote has been reached yet — this run stops short of the corridor's mouth"
        );
        assert!((lion.centre - x0 - per_tick).abs() < 0.001, "the drive is the constant, not a key");
        x0 = lion.centre;
        y0 = lion.foot_line;
    }
    assert!(x0 > 5170.0, "the wall at x=5 170 stood for the swimmer and the ride passed through it");
    // The vertical stays the gait's: the down key carries him to the
    // bottom the corridor has, and only to it.
    let down = StepInput { down: true, ..StepInput::default() };
    for _ in 0..60 {
        lion.step(&down, &sea, 7500.0);
        y0 = lion.foot_line;
    }
    assert!(y0 > 520.0, "the ride's own gait sank him toward the seabed: y={y0:.0}");
    // The seabed: feet to the line, feet stop, the ride runs on.
    for _ in 0..120 {
        lion.step(&down, &sea, 7500.0);
    }
    assert!(
        lion.foot_line >= 559.0 && lion.foot_line <= 575.0,
        "the feet stay on the authored line: {}",
        lion.foot_line
    );
    assert_eq!(lion.mounted_on(), Some(77), "the drive does not set him down at the bottom");
    // The ride carries him to the mark the level stands at its own
    // corridor mouth — the east face of its `ZONE` (5 170,0,5 300,1000)
    // — and holds there with the feet still on the authored line (the
    // owner at the window, 2026-12-16, his hand drawn across the picture
    // from the meet: the ride ends at the end of that line; the level's
    // own region is that end). CITED AS REPLACED: this pin once let the
    // ride run the corridor's whole length to the world's face.
    assert!(
        (lion.centre - (ENA_CORRIDOR_FACE - BODY_HALF)).abs() < 0.01,
        "the ride stops at the mark the level stands and holds him there: x={:.0}",
        lion.centre
    );
}

/// NO HIT POSE INTERRUPTS THE RIDE: the blow spends its cost and its
/// picture like anywhere in the medium — the gait already runs
/// under a reaction — and the drive does not wait for it.
#[test]
fn a_blow_while_ridden_spends_its_cost_and_the_drive_does_not_wait() {
    let sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    let mut lion = Lion::new(5015.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark());
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    assert_eq!(lion.mounted_on(), Some(77));
    let before = lion.centre;
    let energy_before = lion.energy();
    assert!(lion.hit_from(5015.0 + 28.0, 10.0, 30), "the blow lands and costs — the same ask as everywhere else");
    assert!(lion.energy() < energy_before, "what a blow costs, combat answers unchanged");
    for _ in 0..20 {
        lion.step(&StepInput::default(), &sea, 7500.0);
    }
    assert_eq!(lion.mounted_on(), Some(77), "no hit pose ends the ride");
    assert!(lion.centre - before > 20.0 * lion.props.mount_ride_speed * PHYS_DT - 0.001, "and no hit pose brakes it");
}

/// THE RESPAWN DROPS THE RIDE WITH EVERYTHING ELSE: the level's mark
/// and mount stay for the new life — reaching it again with the reins
/// is the same one law — but the body of the spent life rides
/// nothing.
#[test]
fn a_spent_life_ends_the_ride_and_the_level_keeps_its_mark() {
    let sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    let mut lion = Lion::new(5015.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark());
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    assert_eq!(lion.mounted_on(), Some(77));
    assert!(lion.hit_from(5015.0, 1_000.0, 30), "a blow that spends the life");
    assert_eq!(lion.energy(), 0.0, "the blow spends it to nothing");
    // The caller's law (`lib`'s death edge): a spent life deflates —
    // its rows run above the ride in the step order, and the ride is
    // not what ends on them. The world asks the next life; so does
    // the test.
    lion.start_deflating(20);
    assert!(lion.deflating(), "the deflation runs above the ride in the step order");
    for _ in 0..25 {
        lion.step(&StepInput::default(), &sea, 7500.0);
    }
    assert!(!lion.deflating(), "its rows end at their own clock");
    lion.respawn(5014.0, 500.0);
    assert_eq!(lion.mounted_on(), None, "the respawn drops the ride with everything else");
    // From the respawn place — still near the mark, still carrying,
    // and asked with the key again — the same meeting answers again.
    for _ in 0..4 {
        lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    }
    assert_eq!(lion.mounted_on(), Some(77), "the mark and the mount belong to the level, not to the life");
}
