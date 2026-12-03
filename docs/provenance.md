# Provenance — where every asset came from in the original game

This is the map, and the only place this repository writes the original
game's paths. Every asset and record this project reads or carries is
listed here: its path in the original, what it is, its SHA-256, and
where it lives here. The rule this doc serves: **this project carries
the assets it needs, in its own shape, with provenance documented — and
never depends on, or names, a sibling working copy.**

**The game.** *Lew Leon*, Longsoft, 1996, Poland — a 2D platformer for
DOS. The year is the owner's correction, 2026-12-02; where older
records in this repository say 1997 they are kept as written and read
against this line. And the scope this recompile is built for is the
whole game — all twelve levels (docs/roadmap/) — not one of them.
DOS. Every original byte this repository reads — the ones it carries
under `data/original/`, the ones that ride a bundle verbatim, and the
six it keeps only as a gitignored local copy — is **unmodified**: no
re-encoding, no repair, no tool touched it. The hashes are the proof,
and they are re-computable: compare `sha256sum` over `data/` and
`assets_cooked/` against this page at any time.

## The two original trees

The 1996 release shipped one tree with two halves. This doc names their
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

## The CD containers and boot films (`data/`) — a local copy, not carried

Paths under `data/` are byte-for-byte the originals at the `CD/` paths
named beside them (verified by SHA-256 on 2026-12-01, and re-verified
after the history rewrite the same day; the credits film was filled in
on 2026-12-02 and verified the same day). These seven are **not in this
repository**: the rewrite on 2026-12-01 took them out of its history as
well as its tree. So `data/` is a gitignored local copy that the cook
reads and never writes, and the hashes below are all this project carries
of them. A clone has no `data/`; `--data <CD>/LEO` (or `$LL_CD/LEO`)
says where the bytes are when they are somewhere else, and a run that
cannot find them says so (`docs/testing-and-harness.md` §Input roots).
Filling `data/` in is a
`cp`, never an edit: nothing here is re-encoded, repaired or rewritten.

| Original path | What it is | Size (bytes) | SHA-256 | Here |
|---|---|---|---|---|
| `CD/LEO/ETAPY` | per-level blocks: background `.PCX`/`.PCM` layers, `.SEQ` sprite art, the level art leaf tables | 20,100,773 | `b6d7fe658ca70dc081b5e8e934e412bd14127344432c7ba99e259c56b90df323` | `data/ETAPY` — local copy, gitignored |
| `CD/LEO/ANIMACJE` | the animation containers: sprite `.SEQ` blobs in per-class leaf tables (`LEW.ZAR`, …) | 21,143,066 | `f7a9cb3edc9d9d617cbd57b3ae58867b927819c750b3d6d0200303f428f6b8a7` | `data/ANIMACJE` — local copy, gitignored |
| `CD/LEO/SOUND` | the sound bank: 291 records — 269 RIFF/WAVE effects, 22 Amiga `.MOD` tracks | 7,454,188 | `42e3a779d8260e6b36a426541fada76ac8c13d4c8ee9c6cfa7768327baab8df5` | `data/SOUND` — local copy, gitignored |
| `CD/LEO/INTRO_P.IS` | the intro film (boot chain) | 36,502,850 | `94380145a3563e7183fa284bb052191a39126c4be3f6f3c60ec38c26817dc19a` | `data/INTRO_P.IS` — local copy, gitignored |
| `CD/LEO/LOGO.IS` | the Longsoft logo film (boot chain, stereo) | 1,437,387 | `674477439f3cb359df6e344936cd0c63eddb381d986b38b0c053a49f9a8184cf` | `data/LOGO.IS` — local copy, gitignored |
| `CD/LEO/PRAWA.IS` | the rights-notice film (boot chain, no audio at all) | 1,299,947 | `bd33dbf12329904ed3b27a9108b9a610c67dd073dd11d517487e7e43bfbe32e2` | `data/PRAWA.IS` — local copy, gitignored |
| `CD/LEO/AUTORZY.IS` | the credits film — the authored scroll of names, asked for by the map's `autorzy` corner (2026-12-02) | 2,494,957 | `b14c15773c1ab4180fad297733c774b3654433246f235c778f66a935c23c5942` | `data/AUTORZY.IS` — local copy, gitignored |

The three boot films and the credits film are the one case where the
**game itself**, not the cook, reads these bytes: they belong to the GAME
rather than to a level, so no bundle carries them (`ll_game`'s hidden
`--data` points at them, default `data`). With no local copy a launch
opens without its boot screens — a documented state, pinned by
`a_launch_without_boot_screens_opens_on_the_menu` — and `--data <CD>/LEO`
brings them back; with no credits film the map's `autorzy` corner opens
the credits as this repository's words instead
(`a_corner_of_a_screen_opens_it_and_keeps_the_map`).

## Riding a bundle verbatim — the chapter films

`docs/asset-pipeline.md`'s “verbatim or baked” law says what the game
*plays* rides a cooked bundle byte-for-byte. Which original each of
those bytes is, is recorded here, not there:

