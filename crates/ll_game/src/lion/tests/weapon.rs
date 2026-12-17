//! The weapon poses a level's lion states write, the shot the gait
//! pressed on the tool key asks, and the picture that draw leaves.

use super::*;

// ── The weapon poses a level's lion states write ──────────────────────

/// A fire pose of the shape ENA.03's `LEW.MOV` writes — the words,
/// the hand-offs and the state-header sound row — at short rows so a
/// test can count them.
fn fire_state(name: &str, answers: &[(&str, &str)], rows: usize) -> StateTimeline {
    let mut state = swim_state(name, answers, rows);
    state.sound = Some((3, vec![0])); // ENA spells `sample=3 smpauto 0` on every pose
    state
}

/// ENA.03's five poses as his states write them, beside the family
/// they hang on: the water trio self-looping on the tool key and
/// cross-asking the vertical keys, each handing `AC_BREAK_NEXT` to
/// the gait; the walk pair raised by — and handing back to — the
/// walk and the idle, with no self-line of their own.
fn fire_family_states() -> Vec<StateTimeline> {
    let mut states = swim_family_states();
    states.extend([
        fire_state(
            "A_FIRE_FWD",
            &[
                ("A_FIRE_FWD", "K_FIRE,K_F1"),
                ("A_FIRE_UP", "K_FIRE,K_UP,K_F1"),
                ("A_FIRE_DN", "K_FIRE,K_DOWN,K_F1"),
                ("A_SWIM", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
            ],
            2,
        ),
        fire_state(
            "A_FIRE_UP",
            &[
                ("A_FIRE_UP", "K_FIRE,K_UP,K_F1"),
                ("A_FIRE_FWD", "K_FIRE,K_F1"),
                ("A_FIRE_DN", "K_FIRE,K_DOWN,K_F1"),
                ("A_SWIM", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
            ],
            2,
        ),
        fire_state(
            "A_FIRE_DN",
            &[
                ("A_FIRE_DN", "K_FIRE,K_DOWN,K_F1"),
                ("A_FIRE_FWD", "K_FIRE,K_F1"),
                ("A_FIRE_UP", "K_FIRE,K_UP,K_F1"),
                ("A_SWIM", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
            ],
            2,
        ),
        fire_state("A_FIRE_WALK1", &[("A_WALK", "AC_BREAK_NEXT"), ("A_HIT", "AC_ENEMY_ATC")], 4),
        fire_state("A_FIRE_WALK2", &[("A_IDLE", "AC_BREAK_NEXT"), ("A_HIT", "AC_ENEMY_ATC")], 4),
        // The raisers ENA spells: each raises its pose on exactly the
        // tool-key words.
        swim_state("A_WALK", &[("A_FIRE_WALK1", "K_FIRE,K_F1"), ("A_IDLE", "AC_BREAK_NEXT")], 2),
        swim_state("A_IDLE", &[("A_FIRE_WALK2", "K_FIRE,K_F1"), ("A_WALK", "AC_BREAK_NEXT")], 2),
    ]);
    states
}

/// The family is read by the ROLE its poses play — the tool-key raise
/// and the hand-back to the raiser — whole halves or not at all: the
/// trio names itself by its self-lines, the pair by mutual
/// sentences, and the ask is the states' own sound row. A pose that
/// does not hand back is no pose.
#[test]
fn the_weapon_poses_are_read_from_his_own_states_whole_or_not_at_all() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let walk = states.iter().find(|state| state.state == "A_WALK");
    let family = load_fire_family(&states, Some(&medium.swim), walk, &[], &Default::default())
        .expect("ENA's poses are read from his states");
    for (pose, named) in [
        (&family.fwd, "A_FIRE_FWD"),
        (&family.up, "A_FIRE_UP"),
        (&family.dn, "A_FIRE_DN"),
        (&family.walk, "A_FIRE_WALK1"),
        (&family.stand, "A_FIRE_WALK2"),
    ] {
        assert_eq!(
            pose.as_ref().map(|state| state.state.as_str()),
            Some(named),
            "the trio names itself by its self-line and the pair by its raiser"
        );
    }
    // Two 100 ms rows are twenty-four ticks of the art clock, four are
    // forty-eight — the pose and its picture end together, like every
    // pure-art state here.
    assert_eq!(family.cycle_ticks, [24, 24, 24, 48, 48]);
    assert_eq!(family.sound_sample, Some(3), "the shot's sound is the state header's `sample=` word");
    assert!(
        family.shot_ticks.iter().any(|ticks| !ticks.is_empty())
            && family.shot_ticks.iter().flatten().all(|tick| *tick == 0),
        "a pose that writes no wind-up asks at its own `smpauto` rows — every row here is one tempo, so row 0"
    );

    // Half the family by half the records: with no gait anchored, the
    // water trio is read by nobody; with no hand-backs, a tool-key
    // state is just a state.
    let no_gait =
        load_fire_family(&states, None, walk, &[], &Default::default()).expect("the ground pair stands on its own");
    assert!(no_gait.fwd.is_none() && no_gait.up.is_none() && no_gait.dn.is_none(), "no gait, no water half");
    assert!(no_gait.walk.is_some() && no_gait.stand.is_some(), "the pair is told by its raisers, not by the medium");
    let mut no_handback = states.clone();
    for state in &mut no_handback {
        if state.state.starts_with("A_FIRE") {
            state.transitions.retain(|(_, _, word)| word != "AC_BREAK_NEXT");
        }
    }
    assert!(
        load_fire_family(&no_handback, Some(&medium.swim), walk, &[], &Default::default()).is_none(),
        "a tool-key state that hands nothing back is no weapon pose"
    );
    // The measured boundary (LONA.05's `[A_RZUT_S]`): raise on the
    // exact tool-key words, hand-back to the raiser, and NO ask row
    // — the throw it winds up is `[A_RZUT]`'s, an ask its own law
    // already runs. Strip every pose's sound row and no family
    // stands: the ask of the shot is part of the role.
    let mut no_ask = states.clone();
    for state in &mut no_ask {
        state.sound = None;
    }
    assert!(
        load_fire_family(&no_ask, Some(&medium.swim), walk, &[], &Default::default()).is_none(),
        "a wind-up that asks no shot is not a weapon pose — `A_RZUT_S` cited"
    );
}

/// THE POSE WINDS UP, THEN THROWS (2026-12-17, docs/JOURNAL.md: at the window
/// the bolt appeared before the picture threw its tool). A pose whose records
/// hold its leading rows at a longer
/// tempo than its cycle rows winds the tool up, and its moment — the bolt and
/// its sound, which the records keep as one moment — is the FIRST FULL-TEMPO
/// ROW: nothing is asked during the wind-up, and the row the picture reaches
/// its tool out asks the shot. A pose that writes one tempo throughout keeps
/// its `smpauto` ask, its record untouched. CITED, NOT KEPT: the fixture
/// poses' own `smpauto 0` words put this fixture's wind-up pose's moment at
/// its row 0 — the reading the owner refused at the picture.
#[test]
fn the_pose_asks_its_shot_at_the_end_of_its_own_windup() {
    let mut states = fire_family_states();
    for state in &mut states {
        if state.state == "A_FIRE_FWD" {
            // ENA's tempo shape, at this fixture's row count: three 120 ms
            // wind-up holds, then 100 ms cycle rows.
            state.timeline = vec![(0, 120), (1, 120), (2, 120), (3, 100), (4, 100), (5, 100)];
        }
    }
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    assert_eq!(
        family.shot_ticks[0],
        vec![43],
        "the shot is asked at the first full-tempo row: 360 ms of wind-up is 43 of the engine's ticks"
    );
    assert_eq!(family.shot_ticks[1], vec![0], "a pose writing no wind-up keeps its record's ask row");

    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    let mut first_ask = None;
    for tick in 0..60 {
        let input = if tick == 0 {
            StepInput { use_pressed: true, use_held: true, ..StepInput::default() }
        } else {
            StepInput { use_held: true, ..StepInput::default() }
        };
        lion.step(&input, &water, 4000.0);
        if first_ask.is_none() && lion.take_shot_ask().is_some() {
            first_ask = Some(tick);
        }
    }
    assert_eq!(first_ask, Some(43), "the wind-up asks no bolt: the picture throws, and the row that throws asks");
}

/// The census, as a pin: over every bundle this repository carries,
/// ENA.03 is the only lion whose states write weapon poses — and the
/// family it reads is the states the census names (measured 2026-12-12,
/// at the v0.4 order, beside the medium pin above).
#[test]
fn only_enas_lion_writes_weapon_poses_on_the_tool_key() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_poses = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        let medium = load_swim_medium(&manifest.animations);
        let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
        if let Some(family) = load_fire_family(
            &manifest.animations,
            medium.as_ref().map(|loaded| &loaded.swim),
            walk,
            &manifest.sheets,
            &Default::default(),
        ) {
            with_poses.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
            for (pose, named) in [
                (&family.fwd, "A_FIRE_FWD"),
                (&family.up, "A_FIRE_UP"),
                (&family.dn, "A_FIRE_DN"),
                (&family.walk, "A_FIRE_WALK1"),
                (&family.stand, "A_FIRE_WALK2"),
            ] {
                assert_eq!(
                    pose.as_ref().map(|state| state.state.as_str()),
                    Some(named),
                    "the role-read family is the states the census names"
                );
            }
            assert_eq!(family.sound_sample, Some(3), "and their ask is `harpun.wav` — the level's sounds index 3");
            // THE SLOT IS IN THE SENTENCE: every one of these pose lines
            // also names a belt frame (`K_FIRE,K_F1` on all twenty of
            // ENA's rows, measured 2026-12-14), and the frame it names
            // is the first. That is the ask `fire::FireFamily::slots`
            // carries to `step_firing`, where the second slot's key is
            // refused the weapon — the level's reins, and their thing is
            // the mount (`the_mount_answers_the_reins_at_the_mark…`).
            assert_eq!(family.slots, [Some(0); 5], "the weapon is the first frame's gesture in this level");
            // THE MOMENT IS THE WIND-UP'S END (2026-12-17): the water trio
            // writes 120 ms wind-up holds before its 100 ms cycle rows —
            // 360, 840 and 720 ms to their first full-tempo rows, 43, 101
            // and 86 ticks — and the picture throws exactly at those rows
            // (measured at the sheets: maximum reach along the facing, the
            // tip thrust 84 px high, the tool thrown down-forward). The
            // ground pair writes one tempo and keeps its `smpauto` row.
            assert_eq!(
                family.shot_ticks,
                [vec![43], vec![101], vec![86], vec![0], vec![0]],
                "the shot is asked at the first full-tempo row of the pose's own clock"
            );
            for (which, named) in
                [(0usize, "A_FIRE_FWD"), (1, "A_FIRE_UP"), (2, "A_FIRE_DN"), (3, "A_FIRE_WALK1"), (4, "A_FIRE_WALK2")]
            {
                assert!(
                    family.muzzles[which].is_some(),
                    "and a bundle that states {named} bakes the art its muzzle is measured from"
                );
            }
        }
    }
    assert_eq!(with_poses, ["ena-03"], "ENA.03's states are the only ones that name a tool key");
}

