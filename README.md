# leo-v2 — a new 2D engine for "Lew Leon" (Longsoft, 1997)

A from-scratch Rust engine that loads the original game assets in `data/`,
cooks them to modern formats, and runs the game — today the full ZARIA.01
level — with an animated, player-controlled lion. `data/` is treated as
read-only original data, never modified. `LL_RECOMPILE` (a sibling project)
serves only as a *reference* for file formats and layer conventions; no
architecture was copied from it. Progress is versioned as tags per
[ROADMAP.md](ROADMAP.md): the tagged baseline v0.0 (ZARIA.01 opening
slice) and the version goals toward v1.0 (full game) — what is built and
what is the next goal, the ROADMAP answers.

## Quickstart — play the game

```sh
cargo run -q -p ll_game
```

A window opens with the boot chain, then the menu; the default level is
ZARIA.01 (`--level zaria-01` names it explicitly; the menu lists exactly
what the catalog has accepted). The picture is a fixed 16:9 whatever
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

## Cook a level (once; ship PNG + RON)

```sh
cargo run -q -p ll_cook -- cook \
    --data data \
    --reference /home/aizy/Projects/LL_RECOMPILE/LL_CD \
    --out assets_cooked \
    --level ZARIA.01
```

Never edit `assets_cooked/` by hand — regenerate it. The whole pipeline,
the manifest contract, and the level-descriptor grammar:
[docs/asset-pipeline.md](docs/asset-pipeline.md).

## Where everything lives

| Doc | What it answers |
|---|---|
| [docs/architecture.md](docs/architecture.md) | the four crates, the game flow (boot → menu → level), the level-catalog seam, decision homes |
| [docs/asset-pipeline.md](docs/asset-pipeline.md) | cooking levels, formats, the manifest contract |
| [docs/gameplay-mechanics.md](docs/gameplay-mechanics.md) | the laws of the game: combat, water, walls, animals, lives, crowns |
| [docs/rendering-and-camera.md](docs/rendering-and-camera.md) | the picture's shape, the camera, render modes |
| [docs/audio.md](docs/audio.md) | the sound bank, every asked-for row, and the audio laws |
| [docs/engine-conventions.md](docs/engine-conventions.md) | the construction kept from the originals |
| [docs/testing-and-harness.md](docs/testing-and-harness.md) | runnable scenarios, the `--script` DSL, goldens and accept recipes |
| [docs/JOURNAL.md](docs/JOURNAL.md) | the dated record — asks, decisions, evidence (append-only) |
| [docs/adr/](docs/adr/) | architecture decision records |
| [docs/structure-plan.md](docs/structure-plan.md) | the in-flight structure plan: file sizes, test placement, the catalog (phases A–I; it deletes itself when done) |
| [AGENTS.md](AGENTS.md) | commands, commit grammar, binding invariants — for agents and humans |
| [CONTRIBUTING.md](CONTRIBUTING.md) | how contributions are written and verified |
| [ROADMAP.md](ROADMAP.md) | what each version means, and the dated version journal |

The laws in `docs/` are decisions, not prose: a change that would
contradict one — the law's doc carries the why; if the why is new,
write it there and add a dated `docs/JOURNAL.md` entry. Working the
code directly:
[AGENTS.md](AGENTS.md) is the short contract; quality gates and the
acceptance bar per level are in
[docs/testing-and-harness.md](docs/testing-and-harness.md).
