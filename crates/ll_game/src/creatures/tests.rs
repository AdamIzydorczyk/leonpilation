use super::*;
use crate::attached_pictures;
use crate::creatures;
use crate::level_build;
use crate::lion::{LION_CONTACT_DAMAGE, PHYS_DT};
use crate::terrain::Terrain;
use crate::tunables::Tunables;
use ll_format::manifest::Ceiling;
use ll_format::manifest::Manifest;
use ll_format::manifest::{ObjectPhysics, PointI32};
use std::path::Path;

fn worm() -> PlacedObject {
    PlacedObject {
        kind: "LICHA".into(),
        pos: PointI32 { left: 120, top: 650 },
        raw: false,
        collision: Vec::new(),
        anims: vec![
            ObjectAnim {
                state: "A_RUN".into(),
                sheet: "licha_move".into(),
                frame: 0,
                mirrored: true, // authored "-n": stored facing left
                // Real authored walk rows: 4 px per frame, BY_X.
                timeline: (0..4).map(|frame_index| (frame_index as usize, 4, true)).collect(),
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: true,
                // As `LICHA3.MOV` writes it: the moving, biting and hurt
                // states are `SEMI_SOLID`; the death is not.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                transitions: vec![],
                physics: None,
            },
            ObjectAnim {
                state: "A_ATAK".into(),
                sheet: "licha_attack".into(),
                frame: 0,
                mirrored: true,
                // Real authored combat rows: 300 ms per frame, time-fed.
                timeline: vec![(0, 300, true), (1, 300, true)],
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: false,
                // As `LICHA3.MOV` writes it: the moving, biting and hurt
                // states are `SEMI_SOLID`; the death is not.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                transitions: vec![],
                physics: None,
            },
            ObjectAnim {
                state: "A_DOSTAL".into(),
                sheet: "licha_hit".into(),
                frame: 0,
                mirrored: true,
                // The real `LICHA.MOV` reaction: six rows of 200 ms.
                timeline: (0..6).map(|frame_index| (frame_index as usize, 200, true)).collect(),
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: false,
                // As `LICHA3.MOV` writes it: the moving, biting and hurt
                // states are `SEMI_SOLID`; the death is not.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                transitions: vec![],
                physics: None,
            },
            ObjectAnim {
                state: "A_DEAD".into(),
                sheet: "licha_death".into(),
                frame: 0,
                mirrored: true,
                // And its death: ten rows of 400 ms.
                timeline: (0..10).map(|frame_index| (frame_index as usize, 400, true)).collect(),
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: false,
                solid: None,
                gate: None,
                transitions: vec![],
                physics: None,
            },
        ],
        bounds: Some([100, 180]),
        scope: vec![20],
        damage: Some(15),
        energy: Some(20),
        power: None,
        sound: None,
        physics: Some(ObjectPhysics { accel: [100.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 100.0] }),
        group: None,
        attached_to: None,
        plane: None,
        params: vec![],
        lions_own: false,
    }
}

/// The rest frame's size — `(w, h)` is the picture the body and the
/// foot line are read from: h = 31 → spawn foot = 681, the authored
/// foot line.
const FRAME: (i32, i32) = (32, 31);

/// A bird's ledge above the path it overlooks, and the path.
fn perch() -> Terrain {
    Terrain::from_polylines(
        &[
            vec![PointI32 { left: 280, top: 450 }, PointI32 { left: 460, top: 450 }],
            vec![PointI32 { left: 0, top: 690 }, PointI32 { left: 2000, top: 690 }],
        ],
        760.0,
    )
}

/// The level's bird as `ZWIERZ1.DES` writes it: perched on a ledge
/// above the path, its `A_ATAK` arming its reach from its own rows
/// (`SEP.MOV`: `-5,400,ATC_ON … -10,400,ATC_OFF`), and a notice box
/// wide enough that the authored box alone would see a lion on the
/// path under it — which is exactly what the line law answers.
fn bird() -> PlacedObject {
    let mut object = worm();
    object.kind = "SEP".into();
    object.pos = PointI32 { left: 300, top: 419 }; // foot line at 450, on its perch
    object.bounds = Some([290, 440]);
    object.scope = vec![300];
    object.damage = Some(10);
    object.energy = Some(40);
    object.anims[1].timeline = (0..12).map(|frame_index| (frame_index as usize, 400, true)).collect();
    object.anims[1].atc = vec![(4, 9)];
    // `SEP.MOV`'s `[A_DEAD]` verbatim — `G=0,70`, eight rows that each
    // write `F 0,-70`, and a last row that says `GOTO_REL -3`: the
    // only animal death record on this level with an `F` word of its
    // own (the level saying this body is not standing any more) and
    // the only one that says which rows to repeat while it falls.
    object.anims[3].timeline = vec![
        (0, 100, true),
        (0, 500, true),
        (1, 600, true),
        (2, 600, true),
        (3, 600, true),
        (4, 600, true),
        (5, 600, true),
        (6, 600, true),
        (7, 500, true),
        (7, 100, true),
        (8, 400, true),
        (9, 400, true),
        (10, 400, true),
        (11, 400, true),
    ];
    object.anims[3].loops = vec![(13, 10)];
    object.anims[3].physics = Some(ObjectPhysics { accel: [0.0, 0.0], cap: [20.0, 30.0], gravity: [0.0, 70.0] });
    object.anims[3].launch = (1..=8).map(|row| (row, 0.0, -70.0)).collect();
    object
}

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

fn flat() -> Terrain {
    // The real ZARIA start ground sits at y≈681 for these placements
    // (`pos.top + rest-frame height`): spawn exactly on the surface.
    Terrain::from_polylines(&[vec![PointI32 { left: 0, top: 681 }, PointI32 { left: 900, top: 681 }]], 700.0)
}

fn spawn() -> Creature {
    Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).expect("worm is an actor")
}

#[test]
fn lands_on_the_terrain_and_patrols_inside_its_bounds() {
    let mut animal = spawn();
    let terrain = flat();
    let mut xs = vec![animal.centre];
    for _ in 0..600 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
        xs.push(animal.centre);
        assert!(animal.foot_line <= 681.0 + 0.01, "never sinks through the floor");
    }
    // Spawned right on the surface: it stays attached to it.
    assert!((animal.foot_line - 681.0).abs() < 0.01);
    assert!(animal.centre >= 100.0 - 0.01 && animal.centre <= 180.0 + 0.01, "stays in bounds: {}", animal.centre);
    assert!(xs.windows(2).any(|pair| pair[1] > pair[0]), "turns around at the near bound");
}

#[test]
fn chases_the_lion_once_inside_scope() {
    // scope=100 (like PAJAK): notice range wider than the attack
    // box, so a lion 50 px away is chased, not fought yet.
    let wide = PlacedObject { scope: vec![100], ..worm() };
    let mut animal = Creature::from_placed(0, &wide, FRAME, Tunables::default(), None, None).unwrap();
    let terrain = flat();
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0); // settle + patrol left
    }
    let before = animal.centre;
    let lion = (before + 50.0, 680.0);
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    }
    assert!(animal.centre > before, "chases toward the lion ({before} -> {})", animal.centre);
}

/// The rhinoceros' authored notice box is `[40, 150]`: a hundred and
/// fifty px up and down, forty px along the path — and forty px is
/// inside the box it strikes with (`ATTACK_BOX`), so read literally
/// it first notices a lion that is already hitting it. The
/// `accel: (180, 0)` its `A_RUN` carries, the hardest start of any
/// animal on the level, is never asked to do anything: a lion
/// walking at 180 px/s spends that forty px in a fifth of a second,
/// while the rhino's own horn comes out 1.2 s into its attack (rows
/// 3…7 of nine 400 ms rows). The engine floors the sideways half of
/// the box at the record's OWN other number — see `RHINO_NOTICE_PX`
/// — because a rhino is meant to be seen coming.
#[test]
fn a_rhino_notices_a_lion_the_other_end_of_its_strip_away() {
    let mut nos = worm();
    nos.kind = "NOSOROG".into();
    // The authored `scope=`, unchanged. The strip is wider here
    // than `NOS.MOV` writes only because `flat()`'s ground is.
    nos.bounds = Some([100, 400]);
    nos.scope = vec![40, 150];
    let terrain = flat();
    let mut animal =
        Creature::from_placed(0, &nos, FRAME, Tunables::default(), None, None).expect("the rhino is an actor");
    let from = animal.centre;
    let lion = (from + 110.0, 680.0);
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    }
    assert!(
        animal.centre > from + 20.0,
        "a lion 110 px along the ledge is met, not waited for: {from} → {}",
        animal.centre
    );
    assert_eq!(animal.facing, Facing::Right, "and it turned to face him");

    // The floor is the rhino's, not a general widening: the same
    // box written for a lizard, started the same way, at the same
    // lion, does not set out along the ledge.
    let mut object = worm();
    object.bounds = Some([100, 400]);
    object.scope = vec![40, 150];
    let mut lizard =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the lizard is an actor");
    let stood = lizard.centre;
    for _ in 0..120 {
        lizard.step(PHYS_DT, &terrain, (stood + 110.0, 680.0), LionStance::Standing, 700.0);
    }
    assert!(
        lizard.centre < animal.centre - 20.0,
        "a lizard keeps its own forty: {stood} → {} while the rhino \
         reached {}",
        lizard.centre,
        animal.centre
    );

    // And it is a floor, not a ceiling: a record that already asks
    // for more keeps the more.
    let wide = PlacedObject { scope: vec![300, 150], ..nos.clone() };
    let mut wide =
        Creature::from_placed(0, &wide, FRAME, Tunables::default(), None, None).expect("the rhino is an actor");
    let stood = wide.centre;
    for _ in 0..120 {
        wide.step(PHYS_DT, &terrain, (stood + 250.0, 680.0), LionStance::Standing, 700.0);
    }
    assert!(wide.centre > stood + 20.0, "an authored range wider than the floor is kept: {stood} → {}", wide.centre);
}

#[test]
fn attacks_when_the_lion_steps_into_the_box_then_ends() {
    let object = worm();
    let mut animal = spawn();
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 30.0, 680.0);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "inside the danger box: attack");

    let anim_i = animal.current_frame(&object).0;
    assert_eq!(object.anims[anim_i].state, "A_ATAK", "attack state drives the art");

    // The lion stays in the box: the attack is time-bounded (its
    // authored durations) and ends before any re-trigger.
    let mut ended = false;
    for _ in 0..(600 + 30) {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        ended |= !animal.attacking;
        if ended {
            break;
        }
    }
    assert!(ended, "the attack state is time-bounded");
}

/// One started attack puts ONE blow on the lion — the law
/// `hit_by_lion` keeps for his swings, this way round. His own
/// grace was the only thing standing between two bites of the
/// SAME attack: this level's spiders and bird carry strike windows
/// longer than his reaction, so the same attack landed on him
/// again the moment that grace ended ("spiders and sep can do
/// double hit", the user, 2026-11-30). The bite is spent when it
/// LANDS — a window wholly swallowed by his grace spends nothing,
/// exactly like the per-swing id it mirrors.
#[test]
fn one_started_attack_puts_one_blow_on_the_lion() {
    let mut animal = spawn();
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 30.0, 680.0);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "inside the danger box: attack");
    assert!(!animal.lion_bitten(), "a started attack may put its blow out");

    // The first landing spends it. The rest of that window, with
    // the lion STILL in the box, has no second one.
    animal.note_lion_bite();
    let mut still_open = true;
    while still_open {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        still_open = animal.attacking;
        if still_open {
            assert!(animal.lion_bitten(), "one attack, one blow — the window is not a clock");
        }
    }
    // A NEW attack asks again: its blow comes armed.
    let mut next = false;
    for _ in 0..1_200 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        if animal.attacking {
            next = !animal.lion_bitten();
            break;
        }
    }
    assert!(next, "the next attack re-arms the blow");
}

/// …and an animal whose record writes `damage=` but carries no
/// attack state — every `RYBA` in this level's lake — has no rows
/// at all to spend its bite in. Its body is what meets the lion;
/// the lion's own grace after a hit is what keeps that to one bite
/// per touch. ENGINE LAW, named in `Creature::bites_on_contact`.
#[test]
fn an_animal_with_no_attack_rows_bites_with_its_body() {
    let mut fish = worm();
    fish.kind = "RYBA".into();
    fish.anims.retain(|anim| anim.state != "A_ATAK");
    fish.damage = Some(20);
    let animal = Creature::from_placed(0, &fish, FRAME, Tunables::default(), None, None).expect("a fish is an actor");
    assert_eq!(animal.attack_damage(), 20.0, "the authored bite is loaded");
    assert!(animal.bites_on_contact(), "and its body is the only thing that can pay it");

    // The worm that DOES have `A_ATAK` is not met that way: its
    // bite belongs to the strike of its rows, and the rows say when
    // the body counts.
    let mut animal = spawn();
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    assert!(!animal.bites_on_contact(), "rows exist, so the rows decide");
    animal.step(PHYS_DT, &terrain, (animal.centre + 30.0, 680.0), LionStance::Standing, 700.0);
    assert!(animal.attacking, "its own state answers the lion");
    assert!(
        !animal.striking() && !animal.bites_on_contact(),
        "and its wind-up bites nobody — that is the old rule, kept"
    );
}

/// The notice range this level authors (`scope=40`) is smaller than
/// the reach that starts a swing, so an animal can be biting a lion
/// it has not noticed — and then its rows played facing wherever its
/// patrol happened to be going: art turned away from the creature
/// whose energy it was taking. The first row of its own attack state
/// aims it, and `current_frame` is what the draw reads.
#[test]
fn its_attack_turns_to_face_the_lion_it_is_biting() {
    let narrow = PlacedObject { scope: vec![10], ..worm() };
    let mut animal =
        Creature::from_placed(0, &narrow, FRAME, Tunables::default(), None, None).expect("worm is an actor");
    let terrain = flat();
    for _ in 0..400 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
        if animal.facing == Facing::Left {
            break;
        }
    }
    assert_eq!(animal.facing, Facing::Left, "its patrol is walking left");
    // Just outside the notice range, inside the reach.
    let lion = (animal.centre + 24.0, animal.foot_line);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "the reach still starts the attack");
    assert_eq!(animal.facing, Facing::Right, "and the attack aims at him");
    let (_, _, mirrored) = animal.current_frame(&narrow);
    assert!(mirrored, "the attack art is drawn facing him");
}

#[test]
fn its_bite_is_out_at_the_strike_of_its_rows_not_the_first_one() {
    // Startup, active, recovery: the shape every 2D action game
    // gives an attack, and this engine's law ONLY for a state that
    // arms no window of its own — which this fixture does not
    // (see `STRIKE_START`, and `its_bite_is_open_where_its_own_rows
    // _arm_it` for an animal whose rows do arm one). A touch during
    // the wind-up or the pull-back is an animal standing with its
    // mouth open.
    let mut animal = spawn();
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 30.0, 680.0);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "inside the danger box: the state is up");
    assert!(!animal.striking(), "its first row is the wind-up");

    let mut bit = false;
    for _ in 0..17 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        bit |= animal.striking();
    }
    assert!(bit, "the middle of the state is the blow");
    assert!(animal.attacking, "and the state is still running");
    assert!(!animal.striking(), "its last rows are the pull-back");
}

#[test]
fn its_bite_is_open_where_its_own_rows_arm_it() {
    // The spider's `[A_ATAK]` (`PAJAKZ.MOV`): twelve rows of 400 ms,
    // the bite armed at `-7,400,ATC_ON` and let go at
    // `-12,400,ATC_OFF`, its last row. The rows play at the ÷4 row
    // clock their art plays at, so the hit is out 0.60 s into a
    // 1.20 s state — the whole last half of it, which is where the
    // web draws its fangs. The shape this engine guessed instead
    // (0.4…0.8) opened the hit at 0.48 s, before the art was out,
    // and shut it at 0.96 s, while the spider's bite was still in
    // the air. That is the desync: the lion was hurt first and saw
    // the attack afterwards.
    let mut spider = worm();
    spider.kind = "PAJAK".into();
    spider.anims[1].sheet = "pajak_0002".into();
    spider.anims[1].timeline = (0..12).map(|frame_index| (frame_index as usize, 400, true)).collect();
    spider.anims[1].atc = vec![(6, 11)];
    let mut animal =
        Creature::from_placed(0, &spider, FRAME, Tunables::default(), None, None).expect("the spider is an actor");
    assert_eq!(animal.strike_at, Some((0.6, 1.2)), "rows 6…11 of twelve, in the seconds its own state runs them");

    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 30.0, 680.0);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "inside its reach: the state is up");

    for _ in 0..66 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    }
    assert!(
        animal.attacking && !animal.striking(),
        "0.55 s in: the old shape would have bitten here, and the \
         spider has not armed anim blow yet"
    );
    for _ in 0..8 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    }
    assert!(
        animal.striking(),
        "0.62 s in: its `ATC_ON` row is reached, the art has its fangs \
         out, and only now does the hit land"
    );
}

/// What an animal sounds like is its state's own word: `sample=` names
/// a row of the level's list and `smpauto` on one of the state's rows
/// says WHERE in the state it is asked. The level's animals do not
/// agree with each other: `[A_ATAK]` of `SEP.MOV` writes the word on
/// the same row that arms `ATC_ON`, while `PAJAKZ.MOV` writes it on
/// its first row a whole wind-up before its bite. Both are the level,
/// and one state asks once.
#[test]
fn an_animal_asks_for_its_sound_at_the_row_its_own_state_writes() {
    let mut sep = worm();
    sep.kind = "SEP".into();
    sep.anims[1].timeline = (0..12).map(|frame_index| (frame_index as usize, 400, true)).collect();
    sep.anims[1].atc = vec![(4, 9)];
    sep.anims[1].sound = Some((21, vec![4]));
    let mut animal =
        Creature::from_placed(0, &sep, FRAME, Tunables::default(), None, None).expect("the vulture is an actor");
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 30.0, 680.0);
    let mut asked = Vec::new();
    for tick in 0..120_u32 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        if let Some(row) = animal.just_asked() {
            asked.push((tick, row));
        }
    }
    assert_eq!(asked.len(), 1, "one state, one ask — not one per tick");
    let (tick, row) = asked[0];
    assert_eq!(row, 21, "row 21 is `sepat`, the row its header names");
    let at = f64::from(tick) * f64::from(PHYS_DT);
    assert!(
        (0.4..0.55).contains(&at),
        "asked from the fifth of twelve 400 ms rows, the row its own \
         `ATC_ON` arms: tick {tick} is {at:.2} sheet in"
    );
}

/// …and the case the ear was asked about, twice. `PAJAKZ.MOV` writes
/// `smpauto` on its FIRST row and arms its bite at row 6, so taken
/// as written the hiss runs through the whole wind-up. Asked whether
/// the record outranks the moment, the ear answered NO
/// (2026-11-30): the ATTACK word is asked at the LATER of the row
/// written and the row that opens the reach — heard exactly as the
/// spider strikes, riding its own animation. The BITE stays at row
/// 6 (`strike_rows`), and now the word rides it.
#[test]
fn an_ask_written_before_its_bite_is_caught_up_to_the_bite() {
    let mut spider = worm();
    spider.kind = "PAJAK".into();
    spider.anims[1].timeline = (0..12).map(|frame_index| (frame_index as usize, 400, true)).collect();
    spider.anims[1].atc = vec![(6, 11)];
    spider.anims[1].sound = Some((15, vec![0]));
    let mut animal =
        Creature::from_placed(0, &spider, FRAME, Tunables::default(), None, None).expect("the spider is an actor");
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 30.0, 680.0);
    let mut asked = Vec::new();
    let mut bite_at = None;
    for tick in 0..120_u32 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        if let Some(row) = animal.just_asked() {
            asked.push((tick, row));
        }
        if animal.striking() && bite_at.is_none() {
            bite_at = Some(tick);
        }
    }
    assert_eq!(asked.len(), 1, "one attack, one ask");
    let (tick, row) = asked[0];
    assert_eq!(row, 15, "`pajakat`, the row its `[A_ATAK]` names");
    let bite = bite_at.expect("the spider does bite, at its own rows");
    assert_eq!(
        tick, bite,
        "the hiss is caught up to the strike: asked at tick {tick}, the \
         very tick the bite opens at — not anim whole wind-up early"
    );
}

/// The other half of the census: being hit and dying are SEPARATE
/// states with separate rows. `[A_DOSTAL] sample=11` of `NOS.MOV` is
/// asked from its first row — the rhino bellows as soon as the blow
/// lands — and its `[A_DEAD] sample=23` four rows into dying. Before
/// this, being hit made no sound at all: the level had said so in
/// 1993 and nothing read it.
#[test]
fn being_hit_has_its_own_state_and_its_own_sound() {
    let mut nos = worm();
    nos.kind = "NOSOROG".into();
    nos.anims[2].timeline = (0..11).map(|frame_index| (frame_index as usize, 400, true)).collect();
    nos.anims[2].sound = Some((11, vec![0]));
    nos.anims[3].timeline = (0..17).map(|frame_index| (frame_index as usize, 400, true)).collect();
    nos.anims[3].sound = Some((23, vec![4]));
    let mut animal =
        Creature::from_placed(0, &nos, FRAME, Tunables::default(), None, None).expect("the rhino is an actor");
    let terrain = flat();
    let far = (animal.centre + 400.0, animal.foot_line);
    animal.hit_by_lion(1, 5.0, LionBlow::Blade);
    assert_eq!(animal.phase(), Phase::Hit);
    animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
    assert_eq!(animal.just_asked(), Some(11), "asked on the first row of being hit");
    assert_eq!(animal.just_asked(), None, "once");
    // Its last life: the death state asks its own row, four in.
    // A window stands between the blows — exactly the reaction's
    // own rows, blink and immunity together (the lion's law too,
    // `Lion::hit_from`): step it out, and the second swing reaches.
    while animal.blinking() {
        animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
    }
    assert!(animal.hit_by_lion(2, 1_000.0, LionBlow::Blade), "the window is over: it lands");
    assert_eq!(animal.phase(), Phase::Dying);
    let mut asked = None;
    for tick in 0..60_u32 {
        animal.step(PHYS_DT, &terrain, far, LionStance::Standing, 700.0);
        if let Some(row) = animal.just_asked() {
            assert!(asked.is_none(), "one ask per state");
            asked = Some((tick, row));
        }
    }
    let (tick, row) = asked.expect("its death asks too");
    assert_eq!(row, 23, "`nosode`, the row its `[A_DEAD]` names");
    let at = f64::from(tick) * f64::from(PHYS_DT);
    assert!((0.4..0.55).contains(&at), "four rows of 400 ms in: {at:.2} s");
}

/// An animal the level gave no `sample=` to is silent, and that is the
/// level's silence: ZARIA.01's `SEP.MOV` writes no `A_DEAD` sound at
/// all, so its vultures die without a sound while a rhino roars.
#[test]
fn an_animal_the_level_says_nothing_about_makes_nothing() {
    let mut sep = worm();
    sep.kind = "SEP".into();
    sep.anims[3].timeline = (0..17).map(|frame_index| (frame_index as usize, 400, true)).collect();
    sep.anims[3].sound = None;
    let mut animal =
        Creature::from_placed(0, &sep, FRAME, Tunables::default(), None, None).expect("the vulture is an actor");
    let terrain = flat();
    animal.hit_by_lion(1, 1_000.0, LionBlow::Blade);
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (animal.centre + 400.0, animal.foot_line), LionStance::Standing, 700.0);
        assert_eq!(animal.just_asked(), None, "no word, no sound");
    }
}

/// A WORD WRITTEN ON A ROW OF A STATE THAT ONLY RUNS IS ASKED AT THAT ROW, AND
/// IT IS NOT AN EVENT (`Creature::advance_playback`, `Creature::row_word`; the
/// law: `docs/engine-conventions.md`, §A STATE'S ROW WORD IS ASKED AT THE ROW
/// ITS RECORD NAMES IT). The three tests above are an animal talking about a
/// thing happening to it — `[A_ATAK]`, `[A_DOSTAL]`, `[A_DEAD]`. RAN.01's two
/// flocks write the same kind of word on a row of a state that merely runs:
/// `[GPTAK_RA] [A_RUN] sample=1`, `smpauto` on row 1, `ptactwo.wav` — and the
/// same shape is in every other bundle staged here (the frog of kara-07 writes
/// it on `[A_RUN]` rows 6 and 20, the seagull of ena-03 on `[A_RUN]` row 0 and
/// 15, the cobra of kadmar-07 and the crocodile of zaria-02 on `[A_RUN]` with
/// no row named, which is their first row). Nothing asked any of them: the bird
/// that flies had no call. Asked here, on the state's own row clock, it is
/// asked once per row REACHED — never once per tick — and in a slot apart from
/// the event slot, because a running state reaching one of its own rows is not
/// something that happened to the lion (`Sound::play_row_word`'s one-voice law
/// and the reason for it are stated there).
#[test]
fn a_state_that_only_runs_asks_its_word_at_the_row_it_reaches() {
    // `GPTAK_RA`'s shape: a flying animal's `[A_RUN]` is time-fed — it has no
    // distance of its own to feed a stride — six rows of 200 ms at the ÷4 row
    // clock, so one round of it is 0.30 s of this engine's time and its second
    // row begins 0.05 s in.
    let placed = || {
        let mut flock = worm();
        flock.kind = "GPTAK_RA".into();
        flock.anims[0].timeline = (0..6).map(|frame_index| (frame_index as usize, 200, true)).collect();
        flock.anims[0].by_x = false;
        flock.anims[0].sound = Some((1, vec![1]));
        flock
    };
    let object = placed();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the bird is an actor");
    let terrain = flat();
    let mut asked: Vec<u32> = Vec::new();
    let mut reached_row_1: Vec<u32> = Vec::new();
    let mut was_on_row_1 = false;
    for tick in 0..80_u32 {
        animal.step(PHYS_DT, &terrain, (5_000.0, 680.0), LionStance::Standing, 700.0);
        animal.advance_playback(&object, PHYS_DT);
        assert_eq!(animal.just_asked(), None, "a state reaching its own row is no event for the lion");
        // What the state's OWN row clock reached this tick, next to what it
        // asked: the picture and the word have to be at the same row.
        let on_row_1 = animal.its_rows_picture(&object).1 == 1;
        if on_row_1 && !was_on_row_1 {
            reached_row_1.push(tick);
        }
        was_on_row_1 = on_row_1;
        if let Some(row) = animal.just_asked_row_word() {
            assert_eq!(row, 1, "row 1 of the level's list is `ptactwo`, the row its record names");
            asked.push(tick);
        }
    }
    assert!(!asked.is_empty(), "the flock's call is asked at all");
    assert_eq!(
        asked, reached_row_1,
        "asked at the very tick its row is DRAWN at, once per crossing — never a \
         row early or late, never once per tick"
    );
    assert!(asked.len() >= 3, "and it comes round with the state: {asked:?}");
    let cycle = (0.30 / f64::from(PHYS_DT)).round() as u32;
    for pair in asked.windows(2) {
        let gap = pair[1] - pair[0];
        assert!(gap.abs_diff(cycle) <= 1, "the word comes round with its state: {gap} ticks, the cycle is {cycle}");
    }
}

#[test]
fn mirror_flag_tracks_facing_against_the_authored_sign() {
    let object = worm();
    let mut animal = spawn();
    let terrain = flat();
    animal.advance_playback(&object, 0.05);
    let (_, _, mirrored_left) = animal.current_frame(&object);
    assert!(!mirrored_left, "'-n' art is the natural left-facing pose: draws unflipped left");
    for _ in 0..300 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0); // hit the bound, turn right
    }
    assert_eq!(animal.facing, Facing::Right);
    let (_, _, mirrored_right) = animal.current_frame(&object);
    assert!(mirrored_right, "facing right flips it");
}

