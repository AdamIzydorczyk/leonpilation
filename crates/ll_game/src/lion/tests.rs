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

/// ENGINE LAW, not the original's number — the readable data spends
/// the lion's energy in three places only and none of them is the
/// water (`WATER_DIVE_DAMAGE`). What is tested is the shape of the
/// rule: the level's water takes him, the cost is paid for that
/// taking, and it is paid once however long the plunge runs.
#[test]
fn being_taken_into_the_water_costs_him_life_once_per_plunge() {
    let ground = Terrain::from_polylines(&[vec![pt(736, 694), pt(984, 686)]], 700.0);
    let mut pool = Water::from_rect([988, 645, 1340, 750], 30, 5);
    pool.exit_pos = Some((1020.0, 692.0));
    let pool = pool;
    let still = StepInput::default();
    let mut lion = Lion::new(1100.0, 620.0, Tunables::default());
    let mut paid = 0.0;
    let mut before = lion.energy();
    let mut dived = false;
    for _ in 0..120 {
        lion.set_water(Some(pool));
        lion.step(&still, &ground, 2240.0);
        dived |= lion.diving();
        if lion.energy() < before {
            paid += before - lion.energy();
        }
        before = lion.energy();
    }
    assert!(dived, "the level's box took him");
    assert_eq!(paid, WATER_DIVE_DAMAGE, "one cost for one plunge");
    // …and the size is the level's own number for being hurt — the
    // spider, the sep and the rhino all write `damage=10`, and ten is
    // exactly one frame of the ten-frame `hud_energia` face the HUD
    // draws (5 was half a frame and rounded to no frame at all, which
    // is why it read as nothing: the user, 2026-11-30, "falling to
    // water should give demage").
    assert_eq!(lion.energy(), ENERGY_AT_START - 10.0, "one taking moves the meter one whole frame");
}

/// The same money at the top of a fall: the column takes him, the
/// column carries him down to the pool, and the way out runs — one
/// state's work end to end, so one cost, not one at the crest and
/// another at the water.
#[test]
fn a_fall_takes_him_at_its_head_and_asks_for_its_cost_once() {
    let ground =
        Terrain::from_polylines(&[vec![pt(1322, 283), pt(1460, 284)], vec![pt(736, 694), pt(984, 686)]], 700.0);
    let mut water = Water::from_rect([988, 645, 1340, 750], 30, 5);
    water.exit_pos = Some((1020.0, 692.0));
    assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0));
    let still = StepInput::default();
    let mut lion = Lion::new(1320.0, 283.0, Tunables::default());
    let mut paid = 0.0;
    let mut before = lion.energy();
    let mut carried = false;
    for _ in 0..200 {
        lion.set_water(Some(water));
        lion.step(&still, &ground, 2240.0);
        carried |= lion.diving() && lion.foot_line > 400.0;
        if lion.energy() < before {
            paid += before - lion.energy();
        }
        before = lion.energy();
    }
    assert!(carried, "the column took him at its head and carried him down it");
    assert_eq!(paid, WATER_DIVE_DAMAGE, "and asked for it once");
}

#[test]
fn the_water_takes_him_only_where_the_level_puts_its_box() {
    // ZARIA.01's pool where it matters: the bank shelf at y≈506 with
    // its 30 px hole at x 1141..1171 (that is how the lion gets DOWN
    // into the pool), and the floor stones at x 1115..1183 he hops
    // between. Open water is what has no floor: the near side,
    // x 985..1114, and past the stones, x 1184..1340.
    let ground = Terrain::from_polylines(
        &[
            vec![pt(993, 506), pt(1141, 507)],
            vec![pt(1171, 506), pt(1305, 503)],
            vec![pt(1115, 662), pt(1183, 655)],
            vec![pt(736, 694), pt(984, 686)],
            vec![pt(1007, 646), pt(1051, 633)],
        ],
        700.0,
    );
    // The level's own numbers: `DRECT,988,645;1340,750`, the rows of
    // its two water states, and what the exit state commands.
    let mut pool = Water::from_rect([988, 645, 1340, 750], 10, 5);
    pool.exit_pos = Some((1020.0, 692.0));
    pool.exit_left = true;
    let pool = pool;
    let still = StepInput::default();

    // Down the hole in the shelf, box offered: the level's floor
    // stones catch the fall before his body is in the box, so he
    // stands at the bottom of the pool — the crossing is walkable.
    let mut lion = Lion::new(1156.0, 400.0, Tunables::default());
    for _ in 0..120 {
        lion.set_water(Some(pool));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.grounded() && !lion.diving(), "the level's own ground answers first");
    assert!(lion.foot_line > 650.0 && lion.foot_line < 663.0, "stood on the pool floor: {:.0}", lion.foot_line);

    // Off the end of the rising shore ledge and into the near side of
    // the pool, with no box offered: nothing is under him, and he goes
    // through the bottom of the world — what the engine did before.
    let mut lion = Lion::new(1055.0, 630.0, Tunables::default());
    for _ in 0..120 {
        lion.set_water(None);
        lion.step(&still, &ground, 2240.0);
    }
    assert!(
        !lion.diving() && lion.foot_line > 700.0,
        "no box offered: an ordinary fall through everything (x={:.0}, y={:.0})",
        lion.centre,
        lion.foot_line
    );

    // Off the ledge going LEFT with the box offered: he is falling
    // inside the level's box — `AC_ONAIR,AC_DRECT`, the entry condition
    // seven of his states declare — and the dive takes him there.
    let left = StepInput { dir: -1, push: -1, ..still };
    let mut lion = Lion::new(1055.0, 630.0, Tunables::default());
    for _ in 0..120 {
        lion.set_water(Some(pool));
        lion.step(&left, &ground, 2240.0);
        if lion.diving() {
            break;
        }
    }
    assert!(lion.diving(), "the open water IS the mechanism");
    let taken = (lion.centre, lion.foot_line);
    assert!(taken.0 > 988.0 && taken.0 < 1114.0, "taken in the near side of the pool: {taken:?}");
    assert!(matches!(lion.facing, Facing::Left), "A_WPAD writes no direction: the fall in keeps its own");
    for _ in 0..8 {
        lion.step(&left, &ground, 2240.0);
    }
    assert_eq!((lion.centre, lion.foot_line), taken, "A_WPAD holds the body: only the art runs");
    assert!(matches!(lion.action(), Action::Dive));

    // Its rows end on their own, and the state it hands to runs its
    // commands first: the level's exit point.
    for _ in 0..2 {
        lion.step(&left, &ground, 2240.0);
    }
    assert!(lion.diving_out(), "A_WYJSCIE runs next");
    // Its command is `pos 1020,692`, at the left edge of the pool: no
    // polyline crosses there, and its bank ends 36 px to the left. The
    // engine stands him on that authored ground (see `EXIT_GROUND_REACH`).
    assert_eq!((lion.centre, lion.foot_line), (984.0, 686.0), "the authored exit point, on the level's own bank");
    // The state's other command is its own turn: `A_WYJSCIE` writes
    // `ldir` and the way out leaves him facing left. Here that is the
    // way he came; the case below is the one that shows the turn.
    assert!(matches!(lion.facing, Facing::Left), "the way out turns left");
    for _ in 0..5 {
        lion.step(&left, &ground, 2240.0);
    }
    assert!(!lion.diving(), "both states end at their own length");

    // The other way round, which is the case that says what each state
    // owns: `A_WPAD` writes no direction, so the fall in keeps the way
    // he was going; `A_WYJSCIE` then turns him left.
    let right = StepInput { dir: 1, push: 1, ..still };
    let mut lion = Lion::new(1055.0, 630.0, Tunables::default());
    for _ in 0..120 {
        lion.set_water(Some(pool));
        lion.step(&right, &ground, 2240.0);
        if lion.diving() {
            break;
        }
    }
    assert!(lion.diving() && matches!(lion.facing, Facing::Right), "the fall in keeps its direction");
    for _ in 0..12 {
        lion.set_water(Some(pool));
        lion.step(&right, &ground, 2240.0);
    }
    assert!(lion.diving_out(), "A_WYJSCIE runs next");
    assert!(matches!(lion.facing, Facing::Left), "and the way out turns him left");
}

#[test]
fn the_stone_gesture_is_planted_and_runs_its_own_length() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let stand = |dir: i32| StepInput {
        dir,
        push: dir,
        jump_pressed: false,
        jump_held: false,
        up: false,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        throw_pressed: false,
        use_held: false,
    };
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&stand(0), &ground, 2000.0);
    }
    assert!(lion.grounded());
    assert!(!lion.start_pry(0), "a gesture with no rows is not a gesture");
    assert!(lion.start_pry(20));
    assert!(matches!(lion.action(), Action::Pry), "the stone pose, not the walk");
    let planted = lion.centre;
    for _ in 0..10 {
        lion.step(&stand(1), &ground, 2000.0);
    }
    assert_eq!(lion.centre, planted, "the feet stay planted at the stone");
    assert_eq!(lion.pry_done(), 10, "and the gesture counts the rows it played");
    for _ in 0..10 {
        lion.step(&stand(0), &ground, 2000.0);
    }
    assert!(!lion.prying(), "it ends on its own, at its own length");
    // Losing the ground ends it too: nothing works on a stone in the air.
    assert!(lion.start_pry(20));
    lion.step(&stand(0), &Terrain::from_polylines(&[], 700.0), 2000.0);
    lion.step(&stand(0), &Terrain::from_polylines(&[], 700.0), 2000.0);
    assert!(!lion.prying(), "off the ground, the gesture is over");
}

/// The Walkman is his own three states in his own order: `[A_TO_BOR]`
/// sits him down, `[A_BORRING]` is the wait, `[A_BOR_END]` stands him
/// up. The two states around the wait run exactly the rows the caller
/// read from them; the wait has no length in the level's records, so
/// the player's key is the way out — and the stand-up, not the walk,
/// is what follows a key, because the frames he is on have him sitting.
#[test]
fn the_walkman_sits_him_down_holds_until_asked_and_stands_him_up() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let still = StepInput::default();
    let walking = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::Idle), "standing is the state this comes out of");
    assert!(!lion.start_walkman(0, 5), "a sitting state with no rows is no state");
    assert!(lion.start_walkman(4, 3), "a lion on his feet, doing nothing, may begin it");
    assert!(matches!(lion.action(), Action::Walkman), "the sitting, not the walk");
    for _ in 0..3 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::Walkman), "three rows of it, and one to go");
    lion.step(&still, &ground, 2000.0);
    assert!(matches!(lion.action(), Action::Boring), "the wait, when the sitting is done");
    assert_eq!(lion.walkman_elapsed(), 0, "the wait starts at its first row");
    for _ in 0..50 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::Boring), "its rows are a loop with no end written");
    assert_eq!(lion.walkman_elapsed(), 50, "and the caller asks its row at a tick of that count");
    let planted = lion.centre;
    lion.step(&walking, &ground, 2000.0);
    assert!(matches!(lion.action(), Action::BoringEnd), "a key stands him up: the pose he was in does not");
    for _ in 0..2 {
        lion.step(&walking, &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::BoringEnd), "three rows of stand-up, his own");
    lion.step(&walking, &ground, 2000.0);
    for _ in 0..10 {
        lion.step(&walking, &ground, 2000.0);
    }
    assert!(!matches!(lion.action(), Action::Walkman | Action::Boring | Action::BoringEnd));
    assert!(lion.centre > planted, "and then he goes: the wait did not keep him parked");
}

/// The tool key at nothing is not nothing: the level's script answers
/// the same press with the tool held out (`A_KAMIEN_PR` for the
/// stick, `A_KILOF_PR` for the pickaxe) and lets go of it when the
/// key or the tool goes.
#[test]
fn the_tool_key_at_nothing_holds_the_tool_out_until_the_key_is_let_go() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let let_go = StepInput::default();
    let held = StepInput { use_held: true, ..StepInput::default() };

    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.grounded(), "standing on the level's floor");
    assert!(
        !lion.start_wind(ItemKind::Machete, 0),
        "a weapon in hand answers with his attack: neither wind-up's \
         raiser carries K_F1 or K_F2"
    );
    assert!(lion.start_wind(ItemKind::Stick, 0), "`A_KAMIEN_PR(1)=K_FIRE,K_F3` — the stick");
    assert!(lion.wind_tool().is_some(), "the pose is running");
    assert!(matches!(lion.action(), Action::Wind), "the tool pose, not the idle");
    assert_eq!(
        lion.wind_tool(),
        Some(ItemKind::Stick),
        "and the state knows which tool it is drawn with (`seq=stone`)"
    );

    // Planted work, like the gesture it stands in for: the state's
    // record names no arrow key and no jump among its exits at all.
    let planted = lion.centre;
    let walking = StepInput { dir: 1, push: 1, use_held: true, ..StepInput::default() };
    for _ in 0..20 {
        lion.step(&walking, &ground, 2000.0);
    }
    assert!(
        lion.wind_tool().is_some() && lion.centre == planted,
        "the feet stay planted, however hard the arrow is held"
    );
    let jumping = StepInput { jump_pressed: true, jump_held: true, use_held: true, ..StepInput::default() };
    lion.step(&jumping, &ground, 2000.0);
    assert!(lion.grounded() && lion.wind_tool().is_some(), "and no jump comes out of a state that names none");

    // The key let go is the first exit its record writes, `!K_FIRE`.
    lion.step(&let_go, &ground, 2000.0);
    assert!(lion.wind_tool().is_none(), "the key up ends it, on that tick");
    assert!(matches!(lion.action(), Action::Idle), "and he is standing normally again");

    // The other exit, the tool out of his hand (`!K_F3`/`!K_F4`),
    // belongs to the kit, so it is the caller's to call.
    assert!(lion.start_wind(ItemKind::Pickaxe, 0), "`A_KILOF_PR(1)=K_FIRE,K_F4` — the pickaxe");
    assert_eq!(lion.wind_tool(), Some(ItemKind::Pickaxe), "drawn from `seq=use`");
    lion.end_wind();
    assert!(lion.wind_tool().is_none(), "the tool gone, the pose is over");

    // A blow ends it as well, and does not hand it back afterwards:
    // `[A_DOSTAL]` is raised out of EVERY state, and neither wind-up
    // names a way back into itself.
    assert!(lion.start_wind(ItemKind::Stick, 0));
    lion.hit_from(lion.centre + 40.0, 10.0, 20);
    lion.step(&held, &ground, 2000.0);
    assert!(lion.hit_ticks > 0, "the reaction is running");
    for _ in 0..30 {
        lion.step(&held, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_none(), "and the pose is not waiting when he stands back up");

    // Not off the ground, and not back from a fall: his script raises
    // both states out of `[A_DRAP]` — standing still — and writes no
    // air form of either.
    let mut lion = Lion::new(300.0, 400.0, Tunables::default());
    assert!(!lion.start_wind(ItemKind::Stick, 0), "not on air");
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.start_wind(ItemKind::Stick, 0));
    lion.respawn(300.0, 599.0);
    assert!(lion.wind_tool().is_none(), "a pose cut short by a fall is over");
}

/// ZARIA.02's watering can is the other kind of tool state: `[A_DRAP]
/// A_KONEWKA(1)=K_FIRE,K_F3` with `AC_BREAK_NEXT` as its only exit —
/// 9 rows of its own `water` sheet, run once, and the state ends
/// where its rows do. Unlike the `_PR` pair, letting go of the key
/// does NOT end it mid-pour; the row count does. (The row count
/// itself is the level's, read by `entities::load_wind_ups` — tested
/// against the bundle in `entities::tests`.)
#[test]
fn the_watering_can_pours_once_and_ends_where_its_rows_do() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let let_go = StepInput::default();
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    let pour_ticks = 32; // the caller's read of the level's row list
    assert!(lion.start_wind(ItemKind::WateringCan, pour_ticks), "`A_KONEWKA(1)=K_FIRE,K_F3` — the can");
    assert!(matches!(lion.action(), Action::Wind), "his own `water` sheet, not the idle");

    // The key let go does not end a pour mid-pour: the state names no
    // key release among its exits, only `AC_BREAK_NEXT`.
    for _ in 0..16 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_some(), "half the rows run, key long gone, still pouring");
    for _ in 0..pour_ticks {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_none(), "the rows are done, and with them the state");
    assert!(matches!(lion.action(), Action::Idle), "`AC_BREAK_NEXT` toward `A_DRAP`: standing normally again");

    // Not on air — its raiser is `[A_DRAP]`, standing still, like the
    // pair's — and off the ground mid-pour the pour ends too.
    let mut lion = Lion::new(300.0, 400.0, Tunables::default());
    assert!(!lion.start_wind(ItemKind::WateringCan, pour_ticks), "not on air");
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&let_go, &ground, 2000.0);
    }
    assert!(lion.start_wind(ItemKind::WateringCan, pour_ticks));
    lion.respawn(300.0, 599.0);
    assert!(lion.wind_tool().is_none(), "a pour cut short by a fall is over");
}

#[test]
fn a_leap_across_a_running_fall_is_not_the_water_and_a_step_off_is() {
    // The same fall as `the_top_of_a_running_fall_is_the_same_water`
    // and the level's own route along its top: the cliff at
    // (1322,283)-(1460,284), the head its ground makes at
    // (1261,313)-(1338,313) — a rock that spans the column at
    // x 1275..1325 — and the pool below. ZARIA.01 puts no wall and no
    // water region anywhere above a fall's head: its one column wall
    // (`1299,341,118`) begins 28 px under it. So the top is crossed,
    // and only a body that comes down IN the column is taken.
    let ground = Terrain::from_polylines(
        &[vec![pt(1322, 283), pt(1460, 284)], vec![pt(1261, 313), pt(1338, 313)], vec![pt(736, 694), pt(984, 686)]],
        700.0,
    );
    let mut water = Water::from_rect([988, 645, 1340, 750], 300, 5);
    water.exit_pos = Some((1020.0, 692.0));
    water.exit_left = true;
    assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0));

    // A HOP across the column — the level's own route along the tops
    // of its falls. He walks left along the cliff and taps the jump
    // key at its edge (the ledge ends at x=1322): a short hop over the
    // falling water. What the test holds to is the arc: above the
    // crest of a running fall he is never the water, and he passes all
    // the way across the column in the air. Where the arc comes down is
    // the other test's business.
    let mut lion = Lion::new(1380.0, 283.0, Tunables::default());
    let mut jumped = false;
    let mut over_the_column = false;
    for _ in 0..120 {
        let press = !jumped && lion.centre <= 1340.0;
        jumped |= press;
        let input = StepInput { dir: -1, push: -1, jump_pressed: press, jump_held: false, ..StepInput::default() };
        lion.set_water(Some(water));
        lion.step(&input, &ground, 2240.0);
        if lion.foot_line < 312.0 {
            assert!(
                !lion.diving(),
                "above the crest of a running fall the arc is his own: taken at ({:.0},{:.0})",
                lion.centre,
                lion.foot_line
            );
        }
        if !lion.grounded() && lion.centre > 1275.0 && lion.centre < 1325.0 {
            over_the_column = true;
        }
        if lion.diving() || (jumped && lion.grounded()) {
            break; // the crossing is made either way: this is where it ends
        }
    }
    assert!(over_the_column, "he was in the air over the column itself");

    // The same cliff, no jump: he walks off it into falling water, and
    // that is the level's way in.
    let mut lion = Lion::new(1420.0, 283.0, Tunables::default());
    let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..130 {
        lion.set_water(Some(water));
        lion.step(&walk, &ground, 2240.0);
        if lion.diving() {
            break;
        }
    }
    assert!(lion.diving(), "a step off the top of a running fall is the water");
}

/// A fall's column is water, not a surface: what lands in it, and what
/// stands in it, is taken.
#[test]
fn he_cannot_stand_in_the_water_of_a_running_fall() {
    // The third fall's head exactly as the level makes it: its rock at
    // (1261,313)-(1338,313), its column at x 1275..1325 pouring from
    // y=302. Feet first, straight down the middle of the column: the
    // level's ground answers there at y=313, and that is the one place
    // a body would otherwise be left standing IN falling water with
    // nothing to answer it.
    let ground = Terrain::from_polylines(&[vec![pt(1261, 313), pt(1338, 313)]], 700.0);
    let mut water = Water::from_rect([988, 645, 1340, 750], 300, 5);
    water.exit_pos = Some((1020.0, 692.0));
    water.exit_left = true;
    assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0));

    let mut lion = Lion::new(1300.0, 313.0, Tunables::default());
    for _ in 0..20 {
        lion.set_water(Some(water));
        lion.step(&StepInput::default(), &ground, 2240.0);
    }
    assert!(
        lion.diving(),
        "a running fall takes what its column stands on: ({:.0},{:.0})",
        lion.centre,
        lion.foot_line
    );

    // The same rock with that fall closed — its column is not offered,
    // which is what planting the boulder does — is the level's own
    // ground, and nothing answers.
    let mut dry = Water::from_rect([988, 645, 1340, 750], 300, 5);
    dry.exit_pos = water.exit_pos;
    dry.exit_left = water.exit_left;
    let mut lion = Lion::new(1300.0, 313.0, Tunables::default());
    for _ in 0..20 {
        lion.set_water(Some(dry));
        lion.step(&StepInput::default(), &ground, 2240.0);
    }
    assert!(
        lion.grounded() && !lion.diving(),
        "the head of a closed fall is stood on: ({:.0},{:.0})",
        lion.centre,
        lion.foot_line
    );
}

/// The level's `KILOF_PL` place: the pickaxe into the rock, the
/// state's own rows up it, its own `RECT` band out of it.
#[test]
fn the_pickaxe_place_carries_him_up_the_rock_and_out() {
    // ZARIA.01's numbers, all three authored: the platform
    // `(1755,626)-(1814,619)` under the `KILOF_PL,1760,590;1832,620`
    // box, the ledge `(1838,371)-(1925,347)` at the top, and the
    // `RECT,1820,380;1970,410` band whose top the state reads. What a
    // pass is worth comes from its rows — the `m 9,-40` inside the
    // loop it writes — and is handed over as the caller hands it.
    let ground =
        Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        chop_ticks: 0,
    };
    let still = StepInput::default();
    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.grounded() && lion.chisel_here(), "on the rock, in the box, facing it");
    assert!(lion.start_chisel(), "and the state takes him");

    let mut launched = None;
    for _ in 0..400 {
        lion.step(&still, &ground, 2240.0);
        if !lion.chiselling() {
            launched = Some(lion.speed_down);
            break;
        }
    }
    let vy = launched.expect("the climb ends at the level's own band");
    assert!(lion.foot_line <= 380.0 + 0.01, "up to the band the state reads: {:.0}", lion.foot_line);
    assert!(vy < 0.0, "and out through `A_JUMP_S`, his own jump: vy={vy:.0}");

    // The ledge the level draws there is the landing: the state's
    // exit hops straight up out of the cut, and the rock at the top
    // answers the fall. Nothing about the height, the place or the
    // exit is the engine's.
    for _ in 0..200 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
        if lion.grounded() {
            break;
        }
    }
    assert!(lion.grounded(), "he comes down on the rock at the top");
    assert!(
        (347.0..=371.0).contains(&lion.foot_line) && lion.centre > 1838.0 && lion.centre < 1925.0,
        "on the authored ledge: ({:.0},{:.0})",
        lion.centre,
        lion.foot_line
    );
}

/// The place answers on the level's terms and the lion's: inside the
/// box, facing the rock, feet on something.
#[test]
fn only_the_rock_he_faces_answers_the_pickaxe() {
    let ground = Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        chop_ticks: 0,
    };
    let still = StepInput::default();
    let settle = |lion: &mut Lion| {
        for _ in 0..20 {
            lion.set_chisel(Some(zone));
            lion.step(&still, &ground, 2240.0);
        }
    };

    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    settle(&mut lion);
    lion.facing = Facing::Left;
    assert!(!lion.chisel_here() && !lion.start_chisel(), "the rock is the other way");

    let mut lion = Lion::new(1700.0, 620.0, Tunables::default());
    settle(&mut lion);
    assert!(!lion.chisel_here(), "no authored box reaches him here");
    assert!(!lion.start_chisel(), "so nothing answers");

    // The box the level authors sits on a platform: it is the level's
    // own ground that answers him there, so nothing is asked of a body
    // in the air.
    let mut lion = Lion::new(1790.0, 500.0, Tunables::default());
    for _ in 0..5 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(!lion.grounded(), "in the air at the box");
    assert!(!lion.chisel_here(), "and the state is not raised on air");
}

#[test]
fn the_top_of_a_running_fall_is_the_same_water() {
    // ZARIA.01's third fall as its own records place it: the head its
    // ground line makes at (1261,313)-(1338,313), the bank shelf under
    // it at y≈503, the column its `wodospad` members draw at x
    // 1275..1325 with its crest at y=302, and the pool it falls into —
    // the level's one authored box, whose surface its own WODA art
    // puts at y=608.
    let ground = Terrain::from_polylines(
        &[vec![pt(1261, 313), pt(1338, 313)], vec![pt(1171, 506), pt(1305, 503)], vec![pt(736, 694), pt(984, 686)]],
        700.0,
    );
    let mut water = Water::from_rect([988, 645, 1340, 750], 300, 5);
    water.exit_pos = Some((1020.0, 692.0));
    water.exit_left = true;
    assert!(water.push_column(1275.0, 302.0, 1325.0, 608.0), "a running fall offers its column");

    // BESIDE the water the head is still the level's ground: its rock
    // runs from 1261 to 1338 and its column only from 1275 to 1325, so
    // the strip at either end is stood on and walked along — that is
    // the level's route along the tops of its falls.
    let still = StepInput::default();
    let mut lion = Lion::new(1265.0, 313.0, Tunables::default());
    for _ in 0..5 {
        lion.set_water(Some(water));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.grounded() && !lion.diving(), "the rock beside a fall is walked on");

    // IN it is not: the column is water, not a surface, and that is the
    // one place the level's ground and its falling water are the same
    // place. See `he_cannot_stand_in_the_water_of_a_running_fall`.

    // A fall INTO that column — over the lip, off the ledge above — is
    // the same water: `AC_ONAIR,AC_DRECT`, `A_WPAD`, and he never
    // stands on the head's ground under him.
    let mut lion = Lion::new(1300.0, 250.0, Tunables::default());
    let mut taken = None;
    for _ in 0..60 {
        lion.set_water(Some(water));
        lion.step(&still, &ground, 2240.0);
        if lion.diving() {
            taken = Some(lion.foot_line);
            break;
        }
    }
    let taken = taken.expect("falling into the column takes him into the water");
    assert!(taken < 313.0, "taken in the falling water, not on the head: {taken:.0}");

    // And he goes DOWN it, with that column's own water, to the pool
    // the level's box covers — the authored states put no force on the
    // body, so this is the engine carrying him, not the platformer.
    for _ in 0..299 {
        lion.set_water(Some(water));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.diving(), "A_WPAD still running its rows");
    assert!(
        (lion.foot_line - 608.0).abs() < 0.01,
        "carried to the pool's own surface and no further: {:.0}",
        lion.foot_line
    );

    // The way out then runs where the level puts it, exactly as from
    // the lake: its `pos` and its turn.
    lion.set_water(Some(water));
    lion.step(&still, &ground, 2240.0);
    assert!(lion.diving_out());
    assert_eq!((lion.centre, lion.foot_line), (984.0, 686.0), "the way out of the column is the level's own exit");
    assert!(matches!(lion.facing, Facing::Left), "the way out turns left");
}

#[test]
fn the_level_walls_stop_the_walk_at_their_faces_and_are_crossed_above() {
    use crate::terrain::Wall;
    // ZARIA.01's `zar.blk` through the engine's load path. The record
    // `1299,341,118` stands inside the third waterfall's column: the
    // bank shelf the level draws under it runs at y≈503..506, and the
    // head it pours from is its ground at y=313 — 28 px above the
    // wall's top. So the wall stops the walk along the bank and the
    // top of the fall is walked across.
    let mut ground =
        Terrain::from_polylines(&[vec![pt(1171, 506), pt(1305, 503)], vec![pt(1261, 313), pt(1338, 313)]], 700.0);
    ground.add_walls(&[Wall { face: 1299.0, top: 341.0, bottom: 459.0 }]);
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };

    let mut lion = Lion::new(1240.0, 504.0, Tunables::default());
    for _ in 0..200 {
        lion.step(&walk, &ground, 2240.0);
    }
    assert!(lion.centre <= 1299.0 - BODY_HALF + 0.01, "stopped at the wall's face, not through it: {}", lion.centre);

    // Above its top the wall is not in the way: the level's own route
    // along the heads of its falls. A third of a second of walking
    // right, and he is over the column and still on the head's rock.
    let mut lion = Lion::new(1270.0, 313.0, Tunables::default());
    for _ in 0..60 {
        lion.step(&walk, &ground, 2240.0);
    }
    assert!(lion.centre > 1299.0, "walked over it, on the head's rock: {}", lion.centre);
    assert!(lion.grounded(), "and still standing on it");
}

#[test]
fn the_arena_plate_is_walked_end_to_end_and_its_pictures_are_not_walls() {
    use crate::terrain::Wall;
    // RAN.01's arena, at the same records' numbers. `ran.blk` lays the
    // plate its own bird waits on at x=14 450…14 950, y=339, and writes
    // two more barrier records STANDING ON it — `14500,280,100` and
    // `14742,280,100`, each exactly a standing body's height — at the two
    // columns where the level's own first layer paints a low branching
    // bush. That is the sixteenth word, at the lion stopped against the
    // bush in the boss's arena: "bushes should be penetrable", and the
    // shape of the answer in the same words: "problem is only during boss
    // fight, bush blocking lion, mayby during fight disable solid
    // foregraund, and only limiting moving area" (2026-12-08). Built as
    // written, the 500 px of ground the level drew is three walks of 50,
    // 212 and 208 px and the lion set down between the two faces never
    // reaches the bird he is fighting. `Terrain::take_walls_inside_arenas`
    // is what leaves those two out and keeps the world's own faces — asked
    // with the PLATE's ends, as this test asks it. The load no longer asks
    // that way: it first reads those two faces as the arena's own ends
    // (`world::level_records::his_arena_bounds`) and asks with them, so
    // they stand and only a face strictly inside them goes
    // (`terrain::tests::an_arena_keeps_its_own_ends_and_lets_go_only_what_stands_inside_them`,
    // the forty-third word, 2026-12-09).
    let plate = vec![pt(14_450, 339), pt(14_950, 339)];
    let records = vec![
        Wall { face: -1.0, top: 0.0, bottom: 450.0 },
        Wall { face: 14_500.0, top: 280.0, bottom: 380.0 },
        Wall { face: 14_742.0, top: 280.0, bottom: 380.0 },
        Wall { face: 28_880.0, top: 0.0, bottom: 400.0 },
    ];
    let arena_plate = [(14_450.0, 14_950.0)];
    let mut built = Terrain::from_polylines(std::slice::from_ref(&plate), 400.0);
    built.add_walls(&records);
    let inside_his_arena = built.take_walls_inside_arenas(&arena_plate);
    assert_eq!(
        inside_his_arena.iter().map(|wall| wall.face).collect::<Vec<_>>(),
        vec![14_500.0, 14_742.0],
        "the two faces standing on the arena's own ground"
    );
    assert_eq!(built.wall_faces().collect::<Vec<_>>(), vec![-1.0, 28_880.0], "every other face stands as it did");
    let mut nowhere = Terrain::from_polylines(std::slice::from_ref(&plate), 400.0);
    nowhere.add_walls(&records);
    assert!(nowhere.take_walls_inside_arenas(&[]).is_empty(), "a level with no arena keeps every wall it wrote");
    assert_eq!(nowhere.wall_faces().collect::<Vec<_>>(), vec![-1.0, 14_500.0, 14_742.0, 28_880.0]);

    // The walk, on the ground the load now builds: the plate's own
    // beginning to past the bird's post, one walk, still on the level's
    // ground. `arena.begin` is where the ride sets him down
    // (`lib::the_plate_the_levels_bird_waits_on`) — the plate's west end
    // with a standing body's half.
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let mut lion = Lion::new(14_450.0 + BODY_HALF, 339.0, Tunables::default());
    // Asked to the bird's own post, x=14 800, and no further: past the
    // plate's east end the level's ground is simply gone, and the walk
    // this word is about is the ground the level drew.
    let mut asked = 0;
    while lion.centre < 14_800.0 && asked < 3_000 {
        lion.step(&walk, &built, 28_900.0);
        asked += 1;
    }
    assert!(lion.centre > 14_742.0 + BODY_HALF, "walked through where the bush stands: {}", lion.centre);
    assert!(lion.grounded(), "and still on the level's plate: {}", lion.foot_line);

    // The same walk against the records as written: stopped at the face,
    // which is what the word is about. CITED, NOT DROPPED — these two
    // rows are the level's, and what the arena keeps instead is the
    // plate's own two ends.
    let mut as_written = Terrain::from_polylines(&[plate], 400.0);
    as_written.add_walls(&records);
    let mut lion = Lion::new(14_532.0, 339.0, Tunables::default());
    for _ in 0..3_000 {
        lion.step(&walk, &as_written, 28_900.0);
    }
    assert!(
        (lion.centre - (14_742.0 - BODY_HALF)).abs() < 0.01,
        "the face the records write stopped him: {}",
        lion.centre
    );
}
use super::*;
use crate::combat::load_fight;
use crate::level_build;
use crate::playback::{self, look_timeline};
use crate::rows::{self, Tempo};
use ll_format::manifest::Manifest;
use ll_format::manifest::PointI32;
use std::path::Path;

fn pt(across: i32, line: i32) -> PointI32 {
    PointI32 { left: across, top: line }
}

fn flat_terrain() -> Terrain {
    Terrain::from_polylines(&[vec![pt(-100, 680), pt(5000, 680)]], 700.0)
}

fn settle(lion: &mut Lion, terrain: &Terrain) {
    let input = StepInput::default();
    for _ in 0..60 {
        lion.step(&input, terrain, 2240.0);
    }
    assert!(lion.grounded(), "settle failed at x={}, y={}, vy={}", lion.centre, lion.foot_line, lion.speed_down);
}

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

fn timeline() -> Vec<(usize, u32)> {
    vec![(9, 6), (10, 6), (11, 6), (12, 6)]
}

/// A lion state of RAN's shape: one row, named, answering the words
/// given — the chain of bare signals `load_balloon_ride` follows,
/// without his art.
fn ride_state(name: &str, answers: &[(&str, &str)]) -> StateTimeline {
    StateTimeline {
        state: name.into(),
        sheet: "uj09".into(),
        timeline: vec![(0, 400)],
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: answers
            .iter()
            .map(|(to, word)| (to.to_string(), Some("1".to_string()), word.to_string()))
            .collect(),
        atc: Vec::new(),
        sound: None,
        time: None,
        physics: None,
        pull: Vec::new(),
    }
}

/// RAN.01's states, in the shape his `LEW.MOV` writes them (the
/// census answer 5): `A_STAY → A_MA_KORONE → A_GO_TO_BALON_L/R →
/// [A_GO_BALON1 →] A_GO_BALON → A_FLY_WUL → A_START_LAD1 → A_LADOW
/// → A_STAY`, the flight answering the four control keys and the
/// landing word.
fn ran_chain_states() -> Vec<StateTimeline> {
    vec![
        ride_state("A_STAY", &[("A_WALK_FWD", "K_FWD"), ("A_MA_KORONE", "K_GEN1")]),
        ride_state("A_WALK_FWD", &[("A_STAY", "!K_FWD")]),
        ride_state("A_MA_KORONE", &[("A_GO_TO_BALON_L", "K_GEN1"), ("A_GO_TO_BALON_R", "K_GEN2")]),
        ride_state("A_GO_TO_BALON_L", &[("A_GO_BALON1", "K_GEN3")]),
        ride_state("A_GO_TO_BALON_R", &[("A_GO_BALON", "K_GEN3")]),
        ride_state("A_GO_BALON1", &[("A_GO_BALON", "AC_BREAK_NEXT")]),
        ride_state("A_GO_BALON", &[("A_FLY_WUL", "AC_BREAK_NEXT")]),
        ride_state(
            "A_FLY_WUL",
            &[
                ("A_DOWN_WUL", "K_DOWN"),
                ("A_UP_WUL", "K_UP"),
                ("A_RIGHT_WUL", "K_FWD"),
                ("A_LEFT_WUL", "K_BKWD"),
                ("A_START_LAD1", "K_GEN2"),
            ],
        ),
        ride_state("A_UP_WUL", &[("A_FLY_WUL", "!K_UP")]),
        ride_state("A_DOWN_WUL", &[("A_FLY_WUL", "!K_DOWN")]),
        ride_state("A_LEFT_WUL", &[("A_FLY_WUL", "!K_BKWD")]),
        ride_state("A_RIGHT_WUL", &[("A_FLY_WUL", "!K_FWD")]),
        ride_state("A_START_LAD1", &[("A_LADOW", "K_GEN2")]),
        ride_state("A_LADOW", &[("A_STAY", "AC_BREAK_NEXT")]),
    ]
}

/// The same chain with the `F`/`T`/`G` the real `ran-01` manifest
/// carries on those states — what the ride runs by is the records'
/// numbers, so the runtime test carries them verbatim from
/// `assets_cooked/ran-01/manifest.ron`.
fn ran_chain_running() -> BalloonRide {
    let mut states = ran_chain_states();
    for tl in &mut states {
        let (accel, cap, gravity) = match tl.state.as_str() {
            "A_MA_KORONE" => ([600.0, 0.0], [90.0, 90.0], [0.0, 0.0]),
            "A_GO_TO_BALON_L" | "A_GO_TO_BALON_R" => ([0.0, 0.0], [90.0, 90.0], [400.0, 0.0]),
            "A_FLY_WUL" | "A_LADOW" => ([0.0, 0.0], [90.0, 90.0], [0.0, 0.0]),
            "A_UP_WUL" => ([0.0, 1000.0], [11.0, 90.0], [0.0, 0.0]),
            "A_DOWN_WUL" => ([0.0, 1000.0], [1.0, 90.0], [0.0, 0.0]),
            "A_LEFT_WUL" | "A_RIGHT_WUL" => ([1000.0, 0.0], [90.0, 1.0], [0.0, 0.0]),
            "A_START_LAD1" => ([0.0, 0.0], [90.0, 90.0], [0.0, 200.0]),
            _ => continue,
        };
        tl.physics = Some(ll_format::manifest::ObjectPhysics { accel, cap, gravity });
    }
    load_balloon_ride(&states).expect("RAN's chain is read whole")
}

