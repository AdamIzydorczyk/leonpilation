//! What a standing screen does to the run: it stops the fixed
//! step until the records' word lets go, its tak hands the run to
//! the map and takes the speakers down, a walk stands on a word
//! and the confirm answers it, a kept scepter is asked about, a
//! nie goes to the map, and a click answers exactly the word the
//! pointer stands on.

use super::*;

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