#[test]
fn walk_animation_is_fed_by_distance_not_time() {
    let object = worm();
    let mut animal = spawn();
    // Time passes but nothing moved: a BY_X state holds its pose
    // (this is what made worms buzz at 36 ms/cycles before).
    for _ in 0..10 {
        animal.advance_playback(&object, 1.0);
    }
    assert_eq!(animal.current_frame(&object).1, 0, "a standing creature holds its pose");
    // The travelled-px accumulator drives the frames: 4 px each,
    // 12 px lands on the fourth entry.
    animal.moved = 12.0;
    animal.advance_playback(&object, 0.0);
    assert_eq!(animal.current_frame(&object).1, 3);
    // And the physics step accumulates travel into it.
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    assert!(animal.moved > 4.0, "steps accumulate travelled px");
}

#[test]
fn a_swimmer_at_its_post_walks_its_own_art_rows() {
    // THE SECOND FEED, ASKED OF THE BODY IT WAS ADDED FOR: a water
    // animal the level stands at a post — no authored strip, so the
    // engine holds it at its placed spot and it accumulates no
    // distance — still runs the locomotion art its records wrote. The
    // owner's word at this level's sea (2026-12-15, docs/JOURNAL.md):
    // the fish show no animation but a slide. The worm above keeps the
    // distance law; this is the water-life exception, and it is scoped
    // to the swimmer alone.
    let mut fish = worm();
    fish.kind = "RYBA".into();
    fish.bounds = None; // its post: the engine stands it at (120, 650)
    let object = fish;
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("a fish is an actor");
    assert_eq!(animal.bounds, (120.0, 120.0), "no strip, one post");
    let mut seen = Vec::new();
    for _ in 0..120 {
        animal.advance_playback(&object, PHYS_DT);
        seen.push(animal.current_frame(&object).1);
    }
    assert_eq!(animal.moved, 0.0, "it never left its post");
    let distinct: std::collections::BTreeSet<usize> = seen.iter().copied().collect();
    assert!(distinct.len() >= 3 && seen.last() != Some(&0), "two seconds at its post walks its rows: {seen:?}");
}

#[test]
fn zero_gravity_scripts_keep_their_authored_height() {
    let object = PlacedObject {
        physics: Some(ObjectPhysics { accel: [100.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 0.0] }),
        ..worm()
    };
    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).unwrap();
    let terrain = flat();
    for _ in 0..300 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    assert!((animal.foot_line - 681.0).abs() < 0.01, "G=0 means no falling");
}

#[test]
fn statics_and_props_are_not_actors() {
    let statics = [
        PlacedObject { bounds: None, ..worm() },
        PlacedObject { physics: None, ..worm() },
        PlacedObject { raw: true, ..worm() },
    ];
    for object in &statics {
        assert!(!is_actor(object, None, None));
        assert!(Creature::from_placed(0, object, FRAME, Tunables::default(), None, None).is_none());
    }
}

/// The ZARIA.02 sentry, as its records write it: `SNAKE.MOV`
/// `[A_RUN]` is `BY_TIME F=0,0 T=0,0` — a station-keeping coil, 11
/// rows at 400 ms — and `[A_ATAK]` arms `ATC_ON` on row 4 and
/// `ATC_OFF` on row 8 of ten 200…400 ms rows. `ZWIERZ2.DES` gives it
/// `scope=100`, `energy=60`, `damage=10`, and degenerate
/// `bounds=1190,1190`: its post, not a strip.
fn sentry() -> PlacedObject {
    let mut snake = worm();
    snake.kind = "SNAKE".into();
    snake.pos = PointI32 { left: 1190, top: 650 };
    // The authored physics: `F=0,0 T=0,0 G=0,100` — no locomotion.
    snake.physics = Some(ObjectPhysics { accel: [0.0, 0.0], cap: [0.0, 0.0], gravity: [0.0, 100.0] });
    snake.bounds = Some([1190, 1190]);
    snake.scope = vec![100];
    snake.damage = Some(10);
    snake.energy = Some(60);
    // The authored strike window: rows 4…8 (0-based 3…7) of a
    // ten-row state.
    if let Some(atak) = snake.anims.iter_mut().find(|anim| anim.state == "A_ATAK") {
        atak.timeline = (0..10).map(|frame_index| (frame_index as usize, 400, true)).collect();
        atak.atc = vec![(3, 7)];
    }
    snake
}

/// The census found the engine's one missing animal shape (the ZARIA.02
/// census, docs/roadmap/v0.3-0.9.md): `is_actor` asked what a body can
/// WALK, and a sentry walks nothing — yet its record notices at 100 px,
/// arms a strike out of its own rows, answers being hit, and dies. The
/// invariants put what the game does at the controls above a literal
/// reading of a record's physics: an idle prop that cannot bite when
/// the lion steps into the window it armed is the contradiction, and
/// the sentry is what its record and the film both show (coiled, still,
/// striking only what comes to it).
#[test]
fn a_still_sentry_is_an_animal_and_keeps_its_post() {
    let object = sentry();
    assert!(is_actor(&object, None, None), "a record that arms a strike out of its own rows is an animal");
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the sentry is an actor");
    let terrain = flat();
    let (post, foot) = (animal.centre, animal.foot_line);
    for _ in 0..600 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
        assert_eq!(animal.centre, post, "the coil does not travel");
    }
    assert!((foot - 681.0).abs() < 0.01, "and it stands on the ground it was placed on");
}

/// RAN.01's vulture, as its records write it: `ptaki.des` places
/// `SEP_RAN,dummy,sep_old.mov,14800,230` with `damage=20` and no box;
/// `sep_old.mov` sits (`[A_STAY] F=110,0 T=40,10 DANGER`) and takes to
/// the air through states named in the flight word. The level's sky is
/// the span its `sufity=` record authors — `ran.suf` covers 20..28820
/// (the RAN.01 census answer 4: the medium is its bounds, the same
/// thing the pond already gives a swimmer; the engine invents no
/// patrol of its own).
fn vulture() -> PlacedObject {
    let mut bird = worm();
    bird.kind = "SEP_RAN".into();
    bird.pos = PointI32 { left: 14800, top: 230 };
    bird.bounds = None;
    bird.physics = Some(ObjectPhysics { accel: [110.0, 0.0], cap: [40.0, 10.0], gravity: [0.0, 0.0] });
    bird.damage = Some(20);
    // `sep_old.mov` has no strike window: it sits and takes to the air.
    if let Some(run) = bird.anims.iter_mut().find(|anim| anim.state == "A_RUN") {
        run.state = "A_STAY".into();
    }
    if let Some(atak) = bird.anims.iter_mut().find(|anim| anim.state == "A_ATAK") {
        atak.state = "A_FLY_L".into();
        atak.atc = Vec::new();
    }
    bird
}

/// The air answer, by shape: the body's OWN script speaks flight (a
/// state named in the flight word — the same script grammar the engine
/// already reads for running, striking and dying; no kind word is
/// asked). Without the level's sky it gets no bounds, because the
/// engine does not invent a medium a record never wrote.
#[test]
fn a_flying_body_without_a_box_belongs_to_the_air_the_level_authors() {
    let object = vulture();
    assert!(!is_actor(&object, None, None), "no box and no authored sky: still drawn at its post, as it was");
    let air = Some([20, 28820]);
    assert!(
        is_actor(&object, air, None),
        "the air the level's `sufity=` spans is its medium, as the pond is a swimmer's"
    );
    let animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), air, None).expect("the vulture is an animal");
    assert_eq!(animal.bounds, (20.0, 28820.0), "the patrol is the sky, not a strip of the engine's making");
    // A body whose script says nothing of flight is not handed the air:
    // the same placement, its flight state renamed back to a turning
    // state, stays a drawn prop.
    let mut walker = vulture();
    if let Some(fly) = walker.anims.iter_mut().find(|anim| anim.state == "A_FLY_L") {
        fly.state = "A_TURN".into();
    }
    assert!(!is_actor(&walker, air, None), "flight is the script's word, not the absence of a box");
    assert!(Creature::from_placed(0, &walker, FRAME, Tunables::default(), air, None).is_none());
}

/// RAN.01's birds, as `ptaki.des` GENERATES them: a `GEN_RAN` header
/// (`x_start=0, x_end=12250`, `time_no_move`, `time_relax`, `time_rand`,
/// `offset`, `direction` — fields nothing downstream of the cook reads,
/// the film reading §C2) over a member `GPTAK_RA,ptak1.mov` with
/// `damage=20` and physics `T=5,5 G=20,0`. THE FLOCK STREAM (the user,
/// 2026-12-07, eighth word): these birds cross the view WEST at
/// `FLOCK_BIRD_SPEED` — a stated 5 px/s is a bird that stays in place,
/// which is what that word refused, and the constant cites it — they are
/// gone past its left edge, and their next pass is drawn, not scheduled.
/// The push (the stated 20), the height, the damage and the states stay
/// the record's.
fn generator_bird() -> PlacedObject {
    let mut bird = worm();
    bird.kind = "GPTAK_RA".into();
    bird.pos = PointI32 { left: 60, top: 200 };
    bird.bounds = Some([0, 12250]);
    bird.physics = Some(ObjectPhysics { accel: [0.0, 0.0], cap: [5.0, 5.0], gravity: [20.0, 0.0] });
    bird.damage = Some(20);
    // …and the generator's word for how far off it ACTS. Every member of
    // `ptaki.des` writes `attack_dist=150` and no `scope=` at all — the
    // shipped manifest says so, and roadmap §C2 names both among the
    // fields the cook drops. The tenth word asked that distance to run
    // (2026-12-07), and `FLOCK_NOTICE_PX` carries it, cited.
    bird.scope = Vec::new();
    bird
}

/// THE EAGLE OF THE FLOCK — the same member, with the art the level's
/// own list named apart: `ptaki.des` gives this one `orzel.mov`, and its
/// sheets arrive as `gptak_ra_orzel1`/`_orzel2`. That name is the only
/// thing that separates it; the engine asks its art, never a kind list.
fn eagle_bird() -> PlacedObject {
    let mut bird = generator_bird();
    bird.anims[0].sheet = "gptak_ra_orzel2".into();
    bird.anims[1].sheet = "gptak_ra_orzel1".into();
    // Mirrors the baked record exactly (ran-01's manifest): `A_RUN1`
    // sits between the two, on `gptak_ra_orzel1` — the straight
    // flight of the hunt's second phase (the twenty-fifth word).
    let mut run1 = bird.anims[0].clone();
    run1.state = "A_RUN1".into();
    run1.sheet = "gptak_ra_orzel1".into();
    bird.anims.insert(1, run1);
    bird
}

/// The flow call as `World::step_bodies` asks it: before the step, at
/// this frame's edges, from this run's numbers and chance. A test that
/// drives the stream keeps ONE `FlockDraw` for its run, exactly as the
/// world does.
fn flow(flock: &mut [Creature], view: (f32, f32), draw: &mut creatures::FlockDraw) {
    let (left, right) = view;
    creatures::keep_the_flock_in_the_view(
        flock,
        (left, right, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &Tunables::default(),
        draw,
    );
}

#[test]
fn the_generators_bird_flys_west_and_holds_its_course_to_the_strips_end() {
    let object = generator_bird();
    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    let terrain = flat();
    assert!(animal.centre <= 60.0, "born at the group's entry line");
    let start = animal.centre;
    // A second of the drive: WEST. Not at the stated 5 — that is the cap
    // this engine cites and overrides (`FLOCK_BIRD_SPEED`); the walk may
    // not pass the named speed.
    let (cap, mut furthest_west) = (Tunables::default().flock_bird_speed, start);
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, (29_000.0, 680.0), LionStance::Standing, 20_000.0);
        assert!(animal.centre <= furthest_west + 0.001, "it never turns: {} after {}", animal.centre, furthest_west);
        furthest_west = furthest_west.min(animal.centre);
    }
    assert!(animal.centre < start - 2.0, "flies LEFT into the oncoming balloon: {} -> {}", start, animal.centre);
    assert!(start - animal.centre <= cap + 1.0, "never faster than the named {}: {}", cap, start - animal.centre);
    // The strip's west end is NOT a turn and not a re-arm: the walk holds
    // its course and stops there, and the next pass is the stream's to
    // place. (An earlier reading had the walk wind itself to the far end
    // — a placement looping on a beat, which the user's eighth word
    // refused: "all birds stay in place".)
    for _ in 0..2_000 {
        animal.step(PHYS_DT, &terrain, (29_000.0, 680.0), LionStance::Standing, 20_000.0);
    }
    assert!(animal.centre.abs() < 1.0, "held at the strip's west end, waiting for the stream: {}", animal.centre);
    // And it holds its authored height — the `G` it states is sideways.
    assert!((animal.foot_line - animal.spawn.1).abs() < 0.01, "a flying shape, not a falling one");
}

/// THE FLOCK IS AN OBSTACLE STREAM (the user, 2026-12-07, at the level's
/// end: "all birds stay in place, should be as obstacles along the way
/// randomly appears from right edge of screen and fly to left edge").
/// Asked against a STATIONARY view — the case the earlier reading could
/// not answer: at the members' stated 5 px/s a bird only moved because
/// the camera was carrying the meeting, and what the user watched was a
/// sky of birds that stayed in place. Here the view never moves, and
/// still every bird: waits out of sight behind the right edge for a
/// drawn time (`FLOCK_RETURN_SECONDS` + a random span, each bird's own
/// draw from the run's seeded chance), flies IN from behind that edge,
/// crosses the whole picture west, and leaves past the left edge for its
/// next draw.
///
/// THIS IS THE BIRD WITH NO STRIP OF ITS OWN. A bird whose generator
/// authored a strip streams inside it and no further — the same day's
/// other word ("after crown before stage with colorfoul lava birds
/// should stop appears"), which is RAN.01's own `x_start`/`x_end`
/// written down: `the_generators_bird_flys_the_view_inside_the_strip_its_record_authored`.
#[test]
fn the_flock_streams_in_from_the_right_edge_after_drawn_waits() {
    let object = generator_bird();
    // NO STRIP OF ITS OWN: the same record with its `GEN_RAN` block's
    // `x_start`/`x_end` taken back out, which is what a level that
    // generated birds without them hands the engine. The view owns both
    // ends of that flight, and the stream's chance owns when.
    let mut flock = (0..5)
        .map(|rank| {
            Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None)
                .expect("the generator bird is an actor")
        })
        .collect::<Vec<_>>();
    for bird in &mut flock {
        bird.authored_bounds = None;
    }
    let terrain = flat();
    // A still view: nothing is carrying the meeting, so every bit of the
    // flight is the bird's own.
    let view = (10_000.0f32, 11_700.0f32);
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(0));
    flow(&mut flock, view, &mut draw);
    // THE WAIT IS DRAWN, NOT SCHEDULED: every bird's first wait is a
    // different number in the authored range. (The birds sit at one
    // shared authored post — (200,200) at RAN.01 — and nothing else
    // about them differs by rank; the draws are what make five birds a
    // stream instead of one flock arriving on a beat.)
    let waits: Vec<f32> = flock.iter().map(|bird| bird.flock_wait).collect();
    for wait in &waits {
        assert!(
            (props.flock_return_seconds - PHYS_DT..=props.flock_return_seconds + props.flock_return_rand_seconds)
                .contains(wait),
            "a wait in the authored range: {wait}"
        );
    }
    let mut distinct = waits.clone();
    distinct.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for pair in distinct.windows(2) {
        assert!(pair[1] - pair[0] > 0.1, "no shared rhythm: every bird drew its own wait: {waits:?}");
    }
    // Out of sight while it waits: a waiting bird sits behind the right
    // edge, never trailing past the left one.
    let body = 2.0 * flock[0].half_width + 8.0;
    assert!(flock.iter().all(|bird| (bird.centre - (view.1 + body)).abs() < 0.01), "parked behind the right edge");
    // And the stream runs: watch the birds cross. Each pass leaves the
    // picture at the left edge and comes in behind the right one no
    // sooner than the shortest wait and no later than the longest.
    let (mut crossings, mut min_gap, mut max_gap) = (0, f32::MAX, 0.0f32);
    let mut in_view = [false; 5];
    let mut left_at = [None; 5];
    for tick in 0..8_000 {
        flow(&mut flock, view, &mut draw);
        for bird in &mut flock {
            bird.step(PHYS_DT, &terrain, (10_000.0, 200.0), LionStance::Standing, 700.0);
        }
        for (rank, bird) in flock.iter().enumerate() {
            let now = (tick as f32) * PHYS_DT;
            let there = bird.centre > view.0 && bird.centre < view.1;
            if there {
                // A drawn line is FLOWN, not jumped: through a pass the
                // bird holds the line drawn for it — the walk of a
                // flying shape never moves its height by itself.
                assert!(
                    (bird.foot_line - bird.flock_line).abs() < 0.01,
                    "bird {rank} left its drawn line mid-pass: {} vs {}",
                    bird.foot_line,
                    bird.flock_line
                );
            }
            if there && !in_view[rank] {
                if let Some(left) = left_at[rank] {
                    let gap = now - left;
                    assert!(
                        gap >= props.flock_return_seconds - 0.2
                            && gap
                                <= props.flock_return_seconds
                                    + props.flock_return_rand_seconds
                                    + body / props.flock_bird_speed
                                    + 0.2,
                        "bird {rank} flew in {gap} s after leaving the left edge — outside the drawn range"
                    );
                    min_gap = min_gap.min(gap);
                    max_gap = max_gap.max(gap);
                    crossings += 1;
                }
                in_view[rank] = true;
            }
            if in_view[rank] && bird.centre <= view.0 {
                left_at[rank] = Some(now);
                in_view[rank] = false;
            }
            assert!(
                bird.centre >= view.0 - body - 0.01,
                "a bird never sits west of the picture's edge: {}",
                bird.centre
            );
        }
    }
    assert!(crossings >= 3, "the stream runs again and again, it is not one pass: {crossings} crossings");
    assert!(max_gap - min_gap > 1.0, "the gaps differ — a drawn stream, not a beat: {min_gap} .. {max_gap}");
    // And a crossing is a FLIGHT: "fly to left edge". A bird in the
    // picture, at the state the stream hands it, covers the named speed
    // in a second — not the stated 5 px/s, which is what "stays in
    // place" meant.
    let bird = &mut flock[0];
    bird.centre = view.1 - 50.0;
    bird.speed_across = -props.flock_bird_speed;
    bird.flock_wait = 0.0;
    let was = bird.centre;
    for _ in 0..120 {
        bird.step(PHYS_DT, &terrain, (10_000.0, 200.0), LionStance::Standing, 700.0);
    }
    assert!(
        was - bird.centre > props.flock_bird_speed * 0.9,
        "a crossing is a flight, not a crawl: {}",
        was - bird.centre
    );
}

/// THE AREA IS DRAWN TOO (the user, 2026-12-07, ninth word on the same
/// sky: birds should appear "over a larger area"). The generator put all
/// five members at ONE post, (200,200) at RAN.01, and the group's own
/// separator words — `offset=`/`time_rand=` — are read by nothing
/// downstream of the cook, so unspread the stream crosses the sky at
/// exactly one height. Each pass therefore draws its FLIGHT LINE as it
/// draws its wait: within `flock_line_spread` of the height the record
/// placed the bird at — a band that reaches a balloon at every line the
/// level lets it fly (the level's own playable sky, foot lines 156 to
/// 416) — and no two birds of one placement draw the same line, any more
/// than they draw the same wait.
///
/// AND THE AREA IS THE LEVEL'S AIR, WITH THE RECORD'S LINE AS ITS BEND
/// (the same user, 2026-12-10, on this sky: "birds shouldnt spawn on the
/// bottom of level, and should spawn at the top… spawn less amount of them
/// on the bottom", and its next word, marking the level's own picture: a
/// major zone from the top edge of the view down past its middle and a
/// minor one below, "where also should appears birds but rare"). The
/// framed air is the level's world with the bird-free band measured in
/// from either edge; the line's low part is asked twice for the higher of
/// the two answers, so the air above the record's line takes the majority
/// of the passes and the air below it a real minority. Over the draws
/// below: no line leaves the frame, none sits further above the record's
/// line than the spread, the lines still cover the air, the bottom third
/// of the frame takes far fewer of them than the top third, and the top
/// of the level is reached.
#[test]
fn the_flock_draws_each_pass_a_line_over_a_larger_area() {
    let object = generator_bird();
    let mut flock = (0..5)
        .map(|rank| {
            Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None)
                .expect("the generator bird is an actor")
        })
        .collect::<Vec<_>>();
    for bird in &mut flock {
        bird.authored_bounds = None;
        // A level's frame: RAN.01's own world, 400 px tall.
        bird.fly_within_the_levels_sky(0.0, 400.0);
    }
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(0));
    creatures::keep_the_flock_in_the_view(
        &mut flock,
        (10_000.0, 11_700.0, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &props,
        &mut draw,
    );
    // EVERY line inside the air the level frames — and no further above
    // the record's own height than the spread the ninth word named. At
    // these records the frame is the bound, not the spread: 160 px of air
    // above the line, 129 below it.
    let framed = flock[0].band_for_line(props.flock_edge_buffer_px);
    let (area_top, area_floor) = framed;
    for bird in &flock {
        assert!(
            (area_top..=area_floor).contains(&bird.foot_line),
            "a flight line drawn outside the air the level frames: {} vs {area_top}..{area_floor}",
            bird.foot_line,
        );
        assert!(
            bird.foot_line >= bird.spawn.1 - props.flock_line_spread,
            "a flight line drawn further above its record than the ninth word's spread: {}",
            bird.foot_line,
        );
    }
    // NO SHARED LINE: the five birds of one placement each drew their
    // own, and the stream is spread over the sky the level plays in —
    // not the one line the shared post draws.
    let mut lines: Vec<f32> = flock.iter().map(|bird| bird.foot_line).collect();
    lines.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for pair in lines.windows(2) {
        assert!(pair[1] - pair[0] > 0.1, "two birds drew the same line: {lines:?}");
    }
    let spread = lines[4] - lines[0];
    assert!(spread > 100.0, "the placement crosses more than a line: {spread} px of sky");

    // AND THE SHAPE OF THE DRAW: asked over two hundred passes, the low
    // third of the framed air is flown far less than its high third, the
    // air below the record's line is a real minority of the passes and
    // not a closed-off one, and nothing is ever flown out of the frame.
    // (The numbers are measured here, not stated in the code: this is the
    // whole of what those words asked for and the whole of what they
    // forbade.)
    let mut low = 0;
    let mut high = 0;
    let mut below_the_record = 0;
    let mut worst = f32::MIN;
    let mut best = f32::MAX;
    let mut bird = Creature::from_placed(0, &object, FRAME, props, None, None).expect("the generator bird is an actor");
    bird.authored_bounds = None;
    bird.fly_within_the_levels_sky(0.0, 400.0);
    for _ in 0..200 {
        creatures::draw_the_next_pass(&mut bird, &props, &mut draw);
        let line = bird.flock_line;
        worst = worst.max(line);
        best = best.min(line);
        if line > area_floor - (area_floor - area_top) / 3.0 {
            low += 1;
        }
        if line < area_top + (area_floor - area_top) / 3.0 {
            high += 1;
        }
        if line >= bird.spawn.1 {
            below_the_record += 1;
        }
    }
    assert!(worst <= area_floor && best >= area_top, "a line flown out of the level's frame: {best}..{worst}");
    assert!(
        low * 3 < high,
        "the bottom of the air is not thinned: {low} lines in its low third against {high} in its high third",
    );
    assert!(below_the_record > 0, "the minor zone, the air below the record's line, was closed off");
    assert!(
        below_the_record * 3 < 200 - below_the_record,
        "the air below the record's line is not a minority: {below_the_record} of 200 passes",
    );
}

/// THE SKY IS FRAMED WHERE THE LEVEL'S WORLD IS. RAN.01 writes a frame
/// and a line inside it: its world is 400 px tall, and `ran.suf` writes a
/// ceiling at y=100 across it — the level's 184 cloud pictures stand at
/// y=80…100, an actor's art hanging with the foot of its ink on its body
/// line (`present::art_anchor`), so that line is where its clouds hang.
/// The word of 2026-12-10 that pointed at those clouds read the line as
/// the top of the flock's air ("birds are not spawn above clouds", roadmap
/// Pass XIII); the same user's NEXT word refused it for the flock and
/// asked the top of the level back, marking its own picture with a major
/// spawn zone running from the top edge of the view down past the middle
/// of the world (the user, 2026-12-10: "currently on top of level still
/// birds not appears"). What bounds a flight is therefore the frame, with
/// the twentieth word's bird-free band measured in from either edge — and
/// the authored ceiling stays the roof the ride is handed
/// (`lion::hold_his_ride_under_the_sky`), where it bounds nothing below
/// that band either. Over sixty passes: no part of any bird above the
/// framed top of the air, nothing below the framed floor, the top of the
/// level actually flown — and no line clamped to one height.
#[test]
fn no_bird_of_the_flock_is_drawn_above_the_line_the_levels_air_ends_at() {
    let (world_top, world_floor) = (0.0f32, 400.0f32); // RAN.01's own frame
    let clouds = 100.0; // `ran.suf`'s line, which is also the level's lowest cloud
    let object = generator_bird();
    let props = Tunables::default();
    let mut flock = (0..5)
        .map(|rank| {
            let mut bird =
                Creature::from_placed(rank, &object, FRAME, props, None, None).expect("the generator bird is an actor");
            bird.authored_bounds = None;
            bird.fly_within_the_levels_sky(world_top, world_floor);
            bird
        })
        .collect::<Vec<_>>();
    let mut draw = creatures::FlockDraw::new(Some(7));
    let mut lines: Vec<f32> = Vec::new();
    let mut above_the_clouds = 0;
    for _ in 0..60 {
        for bird in &mut flock {
            creatures::draw_the_next_pass(bird, &props, &mut draw);
            lines.push(bird.flock_line);
            // WHOLE-BODY at both edges of the frame: the bird's top edge,
            // not only its feet, inside the band — the same reading of a
            // framed sky that `Creature::band_for_line` gives the level's
            // own edges.
            assert!(
                bird.flock_line - bird.top_off >= world_top + props.flock_edge_buffer_px,
                "a bird drawn past the top of the level's air: top at {:.0}, the frame is {}",
                bird.flock_line - bird.top_off,
                world_top + props.flock_edge_buffer_px,
            );
            assert!(
                bird.flock_line <= world_floor - props.flock_edge_buffer_px,
                "a bird drawn past the bottom of the level's air: feet at {:.0}, the frame is {}",
                bird.flock_line,
                world_floor - props.flock_edge_buffer_px,
            );
            if bird.flock_line - bird.top_off < clouds {
                above_the_clouds += 1;
            }
        }
    }
    // AND THE TOP OF THE LEVEL IS FLOWN, which is what the word asked
    // for: over these passes some part of some bird stands above the line
    // the level hangs its clouds at. The earlier word's ceiling is gone;
    // the frame it was confused with is not.
    assert!(above_the_clouds > 0, "no bird is ever drawn above the clouds the level hangs");
    let lowest = lines.iter().copied().fold(f32::MIN, f32::max);
    let highest = lines.iter().copied().fold(f32::MAX, f32::min);
    // Between the framed top of the air and the line the record placed
    // its bird at there is this level's own air: 160 px at these records.
    // What the pin asks is not a number — it is that the two lines are
    // not the same line, that the sky has not been taken away to one
    // clamped height.
    assert!(
        lowest - highest >= FRAME.1 as f32,
        "a sky the frame has taken away: {} px between its lines",
        lowest - highest,
    );
    // AND THE RECORD'S OWN LINE IS WHERE THE SHAPE BENDS: the air above
    // it is the major zone the word marked, the air below it the minor
    // one, so the passes above the line are the majority and those below
    // it are few but real (the user, 2026-12-10: "less amount of them on
    // the bottom" and, of the lower zone, "where also should appears
    // birds but rare").
    let record = flock[0].spawn.1;
    let above = lines.iter().filter(|line| **line < record).count();
    let below = lines.iter().filter(|line| **line >= record).count();
    assert!(below > 0, "the air below the record's line was closed off: {}", record);
    assert!(
        below * 3 < above,
        "{below} of {} passes fly the air below the record's line: the minor zone is not a minority",
        lines.len()
    );
}