/// The read accepts the chain whole — including the asymmetric
/// boarding, the `_L` walk arriving through one more row than the
/// `_R` one — and refuses it by one broken link.
#[test]
fn the_balloon_ride_is_read_from_the_chain_of_his_own_states() {
    let ride = load_balloon_ride(&ran_chain_states()).expect("RAN's chain is read whole");
    assert_eq!(ride.stand.state, "A_STAY", "the chain closes on the pose that opened it");
    assert_eq!(ride.wear.state, "A_MA_KORONE", "the crown he wears calls the balloon");
    assert_eq!(ride.walk_left.state, "A_GO_TO_BALON_L", "the `_L` answer walks left");
    assert_eq!(ride.walk_right.state, "A_GO_TO_BALON_R", "the `_R` answer walks right");
    assert_eq!(
        ride.board_from_left.iter().map(|tl| tl.state.as_str()).collect::<Vec<_>>(),
        ["A_GO_BALON1", "A_GO_BALON"],
        "the left walk arrives through the one-row hitch the record writes"
    );
    assert_eq!(ride.board_from_right.len(), 1, "the right walk walks straight into the inflation");
    assert_eq!(ride.fly.state, "A_FLY_WUL", "one shared flight");
    // ZARIA's lion answers the meet signal from his fight states only
    // (`A_FIGHT_DOWN(1)=K_GEN1` toward his idle) — a chain that never
    // opens a balloon, and the read says nothing.
    let zaria = vec![
        ride_state("A_DRAP", &[("A_WALK", "K_FWD"), ("A_TO_BOR", "AC_TIME")]),
        ride_state("A_WALK", &[("A_TURN", "K_BKWD")]),
        ride_state("A_TURN", &[("A_DRAP", "AC_BREAK_NEXT")]),
        ride_state("A_FIGHT_DOWN", &[("A_DRAP", "K_GEN1")]),
        ride_state("A_TO_BOR", &[("A_BORRING", "AC_BREAK_NEXT")]),
        ride_state("A_BORRING", &[("A_TO_BOR", "AC_BREAK_NEXT")]),
    ];
    assert!(load_balloon_ride(&zaria).is_none(), "a lion with no balloon chain runs no ride");
    // One broken link is no chain: with the landing's second answer
    // gone, nothing set him down, and the read refuses the whole.
    let mut broken = ran_chain_states();
    for state in &mut broken {
        if state.state == "A_START_LAD1" {
            state.transitions.clear();
        }
    }
    assert!(load_balloon_ride(&broken).is_none(), "an open chain is not a ride");
}

/// The census, as a pin: over every bundle this repository carries,
/// RAN.01 is the ONLY lion whose states close the balloon chain, and
/// RAN.01 is the only lion record that placed a balloon. (Measured
/// 2026-12-06; the roadmap's honest counts rest on this.)
#[test]
fn only_rans_lion_authors_a_balloon_ride() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_ride = Vec::new();
    let mut with_mount = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        if load_balloon_ride(&manifest.animations).is_some() {
            with_ride.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
        }
        if level_build::the_mount_he_owns(&manifest).is_some() {
            with_mount.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
        }
    }
    assert_eq!(with_ride, ["ran-01"], "RAN.01's states are the only closed chain");
    assert_eq!(with_mount, ["ran-01"], "and RAN.01's lion record the only balloon he placed");
}

/// The pictures the ride draws: every state of the chain read from the
/// shipped bundle names a sheet THE BUNDLE HAS. RAN spells them
/// `uj01`/`uj02a`/`uj09`/`uj11` — the words no `seq=` lookup of this
/// engine asks by, which is what the picture and the body box fall back
/// to the state's own word for (`present::lion_sheet`,
/// `Lion::running_sheet`).
#[test]
fn the_states_of_the_ride_name_their_own_pictures_and_the_bundle_has_them() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    for state in [
        &kit.stand,
        &kit.wear,
        &kit.walk_left,
        &kit.walk_right,
        &kit.fly,
        &kit.steer_up,
        &kit.steer_down,
        &kit.steer_left,
        &kit.steer_right,
        &kit.land,
        &kit.set_down,
    ]
    .into_iter()
    .chain(kit.board_from_left.iter().chain(&kit.board_from_right))
    .chain(kit.bored.as_ref().into_iter().flat_map(|b| std::iter::once(&b.entry).chain(b.branches.iter().flatten())))
    {
        assert!(
            manifest.sheets.iter().any(|sheet| sheet.name == state.sheet),
            "{} names `{}` and the bundle holds it",
            state.state,
            state.sheet
        );
    }
}

/// THE WAIT IS READ FROM THE FLIGHT'S OWN EDGE, not from a name typed
/// here (the user, 2026-12-11: "uj06 animation should show up when lion
/// is not pressing keys for a while"). RAN.01's `A_FLY_WUL` writes
/// `A_BORING(1)=AC_TIME`; `[A_BORING]` answers `K_GEN1` with the
/// `uj07` wait and `K_GEN2` with the `uj06` one, and the hand-offs are
/// followed exactly as written — `AC_BREAK_NEXT` out of `[A_BORING1]`
/// and `[A_BOR_1]`, and the one continuation `[A_BOR_HUS]` writes only
/// on `|K_ANY`, into `[A_BOR_END]`. Both branches end at the flight.
/// A flight that writes no `AC_TIME` edge — ZARIA's, and the synthetic
/// chain here — gains no wait and rides exactly as it did.
#[test]
fn the_idle_wait_of_a_flight_is_read_from_its_own_ac_time_edge() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    fn names(chain: &[StateTimeline]) -> Vec<&str> {
        chain.iter().map(|s| s.state.as_str()).collect()
    }
    let bored = kit.bored.as_ref().expect("RAN's flight writes `A_FLY_WUL(1)=AC_TIME`");
    assert_eq!(bored.entry.state, "A_BORING", "the entry is the state that edge names");
    assert_eq!(
        names(&bored.branches[0]),
        ["A_BORING1", "A_BOR_1", "A_BOR_HUS", "A_BOR_END"],
        "the `K_GEN1` branch walks its hand-offs as written"
    );
    assert_eq!(names(&bored.branches[1]), ["A_BORING2"], "and the `K_GEN2` branch is the one long `uj06` wait");
    assert_eq!(bored.branches[1][0].sheet, "uj06", "the animation the word named is that state's own art");
    assert_eq!(bored.branches[0][0].sheet, "uj07", "and the other wait is `uj07`'s");
    // A flight with no such edge — the synthetic chain above, whose
    // `A_FLY_WUL` answers only keys — has no wait at all.
    let plain = load_balloon_ride(&ran_chain_states()).expect("that chain still reads whole");
    assert!(plain.bored.is_none(), "no `AC_TIME` edge, no wait: the ride rides as it did");
}

/// The wait RAN.01's own flight writes, run by the game as the record
/// writes it, at the shipped bundle's own numbers and art. THE FIRST
/// THING THE RECORD SAID and this engine had not run: after nine seconds
/// of nothing at the controls the flight's `AC_TIME` edge opens
/// `[A_BORING]`, and the wait walks its states while the BODY keeps
/// flying — a ride the level drives stays driven through it. The first
/// wait a ride opens is the record's `K_GEN2` branch, `[A_BORING2]` on
/// `uj06`, the animation the word of 2026-12-11 named; a held direction
/// key ends it at that very tick into the state the record's key word
/// names. The second wait is the `K_GEN1` branch, and its states honour
/// keys exactly where they write them: `[A_BOR_1]` writes no word for
/// any key, so nothing interrupts it; `[A_BOR_HUS]` writes `|K_ANY`
/// into `[A_BOR_END]`, so a key there puts the wait away instead of
/// cutting it; and `[A_BOR_END]` runs its rows out back to the flight.
#[test]
fn the_ride_that_answers_no_keys_walks_its_levels_own_idle_chain() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    let bored = kit.bored.clone().expect("the wait read from the shipped bundle");
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let roof = [(20.0, 28820.0, 100.0)];
    let mut lion = Lion::new(40.0, 225.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &roof);
    let state_of = |lion: &Lion| -> Option<String> {
        match lion.ride_bored? {
            Bored::Entering { .. } => Some(bored.entry.state.clone()),
            Bored::Waiting { branch, at, .. } => Some(bored.branches[branch][at].state.clone()),
        }
    };
    let quiet = StepInput::default();
    // Nine seconds is the wait, to within a rounding of the fixed step:
    // `RIDE_IDLE_WAIT_SECONDS` at `PHYS_DT`, nothing more and nothing less.
    for _ in 0..((RIDE_IDLE_WAIT_SECONDS / PHYS_DT) as i64 - 1) {
        lion.step(&quiet, &ground, 29100.0);
        assert!(lion.ride_bored.is_none(), "the wait opens no earlier than the engine states");
    }
    let mut opened = false;
    for _ in 0..5 {
        lion.step(&quiet, &ground, 29100.0);
        if state_of(&lion).as_deref() == Some("A_BORING") {
            opened = true;
            break;
        }
    }
    assert!(opened, "the flight's AC_TIME edge opens at the wait the engine states");
    assert!(matches!(lion.action(), Action::BalloonFly), "the body is still flying while the wait runs");
    // A ride the LEVEL drove stays driven through it: the balloon keeps
    // going east while the picture idles.
    let at_open = lion.centre;
    for _ in 0..60 {
        lion.step(&quiet, &ground, 29100.0);
    }
    assert!(lion.centre > at_open, "the level's drive is kept: {} then {}", at_open, lion.centre);
    // The first wait is the record's `K_GEN2` branch — `uj06`.
    let mut seen = vec!["A_BORING".to_string()];
    for _ in 0..300 {
        lion.step(&quiet, &ground, 29100.0);
        if let Some(now) = state_of(&lion)
            && now != seen[seen.len() - 1]
        {
            seen.push(now);
            break;
        }
    }
    assert_eq!(seen, ["A_BORING", "A_BORING2"], "the first wait a ride opens is the `uj06` one the word named");
    assert_eq!(lion.running_sheet(), Some("uj06"), "and it is THAT state's art that draws");
    // A held direction key ends it at that tick, into the ride state the
    // record's key word names — `[A_BORING2]` writes `A_UP_WUL(1)=K_UP`.
    let up = StepInput { up: true, ..StepInput::default() };
    lion.step(&up, &ground, 29100.0);
    assert!(lion.ride_bored.is_none(), "the key answers where the state writes a key");
    assert_eq!(lion.running_sheet(), Some("uj01"), "and the very state its edge names runs");
    // The second wait, from a fresh nine seconds, is the other branch —
    // `uj07` — and its states honour keys only where they write them.
    for _ in 0..((RIDE_IDLE_WAIT_SECONDS / PHYS_DT) as i64 + 5) {
        lion.step(&quiet, &ground, 29100.0);
        if lion.ride_bored.is_some() {
            break;
        }
    }
    let mut seen2 = vec![state_of(&lion).expect("the second wait opens")];
    let advance = |lion: &mut Lion, seen: &mut Vec<String>, cap: i64| {
        for _ in 0..cap {
            lion.step(&quiet, &ground, 29100.0);
            if let Some(now) = state_of(lion)
                && now != seen[seen.len() - 1]
            {
                seen.push(now);
                return;
            }
        }
        panic!("the wait never moved on from {} in {cap} ticks", seen[seen.len() - 1]);
    };
    advance(&mut lion, &mut seen2, 100);
    assert_eq!(
        seen2,
        ["A_BORING", "A_BORING1"],
        "the second wait is the `uj07` one — the record offers two, the engine takes them in turn"
    );
    assert_eq!(lion.running_sheet(), Some("uj07"), "drawn on its own sheet");
    advance(&mut lion, &mut seen2, 2_000);
    assert_eq!(seen2, ["A_BORING", "A_BORING1", "A_BOR_1"], "`A_BORING1` hands on at its rows' end");
    // `[A_BOR_1]` writes no word for any key — its four and a half
    // seconds run on with a key held, and the record is cited saying so.
    for _ in 0..60 {
        lion.step(&up, &ground, 29100.0);
    }
    assert_eq!(state_of(&lion).as_deref(), Some("A_BOR_1"), "no key interrupts the state that writes no key");
    advance(&mut lion, &mut seen2, 2_000);
    assert_eq!(state_of(&lion).as_deref(), Some("A_BOR_HUS"), "and it hands on to the waving");
    // `A_BOR_HUS(1)=|K_ANY → A_BOR_END`: a key here puts the wait away
    // the way the record animates it, through the putting-away state.
    lion.step(&up, &ground, 29100.0);
    assert_eq!(state_of(&lion).as_deref(), Some("A_BOR_END"), "the key follows the edge as written");
    // `[A_BOR_END]` runs its rows out back to the flight — `AC_BREAK_-
    // NEXT` to `A_FLY_WUL`.
    for _ in 0..700 {
        lion.step(&quiet, &ground, 29100.0);
        if lion.ride_bored.is_none() {
            break;
        }
    }
    assert!(lion.ride_bored.is_none(), "the wait ends at the flight, as the chain ends");
    assert!(matches!(lion.action(), Action::BalloonFly), "and the ride goes on flying");
}

/// And run. One ask — a turned crown, in the real game `answer_the_
/// crowns` — opens the whole chain, and every number that moves him is
/// the state's own: the walk's `G=400,0 T=90`, the flight's `G=0,0`
/// (a balloon holds no fall), the climb's `F=0,1000` under `T=11,90`,
/// the roof at the level's `sufity=` line, the landing word from the
/// popped balloon's own row 6, and the descent's `G=0,200` to the
/// ground — ending, as the chain was read, back at the stand.
#[test]
fn the_ride_runs_the_chain_his_own_states_author() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!(lion.grounded(), "standing on the level's own ground first");
    let mount = (500.0, 200.0, 550.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    assert!(lion.call_balloon(&kit, mount, &roof), "the ground pose answers the meet signal");
    assert!(matches!(lion.action(), Action::BalloonWear), "the records wear state opens the chain");
    assert!(!lion.call_balloon(&kit, mount, &roof), "one chain at a time");
    // Walked toward the side the balloon is on, at the state's own
    // cap — a held direction key is not what walks him, `G` is.
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!(matches!(lion.action(), Action::BalloonToBalloon), "the walk goes on");
    assert!(lion.speed_across > 0.0 && lion.speed_across <= 90.0 + 0.01, "his `G`, its `T`: {}", lion.speed_across);
    assert!(matches!(lion.facing, Facing::Right));
    // Arrival: standing in the balloon's column ends the walk — its
    // only named exit — and the still picture of his balloon goes
    // with the boarding word.
    let mut boarded = false;
    for _ in 0..700 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if lion.take_ride_boarded() {
            boarded = true;
        }
        if matches!(lion.action(), Action::BalloonBoard) {
            break;
        }
    }
    assert!(boarded, "the still balloon is taken out of the world at the boarding");
    // The inflation's rows run out — the hitch first, the 46 rows
    // the record writes second — and he is in the balloon: the body
    // reaches the picture his own record placed there.
    for _ in 0..300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonFly) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonFly), "the boarding chain ends at the one flight");
    assert!((lion.foot_line - 250.0).abs() < 0.01, "aboard at the mount: {}", lion.foot_line);
    // `A_FLY_WUL G=0,0`: no key, no fall, no drift.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!((lion.foot_line - 250.0).abs() < 0.01, "the ride holds what the record says it holds");
    // Up held: `A_UP_WUL` — the flight's OWN pairing, not the
    // engine's. Its `T=(·,90)` is the cap of the STATE; a key the player
    // holds rises above it by the named `RIDE_VERTICAL_BOOST_PX` (the
    // twenty-seventh word, below), and the top he can reach is the sky
    // the level frames for its own birds, not the painted roof: `ran.suf`
    // y=100 sits BELOW that edge, so it no longer holds the rider, and he
    // stops at the edge band's line — y=40 at his head, which is the
    // same line every drawn flight line of this level is clamped inside
    // (twenty-eighth word, 2026-12-08, and its own test below).
    let up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..240 {
        lion.step(&up, &ground, 2000.0);
    }
    assert!(
        (lion.foot_line - (40.0 + BODY_TOP)).abs() < 0.01,
        "the sky's own edge is his top now, not the `sufity=` line at y=100: {}",
        lion.foot_line
    );
    // And the two horizontal steerings: the record writes `F=1000,0`
    // with NO sign, so which way he goes is decided by which state the
    // flight's OWN transitions name — `[A_LEFT_WUL]` under `K_BKWD`,
    // `[A_RIGHT_WUL]` under `K_FWD`. The `T=90,1` that state writes is
    // the ride's sideways pace — plus the named `RIDE_FORWARD_BOOST_PX`
    // when the forward key is the PLAYER's held key (2026-12-08: a key
    // that only re-runs the automatic state is worth 0 on screen).
    let left = StepInput { dir: -1, push: -1, ..StepInput::default() };
    let before = lion.centre;
    for _ in 0..60 {
        lion.step(&left, &ground, 2000.0);
    }
    assert!(lion.speed_across < 0.0 && lion.speed_across >= -90.0, "K_BKWD is `[A_LEFT_WUL]`: {}", lion.speed_across);
    assert!(lion.centre < before, "and it walks him back: {} then {}", before, lion.centre);
    let leftmost = lion.centre;
    let right = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..120 {
        lion.step(&right, &ground, 2000.0);
    }
    assert!(
        lion.speed_across > 0.0 && lion.speed_across <= 180.0,
        "K_FWD is `[A_RIGHT_WUL]` under its `T` plus the named forward boost: {}",
        lion.speed_across
    );
    assert!(lion.centre > leftmost, "and it walks him forward: {} then {}", leftmost, lion.centre);
    // The way out is the popped balloon's word alone. A word the
    // flight names nothing for answers nothing; the word its
    // `K_GEN2` row names latches and lands him.
    lion.balloon_signal("K_GEN9");
    lion.step(&StepInput::default(), &ground, 2000.0);
    assert!(matches!(lion.action(), Action::BalloonFly), "a word the chain asks nothing for changes nothing");
    lion.balloon_signal("K_GEN2");
    lion.step(&StepInput::default(), &ground, 2000.0);
    assert!(matches!(lion.action(), Action::BalloonLand), "the word latches — `(1)=K_GEN2` re-asks it");
    let mut fell = 0;
    while !matches!(lion.action(), Action::BalloonSetDown) && fell < 2000 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        fell += 1;
    }
    assert!(matches!(lion.action(), Action::BalloonSetDown), "his `G=0,200` to the ground, then `[A_LADOW]`");
    assert!((lion.foot_line - 600.0).abs() < 0.01, "and the ground answers: {}", lion.foot_line);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    assert!(!lion.riding(), "the chain ends at the stand that opened it");
    assert!(matches!(lion.action(), Action::Idle));
}

/// STAGE ONE OF THE SKY (the user, 2026-12-07): the level opens ON the
/// balloon, and the balloon drives itself — no forward key is held.
/// Every number is still the record's: the drive is `[A_RIGHT_WUL]`'s
/// `F=1000,0` under its own `T=90`, the climb is `[A_UP_WUL]`'s, the
/// roof is the level's `sufity=` line; what the stage rule adds is WHO
/// raises the forward word (the engine). The left/right keys belong to
/// the player — same day, a later word, and the test below carries that
/// reading.
#[test]
fn the_level_opens_on_the_balloon_and_the_balloon_drives_itself() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    let roof = [(20.0, 28820.0, 100.0)];
    lion.open_ride_in_air(&kit, None, &roof);
    assert!(lion.riding(), "the level begins on his own balloon, not on his feet");
    assert!(lion.take_ride_boarded(), "his balloon is HIS art from the first tick");
    // Nothing held: the drive gathers to `[A_RIGHT_WUL]`'s own cap.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!((lion.speed_across - 90.0).abs() < 0.01, "the record's `T=90`, driven: {}", lion.speed_across);
    let before = lion.centre;
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.centre > before + 80.0, "forward without a key: {} -> {}", before, lion.centre);
    // THE HORIZONTAL KEYS ARE THE PLAYER'S (the user, 2026-12-07:
    // "make possible to move baloon in all direction during camera
    // move"). CITED, NOT DROPPED: this test's first form held that no
    // key could brake the drive — the stage rule that gave the player
    // one axis and the level the other — and that is superseded: the
    // forward pace is the VIEW's to keep now (`follow::RIDE_CARRY_VIEW`
    // and `Lion::ride_drive`), so a backward key answers the record's
    // own `[A_LEFT_WUL]` under that state's own `T=90` and turns him.
    let back = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..120 {
        lion.step(&back, &ground, 29100.0);
    }
    assert!(
        (lion.speed_across + 90.0).abs() < 0.01,
        "a backward key is `[A_LEFT_WUL]`'s own cap: {}",
        lion.speed_across
    );
    // Up is all the player has, and it is the record's up: the climb
    // runs `[A_UP_WUL]`. Its top is the sky the level frames for its own
    // birds, not the painted roof below it (twenty-eighth word,
    // 2026-12-08, and its own test below) — while the drive keeps its
    // line, one axis each.
    let up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..240 {
        lion.step(&up, &ground, 29100.0);
    }
    assert!(lion.foot_line < 200.0, "held UP is `[A_UP_WUL]`: foot {}", lion.foot_line);
    assert!(
        (lion.foot_line - (40.0 + BODY_TOP)).abs() < 0.01,
        "the edge band's line is his top now: foot {}",
        lion.foot_line
    );
    assert!((lion.speed_across - 90.0).abs() < 0.01, "and the drive does not stall on a climb: {}", lion.speed_across);
}

/// A HELD UP OR DOWN KEY IS WORTH MORE THAN THE STATE IT RE-RUNS (the
/// user, 2026-12-08, at the same sky: "should be possible to faster move
/// up and down"). The steer states read `F=(0,1000)` under `T=(·,90)`,
/// which their own push reaches in a tenth of a second — so on that axis
/// the key owned nothing but the 90 px/s wall, and the word refused it.
/// The answer is this engine's own forward-boost law, mirrored, and asked
/// the same way: the named `lion::RIDE_VERTICAL_BOOST_PX` is what a PLAYER-held
/// key pays, and the state's `T` stays the cap of the state — which is
/// what the first half of this test asks, with the property at 0.
#[test]
fn a_held_up_or_down_key_rises_above_the_cap_of_the_state_it_re_runs() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let up = StepInput { up: true, ..StepInput::default() };
    let down = StepInput { down: true, ..StepInput::default() };

    // The record's number, with the property turned off: `[A_UP_WUL]`'s
    // own `T=(·,90)`, and the same state's other half downward.
    let plain = Tunables { ride_vertical_boost_px: 0.0, ..Tunables::default() };
    let mut lion = Lion::new(2_000.0, 200.0, plain);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!((lion.speed_down + 90.0).abs() < 0.01, "the state's own cap, unboosted: {}", lion.speed_down);
    for _ in 0..120 {
        lion.step(&down, &ground, 29_100.0);
    }
    assert!((lion.speed_down - 90.0).abs() < 0.01, "…and its other half: {}", lion.speed_down);

    // The shipped number, the same key held: 90 plus the named boost on
    // both halves, and nothing else about the ride moved.
    let props = Tunables::default();
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!(
        (lion.speed_down + 90.0 + props.ride_vertical_boost_px).abs() < 0.01,
        "a held UP is the state's cap and the boost it is given: {}",
        lion.speed_down
    );
    for _ in 0..120 {
        lion.step(&down, &ground, 29_100.0);
    }
    assert!(
        (lion.speed_down - 90.0 - props.ride_vertical_boost_px).abs() < 0.01,
        "…and a held DOWN: {}",
        lion.speed_down
    );
    // Nothing held: the ride keeps the record's other laws — its drive at
    // `[A_RIGHT_WUL]`'s own cap and no vertical word at all, boosted or
    // not. (`A_FLY_WUL G=0,0`.)
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!((lion.speed_down - 0.0).abs() < 0.01, "no key, no rise: {}", lion.speed_down);
    assert!((lion.speed_across - 90.0).abs() < 0.01, "the drive is its own: {}", lion.speed_across);
}

/// THE RIDER IS HELD TO THE SKY THE LEVEL FRAMES FOR ITS OWN BIRDS (the
/// same day, the twenty-eighth word: "mayby it is possible to fly higher
/// and extend up spawn area of birds?"). The height the answer names is
/// not invented: every drawn flight line of every level is already clamped
/// inside the picture less `creatures::FLOCK_EDGE_BUFFER_PX` (`Creature::band_for_-
/// line`), so the flock's spawn area always reached this sky and only the
/// rider could not. CITED, NOT DROPPED: RAN.01's `ran.suf` writes
/// `20,100,28800` — a ceiling at y=100, BELOW that edge. It stands as
/// paint, and it stands as a ceiling wherever it is the HIGHER of the two
/// lines, which the second half of this test asks with a roof the level
/// wrote above the edge.
#[test]
fn the_ride_is_ceiled_by_the_sky_edge_when_the_levels_roof_sits_below_it() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let props = Tunables::default();
    let sky = props.flock_edge_buffer_px;
    let up = StepInput { up: true, ..StepInput::default() };

    // The authored roof, exactly as the census reads it, and the rider
    // climbs through it to the edge band: y=100 at the painted line, y=40
    // at the sky's own, and his body's top is what either one holds.
    let roof = [(20.0, 28_820.0, 100.0)];
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &roof);
    for _ in 0..240 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!(
        (lion.foot_line - (sky + BODY_TOP)).abs() < 0.01,
        "the edge band's line, not the painted roof below it: {}",
        lion.foot_line
    );
    assert!(lion.speed_down >= 0.0, "…and the ceiling ends the climb, it does not store it: {}", lion.speed_down);

    // And a roof the level wrote ABOVE that edge is moot, not respected:
    // nothing this game frames flies outside the edge band — every drawn
    // flight line of the level is clamped inside it (`Creature::band_for_-
    // line`), and the rider shares that sky. So the edge holds him here
    // too, and the level's line is never asked.
    let high_roof = [(20.0, 28_820.0, sky - 20.0)];
    let mut lion = Lion::new(2_000.0, 200.0, props);
    lion.open_ride_in_air(&kit, None, &high_roof);
    for _ in 0..240 {
        lion.step(&up, &ground, 29_100.0);
    }
    assert!(
        (lion.foot_line - (sky + BODY_TOP)).abs() < 0.01,
        "the edge band holds him against a line above it too: {}",
        lion.foot_line
    );
}

/// The hit surface of the ride is the whole balloon with the lion under
/// it, and the price of a blow on it is the one health: the same energy
/// `hit_from` spends, at the flock's authored 20 (the user, 2026-12-07,
/// for the hit surface; 2026-12-11 for the ledger — "balloon shell and
/// lion shouldnt have separated hp"). The window is unchanged: the same
/// grace floor, one law, one number.
#[test]
fn a_blow_on_the_ride_spends_the_one_health_like_a_blow_on_foot() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let energy = lion.energy();
    assert!((lion.energy() - lion.props.energy_at_start).abs() < 0.01, "the run starts at its full");
    for graze in 1..=5 {
        assert!(lion.hit_in_the_air(lion.centre + 30.0, 20.0, 24), "graze {graze} lands");
        assert!(!lion.hit_in_the_air(lion.centre + 30.0, 20.0, 24), "the grace window takes the next");
        for _ in 0..100 {
            lion.step(&StepInput::default(), &ground, 29100.0);
        }
    }
    assert_eq!(lion.energy(), energy - 100.0, "five of the flock's authored 20s came out of his own number");
    assert!(lion.out_of_energy(), "five authored 20s spent the authored 100");
    // And the drive does not stop at a graze: the ride carries him
    // through the hit (no hit pose interrupts the ride — `step_ride`).
    assert!(lion.riding(), "a run spent out is answered by the life law, not by a fall");
}

/// THE BALLOON TAKES ITS HORIZONTAL KEYS, AND THE LEVEL KEEPS THE PACE
/// (the user, 2026-12-07: "change make possible to move baloon in all
/// direction during camera move, other words camera should move forward
/// in own pace and meantime should be possible move baloon independly,
/// and ballon moving shouldnt have influence on camera moving"). Two
/// owners, one law each: the ride answers `K_BKWD` with its record's own
/// `[A_LEFT_WUL]` under that state's own `T=90` — nothing held is still
/// `[A_RIGHT_WUL]`, exactly as the stage's first word asked — and the
/// pace the VIEW runs at is the ride record's own cap, with whether the
/// level is holding the ride. CITED, NOT DROPPED: the first word's
/// "only possible is controlling up and down", which closed these two
/// gates and answered a backward key by having the drive push back.
#[test]
fn the_balloon_takes_its_horizontal_keys_and_the_level_keeps_the_pace() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let run = |back: i32| -> (f32, f32) {
        let mut lion = Lion::new(2_000.0, 200.0, Tunables::default());
        lion.open_ride_in_air(&kit, None, &[]);
        let input = StepInput { dir: back, push: back, ..StepInput::default() };
        for _ in 0..60 {
            lion.step(&input, &ground, 29100.0);
        }
        (lion.centre, lion.speed_across)
    };
    let (flew_on, on_pace) = run(0);
    let (came_back, back_pace) = run(-1);
    let (went_on, forward_pace) = run(1);
    assert!(on_pace > 80.0, "nothing held is still the record's own drive: {on_pace}");
    assert!(back_pace < -80.0, "a backward key is the record's own `[A_LEFT_WUL]`: {back_pace}");
    assert!(came_back < flew_on - 40.0, "and the key moves him for real: {came_back} against {flew_on}");
    // A HELD FORWARD KEY IS WORTH MORE THAN THE DRIVE. The record caps
    // its forward state at the same pace the view runs at, so the key
    // alone would gain 0 px — the balloon only "pushed by the moving edge
    // of screen" (the user, 2026-12-08). The named `RIDE_FORWARD_BOOST_PX`
    // is what answers the key: capped at the record's 90 plus its 90.
    assert!((forward_pace - 180.0).abs() < 1.0, "the forward key rides the drive plus the named boost: {forward_pace}");
    assert!(went_on > flew_on + 30.0, "and it moves him for real: {went_on} against {flew_on}");

    // The pace the level's view runs at, and who is holding the ride.
    let mut lion = Lion::new(2_000.0, 200.0, Tunables::default());
    assert_eq!(lion.ride_drive(), None, "on foot the view has no pace of its own");
    lion.open_ride_in_air(&kit, None, &[]);
    assert_eq!(lion.ride_drive(), Some((90.0, true)), "the record's own `T=90`, and the drive has not moved him yet");
    let forward = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..60 {
        lion.step(&forward, &ground, 29100.0);
    }
    // A forward key is the player moving against the view, not the view
    // changing pace: the drive stays the record's own `T=90`.
    assert_eq!(lion.ride_drive(), Some((90.0, false)), "the drive runs: the view keeps that pace whatever he does");
    // A ride a CROWN called is the player's, start to finish: the view
    // follows him and has no pace of its own.
    let mut called = Lion::new(2_000.0, 600.0, Tunables::default());
    for _ in 0..5 {
        called.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(called.grounded(), "he stands on the level's ground to be asked");
    let walked = called.call_balloon(&kit, (2_060.0, 480.0, 2_100.0, 590.0), &[]);
    assert!(walked, "the turned crown calls his balloon");
    for _ in 0..300 {
        called.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(called.riding(), "and he is in the chain: {}", called.ride.is_some());
    assert!(!called.ride_driven(), "a crown's ride is not the level's drive");
    assert_eq!(called.ride_drive(), None, "…and the view keeps no pace for it");
}

/// THE ARENA TAKES THE RIDE TO THE BEGINNING OF ITS OWN GROUND, AND THE
/// SET-DOWN STAYS THERE (the user, 2026-12-08, at RAN.01: "before boss
/// fight when lion go out from baloon it doing it in wrong place should
/// at begining of platfrom", and "with no possibility of go back"). The
/// numbers are the level's: `ran.blk` lays the walking ground its own
/// bird waits on as one polyline from x=14 450 to x=14 950 at y=339, and
/// its two barrier records stand ON that plate at x=14 500 and x=14 742 —
/// which is what the sixteenth word refused ("bushes should be
/// penetrable"), and those two faces are therefore not built at all
/// (`Terrain::take_walls_inside_arenas`). So the beginning of the plate is
/// the plate: its west end with a standing body's half, x=14 482, which
/// is the same reading `step_move` uses when it stops a body at a face.
/// The arena's claim is asked of EVERY phase of the ride the
/// level drove, and that is what this test is really about: `[A_RIGHT_WUL]`
/// leaves `T=90` in the balloon's speed when `[A_START_LAD1]` begins, and
/// a body let down at 90 px/s walks 178 px forward before the ground
/// answers — the lion coming out in the middle of the platform, which is
/// the thing the word refused.
/// THE LEVEL HANDS ITS OWN RIDE TO THE PLAYER AT ITS OWN LAVA (the user,
/// 2026-12-08: "before volcanos with lava segment autoscroll level should
/// stop", and after a first reading that stopped only the VIEW's pace and
/// left the balloon driven: "camera still autoscroll on vulcanos with lava
/// segment", and of the same sitting's next words, "should earlier, before
/// checkpoint crown"). RAN.01 hangs its own `KORONA` at x=12 760, 170 px
/// before its first volcano machine and 1 690 px before the arena plate this
/// same level holds the ride at — the west line of the band its burning
/// element fills — and from that crown
/// nothing-held no longer asks the record's forward state: the picture has
/// one thing to follow, the balloon the player is steering. CITED, NOT
/// DROPPED: `[A_RIGHT_WUL]` and its `T=90` are the level's record and run
/// unchanged under a held key, which is worth the drive again
/// (`RIDE_FORWARD_BOOST_PX`), so the band is still crossed at the record's
/// own pace — by the player.
#[test]
fn the_levels_own_lava_hands_its_ride_to_the_player() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let line = 12_760.0;
    let mut lion = Lion::new(12_500.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let mut driven_past = 0;
    for tick in 0..900 {
        // The caller's half of the law as the frame loop asks it: the line
        // is said every tick, and the level drives the ride up to it —
        // which is why this loop holds nothing at first.
        lion.tell_of_his_free_flight(Some(line), None);
        let was_driven = lion.ride_driven();
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if was_driven && lion.centre >= line {
            // The hand-off is asked at the top of the ride's own state, so
            // it is complete by the NEXT tick: the state's rows carry him
            // the last few px of the level's drive.
            driven_past = tick;
            break;
        }
    }
    assert!(driven_past > 0, "the driven ride reaches the crown the level hung at its band");
    for _ in 0..2 {
        lion.tell_of_his_free_flight(Some(line), None);
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(
        !lion.ride_driven() && lion.ride_drive().is_none(),
        "past that crown the ride is the player's and the view keeps no pace of the level's"
    );
    // The record's own key still flies it, at the record's own pace: 2 s of
    // `T=90` is ~180 px.
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    let before = lion.centre;
    for _ in 0..240 {
        lion.step(&held, &ground, 29_100.0);
    }
    assert!(
        lion.centre - before > 150.0,
        "a held forward key is still worth the drive across the band: {} px in 2 s",
        lion.centre - before
    );
}

/// THE LEVEL TAKES ITS DRIVE BACK AT THE CROWN IT HANGS PAST ITS LAVA
/// (the user, 2026-12-08: "next auto camera move should back after end of
/// vulcanos with lava (vulcanos after boss fight)", then at the picture of
/// that band's last volcano still on the screen: "in that point camera
/// sould stop moving automaticly", then its landmark: "precisly after
/// first crown checkpoint after vulcans auto scroll should back"). The two
/// lines are RAN.01's own crowns, one at each end of the ground its volcano
/// class stands on — x=12 760, 170 px before its first machine, and
/// x=16 100, 165 px past its last — and the ride is the player's only BETWEEN
/// them (`world::level_records::the_lava_bands_two_lines` reads both, and
/// `world::level_records::tests::the_volcano_band_is_fenced_by_the_crowns_at_its_ends`
/// pins those two numbers off the shipped bundle). CITED,
/// NOT DROPPED: this engine first read the FIRST of those three words as
/// the band's own last column, x=15 575, which left the view running the
/// level's pace with a volcano still on the screen — the same ask, now
/// answered at the landmark the level itself placed past the volcanoes.
/// The two words that ENDED the drive ("before volcanos with lava segment
/// autoscroll level should stop", "since achive stage with volcanos
/// throving lava auto camera move should be stopped and camera should
/// follow controled baloon") both stand unchanged, and the test above is
/// that band's near end.
#[test]
fn the_level_takes_its_drive_back_at_the_crown_past_its_own_lava() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let (from, until) = (12_760.0, 16_100.0);
    let mut lion = Lion::new(15_400.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..10 {
        // The caller's half, as the frame loop asks it: both ends, every tick.
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.centre < until, "…and he is still inside the level's own band: {}", lion.centre);
    assert!(
        !lion.ride_driven() && lion.ride_drive().is_none(),
        "between the two ends of its lava the level keeps no pace: the ride is the player's"
    );
    // Past the last column: the same ride, driven by its own record again.
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..600 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
        if lion.centre >= until {
            break;
        }
    }
    assert!(lion.centre >= until, "the player's own key carries him past the level's last lava column");
    for _ in 0..2 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.ride_driven(), "past its own lava the level drives this ride again");
    assert_eq!(
        lion.ride_drive().map(|(pace, _)| pace),
        Some(90.0),
        "…at `[A_RIGHT_WUL]`'s own cap, which is the pace the view runs at"
    );
}

/// NOTHING HELD IN A SKY THE LEVEL IS NOT DRIVING STANDS THE BALLOON (the
/// user, 2026-12-08, at the picture of RAN.01's volcano band — after this
/// engine had ended the level's drive there: "still camera auto scrolling
/// after reach vulcanos with lava"). Ending the drive was not enough: the
/// flight state `[A_FLY_WUL]` carries `cap=(90,90)` under `F=(0,0)` and
/// `G=0,0`, so the balloon kept the drift the drive had given it and sailed
/// east at the level's own 90 px/s, and the view that follows the balloon
/// ran at that pace with nothing touched at the controls — the picture did
/// not change at the line at all. Playability outranks the record's letter
/// here (AGENTS.md, Invariants): no key, no motion. CITED, NOT DROPPED:
/// `G=0,0` still carries every ride the LEVEL drives — west of the band
/// below, and an arena bringing its ride to the ground its own bird waits
/// on, `the_arena_takes_the_ride_to_the_beginning_of_its_own_ground` — and
/// it stands in the sense the record writes it, on every sky: nothing in this
/// engine makes an unheld balloon fall or sink. What is taken is the SPEED a
/// released key left behind, which is the next word of the same ask (the
/// user, 2026-12-09: "i meaning when i stop pressing key baloon moves up and
/// down after press") — that too is the flight state's `cap=(90,90)` under
/// `F=(0,0)` `G=0,0` keeping what a state was once given, and the answer is
/// asked AXIS BY AXIS, of that axis's own keys, because a held forward key
/// that leaves a vertical speed behind is the same hole as a held UP that
/// leaves a forward one.
#[test]
fn the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let (from, until) = (12_760.0, 16_100.0);
    let mut lion = Lion::new(12_400.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    // West of the band the level drives, and the balloon carries its pace.
    for _ in 0..120 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    let driven = lion.speed_across;
    assert!(driven > 89.0, "at `[A_RIGHT_WUL]`'s own cap: {driven}");
    assert!(lion.centre < from, "…and it has not reached the level's own line yet: {}", lion.centre);
    // Into the band: the drive ends at its west line and the drift with it.
    for _ in 0..900 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if lion.centre >= from {
            break;
        }
    }
    assert!(lion.centre >= from, "the driven ride reaches the line the drive ends at: {}", lion.centre);
    for _ in 0..60 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.speed_across, 0.0, "a ride no key holds in that sky stands still");
    let stood = lion.centre;
    assert!(stood > from && stood < until, "…standing inside the band, at x={stood}");
    for _ in 0..120 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.centre, stood, "…and it stays standing: nothing left in that sky runs the picture");
    // His own key starts it again, and runs it at his own cap — the state's
    // plus the named boost, not the level's pace (`RIDE_FORWARD_BOOST_PX`).
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..180 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
    }
    assert!(lion.centre > stood + 150.0, "the player's own forward key runs this ride: {}", lion.centre);
    assert!(lion.centre < until, "…still inside the band, at x={}", lion.centre);
    // THE SAME LAW ON THE OTHER AXIS, AND AXIS BY AXIS (the word quoted
    // above). A press of his UP key is worth its state's cap plus the named
    // `RIDE_VERTICAL_BOOST_PX` while it is held; letting go stands the
    // balloon vertically while the forward key he never released keeps
    // running him east.
    let at_his_height = lion.foot_line;
    let rising = StepInput { up: true, push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..30 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&rising, &ground, 29_100.0);
    }
    assert!(lion.speed_down < -10.0, "a held UP key rises at its own cap: {}", lion.speed_down);
    let rose = lion.foot_line;
    for _ in 0..30 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
    }
    assert_eq!(lion.speed_down, 0.0, "the axis he let go of stands; the axis he holds does not");
    assert!(lion.speed_across > 100.0, "…and his forward key is still worth its pace: {}", lion.speed_across);
    let stood_at = lion.foot_line;
    assert!(rose < at_his_height, "…and the held key did raise him, {at_his_height} to {rose}");
    assert_eq!(stood_at, rose, "…and what he rose with, he keeps: the height, not the climb");
    for _ in 0..120 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
    }
    assert_eq!(lion.foot_line, stood_at, "…standing at that height while the other axis runs");
}

