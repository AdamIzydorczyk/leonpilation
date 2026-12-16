// The level-screen law pins — the same module, moved out at the
// spelling docs/testing-and-harness.md §Where tests live gives on
// size (2026-12-16, the level_screens.rs size payment,
// docs/JOURNAL.md): the level screen and its pins together stood over the
// 1 000-code-line law; the screen code alone does not, so it stays
// whole and the pins move. `use super::*` still sees the private
// items; names, counts and output are unchanged.
use super::*;
use crate::config::Args;
use crate::flow::tests::zaria_01;
use clap::Parser;
use ll_format::manifest::Manifest;
use ll_render::Renderer;
use std::path::Path;

/// One shipped bundle, read exactly as the game reads it. These
/// manifests are inputs this repository carries and stages
/// (docs/provenance.md): a missing one is a broken checkout.
fn bundle(slug: &str) -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(format!("assets_cooked/{slug}"));
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .unwrap_or_else(|_| panic!("{slug}'s bundle is staged here and is not: docs/provenance.md"));
    ron::from_str(&text).expect("a shipped manifest parses")
}

/// The bundle that carries the GAME's own screens — the map's
/// records and the continuation ask among them — read from the very
/// path the game reads (`menu::SCREENS_BUNDLE`).
fn screens_bundle() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(crate::menu::SCREENS_BUNDLE);
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .expect("the screens bundle is staged here and is not: docs/provenance.md");
    ron::from_str(&text).expect("a shipped manifest parses")
}

fn picture<'a>(page: &'a Page, sheet: &str) -> &'a Picture {
    page.pictures.iter().find(|picture| picture.sheet == sheet).unwrap_or_else(|| panic!("the screen draws {sheet}"))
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

/// The help board is the level's OWN: every bundle answers for its
/// own pages — zaria-01 two, junction three (the records say so,
/// and junction's `background=junction.pcx` names its own
/// background LAYER, read as the whole plane), ena2 one. The page
/// each `next`/`prev` button jumps to is the number the record
/// writes as its arg, wrap included.
#[test]
fn the_help_pages_are_the_levels_own_in_the_records_own_order() {
    let manifest = bundle("zaria-01");
    let pages = screens_of(&manifest, ScreenKind::Help).expect("zaria-01 carries POMOC1/2.MNU");
    assert_eq!(
        pages.iter().map(|page| page.name.as_str()).collect::<Vec<_>>(),
        ["pomoc1", "pomoc2"],
        "the records' own page numbers order the pages"
    );
    assert_eq!(
        (pages[0].next, pages[0].prev),
        (Some(1), Some(1)),
        "p1: next→pomoc2, prev→pomoc2 — the record's own numbers"
    );
    assert_eq!((pages[1].next, pages[1].prev), (Some(0), Some(0)));
    let back = picture(&pages[0], "back");
    assert_eq!(back.frames.len(), 1, "one board background");
    assert_eq!(back.frames[0].2, 320, "the authored canvas it covers");

    let junction = bundle("junction");
    let pages = screens_of(&junction, ScreenKind::Help).expect("junction carries three help pages");
    assert_eq!(pages.len(), 3);
    assert_eq!((pages[0].next, pages[0].prev), (Some(1), Some(2)), "the wrap is written in the records, page by page");
    assert_eq!((pages[2].next, pages[2].prev), (Some(0), Some(1)));
    assert_eq!(picture(&pages[0], "junction").frames[0].2, 320, "its own background LAYER stands behind it");

    let ena02 = bundle("ena2");
    let pages = screens_of(&ena02, ScreenKind::Help).expect("ena2 carries one help page");
    assert_eq!(pages.len(), 1, "a block that defines one page shows one page");
    assert_eq!((pages[0].next, pages[0].prev), (None, None), "and its record names no turning");
}

/// The engine speaks every key the shipped records name — code 0
/// (the wildcard) or one `record_key` bridges. A record keying a
/// word the engine does not speak is said out loud by `compose`
/// for a bundle from another tree; for these bundles it never is.
#[test]
fn the_engine_speaks_every_key_the_shipped_records_name() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("assets_cooked");
    let mut seen = 0;
    for entry in std::fs::read_dir(&root).expect("the staged bundles are here") {
        let dir = entry.expect("a bundle entry").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let Ok(manifest) = ron::from_str::<Manifest>(&text) else { continue };
        for screen in &manifest.screens {
            for entry in screen.entries.iter().filter(|entry| entry.kind == "key") {
                seen += 1;
                assert!(
                    entry.left == 0 || record_key(entry.left).is_some(),
                    "{} keys {}, no word for it",
                    screen.name,
                    entry.left
                );
            }
        }
    }
    assert!(seen >= 66, "every block's screens carry their keys — saw {seen}");
}