/// THE AIR A SHIPPED LEVEL LEAVES ITS FLOCK (the user, 2026-12-10,
/// on this sky: "birds shouldnt spawn on the bottom of level, and
/// should spawn at the top… i suggest to spawn less amount of them on the
/// bottom", and its next word, marking this level's own picture: "currently
/// on top of level still birds not appears"). Asked on RAN.01's shipped
/// bundle, because BOTH edges of the area and the line inside it are that
/// level's own numbers: its world is 400 px tall; `ptaki.des` stands all
/// five of its `GPTAK_RA` members at the post y=200, and seated the way
/// `level_build::actors` seats them — the rest frame's INK body
/// (`present::frame_body`) and `creatures::spawn_pos` — their foot lines
/// land at y=228…230; and `ran.suf` writes its ceiling at y=100 INSIDE
/// that air, which is what the earlier word of the same day mistook for
/// its top (roadmap Pass XIII). The frame is the world's, with the
/// twentieth word's bird-free band measured in from either edge; the
/// record's own line is where the SHAPE of the draw bends — the air above
/// it is the major zone, the air below it the minor one. What is pinned
/// is that every drawn line of the shipped flock stands inside the frame
/// and no further above its own record than the ninth word's spread, that
/// the air between the frame's top and the record's line is a real air —
/// at least a whole body of it, so no law can close the sky to one
/// clamped line — and that the top of the level is flown.
#[test]
fn the_shipped_flock_is_floored_by_its_own_record_and_crowned_by_its_levels_air() {
    let level = ran();
    let props = Tunables::default();
    let world_floor = level.level.world_size.height as f32;
    let mut seated = 0;
    for object in level.objects.iter().filter(|object| object.kind == "GPTAK_RA") {
        assert_eq!(object.pos.top, 200, "the post `ptaki.des` wrote this member, unchanged");
        let anim = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
        let sheet = level
            .sheets
            .iter()
            .find(|sheet| sheet.name == object.anims[anim].sheet)
            .expect("the member's sheet is baked");
        let body = crate::present::frame_body(&sheet.frames[rest_frame(object)]);
        let mut bird =
            Creature::from_placed(0, object, body, props, None, None).expect("the shipped member seats as an actor");
        assert_eq!(bird.spawn.1, object.pos.top as f32 + body.1 as f32, "its own art, seated as the load seats it");
        let strip = object.bounds.map(|[from, to]| (from as f32, to as f32)).expect("its block's own strip");
        let ceiling = level_build::the_skyline_over(&level, strip).expect("`ran.suf` writes a ceiling here");
        assert_eq!(ceiling, 100.0, "the line the level authors, unchanged — and it is not the frame's top");
        // The air is the level's world; the authored line inside it bounds
        // the ride's roof and no flight.
        bird.fly_within_the_levels_sky(0.0, world_floor);
        // The framed top of this bird's air and the frame's floor: the two
        // edges the stream draws between.
        let top = bird.flock_band.0 + props.flock_edge_buffer_px + bird.top_off;
        let floor = world_floor - props.flock_edge_buffer_px;
        assert!(
            bird.spawn.1 - top >= body.1 as f32,
            "the frame's top band and this bird's own line leave {} px of air, less than its own body",
            bird.spawn.1 - top,
        );
        let mut above = 0;
        let mut below = 0;
        let mut over_the_clouds = 0;
        let mut draw = creatures::FlockDraw::new(Some(3));
        for _ in 0..60 {
            creatures::draw_the_next_pass(&mut bird, &props, &mut draw);
            assert!(
                (top..=floor).contains(&bird.flock_line) && bird.flock_line >= bird.spawn.1 - props.flock_line_spread,
                "a shipped flock line drawn outside the air this level frames: {} vs {top}..{floor}",
                bird.flock_line,
            );
            if bird.flock_line < bird.spawn.1 {
                above += 1;
            } else {
                below += 1;
            }
            if bird.flock_line - bird.top_off < ceiling {
                over_the_clouds += 1;
            }
        }
        assert!(over_the_clouds > 0, "no bird of the shipped flock reaches the top of its level's air");
        assert!(below > 0, "the air below the record's line was closed off: {}", bird.spawn.1);
        assert!(
            below * 3 < above,
            "{below} of 60 passes fly the air below the record's line: the minor zone is not a minority"
        );
        seated += 1;
    }
    assert_eq!(seated, 5, "the shipped flock, all five members of it");
}

/// THE PICTURE IS NEITHER EMPTY NOR A SWARM — NEITHER ONE STANDING NOR
/// CARRIED. The tenth word asked the density by a number (2026-12-07:
/// "density still is to low, avarage should be visible 3+- birds on
/// screen at once"); the sixteenth said a sky that read as empty was too
/// thin (2026-12-08: "density of birds still seems be too low"); and the
/// twentieth said the number that answered it is now too MANY, once the
/// birds are actually drawn (2026-12-08: "now there is to many birds
/// after fix"). The number settles back on the tenth word's own target:
/// three on a picture, plus or minus one, both ways, and never empty
/// for long. Measured on RAN.01's own west strip (x=0..12 250, the sky
/// its first stage is flown across) and a 1 700 px picture:
///
///  * **the picture that waits** is the tenth word's own question;
///  * **the picture that is carried** is the one the player is looking
///    through, at the pace the level's own ride record states
///    (`T=(90,1)`, `lion::ride_drive`) — the half the sixteenth word
///    named, and the reason the count is asked both ways.
///
/// The count of birds a strip runs is the level build's
/// (`level_build::actors` shares `FLOCK_STREAM_SIZE` birds a strip over
/// the flock's members, citing the five-entry list it supersedes); what
/// that count has to reach is what the player SEES, and that is the
/// stream's arithmetic: each bird sits out a drawn wait out of sight and
/// then crosses the picture, entering only when the entry is clear
/// (`FLOCK_ENTRY_CLEAR_PX`). A fixed seed, so the numbers this test
/// prints are the ones it re-pays.
#[test]
fn a_strip_of_the_flock_keeps_the_picture_it_crosses_busy() {
    let object = generator_bird();
    let props = Tunables::default();
    let measure = |props: Tunables, carried: bool| -> (f32, usize, f32) {
        // The strip's own members and their copies, as the load seats them.
        let mut flock = (0..props.flock_stream_size as usize)
            .map(|rank| {
                Creature::from_placed(rank, &object, FRAME, props, None, None).expect("the generator bird is an actor")
            })
            .collect::<Vec<_>>();
        let terrain = flat();
        let mut draw = creatures::FlockDraw::new(Some(7));
        let mut view = if carried { (0.0f32, 1_700.0) } else { (10_000.0, 11_700.0) };
        // The level's drive, px per second, asked of the picture the way
        // `follow::FollowCam::set_levels_drive` asks it of the view.
        let drive = if carried { 90.0 } else { 0.0 };
        let mut seen = 0.0f32;
        let mut worst = 0usize;
        let mut empty = 0.0f32;
        let mut ticks = 0u64;
        while ticks < 14_400 && (!carried || view.1 < 12_250.0) {
            view = (view.0 + drive * PHYS_DT, view.1 + drive * PHYS_DT);
            let (left, right) = view;
            creatures::keep_the_flock_in_the_view(
                &mut flock,
                (left, right, 0.0, 960.0),
                28_880.0,
                PHYS_DT,
                &props,
                &mut draw,
            );
            for bird in &mut flock {
                // No lion anywhere near: this counts the STREAM, and a
                // bird wound up to strike is not the question here.
                bird.step(PHYS_DT, &terrain, (29_000.0, 680.0), LionStance::Standing, 40_000.0);
            }
            let on_picture = flock.iter().filter(|bird| bird.centre > view.0 && bird.centre < view.1).count();
            seen += on_picture as f32;
            worst = worst.max(on_picture);
            if on_picture == 0 {
                empty += 1.0;
            }
            ticks += 1;
        }
        (seen / ticks as f32, worst, empty / ticks as f32 * 100.0)
    };

    for (which, (average, worst, empty)) in
        [("standing", measure(props, false)), ("carried at the level's drive", measure(props, true))]
    {
        // The tenth word's own number is the target: three on a picture,
        // plus or minus one. The twentieth word's swarm (nine a strip,
        // drawn at a tenth) sat at 5.5 carried; the sixteenth word's
        // empty sky sat at 2.7.
        assert!(
            (2.0..=4.0).contains(&average),
            "3+- birds on a picture, standing or carried — the {which} picture averaged {average:.2}"
        );
        assert!(worst >= 2, "the {which} picture does hold more than one at a time: {worst}");
        // And it is a STREAM, not a parade: the birds are not all in or
        // all out together — the picture is empty for only a small part of
        // the ride.
        assert!(empty < 10.0, "the {which} picture was empty for {empty:.1}% of the run");
    }
}

/// THE FLOCK BIRD ACTS AT THE DISTANCE ITS OWN RECORD STATES, and its
/// fight is its `A_ATAK`, not its body. `ptaki.des` writes
/// `attack_dist=150` on every member — the generator's word for how far
/// off a bird acts (roadmap §C2) — and the tenth word asked the
/// mechanic to match the animation (2026-12-07: "that bird should have
/// separated mechanic adjusted to animation of attacking"). The word is
/// carried as `FLOCK_NOTICE_PX`, cited there: a word the cook drops
/// cannot reach the engine, and this engine states the record's number
/// rather than widen the cook for it. It becomes the animal's notice
/// range, which is the range the gesture's ask already uses — so a bird
/// winds up at 150 px, in its own clawed art, and the player can fly
/// out of the wind-up. The payment stays the balloon's one law
/// (`combat::answer_the_balloon_meet`), which is what keeps one meet to
/// one price.
#[test]
fn a_flock_bird_fights_with_its_own_attack_at_the_distance_its_record_states() {
    let object = generator_bird();
    assert_eq!(object.scope, Vec::new(), "the members write no `scope=` of their own");
    assert_eq!(
        Tunables::default().flock_notice_px,
        150.0,
        "the distance is the record's own: every member of `ptaki.des` writes `attack_dist=150`"
    );
    let terrain = flat();

    let mut animal = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    assert_eq!((animal.scope.0, animal.scope.1), (150.0, 150.0), "the word is this animal's notice range");
    assert!(animal.atk_anim.is_some(), "and its record has the attack state to spend it in");

    // AT ITS OWN DISTANCE, ON THE SAME LINE: the wind-up is on before
    // any body is touched, and the state that runs is the bird's own.
    let near = (animal.centre + 140.0, animal.foot_line);
    animal.step(PHYS_DT, &terrain, near, LionStance::Airborne, 760.0);
    assert!(animal.attacking, "140 px off is inside the distance its record states");
    assert_eq!(animal.active_anim(), animal.atk_anim.expect("the attack state"), "…in its own `A_ATAK` art");

    // AND NOT BEFORE IT. A balloon 400 px away, or 300 px above, is
    // nothing to it: the range is the record's, not this engine's, and
    // the band stays the body's, so a bird is not drawn at the sky.
    let mut far = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("…");
    let mut high = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("…");
    for _ in 0..60 {
        far.step(PHYS_DT, &terrain, (far.centre + 400.0, far.foot_line), LionStance::Airborne, 760.0);
        high.step(PHYS_DT, &terrain, (high.centre, high.foot_line + 300.0), LionStance::Airborne, 760.0);
    }
    assert!(!far.attacking, "out of the distance its record states");
    assert!(!high.attacking, "and out of the height its body reaches");
}

/// THE ORZEL OF THE FLOCK HUNTS ON A DIAGONAL. `ptaki.des` gives one of
/// its five members `orzel.mov`, and its art arrives named
/// `gptak_ra_orzel1`/`_orzel2` — the level itself wrote that one apart
/// ("orzel" is eagle), and the tenth word asked what it does
/// (2026-12-07: "this orzel should attack from right corner both down
/// and up, should attack at an angle and then fly horizontally to the
/// left"). The flow draws the corner — top-right or bottom-right, per
/// pass — and opens the hunt as its `A_ATAK` gesture right there (the
/// twenty-first word, 2026-12-08: "that bird behaves strange, try to
/// adapt movement to animation"); the walk flies the slope on those
/// rows and levels out at the balloon's line, which is where the
/// orzel's own `A_ATAK` frames sit on that slope.
#[test]
fn the_orzel_of_the_flock_swoops_in_from_a_picture_corner_and_levels_at_the_balloon() {
    let object = eagle_bird();
    let terrain = flat();
    let eagle =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the eagle is an actor");
    assert!(eagle.eagle_hunt, "the member whose art the level named `orzel` is the eagle");
    let mate = Creature::from_placed(1, &generator_bird(), FRAME, Tunables::default(), None, None).expect("…");
    assert!(!mate.eagle_hunt, "the other members keep the straight pass");

    // THE CORNER, drawn with the wait, and the ENTRY at its end — the
    // BOTTOM one, always (the twenty-fifth word, 2026-12-08: "eagle
    // always starts from the bottom of screen"). Asked at a view of the
    // picture's width: the entry line is 40 px inside its BOTTOM edge
    // and its x is 40 px inside its right edge, so the first frame of
    // the hunt is inside the picture the player is looking at. The
    // WAIT itself is parked out of the picture's right edge — never
    // the bird standing visibly at its corner (the twenty-second word:
    // "its appears for moment animation is executed in place").
    let (top, bottom) = (0.0_f32, 960.0_f32);
    let mut draw = creatures::FlockDraw::new(Some(7));
    for rank in 0..6 {
        let mut bird = Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None).expect("…");
        bird.authored_bounds = None;
        let mut only = vec![bird];
        let mut entered = false;
        for _ in 0..800 {
            creatures::keep_the_flock_in_the_view(
                &mut only,
                (10_000.0, 11_700.0, top, bottom),
                28_880.0,
                PHYS_DT,
                &Tunables::default(),
                &mut draw,
            );
            if only[0].flock_wait <= 0.0 {
                entered = true;
                break;
            }
            if only[0].centre <= 11_700.0 {
                panic!("a waiting eagle stands in the picture: {}", only[0].centre);
            }
        }
        let bird = &only[0];
        assert!(entered, "every drawn wait ends");
        assert!(bird.eagle_swooping, "the entry at the corner arms the swoop");
        assert!(
            !bird.attacking && !bird.eagle_levelled,
            "and asks nothing else — the two art phases are the walk's \
             (the twenty-fifth word): atk={} levelled={}",
            bird.attacking,
            bird.eagle_levelled,
        );
        assert!(
            bird.foot_line == bottom - 40.0,
            "the picture's BOTTOM edge, every pass — the top corner is \
             superseded, cited, never drawn again: {}",
            bird.foot_line
        );
        assert_eq!(bird.centre, 11_700.0 - 40.0, "40 px inside the view's right edge");
    }

    // THE SLOPE UP, then the level-off. Entered at the bottom corner
    // below a balloon above it, the pass closes on both axes at its own
    // capped drive, and the moment it REACHES the balloon's line it is
    // level — one angle and one exit per pass, never a chase.
    let mut bird = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("…");
    let props = Tunables::default();
    bird.authored_bounds = None;
    bird.centre = 11_660.0;
    bird.foot_line = bottom - 40.0;
    bird.eagle_swooping = true;
    // …flying, as every bird of this sky is: the flow puts a bird in at
    // the stream's speed, so a test that drops one in by hand must.
    bird.speed_across = -props.flock_bird_speed;
    let balloon = (10_900.0, 500.0);
    let mut levels = None;
    for tick in 0..1_000 {
        let before = (bird.centre, bird.foot_line);
        bird.step(PHYS_DT, &terrain, balloon, LionStance::Airborne, 1_000.0);
        assert!(bird.centre < before.0, "the orzel comes west, at the oncoming balloon");
        if bird.eagle_swooping {
            assert!(bird.foot_line < before.1, "up, at an angle — the hunt starts below the balloon's line");
        } else {
            assert_eq!(bird.foot_line, before.1, "level from there: it flies horizontally to the left");
            levels.get_or_insert(tick);
        }
    }
    let levels = levels.expect("the pass levels out");
    assert!((bird.foot_line - balloon.1).abs() <= 12.0, "it levels AT the balloon's line: {}", bird.foot_line);
    assert!(bird.centre < balloon.0, "and its pass carries it past him, west: {}", bird.centre);
    assert!((levels as f32 * PHYS_DT) > 0.5, "the swoop is a leg of the pass, not a twitch: {levels} ticks");
}

/// THE ORZEL FLIES AT THE LINE IT WAS SHOWN, NOT AT THE ONE IT COULD CHASE
/// (the user, 2026-12-08: "eagle/orzel should targeting lion when appears on
/// screen and not following him whole time"). The aim is taken ONCE, at the
/// first step of a pass whose swoop was armed at the picture's corner — the
/// frame the bird appears — and held for the rest of the pass: a balloon that
/// climbs away while the hunt is on is not followed up. CITED, NOT DROPPED:
/// the tenth word's "should attack at an angle and then fly horizontally to
/// the left" is the shape and stands unchanged — the test above asks it of a
/// balloon that holds its line and still passes; what this word moves is
/// WHEN the line is read, which is what `Creature::eagle_target_line` is for.
#[test]
fn the_orzel_aims_at_the_line_it_was_shown_not_at_the_one_beyond_it() {
    let object = eagle_bird();
    let terrain = flat();
    let props = Tunables::default();
    let (top, bottom) = (0.0_f32, 960.0_f32);
    let mut bird =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the eagle is an actor");
    bird.authored_bounds = None;
    // The pass as the flow draws it: at the picture's bottom corner.
    let mut only = vec![bird];
    let mut draw = creatures::FlockDraw::new(Some(7));
    let mut armed = false;
    for _ in 0..800 {
        creatures::keep_the_flock_in_the_view(
            &mut only,
            (10_000.0, 11_700.0, top, bottom),
            28_880.0,
            PHYS_DT,
            &props,
            &mut draw,
        );
        if only[0].eagle_swooping {
            armed = true;
            break;
        }
    }
    assert!(armed, "the flow draws the hunt and the bird stands at its corner");
    let mut bird = only.remove(0);
    // THE AIM IS THE BALLOON AS IT STANDS THE FRAME HE APPEARS. Then the
    // player climbs away — 200 px of sky over the seconds the pass takes —
    // and the pass does not follow him.
    let (shown, away) = (500.0_f32, 300.0_f32);
    bird.eagle_target_line = None;
    let mut levels = None;
    for tick in 0..600 {
        let balloon = if tick < 100 { (10_900.0, shown) } else { (10_900.0, away) };
        bird.step(PHYS_DT, &terrain, balloon, LionStance::Airborne, 1_000.0);
        if !bird.eagle_swooping {
            levels.get_or_insert(tick);
        }
    }
    let levels = levels.expect("the pass levels out while the balloon is elsewhere");
    assert_eq!(bird.eagle_target_line, Some(shown), "the aim was taken at the frame it appeared, once");
    assert!((bird.foot_line - shown).abs() <= 12.0, "the pass closes at the line it was shown: {}", bird.foot_line);
    assert!(levels > 100, "…and it closed AFTER the balloon had left that line, at tick {levels}");
    assert!(
        (bird.foot_line - away).abs() > 100.0,
        "…and the balloon that climbed 200 px away is not chased: the bird stands at {}",
        bird.foot_line
    );
}

/// THE ORZEL'S ANIMATION IS THE TWO PHASES ITS OWN SHEETS NAME: the
/// angled flight on the diagonal, the straight flight on the level
/// (the twenty-fifth word, 2026-12-08, pasting `gptak_ra_orzel2` and
/// `gptak_ra_orzel1`: "The animation should have two phases: first, a
/// flight at an angle, then a straight flight, eagle always starts
/// from the bottom of screen"). The cook bakes the orzel's `A_RUN`
/// onto `gptak_ra_orzel2` — the angled sheet — and its `A_RUN1` onto
/// `gptak_ra_orzel1` frames 0..3; the walk turns the bird from the
/// first to the second at the level-off, and no `A_ATAK` is asked
/// anywhere on a pass that starts at the picture's bottom. CITED, NOT
/// DROPPED: the twenty-first/twenty-third/twenty-fourth words'
/// `A_ATAK` dive cycle — its reading of `orzel1` cells 4…9 as the
/// orzel's ONLY tilted art was answered by the user's own sheets,
/// which show the angled flight is a sheet of its own, the record's
/// `A_RUN`.
#[test]
fn the_orzel_wears_its_angled_art_on_the_diagonal_and_its_straight_art_on_the_level() {
    let object = eagle_bird();
    let terrain = flat();
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(11));
    let mut only = vec![Creature::from_placed(0, &object, FRAME, props, None, None).expect("…")];
    only[0].authored_bounds = None;
    // The pass is drawn THROUGH the flow — the wait parked out of the
    // picture, ended, then the flow asked once more: the entry.
    creatures::keep_the_flock_in_the_view(
        &mut only,
        (10_000.0, 11_700.0, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &props,
        &mut draw,
    );
    assert!(only[0].centre > 11_700.0, "the drawn wait is parked out of the picture");
    only[0].flock_wait = 0.0001;
    creatures::keep_the_flock_in_the_view(
        &mut only,
        (10_000.0, 11_700.0, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &props,
        &mut draw,
    );
    let mut bird = only.pop().expect("…");
    assert!(
        bird.eagle_swooping && !bird.attacking && !bird.eagle_levelled,
        "the entry arms the swoop and asks nothing else: levelled={} atk={}",
        bird.eagle_levelled,
        bird.attacking,
    );
    assert!(bird.foot_line == 920.0, "entered at the BOTTOM of the picture: {}", bird.foot_line);
    let balloon = (10_900.0, 500.0);
    let mut climbing = 0;
    for _ in 0..2_000 {
        let before = bird.foot_line;
        bird.step(PHYS_DT, &terrain, balloon, LionStance::Airborne, 1_000.0);
        if bird.eagle_swooping {
            climbing += 1;
            assert!(!bird.attacking, "the hunt asks no `A_ATAK` at all — its picture is its two locomotion states");
            assert_eq!(
                bird.active_anim(),
                bird.run_anim,
                "the diagonal wears `A_RUN`, the angled flight of `gptak_ra_orzel2` (its art is that sheet by the record's own baking)"
            );
            assert!(bird.foot_line < before, "up to the balloon's line — the hunt starts BELOW it, always");
        } else {
            assert_eq!(
                bird.active_anim(),
                bird.run1_anim.expect("the baked orzel writes `A_RUN1`"),
                "and the level wears `A_RUN1`, the straight flight of `gptak_ra_orzel1` — from the first levelled tick"
            );
        }
    }
    assert!(climbing as f32 * PHYS_DT > 2.0, "the climb is a leg of the pass, not a twitch: {climbing} ticks");
    assert!((bird.foot_line - balloon.1).abs() <= 12.0, "the climb reaches the balloon's line: {}", bird.foot_line);
    assert!(!bird.attacking, "and never once wore the beak-down rows");
    // The record's `attack_dist=150` must not open a gesture mid-pass:
    // walk the levelled bird at a lion right on it.
    for _ in 0..60 {
        bird.step(PHYS_DT, &terrain, (bird.centre + 20.0, bird.foot_line), LionStance::Airborne, 1_000.0);
        assert!(!bird.attacking, "a level-flying orzel does not pose in the air at a body it passes");
        assert_eq!(bird.active_anim(), bird.run1_anim.unwrap(), "and keeps drawing its straight flight");
    }
}
/// 2026-12-07: "after crown before stage with colorfoul lava birds
/// should stop appears"). The level had already written this and did not
/// need to say it twice: `PTAKI.DES` generates its two west birds under
/// a `GEN_RAN` block whose `x_start=0,x_end=12250` ends a little before
/// its first crown at 12 760, and its three east birds under blocks that
/// begin at 16 200, past the lava. The stream may re-time a flight
/// against the view; it may not carry a bird into a sky its record never
/// drew. The view still owns the west end — the bird leaves the picture
/// at the left edge — but the strip's east end is the furthest line it
/// comes back in behind, and where the two do not overlap the stream has
/// no bird to place at all.
#[test]
fn the_generators_bird_flys_the_view_inside_the_strip_its_record_authored() {
    let object = generator_bird(); // the record verbatim: bounds=(0,12250), push 20, stated cap 5
    assert_eq!(object.bounds, Some([0, 12_250]), "the strip the `GEN_RAN` block authored");
    let mut flock = (0..5)
        .map(|rank| {
            Creature::from_placed(rank, &object, FRAME, Tunables::default(), None, None)
                .expect("the generator bird is an actor")
        })
        .collect::<Vec<_>>();
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(7));
    // The same view, and one long enough to drive clean past the line:
    // 1 000 → 23 500 at the level's own ride pace (0.75 px per tick).
    let mut view = (1_000.0f32, 2_700.0f32);
    let (mut furthest_east, mut in_the_view, mut past_the_line) = (0.0f32, 0, 0);
    let (mut off_own_line, mut re_entries) = (0.0f32, 0);
    let mut was = [flock[0].centre; 5];
    for _ in 0..30_000 {
        flow(&mut flock, view, &mut draw);
        for creature in &mut flock {
            creature.step(PHYS_DT, &terrain, (2_000.0, 200.0), LionStance::Standing, 700.0);
        }
        for (rank, bird) in flock.iter().enumerate() {
            furthest_east = furthest_east.max(bird.centre);
            if (bird.centre - was[rank]).abs() > 500.0 {
                // A placement into the stream is the big jump, and it
                // lands where the flow parks: normally behind the view's
                // right edge — its own body clear, capped by the strip's
                // east end, whichever of the two is WEST. But when the
                // strip's east end lies INSIDE this view there is no
                // invisible east edge here, and the flow parks its birds
                // off the left edge instead — never a bird standing
                // visibly at the end of its strip.
                re_entries += 1;
                let body = 2.0 * bird.half_width + 8.0;
                let east_line = (view.1 + body).min(12_250.0);
                let own_line = if east_line - bird.half_width >= view.1 { east_line } else { view.0 - body };
                off_own_line = off_own_line.max((bird.centre - own_line).abs());
            }
            was[rank] = bird.centre;
        }
        if view.0 > 13_000.0 {
            past_the_line += flock.iter().filter(|bird| bird.centre > view.0 && bird.centre < view.1).count();
        } else if view.0 > 2_000.0 {
            in_the_view += flock.iter().any(|bird| bird.centre > view.0 && bird.centre < view.1) as i32;
        }
        view = (view.0 + 0.75, view.1 + 0.75);
    }
    assert!(
        in_the_view > 5_000,
        "the flock streams the view while its strip is in it: {in_the_view} ticks with a bird on screen"
    );
    assert!(re_entries >= 3, "again and again, not one pass: {re_entries} placements into the stream");
    // The line is the park itself; the measurement is taken a physics
    // step later, at most one flight step west of it.
    let allowance = Tunables::default().flock_bird_speed * PHYS_DT + 0.1;
    assert!(
        off_own_line < allowance,
        "every one parks off an edge of the picture — the view's right edge or, where the strip ends inside the view, its left one: {off_own_line}"
    );
    assert!(
        furthest_east <= 12_250.0 + allowance,
        "no bird of that flock is ever east of the line its record drew its sky to: {furthest_east}"
    );
    assert_eq!(
        past_the_line, 0,
        "and east of it — the crown at 12 760 and the ground before the lava — this flock's sky is empty"
    );
}