/// BACKING WEST OF THAT CROWN HANDS HIS SKY BACK TO NO ONE (the user,
/// 2026-12-09, at the same balloon inside RAN.01's band: "when baloon touch
/// left edge of screen autoscrolling seems be enabled as long as long it
/// touching it"). The view that band arms never gives ground back
/// (`follow::FollowCam::keep_his_ground`), so a player CAN back up to the
/// picture's left edge — and the west line stands EAST of where that edge is
/// when the drive ends, so backing there crosses it. Read as a plain x
/// window, that handed the ride back to the level: its `[A_RIGHT_WUL]`
/// started running the picture at 90 px/s with the balloon pinned at the
/// edge, an auto-scroll that came back the moment he let go of the forward
/// key. THE LINES ARE THEREFORE ONE-WAY: the west crown puts the ride in his
/// hands and only the east crown takes it back
/// (`Lion::stands_in_his_levels_lava`). CITED, NOT DROPPED: the west line
/// still ends the drive where the level hangs it, and a sky west of it that
/// was never crossed is the level's own — the test above is exactly that;
/// what is one-way is the handing BACK, because the picture of that stretch
/// is one-way ("camera that following character shouldnt allow move camera
/// back", 2026-12-08).
#[test]
fn backing_west_of_the_crown_hands_his_sky_back_to_no_one() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 399), pt(28_880, 399)]], 400.0);
    let (from, until) = (12_760.0, 16_100.0);
    let mut lion = Lion::new(13_000.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..10 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.stands_in_his_levels_lava(), Some(true), "a ride opened inside the band is the player's");
    // Back west, over the very line where the level let go of this ride.
    let back = StepInput { push: -1, dir: -1, ..StepInput::default() };
    for _ in 0..600 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&back, &ground, 29_100.0);
    }
    assert!(lion.centre < from, "he has backed west of the crown the drive ends at: {}", lion.centre);
    assert_eq!(lion.stands_in_his_levels_lava(), Some(true), "and that sky is still his");
    assert!(lion.ride_drive().is_none(), "the level keeps no pace of its own there — no auto-scroll at the edge");
    // His own key carries him east again, and the east crown is the one line
    // that hands the ride back.
    let held = StepInput { push: 1, dir: 1, ..StepInput::default() };
    for _ in 0..3_000 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&held, &ground, 29_100.0);
        if lion.centre >= until {
            break;
        }
    }
    assert!(lion.centre >= until, "…to the crown the level hangs past its volcanoes: {}", lion.centre);
    for _ in 0..2 {
        lion.tell_of_his_free_flight(Some(from), Some(until));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert_eq!(lion.stands_in_his_levels_lava(), Some(false), "that crown, and only that one, takes the sky back");
    assert_eq!(
        lion.ride_drive().map(|(pace, _)| pace),
        Some(90.0),
        "…and the level drives this ride again, at its record's own cap"
    );
}

#[test]
fn the_arena_takes_the_ride_to_the_beginning_of_its_own_ground() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    // RAN.01's arena as its records describe it: `ran.blk`'s plate at
    // 14 450…14 950, and its beginning the place the level's OWN crown
    // stands at, x=14 520 (`entities::stage_crown_across` — the
    // twenty-ninth word's "land exacly in place where is crown check
    // point", which supersedes the arithmetic of the plate's west end).
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: false,
        moor_line: None,
    };

    let mut lion = Lion::new(14_200.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    assert!(lion.ride_drive().is_some(), "the level drives this ride until an arena is told");
    for _ in 0..900 {
        // The caller's half of the law, asked as the frame loop asks it:
        // the arena is said every tick, and the flight's landing word is
        // raised at the line the arena begins at — nowhere earlier.
        lion.tell_of_the_arena(Some(arena));
        // …and this plate stands in the middle of the level's own lava band,
        // where the level's DRIVE of the sky is ended (the thirty-fifth
        // word). The arena's claim is what keeps him carried to the beginning
        // of its ground — not the balloon's own drift, which that same band
        // takes away (`the_ride_no_key_holds_in_its_levels_own_sky_stands_in
        // _the_sky`). Said every tick, because the frame loop says it that
        // way and the two asks must never disagree about whose hands a ride
        // is in.
        lion.tell_of_his_free_flight(Some(12_760.0), Some(16_100.0));
        // And the same told arena ends the level's DRIVE (the thirteenth
        // word's camera): from the tick the claim arms, the view has one
        // thing to follow — this balloon.
        assert!(lion.ride_drive().is_none(), "the arena's ride is not the level's drive any more");
        if lion.ride_at_the_arena_beginning() {
            lion.ask_to_be_set_down();
        }
        lion.step(&StepInput::default(), &ground, 29_100.0);
        assert!(lion.centre <= arena.begin + 0.001, "the ride never passes the line: {}", lion.centre);
    }
    assert!(lion.grounded(), "the level's own ground answered the flight's own word");
    assert!(
        (lion.centre - arena.begin).abs() < 0.001,
        "…and he was set down at the beginning of the plate, not in its middle: {}",
        lion.centre
    );

    // THE SAME CLAIM IS THE "NO GOING BACK". The ride's own backward state
    // runs — its keys are the player's — and ends at the west end of the
    // level's plate, because the arena's ground is the line the level's
    // own bird was placed on and nothing is carried off the back of it.
    let mut back = Lion::new(14_500.0, 156.0, Tunables::default());
    back.open_ride_in_air(&kit, None, &[]);
    let key = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..600 {
        back.tell_of_the_arena(Some(arena));
        back.step(&key, &ground, 29_100.0);
        assert!(back.centre >= arena.west - 0.001, "…and never past the plate's west end: {}", back.centre);
    }
    assert!(back.riding(), "being held at the level's own line does not end the ride — only its own words do");
    assert!((back.centre - arena.west).abs() < 0.001, "…it is held there: {}", back.centre);
}

/// HIS KEYS OUTRANK THE SETTLING ART (the user, 2026-12-08: "lion before
/// boss to slow going out of balloon so boss start to throw pocisk before
/// lion is on ground"). RAN.01's `[A_LADOW]` writes 46 rows of 400 ms —
/// 18.4 s, the same passage its own films measure (roadmap §Q4) — and the
/// bird's stage is raised by the lion's FEET on his plate, not by the end
/// of those rows (the thirteenth word,
/// `lib::answer_the_ground_the_levels_bird_waits_on`). Measured on the
/// accepted route: the first body left the bird about a second after the
/// ground answered and reached the lion two seconds later, while the
/// getting-off art still had some 15 s to run and his keys asked nothing.
/// The stage law is untouched; what answers now is the player — the first
/// verb he asks ends the set-down, the same end state the rows reach,
/// only sooner. CITED, NOT DROPPED: those rows still run their length for
/// a player who lets them, which is the first half of this test.
#[test]
fn his_own_keys_answer_the_set_down_the_bird_waits_for_his_feet_on() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    // RAN.01's arena as its records describe it: `ran.blk`'s plate at
    // 14 450…14 950, and its beginning the place the level's OWN crown
    // stands at, x=14 520 (`entities::stage_crown_across` — the
    // twenty-ninth word's "land exacly in place where is crown check
    // point", which supersedes the arithmetic of the plate's west end).
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: false,
        moor_line: None,
    };
    let mut lion = Lion::new(14_200.0, 156.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let mut stood_at = 0.0;
    while stood_at == 0.0 {
        lion.tell_of_the_arena(Some(arena));
        if lion.ride_at_the_arena_beginning() {
            lion.ask_to_be_set_down();
        }
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if matches!(lion.action(), Action::BalloonSetDown) {
            stood_at = lion.centre;
        }
    }
    // The rows are still running and he is held where the ground
    // answered: the record's own art, for a player who waits.
    for _ in 0..10 {
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.riding(), "the set-down's rows still run while nothing is asked");
    assert_eq!(lion.centre, stood_at, "…and they hold him on the plate, not drift him");

    // The first verb he asks ends it, and he is walking on the tick after.
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    lion.step(&walk, &ground, 29_100.0);
    assert!(!lion.riding(), "his key ends the set-down at once");
    let before = lion.centre;
    for _ in 0..60 {
        lion.step(&walk, &ground, 29_100.0);
    }
    assert!(lion.centre > before, "…and he answers his keys, which is what the word asked: {}", lion.centre);
    assert!(lion.grounded(), "on the level's own plate: {}", lion.foot_line);
}

/// THE SET-DOWN AT HIS ARENA HOLDS HIS BALLOON AT THE LINE HIS LEVEL
/// MOORED IT AT (the user, 2026-12-09, at RAN.01's boss: "at begining of
/// boss fight animation of lion that leaving baloon jest to slow, and
/// currently baloon first land on groud and when lion throw ladder baloon
/// rises, baloon should stay in air and ladder should reach ground"). The
/// two lines are the level's own: `ran.blk`'s plate at y=339 and the
/// `BAL_RAN` it places over that same plate at y=210 — a placement whose
/// `y` is its anchor point, "the same point a lion's own state art carries
/// at his feet" (`level_build::the_line_the_levels_balloons_hang_at`).
/// Measured on the accepted sky route before this law, the ride was at
/// y=96 when its own word was raised at the plate; `[A_START_LAD1]`'s
/// `G=0,200` carried it to the ground, so his balloon's own art stood ON
/// the rock with its ladder rows drawn under the ground, and at the last
/// row the level's moored picture came back 129 px higher — the landing
/// and the rising, in that order, exactly as the word says. The second
/// half of the word is the clock: `[A_LADOW]` writes 46 rows of 400 ms and
/// this engine was running them at their face value, 18.4 s of the same
/// pose. Both are fixed here: the descent ends AT the mooring, the rows
/// run at `TIME_FEED_SCALE` like every other authored state whose length
/// the level's physics decide, and the chain's end puts his feet on the
/// plate its ladder reaches.
#[test]
fn the_set_down_at_his_arena_holds_the_balloon_at_its_levels_own_mooring() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    // RAN.01's arena and RAN.01's mooring, from its own records.
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: false,
        moor_line: Some(210.0),
    };
    let mut lion = Lion::new(14_200.0, 96.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    // The ride is brought to its arena under a key that was already down
    // to fly it there (`ran-01-sky`'s own last legs), and the level's word
    // lands it at the beginning of its own ground.
    let mut asked_for = -1.0_f32;
    let mut ran = 0;
    for _ in 0..4_000 {
        lion.tell_of_the_arena(Some(arena));
        if asked_for < 0.0 && lion.ride_at_the_arena_beginning() {
            lion.ask_to_be_set_down();
        }
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if asked_for < 0.0 {
            if matches!(lion.action(), Action::BalloonSetDown) {
                asked_for = lion.foot_line;
            }
            continue;
        }
        ran += 1;
        if !lion.riding() {
            break;
        }
        // `[A_LADOW]` writes `F=0,0 G=0,0`: the state carries no motion,
        // and its frames are the going-down — the anchor row every one of
        // them keeps while the ladder grows below it. So the balloon holds.
        assert!((lion.foot_line - 210.0).abs() < 0.001, "…and the balloon does not move: {}", lion.foot_line);
    }
    assert!((asked_for - 210.0).abs() < 0.5, "the descent ends AT the mooring, not on the plate: {}", asked_for);
    assert!(ran > 0, "the set-down runs at all");

    // CITED, NOT DROPPED: those rows still run to their end, in order,
    // once. The record's own numbers, read from the shipped bundle: `[A_
    // LADOW]` writes 46 rows of 400 ms — 18.4 s of one pose at their face
    // value, which is the picture the word calls slow — and this engine
    // counts them at `TIME_FEED_SCALE`, the ÷4 the row grammar is written
    // at, the same reading `look_tempo` gives the look gestures for the
    // same complaint about the same feel.
    let authored = ran_chain_as_the_bundle_writes_it();
    assert_eq!(authored.set_down.timeline.len(), 46, "46 rows, as the level wrote them");
    let face = crate::rows::row_clock_ticks(&authored.set_down);
    let feed = crate::rows::state_ticks(&authored.set_down, crate::rows::TIME_FEED_SCALE);
    assert_eq!(face, 2_208, "…is {} ticks of the same pose at their face value", face);
    assert_eq!(face, 4 * feed, "…and the ÷4 this engine states a row list at is {feed} ticks");
    // The chain run above is on this file's shape fixture, whose set-down
    // is one row of 400 ms: it ends on that row's feed clock, not its face
    // value, with nothing asked of it.
    let rows_here = crate::rows::state_ticks(&kit.set_down, crate::rows::TIME_FEED_SCALE);
    assert!(
        (rows_here..=rows_here + 3).contains(&ran),
        "…in {} ticks, of the {} its rows' face value would take",
        ran,
        crate::rows::row_clock_ticks(&kit.set_down)
    );
    // And the chain's last row stands him on the level's own ground, the
    // foot its ladder was drawn to.
    assert!(!lion.riding(), "the chain closes at the stand that opened it, on its own");
    assert!(lion.grounded(), "and he stands on the plate that ladder reached: {}", lion.foot_line);
    assert!((lion.foot_line - 339.0).abs() < 0.5, "…on its own line: {}", lion.foot_line);
}

/// THE OTHER HALF OF THE CYCLE, AT HIS OWN BALLOON: the walk back after
/// his stage is fought, and the boarding, run at the level's numbers (the
/// forty-second word, 2026-12-09: "animation of back to ballon after fight
/// is too slow" and "baloon not parked in air during animation"). Two
/// claims, both the level's own. ONE: `[A_GO_BALON]` writes the SAME row
/// list as `[A_LADOW]` — 46 rows of 400 ms, 2 208 ticks of the lion
/// standing at his balloon at their face value — and a balloon cycle
/// cannot run one half at the state feed and the other at face value: both
/// are stated at `rows::TIME_FEED_SCALE`, 552 ticks, and its picture plays
/// at the same one. TWO: he is taken aboard AT THE LINE THE LEVEL MOORS
/// THAT BALLOON AT — the placement's own `y`, y=210, the same line the
/// set-down holds the balloon at — and not at the foot of its 206-row
/// picture at y=314. With no mooring told the picture's foot still answers,
/// which is what `the_ride_runs_the_chain_his_own_states_author` holds.
#[test]
fn the_walk_back_to_his_balloon_boards_it_at_its_mooring_at_its_levels_feed_clock() {
    let kit = ran_chain_as_the_bundle_writes_it();
    let ground = Terrain::from_polylines(&[vec![pt(14_450, 339), pt(14_950, 339)]], 400.0);
    let arena = Arena {
        begin: 14_520.0,
        west: 14_450.0,
        east: 14_950.0,
        ground_line: 339.0,
        under_him: true,
        moor_line: Some(210.0),
    };
    let mut lion = Lion::new(14_570.0, 339.0, Tunables::default());
    for _ in 0..3 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&StepInput::default(), &ground, 29_100.0);
    }
    assert!(lion.grounded(), "his stage is fought on foot, on the level's own plate");
    // The balloon's own picture box, as the load hands it (`object_picture_-
    // box`): the whole frame, ladder and all — the parked DRAWING is
    // present's, not a re-reading of the record.
    let balloon = (14_489.0, 108.0, 14_551.0, 314.0);
    assert!(lion.call_balloon(&kit, balloon, &[]), "the stand answers the crown the stage paid");
    let mut boarding = 0;
    let mut aboard_at = -1.0;
    let mut held_at_the_mooring = true;
    for _ in 0..4_000 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&StepInput::default(), &ground, 29_100.0);
        if matches!(lion.action(), Action::BalloonBoard) {
            boarding += 1;
            // HIS OWN ART DRAWS THE BALLOON WITH HIS BODY (`uj11`'s rows
            // are the same 62 × 107…206 balloon hung below him), so a body
            // left on the plate for those rows brings the level's balloon
            // down to its bushes and hands it back 129 px higher when the
            // state ends. The mooring is one line for the whole cycle.
            held_at_the_mooring &= (lion.foot_line - 210.0).abs() < 0.01;
        }
        if matches!(lion.action(), Action::BalloonFly) {
            aboard_at = lion.foot_line;
            break;
        }
    }
    // CITED, NOT DROPPED: the row list is the shipped bundle's own, and the
    // two clocks it could be counted at are named, not assumed.
    let inflation = kit.board_from_left.last().expect("the left walk's inflation state");
    assert_eq!(inflation.state, "A_GO_BALON", "the boarding chain ends at the inflation, as the record writes it");
    assert_eq!(inflation.timeline.len(), 46);
    let face = crate::rows::row_clock_ticks(inflation);
    let feed = crate::rows::feed_clock_ticks(inflation);
    assert_eq!(face, 2_208, "46 rows of 400 ms are {} ticks of standing at a balloon", face);
    assert_eq!(face, 4 * feed, "…and the state feed this engine states a row list at is {feed} ticks");
    assert!(
        (feed..=feed + 12).contains(&boarding),
        "the boarding closes in {boarding} ticks, of the {face} their face value would take"
    );
    assert!(held_at_the_mooring, "and he stands at that line for EVERY row of it, not only at its end");
    assert!(aboard_at > 0.0, "the chain ends with him aboard");
    assert!((aboard_at - 210.0).abs() < 0.5, "…at the line his level moors that balloon at: {aboard_at}");
    assert!(!lion.grounded(), "and in the air, not on the plate");
}

/// THE RIDE IS FLOORED — BY THE GROUND ITS LEVEL PUT UNDER IT, AND BY THE
/// FRAME IT IS DRAWN INSIDE (the user, 2026-12-10: "it is possible to fly
/// below map"). Asked on the shipped level at the line its own ride opens
/// at, over every x that drive reaches. The probe below printed what this
/// refuses: y=1 094 after ten seconds of a held DOWN key — the frame's own
/// bottom at y=400 passed at 2.2 s, this level's ground at y=339…399 met
/// as if it were paint, the level's death line at y=900 answering far
/// below the picture. CITED, NOT DROPPED: the ride is not clamped
/// whole-body the way the flock's birds are — the level places its own
/// balloon with its ladder drawn through the ground it moors it over, so
/// the line the player steers is what stays inside, and the set-down, the
/// descent and the mooring keep their own lines (the second half below
/// asks that a held ride is never ended by its floor).
#[test]
fn the_ride_is_floored_by_the_ground_its_level_put_under_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let (width, height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    let props = Tunables::default();
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, height);
    let kit = ran_chain_as_the_bundle_writes_it();
    // The framed sky, the same bottom every drawn flight line of this
    // level is held inside (`Creature::band_for_line`).
    let frame = terrain.world_bottom() - props.flock_edge_buffer_px;
    // The same column query the engine asks: the highest ground of the
    // column, from the top of the sky the ride is let into.
    let ground_at = |x: f32| terrain.surface_below(x, props.flock_edge_buffer_px, f32::MAX).map(|(_, line)| line);
    let down = StepInput { down: true, ..StepInput::default() };

    let mut lion = Lion::new(4_000.0, 210.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..1_800 {
        lion.step(&down, &terrain, width);
        // THE LAW, every frame of a flight that runs 30 s and 2 700 px
        // east: the balloon stands at or above both of the level's lines.
        if let Some(under) = ground_at(lion.centre) {
            assert!(
                lion.foot_line <= under + 0.01,
                "the balloon stands under the level's own ground at x={}: y={} of its {under}",
                lion.centre,
                lion.foot_line
            );
        }
        assert!(
            lion.foot_line <= frame + 0.01,
            "the balloon has left the picture the level frames at x={}: y={} of the frame's {frame}",
            lion.centre,
            lion.foot_line
        );
    }
    let floor = frame.min(ground_at(lion.centre).expect("this level's ground stands under its own sky"));
    assert!(
        (lion.foot_line - floor).abs() < 0.01,
        "a held DOWN key stands the balloon ON its floor: y={} of the level's {floor}",
        lion.foot_line
    );
    assert!(lion.speed_down <= 0.0, "…and the sink is answered, not carried under it");
    assert!(lion.riding(), "the ride is held, not ended: the set-down stays the landing's own law");

    // THE GAP: the column at the level's far face, and the step in its
    // plates near x=4 530 where the ground runs out for a few dozen px —
    // the probe prints both. Nothing stands under such a ride, and the
    // frame is what holds it: the pit law is not what answers a ride of
    // this engine's sky.
    let gap = 28_800.0;
    assert!(ground_at(gap).is_none(), "the level's ground does not answer at its far face");
    let mut lion = Lion::new(gap, 210.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    let death = manifest.level.death_line as f32;
    for _ in 0..1_800 {
        lion.step(&down, &terrain, width);
        assert!(!lion.fell_out_of_the_world(death), "a ride of this sky never falls out of the world");
        assert!(lion.foot_line <= frame + 0.01, "…it is held at the frame's own bottom: y={}", lion.foot_line);
    }
    assert!((lion.foot_line - frame).abs() < 0.01, "held at the frame's bottom, y={} of {frame}", lion.foot_line);
}

/// PROBE — a probe answers, a pin refuses. The word of 2026-12-10 ("it is
/// possible to fly below map") is a picture question, and the picture
/// answers in two parts: where the level's own ground stands under the
/// ride's line, every 100 px of the level, and how far a held DOWN key
/// carries the balloon when nothing stops it. Printed, not asserted; the
/// pin beside it refuses what this prints.
#[test]
#[ignore]
fn the_floor_under_a_ride_and_the_distance_a_held_down_key_gives_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let (width, height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, height);
    let mut no_ground = 0;
    let mut lowest = f32::MIN;
    let mut x = 0.0;
    while x < width {
        match terrain.surface_below(x, 210.0, f32::MAX) {
            Some((_, line)) => {
                let topmost = terrain.surface_below(x, 0.0, f32::MAX).map(|(_, l)| l);
                if topmost.is_some_and(|l| l < 210.0) {
                    eprintln!("PROBE ground above the ride's own line at x={x}: y={:?}", topmost);
                }
                lowest = lowest.max(line);
                if line > height {
                    eprintln!("PROBE ground below the frame at x={x}: y={line}");
                }
            }
            None => {
                no_ground += 1;
                eprintln!("PROBE no ground under x={x}");
            }
        }
        x += 100.0;
    }
    eprintln!(
        "PROBE the frame ends at y={height}; the level's ground under y=210 answers at every x but {no_ground} \
         sampled columns, its lowest answer is y={lowest}"
    );
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    let mut lion = Lion::new(4_000.0, 210.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let down = StepInput { down: true, ..StepInput::default() };
    for second in 1..=20 {
        for i in 0..60 {
            lion.step(&down, &terrain, width);
            if i % 20 == 0 {
                let under = terrain.surface_below(lion.centre, lion.foot_line - 2.0, f32::MAX);
                eprintln!("PROBE at x={:.0} y={:.2} surface_below={:?}", lion.centre, lion.foot_line, under);
            }
        }
        eprintln!("PROBE {} s of a held DOWN key: the balloon stands at y={}", second, lion.foot_line);
    }
    eprintln!("PROBE the level's own death line is y={}", manifest.level.death_line);
}

/// RAN.01's chain exactly as the shipped bundle writes it, for the test
/// that needs the record's own row counts and not this file's shape
/// fixture. The same reading the picture test above makes of the same file.
fn ran_chain_as_the_bundle_writes_it() -> BalloonRide {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle")
}

/// NO HOP ON THE LEVEL'S OWN PLATE (the user, 2026-12-08, at the volcano
/// stage: "lion shouldnt jump on the ground"). Asked where it was said:
/// the arena of the level's own bird is fought on foot — walk, strike,
/// throw — and the jump window is not opened at all there. CITED, NOT
/// DROPPED: his own script authors the jump out of the walk
/// (`A_PRE_JUMP(1)=K_JUMP`) and every other place in every other level
/// keeps it, which the second half of this test is for.
#[test]
fn the_arena_of_the_levels_own_bird_refuses_him_a_hop() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2_000, 600)]], 700.0);
    let press = StepInput { jump_pressed: true, jump_held: true, ..StepInput::default() };

    // On the plate: the press is taken and nothing comes of it, tick after
    // tick — the coyote and buffer windows are not spent on a jump that is
    // not asked.
    let arena = Arena { begin: 0.0, west: 0.0, east: 2_000.0, ground_line: 600.0, under_him: true, moor_line: None };
    let mut on_the_plate = Lion::new(300.0, 600.0, Tunables::default());
    for _ in 0..10 {
        on_the_plate.tell_of_the_arena(Some(arena));
        on_the_plate.step(&press, &ground, 2_000.0);
    }
    assert!(on_the_plate.grounded(), "he stands on the level's plate");
    assert!(!on_the_plate.in_jump(), "and no jump is asked there");

    // Anywhere else the same press is the jump his own script writes.
    let mut off_the_plate = Lion::new(300.0, 600.0, Tunables::default());
    for _ in 0..10 {
        off_the_plate.tell_of_the_arena(None);
        off_the_plate.step(&press, &ground, 2_000.0);
    }
    assert!(off_the_plate.in_jump(), "…the plate is the one place it is closed");
}

/// THE SAME ARENA TAKES THE LOOK KEYS WITH THE HOP (the user, 2026-12-10,
/// at the same stage: "lion during boss fight shouldnt have possibility of
/// jump and looking up and down"). Asked standing still on the plate, walking
/// is not the point; up and down on the plate draw no look pose, and the
/// same keys off the plate still do — the pose is the record's (`A_LOOKUP`),
/// the arena is the one place the player closed it.
#[test]
fn the_arena_of_the_levels_own_bird_takes_his_look_keys_too() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2_000, 600)]], 700.0);
    let arena = Arena { begin: 0.0, west: 0.0, east: 2_000.0, ground_line: 600.0, under_him: true, moor_line: None };
    let look = |up: bool, down: bool| StepInput { up, down, ..StepInput::default() };

    for (pressed_up, pressed_down, name) in [(true, false, "up"), (false, true, "down")] {
        let mut on_the_plate = Lion::new(300.0, 600.0, Tunables::default());
        for _ in 0..10 {
            on_the_plate.tell_of_the_arena(Some(arena));
            on_the_plate.step(&look(pressed_up, pressed_down), &ground, 2_000.0);
        }
        assert!(on_the_plate.grounded(), "he stands on the level's plate looking {name}");
        assert!(
            !matches!(on_the_plate.action(), Action::LookUp | Action::LookDown),
            "and the plate refuses the {name} look: {:?}",
            on_the_plate.action()
        );

        // Anywhere else the same key is his own `A_LOOKUP` pose.
        let mut off_the_plate = Lion::new(300.0, 600.0, Tunables::default());
        for _ in 0..10 {
            off_the_plate.tell_of_the_arena(None);
            off_the_plate.step(&look(pressed_up, pressed_down), &ground, 2_000.0);
        }
        assert!(
            matches!(off_the_plate.action(), Action::LookUp | Action::LookDown),
            "…the plate is the one place it is closed, got {:?}",
            off_the_plate.action()
        );
    }
}

/// THE ARENA HOLDS HIS WALK TO ITS TWO ENDS (the user, 2026-12-08, at
/// the volcano stage: "movement area left and right should be limited
/// during boss fight"). The sixteenth word of the same scene already took
/// the level's inner faces out of the plate and named its ends as the
/// limit — "problem is only during boss fight, bush blocking lion, mayby
/// during fight disable solid foregraund, and only limiting moving area" —
/// but what it reached was the level's ground, not the lion's body: the
/// balloon has held itself to those ends since the thirteenth word, and a
/// lion on foot still walked over the edge the picture had stopped at.
/// One line answers both halves: while his feet are on a plate that is
/// some bird's arena, the plate's two ends are faces to his body, a
/// standing body's half inside each. Not the level's wall records: no
/// `AC_BLOK` pose is asked, and the faces the level wrote there stay
/// unbuilt.
#[test]
fn the_arena_holds_his_walk_to_the_two_ends_of_its_own_plate() {
    let plate = vec![pt(14_450, 339), pt(14_950, 339)];
    let ground = Terrain::from_polylines(std::slice::from_ref(&plate), 400.0);
    let arena =
        Arena { begin: 14_520.0, west: 14_450.0, east: 14_950.0, ground_line: 339.0, under_him: true, moor_line: None };
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };

    // East, from where the ride sets him down: past the bird's own post
    // at x=14 800 and no further than the plate's end, his whole body on
    // the ground the level drew.
    let mut lion = Lion::new(14_520.0, 339.0, Tunables::default());
    for _ in 0..3_000 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&east, &ground, 28_900.0);
    }
    assert!((lion.centre - (14_950.0 - BODY_HALF)).abs() < 0.01, "held at the plate's east end: {}", lion.centre);
    assert!(lion.grounded(), "…standing on it, not off it: {}", lion.foot_line);

    // The same line asked from the other end.
    let mut lion = Lion::new(14_900.0, 339.0, Tunables::default());
    for _ in 0..3_000 {
        lion.tell_of_the_arena(Some(arena));
        lion.step(&west, &ground, 28_900.0);
    }
    assert!((lion.centre - (14_450.0 + BODY_HALF)).abs() < 0.01, "held at the plate's west end: {}", lion.centre);

    // Not told an arena — the stage over, the bird gone from the run, the
    // same ground and the same keys: the walk goes over the plate's end,
    // which is the level's own ground doing what it does everywhere else.
    let mut lion = Lion::new(14_900.0, 339.0, Tunables::default());
    for _ in 0..120 {
        lion.tell_of_the_arena(None);
        lion.step(&east, &ground, 28_900.0);
    }
    assert!(lion.centre > 14_950.0 - BODY_HALF + 50.0, "no arena, no limit: {}", lion.centre);
}

/// A BLOW A RIDE PAYS IS BLINKED LIKE ANY OTHER BLOW (the user,
/// 2026-12-08, flying RAN.01: "lion in baloon blinking for some reason in
/// intervals i should only when get demage" and, one word later,
/// "blinking on hit not works"). The first sentence complained about a
/// blow he could not see AS a blow; what was written then took the blink
/// off every blow a ride paid, and that is the second. One law answers
/// both, and it is the order `hit_in_the_air` keeps for the window and the
/// sound: a meet the window keeps off pays nothing and writes nothing at
/// all, and a meet that pays writes the blink for the window it armed —
/// the same length, the same phase, as a blow he pays standing on his own
/// feet (§the one window, 2026-11-30), and out of the same number
/// (`Lion::pay_a_blow`). The picture it hides is the whole ride, because
/// `present::lion_sheet` draws the balloon and the lion in it as one
/// frame; that IS the body his body is in.
#[test]
fn a_blow_the_balloon_pays_is_blinked_like_any_other_blow() {
    let kit = ran_chain_running();
    let mut lion = Lion::new(2_000.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 33.0, 24), "the volcano's authored 33 lands on the balloon");
    assert!(lion.energy() < lion.props.energy_at_start, "the one health paid it");
    assert!(
        (lion.energy() - (lion.props.energy_at_start - 33.0)).abs() < 0.01,
        "at the record's own price, not a scaled one"
    );
    assert!(lion.blinking(), "…and the blow he paid is shown");

    // A body that takes nothing is not a blow at all: the window is not
    // spent either, so the next real meet lands — and nothing lights a
    // blink in between. That is the "for some reason in intervals" of the
    // first sentence: no line in the log, no blink on the screen.
    let mut again = Lion::new(2_000.0, 200.0, Tunables::default());
    again.open_ride_in_air(&kit, None, &[]);
    assert!(!again.hit_in_the_air(again.centre + 30.0, 0.0, 24), "nothing to pay is not a blow");
    assert!(!again.blinking(), "and a meet that paid nothing is not blinked");
    assert!(again.hit_in_the_air(again.centre + 30.0, 33.0, 24), "…and the window was not spent on it");
    assert!(again.blinking(), "this one is");

    // The blink and the immunity are one length, on the ride as on foot:
    // the window is what keeps the next meet off, and the blink is the
    // player seeing that window run.
    let mut same = Lion::new(2_000.0, 200.0, Tunables::default());
    same.open_ride_in_air(&kit, None, &[]);
    assert!(same.hit_in_the_air(same.centre + 30.0, 20.0, 24), "a bird's authored 20 lands");
    let flat = Terrain::from_polylines(&[vec![pt(0, 400), pt(4_000, 400)]], 500.0);
    let mut ticks = 0;
    while same.blinking() {
        same.step(&StepInput::default(), &flat, 4_000.0);
        ticks += 1;
    }
    assert!(ticks >= same.props.hit_grace_ticks as usize - 2, "the blink runs the whole grace it armed: {ticks} ticks");
    assert!(!same.in_hit_window(), "and the immunity ends with the blink, not before");

    // On foot, where he pays himself, nothing about the blink changes.
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2_000, 600)]], 700.0);
    let mut on_foot = Lion::new(300.0, 600.0, Tunables::default());
    for _ in 0..5 {
        on_foot.step(&StepInput::default(), &ground, 2_000.0);
    }
    assert!(on_foot.hit_from(340.0, 10.0, 24), "a blow he pays himself");
    assert!(on_foot.blinking(), "…blinks");
}

/// THE BELT IS SHOWN THE HEALTH THE RUN IS ACTUALLY LOSING (the user,
/// 2026-12-07, flying RAN.01: "taking damage seems not works or hud lion
/// head to show health not works" — measured then, the head read his own
/// energy while the run was spending a balloon's, and never moved). What
/// closed that gap is not a second reading: since the word of 2026-12-11
/// ("balloon shell and lion shouldnt have separated hp") there is one
/// health, so the belt and the run cannot disagree, in the sky or on the
/// ground. `Lion::health_at_stake` is still the one place the interface
/// is given its numbers, and it is still a PAIR with its full, because
/// the meter is a share of a full and the full is a tunable a scenario
/// may move (`--energy`). What the pair used to choose between — the
/// shell's 1 357 at this level, nine steps of 11.1% on a ten-frame head,
/// one bird's 20 at 1.47% of it — is cited at `config/levels.ron` and
/// docs/JOURNAL.md, not kept.
#[test]
fn the_meter_is_shown_the_health_the_run_is_actually_losing() {
    let kit = ran_chain_running();
    let props = Tunables::default();
    let mut lion = Lion::new(40.0, 200.0, props);
    assert_eq!(
        lion.health_at_stake(),
        (props.energy_at_start, props.energy_at_start),
        "on foot it is his own energy, against the full its own level states"
    );
    lion.open_ride_in_air(&kit, None, &[]);
    assert_eq!(
        lion.health_at_stake(),
        (props.energy_at_start, props.energy_at_start),
        "on a ride it is the same number, against the same full — there is no other"
    );
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 33.0, 24), "a volcano class's authored 33 lands on the balloon");
    let (shown, full) = lion.health_at_stake();
    assert!(
        (shown - (props.energy_at_start - 33.0)).abs() < 0.01,
        "and the number the belt is given moved with the blow: {shown}"
    );
    assert_eq!(full, props.energy_at_start, "…measured against its own full, and it is one full");
}

/// A run spent out in the sky is a spent life, and the level's driven ride
/// RE-OPENS at the spot he marked when the deflation's rows run out (the
/// user, 2026-12-07; what the recordings show of this level — §Q2). The
/// body half: `respawn` keeps the ride's records for exactly that; the
/// `combat`/`lose_a_life` half runs the same path at the game level.
#[test]
fn the_driven_ride_reopens_at_the_spot_he_marked() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 100.0, 24), "one cloud's authored 100 empties it");
    assert!(lion.out_of_energy());
    lion.respawn(40.0, 200.0);
    lion.restore_energy();
    assert!(!lion.riding(), "the deflation runs on the ground first");
    lion.start_deflating(60);
    for _ in 0..70 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.riding() && matches!(lion.action(), Action::BalloonFly), "the sky takes him again");
    assert!(
        (lion.energy() - lion.props.energy_at_start).abs() < 0.01,
        "and the next life starts at its full: {}",
        lion.energy()
    );
    for _ in 0..120 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!((lion.speed_across - 90.0).abs() < 0.01, "driven again");
}

/// THE SKY IS OWED BACK AT THE OTHER END OF THE CUT TOO (the user,
/// 2026-12-07, at stage one of the sky: "after death lion is not in
/// baloon"). `A_DEAD(33)=|K_ANY` is the state's own second way out, and a
/// player who is still holding up or down when the screen goes black
/// answers it without meaning to. Measured on the level, 2026-12-07: every
/// scripted route — which touches no key while the cut runs — re-opened the
/// ride, and the one played run that did re-opened nothing; the law held
/// only for the runs that never answered the record's own exit.
#[test]
fn a_cut_skipped_with_a_key_still_ends_in_the_sky() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 100.0, 24), "the run is spent");
    lion.respawn(40.0, 200.0);
    lion.restore_energy();
    assert!(!lion.riding(), "the cut runs on the ground first");
    lion.start_deflating(60);
    lion.skip_deflation();
    for _ in 0..10 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(
        lion.riding() && matches!(lion.action(), Action::BalloonFly),
        "the key is the record's own way out of the cut, not a way out of the sky"
    );
    assert!(
        (lion.energy() - lion.props.energy_at_start).abs() < 0.01,
        "and the next life starts at its full: {}",
        lion.energy()
    );
}

