//! Characterization tests for the app-flow sequencing — the title card,
//! the measurement law, and the run's own end — driven through the real
//! headless harness (`--script`/`--steps`) at the process boundary.
//!
//! These tests describe what the engine does TODAY: they are the regression
//! anchor for the moves that split `main.rs` and gave the flow its real
//! state machine. The plan those moves came from is kept, phase names and
//! all, at docs/archive/REFACTOR-PLAN.md.
//! They must keep passing through every `refactor[...]` commit; only a
//! deliberate `feat`/`fix` may change what they expect.
//!
//! The flow itself lives behind `Game`, which needs a window, so these
//! tests run the built binary the way the README's live scenarios do.
//! Like ll_render's offscreen tests, they skip cleanly on a machine
//! with no display.

mod common;

use common::{GAME_RUN, has_display, repo_root, run_game, run_game_debug, run_until_stopped};
use std::process::{Command, Output};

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

/// The measurement law (the library root's `plays_films`): a `--script`/`--steps`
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
    assert!(log_contains(&log, "loaded level ZARIA.01"), "the level must still load: {log:?}");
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
    let out = run_game(&["--mute", "--films-always", "--steps", "100", "--script", "i1"]);
    assert!(out.status.success(), "the framed run must exit clean");
    let log = game_log(&out);
    let stands = line_index(&log, "the level's title card stands:").expect("the framing launch raises the title card");
    let down = line_index(&log, "the level's title card has been read")
        .expect("the beat runs the card down on its own (nothing pressed)");
    assert!(stands < down, "the card stands before it comes down: {log:?}");
    assert!(!log_contains(&log, "skipped"), "no key was pressed, so the card was never skipped: {log:?}");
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
    // The step target is half what this test used to run: the opening is
    // reached inside the first 300 steps, so 600 keeps the whole script
    // in the comparison with a margin, and a windowed scenario costs its
    // simulated seconds — PHYS_DT is 1/120 and `frame` feeds the fixed
    // step from the wall clock, so 1 200 of them were 10 s of a test
    // binary. What this pins is that the SAME target ends on the SAME
    // state with and without a card; the target's length buys nothing
    // else. (§Windowed test conventions, docs/testing-and-harness.md.)
    let plain = game_log(&run_game(&[
        "--mute",
        "--seed",
        "0",
        "--spawn",
        "320,560",
        "--steps",
        "600",
        "--script",
        "i4,a1.5,u2.0",
    ]));
    assert!(log_contains(&plain, "gadget katapult triggered"), "the scenario must actually run the opening: {plain:?}");
    let framed = game_log(&run_game(&[
        "--mute",
        "--seed",
        "0",
        "--films-always",
        "--spawn",
        "320,560",
        "--steps",
        "600",
        "--script",
        "i4,a1.5,u2.0",
    ]));
    assert!(log_contains(&framed, "the level's title card has been read"), "the framed run did frame: {framed:?}");
    let world: Vec<String> = framed.clone().into_iter().filter(|line| !line.contains("title card")).collect();
    assert_eq!(
        plain, world,
        "the title card borrows the window, not the world — the same \
         step target ends on the same state"
    );
    // And the world WAITS for the card: `frame` early-returns while a
    // title stands, so no physics line can precede the card coming
    // down (the simulation never runs a tick behind the still).
    let down = line_index(&framed, "the level's title card has been read").expect("the card came down");
    let first_world = line_index(&framed, "gadget katapult triggered").expect("the opening ran");
    assert!(down < first_world, "the world waits for the card: {framed:?}");
}