/// A press of the tool key of the gait runs `[A_FIRE_FWD]` and its
/// first row asks the shot on the tick the pose starts — the shot,
/// and the sound the state header names with it. The pose is a
/// picture over the gait: the body's energy is untouched (the
/// DRECT dive-cost law stays the pool's own — the medium asks it of
/// no gait, and a pose even less so).
///
/// THE SLOT IS IN THE ASK: the records raise every one of these poses
/// `K_FIRE,K_F1` — the key AND the belt's first frame — so the test
/// says what the caller says every tick (`step_bodies` →
/// `Lion::tell_of_his_tool`): his hand holds the thing that frame
/// paints. The companion pin below asks the same key of the level's
/// second slot.
#[test]
fn the_gait_pressed_on_the_tool_key_runs_its_pose_and_asks_its_shot() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let family = load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default())
        .expect("the water half reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    let energy = lion.energy();
    lion.step(&press, &water, 4000.0);
    assert!(matches!(lion.action(), Action::FireFwd), "the tool key asked of the gait runs `[A_FIRE_FWD]`");
    let ask = lion.take_shot_ask().expect("its first row asks the shot on the start tick");
    assert_eq!(ask.axis, ShotAxis::Across(lion.facing), "the pose's name: the shot goes the way he faces");
    assert_eq!(ask.sound_sample, Some(3), "the shot and its sound are one moment, the record's own");
    assert_eq!(lion.energy(), energy, "a pose is a picture and an ask — the body pays nothing");

    // THE TOOL KEY AND A STEERER ASK THE POSE THAT STEER NAMES
    // (2026-12-14, item 3 of the owner's second list: *"the lion should
    // tilt… and projectile should follow direction of tilt"*). CITED, NOT
    // DROPPED: this block asserted the opposite for one day — the law
    // "THE STEERERS DO NOT AIM THE WEAPON" of 2026-12-13, reversed at
    // `lion::fire::water_pose` by his own later word. Both orders of the
    // ask answer: the press itself, and a steerer that falls in during a
    // running cycle, which is the records' own self-line chain.
    let aimed_medium = load_swim_medium(&states).expect("the medium, once more");
    let aimed_family = load_fire_family(&states, Some(&aimed_medium.swim), None, &[], &Default::default())
        .expect("the water half, once more");
    let mut aimed = Lion::new(1_000.0, 500.0, Tunables::default());
    aimed.set_swim_medium(aimed_medium);
    aimed.set_fire_family(aimed_family.clone());
    aimed.tell_of_his_tool(Some(ItemKind::Machete));
    aimed.step(&StepInput { use_pressed: true, use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    assert!(
        matches!(aimed.action(), Action::FireUp),
        "the tool key with Up held runs `[A_FIRE_UP]`, not the forward pose"
    );
    let up_ask = aimed.take_shot_ask().expect("its first row asks its shot on its start tick");
    assert_eq!(
        up_ask.axis,
        ShotAxis::Up(aimed.facing),
        "and the bolt flies the tilt the pose names, along the facing it holds"
    );
    assert_eq!(up_ask.sound_sample, Some(3), "the same `sample=3` row the forward pose asks — the record's own");
    aimed.step(&StepInput { use_held: true, down: true, ..StepInput::default() }, &water, 4000.0);
    let mut carried_ask = false;
    for _ in 0..30 {
        aimed.step(&StepInput { use_held: true, down: true, ..StepInput::default() }, &water, 4000.0);
        if let Some(ask) = aimed.take_shot_ask() {
            assert_eq!(
                ask.axis,
                ShotAxis::Down(aimed.facing),
                "a steerer held mid-cycle carries the pose to `[A_FIRE_DN]`, records' chain"
            );
            carried_ask = true;
            break;
        }
    }
    assert!(
        carried_ask,
        "the carried pose asks its own row zero again — the records' chain is a real cycle, not a still frame"
    );
    assert!(matches!(aimed.action(), Action::FireDown), "…and the body is under that pose now");

    // THE STEERING IS NOT THE POSE'S, MEASURED: the same held Up key
    // that aimed the weapon goes on steering the body while the pose
    // runs, because the pose is a picture over the gait and its physics
    // pair IS the gait's. Forty ticks, side by side, one with the pose
    // asked and one bare.
    let mut bare = Lion::new(1_000.0, 500.0, Tunables::default());
    bare.set_swim_medium(load_swim_medium(&states).expect("the medium, and again"));
    let mut posed = Lion::new(1_000.0, 500.0, Tunables::default());
    posed.set_swim_medium(load_swim_medium(&states).expect("…again"));
    posed.set_fire_family(aimed_family);
    posed.tell_of_his_tool(Some(ItemKind::Machete));
    posed.step(&StepInput { use_pressed: true, use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    for _ in 0..40 {
        bare.step(&StepInput { up: true, ..StepInput::default() }, &water, 4000.0);
        posed.step(&StepInput { use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    }
    assert!(matches!(posed.action(), Action::FireUp), "the pose is still running at the end of it");
    assert!(
        (posed.centre - bare.centre).abs() < 1.0 && (posed.foot_line - bare.foot_line).abs() < 1.0,
        "aiming the weapon moves him not one px differently from the gait alone: ({:.1},{:.1}) vs ({:.1},{:.1})",
        posed.centre,
        posed.foot_line,
        bare.centre,
        bare.foot_line
    );

    // The self-line: while the tool key stays down the pose's cycle
    // runs again, and its row zero asks again. Count the asks across
    // two whole cycles.
    let mut asked = 0;
    for _ in 0..60 {
        lion.step(&StepInput { use_held: true, ..StepInput::default() }, &water, 4000.0);
        if lion.take_shot_ask().is_some() {
            asked += 1;
        }
    }
    assert!(asked >= 2, "the held key re-loops the cycle and asks each row zero again: {asked} asks");
    assert!(
        matches!(lion.action(), Action::FireFwd),
        "and with no steerer held the gait stays the body under the forward pose all along"
    );
}

/// THE SLOT IN HAND IS IN THE ASK (the owner, 2026-12-14, asked what
/// the belt's second slot is for: *"when is selected harpoon x should
/// invoke shot, if is selected reins x on seahorse should start
/// animation"*). Every one of these poses is raised `K_FIRE,K_F1` —
/// the key AND the belt's first frame — so the tool key of the level's
/// SECOND slot asks nothing of the weapon: no pose, no bolt, and the
/// gait or the ground state runs on as if the key had never been
/// touched. Tab back to the frame the records name and the same press
/// works. CITED, NOT DROPPED: the engine read the `K_F1` half as a
/// description of the role and asked only the key, so the harpoon
/// answered whatever the belt happened to be showing — the same rule
/// a wind-up (`world::wind_ups`, keyed by the held kind) and a blow
/// (`combat`, asked of `Inventory::selected`) already followed.
#[test]
fn the_tool_key_of_the_second_slot_asks_nothing_of_the_weapon() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let walk = states.iter().find(|state| state.state == "A_WALK");
    let family =
        load_fire_family(&states, Some(&medium.swim), walk, &[], &Default::default()).expect("both halves read whole");
    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };

    // In the water, where the gait is the body and the pose its picture.
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    lion.set_fire_family(family.clone());
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    for _ in 0..30 {
        lion.step(&StepInput { up: true, ..StepInput::default() }, &water, 4000.0);
    }
    assert!(lion.swimming.is_some(), "the gait is running, as it is in ENA.03");
    lion.step(&press, &water, 4000.0);
    assert!(
        !matches!(
            lion.action(),
            Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand
        ),
        "the reins in his hand: the tool key asks no pose"
    );
    assert!(lion.take_shot_ask().is_none(), "and asks no bolt");
    assert!(lion.swimming.is_some(), "the gait runs on, untouched");
    // The other frame of the same belt, one press of the equipment key
    // away, answers the same press whole.
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    lion.step(&press, &water, 4000.0);
    assert!(matches!(lion.action(), Action::FireFwd), "the frame the records name: the pose runs");
    assert!(lion.take_shot_ask().is_some(), "and its first row asks the shot");

    // On the ground the same rule: the walk's and the stand's poses
    // belong to that frame too.
    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(4000, 600)]], 4000.0);
    let mut on_shore = Lion::new(1000.0, 600.0, Tunables::default());
    on_shore.set_fire_family(family);
    on_shore.tell_of_his_tool(Some(ItemKind::Reins));
    for _ in 0..3 {
        on_shore.step(&StepInput::default(), &ground, 4000.0);
    }
    assert!(on_shore.grounded(), "a standing body");
    on_shore.step(&press, &ground, 4000.0);
    assert!(
        !matches!(on_shore.action(), Action::FireWalk | Action::FireStand),
        "and on the ground the second slot asks no pose either"
    );
    on_shore.tell_of_his_tool(Some(ItemKind::Machete));
    on_shore.step(&press, &ground, 4000.0);
    assert!(matches!(on_shore.action(), Action::FireStand), "the first frame's key raises the stand's pose");
}

/// The ground pair: the walk raises its pose and the idle raises its,
/// each asking its shot once — they write NO self-line, so a held
/// key is one shot, and the pose ends with its rows. The pose only
/// starts from those states: no air state of this lion names a tool
/// key, so a pressed key in the air asks nothing (cited, not
/// dropped: the absence is in every one of his state lists).
#[test]
fn the_walk_and_the_idle_raise_their_poses_once_and_the_air_raises_none() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let walk = states.iter().find(|state| state.state == "A_WALK");
    let family =
        load_fire_family(&states, Some(&medium.swim), walk, &[], &Default::default()).expect("both halves read whole");

    let ground = Terrain::from_polylines(&[vec![pt(0, 600), pt(4000, 600)]], 4000.0);
    let mut lion = Lion::new(1000.0, 600.0, Tunables::default());
    lion.set_fire_family(family.clone());
    // The slot the records raise these poses with (`K_FIRE,K_F1`) —
    // said as the caller says it, so what is refused below is refused
    // for the body's state and not for the hand.
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    for _ in 0..3 {
        // Settle: the poseable state is the ground state the records
        // raise poses from, and a body is in it only once a floor
        // holds it.
        lion.step(&StepInput::default(), &ground, 4000.0);
    }
    assert!(lion.grounded(), "the press comes from a standing body");

    // Standing: the idle's pose.
    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    lion.step(&press, &ground, 4000.0);
    assert!(matches!(lion.action(), Action::FireStand), "the idle raises `[A_FIRE_WALK2]`");
    assert_eq!(lion.take_shot_ask().map(|ask| ask.axis), Some(ShotAxis::Across(Facing::Right)));

    // One shot: four 100 ms rows and no self-line — run past them all
    // with the key held and count the asks.
    let mut asked = 0;
    for _ in 0..60 {
        lion.step(&StepInput { use_held: true, ..StepInput::default() }, &ground, 4000.0);
        if lion.take_shot_ask().is_some() {
            asked += 1;
        }
    }
    assert_eq!(asked, 0, "the walk pair writes no self-line: one press, one shot");
    assert!(!matches!(lion.action(), Action::FireWalk | Action::FireStand), "and the pose ends when its rows end");

    // Walking: the walk's pose, chosen off the body's own state.
    for _ in 0..8 {
        lion.step(&StepInput { dir: 1, push: 1, ..StepInput::default() }, &ground, 4000.0);
    }
    assert!(lion.speed_across.abs() > lion.props.walk_eps, "the body IS walking");
    lion.step(&press, &ground, 4000.0);
    assert!(matches!(lion.action(), Action::FireWalk), "the walk raises `[A_FIRE_WALK1]`, the idle raises its twin");

    // The air: no state of this lion raises a pose off the air, so a
    // pressed key there asks nothing.
    let mut air = Lion::new(1000.0, 300.0, Tunables::default());
    air.set_fire_family(family);
    air.tell_of_his_tool(Some(ItemKind::Machete));
    air.step(&press, &ground, 4000.0); // launched off nothing: `Lion::new` stands in the air
    assert!(
        !matches!(
            air.action(),
            Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand
        ),
        "no air pose — the records raise none"
    );
    assert!(air.take_shot_ask().is_none(), "and nothing is asked of it");
}

