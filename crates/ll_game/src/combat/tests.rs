use super::*;
use crate::tunables::Tunables;

use crate::creatures;
use crate::creatures::LionStance;
use crate::rides_a_plane;
use crate::rows;
use crate::terrain::Terrain;
use ll_cook::manifest::PointI32;
use ll_cook::manifest::{Manifest, PlacedObject};
use std::path::Path;

/// What a test asks when it wants every animal in the level: the line the
/// picture begins at. Only a level's own end guard is held out before a
/// line, and none of these fixtures is one, so any view answers
/// `Creature::in_the_picture` — `f32::MAX` says "the view has reached
/// everything the level has".
const THE_WHOLE_PICTURE: f32 = f32::MAX;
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
/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}
/// The other cooked level these two tests ask — ENA.03, read the same
/// way: its animals are its records, so the test reads them off the
/// shipped bundle rather than inventing a state shape.
fn ena() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}
/// A placed animal of a cooked level, built the way the load builds one:
/// its record's own locomotion sheet for the rest picture, the water the
/// level authors, and the tunables the caller asks with — so a test never
/// types a level's numbers by hand.
fn placed_swimmer(manifest: &Manifest, kind: &str, props: Tunables) -> Creature {
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == kind)
        .unwrap_or_else(|| panic!("this level places its {kind}"));
    placed_at(manifest, index, object, props)
}
/// The same animal at the placement a test names — a chain's crown, say —
/// so a pin can cite the exact body the level's own route meets instead
/// of the first one in the list.
fn placed_swimmer_at(manifest: &Manifest, kind: &str, at: (i32, i32), props: Tunables) -> Creature {
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == kind && (object.pos.left, object.pos.top) == at)
        .unwrap_or_else(|| panic!("this level places its {kind} at ({}, {})", at.0, at.1));
    placed_at(manifest, index, object, props)
}
fn placed_at(manifest: &Manifest, index: usize, object: &PlacedObject, props: Tunables) -> Creature {
    let sheet = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == object.anims[creatures::run_anim_index(object)].sheet)
        .expect("its swim sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let sea = crate::level_build::the_water_the_level_authors(manifest);
    Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, None, sea)
        .unwrap_or_else(|| panic!("the {kind} is placed", kind = object.kind))
}
/// A state's row list of `n` rows of 400 ms (exactly 5 ticks each),
/// arming `atc` and writing `loops` — the shapes the lion's own
/// attack states write, without their art.
fn attack_rows(row_count: usize, atc: &[(usize, usize)], loops: &[(usize, usize)]) -> StateTimeline {
    StateTimeline {
        state: "A_TEST".to_string(),
        sheet: "fight".to_string(),
        timeline: (0..row_count).map(|frame_number| (frame_number % 8, 400)).collect(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: loops.to_vec(),
        transitions: Vec::new(),
        pull: Vec::new(),
        atc: atc.to_vec(),
        // The level's own word for what this state sounds like; these
        // fixtures are about the body, not the sound.
        sound: None,
        // The `time=` word is the box's own open-for; these fixtures are
        // about the body. (The schema fixture pins it below.)
        time: None,
        physics: None,
    }
}
/// The same rows with the one hand-off their record writes when they
/// run out: `[A_FIGHT]` names `A_FIGHT_END`, `[A_FG_PACKA]` names
/// `A_DRAP`. That line, not this engine, decides what an attack ends
/// with.
fn hands_off_rows(mut tl: StateTimeline, target: &str) -> StateTimeline {
    tl.transitions = vec![(target.to_string(), Some("1".to_string()), "AC_BREAK_NEXT".to_string())];
    tl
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

/// The rhinoceros's blow, on the level's own animal: its record arms
/// `ATC_ON` on row 3 of nine rows of 400 ms, and its art comes down
/// through rows 3…5 — the horn is at ground level, in the lion's
/// legs, at row 4. So the blow is out 0.40 s into its 0.90 s state,
/// not 0.30 s: a tenth of a second later, which is the difference
/// between the lion being hurt and then watching a horn arrive.
#[test]
fn the_rhino_s_blow_lands_where_its_horn_arrives() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, rhino) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "NOSOROG")
        .expect("ZARIA.01 places a rhinoceros");
    let run = rhino.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == rhino.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(rhino)];
    let mut creature = Creature::from_placed(
        object_index,
        rhino,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the rhinoceros is placed");

    // Stand the lion right in front of it: the reach that opens the
    // gesture is the rhino's own, and it is already covering him.
    let lion = (creature.centre + 30.0, creature.foot_line);
    let mut began = None;
    let mut bit = None;
    for tick in 0..200 {
        if creature.attacking {
            let began = *began.get_or_insert(tick);
            if creature.striking() && bit.is_none() {
                bit = Some(tick - began);
            }
        }
        creature.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
    }
    let began = began.expect("it attacks what stands in its reach");
    let bit = bit.expect("and its blow goes out inside its own window");
    let into = (began + bit) as f32 * PHYS_DT;
    assert!(
        (into - 0.40).abs() < 0.02,
        "the blow is out 0.40 s into the state — row 4, where the \
         horn is down at the lion'sheet legs — not the 0.30 sheet its \
         ATC_ON row alone would say: {into:.3} sheet"
    );
}
/// The blink is not only "no damage": while it runs the animals'
/// bodies do not shove him either ("during i-frame phisical efect
/// should also dont touch not only give no demage", the user,
/// 2026-11-30). Asked on the level's own rhinoceros, whose states
/// the record says ARE bodies (`SEMI_SOLID`): the same meeting that
/// moves a lion who can be hurt leaves the one whose reaction is
/// running exactly where he stands.
#[test]
fn a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, rhino) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "NOSOROG")
        .expect("ZARIA.01 places a rhinoceros");
    let run = rhino.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == rhino.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(rhino)];
    let mut creature = Creature::from_placed(
        object_index,
        rhino,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the rhinoceros is placed");
    for _ in 0..120 {
        creature.step(
            PHYS_DT,
            &terrain,
            (creature.centre + 30.0, creature.foot_line),
            LionStance::Standing,
            world_height,
        );
    }
    assert_eq!(creature.phase(), Phase::Alive, "it stands there, alive");
    let is_body = rhino.anims.get(creature.active_anim()).and_then(|anim| solid_word(anim.solid.as_deref()));
    assert_eq!(
        is_body,
        Some(false),
        "and the state it shows is a body that gives way, exactly as its \
         record writes (`SEMI_SOLID` on `[A_RUN]`)"
    );

    // Stand him inside that body: 14 px of side overlap, his feet
    // on its floor line. The boxes overlap on both axes and the
    // shallower side is x — the one meeting that pushes at all.
    let body = creature.body_box();
    let (across, line) = (body.2 - 4.0, body.3);
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));

    // A lion who can be hurt is moved out of it, away from the
    // animal he is pressed against.
    let mut free = Lion::new(across, line, Tunables::default());
    assert!(!free.blinking(), "nothing is running yet");
    push_lion_off_bodies(
        &mut free,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    let moved = free.centre - across;
    assert!(
        moved.abs() > 0.0 && moved.signum() == (across - creature.centre).signum(),
        "a body that gives way still moves a lion who can be hurt: {across} → {}",
        free.centre,
    );

    // The same meeting, the same step, with his reaction's rows
    // running: he stays exactly where the blow left him.
    let mut blind = Lion::new(across, line, Tunables::default());
    assert!(blind.hit_from(creature.centre, 10.0, 4), "the first blow lands");
    assert!(blind.blinking(), "and its rows ARE the window");
    // The blow's own knockback is not what is asked of here: put
    // him back inside the body and ask only the meeting.
    blind.centre = across;
    push_lion_off_bodies(
        &mut blind,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    assert_eq!(blind.centre, across, "the blink keeps the bodies off him, not just the bites");
}
/// NOTHING STANDS A BODY BUT THE WORD ITS OWN STATE WRITES (**ENGINE
/// LAW**, 2026-12-13). ENA.03 places 44 `RBLOK` in four diagonal chains
/// across its corridor — x=1 600…1 980, 2 600…2 980, 3 600…3 980, 4 500…4
/// 880, five steps and a foot stone each — and the record makes every one
/// of them a swimmer: `[A_RUN] physics cap=(25,0) accel=(0,0)`, an `A_ATAK`
/// state with `AC_ENEMY` lines, no `SOLID`-family word in any state, and —
/// read over the bundle the same day and this one — no `damage=` on any of
/// the 44. For one day this family was named a body that HOLDS, at the
/// owner's "Solid AND they hurt" (2026-12-12), cited at the record it
/// overrode. He took the holding back at the same window the next day:
/// "for now nothing is solid except that elements that i mentioned, i will
/// tell what should be solid step by step" — and asked what that means for
/// an animal's body, the answer was "hurts, doesn't hold". So the word is
/// the whole answer, and the engine's own default (any animal with rows to
/// bite with is a giving-way body whatever its record wrote) is retired at
/// `combat::push_lion_off_bodies`. What is pinned here is the meeting the
/// unworded family answers: the block and the urchin field beside it — same
/// level, same state shape, no word — move him NOTHING, exactly as the
/// green fish the owner named already did
/// (`the_green_fish_the_owner_named_hurts_and_holds_nothing`), while the
/// animals whose states write `SEMI_SOLID` still give way a fifth of the
/// penetration (`a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_
/// him` asks that half, and `holding_like_a_wall_does_not_make_the_block_a_
/// wall` keeps the difference). His "and they hurt" is the other half and
/// is NOT dropped: it is the family's price, a question the records leave
/// unanswered and the owner has priced, and it is met where a blow is
/// asked, never here.
#[test]
fn nothing_stands_a_body_but_the_word_its_own_state_writes() {
    let manifest = ena();
    let objects = &manifest.objects;
    let (mut block, mut urchin) = (
        placed_swimmer(&manifest, "RBLOK", Tunables::default()),
        placed_swimmer(&manifest, "KOLC", Tunables::default()),
    );
    for creature in [&block, &urchin] {
        let placed = &objects[creature.src_index];
        assert!(
            !creatures::is_a_lane_block(placed) || placed.kind == "RBLOK",
            "and the family name reaches no other animal of this level — or of any staged bundle, where these 44 are the only `RBLOK`"
        );
        assert_eq!(
            solid_word(placed.anims[creature.active_anim()].solid.as_deref()),
            None,
            "neither the {} nor its neighbour writes a `SOLID` word in the state it is met in",
            placed.kind
        );
    }

    // The same meeting, twice: 14 px of side overlap against the face he
    // is pressing into, his feet on the creature's floor line, the boxes
    // over both axes and x the shallow side — the one meeting that would
    // push at all, if the record had said a body.
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    let ask = |creature: &mut Creature| {
        let body = creature.body_box();
        let mut lion = Lion::new(body.0 + 4.0, body.3, Tunables::default());
        lion.speed_across = 90.0; // the lion's own swim cap, pressed into it
        push_lion_off_bodies(&mut lion, std::slice::from_mut(creature), objects, THE_WHOLE_PICTURE, &his_box);
        (lion.centre - (body.0 + 4.0), lion.speed_across)
    };
    let (block_push, block_speed) = ask(&mut block);
    let (urchin_push, urchin_speed) = ask(&mut urchin);
    assert_eq!(
        block_push, 0.0,
        "the block gives way through him and moves him nothing: its record writes no word, \
         and no word is no body — {block_push}"
    );
    assert_eq!(
        urchin_push, 0.0,
        "and the urchin field beside it answers the same nothing, {urchin_push}: the two \
         meetings are one answer, and the fifth of the penetration belongs to a state that \
         wrote `SEMI_SOLID`"
    );
    assert_eq!(block_speed, 90.0, "…and the speed pressing into the meeting is his, untouched: {block_speed}");
    assert_eq!(urchin_speed, block_speed, "…the same answer down to the speed pressing into it");
}
/// EVERY LIVING ANIMAL HOLDS A LION SWIMMING IN THE WATER HIS OWN ROWS
/// TOLD OF (the owner, 2026-12-14, at his second ENA.03 list: *"enemies
/// should be blocking, not penetrable, same like in zarias level"*;
/// asked at the measured controls — the rhino meeting that shoves him
/// from 1645 to 1631 before the bite throws him — whether he meant a
/// hold or the throw-back, "A hold — bodies physically stop him", and
/// asked which of ENA's animals, "Every living animal holds"). This
/// narrows "nothing stands a body but the word its own state writes"
/// at the medium, cited there; the ground half of that pin above is
/// untouched by construction. THE NUMBERS ARE ZARIA'S, CARRIED NOT
/// INVENTED: the same two unworded animals of ENA.03 the ground-day
/// pin asked, answered now with the `SEMI_SOLID` answer — a fifth of
/// the penetration, the speed his — at the one changed fact: the lion
/// runs the gait this level's lion rows author, which no other staged
/// bundle's lion can (`lion::load_swim_medium` is the census).
#[test]
fn every_animal_holds_a_lion_swimming_in_the_water_his_rows_told_of() {
    let manifest = ena();
    let medium = crate::lion::load_swim_medium(&manifest.animations).expect("this level's lion rows author the medium");
    let objects = &manifest.objects;
    let mut block = placed_swimmer(&manifest, "RBLOK", Tunables::default());
    let mut urchin = placed_swimmer(&manifest, "KOLC", Tunables::default());
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    for creature in [&mut block, &mut urchin] {
        // The same meeting the ground-day pin asked: 14 px in past the
        // face, feet on the creature's floor line, x the shallow side.
        let body = creature.body_box();
        let ask = |creature: &mut Creature| {
            let mut lion = Lion::new(body.0 + 4.0, body.3, Tunables::default());
            lion.set_swim_medium(medium.clone());
            let water = Terrain::from_polylines(&[], 4000.0);
            // The gait starts itself where no floor stands — this
            // level's own load law (`step_swimming`), not a fixture's
            // favour. Stand him back at the meeting the pin asks.
            lion.step(&crate::lion::StepInput::default(), &water, 4000.0);
            assert!(lion.in_his_water(), "the body is under the gait, as it is at every spawn of this level");
            lion.centre = body.0 + 4.0;
            lion.foot_line = body.3;
            lion.speed_across = 90.0; // the lion's own swim cap, pressed into it
            push_lion_off_bodies(&mut lion, std::slice::from_mut(creature), objects, THE_WHOLE_PICTURE, &his_box);
            (lion.centre - (body.0 + 4.0), lion.speed_across)
        };
        let kind = objects[creature.src_index].kind.clone();
        let (moved, speed) = ask(&mut *creature);
        assert!(
            (moved.abs() - 14.0 / 5.0).abs() < 0.01 && moved.signum() == (body.0 + 4.0 - creature.centre).signum(),
            "the {kind} holds him now — out of the body by a fifth of the penetration, the rhino's own answer: {moved:+.2} px"
        );
        assert_eq!(speed, 90.0, "…a body that gives way never takes the speed, whatever its record wrote: {speed}");
    }
}
/// A lion stood at `at` in the water this level's own lion rows author —
/// the gait starts itself where no floor stands, which is the load's law
/// (`lion::load_swim_medium` into `Lion::set_swim_medium`), not a
/// fixture's favour.
fn stood_in_his_water(level: &LevelAssets, at: (f32, f32)) -> Lion {
    let medium =
        crate::lion::load_swim_medium(&level.manifest.animations).expect("this level's lion rows author the medium");
    let world_height = level.manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&level.manifest.ground.polylines, world_height);
    let mut lion = Lion::new(at.0, at.1, Tunables::default());
    lion.set_swim_medium(medium);
    lion.step(&crate::lion::StepInput::default(), &terrain, world_height);
    assert!(lion.in_his_water(), "the gait this level's lion rows author runs at every spawn of it");
    lion
}

/// A BLOW IN HIS WATER HAS TO REACH HIM — A BODY HE IS ALREADY STANDING
/// IN IS NOT ALSO BITING HIM (the owner's second ENA.03 list, 2026-12-14:
/// *"rest of enemies shouldn't give damage on touch but by dedicated
/// animation and demage must be sync with giving damage (like in zaria
/// level)"*). MEASURED FIRST, THE SYNC HE ASKS FOR IS THE RECORD'S OWN, and
/// a run now prints it: every ENA.03 blow that lands, lands on the row its
/// art reaches on — the `rblok` at 0.43 s of its 1.23 s state (its window
/// 0.43..1.08), the `krab` at 0.31 of 1.00 (0.30..1.00), the `rekin` at
/// 1.01 of 1.25 (1.00..1.10), the `rpila` at 1.06 of 1.33 (1.05..1.17), the
/// `rmlot` at 0.48 of 1.62 (0.47..1.08). What his words reach is the other
/// half, and that half is not right: this level STANDS its animals in his
/// lane, and the reach its records write wakes them with him already there —
/// measured opening `A_ATAK` at 90, 86, 75, 70, 59, 54, 44, 40, 37, 30, 20,
/// 12, 7 and 0 px centre to centre, and at 40 px of a 54 px picture his
/// picture already stands inside it. The window then opens on a body he has
/// been pressed against for half a second: a price with no reach in it,
/// which is what he calls damage on touch. THE LAW, THEREFORE: the price of
/// a row-armed animal asks that its gesture had something to REACH —
/// `Creature::picture_holds_him`, asked on the tick the gesture opens, since
/// no later tick can tell the two meetings apart, and `answer_their_blows`
/// refuses that gesture its price. The animal is not stopped: it turns, it
/// plays the rows its record wrote, and its call is asked — the rows stay
/// the warning the owner asked to read, only the same meeting is not paid
/// twice. THE BOUNDARY IS THE HOLD, NOT THE LEVEL: the question only exists
/// where that body already answers the meeting, which is the medium census —
/// `Lion::in_his_water`, `lion::load_swim_medium`, measured over every
/// staged bundle for ENA.03 alone, and asked here both ways. THE GROUND
/// READING IS KEPT AND PINNED SIDE BY SIDE: ZARIA.01's vulture, measured
/// the same day, opened its `A_ATAK` with the lion 20 px away and put its
/// blow on him at 0.85 s of its 1.20 s state (window 0.50..1.00) — on the
/// ground, a body he stands in is a body and a blow together, exactly as
/// "(like in zaria level)" reads. THE TOUCH-BITERS ARE NOT THIS LAW'S: the
/// `RYBKA` fields price the meeting of the two bodies by his own word, in
/// his water like anywhere.
#[test]
fn a_blow_in_his_water_has_to_reach_him_and_a_body_he_stands_in_does_not_bite_him() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    // The first chain's second step, at the placement the accepted lanes
    // thread — the red puffer whose 54×31 picture the owner had measured
    // out of the shipped bundle.
    let block = || placed_swimmer_at(manifest, "RBLOK", (1620, 180), Tunables::default());
    // (1) IN HIS WATER, STAND IN ITS PICTURE: the rows run and price
    // nothing. The animal is asked every tick it is in its window, with the
    // meeting re-stood each tick because the hold gives way a fifth of the
    // penetration — so a price here could only come from the law, not from
    // a missed overlap.
    let mut creatures = vec![block()];
    let stood_at = (creatures[0].centre, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, stood_at);
    lion.centre = stood_at.0;
    lion.foot_line = stood_at.1;
    let his_body = lion_body(&level, &lion, None).expect("the gait's own cell is the body the world asks");
    assert!(
        boxes_hit(creatures[0].blow_box(), his_body),
        "he stands inside the picture that block's blow is asked in — the meeting the hold already answers"
    );
    let energy = lion.energy();
    let (mut opened, mut in_its_window, mut met_him) = (false, false, false);
    for _ in 0..300 {
        lion.centre = stood_at.0;
        lion.foot_line = stood_at.1;
        creatures[0].step(PHYS_DT, &terrain, stood_at, LionStance::Standing, world_height);
        opened |= creatures[0].attacking;
        if creatures[0].striking() {
            in_its_window = true;
            assert!(!creatures[0].blow_reached_him(), "its gesture opened on a body already in its picture");
            met_him |= boxes_hit(creatures[0].blow_box(), lion_body(&level, &lion, None).expect("his body stands"));
            asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
        }
    }
    assert!(
        opened && in_its_window && met_him,
        "the block wakes what stands in its reach, runs its rows, and its picture holds him through its window: opened={opened} window={in_its_window} met={met_him}"
    );
    assert_eq!(lion.energy(), energy, "and it prices him nothing: the body is what meets him there");
}

/// THE OTHER HALF OF THE SAME LAW, ASKED SIDE BY SIDE: a gesture that had
/// something to REACH still prices him, in the same window and the same
/// picture, and the refusal is asked only of a lion in his water — a level
/// that never puts its lion there is never refused a price. The law and its
/// measurements are on
/// `a_blow_in_his_water_has_to_reach_him_and_a_body_he_stands_in_does_not_bite_him`.
#[test]
fn a_blow_that_had_to_reach_the_lion_prices_him_and_a_lion_out_of_his_water_is_never_refused() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let block = || placed_swimmer_at(manifest, "RBLOK", (1620, 180), Tunables::default());
    // (2) THE SAME ANIMAL AT THE DISTANCE ITS OWN REACH WAKES IT AT, its
    // body's points outside the picture: that gesture has something to
    // reach, and it pays inside its own window — the reading
    // `ena-03-wall` records, where the puffer at (1 620,210) takes 30 from
    // a lion it opened its rows on at 59 px.
    let mut creatures = vec![block()];
    let reached_from = (creatures[0].centre + 45.0, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, reached_from);
    assert!(
        creatures[0].attack_box().0 <= reached_from.0 && reached_from.0 <= creatures[0].attack_box().2,
        "45 px is inside the reach its records write, which is what wakes it"
    );
    assert!(!creatures[0].picture_holds_him(reached_from), "…and outside the picture its blow is asked in");
    let energy = lion.energy();
    let mut paid = false;
    for _ in 0..300 {
        lion.centre = reached_from.0;
        lion.foot_line = reached_from.1;
        creatures[0].step(PHYS_DT, &terrain, reached_from, LionStance::Standing, world_height);
        if creatures[0].striking() {
            asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
            paid = lion.energy() < energy;
        }
    }
    assert!(paid, "a blow that had to reach him prices him, asked in its window and in its picture");
    assert_eq!(energy - lion.energy(), 30.0, "at the price the level leaves that family unpriced, which is 30");
    // (3) THE GROUND HALF OF THE MEETING IS NOT THIS RULE'S, and it is not
    // asked here: it is asked by the other three bundles' own anchors, which
    // this sitting must not move a line (`./scripts/accept.sh check
    // zaria-01`, `… zaria-02`, `… ran-01`). What is pinned here is the
    // scope's own edge: the refusal is asked of the gait, and a lion with no
    // gait on him is never refused — measured at ZARIA.01's vulture at the
    // controls, which opened its `A_ATAK` with the lion 20 px away, put its
    // blow on him at 0.85 s of its 1.20 s state (window 0.50..1.00), and is
    // what `opening-cat` records him paying.
    let zaria = records_only("zaria-01");
    let (sep_index, sep) = zaria
        .manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "SEP")
        .expect("ZARIA.01 places its vultures");
    let zterrain =
        Terrain::from_polylines(&zaria.manifest.ground.polylines, zaria.manifest.level.world_size.height as f32);
    let vulture = placed_at(&zaria.manifest, sep_index, sep, Tunables::default());
    let mut creatures = [vulture];
    let stood_at = (creatures[0].centre + 20.0, creatures[0].foot_line);
    assert!(
        creatures[0].picture_holds_him(stood_at),
        "at 20 px the vulture already holds him — the flag is no level's"
    );
    let mut paid = false;
    for _ in 0..300 {
        creatures[0].step(
            PHYS_DT,
            &zterrain,
            stood_at,
            LionStance::Standing,
            zaria.manifest.level.world_size.height as f32,
        );
        // The refusal lives in `answer_their_blows` and asks
        // `lion.in_his_water()` there; an animal stepped against a lion this
        // fixture never puts in a lion at all is never refused anything.
        paid |= creatures[0].striking() && creatures[0].blow_reached_him();
    }
    assert!(!paid, "…and no gesture of that vulture ever opens as a reach: it is the meeting the anchor pays");
}

