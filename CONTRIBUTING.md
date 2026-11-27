# Working conventions

## Commit messages — tagged subject lines

    type[tag][tag...]: subject

    Optional body: WHY this change, what was verified, wrapped ~76 cols.

Rules for the subject line:

- Imperative mood ("add", not "added"), lowercase start, no trailing dot.
- ≤ 72 characters.
- `!` before the colon marks a breaking change
  (`feat[lion]!:`), with a `BREAKING CHANGE:` body explaining it.

Tag types follow Conventional Commits; the tag SYNTAX is ours —
each tag in its own square brackets, no separators between them.

Allowed types:

| type       | for                                            |
|------------|------------------------------------------------|
| `feat`     | new behaviour (mechanic, asset feature, tool)   |
| `fix`      | behaviour that was wrong                        |
| `refactor` | structure change, behaviour preserved           |
| `perf`     | speed, without behaviour change                 |
| `test`     | tests only                                    |
| `docs`     | README/comments                                 |
| `build`    | Cargo, dependencies, cook pipeline packaging    |
| `ci`       | automation around the repo                      |
| `chore`    | repo housekeeping (git, scripts, layout)        |
| `revert`   | reverting a commit                             |

Tags come after the type, each in its own `[brackets]`:

    type[area][part]...: subject

- The FIRST tag is the area, from this vocabulary (crate and
  module names, plus level slugs):
  `cook`, `format` (ll_format: DES/ANIACJE/SPR readers),
  `lion`, `gadgets`, `terrain`, `water`, `creatures` (ll_game
  systems), `assets` (loading, drawing, layers, draw order),
  `harness` (the `--script`/`--spawn`/`--shot`/`--frames` tools),
  `game` (ll_game glue), `repo` (housekeeping, git, scripts),
  `docs`, and level slugs (`zaria-01`).
- Later tags are descriptive, lowercase slugs: subsystems
  (`chore[repo][git]`), object families (`feat[gadgets][palma]`).
  Two tags is the normal depth.
- **A change specific to ONE level's authored data or affecting only
  that level carries the level slug as the last tag:**
  `feat[gadgets][zaria-01]: one-sway-per-brush needs strict boxes`,
  or the bare `fix[zaria-01]: re-seat the pond fish on the authored
  water line` when no engine area applies. A mechanism that just
  reads whatever the data says is engine-wide and gets no level
  tag.
- History queries per tag (brackets are regex chars, escape them):
  `git log --oneline --grep='\[zaria-01\]'`.

When a new AREA or LEVEL appears, add it here AND to the first-tag
vocabulary in `.githooks/commit-msg`.

Bodies: say what was verified. For behaviour changes include the
reproduction — the `--script`/`--spawn` recipe used and the expected
log line ("expect: palma triggered, final y=475 grounded"). The
history doubles as the verification log.

Examples (this repo's own history):

    chore[repo]: baseline snapshot of the ZARIA.01 vertical slice
    feat[gadgets]: only the first palm in authored order holds the lion
    feat[harness]: --spawn X,Y scenario start point
    fix[assets]: mirror-aware physics boxes for palml palms

Enforcement: `.githooks/commit-msg` rejects malformed subjects.
After cloning this repo: `git config core.hooksPath .githooks`.
`--no-verify` exists — use it only deliberately.

## Version tags — annotated `v0.N`

Every tag marks a state that is **both**:

1. `cargo test` + `cargo clippy` green, and
2. verified live in the window (feel-checked by hand).

    git tag -a v0.2 -m "what this state does / was verified"

Created at the tip of the `v0.2` milestone branch, then `main`
fast-forwards to it (see Branches).

Bump `N` per verified increment. `v1.0` is reserved for the finished
ZARIA.01 slice. Inspect with `git log --oneline --decorate --tags`.

## History hygiene

Solo repo, no remote: rewriting local history (rebase, amend,
filter-branch) is fine until something is pushed. Commit as reviewed
steps — no WIP/fixup noise; intermediate tuning goes into the body of
one step.

## Branches — one per version milestone

Branches follow the version scheme, not features:

    main     integration line — always green, HEAD of the newest
             completed milestone
    v0.N     the branch ASSEMBLING milestone v0.N (e.g. `v0.2`
             while the next verified state is in the works)

Lifecycle:

- Cut the next milestone branch from the last tag:
  `git switch -c v0.3 v0.2`. Work toward the milestone lands there,
  commit format unchanged.
- When the milestone is complete and verified (tests green AND
  window feel-check), tag the branch tip `v0.N` (see Version tags),
  then `main` fast-forwards to that tag. The branch is kept as the
  milestone's line — history and tags line up branch ↔ tag.
- A half-finished milestone branch is NOT merged to main — main
  only ever points at verified states, same rule as tags.
- Throwaway sketches that will never merge (physics experiments and
  the like) may run detached or in `exp/…` scratch refs, and get
  deleted once decided; their lesson goes into a commit body or the
  README, not into a kept branch.

Branch names beyond milestone versions are convention, not
hook-enforced.
