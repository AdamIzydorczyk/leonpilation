//! The sounds a record asks: the lightning on its own rows and its
//! thunder, one bolt at a time, its gaps drawn inside the numbers, and
//! the flock that carries one call — silent until a bird bites.

use super::*;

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