/// THE TOUCH-BITERS ARE NOT THIS LAW'S: the green fish the owner named
/// prices the meeting of the two bodies in his water, picture and all —
/// his words of 2026-12-14 keep it that way ("*all rybka_000x models
/// giving demage on touch, should works similar like oysters*"), and the
/// `PERLOPL` school is priced the same way by
/// `the_clam_school_prices_the_meeting_of_its_model_with_his`.
#[test]
fn the_schools_that_price_the_meeting_of_two_bodies_still_price_it_in_his_water() {
    let level = records_only("ena-03");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let fish = placed_swimmer(manifest, "RYBKA", Tunables::default());
    let mut creatures = vec![fish];
    let stood_at = (creatures[0].centre, creatures[0].foot_line);
    let mut lion = stood_in_his_water(&level, stood_at);
    let energy = lion.energy();
    for _ in 0..120 {
        lion.centre = stood_at.0;
        lion.foot_line = stood_at.1;
        creatures[0].step(PHYS_DT, &terrain, stood_at, LionStance::Standing, world_height);
        asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
    }
    assert!(
        creatures[0].bites_on_contact() && lion.energy() < energy,
        "the school still pays on the body, one price per touch: {} of {}",
        lion.energy(),
        energy
    );
}
/// THE FAMILY THE RECORDS LEAVE UNPRICED COSTS WHAT THE LEVEL PRICES.
/// `damage=` is what a blow costs, and ENA.03 writes one for every hazard
/// it put in the water — the `KOLC` fields, the crab, the shark, the
/// sawfish, all at 30 — and none for any of its 44 `RBLOK` (re-read over
/// the shipped bundle the day this law landed: 44 placements, 0 prices).
/// Read out and asked, the owner chose the level's own number — "Price
/// them at 30" (2026-12-13). It stands at the family as
/// `creatures::UNPRICED_HAZARD_PRICE`, not in `config/levels.ron`: a per-level
/// section may never reach what that level's own `manifest.ron` states,
/// and this number is not one level's, it is what the family is. It is
/// still paid at the level's price scale (`Tunables::price_of`), so a
/// level that asks another scale pays its own. Pinned against the level's
/// own price so the two cannot drift: the block costs the lion exactly
/// what the field beside it costs him, and nothing else about the family
/// raises or lowers a price. This family holds nothing — that half was
/// taken back the same day and is pinned by
/// `nothing_stands_a_body_but_the_word_its_own_state_writes` above; what
/// his "and they hurt" still owns is this price, and the box below.
#[test]
fn the_family_the_records_leave_unpriced_costs_what_the_level_prices() {
    let manifest = ena();
    let (_, block) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "RBLOK")
        .expect("ENA.03 places its blocks");
    assert!(creatures::is_a_lane_block(block), "the family the records leave unpriced, named by what it is placed as");
    let atak =
        block.anims.iter().find(|anim| anim.state == "A_ATAK").expect("and its record writes its own bite state");
    assert!(!atak.atc.is_empty(), "armed by its own `ATC_ON`…`ATC_OFF` rows, as authored");
    assert_eq!(
        solid_word(atak.solid.as_deref()),
        None,
        "…a bite the record asks and no word stands down: the word holds bodies, the name prices none of them"
    );
    let prices: Vec<(Option<i32>, &str)> = manifest
        .objects
        .iter()
        .filter(|object| ["RBLOK", "KOLC", "REKIN", "RYBKA", "KRAB"].contains(&object.kind.as_str()))
        .map(|object| (object.damage, object.kind.as_str()))
        .collect();
    for (price, kind) in &prices {
        if *kind == "RBLOK" {
            assert!(price.is_none(), "the block's record carries no price anywhere");
        } else {
            assert_eq!(*price, Some(30), "and the {kind} beside it carries the level's own 30");
        }
    }

    // The engine's answer at the family, asked the way the load asks it
    // and paid the way the meet pays it — at this level's OWN scale, not
    // a test's.
    let scale = Tunables::the_level_asks("ena-03");
    let (mut unpriced, priced) = (placed_swimmer(&manifest, "RBLOK", scale), placed_swimmer(&manifest, "KOLC", scale));
    assert_eq!(
        unpriced.attack_damage(),
        priced.attack_damage(),
        "the block costs the lion exactly what the field beside it costs him"
    );
    assert_eq!(
        unpriced.attack_damage(),
        30.0,
        "…which at this level's scale of 1.0 is the authored 30, neither scaled nor rounded"
    );
    let mut lion = Lion::new(unpriced.centre + 20.0, unpriced.foot_line, scale);
    let (paid, price) = (lion.energy(), unpriced.attack_damage());
    assert!(answer_blow(&mut unpriced, &mut lion, price, 8), "the blow lands on a lion who has taken nothing just now");
    assert_eq!(lion.energy(), paid - 30.0, "and what it takes is the price, once");
}
/// EVERY BLOW IS ASKED IN THE PICTURE IT STANDS IN. The owner asked the
/// same question twice at one window. First the feeling: "lion is hurt to
/// much, its one hit and im not even touch it" — the meet was asking in
/// `attack_box`, the body reached out by `ATTACK_BOX` (40 px of side, 10
/// of line), a box whose whole point is that a striking animal REACHES
/// past itself, and therefore a box that prices the lanes this level
/// authors between its pictures. Then the boxes themselves, measured off
/// the shipped bundle and read out to him: every body's physics box is its
/// art's ink cell LESS `from_placed`'s 16 px of side and 4 px of line — a
/// 38×27 ask over the red puffer's 54×31 fish, 38×26 over the urchin
/// field's 54×30, 30×50 over the crab's 46×54 — so "I am touching it and
/// nothing happened" and "nothing touched me and I paid" are both true, in
/// the fringe of the picture. Asked which box is right: "Exactly the
/// picture it draws… Every animal's blow". So the ask is the ink cell
/// stood on the body point — the same rectangle `present::actor_sprite`
/// paints, which is why its size is read here off the baked frame instead
/// of being typed. THE REACH IS KEPT WHERE IT IS USED: `[A_ATAK]` draws
/// this puffer inflating past the fish it rests in, and waking and aiming
/// still ask the class reach (`reach_covers`, `notice_range_covers`) — the
/// animal inflates as he comes, exactly as its `atc=(3,18)` rows write.
/// Only the asking moves, on the playability invariant, cited at the
/// record this engine's box came from (the reference recompile's 0x61b6e).
/// The law is docs/gameplay-mechanics.md §Walls and SOLID; the lane the
/// measurement protects is proved by the accepted threading route, which
/// pays nothing at those chains.
#[test]
fn every_blow_is_asked_in_the_picture_it_stands_in() {
    let manifest = ena();
    let scale = Tunables::the_level_asks("ena-03");
    // Three families of this one level: the puffer the owner was pointing
    // at, the field beside it, and the shark of its west band — so "every
    // animal" is said by the test and not by the comment.
    let bodies = [
        placed_swimmer_at(&manifest, "RBLOK", (1600, 80), scale),
        placed_swimmer(&manifest, "KOLC", scale),
        placed_swimmer(&manifest, "REKIN", scale),
    ];
    for creature in &bodies {
        let placed = &manifest.objects[creature.src_index];
        // What its standing state paints, read off the baked sheet.
        let anim = &placed.anims[creatures::run_anim_index(placed)];
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).expect("its sheet is baked");
        let art = &sheet.frames[creatures::rest_frame(placed)];
        let ask = creature.blow_box();
        assert_eq!(
            creature.picture_box(),
            ask,
            "the {} is asked in its picture, like every body of this level",
            placed.kind
        );
        assert_eq!(
            (ask.2 - ask.0, ask.3 - ask.1),
            (art.width as f32, art.height as f32),
            "and that box IS the art its frame paints — {}×{}, not a cell built from it",
            art.width,
            art.height
        );
        // The offset the owner saw, pinned so it cannot come back: the
        // physics body is that same cell inset, its bottom line shared.
        let body = creature.body_box();
        assert_eq!(
            (body.0 - ask.0, ask.1 - body.1, ask.2 - body.2, body.3 - ask.3),
            (8.0, -4.0, 8.0, 0.0),
            "the body box sits 8 px inside each side and 4 px under the art's top, which is why a touch of the fringe answered nothing"
        );
        // And the reach is untouched, because it answers a different ask.
        let reach = creature.attack_box();
        assert!(
            reach.0 < ask.0 && reach.2 > ask.2,
            "the {} still wakes and aims past its own picture, as its records write",
            placed.kind
        );
    }
    // The meet, both ways, for the two of them the level's lane runs
    // between: inside the picture is met; 20 px past its edge, in the gap
    // the level drew, is not. One answer for every body, no family
    // exception.
    for creature in &bodies[..2] {
        let art = creature.picture_box();
        let inside = (art.2 - 6.0, art.1 + 2.0, art.2 - 2.0, art.3 - 2.0);
        let in_the_lane = (art.2 + 20.0, art.1 + 2.0, art.2 + 26.0, art.3 - 2.0);
        assert!(boxes_hit(creature.blow_box(), inside), "a body inside the picture is in it, {}", creature.src_index);
        assert!(!boxes_hit(creature.blow_box(), in_the_lane), "…and 20 px past the art, in the lane, nobody is");
    }
}

/// THE GREEN FISH HE NAMED HURTS, AND HOLDS NOTHING. His rule of
/// 2026-12-13 — "nothing is solid except that elements that i mentioned,
/// i will tell what should be solid step by step" — came pointed at one
/// element of this level in the window: the green fish, whose sheet is
/// `rybka_3001` (placed three times, at (400,190), (1 040,200) and
/// (1 050,400), read at the bundle). Asked what "solid" means for it,
/// his answer was **"Hurts, doesn't hold"** (2026-12-13) — which is what
/// the two laws above already answer, and this pin is that element named
/// inside them so the answer cannot drift. The HURTS half is the
/// placement's OWN number, not the code's: `damage=30` on every one of
/// the 16 `RYBKA` (the `UNPRICED_HAZARD_PRICE` of 30 is for families the
/// records leave unpriced, and this is not one), asked in the picture the
/// fish stands in. The HOLDS-NOTHING half is the record's silence taken
/// at its plainest: `A_RUN` and `A_ESCAPE` only, no `ATC_ON`…`ATC_OFF`
/// rows and no bite gesture anywhere — the shape `creatures::bites_on_
/// contact` names, the animal whose body IS its blow — so it is no body
/// at all and the meeting moves the lion not one pixel. Measured at the
/// bundle the day the answer was given: `--spawn 1010,150 --script
/// d1.0,w1.0` pays `the rybka hits the lion for 30 at (1040,165):
/// energy 70` and goes on west — the next thing it meets is another
/// animal 300 px away, not the fish. The boxes and the arithmetic are
/// pinned here; the window's feel of that meeting stays human.
#[test]
fn the_green_fish_the_owner_named_hurts_and_holds_nothing() {
    let manifest = ena();
    let scale = Tunables::the_level_asks("ena-03");
    let (index, placed) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "RYBKA" && (object.pos.left, object.pos.top) == (1040, 200))
        .expect("ENA.03 places its green fish there");
    assert_eq!(placed.anims[creatures::run_anim_index(placed)].sheet, "rybka_3001", "the sheet his window named");
    assert_eq!(placed.damage, Some(30), "the record prices this fish itself, all 16 of them");
    let mut creature = placed_at(&manifest, index, placed, scale);
    assert_eq!(
        creature.attack_damage(),
        30.0,
        "at this level's own scale that is what the blow costs, neither scaled nor rounded"
    );

    // The ask is the picture, like every body of this level.
    let sheet = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == placed.anims[creatures::run_anim_index(placed)].sheet)
        .expect("its sheet is baked");
    let art = &sheet.frames[creatures::rest_frame(placed)];
    let ask = creature.blow_box();
    assert_eq!(creature.picture_box(), ask, "the green fish is asked in its picture, like every body");
    assert_eq!(
        (ask.2 - ask.0, ask.3 - ask.1),
        (art.width as f32, art.height as f32),
        "and that box IS the frame it paints — {}×{}",
        art.width,
        art.height
    );
    let inside = (ask.2 - 6.0, ask.1 + 2.0, ask.2 - 2.0, ask.3 - 2.0);
    let in_the_lane = (ask.2 + 20.0, ask.1 + 2.0, ask.2 + 26.0, ask.3 - 2.0);
    assert!(boxes_hit(ask, inside), "a body inside the picture is met");
    assert!(!boxes_hit(ask, in_the_lane), "and 20 px past the art, in the lane the level drew, nobody is");

    // HURTS: the meet, paid once, at the record's number.
    let mut lion = Lion::new(creature.centre + 20.0, creature.foot_line, scale);
    let (paid, price) = (lion.energy(), creature.attack_damage());
    assert!(answer_blow(&mut creature, &mut lion, price, 8), "the fish the lion swims into asks its blow");
    assert_eq!(lion.energy(), paid - 30.0, "and what it takes is the authored 30, once");

    // DOESN'T HOLD, at the record's own degree: its states are `A_RUN`
    // and `A_ESCAPE` with no `ATC_ON`…`ATC_OFF` rows and no bite
    // gesture anywhere — the shape `creatures::bites_on_contact` names,
    // the animal whose body IS its blow — and its states write no
    // `SOLID`-family word, so the meeting asks no push in either
    // direction. Since the law of 2026-12-13 the unworded `RBLOK` block
    // and `KOLC` field of `nothing_stands_a_body_but_the_word_its_own_
    // state_writes` answer this same nothing; what still gives way a
    // FIFTH of the penetration is an animal whose state wrote
    // `SEMI_SOLID`, which is the owner's "doesn't hold" one degree up.
    assert_eq!(
        solid_word(placed.anims[creature.active_anim()].solid.as_deref()),
        None,
        "the green fish writes no `SOLID`-family word in the state it is met in"
    );
    assert!(creature.bites_on_contact(), "…and no bite gesture to spend its price in: its body IS the blow");
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    let body = creature.body_box();
    let mut pressing = Lion::new(body.0 + 4.0, body.3, scale);
    pressing.speed_across = 90.0; // the lion's own swim cap, pressed into it
    push_lion_off_bodies(
        &mut pressing,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    assert_eq!(
        pressing.centre,
        body.0 + 4.0,
        "the fish moves him not one pixel, where the block of the same law moves him a fifth"
    );
    assert_eq!(
        pressing.speed_across, 90.0,
        "…and the speed pressing into it is untouched: he swims on through the fish that just cost him 30"
    );
}

/// THE CLAM SCHOOL PRICES THE MEETING OF ITS MODEL WITH HIS, AND NOTHING
/// ELSE (the owner, 2026-12-14, at the four phases this family had just
/// been walked through: "lion not getting demage on touch (phicical
/// contact between lion and enemy model), touching should be only way to
/// get demage from that enemy"). Two halves, both read at the shipped
/// bundle. What the school costs is THIS ENGINE'S number — `GIVE_UP_-
/// SCHOOL_PRICE`, 10, which `is_a_giving_up_school` states with the record
/// it overrides (`damage=60` on all thirteen) and the level geometry that
/// made that 60 a wall rather than a cost — asked where its model meets
/// his: `body_box`, the ink cell less the 16 px of side and 4 px of line
/// this engine keeps off every model, the one ask the green fish above is
/// met at — with the fish law that re-arms the blow only when the touch
/// ends and the lion's own grace keeping one press to one hit. And the
/// reach its `[A_ATAK]` rows name asks nothing: the picture box sits 8 px
/// wider on every side than the model, and a lion held in that lane is
/// asked nothing at all. `is_a_giving_up_school` carries the record those
/// rows are, the order that overrode them, and the census that reaches
/// (`PERLOPL` is placed in ENA.03 alone); the half about the give-up — no
/// blow and no flicker out of a reel — is pinned at
/// `creatures::tests::the_clam_school_answers_the_four_phases_
/// its_own_record_writes`.
#[test]
fn the_clam_school_prices_the_meeting_of_its_model_with_his() {
    let manifest = ena();
    let scale = Tunables::the_level_asks("ena-03");
    let record = manifest.objects.iter().find(|object| object.kind == "PERLOPL").expect("the level places it");
    let mut clam = placed_swimmer(&manifest, "PERLOPL", scale);
    assert_eq!(record.damage, Some(60), "the record prices the school at 60 — cited, and overridden");
    assert_eq!(
        clam.attack_damage(),
        creatures::GIVE_UP_SCHOOL_PRICE as f32,
        "what it asks is the engine's number, stated at the family with the geometry that made 60 a wall"
    );
    assert!(clam.bites_on_contact(), "the meeting of the two models is what asks it");

    // The lane between the two boxes: inside the picture its rows reach,
    // outside the model. A row-armed animal is asked in the first; this
    // family is asked in the second, because its rows arm no reach
    // (`Creature::striking` says so, cited there).
    let (body, picture) = (clam.body_box(), clam.picture_box());
    assert!(picture.0 < body.0 && body.2 < picture.2, "…and the two boxes are not the same box");
    let in_the_lane = (body.2 + 0.5, body.1 + 1.0, body.2 + 2.5, body.3 - 1.0);
    assert!(boxes_hit(picture, in_the_lane), "the lane IS inside the picture its `[A_ATAK]` reaches in");
    assert!(!boxes_hit(body, in_the_lane), "…and outside its model, where nothing is asked");

    // The meeting, paid once, and paid WITHOUT a throw: the health and the
    // window are his, the body he is in is his own (the owner, 2026-12-14,
    // at the school's ladder across the level's only opening — the touch is
    // the only way it reaches him, and it is not a blow).
    let mut lion = Lion::new(clam.centre, clam.foot_line, scale);
    lion.speed_across = 40.0;
    lion.speed_down = -12.0;
    let (energy, price) = (lion.energy(), clam.attack_damage());
    assert!(answer_blow(&mut clam, &mut lion, price, 8), "a body pressed into the school asks its blow");
    assert_eq!(
        lion.energy(),
        energy - creatures::GIVE_UP_SCHOOL_PRICE as f32,
        "and what it takes is the engine's number, once — the record's 60 cited above, the geometry that made it a wall stated at the family"
    );
    assert_eq!(
        (lion.speed_across, lion.speed_down),
        (40.0, -12.0),
        "…and nothing moves him: no impulse, no throw-back — the line he was swimming stays his"
    );
    assert!(lion.in_hit_window(), "the window is armed like any other price, so one press asks one hit");
    assert!(clam.lion_bitten(), "one touch puts one hit");
    clam.open_touch_window();
    assert!(!clam.lion_bitten(), "and the blow is armed again only when the touch ends — the fish law, one rule");

    // And while it gives up it asks nothing at all: the level's bite
    // loop gates on `may_bite_now`, and a body in its reel is not Alive.
    assert!(clam.hit_by_lion(1, LION_CONTACT_DAMAGE, LionBlow::Thrown), "a bolt wounds it");
    assert_eq!(clam.phase(), Phase::Hit, "and the wound's only way out is the give-up its record keys");
    assert!(!clam.may_bite_now(), "…and a lion pressed on a giving-up clam is asked nothing");
    assert!(!clam.blinking(), "…while nothing flickers over the flag it holds out");
}
/// A blow his grace takes is spent on the grace. Asked on the
/// level's bird mid-strike, with his window armed by another blow:
/// the bite reaches a body that is not there to take it, takes
/// nothing, and the gesture is gone with it — the same attack has no
/// second bite when the window closes ("hitling lion during
/// blinking(iframe) still invoke animation of getting hit and lion
/// is pushable", the user, 2026-12-02).
#[test]
fn a_blow_his_grace_takes_is_spent_and_does_not_come_back() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, bird) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "SEP").expect("ZARIA.01 places a bird");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut creature = Creature::from_placed(
        object_index,
        bird,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the bird is placed");
    let mut lion = Lion::new(creature.centre + 30.0, creature.foot_line, Tunables::default());
    for _ in 0..300 {
        creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
        if creature.striking() {
            break;
        }
    }
    assert!(creature.attacking && creature.striking(), "the bird is mid-strike, its blow out");
    assert!(!creature.lion_bitten(), "and its gesture has not been spent yet");

    // His window is running — another blow armed it, which is not
    // this loop's business.
    assert!(lion.hit_from(lion.centre - 40.0, 1.0, 40), "some other blow took its energy and armed the grace");
    let energy = lion.energy();
    assert!(lion.in_hit_window(), "and the grace is what the blink shows");
    assert!(!answer_blow(&mut creature, &mut lion, 10.0, 8), "the bite reaches a body that is not there to take it");
    assert_eq!(lion.energy(), energy, "and takes nothing");
    assert!(creature.striking(), "the bird's own strike window is still open");
    assert!(creature.lion_bitten(), "and the gesture is spent WITH the grace, not kept for later");

    // Out of the window the same attack still cannot reach him: what
    // keeps him clear is the spent gesture, which is exactly the
    // gate `step_fight` reads before it asks for the blow.
    let mut steps = 0;
    while lion.in_hit_window() {
        lion.step(&crate::lion::StepInput::default(), &terrain, 2240.0);
        steps += 1;
        assert!(steps < 200, "the grace ends");
    }
    assert!(creature.lion_bitten(), "and out of it, the attack he already answered is still answered");

    // A NEW attack is a new gesture, and it reaches him again.
    for _ in 0..600 {
        creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
        if !creature.lion_bitten() && creature.striking() {
            break;
        }
    }
    assert!(!creature.lion_bitten(), "its next attack asks again, as the window law has always meant");
    assert!(answer_blow(&mut creature, &mut lion, 10.0, 8), "and this one lands");
    assert_eq!(lion.energy(), energy - 10.0, "for the first time from this bird");
}
/// THE BIRD THE OWNER CALLED PERMEABLE IS PERMEABLE (**ENGINE LAW** of
/// 2026-12-13, which is his own word of 2026-12-02 read back to him:
/// "SEP and SEP2 models are permeable" — and, asked what his list of that
/// later day means for an animal's body, "hurts, doesn't hold"). ZARIA.01's
/// `SEP` writes no SOLID-family word in any state, so the meeting asks
/// nothing: its body moves him not one pixel and 120 steps of walking walk
/// THROUGH the bird. What the bird keeps is its blow, asked in the picture
/// it stands in (`every_blow_is_asked_in_the_picture_it_stands_in`) — this
/// test asks the holding half and nothing else. CITED, NOT DROPPED: the
/// reading this test carried until this law — the lion walks UP to the
/// bird, never through it — was 2026-12-02's default of a giving-way
/// body whatever its record wrote, so that a lion could not walk through a
/// bird that was pecking at him. That default is retired at
/// `combat::push_lion_off_bodies`; what it measured — the walk stopping at
/// the bird — is kept here as the thing taken back.
#[test]
fn a_lion_walks_through_the_bird_the_owner_called_permeable() {
    let manifest = zaria();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, bird) =
        manifest.objects.iter().enumerate().find(|(_, object)| object.kind == "SEP").expect("ZARIA.01 places a bird");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut creature = Creature::from_placed(
        object_index,
        bird,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the bird is placed");
    for _ in 0..120 {
        creature.step(
            PHYS_DT,
            &terrain,
            (creature.centre + 30.0, creature.foot_line),
            LionStance::Standing,
            world_height,
        );
    }
    assert_eq!(creature.phase(), Phase::Alive, "it stands there, alive");
    // The record's own answer first, so what runs below is known to
    // be the engine's: no word, and `solid_word` has nothing to say.
    let authored = bird.anims.get(creature.active_anim()).and_then(|anim| solid_word(anim.solid.as_deref()));
    assert_eq!(authored, None, "the state it shows writes no SOLID-family word at all");

    // Stand him inside that body, exactly as the rhino case does.
    let body = creature.body_box();
    let edge = body.2;
    let (across, line) = (body.2 - 4.0, body.3);
    let his_box = |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
    let mut lion = Lion::new(across, line, Tunables::default());
    push_lion_off_bodies(
        &mut lion,
        std::slice::from_mut(&mut creature),
        &manifest.objects,
        THE_WHOLE_PICTURE,
        &his_box,
    );
    let moved = lion.centre - across;
    assert_eq!(
        moved, 0.0,
        "the bird's body answers the meeting with nothing at all: {} is exactly where he was put \
         — its record writes no word, and no word is no body",
        lion.centre,
    );

    // And a walk into it is a walk THROUGH it: the same 120 steps that
    // stopped at the bird under the retired default now carry him clean
    // past it. Asked on a flat floor at the bird's foot line, because
    // what is under test is the meeting, not the level's terrace.
    let floor = creature.foot_line as i32;
    let flat = Terrain::from_polylines(
        &[vec![PointI32 { left: 0, top: floor }, PointI32 { left: 2240, top: floor }]],
        world_height,
    );
    let still = crate::lion::StepInput::default();
    let mut walking = Lion::new(edge + 8.0, floor as f32 - 2.0, Tunables::default());
    for _ in 0..8 {
        walking.step(&still, &flat, 2240.0);
    }
    assert!((walking.foot_line - floor as f32).abs() < 2.0, "he is standing on the floor at {floor}");
    let walking_left = crate::lion::StepInput { dir: -1, push: -1, ..Default::default() };
    for _ in 0..120 {
        walking.step(&walking_left, &flat, 2240.0);
        push_lion_off_bodies(
            &mut walking,
            std::slice::from_mut(&mut creature),
            &manifest.objects,
            THE_WHOLE_PICTURE,
            &his_box,
        );
    }
    assert!(
        walking.centre < body.0,
        "120 steps of walking at a bird walk through it and out past its far side: he came to \
         {}, west of the body's whole box at ({:.0}) — no face stands there, because no word does",
        walking.centre,
        body.0,
    );
}
/// The bundle, held for a physics question with no picture in it:
/// the manifest and empty texture maps. The ending pass reads the
/// records — `world_size` and nothing else — so the test can ask it
/// with no renderer and no window.
fn records_only(slug: &str) -> LevelAssets {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug);
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: Default::default(),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures: Default::default(),
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        // The painted first layer needs the bundle's own PNG, which a
        // records-only level does not read: its faces and its walkway are
        // empty here, and the tests that need them read the real bundle.
        painted_ground: Default::default(),
    }
}

