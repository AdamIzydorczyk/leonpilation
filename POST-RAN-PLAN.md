# After RAN.01 — the plan for what to analyse and improve next

> **TEMPORARY WORKING DOCUMENT — DELETE THIS FILE when every phase below is done**
> (see the closing phase). It exists to be handed to a fresh model session: it is
> self-contained — what was measured, which rules bind the work, the phases in
> order, and which skill to load for each. Do the phases in order, tick the
> checklist, and
> write anything that must outlive this file into the docs where the project says
> such things go (the closing phase), not into a new file.
>
> Nothing in the repository cites this file, and nothing may. When it is deleted,
> `scripts/refs-check.sh` refuses any citation still pointing at it — that check
> exists because a retired plan once left thirty-five dangling citations behind.

Prepared 2026-12-12, at the state that closed RAN.01's volcano band: the level is
accepted and listed (`config/catalog.ron`), its nine accept routes are green
(`scripts/recipes/ran-01.sh`, `scripts/golden/`), and the last commit answers the
owner's word about a life coming back without its balloon. `v0.3`'s scope is met
but **untagged** — see `docs/roadmap/index.md`, and the closing phase below.

---

## The brief this document serves

The owner asked, after RAN.01:

1. Analyse the project as it now stands — **documentation** and **code**.
2. Propose (and where justified, carry out) improvements to **project structure**
   and **code quality**.
3. Any reorganisation must consider that **the levels have different mechanics** —
   a generalisation that reads well over three accepted levels can be wrong for
   the next nine (the level-mechanics inventory below).
4. Obey the project's own rules, and **include the references** those rules live
   at — this document cites them, and every citation in it resolves.
5. Work **autonomously, without stopping**; **no subagents**; do **not** use the
   skills that drive the other machines (the skills table below).
6. When the work is done: **delete this document**, **close the milestone**,
   **cut the new (preservation) branch**, and continue the work on `main`.

The honest boundary: two of those six are not fully an agent's to finish. Closing
a version needs the owner's window verification (CONTRIBUTING.md §Version tags),
and the feel items listed under The owner's halves are human. Everything else
below is.

## The rules that bind every step

Their homes, so nothing has to be guessed:

- **Commands and the invariants** — `AGENTS.md`. Every command runs from the
  workspace root as written. The binding invariants: playability and consistency
  outrank faithfulness (and an override cites the record it overrode); a docs law
  or a roadmap `(live: …)` marker that a change would contradicts is amended in
  its own doc and gets a dated `docs/JOURNAL.md` entry; `data/` and
  `assets_cooked/` are never hand-edited; `config/game.ron` is regenerated from
  the code; `--script`/`--steps`/`--frames` runs never see films, title or menu,
  and `--frames N` is a measurement; every record-not-found fallback in
  `ll_cook` logs at `warn` and a clean cook has no warn line; **adding a level =
  its data + one `config/catalog.ron` entry + its `scripts/recipes/<slug>.sh`, no
  `ll_game` changes** (pinned by `crates/ll_game/tests/level_seam.rs`).
- **Commit grammar** — CONTRIBUTING.md §Commit messages, enforced verbatim by
  `.githooks/commit-msg`: `type[area][part…]: subject`, subject ≤72 chars, first
  word lowercase and imperative. `refactor[…]` changes structure ONLY; any
  behaviour change is `feat`/`fix` and carries its verification recipe (the
  `--script`/`--steps`/accept commands and their outcome) in the body. One
  subject = one word.
- **Gates, run after every step** (`AGENTS.md`, docs/testing-and-harness.md):
  `cargo build --workspace` · `cargo test --workspace` ·
  `cargo clippy --workspace --all-targets` (warning-free) ·
  `./scripts/golden.sh check` · `DISPLAY=:0 ./scripts/accept.sh check` ·
  `./scripts/size.sh check` (the ratchet; `record` only with a reason in the
  commit) · `./scripts/refs-check.sh` (every citation resolves).
- **Branches and versions** — CONTRIBUTING.md §Branches, §Version tags and
  `docs/roadmap/index.md`: work lands on `main`; a version exists when it is
  **tagged** on `main`, and a tag means its scope is complete AND green-tested
  AND window-verified; when the next version's work starts, `main`'s state for
  the version it leaves is kept on a preservation branch `milestone/vN.M`, cut
  once, never worked on, never tagged. No feature branches.
- **The harness's conventions** — docs/testing-and-harness.md: the one-window
  rule (`GAME_RUN`), the no-display skip, an anchor as the argument for a law,
  and the sentence that a recipe is data, not a fixed shape.
