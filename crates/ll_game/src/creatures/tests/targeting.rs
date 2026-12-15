//! What an animal may aim at: whose body is a target, reach against
//! throw, and the throw's own aim (§Animals in
//! docs/gameplay-mechanics.md).

use super::*;

/// A lion walking the path UNDER the perch is not a target at all:
/// the bird's body cannot reach him, and an egg let go from the
/// perch lands on the perch — so it neither throws at him nor leaves
/// its perch for him. ENGINE LAW, and the level's geometry is the
/// whole reason — see `throw_reach_covers`. Measured as "the lion
/// under the perch changes nothing about the bird": the same bird
/// with a lion far away walks the same path, tick for tick.
#[test]
fn a_lion_under_the_perch_is_no_target_at_all() {
    let terrain = perch();
    let object = bird();
    let mut under =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    let mut away =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    under.carries_thrown_body();
    away.carries_thrown_body();
    assert!(under.foot_line < 500.0, "it stands on its perch, above the path");

    for _ in 0..600 {
        under.step(PHYS_DT, &terrain, (330.0, 690.0), LionStance::Standing, 760.0);
        away.step(PHYS_DT, &terrain, (1900.0, 690.0), LionStance::Standing, 760.0);
        assert_eq!(
            (under.centre, under.foot_line, under.dir),
            (away.centre, away.foot_line, away.dir),
            "a lion under the perch moves the bird no more than no lion at all"
        );
        assert!(!under.attacking, "…and no gesture at a lion it cannot reach");
        assert!(!under.throw_due(), "…and no body let go");
    }
}

/// A lion standing on the perch WITH the bird, out of the body's
/// reach but inside the arm's, is met with the body the record
/// carries — let go at the row the animal's own reach opens on.
#[test]
fn an_animal_that_carries_a_body_throws_it_along_its_own_perch() {
    let terrain = perch();
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    animal.carries_thrown_body();
    let target = animal.centre + 120.0;

    let mut at = -1.0;
    for _ in 0..600 {
        animal.step(PHYS_DT, &terrain, (target, 450.0), LionStance::Standing, 760.0);
        if animal.throw_due() {
            at = animal.attack_len - animal.attack_timer;
            break;
        }
    }
    assert!(at >= 0.0, "the bird throws at the lion standing with it");
    assert!(animal.attacking, "and the throw runs inside its own attack state");
    assert_eq!(animal.facing, Facing::Right, "turned to face what it threw at");
    // `ATC_ON` is row 5 of the twelve it writes: 4 rows of 400 ms,
    // at the row-clock feed every other object state runs at.
    let authored = 4.0 * 400.0 / 1000.0 / TIME_FEED_SCALE;
    assert!(
        (at - authored).abs() < 2.0 * PHYS_DT,
        "let go at the row its reach opens on: {at:.3} s, not {authored:.3} s"
    );
    assert!(!animal.throw_due(), "one body per gesture");
}

/// A lion in the middle of a jump is not a throw target until he
/// LANDS — the playability law of `throw_reach_covers`. The player
/// jumping up onto a terrace had the bird committed the moment his
/// head crossed the ledge edge, an egg on its way to a lion who
/// only meant to arrive and often fell back off. Same coordinates,
/// both answers: in the air the bird never moves, standing the
/// very same lion IS met.
#[test]
fn a_lion_in_the_air_waits_for_his_landing_to_be_a_target() {
    let terrain = perch();
    let object = bird();
    // A spot the bird's arm reaches with a clear line: standing
    // there is a target in every way the landing law does not ask.
    let target = (150.0, 690.0);

    let mut air =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    air.carries_thrown_body();
    let mut landed =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    landed.carries_thrown_body();

    let mut at = -1.0;
    for _ in 0..600 {
        air.step(PHYS_DT, &terrain, target, LionStance::Airborne, 760.0);
        landed.step(PHYS_DT, &terrain, target, LionStance::Standing, 760.0);
        assert!(!air.attacking, "no gesture at a lion in the air");
        assert!(!air.throw_due(), "…and no body let go to him");
        if landed.throw_due() {
            at = landed.attack_len - landed.attack_timer;
        }
    }
    assert!(at >= 0.0, "the same lion standing is the target");
}

/// The aim of a throw is taken when the attack BEGINS, not when the
/// hand opens: the lion who walked through the wind-up is NOT the
/// lion the egg is aimed at (the user, 2026-11-30: "targeting for
/// distance attack should be done on begining of animation, not
/// same way like mlee attacks"). What the player sees starting is
/// what gets let go, and the flight leaves him the rest of the time.
#[test]
fn a_throwing_animal_aims_where_the_lion_was_when_the_gesture_began() {
    let terrain = perch();
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    animal.carries_thrown_body();
    let mut moved = animal.centre + 120.0;
    loop {
        animal.step(PHYS_DT, &terrain, (moved, 450.0), LionStance::Standing, 760.0);
        if animal.attacking {
            break;
        }
    }
    let aimed = animal.throw_aim();
    assert_eq!(aimed.1, 450.0 - LION_MID, "at his middle, not his feet");
    // The lion walks on, a long way, while the gesture runs — and
    // the gesture still lets go of what it carries, at the point it
    // began with.
    let mut threw = false;
    for _ in 0..120 {
        moved += 8.0;
        animal.step(PHYS_DT, &terrain, (moved, 450.0), LionStance::Standing, 760.0);
        if animal.throw_due() {
            threw = true;
            break;
        }
    }
    assert!(threw, "the gesture still throws what it was carrying");
    assert_eq!(animal.throw_aim(), aimed, "aimed where he STOOD when it began, not where he got to");
    assert!(moved > aimed.0 + 100.0, "and by now he is far down the ledge: {moved} vs {aimed:?}");
}

