//! Where the records place the level's screens: the pause
//! plate, the back-to-menu ask and its pointer at the map's own
//! size, and the continuation ask with the kept count at its
//! art's place.

use super::*;

/// The bundle that carries the GAME's own screens — the map's
/// records and the continuation ask among them — read from the very
/// path the game reads (`menu::SCREENS_BUNDLE`).
fn screens_bundle() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(crate::menu::SCREENS_BUNDLE);
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .expect("the screens bundle is staged here and is not: docs/provenance.md");
    ron::from_str(&text).expect("a shipped manifest parses")
}

/// The pause plate, position and all: the record places it at its
/// offset with the frame's own anchor compensating — `pauza.seq`
/// frame 0 stands at (−anchor) = (116,86) — and its 41 frames
/// cycle at the record's arg 2, read as ticks of the 50 ms clock.
/// No `background` line, no background picture: the stopped level
/// shows through.
#[test]
fn the_pause_plate_stands_where_its_record_puts_it() {
    let pages = screens_of(&bundle("zaria-01"), ScreenKind::Pause).expect("zaria-01 carries PAUZA.MNU");
    assert_eq!(pages.len(), 1, "the block defines one pause screen");
    assert_eq!(pages[0].name, "pauza");
    assert_eq!(pages[0].pictures.len(), 1, "the plate is the screen's only picture");
    let picture = picture(&pages[0], "pauza");
    assert_eq!(picture.frames.len(), 41, "every frame of the plate cycles — that is the animation");
    assert_eq!(picture.every_ms, Some(100), "arg 2 on the 50 ms engine clock");
    let (source_left, source_top, source_width, source_height, [left, top, right, bottom]) = picture.frames[0];
    assert_eq!((source_left, source_top, source_width, source_height), (0, 0, 92, 26), "the frame's pixels");
    assert_eq!((left, top, right, bottom), (116.0, 86.0, 208.0, 112.0), "and where the anchor places them");
}

/// The ask, position and all: the yellow question at (36,60), the
/// two words under it at (86,105) and (170,106) — all from the
/// frames' anchors, none typed here. The words are buttons and
/// carry TWO faces each — idle and stood — and the record's
/// `cursor=` line names the drawn pointer at its own 24×24; the
/// walk order is the words' canvas order, tak left of nie. The
/// answer law is the records' `;T||t`, `;N||n`, `;Esc` — checked
/// by the test below against every shipped block.
#[test]
fn the_ask_stands_where_its_record_puts_it() {
    let pages = screens_of(&bundle("zaria-01"), ScreenKind::QuitAsk).expect("zaria-01 carries DOMENU.MNU");
    let page = &pages[0];
    assert_eq!(page.name, "domenu");
    for (sheet, at) in [("powrot", (36.0, 60.0)), ("tak", (86.0, 105.0)), ("nie", (170.0, 106.0))] {
        let picture = picture(page, sheet);
        let [left, top, ..] = picture.frames[0].4;
        assert_eq!((left, top), at, "{sheet} stands where its frame's anchor puts it");
    }
    assert_eq!(picture(page, "powrot").frames.len(), 1, "the question is no one's button: one face");
    for sheet in ["tak", "nie"] {
        assert_eq!(picture(page, sheet).frames.len(), 2, "{sheet} carries its STOOD face — the record's, not ours");
    }
    let walked = |sheet_name: &str| picture(page, sheet_name).frames[0].4[0];
    assert!(walked("tak") < walked("nie"), "the walk goes left to right in canvas order");
    let asks: Vec<ScreenAsk> = page.select.iter().map(|option| option.asked).collect();
    assert_eq!(asks, [ScreenAsk::Yes, ScreenAsk::No], "the left word answers tak, the right nie");
    let cursor = page.cursor.as_ref().expect("the record's own cursor= line names a pointer");
    assert_eq!((cursor.sheet.as_str(), cursor.frames[0].2, cursor.frames[0].3), ("mouse", 24, 24));
    // Standing tests: on a word, between them, outside all.
    assert_eq!(page.stands_on([100.0, 120.0]), Some(0), "the pointer stands on tak");
    assert_eq!(page.stands_on([200.0, 120.0]), Some(1), "and on nie");
    assert_eq!(page.stands_on([160.0, 90.0]), None, "the question itself is nobody's button");
}

