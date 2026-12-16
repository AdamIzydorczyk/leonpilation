# Testing and the harness

Two halves, one tool. The first half is how-to: runnable recipes that drive
the game from the shell (`cargo run -p ll_game …`, from the workspace root)
and check the level's behaviour — the live scenarios, the stills, the two
harness suites. The second half is reference: the `--script` DSL and every
launch flag of `ll-game`, mirroring `Args` in `crates/ll_game/src/config.rs`.

## Tiered Cargo test workflow (`.cargo/config.toml`)

Run the smallest tier that covers your edit before escalating, or use the
unified verification gate (`scripts/verify.sh`):

- **Fast local pre-commit gate** (`bash scripts/verify.sh --fast`, wired to
  `.githooks/pre-commit` via `./scripts/install-hooks.sh`): runs `cargo fmt --all --check`,
  `scripts/arch-check.sh` (crate boundaries, zero hardcoded level slugs, zero
  `todo!`/`unimplemented!`/`dbg!`/`TODO`/`FIXME`, zero `unwrap`/`expect`/`panic`
  outside `#[cfg(test)]` and the test trees, the new-code law — functions
  with more than 5 parameters or control nesting deeper than 3 counted by
  `scripts/nesting.py` and refused if that count grows between HEAD and the
  working tree — the wording laws — single-character identifiers and quoted
  phrases in comments counted by `scripts/wording.py` (its header states the
  exact conservative pattern of each) and refused on any growth — ratcheted `#[allow]`/`#[ignore]`
  and `scripts/size-budget.tsv` ceilings, the 1000-code-line law — counted by
  `scripts/code_lines.py`, the shared counter behind the budget's code-lines
  column and its named over-limit list (no joins, no growth, shrink-only) —
  and `opencode.json` subagent lock),
  `scripts/size.sh check`, `cargo lint`, and `cargo test-fast`.
- **Targeted simulation gate** (`bash scripts/verify.sh --sim [filter]`):
  runs `--fast` plus `cargo test-sim [filter]` for any level or subsystem.
- **Full GitHub CI gate** (`bash scripts/verify.sh --full`, enforced on every
  push and pull request by `.github/workflows/ci.yml`): adds `scripts/refs-check.sh`
  and `cargo test-full`.

| Alias | Scope | Typical Cost |
|---|---|---|
| `cargo test-fast` | `ll_format` legacy binary/text parsers and fixtures | < 0.5 s |
| `cargo test-sim [filter]` | `ll_game` headless physics, combat, items, and level unit tests (filterable by level/module) | ~0.2–2 s |
| `cargo test-full` | `ll_format` + `ll_game` (all non-CD/non-GPU tests) | ~5 s |
| `cargo lint` | `cargo clippy --workspace --all-targets -- -D warnings` | ~2 s |

To inspect available cataloged levels before launching a scenario, run
`cargo run -q -p ll_game -- --list-levels`. To simulate any step-bounded
or scripted route in CI or a terminal with zero display, GPU, or audio
backends, add `--headless` (e.g.
`cargo run -q -p ll_game -- --headless --level ena-03 --steps 180 --script "u0.05,j0.5,w0.05,j0.5,x0.5"`).

## The rules every harness run follows

- **The determinism law.** `--script`/`--steps`/`--frames` runs never see
  films, the title card, or the menu: a measurement measures the level
  itself. The one exception is `--films-always`, which frames the launch
  first and only then measures — and framing never moves the measured
  world (same seed, same step target, identical step-counted log).
- **`--frames N` is a measurement.** It exits after N presented frames — a
  wall-clock bound, since the presented frames come from the window.
  `--steps N` is the one that pins the simulation: exactly N physics steps
  of the fixed 120 Hz step. With `--script`, whose keys are read per step,
  the picture at step N is the same picture in every run. If both are
  given, `--steps` wins, and it is the step the run stops ON.
- **A `--script` run exits by itself**: the scenario's end plus a 2 s
  settle, counted in fixed-step ticks (240 of them). A parser error aborts
  the launch.
- **A run bounded in steps walks on the measurement clock.** `--steps N`,
  and a `--script` whose own length is its end, is bounded in *steps*, so
  its frame loop feeds the fixed step a whole frame of ticks —
  `MEASUREMENT_STEPS_PER_FRAME`, twenty of them — rather than the wall
  clock's two. What such a run costs is then the machine's time and not
  the scenario's: a measured minute is a second of wall clock (measured
  2026-12-05, when the windowed suite turned out to be ninety per cent
  simulated seconds: 88 s of `cargo test --workspace`, 71 s of it
  step-bounded waiting). The batch moves nothing in the world: one
  `--steps 1200` scenario gives byte-identical logs at 1, 2, 4, 8, 10 and
  20 ticks a frame and on the wall clock (verified the same day;
  `the_measurement_batch_moves_the_clock_and_not_the_world` holds it
  in-unit, the golden anchors hold it at the process boundary). A played
  run keeps the wall clock with its catch-up bound
  (`MAX_STEPS_PER_FRAME`), and so does `--frames N` — that bound is the
  window's, and a presented frame is the thing it measures. A title card,
  a film or the map standing in front of *any* run keeps its real
  seconds: those read the window's clock and no measurement flag
  hastens them.
- **One game at a time.** The windowed harness holds a GPU device and a
  display connection; two windowed runs at once make each other flaky —
  in the test suite this is the `GAME_RUN` mutex and the cross-process
  lockfile under `target/` (§Windowed test conventions states the
  scope of both), in the shell it is a habit. Windowed tests skip
  cleanly with no display.
- **The accept bar, per level** (`scripts/accept.sh record|check`): the
  cook is clean — with `RUST_LOG=warn` any line the cook emits starting
  with `[` is an unknown-record fallback and fails the bar — a `--script`
  route through the level run through the anchor mechanism, and
  window-verified feel, which stays a human judgement.
- **The goldens** are `scripts/golden.sh record|check`; the pinned words
  and picture hashes live in `scripts/golden/`.
- **Which script to run, and why it matters.** `golden.sh` carries the
  zaria-01 opening chain, the zaria-02 set and `ran-01-open` — it is the
  cheap gate, not the complete one. The level's own routes — RAN.01's sky,
  its ride and its edge among them — are `accept.sh`'s, and a behaviour
  that changes a route's flight or what its boxes hand over moves those
  anchors and only those. Measured 2026-12-10: three Passes of RAN.01 work
  cited `golden.sh check` and said its anchors were untouched, and the sky's
  anchor was 94–133 lines off the run; the pair of words that floored the
  ride and speeded its keys is what moved it (roadmap Pass XXVIII, the two
  corrected bullets). So: **`DISPLAY=:0 ./scripts/accept.sh check` is part
  of the gate for any change to a level's physics, its boxes or its animals**
  — and re-record (`accept.sh record <slug>`) with the new arithmetic
  restated in `scripts/recipes/<slug>.sh`, never quietly.
- **A build belongs to one tree.** A scratch tree built with
  `CARGO_TARGET_DIR` pointed at this tree's `target/` leaves *its* binary
  here, and the next run from this tree can answer out of it: the binary is
  shared, the data it reads at run time is not. Measured 2026-12-16: after
  a scratch tree at an earlier commit had been built that way and removed,
  `cargo run -q -p ll_game -- --level ena-03` here refused `properties:
  unknown property 'lane_block_pumped_half_px'` — this tree's config file
  against the other tree's compiled property table, a confusing error for a
  change that stands in both files. `--list-tunables` is the one look that
  says which table a binary carries; a rebuild (`touch` the source, or
  `cargo build --workspace`) settles it. The habit: build a scratch tree in
  its own `target/`, or rebuild here before running here.

The engine keeps quiet unless asked: set `RUST_LOG=info` to hear what a
run says (every harness script does). `RUST_LOG=ll_game=debug` adds the
once-a-second state line `frame N: lion x=… y=… vy=… action=…` — that is
where a scenario's end position is read. At
`RUST_LOG=ll_game::combat=debug` a combat meet says its own why: the
meets that took nothing name the window that held them off, and every
balloon meet that counts names both boxes and the px they share —
which is how a "damage out of nowhere" is checked, box against picture.

### Windowed test conventions

- One game at a time: the windowed scenarios drive the game behind the
  `GAME_RUN` mutex and the `target/` lockfile of the one shared
  harness, `crates/ll_game/tests/common/mod.rs` (repo root, display
  check, running the built binary, the teardown wait — every
  process-boundary test uses it). The same law holds the shell: do
  not run two windowed recipes at once.
- No display, no test: `has_display()` checks `WAYLAND_DISPLAY`/`DISPLAY`
  and the test prints its skip and passes — windowed tests never fail a
  headless CI, they announce what they could not characterize.
- Windowed tests run the built binary (`CARGO_BIN_EXE_ll_game`) from the
  workspace root with `RUST_LOG=info`, and sleep 300 ms after each run —
  the window and GPU device tear down asynchronously behind the exit.
- A scenario must terminate on its own (a step target), never on a wall
  clock, or its log and picture are not the same in every run.
