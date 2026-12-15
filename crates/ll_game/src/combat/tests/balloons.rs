//! What meets a balloon ends or fills: the vulture whose record
//! answers being hit with death, the far face that ends only the level
//! stating no end, the health balloons, and the cloud that is paint.

use super::*;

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
