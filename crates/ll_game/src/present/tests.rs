use super::*;
use crate::lion::{ENERGY_AT_START, PHYS_DT, StepInput};
use crate::terrain::Terrain;
use crate::tunables::Tunables;

/// A ground line's point, as the level's own records spell one.
fn pt(across: i32, line: i32) -> ll_format::manifest::PointI32 {
    ll_format::manifest::PointI32 { left: across, top: line }
}

use crate::attached_pictures;
use crate::config;
use crate::playback::stretch_deflation;
use ll_format::manifest::Manifest;
use ll_render::Renderer;
use std::path::Path;
/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}

/// The other bundle this pin needs: the cloud wall is RAN.01's.
fn ran_01() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}

/// THE CLOUD WALL PLAYS THE ROWS ITS OWN RECORD WRITES (the user,
/// 2026-12-10: "clouds should be animated"). RAN.01 hangs 184 `chmury.des`
/// pictures on its `plan2` plane — scroll (70,70) — and the level's own
/// read stands a body of this engine behind every one of them
/// (`level_build::actors`, then `Creature::sit_in_the_picture`), which both
/// takes them out of the melee and walks their rows. But the draw asked
/// `world.object_anims`, and `level_build::object_animator` answers `None`
/// for an Actor-owned placement — so the plane pass fell to its fallback,
/// the first frame of the first state, and the level's whole cloud wall
/// stood frozen at frame 0 for as long as you looked at it: 184 placements
/// whose records write 21 rows (90 of them 12 rows) at 500 ms each, drawn
/// as one still picture.
///
/// WHAT THIS PINS is the question `the_plane_pictures_frame` answers, and
/// both of its readings: the frozen one, kept as the cited fallback it is,
/// and the rows. The picture's POSITION is not in question here and does
/// not move: the wall stays where the level hung it, at the authored post
/// plus the plane's own drift, because the records' own bounds say the
/// drift is the plane's, not each cloud's (see the law,
/// docs/engine-conventions.md §A PLANE'S PICTURES MOVE THROUGH THEIR
/// FRAMES, NOT ALONG THE PLANE).
#[test]
fn the_clouds_the_level_hung_on_its_plane_play_their_own_rows() {
    let manifest = ran_01();
    let (object_index, cloud) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == "ZWIERZ" && object.plane == Some(1))
        .expect("RAN.01 hangs its cloud wall on its `plan2` plane");
    assert_eq!(crate::rides_a_plane(&manifest.layers, cloud), Some(1), "and the engine agrees it rides that plane");
    assert_eq!(manifest.layers[1].scroll, [70, 70], "whose own scroll is the wall's pace");
    let rows = cloud.anims.get(crate::creatures::run_anim_index(cloud)).expect("the cloud's own state");
    assert!(
        rows.timeline.len() > 1 && rows.timeline.iter().any(|(_, ms, _)| *ms > 0),
        "the record is a run of rows, not a still picture: {} rows",
        rows.timeline.len()
    );
    let named: Vec<usize> = rows.timeline.iter().map(|(frame, _, _)| *frame).collect();
    assert!(named.iter().any(|frame| *frame != named[0]), "and they name more than one frame: {named:?}");

    // THE FROZEN PATH, cited rather than dropped: with no body and no
    // animator the answer is the first state's still frame, forever. This
    // is what every one of the 184 drew before the word.
    let mut no_animator = None;
    for _ in 0..200 {
        assert_eq!(the_plane_pictures_frame(cloud, &mut no_animator, None, PHYS_DT), Some((named[0], false)));
    }

    // THE ROWS. The body the level's own read stands behind the placement
    // (`level_build::actors` builds it from this same record), walked on
    // the one call the game and the headless sim both use for it.
    let sheet = manifest
        .sheets
        .iter()
        .find(|baked| baked.name == rows.sheet)
        .expect("the cloud's sheet is baked into the bundle");
    let rest = &sheet.frames[crate::creatures::rest_frame(cloud)];
    let mut animal = crate::creatures::Creature::from_placed(
        object_index,
        cloud,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("a cloud the level placed is an actor, and the level put it in its picture");
    animal.sit_in_the_picture();
    let mut seen: Vec<usize> = Vec::new();
    let mut asked: Vec<(usize, bool)> = Vec::new();
    for _ in 0..rows.timeline.len() * 40 {
        animal.advance_playback(cloud, PHYS_DT);
        let (frame, mirrored) =
            the_plane_pictures_frame(cloud, &mut no_animator, Some(&animal), PHYS_DT).expect("the wall draws");
        if !seen.contains(&frame) {
            seen.push(frame);
        }
        asked.push((frame, mirrored));
    }
    assert!(
        seen.len() >= rows.timeline.len() - 2,
        "the wall walks its record's frames, not one of them: {} of {} seen",
        seen.len(),
        rows.timeline.len()
    );
    for (frame, mirrored) in &asked {
        let on_row = rows.timeline.iter().find(|(named_frame, _, _)| *named_frame == *frame);
        assert!(on_row.is_some(), "the wall draws {} which its record never names", frame);
        // The row's OWN mirror flag, not the body's travel: the picture
        // never moves, so there is no direction for it to face along.
        assert_eq!(*mirrored, on_row.expect("the row again, just asked").2, "mirrored as the row authored it");
    }

    // THE DIFFERENCE THAT MATTERS, pinned so it cannot be "tidied" back:
    // the same body asked the way a fighting animal is asked
    // (`current_frame`) mirrors by which way it travels, and a cloud built
    // facing its art's natural way — left, `creatures::from_placed`'s own
    // default — would answer the OPPOSITE mirror on every row this record
    // leaves unflipped. The wall would have spent the game facing the way
    // the level did not draw it.
    let (drawn_frame, drawn_mirror) =
        the_plane_pictures_frame(cloud, &mut no_animator, Some(&animal), PHYS_DT).expect("the wall draws");
    let (_, body_frame, body_mirror) = animal.current_frame(cloud);
    assert_eq!(body_frame, drawn_frame, "the frames are the body's, either way");
    assert_ne!(
        body_mirror, drawn_mirror,
        "and the mirror is not: the animal's is its travel ({body_mirror}), the wall's is its row ({drawn_mirror})"
    );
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
/// The second half of a spent life's cut travels, at a real pace, and
/// it starts when the air goes out. The user, at the black screen
/// (2026-11-30): "second part of animation shouldnt be centred, lion
/// without air should go right"; then, at a travel spread over the
/// length of the cut — "animation is ok, but it runing slower than
/// animation indicate"; then, at a carry that began at the moment the
/// life was spent and eased to a stop — "now it doing some jump right
/// and walking in place". So: the puffing half keeps the centre line
/// the original framed it by, the carry starts AT the first deflated
/// row, and it goes at a picture-share per SECOND of the animation
/// (`DEFLATION_CARRY_VIEW_PER_S`) whatever length the tune gave the
/// cut and whatever pace its rows are held at.
#[test]
fn the_deflated_half_of_a_lost_life_s_cut_travels_at_its_own_pace() {
    let manifest = zaria();
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == "death").expect("the deflation's sheet");
    let timeline =
        manifest.animations.iter().find(|timeline| timeline.state == "A_DEAD").expect("the deflation's rows");
    let (view_width, view_height) = (640.0, 360.0);
    let rows = &timeline.timeline[..];
    // The cut's own clock: the seconds since the air went out, its
    // rows at the pace they are played at — the same arithmetic the
    // game's picture is framed by.
    let clock = |rows: &[(usize, u32)], row: usize| {
        let written: f32 = rows[..row].iter().map(|(_, duration)| *duration as f32).sum();
        written / rows::ROW_MS_IN_S - deflation_way_in_seconds(rows)
    };
    // Where the row timeline cut is on stands — his own centre line in the
    // picture.
    let centre = |rows: &[(usize, u32)], row: usize| {
        let (frame_index, _) = rows[row];
        let frame = &sheet.frames[frame_index];
        let duration =
            death_cut_placement(frame, sheet, clock(rows, row), view_width, view_height, &Tunables::default());
        duration[0] + frame.anchor.left as f32 * (view_height / 200.0)
    };
    let first = rows
        .iter()
        .position(|(frame_index, _)| *frame_index >= DEFLATION_STREAK_FRAME)
        .expect("the deflation has its deflated half");
    // The puffing half: one centre line, the original's framing, and
    // NO JUMP — the row the air goes out at is still centred.
    for row in 0..=first {
        assert!(
            (centre(rows, row) - view_width / 2.0).abs() < 1e-3,
            "the puffing half holds the centre of the picture: row {row}"
        );
    }
    // And it travels: every second of the animation carries him the
    // same share of the picture, monotonically, to timeline limit. Measured
    // on ONE frame, so what is compared is the carry and not the
    // frame's own anchor.
    let one = |rows: &[(usize, u32)], row: usize| {
        let frame = &sheet.frames[DEFLATION_STREAK_FRAME];
        death_cut_placement(frame, sheet, clock(rows, row), view_width, view_height, &Tunables::default())[0]
    };
    let carried = |rows: &[(usize, u32)], row: usize| one(rows, row) - one(rows, first);
    for row in first + 1..rows.len() {
        let seconds = clock(rows, row) - clock(rows, row - 1);
        let step = carried(rows, row) - carried(rows, row - 1);
        assert!(
            (step - DEFLATION_CARRY_VIEW_PER_S * view_width * seconds).abs() < 1e-3,
            "row {row} carries him for its own seconds: {step}"
        );
    }
    assert!(
        carried(rows, rows.len() - 1) <= DEFLATION_CARRY_VIEW * view_width + 1e-3,
        "the carry stays inside the cut"
    );
    // THE LAW the second complaint asked for: the speed belongs to the
    // animation's clock, never to the number of its rows. The same
    // picture crossed at TWICE the row length travels at the same
    // speed — so timeline cut held to timeline tune cannot slow the lion down by
    // holding its rows, and timeline cut played at the rows' own pace cannot
    // speed him up.
    let slow: Vec<(usize, u32)> = timeline
        .timeline
        .iter()
        .enumerate()
        .map(|(row_index, (frame_index, duration))| {
            (*frame_index, if row_index >= first { duration * 2 } else { *duration })
        })
        .collect();
    for half in 0..=(rows.len() - 1 - first) / 2 {
        assert!(
            (carried(&slow, first + half) - carried(rows, first + half * 2)).abs() < 1.0,
            "longer rows never speed the picture up: row {half}"
        );
    }
    // NO WALKING IN PLACE: held to its tune the cut runs long, and it
    // must still be carrying him at its LAST row — the limit is
    // reached with the cut, not halfway through it.
    let held = stretch_deflation(timeline, 14.8);
    let held_rows = &held.timeline[..];
    let last = held_rows.len() - 1;
    let last_step = clock(held_rows, last) - clock(held_rows, last - 1);
    assert!(
        (one(held_rows, last) - one(held_rows, last - 1) - DEFLATION_CARRY_VIEW_PER_S * view_width * last_step).abs()
            < 1e-3,
        "the last row of the longest cut still carries him"
    );
    // And the pace is timeline real one: timeline lion blown across the picture,
    // crossing most of it over the deflated half of the cut, at timeline
    // share of the picture per second you can see with the eye.
    let crossed = carried(held_rows, last) / view_width;
    let ran = clock(held_rows, last);
    assert!(crossed > 0.5, "the deflated half crosses the picture: {crossed}");
    assert!(crossed / ran > 0.03, "a share of the picture a second is a walk, not a crawl: {}", crossed / ran);
}
/// Where that picture belongs. The animal it is written under WALKS —
/// the rhino patrols `bounds=1680,1950` from the post at 1700 — so
/// the one place the picture can mean anything for the rest of the
/// level is where the animal fell. And its place is the one its own
/// death art draws: `A_DEAD` throws the body off and leaves the
/// armour on the ground, and the picture's art sits pixel-for-pixel
/// at (24, 66) inside frame 9 of `nosorog_0004` — the LAST frame
/// that draws it, a 116x98 frame anchored bottom-centre, which puts
/// that armour at the animal's feet, its 92 px of art spanning
/// body-centre −34…+58 unmirrored. That is exactly what anchoring
/// the picture at its own registration point, −20 for a
/// left-facing animal (left edge −33) and mirrored +20 for a
/// right-facing one (art −59…+33), draws — within a pixel, both
/// ways, which is the authored `PICT,…,20,29` read for the facing
/// the animal actually died in.
#[test]
fn the_rhino_s_picture_is_left_where_its_own_death_art_lays_it() {
    let manifest = zaria();
    let rhino = manifest.objects.iter().find(|object| object.kind == "NOSOROG").expect("ZARIA.01 places a rhino");
    let (picture_index, picture) = attached_pictures(&manifest, rhino).next().expect("and its own picture");
    assert_eq!(rhino.bounds, Some([1680, 1950]), "and the animal it belongs to walks a 270 px beat");

    // While it walks the draw path holds nothing, so the picture is
    // not in the frame at all.
    assert_eq!(left_behind_at(&[], picture_index), None);

    // Beaten at the far end of that beat, lying where ITS FEET
    // stood, facing left: the picture lands as the last frame that
    // draws it draws it — at the feet' level, not at the absolute
    // height the line names.
    let (beaten_at, feet) = (1_930.0, 660.0);
    assert_eq!(
        left_behind_at(&[(picture_index, beaten_at, feet, Facing::Left)], picture_index),
        Some((beaten_at, feet, Facing::Left)),
        "the picture is found by the animal that carried it"
    );
    assert_eq!(
        left_behind_at(&[(picture_index + 1, beaten_at, feet, Facing::Left)], picture_index),
        None,
        "and by no other"
    );
    let (left, top, flipped) = fallen_picture_place(picture, beaten_at, feet, Facing::Left).expect("its own sheet");
    assert_eq!(
        left,
        beaten_at - 20.0,
        "left-facing draws the authored art as written — and its authored 20 px \
         to the LEFT, where the death frames put the armour; +20 is its back"
    );
    assert!(!flipped, "and unmirrored, exactly as those frames draw it");
    assert_eq!(top, feet, "bottom at the feet the body fell at, on any ground");
    assert_ne!(left, picture.pos.left as f32, "not at the coordinates its line names — that post is 230 px away");
    let (left, _, flipped) = fallen_picture_place(picture, beaten_at, feet, Facing::Right).expect("the other face");
    assert_eq!(left, beaten_at + 20.0, "right-facing mirrors the whole of it");
    assert!(flipped, "and draws the armour mirrored, as the death frames do");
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

    // The way a player gets there: the down key sinks a body in this
    // medium, and the bottom answers with the family's `AC_DUP`.
    let floor = Terrain::from_polylines(&[vec![pt(0, 564), pt(7500, 564)]], 574.0);
    let mut lion = Lion::new(3000.0, 300.0, Tunables::default());
    lion.set_ground_picture(Some(&walk.sheet), None);
    lion.set_swim_medium(medium);
    // Down to the seabed, and stopped at the tick his feet get there:
    // the performance asked about here lasts one pass of its rows.
    let mut sinking = 0;
    while !lion.grounded() && sinking < 900 {
        lion.step(&StepInput { down: true, ..StepInput::default() }, &floor, 7500.0);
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

/// A water-line track's test frame: a ring row (`water_line=Some`) or a
/// frame with no ring (`None`), `frame_height` tall, its art filling its
/// cell — the shape `build_water_tracks` reads off a swimmer's sheet.
fn wf(water_line: Option<i32>, frame_height: u32) -> ll_format::manifest::SpriteFrame {
    ll_format::manifest::SpriteFrame {
        left: 0,
        top: 0,
        width: 10,
        height: frame_height,
        ink: None,
        anchor: ll_format::manifest::PointI32 { left: 5, top: frame_height as i32 },
        source_anchor: ll_format::manifest::PointI32 { left: 5, top: 5 },
        water_line,
    }
}
#[test]
fn water_track_interpolates_the_dive_between_rings() {
    // Ring at 93, a ring-less dive segment (the art has no water
    // there), then a ring at 15: the dive gets a virtual water
    // line that steps smoothly from one real ring to the next.
    let frames = vec![wf(Some(93), 100), wf(None, 16), wf(None, 20), wf(Some(15), 22)];
    assert_eq!(water_track(&frames), vec![93, 67, 41, 15]);
}
#[test]
fn water_track_holds_edges_and_falls_back_to_feet() {
    let frames = vec![wf(None, 10), wf(Some(20), 22), wf(None, 12)];
    assert_eq!(water_track(&frames), vec![20, 20, 20], "no interpolation past the ends");
    let dry = vec![wf(None, 13), wf(None, 20)];
    assert_eq!(water_track(&dry), vec![12, 19], "no rings at all: foot lines");
}
/// The taller leap the player asked for (2026-12-01: "fishes should
/// jumb bit higher") is a stretch of the art's OWN rise, not a new
/// animation: the lift is a fraction of the frame's ring row, so the
/// top of each of the level's two leaps gains over twenty px while the
/// frames that hold the fish at the surface — most of its loop — are
/// not moved at all.
#[test]
fn the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not() {
    let manifest = zaria();
    let mut sheets = 0;
    for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
        for anim in &object.anims {
            let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                continue;
            };
            let track = water_track(&sheet.frames);
            let rest = *track.iter().min().expect("a swimmer sits at the surface");
            let apex = *track.iter().max().expect("a swimmer leaps");
            assert!(
                swimmer_lift_px(rest, Tunables::default().swimmer_leap_stretch) <= 2.5,
                "{}: the fish at its own surface (ring {rest}) must not move",
                sheet.name
            );
            assert!(
                (swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch) - apex as f32 * SWIMMER_LEAP_STRETCH)
                    .abs()
                    < 0.01,
                "{}: the top of its leap (ring {apex}) is stretched by the constant",
                sheet.name
            );
            assert!(
                swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch) >= 20.0,
                "{}: a {} px leap must visibly gain height, not {:.1}",
                sheet.name,
                apex,
                swimmer_lift_px(apex, Tunables::default().swimmer_leap_stretch)
            );
            sheets += 1;
        }
    }
    assert!(sheets >= 2, "both of the level's fish are checked");
    assert_eq!(
        swimmer_lift_px(0, Tunables::default().swimmer_leap_stretch),
        0.0,
        "a frame with no rise above the line lifts nothing"
    );
    assert_eq!(
        swimmer_lift_px(-4, Tunables::default().swimmer_leap_stretch),
        0.0,
        "and one drawn below it lifts nothing"
    );
}
/// And the taller leap must not lift the water with it (the user,
/// same day, on the first version of this: "with fish high water
/// discharge point is above water"). The ring row IS the surface —
/// the splash the artist painted at it, the very ellipse the cook read
/// as `water_line` — so the frame is split there: everything above the
/// row rises with the leap, the row and what it paints stay exactly
/// where the placement put them.
#[test]
fn the_fish_s_own_splash_stays_at_the_water_while_its_body_rises() {
    let frame = wf(Some(94), 100);
    let parts = swimmer_parts(&frame, 94, 10.0, 680.0, Tunables::default().swimmer_leap_stretch);
    assert_eq!(parts.len(), 2, "the body and the surface are drawn apart");
    assert_eq!(parts[0].src, [0, 0, 10, 94], "the body is the rows above the ring");
    assert!(
        (parts[0].foot_line - (680.0 - 94.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
        "and it is lifted with the leap: {}",
        parts[0].foot_line
    );
    assert_eq!(parts[1].src, [0, 94, 10, 6], "the surface is the ring row and below it");
    assert_eq!(parts[1].anchor, [5, 0], "placed by its own top row, the ring itself");
    assert_eq!(parts[1].foot_line, 680.0, "and that row never moves");

    // A frame at the surface has nothing above the line to lift, and
    // a frame whose ring is at its foot is all body: the split keeps
    // every one of its rows exactly once.
    let flat = swimmer_parts(&wf(Some(0), 13), 0, 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
    assert_eq!(flat.len(), 1, "nothing above the line to lift");
    assert_eq!(flat[0].src, [0, 0, 10, 13], "the whole frame at the line");
    assert_eq!(flat[0].foot_line, 680.0, "and the surface never moves");
    let deep = swimmer_parts(&wf(None, 13), 20, 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
    assert_eq!(deep.len(), 1, "a ring past the foot: no surface slice to leave");
    assert_eq!(deep[0].src, [0, 0, 10, 13], "such a frame is drawn as one piece");
    assert_eq!(deep[0].anchor, [5, 20], "pinned by the virtual ring, as it always was");
    assert!(
        (deep[0].foot_line - (680.0 - 20.0 * SWIMMER_LEAP_STRETCH)).abs() < 0.01,
        "and lifted by the rise that ring stands at, not by its own height: {}",
        deep[0].foot_line
    );

    // Over the level's own fish: every row of every frame is still
    // drawn exactly once, and the row that paints the surface stays
    // on the water in every one of its frames.
    let manifest = zaria();
    let mut ringed = 0;
    for object in manifest.objects.iter().filter(|object| creatures::is_swimmer(object)) {
        for anim in &object.anims {
            let Some(sheet) = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet) else {
                continue;
            };
            let track = water_track(&sheet.frames);
            for (frame_index, frame) in sheet.frames.iter().enumerate() {
                let parts =
                    swimmer_parts(frame, track[frame_index], 0.0, 680.0, Tunables::default().swimmer_leap_stretch);
                let mut rows: Vec<(u32, u32)> = parts.iter().map(|part| (part.src[1], part.src[3])).collect();
                rows.sort();
                let mut at = frame.top;
                for (start, len) in rows {
                    assert_eq!(start, at, "{} frame {frame_index}: rows tiled once, no gap", sheet.name);
                    at += len;
                }
                assert_eq!(at, frame.top + frame.height, "{} frame {frame_index}: every row drawn once", sheet.name);
                if frame.water_line == Some(track[frame_index]) && track[frame_index] < frame.height as i32 {
                    assert!(
                        parts.iter().any(|part| part.src[1] == frame.top + frame.water_line.unwrap() as u32
                            && part.anchor[1] == 0
                            && part.foot_line == 680.0),
                        "{} frame {frame_index}: its own surface row must not move",
                        sheet.name
                    );
                    ringed += 1;
                }
            }
        }
    }
    assert!(ringed >= 20, "the frames that paint the surface are checked: {ringed}");
}
fn plan(layer_width: u32, layer_height: u32, scroll: [u32; 2]) -> BakedLayer {
    BakedLayer {
        name: "plan".into(),
        depth: 0,
        png: String::new(),
        size: ll_format::manifest::SizeU32 { width: layer_width, height: layer_height },
        scroll,
    }
}
/// ZARIA.01's own `speed=39,40;85,66;100,100`: every plan moves at
/// its authored percent, so the backdrop drifts relative to the
/// player on both axes — and the main backdrop (100,100) stays
/// pinned to the world where it stands.
#[test]
fn each_plan_drifts_at_its_authored_percent() {
    let (world_width, world_height) = (2240.0, 700.0);
    let (far, main) = (plan(960, 475, [39, 40]), plan(2240, 700, [100, 100]));
    let from = FollowCam::new(600.0, 640.0, 640.0, 360.0, world_width, world_height, Tunables::default());
    let to = FollowCam::new(1600.0, 200.0, 640.0, 360.0, world_width, world_height, Tunables::default());
    let (delta_across, delta_down) = (to.left - from.left, to.top - from.top);
    assert!(delta_across > 0.0 && delta_down < 0.0, "the test camera moved right and up");

    for (layer, percent) in [(&far, 0.39), (&main, 1.0)] {
        let (left, _) = backdrop_anchor(layer, &from, world_height);
        let (right_edge, _) = backdrop_anchor(layer, &to, world_height);
        // Screen-relative, the layer follows the camera at its percent.
        let drift = (right_edge - left) - delta_across;
        assert!(
            (drift + delta_across * percent).abs() < 0.01,
            "{} drifted {drift}, expected {}",
            layer.name,
            -delta_across * percent
        );
    }
}
/// The vertical half of the same authored pair: where a plan has
/// room to move, it drifts up and down at its percent (85,66 does
/// here) — that is what makes the backdrop answer all four
/// directions, not only the sideways scroll. On screen it must lag
/// the camera at exactly 66%.
#[test]
fn a_plan_with_room_drifts_vertically_at_its_percent_too() {
    let (world_width, world_height) = (2240.0, 700.0);
    let mid = plan(960, 600, [85, 66]);
    // Cameras low in the level, where the mid plan is not held by
    // the never-uncovers-the-top rule.
    let from = FollowCam::new(600.0, 700.0, 640.0, 360.0, world_width, world_height, Tunables::default());
    let to = FollowCam::new(600.0, 416.0, 640.0, 360.0, world_width, world_height, Tunables::default());
    assert!(to.top < from.top, "the test camera moved up");
    let delta_down = to.top - from.top;

    let start_offset = backdrop_anchor(&mid, &from, world_height).1 - from.top;
    let end_offset = backdrop_anchor(&mid, &to, world_height).1 - to.top;
    assert!(
        ((end_offset - start_offset) + delta_down * 0.66).abs() < 0.01,
        "the mid plan must lag the camera vertically at 66%: got {}, wanted {}",
        end_offset - start_offset,
        -delta_down * 0.66
    );
}
/// A backdrop never leaves the view uncovered, whichever way the
/// camera went: the tiles always span it sideways, and no layer
/// starts below the top edge.
#[test]
fn backdrops_always_cover_the_view() {
    let (world_width, world_height) = (2240.0, 700.0);
    let plans = [plan(960, 475, [39, 40]), plan(960, 600, [85, 66])];
    for (tx, ty) in [
        (0.0, 700.0),    // bottom-left corner of the level
        (2240.0, 0.0),   // top-right corner
        (1120.0, 350.0), // mid-air centre
    ] {
        let camera = FollowCam::new(tx, ty, 640.0, 360.0, world_width, world_height, Tunables::default());
        for layer in &plans {
            let tiles = backdrop_tiles(layer, &camera, world_height);
            assert!(!tiles.is_empty(), "no tiles drawn for {}", layer.name);
            let left = tiles.iter().map(|tile| tile[0]).fold(f32::MAX, f32::min);
            let right = tiles.iter().map(|tile| tile[0] + layer.size.width as f32).fold(0.0, f32::max);
            let top = tiles.iter().map(|tile| tile[1]).fold(f32::MAX, f32::min);
            assert!(
                left <= camera.left + 0.01 && right >= camera.left + camera.view_width - 0.01,
                "{} must span the view sideways",
                layer.name
            );
            assert!(top <= camera.top + 0.01, "{} must not uncover the top", layer.name);
        }
    }
}
#[test]
fn a_column_of_water_is_tiled_from_its_own_repeat_at_any_scroll() {
    // The authored STRUMIEN strip and the repeat its art actually
    // repeats at (measured from the sheet; mechanics names it).
    const STRIP_HEIGHT: u32 = 349;
    const REPEAT_PX: u32 = 27;
    assert_eq!(mechanics::COLUMN_PATTERN_PX, REPEAT_PX);
    assert_eq!(mechanics::COLUMN_SPEED_PX_PER_S, REPEAT_PX as f32 * 6.0);

    for scroll in [0.0f32, 0.4, 1.0, 37.7, 348.9, 349.0, 1_000.3, -25.0] {
        let mut pieces = column_pieces(STRIP_HEIGHT, REPEAT_PX, scroll);
        pieces.sort_by(|first_piece, second_piece| first_piece.2.total_cmp(&second_piece.2));
        let mut at = 0.0f32;
        for (row, rows, dy) in pieces {
            assert!((dy - at).abs() < 0.001, "scroll {scroll}: the column is left open at y={at}..{dy}");
            assert!(
                row + rows <= REPEAT_PX,
                "scroll {scroll}: source rows {row}..{} leave the strip's repeat",
                row + rows
            );
            at = dy + rows as f32;
        }
        assert!(
            (at - STRIP_HEIGHT as f32).abs() < 0.001,
            "scroll {scroll}: the column is not covered (stopped at {at})"
        );
    }

    // A whole repeat of scroll is the same picture: the wrap happens
    // at the distance the art repeats at, so it cannot show.
    assert_eq!(column_pieces(STRIP_HEIGHT, REPEAT_PX, REPEAT_PX as f32), column_pieces(STRIP_HEIGHT, REPEAT_PX, 0.0));
    assert_eq!(
        column_pieces(STRIP_HEIGHT, REPEAT_PX, 1_000.3),
        column_pieces(STRIP_HEIGHT, REPEAT_PX, 1_000.3 - 37.0 * REPEAT_PX as f32)
    );
    // The water runs DOWN the column: one more pixel of scroll
    // shows, at every height, the row of the repeat that was one
    // pixel ABOVE that height before.
    let at0 = column_pieces(STRIP_HEIGHT, REPEAT_PX, 0.0);
    assert_eq!(column_row_at(&at0, 0), 0, "no scroll draws the repeat from its top");
    for height in [1u32, 7, 26, 27, 100, STRIP_HEIGHT - 1] {
        let scrolled = column_pieces(STRIP_HEIGHT, REPEAT_PX, 1.0);
        assert_eq!(
            column_row_at(&scrolled, height),
            column_row_at(&at0, height - 1),
            "scroll +1 must carry the pattern down to y={height}, not up"
        );
    }
    // A frame shorter than the repeat still draws its whole box.
    let short = column_pieces(4, REPEAT_PX, 13.0);
    assert_eq!(short.iter().map(|piece| piece.1).sum::<u32>(), 4);
}
/// Which row of the strip's repeat a column tiling shows at height
/// `height` inside the column's box.
fn column_row_at(pieces: &[(u32, u32, f32)], height: u32) -> u32 {
    pieces
        .iter()
        .find(|(_, rows, top)| *top as u32 <= height && height < *top as u32 + *rows)
        .map(|(row, ..)| *row)
        .expect("the column is drawn at every height")
}
/// Belt art in hand, or nothing to say: skip like the ll_render
/// offscreen tests skip without an adapter. The device stays alive
/// with the returned assets — the TexIds are its ids.
fn belt_bundle() -> Option<(Renderer, assets::LevelAssets)> {
    belt_bundle_at("zaria-01")
}
fn belt_bundle_at(slug: &str) -> Option<(Renderer, assets::LevelAssets)> {
    let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
        return None;
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
    let level = assets::load(&mut renderer, &dir).expect("the cooked bundle loads");
    Some((renderer, level))
}
/// The belt's own placement math, for the tests that ask where a part
/// stands: the same hug to the screen's bottom corners `hud_sprites`
/// runs, at a launch's share of the 320×200 canvas. A test that
/// expects a part somewhere ELSE — the won crown stands in the
/// middle — says what the record's place was by this, and names the
/// ask that overrode it.
fn belt_place(camera: &FollowCam, hud_scale: f32) -> impl Fn(i32, i32) -> (f32, f32) {
    let share = camera.view_width / SCREEN_W * hud_scale;
    move |authored_left: i32, authored_top: i32| {
        let screen_left = if (authored_left as f32) < SCREEN_W / 2.0 {
            camera.left + authored_left as f32 * share
        } else {
            camera.left + camera.view_width - (SCREEN_W - authored_left as f32) * share
        };
        (screen_left, camera.top + camera.view_height - (SCREEN_H - authored_top as f32) * share)
    }
}
/// The belt law as a list (P0 characterization for the present
/// module): the head first, then the lives digits, the corner slot
/// LAST — later = on top is list position, so everything authored
/// for the right half of the screen forms a suffix. The head is the
/// energy meter (first frame at full, last at empty), lives are one
/// frame per digit, the bowl is one more entry of the equipment
/// cycle. And the launch's default share: authored px against
/// HALF the authored screen (`config::DEFAULT_HUD_SCALE`),
/// identical at any view size.
/// The reading a belt test asks with: the run's numbers in the shape
/// `hud_sprites` is handed. Nothing has been won — true of every belt
/// test that is not about the crown, which name the crown's own halves
/// (`crown_parts`, `crown_won_at`) themselves.
fn a_belt_reading(energy: f32, full: f32, lives: u32) -> HudReading {
    HudReading { energy, full, lives, crown_parts: 0, crown_won_at: None, phys_steps: 0 }
}

#[test]
fn the_belt_draws_head_lives_then_the_slot_at_half_the_authored_share() {
    let Some((_device, level)) = belt_bundle() else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let scale = camera.view_width / 320.0 * 0.5;
    let inv = Inventory::starting();
    let sprites = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    assert!(!sprites.is_empty(), "the belt draws from the real bundle");
    let right = |sprite: &Sprite| sprite.dst[0] >= camera.left + camera.view_width / 2.0;
    let flags: Vec<bool> = sprites.iter().map(right).collect();
    let cut = flags.iter().position(|held| *held).expect("the held tool draws in the right corner");
    assert!(
        flags[..cut].iter().all(|held| !*held) && flags[cut..].iter().all(|held| *held),
        "the right half of the belt is a suffix: head and lives first, slot last"
    );
    for sprite in &sprites {
        assert!(
            (sprite.dst[2] - sprite.src[2] as f32 * scale).abs() < 0.01
                && (sprite.dst[3] - sprite.src[3] as f32 * scale).abs() < 0.01,
            "every belt piece rides at the half-screen scale, whatever the view"
        );
    }
    let energia =
        level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_energia").expect("the belt names its head sheet");
    assert_eq!(
        sprites[0].src,
        [energia.frames[0].left, energia.frames[0].top, energia.frames[0].width, energia.frames[0].height],
        "full energy is the sheet's first frame"
    );
    let drained = hud_sprites(&inv, &level, &camera, &a_belt_reading(0.0, 0.0, 5), config::DEFAULT_HUD_SCALE);
    let last = energia.frames.last().expect("the meter has frames");
    assert_eq!(
        drained[0].src,
        [last.left, last.top, last.width, last.height],
        "an empty lion is the meter's last frame"
    );
    let twelve = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 12),
        config::DEFAULT_HUD_SCALE,
    );
    assert_eq!(
        twelve.iter().filter(|sprite| !right(sprite)).count(),
        1 + 2,
        "the head and two digits for a two-digit lives count"
    );
    let mut fruit = Inventory::starting();
    fruit.add(ItemKind::Coconut);
    for _ in 0..8 {
        if fruit.selected() == Some(ItemKind::Coconut) {
            break;
        }
        fruit.cycle_selected();
    }
    assert_eq!(fruit.selected(), Some(ItemKind::Coconut), "the bowl is one more entry of the cycle, never an override");
    let with_fruit = hud_sprites(
        &fruit,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    assert_eq!(
        with_fruit.iter().filter(|sprite| right(sprite)).count(),
        1 + 2,
        "the slot is the bowl plus its zero-padded count"
    );
}
/// The same belt law on the level that SPELLS its digit strips
/// differently: ZARIA.02's `belka.des` names `LIT`T/`LIT`M where
/// ZARIA.01 names `CYFRYD`/`CYFRY_M` (both "digits", the same
/// ten-glyph strips). The roles are the level-constant law, so the
/// lives number and the fruit count draw here exactly as they do
/// there — one digit per frame at the authored place. Since 2026-12-06
/// the glyphs are the same too: the cook bakes the canonical big
/// digits for every level (`ll_cook::pipeline::INTERFACE_DIGITS`,
/// "zaria 2 should have like zaria 1"), and this test reads whatever
/// frames the bundle carries, so it pins the drawing law either way.
/// The belt's crown part — the one part this
/// level alone places — is another law and another test,
/// `the_crown_a_level_word_wins_stands_in_the_middle_and_blinks`.
#[test]
fn the_belt_of_the_level_that_names_its_digits_differently_draws_the_same_numbers() {
    let Some((_device, level)) = belt_bundle_at("zaria-02") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let placed = |name: &str| level.manifest.hud.iter().find(|part| part.sheet == name);
    let lives_sheet = placed("hud_litt").expect("this belt names its lives digits `litt`");
    assert!(placed("hud_cyfryd").is_none(), "this bundle carries no `cyfryd` at all");
    let inv = Inventory::starting();
    let sprites = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    let head = placed("hud_energia").expect("this belt names its head");
    let share = camera.view_width / 320.0 * config::DEFAULT_HUD_SCALE;
    let at = |authored_left: i32, authored_top: i32| {
        let screen_left = if (authored_left as f32) < 160.0 {
            camera.left + authored_left as f32 * share
        } else {
            camera.left + camera.view_width - (320.0 - authored_left as f32) * share
        };
        (screen_left, camera.top + camera.view_height - (200.0 - authored_top as f32) * share)
    };
    let (_, lives_line) = at(lives_sheet.left, lives_sheet.top);
    let lives: Vec<&Sprite> = sprites.iter().filter(|sprite| (sprite.dst[1] - lives_line).abs() < 0.01).collect();
    assert_eq!(lives.len(), 1, "five lives is one digit of this level's own `litt` strip");
    assert_eq!(lives[0].dst[0], at(lives_sheet.left, lives_sheet.top).0, "at the authored place");
    let strip = level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_litt").expect("the strip is cooked");
    let digit_five = &strip.frames[5];
    assert_eq!(
        lives[0].src,
        [digit_five.left, digit_five.top, digit_five.width, digit_five.height],
        "the digit is the fifth frame of the strip"
    );
    let (_, head_line) = at(head.left, head.top);
    assert!(
        sprites.iter().any(|sprite| (sprite.dst[1] - head_line).abs() < 0.01),
        "the head draws at this belt's own y"
    );
    let mut fruit = Inventory::starting();
    fruit.add(ItemKind::Coconut);
    for _ in 0..8 {
        if fruit.selected() == Some(ItemKind::Coconut) {
            break;
        }
        fruit.cycle_selected();
    }
    assert_eq!(fruit.selected(), Some(ItemKind::Coconut), "the bowl is one entry of the cycle here too");
    let with_fruit = hud_sprites(
        &fruit,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    let count = placed("hud_litm").expect("this belt names its fruit digits `litm`");
    let (_, cy) = at(count.left, count.top);
    assert_eq!(
        with_fruit.iter().filter(|sprite| (sprite.dst[1] - cy).abs() < 0.01).count(),
        2,
        "the count is the zero-padded pair over the bowl, as on zaria-01"
    );
}

/// ONE OF THE FLOCK'S AUTHORED BLOWS WALKS THE HEAD (the user,
/// 2026-12-11, at this level's sky: "on hud i dont see any demage when
/// birds hit baloon with lion"). Measured before that word: the belt
/// drew the run's share of a second full this level's section had
/// raised to 1 357, so one bird's authored `damage=20` was 1.47% of the
/// meter — and `hud/gotowe.png`, this belt's own head, is ten frames of
/// a lion's face, nine steps of 11.1%. At the accepted route the head
/// moved at blows 4, 12, 19, 27, 34 and 42 and not at the hit that had
/// just been taken. Asked now of this level's own belt art and its own
/// prices: the first frame at full, a further frame at one authored 20,
/// and the last frame at five of them. The arithmetic is the records';
/// the art is the level's; and it is one meter, whoever is carrying him
/// (`Lion::health_at_stake`).
#[test]
fn one_of_the_flocks_authored_blows_walks_the_head() {
    let Some((_device, level)) = belt_bundle_at("ran-01") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let inv = Inventory::starting();
    let head = level
        .manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == "hud_gotowe")
        .expect("this belt draws its head from its own `gotowe` strip");
    assert_eq!(head.frames.len(), 10, "the level's own meter is ten frames of a face");
    let frame_shown = |left: f32| -> usize {
        let sprites =
            hud_sprites(&inv, &level, &camera, &a_belt_reading(left, ENERGY_AT_START, 5), config::DEFAULT_HUD_SCALE);
        // WHICH FRAME OF THE SHEET THE BELT DRAWS — asked of the one
        // sprite whose src is one of the head's frames. (This helper
        // first read `position()` over the sprite row, which is the
        // head's PLACE in the row — always 0 — and never the frame;
        // on every machine without a GPU adapter the test above
        // skipped, so only a machine with one (the AMD iGPU,
        // 2026-12-12) ever ran it, and the row is where the head
        // stands at any health.)
        sprites
            .iter()
            .find_map(|sprite| {
                head.frames.iter().position(|frame| sprite.src == [frame.left, frame.top, frame.width, frame.height])
            })
            .expect("the belt draws this level's head")
    };
    assert_eq!(frame_shown(ENERGY_AT_START), 0, "a full run is the sheet's first frame");
    assert!(
        frame_shown(ENERGY_AT_START - 20.0) > 0,
        "one of this level's authored 20s moves the head — the whole point of the word"
    );
    assert_eq!(
        frame_shown((ENERGY_AT_START - 5.0 * 20.0).max(0.0)),
        head.frames.len() - 1,
        "five of them is the last frame of the sheet"
    );
}

/// THE BELT'S ROLES SURVIVE EVERY SPELLING THIS REPOSITORY COOKS —
/// the pin for the role rules in `hud_sprites`. Three bundles, three
/// spellings of the same two parts: ZARIA.01 `energia`/`cyfryd`,
/// ZARIA.02 `energia`/`litt`, RAN.01 `gotowe`/`lit`. RAN.01 is the
/// case the game's own recordings made visible: both of them draw a
/// lion's head and a red lives digit at the bottom-left of RAN.01, at
/// the places its own `belka1.des` gives those parts — (3,165) and
/// (40,175), the same places and roles ZARIA.02's belt gives its
/// `energia` and `litt` (the film reading, docs/roadmap/v0.3-0.9.md
/// §ON FILM, RAN.01, Q7, 2026-12-07). On the tree before the role
/// rules RAN.01 drew neither, because the asks were the two ZARIA
/// names; the head it does draw is its own `GOTOWE.SEQ` art, which is
/// the meter's own law — only the digit GLYPHS are the game's one font.
#[test]
fn every_belt_spelling_draws_its_head_and_its_lives_number() {
    for (slug, head_sheet, lives_sheet) in [
        ("zaria-01", "hud_energia", "hud_cyfryd"),
        ("zaria-02", "hud_energia", "hud_litt"),
        ("ran-01", "hud_gotowe", "hud_lit"),
    ] {
        let Some((_device, level)) = belt_bundle_at(slug) else {
            eprintln!("skip: no GPU adapter for the belt art");
            return;
        };
        let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        let placed = |name: &str| level.manifest.hud.iter().find(|part| part.sheet == name);
        let head = placed(head_sheet).expect("this belt places its head");
        let lives = placed(lives_sheet).expect("this belt places its lives digits");
        let at = belt_place(&camera, config::DEFAULT_HUD_SCALE);
        let sprites = hud_sprites(
            &Inventory::starting(),
            &level,
            &camera,
            &HudReading {
                energy: ENERGY_AT_START,
                full: ENERGY_AT_START,
                lives: 5,
                crown_parts: 0,
                crown_won_at: None,
                phys_steps: 0,
            },
            config::DEFAULT_HUD_SCALE,
        );
        let (_, head_line) = at(head.left, head.top);
        assert!(
            sprites.iter().any(|sprite| (sprite.dst[1] - head_line).abs() < 0.01),
            "{slug}: the energy head draws at this belt's own line"
        );
        let (lives_left, lives_line) = at(lives.left, lives.top);
        let digits: Vec<&Sprite> = sprites.iter().filter(|sprite| (sprite.dst[1] - lives_line).abs() < 0.01).collect();
        assert_eq!(digits.len(), 1, "{slug}: five lives is one digit of this level's own strip");
        assert_eq!(digits[0].dst[0], lives_left, "{slug}: the lives digit stands at the authored place");
    }
}

/// THE CORNER SLOT PAINTS NOTHING WHERE THE PICTURE BELONGS TO A THING
/// THIS LEVEL PLACES AND THE RUN HAS NOT PICKED UP — the drawing half of
/// "reins shouldnt be in equip on start, should be collectible"
/// (2026-12-14, his picture: ENA.03's belt at the level's first moment).
/// Asked what the empty slot should show instead — the swatter's icon
/// borrowed from ZARIA.01's sheet, or nothing — the owner answered
/// NOTHING, and this is that answer at the drawing: ENA.03's own
/// `hud/tools.png` paints two frames, a red-tipped shaft and a looped
/// strap, and the strap is the shape of its one `grabobj_lejce` at
/// (330,500); before that pickup the starting swatter was showing a pair of
/// reins. Measured at the two bundles that place a framed slot: at ENA.03
/// the slot holds the machete's frame and nothing else, while at ZARIA.01
/// the swatter's frame IS its own art's frame 1 and still draws — the law
/// is about the picture the level places, not about the level. ZARIA.02
/// places only its watering can, and that frame pictures the can; RAN.01's
/// belt names no framed slot at all, so neither is reached. The record-side
/// statement of the same boundary, with its full table, is at
/// `items::tests::the_belt_slot_pictures_only_the_thing_a_levels_records_-
/// place_at_that_frame`.
#[test]
fn the_belt_slot_paints_nothing_before_the_thing_it_places_is_carried() {
    let Some((_device, level)) = belt_bundle_at("ena-03") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1500.0, 500.0, 640.0, 360.0, 7500.0, 1000.0, Tunables::default());
    // What the corner of the belt paints, stated as the source rectangles
    // this level's own `hud/tools.png` table carries. Nothing else draws
    // in the right half of the view at a level's first moment: the bowl
    // and its count wait for the fruit, the crown waits for the win.
    let corner = |level: &LevelAssets, inventory: &Inventory| -> Vec<[u32; 4]> {
        let right = |sprite: &Sprite| sprite.dst[0] >= camera.left + camera.view_width / 2.0;
        hud_sprites(
            inventory,
            level,
            &camera,
            &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
            config::DEFAULT_HUD_SCALE,
        )
        .iter()
        .filter(|sprite| right(sprite))
        .map(|sprite| sprite.src)
        .collect()
    };
    let frame_at = |level: &LevelAssets, index: usize| -> [u32; 4] {
        let frame = sheet_frame(level, "hud_tools", index).expect("this belt paints its own frames");
        [frame.left, frame.top, frame.width, frame.height]
    };
    // THE LEVEL'S FIRST MOMENT: the machete keeps its own picture…
    assert_eq!(
        corner(&level, &Inventory::starting()),
        [frame_at(&level, 0)],
        "the corner shows the machete and nothing else"
    );
    // …and the swatter, whose frame this level gave to the reins, is
    // shown NOTHING: the equipment key still reaches it, the slot waits.
    let mut swatter = Inventory::starting();
    swatter.cycle_selected();
    assert_eq!(swatter.selected(), Some(ItemKind::Packa), "the key reaches the swatter as it always did");
    assert!(corner(&level, &swatter).is_empty(), "and this level gives it no picture: the slot waits");
    // AFTER THE PICKUP the cycle is the level's own — the strap, not the
    // swatter — and the frame that was empty draws the thing it is.
    let mut carried = Inventory::starting();
    carried.add(ItemKind::Reins);
    assert_eq!(carried.selected(), Some(ItemKind::Machete), "a pickup never moves the slot");
    carried.cycle_selected();
    assert_eq!(carried.selected(), Some(ItemKind::Reins), "the reins are in the cycle once carried");
    assert_eq!(corner(&level, &carried), [frame_at(&level, 1)], "and their own frame is what stands there");

    // THE OTHER SIDE, AT THE LEVEL THE OWNER NAMED AS THE MODEL: here the
    // swatter's frame is this level's own art and its records place
    // nothing at that frame, so the slot keeps drawing it exactly as it did.
    let Some((_device, zaria)) = belt_bundle_at("zaria-01") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let mut holding = Inventory::starting();
    holding.cycle_selected();
    assert_eq!(holding.selected(), Some(ItemKind::Packa), "this level's cycle still holds the swatter");
    assert_eq!(
        corner(&zaria, &holding),
        [frame_at(&zaria, 1)],
        "ZARIA.01 draws its own swatter — its records place nothing there"
    );
}

/// THE CROWN A LEVEL WORD WINS — where it stands and how it
/// flashes. ZARIA.02's crocodile writes `GEN AC_SHOW_CROWN` on the
/// FIRST row of its `[A_DEAD]` and its `belka.des` lays `crown.seq`
/// out beside the `crown=on` switch, so the part, the moment and the
/// art are the level's (asked 2026-12-05: "after defeat crocodile
/// should appears crown on the screen with first recovered part").
/// THE PLACE IS NOT THAT PLACE. A belt is a strip hugged to the
/// screen's bottom corners, so the record's (85,55) is a lower-left
/// spot, and the same hour's ask — "crown should sow in center part
/// of screen", then at the picture: "crown after kill crocodile
/// should appears in the center of screen not in the left down
/// corner" — is what moves it to the middle of the view, at the
/// canvas' own scale. The record's place is read back below and
/// asserted to be somewhere else: an override is named, not hidden.
#[test]
fn the_crown_a_level_word_wins_stands_in_the_middle_and_blinks() {
    let Some((_device, level)) = belt_bundle_at("zaria-02") else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let placed = |name: &str| level.manifest.hud.iter().find(|drawn_height| drawn_height.sheet == name);
    let at = belt_place(&camera, config::DEFAULT_HUD_SCALE);
    let inv = Inventory::starting();
    let crown =
        level.manifest.sheets.iter().find(|sheet| sheet.name == "hud_crown").expect("this belt lays its crown out");
    let (bare, part) = (&crown.frames[0], &crown.frames[1]);
    let (bare_src, part_src) =
        ([bare.left, bare.top, bare.width, bare.height], [part.left, part.top, part.width, part.height]);
    let reads = |parts: u32, won_at: Option<u64>, steps: u64| {
        hud_sprites(
            &inv,
            &level,
            &camera,
            &HudReading {
                energy: ENERGY_AT_START,
                full: ENERGY_AT_START,
                lives: 5,
                crown_parts: parts,
                crown_won_at: won_at,
                phys_steps: steps,
            },
            config::DEFAULT_HUD_SCALE,
        )
    };
    // NOTHING WON, NOTHING DRAWN: with no level word spent the crown
    // is not part of the belt at all.
    let none = reads(0, None, 0);
    assert!(
        none.iter().all(|sprite| sprite.src != bare_src),
        "no part won: the crown draws under no name and at no place"
    );
    // ONE PART WON — the crown appears WITH that part set in it: the
    // second frame of `crown.seq` is the crown with a jewel, the
    // first is the crown with nothing in it, and the first is what no
    // code draws on its own.
    let won = reads(1, Some(0), 0);
    let drawn: Vec<&Sprite> = won.iter().filter(|sprite| sprite.src == part_src).collect();
    assert_eq!(drawn.len(), 1, "the crown draws exactly once, with its first part");
    // AND IT STANDS IN THE MIDDLE OF THE SCREEN: the centre of the
    // view, at the size the art holds in the 320x200 canvas the
    // records write in — not at the belt's share of it.
    let view_scale = camera.view_width / SCREEN_W;
    let (drawn_width, drawn_height) = (part.width as f32 * view_scale, part.height as f32 * view_scale);
    let (drawn_left, drawn_top) = (drawn[0].dst[0], drawn[0].dst[1]);
    assert!(
        (drawn_left - (camera.left + (camera.view_width - drawn_width) / 2.0)).abs() < 0.01
            && (drawn_top - (camera.top + (camera.view_height - drawn_height) / 2.0)).abs() < 0.01,
        "the crown's centre is the view's centre: drawn at ({drawn_left},{drawn_top}) size {drawn_width}x{drawn_height} in a {}x{} view",
        camera.view_width,
        camera.view_height
    );
    let belt = placed("hud_crown").expect("this belt lays its crown out");
    let (bx, by) = at(belt.left, belt.top);
    assert!(
        drawn_left != bx || drawn_top != by,
        "the belt's own place ({bx},{by}) is not where it stands — the ask overrode it, and that is said here, not hidden"
    );
    // AND THE PART THAT WAS JUST WON FLASHES: half of the blink cycle
    // on, the same crown draws the frame without it — the two
    // pictures the art holds, alternating, never both at once.
    // ("restored crown part should blinking", same hour.)
    let flashed = reads(1, Some(0), CROWN_BLINK_TICKS);
    let now: Vec<&Sprite> = flashed.iter().filter(|sprite| sprite.src == bare_src).collect();
    assert_eq!(now.len(), 1, "half a cycle on: the crown draws without the part");
    assert_eq!(now[0].dst, drawn[0].dst, "in the same place, the same size");
    assert!(flashed.iter().all(|sprite| sprite.src != part_src), "never both frames at once");
    // AND THE SHOW ENDS. It is the picture of a part JUST won, not a
    // banner the run carries: it stands for `CROWN_SHOW_TICKS` from the
    // step that part was won at, and then nothing draws it — under
    // either frame, at either place ("should dissapear after while, now
    // not disapearing", at the cooked `hud/korona.png` itself,
    // 2026-12-08). The step is the one the win itself records
    // (`World::crown_won_at`), so no reader has to be told twice.
    let last = reads(1, Some(0), CROWN_SHOW_TICKS - 1);
    assert!(
        last.iter().any(|sprite| sprite.src == part_src || sprite.src == bare_src),
        "the show stands to its last step"
    );
    let gone = reads(1, Some(0), CROWN_SHOW_TICKS);
    assert!(
        gone.iter().all(|sprite| sprite.src != part_src && sprite.src != bare_src),
        "a while later the crown is gone; the belt keeps no counter of its own and this adds none"
    );
    // A LATER PART WON ARMS THE SAME SHOW — one rule for every ask, a
    // level's own `AC_SHOW_CROWN` word or a stage's end alike.
    let again = reads(2, Some(CROWN_SHOW_TICKS + 40), CROWN_SHOW_TICKS + 40);
    assert!(
        again.iter().any(|sprite| sprite.src == part_src || sprite.src == bare_src),
        "the second part stands, from its own step"
    );
    let over = reads(2, Some(CROWN_SHOW_TICKS + 40), CROWN_SHOW_TICKS + 40 + CROWN_SHOW_TICKS);
    assert!(
        over.iter().all(|sprite| sprite.src != part_src && sprite.src != bare_src),
        "and ends the same length later"
    );
}

/// The launch's `hud_scale` IS the belt's share of the screen:
/// at double the share every piece measures twice as wide —
/// its distance from its corner doubles with it, because the
/// whole placement math runs through one scale.
#[test]
fn a_launch_hud_scale_scales_the_belt() {
    let Some((_device, level)) = belt_bundle() else {
        eprintln!("skip: no GPU adapter for the belt art");
        return;
    };
    let camera = FollowCam::new(1150.0, 600.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
    let inv = Inventory::starting();
    let base = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE,
    );
    let big = hud_sprites(
        &inv,
        &level,
        &camera,
        &a_belt_reading(ENERGY_AT_START, ENERGY_AT_START, 5),
        config::DEFAULT_HUD_SCALE * 2.0,
    );
    assert_eq!(base.len(), big.len(), "the same belt, only bigger");
    for (base_piece, big_piece) in base.iter().zip(&big) {
        assert_eq!(base_piece.src, big_piece.src, "every piece stays itself");
        assert!(
            (big_piece.dst[2] - base_piece.dst[2] * 2.0).abs() < 0.01
                && (big_piece.dst[3] - base_piece.dst[3] * 2.0).abs() < 0.01,
            "measure and corner-distance both double"
        );
    }
}
/// The deflated life's list: black the WHOLE view first, then the
/// cut's frame over it (the picture is a black screen, the cut is
/// what rides on it). And a placement at rest asks its own first
/// state's sheet at the frame the draw path passes — the art stays
/// the level's. Both need the bundle's art: skip without an adapter.
#[test]
fn the_deflation_blacks_out_before_its_cut_and_a_placement_asks_its_rest_frame() {
    let Some((mut renderer, level)) = belt_bundle() else {
        eprintln!("skip: no GPU adapter for the level's art");
        return;
    };
    let black = renderer.upload_rgba("black-test", 1, 1, &[0, 0, 0, 255]);
    let default_tunables = Tunables::default();
    let out = death_screen_sprites(
        &level,
        &DeathScreen {
            black: Some(black),
            state_sheet: "death",
            rows: &[(0, 0)],
            row: 0,
            elapsed: 0.0,
            view_width: 640.0,
            view_height: 360.0,
            tunables: &default_tunables,
        },
    );
    assert_eq!(out.len(), 2, "the black, then the cut on top of it");
    assert_eq!(out[0].src, [0, 0, 1, 1]);
    assert_eq!(out[0].dst, [0.0, 0.0, 640.0, 360.0], "black is the whole view");
    let death =
        level.manifest.sheets.iter().find(|sheet| sheet.name == "death").expect("the bundle carries the death cut");
    let frame = death.frames.first().expect("the cut has frames");
    assert_eq!(out[1].src, [frame.left, frame.top, frame.width, frame.height]);
    // The ask is the SHEET THE DYING STATE NAMES; a level whose lion
    // script carries no death sheet at all (`uj05_1`, RAN.01) draws
    // its own animation. A name that answers nothing is the fallback:
    // the level's `death` sheet, exactly as before (the why is in
    // `death_screen_sprites`; the user, 2026-12-07).
    let own_sheet = level
        .manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name != "death")
        .map(|sheet| sheet.name.clone())
        .expect("the bundle has another sheet to name");
    let own = death_screen_sprites(
        &level,
        &DeathScreen {
            black: Some(black),
            state_sheet: &own_sheet,
            rows: &[(0, 0)],
            row: 0,
            elapsed: 0.0,
            view_width: 640.0,
            view_height: 360.0,
            tunables: &default_tunables,
        },
    );
    assert_eq!(own.len(), 2, "the map's own death art is drawn, not a black screen");
    assert_ne!(own[1].src, out[1].src, "and it is that sheet's picture, not the level's generic cut");
    let fallback = death_screen_sprites(
        &level,
        &DeathScreen {
            black: Some(black),
            state_sheet: "no-sheet-this-level-carries",
            rows: &[(0, 0)],
            row: 0,
            elapsed: 0.0,
            view_width: 640.0,
            view_height: 360.0,
            tunables: &default_tunables,
        },
    );
    assert_eq!(fallback.len(), 2, "a state that names nothing still gets the level's death cut");
    assert_eq!(fallback[1].src, out[1].src, "and it is the same frame the level was cut with before");
    let palm = level
        .manifest
        .objects
        .iter()
        .find(|object| object.kind == "PALMA" && !object.anims.is_empty())
        .expect("the level plants palms");
    let sprite = object_sprite(&level, palm, 0, false).expect("the palm's art is in the bundle");
    let sheet = level
        .manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == palm.anims[0].sheet)
        .expect("the state names its sheet");
    let rest = sheet.frames.first().expect("the sheet has a first frame");
    assert_eq!(
        sprite.src,
        [rest.left, rest.top, rest.width, rest.height],
        "the rest picture comes from the placement's own state sheet"
    );
}

