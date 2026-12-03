# Lew Leon (1996) — what the public internet says

**What this document is.** Research notes gathered from the open web on
2026-12-03: descriptions, mechanics, items, level structure, walkthroughs
and reception of *Lew Leon* (*Leo the Lion*), Longsoft Multimedia / CD
Projekt, 1996. It is **external notes, not engine law** — the laws live
in the topic docs, and the bytes live in `assets_cooked/`. Where the web
and this repository's records disagree, the records win; every such point
is marked **⚔** here and cross-referenced to `docs/provenance.md`.

## 1. Identity

- **Developer.** Leryx-Longsoft, renamed Longsoft Multimedia — the game
  was their first production, made in Wrocław over roughly two years
  (Wikipedia; eGildia; Variatkowo). The studio was founded in 1993 by a
  27-year-old Jarosław Modrzejewski (Pograne). The Gambler 12/96 review
  names the leads — Jarek „Długi" Modrzejewski, Piotr „Leon" Jurek,
  Jacek Palus — and singles out "Scorpik", a musician of the Amiga
  scene, and "Liska", the graphic artist. Secret Service 1/97 records the team grown to
  "ponad 30 osób". The in-game credits list, transcribed by
  RetroStories, names Adam Skorupa, Adam Śmiegielski, Adam Zalewski,
  Artur Skowroński, Igor Chilimończyk, Jacek Rzemykowski, Jarosław
  Modrzejewski, Maciej Biegański, Malwina Szewczyk, Paweł Leśniorowski,
  Ryszard Szymczak, Tomasz Kasprzak, Tomasz Puda, Tomasz Szrama,
  Zbigniew Staroń, Zbigniew Trawiński [1][2][3][4].
- **Publisher.** CD Projekt, Poland; the retail CD also carried fifteen
  chapter `.IS` films and a 431 MB `LEVELDES` container — as measured
  here, `docs/provenance.md` §"The two original trees". Western release:
  Flair Software as *Leo the Lion* (Gambler 12/96: "Leo the Lion (tak
  bowiem brzmi angielska nazwa gry…)"; Power Play lists Flair, ~80 DM)
  [5][6].
- **Date.** 28 November 1996 (MobyGames via Internet Archive text;
  Wikipedia; the December 1996 Secret Service already runs a contest
  "Wygraj grę Lew Leon!" p. 81). This agrees with the owner's
  correction recorded in `docs/provenance.md` §"The game" (1996, not
  1997) [1][5][7].
- **Music.** Adam Skorupa, later known for *The Witcher 1–2*
  (Wikipedia; eGildia; Variatkowo; PlanetaGracza) [1][8][9][10].
- **Platforms.** MS-DOS (native 320×240 per Gambler and Pograne;
  cut-scenes in higher resolution per Gambler). Ran fine under Windows
  95 (Reset 5/1997). Reset's ad-style box and GRYOnline list minimums:
  486DX33, 8 MB RAM, VGA, Sound Blaster + Gravis (Secret Service
  1/97); GRYOnline recommends Pentium 100 MHz, 8 MB RAM [5][6][11].
- **Packaging.** Retail big box shipped with a 1997 wall calendar, 99
  zł; a plainer edition sold for 20 zł. The box boasted three mutually
  dependent scroll planes and hand-painted backgrounds (Pograne). The
  box also contained a coloring book with the game's characters, and a
  manual leaflet that carries the controls, the enemy bestiary and the
  mechanics — there is no in-game tutorial (Reset 5/1997; Pograne) [3][10].
- **Abandoned plans.** Originally slated for Amiga and PC; the producer
  dropped Amiga as a platform past its prime, and the promotion ran at
  ECTS London on Flair's stand — reportedly the first Polish title ever
  shown there (Kosman, *Nie tylko Wiedźmin*, pp. 203–204, via
  Wikipedia) [1].

## 2. Story as told by the sources

