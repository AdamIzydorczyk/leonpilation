//! Swimming: the level's faces and roof, the bottom and the press
//! off it, the art pair's hand-off, and the bored chain the level
//! wrote (§The idle chain his own gait opens in docs/gameplay-mechanics.md).

use super::*;

/// The level's own faces stop the swimmer at their faces exactly as
/// they stop the walk — one wall law, asked of the same band — and
/// the `sufity=` line roofs the water the way it roofs the ride.
#[test]
fn the_swimmer_is_stopped_by_the_levels_own_faces_and_its_own_roof() {
    use crate::terrain::Wall;
    let mut water = Terrain::from_polylines(&[], 574.0);
    water.add_walls(&[Wall { face: 1000.0, top: 0.0, bottom: 574.0 }]);
    let mut lion = Lion::new(900.0, 300.0, Tunables::default());
    let mut medium = load_swim_medium(&swim_family_states()).expect("the family is read whole");
    medium.roofs = vec![(0.0, 4000.0, 100.0)];
    lion.set_swim_medium(medium);

    // Driven to the face and up to the roof — the swim key down, the
    // direction keys aimed (the control order of 2026-12-16).
    let right = StepInput { dir: 1, push: 1, jump_held: true, ..StepInput::default() };
    for _ in 0..400 {
        lion.step(&right, &water, 4000.0);
    }
    assert!((lion.centre - (1000.0 - BODY_HALF)).abs() < 0.01, "flush at the face, not through it: {}", lion.centre);
    assert_eq!(lion.speed_across, 0.0, "and at rest against it");

    let up = StepInput { up: true, jump_held: true, ..StepInput::default() };
    for _ in 0..400 {
        lion.step(&up, &water, 4000.0);
    }
    assert!(matches!(lion.action(), Action::SwimUp), "held against the roof he stays in the steer the key holds");
    assert!(
        (lion.foot_line - (100.0 + BODY_TOP)).abs() < 0.01,
        "his top stands at the line the level wrote: {}",
        lion.foot_line
    );
}

/// Feet on an authored bottom end the gait standing — the family's own
/// `A_SWIM=AC_DUP →A_STAND` — and the press that leaves that floor is
/// `[A_IDLE(1)]=|K_JUMP,K_UP →A_TO_SWIM`, whose rows run at the gait's
/// clock and end into the gait: one row list of the push-off, no more.
#[test]
fn a_bottom_stands_him_and_the_press_off_it_runs_the_way_in() {
    let floor = Terrain::from_polylines(&[vec![pt(0, 500), pt(4000, 500)]], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));

    // Down to the floor driven (the swim key down, the down key aimed,
    // 2026-12-16): he lands and stands, and the ground laws are his
    // again.
    let down = StepInput { down: true, jump_held: true, ..StepInput::default() };
    let still = StepInput::default();
    for _ in 0..400 {
        lion.step(&down, &floor, 4000.0);
    }
    // Let go of the key, so the pose asked of him on the bottom is
    // the stand itself.
    for _ in 0..60 {
        lion.step(&still, &floor, 4000.0);
    }
    assert!(lion.grounded(), "his feet found the bottom");
    assert_eq!(lion.foot_line, 500.0);
    assert!(matches!(lion.action(), Action::Idle), "standing is the stand, not a swim pose — `AC_DUP →A_STAND`");

    // The press off the floor: `[A_TO_SWIM]`, one row list of the gait
    // clock and no longer, and the body already belongs to the gait
    // under the art (the cited reading at `Swimming::Entering`).
    let up = StepInput { up: true, ..StepInput::default() };
    for tick in 0..gait_clock() - 1 {
        lion.step(&up, &floor, 4000.0);
        assert!(matches!(lion.action(), Action::ToSwim), "the push-off pose holds across its own row {tick}");
    }
    assert!(lion.foot_line < 500.0, "and the body moved while its rows ran: {}", lion.foot_line);
    lion.step(&up, &floor, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "one cycle of the push-off, and the stroke owns the picture");
    lion.step(&up, &floor, 4000.0);
    assert!(matches!(lion.action(), Action::SwimUp), "and the held key runs the steer");
}

