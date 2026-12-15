---
name: implement-level
description: >
  Guide for implementing, fixing, or completing a Lew Leon level (such as ENA.03 or upcoming
  stages) in leonpilation without hardcoding level-specific branches into the core engine.
---

# Implementing or Finishing a Lew Leon Level

## Grounding Checklist

1. Read `docs/INDEX.md`, `docs/GLOSSARY.md`, and (for `ENA.03`) `docs/ENA_STATUS.md`.
2. Inspect the cooked bundle at `assets_cooked/<slug>/manifest.ron` and the original `.DES` under `data/original/des/`.
3. Never hand-edit `assets_cooked/` — regenerate bundles via `cargo run -q -p ll_cook -- cook ...`.

## Architecture Rules

- **Classify objects by role, not scattered strings:** Add or extend `level::ObjectRole` in `crates/ll_game/src/level/mod.rs` rather than checking raw Polish object kind strings across multiple files.
- **Derive belt ownership from manifest data:** Use `level::BeltLayout::from_manifest(&manifest)` and `Inventory::starting_for(belt)` so frame-1 overrides (such as `grabobj_lejce` in `ENA.03`) are data-driven.
- **Reuse shared geometry & mechanic primitives:** Use `level::CeilingSpan` for `sufity=` spans and implement `level::LevelMechanic` for new level-scoped subsystems.
- **Keep hot paths allocation-free and panic-free:** Store immutable level tables behind `Arc` when cloned per tick; never introduce `.unwrap()`, `.expect()`, or `panic!()` in `src/`.
- **Register accepted levels in one place:** Add the level to `config/catalog.ron` and add its `scripts/recipes/<slug>.sh` acceptance script (verify `crates/ll_game/tests/level_seam.rs`).

## Verification

1. Run `cargo test-ena` (or targeted `cargo test -p ll_game --lib <filter>`).
2. Run `cargo test-sim` and `cargo lint`.
3. Update `docs/ENA_STATUS.md` or `docs/roadmap/` and run `./scripts/refs-check.sh` and `./scripts/size.sh check`.
