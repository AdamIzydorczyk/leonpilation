//! What a point asks: exactly the rectangle that stands, the
//! options row by what the drawer stands, the start word's hover
//! and its arrow press, the invitation word taken down, and the
//! chosen corner label blinking on a pictureless map.

use super::*;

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