/// The two gait states hand `AC_BREAK_NEXT` to each other forever, and
/// the edge they hand over at is the one their own records write: the end
/// of that state's rows (`A_SWIM(12)=AC_BREAK_NEXT →A_SWIM_WB`, twelve
/// rows of 400 ms on ENA's sheet, `rows::row_clock_ticks` = 576 ticks).
/// CITED, NOT DROPPED, and this is NOT the gait clock of 2026-12-13
/// reversed for the states it was asked about: the hand-off stays the
/// records' own edge, and the clock that stands for the one-list-per-state
/// members of the family — the way in, the stand, the spin — stands too
/// (`lion::tests::the_family_draws_its_states_at_the_clock_their_lengths_-
/// belong_to` pins both clocks and the split between them). What moves on
/// 2026-12-16 is the RATE the stroke's rows are drawn at, and that answers
/// no key any more than this edge does: what moves HERE is the length of a
/// cycle, and a cycle's length answers no key either:
/// the two records are one locomotion state's alternate paddling art —
/// `K_FWD` self-lines, `AC_BREAK_NEXT` both ways, equal `F`/`T`/`G`
/// pairs — and a hand-off between two art cycles of the SAME state that
/// stops nothing cannot be the "press answered by a wait" that clock
/// refused. Measured at the shipped bundle and the code on 2026-12-14,
/// at the owner's word about this very cycle (his list, item 10): at one
/// row list per gait clock the pair swapped every 60 ticks — twice a
/// second, the level stroke flickering into the bubble-trail cycle and
/// back. Nothing about the body moves with it: one body law, two art
/// cycles, and the pairs the two records write are equal, asserted below.
#[test]
fn his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write() {
    let water = Terrain::from_polylines(&[], 574.0);
    let medium = load_swim_medium(&swim_family_states()).expect("the family is read whole");
    let (cycle, cycle_back) = (medium.cycle_ticks, medium.cycle_back_ticks);
    let rows_at_their_face_value = |ms: i64| (ms as f32 / 1_000.0 / PHYS_DT).round() as i64;
    assert_eq!(
        (cycle, cycle_back),
        (rows_at_their_face_value(200), rows_at_their_face_value(200)),
        "the fixture's own two rows of 100 ms each: the hand-off is the state's rows, at their face value"
    );
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let still = StepInput::default();
    for tick in 0..cycle - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(matches!(lion.action(), Action::Swim), "the gait's own cycle, through its row {tick}");
    }
    lion.step(&still, &water, 4000.0);
    assert!(
        matches!(lion.action(), Action::SwimTurnBack),
        "`A_SWIM(12)=AC_BREAK_NEXT →A_SWIM_WB`, at the end of the first cycle's rows"
    );
    for tick in 0..cycle_back - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(matches!(lion.action(), Action::SwimTurnBack), "the second cycle, through its row {tick}");
    }
    lion.step(&still, &water, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "and `A_SWIM_WB=AC_BREAK_NEXT` hands the gait back");

    // AT THE SHIPPED BUNDLE, the same law at the records' own numbers,
    // and the body proven outside it: the two cycles' physics pairs are
    // equal as the records write them, and the cell the world meets is
    // the gait's on both sides of the hand-off.
    let manifest = ena_manifest();
    let shipped = load_swim_medium(&manifest.animations).expect("ENA.03's family is read from the shipped bundle");
    assert_eq!(
        (shipped.cycle_ticks, shipped.cycle_back_ticks),
        (rows::row_clock_ticks(&shipped.swim), rows::row_clock_ticks(&shipped.swim_back)),
        "576 ticks and 576 ticks: twelve rows of 400 ms each, the level's own edge"
    );
    assert_eq!(
        shipped.swim.physics, shipped.swim_back.physics,
        "the two records write the same `F`/`T`/`G` pair, which is what makes them one state's two cycles — and why a hand-off between them moves no body"
    );
    let mut in_his_water = Lion::new(2000.0, 300.0, Tunables::default());
    in_his_water.set_swim_medium(shipped);
    for _ in 0..400 {
        in_his_water.step(&still, &water, 4000.0);
    }
    assert_eq!(in_his_water.gait_body_sheet(), Some("0001"), "the body across the hand-off, whichever cycle draws");
}

