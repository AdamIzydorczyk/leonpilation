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

Bump `N` per verified increment. `v1.0` is reserved for the finished
ZARIA.01 slice. Inspect with `git log --oneline --decorate --tags`.

## History hygiene

Solo repo, no remote: rewriting local history (rebase, amend,
filter-branch) is fine until something is pushed. Commit as reviewed
steps — no WIP/fixup noise; intermediate tuning goes into the body of
one step.

## Branch naming

`main` is the only permanent branch: always green, milestones get
tags. Work that fits in a reviewed step or two goes straight on
`main` — branches are for work that can't be judged yet:

| prefix  | for                                                       |
|---------|-----------------------------------------------------------|
| `feat/` | a mechanic/tool too big for one review step                |
| `fix/`  | a bug hunt across several steps                            |
| `exp/`  | experiments — may end in deletion, not merge               |

Then a kebab-case slug, naming the area or family like commit tags
do:

    feat/physics-water     fix/assets-palma-boxes    exp/palma-climbing

Lifecycle: branches are short-lived — rebase onto `main`, merge
fast-forward, delete. A finished `exp/` that was rejected is
deleted too; what it taught goes into the body of the commit that
supersedes it (or the README conventions section), not left as a
dangling branch. Branch names are convention, not hook-enforced.