/// THE LEVEL'S OWN LIGHTNING FLASHES, AND THE FLASH ASKS ITS THUNDER (the
/// user, 2026-12-10: "clouds should be animated and should appears lightings,
/// also check that all level sounds are used"). Asked of the shipped bundle:
/// RAN.01 places 52 `PIOR_RAN` at y=0 along its whole width, and every one of
/// them opens its own state chain on a row whose frame the bake found NO ink in
/// — the level drew that column empty. The generic playback loops a placement's
/// FIRST state, so the level's lightning drew nothing, forever, and `[A_RUN1]`,
/// the state that draws the bolt, never ran: its `sample=0` (this level's row 0
/// is `grzmot.wav`, thunder) was never asked. Measured on the day of the word:
/// the whole level asked two samples, `surprise.wav` twice and `korona.wav`
/// once, in the 175 s of its own flight route.
#[test]
#[allow(clippy::too_many_lines)]
fn the_levels_own_lightning_flashes_on_its_own_rows_and_asks_its_thunder() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let placed = crate::level_build::the_levels_lightning(manifest);
    assert_eq!(placed.len(), 52, "every `PIOR_RAN` the level places, and no other placement");
    assert_eq!(
        manifest.objects.iter().filter(|object| object.kind == "PIOR_RAN").count(),
        52,
        "the class is the whole of the level's own lightning, and no other placement of this level is in it"
    );

    // The record, quoted: the chain is two states, `[A_RUN]` one blank row of
    // 100 ms, `[A_RUN1]` the bolt for 100 ms and the blank frame for 300 ms,
    // each handing to the other by `AC_TIME`; and the bolt's state asks row 0
    // of the level's list.
    let object = &manifest.objects[placed[0]];
    assert_eq!(object.pos.top, 0, "hung at the top of the world");
    assert_eq!(object.anims.len(), 2, "the blank and the bolt");
    assert_eq!(object.anims[0].state, "A_RUN");
    assert_eq!(object.anims[0].timeline, vec![(0, 100, false)], "one row, and it is the blank one");
    assert_eq!(object.anims[1].state, "A_RUN1");
    assert_eq!(object.anims[1].timeline, vec![(1, 100, false), (0, 300, false)], "the bolt, then the blank");
    assert_eq!(object.anims[1].sound, Some((0, Vec::new())), "and the bolt asks row 0 of the level's list");
    assert_eq!(
        manifest.sounds.iter().find(|row| row.index == 0).map(|row| row.name.as_str()),
        Some("grzmot.wav"),
        "which is this level's thunder"
    );

    // The clock. One pass of the chain, at the physics step the engine runs
    // every placed state chain on: it is blank, it is the bolt, it is blank
    // again — and the picture follows the same rows, so the flash is what is
    // on screen and no row of the record is skipped.
    let mut flash = crate::level_build::Lightning { object: placed[0], state: 0, row: 0, clock: 0.0, striking: true };
    let mut crossed: Vec<(usize, usize)> = Vec::new();
    let ticks = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as usize;
    let mut run = |seconds: f32, flash: &mut crate::level_build::Lightning| {
        for _ in 0..ticks(seconds) {
            advance_the_placements_chain(
                object,
                &mut flash.state,
                &mut flash.row,
                &mut flash.clock,
                PHYS_DT,
                false,
                |state, row| crossed.push((state, row)),
            );
        }
    };
    assert_eq!(
        flash.shown_picture(object, manifest),
        None,
        "at its opening the level's lightning is NOT on the screen: the row it opens on draws no ink"
    );
    run(0.15, &mut flash);
    assert_eq!((flash.state, flash.row), (1, 0), "100 ms of blank, then the bolt's state");
    assert_eq!(
        flash.shown_picture(object, manifest).map(|(state, frame, _)| (state, frame)),
        Some((1, 1)),
        "and the bolt is drawn"
    );
    run(0.15, &mut flash);
    assert_eq!((flash.state, flash.row), (1, 1), "then the blank row of the same state, for the level's own 300 ms");
    assert_eq!(flash.shown_picture(object, manifest), None, "which is nothing on the screen");
    run(0.25, &mut flash);
    assert_eq!(
        (flash.state, flash.row),
        (0, 0),
        "and the chain comes round again — 500 ms is the record's, not this engine's"
    );
    assert_eq!(crossed, vec![(1, 0), (1, 1), (0, 0)], "the boundaries the chain crossed, in order");

    // The ask: the row the bolt begins on is the row that asks this level's
    // thunder, and a row that asks nothing asks nothing.
    assert_eq!(
        crate::rows::the_sample_this_row_asks(&object.anims[1], 0),
        Some(0),
        "the bolt's first row asks row 0 of the level's list"
    );
    assert_eq!(crate::rows::the_sample_this_row_asks(&object.anims[1], 1), None, "its blank row asks nothing");
    assert_eq!(
        crate::rows::the_sample_this_row_asks(&object.anims[0], 0),
        None,
        "and the blank state of its own chain asks nothing"
    );

    // Asked IN THE PICTURE: the level places 52 of them along 28 800 px with no
    // offset written between them, so every one of them reaches its bolt on the
    // same tick — the level would thunder twice a second end to end. Measured at
    // the shipped level: with the view over its middle the level asks no thunder
    // at all, because no lightning stands in the picture there (the nearest are
    // at x=14 230 and x=15 130, and the view at the arena's own plate spans
    // 14 380…15 020); with the view over x=14 230 it asks it once per cycle.
    let (west, east) = (14_380.0, 15_020.0);
    let in_view: Vec<i32> = placed
        .iter()
        .map(|index| manifest.objects[*index].pos.left)
        .filter(|across| (west..=east).contains(&(*across as f32)))
        .collect();
    assert!(in_view.is_empty(), "the arena's own picture holds no lightning: {in_view:?}");
    let in_view: Vec<i32> = placed
        .iter()
        .map(|index| manifest.objects[*index].pos.left)
        .filter(|across| (13_910.0..=14_550.0).contains(&(*across as f32)))
        .collect();
    assert_eq!(in_view, vec![14_230], "and one stands in the picture west of it");

    // …AND ASKED FOR REAL, through a level's mixer. Out of the picture the word
    // is not asked at all; in the picture the bolt's row asks it — and a
    // hundred crossings of one 1.6 s thunder are still one voice, because a word
    // a placed state asks is about a STATE the level places fifty-two times, not
    // about a thing that happened (`Sound::play_row_word`, and the reason for it
    // is stated there). This runs the placement's chain directly — the storm that
    // decides WHEN a chain may run (`level_build::Storm`) is the next test's
    // subject, and neither law changes what a running chain asks.
    let here = object.pos.left as f32;
    let desk = crate::sound::tests::stage(&["grzmot.wav"]);
    let sounding = || crate::sound::tests::sounding(&desk).len();
    for _ in 0..ticks(3.0) {
        advance_the_placements_chain(
            object,
            &mut flash.state,
            &mut flash.row,
            &mut flash.clock,
            PHYS_DT,
            false,
            |state, row| ask_the_rows_word(&desk, object, (here + 5_000.0, here + 5_640.0), state, row),
        );
    }
    assert_eq!(sounding(), 0, "the chain ran a whole three seconds out of the picture and asked nothing");
    for _ in 0..ticks(3.0) {
        advance_the_placements_chain(
            object,
            &mut flash.state,
            &mut flash.row,
            &mut flash.clock,
            PHYS_DT,
            false,
            |state, row| ask_the_rows_word(&desk, object, (here - 320.0, here + 320.0), state, row),
        );
    }
    assert_eq!(sounding(), 1, "six bolts' worth of crossings in the picture are one thunder, not six");
    assert_eq!(
        crate::sound::tests::sounding(&desk),
        vec!["grzmot.wav".to_string()],
        "and it is the row this level's record names"
    );
}

/// ONE BOLT AT A TIME, THE NEAREST ONE TO THE LION, AND THE SKY LIT FOR AS
/// LONG AS THE RECORD'S OWN FLASH (the user, 2026-12-10, at RAN.01: "lightings
/// appears much to often"; then the numbers, "lighting should appears randomly,
/// between 10-20s"; then the effect, "should be flash effect on whole screen",
/// "brightes of screen should be increase for lighting appears").
///
/// Measured off the shipped records before anything was changed: every one of
/// RAN.01's 52 lightnings hands its own chain back to its opening row by
/// `AC_TIME`, and its rows are 100 ms of blank, 100 ms of bolt and 300 ms of
/// blank. Run as its records read, the level shows a bolt every half-second at
/// every one of the 52 — in phase, end to end of the level, a fresh flash in
/// the picture twice a second.
/// The records do write a hold (`time=100,150` on every `[A_RUN]`), but at the
/// clock these rows run on that is 62…94 ms, which is no hold; the interval this
/// engine keeps is the user's own, and the record it overrides is named in
/// `level_build::Storm`.
#[test]
#[allow(clippy::too_many_lines)]
fn the_storm_asks_for_one_bolt_at_a_time_at_the_nearest_and_lights_the_screen() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let placed = crate::level_build::the_levels_lightning(manifest);
    let west = placed[0];
    let object = &manifest.objects[west];
    let at = |index: usize| manifest.objects[index].pos.left as f32;

    // THE LENGTH OF THE LIGHT IS THE RECORD'S: the states of the chain that
    // draw ink, at the milliseconds their rows write. The blank `[A_RUN]` row
    // counts for nothing; `[A_RUN1]`'s 100 ms of bolt and the 300 ms row that
    // ends it are the flash.
    assert_eq!(
        crate::level_build::Lightning::the_strikes_length_seconds(object, manifest),
        0.4,
        "one bolt is that record's 400 ms, and no more"
    );

    // The picture holds this one and the next east of it; the lion stands
    // nearer the eastern one, so the choice is a question with an answer.
    let east = *placed.iter().skip(1).find(|index| at(**index) > at(west)).expect("the next one east");
    let (view_left, view_right) = (at(west) - 100.0, at(east) + 100.0);
    let lion_at = at(east) - 100.0;
    assert!(
        placed.iter().filter(|index| (view_left..=view_right).contains(&at(**index))).count() >= 2,
        "and the picture the test stands the lion in holds more than one of them"
    );

    let mut lightning: Vec<crate::level_build::Lightning> = placed
        .iter()
        .map(|index| crate::level_build::Lightning { object: *index, state: 0, row: 0, clock: 0.0, striking: false })
        .collect();
    let desk = sound::tests::stage(&["grzmot.wav"]);
    let mut creatures: Vec<Creature> = Vec::new();
    let mut asked = false;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let mut crown_parts = 0;
    let mut crown_won_at = None;
    let mut active = None;
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut object_anims = Vec::new();
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut lightning,
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left,
        view_right,
        painted_walls: &[],
        fight: None,
        active: &mut active,
        balloons: &mut [],
        surprises: &mut [],
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut [],
        inventory: &mut Inventory::default(),
        object_anims: &mut object_anims,
        hidden: &mut Vec::new(),
        left_behind: &mut Vec::new(),
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &desk,
        level: &level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: false,
    };
    let lion = Lion::new(lion_at, 298.0, Tunables::default());
    let ticks = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as usize;

    // NOTHING IS LIT AND NOTHING MOVES BEFORE THE GAP THE RUN DREW HAS RUN.
    // The first step only arms the storm, so the level's opening picture — what
    // the windowless `--shot` measures — is never lit.
    let mut since = 0.0;
    for _ in 0..ticks(10.0) {
        since += PHYS_DT;
        answer_the_lightning(&lion, &mut state);
    }
    assert!(state.lightning.iter().all(|flash| !flash.striking), "no bolt before ten seconds are up");
    assert_eq!(state.storm.how_lit(), 0.0, "and the screen is not lit for nothing");
    assert_eq!(sound::tests::sounding(&desk), Vec::<String>::new(), "and nothing has been asked");

    // THE BOLT, WHEN THE GAP IS UP, IS THE ONE NEAREST THE LION — and it is one
    // of them, not the picture's whole set.
    // The gap is measured from the first step of the run, not from the point
    // this test started looking.
    let mut asked_at = 0.0;
    for _ in 0..ticks(11.0) {
        since += PHYS_DT;
        answer_the_lightning(&lion, &mut state);
        let striking: Vec<&crate::level_build::Lightning> =
            state.lightning.iter().filter(|flash| flash.striking).collect();
        if striking.is_empty() {
            continue;
        }
        asked_at = since;
        assert_eq!(striking.len(), 1, "one bolt at a time, whatever the level places");
        assert_eq!(striking[0].object, east, "and it is the one the lion stands nearest to");
        break;
    }
    assert!((10.0..=20.0).contains(&asked_at), "the gap is the user's: drawn between 10 s and 20 s, was {asked_at}");
    assert_eq!(state.storm.how_lit(), 1.0, "at the strike the whole picture is lit at full");
    assert_eq!(
        state.lightning.iter().filter(|flash| flash.state != 0 || flash.row != 0).count(),
        0,
        "the bolt begins where its record begins — the blank row — and the other 51 have not moved"
    );

    // THE BOLT AND ITS THUNDER ARE THE RECORD'S: blank row, then the bolt's
    // state, which asks this level's row 0 — `grzmot.wav` — once. Only the
    // one placement has a clock: the level's 52 stay exactly where they were.
    for _ in 0..ticks(0.15) {
        answer_the_lightning(&lion, &mut state);
    }
    let striking = state.lightning.iter().find(|flash| flash.striking).expect("the bolt is still up mid-flash");
    assert_eq!((striking.state, striking.row), (1, 0), "the record's own 100 ms of blank, then its bolt");
    assert_eq!(
        state.lightning.iter().filter(|flash| flash.state != 0 || flash.row != 0).count(),
        1,
        "one appearance is one chain"
    );
    assert_eq!(sound::tests::sounding(&desk), vec!["grzmot.wav".to_string()], "one thunder, at the row that names it");

    // THE LIGHT IS OUT BY THE END OF THE RECORD'S FLASH, and the placement
    // stands down when its own chain comes back to the row it opened on.
    for _ in 0..ticks(0.45) {
        answer_the_lightning(&lion, &mut state);
    }
    assert!(state.lightning.iter().all(|flash| !flash.striking), "one appearance, and the record's cycle is spent");
    assert_eq!(state.storm.how_lit(), 0.0, "the screen is back to the level's own brightness");
    assert_eq!(
        state.lightning.iter().filter(|flash| flash.state != 0 || flash.row != 0).count(),
        0,
        "and every one of them stands on the blank row again — what nothing looks like"
    );
}

/// THE STORM IS THE RUNS OWN CHANCE: the same seed draws the same gaps, and the
/// gaps are never outside the numbers. `--seed` is what makes a `--script`
/// measurement a measurement, and a storm that came at the same second every
/// time would be the machine the word refused.
#[test]
fn the_storm_draws_its_gaps_inside_the_numbers_and_the_same_ones_for_a_named_seed() {
    let props = Tunables::default();
    assert_eq!(props.storm_gap_seconds, 10.0, "the user's own floor");
    assert_eq!(props.storm_gap_rand_seconds, 10.0, "…and 10 s of room above it");
    let ticks = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as usize;
    let ask_the_gaps = |seed: Option<u64>| {
        let mut storm = crate::level_build::Storm::new(seed);
        let mut gaps: Vec<f32> = Vec::new();
        let mut since = 0.0;
        for _ in 0..ticks(400.0) {
            since += PHYS_DT;
            if storm.step(PHYS_DT, &props) {
                gaps.push(since);
                since = 0.0;
            }
        }
        gaps
    };
    let first = ask_the_gaps(Some(7));
    assert!(first.len() >= 20, "400 s of sky is 20 bolts at least");
    assert!(first.iter().all(|gap| (10.0..=20.0).contains(gap)), "every gap is between the two numbers: {first:?}");
    assert_ne!(first, ask_the_gaps(Some(11)), "a different seed is a different storm");
    assert_eq!(first, ask_the_gaps(Some(7)), "the same seed is the same storm — a `--seed` run is a measurement");
    let spread: f32 = first.iter().sum::<f32>() / first.len() as f32;
    assert!((12.0..=18.0).contains(&spread), "and drawn, not alternating: the mean of 20 gaps was {spread} s");
}

/// A FLOCK THAT ONLY FLIES IS SILENT, AND A BIRD THAT BITES CALLS — for as long
/// as its blow, and again at its next blow. RAN.01's `GPTAK_RA` writes its call
/// on row 1 of `[A_RUN]` — a 2.45 s cycle of nothing but flight, with no event in
/// it to hear — and gives its `[A_ATAK]` **no word at all**: 14 rows, its blow
/// armed, its `contact` set, silent. Asked along the flight rows that call is a
/// bed the level never asked for; asked at the bite it is the sound of the thing
/// the bird is doing (the user, 2026-12-10: "mayby better sync sounds with
/// animation of attack"). And asked WHOLE it is a 10.75 s chorus answering a 1.14 s
/// blow, which is the loop of the next word ("currently sounds like long loop
/// after first attack and long silence event when apperas new attacks"); so the
/// voice is a WINDOW as long as the record arms its blow, and the per-bird gap is
/// gone for this class — every bite asks, and only `animal_call_voices` answers.
/// The exact second and the once-per-blow are pinned in `creatures`, where the
/// state's own clock is visible; this is the seam pin — the record's row comes
/// round and the mix stays empty, and the first sound of the level's bird call is
/// at the bird's own blow, with its own attack art on screen and cut to the length
/// of that blow. The cap and the next bite are the test under it. The law and
/// its measurement: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS
/// OWN VOICE.
// A route through the level's own record — its flight rows, its bite, and three
// birds of the one placement; the same kind of test carries the same allowance
// in this file (`a_cloud_the_balloon_meets_is_paint_and_takes_nothing`).
#[allow(clippy::too_many_lines)]
#[test]
fn a_flock_that_only_flies_is_silent_and_a_bird_that_bites_calls() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, member) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "GPTAK_RA")
        .expect("RAN.01 generates birds");
    let run = member.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
    let atk = member.anims.iter().position(|anim| anim.state == "A_ATAK").expect("and they bite");
    assert_eq!(
        member.anims[run].sound.as_ref().map(|(sample, rows)| (*sample, rows.clone())),
        Some((1, vec![1])),
        "the record: row 1 of `[A_RUN]` asks row 1 of the level's list, `ptactwo.wav`"
    );
    assert_eq!(member.anims[atk].sound, None, "…and its own attack writes no word of its own");
    let sheet =
        manifest.sheets.iter().find(|s| s.name == member.anims[run].sheet).expect("their flight sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(member)];
    let object = &manifest.objects[object_index];
    let mut creatures = vec![
        Creature::from_placed(
            object_index,
            member,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            member.bounds,
            None,
        )
        .expect("the generator's bird is an actor"),
    ];
    let where_it_stands = creatures[0].centre;
    let its_foot = creatures[0].foot_line;
    let (view_left, view_right) = (where_it_stands - 320.0, where_it_stands + 320.0);

    // The stage carries the level's own positions: row 0 is its thunder and
    // row 1 its birds, and the record addresses them by those numbers.
    let desk = sound::tests::stage(&["grzmot.wav", "ptactwo.wav"]);
    let mut asked = false;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let mut crown_parts = 0;
    let mut crown_won_at = None;
    let mut active = None;
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut object_anims = Vec::new();
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left,
        view_right,
        painted_walls: &[],
        fight: None,
        active: &mut active,
        balloons: &mut [],
        surprises: &mut [],
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut [],
        inventory: &mut Inventory::default(),
        object_anims: &mut object_anims,
        hidden: &mut Vec::new(),
        left_behind: &mut Vec::new(),
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &desk,
        level: &level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: false,
    };
    let ticks = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as usize;
    let sounding = || sound::tests::sounding(&desk).len();
    let run_one_tick = |state: &mut FightState, lion: (f32, f32)| {
        for bird in state.creatures.iter_mut() {
            bird.advance_playback(object, PHYS_DT);
            bird.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        }
        answer_the_animals_rows(state);
    };

    // TEN SECONDS OF SKY, NO LION IN REACH. The record's flight cycle is 2.45 s
    // long, so these are four cycles of the row its call is written on — the
    // very asks that used to start the loop. The pin first proves that row really
    // was the picture here, then asks for a sound: nothing may sound, because the
    // bird is only flying.
    let call_row_frame = member.anims[run].timeline[1].0;
    let one_row_of_it = (f64::from(member.anims[run].timeline[1].1) / 1000.0 / f64::from(PHYS_DT)).ceil() as usize;
    let mut passes_of_the_call_row = 0;
    let lion = (where_it_stands - 3000.0, its_foot);
    for _ in 0..ticks(10.0) {
        if state.creatures[0].current_frame(object).1 == call_row_frame {
            passes_of_the_call_row += 1;
        }
        run_one_tick(&mut state, lion);
    }
    assert!(
        passes_of_the_call_row >= 2 * one_row_of_it,
        "the call row of the record's `[A_RUN]` was the picture for {passes_of_the_call_row} ticks, a whole row of its own is {one_row_of_it}"
    );
    assert_eq!(state.creatures[0].active_anim(), run, "and the bird only ever flew");
    assert_eq!(sounding(), 0, "ten seconds of the record's own call row and not one voice — flight is not an event");

    // THE BITE. The lion stands where the bird's own `attack_dist=` reaches —
    // recomputed as the bird travels, since a bird of this record flies — and
    // the bird opens its `A_ATAK`. The call opens WITH that animation, at its
    // first row: the user's word of 2026-12-10, "seems that only it works on hit
    // not on attack animation", and at the options the whole animation. It may
    // not start before the state opens, because flight is not an event.
    let mut opened_at = None;
    let mut called_at = None;
    for step in 0..ticks(5.0) {
        let here = (state.creatures[0].centre + 40.0, state.creatures[0].foot_line);
        run_one_tick(&mut state, here);
        if opened_at.is_none() && state.creatures[0].active_anim() == atk {
            opened_at = Some(step);
        }
        if sounding() > 0 {
            called_at = Some(step);
            break;
        }
    }
    let opened_at = opened_at.expect("the bird aims its own attack at a body that stands in its reach");
    let called_at = called_at.expect("the bird's own call starts at its own attack");
    assert_eq!(
        called_at, opened_at,
        "…at the row the attack opens on, the tick it opens: the sound is the animation's sound, not the hit's ({called_at} == {opened_at})"
    );
    assert_eq!(sounding(), 1, "one voice, the bird's own");
    assert_eq!(
        state.creatures[0].active_anim(),
        atk,
        "its attack art is on screen as the call starts — the sound and the animation are one event"
    );

    // THE VOICE IS A WINDOW OF THE ROW, NOT THE ROW, AND IT RUNS PAST THE BLOW.
    // The level gives its whole flock ONE sample (measured on the shipped file,
    // 2026-12-10: 10.75 s of continuous chorus) and a bird's attack is a moment
    // of its own rows; asked whole, the sound outlives the event and reads as a
    // bed, which is the loop the word named ("currently sounds like long loop
    // after first attack"). And the window does not stop at the animation: it
    // goes on for the animal's own re-arm interval ("bird sound starts at attack
    // and is continued bit longer after that"). The stage's desk runs at
    // [`sound::tests::STAGE_RATE`], so one frame is one eighth of a second and
    // the window is countable.
    let (row, from, until) = sound::tests::windows(&desk).into_iter().next().expect("the voice the bird asked");
    assert_eq!(row, "ptactwo.wav", "the record's own row, unchanged");
    let heard_ms = (until - from) * 1_000 / usize::try_from(sound::tests::STAGE_RATE).unwrap();
    let a_frame_ms = 1_000 / usize::try_from(sound::tests::STAGE_RATE).unwrap();
    assert!(
        until - from < sound::tests::STAGE_FRAMES,
        "the voice is shorter than the row it came from — it is a window of it, {from}..{until} of {} frames",
        sound::tests::STAGE_FRAMES
    );
    // The record's own `[A_ATAK]`: the seconds its animation runs, and the
    // engine's own re-arm clock on top of it. The sound is that, and no more.
    let its_animation_ms = (f64::from(creatures::anim_seconds(&member.anims[atk], 0.0)) * 1_000.0) as usize;
    let the_rearm_ms = (f64::from(Tunables::default().attack_cooldown) * 1_000.0) as usize;
    assert!(
        heard_ms >= its_animation_ms,
        "the call outlasts the animation it belongs to, which is the point of the word: {heard_ms} ms heard of a {its_animation_ms} ms attack"
    );
    assert!(
        heard_ms <= its_animation_ms + the_rearm_ms + a_frame_ms,
        "…and it ends with that attack's own re-arm, not further: {heard_ms} ms of a {its_animation_ms} ms attack + {the_rearm_ms} ms of `attack_cooldown`"
    );

    // THE NEXT BITE CARRIES THE CALL ON, AND A DYING BIRD ENDS WHAT IT HOLDS —
    // one voice per row, no cap and no per-bird wait for this class; that is
    // `a_flock_carries_one_call_on_and_a_dead_bird_ends_it`.
}

