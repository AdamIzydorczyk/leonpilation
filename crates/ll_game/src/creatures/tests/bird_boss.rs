//! ZARIA.01's own bird: its stone among the volcanoes, the fight its
//! leaf writes, the clock a spent life starts again, its words, its
//! picture that is the way it flies, and the ground his stage stands
//! on — including the bird a record carries in a canvas.

use super::*;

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
/// `creatures::fight::StagePicture`; what is pinned here are the record's own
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