/// THE DIRECTION HE TAKES IS THE ART HE DRAWS, and the level's own
/// keyed states are what say it: the owner's list of 2026-12-14, item 10
/// — *"here is animation of swimming down"*, his picture
/// `assets_cooked/ena-03/sheets/1001.png`. Read the records before
/// drawing (the order's ask), and this is what they say: the descend art
/// is `[A_DOWN]` on `0003`, raised by `K_DOWN` at the gait, at both of
/// its art cycles and at the up-steer, released by `!K_DOWN` back to the
/// gait at its first row — never into the other cycle. What `1001` IS,
/// settled at those same records and NOT at its look (the order's words:
/// *"is it the descend-gait, a bubble-trail variant, or a down-then-level
/// transition? … do not infer from the picture's look"*): `[A_SWIM_WB]`
/// carries a `K_FWD` self-line, `AC_BREAK_NEXT` to it from the gait and
/// straight back, the identical `F=50,40 T=10,10 G=0,0` pair, and
/// `sample=14` with `smpauto` on its first row — the level's own bubble
/// stream, `bombel1.wav`. So it is the gait's alternate cycle with a
/// bubble trail, and NO direction key and no velocity of the body asks
/// it: the two bodies here are the proof, a held `down` key through the
/// whole hand-off of the pair and a held `up` key after it.
#[test]
fn a_direction_key_draws_the_state_it_names_and_holds_his_other_cycle_off_the_picture() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let (cycle, cycle_back) = (medium.cycle_ticks, medium.cycle_back_ticks);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait draws its own state").0.state,
        "A_SWIM",
        "no direction asked: the gait's own cycle"
    );

    // HELD DOWN, through every tick of the pair's hand-off: the picture
    // is the state that key names, at the sheet the state itself spells.
    let down = StepInput { down: true, ..StepInput::default() };
    let through_both_cycles = cycle + cycle_back + 40;
    for tick in 0..through_both_cycles {
        lion.step(&down, &water, 4000.0);
        let drawn = lion.swim_playback().expect("the steer the key holds draws");
        assert_eq!(
            drawn.0.state, "A_DOWN",
            "every tick of the held key, at tick {tick}: `A_SWIM(12)=K_DOWN →A_DOWN` is written at every row of the gait and of both of its cycles"
        );
        assert_eq!(
            drawn.0.sheet, "0003",
            "the swim-down art the owner pointed at is the keyed steer's, and this is the state that names it"
        );
        assert_eq!(lion.running_sheet(), Some("0003"), "and the two halves of the picture answer the same ask");
        assert_eq!(
            lion.gait_body_sheet(),
            None,
            "the steer is met as the frames it draws — the gait's cell belongs to its own cycles, this state's box to this state"
        );
    }

    // THE RELEASE, which is the only way out the records write: the
    // gait at its FIRST row, never the cycle the hand-off would lead to.
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait answers the release").0.state,
        "A_SWIM",
        "`A_DOWN(1)=!K_DOWN →A_SWIM`, at the first row of the level's own list"
    );

    // HELD UP, the same law with the other record: `[A_UP]` on `0002`,
    // raised by `K_UP` and released by `!K_UP`.
    let up = StepInput { up: true, ..StepInput::default() };
    for tick in 0..through_both_cycles {
        lion.step(&up, &water, 4000.0);
        let drawn = lion.swim_playback().expect("the steer the key holds draws");
        assert_eq!(drawn.0.state, "A_UP", "every tick of the held key, at tick {tick}");
        assert_eq!(drawn.0.sheet, "0002", "and the sheet is the one that state spells");
        assert_eq!(lion.running_sheet(), Some("0002"), "the two halves agree again");
    }
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait answers the release").0.state,
        "A_SWIM",
        "`A_UP(1)=!K_UP →A_SWIM`"
    );
}

