//! The lion's throws: the stone gesture, the fruit its record writes,
//! and what cuts a throw short (§The throw in docs/gameplay-mechanics.md).

use super::*;

#[test]
fn a_temporary_support_stands_him_and_a_throw_faces_its_aim() {
    let mut lion = Lion::new(300.0, 610.0, Tunables::default());
    assert!(matches!(lion.action(), Action::Air), "unsupported: the flying pose");
    lion.set_temp_ground();
    assert!(lion.grounded(), "a gadget's surface grounds him");
    assert!(matches!(lion.action(), Action::Idle), "grounded: the standing pose");
    lion.launch(420.0, -260.0);
    assert!(matches!(lion.facing, Facing::Left), "the throw turns him toward its target");
    assert!(matches!(lion.action(), Action::Air), "and he flies off it");
}

/// `A_RZUT` is a gesture with a row list of its own: it runs exactly
/// those rows, with the feet planted and the body nowhere nearer the
/// target than it was, and then his arm is back. The caller watches
/// `throw_done` for the row it lets go at, so the count is part of
/// the contract, not an implementation detail.
#[test]
fn the_throw_gesture_runs_the_rows_its_record_writes() {
    let terrain = flat_terrain();
    let mut lion = Lion::new(400.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let (planted_centre, planted_foot_line) = (lion.centre, lion.foot_line);

    assert!(lion.start_throw(72, 71), "on the ground, asked once, it starts");
    assert_eq!(lion.action(), Action::Throw);
    let mut steps = 0;
    while lion.throwing() && steps < 400 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
        steps += 1;
        assert_eq!(lion.throw_done(), steps, "the count is the rows it has played");
        assert!(lion.grounded(), "the gesture never leaves the ground");
    }
    assert_eq!(steps, 72, "the rows the record writes are the rows it runs");
    assert!(!lion.throwing());
    assert_eq!(lion.action(), Action::Idle, "then his arm is back");
    assert_eq!((lion.centre, lion.foot_line), (planted_centre, planted_foot_line), "he throws standing still");
    lion.step(&StepInput::default(), &terrain, 2240.0);
    assert_eq!(lion.throw_done(), 0, "a finished gesture keeps no count");

    // Asked again while it is running, it is not a longer gesture.
    assert!(lion.start_throw(72, 71));
    assert!(!lion.start_throw(72, 71), "one gesture at a time");
    lion.step(&StepInput::default(), &terrain, 2240.0);
    assert!(lion.throwing());

    // Off the ground his script keeps a different record — the `i`
    // sheet's `A_RZUT_UP`, "the same ask on air" — and the same press
    // answers it there: the rows run, the body keeps flying (the air
    // record is not planted), and the release row is the air record's
    // own. The user asked for this on 2026-12-03: "isnt possible
    // throwing on jump, animation seems be in assets" — and it is.
    let mut air = Lion::new(400.0, 640.0, Tunables::default());
    settle(&mut air, &terrain);
    let jump = StepInput {
        dir: 1,
        push: 1,
        jump_pressed: true,
        jump_held: true,
        up: false,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        throw_pressed: false,
        use_held: false,
    };
    for _ in 0..20 {
        air.step(&jump, &terrain, 2240.0);
    }
    assert!(!air.grounded(), "he is off the ground");
    let vy_rise = air.speed_down;
    assert!(air.start_throw(48, 47), "the ask runs the air record");
    assert_eq!(air.action(), Action::ThrowUp, "and his action is the air throw");
    air.step(&jump, &terrain, 2240.0);
    assert_eq!(air.throw_done(), 1, "its rows count like any other");
    assert!(air.speed_down > vy_rise, "and the flight decelerates under it as any jump's does");
    assert!(!air.grounded(), "the gesture is not planted on air");
    assert_eq!(air.throw_release_at(), 47, "released at the AIR record's row");
}

/// A blow is raised over every state (`AC_ENEMY_ATC` out of `A_RZUT`
/// in his own record): the gesture stops, and its release count goes
/// with it — the fruit was never let go, so it is still in the bag.
#[test]
fn a_blow_cancels_a_throw_before_the_hand_opens() {
    let terrain = flat_terrain();
    let mut lion = Lion::new(400.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.start_throw(72, 71));
    for _ in 0..30 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert_eq!(lion.throw_done(), 30, "the count is where the caller can see it");
    assert!(lion.hit_from(500.0, LION_CONTACT_DAMAGE, 24));
    assert!(!lion.throwing(), "the blow answers the gesture");
    assert_eq!(lion.action(), Action::Hit);
    assert_eq!(lion.throw_done(), 0, "so no later tick can let go of anything");

    // The other states answer the same way: a throw is not asked for
    // in the middle of another one, and does not start over a blow.
    assert!(!lion.start_throw(72, 71), "not while he is reeling");
}

