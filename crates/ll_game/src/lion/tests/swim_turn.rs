//! Turning in the water — the picture it plays and the body it
//! asks nothing of — the blow taken there, and the one clock the
//! gait and the way in run at.

use super::*;

/// What the picture draws for each state of the family, read from the
/// shipped bundle, and at which of the family's two clocks — the split is
/// which of them the state's LENGTH belongs to. The stroke and the two
/// steers have no length their rows state (they end at a key or at the
/// bottom), so they draw at the water's own stroke clock; the way in is one
/// list of its rows per state and draws at the walk's tuned cycle, the same
/// clock its state is counted at. And the sheet is named by the state that
/// runs.
#[test]
fn the_family_draws_its_states_at_the_clock_their_lengths_belong_to() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let mut medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    medium.roofs = manifest
        .ceilings
        .iter()
        .map(|roof| (roof.left as f32, roof.left.saturating_add(roof.width) as f32, roof.top as f32))
        .collect();
    // THE NUMBER IS MEASURED, NOT TASTED: these two records each write
    // twelve rows of 400 ms, and the gait is a state whose length this
    // engine's physics decide, so the records' own rows at the one
    // state-feed scale ARE one pass of the stroke.
    let authored_pass = rows::feed_clock_seconds(&medium.swim).max(rows::feed_clock_seconds(&medium.swim_back));
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);

    let water = Terrain::from_polylines(&[], 574.0);
    let gait = Tempo::Cycle(crate::playback::Animator::WALK_CYCLE_SECONDS);
    let stroke = Tempo::Cycle(crate::lion::SWIM_GAIT_CYCLE_SECONDS);
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    let (tl, tempo) = lion.swim_playback().expect("the gait draws its own state");
    assert_eq!(tl.state, "A_SWIM");
    assert_eq!(
        tempo, stroke,
        "his stroke is the water's gait, and it runs at the water's own cycle — the owner's word at his window of 2026-12-16 that the moving animation reads too fast at the walk's 0.5 s"
    );
    assert!(
        (crate::lion::SWIM_GAIT_CYCLE_SECONDS - authored_pass).abs() < 1e-3,
        "the stroke clock stands at the shipped records' own rows at the ÷4 feed scale ({authored_pass:.2} s), not beside them"
    );
    let up = StepInput { up: true, ..StepInput::default() };
    lion.step(&up, &water, 4000.0);
    let (tl, tempo) = lion.swim_playback().expect("the steer draws its own state");
    assert_eq!(tl.state, "A_UP");
    assert_eq!(tempo, stroke, "and the steer he holds is part of the same moving picture");
    assert_eq!(lion.running_sheet(), Some("0002"), "and the sheet is the one the state itself names");

    // The way in, at the walk's clock: its own picture, divided over its
    // own rows, ending when the state ends — its length IS one list of
    // them, counted at `entering_ticks`, so the two clocks cannot part.
    let mut stood = Lion::new(300.0, 500.0, Tunables::default());
    stood.set_swim_medium(lion.swim_medium.clone().expect("the medium stays installed"));
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    // To the bottom the driven way — the swim key down, the down key aimed
    // (the control order of 2026-12-16).
    let sink = StepInput { down: true, jump_held: true, ..StepInput::default() };
    for _ in 0..40 {
        stood.step(&sink, &floor, 4000.0);
    }
    stood.step(&up, &floor, 4000.0);
    let (tl, tempo) = stood.swim_playback().expect("the way in draws its own state");
    assert_eq!(tl.state, "A_TO_SWIM", "the push-off is the state the records name");
    assert_eq!(tempo, gait, "at the gait's clock, the same division its state is counted at");

    // The level's own roof, read with the family: ENA.03 writes one
    // `sufity=` span and it stands at y=20.
    assert_eq!(
        lion.swim_medium.as_ref().map(|medium| medium.roofs.len()),
        Some(1),
        "the water is roofed by the record"
    );
}

/// THE WATER GAIT THAT NAMES ITS TURN STATE is read with the family:
/// the owner's list of 2026-12-14, item 6 — *"turning left and right
/// animation is not used, should be"*, his picture `0011`, the spin
/// drawn end to end. ENA.03 writes the edge at BOTH halves of the art
/// pair (`[A_SWIM]`/`[A_SWIM_WB]` = `K_BKWD` → `A_TURN`, eight rows of
/// 100 ms on sheet `0011`) and the state's own `AC_BREAK_NEXT` back.
/// THE SCOPE IS THE EDGE ITSELF: ZARIA's levels spell an `A_TURN` off
/// their WALK — the ground's machine, and its own — and RAN.01 spells
/// none; a gait that writes no such word is asked nothing.
#[test]
fn the_water_gait_that_names_a_turn_state_loads_it_as_the_record_writes_it() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let spin = medium.turn.as_ref().expect("both halves of the gait name `A_TURN` behind their `K_BKWD` word");
    assert_eq!(spin.state, "A_TURN", "the state the gait's own word names");
    assert_eq!(spin.sheet, "0011", "the spin drawn end to end — the owner's picture");
    assert_eq!(spin.timeline.len(), 8, "its eight rows, all of them");
    assert_eq!(
        medium.turn_ticks,
        gait_clock(),
        "it runs at the gait's own clock — one pass of its own rows there is one cycle"
    );
    assert_eq!(
        medium.turn_flip_ticks,
        medium.turn_ticks / 2,
        "and the picture's side flips at the middle of its own rows: measured at the sheet the same day, frame 0 IS the gait's pre-turn stance (IoU 0.48 with its frames) while the later rows read on the far side — the rows' own count bounds the flip at row 4 of 8"
    );

    for slug in ["ran-01", "zaria-01", "zaria-02"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked manifest (test needs it)");
        let other: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        if let Some(medium) = load_swim_medium(&other.animations) {
            assert!(medium.turn.is_none(), "{slug}: its gait names no turn state, and it is asked none");
        }
    }
}