/// THE CYCLE THAT DRAWS THE BUBBLES ASKS THE SOUND ITS OWN ROW NAMES:
/// the same record read for the picture, read for its sound. `[A_SWIM_WB
/// sample=14]` writes `1,400,smpauto` on its first row — row 14 of this
/// level's own list, `bombel1.wav`, 2.4 s of a bubble stream — and
/// `[A_SWIM]` names nothing. This is the class of ask every animal state
/// here already answers (`rows::the_sample_this_row_asks`, and the lion's
/// own `[A_FIGHT] sample=0` at `lion::fire`), and the order of 2026-12-14
/// asked whether a state that IS asked asks its `sound=` row: in this
/// family it does, at the row the record writes it at, on the clock the
/// art runs at, and ONLY while that cycle's art is what stands — the same
/// state that names the bubbles is the one that draws them, and a wound,
/// a spin, a chain or a tool pose over the gait draws a different state's
/// art and asks a different state's sounds.
#[test]
fn his_bubble_cycle_asks_the_sound_his_own_row_names() {
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("ENA.03's family is read from the shipped bundle");
    assert_eq!(medium.cycle_asks[0], None, "the level's `[A_SWIM]` writes no `sample=` and asks nothing");
    assert_eq!(
        medium.cycle_asks[1],
        Some((14, 0)),
        "`sample=14` with `smpauto` on the first row: row 14 of this level's list, asked on the first tick of that cycle"
    );
    assert_eq!(
        manifest.sounds.iter().find(|row| row.index == 14).map(|row| row.name.as_str()),
        Some("bombel1.wav"),
        "the row that number means, at the shipped bundle"
    );

    // THE ASK IN THE RUNNING GAIT: once per cycle of the pair, at the
    // hand-off — and the gait's first cycle, which names nothing, asks
    // nothing. The forward key is held so the idle chain stays out of it:
    // the chain's own entry edge is the gait's `AC_TIME`, the same 4.8 s.
    let water = Terrain::from_polylines(&[], 574.0);
    let (cycle, cycle_back) = (medium.cycle_ticks, medium.cycle_back_ticks);
    let mut lion = Lion::new(1000.0, 300.0, Tunables::default());
    lion.set_swim_medium(medium);
    let swimming_on = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let mut hand_offs = Vec::new();
    let mut asked = Vec::new();
    for tick in 0..2 * (cycle + cycle_back) {
        let before = lion.action();
        lion.step(&swimming_on, &water, 4000.0);
        if !matches!(before, Action::SwimTurnBack) && matches!(lion.action(), Action::SwimTurnBack) {
            hand_offs.push(tick);
        }
        if let Some(sample) = lion.take_row_sound_ask() {
            asked.push((tick, sample));
        }
    }
    assert!(hand_offs.len() >= 2, "the pair ran through at least two of its cycles: {hand_offs:?}");
    assert_eq!(
        asked.iter().map(|(_, sample)| *sample).collect::<Vec<_>>(),
        vec![14; hand_offs.len()],
        "row 14 of this level's list, once per cycle of the pair and never in the cycle that names nothing"
    );
    assert_eq!(
        asked.iter().map(|(tick, _)| *tick).collect::<Vec<_>>(),
        hand_offs,
        "asked on the very tick the bubble cycle takes the picture — the first row of its own list, the edge the record writes"
    );

    // A LATER ROW IS ASKED AT THAT ROW, at the clock the family's art
    // runs at — the same row→tick conversion `lion::fire`'s shot rows
    // use. The fixture's cycle is two rows, so its second row is half a
    // cycle in.
    let mut later_rows = swim_family_states();
    for state in &mut later_rows {
        if state.state == "A_SWIM_WB" {
            state.sound = Some((9, vec![1]));
        }
    }
    let asked_later = load_swim_medium(&later_rows).expect("the same family, its bubbles named at its second row");
    let fixture_cycle = (200f32 / 1_000.0 / PHYS_DT).round() as i64;
    assert_eq!(
        asked_later.cycle_asks[1],
        Some((9, fixture_cycle / 2)),
        "row 1 of the fixture's two rows of 100 ms: half a cycle in, along the length its own rows state"
    );
    assert_eq!(asked_later.cycle_asks[0], None, "and the cycle that names nothing still asks nothing");
}

