//! The climb — the pace its pose is given, grips and climb-outs —
//! and the authored routes it is asked on (§The climb in
//! docs/gameplay-mechanics.md).

use super::*;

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