/// A generator's strip runs MORE bodies than the level placed, and
/// every copy carries the member's `src_index` (`level_build::
/// birds_of_a_strip`). The draw must find the whole run: reading one
/// body per placement (the `binary_search` this replaced) left the
/// stream's other birds invisible, and a meet with one of them read
/// to the player as damage out of nowhere (2026-12-08: "baloon not
/// touching flying bird but demage was counted"). The animals list
/// is built in manifest order, so the run is contiguous and two
/// partition points hold.
#[test]
fn one_placement_finds_every_body_it_stands_for() {
    let flock = [3usize, 3, 3, 3, 3, 9, 12, 12];
    assert_eq!(body_slots(&flock, 3, |body| *body), 0..5, "the strip's five copies, all of them");
    assert_eq!(body_slots(&flock, 9, |body| *body), 5..6, "a placed body alone is its own run");
    assert_eq!(body_slots(&flock, 12, |body| *body), 6..8, "the run at the end of the list");
    assert_eq!(body_slots(&flock, 7, |body| *body), 5..5, "a placement with no body draws its own picture");
    assert_eq!(body_slots(&[] as &[usize], 7, |body| *body), 0..0, "and an empty list is no run at all");
}

/// THE LEVEL'S OWN BALLOON, PARKED, STANDS IN THE AIR (the user,
/// 2026-12-09, at the same boss, of the walk back to his balloon after
/// the fight: "baloon not parked in air during animation", and asked
/// which picture he means, "assets_cooked/ran-01/sheets/uj07.png as in
/// that animation, first no ladder on air"). RAN.01's `BAL_RAN` frame
/// is 62 × 206 with `source_anchor.y = 102` — 104 rows of ladder under
/// the body — and drawn to its foot it reaches y=314, five px above the
/// plate at y=339: a balloon standing ON the bushes. Drawn to its own
/// join it is 102 rows, its body's foot at the mooring line y=210, the
/// air the level placed it in. `uj07`, the lion's own sheet for the
/// states where the balloon simply stands, is the same reading: rows
/// 0…6 are 64 × 108 with no ladder and rows 7 onward grow to 173 as one
/// is let down. CITED, NOT DROPPED: the full 206-row frame is still the
/// record's picture and still what the placement's box answers
/// (`placed_picture_box`) — this is the drawing of a PARKED balloon, and
/// the ladder is drawn by the states that let it down, `[A_LADOW]` and
/// `[A_GO_BALON]`.
#[test]
fn the_levels_own_balloon_is_parked_in_the_air_without_its_ladder() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let mount = crate::level_build::the_mount_he_owns(&manifest).expect("RAN.01 places its lion's balloon");
    let object = &manifest.objects[mount];
    assert_eq!(
        object.pos,
        ll_format::manifest::PointI32 { left: 14_520, top: 210 },
        "…over its bird's plate, at its own line"
    );
    let frame = object.anims.first().expect("the placement's own picture");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == frame.sheet).expect("the sheet its own line names");
    let drawn = &sheet.frames[frame.frame as usize];
    assert_eq!((drawn.width, drawn.height), (62, 206), "the frame as the level drew it: body AND ladder");
    assert_eq!(drawn.source_anchor, ll_format::manifest::PointI32 { left: 13, top: 102 }, "and its own join line");
    let parked = parked_picture_rows(drawn);
    assert_eq!(parked, 102, "parked, it draws down to that join and no further");
    assert_eq!(
        (object.pos.top as f32 - drawn.source_anchor.top as f32 + i32::try_from(parked).unwrap_or(0) as f32),
        210.0,
        "…so its body's foot is the mooring line the ride is set down AT, in the air"
    );
    assert_eq!(
        crate::placed_picture_box(&manifest, object, 0, frame.frame as usize)
            .map(|(_left, top, _right, bottom)| (top, bottom)),
        Some((108.0, 314.0)),
        "and its box is still the whole picture: the ladder is drawn elsewhere, never hidden from the level's records"
    );
    // The same reading the lion's own sheet writes for the states
    // where the balloon is simply standing: `uj07` rows 0…6 carry no
    // ladder at all — 108 rows of balloon — and only from row 7 does
    // one grow down to 173. A parked balloon is never taller than
    // those, whatever sheet it is drawn from.
    let no_ladder = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == "uj07")
        .map(|sheet| sheet.frames.iter().map(|candidate| candidate.height).min().unwrap_or(0))
        .expect("the level carries the lion's own standing sheet");
    assert!(
        no_ladder >= 100 && parked <= no_ladder,
        "a parked balloon ({parked} rows) is no taller than the level's own no-ladder rows ({no_ladder})"
    );
}