/// THE POINT, SCANNED BY THIS TEST. The same reading the load runs — the
/// outermost inked column of the frame, on the middle line of the ink in its
/// last three columns — written out again here so the pin asks the READING and
/// not the code's numbers: a change to `lion::fire::the_tools_point` that
/// moves a muzzle moves this loop's answer too, and the two must agree. The
/// ink cutoff is the one the load reads art at, copied rather than imported
/// because a pin that borrows the code's constant cannot catch it moving.
fn the_point_this_test_draws(cell: &ll_format::manifest::SpriteFrame, picture: &image::RgbaImage) -> (f32, f32) {
    let inked = |column: u32| {
        (cell.top..cell.top + cell.height)
            .filter(|row| picture.get_pixel(column, *row).0[3] >= 40)
            .collect::<Vec<u32>>()
    };
    let edge = (cell.left..cell.left + cell.width)
        .rev()
        .find(|column| !inked(*column).is_empty())
        .expect("the pose's frame draws something");
    let band: Vec<u32> = (cell.left.max(edge.saturating_sub(2))..=edge).flat_map(inked).collect();
    (
        (i64::from(edge) + 1 - i64::from(cell.left) - i64::from(cell.anchor.left)) as f32,
        -((i64::from(*band.iter().min().expect("the point's band has ink"))
            + i64::from(*band.iter().max().expect("the point's band has ink"))
            + 1
            - 2 * i64::from(cell.top)
            - 2 * i64::from(cell.anchor.top)) as f32
            / 2.0),
    )
}

