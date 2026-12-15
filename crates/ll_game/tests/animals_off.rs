//! `--no-creatures` — the launch word that leaves a level's animals out
//! of the run (docs/testing-and-harness.md §The view and the sound). What
//! is pinned is that the word reaches the ONE place animals are armed and
//! answers from there: the same headless pass over the same level, with
//! and without it, names exactly the animals the level placed or none at
//! all — and says the number it left out, so a run with the level's
//! animals gone reads as that and not as a level that never had them.
//! And the same word takes their PICTURES with them: an animal's
//! placement is not a prop with an actor bolted on, so the view shows
//! neither body nor texture (asked 2026-12-05: "--no-creatures should
//! also disapears models of creatures, currently texture still left in
//! game"). The door is `--shot --sim`: `--shot` with no
//! `--script`/`--frames` is the windowless view (`level_seam.rs` runs the
//! same one) and `--sim` is the pass that walks the animals before it is
//! captured. A machine with no GPU cannot open that door at all, and it
//! says so.

mod common;

/// The headless pass, with or without the word, for a given walk time:
/// its log AND the whole-world picture it captured. `None` is the machine
/// that has no GPU to draw with: not a failure of the word, so the caller
/// skips rather than asserts.
fn sim_pass(extra: &[&str], sim: &str) -> Option<(String, Vec<u8>)> {
    let shot = std::env::temp_dir().join(format!("leo-no-creatures-{}.png", std::process::id()));
    let mut args = vec!["--mute", "--level", "zaria-02", "--shot", shot.to_str().unwrap_or("out.png"), "--sim", sim];
    args.extend_from_slice(extra);
    let out = common::run_game(&args);
    let picture = std::fs::read(&shot).unwrap_or_default();
    let _ = std::fs::remove_file(&shot);
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        // The two ways a machine without graphics says it cannot open the
        // door: no display for the window, or no GPU adapter at all (what
        // a driver-less CI runner says, verified 2026-12-15). Neither is a
        // failure of the word, so the caller skips rather than asserts.
        assert!(
            log.contains("no display available") || log.contains("no suitable GPU adapter"),
            "the headless pass failed for a reason of its own: {log}"
        );
        eprintln!("skip: no display or GPU for the windowless harness");
        return None;
    }
    Some((log, picture))
}

/// The animals one `sim done` line names — each one an animal at a
/// position, which is what `creature_states` prints.
fn animals(log: &str) -> usize {
    log.lines()
        .find(|line| line.contains("sim done"))
        .unwrap_or_default()
        .split_whitespace()
        .filter(|word| word.contains('@'))
        .count()
}

#[test]
fn the_word_takes_the_levels_animals_out_of_the_run() {
    let Some((armed, _)) = sim_pass(&[], "0.5") else { return };
    let placed = animals(&armed);
    assert!(placed >= 10, "ZARIA.02 places its animals and the headless pass names them: {placed} in the sim line");

    let Some((off, _)) = sim_pass(&["--no-creatures"], "0.5") else { return };
    assert_eq!(
        animals(&off),
        0,
        "with the word nothing is armed: {:?}",
        off.lines().find(|line| line.contains("sim done"))
    );
    let said = off.lines().find(|line| line.contains("animals the level placed are out of this run"));
    let counted = said
        .and_then(|line| line.split_whitespace().find_map(|word| word.parse::<usize>().ok()))
        .expect("the run says what it left out");
    assert_eq!(counted, placed, "the number it reports is the number the level placed ({placed})");
}

/// And the pictures go with them. `--sim 0` leaves every armed animal at
/// its authored rest pose, so nothing in the two pictures moves: the only
/// thing that can make them differ is the animal placements themselves.
/// Left standing at their authored spots — the rest frame drawn from the
/// placement — the level still read as populated, which is the complaint
/// this pins closed.
#[test]
fn the_word_takes_the_animal_pictures_out_of_the_view_as_well() {
    let Some((_, with)) = sim_pass(&[], "0") else { return };
    let Some((_, off)) = sim_pass(&["--no-creatures"], "0") else { return };
    assert!(!with.is_empty() && !off.is_empty(), "both passes captured a picture");
    assert_ne!(with, off, "with the word the level's animal pictures are gone, not merely standing still");
}