/// THE BALLOON HE GETS OUT OF HANGS FROM ITS OWN REST CELL, AT ITS
/// MOORING (the forty-third word, 2026-12-09, at this same boss: "still
/// anchor bring baloon down, and still animation of geting out of baloon
/// [uj11] is executing to high" — and, in play, "first animation moving
/// bit left, second animation is below map"). `uj11` is the balloon's
/// picture, run forwards by `[A_LADOW]` and back by `[A_GO_BALON]`: its
/// rest cell is 62 × 107 with its anchor at (29,105) — the envelope, the
/// basket, and the lion IN that basket — and every later cell keeps the
/// envelope at row 0 while it grows to 207 rows and walks its OWN anchor
/// to (68,198) to follow HIM down the ladder. So that anchor is where
/// the LION stands in the art, never where the BALLOON hangs, and the
/// foot anchor the cook derives is the rope's anchor symbol at the
/// picture's foot. Measured with the picture hung at his body: its top
/// at y=4, 101 px above the air the flight's art and the parked
/// placement both stand it in; the ladder's foot in mid-air over the
/// plate; the balloon slid up to 39 px sideways by the cells that show
/// him stepped out of the basket; and at the start of the boarding —
/// which opens while he is still walking to the balloon ON the level's
/// ground — the whole picture below that ground. Hung from its own rest
/// cell at the mooring the level states (`BAL_RAN` at (14 520,210), the
/// same y the arena takes as `Arena::moor_line`), the picture's foot is
/// y=312: the level's own 27 px above its plate at y=339, the gap the
/// forty-first word's law cites, and the balloon moves in neither axis
/// for the whole of both states.
#[test]
fn the_balloon_he_gets_out_of_hangs_from_its_own_rest_cell_at_its_mooring() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let ride =
        crate::lion::load_balloon_ride(&manifest.animations).expect("RAN.01 is the lion whose states close the chain");
    assert_eq!(ride.set_down.sheet, "uj11", "the set-down carries its own art word");
    // The same drawing is the end of both boarding chains — which is
    // all `Lion::runs_his_balloons_picture` asks of the records: the
    // sheet the running state names, never a state name written here.
    let boards = ride
        .board_from_left
        .iter()
        .chain(ride.board_from_right.iter())
        .filter(|state| state.sheet == ride.set_down.sheet)
        .count();
    assert!(boards > 0, "…and a boarding state names that same drawing");
    for state in [&ride.wear, &ride.walk_left, &ride.walk_right, &ride.fly, &ride.land] {
        assert_ne!(state.sheet, ride.set_down.sheet, "{} runs his body art, not the balloon's picture", state.state);
    }
    let sheet =
        manifest.sheets.iter().find(|sheet| sheet.name == "uj11").expect("the level carries the balloon's own picture");
    let hang = balloon_picture_hang(sheet).expect("the sheet states the point its balloon hangs from");
    assert_eq!(hang, (29, 105), "its rest cell: across at the basket, 105 rows below the envelope");
    assert_eq!(
        sheet.frames.iter().map(|frame| (frame.width, frame.height)).min(),
        Some((62, 107)),
        "and that is the one cell with nothing hanging below the basket"
    );
    // What the per-frame anchors do is exactly what the rule refuses:
    // the cells walk with the LION inside the art.
    let (down, across) = sheet.frames.iter().fold((0, 0), |walked, frame| {
        (walked.0.max(frame.source_anchor.top - hang.1), walked.1.max((frame.source_anchor.left - hang.0).abs()))
    });
    assert!(
        (90..=100).contains(&down) && (35..=45).contains(&across),
        "{down} rows down and {across} px across of it — the too-high and the sideways slide the word names"
    );
    let mount = crate::level_build::the_mount_he_owns(&manifest).expect("RAN.01 places its lion's balloon");
    let (moor_across, moor_line) = (manifest.objects[mount].pos.left as f32, manifest.objects[mount].pos.top as f32);
    assert_eq!((moor_across, moor_line), (14_520.0, 210.0), "the line the ride is set down AT is the placement's own");
    let tallest = sheet.frames.iter().map(|frame| frame.height).max().unwrap_or(0);
    assert_eq!(
        moor_line - hang.1 as f32,
        105.0,
        "hung as the rule says, every cell's row 0 — the envelope's top — is at y=105"
    );
    assert_eq!(
        moor_line - hang.1 as f32 + tallest as f32,
        312.0,
        "…and the rope's anchor at the picture's foot is y=312, 27 px above the level's own plate at y=339"
    );
    // Hung at his body instead — which is what this engine did — the
    // same frames stand the balloon in the top of the view.
    let feet = sheet.frames.iter().map(|frame| frame.anchor.top).max().unwrap_or(0);
    assert_eq!(moor_line - feet as f32, 4.0, "at the foot anchor its top is 101 px above the air it is moored in");
}

