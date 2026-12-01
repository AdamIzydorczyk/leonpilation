# Provenance — where every asset came from in the original game

This is the map, and the only place this repository writes the original
game's paths. Every asset and record this project reads or carries is
listed here: its path in the original, what it is, its SHA-256, and
where it lives here. The rule this doc serves: **this project carries
the assets it needs, in its own shape, with provenance documented — and
never depends on, or names, a sibling working copy.**

**The game.** *Lew Leon*, Longsoft, 1997, Poland — a 2D platformer for
DOS. Every byte described under “carried here” is an **unmodified
original**: no re-encoding, no repair, no tool touched it. The hashes
are the proof, and they are re-computable: compare `sha256sum` over
`data/` against this page at any time.

## The two original trees

The 1997 release shipped one tree with two halves. This doc names their
paths as `CD/…` and `CD/LEO_HDD/…`, where `CD` is the root of the retail
CD's content:

- `CD/LEO/` — the CD install: the game (`LEO.EXE`), the big resource
  containers `ETAPY`, `ANIMACJE`, `SOUND`, the 431 MB `LEVELDES`
  container, and the fifteen chapter/boot `.IS` films.
- `CD/LEO_HDD/` — the hard-disk install the setup copies to a machine:
  much smaller twins named `ETAPY` and `ANIMACJE` holding the level's
  **text layer** — the `.DES`, `.PLT`, `.PAL`, `.MOV` records the CD's
  containers do not carry.

An input the cook needs from outside this repository is named by
`$LL_CD`, never by a path into anyone's checkout.

## Carried here — the CD containers and boot films (`data/`)

Paths under `data/` are byte-for-byte the originals at the `CD/` paths
named beside them (verified by SHA-256 on 2026-12-01). `data/` is a
local working copy the cook reads and never writes; the decision recorded
in `docs/structure-plan.md` §Decisions (J6) takes these six blobs out of
this repository's git history, after which the hashes below are what
this repo carries for them, and the bytes live only in the local
gitignored copy.

| Original path | What it is | Size (bytes) | SHA-256 | Here |
|---|---|---|---|---|
| `CD/LEO/ETAPY` | per-level blocks: background `.PCX`/`.PCM` layers, `.SEQ` sprite art, the level art leaf tables | 20,100,773 | `b6d7fe658ca70dc081b5e8e934e412bd14127344432c7ba99e259c56b90df323` | `data/ETAPY` |
| `CD/LEO/ANIMACJE` | the animation containers: sprite `.SEQ` blobs in per-class leaf tables (`LEW.ZAR`, …) | 21,143,066 | `f7a9cb3edc9d9d617cbd57b3ae58867b927819c750b3d6d0200303f428f6b8a7` | `data/ANIMACJE` |
| `CD/LEO/SOUND` | the sound bank: 291 records — 269 RIFF/WAVE effects, 22 Amiga `.MOD` tracks | 7,454,188 | `42e3a779d8260e6b36a426541fada76ac8c13d4c8ee9c6cfa7768327baab8df5` | `data/SOUND` |
| `CD/LEO/INTRO_P.IS` | the intro film (boot chain) | 36,502,850 | `94380145a3563e7183fa284bb052191a39126c4be3f6f3c60ec38c26817dc19a` | `data/INTRO_P.IS` |
| `CD/LEO/LOGO.IS` | the Longsoft logo film (boot chain, stereo) | 1,437,387 | `674477439f3cb359df6e344936cd0c63eddb381d986b38b0c053a49f9a8184cf` | `data/LOGO.IS` |
| `CD/LEO/PRAWA.IS` | the rights-notice film (boot chain, no audio at all) | 1,299,947 | `bd33dbf12329904ed3b27a9108b9a610c67dd073dd11d517487e7e43bfbe32e2` | `data/PRAWA.IS` |

## Riding a bundle verbatim — the chapter films

`docs/asset-pipeline.md`'s “verbatim or baked” law says what the game
*plays* rides a cooked bundle byte-for-byte. Which original each of
those bytes is, is recorded here, not there:

| Original path | What it is | Size (bytes) | SHA-256 | Here |
|---|---|---|---|---|
| `CD/LEO/ZARIA1.IS` | ZARIA chapter 1's own film (the level-end cutscene) | 6,774,146 | `7b6d3396916d0fc3c58608149627d558a1003cfa86a8478e9ac993f22971307c` | `assets_cooked/zaria-01/films/zaria1.is` — byte-identical (verified 2026-12-01) |
| `CD/LEO/KONIEC.IS` | the game's end film | 18,789,872 | `4a1a0514637f748f4aca2dac02e97245637e53ff4b6dfce939eff544ca15d4ce` | `assets_cooked/zaria-01/films/koniec.is` — byte-identical (verified 2026-12-01) |

A cooked level carries its own chapter's film, so the film needs no
second copy in this repository. The films' bytes also stand in `data/`
until J6's history removal; after it, the bundle copy above is where
this repository carries them.

## What the cook reads, and from where

The three tables above ARE the input inventory; this is only the map from
the cook's flags to them, because the order is a decision:

| `ll-cook` asks for | Answered by | Where that is |
|---|---|---|
| the CD's `ETAPY`, `ANIMACJE`, the boot films | `--data` | `data/` — carried |
| the level's descriptor, the level's `.PLT`/`.PAL`/`.MOV`/`.DES` text layer | `--originals` (default `data/original`) | carried (J2a), read FIRST |
| the same text layer as it ships, `LEVELDES`, the other chapters' films, `SOUND` | `--reference` | the disc copy, only when something above is not carried |

Reading the carried records first is what makes a bare clone able to
cook: measured 2026-12-01, `ll-cook cook --data data --out /tmp/x
--level ZARIA.01` with no `--reference` at all writes the same 122 art,
sound and manifest-record files as `assets_cooked/zaria-01`, every one
of them byte-identical; the manifest differs only in its `films:` list,
which is empty because the films are the one input this repository does
not carry as *input* (they ride bundles, and a cook with no disc says
so: `carries no film ZARIA1.IS`).

That identity is what "the cook's output is reproducible from `data/`"
means in this project: the same bytes in, the same bytes out. `accept.sh
check` re-cooks the shipped levels and diffs the whole tree, so a drift
in any input above fails the harness — and every input is a file whose
hash is in the tables above, so a file that drifts from the original is
findable by `sha256sum` against this page.

## The text layer — LEVELDES and the HD twins

`CD/LEO/LEVELDES` is a 431 MB container holding almost nothing: its
top-level table reports `actual=17` records — 13 level descriptors
(0x1b2–0x1f2 bytes each) and 4 nested index blocks (`ENG`, `GER`, `POL`,
`POL.ORG`) — 12,064 bytes of content in 431 MB of gap
(`data@0x19b9b194`). Measured with `ll-cook dump` on 2026-12-01.

| Original path | What it is | Size (bytes) | SHA-256 | Here |
|---|---|---|---|---|
| `CD/LEO/LEVELDES` | the level-wiring container: every level descriptor, one record each | 431,636,667 | `b575566a1517bfe8dad5a13b551916cd2f0868381efb271e4c17751ab7b0aebd` | not carried as a file — too much padding for 12 KB; its 17 records are carried, one file each (below) |
| `CD/LEO_HDD/ETAPY` | the level blocks' text layer: `sample.des`, `belka.des`, `.PLT`, `.PAL`, region and wall records, per level block | 252,414 | `be5d8b92b3ffd699bb3ad5fb3b8c5910c2f84baac9e5793a92d665b664dff8ee` | `data/original/hd/ETAPY` — byte-identical (verified 2026-12-01) |
| `CD/LEO_HDD/ANIMACJE` | the object/actor text layer: the `.MOV` state machines (`LEW.MOV`, …) per class leaf | 1,961,080 | `bc19506b2f69aaed46f5292b6dd06218953dd9f7f1bcfa99d8bde8cd0a058bfc` | `data/original/hd/ANIMACJE` — byte-identical (verified 2026-12-01) |

The 17 records were written by `ll-cook extract --container …/LEVELDES
--out data/original` on 2026-12-01: `data/original/des/<NAME>.DES` for
the descriptors (13 files, 5,902 bytes) and `data/original/records/`
for the four index blocks (6,162 bytes). Each byte is the container's
own — no re-encoding, CRLF and all — and `data/original/MANIFEST.ron`
(3,676 bytes) records the container's name, size, SHA-256, and each
record's key, file, length and what it reads as. Re-run that command
against a disc copy and the files come back byte-identical.

