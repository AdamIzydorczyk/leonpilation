# Roadmap — what each version means

Versions are goals, not branches: work happens on `main`; a version
exists when it is **tagged** on `main`, and a tag means its scope
below is complete AND green-tested AND window-verified
(CONTRIBUTING.md, Version tags).

## v0.1 — ZARIA.01 opening slice  ✅ tagged

The route that exists today: fling (opening catapult palm) →
ladder → rope → floor B → rock terraces → palms as authored crown
platforms (first palm holds the lion); water/fish tracks,
creatures, scripted test harness (`--script`/`--spawn`/`--shot`).

## v0.2 — ZARIA.01 complete  ⬅ next

Everything ZARIA.01's authored record contains, not just the
opening chain. Concrete gaps to close:

- the full room chain / rest of the map beyond the opening,
  all authored placements drawing and behaving (statics, PICT)
- pickups as authored objects (`KAMIEN` stones, `KPALMA`
  coconuts) and the lion's interact states (`A_PALMA`,
  `A_KAMIEN`, `A_PATYK`) — action-button family
- creatures as hazards: contact damage (`damage`/`energy` props
  are cooked but unused), lion health/lives, death → respawn
- the level's exit/goal and what finishing it does for now
- camera bounds per authored region, layer completeness audit

Accept: a scripted walk-through of the whole ZARIA.01 to its exit,
window-verified end to end.

## v0.3 — frame around the game

Title/menu (`LEO` screen), intro & rights screens (`LOGO.IS`,
`INTRO_P.IS`, `PRAWA.IS` — cook needs an `.IS` reader), level
select gated to implemented levels, high-score/lives framing as
authored, sound: decode the `SOUND` archive → SFX through the
cook. Accept: from process start, through intro/menu, into a
level, with sound.

## v0.4 … v1.0 — the remaining levels, one per version

The seven other authored records in `ETAPY`, in stage-number order
(each brings its own `.mov`/`.PLT`/`.BLK` resources):

| tag   | level record                          |
|-------|---------------------------------------|
| v0.4  | ZARIA.02 (shares ZARIA art with 0.1)  |
| v0.5  | RAN.01                                |
| v0.6  | ENA.03                                |
| v0.7  | LONA.05                               |
| v0.8  | SADES.06                              |
| v0.9  | KADMAR.07                             |
| v1.0  | MKARA.07 + the whole-game finale      |

Accept per level: cook clean (no unknown-record fallbacks), a
`--script` route through it, window-verified feel.

## v1.0 — the whole game

MKARA.07 is the last level, so v1.0 also closes the game: all
levels sequenced start → finish with the v0.3 frame, end/credits
as authored, full playthrough window-verified.

## v1.x — improvements (post-faithful)

Only after the faithful reconstruction is complete: gamepad
support, key rebinding UI, options (volume/zoom), performance
work, QoL that the original never had. These must not change
authored behaviour — they get their own minor versions.