/// The third exit of the same cut: a level whose records carry no death
/// rows at all (`start_deflating` asked with no ticks) spends the life and
/// asks the next one to run at once — the driven ride included, for the
/// same reason as the other two ends.
#[test]
fn a_life_with_no_rows_to_deflate_gives_the_sky_back_at_once() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let mut lion = Lion::new(40.0, 200.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    for _ in 0..60 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.hit_in_the_air(lion.centre + 30.0, 100.0, 24), "the run is spent");
    lion.respawn(40.0, 200.0);
    lion.restore_energy();
    lion.start_deflating(0);
    for _ in 0..10 {
        lion.step(&StepInput::default(), &ground, 29100.0);
    }
    assert!(lion.riding(), "no rows to run is not a life spent on foot");
}

/// One whole ride, walked and not argued with: the ask, the walk, the
/// boarding, the flight, the popped balloon's word, the set-down, back to
/// the stand. Every phase's own numbers are pinned by
/// `the_ride_runs_the_chain_his_own_states_author`; these two pins need to
/// be STANDING where a chain ends, so this only walks one.
fn run_one_ride(
    lion: &mut Lion,
    kit: &BalloonRide,
    ground: &Terrain,
    mount: (f32, f32, f32, f32),
    roof: &[(f32, f32, f32)],
) {
    assert!(lion.call_balloon(kit, mount, roof), "the stand answers the meet signal");
    let mut flown = false;
    for _ in 0..9000 {
        lion.step(&StepInput::default(), ground, 2000.0);
        if flown && !lion.riding() {
            return;
        }
        if matches!(lion.action(), Action::BalloonFly) && !flown {
            // What a popped balloon's `A_DEAD` row asks the chain.
            lion.balloon_signal("K_GEN2");
            flown = true;
        }
    }
    panic!("the chain never came back to the stand");
}

/// THE RIDE IS A CYCLE, NOT A RUN. `[A_STAY]` answers `A_MA_KORONE(1)=K_GEN1`
/// with no gate and no counter, `[A_LADOW]`'s ONE transition is
/// `A_STAY(1)=AC_BREAK_NEXT` — the set-down hands him back to the stand that
/// opened the chain — and `combat::answer_the_crowns` asks that meet on every
/// tick the boxes meet. Nothing in `LEW.RAN` spends a balloon or a chain:
/// looked for on the raw text on 2026-12-07 (the film reading,
/// docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q2), no word
/// in his thirty states does; the transition the first reading of this plan
/// hoped for, `[A_LADOW] → A_GO_BALON(1)=K_GEN3`, is not in the record
/// either, and is cited rather than kept. So the same mount, the one
/// placement the level wrote, is walked to and boarded a second time, and the
/// picture of it comes back into the world at the set-down.
#[test]
fn the_stand_the_set_down_hands_back_opens_the_chain_again() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    let mount = (500.0, 200.0, 550.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    run_one_ride(&mut lion, &kit, &ground, mount, &roof);
    assert!(!lion.riding(), "a ride ended");
    assert!(lion.take_ride_ended(), "its last row puts his balloon back in the world's picture");
    assert!(lion.call_balloon(&kit, mount, &roof), "and the same stand answers the meet again");
    assert!(matches!(lion.action(), Action::BalloonWear), "the same chain runs a second time");
    for _ in 0..700 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonBoard) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonBoard), "the same balloon is walked to again");
    for _ in 0..300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonFly) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonFly), "and the cycle flies again");
}

/// A ride that ends in the fall, not on the ground, still gives the
/// level its balloon back: the spawn raises the same word the set-down
/// does, so a level with one mount is not left without one.
#[test]
fn a_ride_broken_by_a_fall_gives_the_balloon_back_to_the_world() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    let mount = (500.0, 200.0, 550.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    assert!(lion.call_balloon(&kit, mount, &roof));
    // Walked to it and aboard: the ride carries him, no key asked.
    for _ in 0..1000 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if matches!(lion.action(), Action::BalloonFly) {
            break;
        }
    }
    assert!(matches!(lion.action(), Action::BalloonFly), "aboard");
    assert!(!lion.grounded(), "the ride, not the ground, holds him");
    lion.respawn(100.0, 600.0);
    assert!(lion.take_ride_ended(), "the spawn puts his balloon back");
    assert!(!lion.riding(), "and the ride went with the fall");
    let mut settled = 0;
    while !lion.grounded() && settled < 300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        settled += 1;
    }
    assert!(lion.grounded(), "the spawn stands him up");
    assert!(lion.call_balloon(&kit, mount, &roof), "the chain is open to him again");
}

/// The walk has no air form: losing the ground un-authorizes the chain.
/// Nothing is spent by it — the chain has no spent-state in the records —
/// so the same mount is walked to again.
#[test]
fn a_walk_to_the_balloon_that_loses_the_ground_gives_the_chain_back() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(300, 600)], vec![pt(0, 650), pt(2000, 650)]], 700.0);
    let mut lion = Lion::new(100.0, 600.0, Tunables::default());
    for _ in 0..3 {
        lion.step(&StepInput::default(), &ground, 2000.0);
    }
    let mount = (900.0, 200.0, 950.0, 250.0);
    let roof = [(0.0, 2000.0, 100.0)];
    assert!(lion.call_balloon(&kit, mount, &roof));
    for _ in 0..400 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        if !lion.riding() {
            break;
        }
    }
    assert!(!lion.riding(), "the walk walked off the shelf and the chain ended with it");
    let mut settled = 0;
    while !lion.grounded() && settled < 300 {
        lion.step(&StepInput::default(), &ground, 2000.0);
        settled += 1;
    }
    assert!(lion.grounded(), "the lower shelf catches him");
    assert!(lion.call_balloon(&kit, mount, &roof), "the stand answers the ask again");
}

fn walk() -> StateTimeline {
    StateTimeline {
        state: "A_WALK".into(),
        sheet: "walk".into(),
        timeline: timeline(),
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
    }
}

// A ladder column over the flat floor: rungs x 190..232, y 510..680.
/// The climb's pace, handed over with the zone exactly as the game
/// does it: the pull the pose's frames draw over the clock of those
/// rows. What the pose draws is the level's art, not this module's
/// business — `playback::offered_climb_pace` reads it; the lion only
/// ever rises at the number he is given.
const CLIMB_PACE: f32 = 80.0;

fn ladder_zone() -> ClimbZone {
    ClimbZone { left: 190.0, right: 232.0, top: 510.0, bottom: 680.0, rope: false }
}

#[test]
fn a_climb_rises_at_the_pace_its_pose_is_given() {
    let mut lion = Lion::new(210.0, 680.0, Tunables::default());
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
    for _ in 0..60 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
    }
    // 0.5 s of the grip at the pace he was given: 40 px, hand over
    // hand, on the rungs — never a jump arc, and never the 75 px this
    // climb moved while its speed and its animation were two unrelated
    // numbers, which put the lion past his own hands twice over.
    assert!((lion.foot_line - (680.0 - CLIMB_PACE * 0.5)).abs() < 3.0, "y={}", lion.foot_line);
    assert_eq!(lion.action(), Action::Climb);
    assert_eq!(lion.centre, 211.0, "gripped to the rung column centre");
    assert!(!lion.grounded());
    // Half a second MORE of the same grip is half a pull more: the
    // rise is the pace over the time, so a pose cannot be outrun and
    // a climb cannot be stalled by a frame boundary.
    for _ in 0..60 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
    }
    assert!(
        (lion.foot_line - (680.0 - CLIMB_PACE)).abs() < 4.0,
        "a whole second of the grip is one whole pace: y={}",
        lion.foot_line
    );
}

/// Space is a jump OFF a rung even while the climb key is held down.
/// A player holding Up on a ladder presses Space with the other hand
/// and means it, and the record agrees: `[A_WSP]` names
/// `A_PRE_JUMP(1)=K_JUMP`, the climb state's own jump exit. The engine
/// used to require the direction keys to be UP, which swallowed the
/// press entirely (the user, 2026-11-30: "when lion catch ladder/rope
/// i cant jump when is pressed up or down button"). What that guard
/// really had to stop — the same Up re-grabbing the rung on the very
/// next tick — is now answered where the grip is asked for: no grip
/// while the hop he just left it for is still rising. Coming down
/// inside the column with Up still held, he takes the rung again.
#[test]
fn a_jump_off_a_rung_works_with_the_climb_key_held() {
    for climb_key_held in [true, false] {
        let mut lion = Lion::new(210.0, 680.0, Tunables::default());
        let terrain = flat_terrain();
        settle(&mut lion, &terrain);
        let grip = StepInput {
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
        for _ in 0..30 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&grip, &terrain, 2240.0);
        }
        assert!(lion.climbing, "the grip is what a climb key does");
        let held_foot_line = lion.foot_line;
        // The press, with the climb key still down (the reported case)
        // and with it released (the case that worked before).
        let press = StepInput { jump_pressed: true, jump_held: true, up: climb_key_held, ..grip };
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&press, &terrain, 2240.0);
        assert!(
            !lion.climbing && lion.speed_down < 0.0,
            "the press must leave the rung and rise, with Up held = {climb_key_held}: \
             climbing={} vy={}",
            lion.climbing,
            lion.speed_down
        );
        let launched = lion.speed_down;
        // Rising, the rung does not take him back: he is off it.
        for _ in 0..12 {
            lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
            lion.step(&grip, &terrain, 2240.0);
        }
        assert!(
            !lion.climbing && lion.foot_line < held_foot_line - 10.0,
            "a hop off a rung is a hop, not a shiver on the same rung: \
             y={} from {} climbing={}",
            lion.foot_line,
            held_foot_line,
            lion.climbing
        );
        assert!(launched.abs() > JUMP_VELOCITY * 0.5, "the hop is a jump off the rung, not a climb: vy={launched}");
    }
}

#[test]
fn the_top_of_a_climb_ends_with_a_climb_out_onto_the_platform() {
    // Ladders/ropes top out exactly on the platform they belong to;
    // pushing up at the top ENDS the climb with the climb-out hop over
    // the edge (`climb_out`) — never the climb pose cycling in
    // mid-air, never a re-grip bounce while the key stays held.
    let mut lion = Lion::new(210.0, 520.0, Tunables::default());
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(-100, 680), pt(5000, 680)],
            // The platform line sits a few px below the ladder top,
            // exactly as the real ZARIA upper platform does.
            vec![pt(150, 520), pt(600, 520)],
        ],
        700.0,
    );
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
    for _ in 0..60 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
    }
    assert!(!lion.climbing, "the climb ended at the top");
    assert!(lion.grounded(), "standing on the upper platform");
    assert!((lion.foot_line - 520.0).abs() < 1.0, "y={}", lion.foot_line);
    assert_ne!(lion.action(), Action::Climb);
    // Key stays held: no re-grip, no bounce — the lion simply stands.
    for _ in 0..120 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
    }
    assert!(!lion.climbing);
    assert!((lion.foot_line - 520.0).abs() < 1.0);
}

/// EVERY CLIMB ENDS WITH THE CLIMB-OUT HOP, AND ITS HEIGHT IS THE
/// LEVEL'S FLOOR (the user, 2026-12-04: "every ladder or other climbing
/// scenario should works that after hands of lion touch platform it
/// should be throwed up slightly to reach platform"). The case the old
/// fixed 13 px rise could not answer: the floor a prop is hung to
/// stands ABOVE the top of its rung column, where the climb alone
/// cannot put him. The height is asked of the level's own ground — no
/// `DRABINKA` or `LINA` record carries a `collision` of its own, so the
/// ground is the only word any of them gives for where a climb ends —
/// and the throw is `Lion::bounce`, his air control kept. The same hop
/// answers the WALK-OFF at the top: whoever steps off a climb means the
/// same platform as whoever keeps pushing Up.
#[test]
fn the_climb_out_hops_to_the_floor_the_level_hung_the_climb_to() {
    let props = Tunables::default();
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(-100, 680), pt(5000, 680)],
            // The floor this ladder is hung to stands 20 px ABOVE the
            // top of its rung column (`ladder_zone`, top 510).
            vec![pt(150, 490), pt(900, 490)],
        ],
        700.0,
    );
    let up = StepInput { up: true, ..StepInput::default() };
    let mut lion = Lion::new(210.0, 520.0, props);
    let mut thrown = None;
    for _ in 0..150 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
        if thrown.is_none() && !lion.climbing && lion.speed_down < 0.0 {
            thrown = Some(lion.speed_down);
        }
    }
    let thrown = thrown.expect("the top of a climb throws him up");
    let plain = (2.0 * GRAVITY_RISE * CLIMB_MOUNT_CLEAR).sqrt();
    assert!(
        thrown.abs() > plain,
        "the hop is sized by the level's floor, not by a fixed clearance: {thrown} where the clearance alone gives {plain}"
    );
    assert!(thrown.abs() <= props.jump_velocity, "a mount is never above his own jump: {thrown}");
    assert!(lion.grounded(), "he ends on that floor, not back on the rung");
    assert!((lion.foot_line - 490.0).abs() < 1.0, "y={}", lion.foot_line);

    // The walk-off at the top is the same climb-out. He is already at
    // the top (a grip taken one px above it, held for a tick with Down
    // so Up never asks the hop); one step with a direction is the
    // other half of the same rule.
    let mut lion = Lion::new(210.0, 506.0, props);
    let hold = StepInput { down: true, ..StepInput::default() };
    lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
    lion.step(&hold, &terrain, 2240.0);
    assert!(lion.climbing, "the grip holds him at the top");
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
    lion.step(&walk, &terrain, 2240.0);
    assert!(!lion.climbing && lion.speed_down < 0.0, "walking off the top hops too: vy={}", lion.speed_down);
    for _ in 0..120 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&walk, &terrain, 2240.0);
    }
    assert!(lion.grounded(), "and the hop lands him on the floor it was aimed at");
    assert!((lion.foot_line - 490.0).abs() < 1.0, "y={}", lion.foot_line);
}

/// THE ASK IS BOUNDED, AND NAMED: a floor further above the top of the
/// column than `climb_mount_reach` is not the floor this climb belongs
/// to, and the hop stays the clearance alone — so a climb never becomes
/// a way to reach a ledge the level never hung it to.
#[test]
fn a_floor_beyond_the_climbs_reach_is_not_what_the_climb_out_seeks() {
    let props = Tunables::default();
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(-100, 680), pt(5000, 680)],
            // 90 px above the top of the column: out of reach.
            vec![pt(150, 420), pt(900, 420)],
        ],
        700.0,
    );
    let up = StepInput { up: true, ..StepInput::default() };
    let mut lion = Lion::new(210.0, 520.0, props);
    let cap = (2.0 * GRAVITY_RISE * CLIMB_MOUNT_CLEAR).sqrt();
    for _ in 0..200 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&up, &terrain, 2240.0);
        assert!(
            lion.speed_down >= -cap - 0.001,
            "the hop is the clearance, not the unreachable floor: vy={}",
            lion.speed_down
        );
        assert!(lion.foot_line > 480.0, "he never gets near that ledge: y={}", lion.foot_line);
    }
}

#[test]
fn the_climb_pose_freezes_while_the_grip_hangs_still() {
    // The climb animation advances only while the grip moves.
    let mut lion = Lion::new(210.0, 680.0, Tunables::default());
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
    lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
    lion.step(&up, &terrain, 2240.0);
    assert!(lion.climbing_moving(), "hand-over-hand while pushing up");
    for _ in 0..5 {
        lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert!(lion.climbing, "still gripping the ladder");
    assert!(!lion.climbing_moving(), "hanging on still: the pose must hold");
}

#[test]
fn a_grip_catches_from_the_offer_window_not_just_the_art_column() {
    // The game OFFERS the climbable ±18 px around the rungs
    // (`climb_zone`); the grip in `step` must accept the same
    // window — a narrower one silently ate grips at the foot.
    let mut lion = Lion::new(175.0, 680.0, Tunables::default()); // 15 px left of `left`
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
    lion.set_climb(Some(ladder_zone()), CLIMB_PACE);
    lion.step(&up, &terrain, 2240.0);
    assert_eq!(lion.action(), Action::Climb);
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

#[test]
fn the_authored_lake_crossing_steps_off_the_lake_edge_ledge() {
    // The AUTHORED lake edge is not the low bank: the shore
    // steps UP as a ledge — `(953,654)→(994,644)→(1007,646)→
    // (1051,633)` (the point the user calls 1030,630) — and the
    // crossing to the mid-lake stone `(1115,662)` is taken from
    // that ledge. From the low bank the stone is out of range
    // and is not the authored route.
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(624, 673), pt(984, 686)],                               // low bank
            vec![pt(953, 654), pt(994, 644), pt(1007, 646), pt(1051, 633)], // lake ledge
            vec![pt(1115, 662), pt(1183, 655)],                             // mid-lake stone
        ],
        700.0,
    );
    // Reach the ledge (the level delivers it from the crown side,
    // hopping down onto it), then hold the run AND the jump
    // through the whole arc — the natural long jump. `AIR_INTENT`
    // is what carries the gap; a walk-speed leap lands in the
    // water short of the stone.
    let mut lion = Lion::new(1000.0, 600.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.grounded());
    assert!(lion.foot_line < 650.0, "should be standing on the ledge, y={}", lion.foot_line);
    for tick in 0..160 {
        let jump = StepInput {
            dir: 1,

            push: 1,
            jump_pressed: tick == 35,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        lion.step(&jump, &terrain, 2240.0);
    }
    for _ in 0..90 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert!(lion.grounded(), "still in the air at x={}", lion.centre);
    assert!(lion.centre > 1115.0 && lion.centre < 1183.0, "missed the mid-lake stone: x={}", lion.centre);
}

#[test]
fn one_leap_can_skip_the_mid_lake_stone_into_the_water_but_not_reach_the_next_one() {
    // The stones are STEPS: the max single leap off the ledge's
    // edge overshoots the mid-lake stone into the water, but
    // must never clear the whole lake to `(1214,624)` — that was
    // the AIR_INTENT=180 window complaint ("even reachable the
    // next stone on the lake, but shouldn't in one jump").
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(953, 654), pt(994, 644), pt(1007, 646), pt(1051, 633)], // lake ledge
            vec![pt(1115, 662), pt(1183, 655)],                             // mid-lake stone
            vec![pt(1214, 624), pt(1249, 623)],                             // next stone
        ],
        700.0,
    );
    let mut lion = Lion::new(1040.0, 600.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.grounded());
    for tick in 0..170 {
        let jump = StepInput {
            dir: 1,

            push: 1, // full steering all the way = the maximum leap
            jump_pressed: tick == 12,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        lion.step(&jump, &terrain, 2240.0);
        if !lion.grounded() && lion.foot_line > 672.0 {
            break; // in the water — the leap ended short of the next stone
        }
    }
    assert!(!lion.grounded(), "landed at x={}, y={} — the lake was skipped in one leap", lion.centre, lion.foot_line);
    assert!(lion.centre < 1214.0, "reached the next stone in one leap: x={}", lion.centre);
}

#[test]
fn the_authored_climb_route_hops_shore_to_the_rock_terrace() {
    // The climb as ZARIA.01 draws it, and the route as it is played:
    // the shore, the first stone `(688,649)-(749,651)`, the rock's own
    // slope `(715,623)-(790,587)`, and the terrace
    // `(782,555)-(843,549)` at the top. From up the rock — not from the
    // water line — the hop onto the terrace needs ~113 px of arc, which
    // is what the shipped launch (490) gives. The 2026-12-03 ruling that
    // capped the arc (the tower's law, the `lion` header) is what this
    // route is checked against: the same two keys measured in the level,
    // `--spawn 700,640 --script "w0.2,j0.7"`, land the lion at
    // (823,551) there and (822.6,551.0) here; a launch of 480 — an arc
    // of 109 — lands it on the beach at (825,691) instead. The
    // terrace→crown hops are in `the_lion_lands_on_a_palm_crown…`.
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(624, 673), pt(706, 681), pt(736, 694), pt(984, 686)], // the shore, as drawn
            vec![pt(688, 649), pt(749, 651)],                             // the first stone up
            vec![pt(715, 623), pt(790, 587)],                             // the rock's own slope
            vec![pt(782, 555), pt(843, 549)],                             // the rock terrace
        ],
        700.0,
    );
    // The route is the live one, fed through the same scenario reader
    // `--script` uses: run, and take the jump while still running.
    let script = crate::inputs::Script::parse("w0.2,j0.7").expect("the route the level plays");
    let mut lion = Lion::new(700.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.grounded());
    for tick in 0..140 {
        lion.step(&script.input_at(tick), &terrain, 2240.0);
    }
    assert!(lion.grounded(), "never reached the terrace at x={}, y={}", lion.centre, lion.foot_line);
    assert!((lion.foot_line - 552.0).abs() < 3.0, "not on the terrace: y={}", lion.foot_line);
    assert!(lion.centre > 782.0 && lion.centre < 843.0, "terrace landing x={}", lion.centre);
}

#[test]
fn the_lion_lands_on_a_palm_crown_and_stands_there() {
    // The AUTHORED pair: the rock terrace `(782,555)-(843,549)`
    // and the mid-map PALMA's baked crown platform
    // `(838,475)-(900,475)`. The two overlap in x at 838..843 —
    // the canonical hop is a near-vertical rise from the rock's
    // edge with a whisper of rightward drift, then brake.
    let terrain = Terrain::from_polylines(
        &[
            vec![pt(782, 555), pt(843, 549)], // rock terrace
            vec![pt(838, 475), pt(900, 475)], // palm crown platform
        ],
        700.0,
    );
    let mut lion = Lion::new(825.0, 549.0, Tunables::default());
    for _ in 0..30 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert!(lion.grounded());
    // Press once, hold the jump through the rise (releasing early
    // CUTS it — the variable-height mechanic), steering right for
    // only its first 10 ticks: the ramp keeps drift ~25 px and
    // momentum coasts the arc onto the crown's left half.
    for tick in 0..60 {
        let step = StepInput {
            dir: if tick < 20 { 1 } else { 0 },
            push: if tick < 20 { 1 } else { 0 },
            jump_pressed: tick == 0,
            jump_held: true,
            up: false,
            down: false,
            equip_pressed: false,
            use_pressed: false,
            throw_pressed: false,
            use_held: false,
        };
        lion.step(&step, &terrain, 2240.0);
    }
    for _ in 0..120 {
        lion.step(&StepInput::default(), &terrain, 2240.0);
    }
    assert!(lion.grounded(), "not on the palm crown: x={}, y={}", lion.centre, lion.foot_line);
    assert!((lion.foot_line - 475.0).abs() < 1.0, "y={}", lion.foot_line);
    assert!(lion.centre > 838.0 && lion.centre < 900.0, "x={}", lion.centre);
}

// (Retired here, at `2a1b081`, was a test named
// re_pressing_up_keeps_the_grip_a_space_press_hops_off: it pinned a
// `jump_pressed` alongside `up: true` never ejecting, because
// "Up doubles as the jump key". That state cannot occur in this game's
// mapping — Space is the ONLY jump key (see `main`'s keyboard map) — and
// a jump press WITH a climb key held is exactly the gesture of a player
// reaching for a hop off a rung. The record names the gesture too:
// `[A_WSP]` carries `A_PRE_JUMP(1)=K_JUMP` as its own jump exit. The
// player reported the swallow it caused (2026-11-30: "when lion catch
// ladder/rope i cant jump when is pressed up or down button");
// `a_jump_off_a_rung_works_with_the_climb_key_held` now pins both
// halves instead — Up alone keeps the grip, the jump key takes him off
// the rung whatever the climb keys are doing.)

// --- the fight ------------------------------------------------------
//
// The clocks below are the tick counts `main.rs` derives from the
// real `A_FIGHT`/`A_FIGHT_END` row lists; what is under test is the
// law those numbers carry: the blow is only out at the rows the
// state armed, the reaction it takes is its own `A_DOSTAL`, and
// energy moves only through those two.

fn fight_spec(windows: Vec<(i64, i64)>) -> FightSpec {
    fight_of(vec![blow(24, windows)])
}

/// One blow of a test attack: `ticks` of rows, its strike open at
/// `windows`, and no pull of its own.
fn blow(ticks: i64, windows: Vec<(i64, i64)>) -> Blow {
    Blow { timeline: walk(), atk_ticks: ticks, windows, pull: Vec::new() }
}

/// An attack writing those blows, and the 12-tick end its chain
/// names after them. Nothing chains on a press unless a test says
/// so — that is the air poses' shape, and the plain fixture keeps
/// it, so the tests below ask for the chaining states on purpose.
fn fight_of(blows: Vec<Blow>) -> FightSpec {
    FightSpec {
        variant: FightVariant::Ground,
        blows,
        end_timeline: Some(walk()),
        end_ticks: 12,
        chain_on_press: false,
        chain_on_hold: false,
        cycle_replay: None,
    }
}

#[test]
fn his_blow_is_out_only_at_the_rows_his_state_arms_it() {
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert_eq!(lion.energy(), ENERGY_AT_START, "the level starts him full");
    let spec = fight_spec(vec![(5, 10)]);
    assert!(lion.start_fight(&spec), "feet planted and nothing else running");

    let still = StepInput::default();
    for _ in 0..4 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Fight, "the pose his state names");
    assert!(!lion.fight_hit_open(), "before its `ATC_ON` row the blow is not out");
    for _ in 0..2 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.fight_hit_open(), "between `ATC_ON` and `ATC_OFF` it is");
    for _ in 0..18 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "the state's own end follows the attack");
    assert!(!lion.fight_hit_open(), "the end is a pose, not a second blow");
    for _ in 0..13 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Idle, "and when its rows are done, so is the fight");
}

#[test]
fn a_press_inside_a_swing_waits_for_the_sheathe_and_lands_next() {
    // A state that writes no self-raiser — the shape of the two
    // air poses, which `[A_FIGHT_UP]` ends at row 9 into the jump
    // — never drops a press either, but has nothing to chain
    // into. The press is kept in a buffer and answered the moment
    // the chain is over: the same answer this engine already
    // gives the jump key. (For the four ground states, which DO
    // raise themselves, see
    // `three_presses_in_series_are_three_blows_in_series`.)
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let spec = fight_spec(vec![(5, 10)]);
    let still = StepInput::default();
    assert!(lion.start_fight(&spec));
    for _ in 0..7 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.fight_hit_open(), "the first swing is mid-window");
    let first = lion.fight_id();
    assert!(!lion.start_fight(&spec), "the press is remembered, not spent on a swing already running");
    assert_eq!(lion.fight_id(), first, "the first swing keeps its rows");
    assert!(!lion.fight_queued(), "while a swing runs the press cannot land");
    // The rest of the attack (17 ticks) and the whole sheathe
    // (12): the chain ends, and the press is still alive.
    for _ in 0..17 + 12 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.fighting(), "machete away");
    assert!(lion.fight_queued(), "the press is still held");
    assert!(lion.start_fight(&spec), "so now it is answered");
    assert_ne!(lion.fight_id(), first, "as its own swing");
    assert!(!lion.fight_queued(), "and answered once, not twice");
}

#[test]
fn presses_inside_one_swing_answer_exactly_one_more_swing() {
    // Mashing during a swing is not lost and not multiplied: the
    // presses are one intent, kept while the pose runs, and answered
    // once when the machete is back in the bag. A press made while
    // nothing runs starts its own swing, as ever.
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let spec = fight_spec(vec![(5, 10)]);
    let still = StepInput::default();
    assert!(lion.start_fight(&spec));
    let first = lion.fight_id();
    for _ in 0..5 {
        lion.step(&still, &terrain, 2240.0);
    }
    for _ in 0..3 {
        assert!(!lion.start_fight(&spec), "the press is kept, not spent");
    }
    assert_eq!(lion.fight_id(), first, "the first swing keeps its rows");
    // The rest of the attack and the whole sheathe: one answer.
    for _ in 0..19 + 12 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.fighting(), "machete away");
    assert!(lion.fight_queued(), "the press is held to exactly this moment");
    assert!(lion.start_fight(&spec), "answered once");
    assert_ne!(lion.fight_id(), first, "as its own swing");
    for _ in 0..24 + 12 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.fighting(), "the second chain ran to its end");
    assert!(!lion.fight_queued(), "and nothing left over from the mashing");
}

#[test]
fn three_presses_in_series_are_three_blows_in_series() {
    // The four ground states raise THEMSELVES on a press at any
    // row — `A_FIGHT(x)=K_FIRE` and its three twins — and their
    // own rows hold a loop continuation (`19,100,GOTO 11`,
    // `15,200,GOTO 8`). So a press answers the NEXT blow their
    // rows write, and past that the cycle runs again: the first
    // blow's animation, then the second's — repeating only the
    // last is one animal stuck on half its swing. Three presses
    // in series are three swings in series, no sheathe between,
    // and the bag comes out only when the pressing stops. (ENGINE
    // LAW: the record writes the continuation ONCE but the raiser
    // at EVERY row.)
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
    spec.chain_on_press = true;
    let still = StepInput::default();
    assert!(lion.start_fight(&spec));
    assert_eq!(lion.fight_blow_runs(), 1, "the first press is the first blow");
    // Press #2, made mid-swing: kept, never spent on the swing
    // already running, answered at its end row.
    for _ in 0..5 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.start_fight(&spec), "the press is kept, not spent");
    for _ in 0..19 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.fighting(), "blow one is done, the chain is not");
    assert_eq!(lion.fight_blow(), 1, "its own rows name the next blow — that one is taken");
    assert_eq!(lion.action(), Action::Fight, "no sheathe in the middle of a chain");
    // Press #3, mid its second blow: the rows name no further
    // blow, but the state raises itself — so the cycle of its own
    // blows runs again, FROM THE FIRST. The lengths tell which
    // animation is playing: the first blow is 24 ticks, the second
    // 16, and at 16 ticks in it must not have changed over yet.
    assert!(!lion.start_fight(&spec), "kept again, as ever");
    for _ in 0..16 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 3, "a third blow in series, past the two its rows write");
    assert_eq!(lion.fight_blow(), 0, "cycled back to the FIRST blow's animation");
    assert_eq!(lion.action(), Action::Fight, "no sheathe in the cycle either");
    // The lengths say which animation is playing: sixteen ticks in,
    // a second-animation cycle would already be over.
    for _ in 0..16 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 3, "16 ticks in and it has NOT cycled over: its length is the first blow's 24");
    // Press #4, made inside the cycled first blow: answered at its
    // end by the SECOND animation again.
    assert!(!lion.start_fight(&spec), "kept a fourth time");
    for _ in 0..8 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 4, "the fourth press answers too");
    assert_eq!(lion.fight_blow(), 1, "and the cycle moves to the second animation");
    for _ in 0..16 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "when the pressing stops, the bag comes out");
    for _ in 0..12 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Idle, "the hide played whole, and the fight is over");
}

#[test]
fn a_held_key_asks_the_chain_on_and_a_release_ends_it() {
    // The weapon whose spec says holding it asks — the packa. Its
    // raiser (`A_FG_PACKA(x)=K_FIRE`) is written at EVERY row and the
    // reference build matches such a line against the LIVE key, not an
    // edge (`ll_play.c::live_bits_with`), so holding the key down
    // through the end of a blow is still asking, and the next authored
    // blow answers. Releasing before the next junction is the asking
    // stopping: the blow running finishes, the hide runs, done. Same
    // fixture as the presses-in-series test, one key held instead of
    // pressed.
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
    spec.chain_on_press = true;
    spec.chain_on_hold = true;
    let held = StepInput { use_held: true, ..StepInput::default() };
    let still = StepInput::default();
    // Started by a press (the caller's edge); the key stays down.
    assert!(lion.start_fight(&spec));
    for _ in 0..24 + 16 + 16 {
        lion.step(&held, &terrain, 2240.0);
    }
    assert!(lion.fighting(), "the hold keeps the chain running");
    assert_eq!(
        lion.fight_blow_runs(),
        3,
        "blow one, blow two, the cycle begun — every junction asked by the key itself"
    );
    assert_eq!(lion.fight_blow(), 0, "cycled back to the first animation");
    // Let go mid-cycle, before the next junction: the running blow
    // finishes and the hide comes. The cycle's first blow is 24
    // rows and 56 steps in it sits 16 rows deep, so its end row —
    // the next junction — is 8 steps away: step to it with the
    // key held, THEN release; the release before any further
    // junction ends the chain.
    for _ in 0..8 {
        lion.step(&held, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 4, "the held key answers that junction too");
    // The released blow (16 rows) runs out, its hide (12) starts,
    // and after the hide the fight is simply over.
    for _ in 0..16 + 6 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "released before the next row: the bag comes out");
    for _ in 0..6 + 8 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.fighting(), "and the hide ran whole");
}

#[test]
fn a_held_key_does_not_run_the_machete_like_the_packa() {
    // The other half of the rule above, at the player's word: the
    // machete answers the same for a long press and for a key stroke,
    // and it should not run like the packa. A spec that does not
    // answer a held key (`chain_on_hold` false — what `load_fight`
    // builds for the machete) plays the ONE attack its rows write and
    // sheathes it however long the key stays down; a fresh press after
    // that is a new attack, because presses are never refused.
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
    spec.chain_on_press = true;
    let held = StepInput { use_held: true, ..StepInput::default() };
    assert!(lion.start_fight(&spec), "started by the press edge");
    for _ in 0..24 {
        lion.step(&held, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 1, "its first blow, and no second one");
    assert_eq!(lion.action(), Action::FightEnd, "the key is still down and the bag comes out anyway");
    for _ in 0..12 {
        lion.step(&held, &terrain, 2240.0);
    }
    assert!(!lion.fighting(), "one long press is one attack");
    assert!(lion.start_fight(&spec), "a press is still a new attack");
}

#[test]
fn the_cycles_of_a_chain_drop_the_drawing_of_the_weapon() {
    // `[A_FIGHT]` opens with the machete coming out of the bag —
    // `1,300 2,300 3,300` reach behind the lion's back — and that
    // opening belongs to the FIRST attack only. A cycle back to
    // that blow plays the state's cycle version (`FightSpec::
    // cycle_replay`: its strike from its own first `ATC_ON` row),
    // which here is SHORTER than the full rows. The timings say
    // which one ran: 24 ticks for the opening press, 8 for every
    // cycle after it.
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let mut spec = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
    spec.chain_on_press = true;
    spec.cycle_replay = Some(blow(8, vec![(0, 3)]));
    let still = StepInput::default();
    assert!(lion.start_fight(&spec));
    // First press: the FULL first blow — this is the moment the
    // weapon leaves the bag, and its rows play.
    for _ in 0..23 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 1, "23 ticks in and the full opening still runs");
    assert!(!lion.start_fight(&spec), "the second press waits");
    lion.step(&still, &terrain, 2240.0);
    assert_eq!(lion.fight_blow_runs(), 2, "answered by the second blow at its end");
    // Cycle #1 back to the first blow: the cycle version, 8 ticks.
    assert!(!lion.start_fight(&spec), "the third press waits");
    for _ in 0..7 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow(), 1, "still the second blow, 7 ticks into its 16");
    for _ in 0..9 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow(), 0, "cycled to the first blow");
    assert_eq!(lion.fight_blow_runs(), 3);
    for _ in 0..7 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow_runs(), 3, "7 ticks into a cycle of the first blow");
    assert!(!lion.start_fight(&spec), "the fourth press waits");
    lion.step(&still, &terrain, 2240.0);
    assert_eq!(lion.fight_blow_runs(), 4, "the cycle lasted 8 ticks, not the full 24 — the drawing did not play again");
    // And let go: the chain ends with its hide like any other.
    for _ in 0..16 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "the bag comes out when the pressing stops");
}

#[test]
fn a_press_during_the_sheathe_comes_straight_back_out() {
    // `[A_FIGHT_END]` writes `A_FIGHT(6)=K_FIRE,K_F1` in its own
    // header: the sheathe itself raises the attack back. A press
    // made while the weapon is going back answers from the
    // sheathe — the chain goes on, and the hide that follows the
    // new blow plays WHOLE, not with the rows this one left.
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let mut spec = fight_of(vec![blow(24, vec![(5, 10)])]);
    spec.chain_on_press = true;
    let still = StepInput::default();
    assert!(lion.start_fight(&spec));
    // One whole blow with NO press waiting at its end: the state
    // walks past its loop row into the hide.
    for _ in 0..24 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "the sheathe runs");
    for _ in 0..4 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.start_fight(&spec), "a press inside the sheathe is kept, not spent on a new attack");
    lion.step(&still, &terrain, 2240.0);
    assert_eq!(lion.action(), Action::Fight, "and the sheathe answers it straight back out");
    assert_eq!(lion.fight_blow_runs(), 2, "one more blow at the loop row");
    // Let it run out: the hide after the chained blow is the
    // whole 12-row picture, not the 8 rows the first left.
    for _ in 0..24 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "the hide again");
    for _ in 0..11 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "eleven ticks in it still runs: re-started whole, not resumed");
    for _ in 0..2 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::Idle, "and then the fight is over");
}

#[test]
fn one_press_is_one_blow_and_the_next_press_the_blow_after_it() {
    // His states write more than one blow: `[A_FIGHT]` arms two
    // strikes (`8,300,ATC_ON … 13,100,ATC_OFF`, then a second
    // wind-up and `17,100,ATC_ON`) and `A_FG_PACKA` writes
    // `15,200,GOTO 8` to run its thrust again. One press answers ONE
    // of them; the rows the state writes after that blow are not
    // played unless he asks for them. The next press is answered at
    // the row where the first blow ends — the same pose, no sheathe
    // stitched between — and a press made after the LAST blow starts
    // a fresh attack, as ever.
    let terrain = flat_terrain();
    let still = StepInput::default();
    let mut two_blows = fight_of(vec![blow(24, vec![(5, 10)]), blow(16, vec![(2, 7)])]);
    // The two-blow shapes in this level — `[A_FIGHT]` with its two
    // armed windows, `[A_FG_PACKA]` with its `GOTO` — are exactly
    // the four states that also raise themselves (`A_FIGHT(x)=
    // K_FIRE`), so this fixture carries that too.
    two_blows.chain_on_press = true;

    // One press: one blow, then the machete away.
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.start_fight(&two_blows));
    for _ in 0..24 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_blow(), 0, "one press runs one blow, whatever rows are left");
    assert_eq!(lion.action(), Action::FightEnd, "and then sheathes");

    // Two presses: the second answers with the state's own next
    // blow, at the row the first one ended.
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.start_fight(&two_blows), "the first press starts the first blow");
    for _ in 0..10 {
        lion.step(&still, &terrain, 2240.0);
    }
    let pressed = lion.start_fight(&two_blows);
    assert!(!pressed, "a press inside a swing waits, it does not start another");
    assert_eq!(lion.fight_blow(), 0, "the first swing is still running to its end");
    for _ in 0..14 {
        lion.step(&still, &terrain, 2240.0);
    }
    let next = lion.fight_blow();
    assert_eq!(next, 1, "the press is answered by the next blow of the attack");
    assert_eq!(lion.action(), Action::Fight, "the pose goes on — no sheathe between blows");
    assert_eq!(lion.fight_blow_count(), 2, "and this attack writes no third");
    for _ in 0..3 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.fight_hit_open(), "the second blow is out at the rows IT armed");
    for _ in 0..13 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.action(), Action::FightEnd, "the last blow is followed by the end");
    for _ in 0..13 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(!lion.fighting(), "and the fight is over");
}