Leon, king of the Lion Archipelago, is dozing in a hammock when a band
of conspirators steals his crown — the symbol of power — and breaks it;
each of the plotters keeps one piece, and Leon must reach them one by
one and take the fragments back (Reset 5/1997). eGildia adds the
conspirators act "z pomocą małpy" (with a monkey's help) and the final
boss is indeed that monkey ("boss-małpa"). Pograne counts the crown as
"rozdzielona na 8 fragmentów". GOG's store copy (2019): "join Leo the
Lion on his adventures full of unexpected situations, challenges, and
brawls. Travel the islands of Lion's Archipelago and help him find the
stolen crown." The opening is an animated film read by a narrator
(lektor); the cut scenes were made by an animator from the famous Łódź
film works (Gambler 12/96) [1][3][6][8][10].

## 3. World structure — and the record names

The web's claims disagree with each other; the records this repository
carries settle the naming. ⚔

- Press, 1996–97: "osiem bajecznie kolorowych etapów (dwanaście
  łącznie z podetapami), zgrupowanych w trzy epizody. Na końcu każdego
  etapu czeka jeden ze spiskowców" (Reset 5/1997); Gambler 12/96 — "jest
  ich 8, dwuczęściowych, plus walka z bossami na końcu każdego" (its
  copy was written from a pre-release build).
- Store/database prose: "a total of twelve levels split into three
  episodes (Zaria, Lona, Ran, Tunga) consisting of four stages each"
  (Internet Archive demo item, quoting MobyGames — the sentence is
  internally inconsistent: four names, "three episodes") [5][12].
  Wikipedia says 12 levels "podzielonych na 4 etapy" [1].
- eGildia's 2017 playthrough names the stages in play order —
  *Pierwsze Kroki*, *Żar Tropików* (jungle island); *Podwodna Wyprawa*,
  *Pirackie Skarby* (diver suit, water world, pirate treasure);
  *Kraina Pingwinów* (snow); *Sięgając Dna* (back by sea);
  *Starożytne Tajemnice*, *Egipskie Ciemności* (pyramid land);
  *Dwa Tygodnie w Balonie*; *Magiczny Zamek*; *Ostatnie Starcie*
  (an island mirroring the first but re-designed toward mini-puzzles).
  The author also names a world as he plays it — "Absurdy zaczęły się
  w Lonie" — so **Lona** is an internal world name to the game itself [8].
- ⚔ **What the records answer.** The descriptors tracked under
  `data/original/des/` are `ZARIA1, ZARIA2, ENA1, ENA2, LONA, SADES,
  KADMAR1, KADMAR2, KARA, RAN, TUNGA1, TUNGA2` plus `JUNCTION` (the
  map); the twelve level records number `.01–.12` — see
  `docs/provenance.md`. So the internal chapter set is wider than the
  four names the web lists; Zbigniew "Zibi" / Tomasz "Tomek" appear in
  the cheat codes below, and "XXJACK – latanie (tylko w Kadmarze)"
  (GRYOnline) independently corroborates **KADMAR** as an internal name
  [13].