/// THE GROUND POSES A LEVEL DRAWS NO ART OF ITS OWN are answered by his
/// ground picture — the stand, and behind it the frame he stands on. This is
/// the reach `Action::Air` already took; it was not taken for the rest of
/// them, and ENA.03 is the level that shows the hole: its lion states spell
/// their sheets by number and write no stand, no look-up and no crouch, so
/// both reaches of `present::lion_sheet`'s name table came up empty and the
/// pose drew NOTHING. Measured at that level's seabed before this — a lion
/// standing there, which is what the down key that sinks him leaves him in,
/// was invisible; and with no picture `present::lion_body` answered None, so
/// every `combat` ask bailed out and the fauna of the level that IS water
/// passed through him.
///
/// Where the reach stops: the gait and the ride keep their own sheets (asked
/// before this, and pinned by `the_family_draws_its_states_at_the_clock_their_lengths_belong_to`),
/// a blow taken answers the reaction this level's own states name — the record
/// the load hands to the family at `AC_ENEMY_ATC` — and a level that writes
/// the `seq=` words never reaches here at all
/// (`present::tests::every_lion_state_names_a_sheet_the_cook_actually_writes`
/// holds that of ZARIA's).
#[test]
fn the_poses_at_the_bottom_of_a_water_level_answer_his_ground_picture() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
    assert_eq!(
        playback::find_timeline(&manifest.animations, "A_DRAP", "idle"),
        None,
        "no stand of its own: the level's ground poses have no name to ask"
    );
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    let reaction = medium.hit.clone().expect("and the reaction the family raises with it");
    assert_eq!(
        (reaction.state.as_str(), reaction.sheet.as_str()),
        ("A_HIT", "0016a"),
        "the reaction as this level spells it"
    );

    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    lion.set_swim_medium(medium);
    // The way a player gets there: the down key aimed and the swim key
    // held sinks a body in this medium (the control order of
    // 2026-12-16), and his feet finding the bottom is the family's own
    // `AC_DUP` — it stands him and hands him to the ground laws
    // (`Lion::step_swimming`).
    let sink = StepInput { down: true, jump_held: true, ..StepInput::default() };
    for _ in 0..600 {
        lion.step(&sink, &floor, 7500.0);
    }
    assert!(lion.grounded(), "his feet are on the level's seabed: x={}, line={}", lion.centre, lion.foot_line);
    assert!(lion.swimming.is_none(), "and the gait ended there, as the record ends it");
    // Past his arrival first: the key that sank him ends on the seabed,
    // and the stand that word names plays there — `[A_STAND]`, pinned by
    // `the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names`.
    // What is asked below is the pose LEFT after those rows have run.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &floor, 7500.0);
    }
    assert_eq!(lion.stand_ticks, 0, "one pass of the arrival, and no more: it is not a loop");
    assert!(lion.stand_playback().is_none(), "asked after its rows it answers nothing");

    // The two poses a body at the bottom of THIS level can be left in.
    // Looking UP is not one of them: in this medium the up key is the
    // medium's own ask — the press that leaves the seabed
    // (`lion::swim::leaves_the_bottom`, the gait-clock law of 2026-12-13) — so an
    // up key down there raises the gait, and the look-up pose belongs to
    // the levels that have no medium. The present-side pin
    // (`present::tests::a_lion_standing_at_the_bottom_of_a_water_level_-
    // draws_and_keeps_his_body`) asks it of the same level's records.
    for (asked, what) in
        [(StepInput::default(), Action::Idle), (StepInput { down: true, ..StepInput::default() }, Action::LookDown)]
    {
        for _ in 0..10 {
            lion.step(&asked, &floor, 7500.0);
        }
        assert_eq!(lion.action(), what, "the key asked at the bottom is the ground pose it asks");
        assert_eq!(lion.running_sheet(), Some(walk.sheet.as_str()), "{what:?}: his ground picture, not nothing");
    }

    // The reaction, taken on the bottom, answers the record this level's
    // family names — the sheet its rows are played from, never the walk's.
    assert!(lion.hit_from(3010.0, 30.0, 12), "a blow at the bottom is paid");
    assert_eq!(lion.action(), Action::Hit, "and the reaction owns the state while it runs");
    assert_eq!(lion.running_sheet(), Some("0016a"), "the picture asks the reaction's own record");
}

