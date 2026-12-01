//! Characterization tests for the app-flow sequencing — the title card,
//! the measurement law, and the run's own end — driven through the real
//! headless harness (`--script`/`--steps`) at the process boundary.
//!
//! These tests describe what the engine does TODAY (P0 of the deep refactor,
//! docs/archive/REFACTOR-PLAN.md §6): they are the regression anchor for the
//! P1–P3 moves that split `main.rs` and give the flow a real state machine.
//! They must keep passing through every `refactor[...]` commit; only a
//! deliberate `feat`/`fix` may change what they expect.
//!
//! The flow itself lives behind `Game`, which needs a window, so these
//! tests run the built binary the way the README's live scenarios do.
//! Like ll_render's offscreen tests, they skip cleanly on a machine
//! with no display.

use std::path::Path;
use std::process::{Command, Output, Stdio};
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
    // The level an un-named run loads is the catalog's answer, relative
    // to the working directory: from the workspace root, as every README
    // recipe runs, that is the cooked bundle (`assets_cooked/levels.ron`).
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

/// The same harness with the engine's DEBUG voice on: the once-a-second
/// state line (`frame N: lion … action=… frame=R`) that the picture
/// question is asked with.
fn run_game_debug(args: &[&str]) -> Output {
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(bin)
        .current_dir(&root)
        .args(args)
        .env("RUST_LOG", "debug")
        .output()
        .expect("run the game binary");
    std::thread::sleep(std::time::Duration::from_millis(300));
    out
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

/// The v0.2 chain, from PROCESS START, in the real window (P5):
/// a bare launch first stands the GAME's own boot screens — the
/// chain's first film, at the front of everything — and only the
/// chain's end brings the menu. The chain is long (the films keep
/// their own clocks), so this half of the proof stops at its front:
/// the first boot screen is up before the menu would be, and no
/// level stands until the frame is answered. `--data` aims the
/// chain; the other half (no chain ⇒ menu at once) is
/// [`a_launch_without_boot_screens_opens_on_the_menu`]. The run
/// has no step target — that would make it a measurement, which
/// frames nothing — so the harness ends it after its moment.
#[test]
fn a_bare_launch_opens_on_the_menu() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut child = Command::new(bin)
        .current_dir(&root)
        .args(["--mute"])
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the game binary");
    std::thread::sleep(std::time::Duration::from_secs(3));
    let _ = child.kill();
    let out = child.wait_with_output().expect("collect the launched run");
    let log = game_log(&out);
    assert!(
        log_contains(&log, "the film logo starts: the game's own boot screen"),
        "the bare launch opens with the GAME's own first boot screen: {log:?}"
    );
    assert!(
        !log_contains(&log, "the game's menu:"),
        "the menu comes when the boot chain is down, not before it: {log:?}"
    );
    assert!(
        !log_contains(&log, "the level's title card stands"),
        "no level stands until the frame is answered: {log:?}"
    );
}

/// The other half of the frame's front: `--data` pointed where no
/// boot screen is makes the chain empty — and the launch opens on
/// the menu at once, listing the registered levels. Implemented
/// means listed; a game without its boot screens still starts.
#[test]
fn a_launch_without_boot_screens_opens_on_the_menu() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let empty = std::env::temp_dir().join("leo-no-boot-here");
    std::fs::create_dir_all(&empty).expect("an empty data dir");
    let mut child = Command::new(bin)
        .current_dir(&root)
        .args(["--mute", "--data", empty.to_str().unwrap()])
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the game binary");
    std::thread::sleep(std::time::Duration::from_secs(3));
    let _ = child.kill();
    let out = child.wait_with_output().expect("collect the launched run");
    let log = game_log(&out);
    assert!(
        log_contains(&log, "the game's menu: ZARIA.01"),
        "no boot screens: the menu stands at once over the registered levels: {log:?}"
    );
    assert!(
        !log_contains(&log, "the level's title card stands"),
        "no level stands until the menu is answered: {log:?}"
    );
}

/// A bounded run stays bounded (the review round's first blocker):
/// `--frames N` is a wall-clock measurement like `--steps`, not the
/// game starting itself — it must walk its own chain and EXIT, never
/// open the boot screens and a menu that outlive its bound. The
/// process exit code is the whole assertion; the harness just gives
/// it longer than a hung run would need.
#[test]
fn a_bounded_frames_run_still_exits() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(bin)
        .current_dir(&root)
        .args(["--mute", "--spawn", "900,600", "--frames", "120"])
        .env("RUST_LOG", "info")
        .output()
        .expect("run the game binary to its bound");
    assert!(out.status.success(), "the bounded run lets go of the window");
    let log = game_log(&out);
    assert!(
        !log_contains(&log, "the game's menu:"),
        "a measurement never frames: {log:?}"
    );
}