/// The other half of the stream: the bird the balloon ended comes back
/// through it. The meet is answered by the bird's own record (`AC_ENEMY →
/// A_DEAD`, `combat::answer_the_balloon_meet`), its death rows play out,
/// and the generator sends it in again — alive, at the life its record
/// wrote (no `energy=`, so the class's 20), at the line the stream
/// enters behind, on a freshly drawn pass — its own wait and its own
/// flight line, like any other pass — so a beaten bird is not instantly
/// replaced in front of the balloon, at the height it died at. The word
/// `GEN_RAN` is a generator's word: five individuals spent in one pass
/// is what a placement list would read as, not that (the user, 2026-12-07).
#[test]
fn a_beaten_sky_bird_comes_back_through_the_stream() {
    let object = generator_bird();
    let bird = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    let mut flock = vec![bird];
    let terrain = flat();
    let view = (10_000.0f32, 11_700.0f32);
    let props = Tunables::default();
    let mut draw = creatures::FlockDraw::new(Some(3));
    let energy = flock[0].hp();
    assert!(flock[0].hit_by_lion(7, energy, LionBlow::Blade), "the meet spends its life");
    let died_at = flock[0].centre;
    let (mut back_at, mut back_tick) = (0.0f32, 0usize);
    for tick in 0..8_000 {
        flow(&mut flock, view, &mut draw);
        for creature in &mut flock {
            creature.step(PHYS_DT, &terrain, (10_500.0, 200.0), LionStance::Standing, 700.0);
        }
        if back_tick == 0 && flock[0].phase() == Phase::Alive {
            back_at = flock[0].centre;
            back_tick = tick;
        }
        if back_tick > 0 && flock[0].centre < view.1 {
            let waited = (tick - back_tick) as f32 * PHYS_DT;
            assert!(
                waited >= props.flock_return_seconds - 0.2
                    && waited <= props.flock_return_seconds + props.flock_return_rand_seconds + 0.2,
                "the beaten bird waited {waited} s behind the right edge before the next pass"
            );
            break;
        }
    }
    let back = &flock[0];
    assert!(back_tick > 0, "its death rows ran and the stream sent it in again");
    assert_eq!(back.hp(), energy, "with the life its record wrote, not the one it died on");
    assert!(back_at > view.1, "and it sat out of sight behind the view's right edge: {back_at}");
    // Its next pass is drawn like any other: NOT the height it died at,
    // and not necessarily the height it was placed at — a line drawn in
    // the air above that height, the ninth word's larger area as the
    // word of 2026-12-10 capped it at the record's own line.
    assert!(
        back.foot_line <= back.spawn.1 + 0.01 && back.foot_line >= back.spawn.1 - props.flock_line_spread - 0.01,
        "returned at a line drawn in the air above its authored height: {} vs {}",
        back.foot_line,
        back.spawn.1
    );
    assert!(back.centre > died_at, "east of where it was beaten, ready for the next pass");
}

/// THE BIRD THE STREAM SENDS IN AGAIN CAN BE ENDED AGAIN — AND PLAYS ITS
/// OWN DEATH AS IT WAS DRAWN (the user, 2026-12-08: "birds not die with
/// animation after hit", with `gptak_ra_uj03`, `gptak_ra_uj014` and
/// `gptak_ra_drugi04` attached — the sheets that answer it, which this
/// level does cook and this engine had stopped playing). What was wrong:
/// `combat::BALLOON_MEET` is ONE id for every meeting with the whole
/// balloon, and a struck creature remembers the id that last reached it.
/// A bird ended once therefore remembered it for the rest of the level:
/// the next meet paid its authored `damage=20` and the body flew straight
/// through the balloon, never asked its `AC_ENEMY → A_DEAD` again. On
/// `ran-01-sky` that read as ten birds ended in the first 1 200 px and 67
/// meets that ended nothing. The fix is the other half of a reset this
/// function already performs: `Creature::come_back_into_the_flock` gives
/// back the life the record wrote, its phase, its window — the memory of
/// a spent blow belongs to the life that was spent, so it goes with it.
#[test]
fn a_bird_that_comes_back_is_ended_by_the_next_meet_and_plays_its_death_again() {
    let object = generator_bird();
    let bird = Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None)
        .expect("the generator bird is an actor");
    let mut flock = vec![bird];
    let terrain = flat();
    let view = (10_000.0f32, 11_700.0f32);
    let mut draw = creatures::FlockDraw::new(Some(3));
    let life = flock[0].hp();
    for round in 0..2 {
        assert!(
            flock[0].hit_by_lion(crate::combat::BALLOON_MEET, life, LionBlow::Blade),
            "round {round}: the meet the whole balloon makes ends this bird — its own record answers being met with its death"
        );
        assert_eq!(flock[0].phase(), Phase::Dying, "round {round}: what plays is its death");
        let playing = &object.anims[flock[0].active_anim()];
        assert_eq!(playing.state, "A_DEAD", "round {round}: the state its picture is drawn from");
        assert!(!flock[0].dying_finished(), "…and its rows run whole before anything else is asked of it");
        let mut back = false;
        for _ in 0..8_000 {
            flow(&mut flock, view, &mut draw);
            for creature in &mut flock {
                creature.step(PHYS_DT, &terrain, (10_500.0, 200.0), LionStance::Standing, 700.0);
            }
            if flock[0].phase() == Phase::Alive {
                back = true;
                break;
            }
        }
        assert!(back, "round {round}: its death rows ran and the stream sent it in again");
    }
}

/// A BEATEN EAGLE COMES BACK TO ITS HUNT (the twenty-second word,
/// 2026-12-08 — the user watched a re-armed orzel crossing LEVEL at the
/// balloon's height, “animation is not synced with direction of moving”:
/// the stream's re-arm drew it an ordinary flock line, no corner and no
/// swoop, while a fresh pass drew the hunt). Same death, same stream —
/// what it draws next is a corner, and the entry arms the swoop on it.
#[test]
fn a_beaten_eagle_comes_back_to_its_hunt() {
    let object = eagle_bird();
    let mut flock =
        vec![Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the eagle is an actor")];
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(5));
    let life = flock[0].hp();
    assert!(
        flock[0].hit_by_lion(crate::combat::BALLOON_MEET, life, LionBlow::Blade),
        "the meet ends the eagle like any bird of this sky"
    );
    let mut entered = false;
    for _ in 0..8_000 {
        creatures::keep_the_flock_in_the_view(
            &mut flock,
            (10_000.0, 11_700.0, 0.0, 960.0),
            28_880.0,
            PHYS_DT,
            &Tunables::default(),
            &mut draw,
        );
        if flock[0].phase() == Phase::Alive && flock[0].flock_wait <= 0.0 {
            entered = true;
            break;
        }
        for creature in &mut flock {
            creature.step(PHYS_DT, &terrain, (10_500.0, 200.0), LionStance::Standing, 700.0);
        }
    }
    assert!(entered, "the stream wound it back in and its wait ran out");
    let bird = &flock[0];
    assert!(
        bird.eagle_swooping && !bird.attacking,
        "what the stream re-arms it to is its hunt, armed at the corner — not a level pass"
    );
    assert!(bird.foot_line == 920.0, "at the picture's bottom corner, always: {}", bird.foot_line);
}

/// A bird the player can see never stands still inside the picture — the
/// second half of the user's word of 2026-12-10 ("sometimes
/// that bird is stucked on plane 1 texture"). The numbers are the shipped
/// level's own: the band's eastern sky `(16 200, 28 600)` and its final
/// stretch of camera, whose view `(27 960, 28 880)` holds that strip's
/// east end INSIDE the picture. Measured before the fix, the wait parked
/// the orzel at the right edge and the walk's clamp dragged it back to
/// the strip's east end and held it there — 186 frames running at x≈28
/// 595, foot-line frozen, wings cycling in place. The word's first half
/// is the same picture at the strip's other end: measured at the band's
/// held view `(15 472, 16 112)`, a view standing WEST of that sky was
/// streaming it anyway — a hunt placed at the corner and walked west
/// against the sky's own west end, 238 px of it, over the stage before
/// the sky begins. Both are the stream and the walk disagreeing about
/// where the invisible side is; this pins the two halves of the answer:
/// a view outside a sky streams nothing of it, and a wait is always sat
/// out on the invisible side of the view.
#[test]
fn a_bird_of_the_flock_never_stands_still_inside_the_picture() {
    let mut object = eagle_bird(); // the orzel's art: its sheets are what make this a hunt
    object.pos = PointI32 { left: 200, top: 200 }; // the authored post, the level verbatim
    object.bounds = Some([16_200, 28_600]); // the band's eastern sky, verbatim
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(7));

    // The held view before the sky: the walk may hold the bird at the
    // sky's west end — it is off that picture — but the stream may not
    // know it there: no wait drawn, no hunt armed, not one frame of it
    // inside the view.
    let mut bird =
        Creature::from_placed(392, &object, FRAME, Tunables::default(), None, None).expect("the orzel is an actor");
    assert!(bird.eagle_hunt, "the orzel's sheets make this a hunt");
    for _ in 0..120 {
        flow(std::slice::from_mut(&mut bird), (15_472.0, 16_112.0), &mut draw);
        bird.step(PHYS_DT, &terrain, (15_800.0, 200.0), LionStance::Standing, 700.0);
        assert!(
            bird.flock_wait <= 0.0 && !bird.eagle_swooping && bird.unstreamed,
            "this view stands west of that sky: the stream has drawn nothing of this bird"
        );
        assert!(
            bird.centre < 15_472.0 || bird.centre > 16_112.0,
            "and nothing of it stands inside that picture: x={}",
            bird.centre
        );
    }

    // The level's final stretch, sliding east at the ride's own pace
    // (0.75 px per tick) to the world's edge: the strip ends inside
    // these views. Count every frame that shows a bird NOT moving —
    // the frozen, flapping statue of the word. Before the fix this
    // segment measured 186 of them; no passage of the flock, armed or
    // waiting, may add one.
    let mut view = (27_960.0f32, 28_880.0f32);
    let mut stood_still = 0;
    let mut was = bird.centre;
    for _ in 0..1_300 {
        flow(std::slice::from_mut(&mut bird), view, &mut draw);
        bird.step(PHYS_DT, &terrain, (28_400.0, 200.0), LionStance::Standing, 700.0);
        if (bird.centre - was).abs() < 0.5 && bird.centre > view.0 && bird.centre < view.1 {
            stood_still += 1;
        }
        was = bird.centre;
        view = (view.0 + 0.75, 28_880.0);
    }
    assert_eq!(stood_still, 0, "no frame holds a bird inside the picture and still");
}

/// The birds of the LAST STAGE, printed, not asserted — the measure for
/// the user's word of 2026-12-10 ("birds still can stuck, especialy in
/// last stage"). The eastern sky is wound as the load seats it — two of
/// `nowy01`, two of `drugi02`, one orzel, five birds over the record's
/// three eastern members — and a 640 px picture slides east across the
/// level's last stretch at the ride's own 90 px/s, the lion riding in
/// its middle as he does in play. Every span of 30+ frames in which a
/// bird stands inside that picture and does not move is printed, with
/// what the bird was doing at the time (a wait, a hunt, a struck body);
/// the run's per-bird activity over the last 30 seconds of the strip is
/// printed too. A probe answers — the pin beside it, `a_bird_of_the_-
/// flock_never_stands_still_inside_the_picture`, is what refuses.
///
/// ```text
/// cargo test -q -p ll_game --lib creatures::tests::the_last_stage_flock_prints -- --ignored --nocapture
/// ```
#[test]
#[ignore]
fn the_last_stage_flock_prints_every_frame_it_stands_in_the_picture() {
    let props = Tunables::default();
    let east = [16_200, 28_600];
    let nowa = {
        let mut o = generator_bird();
        o.bounds = Some(east);
        o
    };
    let drugi = {
        let mut o = generator_bird();
        o.bounds = Some(east);
        o
    };
    let orzel = {
        let mut o = eagle_bird();
        o.bounds = Some(east);
        o
    };
    let art = [&nowa, &nowa, &drugi, &drugi, &orzel];
    let mut flock = art
        .iter()
        .enumerate()
        .map(|(rank, object)| Creature::from_placed(rank, object, FRAME, props, None, None).expect("an eastern bird"))
        .collect::<Vec<_>>();
    let terrain = flat();
    let mut draw = creatures::FlockDraw::new(Some(7));
    let mut view = (16_000.0f32, 16_640.0);
    let mut was: Vec<f32> = flock.iter().map(|bird| bird.centre).collect();
    let mut run: Vec<Option<(usize, u32, f32)>> = vec![None; flock.len()];
    let say = |bird: &Creature| match (bird.flock_wait > 0.0, bird.eagle_swooping, bird.eagle_levelled) {
        (true, _, _) => "waiting",
        (false, true, _) => "swooping",
        (false, false, true) => "hunting level",
        _ => "walking",
    };
    let mut tick = 0u64;
    while view.1 < 28_880.0 && tick < 20_000 {
        view = (view.0 + 90.0 * PHYS_DT, view.1 + 90.0 * PHYS_DT);
        flow(&mut flock, view, &mut draw);
        for bird in &mut flock {
            // The lion rides the middle of the picture, at the balloon's
            // line — the player the word was speaking about.
            bird.step(PHYS_DT, &terrain, (view.0 + 320.0, 96.0), LionStance::Standing, 700.0);
        }
        tick += 1;
        for (me, bird) in flock.iter().enumerate() {
            let still = (bird.centre - was[me]).abs() < 0.5 && bird.centre > view.0 && bird.centre < view.1;
            if still {
                let entry = run[me].get_or_insert((me, 0, bird.centre));
                entry.1 += 1;
            } else if let Some((_, frames, at)) = run[me].take()
                && frames >= 30
            {
                let doing = say(bird);
                println!(
                    "STILL bird {me} at x≈{at:.0} for {frames} frames ({:.2} s), {doing}, \
                     view now ({:.0},{:.0})",
                    frames as f32 * PHYS_DT,
                    view.0,
                    view.1,
                );
            }
            was[me] = bird.centre;
        }
    }
    for (me, bird) in flock.iter().enumerate() {
        if let Some((_, frames, at)) = run[me] {
            println!("STILL-END bird {me} at x≈{at:.0} for {frames} frames, {}", say(bird));
        }
        println!(
            "bird {me} ends at x={:.0} state={} wait={:.2} swoop={} levelled={}",
            bird.centre,
            say(bird),
            bird.flock_wait,
            bird.eagle_swooping,
            bird.eagle_levelled,
        );
    }
    println!("run done t={:.0}s view=({:.0},{:.0})", tick as f32 * PHYS_DT, view.0, view.1);
}

/// The air is the level's record, once: the span its ceilings cover.
/// A level that wrote no ceiling wrote no sky-line, and the engine
/// says so by giving none (`the_air_the_level_authors`).
#[test]
fn the_air_is_the_span_the_levels_ceilings_cover() {
    let air = level_build::the_air_the_level_authors(&manifest_with_ceilings(&[[20, 100, 28800]]));
    assert_eq!(air, Some([20, 28820]), "one span: left edge to left edge plus width");
    let two = level_build::the_air_the_level_authors(&manifest_with_ceilings(&[[10, 0, 100], [400, 300, 50]]));
    assert_eq!(two, Some([10, 450]), "the whole sky the records cover, edge to edge");
    assert_eq!(level_build::the_air_the_level_authors(&manifest_with_ceilings(&[])), None, "no ceiling, no air");
}

/// A manifest carrying exactly these `sufity=` records (`x, y, width`).
fn manifest_with_ceilings(spans: &[[i32; 3]]) -> Manifest {
    let mut manifest = Manifest::new("TEST");
    manifest.ceilings =
        spans.iter().map(|[left, top, width]| Ceiling { left: *left, top: *top, width: *width }).collect();
    manifest
}

#[test]
fn a_still_sentry_turns_to_the_lion_and_bites_from_its_own_rows() {
    let object = sentry();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the sentry is an actor");
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    // Noticed at 60 px — inside `scope=100`, outside any reach: it
    // looks at him, and (since the notice-range ask below) commits to
    // the gesture its own rows arm. It does not leave the post: a
    // sentry is territory.
    let lion = (animal.centre + 60.0, 680.0);
    for _ in 0..30 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    }
    assert_eq!(animal.facing, Facing::Right, "the head turns to what it noticed");

    // And at a lion inside its reach the gesture opens, played by its
    // OWN rows: the bite is out at the second row 4 opens and closes
    // at row 8, not at the engine's fallback window.
    let lion = (animal.centre + 30.0, 680.0);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "the window is armed");
    let (from, to) = animal.strike_bounds();
    let anim = &object.anims[object.anims.iter().position(|anim| anim.state == "A_ATAK").unwrap()];
    let row4 = rows::object_row_start_seconds(anim, 3, TIME_FEED_SCALE);
    let row8 = rows::object_row_start_seconds(anim, 7 + 1, TIME_FEED_SCALE);
    assert!(
        (from - row4).abs() < 0.001 && (to - row8).abs() < 0.001,
        "the bite is the record's window {row4}..{row8}, got {from}..{to}"
    );
    // Through the whole gesture it never left the post.
    let post = animal.centre;
    for _ in 0..40 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        assert_eq!(animal.centre, post, "even a strike does not walk the sentry");
    }
}

/// THE NOTICE-RANGE ASK (the user, 2026-12-04: "sep should attack when
/// lion is on same platform, like on zaria 1", and "snake not attacking
/// lion on ground"). ZARIA.02's two `SNAKE` records are the still
/// sentry in full: `scope=[100]` — the range the level says it watches —
/// together with `F=0,0 T=0,0`, so nothing in the record ever brings the
/// body nearer. Read as a head-turn only, that authored range asks
/// nothing at all, and a snake on its own floor answers a lion standing
/// ten steps short of it with silence until he is on top of it. So the
/// notice box asks the GESTURE — the animal's own `A_ATAK` rows, a
/// wind-up the player can see and step out of — while the blow stays
/// measured in `attack_box`: what moved is the commitment, not the
/// reach, and the vertical is the strike box's own, so no animal
/// strikes up or down a level it could never touch.
#[test]
fn a_noticed_lion_on_its_own_ground_asks_the_sentry_its_strike() {
    let object = sentry();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the sentry is an actor");
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    // A lion 90 px along the SAME floor: inside `scope=100`, far outside
    // the box a blow of this body reaches.
    let lion = (animal.centre + 90.0, 680.0);
    assert!(!animal.reach_covers(lion), "90 px is not this body's reach");
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "the range its own record watches is the ask");
    assert_eq!(animal.facing, Facing::Right, "and the gesture is aimed at him");

    // The ask is not a longer blow: its wind-up and its strike window
    // run at a lion who stays outside the box the hit is measured in.
    let mut struck = false;
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        struck |= animal.striking();
        assert!(!animal.reach_covers(lion), "the blow is still `attack_box`");
    }
    assert!(struck, "the window does open, at a body it cannot touch");

    // And the same gesture is the bite when he walks in: the player who
    // sees the wind-up is playing it, and stepping into it is the ask.
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the sentry is an actor");
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    let lion = (animal.centre + 90.0, 680.0);
    animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
    assert!(animal.attacking, "the notice range opened it");
    let lion = (animal.centre + 30.0, 680.0);
    let mut reached = false;
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, 700.0);
        reached |= animal.striking() && animal.reach_covers(lion);
    }
    assert!(reached, "the gesture it began at the edge lands on the lion who walked in");
}

/// The ask widens along the ground, not up or down: the notice-range
/// clause keeps the heights the strike box has, so a lion inside the
/// authored `scope=` two bodies up the same wall asks nothing. (The
/// user, 2026-12-04, asked for the animals of ZARIA.02 to answer a
/// lion on their own platform; nothing asked for a snake to strike at
/// the sky.)
#[test]
fn the_notice_range_ask_never_reaches_up_a_level_it_cannot_touch() {
    let object = sentry();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the sentry is an actor");
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    // Two bodies up the same wall of its own scope is nothing to it:
    // the ask keeps the heights the strike box has.
    let above = (animal.centre + 90.0, animal.foot_line - 90.0);
    assert!(
        animal.scope.0 > 90.0 && (above.1 - animal.foot_line).abs() < animal.scope.1,
        "the fixture is inside `scope=`"
    );
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, above, LionStance::Standing, 700.0);
        assert!(!animal.attacking, "and nothing is asked up a level it cannot reach");
    }
}

/// A LION HANGING FROM A RUNG is nothing to attack: no animal commits
/// its gesture to a body it has no record for striking (the user,
/// 2026-12-04: "sep attacking when lion is on ladder but shouldnt").
/// The ask returns the tick his hand comes off the rung. And the case
/// next door is deliberately UNCHANGED: a lion in his jump arc is still
/// a target for a body — that is the settled law of the strike window
/// and of `throw_reach_covers` (2026-11-30), and widening the ladder
/// law to the air would make a jump an escape from every animal in the
/// game, which no report asked for.
#[test]
fn a_lion_on_a_ladder_is_nothing_to_attack_until_he_stands_again() {
    let object = worm();
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the lizard is an actor");
    let terrain = flat();
    for _ in 0..60 {
        animal.step(PHYS_DT, &terrain, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    // Inside the body's reach at the same height the standing case below
    // is asked at, but hanging: a hand on a rung and no footing of his
    // own, which is what `Lion::gripping` is.
    for _ in 0..200 {
        animal.step(PHYS_DT, &terrain, (animal.centre + 20.0, 680.0), LionStance::Hanging, 700.0);
        assert!(!animal.attacking, "a lion on a rung is not a target");
    }
    // His hand comes off the rung onto the platform beside the animal:
    // the same body at the same place, and now the gesture is asked.
    animal.step(PHYS_DT, &terrain, (animal.centre + 20.0, 680.0), LionStance::Standing, 700.0);
    assert!(animal.attacking, "standing again, in the same place, is the ask");
}

/// The air keeps its answer (the boundary of the ladder law above): the
/// body's reach is a contact, and contact has never needed the landing
/// first. What the air does not get is a THROWN weapon — that law is
/// `a_lion_in_the_air_waits_for_his_landing_to_be_a_target`, and it is
/// unchanged.
#[test]
fn a_lion_in_his_arc_is_still_a_bite() {
    let walker = flat();
    let mut animal =
        Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).expect("the lizard is an actor");
    for _ in 0..60 {
        animal.step(PHYS_DT, &walker, (5000.0, 680.0), LionStance::Standing, 700.0);
    }
    // The very same body at the very same height the hanging lion was
    // refused at — only the stance differs.
    animal.step(PHYS_DT, &walker, (animal.centre + 20.0, 680.0), LionStance::Airborne, 700.0);
    assert!(animal.attacking, "the same body mid-air still asks the bite");
}

/// ZARIA.02's records place their walkers under their own floor —
/// the law and its cited override are on `catch_in_the_ground`. The
/// three cases are the whole rule: a body UNDER the surface is stood
/// on it; a body the surface already holds, and a body the surface is
/// under, are the record's own placements and stand untouched.
#[test]
fn the_ground_catches_an_animal_the_placement_buried() {
    let object = worm(); // foot line as placed: 650 + 31 = 681
    let buried =
        Terrain::from_polylines(&[vec![PointI32 { left: 0, top: 670 }, PointI32 { left: 900, top: 670 }]], 700.0);
    let mut animal =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the worm is placed");
    assert_eq!(animal.foot_line, 681.0, "as authored: the foot line stands 11 px under the surface");
    creatures::catch_in_the_ground(&mut animal, &buried);
    assert_eq!(animal.foot_line, 670.0, "the level's surface catches it");
    assert!(animal.grounding.is_some(), "and it stands on that surface, not falls through it");
    for _ in 0..120 {
        animal.step(PHYS_DT, &buried, (5000.0, 690.0), LionStance::Standing, 700.0);
    }
    assert_eq!(animal.foot_line, 670.0, "and keeps standing while it walks");

    // A body the ground already holds: caught by nothing, because the
    // record's placement reads true — every ZARIA.01 animal is this
    // case, and the bundle pin below says so for all of them at once.
    let held =
        Terrain::from_polylines(&[vec![PointI32 { left: 0, top: 681 }, PointI32 { left: 900, top: 681 }]], 700.0);
    let mut standing =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the worm is placed");
    creatures::catch_in_the_ground(&mut standing, &held);
    assert_eq!(standing.foot_line, 681.0, "on its ground already: the authored place stands");

    // A body the ground is under: it falls its own way, as ever.
    let free =
        Terrain::from_polylines(&[vec![PointI32 { left: 0, top: 690 }, PointI32 { left: 900, top: 690 }]], 700.0);
    let mut falling =
        Creature::from_placed(0, &object, FRAME, Tunables::default(), None, None).expect("the worm is placed");
    creatures::catch_in_the_ground(&mut falling, &free);
    assert_eq!(falling.foot_line, 681.0, "above its ground: nothing moves it at load");
    let _ = &mut falling;
}

/// The consistency half of that law, read off the first level's own
/// bundle: ZARIA.02-style placement buries nothing there — every
/// animal of ZARIA.01 stands where its record placed it, before and
/// after the catch. (The pin reads the manifest's own ground; the
/// palms and walls the load adds over it are pinned by the level's
/// own goldens.)
#[test]
fn zaria_01_s_animals_are_placed_on_their_ground_and_the_catch_touches_none() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut checked = 0;
    for (frame_index, object) in manifest.objects.iter().enumerate() {
        if !is_actor(object, None, None) {
            continue;
        }
        let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
        let rest = &sheet.frames[creatures::rest_frame(object)];
        let mut animal = Creature::from_placed(
            frame_index,
            object,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
            None,
        )
        .expect("the animal is placed");
        let born = (animal.centre, animal.foot_line);
        creatures::catch_in_the_ground(&mut animal, &terrain);
        assert_eq!(
            (animal.centre, animal.foot_line),
            born,
            "the {} at ({},{}) stands where ZARIA.01 placed it — the catch moves nothing here",
            object.kind,
            object.pos.left,
            object.pos.top
        );
        checked += 1;
    }
    assert!(checked >= 7, "the level's whole roster was asked: {checked}");
}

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

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}

/// ZARIA.02 the same way — the census level (docs/roadmap/v0.3-0.9.md
/// §CENSUS, ZARIA.02): twelve animals named by `ZWIERZ2.DES`, and the
/// acceptance line requires all twelve alive and shaped as their
/// records describe.
fn zaria02() -> Manifest {
    crate::level::cached_manifest("zaria-02")
}

/// RAN.01 the way the game reads it — the bundle the cook carries, with
/// its five `GPTAK_RA` flock birds and the one `SEP_RAN` the level
/// places itself.
fn ran() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}

