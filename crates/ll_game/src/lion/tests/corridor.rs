//! The corridor that carries him: the water his own lane blocks make,
//! the floor it puts under an asked eastward velocity, and the far wall
//! past which his view owes no ground back (§The corridor that carries
//! him in docs/gameplay-mechanics.md).

use super::*;

/// A corridor measured between two columns, installed the way the load
/// installs it (`world`'s pass calls `level_build::corridor_current`
/// and says the answer to the body, `Lion::set_his_levels_current`).
fn lion_carried_between(west: f32, east: f32, at: f32) -> Lion {
    let mut lion = Lion::new(at, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_levels_current(CorridorCurrent::between(west, east));
    lion
}

/// THE CORRIDOR'S WATER MOVES EAST ON ITS OWN: a body stood in it with
/// no key held goes east at the corridor's pace. CITED, NOT DROPPED:
/// the control order of 2026-12-16 asks the gait's own thrust of the
/// swim key, and this is untouched — the carry is the water's ask, not
/// his, and it is a floor under the asked velocity, not an added push.
#[test]
fn the_corridor_carries_a_body_with_no_key_held() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = lion_carried_between(2_000.0, 4_000.0, 3_000.0);
    let still = StepInput::default();
    // The water takes the body to its pace at the gait's own
    // acceleration (`SWIM_ACCEL`: 0.33 s to 150 px/s); the measurement
    // below is asked after that ramp, at the pace itself.
    for _ in 0..60 {
        lion.step(&still, &water, 7_500.0);
    }
    assert!(
        lion.speed_across >= lion.props.corridor_current_px_s - 0.01,
        "the gait settles at the corridor's pace, not at the gait's own cap: {}",
        lion.speed_across
    );
    let stood_at = lion.centre;
    for _ in 0..120 {
        lion.step(&still, &water, 7_500.0);
    }
    let travelled = lion.centre - stood_at;
    assert!(
        (travelled - lion.props.corridor_current_px_s).abs() < 0.5,
        "one second of corridor is one second at its pace: {travelled}"
    );
}

/// THE FLOOR IS NOT A KEY AND NOT A FACE HE CAN ROW AGAINST: a held
/// back key — aimed, and driven, his own thrust at the gait's cap —
/// cannot pull a body west through the corridor. The owner's ask of
/// 2026-12-16 is the unavoidable carry; his keys keep their aim, their
/// steer and their tool, and they do not keep a way back.
#[test]
fn a_rowed_back_key_cannot_pull_him_west_through_the_corridor() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = lion_carried_between(2_000.0, 4_000.0, 3_000.0);
    let rowing_west = StepInput { dir: -1, push: -1, jump_held: true, ..StepInput::default() };
    for _ in 0..120 {
        lion.step(&rowing_west, &water, 7_500.0);
    }
    assert!(lion.centre > 3_000.0, "he is east of where he stood: {}", lion.centre);
    assert!(
        lion.speed_across >= lion.props.corridor_current_px_s - 0.01,
        "his own westward thrust never takes the corridor's pace away: {}",
        lion.speed_across
    );
    assert_eq!(lion.facing, Facing::Left, "and the key still aims him, as the control order of 2026-12-16 says");
}

/// THE BAND IS THE LEVELS MEASURE, BOTH ENDS: west of the corridor's
/// mouth the water asks nothing of him — that is the first stage, and
/// it is his own speed — and east of its far wall the same. Past that
/// wall the ask that closes the way back is the view's
/// (`FollowCam::keep_his_ground`), and the body answers that it stands
/// there.
#[test]
fn nothing_carries_him_outside_the_corridor_the_level_measured() {
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();
    let mut short_of_the_mouth = lion_carried_between(2_000.0, 4_000.0, 1_900.0);
    for _ in 0..120 {
        short_of_the_mouth.step(&still, &water, 7_500.0);
    }
    assert!(
        (short_of_the_mouth.centre - 1_900.0).abs() < 0.01,
        "the teaching water before the corridor holds its own: {}",
        short_of_the_mouth.centre
    );
    assert!(!short_of_the_mouth.stands_in_his_levels_corridor());
    assert!(!short_of_the_mouth.stands_past_his_levels_corridor());

    let mut past_the_far_wall = lion_carried_between(2_000.0, 4_000.0, 4_010.0);
    for _ in 0..120 {
        past_the_far_wall.step(&still, &water, 7_500.0);
    }
    assert!(
        (past_the_far_wall.centre - 4_010.0).abs() < 0.01,
        "the water past the corridor is the level's ride, not the corridor: {}",
        past_the_far_wall.centre
    );
    assert!(past_the_far_wall.stands_past_his_levels_corridor(), "the view is asked to hold its ground from here");

    // …and inside the band the carry holds while he is in it: the same
    // body a few px west of that wall is the corridor's case.
    let mut inside = lion_carried_between(2_000.0, 4_000.0, 3_990.0);
    assert!(inside.stands_in_his_levels_corridor() && !inside.stands_past_his_levels_corridor());
}