/// The ask's pointer is the map's pointer, one size: `frame_map`
/// draws its cursor at raw record pixels in the world it frames —
/// `view_size(zoom)` (view.rs) — and the level camera frames the
/// same world at the same units. So the two are pinned by one
/// arithmetic: the sheet is 24×24 raw world px at every zoom,
/// placed at its canvas place with the record's anchor offset in
/// raw px (asked 2026-12-03: "cursor size is not consistent,
/// should be scaled to same size like in main menu").
#[test]
fn the_ask_pointer_is_the_maps_pointer_size() {
    // The record's own mouse.seq: 24×24, its tip 1 px into the sheet.
    let frame = (0, 0, 24, 24, [1.0, 0.0, 25.0, 24.0]);
    let at = [100.0, 50.0]; // where the mouse stands on the record's canvas
    for zoom in [1.0f32, 2.0, 4.0] {
        // The view both cameras hold: `view_size`'s frame.
        let camera = ll_render::Camera::new(1000.0, 500.0, 1280.0 / zoom, 720.0 / zoom);
        let [dx, dy, dw, dh] = cursor_world_rect(&camera, at, frame);
        assert_eq!([dw, dh], [24.0, 24.0], "raw record pixels, as frame_map draws them, at any zoom");
        // Its place: the canvas place at this screen's scale, plus
        // the record's +1 px tip offset in raw px — the map's
        // anchor subtraction, same sign, same units.
        let (scale_across, scale_down) = (1280.0 / zoom / BACK_W as f32, 720.0 / zoom / BACK_H as f32);
        assert_eq!(
            [dx - camera.left, dy - camera.top],
            [at[0] * scale_across + 1.0, at[1] * scale_down],
            "at the place it points, anchor-compensated in raw px"
        );
    }
}

/// THE GAME'S OWN ASK, position and all. Its record stands in the
/// screens bundle the map reads, and it places every picture at
/// (0,0) — the art's own anchors carry the placement: the green
/// question `dalej` at (45,100), the × mark `x` at (155,54), the
/// scepter `berlo` cycling its 30 frames at arg 5 (the 50 ms engine
/// clock, the reading every screen here uses), and the two words
/// with their STOOD faces at (86,145) and (171,146). The words are
/// `ctak`/`cnie` — the same tak and nie under this screen's own
/// prefix — and they answer what the level's ask words answer,
/// because it is the same ask: the record keys them T/t, N/n and
/// Escape, and `check_record_keys` reads those lines against this
/// very table when the page is composed.
#[test]
fn the_continuation_ask_stands_where_its_record_puts_it() {
    let manifest = screens_bundle();
    let pages = continue_pages(&manifest, 1).expect("the screens bundle carries the kontyn ask");
    assert_eq!(pages.len(), 1, "the game defines one continuation ask");
    assert_eq!(pages[0].name, "kontyn");
    for (sheet, at) in
        [("dalej", (45.0, 100.0)), ("x", (155.0, 54.0)), ("ctak", (86.0, 145.0)), ("cnie", (171.0, 146.0))]
    {
        let picture = picture(&pages[0], sheet);
        let [left, top, ..] = picture.frames[0].4;
        assert_eq!((left, top), at, "{sheet} stands where its frame's anchor puts it");
    }
    let bg = picture(&pages[0], "continue");
    assert_eq!((bg.frames[0].2, bg.frames[0].3), (320, 200), "the ask's own canvas-wide background");
    let scepter = picture(&pages[0], "berlo");
    assert_eq!(scepter.frames.len(), 30, "every frame of the animated scepter cycles — that is the animation");
    assert_eq!(scepter.every_ms, Some(250), "arg 5 on the 50 ms engine clock");
    for sheet in ["ctak", "cnie"] {
        assert_eq!(
            picture(&pages[0], sheet).frames.len(),
            2,
            "{sheet} carries its STOOD face — the record's, not ours"
        );
    }
    let asks: Vec<ScreenAsk> = pages[0].select.iter().map(|option| option.asked).collect();
    assert_eq!(asks, [ScreenAsk::Yes, ScreenAsk::No], "the left word answers tak, the right nie");
    let cursor = pages[0].cursor.as_ref().expect("the record's own cursor= line names a pointer");
    assert_eq!((cursor.sheet.as_str(), cursor.frames[0].2, cursor.frames[0].3), ("mouse", 24, 24));
    assert_eq!(pages[0].stands_on([100.0, 160.0]), Some(0), "the pointer stands on tak");
    assert_eq!(pages[0].stands_on([200.0, 160.0]), Some(1), "and on nie");
    assert_eq!(pages[0].stands_on([160.0, 110.0]), None, "the question itself is nobody's button");
    // The record's own `key=` lines, answered by this table.
    assert_eq!(asked_by(ScreenKind::Continue, None, Some(KeyCode::KeyT)), ScreenAsk::Yes, "key=84,1");
    assert_eq!(asked_by(ScreenKind::Continue, None, Some(KeyCode::KeyN)), ScreenAsk::No, "key=78,0");
    assert_eq!(
        asked_by(ScreenKind::Continue, Some(KeyAction::Quit), None),
        ScreenAsk::No,
        "key=27,0: Escape is this ask's nie, never a way out of it"
    );
    assert_eq!(asked_by(ScreenKind::Continue, Some(KeyAction::MoveRight), None), ScreenAsk::GrabRight);
    assert_eq!(asked_by(ScreenKind::Continue, Some(KeyAction::Jump), None), ScreenAsk::Confirm);
}

