# leonpilation — a new 2D engine for "Lew Leon" (Longsoft, 1996)

A from-scratch Rust engine that reads the original game's assets, cooks
them to modern formats, and runs the game — the whole game, all twelve
levels, is the goal; today ZARIA.01, ZARIA.02, and RAN.01 are playable
end-to-end and ENA.03 is in active development (see
[docs/ENA_STATUS.md](docs/ENA_STATUS.md) and
[docs/INDEX.md](docs/INDEX.md)). Run `cargo run -q -p ll_game -- --list-levels`
to see all cataloged levels. The formats and layer
conventions were read out of the game's own files, with one earlier
recompile attempt used only to cross-check them; no architecture was
copied from it. The originals are handled as read-only and never
invented: what this repository *carries* (`data/original/`, and the films
riding a cooked bundle byte-for-byte) is what the game shipped, and what
it does *not* carry — the CD's big containers — is a local copy,
identified in [docs/provenance.md](docs/provenance.md) by SHA-256.
Progress is versioned as tags per the [roadmap index](docs/roadmap/index.md):
the tagged
baseline v0.0 (ZARIA.01 opening slice) and the version goals toward v1.0
(full game) — what is built and what is the next goal, the roadmap
index answers.

## Quickstart — play the game

```sh
cargo run -q -p ll_game
# Inspect available levels, tunables, and debug/headless flags:
cargo run -q -p ll_game -- --help
cargo run -q -p ll_game -- --level ena-03 --god --hitboxes
cargo run -q -p ll_game -- --headless --level ena-03 --steps 600 --script "u1.0,w1.0" --trace-every 200
```

A window opens with the boot chain, then the menu; the default level is
ZARIA.01 (`--level zaria-01` names it explicitly; the menu lists exactly
what the catalog has accepted). The boot chain is the game's own three raw
films, which belong to no level and so ride no bundle: with no local copy
of them the launch opens straight on the menu, and `--data <LL_CD>/LEO`
points at them. The picture is a fixed 16:9 whatever
shape the window takes — the law, and the knobs:
[docs/rendering-and-camera.md](docs/rendering-and-camera.md).

| Key | Action |
|---|---|
| ← → or A/D | walk, turn |
| Space | jump — the ONLY jump key (variable height: release early for a hop) |
| ↑ / W | look up; on an extended ladder/rope it grabs and climbs |
| ↓ / S | climb DOWN a ladder/rope; on the ground, the authored crouch |
| Tab (E/Q also) | cycle the corner slot: the tools held, the fruit bowl while carried |
| X | his action verb: the attack with a weapon in hand; else answers the switch of the one thing he stands at; else the tool held out at nothing (the laws: [docs/gameplay-mechanics.md](docs/gameplay-mechanics.md)) |
| T | the throw — ground only, and what goes is the fruit in the bag |
| G / B | ground-polyline overlay / backdrop off-on (test views) |
| R | reset to spawn |
| +/- | zoom (1×–6×) |
| F11 | fullscreen — the window's shape changes, the PICTURE's does not |
| M | hush the level's tune / bring it back |
| Esc | quit |

The bundles under `assets_cooked/` come with the repository; re-cooking
one from the original game's tree is development work — the command, the
manifest contract and the `<LL_CD>` placeholder rule live in
[docs/asset-pipeline.md](docs/asset-pipeline.md) and [AGENTS.md](AGENTS.md),
and `assets_cooked/` is never hand-edited.

## Where everything lives

| Doc | What it answers |
|---|---|
| [docs/INDEX.md](docs/INDEX.md) | flat documentation entry point and quick lookup by task |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | domain and 1996 Polish/binary terminology mapped to code identifiers |
| [docs/ENA_STATUS.md](docs/ENA_STATUS.md) | ENA.03 implemented mechanics, applied fixes, and remaining reverse-engineering work |
| [docs/architecture.md](docs/architecture.md) | the four crates, the game flow (boot → menu → level), the level-catalog seam, decision homes |
| [docs/asset-pipeline.md](docs/asset-pipeline.md) | cooking levels, formats, the manifest contract |
| [docs/gameplay-mechanics.md](docs/gameplay-mechanics.md) | the laws of the game: combat, water, walls, animals, lives, crowns |
| [docs/rendering-and-camera.md](docs/rendering-and-camera.md) | the picture's shape, the camera, render modes |
| [docs/audio.md](docs/audio.md) | the sound bank, every asked-for row, and the audio laws |
| [docs/engine-conventions.md](docs/engine-conventions.md) | the construction kept from the originals |
| [docs/testing-and-harness.md](docs/testing-and-harness.md) | runnable scenarios, the `--script` DSL, goldens and accept recipes |
| [docs/JOURNAL.md](docs/JOURNAL.md) | the dated record — asks, decisions, evidence (append-only) |
| [AGENTS.md](AGENTS.md) | commands, commit grammar, binding invariants — for agents and humans |
| [CONTRIBUTING.md](CONTRIBUTING.md) | how contributions are written and verified |
| [docs/roadmap/index.md](docs/roadmap/index.md) | what each version means, and the dated version journal |

The laws in `docs/` are decisions, not prose: a change that would
contradict one — the law's doc carries the why; if the why is new,
write it there and add a dated `docs/JOURNAL.md` entry. Working the
code directly:
[AGENTS.md](AGENTS.md) is the short contract; quality gates and the
acceptance bar per level are in
[docs/testing-and-harness.md](docs/testing-and-harness.md).