/// THE LEVEL'S OWN BIRD SITS THE ROCK HIS LEVEL DREW (the user,
/// 2026-12-07, three times: "that model should sit on stone after after
/// lava eruption part before start of boss fight", corrected the same day
/// — "one mistake, fight with sep should be in the middle of vulcans with
/// lava" — and refused the floor the next day: "siting sep model is to
/// low should sit on rock not below"). Asked on the shipped records:
/// `SEP_RAN` stands at his own post, 14 800 between the eruption columns,
/// and the rock under him is the one the level's own first-layer picture
/// draws at that column — not the walking floor of the band under it
/// (`layer_art::tests::the_rock_under_the_levels_own_bird_is_its_own_
/// post` measures the shipped picture against the record's post). This
/// replaces the sitting's sixth word, which held the same bird out of
/// its picture until the level's end stage (x=25 600) and flew it the
/// arena — the record's own post is its stage.
#[test]
fn a_levels_own_bird_sits_its_stone_in_the_middle_of_its_volcanoes() {
    let manifest = ran();
    let record = |kind: &str| manifest.objects.iter().find(|object| object.kind == kind).expect("RAN.01 places it");
    assert_eq!(record("SEP_RAN").pos, PointI32 { left: 14_800, top: 230 }, "the one bird `PTAKI.DES` writes itself");
    assert_eq!(record("SEP_RAN").bounds, None, "with no generator's strip");
    assert!(record("GPTAK_RA").bounds.is_some(), "…and the flock birds have theirs");
    assert!(crate::level_build::the_levels_own_bird(record("SEP_RAN")), "the level's own bird");
    assert!(!crate::level_build::the_levels_own_bird(record("GPTAK_RA")), "not one of its flocks");

    let air = crate::level_build::the_air_the_level_authors(&manifest);
    let build = |kind: &str| {
        let object = record(kind);
        let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
        let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
        let rest = &sheet.frames[rest_frame(object)];
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, None)
            .expect("the animal is an actor")
    };
    let mut animals = vec![build("SEP_RAN"), build("GPTAK_RA")];

    // HIS STONE IS THE ROCK THE LEVEL DREW, not the floor under it. The
    // picture's face at his column (`plan1`'s, pinned against the shipped
    // art in `layer_art::tests::the_rock_under_the_levels_own_bird_is_its_
    // own_post`) stands at y=237; the `ran.blk` plate 14 450…14 950 at
    // y=339 is the floor of the band and the walk route (`--spawn
    // 14700,339`) stands on THAT. Both are inside the reach, so the order
    // is the law: the picture is asked first, and the seat is the rock.
    let floor: Vec<PointI32> =
        [(14_450, 339), (14_950, 339)].iter().map(|(x, y)| PointI32 { left: *x, top: *y }).collect();
    let terrain = Terrain::from_polylines(&[floor], 1_000.0);
    let painted =
        crate::layer_art::PaintedGround { for_a_ride: vec![[14_450.0, 237.0, 14_950.0, 400.0]], end_stage: None };
    let before = (animals[0].centre, animals[0].foot_line);
    crate::level_build::seat_the_levels_own_bird(&mut animals, &manifest, &painted, &terrain);

    assert!(animals[0].is_perched_on_stone(), "the level's own bird is the perched one");
    assert!(!animals[1].is_perched_on_stone(), "a bird the generator authored is not");
    assert_eq!(
        (animals[0].centre, animals[0].foot_line),
        (14_800.0, 237.0),
        "its feet on the rock at its post, not the floor of the band (it was built at {before:?})"
    );
    assert_eq!(animals[0].spawn, (14_800.0, 237.0), "and its post IS the stone: no return to the air it was placed in");
    // AND THE LOAD SAYS WHAT GROUND HIS STAGE IS FOUGHT OVER: the walking
    // ground under his stone, named by that polyline's own two ends AND its
    // own line — the same plate the arena law brings the level's ride down
    // onto. Asked at his post, not at his rock: RAN.01 lays `ran.blk` at
    // x=14 450…14 950 on y=339 and stands its volcanoes and its crown on
    // it. The line is part of what he is told because the height he holds
    // in the air is measured from that ground, not from his rock
    // (`creatures::fight::BOSS_FLIGHT_LIFT_PX`).
    assert_eq!(
        animals[0].stage_ground,
        Some((14_450.0, 339.0, 14_950.0)),
        "his circle is bounded by the ground his level laid under him, and its line is what his flight is measured from"
    );
    assert_eq!(animals[1].stage_ground, None, "a bird of a flock is told nothing: its strip is its own record");
    assert!(animals[0].in_the_picture(0.0), "it is in its level from the first frame — the end-stage law is gone");
    assert!(animals[1].in_the_picture(0.0), "as is every other animal");

    // NO PICTURE, NO SEAT: a level whose first layer is scenery takes the
    // walking ground its records lay under the post — and with neither, it
    // keeps the line its record wrote and the load says so. (The `warn` is
    // the record-not-found fallback every such answer in this engine makes.)
    let mut adrift = vec![build("SEP_RAN")];
    crate::level_build::seat_the_levels_own_bird(
        &mut adrift,
        &manifest,
        &crate::layer_art::PaintedGround::default(),
        &terrain,
    );
    assert_eq!(adrift[0].foot_line, 339.0, "the band's floor, 44 px under his feet, carries him when no picture does");
    let empty = Terrain::from_polylines(&[], 1_000.0);
    let mut adrift = vec![build("SEP_RAN")];
    crate::level_build::seat_the_levels_own_bird(
        &mut adrift,
        &manifest,
        &crate::layer_art::PaintedGround::default(),
        &empty,
    );
    assert_eq!(adrift[0].foot_line, 295.0, "and with nothing under him at all he keeps the line his record built");

    // NOT OF THE FLOCK'S STREAM. It has no strip, so the stream has no
    // sky to re-point for it and no wait to draw: it sits, and the walk
    // answers it as the still sentry it already knows.
    let (perched_bounds, flock_bounds) = (animals[0].bounds, animals[1].bounds);
    flow(&mut animals, (5_000.0, 6_700.0), &mut creatures::FlockDraw::new(Some(1)));
    assert_eq!(animals[0].bounds, perched_bounds, "the flow does not re-point a bird that has no strip");
    assert_eq!(animals[0].foot_line, 237.0, "nor puts it anywhere but his stone");
    assert_eq!(animals[0].flock_wait, 0.0, "and no wait is drawn for a bird that never leaves");
    assert_ne!(animals[1].bounds, flock_bounds, "…while the flock bird takes the view's sky, as ever");

    // AND IT STANDS THERE. Stepped at the balloon it is fighting, its
    // walk has no intent to reach: it keeps its feet on the stone and
    // answers what comes into its window with its own `damage=20`.
    animals[0].step(PHYS_DT, &terrain, (14_760.0, 320.0), LionStance::Airborne, 1_000.0);
    assert!(
        animals[0].foot_line <= 237.0 + crate::creatures::STEP_TOL && (animals[0].centre - 14_800.0).abs() < 1.0,
        "the boss left his stone: ({}, {})",
        animals[0].centre,
        animals[0].foot_line
    );
}

/// THE STAGE THE LEVEL'S OWN BIRD WRITES IS RUN OFF HIS OWN LEAF (the
/// user's eleventh word on RAN.01, 2026-12-07: "in the middle of the lava
/// volcanoes, the character should get out of the balloon, after which the
/// vulture should take flight and drop bombs on the lion walking on the
/// ground; after a while, it should stop", and 2026-12-08 on how it ends:
/// "vulture fly out"). Nothing here is the engine's invention except the
/// two intervals the records do not state (`BOSS_FIGHT_SECONDS`,
/// `BOSS_BOMB_SECONDS`) and the word that walks his circle: the states,
/// their physics and their edges are `SEP_RAN`'s own rows.
#[test]
fn the_levels_own_bird_fights_the_fight_his_own_leaf_writes() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
    let build = || {
        let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
        let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
        let rest = &sheet.frames[rest_frame(object)];
        let air = crate::level_build::the_air_the_level_authors(&manifest);
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, None)
            .expect("the bird is an actor")
    };
    let props = Tunables::default();
    // The lion, far away: nothing in this test is about his body reaching
    // the bird, only about what the bird's own record does once it runs.
    let far = (18_000.0, 900.0);
    let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;
    // His machine's states are indexes into his own `anims` — the picture
    // it draws and the state it runs are the same rows — so the name of
    // the state he is in is read back out of the record.
    let state =
        |bird: &Creature| object.anims[bird.running_fight.as_ref().expect("his machine runs").state].state.clone();

    // THE READ. His leaf is a whole machine — a rest state whose `K_GEN1`
    // rises, flight states that walk a circle on `K_GEN2`, and leaving
    // states — so it is run by its own record and not by this engine's
    // animal AI. At the build he waits: the machine has not been asked.
    let mut bird = build();
    assert!(bird.has_own_fight(), "SEP_RAN's leaf writes the whole machine, so this engine runs it and not its walk");
    assert!(bird.fight_waits(), "…and at the load it waits, on the one word its rest state answers");
    assert!(!bird.fighting(), "nothing of it runs before that word");
    assert!(bird.start_his_fight(), "the rise IS the rest state's edge, `K_GEN1 → A_START_FLY`");
    assert_eq!(state(&bird), "A_START_FLY", "and the machine begins where its record says");

    // HIS OWN ROWS LEAD ON WHEN THEY END. `[A_START_FLY]` writes eight
    // rows of 250 ms and an `AC_BREAK_NEXT` to `[A_FLY_L]`: the take-off
    // runs its two seconds and the circle begins, with no word from
    // anyone. The take-off is also the one state that CARRIES him: over
    // its rows he rises to the line this engine states
    // (`BOSS_FLIGHT_LIFT_PX`, the thirteenth word's "boss should fly bit
    // higher", 2026-12-08 — his own `G=-50,-40` under a `(40,10)` cap
    // would carry him 20 px, which is the number cited there). And the
    // first flight state names no force on that axis, which is this
    // engine's word to hold the height he reached — no flight state of
    // his climbs.
    let seated = bird.foot_line;
    for _ in 0..steps(2.0) + 4 {
        bird.step_fight(PHYS_DT, far);
    }
    assert_eq!(state(&bird), "A_FLY_L", "the take-off's rows run out and its own AC_BREAK_NEXT leads on");
    assert!(
        (bird.foot_line - (seated - props.boss_flight_lift_px)).abs() < 1.0,
        "the take-off's rows carry him to the stated line and no past it: {} → {}, asked to reach {}",
        seated,
        bird.foot_line,
        seated - props.boss_flight_lift_px
    );
    let held = (bird.centre, bird.foot_line);
    for _ in 0..steps(3.0) {
        bird.step_fight(PHYS_DT, far);
    }
    assert_eq!(state(&bird), "A_FLY_L", "…and the leg holds until a word leads on, because no word else is written");
    assert!(
        (bird.foot_line - held.1).abs() < 1.0,
        "a flight state that writes no vertical force holds its height: {} → {}",
        held.1,
        bird.foot_line
    );

    // THE CIRCLE IS HIS OWN STATES' ORDER. Each `K_GEN2` walks him one
    // state of `[A_FLY_L] → [A_FLY_TR] → [A_FLY_R] → [A_FLY_TL]`, and
    // `[A_FLY_TL]`'s rows answer their own end with `AC_BREAK_NEXT` back
    // to `[A_FLY_L]` — the record closes the circle itself.
    for next in ["A_FLY_TR", "A_FLY_R", "A_FLY_TL"] {
        bird.fight_signal("K_GEN2");
        bird.step_fight(PHYS_DT, far);
        assert_eq!(state(&bird), next, "K_GEN2 is the word his states answer to walk the circle");
    }
    for _ in 0..steps(1.0) + 3 {
        bird.step_fight(PHYS_DT, far);
    }
    assert_eq!(state(&bird), "A_FLY_L", "and his held state's own rows close the circle, on AC_BREAK_NEXT");

    // A STATE THAT WRITES NO FORCE WRITES A PLACE TO HOLD. `[A_FLY_TR]`
    // names no force and no gravity at all; carrying the speed the state
    // before it left behind had this bird out of his own level (measured
    // the day this law was written: 40 px higher and 300 px further west
    // every interval). Asked again from a fresh bird: the held state
    // stands still.
    let mut bird = build();
    bird.start_his_fight();
    for _ in 0..steps(2.2) {
        bird.step_fight(PHYS_DT, far);
    }
    bird.fight_signal("K_GEN2");
    bird.step_fight(PHYS_DT, far);
    assert_eq!(state(&bird), "A_FLY_TR", "the leg his K_GEN2 leads into is the held one");
    let held = (bird.centre, bird.foot_line);
    for _ in 0..steps(2.0) {
        bird.step_fight(PHYS_DT, far);
    }
    assert!(
        (bird.centre - held.0).abs() < 1.0 && (bird.foot_line - held.1).abs() < 1.0,
        "the state that writes no force holds its place: ({:.0},{:.0}) → ({:.0},{:.0})",
        held.0,
        held.1,
        bird.centre,
        bird.foot_line
    );

    // THE RHYTHM AND ITS END. While a flight state runs he lets go of the
    // body his leaf attaches to him once per `BOSS_BOMB_SECONDS`, and the
    // engine raises his own leaving word at `BOSS_FIGHT_SECONDS` — the
    // word of 2026-12-07's "after a while, it should stop", his leaf
    // stating no length. What is pinned is the rhythm: bodies at the
    // stated interval, one per interval, and none once he is going.
    let mut bird = build();
    bird.start_his_fight();
    let mut when = Vec::new();
    for tick in 0..steps(props.boss_fight_seconds + 1.0) {
        bird.step_fight(PHYS_DT, far);
        if bird.fight_bomb_due() {
            when.push(tick);
        }
    }
    assert!(when.len() >= 3, "he drops at the interval the engine states, not once and never again");
    for pair in when.windows(2) {
        let gap = pair[1] - pair[0];
        assert!(
            gap.abs_diff(steps(props.boss_bomb_seconds)) <= 1,
            "two bodies came {} ticks apart, not the stated {}",
            gap,
            steps(props.boss_bomb_seconds)
        );
    }
    assert!(bird.leaving_his_fight(), "and at the length the engine states, his OWN leaving word is raised");
    assert!(!bird.fight_bomb_due(), "…and a bird that is going is not still dropping");
}

/// A LIFE SPENT MID-STAGE STARTS THE STAGE'S CLOCK AGAIN (the user's word
/// on this same boss, 2026-12-10: "fail during boss fight should reset
/// timer of waiting to boss fly away"). The stage's length is the player's
/// UNBROKEN try — `fought` counts from the frame the rising begins and
/// the leaving word is raised at `BOSS_FIGHT_SECONDS` — and a life spent
/// at the map's floor or of his energy wakes the lion again at the spot
/// the level stands him: a bird already two-thirds through his circle
/// would fly out seconds into the new life, ending a stage the player
/// never fought. `Creature::stand_down_to_his_stone` is that law, and
/// this asks it of the record's own length: a bird flown HALF a stage
/// and stood down must still hold the WHOLE one from the restart — the
/// same `boss_fight_seconds + 1` of steps that ends any other stage
/// finds him leaving — while his body went back to the stone the level
/// seated him on and his machine waits on its one word again, exactly
/// as at the load. What is NOT called back: a bird already in his
/// leaving states finished his stage on his own terms, and no lost life
/// takes a won stage back (the thirty-first word's paid crown stands).
#[test]
fn a_life_spent_mid_stage_starts_the_birds_clock_again() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = crate::level_build::the_air_the_level_authors(&manifest);
    let props = Tunables::default();
    let far = (18_000.0, 900.0);
    let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;
    let mut bird = Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, air, None)
        .expect("the bird is an actor");
    bird.sit_his_stone(14_800.0, 237.0); // the stone and line RAN.01 seats its bird at (its load law, `seat_the_levels_own_bird`)

    // HALF A STAGE, THEN THE LIFE. The machine runs, nowhere near its
    // leaving — and then `lose_a_life` asks what it asks of every body.
    bird.start_his_fight();
    for _ in 0..steps(props.boss_fight_seconds * 0.5) {
        bird.step_fight(PHYS_DT, far);
    }
    assert!(bird.fighting() && !bird.leaving_his_fight(), "mid-stage: running, and not yet going");
    let flown = (bird.centre, bird.foot_line);
    bird.stand_down_to_his_stone();
    assert!(!bird.fighting(), "the spent life stops his machine");
    assert!(bird.fight_waits(), "…and it waits again as at the load, on the one word its rest state answers");
    assert!(
        (bird.centre - 14_800.0).abs() < 1.0 && (bird.foot_line - 237.0).abs() < 1.0,
        "his body is back on the stone, not the air it reached: ({:.0},{:.0}) → ({:.0},{:.0})",
        flown.0,
        flown.1,
        bird.centre,
        bird.foot_line,
    );

    // THE CLOCK, ASKED OF THE RECORD'S OWN LENGTH: from the restart he
    // still holds the whole stage. A bird never stood down is LEAVING
    // at `boss_fight_seconds + 1` of steps (the pin above); this one,
    // asked at its HALF plus a minute, is not — and at the whole
    // length from the restart it is.
    bird.start_his_fight();
    for _ in 0..steps(props.boss_fight_seconds * 0.5 + 1.0) {
        bird.step_fight(PHYS_DT, far);
    }
    assert!(!bird.leaving_his_fight(), "the clock ran from the restart, not from the first rising");
    for _ in 0..steps(props.boss_fight_seconds * 0.5 + 1.0) {
        bird.step_fight(PHYS_DT, far);
    }
    assert!(bird.leaving_his_fight(), "…and at the whole length from the restart, his own leaving word is raised");

    // A STAGE ALREADY GOING IS NOT TAKEN BACK.
    bird.stand_down_to_his_stone();
    assert!(
        bird.leaving_his_fight() && bird.fighting(),
        "a finished stage keeps its leaving states: the prize was paid"
    );
}

/// THE STAGE MACHINE ASKS THE WORDS ITS OWN FLIGHT ROWS WRITE, AT THE MOMENT THE
/// STATE BEGINS (`creatures::fight::FightState::word`, `RunningFight::word`; the
/// law: `docs/engine-conventions.md`, §A STATE'S ROW WORD IS ASKED AT THE ROW
/// ITS RECORD NAMES IT). RAN.01's `SEP_RAN` leaf writes two: `[A_START_FLY]`
/// `sample=9` with `smpauto` on its first row — `vulstart.wav`, the take-off —
/// and `[A_FLY_R1]` `sample=10` on its first row — `vulture.wav`. This machine
/// has no row-indexed clock, its picture is its own (`StagePicture`, and the
/// reason is there), so what it can honour is the word a state asks AS IT BEGINS,
/// which is what both of these records write. Asked once per entry, never per
/// tick. And the honest half of this pin: nothing further is asked for walking
/// his circle, because `[A_FLY_R1]` is no state the `K_GEN2` circle walks
/// (`[A_FLY_L] → [A_FLY_TR] → [A_FLY_R] → [A_FLY_TL]`, measured on the shipped
/// leaf 2026-12-10) — so `vulture.wav` is a row of this level's list that no
/// state any run of it reaches, named here rather than worked around.
///
/// IT WALKS THE DRAIN THE GAME USES (`Creature::call_to_ask`), not the slot
/// under it, because that is where the law about the flock's call (docs
/// engine-conventions.md, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE) could have
/// taken this word away: this bird has no call of his own, and a drain that
/// asked only a call would leave his take-off silent. It did exactly that for
/// one pass, the same day, and the run's own census caught it — `row 9` went
/// from one start to none.
#[test]
fn the_levels_own_bird_asks_the_words_his_flight_rows_write() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = crate::level_build::the_air_the_level_authors(&manifest);
    let mut bird =
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, None)
            .expect("the bird is an actor");
    let the_word = |bird: &mut Creature| bird.call_to_ask();
    // The DRAIN, not the slot: `combat::answer_the_animals_rows` asks an
    // animal's words through `call_to_ask`, and this bird has no CALL — its
    // running state names no sample — so a drain that returned early on that
    // would swallow his take-off. (It did, for one pass, 2026-12-10.)
    assert_eq!(bird.call_word, None, "no word of his run state, so no call of his own to move to a blow");
    assert_eq!(bird.call_at, None, "…and no strike carrying one");
    let far = (18_000.0, 900.0);
    let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;

    // THE RECORD, read the way this engine reads it: the two states that name a
    // sample are the take-off and `[A_FLY_R1]`, and both name it on row 0.
    let names_a_sample = |state: &str| object.anims.iter().find(|anim| anim.state == state)?.sound.clone();
    assert_eq!(
        names_a_sample("A_START_FLY").as_ref().map(|(sample, rows)| (*sample, rows.clone())),
        Some((9, vec![0]))
    );
    assert_eq!(names_a_sample("A_FLY_R1").as_ref().map(|(sample, rows)| (*sample, rows.clone())), Some((10, vec![0])));

    // THE TAKE-OFF'S WORD, at the moment its state begins and once.
    bird.start_his_fight();
    assert_eq!(the_word(&mut bird), None, "the word waits for the tick its state begins on");
    bird.step_fight(PHYS_DT, far);
    assert_eq!(
        the_word(&mut bird),
        Some(9),
        "row 9 of the level's list is `vulstart.wav`, the row its `[A_START_FLY]` names"
    );
    assert_eq!(the_word(&mut bird), None, "one ask for the state, not one per tick");
    for _ in 0..steps(2.0) + 4 {
        bird.step_fight(PHYS_DT, far);
        assert_eq!(the_word(&mut bird), None, "…and nothing further while its rows run");
    }

    // WALKING HIS CIRCLE ASKS NOTHING: none of the states the `K_GEN2` circle
    // walks names a sample, and the one flight state that does — `[A_FLY_R1]` —
    // is not among them.
    for next in ["A_FLY_TR", "A_FLY_R", "A_FLY_TL"] {
        bird.fight_signal("K_GEN2");
        bird.step_fight(PHYS_DT, far);
        assert_eq!(
            object.anims[bird.running_fight.as_ref().expect("his machine runs").state].state.as_str(),
            next,
            "K_GEN2 walks the circle his own states wrote"
        );
        assert_eq!(the_word(&mut bird), None, "and the state it leads into asks no word of the level's list");
    }
}

