//! The map the game stands after a start: painted once and kept
//! in the records' order, drawn only with the arrows that stand,
//! the held chapter's name over its arrow, and the started run's
//! map showing just arrows.

use super::*;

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