/// THE POINT, SCANNED BY THIS TEST. The same reading the load runs — the
/// extreme of the frame's drawn harpoon-tip ink along the line the shot
/// flies — written out again here so the pin asks the READING and not the
/// code's numbers: a change to `lion::fire::the_tools_tip_point` that
/// moves a muzzle moves this loop's answer too, and the two must agree.
/// The ink cutoffs are the ones the load reads art at, copied rather than
/// imported because a pin that borrows the code's constants cannot catch
/// them moving. `aimed`: +1 for the line up-forward, −1 down-forward,
/// 0 level along the facing — the lines the poses' art holds its tool at.
fn the_tip_this_test_draws(
    cell: &ll_format::manifest::SpriteFrame,
    picture: &image::RgbaImage,
    aimed: i32,
) -> (f32, f32) {
    let tip = |column: u32, row: u32| {
        let ink = picture.get_pixel(column, row).0;
        ink[3] >= 40 && ink[0] >= 120 && ink[1] <= 45 && ink[2] <= 45 && i16::from(ink[0]) - i16::from(ink[1]) >= 100
    };
    let reach = |column: u32, row: u32| {
        (i64::from(column) - i64::from(cell.left)) as f64
            + f64::from(aimed) * (i64::from(cell.anchor.top) - i64::from(row)) as f64
    };
    let mut best = f64::NEG_INFINITY;
    let mut edge = 0u32;
    for column in cell.left..cell.left + cell.width {
        for row in cell.top..cell.top + cell.height {
            if tip(column, row) && reach(column, row) > best {
                best = reach(column, row);
                edge = column;
            }
        }
    }
    assert!(best.is_finite(), "the throw-row frame draws its tool's red tip");
    let band: Vec<u32> = (cell.top..cell.top + cell.height).filter(|row| tip(edge, *row)).collect();
    let (top, lowest) =
        (*band.iter().min().expect("the tip's band has ink"), *band.iter().max().expect("the tip's band has ink"));
    (
        (i64::from(edge) + 1 - i64::from(cell.left) - i64::from(cell.anchor.left)) as f32,
        match aimed {
            1 => (i64::from(cell.anchor.top) - i64::from(top)) as f32,
            -1 => (i64::from(cell.anchor.top) - i64::from(lowest) - 1) as f32,
            _ => {
                -((i64::from(top) + i64::from(lowest) + 1 - 2 * i64::from(cell.top) - 2 * i64::from(cell.anchor.top))
                    as f32
                    / 2.0)
            }
        },
    )
}

