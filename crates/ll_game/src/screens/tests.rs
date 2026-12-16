// The screens law pins — the same module, moved out at the
// spelling docs/testing-and-harness.md §Where tests live gives on
// size (2026-12-16, the screens.rs size payment,
// docs/JOURNAL.md): the screen and its pins together stood over the
// 1 000-code-line law; the screen code alone does not, so it stays
// whole and the pins move. `use super::*` still sees the private
// items; names, counts and output are unchanged.
use super::*;

use crate::config::Args;
use crate::flow::tests::zaria_01;
use clap::Parser;
use ll_render::Renderer;

/// Paint-preparation, pinned ahead of the split (step 1): `paint_menu`
/// reads and uploads ONCE — "uploaded once and kept between menus
/// like the shared textures" — so a reopened map (a level's end, a
/// restart, any later `show_menu`) stands on the same textures,
/// never a second read. And the order law of every vector it builds:
/// one word per corner in `menu::CORNERS` order, its fallback label
/// spelling that corner's own word; one entry per option row in
/// `menu::OPTION_ITEMS` order, the authored label present exactly
/// where `menu::AUTHORED_LABELS` authors one; one line per
/// `menu::CREDITS_LINES`; the invitation word there. No records are
/// needed for these counts — they are the drawer's law either way.
#[test]
fn the_map_is_painted_once_and_keeps_the_forms_order() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    game.show_menu();
    let first = game.app.menu_paint.as_ref().expect("the first menu paints");
    assert_eq!(first.words.len(), menu::CORNERS.len(), "one word per corner of the map");
    for (word_index, word) in first.words.iter().enumerate() {
        let want =
            menu::label(&menu::CORNERS[word_index].word().to_uppercase(), 2).expect("the sheet spells the corners");
        assert_eq!(
            (
                usize::from(u16::try_from(word.label.width).unwrap()),
                usize::from(u16::try_from(word.label.height).unwrap())
            ),
            (want.width, want.height),
            "and each fallback label is that corner's own word"
        );
    }
    assert!(first.invitation.is_some(), "the invitation word is prepared with the rest");
    assert_eq!(first.screen.options.len(), menu::OPTION_ITEMS.len(), "one label per option row, in the form's order");
    assert_eq!(
        first.screen.option_labels.len(),
        menu::OPTION_ITEMS.len(),
        "and authored labels are indexed by ROW — as the drawer indexes them"
    );
    for (row, label) in first.screen.option_labels.iter().enumerate() {
        assert_eq!(
            label.is_some(),
            menu::AUTHORED_LABELS.iter().any(|(label_row, _, _)| *label_row == row),
            "row {row} carries an authored label exactly where one is authored"
        );
    }
    assert_eq!(first.screen.credits.len(), menu::CREDITS_LINES.len(), "one line per named credit, nothing else");
    // The once-law: a reopened map stands on the first upload,
    // not on a second read of the container.
    let kept = (first.words[0].label.tex, first.screen.options[0].tex, first.screen.on.tex, first.screen.ok_word.tex);
    game.show_menu();
    let again = game.app.menu_paint.as_ref().expect("and it stands again");
    assert_eq!(
        (again.words[0].label.tex, again.screen.options[0].tex, again.screen.on.tex, again.screen.ok_word.tex),
        kept,
        "a reopened menu is the SAME upload — read once, kept between menus"
    );
}
/// A window-side picture at a known size and anchor, built by
/// hand: the hit-test law is GEOMETRY, and the point it must never
/// drift from is where `place`/`place_label`/`draw_word_pair`
/// stand the picture, not what any adapter uploaded.
fn art(width: u32, height: u32, anchor: [i32; 2]) -> Paint {
    Paint { tex: ll_render::TexId::zero(), width, height, anchor }
}
/// The ONE empty screen paint: every part present at zero size, so
/// it answers nothing anywhere and a test may stand one real thing
/// in its place.
fn empty_screen() -> ScreenPaint {
    let blank = || art(0, 0, [0, 0]);
    ScreenPaint {
        plate: None,
        form: None,
        options: (0..menu::OPTION_ITEMS.len()).map(|_| blank()).collect(),
        option_labels: (0..menu::OPTION_ITEMS.len()).map(|_| None).collect(),
        on: blank(),
        off: blank(),
        difficulty: ValuePaint { off: None, off_em: None, on: None, on_em: None },
        yes_no: ValuePaint { off: None, off_em: None, on: None, on_em: None },
        ok: None,
        ok_em: None,
        cancel: None,
        cancel_em: None,
        ok_word: blank(),
        cancel_word: blank(),
        bar_full: None,
        bar_empty: None,
        knob: None,
        knob_em: None,
        credits: vec![],
    }
}
/// A map paint carrying these corner words over that screen.
fn map_paint(words: Vec<WordPaint>, screen: ScreenPaint) -> MenuPaint {
    MenuPaint { back: None, words, arrows: vec![], invitation: None, pointer: None, screen }
}
/// Hit-testing, pinned ahead of the split (step 1): a click answers
/// exactly the rectangle the DRAWER covers. `inside` is half-open;
/// `art_rect` is `place`'s subtraction (top-left at −anchor);
/// `sheet_rect` centres a label on its spot and `below` stands it
/// one line under; `word_rect` moves a record word so its MIDDLE
/// stands on the row's spot, and `sheet_word_rect` centres the
/// sheet's word on the same spot. On those, `word_over` answers
/// the record's rectangle where the record is and the fallback
/// label's where it is not; `arrow_over` answers an arrow by its
/// WHOLE picture — pose and START word are one ask — and a label
/// arrow by its place at the fallback spot. No adapter, no
/// records: the rectangles are built by hand, and the test is that
/// ask and picture share one law.
#[test]
fn a_point_answers_exactly_the_rectangle_that_stands() {
    // `inside` is half-open: the near edge belongs, the far edge
    // belongs to the next rectangle — so two touching asks never
    // both answer one point.
    let rect = (10.0, 20.0, 30.0, 40.0);
    assert!(inside(rect, [10.0, 20.0]) && inside(rect, [39.99, 59.99]));
    assert!(!inside(rect, [9.99, 20.0]) && !inside(rect, [40.0, 60.0]));

    // `art_rect` is exactly what `place` covers: top-left at
    // MINUS the anchor, size as drawn.
    let word_piece = art(40, 20, [-100, -50]);
    assert_eq!(art_rect(&word_piece), (100.0, 50.0, 40.0, 20.0));
    assert!(inside(art_rect(&word_piece), [100.0, 50.0]) && !inside(art_rect(&word_piece), [140.0, 70.0]));

    // A sheet label is CENTRED on its spot; `below` stands it one
    // line under, exactly as `place_label` draws it.
    let label_piece = art(30, 10, [0, 0]);
    assert_eq!(sheet_rect(&label_piece, [100, 100], false), (85.0, 100.0, 30.0, 10.0));
    assert_eq!(sheet_rect(&label_piece, [100, 100], true), (85.0, 106.0, 30.0, 10.0));

    // A record word on a screen row: the row's spot moves it only
    // UP OR DOWN, its middle centred on the row's line, while x
    // stays exactly where the record drew it — one pair's frames
    // serve every row of their kind (`draw_word_pair`). The
    // sheet's word centres on the spot itself.
    let word = art(20, 10, [-3, -7]); // the record's place: x=3
    let spot = [120, 90];
    let record_rect = word_rect(&word, spot);
    assert!(
        (record_rect.0 - 3.0).abs() < 1e-3 && (record_rect.1 + 5.0 - 90.0).abs() < 1e-3,
        "the word's middle on the row's line, its x at the record's place"
    );
    let centred_rect = sheet_word_rect(&label_piece, spot);
    assert!(
        (centred_rect.0 + 15.0 - 120.0).abs() < 1e-3 && (centred_rect.1 + 5.0 - 90.0).abs() < 1e-3,
        "the sheet word's middle stands on the spot"
    );

    // `word_over`: the record's rectangle where the record is…
    let words = vec![
        WordPaint { plain: Some(art(30, 20, [-8, -4])), emphasis: None, label: art(10, 10, [0, 0]) },
        WordPaint { plain: None, emphasis: None, label: art(40, 12, [0, 0]) },
    ];
    let paint = map_paint(words, empty_screen());
    assert_eq!(Game::word_over([20.0, 10.0], &paint), Some(0), "the record word answers at its own rectangle");
    assert_eq!(Game::word_over([50.0, 10.0], &paint), None, "and nothing outside it");
    // …and the fallback label's at the fallback place where it is not.
    let label_rect = sheet_rect(&paint.words[1].label, menu::FALLBACK_WORD_SPOTS[1], false);
    assert_eq!(
        Game::word_over([label_rect.0 + 20.0, label_rect.1 + 6.0], &paint),
        Some(1),
        "the corner with no record answers where its label STANDS"
    );

    // `arrow_over`: pose and START word are ONE ask — a point on
    // either answers the same standing index…
    let menu_paint = MenuPaint {
        back: None,
        words: vec![],
        arrows: vec![ArrowPaint {
            pose: Some(art(50, 30, [-60, -10])),
            start: Some(art(40, 12, [-70, -50])),
            name: None,
            label: None,
        }],
        invitation: None,
        pointer: None,
        screen: empty_screen(),
    };
    assert_eq!(Game::arrow_over([70.0, 20.0], &menu_paint, &[0]), Some(0), "the pose answers");
    assert_eq!(
        Game::arrow_over([80.0, 55.0], &menu_paint, &[0]),
        Some(0),
        "and so does the START word — one picture, one ask"
    );
    // …and a chapter with no record answers at its label's place.
    let label_paint = MenuPaint {
        arrows: vec![ArrowPaint { pose: None, start: None, name: None, label: Some(art(44, 12, [0, 0])) }],
        ..menu_paint
    };
    let label_rect = sheet_rect(
        label_paint.arrows[0].label.as_ref().expect("the label is there"),
        menu::FALLBACK_ARROW_SPOTS[0],
        true,
    );
    assert_eq!(
        Game::arrow_over([label_rect.0 + 2.0, label_rect.1 + 2.0], &label_paint, &[0]),
        Some(0),
        "a label arrow answers where its label stands"
    );
    assert_eq!(
        Game::arrow_over([label_rect.0 - 1.0, label_rect.1 + 2.0], &label_paint, &[0]),
        None,
        "and not beside it"
    );
}
/// `item_over` on an OPCJE screen: a row answers by its label at
/// the sheet spot, by its AUTHORED label at the label column's
/// edge (NOT the sheet spot behind it), by its value pair where
/// that stands, and across a slider's whole track; the bottom
/// words answer as the rows past the switches, at the sheet
/// rectangles the drawer stands them at. Same law, same
/// rectangles — pinned ahead of the split.
#[test]
fn an_opcje_point_answers_its_row_by_what_the_drawer_stands() {
    let mut screen = empty_screen();
    // Every row carries a real sheet label (that is what the form
    // stands when its record spells nothing); row 3 (JOYSTICK)
    // also gets an AUTHORED label at the label edge and its
    // TAK/NIE pair at the value spot.
    screen.options = (0..menu::OPTION_ITEMS.len()).map(|_| art(50, 12, [0, 0])).collect();
    screen.option_labels[3] = Some(art(60, 12, [0, 0]));
    let on = art(24, 10, [-12, -5]);
    screen.yes_no.on = Some(art(24, 10, [-12, -5]));
    screen.ok_word = art(20, 10, [0, 0]);
    screen.cancel_word = art(30, 10, [0, 0]);
    let paint = map_paint(vec![], screen);

    // A row's sheet label answers at its sheet rectangle — the
    // centred spot the drawer stands it at, not the row origin.
    let label_rect = sheet_rect(&paint.screen.options[1], menu::OPTION_ROWS[1], false);
    assert_eq!(
        Game::item_over([label_rect.0 + 1.0, label_rect.1 + 1.0], &paint, menu::Screen::Opcje),
        Some(1),
        "the sheet label's rectangle answers its row"
    );
    // The authored label answers where it STANDS — the label
    // column's edge — as the drawer put it, not the sheet spot.
    let authored_label = art(60, 12, [0, 0]);
    let edge = menu::OPTION_LABEL_EDGE;
    assert_eq!(
        Game::item_over(
            [
                edge[0] as f32 - authored_label.anchor[0] as f32 + 1.0,
                edge[1] as f32 - authored_label.anchor[1] as f32 + 1.0
            ],
            &paint,
            menu::Screen::Opcje
        ),
        Some(3),
        "the authored label answers at the edge it stands at"
    );
    // Its value pair answers where the pair stands: the word's
    // middle on the row's value spot — `word_rect`, one law.
    let value_rect = word_rect(&on, [menu::OPTION_VALUE_X, menu::OPTION_ROWS[3][1]]);
    assert_eq!(
        Game::item_over([value_rect.0 + 12.0, value_rect.1 + 5.0], &paint, menu::Screen::Opcje),
        Some(3),
        "the value word answers where it stands"
    );
    // A slider row is answered across its whole track — the bar,
    // not a word (asked 2026-12-02: a slider is touched, not read),
    // and only across it: past either end no row answers.
    let [track_left, track_right, track_line] = menu::OPTION_TRACKS[0];
    assert_eq!(
        Game::item_over([track_left as f32 - 2.0, track_line as f32], &paint, menu::Screen::Opcje),
        Some(1),
        "the bar's track answers its row"
    );
    assert_eq!(
        Game::item_over([track_right as f32 + 5.0, track_line as f32], &paint, menu::Screen::Opcje),
        None,
        "past the track's far end nothing answers"
    );
    // The two bottom words are rows past the switches, answered at
    // the sheet rectangles the drawer stands them at.
    let rows = menu::OPTION_ITEMS.len() + menu::SCREEN_BUTTONS;
    let ok_rect = sheet_word_rect(&paint.screen.ok_word, menu::SCREEN_OK_ROW);
    let cancel_rect = sheet_word_rect(&paint.screen.cancel_word, menu::SCREEN_CANCEL_ROW);
    assert_eq!(
        Game::item_over([ok_rect.0 + 1.0, ok_rect.1 + 1.0], &paint, menu::Screen::Opcje),
        Some(rows - menu::SCREEN_BUTTONS),
        "OK answers as its row"
    );
    assert_eq!(
        Game::item_over([cancel_rect.0 + 1.0, cancel_rect.1 + 1.0], &paint, menu::Screen::Opcje),
        Some(rows - 1),
        "and ANULUJ as the last"
    );
}
/// The arrow's ask is its whole picture and the press is a state
/// one can SEE change (asked 2026-12-02: "on hover mouse to
/// 'start' arrow it should be 'pressed' and title should change to
/// sprite 'ZARIA I'"). Standing on the invitation's word end holds
/// the ask; the map was drawing the invitation with nothing pressed
/// before that, and draws the arrow itself moved down one px, in
/// its unchanged reds, plus the level's own name after it.
/// The stage the ask-the-map tests stand on: a bare launch's map,
/// adapter and records included, its paint taken. None — with the
/// word §Input roots asks — when the records are not here; silent
/// when there is no adapter, as `belt_bundle` is.
fn fresh_map_painted() -> Option<(Game, MenuPaint)> {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return None; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    if !root.join("data/ANIMACJE").is_file() {
        eprintln!(
            "skip: ANIMACJE is not here, and the arrows are the records' own (docs/testing-and-harness.md §Input roots)"
        );
        return None;
    }
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    game.show_menu();
    let paint = game.app.menu_paint.take().expect("the map painted once");
    Some((game, paint))
}

