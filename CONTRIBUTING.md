# Working conventions

## Commit messages — Conventional Commits

    type(scope): subject

    Optional body: WHY this change, what was verified, wrapped ~76 cols.

Rules for the subject line:

- Imperative mood ("add", not "added"), lowercase start, no trailing dot.
- ≤ 72 characters.
- `!` before the colon marks a breaking change
  (`feat(lion)!:`), with a `BREAKING CHANGE:` body explaining it.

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

Scopes are the areas of the engine — use the crate/module names:

- `cook` (ll_cook: format, pipeline, manifest), `format` (ll_format:
  DES/ANIACJE/SPR readers)
- `lion`, `gadgets`, `terrain`, `water`, `creatures` (ll_game systems)
- `assets` (loading, drawing, layers, draw order),
  `harness` (the `--script`/`--spawn`/`--shot`/`--frames` test tools)
- `game` (ll_game glue that is none of the above),
- `repo`, `docs` (housekeeping, README/CONTRIBUTING).

Level slugs are plain scopes too — when a change is specific to ONE
level's authored data or affects only that level (its geometry
numbers, a level quirk, its fixtures), use the level slug as the
scope:

    fix(zaria-01): re-seat the pond fish on the authored water line

Choosing between them: the mechanism itself general (works for any
level's data) → area scope; only THIS level's data changes or only
this level behaves differently → level slug. `zaria-01` is the
authored level ZARIA.01 as cooked (assets_cooked/zaria-01) — slug
form, lowercase. Find them all later with
`git log --oneline --grep='zaria-01'`.

When a new area or level appears, add it here AND to
`.githooks/commit-msg`.

Bodies: say what was verified. For behaviour changes include the
reproduction — the `--script`/`--spawn` recipe used and the expected
log line ("expect: palma triggered, final y=475 grounded"). The
history doubles as the verification log.

Examples (this repo's own history):

    chore(repo): baseline snapshot of the ZARIA.01 vertical slice
    feat(gadgets): only the first palm in authored order holds the lion
    feat(harness): --spawn X,Y scenario start point
    fix(assets): mirror-aware physics boxes for palml palms

Enforcement: `.githooks/commit-msg` rejects malformed subjects.
After cloning this repo: `git config core.hooksPath .githooks`.
`--no-verify` exists — use it only deliberately.

## Version tags — annotated `v0.N`

Every tag marks a state that is **both**:

1. `cargo test` + `cargo clippy` green, and
2. verified live in the window (feel-checked by hand).

    git tag -a v0.2 -m "what this state does / was verified"

Bump `N` per verified increment. `v1.0` is reserved for the finished
ZARIA.01 slice. Inspect with `git log --oneline --decorate --tags`.

## History hygiene

Solo repo, no remote: rewriting local history (rebase, amend,
filter-branch) is fine until something is pushed. Commit as reviewed
steps — no WIP/fixup noise; intermediate tuning goes into the body of
one step.