/// A STAGE PICTURES ITS OWN ANIMATION, ONCE — AND WHERE IT HAS ONLY A POSE
/// IT BORROWS THE WING, TURNED THE WAY THE BODY FLIES (the user, 2026-12-09
/// and 2026-12-10, at this same boss, in thirteen words at one picture,
/// ending with the answer named outright: "use same animation like on start
/// when boss is on air"; "use animation of fly with flapping like on
/// vegining"; and "now i dont see animation of rotating when boss change
/// direction". Their word on what the record is worth: "in orginal game it
/// was bugged". The law and every refused reading are at
/// `super::fight::StagePicture`; what is pinned here are the record's own
/// words that law is read from.)
///
/// PINNED FROM THE RECORD AND HIS ART: the take-off rows and the way his
/// row-end edge hands him to flying — the way every row of the wing loop
/// stands, corroborated OFF HIS PACKED PIXELS (his head west on every
/// take-off row while his silhouette rises and falls: the only beating wing
/// the sheet holds); which of his states carry an animation and which carry
/// one posed frame — for this bird the animated ones are exactly his turns,
/// `[A_FLY_TR]` and `[A_FLY_TL]`, and the posed ones are his straight
/// flights. Then eight seconds of his stage is asked of the engine: a posed
/// state draws the wing from its first row, forward, round after round,
/// never a held row or a reversed step, flipped exactly when his body flies
/// the way it does not stand; a turning state draws its own arc through,
/// once, never flipped, ending on the pose it reaches. The rocking arc seen
/// as a STRAIGHT-FLY picture stays refused — it is his turn that wants it,
/// at the moments his own states turn him.
#[test]
#[allow(clippy::too_many_lines)]
fn the_levels_own_birds_picture_is_the_way_he_flies() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
    let his_state = |state: &str| {
        object.anims.iter().find(|anim| anim.state == state).unwrap_or_else(|| panic!("his leaf writes [{state}]"))
    };
    let frames_of = |state: &str| his_state(state).timeline.iter().map(|(frame, _, _)| *frame).collect::<Vec<_>>();
    let ms_of = |state: &str| his_state(state).timeline.iter().map(|(_, ms, _)| *ms).collect::<Vec<_>>();
    assert_eq!(frames_of("A_START_FLY"), (0..=7).collect::<Vec<_>>(), "the way in is the take-off's own rows");
    assert_eq!(frames_of("A_FLY_L"), [8], "the west pose, named by one state");
    assert_eq!(frames_of("A_FLY_TR"), (9..=14).collect::<Vec<_>>(), "the way from it to the east pose");
    assert_eq!(frames_of("A_FLY_R"), [15], "the east pose, named by one state");
    assert_eq!(frames_of("A_FLY_TL"), (16..=20).collect::<Vec<_>>(), "and the way back");
    let drives = |state: &str| his_state(state).physics.as_ref().map_or(0.0, |p| p.accel[0] + p.gravity[0]);
    assert!(drives("A_FLY_L") < 0.0 && drives("A_FLY_R") > 0.0, "the poses' states drive him the way their names say");
    assert!(
        ["A_FLY_TR", "A_FLY_TL"].iter().all(|state| drives(state) == 0.0),
        "and the states between drive him nowhere — they carry his body, they do not fly it"
    );
    let (west_pose, east_pose) = (8usize, 15usize);
    // His cycle, in the order his own states write it — the order his sheet
    // lays his frames too, which is the proof nothing here is invented.
    let cycle: Vec<usize> =
        ["A_FLY_L", "A_FLY_TR", "A_FLY_R", "A_FLY_TL"].iter().flat_map(|state| frames_of(state)).collect();
    assert_eq!(cycle, (8..=20).collect::<Vec<_>>(), "his states' rows are his sheet's own order");

    let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let rest_sheet =
        manifest.sheets.iter().find(|s| s.name == object.anims[run_index].sheet).expect("its art is baked");
    let flight_sheet =
        manifest.sheets.iter().find(|s| s.name == his_state("A_FLY_L").sheet).expect("his flight art is baked");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");

    // WHICH WAY EACH OF HIS PICTURES STANDS, measured off the packed PNG and
    // not read by eye: how far his HEAD — the one red part of him — sits from
    // the anchor the frame is placed by. Negative is west of his own ground
    // point, and that is what a player reads as the way the bird is pointed.
    let pixels = crate::assets::decode_png(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01").join(&flight_sheet.png),
    )
    .expect("his flight sheet is baked");
    let leans = |frame: usize| -> (i32, i32) {
        let art = &flight_sheet.frames[frame];
        let (mut sum, mut inked, mut head, mut heads) = (0i64, 0i64, 0i64, 0i64);
        for dy in 0..art.height {
            for dx in 0..art.width {
                let px = pixels.get_pixel(art.left + dx, art.top + dy);
                if px[3] == 0 {
                    continue;
                }
                sum += i64::from(dx);
                inked += 1;
                if i32::from(px[0]) > 140 && i32::from(px[1]) < 90 && i32::from(px[2]) < 90 {
                    head += i64::from(dx);
                    heads += 1;
                }
            }
        }
        let ink = (sum / inked.max(1)) as i32 - art.anchor.left;
        let beak = (head / heads.max(1)) as i32 - art.anchor.left;
        (ink, beak)
    };
    let (west_ink, west_head) = leans(west_pose);
    let (east_ink, east_head) = leans(east_pose);
    assert!(
        west_ink < -20 && east_ink > 20 && west_head < 0 && east_head > 0,
        "his two poses are the ends of one rock across his own ground point: {} px of ink and {} px of head, {} px and {} px",
        west_ink,
        west_head,
        east_ink,
        east_head
    );
    let (mid_west, mid_east) = (leans(11), leans(17));
    assert!(
        mid_west.0.abs() < 4 && mid_east.0.abs() < 4,
        "and the frames between pass back over his ground point, wings sweeping — {} px at 11, {} px at 17: one arc, not two animations",
        mid_west.0,
        mid_east.0
    );
    // THE ARC HIS RECORD'S FLIGHT STATES DRAW — measured, and cited, because
    // it is what his words named as turning and spinning, and it is what this
    // engine no longer walks. His states keep only its physics. Its two ends
    // are unmistakable, and the frames at its middle are his wings straight
    // over his own body: 8…10 sit west of his ground point,
    // 12…16 sit east of it, and 11, 17, 18 sit ON it, wings overhead. Said
    // plainly because it is what the art shows — where a mid-arc frame belongs
    // is not something his art settles, and this engine follows his own states,
    // which do: a state that carries him from one pose to the other splits at
    // the row nearest their middle.
    let head_of = |frame: usize| leans(frame).1;
    assert!(
        [8, 9, 10, 19, 20].iter().all(|frame| head_of(*frame) < -25)
            && [12, 13, 14, 15, 16].iter().all(|f| head_of(*f) > 20),
        "the ends of his arc are not where his art puts them: {:?}",
        (8..=20).map(|frame| (frame, head_of(frame))).collect::<Vec<_>>()
    );
    assert!(
        [11, 17, 18].iter().all(|frame| head_of(*frame).abs() < 30),
        "his mid-arc frames are his wings overhead, not a third pose: {:?}",
        [11, 17, 18].iter().map(|frame| (frame, head_of(*frame))).collect::<Vec<_>>()
    );

    // HIS ROWS ARE AUTHORED, NOT INVENTED. His wave is walked at the
    // take-off's own lengths and no others.
    assert_eq!(ms_of("A_START_FLY"), [250; 8], "his take-off is eight authored rows of 250 ms");
    assert_eq!(ms_of("A_FLY_L"), [400], "the west pose is one authored row of 400 ms");
    assert_eq!(ms_of("A_FLY_TR"), [200; 6], "and the leg it carries him through is six of 200 ms");

    // AND HIS TAKE-OFF HANDS HIM WEST at its own row-end — that hand-off is
    // the way every row of his wave stands. CITED, NOT DROPPED: the same
    // state's own `F` pushes him east, contradicting its art and its own
    // edge inside one state; the body follows `F` (the arena's own test
    // watches him fly), the picture follows the edge and the art.
    let handed = his_state("A_START_FLY")
        .transitions
        .iter()
        .find(|(_, word)| word == "AC_BREAK_NEXT")
        .map(|(to, _)| to.as_str())
        .expect("his take-off closes on its own row-end");
    assert_eq!(handed, "A_FLY_L", "and it hands him to the west state");
    assert!(drives(handed) < 0.0, "which flies him west — so his take-off's rows stand west");

    // AND THE TWO POSES OF THAT ARC ARE THE FRAMES HIS OWN STATES NAME: the
    // west-leaning end is `[A_FLY_L]`'s single row and the frame his own west
    // way OFF the arena draws, the east-leaning end is `[A_FLY_R]`'s and his
    // east way out. The record itself says which end of the arc is which way.
    assert_eq!(frames_of("A_ODLOT_L"), [west_pose], "his west way out of the picture draws the west pose");
    assert_eq!(frames_of("A_ODLOT_R"), [east_pose], "and his east way out draws the east pose");

    let rest = &rest_sheet.frames[rest_frame(object)];
    let air = crate::level_build::the_air_the_level_authors(&manifest);
    let props = Tunables::default();
    let mut bird = Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, air, None)
        .expect("the bird is an actor");
    let far = (18_000.0, 900.0);
    let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;
    let dedup = |frames: &[usize]| -> Vec<usize> {
        frames.iter().copied().fold(Vec::new(), |mut kept, frame| {
            if kept.last() != Some(&frame) {
                kept.push(frame);
            }
            kept
        })
    };

    // WHAT HIS TAKE-OFF ROWS ARE, MEASURED OFF THE PACKED PIXELS: a wing
    // beating. His head sits WEST of his own ground point on EVERY row, and
    // his silhouette RISES AND FALLS around it — wings up at one row, wings
    // down at the next-to-last, and that last row ends where the west pose
    // his own edge names begins. It is the only beating wing his sheet holds;
    // the rocking arc above, which moves his body and not his wings, is what
    // "looks like spinning, not flying" refused.
    let heads: Vec<i32> = (0..=7).map(head_of).collect();
    assert!(heads.iter().all(|lean| *lean < -10), "his take-off faces west on every row: {heads:?}");
    let tallest = (0..=7).map(|frame| flight_sheet.frames[frame].height).max().expect("rows");
    let shortest = (0..=7).map(|frame| flight_sheet.frames[frame].height).min().expect("rows");
    assert!(
        tallest >= 85 && shortest <= 55,
        "his own height rising and falling around that west-sited head IS the wing going up and down: {tallest} px over {shortest} px"
    );

    // HIS WING IS THE TAKE-OFF ITSELF — the same rows the record gives
    // `[A_START_FLY]`: 0…7 at 250 ms, no filter, no reordering, no second
    // table. What his record calls the BEGINNING of the flight is its
    // straight flight ("use same animation like on start when boss is on
    // air"; "use animation of fly with flapping like on vegining").
    let wave = frames_of("A_START_FLY");
    assert_eq!(wave, (0..=7).collect::<Vec<_>>(), "his wave is his take-off's rows, in their own order");

    // WHICH OF HIS STATES CARRY AN ANIMATION AND WHICH CARRY ONLY A POSE —
    // asked of the record's own rows. The animated ones are exactly his
    // turns, and they picture themselves, once; the posed ones borrow the
    // wing. ("now i dont see animation of rotating when boss change
    // direction" — the arc the previous word refused as a straight-fly
    // picture is his TURN, asked at the moments his own states turn him.)
    let is_pose = |state: &str| {
        let rows = frames_of(state);
        !(rows.len() >= 2 && rows.iter().any(|f| *f != rows[0]))
    };
    assert!(
        is_pose("A_FLY_L") && is_pose("A_FLY_R"),
        "his straight-flight states carry ONE posed frame — they borrow the wing"
    );
    for turning in ["A_FLY_TR", "A_FLY_TL", "A_START_FLY"] {
        assert!(!is_pose(turning), "{turning} carries its own picture — it is drawn once, at its own moment");
    }

    // WHAT HE ACTUALLY DRAWS, over eight seconds of his stage: (the state
    // his machine is in, the frame, the mirror, the way his BODY is flying).
    // His circle is walked as the game walks it — one state per body he
    // lets go, at `boss_bomb_seconds` — the same convention the arena's own
    // test uses.
    bird.start_his_fight();
    type Tick = (usize, usize, bool, Option<Facing>);
    type TickTail = (usize, bool, Option<Facing>);
    let seen: Vec<Tick> = (0..steps(8.0))
        .map(|tick| {
            if tick % steps(props.boss_bomb_seconds) == 0 {
                bird.fight_signal("K_GEN2");
            }
            bird.step_fight(PHYS_DT, far);
            let state = bird.running_fight.as_ref().expect("his machine runs").state;
            let (_, frame, mirrored) = bird.current_frame(object);
            (state, frame, mirrored, super::fight::flying_his_body(bird.speed_across))
        })
        .collect();
    let mut stretches: Vec<(usize, Vec<TickTail>)> = Vec::new();
    for (state, frame, mirrored, flying) in &seen {
        match stretches.last_mut() {
            Some((at, runs)) if *at == *state => runs.push((*frame, *mirrored, *flying)),
            _ => stretches.push((*state, vec![(*frame, *mirrored, *flying)])),
        }
    }
    let state_name = |at: usize| object.anims[at].state.as_str();
    let own_seconds = |state: &str| {
        object
            .anims
            .iter()
            .find(|a| a.state == state)
            .expect("a state he draws")
            .timeline
            .iter()
            .map(|(_, ms, _)| f64::from(*ms) / 1000.0 / f64::from(crate::rows::TIME_FEED_SCALE))
            .sum::<f64>() as f32
    };
    let drawn_of = |runs: &[TickTail]| -> Vec<usize> { dedup(&runs.iter().map(|(f, _, _)| *f).collect::<Vec<_>>()) };

    // EVERY STATE PICTURES ITS OWN THING, FROM ITS OWN BEGINNING. A posed
    // state borrows the wing from its first row, forward, round after
    // round — never a held row, never a reversed step, never a foreign
    // frame. A state that carries an animation carries his TURN: its rows,
    // in their order, once, then held at the last while the state holds —
    // and NEVER MIRRORED, because this art turns inside itself.
    for (at, runs) in &stretches {
        let name = state_name(*at);
        if is_pose(name) {
            let drawn = drawn_of(runs);
            assert!(
                drawn.iter().enumerate().all(|(i, f)| *f == wave[i % wave.len()]),
                "{name} did not borrow the wing from its first row, forward: {drawn:?}"
            );
        } else {
            let own = frames_of(name);
            let drawn = drawn_of(runs);
            assert!(
                drawn.len() <= own.len() && drawn.iter().enumerate().all(|(i, f)| *f == own[i]),
                "{name} did not draw its own picture through, once, never reversed or skipped: {drawn:?} vs {own:?}"
            );
            assert!(
                runs.iter().all(|(_, mirrored, _)| !mirrored),
                "{name}'s picture is his art's own turn — it is never flipped"
            );
            if runs.len() >= steps(own_seconds(name)) as usize {
                assert_eq!(
                    drawn.last(),
                    own.last(),
                    "{name} did not end and HOLD the pose its rows reach: {drawn:?} vs {own:?}"
                );
            }
        }
    }
    assert!(
        stretches.iter().any(|(at, runs)| { is_pose(state_name(*at)) && drawn_of(runs).len() >= 2 * wave.len() }),
        "no straight-flight state of his walked the wing loop twice over — no flap, only a pose"
    );

    // AND BOTH TURNS HAPPEN, FULLY, IN EIGHT SECONDS of the circle as the
    // game walks it: west round to east, east round to west. That is the
    // rotation this word asked to SEE, and it is the record's own drawing
    // at the moments its own states turn him.
    for turning in ["A_FLY_TR", "A_FLY_TL"] {
        let own = frames_of(turning);
        assert!(
            stretches.iter().any(|(at, runs)| state_name(*at) == turning && drawn_of(runs) == own),
            "he never turned the {turning} way through his own arc: {:?}",
            stretches.iter().map(|(at, _)| state_name(*at)).collect::<Vec<_>>()
        );
    }

    // THE WING'S MIRROR IS ASKED OF HIS BODY, not of his state and not of
    // the lion: a loop row is flipped exactly when the way IT STANDS is the
    // way his body is NOT flying. The whole loop stands one way — west, the
    // way his own row-end edge hands him to, measured off his art above —
    // so flying west draws it exactly as authored and flying east mirrors it
    // whole; he is never pointed away from where he is going, and the wing
    // beats the same either way. The engine asks that at the START of each
    // tick, from the speed the previous tick left him with — which is also
    // the only way this test can ask it, and it is stated here so the two
    // orders cannot drift. A hold is not a direction: his record's carrying
    // states write no force, and the picture keeps the facing it had. Turns
    // are excluded — they are never flipped, and were asserted so above.
    // CITED, NOT DROPPED: the general law is that a stage's art is never
    // flipped toward the lion, because his frames carry the turn inside
    // themselves (the forty-third word's "direcion of boss is not synced
    // with animation", 2026-12-09); the flip here is its other half, asked
    // of a wave that must fly both ways.
    let stands = if drives(handed) < 0.0 { Facing::Left } else { Facing::Right };
    let mut held = None;
    let mut prev_flying = None;
    let mut wrong_mirror = Vec::new();
    for (state, frame, mirrored, flying) in &seen {
        if let Some(toward) = prev_flying {
            held = Some(toward);
        }
        prev_flying = *flying;
        if !is_pose(state_name(*state)) {
            continue;
        }
        let wants = matches!((stands, held), (art, Some(body)) if art != body);
        if *mirrored != wants {
            wrong_mirror.push((*frame, *mirrored, held));
        }
    }
    assert!(
        wrong_mirror.is_empty(),
        "his art was drawn the wrong way round for his body: {:?}",
        &wrong_mirror[..wrong_mirror.len().min(12)]
    );
    assert!(
        seen.iter().any(|(_, _, mirrored, _)| *mirrored) && seen.iter().any(|(_, _, mirrored, _)| !mirrored),
        "…and that is asked of a body that did fly both ways, so both halves of the rule ran"
    );

    // HIS OWN FRAMES CARRY HIS BODY AND HIS WINGS, and his leaf asks for no
    // flip anywhere in them: every authored row of his take-off and his wave is
    // unmirrored. So the ONLY flip on this picture is the one the engine asks
    // of his body above — never one the record typed, never one toward the
    // lion. CITED, NOT DROPPED: `fly_his_body` still turns his BODY with the
    // leg he is flying — the walking class' facing, unchanged — and the
    // forty-third word's "direcion of boss is not synced with animation"
    // (2026-12-09) is what refused to let that facing flip art that already
    // turns inside its own frames; the fifty-first word's flip is the same rule
    // kept while the wing's travel is restored.
    assert!(
        ["A_START_FLY", "A_FLY_L", "A_FLY_TR", "A_FLY_R", "A_FLY_TL"]
            .iter()
            .flat_map(|state| his_state(state).timeline.iter())
            .all(|(_, _, mirrored)| !mirrored),
        "his leaf's rows are all authored unmirrored"
    );
}
/// HIS STAGE IS FOUGHT OVER THE GROUND HIS LEVEL LAID UNDER HIM (the
/// user, 2026-12-07, on where this stage belongs: "fight with sep should
/// be in the middle of vulcans with lava"; and 2026-12-08, on what stops
/// at that stage: "auto camera move should be stopped and camera should
/// follow controled baloon"). His flight states' legs are not symmetric —
/// `[A_FLY_L]` runs 0.4 s under a 90 px/s cap while `[A_FLY_TR]` writes
/// no force at all and holds for 1.2 s — so a stage walked through 20 s of
/// them does not return to its start: measured the day the flight line was
/// raised, the circle carried this bird from the rock his own record
/// placed him on at x=14 800 to x=14 113, 687 px west of his own post,
/// and his bodies fell on ground no part of his stage is. What bounds him
/// is not a number this engine keeps: it is the two ends of the polyline
/// the level drew under his stone (`ran.blk`: x=14 450…14 950), put on him
/// at the load by `level_build::seat_the_levels_own_bird`. His LEAVING
/// states are not bounded — the way off the arena is his record's own and
/// ends out of the picture.
#[test]
fn the_birds_stage_is_fought_over_the_ground_his_level_laid_under_him() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "SEP_RAN").expect("RAN.01 places its own bird");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_index].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = crate::level_build::the_air_the_level_authors(&manifest);
    let props = Tunables::default();
    let far = (18_000.0, 900.0);
    let steps = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as u64;

    // The whole stage, walked as the game walks it — one state of the
    // circle per body he lets go, at `boss_bomb_seconds` — for the whole
    // of `boss_fight_seconds`.
    let mut bird = Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, air, None)
        .expect("the bird is an actor");
    let post = bird.centre;
    bird.tell_of_his_stage_ground((14_450.0, 339.0, 14_950.0));
    assert!(bird.start_his_fight(), "the arena's reach is his rest state's own K_GEN1");
    let mut walked = 0.0f32;
    for tick in 0..steps(props.boss_fight_seconds) {
        if tick % steps(props.boss_bomb_seconds) == 0 {
            bird.fight_signal("K_GEN2");
        }
        let was = bird.centre;
        bird.step_fight(PHYS_DT, far);
        walked += (bird.centre - was).abs();
        assert!(
            (14_450.0..=14_950.0).contains(&bird.centre),
            "his circle is bounded by the ground his level laid under him: x={:.0}",
            bird.centre
        );
    }
    assert!(walked > 500.0, "the circle is walked, not frozen: {walked:.0} px of legs");
    assert!(
        (bird.centre - post).abs() > 1.0,
        "…so he has moved away from his post, and the hold is real work, not a pin: x={:.0}",
        bird.centre
    );

    // HIS LEAVING STATES ARE NOT HELD. The way off the arena is his own
    // record's (`A_ODLOT_*`, the word of 2026-12-07's "after a while, it
    // should stop" and the user's "vulture fly out" of 2026-12-08), and a
    // bird bounded to his own ground could never answer it. The walk runs
    // a few seconds past the stage's end on purpose: the word that ends
    // the stage is asked of whichever state is running at that moment, and
    // a state whose own rows have just run out answers its `AC_BREAK_NEXT`
    // first, so the leaving word waits at most one state for its turn.
    let mut bird = Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, air, None)
        .expect("the bird is an actor");
    bird.tell_of_his_stage_ground((14_450.0, 339.0, 14_950.0));
    bird.start_his_fight();
    for tick in 0..steps(props.boss_fight_seconds + 3.0) {
        if tick % steps(props.boss_bomb_seconds) == 0 {
            bird.fight_signal("K_GEN2");
        }
        bird.step_fight(PHYS_DT, far);
    }
    assert!(bird.leaving_his_fight(), "at the length the engine states, his OWN leaving word is raised");
    // His leaving states' own `accel`/`cap` are his own — `A_ODLOT_R`
    // drifts east at 30 px/s under its (30,10) cap — so the walk past the
    // word runs long enough to cross one end of his ground, and the point
    // of it is only that the hold is not asked of them.
    for _ in 0..steps(20.0) {
        bird.step_fight(PHYS_DT, far);
    }
    assert!(
        bird.centre < 14_450.0 || bird.centre > 14_950.0,
        "and his leaving states carry him past the line his circle was held at: x={:.0}",
        bird.centre
    );
}

