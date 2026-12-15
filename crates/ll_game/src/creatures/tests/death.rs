//! A struck animal's end: standing until its reaction is done, the
//! rows its own death repeats, falling out of the level instead of
//! back to the post, and the last animal holding at its death.

use super::*;

/// The placement's authored `energy=` is the animal's life (the
/// reference's PR-551 read: the class property reader applies these
/// values), and the `*_hit` / `*_death` sheets its `.MOV` carries
/// are what it plays when the lion's blow lands.
#[test]
fn a_worm_takes_two_blow_and_then_its_own_death() {
    let mut animal =
        Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).expect("worm is an actor");
    assert_eq!(animal.hp(), 20.0, "authored energy= is its life");
    assert_eq!(animal.attack_damage(), 15.0, "and authored damage= is its bite");
    // A worm (authored life 20) cannot take the lion's whole 35;
    // the tougher animals the level places — the rhino at 60 — can.
    animal.hit_by_lion(7, 5.0, LionBlow::Blade);
    assert_eq!(animal.phase(), Phase::Hit, "its `A_DOSTAL` answers the blow");
    assert_eq!(animal.hp(), 15.0);
    // One swing, one hit: the same attack id cannot strike twice.
    animal.hit_by_lion(7, LION_CONTACT_DAMAGE, LionBlow::Blade);
    assert_eq!(animal.hp(), 15.0);
    assert!(animal.blinking(), "the body blinks through its whole window");
    // …and neither can the next swing, until the window its first
    // blow armed has run — the reaction's own rows, the lion's law.
    animal.hit_by_lion(8, LION_CONTACT_DAMAGE, LionBlow::Blade);
    assert_eq!(animal.hp(), 15.0, "the second swing is kept off by the window");
    let terrain = flat();
    let far = (animal.centre + 400.0, animal.foot_line);
    while animal.blinking() {
        animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
    }
    assert!(!animal.blinking(), "the blink is the whole window, and ends with it");
    animal.hit_by_lion(8, LION_CONTACT_DAMAGE, LionBlow::Blade);
    assert_eq!(animal.phase(), Phase::Dying, "out of life: its `A_DEAD` plays");
    assert!(!animal.dying_finished(), "and it plays to the end of its rows");
    // …and a dying body does not blink on top of its own death art:
    // the `A_DEAD` rows ARE the answer to the blow that ended it (the
    // user, 2026-12-01: "death animation should cancel blinking in
    // context of creatures"). The window it armed still runs —
    // nothing else is asked of a body that is going out.
    assert!(!animal.blinking(), "the death art is shown whole, no blink over it");
    assert!(
        !animal.hit_by_lion(9, LION_CONTACT_DAMAGE, LionBlow::Blade),
        "and the killing blow's window still keeps the next one off"
    );
}

/// A thrown fruit's number and the lion's swing numbers are separate
/// counts: the fruit spends a gesture id of its own range
/// (`thrown::THROW_ID_BASE`) and the lion's swings (`Lion::fight_id`)
/// count from 1, so no swing can be silently disarmed by a throw that
/// happened to carry the same number. They collided at 1 until
/// 2026-12-02 — the throw-first scenario's first machete blow could
/// never land on the body the fruit had just hit.
#[test]
fn a_thrown_fruits_number_never_disarms_the_lions_first_swing() {
    let mut animal =
        Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).expect("worm is an actor");
    assert!(
        animal.hit_by_lion(crate::thrown::THROW_ID_BASE, 5.0, LionBlow::Thrown),
        "a body thrown in the level's own number range lands its blow"
    );
    assert!(!animal.hit_budget.open(crate::thrown::THROW_ID_BASE), "that gesture's blow is spent");
    assert!(animal.hit_budget.open(1), "and the lion's first swing still carries its own");
}

/// The rows a dying body repeats are the rows its own death names.
/// `[A_DEAD]` of `SEP.MOV` ends its last row `-12,400,GOTO_REL -3`,
/// and the cook keeps that word (`ObjectAnim::loops`): the body plays
/// its standing and tumbling rows once, on the way in, and after
/// that only the rows of the bird hanging under its parachute.
/// Cycling the whole row list instead is what sent the level's bird
/// back onto its feet, mid-air, while it was still falling.
#[test]
fn a_dying_body_repeats_the_rows_its_own_death_asks_for() {
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    let terrain = flat();
    let far = (animal.centre + 400.0, animal.foot_line);
    for id in 1..=3 {
        // The next swing waits out the hurt window the last blow
        // armed — the reaction's own rows, both sides of a hit.
        // The last blow is not stepped: its death rows are
        // measured from their first tick.
        if id > 1 {
            while animal.blinking() {
                animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
            }
        }
        animal.hit_by_lion(id, LION_CONTACT_DAMAGE, LionBlow::Blade);
    }
    assert_eq!(animal.phase(), Phase::Dying);

    // Rows 10..13 of the fixture are the authored rows the jump word
    // names back to; the frames they draw are the last four of the
    // sheet — the parachute — and rows 0..9 are the way in.
    let (mut way_in, mut after) = (Vec::new(), Vec::new());
    let mut clock = 0.0;
    while clock < 4.0 {
        animal.advance_playback(&object, PHYS_DT);
        let frame = animal.current_frame(&object).1;
        if clock < 1.8 {
            way_in.push(frame);
        } else {
            after.push(frame);
        }
        clock += PHYS_DT;
    }
    assert!(way_in.contains(&0) && way_in.contains(&7), "the way in plays the opening rows once: {way_in:?}");
    assert!(after.iter().all(|frame| *frame >= 8), "and those rows do not come back: {after:?}");
    assert!(after.contains(&11) && after.contains(&8), "the rows it asked for cycle, in order: {after:?}");
}

