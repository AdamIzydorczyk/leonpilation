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

## Version tags — annotated `v0.N` on `main`

Version meanings are in docs/roadmap/index.md; a tag is created only when
the work it describes is **both**:

1. `cargo test` + `cargo clippy` green, and
2. verified live in the window (feel-checked by hand).

    git tag -a v0.2 -m "what this state does / was verified"

Created on `main` at the commit that completes the version's
scope (see Branches: versions are tags, not branches).

Bump `N` per verified increment; the meaning of each version is in
docs/roadmap/ (`v1.0` = full end-to-end game). Inspect with
`git log --oneline --decorate --tags`.

## History hygiene

Solo repo, one remote (`origin` is
`github.com/AdamIzydorczyk/leonpilation` — the former `open-leo`
was deleted and this named in its place, 2026-12-02, JOURNAL):
rewriting local history (rebase, amend,
filter-branch) is fine until something is pushed. Commit as reviewed
steps — no WIP/fixup noise; intermediate tuning goes into the body of
one step. A `filter-repo` rewrite renumbers every commit and drops the
`origin` remote: it owes a map in `docs/archive/` (the rule and the
check that reads them are in docs/testing-and-harness.md), and the push
after it is a force-push.

## Branches — work happens on `main`

    main             the only working line: every reviewed step lands here
    milestone/vN.M   a preservation line, not a working one: when the
                     next version's work starts, the state `main` had
                     reached for the version it is leaving is kept at a
                     branch named after it (`milestone/v0.1`). Cut once
                     at that moment, never worked on, never tagged; it
                     exists so the next milestone can start on `main`
                     with the previous state still reachable
    (tags)           versions are GOALS, not branches — a version
                     exists when its tag lands on main (docs/roadmap/
                     defines what each version means; Version tags
                     above says when)

No feature branches: a step that can't be judged yet stays
uncommitted, not parked on a side branch.
Maintenance branches appear only once a released line must receive
fixes while `main` moves ahead — named after the line they fix
(`v1.x`-maintenance). Deleted when the line is done.
Throwaway sketches run detached (or in a scratch ref) and die with
the decision; the lesson goes into a commit body, not a branch.