#[test]
fn hovering_the_start_word_asks_the_map_and_presses_the_arrow() {
    let Some((mut game, paint)) = fresh_map_painted() else { return };
    let RunState::Menu(frame) = &mut game.run else { panic!("a bare launch stands on the map") };
    assert!(!frame.asked, "a map nobody has asked yet presses nothing");
    let band = Band { left: 0.0, top: 0.0, scale: 1.0 };
    let mut rest: Vec<Sprite> = Vec::new();
    Game::draw_arrows(&mut rest, Some(&paint), &band, frame, &[0], Some(0));
    // The invitation's word end — the drawn word below the arrow's
    // head, part of the same ask, not a separate one.
    let word = paint.arrows[0].start.as_ref().expect("the chapter's invitation is its record's");
    frame.pointer =
        Some([-word.anchor[0] as f32 + word.width as f32 - 3.0, -word.anchor[1] as f32 + word.height as f32 - 3.0]);
    Game::pointer_ask(frame, Some(&paint), &[0]);
    assert_eq!(frame.held_ask, Some(menu::Ask::Arrow(0)), "standing on the word is standing on the arrow");
    assert!(!frame.corners && frame.cursor == 0, "the held ask becomes the one cursor, on the arrow group");
    assert!(frame.asked, "standing on an ask IS asking the map");
    let mut asked: Vec<Sprite> = Vec::new();
    Game::draw_arrows(&mut asked, Some(&paint), &band, frame, &[0], Some(0));
    let standing = paint.arrows[0].pose.as_ref().expect("the chapter record carries its own red arrow");
    let name = paint.arrows[0].name.as_ref().expect("the chapter record carries the level's own name");
    let has = |drawn: &[Sprite], piece: &Paint| drawn.iter().any(|sprite| sprite.tex == piece.tex);
    let at = |drawn: &[Sprite], piece: &Paint| -> Option<[f32; 4]> {
        drawn.iter().find(|sprite| sprite.tex == piece.tex).map(|sprite| sprite.dst)
    };
    assert!(
        !has(&rest, standing) && !has(&rest, name),
        "at rest the map shows the invitation frame, unpressed and nameless"
    );
    assert!(has(&asked, standing) && has(&asked, name), "the held ask keeps the arrow's OWN reds and raises its name");
    // The press is a move, not a recolour: the same picture, one
    // map px lower than its anchor place (asked 2026-12-02:
    // "hold on arrow shouldnt change color, should give pressed
    // effect"). The band here is the identity, so the unshifted
    // place is exactly the anchor law.
    let pressed = at(&asked, standing).expect("the pressed arrow is the same picture as the standing one");
    let want = [
        -standing.anchor[0] as f32 + menu::PRESS_SHIFT[0] as f32,
        -standing.anchor[1] as f32 + menu::PRESS_SHIFT[1] as f32,
        standing.width as f32,
        standing.height as f32,
    ];
    assert_eq!(pressed, want, "the press is the move down, colours unchanged");
    assert!(
        has(&rest, word) && !has(&asked, word),
        "the title SWITCHES: asked, the START word gives way to the name — never both at once"
    );
    // The asked map draws nothing of the chapter beyond the moved
    // arrow and the name: the invitation word has given way.
    let drawn = asked
        .iter()
        .filter(|sprite| {
            sprite.tex == standing.tex || paint.arrows[0].name.as_ref().is_some_and(|piece| sprite.tex == piece.tex)
        })
        .count();
    assert_eq!(drawn, asked.len(), "the only chapter art the asked map draws is the pressed arrow and the name");
}
/// The other half of the name law (asked 2026-12-02, later that
/// same day: "all level names appears at once, should be visible
/// only arrows, on hold should appears names"): a run that HAS
/// begun shows its chapters as ARROWS ONLY at rest — no name
/// anywhere — and the one held ask answers with the arrow moved
/// one px down in its unchanged reds, and its name. This
/// supersedes the earlier "after first
/// lauch other arrow with ZARIA level name".
/// The stage both halves of the name-and-press law stand on: an
/// adapter, the records, and a run that HAS begun its level with
/// its map up and painted. None — with the word §Input roots
/// asks for — when the records are not here; silent when there is
/// no adapter, as `belt_bundle` is.
fn started_run_on_its_map() -> Option<(Game, MenuPaint)> {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return None; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    if !root.join("data/ANIMACJE").is_file() {
        eprintln!(
            "skip: ANIMACJE is not here, and the names are the records' own (docs/testing-and-harness.md §Input roots)"
        );
        return None;
    }
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()), "the run stands on a level first");
    game.show_menu();
    let paint = game.app.menu_paint.take().expect("the map painted once");
    Some((game, paint))
}

