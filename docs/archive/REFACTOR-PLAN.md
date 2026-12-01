# Deep refactor plan — leo-v2

> **Status: retired — the plan completed 2026-12-01 (P0-P8); its phases live as
> commits; the dated story is docs/JOURNAL.md.** This file is the archived copy,
> recovered from `git show d07180d^:REFACTOR-PLAN.md` on 2026-12-01; everything
> below it is the plan as it was written, unedited.

> **TEMPORARY WORKING DOCUMENT — DELETE THIS FILE when every phase below is done.**
> It exists to be handed to a fresh AI session: it is self-contained (analysis +
> plan + which skill to load per step). Do the phases in order, tick the
> checklist, and record decisions that must outlive this file as ADRs
> (`docs/adr/`) — then remove the file in a final `docs[repo]` commit.
>
> **How to drive it:** in a fresh session, send the `/goal` prompt below
> (kept in the chat/handoff notes, not in this repo) — it makes the agent
> read this file, find the first unchecked task, load that phase's skills and
> run one phase cycle. Keep ticking the checklist as work lands.

Prepared: 2026-12-01 (HEAD `6cc0c9d`, tag `v0.0`, v0.1 in progress per ROADMAP).
Uncommitted at writing time: `opencode.json` (skill catalogs) and
`.opencode/skills/docs-for-ai/` — commit these first as `chore[repo][skills]: …`.

---

## 1. Goals (from the owner)

1. Restructure components to be smaller and more reusable, with a real seam for
   implementing new levels (v0.3…v0.9 add 11 more levels).
2. Add a **main menu** (its scope is already defined in ROADMAP v0.2
   "frame around the game": title/menu screen, boot films, level select gated to
   implemented levels, losing all lives returns to the menu).
3. **Externalize configuration** — global settings and per-level settings out of
   Rust constants.
4. Improve code quality and naming.
5. Reorganize the documentation: smaller, topic-split files.