/// A lion standing next to the animal is met by the animal: its
/// authored window, its body, its bite — not by what it carries.
#[test]
fn an_animal_beside_the_lion_bites_and_does_not_throw() {
    let terrain = perch();
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    animal.carries_thrown_body();
    let mut attacked = false;
    for _ in 0..600 {
        // Level with it, inside the reach its body arms.
        animal.step(PHYS_DT, &terrain, (animal.centre + 20.0, animal.foot_line), LionStance::Standing, 760.0);
        attacked |= animal.attacking;
        assert!(!animal.throw_due(), "the body answers what the body reaches");
    }
    assert!(attacked, "and it does answer");
}

/// The line between the two answers is the animal's own reach, not
/// the 40 px of the class box: a lion at arm's length — a body
/// width and a lunge away, well past what an animal with nothing to
/// throw strikes at — is met by the animal, and the body it carries
/// stays in its hand. A step past that line and the same animal
/// answers with the body. ENGINE LAW (`MELEE_REACH`), read off
/// `sep_attack`, whose rows lean the whole bird forward past its own
/// anchor; one box decides and lands the blow, so an animal never
/// declines to hit what it could hit.
#[test]
fn an_animal_meets_what_it_can_reach_and_throws_at_what_it_cannot() {
    let terrain = perch();
    let object = bird();
    let reach = {
        let animal =
            Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
        animal.half_width + MELEE_REACH
    };

    let mut close =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    close.carries_thrown_body();
    let mut past =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    past.carries_thrown_body();

    let (mut close_attacked, mut threw, mut past_threw) = (false, false, false);
    for _ in 0..900 {
        close.step(PHYS_DT, &terrain, (close.centre + reach - 6.0, close.foot_line), LionStance::Standing, 760.0);
        close_attacked |= close.attacking;
        threw |= close.throw_due();
        past.step(PHYS_DT, &terrain, (past.centre + reach + 24.0, past.foot_line), LionStance::Standing, 760.0);
        past_threw |= past.throw_due();
    }
    assert!(close_attacked, "at arm's length: its own rows answer");
    assert!(!threw, "…and nothing is let go at a lion it could reach");
    assert!(past_threw, "one step past that line: the body it carries");
}

/// A bird that FLIES at the height above the lion's head — ZARIA.02's
/// low-branch parrot at (500,380) over the walkway at 433 — must open
/// its attack on him. The hit is measured against the lion's whole
/// picture box (`combat` asks `attack_box` against `lion_body`); an
/// opening asked only of his feet was smaller than the hit for exactly
/// that shape, and the bird pressed its body into a lion on the branch
/// and never let go of a blow — "parrot freezing instead of attacking"
/// (the user, 2026-12-03). The middle point is the one the notice and
/// aim laws already use, and a lion two bodies down is still nothing
/// to it: the strike box says where a blow lands, and nothing wider.
#[test]
fn a_bird_flying_over_a_lion_opens_its_attack_on_his_body() {
    let terrain = flat();
    let mut object = bird();
    object.pos = PointI32 { left: 500, top: 380 };
    object.bounds = Some([440, 580]);
    // The flying shape: `PARROT.MOV`'s `F 40,0 G 0,0` — no fall, a
    // height kept by its own record.
    object.physics = Some(ObjectPhysics { accel: [120.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 0.0] });

    let mut over =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    let lion = (over.centre, over.foot_line + 55.0); // feet BELOW the strike box, middle inside it
    assert!(lion.1 > over.attack_box().3, "his feet stand out of its strike box");
    let mut attacked = false;
    for _ in 0..300 {
        over.step(PHYS_DT, &terrain, lion, LionStance::Standing, 760.0);
        attacked |= over.attacking;
    }
    assert!(attacked, "the body over his head is inside its reach");

    let mut high =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    let far = (high.centre, high.foot_line + 200.0);
    let mut answered = false;
    for _ in 0..300 {
        high.step(PHYS_DT, &terrain, far, LionStance::Standing, 760.0);
        answered |= high.attacking;
    }
    assert!(!answered, "two bodies down is still nothing to it");
}

/// Nothing throws what it was not given: the same bird, with no
/// ammunition line in its record, walks its ledge.
#[test]
fn an_animal_without_ammunition_never_throws() {
    let terrain = perch();
    let object = bird();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is placed");
    for _ in 0..600 {
        animal.step(PHYS_DT, &terrain, (animal.centre + 120.0, 450.0), LionStance::Standing, 760.0);
        assert!(!animal.throw_due());
    }
}

#[test]
fn pacing_rows_hold_the_last_frame_never_an_index() {
    // The authored fish shape: art rows then a trailing
    // `0,4400,GOTO 2` rest. During the hold the actor keeps
    // drawing the last real frame — nothing indexes frame usize::MAX.
    let mut object = worm();
    object.anims[0].by_x = false;
    object.anims[0].timeline = vec![(0, 100, true), (1, 100, true), (NO_ART_FRAME, 4400, false)];
    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).unwrap();
    // 40 fixed steps = 1/3 s of wall clock → row-clock feed 4/3 s:
    // deep inside the authored hold (past the 0.2 s of art rows).
    for _ in 0..40 {
        animal.advance_playback(&object, PHYS_DT);
    }
    let (_, frame, _) = animal.current_frame(&object);
    assert_eq!(frame, 1, "the hold draws the last real frame (surface ring)");
    // A leading pacing row must not become the rest pose either.
    object.anims[0].timeline = vec![(NO_ART_FRAME, 100, false), (3, 100, false)];
    assert_eq!(rest_frame(&object), 3, "rest pose skips pacing rows");
}