The 13 descriptors are the whole level set the shipped game wired:
`ena.03`, `ena2`, `junction`, `kadmar.07`, `kadmar2`, `kara.07`,
`lona.05`, `ran.01`, `sades.06`, `tunga.11`, `tunga2.12`, `zaria.01`,
`zaria.02` — read from each record's own `dir=` line. ZARIA.01's
descriptor is `des/ZARIA1.DES` (439 bytes), and its record name is the
chapter stem that names its title card and its film.

**What the four index blocks are.** `ENG`, `GER`, `POL` and `POL.ORG`
are not text: they are nested index blocks (llrs id 2) whose records
point, by absolute offset, at *other copies* of the same 13
descriptors — one set per language, which is where the 431 MB mostly
went. Measured 2026-12-01 against the carried top-level copies:

- `POL.ORG` — all 13 of its copies are byte-identical to the carried
  ones. The top-level table is the original Polish set.
- `POL` — 11 identical, 2 different (both ZARIA records), and it names
  two records the top-level table does not carry at all: `KADMAR1.CD`,
  `LONA.CD`.
- `ENG` and `GER` — 12 of 13 differ, and the difference is authored,
  not corrupt: the English ZARIA descriptor names `intro=zaria1a.pcx`
  and the German `intro=zaria1g.pcx` where the Polish one names
  `zaria1.pcx` (a localized title card per language), and the Polish
  `POL` set's ZARIA records name `lew=…,lewpl.mov` where the others
  name `lew.mov` (a localized lion script).

Only the top-level set — the `POL.ORG`-identical one — is carried here,
because that is the set `ll-cook` reads and the picture the goldens
pin. The localized copies are not carried; if a language switch ever
becomes a feature, their offsets and lengths are in the four blocks this
repo does carry.

## Not carried yet — the other chapters' films

`CD/LEO/` holds fifteen `.IS` films (141 MB). Five are accounted for
above (three boot films in `data/`, two chapter films in the bundle).
The other ten — 82,765,826 bytes — are needed only when their level
cooks, after which their bundle carries them verbatim, as ZARIA's does:

| Original | Size (bytes) | SHA-256 |
|---|---|---|
| `CD/LEO/AUTORZY.IS` | 2,494,957 | `b14c15773c1ab4180fad297733c774b3654433246f235c778f66a935c23c5942` |
| `CD/LEO/ENA1.IS` | 11,227,198 | `c01368b19ec03679f14a9c658572d8385e25df970bfc0eb9ce3aa5bfae56cd46` |
| `CD/LEO/ENA2.IS` | 4,150,567 | `de90ad434a1b65644d5efec2bc9f746e8362738ed0380c9a0de822b0b1c0f8b4` |
| `CD/LEO/KADMAR1.IS` | 5,479,847 | `54a22d0560e2e77ef76ad2c991dd35de08425e5a5885da7685b6ac6f5e4d9b6e` |
| `CD/LEO/KADMAR2.IS` | 8,273,637 | `30903788e568616c67efcc2205a85ef35a5fc6359e502a908900e992107eee24` |
| `CD/LEO/KARA.IS` | 14,357,514 | `9149ed03db31e73e35523801030167c511f994d70b3baf874b87021c997bdf0a` |
| `CD/LEO/LONA.IS` | 13,132,703 | `0fe2ea697d4d03544cca685a6f55fa6f71b08e580465574d8d0bde55be7a5f3c` |
| `CD/LEO/RAN.IS` | 7,081,422 | `fa011a1d7bb777a00de3d42292d678bd7180f46714866ef5698ba3064b3bbbad` |
| `CD/LEO/SADES.IS` | 9,825,144 | `4d129c2d6c633c233143e51783e20a1733b0e347b1f48bda2e465ef69f30329b` |
| `CD/LEO/ZARIA2.IS` | 6,742,837 | `0d7886343dad8e51cea38c4afbc26d6cb94232d4740194eb690347294af168d9` |

## The open question a human owns — redistribution

This repository carries verbatim binaries from a 1997 commercial
release, on the record that *Lew Leon* has been distributed on digital
storefronts (GOG describes it as available there) and is widely reported
abandonware — but no licence text granting the right to redistribute
these binaries in source control has been found, and none is invented
here. The project's owner should decide the redistribution status —
ideally by asking Longsoft's successors — before this repository is made
public with the vendored originals in it. If the answer is “not
carriable”, the shape is already decided by J2/J7: hashes stay, the
vendored originals and byte-slice fixtures carry the pins, and the full
originals stay outside, named by `$LL_CD`.
