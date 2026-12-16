//! Placements and the bodies they stand for: one placement finds
//! every body it stands for, the level's balloon parks without its
//! ladder and hangs from its own rest cell at its mooring, and the
//! frame lookup reaches the kits no object and no state name.

use super::*;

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

/// THE KIT'S PICTURE STANDS ON THE LINE THE BOLT FLIES (the owner, at
/// the picture on 2026-12-16: the shot read as leaving from ABOVE the
/// harpoon the pose holds, not out of its point, docs/JOURNAL.md). A bolt
/// owns no foot line: its `line` is the flight line, the middle of the box
/// it meets things with (`harpoon::Bolt::reach`, "the bolt meets what its
/// picture touches"). `actor_sprite` hangs every other body from the foot
/// of its art, which for a 5 px bar drew the bar wholly ABOVE the line —
/// picture and box two shapes, and a muzzle the ink measured at the tool's
/// own point still looked too high. `bolt_sprite` hangs the art by its
/// centre instead: the drawn bar straddles the line the collision already
/// asks, and the shot leaves the harpoon's point where the pose draws it.
#[test]
fn the_bolts_picture_stands_on_the_line_it_flys() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = manifest
        .unclaimed
        .iter()
        .find(|sheet| sheet.name == "pocisk_harpun")
        .expect("ENA carries the kit")
        .name
        .clone();
    let level = LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: std::collections::BTreeMap::from([(kit.clone(), ll_render::TexId::zero())]),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures: Default::default(),
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        painted_ground: Default::default(),
    };
    let (centre, line) = (1_000.0, 400.0);
    for (axis, frame, mirrored) in [
        (crate::lion::ShotAxis::Across(crate::lion::Facing::Right), 0, false),
        (crate::lion::ShotAxis::Up(crate::lion::Facing::Left), 1, true),
        (crate::lion::ShotAxis::Down(crate::lion::Facing::Left), 2, true),
    ] {
        assert_eq!(crate::harpoon::bullet_picture(axis), (frame, mirrored), "the frame this axis draws");
        let [draw_left, draw_top, draw_width, draw_height] =
            bolt_sprite(&level, &kit, (frame, mirrored), (centre, line)).expect("the kit the load named draws").dst;
        let (art_centre_x, art_centre_y) = (draw_left + draw_width / 2.0, draw_top + draw_height / 2.0);
        assert!(
            (art_centre_x - centre).abs() <= 1.0,
            "the bar stays centred on the body's line across, whichever way he faces: {axis:?} drew {draw_left}..{:.0}",
            draw_left + draw_width
        );
        assert!(
            (art_centre_y - line).abs() <= 1.0,
            "…and on the line it flies DOWNWARD: the picture spans {draw_top}..{:.0} around {line}",
            draw_top + draw_height
        );
        assert!(
            draw_top < line && draw_top + draw_height > line,
            "the bar straddles the line, never stands wholly above it"
        );
        let picture = sheet_frame(&level, &kit, frame).expect("the frame the draw reads");
        let half_height = picture.height as f32 / 2.0;
        let above_line = line - draw_top;
        assert!(
            above_line <= half_height + 1.0,
            "the whole of the offset the picture moved down is half its own height, not a taste: {} px of art, {above_line:.1} px above the line",
            picture.height
        );
    }
}