#[test]
fn a_jump_or_a_step_back_answers_out_of_the_swing() {
    // A swing is not a commitment he cannot leave. His own state
    // names the way out (`A_FIGHT(1)=K_JUMP` raises `A_JUMP_S`,
    // `A_FG_PACKA(1)=K_JUMP` the same); this engine answers that
    // key at any row of the pose, and the direction key on the far
    // side of his facing with it — the step back. Neither leaves a
    // sheathe running behind him.
    let terrain = flat_terrain();
    let still = StepInput::default();
    let spec = fight_spec(vec![(5, 10)]);

    // The jump key, in the middle of the rows.
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    assert!(lion.start_fight(&spec));
    for _ in 0..6 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.fighting(), "the swing is running");
    let space = StepInput {
        dir: 0,

        push: 0,
        jump_pressed: true,
        jump_held: true,
        up: false,
        down: false,
        equip_pressed: false,
        use_pressed: false,
        throw_pressed: false,
        use_held: false,
    };
    lion.step(&space, &terrain, 2240.0);
    assert!(!lion.fighting(), "the jump answers out of the pose");
    assert!(lion.speed_down < 0.0, "and he is leaving the ground");
    assert_eq!(lion.action(), Action::Air);

    // The step back: he faces right, and holds left.
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    let right = StepInput { dir: 1, push: 1, ..still };
    for _ in 0..10 {
        lion.step(&right, &terrain, 2240.0);
    }
    assert_eq!(lion.facing, Facing::Right, "walking right faces right");
    let planted_at = lion.centre;
    assert!(lion.start_fight(&spec), "the attack plants him");
    for _ in 0..6 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.fighting() && lion.centre == planted_at, "and holds him there");
    let back = StepInput { dir: -1, push: -1, ..still };
    lion.step(&back, &terrain, 2240.0);
    assert!(!lion.fighting(), "the step back answers out of the pose");
    for _ in 0..10 {
        lion.step(&back, &terrain, 2240.0);
    }
    assert!(lion.centre < planted_at, "and he walks back the way he faced the swing");
}

#[test]
fn a_blow_starts_out_of_the_walk_and_plants_the_feet() {
    // Both orders of the keys answer, because his script does not
    // know which came first: `[A_DRAP]` and `[A_WALK]` write the same
    // raisers (`A_FIGHT(1)=K_FIRE,K_F1`, `A_FG_PACKA(1)=K_FIRE,K_F2`).
    // So a press while walking starts the ground pose — and the pose is
    // still planted: the stride's speed goes at the entry, exactly as
    // a chained next blow drops it, and what moves him through the
    // swing after that is the state's own `FC` rows
    // (`the_blow_carries_him_only_while_a_key_toward_it_is_held`).
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    let spec = fight_spec(vec![(5, 10)]);
    let still = StepInput::default();

    // Walking: past the Idle/Walk line for certain.
    let forward = StepInput { dir: 1, push: 1, ..still };
    for _ in 0..20 {
        lion.step(&forward, &terrain, 2240.0);
    }
    assert!(lion.speed_across.abs() > 5.0, "he is walking: vx {}", lion.speed_across);
    assert!(lion.start_fight(&spec), "arrow first, tool second: the blow starts");
    assert_eq!(lion.action(), Action::Fight);
    assert_eq!(lion.speed_across, 0.0, "and the pose plants his feet as it begins");
}

#[test]
fn the_air_blow_keeps_its_air_body() {
    // The `_UP` poses are raised on air by their own records, and the
    // ground poses plant the feet: an air swing keeps whatever speed
    // the body already has (`start_fight` zeroes `speed_across` for the ground
    // variants only).
    let mut lion = Lion::new(300.0, 400.0, Tunables::default()); // mid-jump, falling
    lion.speed_across = 30.0; // plainly faster than the standing line
    let spec = FightSpec { variant: FightVariant::Up, ..fight_spec(vec![(3, 8)]) };
    assert!(!lion.grounded(), "on air");
    assert!(lion.start_fight(&spec), "the air pose takes the air body");
    assert_eq!(lion.action(), Action::FightUp);
    assert_eq!(lion.speed_across, 30.0, "and none of it is taken away");
}

#[test]
fn the_blow_carries_him_only_while_a_key_toward_it_is_held() {
    // `A_FIGHT` writes its step into its art rows — `9,300,FC 100,0`
    // `10,500,FC 90,0` `11,500,FC 90,0` `15,300,FC 100,0` `19,200,
    // FC 120,0` — and a state that writes none (the `_UP` poses, the
    // pickaxe cut) stands its ground. The engine carries the body on
    // those rows only, and nowhere else: here the pull is pinned to
    // eight ticks of a test state, so the distance it adds is those
    // eight ticks and nothing more. And the carry answers the key:
    // it runs while a direction toward the facing is HELD, and not
    // otherwise — "character should go forward during attacking
    // only when is pressed directional arrow" — so the same rows
    // that slide him with the key held plant him feet-fast without
    // it.
    let terrain = flat_terrain();
    let still = StepInput::default();
    fn walking_right(terrain: &Terrain) -> Lion {
        // Faces him right first, so the right key is the key TOWARD
        // the blow and the left key is the step back.
        let mut lion = Lion::new(300.0, 640.0, Tunables::default());
        settle(&mut lion, terrain);
        let key = StepInput { dir: 1, push: 1, ..StepInput::default() };
        for _ in 0..10 {
            lion.step(&key, terrain, 2240.0);
        }
        assert_eq!(lion.facing, Facing::Right, "walking right faces right");
        lion
    }

    let mut walk_in = walking_right(&terrain);
    settle(&mut walk_in, &terrain); // stand him, but keep the facing
    assert_eq!(walk_in.facing, Facing::Right);
    let x_at = walk_in.centre;
    let planted = fight_spec(vec![(5, 10)]);
    assert!(walk_in.start_fight(&planted), "a standing body may start");
    let mut lion = walk_in;
    for _ in 0..24 + 11 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_phase, 2, "the plain pose ran to its last row");
    assert_eq!(lion.centre, x_at, "a state with no `FC` row does not step");

    let mut stepping = fight_spec(vec![(5, 10)]);
    // The units are the state's own: 100 of `FC` is half a walk.
    stepping.blows[0].pull = vec![(5, 12, FC_PX_PER_UNIT * 100.0)];

    // No key at all: the rows run, the feet stay down.
    let mut lion = walking_right(&terrain);
    settle(&mut lion, &terrain);
    let x_at = lion.centre;
    assert!(lion.start_fight(&stepping));
    for _ in 0..24 + 11 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_phase, 2, "the pose ran its rows to the last one");
    assert_eq!(lion.centre, x_at, "unasked, the blow plants him: no press, no carry");

    // The key toward the facing: now the rows carry him their full
    // length — and nothing beyond it, because the pose's planted
    // shadow still owns the keys while its rows run. Measured at
    // the pose's own last row: a step PAST it is ordinary walking
    // again, and this is the test of what the pose carries.
    let mut lion = walking_right(&terrain);
    settle(&mut lion, &terrain);
    let x_at = lion.centre;
    assert!(lion.start_fight(&stepping));
    let toward = StepInput { dir: 1, push: 1, ..still };
    // The fixture's rows: 24 ticks of the blow, and its end's
    // first 11. The LAST end step is then a step with the body
    // still inert (the pose ends mid-step on it) — one step more
    // would be ordinary walking on the still-held key, and this
    // measures the pose's carry alone.
    for _ in 0..24 + 11 {
        lion.step(&toward, &terrain, 2240.0);
    }
    assert_eq!(lion.fight_phase, 2, "the end pose is on its last row");
    let carried = lion.centre - x_at;
    let expected = FC_PX_PER_UNIT * 100.0 * 8.0 * PHYS_DT;
    assert!((carried - expected).abs() < 0.05, "the `FC` rows carry him exactly their length: {carried} vs {expected}");
}

#[test]
fn an_air_attack_ends_at_itself_and_not_in_the_ground_recovery() {
    // The `_UP` poses name no end state: `[A_FIGHT_UP]`'s last rows
    // hand back to the jump (`A_FIGHT_UP(9)=AC_BREAK_NEXT` → A_JUMP).
    // Playing the ground `A_FIGHT_END` there was the air attack
    // holding a crouching pose in mid-air.
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 400.0, Tunables::default()); // mid-jump, falling
    let spec = FightSpec { variant: FightVariant::Up, ..fight_spec(vec![(3, 8)]) };
    let still = StepInput::default();
    assert!(lion.start_fight(&spec));
    assert_eq!(lion.action(), Action::FightUp, "the air pose his state names");
    for _ in 0..24 {
        lion.step(&still, &terrain, 2240.0);
    }
    assert!(lion.speed_down > 0.0, "the air body keeps falling through the pose");
    assert!(!lion.fighting(), "and the state ends at its own last row");
    assert_ne!(lion.action(), Action::FightEnd, "no ground recovery follows it");
}

#[test]
fn a_hit_takes_energy_and_answers_with_his_own_dostal() {
    let terrain = flat_terrain();
    let mut lion = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut lion, &terrain);
    // The authored `damage=` of a rhino standing at his right hand.
    assert!(lion.hit_from(340.0, 10.0, 24), "a strike that reaches him lands");
    assert_eq!(lion.energy(), 90.0);
    assert_eq!(lion.action(), Action::Hit, "and his script's answer is the reaction");
    assert!(lion.speed_across < 0.0, "the `I -320,-250` throws him away from the striker");

    // The reference build's own gate (PR-539's `hit_cd`): while the
    // reaction runs, no second hit lands — one blow, one loss.
    let mut steps = 0;
    while steps < 20 {
        assert!(!lion.hit_from(340.0, 10.0, 24), "step {steps}: the grace holds");
        lion.step(&StepInput::default(), &terrain, 2240.0);
        steps += 1;
    }
    assert_eq!(lion.energy(), 90.0, "one blow takes one bite");

    // The window's length is the reaction's own rows with the grace
    // floor under it: this engine arms the immunity for the `len_ticks`
    // its `A_DOSTAL` art is counted on and never for less than
    // `hit_grace_ticks`, and the blink spans exactly that one window
    // (2026-11-30, the user asked the blink and the immunity to be one
    // window; 2026-12-02, the same user refused a window shorter than
    // the level gives its own animals — see `lion::HIT_GRACE_TICKS`,
    // where the measured numbers and the reason are written).
    let mut extra = 0;
    while !lion.hit_from(340.0, 10.0, 24) {
        assert!(lion.blinking(), "the blink is the same window");
        lion.step(&StepInput::default(), &terrain, 2240.0);
        extra += 1;
        assert!(extra < 200, "the window is the reaction's rows, not longer");
    }
    let held = (steps + extra) as f32 * PHYS_DT;
    let grace = Tunables::default().hit_grace_ticks;
    let window = 24.max(grace) as f32 * PHYS_DT;
    assert!(
        (held - window).abs() < 2.0 * PHYS_DT,
        "it holds the reaction's 24 ticks with the grace floor under \
         it ({window:.3}s): {held:.3}s"
    );
    assert!(
        grace > 24,
        "the floor is what runs here: the 24 ticks this scenario's \
         reaction asks for are shorter than the grace ({grace} steps)"
    );
    assert_eq!(lion.energy(), 80.0, "and out of it the next bite lands");
}

/// The level's `kilof` row is one chip of 0.1 s and `A_KILOF`'s rows
/// loop: a climb is MANY pulls at the rock, so the sound is asked once
/// per pass of those rows. Playing it at the press and nowhere else made
/// a six-pull climb sound like one tap. And it is asked at the pass's
/// BLOW — `chop_ticks` in, where the state's `m` word commands the
/// lift and its art is fully extended into the rock — not at the pass
/// opening: the ear heard the chip before the picture hit the wall
/// (2026-11-30).
#[test]
fn every_pull_at_the_rock_is_heard() {
    let ground =
        Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        // The authored figure for ZARIA.01 is 96 of 120 — the ninth row
        // of the ten its loop keeps — but this fixture is the generic
        // zone, so any offset must be honored the same way.
        chop_ticks: 18,
    };
    let still = StepInput::default();
    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.start_chisel(), "the cut begins");
    let mut at: Vec<i64> = Vec::new();
    for tick in 0..400_i64 {
        lion.step(&still, &ground, 2240.0);
        if lion.just_chopped() {
            at.push(tick);
        }
        if !lion.chiselling() {
            break;
        }
    }
    assert!(at.len() >= 5, "this climb is {} pulls at the rock", at.len());
    // Not the press: the press arms nothing. The first chip is the
    // first pass's blow, 18 ticks into it, and every pass after it
    // asks at the same place in itself — exact, not approximate,
    // because the arming is one piece of arithmetic per pass.
    assert_eq!(at[0], zone.chop_ticks, "asked at the blow of the first pull");
    let gaps: Vec<i64> = at.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(gaps.iter().all(|gap| *gap == zone.pass_ticks), "one sound per pass of its rows, at its blow: {gaps:?}");
}

#[test]
fn the_pickaxe_climb_goes_on_while_the_rhino_takes_its_bite() {
    // The reference build measured the original doing exactly this:
    // "damage 10 -> lion energy 90" mid-climb, the climb unbroken.
    // `[A_KILOF]` is the one lion state that writes no `A_DOSTAL`
    // exit, and this engine reads that as the climb not stopping.
    let ground =
        Terrain::from_polylines(&[vec![pt(1755, 626), pt(1814, 619)], vec![pt(1838, 371), pt(1925, 347)]], 700.0);
    let zone = ChiselZone {
        left: 1760.0,
        top: 590.0,
        right: 1832.0,
        bottom: 620.0,
        end_line: 380.0,
        step: (9.0, -40.0),
        pass_ticks: 45,
        chop_ticks: 0,
    };
    let still = StepInput::default();
    let mut lion = Lion::new(1790.0, 620.0, Tunables::default());
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.start_chisel(), "the cut begins");
    for _ in 0..10 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    let (started_foot_line, energy_before) = (lion.foot_line, lion.energy());
    assert!(lion.chiselling() && started_foot_line < 620.0, "and he is up the rock");
    assert!(lion.hit_from(1790.0, 10.0, 24), "the rhino's bite lands");
    assert_eq!(lion.energy(), energy_before - 10.0, "the number moves as the original's line says");
    assert!(lion.chiselling() && !lion.hurting(), "the climb does not stop");
    // …and there is NO blink at the rock: his climb pose is the only
    // thing on screen and the player asked for that pose and nothing
    // over it (the user, 2026-12-01: "in case of using kilof on wall
    // blink should dissapeard"). What the bite leaves him instead is
    // the invisible half — the immunity, for the whole of the
    // animation that hid the reaction ("for whole animation
    // character should have i-frame(be immortal)").
    let left = lion.chisel_ticks;
    assert!(left > 24, "this test needs a climb outlasting the reaction: {left} ticks left");
    let mut rows = 0;
    while lion.chiselling() && rows < left + 3 * zone.pass_ticks {
        assert!(!lion.blinking(), "row {rows} of the climb, and blinking");
        assert!(lion.in_hit_window(), "row {rows}: the climb is the i-frame window");
        assert!(!lion.hit_from(1790.0, 10.0, 24), "row {rows}: and no second bite reaches him up the rock");
        rows += 1;
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(
        rows > left + zone.pass_ticks,
        "the window held past the pass it was armed in: {rows} of {} rows",
        left + 3 * zone.pass_ticks
    );
    assert!(lion.chiselling(), "and the climb outlasted the reaction it was paid for");
    for _ in 0..6 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(!lion.blinking(), "no blink at the rock, at all");
    for _ in 0..20 {
        lion.set_chisel(Some(zone));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.foot_line < started_foot_line, "still climbing: y={} was {}", lion.foot_line, started_foot_line);
}

/// The same answer in the water. A bite there can only ever come
/// from what lives there — the level's fish — and `A_WPAD` runs
/// `F=0,0 G=0,0` with its rows under `lock`: no other state may
/// take the body while it does. So the energy is paid and the
/// plunge goes on, exactly as mid-climb.
#[test]
fn a_bite_in_the_water_is_paid_for_and_never_cuts_the_plunge() {
    let ground = Terrain::from_polylines(&[vec![pt(736, 694), pt(984, 686)]], 700.0);
    let mut pool = Water::from_rect([988, 645, 1340, 750], 300, 5);
    pool.exit_pos = Some((1020.0, 692.0));
    let still = StepInput::default();
    let mut lion = Lion::new(1090.0, 620.0, Tunables::default());
    for _ in 0..40 {
        lion.set_water(Some(pool));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.diving(), "the pool takes him: A_WPAD is running");
    let before = lion.energy();
    assert!(lion.hit_from(1090.0, 20.0, 24), "the fish's authored 20 lands");
    assert_eq!(lion.energy(), before - 20.0, "and it is paid for");
    assert!(!lion.hurting(), "the water keeps the body: no throw-back");
    // Under water the window IS still shown: the dive pose is his own
    // art and carries no other signal that a bite landed, so the
    // blink spans the rest of the plunge (`hit_from`,
    // `holds_body_ticks`) — the answer the player asked for at the
    // rock and the boulder, where the tool pose says the act itself,
    // is the opposite one (no blink), and a ladder or a rope keeps
    // the ordinary one.
    let left = lion.dive_ticks.max(lion.exit_ticks);
    assert!(left > 24, "the plunge outlasts the reaction: {left} rows left");
    for row in 0..left {
        assert!(lion.blinking(), "row {row} of the {left} under water, and not blinking");
        lion.set_water(Some(pool));
        lion.step(&still, &ground, 2240.0);
    }
    assert!(lion.diving() || lion.diving_out(), "the plunge is not cut short by the bite");
}

/// The stick's gesture at a boulder answers a blow the way the
/// pickaxe's climb at the rock does — the work goes on, the pose is
/// shown without a blink over it, and the rest of the gesture is the
/// i-frame window (the user, 2026-12-01: "same behaviour like with
/// kilof should be with stick"). `[A_KAMIEN]` does name an
/// `A_DOSTAL` exit at its first row; the player's eye over the two
/// tools outranks that record here.
#[test]
fn the_stick_gesture_at_a_boulder_answers_a_blow_like_the_pickaxe() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&still, &ground, 2000.0);
    }
    let gesture = 100;
    assert!(lion.start_pry(gesture), "the stick is in the stone");
    let energy0 = lion.energy();
    assert!(lion.hit_from(340.0, 10.0, 24), "the blow lands");
    assert_eq!(lion.energy(), energy0 - 10.0, "and is paid for");
    for row in 0..lion.pry_ticks {
        assert!(lion.prying(), "row {row}: the work on the boulder goes on");
        assert!(!lion.blinking(), "row {row} of the work, and blinking");
        assert!(lion.in_hit_window(), "row {row}: the gesture is the i-frame window");
        assert!(!lion.hit_from(340.0, 10.0, 24), "row {row}: no second blow reaches him at the stone");
        lion.step(&still, &ground, 2000.0);
    }
    // Out of the gesture he answers a blow as anywhere else — the
    // window went with the gesture it was measured on, so a few more
    // ticks and the next one lands.
    assert!(!lion.prying(), "the gesture ended at its own length");
    assert!(!lion.blinking(), "and no blink was seen at the stone");
    for _ in 0..6 {
        lion.step(&still, &ground, 2000.0);
    }
    assert!(!lion.in_hit_window(), "and the window ended with the gesture");
    assert!(lion.hit_from(340.0, 10.0, 24), "the next one lands");
    assert_eq!(lion.action(), Action::Hit, "the reaction, as on open ground");
    assert!(lion.blinking(), "and its blink");
}

/// A tool held out at NOTHING is not an act on anything, so it buys
/// no i-frames and its pose does not hide the hit reaction: the blow
/// is answered as on open ground, with the reaction and its blink,
/// and the window is the reaction's rows and no longer (the user,
/// 2026-12-01: "this behavious should only touch case when item is
/// used in proper places, using it in air not giving effect of
/// immortality nor cancel blinking").
#[test]
fn a_tool_held_out_at_nothing_is_hit_like_anything_else() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(1000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(300.0, 599.0, Tunables::default());
    for _ in 0..4 {
        lion.step(&still, &ground, 2000.0);
    }
    // The pose is held by the key — `A_KILOF_PR(1)=!K_FIRE` is its
    // first way out, so the caller's held key is what keeps it up.
    let hold = StepInput { use_held: true, ..StepInput::default() };
    assert!(lion.start_wind(ItemKind::Pickaxe, 0), "the pickaxe out at nothing");
    for _ in 0..10 {
        lion.step(&hold, &ground, 2000.0);
    }
    assert!(lion.wind_tool().is_some(), "the pose is still running");
    let energy0 = lion.energy();
    assert!(lion.hit_from(340.0, 10.0, 24), "the blow lands");
    assert_eq!(lion.energy(), energy0 - 10.0);
    assert_eq!(lion.action(), Action::Hit, "and his answer is the reaction");
    assert!(lion.blinking(), "the blink, as anywhere else");
    let mut steps = 0;
    while !lion.hit_from(340.0, 10.0, 24) {
        lion.step(&hold, &ground, 2000.0);
        steps += 1;
        assert!(steps < 200, "the window is the reaction's rows with the grace floor");
    }
    // The gesture's own length (40 ticks here) is not the window: the
    // second blow lands at the reaction's rows floored at the grace,
    // which is neither the pose's 40 steps nor the pose running out.
    let grace = Tunables::default().hit_grace_ticks;
    assert!(
        (steps as i64 - grace).abs() <= 2,
        "the tool at nothing bought him nothing beyond what any other \
         blow gives: {steps} ticks, the grace is {grace}"
    );
    assert_ne!(steps as i64, 40, "the pose's own length is not a window");
    assert!(lion.wind_tool().is_none(), "and a blow ends the tool held out");
}

#[test]
fn a_balloon_fills_him_to_full_and_never_past_it() {
    // The reference build's shipped pickup path (PR-536): at full
    // energy the balloon is skipped outright, and the +32 it gives
    // stops at the full 100.
    let mut lion = Lion::new(300.0, 600.0, Tunables::default());
    assert!(!lion.heal(32.0), "full already: the pickup does not happen");
    assert!(lion.hit_from(340.0, 60.0, 24));
    assert_eq!(lion.energy(), 40.0);
    assert!(lion.heal(32.0));
    assert_eq!(lion.energy(), 72.0);
    assert!(lion.heal(32.0));
    assert_eq!(lion.energy(), ENERGY_AT_START, "and never past the full");
    assert!(!lion.heal(32.0), "full again: skipped again");
}

/// The level's ending: `A_ODLOT` runs the platformer out. Every row
/// of it is under `lock` with `G=0,0` and `T=30,30`, so while the
/// animal carries him off nothing of his own is answered — no walk,
/// no jump, no swing, no falling — and the only way out is the
/// length of those rows. `2,300,RDIR` turns the pair right.
#[test]
fn the_departure_runs_the_platformer_out() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let still = StepInput::default();
    let left = StepInput { dir: -1, push: -1, ..still };
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    for _ in 0..30 {
        lion.step(&left, &ground, 2000.0);
    }
    assert!(lion.grounded() && lion.speed_across < 0.0, "walking when the animal takes him");

    // The level's last animal raises this one; no key of his does.
    assert!(lion.start_departure(93));
    assert_eq!(lion.action(), Action::Departure);
    assert!(matches!(lion.facing, Facing::Right), "`2,300,RDIR`: the pair turns right");

    // Held down through every row: the body is being carried.
    let carried = StepInput { dir: 1, push: 1, jump_pressed: true, jump_held: true, ..still };
    let taken = (lion.centre, lion.foot_line);
    for _ in 0..92 {
        lion.step(&carried, &ground, 2000.0);
        assert_eq!((lion.centre, lion.foot_line), taken, "no key and no weight runs here");
        assert_eq!(lion.action(), Action::Departure);
    }
    assert!(!lion.start_fight(&fight_spec(vec![(6, 12)])), "no swing either");
    lion.step(&carried, &ground, 2000.0);
    assert!(lion.departed(), "the state's own length is the only way out");

    // What is left after it: the last picture, held. The shipped
    // script ends at `A_DEAD`, and this engine has no end-of-level
    // to hand him to, so nothing is asked of him any more.
    for _ in 0..600 {
        lion.step(&carried, &ground, 2000.0);
    }
    assert_eq!((lion.centre, lion.foot_line), taken, "the two of them, gone");
    assert_eq!(lion.action(), Action::Departure);
    assert!(!lion.start_departure(93), "and it is not asked twice");
}

/// What a life costs, as the user asked to see it (2026-11-30):
/// "Air is escaping from the lion side like from a balloon". That
/// is the authored `A_DEAD`: its rows run, the platformer answers
/// none of them, and the state's own length — the caller's count
/// up to `AC_TIME` — is the only way out, with a key (the record's
/// `|K_ANY`) cutting it short.
#[test]
fn a_lost_life_deflates_him_before_the_next_one_runs() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    let run = StepInput { dir: 1, push: 1, jump_held: true, ..still };
    for _ in 0..30 {
        lion.step(&run, &ground, 2000.0);
    }
    assert!(lion.grounded() && lion.speed_across > 0.0, "running when the life is spent");

    lion.start_deflating(60);
    assert!(lion.deflating());
    assert_eq!(lion.action(), Action::Death, "the picture is the deflation");
    let flat = (lion.centre, lion.foot_line);
    for _ in 0..59 {
        lion.step(&run, &ground, 2000.0);
        assert_eq!((lion.centre, lion.foot_line), flat, "no key and no weight runs here");
        assert_eq!(lion.action(), Action::Death);
    }
    lion.step(&run, &ground, 2000.0);
    assert!(!lion.deflating(), "the state's own length is one way out");

    // And the next life runs again.
    for _ in 0..10 {
        lion.step(&run, &ground, 2000.0);
    }
    assert_ne!((lion.centre, lion.foot_line), flat, "he is asked to move again");
    assert_ne!(lion.action(), Action::Death);
}

/// `A_DEAD(33)=|K_ANY`: the state names any key as its way out.
#[test]
fn a_key_skips_the_deflation() {
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(2000, 600)]], 700.0);
    let still = StepInput::default();
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    lion.start_deflating(600);
    assert!(lion.deflating());
    lion.skip_deflation();
    assert!(!lion.deflating(), "the key is the record's own exit");
    lion.step(&still, &ground, 2000.0);
    assert_ne!(lion.action(), Action::Death, "and the next life answers right away");
}

/// THE PLACE THE LIFE LAW SENT HIM TO OWES HIM ITS VIEW (the user,
/// 2026-12-11: "after death lion can respawn not in baloon, it happens
/// when die in erupting vulcano segment after boss fight, backing to
/// checkpoint in place where was boss fight cousing respawn without
/// baloon"). `respawn` is the engine putting him at the mark the level's
/// own crown turned at; whether the picture stands at that mark is the
/// view's law, and the ask is said here and spent there (`lib`'s camera
/// block, `FollowCam::his_pictures_west_face`). Said once per lost life,
/// spent once, and asked again by the next one.
#[test]
fn the_place_the_life_law_puts_him_owes_him_its_view() {
    let mut lion = Lion::new(400.0, 599.0, Tunables::default());
    assert!(!lion.view_is_owed(), "a body the engine never moved owes nothing");
    lion.respawn(1_450.0, 300.0);
    assert!(lion.view_is_owed(), "the mark the engine chose is where the view stands");
    lion.the_view_is_paid();
    assert!(!lion.view_is_owed(), "asked once, never twice");
    lion.respawn(1_450.0, 300.0);
    assert!(lion.view_is_owed(), "and every lost life asks again");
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

#[test]
fn zero_energy_is_the_spent_life_and_the_next_one_starts_full() {
    let mut lion = Lion::new(300.0, 600.0, Tunables::default());
    assert!(lion.hit_from(340.0, LION_CONTACT_DAMAGE * 3.0, 24));
    assert!(lion.out_of_energy(), "past the full 100 is out");
    lion.restore_energy();
    assert_eq!(lion.energy(), ENERGY_AT_START, "a new life starts as the level began");
    assert!(!lion.out_of_energy());
}

#[test]
fn his_ground_states_raise_themselves_on_a_press_and_his_air_ones_do_not() {
    // `chain_on_press` is read, not decided: the transition lines
    // are baked verbatim, and the flag is just the question
    // "does this state's own header raise THIS state from row `x`
    // on `K_FIRE`". All four ground states write that line
    // (`A_FIGHT(x)=K_FIRE`, `A_FIGHT_DOWN(x)=K_FIRE`,
    // `A_FG_PACKA(x)=K_FIRE`, `A_FG_PACKA_DN(x)=K_FIRE`); the two
    // air poses write no self-raiser at all and end at row 9 into
    // the jump (`A_JUMP(9)=AC_BREAK_NEXT`), so their attacks end
    // at themselves.
    let manifest = zaria();
    let kit = load_fight(&manifest.animations).expect("the level's lion writes fight states");
    for (kind, variant) in [
        (ItemKind::Machete, FightVariant::Ground),
        (ItemKind::Machete, FightVariant::Down),
        (ItemKind::Packa, FightVariant::Ground),
        (ItemKind::Packa, FightVariant::Down),
    ] {
        let spec = kit.spec(kind, variant).expect("the pose the level writes");
        assert!(spec.chain_on_press, "{kind:?} {variant:?} raises itself on a press in its own header");
        // Whether a HELD key asks as well is NOT in the record — all
        // four write the same line — so this half is the player's
        // rule about the two weapons, stated as one (`FightSpec::
        // chain_on_hold`): the packa runs while the key is down, the
        // machete wants a press per blow.
        assert_eq!(
            spec.chain_on_hold,
            matches!(kind, ItemKind::Packa),
            "{kind:?} {variant:?}: holding the key chains the packa only"
        );
    }
    for (kind, variant) in [(ItemKind::Machete, FightVariant::Up), (ItemKind::Packa, FightVariant::Up)] {
        let spec = kit.spec(kind, variant).expect("the pose the level writes");
        assert!(!spec.chain_on_press, "{variant:?} names no self-raiser — its rows end at themselves");
    }
}
/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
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

/// THE RIDE'S ANSWER TO ITS KEYS, MEASURED FROM ITS RECORDS (2026-12-07).
/// The numbers are the ride states' own: `[A_UP_WUL]` and `[A_DOWN_WUL]`
/// write `F=1000` under `T=11,90` and `[A_FLY_WUL]` `T=90,90`, while the
/// state a driven ride is left at when nothing is held — `[A_RIGHT_WUL]`,
/// the level's own drive — writes `T=90,1`. So a held key gathers to 90 px
/// per second in 0.09 s and a released one is clamped to 1: the balloon
/// stops almost dead and drifts at a px per second, with no gravity to bring
/// it back. Nothing here is an invented drag, and the whole stage-one
/// flight plan (the accept recipe `ran-01-sky`, and the note in
/// docs/engine-conventions.md) is built on these four numbers.
///
/// ASKED WITH THE BOOST AT 0 (2026-12-08, the twenty-seventh word: "should
/// be possible to faster move up and down"). What that word added is a
/// named property on top of a key the PLAYER holds — `ride_vertical_boost_-
/// px` — and these are the records' numbers underneath it, cited at
/// `Lion::ride_fly` and pinned with the property at its shipped value by
/// `a_held_up_or_down_key_rises_above_the_cap_of_the_state_it_re_runs`.
#[test]
fn the_rides_keys_answer_with_the_records_own_thrust_and_caps() {
    let kit = ran_chain_running();
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(29000, 600)]], 29100.0);
    let props = Tunables { ride_vertical_boost_px: 0.0, ..Tunables::default() };
    let mut lion = Lion::new(40.0, 225.0, props);
    lion.open_ride_in_air(&kit, None, &[]);
    let up = StepInput { up: true, ..StepInput::default() };
    let down = StepInput { down: true, ..StepInput::default() };
    let none = StepInput::default();
    let at = |lion: &mut Lion, steps: usize, input: &StepInput| {
        for _ in 0..steps {
            lion.step(input, &ground, 29100.0);
        }
    };
    at(&mut lion, 10, &up);
    assert!(
        (lion.speed_down + 1000.0 * 10.0 / 120.0).abs() < 0.01,
        "the thrust is the record's `F=1000`: {}",
        lion.speed_down
    );
    at(&mut lion, 1, &up);
    assert_eq!(lion.speed_down, -90.0, "`T=90` is the cap and it is reached at the eleventh step");
    at(&mut lion, 19, &up);
    assert!((lion.foot_line - 206.18).abs() < 0.01, "a quarter second of a held key is 18.8 px: {}", lion.foot_line);
    at(&mut lion, 1, &none);
    assert_eq!(lion.speed_down, -1.0, "nothing held is `[A_RIGHT_WUL]`, whose own vertical cap is 1");
    let before = lion.foot_line;
    at(&mut lion, 120, &none);
    assert!((before - lion.foot_line - 1.0).abs() < 0.01, "and it holds the line it was left at, at 1 px per second");
    at(&mut lion, 11, &down);
    assert_eq!(lion.speed_down, 90.0, "the dive is the same record, downward");
    at(&mut lion, 1, &none);
    assert_eq!(lion.speed_down, 1.0, "and released, the same 1 px per second");
}

// ── The water that IS the level: the swim family ──────────────────────

/// The one clock the family is counted at — one row list of it per gait
/// cycle (`lion::GAIT_CLOCK_SECONDS`, cited there with the row times it
/// answers). Written out here so a test states the number it expects.
fn gait_clock() -> i64 {
    (crate::playback::Animator::WALK_CYCLE_SECONDS / PHYS_DT).round() as i64
}

/// A swim family of the shape ENA.03's `LEW.MOV` writes — the words
/// and the hand-offs, at short rows so a test can count them.
fn swim_state(name: &str, answers: &[(&str, &str)], rows: usize) -> StateTimeline {
    let mut base = ride_state(name, answers);
    base.sheet = "0001".into();
    base.timeline = (0..rows).map(|row| (row, 100)).collect();
    base
}

/// ENA.03's family as his states write it: the gait answers both
/// vertical keys and its releases come back to it; the art pair hands
/// `AC_BREAK_NEXT` both ways; one keyless state ends into the gait;
/// the reaction rides `AC_ENEMY_ATC`.
fn swim_family_states() -> Vec<StateTimeline> {
    vec![
        swim_state(
            "A_SWIM",
            &[
                ("A_UP", "K_UP"),
                ("A_DOWN", "K_DOWN"),
                ("A_SWIM_WB", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
                ("A_STAND", "AC_DUP"),
            ],
            2,
        ),
        swim_state(
            "A_SWIM_WB",
            &[("A_UP", "K_UP"), ("A_DOWN", "K_DOWN"), ("A_SWIM", "AC_BREAK_NEXT"), ("A_STAND", "AC_DUP")],
            2,
        ),
        swim_state("A_UP", &[("A_SWIM", "!K_UP")], 1),
        swim_state("A_DOWN", &[("A_SWIM", "!K_DOWN")], 1),
        swim_state("A_TO_SWIM", &[("A_SWIM", "AC_BREAK_NEXT")], 2),
        swim_state("A_HIT", &[("A_SWIM", "AC_BREAK_NEXT")], 2),
    ]
}

/// The read follows the family by the words its states write, whole
/// or not at all: the family reads with its reaction named; a missing
/// half of the art pair is no family; and the shape a RAN flight
/// writes — the vertical pair with its releases, no art pair — is a
/// ride, not a medium.
#[test]
fn the_swim_family_is_read_from_his_own_states_whole_or_not_at_all() {
    let medium = load_swim_medium(&swim_family_states()).expect("ENA's family is read whole");
    assert_eq!(medium.swim.state, "A_SWIM", "the gait is the state the steers return to");
    assert_eq!(medium.swim_back.state, "A_SWIM_WB", "the art pair cycles back");
    assert_eq!(medium.enter.state, "A_TO_SWIM", "the keyless state is the way in");
    assert_eq!(medium.hit.as_ref().map(|h| h.state.as_str()), Some("A_HIT"), "the reaction is the one they raise");
    // The clock is the gait's, not the rows': a fixture of 100 ms rows
    // and a bundle of 400 ms ones are DRAWED at the same rate — the law
    // and the records it answers are at `lion::GAIT_CLOCK_SECONDS`. What
    // the rows DO set is how long each of the gait's two art cycles
    // stands, because that hand-off is the records' own `AC_BREAK_NEXT`
    // edge (`lion::swim`, and the pin is
    // `lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`).
    let gait = gait_clock();
    let fixture_cycle = (200f32 / 1_000.0 / PHYS_DT).round() as i64;
    assert_eq!(
        (medium.entering_ticks, medium.cycle_ticks, medium.cycle_back_ticks),
        (gait, fixture_cycle, fixture_cycle),
        "the way in is one row list of the gait clock; the two art cycles are their own two rows of 100 ms each"
    );

    // The art pair is half the family: with the pair's way back gone,
    // no gait runs.
    let mut broken = swim_family_states();
    for state in &mut broken {
        if state.state == "A_SWIM_WB" {
            state.transitions.retain(|(_, _, word)| word != "AC_BREAK_NEXT");
        }
    }
    assert!(load_swim_medium(&broken).is_none(), "an open art pair is not a family");

    // RAN's flight: the vertical pair and its releases — but its
    // `AC_BREAK_NEXT` answers no cycle, and no keyless state ends
    // into it. That is a ride, and the ride is read from its chain.
    let flight = vec![
        swim_state("A_FLY_WUL", &[("A_UP_WUL", "K_UP"), ("A_DOWN_WUL", "K_DOWN"), ("A_START_LAD1", "K_GEN2")], 2),
        swim_state("A_UP_WUL", &[("A_FLY_WUL", "!K_UP")], 1),
        swim_state("A_DOWN_WUL", &[("A_FLY_WUL", "!K_DOWN")], 1),
    ];
    assert!(load_swim_medium(&flight).is_none(), "the flight is a ride, not a medium");
}

/// The census, as a pin: over every bundle this repository carries,
/// ENA.03 is the only lion whose states write the swim family
/// (measured 2026-12-12, at the v0.4 order).
#[test]
fn only_enas_lion_writes_a_water_that_is_the_whole_level() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_medium = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        if let Some(medium) = load_swim_medium(&manifest.animations) {
            with_medium.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
            assert_eq!(medium.swim.state, "A_SWIM", "and the gait it reads is the gait of the records");
            assert_eq!(medium.hit.as_ref().map(|h| h.state.as_str()), Some("A_HIT"), "with the reaction named");
        }
    }
    assert_eq!(with_medium, ["ena-03"], "ENA.03's states are the only medium-everywhere lion");
}

