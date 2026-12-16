//! Which lion state draws which sheet, and the mirroring law:
//! every state names a sheet the cook writes, the water's bottom rows
//! stand and keep a body, only the way out of the water draws left-
//! facing, and a painted bird stands on its body either way it faces.

use super::*;

/// A ground line's point, as the level's own records spell one.
fn pt(across: i32, line: i32) -> ll_format::manifest::PointI32 {
    ll_format::manifest::PointI32 { left: across, top: line }
}

/// THE PICTURE STANDS ON THE BIRD, NOT ON THE CANVAS AROUND IT (the
/// user, 2026-12-10: "animation of red bird is broken
/// ([gptak_ra_nowy01.png] probably that)"). `gptak_ra_nowy01`'s rest
/// frame is a 200×151 element canvas painting a 45×30 bird at
/// (144,48): hanging the CELL from the body put that bird 66 px east
/// of the body it fights with — and 66 px WEST of it the moment the
/// frame mirrored, a fifth of the screen of jump every time the animal
/// turned. `art_anchor` hangs the art instead, which is the same
/// picture as every frame baked around its creature. Asked with the
/// renderer's own placement maths, so the pin is the rectangle that
/// reaches the screen.
#[test]
fn the_painted_bird_stands_on_its_body_whichever_way_it_faces() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let canvas = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == "gptak_ra_nowy01")
        .and_then(|sheet| sheet.frames.get(3))
        .expect("the red bird's rest frame is baked");
    let ink = canvas.ink.expect("the bake walked its own pixels");
    let (centre, foot_line) = (4000.0f32, 240.0f32);

    for mirrored in [false, true] {
        let sprite = Sprite::anchored(
            TexId::zero(),
            [canvas.left, canvas.top, canvas.width, canvas.height],
            art_anchor(canvas),
            centre,
            foot_line,
            mirrored,
        );
        // Where the frame's cell landed…
        let (left, right) = if sprite.dst[2] < 0.0 {
            (sprite.dst[0] + sprite.dst[2], sprite.dst[0])
        } else {
            (sprite.dst[0], sprite.dst[0] + sprite.dst[2])
        };
        // …and where the bird inside it is, flipped with the cell.
        let (art_x, art_y, art_w, art_h) = (ink.left as f32, ink.top as f32, ink.width as f32, ink.height as f32);
        let (art_left, art_right) =
            if mirrored { (right - art_x - art_w, right - art_x) } else { (left + art_x, left + art_x + art_w) };
        // The law, in whole pixels: the bird's box is SYMMETRIC about
        // the body's centre line and its feet are on the body's line.
        // The anchor is a whole pixel, so a 45-px bird can sit one px
        // off true centre; the symmetry is what the break destroyed —
        // before it the box hung 66 px to one side, and jumped 133 px
        // when the frame mirrored.
        let off_centre = (art_left + art_right - 2.0 * centre).abs();
        assert!(
            off_centre <= 1.0 && art_right - art_left == art_w && sprite.dst[1] + art_y + art_h == foot_line,
            "the bird, mirrored={mirrored}, stands centred on its body with its feet on its line; it sat {off_centre} px off centre and {art_w}×{art_h} with its feet at {}",
            sprite.dst[1] + art_y + art_h
        );
    }

    // The frame baked around its art is unchanged by the law: its ink
    // IS its cell, so its anchor is the cell's foot-centre it has
    // always used.
    let tight = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == "gptak_ra_uj01")
        .and_then(|sheet| sheet.frames.get(3))
        .expect("the other member's rest frame is baked");
    let as_cell = art_anchor(&ll_format::manifest::SpriteFrame { ink: None, ..tight.clone() });
    let hangs = art_anchor(tight);
    assert!(
        hangs[0].abs_diff(as_cell[0]) <= 1 && hangs[1].abs_diff(as_cell[1]) <= 1,
        "a frame baked within a pixel of its art hangs where it always hung: {hangs:?} against {as_cell:?}"
    );
}

