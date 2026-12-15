//! ZARIA.02's placed animals: the twelve that each keep their own
//! shape, the crocodile's named reactions and its own pace, the
//! snake's head, a blow into a bite, and the death that asks to
//! change the level.

use super::*;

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