Settings named across the sources: jungle, swamps, the Pole, a magic
castle's dungeons, pyramids, an abandoned/wrecked pirate ship, a
volcanic eruption (GRYOnline blurb; IA/MobyGames prose; Power Play:
jungle, North Pole, pyramids, underwater; Reset adds an underwater
chase with sharks and mechanical sawfish — "tak, tak, cywilizacja robi
swoje" — a pirate ship, and more left unspoiled) [6][11][12].

## 4. Mechanics as described externally

Assembled from the 1996–97 press (which saw shipped copies), the
official-style descriptions, and retrospective playthroughs:

- **Core verbs.** Walking, jumping, climbing, fighting (IA/MobyGames
  prose). Combat: throw apples at enemies or strike them with a knife
  (Power Play; eGildia's "ataku nożem" and "podważaniu głazu kijem"
  confirm the knife and a digging-stick/pry tool as held items). ⚔
  This repository's measured combat law — one press, one blow — is in
  `docs/gameplay-mechanics.md` §"Combat".
- **Items and marked places.** The official description: "the player can
  collect and use objects in places marked with a special icon"
  (IA/MobyGames). Power Play details it: quest spots are marked with a
  **sign showing the matching object**; its example — find a
  **watering can**, water a marked spot, a plant grows that Leon jumps
  up to climb. eGildia describes boots that, used at an exact spot,
  "teleport" Leon onto a ski slope, and a skiing run with an otherwise
  unexplained death trigger. Gambler: using items is central — the game
  is "na wpół przygodowa", demanding "ostrego kombinowania i używania
  przedmiotów".
- **Difficulty and hints.** Difficulty is set before the game (Power
  Play). In the easier mode "specjalne strzałeczki" — hint arrows —
  suggest the next action; in the harder one the player must work it out
  (Gambler 12/96).
- **Map and order.** After the title, an overview map of Leo's realm;
  levels must be played in order, not freely picked (Power Play).
  ⚔ The map descriptor exists in the records as `JUNCTION.DES`.
- **Energy, lives, continues.** Getting pinned between enemies costs
  energy (Reset). GRYOnline's cheat list manipulates exactly these two
  quantities (see below), and ⚔ `docs/gameplay-mechanics.md` §"Lives
  and death" measures the engine's own law (energy 100, one life off,
  restart at 100). Giant Bomb's wiki (page 403 to direct fetch; quoted
  from the search index) describes continues: on losing all lives with
  continues left, the player continues "from the beginning of the
  current level" [13][14].
- **Saving.** Only at episode boundaries — every four stages (Secret
  Service 1/97; Wikipedia); Reset confirms you may restart at the start
  of the next episode after finishing one, and both press pieces name
  the missing per-level save as the game's cruelest flaw [1][7][11].
- **Stage-specific physics.** Underwater sections run on an air supply
  that must be topped up before the bottles empty; the balloon stage is
  the one "pure skill" stage; every stage's philosophy changes with its
  element (Gambler). ⚔ The repository measures the water cost and the
  balloon (+32, never past 100) in `docs/gameplay-mechanics.md`.
