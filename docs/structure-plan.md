# Structure plan — files, sizes, tests, catalog

- Status: accepted, not started
- Date: 2026-12-01
- Double-checked against the tree the same day: every count, line number and
  claim below was re-measured, and the corrections are in. Where a number and
  the tree disagree, the tree wins — re-run the command printed beside it and
  fix this file, don't argue from it.
- Scope: the audit findings of 2026-12-01 (file organisation, file sizes, test
  placement, ADR mechanism, the level catalog) plus the asset-sourcing rule the
  same day added: this project carries the original game's assets it needs, in
  its own shape, with provenance documented — and never points at another
  checkout. Behaviour is pinned throughout: the only defect fix in the plan is
  H4's, and every step must leave `./scripts/golden.sh check` and
  `./scripts/accept.sh check` byte-identical. Otherwise every task is
  `refactor[…]`, `docs[…]`, `test[…]` or `chore[…]`.
- How to resume: work the phases in order, take the next unchecked box as the
  session's task, and tick it in the same commit that lands it. One box = one
  commit. The decisions in §Decisions must be settled before the tasks marked
  **DECIDE** run.
- Line numbers here were read on 2026-12-01 and drift the moment a file is
  edited: match on the quoted text, or run the `grep` named beside the line.
- **This file is scaffolding.** It is not a doc, it is a work order. When the
  last box is ticked or cancelled, the file is deleted and the outcome goes to
  `docs/JOURNAL.md` — §Phase I is the last phase, and it is what makes this
  sentence true. A plan that outlives its work becomes a lie people read.

## The register (ranked)

Interest = what this costs every time someone touches the area, measured as git
churn (commits touching the file, out of 263) times complexity. Ranked, not
listed: the top rows pay for themselves, the bottom rows are named so they stay
closed. IDs are the boxes below.

| ID | Area | Measured problem | Interest (evidence) | Principal | Action |
|---|---|---|---|---|---|
| D0–D9 | `ll_game/src/main.rs` | 9,424 lines, 207 functions, of which **18 of the repo's 59 oversized ones** are in this one file; `World::load` 385 NLOC / CCN 38; `on_key` 147 NLOC / CCN 67 | touched by **156 of 263 commits** — the highest-churn file in the repo by a wide margin; every feature passes through it | ~5 sittings | pay down now, before v0.2 (options/key-rebind UI lands here) |
| B1,B2 | docs, scripts, 17 source files | 35 citations of `REFACTOR-PLAN.md`, a file deleted in `d07180d` | every agent and human following a citation hits a dead end; already cost one wasted audit pass | 0.5 | do now |
| H2 | `assets_cooked/levels.ron` | 3 fields encode one fact; none of `slug == path.file_name()`, path convention, `name == manifest.level.name`, slug uniqueness is checked | one hand-edited entry per level × 11 levels arriving in v0.3, wrong by silence | ~1 h | do now (cheapest real fix here) |
| A1–A4 | `docs/adr/` | one ADR, 16 citations across 6 files, its laws also stated in `engine-conventions.md` | a decision with two homes drifts; the citation count grows | 1.5 | do now (decision taken) |
| E1,E2 | `lion.rs::step`, `combat.rs::step_fight` | 390 NLOC / CCN 131; 280 NLOC / CCN 70 / 22 params | `lion.rs` is the 4th-most-churned file (59 commits), `creatures.rs` 5th (45); every verb change re-reads a 390-line function | ~3 | plan it, after D (needs D's call sites) |
| C1–C4 | test placement | 26 files carry an inline test module, 12,160 lines in total; `main.rs` carries 3,475 test lines / 80 tests; `GAME_RUN` is per-binary | a second windowed test binary, nextest, or an IDE runner breaks the one-window invariant silently | 2–3 | do before D (C is D's safety net) |
| H4 | `levels.rs::next` | chains on a path string; any spelling difference means "no next level" | reads as a game-flow bug; bites the moment the chain is longer than 1 | ~1 h | do before v0.3 |
| F1 | `ROADMAP.md` | 1,543 lines / 101 KB | **129 commits** — 2nd-most-churned file; every planning session opens it | 0.5 | plan it |
| H1,H3,H5,H6 | the catalog's shape | authored files inside the generated tree; CWD-relative path | contradiction in AGENTS.md's own invariants; bites at 12 entries | ~2 | after the H1 decision |
| J1–J7 | the cook's inputs, this repo's name-for-the-origin, and git's size | 13 mentions of a sibling checkout (`LL_RECOMPILE`) in 8 files; `ll_cook` cannot run on a fresh clone; two fidelity tests skip when that tree is absent (`is.rs:63`, `zaria.rs:216`); the only genuinely missing input is 2.2 MB + ~9 KB — while the six originals this repo *does* carry are 54.4 MiB, 95% of the pack | every fresh machine needs the neighbour placed just so; a skipped test reads as a passing one; the project's identity leans on another repo; clones pay 84 MB of someone else's discs | ~2.5 (J6's rewrite: 0.5) | do it — it is cheap, it makes the asset story self-contained, and it makes the repository small (J) |
| G1–G3 | no guardrail exists | no CI, only `.githooks/commit-msg`; 59 oversized functions in `src/` today | this plan's result is not held: nothing stops `main.rs` growing back | 1 | last, after D sets honest budgets |
| — | `ll_format` (10 oversized functions, `is.rs::frame` 130 NLOC / CCN 53; `pcm.rs::decode_row` 121 NLOC / CCN 41) | complex, and **not** in the churn top-20 | low: a parser for a dead format, nobody touches it | high | **leave it** — named so it stays closed |
| — | `ll_render` (4 functions >60 NLOC, `renderer.rs::new` 169 NLOC) | same | low: stable, unchanged since it landed | — | **leave it** |
| F2 | cooked art | 135 PNGs, 97 unique, 36 duplicate groups, 786 KB = 18.2% of sheet bytes | 0.79 MB; a `FORMAT_VERSION` bump to save it | 0.5 | **accept the debt**, record the trigger (F2) |
| F3 | repo size | pack 57.2 MiB, `.git` 132 MB with 2,724 loose objects; **95% of the pack is the six original blobs in `data/`** | clone/fetch time today; after J6, nothing | 0.2 (`git gc`) | **mostly resolved by J6**; LFS only if the cooked films grow — see F3 |

Measured with, so any of it can be re-checked (and re-checked after the paydown,
which is the point):

```bash
git log --format= --name-only | grep -v '^$' | sort | uniq -c | sort -rn   # churn
uvx lizard crates --languages rust          # 1.26.1; offline from the uv cache
#   over CCN>20 or NLOC>60 in src/: 59 (ll_format 10, ll_cook 10, ll_render 4, ll_game 35)
#   over NLOC>100 in src/: 18 (ll_format 3, ll_cook 5, ll_render 1, ll_game 9)
#   over CCN>40 in src/: 8 (ll_format 3, ll_game 5)
git count-objects -vH; du -sh .git data
```

Why this order: the debt is concentrated in four files, not in the layout. Docs
and data carry their own smaller risks — citations that point at deleted files,
and a catalog whose invariants are stated in rules but not pinned by tests.

Docs and code move together — see §Docs law. A task whose docs are not updated
in the same commit is not done.

## Docs law (binding for every phase)

The docs are decisions, not prose, so each change carries the docs it
invalidates. Check the row before committing:

| Change | Must update in the same commit |
|---|---|
| a module moves, splits, or is renamed | `docs/architecture.md` §Inside ll_game (the diagram and the seam list) **and** §What is built and what is planned (it currently says the split has not happened), the module's own `//!` header, `AGENTS.md` if it names a path |
| a plan or roadmap file is archived or deleted | every file that cites it — `grep -rn '<name>' .` must come back empty or point at the archive (this is exactly the Phase B debt) |
| a file is added to `data/` or `assets_cooked/` by anything other than the cook | `docs/provenance.md` — original path, sha256, size, what it is — and `AGENTS.md`'s `data/` rule if the wording needs to say "unmodified original, vendored by hash" (J1, J2) |
| a tracked path leaves the repository, or is dropped from its history | `AGENTS.md` (the cook command and the `data/` invariant), `README.md` (its cook recipe and its "read-only original data" sentence), `docs/testing-and-harness.md` (`--data`, `--reference`, and the skip-announcement rule), `docs/asset-pipeline.md` (the tree layout and the verbatim/baked law), `scripts/accept.sh` and `scripts/recipes/*.sh`, `.gitignore`, and the commit-SHA map archived under `docs/archive/` (J6) |
| a CLI flag or default appears, moves, or changes meaning | `AGENTS.md` ("the truth is `Args`"), `docs/testing-and-harness.md` flag table, `README.md` live scenarios |
| the catalog or `bake_laws.ron` changes shape or location | `docs/asset-pipeline.md`, `AGENTS.md` invariants (adding-a-level sentence), `assets_cooked/levels.ron` header comment, `crates/ll_game/src/levels.rs` header |
| `FORMAT_VERSION` bumps | `docs/asset-pipeline.md` contract section, and the `#[serde(default)]` note for the added field |
| a test moves or is renamed | every citation of its name (`docs/`, code comments, `docs/JOURNAL.md` entries) — test names are citable API |
| a law is retired, re-homed or rejected | the topic doc that owned it, plus a dated `docs/JOURNAL.md` entry |
| a plan phase finishes | this file (tick the box, note the measured outcome), `docs/JOURNAL.md` |
| this plan ends (every box ticked or cancelled) | §Phase I: delete `docs/structure-plan.md`, remove its row from the README docs table and its line from `AGENTS.md`, and put the before/after measurements in `docs/JOURNAL.md` |

Guardrail G2 (§Phase G) makes dangling citations a failing check rather than a
memory test.

## Verification, on every step

```
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets      # must stay warning-free
./scripts/golden.sh check                   # picture and logs byte-identical
./scripts/accept.sh check                   # clean cook (no warn lines) + routes
```

Pass condition for a `refactor[…]` commit: empty golden and accept diffs, test
count unchanged (**383** `#[test]` functions across the crates as measured
2026-12-01: 61 in `lion.rs`, 80 in `main.rs`'s module, 32 in `creatures.rs`),
no net growth in production lines. A golden that differs means the step was not
a refactor — revert, do not debug forward.

---

## Phase A — Retire the ADR mechanism (decision taken: close and remove)

The live content must be re-homed **before** the record is deleted, and no
commit may leave a citation pointing at a deleted file.

- [x] **A1** State the two live laws in the doc that already owns the topic.
  `docs/engine-conventions.md`: extend §Loop words: `GOTO`/`GOTO_REL` with
  "the two cycle windows (`rows::loop_rows` closed window, `rows::span_loop`
  span to end of list) stay unfused; fusing one is a behaviour change that
  needs a re-recorded golden anchor"; extend "The row clock has two feeds"
  (line ~39) with "the scale is an argument with one home,
  `rows::TIME_FEED_SCALE`; every call names its scale, `chisel_pass`'s 3.0
  included". Cite the pinning tests by
  name: `the_walkman_wait_cycles_only_the_rows_its_own_jump_asks`
  (`main.rs:6580`), `a_dying_body_repeats_the_rows_its_own_death_asks_for`
  (`creatures.rs:2298`).
  Commit: `docs[game][rows]: state the window and feed-scale laws in their doc`
- [x] **A2** Replace the rule that creates ADRs. In `AGENTS.md`, the invariant
  line reading "write an ADR under `docs/adr/` FIRST (see 0001 for the
  template)" → "a change that would contradict a docs law: the law's doc
  carries the why; if the why is new, write it there and add a dated
  `docs/JOURNAL.md` entry", and the same sentence in `README.md` ("a change
  that would contradict one writes an ADR first"). Replace
  `docs/architecture.md` §ADRs (383-402) with a **decision-home table**: rows →
  `engine-conventions.md` + `rows.rs` module docs; level-is-data →
  `level_seam.rs` + AGENTS; the accept bar → `asset-pipeline.md`; rejected
  tunings → JOURNAL `REJECTED` entries; the flow → `opening_flow.rs` +
  architecture.md.
  Commits: `docs[repo]: decision homes replace the ADR mechanism`
