# AGENTS.md — leonpilation

A faithful Rust recompile of the 1996 platformer "Lew Leon" (Longsoft) —
every level, per the roadmap. Four
crates: `ll_format` (legacy parsers), `ll_cook` (asset cooking, offline),
`ll_render` (wgpu renderer), `ll_game` (the engine). **Documentation lives in
`docs/`** — the engine laws there are decisions, not prose; read
`docs/engine-conventions.md` and the topic doc for what you are changing.

## Commands — every one runs from the workspace root, as written

- Build: `cargo build --workspace`
- Test: `cargo test --workspace` (windowed tests skip cleanly without a
  display; the game holds one window at a time. A test whose input is
  not here says so and passes — §Input roots in
  `docs/testing-and-harness.md` is the order and the wording)
- Lint: `cargo clippy --workspace --all-targets` — must be warning-free
- Pin check (the picture and logs are byte-identical): `./scripts/golden.sh check`
- Per-level acceptance: `./scripts/accept.sh check` (clean cook, scripted
  routes; window-verified feel stays human)
- Cook a level (never hand-edit `assets_cooked/`):
  `cargo run -q -p ll_cook -- cook --data data --reference <LL_CD> --out assets_cooked --level ZARIA.01`
  (`<LL_CD>` = the original game's tree — `scripts/accept.sh` names it
  by the `$LL_CD` variable and by no path in this repo. `--data` is a
  directory holding the CD's own containers, which are a local copy:
  `<LL_CD>/LEO` answers the same thing where `data/` was not
  filled in. `--reference` is optional and only the films or a level
  this repo has no record for need it — the text layer is carried here,
  see below; with no disc the cook carries no films, its manifest names
  none, and at `RUST_LOG=warn` it says what it could not read)
- Cook every level the records carry (twelve bundles now staged): the
  loop and its honest warns — which trees speak and why — are in
  `docs/asset-pipeline.md` §Every level, in one run. A staged bundle is
  not a listed level — `assets_cooked/levels.ron` changes only with a
  level's acceptance.
- Vendor an original input (the one way anything enters `data/`):
  `cargo run -q -p ll_cook -- extract --container <LL_CD>/LEO/LEVELDES --out data/original`
- Play: `cargo run -q -p ll_game -- --level zaria-01`

## Commit grammar — `.githooks/commit-msg` enforces it

Set up once: `git config core.hooksPath .githooks`

- `type[area][part…]: subject` — whole subject line ≤72 chars, first word
  lowercase, imperative. The hook's exact vocabulary (ten types, the area
  and level-slug tags, the `!` breaking marker) is in
  [CONTRIBUTING.md](CONTRIBUTING.md) §Commit messages — it is enforced
  verbatim by `.githooks/commit-msg`. What daily work uses: `feat`, `fix`,
  `refactor`, `docs`, `test`, `chore`, with the crate or `repo`/`harness`
  as the area.
- `refactor[…]` changes structure ONLY. Any behaviour change is `feat`/`fix`
  and carries a verification recipe (`--script`/`--shot` commands and their
  outcome) in the commit body.

## Invariants (binding)

- Playability and consistency > faithfulness: what the game does at the
  controls, and one rule applied the same way in every case that meets
  it, outrank what the 1996 build did or what a literal reading of its
  records implies. A change made on that order names the record it
  overrode in its code comment and its law — the record is cited, never
  quietly dropped. Behaviour, timing, frame-counted laws and the picture
  itself are still the product; they sit below the two above.
  (Replaces "faithfulness > tidiness", 2026-12-02, with the user's own
  words: "playability over fidelity, doesnt matter how it works in
  orginal game"; see docs/JOURNAL.md.)
- A docs law or a roadmap `(live: …)` entry (`docs/roadmap/`) that a
  change would contradict:
  the law's doc carries the why; if the why is new, write it there and add
  a dated `docs/JOURNAL.md` entry.
- Nothing in this repository names another working copy — not code, tests,
  scripts or docs. The original game's own paths are written once, in
  `docs/provenance.md`; an input that is not carried here is named by the
  `$LL_CD` variable and by no path, with an in-repo default for every
  root (`data/`, `data/original/`, `assets_cooked/`, `config/` — and the
  game's own written memory under `saves/`, gitignored, named only by
  `config::DEFAULT_SAVE` and `--save`). A fact learned from
  someone else's recompile of the game is stated as this repository's own
  pin — the value, asserted by a test, and the date it was cross-checked.
- `data/` is a **gitignored local copy** of the original game's seven raw
  inputs (`ANIMACJE ETAPY SOUND INTRO_P.IS LOGO.IS PRAWA.IS AUTORZY.IS`,
  86.2 MiB): this repository does not carry them in its history — it
  carries their SHA-256s in `docs/provenance.md` and the bundles they
  produced (2026-12-01; the credits film joined the copy 2026-12-02). What IS tracked is `data/original/`: the level records
  and the two HD containers `ll-cook extract` wrote there; and a crate's
  `tests/fixtures/`: byte slices of the originals that
  `ll-cook extract --slice` wrote for the format pins, each named in the
  `FIXTURES.ron` beside it — record, offset, length, hash, none of them
  typed by hand. Nothing under `data/` is ever hand-edited — what is
  there is unmodified — and a new vendored input is a `chore` that
  records its SHA-256 in `docs/provenance.md` (the record-level ones are
  written by `ll-cook extract`, never by hand).
  The cook→manifest→load contract keeps
  `FORMAT_VERSION` discipline: additions bump it and carry `#[serde(default)]`.
- Never edit `assets_cooked/` by hand — regenerate via `ll_cook`.
- `config/game.ron` states the code's own default for every named property
  (pinned by `tunables::the_shipped_files_are_the_codes_own_numbers`) and is
  regenerated from the code, never hand-typed. A value MOVED there, or a
  section added to `config/levels.ron`, is an authored decision — the goldens
  and accept recipes keep pinning the un-moved values. A per-level section
  may never reach what the level's own `manifest.ron` states.
- Determinism law: `--script`/`--steps`/`--frames` runs never see films,
  title or menu; `--frames N` is a measurement (exits after N presented
  frames).
- Every record-not-found fallback in `ll_cook` logs at `warn`; a clean cook
  has no warn lines — the accept harness depends on that holding.
- Adding a level = its data + one `assets_cooked/levels.ron` entry + its
  `scripts/recipes/<slug>.sh` — no `ll_game` changes (pinned by
  `crates/ll_game/tests/level_seam.rs`).

## Don't

- Don't invent CLI flags — the truth is `Args` in `crates/ll_game/src/config.rs`.
- Don't touch windowed tests without the one-window convention (`GAME_RUN`
  mutex) and the no-display skip.
- Don't branch for feature work; everything lands on `main`. (The one
  exception is a preservation line — `milestone/vN.M`, cut when the
  next version starts — never worked on: CONTRIBUTING.md §Branches.)