- **Enemies and bosses.** Over 80 opponents, each with unique
  animations (Pograne). Every stage ends with a conspirator boss who
  holds a crown piece (Reset; eGildia — early bosses vary their
  attacks, later ones degenerate into beating "with whatever is in the
  inventory"). Each level ends with its own colorful animated film
  (IA/MobyGames prose) — ⚔ these are the `.IS` films inventoried in
  `docs/provenance.md`.
- **Hidden bonuses.** Bonus items and hidden objects "without which the
  further journey is in question" (Reset) — collectibles gate progress,
  not just score.
- **Cheat codes** (GRYOnline, listed 2001; enter during play):
  `XXDOC` invulnerability, `XXSCORPIK` invulnerability, `XXLESTER`
  crashes, `XXTOMEK` +1 life, `XXZIBI` −1 life, `XXKATE4EVER`
  "Predator", `XXLEON` raises energy, `XXTEPE` reverses directions,
  `XXDLUGI` death, `XXCYBERIUS` all items, `XXJACK` flying (only in
  Kadmar), `IDDQD` crashes, `LEOTEAM` partial team presentation. The
  nicknames embedded in the codes (Długi, Scorpik, Zibi, Tomek) match
  the credits — strong evidence these are the developers' own debug
  codes, not trainer hacks [13].

### The scepter (`BERLO`) — no source explains it (asked 2026-12-03)

The internet has nothing on the scepter. Every source above was
re-checked: not one review, description, cheat list or retrospective
names a *berło*/scepter or its use. The items the web does name are
apples (thrown), the knife, the digging-stick, boots (eGildia) and the
watering can at a marked task (Power Play); none is the scepter. The
game's own manual leaflet — the one piece of paper that listed the
items and controls (no in-game tutorial: Pograne) — is not scanned
anywhere online that we can find; the Gambler 06/97 "Poradnik" scan is
the closest printed guide and its text layer does not exist [8][6][10].

What the records answer (this repository's own reading, since the web
is silent — authority per `docs/provenance.md`): the raw containers
carry eight `BERLO,dummy|none,berlo.mov|kberlo.mov,X,Y` placements
across the levels (three of them visible in cooked manifests: ENA-03 at
(5000,100), KADMAR-07 at (81,90), KADMAR2 at (1016,1150)). The script
field is `dummy`/`none` — no AI script, a prop; its art is
`BERLO.SEQ`. The cooked law is: idle 31-frame cycle, a `A_TWIST`
answered on the lion's contact (the `K_GEN1` gate — pinned as contact
in `crates/ll_cook/src/manifest.rs`), and an `A_DEAD` state. Nothing
in the data binds any further effect to it. ⚔ So from the records it
is a sceptre — an emblem of kingship standing in the scenery, which
twists when Leo touches it, consistent with the crown theme; whether
the 1996 build gave touching it any consequence no text says. The
remaining honest witnesses are the moving ones: Zax37's let's-play
covers the chapters; watching the frames at those spots on ENA and
KADMAR would answer the question visually [22]. (Note already ruled
here in 2026-12-02, docs/JOURNAL.md: `BERLO` is **not** the menu
cursor — the menu's own cursor is `MOUSE.SEQ`.)

## 5. What modern players report seeing (1996 build, as shipped)

Useful for acceptance context — descriptions of the original build's
behavior, not engine law: poor collision detection and hitboxes
(Power Play: "Kollisionsabfrage … dürftig … hackelige Steuerung";
eGildia: height detection "całkowicie skopane" on extending platforms);
clipping glitches — in *Egipskie Ciemności* a crouch can skip most of
the level straight to the boss, and in *Magiczny Zamek* a fall lands
Leon at the boss's feet (eGildia); Leon's sprite is inconsistent across
levels (mane color, height, muzzle) (eGildia); stage craft degrades
level over level (eGildia; Variatkowo); the game "played like a
near-unfinished alpha sold as a finished product" (eGildia, echoed by
Variatkowo, which suggests a half-year delay would have made it a
Rayman-class title). Typical length 2–4 h (Variatkowo); an experienced
adult can finish in about 2 h (Pograne). Runs smoothly under DOSBox-X
(Variatkowo) and ships on GOG on an optimized DOS-box (Pograne).

## 6. Reception, sales, afterlife

| Outlet | Score | What it said |
|---|---|---|
| Gambler 12/96 (Aleksy Uchański, "Alex") | **88%** (grafika 88, dźwięk 92) | best Polish game on the market; original style, not a Disney copy; hint system praised [5] |
| Secret Service 1/97 (Marcin Górecki, Łukasz Bura) | **80%** | parallax and humor praised; "bardzo trudna" for its child audience; save every four stages "uciążliwy" [7] |
| Reset 1(5)/1997 (Marek Konderski) | **6/10** | well-built world and humor; no per-stage save, slow key response, energy-sapping pinning; suspects the child-targeted promotion was a mistake [11] |
| Power Play 8/1997 (Michael Hengst, "mh") | **38%** | tasks and items praised as cute; collision, controls, small levels, unfair monsters — too many "Frustmomente" [6] |
| MobyGames users | 3.3/5 (6 ratings) | [12] |
| Filmweb users (PL) | mixed | "sporo bugów, słaba detekcja obiektów i przegięty poziom trudności… Nadrabia klimatem polskich kreskówek" [15] |

Sales: ~10,000 legal copies in Poland; founder Modrzejewski estimated
the grey/pirate market at ~150,000 (Kosman p. 204 via Wikipedia) [1].
The Western release did not succeed (Polygamia, via Wikipedia) [1].
Budget reissues rode Polish newsstands through the late 90s (ad copy in
Secret Service 1/97; listings in Świat Gier Komputerowych ads) [7][16].