/// THE WATER GAIT THAT NAMES ITS BORED CHAIN is read with the family:
/// the owner's list of 2026-12-14 (items 5, 7, 8: *"idle lion animation
/// is not used, should works similar like walkman zaria animation"*,
/// *"add also somehow that boring animation"*, his pictures `0010`,
/// `0012`, `0020`). The record chain is ENA.03's own: `[A_SWIM]`/
/// `[A_SWIM_WB]` write `A_BORING (x)=AC_TIME` — the gait's own clock
/// running out — and `[A_BORING]` writes `K_GEN1…K_GEN4` to the four
/// stages. The entry stays the record's own edge, read as ZARIA.01's
/// sit trigger reads its standing state's clock: one pass of the state's
/// own rows at their face value. The wait BETWEEN stages is this
/// engine's, at ZARIA.01's scale (`BORED_CHAIN_GAP_SECONDS`, cited and
/// marked there), and the last stage of the chain — `0012`, the one the
/// owner's pictures named — is his word, not the record's (`LAST_BORED_STATE`).
///
/// THE SCOPE IS THE EDGE ITSELF: a level whose gait writes no such word
/// is asked nothing. RAN.01's `A_BORING` family hangs off its balloon's
/// flight state (`A_FLY_WUL`), which is the ride's machine and not the
/// gait's; ZARIA.01 and ZARIA.02 write no `A_BORING` at all — their
/// lion's idle chain is the Walkman, read elsewhere and untouched.
#[test]
fn the_water_gait_that_names_a_bored_chain_loads_it_as_the_record_writes_it() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.as_ref().expect("the gait names `AC_TIME` to a root that names its stages");
    assert_eq!(chain.root.state, "A_BORING", "the root the gait's own word names");
    assert_eq!(
        chain.stages.iter().map(|stage| stage.state.as_str()).collect::<Vec<_>>(),
        ["A_BORING1", "A_BORING2", "A_BORING3", "A_BORING4"],
        "the stages, in the order the root writes their words"
    );
    assert_eq!(
        chain.last,
        Some(2),
        "0012 — `A_BORING3` — is the stage the chain always ends on, the owner's word and not the record's"
    );
    assert_eq!(chain.entry_ticks, 576, "one pass of the gait's own rows: twelve of 400 ms, at the fixed 120 Hz step");
    assert_eq!(chain.root_ticks, 576, "one pass of the root's own rows");
    assert_eq!(
        chain.stage_ticks.as_slice(),
        &[1932, 2100, 1260, 5292],
        "each stage at its own rows' face value — 23, 25, 15 and 63 rows of 700 ms"
    );
    assert_eq!(
        chain.gap_ticks,
        (ladder::BORED_CHAIN_GAP_SECONDS / PHYS_DT).round() as i64,
        "and the wait between stages is the number the load states, not the record's"
    );

    for slug in ["ran-01", "zaria-01", "zaria-02"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked manifest (test needs it)");
        let other: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        if let Some(medium) = load_swim_medium(&other.animations) {
            assert!(medium.bored.is_none(), "{slug}: its gait names no bored chain, and it is asked none");
        }
    }
}