/// THE MUZZLE IS THE TOOL'S OWN POINT IN THE PICTURE (2026-12-14, the
/// owner's ENA.03 list, item 3: the bolt appeared too high and had to leave
/// from the drawn harpoon tip, docs/JOURNAL.md; carried to the throw row and
/// to the drawn tip on 2026-12-17 — the projectile's start stands where the
/// tool its pose holds actually ends). The law this refines is the
/// one that answered for the picture over the body a day earlier:
/// the launch used to stand at `BODY_HALF` and `BODY_TOP / 2` — the body's
/// numbers — so a bolt appeared out of the lion's middle instead of out of
/// the harpoon his pose is holding. That answer stands, and its reading of
/// the frame's box and `source_anchor` is what a picture with no ink to
/// read still gets ([`MuzzleRead::PicturesBox`], walked last below); what
/// changed is that where the ink CAN be read, the point is the tool's own
/// drawn tip — the same off-the-art reading `wall_art`, `plant_art` and
/// `layer_art` run.
///
/// Every number here is read off the bundle in this test, none is typed:
/// the row is the pose's THROW row — the wind-up rows held slower than the
/// cycle end where the picture reaches its tool out (rows 3, 7 and 6 of
/// the water poses, measured at these records 2026-12-17; the walked pair
/// holds one tempo throughout and asks at its `smpauto` row 0, whose frame
/// 10 of `0023` the draw stands) — and the row's frame indexes the state's
/// own sheet. The expected point is scanned from the decoded PNG by this
/// test's own loop, so the pin asks the READING and not a copy of the
/// code's numbers.
#[test]
fn the_bolt_leaves_the_picture_the_pose_draws() {
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("the water's own gait reads whole");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
    // The pictures, decoded the way the level's load decodes them: the
    // same census words choose what is opened as choose what is measured
    // (`assets::read_weapon_pictures`, `lion::fire::states_the_tool_key_reaches`).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let pictures = crate::assets::read_weapon_pictures(&manifest, &dir);
    assert!(!pictures.is_empty(), "ENA's lion writes the tool key, so the load decodes his poses' art");
    let family = load_fire_family(&manifest.animations, Some(&medium.swim), walk, &manifest.sheets, &pictures)
        .expect("the cast this lion states reads whole");

    // What the baked frames say: the extreme of the drawn tip ink along
    // the line the shot flies, at the row each pose throws from. Measured
    // twice — once by the load, once here.
    let throw_rows = [3usize, 7, 6, 0, 0];
    let aimed = [0i32, 1, -1, 0, 0];
    for which in 0..5 {
        let asked = family.muzzles[which].expect("a real bundle carries its poses' art");
        let pose = [&family.fwd, &family.up, &family.dn, &family.walk, &family.stand][which]
            .as_ref()
            .expect("this family writes this pose");
        let row = throw_rows[which];
        let frame = pose.timeline[row].0;
        let sheet_name =
            pose.art.iter().find(|(at, _)| *at == row).map_or(pose.sheet.as_str(), |(_, name)| name.as_str());
        let sheet = manifest.sheets.iter().find(|searched| searched.name == sheet_name).expect("and bakes its sheet");
        let cell = &sheet.frames[frame];
        let picture = pictures.get(sheet_name).expect("the load decoded the sheet that row draws");
        let (across, up) = the_tip_this_test_draws(cell, picture, aimed[which]);
        assert_eq!(
            asked.read,
            MuzzleRead::ToolsTip,
            "the {} pose's art is in this bundle, so its tool's drawn tip answers",
            pose.state
        );
        assert_eq!(
            (asked.across, asked.up),
            (across, Some(up)),
            "the {} muzzle is its row {row} art's drawn tip — {}×{} of frame {frame} of {sheet_name}, read off the ink, not typed",
            pose.state,
            cell.width,
            cell.height
        );
        // And the point is IN the picture, which is the whole ask: the box
        // reading put the bolt past the tool's end.
        let drawn_edge = (i64::from(cell.width) - i64::from(cell.anchor.left)) as f32;
        assert!(asked.across <= drawn_edge, "…and no further out than that frame draws ({drawn_edge} px)");
    }

    // A frame that draws a tool but no tip ink is answered by the outer
    // ink tier — cited, not dropped: row 4 of `[A_FIRE_FWD]`'s sheet is
    // such a frame, and the 2026-12-14 reading still runs where the tip
    // ink is silent.
    let outer_tier_frame =
        &manifest.sheets.iter().find(|searched| searched.name == "0013").expect("the forward sheet").frames[4];
    let outer_picture = pictures.get("0013").expect("decoded above");
    assert!(
        super::super::fire::the_tools_tip_point(outer_tier_frame, outer_picture, super::super::fire::Pose::Fwd)
            .is_none(),
        "that frame draws no red tip for the tip tier to read"
    );
    assert!(the_point_this_test_draws(outer_tier_frame, outer_picture).0 > 0.0, "…while the outer ink still answers");

    // The launch, at those numbers: at the tool's point in front of him,
    // mirrored when he faces left, and the SAME point for a shot going up
    // or down — it is his hands that throw it, not the middle of his body.
    let scale = Tunables::the_level_asks("ena-03");
    let lion = Lion::new(1_000.0, 500.0, scale);
    let (forward, back) = (
        crate::harpoon::Bolt::launch(&lion, ShotAxis::Across(Facing::Right), family.muzzles[0], 1, &scale),
        crate::harpoon::Bolt::launch(&lion, ShotAxis::Across(Facing::Left), family.muzzles[0], 2, &scale),
    );
    assert_eq!(
        forward.pose().0 - lion.centre,
        family.muzzles[0].unwrap().across,
        "the bolt leaves at the tool's own point"
    );
    assert!(
        forward.pose().0 > lion.centre + BODY_HALF,
        "…past the body's own edge ({:.0}), where the picture holds the harpoon",
        lion.centre + BODY_HALF
    );
    assert_eq!(
        lion.centre - back.pose().0,
        family.muzzles[0].unwrap().across,
        "and mirrored, the same distance the other way"
    );
    assert_eq!(
        lion.foot_line - forward.pose().1,
        family.muzzles[0].unwrap().up.expect("ENA's frames carry their tool"),
        "…on the line that picture holds its tool at"
    );
    assert!(
        forward.pose().1 > lion.foot_line - BODY_TOP / 2.0,
        "…BELOW the body's middle the launch once stood at, and below the source anchor's line: his word of 2026-12-14 is that the bolt appeared too high"
    );
    for (axis, aimed) in [("up", ShotAxis::Up(Facing::Right)), ("down", ShotAxis::Down(Facing::Right))] {
        let which = if axis == "up" { 1 } else { 2 };
        let point = family.muzzles[which].expect("this family writes the aimed pose");
        let bolt = crate::harpoon::Bolt::launch(&lion, aimed, Some(point), 3, &scale);
        assert_eq!(
            lion.foot_line - bolt.pose().1,
            point.up.expect("the aimed pose's tool point"),
            "a shot going {axis} leaves the tool's point too"
        );
        assert!(bolt.pose().0 > lion.centre, "…which is on the side he faces, whichever way the shot travels");
    }
}