- [x] **A3** Delete `docs/adr/0001-one-rows-module-with-explicit-feed-scales.md`
  and rewrite its citations to name the law's home — **16 of them in 6 files**,
  measured 2026-12-01 with `grep -rn 'ADR 0001\|adr/0001' crates docs README.md`
  (ignore this plan's own mentions):
  `rows.rs` (7, 16, 37, 104, 161, 181), `creatures.rs` (717, 875, 1195),
  `combat.rs` (39), `entities.rs` (320), `playback.rs` (20),
  `docs/architecture.md` **four** places (176, 368, 391 — a markdown link —
  and 398-402, the "live decision" bullet), and `README.md`'s `docs/adr/` row.
  The `docs/adr/` directory goes with the file; git does not track an empty one.
  (Landed 2026-12-01: the list above under-counts — 19 mentions in 8 files
  before A2; `rows.rs` has six, line 37 missed, and `architecture.md`'s
  §ADRs section holds three more, removed by A2. After A2 the 15 surviving
  citations were rewritten to name the law's home — `docs/engine-conventions.md`
  for the window and feed-scale laws, the tests for the pinned arithmetic
  shapes — the record and its directory were deleted, and the README row
  removed. `grep -rn 'docs/adr\|ADR 0001' crates docs README.md AGENTS.md`
  now hits only this plan's own task text and `docs/archive/`, the dated
  records G2 exempts.)
  Commit: `docs[repo][adr]: retire the ADR record; citations name the law's home`
- [x] **A4** `docs/JOURNAL.md`: record why the mechanism is retired (single
  owner; the JOURNAL is already the dated decision trail; a second home for a
  decision duplicates it), and the trigger to bring it back: a decision that
  spans two crates, or an irreversible change to `FORMAT_VERSION` / the cooked
  contract.
  Commit: `docs[repo]: record retiring the ADR mechanism`

Hatch if the decision changes: `git mv docs/adr/…md docs/archive/` instead of
deleting, and point the citations there. One extra command, nothing else
changes. Deletion is only safe because A1 lands in the same push as A3.

## Phase B — Restore the citations the retired plan still owes

`REFACTOR-PLAN.md` was deleted in `d07180d` ("docs[repo]: delete the finished
refactor plan"). Measured 2026-12-01: **35 occurrences in 22 live files** —
`ll_cook/src/{pipeline,manifest,bake_laws}.rs`, `ll_cook/tests/schema.rs`,
`ll_game/src/{inputs,main,view,present,combat,entities,level_build,keymap,config,levels,menu}.rs`,
`ll_game/tests/{opening_flow,level_seam}.rs`, `ROADMAP.md:1446`,
`scripts/{golden.sh:2,32,accept.sh:2,recipes/zaria-02.sh:2}`,
`docs/JOURNAL.md:37`, plus the ADR file itself (deleted by A3). Measured at
B2 on 2026-12-01: 35 occurrences in **23** live files, not 22 — the list
above missed `assets_cooked/levels.ron:4`, whose header comment B2
re-points too (it is an authored file — no `ll_cook` writer exists — so
editing that comment is the only way to land the citation; it changes no
data and no cooked byte). Do B **before** A3, or this repo will hold two
sets of dangling references instead of one.

- [x] **B1** `mkdir -p docs/archive` (the directory does not exist), then
  `git show d07180d^:REFACTOR-PLAN.md > docs/archive/REFACTOR-PLAN.md` — 804
  lines — with a header: `Status: retired — the plan completed 2026-12-01
  (P0-P8); its phases live as commits; the dated story is docs/JOURNAL.md`.
  Commit: `docs[repo]: archive the retired refactor plan`
- [x] **B2** Point the citations at the archive: `docs/architecture.md:92`
  ("in the git log" → the path), `scripts/golden.sh:2,32`,
  `scripts/accept.sh:2`, `scripts/recipes/zaria-02.sh:2`, `ROADMAP.md:1446`,
  the code comments, and `docs/JOURNAL.md:37`. The JOURNAL is append-only:
  fixing a **path** in an old entry is not editing history, so rewrite the
  mention to the archive path and change no claim. Do not rewrite the citation
  inside `docs/adr/0001-…md` — A3 deletes that file.
  Commit: `docs[repo]: point the plan citations at the archive`
## Phase C — Tests: colocated stays, placement follows size

The decision to write down (in `docs/testing-and-harness.md`): inline
`#[cfg(test)] mod tests` is the default, and `tests/` stays the process
boundary for flow and characterization. One sentence of why: `ll_game` has no
library target, and the pins that matter are exact tick and float values —
external tests would force `pub` on engine internals and turn a binary's
innards into an interface. Also: test function names are citable API, so a
rename is a `docs`+`test` commit that fixes the citations too.

- [x] **C1** `crates/ll_game/tests/common/mod.rs`: one harness for the
  process-boundary tests. Measured 2026-12-01: `repo_root()` is defined once,
  at `level_seam.rs:14`, while `opening_flow.rs` repeats the same expression
  `Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")` **inline at seven
  places** (42, 78, 237, 276, 315, 347, 398); `GAME_RUN` (`opening_flow.rs:23`)
  and `has_display()` (`:28`) exist only there, and `ll_render/tests/offscreen.rs`
  has its own inline "skip: no GPU adapter" convention at three sites. One
  helper per concept — repo root, display/adapter check, run-the-binary, and the
  teardown wait — so the code and `docs/testing-and-harness.md` cannot drift.
  (Landed 2026-12-01: the seven inline repo-root expressions and
  `level_seam.rs`'s `repo_root()` and inline teardown sleep now come from
  `crates/ll_game/tests/common/mod.rs`; the three spawn-then-kill sites in
  `opening_flow.rs` run through one `run_until_stopped` helper. Test names,
  counts and output unchanged: 383 `#[test]` functions before and after
  (`grep -rn '#\[test\]' crates -r --include='*.rs' | wc -l`), all suites
  green, golden and accept diffs empty. The docs' harness bullet now names
  the shared home. `ll_render/tests/offscreen.rs` was left alone: a
  different crate cannot read this one's test module, and it needs no
  window and no repo root, so its adapter check has nothing shared to
  replace.)
  Commit: `test[game][harness]: one shared harness for the windowed scenarios`
- [x] **C2** State the scope of the one-window guard, then widen it. Today
  `GAME_RUN` is per-test-binary and that is sufficient only because
  `opening_flow.rs` is the only windowed binary (`level_seam.rs` runs
  `--shot`, `ll_render/tests/offscreen.rs` needs a GPU adapter but no
  window) **and** plain
  `cargo test` runs test binaries one at a time. Nextest, an IDE runner, or a
  second windowed binary breaks the AGENTS.md invariant silently. Document it
  in `docs/testing-and-harness.md` §The rules every harness run follows,
  adding a "Windowed test conventions" subsection (that subsection does not
  exist yet), then take a cross-process lock (a lockfile under `target/`,
  cross-process lock (a lockfile under `target/`, stale-PID reclaim, ~25 lines,
  no new dependency) used by every windowed run.
  (Landed 2026-12-01, two commits as planned. The tree corrected this
  box: the "Windowed test conventions" section DID exist, as a
  top-level section rather than the named subsection — the section was
  moved under §The rules every harness run follows, not duplicated,
  and this box's own text has a doubled clause ("cross-process lock
  (a lockfile under `target/`" appears twice) noted for whoever reads
  it next. The guard's scope — `GAME_RUN` is process-local, and the
  one window today holds only because `opening_flow.rs` is the only
  windowed binary and `cargo test` serializes binaries — is stated in
  the subsection. `lock_windowed()` in the C1 harness claims
  `target/ll-game-windowed-test.lock`: create-new is the claim, the
  file names the holder PID, a PID with no `/proc` entry is
  reclaimed, and every windowed run (`run_game`, `run_game_debug`,
  `run_until_stopped`) takes it; no new dependency. Verification
  note: `the_last_life_brings_up_the_main_menu` (a wall-clock 8 s
  hand-off budget) flaked twice in four full-suite runs with this in
  the tree, passed in isolation and in other full runs, and its
  8-second window is unchanged by the move; the windowed suite's known
  flakiness, said out loud rather than hidden.)
  Commits: `docs[game]: state the scope of the one-window guard`,
  `test[game][harness]: a cross-process lock for the windowed runs`
- [x] **C3** Split oversized inline test modules into a submodule file:
  `#[cfg(test)] mod tests;` in `lion.rs` → `crates/ll_game/src/lion/tests.rs`
  (2,749 lines); same for `creatures.rs` → `src/creatures/tests.rs` (1,299).
  Split by subject (`lion/tests/verbs.rs`, `lion/tests/water.rs`) only past
  ~1k lines. Write the threshold into `docs/testing-and-harness.md`: an inline
  test module over ~600 lines becomes `tests.rs`. `main.rs`'s 3,475 test lines
  fall out of Phase D.
  (Landed 2026-12-01, two commits as planned. `lion.rs` keeps one line,
  `#[cfg(test)] mod tests;`, its 61 tests now in `src/lion/tests.rs`
  (2,746 body lines); `creatures.rs` likewise, 32 tests in
  `src/creatures/tests.rs` (1,296). Pure movement verified mechanically:
  each module body is byte-identical apart from one level of indentation
  removed with the wrapper, and the untouched prefixes diff empty; 398
  `#[test]` functions before and after, suite green, clippy warning-free,
  golden and accept diffs empty. The threshold, the same-module argument
  and the citable-name rule are now §Where tests live in
  `docs/testing-and-harness.md`.)
  Commits: `refactor[game][lion]: the lion's tests move to their own file`
  (+ the same for `creatures`)
- [x] **C4** **DECIDE.** Library target: `crates/ll_game/src/lib.rs` with
  `pub mod` for the engine modules, `main.rs` reduced to argument parsing and
  `ll_game::run()`. It buys in-process engine tests and lets the **four**
  hardcoded reference-tree paths (`ll_format/tests/is.rs:58`,
  `ll_cook/tests/cook_e2e.rs:16`, `ll_game/tests/level_seam.rs:22`, and
  `ll_format/tests/zaria.rs:211`, which builds `../../LL_RECOMPILE/LL_CD`
  relative to `CARGO_MANIFEST_DIR`) collapse into one helper honouring
  `$LL_CD` the way `scripts/accept.sh` already does — and Phase J is what gives
  that helper its default, which must be **inside this repo**: decide C4 and J2
  together, because with J2a the tests need no external tree at all. Cost: a
  wider `pub`
  surface. Do it for harness portability, not for tidiness; if declined, skip
  it and keep the hardcoded paths as a known limitation.
  (Landed 2026-12-01. `lib.rs` is the engine root: it carries every
  module as `pub mod`, the whole run frame that sat in `main.rs`
  (byte-identical apart from `fn main` → `pub fn run`, `struct Args`
  → `pub struct Args` — the `pub` is required: `levels::bundle` and
  `config::Launch::resolve` name `Args` in `pub` signatures), and
  `run()` in exactly the old `main()`'s order — logger, then
  `Args::parse()`, then the run — so no observable order moved.
  `main.rs` is 8 lines: `fn main() { ll_game::run() }`. The only
  `pub` at the root is `run` and `Args`; modules keep their own
  surfaces. The AGENTS.md "truth is `Args`" line and the flag table's
  home now name `lib.rs` — D1 moves it again to `config.rs`.)
  Commit: `refactor[game]: a library target for the engine, main as the launcher`

C3 is pure movement: identical test names, counts and output is the check. The
mechanics, so nobody re-derives them: `lion.rs`'s tests move to
`crates/ll_game/src/lion/tests.rs` and `lion.rs` keeps one line,
`#[cfg(test)] mod tests;`; because the moved file is the **same module**, its
`use super::*` still sees private items and no test body changes. A crate root
behaves the same way: `mod tests;` in `main.rs` resolves to `src/tests.rs`.
Never `#[path]` — the default layout is the convention.

## Phase D — Split `main.rs` (9,424 → ~300 lines)

- [x] **D0** **DECIDE — a contradiction this plan would otherwise walk into.**
  `docs/architecture.md` records the target layout as **directories**
  (`app/`, `state/`, `level/`) and says twice that lifting `App` / `World` /
  `RunState` out of `main.rs` into them is the planned, undone move — §Inside
  ll_game (92-96 and 181-183) and §What is built and what is planned (373-375).
  Everything else in this phase writes **flat module files** (`config.rs`,
  `state.rs`, `flow.rs`, `world.rs`, `present.rs`), which is what the tree is
  and what the diagram at 98-150 already draws. Doing D1-D9 without settling
  that would contradict the docs — and A2 removed the ADR as the place that
  used to hold such a choice, so the settling is a docs edit plus a JOURNAL
  entry. Recommendation: **flat** — it matches the 25 modules `ll_game/src`
  holds today, each named by path somewhere in the docs; it keeps `mod` paths
  stable, and it avoids moving these files twice.
  Then rewrite 92-96, 181-183 and 373-375 to state the flat layout as the
  target and say the directory spelling was dropped, and date it in the JOURNAL.
  If directories win instead, D1-D9 land under `app/`, `state/`, `level/` and
  the diagram is redrawn in the same commits; nothing else here changes.
  (Landed 2026-12-01 as decided in §Decisions: **flat**. The three passages
  were rewritten — the §Inside ll_game intro now states the flat layout as
  the target and retires the directory spelling with its date; the seam
  list's closing pointer names the owning modules (`state.rs`, `world.rs`,
  `flow.rs`); "What is built and what is planned" splits the honest two:
  the root split is Phase D not-run, the directory spelling is retired.
  `grep -n 'app/\|level/…' docs/architecture.md` now answers only the
  retired-spelling sentences. Dated JOURNAL entry at the top of the record.
  Note: C4 landed before this box (the plan's order), so the passages say
  `lib.rs` where the box text quotes `main.rs`.)
  Commit: `docs[repo][layout]: name the flat module layout as the target`

With D0 taken, the rest of this phase is the split itself.

- [x] **D1** `Args` (88-284), `parse_wh`/`parse_xy`/`parse_item`,
  `spawn_point` → `config.rs` (matching `ll_cook`'s `cli.rs`). Update
  AGENTS.md's "the truth is `Args` in `crates/ll_game/src/main.rs`" and the
  flag table's home in `docs/testing-and-harness.md` in the same commit.
  ~300 lines. `refactor[game][config]: the launch surface lives with the configuration`
  (Landed 2026-12-01: ~250 lines moved — the `Args` block (the C4 move
  put it at lib.rs 93-342), its parse helpers, `spawn_point`, and the
  `impl Args { bundle }` block that belongs to the type; the test
  `spawn_arg_parses_a_world_point` moved with the code it tests, into
  `config.rs`'s module tests. Fields gained `pub(crate)` (the struct's
  home changed — behaviour none). AGENTS.md and the flag table now name
  `config.rs`; architecture.md's seam list moves the launch-surface
  sentence to the `config.rs` bullet. 398 tests before and after.)
- [x] **D2** `sim_target`, `run_shot`, `done` → `harness.rs`;
  `docs/testing-and-harness.md` names the new home. ~200 lines.
  `refactor[game][harness]: the measurement path out of the frame loop`
  (Landed 2026-12-01: `SCRIPT_SETTLE_TICKS` moved with `sim_target`, the
  constant it feeds, and `a_scripted_scenario_ends_on_one_exact_step`
  moved with the code it tests. `sim_target`, `run_shot`, `done` gained
  the `pub(crate)` the new distance needs — behaviour none. The flag
  reference now names `harness.rs` as the measurement path's code home.
  398 tests before and after.)
- [x] **D3** `RunState` (1417), `Game` struct (1331), `MenuFrame`, `TitleShow`
  → `state.rs`; the flow diagram note in `docs/architecture.md` §Game flow.
  ~150 lines. `refactor[game][state]: the run-state table out of main`
  (Landed 2026-12-01: the four blocks — 131 lines as they stood in the
  root — moved verbatim into `state.rs`; the struct/enum declarations
  and every field of the three structs gained `pub(crate)` because the
  frame loop still dispatches from the root — behaviour none; the
  frame loop and `impl Game` stay at the root until D4/D7/D8 move
  them. `state.rs`'s header states the no-clock law where the table
  now lives. architecture.md's §Game flow note now names `state.rs`
  as the table's home, the seam list names the module, and the
  still-planned list shrinks to `App`/`World`. 398 tests before and
  after.)
- [x] **D4** Screen flow: `init`, `frame_boot`/`next_boot`/`skip_boot`/`start_boot_screens`,
  `frame_title`/`show_title`/`finish_title`, `frame_menu`/`show_menu`/`menu_cursor`/`start_selected`,
  `start_film`/`frame_film`/`finish_film`, `start_level`/`level_chain_on`/`ending_level`/`plays_films`
  → `flow.rs`, beside the existing `menu.rs`/`films.rs`; the architecture
  diagram's `screens` family gains the node. ~520 lines.
  `refactor[game][flow]: one module per screen of the run`
  (Landed 2026-12-01: all 19 methods — 665 lines as they stood in the
  root's `impl Game`, `init` included — moved verbatim into `flow.rs`,
  re-wrapped in an `impl Game` block there; each gained `pub(crate)`,
  the cross-module distance only — the moved text diffed byte-identical
  against the root minus those prefixes. `sync_run_state` stayed at the
  root: it derives the mirror states every entry reads, and D8 places
  the dispatch. The root's now-unused imports (`is`, `Script`,
  `MenuFrame`, `TitleShow`) went with the code that used them. The
  seam list names `flow.rs`; the diagram node lands with the Phase D
  redraw, as the phase's last box. A missed C4 citation in
  `docs/audio.md` §The deflation's tune (`main.rs::row_clock_seconds`
  → `rows::row_clock_seconds`) was fixed in passing. 398 tests before
  and after.)
- [x] **D5** `World` struct (441) + `impl World` (695-1331) → `world.rs`; the
  classification inside `World::load` (385 NLOC, CCN 38) → `level_build.rs`,
  the module the docs already call "the one classification pass". Update the
  seam list in architecture.md. ~890 lines.
  `refactor[game][world]: the level's ownership moves out of main`
  (Landed 2026-12-01: `World` + `impl World` — 891 lines, byte-pure
  against the pre-move root apart from `pub(crate)` on the type, its
  two methods and its fields — now live in `world.rs`. The
  classification move landed as the pass's OWNED FUNCTIONS, not as
  surgery on `load`: the six level-record readers `load` calls —
  `find_timeline`, `look_timeline`, `throw_state_ticks`, `world_size`,
  `death_line`, `split_in_the_water` — moved from the root into
  `level_build.rs`, all pure moves. `load`'s body itself stayed whole
  in `World::load`: it is one interleaved World constructor, and
  cutting it into functions would be a logic rewrite, which
  `refactor` forbids; if its banding ever wants real splitting it is
  a dated `feat`-adjacent decision, not this box. The root keeps the
  frame builders; imports followed in `view`/`combat`/`entities`/
  `harness`/`flow`/`state`/tests. Seam list updated. 398 tests
  before and after.)
- [x] **D6** Presentation: `lion_playback`, `set_lion_playback`,
  `placement_sprites`, `backdrop_sprites`, `air_and_ground_sprites`,
  `build_frame`, `figure_and_interface`, `backdrop_tiles`/`backdrop_anchor`/`plane_shift`,
  `lion_sheet_name`/`lion_sheet`/`lion_body`/`row_art_state` → `present.rs`
  ("what things look like"). ~700 lines.
  `refactor[game][present]: the frame assembles in present`
  (Landed 2026-12-01: all fourteen named functions — the seven picture
  methods of `impl Game`, re-wrapped as an `impl Game` block in
  `present.rs`, and the seven free sprite/sheet/parallax readers —
  moved verbatim; byte-pure against the pre-move root apart from
  `pub(crate)`, as diffed. `BLINK_TICKS` moved with the blink pass
  that reads it, as `SCRIPT_SETTLE_TICKS` did. The present header now
  states the frame-assembly home; imports followed in `combat`,
  `harness` and the root, and the root's test module gained the
  private readers it tests. 398 tests before and after.)
- [x] **D7** Simulation methods and the free functions that already have a
  owner: `step_lion`/`step_verbs`/`step_bodies`/`step_machines`/`physics_tick`/`tick_input`/`restart_fresh_pose`/`reset_lion`;
  `start_throw`/`step_throws`/`thrown_box` → `thrown.rs`;
  `tick_gadgets`/`gadget_box`/`climb_zone`/`ground_line_*` → `gadgets.rs`;
  `power_effects`/`grant`/`start_powers`/`steer_input`/`ARMOR_*` → `powerups.rs`;
  `find_timeline`/`look_timeline`/`object_state_timeline`/`climb_pace_*`/`offered_climb_pace`/`stretch_deflation` → `playback.rs`;
  `start_pry`, `water_this_tick`, `push_lion_off_bodies`, `boxes_hit` →
  `mechanics.rs`/`combat.rs`. ~1,000 lines, one commit per receiving module:
  `refactor[game][verbs]`, `[thrown]`, `[gadgets]`, `[powerups]`, `[playback]`
  (Landed 2026-12-01 as six per-receiver commits — `[verbs]` `[thrown]`
  `[gadgets]` `[powerups]` `[playback]` and a sixth `[combat]`/mechanics
  one the box's last line implies. Every move byte-pure against the
  pre-move root except `pub(crate)`; helpers moved with what reads them
  (`throw_hand`/`THROW_HAND`, `gadget_touches`/`in_reach`, `ARMOR_*`,
  `MAX_LIVES`, `OFFERED_CLIMB_FLOOR_*`, `LionBox`), per the
  `SCRIPT_SETTLE_TICKS` precedent. Two named items stay at the root
  on purpose: `physics_tick` and `tick_input` ARE the fixed-step
  scheduler and the latches' read-out that `frame()` drives — the
  seam list and this plan's own §Game flow keep them with the loop;
  and `step_bodies`/`step_machines` stayed with that scheduler for
  the same reason, as its two body- and machine-phases. D8 places the
  key handlers beside their owners. 398 tests, before, after each.)
- [x] **D8** `on_key` (147 NLOC over 1601-1809, CCN 67): the dispatch stays with
  the state
  that owns the window; each action's handler moves to the module that owns the
  action; `keymap.rs` remains the table of what a key *can* mean. ~250 lines.
  `refactor[game][input]: key meaning stays in the key map, handling goes to its owner`
  (Landed 2026-12-01, one commit — the quoted subject is 74 chars, so the
  landed one reads "key map keeps meaning; handling to its owner" to satisfy
  the 72-char hook. The dispatch and every condition stayed
  verbatim in `on_key`; three handlers moved to their owners — `lion_key`
  (lion.rs), `view_key` + `set_view` (view.rs), `toggle_music` (sound.rs).
  The state-screen arms, Reset Lion, ToggleFullscreen and Quit are the
  window's and the flow's and stay in the dispatch. Edge conditions read
  the dispatch's own `fresh`; bodies otherwise byte-identical apart from
  `pub(crate)`. 398 tests, before and after.)
- [x] **D9** `mod tests` (5951-9425, 3,475 lines, 80 tests) distributed to the
  modules under test, most of it into the `tests.rs` files D1-D8 created;
  `docs/architecture.md` "each carrying its own tests" stays true. One commit
  per receiving module.
  (Landed 2026-12-01 as fourteen per-module commits — thrown, sound, config,
  harness, playback, combat, lion, level_build, entities, powerups, creatures,
  gadgets, present, flow. Sixty-five tests moved, bodies verbatim; thirteen
  stay at the root because the free helpers they test (`take_presses`,
  `pickup_sound`, `draw_order`, `is_decor`, `rides_a_plane`, `frame_box`,
  `object_picture_box`, `step_machinery`, `lake_answers_what_it_held`, the
  loop's own `done`/`framed_start` law) are root-owned and were never
  assigned a home by D7/D8. Fixtures moved with their tests
  (`attack_rows`/`hands_off_rows`, `lion_on_ladder`+`LADDER`, `wf`, `plan`,
  `column_row_at`, `belt_bundle`, `ground_at`, `palm_at`); `zaria()` is a
  per-module copy, the pattern `items.rs` already kept. Two root helpers
  became `pub(crate)` so their modules' tests can ask them
  (`object_picture_box`, `attached_pictures`); `START_LIVES` moved to
  `powerups.rs` beside `MAX_LIVES`, one law. 398 tests, before, after
  each.)

Left behind in `main.rs`: `main()`, the `ApplicationHandler` impl, `App`
(~250 lines). Then update architecture.md: the diagram, the seam list, and the
"What is built and what is planned" paragraph.

## Phase E — The two hot functions

- [x] **E1** `combat.rs::step_fight` — 280 NLOC, CCN 70, 22 parameters:
  Introduce Parameter Object into the existing `FightKit`; the branches stay
  verbatim. `refactor[game][combat]: the fight's state is one kit, not twenty-two arguments`
  (Landed 2026-12-02. The plan's quoted subject is 78 chars, so the landed
  one reads "pass the fight's state as one kit" to satisfy the 72-char hook.
  The parameter object is `combat::FightState<'a>`: it stands on the
  existing `FightKit` — the kit's own part is the borrowed
  `Option<&FightKit>` field — and carries the world's other eighteen
  fields as one borrow each, disjoint at the single call site
  (`tick_audio_edges`), nothing owned, nothing reordered. `step_fight`
  opens by naming its fields back, so the body is verbatim: the old and
  new bodies diff byte-identical apart from the parameter preamble.
  Measured after (`uvx lizard`): `step_fight` 276 NLOC, CCN 70 unchanged
  (the branches were not touched — that is E1's ask, not a miss),
  parameters 22 → 2 by lizard's count (19 names → `lion` + the kit);
  the `#[allow(clippy::too_many_arguments)]` is gone. One stale
  citation fixed in passing: a `lion.rs` comment naming
  `main.rs::FightKit` now names `combat::FightKit`. 398 tests before
  and after (the known-flaky `the_last_life_brings_up_the_main_menu`
  failed once in three full-suite runs, passed in isolation and in the
  other two — the C2 box's recorded flakiness, unchanged by this
  commit); clippy warning-free; golden and accept diffs empty.
  `architecture.md`'s "Planned, not fact" now names only `Lion::step`.)
- [x] **E2** `lion.rs::Lion::step` — 390 NLOC, CCN 131, the worst function in
  the repo. First confirm every verb has a pin among the 61 lion tests and the
  golden anchors, and add characterization pins where one is missing; then
  extract one function per verb (`step_walk`, `step_jump`, `step_climb`,
  `step_swim`, `step_fight_hand`, …) behind a single dispatch; the row and
  tempo interactions stay in the caller so every `rows::` call keeps naming its
  scale (the law from A1). One commit per verb. Any golden diff: stop.
  `refactor[game][lion][verbs]: one verb per step` ×N — after D7.
  (Landed 2026-12-02 as fourteen verb commits, no golden or accept diff at any
  of them. **The pin audit came back complete — no characterization pins were
  missing**, so no test commit was needed: departure and the post-departure
  hold by `the_departure_runs_the_platformer_out`; the deflation by
  `a_lost_life_deflates_him_before_the_next_one_runs` and
  `a_key_skips_the_deflation`; the water states, their carry, exit point and
  turn by `being_taken_into_the_water_costs_him_life_once_per_plunge`,
  `a_fall_takes_him_at_its_head_and_asks_for_its_cost_once` and
  `the_water_takes_him_only_where_the_level_puts_its_box`; the chisel by
  `the_pickaxe_place_carries_him_up_the_rock_and_out` with its two siblings;
  the walkman by `the_walkman_sits_him_down_holds_until_asked_and_stands_him_up`;
  the hit clocks by `a_hit_takes_energy_and_answers_with_his_own_dostal` and
  the pickaxe i-frame tests; the swing by twelve chain tests; the planted
  gestures by `the_stone_gesture_is_planted_and_runs_its_own_length` and
  `the_throw_gesture_runs_the_rows_its_record_writes`; the climb by five;
  the jump by `coyote_time_graces_the_ledge_escape_for_12_ticks`,
  `buffered_press_fires_on_landing` and the apex tests; the walk and move by
  `lands_and_walks_on_the_ground`, `the_level_walls_stop_the_walk_at_their_faces_and_are_crossed_above`
  and the palm-crown landing; the dive trigger by the four running-fall tests;
  the look intents by their two; the wind tool by
  `the_tool_key_at_nothing_holds_the_tool_out_until_the_key_is_let_go` — over
  all of it the `opening-cat`/`opening-climb`/`opening-rest` golden routes.
  **Measured after** (`uvx lizard`, same invocation as before): `Lion::step`
  390 NLOC / CCN 131 → **25 / 11**, a pure dispatch — six state guards, four
  sequential calls, the raw-key reads, the tool-end and the FC carry — with
  fourteen verb functions below it: `step_departure` 12/3, `step_deflation`
  10/2, `step_departed` 3/1, `step_swim` 47/11, `step_chisel` 31/6,
  `step_walkman` 32/19, `step_hit` 12/5, `step_fight_hand` 58/15,
  `step_gestures` 38/13, `step_climb` 74/29, `step_jump` 27/11,
  `step_walk` 16/10, `step_move` 44/9, `step_dive` 9/6. Largest residue:
  `step_climb` 74 NLOC — over the register's NLOC-60 line, inside its CCN-20
  one and well under the no-CCN>40 definition-of-done; it is the G1 ratchet's
  first honest number (or a later split of the grip, which is a decision, not
  this box). The guard order inside `step` is untouched; every block moved
  verbatim (each diffed against its pre-move text: only `return` → `return
  true`, the shadow's reference becoming a `StepInput` copy — the struct is
  `Copy`, every later use a read — and comment relocation). No `rows::` call
  exists in `step` or its verbs; the clock law is restated at the dispatch.
  Repo-wide, the plan's instrument (`src/` over CCN>20 or NLOC>60): 60 before,
  60 after — `Lion::step` leaves the list, `step_climb` joins it; total NLOC
  +65, all of it the E1 parameter object and the fourteen function boundaries
  the boxes asked for. 398 tests before and after; every commit clippy-clean
  with empty golden and accept diffs.)

## Phase F — Remaining file-size items

- [x] **F1** **DECIDE.** Split `ROADMAP.md` (1,543 lines / 101 KB, 129
  commits) into `docs/roadmap/index.md` + `v0.1.md`, `v0.2.md`, `v0.3-0.9.md`,
  `v1.0.md`, `v1.x.md`; the root file becomes a short index whose `(live: …)`
  entries still resolve. Update `AGENTS.md`'s ROADMAP wording, the README docs
  table, and every `ROADMAP v0.x` citation in code comments. Recommend
  `docs/roadmap/`, since AGENTS.md says documentation lives in `docs/`.
  (Landed 2026-12-02 as decided in §Decisions (dated 2026-12-01): the root
  file is gone; `docs/roadmap/index.md` carries the preamble, the v0.0
  baseline and the pointer table with the `⬅ next` marker, and the version
  scopes moved VERBATIM — each body diffed byte-identical against the old
  lines, the only edits the section headings going `##`→`#`, the `⬅ next`
  marker moving to the index, and two markdown links in v0.2 re-pointed
  `docs/architecture.md`→`../architecture.md` for the new depth. The three
  `(live: …)` markers moved with their bullets and still name live paths.
  Citations: `grep -rn 'ROADMAP' .` (excluding `.git`, `docs/JOURNAL.md`,
  `docs/archive/` and this plan) now answers nothing — 15 code-comment
  citations (ll_cook lib, lion, powerups ×2, levels ×3, menu ×3, ll_game lib
  ×2, state, flow ×2), 2 in `scripts/accept.sh`, and the AGENTS/README/
  CONTRIBUTING/architecture/asset-pipeline/engine-conventions/
  testing-and-harness mentions all name `docs/roadmap/…` paths. The JOURNAL's
  two dated mentions stand untouched (dated records).)
  Commit: `docs[repo]: the roadmap splits by version`
- [x] **F2** Record why the cooked tree keeps aliased art, so nobody redoes the
  arithmetic: 135 sheet PNGs, 97 unique, 36 duplicate groups, 786,250 bytes
  duplicated = 768 KiB of 4.33 MB of sheet bytes (18.2%). **Recommendation: do
  not dedup** — content-addressed names plus manifest indirection would be a
  `FORMAT_VERSION` bump and a less inspectable bundle, to save 768 KiB. Say so
  in `docs/asset-pipeline.md`, with the trigger to reopen: sheet bytes past
  ~20 MB or a per-level bundle that no longer fits the download budget.
  (Landed 2026-12-02 as `docs/asset-pipeline.md` §The tree keeps aliased
  art. The arithmetic was re-run, not copied: 135 PNGs, 97 unique, 36
  groups, 786,250 duplicated bytes of 4,327,036 PNG bytes = 18.2% — all
  five numbers equal the 2026-12-01 audit. The duplicate pattern is named
  concretely (the boulder's `k1.png`/`kamien_k1.png`, `zaria.png`/
  `bal_zaria.png`, `plan5.png`/`pict_plan5.png`): the level's own records
  key one art under class-name and stem, and the bundle names sheets by
  those keys. The decision (no dedup) and both triggers stand in the doc;
  it names no plan box, per this file's own rule about citing it from
  topic docs.)
  `docs[cook]: why the cooked tree keeps aliased art`
- [ ] **F3** **DECIDE — and the answer is very likely "no".** Measured
  2026-12-01: the pack is 57.2 MiB, `.git` is 132 MB, of which 73 MiB is 2,724
  loose objects that were never gc'd — so the first move is `git gc`, and the
  second is **J6**, which removes the six originals that account for 54.4 MiB of
  the 57.2 MiB pack. After J6 this repository is a few MiB and git-lfs is a
  mechanism in search of a problem. What could still make it worth revisiting is
  the cooked films: they are verbatim originals inside the bundle (25 MB for
  ZARIA, ~83 MB more as the remaining levels land). If that growth is ever the
  pain, the honest choices are LFS on `assets_cooked/**/*.is` or a per-level
  asset download — and note the tension before choosing either: the goldens and
  `accept.sh check` read those files, so an LFS checkout becomes a prerequisite
  for the harness. One history rewrite, at J6 — not two.
  `chore[repo]: large cooked assets move to LFS` (only if the films hurt)
- [ ] **F4** Move `creatures.rs::step` (157 NLOC, CCN 53, switch-on-species)
  out of this plan and into the v0.3 roadmap as its first task: it becomes
  cheap exactly when the next levels' animals arrive. `docs[repo]`

## Phase G — Guardrails

- [x] **G1** `scripts/size.sh` — a size ratchet in the existing `scripts/`
  style (bash, a `record`/`check` pair like `accept.sh`), over
  `uvx lizard --languages rust` (1.26.1, verified to run offline from the local
  uv cache). Baseline, measured today: 59 functions in `src/` over CCN>20 or
  NLOC>60 (ll_format 10, ll_cook 10, ll_render 4, ll_game 35), 18 of them over
  100 NLOC. Budgets go in a file a shell can read — `scripts/size-budget.tsv`
  (path, max file NLOC, max function NLOC, max CCN) — **not** RON: RON needs a
  parser and this is bash. Cover `tests/` and `tests.rs` too: a 2,749-line test
  file is still a file. Wire it into `scripts/accept.sh check` — there is no CI
  (no `.github`, only `.githooks/commit-msg`), so the accept harness *is* the
  gate. A second axis, cheap and worth having after J6: the weight of the tree
  itself — the largest file in `HEAD` (`git ls-tree -rl HEAD`), failing on a new
  file over a stated ceiling, so an 84 MB original cannot quietly come back.
  Set the budgets **after** Phase D, so the check is honest; ratchet down
  as E lands. Document it in `docs/testing-and-harness.md`.
  (Landed 2026-12-02. The box's baseline numbers were read before D and E
  ran; the honest numbers it lands with, same instrument: 60 functions in
  `src/` over CCN>20 or NLOC>60 (E2's own after-number, re-measured: 66
  including `tests/`), 16 of them over 100 NLOC in `src/` (18 including
  `tests/`). The ratchet records per file its raw lines, its largest
  function's NLOC and its CCN — the box's column shape with raw file
  LINES where it said file NLOC, because `wc -l` is the tool a bash gate
  has and the box itself counts test files in lines; function numbers
  from `uvx lizard==1.26.1`, pinned, offline from the uv cache. 78 files
  record within budget at landing (largest file 3,381 lines; largest
  function 385-NLOC at CCN 70 — the World::load constructor D5 named as
  staying whole). The `*` row carries the shared function budget (100,
  the number G3 mirrors into clippy.toml; the disagreement check is live
  the moment that file exists, and a per-file budget above the shared
  number needs a named `#[allow(clippy::too_many_lines)]` in that file
  — the ratchet is never looser than the lint). The `tree` row: no blob
  in HEAD over 20 MiB — between the largest thing shipped (koniec.is
  riding the bundle, 18,789,872 bytes) and the largest original J6
  removed (INTRO_P.IS, 28,739,392 bytes). Wired into `accept.sh check`
  as its final `== guardrails ==` step. Proven by breaking it: +1 line
  in cli.rs → "is 349 lines, over its budget of 348"; a 1 MiB ceiling →
  "HEAD carries a 18789872-byte blob … over the tree ceiling"; a new
  `.rs` → "no budget row — a new file is budgeted by review, not by
  silence". All restored, and the guardrail is green inside accept.
  Verified: 400 tests (the known-flaky windowed test failed once in the
  three full runs and passed in all others — the flakiness C2 recorded),
  clippy warning-free, golden and accept diffs empty.)
  `chore[harness]: a size ratchet in the accept harness`
- [x] **G2** `scripts/refs-check.sh` — fail on any reference to a path that is
  not in the tree: a `docs/…md` link, an `ADR NNNN`, a retired plan's phase ID
  (`REFACTOR-PLAN P5`, `§6`), a test name that no longer exists, **and any path
  that leaves the repository** (`LL_RECOMPILE/…`, `/home/…/other-project/…` in
  code, scripts or docs — J4's rule as a check rather than a habit). This is
  the guard against the Phase B rot, and it matters more once ADRs are gone and
  citations point straight at docs. A few paths are exempt by design —
  `docs/JOURNAL.md` and `docs/archive/**` are dated records and are allowed to
  name things that no longer exist; `docs/structure-plan.md` is exempt while it
  is live, since its subject is partly those very references (I3 removes it, and
  with it the last mentions). Everything else must resolve. Wire it into
  `accept.sh check`.
  (Landed 2026-12-02, as the second step of `accept.sh check`'s
  `== guardrails ==` block, after the size ratchet. It reads the 106
  tracked `.rs`/`.md`/`.sh`/`.toml` files minus the exempt ones the box
  names, plus `.opencode/**` (editor tooling) and the script itself —
  its lines are the patterns it rejects, so a self-scan would only
  restate the rules. The box's list, item by item: markdown links
  resolve relative to the file holding them; `crates/`-`docs/`-`scripts/`-
  `assets_cooked/` path tokens resolve from the root, and in `.rs` only
  comment text is read because a path in a string literal is data its
  test already checks; `ADR NNNN` and `docs/adr/` refuse; the retired
  plan refuses unless named as `docs/archive/REFACTOR-PLAN.md` — the
  qualified `docs/archive/REFACTOR-PLAN.md P4` form the tree already
  uses resolves, a bare `§N` does not, and a phase ID standing alone
  inside a comment is prose this check does not follow across lines (a
  wording sweep, not a citation check); test names are read in the
  descriptive shape only (four words or more), because short
  snake_case is RON fields and the original's own symbols
  (`FUN_00053ae0`, `ll_seq_shape_push2`); a line carrying such a
  reference on purpose marks itself `refs-check: named exception`;
  commit SHAs resolve through git or as a prefix of a
  `docs/archive/j6-sha-map.tsv` pair, and a hex token written with `…`
  is a content hash, not a pointer. It found seven true things on its
  first run and all are fixed here: a lion-test comment citing
  `three_presses_in_series_are_three` for a test renamed
  `..._blows_in_series`; the v0.2 record naming `keep_time_with_the_tune`
  and `back_up_frames`, both retired by the later deflation fix,
  re-pointed at `stretch_deflation`; the retired climb test's name
  cited as if live in a code comment and in the v0.2 record, both now
  citing the commit that retired it (`2a1b081`); the flow test's header
  carrying `§6`; and the made-up absolute bundle path the level-chain
  test tries, now a named exception. Proven by breaking it: one probe
  paragraph (dead link, dead path, `ADR 0007`, `REFACTOR-PLAN P5`,
  `§7`, a test name that never existed, `/home/someone/else/project`,
  `deadbeef9`) → `refs: 8 dangling reference(s)`; the marker in place
  spares its own line and still refuses the sibling-checkout and
  work-order mentions beside it. All restored; the three `.rs` files
  whose comment lines grew are re-recorded in `size-budget.tsv` by this
  same commit — the ratchet doing its job. Verified: 400 tests, clippy
  warning-free, `golden.sh check` and `accept.sh check` byte-identical,
  both guardrail lines green inside accept.)
  `chore[harness]: citations must resolve`
- [x] **G3** Enable the length lint, last, and share one budget with G1: set
  `max-lines` in `clippy.toml` and add `#![warn(clippy::too_many_lines)]` to
  the four crate roots. Expect roughly 18 warnings on today's tree (lizard's
  measure of >100 NLOC: ll_format 3, ll_cook 5, ll_render 1, ll_game 9) — get
  the true count by running clippy with the lint on *before* choosing the
  number, since clippy counts differently. AGENTS.md requires warning-free
  clippy, so this cannot land before D; any survivor after D and E carries a
  named `#[allow(clippy::too_many_lines)]` whose comment names the law or the
  roadmap entry that justifies it — that allow-list is the live edge of the
  debt register, and G1 must not be looser than `clippy.toml`. A test or a line
  in `size.sh` should fail if the two budgets disagree.
  (Landed 2026-12-02, with the box's two deviations recorded. The
  threshold key is `too-many-lines-threshold` in `clippy.toml` — the
  box's `max-lines` is not a clippy key — and the level is set in
  `[workspace.lints.clippy]` (`too_many_lines = { level = "warn",
  priority = 1 }`, the explicit priority being Cargo's rule for a named
  lint beside a group), not in the four crate roots: this tree already
  inherits its lint levels there, and one spelling reaches the binary,
  example and integration-test targets too. That is what turned the
  box's estimate of ~18 into the true 17 — measured by running clippy
  with the lint on, as the box ordered: 15 in library targets, 2 in the
  cook's integration tests, across 14 files; the box's lizard split
  (3/5/1/9 = 18) is the same shape read with a different counter.
  Every survivor carries `#[allow(clippy::too_many_lines)]` with the
  law it answers to written above it — the `.IS` frame grammar, the
  `.PCM` row grammar, the MOD effect table, the cook's pass order, the
  placement records with their parent-offset law, the sprite-push
  order, the animals' and the lion's fight state machines, the GPU boot
  that opens before any window, the level load that stays one
  constructor (the archived plan's P3 law), the whole-world still, the
  key-law table, and the two cook tests whose scenario is their
  assertion. The pairing is enforced in both directions now: a
  per-file budget above the shared number without a named allow in that
  file, and an allow with no oversized function behind it, are both
  refused. All of it proven by breaking it: a 107-line function in
  `ll_render` → "this function has too many lines (107/100)";
  `clippy.toml` at 120 → "the budgets disagree: the budget shares 100,
  clippy.toml enforces 120"; one allow removed from `pcm.rs` →
  "budgets a function of 121 over the shared 100, but carries no named
  allow"; an allow planted in a file with no oversized function →
  "the exception is dead; take it out". Restored, and the fourteen
  files' grown line counts re-recorded by this same commit. Documented
  in `docs/testing-and-harness.md` ("The length lint, at the
  ratchet's number"), and the phase closed with a dated entry in
  `docs/JOURNAL.md`. Verified: 400 tests, clippy warning-free with the
  lint on, `golden.sh check` and `accept.sh check` byte-identical,
  both guardrail lines green inside the gate.)
  `chore[repo]: the length lint is on, with one shared budget`

Each paydown needs the guardrail that stops it coming back, or the next
feature re-creates it. The pairing, so none is left implicit:

| Paydown | Guardrail that holds it |
|---|---|
| D — `main.rs` split | G1's per-file budget on every file; G3's length lint. A 9,000-line file may not reappear, and if a new 2,000-line module appears instead of nine 300-line ones, the check says so |
| E — the hot functions | G1's per-function NLOC/CCN ceiling, ratcheted as each verb is extracted; any exemption names a law |
| C — test placement | G1 covers `tests/` and `tests.rs`: a 3,000-line test file fails the same check as a 3,000-line source file |
| A, B — citation rot | G2, run from `accept.sh check` |
| H — catalog invariants | the H2/H5 tests themselves, plus the level-adding seam test `level_seam.rs` already pins; a wrong `levels.ron` becomes a red test, not a game bug |
| J — self-contained inputs, originals out of history | G2 rejects any path that leaves the repository, and `docs/provenance.md` carries a sha256 for every input the cook reads, so a substituted or edited original fails a pin instead of passing quietly; G1's largest-file-in-`HEAD` ceiling means a removed 20 MB original cannot come back by accident |
| the plan itself | Phase I: the file is deleted, refs-check proves nothing points at it, and the numbers are recorded before it goes |

## Phase H — The level catalog

What is right and must stay: the catalog is data and the menu *is* the catalog
(no hidden filter); unknown fields are refused at every level
(`deny_unknown_fields`); an unknown slug is refused by naming what exists; the
`next()` chain is answerable from the list alone; `the_shipped_catalog_names_what_exists`,
`a_level_is_asked_for_by_path_or_by_slug`, `the_next_level_is_the_catalogs_order`
and `a_typo_anywhere_in_the_catalog_is_refused` already pin it.

What to fix, ranked:

- [ ] **H1** The rules contradict each other. `assets_cooked/levels.ron` and
  `assets_cooked/bake_laws.ron` are **authored** files inside the directory
  AGENTS.md says must never be hand-edited: "Never edit `assets_cooked/` by
  hand" next to "Adding a level = its data + one `assets_cooked/levels.ron`
  entry". Nothing generates `levels.ron` (no writer in `ll_cook`), and
  `bake_laws.ron` is an *input* to the cook that lives in the cook's *output*
  directory — which is why `level_seam.rs` must read the laws out of the
  shipped tree before cooking into a staged one. Decide one shape (DECIDE, then
  one commit each):
  - **H1a (recommended)** move the authored files out of the generated tree:
    `catalog.ron` and `bake_laws.ron` at the workspace root, or
    `cook/{catalog.ron,bake_laws.ron}`; `assets_cooked/` becomes purely
    generated output and the AGENTS.md sentence stops being a lie. Touches:
    `levels.rs:46` (`Catalog::FILE`), `bake_laws.rs` load path, the `ll_cook`
    CLI's `--bake-laws` default (`cli.rs:49`), `scripts/accept.sh`,
    `scripts/recipes/*.sh`, `level_seam.rs`, `opening_flow.rs:41,417`,
    `docs/asset-pipeline.md` (including line 363, which asserts the tree is
    never hand-edited), `docs/architecture.md`, `AGENTS.md`, `README.md`.
    `refactor[cook]: authored cook inputs move out of the generated tree`
  - **H1b (cheaper)** keep the layout and state the exception honestly:
    "`assets_cooked/` is generated, except `levels.ron` and `bake_laws.ron`,
    which are authored and never generated." Fixes the rule, not the commingle.
    `docs[repo]: name the authored files in the cooked tree`
- [x] **H2** The catalog's duplicated facts are unpinned. `slug`, `name` and
  `path` encode the same thing twice (the slug IS the directory name, the path
  is `assets_cooked/<slug>` by convention) and `name` also lives in
  `manifest.level.name`, which the cook writes from `--level`. No test checks
  `slug == path.file_name()`, `path == assets_cooked/<slug>`, catalog `name ==
  manifest.level.name`, or slug uniqueness. Extend
  `the_shipped_catalog_names_what_exists` in `levels.rs:115` to read each
  listed bundle's `manifest.ron` and check all four. Cheapest real fix in the
  plan: it turns a hand-edited file into a checked one, at 12 entries' worth of
  risk in v0.3. `test[game][levels]: the catalog matches the bundles it lists`
  (Landed 2026-12-02: the one test now walks EVERY entry, not only the
  default, and asserts all four — the slug equals `path.file_name()`, the
  path equals `assets_cooked/<slug>`, the catalog's `name` equals the
  `level.name` the cooked bundle's own `manifest.ron` carries (read with
  `ll_cook::manifest::Manifest`, the type the loader uses), and a slug is
  never listed twice. The shipped catalog answers as written — one entry,
  every fact holds — so nothing had to be fixed in the data. No test added:
  398 before and after, clippy warning-free, `golden.sh check` and
  `accept.sh check` byte-identical with no warn lines.)
- [ ] **H3** Shrink the data, once the checks exist. With H2 in place, `path`
  and `name` become derivable: keep `slug`, derive `assets_cooked/<slug>`,
  take the display name from the manifest, and keep `path`/`name` as optional
  `#[serde(default)]` overrides for a staged tree (which is exactly what
  `level_seam.rs:45-51` hand-edits today). Contract discipline: the additive
  fields carry `#[serde(default)]` per AGENTS.md; the catalog has no
  `format_version` of its own, so state in `docs/asset-pipeline.md` that the
  catalog schema is pinned to the crate, not versioned like a bundle.
  `refactor[game][levels]: a level entry is its slug`
- [x] **H4** `levels::next()` matches on `l.path == current`
  (`levels.rs:70`), where `current` is `args.bundle()` — a user-supplied
  `--assets` string or the catalog's own path. Any spelling difference
  (`./assets_cooked/zaria-01`, an absolute path, a symlink) silently means
  "there is no next level", which reads as a game-flow bug instead of a data
  bug. Make `bundle()` return the resolved `Level` (identity, not just a path)
  so the run carries its slug, and chain on slug. Pin it with a test using a
  differently spelled path. `fix[game][levels]: the level chain follows the slug, not the spelling`
  (Landed 2026-12-02. `bundle()` answers a `Resolved` — the bundle exactly as
  the command or the catalog spelled it, plus the slug of the level it stands
  on, `None` for a raw bundle the catalog does not list — and `slug_of` is
  the one reading of the convention H2 pins (the slug IS the bundle
  directory's name), which is what makes every spelling of a directory the
  same level without touching the filesystem. `Args` carries the slug in an
  `#[arg(skip)]` field — not a flag, so the CLI's truth is still `Args` with
  nothing added — stamped once by `run()` (both the catalog branch and the
  raw door) and restamped by `start_level`, which now takes the level and
  writes slug and bundle together so they cannot point apart; `next` takes a
  slug. Red before green, on the pre-fix tree: `--assets
  ./assets_cooked/zaria-01` through `bundle()` and `next()` answered `None`;
  the same ask is now `the_chain_follows_the_slug_not_the_spelling_of_the_path`
  (`./`, a doubled slash, a trailing slash, an absolute path) and answers
  `zaria-02`, with the bundle still opened exactly as spelled. Verified: 399
  tests (one added), clippy warning-free, `golden.sh check` and
  `accept.sh check` byte-identical with no warn lines, and the raw door by
  hand — `ll_game --seed 0 --mute --assets ./assets_cooked/zaria-01 --shot`
  → `loaded level ZARIA.01`, the log identical to the `opening-rest` anchor
  and the picture hash `b86343d2…`, the anchor's. `architecture.md` now names
  the slug as what the chain follows (it said "the running bundle").)
- [x] **H5** Order is implicit file position, which is fine for one entry and
  thin for twelve. Before v0.3 lands the remaining levels "grouped by world",
  add an explicit check that the catalog's order matches the authored
  `WORLD.NN` numbering (the same reading `levels.rs:59-68` documents), and add
  `world: #[serde(default)]` when the menu actually groups by it — data, not
  `ll_game` changes, per the seam that `level_seam.rs` pins.
  `test[game][levels]: the catalog's order is the authored order`
  (Landed 2026-12-02, the check only: the `world:` field still waits for the
  menu that groups by it, which is what this box says.
  `the_catalogs_order_is_the_authored_order` reads the shipped file with the
  reading `next` documents — every name is `WORLD.NN` with a two-digit
  number, one world's levels stand together, and inside a world the numbers
  rise — and answers `Ok` for the shipped catalog. The reading is a helper
  inside the test, so the test also shows it refusing the three ways an
  order goes wrong (`ZARIA.01, RAN.01, ZARIA.02` — a world split down the
  file; `ZARIA.02, ZARIA.01` — numbers out of their order; `ZARIA.1` and
  `ZARIA` — a name with no authored number) and declining to refuse a gap
  (`ZARIA.01, ZARIA.03` — an unregistered level is simply not a listed one).
  What the check deliberately does not decide is which world follows which:
  the ROADMAP leaves `RAN.01`, `KARA.07`, `MKARA.07` to be placed when the
  JUNCTION hub lands, and a world numbering invented in a test would be a
  claim the data has not made. 400 tests, one added, all green; clippy
  warning-free; `golden.sh check` and `accept.sh check` byte-identical, no
  warn lines.)
- [ ] **H6** The catalog path is working-directory relative (`levels.rs:46`),
  so the game only runs from the workspace root; tests route around it with
  `CARGO_MANIFEST_DIR` and `level_seam.rs` needs `current_dir(&staged)`.
  **DECIDE**: resolve upward from the executable, or accept an explicit
  assets-root. Note AGENTS.md says "don't invent CLI flags" — the flag is a
  proposal needing a decision, and a new flag means the flag table in
  `docs/testing-and-harness.md` and the "truth is `Args`" rule both move. Tied
  to C4: a library target makes a root-parameterised loader trivial
  (`ll_game::run(root, args)`), which is why C4 decides first.
  `refactor[game][levels]: the catalog is found, not assumed`
- [ ] **H7** `docs/asset-pipeline.md:281-289` states two rules side by side and
  never reconciles them: "every addition bumps the version and carries
  `#[serde(default)]`, so an old bundle still parses with engine defaults" and
  "the loader refuses a mismatched bundle outright" (`assets.rs:22` is exact
  equality). So an old bundle that would parse is still refused and must be
  re-cooked. Say which rule governs and why: either "one engine, one format —
  re-cook, and the version number exists to make a stale bundle loud" (cheap,
  honest, recommended for a one-level tree), or widen the gate to a supported
  range (`MIN_FORMAT <= v <= FORMAT_VERSION`) and name what the floor tolerates.
  Whichever way, the reason goes in the doc — this is the class of decision the
  retired ADR mechanism used to hold.
  `docs[cook]: the format gate and why it is exact`

## Phase J — The original game's tree stops being a neighbour

The user's ask, stated as a law: **this repo carries the assets it needs, in
this project's own shape, and documents where each one came from in the original
game.** It never depends on, or names, a sibling working copy. Provenance is
required; a path into someone else's checkout is not.

Measured 2026-12-01 — the dependency is smaller than it looks:

| What this repo reads outside itself | Size | Status |
|---|---|---|
| `data/{ETAPY,ANIMACJE,SOUND,INTRO_P.IS,LOGO.IS,PRAWA.IS}` | 84 MB | **already here**, and byte-identical to the CD tree's copies (sha256 of all six matches `…/LL_CD/LEO/`) |
| `assets_cooked/zaria-01/films/{koniec,zaria1}.is` | 25 MB | **already here**, byte-identical to the original `KONIEC.IS` / `ZARIA1.IS` — films ride the bundle verbatim, so a cooked level's films need no second copy |
| `LEO_HDD/ETAPY` + `LEO_HDD/ANIMACJE` | 252 KB + 1.96 MB | **missing.** A different, much smaller file than the CD's (different sha256): the level's text layer — `ZARIA1.DES`'s `belka.des`, `sample.des` |
| `LEO/LEVELDES` | 431 MB file | **missing, but almost nothing inside it.** `ll-cook dump` says `actual=17` records: 15 chapter `.DES` (0x1b2–0x1f0 bytes each) plus `ENG`/`GER`/`POL`/`POL.ORG` — about 9 KB of content in 431 MB of gap (`data@0x19b9b194`) |
| the films this repo does not carry yet | ~83 MB | `LEO/` holds 15 `.IS` films, 141 MB. Five are already here (3 in `data/`, 2 verbatim in the cooked bundle); the other 10 — AUTORZY, ENA1, ENA2, KADMAR1, KADMAR2, KARA, LONA, RAN, SADES, ZARIA2 — total 82,765,826 bytes and are needed only when their level cooks, after which the bundle carries them verbatim, as with ZARIA |

What those bytes cost git, measured 2026-12-01 with `git verify-pack -v
.git/objects/pack/*.idx`, `git cat-file --batch-check` over
`git rev-list --objects --all`, and `git count-objects -vH`:

| | working tree | blobs in history | compressed |
|---|---|---|---|
| `data/` — the six originals | 84 MB | 6 (one version each) | **54.4 MiB — 95% of the 57.2 MiB pack** (INTRO_P.IS 28.7, ANIMACJE 11.6, ETAPY 9.6, SOUND 5.0, LOGO.IS 1.2, PRAWA.IS 1.0) |
| `assets_cooked/` | 31 MB | 208 (re-cook versions accumulate) | 25 MB of it is the two verbatim films; the rest is code-sized |
| code, docs, scripts | ~2 MB | ~1,200 | under 3 MB |
| `.git` total | — | — | **132 MB**: pack 57.2 MiB + 73 MiB of loose objects (2,724, never gc'd) |

So this repository's size *is* the original game's raw blobs, and the derived
stuff — the part that is this project — is under 3 MB compressed. That is the
arithmetic behind J6: the originals come in, get used once, and then leave the
history as well as the working tree.

So the genuinely external input for the levels that exist here is about
**2.2 MB plus 9 KB**; the films for the levels that do not exist here yet are
~83 MB and arrive one level at a time, inside their bundle. And the picture is
worse than the size suggests: `ll_cook` cannot run on a fresh clone at all,
and `zaria1_the_chapter_film_decodes_frame_for_frame` (`is.rs:63`) and
`zaria1_level_descriptor_from_leveldes` (`zaria.rs:216`) **skip silently** when
the neighbour is absent — fidelity tests that can go quiet on another machine.

- [x] **J1** `docs/provenance.md` — the map, and the only place the original's
  paths appear: for every file this repo carries or needs, its path in the
  original game (CD vs HD install — say what those two trees *are*), a one-line
  description of what it is, its sha256, and where it lives here (`data/…`,
  `assets_cooked/…`, or "not carried yet"). State up front what the game is
  (Lew Leon, Longsoft, 1997, PL) and that every byte in `data/` is an
  unmodified original, with the hashes as the proof. Add the row that
  `docs/asset-pipeline.md`'s "verbatim or baked" law already draws, and point
  it here instead of restating it. Also record the open question a human owns:
  the redistribution status of carrying a 1997 commercial game's binaries in a
  public repo — one paragraph, no invented licence.
  (Landed 2026-12-01: `docs/provenance.md` created; the “verbatim or
  baked” law in `docs/asset-pipeline.md` now points there for which
  original each verbatim byte is, and the doc gains a Related row for
  the map. All measured facts re-verified on 2026-12-01: the six
  `data/` files' SHA-256 equal the CD tree's `LEO/` copies; the cooked
  `zaria1.is`/`koniec.is` equal `LEO/ZARIA1.IS`/`LEO/KONIEC.IS` by
  hash; `LEVELDES` is 431,636,667 bytes with `actual=17` records — the
  tree reads 13 chapter `.DES` + `ENG`/`GER`/`POL`/`POL.ORG`, not the
  15 `.DES` this plan's table said — totalling 12,064 bytes of content
  (`data@0x19b9b194`). Recorded for J2: `LEO_HDD/ETAPY` 252,414 bytes
  `be5d8b92…`, `LEO_HDD/ANIMACJE` 1,961,080 bytes `bc19506b…`;
  `LEVELDES` itself `b575566a…`; the ten uncarried films re-measured
  at 82,765,826 bytes, hashes recorded in the doc.)
  `docs[repo]: provenance — where every asset came from in the original game`
- [ ] **J2** **DECIDE — the shape of the in-repo inputs.** Options, with their
  cost:
  - **J2a (recommended)** make the repo authoritative and small: vendor
    `LEO_HDD/ETAPY` + `LEO_HDD/ANIMACJE` (2.2 MB) under `data/original/hd/`,
    and add `ll-cook extract --container LEVELDES`, a one-off command that
    writes the 17 records into `data/original/des/<name>` byte-for-byte plus a
    `data/original/MANIFEST.ron` (original path, sha256 of the original
    container, size, what each record is). The cook then reads the records it
    needs from here; the 431 MB file stays where it is, identified by hash.
    Cost: one small subcommand, and `pipeline.rs:66-67` gets a second search
    order (in-repo first, `--reference` as an override for re-verification).
  - **J2b** vendor the whole `LEO/` tree (600 MB). Honest, dumb, and it makes
    git-lfs (F3) mandatory, to gain 431 MB of padding nobody reads.
  - **J2c** carry nothing new and keep `--reference` external, with only the
    *name* scrubbed (`$LL_CD` everywhere, documented as a required input).
    Cheapest, but it leaves the cook unable to run on a fresh clone and the two
    fidelity tests skippable — which is the thing being fixed.
  Whatever is chosen, `AGENTS.md`'s "`data/` is read-only" sentence is rewritten
  in the same commit to say what it actually means. Under J2a/J2b: *the
  originals in `data/` are unmodified; adding a vendored input is a `chore`
  that records its hash; no file there is ever edited.* Under J2c or after J6:
  *`data/` is a **gitignored local copy** of the originals — this repository
  does not carry them; it carries their hashes and their derived output.*
  Commits: `feat[cook]: the cook reads its level records from this repo`, then
  `chore[repo]: the HD containers and the level records are vendored, by hash`
  (Landed 2026-12-01, J2a, in those two commits — `b3d143c` and the one that
  ticks this box). `ll-cook extract --container … --out data/original` writes
  every named record into its own file with `MANIFEST.ron` (container name,
  size, SHA-256, and what each record reads as — the four `ENG`/`GER`/`POL`/
  `POL.ORG` records are nested index blocks pointing at per-language *copies*
  of the descriptors, which is where the 431 MB went; `POL.ORG` matches the
  top-level set byte for byte, `ENG`/`GER` differ in authored words like
  `intro=zaria1a.pcx`, `POL` additionally names `KADMAR1.CD` and `LONA.CD`).
  Carried, measured after the fact: `data/original/hd/` 2,213,494 B (the two
  LEO_HDD twins, hashes equal), `data/original/des/` 13 files 5,902 B,
  `data/original/records/` 4 files 6,162 B, `MANIFEST.ron` 3,676 B — 2,229,234 B
  for what this repo used to read 431 MB and 2.2 MB outside itself for.
  `pipeline::run` reads `--originals` first (descriptors by `dir=`, the `hd/`
  twins) and the disc only for what is not carried; `--reference` became
  **optional**, which the plan did not say and is the honest consequence of
  J2a: with no disc the disc paths are not candidates at all, and each input's
  own gap is announced (warn for a film, stop for a level with no record).
  Verified byte-identical: `golden.sh check` and `accept.sh check` pass with
  the records read from `data/original`; `ll-cook cook --data data --level
  ZARIA.01` with no `--reference` writes 122 files, every one identical to the
  matching file in `assets_cooked/zaria-01`, and its manifest differs only in
  `films:` — the films are the one input still outside. Two findings for later
  boxes, measured the same way: `assets_cooked/zaria-01` tracks 167 files of
  which 45 (`sheets/0001.png`, `sheets/move.png`, `hud/.big_*.png`, …) are not
  written by the current cook — stale output that no manifest names; and J3's
  clean-cook leg will need the disc or the film warn, so its announced-skip
  design has to say which warn it accepts.)
- [x] **J3** Point the code at what this repo keeps. `ll_cook`'s `--reference`
  default (`cli.rs:40`) becomes the vendored path for the small records
  (`--reference` still takes a real disc copy for re-verification, and `--data`
  keeps pointing at the CD blobs — by name, as an external input, once J6
  removes them); the four test paths (`ll_format/tests/is.rs:58`,
  `ll_format/tests/zaria.rs:211`, `ll_cook/tests/cook_e2e.rs:16`,
  `ll_game/tests/level_seam.rs:22`) become the one helper from C1/C4, which
  resolves in this order: in-repo records → `$LL_CD` → not-present (skip, with
  the reason in the output, never silence); `scripts/accept.sh:32`'s default
  likewise. Before J6, this makes the record-level tests unconditional —
  `zaria1_level_descriptor_from_leveldes` needs 9 KB, not 84 MB, so it stops
  skipping for good. After J6, the tests that open the big films and the whole
  containers are external-input tests by design, and J7 is what keeps their
  substance pinned in-repo.
  `test[harness]: the record-level tests stop skipping` (Landed
  2026-12-01. The helper is per-crate — `crates/{ll_format,ll_cook,ll_game}/tests/common/mod.rs`,
  the C1 one extended with `carried`/`ll_cd`/`data_root`/`input`/
  `reference_root`/`disc_file` — because C4 (library targets) is not
  landed and a test binary is not a library: no crate can read another's
  module, and the plan's line 294 ("Never `#[path]` — the default layout
  is the convention") rules out the other way. The order and its why are
  the law now, `docs/testing-and-harness.md` §Input roots, and the three
  copies cite it instead of restating it. Measured at HEAD in a scratch
  worktree before the change: `zaria.rs`'s five reference-tree pins
  printed `skip: reference tree absent` **on this machine** — its
  `ref_tree()` joined `../../LL_RECOMPILE/LL_CD` to `CARGO_MANIFEST_DIR`
  and landed inside this repo — so one of them had never run and its
  claim was wrong: `SAMPLE.DES` asks a rate and the file's own `fmt `
  rate differs in 26 of 27 rows, agreeing only for `kilof.wav`
  (16400/16400). The pin now states that set. After: record-level pins
  unconditional (descriptors, `.PLT`/`.PAL`/`.MOV`, belts, the sound
  list, both film decodes — the films read from `assets_cooked/…`,
  which is the same bytes by the verbatim law); `cook_e2e` and
  `level_seam` need no disc; `accept.sh`'s `LL_CD` default is empty and
  its clean-cook leg runs from `--data data --originals data/original`,
  allowing only the two `carries no film` warns when no disc is named
  and saying so in its own line. `accept.sh check` passes with and
  without `$LL_CD`, and the ZARIA.02 leg that used to skip now runs;
  `golden.sh check` byte-identical; `cargo test --workspace` 393 (was
  391), clippy clean. Renamed: `zaria1_level_descriptor_from_leveldes`
  → `…_from_the_carried_record`, plus a new `the_carried_descriptor_is_
  the_record_leveldes_holds` for the disc side;
  `the_level_carries_its_title_card_and_end_films_verbatim` split into
  `the_level_carries_its_end_films_verbatim` (disc) and
  `the_level_opens_with_its_own_authored_title_card` (no disc — the
  title card is a still off the level's own `ETAPY` block).)
- [x] **J4** Remove the sibling project's name and path from this repo —
  measured 2026-12-01, 13 mentions in 8 files: `README.md:6,46`,
  `docs/testing-and-harness.md:404`, `docs/asset-pipeline.md:25,90,121`,
  `scripts/accept.sh:32`, and the four test paths above. Two of the citations
  are of a different kind and need thought, not deletion: `ll_format/tests/is.rs:2`
  credits `LL_RECOMPILE/tools/is_decode.py` and `zaria.rs:412` a count from
  `LL_RECOMPILE/tools/mod_selftest.c`. Keep the fact, drop the pointer: state
  the value as this repo's own pin (`the frame count of ZARIA1.IS is N` —
  asserted by a test), and say it came from the original's own tooling without
  naming a checkout. Add the invariant to `AGENTS.md`, next to the `data/`
  rule: *"this repo names the original game, never a sibling working copy; an
  input it needs is carried here or named by `$LL_CD` with an in-repo
  default."* `docs[repo]: nothing in this repo points at another checkout`
  (Landed 2026-12-01. `grep -rn 'LL_RECOMPILE' .` outside `.git` now answers
  only the JOURNAL's dated entries and this plan's own description of the
  work — no code, test, script, recipe or example names it. Two of this box's
  counts were stale in the harmless direction: `scripts/accept.sh:32` and the
  four test paths had already been rewritten by the earlier box, and the
  README's and asset-pipeline's absolute paths went with the cook-command
  change in the `chore[repo]` commit, since that command's `<LL_CD>`
  placeholder is what replaced them. What was left is the two citations of a
  different kind, handled as asked: the `.IS` pins are stated as this
  repository's own numbers, with the independent decoder described by what it
  is rather than by a path, and the `ZARIA.MOD` pin keeps its values (already
  asserted: 8 016 498 samples, the FNV, `loop_frame == 0`) and its cross-check
  date 2026-11-30 while losing the checkout's name. Two code comments also
  lost their citations of this plan's box numbers (`menu.rs`, `extract.rs`): a
  comment pointing at a box number goes stale the day the box is ticked, and
  this file says its rules are not for code comments. The examples were run,
  not guessed — `ll-cook cat` refuses a bare `.DES` (`not an llrs container`),
  so the descriptor example is a plain `cat` of the carried record, and
  `ll-cook cat data/original/hd/ETAPY --block ZARIA.01 belka.des` was run
  against the carried HD twin and printed the belt. The invariant is in
  AGENTS.md next to the `data/` rule, with its why in the JOURNAL entry for
  the day: a path into a neighbour's checkout is a claim about someone's disk,
  and `zaria.rs` had built `../../LL_RECOMPILE/LL_CD` inside this repository
  and printed skips that read as passes.)
- [x] **J5** Say the end state plainly, once, in `docs/asset-pipeline.md`: the
  shipped form of every asset is `assets_cooked/` — pictures cooked to PNG+RON,
  films and audio verbatim — and every byte in it traces to a named original
  record in `docs/provenance.md`. New levels arrive by that path and no other,
  which is the same seam `level_seam.rs` already pins.
  `docs[cook]: cooked bundles are the only shipped asset form`
  (Landed 2026-12-01 as `docs/asset-pipeline.md` §The shipped form, once —
  placed before the laws, since it is the sentence the laws serve. Nothing was
  decided here, which is why there is no JOURNAL entry: the paragraph restates
  the verbatim-or-baked law, the level seam and the provenance rule already in
  force, gathered once so a reader does not have to assemble them out of three
  sections. What it adds is the exception said out loud instead of left to be
  discovered — the three boot films are the one thing the *game* reads outside
  a bundle, because they belong to no level, and a launch without them is a
  documented, pinned state, not a failure. Its claims were checked against the
  tree as it is: `assets_cooked/{levels.ron,bake_laws.ron,zaria-01/…}`, the
  catalog path `ll_game` resolves (`levels.rs`'s `FILE`), and a grep for what
  reads `data/` — `menu::chain`, and nothing else.)

- [x] **J6** **DECIDE — take the originals out of the history, not just the
  working tree.** Payoff, measured: those six blobs are **54.4 MiB compressed —
  95% of the 57.2 MiB pack** — with exactly one version of each in history, so
  removing the path from history takes the pack to roughly **3 MiB**, and this
  project's own bytes (code, docs, cooked art) were never the problem.
  Preconditions, all of them hard: **J1** (provenance with hashes), **J2a**
  (the 9 KB of records and the 2.2 MB of HD containers are in-repo), **J3**
  (the code resolves there first), and **B1** (which reads
  `git show d07180d^:REFACTOR-PLAN.md` — a rewrite changes every SHA, so
  archive it first or capture the file).
  Mechanics: `git filter-repo --path data --invert-path --prune-empty --force`,
  then `git reflog expire --expire=now --all && git gc --prune=now`. Not
  installed here today (no `git-filter-repo`, no `bfg`; java exists, and the
  package is not in the offline uv cache — so this one step needs network, or
  vendoring filter-repo's single script into `scripts/`). Built-in fallback that
  works offline on git 2.56: `git filter-branch --index-filter
  'git rm -r --cached --ignore-unmatch data' --prune-empty -- --all`.
  Safety, in order: `git bundle create <backup> --all` and keep it until a
  fresh clone has verified; run the rewrite; check `git count-objects -vH`
  (target: `size-pack` a few MiB) and `git log -- data/` (target: empty);
  `git clone` to a temp directory and run the whole verification trio **on the
  clone**. Then add `data/` to `.gitignore` and say so in AGENTS.md.
  What is accepted with it — said out loud, in the JOURNAL and in
  `docs/asset-pipeline.md`: (a) every commit SHA changes, and `docs/JOURNAL.md`
  cites two real commits (`27b16b9`, `e34959a`) and `ROADMAP.md` one —
  filter-repo writes an old→new map at `git filter-repo/import_map`, so commit
  that map under `docs/archive/` and let G2 resolve old SHAs through it, which
  keeps the dated record followable; (b) everyone re-clones, and
  `git config core.hooksPath .githooks` is per-clone, so AGENTS.md's setup line
  is the only migration cost; (c) the cook stops being runnable from a clone —
  `accept.sh check`'s cook-clean leg runs where the originals are, and *announces
  the skip* rather than failing, which widens the existing "harnesses announce
  skips" rule. Do it while `main` is the only branch, which is true today
  because AGENTS.md forbids feature branches: cheap now, expensive after twelve
  levels of history have landed.
  `chore[repo]: the original game's raw blobs leave this repository's history`
  (Landed 2026-12-01, and three of this box's numbers were wrong — the work
  was right, the arithmetic was not, and the corrections are the record.
  **Mechanics:** no `git-filter-repo` and no `bfg` here, so the built-in
  fallback ran — with `--tag-name-filter cat`, which this box does not name
  and which is not optional: without it the annotated tag `v0.0` still points
  at its OLD commit and keeps tens of MiB of otherwise-dead objects in the
  pack after gc. The six paths, not `data`, in the index filter.
  **`.gitignore` names six paths, not `data/`:** this box lists J2a as a
  precondition, and J2a's `data/original/` (2.2 MB of records and HD twins) is
  tracked and must stay so — `git add data/` after ignoring `data/` would
  have silently untracked it. The empty-log check is therefore scoped to the
  six paths, and it is empty: `git log -- data/ANIMACJE data/ETAPY data/SOUND
  data/INTRO_P.IS data/LOGO.IS data/PRAWA.IS` prints nothing, while
  `git ls-files data/` lists only `data/original/…`.
  **Payoff, measured:** `size-pack` 57.22 MiB → **28.64 MiB**, loose objects
  2,948 → 0, so the six were **28.58 MiB — half the pack, not 54.4 MiB and
  not 95%**: that number counted the copies that were loose in `.git` on the
  day it was written. "A few MiB" was never reachable while the bundle carries
  its films: the two chapter films riding ZARIA.01 are **21.64 MiB of the
  28.18 MiB of blob bytes left (77%)**, and this plan decides twice to keep
  them. Everything that is this project — source, records, docs, the rest of
  the cooked art — is 5.2 MiB. F3 stays closed: 5.2 MiB of working bytes is
  nothing for LFS to carry.
  **The map:** no `import_map` exists without filter-repo, so it was built and
  verified instead of assumed — 279 pairs matched on author-date and subject
  (each key unique), and for every pair the pre-rewrite `git ls-tree -r` (from
  the kept `git bundle --all`, re-cloned into a scratch dir) matches the new
  commit's file list apart from those six paths. Committed at
  `docs/archive/j6-sha-map.tsv`; `27b16b9` → `ea48e364`, `e34959a` →
  `4e27cb54`. `main` `f845ddb` → `7b13973`; `v0.0` retargeted.
  **Verified on a fresh clone** (the bundle kept until this passed): build,
  `cargo clippy --workspace --all-targets` warning-free, and `cargo test
  --workspace` green at 393 **with no disc named** — 21 announced skips,
  counted (`ll_format/zaria` 9, `cook_e2e` 9, `ll_format/is` 2, `level_seam`
  1) — and every record/descriptor/`.PLT`/`.PAL`/`.MOV`/belt/sound-list/
  bundle-film pin running, in that case and in the other; with `$LL_CD` named,
  nothing is skipped. `./scripts/golden.sh check` byte-identical there;
  `./scripts/accept.sh check` clean with the cook reading `$LL_CD/LEO` (its own
  line says so: `containers from …/LEO, records from data/original, films from
  the tree in $LL_CD`, then every anchor `ok`); with neither, it announces
  `skip clean-cook …: the CD's containers are in neither data/ nor the tree
  named by $LL_CD`, still runs ZARIA.01's routes against the shipped bundle,
  skips ZARIA.02's with the reason, and exits 0. One thing worth knowing: the
  first accept run there aborted with no message at a route's 120 s `timeout`
  while three heavy jobs shared the machine — `anchor.sh` fails fast and says
  nothing under `set -e`. Run alone, it passes; do not blame the tree before
  ruling out the load. One test had to be re-pinned first, because the rewrite
  removed the file it read to prove its claim —
  `the_boot_chain_is_the_named_screens_that_exist` is now a fixture of names;
  see the JOURNAL entry for that day. Docs, as the §row requires: AGENTS.md
  (the `data/` invariant and the cook command), README.md (its cook recipe and
  its "read-only original data" sentence), `docs/testing-and-harness.md`
  §Input roots (step 1 now separates a carried input from a local copy),
  `docs/asset-pipeline.md` §What is not in this repository, `docs/provenance.md`
  (the six marked local-copy, and what changes if redistribution is refused),
  `.gitignore`, the map under `docs/archive/`, and the dated JOURNAL entry.
  The doc examples' absolute path to a neighbour's checkout went with the
  cook-command change rather than waiting for J4; J4 keeps the two test-file
  citations and the AGENTS.md invariant.)
- [x] **J7** Keep the fidelity pins alive without the originals: derived
  **fixtures**, a few KB each, committed under the crate that consumes them
  (`crates/ll_format/tests/fixtures/`, `crates/ll_cook/tests/fixtures/`). The
  rule that makes a fixture honest rather than a fake: it is a **byte slice of
  an original**, never a re-encoding, and its record names the original file,
  the offset and the length — so `docs/provenance.md` can say "this is
  `ZARIA1.IS` at 0..N" and the parser tests that today skip without a disc run
  everywhere. Suggested set: the head of one `.IS` (header + first frames), one
  `.MOV`/`.SEQ` pair, one MOD record slice, and the 17 `.DES` records from
  J2a. Every replaced skip is a win worth naming in the commit body.
  `test[format]: byte-slice fixtures so the format pins run everywhere`
  (Landed 2026-12-01 as a two-commit stack — `feat[cook]: extract --slice
  writes a fixture and names its origin`, then the commit this box names —
  because the rule this box asks for cannot be held by hand: the offset and
  length have to come out of the container's slot table, not from a keypress.
  **Four slices, 220,732 bytes.** The lion's `WALK.SEQ` (16,916), `IDLE.SEQ`
  (11,082) and `I.SEQ` (14,898) out of `ANIMACJE`, and `ZARIA.MOD` out of
  `SOUND` — the whole record, 177,836 bytes, which is more than "a few KB"
  because the claim worth keeping is the bit-for-bit render of the patterns,
  not the module header. `ll-cook extract --container data/ANIMACJE --out
  crates/ll_format/tests/fixtures --slice "ZARIA.01/LEW.ZAR/WALK.SEQ=…"`,
  repeatable, and re-taking a slice rewrote byte-identical files and a
  byte-identical record (verified by hash). `FIXTURES.ron` beside them is the
  machine record — container SHA-256, record path, absolute offset, length, the
  slice's own SHA-256, a one-line reading — under the same `format_version`
  discipline as a bundle manifest; `crates/ll_cook/tests/fixtures_are_slices.rs`
  reads it back with the types that wrote it and re-derives every slice from
  the original when one is on disk, so a fixture cannot drift into a fake, and
  with no original present it says which weaker check it fell back to.
  **The suggested set, changed where the tree had already answered it:** the 17
  `.DES` records and the `.MOV`/`.PAL`/`.PLT` pair were carried whole by J2a,
  so a slice of them would be a copy of a copy; the head of an `.IS` was not
  taken, because the two `.IS` pins that still skip assert whole-file totals
  (220 and 171 presentations, their audio byte counts) that no slice can
  prove, while the codec's frame-by-frame path is already pinned from carried
  bytes by the two chapter films riding the bundle; and no slice of a
  container's index, because llrs payload offsets are **absolute**, so a slice
  of a table answers `find`/`block` and fails at `payload` — the seven
  whole-container pins (ZARIA.01's layer table and its 2240×700 world, the
  `PLAN3.PCX`, the lion leaf's 27 records, the sound archive's 269 WAVs and the
  level's sound list, the descriptor re-checked against `LEVELDES`) stay
  inputs-of-the-disc and say so. Taking the idle record also produced a pin
  worth having: `IDLE.SEQ` is the plain `Dc80` dialect with a foot line that
  moves, the opposite of the walk cycle in the same leaf — so neither the
  dialect nor the anchor may be assumed about "the lion's art".
  **Measured, because "runs everywhere" is a claim about counts:** with `data/`
  emptied of the six and `$LL_CD` unset, `cargo test --workspace` is green and
  the announced skips go from 22 to 19 — `ll_format/zaria` 10 → 7 (exactly the
  three converted pins), `ll_format/is` 2, `cook_e2e` 9, `level_seam` 1,
  unchanged by design. This corrects the J6 box's "21 … (zaria 9, cook_e2e 9,
  is 2, level_seam 1)": the count is 22 and zaria's is 10, because one test
  names two missing inputs, and because a `--nocapture` run writes a test's own
  output onto the harness's `test …` line — count with `grep -o 'skip:'`, never
  `grep '^skip:'`. §Input roots now carries both the numbers and the counting
  rule; §Fixture slices in `docs/provenance.md` carries the four, their offsets
  and what each pin claims. Suite, re-run on the landed tree: `cargo clippy
  --workspace --all-targets` warning-free; `cargo test --workspace` green at
  **398** with the originals in place, and green at **398** with `data/`
  emptied of them and `$LL_CD` unset — the same number both ways, which is
  what turning a skip into a run looks like in a count; `./scripts/golden.sh
  check` byte-identical; `./scripts/accept.sh check` clean three ways — with
  `$LL_CD` named, with only the local copies (no warn lines anywhere), and
  with neither, where it announces the clean-cook skip, runs ZARIA.01's
  routes anyway, and exits 0.)

Order note: J runs **before** Phase I (it is ordinary work, not retirement).
J1–J5 also come before F3 is answered — "self-contained inputs" changes the LFS
arithmetic, because the only large thing worth vendoring is the ~83 MB of films
for the levels not yet cooked — and J6 comes after B1 and after J2a/J3, never
before them.

## Phase I — Retire this plan (the file is deleted)

This phase is not optional. A work order that stays in `docs/` after its work
is done becomes a second, stale account of how things are — Phase B exists
because the last plan was deleted without settling its citations, and A/B are
paying for that now.

- [x] **I1** Re-run the measurements in §The register — the `git log` churn line
  and `uvx lizard crates --languages rust` — and write the before/after into a
  `docs/JOURNAL.md` entry: `main.rs` 9,424 → N; oversized functions 59 → N;
  citations that point at a file which no longer exists → 0, with
  `scripts/refs-check.sh` (G2) as the instrument that proves it. A plan with no
  after-numbers is a claim, not a result.
  (Landed 2026-12-02, all four numbers re-run with this file's own
  instruments and written up in the dated JOURNAL entry of that day:
  `main.rs` 9,424 → **9 lines** (the engine root is now `lib.rs` at
  2,333 — C4 came before D, so the honest root number is 2,333, not the
  ≤400 this file's definition of done wrote); the register's instrument
  over CCN>20 or NLOC>60 in `src/` 59 → **60** (ll_format 10,
  ll_render 4 unchanged; ll_game 35 → 35 as E2 recorded; ll_cook
  10 → 11 by `extract_slices`, the slice writer J7 asked for), while
  NLOC>100 falls 18 → **16** and CCN>40 8 → **6** (ll_game 5 → 3);
  dangling citations 35 → **0**, `scripts/refs-check.sh` green over 107
  files; pack 57.22 → **28.64 MiB**. Two honest gaps this box found,
  both taken up by I3/I4: the definition of done's "no function over
  CCN 40 in `ll_game`" is not met (three stand), and refs-check reads
  only the hyphenated spelling of this plan's name, so the prose form
  — "structure plan D7", thirteen code comments and three in
  architecture.md — still points here.)
  Commit: `docs[repo]: the structure plan's measured outcome`
- [x] **I2** Every box that was **cancelled rather than done** gets its own
  dated JOURNAL entry: what was declined, why, and the trigger to reopen — the
  same shape as the `REJECTED` tuning entries the JOURNAL already keeps. An
  unticked box with no trace is a lost decision, and the eight boxes marked
  **DECIDE** may each be answered "no".
  (Landed 2026-12-02: the dated JOURNAL entry of that day takes each of
  the seven boxes still unticked at the end — **F3** declined again on
  purpose, with the gc/checkout distinction and the film-growth trigger;
  **F4** deferred to v0.3 as this box itself instructed, trigger the
  first cooked v0.3 animal; **H1** decided H1a and not run, trigger the
  second level registered; **H3** nothing to reshape before H1 moves,
  lands with it; **H6** decided and not written, trigger the first
  launch that is not from the root; **H7** decided and its paragraph
  never written, trigger v0.3's eleven bundles — it is the one box here
  that is docs-only, which is no excuse and says so; and **J2**, which
  LANDED on 2026-12-01 and whose check-mark simply never moved, so it
  closes as done-but-unticked with its reasoning in the box above it.
  Those six stay unticked on purpose: the record, not the tick, is what
  outlives the file, and a tick here would claim work that did not run.)
  Commit: `docs[repo]: the declined structure decisions, with their triggers`
- [ ] **I3** Delete `docs/structure-plan.md`, and in the same commit remove its
  only two pointers: the `AGENTS.md` header sentence naming it, and the README
  docs-table row. Run `scripts/refs-check.sh` (G2) first — it is what proves
  nothing else still points here.
  Commit: `docs[repo]: the structure plan is finished and removed`
- [x] **I4** Anything unfinished gets a home a later session will actually look
  in: a ROADMAP (or `docs/roadmap/`, per F1) entry, or the topic doc that owns
  it. This file is not a parking lot, and I3 must not delete work along with
  the paper.
  (Landed 2026-12-02, taken **before** I3 on purpose — the paper is what
  made the work findable, so it goes last. Five boxes not run now have
  an address: `docs/roadmap/v0.2.md` carries the launch one (find the
  catalog from the running executable, the decided shape, no new flag);
  `docs/roadmap/v0.3-0.9.md` carries the four that this version's data
  makes cheap — `creatures::step` as its first task, the authored
  catalog out of the generated tree, the entry reduced to its slug, and
  the format-gate paragraph owed to `docs/asset-pipeline.md`.
  `docs/roadmap/index.md` says where owed work lives, so the next
  session is not hunting for it. F3 needs no address — it was declined,
  and its trigger is the dated JOURNAL entry I2 wrote. No entry here
  re-decides anything, and none cites this file: the roadmap names the
  JOURNAL's dated entry instead, which is what lets I3's widened check
  refuse the plan's name everywhere a reader could follow it.)
  Commit: `docs[repo]: the leftovers have a home`

While this file is live: **do not cite it from code comments or topic docs.**
The two pointers (AGENTS.md, README) are the only allowed references, and they
go in I3 — anything else becomes another Phase B. Cite the docs law instead.

## Decisions to settle (before the marked tasks)

1. **ADR removal** — decided: retire the mechanism, re-home the laws (A1),
   delete the record (A3), record it in the JOURNAL (A4). Only the archive
   hatch stays open.
2. **D0** — flat module files or the `app/`/`state/`/`level/` directories the
   docs name as the target. Everything in Phase D assumes flat; the docs
   currently say directories and call the move undone. **DECIDED 2026-12-01:
   flat** — D1–D9 land as flat module files and D0 rewrites the three
   architecture.md passages, because flat is what the tree, the diagram and the
   docs' module names already are, and moving these files twice is the only way
   this choice gets more expensive.
3. **C4** — does `ll_game` get a library target? Gates H6 and makes the four
   hardcoded reference-tree paths one helper. **DECIDED 2026-12-01: yes** —
   for harness portability, not tidiness, because in-process engine tests and
   one `$LL_CD`-honouring input helper are what the harnesses need and the
   wider `pub` surface is the accepted cost.
4. **F1** — where the roadmap lives: `docs/roadmap/` or root. **DECIDED
   2026-12-01: `docs/roadmap/`** — a short index plus per-version files,
   because AGENTS.md says documentation lives in `docs/` and a 101 KB root
   file is what every planning session pays for.
5. **F3** — git-lfs, yes/no, decided only after `git gc` and a re-measure, and
   before more levels land. **DECIDED 2026-12-01: no** — decided with J6: gc
   plus the removal of the six originals leaves no large thing for LFS to help
   with; reopen only if cooked-film growth makes a full checkout painful for the
   harness, since the goldens and `accept.sh check` read those files.
6. **H1** — authored files out of `assets_cooked/` (H1a) or the documented
   exception (H1b). **DECIDED 2026-12-01: H1a** — `catalog.ron` and
   `bake_laws.ron` move out of the generated tree, because "never hand-edit"
   is only true of a purely generated directory, and eleven levels arrive on
   that sentence in v0.3.
7. **J2** — the shape of the in-repo inputs: extract the 9 KB of `LEVELDES`
   records and vendor the 2.2 MB of HD containers (J2a), vendor the whole
   600 MB tree (J2b), or keep the neighbour external and only scrub its name
   (J2c). **DECIDED 2026-12-01: J2a** — vendor the HD containers and extract
   the 17 records byte-for-byte under `data/original/` with a hashed MANIFEST,
   because the genuinely missing input is 2.2 MB plus 9 KB and a fresh clone
   must run the record-level cook and tests without another checkout.
8. **J6** — deep removal: do the six original blobs leave the repository's
   history as well as its working tree? Measured, they are 95% of the pack, and
   one version each, so the rewrite takes the repo from 57 MiB to about 3 MiB.
   Cost: new SHAs everywhere (the JOURNAL's two commit citations are kept
   followable by filter-repo's import map), one re-clone, and a cook that runs
   only where the originals are — with J7's byte-slice fixtures keeping the
   format pins honest. **DECIDED 2026-12-01: yes** — once, early, on a
   `main`-only history after B1/J2a/J3, because this is the cheapest the
   rewrite will ever be and the accepted costs are bounded. It decides F3 with
   it: after J6 there is nothing for git-lfs to help with.
9. **H6/H7** — catalog location resolution strategy, and exact vs ranged format
   gate. Both end in a docs sentence, not code alone. **DECIDED 2026-12-01,
   H6: resolve upward from the running executable** to the tree holding
   `levels.ron` — not the root parameter C4 would make easy, and not a new
   CLI flag, because the game should run from wherever it is launched while the
   CLI's truth stays `Args` with nothing added to it. **DECIDED 2026-12-01,
   H7: the gate stays exact** — one engine, one format, a mismatched bundle is
   refused loudly and re-cooked, because with a one-level tree the honest rule
   is the one the loader already enforces and an unmeasured floor is a promise
   nobody has earned.

Every one of these, when answered, gets a dated JOURNAL entry — that is the
mechanism that replaced the ADR (A2), so the rule applies to this plan too.

## Order and rough effort

`A1 → B1,B2 → A2,A3,A4 → C1,C2 → J1, J2(DECIDE), J3, J6(DECIDE), J7 → J4,J5 →
C3,C4(DECIDE) → D0(DECIDE),D1…D9 → E1,E2 → H2,H4,H5 → H1,H3 → F1,F2 →
G1,G2,G3 → I1…I4` — F3 falls out of J6 and is reopened only by cooked-film
growth, and F4 goes to v0.3.

J6 is a history rewrite, so it goes early: after A/B (B1 must land first, and
G2's rules are already settled) and **before** the ~19 commits of D and E. A
short, single-branch history is the cheapest this will ever be, and J3's
record-level tests being green early is useful cover for the split that
follows. C1's shared test helper is deliberately before J3 so those four test
paths are rewritten once; nothing after J3 is disturbed by J6.

Why: A and B land before anything adds new citations; C is risk-free and buys
safety for D; D is most of the payoff and needs the anchors C settles; E
depends on D's call sites; H is independent of D and can interleave (H2/H4 are
small and pay for themselves immediately); J comes early because J6 rewrites
history and every later commit would have to be rewritten too — it needs only
C1's test helper and B1's archived plan, both cheap; G is last, because a budget
set before the split is a budget you will immediately break; I is last because it
measures the result of everything else, and it is what keeps this file from
outstaying its use.

Rough totals, in focused sittings: A 1.5, B 0.5, C 2-3, D 5.5, E 3, F 1.5, G 1,
H 3, J 2.5, I 0.5. Total ≈ 22.

## Explicitly not in this plan

Any behaviour change — including fusing `rows::span_loop`/`loop_rows` (A1 makes
that a named law with a re-record condition), matching a documented tempo, or
the picture itself; the cooked-art dedup; options screen and key-rebind UI
(v0.2); ZARIA.02 registration and the remaining levels' animals (v0.3). Also
not in it: **re-encoding the originals.** J moves inputs into this repository
and documents them; it does not transcode a film, re-palette a sprite or touch
a byte in `data/` — the cook is already the project's reformatting step, and
the goldens are the proof that nothing else needs to change. Also not in it:
**git-lfs for the originals** (J6 takes them out of history; F3 stays closed
unless the cooked films grow) and **dropping the cooked films from the bundle**
— the game plays those bytes and the goldens read them, so a bundle without them
is not the product; they are the one large thing this plan deliberately keeps.
Also not in it, deliberately: the complex-but-quiet code — `ll_format`'s 10 oversized
functions (`is.rs::frame` 130 NLOC / CCN 53, `pcm.rs::decode_row` 121 NLOC /
CCN 41) and `ll_render`'s 4 (`renderer.rs::new` 169 NLOC). Neither crate is in
the churn top 20; debt in code nobody touches costs nothing today, and paying it
would risk the picture for no interest collected. They are in the register so
the choice stays open rather than being re-litigated.

## Definition of done for the plan

`main.rs` ≤ ~400 lines; no function over CCN 40 in `ll_game` (8 such functions
repo-wide today, 5 in `ll_game`); no file over the G1 budget; `docs/adr/` gone
with zero dangling citations to it or to `REFACTOR-PLAN.md`; every catalog
invariant checked by a test; a fresh clone runs the game, the goldens and
`accept.sh check` with nothing but the repository — only the **cook** needs the
originals, and those are hash-pinned in `docs/provenance.md` rather than
committed (J1–J3, J7); `grep -rn 'LL_RECOMPILE' .` is empty; `git log -- data/`
is empty, `data/` is gitignored, and `git count-objects -vH` reports
`size-pack` in the low single-digit MiB, against 57.22 MiB today (J6);
`architecture.md` §Inside ll_game and §What is built and what is planned drawn
as the tree actually is; `./scripts/golden.sh check` and `./scripts/accept.sh
check` clean at every commit; the measured outcome of each phase recorded (I1) —
and then **this file deleted**, with `grep -rn 'structure-plan' .` returning
nothing (I3).