/// Two pointers never stand at once, and which screens say so is
/// the records' own: every shipped ask and help page names a
/// `cursor=` — the system cursor must stand aside there — and no
/// shipped pause plate does, so the system's stays over the
/// plate. Read per page, per staged bundle (asked 2026-12-03:
/// "system and game cursor are visible in same time").
#[test]
fn the_records_say_which_screens_hide_the_system_cursor() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("assets_cooked");
    let mut seen = [0; 3];
    for entry in std::fs::read_dir(&root).expect("the staged bundles are here") {
        let dir = entry.expect("a bundle entry").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let Ok(manifest) = ron::from_str::<Manifest>(&text) else { continue };
        for (kind_index, kind) in [ScreenKind::QuitAsk, ScreenKind::Help, ScreenKind::Pause].iter().enumerate() {
            let Some(pages) = screens_of(&manifest, *kind) else { continue };
            seen[kind_index] += pages.len();
            let drawn = !matches!(kind, ScreenKind::Pause);
            for page in 0..pages.len() {
                let show = ScreenShow {
                    kind: *kind,
                    pages: pages.clone(),
                    page,
                    clock: 0.0,
                    grab: None,
                    hover: None,
                    art: BTreeMap::new(),
                };
                assert_eq!(
                    hides_system_cursor(&show),
                    drawn,
                    "{}/{} page {page}: the record {} a cursor= line",
                    dir.file_name().unwrap().to_string_lossy(),
                    kind.what(),
                    if drawn { "names" } else { "names no" }
                );
            }
        }
    }
    assert!(seen.iter().all(|seen| *seen >= 12), "every staged block carries all three screens — saw {seen:?}");
}

/// One table, every screen's law. A press only (releases never
/// answer), F11 never the screen's, the records' letters for the
/// ask, the walk and confirm of the interactive ask (asked
/// 2026-12-03), and one wildcard for the pause — the same any-key
/// exit a deflation's own record names.
#[test]
fn one_table_answers_every_level_screen() {
    use KeyAction as K;
    use KeyCode as C;
    let table: Vec<(ScreenKind, Option<K>, Option<C>, ScreenAsk)> = vec![
        (ScreenKind::Pause, None, Some(C::KeyM), ScreenAsk::Resume),
        (ScreenKind::Pause, Some(K::MoveRight), None, ScreenAsk::Resume),
        (ScreenKind::Pause, Some(K::ToggleFullscreen), None, ScreenAsk::Nothing),
        (ScreenKind::QuitAsk, None, Some(C::KeyT), ScreenAsk::Yes),
        (ScreenKind::QuitAsk, None, Some(C::KeyN), ScreenAsk::No),
        (ScreenKind::QuitAsk, Some(K::Quit), Some(C::Escape), ScreenAsk::No),
        (ScreenKind::QuitAsk, None, Some(C::Enter), ScreenAsk::Confirm),
        (ScreenKind::QuitAsk, Some(K::Jump), Some(C::Space), ScreenAsk::Confirm),
        (ScreenKind::QuitAsk, Some(K::MoveRight), Some(C::ArrowRight), ScreenAsk::GrabRight),
        (ScreenKind::QuitAsk, Some(K::MoveLeft), Some(C::ArrowLeft), ScreenAsk::GrabLeft),
        (ScreenKind::QuitAsk, Some(K::ZoomIn), None, ScreenAsk::Nothing),
        (ScreenKind::Help, Some(K::Quit), Some(C::Escape), ScreenAsk::No),
        (ScreenKind::Help, Some(K::Help), Some(C::F1), ScreenAsk::No),
        (ScreenKind::Help, Some(K::MoveLeft), None, ScreenAsk::Prev),
        (ScreenKind::Help, Some(K::MoveRight), None, ScreenAsk::Next),
        (ScreenKind::Help, None, Some(C::ArrowLeft), ScreenAsk::Prev),
        (ScreenKind::Help, None, Some(C::ArrowRight), ScreenAsk::Next),
        // The confirm word turns the page, as the reference
        // build's selector reads its pages.
        (ScreenKind::Help, Some(K::Jump), None, ScreenAsk::Next),
        (ScreenKind::Help, None, Some(C::Enter), ScreenAsk::Next),
        (ScreenKind::Help, Some(K::ToggleFullscreen), None, ScreenAsk::Nothing),
    ];
    for (kind, action, code, asked) in table {
        assert_eq!(asked_by(kind, action, code), asked, "{kind:?}: {action:?}/{code:?}");
    }
}