/// AN UNKEYED SWIM WALKS THE CHAIN the level wrote: the gait until its
/// own rows have run out, the root at its rows, a stage at its rows,
/// the root again at the engine's wait, the other stages, each drawn
/// once and no stage twice, and at the end `0012` looping its rows until
/// a key ends it — the settled shape the owner gave this list's items
/// 5, 7 and 8: the first bored stage a coin from the pool the level
/// writes except `0012`, `0012` always last.
#[test]
fn an_unkeyed_swim_walks_the_bored_chain_the_level_wrote() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.clone().expect("the chain is installed with the family");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.seed_bored_draw(Some(0));
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();

    // The gait owns the picture until its own rows have run out — the
    // record's entry edge, not an invented timer.
    for _ in 0..chain.entry_ticks - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(
            ["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait draws").0.state.as_str()),
            "nothing is asked and nothing is asked for: the gait's picture stands"
        );
    }
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait draws").0.state,
        "A_BORING",
        "the gait's own clock running out opens the chain"
    );

    // Seed the walk with that first row of the root: the tick the edge
    // fires on draws the root, and every phase below draws for exactly
    // the ticks its own rows state — the ride's wait counts them the
    // same way (`lion::ride::step_bored_wait`).
    let mut drawn: Vec<(String, i64)> = vec![("A_BORING".to_string(), 1)];
    let total = chain.root_ticks
        + chain.root_ticks
        + chain.stage_ticks.iter().sum::<i64>()
        + chain.gap_ticks * chain.stages.len() as i64
        + chain.stage_ticks[chain.last.unwrap()] * 2;
    for _ in 0..total {
        lion.step(&still, &water, 4000.0);
        let state = lion.swim_playback().expect("the chain owns the gait's place, not his body").0.state.clone();
        match drawn.last_mut() {
            Some((last, length)) if *last == state => *length += 1,
            _ => drawn.push((state, 1)),
        }
    }

    // THE SHAPE: root, a stage, root, a stage, root, a stage, root, the
    // last stage. Every pair of stages is separated by the root running
    // the engine's wait — never one stage into the next, and never the
    // last stage before the end. Each stage runs exactly its own rows.
    let opened = drawn.iter().position(|(state, _)| state == "A_BORING").expect("the chain opened on its root");
    let shape = &drawn[opened..];
    assert_eq!(shape.len(), 8, "root, stage, root, stage, root, stage, root, last: {shape:?}");
    assert_eq!(shape[0].1, chain.root_ticks, "the root of the entry runs its own rows");
    let mut pool: Vec<&str> = ["A_BORING1", "A_BORING2", "A_BORING4"].to_vec();
    for (state, length) in shape.iter().skip(1).step_by(2).take(3) {
        let index = chain.stages.iter().position(|stage| &stage.state == state).expect("a stage the level wrote");
        assert_ne!(Some(index), chain.last, "0012 is never among the drawn pool stages");
        assert!(
            pool.iter().any(|stage| state == *stage),
            "{state} is drawn a second time: the chain draws each stage once"
        );
        pool.retain(|stage| state != *stage);
        assert_eq!(*length, chain.stage_ticks[index], "stage {state} runs its own rows once, at their face value");
    }
    assert!(pool.is_empty(), "every stage the level wrote outside the last one was drawn");
    for root in shape.iter().skip(2).step_by(2).take(3) {
        assert_eq!(root.0, "A_BORING", "the root stands between two stages");
        assert_eq!(
            root.1, chain.gap_ticks,
            "and holds the picture for the engine's wait, longer than the entry's own clock"
        );
    }
    let (last_state, last_length) = shape.last().expect("the chain was walked");
    assert_eq!(last_state, "A_BORING3", "and the chain ends on 0012, the stage the owner's word makes the last one");
    assert!(
        *last_length > chain.stage_ticks[chain.last.unwrap()],
        "the last stage loops its own rows until a key ends it: {} ticks is past its one pass of {}",
        last_length,
        chain.stage_ticks[chain.last.unwrap()]
    );
}

/// THE FIRST STAGE IS A COIN, NOT A FIXED ROTATION: the pool is drawn
/// from the run's seeded stream, as the flock's passes and the boxes'
/// effects are — the same `--seed` replays the same chain, and the
/// first stage moves between seeds. `0012` is never among the pool's
/// draws: the settled shape puts it last.
#[test]
fn the_stage_a_bored_chain_opens_with_is_a_coin_and_never_the_last_one() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.clone().expect("the chain is installed with the family");
    let first_stage = |seed: u64| -> String {
        let mut lion = Lion::new(300.0, 300.0, Tunables::default());
        lion.seed_bored_draw(Some(seed));
        lion.set_swim_medium(medium.clone());
        let water = Terrain::from_polylines(&[], 574.0);
        let still = StepInput::default();
        for _ in 0..chain.entry_ticks + chain.root_ticks {
            lion.step(&still, &water, 4000.0);
        }
        lion.step(&still, &water, 4000.0);
        lion.swim_playback().expect("the root's rows end and a stage draws").0.state.clone()
    };
    let mut firsts: Vec<String> = Vec::new();
    for seed in 0..12 {
        let first = first_stage(seed);
        assert!(
            ["A_BORING1", "A_BORING2", "A_BORING4"].contains(&first.as_str()),
            "the coin draws from the pool the level writes, never 0012 first: {first}"
        );
        if !firsts.contains(&first) {
            firsts.push(first);
        }
    }
    assert_eq!(
        firsts.len(),
        3,
        "across the first twelve seeds every stage of the pool opens a chain at least once: {firsts:?}"
    );
    assert_eq!(first_stage(7), first_stage(7), "and the same `--seed` replays the same chain");
}