/// Every animal ZARIA.02 names is placed as an animal, and the three
/// shapes its records describe are its own: the PARROT `BY_X F=120
/// T=40 G=0,0` keeps the height it was placed at; the SNAKE
/// `BY_TIME F=0,0 T=0,0` never leaves its post (the `bounds=x,x` the
/// record writes); everything else walks its authored strip. The lion
/// stands far from all of them: nothing here is about aggro, it is
/// about what each animal IS.
#[test]
fn zaria_02_places_twelve_animals_and_every_one_keeps_its_own_shape() {
    let manifest = zaria02();
    let counts = [("CROCODIL", 1), ("SEP", 1), ("LICHA", 2), ("SNAKE", 2), ("PAJAK", 1), ("PARROT", 4), ("NOSOROG", 1)];
    let total: usize = counts.iter().map(|(_, want)| want).sum();
    assert_eq!(total, 12, "the census names twelve");
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut seen = 0;
    for (kind, want) in counts {
        let placed: Vec<(usize, &PlacedObject)> =
            manifest.objects.iter().enumerate().filter(|(_, object)| object.kind == kind).collect();
        assert_eq!(placed.len(), want, "ZARIA.02's ZWIERZ places {want} {kind}");
        for (frame_index, object) in placed {
            assert!(
                is_actor(object, None, None),
                "the {kind} at ({},{}) is an animal, not a prop",
                object.pos.left,
                object.pos.top
            );
            let run =
                object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
            let sheet =
                manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
            let rest = &sheet.frames[creatures::rest_frame(object)];
            let mut animal = Creature::from_placed(
                frame_index,
                object,
                (rest.width as i32, rest.height as i32),
                Tunables::default(),
                None,
                None,
            )
            .expect("the animal is placed");
            // The level's ground catches what its record placed under
            // it (`catch_in_the_ground`) — the game load does this at
            // start, and this test runs animals the way the game runs
            // them.
            creatures::catch_in_the_ground(&mut animal, &terrain);
            let (born_centre, born_line) = (animal.centre, animal.foot_line);
            let lion = (world_height * 10.0, world_height * 10.0); // nowhere near any of them
            for _ in 0..600 {
                animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
                assert!(animal.foot_line < world_height + 60.0, "the {kind} at its post never walks below the map");
                if kind == "PARROT" {
                    assert!(
                        (animal.foot_line - born_line).abs() < 0.01,
                        "a G=0 bird keeps the height it was placed at"
                    );
                }
                if kind == "SNAKE" {
                    assert_eq!(animal.centre, born_centre, "a sentry does not leave its post");
                }
                assert!(
                    animal.centre >= animal.bounds.0 - 0.01 && animal.centre <= animal.bounds.1 + 0.01,
                    "{kind} stays inside its authored bounds"
                );
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 12, "every animal the level names was built and run");
}

/// CROCODIL names its reactions by the blow: `[A_DOSTAL_KOKOSEM]`
/// (coconut) and `[A_DOSTAL_MIECZEM]` (sword), raised from `[A_RUN]`
/// by `A_DOSTAL_KOKOSEM(1)=K_GEN3` and `A_DOSTAL_MIECZEM(1)=K_GEN4`.
/// The engine tells those two blows apart at its hit sites already —
/// a thrown body in `thrown.rs`, the blade in `combat.rs` — so the
/// reaction played is the one the record named for the blow that
/// landed: its rows, its length, its own `sample=`. An animal whose
/// record names only `A_DOSTAL` (every ZARIA.01 animal) is untouched.
#[test]
fn zaria_02_s_crocodile_answers_each_blow_with_the_reaction_it_named() {
    let manifest = zaria02();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "CROCODIL")
        .expect("ZARIA.02 places the crocodile");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut animal = Creature::from_placed(
        frame_index,
        object,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the crocodile is placed");
    let state_index =
        |state: &str| object.anims.iter().position(|anim| anim.state == state).expect("the record names it");

    // A thrown fruit lands: the coconut reaction, for the state's own
    // length — eleven rows of 200 row-ms on the row clock — and its
    // own word (its `[A_DOSTAL_KOKOSEM]` asks sample 32 at row 1).
    assert!(animal.hit_by_lion(crate::thrown::THROW_ID_BASE, 5.0, LionBlow::Thrown));
    assert_eq!(animal.active_anim(), state_index("A_DOSTAL_KOKOSEM"), "the art named for the fruit");
    let rows_ms: f32 =
        object.anims[state_index("A_DOSTAL_KOKOSEM")].timeline.iter().map(|(_, damage, _)| *damage as f32).sum();
    assert!(
        (animal.phase_seconds - rows_ms / 1000.0 / TIME_FEED_SCALE).abs() < 0.001,
        "the reaction runs its own rows, not the fallback"
    );

    // Wait the reaction out, then the blade lands: the sword reaction.
    for _ in 0..200 {
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
    }
    assert_eq!(animal.phase(), Phase::Alive, "the reaction played its full length");
    assert!(animal.hit_by_lion(7, 5.0, LionBlow::Blade));
    assert_eq!(animal.active_anim(), state_index("A_DOSTAL_MIECZEM"), "the art named for the blade");
    // And when its life is spent it still dies its own `A_DEAD` death.
    for id in 20.. {
        while animal.blinking() {
            animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
        }
        if animal.hit_by_lion(id, 40.0, LionBlow::Blade) && animal.phase() == Phase::Dying {
            assert_eq!(
                animal.active_anim(),
                state_index("A_DEAD"),
                "the death is the record's one state it does not vary"
            );
            break;
        }
        assert!(id < 40, "the boss must die inside the loop");
    }
}

/// ZARIA.02's snake, on the level's own art: its `[A_ATAK]` arms
/// `ATC_ON` on row 3 of ten 400 ms rows and lets go on row 7, and the
/// packed picture reaches its fullest on row 5 — the head stands 92 px
/// out there and is back at 72 px on row 6. The row the engine holds the
/// blow back to is therefore 5: the bite is out 0.50 s into the state,
/// not the 0.60 s the pose-change reading used to answer with, which was
/// a bite spent as the head came back in (the user, 2026-12-05: "check
/// that snake attack is synced with animation and demage is taken when
/// animation is extended as far as possible during the attack, same
/// bahaviour like all mlee atackikng animals should have"). The same
/// law the rhinoceros was measured against on 2026-11-30, asked of every
/// animal that reaches — which is what "same behaviour" asks for.
#[test]
fn the_snake_of_zaria_02_bites_where_its_own_head_is_out() {
    let manifest = zaria02();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, snake) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "SNAKE" && object.pos.left == 1190)
        .expect("ZARIA.02 places its snake at the post by the ladder");
    let run = snake.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it moves");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == snake.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(snake)];
    let atk = snake.anims.iter().position(|anim| anim.state == "A_ATAK").expect("and it attacks");
    assert_eq!(
        snake.anims[atk].contact,
        Some(5),
        "its own picture names row 5, the row the head is out on — the \
         window its record arms (3…7) still bounds the answer"
    );

    let mut animal = Creature::from_placed(
        frame_index,
        snake,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the sentry is placed");
    creatures::catch_in_the_ground(&mut animal, &terrain);
    // The lion stands inside the sentry's own reach, as in the rhino's
    // pin: the ask is not what opens here, the reach is.
    let lion = (animal.centre + 30.0, animal.foot_line);
    let mut began = None;
    let mut bit = None;
    for tick in 0..200 {
        if animal.attacking {
            let began = *began.get_or_insert(tick);
            if animal.striking() && bit.is_none() {
                bit = Some(tick - began);
            }
        }
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    let began = began.expect("the sentry attacks what stands at its post");
    let bit = bit.expect("and its blow goes out inside its own window");
    let into = (began + bit) as f32 * PHYS_DT;
    assert!(
        (into - 0.50).abs() < 0.02,
        "the blow is out 0.50 s into its 1.0 s state — row 5, where the \
         head is as far out as it goes — not the 0.60 sheet its ATC_ON row \
         alone nor the row-6 pose reading would say: {into:.3} sheet"
    );
}

/// THE REEL A BODY IS IN IS ITS OWN. ZARIA.02's crocodile names a
/// 23-row blade reaction (`[A_DOSTAL_MIECZEM]`, 4 600 source ms = 1.15 s
/// of this engine's clock) and the lion's first blow runs 108 steps =
/// 0.90 s, so every swing of a spamming player arrived inside the reel
/// the last one started: the boss was flinching for the whole fight,
/// taking nothing and answering with nothing. A further blow now costs the
/// animal its life and leaves the reel running its own rows (the user,
/// 2026-12-05: "fight with crocodile should be tuned, currently it is
/// possible to spam machete attack and crocodile have no chance to answer
/// by his attack and take damage"). What still refuses a blow is the
/// engine's own grace floor — one swing per three quarters of a second,
/// the same floor the lion keeps over his own reaction.
#[test]
fn a_second_blow_on_a_reeling_boss_costs_it_life_and_leaves_its_reel_running() {
    let manifest = zaria02();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let lion = (5000.0, 690.0); // nowhere near: this is about being hit
    let props = Tunables::default();

    let mut animal = built_animal(&manifest, "CROCODIL");
    assert!(animal.hit_by_lion(1, 50.0, LionBlow::Blade), "the first swing reaches");
    let life_after_first = animal.hp;
    let rows_ms: f32 = manifest
        .objects
        .iter()
        .find(|object| object.kind == "CROCODIL")
        .expect("the boss")
        .anims
        .iter()
        .find(|anim| anim.state == "A_DOSTAL_MIECZEM")
        .expect("its blade reaction")
        .timeline
        .iter()
        .map(|(_, damage, _)| *damage as f32)
        .sum();
    let reel = rows_ms / 1000.0 / TIME_FEED_SCALE;
    let reel_ticks = (reel / PHYS_DT) as usize;
    assert!(
        (animal.phase_seconds - reel).abs() < 0.001,
        "the reel is the record's rows: {reel:.3} s = {reel_ticks} steps"
    );
    assert!(
        reel_ticks > props.hit_grace_ticks as usize,
        "and this record's reaction runs LONGER than the engine's grace — that is the case \
         the old law turned into anim stun-lock"
    );

    // Past the grace, still inside the reel: a second swing lands and
    // costs it life. It does not start a second reel — the one running is
    // the animal's own — and it enters no second state.
    let in_reel = props.hit_grace_ticks as usize + 10;
    for _ in 0..in_reel {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    assert_eq!(animal.phase(), Phase::Hit, "still reeling, {in_reel} steps in");
    assert!(animal.blinking(), "the reel is still what the player sees");
    assert!(
        animal.hurt_window() <= 0.0,
        "but the immunity its own window armed is the grace, and that has run out — that is \
         the difference the report turns on"
    );
    assert!(
        animal.hit_by_lion(2, 50.0, LionBlow::Blade),
        "the second swing reaches a reeling boss — that is the report"
    );
    assert!((animal.hp - (life_after_first - 50.0)).abs() < 0.001, "and it pays for it");
    let left = reel - in_reel as f32 * PHYS_DT;
    assert!(
        (animal.phase_seconds - left).abs() < 0.01,
        "the reel was NOT restarted: {left:.3} s of its own rows are left, not a fresh {reel:.2} s"
    );

    // The animal stands up when its OWN rows end — not a reaction later.
    let mut stood: usize = 0;
    while animal.phase() == Phase::Hit && stood < 2_000 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        stood += 1;
    }
    assert_eq!(animal.phase(), Phase::Alive, "the reel ran its rows and ended");
    assert!(
        stood.abs_diff(reel_ticks - in_reel) <= 2,
        "it stood up {stood} steps after the SECOND blow — the end of its own rows, \
         {reel_ticks} after the FIRST, not another reel later"
    );
}

/// THE OTHER HALF OF THE BOSS'S CHANCE. A blow that lands while the
/// animal is in the middle of its own bite does not take the bite away:
/// the animal pays for the blow at once and finishes the gesture its
/// record wrote, and only then plays the reaction it earned (the user,
/// 2026-12-05: "it is possible to spam machete attack and crocodile have
/// no chance to answer by his attack"). Measured before this: at the
/// lion's own pace (`A_FIGHT` = 108 steps) the boss's twelve-row
/// `[A_ATAK]` was cancelled about a third of a second into itself, every
/// single time, so its bite — armed at row 3, its art out at row 7 —
/// never arrived and the fight was one-sided.
#[test]
fn a_blow_in_the_middle_of_an_animal_s_own_bite_does_not_take_the_bite_away() {
    let manifest = zaria02();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut animal = built_animal(&manifest, "CROCODIL");
    let lion = (animal.centre - 40.0, animal.foot_line); // the fight the level places

    let mut began = None;
    for tick in 0..400 {
        if animal.attacking && began.is_none() {
            began = Some(tick);
            break;
        }
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    began.expect("the boss bites at what stands at its post");
    // Half-way into the gesture — after `ATC_ON`, before the art is out —
    // the lion's swing lands.
    for _ in 0..30 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    assert!(animal.attacking && !animal.striking(), "mid-gesture, its blow not out yet");
    let life = animal.hp;
    assert!(animal.hit_by_lion(1, 40.0, LionBlow::Blade), "the swing lands");
    assert!((animal.hp - (life - 40.0)).abs() < 0.001, "and is paid for at once");
    assert!(animal.attacking, "the bite the boss began is not taken away from it");
    assert_eq!(animal.phase(), Phase::Alive, "no reaction is entered in the middle of the gesture");

    // The gesture runs to the end its record wrote, and its blow arrives.
    let mut bit = false;
    for _ in 0..40 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        bit |= animal.striking();
        if bit {
            break;
        }
    }
    assert!(bit, "the bite arrives at the row its own art is out on");
    let mut reeled = 0;
    while animal.phase() != Phase::Hit && reeled < 400 {
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        reeled += 1;
    }
    assert_eq!(animal.phase(), Phase::Hit, "and only now the reaction it earned");
}

/// And the fight that report is about, run at the level's own pace: the
/// lion swings as often as his own `[A_FIGHT]` rows allow — 108 steps of
/// the first blow, its strike open from step 45, `combat::attack_blows`
/// of these same rows — and the crocodile is asked what part it has in
/// that fight. It takes its life at every swing, and every bite it
/// begins it finishes: each gesture it starts reaches the row its own art
/// is out on, and the lion pays for standing there. That is the half of
/// the tuning no single call to `hit_by_lion` shows — the boss's chance.
#[test]
fn the_crocodile_of_zaria_02_answers_a_fight_fought_at_the_levels_own_pace() {
    let manifest = zaria02();
    let mut animal = built_animal(&manifest, "CROCODIL");
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    // Stand where the boss's own strip reaches the lion: this is the
    // fight the level places, not one the test walked him into.
    let lion = (animal.centre - 40.0, animal.foot_line);

    // The lion's own swing, from his own rows on this level: `[A_FIGHT]`
    // writes TWO blows — 108 steps with its strike open from step 45, then
    // 39 steps with its strike open at step 21 — and a player who keeps
    // the key pressed gets the state again the moment it ends. Those rows
    // are the times a real spam lands a blow; nothing here is invented.
    let fight = manifest
        .animations
        .iter()
        .find(|anim| anim.state == "A_FIGHT")
        .expect("the lion's machete rows are in the bundle");
    let cycle = crate::rows::state_ticks(fight, TIME_FEED_SCALE);
    // When each blow of that chain lands, in this engine's steps: the
    // rows before its own span, then the row its `ATC_ON` opens on.
    let lands: Vec<i64> = crate::combat::state_blow_spans(fight)
        .into_iter()
        .filter_map(|(from, to)| {
            let blow = crate::combat::blow_span(fight, from, to)?;
            let open = blow.windows.first()?.0;
            let mut head = fight.clone();
            head.timeline = fight.timeline[..from].to_vec();
            Some(crate::rows::state_ticks(&head, TIME_FEED_SCALE) + open)
        })
        .collect();
    assert_eq!(lands.len(), 2, "the level's own machete state is a two-blow chain");
    let striking: std::collections::BTreeSet<i64> =
        (0..30_i64).flat_map(|press| lands.iter().map(move |landing| press * cycle + landing)).collect();

    let (mut began, mut arrived, mut swings_landed, mut killed) = (0, 0, 0, None);
    let (mut was_attacking, mut this_gesture_bit) = (false, false);
    for tick in 0..2_400_i64 {
        if animal.attacking && !was_attacking {
            began += 1;
            this_gesture_bit = false;
        }
        if animal.attacking && animal.striking() && animal.reach_covers(lion) {
            // One blow per gesture, the same budget the level's bite loop
            // keeps (`combat::step_fight`, `Creature::lion_bitten`).
            this_gesture_bit = true;
        }
        if was_attacking && !animal.attacking {
            // The gesture let go: did its blow arrive? Being struck while
            // it ran is not a reason for it not to.
            arrived += this_gesture_bit as i32;
        }
        was_attacking = animal.attacking;
        if striking.contains(&tick) {
            // Each swing of the chain is its own aim, the way the engine
            // gives every started blow its own id (`combat::BlowBudget`).
            if animal.hit_by_lion(tick as u32, LION_CONTACT_DAMAGE, LionBlow::Blade) {
                swings_landed += 1;
            }
            if animal.phase() == Phase::Dying {
                killed = Some(tick);
                break;
            }
        }
        animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    let killed = killed.expect("the boss dies when the swings keep landing");
    let cut_by_death = if was_attacking && !this_gesture_bit { 1 } else { 0 };
    assert!(swings_landed >= 6, "his 200 of authored life is paid for — six swings of 35: {swings_landed} landed");
    assert!(began >= 2, "the boss answered with its own attack more than once: {began}");
    assert_eq!(
        arrived,
        began - cut_by_death,
        "and every bite it began it finished: {began} begun, {arrived} arrived, only \
         {cut_by_death} ended because the boss died in the middle of it — none was cut by anim blow"
    );
    let fight_s = killed as f32 * PHYS_DT;
    assert!(fight_s > 4.0, "a fight, not a stun-lock: {fight_s:.1} s");
}

/// The level ends with the words on its boss's death: `CROCODIL.MOV`
/// writes `GEN AC_SHOW_CROWN` on the first row of its `[A_DEAD]` and
/// `GEN AC_XCHG_LEVEL` on its last — carried by the cook as
/// `ObjectAnim::signals` (the ZARIA.02 census, docs/roadmap,
/// 2026-12-03). The engine reads the end-word: beating this animal
/// ENDS the level, by the level's own word — and it is the only
/// animal ZARIA.02 places that says so.
#[test]
fn zaria_02_s_crocodile_death_asks_to_change_the_level() {
    let manifest = zaria02();
    let mut askers = Vec::new();
    for (frame_index, object) in manifest.objects.iter().enumerate() {
        if !is_actor(object, None, None) {
            continue;
        }
        let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
        let rest = &sheet.frames[creatures::rest_frame(object)];
        let animal = Creature::from_placed(
            frame_index,
            object,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
            None,
        )
        .expect("the animal is placed");
        if animal.death_asks_level_change() {
            askers.push(object.kind.clone());
        }
    }
    assert_eq!(askers, vec!["CROCODIL".to_string()], "one animal ends this level, and it is the one the level ends on");
}

/// THE DEATH ASKS ITS OWN WORDS AT THE ROWS THEY STAND ON (asked
/// 2026-12-05: "after defeat crocodile should appears crown on the screen
/// with first recovered part before start animation"). ZARIA.02's
/// `[A_DEAD]` writes `GEN AC_SHOW_CROWN` on row 0 — before its dying art
/// has drawn a row — and `GEN AC_XCHG_LEVEL` on its LAST row, after the
/// art and the 7 s hold its rows write. Neither word is this engine's
/// timing: the first is asked on the first tick of the dying state, the
/// second as those rows end, and each exactly once. That ordering is the
/// level's own story — the crown first, its ending last — and the one law
/// behind both is `Creature::words_of_the_running_state`: a `GEN` word is
/// asked where its record puts it.
#[test]
fn the_crocodile_s_death_asks_its_words_at_their_own_rows() {
    use crate::lion::LION_CONTACT_DAMAGE;
    let manifest = zaria02();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "CROCODIL")
        .expect("ZARIA.02 places its crocodile");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).unwrap();
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut animal = Creature::from_placed(
        frame_index,
        object,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the crocodile is placed");
    creatures::catch_in_the_ground(&mut animal, &terrain);
    // Beaten, the way the level's own life lets it be beaten: the record
    // gives it `energy=200`, and the blade's window refuses a second blow
    // before its reaction has run, so the hits are asked one at a time.
    for id in 1u32..4000 {
        if animal.phase() == Phase::Dying {
            break;
        }
        animal.hit_by_lion(id, LION_CONTACT_DAMAGE.max(40.0), LionBlow::Blade);
        animal.step(PHYS_DT, &terrain, (9000.0, 900.0), LionStance::Standing, world_height);
    }
    assert_eq!(
        animal.phase(),
        Phase::Dying,
        "the level's boss is beaten (its record gives it 200 of life, and its own reaction refuses a second blow while it runs)"
    );
    let mut asked = Vec::new();
    let mut elapsed = 0.0f32;
    for _ in 0..4000 {
        animal.step(PHYS_DT, &terrain, (9000.0, 900.0), LionStance::Standing, world_height);
        elapsed += PHYS_DT;
        for word in animal.just_asked_words() {
            asked.push((elapsed, word));
        }
        if animal.dying_finished() {
            break;
        }
    }
    let words: Vec<&str> = asked.iter().map(|(_, word)| word.as_str()).collect();
    assert_eq!(words, vec!["AC_SHOW_CROWN", "AC_XCHG_LEVEL"], "each word once, in the order its record writes them");
    let (crown_at, end_at) = (asked[0].0, asked[1].0);
    assert!(crown_at < 0.02, "the crown is asked for at the first row of the death, before its art: t={crown_at:.3}");
    // The second word stands on the LAST row of the death — its art and
    // the long hold its rows write come between the two asks (the row
    // clock this engine plays authored rows at is `TIME_FEED_SCALE`, so
    // the record's 7000 units of hold are 1.75 s here, and the whole
    // state 2.5 s). It is asked as that row begins, not after it.
    assert!(end_at > crown_at + 1.0, "the level's ending waits for the dying rows and their hold: t={end_at:.3}");
    assert!(
        (elapsed - end_at) < 0.1,
        "and it is asked at the row it stands on, not after the state ends (the word comes at {end_at:.3} s, its state ends at {elapsed:.3} s)"
    );
}

/// The level's own bird, on the level's own ground: beaten on its
/// perch, it keeps its dying art for the whole way down and comes
/// down on the path under the perch. The record's rows are the
/// animation and the fall is longer than the animation, so the rows
/// its last row asks to repeat are what the player is left looking
/// at — never the walk frame the placement would otherwise stand in,
/// and never a blink-out in mid-air.
#[test]
fn a_shot_bird_falls_and_keeps_its_own_parachute() {
    use crate::lion::LION_CONTACT_DAMAGE;
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, bird) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "SEP").expect("ZARIA.01 places a bird");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut animal = Creature::from_placed(
        frame_index,
        bird,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the bird is placed");
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
    }
    let perch = animal.foot_line;
    for id in 1..=3 {
        // Each swing waits out the hurt window the last one armed
        // — exactly the reaction's own rows, blink and all.
        while animal.blinking() {
            animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
        }
        animal.hit_by_lion(id, LION_CONTACT_DAMAGE, LionBlow::Blade);
    }
    assert_eq!(animal.phase(), Phase::Dying, "three blows and it is beaten");

    let mut seen = Vec::new();
    let mut frames = Vec::new();
    for _ in 0..900 {
        animal.advance_playback(bird, PHYS_DT);
        let (anim, frame, _) = animal.current_frame(bird);
        seen.push(bird.anims[anim].state.clone());
        frames.push(frame);
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
    }
    let other: Vec<&String> = seen.iter().filter(|sheet| sheet.as_str() != "A_DEAD").collect();
    assert!(other.is_empty(), "states seen while it fell: {other:?}");
    // It left its perch and the path under it took it: 165 px down,
    // and it is still not `dying_finished` until it is standing there.
    assert!(
        animal.foot_line > perch + 100.0 && animal.foot_line < world_height,
        "the perch at {perch:.0}, the body came down to {:.0}",
        animal.foot_line
    );

    let top = frames.iter().max().unwrap();
    let dead = bird.anims.iter().find(|anim| anim.state == "A_DEAD").expect("its death art is in the record");
    let baked = manifest.sheets.iter().find(|sheet| sheet.name == dead.sheet).map_or(0, |sheet| sheet.frames.len());
    assert!(*top < baked, "every frame it asks of its own death sheet exists: {top} of {baked}");

    // …and the record says which of those frames to repeat: its last
    // row writes `GOTO_REL -3`, so the bird hangs under its
    // parachute over and over and never stands up again mid-air.
    assert_eq!(dead.loops, vec![(13, 10)], "the row its own last row jumps back to");
    let hangs = dead.timeline[10].0;
    let late = &frames[frames.len() / 2..];
    assert!(
        late.iter().all(|frame| *frame >= hangs),
        "past its first pass it only hangs under the parachute: {late:?}"
    );
    assert!(late.contains(&dead.timeline[13].0), "and the last of those frames keeps drawing");
}
/// What "answers through its own animal body" costs for the fish:
/// the lake's `RYBA` records carry `damage=` and ONE art state,
/// `A_RUN`. No attack state means no rows to spend the authored
/// bite in, which is why the engine asks the body instead
/// (`Creature::bites_on_contact`). Read from the data, because that
/// rule is only right while the data stays this shape.
/// Read from the cooked level, because when an animal's blow is out
/// is its record's business and not this engine's: every animal of
/// ZARIA.01 writes `ATC_ON`…`ATC_OFF` inside its own `A_ATAK`, and
/// they are DIFFERENT fractions of the state — the spider's bite is
/// the last six rows of twelve, the sep's rows 5…10 of twelve, the
/// louse's rows 4…8 of eight, the rhino's rows 4…8 of nine. One
/// shape cannot serve all of them, and the one this engine invented
/// opened the spider's hit half a second before its art was out.
#[test]
fn the_level_s_animals_arm_their_bites_in_their_own_rows() {
    let manifest = zaria();
    let windows = |kind: &str| -> Vec<(usize, usize)> {
        manifest
            .objects
            .iter()
            .filter(|object| object.kind == kind)
            .map(|object| {
                object
                    .anims
                    .iter()
                    .find(|anim| anim.state == "A_ATAK")
                    .and_then(|anim| anim.atc.first().copied())
                    .unwrap_or_else(|| panic!("{kind}'s attack state arms no window"))
            })
            .collect()
    };
    for (kind, want) in [("PAJAK", (6, 11)), ("SEP", (4, 9)), ("SEP2", (4, 9)), ("LICHA", (3, 7)), ("NOSOROG", (3, 7))]
    {
        let got = windows(kind);
        assert!(
            !got.is_empty() && got.iter().all(|word| *word == want),
            "{kind} arms {got:?}, its record writes {want:?}"
        );
    }
}
#[test]
fn the_level_s_fish_have_authored_damage_and_no_attack_state() {
    let manifest = zaria();
    let fish: Vec<&PlacedObject> = manifest.objects.iter().filter(|object| creatures::is_swimmer(object)).collect();
    assert_eq!(fish.len(), 2, "the level places two, in its pool");
    for object in &fish {
        assert!(object.damage.is_some_and(|damage| damage > 0), "{} bites", object.kind);
        assert!(
            object.anims.iter().all(|anim| anim.state != "A_ATAK"),
            "{} has no attack rows to spend it in",
            object.kind
        );
    }
}
/// WHAT IS a body, as the engine answers it: an animal with rows to
/// bite with — so one that stands, walks or flies on the level's own
/// ground — is a body in every state but its dying one, and the animal
/// whose body IS its bite is not. The record was asked first and the
/// record is quoted here: ZARIA.01 writes `SEMI_SOLID` on the spider,
/// rhinoceros and lizard and NOTHING anywhere on its two vultures, and
/// a player who walked through a bird read that gap as the level being
/// broken — "SEP and SEP2 models are permeable" (the user, 2026-12-02).
/// THE WORD IS THE WHOLE ANSWER, ASKED OF A WHOLE LEVEL (**ENGINE LAW**,
/// 2026-12-13, at `combat::push_lion_off_bodies` and
/// docs/gameplay-mechanics.md §Walls and SOLID). Read over every animal
/// ZARIA.01 places, a state stands a body — held or giving-way — exactly
/// where its own record writes a `SOLID`-family word, and nowhere else. The
/// two bird families the owner named on 2026-12-02 ("SEP and SEP2 models
/// are permeable") write no word in ANY state, and they hold nothing; the
/// animals that answer the meeting are the ones whose records wrote it. The
/// engine's own default — any animal with rows to bite with is a giving-way
/// body whatever its record wrote, the reading of that same day which made
/// the lion walk up to a vulture and not through it — is retired there and
/// its measurement is kept at `combat::tests::a_lion_walks_through_the_
/// bird_the_owner_called_permeable`. This test is the census the retired
/// default needed; asked of the records it reads, it needs nothing.
#[test]
fn what_a_meeting_is_is_what_the_state_it_is_met_in_writes() {
    let manifest = zaria();
    let words = |kind: &str| -> Vec<Option<String>> {
        let (_, object) = manifest.objects.iter().enumerate().find(|(_, object)| object.kind == kind).expect("placed");
        object.anims.iter().map(|anim| anim.solid.clone()).collect()
    };
    for kind in ["SEP", "SEP2"] {
        assert!(
            words(kind).iter().all(Option::is_none),
            "the {kind} writes no `SOLID`-family word in any state at all: it prices him \
             where its picture stands and stands no body anywhere"
        );
    }
    for kind in ["PAJAK", "LICHA", "NOSOROG"] {
        assert!(
            words(kind).iter().any(|word| word.as_deref() == Some("SEMI_SOLID")),
            "{kind} wrote the word itself — a body that gives way — and that is the whole \
             of what the meeting asks of it"
        );
    }
    // The fish of this level: swimmers, and unworded. Both readings agree
    // and neither is needed: what makes a meeting is the word.
    for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
        assert!(
            object.anims.iter().all(|anim| anim.solid.is_none()),
            "the {:?} reaches him through the water, and is not a wall",
            object.kind
        );
    }
}
/// THE IMMUNITY A BLOW ARMS IS THE GRACE THE LION'S BODY KEEPS TOO — the
/// same window and the same number (`lion::HIT_GRACE_TICKS`): one law,
/// both sides of a hit. What a reaction's ROWS govern is its art and the
/// hold, not the immunity (the change is dated 2026-12-05 at the
/// crocodile, see `a_second_blow_on_a_reeling_boss…`). Measured on the
/// level's own bird — its `[A_DOSTAL]` is nine rows of 300 row-ms, 0.675 s
/// of this engine's clock, UNDER the 0.75 s floor — so what runs is the
/// floor, and the blink the player sees covers it.
#[test]
fn a_struck_animal_s_immunity_is_the_grace_the_lion_keeps_too() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, bird) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "SEP").expect("ZARIA.01 places a bird");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut animal = Creature::from_placed(
        frame_index,
        bird,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the bird is placed");
    for _ in 0..120 {
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
    }
    let props = Tunables::default();
    assert!(animal.hit_by_lion(1, 10.0, LionBlow::Blade), "the blow lands");
    assert!(animal.blinking(), "and its window is the blink the player sees");
    let mut steps = 0;
    while animal.blinking() {
        animal.step(PHYS_DT, &terrain, (5000.0, 690.0), LionStance::Standing, world_height);
        steps += 1;
        assert!(steps < 400, "the window is its rows with the floor, not open-ended");
    }
    let rows = 9.0 * 300.0 / crate::rows::ROW_MS_IN_S;
    assert!(
        (steps as f32 - props.hit_grace_ticks as f32).abs() <= 2.0,
        "the window ran {steps} steps: its own rows are {rows:.3} s ({} steps), so the grace floor \
         of {} is what ran",
        rows / PHYS_DT,
        props.hit_grace_ticks
    );
    assert!(
        props.hit_grace_ticks as f32 * PHYS_DT > rows,
        "and this level's bird would be shorter than the floor — that is the inconsistency the \
         floor answers"
    );
}
/// Builds the first animal of a kind from a shipped bundle exactly as the
/// game does at level start — its own rest frame sizes it, the level's
/// own ground catches it — so a pin can ask what the engine makes of a
/// record rather than what this file says about one.
fn built_animal(manifest: &Manifest, kind: &str) -> Creature {
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == kind)
        .unwrap_or_else(|| panic!("the level places a {kind}"));
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let mut animal = Creature::from_placed(
        frame_index,
        object,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the animal is an actor");
    creatures::catch_in_the_ground(&mut animal, &terrain);
    animal
}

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

/// THE SAME BIRD, CARRIED TWO WAYS, GETS ONE BODY (the user, 2026-12-10:
/// "animation of red bird is broken ([gptak_ra_nowy01.png] probably
/// that)"). RAN.01's flock draws the same red bird from two records:
/// `gptak_ra_uj01` is baked cell-by-cell around the creature, and
/// `gptak_ra_nowy01` carries its art inside the element's whole 200×151
/// canvas — its rest frame paints a 45×30 bird at x=144..189, y=48..78
/// inside that canvas. Standing an actor on its CELL gave the second
/// member a body 184 px wide and 147 px tall around a bird 45 px across,
/// hung its picture 66 px to one side and 73 px above the body it belongs
/// to — so every time that bird turned or struck, its picture jumped a
/// fifth of the screen — and set its feet 121 px below the line its own
/// record placed it on, flying it through the ground its flock flies over.
///
/// One law answers both readings: A BODY IS ITS INK, NOT ITS CANVAS
/// (`ll_format::manifest::FrameInk`, `docs/engine-conventions.md`). Asked
/// here on the shipped records, because the difference is in the baked art
/// and in no hand-written number: the two members' bodies come out equal,
/// and neither is a canvas.
#[test]
fn the_bird_the_record_carries_in_a_canvas_gets_its_bird_s_body() {
    let manifest = ran();
    let flock = manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.kind == "GPTAK_RA")
        .map(|(index, object)| {
            let run_index = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("a flight state");
            let sheet = &object.anims[run_index].sheet;
            let rest = creatures::rest_frame(object);
            let frame = manifest
                .sheets
                .iter()
                .find(|listed| &listed.name == sheet)
                .and_then(|listed| listed.frames.get(rest))
                .unwrap_or_else(|| panic!("{sheet} frame {rest} is baked"));
            (index, object, sheet.clone(), frame)
        })
        .collect::<Vec<_>>();
    assert_eq!(flock.len(), 5, "the level's flock is five members strong");

    let tight = flock.iter().find(|(_, _, sheet, _)| sheet == "gptak_ra_uj01").expect("baked around its art");
    let canvas = flock.iter().find(|(_, _, sheet, _)| sheet == "gptak_ra_nowy01").expect("baked in its canvas");
    assert_eq!(
        (canvas.3.width, canvas.3.height),
        (200, 151),
        "the record that broke is the one whose canvas is not its bird"
    );
    let ink = canvas.3.ink.expect("the bake walked its own pixels");
    assert_eq!(
        (ink.left, ink.top, ink.width, ink.height),
        (144, 48, 45, 30),
        "and what it paints inside that canvas is the bird, off-centre as the artist drew it"
    );
    let own = tight.3.ink.expect("every baked frame answers its ink");
    assert!(
        own.width.abs_diff(tight.3.width) <= 2
            && own.height.abs_diff(tight.3.height) <= 2
            && own.left <= 2
            && own.top <= 2,
        "the member baked around its art answers its own cell, to the pixel: its ink is {}×{} at ({},{}) in {}×{}",
        own.width,
        own.height,
        own.left,
        own.top,
        tight.3.width,
        tight.3.height
    );

    // One body for one bird: the two readings stand on the same creature,
    // and the body is the bird, never the canvas it was drawn in.
    let tight_body = crate::present::frame_body(tight.3);
    let canvas_body = crate::present::frame_body(canvas.3);
    assert_eq!(tight_body, canvas_body, "the same bird, one body");
    assert!(
        canvas_body.0 as u32 * 4 <= canvas.3.width && canvas_body.1 as u32 * 4 <= canvas.3.height,
        "and that body is the bird, not its canvas: {canvas_body:?} inside {}×{}",
        canvas.3.width,
        canvas.3.height
    );

    // And the flock starts on one line. The generator places all five
    // members at one post (200,200), so their feet stand at their own
    // art: what may differ between them is what their birds are, never
    // how big a canvas the artist happened to draw one of them in — 121
    // px of empty canvas is what it was before, and that bird flew the
    // level with its feet in the ground.
    let props = Tunables::default();
    let air = level_build::the_air_the_level_authors(&manifest);
    let feet = flock
        .iter()
        .map(|(index, object, sheet, frame)| {
            let animal = Creature::from_placed(*index, object, crate::present::frame_body(frame), props, air, None)
                .unwrap_or_else(|| panic!("{sheet} is an actor"));
            (sheet.as_str(), animal.foot_line)
        })
        .collect::<Vec<_>>();
    let lines = feet.iter().map(|(_, line)| *line).collect::<Vec<_>>();
    let spread = lines.iter().fold(0.0f32, |wide, line| wide.max(line - lines[0]));
    assert!(spread < 60.0, "the flock shares its line, not a canvas of separation: {feet:?}");
}