/// THE REVERSAL PLAYS HIS TURN AND ASKS HIS BODY NOTHING: settled by
/// the owner for this list — *"it must not block"*. The spin is
/// decorative and simultaneous: his speed, position and body box are
/// the gait's to the bit (the test runs the same route twice, once on
/// a family that names the spin and once with that state removed, and
/// the two bodies agree exactly); the model's facing flips on the tick
/// the key is asked, as the steering's law has always run it; the
/// picture is the spin until its own rows end it — no key asked to
/// end it, and none needed to keep it.
#[test]
fn a_reversal_in_the_water_plays_his_turn_and_asks_his_body_nothing() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    assert!(medium.turn.is_some(), "the family the level writes names its spin");
    let mut with = Lion::new(300.0, 300.0, Tunables::default());
    with.set_swim_medium(medium.clone());
    let mut bare_medium = medium.clone();
    bare_medium.turn = None;
    let mut without = Lion::new(300.0, 300.0, Tunables::default());
    without.set_swim_medium(bare_medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..40 {
        with.step(&east, &water, 4000.0);
        without.step(&east, &water, 4000.0);
    }
    assert_eq!(with.facing, Facing::Right, "he was going one way");
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };
    with.step(&west, &water, 4000.0);
    without.step(&west, &water, 4000.0);
    assert_eq!(
        with.facing,
        Facing::Left,
        "the model turns on the tick the key is asked — the steering is never blocked"
    );
    assert_eq!(
        with.swim_playback().expect("the gait draws").0.state,
        "A_TURN",
        "and his picture is the spin the gait names"
    );
    assert!(
        ["A_SWIM", "A_SWIM_WB"].contains(&without.swim_playback().expect("the gait draws").0.state.as_str()),
        "a family without that state keeps the gait's picture — the scope is the record's word"
    );
    for (asked, label) in [(west, "the reversal's own tick"), (west, "and the spin's whole length")] {
        for _ in 0..100 {
            with.step(&asked, &water, 4000.0);
            without.step(&asked, &water, 4000.0);
        }
        assert_eq!(with.centre.to_bits(), without.centre.to_bits(), "{label}: the spin asked his position nothing");
        assert_eq!(with.foot_line.to_bits(), without.foot_line.to_bits(), "{label}: nor his line");
        assert_eq!(with.speed_across.to_bits(), without.speed_across.to_bits(), "{label}: nor his speed");
    }
    assert!(
        matches!(with.action(), Action::Swim | Action::SwimTurnBack),
        "and the action the world asks stayed the gait's throughout"
    );
    assert_eq!(with.gait_body_sheet(), Some("0001"), "and the body the world meets stayed the gait's cell");
    assert!(with.turn_run.is_none(), "the spin ended at its own rows — no key asked to end it");
    let state = with.swim_playback().expect("the gait draws again").0.state.clone();
    assert!(["A_SWIM", "A_SWIM_WB"].contains(&state.as_str()), "and the gait's picture stands again: {state}");
}

/// THE PICTURE FLIPS WHERE THE ROWS HAVE TURNED: the model's facing
/// lands on the tick of the key — that is the steering's law and it
/// does not move — but the sheet's art runs the spin itself: frame 0
/// is the pre-turn stance (measured against the gait's frames at the
/// shipped sheet, 2026-12-14), and the body only reads on the far
/// side from the middle of its own rows. `Lion::picture_facing` is
/// the picture's answer; `lion_mirrored` asks it and nothing else
/// does.
#[test]
fn his_turn_picture_holds_the_side_his_rows_have_not_left_yet() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    let water = Terrain::from_polylines(&[], 574.0);
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };
    lion.step(&west, &water, 4000.0);
    assert_eq!(lion.facing, Facing::Left);
    assert_eq!(
        lion.picture_facing(),
        Facing::Right,
        "the first half of the spin's own rows still draws the side he was on"
    );
    for _ in 0..medium.turn_flip_ticks - 1 {
        lion.step(&west, &water, 4000.0);
        assert_eq!(lion.picture_facing(), Facing::Right, "the rows have not reached their middle yet");
    }
    lion.step(&west, &water, 4000.0);
    assert_eq!(
        lion.picture_facing(),
        Facing::Left,
        "row 4 of 8 is the far side — the rows' own count said where, not a taste"
    );
    for _ in 0..medium.turn_ticks - medium.turn_flip_ticks - 1 {
        lion.step(&west, &water, 4000.0);
        assert_eq!(lion.swim_playback().expect("the spin draws to its last row").0.state, "A_TURN");
    }
    lion.step(&west, &water, 4000.0);
    assert!(lion.turn_run.is_none(), "its own rows end it");
    assert_eq!(lion.picture_facing(), lion.facing, "and the picture and the model are one side again");
}

