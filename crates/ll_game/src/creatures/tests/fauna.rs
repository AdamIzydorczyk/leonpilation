//! The smaller fauna: a shot bird's own parachute, bites armed in
//! their rows, fish with authored damage and no attack state, what a
//! meeting is, and the immunity a struck animal shares with the lion.

use super::*;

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
