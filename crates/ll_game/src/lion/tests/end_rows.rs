//! The end the lion's own rows state (the v0.4 order, C6).

use super::*;

// ── The end the lion's own rows state (the v0.4 order, C6) ─────────

/// THE CENSUS, AS A PIN: over every bundle this repository carries,
/// ENA.03's lion is the ONLY one whose state table walks an end of his
/// own — `[A_FINISH_LEVEL]` with its one `AC_BREAK_NEXT` exit naming
/// `[A_CHANGE_LEVEL]`. Measured at the staged bundles this sitting
/// (2026-12-12); the answer-7 census of 2026-12-06 measured RAN.01's
/// table empty of the change word, and ZARIA.01/02 state their ends
/// through their other two shapes. The far face ends only the levels
/// that state nothing (`level_build`'s own census); this is the third
/// shape alone.
#[test]
fn only_enas_lion_states_the_end_his_own_rows_walk() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_walk = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        if load_level_finish(&manifest.animations, &manifest.sheets).is_some() {
            with_walk.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
        }
    }
    assert_eq!(with_walk, ["ena-03"], "ENA.03's lion rows are the only end his own states walk");
}

/// THE PAIR IS READ WHOLE OR NOT AT ALL, at the records' own numbers.
/// ENA spells `[A_FINISH_LEVEL]` as 21 rows summing 5 000 ms — every
/// row `F=0,0 G=0,0`, so by `rows::row_clock_seconds`' own law its
/// ART clock IS the state's length (600 fixed-step ticks); its one
/// exit is `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT`; and `[A_CHANGE_LEVEL]`
/// is nine 4 ms rows — 36 ms, the change of the screen itself, 4
/// ticks (measured at the bundle, 2026-12-12). Either half alone, or
/// the walk without its named exit, is asked nothing.
#[test]
fn the_finish_walk_is_read_whole_at_the_records_own_numbers_or_not_at_all() {
    let manifest = ena_manifest();
    let walk = load_level_finish(&manifest.animations, &manifest.sheets).expect("ENA.03 states the pair");
    assert_eq!(walk.finish.state, "A_FINISH_LEVEL", "the walk off the mount is the state the record names");
    assert_eq!(walk.change.state, "A_CHANGE_LEVEL", "and its one exit names the change itself");
    assert_eq!(walk.finish_ticks, rows::row_clock_ticks(&walk.finish), "the finish runs exactly its own rows");
    assert_eq!(walk.change_ticks, rows::row_clock_ticks(&walk.change), "the change runs exactly its own rows");
    assert_eq!(
        (walk.finish_ticks, walk.change_ticks),
        (600, 4),
        "the numbers the shipped rows carry: 5 000 ms and 36 ms at face value"
    );
    // THE SIT AND THE MOVE ARE READ APART, off the sheet's own art
    // (the owner, 2026-12-16): the compact seated cycle starts at row
    // 15 of the 21-frame `0021`, and the wide reaching frames before it
    // run once, for `board_ticks` before the mount drives.
    assert_eq!(walk.ride_cycle_start, 15, "the seated-riding cycle begins at row 15 of the pair's own sheet");
    assert_eq!(
        walk.board_ticks,
        rows::row_start_clock_ticks(&walk.finish, 15),
        "the way on is exactly the rows before it"
    );
    assert!(walk.board_ticks > 0 && walk.board_ticks < walk.finish_ticks, "the sit runs, then the move");
    // THE END SHEET IS ONE PICTURE AT ONE PLACE (the owner at the window,
    // 2026-12-16: the lion hangs in the water apart from the seahorse,
    // the two out of sync). Measured at these rows: the recorded origins
    // of the pair's 21 cells run from +48 px down to −11 through the
    // getting-on and back to +50 on the last row — placed for a
    // screen-space sequence, not for a body — so the load answers ONE
    // horizontal origin for all of them: the recorded origin of the row
    // the ride runs, the first seated row. The animal then stands exactly
    // at the ride's place and only the lion's climbing moves.
    let pair_sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == walk.finish.sheet).expect("the pair's sheet is carried");
    let seated_row = walk.finish.timeline[walk.ride_cycle_start].0;
    assert!(walk.pair_registration.is_some(), "the shipped sheet carries that row, so the pair is registered");
    assert_eq!(
        walk.pair_registration,
        Some(pair_sheet.frames[seated_row].anchor.left),
        "every row of the end sheet is drawn at the registration of the row the ride runs"
    );
    assert!(
        walk.finish.physics.is_none_or(|p| p.accel == [0.0, 0.0] && p.gravity == [0.0, 0.0]),
        "every row is art — the art clock IS the state clock"
    );

    // The walk without its named exit is nothing: the pair is the
    // record's, not an engine order.
    let mut no_exit = manifest.animations.clone();
    if let Some(finish) = no_exit.iter_mut().find(|state| state.state == "A_FINISH_LEVEL") {
        finish.transitions.clear();
    }
    assert!(
        load_level_finish(&no_exit, &manifest.sheets).is_none(),
        "a finish state that names no change walks nothing"
    );
    // And the change alone names no way to it.
    let only_change: Vec<StateTimeline> =
        manifest.animations.iter().filter(|state| state.state == "A_CHANGE_LEVEL").cloned().collect();
    assert!(load_level_finish(&only_change, &manifest.sheets).is_none(), "the change state alone states no walk to it");
}