/// THE FLOCK'S CALL IS READ FROM ITS OWN RECORD AND ASKED AT ITS OWN ATTACK, FOR
/// AS LONG AS THAT ATTACK AND THE RE-ARM AFTER IT (the user, 2026-12-10: "mayby
/// better sync sounds with animation of attack"; "currently sounds like long loop
/// after first attack and long silence event when apperas new attacks"; "seems
/// that only it works on hit not on attack animation"; and "bird sound starts at
/// attack and is continued bit longer after that").
/// RAN.01's `GPTAK_RA` is the class: `[A_RUN]` row 1 asks row 1 of the level's
/// list (`ptactwo.wav`) on a cycle of pure flight, and `[A_ATAK]` — 14 rows,
/// its blow armed at `ATC_ON`, its `contact` set — writes no word at all. So
/// the WORD stays the record's and the MOMENT and the LENGTH move to the animal's
/// own attack state: its FIRST row, and its rows plus the `attack_cooldown` its
/// own body waits on before it may strike again — measured on this record's four
/// variants, the `ATC_ON…ATC_OFF` window is 1.14 s of a 1.23 s attack in one and
/// 0.19 s of a 0.50 s one in another, which is why the window is not the
/// animation the player sees. Asking at the state's first row names the override
/// of the ear's 2026-11-30 desync ruling, and that ruling still stands for every
/// attack word a record writes itself. Each animal sits at its own place in the
/// row, drawn once from the run's stream, so a flock is not one bird four times.
/// What the record gives no attack to ride keeps asking at the row it wrote — the
/// same fallback that law states. And an animal whose record DOES say what its
/// bite sounds like — ZARIA.02's crocodile, `[A_ATAK]` row 30, one of only two
/// in the shipped data — gets no call on top: one blow, one sound. The law and
/// its measurement: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS
/// OWN VOICE.
#[test]
// One census probe of one shipped record — the record read, the call
// asked at its bite, the tail measured. Splitting it would move the
// ask away from the record it cites.
#[allow(clippy::too_many_lines)]
fn the_flocks_call_is_read_from_its_record_and_asked_at_its_own_bite() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "GPTAK_RA").expect("RAN.01 generates birds");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("they fly");
    let atk = object.anims.iter().position(|anim| anim.state == "A_ATAK").expect("they bite");
    assert_eq!(
        object.anims[run].sound.as_ref().map(|(sample, rows)| (*sample, rows.clone())),
        Some((1, vec![1])),
        "the call is the record's: row 1 of `[A_RUN]` names row 1 of the level's list"
    );
    assert_eq!(object.anims[atk].sound, None, "and its own attack names nothing");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = object.bounds;
    let body = (rest.width as i32, rest.height as i32);
    let mut bird = Creature::from_placed(index, object, body, Tunables::default(), air, None)
        .expect("the generator's bird is an actor");

    // WHAT THE READ CARRIES: the WORD is the record's, and the MOMENT AND THE
    // LENGTH are the animal's own attack, first row to last — the animation the
    // player sees, not the window the record arms its blow on. That is the user's
    // word of 2026-12-10 ("seems that only it works on hit not on attack
    // animation", and at the options the whole attack animation), and the
    // measurement behind it, read off this one record's four variants the same
    // day: `ATC_ON…ATC_OFF` is 1.14 s of a 1.23 s attack in one variant and
    // 0.19 s of a 0.50 s one in another, so the armed window is not the
    // animation, and the short birds' calls read as a chirp at the hit. Asking at
    // the state's FIRST row is a named override of the ear's ruling of 2026-11-30
    // that a sound leading an animation reads as a desync — cited at
    // `the_call_it_carries`, and that ruling stands for every attack word a record
    // writes itself, which is the crocodile at the end of this test.
    assert_eq!(bird.call_word, Some(1), "the animal carries the word its record gives its flight state");
    let at = bird.call_at.expect("its record arms an attack, so there is an attack to ride");
    let the_blow = anim_seconds(&object.anims[atk], 0.0);
    let (opens, closes) = strike_rows(&object.anims[atk]).expect("…and this record does arm a blow");
    assert_eq!(at, 0.0, "the call is asked at the row its own `[A_ATAK]` opens on");
    assert!(
        the_blow > 0.4,
        "…a real animation, not a moment: {the_blow} s of rows, this variant arming its blow at {opens}…{closes} s. Measured on the shipped records the same day, this one record's four attack variants arm their blows 0.09, 0.06, 0.44 and 0.31 s into 1.23, 0.88, 0.70 and 0.50 s of animation — one rule, the animation, is what makes four birds of one flock behave alike"
    );
    let span = bird.call_span.expect("the same read that gives the moment gives the length");
    assert_eq!(span, the_blow, "and the call is the length of that attack — first row to last, not the armed rows");

    // THE WINDOW THE MIXER IS ASKED FOR is that animation PLUS the animal's own
    // re-arm interval — the sound starts with the animation and goes on past it
    // for exactly as long as this bird could strike again (the user, 2026-12-10:
    // "bird sound starts at attack and is continued bit longer after that"). No
    // invented number: `attack_cooldown` is the shipped clock the animal's own
    // body waits on (`run_attack_gesture`), and the row of the level's list is
    // what it is read from — measured on the shipped bundle, `ptactwo.wav` is
    // 10.75 s of continuous chorus with no silence inside it while the level's
    // whole flock encounter runs 13.0 s, so the window is what keeps that row a
    // call rather than a bed.
    let row_seconds = 10.75_f32;
    let mut draw = CallDraw::new(Some(0));
    let (from, until) =
        bird.call_window(row_seconds, &mut draw).expect("this record arms an attack, so its call has a window");
    let the_tail = Tunables::default().attack_cooldown;
    assert!(
        (until - from - (span + the_tail)).abs() < 1e-4,
        "the call is the attack and its re-arm, and no more: {from}..{until}"
    );
    assert!(until <= row_seconds, "…and never past the row it is read from");
    assert!(
        span * 8.0 < row_seconds,
        "…which is a moment of the row this engine was handed, not the row: {} s of {} s",
        until - from,
        row_seconds
    );

    // THE SEQUENCE, on the clock its own attack runs: the ask belongs to the
    // ANIMATION and it is asked once for it.
    let len = bird.attack_len;
    bird.attacking = true;
    bird.attack_timer = len;
    assert_eq!(
        bird.call_to_ask(),
        Some(1),
        "the attack's first row asks the bird's own call — the sound and the animation open together"
    );
    assert_eq!(bird.call_to_ask(), None, "asked once for that blow, never once a tick");
    bird.attack_timer = len * 0.5;
    assert_eq!(bird.call_to_ask(), None, "and nothing for the rest of it, however long its rows run");
    // A NEW BLOW, opened the way an animal opens one — through its own step at
    // a body it can reach — asks again: the once-per-blow latch is cleared when
    // the attack OPENS, not when the last one's clock runs out.
    bird.attacking = false;
    let height = manifest.level.world_size.height as f32;
    let ground = Terrain::from_polylines(&manifest.ground.polylines, height);
    for _ in 0..(6.0 / f64::from(PHYS_DT)).round() as u32 {
        bird.step(PHYS_DT, &ground, (bird.centre + 40.0, bird.foot_line), LionStance::Standing, height);
        if bird.attacking {
            break;
        }
    }
    assert!(bird.attacking, "the bird aims a new blow at a body standing in its reach");
    assert_eq!(
        bird.call_to_ask(),
        Some(1),
        "…and that blow asks its call again, at its own first row — every bite asks"
    );
    bird.attacking = false;
    assert_eq!(bird.call_to_ask(), None, "and a bird that is not biting asks nothing, however long its rows run");

    // THE ANIMAL WHOSE RECORD SAYS WHAT ITS BITE SOUNDS LIKE gets no call on
    // top of its own word. ZARIA.02's crocodile is that record: `[A_ATAK]`
    // names row 30 of its level's list and `[A_RUN]` names row 29.
    let zaria02 = zaria02();
    let croc = zaria02.objects.iter().find(|object| object.kind == "CROCODIL").expect("ZARIA.02 places its crocodile");
    let croc_index = zaria02.objects.iter().position(|other| std::ptr::eq(other, croc)).expect("the level placed it");
    let croc_atk = croc.anims.iter().position(|anim| anim.state == "A_ATAK").expect("it bites");
    let croc_run = croc.anims.iter().position(|anim| anim.state == "A_RUN").expect("it walks");
    assert_eq!(croc.anims[croc_atk].sound.as_ref().map(|(sample, _)| *sample), Some(30), "its bite names its own word");
    assert_eq!(
        croc.anims[croc_run].sound.as_ref().map(|(sample, _)| *sample),
        Some(29),
        "…and its flight state names its call"
    );
    let sheet = zaria02.sheets.iter().find(|sheet| sheet.name == croc.anims[croc_run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(croc)];
    let ground = None;
    let croc = Creature::from_placed(
        croc_index,
        croc,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        ground,
        None,
    )
    .expect("the crocodile is an actor");
    assert_eq!(
        croc.ask_attack.map(|(sample, _)| sample),
        Some(30),
        "its bite is asked at its own strike, as that record writes it"
    );
    assert_eq!(croc.call_word, None, "…and nothing else is asked for that one blow");
}

/// FOUR BIRDS OF ONE RECORDING ARE FOUR BIRDS (`Creature::call_window`,
/// `Sound::hold_row_word_window`; the words, 2026-12-10: "currently sounds like
/// long loop after first attack", then "bird sound starts at attack and is
/// continued bit longer after that … dead bird, end of sound or continue if
/// meantime appears attack"). The row RAN.01 hands its whole flock is one
/// 10.75 s chorus — measured on the shipped file that day, continuous, with no
/// silence inside it — so four birds asking the whole of it is one bird four
/// times over. Each animal sits at a place of its own in that recording, drawn
/// ONCE from the run's seeded `CallDraw` and kept: the same bird's next blow is
/// the same voice, and because a `--seed` run is a measurement the places are the
/// same places twice. The second section is the hold the fourth word asked for:
/// one animal holds a row's call, a carry moves the hold, and only the holder's
/// death ends the sound. The last section is the other class: a record with no
/// attack to ride gets no window at all, and keeps the ask its own rows wrote.
#[test]
fn each_bird_of_one_recording_sits_at_its_own_place_in_it() {
    let manifest = ran();
    let object = manifest.objects.iter().find(|object| object.kind == "GPTAK_RA").expect("RAN.01 generates birds");
    let index = manifest.objects.iter().position(|other| std::ptr::eq(other, object)).expect("the level placed it");
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("they fly");
    let atk = object.anims.iter().position(|anim| anim.state == "A_ATAK").expect("they bite");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let air = object.bounds;
    let a_bird = || {
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, None)
            .expect("the generator's bird is an actor")
    };
    // The row's own length, measured on the shipped `ptactwo.wav` 2026-12-10;
    // the window this record asks is its attack and the re-arm after it.
    let row_seconds = 10.75_f32;
    let the_window = a_bird().call_span.expect("this record arms an attack, so its call has a length")
        + Tunables::default().attack_cooldown;

    let the_places = |seed: Option<u64>| {
        let mut draw = CallDraw::new(seed);
        (0..4)
            .map(|_| a_bird().call_window(row_seconds, &mut draw).expect("this record arms an attack").0)
            .collect::<Vec<f32>>()
    };
    let places = the_places(Some(0));
    assert!(
        places.iter().all(|from| (0.0..=row_seconds - the_window).contains(from)),
        "no window runs past the row: {places:?}"
    );
    let mut distinct = places.clone();
    distinct.sort_by(f32::total_cmp);
    distinct.dedup();
    assert!(distinct.len() >= 3, "four birds of one recording do not start at one place: {places:?}");
    assert_eq!(places, the_places(Some(0)), "the same seed is the same flock — a `--seed` run is a measurement");
    assert_ne!(places, the_places(Some(11)), "a different seed is a different flock");

    // The place is the bird's OWN: the same animal asking its next blow is the
    // same voice, not a fresh draw, and every ask of it is its attack plus its
    // re-arm — the sound starts with the animation and is continued past it (the
    // user, 2026-12-10: "bird sound starts at attack and is continued bit longer
    // after that"). A carry by another bird moves that END, never this place.
    let mut one_bird = a_bird();
    let mut draw = CallDraw::new(Some(0));
    let first = one_bird.call_window(row_seconds, &mut draw).expect("its record arms an attack");
    let again = one_bird.call_window(row_seconds, &mut draw).expect("its next attack");
    assert_eq!(first, again, "one bird keeps its own place in the recording");
    assert!((first.1 - first.0 - the_window).abs() < 1e-4, "and every ask of it is its attack and its re-arm");

    // A row SHORTER than the window is taken whole — nothing is stretched and
    // nothing invented, the row is what the level's list carries.
    let short = one_bird.call_window(0.5, &mut draw).expect("its next attack at a shorter row");
    assert_eq!(short, (0.0, 0.5), "a row shorter than the call is the whole row");

    // THE CALL IS HELD BY ONE ANIMAL, AND A DYING ONE TAKES ITS OWN HELD CALL
    // WITH IT (the same word, point 3: "dead bird, end of sound or continue if
    // meantime appears attack"). The fight moves the sound; what is pinned here is
    // the state it moves the hold on — the hand-off the drain does after every
    // carry (`combat::answer_the_animals_rows`) and the one question it asks of
    // each animal every tick.
    let mut opened_the_call = a_bird();
    let mut carried_it_on = a_bird();
    opened_the_call.take_the_call(1);
    assert_eq!(
        opened_the_call.the_call_a_dying_animal_takes_with_it(),
        None,
        "a standing animal takes nothing with it"
    );
    carried_it_on.take_the_call(1);
    opened_the_call.drop_the_call_of(1);
    opened_the_call.hit_by_lion(1, 1_000.0, LionBlow::Blade);
    assert_eq!(opened_the_call.phase(), Phase::Dying, "the animal that OPENED the call is beaten");
    assert_eq!(
        opened_the_call.the_call_a_dying_animal_takes_with_it(),
        None,
        "…and its death is silent: another animal's bite carries that call"
    );
    carried_it_on.hit_by_lion(2, 1_000.0, LionBlow::Blade);
    assert_eq!(carried_it_on.phase(), Phase::Dying, "the animal that LAST carried the call is beaten");
    assert_eq!(
        carried_it_on.the_call_a_dying_animal_takes_with_it(),
        Some(1),
        "…and its death takes the sound with it"
    );
    assert_eq!(
        carried_it_on.the_call_a_dying_animal_takes_with_it(),
        None,
        "once, not on every tick of its dying rows"
    );

    // THE CLASS WITH NO BLOW TO CATCH asks the whole row, as its record wrote it:
    // no window and no length, which is what leaves the row's own cycle and the
    // per-animal gap in charge for it (`combat::answer_the_animals_rows`).
    let (word, window) = the_call_it_carries(object, run, Some(atk), None);
    assert_eq!(
        (word, window),
        (Some(1), None),
        "a record with no rows to arm its blow keeps its ask where it wrote it"
    );
}

// ————— The water that IS the level (the v0.4 order's C5) —————

/// ENA.03 the way the game reads it — the water chapter: its own
/// lion rows speak the medium, and the cast this test cares about is
/// the unboxed one (46 `PILARYB`, 44 `RBLOK`).
fn ena03() -> Manifest {
    crate::level::cached_manifest("ena-03")
}

/// THE WATER THAT IS THE LEVEL OWNS ITS ANIMALS, AND THE LEVEL'S OWN
/// BARRIERS ARE THEIR STRIP: ENA.03's sea is the span between the two
/// `blokady` walls it stands at the world's whole height (x=0,
/// x=5 170); its unboxed swimming animals — `A_RUN` rows with a
/// commanded gait and an armed `A_ATAK`, no `bounds=` — take that
/// span, the medium answering exactly as the pond owns a swimmer and
/// the ceiling's span owns a flyer. Nothing else in the staged tree
/// can read this way: no other bundle's animations answer the swim
/// family, so no other level authors a sea at all.
#[test]
fn the_water_that_is_the_level_owns_its_animals_and_its_barriers_are_their_strip() {
    let manifest = ena03();
    let sea = level_build::the_water_the_level_authors(&manifest);
    assert_eq!(
        sea,
        Some([0, 5170]),
        "the level wrote `ena.blk` as its two walls at the world's full height — the sea is the span between them, and nothing is invented"
    );
    for (slug, other) in [("zaria-01", zaria()), ("zaria-02", zaria02()), ("ran-01", ran())] {
        assert_eq!(
            level_build::the_water_the_level_authors(&other),
            None,
            "{slug}'s lion names no swim family: no sea is authored, so no unboxed animal can belong to one"
        );
    }
    // The animal half: the sawfish and the swimming `RBLOK` answer
    // the water arm and NOTHING else — the air this level also
    // authored (a `sufity` at y=20) does not claim them, since no
    // row of theirs speaks flight.
    let air = level_build::the_air_the_level_authors(&manifest);
    assert!(air.is_some(), "ENA.03 does author a ceiling — and it still claims none of these");
    let unboxed: Vec<&PlacedObject> =
        manifest.objects.iter().filter(|object| object.kind == "PILARYB" || object.kind == "RBLOK").collect();
    assert_eq!(unboxed.len(), 90, "46 sawfish and 44 `RBLOK`, none with a box of its own");
    for object in &unboxed {
        assert!(
            !is_actor(object, air, None),
            "no sea, no animal: the ceiling's span and a walk-state gait alone are not a medium for this pair"
        );
        assert!(
            is_actor(object, air, sea),
            "with the authored sea, the mover/striker test is this engine's whole animal law"
        );
    }
    // And the strip is the level's, to the pixel: build one of each
    // and read what bounds the bodies got.
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let build = |kind: &str| -> Creature {
        let (index, object) =
            manifest.objects.iter().enumerate().find(|(_, object)| object.kind == kind).expect("the level places it");
        let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
        let rest = &sheet.frames[creatures::rest_frame(object)];
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the medium's animal is built")
    };
    for kind in ["PILARYB", "RBLOK"] {
        let animal = build(kind);
        assert_eq!(
            animal.bounds,
            (0.0, 5170.0),
            "the {kind}'s strip is the level's own barriers, not an invented patrol"
        );
    }
    // And what their own rows command, their bodies do — the one
    // physics law every animal here already runs (`approach` at the
    // state's `accel+gravity` under its cap): the `RBLOK` rows write
    // `F=0,0 G=0,0` with a `T=25` cap and armed `ATC_ON/ATC_OFF` —
    // that is the still sentry the ZARIA.02 snake already is: it
    // holds the place the level placed it at, the authored column
    // stays the authored column, and it strikes what comes into the
    // window its rows armed. The sawfish rows write `G=300` — the
    // one force on that body is its own, and it sinks under it to
    // the ground this level authored, at the wall its record placed
    // it against, and no lower and no further than its rows say.
    let mut puffer = build("RBLOK");
    creatures::catch_in_the_ground(&mut puffer, &terrain);
    let (born_centre, born_line) = (puffer.centre, puffer.foot_line);
    let far = (world_height * 10.0, world_height * 10.0);
    for _ in 0..600 {
        puffer.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        assert!(
            (puffer.foot_line - born_line).abs() < 0.01 && (puffer.centre - born_centre).abs() < 0.01,
            "an `F=0,0 G=0,0` gait is a sentry at its post — the record's `T=25` caps what a blow may move it, it does not drive it"
        );
        assert!(
            puffer.centre >= puffer.bounds.0 - 0.01 && puffer.centre <= puffer.bounds.1 + 0.01,
            "the sea's ends are its walls, and the body holds inside them"
        );
    }
    // The sawfish's rows are the other half of the reading, read
    // exactly as written: `G=300` sits in the vector's FIRST slot —
    // the force is by_x, not down. Measured at this sitting and it
    // shows in the body: the fish holds the depth the level placed
    // it at (`G`'s second slot is 0) and drives along the sea at its
    // authored 20 px/s cap, turning at the level's own walls — the
    // patrolling sawfish of the ride's chase, its patrol made of its
    // record's words and the level's barriers, nothing invented.
    let mut sawfish = build("PILARYB");
    creatures::catch_in_the_ground(&mut sawfish, &terrain);
    let born_line = sawfish.foot_line;
    let mut farthest = sawfish.centre;
    for _ in 0..2400 {
        sawfish.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        assert!(
            (sawfish.foot_line - born_line).abs() < 0.01,
            "a by_x `G` is not a fall: the fish keeps its authored depth"
        );
        assert!(
            sawfish.centre >= sawfish.bounds.0 - 0.01 && sawfish.centre <= sawfish.bounds.1 + 0.01,
            "the fish turns at the level's walls, as every bounded animal already does"
        );
        farthest = farthest.max(sawfish.centre);
    }
    assert!(
        farthest > 380.0,
        "20 s of its own by_x force at its authored 20 px/s cap carries it the whole ~400 px off its post: reached x={farthest:.0}"
    );
    assert!(
        farthest < 2_000.0,
        "at its own cap — the whole 5 170 px span is minutes of swimming, and what the chase looks like in the window is the acceptance's to weigh, cited not invented"
    );
}

/// THE SAWFISH ANSWERS NO END, AND THE FAUNA THAT NAME THEIR LIFE
/// ANSWER THEIR OWN NUMBERS (the owner, 2026-12-12: "Sawfish
/// unkillable" and "the harpoon does fell fauna after several shots
/// (their authored energy answers, not a new rule)"). Read at the
/// shipped records: the sawfish writes no `energy=` and no `K_NEVER`
/// — its life is stated by the engine as unspendable, cited at the
/// silence — while the puffer's 60 and the clam's 40 come down over
/// several of the engine's own throws (35 each, `lion_contact_damage`)
/// exactly as they were before any of this, and the `RBLOK` that
/// names nothing keeps this engine's default 20.
#[test]
fn the_sawfish_answers_no_end_and_the_fauna_answer_their_own_energies_to_the_bolt() {
    let manifest = ena03();
    let (air, sea) =
        (level_build::the_air_the_level_authors(&manifest), level_build::the_water_the_level_authors(&manifest));
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let far = (world_height * 10.0, world_height * 10.0);
    let build = |kind: &str| -> Creature {
        let (index, object) =
            manifest.objects.iter().enumerate().find(|(_, object)| object.kind == kind).expect("the level places it");
        let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
        let rest = &sheet.frames[creatures::rest_frame(object)];
        Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), Tunables::default(), air, sea)
            .expect("the animal is built")
    };
    let settle = |animal: &mut Creature| {
        for _ in 0..240 {
            animal.step(PHYS_DT, &terrain, far, LionStance::Standing, world_height);
        }
    };
    // The puffer: `PIRANIA` names `energy=60` — one bolt's 35 only
    // wounds it, a second, after the reel has run its rows, ends it.
    let mut puffer = build("PIRANIA");
    let hit = |animal: &mut Creature, id: u32| animal.hit_by_lion(id, LION_CONTACT_DAMAGE, LionBlow::Thrown);
    assert!(hit(&mut puffer, 1), "the first bolt lands");
    assert_ne!(
        puffer.phase(),
        Phase::Dying,
        "60 of authored life does not end at 35 — the puffer takes its reel, not its end"
    );
    settle(&mut puffer);
    assert!(hit(&mut puffer, 2), "the second bolt lands, after the first one's window ran its rows");
    assert_eq!(puffer.phase(), Phase::Dying, "and its own number ends it — the harpoon fells the fauna, no new law");
    // The `RBLOK` names nothing: the stated default (20) stands, and
    // one bolt is more than it.
    let mut unnumbered = build("RBLOK");
    settle(&mut unnumbered);
    assert!(hit(&mut unnumbered, 3), "the bolt lands");
    assert_eq!(
        unnumbered.phase(),
        Phase::Dying,
        "the unnamed keeps the engine's stated default — cited at the read, not raised to a new number"
    );
    // The sawfish: every bolt lands and is answered; only ENDING is
    // refused. Twelve throws, each after its window, and the fish
    // stays alive on an unspendable life.
    let mut sawfish = build("PILARYB");
    for id in 10..22 {
        settle(&mut sawfish);
        assert!(hit(&mut sawfish, id), "blow {id} lands — the blow is spent and answered like anywhere");
        assert_ne!(
            sawfish.phase(),
            Phase::Dying,
            "and no blow ends it: the life is unspendable, the record's silence cited"
        );
    }
    assert_eq!(sawfish.hp(), f32::INFINITY, "the unspendable life is the named engine answer, not a big number");
}

/// ENA.03's `PERLOPL` school answers the four phases its own record
/// writes, end to end: the patrol, the standing tell, the reel that
/// stops hurting and walks back, and the end. Read from the staged
/// bundle and cross-checked against the running game 2026-12-14: the
/// record writes `damage=60 energy=40`, `scope=20`, and four states —
/// `[A_RUN]` (a BY_X list, one art step per 4 px travelled, 62 px a
/// cycle), `[A_ATAK]` (18 rows, 15 200 ms, `ATC_ON…ATC_OFF` at rows
/// 1…16 opened on row 11, the row its shells reach open), `[A_DOSTAL]`
/// (47 rows, 20 000 ms, its last ten cycles frames 7…10 — the flag
/// held), `[A_DEAD]` (eight 200 ms rows, the burst). What its
/// transitions name is a wound with ONE way out — `[A_RUN]` and
/// `[A_ATAK]` key `AC_ENEMY_ATC` to `A_DOSTAL`, and `[A_DOSTAL]` keys
/// `AC_BREAK_NEXT` back to `[A_RUN]` — and at this engine's row tempo
/// (÷4, the same reading every animal's rows get) that is a 3.80 s
/// tell with its bite out at 2.40…3.40, and a 5.00 s reel. The
/// authored 40 against this engine's one throw price (35) is what
/// makes the first bolt a wound and never an end.
#[test]
fn the_clam_school_answers_the_four_phases_its_own_record_writes() {
    let manifest = ena03();
    let sea = level_build::the_water_the_level_authors(&manifest).expect("the level authors its sea");
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let far = (world_height * 10.0, world_height * 10.0);
    let (index, object) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "PERLOPL").expect("the level places it");
    let run_state =
        object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run_state].sheet).expect("its art is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let mut clam = Creature::from_placed(
        index,
        object,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        Some(sea),
    )
    .expect("the animal is built");
    let state = |animal: &Creature| object.anims[animal.active_anim()].state.as_str();
    let step = |animal: &mut Creature, lion: (f32, f32), ticks: usize| {
        for _ in 0..ticks {
            animal.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        }
    };
    // PHASE ONE — the patrol. The animal walks its sea and its art is
    // the swim list.
    assert_eq!(clam.hp(), 40.0, "the authored `energy=40`, not the engine's default and not the shark's 100");
    step(&mut clam, far, 240);
    assert!(!clam.attacking, "with the lion out of its ask the clam only swims");
    assert_eq!(state(&clam), "A_RUN", "the patrol wears `[A_RUN]`");
    // PHASE TWO — the tell. A lion inside the ask starts the gesture,
    // and the animal STANDS through its own rows (the engine's one
    // law for every animal). What its rows no longer arm is a REACH:
    // the owner's order of 2026-12-14 is that "touching should be only
    // way to get demage from that enemy", so the price is asked at the
    // meeting of the two models — `bites_on_contact`, at `body_box` —
    // and never past its picture.
    let beside = (clam.centre + 30.0, clam.foot_line);
    step(&mut clam, beside, 1);
    assert!(clam.attacking, "inside the ask: the gesture starts, so the school is not inert");
    assert_eq!(state(&clam), "A_ATAK", "the tell wears `[A_ATAK]`");
    let coasted_to = {
        step(&mut clam, beside, 60);
        clam.centre
    };
    step(&mut clam, beside, 120);
    assert!(
        (clam.centre - coasted_to).abs() < 1.0,
        "the record caps its `A_ATAK` below its run — and the engine's law stands it through its own rows: the coast-out is its authored drive braking (8 px measured), then it holds — the easy shot the owner asked for"
    );
    assert!(clam.bites_on_contact(), "the meeting of the two models is what its `damage=60` is asked at");
    step(&mut clam, beside, 180);
    assert!(clam.attacking, "the tell runs to the rows its record wrote (2.50 s of its 3.80 s)");
    assert!(
        !clam.striking(),
        "and its `ATC_ON…ATC_OFF` rows 1…16 arm no bite past its picture — the reach that record wrote is overridden, cited at `is_a_giving_up_school`"
    );
    // The gesture runs to the end its record wrote and the animal is
    // back to its patrol before the bolt is asked (a blow that lands
    // mid-gesture is the other branch, and the crocodile's test owns it).
    step(&mut clam, far, 480);
    assert!(!clam.attacking, "the tell ends at its own rows — 3.80 s — and the patrol takes over");
    // PHASE THREE — the reel. The first bolt (35) meets 40 of authored
    // life: it wounds, it does not end. The record keys `AC_ENEMY_ATC`
    // to `A_DOSTAL` from BOTH of its live states, and this engine
    // plays that reel: the flag art, no blow out of it at all (the
    // give-up hurts nobody), nothing flickering over it, and its rows
    // back to the patrol.
    let before_reel = clam.hp();
    assert!(clam.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Thrown), "the bolt lands");
    assert!(clam.hp() > 0.0, "40 of authored life does not end at 35 — {before_reel} − 35 leaves it standing");
    assert_eq!(clam.phase(), Phase::Hit, "the wound's only way out is the reel the record keys");
    assert_eq!(state(&clam), "A_DOSTAL", "the reel wears the flag rows — frames 0…10 then 7…10 held");
    assert!(
        !clam.blinking(),
        "and nothing flickers over it: the give-up is not a wound (the owner, 2026-12-14: it shouldnt blink on give up animation)"
    );
    assert!(!clam.striking(), "a flagged clam hurts no one");
    assert!(
        !clam.may_bite_now(),
        "…nor does its body: the level's bite loop asks `may_bite_now`, and a body in its give-up answers nothing to a lion pressed on it"
    );
    // …and it cannot start a new gesture while the flag runs, even
    // with the lion still beside it: `can_attack` asks for `Alive`.
    step(&mut clam, beside, 300);
    assert!(!clam.attacking, "the flag holds the bite off, not just the art");
    assert!(!clam.may_bite_now(), "…and the flag, mid-window, still asks him nothing");
    // The reel is 20 000 source ms at the engine's ÷4 row tempo —
    // 5.00 s — and `AC_BREAK_NEXT → A_RUN` is its last word.
    step(&mut clam, far, 60 * 120);
    assert_eq!(clam.phase(), Phase::Alive, "not finished, the flag ends at its own rows and walks back to the patrol");
    assert_eq!(state(&clam), "A_RUN", "the return is `[A_RUN]`, as its transition states");
    // PHASE FOUR — the end. A bolt after the reel takes the animal
    // below zero: the burst its `[A_DEAD]` draws, eight 200 ms rows
    // at the engine's tempo = 0.40 s, and then the level takes it out.
    assert!(clam.hit_by_lion(2, LION_CONTACT_DAMAGE, LionBlow::Thrown), "the finishing bolt lands");
    assert_eq!(clam.phase(), Phase::Dying, "40 of authored life has met two throws of 35");
    assert_eq!(state(&clam), "A_DEAD", "the end wears the burst rows, and its sound row, as written");
    step(&mut clam, far, 100);
    assert!(clam.dying_finished(), "the burst runs its rows out and the level takes the body out");
}