/// A listed chapter opens on its OWN card — and the test stands on the
/// LAST entry the shipped catalog carries, whatever that is today, the
/// same rule `flow::tests::a_finished_level_with_no_next_returns_to_the_menu`
/// states: ZARIA.02 from its acceptance (2026-12-03), RAN.01 since its
/// own (2026-12-07), and the next chapter the day it is listed. Every
/// listed card is read first: the cooked files must be different bytes
/// (without that, "its own card" would mean nothing), and the line that
/// raises the card names the level it was drawn for — that chapter, from
/// that bundle's own manifest. The framed-launch shape (`--films-always`
/// with a measurement tail) keeps the run bounded.
/// The card's BEAT is set to 0.2 s here by the same `--config` door the
/// death-out test below uses: this test asks WHICH card stands, not how
/// long a card holds, and a held beat is 4 s of wall clock it is not
/// asking about (§Windowed test conventions, what a scenario costs).
#[test]
fn the_last_listed_level_opens_on_its_own_card() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let root = repo_root();
    // The catalog is read as the game reads it, resolved from the
    // workspace root: the test asks about the chapters the GAME lists,
    // not about a list copied into this file.
    let text = std::fs::read_to_string(root.join("config/catalog.ron")).expect("the shipped catalog is carried here");
    let mut catalog: ll_game::levels::Catalog = ron::from_str(&text).expect("it parses");
    catalog.resolve(&root).expect("every entry resolves from its slug and its bundle");
    assert!(catalog.levels.len() >= 2, "the card question needs a chapter after the first");
    let cards: Vec<(String, Vec<u8>)> = catalog
        .levels
        .iter()
        .map(|level| {
            let card = std::fs::read(root.join(&level.path).join("title/title.png"))
                .unwrap_or_else(|_| panic!("{}: its card is cooked", level.slug));
            (level.slug.clone(), card)
        })
        .collect();
    for (at, (slug, card)) in cards.iter().enumerate() {
        for (other, theirs) in &cards[at + 1..] {
            assert_ne!(
                card, theirs,
                "each bundle carries its own card: the launch cannot show another level's by accident ({slug} and {other})"
            );
        }
    }
    let last = catalog.levels.last().expect("the shipped catalog lists a last chapter");
    let cfg_dir = std::env::temp_dir().join("leo-own-card");
    std::fs::create_dir_all(&cfg_dir).expect("a temp config dir");
    let card = cfg_dir.join("short-card.ron");
    std::fs::write(&card, "ConfigFile(title_beat: Some(0.2))").expect("write the config");
    let out = run_game(&[
        "--mute",
        "--films-always",
        "--level",
        last.slug.as_str(),
        "--config",
        card.to_str().unwrap(),
        "--steps",
        "100",
        "--script",
        "i1",
    ]);
    assert!(out.status.success(), "the framed run must exit clean");
    let log = game_log(&out);
    assert!(log_contains(&log, &format!("loaded level {}", last.name)), "the launch opened {}: {log:?}", last.name);
    let stands = line_index(&log, "the level's title card stands:").expect("the framing launch raises the title card");
    assert!(log[stands].contains(&last.name), "the card that stands is that chapter's own: {}", log[stands]);
    assert!(
        line_index(&log, "the level's title card has been read").is_some(),
        "the card comes down on its beat, and the level follows: {log:?}"
    );
}

/// The v0.2 chain, from PROCESS START, in the real window (P5):
/// a bare launch first stands the GAME's own boot screens — the
/// chain's first film, at the front of everything — and only the
/// chain's end brings the menu. The chain is long (the films keep
/// their own clocks), so this half of the proof stops at its front:
/// the first boot screen is up before the menu would be, and no
/// level stands until the frame is answered. The chain rides the
/// screens bundle (`--screens`, default `assets_cooked/screens`), so
/// this leg asks nothing outside the repository; only when that
/// bundle is not checked out does it fall back to aiming `--data` at
/// a local copy under `data/` or at the disc named by `$LL_CD`, and
/// with none of the three it says it cannot run. The
/// other half (no chain ⇒ menu at once) is
/// [`a_launch_without_boot_screens_opens_on_the_menu`], which needs
/// nothing and runs everywhere. The run
/// has no step target — that would make it a measurement, which
/// frames nothing — so the harness ends it after its moment.
#[test]
fn a_bare_launch_opens_on_the_menu() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let mut args = vec!["--mute"];
    let boot;
    if !repo_root().join("assets_cooked/screens").join("films/logo.is").is_file() {
        let Some(boot_root) = common::boot_root() else {
            return;
        };
        boot = boot_root.to_str().unwrap().to_owned();
        args.extend(["--data", &boot]);
    }
    let out = run_until_stopped(&args, std::time::Duration::from_secs(3));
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