/// ONE SPIN PER REVERSAL, AND WHAT OUTRANKS HIS PICTURE ENDS IT: a
/// held key asks no second spin; a fresh reversal mid-spin is a fresh
/// ask and restarts it; a wound, a steer that leaves the gait, and a
/// tool pose — the states the records themselves raise off these very
/// rows (`AC_ENEMY_ATC`, `K_DOWN`, `K_FIRE,K_F1`) — end it, and the
/// picture's side lands with the model the tick it ends.
#[test]
fn his_turn_is_asked_once_per_reversal_and_ends_at_what_outranks_his_picture() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    let water = Terrain::from_polylines(&[], 574.0);
    let east = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let west = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    lion.step(&west, &water, 4000.0);
    assert_eq!(lion.swim_playback().expect("the spin draws").0.state, "A_TURN");
    // A held key is no second ask: past the first spin's rows the
    // gait's picture stands, however long the same key is held.
    for _ in 0..medium.turn_ticks + 40 {
        lion.step(&west, &water, 4000.0);
    }
    assert!(lion.turn_run.is_none(), "one spin per reversal — a held key asks no second one");
    assert!(["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait draws").0.state.as_str()));
    // A fresh reversal IS a fresh ask: the spin restarts, its picture
    // and its side with it.
    lion.step(&east, &water, 4000.0);
    assert_eq!(lion.swim_playback().expect("the spin draws again").0.state, "A_TURN");
    assert_eq!(lion.picture_facing(), Facing::Left, "the new spin holds the side its rows have not left");
    for _ in 0..10 {
        lion.step(&east, &water, 4000.0);
    }
    // The states the records raise off these rows outrank the picture.
    for (asked, act) in [(StepInput { down: true, ..StepInput::default() }, "the medium's own ask DOWN")] {
        let mut lion = {
            let mut again = Lion::new(300.0, 300.0, Tunables::default());
            again.set_swim_medium(medium.clone());
            for _ in 0..40 {
                again.step(&east, &water, 4000.0);
            }
            again.step(&west, &water, 4000.0);
            again
        };
        assert_eq!(lion.turn_run, Some(0), "{act}: the spin runs");
        lion.step(&asked, &water, 4000.0);
        assert!(lion.turn_run.is_none(), "{act}: what the records raise off these rows outranks the spin");
        assert_eq!(
            lion.picture_facing(),
            lion.facing,
            "{act}: and the picture's side lands with the model the tick it ends"
        );
    }
    // A wound ends it: the reaction's rows outrank the spin, as the
    // `AC_ENEMY_ATC` word at the state itself says.
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    lion.step(&west, &water, 4000.0);
    assert!(lion.hit_from(900.0, 30.0, 12), "a body at his left pays the blow");
    lion.step(&west, &water, 4000.0);
    assert!(lion.turn_run.is_none(), "the wound ends the spin: `AC_ENEMY_ATC` is the state's own word out");
    // And the tool asked of the gait — the pose the records raise on
    // `K_FIRE,K_F1` — is a picture of its own and takes the ask.
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium.clone());
    let family = load_fire_family(
        &ena_manifest().animations,
        Some(&medium.swim),
        None,
        &ena_manifest().sheets,
        &Default::default(),
    )
    .expect("ENA's poses read whole");
    lion.set_fire_family(family);
    lion.tell_of_his_tool(Some(ItemKind::Machete));
    for _ in 0..40 {
        lion.step(&east, &water, 4000.0);
    }
    lion.step(&west, &water, 4000.0);
    assert_eq!(lion.turn_run, Some(0), "the spin runs");
    let tool = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    lion.step(&tool, &water, 4000.0);
    assert!(lion.firing.is_some(), "the pose the gait names draws");
    assert!(lion.turn_run.is_none(), "and the spin yields to it — one picture at a time");
    assert_eq!(lion.picture_facing(), lion.facing, "the pose's art mirrors with the model's side, not the spin's");
}

