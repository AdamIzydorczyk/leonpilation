# Roadmap — what each version means

Versions are goals, not branches: work happens on `main`; a version
exists when it is **tagged** on `main`, and a tag means its scope —
in that version's file below — is complete AND green-tested AND
window-verified (CONTRIBUTING.md, Version tags). When the next
version's work starts, the state `main` reached for the version it
leaves is kept on a preservation branch named after it
(`milestone/vN.M`, CONTRIBUTING.md, Branches) — a preservation line
carries no tag: an untagged version stays unverified, wherever its
state is kept.

Each version's scope, and the dated record of how the work got its
shape, is one file per version. The `(live: …)` markers stay inside
those files, naming what the engine already answers; a change that
would contradict one is held to the same rule as a docs law
(AGENTS.md).

| Version | Its scope |
|---|---|
| v0.0 — ZARIA.01 opening slice | ✅ tagged (historical baseline) — stated below, it is six lines of history |
| v0.1 — ZARIA.01 complete | [v0.1.md](v0.1.md) — state kept on `milestone/v0.1` (untagged: its accept walk was not carried to the end) |
| v0.2 — frame around the game | [v0.2.md](v0.2.md) — ✅ tagged (`v0.2`, 2026-12-03: the user declared it complete — its scope window-verified by playing; green-tested the same day) — the state is kept on `milestone/v0.2` as well |
| v0.3 … v0.9 — the remaining 11 levels, grouped by world | [v0.3-0.9.md](v0.3-0.9.md) — ✅ tagged (`v0.3`, 2026-12-12: the user declared it complete — "i agree, its done" — window-verified by playing; green-tested the same day, the goldens and accept routes re-run byte-identical on the AMD iGPU — the two RAN.01 whole-world rest shots excepted by that card's texture ceiling, named at docs/JOURNAL.md). v0.4 (ENA.03 + ENA2) is the next version's work; its census is written, the ENA.03 work order opened with its owner's stage text and a seated reading of an original recording (2026-12-12), and ENA.03 stands accepted on 2026-12-12 — its laws shipped one per commit through v0.4 steps (B)–(E), its accept recipe (seven routes, two shots — the seventh is (E)'s reading of the corridor) green against a clean cook, its catalog entry third by the owner's flow order of 2026-12-17 (the map opens it on ZARIA.02's win; RAN.01 stands after it); the version is not met until its window-feel is answered and ENA2's own census runs (⬅ next) |
| v1.0 — full end to end | [v1.0.md](v1.0.md) |
| v1.x — improvements (post-faithful) | [v1.x.md](v1.x.md) |

Work the repository owes but no version asked for yet does not get a
file of its own: it is written into the version file where it becomes
cheap, under that file's "Owed work, carried in" heading, dated. On
2026-12-02 that carried four items to [v0.3-0.9.md](v0.3-0.9.md) and
one to [v0.2.md](v0.2.md), from the structure work order that closed
that day. Why each was not run, and the trigger for taking it up, is
the dated entry in [docs/JOURNAL.md](../JOURNAL.md) — never restated
here.

## v0.0 — ZARIA.01 opening slice  ✅ tagged (historical baseline)

What exists today: the route fling (opening catapult palm) →
ladder → rope → floor B → rock terraces → palms as authored crown
platforms (first palm holds the lion); water/fish tracks,
creatures, scripted test harness (`--script`/`--spawn`/`--shot`).