- **Where a module's shape is recorded** — docs/architecture.md
  §Inside ll_game: the module families as they are and §The catalog seam: a level
  is data plus one entry plus a recipe. A structural change edits that page in
  the same commit.
- **No subagents** (the owner's standing instruction for this work), and the
  skills named in the second table of the skills section are not loaded.

## The baseline, measured 2026-12-12

Do not re-measure this; re-check only what a step of yours changes. Everything
below is the output of the repo's own tools at this state.

**Tree.** 109 `.rs` files, 88 246 lines: `ll_game` 57 files / 71 864 lines,
`ll_cook` 26 / 9 975, `ll_format` 20 / 4 765, `ll_render` 6 / 1 642. Of that,
22 705 lines are test modules. Three levels are accepted (`config/catalog.ron`);
further trees are staged under `assets_cooked/` — what speaks and what does not
is `docs/asset-pipeline.md` §Every level, in one run. 103 commits are unpushed.

**Largest files** (lines, from `scripts/size-budget.tsv`): `lion.rs` 6 058 —
**at its ratchet ceiling**; `creatures/tests.rs` 5 315; `lion/tests.rs` 5 045;
`creatures.rs` 3 743; `present.rs` 3 732; `combat/tests.rs` 3 649; `lib.rs`
3 484; `ll_cook/src/pipeline.rs` 3 200; `gadgets/tests.rs` 3 071;
`combat.rs` 2 435; `gadgets.rs` 2 276; `sound.rs` 2 227.

**Largest functions** (NLOC) and **highest CCN**:

| NLOC | file | | CCN | file |
|---|---|---|---|---|
| 312 | `ll_cook/tests/cook_e2e.rs` | | 107 | `ll_game/src/tunables.rs` |
| 240 | `creatures/tests.rs` | | 59 | `ll_game/src/keymap.rs` |
| 197 | `ll_cook/src/pipeline.rs` | | 53 | `ll_format/src/is.rs` |
| 175 | `combat/tests.rs` | | 44 | `ll_format/src/modmusic.rs` |
| 166 | `ll_cook/tests/schema.rs` | | 41 | `present.rs`, `ll_format/src/pcm.rs` |
| 158 | `ll_render/src/renderer.rs` | | 37 | `thrown.rs` |

**The live edge of the debt register** — the named allows, which the ratchet
refuses to carry without a real function behind them: 28 ×
`#[allow(clippy::too_many_lines)]`, 13 × `#[allow(clippy::too_many_arguments)]`,
3 × `#![allow(dead_code)]` (one in each `tests/common/mod.rs`), 2 ×
`clippy::collapsible_match`, 1 × `clippy::unused_self`. The shared function
budget is 100 lines (`clippy.toml`, and `scripts/size.sh check` refuses a
disagreement).

**Tests.** `cargo test --workspace` run headless: 23 test binaries, all green —
575 passing and 9 standing aside in `ll_game`'s lib target alone (the ones that
stand aside are the deliberate `#[ignore]`d measurement probes — `gadgets/tests/
probes.rs` and one each beside the lion and creature laws — which print what the
laws quote instead of asserting), 734 `#[test]` functions across the tree. The
windowed tests and the anchors are what `DISPLAY=:0 ./scripts/accept.sh check`
and `./scripts/golden.sh check` run; a green headless run never means the picture
was checked.

**The word layer** (lines): `docs/JOURNAL.md` 9 682 · `docs/roadmap/` 8 261
(6 009 of it in `v0.3-0.9.md`) · `docs/engine-conventions.md` 3 602 ·
`docs/testing-and-harness.md` 1 171 · `docs/gameplay-mechanics.md` 1 065 ·
`docs/asset-pipeline.md` 955 · `docs/architecture.md` 892 · `docs/audio.md` 741 ·
`docs/rendering-and-camera.md` 537 · `docs/provenance.md` 498 ·
`AGENTS.md` 118 · `CONTRIBUTING.md` 129 · `README.md` 79. `refs-check.sh`
reports every citation in 142 files resolving (this file one of them);
`docs/JOURNAL.md` and `docs/archive/` are exempt from it by design (dated
records), `.opencode/` too.

**RAN.01's anchors**: nine routes in `scripts/recipes/ran-01.sh`, their words in
`scripts/golden/` (`ran-01-open`, `-sky`, `-ride`, `-ride-edge`, `-respawn`,
`-exit`, `-guard`, `-rest` and `-animals-off`, the last two also hashed).

