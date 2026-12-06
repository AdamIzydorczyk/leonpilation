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
seven it keeps only as a gitignored local copy — is **unmodified**: no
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

A **gameplay recording** — a video of the 1996 build being played, made
outside this repository, which no cook reads and which can never become a
byte anchor — is named by `$LL_FILMS`, and by no path into anyone's
checkout (introduced 2026-12-07, for the reading of RAN.01's playthrough
films: docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01). It has no in-repo
default: it is not an input, it is evidence, and it is the user's
collection. What this repository keeps is what was measured from it —
timestamps, counts, and the date each was cross-checked — never the video.

## Every record the containers carry (measured 2026-12-03)

A container is not a file — the file is the **record inside it**. Asked to
document where every original comes from, the answer has to be at that
level, so the five containers were walked record by record: `ll-cook dump`
for the slot tables, and the same name-by-name walk the cook itself does
for what each record is asked by. 3,095 records, 47,692,773 bytes of
payload, every one of them in this table.

| Record kind | `ETAPY` (CD) | `ANIMACJE` (CD) | `SOUND` | `hd/ETAPY` | `hd/ANIMACJE` | records | payload bytes |
|---|---|---|---|---|---|---|---|
| `.SEQ` — a chain of packed frames (one art element, its own anchors) | 369 · 2,259,593 | 1,287 · 19,416,070 | — | — | — | 1,656 | 21,675,663 |
| `.PCM` — one indexed bitmap, painted-mask rows | 23 · 15,100,918 | 1 · 54,738 | — | — | — | 24 | 15,155,656 |
| `.WAV` — RIFF/PCM sample | — | — | 269 · 4,351,834 | — | — | 269 | 4,351,834 |
| `.MOD` — Amiga module (a tune) | — | — | 22 · 3,089,334 | — | — | 22 | 3,089,334 |
| `.PCX` — one whole indexed picture, palette in its tail | 62 · 2,662,186 | 3 · 126,654 | — | — | — | 65 | 2,788,840 |
| `.MOV` — an actor's state machine (text) | — | — | — | — | 777 · 441,351 | 777 | 441,351 |
| `.DES` — a level descriptor, an animation table, a placement list (text) | — | — | — | 103 · 124,284 | 11 · 837 | 114 | 125,121 |
| `.PLT` — a level's ground polylines (text) | — | — | — | 10 · 19,070 | — | 10 | 19,070 |
| `.PAL` — 256 colours, 768 bytes | — | — | — | 20 · 15,360 | 3 · 2,304 | 23 | 17,664 |
| `.MNU` — a screen of the game's own interface: background, words, buttons, keys | — | — | — | 60 · 12,133 | 6 · 1,669 | 66 | 13,802 |
| `.GRP` — a group of placed objects, offsets from a header (text) | — | — | — | — | 52 · 10,947 | 52 | 10,947 |
| `.LST` — a named list (samples, masks) (text) | — | — | — | 4 · 2,177 | — | 4 | 2,177 |
| `.BLK` — a level's blockades, walls and one-ways (text) | — | — | — | 10 · 1,245 | — | 10 | 1,245 |
| `.SUF` — a level's ceiling limits (text) | — | — | — | 3 · 69 | — | 3 | 69 |
| **total** | **454 · 20,022,697** | **1,291 · 19,597,462** | **291 · 7,441,168** | **210 · 174,338** | **849 · 457,108** | **3,095** | **47,692,773** |