/// The look gestures answer at the walk's rhythm, not at 4x it.
/// The record writes its rows at the 4x state-feed clock and every
/// state whose timing can be read against the record runs at it —
/// these two were left at full source milliseconds, 1.7 s a glance
/// and 1.9 s a crouch, while the walk the player was just steering
/// runs a cycle in half a second (the user, 2026-11-30: "looking
/// up, and looking down animations are to slow in relation to lion
/// movement"). The rows are not touched and nothing is re-drawn:
/// the same rows in the same order on the clock the record's own
/// row grammar names (`rows::TIME_FEED_SCALE`).
/// A held look key is ONE gesture, held — and it answers at the
/// walk's rhythm. Both halves came from the same report and its
/// follow-up (2026-11-30): "looking up, and looking down
/// animations are to slow in relation to lion movement" — at full
/// source milliseconds the crouch settled in ~1 s against a 0.5 s
/// walk — and then "animation of looking up and looking down is
/// looped": the cycle did not just repeat, every round took the
/// crouch back THROUGH STANDING and the glance back THROUGH LEVEL
/// EYES, a repeating wait returning to frames without the very
/// thing it waits with. The authored word for the held crouch is
/// one row of its own: `WAIT !K_DOWN`.
#[test]
fn a_held_look_gesture_holds_its_look_instead_of_cycling_it() {
    let manifest = zaria();
    for (state, art, what, wait_at, hold_frame) in
        [("A_LOOKUP", "look_up", "looking up", None, 5), ("A_LOOKDOWN", "look_dn", "crouching", Some(4), 4)]
    {
        let timeline = look_timeline(&manifest.animations, state, art, wait_at).expect("the level writes the gesture");
        // The frame a held key rests on is the look itself — the
        // crouch cut at its `WAIT` row, the glance already ending
        // on its glance.
        assert_eq!(
            timeline.timeline.last().map(|(frame_index, _)| *frame_index),
            Some(hold_frame),
            "{what} must HOLD the look, not cycle through the sheet"
        );
        // One way in, at the state-feed clock, no slower than the
        // walk's cycle.
        let settle: f32 =
            timeline.timeline.iter().map(|(_, row_ms)| *row_ms as f32).sum::<f32>() / 1_000.0 / rows::TIME_FEED_SCALE;
        assert!(
            settle <= playback::Animator::WALK_CYCLE_SECONDS,
            "{what} settles in {settle} s — the walk the player was just \
                 steering cycles in {} and the gesture may not answer slower",
            playback::Animator::WALK_CYCLE_SECONDS
        );
        // And once in, nothing comes back: two seconds of a held
        // key shows the way-in rows exactly once, then the hold.
        let mut animator = playback::Animator::new();
        animator.set_timeline(&timeline, rows::look_tempo(&timeline));
        let rows: Vec<usize> = (0..240).map(|_| animator.advance_entry(1.0 / 120.0)).collect();
        let last = timeline.timeline.len() - 1;
        let first_hold = rows.iter().position(|row| *row == last).expect("the way in reaches its hold");
        assert_eq!(rows[0], 0, "{what} starts at the top of the way in");
        assert!(
            rows[first_hold..].iter().all(|row| *row == last),
            "{what} cycled back out of its hold after {first_hold} ticks: \
                 {:?}..{:?}",
            &rows[first_hold..first_hold + 6],
            &rows[rows.len() - 3..]
        );
        // …and the way in itself happened at most once — no frame
        // of the way in comes back once the hold has begun.
        assert!(!rows[first_hold..].contains(&0), "{what} returned to the top of its way in under a held key");
    }
}

/// A BOUND TAKEN FROM A SPRING IS THE LEVEL'S ONE AIR (the user,
/// 2026-12-04, at ZARIA.02's rope — "when im pressing button forward on
/// rope lion barerly moving forward", and asked how it should answer:
/// "when lion is bumped up it should works similar like during jump in
/// air"). This engine had been scaling a bouncing lion's sideways intent
/// down while a rope owned him; that is superseded, and what pins the
/// new law is that the two ways up — his own key, or a machine's
/// impulse — reach the same sideways speed at the same air cost. The
/// only difference between them is the height, which is the machine's
/// number, never his control (`gadgets::ROPE_BOUNCE`).
#[test]
fn a_machines_throw_leaves_his_air_his_own() {
    let props = Tunables::default();
    let ground = flat_terrain();
    let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };

    // His own jump, from the flat ground up.
    let mut jumped = Lion::new(700.0, 300.0, props);
    let mut air_ticks = 0;
    let mut jump_vx: f32 = 0.0;
    for _ in 0..200 {
        jumped.step(&StepInput { push: 1, ..walk }, &ground, 2240.0);
        if !jumped.grounded() {
            air_ticks += 1;
            jump_vx = jump_vx.max(-jumped.speed_across);
        }
    }

    // The machine's throw: `Lion::bounce`, which is every machine's way
    // of letting a body go, the roped spring's `rope_throw` among them.
    let mut thrown = Lion::new(700.0, 300.0, props);
    thrown.bounce(props.rope_bounce);
    let mut thrown_ticks = 0;
    let mut thrown_vx: f32 = 0.0;
    for _ in 0..200 {
        thrown.step(&walk, &ground, 2240.0);
        if !thrown.grounded() {
            thrown_ticks += 1;
            thrown_vx = thrown_vx.max(-thrown.speed_across);
        }
    }

    assert!(air_ticks > 20 && thrown_ticks > 20, "both are air: {air_ticks} and {thrown_ticks} ticks");
    assert!(
        jump_vx >= props.air_intent * 0.9 && thrown_vx >= props.air_intent * 0.9,
        "a held key answers at the level's air speed ({:.0} px/s) in his own jump ({jump_vx:.0}) and in a machine's throw ({thrown_vx:.0}) alike",
        props.air_intent
    );
    assert!(thrown_vx - jump_vx < 1.0, "the two airs are the same air: {jump_vx:.0} px/s against {thrown_vx:.0}");
}