/// THE UNCLAIMED KIT REACHES THE PICTURE BY THE SAME LOOKUP: the
/// harpoon bolt's art is carried unclaimed — no object or state
/// names its sheet (the census answer 5) — so the one frame-meta
/// lookup every actor draw walks through, `sheet_frame`, is what
/// has to reach it. ENA's `pocisk_harpun` is the one such kit
/// this repository carries (measured 2026-12-12); its two frames
/// are the 12×5 bar and the 12×13 vertical the bolt draws per
/// axis. A sheet the bundle carries nowhere is still nothing.
#[test]
fn the_frame_lookup_reaches_the_kits_no_object_and_no_state_name() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    assert!(
        !manifest.sheets.iter().any(|sheet| sheet.name == "pocisk_harpun"),
        "the kit is unclaimed — no `obj`/state word reaches it",
    );
    let level = LevelAssets {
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
        painted_ground: Default::default(),
    };
    let bar = sheet_frame(&level, "pocisk_harpun", 0).expect("the bolt kit the load named, by its name");
    assert_eq!((bar.width, bar.height), (12, 5), "the horizontal bar, the shot's own frame");
    let vertical = sheet_frame(&level, "pocisk_harpun", 1).expect("the kit's second frame");
    assert_eq!(
        (vertical.width, vertical.height),
        (12, 13),
        "the vertical bar, for the straight-up and straight-down poses"
    );
    assert!(sheet_frame(&level, "pocisk_nie_istnieje", 0).is_none(), "no such sheet is still nothing");
}
/// THE ROOM RULE AT THE REAL BUNDLE (the owner, 2026-12-13: "seem be
/// to high, looks like that texture is above ground, is visible empty
/// space below"). ENA.03 draws its nearest plan `plan1a.pcm` 6 720×700
/// and its own `world_size` is 7 500×574: the plan is 126 px TALLER
/// than the world it stands in, and `speed=` puts it at 130% on both
/// axes. There is no room in that pair for a vertical drift, and the
/// level's painted seabed is the only ground this level's picture has.
/// So the plan keeps its bottom on the world's floor at every camera,
/// and its authored sideways half is untouched. What the level PLACED on
/// that plan keeps the whole authored percent — its drift is a separate
/// law (`plane_shift`), and this level's accepted routes measure that it
/// stays so. The plan that DOES have room — `plan3` at 960×420 — keeps
/// drifting at its authored 59%: the rule is asked of the room, never of
/// the level.
#[test]
fn a_plan_the_level_made_taller_than_its_world_keeps_its_floor_at_every_view() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let (world_width, world_height) = (manifest.level.world_size.width as f32, manifest.level.world_size.height as f32);
    assert_eq!((world_width, world_height), (7_500.0, 574.0), "the world this level's own records state");
    let near = manifest.layers.iter().find(|layer| layer.name == "plan1a").expect("the near plan the level draws");
    assert_eq!(
        (near.size.width, near.size.height, near.scroll),
        (6_720, 700, [130, 130]),
        "the plan this law is about, at its records"
    );
    let far = manifest.layers.iter().find(|layer| layer.name == "plan3").expect("the far plan the level draws");
    assert!((far.size.height as f32) < world_height, "and that plan has room to drift, so this rule must not touch it");

    // Where the default launch can put the view: 640×360 world px (the
    // default 1280x720 window at the default zoom), its centre at the
    // level's floor, mid-height and ceiling. `FollowCam` clamps those to
    // the map, so the view's own top is 214, 120 and 0 px — the 214 is
    // the deepest the default window goes, and the case this rule is about.
    let views = [574.0, 300.0, 0.0];
    for line in views {
        let view = FollowCam::new(2_000.0, line, 640.0, 360.0, world_width, world_height, Tunables::default());
        let (across, top) = backdrop_anchor(near, &view, world_height);
        assert_eq!(
            top,
            world_height - 700.0,
            "the near plan stands pinned to the world's floor at view top {}",
            view.top
        );
        assert!(top + 700.0 >= world_height, "its art reaches the world's floor at view top {}", view.top);
        assert!(top <= view.top, "and it still covers the top of the view");
        assert_eq!(across, view.left * (1.0 - 1.3), "the authored 130% keeps its sideways half");
        let (shift_across, shift_down) = plane_shift(near, &view);
        assert_eq!(
            (shift_across, shift_down),
            (view.left * (1.0 - 1.3), view.top * (1.0 - 1.3)),
            "what the level PLACED on the plan keeps both halves of its authored \
             percent, at view top {}",
            view.top
        );
        assert_eq!(shift_across, across, "and it drifts with the plan sideways");
        // The plan that has room still moves at its authored percent.
        if view.top > 0.0 {
            assert_ne!(
                backdrop_anchor(far, &view, world_height).1,
                world_height - far.size.height as f32,
                "the far plan drifts, view top {}",
                view.top
            );
        }
    }
}