/// THE TWO TIERS UNDER THAT READING, CITED (the same ask, walked down). Where
/// the ink cannot be read — a caller with no decoded pictures, which is every
/// test fixture of this repository, or a frame that draws none — the frame's
/// box and its `source_anchor` answer, the law of 2026-12-13, and it says which
/// it gave; and where the source named no body origin either, the launch goes
/// back to the body's middle, the number THAT law replaced. The pin above asks
/// the picture; this one asks what answers when a picture is silent.
#[test]
fn where_the_picture_gives_no_tool_to_read_the_box_and_then_the_body_answer() {
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("the water's own gait reads whole");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
    let scale = Tunables::the_level_asks("ena-03");
    let lion = Lion::new(1_000.0, 500.0, scale);
    // THE FALLBACKS, CITED. First: a caller with no decoded art — every
    // test fixture of this repository — still gets the frame's box and its
    // source anchor, the reading of 2026-12-13, and it says which it gave.
    let boxed = load_fire_family(&manifest.animations, Some(&medium.swim), walk, &manifest.sheets, &Default::default())
        .expect("the same states read with no decoded pictures");
    let by_box = boxed.muzzles[0].expect("the frame's box is still the picture's");
    assert_eq!(by_box.read, MuzzleRead::PicturesBox, "no ink to read: the box answers, and names itself");
    let asked_frame =
        manifest.animations.iter().find(|anim| anim.state == "A_FIRE_FWD").expect("ENA writes this pose").timeline[3].0;
    let cell = &manifest.sheets.iter().find(|searched| searched.name == "0013").expect("and bakes its sheet").frames
        [asked_frame];
    assert_eq!(
        (by_box.across, by_box.up),
        (
            cell.ink.expect("ENA bakes its ink bounds").width as f32 / 2.0,
            Some((i64::from(cell.anchor.top) - i64::from(cell.source_anchor.top)) as f32),
        ),
        "half the ink box's width, and the line between the bake's foot anchor and the source's origin — the 2026-12-13 reading, at the throw row of 2026-12-17 (row 3, the first full-tempo row)"
    );
    // Second: a bake whose source named no body origin asks nothing of the
    // line, and the launch goes back to the body's middle — the reading
    // that law replaced, kept for the frames that cannot answer it. (ENA's
    // frames all carry their origin; this fixture takes theirs away.)
    let mut no_origin = manifest.sheets.clone();
    for sheet in no_origin.iter_mut() {
        for frame in sheet.frames.iter_mut() {
            frame.source_anchor = ll_format::manifest::PointI32 { left: 0, top: 0 };
        }
    }
    let read_without =
        load_fire_family(&manifest.animations, Some(&medium.swim), walk, &no_origin, &Default::default())
            .expect("the same states read against frames with no named origin");
    let without = read_without.muzzles[0].expect("the forward edge is still the picture's");
    assert_eq!(without.up, None, "a frame whose source names no origin answers nothing about the line");
    let fallback =
        crate::harpoon::Bolt::launch(&lion, ShotAxis::Across(Facing::Right), read_without.muzzles[0], 5, &scale);
    assert_eq!(
        lion.foot_line - fallback.pose().1,
        BODY_TOP / 2.0,
        "and the launch keeps the body's own middle there, as it did before this was read"
    );
    assert_eq!(fallback.pose().0 - lion.centre, without.across, "…the forward edge unaffected");
}