/// THE FLOCK CARRIES ONE CALL ON, AND THE ANIMAL THAT HOLDS IT ENDS IT (the
/// user, 2026-12-10: "1. bird sound starts at attack and is continued bit longer
/// after that 2. if other bird attack meantime continue bird sound 3. dead bird,
/// end of sound or continue if meantime appears attack"). RAN.01 places its flock
/// from one record at no offset, so three of its birds stand together and bite on
/// one another's cadence — which is the case the shape has to be measured on.
/// This replaces the two-copies cap of the word before it: that cap counted
/// overlapping copies of one call, and a call the flock carries on never
/// overlaps itself. What the test pins is the shape the word asked for: one voice
/// of the row at a time, its end moved later by each further bite, its place in
/// the recording never moved, and the sound ending with the one animal that held
/// it. The law: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN
/// VOICE.
#[allow(clippy::too_many_lines)]
#[test]
fn a_flock_carries_one_call_on_and_a_dead_bird_ends_it() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, member) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "GPTAK_RA")
        .expect("RAN.01 generates birds");
    let run = member.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
    let atk = member.anims.iter().position(|anim| anim.state == "A_ATAK").expect("and they bite");
    let sheet =
        manifest.sheets.iter().find(|s| s.name == member.anims[run].sheet).expect("their flight sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(member)];
    let object = &manifest.objects[object_index];
    let a_bird = || {
        Creature::from_placed(
            object_index,
            member,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            member.bounds,
            None,
        )
        .expect("the generator's bird is an actor")
    };
    // Three birds of the one placement, at the one post the level puts them at.
    let mut creatures = vec![a_bird(), a_bird(), a_bird()];
    let where_it_stands = creatures[0].centre;
    let (view_left, view_right) = (where_it_stands - 320.0, where_it_stands + 320.0);
    let desk = sound::tests::stage(&["grzmot.wav", "ptactwo.wav"]);
    let mut asked = false;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let mut crown_parts = 0;
    let mut crown_won_at = None;
    let mut active = None;
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut object_anims = Vec::new();
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left,
        view_right,
        painted_walls: &[],
        fight: None,
        active: &mut active,
        balloons: &mut [],
        surprises: &mut [],
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut [],
        inventory: &mut Inventory::default(),
        object_anims: &mut object_anims,
        hidden: &mut Vec::new(),
        left_behind: &mut Vec::new(),
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &desk,
        level: &level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: false,
    };
    let ticks = |seconds: f32| (f64::from(seconds) / f64::from(PHYS_DT)).round() as usize;
    let run_one_tick = |state: &mut FightState, lion: (f32, f32)| {
        for bird in state.creatures.iter_mut() {
            bird.advance_playback(object, PHYS_DT);
            bird.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        }
        answer_the_animals_rows(state);
    };
    // Only the flock's own row, so the storm's thunder on the same desk is
    // never counted as a bird; and only a voice with frames left to read counts
    // as sounding — a spent one is the reaper's business, not the mix's.
    let the_call = || {
        sound::tests::windows(&desk)
            .into_iter()
            .filter(|(name, at, stops)| name == "ptactwo.wav" && stops > at)
            .collect::<Vec<(String, usize, usize)>>()
    };

    // TWELVE SECONDS OF BITING, ONE VOICE THROUGH ALL OF IT. The lion stands
    // where the flock's own `attack_dist=` reaches — one post, so every bird of
    // it is in its reach — and the mix is watched on every tick, against the
    // animals' own attack art. Three birds bite on one another's cadence; what the
    // mix holds is never more than one voice of the row, and a bite that lands
    // while that voice is sounding is answered by CARRYING it on — the same voice,
    // from the same place in the recording, its end moved later — rather than by a
    // second copy ("if other bird attack meantime continue bird sound").
    let flock_size = state.creatures.len();
    let mut was_in_its_attack = vec![false; flock_size];
    let mut bites = 0;
    let mut carried_on = 0;
    let mut the_places: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    for _ in 0..ticks(12.0) {
        let the_flock_stands_at = (state.creatures[0].centre + 40.0, state.creatures[0].foot_line);
        let a_call_was_sounding = !the_call().is_empty();
        run_one_tick(&mut state, the_flock_stands_at);
        let now_in_its_attack =
            (0..flock_size).map(|which| state.creatures[which].active_anim() == atk).collect::<Vec<bool>>();
        let these_bit = (0..flock_size)
            .filter(|which| now_in_its_attack[*which] && !was_in_its_attack[*which])
            .collect::<Vec<usize>>();
        was_in_its_attack = now_in_its_attack;
        bites += these_bit.len();

        let sounding = the_call();
        assert!(
            sounding.len() <= 1,
            "one voice of the flock's row at a time, whatever three birds do: {}",
            sounding.len()
        );
        if let Some((_, from, until)) = sounding.first() {
            let a_new_call_started = !the_places.contains(from);
            assert!(
                until - from < sound::tests::STAGE_FRAMES,
                "every call is a window of the row, never the row: {from}..{until} of {} frames",
                sound::tests::STAGE_FRAMES
            );
            the_places.insert(*from);
            // Nothing fills this desk's mixer, so a voice once opened is still
            // live on the next tick: on this desk every bite after the first lands
            // on a live call, and the law says what such a bite does — carries it,
            // starts nothing. That is why exactly one place ever appears.
            if !these_bit.is_empty() && a_call_was_sounding {
                assert!(
                    !a_new_call_started,
                    "a bite on a live call carries it and starts no second copy: {the_places:?}"
                );
                carried_on += these_bit.len();
            }
        }
    }
    assert!(
        bites >= 6,
        "three birds of this record bite at least six times in twelve seconds with a lion in their reach: {bites}"
    );
    assert_eq!(the_places.len(), 1, "…and those bites share ONE call, from one place of the recording: {the_places:?}");
    assert!(
        carried_on * 2 >= bites,
        "most of them are carries — the mix never gains a copy: {carried_on} of {bites} bites"
    );
    assert_eq!(the_call().len(), 1, "the flock is calling: one voice, and no pile of copies");
    let (row, from, until) = the_call().into_iter().next().expect("the voice the flock is sounding");
    assert!(
        until - from < sound::tests::STAGE_FRAMES,
        "…a window of the row, {from}..{until} of {} frames",
        sound::tests::STAGE_FRAMES
    );

    // THE DEATH THAT ENDS THE SOUND IS THE HOLDER'S, AND ONLY THAT ONE (point 3:
    // "dead bird, end of sound or continue if meantime appears attack"). Asked
    // with the same question the fight asks every tick
    // (`Creature::the_call_a_dying_animal_takes_with_it`), so what is measured
    // here is the engine's own answer: of three birds that have all been biting,
    // exactly one is holding the call, and the other two die with it still
    // sounding because another bird's bite carried it past them.
    let mut the_one_that_held_it = None;
    let mut died_and_stayed_silent = 0;
    for which in 0..state.creatures.len() {
        let bird = &mut state.creatures[which];
        bird.hit_by_lion(u32::try_from(10 + which).unwrap_or(10), 1_000.0, creatures::LionBlow::Blade);
        assert_eq!(bird.phase(), creatures::Phase::Dying, "the {which}th bird of the flock is beaten");
        match bird.the_call_a_dying_animal_takes_with_it() {
            Some(held) => {
                assert_eq!(
                    held, 1,
                    "…and it is the animal that holds row 1 of this level's list, the flock's own call"
                );
                the_one_that_held_it = Some(which);
            }
            None => {
                died_and_stayed_silent += 1;
                assert_eq!(the_call().len(), 1, "a bird that did not hold the call dies with the call still sounding");
            }
        }
    }
    let held_by = the_one_that_held_it.expect("exactly one animal of a calling flock holds its call");
    assert_eq!(died_and_stayed_silent, state.creatures.len() - 1, "…and it is exactly one of them: bird {held_by}");
    let row_of_the_call = desk.name_of(1).expect("the row the flock asked is in its list").to_owned();
    assert_eq!(row_of_the_call, row, "…the row that is sounding");
    assert!(desk.end_row_word(1), "the fight takes that voice down with the animal that held it");
    assert!(the_call().is_empty(), "and the sound ends with it — the long tail a dead flock used to leave is gone");
}

/// THE CALL GAPS ARE DRAWN — inside the user's numbers, from the run's own
/// stream. Same law as the storm's gaps (`the_storm_draws_its_gaps_inside_the_numbers_and_the_same_ones_for_a_named_seed`):
/// a `--seed` run is a measurement, so a rhythm this engine authors has
/// to be the same rhythm twice; and the stream is apart from `FlockDraw` on
/// purpose, or every bird that ever called would shift which pass the sky
/// streams next. SINCE the third word about this sky (2026-12-10) this gap gates
/// ONLY the class whose record gives it no blow to catch — the row-asked class,
/// where the row's own cycle would otherwise be a tape loop — because for a call
/// asked at a blow the record's attack cadence and the voice cap are the floor
/// (`creature.call_is_an_event`, asked in `combat::answer_the_animals_rows`).
#[test]
fn the_flock_draws_its_call_gaps_inside_the_numbers_and_the_same_ones_for_a_named_seed() {
    let props = Tunables::default();
    assert_eq!(props.animal_call_gap_seconds, 20.0, "the user's floor, chosen as \"Sparingly\"");
    assert_eq!(props.animal_call_gap_rand_seconds, 25.0, "…and 25 s of room above it");
    assert_eq!(props.animal_call_voices, 2.0, "…with at most two copies of one call sounding at once");
    let the_gaps = |seed: Option<u64>| {
        let mut draw = crate::creatures::CallDraw::new(seed);
        (0..30)
            .map(|_| props.animal_call_gap_seconds + draw.unit() * props.animal_call_gap_rand_seconds)
            .collect::<Vec<f32>>()
    };
    let first = the_gaps(Some(7));
    assert!(first.iter().all(|gap| (20.0..=45.0).contains(gap)), "every gap is between the two numbers: {first:?}");
    let mut sorted = first.clone();
    sorted.sort_by(f32::total_cmp);
    sorted.dedup();
    assert!(sorted.len() >= 25, "drawn, not a metronome: 30 gaps held {} different values", sorted.len());
    assert_ne!(first, the_gaps(Some(11)), "a different seed is a different flock");
    assert_eq!(first, the_gaps(Some(7)), "the same seed is the same flock — a `--seed` run is a measurement");
}

/// Stand a lion at `across` in that level and ask the ending pass —
/// with no animal, no balloon and no ending state anywhere near him,
/// which is exactly the question: does the level end at its face?
/// Answers with the door and the width the level's own records state.
fn asked_at_the_face(level: &LevelAssets, across: f32) -> (bool, f32) {
    let mut lion = Lion::new(across, 298.0, Tunables::default());
    let mut asked = false;
    let mut creatures: Vec<Creature> = Vec::new();
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_levels_endings(&mut lion, &mut state);
    (asked, world_size(level).0)
}

/// The second half of the order, at the engine's own door: a level
/// that states NO end of its own is ended by the far face of its own
/// world (docs/roadmap/v0.3-0.9.md, the RAN.01 census answer 7). The
/// door is `answer_the_levels_endings` — the one place that asks
/// whether a level is over — asked with the real bundles and a lion
/// standing where `step_move` clamps a body that walked into the
/// level's last wall: flush at its face. Three answers: at RAN.01's
/// face the level IS ended; one pixel short of it nothing is; and at
/// ZARIA.01's face nothing is either — its records state an end, and
/// that end outranks its edge.
#[test]
fn the_far_face_ends_only_the_level_whose_records_state_no_end() {
    let ran = records_only("ran-01");
    let (flush_at_rans_face, ran_width) = asked_at_the_face(&ran, 28880.0 - lion::BODY_HALF);
    assert_eq!(ran_width, 28880.0, "RAN.01's world ends where its own `blokady=` states it");
    assert!(flush_at_rans_face, "standing flush at that face, the level's own edge ends it");
    let (a_step_short, _) = asked_at_the_face(&ran, 28880.0 - lion::BODY_HALF - 1.0);
    assert!(!a_step_short, "one pixel short of the face is not at it, and nothing is ended");
    let zaria = records_only("zaria-01");
    let (at_zarias_face, zaria_width) = asked_at_the_face(&zaria, 2240.0 - lion::BODY_HALF);
    assert_eq!(zaria_width, 2240.0, "ZARIA.01's world ends where its own records state it");
    assert!(!at_zarias_face, "ZARIA.01 states its end in its lion's `A_ODLOT` rows, so its edge ends nothing");
    // ENA.03 states its end the third way — the lion's OWN finish rows
    // walking the change state (the v0.4 order's C6, 2026-12-12) — so
    // its far face ends nothing either, though the corridor IS the ride
    // to that face: it is his stated rows that end this level.
    let ena = records_only("ena-03");
    let (at_enas_face, ena_width) = asked_at_the_face(&ena, 7500.0 - lion::BODY_HALF);
    assert_eq!(ena_width, 7500.0, "ENA.03's world ends where its own `blokady=` states it");
    assert!(!at_enas_face, "ENA.03 states its end in its own finish rows, so its edge ends nothing");
}

/// Ask the volcano law about the placements the test has named, on the
/// rows their own state chains are running (`pose_it_at` puts them there):
/// nothing else in the level is asked, so whatever moves or burns the lion
/// is one of the placements the test named. `volcanoes` is what the level's
/// class read says are its machines and `lava` what it says is its lava —
/// a test never names a cone or a size, only placements and the ends of a
/// record's own range.
fn ask_this_class_of_ground(
    level: &LevelAssets,
    lion: &mut Lion,
    volcanoes: &mut [crate::level_build::Volcano],
    lava: &mut [crate::level_build::Volcano],
) {
    ask_this_class_of_ground_at(level, &Tunables::default(), lion, volcanoes, lava);
}

/// The same ask at a level's OWN properties, which is what a run makes of
/// it: the properties a level resolves at its load are what the class's
/// authored `damage=` is priced at (`combat::DAMAGE_PRICE_SCALE`).
#[allow(clippy::too_many_arguments)]
fn ask_this_class_of_ground_at(
    level: &LevelAssets,
    props: &Tunables,
    lion: &mut Lion,
    volcanoes: &mut [crate::level_build::Volcano],
    lava: &mut [crate::level_build::Volcano],
) {
    let mut creatures: Vec<Creature> = Vec::new();
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The volcanoes' own animation is no longer here: the physics runs their
    // chains from the placement lists (`step_the_volcano_cycle`), so the
    // animator slots stay empty and the machines are only what they are.
    let mut no_animator: Vec<Option<crate::playback::Animator>> = Vec::new();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props,
        creatures: &mut creatures,
        volcanoes,
        lava,
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut no_animator,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_volcanoes(lion, &mut state);
}

