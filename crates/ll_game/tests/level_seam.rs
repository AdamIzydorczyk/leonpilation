//! The seam for adding a new level (docs/archive/REFACTOR-PLAN.md P6). The Exit
//! bar: "adding a level = data + one registry entry + its accept recipe; no
//! changes to ll_game internals." This test IS that sentence, run: it cooks
//! RAN.01 (its data), writes a CATALOG COPY with one entry added (the one
//! catalog entry), and runs the real game binary from that staged tree — the
//! game answers `--level ran-01` with the level, having never heard of it. No
//! engine code changed for it. RAN.01 stands in for any not-yet-accepted
//! level — and deliberately NOT for the next one the game carries: by the
//! authored `.NN` reading that is ENA.03, while RAN.01 has no confirmed
//! stage (docs/roadmap/v0.3-0.9.md: its table groups work; the flow is the
//! authored order). A level the
//! records carry and no catalog entry claims is exactly what this seam
//! proves, and ZARIA.02 — this seam's first
//! subject — joined the shipped catalog on its acceptance (2026-12-03); the
//! menu lists only what has been accepted, and RAN.01's animals wait their
//! own version.

mod common;

use common::teardown_wait;
use std::process::Command;

#[test]
fn one_catalog_entry_carries_a_new_level_to_the_game() {
    let root = common::repo_root();
    // A level's data is carried here (J2a put the records in the repo and
    // the CD's containers were always tracked), so the seam needs no
    // second checkout: the disc is only a second choice for the cook and
    // its absence is its own announced skip.
    let Some(data) = common::data_root() else { return };
    // The level's data: cook it as the cook cooks anything — the
    // same options, the same law file, no per-level word anywhere.
    let staged = std::env::temp_dir().join("leo-level-seam");
    let _ = std::fs::remove_dir_all(&staged);
    let bundles = staged.join("assets_cooked");
    std::fs::create_dir_all(&bundles).expect("a staged tree");
    let laws = ll_cook::bake_laws::BakeLaws::load(&common::carried("config/bake_laws.ron"))
        .expect("the shipped law file loads");
    ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
        data: &data,
        originals: &common::carried("data/original"),
        reference: &common::reference_root(),
        out: &bundles,
        level: "RAN.01",
        laws: &laws,
    })
    .expect("RAN.01 cooks like any level");
    // The one catalog entry: the shipped catalog, one line added.
    let shipped = std::fs::read_to_string(root.join("config/catalog.ron")).expect("the shipped catalog");
    let listed = shipped.replace(
        "    ],\n)",
        "        Level(slug: \"ran-01\", name: \"RAN.01\", path: \"assets_cooked/ran-01\"),\n    ],\n)",
    );
    assert!(listed != shipped, "the entry was added");
    let stage_config = staged.join("config");
    std::fs::create_dir_all(&stage_config).expect("the staged tree has the authored root");
    std::fs::write(stage_config.join("catalog.ron"), &listed).expect("stage the extended catalog");
    // The game, from the staged tree, by the catalog's answer — the
    // windowless rest shot: loading the level and framing it IS the
    // question here, and a windowed run would only add the flakiness
    // the flow harness fights, not one more fact.
    let png = staged.join("ran-01.png");
    let out = Command::new(env!("CARGO_BIN_EXE_ll_game"))
        .current_dir(&staged)
        .args(["--mute", "--seed", "0", "--level", "ran-01", "--shot"])
        .arg(&png)
        .env("RUST_LOG", "info")
        .output()
        .expect("run the game binary");
    // The GPU device tears down asynchronously behind the process exit
    // (the flow harness' convention).
    teardown_wait();
    let log: Vec<String> = String::from_utf8_lossy(&out.stderr)
        .lines()
        .filter(|line| line.contains("ll_game"))
        .map(|line| line.splitn(2, "] ").last().unwrap_or(line).to_owned())
        .collect();
    assert!(out.status.success(), "the new level loads and frames: {log:?}");
    assert!(
        log.iter().any(|l| l.starts_with("loaded level RAN.01")),
        "the game never heard of ran-01, and the one entry carried it anyway: {log:?}"
    );
    assert!(png.is_file(), "and it drew the level it loaded");
    let _ = std::fs::remove_dir_all(&staged);
}
