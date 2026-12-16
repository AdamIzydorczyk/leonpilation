//! The framing of a spent life: the deflated half of the cut
//! travels at its own pace, the black is asked before the cut, a
//! placement asks its rest frame, and a death picture is left where
//! its own art lays it.

use super::*;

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