/// A body that is already dying falls: the level's pits do not send it
/// back to its post. ENGINE LAW, and the bird's own `A_DEAD` is what
/// asks for it — `sep.mov`'s death rows carry `F 0,-70` at
/// `G=0,70`, the record of a body let go of the perch, and the art is
/// the animal under a parachute. An animal that has run out of life
/// has no post to return to: it leaves the level, and until then the
/// player is allowed to watch it go.
#[test]
fn a_dead_body_falls_out_of_the_level_instead_of_returning_to_its_post() {
    // A perch with nothing under it: the level's bird dies on a ledge
    // whose ground line stops before the path under it does, and the
    // two do not meet over most of the bird's own bounds.
    let terrain =
        Terrain::from_polylines(&[vec![PointI32 { left: 280, top: 450 }, PointI32 { left: 400, top: 450 }]], 700.0);
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    let perch_line = animal.foot_line;
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, 700.0);
    }
    assert!((animal.foot_line - perch_line).abs() < 2.0, "alive, it stands on its perch: y={:.0}", animal.foot_line);

    // Two blows and the bird is beaten — and its own record, which
    // writes `F 0,-70` rows into `[A_DEAD]`, takes it off the perch.
    // The second swing first waits out the hurt window the first
    // armed; the killing blow is not stepped, so the death art
    // starts full.
    for id in 1..=2 {
        if id > 1 {
            while animal.blinking() {
                animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, 700.0);
            }
        }
        assert!(
            animal.hit_by_lion(id, LION_CONTACT_DAMAGE, LionBlow::Blade),
            "the swing at {id} lands: its window has run"
        );
    }
    assert_eq!(animal.phase(), Phase::Dying, "out of life: its `A_DEAD` plays");

    let mut lowest = animal.foot_line;
    let mut fastest: f32 = 0.0;
    let mut steps = 0;
    let mut seen = Vec::new();
    while !animal.left_the_level(700.0) && steps < 4000 {
        let before = animal.foot_line;
        animal.advance_playback(&object, PHYS_DT);
        let (anim_i, frame, _) = animal.current_frame(&object);
        assert_eq!(object.anims[anim_i].state, "A_DEAD", "its dying art owns the body");
        seen.push(frame);
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, 700.0);
        assert!(
            animal.foot_line > perch_line - 1.0,
            "a dying body is never back on its perch: y={:.0}",
            animal.foot_line
        );
        assert!(
            !animal.dying_finished(),
            "and it is not taken out in mid-air: y={:.0}, {:.2} s of rows left",
            animal.foot_line,
            animal.phase_seconds
        );
        fastest = fastest.max((animal.foot_line - before) / PHYS_DT);
        lowest = lowest.max(animal.foot_line);
        steps += 1;
    }
    assert!(animal.left_the_level(700.0), "it falls to the bottom edge of the map, not back to its post: {lowest:.0}");
    // The fall is a fall: it is under the `G` its own `A_DEAD` writes
    // (0,70) and nothing holds it back — the parachute is the ART, and
    // that art is still playing all the way down. `sep_death` has ten
    // frames of it; a body removed in mid-air showed none of them.
    let distinct = {
        let mut still_seen = seen.clone();
        still_seen.sort_unstable();
        still_seen.dedup();
        still_seen.len()
    };
    assert!(distinct >= 4, "its dying art keeps cycling down the whole way: {} frames", distinct);
    assert!(fastest > 100.0, "nothing slows the body artificially: {fastest:.0} px/s");
    let seconds = f64::from(steps) * f64::from(PHYS_DT);
    assert!(seconds > 1.5, "and it takes the level's whole height to get there: {seconds:.1} s");
}

/// The other side of that law: an animal that is still ALIVE and fell
/// into a pit is put back on its post, because the level's hazard is
/// answered by the animal's own record (it is placed there, and the
/// player has not beaten it).
#[test]
fn a_living_animal_that_falls_out_of_the_map_is_back_at_its_post() {
    let terrain =
        Terrain::from_polylines(&[vec![PointI32 { left: 0, top: 450 }, PointI32 { left: 300, top: 450 }]], 700.0);
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    let perch_line = animal.foot_line;
    animal.centre = 420.0;
    animal.grounding = None;
    let mut fell = false;
    let mut back_on_perch = false;
    let mut deepest = animal.foot_line;
    for _ in 0..1200 {
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, 700.0);
        deepest = deepest.max(animal.foot_line);
        fell |= animal.foot_line > 600.0;
        if fell && animal.foot_line <= perch_line + 1.0 {
            back_on_perch = true;
        }
    }
    assert_eq!(animal.phase(), Phase::Alive, "falling is not how an animal dies here");
    assert!(fell, "walking off the end of its ledge it does fall");
    assert!(back_on_perch, "and the pit sends it back to its perch, deepest {deepest:.0}");
    assert!(deepest < 700.0 + PIT_RESPAWN_MARGIN + 10.0, "it is never left below the level's pit line: {deepest:.0}");
}

