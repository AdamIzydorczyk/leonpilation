//! The seam for adding a new level (docs/archive/REFACTOR-PLAN.md P6). The Exit
//! bar: "adding a level = data + one registry entry + its accept recipe; no
//! changes to ll_game internals." This test IS that sentence, run: it cooks
//! ZARIA.02 (its data), writes a CATALOG COPY with one entry added (the one
//! catalog entry), and runs the real game binary from that staged tree — the
//! game answers `--level zaria-02` with the level, having never heard of it. No
//! engine code changed for it; the shipped catalog keeps its no-zaria-02 law
//! elsewhere (the menu lists only what has been accepted — ZARIA.02's animals
//! are v0.3's).

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn one_catalog_entry_carries_a_new_level_to_the_game() {
    let root = repo_root();
    let data = root.join("data");
    let reference = PathBuf::from("/home/aizy/Projects/LL_RECOMPILE/LL_CD");
    if !data.exists() || !reference.exists() {
        eprintln!("skip: the source trees are not installed");
        return;
    }
    // The level's data: cook it as the cook cooks anything — the
    // same options, the same law file, no per-level word anywhere.
    let staged = std::env::temp_dir().join("leo-level-seam");
    let _ = std::fs::remove_dir_all(&staged);
    let bundles = staged.join("assets_cooked");
    std::fs::create_dir_all(&bundles).expect("a staged tree");
    let laws = ll_cook::bake_laws::BakeLaws::load(&root.join("assets_cooked/bake_laws.ron"))
        .expect("the shipped law file loads");
    ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
        data: &data,
        reference: &reference,
        out: &bundles,
        level: "ZARIA.02",
        laws: &laws,
    })
    .expect("ZARIA.02 cooks like any level");
    // The one catalog entry: the shipped catalog, one line added.
    let shipped =
        std::fs::read_to_string(root.join("assets_cooked/levels.ron")).expect("the shipped catalog");
    let listed = shipped.replace(
        "    ],\n)",
        "        Level(slug: \"zaria-02\", name: \"ZARIA.02\", path: \"assets_cooked/zaria-02\"),\n    ],\n)",
    );
    assert!(listed != shipped, "the entry was added");
    std::fs::write(bundles.join("levels.ron"), &listed).expect("stage the extended catalog");
    // The game, from the staged tree, by the catalog's answer — the
    // windowless rest shot: loading the level and framing it IS the
    // question here, and a windowed run would only add the flakiness
    // the flow harness fights, not one more fact.
    let png = staged.join("zaria-02.png");
    let out = Command::new(env!("CARGO_BIN_EXE_ll_game"))
        .current_dir(&staged)
        .args(["--mute", "--seed", "0", "--level", "zaria-02", "--shot"])
        .arg(&png)
        .env("RUST_LOG", "info")
        .output()
        .expect("run the game binary");
    // The GPU device tears down asynchronously behind the process exit
    // (the flow harness' convention).
    std::thread::sleep(std::time::Duration::from_millis(300));
    let log: Vec<String> = String::from_utf8_lossy(&out.stderr)
        .lines()
        .filter(|line| line.contains("ll_game"))
        .map(|line| line.splitn(2, "] ").last().unwrap_or(line).to_owned())
        .collect();
    assert!(
        out.status.success(),
        "the new level loads and frames: {log:?}"
    );
    assert!(
        log.iter().any(|l| l.starts_with("loaded level ZARIA.02")),
        "the game never heard of zaria-02, and the one entry carried it anyway: {log:?}"
    );
    assert!(png.is_file(), "and it drew the level it loaded");
    let _ = std::fs::remove_dir_all(&staged);
}