#[test]
fn every_lion_state_names_a_sheet_the_cook_actually_writes() {
    // A name the cook never wrote silently falls back to the walk
    // art (`lion_sheet`'s last `or_else`) — and that is exactly how
    // "squatting not work" happened: LookDown was mapped to
    // `look_down` while the cooked sheet is `look_dn`, so the
    // crouch drew a standing walk. Every state, with both hands
    // empty and the packa held, must name a sheet of this level.
    let manifest = zaria();
    let names: Vec<&str> = manifest.sheets.iter().map(|sheet| sheet.name.as_str()).collect();
    for action in [
        Action::Walk,
        Action::Idle,
        Action::Air,
        Action::Climb,
        Action::LookUp,
        Action::LookDown,
        Action::Pry,
        Action::Chisel,
        Action::Dive,
        Action::DiveOut,
        Action::Departure,
        Action::Hit,
        Action::FightEnd,
        Action::Fight,
        Action::FightDown,
        Action::FightUp,
    ] {
        for held in [None, Some(ItemKind::Packa), Some(ItemKind::Machete)] {
            let sheet = lion_sheet_name(action, false, held);
            assert!(names.contains(&sheet), "{action:?} holding {held:?}: no sheet {sheet}");
        }
    }
    assert_eq!(
        lion_sheet_name(Action::LookDown, false, None),
        "look_dn",
        "the squat draws the crouch art, not the walk it once fell back to"
    );
}

/// THE OTHER HALF OF THAT PIN — a level whose lion states name their
/// sheets by NUMBER, so the `seq=`-word table above answers nothing.
/// ENA.03 is that level: it writes no `A_DRAP`, no `idle`, no `look_dn`,
/// and the engine's own ground poses — standing with nothing asked, and
/// the two looks, one of which is the key a player holds while he sinks
/// to the seabed — ask exactly those names. Measured at the shipped
/// bundle before this was fixed, `lion_sheet` answered NONE for all three:
/// a lion who reached the bottom of the level that is all water was
/// invisible, and with no picture `lion_body` answered None too, so every
/// `combat` ask bailed out and the fauna swam through him where he stood.
/// What the level does draw for standing is the cell its own walk is
/// spelled on: `[A_IDLE]` is spelled on `[A_WALK]`'s sheet (`0017`) and
/// opens its rows on frame 0 — so the picture and the body are that cell,
/// the same one he walks on, and the fix cannot trade a pose for a
/// different body (`Lion::gait_body_sheet`'s one-state-one-body line).
#[test]
fn a_lion_standing_at_the_bottom_of_a_water_level_draws_and_keeps_his_body() {
    let Some((_device, level)) = belt_bundle_at("ena-03") else {
        eprintln!("skip: no GPU adapter for ENA.03's art");
        return;
    };
    let walk = find_timeline(&level.manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
    let cell = {
        let frame =
            &level.manifest.sheets.iter().find(|s| s.name == walk.sheet).expect("the walk's own sheet").frames[0];
        (frame.width, frame.height)
    };
    assert_eq!(
        find_timeline(&level.manifest.animations, "A_DRAP", "idle"),
        None,
        "this level writes no stand this engine asks by — that is the whole bug"
    );

    // His feet on the seabed and nothing asked: the ground state.
    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 564.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    for _ in 0..40 {
        lion.step(&StepInput::default(), &floor, 7500.0);
    }
    for (asked, what) in [
        (StepInput::default(), Action::Idle),
        (StepInput { up: true, ..StepInput::default() }, Action::LookUp),
        (StepInput { down: true, ..StepInput::default() }, Action::LookDown),
    ] {
        for _ in 0..10 {
            lion.step(&asked, &floor, 7500.0);
        }
        assert_eq!(lion.action(), what, "the key asked at the bottom is the ground pose it asks");
        let sprite = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal)
            .unwrap_or_else(|| panic!("{what:?}: standing on his seabed draws the level's own ground picture"));
        assert_eq!(
            (sprite.src[2], sprite.src[3]),
            cell,
            "{what:?}: drawn on the cell the level spells its walk and its stand on"
        );
        assert!(lion_body(&level, &lion, None).is_some(), "{what:?}: a body the world can meet, not just a picture");
    }
}