Plus what is not inside a container: the fifteen `.IS` films in `CD/LEO/`
(§Riding a bundle verbatim, §The game's own screens) and the 13 level
descriptors and 4 index blocks of `LEVELDES` (§The text layer).

### What becomes of each kind here

| Kind | Read as | Where it ends up |
|---|---|---|
| `.SEQ`, `.PCM`, `.PCX` | geometry + palette, resolved at cook time | one PNG per element: `layers/`, `sheets/`, `hud/`, `title/`, the art of a level's own screens in `screens/`, the unasked art no record names in `unclaimed/`, the game's own screens in `screens/sheets/` |
| `.WAV` | verbatim | `sounds/` of every level that names it — all 269 are named by at least one level (measured 2026-12-03) |
| `.MOD` | verbatim | `music/` — 21 of the 22: thirteen level tunes by `muzyka=`, eight per-chapter lost-life tunes by `config/bake_laws.ron`, `MAPKA.MOD` and `LOOSER.MOD` by the screens bundle |
| `.DES`, `.MOV`, `.PLT`, `.BLK`, `.PAL`, `.LST`, `.GRP` | law and text | the level's layers, objects, state timelines, ground, walls, HUD, sound list and palette in its `manifest.ron` — never carried as bytes, always as the numbers they state |
| `.MNU` | `ll_format::mnu` at cook time | carried line for line: `manifest.screens` of the bundle whose block defines it — 13 in `screens/`, 53 in the level bundles (FORMAT_VERSION 37); `menu/laws.rs`'s constants are checked against them, and nothing reads the section at play time yet |
| `.SUF` | `ll_format::suf` at cook time (the `.BLK` stream grammar; the third number reads across, not down) | the records verbatim in `manifest.ceilings` of the six blocks that carry one — RAN.01 1, ENA.03 1, SADES.06 6, TUNGA2.12 4, KARA.07 3, KADMAR.07 1 (measured 2026-12-06, the RAN.01 census answers 4 and 5); the levels naming `none.des` name the record `0` and carry none. Not drawn and not collided with yet — what the game asks of a ceiling arrives with the sky that reads it |

One `.MOD` is named by nothing at all: `RAN1.MOD` — 4 channels, 2 song
rows, and the title field of the file is empty (`ll-cook
--example mod_titles data/SOUND` prints the titles the shipped author
wrote; 11 of the 22 tunes have no title, and the other 11 are named by a
law, not by a level). It is not cooked and nothing here guesses what it
framed. Four descriptor keys are read by nothing: `maski=`, `demolist=`,
`lew_rect=` and `intro=`. (`back_rect=` and `sufity=` stood on that list
until 2026-12-06, when the world-extent law and the ceiling records
began reading them.) The last
of those is worth naming because it looks load-bearing: `intro=` names the
title card, and the cook finds the card by the chapter stem instead —
which is the same file for the Polish set this repository carries, and a
differently-named one (`zaria1a.pcx`, `zaria1g.pcx`) in the English and
German descriptor sets (§The text layer).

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

The four boot films and the credits film belong to the GAME rather than to
a level, so no level bundle carries them: `ll-cook screens` cooks them
into the bundle the game's own screens have (§The game's own screens), and
they ride it byte-for-byte like every other film. The launch still reads
them through its hidden `--data`, default `data` — the engine has not been
switched to the bundle yet (docs/roadmap/v0.3-0.9.md keeps that step). A
machine with neither opens without its boot screens, which is a documented
state (`a_launch_without_boot_screens_opens_on_the_menu`), and `--data
<CD>/LEO` brings them back; with no credits film the map's `autorzy`
corner opens the credits as this repository's words instead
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

## The game's own screens, and what no level names (measured 2026-12-03)

Asked to "cook EVERY asset in game, used and non used, include menu", the
walk above was followed by a second one over what the cook did *not*
carry. Two answers, and they are different enough to be two features:

```sh
cargo run -q -p ll_cook -- screens --data data --originals data/original --reference "$LL_CD" --out assets_cooked
```

```text
cooked assets_cooked/screens (sheets=46 screens=13 tunes=2 films=4 authored=1)
```

### The screens bundle — media that belongs to no level

| Here | The original it is | Size (bytes) | What the original calls it |
|---|---|---|---|
| `assets_cooked/screens/sheets/` — 46 PNGs | `CD/LEO/ANIMACJE` block `MENU`: 39 records, 307,060 B (35 `.SEQ`, 3 `.PCX`, 1 `.PCM`) — the island backdrop, the corner words, the chapter arrows `LEVEL01…11`, the option plate and its words, the pointer | | the map, the options, the continue, the quit and the calibration screens |
| the same 7 of those sheets | `CD/LEO/ETAPY` block `CHEATS`: 7 `.PCX`, 310,342 B — `TOMEK`, `DOC`, `BALTI`, `ADACHO`, `CYBERIUS`, `SCORPIK`, `TEPE` | | the block's own name; the records are the people the game's credits name |
| `assets_cooked/screens/music/mapka.mod`, `…/looser.mod` | `CD/LEO/SOUND` → `MAPKA.MOD` (177,350 B), `LOOSER.MOD` (61,214 B) | | no level's `muzyka=` names either; the map and the loser screen do |
| `assets_cooked/screens/films/{logo,prawa,intro_p,autorzy}.is` | `CD/LEO/{LOGO,PRAWA,INTRO_P,AUTORZY}.IS`, byte-for-byte | | in the order a launch walks them, then the credits |
| `assets_cooked/screens/authored/wszystkie-poziomy.png` | nothing: this repository drew it | | listed by the manifest with its SHA-256, never rewritten by the cook |

The palettes of that block were measured rather than assumed, because the
engine has always drawn the map with `BACK.PCX`'s own palette tail and the
HD twin carries that palette as a record of its own: `hd/ANIMACJE/MENU`
holds 9 records — `BACK.PAL`, `OPTIONS.PAL`, `CONTINUE.PAL` and six `.MNU`
— and **`BACK.PAL` is byte-identical to `BACK.PCX`'s 768-byte tail**, as
`OPTIONS.PAL` is to `OPTIONS.PCX` and `CONTINUE.PAL` to `CONTINUE.PCX`.
The same check over the seven portraits: each `CHEATS/<NAME>.PAL` is
byte-identical to that portrait's own tail. So the cook's rule — a whole
picture carries its own colours, a cut-out piece is drawn with its block's
— is the original's palette, verified on 2026-12-03.

