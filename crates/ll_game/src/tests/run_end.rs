//! The end of a run: a departure started inside the last step is not
//! cut short, a level-change word ends the run without one, and the
//! last deflation hands the window to the main menu.

use super::*;

/// The P3 review's boundary, pinned: a `--steps` run whose last
/// step is exactly the tick the level's ending starts on must NOT
/// let go of the window mid-departure. The code this guards
/// against is a stale mirror: `done()` asks `ending_level()`, and
/// what it must read is where the lion stands NOW — the code
/// before the state machine re-probed the lion live at that read.
/// `frame` re-syncs right after `physics_tick` for exactly this;
/// here the pair (departing lion, `LevelEnd`) and `done()`'s
/// answer are asked directly. No window, no device, no level.
#[test]
fn a_departure_started_inside_the_last_step_is_not_cut_short() {
    let mut game = Game::empty(Args::parse_from(["ll-game", "--steps", "120", "--mute"]));
    let mut lion = Lion::new(0.0, 0.0, Tunables::default());
    assert!(lion.start_departure(40), "the level's end starts");
    game.world.lion = Some(lion);
    // The state mid-frame: the departure began INSIDE the physics
    // loop this frame, so the run has only the frame-top mirror.
    game.run = RunState::Playing;
    game.sync_run_state();
    assert!(
        matches!(game.run, RunState::LevelEnd { asked: false, film: None }),
        "the mirror follows the lion, not the frame boundary"
    );
    game.phys_steps = 120; // the run's boundary tick has passed
    assert!(!game.done(), "the level's own ending outranks the step count");
}

/// The other level end, read off the records: the death's last row
/// writes `GEN AC_XCHG_LEVEL` — the level's own word that it is
/// done (the ZARIA.02 census, docs/roadmap, 2026-12-03). The
/// world carries that word, and the mirror answers it as it
/// answers a departure — with NO lion departing, which is exactly
/// what the old gate stood on. A measured run then lets go of its
/// end the same measured way.
#[test]
fn a_level_change_word_ends_the_run_without_a_departure() {
    let mut game = Game::empty(Args::parse_from(["ll-game", "--steps", "120", "--mute"]));
    game.world.level_change_asked = true;
    game.run = RunState::Playing;
    game.sync_run_state();
    assert!(
        matches!(game.run, RunState::LevelEnd { asked: false, film: None }),
        "the mirror follows the level's word, not the lion"
    );
    game.phys_steps = 120;
    assert!(!game.done(), "the level's own ending outranks the step count");
    game.walk_level_end();
    assert!(matches!(game.run, RunState::Ended), "a measured run lets go of its end the same measured way");
}

/// The chain edge of a death-out (P5, the v0.2 acceptance): the
/// LAST deflation the interface counts ends on the MAIN MENU —
/// the mirror, not a bypass. And the other law, kept on purpose:
/// a measured run frames nothing and just stops the count, so
/// every pinned scenario stays the picture it was.
#[test]
fn the_last_deflation_hands_the_window_to_the_main_menu() {
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return; // no adapter: offscreen tests skip, as in `belt_bundle`
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut game = Game::empty(Args::parse_from(["ll-game", "--mute"]));
    game.app.renderer = Some(renderer);
    assert!(game.start_level(&zaria_01()), "the level stands");
    // The last life is spent and its cut has run its length: the
    // mirror's `Deflating → !deflating` edge with the count at zero.
    game.world.lives = 0;
    game.run = RunState::Deflating;
    game.sync_run_state();
    assert!(matches!(game.run, RunState::Menu(_)), "losing ALL lives brings up the MAIN MENU");
    // And the measured half of the law: a run with a step target
    // frames no menu — the count simply stops and the run goes on.
    let Ok(renderer) = pollster::block_on(Renderer::new()) else {
        return;
    };
    let mut measured = Game::empty(Args::parse_from(["ll-game", "--mute", "--steps", "10"]));
    measured.app.renderer = Some(renderer);
    assert!(measured.start_level(&zaria_01()));
    measured.world.lives = 0;
    measured.run = RunState::Deflating;
    measured.sync_run_state();
    assert!(matches!(measured.run, RunState::Playing), "a measured run keeps its old honest half");
}