/// A staged bundle's manifest, read the way the game reads it. The
/// scope of a picture law can only be measured over every level this
/// repository ships, so a scope pin asks all of them by slug.
fn staged(slug: &str) -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
    ron::from_str(&text).expect("parse manifest.ron")
}

/// ONLY THE PLAN WHOSE OWN `speed=` IS OVER 100 IS THE PICTURE'S FRONT
/// PLANE (**ENGINE LAW** of 2026-12-15, the scope half of it; law and
/// measurements at docs/rendering-and-camera.md §THE NEAR PLAN IS THE
/// FOREGROUND PLANE). `speed=` is a share of the camera and this engine
/// already reads it in two cases — under 100 the plan is behind the
/// world, at 100 it IS the world; this asks the third case its own
/// number states, over 100, and takes the answer from the record and
/// nowhere else: no level name, no plane name. Measured across the four
/// staged bundles the day the law was written, the numbers below are
/// those measurements. ENA.03's `plan1a` at (130,130) is the only front
/// plane any of them writes, which is why the accepted pictures of the
/// other three cannot move under this law — and why the other scoping
/// that was tried, "the LAST plan in the `tlo=` list is the front one",
/// is refused here: all four bundles list a last plan, three of them at
/// the world's own pace, so that scope repaints ZARIA.01 and RAN.01 for
/// a word only ENA.03 spoke.
#[test]
fn only_the_plan_whose_own_speed_is_over_100_is_the_pictures_front_plane() {
    let the_staged_records = [
        ("ena-03", vec![[59, 59], [100, 100], [130, 130]], vec![2usize]),
        ("ran-01", vec![[40, 80], [70, 70], [100, 100]], vec![]),
        ("zaria-01", vec![[39, 40], [85, 66], [100, 100]], vec![]),
        ("zaria-02", vec![[39, 40], [70, 66], [100, 100]], vec![]),
    ];
    for (slug, the_speeds, the_front_ones) in the_staged_records {
        let manifest = staged(slug);
        let speeds: Vec<[u32; 2]> = manifest.layers.iter().map(|layer| layer.scroll).collect();
        assert_eq!(speeds, the_speeds, "{slug}: the `speed=` words its own records write");
        assert_eq!(
            planes_of(&manifest.layers, Planes::InFrontOfTheActors),
            the_front_ones,
            "{slug}: which of its planes paints over its actors"
        );
        let every_other_one: Vec<usize> =
            (0..manifest.layers.len()).filter(|at| !the_front_ones.contains(at)).collect();
        assert_eq!(
            planes_of(&manifest.layers, Planes::BehindTheActors),
            every_other_one,
            "{slug}: a plane is painted by exactly one pass"
        );
        for layer in &manifest.layers {
            assert_eq!(
                is_the_foreground_plane(layer),
                layer.scroll.iter().any(|&pace| pace > 100),
                "{}: the answer is the record's number, on either axis, and nothing else",
                layer.name
            );
        }
    }
}