#[test]
fn ena_fire_family_shot_ticks_stay_isolated_per_pose() {
    let mut states = fire_family_states();
    // Give A_FIRE_UP a later shot row (row 1 = 100 ms = 12 ticks) while
    // A_FIRE_FWD keeps row 0 (tick 0). Firing forward must never emit a
    // phantom second shot at A_FIRE_UP's tick.
    for state in &mut states {
        if state.state == "A_FIRE_UP" {
            state.sound = Some((3, vec![1]));
        }
    }
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    assert_eq!(family.shot_ticks[0], vec![0], "forward pose keeps tick 0");
    assert_eq!(family.shot_ticks[1], vec![12], "up pose carries its own tick 12");

    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(&StepInput { use_pressed: true, use_held: true, ..StepInput::default() }, &water, 4000.0);
    assert!(lion.take_shot_ask().is_some(), "forward pose fires at tick 0");
    let mut mid_cycle_shots = 0;
    for _ in 0..23 {
        lion.step(&StepInput::default(), &water, 4000.0);
        if lion.take_shot_ask().is_some() {
            mid_cycle_shots += 1;
        }
    }
    assert_eq!(mid_cycle_shots, 0, "A_FIRE_UP's tick 12 must not leak into A_FIRE_FWD");
}

#[test]
fn ena_water_fire_loop_stops_when_slot_changes_mid_burst() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(&StepInput { use_pressed: true, use_held: true, ..StepInput::default() }, &water, 4000.0);
    assert!(lion.take_shot_ask().is_some(), "initial harpoon shot fires on slot 0");

    // Switch to Reins (slot 1) while continuing to hold fire across the loop boundary.
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    let mut extra_shots = 0;
    for _ in 0..40 {
        lion.step(&StepInput { use_held: true, ..StepInput::default() }, &water, 4000.0);
        if lion.take_shot_ask().is_some() {
            extra_shots += 1;
        }
    }
    assert_eq!(extra_shots, 0, "holding fire after switching to Reins must not restart harpoon loop");
    assert!(!matches!(lion.action(), Action::FireFwd | Action::FireUp | Action::FireDown));
}

