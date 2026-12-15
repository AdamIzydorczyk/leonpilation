//! The painted faces and the volcanoes: the first layer that blocks a
//! ride and never carries it, faces while quiet and lava while they
//! erupt, no wall at any row and an eruption paid once.

use super::*;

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
/// load (`layer_art::PaintedGround::end_stage`, pinned in `layer_art::tests`).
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