/// THE RIDE ENDS AT THE MARK THE LEVEL STANDS AT ITS OWN CORRIDOR
/// MOUTH, AND WALKS THE LEVEL'S OWN END: the meet seats him, his stated
/// rows run from the mark (the getting-on frames once, with the mount
/// standing its ground, then the seated cycle), the drive carries him
/// east at the owner's pace with the map scrolling, and the arrival is
/// the east face of the region the level itself places at its corridor
/// mouth (`ZONE` (5 170,0,5 300,1000)) — where the rows' ONE exit
/// walks: off the mount, the change's rows at their own clock, then
/// their last frame held with the word said (`level_finished`) while the
/// ending flow the other endings already use takes the run. No key
/// answers the walk, and a ride in a level that states no such walk just
/// keeps riding. CITED AS REPLACED, the readings of this end, in order
/// (docs/JOURNAL.md, 2026-12-16): the question box the level stood in
/// its corridor (x=6 515, `ride::MountRide::arrival` cited as replaced,
/// the word of 2026-12-13 read against a recording he named), then the
/// level's own edge — the world face its `world_size` states (x=7 500,
/// some twenty seconds of riding), the owner's word at the window that
/// same day, redrawn an hour later with his hand across the picture at
/// the meet: the ride ends at the end of THAT line, at the corridor's
/// mouth, close after the reins were used.
#[test]
fn the_ride_ends_at_the_corridors_mark_and_walks_its_own_end() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    let manifest = ena_manifest();
    let walk = load_level_finish(&manifest.animations, &manifest.sheets).expect("the pair is read whole");
    let board_ticks = walk.board_ticks;
    let change_ticks = walk.change_ticks;
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark());
    lion.set_his_levels_finish(walk);
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    let hold = StepInput::default();
    lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    assert_eq!(lion.mounted_on(), Some(77), "the ride opens at the mark, asked with the key");
    // THE MEET SEATS HIM (the owner, 2026-12-13: "after use reins lion
    // should sit on seahorse"): his stated rows run FROM the mark, and
    // the seated pair's sheet is the picture that rides.
    assert!(matches!(lion.action(), Action::FinishLevel), "the meet starts his own rows");
    assert_eq!(lion.running_sheet(), Some("0021"), "the seated pair's OWN sheet rides from the meet");
    // THE SIT AND THE MOVE ARE TWO BEATS: the getting-on frames run once
    // and the mount stands its ground until they are out (the owner,
    // 2026-12-16: "animation of sitting on seahorse and moving should be
    // separated", and at the same window that the pair sliding east while
    // it was still climbing on reads out of sync). For the first
    // `board_ticks` steps the body does not move at all; past them the
    // mount carries it east at `MOUNT_RIDE_SPEED` (≈1 px/step at this
    // clock). CITED AS REPLACED, the half-law this follows withheld only
    // the drive, and the water then carried the pair some 300 px east
    // while the getting-on still ran.
    let met_at = lion.centre;
    // While riding, `step_mount` sets the body to the exact drive pace, so
    // 10 steps carry it `10 × MOUNT_RIDE_SPEED × PHYS_DT`.
    let the_drive_over_10 = 10.0 * 120.0 * PHYS_DT;
    let mut steps = 0;
    // `board_frames` is one at the first step after the meet, so the
    // windows below stay strictly inside `0..board_ticks`.
    for _ in 0..(board_ticks - 11) {
        lion.step(&hold, &sea, 7500.0);
        steps += 1;
    }
    let settled_before = lion.centre;
    for _ in 0..10 {
        lion.step(&hold, &sea, 7500.0);
        steps += 1;
    }
    assert!(
        (lion.centre - settled_before).abs() < 0.01,
        "the mount stands its ground while the pair is getting on: it moved {:.1} px over the last 10 getting-on steps",
        lion.centre - settled_before,
    );
    assert!(
        (lion.centre - met_at).abs() < 0.01,
        "the pair holds at the meet through the whole getting-on: x={:.0}, met at {:.0}",
        lion.centre,
        met_at,
    );
    assert!(
        matches!(lion.action(), Action::FinishLevel) && lion.mounted_on().is_some(),
        "still seated and getting on at the end of the getting-on window"
    );
    // Past the getting-on the drive runs east at the owner's pace, the
    // map scrolling under it, to the mark the level stands at its own
    // corridor mouth.
    let before_the_move = lion.centre;
    for _ in 0..10 {
        lion.step(&hold, &sea, 7500.0);
        steps += 1;
    }
    assert!(
        lion.centre - before_the_move > 0.9 * the_drive_over_10,
        "the seated ride drives east at the named pace once the pair is on: {:.1} px over the first 10 riding steps, the drive carries {:.1}",
        lion.centre - before_the_move,
        the_drive_over_10
    );
    while lion.mounted_on().is_some() {
        lion.step(&hold, &sea, 7500.0);
        steps += 1;
        assert!(steps < 3_600, "the ride ends at the mark the level stands: x={:.0}", lion.centre);
    }
    assert!(
        (lion.centre - (ENA_CORRIDOR_FACE - BODY_HALF)).abs() < 0.02,
        "the arrival is the mark the level stands at its corridor mouth: x={:.0}",
        lion.centre
    );
    // The drive is the crossing to that mark and no further — 248 px from
    // this meet, after the getting-on window. CITED, NOT DROPPED: the
    // same pin once ran to the box at x=6 515 (2026-12-13) and then to
    // the world's face at x=7 500 (2026-12-16, an hour earlier).
    let the_drive_steps = (ENA_CORRIDOR_FACE - BODY_HALF - met_at) / (120.0 * PHYS_DT);
    let the_whole_walk = the_drive_steps + board_ticks as f32;
    assert!(
        (steps as f32) > the_whole_walk - 3.0 && (steps as f32) < the_whole_walk + 3.0,
        "the getting-on holds, then the marked crossing runs at the named pace: {steps} steps, expected {the_whole_walk:.0}"
    );
    assert!(
        matches!(lion.action(), Action::ChangeLevel),
        "the edge asks the rows their one exit: the change's rows run"
    );
    assert_eq!(lion.running_sheet(), Some("0022"), "and the change draws its own sheet");
    for _ in 0..=change_ticks {
        lion.step(&hold, &sea, 7500.0);
    }
    assert!(lion.level_finished(), "the changes rows are out: the levels own word is said");
    // Held, and asked by no key: whatever the player does, the walk's
    // last frame stands while the ending takes the run.
    let x = lion.centre;
    let loud =
        StepInput { dir: 1, push: 1, up: true, down: true, use_pressed: true, use_held: true, ..StepInput::default() };
    for _ in 0..20 {
        lion.step(&loud, &sea, 7500.0);
        assert!(matches!(lion.action(), Action::ChangeLevel), "nothing answers the end but its own rows");
    }
    assert_eq!(lion.centre, x, "the body is in the levels last rows — no part of the platformer runs");
}

