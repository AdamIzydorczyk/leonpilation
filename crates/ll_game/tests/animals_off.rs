//! `--no-creatures` — the launch word that leaves a level's animals out
//! of the run (docs/testing-and-harness.md §The view and the sound). What
//! is pinned is that the word reaches the ONE place animals are armed and
//! answers from there: the same headless pass over the same level, with
//! and without it, names exactly the animals the level placed or none at
//! all — and says the number it left out, so a run with the level's
//! animals gone reads as that and not as a level that never had them.
//! The door is `--shot --sim`: `--shot` with no `--script`/`--frames` is
//! the windowless view (`level_seam.rs` runs the same one) and `--sim`
//! is the pass that walks the animals before it is captured. A machine
//! with no GPU cannot open that door at all, and it says so.

mod common;

/// The headless pass, with or without the word. Its log is the answer.
/// `None` is the machine that has no GPU to draw with: not a failure of
/// the word, so the caller skips rather than asserts.
fn sim_pass(extra: &[&str]) -> Option<String> {
    let shot = std::env::temp_dir().join(format!("leo-no-creatures-{}.png", std::process::id()));
    let mut args = vec!["--mute", "--level", "zaria-02", "--shot", shot.to_str().unwrap_or("out.png"), "--sim", "0.5"];
    args.extend_from_slice(extra);
    let out = common::run_game(&args);
    let _ = std::fs::remove_file(&shot);
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        assert!(log.contains("no display available"), "the headless pass failed for a reason of its own: {log}");
        eprintln!("skip: no display for the windowless harness");
        return None;
    }
    Some(log)
}

/// The animals one `sim done` line names — each one an animal at a
/// position, which is what `creature_states` prints.
fn animals(log: &str) -> usize {
    log.lines()
        .find(|l| l.contains("sim done"))
        .unwrap_or_default()
        .split_whitespace()
        .filter(|word| word.contains('@'))
        .count()
}

#[test]
fn the_word_takes_the_levels_animals_out_of_the_run() {
    let Some(armed) = sim_pass(&[]) else { return };
    let placed = animals(&armed);
    assert!(placed >= 10, "ZARIA.02 places its animals and the headless pass names them: {placed} in the sim line");

    let Some(off) = sim_pass(&["--no-creatures"]) else { return };
    assert_eq!(animals(&off), 0, "with the word nothing is armed: {:?}", off.lines().find(|l| l.contains("sim done")));
    let said = off.lines().find(|l| l.contains("animals the level placed are out of this run"));
    let counted = said
        .and_then(|line| line.split_whitespace().find_map(|word| word.parse::<usize>().ok()))
        .expect("the run says what it left out");
    assert_eq!(counted, placed, "the number it reports is the number the level placed ({placed})");
}