/// A family read from the shipped bundle names sheets THE BUNDLE HAS,
/// and its rows are the records' own — and the strongest authored
/// fact of the family stands in the bundle: no gravity in any state
/// of it, and a cap equal on both axes.
#[test]
fn the_states_of_the_family_name_their_own_pictures_and_the_bundle_has_them() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    assert_eq!(medium.enter.state, "A_TO_SWIM", "the way in is the state that names no key and no reaction");
    for state in [&medium.swim, &medium.swim_back, &medium.enter, &medium.up, &medium.down] {
        assert!(
            manifest.sheets.iter().any(|sheet| sheet.name == state.sheet),
            "{} draws `{}` and the bundle carries it",
            state.state,
            state.sheet
        );
    }
    for state in [&medium.swim, &medium.swim_back, &medium.enter] {
        assert_eq!(state.physics.as_ref().map(|p| p.gravity), Some([0.0, 0.0]), "{} stands no gravity", state.state);
    }
    assert_eq!(
        medium.swim.physics.as_ref().map(|p| p.cap),
        Some([10.0, 10.0]),
        "the record's cap is equal on both axes — the shape the gait keeps"
    );
}

/// A body with no floor in a level that is all water IS the gait: no
/// gravity owns it, and it stays where the water found it until a key
/// asks. This is the medium law against the platformer's air — the
/// same body on a level without the family falls.
#[test]
fn the_medium_owns_a_body_with_no_floor_and_holds_it_still() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "unsupported in the medium: the gait, not the air pose");
    let (before_x, before_y) = (lion.centre, lion.foot_line);
    for _ in 0..120 {
        lion.step(&still, &water, 4000.0);
    }
    assert_eq!((lion.centre, lion.foot_line), (before_x, before_y), "no gravity in any state of the family");

    // The same body without the family is the platformer's.
    let mut plain = Lion::new(300.0, 300.0, Tunables::default());
    for _ in 0..120 {
        plain.step(&still, &water, 4000.0);
    }
    assert!(plain.foot_line > 300.0, "and a level that is not water falls through it");
}

/// The gait is 8-way and caps each axis on its own — the record's
/// `cap (10,10)` shape, magnitudes the engine's own — and a released
/// key returns to the gait, never to a stop: the water coasts him
/// down, which is what `!K_UP →A_SWIM` asks for.
#[test]
fn the_gait_steers_all_four_ways_caps_each_axis_and_glides_on_release() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&up, &water, 4000.0);
    }
    assert!(matches!(lion.action(), Action::SwimUp), "the held up key runs `[A_UP]`");
    assert_eq!(lion.speed_down, -lion.props.swim_speed, "the axis is capped at the engine's number");
    let risen = 300.0 - lion.foot_line;
    assert!(risen > 10.0, "and he rose: {risen:.1} px");

    // Up AND right: both axes, each to its own cap — a diagonal is a
    // diagonal.
    let up_right = StepInput { dir: 1, push: 1, up: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&up_right, &water, 4000.0);
    }
    assert_eq!(lion.speed_across, lion.props.swim_speed);
    assert_eq!(lion.speed_down, -lion.props.swim_speed);
    assert!(
        matches!(lion.facing, Facing::Right),
        "the direction key turns him directly — `A_TURN` cited and overridden"
    );

    // Let go: `[A_UP(1)]=!K_UP →A_SWIM`. The gait runs again and the
    // water glides him down to rest — over about a third of a second,
    // not one tick, and never by a push the other way.
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "the release is the way back to the gait");
    let still_gliding_up = lion.speed_down < 0.0;
    for _ in 0..120 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(still_gliding_up, "the glide keeps carrying him the way he was going");
    assert_eq!((lion.speed_across, lion.speed_down), (0.0, 0.0), "and brings him to rest in the water");
}

/// The level's own faces stop the swimmer at their faces exactly as
/// they stop the walk — one wall law, asked of the same band — and
/// the `sufity=` line roofs the water the way it roofs the ride.
#[test]
fn the_swimmer_is_stopped_by_the_levels_own_faces_and_its_own_roof() {
    use crate::terrain::Wall;
    let mut water = Terrain::from_polylines(&[], 574.0);
    water.add_walls(&[Wall { face: 1000.0, top: 0.0, bottom: 574.0 }]);
    let mut lion = Lion::new(900.0, 300.0, Tunables::default());
    let mut medium = load_swim_medium(&swim_family_states()).expect("the family is read whole");
    medium.roofs = vec![(0.0, 4000.0, 100.0)];
    lion.set_swim_medium(medium);

    let right = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..400 {
        lion.step(&right, &water, 4000.0);
    }
    assert!((lion.centre - (1000.0 - BODY_HALF)).abs() < 0.01, "flush at the face, not through it: {}", lion.centre);
    assert_eq!(lion.speed_across, 0.0, "and at rest against it");

    let up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..400 {
        lion.step(&up, &water, 4000.0);
    }
    assert!(matches!(lion.action(), Action::SwimUp), "held against the roof he stays in the steer the key holds");
    assert!(
        (lion.foot_line - (100.0 + BODY_TOP)).abs() < 0.01,
        "his top stands at the line the level wrote: {}",
        lion.foot_line
    );
}

/// Feet on an authored bottom end the gait standing — the family's own
/// `A_SWIM=AC_DUP →A_STAND` — and the press that leaves that floor is
/// `[A_IDLE(1)]=|K_JUMP,K_UP →A_TO_SWIM`, whose rows run at the gait's
/// clock and end into the gait: one row list of the push-off, no more.
#[test]
fn a_bottom_stands_him_and_the_press_off_it_runs_the_way_in() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));

    // Down to the floor: he lands and stands, and the ground laws are
    // his again.
    let down = StepInput { down: true, ..StepInput::default() };
    let still = StepInput::default();
    for _ in 0..400 {
        lion.step(&down, &floor, 4000.0);
    }
    // Let go of the key, so the pose asked of him on the bottom is
    // the stand itself.
    for _ in 0..60 {
        lion.step(&still, &floor, 4000.0);
    }
    assert!(lion.grounded(), "his feet found the bottom");
    assert_eq!(lion.foot_line, 500.0);
    assert!(matches!(lion.action(), Action::Idle), "standing is the stand, not a swim pose — `AC_DUP →A_STAND`");

    // The press off the floor: `[A_TO_SWIM]`, one row list of the gait
    // clock and no longer, and the body already belongs to the gait
    // under the art (the cited reading at `Swimming::Entering`).
    let up = StepInput { up: true, ..StepInput::default() };
    for tick in 0..gait_clock() - 1 {
        lion.step(&up, &floor, 4000.0);
        assert!(matches!(lion.action(), Action::ToSwim), "the push-off pose holds across its own row {tick}");
    }
    assert!(lion.foot_line < 500.0, "and the body moved while its rows ran: {}", lion.foot_line);
    lion.step(&up, &floor, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "one cycle of the push-off, and the stroke owns the picture");
    lion.step(&up, &floor, 4000.0);
    assert!(matches!(lion.action(), Action::SwimUp), "and the held key runs the steer");
}

/// The two gait states hand `AC_BREAK_NEXT` to each other forever, and
/// the edge they hand over at is the one their own records write: the end
/// of that state's rows (`A_SWIM(12)=AC_BREAK_NEXT →A_SWIM_WB`, twelve
/// rows of 400 ms on ENA's sheet, `rows::row_clock_ticks` = 576 ticks).
/// CITED, NOT DROPPED, and this is NOT the gait clock of 2026-12-13
/// reversed: the ART of both cycles still plays at that one clock —
/// `lion::tests::the_family_draws_every_state_at_the_gaits_clock` pins
/// the tempo of every state of the family, and it does not move. What
/// moves is the length of a cycle, and a cycle's length answers no key:
/// the two records are one locomotion state's alternate paddling art —
/// `K_FWD` self-lines, `AC_BREAK_NEXT` both ways, equal `F`/`T`/`G`
/// pairs — and a hand-off between two art cycles of the SAME state that
/// stops nothing cannot be the "press answered by a wait" that clock
/// refused. Measured at the shipped bundle and the code on 2026-12-14,
/// at the owner's word about this very cycle (his list, item 10): at one
/// row list per gait clock the pair swapped every 60 ticks — twice a
/// second, the level stroke flickering into the bubble-trail cycle and
/// back. Nothing about the body moves with it: one body law, two art
/// cycles, and the pairs the two records write are equal, asserted below.
#[test]
fn his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write() {
    let water = Terrain::from_polylines(&[], 574.0);
    let medium = load_swim_medium(&swim_family_states()).expect("the family is read whole");
    let (cycle, cycle_back) = (medium.cycle_ticks, medium.cycle_back_ticks);
    let rows_at_their_face_value = |ms: i64| (ms as f32 / 1_000.0 / PHYS_DT).round() as i64;
    assert_eq!(
        (cycle, cycle_back),
        (rows_at_their_face_value(200), rows_at_their_face_value(200)),
        "the fixture's own two rows of 100 ms each: the hand-off is the state's rows, at their face value"
    );
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let still = StepInput::default();
    for tick in 0..cycle - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(matches!(lion.action(), Action::Swim), "the gait's own cycle, through its row {tick}");
    }
    lion.step(&still, &water, 4000.0);
    assert!(
        matches!(lion.action(), Action::SwimTurnBack),
        "`A_SWIM(12)=AC_BREAK_NEXT →A_SWIM_WB`, at the end of the first cycle's rows"
    );
    for tick in 0..cycle_back - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(matches!(lion.action(), Action::SwimTurnBack), "the second cycle, through its row {tick}");
    }
    lion.step(&still, &water, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "and `A_SWIM_WB=AC_BREAK_NEXT` hands the gait back");

    // AT THE SHIPPED BUNDLE, the same law at the records' own numbers,
    // and the body proven outside it: the two cycles' physics pairs are
    // equal as the records write them, and the cell the world meets is
    // the gait's on both sides of the hand-off.
    let manifest = ena_manifest();
    let shipped = load_swim_medium(&manifest.animations).expect("ENA.03's family is read from the shipped bundle");
    assert_eq!(
        (shipped.cycle_ticks, shipped.cycle_back_ticks),
        (rows::row_clock_ticks(&shipped.swim), rows::row_clock_ticks(&shipped.swim_back)),
        "576 ticks and 576 ticks: twelve rows of 400 ms each, the level's own edge"
    );
    assert_eq!(
        shipped.swim.physics, shipped.swim_back.physics,
        "the two records write the same `F`/`T`/`G` pair, which is what makes them one state's two cycles — and why a hand-off between them moves no body"
    );
    let mut in_his_water = Lion::new(2000.0, 300.0, Tunables::default());
    in_his_water.set_swim_medium(shipped);
    for _ in 0..400 {
        in_his_water.step(&still, &water, 4000.0);
    }
    assert_eq!(in_his_water.gait_body_sheet(), Some("0001"), "the body across the hand-off, whichever cycle draws");
}

/// THE DIRECTION HE TAKES IS THE ART HE DRAWS, and the level's own
/// keyed states are what say it: the owner's list of 2026-12-14, item 10
/// — *"here is animation of swimming down"*, his picture
/// `assets_cooked/ena-03/sheets/1001.png`. Read the records before
/// drawing (the order's ask), and this is what they say: the descend art
/// is `[A_DOWN]` on `0003`, raised by `K_DOWN` at the gait, at both of
/// its art cycles and at the up-steer, released by `!K_DOWN` back to the
/// gait at its first row — never into the other cycle. What `1001` IS,
/// settled at those same records and NOT at its look (the order's words:
/// *"is it the descend-gait, a bubble-trail variant, or a down-then-level
/// transition? … do not infer from the picture's look"*): `[A_SWIM_WB]`
/// carries a `K_FWD` self-line, `AC_BREAK_NEXT` to it from the gait and
/// straight back, the identical `F=50,40 T=10,10 G=0,0` pair, and
/// `sample=14` with `smpauto` on its first row — the level's own bubble
/// stream, `bombel1.wav`. So it is the gait's alternate cycle with a
/// bubble trail, and NO direction key and no velocity of the body asks
/// it: the two bodies here are the proof, a held `down` key through the
/// whole hand-off of the pair and a held `up` key after it.
#[test]
fn a_direction_key_draws_the_state_it_names_and_holds_his_other_cycle_off_the_picture() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let (cycle, cycle_back) = (medium.cycle_ticks, medium.cycle_back_ticks);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait draws its own state").0.state,
        "A_SWIM",
        "no direction asked: the gait's own cycle"
    );

    // HELD DOWN, through every tick of the pair's hand-off: the picture
    // is the state that key names, at the sheet the state itself spells.
    let down = StepInput { down: true, ..StepInput::default() };
    let through_both_cycles = cycle + cycle_back + 40;
    for tick in 0..through_both_cycles {
        lion.step(&down, &water, 4000.0);
        let drawn = lion.swim_playback().expect("the steer the key holds draws");
        assert_eq!(
            drawn.0.state, "A_DOWN",
            "every tick of the held key, at tick {tick}: `A_SWIM(12)=K_DOWN →A_DOWN` is written at every row of the gait and of both of its cycles"
        );
        assert_eq!(
            drawn.0.sheet, "0003",
            "the swim-down art the owner pointed at is the keyed steer's, and this is the state that names it"
        );
        assert_eq!(lion.running_sheet(), Some("0003"), "and the two halves of the picture answer the same ask");
        assert_eq!(
            lion.gait_body_sheet(),
            None,
            "the steer is met as the frames it draws — the gait's cell belongs to its own cycles, this state's box to this state"
        );
    }

    // THE RELEASE, which is the only way out the records write: the
    // gait at its FIRST row, never the cycle the hand-off would lead to.
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait answers the release").0.state,
        "A_SWIM",
        "`A_DOWN(1)=!K_DOWN →A_SWIM`, at the first row of the level's own list"
    );

    // HELD UP, the same law with the other record: `[A_UP]` on `0002`,
    // raised by `K_UP` and released by `!K_UP`.
    let up = StepInput { up: true, ..StepInput::default() };
    for tick in 0..through_both_cycles {
        lion.step(&up, &water, 4000.0);
        let drawn = lion.swim_playback().expect("the steer the key holds draws");
        assert_eq!(drawn.0.state, "A_UP", "every tick of the held key, at tick {tick}");
        assert_eq!(drawn.0.sheet, "0002", "and the sheet is the one that state spells");
        assert_eq!(lion.running_sheet(), Some("0002"), "the two halves agree again");
    }
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait answers the release").0.state,
        "A_SWIM",
        "`A_UP(1)=!K_UP →A_SWIM`"
    );
}

/// THE CYCLE THAT DRAWS THE BUBBLES ASKS THE SOUND ITS OWN ROW NAMES:
/// the same record read for the picture, read for its sound. `[A_SWIM_WB
/// sample=14]` writes `1,400,smpauto` on its first row — row 14 of this
/// level's own list, `bombel1.wav`, 2.4 s of a bubble stream — and
/// `[A_SWIM]` names nothing. This is the class of ask every animal state
/// here already answers (`rows::the_sample_this_row_asks`, and the lion's
/// own `[A_FIGHT] sample=0` at `lion::fire`), and the order of 2026-12-14
/// asked whether a state that IS asked asks its `sound=` row: in this
/// family it does, at the row the record writes it at, on the clock the
/// art runs at, and ONLY while that cycle's art is what stands — the same
/// state that names the bubbles is the one that draws them, and a wound,
/// a spin, a chain or a tool pose over the gait draws a different state's
/// art and asks a different state's sounds.
#[test]
fn his_bubble_cycle_asks_the_sound_his_own_row_names() {
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("ENA.03's family is read from the shipped bundle");
    assert_eq!(medium.cycle_asks[0], None, "the level's `[A_SWIM]` writes no `sample=` and asks nothing");
    assert_eq!(
        medium.cycle_asks[1],
        Some((14, 0)),
        "`sample=14` with `smpauto` on the first row: row 14 of this level's list, asked on the first tick of that cycle"
    );
    assert_eq!(
        manifest.sounds.iter().find(|row| row.index == 14).map(|row| row.name.as_str()),
        Some("bombel1.wav"),
        "the row that number means, at the shipped bundle"
    );

    // THE ASK IN THE RUNNING GAIT: once per cycle of the pair, at the
    // hand-off — and the gait's first cycle, which names nothing, asks
    // nothing. The forward key is held so the idle chain stays out of it:
    // the chain's own entry edge is the gait's `AC_TIME`, the same 4.8 s.
    let water = Terrain::from_polylines(&[], 574.0);
    let (cycle, cycle_back) = (medium.cycle_ticks, medium.cycle_back_ticks);
    let mut lion = Lion::new(1000.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let swimming_on = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let mut hand_offs = Vec::new();
    let mut asked = Vec::new();
    for tick in 0..2 * (cycle + cycle_back) {
        let before = lion.action();
        lion.step(&swimming_on, &water, 4000.0);
        if !matches!(before, Action::SwimTurnBack) && matches!(lion.action(), Action::SwimTurnBack) {
            hand_offs.push(tick);
        }
        if let Some(sample) = lion.take_row_sound_ask() {
            asked.push((tick, sample));
        }
    }
    assert!(hand_offs.len() >= 2, "the pair ran through at least two of its cycles: {hand_offs:?}");
    assert_eq!(
        asked.iter().map(|(_, sample)| *sample).collect::<Vec<_>>(),
        vec![14; hand_offs.len()],
        "row 14 of this level's list, once per cycle of the pair and never in the cycle that names nothing"
    );
    assert_eq!(
        asked.iter().map(|(tick, _)| *tick).collect::<Vec<_>>(),
        hand_offs,
        "asked on the very tick the bubble cycle takes the picture — the first row of its own list, the edge the record writes"
    );

    // A LATER ROW IS ASKED AT THAT ROW, at the clock the family's art
    // runs at — the same row→tick conversion `lion::fire`'s shot rows
    // use. The fixture's cycle is two rows, so its second row is half a
    // cycle in.
    let mut later_rows = swim_family_states();
    for state in &mut later_rows {
        if state.state == "A_SWIM_WB" {
            state.sound = Some((9, vec![1]));
        }
    }
    let asked_later = load_swim_medium(&later_rows).expect("the same family, its bubbles named at its second row");
    let fixture_cycle = (200f32 / 1_000.0 / PHYS_DT).round() as i64;
    assert_eq!(
        asked_later.cycle_asks[1],
        Some((9, fixture_cycle / 2)),
        "row 1 of the fixture's two rows of 100 ms: half a cycle in, along the length its own rows state"
    );
    assert_eq!(asked_later.cycle_asks[0], None, "and the cycle that names nothing still asks nothing");
}

/// The medium is locomotion and not a cost: nothing in it spends his
/// energy. (The `DRECT` dive-cost law — TEN once per plunge — stays
/// where the records put it, at pools that author one; ENA authors no
/// `DRECT` and the medium must not pull that law in — see
/// docs/engine-conventions.md, §The water that IS the level.)
#[test]
fn being_in_the_medium_costs_him_nothing() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let steer = StepInput { dir: 1, push: 1, down: true, ..StepInput::default() };
    for _ in 0..600 {
        lion.step(&steer, &water, 4000.0);
    }
    assert_eq!(lion.health_at_stake().0, lion.props.energy_at_start, "five seconds of water spent nothing");
}

/// What the picture draws for each state of the family, read from the
/// shipped bundle: every state of it — the gait, its art pair, the two
/// steers — at the one gait clock, the walk's tuned cycle; and the
/// sheet named by the state that runs.
#[test]
fn the_family_draws_every_state_at_the_gaits_clock() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let mut medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    medium.roofs = manifest
        .ceilings
        .iter()
        .map(|roof| (roof.left as f32, roof.left.saturating_add(roof.width) as f32, roof.top as f32))
        .collect();
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);

    let water = Terrain::from_polylines(&[], 574.0);
    let gait = Tempo::Cycle(crate::playback::Animator::WALK_CYCLE_SECONDS);
    let still = StepInput::default();
    let down = StepInput { down: true, ..StepInput::default() };
    lion.step(&still, &water, 4000.0);
    let (tl, tempo) = lion.swim_playback().expect("the gait draws its own state");
    assert_eq!(tl.state, "A_SWIM");
    assert_eq!(tempo, gait, "his stroke is a gait, and a gait runs at the tuned cycle, as his walk does");
    let up = StepInput { up: true, ..StepInput::default() };
    lion.step(&up, &water, 4000.0);
    let (tl, tempo) = lion.swim_playback().expect("the steer draws its own state");
    assert_eq!(tl.state, "A_UP");
    assert_eq!(tempo, gait, "and the steer, which already ran at it");
    assert_eq!(lion.running_sheet(), Some("0002"), "and the sheet is the one the state itself names");

    // The way in, at the same clock: its own picture, divided over its
    // own rows, ending when the state ends.
    let mut stood = Lion::new(300.0, 500.0, Tunables::default());
    stood.set_swim_medium(lion.swim_medium.clone().expect("the medium stays installed"));
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    for _ in 0..40 {
        stood.step(&down, &floor, 4000.0);
    }
    stood.step(&up, &floor, 4000.0);
    let (tl, tempo) = stood.swim_playback().expect("the way in draws its own state");
    assert_eq!(tl.state, "A_TO_SWIM", "the push-off is the state the records name");
    assert_eq!(tempo, gait, "at the gait's clock, the same division its state is counted at");

    // The level's own roof, read with the family: ENA.03 writes one
    // `sufity=` span and it stands at y=20.
    assert_eq!(lion.swim_medium.as_ref().map(|m| m.roofs.len()), Some(1), "the water is roofed by the record");
}

/// THE GROUND POSES A LEVEL DRAWS NO ART OF ITS OWN are answered by his
/// ground picture — the stand, and behind it the frame he stands on. This is
/// the reach `Action::Air` already took; it was not taken for the rest of
/// them, and ENA.03 is the level that shows the hole: its lion states spell
/// their sheets by number and write no stand, no look-up and no crouch, so
/// both reaches of `present::lion_sheet`'s name table came up empty and the
/// pose drew NOTHING. Measured at that level's seabed before this — a lion
/// standing there, which is what the down key that sinks him leaves him in,
/// was invisible; and with no picture `present::lion_body` answered None, so
/// every `combat` ask bailed out and the fauna of the level that IS water
/// passed through him.
///
/// Where the reach stops: the gait and the ride keep their own sheets (asked
/// before this, and pinned by `the_family_draws_every_state_at_the_gaits_clock`),
/// a blow taken answers the reaction this level's own states name — the record
/// the load hands to the family at `AC_ENEMY_ATC` — and a level that writes
/// the `seq=` words never reaches here at all
/// (`present::tests::every_lion_state_names_a_sheet_the_cook_actually_writes`
/// holds that of ZARIA's).
#[test]
fn the_poses_at_the_bottom_of_a_water_level_answer_his_ground_picture() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
    assert_eq!(
        playback::find_timeline(&manifest.animations, "A_DRAP", "idle"),
        None,
        "no stand of its own: the level's ground poses have no name to ask"
    );
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    let reaction = medium.hit.clone().expect("and the reaction the family raises with it");
    assert_eq!(
        (reaction.state.as_str(), reaction.sheet.as_str()),
        ("A_HIT", "0016a"),
        "the reaction as this level spells it"
    );

    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    lion.set_swim_medium(medium);
    // The way a player gets there: the down key is how a body sinks in
    // this medium, and his feet finding the bottom is the family's own
    // `AC_DUP` — it stands him and hands him to the ground laws
    // (`Lion::step_swimming`).
    let sink = StepInput { down: true, ..StepInput::default() };
    for _ in 0..600 {
        lion.step(&sink, &floor, 7500.0);
    }
    assert!(lion.grounded(), "his feet are on the level's seabed: x={}, line={}", lion.centre, lion.foot_line);
    assert!(lion.swimming.is_none(), "and the gait ended there, as the record ends it");
    // Past his arrival first: the key that sank him ends on the seabed,
    // and the stand that word names plays there — `[A_STAND]`, pinned by
    // `the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names`.
    // What is asked below is the pose LEFT after those rows have run.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &floor, 7500.0);
    }
    assert_eq!(lion.stand_ticks, 0, "one pass of the arrival, and no more: it is not a loop");
    assert!(lion.stand_playback().is_none(), "asked after its rows it answers nothing");

    // The two poses a body at the bottom of THIS level can be left in.
    // Looking UP is not one of them: in this medium the up key is the
    // medium's own ask — the press that leaves the seabed
    // (`lion::swim::asked_up`, the gait-clock law of 2026-12-13) — so an
    // up key down there raises the gait, and the look-up pose belongs to
    // the levels that have no medium. The present-side pin
    // (`present::tests::a_lion_standing_at_the_bottom_of_a_water_level_-
    // draws_and_keeps_his_body`) asks it of the same level's records.
    for (asked, what) in
        [(StepInput::default(), Action::Idle), (StepInput { down: true, ..StepInput::default() }, Action::LookDown)]
    {
        for _ in 0..10 {
            lion.step(&asked, &floor, 7500.0);
        }
        assert_eq!(lion.action(), what, "the key asked at the bottom is the ground pose it asks");
        assert_eq!(lion.running_sheet(), Some(walk.sheet.as_str()), "{what:?}: his ground picture, not nothing");
    }

    // The reaction, taken on the bottom, answers the record this level's
    // family names — the sheet its rows are played from, never the walk's.
    assert!(lion.hit_from(3010.0, 30.0, 12), "a blow at the bottom is paid");
    assert_eq!(lion.action(), Action::Hit, "and the reaction owns the state while it runs");
    assert_eq!(lion.running_sheet(), Some("0016a"), "the picture asks the reaction's own record");
}

/// THE WATER GAIT THAT NAMES ITS BORED CHAIN is read with the family:
/// the owner's list of 2026-12-14 (items 5, 7, 8: *"idle lion animation
/// is not used, should works similar like walkman zaria animation"*,
/// *"add also somehow that boring animation"*, his pictures `0010`,
/// `0012`, `0020`). The record chain is ENA.03's own: `[A_SWIM]`/
/// `[A_SWIM_WB]` write `A_BORING (x)=AC_TIME` — the gait's own clock
/// running out — and `[A_BORING]` writes `K_GEN1…K_GEN4` to the four
/// stages. The entry stays the record's own edge, read as ZARIA.01's
/// sit trigger reads its standing state's clock: one pass of the state's
/// own rows at their face value. The wait BETWEEN stages is this
/// engine's, at ZARIA.01's scale (`BORED_CHAIN_GAP_SECONDS`, cited and
/// marked there), and the last stage of the chain — `0012`, the one the
/// owner's pictures named — is his word, not the record's (`LAST_BORED_STATE`).
///
/// THE SCOPE IS THE EDGE ITSELF: a level whose gait writes no such word
/// is asked nothing. RAN.01's `A_BORING` family hangs off its balloon's
/// flight state (`A_FLY_WUL`), which is the ride's machine and not the
/// gait's; ZARIA.01 and ZARIA.02 write no `A_BORING` at all — their
/// lion's idle chain is the Walkman, read elsewhere and untouched.
#[test]
fn the_water_gait_that_names_a_bored_chain_loads_it_as_the_record_writes_it() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.as_ref().expect("the gait names `AC_TIME` to a root that names its stages");
    assert_eq!(chain.root.state, "A_BORING", "the root the gait's own word names");
    assert_eq!(
        chain.stages.iter().map(|stage| stage.state.as_str()).collect::<Vec<_>>(),
        ["A_BORING1", "A_BORING2", "A_BORING3", "A_BORING4"],
        "the stages, in the order the root writes their words"
    );
    assert_eq!(
        chain.last,
        Some(2),
        "0012 — `A_BORING3` — is the stage the chain always ends on, the owner's word and not the record's"
    );
    assert_eq!(chain.entry_ticks, 576, "one pass of the gait's own rows: twelve of 400 ms, at the fixed 120 Hz step");
    assert_eq!(chain.root_ticks, 576, "one pass of the root's own rows");
    assert_eq!(
        chain.stage_ticks.as_slice(),
        &[1932, 2100, 1260, 5292],
        "each stage at its own rows' face value — 23, 25, 15 and 63 rows of 700 ms"
    );
    assert_eq!(
        chain.gap_ticks,
        (ladder::BORED_CHAIN_GAP_SECONDS / PHYS_DT).round() as i64,
        "and the wait between stages is the number the load states, not the record's"
    );

    for slug in ["ran-01", "zaria-01", "zaria-02"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked manifest (test needs it)");
        let other: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        if let Some(medium) = load_swim_medium(&other.animations) {
            assert!(medium.bored.is_none(), "{slug}: its gait names no bored chain, and it is asked none");
        }
    }
}

/// AN UNKEYED SWIM WALKS THE CHAIN the level wrote: the gait until its
/// own rows have run out, the root at its rows, a stage at its rows,
/// the root again at the engine's wait, the other stages, each drawn
/// once and no stage twice, and at the end `0012` looping its rows until
/// a key ends it — the settled shape the owner gave this list's items
/// 5, 7 and 8: the first bored stage a coin from the pool the level
/// writes except `0012`, `0012` always last.
#[test]
fn an_unkeyed_swim_walks_the_bored_chain_the_level_wrote() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.clone().expect("the chain is installed with the family");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.seed_bored_draw(Some(0));
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();

    // The gait owns the picture until its own rows have run out — the
    // record's entry edge, not an invented timer.
    for _ in 0..chain.entry_ticks - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(
            ["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait draws").0.state.as_str()),
            "nothing is asked and nothing is asked for: the gait's picture stands"
        );
    }
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait draws").0.state,
        "A_BORING",
        "the gait's own clock running out opens the chain"
    );

    // Seed the walk with that first row of the root: the tick the edge
    // fires on draws the root, and every phase below draws for exactly
    // the ticks its own rows state — the ride's wait counts them the
    // same way (`lion::ride::step_bored_wait`).
    let mut drawn: Vec<(String, i64)> = vec![("A_BORING".to_string(), 1)];
    let total = chain.root_ticks
        + chain.root_ticks
        + chain.stage_ticks.iter().sum::<i64>()
        + chain.gap_ticks * chain.stages.len() as i64
        + chain.stage_ticks[chain.last.unwrap()] * 2;
    for _ in 0..total {
        lion.step(&still, &water, 4000.0);
        let state = lion.swim_playback().expect("the chain owns the gait's place, not his body").0.state.clone();
        match drawn.last_mut() {
            Some((last, length)) if *last == state => *length += 1,
            _ => drawn.push((state, 1)),
        }
    }

    // THE SHAPE: root, a stage, root, a stage, root, a stage, root, the
    // last stage. Every pair of stages is separated by the root running
    // the engine's wait — never one stage into the next, and never the
    // last stage before the end. Each stage runs exactly its own rows.
    let opened = drawn.iter().position(|(state, _)| state == "A_BORING").expect("the chain opened on its root");
    let shape = &drawn[opened..];
    assert_eq!(shape.len(), 8, "root, stage, root, stage, root, stage, root, last: {shape:?}");
    assert_eq!(shape[0].1, chain.root_ticks, "the root of the entry runs its own rows");
    let mut pool: Vec<&str> = ["A_BORING1", "A_BORING2", "A_BORING4"].to_vec();
    for (state, length) in shape.iter().skip(1).step_by(2).take(3) {
        let index = chain.stages.iter().position(|stage| &stage.state == state).expect("a stage the level wrote");
        assert_ne!(Some(index), chain.last, "0012 is never among the drawn pool stages");
        assert!(
            pool.iter().any(|stage| state == *stage),
            "{state} is drawn a second time: the chain draws each stage once"
        );
        pool.retain(|stage| state != *stage);
        assert_eq!(*length, chain.stage_ticks[index], "stage {state} runs its own rows once, at their face value");
    }
    assert!(pool.is_empty(), "every stage the level wrote outside the last one was drawn");
    for root in shape.iter().skip(2).step_by(2).take(3) {
        assert_eq!(root.0, "A_BORING", "the root stands between two stages");
        assert_eq!(
            root.1, chain.gap_ticks,
            "and holds the picture for the engine's wait, longer than the entry's own clock"
        );
    }
    let (last_state, last_length) = shape.last().expect("the chain was walked");
    assert_eq!(last_state, "A_BORING3", "and the chain ends on 0012, the stage the owner's word makes the last one");
    assert!(
        *last_length > chain.stage_ticks[chain.last.unwrap()],
        "the last stage loops its own rows until a key ends it: {} ticks is past its one pass of {}",
        last_length,
        chain.stage_ticks[chain.last.unwrap()]
    );
}

/// THE FIRST STAGE IS A COIN, NOT A FIXED ROTATION: the pool is drawn
/// from the run's seeded stream, as the flock's passes and the boxes'
/// effects are — the same `--seed` replays the same chain, and the
/// first stage moves between seeds. `0012` is never among the pool's
/// draws: the settled shape puts it last.
#[test]
fn the_stage_a_bored_chain_opens_with_is_a_coin_and_never_the_last_one() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.clone().expect("the chain is installed with the family");
    let first_stage = |seed: u64| -> String {
        let mut lion = Lion::new(300.0, 300.0, Tunables::default());
        lion.seed_bored_draw(Some(seed));
        lion.set_swim_medium(medium.clone());
        let water = Terrain::from_polylines(&[], 574.0);
        let still = StepInput::default();
        for _ in 0..chain.entry_ticks + chain.root_ticks {
            lion.step(&still, &water, 4000.0);
        }
        lion.step(&still, &water, 4000.0);
        lion.swim_playback().expect("the root's rows end and a stage draws").0.state.clone()
    };
    let mut firsts: Vec<String> = Vec::new();
    for seed in 0..12 {
        let first = first_stage(seed);
        assert!(
            ["A_BORING1", "A_BORING2", "A_BORING4"].contains(&first.as_str()),
            "the coin draws from the pool the level writes, never 0012 first: {first}"
        );
        if !firsts.contains(&first) {
            firsts.push(first);
        }
    }
    assert_eq!(
        firsts.len(),
        3,
        "across the first twelve seeds every stage of the pool opens a chain at least once: {firsts:?}"
    );
    assert_eq!(first_stage(7), first_stage(7), "and the same `--seed` replays the same chain");
}

/// THE CHAIN IS HIS PICTURE AND NOTHING ELSE: every key ends it on the
/// tick it is asked — the record writes `K_FWD`/`K_DOWN`/`K_UP`/
/// `K_FIRE` words and an `AC_BREAK_NEXT` back to the gait at these very
/// states, and the owner's settled word makes that any key at all, which
/// is this engine's standing law for an animation state (it never blocks
/// movement, tools, jump, steering or the body). A held key is no idle:
/// the gait's own clock only counts while the gait runs and nothing is
/// asked. A blow taken ends it: the reaction's picture outranks the
/// chain's, as its record's `AC_ENEMY_ATC` words say.
#[test]
fn every_key_ends_a_bored_chain_on_the_tick_it_is_asked_and_his_body_never_knows_it() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.clone().expect("the chain is installed with the family");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.seed_bored_draw(Some(0));
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();

    // A held key is no idle: a minute of DOWN — the medium's own ask —
    // never opens the chain, and its clock starts only with the release.
    let sink = StepInput { down: true, ..StepInput::default() };
    for _ in 0..chain.entry_ticks * 2 {
        lion.step(&sink, &water, 4000.0);
        assert_eq!(
            lion.swim_playback().expect("the steer draws its own state").0.state,
            "A_DOWN",
            "the key owns the picture, not the chain"
        );
    }
    for _ in 0..chain.entry_ticks - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait draws").0.state.as_str()));
    }
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait draws").0.state,
        "A_BORING",
        "the clock counted from the release, not the spawn"
    );

    // Into a stage, and hold the picture's facts: the ACTION and the
    // BODY the world meets are the gait's throughout — `gait_body_sheet`
    // answers the gait's cell while the chain draws, exactly as it does
    // under a weapon pose.
    for _ in 0..chain.root_ticks + 100 {
        lion.step(&still, &water, 4000.0);
    }
    let stage = lion.swim_playback().expect("a stage draws").0.state.clone();
    assert!(["A_BORING1", "A_BORING2", "A_BORING4"].contains(&stage.as_str()), "one pass of a stage: {stage}");
    assert!(
        matches!(lion.action(), Action::Swim | Action::SwimTurnBack),
        "the state the world asks is still the gait's"
    );
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "and the body he presents is the gait's cell, never the stage's");

    // The key ends it on its own tick, and the gait's own scan answers
    // the key from there — the same states the record's words name.
    let left = StepInput { dir: -1, push: -1, ..StepInput::default() };
    lion.step(&left, &water, 4000.0);
    assert!(lion.ladder.is_none(), "the key ends the chain on the tick it is asked");
    // The reversal asks its own spin — item 6 of that same list — and
    // the gait resumes when the spin's rows end: the spin holds the
    // picture, never the body, and never a chain.
    assert_eq!(lion.swim_playback().expect("the turn the reversal names draws").0.state, "A_TURN");
    for _ in 0..gait_clock() {
        lion.step(&left, &water, 4000.0);
    }
    assert!(
        ["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait answers the key").0.state.as_str()),
        "and the gait resumes, its own scan open to the keys the records write"
    );

    // A blow taken ends it too: the reaction outranks the chain, which
    // is what the `AC_ENEMY_ATC` words at every one of these states say.
    for _ in 0..chain.entry_ticks + chain.root_ticks + 10 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(lion.hit_from(900.0, 30.0, 12), "a body at his left pays the blow");
    lion.step(&still, &water, 4000.0);
    assert!(lion.ladder.is_none(), "the wound ends the chain: `AC_ENEMY_ATC` is the states' own word out");
}

/// THE WATER GAIT THAT NAMES ITS TURN STATE is read with the family:
/// the owner's list of 2026-12-14, item 6 — *"turning left and right
/// animation is not used, should be"*, his picture `0011`, the spin
/// drawn end to end. ENA.03 writes the edge at BOTH halves of the art
/// pair (`[A_SWIM]`/`[A_SWIM_WB]` = `K_BKWD` → `A_TURN`, eight rows of
/// 100 ms on sheet `0011`) and the state's own `AC_BREAK_NEXT` back.
/// THE SCOPE IS THE EDGE ITSELF: ZARIA's levels spell an `A_TURN` off
/// their WALK — the ground's machine, and its own — and RAN.01 spells
/// none; a gait that writes no such word is asked nothing.
#[test]
fn the_water_gait_that_names_a_turn_state_loads_it_as_the_record_writes_it() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let spin = medium.turn.as_ref().expect("both halves of the gait name `A_TURN` behind their `K_BKWD` word");
    assert_eq!(spin.state, "A_TURN", "the state the gait's own word names");
    assert_eq!(spin.sheet, "0011", "the spin drawn end to end — the owner's picture");
    assert_eq!(spin.timeline.len(), 8, "its eight rows, all of them");
    assert_eq!(
        medium.turn_ticks,
        gait_clock(),
        "it runs at the gait's own clock — one pass of its own rows there is one cycle"
    );
    assert_eq!(
        medium.turn_flip_ticks,
        medium.turn_ticks / 2,
        "and the picture's side flips at the middle of its own rows: measured at the sheet the same day, frame 0 IS the gait's pre-turn stance (IoU 0.48 with its frames) while the later rows read on the far side — the rows' own count bounds the flip at row 4 of 8"
    );

    for slug in ["ran-01", "zaria-01", "zaria-02"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked manifest (test needs it)");
        let other: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        if let Some(medium) = load_swim_medium(&other.animations) {
            assert!(medium.turn.is_none(), "{slug}: its gait names no turn state, and it is asked none");
        }
    }
}

