//! The fight: one press, one blow, the chains and reactions the rows
//! arm, and the energy that moves only through those two (§Combat in
//! docs/gameplay-mechanics.md).

use super::*;

// --- the fight ------------------------------------------------------
//
// The clocks below are the tick counts `main.rs` derives from the
// real `A_FIGHT`/`A_FIGHT_END` row lists; what is under test is the
// law those numbers carry: the blow is only out at the rows the
// state armed, the reaction it takes is its own `A_DOSTAL`, and
// energy moves only through those two.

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