### The `.MNU` records — the original's own screen definitions

Those six records, and the 60 in the level blocks, are not pictures: they
are screens. `hd/ANIMACJE/MENU/GLOWNE.MNU` is the map —
`background=back.pcx`, `mask=mask.pcm`, `palette=back.pal`,
`cursor=mouse.seq`, `default=100,60`, then one `arrow=0,0,LEVEL0n.SEQ,n`
per chapter. `OPCJE.MNU` is the options form, with its plate
(`static=0,0,opcjebk.seq`), its two slider tracks
(`_music_vol=199,81,scroll.seq,70`), its buttons and its keys (`key=27,0`
is Esc). Each level block carries `PAUZA.MNU` (`anime=0,0,pauza.seq,2`),
`DOMENU.MNU` (a `powrot.seq` plate with `tak`/`nie` on `T`/`N`/Esc) and
its own `POMOC1…3.MNU` help pages, which name the `POMOC##` words, the
`ANIM0x` frames and the `NEXT`/`PREV` arrows; `hd/ETAPY/CHEATS` carries one
`CHEAT0n.MNU` per portrait (`background=doc.pcx palette=doc.pal key=0,0` —
a screen that shows one person and answers any key).

**A reader exists now** (2026-12-03): `ll_format::mnu` parses the form,
`crates/ll_cook/src/screens_def.rs` copies every record into the manifest
of the bundle whose block defines it — all 66, line for line, 53 into the
level bundles (which is why `--originals` stands in the command above:
the CD containers carry no `.MNU` at all, measured the same day) and 13
into `screens/` — and `menu/laws.rs`'s measured constants are checked
against the records that own them (`the_option_form_stands_where_its_record_puts_it`,
`the_map_stands_where_its_record_puts_it`); the check found every one of
them standing where its record puts it, and moved one corner fallback
place from an ink reading, (8,4), to the record's own (5,4). The section
is still read by nothing at play time: carrying and checking is what
closes the record half; drawing a screen straight from it would be a
different, larger feature, and is not claimed here. What the menu draws
stays driven by `menu/laws.rs` — now a copy of the records, tested
against them, not a parallel measurement. The picture half stands pinned
as before: every picture a level's own `.MNU` screens name is in that
level's bundle (`the_level_carries_every_picture_its_own_screens_name`).

### `unclaimed/` and `screens/` — a level's art its records never place

The level blocks hold **1,147 picture records that no descriptor, script or
placement list names by**: the interface art every chapter block repeats
inside itself — `PAUZA`, `TAK`, `NIE`, `POWROT`, `NEXT`, `PREV`, `MOUSE`,
the `POMOC00…44` help words, the `ANIM00…05` frames, the `BACK.PCX` island
(287 records, 2.29 MB) — plus 841 records of animal, projectile and pickup
art those particular levels never place (9.53 MB), plus KADMAR2's
`M11…M42.PCX` pictures (19 records, 354 KB).

Most of that is already in the bundle under a name the class asks by: a
level places `KAMIEN` and its art is `K1.SEQ`, so the bundle's `sheets/`
already holds `kamien_k1`. The pass takes what no such name stands for
— 390 sheets across the thirteen bundles — and bakes it the same way as
every other sheet, then sorts it by **who does name it**, because the
level's own `.MNU` screens do name most of it:

- `screens/<leaf>_<stem>.png`, listed in `manifest.screens_art` — the
  pictures a `.MNU` line of this block names (`file=`/`value=` for the
  plate, the ask's words, the pointer, the help pages): 321 of the 390.
  These are claimed by the level, by its screens; `ll_game::level_screens`
  draws the pause plate, the back-to-menu ask and the help board from them;
- `unclaimed/<leaf>_<stem>.png`, listed in `manifest.unclaimed` — the 69
  pictures NO record names at all (SADES.06's `POCISK_*`, TUNGA2.12's
  `GRABOBJ_*`, KADMAR2's `M##.PCX`). Nothing looks them up; carrying
  them is the point.

The split was drawn by the records, not measured by us — the cook reads
the `.MNU` lines before the pass and routes each picture by its own
words (asked 2026-12-03: "unclaimed now seems be misleading name for
dir"). Split from `sheets` on purpose either way: "a placement names
this", "a screen names this" and "nothing names this" are three
different facts, and the difference is what a later version reads.

The original keeps the interface art **inside every level** rather than in
one shared archive, so every bundle carries its own copy of `PAUZA` and the
rest. That is the shipped data's shape, and the bundles follow it.

## What the cook reads, and from where

The three tables above ARE the input inventory; this is only the map from
the cook's flags to them, because the order is a decision:

| `ll-cook` asks for | Answered by | Where that is |
|---|---|---|
| the CD's `ETAPY`, `ANIMACJE`, the boot films | `--data` | `data/` — carried |
| the level's descriptor, the level's `.PLT`/`.PAL`/`.MOV`/`.DES` text layer | `--originals` (default `data/original`) | carried (J2a), read FIRST |
| the same text layer as it ships, `LEVELDES`, the other chapters' films, `SOUND` | `--reference` | the disc copy, only when something above is not carried |
| the screens bundle's inputs: `ANIMACJE`/`MENU`, `ETAPY`/`CHEATS`, `SOUND`, the four films, and the 13 `.MNU` records of the `hd/` twins | `ll-cook screens --data … --originals … --reference …` | the same three roots, in the same order |

Reading the carried records first is what makes a bare clone able to
cook: re-measured 2026-12-03, `ll-cook cook --data data --out /tmp/x
--level ZARIA.01` with no `--reference` at all writes the same 145 art,
sound and manifest-record files as `assets_cooked/zaria-01` — every file
but the `films/` a disc carries — every one of them byte-identical; the
manifest differs only in its `films:` list, which is empty because the
films are the one input this repository does not carry as *input* (they
ride bundles, and a cook with no disc says so: `carries no film
ZARIA1.IS`). The screens cook asks the same three inputs and answers the
same way: its four films are the one part a bare clone cannot write.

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

216 KiB in all — 0.1% of the 175.16 MiB pack measured 2026-12-03
(the pack figures live in `docs/asset-pipeline.md` §Input trees
reference, under the "what is not here" heading, and say why the number
is what it is). The containers they came from are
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

## Repository-authored art (`assets_cooked/screens/authored/`)

One picture in this repository is not the original's: the OPCJE screen's
fifth-row label. The form spells four labels and the engine's row has no
record to ask, and the asked-for word for it — every chapter standing at
once — has artwork the human supplied (2026-12-02). The word they
supplied the same day again ("use this") is the one carried: all white
removed to a transparent background and the letters sized to the row's
own lettering. It is `assets_cooked/screens/authored/wszystkie-poziomy.png`
(151×21, SHA-256 `4da26b8d25189160f0f4d2eeaab1af7afea4fb285f98182b3708a073e732755f`),
listed by that bundle's manifest (`authored:`, with its hash) and read at
launch through `menu::AUTHORED_LABELS`; where it is not, that row speaks
with the sheet's words like every other missing picture. It moved into the
bundle on 2026-12-03 at the owner's ask ("authored images should be also
in assets_cooked not in art") — the game reaches every other picture
through a manifest, so the one picture this repository drew should not
need a path rule of its own. The size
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
it); the `art/` directory itself is gone now — the picture moved into the
bundle that shows it on 2026-12-03, as the paragraph above records — and
nothing here comes from the
disc.

## Where the bytes are carried — answered, and what is still open

**Answered 2026-12-03.** Asked where the cooked bundles should live —
kept in Git, moved to git-lfs, or shipped as a fetched asset package — the
owner chose **kept in Git**: no LFS, no package, no fetch step
("i think that is better way to keep assets in repository than in repo
catalog, mayby as some package?" was the question; "keep as-is" was the
answer). The consequences are recorded where they bind: the tree ceiling in
`scripts/size-budget.tsv` moved from 20 MiB to 40 MiB because
`screens/films/intro_p.is` is 36,502,850 bytes and is the first blob past
the old line, and the whole game's media — 13 level bundles and the
screens bundle — is in every clone. The size is measured and printed by
`scripts/size.sh check`, and the numbers are restated in
docs/JOURNAL.md rather than kept here, because this page is about where a
byte came from, not about how heavy it is.

**Still the owner's to answer: redistribution.** This repository carries
verbatim binaries from a 1996 commercial release, on the record that *Lew
Leon* has been distributed on digital storefronts (GOG describes it as
available there) and is widely reported abandonware — but no licence text
granting the right to redistribute these binaries in source control has
been found, and none is invented here. The project's owner should decide
the redistribution status — ideally by asking Longsoft's successors —
before this repository is made public with these binaries in it. If the
answer is “not carriable”, the shape to move to is already decided: the
hashes and this page stay, the bytes that cannot be carried leave —
`data/original/` and the films riding a bundle included, which is the
expensive part and worth knowing before the question is asked, not after —
the full originals stay outside, named by `$LL_CD`, and the pins that read
them move to byte-slice fixtures: verbatim slices with their file, offset
and length recorded, the same rule as everything here, a few KB instead of
a few MB.
