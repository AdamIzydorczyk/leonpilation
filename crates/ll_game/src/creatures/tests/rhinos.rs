//! The two rhinos of the two levels, driven by one law: the patrol
//! turn through zero and the armour authored inside the body.

use super::*;

/// ONE RHINO, BOTH LEVELS (asked 2026-12-05: "verify sync of attack,
/// rihno seems be inconsistent in context of attack moment with zaria 1
/// rihno"). The two records are the same animal written twice: the same
/// `A_ATAK` (nine rows of 400 ms, `ATC_ON…ATC_OFF` rows 3…7), the same
/// `A_RUN` (eight rows of 7 ms, `BY_X`), the same `F=180 T=40`, the same
/// art stems — measured at the same geometry both open the gesture at
/// 130 px and hold the blow to the same part of their rows. They differ
/// in one number the engine has to read: ZARIA.01 writes `scope=40,150`
/// and ZARIA.02 writes `scope=60`, one value, which the same reading
/// repeats on the vertical half. That box is what the animal CHASES by,
/// so a lion standing 60…150 px above the strip made the ZARIA.02 rhino
/// ignore him while the ZARIA.01 one came — a different attack moment
/// from two records of one animal, and the consistency law's answer is
/// one box on both levels: the floor (`RHINO_NOTICE_PX`) applies to both
/// halves. Every number the engine drives a rhino from is equal here.
#[test]
fn the_two_rhinos_of_the_two_levels_are_driven_by_one_law() {
    let first = zaria();
    let second = zaria02();
    let raw = |manifest: &Manifest| {
        manifest
            .objects
            .iter()
            .find(|object| object.kind == "NOSOROG")
            .expect("the level places its rhinoceros")
            .scope
            .clone()
    };
    assert_ne!(
        raw(&first),
        raw(&second),
        "the two records do spell their notice boxes differently: {:?} vs {:?}",
        raw(&first),
        raw(&second)
    );
    let (first_rhino, second_rhino) = (built_animal(&first, "NOSOROG"), built_animal(&second, "NOSOROG"));
    let strike = |manifest: &Manifest| {
        let object =
            manifest.objects.iter().find(|object| object.kind == "NOSOROG").expect("the level places its rhinoceros");
        strike_rows(
            &object.anims
                [object.anims.iter().position(|anim| anim.state == "A_ATAK").expect("the rhino has its attack state")],
        )
    };
    assert_eq!(
        first_rhino.scope, second_rhino.scope,
        "one rhino notices as far as the other: {:?} vs {:?}",
        first_rhino.scope, second_rhino.scope
    );
    assert_eq!(
        (first_rhino.cap, first_rhino.accel),
        (second_rhino.cap, second_rhino.accel),
        "and moves by the same numbers its record gave it"
    );
    assert_eq!(first_rhino.attack_len, second_rhino.attack_len, "and its gesture is as long as the other's");
    assert_eq!(strike(&first), strike(&second), "armed on the same part of the same rows");
    // The moment of the ask, at the same body-to-body geometry on both
    // levels — the point of the report. Both see a lion a hundred px to
    // the side and a hundred px above (the strip's edge, a ledge), and
    // neither sees one past the box.
    for (manifest, animal) in [(&first, &first_rhino), (&second, &second_rhino)] {
        let terrain = Terrain::from_polylines(&manifest.ground.polylines, manifest.level.world_size.height as f32);
        for (dx, dy, want) in [(100.0, 0.0, true), (100.0, 100.0, true), (-100.0, -100.0, true), (200.0, 0.0, false)] {
            let at = (animal.centre + dx, animal.foot_line + dy);
            assert_eq!(
                animal.noticed_the_lion(at, &terrain),
                want,
                "the rhino at ({:.0},{:.0}) at dx={dx} dy={dy}",
                animal.centre,
                animal.foot_line
            );
        }
    }
}

/// A TURN AT THE END OF THE STRIP IS A TURN, NOT A STOP (the user,
/// 2026-12-05, at the ZARIA.02 parrot: "parrot when rotating left and
/// right stuck for moment"). The parrot's own `A_RUN` is `BY_X
/// F=120 T=40 G=0,0`: its wings are fed by distance travelled, so a body
/// whose speed goes through zero draws a bird hanging in the air. Read
/// literally, the walk law braked the animal from its full 40 px/s back
/// through zero at every bound: 0.33 s of a stall, ~0.2 s of it below
/// half speed, at each end of its strip — the moment that was reported.
/// No record brakes a patrol: `F=` is the locomotion that starts a body
/// from its rest, and `bounds=` is the end of a walk, not an order to
/// stop. So an intent that points the other way mirrors the speed and the
/// authored `F=` governs from there — and the same law covers every
/// walker that turns, the rhino's 0.22 s of hang included. Pinned as the
/// speed law it is: once the animal is at speed, no tick of its patrol —
/// including the tick it turns on — is below half its authored `T=`.
#[test]
fn a_patrol_turn_never_brakes_the_body_through_zero() {
    let manifest = zaria02();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut animal = built_animal(&manifest, "PARROT");
    let lion = (world_height * 30.0, world_height * 30.0); // nowhere near it: this is its patrol
    let mut settled = false;
    let (mut slow, mut turns) = (0, 0);
    let mut prev_dir = animal.dir;
    for _ in 0..1_800 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        if animal.dir != 0.0 && prev_dir != 0.0 && animal.dir != prev_dir {
            turns += 1;
        }
        prev_dir = animal.dir;
        settled |= animal.speed_across.abs() >= animal.cap - 0.01;
        if settled
            && animal.phase == Phase::Alive
            && !animal.attacking
            && animal.dir != 0.0
            && animal.speed_across.abs() < animal.cap * 0.5
        {
            slow += 1;
        }
    }
    assert!(turns >= 2, "the run turned at both ends of the authored strip: {turns}");
    assert_eq!(slow, 0, "{slow} ticks of a patrolling bird below half its authored speed");
}

/// The picture authored inside an animal's own record is that animal's
/// — the rhino's armour. Read as a placement of its own, its numbers
/// put it at the world corner (20,29), 1700 px from the animal it
/// belongs to. This is the cooked half of that; the draw half is the
/// `--shot` check recorded in README.
#[test]
fn the_rhino_s_armour_is_authored_inside_the_rhino() {
    let manifest = zaria();
    let rhino = manifest.objects.iter().find(|object| object.kind == "NOSOROG").expect("ZARIA.01 places a rhino");
    let pics: Vec<(usize, &PlacedObject)> = attached_pictures(&manifest, rhino).collect();
    assert_eq!(pics.len(), 1, "and it carries exactly its own armour");
    let picture = pics[0].1;
    assert_eq!(
        (picture.pos.left, picture.pos.top),
        (rhino.pos.left + 20, rhino.pos.top + 29),
        "at the authored offset from the animal, not at the world corner"
    );
    assert_eq!(picture.attached_to, Some(rhino.pos), "and it says whose it is");
    assert_eq!(
        attached_pictures(&manifest, manifest.objects.iter().find(|object| object.kind == "SEP").unwrap()).count(),
        0,
        "a bird's carried body is ammunition, not a picture it leaves behind"
    );
    assert_eq!(
        manifest.objects.iter().filter(|object| object.attached_to.is_some()).count(),
        3,
        "one image and the two bodies the level's birds carry — nothing else re-parented"
    );
}