- **What a windowed scenario costs.** A step-bounded scenario costs the
  machine's time (§The rules, the measurement clock) — tens of
  milliseconds. A *flow* scenario — no step target, because its question
  is the boot chain, the map, or a death-out — has no bound but the wall
  clock, so its harness waits real seconds. Keep such a wait at the
  shortest length that still answers the question, and say in the test
  why that number is that number. Where a real-time wait is standing in
  for a beat the engine owns (a title card's), move the beat with a
  `--config` file instead of waiting for it: that is the same
  `a_config_file_moves_the_law_it_names` law, dogfooded, and it is why
  `the_last_life_brings_up_the_main_menu` does not spend the shipped four
  seconds on a card it is not asking about.
- **No parallel windowed runs, and nothing to win by parallelising.** The
  windowed legs are serial *on purpose* (`GAME_RUN`, the lockfile, and
  §the scope of the one-window guard below): twelve of
  `opening_flow.rs` in parallel threads still cost one window at a time,
  so their 41 s is real-time flow, not queueing. Concurrency is not where
  the suite's time was; the measurement clock is. Unit tests, on the
  other hand, already run on parallel threads inside one binary — 431 of
  `ll_game`'s in ~3 s at 32 threads against ~5 s at one — which is why no
  unit test may move shared process state: several of them call
  `std::env::set_current_dir` to the workspace root, the same value, so
  they agree; a test that set it anywhere else would race every other
  test in that binary and show up as an unexplained red.
- What framed runs may be compared: the step-counted log lines, with the
  framing lines off — never windowed end-pictures, which ride the
  wall-clock frame clock (that is why the goldens hash only the
  windowless rest shot).
- `crates/ll_game/tests/level_seam.rs` deliberately uses the windowless
  rest shot: loading the level IS its question, and a window would add
  only flakiness. `crates/ll_game/tests/animals_off.rs` runs the same
  door with `--sim` added for the same reason — its question is the
  launch word's effect on the build, and a window would add only
  flakiness. (`--sim` alone is NOT that door: with no `--shot` the run
  opens a window and waits for input, which is why the pair is spelled
  `--shot … --sim N` there.) Pure unit tests use `Game::empty` and
  never open one.

**The scope of the one-window guard.** The `GAME_RUN` mutex is
process-local: it guarantees one window at a time *inside one test
binary*. That is sufficient today only because `opening_flow.rs` is the
only windowed test binary — `level_seam.rs` runs the windowless
`--shot`, and `ll_render/tests/offscreen.rs` wants a GPU adapter but
opens no window — **and** because plain `cargo test` runs test binaries
one at a time. Neither fact is a contract for the next tool: nextest,
an IDE runner, or a second windowed test binary runs test binaries in
parallel, and the one-window rule then breaks silently — the flakiness
arrives as unexplained reds, not as a guard that refused. A windowed
test binary must therefore not lean on `GAME_RUN` alone: the guard has
to cross processes, and every windowed run must take it. So it does
not: through the shared harness every windowed run also claims a
lockfile under `target/` (`ll-game-windowed-test.lock`) —
create-new is the claim, the file names the holding PID, and a PID
whose `/proc` entry is gone is reclaimed, so a killed or crashed run
cannot lock the suite out forever. The windowless legs claim nothing:
the `--shot` legs of `level_seam.rs`, `ll_render`'s offscreen tests
and arguments refused before a window opens — no window, no lock.

### Input roots — where a test's input is

A test that reads the original game's bytes resolves them in one order,
and it is the order `ll-cook` uses (`--originals`, then `--data`, then
`--reference`) and `scripts/accept.sh` follows:

1. **what this repository carries** — `data/original/` for the level
   records and the two HD twins vendored there (`ll-cook extract` wrote
   them, and `docs/provenance.md` holds their SHA-256s), and
   `assets_cooked/…` for what a cooked bundle carries verbatim (a chapter
   film is byte-identical to the disc's `.IS` by the verbatim-or-baked
   law in `docs/asset-pipeline.md`, so reading it from the bundle is
   reading the original by the shorter path). A carried input that is
   missing is a broken checkout, not a missing disc: the helper asserts
   and says where its provenance is written.
   The CD's own containers (`ETAPY`, `ANIMACJE`, `SOUND`) and the three
   boot films are **not carried**: since 2026-12-01 they are gitignored
   and out of the history, so this step is "a local copy under `data/`,
   if someone put one there", and a test treats a missing one as step 2
   or 3, never as a broken checkout.
   A **fixture** is the third kind of carried input: a byte slice of an
   original, committed under the consuming crate's `tests/fixtures/` so a
   format's contract holds on a machine that has no copy of the game.
   What keeps a fixture a slice and not a fake is its record:
   `ll-cook extract --slice` writes `FIXTURES.ron` beside it — the
   container's SHA-256, and for each slice the record path, its absolute
   offset and length in the original, and the slice's own SHA-256 — and
   `crates/ll_cook/tests/fixtures_are_slices.rs` re-derives every
   recorded slice from the original whenever one is on disk, comparing
   bytes and hashes. The limit is part of the rule: a fixture proves the
   contract for **those bytes and no others**, so a pin moved onto one
   says what the slice covers, and the whole-container pins (a container's
   index, a 2240×700 layer, the sound archive's 269 WAVs) keep asking
   for the disc and announcing the skip.
2. **the tree named by `$LL_CD`** — the original game's install, by
   that variable and by no path written into this repository. It answers
   what is not carried here (the CD's containers, the films of a level
   whose bundle does not exist yet) and lets a carried copy be
   re-verified against real media.
3. **not present** — the test prints `skip: <what> is not there, and
   why` and passes. Silence is the forbidden outcome: a test that goes
   quiet is a pin that stopped pinning. The message goes to the test's
   captured output, so `cargo test -- --nocapture` (or a failing run) is
   where it is read — the same way the display-skip announcements of
   §Windowed test conventions have always been read.

The helpers live in each crate's `tests/common/mod.rs` (`repo_root`,
`carried`, `ll_cd`, `data_root`, `boot_root`, `input`, `reference_root`,
`disc_file`, `fixture` — `boot_root` and `data_root` are `ll_game`'s and `ll_cook`'s
where each has the shape its own runs need): a test binary is not a
library, so one crate cannot read another's module, and the copies hold
the same three steps. What must not drift is the order above — that is
this section's job, not theirs.

The first consequence, measured on a fresh clone on 2026-12-01: the
record-level pins are **unconditional**. `data/original/` is 2.2 MB of
tracked bytes, so the level-descriptor pin, the `.PLT`/`.PAL`/`.MOV` and
belt pins, the sound-list pin and the chapter-film decode pins (which
read the bundle's verbatim copies) run on a clone with no disc anywhere.

The second, measured the same day on the current tree with the six local
copies moved out of `data/` and `$LL_CD` unset: `cargo test --workspace` is
green — at the same 398 tests as with the copies in place, because a fixture
turns a skip into a run — and what needs the CD's own containers says so; the
announcements are counted from `--nocapture` runs of the named binaries, not
from the suite's own output, which keeps them quiet unless a test fails.
19 of them: 7 in `ll_format/zaria` (ZARIA.01's layer table, its
2240×700 world, the `PLAN3.PCX` backdrop, the lion leaf's 27 records, the
sound archive's 269 WAVs and the level's sound list, and the carried
descriptor re-checked against `LEVELDES`), 9 in the cook's end-to-end
suite, 2 in `ll_format/is` (the two boot films, whose pins assert
whole-file totals), and 1 in `level_seam`. The fixture guard adds two
lines per container it cannot read — the missing input, then that its
slices are being checked against their own recorded length and hash, the
weaker claim — rather than re-deriving them from the original. The four
fixture-backed pins (the walk cycle, the two row dialects, the module
render) announce nothing: they run. On the same tree one commit earlier
the same command announced 22, three of them those very pins. With the
copies in `data/`, or with `$LL_CD` named, nothing is skipped. Either way
the suite says which case it is in.

Count an announcement per message, not per line: a `--nocapture` run
writes a test's own output onto the harness's `test <name> …` line, so
`grep -o 'skip:'` finds them and `grep '^skip:'` misses most.

## Where tests live

- A unit test lives **inside the module it tests**: `#[cfg(test)] mod
  tests` at the foot of the source file, `use super::*` seeing private
  items. That privacy is the point — the pins that matter here are
  exact tick and float values of engine internals, and an external
  test would trade that privacy for a wider `pub` surface nobody
  owns. `crates/*/tests/` stays the process boundary: the flow and
  characterization scenarios that drive the built binary
   (§Windowed test conventions). An end-to-end file past ~1k lines
   splits the same way by subject — sibling binaries under `tests/`,
   one subject each — with the shared run harness in a
   `tests/common` submodule every binary reads (the 2026-12-16
   `cook_e2e` split, dated JOURNAL entry).
- Size decides the first move, not taste: an inline test module over
  ~600 lines becomes a submodule file — `#[cfg(test)] mod tests;` in
  the module, the body in `<module>/tests.rs`. The moved file is the
  **same module**: `use super::*` still sees the same private items,
  so the move is pure — identical names, counts and output is the
  check. A module that owns more than one law then mirrors the
  source's shape: `tests/` with one child file per group of laws and
  the shared fixtures at the tests-module root — `lion/tests/` was
  the first, and the 2026-12-16 size payments (present, sound,
  level_build, screens, level_screens) made the directory the
  standing spelling for every multi-law module. Never `#[path]` —
  the default layout is the convention.
- Test function names are citable API: docs, code comments and
  JOURNAL entries quote them. A rename is a `docs`+`test` commit that
  fixes every citation of the old name too.
- **An `#[ignore]` is either a probe door or a debt.** The ignored tests
  in `crates/ll_game/src/gadgets/tests/probes.rs` are the probe door: a
  probe answers "what is the number today", so it prints and cannot fail,
  and the pins beside it are what refuse when the number moves — its
  module header names the door and the pins. Such a test is `#[ignore]`d
  so a normal run does not read as a printout, and the door must stay
  open: a probe that panics is a broken probe, and the suite will not say
  so. Ask it: `cargo test -q -p ll_game --lib gadgets::tests::probes --
  --ignored --nocapture` (asked 2026-12-05: all seven run green in
  0.02 s — every ignored test in this repository is under that one
  header). An `#[ignore]` with no such header is a test that stopped
  being run: fix it or delete it, do not leave it.

## Running a scenario

A scenario is `--script` (see the DSL below), aimed with `--spawn` at the
mechanism under test instead of replaying the level opening.

### Watch the opening catapult throw

The lion's presence arms and throws the catapult; the fling unrolls the
opening ladder. This is the accepted route (it is also the `opening-cat`
anchor):

```sh
RUST_LOG=info cargo run -p ll_game -q -- --mute \
    --spawn "320,560" --steps 1200 --script "i4,a1.5,u2.0"
```

Expect, among the level's load lines:

```text
gadget katapult triggered
catapult fling at (320,607)
gadget drabinka triggered
```

### Reach the first rung in one command

On ZARIA.01 the route to the first rung runs through the catapult;
`--climbs-down` starts the level at the state its own trigger reaches, so
the mechanism is checkable like every other part of it:

```sh
RUST_LOG=info cargo run -p ll_game -q -- --mute --climbs-down \
    --spawn "185,600" --steps 600 --script "i0.2,u1.5"
```

Expect `--climbs-down: 3 ladder/rope let down at start`, then
`lion gripping the ladder at (185,636) at 45 px/s`.

### Climb the authored palm-crown chain

Every palm crown is one-way ground and the crowns overlap in x, so the
chain is climbed with straight-up held jumps at the overlap. Each command
stands on the previous crown; the end of a hop is read from the last
debug state line (shown for the first one):

```sh
# rock edge -> crown 475: the last state line reads x=838.0 y=475.0 action=Idle
RUST_LOG=ll_game=debug cargo run -p ll_game -q -- \
    --spawn "838,549" --script "i0.3,j0.6,i1.0"
```

```text
frame 236: lion x=838.0 y=475.0 vy=0 action=Idle frame=2
```

```sh
# crown 475 -> crown 380: ends x=895.0 y=380.0 (the crowns count the
# coconuts the lion passes: "collected coconut …")
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "895,475" --script "i0.3,j0.55,i1.0"
# crown 380 -> crown 320: ends x=935.0 y=320.0
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "935,380" --script "i0.2,j0.45,i1.0"
```

Every hop answers `gadget palma triggered` — the crown taking his weight.

### Ask the lake what it answers

A hop that falls short lands on the mid-lake stone — from the rising
shore ledge the arc reaches the stone, and the lion ends grounded on it:

```sh
RUST_LOG=ll_game=debug cargo run -p ll_game -q -- \
    --spawn "1000,600" --script "i0.3,w0.3,j0.9,i0.8"
# last state line: x=1163.1 y=657.1 vy=0 action=Idle — the stone is a step
```

The max-arc hop overshoots the stone into the water. What answers it is
the LEVEL'S water, not a hole in the world — the column, the walk-out
record (`A_WYJSCIE`), and the near bank:

```sh
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "1040,600" --script "i0.3,w0.12,j1.5,i0.4"
```

```text
the lion goes into the water at (1175,538) facing Right, down the column to the pool at y=608: energy 90
A_WYJSCIE's exit (1020,692) has no ground at its own x: standing on the authored bank at (984,686)
A_WYJSCIE ends after its 291 rows: the lion is at (984,686), 0 px above the ground it can find
```

### Take the level's first big hop

The ~128 px rise off the shore onto the rock terrace `(782,555)-(843,549)`
is the one that floors the jump height. It lands mid-terrace:

```sh
RUST_LOG=ll_game=debug cargo run -p ll_game -q -- \
    --spawn "700,640" --script "i0.3,w0.2,j0.7,i0.5"
# last state line: x=824.6 y=550.8 vy=0 action=Idle — grounded, mid-terrace
```

### Watch the level's end from one command

The last vulture sits at (2120,200) in scope of a `--spawn` right under
it. The plain scenario is timing-critical — its bites stun the lion and a
stunned lion swallows the next press — so `--under armor` makes the check
what it is meant to be: the armor keeps the blows off him, no press is
lost, and its touch ends an animal that reaches him. `--films-always` is
what lets a measured run see the end's film at all:

```sh
timeout 240 env RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "2200,250" --frames 900 \
    --script "i0.3,a0.4,x,i2,x,i2,x,i2,x" --under armor --films-always
```

```text
the lion starts the level under the predator's armor (7.0 s)
the lion's armor ends the sep2 at (2120,258): it reached him
the lion has beaten the level's last sep2: it takes him and flies away
the film zaria1 starts: 243 presentations over 27.8 s of film
…
the level's end has played: the game asks the catalog for the next
the game's menu: ZARIA.01
```

The end hands the window to the menu, and the menu waits for a key — a
framed run does not exit by itself, so the recipe carries its own wall
bound: the exit code `124` from `timeout` is the expected end of this
one. `RUST_LOG=ll_game=debug` walks the departure through
`action=Departure` while he stands at (2208,290) the whole time — a body
being carried does not walk.

### Take a whole-world still with no window

`--shot` renders one full-world still (all layers, every placed object at
its rest frame, lion at spawn) and exits — no window at all, so it runs
anywhere; a world wider than the card's 2D-texture ceiling draws as
tiles and stitches to one image, pixels unmoved (docs/rendering-and-camera.md
§A whole-world picture is ONE image, whatever the card). The `wrote`
line names the file and the width it framed:

```sh
RUST_LOG=info cargo run -p ll_game -q -- --shot /tmp/opencode/level.png
# wrote /tmp/opencode/level.png/2240
```

`--sim S` advances the creature simulation S seconds on the fixed step
first, so movement, terrain landing and bounds are verified headless:

```sh
RUST_LOG=info cargo run -p ll_game -q -- --shot /tmp/opencode/live.png --sim 12
```

### Frame the whole level, and a window of another shape

`--world-view` frames the WHOLE level at its own proportions (a run
parameter, never the default); `--window` asks for a window of another
shape — the picture is 16:9 whatever the window's shape, taking black
margin, and with `--shot` the saved frame is the WHOLE window, margin
included. The window manager may keep slightly less than asked; the
`wrote` line answers what the run actually framed:

```sh
RUST_LOG=info cargo run -p ll_game -q -- --world-view --window 1920,1080 \
    --steps 200 --script "i1" --mute --shot /tmp/opencode/world.png
# wrote /tmp/opencode/world.png/1919
RUST_LOG=info cargo run -p ll_game -q -- --window 1000,1000 \
    --spawn "1150,660" --steps 400 --script "a1" --mute --shot /tmp/opencode/box.png
# wrote /tmp/opencode/box.png/1000 — the 1000×1000 window, the picture
# inside it at its right proportions, the margin part of the frame
```

### Measure the camera with two stills

The same scenario run twice, one held key apart: cross-correlating the
two pictures answers how far the view moved. Look first, then run:

```sh
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "360,385" --steps 200 --script "i0.5,d1.2" --shot /tmp/opencode/cam-dn.png
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "360,385" --steps 200 --script "i0.5,i0.8" --shot /tmp/opencode/cam-flat.png
```

Held up against the flat-frame control the down-pan is what the camera's
lead reaches; from the level's floor the same test with `u1.2` pans the
other way and `d1.2` matches the control at shift 0 — the clamp. One
second of running, aimed either way, measures the speed law's lead:

```sh
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "700,600" --steps 120 --script "w1.0" --shot /tmp/opencode/run-r.png
RUST_LOG=info cargo run -p ll_game -q -- \
    --spawn "1000,600" --steps 120 --script "a1.0" --shot /tmp/opencode/run-l.png
```

The view sits further along the way he is going and is still travelling
when the step target is reached — the rest of the room arrives over the
next second, which is the point of the speed law.

## The `--script` DSL (reference)

`--script` feeds the engine the same `StepInput` the keyboard feeds
(`crates/ll_game/src/inputs.rs`), so live behaviour is reproducible from
the command line instead of only by hand. Grammar: comma-separated
`verb<seconds>` steps; surrounding spaces and empty steps are ignored.

```text
w<s>  walk right, held <s>
a<s>  walk left, held <s>
W<s>  hold the right key <s> WITHOUT walking, and press the tool at the
      step's start — a player stopping to set a blow keeps his arrow
      down and the pose answers the key, not a step
A<s>  the same, left
i<s>  idle <s>
j<s>  jump: press at the step's start, hold the key <s> (a short <s>
      taps a low hop). A `j` step inherits the previous step's running
      direction and its climb keys: `u2,j0.5` is Space pressed while Up
      is still held — the hop off a rung
u<s>  hold up (ladder & rope climbing) <s>
d<s>  hold down (climbing) <s>
e<s>  cycle equipment: one press at the step's start
x<s>  the held tool: one press at the step's start AND the key kept
      down through the step — an attack chain keeps raising while it
      is held (a short <s> is one blow)
t<s>  the throw: one press at the step's start, nothing held — the
      gesture it raises has rows of its own, so holding the key asks
      for one gesture, not a longer one
```

- Durations are seconds. Defaults with no number: 1 s (movement, idle,
  hold), 0.4 s (jump), 0.2 s (equipment, tool, throw). Out of range
  (0.01…60 s) is a parse error.
- An unknown verb or a bad duration aborts the startup with
  `--script: unknown action 'q' in 'q2'`-style words; an empty script is
  an error.
- The run exits at the scenario's end plus a 2 s settle, counted on the
  fixed step. `--steps`, when given, replaces that stop.
- Durations become physics ticks (`round(secs / 120)`), so a scenario is
  step-exact; this is what a frame-accurate check like
  `--steps 95 … --shot pop.png` needs.

## Harness flags (reference)

The truth is `Args` in `crates/ll_game/src/config.rs`; flags marked
*hidden* are hidden from `--help` but real and documented here. Underscores
in a field name become dashes (`dry_falls` → `--dry-falls`). Precedence
for anything a `--config` file can also name: code default → file → flag.
The game's properties run the same order one layer further — code default
→ the global properties file `config/game.ron` → the loaded level's
section of `config/levels.ron` (keyed by slug) → `--tune` — and the name
table, the kinds, and what no layer may reach (a value the level's own
cooked manifest states) are `crates/ll_game/src/tunables.rs`.
The code of the measurement path itself — the step a run stops ON
(`sim_target` and the scenario settle), the windowless `--shot` still,
and the run's exit condition (`done`) — lives in
`crates/ll_game/src/harness.rs`.

### The level and the launch

| Flag | Default | Description |
| --- | --- | --- |
| `--level SLUG` | catalog default | Which registered level to run, by the slug in `config/catalog.ron` (the shipped catalog's default is `zaria-01`). An unregistered slug is refused out loud, naming the slugs the catalog does have, before any window opens. |
| `--assets DIR` | — | A cooked level bundle directory, raw: registered or not — the harness's door. Wins over `--level` and over the catalog's default. |
| `--data DIR` *(hidden)* | `data` | The game's own source-data directory, where the boot-screen films (`LOGO.IS`, `INTRO_P.IS`, `PRAWA.IS`) stand as raw films; they belong to the game, not to a level bundle. Pointed at an empty directory, the launch runs with no boot screens. |
| `--config PATH` | — | A launch config file in RON. Every section optional; an unknown name is refused, not guessed past. Names the window, zoom, audio, HUD scale, title/ending beats, and key rebindings by action name. |
| `--tune NAME=VALUE` | — | Tune one game property for this run — repeatable. The names and their kinds are the one table in `crates/ll_game/src/tunables.rs`; an unknown name, or a value of the kind the name does not take, stops the launch with its own words. A flag sits ABOVE both properties files (the order above); a level's authored law — its death line, its water pace — is not a property and tunes nowhere but in its own cooked manifest. |

### Measurement and stills

| Flag | Default | Description |
| --- | --- | --- |
| `--frames N` | — | Exit after N presented frames. A wall-clock bound — the presented frames come from the window — not a simulation pin, and the one measurement that keeps the wall clock of the frame loop (§The rules). A bounded run stays bounded: it walks its own chain and exits, never opening a menu that outlives its bound. |
| `--steps N` | — | Exit after exactly N physics steps of the fixed 120 Hz step. The one that pins the simulation; wins over a `--script`'s own end and is the step the run stops on. Fed the measurement clock, so it costs the machine's time and not the scenario's (§The rules). |
| `--shot PATH` | — | Render one full-world still (every layer, every placed object at its rest frame, the lion at spawn) to a PNG and exit — no window. With a windowed run it saves the final frame; with `--window` that is the WHOLE window, margin included. Answers with `wrote <path>/<width>`. |
| `--sim S` | `0.0` | With `--shot`: advance the creature simulation S seconds on the fixed step before capturing — movement, terrain landing and bounds checked headless. |

### Simulation & scenario overrides

| Flag | Default | Description |
| --- | --- | --- |
| `--headless` | off | Run fixed 120 Hz simulation purely on CPU with no window, GPU, or audio backend; requires `--steps` or `--script` and cannot be combined with `--shot`. |
| `--trace-every N` | off | With `--headless`: print a compact telemetry line every `N` physics steps (`pos`, `action`, `energy`, `lives`, `item`). |
| `--script DSL` | — | Scripted input scenario — see the DSL section. Exits on the scenario plus a 2 s settle; combine with `--shot` to save the final frame. |
| `--spawn X,Y` | level spawn | Start the lion at a world position (feet at y) so scenarios begin directly at the mechanism under test. |
| `--aboard X,Y` | — | Start aboard the level's balloon at `(X, Y)` (feet at y) via `Lion::open_ride_in_air`; conflicts with `--spawn`. |
| `--give ITEM,…` | none | Comma-separated starting items: `machete`, `packa`, `pickaxe`, `stick`, `watering_can`, `coconut`, `reins`. Adds items to inventory without switching the active slot (press `e` in scripts to select). |
| `--power EFFECT` | random draw | Fix what question-mark boxes grant: `health`, `life`, `invisibility`/`invisible`, `armor`/`invincibility`, `inverted`/`invert`/`controls`/`inversion`. |
| `--under EFFECT` (`--start-effect`) | — | Start the level with an active timed effect (7.0 s) using the same effect names as `--power`. |
| `--seed SEED` | random | Deterministic RNG seed for question-mark box draws (harnesses pass `--seed 0`). |
| `--energy ENERGY` | level's (100) | Starting energy (`0..=100`). |
| `--lives N` | level's (5) | Starting life count (capped at 9 for extra-life pickups). |
| `--films-always` *(hidden)* | off | Keep title/ending film beats active even during `--script`/`--steps` runs. |

### Level starting state

| Flag | Default | Description |
| --- | --- | --- |
| `--dry-falls [true\|false]` | level's | Start with all waterfalls already closed (or pass `false` to override `manifest.gameplay.dry_falls`). |
| `--climbs-down [true\|false]` | level's | Start with ladders and ropes already extended (or pass `false` to override level default). |
| `--easy [true\|false]` | level's | Toggle easy difficulty (doubles question-mark box `count=`). |
| `--water-speed PX` | level's | Override waterfall flow speed in px/s without recompiling. |

### Display, debug overlays & audio

| Flag | Default | Description |
| --- | --- | --- |
| `--zoom F` | 2.0 | Initial zoom — screen pixels per world pixel (must be `> 0`). |
| `--ground` (`--show-ground`) | off | Start with the ground-polyline overlay visible (`G` toggles live). |
| `--hitboxes` (`--show-hitboxes`) | off | Draw 1px debug wireframe boxes around the lion, living creatures, trigger/water regions, walls, and ceilings (windowed and `--shot`). |
| `--no-bg` (`--hide-bg`, `--no-backdrop`) | off | Hide background parallax planes and decorative backdrop, and draw the ground as solid lines (`B` toggles live). |
| `--no-fg` (`--hide-fg`) | off | Hide foreground parallax planes painted in front of actors (e.g. ENA.03's near coral) while keeping background layers visible. |
| `--no-hud` (`--hide-hud`) | off | Hide the HUD belt overlay (energy head, lives, item slot) for clean screenshots or bottom-edge inspection. |
| `--no-decor` (`--hide-decor`) | off | Hide decorative painted-only scenery objects independently of `--no-bg`. |
| `--no-creatures` (`--no-enemies`) | off | Omit all creatures from the run (none drawn, moving, attacking, or throwing). Logs omitted count. |
| `--no-hazards` | off | Disable environmental hazards (volcanoes, lava vents, storm lightning, chain-hung anchors, ceiling drips) while keeping level geometry and gadgets intact. Logs counts disabled. |
| `--god` (`--invincible`) | off | Make the lion immune to damage and life loss; falling below `death_line` respawns at the active checkpoint without spending a life. |
| `--time-scale F` | 1.0 | Playback speed multiplier for windowed inspection (e.g. `0.25` slow-mo, `2.0` fast-forward); fixed `120 Hz` step determinism is unchanged. |
| `--list-tunables` | off | Print every valid `--tune NAME=VALUE` property name and type (`float` or `ticks`) and exit. |
| `--world-view` | off | Frame the whole level at its own aspect ratio inside the window. |
| `--window WxH` | 1280×720 | Initial window size (`W,H` or `WxH`, minimum 64×64). `F11` toggles fullscreen live. |
| `--auto-walk` *(hidden)* | off | Debug: synthesize continuous walking right without keyboard input. |
| `--mute` | off | Disable sound effects and music without affecting deterministic simulation timing. |

## Goldens and accept recipes

### Check the pinned words and picture

```sh
./scripts/golden.sh check
```

```text
ok opening-cat
ok opening-climb
ok opening-rest
all golden anchors checked
```

What is pinned, and what can be:

- A windowed `--steps` measurement is deterministic in the SIMULATION, so
  its engine log is the anchor — its end-shot is not: plane scenery and
  backdrop drift ride the wall-clock frame clock, so their animation
  phase at step N is not. Only `ll_game`'s own lines are kept (the
  prefix and timestamp come off; wgpu and ll_render lines never enter).
- The windowless `--shot` IS the level's opening picture — every layer
  and placement at its rest frame — so it is hashed whole
  (`scripts/golden/opening-rest.sha256`).
- Every anchored run goes through `--seed 0`, and the run's `wrote` line
  (it names the machine's temp dir) is dropped before comparing.

A `feat`/`fix` that changes behaviour on purpose re-records the anchor —
`./scripts/golden.sh record` — and says so in its commit body.

### Accept a level

The per-level bar (docs/roadmap/v0.3-0.9.md): clean cook, a `--script` route,
window-verified feel. The harness runs the first two; the third is
reminded, never run:

```sh
./scripts/accept.sh check            # every recipe under scripts/recipes/
./scripts/accept.sh check zaria-01   # one level
```

```text
== accept zaria-01 ==
clean cook: ZARIA.01 (containers from data, records from data/original; with $LL_CD unset the films cannot be carried, and the cook said so)
ok opening-cat
ok opening-climb
ok opening-rest
window-verified feel stays human: cargo run -q -p ll_game -- --level zaria-01  # play it: menu to its end
…
all accept recipes checkd
```

How the cook half is judged: the level is cooked into a temp dir with
`RUST_LOG=warn`, so every line the cook emits is a record it looked for
and did not find — any line starting with `[` fails the bar, and the run
must finish with its `cooked ` line. Its inputs are §Input roots' order:
the level's records from `data/original/`, the CD's containers from the
local copy under `data/` or, where there is none, from `$LL_CD/LEO`. Two
gaps are named, not hidden: with no containers anywhere the cook leg announces
its skip and the rest of the recipe still runs against the shipped
bundle (that is the state of a clone with no disc named — since
2026-12-01 the
originals are gitignored, so a clone has no `data/`); and with no disc
named the level's films cannot be carried, so the two `carries no film`
warns are allowed — the films are the single input this repository does
not carry as an input (`docs/asset-pipeline.md`) — and the harness says
so in its own line. A successful cook leaves the bundle for routes that
run against it; a recipe names it as `$COOKED_BUNDLE` (the harness
substitutes it literally). `$LL_CD` is the original game's tree, named by
that variable and by no path in the script. `needs_bundle=1` marks the
recipes whose routes run against that cooked bundle; their skip line is
only heard when the cook itself could not run at all.

### Add a level's recipe

A level is its data + one entry in `config/catalog.ron` + its
`scripts/recipes/<slug>.sh` — no `ll_game` changes (pinned by
`crates/ll_game/tests/level_seam.rs`, which cooks ENA2, adds one
catalog line, and runs the real binary from the staged tree — since
2026-12-03 its first subject ZARIA.02 is accepted and listed, and the
law needs a level the catalog has not listed; the stand-in has moved
three times, RAN.01 from 2026-12-03, ENA.03 since RAN.01's own acceptance
on 2026-12-07, and ENA2 since ENA.03's on 2026-12-12, exactly as that
test's header says it must). A recipe is
plain data:

```sh
cook_level="ZARIA.02"
needs_bundle=1
log_routes=(
    'zaria-02-open|--mute --assets $COOKED_BUNDLE --spawn 50,550 --steps 300 --script i1,w2'
    'zaria-02-exit|--mute --assets $COOKED_BUNDLE --spawn 1900,550 --steps 4000 --script w0.6,x0.5,...,x0.5,i12'
    'zaria-02-climb|--mute --assets $COOKED_BUNDLE --climbs-down --spawn 300,380 --steps 700 --script i0.2,a0.7,u4.0'
)
shot_routes=(
    'zaria-02-rest|--mute --assets $COOKED_BUNDLE'
)
feel_cmd="cargo run -q -p ll_game -- --level zaria-02  # play it; the map's second arrow; the crocodile ends the level by its own word"
```

An accepted level's routes run to its END, not just its opening: the
exit route above fights the level's last animal, and the run lets go
of the window on that animal's death-row word (§The end of the level
in `docs/gameplay-mechanics.md` — the `GEN AC_XCHG_LEVEL` door; a
measured run frames no film, so it ends at the word). Which door the
route reaches is the level's records' business, never the recipe's: a
level that states no ending at all is ended by the far face of its own
world, and `ran-01-exit` (2026-12-07) stands on that level's last
ground strip and walks onto it, the anchor keeping the far-face word and
"the level's end has played" — with `--no-creatures` on it as a word
about this route, not about the level: the level's east end DOES carry
its flock (the east strip its own records authored ends at
x=28 600, inside the clamped arena view), but since the twentieth word's
stream none of it stands at ground height waiting for a walker — the
bird that stood at (28 600,359) in the eighteenth word's record was the
"all birds stay in place" picture the eighth word refused (Pass R) — and
the walk reaches the face unopposed. The flock's meets at that end are
anchored in the air, by `ran-01-ride-edge`. The `...` in
the script is elision for this page only — the shipped file spells
every step. A mechanic the level's other routes never reach is not
accepted, so a route is added when one appears: `zaria-02-climb` is
the climb of the ladder at (180,245) up to the SEP's ledge, added
2026-12-04 when the climb-out at the top of a climb became a law
(§The climb in `docs/gameplay-mechanics.md`), and `ran-01-ride` is the
crown, the balloon and the landing that same day — the first route in
this repository that flies. When a stage's mechanic is in the MIDDLE of a
level its routes already cross, no new route is written: the twelfth
word's boss stage (Pass J, 2026-12-08) is carried by three of this
level's existing routes — `ran-01-ride` on foot, end to end, `ran-01-sky`
met by the ride the level opens, `ran-01-ride-edge` on foot and then the
whole width in the air — and their anchors, re-recorded, are the record
of it. `ran-01-sky` (2026-12-07) is the other half
of that level's sky: the ride the LEVEL opens, flown on idle keys from
its own balloon line to the first crown, which is the only witness of
stage one and of the meet the balloon asks (`combat::answer_the_balloon_-
meet`) — nothing on the ground reaches either (§The balloon ride runs as
the chain of states the lion wrote in `docs/engine-conventions.md`). Its
last key is half a second of held UP — half of what it was before the
engine paid a held vertical key the named `lion::RIDE_VERTICAL_BOOST_PX`,
and the same sky either way — and what it reaches is the other half
of the volcano law: the ride climbs into the volcano band and flies
through it, paying the eruptions their authored 33 at the moment each
machine's own chain shows a column, and the anchor keeps four of those
burns, one machine paying twice because its own rows
came round again, the record's chain being the interval and not any
timer of this engine's (§THE LEVEL'S VOLCANOES RUN THE STATE CHAINS
THEIR OWN RECORDS WRITE). Re-measured the same day the level's stages
were separated by their own records (roadmap Pass E), again that day
when the volcano cycle law replaced the standing-face one, again
when the flock became a drawn stream (roadmap Pass F), and again the
same day that stream's ninth word set its numbers (Pass G), and again
when its tenth word made the count of a strip the engine's number
(Pass H), and again when its twelfth word stopped that ride in the boss's
arena and its thirteenth moved that arena from a distance to the plate the
level drew (Passes J and K, 2026-12-08), and again when its twentieth
word re-shared the flock's models over all its strips, bounded its lines
inside the level's sky and thinned the stream back toward the tenth
word's own number (Pass R, 2026-12-08), and again when its twenty-second
word moved the orzel's wait out of the picture and re-armed a beaten
eagle to its hunt rather than a level line (Pass T, 2026-12-08), again
when its twenty-fifth word settled every hunt entering at the picture's
BOTTOM corner — the corner draw that had halved the entries over the
years went, and with it one random per pass, and the meets sit where the
climbing passes put them (Pass W, 2026-12-08) — and again at the
twenty-sixth, when "birds are bit to fast" brought the stream's speed to
120 px/s and every meet moved a little west (Pass X, 2026-12-08), and
again at the twenty-seventh and twenty-eighth, when a held vertical key
became worth the named `lion::RIDE_VERTICAL_BOOST_PX` and the rider's top
became the sky the level frames for its own birds (Pass Y, 2026-12-08) —
the script was re-authored by that law, every vertical hold at or past the
length where the state's own `F=1000` reaches its `T=90` cap halved, and
the line it flies now runs the top of the band: the flight to
that crown pays 41
meets of the flock — 12 at the west members' authored 20 and 29 at the
east members' authored 15, both tiers still flying this sky, 675 of the
shell that level's section states (2 400 that day; 1 357 since the word
of 2026-12-11 at docs/gameplay-mechanics.md §Boxes and powers) — while
50 of those birds are ENDED by the
meet, and those two counts together are
animation after hit", 2026-12-08): the day before, the same route ended
ten birds and paid 77 blows, because the meet's one id
(`combat::BALLOON_MEET`) was remembered by a bird the stream had sent
back in, and a bird that had died once paid for the rest of the level and
never died again (`Creature::come_back_into_the_flock`). Its birds arrive
on drawn waits through the view's right edge on drawn flight lines, five
of a strip — every model of the flock over every strip of its flock,
inside a 40 px bird-free band at the level's own top and bottom — rather
than the five bodies the level listed, the last of the stage's met at
x=12 063, nothing of the flock east of x=12 250, the line
`ptaki.des` ends that member's strip at, and the crossing of the band's
WEST half — TWICE, see its tail legs below — after it spends 264 more: eight
burns of the class's authored 33, in the order (12 930), (13 105), (13 290),
(13 605), then that same ground again at (13 605), (13 290) twice and
(13 605), then (14 175). The first two of those machines stand in front of
the crown where the
level's drive now ends, and they are paid because this route crosses that
ground on its own player's
forward key (`lion::ride_fly` takes the drift from a ride no key holds —
the thirty-seventh word, and this route's tail is `w6,u0.4,i3,a5,w9,i6` for
exactly that); the repeats are that route's own `a5` leg backing west over
columns it had already crossed, and each of them is the ONE ERUPTION BURNS
ONCE law answering — a column that already burned this balloon is quiet until
its own chain shows the column again; the columns that pay nothing are ones whose chains were not showing a
column as this ride crossed them. The west crown at (12 760,200) is out
of THAT flock line: a ride flown at the framed edge passes above it, and the
checkpoint it marks is anchored by the route that stands the lion on the
level's own plate instead. That same crown is where the LEVEL's own drive
ends: it hangs 170 px before its first volcano machine (x=12 760,
read into `World::free_flight_from`), and the drive comes back at the crown
it hangs past that band (x=16 100, `World::driven_again_from` — both
lines from `level_records::the_lava_bands_two_lines`, pinned off the shipped
bundle by
`world::level_records::tests::the_volcano_band_is_fenced_by_the_crowns_at_its_ends`):
between the two nothing-held asks the ride nothing and
the picture has only the balloon to follow, and that picture is told to hold
its ground (`follow::FollowCam::keep_his_ground`): its left edge may stand
still or run east and never runs back west over ground the ride has crossed
(the thirty-fifth word, 2026-12-08: "next auto camera move should back after
end of vulcanos with lava (vulcanos after boss fight)", "camera that
following character shouldnt allow move camera back"; and the same sitting's
next two words moved the east line off the band's last column, x=15 575, to
the level's own landmark past the volcanoes — "in that point camera sould
stop moving automaticly", "precisly after first crown checkpoint after
vulcans auto scroll should back" — and the word after those moved the WEST
line off that band's first column, x=13 290, to the crown on its other side:
"it works in wrong place, to late, camera scroling now stop near to baloon
during vulcano eruption, should earlier, before checkpoint crown"
(2026-12-09). Those two lines are read ONE WAY — crossing the west crown puts
the ride in the player's hands and only the east crown hands it back, the
latch being in the one reading the ride and the view share
(`lion::Lion::stands_in_his_levels_lava`,
`lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_no_one`) — and
that is what this route's `a5` leg walks into the anchor for: it backs west and
NO `its drive takes this balloon again` line appears,
because an auto-scroll that restarted at the picture's left edge was the next
word's complaint ("when baloon touch left edge of screen autoscrolling seems
be enabled as long as long it touching it", 2026-12-09). Since the word of
2026-12-10 at that same edge ("when autoscroll is off shouldnt be possible go out
of map on left edge") the leg ENDS at that edge — held at x=13 513, 30/640 of the
frame inside it, by `follow::FollowCam::his_pictures_west_face` — so it no longer
runs west OVER the crown at x=12 760 the way these keys once did; measured at the
second that crown ends the drive, the face stands at x=12 768, 8 px east of it.
The one-way reading of the two crowns is unchanged and stays pinned whole by
`lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_no_one`. Its `u0.4,i3` pair
is the other half of that word ("i meaning when i stop pressing key baloon
moves up and down after press"): one press of UP, then nothing held, and the
balloon hangs at the height it climbed to on both axes
(`lion::tests::the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky`).
It goes no further
east under the player's own keys because the plate the level's own bird
stands on runs from x=14 450 to x=14 950, and the ride is brought to the
place the level stood its own crown on — `the level's own ground begins at
(14450,339) and its own sep_ran waits on that plate at (14800,237): the
ride is held at the beginning of that ground (14520) and its own word
lands him there`, the `KORONA` at (14 520,300) turning at the place it
stands as the balloon is brought down through it. Held, not merely stopped:
`lion::hold_his_ride_at_the_arena` keeps the balloon over his plate while
the level drives it and through its own landing chain (`A_START_LAD1` →
`A_LADOW`), and `Lion::ride_drive` says `None` from the moment the plate
answers the ride over it (the plate's west end, 14 450 — ahead of the
set-down line, so from there the picture has only the balloon to follow),
so the picture stops its own pace and follows the balloon from there. The stage
that opens is where the route ends: the lion's feet on that plate at
(14520,339) raise the bird's rest state's own `K_GEN1`, and he lets go of
his first body at the flight line the engine states (roadmap Pass K;
`docs/engine-conventions.md` §THE ARENA IS THE PLATE THE LEVEL LAID UNDER
HIS STONE). The band's east half, the crown that stage stands on and
the far face are `ran-01-ride-edge`'s to keep, and it keeps them after
running that stage on foot: four of the band's columns for 132 of a new
balloon's shell — the held forward key rides the drive plus the named
`RIDE_FORWARD_BOOST_PX`, and at that pace the crossing slips between the
eruptions — and five of the flock's birds for 85
more — three of the east members at their authored 15 and two at their
authored 20, every model flying every strip since the twentieth word, and
met on flown passes since the twenty-second: the
boosted flight outruns the drawn stream it once walked through, meeting
its first at x=16 377 and its last at x=27 202 —
near the strip's end, not at it, since at this pace the ride overtakes
the last entered bird before its corner line, and at the top of the sky it
now flies the lower of the stream's lines pass below it — arriving at the
face at (28 848,96) with 2 183 of shell and the end played. The opening two
seconds of the level's own route carry no bird — the shortest wait drawn
is two seconds, and the first bird this seed draws meets the ride at
x=665: a wait flown out, then an entry at the stream's speed, the ride
coming at it at its own 90. The route is not one
held key: the level's first layer is a wall for a ride, its own trees stop
the drive at x≈1 745 (the user's word the same day: "ride stops couse
blocks on tree and that is ok"), and the accepted script is the measured
line of up/down corrections that follows those ridges to the crown. The cloud wall that
used to end a life there takes nothing: those 184 pictures ride the
level's second plane, and the load says they are paint (§PAINTED SCENERY
TAKES NOTHING). Two routes came out of that same day, and they are why
this file says a recipe is data and not a fixed shape: `ran-01-guard`
walks the level's east end with its cast armed — until Pass R it was
where a flock meet ON FOOT was anchored (four birds stood the walk at
x=28 600, the line their records authored); the twentieth word's moving
sky seemed to end that — no stream bird stands at a strip's end for a
walker to meet — and the twenty-fifth word brought the meets back by
another road: every orzel now enters at the picture's BOTTOM corner and
climbs (Pass W), and at that edge the entries cross exactly at a
walker's height, met on passing, none of them standing (the eighth
word's "all birds stay in place" still refused). It pays five of those
meets on foot at x=28 600 — the authored 15 each, energy down to 25 —
and does not reach the far face inside the recipe's 900 steps; it is
fighting the flock the level put at its own edge. The level's own bird is not there
— he sits the rock his own picture draws at (14 800,237), in the middle
of his level's volcano band, and nothing at x=28 400 asks his stage to
open, which is why that route also carries the line saying its centre
crown has nothing to wait on (`--no-creatures` says so on its own line,
roadmap Pass J). Every RAN.01 anchor that arms the cast carries the load
lines that say where he sits, that his leaf writes ten states with a
rise on `K_GEN1` and a circle on `K_GEN2`, and that the crown at
(14 520,300) waits for that stage (roadmap Passes H, I and J; the
windowed photograph the sixth word's staging had is history); and
`ran-01-exit` keeps `--no-creatures`, for the reason its anchor says,
which is no longer that the level's birds make a gauntlet of its east end
(their authored strips end at x=28 600, the stream keeps them inside
them, and at the tenth word's density one of them is met there) but that
a route about `ran.blk` says its own word and nothing
else. A route's last key reaching a
law is why these files carry the whole script: the anchor is the argument.

THE NEGATIVE PAIR — ONE SCRIPT, ONE KEY, THE ANSWER AND THE REFUSAL.
`ena-03-gaps` and `ena-03-ride` (2026-12-12) stood as the same script
with one `d0.25` between them: the first held `foot_line` 439 at the mount's
mark — five px above the band its own `ZONE` rect draws, [444,512] — and
its anchor's point is what never says, the mount never answering and the
level's own `walls` record at x=5 170 holding the body at centre 5 138;
the second adds the quarter-second of the down key, and the mount
answers at (5 012,469) and the ride walks the level's own end. A
condition-level law — a meet that fires only for a body at the right
height carrying the right thing — is not accepted by the run that passes
it; both halves of that pair were anchored, and their scripts differed by
the one key the law is about. (That shape is the 2026-12-12 record: both
routes have since moved — the threading rewrite of 2026-12-13/14, then the
aim-then-drive form of the control order of 2026-12-16, docs/JOURNAL.md —
and what carries the pair now is the law where it is written, not a shared
script.) The same acceptance is also the first run
through the bar with NO `--tune` anywhere: ENA.03 is accepted at the
engine's default tunings and `config/levels.ron` carries no section for
it, so every 30 and 32 in its anchors is the authored number at face
value, and the plan's "works same like in zaria 1 and 2" is stated as
the state of the code, not asked of a file. The level's `feel_cmd` says
what that leaves human — the swim's weight and the gaps' fairness are
the window's, exactly as every earlier card left its feel.

A LIFE SPENT EAST OF ITS CROWN IS ANCHORED AT THAT CROWN. `ran-01-respawn` is the
word of 2026-12-11 as one route: the arena's stage, the chain that takes him
aboard, then the level's own volcano band until a life is spent there — and what
answers it is the anchor's point: `the turned crown asks his own record: A_MA_KORONE
puts it on and calls the balloon on his right` and `the inflation runs out and he is
aboard`, twice over, one life spent at the plate's own lava and one at the columns
at (15 115), (15 235) and (15 768). Before the fix that second death answered
nothing: the log stops at `the deflation is over`, the new life stands at x=15 734.8
in the lava, and the mark it was sent to is off the picture. This is the route that
separates the two readings of the band's view — a picture that holds its ground and
owes its body a west face is still bound to stand at the place the level's own
crown marked (docs/engine-conventions.md §THE PLACE THE LEVEL NAMED IS WHERE ITS
VIEW STANDS). Its 100 s of keys and 76 log lines are short on purpose: the whole
reported case is inside them.

Route arguments carry no quoted spaces — the DSL and the flags fit single
words. Routes share the golden anchors' mechanism and files
(`scripts/anchor.sh`, anchors under `scripts/golden/`): one set of pinned
words, one way of pinning them. The ZARIA.01 recipe reuses the
opening anchors as its accepted routes — the golden IS that level's
route.

### The size ratchet

The accept harness ends, like every other gate, with the guardrail over
the tree's own shape (GitHub CI — `.github/workflows/ci.yml` — runs
the same checks through `verify.sh --full`):

```sh
./scripts/size.sh check        # run from the gate; also standalone
./scripts/size.sh record       # after an intended growth, in the same commit
```

```text
size: 234 files within budget (largest file 2707 lines; largest function 312-NLOC, highest CCN 59, widest function 9-parameter, deepest nesting 6; largest 997 code lines with 0 file(s) over the law of 1000 in the over list; largest blob in HEAD 36502850 bytes under 41943040)
```

What it measures, per `.rs` under `crates/`: the file's line count
(`wc -l`), its largest function's NLOC and its CCN (`uvx lizard` 1.26.1,
pinned, offline from the local uv cache — the same instrument the audit
measurements use), and since 2026-12-15 two more columns: the widest
function signature and the deepest control nesting any function reaches
(`scripts/nesting.py`, reading the same function table for its ranges —
nesting counts if/else/for/while/loop/unsafe/const bodies, match arms,
closures and bare blocks, not struct literals or type braces; params
are counted as clippy counts them, since lizard's own PARAM field
counts the commas inside tuple types). Both are proxies, like the CCN
beside them — the ratchet is the law, not the number. `src/`, `tests/`
and `tests.rs` are covered alike: a 3,000-line test file is still a
file. If `uvx lizard` cannot run, the
script says so and fails — a guardrail that goes quiet is the failure
mode it exists to prevent.

The two new columns ratchet the AGENTS.md law for NEW code — at most
5 parameters, at most 3 nesting levels — without pretending to be it:
each recorded value is the debt standing at the last record (first
measured 2026-12-15), so no file may drift deeper, and the numbers
come down only as refactors pay. `clippy.toml` states the same ceilings
where the compiler sees them (`too-many-arguments-threshold = 7` and
`excessive-nesting-threshold = 8` — the clippy nesting metric counts
the function body itself, above this proxy, and both numbers sit at
what the tree stood at on 2026-12-15, not at the law); `size.sh check`
additionally refuses any file whose measured nesting reaches the clippy
ceiling, so the ratchet stays never looser than the lint.

The budgets live in `scripts/size-budget.tsv` — plain TSV, generated by
`record`, never hand-typed. `check` refuses: a file over its budget row
("split it, or re-record and say why"), a new `.rs` with no row, a budget
row whose file is gone, and the shared-budget row disagreeing with
`clippy.toml`'s `too-many-lines-threshold` once that file exists — one
number, two readers, and the ratchet is never looser than the lint: a
per-file function budget above the shared number is legal only with a
named `#[allow(clippy::too_many_lines)]` carrying its reason beside it.

The ratchet is the point: growth is allowed only by re-running `record`,
so every budget move is a reviewed diff in the commit that asked for it.
That is what keeps the 9,424-line `main.rs` from coming back, and keeps
test files under the same law as source files.

The `tree` row holds the weight of the tree itself: no blob in `HEAD`
(git ls-tree -rl HEAD) may exceed it. The ceiling is 41,943,040 bytes
(40 MiB) — above the largest thing the project ships (the credits
film, carried since 2026-12-02; provenance names the move from 20
MiB and why) and below the largest blob the repository removed from
its history (the originals, `docs/provenance.md`): a 40 MB original
cannot come back by accident, and the git-lfs trigger
(`docs/asset-pipeline.md`) says who decides if one ever should.

Both were proven by breaking them on purpose (2026-12-02): one added
line in a budgeted file → `FAIL: crates/ll_cook/src/cli.rs is 349 lines,
over its budget of 348 — split it, or re-record and say why`; a ceiling
of 1 MiB in the budget → `FAIL: HEAD carries a 18789872-byte blob
(assets_cooked/zaria-01/films/koniec.is) over the tree ceiling`.

### The length lint, at the ratchet's number

The same budget has a second reader: `clippy.toml` sets
`too-many-lines-threshold = 100` and `[workspace.lints.clippy]` sets
`too_many_lines = { level = "warn", priority = 1 }`. The level is set
at the workspace because that is where this tree already sets its lint
levels, and one spelling reaches the library, binary, example and
integration-test targets alike — which is also how the true count came
out seventeen rather than the plan's estimate of eighteen: fifteen in
library targets, two in the cook's integration tests. The number is not
invented: it is the shared function budget in the `*` row of
`scripts/size-budget.tsv`, and `size.sh check` refuses the two
disagreeing in either direction, in either place.

Every survivor of the lint carries `#[allow(clippy::too_many_lines)]`
with the law it answers to written above it — the `.IS` frame grammar,
the `.PCM` row grammar, the MOD effect table, the cook's pass order,
the placement records with their parent-offset law, the sprite-push
order, the animals' and the lion's fight state machines, the GPU boot
that opens before any window, the level load that stays one
constructor, the whole-world still, and the two cook tests whose
scenario is their assertion. The ratchet enforces the
pairing in both directions: a per-file function budget above the shared
number without a named allow in that file is refused, and so is an
allow with no function over the shared number behind it — the
allow-list is the live edge of the debt register, so a paydown deletes
a line from it and the check refuses one that outlives its function.

All three were proven by breaking them (2026-12-02): a 107-line
function in `ll_render` → `warning: this function has too many lines
(107/100)`; `clippy.toml` at 120 → `FAIL: the budgets disagree: the
budget shares 100, clippy.toml enforces 120`; one allow removed from
`pcm.rs` → `FAIL: … budgets a function of 121 over the shared 100, but
carries no named #[allow(clippy::too_many_lines)]`.

### Citations must resolve

The same gate runs the other guardrail over the tree's own text:

```sh
./scripts/refs-check.sh       # run from the gate; also standalone
```

```text
refs: every citation in 107 files resolves
```

The 2026-12 audit counted thirty-five citations of a plan file that had
been deleted, and retiring the ADR mechanism nearly produced another set.
So every reference a reader or an agent could follow has to answer:

| Refusal | Why |
| --- | --- |
| `markdown link 'x' is not a file` | resolved relative to the file holding the link — what a reader clicks |
| `path 'x' is not in the tree` | resolved from the repository root; in `.rs` only comment text is read, since a path in a string literal is data its test already checks |
| `cites the retired ADR mechanism` | an ADR number, or the docs directory its records used to sit in — the mechanism is gone; a decision lives in its topic doc and the JOURNAL |
| `names the retired plan without pointing at docs/archive/`, `a section number of a retired plan` | the forms that rot; the qualified `docs/archive/REFACTOR-PLAN.md P4` is the spelling that resolves, a bare section number is not |
| `cites the retired work order` | the 2026-12-01→02 structure work order was deleted when its last phase closed, in either spelling of its name; its outcome is the dated JOURNAL entry and the work it left unrun is in the roadmap files |
| `test name 'x' matches no fn in crates/` | a backticked name in the descriptive-test-name shape is citable API — test names are cited from docs and comments, so renaming one is a citation change |
| `an absolute path leaves the repository`, `names a sibling checkout` | a home directory, a mount point, or the other recompile's name — in code, scripts or docs |
| `commit 'x' resolves neither … nor through docs/archive/…-sha-map.tsv` | pre-rewrite SHAs stay followable through the archived maps — `scripts/refs-check.sh` reads every `docs/archive/*-sha-map.tsv`, one per history rewrite — so a written abbreviation must be a prefix of a mapped pair; a hex token written with `…` is a content hash (the pinned-frame style), not a commit |
| `code citation 'x' matches no module, fn, method, constant, field or variant under crates/` | a backticked DOTTED name (`gadgets::loosen_row`, `level::ObjectRole`) is a route into the code, answered by `scripts/cites.py`: an existence proof is the code writing that qualified name, or defining the item in the module (or type's crate) the prefix names; a comment cannot cite itself into existence. A name intentionally superseded is allowed only where that line or the one before says `cited as replaced` |

`docs/JOURNAL.md` and `docs/archive/**` are dated records and may name
things that no longer exist — which is the only place the structure work
order of 2026-12-01→02 is named now; `.opencode/**` is editor tooling. The script does not read
itself — its own lines are the patterns it rejects — which is why the
proofs below are made in other files. Quoted output is not a citation:
inside a fenced block the prose forms above are not read, while a
command example still has its paths checked. A line that carries such a
reference on purpose, like the made-up bundle path the level-chain test
tries, says so with `refs-check: named exception` on that line or the
one before it.

The SHA rule has a second half, and it is what makes the dated records
possible. This repository rewrites its history when a move needs one
(what a rewrite costs and what it did to the numbers is
`docs/asset-pipeline.md` §Input trees reference), and a rewrite
renumbers every commit. So a rewrite owes a map in the archive directory
(`docs/archive/`), named for the sitting that ran it — `j6-sha-map.tsv`,
`j7-sha-map.tsv` — one file per rewrite, columns old SHA, new SHA,
subject, written from the
`git log` taken before and after it and paired on index. The check reads
every such file, which is what broke on 2026-12-03 when the second
rewrite landed while the check still named one hardcoded map: the SHAs the
older dated entries cite were, by then, only reachable through the older
map, and a citation is supposed to be a route.

What it found the day it landed, all of it true and all of it fixed in
the same commit: a lion-test comment cited a chained-press test by a
name that test no longer carries (the live name is
`three_presses_in_series_are_three_blows_in_series`); the v0.2 record
named two deflation helpers a later fix had retired, re-pointed at
`stretch_deflation`; one retired climb test was cited as if it were live,
in a code comment and in the v0.2 record, and both now name the commit
that retired it (`2a1b081`) instead; the flow test's header carried the
retired plan's section number; and the made-up absolute bundle path the
level-chain test tries is a named exception. The checker's first draft
tripped its own rules too — a docs path that never existed, and a
trailing full stop read as part of a path — which is where the
punctuation rule and the fenced-block rule came from.

Proven by breaking it: a probe paragraph was added to
`docs/rendering-and-camera.md` carrying a dead link, a dead docs path, an
ADR number, the retired plan named by its bare title plus one of its
section numbers, a test name that never existed, an absolute path into
someone else's tree, and a made-up commit abbreviation.

```text
dangling: docs/rendering-and-camera.md:357: markdown link 'no-such-page.md' is not a file
dangling: docs/rendering-and-camera.md:358: path 'docs/no-such-doc.md' is not in the tree
dangling: docs/rendering-and-camera.md:358: cites the retired ADR mechanism (the doc `docs/no-such-doc.md`, the record `ADR 0007`, the plan)
dangling: docs/rendering-and-camera.md:359: names the retired plan without pointing at docs/archive/
dangling: docs/rendering-and-camera.md:359: a section number of a retired plan — name the live doc's section instead
dangling: docs/rendering-and-camera.md:359: test name 'no_such_test_name_at_all_here' matches no fn in crates/
dangling: docs/rendering-and-camera.md:360: an absolute path leaves the repository (/home/someone/else/project)
dangling: docs/rendering-and-camera.md:360: commit 'deadbeef9' resolves neither in this repository nor through docs/archive/j6-sha-map.tsv docs/archive/j7-sha-map.tsv
refs: 8 dangling reference(s)
```

A second probe named a sibling checkout and the live work order, then the
marker comment, then a path that is not in the tree — and answered two
refusals while letting the marked path stand. Both probes were removed
before the commit, and the check has not been edited to spare them.

The code-citation rule landed 2026-12-16 with the same record: what it
found was true and all of it fixed in the same commit — about fifty
citations of symbols the 2026-12-15 sittings had renamed or retired, in
docs, in roadmap entries, and in code comments; each kept old name below
is written with the words cited as replaced. Live law re-pointed at the
names the code carries: `Water::column_at` for what old comments spelled
`Water::takes`, cited as replaced; `Terrain::claims_at` for
`Terrain::claimed_at`, cited as replaced; `view::camera_view`,
`level_build::the_skyline_over`, the deflation pair's `present::hud::`
home. Records of retired names kept as written, all
cited as replaced: `Sound::play_action`, `Gadget::stood_on`,
`creatures::LANE_BLOCK_PRICE`, the `rope_sideways` reading too. That is
the same standing-exception convention the path rule
uses. Proven by breaking it: a made-up probe citation,
(`sha256::never_written_at_all`, refs-check: named exception — that name
is this check's probe, not a symbol), was refused by name — and shown not
to be carried into existence by its own mention, a comment citing a name is
not the code using it — while the same name carrying the supersession
wording was spared, and `crate::`, `Self::` and `super::` forms answered
from the citing file's own module.

That last rule is the one the work order itself changed, on the day it
closed (2026-12-02), and the way it failed first is why it now reads
both spellings of the name. While the order was live it was exempt from
its own checker — its subject was partly the citations it was retiring —
and the rule matched the hyphenated spelling only. The tree cited it in
prose, by its phase and box letters: thirteen comments under `crates/`
and three lines of `architecture.md` pointed at a file that was about to
be deleted, and the guard said nothing. Lifting the exemption before the
deletion made the checker say so — 58 findings, every one inside the
order's own file, which is what deleting that file answers — and the
citations were rewritten to keep what they teach: the date the code
moved and the law that justifies it, never the box that ordered it. Two
of those comments had gone wrong in the other direction as well, still
promising a future phase that has run; `state.rs` and `flow.rs` now say
what the tree does. Proven again by breaking it: a probe line in
`docs/rendering-and-camera.md` naming the retired order in prose is
refused, and the same line carrying the `refs-check: named exception`
marker is spared — which is how this doc may quote the form it forbids,
the same way the script writes the sibling-checkout name it forbids.
Both probe lines were removed before the commit, and the check was not
edited to spare them.

### The format check

The same gate runs the third guardrail, over the tree's text style:

```sh
cargo fmt --all -- --check   # run from the gate; also standalone
cargo fmt --all              # the fix — landing as its own reviewed diff
```

It reads the style pinned in `rustfmt.toml` and refuses any `.rs`
that drifted from it. It is check-only: the gate never rewrites a
file, and the fix is a change a human reviews like any other. The
style itself — `max_width = 120` with `use_small_heuristics = "Max"`,
chosen 2026-12-02 from the three configurations measured — and why
that one and no other, is the dated JOURNAL entry (2026-12-02, the
formatter); the short of it: the house style is not rustfmt's at any
width, and the chosen one is the only measured configuration whose
reformat cannot grow a file, so it cannot break the size ratchet
above it.

Proven by breaking it (2026-12-02): one unformatted function appended
to `crates/ll_game/src/state.rs` —

```text
Diff in crates/ll_game/src/state.rs:150:
     Ended,
 }
-pub fn drift_probe() -> u32 {let x=1;
-x+1}
+pub fn drift_probe() -> u32 {
+    let x = 1;
+    x + 1
+}
```

— and removing the function again returned the leg to silent.

## Related

- The gameplay laws the recipes exercise: `gameplay-mechanics.md`.
- The camera laws the stills measure: `rendering-and-camera.md`.
- The cook the accept bar checks: `asset-pipeline.md`.
- Construction conventions the harness code follows: `engine-conventions.md`.
- The dated record of what was verified when: the journal (`JOURNAL.md` / `CHANGELOG.md`).
