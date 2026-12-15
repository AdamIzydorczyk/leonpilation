//! The water the LEVEL puts: pools, running falls, and what a taking
//! costs (§Water and waterfalls in docs/gameplay-mechanics.md). ENA.03's
//! water that IS the level is the swim family, in the `swim_*` files.

use super::*;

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