/// Ask the level's chain-hung anchors about one lion, on the rows their own
/// swings have reached: nothing else of the level is asked, so whatever costs
/// him energy is one of the anchors the test named. `camera` is the view a run
/// has — the level's drifting plans stand their objects against it, and `None`
/// is a run with no view, where each anchor stands at its authored post.
/// `props` are the properties a run resolved for this level: the price the
/// metal asks is the level's number at the level's own scale.
fn the_anchors_ask_at(
    level: &LevelAssets,
    props: &Tunables,
    lion: &mut Lion,
    anchors: &mut [crate::level_build::Anchor],
    camera: Option<&crate::follow::FollowCam>,
) {
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut inventory = Inventory::default();
    let mut asked = false;
    let mut call_draw = crate::creatures::CallDraw::new(Some(0));
    let quiet = sound::Sound::default();
    let mut state = FightState {
        props,
        creatures: &mut Vec::new(),
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors,
        drips: &mut [],
        terrain: None,
        camera,
        storm: &mut crate::level_build::Storm::new(Some(0)),
        view_left: 0.0,
        view_right: f32::MAX,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut [],
        surprises: &mut [],
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut [],
        inventory: &mut inventory,
        object_anims: &mut [],
        hidden: &mut Vec::new(),
        left_behind: &mut Vec::new(),
        level_change_asked: &mut asked,
        call_draw: &mut call_draw,
        crown_parts: &mut 0,
        crown_won_at: &mut None,
        phys_steps: 0,
        lives: &mut 5,
        checkpoint: &mut (0.0, 0.0),
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_chain_hung_anchors(lion, &mut state);
}

/// THE CHAIN-HUNG ANCHORS HURT, AT THE METAL AND NOT THE CHAIN (the owner,
/// 2026-12-13: "he takes dmg for hit but only for the hit in the anchor
/// part… they moving and hurt but only by touch anchor part not chain"). Read
/// off ENA.03's shipped bundle: the (1400,50) anchor's opening row draws a
/// 180×57 picture whose metal is the 57×57 at the end away from its ring, so a
/// body in the metal pays the level's own number for a hazard it did not price
/// — 30 (`creatures::UNPRICED_HAZARD_PRICE` at this level's scale of 1.0) —
/// while a body in the chain of the same picture pays nothing. One touch pays
/// once, and the next touch pays again: the same re-arming as a touch-biting
/// animal. The body is the gait this level is played with — ENA.03 lays no
/// ground anywhere and its whole corridor is the medium — read from its own
/// states, exactly as the load reads it.
#[test]
fn the_chain_hung_anchor_prices_its_metal_and_never_its_chain() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let mut anchors = crate::level_build::the_chain_hung_anchors(&level.manifest);
    anchors.retain(|anchor| level.manifest.objects[anchor.object].pos.left == 1400);
    assert_eq!(anchors.len(), 1, "the one anchor this test stands at");
    let object = &level.manifest.objects[anchors[0].object];
    let metal = anchors[0].the_anchors_part_of_the_picture(object, &level.manifest).expect("its metal");
    assert_eq!(metal, (1222.0, 26.0, 1279.0, 83.0), "the 57×57 of that picture that is metal");
    let picture = placed_picture_box(&level.manifest, object, 0, 0).expect("the picture that row draws");

    // The level's own body: the swim family its states write, in the water the
    // level is, at the depth this test asks. No `walk` picture is invented for
    // a level that lays no ground.
    let water = Terrain::from_polylines(&[], 574.0);
    let at = |across: f32, depth: f32| -> Lion {
        let mut lion = Lion::new(across, depth, props);
        lion.set_swim_medium(
            crate::lion::load_swim_medium(&level.manifest.animations).expect("ENA.03's water is read whole"),
        );
        lion.step(&crate::lion::StepInput::default(), &water, 7_500.0);
        lion
    };
    let his_box = |lion: &Lion| lion_body(&level, lion, None).expect("the gait the level states draws a body");

    // AT THE METAL: the price, and the level's own number for a hazard it did
    // not price.
    let mut lion = at((metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    assert!(boxes_hit(his_box(&lion), metal), "the gait stands in the metal of the picture");
    let before = lion.energy();
    the_anchors_ask_at(&level, &props, &mut lion, &mut anchors, None);
    assert_eq!(before - lion.energy(), 30.0, "the metal of the anchor costs the level's unpriced-hazard number");

    // ONE TOUCH, ONE PRICE: a second body in the same metal of the same row —
    // his own hit window answers nothing here, so what refuses the price is the
    // anchor's memory that this touch is already paid (`Anchor::met`).
    let mut again = at((metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    let paid = again.energy();
    the_anchors_ask_at(&level, &props, &mut again, &mut anchors, None);
    assert_eq!(again.energy(), paid, "one touch of one swing is not paid twice, by anyone");

    // ON THE CHAIN AND NOT THE METAL: inside the 180×57 picture, away from its
    // metal — the chain takes nothing, and the touch that ended has re-armed
    // the next one.
    let mut on_the_chain = at(object.pos.left as f32 - 40.0, (metal.1 + metal.3) * 0.5);
    let chain_of_him = his_box(&on_the_chain);
    assert!(boxes_hit(chain_of_him, picture), "he stands inside that picture");
    assert!(!boxes_hit(chain_of_him, metal), "and nowhere in its metal");
    let untouched = on_the_chain.energy();
    the_anchors_ask_at(&level, &props, &mut on_the_chain, &mut anchors, None);
    assert_eq!(on_the_chain.energy(), untouched, "the chain of the picture takes nothing from a body");

    // THE PLAN THEY RIDE IS WHERE THEY STAND: both anchors ride ENA.03's
    // `plan1a`, which scrolls at 130/130, so a view at x=1 000 stands them
    // away from their authored posts. A body at the metal this test just used
    // pays nothing to a view that has moved it away, and pays at the metal's
    // new standing — where the picture draws it.
    let view = crate::follow::FollowCam::new(1_480.0, 300.0, 960.0, 540.0, 7_500.0, 574.0, props);
    assert_eq!(view.left, 1_000.0, "a view centred at x=1 480 of a 7 500-wide world stands at x=1 000");
    let shift = crate::present::plane_shift(&level.manifest.layers[2], &view);
    assert!(shift.0.abs() > 50.0, "and the plan the anchors ride has moved them: {shift:?}");
    assert_eq!(
        shift.1,
        view.top * (1.0 - 1.3),
        "on BOTH axes: the room rule pins a plan's own picture where the level left it no \
         room, and asks nothing of what the level placed on that plan"
    );
    let mut stayed = at((metal.0 + metal.2) * 0.5, (metal.1 + metal.3) * 0.5);
    let still_full = stayed.energy();
    the_anchors_ask_at(&level, &props, &mut stayed, &mut anchors, Some(&view));
    assert_eq!(stayed.energy(), still_full, "the metal no longer stands where he does");
    let mut with_the_plan = at((metal.0 + metal.2) * 0.5 + shift.0, (metal.1 + metal.3) * 0.5 + shift.1);
    let before = with_the_plan.energy();
    the_anchors_ask_at(&level, &props, &mut with_the_plan, &mut anchors, Some(&view));
    assert_eq!(before - with_the_plan.energy(), 30.0, "and he pays where the plan stands the anchor");

    // THE SWING RUNS ON THIS CLOCK, AND THE BOX BELONGS TO THE ROW IT REACHED:
    // asked about a body nowhere near the picture, the rows the level wrote
    // still move — the same rows the draw asks (`present::anchor_sprite`) — and
    // the metal the next body is asked against has moved with them.
    let first = anchors[0].row;
    let mut out_of_the_picture = at(6_000.0, 300.0);
    for _ in 0..60 {
        the_anchors_ask_at(&level, &props, &mut out_of_the_picture, &mut anchors, None);
    }
    assert_ne!(
        anchors[0].row, first,
        "one second of the physics clock moves the chain-hung picture along its own rows"
    );
    let swung = anchors[0].the_anchors_part_of_the_picture(object, &level.manifest).expect("its metal on the new row");
    assert_ne!(swung, metal, "the metal of the new row is not the metal of the old one: {metal:?} → {swung:?}");
}

/// Ask the level's dripping ceilings about one lion, on the rows their own
/// records wrote, the fall each drop's `physics=` gives it, and the ground it
/// answers where. The camera is the view the plan drifts against, exactly as
/// [`the_anchors_ask_at`] takes it; the terrain is the level's ground, which only
/// one question is asked of it — where a drop's own fall ends.
fn the_ceiling_asks_at(
    level: &LevelAssets,
    props: &Tunables,
    lion: &mut Lion,
    drips: &mut [crate::level_build::CeilingDrip],
    camera: Option<&crate::follow::FollowCam>,
    terrain: Option<&Terrain>,
) {
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut inventory = Inventory::default();
    let mut asked = false;
    let mut call_draw = crate::creatures::CallDraw::new(Some(0));
    let quiet = sound::Sound::default();
    let mut state = FightState {
        props,
        creatures: &mut Vec::new(),
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips,
        terrain,
        camera,
        storm: &mut crate::level_build::Storm::new(Some(0)),
        view_left: 0.0,
        view_right: f32::MAX,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut [],
        surprises: &mut [],
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut [],
        inventory: &mut inventory,
        object_anims: &mut [],
        hidden: &mut Vec::new(),
        left_behind: &mut Vec::new(),
        level_change_asked: &mut asked,
        call_draw: &mut call_draw,
        crown_parts: &mut 0,
        crown_won_at: &mut None,
        phys_steps: 0,
        lives: &mut 5,
        checkpoint: &mut (0.0, 0.0),
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_dripping_ceiling(lion, &mut state);
}

/// Release one drop from the (1655,30) generator, freshly built, with no terrain
/// to answer where it ends: the pins of the release, the fall and the ask never
/// need the end, and it is cleaner without it.
fn one_released_drip(level: &LevelAssets, props: &Tunables) -> (Vec<crate::level_build::CeilingDrip>, Lion) {
    let mut drips = crate::level_build::the_dripping_ceilings(&level.manifest);
    drips.retain(|drip| level.manifest.objects[drip.object].pos.left == 1655);
    assert_eq!(drips.len(), 1, "the one generator this test stands at");
    let far = (6_000.0, 300.0);
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(far.0, far.1, *props);
    lion.set_swim_medium(
        crate::lion::load_swim_medium(&level.manifest.animations).expect("ENA.03's water is read whole"),
    );
    lion.step(&crate::lion::StepInput::default(), &water, 7_500.0);
    // 26 rows × 500 ms is the swell the record wrote; its `AC_TIME` hand-off to
    // `A_GEN` is the release, and this is the physics clock the chain runs on.
    for _ in 0..1_561 {
        the_ceiling_asks_at(level, props, &mut lion, &mut drips, None, None);
    }
    assert_eq!(drips[0].released.len(), 1, "the swell releases its drop on the rows' own clock");
    (drips, lion)
}

/// THE CEILING DRIPS, ON ITS OWN RECORDS, AND THE DROP FALLS ON ITS OWN NUMBERS
/// (the owner, 2026-12-14: "should be implemented droped drops — dripping at
/// designated points, dealing damage on contact"). Read off ENA.03's shipped
/// bundle: seven `KROPLA` generators paired with the seven `KROPLAS` members the
/// records place at (0,0) — this engine hands each member to one generator, and
/// draws neither from the member's authored post. The swell runs its 26 × 500 ms
/// and releases at `A_GEN` (its `sample=` row-word asked at that row is the
/// sound test cannot hear at `--mute` levels and cannot miss); the fall obeys the
/// member's `F=0,0 T=0,20 G=0,100` verbatim — cap included, which a gravity-only
/// fall would outstrip in a fifth of the time; and at the level's own ground the
/// record's `A_DEAD` is asked, whose blank 1 s buries the body. The generator
/// never waits: two of its drops in the air is what its own numbers imply.
#[test]
fn the_ceiling_releases_on_its_rows_clock_and_the_drop_falls_on_its_own_numbers() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let drips = crate::level_build::the_dripping_ceilings(&level.manifest);
    assert_eq!(drips.len(), 7, "the seven ceiling points the level wrote");
    for drip in &drips {
        let generator = &level.manifest.objects[drip.object];
        assert_eq!(generator.plane, Some(2), "every one of them rides the level's nearest plan");
        let member = &level.manifest.objects[drip.member.expect("the family member the record handed it")];
        assert_eq!(
            (member.pos.left, member.pos.top),
            (0, 0),
            "the record does not place the members, it hands them over"
        );
    }

    let (mut drips, mut lion) = one_released_drip(&level, &props);
    assert_eq!(drips[0].state, 2, "`A_GEN` is where the chain stands at the release");

    // ITS OWN CAP: one second of fall past the release. At `G=0,100` alone a
    // body covers ~50 px in a second; at the record's `T=0,20` it covers ~18 —
    // the cap of its own row, not this engine's.
    for _ in 0..120 {
        the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, None);
    }
    let fallen = drips[0].released[0].fallen;
    assert!((17.0..20.5).contains(&fallen), "the record's cap, to its own second: {fallen} px");

    // THE RECORD'S OWN OVERLAP: the swell needs 13.1 s and the capped fall needs
    // ~26 s to that floor, so the next release comes while the first drop is
    // still in the air. Waiting would be this engine's word, not the record's.
    let first = drips[0].released[0].fallen;
    for _ in 0..1_570 {
        the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, None);
    }
    assert!(drips[0].released.len() >= 2, "a generator that releases does not wait for its own drop");
    assert!(drips[0].released[0].fallen > first, "and the first drop falls on");

    // THE END, WHERE THE LEVEL'S GROUND IS: with the level's own sea line asked,
    // the capped fall stands on it after ~26 s and the record's blank `A_DEAD`
    // row — 1 000 ms, no ink — buries it. This level's `ground` is one polyline
    // y=560→570; under these seven columns it is the only horizontal surface, and
    // `Terrain::surface_below` is the same swept query an animal's feet answer.
    let sea = Terrain::from_polylines(&level.manifest.ground.polylines, 574.0);
    let mut asked_to_end = false;
    for _ in 0..4_000 {
        let before = drips.iter().map(|drip| drip.released.len()).sum::<usize>();
        the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, Some(&sea));
        let after = &drips[0].released;
        if after.len() < before && !after.is_empty() {
            asked_to_end = true;
            break;
        }
    }
    assert!(asked_to_end, "the fall ends where the level's ground stands, and its `A_DEAD` row then lets the body go");
    let member = &level.manifest.objects[drips[0].member.unwrap()];
    // What the sea took is gone — the record's blank row drew it as nothing and
    // its 1 000 ms is spent. What is left of this generator is above that line,
    // still falling on its own numbers, and none of it rests anywhere else: the
    // level's walls are its barriers (x=0, x=5 170) and the `skala` pictures of
    // this stretch measure vertical faces, which are not surfaces.
    for drop in &drips[0].released {
        assert!(drop.ended.is_none(), "a drop whose end was asked is kept by no row once that row has run");
        let box_of_it = drips[0]
            .the_drops_box(member, &level.manifest, (1_655.0, 30.0 + drop.fallen))
            .expect("the drop's own picture is its box");
        assert!(box_of_it.3 < 560.0, "and what still falls is above the level's sea line, on its way to it");
    }
}

/// A DROP PRICES HIS TOUCH, AT ITS PICTURE AND ONCE PER TOUCH — and holds him
/// not one pixel (the owner, 2026-12-14: "dealing damage on contact"). The
/// number is this repository's standing one for a hazard the records left
/// unpriced — `creatures::UNPRICED_HAZARD_PRICE`, the SAME constant the `RBLOK`
/// lanes and the chain-hung `KOTWICA` anchors pay at this level's scale
/// (measured 2026-12-13 as 30 at ENA.03's scale of 1.0), not a new number. The
/// ask is the picture — the drop's own frame, at the post the generator owns and
/// the fall has reached — and one touch pays once, re-arming when the touch ends
/// (`Anchor::met`, `Creature::open_touch_window`). The plan it rides is where it
/// stands: the anchors' law, asked of the same `plane_shift`. And it is no body
/// at all: the members stay outside `creatures::is_actor` — no locomotion, no
/// armed strike — so neither the land word-law nor the 2026-12-14 water law has
/// a body of this family to answer, and the price changes no pixel of his line.
#[test]
fn a_drip_prices_his_touch_at_its_picture_and_holds_him_not_one_pixel() {
    let level = records_only("ena-03");
    let props = Tunables::the_level_asks("ena-03");
    let water = Terrain::from_polylines(&[], 574.0);
    let at = |across: f32, depth: f32| -> Lion {
        let mut lion = Lion::new(across, depth, props);
        lion.set_swim_medium(
            crate::lion::load_swim_medium(&level.manifest.animations).expect("ENA.03's water is read whole"),
        );
        lion.step(&crate::lion::StepInput::default(), &water, 7_500.0);
        lion
    };

    // NOT AN ANIMAL: the load's own question, answered of the record. A drop has
    // no locomotion and no armed strike window, so `is_actor` refuses it on any
    // level, water included — which is exactly why the body laws of this engine,
    // land and water alike, have nothing of this family to stand.
    let built = crate::level_build::the_dripping_ceilings(&level.manifest);
    let member_object = &level.manifest.objects[built[0].member.expect("a member for the first generator")];
    assert!(!crate::creatures::is_actor(member_object, None, Some([0, 7_500])), "a drop is no animal anywhere");

    let (mut drips, _) = one_released_drip(&level, &props);
    // This test asks the drop at a place of its fall; one tick of the clock
    // after release is the record's, the standing is the test's.
    drips[0].released[0].fallen = 250.0;
    let drop_box = drips[0]
        .the_drops_box(member_object, &level.manifest, (1_655.0, 280.0))
        .expect("the drop's picture, at the post its generator owns");

    // AT THE DROP: the level's unpriced-hazard number, the same 30 the anchors
    // are pinned at — and his body exactly where it was: a drop prices, and
    // holds nothing.
    let centre = ((drop_box.0 + drop_box.2) * 0.5, (drop_box.1 + drop_box.3) * 0.5);
    let mut lion = at(centre.0, centre.1);
    let his_box = lion_body(&level, &lion, None).expect("the gait the level states draws a body");
    assert!(boxes_hit(his_box, drop_box), "the gait stands in the drop: his {his_box:?} vs the drop {drop_box:?}");
    let (stood_at, stood_depth, energy) = (lion.centre, lion.foot_line, lion.energy());
    the_ceiling_asks_at(&level, &props, &mut lion, &mut drips, None, None);
    assert_eq!(energy - lion.energy(), 30.0, "the same constant the unpriced `RBLOK` and `KOTWICA` hazards pay");
    assert_eq!(
        (lion.centre, lion.foot_line),
        (stood_at, stood_depth),
        "the drop is asked as a price and never as a body"
    );

    // ONE TOUCH, ONE PRICE: a second body in the same touch pays nothing — the
    // drop's own memory (`met`), not his window, is what refuses.
    let mut again = at(centre.0, centre.1);
    let kept = again.energy();
    the_ceiling_asks_at(&level, &props, &mut again, &mut drips, None, None);
    assert_eq!(again.energy(), kept, "one touch of one drop is not paid twice");

    // THE TOUCH ENDED: a body out of the drop's box re-arms the next touch —
    // the same re-arming a touch-biting animal's has.
    let mut bystander = at(centre.0, centre.1 + 400.0);
    the_ceiling_asks_at(&level, &props, &mut bystander, &mut drips, None, None);
    let mut back = at(centre.0, centre.1);
    let before = back.energy();
    the_ceiling_asks_at(&level, &props, &mut back, &mut drips, None, None);
    assert_eq!(before - back.energy(), 30.0, "and the next touch pays again");

    // THE PLAN IT RIDES IS WHERE IT STANDS: at a view the plan has moved, the
    // drop is asked at its new standing and not at its old — the picture the
    // player sees and the box the price is asked at are the one post
    // (`plane_shift`, the anchors' measured law).
    let view = crate::follow::FollowCam::new(1_480.0, 300.0, 960.0, 540.0, 7_500.0, 574.0, props);
    let shift = crate::present::plane_shift(&level.manifest.layers[2], &view);
    assert!(shift.0.abs() > 50.0, "and the plan this generator rides has moved it: {shift:?}");
    let (mut drips, _) = one_released_drip(&level, &props);
    drips[0].released[0].fallen = 250.0;
    let mut stayed = at(centre.0, centre.1);
    let full = stayed.energy();
    the_ceiling_asks_at(&level, &props, &mut stayed, &mut drips, Some(&view), None);
    assert_eq!(stayed.energy(), full, "the drop no longer stands where he does");
    let mut with_the_plan = at(centre.0 + shift.0, centre.1 + shift.1);
    let before = with_the_plan.energy();
    the_ceiling_asks_at(&level, &props, &mut with_the_plan, &mut drips, Some(&view), None);
    assert_eq!(before - with_the_plan.energy(), 30.0, "and he pays where the plan stands the drop");
}

/// The class read of a level with only the named placements left in it. The
/// split by element, the rest lines and the per-eruption memory all come
/// from the load's own reading, so a test that asks one of the level's
/// volcanoes asks the one the engine has.
fn only_this_class(level: &LevelAssets, objects: &[usize]) -> crate::level_build::VolcanoClass {
    let mut class = crate::level_build::the_volcanoes(&level.manifest);
    class.solid.retain(|asked| objects.contains(&asked.object));
    class.burning.retain(|asked| objects.contains(&asked.object));
    class.smoke.retain(|index| objects.contains(index));
    class
}

/// Where in the placement's own state chain the picture at the given end of
/// its range is drawn: `false` asks for the vent — the shortest frame of
/// the state whose top is the cone the load itself read — and `true` the
/// tallest frame any of its states draws. A test names the ends of the
/// record's range, never a state number or a row, and reads the same
/// `cone`/`state_heights` the physics does (`level_build::the_volcano`).
fn the_picture_at_the_end_of_its_range(
    level: &LevelAssets,
    asked: &crate::level_build::Volcano,
    tallest: bool,
) -> (usize, usize) {
    let manifest = &level.manifest;
    let object = &manifest.objects[asked.object];
    let named = |state: usize| -> Vec<(usize, u32)> {
        let anim = &object.anims[state];
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).expect("its sheet is baked");
        anim.timeline
            .iter()
            .filter_map(|&(frame, ..)| sheet.frames.get(frame).map(|picture| (frame, picture.height)))
            .collect()
    };
    let state = if tallest {
        (0..object.anims.len())
            .filter(|state| !named(*state).is_empty())
            .max_by_key(|state| named(*state).iter().map(|(_, height)| *height).max())
            .expect("the class's placements draw their own art")
    } else {
        asked
            .state_heights
            .iter()
            .position(|top| *top == asked.cone && *top > 0)
            .expect("the cone the load read is one of the placement's own states")
    };
    let frames = named(state);
    let chosen = if tallest {
        frames.iter().max_by_key(|(_, height)| *height)
    } else {
        frames.iter().min_by_key(|(_, height)| *height)
    };
    (state, chosen.expect("and that state names the frames it draws").0)
}

/// Put the machine on the row of its own state that draws `frame`, at the
/// start of that row: the same place a run of the level reaches by playing
/// the rows before it, and one where the physics' first step of the test
/// (`step_the_volcano_cycle`) keeps it. The test names no durations.
fn pose_it_at(
    volcano: &mut crate::level_build::Volcano,
    object: &ll_cook::manifest::PlacedObject,
    state: usize,
    frame: usize,
) {
    let row = object.anims[state]
        .timeline
        .iter()
        .position(|&(drawn, ..)| drawn == frame)
        .expect("that state of the placement's own chain draws that frame");
    volcano.state = state;
    volcano.row = row;
    volcano.clock = 0.0;
}

/// The frame a placement's first state opens on — the row a run of the
/// level is on from its first tick, whether that is a vent or a column.
fn the_frame_it_opens_on(level: &LevelAssets, index: usize) -> usize {
    level.manifest.objects[index].anims[0].timeline[0].0
}

/// The same question of the ground the level painted: only the face the
/// test named is in the world (`answer_the_painted_faces`).
fn only_the_painted_faces(level: &LevelAssets, lion: &mut Lion, walls: &[crate::layer_art::Wall]) {
    let mut creatures: Vec<Creature> = Vec::new();
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: walls,
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    step_fight(lion, &mut state);
}

/// THE PAINTED FIRST LAYER IS A WALL FOR A RIDE, AND NEVER A SHELF IT CAN
/// REST ON (the user, 2026-12-07, at RAN.01: "not all volcanos are solid …
/// all first layer should be solid", and the next day at a balloon that had
/// come to sit on a cone: "baloon shoudnt can land, in first phase should
/// be can to block but it can not say on the top of terrain"). RAN.01's own
/// balloon line is foot y=252 and the cone it flies into draws its face at
/// x=107 with its top at y=233. Asked at that face the ride is put back out
/// of the rock on the side it came from and its drive into it is taken
/// away — the block, measured to the x the running game stops the ride at —
/// and its height, its climb and its fall are left exactly as they were:
/// the mountain stops a balloon, it never carries one. The same level asked
/// of a lion on foot leaves him where he stands: his ground is the level's
/// own polylines, plus the picture's last repetition laid with them at the
/// load (`layer_art::PaintedGround::walkway`, pinned in `layer_art::tests`).
#[test]
fn the_painted_first_layer_blocks_a_ride_and_never_carries_it() {
    let level = records_only("ran-01");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let walls = crate::layer_art::painted_ground(&level.manifest, &dir).for_a_ride;
    let face = *walls
        .iter()
        .find(|wall| wall[0] <= 120.0 && 120.0 < wall[2])
        .expect("the cone RAN.01's balloon line flies into");
    assert_eq!(
        (face[0], face[1]),
        (107.0, 233.0),
        "the cone the level's own balloon line meets, at the size the picture draws it"
    );
    let line = 252.0;

    let kit = lion::load_balloon_ride(&level.manifest.animations).expect("RAN's lion states the ride");
    // Pressed into the face from the west, at the level's own line.
    let mut riding = Lion::new(95.0, line, Tunables::default());
    riding.open_ride_in_air(&kit, None, &[]);
    riding.speed_across = 90.0;
    only_the_painted_faces(&level, &mut riding, &walls);
    assert_eq!(riding.centre, 81.0, "the ride is put out of the face the level drew, on the side it came from");
    assert_eq!(riding.speed_across, 0.0, "and the drive into it is taken away: that is the block the word asks for");
    assert_eq!(riding.foot_line, line, "and it is not lifted onto the top: a wall blocks, it never carries");

    // Sunk deep in the same cone and falling: still only sideways, and its
    // fall is not answered at all — nothing stands on a face of the map.
    let mut sunk = Lion::new(120.0, 320.0, Tunables::default());
    sunk.open_ride_in_air(&kit, None, &[]);
    sunk.speed_down = 90.0;
    only_the_painted_faces(&level, &mut sunk, &walls);
    assert!(
        sunk.centre < 120.0,
        "and a balloon inside the rock is put out of it, never held up by it: {}",
        sunk.centre
    );
    assert_eq!(
        (sunk.foot_line, sunk.speed_down),
        (320.0, 90.0),
        "its descent goes on: the mountain never takes a ride's weight"
    );

    let mut foot = Lion::new(95.0, line, Tunables::default());
    only_the_painted_faces(&level, &mut foot, &walls);
    assert_eq!(
        (foot.centre, foot.foot_line),
        (95.0, line),
        "a walking lion is never asked these walls: his half of the picture is ground, laid at the load"
    );
}