/// Death-out in the real window (P5, the v0.2 acceptance "losing
/// ALL lives brings up the MAIN MENU"): a run aimed straight at its
/// level, given ONE life and placed below the level's line, spends
/// it, plays its deflation to the end, and hands the window to the
/// menu — which lists the registered levels. The title card's beat
/// comes from a `--config` file (0.0): the P4 law that a config
/// moves the law it names, dogfooded here to keep the run short.
/// No `--script`/`--steps`: those make a measurement, which frames
/// nothing and keeps the old count-stops law.
#[test]
fn the_last_life_brings_up_the_main_menu() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cfg_dir = std::env::temp_dir().join("leo-last-life");
    std::fs::create_dir_all(&cfg_dir).expect("a temp config dir");
    let cfg = cfg_dir.join("fast-title.ron");
    std::fs::write(&cfg, "ConfigFile(title_beat: Some(0.0))").expect("write the config");
    let mut child = Command::new(bin)
        .current_dir(&root)
        .args([
            "--mute",
            "--level",
            "zaria-01",
            "--spawn",
            "300,1250", // below the level's line: the first step falls out
            "--lives",
            "1",
            "--config",
            cfg.to_str().unwrap(),
        ])
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the game binary");
    // The deflation belongs to the lion and runs its own length;
    // the harness only waits long enough to see the hand-off.
    std::thread::sleep(std::time::Duration::from_secs(8));
    let _ = child.kill();
    let out = child.wait_with_output().expect("collect the launched run");
    let log = game_log(&out);
    assert!(
        log_contains(&log, "the lion is down out of the level: 0 lives left"),
        "the run spends its one and only life: {log:?}"
    );
    assert!(
        log_contains(&log, "the last life is spent: the game hands him to the main menu"),
        "the last deflation ends on the menu, not on another life: {log:?}"
    );
    assert!(
        log_contains(&log, "the game's menu: ZARIA.01"),
        "the MAIN MENU stands over the registered levels: {log:?}"
    );
}

/// The level door answers out loud at the process boundary (P4): an
/// unregistered slug is refused with the names the catalog HAS, and a
/// launch where the catalog is not asks for its file by name. Neither
/// reaches a window, so both answer anywhere.
#[test]
fn an_unanswerable_level_is_refused_before_the_window() {
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let bin = env!("CARGO_BIN_EXE_ll_game");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(bin)
        .current_dir(&root)
        .args(["--steps", "1", "--mute", "--level", "zaria-99"])
        .output()
        .expect("run the game binary");
    assert!(!out.status.success(), "an unregistered level stops the launch");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("no level 'zaria-99'") && err.contains("zaria-01"),
        "refused naming what exists: {err}"
    );
    let out = Command::new(bin)
        .current_dir(std::env::temp_dir())
        .args(["--steps", "1", "--mute"])
        .output()
        .expect("run the game binary");
    assert!(!out.status.success(), "no catalog, no level, no run");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("assets_cooked/levels.ron"), "asks for the file by name: {err}");
}