/// WHAT COMES WITH THE FRONT PLANE IS WHAT THE LEVEL HUNG ON IT. The
/// plane's picture is ONE picture — its art and then the placements its
/// own `plany=` puts on it — so moving the plane in front moves those
/// placements with it, and nothing else. ENA.03 hangs 32 placements on
/// `plan1a`: the wall (`SKALA`) and its target (`SKALA_A`), the głaz
/// under it, four `PLANT`s, eight `ANIBACK`s, the oil film, the two
/// chain-hung anchors, and the dripping ceiling with the drops it was
/// handed — the second item-13 law's own machinery, which is why those
/// drops still draw with the ceiling they fall from. Paint only: every
/// one of these keeps its box, its rows and its price where they are
/// (`combat::answer_the_chain_hung_anchors`,
/// `combat::answer_the_dripping_ceiling` are not asked here at all).
#[test]
fn the_placements_that_come_with_the_front_plane_are_the_ones_hung_on_it() {
    fn hung_on_the_front_plane(manifest: &Manifest) -> Vec<&str> {
        let front = planes_of(&manifest.layers, Planes::InFrontOfTheActors);
        let mut kinds: Vec<&str> = manifest
            .objects
            .iter()
            .filter(|object| rides_a_plane(&manifest.layers, object).is_some_and(|plane| front.contains(&plane)))
            .map(|object| object.kind.as_str())
            .collect();
        kinds.sort_unstable();
        kinds
    }
    let the_level_that_writes_one = staged("ena-03");
    let ena_03 = hung_on_the_front_plane(&the_level_that_writes_one);
    assert_eq!(
        ena_03,
        [
            "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "ANIBACK", "GLAZ", "KOTWICA",
            "KOTWICA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLA", "KROPLAS", "KROPLAS",
            "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "KROPLAS", "OLEJ", "PLANT", "PLANT", "PLANT", "PLANT", "SKALA",
            "SKALA_A"
        ],
        "the 32 placements ENA.03 hangs on its near plan — its wall, its ceiling and its plants"
    );
    for slug in ["ran-01", "zaria-01", "zaria-02"] {
        assert!(
            hung_on_the_front_plane(&staged(slug)).is_empty(),
            "{slug} writes no front plane, so it defers nothing"
        );
    }
}

