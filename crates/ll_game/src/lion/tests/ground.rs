//! Standing ground: the walk, the jump and the tap hop, the tempo and
//! playback pins, and the plain ground keys (§Look and crouch in
//! docs/gameplay-mechanics.md).

use super::*;

#[test]
fn lands_and_walks_on_the_ground() {
    let mut lion = Lion::new(100.0, 640.0, Tunables::default()); // spawn slightly above ground
    let terrain = flat_terrain();
    settle(&mut lion, &terrain);
    assert!((lion.foot_line - 680.0).abs() < 0.01);

    let input = StepInput {
        dir: 1,
        push: 1,
        jump_pressed: false,
        jump_held: false,
        up: false,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        use_held: false,
        throw_pressed: false,
    };
    for _ in 0..30 {
        lion.step(&input, &terrain, 2240.0);
    }
    // 0.25 s at 100 px/s from rest: 10-tick accel ramp, then top
    // speed → ~21 px of travel.
    assert!((lion.centre - 120.7).abs() < 2.0);
    assert!(lion.grounded());
    assert_eq!(lion.action(), Action::Walk);
}

#[test]
fn full_jump_reaches_the_designed_apex() {
    let mut lion = Lion::new(500.0, 680.0, Tunables::default());
    let terrain = flat_terrain();
    settle(&mut lion, &terrain);
    let start_foot_line = lion.foot_line;
    let mut apex = start_foot_line;
    for tick in 0..230 {
        let input = StepInput {
            dir: 0,

            push: 0,
            jump_pressed: tick == 0,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        lion.step(&input, &terrain, 2240.0);
        apex = apex.min(lion.foot_line);
    }
    let height = start_foot_line - apex;
    // Design target 113 px of arc — the window the two levels' own
    // geometry leaves. It must stay ≥ ~111 so ZARIA.01's first hop,
    // (700,640) → (823,551), still clears the rock's edge (measured:
    // 480 → 109 px lands short, at (825,691)); and it must stay < 121
    // so ZARIA.02's walkway (1294,569)-(1361,569), 121 px over the
    // floor, never answers a ground hop (measured: 520 → 127 px stands
    // the lion on it from x=1300, 1330 and 1360; 490 → 113 px never
    // does). The shipped value is 490; the pin keeps both sides.
    assert!((111.0..=119.0).contains(&height), "apex height was {height}");
    assert!(lion.grounded(), "lands back on the floor");
}

#[test]
fn tap_hop_is_about_a_quarter_of_the_full_jump() {
    let mut lion = Lion::new(500.0, 680.0, Tunables::default());
    let terrain = flat_terrain();
    settle(&mut lion, &terrain);
    let start_foot_line = lion.foot_line;

    let mut apex = start_foot_line;
    for tick in 0..140 {
        let input = StepInput {
            dir: 0,

            push: 0,
            jump_pressed: tick == 0,
            jump_held: tick == 0, // released immediately: tap hop
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        lion.step(&input, &terrain, 2240.0);
        apex = apex.min(lion.foot_line);
    }
    let height = start_foot_line - apex;
    assert!((18.0..34.0).contains(&height), "tap hop was {height} px");
}

#[test]
fn coyote_time_graces_the_ledge_escape_for_12_ticks() {
    let edge = Terrain::from_polylines(&[vec![pt(-100, 680), pt(400, 680)]], 700.0);

    let try_after = |grace_ticks: i64| {
        let mut lion = Lion::new(300.0, 680.0, Tunables::default());
        // last grounded step, then press exactly `grace_ticks` after
        // the last ground refresh — measuring against the same stamp
        // the physics uses.
        let mut last_ground: Option<i64> = None;
        let mut press_at: Option<i64> = None;
        let mut apex = 680.0f32;
        for tick in 0..300 {
            if lion.grounding.is_some() {
                last_ground = Some(tick as i64);
            }
            let press = lion.grounding.is_none()
                && last_ground.is_some_and(|ground| tick as i64 - ground == grace_ticks)
                && press_at.is_none();
            if press {
                press_at = Some(tick as i64);
            }
            let held = press_at.is_some_and(|press| tick as i64 <= press + 40);
            let input = StepInput {
                dir: 1,
                push: 1,
                jump_pressed: press,
                jump_held: held,
                up: false,
                down: false,
                equip_pressed: false,
                use_pressed: false,
                use_held: false,
                throw_pressed: false,
            };
            lion.step(&input, &edge, 2240.0);
            if press_at.is_some() {
                apex = apex.min(lion.foot_line);
            }
        }
        680.0 - apex
    };

    assert!(try_after(10) > 40.0, "10 ticks after the ledge: jump must work");
    assert!(try_after(12) > 40.0, "12 ticks (the exact window): jump must work");
    assert!(try_after(13) < 1.0, "13 ticks: grace is over, no jump");
}

#[test]
fn buffered_press_fires_on_landing() {
    let terrain = flat_terrain();
    let mut lion = Lion::new(500.0, 500.0, Tunables::default()); // falling from a height

    let mut pressed = false;
    let mut landed_foot_line = 0.0;
    let mut lowest_after_landing = f32::MAX;
    for _ in 0..400 {
        // Press a few ticks before contact: the buffer must survive
        // the remaining fall and fire on the landing tick.
        let press = !pressed && lion.speed_down > 0.0 && (680.0 - lion.foot_line) <= 10.0;
        let input = StepInput {
            dir: 0,
            push: 0,
            jump_pressed: press,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            use_held: false,
            throw_pressed: false,
        };
        lion.step(&input, &terrain, 2240.0);
        pressed |= press;
        if landed_foot_line == 0.0 && lion.grounded() {
            landed_foot_line = lion.foot_line;
        } else if landed_foot_line > 0.0 {
            lowest_after_landing = lowest_after_landing.min(lion.foot_line);
        }
    }
    assert!(pressed, "the press should have fired near contact");
    assert!(landed_foot_line > 0.0, "the lion should have landed");
    let rise = landed_foot_line - lowest_after_landing;
    // Held through the buffer window → full jump, not the cut hop.
    assert!(rise > 60.0, "buffered press must jump after landing (rose {rise})");
}

#[test]
fn falling_below_the_world_is_death() {
    let pit = Terrain::from_polylines(&[], 700.0);
    let mut lion = Lion::new(500.0, 600.0, Tunables::default());
    let input = StepInput::default();
    for _ in 0..60 {
        lion.step(&input, &pit, 2240.0);
    }
    assert!(lion.fell_out_of_the_world(700.0));
}

#[test]
fn walk_timeline_uses_source_frame_order() {
    let mut animator = Animator::new();
    animator.set_timeline(&walk(), Tempo::Cycle(0.4));
    assert_eq!(animator.advance(0.0), 9);
    assert_eq!(animator.advance(0.1), 10);
    assert_eq!(animator.advance(0.1), 11);
    assert_eq!(animator.advance(0.2), 9); // exactly one cycle later: wraps
}

#[test]
fn legacy_tempos_use_source_durations() {
    // 0.1s, 0.1s, 0.3s per entry (units are milliseconds).
    let timeline = StateTimeline {
        state: "A_TEST".into(),
        sheet: "x".into(),
        timeline: vec![(4, 100), (5, 100), (6, 300)],
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // The level's own word for what this state sounds like; these
        // fixtures are about the body, not the sound.
        sound: None,
        // The `time=` word is the box's own open-for; these fixtures are
        // about the body. (The schema fixture pins it below.)
        time: None,
        physics: None,
        pull: Vec::new(),
    };
    let mut hold_animator = Animator::new();
    hold_animator.set_timeline(&timeline, Tempo::LegacyHold);
    assert_eq!(hold_animator.advance(0.05), 4); // t=0.05, entry 1 [0, 0.1)
    assert_eq!(hold_animator.advance(0.05), 5); // t=0.10, entry 2 [0.1, 0.2)
    assert_eq!(hold_animator.advance(0.10), 6); // t=0.20, entry 3 [0.2, 0.5)
    assert_eq!(hold_animator.advance(5.0), 6); // holds the last entry, never replays

    let mut loop_animator = Animator::new();
    loop_animator.set_timeline(&timeline, Tempo::LegacyLoop);
    loop_animator.advance(0.5); // completes the cycle exactly → wraps to the start
    assert_eq!(loop_animator.advance(0.01), 4);
}

#[test]
fn playback_is_frame_rate_independent() {
    let clock_at = |dt: f32| {
        let mut animator = Animator::new();
        animator.set_timeline(&walk(), Tempo::Cycle(0.8));
        let steps = (1.2 / dt).round() as usize;
        for _ in 0..steps {
            animator.advance(dt);
        }
        animator.clock()
    };
    let (slow, fast) = (clock_at(1.0 / 30.0), clock_at(1.0 / 120.0));
    let raw = (slow - fast).abs();
    let circ = raw.min(0.8 - raw);
    assert!(circ < 1e-3, "cycle position diverges: {slow} vs {fast}");
}

#[test]
fn up_on_the_ground_is_a_look_up_not_a_jump() {
    // Jump is the Space key alone. Up held on the ground away from
    // a climbable plays the authored look-up pose — no lift, no
    // horizontal change, and it stops the moment the key is released.
    let mut lion = Lion::new(500.0, 680.0, Tunables::default());
    let terrain = flat_terrain();
    settle(&mut lion, &terrain);
    let up = StepInput {
        dir: 0,
        push: 0,
        jump_pressed: false,
        jump_held: false,
        up: true,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        use_held: false,
        throw_pressed: false,
    };
    for _ in 0..20 {
        lion.step(&up, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::LookUp);
    assert!(lion.grounded(), "looking up is not a jump");
    assert_eq!(lion.speed_down, 0.0);
    for _ in 0..5 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Idle);
}

#[test]
fn down_on_the_ground_is_the_authored_crouch() {
    // Down held on the ground, away from a climbable, is his own
    // `A_LOOKDOWN`: he settles, stays, and stands the moment the key
    // is let go. Nothing moves — the state is `F=0,0 G=0,200`, feet
    // planted — and it is not a way to walk: a direction key with
    // Down held walks, because the state has no walk in it.
    let mut lion = Lion::new(500.0, 680.0, Tunables::default());
    let terrain = flat_terrain();
    settle(&mut lion, &terrain);
    let down = StepInput {
        dir: 0,

        push: 0,
        jump_pressed: false,
        jump_held: false,
        up: false,
        down: true,
        equip_pressed: false,
        use_pressed: false,
        throw_pressed: false,
        use_held: false,
    };
    for _ in 0..20 {
        lion.step(&down, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::LookDown);
    assert!(lion.grounded(), "the crouch keeps his feet on the floor");
    assert_eq!((lion.centre, lion.speed_down), (500.0, 0.0), "and puts him nowhere");
    for _ in 0..5 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Idle, "the crouch ends with the key");
    let mut walk = down;
    walk.dir = 1;
    for _ in 0..5 {
        lion.step(&walk, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Walk, "Down is not a crouch-walk");
}

#[test]
fn space_jumps_while_up_never_does() {
    let mut lion = Lion::new(500.0, 680.0, Tunables::default());
    let terrain = flat_terrain();
    settle(&mut lion, &terrain);
    let space = StepInput {
        dir: 0,
        push: 0,
        jump_pressed: true,
        jump_held: true,
        up: false,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        use_held: false,
        throw_pressed: false,
    };
    lion.step(&space, &terrain, 2240.0);
    assert!(!lion.grounded(), "Space is the jump key");
    assert!(lion.speed_down < 0.0);
}