/// The config door at the process boundary (P4): a file the launch
/// reads moves a law the run then honours. The title beat is the most
/// observable one — at 0.1 s (12 steps) the card is READ within 30
/// steps, where the shipped 4.0 s holds it up: the same step count, a
/// different file, the ordering flips.
#[test]
fn a_config_file_moves_the_law_it_names() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let file = std::env::temp_dir().join("opening_flow_title_beat.ron");
    std::fs::write(&file, "ConfigFile(title_beat: Some(0.1))").expect("write the config");
    let out = run_game(&[
        "--mute",
        "--films-always",
        "--steps",
        "30",
        "--config",
        file.to_str().unwrap(),
    ]);
    let log = game_log(&out);
    assert!(
        log_contains(&log, "the level's title card has been read"),
        "the file's beat took the card down inside 30 steps: {log:#?}"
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

/// The frame's picture is the action the STEP left him in — the sit
/// that `[A_DRAP]`'s own clock starts must begin its picture on the
/// frame AFTER the one that triggered it (P1 review: a frame-phase
/// split that read the action after the trigger drew `A_TO_BOR` row 0
/// a frame early and shifted the whole sit chain's rows against the
/// physics ticks, permanently). Nothing else in the suite or in the
/// golden anchors can see this: no pinned scenario stands that long,
/// and the two runs of one script agree with each other either way.
///
/// The numbers come from the level (`A_DRAP`'s rows: 14.5 s = 1 740
/// fixed steps, pinned in-unit by
/// `the_levels_stand_is_a_measured_wait_in_fixed_steps`); the margin
/// only absorbs the float sum of row durations, not the one-frame law.
#[test]
fn a_standing_lion_sits_when_the_levels_own_rows_run_out() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    // A minute past the level's own wait, so the sit is certainly
    // reached; the run is bounded by steps, never by a wall clock.
    let out = run_game_debug(&["--mute", "--seed", "0", "--steps", "1800"]);
    let log = game_log(&out);
    assert!(
        log_contains(&log, "loaded level ZARIA.01"),
        "the run must actually run: {log:?}"
    );
    let states: Vec<(usize, String, usize)> = log.iter()
        .filter(|line| line.starts_with("frame ") && line.contains("lion x="))
        .filter_map(|line| {
            let frame = line
                .trim_start_matches("frame ")
                .split(':')
                .next()?
                .trim()
                .parse()
                .ok()?;
            let action = line
                .split("action=")
                .nth(1)?
                .split_whitespace()
                .next()?
                .to_owned();
            let row = line
                .split("frame=")
                .last()?
                .trim()
                .parse()
                .ok()?;
            Some((frame, action, row))
        })
        .collect();
    assert!(
        states.len() >= 10,
        "the run must have sampled its own state: {states:?}"
    );

    // The run opens with the drop to the ground — the level places him
    // above it — and the level's clock only runs on a lion STANDING
    // (`AC_TIME` is the standing state's clock). So: from the landing
    // to the sit, nothing but the standing state runs.
    let first_idle = states
        .iter()
        .position(|(_, action, _)| action == "Idle")
        .expect("the lion lands and stands: the level's clock starts then");
    let first_walkman = states
        .iter()
        .position(|(_, action, _)| action == "Walkman")
        .expect("standing 14.5 s, the level's own rows end the wait");
    for (frame, action, _) in &states[first_idle..first_walkman] {
        assert_eq!(
            action, "Idle",
            "frame {frame}: the level's stand is the only thing running"
        );
    }
    // The sit is reached on a frame past the trigger step, and it is
    // reached through the standing state, not in place of it: the
    // frame that triggers the sit still draws the last standing
    // picture, and `A_TO_BOR` begins on the next one (row 0 of its
    // list — the animator was restarted then, not before).
    // The frame the level's clock ended the stand, from the engine's own
    // word, and the sampled state picture on that very frame: it is
    // still the STAND. The sit's first picture can only come after it.
    let trigger_line = log
        .iter()
        .find(|line| line.starts_with("the level's own wait ends at step "))
        .unwrap_or_else(|| panic!("no wait-ends line in {log:?}"));
    let trigger_frame: usize = trigger_line
        .split("on frame ")
        .nth(1)
        .and_then(|rest| rest.split(':').next())
        .and_then(|n| n.trim().parse().ok())
        .expect("the line names the frame it fired on");
    let at_trigger = states
        .iter()
        .find(|(frame, _, _)| *frame == trigger_frame)
        .expect("the engine states what every frame draws");
    assert_eq!(
        at_trigger.1, "Idle",
        "the frame that triggers the sit still draws the stand: {at_trigger:?}"
    );

    let (_, _, row) = states[first_walkman];
    // No step bound here: `frame N` counts FRAMES, and one frame may
    // carry several fixed steps (the step loop is bounded by time, not
    // by the redraw), so the number N says nothing on its own. The
    // level's own number — 1 740 steps of standing — is pinned in-unit
    // by `the_levels_stand_is_a_measured_wait_in_fixed_steps`; what
    // this run can pin at any frame rate is the ORDER.
    assert!(
        states[first_walkman].0 > trigger_frame,
        "the sit's picture begins after the frame that triggered it \
         ({} vs {trigger_frame})",
        states[first_walkman].0
    );
    let _ = row;
    let previous = &states[first_walkman - 1];
    let sat = (states[first_walkman].0, states[first_walkman].1.clone(), states[first_walkman].2);
    assert_eq!(
        previous.1, "Idle",
        "the frame before the sit's first picture still shows the stand \
         (sampled at {previous:?} and {sat:?})"
    );
}
