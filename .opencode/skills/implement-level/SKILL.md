---
name: implement-level
description: >
  Guide for implementing, fixing, or completing any Lew Leon level in leonpilation
  without hardcoding level-specific branches into the core engine.
---

# Implementing or Finishing a Lew Leon Level

## Grounding Checklist

1. Read `docs/INDEX.md`, `docs/GLOSSARY.md`, and the relevant level's entry in `docs/roadmap/` (or its status doc if one exists).
2. Inspect the cooked bundle at `assets_cooked/<slug>/manifest.ron` and the original `.DES` under `data/original/des/`.
3. Never hand-edit `assets_cooked/` — regenerate bundles via `cargo run -q -p ll_cook -- cook ...`.

## Architecture Rules

- **Classify objects by role, not scattered strings:** Add or extend `level::ObjectRole` in `crates/ll_game/src/level/mod.rs` rather than checking raw Polish object kind strings across multiple files.
- **Derive belt ownership from manifest data:** Use `level::BeltLayout::from_manifest(&manifest)` and `Inventory::starting_for(belt)` so frame-1 overrides (such as collectible reins) are data-driven.
- **Reuse shared geometry & mechanic primitives:** Use `level::CeilingSpan` for `sufity=` spans and implement `level::LevelMechanic` for new level-scoped subsystems.
- **Keep hot paths allocation-free and panic-free:** Store immutable level tables behind `Arc` when cloned per tick; never introduce `.unwrap()`, `.expect()`, or `panic!()` in `src/`.
- **Register accepted levels in one place:** Add the level to `config/catalog.ron` and add its `scripts/recipes/<slug>.sh` acceptance script (verify `crates/ll_game/tests/level_seam.rs`).

## Verification

1. Run targeted simulation tests: `cargo test-sim <filter>` (or `bash scripts/verify.sh --sim <filter>`).
2. Run the full verification gate before pushing: `bash scripts/verify.sh --full`.
3. Update `docs/roadmap/` (or the level's status doc) and verify with `./scripts/refs-check.sh` and `./scripts/size.sh check`.