/// A BLOW TAKEN IN THE WATER DRAWS THE REACTION HIS FAMILY NAMES: the
/// owner's list of 2026-12-14, item 9 — *"should be added animation of
/// getting hit, getting hit mehanism should works like in zaria"*, his
/// picture `0016a`. The record was read long ago — `[A_HIT]`, seventeen
/// rows, the `AC_ENEMY_ATC` word at the gait, its art pair and both
/// steers — and only the DRAWING refused it: `Lion::running_sheet`'s
/// `Action::Hit` arm said *"a blow taken in the water keeps the gait's
/// picture"*, and this is that sentence changed. While the reaction
/// runs, his picture IS the reaction's record, at the family's one
/// clock; the body stays the gait's every tick — its cell, its laws,
/// the throw the mechanism pays — and the window the mechanism arms
/// ends the picture, as it always ended the mechanism.
#[test]
fn a_blow_taken_in_the_water_draws_the_reaction_his_family_names() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    assert_eq!(medium.hit.as_ref().expect("the family names its reaction by its word").state, "A_HIT");
    assert_eq!(medium.hit.as_ref().expect("same").sheet, "0016a", "the owner's picture");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();
    for _ in 0..20 {
        lion.step(&still, &water, 4000.0);
    }
    let before = lion.centre;
    assert!(lion.hit_from(900.0, 30.0, 24), "a body at his right pays the blow");
    lion.step(&still, &water, 4000.0);
    assert_eq!(lion.action(), Action::Hit, "the reaction owns the state the mechanism already arms");
    assert_eq!(lion.running_sheet(), Some("0016a"), "and his picture IS the reaction his family names");
    assert_eq!(lion.swim_playback().expect("the family still answers the picture").0.state, "A_HIT");
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "while the body the world meets stays the gait's cell");
    for _ in 0..20 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(
        lion.centre < before,
        "the throw the mechanism pays is the water's own laws moving him — the picture asked nothing of the body"
    );
    assert_eq!(lion.running_sheet(), Some("0016a"), "the reaction draws while its window runs");
    for _ in 0..40 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(!lion.hurting(), "the window the mechanism arms — no redesign of it — ends the reaction");
    let state = lion.swim_playback().expect("the gait answers again").0.state.clone();
    assert!(["A_SWIM", "A_SWIM_WB"].contains(&state.as_str()), "and the gait's picture stands again: {state}");
}

/// THE MECHANISM IS NOT THE THING TO REDESIGN — and this pins it, at
/// the work order's asking: *"getting hit mehanism should works like in
/// zaria"*. The controls already answer it: ZARIA.01's accepted
/// `opening-cat` records `the sep hits the lion for 10 at (300,518):
/// energy 90` and ENA.03's own accepted anchors record
/// `the perlopl hits the lion for 5 …: energy 95`, `90`, `85` at the
/// same spaced window and `the rblok hits the lion for 30 …: energy
/// 70` — the same `Lion::hit_from`, one cost ledger, one grace window,
/// one throw. Pinned here at the model, side by side: the same blow
/// taken in the water and on the ground pays the same energy, throws
/// back the same impulse, and spends the same immunity.
#[test]
fn a_blow_in_the_water_costs_graces_and_throws_exactly_as_one_on_the_ground() {
    let ground = flat_terrain();
    let mut on_ground = Lion::new(300.0, 640.0, Tunables::default());
    settle(&mut on_ground, &ground);
    let mut in_water = Lion::new(300.0, 300.0, Tunables::default());
    in_water.set_swim_medium(
        load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle"),
    );
    let water = Terrain::from_polylines(&[], 574.0);
    for _ in 0..10 {
        in_water.step(&StepInput::default(), &water, 4000.0);
    }

    for (lion, label) in [(&mut on_ground, "on the ground"), (&mut in_water, "in the water")] {
        let from = lion.centre - 60.0;
        assert!(lion.hit_from(from, 30.0, 12), "{label}: the blow is paid");
        assert_eq!(lion.energy, 70.0, "{label}: the cost is the record's stated damage, off one ledger");
        assert!(!lion.hit_from(from, 30.0, 12), "{label}: the window the first blow arms admits no second one");
    }
    assert_eq!(
        on_ground.speed_across.to_bits(),
        in_water.speed_across.to_bits(),
        "the throw back is one impulse, not a medium's"
    );
    assert_eq!(on_ground.speed_down.to_bits(), in_water.speed_down.to_bits(), "and it lifts the same way from either");
    for _ in 0..400 {
        on_ground.step(&StepInput::default(), &ground, 4000.0);
        in_water.step(&StepInput::default(), &water, 4000.0);
    }
    for (lion, label) in [(&mut on_ground, "on the ground"), (&mut in_water, "in the water")] {
        let from = lion.centre - 60.0;
        assert!(
            lion.hit_from(from, 30.0, 12),
            "{label}: past the window a blow is paid again — the same window, both media"
        );
        assert_eq!(lion.energy, 40.0, "{label}: and the same ledger pays it");
    }
}

