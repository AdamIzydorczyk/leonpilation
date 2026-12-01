//! Characterization tests for the app-flow sequencing — the title card,
//! the measurement law, and the run's own end — driven through the real
//! headless harness (`--script`/`--steps`) at the process boundary.
//!
//! These tests describe what the engine does TODAY (P0 of the deep
//! refactor, REFACTOR-PLAN §6): they are the regression anchor for the
//! P1–P3 moves that split `main.rs` and give the flow a real state
//! machine. They must keep passing through every `refactor[...]`
//! commit; only a deliberate `feat`/`fix` may change what they expect.
//!
//! The flow itself lives behind `Game`, which needs a window, so these
//! tests run the built binary the way the README's live scenarios do.
//! Like ll_render's offscreen tests, they skip cleanly on a machine
//! with no display.

use std::path::Path;
use std::process::{Command, Output};
use std::sync::Mutex;

/// The windowed harness holds a GPU device and an X connection; several
/// of these runs at once make each other flaky, so this test binary
/// drives the game one at a time (like every README recipe does).
static GAME_RUN: Mutex<()> = Mutex::new(());

/// The windowed harness (`--steps`, and any `--script` that ends by
/// itself) needs a display server; without one there is nothing to
/// characterize, exactly as ll_render skips without an adapter.
fn has_display() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some()
}

/// Run the game headless-style with `RUST_LOG=info` and return its
/// output. The scenario must terminate on its own (a step target),
/// never on a wall clock, so the log and the picture are the same in
/// every run.
fn run_game(args: &[&str]) -> Output {
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    // The default `--assets` is relative: the binary resolves the cooked
    // bundle from the workspace root, as every README recipe does.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(bin)
        .current_dir(&root)
        .args(args)
        .env("RUST_LOG", "info")
        .output()
        .expect("run the game binary");
    // The window and GPU device tear down asynchronously behind the
    // process exit; let them go before the next run asks for them.
    std::thread::sleep(std::time::Duration::from_millis(300));
    out
}

/// The engine's own log lines, timestamps and logger prefixes off —
/// what a scenario says, not when the wall clock saw it say it.
fn game_log(out: &Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stderr)
        .lines()
        .filter(|line| line.contains("ll_game"))
        .map(|line| match line.find("] ") {
            Some(cut) => line[cut + 2..].to_owned(),
            None => line.to_owned(),
        })
        .collect()
}

fn log_contains(log: &[String], needle: &str) -> bool {
    log.iter().any(|line| line.contains(needle))
}

fn line_index(log: &[String], needle: &str) -> Option<usize> {
    log.iter().position(|line| line.contains(needle))
}

/// The measurement law (main.rs `plays_films`): a `--script`/`--steps`
/// run is a measurement of the level — no title card stands, no film
/// frames it. The README's whole scenario catalog relies on the pinned
/// pictures NOT moving; this is that promise as a test.
#[test]
fn a_measured_run_never_frames() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let out = run_game(&["--mute", "--steps", "100", "--script", "i1"]);
    assert!(out.status.success(), "the measured run must exit clean");
    let log = game_log(&out);
    assert!(
        log_contains(&log, "loaded level ZARIA.01"),
        "the level must still load: {log:?}"
    );
    assert!(
        !log_contains(&log, "title card")
            && !log_contains(&log, "the film ")
            && !log_contains(&log, "film in the bundle"),
        "a measurement run never frames itself: {log:?}"
    );
}

/// A launch of the game itself (the hidden `--films-always` gives the
/// same chain to a measured run: it frames, then measures) raises the
/// level's title card FIRST, holds it its whole beat without any key
/// touching it, and only then hands the window to the level.
#[test]
fn a_framed_launch_holds_the_title_before_the_level() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let out = run_game(&[
        "--mute", "--films-always", "--steps", "100", "--script", "i1",
    ]);
    assert!(out.status.success(), "the framed run must exit clean");
    let log = game_log(&out);
    let stands = line_index(&log, "the level's title card stands:")
        .expect("the framing launch raises the title card");
    let down = line_index(&log, "the level's title card has been read")
        .expect("the beat runs the card down on its own (nothing pressed)");
    assert!(
        stands < down,
        "the card stands before it comes down: {log:?}"
    );
    assert!(
        !log_contains(&log, "skipped"),
        "no key was pressed, so the card was never skipped: {log:?}"
    );
}

/// "A film borrows the window, not the world" (the law `finish_film`
/// and the title/film early-returns in `frame` keep): framing
/// the game must not move the measured state. The same scenario —
/// framed and unframed, same seed, same step target — must run the
/// same world: every step-counted line (the animals' positions and
/// blows are all frame-counted) comes out identical once the framing
/// lines are off. Pictures are NOT compared: a windowed end-shot rides
/// the wall-clock frame clock too (the plane drift animates on frames,
/// not steps), which is exactly why scripts/golden.sh hashes only the
/// windowless rest shot.
#[test]
fn framing_never_moves_the_measured_world() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let plain = game_log(&run_game(&[
        "--mute",
        "--seed",
        "0",
        "--spawn",
        "320,560",
        "--steps",
        "1200",
        "--script",
        "i4,a1.5,u2.0",
    ]));
    assert!(
        log_contains(&plain, "gadget katapult triggered"),
        "the scenario must actually run the opening: {plain:?}"
    );
    let framed = game_log(&run_game(&[
        "--mute",
        "--seed",
        "0",
        "--films-always",
        "--spawn",
        "320,560",
        "--steps",
        "1200",
        "--script",
        "i4,a1.5,u2.0",
    ]));
    assert!(
        log_contains(&framed, "the level's title card has been read"),
        "the framed run did frame: {framed:?}"
    );
    let world: Vec<String> = framed
        .clone()
        .into_iter()
        .filter(|line| !line.contains("title card"))
        .collect();
    assert_eq!(
        plain, world,
        "the title card borrows the window, not the world — the same \
         step target ends on the same state"
    );
    // And the world WAITS for the card: `frame` early-returns while a
    // title stands, so no physics line can precede the card coming
    // down (the simulation never runs a tick behind the still).
    let down = line_index(&framed, "the level's title card has been read")
        .expect("the card came down");
    let first_world =
        line_index(&framed, "gadget katapult triggered").expect("the opening ran");
    assert!(
        down < first_world,
        "the world waits for the card: {framed:?}"
    );
}

/// The fixed-step law the README sells (`--script` keys read per step,
/// "the picture at step N is the same picture in every run"): two runs
/// of one scenario say the same thing in the same order. This is the
/// P0 golden anchor in its cheapest form — P1–P3 must never break it.
#[test]
fn the_same_script_runs_to_the_same_log() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let scenario = [
        "--mute", "--seed", "0", "--steps", "600", "--script", "i0.5,w1.0",
    ];
    let first = game_log(&run_game(&scenario));
    let second = game_log(&run_game(&scenario));
    assert!(
        log_contains(&first, "loaded level ZARIA.01"),
        "the scenario must actually run: {first:?}"
    );
    assert_eq!(
        first, second,
        "one scenario, two runs, one log — the fixed step is the engine's promise"
    );
}