/// THE NUMBER THE ASK SHOWS, read against the art rather than typed
/// here: the record places the × mark and writes no digit line,
/// because the count is the run's to know; the strip that answers
/// the mark is the bundle's own, and its frames' anchors put a
/// digit at the mark's right edge, on its line. A longer count is
/// laid one digit width on — this engine's one law for a digit
/// strip, the belt's (`present::hud`) — and the frame index is
/// the digit, as it is there.
#[test]
fn the_continuation_ask_shows_the_kept_count_where_its_own_art_places_it() {
    let manifest = screens_bundle();
    let strip = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == DIGIT_STRIP)
        .expect("the screens bundle carries its digit strip");
    assert_eq!(strip.frames.len(), 10, "one frame per digit");
    assert!(strip.frames[1].width < strip.frames[0].width, "the second frame is the narrow one: a `1`");

    let one = continue_pages(&manifest, 7).expect("the ask stands");
    let mark = picture(&one[0], "x").frames[0];
    let digits: Vec<&Picture> = one[0].pictures.iter().filter(|picture| picture.sheet == DIGIT_STRIP).collect();
    assert_eq!(digits.len(), 1, "a count of seven is one digit");
    let digit = digits[0].frames[0];
    let seven = &strip.frames[7];
    assert_eq!(
        (digit.0, digit.1, digit.2, digit.3),
        (seven.left, seven.top, seven.width, seven.height),
        "and it is the seventh frame"
    );
    assert!(
        digit.4[0] >= mark.4[2] && digit.4[0] <= mark.4[2] + 6.0,
        "the number begins at the mark's own right edge: {} vs {}",
        digit.4[0],
        mark.4[2]
    );
    assert!(digit.4[1] >= mark.4[1] - 4.0 && digit.4[1] <= mark.4[3], "on the mark's own line");

    let two = continue_pages(&manifest, 12).expect("the ask stands");
    let ds: Vec<&Picture> = two[0].pictures.iter().filter(|picture| picture.sheet == DIGIT_STRIP).collect();
    assert_eq!(ds.len(), 2, "twelve is two digits");
    assert_eq!(
        (ds[0].frames[0].0, ds[1].frames[0].0),
        (strip.frames[1].left, strip.frames[2].left),
        "a one, then a two"
    );
    assert_eq!(
        ds[1].frames[0].4[0],
        ds[0].frames[0].4[0] + ds[0].frames[0].2 as f32,
        "the next digit one width on, the belt's law"
    );
}