Afterlife: the Lion returned in **Zagadki Lwa Leona** (28 Nov 1998), a
puzzle game modeled on Sierra's *The Incredible Machine* (Wikipedia;
GRYOnline; the Polish dubbing encyclopedia) [1][17][18]. Longsoft went
on to *Golem* (2003) (GRYOnline company note) and a labor scandal
memorably named "Longsoftgate" (GRYOnline news, 3 Oct 2003) [19][20].
GOG re-released the game on 8 July 2019 for Windows/Linux/macOS [1][12].

## 7. Where the surviving records of the game live on the net

- **Full text reviews, OCR'd**: the four magazine pieces above were read
  end-to-end from archive.org's text layer — Gambler 12/1996
  (pp. 14–15), Secret Service 1/1997 (p. 28), Reset 1/1997 (p. 31),
  Power Play 8/1997 (p. 129) [5][6][7][11].
- **Gambler 06/1997 carries a "Poradnik" (a walkthrough)** for Lew
  Leon, indexed at archiwum.16bit.pl — but only as a page scan, with no
  text layer to read (its own game-metryka there misnames the developer
  as "Black Legend", an error of that database). The full text of that
  guide exists on paper only [21]. ⚔ No online walkthrough is complete:
  the fullest prose route is eGildia's, the fullest moving route is
  **Zax37's** let's-play series on YouTube (e.g. "Lew Leon (Leo the
  Lion) PL — Pierwsze Kroki"), which eGildia embeds as gameplay [8][22].
- **Dumps on Internet Archive**: the demo (`swizzle_demu_LEO`, 1996,
  Polish) and the English shareware-sized release
  (`msdos_Leo_the_Lion_1997`, 27 MB zip, with cover scan); DOS
   Gamer's page for the English dump warns "Bad version 1 (possibly
   best dump available)" [12][23][24].
- **Press-scan archive**: RetroStories hosts previews, reviews and ads
  as scans (Gambler, Reset, Secret Service, Świat Gier…, PC Gamer,
  CD Action…) and a demo download (`LEON.rar`) [2].
- **Aggregators**: GOG store page; LaunchBox Games Database; My
  Abandonware ("the music is definitely this game's highest point");
  Giant Bomb (403 to bots); Kotaku/IGN stubs [25].

## 8. Conflicts, stated plainly

1. **Level count and grouping.** 8 two-part stages (Gambler, pre-
   release) vs 12 levels in "three episodes (four names listed)"
   (MobyGames prose) vs 12 levels / 4 groups (Wikipedia) vs 12
   chapters (Pograne) vs 8 stages / 12 sub-stages / 3 episodes
   (Reset — the best self-consistent period account). ⚔ The shipped
   records this repository carries number twelve level entries
   `.01–.12` across eleven chapter descriptors + `JUNCTION` —
   `docs/provenance.md` is the authority.
2. **World names.** Web: "Zaria, Lona, Ran, Tunga". Records: ZARIA,
   ENA, LONA, SADES, KADMAR, KARA, RAN, TUNGA. The web list is
   incomplete; eGildia's "w Lonie" and the `XXJACK … w Kadmarze`
   cheat corroborate the records.
3. **Crown fragments.** "każdemu kawałek" (Reset, count unstated) vs
   "8 fragmentów" (Pograne) vs bosses-per-stage ≥ 8 (structure).
   Unresolvable from the web; the records (boss placements, crown
   spots) answer, cf. `docs/gameplay-mechanics.md` §"Crowns and
   checkpoints".
4. **Windows date.** GRYOnline dates a PC/Windows edition 21 Jan 1998;
   no other source carries it — treat as unverified [17].
5. **Developer misattributions** in fan databases (archiwum.16bit's
   "Black Legend") — wrong; every primary source says Leryx-Longsoft.

## 9. Sources