/// THE ARRIVAL AT A WATER LEVEL'S BOTTOM IS A STATE ITS OWN RECORDS DRAW:
/// `A_SWIM(1)=AC_DUP →A_STAND`, and ENA spells that state on `0004` —
/// eleven rows of art that begins folded and ends upright, measured at the
/// sheet: its cells go 94×38 → 58×59 px, a body coming out of the gait
/// into a stand. The owner named it what it is (2026-12-14: *"i dont see
/// animation of 'landing' at the bottom"*); before this the hand-off stood
/// him with no performance, because nothing read the word.
///
/// WHAT IT IS NOT is a hold on the body. `AC_DUP` ends the gait and the
/// state it names carries `gravity: (0,50)` on every row, so his feet are
/// the ground's from that tick and the walk, the looks and the press that
/// leaves the bottom are answered on the next one: the switch between this
/// level's bottom and its water stays fluent (the owner, 2026-12-13).
/// CITED, NOT DROPPED: those rows are 300–800 ms each, 4.3 s at face
/// value — one clock runs this family, and `GAIT_CLOCK_SECONDS` carries
/// that law and the reasons for it.
#[test]
fn the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    let stand = medium.stand.clone().expect("the stand the family's own hand-off word names");
    assert_eq!(
        (stand.state.as_str(), stand.sheet.as_str()),
        ("A_STAND", "0004"),
        "the landing as this level spells it"
    );
    assert_eq!(stand.timeline.len(), 11, "eleven rows — a performance, not a cycle");
    let one_pass = (playback::Animator::WALK_CYCLE_SECONDS / PHYS_DT).round() as i64;
    assert_eq!(medium.stand_ticks, one_pass, "one row list of it per landing, at the family's clock");

    // The way a player gets there: the down key AIMED and the swim key
    // held is how a body sinks in this medium (the control order of
    // 2026-12-16), and his feet finding the bottom is the family's own
    // `AC_DUP` (`Lion::step_swimming`).
    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    lion.set_swim_medium(medium);
    // Down to the seabed, and STOPPED at the tick his feet get there:
    // the performance this pin is about lasts one pass of its rows.
    let sink = StepInput { down: true, jump_held: true, ..StepInput::default() };
    let mut sinking = 0;
    while !lion.grounded() && sinking < 900 {
        lion.step(&sink, &floor, 7500.0);
        sinking += 1;
    }
    assert!(lion.grounded(), "his feet are on the level's seabed: x={}, line={}", lion.centre, lion.foot_line);
    assert!(lion.swimming.is_none(), "the gait ended there, as the record ends it");

    // BOTH HALVES ASK THE SAME RECORD while its rows run: the rows at the
    // family's one clock, the picture at that record's own sheet.
    let (playing, tempo) = lion.stand_playback().expect("and it is playing: his feet just got there");
    assert_eq!(
        (playing.state.as_str(), playing.sheet.as_str()),
        ("A_STAND", "0004"),
        "the rows asked are that record's"
    );
    assert_eq!(tempo, Tempo::Cycle(playback::Animator::WALK_CYCLE_SECONDS), "at the family's one clock");
    assert_eq!(lion.running_sheet(), Some("0004"), "the picture asks the same record, never his ground fallback");
    // The pose the engine runs in that state's place. On the tick the
    // medium hands him over it is his plain ground stance — the water lets
    // go of the key's intent with the gait — and holding that same key on
    // asks the crouch a tick later. Both are answered from this record
    // while its rows run, which is why `present::lion_playback` asks it in
    // the three ground poses and not in one.
    assert_eq!(lion.action(), Action::Idle, "the stance the engine runs in that state's place");
    let still_down = StepInput { down: true, ..StepInput::default() };
    for _ in 0..3 {
        lion.step(&still_down, &floor, 7500.0);
    }
    assert_eq!(lion.action(), Action::LookDown, "and the key he is holding is the crouch");
    assert_eq!(lion.running_sheet(), Some("0004"), "still his stand, not the crouch art this level never drew");

    // AND THE REACH STOPS AT ANY STATE WITH ITS OWN ART: the walk outranks
    // the arrival on the tick the key asks it, with the stand still
    // running, and the performance runs out on its own rows either way.
    let walk_off = StepInput { dir: 1, push: 1, ..StepInput::default() };
    for _ in 0..5 {
        lion.step(&walk_off, &floor, 7500.0);
    }
    assert!(lion.stand_ticks > 0, "the stand was still running when he walked");
    assert_eq!(lion.action(), Action::Walk, "and the walk owns the state from that tick");
    assert_eq!(
        lion.running_sheet(),
        Some(walk.sheet.as_str()),
        "the walk's art — the reach stops at a state that has one"
    );
    for _ in 0..120 {
        lion.step(&StepInput::default(), &floor, 7500.0);
    }
    assert_eq!(lion.stand_ticks, 0, "one pass, and no more");
    assert!(lion.stand_playback().is_none(), "asked after its rows it answers nothing");
}