| Original path | What it is | Size (bytes) | SHA-256 | Here |
|---|---|---|---|---|
| `CD/LEO/ZARIA1.IS` | ZARIA chapter 1's own film (the level-end cutscene) | 6,774,146 | `7b6d3396916d0fc3c58608149627d558a1003cfa86a8478e9ac993f22971307c` | `assets_cooked/zaria-01/films/zaria1.is` — byte-identical (verified 2026-12-01) |
| `CD/LEO/ZARIA2.IS` | ZARIA chapter 2's own film | 6,742,837 | `0d7886343dad8e51cea38c4afbc26d6cb94232d4740194eb690347294af168d9` | `assets_cooked/zaria-02/films/zaria2.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/ENA1.IS` | ENA chapter 1's own film | 11,227,198 | `c01368b19ec03679f14a9c658572d8385e25df970bfc0eb9ce3aa5bfae56cd46` | `assets_cooked/ena-03/films/ena1.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/ENA2.IS` | ENA chapter 2's own film | 4,150,567 | `de90ad434a1b65644d5efec2bc9f746e8362738ed0380c9a0de822b0b1c0f8b4` | `assets_cooked/ena2/films/ena2.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/LONA.IS` | LONA chapter's own film | 13,132,703 | `0fe2ea697d4d03544cca685a6f55fa6f71b08e580465574d8d0bde55be7a5f3c` | `assets_cooked/lona-05/films/lona.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/SADES.IS` | SADES chapter's own film | 9,825,144 | `4d129c2d6c633c233143e51783e20a1733b0e347b1f48bda2e465ef69f30329b` | `assets_cooked/sades-06/films/sades.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/KADMAR1.IS` | KADMAR chapter 1's own film | 5,479,847 | `54a22d0560e2e77ef76ad2c991dd35de08425e5a5885da7685b6ac6f5e4d9b6e` | `assets_cooked/kadmar-07/films/kadmar1.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/KADMAR2.IS` | KADMAR chapter 2's own film | 8,273,637 | `30903788e568616c67efcc2205a85ef35a5fc6359e502a908900e992107eee24` | `assets_cooked/kadmar2/films/kadmar2.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/KARA.IS` | KARA chapter's own film | 14,357,514 | `9149ed03db31e73e35523801030167c511f994d70b3baf874b87021c997bdf0a` | `assets_cooked/kara-07/films/kara.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/RAN.IS` | RAN chapter's own film | 7,081,422 | `fa011a1d7bb777a00de3d42292d678bd7180f46714866ef5698ba3064b3bbbad` | `assets_cooked/ran-01/films/ran.is` — byte-identical (verified 2026-12-03) |
| `CD/LEO/KONIEC.IS` | the game's end film | 18,789,872 | `4a1a0514637f748f4aca2dac02e97245637e53ff4b6dfce939eff544ca15d4ce` | every cooked bundle's `films/koniec.is` — byte-identical in all twelve (verified 2026-12-01, re-verified 2026-12-03) |

A cooked level carries its own chapter's film, so the film needs no
second copy in this repository. The same bytes stood in `data/` until the
history rewrite of 2026-12-01; after it, the bundle copy above is where
this repository carries them. Every row above was checked by hashing the
bundle's copy against the recorded SHA-256 on the date it names — the
ten chapter films and the twelve copies of the end film are 22 files, all
of them the disc's bytes unchanged.

### Two chapters have no film (measured 2026-12-03)

The CD's `LEO/` holds fifteen `.IS` films and the game has twelve levels.
Ten chapters have a film, counted row by row above; `KONIEC` ends the
game; the four boot films are in §The CD containers and boot films. The
two TUNGA chapters — `TUNGA.11` and `TUNGA2.12` — have none: there is no
`TUNGA1.IS` or `TUNGA2.IS` in the disc's `LEO/`, so no copy of the
original ever had one. Their bundles carry no
`films/` beyond the end film and the cook says so at `warn`
(`TUNGA.11 carries no film TUNGA1.IS: the game frames it with nothing`).
Nothing here fills that gap: it is the shipped game's hole, not a missing
input, and the game frames those two levels with nothing, as the original
does.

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

## Fixture slices — one record's bytes, kept for the format pins

A **fixture** is a byte slice of an original that a format test needs and
for which no whole file is carried here. Four exist, all under
`crates/ll_format/tests/fixtures/`, all written on 2026-12-01 by
`ll-cook extract --slice`, all the original's own bytes. Their offsets and
lengths are not typed by hand: the tool reads them out of the container's
slot table, which is what makes the slice checkable later.

| Here, under `crates/ll_format/tests/fixtures/` | The record it is | Offset | Length | The pin it carries |
|---|---|---|---|---|
| `animacje/lew-zar/walk.seq` | `ANIMACJE` → `ZARIA.01/LEW.ZAR/WALK.SEQ` | 0xf29fa | 16,916 | the lion's walk: 12 frames, every anchor on one foot line |
| `animacje/lew-zar/idle.seq` | `ANIMACJE` → `ZARIA.01/LEW.ZAR/IDLE.SEQ` | 0xea292 | 11,082 | the idle cycle: 9 frames, the plain `Dc80` dialect, a foot line that moves |
| `animacje/lew-zar/i.seq` | `ANIMACJE` → `ZARIA.01/LEW.ZAR/I.SEQ` | 0x153bac | 14,898 | the alternate row dialect (`D9b8`), selected from this record's own frame headers |
| `sound/zaria.mod` | `SOUND` → `ZARIA.MOD` | 0x2e7a2 | 177,836 | the level's song: 4 channels / 43 positions / 18 samples, and its render bit-for-bit |