#[test]
fn a_struck_animal_stands_until_its_own_reaction_is_done() {
    // The reaction is its state, on its own clock: the six authored
    // rows of 200 ms at the object row-clock scale — the same clock
    // its art plays at, so the pose and the state end together.
    let object = worm();
    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).unwrap();
    let terrain = flat();
    let (start_centre, start_line) = (animal.centre, animal.foot_line);
    let far = (start_centre + 400.0, start_line);
    animal.hit_by_lion(1, 5.0, LionBlow::Blade);
    assert_eq!(animal.phase(), Phase::Hit);
    for _ in 0..30 {
        animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
        assert_eq!(animal.centre, start_centre, "the animal holds through its `A_DOSTAL`");
    }
    assert_eq!(animal.phase(), Phase::Hit, "0.25 s of steps: still reeling");
    // 6 × 200 ms at the ÷4 row clock is 0.3 s: past that the animal
    // is itself again — the hit is not a death.
    for _ in 0..15 {
        animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
    }
    assert_eq!(animal.phase(), Phase::Alive, "its rows are done: the worm walks again");
    assert!(animal.centre < start_centre, "back on its patrol, x={}", animal.centre);
}

/// The body the lion is stopped by: the creature's own drawn frame,
/// standing on its foot line — and its blow reaches from the same
/// box that raised its `A_ATAK`.
#[test]
fn an_animal_has_a_body_that_stands_on_its_foot_line() {
    let animal = Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).unwrap();
    let (left, top, right, bottom) = animal.body_box();
    assert_eq!(bottom, animal.foot_line, "the box stands on the foot line");
    assert!(top < bottom, "and rises to the top of its art");
    assert!(left < animal.centre && right > animal.centre, "and the foot is inside it");
    assert!(right - left < FRAME.0 as f32, "narrower than the picture: legs are not shoulders");
    let (attack_left, _attack_top, attack_right, attack_bottom) = animal.attack_box();
    assert!(attack_left < left && attack_right > right && attack_bottom > bottom, "its blow reaches past its body");
}

/// The level's last vulture (`SEP2`) does not die the way the others
/// do. Its authored `A_DEAD` is ONE row of its own walk sheet behind
/// `K_NEVER` — a condition that never fires — which is the record
/// saying this is a hold, not dying art. That difference is in the
/// shipped data (`assets_cooked/zaria-01/manifest.ron`), and it is
/// what tells the level to answer with the lion's own departure.
#[test]
fn the_level_s_last_animal_holds_at_its_death_instead_of_dying() {
    let mut object = worm();
    object.energy = Some(80);
    object.anims[3].gate = Some("K_NEVER".into());
    object.anims[3].timeline = vec![(0, 200, true)];
    let mut last =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("an animal is an actor");
    assert!(last.death_holds(), "its `A_DEAD` waits on a condition that never fires");

    let mut ordinary = Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).unwrap();
    assert!(!ordinary.death_holds(), "the others die in the open: rows of their own");

    // The blow order a live fight runs: three swings, and the third
    // is the one that ends it. Between them stands the window each
    // blow arms — exactly the reaction's own rows, the same law
    // the lion's body keeps, shown as the blink the player sees.
    let terrain = flat();
    assert!(last.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Blade), "80 - 35 = 45");
    assert_eq!(last.hp(), 45.0);
    assert!(!last.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Blade), "one swing, one hit");
    assert!(!last.hit_by_lion(2, LION_CONTACT_DAMAGE, LionBlow::Blade), "and the next swing is kept off by the window");
    assert!(last.blinking(), "the struck body blinks while the window runs");
    let step_past_window = |animal: &mut Creature| {
        while animal.blinking() {
            animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
        }
    };
    step_past_window(&mut last);
    assert!(!last.blinking(), "the blink IS the window, and ends with it");
    assert!(last.hit_by_lion(2, LION_CONTACT_DAMAGE, LionBlow::Blade));
    step_past_window(&mut last);
    assert!(last.hit_by_lion(3, LION_CONTACT_DAMAGE, LionBlow::Blade), "the last of its life");
    assert_eq!(last.phase(), Phase::Dying);
    for _ in 0..600 {
        last.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    assert_eq!(last.phase(), Phase::Dying, "a hold does not wear off");
    assert!(!last.dying_finished(), "so it is never taken out");

    ordinary.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Blade);
    assert_eq!(ordinary.phase(), Phase::Dying);
    for _ in 0..300 {
        ordinary.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    assert!(ordinary.dying_finished(), "a real death ends at its rows");
}