/// THE CHAIN IS HIS PICTURE AND NOTHING ELSE: every key ends it on the
/// tick it is asked — the record writes `K_FWD`/`K_DOWN`/`K_UP`/
/// `K_FIRE` words and an `AC_BREAK_NEXT` back to the gait at these very
/// states, and the owner's settled word makes that any key at all, which
/// is this engine's standing law for an animation state (it never blocks
/// movement, tools, jump, steering or the body). A held key is no idle:
/// the gait's own clock only counts while the gait runs and nothing is
/// asked. A blow taken ends it: the reaction's picture outranks the
/// chain's, as its record's `AC_ENEMY_ATC` words say.
#[test]
fn every_key_ends_a_bored_chain_on_the_tick_it_is_asked_and_his_body_never_knows_it() {
    let medium = load_swim_medium(&ena_manifest().animations).expect("ENA.03's family is read from the shipped bundle");
    let chain = medium.bored.clone().expect("the chain is installed with the family");
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.seed_bored_draw(Some(0));
    lion.set_swim_medium(medium);
    let water = Terrain::from_polylines(&[], 574.0);
    let still = StepInput::default();

    // A held key is no idle: a minute of DOWN — the medium's own ask —
    // never opens the chain, and its clock starts only with the release.
    let sink = StepInput { down: true, ..StepInput::default() };
    for _ in 0..chain.entry_ticks * 2 {
        lion.step(&sink, &water, 4000.0);
        assert_eq!(
            lion.swim_playback().expect("the steer draws its own state").0.state,
            "A_DOWN",
            "the key owns the picture, not the chain"
        );
    }
    for _ in 0..chain.entry_ticks - 1 {
        lion.step(&still, &water, 4000.0);
        assert!(["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait draws").0.state.as_str()));
    }
    lion.step(&still, &water, 4000.0);
    assert_eq!(
        lion.swim_playback().expect("the gait draws").0.state,
        "A_BORING",
        "the clock counted from the release, not the spawn"
    );

    // Into a stage, and hold the picture's facts: the ACTION and the
    // BODY the world meets are the gait's throughout — `gait_body_sheet`
    // answers the gait's cell while the chain draws, exactly as it does
    // under a weapon pose.
    for _ in 0..chain.root_ticks + 100 {
        lion.step(&still, &water, 4000.0);
    }
    let stage = lion.swim_playback().expect("a stage draws").0.state.clone();
    assert!(["A_BORING1", "A_BORING2", "A_BORING4"].contains(&stage.as_str()), "one pass of a stage: {stage}");
    assert!(
        matches!(lion.action(), Action::Swim | Action::SwimTurnBack),
        "the state the world asks is still the gait's"
    );
    assert_eq!(lion.gait_body_sheet(), Some("0001"), "and the body he presents is the gait's cell, never the stage's");

    // The key ends it on its own tick, and the gait's own scan answers
    // the key from there — the same states the record's words name.
    let left = StepInput { dir: -1, push: -1, ..StepInput::default() };
    lion.step(&left, &water, 4000.0);
    assert!(lion.ladder.is_none(), "the key ends the chain on the tick it is asked");
    // The reversal asks its own spin — item 6 of that same list — and
    // the gait resumes when the spin's rows end: the spin holds the
    // picture, never the body, and never a chain.
    assert_eq!(lion.swim_playback().expect("the turn the reversal names draws").0.state, "A_TURN");
    for _ in 0..gait_clock() {
        lion.step(&left, &water, 4000.0);
    }
    assert!(
        ["A_SWIM", "A_SWIM_WB"].contains(&lion.swim_playback().expect("the gait answers the key").0.state.as_str()),
        "and the gait resumes, its own scan open to the keys the records write"
    );

    // A blow taken ends it too: the reaction outranks the chain, which
    // is what the `AC_ENEMY_ATC` words at every one of these states say.
    for _ in 0..chain.entry_ticks + chain.root_ticks + 10 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(lion.hit_from(900.0, 30.0, 12), "a body at his left pays the blow");
    lion.step(&still, &water, 4000.0);
    assert!(lion.ladder.is_none(), "the wound ends the chain: `AC_ENEMY_ATC` is the states' own word out");
}