#[test]
fn a_started_run_shows_only_arrows_and_names_the_held_one() {
    let Some((mut game, paint)) = started_run_on_its_map() else { return };
    let RunState::Menu(frame) = &mut game.run else { panic!("the menu took the run") };
    assert!(!frame.asked, "a fresh map presses nothing even of a started run");
    let band = Band { left: 0.0, top: 0.0, scale: 1.0 };
    let mut rest: Vec<Sprite> = Vec::new();
    Game::draw_arrows(&mut rest, Some(&paint), &band, frame, &[0], None);
    let arrow = paint.arrows[0].pose.as_ref().expect("the chapter record carries its own red arrow");
    let name = paint.arrows[0].name.as_ref().expect("the chapter record carries the level's own name");
    let word = paint.arrows[0].start.as_ref().expect("the chapter record carries its START invitation");
    let has = |drawn: &[Sprite], piece: &Paint| drawn.iter().any(|sprite| sprite.tex == piece.tex);
    let at = |drawn: &[Sprite], piece: &Paint| -> Option<[f32; 4]> {
        drawn.iter().find(|sprite| sprite.tex == piece.tex).map(|sprite| sprite.dst)
    };
    assert!(has(&rest, arrow), "a standing chapter shows its own red arrow, nothing more");
    assert!(!has(&rest, name), "and NO name — at rest the map is arrows only (asked 2026-12-02)");
    assert!(
        !has(&rest, word),
        "the START word is gone once ANY level has begun — it marks a run that has played nothing (asked 2026-12-02)"
    );
    // The hold: keys have asked the map and stand on this chapter.
    frame.asked = true;
    let mut held: Vec<Sprite> = Vec::new();
    Game::draw_arrows(&mut held, Some(&paint), &band, frame, &[0], None);
    assert!(has(&held, arrow) && has(&held, name), "the held chapter keeps its OWN reds and only now names itself");
    let (still, press) = (at(&rest, arrow).expect("the resting arrow stands at its anchor"), at(&held, arrow));
    assert_eq!(
        press,
        Some([still[0] + menu::PRESS_SHIFT[0] as f32, still[1] + menu::PRESS_SHIFT[1] as f32, still[2], still[3],]),
        "the press is the MOVE down — the same picture, its colours unchanged (asked 2026-12-02)"
    );
    assert_eq!(
        held.iter().filter(|sprite| sprite.tex == arrow.tex).count(),
        1,
        "the arrow is not doubled under the press: one picture, moved"
    );
}
/// THE TITLE IS THE FOREGROUND (asked 2026-12-02: "levels titles
/// in menu should be foreground, not be cover by arrows"): the name
/// a held ask raises is laid AFTER every arrow the map stands, so
/// no other chapter's arrow is painted over it. The order in the
/// list IS the engine's foreground — a later sprite covers an
/// earlier one — so the order is what a picture can be pinned by.
#[test]
fn a_held_chapters_name_stands_over_every_arrow() {
    let Some((mut game, paint)) = started_run_on_its_map() else { return };
    // The word is what stands every chapter (the standing law), and
    // this law is about the whole group — so the map is drawn with
    // it up.
    let RunState::Menu(frame) = &game.run else { panic!("a started run stands on its map") };
    let slugs: Vec<String> = frame.entries.iter().map(|entry| entry.slug.clone()).collect();
    let standing: Vec<usize> = menu::stands(paint.arrows.len(), &slugs, &game.progress, true);
    let RunState::Menu(frame) = &mut game.run else { panic!("a started run stands on its map") };
    let held = 1.min(standing.len() - 1);
    frame.cursor = held;
    frame.asked = true;
    let band = Band { left: 0.0, top: 0.0, scale: 1.0 };
    let mut sprites: Vec<Sprite> = Vec::new();
    Game::draw_arrows(&mut sprites, Some(&paint), &band, frame, &standing, None);
    let laid_at = |piece: &Paint| sprites.iter().position(|sprite| sprite.tex == piece.tex);
    let name = paint.arrows[held].name.as_ref().expect("the chapter record carries the level's own name");
    let named = laid_at(name).expect("the held chapter is named");
    let arrows: Vec<usize> =
        standing.iter().filter_map(|&arrow_index| paint.arrows[arrow_index].pose.as_ref().and_then(laid_at)).collect();
    assert_eq!(arrows.len(), standing.len(), "every chapter stands on its own arrow");
    assert!(
        arrows.iter().all(|place| *place < named),
        "no arrow is laid after the title: the name is the map's foreground"
    );
}
/// The map's arrows as `frame_menu` draws them, the invitation
/// taken from the run's own state and flags.
fn map_arrows(game: &Game, paint: &MenuPaint) -> Vec<Sprite> {
    let RunState::Menu(frame) = &game.run else { panic!("the menu took the map") };
    let slugs: Vec<String> = frame.entries.iter().map(|entry| entry.slug.clone()).collect();
    let standing =
        menu::stands(paint.arrows.len().max(frame.entries.len()), &slugs, &game.progress, game.app.launch.unlock_all);
    let band = Band { left: 0.0, top: 0.0, scale: 1.0 };
    let mut sprites = Vec::new();
    Game::draw_arrows(
        &mut sprites,
        Some(paint),
        &band,
        frame,
        &standing,
        menu::invitation(&slugs, &game.progress, game.app.launch.unlock_all),
    );
    sprites
}
/// THE UNLOCK-ALL WORD SILENCES THE INVITATION (asked 2026-12-02:
/// "on, all levels flag start title shouldn appears"): while the
/// temporary word stands, no chapter carries the START frame —
/// every chapter stands as a plain arrow, for a run told it may
/// play anywhere is asked to start nothing.
#[test]
fn the_unlock_all_word_takes_the_invitation_down() {
    let Some((mut game, paint)) = fresh_map_painted() else { return };
    let word = paint.arrows[0].start.as_ref().expect("the chapter record carries its START invitation");
    let arrow = paint.arrows[0].pose.as_ref().expect("the chapter record carries its own red arrow");
    let has = |drawn: &[Sprite], piece: &Paint| drawn.iter().any(|sprite| sprite.tex == piece.tex);
    // Without the word, the first arrow wears it — the law that
    // stands, so the next paragraph is not an accident.
    let RunState::Menu(frame) = &game.run else { panic!("a bare launch stands on the map") };
    let slugs: Vec<String> = frame.entries.iter().map(|entry| entry.slug.clone()).collect();
    assert_eq!(
        menu::invitation(&slugs, &game.progress, false),
        Some(0),
        "a run that has played nothing is invited to the first"
    );
    let invited = map_arrows(&game, &paint);
    assert!(has(&invited, word), "the invitation rides the first chapter, in its record's own frame");
    // With the word up, nothing to invite: no START frame anywhere,
    // every chapter standing as its own plain arrow.
    game.app.launch.unlock_all = true;
    let opened = map_arrows(&game, &paint);
    let wears_a_word = |sprite: &Sprite| {
        paint.arrows.iter().any(|arrow| arrow.start.as_ref().is_some_and(|piece| piece.tex == sprite.tex))
    };
    assert!(!opened.iter().any(wears_a_word), "no chapter wears the START word under the unlock-all flag");
    assert!(has(&opened, arrow), "and every chapter stands as its own arrow");
}
/// THE MAP STANDS THE RUN'S WAY (asked 2026-12-02: "all arrows
/// should be visible only with that param/option unlock all"),
/// pinned as DRAWN: the arrow pictures the map puts up are exactly
/// the standing chapters — one for a run that has finished nothing
/// (the first chapter, always reachable), and every chapter the
/// records carry while the temporary word stands.
/// A CHOSEN CORNER'S LABEL BLINKS ON A PICTURELESS MAP — the
/// frame law `frame_menu` states ("a chosen one blinks, the only
/// cue a pictureless map can give"), which every other pictureless
/// ask already kept (`arrow_base`, `draw_one_word`) and this one
/// did not (found by the quality pass of docs/roadmap/v0.2.md,
/// "Owed work, carried in on 2026-12-03"). No adapter, no records:
/// the words are labels by hand; the test is that the chosen one
/// answers the blink clock and an unchosen one answers nothing.
#[test]
fn a_chosen_corner_label_blinks_on_a_pictureless_map() {
    let words = (0..menu::CORNERS.len())
        .map(|index| WordPaint { plain: None, emphasis: None, label: art(10 + index as u32, 6, [0, 0]) })
        .collect();
    let paint = map_paint(words, empty_screen());
    let band = Band { left: 0.0, top: 0.0, scale: 1.0 };
    let drawn = |cursor: usize, held: f32| -> Vec<Sprite> {
        let frame = MenuFrame {
            entries: Vec::new(),
            cursor,
            corners: true,
            held,
            pointer: None,
            held_ask: None,
            asked: true,
            screen: None,
            screen_was: None,
        };
        let mut sprites = Vec::new();
        Game::draw_words(&mut sprites, Some(&paint), &band, &frame);
        sprites
    };
    let chose = |sprites: &[Sprite]| sprites.iter().any(|sprite| sprite.dst[2] == 10.0 && sprite.dst[3] == 6.0);
    assert!(chose(&drawn(0, 0.2)), "a chosen corner's label stands on the clock's lit half");
    assert!(!chose(&drawn(0, 0.7)), "and gives way on the other half — that is the blink");
    assert!(
        chose(&drawn(1, 0.2)) && chose(&drawn(1, 0.7)),
        "an unchosen corner's label stands unmoved through both halves"
    );
}