/// THE ARRIVAL AT THAT SAME SEABED IS NOT A SNAP INTO THE STAND. The
/// family's own hand-off word — `A_SWIM(1)=AC_DUP →A_STAND` — names the
/// state his feet are met with, and the owner asked for it by what it
/// looks like (2026-12-14: *"i dont see animation of 'landing' at the
/// bottom"*). Read at the shipped bundle: at that moment his picture
/// comes from `[A_STAND]`'s cells — art that begins folded and ends
/// upright — and he keeps a body the world can meet while it plays; when
/// its rows are out he stands on the cell his walk is spelled on, which
/// is the pin above. The no-GPU half of this law, the state and its
/// clock and what outranks it, is
/// `lion::tests::the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names`.
#[test]
fn a_lion_arriving_at_the_bottom_of_a_water_level_draws_the_stand_his_word_names() {
    let Some((_device, level)) = belt_bundle_at("ena-03") else {
        eprintln!("skip: no GPU adapter for ENA.03's art");
        return;
    };
    let walk = find_timeline(&level.manifest.animations, "A_WALK", "walk").expect("ENA spells its walk A_WALK");
    let medium = crate::lion::load_swim_medium(&level.manifest.animations)
        .expect("ENA's family is read from the shipped bundle");
    let (stand_sheet, stand_rows) = medium
        .stand
        .as_ref()
        .map(|state| (state.sheet.clone(), state.timeline.len()))
        .expect("the stand the family's own hand-off word names");
    assert_eq!(stand_rows, 11, "one pass of eleven rows, as this level spells it");

    // The way a player gets there: the down key AIMED and the swim key
    // DRIVEN sinks a body in this medium (the control order of
    // 2026-12-16 — `lion::swim::gait_intent` asks that pair, and the
    // vertical aim alone moves nothing), and the bottom answers with the
    // family's `AC_DUP`.
    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    lion.set_swim_medium(medium);
    // Down to the seabed, and stopped at the tick his feet get there:
    // the performance asked about here lasts one pass of its rows.
    let mut sinking = 0;
    while !lion.grounded() && sinking < 900 {
        let sinking_keys = StepInput { down: true, jump_held: true, ..StepInput::default() };
        lion.step(&sinking_keys, &floor, 7500.0);
        sinking += 1;
    }
    assert!(lion.grounded(), "his feet are on the level's seabed");
    assert!(lion.stand_playback().is_some(), "and the stand that word names is what is running");

    // Drawn from the stand's cells and no others — and with a body, so
    // the fauna of this level meets a lion, not the water.
    let drawn_at = |sheet: &str| {
        let sprite = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal).expect("a picture is drawn");
        level
            .manifest
            .sheets
            .iter()
            .find(|s| s.name == sheet)
            .expect("the level carries that art")
            .frames
            .iter()
            .any(|f| [sprite.src[0], sprite.src[1], sprite.src[2], sprite.src[3]] == [f.left, f.top, f.width, f.height])
    };
    assert!(drawn_at(&stand_sheet), "the arrival draws `[A_STAND]`, the record the word names");
    assert!(!drawn_at(&walk.sheet), "…and not the ground picture he is not standing in yet");
    assert!(lion_body(&level, &lion, None).is_some(), "a body the world can meet, while the art runs");

    // Out of its rows he is where the pin above leaves him: the cell his
    // walk stands on, which is the one body a level of this shape has.
    for _ in 0..120 {
        lion.step(&StepInput::default(), &floor, 7500.0);
    }
    assert!(lion.stand_playback().is_none(), "one pass of the arrival, and no more");
    let cell = {
        let frame =
            &level.manifest.sheets.iter().find(|s| s.name == walk.sheet).expect("the walk's own sheet").frames[0];
        (frame.width, frame.height)
    };
    let sprite = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal)
        .expect("standing on his seabed draws the level's own ground picture");
    assert_eq!((sprite.src[2], sprite.src[3]), cell, "back to the cell his walk is spelled on");
}

#[test]
fn the_way_out_of_the_water_is_the_only_lion_sheet_drawn_left_facing() {
    // Every other sheet of the lion's is drawn right-facing, so he
    // flips when he faces left — and since `A_WPAD` writes no direction
    // of its own, the fall in draws whichever way he was going.
    for sheet in ["walk", "idle", "jump", "climb", "climb_r", "look_up", "look_dn", "stone", "wet"] {
        assert!(lion_mirrored(sheet, Facing::Left), "{sheet}: flips when he faces left");
        assert!(!lion_mirrored(sheet, Facing::Right), "{sheet}: as authored when he faces right");
    }
    // `dry` is the exception: its frames put his muzzle on the LEFT of
    // each one, and `A_WYJSCIE` turns him left, so it is drawn as
    // authored then and mirrored only against that turn.
    assert!(!lion_mirrored("dry", Facing::Left), "the way out: as authored, facing left");
    assert!(lion_mirrored("dry", Facing::Right), "the way out: mirrored if he faces right");
}