/// THE REACH NEVER ANSWERS NOTHING. A level that spells its lion's art
/// itself AND writes no swim family has no reaction this engine can ask by
/// name — `Lion::hit_sheet` answers None, because the record it reads is the
/// family's `AC_ENEMY_ATC` half — and its reaction pose is then answered its
/// ground picture, which is what it drew before that record was read at all.
/// The words are RAN.01's resolved ground pair (`uj09` for both poses, the
/// census answer this engine reads by shape); no bundle is asked, because
/// what is pinned is the ordering of the body's own reaches.
#[test]
fn a_reaction_with_no_name_this_engine_asks_is_answered_the_ground_picture() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 400), pt(4000, 400)]], 500.0);
    let mut lion = Lion::new(300.0, 400.0, Tunables::default());
    lion.set_ground_picture(Some("uj09"), Some("uj09"));
    for _ in 0..10 {
        lion.step(&StepInput::default(), &floor, 4000.0);
    }
    assert!(lion.hit_from(310.0, 30.0, 12), "a blow is paid");
    assert_eq!(lion.action(), Action::Hit, "and the reaction owns the state while it runs");
    assert_eq!(lion.running_sheet(), Some("uj09"), "no family, no reaction name: the ground picture, not nothing");
}

/// THE CLOCK, AND THE RECORD IT ANSWERS — both pinned at the shipped
/// bundle. ENA.03 writes the way in as 2 700 ms of rows and each half
/// of the stroke as 4 800 ms of them; at that face value the press off
/// his seabed held the push-off pose for 324 ticks, and the switch from
/// the bottom to the gait read as nothing happening — the owner's word
/// at his own window (2026-12-13: "when lion walking on the bottom it
/// is impossible to back to swim", and asked what he meant, "switching
/// between walking on the bottom and swimming should be fluent"). What
/// that correction reached is the WAY IN and the STAND: both are still
/// one row list of the gait clock, and the two waits his window
/// refused stay refused. What it never reached is the hand-off between
/// the gait's two art cycles: that edge answers no press and stops no
/// body, so at his list of 2026-12-14 the stroke's own 4 800 ms is the
/// length each cycle stands — pinned by
/// `his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`,
/// whose why is at `super::SwimMedium::cycle_ticks`. The record is
/// cited, not dropped either way: every row COUNT of his states still
/// runs, and its milliseconds stay on the record books here as the
/// numbers this engine answered.
#[test]
fn the_way_in_and_the_gait_run_at_the_gaits_clock() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    assert_eq!(
        (
            rows::row_clock_ticks(&medium.enter),
            rows::row_clock_ticks(&medium.swim),
            rows::row_clock_ticks(&medium.swim_back)
        ),
        (324, 576, 576),
        "the records' face value, at the row counts they write: 2.7 s of push-off, 4.8 s per half stroke"
    );
    let gait = gait_clock();
    assert_eq!(
        (medium.entering_ticks, medium.stand_ticks),
        (gait, gait),
        "what the gait counts for the way in and the stand is one row list of its own clock each — the two waits his window refused, still refused; the lengths of the two ART cycles are the records' own hand-off, and that is pinned by `lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`"
    );
    assert_eq!(
        (medium.enter.timeline.len(), medium.swim.timeline.len(), medium.swim_back.timeline.len()),
        (11, 12, 12),
        "every row of the level's own states still runs — the clock sets their rate, never their number"
    );
}

