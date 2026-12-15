# Documentation Index

Flat entry point to every live guide, architecture spec, glossary, and status
record in `leonpilation`. Read this page first to jump straight to the right
source of truth without scanning the repository.

## Start Here

| Document | Purpose |
|---|---|
| [../README.md](../README.md) | Quickstart, controls, and top-level project overview |
| [../AGENTS.md](../AGENTS.md) | Commands, commit grammar, compiler lints, test tiers, and binding invariants |
| [GLOSSARY.md](GLOSSARY.md) | Original 1996 Polish/binary terms (including level codes like `ENA.03`) mapped to Rust types and modules |
| [ENA_STATUS.md](ENA_STATUS.md) | Unfinished `ENA.03` level audit: completed mechanics, applied fixes, and remaining reverse-engineering tasks |

## Architecture & Engine Laws

| Document | Purpose |
|---|---|
| [architecture.md](architecture.md) | Workspace crate boundaries (`ll_format`, `ll_cook`, `ll_render`, `ll_game`), manifest contract (`crates/ll_format/src/manifest.rs`), and module families |
| [engine-conventions.md](engine-conventions.md) | Fixed 120 Hz simulation step, legacy timing clocks, and engine-wide laws |
| [gameplay-mechanics.md](gameplay-mechanics.md) | Combat, water/swimming, walls, creatures, items, crowns, rides, and level-end triggers |
| [rendering-and-camera.md](rendering-and-camera.md) | Fixed 16:9 letterbox, parallax layers, sprite batching, and camera rules |
| [audio.md](audio.md) | Sound bank, MOD music playback, and row-triggered sample laws |

## Assets, Verification & History

| Document | Purpose |
|---|---|
| [asset-pipeline.md](asset-pipeline.md) | Cooking original 1996 containers into `assets_cooked/`, manifest schema, and `--reference` rules |
| [testing-and-harness.md](testing-and-harness.md) | Tiered Cargo test aliases, `--script` DSL, `--list-levels`, goldens, and per-level acceptance recipes |
| [provenance.md](provenance.md) | SHA-256 hashes of original 1996 media and vendored fixtures |
| [roadmap/index.md](roadmap/index.md) | Version milestones toward full 12-level coverage |
| [JOURNAL.md](JOURNAL.md) | Append-only dated engineering decision log |