/// THE MEET SEATS THE PAIR, AND NO POSE OUTLIVES IT. The picture law
/// of 2026-12-13, read at the baked frames: sheet `0021` is `A_FINISH_LEVEL`
/// and draws lion and seahorse as one seated figure; the owner asked
/// exactly that ("lion should sit on seahorse and slowly swim to the
/// edge of map"). So from the meet the only picture is that pair —
/// and the tool key raises no pose and asks no bolt along the ride
/// line. CITED, NOT DROPPED: before this law a fire cycle running at
/// the meet outlived it and posed the rider, throwing at (5 172,548)
/// through (6 162,568) — `ena-03-gaps` recorded that on 2026-12-13;
/// this pin is the law that ends it.
#[test]
fn the_meet_seats_the_pair_and_no_pose_outlives_it() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    let manifest = ena_manifest();
    let medium = load_swim_medium(&manifest.animations).expect("the water's own gait reads whole");
    let walk = playback::find_timeline(&manifest.animations, "A_WALK", "walk");
    let family =
        load_fire_family(&manifest.animations, Some(&medium.swim), walk, &manifest.sheets, &Default::default())
            .expect("the cast this lion states reads whole");
    let end = load_level_finish(&manifest.animations, &manifest.sheets).expect("the pair is read whole");
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(medium);
    lion.set_fire_family(family);
    lion.set_his_mount(ena_mount_mark());
    lion.set_his_levels_finish(end);
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    // Press everything a player can press along the corridor — the tool
    // especially, the key that posed him at the west end, re-pressed at
    // every step's start so the pose door is asked on every tick. The
    // first step is the meet itself.
    let mut steps = 0;
    loop {
        let press =
            StepInput { dir: 1, push: 1, down: true, use_pressed: true, use_held: true, ..StepInput::default() };
        lion.step(&press, &sea, 7500.0);
        steps += 1;
        if lion.mounted_on().is_none() {
            // THE HAND-OFF TICK, one per ride: the level's own mark asks
            // the seated pair's one exit in the same tick the ride ends —
            // the only picture after the meet that is not the pair.
            assert!(
                matches!(lion.action(), Action::ChangeLevel),
                "the mark asks the rows their one exit, the change: {:?}",
                lion.action()
            );
            break;
        }
        assert!(steps < 3_600, "the ride ends at the corridor's mark: x={:.0}", lion.centre);
        assert!(
            matches!(lion.action(), Action::FinishLevel),
            "from the meet his picture is the seated pair, whatever is pressed: {:?}",
            lion.action()
        );
        assert_eq!(lion.running_sheet(), Some("0021"), "the pair's cells ride — no bare mount stands under them");
        assert!(lion.take_shot_ask().is_none(), "the tool asks no bolt along the ride line");
    }
    assert!(lion.mounted_on().is_none(), "the ride ended at the corridor's mark: x={:.0}", lion.centre);
    // And it ran to the mark the level stands at its own corridor mouth,
    // at his chosen pace — not to the world's far face, and not to a box
    // down the line. CITED AS REPLACED, this pin's two earlier readings
    // (docs/JOURNAL.md, 2026-12-16): the box at x=6 515 (the owner's word
    // of 2026-12-13) and the map's own edge at x=7 500 (his word at the
    // window on 2026-12-16, redrawn the same day at the end of his line).
    assert!(
        (lion.centre - (ENA_CORRIDOR_FACE - BODY_HALF)).abs() < 0.02,
        "the pair reaches the mark the level stands at its corridor mouth: x={:.0}",
        lion.centre
    );
    assert!(
        (steps as f32) > (ENA_CORRIDOR_FACE - 5020.0) / (120.0 * PHYS_DT) - 3.0,
        "the marked crossing runs at the named pace: {steps} steps"
    );
}

