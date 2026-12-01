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
/// game one at a time (like every README recipe does). Process-local
/// by nature — the cross-process half of the guard is `lock_windowed`
/// below, and the scope of both is the law in `docs/testing-and-harness.md`
/// §Windowed test conventions.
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

// --- the input roots -------------------------------------------------
//
// Where an input IS, in the one order this repository is honest about
// (`docs/testing-and-harness.md` §Input roots — the same order
// `ll-cook` and `scripts/accept.sh` use): the bytes carried here, then
// the tree named by `$LL_CD`, then not present, said out loud. The same
// three helpers exist in `ll_format`'s and `ll_cook`'s `tests/common`:
// a test binary is not a library, so a crate cannot read another's.

/// An input this repository carries, by path from its root. There is no
/// fallback: a carried input that is missing is a broken checkout, not a
/// missing disc, and the message says where its provenance is written.
pub fn carried(rel: &str) -> PathBuf {
    let path = repo_root().join(rel);
    assert!(
        path.exists(),
        "{rel} is an input this repository carries and it is not here — see docs/provenance.md"
    );
    path
}

/// The original game's tree, named by `$LL_CD` and by nothing else.
pub fn ll_cd() -> Option<PathBuf> {
    std::env::var_os("LL_CD").map(PathBuf::from).filter(|p| p.exists())
}

/// The tree a cook run reads as `--data`: this repository's copy of the
/// CD, or the disc's own `LEO/`; neither means the reason is said.
pub fn data_root() -> Option<PathBuf> {
    let here = repo_root().join("data");
    if here.join("ETAPY").exists() {
        return Some(here);
    }
    match ll_cd() {
        Some(tree) if tree.join("LEO/ETAPY").exists() => Some(tree.join("LEO")),
        Some(tree) => {
            eprintln!("skip: no CD containers in the tree named by $LL_CD ({})", tree.display());
            None
        }
        None => {
            eprintln!(
                "skip: data/ETAPY is not carried here and $LL_CD names no original tree \
                 (docs/provenance.md says where it lives in the game)"
            );
            None
        }
    }
}

/// The reference root a `CookOptions` should get: the disc when one is
/// named, an empty path when none is — which `pipeline` reads as "the
/// disc's copies are not candidates", not as cwd-relative paths.
pub fn reference_root() -> PathBuf {
    ll_cd().unwrap_or_default()
}

/// The directory a launch should be given as `--data` to stand its boot
/// screens: `LOGO.IS` and its two companions are the GAME's raw films,
/// belonging to no level, so no bundle carries them and nothing here
/// generates them. Same order as every other input: a local copy under
/// `data/`, else the disc's `LEO/`, else the reason that leg cannot run.
pub fn boot_root() -> Option<PathBuf> {
    let here = repo_root().join("data");
    if here.join("LOGO.IS").exists() {
        return Some(here);
    }
    match ll_cd() {
        Some(tree) if tree.join("LEO/LOGO.IS").exists() => Some(tree.join("LEO")),
        Some(tree) => {
            eprintln!(
                "skip: no boot screens in the tree named by $LL_CD ({})",
                tree.display()
            );
            None
        }
        None => {
            eprintln!(
                "skip: data/LOGO.IS is not carried here and $LL_CD names no original tree \
                 (docs/provenance.md says where it lives in the game)"
            );
            None
        }
    }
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
    let _window = lock_windowed();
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
    let _window = lock_windowed();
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

/// A held window: one windowed run's worth of exclusivity, released
/// when that run ends.
pub struct WindowedLock(PathBuf);

impl Drop for WindowedLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The cross-process half of the one-window rule. `GAME_RUN` holds
/// inside one test binary only, and no runner is promised to run test
/// binaries one at a time (docs/testing-and-harness.md §Windowed test
/// conventions), so every windowed run also claims a lockfile under
/// `target/`: create-new is the claim, the file names the holding
/// PID, and a PID whose `/proc` entry is gone is reclaimed — a killed
/// or crashed run must not lock the suite out forever. An empty file
/// claims nothing, so it is reclaimed too: the window between creating
/// the file and naming the PID is a single `write`, and the cost of
/// guessing wrong there is one extra flaky pair, never a hang.
fn lock_windowed() -> WindowedLock {
    let dir = repo_root().join("target");
    std::fs::create_dir_all(&dir).expect("a target directory to hold the window lock");
    let path = dir.join("ll-game-windowed-test.lock");
    for _ in 0..600 {
        match std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
        {
            Ok(mut claim) => {
                use std::io::Write as _;
                writeln!(claim, "{}", std::process::id()).expect("name this run in the lock");
                return WindowedLock(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let holder = std::fs::read_to_string(&path).unwrap_or_default();
                let holder = match holder.trim().parse::<u32>() {
                    // The PID is alive when its proc entry stands; this
                    // is the one platform the suite runs on.
                    Ok(pid) => Path::new(&format!("/proc/{pid}")).exists(),
                    Err(_) => false,
                };
                if holder {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                } else {
                    let _ = std::fs::remove_file(&path); // stale-PID reclaim
                }
            }
            Err(e) => panic!("claim the window lock at {}: {e}", path.display()),
        }
    }
    panic!("another windowed run still holds the lock at {}", path.display());
}
