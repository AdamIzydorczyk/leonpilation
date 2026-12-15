//! The rows a blow writes: the spans of his own rows, the loop past
//! which a state hides its weapon, the end its rows or its named state
//! gives it, and the row every attack's art reaches on.

use super::*;

#[test]
fn the_blow_spans_his_own_rows_write() {
    // The law `state_blow_spans` answers is the one his own rows
    // write. `[A_FIGHT]`: a wind-up, an armed strike (`8,300,ATC_ON
    // … 13,100,ATC_OFF`), one guard row, then a second wind-up and a
    // second armed strike — two blows, divided where the arm comes
    // back to the guard.
    let machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
    assert_eq!(state_blow_spans(&machete), vec![(0, 11), (12, 18)]);

    // `A_FG_PACKA`: one armed thrust (`8,0,ATC_ON … 14,200,ATC_OFF`)
    // and `15,200,GOTO 8`, its own cycle running that thrust again.
    // The first press is the state up to that jump; the second takes
    // the cycle from the row the jump names. Neither runs the five
    // rows past it — those are the packa putting itself away, and
    // they belong to the end of the attack, not to a blow (`own_hide`).
    let packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
    assert_eq!(state_blow_spans(&packa), vec![(0, 15), (7, 15)]);

    // The air poses arm one strike and write no second pass: one
    // blow, and the pickaxe cut, which arms nothing, is one too.
    assert_eq!(state_blow_spans(&attack_rows(6, &[(2, 5)], &[])), vec![(0, 5)]);
    assert_eq!(state_blow_spans(&attack_rows(9, &[], &[])), vec![(0, 8)]);
}
#[test]
fn a_state_hides_its_weapon_with_the_rows_past_its_own_loop() {
    // The packa: the thrust and its cycle, then `6,200 5,200 4,200
    // 3,200 2,200` — the rows it walks when the cycle is NOT taken,
    // which are the packa coming off his paw.
    let mut packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
    for (index, frame) in [5usize, 4, 3, 2, 1].iter().enumerate() {
        packa.timeline[16 + index].0 = *frame;
    }
    let hidden = own_hide(&packa).expect("rows of their own art past the loop");
    assert_eq!(
        hidden.timeline.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(),
        vec![5, 4, 3, 2, 1],
        "its own rows, in the order its record wrote them"
    );
    assert!(
        hidden.atc.is_empty() && hidden.loops.is_empty() && hidden.pull.is_empty(),
        "the put-away fights nobody, cycles nothing and carries him nowhere"
    );

    // The machete's row past its loop is the frame it is already on
    // (`19,100` follows `19,200,FC 120,0`), so it hides nothing —
    // which is exactly why that record names a sheathe state instead.
    let mut machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
    machete.timeline[19].0 = machete.timeline[18].0;
    assert!(own_hide(&machete).is_none(), "no picture of its own to hide with");

    // The crouch poses loop on their LAST row: there are no rows past
    // it, and their own lines stand him back up (`A_DRAP(1)=K_GEN1`).
    assert!(own_hide(&attack_rows(11, &[(6, 8)], &[(10, 6)])).is_none());
}
#[test]
fn a_fight_ends_with_its_own_rows_or_with_the_state_it_names() {
    // The order is the record's: a state carrying its own put-away
    // ends with it; one that only names a sheathe state borrows that;
    // one naming neither simply stops.
    let mut sheathe = attack_rows(5, &[], &[]);
    sheathe.state = "A_FIGHT_END".to_string();
    let mut machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
    machete.state = "A_FIGHT".to_string();
    machete.timeline[19].0 = machete.timeline[18].0;
    machete = hands_off_rows(machete, "A_FIGHT_END");

    let anims = vec![machete.clone(), sheathe.clone()];
    let (end, ticks) = fight_end(&machete, &anims).expect("the sheathe its line names");
    assert_eq!(end.timeline, sheathe.timeline, "the state it names, not its own rows");
    assert_eq!(ticks, rows::state_ticks(&sheathe, rows::TIME_FEED_SCALE), "played at its own row clock");

    let mut packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
    packa.state = "A_FG_PACKA".to_string();
    for (index, frame) in [5usize, 4, 3, 2, 1].iter().enumerate() {
        packa.timeline[16 + index].0 = *frame;
    }
    packa = hands_off_rows(packa, "A_DRAP");
    let (end, _) = fight_end(&packa, &anims).expect("its own put-away");
    assert_eq!(end.sheet, packa.sheet, "the hand it is holding, not the other one's");
    assert_eq!(end.timeline.len(), 5, "and only those rows");

    let mut plain = attack_rows(9, &[(2, 5)], &[]);
    plain.state = "A_KAMIEN".to_string();
    assert!(fight_end(&plain, &anims).is_none(), "a state writing neither ends at its last row");
}
#[test]
fn the_packa_puts_itself_away_and_the_machete_has_its_sheathe() {
    // Every hand used to be sent through the machete's `A_FIGHT_END`.
    // The records answer three different ways, and the cooked level is
    // the authority: the packa ends with rows of its own sheet, the
    // machete with the state its line names, the crouch and air poses
    // with nothing at all.
    let manifest = zaria();
    let kit = load_fight(&manifest.animations).expect("the level's lion writes fight states");
    let sheathe = find_timeline(&manifest.animations, "A_FIGHT_END", "fight").expect("its sheathe");
    let machete = kit.spec(ItemKind::Machete, FightVariant::Ground).expect("the machete's ground blow");
    assert_eq!(
        machete.end_timeline.as_ref().map(|timeline| &timeline.timeline),
        Some(&sheathe.timeline),
        "the machete's own line names `A_FIGHT_END(1)=AC_BREAK_NEXT`"
    );

    let packa = kit.spec(ItemKind::Packa, FightVariant::Ground).expect("the packa's ground thrust");
    let hidden = packa.end_timeline.as_ref().expect("the packa hides itself");
    assert_eq!(hidden.sheet, "fight2", "with art of the hand it is holding");
    assert_eq!(
        hidden.timeline.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(),
        vec![5, 4, 3, 2, 1],
        "the rows past its own `GOTO`, walked back down the thrust"
    );
    assert!(packa.end_ticks > 0, "and they are played, not skipped");

    for (kind, variant) in [
        (ItemKind::Machete, FightVariant::Down),
        (ItemKind::Packa, FightVariant::Down),
        (ItemKind::Machete, FightVariant::Up),
        (ItemKind::Packa, FightVariant::Up),
    ] {
        let spec = kit.spec(kind, variant).expect("the pose the level writes");
        assert_eq!(
            spec.end_ticks, 0,
            "{kind:?} {variant:?}: its own lines stand him up or hand back \
             to the jump — no sheathe art belongs to this pose"
        );
    }
}
#[test]
fn the_cycles_of_a_chain_begin_where_the_state_arms_its_strike() {
    // The opening rows of `[A_FIGHT]` draw frames of `seq=fight`
    // that show the lion reaching an EMPTY PAW behind his back and
    // pulling the machete out; `A_FG_PACKA` opens the same way,
    // the packa coming off his paw. Those rows belong to the
    // attack that starts when the weapon leaves the bag. A chain
    // cycle back to that blow plays the state's cycle version
    // instead — the same rows cut to begin at the state's own
    // first `ATC_ON`, the one marker that says the strike has
    // begun.
    let manifest = zaria();
    let kit = load_fight(&manifest.animations).expect("the level's lion writes fight states");
    for (kind, states) in
        [(ItemKind::Machete, ["A_FIGHT", "A_FIGHT_DOWN"]), (ItemKind::Packa, ["A_FG_PACKA", "A_FG_PACKA_DN"])]
    {
        for (variant, state) in [FightVariant::Ground, FightVariant::Down].into_iter().zip(states) {
            let tl = find_timeline(&manifest.animations, state, "").expect("the state the level writes");
            let armed = tl.atc.first().expect("the state arms its strike").0;
            assert!(armed > 0, "{state} opens with rows before its strike");
            let spec = kit.spec(kind, variant).expect("the pose the level writes");
            let full = &spec.blows[0];
            assert_eq!(
                full.timeline.timeline[0], tl.timeline[0],
                "the FIRST press keeps the drawing-of-the-weapon opening"
            );
            let cycle = spec.cycle_replay.as_ref().expect("a chaining state has a cycle version of its first blow");
            assert_eq!(
                cycle.timeline.timeline[0], tl.timeline[armed],
                "{state} {variant:?}: the cycle begins at the row the state's own \
                 `ATC_ON` arms — not at the reach into the backpack"
            );
            assert_eq!(
                cycle.windows.first().map(|window| window.0),
                Some(0),
                "the cycle's strike is open from its first tick"
            );
            assert!(cycle.atk_ticks < full.atk_ticks, "and it is the shorter strike, not the whole opening state");
        }
    }
    for kind in [ItemKind::Machete, ItemKind::Packa] {
        let spec = kit.spec(kind, FightVariant::Up).expect("the pose the level writes");
        assert!(spec.cycle_replay.is_none(), "the air poses never chain, so they have no cycle to trim");
    }
}
#[test]
fn each_blow_carries_its_own_windows_and_its_own_pull() {
    // Split at the guard row, the second blow's numbers are relative
    // to ITS first row: its `ATC_ON…ATC_OFF` pair still opens the
    // strike at the rows the art has the arm out, and only the `FC`
    // rows inside its own span carry him. Rows of 400 ms each are
    // exactly 5 ticks, so the expected numbers are plain.
    let mut tl = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
    tl.pull = vec![(6, 100.0, 0.0), (12, 100.0, 0.0), (17, 120.0, 0.0)];
    let blows = attack_blows(&tl);
    let row = rows::row_tick(400, rows::TIME_FEED_SCALE);
    assert_eq!(blows.len(), 2);
    assert_eq!(blows[0].atk_ticks, 12 * row, "rows 0..=11");
    assert_eq!(blows[0].windows, vec![(5 * row, 11 * row)], "armed at its rows 5..=10");
    assert_eq!(blows[0].pull, vec![(6 * row, 7 * row, 100.0 * lion::FC_PX_PER_UNIT)]);
    assert_eq!(blows[1].atk_ticks, 7 * row, "rows 12..=18: the row it loops from ends the blow");
    assert_eq!(
        blows[1].windows,
        vec![(3 * row, 7 * row)],
        "its own pair, from its own row 3, held open to the last row of the blow \
         (`ATC_ON` with no `ATC_OFF` is armed until the state ends)"
    );
    assert_eq!(
        blows[1].pull,
        vec![(1, row, 100.0 * lion::FC_PX_PER_UNIT), (5 * row, 6 * row, 120.0 * lion::FC_PX_PER_UNIT),]
    );
}