/// ONE STATE, ONE BODY. `[A_SWIM]` and `[A_SWIM_WB]` are one state's two
/// art cycles: the records give them equal `F`/`T`/`G` words and hand one
/// to the other with `AC_BREAK_NEXT`, and the engine runs them as one
/// gait whose `back` flag picks the picture only. What differs is the
/// CANVAS — ENA spells `0001` as 94x35 cells and `1001` as 94x66 — and
/// the body the world meets is the drawn frame's cell inset
/// (`present::lion_body`, the engine's own reading of "the shape box"),
/// so following the pair would make him 58 px tall for one cycle of a
/// stroke and 27 px for the next: a body growing and shrinking as he
/// paddles — 9.6 s apart at those rows' face value, and a pulse at any
/// gait's own cycle. So the gait answers its own
/// cell to the world while either cycle draws — and the picture keeps
/// both, which is what the pair is for. The way in and the two steers are
/// other states and keep their own cells. A weapon pose run UNDER the gait
/// takes no body: `Lion::running_sheet` asks the swim family before the fire
/// family, so in this engine the pose never was his box — the gait's pair
/// was, whichever half was drawing, and that is the half the accepted
/// `ena-03-ride` route met at (2660,410).
#[test]
fn the_gait_presents_one_body_in_both_of_its_art_cycles() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let sheet = |name: &str| manifest.sheets.iter().find(|s| s.name == name).expect("the sheet the level names");
    let cell = |name: &str| {
        let frame = &sheet(name).frames[0];
        (frame.width, frame.height)
    };
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    assert_eq!(cell("0001"), (94, 35), "the gait's own cell, at the sheet its state names");
    assert_eq!(cell("1001"), (94, 66), "the other art cycle's cell: 31 px taller, and it is canvas, not lion");
    use ll_format::manifest::ObjectPhysics;
    let physics = |state: &str| manifest.animations.iter().find(|a| a.state == state).and_then(|a| a.physics);
    assert_eq!(
        physics("A_SWIM"),
        Some(ObjectPhysics { accel: [50.0, 40.0], cap: [10.0, 10.0], gravity: [0.0, 0.0] }),
        "the gait's own `F`/`T`/`G`, at the record"
    );
    assert_eq!(
        physics("A_SWIM_WB"),
        physics("A_SWIM"),
        "and the other cycle writes the SAME words: one state, two pictures"
    );

    // The engine seam: the cycle that draws asks the gait's body. The
    // forward key is held through it: at the records' own edge the gait's
    // `AC_TIME` word — the idle chain's entry, one pass of its rows — is
    // the SAME tick as the pair's hand-off, and a chain that is asked
    // owns the picture (`lion::ladder`); this leg is about the pair.
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    let water = Terrain::from_polylines(&[], 574.0);
    let swimming_on = StepInput { dir: 1, push: 1, ..StepInput::default() };
    // One cycle of whatever length the records state it at: the point of
    // this pin is one cycle, not its length.
    let cycle = medium.cycle_ticks;
    lion.set_swim_medium(medium.clone());
    for _ in 0..cycle - 1 {
        lion.step(&swimming_on, &water, 4000.0);
    }
    assert!(matches!(lion.action(), Action::Swim), "the first half of the stroke draws the gait's own rows");
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "and the world meets the gait's cell");
    lion.step(&swimming_on, &water, 4000.0);
    assert!(
        matches!(lion.action(), Action::SwimTurnBack),
        "and one cycle later `AC_BREAK_NEXT` has the other cycle drawing"
    );
    assert_eq!(lion.swim_playback().expect("the pair draws its own rows").0.state, "A_SWIM_WB");
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "while the body stays the one the gait states");

    // The states that ARE other poses answer nothing here and are met as
    // the frames they draw.
    let up = StepInput { up: true, ..StepInput::default() };
    lion.step(&up, &water, 4000.0);
    assert!(matches!(lion.action(), Action::SwimUp), "the steer is its own state");
    assert_eq!(lion.gait_body_sheet(), None, "and its own cell: `A_UP` draws 96x35, and that is his body there");
    let mut stood = Lion::new(300.0, 500.0, Tunables::default());
    stood.set_swim_medium(lion.swim_medium.clone().expect("the medium stays installed"));
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let down = StepInput { down: true, jump_held: true, ..StepInput::default() };
    for _ in 0..40 {
        stood.step(&down, &floor, 4000.0);
    }
    stood.step(&up, &floor, 4000.0);
    assert!(matches!(stood.action(), Action::ToSwim), "the way in is another state too");
    assert_eq!(stood.gait_body_sheet(), None, "and is met as the pose it draws — 58x59 of it");

    // And a weapon pose run UNDER the gait takes no body: the pose is a
    // picture over the gait, the gait owns the body every tick, and here
    // the pair would have handed the world a 31 px taller lion on the
    // tick its second half was drawing. This is the exact place the
    // accepted `ena-03-ride` route was hit at (2660,410) when the body
    // was asked from `action()` — the pose's frames, and no gait body —
    // while the gait's own counter sat on `A_SWIM_WB`.
    let family =
        load_fire_family(&manifest.animations, Some(&medium.swim), None, &manifest.sheets, &Default::default())
            .expect("ENA's poses read whole");
    let mut armed = Lion::new(1000.0, 500.0, Tunables::default());
    armed.set_swim_medium(medium);
    armed.set_fire_family(family);
    // The frame those poses name — said as the caller says it.
    armed.tell_of_his_tool(Some(ItemKind::Machete));
    let press = StepInput { use_pressed: true, use_held: true, ..StepInput::default() };
    armed.step(&press, &water, 4000.0);
    assert!(
        matches!(armed.action(), Action::FireFwd | Action::FireUp | Action::FireDown),
        "the tool key asked of the gait runs one of the water poses"
    );
    assert_eq!(
        armed.gait_body_sheet(),
        Some("0001"),
        "and the body stays the gait's own cell — never the pair's taller half"
    );
    for _ in 0..cycle {
        armed.step(&press, &water, 4000.0);
    }
    assert_eq!(armed.gait_body_sheet(), Some("0001"), "one cycle later, with the pair's second half drawing, the same");
}

