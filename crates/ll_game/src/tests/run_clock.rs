//! The two clocks and the run's bound: a key press is one physics
//! tick, only a step count bounds the measurement run, the batch
//! moves the clock and not the world, and only the game starting
//! itself opens with the frame (§The rules in
//! docs/testing-and-harness.md).

use super::*;

#[test]
fn a_key_press_is_one_physics_tick_not_a_state() {
    // X is a press: one tick sees it and it is gone again. Latched, one
    // press would work every stone the lion walks up to, and the
    // level's three stations are meant to cost three presses.
    let (mut jump, mut equip, mut use_key, mut throw_key) = (false, false, false, false);
    assert_eq!((false, false, false, false), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
    jump = true;
    use_key = true;
    throw_key = true;
    assert_eq!((true, false, true, true), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
    assert_eq!((false, false, false, false), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
    assert_eq!((false, false, false, false), take_presses(&mut jump, &mut equip, &mut use_key, &mut throw_key));
}

/// P4's data path, pinned at the shipped bundle: the level RECORDS
/// its own run law, at exactly the numbers the engine used to
/// answer from its constants — so cooking and reading change
/// nothing, which is what the golden anchors then prove again
/// byte for byte. And the two numbers that become geometry:
/// the catch row and the climb band, read the way the load and
/// the climb read them.
#[test]
fn the_shipped_level_records_its_run_law_at_the_shipped_numbers() {
    let manifest = zaria();
    assert_eq!(manifest.gameplay, ll_format::manifest::Gameplay::default());
    assert_eq!(
        manifest.gameplay.water_speed,
        mechanics::COLUMN_SPEED_PX_PER_S,
        "the recorded water default IS the engine's shipped pattern"
    );
    assert_eq!(manifest.level.death_line, 1200, "700-tall world + the level's 500 below");
    let band = manifest.gameplay.climb_pace_min..=manifest.gameplay.climb_pace_max;
    assert!(band.contains(&31.0) && band.contains(&58.8), "the level's ladder and rope climbs are still climbs");
}

/// The frame belongs to the game starting itself and to nothing
/// else: every aimed or bounded launch keeps the chain it has
/// always had — including `--frames`, the wall-clock bound, a
/// measurement like `--steps` whose counter only advances on the
/// world path.
#[test]
fn only_the_game_starting_itself_opens_with_the_frame() {
    let framed = |extra: &[&str]| {
        opens_with_the_frame(&Args::parse_from(std::iter::once("ll-game").chain(extra.iter().copied())))
    };
    assert!(framed(&[]), "a bare launch is the game starting itself");
    for aimed in [
        ["--level", "zaria-01"].as_slice(),
        &["--assets", "somewhere"],
        &["--shot", "1,1"],
        &["--script", "i1"],
        &["--steps", "1"],
        &["--frames", "1"],
    ] {
        assert!(!framed(aimed), "{aimed:?} names its own chain");
    }
}

/// Which runs the measurement clock drives: those whose END is a
/// counted step — `--steps`, or a `--script`, which ends on its own
/// count. `--frames` never is: that bound is the window's, and a run
/// that counts presented frames keeps the wall clock it presents
/// them at.
#[test]
fn only_a_step_count_bounds_the_run_the_measurement_clock_drives() {
    let bounded = |extra: &[&str]| {
        let args = Args::parse_from(std::iter::once("ll-game").chain(extra.iter().copied()));
        let mut game = Game::empty(args);
        // What `init` does with a `--script` before the first frame
        // (`flow::init`): the run is bounded by the PARSED scenario,
        // not by the letters on the command line.
        game.script = game
            .app
            .args
            .script
            .as_deref()
            .map(crate::inputs::Script::parse)
            .transpose()
            .expect("the test's script parses");
        game.ends_on_a_step_count()
    };
    assert!(bounded(&["--steps", "120"]), "a step target bounds the run");
    assert!(bounded(&["--script", "i1"]), "a scripted scenario ends on its own count plus the settle");
    for unbounded in
        [["--frames", "120"].as_slice(), &["--frames", "120", "--script", "i1"], &["--level", "zaria-01"], &[]]
    {
        assert!(!bounded(unbounded), "{unbounded:?} is bounded by the window or not at all");
    }
}

/// And the batch itself moves the clock, not the world: the same
/// level, walked 240 steps at the played run's catch-up bound and
/// at the measurement batch, ends on the same step with the lion at
/// the same place — the same proof the golden anchors make at the
/// process boundary, held in-unit where a broken batch shows up as
/// a red instead of a re-record. (Asked 2026-12-05, when the
/// windowed suite turned out to be ninety per cent simulated
/// seconds; `docs/testing-and-harness.md §The rules` states the
/// law.)
#[test]
fn the_measurement_batch_moves_the_clock_and_not_the_world() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::env::set_current_dir(&root).expect("run from the workspace root");
    let mut ended: Vec<(u64, f32, f32, f32)> = Vec::new();
    for batch in [MAX_STEPS_PER_FRAME, MEASUREMENT_STEPS_PER_FRAME, 1] {
        let Ok(renderer) = pollster::block_on(Renderer::new()) else {
            return; // no adapter: offscreen tests skip, as in `belt_bundle`
        };
        let mut game = Game::empty(Args::parse_from(["ll-game", "--mute", "--steps", "240"]));
        game.app.renderer = Some(renderer);
        assert!(game.start_level(&zaria_01()), "the level stands");
        game.run = RunState::Playing;
        while game.phys_steps < 240 {
            game.physics_tick(batch as f32 * PHYS_DT, 240, batch);
        }
        let lion = game.world.lion.as_ref().expect("the level stands a lion");
        ended.push((game.phys_steps, lion.centre, lion.foot_line, lion.speed_down));
    }
    assert_eq!(ended[0], ended[1], "8 ticks a frame or 20: the same 240 steps, the same place to end them");
    assert_eq!(ended[0], ended[2], "and one tick a frame, the worst hitch, answers the same");
}