/// THE REVERSAL PLAYS HIS TURN AND ASKS HIS BODY NOTHING: settled by
/// the owner for this list — *"it must not block"*. The spin is
/// decorative and simultaneous: his speed, position and body box are
/// the gait's to the bit (the test runs the same route twice, once on
/// a family that names the spin and once with that state removed, and
/// the two bodies agree exactly); the model's facing flips on the tick
/// the key is asked, as the steering's law has always run it; the
/// picture is the spin until its own rows end it — no key asked to
/// end it, and none needed to keep it.
#[test]
fn a_reversal_in_the_water_plays_his_turn_and_asks_his_body_nothing() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    assert!(medium.turn.is_some(), "the family the level writes names its spin");
    let mut with = Lion::new(300.0, 300.0, Tunables::default());
    with.set_swim_medium(medium.clone());
    let mut bare_medium = medium.clone();
    bare_medium.turn = None;
    let mut without = Lion::new(300.0, 300.0, Tunables::default());
    without.set_swim_medium(bare_medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..40 {
        with.step(&east, &water, 4000.0);
        without.step(&east, &water, 4000.0);
    }
    assert_eq!(with.facing, Facing::Right, "he was going one way");
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };
    with.step(&west, &water, 4000.0);
    without.step(&west, &water, 4000.0);
    assert_eq!(
        with.facing,
        Facing::Left,
        "the model turns on the tick the key is asked — the steering is never blocked"
    );
    assert_eq!(
        with.swim_playback().expect("the gait draws").0.state,
        "A_TURN",
        "and his picture is the spin the gait names"
    );
    assert!(
        ["A_SWIM", "A_SWIM_WB"].contains(&without.swim_playback().expect("the gait draws").0.state.as_str()),
        "a family without that state keeps the gait's picture — the scope is the record's word"
    );
    for (asked, label) in [(west, "the reversal's own tick"), (west, "and the spin's whole length")] {
        for _ in 0..100 {
            with.step(&asked, &water, 4000.0);
            without.step(&asked, &water, 4000.0);
        }
        assert_eq!(with.centre.to_bits(), without.centre.to_bits(), "{label}: the spin asked his position nothing");
        assert_eq!(with.foot_line.to_bits(), without.foot_line.to_bits(), "{label}: nor his line");
        assert_eq!(with.speed_across.to_bits(), without.speed_across.to_bits(), "{label}: nor his speed");
    }
    assert!(
        matches!(with.action(), Action::Swim | Action::SwimTurnBack),
        "and the action the world asks stayed the gait's throughout"
    );
    assert_eq!(with.gait_body_sheet(), Some("0001"), "and the body the world meets stayed the gait's cell");
    assert!(with.turn_run.is_none(), "the spin ended at its own rows — no key asked to end it");
    let state = with.swim_playback().expect("the gait draws again").0.state.clone();
    assert!(["A_SWIM", "A_SWIM_WB"].contains(&state.as_str()), "and the gait's picture stands again: {state}");
}

/// THE PICTURE FLIPS WHERE THE ROWS HAVE TURNED: the model's facing
/// lands on the tick of the key — that is the steering's law and it
/// does not move — but the sheet's art runs the spin itself: frame 0
/// is the pre-turn stance (measured against the gait's frames at the
/// shipped sheet, 2026-12-14), and the body only reads on the far
/// side from the middle of its own rows. `Lion::picture_facing` is
/// the picture's answer; `lion_mirrored` asks it and nothing else
/// does.
#[test]
fn his_turn_picture_holds_the_side_his_rows_have_not_left_yet() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    let water = Terrain::from_polylines(&[], 574.0);
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };
    lion.step(&west, &water, 4000.0);
    assert_eq!(lion.facing, Facing::Left);
    assert_eq!(
        lion.picture_facing(),
        Facing::Right,
        "the first half of the spin's own rows still draws the side he was on"
    );
    for _ in 0..medium.turn_flip_ticks - 1 {
        lion.step(&west, &water, 4000.0);
        assert_eq!(lion.picture_facing(), Facing::Right, "the rows have not reached their middle yet");
    }
    lion.step(&west, &water, 4000.0);
    assert_eq!(
        lion.picture_facing(),
        Facing::Left,
        "row 4 of 8 is the far side — the rows' own count said where, not a taste"
    );
    for _ in 0..medium.turn_ticks - medium.turn_flip_ticks - 1 {
        lion.step(&west, &water, 4000.0);
        assert_eq!(lion.swim_playback().expect("the spin draws to its last row").0.state, "A_TURN");
    }
    lion.step(&west, &water, 4000.0);
    assert!(lion.turn_run.is_none(), "its own rows end it");
    assert_eq!(lion.picture_facing(), lion.facing, "and the picture and the model are one side again");
}

/// ONE SPIN PER REVERSAL, AND WHAT OUTRANKS HIS PICTURE ENDS IT: a
/// held key asks no second spin; a fresh reversal mid-spin is a fresh
/// ask and restarts it; a wound, a steer that leaves the gait, and a
/// tool pose — the states the records themselves raise off these very
/// rows (`AC_ENEMY_ATC`, `K_DOWN`, `K_FIRE,K_F1`) — end it, and the
/// picture's side lands with the model the tick it ends.
#[test]
fn his_turn_is_asked_once_per_reversal_and_ends_at_what_outranks_his_picture() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    let water = Terrain::from_polylines(&[], 574.0);
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    lion.step(&west, &water, 4000.0);
    assert_eq!(lion.swim_playback().expect("the spin draws").0.state, "A_TURN");
    // A held key is no second ask: past the first spin's rows the
    // gait's picture stands, however long the same key is held.
    for _ in 0..medium.turn_ticks + 40 {
        lion.step(&west, &water, 4000.0);
    }
    assert!(lion.turn_run.is_none(), "one spin per reversal — a held key asks no second one");
    assert!(["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait draws").0.state.as_str()));
    // A fresh reversal IS a fresh ask: the spin restarts, its picture
    // and its side with it.
    lion.step(&east, &water, 4000.0);
    assert_eq!(lion.swim_playback().expect("the spin draws again").0.state, "A_TURN");
    assert_eq!(lion.picture_facing(), Facing::Left, "the new spin holds the side its rows have not left");
    for _ in 0..10 {
        lion.step(&east, &water, 4000.0);
    }
    // The states the records raise off these rows outrank the picture.
    for (asked, act) in [(StepInput { down: true, ..StepInput::default() }, "the medium's own ask DOWN")] {
        let mut lion = {
            let mut again = Lion::new(300.0, 300.0, Tunables::default());
            again.set_swim_medium(medium.clone());
            for _ in 0..40 {
                again.step(&east, &water, 4000.0);
            }
            again.step(&west, &water, 4000.0);
            again
        };
        assert_eq!(lion.turn_run, Some(0), "{act}: the spin runs");
        lion.step(&asked, &water, 4000.0);
        assert!(lion.turn_run.is_none(), "{act}: what the records raise off these rows outranks the spin");
        assert_eq!(
            lion.picture_facing(),
            lion.facing,
            "{act}: and the picture's side lands with the model the tick it ends"
        );
    }
    // A wound ends it: the reaction's rows outrank the spin, as the
    // `AC_ENEMY_ATC` word at the state itself says.
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    lion.step(&west, &water, 4000.0);
    assert!(lion.hit_from(900.0, 30.0, 12), "a body at his left pays the blow");
    lion.step(&west, &water, 4000.0);
    assert!(lion.turn_run.is_none(), "the wound ends the spin: `AC_ENEMY_ATC` is the state's own word out");
    // And the tool asked of the gait — the pose the records raise on
    // `K_FIRE,K_F1` — is a picture of its own and takes the ask.
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    let family = load_fire_family(
        &ena_manifest().animations,
        Some(&medium.swim),
        None,
        &ena_manifest().sheets,
        &Default::default(),
    )
    .expect("ENA's poses read whole");
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    lion.step(&west, &water, 4000.0);
    assert_eq!(lion.turn_run, Some(0), "the spin runs");
    let tool = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    lion.step(&tool, &water, 4000.0);
    assert!(lion.firing.is_some(), "the pose the gait names draws");
    assert!(lion.turn_run.is_none(), "and the spin yields to it — one picture at a time");
    assert_eq!(lion.picture_facing(), lion.facing, "the pose's art mirrors with the model's side, not the spin's");
}

/// A BLOW TAKEN IN THE WATER DRAWS THE REACTION HIS FAMILY NAMES: the
/// owner's list of 2026-12-14, item 9 — *"should be added animation of
/// getting hit, getting hit mehanism should works like in zaria"*, his
/// picture `0016a`. The record was read long ago — `[A_HIT]`, seventeen
/// rows, the `AC_ENEMY_ATC` word at the gait, its art pair and both
/// steers — and only the DRAWING refused it: `Lion::running_sheet`'s
/// `Action::Hit` arm said *"a blow taken in the water keeps the gait's
/// picture"*, and this is that sentence changed. While the reaction
/// runs, his picture IS the reaction's record, at the family's one
/// clock; the body stays the gait's every tick — its cell, its laws,
/// the throw the mechanism pays — and the window the mechanism arms
/// ends the picture, as it always ended the mechanism.
#[test]
fn a_blow_taken_in_the_water_draws_the_reaction_his_family_names() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    assert_eq!(medium.hit.as_ref().expect("the family names its reaction by its word").state, "A_HIT");
    assert_eq!(medium.hit.as_ref().expect("same").sheet, "0016a", "the owner's picture");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();
    for _ in 0..20 {
        lion.step(&still, &water, 4000.0);
    }
    let before = lion.centre;
    assert!(lion.hit_from(900.0, 30.0, 24), "a body at his right pays the blow");
    lion.step(&still, &water, 4000.0);
    assert_eq!(lion.action(), Action::Hit, "the reaction owns the state the mechanism already arms");
    assert_eq!(lion.running_sheet(), Some("0016a"), "and his picture IS the reaction his family names");
    assert_eq!(lion.swim_playback().expect("the family still answers the picture").0.state, "A_HIT");
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "while the body the world meets stays the gait's cell");
    for _ in 0..20 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(
        lion.centre < before,
        "the throw the mechanism pays is the water's own laws moving him — the picture asked nothing of the body"
    );
    assert_eq!(lion.running_sheet(), Some("0016a"), "the reaction draws while its window runs");
    for _ in 0..40 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(!lion.hurting(), "the window the mechanism arms — no redesign of it — ends the reaction");
    let state = lion.swim_playback().expect("the gait answers again").0.state.clone();
    assert!(["A_SWIM", "A_SWIM_WB"].contains(&state.as_str()), "and the gait's picture stands again: {state}");
}

/// THE MECHANISM IS NOT THE THING TO REDESIGN — and this pins it, at
/// the work order's asking: *"getting hit mehanism should works like in
/// zaria"*. The controls already answer it: ZARIA.01's accepted
/// `opening-cat` records `the sep hits the lion for 10 at (300,518):
/// energy 90` and ENA.03's own accepted anchors record
/// `the perlopl hits the lion for 5 …: energy 95`, `90`, `85` at the
/// same spaced window and `the rblok hits the lion for 30 …: energy
/// 70` — the same `Lion::hit_from`, one cost ledger, one grace window,
/// one throw. Pinned here at the model, side by side: the same blow
/// taken in the water and on the ground pays the same energy, throws
/// back the same impulse, and spends the same immunity.
#[test]
fn a_blow_in_the_water_costs_graces_and_throws_exactly_as_one_on_the_ground() {
    let ground = flat_terrain();
    let mut on_ground = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut on_ground, &ground);
    let mut in_water = Lion::new(300.0, 300.0, Tunables::default());
    in_water.set_swim_medium(
        load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle"),
    );
    let water = Terrain::from_polylines(&[], 574.0);
    for _ in 0..10 {
        in_water.step(&StepInput::default(), &water, 4000.0);
    }

    for (lion, label) in [(&mut on_ground, "on the ground"), (&mut in_water, "in the water")] {
        let from = lion.centre - 60.0;
        assert!(lion.hit_from(from, 30.0, 12), "{label}: the blow is paid");
        assert_eq!(lion.energy, 70.0, "{label}: the cost is the record's stated damage, off one ledger");
        assert!(!lion.hit_from(from, 30.0, 12), "{label}: the window the first blow arms admits no second one");
    }
    assert_eq!(
        on_ground.speed_across.to_bits(),
        in_water.speed_across.to_bits(),
        "the throw back is one impulse, not a medium's"
    );
    assert_eq!(on_ground.speed_down.to_bits(), in_water.speed_down.to_bits(), "and it lifts the same way from either");
    for _ in 0..400 {
        on_ground.step(&StepInput::default(), &ground, 4000.0);
        in_water.step(&StepInput::default(), &water, 4000.0);
    }
    for (lion, label) in [(&mut on_ground, "on the ground"), (&mut in_water, "in the water")] {
        let from = lion.centre - 60.0;
        assert!(
            lion.hit_from(from, 30.0, 12),
            "{label}: past the window a blow is paid again — the same window, both media"
        );
        assert_eq!(lion.energy, 40.0, "{label}: and the same ledger pays it");
    }
}

/// THE ARRIVAL AT A WATER LEVEL'S BOTTOM IS A STATE ITS OWN RECORDS DRAW:
/// `A_SWIM(1)=AC_DUP →A_STAND`, and ENA spells that state on `0004` —
/// eleven rows of art that begins folded and ends upright, measured at the
/// sheet: its cells go 94×38 → 58×59 px, a body coming out of the gait
/// into a stand. The owner named it what it is (2026-12-14: *"i dont see
/// animation of 'landing' at the bottom"*); before this the hand-off stood
/// him with no performance, because nothing read the word.
///
/// WHAT IT IS NOT is a hold on the body. `AC_DUP` ends the gait and the
/// state it names carries `gravity: (0,50)` on every row, so his feet are
/// the ground's from that tick and the walk, the looks and the press that
/// leaves the bottom are answered on the next one: the switch between this
/// level's bottom and its water stays fluent (the owner, 2026-12-13).
/// CITED, NOT DROPPED: those rows are 300–800 ms each, 4.3 s at face
/// value — one clock runs this family, and `GAIT_CLOCK_SECONDS` carries
/// that law and the reasons for it.
#[test]
fn the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    let stand = medium.stand.clone().expect("the stand the family's own hand-off word names");
    assert_eq!(
        (stand.state.as_str(), stand.sheet.as_str()),
        ("A_STAND", "0004"),
        "the landing as this level spells it"
    );
    assert_eq!(stand.timeline.len(), 11, "eleven rows — a performance, not a cycle");
    let one_pass = (playback::Animator::WALK_CYCLE_SECONDS / PHYS_DT).round() as i64;
    assert_eq!(medium.stand_ticks, one_pass, "one row list of it per landing, at the family's clock");

    // The way a player gets there: the down key is how a body sinks in
    // this medium, and his feet finding the bottom is the family's own
    // `AC_DUP` (`Lion::step_swimming`).
    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    lion.set_swim_medium(medium);
    // Down to the seabed, and STOPPED at the tick his feet get there:
    // the performance this pin is about lasts one pass of its rows.
    let mut sinking = 0;
    while !lion.grounded() && sinking < 900 {
        lion.step(&StepInput { down: true, ..StepInput::default() }, &floor, 7500.0);
        sinking += 1;
    }
    assert!(lion.grounded(), "his feet are on the level's seabed: x={}, line={}", lion.centre, lion.foot_line);
    assert!(lion.swimming.is_none(), "the gait ended there, as the record ends it");

    // BOTH HALVES ASK THE SAME RECORD while its rows run: the rows at the
    // family's one clock, the picture at that record's own sheet.
    let (playing, tempo) = lion.stand_playback().expect("and it is playing: his feet just got there");
    assert_eq!(
        (playing.state.as_str(), playing.sheet.as_str()),
        ("A_STAND", "0004"),
        "the rows asked are that record's"
    );
    assert_eq!(tempo, Tempo::Cycle(playback::Animator::WALK_CYCLE_SECONDS), "at the family's one clock");
    assert_eq!(lion.running_sheet(), Some("0004"), "the picture asks the same record, never his ground fallback");
    // The pose the engine runs in that state's place. On the tick the
    // medium hands him over it is his plain ground stance — the water lets
    // go of the key's intent with the gait — and holding that same key on
    // asks the crouch a tick later. Both are answered from this record
    // while its rows run, which is why `present::lion_playback` asks it in
    // the three ground poses and not in one.
    assert_eq!(lion.action(), Action::Idle, "the stance the engine runs in that state's place");
    let still_down = StepInput { down: true, ..StepInput::default() };
    for _ in 0..3 {
        lion.step(&still_down, &floor, 7500.0);
    }
    assert_eq!(lion.action(), Action::LookDown, "and the key he is holding is the crouch");
    assert_eq!(lion.running_sheet(), Some("0004"), "still his stand, not the crouch art this level never drew");

    // AND THE REACH STOPS AT ANY STATE WITH ITS OWN ART: the walk outranks
    // the arrival on the tick the key asks it, with the stand still
    // running, and the performance runs out on its own rows either way.
    let walk_off = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..5 {
        lion.step(&walk_off, &floor, 7500.0);
    }
    assert!(lion.stand_ticks > 0, "the stand was still running when he walked");
    assert_eq!(lion.action(), Action::Walk, "and the walk owns the state from that tick");
    assert_eq!(
        lion.running_sheet(),
        Some(walk.sheet.as_str()),
        "the walk's art — the reach stops at a state that has one"
    );
    for _ in 0..120 {
        lion.step(&StepInput::default(), &floor, 7500.0);
    }
    assert_eq!(lion.stand_ticks, 0, "one pass, and no more");
    assert!(lion.stand_playback().is_none(), "asked after its rows it answers nothing");
}

/// THE REACH NEVER ANSWERS NOTHING. A level that spells its lion's art
/// itself AND writes no swim family has no reaction this engine can ask by
/// name — `Lion::hit_sheet` answers None, because the record it reads is the
/// family's `AC_ENEMY_ATC` half — and its reaction pose is then answered its
/// ground picture, which is what it drew before that record was read at all.
/// The words are RAN.01's resolved ground pair (`uj09` for both poses, the
/// census answer this engine reads by shape); no bundle is asked, because
/// what is pinned is the ordering of the body's own reaches.
#[test]
fn a_reaction_with_no_name_this_engine_asks_is_answered_the_ground_picture() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 400), pt(4000, 400)]], 500.0);
    let mut lion = Lion::new(300.0, 400.0, Tunables::default());
    lion.set_ground_picture(Some("uj09"), Some("uj09"));
    for _ in 0..10 {
        lion.step(&StepInput::default(), &floor, 4000.0);
    }
    assert!(lion.hit_from(310.0, 30.0, 12), "a blow is paid");
    assert_eq!(lion.action(), Action::Hit, "and the reaction owns the state while it runs");
    assert_eq!(lion.running_sheet(), Some("uj09"), "no family, no reaction name: the ground picture, not nothing");
}

/// THE CLOCK, AND THE RECORD IT ANSWERS — both pinned at the shipped
/// bundle. ENA.03 writes the way in as 2 700 ms of rows and each half
/// of the stroke as 4 800 ms of them; at that face value the press off
/// his seabed held the push-off pose for 324 ticks, and the switch from
/// the bottom to the gait read as nothing happening — the owner's word
/// at his own window (2026-12-13: "when lion walking on the bottom it
/// is impossible to back to swim", and asked what he meant, "switching
/// between walking on the bottom and swimming should be fluent"). What
/// that correction reached is the WAY IN and the STAND: both are still
/// one row list of the gait clock, and the two waits his window
/// refused stay refused. What it never reached is the hand-off between
/// the gait's two art cycles: that edge answers no press and stops no
/// body, so at his list of 2026-12-14 the stroke's own 4 800 ms is the
/// length each cycle stands — pinned by
/// `his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`,
/// whose why is at `super::SwimMedium::cycle_ticks`. The record is
/// cited, not dropped either way: every row COUNT of his states still
/// runs, and its milliseconds stay on the record books here as the
/// numbers this engine answered.
#[test]
fn the_way_in_and_the_gait_run_at_the_gaits_clock() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    assert_eq!(
        (
            rows::row_clock_ticks(&medium.enter),
            rows::row_clock_ticks(&medium.swim),
            rows::row_clock_ticks(&medium.swim_back)
        ),
        (324, 576, 576),
        "the records' face value, at the row counts they write: 2.7 s of push-off, 4.8 s per half stroke"
    );
    let gait = gait_clock();
    assert_eq!(
        (medium.entering_ticks, medium.stand_ticks),
        (gait, gait),
        "what the gait counts for the way in and the stand is one row list of its own clock each — the two waits his window refused, still refused; the lengths of the two ART cycles are the records' own hand-off, and that is pinned by `lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`"
    );
    assert_eq!(
        (medium.enter.timeline.len(), medium.swim.timeline.len(), medium.swim_back.timeline.len()),
        (11, 12, 12),
        "every row of the level's own states still runs — the clock sets their rate, never their number"
    );
}

/// ONE STATE, ONE BODY. `[A_SWIM]` and `[A_SWIM_WB]` are one state's two
/// art cycles: the records give them equal `F`/`T`/`G` words and hand one
/// to the other with `AC_BREAK_NEXT`, and the engine runs them as one
/// gait whose `back` flag picks the picture only. What differs is the
/// CANVAS — ENA spells `0001` as 94x35 cells and `1001` as 94x66 — and
/// the body the world meets is the drawn frame's cell inset
/// (`present::lion_body`, the engine's own reading of "the shape box"),
/// so following the pair would make him 58 px tall for one cycle of a
/// stroke and 27 px for the next: a body growing and shrinking as he
/// paddles — 9.6 s apart at those rows' face value, and a pulse at any
/// gait's own cycle. So the gait answers its own
/// cell to the world while either cycle draws — and the picture keeps
/// both, which is what the pair is for. The way in and the two steers are
/// other states and keep their own cells. A weapon pose run UNDER the gait
/// takes no body: `Lion::running_sheet` asks the swim family before the fire
/// family, so in this engine the pose never was his box — the gait's pair
/// was, whichever half was drawing, and that is the half the accepted
/// `ena-03-ride` route met at (2660,410).
#[test]
fn the_gait_presents_one_body_in_both_of_its_art_cycles() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let sheet = |name: &str| manifest.sheets.iter().find(|s| s.name == name).expect("the sheet the level names");
    let cell = |name: &str| {
        let frame = &sheet(name).frames[0];
        (frame.width, frame.height)
    };
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    assert_eq!(cell("0001"), (94, 35), "the gait's own cell, at the sheet its state names");
    assert_eq!(cell("1001"), (94, 66), "the other art cycle's cell: 31 px taller, and it is canvas, not lion");
    use ll_format::manifest::ObjectPhysics;
    let physics = |state: &str| manifest.animations.iter().find(|a| a.state == state).and_then(|a| a.physics);
    assert_eq!(
        physics("A_SWIM"),
        Some(ObjectPhysics { accel: [50.0, 40.0], cap: [10.0, 10.0], gravity: [0.0, 0.0] }),
        "the gait's own `F`/`T`/`G`, at the record"
    );
    assert_eq!(
        physics("A_SWIM_WB"),
        physics("A_SWIM"),
        "and the other cycle writes the SAME words: one state, two pictures"
    );

    // The engine seam: the cycle that draws asks the gait's body. The
    // forward key is held through it: at the records' own edge the gait's
    // `AC_TIME` word — the idle chain's entry, one pass of its rows — is
    // the SAME tick as the pair's hand-off, and a chain that is asked
    // owns the picture (`lion::ladder`); this leg is about the pair.
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    let water = Terrain::from_polylines(&[], 574.0);
    let swimming_on = StepInput { dir: 1, push: 1, ..StepInput::default() };
    // One cycle of whatever length the records state it at: the point of
    // this pin is one cycle, not its length.
    let cycle = medium.cycle_ticks;
    lion.set_swim_medium(medium.clone());
    for _ in 0..cycle - 1 {
        lion.step(&swimming_on, &water, 4000.0);
    }
    assert!(matches!(lion.action(), Action::Swim), "the first half of the stroke draws the gait's own rows");
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "and the world meets the gait's cell");
    lion.step(&swimming_on, &water, 4000.0);
    assert!(
        matches!(lion.action(), Action::SwimTurnBack),
        "and one cycle later `AC_BREAK_NEXT` has the other cycle drawing"
    );
    assert_eq!(lion.swim_playback().expect("the pair draws its own rows").0.state, "A_SWIM_WB");
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "while the body stays the one the gait states");

    // The states that ARE other poses answer nothing here and are met as
    // the frames they draw.
    let up = StepInput { up: true, ..StepInput::default() };
    lion.step(&up, &water, 4000.0);
    assert!(matches!(lion.action(), Action::SwimUp), "the steer is its own state");
    assert_eq!(lion.gait_body_sheet(), None, "and its own cell: `A_UP` draws 96x35, and that is his body there");
    let mut stood = Lion::new(300.0, 500.0, Tunables::default());
    stood.set_swim_medium(lion.swim_medium.clone().expect("the medium stays installed"));
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let down = StepInput { down: true, ..StepInput::default() };
    for _ in 0..40 {
        stood.step(&down, &floor, 4000.0);
    }
    stood.step(&up, &floor, 4000.0);
    assert!(matches!(stood.action(), Action::ToSwim), "the way in is another state too");
    assert_eq!(stood.gait_body_sheet(), None, "and is met as the pose it draws — 58x59 of it");

    // And a weapon pose run UNDER the gait takes no body: the pose is a
    // picture over the gait, the gait owns the body every tick, and here
    // the pair would have handed the world a 31 px taller lion on the
    // tick its second half was drawing. This is the exact place the
    // accepted `ena-03-ride` route was hit at (2660,410) when the body
    // was asked from `action()` — the pose's frames, and no gait body —
    // while the gait's own counter sat on `A_SWIM_WB`.
    let family =
        load_fire_family(&manifest.animations, Some(&medium.swim), None, &manifest.sheets, &Default::default())
            .expect("ENA's poses read whole");
    let mut armed = Lion::new(1000.0, 500.0, Tunables::default());
    armed.set_swim_medium(medium);
    armed.set_fire_family(family);
    // The frame those poses name — said as the caller says it.
    armed.tell_of_his_tool(Some(ItemKind::Machete));
    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    armed.step(&press, &water, 4000.0);
    assert!(
        matches!(armed.action(), Action::FireFwd | Action::FireUp | Action::FireDown),
        "the tool key asked of the gait runs one of the water poses"
    );
    assert_eq!(
        armed.gait_body_sheet(),
        Some("0001"),
        "and the body stays the gait's own cell — never the pair's taller half"
    );
    for _ in 0..cycle {
        armed.step(&press, &water, 4000.0);
    }
    assert_eq!(armed.gait_body_sheet(), Some("0001"), "one cycle later, with the pair's second half drawing, the same");
}

/// THE SWITCH ITSELF, both ways, at the shape of ENA.03's seabed: the
/// press off the floor has him in the stroke within one cycle of the
/// gait clock, the stroke is running while he rises, and coming down to
/// the bottom and off it again a second time is answered on the tick it
/// is asked — no latch at the floor, no pose past the push.
#[test]
fn the_switch_between_the_bottom_and_the_gait_is_fluent() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let mut lion = Lion::new(2000.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let up = StepInput { up: true, ..StepInput::default() };
    let down = StepInput { down: true, ..StepInput::default() };
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let gait = gait_clock();

    // Stood and walked along the bottom, exactly as a player gets there.
    for _ in 0..40 {
        lion.step(&down, &floor, 4000.0);
    }
    for _ in 0..40 {
        lion.step(&walk, &floor, 4000.0);
    }
    assert!(lion.grounded(), "he is walking on the bottom");

    for cycle in 0..3 {
        let stood = lion.foot_line;
        // The first tick of the press already moves him.
        lion.step(&up, &floor, 4000.0);
        assert!(matches!(lion.action(), Action::ToSwim), "cycle {cycle}: the press off the floor is the way in");
        assert!(lion.speed_down < 0.0, "cycle {cycle}: and it is a push, not a pose: {}", lion.speed_down);
        // The stroke takes over at the end of one cycle and no later.
        for tick in 1..gait - 1 {
            lion.step(&up, &floor, 4000.0);
            assert!(
                matches!(lion.action(), Action::ToSwim),
                "cycle {cycle}: the push-off holds across its own row {tick}"
            );
        }
        lion.step(&up, &floor, 4000.0);
        assert!(
            !matches!(lion.action(), Action::ToSwim),
            "cycle {cycle}: one cycle of push-off, and the gait owns the picture"
        );
        for _ in 0..120 {
            lion.step(&up, &floor, 4000.0);
        }
        assert!(
            lion.foot_line < stood - 100.0,
            "cycle {cycle}: two seconds of the key is water, not a wait: {}",
            lion.foot_line
        );
        // Down onto the bottom, and off it again: the hand-off is asked
        // and answered at once, twice over.
        for _ in 0..400 {
            lion.step(&down, &floor, 4000.0);
        }
        assert!(lion.grounded(), "cycle {cycle}: his feet found the bottom and the ground law has him");
        for _ in 0..20 {
            lion.step(&walk, &floor, 4000.0);
        }
    }
}

/// THE KEY THAT RAISES THE GAIT DRIVES IT: the way in is spelled
/// `|K_JUMP,K_UP` — either key — so holding the jump key off a bottom
/// climbs him, and after the push-off ends the held key keeps running
/// the steer. CITED, NOT DROPPED: the records name `K_UP` alone on the
/// gait and its steers, and `K_JUMP` on no water state but the way in
/// (`lion::asked_up`).
#[test]
fn the_key_that_raises_the_gait_drives_it() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let mut lion = Lion::new(2000.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let down = StepInput { down: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&down, &floor, 4000.0);
    }
    let stood = lion.foot_line;
    let pressed = StepInput { jump_pressed: true, jump_held: true, ..StepInput::default() };
    let held = StepInput { jump_held: true, ..StepInput::default() };
    lion.step(&pressed, &floor, 4000.0);
    assert!(matches!(lion.action(), Action::ToSwim), "the jump key off a bottom is the way in the record spells");
    assert!(lion.speed_down < 0.0, "and it drives him up from that very tick: {}", lion.speed_down);
    for _ in 0..40 {
        lion.step(&held, &floor, 4000.0);
    }
    assert!(lion.foot_line < stood - 15.0, "and the key that raised it moves him: {}", lion.foot_line);
    for _ in 0..80 {
        lion.step(&held, &floor, 4000.0);
    }
    assert!(
        matches!(lion.action(), Action::SwimUp),
        "and it keeps running the steer when the push-off ends: {:?}",
        lion.action()
    );
}

// ── The weapon poses a level's lion states write ──────────────────────

/// A fire pose of the shape ENA.03's `LEW.MOV` writes — the words,
/// the hand-offs and the state-header sound row — at short rows so a
/// test can count them.
fn fire_state(name: &str, answers: &[(&str, &str)], rows: usize) -> StateTimeline {
    let mut state = swim_state(name, answers, rows);
    state.sound = Some((3, vec![0])); // ENA spells `sample=3 smpauto 0` on every pose
    state
}

/// ENA.03's five poses as his states write them, beside the family
/// they hang on: the water trio self-looping on the tool key and
/// cross-asking the vertical keys, each handing `AC_BREAK_NEXT` to
/// the gait; the walk pair raised by — and handing back to — the
/// walk and the idle, with no self-line of their own.
fn fire_family_states() -> Vec<StateTimeline> {
    let mut states = swim_family_states();
    states.extend([
        fire_state(
            "A_FIRE_FWD",
            &[
                ("A_FIRE_FWD", "K_FIRE,K_F1"),
                ("A_FIRE_UP", "K_FIRE,K_UP,K_F1"),
                ("A_FIRE_DN", "K_FIRE,K_DOWN,K_F1"),
                ("A_SWIM", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
            ],
            2,
        ),
        fire_state(
            "A_FIRE_UP",
            &[
                ("A_FIRE_UP", "K_FIRE,K_UP,K_F1"),
                ("A_FIRE_FWD", "K_FIRE,K_F1"),
                ("A_FIRE_DN", "K_FIRE,K_DOWN,K_F1"),
                ("A_SWIM", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
            ],
            2,
        ),
        fire_state(
            "A_FIRE_DN",
            &[
                ("A_FIRE_DN", "K_FIRE,K_DOWN,K_F1"),
                ("A_FIRE_FWD", "K_FIRE,K_F1"),
                ("A_FIRE_UP", "K_FIRE,K_UP,K_F1"),
                ("A_SWIM", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
            ],
            2,
        ),
        fire_state("A_FIRE_WALK1", &[("A_WALK", "AC_BREAK_NEXT"), ("A_HIT", "AC_ENEMY_ATC")], 4),
        fire_state("A_FIRE_WALK2", &[("A_IDLE", "AC_BREAK_NEXT"), ("A_HIT", "AC_ENEMY_ATC")], 4),
        // The raisers ENA spells: each raises its pose on exactly the
        // tool-key words.
        swim_state("A_WALK", &[("A_FIRE_WALK1", "K_FIRE,K_F1"), ("A_IDLE", "AC_BREAK_NEXT")], 2),
        swim_state("A_IDLE", &[("A_FIRE_WALK2", "K_FIRE,K_F1"), ("A_WALK", "AC_BREAK_NEXT")], 2),
    ]);
    states
}

/// The family is read by the ROLE its poses play — the tool-key raise
/// and the hand-back to the raiser — whole halves or not at all: the
/// trio names itself by its self-lines, the pair by mutual
/// sentences, and the ask is the states' own sound row. A pose that
/// does not hand back is no pose.
#[test]
fn the_weapon_poses_are_read_from_his_own_states_whole_or_not_at_all() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let walk = states.iter().find(|state| state.state == "A_WALK");
    let family = load_fire_family(&states, Some(&medium.swim), walk, &[], &Default::default())
        .expect("ENA's poses are read from his states");
    for (pose, named) in [
        (&family.fwd, "A_FIRE_FWD"),
        (&family.up, "A_FIRE_UP"),
        (&family.dn, "A_FIRE_DN"),
        (&family.walk, "A_FIRE_WALK1"),
        (&family.stand, "A_FIRE_WALK2"),
    ] {
        assert_eq!(
            pose.as_ref().map(|state| state.state.as_str()),
            Some(named),
            "the trio names itself by its self-line and the pair by its raiser"
        );
    }
    // Two 100 ms rows are twenty-four ticks of the art clock, four are
    // forty-eight — the pose and its picture end together, like every
    // pure-art state here.
    assert_eq!(family.cycle_ticks, [24, 24, 24, 48, 48]);
    assert_eq!(family.sound_sample, Some(3), "the shot's sound is the state header's `sample=` word");
    assert!(
        family.shot_ticks.iter().any(|ticks| !ticks.is_empty())
            && family.shot_ticks.iter().flatten().all(|tick| *tick == 0),
        "every pose asks its shot at its FIRST row — the `smpauto 0` beside the sample word"
    );

    // Half the family by half the records: with no gait anchored, the
    // water trio is read by nobody; with no hand-backs, a tool-key
    // state is just a state.
    let no_gait =
        load_fire_family(&states, None, walk, &[], &Default::default()).expect("the ground pair stands on its own");
    assert!(no_gait.fwd.is_none() && no_gait.up.is_none() && no_gait.dn.is_none(), "no gait, no water half");
    assert!(no_gait.walk.is_some() && no_gait.stand.is_some(), "the pair is told by its raisers, not by the medium");
    let mut no_handback = states.clone();
    for state in &mut no_handback {
        if state.state.starts_with("A_FIRE") {
            state.transitions.retain(|(_, _, word)| word != "AC_BREAK_NEXT");
        }
    }
    assert!(
        load_fire_family(&no_handback, Some(&medium.swim), walk, &[], &Default::default()).is_none(),
        "a tool-key state that hands nothing back is no weapon pose"
    );
    // The measured boundary (LONA.05's `[A_RZUT_S]`): raise on the
    // exact tool-key words, hand-back to the raiser, and NO ask row
    // — the throw it winds up is `[A_RZUT]`'s, an ask its own law
    // already runs. Strip every pose's sound row and no family
    // stands: the ask of the shot is part of the role.
    let mut no_ask = states.clone();
    for state in &mut no_ask {
        state.sound = None;
    }
    assert!(
        load_fire_family(&no_ask, Some(&medium.swim), walk, &[], &Default::default()).is_none(),
        "a wind-up that asks no shot is not a weapon pose — `A_RZUT_S` cited"
    );
}

/// The census, as a pin: over every bundle this repository carries,
/// ENA.03 is the only lion whose states write weapon poses — and the
/// family it reads is the states the census names (measured 2026-12-12,
/// at the v0.4 order, beside the medium pin above).
#[test]
fn only_enas_lion_writes_weapon_poses_on_the_tool_key() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_poses = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        let medium = load_swim_medium(&manifest.animations);
        let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
        if let Some(family) = load_fire_family(
            &manifest.animations,
            medium.as_ref().map(|m| &m.swim),
            walk,
            &manifest.sheets,
            &Default::default(),
        ) {
            with_poses.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
            for (pose, named) in [
                (&family.fwd, "A_FIRE_FWD"),
                (&family.up, "A_FIRE_UP"),
                (&family.dn, "A_FIRE_DN"),
                (&family.walk, "A_FIRE_WALK1"),
                (&family.stand, "A_FIRE_WALK2"),
            ] {
                assert_eq!(
                    pose.as_ref().map(|state| state.state.as_str()),
                    Some(named),
                    "the role-read family is the states the census names"
                );
            }
            assert_eq!(family.sound_sample, Some(3), "and their ask is `harpun.wav` — the level's sounds index 3");
            // THE SLOT IS IN THE SENTENCE: every one of these pose lines
            // also names a belt frame (`K_FIRE,K_F1` on all twenty of
            // ENA's rows, measured 2026-12-14), and the frame it names
            // is the first. That is the ask `fire::FireFamily::slots`
            // carries to `step_firing`, where the second slot's key is
            // refused the weapon — the level's reins, and their thing is
            // the mount (`the_mount_answers_the_reins_at_the_mark…`).
            assert_eq!(family.slots, [Some(0); 5], "the weapon is the first frame's gesture in this level");
            for (which, named) in
                [(0usize, "A_FIRE_FWD"), (1, "A_FIRE_UP"), (2, "A_FIRE_DN"), (3, "A_FIRE_WALK1"), (4, "A_FIRE_WALK2")]
            {
                assert!(
                    family.muzzles[which].is_some(),
                    "and a bundle that states {named} bakes the art its muzzle is measured from"
                );
            }
        }
    }
    assert_eq!(with_poses, ["ena-03"], "ENA.03's states are the only ones that name a tool key");
}