/// THE WAY BACK CLOSES ONCE AND STAYS CLOSED. The ask is latched at the
/// first centre east of the far wall, because the face it puts on the
/// picture's left edge holds the body back west of that line — asked afresh
/// each frame, the way back would open again the moment the face did. Only a
/// place the level names west of the wall opens it: the life law sending him
/// back to its own crown.
#[test]
fn the_way_back_closes_at_the_far_wall_and_reopens_only_where_the_level_names_a_place() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = lion_carried_between(2_000.0, 4_000.0, 3_990.0);
    let still = StepInput::default();
    assert!(!lion.stands_past_his_levels_corridor(), "stood inside the corridor the way back stands open");
    for _ in 0..240 {
        lion.step(&still, &water, 7_500.0);
    }
    assert!(lion.centre > 4_000.0, "the corridor carried him past its own far wall: {}", lion.centre);
    assert!(lion.stands_past_his_levels_corridor(), "and the view is asked to hold its ground");
    lion.centre = 1_000.0;
    assert!(lion.stands_past_his_levels_corridor(), "a body that rows back west does not re-open the way back");
    lion.respawn(1_500.0, 350.0);
    assert!(!lion.stands_past_his_levels_corridor(), "a place the level named is where its view stands");
}

/// ONE RULE, EVERY STATE THAT MEETS IT: a body stood on the floor of
/// the corridor is in the same water as a body swimming in it, so the
/// seabed walk is carried by the corridor too. Without this the carry
/// would stop whenever he touched the bottom, which is the hole the
/// same word would have reported the next day.
#[test]
fn the_seabed_of_a_corridor_is_carried_like_its_water() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(7_500, 500)]], 574.0);
    let mut lion = Lion::new(3_000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_levels_current(CorridorCurrent::between(2_000.0, 4_000.0));
    let down = StepInput { down: true, jump_held: true, ..StepInput::default() };
    for _ in 0..400 {
        lion.step(&down, &floor, 7_500.0);
    }
    assert!(lion.grounded(), "his feet stand on the corridor's bottom");
    let was = lion.centre;
    let still = StepInput::default();
    for _ in 0..120 {
        lion.step(&still, &floor, 7_500.0);
    }
    assert!(
        lion.centre - was > lion.props.corridor_current_px_s * 0.9,
        "the floor of a corridor does not put an end to its current: {} px in a second",
        lion.centre - was
    );
}

/// THE BAND STEERS HIM WITH THE ARROWS ALONE (the owner's word of
/// 2026-12-16, docs/JOURNAL.md — in the carried water the arrows steer
/// and the swim key is not asked): where the current holds him, the
/// vertical keys ask their line with no swim key — the water drives,
/// the arrows aim. CITED, NOT DROPPED: outside the band the control order of
/// 2026-12-16 is the whole law — the same body, the same held up key,
/// a corridor away only glides and holds its depth — and the last arm
/// below shows the drive still answers there as it always did.
#[test]
fn the_carried_water_answers_the_arrows_without_the_swim_key() {
    let water = Terrain::from_polylines(&[], 574.0);
    let up_no_drive = StepInput { up: true, ..StepInput::default() };

    let mut carried = lion_carried_between(2_000.0, 4_000.0, 3_000.0);
    // Stood where a swimmer stands in a 700 px world, well clear of
    // the roof clamp at the top edge: the ask, not the ceiling, is
    // what this measures.
    carried.foot_line = 450.0;
    for _ in 0..60 {
        carried.step(&up_no_drive, &water, 7_500.0);
    }
    assert!(
        carried.speed_down <= -carried.props.swim_speed + 0.01,
        "the held up key climbs the carried body at the gait's own cap: {}",
        carried.speed_down
    );
    let depth_at = carried.foot_line;
    for _ in 0..120 {
        carried.step(&up_no_drive, &water, 7_500.0);
    }
    assert!(
        carried.foot_line < depth_at - carried.props.swim_speed * 0.9,
        "one second of the held arrow is one second of climb: {}",
        carried.foot_line
    );

    // The down key answers the same way, and the current keeps its
    // floor while he steers: the two laws are one band, not two.
    let mut descending = lion_carried_between(2_000.0, 4_000.0, 3_000.0);
    let down_no_drive = StepInput { down: true, ..StepInput::default() };
    for _ in 0..120 {
        descending.step(&down_no_drive, &water, 7_500.0);
    }
    assert!(
        descending.speed_down >= descending.props.swim_speed - 0.01,
        "the down key descends him: {}",
        descending.speed_down
    );
    assert!(
        descending.speed_across >= descending.props.corridor_current_px_s - 0.01,
        "steering never takes the water's pace away: {}",
        descending.speed_across
    );

    // A corridor away, the same stillness-of-thrust holds the old law:
    // the aim alone tilts him, it does not move him.
    let mut outside = lion_carried_between(2_000.0, 4_000.0, 1_900.0);
    for _ in 0..120 {
        outside.step(&up_no_drive, &water, 7_500.0);
    }
    assert_eq!(
        outside.speed_down, 0.0,
        "west of the mouth the swim key gates the vertical ask, as the control order says"
    );
    let driven_up = StepInput { up: true, jump_held: true, ..StepInput::default() };
    for _ in 0..60 {
        outside.step(&driven_up, &water, 7_500.0);
    }
    assert!(outside.speed_down < 0.0, "and the drive still answers it there: {}", outside.speed_down);
}

/// A LEVEL THAT DREW NO CORRIDOR IS ASKED NOTHING: no band installed,
/// the gait answers its keys exactly as it did before this law — the
/// scope is the level's lane blocks, never a level name.
#[test]
fn a_level_that_drew_no_corridor_keeps_its_gaits_own_ask() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(3_000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let still = StepInput::default();
    for _ in 0..120 {
        lion.step(&still, &water, 7_500.0);
    }
    assert_eq!(lion.speed_across, 0.0, "no corridor, no carry: the water holds him where he stood");
    assert!(!lion.stands_in_his_levels_corridor() && !lion.stands_past_his_levels_corridor());
}