/// The world waits behind a standing screen: no fixed-step tick,
/// no playback advance, the lion exactly where he stopped — while
/// the records' own word lets him go. (The music law — the tune
/// plays on — is the same shape: nothing here touches the mixer.)
#[test]
fn a_standing_screen_stops_the_fixed_step_and_the_records_word_lets_go() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()));
    game.run = RunState::Playing;
    let (steps, lion_x, lion_y) = (
        game.phys_steps,
        game.world.lion.as_ref().expect("the lion").centre,
        game.world.lion.as_ref().expect("the lion").foot_line,
    );
    assert!(game.open_level_screen(ScreenKind::Pause), "zaria-01's own record defines the plate");
    // The REAL frame: the state table's LevelScreen arm owns the
    // whole frame, so `physics_tick` is never reached — whatever
    // the wall clock says between calls.
    for _ in 0..8 {
        game.frame();
    }
    assert_eq!(game.phys_steps, steps, "the fixed step waits while the plate stands");
    let lion = game.world.lion.as_ref().expect("the lion");
    assert_eq!((lion.centre, lion.foot_line), (lion_x, lion_y), "and the level is exactly where it stopped");
    let RunState::LevelScreen(show) = &game.run else { panic!("the plate stands") };
    assert_eq!(show.kind, ScreenKind::Pause);
    game.answer_level_screen(Some(KeyAction::ToggleMusic), None);
    assert!(matches!(game.run, RunState::Playing), "any key — the record's wildcard — lets go");
}

/// A yes answered at the ask hands the run to the map — the
/// record's own `tak`, and the same edge every other level-to-map
/// hand uses.
#[test]
fn the_asks_tak_hands_the_run_to_the_map() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()));
    game.run = RunState::Playing;
    assert!(game.open_level_screen(ScreenKind::QuitAsk));
    game.answer_level_screen(None, Some(KeyCode::KeyT));
    assert!(matches!(game.run, RunState::Menu(_)), "T answers the records own tak: the map takes the run");
}

/// The ask's tak takes the level's speakers down with the run
/// (asked 2026-12-03: "walkman music keeps playing in the main
/// menu after leaving play" — the sit's song stood when the ask
/// answered yes, and the menu heard it ever after). The game's own
/// mute keeps the real device away; the mixer is the test's, so
/// the question stays about WHICH voices stand, never about a card.
#[test]
fn the_asks_tak_takes_the_levels_speakers_down_with_it() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()));
    game.run = RunState::Playing;
    // The level's own bank and tunes on a test mixer — the rows,
    // names and rates are the shipped ones, no device is involved.
    game.world.sound = crate::sound::Sound::open_for_tests(std::path::Path::new("assets_cooked/zaria-01"));
    // The level heard and standing as if the lion had walked to its
    // water and sat down with his radio: the tune, the waterfall,
    // and the song its `[A_BORRING sample=2]` row names.
    game.world.sound.play_music();
    game.world.sound.stand("wodospad.wav", 1.0);
    game.world.sound.stand_index(2, 1.0);
    game.world.walkman_song = Some(2);
    assert_eq!(game.world.sound.standing_voices(), 3, "the tune, the water and the radio all stand");
    assert!(game.open_level_screen(ScreenKind::QuitAsk));
    game.answer_level_screen(None, Some(KeyCode::KeyT));
    assert!(matches!(game.run, RunState::Menu(_)), "the tak still takes the map");
    assert_eq!(game.world.sound.standing_voices(), 0, "and nothing of the level plays under the menu");
}

/// The ask is interactive (asked 2026-12-03): the walk stands on
/// a word — the left key takes the left word, the walk wraps —
/// and the confirm word answers the word that stands. Nie answered
/// plays on; tak answered takes the map.
#[test]
fn the_walk_stands_on_a_word_and_the_confirm_answers_it() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()));
    game.run = RunState::Playing;

    assert!(game.open_level_screen(ScreenKind::QuitAsk));
    game.answer_level_screen(Some(KeyAction::MoveLeft), None);
    let RunState::LevelScreen(show) = &game.run else { panic!("the ask stands") };
    assert_eq!(show.stood(), Some(0), "Left stands the hold on tak — the left word");
    game.answer_level_screen(Some(KeyAction::MoveRight), None);
    game.answer_level_screen(Some(KeyAction::MoveRight), None);
    let RunState::LevelScreen(show) = &game.run else { panic!("still standing") };
    assert_eq!(show.stood(), Some(0), "the walk wraps — twice right stands back where it started");
    game.answer_level_screen(Some(KeyAction::MoveRight), None);
    game.answer_level_screen(Some(KeyAction::Jump), None);
    assert!(matches!(game.run, RunState::Playing), "nie stood and was confirmed: the level plays again");
    assert!(game.open_level_screen(ScreenKind::QuitAsk));
    game.answer_level_screen(Some(KeyAction::MoveLeft), None);
    game.answer_level_screen(None, Some(KeyCode::Space));
    assert!(matches!(game.run, RunState::Menu(_)), "tak stood and Space confirmed: the map takes the run");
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