216 KiB in all, against a 28.6 MiB pack. The containers they came from are
the two named above (§The CD containers and boot films), so their
SHA-256s are already on this page; the per-slice hashes are in
`crates/ll_format/tests/fixtures/FIXTURES.ron` — written by the same
command, never by hand, and holding for each slice its record path, its
offset and length, its own SHA-256 and a one-line reading of it.
`crates/ll_cook/tests/fixtures_are_slices.rs` reads that record and
re-derives every slice from the container whenever one is on disk — the
local copy under `data/`, else the tree named by `$LL_CD` — and fails if
a byte differs. A fixture is therefore re-creatable and checkable, exactly
like a bundle: the check is `ll-cook extract --slice
--container data/ANIMACJE --out crates/ll_format/tests/fixtures --slice
"ZARIA.01/LEW.ZAR/WALK.SEQ=animacje/lew-zar/walk.seq"`.

Whole records, not heads: the claims these pins make live in a record's
body — every frame header of a `.SEQ`, every pattern of the module — and a
head slice would prove a smaller claim than the one worth keeping. What
was deliberately **not** sliced, and why:

- the `.DES`, `.MOV`, `.PAL` and `.PLT` records: already carried whole, in
  the text layer above, so a slice would be a copy of a copy;
- the three boot films: their pins assert whole-file totals — presentations,
  decoded bands, audio bytes — which no slice can prove, and the codec's
  frame-by-frame path is already pinned from carried bytes by the two
  chapter films (§Riding a bundle verbatim);
- a container's index, or the head of one: an llrs slot's payload offset is
  **absolute in the container**, so a slice of an index answers
  `find`/`block` and fails at `payload` — the whole-container pins
  (ZARIA.01's layer table and its 2240×700 world, the sound archive's
  269 WAVs and 22 modules, the lion leaf's 27 records) stay
  inputs-of-the-disc, and say so.

If the question at the end of this page is answered "not carriable", these
four are the shape the pins that still ask for the disc move to.

## Repository-authored art (`art/`)

One picture in this repository is not the original's: the OPCJE screen's
fifth-row label. The form spells four labels and the engine's row has no
record to ask, and the asked-for word for it — every chapter standing at
once — has artwork the human supplied (2026-12-02). The word they
supplied the same day again ("use this") is the one carried: all white
removed to a transparent background and the letters sized to the row's
own lettering. It is `art/authored/wszystkie-poziomy.png` (151×21,
SHA-256 `4da26b8d25189160f0f4d2eeaab1af7afea4fb285f98182b3708a073e732755f`),
read at launch through `menu::AUTHORED_LABELS`; where it is not, that row
speaks with the sheet's words like every other missing picture. The size
is measured, not guessed: measured from `OPCJEBK.SEQ` the same day, the
form's own labels stand 18 rows tall with an 11-row x-height, and this
label is sized just past that (12 rows of x-height in a 21-row band),
still centred on its row like every other part of it — asked a day later
("wszystkie poziomy is wrongly adjusted, should be bit bigger",
2026-12-03), after the first size (18 rows, a 10-row x-height) read
smaller than the lines above it. The
label carries its trailing colon: measured from the form record the same
day, every label the form itself spells ends at one column edge with a
colon ("joystick:"), so the authored word follows that law — its two
dots are the picture's own letter i re-used, so the colon is spelled in
the artwork itself. The picture stands by that same edge
(`menu::OPTION_LABEL_EDGE`), not the sheet's centring spot. The first
supplied word (an all-caps 184×18 PNG) was removed from the repository's
history at the human's ask ("old file remove pernamently from git
history", 2026-12-02, `git filter-branch` over the range that carried
it); nothing else under `art/` exists, and nothing here comes from the
disc.

## The open question a human owns — redistribution

This repository carries verbatim binaries from a 1996 commercial
release, on the record that *Lew Leon* has been distributed on digital
storefronts (GOG describes it as available there) and is widely reported
abandonware — but no licence text granting the right to redistribute
these binaries in source control has been found, and none is invented
here. The project's owner should decide the redistribution status —
ideally by asking Longsoft's successors — before this repository is made
public with these binaries in it. If the answer is “not carriable”, the
shape to move to is already decided: the hashes and this page stay, the
bytes that cannot be carried leave — `data/original/` and the films
riding a bundle included, which is the expensive part and worth knowing
before the question is asked, not after — the full originals stay
outside, named by `$LL_CD`, and the pins that read them move to
byte-slice fixtures: verbatim slices with their file, offset and length
recorded, the same rule as everything here, a few KB instead of a few
MB.