/// The other half of the frame's front: no screens bundle and `--data`
/// pointed where no boot screen is makes the chain empty — and the
/// launch opens on
/// the menu at once, listing the registered levels. Implemented
/// means listed; a game without its boot screens still starts.
#[test]
fn a_launch_without_boot_screens_opens_on_the_menu() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let empty = std::env::temp_dir().join("leo-no-boot-here");
    std::fs::create_dir_all(&empty).expect("an empty data dir");
    let out = run_until_stopped(
        &["--mute", "--screens", empty.to_str().unwrap(), "--data", empty.to_str().unwrap()],
        std::time::Duration::from_secs(3),
    );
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
    let out = run_game(&["--mute", "--spawn", "900,600", "--frames", "120"]);
    assert!(out.status.success(), "the bounded run lets go of the window");
    let log = game_log(&out);
    assert!(!log_contains(&log, "the game's menu:"), "a measurement never frames: {log:?}");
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
    let cfg_dir = std::env::temp_dir().join("leo-last-life");
    std::fs::create_dir_all(&cfg_dir).expect("a temp config dir");
    let card = cfg_dir.join("fast-title.ron");
    std::fs::write(&card, "ConfigFile(title_beat: Some(0.0))").expect("write the config");
    // The deflation belongs to the lion and runs its own length;
    // the harness only waits long enough to see the hand-off.
    let out = run_until_stopped(
        &[
            "--mute",
            "--level",
            "zaria-01",
            "--spawn",
            "300,1250", // below the level's line: the first step falls out
            "--lives",
            "1",
            "--config",
            card.to_str().unwrap(),
        ],
        std::time::Duration::from_secs(8),
    );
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
    let root = repo_root();
    let out = Command::new(bin)
        .current_dir(&root)
        .args(["--steps", "1", "--mute", "--level", "zaria-99"])
        .output()
        .expect("run the game binary");
    assert!(!out.status.success(), "an unregistered level stops the launch");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("no level 'zaria-99'") && err.contains("zaria-01"), "refused naming what exists: {err}");
    let out = Command::new(bin)
        .current_dir(std::env::temp_dir())
        .args(["--steps", "1", "--mute"])
        .output()
        .expect("run the game binary");
    assert!(!out.status.success(), "no catalog, no level, no run");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("config/catalog.ron"), "asks for the file by name: {err}");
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
    let out = run_game(&["--mute", "--films-always", "--steps", "30", "--config", file.to_str().unwrap()]);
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
    // 300 steps (2.5 s of the world) is the shortest tail that still
    // runs a level to its first animals: enough to compare two logs, and
    // a windowed scenario costs its simulated seconds (PHYS_DT is 1/120
    // and `frame` feeds the fixed step from the wall clock), so a longer
    // tail here buys nothing the law needs. §Windowed test conventions.
    let scenario = ["--mute", "--seed", "0", "--steps", "300", "--script", "i0.5,w1.0"];
    let first = game_log(&run_game(&scenario));
    let second = game_log(&run_game(&scenario));
    assert!(log_contains(&first, "loaded level ZARIA.01"), "the scenario must actually run: {first:?}");
    assert_eq!(first, second, "one scenario, two runs, one log — the fixed step is the engine's promise");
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
    assert!(log_contains(&log, "loaded level ZARIA.01"), "the run must actually run: {log:?}");
    let states: Vec<(usize, String, usize)> = log
        .iter()
        .filter(|line| line.starts_with("frame ") && line.contains("lion x="))
        .filter_map(|line| {
            let frame = line.trim_start_matches("frame ").split(':').next()?.trim().parse().ok()?;
            let action = line.split("action=").nth(1)?.split_whitespace().next()?.to_owned();
            let row = line.split("frame=").last()?.trim().parse().ok()?;
            Some((frame, action, row))
        })
        .collect();
    assert!(states.len() >= 10, "the run must have sampled its own state: {states:?}");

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
        assert_eq!(action, "Idle", "frame {frame}: the level's stand is the only thing running");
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
        .and_then(|number| number.trim().parse().ok())
        .expect("the line names the frame it fired on");
    let at_trigger =
        states.iter().find(|(frame, _, _)| *frame == trigger_frame).expect("the engine states what every frame draws");
    assert_eq!(at_trigger.1, "Idle", "the frame that triggers the sit still draws the stand: {at_trigger:?}");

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