/// THE LEVEL'S VOLCANOES RUN THE STATE CHAINS THEIR OWN RECORDS WRITE, AND
/// THE STATE THEY ARE ON DECIDES THE ANSWER (the user, 2026-12-07, at stage
/// one of the sky: "volcanos should be solid" — and at the end of that
/// level's second stage, the same day: "now its blocking at the end on lava
/// from volcanno, but shouldn't, lava should be penetrable, but eruptions
/// should be with some interval to not give demage every time and give
/// oportunity to move without hurt"). It is ONE machine, and its chain says
/// which half is on screen: the geyser at (12 930,230) is `[A_RUN]` — four
/// rows of 500 ms drawing 45…49 px of cone, the state whose top the load
/// reads as its `cone` — `=AC_TIME→ [A_HIGH]`, eight rows drawing up to
/// 213 px of column, `=AC_TIME→` back; the record writes `A_HIGH` first, so
/// a run of the level meets it erupting. Asked on a row of the cone, the
/// balloon on the level's own line (foot 252) is held out at its face, as a
/// face of the level's ground, for nothing. Asked on a row of the column,
/// the ride is not moved at all and the one health pays the class's authored 33
/// — once, because that eruption's price is spent; and the next eruption
/// asks its own, because the chain's own clock, not a timer of this
/// engine's, is the interval. Every number here is the bundle's: the states,
/// the frames, the source anchors, and the `damage=33` of `DYMY.DES`.
///
/// The counts are the census of 2026-12-07 and they are the other half of
/// the law: of RAN.01's 133 `DNGANI` placements, 14 are the eruption's — and
/// they are split by the ELEMENT the level's own states name: nine
/// `gejzer`/`kamole` machines stand while their states show the vent, and
/// the five channels of colourful `lawa` never stand at all
/// (`the_levels_lava_is_no_wall_at_any_row_and_its_eruption_is_paid_once`).
/// The class's 102 smoke (`dym`) and 17 bat (`niet1`/`niet2`) pictures stay
/// nothing at all.
#[test]
#[allow(clippy::too_many_lines)]
fn the_levels_volcanoes_are_faces_while_quiet_and_lava_while_they_erupt() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let class = crate::level_build::the_volcanoes(manifest);
    assert_eq!(class.not_volcanoes, 119, "the class's smoke and bats are not asked as bodies");
    assert_eq!(class.solid.len(), 9, "its geysers and thrown rock are the machines of it");
    assert_eq!(class.burning.len(), 5, "and its five channels of colourful lava are its own other half");
    assert_eq!(class.smoke.len(), 102, "and its smoke is drawn over the figure, never asked as a body");
    let placed_at = |left: i32, top: i32| {
        manifest.objects.iter().position(|object| object.pos == PointI32 { left, top }).expect("the level places it")
    };
    let shows = |index: usize, state: usize, frame: usize| {
        placed_picture_box(manifest, &manifest.objects[index], state, frame).expect("and the sheet carries that frame")
    };
    let drawn = |element: &str| {
        manifest
            .objects
            .iter()
            .filter(|object| {
                object.kind.eq_ignore_ascii_case("DNGANI")
                    && object.anims.iter().any(|anim| anim.sheet == format!("dngani_{element}"))
            })
            .count()
    };
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let on_the_levels_line = |across: f32| -> Lion {
        let mut lion = Lion::new(across, 252.0, Tunables::default());
        lion.open_ride_in_air(&kit, None, &[]);
        lion.speed_across = 90.0;
        lion
    };
    let his_box =
        |lion: &Lion| lion_body(&level, lion, None).expect("the ride's box is the whole balloon with the lion");

    // The cone the physics is given, read out of the level's own sheets: a
    // geyser's shortest state is 45…49 px of cone — and its chain OPENS on
    // a column four times that, because the record writes `A_HIGH` first.
    let vent = placed_at(12930, 230);
    let asked = only_this_class(&level, &[vent]);
    assert_eq!(asked.solid.len(), 1, "and the level's own class read puts the geyser with the machines");
    assert_eq!(
        asked.solid[0].state_heights,
        [213, 49],
        "its states are a 213 px column and a 49 px cone, in the order the record wrote them"
    );
    assert_eq!(asked.solid[0].cone, 49, "a geyser's cone is the top of the shortest state its own chain writes");
    let (vent_state, rest_frame) = the_picture_at_the_end_of_its_range(&level, &asked.solid[0], false);
    let opening = the_frame_it_opens_on(&level, vent);
    assert!(opening != rest_frame, "and the row its chain opens on is not its vent picture");

    // AT ITS VENT — the machine stands, at the size the picture draws it,
    // and asks nothing: the law the user chose for the first stage of the
    // sky.
    let cone = shows(vent, vent_state, rest_frame);
    assert_eq!((cone.2 - cone.0, cone.3 - cone.1), (42.0, 45.0), "the cone, at the size the sheet draws it");
    let mut asked = only_this_class(&level, &[vent]);
    pose_it_at(&mut asked.solid[0], &manifest.objects[vent], vent_state, rest_frame);
    let mut lion = on_the_levels_line(cone.0 + 5.0);
    let (entered, before) = (lion.centre, lion.energy());
    ask_this_class_of_ground(&level, &mut lion, &mut asked.solid, &mut asked.burning);
    assert!(!boxes_hit(his_box(&lion), cone), "the quiet cone holds the balloon out of its picture");
    assert!(
        lion.centre < entered && lion.centre < cone.0,
        "and out the side he came in at: {entered} → {}",
        lion.centre
    );
    assert_eq!(lion.speed_across, 0.0, "a face of the level's ground is not a body that gives way");
    assert_eq!(lion.energy(), before, "and standing against the rock costs nothing");

    // ERUPTING — the same placement on a row of its column state: the ride
    // keeps its line and pays what the class states. This is the block the
    // user's second order refused, measured on the row a real run of the
    // level is on from its first tick.
    let column = shows(vent, 0, opening);
    assert!(column.3 - column.1 > 200.0, "what its chain opens on is a column, not a cone");
    let mut asked = only_this_class(&level, &[vent]);
    pose_it_at(&mut asked.solid[0], &manifest.objects[vent], 0, opening);
    let mut lion = on_the_levels_line(column.0 + 5.0);
    let (entered, before) = (lion.centre, lion.energy());
    ask_this_class_of_ground(&level, &mut lion, &mut asked.solid, &mut asked.burning);
    assert_eq!(lion.centre, entered, "the column is no wall: the ride keeps its line");
    assert_eq!(lion.speed_across, 90.0, "and its drive into it is not taken away");
    assert_eq!(lion.energy(), before - 33.0, "and the class's authored `damage=` is what the eruption costs");

    // ONE ERUPTION, ONE PRICE. Asked again with the same placement still
    // on the same row of its column state — a different lion, so this
    // cannot be his own hit window answering — nothing is paid. That is the
    // "not every time".
    let mut asked_again = asked;
    pose_it_at(&mut asked_again.solid[0], &manifest.objects[vent], 0, opening);
    let mut another = on_the_levels_line(column.0 + 5.0);
    let paid = another.energy();
    ask_this_class_of_ground(&level, &mut another, &mut asked_again.solid, &mut asked_again.burning);
    assert_eq!(
        (another.centre, another.energy()),
        (column.0 + 5.0, paid),
        "and one eruption is not paid twice, by anyone"
    );

    // THE CHAIN'S OWN CLOCK IS THE INTERVAL: put the vent back on the
    // screen — which is what clears the price, the engine asking its own
    // state, not a timer — and the next eruption asks its own.
    pose_it_at(&mut asked_again.solid[0], &manifest.objects[vent], vent_state, rest_frame);
    let mut far = on_the_levels_line(column.0 - 3_000.0);
    let stood = (far.centre, far.speed_across, far.energy());
    ask_this_class_of_ground(&level, &mut far, &mut asked_again.solid, &mut asked_again.burning);
    assert_eq!(
        (far.centre, far.speed_across, far.energy()),
        stood,
        "the ride standing 3 000 px from a quiet cone is asked nothing"
    );
    pose_it_at(&mut asked_again.solid[0], &manifest.objects[vent], 0, opening);
    let mut next = on_the_levels_line(column.0 + 5.0);
    let before = next.energy();
    ask_this_class_of_ground(&level, &mut next, &mut asked_again.solid, &mut asked_again.burning);
    assert_eq!(
        next.energy(),
        before - 33.0,
        "the next eruption asks its own price: the record's chain is the interval"
    );

    // A cone the level stands on its own ground, below the balloon line: the
    // same pass asks it and finds nothing in his way, because his feet are
    // above its top line — the exception `push_lion_off_bodies` already
    // makes of an animal. Asked from the level's OWN lists, on the rows a
    // run starts at, which is what the engine is given.
    let channel = placed_at(14459, 281);
    let stream = shows(channel, 0, the_frame_it_opens_on(&level, channel));
    assert!(stream.1 > 252.0, "the channel this one opens on stands below the balloon line");
    let mut high = on_the_levels_line((stream.0 + stream.2) * 0.5);
    let stood = (high.centre, high.speed_across, high.energy());
    let mut whole = crate::level_build::the_volcanoes(manifest);
    ask_this_class_of_ground(&level, &mut high, &mut whole.solid, &mut whole.burning);
    assert_eq!(
        (high.centre, high.speed_across, high.energy()),
        stood,
        "nothing below his foot line is in his way or on his body: the ride flies over the whole field"
    );

    // And the rest of the class is not a body at all: every `dym` smoke and
    // every `niet` bat the level places is outside the list the physics is
    // asked with, so the balloon flies through all of it.
    assert_eq!(drawn("dym"), 102, "the level's smoke pictures (`dymy.des`)");
    assert_eq!(drawn("niet1") + drawn("niet2"), 17, "and its bats, the census answer 4");
    let the_rest: Vec<usize> = manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.kind.eq_ignore_ascii_case("DNGANI")
                && !object.anims.iter().any(|anim| {
                    anim.sheet
                        .strip_prefix("dngani_")
                        .is_some_and(|element| matches!(element, "gejzer" | "lawa" | "kamole"))
                })
        })
        .map(|(index, _)| index)
        .collect();
    assert_eq!(the_rest.len(), 119, "the whole class the level places, less its 14 volcanoes");
    assert!(
        the_rest.iter().all(|index| {
            !whole.solid.iter().any(|asked| asked.object == *index)
                && !whole.burning.iter().any(|asked| asked.object == *index)
        }),
        "none of them is asked as a body: gas and bats stay exactly what they were"
    );
}

/// THE LEVEL'S COLOURFUL LAVA IS NO WALL AT ANY ROW, AND ITS ERUPTION IS
/// PAID ONCE (the user, 2026-12-07, at the level's second stage:
/// "colorfoul lava should be penetrable but give demage to lion in baloon",
/// and the same day on the interval: "eruptions should be with some interval
/// to not give demage every time and give oportunity to move without hurt").
/// The channel at (14 459,281) rests at 32×14 of running lava — the state
/// whose top the load reads as its `cone` — and its `A_HIGH` state draws a
/// 72×235 column. A ride put inside the channel on a row of its vent state
/// is asked NOTHING: it is not moved and nothing is paid — that is the
/// window the order asks for, and it is the chain's own clock rather than
/// any timer of this engine's. Put inside the column on a row of the column
/// state, the same ride is still not moved — colourful lava is no wall at
/// any row of its chain — and the one health pays the class's authored 33, once.
#[test]
fn the_levels_lava_is_no_wall_at_any_row_and_its_eruption_is_paid_once() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let class = crate::level_build::the_volcanoes(manifest);
    assert!(
        class.burning.iter().all(|asked| manifest.objects[asked.object].damage == Some(33)),
        "every one of them carries the class's authored `damage=33` (`DYMY.DES`)"
    );
    let channel = manifest
        .objects
        .iter()
        .position(|object| object.pos == PointI32 { left: 14459, top: 281 })
        .expect("the level places its lava at the crown the ride is asked at");
    let asked = only_this_class(&level, &[channel]);
    assert_eq!(asked.burning.len(), 1, "and the level's own class read puts it with the lava, not the machines");
    assert_eq!(asked.burning[0].cone, 14, "its vent is the 14 px of running channel its own chain rests at");

    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    // The ride, with its edge inside the picture it is being asked about —
    // the one meeting `separate_from_body` would answer by moving anyone,
    // because its shallower side is then the horizontal one.
    let in_the_picture = |picture: (f32, f32, f32, f32)| -> Lion {
        let mut lion = Lion::new((picture.0 + picture.2) * 0.5, picture.3 - 7.0, Tunables::default());
        lion.open_ride_in_air(&kit, None, &[]);
        lion.speed_across = 90.0;
        assert!(
            boxes_hit(lion_body(&level, &lion, None).expect("the ride's box"), picture),
            "the ride is put with its edge inside the picture it is asked about"
        );
        lion
    };

    // AT ITS VENT — a channel of lava on the ground, drawn at its vent
    // size, asks nobody anything: not the ride's line and not his health.
    let (vent_state, rest_frame) = the_picture_at_the_end_of_its_range(&level, &asked.burning[0], false);
    let stream =
        placed_picture_box(manifest, &manifest.objects[channel], vent_state, rest_frame).expect("the sheet carries it");
    assert_eq!((stream.2 - stream.0, stream.3 - stream.1), (24.0, 11.0), "the channel mid-row, as the sheet draws it");
    let mut asked = only_this_class(&level, &[channel]);
    pose_it_at(&mut asked.burning[0], &manifest.objects[channel], vent_state, rest_frame);
    let mut lion = in_the_picture(stream);
    let met = (lion.centre, lion.speed_across, lion.energy());
    ask_this_class_of_ground(&level, &mut lion, &mut asked.solid, &mut asked.burning);
    assert_eq!(
        (lion.centre, lion.speed_across, lion.energy()),
        met,
        "the lava at its vent is neither a wall nor a price: that is the window to move through"
    );

    // ERUPTING — the same channel on a row of its tallest state: still no
    // wall, and now the class's authored blow.
    let (tall_state, tall_frame) = the_picture_at_the_end_of_its_range(&level, &asked.burning[0], true);
    let column = placed_picture_box(manifest, &manifest.objects[channel], tall_state, tall_frame)
        .expect("the sheet carries it too");
    assert!(column.3 - column.1 > 200.0, "and its own states throw a column, not a channel");
    let mut asked = only_this_class(&level, &[channel]);
    pose_it_at(&mut asked.burning[0], &manifest.objects[channel], tall_state, tall_frame);
    let mut lion = in_the_picture(column);
    let (entered, before) = (lion.centre, lion.energy());
    ask_this_class_of_ground(&level, &mut lion, &mut asked.solid, &mut asked.burning);
    assert_eq!(
        (lion.centre, lion.speed_across),
        (entered, 90.0),
        "the lava is no wall at any row of its chain: his line is his own"
    );
    assert_eq!(lion.energy(), before - 33.0, "and the class's authored damage is what the eruption costs");

    // Once. The same eruption, asked again — with another ride put in the
    // same column, so this cannot be the first one's hit window answering —
    // is not a second price.
    let mut another = in_the_picture(column);
    let paid = another.energy();
    ask_this_class_of_ground(&level, &mut another, &mut asked.solid, &mut asked.burning);
    assert_eq!(another.energy(), paid, "one eruption is one blow, not one a tick or one a touch");
}

/// WHAT THIS LEVEL'S BODIES COST ITS RUN IS THIS LEVEL'S OWN WORD, AND
/// EVERY OTHER LEVEL ASKS THE RECORD'S (the user, 2026-12-11, at this
/// level's sky: "lion should have 100 HP, and demage should be adjusted to
/// it"). The records keep their prices in the bundle — the two WEST
/// `GPTAK_RA` members at `damage=20`, the three next at `damage=15`, the
/// volcano columns and lava channels at `damage=33`, the 184 clouds at
/// `damage=100` — and this level's section of `config/levels.ron` states
/// what those ask of a run of 100. Measured at the records' own numbers
/// this level cannot be crossed at all: 1 005 of authored damage on the
/// accepted flight to its arena, 292 of answer between its opening and that
/// arena, and a lost life re-opens the ride at the spot he marked — the
/// first flock spends five lives at x≈1 744 (docs/JOURNAL.md, 2026-12-11).
/// BOTH WAYS ARE ASKED HERE, AT THE SHIPPED RECORDS: armed at the code's
/// own defaults the same placement asks the record's number, and armed at
/// this level's own section it asks half of it, to the whole point —
/// `damage=15` to 8 and `damage=33` to 16, the two numbers the word named,
/// the tie going to the even whole because a half point asks nothing of a
/// head that is ten frames (`Tunables::price_of`,
/// `combat::DAMAGE_PRICE_SCALE`). THE CLOUDS ARE NOT MOVED BY ANY OF IT:
/// they ride a drifting plane, they are scenery, and at this level's scale
/// as at every other their ask is 0. The other half of the same section is
/// asked too: a balloon of this level fills the bar, aboard or on foot,
/// which is what its 11 `BAL` placements were hung along its sky line for.
#[test]
fn a_levels_own_section_prices_its_records_for_its_own_run() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let code = Tunables::default();
    // Resolved the way a run resolves it: the code's defaults, then this
    // slug's shipped section, read from the repo root the way the property
    // files are always read. Nothing below is a hand-typed scale.
    let own = Tunables::the_level_asks("ran-01");
    assert_eq!(code.damage_price_scale, DAMAGE_PRICE_SCALE, "and the code's own number leaves every record standing");
    assert_eq!((own.price_of(15.0), own.price_of(33.0)), (8.0, 16.0), "…to the whole point, the tie to the even whole");

    // THE RECORDS STAND, UNCHANGED, IN THE COOKED BUNDLE — the price is a
    // reading asked at the load, never a rewrite of what the level wrote.
    let authored = |want: i32| {
        manifest.objects.iter().filter(|object| object.kind == "GPTAK_RA" && object.damage == Some(want)).count()
    };
    assert_eq!((authored(20), authored(15)), (2, 3), "two members at 20 and three at 15, as `ptaki.des` writes them");

    // THE SAME PLACEMENT, ARMED BOTH WAYS.
    let armed = |props: Tunables, want: i32| -> Creature {
        let (index, bird) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "GPTAK_RA" && object.damage == Some(want))
            .expect("this level writes both prices of its flock");
        let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
        let sheet =
            manifest.sheets.iter().find(|s| s.name == bird.anims[run].sheet).expect("their flight sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(bird)];
        Creature::from_placed(index, bird, (rest.width as i32, rest.height as i32), props, bird.bounds, None)
            .expect("the member is an actor")
    };
    for (price, at_this_level) in [(20.0, 10.0), (15.0, 8.0)] {
        assert_eq!(
            armed(code, price as i32).attack_damage(),
            price,
            "at the code's own number a body asks exactly what its record priced it at"
        );
        assert_eq!(
            armed(own, price as i32).attack_damage(),
            at_this_level,
            "and at this level's own section the same record asks half of it"
        );
    }

    // THE VOLCANO CLASS, ASKED THE SAME TWO WAYS THROUGH ITS OWN ANSWER.
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let channel = manifest
        .objects
        .iter()
        .position(|object| object.pos == PointI32 { left: 14459, top: 281 })
        .expect("the level places its lava at the crown the ride is asked at");
    let class = only_this_class(&level, &[channel]);
    let (tall_state, tall_frame) = the_picture_at_the_end_of_its_range(&level, &class.burning[0], true);
    let column = placed_picture_box(manifest, &manifest.objects[channel], tall_state, tall_frame)
        .expect("its own states throw a column");
    let what_one_eruption_takes = |props: Tunables| -> f32 {
        let mut asked = only_this_class(&level, &[channel]);
        pose_it_at(&mut asked.burning[0], &manifest.objects[channel], tall_state, tall_frame);
        let mut lion = Lion::new((column.0 + column.2) * 0.5, column.3 - 7.0, props);
        lion.open_ride_in_air(&kit, None, &[]);
        lion.speed_across = 90.0;
        assert!(
            boxes_hit(lion_body(&level, &lion, None).expect("the ride's box"), column),
            "the ride stands in the column it is asked about"
        );
        let before = lion.energy();
        ask_this_class_of_ground_at(&level, &props, &mut lion, &mut asked.solid, &mut asked.burning);
        before - lion.energy()
    };
    assert_eq!(what_one_eruption_takes(code), 33.0, "the class's authored 33, at the code's own number");
    assert_eq!(what_one_eruption_takes(own), 16.0, "and half of it, to the even whole, at this level's");

    // THE CLOUDS: 184 PLACEMENTS AUTHORED `damage=100`, AND NO ASK AT
    // EITHER SCALE — scenery is scenery at any price.
    let (cloud_index, cloud) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "ZWIERZ" && rides_a_plane(&manifest.layers, object).is_some())
        .expect("RAN.01 places its cloud wall");
    let run = cloud.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it drifts");
    let sheet = manifest.sheets.iter().find(|s| s.name == cloud.anims[run].sheet).expect("the cloud sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(cloud)];
    let mut painted =
        Creature::from_placed(cloud_index, cloud, (rest.width as i32, rest.height as i32), own, None, None)
            .expect("the cloud is an actor");
    painted.sit_in_the_picture();
    assert_eq!(painted.attack_damage(), 0.0, "the level's read takes its ask away, at this level's scale as at any");

    // AND THE OTHER HALF OF THE SAME SECTION: WHAT THE SKY ANSWERS BACK.
    assert_eq!(
        own.balloon_energy, own.energy_at_start,
        "one of this level's balloons fills one whole run — the same amount on foot and aboard, `Lion::heal`"
    );
    assert_eq!(
        code.balloon_energy,
        crate::entities::BALLOON_ENERGY,
        "and every other level's fills the pickup path's 32"
    );
}

