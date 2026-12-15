#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The seam for adding a new level (docs/archive/REFACTOR-PLAN.md P6). The Exit
//! bar: "adding a level = data + one registry entry + its accept recipe; no
//! changes to ll_game internals." This test IS that sentence, run: it cooks
//! ENA2 (its data), writes a CATALOG COPY with one entry added (the one
//! catalog entry), and runs the real game binary from that staged tree — the
//! game answers `--level ena2` with the level, having never heard of it. No
//! engine code changed for it. The stand-in is the NEXT level the records
//! carry and no entry claims — and deliberately not one the game already
//! lists. A level the
//! records carry and no catalog entry claims is exactly what this seam
//! proves, and what it has stood on three times: ZARIA.02 — this seam's first
//! subject — joined the shipped catalog on its acceptance (2026-12-03),
//! RAN.01, its second, on its own (2026-12-07), and ENA.03, its third, on
//! its (2026-12-12); by this header's own rule the stand-in moved on with
//! it, to ENA2 — the level the roadmap header fills a stage number for
//! (`ENA2`→04) and whose census v0.4 explicitly leaves for its own
//! version (docs/roadmap/v0.3-0.9.md, the (E) note of the ENA plan). The
//! menu lists only what has been accepted; ENA2 is not, and this seam
//! says only that one entry would carry it.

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
        level: "ENA2",
        laws: &laws,
    })
    .expect("ENA2 cooks like any level");
    // The one catalog entry: the shipped catalog, one slug added — an
    // entry IS its slug now (2026-12-06), so the line names nothing
    // else, and the path and name arrive from the bundle's own
    // manifest. The copied catalog still lists the shipped levels, and
    // the engine asks every listed bundle to answer for its name at
    // load — so the staged tree carries those manifests with it
    // (their bundles were never cooked here; nothing loads them, only
    // the load's own refusal of a silent entry). ENA2 is the only
    // level cooked, and the only entry added: that is the seam.
    let shipped = std::fs::read_to_string(root.join("config/catalog.ron")).expect("the shipped catalog");
    let listed = shipped.replace("    ],\n)", "        Level(slug: \"ena2\"),\n    ],\n)");
    assert!(listed != shipped, "the entry was added");
    for slug in shipped_slugs(&shipped) {
        let dir = bundles.join(&slug);
        std::fs::create_dir_all(&dir).expect("a staged directory for a listed level");
        let from = common::carried(&format!("assets_cooked/{slug}/manifest.ron"));
        std::fs::copy(&from, dir.join("manifest.ron")).expect("a listed level answers for its name");
    }
    let stage_config = staged.join("config");
    std::fs::create_dir_all(&stage_config).expect("the staged tree has the authored root");
    std::fs::write(stage_config.join("catalog.ron"), &listed).expect("stage the extended catalog");
    // The game, from the staged tree, by the catalog's answer — the
    // windowless rest shot: loading the level and framing it IS the
    // question here, and a windowed run would only add the flakiness
    // the flow harness fights, not one more fact.
    let png = staged.join("ena2.png");
    let out = Command::new(env!("CARGO_BIN_EXE_ll_game"))
        .current_dir(&staged)
        .args(["--mute", "--seed", "0", "--level", "ena2", "--shot"])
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
        log.iter().any(|line| line.starts_with("loaded level ENA2")),
        "the game never heard of ena2, and the one entry carried it anyway: {log:?}"
    );
    assert!(png.is_file(), "and it drew the level it loaded");
    let _ = std::fs::remove_dir_all(&staged);
}

/// The slugs a catalog text lists, read off the entry shape itself —
/// so this test never carries the shipped list as a second copy.
fn shipped_slugs(catalog: &str) -> Vec<String> {
    let mut slugs = Vec::new();
    let mut rest = catalog;
    while let Some(at) = rest.find("Level(slug: \"") {
        rest = &rest[at + "Level(slug: \"".len()..];
        let end = rest.find('"').expect("a quoted slug");
        slugs.push(rest[..end].to_owned());
        rest = &rest[end..];
    }
    slugs
}