/// THE OPENING RIDE BELONGS TO THE OPENING, NOT TO THE LEVEL (stage one
/// of the sky, the user, 2026-12-07: the level opens on its own balloon).
/// A `--spawn` scenario is the other half of one rule: that flag names a
/// spot precisely to skip the opening chain (`config::spawn_point`), and
/// for RAN.01 the opening chain IS the ride — so the scenario begins on
/// foot where it says, the chain still read and armed for the crown that
/// calls it. Without that second half, a scenario aimed at RAN's crown
/// was handed a flying balloon at its own spawn point, and the level's
/// accepted routes for the chain and the far face stopped being routes
/// through the mechanics they name.
#[test]
fn the_opening_ride_belongs_to_the_opening_not_to_the_level() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let read = "the lion's balloon ride is read from his states";
    let opened = "the level opens on his own balloon";

    // The level's own opening: the descriptor's x, the line the level
    // hangs its own balloons at, the flight driven from the first tick.
    let out = run_game(&["--level", "ran-01", "--mute", "--steps", "120", "--script", "i0.5"]);
    assert!(out.status.success(), "the opening run must exit clean");
    let log = game_log(&out);
    assert!(log_contains(&log, read), "the chain is read, or no ride runs: {log:?}");
    assert!(log_contains(&log, "the level's balloon line: y=252"), "the line is the level's own: {log:?}");
    assert!(log_contains(&log, opened), "the level opens on the balloon it authored: {log:?}");

    // The scenario: same level, chain still read — and no ride opened.
    let out = run_game(&["--level", "ran-01", "--mute", "--spawn", "14460,339", "--steps", "120", "--script", "i0.5"]);
    assert!(out.status.success(), "the scenario run must exit clean");
    let log = game_log(&out);
    assert!(log_contains(&log, read), "the crown can still call the chain: {log:?}");
    assert!(!log_contains(&log, opened), "a scenario begins where it says, on foot: {log:?}");
}

/// The mechanism the forty-third word asked for — "prepare of mechanism to
/// make possible start level in prefered state/position to not every time
/// start from begining" — pinned at the process boundary: `--aboard X,Y` is
/// the level's OWN opening at an asked spot, nothing about the ride
/// re-invented, and a level that authors no balloon ride says so and begins
/// on foot where it was asked.
#[test]
fn a_run_asked_aboard_opens_on_the_levels_own_balloon_at_that_spot() {
    if !has_display() {
        eprintln!("skip: no display for the windowed harness");
        return;
    }
    let read = "the lion's balloon ride is read from his states";
    let opened = "the level opens on his own balloon";

    // A level that authors its opening ride: the asked line stands, and the
    // level's own records — its balloon line, its roof, its shell — come
    // with the ride, because the run went through the level's own opening.
    let out = run_game(&["--level", "ran-01", "--mute", "--aboard", "14200,150", "--steps", "300", "--script", "w2"]);
    assert!(out.status.success(), "the asked run must exit clean");
    let log = game_log(&out);
    assert!(log_contains(&log, read), "the chain is read, or no ride runs: {log:?}");
    assert!(
        log_contains(&log, "--aboard: the ride opens at (14200,150) where the run asked"),
        "the asked spot is the spot: {log:?}"
    );
    assert!(log_contains(&log, opened), "it is the level's own opening, not an invented one: {log:?}");

    // A level whose lion states author no balloon ride: said at `warn`, and
    // the run begins on foot where it asked — the same honest fallback as
    // every other record this engine could not find.
    let out = run_game(&["--level", "zaria-01", "--mute", "--aboard", "500,300", "--steps", "60", "--script", "i0.2"]);
    assert!(out.status.success(), "the level without a ride must exit clean");
    let log = game_log(&out);
    assert!(
        log_contains(&log, "--aboard was asked, and this level's lion states author no balloon ride"),
        "a level with no balloon ride says so: {log:?}"
    );
    assert!(!log_contains(&log, opened), "and it begins on foot, where it asked: {log:?}");

    // One run, one beginning: the two words refuse each other at the launch.
    let out =
        run_game(&["--level", "ran-01", "--mute", "--spawn", "14460,339", "--aboard", "14200,150", "--steps", "60"]);
    assert!(!out.status.success(), "one run has one beginning");
}