/// THE SWITCH ITSELF, both ways, at the shape of ENA.03's seabed: the
/// press off the floor has him in the stroke within one cycle of the
/// gait clock, the stroke is running while he rises, and coming down to
/// the bottom and off it again a second time is answered on the tick it
/// is asked — no latch at the floor, no pose past the push. The keys
/// are the ones the control order of 2026-12-16 puts at the player's
/// hand there: the swim key presses off and drives (it is one of the
/// pair the record's `|K_JUMP,K_UP` word spells anyway), the vertical
/// key aims the line he rises along, and the walk along the bottom
/// stays the ground's — the owner kept it at that plan.
#[test]
fn the_switch_between_the_bottom_and_the_gait_is_fluent() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let mut lion = Lion::new(2000.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let up = StepInput { up: true, jump_held: true, ..StepInput::default() };
    let down = StepInput { down: true, jump_held: true, ..StepInput::default() };
    let walk = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let gait = gait_clock();

    // Stood and walked along the bottom, exactly as a player gets there.
    for _ in 0..40 {
        lion.step(&down, &floor, 4000.0);
    }
    for _ in 0..40 {
        lion.step(&walk, &floor, 4000.0);
    }
    assert!(lion.grounded(), "he is walking on the bottom");

    for cycle in 0..3 {
        let stood = lion.foot_line;
        // The first tick of the press already moves him.
        lion.step(&up, &floor, 4000.0);
        assert!(matches!(lion.action(), Action::ToSwim), "cycle {cycle}: the press off the floor is the way in");
        assert!(lion.speed_down < 0.0, "cycle {cycle}: and it is a push, not a pose: {}", lion.speed_down);
        // The stroke takes over at the end of one cycle and no later.
        for tick in 1..gait - 1 {
            lion.step(&up, &floor, 4000.0);
            assert!(
                matches!(lion.action(), Action::ToSwim),
                "cycle {cycle}: the push-off holds across its own row {tick}"
            );
        }
        lion.step(&up, &floor, 4000.0);
        assert!(
            !matches!(lion.action(), Action::ToSwim),
            "cycle {cycle}: one cycle of push-off, and the gait owns the picture"
        );
        for _ in 0..120 {
            lion.step(&up, &floor, 4000.0);
        }
        assert!(
            lion.foot_line < stood - 100.0,
            "cycle {cycle}: two seconds of driving up is water, not a wait: {}",
            lion.foot_line
        );
        // Down onto the bottom, and off it again: the hand-off is asked
        // and answered at once, twice over.
        for _ in 0..400 {
            lion.step(&down, &floor, 4000.0);
        }
        assert!(lion.grounded(), "cycle {cycle}: his feet found the bottom and the ground law has him");
        for _ in 0..20 {
            lion.step(&walk, &floor, 4000.0);
        }
    }
}

/// THE PUSH-OFF IS A PUSH, AND THE SWIM KEY KEEPS THE GAIT RUNNING:
/// the way in is spelled `|K_JUMP,K_UP` — either key — so pressing the
/// swim key off a bottom enters the water and the push-off drives him
/// up through its own rows (`Lion::step_swimming`, the 2026-12-13
/// fluent switch, kept); after the push-off ends, the held swim key is
/// the drive of the gait (the control order of 2026-12-16) and the
/// aimed up key runs the steer — together they climb him, and the
/// push-off's own picture never blocks the body. CITED, NOT DROPPED:
/// the records name `K_UP` alone on the gait and its steers, and
/// `K_JUMP` on no water state but the way in (`lion::swim::leaves_the_bottom` keeps
/// that pair at the bottom alone).
#[test]
fn the_key_that_raises_the_gait_drives_it() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let mut lion = Lion::new(2000.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let down = StepInput { down: true, jump_held: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&down, &floor, 4000.0);
    }
    let stood = lion.foot_line;
    let pressed = StepInput { jump_pressed: true, jump_held: true, ..StepInput::default() };
    let held = StepInput { jump_held: true, ..StepInput::default() };
    lion.step(&pressed, &floor, 4000.0);
    assert!(matches!(lion.action(), Action::ToSwim), "the jump key off a bottom is the way in the record spells");
    assert!(lion.speed_down < 0.0, "and the push-off drives him up from that very tick: {}", lion.speed_down);
    for _ in 0..40 {
        lion.step(&held, &floor, 4000.0);
    }
    assert!(lion.foot_line < stood - 15.0, "and the push carries him off the bottom: {}", lion.foot_line);
    // Aim up and drive: the held pair climbs him and runs the steer.
    let climb = StepInput { up: true, jump_held: true, ..StepInput::default() };
    for _ in 0..120 {
        lion.step(&climb, &floor, 4000.0);
    }
    assert!(
        matches!(lion.action(), Action::SwimUp),
        "the aimed key runs the steer when the push-off ends: {:?}",
        lion.action()
    );
    assert!(lion.foot_line < stood - 100.0, "and the driven line climbs him: {}", lion.foot_line);
    // The swim key alone, with no aim, drives the horizontal line and
    // nothing else: the vertical line glides out to rest.
    for _ in 0..120 {
        lion.step(&held, &floor, 4000.0);
    }
    assert!(matches!(lion.action(), Action::Swim | Action::SwimTurnBack), "no aim, no steer: the gait's own picture");
    assert_eq!(lion.speed_down, 0.0, "the vertical line he was climbing glides out under a drive with no aim");
}