/// STAGE ONE OF THE SKY — the meet is answered back (the user,
/// 2026-12-07: "birds shouldnt block ballon, they have animation of
/// death after hit"). What being hit does to an animal is what ITS
/// OWN states say: RAN's `ptaki.des` members key `AC_ENEMY` to their
/// `A_DEAD` (the feather burst the `gptak_ra_uj03` sheet draws in
/// five rows of 350 ms) and write no reel at all, so the balloon
/// that paid for the blow ends the bird. The 184 clouds of
/// `chmury.des` write `transitions: []` — the level states nothing
/// happens to a cloud — so the same meet leaves a cloud hanging and
/// takes its authored 100 out of the one health and nothing else. Asked
/// on the shipped bundle: the bird, the cloud, and the ride's own
/// line, which no body moves.
#[test]
#[allow(clippy::too_many_lines)]
fn the_balloons_meet_ends_the_bird_whose_record_answers_being_hit_with_death() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, bird) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "GPTAK_RA")
        .expect("RAN.01 generates birds");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
    let sheet = manifest.sheets.iter().find(|s| s.name == bird.anims[run].sheet).expect("their flight sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let air = bird.bounds;
    let mut creatures = vec![
        Creature::from_placed(
            object_index,
            bird,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            air,
            None,
        )
        .expect("the generator's bird is an actor"),
    ];
    assert!(creatures[0].dies_when_met(), "its own states key being hit to its death");

    // The balloon, on its own line, with the bird in front of it.
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let mut lion = Lion::new(creatures[0].centre, creatures[0].foot_line, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let (before, authored) = (lion.energy(), bird.damage.unwrap_or(0) as f32);
    assert!(authored > 0.0, "the member states what its blow costs");

    let mut asked = false;
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    let his_box = |lion: &Lion| lion_body(&level, lion, None);
    for _ in 0..400 {
        {
            // The storm this run's sky runs, at the shipped numbers. A test that wants
            // a bolt at a moment of its own draws the gap on its own properties.
            let mut the_storm = crate::level_build::Storm::new(Some(0));
            let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
            let mut state = FightState {
                props: &Tunables::default(),
                creatures: &mut creatures,
                volcanoes: &mut [],
                lava: &mut [],
                lightning: &mut [],
                anchors: &mut [],
                drips: &mut [],
                terrain: None,
                camera: None,
                storm: &mut the_storm,
                view_left: 0.0,
                view_right: 0.0,
                painted_walls: &[],
                fight: None,
                active: &mut None,
                balloons: &mut balloons,
                surprises: &mut surprises,
                draw: &mut draw,
                powers: &mut powers,
                crowns: &mut crowns,
                inventory: &mut inventory,
                object_anims: &mut object_anims,
                hidden: &mut hidden,
                left_behind: &mut left_behind,
                level_change_asked: &mut asked,
                call_draw: &mut the_call_draw,
                crown_parts: &mut crown_parts,
                crown_won_at: &mut crown_won_at,
                phys_steps: 0,
                lives: &mut lives,
                checkpoint: &mut checkpoint,
                departure_ticks: 0,
                death_ticks: 0,
                sound: &quiet,
                level: &level,
                ride: None,
                mount: None,
                roof: &[],
                states_its_own_end: crate::level_build::states_its_own_end(manifest),
            };
            answer_the_balloon_meet(&mut lion, &mut state);
        }
        creatures[0].step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
        // No body moves a balloon the level drives — the same report:
        // "birds shouldnt block ballon". Asked with the ride's own
        // box, which is the whole balloon with the lion under it.
        let (before_centre, before_speed) = (lion.centre, lion.speed_across);
        push_lion_off_bodies(&mut lion, creatures.as_mut_slice(), &manifest.objects, THE_WHOLE_PICTURE, &his_box);
        assert_eq!(
            (lion.centre, lion.speed_across),
            (before_centre, before_speed),
            "a bird's body never shoves the ride off its line"
        );
        if creatures[0].phase() == Phase::Dying {
            break;
        }
    }
    let [creature] = creatures.as_slice() else { unreachable!("one bird was placed") };
    assert_eq!(creature.phase(), Phase::Dying, "the meet ends the bird, as its own record says");
    assert_eq!(
        bird.anims[creature.active_anim()].state,
        "A_DEAD",
        "and it plays the death its record carries, not the flight"
    );
    assert_ne!(
        bird.anims[creature.active_anim()].sheet,
        bird.anims[run].sheet,
        "the burst sheet, not the flight sheet"
    );
    assert!((before - lion.energy() - authored).abs() < 0.01, "the one health paid the authored {authored}");
    assert!(lion.riding(), "and the ride goes on: the bird was never a wall");
}

/// The other half of the same reading, and the one the user settled on
/// 2026-12-07 ("clouds never hurts"; of this level's first stage, "only
/// birds hurting"): the 184 pictures of `chmury.des` write no answer to
/// being met (`transitions: []` on every one of them) and the level rides
/// every one of them on `plan2`, a plane that scrolls at 70/70 while its
/// playing field — every bird, volcano and crown — rides `plan1` at
/// 100/100. A picture behind the sky the game is played in is part of the
/// picture: it is drawn at its plane's pace, it is left exactly where its
/// plane carries it, and its authored `damage=100` is asked of nobody.
/// One tick of the fight, for the two tests below that ask what the
/// LEVEL's own bodies do to a bird: the meets first, then the volcanoes —
/// the faces and the lava asked as the one class they are — then the
/// painted ground, in the order `step_fight` asks them, with the caller's
/// creatures and the caller's placement lists, and a lion nobody is
/// fighting.
fn asked_about_them(
    level: &LevelAssets,
    lion: &mut Lion,
    creatures: &mut Vec<Creature>,
    volcanoes: &mut [crate::level_build::Volcano],
    lava: &mut [crate::level_build::Volcano],
    walls: &[crate::layer_art::Wall],
) {
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures,
        volcanoes,
        lava,
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: walls,
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_meets_on_foot(lion, &mut state);
    answer_their_blows(lion, &mut state);
    answer_the_volcanoes(lion, &mut state);
    answer_the_painted_faces(lion, &mut state);
}

/// ONE PASS OF THE BALLOON LAW on this level's placements: the frame loop's
/// `answer_the_balloons`, with nothing else in the state — no animals, no
/// crowns, no volcano — so that what a meet does at a `BAL` is the only thing
/// the run can answer. Both halves of that law are asked through it:
/// `a_balloon_the_drive_reaches_fills_the_one_health_and_the_ride_flys_on` and
/// `a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`.
fn asked_about_a_balloon(lion: &mut Lion, props: &Tunables, balloons: &mut Vec<Balloon>, level: &LevelAssets) {
    let mut creatures = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props,
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_balloons(lion, &mut state);
}

/// THE LEVEL'S BALLOONS FILL WHAT THE RUN SPENDS (the user, 2026-12-07:
/// "balloons should restore hp"). A balloon's health IS its balloon: the
/// `BAL` placements RAN.01 hangs along its sky line are the one thing in
/// that stage that puts anything back, and the meet fills the one health —
/// the same number a blow in the sky or on the ground takes out
/// (2026-12-11: "balloon shell and lion shouldnt have separated hp"; what
/// this test used to compare, a ride's shell against his energy, is cited
/// at `config/levels.ron` and docs/JOURNAL.md and no longer exists). Asked
/// on the level's own placements: the first of them stands at (3 424,252),
/// the one the sky route flies into. THREE halves are pinned here that the
/// same change must not disturb: a balloon fills the SAME amount aboard
/// and on foot (2026-12-11, "one act, one amount" — the same words that
/// ended the full refill), a ride at a FULL bar leaves the balloon hanging
/// — it has endings of its own, a spent life and the level's edge — and a
/// lion ON FOOT is still healed the pickup path's +32, with the pop's
/// landing word raised, which is what that record writes for a lion who
/// has no ride for the word to end (no ride hears it: the half below). The
/// band's own half of this law — where the level has handed its
/// ride to the player's four keys and `ride_driven` answers `false` while
/// `ride_is_the_levels_own` does not — is
/// `a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`.
#[test]
fn a_balloon_the_drive_reaches_fills_the_one_health_and_the_ride_flys_on() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let props = Tunables::default();
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let mut balloons = crate::entities::level_balloons(&manifest.objects);
    assert!(!balloons.is_empty(), "RAN.01 hangs its own lifeline: {} `BAL` placements", balloons.len());
    let full = props.energy_at_start;
    let posts: Vec<(f32, f32)> = balloons.iter().map(|balloon| (balloon.centre, balloon.foot_line)).collect();
    let at_a_balloon = |index: usize| -> Lion {
        let mut lion = Lion::new(posts[index].0, posts[index].1, props);
        lion.open_ride_in_air(&kit, None, &[]);
        lion
    };
    // SPENT, THEN MET: the number goes back by the pickup path's amount and
    // the flight goes on. The blow is the volcano class's own 33.
    let mut lion = at_a_balloon(0);
    assert!(lion.ride_driven(), "the level opened this ride itself: it is the drive, not a crown's call");
    assert_eq!(lion.energy(), full, "and it starts at full");
    assert!(lion.hit_in_the_air(0.0, 33.0, 1), "a blow in the air pays the one health");
    let spent = lion.energy();
    assert!(spent < full, "and it is spent: {spent} of {full}");
    assert!(lion_body(&level, &lion, None).is_some(), "the drive's box is what meets the balloon");
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert_eq!(
        lion.energy(),
        spent + props.balloon_energy,
        "the balloon the ride reached fills by its own amount, no more"
    );
    assert!(balloons[0].popped.is_some(), "the balloon did its one act");
    assert!(
        balloons[0].pop_signals.is_empty(),
        "but the drive does not hear its landing word: the drive's endings are its own"
    );
    assert!(lion.riding(), "and the ride goes on");

    // ONE BALLOON, ONE AMOUNT (the user, 2026-12-11: "demage should be
    // tuned, currently lion almost not getting demage"). Aboard and on foot
    // are the same act on the same number: ask the same balloon of both
    // from the same amount spent and the number moved is the same number.
    // This is the whole of what makes the sky cost anything: at a full
    // refill one balloon was worth a whole ride.
    let mut aboard = at_a_balloon(0);
    assert!(aboard.hit_in_the_air(0.0, 66.0, 1), "two blows, for the numbers to tell apart");
    let short = aboard.energy();
    let mut afoot = Lion::new(balloons[0].centre, balloons[0].foot_line, props);
    let (walk, stand) =
        crate::playback::walked_and_standing(&manifest.animations).expect("RAN's lion spells his own ground states");
    afoot.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    afoot.set_energy(full - 66.0);
    for each in [&mut aboard, &mut afoot] {
        let mut its = crate::entities::level_balloons(&manifest.objects);
        asked_about_a_balloon(each, &props, &mut its, &level);
    }
    assert!(
        (aboard.energy() - short - props.balloon_energy).abs() < f32::EPSILON,
        "aboard: filled by {} of the one health",
        props.balloon_energy
    );
    assert_eq!(
        afoot.energy(),
        full - 66.0 + props.balloon_energy,
        "on foot: the same {} — one act, one amount",
        props.balloon_energy
    );
    assert!(aboard.energy() < full, "and the ride is still short: a sky's blows now add up across its whole length");

    // A FULL BAR, SAME LINE: the balloon is left hanging, for the next
    // pass — the pickup path's law, kept.
    let mut lion = at_a_balloon(1);
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert!(balloons[1].popped.is_none(), "a ride at a full bar takes nothing it does not need");

    // AND THE LION ON FOOT IS STILL HEALED AS THE PICKUP PATH SAYS, with
    // the pop's landing word raised: that is what the record writes, and on
    // foot there is no ride for the word to end.
    let mut lion = Lion::new(balloons[1].centre, balloons[1].foot_line, props);
    let (walk, stand) =
        crate::playback::walked_and_standing(&manifest.animations).expect("RAN's lion spells his own ground states");
    lion.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    lion.set_energy(50.0);
    assert!(!lion.riding(), "this is the lion on foot");
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert_eq!(lion.energy(), 50.0 + props.balloon_energy, "the balloon's own +32, as PR-536 reads it");
    assert!(balloons[1].popped.is_some(), "and on foot the meet does pop it");
    assert!(
        !balloons[1].pop_signals.is_empty(),
        "…with its `GEN` word raised, the record's own reading — and the only lion who hears it is one on foot"
    );
}

/// A HEALTH BALLOON IN THE SKY THE LEVEL HANDED TO HIS KEYS FILLS, AND THE
/// RIDE GOES ON (the user, 2026-12-09, at that same band: "when i want to
/// get baloon between erupting vulcanos lion go out from baloon", and the
/// next words named the act: "i pressing key down to fly in direction of
/// healt restore baloon, and after that lion go out"). Between the band's
/// two crowns the level keeps no pace and the balloon is the player's own
/// (`whose_hands_his_ride_is_in`, Passes BB/CC), so `Lion::ride_driven`
/// answers `false` there — and the balloon meet read exactly that, treating
/// his ride as one a CROWN had called: the health balloon he flew down to
/// popped, raised its `A_DEAD` landing word, and set him down in the middle
/// of the erupting volcanoes with the sky still under him. WHICH ride a
/// balloon may end is not WHO holds its keys this tick — it is whether the
/// LEVEL opened that ride in its own sky — `lion::Lion::ride_is_the_levels_own`
/// answers that for the ride's whole life, and it does not move at a crown. Pinned on the level's
/// own placement: RAN.01 hangs a `BAL` inside its band at (13 330,300),
/// between the two crowns at x=12 760 and x=16 100 that
/// `world::level_records::tests::the_volcano_band_is_fenced_by_the_crowns_at_its_ends`
/// pins off the shipped bundle. Two halves, the drive's law unchanged at the
/// new place: spent, the meet fills the one health and raises NO landing
/// word; at a full bar, that balloon is left hanging for the next pass.
#[test]
fn a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let props = Tunables::default();
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let full = props.energy_at_start;
    let (from, until) = (12_760.0, 16_100.0);
    let world_height = 400.0;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut balloons = crate::entities::level_balloons(&manifest.objects);
    let in_his_band = balloons
        .iter()
        .position(|balloon| balloon.centre > from && balloon.centre < until)
        .expect("RAN.01 hangs its own lifeline between its own volcanoes");

    // THE STATE THE WORD STOOD AT: the level opened this ride in its own sky,
    // and inside its band the player's four keys hold it — the caller says
    // both lines every tick, as the frame loop does.
    let post = (balloons[in_his_band].centre, balloons[in_his_band].foot_line);
    let at_the_bands_balloon = || -> Lion {
        let mut lion = Lion::new(post.0, post.1, props);
        lion.open_ride_in_air(&kit, None, &[]);
        for _ in 0..10 {
            lion.tell_of_his_free_flight(Some(from), Some(until));
            lion.step(&crate::lion::StepInput::default(), &terrain, 29_100.0);
        }
        lion
    };
    let mut lion = at_the_bands_balloon();
    assert!(
        lion.centre > from && lion.centre < until,
        "he stands in the level's own band of erupting volcanoes: {}",
        lion.centre
    );
    assert!(!lion.ride_driven(), "his keys hold this ride there — which is the half the meet read");
    assert!(
        lion.ride_is_the_levels_own(),
        "…and it is still the ride the LEVEL opened, which is the half it must read"
    );

    // SPENT, THEN MET: the balloon fills the one health by its own amount
    // and the flight goes on. The blow is this level's volcano class's own 33.
    assert_eq!(lion.energy(), full, "the ride opens at full");
    assert!(lion.hit_in_the_air(0.0, 33.0, 1), "a column of this level's own volcanoes spends the run");
    let spent = lion.energy();
    assert!(spent < full, "and it is spent: {spent} of {full}");
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert_eq!(
        lion.energy(),
        spent + props.balloon_energy,
        "the health balloon he pressed DOWN to filled by its own amount — the same amount it fills a lion on foot"
    );
    assert!(balloons[in_his_band].popped.is_some(), "the balloon did its one act");
    assert!(
        balloons[in_his_band].pop_signals.is_empty(),
        "…and raised no landing word: a drive the level opened ends at its own endings, in its own free sky too"
    );
    assert!(lion.riding(), "the lion is still in his balloon between the volcanoes — he does not go out of it");

    // A FULL BAR, SAME PLACE: the balloon is left hanging, exactly as the
    // drive's law says at every other x. Read off `ride_driven`, this
    // balloon of the band popped at a full bar — the same defect, the
    // other way round.
    let mut balloons = crate::entities::level_balloons(&manifest.objects);
    let mut lion = at_the_bands_balloon();
    assert_eq!(lion.energy(), full, "a ride at this balloon starts full");
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert!(
        balloons[in_his_band].popped.is_none(),
        "a ride at a full bar takes nothing it does not need, not even here"
    );
}

/// A HEALTH BALLOON A RIDE HE CALLED HIMSELF REACHES AT A FULL BAR STAYS
/// HANGING (the user, 2026-12-10: "health restoring baloon shouldnt react
/// when lion have full hp"). The two cases before it left one open: the
/// meet refused a drive at a full bar and a lion on foot at full energy,
/// but it still popped for a ride HIS OWN CROWN called — and that is the
/// ride he is in at the level's own crowns, so the balloon he flew into at
/// a full bar burst, filled nothing, and (its `A_DEAD` landing word is that
/// chain's only way out) set him down in the middle of the level's sky.
/// The law is one line for every meet now: a balloon is asked ONLY where it
/// has something to fill — the one health, on foot or in the air
/// (`Lion::heal` is that one path).
/// CITED, NOT DROPPED, the RAN.01 census answer 5: its reading ("a balloon
/// he reaches pops whatever his energy", `docs/engine-conventions.md`) was
/// kept because the chain was read to end only at that pop's word. The
/// second half below is what measured the other reading: the same balloon,
/// one blow apart, fills, does its act — and raises NO word,
/// because a health balloon ends no ride, not one the level opened and not
/// one his own crown called (the user, asked which of the two readings to
/// keep: "Never end the ride at a balloon"). The chain's endings are the
/// level's own, and they are pinned where they are written —
/// `lion::Lion::ask_to_be_set_down` at the plate its bird waits on, and the
/// crowns and the far face the accepted `ran-01-ride-edge` runs to.
#[test]
fn a_health_balloon_a_called_ride_reaches_at_a_full_bar_stays_hanging() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let props = Tunables::default();
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, 400.0);
    let full = props.energy_at_start;
    let mut balloons = crate::entities::level_balloons(&manifest.objects);
    // The band's own lifeline: the `BAL` the level hangs between its two
    // crowns, the same placement the word above stands at.
    let (from, until) = (12_760.0, 16_100.0);
    let in_his_band = balloons
        .iter()
        .position(|balloon| balloon.centre > from && balloon.centre < until)
        .expect("RAN.01 hangs its own lifeline between its own volcanoes");
    let (want_x, want_line) = (balloons[in_his_band].centre, balloons[in_his_band].foot_line);

    // THE STATE THE WORD STOOD AT: the chain his OWN turned crown opens,
    // run from the plate the level moors its balloon over — the level's own
    // records, and not `open_ride_in_air`, which is the drive.
    let parked = manifest
        .objects
        .iter()
        .position(|object| object.kind == "BAL_RAN")
        .expect("RAN.01 moors its own balloon over its own plate");
    let mount = object_picture_box(&level.manifest, &manifest.objects[parked]).expect("and its picture is placed");
    let mut lion = Lion::new(14_570.0, 339.0, props);
    for _ in 0..3 {
        lion.step(&crate::lion::StepInput::default(), &terrain, 29_100.0);
    }
    assert!(lion.grounded(), "he stands on the level's own ground");
    assert!(lion.call_balloon(&kit, mount, &[]), "the stand answers the crown he turned");
    let mut aboard = false;
    for _ in 0..4_000 {
        lion.step(&crate::lion::StepInput::default(), &terrain, 29_100.0);
        if matches!(lion.action(), lion::Action::BalloonFly) {
            aboard = true;
            break;
        }
    }
    assert!(aboard, "his own chain carries him aboard");
    assert!(lion.riding(), "he is in the balloon");
    assert!(
        !lion.ride_is_the_levels_own(),
        "…and it is a ride HIS CROWN called, not the one the level opened — the case the meet still answered"
    );
    assert_eq!(lion.energy(), full, "and every ride opens at the run's own full — that is the state the word stood at");

    // FLOWN TO THE BALLOON ON HIS OWN KEYS, THE WAY THE LEVEL'S SKY IS
    // STEERED, and asked there: nothing. The line comes first, then the
    // x: the flight asks one of its states per tick, as every key of this
    // game's does.
    let mut steps = 0;
    while ((lion.centre - want_x).abs() > 5.0 || (lion.foot_line - want_line).abs() > 2.0) && steps < 20_000 {
        let mut input = crate::lion::StepInput::default();
        if lion.foot_line > want_line + 2.0 {
            input.up = true;
        } else if lion.foot_line < want_line - 2.0 {
            input.down = true;
        } else if lion.centre > want_x {
            input.push = -1;
        } else {
            input.push = 1;
        }
        lion.step(&input, &terrain, 29_100.0);
        steps += 1;
    }
    assert!(
        steps < 20_000,
        "he reaches the level's health balloon at ({want_x},{want_line}): he stands at ({},{})",
        lion.centre,
        lion.foot_line
    );
    assert!(lion_body(&level, &lion, None).is_some(), "and his balloon's box is the one that meets it");
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert!(
        balloons[in_his_band].popped.is_none(),
        "at a full bar the balloon does not react — nothing is taken, nothing is filled, and no word is raised"
    );
    assert_eq!(lion.energy(), full, "…and the bar stands where it stood");
    assert!(lion.riding(), "…and the ride goes on");

    // THE SAME BALLOON, THE RUN HURT: its act, its fill — and NO landing
    // word. Refusing a meet never ended the chain, and neither does paying
    // one: a health balloon ends no ride, called or driven.
    assert!(lion.hit_in_the_air(0.0, 33.0, 1), "a column of this level's own volcanoes spends the run");
    let hurt = lion.energy();
    asked_about_a_balloon(&mut lion, &props, &mut balloons, &level);
    assert_eq!(
        lion.energy(),
        hurt + props.balloon_energy,
        "the balloon he needs fills by its own amount, the same amount it fills him on foot"
    );
    assert!(balloons[in_his_band].popped.is_some(), "and it does its one act");
    assert!(
        balloons[in_his_band].pop_signals.is_empty(),
        "…and raises no landing word at a ride his own crown called either: the ride keeps flying"
    );
    assert!(lion.riding(), "the ride is still under him — the leaving-balloon picture the word refuses is not asked");
}

/// A BIRD THE LION WALKS INTO IS ENDED, AND IT COSTS ITS RECORD'S BLOW
/// (the user, 2026-12-07: "bird on touch should die and give demage to
/// lion"). Under the balloon this meet is `answer_the_balloon_meet`;
/// against a lion on the ground it is `answer_the_meets_on_foot`, and it
/// pays the touch in the same breath, through `answer_blow` — the one
/// place a blow's window and budget live, so the animal's own gesture is
/// never a second price for one meeting. Nothing about the animal is
/// invented: the bird, its flight state, its sheet and its `damage=` are
/// the shipped bundle's, and no blow is asked of the lion.
#[test]
fn a_bird_the_lion_walks_into_is_ended_and_costs_its_records_blow() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let (object_index, bird) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "GPTAK_RA")
        .expect("RAN.01 generates birds");
    let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
    let sheet = manifest.sheets.iter().find(|s| s.name == bird.anims[run].sheet).expect("their flight sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(bird)];
    let mut creatures = vec![
        Creature::from_placed(
            object_index,
            bird,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            bird.bounds,
            None,
        )
        .expect("the generator's bird is an actor"),
    ];
    assert!(creatures[0].dies_when_met(), "its own states key being hit to its death");

    let mut lion = Lion::new(creatures[0].centre, creatures[0].foot_line, Tunables::default());
    // The body that meets the bird is the frame his own ground states
    // name — the words the load hands him, and no level spells them the
    // same way (RAN's lion writes `A_WALK_FWD`/`A_STAY` on `uj09`, and
    // it is `world.rs` that reads that pair and gives it to him). Asked
    // here so the test asks the engine's reading of the records.
    let (walk, stand) =
        crate::playback::walked_and_standing(&manifest.animations).expect("RAN's lion spells his own ground states");
    lion.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    assert!(lion_body(&level, &lion, None).is_some(), "his body is the frame those rows draw");
    let (energy, authored) = (lion.energy(), bird.damage.unwrap_or(0) as f32);
    assert!(authored > 0.0, "the member states what its blow costs");
    assert!(!lion.riding(), "this is the lion on foot");

    asked_about_them(&level, &mut lion, &mut creatures, &mut [], &mut [], &[]);
    let [creature] = creatures.as_slice() else { unreachable!("one bird was placed") };
    assert_eq!(creature.phase(), Phase::Dying, "the touch ends it, exactly as under the balloon");
    assert_eq!(lion.energy(), energy - authored, "and the lion pays what the member states its blow costs");
}

/// THE LEVEL'S ELEMENTS DO NOT BLOCK A BIRD (the user, 2026-12-07:
/// "birds shouldt block on elements, should penetrate"). The faces of the
/// level's ground — its volcano pictures and its painted first layer —
/// are asked of the LION's body, because they are the ground he stands or
/// flies on; an animal is never separated from them, and the sky route
/// crosses the whole volcano band with birds flying straight through it.
/// Pinned as a difference: a bird at the middle of every volcano picture
/// the level places, asked six hundred ticks with the level's real
/// placement lists and without them — byte-identical. The same pass moves
/// a lion who stands in one, which
/// `the_levels_volcanoes_are_faces_while_quiet_and_lava_while_they_erupt`
/// already pins.
#[test]
fn the_levels_elements_never_stop_a_bird_on_the_way() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let mut class = crate::level_build::the_volcanoes(manifest);
    let (object_index, member) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "GPTAK_RA")
        .expect("RAN.01 generates birds");
    let run = member.anims.iter().position(|anim| anim.state == "A_RUN").expect("and they fly");
    let sheet = manifest.sheets.iter().find(|s| s.name == member.anims[run].sheet).expect("their sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(member)];

    // A bird at the middle of each volcano picture the level stands — the
    // worst case for a bird that might be held out of one.
    let at_a_face = |index: usize| {
        let object = &manifest.objects[index];
        let frame = object.anims[0].timeline[0].0;
        placed_picture_box(manifest, object, 0, frame).expect("the sheet carries that frame")
    };
    let bird_at = |face: (f32, f32, f32, f32)| -> Creature {
        let mut bird = Creature::from_placed(
            object_index,
            member,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            member.bounds,
            None,
        )
        .expect("the generator's bird is an actor");
        bird.centre = (face.0 + face.2) * 0.5;
        bird.foot_line = (face.1 + face.3) * 0.5;
        assert!(boxes_hit(bird.body_box(), face), "the bird is placed inside the picture it is asked to fly through");
        bird
    };
    // A lion far away from all of them: he is not what is being asked.
    let mut walk = |with_faces: bool| -> Vec<(f32, f32, f32, f32)> {
        let mut flock = class
            .solid
            .iter()
            .chain(class.burning.iter())
            .map(|asked| bird_at(at_a_face(asked.object)))
            .collect::<Vec<_>>();
        let mut lion = Lion::new(-4_000.0, 100.0, Tunables::default());
        // His body has to be real for the question to mean anything: the
        // passes that read the level's faces read his box first, and the
        // words that draw it are his own records'.
        let (walk, stand) = crate::playback::walked_and_standing(&manifest.animations)
            .expect("RAN's lion spells his own ground states");
        lion.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
        assert!(lion_body(&level, &lion, None).is_some(), "the pass is not running against an empty box");
        for _ in 0..600 {
            if with_faces {
                asked_about_them(&level, &mut lion, &mut flock, &mut class.solid, &mut class.burning, &[]);
            } else {
                asked_about_them(&level, &mut lion, &mut flock, &mut [], &mut [], &[]);
            }
        }
        flock.iter().map(|bird| (bird.centre, bird.foot_line, bird.speed_across, bird.speed_down)).collect()
    };
    let (with, without) = (walk(true), walk(false));
    assert_eq!(with, without, "the level's faces, its lava and its gas moved not one of them");
    assert!(
        with.len() == class.solid.len() + class.burning.len() && !with.is_empty(),
        "every volcano picture the level places had a bird at its middle: {}",
        with.len()
    );
}

