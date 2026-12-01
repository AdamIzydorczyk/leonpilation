//! The shared harness for `ll_game`'s process-boundary tests: one
//! helper per concept — the workspace root, the display check, running
//! the built binary, and the teardown wait — so the code and the rules
//! in `docs/testing-and-harness.md` (§Windowed test conventions)
//! cannot drift apart.
//!
//! Each test binary declares this module with `mod common;` and uses
//! the part of it it needs; a test binary is not a library, so the
//! unused halves must not read as dead code.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;

/// The windowed harness holds a GPU device and an X connection; several
/// of these runs at once make each other flaky, so the tests drive the
/// game one at a time (like every README recipe does).
pub static GAME_RUN: Mutex<()> = Mutex::new(());

/// The windowed harness (`--steps`, and any `--script` that ends by
/// itself) needs a display server; without one there is nothing to
/// characterize, exactly as ll_render skips without an adapter.
pub fn has_display() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some()
}

/// The workspace root: the level an un-named run loads is the
/// catalog's answer, relative to the working directory — from the
/// workspace root, as every README recipe runs, that is the cooked
/// bundle (`assets_cooked/levels.ron`).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The window and GPU device tear down asynchronously behind the
/// process exit; let them go before the next run asks for them.
pub fn teardown_wait() {
    std::thread::sleep(std::time::Duration::from_millis(300));
}

/// Run the game headless-style with `RUST_LOG=info` and return its
/// output. The scenario must terminate on its own (a step target),
/// never on a wall clock, so the log and the picture are the same in
/// every run.
pub fn run_game(args: &[&str]) -> Output {
    run_game_logging(args, "info")
}

/// The same harness with the engine's DEBUG voice on: the once-a-second
/// state line (`frame N: lion … action=… frame=R`) that the picture
/// question is asked with.
pub fn run_game_debug(args: &[&str]) -> Output {
    run_game_logging(args, "debug")
}

fn run_game_logging(args: &[&str], log_level: &str) -> Output {
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let out = Command::new(env!("CARGO_BIN_EXE_ll_game"))
        .current_dir(repo_root())
        .args(args)
        .env("RUST_LOG", log_level)
        .output()
        .expect("run the game binary");
    teardown_wait();
    out
}

/// Run the built binary with NO step target — a flow run ends only
/// when the harness ends it — for `seen` of wall clock, then stop it
/// and return its output.
pub fn run_until_stopped(args: &[&str], seen: std::time::Duration) -> Output {
    let _hold = GAME_RUN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut child = Command::new(env!("CARGO_BIN_EXE_ll_game"))
        .current_dir(repo_root())
        .args(args)
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the game binary");
    std::thread::sleep(seen);
    let _ = child.kill();
    child.wait_with_output().expect("collect the launched run")
}