#[test]
fn the_map_draws_only_the_arrows_that_stand() {
    let Some((mut game, paint)) = fresh_map_painted() else { return };
    let drawn = |sprites: &[Sprite], arrow_index: usize| {
        let arrow = &paint.arrows[arrow_index];
        [arrow.pose.as_ref(), arrow.start.as_ref()]
            .into_iter()
            .flatten()
            .any(|piece| sprites.iter().any(|sprite| sprite.tex == piece.tex))
    };
    let closed = map_arrows(&game, &paint);
    assert!(drawn(&closed, 0), "the first chapter stands, whatever the run has done");
    let others = (1..paint.arrows.len()).filter(|&arrow_index| drawn(&closed, arrow_index)).count();
    assert_eq!(others, 0, "a run that has finished nothing stands no other arrow");
    // A finished chapter stands the arrow AFTER it — and no further
    // than the run has won its way. (This expected 0 further while only
    // ZARIA.01 was registered; `6fcd232` listed the second zaria, so
    // from 2026-12-03 the won prefix stands its arrow too — the
    // same shape `menu::entries::the_map_stands_the_
    // reached_chapters_and_the_word_stands_all` pins.) RAN.01's entry
    // of 2026-12-07 is what shows the prefix's far edge: a chapter the
    // game LISTS and the run has not won its way to stands no arrow,
    // and the third arrow stands on the second win, which is exactly
    // what the chain reaches.
    let listed = match &game.run {
        RunState::Menu(frame) => frame.entries.len(),
        _ => panic!("asking the map keeps the map"),
    };
    assert!(listed >= 3, "the game lists a third chapter now; this case is where the prefix stops");
    game.progress.win("zaria-01", Some(3), Some(0));
    let won_a_run = map_arrows(&game, &paint);
    assert!(drawn(&won_a_run, 1), "one finished chapter stands the arrow after it");
    assert!(
        !drawn(&won_a_run, 2),
        "and a listed chapter the run has not reached stands none — the way is a prefix, not the list"
    );
    let standing = (0..paint.arrows.len()).filter(|&arrow_index| drawn(&won_a_run, arrow_index)).count();
    assert_eq!(standing, 2, "no arrow for a chapter beyond the reached prefix, listed or not");
    game.progress.win("zaria-02", Some(3), Some(0));
    let won_two_runs = map_arrows(&game, &paint);
    assert!(drawn(&won_two_runs, 2), "the second win stands the third chapter's arrow — the chapter the chain reaches");
    // The word is what shows the whole map.
    game.app.launch.unlock_all = true;
    let opened = map_arrows(&game, &paint);
    assert_eq!(
        (0..paint.arrows.len()).filter(|&arrow_index| drawn(&opened, arrow_index)).count(),
        paint.arrows.len(),
        "the unlock-all word stands every chapter the map carries"
    );
}