1. pl.wikipedia.org/wiki/Lew_Leon (retrieved 2026-12-03) — incl. Kosman,
   *Nie tylko Wiedźmin* (Open Beta 2015), pp. 203–204, and magazine
   citation records (Gambler 37/1996 pp. 14–15; Reset 1/1997 p. 31;
   Secret Service 1/1997 p. 28; Power Play 8/1997 p. 129).
2. retrostories.pl/gra/lew-leon/ — credits list, press scans, demo.
3. pograne.eu/kacik-retro-lew-leon-pc-sentymentalna-podroz-do-dziecinstwa/
   (Bartosz Góralski, 2023-07-05).
4. polygamia.pl "Opowieści z krypty: Ktoś z boku" (Bartłomiej Kluska,
   2009) — via Wikipedia's citations.
5. Gambler 12/1996, review (OCR text, archive.org
   `gambler_magazine-1996-12`, djvu.txt), pp. 14–15.
6. Power Play 8/1997, "Leo the Lion" review by Michael Hengst (OCR
   text, archive.org `powerplaymagazine-1997-08`), p. 129.
7. Secret Service 1/1997, review + December-1996 contest ad (OCR text,
   archive.org `secretservicemagazine-1997-01`), p. 28 / p. 81 (Dec).
8. egildia.pl/polski-crash-bandicoot-raczej-nie-recenzja-gry-lew-leon/
   (Mathiasso, 2017-04-23) — stage names, item flow, glitches.
9. variatkowo.pl/retro/pc/polacy-nie-gesi-lew-leon-1996/ (Kabson,
   2023-05-04, upd. 2026) — score 6.7, playtime, DOSBox-X note.
10. planetagracza.pl/lew-leon-retro-gra-pc/ (Agata Wierzbicka,
    2022-05-31).
11. Reset 1/1997, review (OCR text, archive.org `reset_1-1997-5`), p. 31.
12. archive.org items `swizzle_demu_LEO` and `msdos_Leo_the_Lion_1997`
    (classicpcgames / softwarelibrary_msdos_games); the demo item's
    description is copied from mobygames.com/game/dos/lew-leon.
13. gry-online.pl/poradniki/kody/lew-leon/zd715 — cheat list, 2001.
14. giantbomb.com/wiki/Games/Lew_Leon — 403 to fetch; mechanics quoted
    from the search-engine index of the page, marked as such.
15. filmweb.pl "Lew Leon (1997)" and forum threads — user opinions.
16. Świat Gier Komputerowych 71 (1998-11) ad ("Oryginalną grę na PC:
    Lew Leon - 40 zł"), kingpin.info scan.
17. gry-online.pl/gry/zagadki-lwa-leona… sequel entry (ed. note on
    Windows date: same GRYOnline database that misdates Lew Leon's
    Polish edition to 21.01.1998 — Wikipedia's 28.11.1996 stands).
18. polski-dubbing.fandom.com/wiki/Lew_Leon (403 to fetch; index
    snippets only).
19. gry-online.pl/gry/golem-2003/zc1119 — company note.
20. gry-online.pl/newsroom/longsoftgate… (2003-10-03).
21. archiwum.16bit.pl/magazyn/gambler/06/1997/gra/lew-leon/poradnik —
    scan only; metryka's developer field wrong.
22. youtube.com Zax37 channel — Lew Leon let's-play series (PL).
23. archive.org/details/swizzle_demu_LEO (demo, PL, 1996).
24. dosgamer.com "Lew Leon" dump page — via search index.
25. gog.com/en/game/leo_the_lion; gamesdb.launchbox-app.com/games/
    images/93509-lew-leon; myabandonware.com (Leo the Lion);
    kotaku.com/games/lew-leon; ign.com — store/database stubs.

*Reading notes: MobyGames, Giant Bomb, polski-dubbing fandom and
dos.games refused direct fetch (bot walls); their text is used only via
archive.org mirrors or search-index quotes, and flagged as such above.
Every magazine quote above was read from the magazine's own OCR text
layer, not a snippet.*