/// A RIDE THAT STATES NO END WALKS NO EXIT: the mark is a place only for
/// the level whose lion wrote the walk. The same body, the same mark, the
/// same corridor — no finish read — and the ride stops at the mark the
/// level stands with the mount answering and the level's word unsaid,
/// exactly as C4 shipped it at the world's face. And a mount whose level
/// places no far mark at all runs on to the world's own clamp and holds
/// there. This is why the reading is whole-or-not-at-all: no level gets
/// an end it did not state.
#[test]
fn a_ride_in_a_level_that_states_no_end_walks_no_exit() {
    let mut sea = Terrain::from_polylines(&[vec![pt(1, 560), pt(7500, 570)]], 574.0);
    sea.add_walls(&[
        crate::terrain::Wall { face: 0.0, top: 0.0, bottom: 1000.0 },
        crate::terrain::Wall { face: 5170.0, top: 0.0, bottom: 1000.0 },
    ]);
    let mut lion = Lion::new(5020.0, 500.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    lion.set_his_mount(ena_mount_mark()); // the mark, but no finish read
    lion.tell_of_his_tool(Some(ItemKind::Reins));
    let hold = StepInput::default();
    lion.step(&the_key_at_the_mark(), &sea, 7500.0);
    for _ in 0..2_999 {
        lion.step(&hold, &sea, 7500.0);
    }
    assert_eq!(lion.mounted_on(), Some(77), "no stated walk — the ride does not hand him off");
    assert!(!lion.level_finished(), "and the level's word is not said");
    assert!(
        (lion.centre - (ENA_CORRIDOR_FACE - BODY_HALF)).abs() < 0.01,
        "the ride stops and holds at the mark the level stands: x={:.0}",
        lion.centre,
    );
    // The other half: no far mark in the records, and the ride runs to
    // the world's own clamp, exactly as it did before any level placed
    // one (`ride::load_mount_ride` answers `None`).
    let mut unmarked = ena_mount_mark();
    unmarked.corridor_face = None;
    let mut unmarked_rider = Lion::new(5020.0, 500.0, Tunables::default());
    unmarked_rider.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    unmarked_rider.set_his_mount(unmarked);
    unmarked_rider.tell_of_his_tool(Some(ItemKind::Reins));
    unmarked_rider.step(&the_key_at_the_mark(), &sea, 7500.0);
    for _ in 0..2_999 {
        unmarked_rider.step(&hold, &sea, 7500.0);
    }
    assert_eq!(unmarked_rider.mounted_on(), Some(77), "no stated walk, no mark — still riding");
    assert!(
        (unmarked_rider.centre - (7500.0 - BODY_HALF)).abs() < 0.01,
        "with nothing marked short of it, the ride holds at the world's own clamp: x={:.0}",
        unmarked_rider.centre,
    );
}