// A route, not a unit: its length is the measured flight the pin walks, and
// the same kind of test carries the same allowance in `ll_cook`'s schema test.
#[allow(clippy::too_many_lines)]
#[test]
fn a_cloud_the_balloon_meets_is_paint_and_takes_nothing() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (object_index, cloud) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "ZWIERZ")
        .expect("RAN.01 places its cloud wall");
    let run = cloud.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it drifts");
    let sheet = manifest.sheets.iter().find(|s| s.name == cloud.anims[run].sheet).expect("the cloud sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(cloud)];
    let mut creatures = vec![
        Creature::from_placed(
            object_index,
            cloud,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
            None,
        )
        .expect("the cloud is an actor"),
    ];
    // The record-level fact, and the one thing the level's own read does
    // with it (`level_build::actors` marks every placement that rides a
    // drifting plane, which is what this call stands for).
    assert!(rides_a_plane(&manifest.layers, cloud).is_some(), "the level rides its clouds on a parallax plane");
    assert_eq!(
        manifest
            .objects
            .iter()
            .filter(|o| o.kind == "ZWIERZ")
            .filter(|o| rides_a_plane(&manifest.layers, o).is_some())
            .count(),
        184,
        "all of `chmury.des`, and nothing else of this level"
    );
    creatures[0].sit_in_the_picture();
    assert!(!creatures[0].dies_when_met(), "no cloud record writes an answer to being hit");
    assert_eq!(creatures[0].attack_damage(), 0.0, "and its authored 100 is asked of nobody");
    assert!(!creatures[0].bites_on_contact(), "so it is not a body that bites when touched");

    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let mut lion = Lion::new(creatures[0].centre, creatures[0].foot_line, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let (before, authored) = (lion.energy(), cloud.damage.unwrap_or(0) as f32);
    assert!(authored > 0.0, "the record does write a number: {authored}");
    let mut asked = false;
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    for _ in 0..600 {
        {
            // The storm this run's sky runs, at the shipped numbers. A test that wants
            // a bolt at a moment of its own draws the gap on its own properties.
            let mut the_storm = crate::level_build::Storm::new(Some(0));
            let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
            let mut state = FightState {
                props: &Tunables::default(),
                creatures: &mut creatures,
                volcanoes: &mut [],
                lava: &mut [],
                lightning: &mut [],
                anchors: &mut [],
                drips: &mut [],
                terrain: None,
                camera: None,
                storm: &mut the_storm,
                view_left: 0.0,
                view_right: 0.0,
                painted_walls: &[],
                fight: None,
                active: &mut None,
                balloons: &mut balloons,
                surprises: &mut surprises,
                draw: &mut draw,
                powers: &mut powers,
                crowns: &mut crowns,
                inventory: &mut inventory,
                object_anims: &mut object_anims,
                hidden: &mut hidden,
                left_behind: &mut left_behind,
                level_change_asked: &mut asked,
                call_draw: &mut the_call_draw,
                crown_parts: &mut crown_parts,
                crown_won_at: &mut crown_won_at,
                phys_steps: 0,
                lives: &mut lives,
                checkpoint: &mut checkpoint,
                departure_ticks: 0,
                death_ticks: 0,
                sound: &quiet,
                level: &level,
                ride: None,
                mount: None,
                roof: &[],
                states_its_own_end: crate::level_build::states_its_own_end(manifest),
            };
            answer_the_balloon_meet(&mut lion, &mut state);
        }
        let [creature] = creatures.as_mut_slice() else { break };
        creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
    }
    let [creature] = creatures.as_slice() else { unreachable!("one cloud was placed") };
    assert_eq!(creature.phase(), Phase::Alive, "the cloud the balloon met is still standing where its plane put it");
    assert_eq!(lives, 5, "five seconds of flying through it costs nothing: paint is not a body");
    assert_eq!(lion.energy(), before, "the one health was never asked, let alone spent");
    assert!(lion.riding(), "and the ride goes on through the cloud wall it was flown into");
}

/// Stand a lion at one of the level's own crowns — the one the test
/// names by its record position — and ask the crown pass once, with the
/// animals the test names. Answers the part count, whether the crown
/// turned, and the spot it marked.
fn asked_at_the_crown(level: &LevelAssets, at_across: i32, at_line: i32) -> (u32, bool, (f32, f32)) {
    let props = Tunables::default();
    let mut crowns = crate::entities::level_crowns(&level.manifest.objects, &props);
    assert!(
        crowns.iter().any(|crown| (crown.centre, crown.foot_line) == (at_across as f32, at_line as f32)),
        "this level places a crown there"
    );
    // Stood UNDER it, on the ground its level lays there — a crown's
    // picture hangs above the floor its checkpoint belongs to, which is
    // how the accepted routes reach one. His body is the frame his own
    // ground states draw, exactly as the load resolves it.
    let mut lion = Lion::new(at_across as f32, at_line as f32 + 40.0, props);
    let (walk, stand) = crate::playback::walked_and_standing(&level.manifest.animations)
        .expect("this lion spells his own ground states");
    lion.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    let mut creatures = Vec::new();
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &props,
        creatures: &mut creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_crowns(&mut lion, &mut state);
    let turned = crowns
        .iter()
        .any(|crown| (crown.centre, crown.foot_line) == (at_across as f32, at_line as f32) && crown.turned);
    (crown_parts, turned, checkpoint)
}

/// THE STAGE'S END PAYS ITS PRIZE, NOT ITS CROWN'S MEET (RAN.01, the
/// user, 2026-12-08: "when boss fly out should appears crown but hud
/// element, it should appears after boss fight", with the level's own
/// cooked `hud/korona.png` pasted, and "boss fight mehanic is simpy, lion
/// must avoids bombs by some time and boss fly out"). The interface stands
/// the level's crown at the middle of the view, its just-recovered part
/// blinking, whenever the run holds a part — so the question is what
/// restores one, and this word answers: the bird flying himself out, after
/// the player has taken his bombs for `BOSS_FIGHT_SECONDS`. CITED, NOT
/// DROPPED: the word of 2026-12-08 that asked for that picture
/// ("meantime on center appears crown with blinking restored crown part")
/// was answered by the MEET of the arena's crown, because that reading
/// also hid the crown until the stage ended; the word that settled the
/// checkpoint's place settled the payment too — "checkpoint crown shouldnt
/// appears at the end of fight should be on beginig". So the meet now
/// marks its checkpoint and turns its crown and pays NOTHING (the second
/// half of this test, at both the arena's crown and the sky one, which is
/// what every crown of every other level here is); the level's own word
/// stays the only other thing that asks for a part — ZARIA.02's crocodile
/// writing `AC_SHOW_CROWN` on the first row of its `[A_DEAD]`.
#[test]
fn the_stage_of_the_levels_own_bird_pays_the_part_the_interface_shows() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let props = Tunables::default();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let mut bird = the_levels_own_bird(&level);
    assert!(
        bird.fight_waits(),
        "his leaf is a whole machine: a rest state whose K_GEN1 rises, flight states, and ways of leaving"
    );
    assert!(bird.start_his_fight(), "the engine opens his stage the way the ride's landing word does");
    assert!(bird.fighting() && !bird.leaving_his_fight(), "…and now his stage runs");

    let mut crowns = crate::entities::level_crowns(&manifest.objects, &props);
    let mut creatures = vec![bird];
    // A lion nowhere near the crown: the payment asked here is the
    // stage's end, and no meet is part of it.
    let mut lion = Lion::new(2_000.0, 156.0, props);
    let lion_position = (lion.centre, lion.foot_line);
    let mut ledger = CrownLedger::asked_at(400);
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut lion, &mut ledger, None, None);
    assert_eq!(ledger.parts, 0, "while his stage runs nothing has been won");
    assert_eq!(ledger.won_at, None, "…and no crown picture is armed at the level's own bird while his stage runs");
    let mut ticks = 0;
    while !creatures[0].leaving_his_fight() {
        creatures[0].step(PHYS_DT, &terrain, lion_position, LionStance::Standing, world_height);
        ticks += 1;
        assert!(ticks < 3_000, "his own records must bring him to his leaving states");
    }
    assert!(
        creatures[0].leaving_his_fight(),
        "the authored machine flies him out after {} s of his own rows",
        f64::from(ticks) as f32 * PHYS_DT
    );
    ledger.asked_at = 900;
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut lion, &mut ledger, None, None);
    assert_eq!(
        ledger.parts, 1,
        "the bird flying out restores one part of the level's crown — the picture the interface stands at the middle of the view"
    );
    assert_eq!(ledger.won_at, Some(900), "…and the win arms that picture on its own step");
    ledger.asked_at = 1_200;
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut lion, &mut ledger, None, None);
    assert_eq!(ledger.parts, 1, "…and once: one stage, one part");
    assert_eq!(ledger.won_at, Some(900), "…and one show: a later pass over the same stage re-arms nothing");
    assert_eq!((lion.centre, lion.foot_line), lion_position, "and none of it asked a thing of the lion");
}

/// THE LEDGER A TEST HOLDS while it asks the crown pass: the parts the run
/// has won, the step the last of them was won at, and the step its next ask
/// is made at. The engine keeps the first two as one ledger
/// (`World::crown_parts`, `World::crown_won_at`: the count is what the
/// interface draws, the step is what ends its picture), so a test holds them
/// the same way, and the third is the clock it asks at.
#[derive(Default)]
struct CrownLedger {
    parts: u32,
    won_at: Option<u64>,
    asked_at: u64,
}

impl CrownLedger {
    /// A fresh ledger for an ask made at `step`: nothing won, nothing armed.
    fn asked_at(step: u64) -> Self {
        Self { parts: 0, won_at: None, asked_at: step }
    }
}

/// Asks the crown pass with the crowns and animals the test holds; the
/// part count the run holds is the test's own and goes in and comes back
/// out. No balloon is in the ask, so the ride ask the pass can raise is
/// not part of these answers, and the lion is the test's own.
fn crown_pass_asked(
    level: &LevelAssets,
    crowns: &mut Vec<crate::entities::Crown>,
    creatures: &mut Vec<Creature>,
    lion: &mut Lion,
    ledger: &mut CrownLedger,
    ride: Option<&lion::BalloonRide>,
    mount: Option<usize>,
) {
    let (crown_parts, crown_won_at, step) = (&mut ledger.parts, &mut ledger.won_at, ledger.asked_at);
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    let props = Tunables::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &props,
        creatures,
        volcanoes: &mut [],
        lava: &mut [],
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts,
        crown_won_at,
        phys_steps: step,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride,
        mount,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_crowns(lion, &mut state);
}

/// The level's own bird — the animal whose leaf writes a fight of its own
/// — built as an actor from his own records, at the post his level placed
/// him on. Both of the two tests above the stage need him, and neither
/// invents a body: his sheet, his rest frame and the air his own script
/// flies in are the shipped bundle's.
fn the_levels_own_bird(level: &LevelAssets) -> Creature {
    let manifest = &level.manifest;
    let (_, member) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "SEP_RAN")
        .expect("RAN.01 places its own bird on its own plate");
    let rest_anim = member.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let sheet = manifest.sheets.iter().find(|s| s.name == member.anims[rest_anim].sheet).expect("his sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(member)];
    Creature::from_placed(
        manifest.objects.iter().position(|other| std::ptr::eq(other, member)).expect("the level placed him"),
        member,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        crate::level_build::the_air_the_level_authors(manifest),
        None,
    )
    .expect("the level's bird is an actor")
}

/// THE STAGE'S END RE-OPENS THE LEVEL'S OWN CHAIN (the thirty-first
/// word, 2026-12-08: "when boss fly out should appears crown but hud
/// element, lion should go back to baloon and continue track"). The crown
/// is met from the first frame and asks nothing while its stage runs; the
/// moment the stage has ended the SAME meet is the ask the level authored.
/// Two halves, asked at two places: stood EAST of the crown, where no box
/// of his meets its picture — the part is paid there, and NO chain opens,
/// because a chain standing open from the stage's end would take him
/// aboard from any ground in the level at any later moment. And AT the
/// crown: while the stage waits or runs the fight holds the ground, and
/// once it has ended the walk to his balloon opens.
#[test]
fn the_end_of_his_stage_asks_him_back_to_his_own_balloon() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let props = Tunables::default();
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let bird = the_levels_own_bird(&level);
    assert!(bird.fight_waits(), "his stage waits to be begun, as the ride's landing word is what begins it");
    let mut creatures = vec![bird];
    let mut crowns = crate::entities::level_crowns(&manifest.objects, &props);
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let mount = manifest
        .objects
        .iter()
        .position(|object| object.kind == "BAL_RAN")
        .expect("and its own balloon stands on the same plate");

    // Stood on the level's plate, east of the crown's picture, in his own
    // ground frame: nothing here meets the crown.
    let mut lion = Lion::new(14_700.0, 339.0, props);
    let (walk, stand) =
        crate::playback::walked_and_standing(&manifest.animations).expect("RAN's lion spells his own ground states");
    lion.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    for _ in 0..10 {
        lion.step(&lion::StepInput::default(), &terrain, manifest.level.world_size.width as f32);
    }
    assert!(lion.grounded(), "stood on the level's own plate, the only ground his chain answers from");
    let mut ledger = CrownLedger::asked_at(40);
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut lion, &mut ledger, Some(&kit), Some(mount));
    assert!(
        !matches!(lion.action(), lion::Action::BalloonWear),
        "while his stage waits nothing has ended, and no ride is asked: {:?}",
        lion.action()
    );
    assert_eq!(ledger.parts, 0, "…and no part is held, so nothing stands at the middle of the view");
    assert_eq!(ledger.won_at, None, "…and no show is armed");

    // AT the crown itself, with the stage only waiting: the checkpoint is
    // met and marked, and still no balloon is asked.
    let mut at_the_crown = Lion::new(14_520.0, 339.0, props);
    at_the_crown.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    for _ in 0..10 {
        at_the_crown.step(&lion::StepInput::default(), &terrain, manifest.level.world_size.width as f32);
    }
    assert!(at_the_crown.grounded(), "at the crown the level placed on that plate");
    ledger.asked_at = 60;
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut at_the_crown, &mut ledger, Some(&kit), Some(mount));
    assert!(crowns.iter().any(|crown| crown.centre == 14_520.0 && crown.turned), "the crown stood there and was met");
    assert_eq!(ledger.parts, 0, "…and the meet paid nothing: no part, no picture");
    assert_eq!(ledger.won_at, None, "…and armed no show");
    assert!(
        !matches!(at_the_crown.action(), lion::Action::BalloonWear),
        "…and the fight held the ground: no balloon at the set-down: {:?}",
        at_the_crown.action()
    );

    // His stage runs, and ends the way his own records end it.
    assert!(creatures[0].start_his_fight(), "the engine opens his stage as the ride's landing word does");
    let lion_position = (lion.centre, lion.foot_line);
    let mut ticks = 0;
    while !creatures[0].leaving_his_fight() {
        creatures[0].step(PHYS_DT, &terrain, lion_position, LionStance::Standing, world_height);
        ticks += 1;
        assert!(ticks < 3_000, "his own records must bring him to his leaving states");
    }
    ledger.asked_at = 900;
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut lion, &mut ledger, Some(&kit), Some(mount));
    assert_eq!(ledger.parts, 1, "the stage's END pays the part the interface stands at the middle of the view");
    assert_eq!(ledger.won_at, Some(900), "…and that one payment arms the picture, on the step it was made");
    assert!(
        !matches!(lion.action(), lion::Action::BalloonWear),
        "…and the paid part is not itself an ask: he stands east of the crown, where nothing meets it, \
         and no chain opens from any ground in the level: {:?}",
        lion.action()
    );
    // AT the crown, the stage over: the SAME meet is the level's own ask
    // again, and the chain that walks him to his balloon opens.
    let mut at_the_crown = Lion::new(14_520.0, 339.0, props);
    at_the_crown.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
    for _ in 0..10 {
        at_the_crown.step(&lion::StepInput::default(), &terrain, manifest.level.world_size.width as f32);
    }
    assert!(at_the_crown.grounded(), "back at the crown the level placed on that plate");
    ledger.asked_at = 2_000;
    crown_pass_asked(&level, &mut crowns, &mut creatures, &mut at_the_crown, &mut ledger, Some(&kit), Some(mount));
    assert!(
        matches!(at_the_crown.action(), lion::Action::BalloonWear),
        "the stage is over, so the meet asks his own record: the walk to his balloon and the track on: {:?}",
        at_the_crown.action()
    );
    assert_eq!(ledger.parts, 1, "…and one part, still: one stage, one part");
    assert_eq!(ledger.won_at, Some(900), "…and one show, armed once: the meet that asks the balloon re-arms nothing");
}

/// THE MEET MARKS ITS CHECKPOINT AND PAYS NOTHING — not even the arena's
/// own crown (the thirty-first word, above). Both of RAN.01's cases asked
/// the same way: stood UNDER the crown, on the ground its level lays
/// there, which is how the accepted routes reach one.
#[test]
fn the_crown_a_stage_waits_on_marks_its_spot_and_pays_nothing() {
    let ran = records_only("ran-01");
    let (parts, turned, marked) = asked_at_the_crown(&ran, 14_520, 300);
    assert!(turned, "the arena's own crown answers the meet by turning");
    assert_eq!(marked, (14_520.0, 300.0), "and marks its spot as the checkpoint it is");
    assert_eq!(parts, 0, "…and pays nothing: its stage's END is what restores a part");

    let (parts, turned, marked) = asked_at_the_crown(&ran, 12_760, 200);
    assert!(turned, "a crown that waits on nobody answers the meet the same way");
    assert_eq!(marked, (12_760.0, 200.0), "and marks its spot the same way");
    assert_eq!(parts, 0, "and restores nothing: its level's word is what asks for a part");
}
/// THE RED LAVA KEEPS ERUPTING WHILE IT WAITS TO BE TOUCHED (the user,
/// 2026-12-10: "red lava sometimes stucking without animation until
/// touch"). RAN.01's five channels of colourful `lawa` and nine
/// `gejzer`/`kamole` machines each write one state whose only way out is the
/// meeting — `[A_MIDDLE]` of `dngani_lawa`, eight rows at 500 ms, hand-ing
/// only `[A_RUN1]=K_GEN1` — and the cycle held that state's LAST row
/// indefinitely: a plume the balloon never reached stopped moving in the
/// middle of its eruption. The record's rows are an eruption; the row it
/// stops on is the artist's last picture, not a rest. Asked here on the
/// shipped records: the frames that appear while it waits, and the meeting
/// that still owns the way out.
#[test]
fn the_lava_that_waits_for_the_meeting_keeps_erupting() {
    let level = records_only("ran-01");
    let manifest = &level.manifest;
    let class = crate::level_build::the_volcanoes(manifest);
    let waits_for_the_meeting = |state: &ll_cook::manifest::ObjectAnim| {
        !state.transitions.is_empty() && state.transitions.iter().all(|(_, condition)| condition == "K_GEN1")
    };
    let index = manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(index, _)| class.burning.iter().any(|asked| asked.object == *index))
        .find(|(_, object)| {
            object.anims.iter().any(|anim| anim.sheet == "dngani_lawa")
                && object.anims.iter().any(waits_for_the_meeting)
        })
        .map(|(index, _)| index)
        .expect("the level's colourful lava waits on a touch");
    let object = &manifest.objects[index];
    let state = object.anims.iter().position(waits_for_the_meeting).expect("asked for it");
    let rows = &object.anims[state].timeline;
    let distinct = {
        let mut frames = rows.iter().map(|(frame, ..)| *frame).collect::<Vec<_>>();
        frames.sort_unstable();
        frames.dedup();
        frames.len()
    };
    assert!(
        rows.len() >= 8 && distinct >= 2,
        "the record's waiting state is a run of {} rows drawing {distinct} pictures, not one still frame",
        rows.len()
    );

    // Play the chain with nobody near it: it walks its timed edges, reaches
    // the state that waits, and keeps its rows moving.
    let mut asked = only_this_class(&level, &[index]);
    let kit = lion::load_balloon_ride(&manifest.animations).expect("RAN's lion states the ride");
    let mut lion = Lion::new(object.pos.left as f32 - 900.0, 252.0, Tunables::default());
    lion.open_ride_in_air(&kit, None, &[]);
    let mut while_it_waits: Vec<usize> = Vec::new();
    for _ in 0..1_400 {
        ask_this_class_of_ground(&level, &mut lion, &mut asked.solid, &mut asked.burning);
        if let Some((shown_state, frame, _)) = asked.burning[0].shown_picture(object)
            && shown_state == state
        {
            while_it_waits.push(frame);
        }
    }
    let held = {
        let mut seen = while_it_waits.clone();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    assert!(!while_it_waits.is_empty(), "the chain reaches the state that waits (it showed {held} frame)");
    let last_row = rows.last().expect("the record wrote rows").0;
    let reached_it = while_it_waits.iter().position(|frame| *frame == last_row);
    assert!(reached_it.is_some(), "and it runs the state's own rows to their end");
    let after = &while_it_waits[reached_it.expect("asked for it") + 1..];
    assert!(
        !after.is_empty() && after.iter().any(|frame| *frame != last_row),
        "the eruption comes round again instead of standing at its last picture: {} sightings after it",
        after.len()
    );
    assert!(
        after.contains(&rows[0].0),
        "…by playing its own rows from the top, the pictures the record drew ({})",
        rows[0].0
    );

    // The meeting still owns the way out, and takes it at once: that is the
    // record's `K_GEN1` edge, unchanged.
    let target = object.anims[state].transitions[0].0.clone();
    asked.burning[0].state = state;
    end_the_eruption_the_lion_ends(&mut asked.burning[0], object);
    assert_eq!(
        object.anims[asked.burning[0].state].state, target,
        "the touch ends the eruption it reaches, and that is the only way this state leaves"
    );
}

/// THE CENSUS THE ANCHORS' LOOP DEPENDS ON, as a pin: over every bundle this
/// repository carries, NO state of the class this physics clock runs — a
/// volcano's machine or its lava — names no way out at all. RAN.01 is the only
/// level with members of the class, nine machines and five channels of lava,
/// and every state of every one of them names an edge (measured 2026-12-13, the
/// day `the_state_loops_its_own_rows` was widened to loop the rows of a state
/// that names no edge at all — the shape ENA.03's `KOTWICA` swing writes). So
/// that second branch reaches the anchors and nothing else this clock runs: the
/// widening moves no volcano by one frame, and this says so.
#[test]
fn no_state_of_the_class_this_clock_runs_names_no_way_out_at_all() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut members = 0;
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        let class = crate::level_build::the_volcanoes(&manifest);
        for member in class.solid.iter().chain(class.burning.iter()) {
            let object = &manifest.objects[member.object];
            members += 1;
            for anim in &object.anims {
                assert!(
                    !anim.transitions.is_empty(),
                    "{}'s `{}` `{}` state names no way out at all: the loop law would run its rows",
                    dir.file_name().expect("a bundle name").to_string_lossy(),
                    object.kind,
                    anim.state
                );
            }
        }
    }
    assert_eq!(members, 14, "RAN.01's nine machines and five lava channels are the class, everywhere, measured");
}