/// A press of the tool key of the gait runs `[A_FIRE_FWD]` and its
/// first row asks the shot on the tick the pose starts — the shot,
/// and the sound the state header names with it. The pose is a
/// picture over the gait: the body's energy is untouched (the
/// DRECT dive-cost law stays the pool's own — the medium asks it of
/// no gait, and a pose even less so).
///
/// THE SLOT IS IN THE ASK: the records raise every one of these poses
/// `K_FIRE,K_F1` — the key AND the belt's first frame — so the test
/// says what the caller says every tick (`step_bodies` →
/// `Lion::tell_of_his_tool`): his hand holds the thing that frame
/// paints. The companion pin below asks the same key of the level's
/// second slot.
#[test]
fn the_gait_pressed_on_the_tool_key_runs_its_pose_and_asks_its_shot() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let family = load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default())
        .expect("the water half reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    let energy = lion.energy();
    lion.step(&press, &water, 4000.0);
    assert!(matches!(lion.action(), Action::FireFwd), "the tool key asked of the gait runs `[A_FIRE_FWD]`");
    let ask = lion.take_shot_ask().expect("its first row asks the shot on the start tick");
    assert_eq!(ask.axis, ShotAxis::Across(lion.facing), "the pose's name: the shot goes the way he faces");
    assert_eq!(ask.sound_sample, Some(3), "the shot and its sound are one moment, the record's own");
    assert_eq!(lion.energy(), energy, "a pose is a picture and an ask — the body pays nothing");

    // THE TOOL KEY AND A STEERER ASK THE POSE THAT STEER NAMES
    // (2026-12-14, item 3 of the owner's second list: *"the lion should
    // tilt… and projectile should follow direction of tilt"*). CITED, NOT
    // DROPPED: this block asserted the opposite for one day — the law
    // "THE STEERERS DO NOT AIM THE WEAPON" of 2026-12-13, reversed at
    // `lion::fire::water_pose` by his own later word. Both orders of the
    // ask answer: the press itself, and a steerer that falls in during a
    // running cycle, which is the records' own self-line chain.
    let aimed_medium = load_swim_medium(&states).expect("the medium, once more");
    let aimed_family = load_fire_family(&states, Some(&aimed_medium.swim), None, &[], &Default::default())
        .expect("the water half, once more");
    let mut aimed = Lion::new(1_000.0, 500.0, Tunables::default());
    aimed.set_swim_medium(aimed_medium);
    aimed.set_fire_family(aimed_family.clone());
    aimed.tell_of_his_tool(Some(ItemKind::Machete));
    aimed.step(&StepInput { use_pressed: true, use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    assert!(
        matches!(aimed.action(), Action::FireUp),
        "the tool key with Up held runs `[A_FIRE_UP]`, not the forward pose"
    );
    let up_ask = aimed.take_shot_ask().expect("its first row asks its shot on its start tick");
    assert_eq!(
        up_ask.axis,
        ShotAxis::Up(aimed.facing),
        "and the bolt flies the tilt the pose names, along the facing it holds"
    );
    assert_eq!(up_ask.sound_sample, Some(3), "the same `sample=3` row the forward pose asks — the record's own");
    aimed.step(&StepInput { use_held: true, down: true, ..StepInput::default() }, &water, 4000.0);
    let mut carried_ask = false;
    for _ in 0..30 {
        aimed.step(&StepInput { use_held: true, down: true, ..StepInput::default() }, &water, 4000.0);
        if let Some(ask) = aimed.take_shot_ask() {
            assert_eq!(
                ask.axis,
                ShotAxis::Down(aimed.facing),
                "a steerer held mid-cycle carries the pose to `[A_FIRE_DN]`, records' chain"
            );
            carried_ask = true;
            break;
        }
    }
    assert!(
        carried_ask,
        "the carried pose asks its own row zero again — the records' chain is a real cycle, not a still frame"
    );
    assert!(matches!(aimed.action(), Action::FireDown), "…and the body is under that pose now");

    // THE STEERING IS NOT THE POSE'S, MEASURED: the same held Up key
    // that aimed the weapon goes on steering the body while the pose
    // runs, because the pose is a picture over the gait and its physics
    // pair IS the gait's. Forty ticks, side by side, one with the pose
    // asked and one bare.
    let mut bare = Lion::new(1_000.0, 500.0, Tunables::default());
    bare.set_swim_medium(load_swim_medium(&states).expect("the medium, and again"));
    let mut posed = Lion::new(1_000.0, 500.0, Tunables::default());
    posed.set_swim_medium(load_swim_medium(&states).expect("…again"));
    posed.set_fire_family(aimed_family);
    posed.tell_of_his_tool(Some(ItemKind::Machete));
    posed.step(&StepInput { use_pressed: true, use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    for _ in 0..40 {
        bare.step(&StepInput { up: true, ..StepInput::default() }, &water, 4000.0);
        posed.step(&StepInput { use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    }
    assert!(matches!(posed.action(), Action::FireUp), "the pose is still running at the end of it");
    assert!(
        (posed.centre - bare.centre).abs() < 1.0 && (posed.foot_line - bare.foot_line).abs() < 1.0,
        "aiming the weapon moves him not one px differently from the gait alone: ({:.1},{:.1}) vs ({:.1},{:.1})",
        posed.centre,
        posed.foot_line,
        bare.centre,
        bare.foot_line
    );

    // The self-line: while the tool key stays down the pose's cycle
    // runs again, and its row zero asks again. Count the asks across
    // two whole cycles.
    let mut asked = 0;
    for _ in 0..60 {
        lion.step(&StepInput { use_held: true, ..StepInput::default() }, &water, 4000.0);
        if lion.take_shot_ask().is_some() {
            asked += 1;
        }
    }
    assert!(asked >= 2, "the held key re-loops the cycle and asks each row zero again: {asked} asks");
    assert!(
        matches!(lion.action(), Action::FireFwd),
        "and with no steerer held the gait stays the body under the forward pose all along"
    );
}

/// THE SLOT IN HAND IS IN THE ASK (the owner, 2026-12-14, asked what
/// the belt's second slot is for: *"when is selected harpoon x should
/// invoke shot, if is selected reins x on seahorse should start
/// animation"*). Every one of these poses is raised `K_FIRE,K_F1` —
/// the key AND the belt's first frame — so the tool key of the level's
/// SECOND slot asks nothing of the weapon: no pose, no bolt, and the
/// gait or the ground state runs on as if the key had never been
/// touched. Tab back to the frame the records name and the same press
/// works. CITED, NOT DROPPED: the engine read the `K_F1` half as a
/// description of the role and asked only the key, so the harpoon
/// answered whatever the belt happened to be showing — the same rule
/// a wind-up (`world::wind_ups`, keyed by the held kind) and a blow
/// (`combat`, asked of `Inventory::selected`) already followed.
#[test]
fn the_tool_key_of_the_second_slot_asks_nothing_of_the_weapon() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let walk = states.iter().find(|state| state.state == "A_WALK");
    let family =
        load_fire_family(&states, Some(&medium.swim), walk, &[], &Default::default()).expect("both halves read whole");
    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };

    // In the water, where the gait is the body and the pose its picture.
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    lion.set_fire_family(family.clone());
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    for _ in 0..30 {
        lion.step(&StepInput { up: true, ..StepInput::default() }, &water, 4000.0);
    }
    assert!(lion.swimming.is_some(), "the gait is running, as it is in ENA.03");
    lion.step(&press, &water, 4000.0);
    assert!(
        !matches!(
            lion.action(),
            Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand
        ),
        "the reins in his hand: the tool key asks no pose"
    );
    assert!(lion.take_shot_ask().is_none(), "and asks no bolt");
    assert!(lion.swimming.is_some(), "the gait runs on, untouched");
    // The other frame of the same belt, one press of the equipment key
    // away, answers the same press whole.
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    lion.step(&press, &water, 4000.0);
    assert!(matches!(lion.action(), Action::FireFwd), "the frame the records name: the pose runs");
    assert!(lion.take_shot_ask().is_some(), "and its first row asks the shot");

    // On the ground the same rule: the walk's and the stand's poses
    // belong to that frame too.
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(4000, 600)]], 4000.0);
    let mut on_shore = Lion::new(1000.0, 600.0, Tunables::default());
    on_shore.set_fire_family(family);
    on_shore.tell_of_his_tool(Some(ItemKind::Reins));
    for _ in 0..3 {
        on_shore.step(&StepInput::default(), &ground, 4000.0);
    }
    assert!(on_shore.grounded(), "a standing body");
    on_shore.step(&press, &ground, 4000.0);
    assert!(
        !matches!(on_shore.action(), Action::FireWalk | Action::FireStand),
        "and on the ground the second slot asks no pose either"
    );
    on_shore.tell_of_his_tool(Some(ItemKind::Machete));
    on_shore.step(&press, &ground, 4000.0);
    assert!(matches!(on_shore.action(), Action::FireStand), "the first frame's key raises the stand's pose");
}

/// The ground pair: the walk raises its pose and the idle raises its,
/// each asking its shot once — they write NO self-line, so a held
/// key is one shot, and the pose ends with its rows. The pose only
/// starts from those states: no air state of this lion names a tool
/// key, so a pressed key in the air asks nothing (cited, not
/// dropped: the absence is in every one of his state lists).
#[test]
fn the_walk_and_the_idle_raise_their_poses_once_and_the_air_raises_none() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let walk = states.iter().find(|state| state.state == "A_WALK");
    let family =
        load_fire_family(&states, Some(&medium.swim), walk, &[], &Default::default()).expect("both halves read whole");

    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(4000, 600)]], 4000.0);
    let mut lion = Lion::new(1000.0, 600.0, Tunables::default());
    lion.set_fire_family(family.clone());
    // The slot the records raise these poses with (`K_FIRE,K_F1`) —
    // said as the caller says it, so what is refused below is refused
    // for the body's state and not for the hand.
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    for _ in 0..3 {
        // Settle: the poseable state is the ground state the records
        // raise poses from, and a body is in it only once a floor
        // holds it.
        lion.step(&StepInput::default(), &ground, 4000.0);
    }
    assert!(lion.grounded(), "the press comes from a standing body");

    // Standing: the idle's pose.
    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    lion.step(&press, &ground, 4000.0);
    assert!(matches!(lion.action(), Action::FireStand), "the idle raises `[A_FIRE_WALK2]`");
    assert_eq!(lion.take_shot_ask().map(|ask| ask.axis), Some(ShotAxis::Across(Facing::Right)));

    // One shot: four 100 ms rows and no self-line — run past them all
    // with the key held and count the asks.
    let mut asked = 0;
    for _ in 0..60 {
        lion.step(&StepInput { use_held: true, ..StepInput::default() }, &ground, 4000.0);
        if lion.take_shot_ask().is_some() {
            asked += 1;
        }
    }
    assert_eq!(asked, 0, "the walk pair writes no self-line: one press, one shot");
    assert!(!matches!(lion.action(), Action::FireWalk | Action::FireStand), "and the pose ends when its rows end");

    // Walking: the walk's pose, chosen off the body's own state.
    for _ in 0..8 {
        lion.step(&StepInput { dir: 1, push: 1, ..StepInput::default() }, &ground, 4000.0);
    }
    assert!(lion.speed_across.abs() > lion.props.walk_eps, "the body IS walking");
    lion.step(&press, &ground, 4000.0);
    assert!(matches!(lion.action(), Action::FireWalk), "the walk raises `[A_FIRE_WALK1]`, the idle raises its twin");

    // The air: no state of this lion raises a pose off the air, so a
    // pressed key there asks nothing.
    let mut air = Lion::new(1000.0, 300.0, Tunables::default());
    air.set_fire_family(family);
    air.tell_of_his_tool(Some(ItemKind::Machete));
    air.step(&press, &ground, 4000.0); // launched off nothing: `Lion::new` stands in the air
    assert!(
        !matches!(
            air.action(),
            Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand
        ),
        "no air pose — the records raise none"
    );
    assert!(air.take_shot_ask().is_none(), "and nothing is asked of it");
}

/// THE POINT, SCANNED BY THIS TEST. The same reading the load runs — the
/// outermost inked column of the frame, on the middle line of the ink in its
/// last three columns — written out again here so the pin asks the READING and
/// not the code's numbers: a change to `lion::fire::the_tools_point` that
/// moves a muzzle moves this loop's answer too, and the two must agree. The
/// ink cutoff is the one the load reads art at, copied rather than imported
/// because a pin that borrows the code's constant cannot catch it moving.
fn the_point_this_test_draws(cell: &ll_format::manifest::SpriteFrame, picture: &image::RgbaImage) -> (f32, f32) {
    let inked = |column: u32| {
        (cell.top..cell.top + cell.height)
            .filter(|row| picture.get_pixel(column, *row).0[3] >= 40)
            .collect::<Vec<u32>>()
    };
    let edge = (cell.left..cell.left + cell.width)
        .rev()
        .find(|column| !inked(*column).is_empty())
        .expect("the pose's frame draws something");
    let band: Vec<u32> = (cell.left.max(edge.saturating_sub(2))..=edge).flat_map(inked).collect();
    (
        (i64::from(edge) + 1 - i64::from(cell.left) - i64::from(cell.anchor.left)) as f32,
        -((i64::from(*band.iter().min().expect("the point's band has ink"))
            + i64::from(*band.iter().max().expect("the point's band has ink"))
            + 1
            - 2 * i64::from(cell.top)
            - 2 * i64::from(cell.anchor.top)) as f32
            / 2.0),
    )
}

/// THE MUZZLE IS THE TOOL'S OWN POINT IN THE PICTURE (2026-12-14, the
/// owner's ENA.03 list, item 3: *"The harpoon projectile appears too high,
/// it should shoot out of the harpoon tip"*). The law this refines is the
/// one that answered *"Leave the picture, not the body"* a day earlier:
/// the launch used to stand at `BODY_HALF` and `BODY_TOP / 2` — the body's
/// numbers — so a bolt appeared out of the lion's middle instead of out of
/// the harpoon his pose is holding. That answer stands, and its reading of
/// the frame's box and `source_anchor` is what a picture with no ink to
/// read still gets ([`MuzzleRead::PicturesBox`], walked last below); what
/// changed is that where the ink CAN be read, the point is the tool's own
/// end — the same off-the-art reading `wall_art`, `plant_art` and
/// `layer_art` run.
///
/// Every number here is read off the bundle in this test, none is typed:
/// the ask row is row zero of every pose (the load's own log says so) and
/// the row's frame indexes the state's own sheet — for the walked pair that
/// is frame 10 of `0023`, which is the frame the draw stands, not the
/// first one. The expected point is scanned from the decoded PNG by this
/// test's own loop, so the pin asks the READING and not a copy of the
/// code's numbers.
#[test]
fn the_bolt_leaves_the_picture_the_pose_draws() {
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("the water's own gait reads whole");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
    // The pictures, decoded the way the level's load decodes them: the
    // same census words choose what is opened as choose what is measured
    // (`assets::read_weapon_pictures`, `lion::fire::states_the_tool_key_reaches`).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let pictures = crate::assets::read_weapon_pictures(&manifest, &dir);
    assert!(!pictures.is_empty(), "ENA's lion writes the tool key, so the load decodes his poses' art");
    let family = load_fire_family(&manifest.animations, Some(&medium.swim), walk, &manifest.sheets, &pictures)
        .expect("the cast this lion states reads whole");

    // What the baked frames say: the outermost inked column of the frame
    // the ask row draws, and the middle line of the ink in its last three
    // columns. Measured twice — once by the load, once here.
    for which in 0..5 {
        let asked = family.muzzles[which].expect("a real bundle carries its poses' art");
        let pose = [&family.fwd, &family.up, &family.dn, &family.walk, &family.stand][which]
            .as_ref()
            .expect("this family writes this pose");
        let row = 0;
        let frame = pose.timeline[row].0;
        let sheet_name =
            pose.art.iter().find(|(at, _)| *at == row).map_or(pose.sheet.as_str(), |(_, name)| name.as_str());
        let sheet = manifest.sheets.iter().find(|s| s.name == sheet_name).expect("and bakes its sheet");
        let cell = &sheet.frames[frame];
        let picture = pictures.get(sheet_name).expect("the load decoded the sheet that row draws");
        let (across, up) = the_point_this_test_draws(cell, picture);
        assert_eq!(
            asked.read,
            MuzzleRead::ToolsPoint,
            "the {} pose's art is in this bundle, so its tool's point answers",
            pose.state
        );
        assert_eq!(
            (asked.across, asked.up),
            (across, Some(up)),
            "the {} muzzle is the point its row {row} art draws — {}×{} of frame {frame} of {sheet_name}, read off the ink, not typed",
            pose.state,
            cell.width,
            cell.height
        );
        // And the point is IN the picture, which is the whole ask: the box
        // reading put the bolt past the tool's end and above its line.
        let drawn_edge = (i64::from(cell.width) - i64::from(cell.anchor.left)) as f32;
        assert!(asked.across <= drawn_edge, "…and no further out than that frame draws ({drawn_edge} px)");
        let boxed_line = (i64::from(cell.anchor.top) - i64::from(cell.source_anchor.top)) as f32;
        assert!(
            asked.up.expect("a line read from the ink") <= boxed_line,
            "…nor above the line its source anchor named ({boxed_line} px), which is the line the owner called too high"
        );
    }

    // The launch, at those numbers: at the tool's point in front of him,
    // mirrored when he faces left, and the SAME point for a shot going up
    // or down — it is his hands that throw it, not the middle of his body.
    let scale = Tunables::the_level_asks("ena-03");
    let lion = Lion::new(1_000.0, 500.0, scale);
    let (forward, back) = (
        crate::harpoon::Bolt::launch(&lion, ShotAxis::Across(Facing::Right), family.muzzles[0], 1, &scale),
        crate::harpoon::Bolt::launch(&lion, ShotAxis::Across(Facing::Left), family.muzzles[0], 2, &scale),
    );
    assert_eq!(
        forward.pose().0 - lion.centre,
        family.muzzles[0].unwrap().across,
        "the bolt leaves at the tool's own point"
    );
    assert!(
        forward.pose().0 > lion.centre + BODY_HALF,
        "…past the body's own edge ({:.0}), where the picture holds the harpoon",
        lion.centre + BODY_HALF
    );
    assert_eq!(
        lion.centre - back.pose().0,
        family.muzzles[0].unwrap().across,
        "and mirrored, the same distance the other way"
    );
    assert_eq!(
        lion.foot_line - forward.pose().1,
        family.muzzles[0].unwrap().up.expect("ENA's frames carry their tool"),
        "…on the line that picture holds its tool at"
    );
    assert!(
        forward.pose().1 > lion.foot_line - BODY_TOP / 2.0,
        "…BELOW the body's middle the launch once stood at, and below the source anchor's line: his word of 2026-12-14 is that the bolt appeared too high"
    );
    for (axis, aimed) in [("up", ShotAxis::Up(Facing::Right)), ("down", ShotAxis::Down(Facing::Right))] {
        let which = if axis == "up" { 1 } else { 2 };
        let point = family.muzzles[which].expect("this family writes the aimed pose");
        let bolt = crate::harpoon::Bolt::launch(&lion, aimed, Some(point), 3, &scale);
        assert_eq!(
            lion.foot_line - bolt.pose().1,
            point.up.expect("the aimed pose's tool point"),
            "a shot going {axis} leaves the tool's point too"
        );
        assert!(bolt.pose().0 > lion.centre, "…which is on the side he faces, whichever way the shot travels");
    }
}

/// THE TWO TIERS UNDER THAT READING, CITED (the same ask, walked down). Where
/// the ink cannot be read — a caller with no decoded pictures, which is every
/// test fixture of this repository, or a frame that draws none — the frame's
/// box and its `source_anchor` answer, the law of 2026-12-13, and it says which
/// it gave; and where the source named no body origin either, the launch goes
/// back to the body's middle, the number THAT law replaced. The pin above asks
/// the picture; this one asks what answers when a picture is silent.
#[test]
fn where_the_picture_gives_no_tool_to_read_the_box_and_then_the_body_answer() {
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("the water's own gait reads whole");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
    let scale = Tunables::the_level_asks("ena-03");
    let lion = Lion::new(1_000.0, 500.0, scale);
    // THE FALLBACKS, CITED. First: a caller with no decoded art — every
    // test fixture of this repository — still gets the frame's box and its
    // source anchor, the reading of 2026-12-13, and it says which it gave.
    let boxed = load_fire_family(&manifest.animations, Some(&medium.swim), walk, &manifest.sheets, &Default::default())
        .expect("the same states read with no decoded pictures");
    let by_box = boxed.muzzles[0].expect("the frame's box is still the picture's");
    assert_eq!(by_box.read, MuzzleRead::PicturesBox, "no ink to read: the box answers, and names itself");
    let asked_frame =
        manifest.animations.iter().find(|a| a.state == "A_FIRE_FWD").expect("ENA writes this pose").timeline[0].0;
    let cell = &manifest.sheets.iter().find(|s| s.name == "0013").expect("and bakes its sheet").frames[asked_frame];
    assert_eq!(
        (by_box.across, by_box.up),
        (
            cell.ink.expect("ENA bakes its ink bounds").width as f32 / 2.0,
            Some((i64::from(cell.anchor.top) - i64::from(cell.source_anchor.top)) as f32),
        ),
        "half the ink box's width, and the line between the bake's foot anchor and the source's origin — the numbers of 2026-12-13, unchanged"
    );
    // Second: a bake whose source named no body origin asks nothing of the
    // line, and the launch goes back to the body's middle — the reading
    // that law replaced, kept for the frames that cannot answer it. (ENA's
    // frames all carry their origin; this fixture takes theirs away.)
    let mut no_origin = manifest.sheets.clone();
    for sheet in no_origin.iter_mut() {
        for frame in sheet.frames.iter_mut() {
            frame.source_anchor = ll_format::manifest::PointI32 { left: 0, top: 0 };
        }
    }
    let read_without =
        load_fire_family(&manifest.animations, Some(&medium.swim), walk, &no_origin, &Default::default())
            .expect("the same states read against frames with no named origin");
    let without = read_without.muzzles[0].expect("the forward edge is still the picture's");
    assert_eq!(without.up, None, "a frame whose source names no origin answers nothing about the line");
    let fallback =
        crate::harpoon::Bolt::launch(&lion, ShotAxis::Across(Facing::Right), read_without.muzzles[0], 5, &scale);
    assert_eq!(
        lion.foot_line - fallback.pose().1,
        BODY_TOP / 2.0,
        "and the launch keeps the body's own middle there, as it did before this was read"
    );
    assert_eq!(fallback.pose().0 - lion.centre, without.across, "…the forward edge unaffected");
}

// ── The mount ride (the v0.4 order, C4) ────────────────────────────

/// A model of ENA.03's records for the body tests: the mark the
/// level authored (its `ZONE`, (5 044,444)-(5 056,456)) at a mount
/// placement index no body test reads art from.
fn ena_mount_mark() -> MountRide {
    // The mark as `load_mount_ride` reads it from this bundle: the
    // `ZONE` 31 px east of the animal's box, and the level's own
    // further mark — the question box it places in the corridor at
    // (6 515,160), the only one of its six east of the mount.
    MountRide { object: 77, zone: (5044.0, 444.0, 5056.0, 456.0), arrival: Some(6515.0) }
}

/// THE MEET'S ASK AT THE CONTROLS: the reins in his hand and the tool
/// key pressed. Every test that rides presses it — the owner's word of
/// 2026-12-14, asked what the belt's second slot is for: *"if is
/// selected reins x on seahorse should start animation"*.
fn the_key_at_the_mark() -> StepInput {
    StepInput { use_pressed: true, ..StepInput::default() }
}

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
    assert_eq!(lion.ride_drive(), Some((lion.props.mount_ride_speed, true)), "the level holds the view's pace");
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
    // the press out and lets the level's box do the asking.
    let swim = StepInput { dir: 1, push: 1, use_pressed: true, ..StepInput::default() };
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
            "no end the records wrote is reached yet — this corridor runs to its far face"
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
    assert!(
        (lion.centre - x0).abs() > 100.0,
        "while the feet held the line, the ride kept carrying: east {:.0} px",
        lion.centre - x0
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

// ── The end the lion's own rows state (the v0.4 order, C6) ─────────

/// ENA.03's records, for the ending-walk tests: the level is the one
/// whose lion states his own end — read from the shipped bundle, so
/// the pins below name no numbers the records do not carry.
fn ena_manifest() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
}

/// THE CENSUS, AS A PIN: over every bundle this repository carries,
/// ENA.03's lion is the ONLY one whose state table walks an end of his
/// own — `[A_FINISH_LEVEL]` with its one `AC_BREAK_NEXT` exit naming
/// `[A_CHANGE_LEVEL]`. Measured at the staged bundles this sitting
/// (2026-12-12); the answer-7 census of 2026-12-06 measured RAN.01's
/// table empty of the change word, and ZARIA.01/02 state their ends
/// through their other two shapes. The far face ends only the levels
/// that state nothing (`level_build`'s own census); this is the third
/// shape alone.
#[test]
fn only_enas_lion_states_the_end_his_own_rows_walk() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_walk = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        if load_level_finish(&manifest.animations).is_some() {
            with_walk.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
        }
    }
    assert_eq!(with_walk, ["ena-03"], "ENA.03's lion rows are the only end his own states walk");
}

/// THE PAIR IS READ WHOLE OR NOT AT ALL, at the records' own numbers.
/// ENA spells `[A_FINISH_LEVEL]` as 21 rows summing 5 000 ms — every
/// row `F=0,0 G=0,0`, so by `rows::row_clock_seconds`' own law its
/// ART clock IS the state's length (600 fixed-step ticks); its one
/// exit is `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT`; and `[A_CHANGE_LEVEL]`
/// is nine 4 ms rows — 36 ms, the change of the screen itself, 4
/// ticks (measured at the bundle, 2026-12-12). Either half alone, or
/// the walk without its named exit, is asked nothing.
#[test]
fn the_finish_walk_is_read_whole_at_the_records_own_numbers_or_not_at_all() {
    let manifest = ena_manifest();
    let walk = load_level_finish(&manifest.animations).expect("ENA.03 states the pair");
    assert_eq!(walk.finish.state, "A_FINISH_LEVEL", "the walk off the mount is the state the record names");
    assert_eq!(walk.change.state, "A_CHANGE_LEVEL", "and its one exit names the change itself");
    assert_eq!(walk.finish_ticks, rows::row_clock_ticks(&walk.finish), "the finish runs exactly its own rows");
    assert_eq!(walk.change_ticks, rows::row_clock_ticks(&walk.change), "the change runs exactly its own rows");
    assert_eq!(
        (walk.finish_ticks, walk.change_ticks),
        (600, 4),
        "the numbers the shipped rows carry: 5 000 ms and 36 ms at face value"
    );
    assert!(
        walk.finish.physics.is_none_or(|p| p.accel == [0.0, 0.0] && p.gravity == [0.0, 0.0]),
        "every row is art — the art clock IS the state clock"
    );

    // The walk without its named exit is nothing: the pair is the
    // record's, not an engine order.
    let mut no_exit = manifest.animations.clone();
    if let Some(finish) = no_exit.iter_mut().find(|state| state.state == "A_FINISH_LEVEL") {
        finish.transitions.clear();
    }
    assert!(load_level_finish(&no_exit).is_none(), "a finish state that names no change walks nothing");
    // And the change alone names no way to it.
    let only_change: Vec<StateTimeline> =
        manifest.animations.iter().filter(|state| state.state == "A_CHANGE_LEVEL").cloned().collect();
    assert!(load_level_finish(&only_change).is_none(), "the change state alone states no walk to it");
}

/// THE RIDE ENDS AT THE MARK THE LEVEL PLACES, AND WALKS THE LEVEL'S
/// OWN END: the meet seats him, his stated rows run from the mark (the
/// seated pair), the drive carries him east at the owner's pace with the
/// map scrolling, and the arrival is the column the level itself stands
/// in its corridor — its question box at (6 515,160),
/// `ride::MountRide::arrival` — where the rows' ONE exit walks: off the
/// mount, the change's rows at their own clock, then their last frame
/// held with the word said (`level_finished`) while the ending flow the
/// other endings already use takes the run. No key answers the walk, and
/// a ride in a level that states no such walk just keeps riding to the
/// face. CITED, NOT DROPPED, the two readings this replaces, both of
/// 2026-12-13: this test was `the_ride_at_the_corridors_far_face_walks_
/// the_levels_own_end`, the C6 reading in which the drive ran to the
/// world's own face at x=7 500 and that face asked the exit; and later
/// the same day, before the owner named the recording for it
/// (`OvbbJTmp79I`, 26:02–26:20 — mounted along the corridor, the cut
/// landing at that box), a law that stopped the pair 150 px past the
/// mark with the map held still, which that recording does not show.
#[test]
fn the_ride_ends_at_the_mark_the_level_places_and_walks_its_own_end() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    let walk = load_level_finish(&ena_manifest().animations).expect("the pair is read whole");
    let change_ticks = walk.change_ticks;
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark());
    lion.set_his_levels_finish(walk);
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    let hold = StepInput::default();
    lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    assert_eq!(lion.mounted_on(), Some(77), "the ride opens at the mark, asked with the key");
    // THE MEET SEATS HIM (the owner, 2026-12-13: "after use reins lion
    // should sit on seahorse"): his stated rows run FROM the mark, and
    // the seated pair's sheet is the picture that rides.
    assert!(matches!(lion.action(), Action::FinishLevel), "the meet starts his own rows");
    assert_eq!(lion.running_sheet(), Some("0021"), "the seated pair's OWN sheet rides from the meet");
    // The drive runs east at the owner's pace, the map scrolling under
    // it (the ride's camera law stands untouched — `follow::FollowCam::
    // set_levels_drive`), until the column the level places.
    let mut steps = 0;
    while lion.mounted_on().is_some() {
        lion.step(&hold, &sea, 7500.0);
        steps += 1;
        assert!(steps < 3_200, "the ride ends at the level's own mark: x={:.0}", lion.centre);
    }
    assert!(
        lion.centre >= 6515.0 && lion.centre < 6515.0 + 2.0,
        "the arrival is the box the level stands in its corridor: x={:.0}",
        lion.centre
    );
    assert!(lion.centre < 7500.0 - BODY_HALF - 1.0, "the world's far face asks nothing: x={:.0}", lion.centre);
    // The crossing it runs is the corridor to that box — 1 495 px at the
    // 120 px/s he chose, about twelve seconds of water — measured against
    // the 2 456 px the face asked and the 150 px the hour-earlier law.
    assert!(
        (steps as f32) > (6515.0 - 5020.0) / (120.0 * PHYS_DT) - 2.0,
        "the pair swims the corridor at the named pace: {steps} steps"
    );
    assert!(
        matches!(lion.action(), Action::ChangeLevel),
        "the mark asks the rows their one exit: the change's rows run"
    );
    assert_eq!(lion.running_sheet(), Some("0022"), "and the change draws its own sheet");
    for _ in 0..=change_ticks {
        lion.step(&hold, &sea, 7500.0);
    }
    assert!(lion.level_finished(), "the changes rows are out: the levels own word is said");
    // Held, and asked by no key: whatever the player does, the walk's
    // last frame stands while the ending takes the run.
    let x = lion.centre;
    let loud =
        StepInput { dir: 1, push: 1, up: true, down: true, use_pressed: true, use_held: true, ..StepInput::default() };
    for _ in 0..20 {
        lion.step(&loud, &sea, 7500.0);
        assert!(matches!(lion.action(), Action::ChangeLevel), "nothing answers the end but its own rows");
    }
    assert_eq!(lion.centre, x, "the body is in the levels last rows — no part of the platformer runs");
}

/// THE MEET SEATS THE PAIR, AND NO POSE OUTLIVES IT. The picture law
/// of 2026-12-13, read at the baked frames: sheet `0021` is `A_FINISH_LEVEL`
/// and draws lion and seahorse as one seated figure; the owner asked
/// exactly that ("lion should sit on seahorse and slowly swim to the
/// edge of map"). So from the meet the only picture is that pair —
/// and the tool key raises no pose and asks no bolt along the ride
/// line. CITED, NOT DROPPED: before this law a fire cycle running at
/// the meet outlived it and posed the rider, throwing at (5 172,548)
/// through (6 162,568) — `ena-03-gaps` recorded that on 2026-12-13;
/// this pin is the law that ends it.
#[test]
fn the_meet_seats_the_pair_and_no_pose_outlives_it() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("the water's own gait reads whole");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
    let family =
        load_fire_family(&manifest.animations, Some(&medium.swim), walk, &manifest.sheets, &Default::default())
            .expect("the cast this lion states reads whole");
    let end = load_level_finish(&manifest.animations).expect("the pair is read whole");
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.set_his_mount(ena_mount_mark());
    lion.set_his_levels_finish(end);
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    // Press everything a player can press along the corridor — the tool
    // especially, the key that posed him at the west end, re-pressed at
    // every step's start so the pose door is asked on every tick. The
    // first step is the meet itself.
    let mut steps = 0;
    loop {
        let press =
            StepInput { dir: 1, push: 1, down: true, use_pressed: true, use_held: true, ..StepInput::default() };
        lion.step(&press, &sea, 7500.0);
        steps += 1;
        if lion.mounted_on().is_none() {
            // THE HAND-OFF TICK, one per ride: the level's own mark asks
            // the seated pair's one exit in the same tick the ride ends —
            // the only picture after the meet that is not the pair.
            assert!(
                matches!(lion.action(), Action::ChangeLevel),
                "the mark asks the rows their one exit, the change: {:?}",
                lion.action()
            );
            break;
        }
        assert!(steps < 3_200, "the ride ends at the level's own mark: x={:.0}", lion.centre);
        assert!(
            matches!(lion.action(), Action::FinishLevel),
            "from the meet his picture is the seated pair, whatever is pressed: {:?}",
            lion.action()
        );
        assert_eq!(lion.running_sheet(), Some("0021"), "the pair's cells ride — no bare mount stands under them");
        assert!(lion.take_shot_ask().is_none(), "the tool asks no bolt along the ride line");
    }
    assert!(lion.mounted_on().is_none(), "the ride ended at the mark the level places: x={:.0}", lion.centre);
    // And it was the corridor to that mark at his chosen pace — 1 495 px
    // at 120 px/s, about twelve seconds of water — not the whole corridor
    // to the world's face. CITED, NOT DROPPED: this pin used to measure
    // that crossing, "about twenty seconds of water" from the mark to
    // x=7 500; the owner's word of 2026-12-13 and the recording he named
    // for it (`OvbbJTmp79I`, 26:02–26:20) end it at the level's own box.
    assert!(
        lion.centre >= 6515.0 && lion.centre < 6515.0 + 2.0,
        "the pair stops at the mark the level places, not past it: x={:.0}",
        lion.centre
    );
    assert!(
        (steps as f32) > (6515.0 - 5020.0) / (120.0 * PHYS_DT) - 2.0,
        "the corridor is swum at the named pace: {steps} steps"
    );
}

/// A RIDE THAT STATES NO END KEEPS RIDING: the far face is a walk
/// only for the level whose lion wrote one. The same body, the same
/// mark, the same corridor — no finish read, and the ride holds at
/// the world's own clamp with the mount answering, exactly as C4
/// shipped it. This is why the reading is whole-or-not-at-all: no
/// level gets an end it did not state.
#[test]
fn a_ride_in_a_level_that_states_no_end_keeps_riding_at_the_face() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark()); // the mark, but no finish read
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    let hold = StepInput::default();
    lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    for _ in 0..2_999 {
        lion.step(&hold, &sea, 7500.0);
    }
    assert_eq!(lion.mounted_on(), Some(77), "no stated walk — the ride does not hand him off");
    assert!(!lion.level_finished(), "and the level's word is not said");
    assert!(
        (lion.centre - (7500.0 - BODY_HALF)).abs() < 0.01,
        "the ride holds at the world's own clamp: x={:.0}",
        lion.centre
    );
}

#[test]
fn ena_fire_family_shot_ticks_stay_isolated_per_pose() {
    let mut states = fire_family_states();
    // Give A_FIRE_UP a later shot row (row 1 = 100 ms = 12 ticks) while
    // A_FIRE_FWD keeps row 0 (tick 0). Firing forward must never emit a
    // phantom second shot at A_FIRE_UP's tick.
    for state in &mut states {
        if state.state == "A_FIRE_UP" {
            state.sound = Some((3, vec![1]));
        }
    }
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    assert_eq!(family.shot_ticks[0], vec![0], "forward pose keeps tick 0");
    assert_eq!(family.shot_ticks[1], vec![12], "up pose carries its own tick 12");

    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(&StepInput { use_pressed: true, use_held: true, ..StepInput::default() }, &water, 4000.0);
    assert!(lion.take_shot_ask().is_some(), "forward pose fires at tick 0");
    let mut mid_cycle_shots = 0;
    for _ in 0..23 {
        lion.step(&StepInput::default(), &water, 4000.0);
        if lion.take_shot_ask().is_some() {
            mid_cycle_shots += 1;
        }
    }
    assert_eq!(mid_cycle_shots, 0, "A_FIRE_UP's tick 12 must not leak into A_FIRE_FWD");
}

#[test]
fn ena_water_fire_loop_stops_when_slot_changes_mid_burst() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(&StepInput { use_pressed: true, use_held: true, ..StepInput::default() }, &water, 4000.0);
    assert!(lion.take_shot_ask().is_some(), "initial harpoon shot fires on slot 0");

    // Switch to Reins (slot 1) while continuing to hold fire across the loop boundary.
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    let mut extra_shots = 0;
    for _ in 0..40 {
        lion.step(&StepInput { use_held: true, ..StepInput::default() }, &water, 4000.0);
        if lion.take_shot_ask().is_some() {
            extra_shots += 1;
        }
    }
    assert_eq!(extra_shots, 0, "holding fire after switching to Reins must not restart harpoon loop");
    assert!(!matches!(lion.action(), Action::FireFwd | Action::FireUp | Action::FireDown));
}

#[test]
fn ena_water_pose_aims_up_when_jump_held_steers_upward() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(
        &StepInput { use_pressed: true, use_held: true, jump_held: true, ..StepInput::default() },
        &water,
        4000.0,
    );
    assert!(matches!(lion.action(), Action::FireUp), "jump_held aims harpoon up just like Up arrow");
    assert_eq!(lion.take_shot_ask().map(|ask| ask.axis), Some(ShotAxis::Up(lion.facing)));
}

#[test]
fn ena_swimming_without_medium_disengages_cleanly_without_panicking() {
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.swimming = Some(swim::Swimming::Gliding { back: false, left: 10 });
    lion.swim_medium = None;

    lion.step(&StepInput::default(), &water, 4000.0);
    assert!(lion.swimming.is_none(), "missing swim medium disengages swimming cleanly instead of panicking");
}
