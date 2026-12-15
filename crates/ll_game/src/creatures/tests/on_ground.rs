//! An animal on its ground: the patrol inside its bounds, the chase
//! inside scope, the bite at its rows' strike, the sound and reaction
//! its own states name, and the placement that stands it on ground.

use super::*;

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