Hard constraint from the project itself: **this is a faithful re-creation of Lew
Leon (Longsoft, 1997)**. Refactor commits must preserve behaviour (`refactor[...]`
commit type), and the "engine law" decisions recorded in README.md/ROADMAP.md are
load-bearing. Quality gates stay green throughout:
`cargo clippy --workspace --all-targets` (warning-free) + `cargo test --workspace`
+ live window verification per CONTRIBUTING.md ("the history doubles as the
verification log" — put reproduction recipes in commit bodies).

---

## 2. Skills available in this repository

Loaded automatically (opencode.json catalogs + `.opencode/skills/`). Load the
one named by a phase before starting that phase.

| Skill | Source | Use for |
|---|---|---|
| `refactoring` | catalog code-quality | behaviour-preserving restructuring, smells, small commits |
| `clean-code` | catalog code-quality | function size, guard clauses, naming at code level |
| `naming-conventions` | catalog code-quality | final naming pass, vocabulary consistency |
| `code-review` | catalog code-quality | review pass per phase before moving on |
| `dead-code-removal` | catalog code-quality | removing left-overs after splits |
| `sharp-edges` | catalog code-quality | footgun check on touched code |
| `rust-idioms` + local `rust-skills` (rules/ incl. `proj-mod-by-feature`, `serde-*`, `name-*`) | local | everything Rust |
| `modular-monolith` | catalog architecture | module boundaries + public API per module |
| `solid-principles`, `design-patterns` | catalog architecture | choosing the lightest idiomatic structure |
| `state-machines` | catalog architecture | app/RunState FSM (model first, then Rust) |
| `feature-flags` | catalog architecture | optional per-level toggles |
| `technical-debt` | catalog workflow | P0 debt register, prioritisation |
| `spec-driven-development` | catalog workflow | keeping this plan a working spec |
| `epic-planning`, `ticket-execution` | catalog workflow | slicing a phase into one-session tickets |
| `tdd-workflow` | catalog workflow | characterization tests before touching flows |
| `systematic-debugging` | catalog workflow | when a refactor breaks a green suite |
| `contextual-commits`, `git-workflow` | catalog workflow | commit messages carrying the why |
| `diataxis-docs` | catalog documentation | P7 docs split by topic (the four doc types) |
| `readme-writing` | catalog documentation | new short README as entry point |
| `docs-for-ai` | local `.opencode/skills/` | AGENTS.md, docs that next sessions can consume |
| `adr-records` | catalog documentation | record refactor decisions that outlive this plan |
| `c4-model`, `mermaid-diagrams` | catalog documentation | architecture diagrams in the new docs |
| `codebase-onboarding` | catalog workflow | a fresh session re-orienting at phase start |
| local game skills: `platformer`, `physics-tuning`, `camera-systems`, `input-systems`, `game-ai`, `performance-optimization` | local | domain-correct handling when moving that code (jump feel laws, camera law, key-map-as-data, creature AI, budgets) |

---

## 3. Current state (analysis snapshot)

Line numbers drift after every commit — treat them as anchors for finding things,
not as truth.

### 3.1 Shape

Workspace: `ll_format` (legacy format readers) → `ll_cook` (offline asset bake,
produces `assets_cooked/<level-slug>/manifest.ron` + PNGs, `FORMAT_VERSION = 34`)
→ `ll_render` (wgpu renderer, letterbox law) → `ll_game` (the game). ~36.7k LOC.

| file | LOC | role |
|---|---|---|
| `crates/ll_game/src/main.rs` | 10 334 | CLI (~30 flags), the `Game` god-object, all per-frame systems, HUD, title/film flow, sprite builders, 67 tests |
| `lion.rs` | 5 892 | player: physics body + authored `.MOV` state player, `Lion::step()` ~730 lines |
| `creatures.rs` | 2 601 | animals: patrol/fight/death (~55-field `Creature`) |
| `sound.rs` | 1 408 | hand-rolled mixer + MOD music + film audio |
| `mechanics.rs` | 1 372 | lake / waterfalls / boulders machinery |
| `thrown/gadgets/powerups/items/follow/terrain/inputs/films/assets` | 70–793 | coherent small subsystems — these are the pattern to expand toward |
| `ll_cook/pipeline.rs` | 2 444 | one bake step per asset kind; level-name `static` tables (`death_tune`) |
| `ll_cook/manifest.rs` | 886 | the RON schema — already the designed data seam |

### 3.2 Concrete problems (the "why" of the refactor)

1. **`Game` god-object** — `main.rs` `struct Game` ~105 fields: window, renderer,
   bundle, lion, terrain, camera, ~20 animation timelines, fight kit, balloons,
   surprises, crowns, water supply, creatures, gadgets, items, film player, title,
   run flags. `main()` hand-writes ~110 `None` initializers. `Game::frame()` is
   one ~1 335-line function (physics loop → animation-follows-physics → camera →
   sprite list → present → win chain).
2. **No app state machine.** Flow is `Option` fields + flags with precedence
   early-returns in `frame()` (`title.is_some()` → `film.is_some()` → …) and
   matching interrupt branches in `on_key()`. A menu must join this; today a menu
   has no legal home.
3. **Domain entities live in `main.rs`** (`Balloon`, `SurpriseBox`, `Crown`,
   `WindUp`, `ChiselPass`, `SwimmerPart`, `FightKit`, `step_fight` ~450 lines)
   while their effect halves live in `powerups.rs`/`items.rs` — split-brain.
4. **Scattered ownership predicates** over placements: `is_gadget`, `is_crown`,
   `is_decor`, `is_backdrop`, `is_swimmer`, `is_actor`, `is_surprise_box`,
   `machine_owns`, `Supply::is_water`, `Boulder::is_boulder` — with code comments
   noting past bugs from a placement having two owners. No single classification
   pass.
5. **Duplicated laws**: five separate "how long do these rows take"
   implementations (lion `Animator`, creatures `row_clock`, gadgets
   `state_seconds`, main `row_clock_*`/`loop_rows`) with two feed scales; the
   GOTO/loop-range law exists in cook, lion, and main (README notes creatures
   intentionally still use the old span law — unify deliberately); the
   one-blow-per-fight-window law implemented twice (lion vs creature mirror);
   every entity re-implements "advance my animator, give me a frame + mirror"
   (~6 near-copies); `MAX_FALL` defined twice (lion.rs, creatures.rs).
6. **Configuration is code**: 122 `const`s in ll_game + 7 in ll_render
   (jump/physics/camera/HUD/timing/tunings, e.g. `JUMP_VELOCITY`, `START_LIVES`,
   `TITLE_BEAT`, `MASTER` volume, zoom ladder). **Key bindings are hardcoded
   twice** (in `on_key` and in the scenario DSL `inputs.rs`) — no key-map data
   structure exists.
7. **Single-level assumption**: `--assets` defaults to `assets_cooked/zaria-01`;
   `ll_cook --level` defaults `ZARIA.01`; cooker has level-name tables
   (`death_tune()`), music/film discovery by level name. The game *logic* is
   already data-driven (terrain/objects all come from the manifest) — what's
   missing is a level registry and per-level config beyond the manifest.
8. **Presentation mixed into logic**: ~2 800 lines of sprite-builder free
   functions in `main.rs` read world state directly; the letterbox/zoom law
   (`draw_rect`/`view_size`/`cam_view`/`frame_for`) is re-inlined in
   `frame_title`/`frame_film`/`run_shot`. (ll_render itself is a clean seam —
   only 3 ll_game files touch it.)
9. **Docs**: README.md is 3 289 lines in 10 flat sections; its ~2 400-line
   "Live test scenarios" block is an append-only design journal (mechanics law +
   recipe + expected log + dated quotes), with more journal entries inside
   "Engine conventions" (some un-fenced, leaking stray H1s). ROADMAP.md is
   version-goal driven and healthy. No `docs/` folder, no AGENTS.md.

### 3.3 Safety net (what tests protect)

~260 tests. Protected: authored row semantics, jump feel (apex/coyote/buffer),
terrain support/walls, water/supply law, blink parity, camera letterbox
invariants, script DSL determinism, sheet-name integrity vs the cooked bundle,
full cook e2e + RON round-trip schema guard. **Unprotected**: window lifecycle
(`resumed`/`init`), key bindings, title→film→level *sequencing*, sprite/draw
ordering, the headless harness itself, everything multi-level. Unit tests build
hand-made manifests via fixture helpers — a `FORMAT_VERSION` bump will touch
several fixture builders.

---

## 4. Invariants to preserve (read before touching anything)

- **Faithfulness > tidiness.** Behaviour, timing, frame-counted laws and the
  picture itself are the product. `refactor[...]` commits change structure only;
  behaviour changes are `feat`/`fix` with the usual `--script`/`--shot` recipes
  in the commit body.
- The README "Engine conventions" and ROADMAP `(live: …)` entries are decisions,
  not prose — if a phase contradicts one, write an ADR first.
- `data/` stays read-only; the cook→manifest→load contract keeps `FORMAT_VERSION`
  discipline (bump + `#[serde(default)]` for additions).
- Commits follow CONTRIBUTING.md (`type[area]…`, ≤72 chars, imperative,
  verification recipe in body); everything on `main`.
- Never edit `assets_cooked/` by hand — regenerate via `ll_cook`.

---

## 5. Target architecture

```
ll_game/src
  main.rs            # CLI + composition only (App::new, run_app)
  app/               # winit event loop, window, App vs World separation
  state/             # RunState FSM: Boot→Title/Menu→Playing→Death→LevelEnd→…
  menu/              # menu screen, level select, options (later)
  config/            # global config + key-map-as-data loading (file/CLI)
  level/             # level registry; build world from manifest; ONE
                     # classification pass → owned entities (replaces is_*)
  rows/              # ONE row-clock/loop/tempo implementation (fixes 5-way dup)
  playback/          # shared "advance animator → frame + mirror" component
  combat/            # FightKit + fight step (lion half + creature half, one law)
  entities/          # balloon, surprise, crown, wind-up, chisel (domain-
                     # aligned, merged with powerups/items where they pair)
  present/           # sprite builders, HUD, letterbox/view law (one copy)
  lion/ terrain/ follow/ sound/ mechanics/ inputs/ films/ assets/   # keep, tidy
```

- `App` owns window/renderer/bundle/registry; `World` owns one level's state
  (lion, terrain, creatures, …). Menu/screens never see level internals.
- `RunState` enum replaces `title: Option` / `film: Option` / `run_ended` flags;
  `frame()` dispatches on it (this is what the current Option early-returns
  already are — make it explicit, don't invent new behaviour).
- Config split:
  - **global**: key bindings, window/zoom ladder, audio (master/voices),
    title beat lengths, HUD scale — loaded from a config file (RON, like the
    manifest) with code defaults; CLI overrides.
  - **per-level**: engine-law knobs that differ per level (spawn, death line,
    climb pace bounds, water speed, death tune, music/film choice) → new
    sections of the cooked `manifest.ron` (authored in ll_cook, version-bumped);
    a `levels.ron` registry enumerates implemented levels for the menu and the
    `--level` flag.
- One row/tempo implementation shared by lion, creatures, gadgets and objects
  (first check the README note about creatures' deliberately old span law and
  decide via ADR whether to unify it).

---

## 6. Phases

Work one phase per session chunk; commit per task. Exit criteria apply to every
phase: clippy+tests green, no behaviour change unless the phase says otherwise,
short ADR if a decision is non-obvious. Update this file's checklist as you go.

### P0 — Baseline & characterization tests (safety first)
Skills: `technical-debt`, `tdd-workflow`, `codebase-onboarding` (fresh sessions), `systematic-debugging`.
- [x] Commit the pending `opencode.json` + `docs-for-ai` additions (`chore[repo][skills]`).
      (Landed pre-plan as f7ef11b — verified via git log 2026-12-01.)
- [x] Debt register: copy §3.2 items into tasks below (that's mostly this doc — keep, don't duplicate).
      (Verified §3.2→task map: 1→P1+P3, 2→P3, 3→P1 entities, 4→P1 level_build, 5→P2,
      6→P4, 7→P4+P6, 8→P1 view/present, 9→P7. No separate register file.)
- [x] Add characterization tests for the unprotected flows: title→film→level
      sequencing via the headless harness; key-binding behaviour as a table
      test over a to-be-extracted key map; draw-order invariants of
      `hud_sprites`/`object_sprite` on a pinned scripted step.
      (Landed as c5d091c flow through the harness, e0749ac the key-law table,
      d3fe6aa draw order; the plan's opening-script premise corrected by
      evidence — see the golden task's note. Intentionally NOT pinned, until
      a windowless mid-run picture exists: the composed belt/deflation
      PICTURE (its builders are pinned; the belt only reaches a windowed
      frame, which is not hashable) and the film LEG of title→film→level
      (no films exist in the bundle today — pinned only as absence). The
      keyboard's KeyCode→latch copy is not testable unit-level yet — it is
      an explicit part of the P4 key-map task.)
- [x] Record a golden log + `--shot` hashes for the standard opening script
      (cheap regression anchor for P1–P3). (`scripts/golden.sh record|check` —
      windowed logs pinned; the picture pinned is the windowless rest shot, since
      a windowed end-shot's plane animation rides the wall clock, not the step.)
Exit: new tests green against unmodified code; golden anchors recorded.

### P1 — Split `main.rs` into modules (pure moves first)
Skills: `refactoring`, `modular-monolith`, `clean-code`, `rust-skills`
(`proj-mod-by-feature`, `proj-pub-crate-internal`), `contextual-commits`.
- [x] `view` module: viewport/letterbox/zoom law (main.rs ~4474–4580) — then
      delete the re-inlined copies in `frame_title`/`frame_film`/`run_shot`.
      (Landed as 5c2a056, verified pure move — framing tests moved with it,
      golden anchors identical. No re-inlined copies existed: those paths
      already call frame_for; run_shot's whole-world picture is a different
      frame by design (no letterbox, own render target).)
- [x] `present` module: sprite builders (~6246–7084: objects, actors, water
      tracks, swimmer, HUD, death screen).
      (Landed as 5c1a608, verified pure move — byte-identical blocks,
      golden anchors unchanged. Physics-facing neighbours stayed in
      main.rs deliberately: lion_body, object_picture_box,
      attached_pictures, take_presses, the lion_sheet selector.
      SwimmerPart moves here as the picture's split at the water line,
      not an entity — the entities task below keeps the rest.)
- [x] `combat` module: `FightKit`, `load_fight`, `step_fight`, blow spans.
      (Landed as 775bade, verified pure move — verbatim blocks, golden
      anchors unchanged. What serves bodies rather than blows stayed in
      main.rs (lion_body, boxes_hit, push_lion_off_bodies, row clocks —
      P2 homes those).)
- [x] `entities` module: `Balloon`, `SurpriseBox`, `Crown`, `WindUp`,
      `ChiselPass`, `SwimmerPart` out of main.rs (pair with `powerups`/`items`).
      (Landed as a378fd6, verified pure move — 22 blocks diff-check visibility
      only. SwimmerPart went with `present` (5c1a608): its water-line split is
      picture, not entity. object_animator, power_effects/grant and
      animal_left_behind stay until their owners (P2 playback, powers, combat)
      are drawn.)
- [x] `level_build` module: `init()`'s per-world construction + the
      classification predicates → one ownership pass producing owned entities
      (kills the `machine_owns` scatter).
      (Landed as f9a1e7e: level_build.rs holds the builders and ONE table,
      Owner::owner_of/ownership, computed once per level and asked by name
      everywhere; machinery_of/machine_owns fold into its arms, both docs
      preserved. Behaviour proven unchanged by the suite + golden anchors.)
- [x] `Game::frame()` → named phases (`physics_tick`, `advance_playback`,
      `follow_camera`, `build_frame`, `present`, `check_run_end`); each ≤ ~120 lines.
      (Landed as f053cb7: frame() now only orders the phases; the step loop,
      the lion's rows and the sprite list each split one level deeper
      (tick_input/step_lion/step_bodies/step_verbs/step_machines/tick_audio_edges,
      lion_playback/set_lion_playback, backdrop/placement/air-ground/figure) so
      every named phase stays near the cap. Bodies moved verbatim except the
      field borrows and the owned-timeline copy at the lion_playback boundary;
      behaviour proven by the suite + golden anchors, not claimed as a pure move.
      Three moved blocks stay above the ~120-line guide — the action row-map
      (`lion_playback`, 181), the draw-order pass (`placement_sprites`, 157)
      and `step_lion` (118) — because each is one law of this engine and has
      no honest seam; splitting them further is P2/P3 work, not naming.
      Phase review over `e2cc690..HEAD` found one real behaviour break in this
      task and it is fixed: the frame read `lion.action()` after the sit
      trigger instead of before it, which drew the sit's first row a frame
      early (c40ff64), anchored by a new 1 800-step flow test plus the level's
      own wait pinned from `[A_DRAP]`'s rows (aff44a6); the review's other
      findings were applied as 6777943 and b339fbf.)
- [x] Shrink `main()`'s ~110-field literal: `Game::empty()` / `Default` builders
      per subsystem struct.
      (Landed as 69f16f6: the 112-field literal moved whole into `Game::empty(args)`,
      now the only way a Game is built; `main()` is three lines of intent. Field
      values untouched — the same values, named once instead of hand-written at
      the call site. Per-subsystem `Default` builders are NOT added: the struct
      doc already carries each field's meaning, and a second default layer would
      only hide where a world field is supposed to be filled by `init`.)
Exit: main.rs < ~800 lines (CLI + composition + App glue); zero logic changed
(diff is moves + renames); suite green.
      (NOT met, honestly recorded: main.rs is 8 335 lines, 5 209 before its
      `mod tests`. All seven P1 tasks above are landed and every phase of a
      frame carries its own name; the rest of the file is the `Game` struct,
      `init()`, `run_shot`, `on_key` and the App glue, whose owners are P2
      (the `rows` module, shared playback) and P3 (`App`/`World`, `RunState`).
      Re-check this number at the end of P3 rather than pretending a smaller
      P1 did it.
      (Re-checked at end of P3: NOT met — main.rs is 8 447 lines. P3 gave
      the rest of the file the owners the plan named (`App`/`World`/
      `RunState`, 68eea78 + 3fc8d51), but the frame phases and free
      helpers still sit in `impl World`/`impl Game` inside main.rs;
      physically moving them into their modules is a separate,
      behaviour-preserving move this plan never scheduled as its own
      task. Flagged for the P7/P8 docs-and-clean-up pass to record
      where each module actually lives.)

### P2 — Unify duplicated laws
Skills: `refactoring`, `design-patterns`, `rust-skills` (trait rules), `platformer` + `game-ai` + `physics-tuning` (domain correctness), `code-review`.
- [x] One `rows` module for row timing/loops/tempos (replaces lion `Animator`
      row-sums, creatures `row_clock`, gadgets `state_seconds`, main
      `row_clock_*`); feed scale becomes an explicit parameter, not a caller law.
      ADR on the creatures-span divergence first.
      (Landed as c5f1a87 (ADR 0001: unify the arithmetic vocabulary, keep the
      two cycle-window laws and the per-row-vs-summed rounding named at the
      call — the span law and the Walkman window are separate engine decisions)
      and 6c6d5b5 (rows.rs: one ÷4 name, chisel's ÷3 passed as an argument,
      `span_loop` beside `loop_rows`, Tempo moved out of lion). Verified:
      suite green first run, clippy clean, golden anchors byte-identical,
      duplicate greps empty.)
- [x] Shared playback component (`frame + mirror + advance`) used by creatures,
      thrown, gadgets, objects, boulders (kills ~6 near-copies).
      (Landed as 9778333: playback.rs holds `Animator` (moved from lion.rs,
      diff-verified byte-identical except one test-visibility change) beside
      `held_frame`/`draw_mirror` — the one clamp/NO_ART-hold/rest-frame resolve
      now used by all five living draw paths. The placed-object passes were
      verified NOT duplicates: shipped records reach them with NO_ART rows and
      empty timelines and they answer with the sheet-clamp, a picture
      difference kept and documented pending its own decision. Suite+clippy+
      golden green at the commit.)
- [x] One implementation of the one-blow-per-window fight law (used by both
      sides), one `MAX_FALL`.
      (Landed as 71f50a3: `combat::blow_is_out` is the one window test —
      the lion's (ticks) and the animal's (seconds) both call it, clocks
      stay per-side per ADR 0001; `combat::BlowBudget` replaces both
      per-gesture budgets (`last_hit_fight` id-compare and `lion_blow_open`
      bool, the latter now keyed by a `gesture` counter); one `MAX_FALL`
      in lion.rs, the creatures copy deleted.)
Exit: grep for the removed duplicates returns nothing; suite green.
      (Exit met: `last_hit_fight`/`lion_blow_open` greps empty, no second
      window test, exactly one `const MAX_FALL`; 14 targets green,
      clippy clean, golden anchors byte-identical at 71f50a3.)
      Review outcome (reviewer over 3ef9f3e..9881f04): all five phase
      promises MET, no blockers; the `Animator` move byte-diff showed
      exactly the one allowed visibility change; the gesture-counter
      fold proved equivalent walk-by-walk. Valid findings cleared in
      b2ceed8 (stale doc names ×2, `row_ticks`-named closures renamed,
      merged `use crate::rows`, triple-blank gaps). Declined on
      purpose: `apply_fight_pull`'s (from,to,px) carry windows are not
      blows; `rows::PHYS_DT` import from `lion` noted for the
      constants-home pass (P3/P8).

### P3 — App vs World, `RunState` FSM
Skills: `state-machines` (model it on paper first), `design-patterns`, `solid-principles`, `systematic-debugging`.
- [x] Introduce `App` (window/renderer/bundle/config) and `World` (one level);
      `init()` splits into `App::new` and `World::load(manifest)`.
      (Landed as 68eea78: `App` = window/renderer/shared textures/launch
      config, `App::new` is init's window section; `World` = every field
      read from the level's records, `World::load` is init's level
      section; `Game` keeps only the run-flow fields. Field split was
      parser-checked 9/81/22, every doc moved with its field, every
      default taken from `Game::empty`'s literals.)
- [x] `RunState` enum (Boot, TitleCard, [Menu], Playing, Deflating, LevelEnd,
      Ended) replacing `title/film/run_ended` Options/flags; `frame()` and
      `on_key()` dispatch from the state table. Keep current transitions exactly.
      (Landed as 3fc8d51: one `Game::run` table, both dispatch sites open
      with the same `sync_run_state`; `Deflating`/`LevelEnd` are derived
      mirrors of the lion's own state — the clock law is unmoved, the
      impossible flag-combinations become unrepresentable; the ending
      film's `asked` flag and the `END_FILM_SEEN` beat kept clause for
      clause; `film_tex` moved to `App` as the renderer cache it is.
      `[Menu]` is a variant P6 adds — the enum and dispatch are ready.)
Exit: menu can now exist as one state; switching `World` in and out works
headless (level reload without window recreation).
      (Exit met: 9d3ad06 adds `a_level_comes_and_goes_with_the_window_nowhere_in_it`
      — ZARIA.01 loaded, dropped, loaded again through one renderer with no
      window anywhere, `World::load(args, zoom, renderer)` needing nothing
      of the window side; flow test for the title-card sequence unchanged;
      suite+clippy+golden green at every P3 commit.)
P3 review (five promises all MET — field split 9/81/22 literal-for-literal,
init bodies pure modulo the declared moves, the RunState walk equivalent
clause-by-clause): one real finding fixed in the review-cleanup commit —
the derived mirror was only re-synced at frame/key tops while the replaced
code probed the lion live below `physics_tick`, so a `--steps` run ending
on exactly the departure's start tick could let go mid-departure; fixed by
re-syncing after the fixed step, pinned by a new boundary test. Nits
cleared there too (init error path, `--mute` in the headless test, stale
docs).

### P4 — Externalize configuration
Skills: `input-systems` (key-map-as-data + later rebinding), `feature-flags`,
`clean-code`, `naming-conventions` (config key vocabulary), `rust-skills`
(`serde-*` rules: `serde-default-compat`, `serde-deny-unknown-fields`,
`api-parse-dont-validate`), `ticket-execution`.
- [x] Key map → data (single source for `on_key` **and** the `inputs.rs` DSL);
      keyboard bindings configurable through a config file, defaults preserved.
      (P0 pinned only the DSL side's `StepInput` footprint — the table in
      `inputs.rs`. This task must ALSO pin the keyboard half: the
      `KeyCode`→latch arms in `on_key`, unreachable from unit tests until
      the map is extracted. Table test first, extraction second.)
      (Landed as 39325cd: `keymap.rs` holds `KeyAction` (each variant's
      doc carries the key law that was in the `on_key` arm + the DSL verb
      that means the same intent — one vocabulary, both halves point at
      it), `DEFAULT_BINDINGS` as a data table, and the whole-action
      rebind/parse rules. The keyboard half is now pinned:
      `the_default_map_is_the_shipped_key_law` asserts exactly the 23
      shipped pairs; defaults preserved — `--config` rebinds only the
      actions it names. `on_key` dispatches through the map, every
      condition kept; goldens byte-identical, 270 unit + 5 flow green.)
- [x] Global config file (RON) → window/zoom, audio master/voices, HUD scale,
      title/film beats; CLI flags override; everything else keeps code defaults.
      (Landed as a4364fd: `config::Launch` resolves default → file → flag in
      one place, `init` builds it before any window exists; the file is one
      named RON struct, every section optional, unknown names refused whole.
      The shipped defaults moved with their stories (`DEFAULT_WINDOW/ZOOM/
      HUD_SCALE/TITLE_BEAT/ENDING_BEAT`; audio defaults stay with the
      mixer in `sound`). Order pinned by tests (flag > file > default) and
      live: `title_beat` 0.5 / 30.0 / absent walks the card exactly as the
      file says; goldens byte-identical without a file.)
- [x] Per-level config: move `Args` engine knobs (`--easy`, `--water-speed`,
      `--dry-falls`, `--climbs-down`, `--energy`) and the module constants that
      are per-level law (death line offset, climb pace bounds) into a new
      `manifest.ron` section authored in ll_cook (`FORMAT_VERSION` bump +
      `#[serde(default)]`); fix the fixture builders.
      (Landed as 8df0757: `manifest.gameplay` — life at start, water pace,
      props let down / falls cut, the easy doubling, the climb band, the catch
      row — every field at the shipped default with its law's story moved
      beside it; `CATCH_BELOW_PICTURE` and `CLIMBABLE_PACE_LIMITS` are gone,
      read through the manifest instead. The five flags became ASKS (bare
      still yes for the golden scripts, `--flag false` declines the level,
      silence lets the level answer). Fixture contract: schema.rs round-trips
      NON-default values and a cut section; the shipped bundle re-cooked,
      never hand-edited, and a test pins it records exactly the shipped
      numbers. Live: `easy: true` in a bundle copy doubles the boxes with no
      flag; `--easy false` over it declines.)
- [x] `levels.ron` registry + `--level` selecting a slug from it; drop the
      `zaria-01` default from `Args`.
      (Landed as 74966db: `assets_cooked/levels.ron` beside the bundles it
      indexes — slug/name/path, and `default:` is the old Args default moved
      into data. `--assets` raw > `--level` slug > catalog default, the
      unlisted slug refused naming what exists; `main()` stamps the answer
      once so `--shot`, `World::load` and the film readers see one bundle.
      The flow tests are untouched and green — the catalog answers them the
      same bundle from the same cwd.)
Exit: `grep 'const JUMP_VELOCITY' crates/ll_game/src/lion.rs` stays (engine
feel constants stay in code — they are law, not config), but bindings, audio,
window and per-level knobs are data; both levels' e2e tests pass unchanged.
      (Exit met at 19aa3b3: `const JUMP_VELOCITY` present in lion.rs;
      bindings (`keymap` + `--config`), audio/window/zoom/HUD/beats
      (`config::Launch`, one order default→file→flag), per-level law
      (`manifest.gameplay`, cooked and recorded at the shipped numbers,
      pinned against `COLUMN_SPEED_PX_PER_S` itself), and the level choice
      (`assets_cooked/levels.ron`) are all data; the 5 flow tests are
      byte-unchanged and green, goldens byte-identical. Review outcome
      (reviewer over 37918a0..HEAD): promises 1, 2, 4 met; promise 3 met
      after the one BLOCKER — the recorded water default was the prose 161,
      not the shipped 27×6=162 — fixed and pinned in 19aa3b3, along with
      the `Level` serde boundary, the doors answered at the process
      boundary, and the stale doc names (README, flow comment). Declined
      on purpose: energy-over-100 validation (`set_energy` owns those
      bounds); refilling NEW lives from the level's start energy (engine
      law, now documented as such on the field).)

### P5 — Main menu (ROADMAP v0.2 scope)
Skills: `state-machines`, `input-systems`, `tdd-workflow`, `code-review`;
check ROADMAP v0.2 acceptance criteria before closing.
- [x] Menu state with keyboard navigation; "start level" → `World::load`.
      (Landed as 3a9b27c: `RunState::Menu` owns the window like the title
      card does; `framed_start` (recorded once by `main`) frames only the
      game starting itself — measurements, flows and goldens untouched;
      the shipped key map read per state (move=cursor, jump[Space]=start,
      Escape=quit); starting IS the two calls P3 pinned as the
      level switch, and the level opens with its own card. Pinned at the
      process boundary: a real bare launch lists the menu and raises no
      card until answered.)
- [x] Level select gated to implemented levels (the registry makes this honest).
      (9d06f92: the menu rows are built from `levels.ron` at that moment,
      entry-for-entry in its order — implemented means listed; a listed
      level without a card keeps its row drawn black, the cursor law runs
      over the real list. The menu invents no text: no letter sheet
      exists in the authored art, so it presents each level by its own
      card — the title-card law, and no invented glyphs.)
- [x] Boot chain: `LOGO.IS` / `INTRO_P.IS` / `PRAWA.IS` films before the menu
      (already cooked/available as raw `.IS`), skip-on-key law as the title's.
      (Landed as fd323a3: `menu::chain` — the ROADMAP's three, in its order,
      raw in the source tree because they belong to the GAME, not a level;
      the same pinned `ll_format::is` reader and the same `FilmPlayer` block
      clock; `--data DIR` mirrors `ll-cook --data`, empty dir = no screens.
      `RunState::BootScreens` with the title card's skip law (fresh key, no
      seen-first beat — they open the game, they don't follow a fight); a
      screen that won't parse is passed with a word; silent before any level
      mixer exists, said plainly in the code. Pinned at the process boundary
      both ways: bare launch = LOGO first, no menu yet; empty `--data` =
      menu at once.)
- [x] Losing all lives returns to the main menu; finishing a level starts the
      next from the registry when it exists, else returns to the menu (match
      ROADMAP wording exactly; update the v0.2 journal entries).
      (Landed as b9b04f5: the mirror's `Deflating → !deflating` edge at the
      count's zero hands the window to the MAIN MENU (a measured run keeps
      the old count-stops law — goldens byte-identical); a won level asks
      `levels::next` — the catalog's order is the level order — and with no
      entry registered after ZARIA.01 the menu takes the run, exactly what
      "starts the NEXT level" means when there is no next. `--lives N` makes
      the last life a scenario. v0.2 journal entry written in ROADMAP.md and
      the "Skipped until…" paragraph updated to say the menu half now
      stands. Pinned in a real window: one life below the level's line →
      deflation ends on the menu listing the registered levels.)

Review outcome (reviewer over 895b1ae..HEAD, code-review skill): the chain
works and the determinism law was verified BY RUNNING (suite + goldens
green at the reviewer's hand too); three blockers, all fixed and pinned in
5e1d944 — (1) `--frames N` was missing from the framed-launch test, so a
bounded run opened the frame forever instead of exiting (README law; now
`opens_with_the_frame`, pinned by a unit test over every aimed/bounded form
and the flow `a_bounded_frames_run_still_exits`); (2) the last life's audio
followed him into the menu (level tune restarted after the hand-off;
deflation tune never stopped on the skip path) — the hand-off stops both and
clears the edge; (3) "Space AND Enter" was not the shipped map — the map
says Space is the ONLY jump key, and the wording (module docs, key comment,
journal, plan note) now says so. Suggestions taken: bracket drawn on the
picture's own edges (it was off-screen/black-on-black), `start_level` clears
held keys and latches, an unreadable catalog lets go of the window instead
of looping, and the boot chain's END→menu is pinned (`the_end_of_the_boot_
chain_is_the_menu`). Nits taken: dead `Entry.card` dropped, no per-frame
clone, `--lives` bound documented, letterbox choice commented.
Exit: MET — "boot → menu → level": boot's front and chain-less menu are
window-pinned (`a_bare_launch_opens_on_the_menu`,
`a_launch_without_boot_screens_opens_on_the_menu`), chain end → menu is
unit-pinned, and menu → level is pinned on the real renderer with the real
`World::load` — the windowed harness has no key-injection, the same
convention P3's level-switch test used. "death-out → menu": window-pinned
(`the_last_life_brings_up_the_main_menu`). Measured runs provably
untouched: 379 tests green, clippy warning-free, goldens byte-identical.
Exit: ROADMAP v0.2 acceptance list verifiable end-to-end (boot → menu → level;
death-out → menu), window-verified per convention.

### P6 — New-level extension seam
Skills: `modular-monolith`, `epic-planning`, `tdd-workflow`.
- [x] Make ll_cook's level tables data (`death_tune` etc.) so a new `--level`
      bakes without Rust edits.
      (628971c. The whole-cook survey found exactly ONE per-level Rust table —
      `death_tune`'s chapter pairs (format 33) — now `assets_cooked/bake_laws.ron`
      parsed by `ll_cook::bake_laws` (`--bake-laws`, default documented); the
      title/film "laws" already read the level's own descriptor stem, and
      `Gameplay` is the recorded default (P4), not a per-level branch. Proven
      behaviour-preserving: ZARIA.01 re-cooks BYTE-IDENTICAL through the data
      path; the old table test now runs through the file, and the file's rows
      and order are pinned.)
- [x] A per-level accept recipe harness: cook → scripted route → expected log
      (codify the "accept per level" the ROADMAP demands for v0.3+).
      (90ce751: recipes as data (`scripts/recipes/<slug>.sh` — cook key,
      routes, feel line); `scripts/accept.sh record|check` runs the
      ROADMAP's three halves — clean cook (any warn line IS an
      unknown-record fallback), every route through the shared anchor
      mechanism (`scripts/anchor.sh`, factored verbatim from golden.sh,
      same anchor files), and the window-verified feel kept honestly
      human. ZARIA.01's recipe reuses the P0 anchors as its accepted
      routes and adds the clean-cook half.)
- [x] Prove the seam: run ZARIA.02 through cook + the harness as far as its
      content allows (it is the next level in the plan — do NOT implement its
      gameplay here; that's v0.3's job).
      (546cbca + 9dc5528: the cook of ZARIA.02 is CLEAN — the one archive
      fact it taught was its belt's `crown=on` switch dialect, now parsed as
      what it is and said out loud, never guessed past (9dc5528, ZARIA.01's
      bundle byte-identical through it). Its recipe walks from the level's
      OWN authored spawn, no route crosses the animals v0.3 owns; the anchors
      re-check byte-identical. The Exit sentence runs as a test
      (`level_seam`): cook + ONE added levels.ron entry + the real binary =
      the game loads and frames a level it never heard of, zero ll_game
      change. Deliberately NOT registered in the shipped catalog: the menu
      lists only accepted levels — its animals wait for v0.3.)

Review outcome (reviewer over f9611df..HEAD, code-review skill): APPROVED,
zero blockers. Verified by running: golden.sh factoring byte-identical and
anchors green, both accept recipes green, ll_cook/ll_format/level_seam
tests run against the real trees, no `assets_cooked/zaria-01` change, no
`crates/ll_game/src` change at all. Comments taken: the P6 insertion had
severed a law comment mid-sentence and an old list wrongly named TUNGA.11
chapter-less (3844ddd, plus the warn-is-a-fallback convention documented at
its source, which is what makes the clean-cook check exact); recipe state
now resets between recipes (4abf64d). Accepted as-is: accept anchors are
committed files re-checked by hand, the same posture as the P0 golden
anchors.
Exit: MET — "adding a level = data + one registry entry + its accept
recipe; no changes to ll_game internals" is a passing test
(`one_registry_entry_carries_a_new_level_to_the_game`: real cook → one
`levels.ron` line added → real binary loads and frames the level). The
one honest caveat, in the record: ZARIA.02 taught the parser a grammar
fact (`crown=on`) — answered as a general grammar extension in ll_format,
not a per-level special case, which is exactly the kind of edit the Exit
prohibits only in ll_game. 383 tests green, clippy clean, goldens
byte-identical.
Exit: adding a level = data + one registry entry + its accept recipe; no
changes to ll_game internals.

### P7 — Documentation reorganization
Skills: `diataxis-docs` (audit + split), `readme-writing` (new entry README),
`docs-for-ai` (AGENTS.md + self-contained sections), `adr-records`,
`c4-model` + `mermaid-diagrams` (architecture diagrams).
- [x] Inventory README/ROADMAP headings → assign every block to a quadrant
      (tutorial / how-to / reference / explanation) per Diátaxis.
      (Audited by a read-only pass, then VERIFIED mechanically (fence-aware
      scan agrees with every count): README = 10 real headings (H1 + 9 H2 at
      1,13,22,47,124,192,2602,2697,3265,3272), 6 fence pairs — the giant
      ```sh fence spans 196→2585 and wraps ~2,300 lines of journal prose as
      shell comments; 50 stray `#`-prose lines outside fences in runs
      2902–2904, 3199–3212, 3226–3251, 3255–3263 — these ARE the P7 Exit's
      "stray H1 leaks", they die with the split. ROADMAP = 7 real headings,
      zero fences. Spot-check of 10 README commands against Args/cli: none
      stale, but README never documents `--level/--assets/--config` (the
      P4/P6 launch surface). The inventory map (kind → destination):
        R1–12 landing → short README; R13–21 workspace ref → architecture.md
        R22–46 cook how-to+manifest ref → asset-pipeline.md; R47–68 run+keys
        → README quickstart; R69–123 harness-flag ref → testing-and-harness.md
        R124–191 picture-shape law (dated) → rendering-and-camera.md + JOURNAL
        R192–2585 giant fence: 196–239 recipes → testing-and-harness; the
        laws (collectibles/water/walls/pickaxe/fight/throw/animals/boxes/
        lives 241–1633, 2322–2540) → gameplay-mechanics.md; audio laws
        (Walkman 953–1014, samples/rates/standing 1634–2168, sounds table
        2602–2696) → audio.md; IS codec 2169–2252 → asset-pipeline;
        outline/lens 2253–2321 + parallax 2541–2584 + camera 3133–3212 →
        rendering-and-camera; dated narrative (30 dated lines) → JOURNAL
        R2586–2601 --script DSL ref → testing-and-harness.md
        R2697–3132+3213–3225 construction conventions → engine-conventions.md
        R3226–3263 frame-rate law (duplicated 3×: also 2786–2792) → ONE copy
        in engine-conventions; R3265–3271 gates/grammar → AGENTS.md
        RM v0.1/v0.2 dated entries (15–1439) = README duplicates — laws live
        ONCE in the topic docs, the dated story ONCE in JOURNAL, ROADMAP
        keeps goals + pointers; RM v0.3+ tables and P5 entry stay.
      Also noted: the deflation-tempo "built then REJECTED" decision
      (R2449–2458) reads like ADR material — JOURNAL holds it; no new ADR
      required by this plan.)
- [x] Create `docs/` split by topic: `architecture.md` (with C4/mermaid
      diagrams + ADRs kept under `docs/adr/`), `asset-pipeline.md`,
      `rendering-and-camera.md`, `audio.md`, `gameplay-mechanics.md` (the laws),
      `testing-and-harness.md` (the runnable recipes only), `engine-conventions.md`,
      and **`CHANGELOG.md` (or `docs/JOURNAL.md`) holding the append-only dated
      journal entries** currently inside README's giant block.
      (Eight writers over disjoint files, verified by the orchestrator against
      the tree: architecture 409 (3 mermaid — containers, real 25-module
      component map, the 8 real RunState arms — and the exact "Game flow:
      boot chain, title card, menu, level switch" anchor task 5 needs),
      asset-pipeline 392 (every printed command re-run rc=0; the cook re-run
      twice — bundle SHA-identical, git-clean), audio 490 (all 27 canonical
      rows, 13 400/16 400 Hz law), gameplay-mechanics 403 (constants exist
      in code: MAX_LIVES=9 et al.), rendering-and-camera 355 (old anchor
      "The picture's shape" kept), engine-conventions 488 (three duplicated
      frame-rate-law copies merged to one), testing-and-harness 461 (every
      recipe RAN; honest updates where README expectations went stale — the
      timing recipe now ends at the menu by design), JOURNAL 1118 (35 dated
      entries, days descending, quotes verbatim). Every topic doc ≤490 lines
      (Exit ~500); fence-aware scan: ZERO stray H1 lines in all eight; the
      duplicated README↔ROADMAP laws live ONCE in the topic docs, dated
      story ONCE in JOURNAL.)
- [x] README becomes a short entry point: what this is, quickstart, links
      (readme-writing checklist: verified commands only).
      (75 lines. Every command it prints runs: `cargo run -q -p ll_game`
      started and stayed up (timeout-124 proof); the cook recipe ran twice
      today, rc=0, bundle git-clean. Fence scan: zero stray H1s. Every
      relative link resolves to a file in the tree. Version claim matches
      `git tag` exactly (only v0.0 tagged — the ROADMAP answers "what is
      built, what is next"). Player keys kept; every law moved to its
      topic doc with a link, per the inventory.)
- [x] AGENTS.md at repo root: build/test/lint commands, commit grammar,
      invariants from §4, "docs live in docs/" (docs-for-ai rules: terse,
      every command runs as written).
      (59 lines. Every command run as written: build rc=0; test 15 targets
      green; clippy 0 warnings; golden.sh check and accept.sh check green;
      `cargo run -q -p ll_game -- --level zaria-01` alive under a bounded
      probe; the cook recipe verified today. Carries: the grammar the
      commit-msg hook enforces (it rejected one subject this very phase —
      it works), the §4 invariants verbatim in spirit (faithfulness first,
      ADR-before-contradiction, read-only data, FORMAT_VERSION, never
      hand-edit bundles, the determinism law, warn-is-a-fallback), the
      P6 level-addition seam with its pinning test, and "documentation
      lives in docs/".)
- [x] ROADMAP: leave the version-goal structure; add cross-links from v0.2 to
      the new menu docs.
      (Diff is 9 inserted lines, two cross-links, and nothing else: the v0.2
      section header and the P5 entry's own line each point to
      docs/architecture.md#game-flow-boot-chain-title-card-menu-level-switch
      — slug generated from the real heading and matched programmatically.
      Version-goal structure, the ✅/⬅ markers and every (live: …) entry are
      untouched: they are decisions, not prose. Verified: `git diff` shows
      only the two insertions; fence scan: ROADMAP still has 0 fences and
      exactly its 7 real headings.)
Exit: no doc file > ~500 lines except the journal; every README command runs;
no stray H1 leaks from un-fenced blocks.

Review outcome (reviewer over f8164d9..HEAD, code-review + diataxis lenses):
REQUEST CHANGES → applied. The one blocker: the climb law lived with full
numbers in TWO topic docs, phrased differently — the phase's own law-forbids-
it doctrine; now single-homed in gameplay-mechanics, engine-conventions keeps
only its construction half and links (86f48fa, which also single-homes the
pickaxe pass and the fish leap). AGENTS.md now points at CONTRIBUTING.md for
the hook's real vocabulary instead of an incomplete list (1bd6c79). The
reviewer's question on attack-open rows 6/5/5/4 vs the old 7/6/6/5: the
renumber is deliberate — the OLD README contradicted itself (line 540 vs
line 1226, the latter explicit "in the row numbers the game plays with"
against `ObjectAnim.contact: 4`), and the newer measured record (ROADMAP:940)
agrees 6/5/5/4; seconds unchanged, so no behaviour drift. The suggestion to
shrink ROADMAP's duplicate (live:) prose was NOT taken: task 5 says leave the
version-goal structure, and §4 says those entries are decisions, not prose —
the docs/ cross-link marks the canonical home instead. Corrections to my own
tick notes, honestly kept: AGENTS was 57 lines at review time (grew with
1bd6c79), the old README had 38 dated lines, not 30.
Exit: MET, all three clauses RUN by the reviewer, not read — max topic doc
490 (audio; engine-conventions down to 466), JOURNAL 1,118 exempt; README's
two commands verified running (build rc=0; play alive under bounded probe);
fence-aware scan across README/ROADMAP/AGENTS/CONTRIBUTING/all docs: zero
non-heading `#` lines outside fences.

### P8 — Final quality & naming sweep, then delete this file
Skills: `naming-conventions`, `clean-code`, `dead-code-removal`,
`sharp-edges`, `code-review`, `git-workflow`.
- [x] Naming pass over the new module APIs (domain vocabulary: the docs' words —
      "row", "timeline", "placement", "supply", "offer" — should be the code's
      words).
      (Audited read-only in both directions, then verified by the orchestrator:
      ALL ~130 backticked identifiers in the docs exist in code; every log line
      the docs quote verbatim exists verbatim (18 checked, incl. the water line,
      the grip line, the refusal line); rows/playback/combat/level-build/menu/
      config vocabulary is one-word across docs↔code ("row", "timeline", "tempo",
      "blow", "wind-up", "grace", "offer", "supply", "placement"). Findings all
      fixed: the level list was "registry" in one log line + comments and
      "Catalog" everywhere else in the engine — one word now, catalog, in code
      (951c4db) and every doc paraphrase (f85dc8a), with the plan's P6 sentence
      kept verbatim inside its block quote; the one BLOCKER was a doc citation
      of a nonexistent `Game::left_behind` — fixed to the real `World` field;
      `way_in_seconds` renamed to `deflation_way_in_seconds` (f97a325). Two
      nits kept as-is on purpose: `ROW_MS_IN_S`'s documented feed bake, and
      legacy unsuffixed px constants (~15 doc citations, no comprehension
      gain). Verified: full workspace 15 targets green, clippy warning-free,
      golden anchors byte-identical, accept recipes ok.)
- [x] Remove dead code left by the refactor; run the full quality gates + one
      live playthrough of the opening route.
      (7ead253, deletions only — 23 lines: ll_game's wgpu+glam deps (0 name
      sites since the P3 renderer port — compile-without-them is the proof;
      pollster kept, it boots the renderer) and ll_render's debug_render
      example (API covered by tests/offscreen.rs, cited nowhere). The dead
      hunt also PROVED the refactor left nothing else: every is_* predicate
      feeds the live classification chain, exactly one row-clock pair
      (loop_rows/span_loop — the dualism ADR 0001 keeps), no Option state
      flags survive, every manifest field has a reader or a test, zero
      orphan modules, every ll_format module consumed. The census examples
      stay (docs cite them). Gates after removal: 15 targets green, clippy
      warning-free, goldens byte-identical, accept recipes ok, and a live
      opening-route playthrough — the scripted walk-fling-crouch-walk at
      seed 0 through the real window, its throw-law line holding to the
      tick.)
- [x] Write the last ADR if any decision still isn't recorded.
      (Audited — there is none. Every decision this refactor made has its
      home: rows unification = ADR 0001 (the only contested architecture
      question of the refactor, decided mid-P1); per-level-is-data + the
      non-registration law = architecture.md "The catalog seam" + the
      level_seam test + the AGENTS invariant; the accept bar =
      asset-pipeline.md + the lib.rs convention + accept.sh; the rejected
      deflation tempo = JOURNAL 2026-11-30 "built, measured, and REJECTED"
      (the P7 reviewer called it ADR-material and it is recorded as a dated
      decision, which is what it is — a design iteration, not an
      architecture stance); the menu hand-back law = JOURNAL P5 entry + the
      flow section; the word "catalog" = 951c4db/f85dc8a. A second ADR
      would duplicate a record, not create one — an ADR index with
      duplicates is worse than one ADR.)
- [ ] **Delete `REFACTOR-PLAN.md`** in a `docs[repo]` commit. ✅ done marker:
      the file no longer exists in `git ls-files`.

---

## 7. Risks & watch-outs

- Fixture churn: P4's `FORMAT_VERSION` bump touches hand-built manifest fixtures
  in many test modules — do it in one commit, use the `schema.rs` round-trip as
  the contract.
- The five row-clock implementations differ subtly (4× vs 1× feed); unify only
  after diffing behaviour against the golden anchors from P0.
- Tests couple to `assets_cooked/zaria-01/manifest.ron` (sheet-name integrity,
  e2e) — regenerate the bundle whenever ll_cook changes, never hand-edit it.
- Docs are a verification log: when P1–P6 change structure, journal entries
  remain true (they describe behaviour, not files) — but fix file references.
- Keep each phase's commits small (`refactor[game][<area>]` …); one task per
  commit, verification recipe in each body. If a session ends mid-phase, tick
  the checklist so the next session resumes cleanly.