/// THE ASK IN THE RUN. A run whose lives are spent and which kept
/// no scepter ends as it always did; one that kept one is ASKED, and
/// its TAK spends one scepter and puts the lion back at the spot the
/// level marked, on its starting lives, with the level as it stood
/// (asked 2026-12-05: "berlo should be collectable, it give
/// additional chance when lion lost all lifes…", and the same day at
/// the picture: "after chose yes to continue on use buawa lion should
/// back to last checkpoint with 5 lives" — that second ask is what
/// this pins, and it supersedes "start level again").
#[test]
fn a_run_that_kept_a_scepter_is_asked_and_may_go_on() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&crate::flow::tests::zaria_02()));
    game.run = RunState::Playing;
    game.world.lives = 0;
    game.world.berlo = 0;
    assert!(!game.open_continue_ask(), "with nothing kept nothing is asked: the run ends as it always did");
    game.world.berlo = 2;
    assert!(game.open_continue_ask(), "with a scepter kept, the game's own ask stands");
    let RunState::LevelScreen(show) = &game.run else { panic!("the ask owns the window") };
    assert_eq!(show.kind, ScreenKind::Continue, "and what stands is the game's ask, not a level screen");
    // Where this run had got to: the last crown it touched marked a
    // spot, the lion was standing somewhere else, and the level had
    // things done behind it — a crown part won, a pickup taken.
    let marked = (512.0, 640.0);
    game.world.checkpoint = marked;
    let done = &mut game.world.lion.as_mut().expect("the run stands in its level");
    done.centre = 900.0;
    done.foot_line = 700.0;
    done.set_energy(0.0);
    game.world.crown_parts = 1;
    game.world.hidden_objects.push(7);
    game.answer_level_screen(None, Some(KeyCode::KeyT));
    assert!(matches!(game.run, RunState::Playing), "tak: the ask comes down and the level plays on");
    assert_eq!(game.world.lives, game.world.tunables.start_lives, "on the level's own starting lives");
    assert_eq!(game.world.berlo, 1, "one scepter spent, the rest kept");
    let back = game.world.lion.as_ref().expect("the lion stands again");
    assert_eq!(
        (back.centre, back.foot_line),
        marked,
        "at the spot the last crown marked, not at the level's beginning"
    );
    assert_eq!(
        back.energy(),
        game.world.tunables.energy_at_start,
        "his energy back, as every return from a spent life has it"
    );
    assert_eq!(game.world.crown_parts, 1, "the level is not replayed: what the run did stands, crown and all");
    assert_eq!(game.world.hidden_objects, vec![7], "and the fruit he took is still gone");
}

/// …and the other answer is the one a spent run always had: the map,
/// with nothing spent by an answer that spends nothing.
#[test]
fn a_run_that_answers_its_ask_on_nie_goes_to_the_map() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&crate::flow::tests::zaria_02()));
    game.run = RunState::Playing;
    game.world.lives = 0;
    game.world.berlo = 1;
    assert!(game.open_continue_ask());
    game.answer_level_screen(Some(KeyAction::Quit), None);
    assert!(matches!(game.run, RunState::Menu(_)), "Escape is this ask's nie, and the nie is the map");
    assert_eq!(game.world.berlo, 1, "nothing is spent by an answer that spends nothing");
}

/// A click answers exactly the word the pointer stands on — the
/// map's law. A click standing on nothing asks nothing.
#[test]
fn a_click_answers_exactly_the_word_the_pointer_stands_on() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()));
    game.run = RunState::Playing;
    assert!(game.open_level_screen(ScreenKind::QuitAsk));
    game.level_screen_click();
    assert!(matches!(game.run, RunState::LevelScreen(_)), "a click standing on nothing asks nothing");
    let RunState::LevelScreen(show) = &mut game.run else { return };
    show.hover = Some(0); // the frames set this from the pointer; stands_on is pinned above
    game.level_screen_click();
    assert!(matches!(game.run, RunState::Menu(_)), "standing on tak and clicking answers tak");
}