/// THE MARK ON A PICTURE PAINTS AFTER THE PICTURE IT IS ON, AND NOTHING
/// ELSE MOVES (the scope half of the picture law at
/// docs/rendering-and-camera.md §THE MARK ON A PICTURE PAINTS AFTER IT;
/// `plane_paint_order`). The order of one plan's pictures is the level's
/// own, and this engine moves exactly one kind in it: a wall's marked
/// target, which is the mark drawn on the wall's own art (measured
/// 2026-12-15 — the two sheets agree at all 3 119 px of overlapping ink,
/// and the accepted picture carried the wall's colour at all 80 px where
/// they disagree). Of the four staged bundles only ENA.03 places that
/// kind, so the other three are pinned here at their untouched manifest
/// order: their pictures cannot move under this rule.
#[test]
fn the_mark_on_a_walls_picture_paints_after_the_wall() {
    for slug in ["ena-03", "ran-01", "zaria-01", "zaria-02"] {
        let manifest = staged(slug);
        let marks: Vec<usize> = manifest
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| is_wall_target(&object.kind))
            .map(|(index, _)| index)
            .collect();
        for position in 0..manifest.layers.len() {
            let the_levels_own_order: Vec<usize> = manifest
                .objects
                .iter()
                .enumerate()
                .filter(|(_, object)| object.plane == Some(position) && !object.raw)
                .map(|(index, _)| index)
                .collect();
            let order = plane_paint_order(&manifest.objects, &[], position);
            assert_eq!(
                order.len(),
                the_levels_own_order.len(),
                "{slug} plan {position}: the same placements, none added and none dropped"
            );
            assert_eq!(
                order.iter().filter(|index| !marks.contains(index)).copied().collect::<Vec<_>>(),
                the_levels_own_order.iter().filter(|index| !marks.contains(index)).copied().collect::<Vec<_>>(),
                "{slug} plan {position}: nothing but a mark moves, and it keeps the level's order among the rest"
            );
            if marks.is_empty() {
                assert_eq!(
                    order, the_levels_own_order,
                    "{slug} places no wall's mark, so its plan is the manifest's own order"
                );
                continue;
            }
            if !the_levels_own_order.contains(&marks[0]) {
                // This plan does not carry the mark: it is the level's
                // own order, whatever plan this is.
                assert_eq!(order, the_levels_own_order, "{slug} plan {position}: the mark is not on it");
                continue;
            }
            assert_eq!(marks.len(), 1, "{slug}: ENA.03 places exactly one mark");
            let mark = marks[0];
            assert_eq!(order.last(), Some(&mark), "{slug}: the mark is pushed after every picture on its plan");
            let wall =
                manifest.objects.iter().position(|object| object.kind == "SKALA").expect("ENA.03 places its wall");
            let (at_wall, at_mark) = (
                order.iter().position(|index| *index == wall).expect("the wall is on the plan"),
                order.iter().position(|index| *index == mark).expect("the mark is on the plan"),
            );
            assert!(at_wall < at_mark, "and the wall the mark is drawn on comes before it: {at_wall} then {at_mark}");
        }
    }
}