## Level mechanics first: what differs between the levels, and where that lives

This is the section a reorganisation has to read before it proposes anything.
Measured answer: **no non-test code in `ll_game` branches on which level is
loaded.** The only slug reading outside tests is `crates/ll_game/src/world.rs`
taking `args.slug` from the catalog. Per-level difference is carried in four
places, and that is the design:

1. **The records** — the cooked bundle: placements, `damage=`, `energy=`, state
   rows, `regions:`, `blokady=`, the level's own `world_size`. The engine reads
   shapes (a gated rest state, a `K_NEVER` park, an `A_ODLOT` with `seq=end`),
   never a level's name. Where a level's records need a reading of their own, it
   is a named reader in `crates/ll_game/src/world/level_records.rs` — e.g. the
   volcano band's two lines, the arena's plate, the order a level's own end is
   written by (`states_its_own_end`: states, then regions, then the edge — the
   three of them answered from the records, and pinned across the shipped bundles
   by a test that says which level states what).
2. **`config/levels.ron`** — per-level property sections. Today exactly one
   level has a section, `ran-01`, holding three authored numbers
   (`balloon_energy`, `damage_price_scale`, and the visible-boxes switch
   `powerups::BOX_EFFECTS_ARE_VISIBLE`), and
   `tunables::the_shipped_files_are_the_codes_own_numbers` pins that the shipped
   file's sections are that list and no more. `config/game.ron` holds the code's
   own defaults for every property. A per-level section may never reach what that
   level's `manifest.ron` states (`AGENTS.md`).
3. **The accept recipes and anchors** — `scripts/recipes/<slug>.sh`: a level's
   routes, its arithmetic notes, and its word anchors. A level's mechanics are
   argued for in the file that runs them.
4. **The docs** — the topic docs carry each law with the record it reads and the
   level that showed it, and cite the record rather than dropping it.

Consequences for the structure phase:

- Do **not** "unify" what only one level asked for. The price scale, the
  visible-boxes switch, the balloon fill, the arena's stage and its crown, the
  band's two view lines, and the way a level ends are all single-level mechanics
  carried on a general mechanism. Turning one into a global — or a `LevelKind`
  enum, a trait per chapter, a table of level behaviours — would be the wrong
  abstraction: it would answer a question the next nine levels have not asked.
- The seam test's stand-in moves with acceptance (it is ENA.03 now). Treat
  **ENA.03's acceptance (v0.4)** as the next real reading of the structure: any
  conclusion of this analysis about the seam is only believed when a fourth level
  arrives with data + one catalog entry + one recipe and no `ll_game` change.
- Structural work may touch every crate, but it must keep **every accepted
  level's** goldens and accept routes byte-identical, not RAN.01's alone.

## Skills, and the phase each belongs to

Load the one named for the phase before starting it. Catalog = the four
`opencodeskills.dev` catalogs `opencode.json` names; local =
`.opencode/skills/`.