/// The row each of this level's attacks lands on, measured by the
/// cooker off the animal's own art: the rhinoceros row 4 of its nine
/// — a row INSIDE the window its record arms, one after `ATC_ON`,
/// where its horn is down at ground level. The level's other three
/// attackers (spider, louse, bird) are pinned only to the weaker law:
/// the measured row never falls outside the authored window, so the
/// art can only ever narrow a blow, never invent one the record did
/// not arm. (The user, 2026-11-30: "the rhino's damage arrives
/// before its attack art".)
#[test]
fn every_attack_of_this_level_names_the_row_its_art_reaches_on() {
    let manifest = zaria();
    for kind in ["NOSOROG", "PAJAK", "LICHA", "SEP", "SEP2"] {
        let placed = manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .unwrap_or_else(|| panic!("ZARIA.01 places a {kind}"));
        let attack = placed
            .anims
            .iter()
            .find(|anim| anim.state == "A_ATAK")
            .unwrap_or_else(|| panic!("and {kind} attacks with its own state"));
        let (on, off) = *attack.atc.first().unwrap_or_else(|| panic!("{kind}'s record arms its own window"));
        let row = attack.contact.expect("{kind}'s art moves: it names a row");
        assert!(
            on <= row && row <= off,
            "{kind}: the row its art reaches on ({row}) is inside the \
             window its record arms ({on}…{off})"
        );
        if kind == "NOSOROG" {
            assert_eq!(
                row, 4,
                "the horn's tip is at ground level, in the lion's legs, \
                 one row after the record arms the blow"
            );
        }
    }
}
/// The same rows on the census level, ZARIA.02, and named exactly for
/// the two animals the 2026-12-05 report is about: the snake's bite
/// belongs on row 5 of its ten — the row its head is out on, one row
/// EARLIER than the pose-change reading answered with — and the
/// crocodile's on row 7 of its twelve, where its own art is out, near
/// the end of the window its record arms (3…7). The rest of the
/// level's attackers are held to the weaker law, as above: the row the
/// art reaches on never falls outside the window the record armed.
/// (The user, 2026-12-05: "check that snake attack is synced with
/// animation and demage is taken when animation is extended as far as
/// possible during the attack, same bahaviour like all mlee atackikng
/// animals should have".)
#[test]
fn every_attack_of_the_census_level_names_the_row_its_art_reaches_on() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.02 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    for kind in ["CROCODIL", "SNAKE", "PARROT", "SEP", "PAJAK", "LICHA", "NOSOROG"] {
        let placed = manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .unwrap_or_else(|| panic!("ZARIA.02 places a {kind}"));
        let attack = placed
            .anims
            .iter()
            .find(|anim| anim.state == "A_ATAK")
            .unwrap_or_else(|| panic!("and {kind} attacks with its own state"));
        let (on, off) = *attack.atc.first().unwrap_or_else(|| panic!("{kind}'s record arms its own window"));
        let row = attack.contact.expect("{kind}'s art moves: it names a row");
        assert!(
            on <= row && row <= off,
            "{kind}: the row its art reaches on ({row}) is inside the \
             window its record arms ({on}…{off})"
        );
        if kind == "SNAKE" {
            assert_eq!(
                row, 5,
                "the row its head stands furthest out on — the pose reading alone \
                                answered 6, which is the head coming back in"
            );
        }
        if kind == "CROCODIL" {
            assert_eq!(row, 7, "its jaw is out at the last row its record arms the blow for");
        }
    }
}