/// ONLY ENA.03'S SET PIECE IS A MACHINE THAT RIDES A PLAN. A placement on
/// a plan that moves at the world's own pace does not ride it
/// (`rides_a_plane`), and RAN.01, ZARIA.01 and ZARIA.02 claim every
/// machine they place on exactly that plan — their `plan1` at
/// `speed=100,100` — so those machines are drawn by the placement pass,
/// as they have always been. Measured 2026-12-15 over all four cooked
/// manifests, the only claimed machines on a drifting plan are ENA.03's
/// wall and its mark; that is the boundary of the read
/// `Game::plane_riders` now makes (a machine draws the state its machine
/// reached, `Gadget::current_frame`), so no other level's picture moves
/// with it.
#[test]
fn only_the_set_pieces_of_a_wall_ride_a_drifting_plan() {
    for slug in ["ena-03", "ran-01", "zaria-01", "zaria-02"] {
        let manifest = staged(slug);
        let riders: Vec<&str> = manifest
            .objects
            .iter()
            .filter(|object| rides_a_plane(&manifest.layers, object).is_some() && crate::gadgets::is_gadget(object))
            .map(|object| object.kind.as_str())
            .collect();
        let expected: &[&str] = if slug == "ena-03" { &["SKALA_A", "SKALA"] } else { &[] };
        assert_eq!(
            riders, expected,
            "{slug}: which of its machines rides a plan that does not move at the world's pace"
        );
    }
}