/// THE AIM IS THE DIRECTION KEYS AND ONLY THEM (the owner's control
/// order, 2026-12-16): Up with the tool key runs the tilt pose and
/// flies the bolt up — and the swim key, which is the DRIVE of the gait,
/// asks no tilt at all: held with the tool key it asks the forward pose,
/// the shot going the way he faces. CITED, NOT DROPPED: the law this
/// narrows (2026-12-13, `ena_water_pose_aims_up_when_jump_held_-
/// steers_upward`) made the jump key mean “up” throughout the medium,
/// which was right while it WAS the up-ask of the water; the drive key
/// aiming the weapon is the one key meaning two things this order
/// removes.
#[test]
fn ena_water_pose_aims_up_on_the_up_key_and_the_swim_key_asks_forward() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(&StepInput { use_pressed: true, use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    assert!(matches!(lion.action(), Action::FireUp), "the Up key with the tool asks the tilt");
    assert_eq!(lion.take_shot_ask().map(|ask| ask.axis), Some(ShotAxis::Up(lion.facing)));
}

/// The other half of the same order: the swim key is the drive of the
/// gait and asks no tilt — tool with the drive key and no direction key
/// is the forward pose, the bolt on the facing's line.
#[test]
fn ena_water_pose_the_swim_key_asks_the_forward_pose() {
    let states = fire_family_states();
    let medium = load_swim_medium(&states).expect("medium reads whole");
    let family =
        load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default()).expect("fire family reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    lion.step(
        &StepInput { use_pressed: true, use_held: true, jump_held: true, ..StepInput::default() },
        &water,
        4000.0,
    );
    assert!(matches!(lion.action(), Action::FireFwd), "the swim key drives, it does not tilt");
    assert_eq!(lion.take_shot_ask().map(|ask| ask.axis), Some(ShotAxis::Across(lion.facing)));
}

/// THE POSE RUN UNDER THE GAIT DRAWS ITS OWN ART, not the gait's.
/// The owner's ENA.03 word of 2026-12-16, at his sheets `0014`/`0015`,
/// named exactly this fault: the aim poses read only partly present at
/// the window. It was no state fault — the state, the shot ask and the
/// picture's ROWS all answered the aim pose, while the picture's SHEET
/// was still the gait's, so the pose art never stood. Measured before this fix: with the aim pose
/// running, `lion.action()` answered `FireUp` and `fire_playback()`
/// the `[A_FIRE_UP]` rows, while `running_sheet()` answered the gait
/// sheet — the frames ran along the pose's rows over the gait's art.
/// The picture half must ask the order `Lion::action()` states
/// (reaction, pose, gait), which is what this pins. CITED, NOT
/// DROPPED: his BODY under a pose is a separate question with its own
/// answer, untouched here (`Lion::gait_body_sheet`,
/// `the_gait_presents_one_body_in_both_of_its_art_cycles`); what moved
/// is the picture.
#[test]
fn the_pose_run_under_the_gait_draws_its_own_pose_art() {
    // The fixture's family, told apart by sheet like ENA spells it:
    // the gait on `0001`, the water poses on `0013`–`0015`, the
    // reaction on `0016a` (the names are the level's, the rows are
    // the short test ones).
    let mut states = fire_family_states();
    let named_sheets = |state: &mut StateTimeline| match state.state.as_str() {
        "A_FIRE_FWD" => state.sheet = "0013".into(),
        "A_FIRE_UP" => state.sheet = "0014".into(),
        "A_FIRE_DN" => state.sheet = "0015".into(),
        "A_HIT" => state.sheet = "0016a".into(),
        _ => (),
    };
    states.iter_mut().for_each(named_sheets);
    let medium = load_swim_medium(&states).expect("the fixture's medium reads whole");
    let family = load_fire_family(&states, Some(&medium.swim), None, &[], &Default::default())
        .expect("the water half reads whole");
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));

    // (a) The bare gait draws the gait's sheet — the order asked here
    // changes nothing with no pose running.
    for _ in 0..3 {
        lion.step(&StepInput::default(), &water, 4000.0);
    }
    assert_eq!(lion.running_sheet(), Some("0001"), "no pose: the gait's art stands");

    // (b) The aim pose asked with the up key draws the pose's sheet —
    // and the gait keeps running underneath it. His body under a pose
    // is a separate question with its own answer already pinned
    // (`Lion::gait_body_sheet`, the swim tests); what was broken, and
    // what this pins, is the picture.
    lion.step(&StepInput { use_pressed: true, use_held: true, up: true, ..StepInput::default() }, &water, 4000.0);
    assert!(matches!(lion.action(), Action::FireUp), "the state is the pose");
    assert_eq!(lion.running_sheet(), Some("0014"), "the picture is the pose's own art");
    assert!(lion.swim_playback().is_some(), "the gait keeps running under the pose");

    // (c) A blow taken outranks the pose — the reaction the family's
    // `AC_ENEMY_ATC` word names draws, and the pose is gone with it.
    // And the picture ends with ITS rows, not the caller's number: the
    // strike of a blow brings a small `hit_len`, while the window the
    // reaction needs is one pass of the family's `[A_HIT]` list at the
    // family's clock — `SwimMedium::reaction_ticks` (the owner's ask
    // of 2026-12-16, at his `0016a` sheet, that the hit animation
    // stand fully when its push effect is invoked).
    assert!(lion.hit_from(lion.centre - 10.0, 10.0, 5), "a blow lands");
    lion.step(&StepInput::default(), &water, 4000.0);
    assert_eq!(lion.action(), Action::Hit, "the reaction outranks the pose, as action() states");
    assert_eq!(lion.running_sheet(), Some("0016a"), "and the picture asks the same order");
    for _ in 0..8 {
        lion.step(&StepInput::default(), &water, 4000.0);
    }
    assert_eq!(
        (lion.action(), lion.running_sheet()),
        (Action::Hit, Some("0016a")),
        "and past the caller's five ticks the reaction still stands — the family's rows decide when it ends"
    );
}
