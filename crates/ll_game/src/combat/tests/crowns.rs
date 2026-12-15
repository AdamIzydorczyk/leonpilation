//! The stage's crown and its end: the part the interface shows, the
//! crown that marks its spot and pays nothing, the end asking him back
//! to his own balloon, and the lava that waits for the meeting.

use super::*;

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
    let waits_for_the_meeting = |state: &ll_format::manifest::ObjectAnim| {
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