| Phase | Skills |
|---|---|
| A — read the shape | `codebase-onboarding` (local: `docs/architecture.md` is already the map, so this is short), `rust-idioms` + local `rust-skills` |
| B — documentation analysis | `diataxis-docs` (the four quadrants — this tree is reference + explanation, and the audit is whether any page has drifted), `docs-for-ai` (local), `readme-writing`, `technical-debt` (for the debt register the findings feed) |
| C — structure | `modular-monolith` (one deployable, module APIs, boundaries enforced in the gates — the closest fit to four crates and one engine), `clean-architecture`, `solid-principles`, `refactoring`, `dead-code-removal`, `sharp-edges`, `code-review` (before each commit), `rust-skills`/`rust-idioms` throughout |
| C — quality pass | `clean-code`, `naming-conventions` (the names must stay the docs' words — the law vocabulary is citable), `tdd-workflow` (characterization tests before a move), `systematic-debugging` if an anchor moves at all (it must not) |
| D — closing | `git-workflow`, `release-management`, `semantic-versioning`, `contextual-commits` |

**Do not load** (the owner's words, and the rules):

- the machine skills — `debian-server` (the `lin` wrapper), `windows-handheld`
  (the `win` wrapper), and with them `openwrt-router` (`wrt`): this work is local
  to this checkout;
- `adr-records` — the ADR mechanism is retired here, and `scripts/refs-check.sh`
  refuses a numbered reference to that mechanism or a path into its deleted
  directory: a decision's home is its topic doc
  and `docs/JOURNAL.md`;
- the JS/TS/Python tooling skills (`biome-toolchain`, `prettier`,
  `eslint-config`, `storybook`, `modern-python`, `ruff-linter`, …) — this tree is
  Rust plus shell; its gates are clippy, the test suite, the ratchet,
  `refs-check.sh` and the anchors, and adding a linter is not this plan's work.

The engine-game skills (`platformer`, `camera-systems`, `input-systems`,
`physics-tuning`, `game-ai`, `performance-optimization`) may be read for
vocabulary when the owner's halves are written up, and for nothing else: they
are
engine-neutral technique, and this project's laws outrank them — a change of
feel is the owner's word, not a skill's.

## Phase A — read the shape, change nothing

Goal: a written map of what is where, so the analysis argues from the tree and
not from a hunch. Deliverable: the findings list you carry into B and C, in the
commit bodies and the roadmap's owed-work heading — **no code change in this
phase**.

1. Read `docs/architecture.md` §Four crates, §Inside ll_game, §The catalog seam;
   then the actual modules those sections name, and note every place the page
   and the code disagree. The page is a description of shape, not a law: a
   disagreement is a finding for C.
2. Walk one mechanic end to end and write its real path: a bird's blow (a
   placement → the cooked `damage=` → `combat`'s price arithmetic → the one
   health → the head meter) and one death (energy 0 → the deflation rows →
   `world.checkpoint` → `Lion::respawn` → the owed view → the crown's chain or
   the sky being paid back). Two traced chains are worth more than a survey.
3. Answer, with numbers, the four questions the baseline raised: which files
   are largest
   and **why** (which law sections live in them), what each of the 28
   `too_many_lines` allows is really hiding, what `tunables.rs`'s CCN 107 is
   (is it a table that should read as one?), and what the 13
   `too_many_arguments` allows are (a parameter object would help only where the
   arguments are already a named thing).
4. List the per-level mechanics as the inventory above did, and check the list
   against a level
   that is **not** accepted yet — its records are already cooked. That is the
   honest test of "the levels differ".

Exit bar: nothing built, nothing committed but the findings (in a `docs[…]` or
`chore[…]` commit only if you write them into the roadmap, per the closing phase; otherwise they
live in this file's checklist until C runs).

## Phase B — documentation analysis

The word layer is the product's law layer: `AGENTS.md` says the laws in `docs/`
are decisions, not prose. The risk of 3 602 lines of engine conventions plus
9 682 lines of dated record is not that it is short — it is a law with two
homes, a law whose measurements no longer match the code, and a reader who cannot
find the one home. Do:

1. **One home per law.** Build the heading map of `docs/engine-conventions.md`,
   `docs/gameplay-mechanics.md`, `docs/rendering-and-camera.md`,
   `docs/asset-pipeline.md`, `docs/audio.md`, `docs/architecture.md`,
   `docs/testing-and-harness.md` (all of them carry §-cited sections that other
   files and code comments point at — renaming or merging a heading is a
   citation-breaking change, so a merge must fix every pointing line in the same
   commit). Find laws stated in two places, and the ones whose stated numbers
   have moved: check a sample against the code and the anchors (the RAN.01
   price arithmetic in `scripts/recipes/ran-01.sh` is a good sample, because its
   numbers and the anchor log disagree the moment the code moves).
2. **The `(live: …)` markers.** `docs/roadmap/v0.3-0.9.md` carries 21 of them,
   and `AGENTS.md` holds a change that contradicts one to the same rule as a docs
   law. Verify each marker against the code; a marker that no longer describes
   what the engine answers is a wrong doc, and a wrong doc is a wrong law.
3. **`AGENTS.md` and `CONTRIBUTING.md` as commands.** Run every command they
   state, exactly as written, from the root; note anything that needs an
   explanation the file does not give (`$LL_CD` unset, the one-window rule, the
   `--level` and `--assets` pairing, which scripts need `DISPLAY`). Fix the file
   or fix the command — never leave both.
4. **Diátaxis reading** (`diataxis-docs`): this tree is deliberately reference +
   explanation with one tutorial-shaped thing (the accept recipes as worked
   examples). The audit question is narrow: has any reference page started
   carrying a chronology, and has any explanation drifted into a how-to? The
   dated record already has its home (`docs/JOURNAL.md`, dated entries at the
   top); point anything that has nowhere to go there rather than into a law.
5. **The agent's entry point** (`docs-for-ai`): `AGENTS.md` is what a model
   session reads first — check that it states the four crates, the invariants,
   the commands and the doc map correctly, and that nothing in it needs another
   working copy to make sense (`docs/provenance.md` is the one place the
   original game's own paths are written; `$LL_CD` names what is not carried
   here). Do not add a second index file; `docs/roadmap/index.md` and the topic
   docs are the index.
6. `README.md` — a short player-facing page: check its commands still run
   (`readme-writing`: verify the commands, don't reason about them).

Write what the documentation phase finds but does not fix into the roadmap's
owed-work heading.
Do not start a new doc file, and do not create a `docs/` subdirectory — the topic
set is settled.

Exit bar: `./scripts/refs-check.sh` clean; a dated `docs/JOURNAL.md` entry for
the audit; each correction is its own `docs[…]` commit with the law's doc named
in the body.

## Phase C — structure and code quality

Only what A and B justified. Each step is its own commit; a `refactor[…]`
commit changes structure ONLY and must leave every accepted level's goldens and
accept routes **byte-identical** — that is the proof, and it is the reason these
steps are cheap. Where a step needs a new pin, write the pin first
(`tdd-workflow`: characterization tests around a move). Where a step moves a
file's size, `./scripts/size.sh record` in the **same** commit — the ratchet move
is the reviewed line — and the number must fall, not rise.

Candidate steps, in the order that costs least. Each is a proposal to be
**confirmed or refused by the reading phase**, not a decision taken here:

1. **`lion.rs` at 6 058 lines, at its ceiling.** The largest file in the tree,
   and the file the last two words touched. Split it along the law sections it
   already documents — the ride and its states, the deflation of a spent life,
   the walk and the climb, the throw — into a `lion/` directory of named parts.
   The pattern is already in the tree: `lion/tests.rs`, `creatures/fight.rs`,
   `gadgets/tests/probes.rs`, `world/level_records.rs`, and `menu/` as four
   named parts. The split must follow the laws, not a line count: every part
   gets a name the docs already use, and `docs/architecture.md` §Inside ll_game
   is updated in the same commit. Refuse this if the parts would need to share
   mutable state that has no honest name — a split that creates a private
   god-module is worse than the long file.
2. **The test modules.** Four of the ten largest files are tests
   (`creatures/tests.rs` 5 315, `lion/tests.rs` 5 045, `combat/tests.rs` 3 649,
   `gadgets/tests.rs` 3 071) and hold the tree's largest functions (240, 175
   NLOC with named allows). Look for the shared scaffolding they duplicate — world
   builders, scenario helpers, level-record loaders (several files build
   `level_records("…")` and a bundle by hand). Consolidate helpers **without**
   moving a test away from the module whose law it pins: the in-crate `tests.rs`
   next to the code it argues about, and `crates/*/tests/` only for the end-to-end
   seams (`level_seam.rs`, `opening_flow.rs`, the cook's e2e). A test's name is
   citable API — `scripts/refs-check.sh` reads it — so a rename edits every
   citation of it, in docs and in code comments, in the same commit.
3. **`tunables.rs`'s CCN 107 and `keymap.rs`'s 59.** If the big function is a
   table (property name → field), make it read as a table. If it is genuinely
   branchy, say so in the file and leave it — the ratchet already carries it.
4. **The 13 `too_many_arguments` allows.** Only where the arguments already are
   one named thing in the laws is a parameter struct an honest change; elsewhere
   the allow is cheaper than a type. Count how many of the 13 are test helpers —
   those are the cheap ones.
5. **The three `#![allow(dead_code)]` in the `tests/common/mod.rs` files.** A
   dead-item warning in shared test scaffolding usually means an unused helper:
   delete it, or narrow the shared file. This is `dead-code-removal`'s whole
   job — check reachability by hand for anything wired by name (the harness
   reaches a lot through `#[test]` and CLI flags).
6. **The window title.** `crates/ll_game/src/lib.rs` frames every level as
   `Lew Leon — ZARIA.01 (WIP)`, including RAN.01. Offered on 2026-12-11, not
   asked for: if the owner says yes it is a `fix[game]` with the level's own
   name from its bundle — one small step, and the kind of thing the title card
   already knows how to say.
7. **A naming sweep last**, `naming-conventions` against the docs' vocabulary:
   code that names a law must use the law's word; a name that a doc cites is not
   renamed without editing the citation.

Refusals to expect, and to write down as refusals (in a commit body, never in a
new file): a plugin or registry for level behaviour, a trait per level kind, a
generic "checkpoint"/"boss"/"hazard" abstraction, a scene-graph refactor, a
config schema rewrite, and any "modernisation" that changes feel. Before
proposing one, search the topic docs and `docs/JOURNAL.md` for the shape: if it
was weighed and refused, the refusal is already written, and repeating it costs a
line in a body, not a branch.

Exit bar per step: build + test + clippy clean, `./scripts/golden.sh check`
clean, `DISPLAY=:0 ./scripts/accept.sh check` clean over **every** recipe, ratchet
recorded with falling numbers where the step moved size, `refs-check.sh` clean,
architecture.md updated where shape moved.

## Phase D — carry what remains into the docs, close the milestone, cut the branch, delete this file

1. **Anything unfinished** goes where the project says unfinished work goes: the
   version file where it becomes cheap, under its "Owed work, carried in" heading,
   dated — `docs/roadmap/v0.3-0.9.md` §Owed work, carried in on 2026-12-02 is
   the form (a dated box, the decision or its absence, the trigger, and a ✅ met
   marker when it is done). The story of the analysis itself goes into a dated
   `docs/JOURNAL.md` entry. This is what makes deleting this file safe.
2. **The milestone.** `v0.3`'s scope (ZARIA.02 + RAN.01 accepted) is met and
   green-tested; the tag is held because a tag means window-verified
   (`docs/roadmap/index.md`). So: ask the owner for the window word over the
   items under The owner's halves; with it, `git tag -a v0.3 -m "what this state
   does and was verified doing"` on `main` (CONTRIBUTING.md §Version tags), and
   update that
   index row and a dated JOURNAL entry in the same step. Without it, **the
   milestone stays open** — say so, and stop; do not tag a scope nobody played.
3. **The new branch.** The branch the owner asks for is the preservation line:
   when v0.4's work starts, cut `milestone/v0.3` at the state `main` had reached
   for v0.3 (`git branch milestone/v0.3 <that commit>`), never work on it, never
   tag it. Then v0.4 (ENA.03 + ENA2 — its census is already written in
   `docs/roadmap/v0.3-0.9.md`) begins on `main`, and its level is the next test
   of the level-mechanics conclusions. Pushing is the owner's call: nothing here
   is pushed, and a tag travels with `--follow-tags`.
4. **Delete this file** in a final `docs[repo]: the after-RAN plan is carried
   into the docs, and gone` commit, after step 1 has landed. Then run the gates
   one last time; `./scripts/refs-check.sh` is the check that nothing still
   points here. Work continues on `main`.

## The owner's halves (an agent may not close these)

Carried from the last Passes' "his half" notes; each needs the window:

- the feel of the volcano band after the last fix: a life spent among the
  erupting columns, and whether coming back at the arena's crown with its
  balloon called reads as the checkpoint doing its work;
- the prices at the one health (birds 10, the second strip's birds 8, a volcano
  16 against 100) — measured arithmetic, never felt at the controls;
- whether the five balloons the level places are met by a player and not only by
  a script — including the band's own at (13 330,300), which no recorded route
  reaches at these prices;
- whether a balloon moored over the level's own lava channel should pay that
  eruption (an open question since the mooring's own Pass);
- the `v0.3` tag itself, which is exactly the window half of the milestone step
- the window title (the sixth item of the structure phase) — offered, not asked
  for.

## Checklist

- [ ] A.1 module map read, disagreements listed
- [ ] A.2 two mechanics traced end to end, in writing
- [ ] A.3 the largest files, the 28 allows, `tunables.rs`'s CCN — explained
- [ ] A.4 per-level mechanics inventoried and checked against an unaccepted level
- [ ] B.1 law-heading map; two-home laws merged (every citation edited)
- [ ] B.2 all 21 `(live: …)` markers verified
- [ ] B.3 every command in `AGENTS.md` / `CONTRIBUTING.md` run as written
- [ ] B.4 Diátaxis pass: no reference page carrying a chronology
- [ ] B.5 `AGENTS.md` verified as the entry point; `README.md` commands run
- [ ] C.* each justified structural step, one per commit, byte-identical anchors
- [ ] C.* `docs/architecture.md` §Inside ll_game updated with any shape change
- [ ] D.1 unfinished boxes written into the roadmap's owed-work heading, dated
- [ ] D.2 dated `docs/JOURNAL.md` entry for the analysis
- [ ] D.3 milestone closed **with the owner's window word**, or left open — stated
- [ ] D.4 `milestone/v0.3` cut; v0.4 opened on `main`
- [ ] D.5 this file deleted; gates green; `./scripts/refs-check.sh` clean
