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
- **The solution's item glossary** (fajnegry, below — each corroborated
  by the records' own object kinds): rope (`JROPE`) and a stick
  (`kijek`) to grow/blocks springs; the ice axe (`czekan`) at its
  sign; the watering can (`konewka`) at its signs to grow palms and
  branches; reins (`lejce`) used on a seahorse; crampons (`raki`) at
  their sign teleport Leon across the snow; an air tank to refill in
  grottoes; an anchor (`kotwica`) to un-cork grottoes; the ship's
  wheel (`koło sterowe`) at a starfish's sign; the harpoon against a
  target drawn on planks; match + candle against the dark (the blowers
  that eat energy vs. those that snuff the candle); chalk to mark maze
  turns; the whip (`bicza`/`pejcza`, held with Ctrl) swung Indiana
  style; the axe to cut a sapling into a roller for the stone blocks;
  the match-bomb of KARA; the mirror and the two halves of an axe in
  TUNGA; the bellows ("pukawka-dmuchawka") that blows the panther
  down; the machete in the final duel. The "?" tiles are the records'
  `SURPRISE` objects: sometimes an extra life, sometimes — in ENA II —
  a momentary swap of the control keys, which is what the `XXTEPE`
  cheat does. The solution also states two engine keys plainly:
  **Alt crouches** ("wciskając Alt możesz się czołgać"), and a
  numbered item key ("the pole is armed with key 8").
- **Cheat codes** (GRYOnline, listed 2001; enter during play):
  `XXDOC` invulnerability, `XXSCORPIK` invulnerability, `XXLESTER`
  crashes, `XXTOMEK` +1 life, `XXZIBI` −1 life, `XXKATE4EVER`
  "Predator", `XXLEON` raises energy, `XXTEPE` reverses directions,
  `XXDLUGI` death, `XXCYBERIUS` all items, `XXJACK` flying (only in
  Kadmar), `IDDQD` crashes, `LEOTEAM` partial team presentation. The
  nicknames embedded in the codes (Długi, Scorpik, Zibi, Tomek) match
  the credits — strong evidence these are the developers' own debug
  codes, not trainer hacks [13].

### The scepter (`BERLO`) — named once, used nowhere (asked 2026-12-03)

One source names it — the only complete solution (below): in ZARIA II
"znajdziesz kokosy i berło" on a tree; and that is all the solution
says of it — it is found, never taken anywhere, never used. Every
other source was re-checked: no review, description or cheat list names
a *berło*/scepter or its use. The items the web otherwise names are
apples (thrown), the knife, the digging-stick, boots (eGildia) and the
watering can at a marked task (Power Play) [8][6][10][26].

What the records answer (this repository's own reading, since the web
is silent — authority per `docs/provenance.md`): the raw containers
carry eight `BERLO,dummy|none,berlo.mov|kberlo.mov,X,Y` placements
across the levels, and every cooked bundle that exists places exactly
one — zaria-02 (1920,190), ena-03 (5000,100), sades-06, kadmar-07
(81,90), kadmar2 (1016,1150), kara-07, tunga2-12. In zaria-02 the
BERLO line sits among the very things the solution describes there —
the three `ZTABL` watering-can signs carrying `id=1/2/3`, the louse
(`waz2`) and the `KORONA` (`zkorona.mov`) prop a branch below. The
script field is `dummy`/`none` — no AI script, a prop; its art is
`BERLO.SEQ`. The cooked law is: idle 31-frame cycle, a `A_TWIST`
answered on the lion's contact (the `K_GEN1` gate — pinned as contact
in `crates/ll_format/src/manifest.rs`), and an `A_DEAD` state. Nothing
in the data binds any further effect to it. ⚔ So both the only
solution and the records agree: it is a sceptre standing in the
scenery of half the game's chapters, which twists when Leo touches it,
consistent with the crown theme; no source, paper or record, gives it
a use. (Note already ruled here in 2026-12-02, docs/JOURNAL.md:
`BERLO` is **not** the menu cursor — the menu's own cursor is
`MOUSE.SEQ`.)

### The only complete solution on the web — and the way the game ends

Searched 2026-12-03: one complete written solution exists —
`solucje.fajnegry.krakow.pl/platformowe/leon.htm` (a `solucjegier.prv.pl`
page). Nothing else online walks the game: GRYOnline carries only the
cheat sheet, the Gambler 06/97 "Poradnik" is an un-OCR'd scan, and
press/retrospective pieces give routes only in passing [13][21][26].

Its chapter headings are exactly the record names this repository
carries — ZARIA I, ZARIA II, ENA I, ENA II, LONA, SADES, KADMAR,
KADMAR II, RAN, KARA, TUNGA, TUNGA II — twelve, in the records' own
numbering. ⚔ It therefore settles the naming conflict the World
structure and Conflicts sections both record:
the "Zaria, Lona, Ran, Tunga" database prose is a corruption, and the
eGildia titles (*Pierwsze Kroki* etc.) are the levels' display names,
not their chapters' [26].

The route, condensed as the solution tells it — per-chapter gates and
the crown pieces taken from each conspirator:

- **ZARIA I.** Rope-ladder, rope, stick; three springs stopped with
  stones so the wading pools hold; the ice axe at its sign; a vexed
  vulture carries Leon off-screen. (No boss here — transport.)
- **ZARIA II.** Watering can → three numbered signs grow three
  branches (1-2-3) to climb; on the next tree: coconuts and the
  berło; a crown prop and a louse a branch lower; at the bottom the
  first conspirator — beaten, he yields the first fragment of the
  crown.
- **ENA I.** Underwater: reins taken from the wreck's floor; shoot
  the target painted on the rock until a block pushes out; the reins
  used on a seahorse. (Transport to ENA II.)
- **ENA II.** Switches and lifts; fish-trampolines; barrels; rope
  platforms that break; the sunken ship's deck; ropes and swinging
  platforms; the invisible walkway off the lift — two steps only; the
  treasure chests and coins thrown by an unseen foe; the owl-
  conspirator flees in panic, dropping his piece of the crown. (A "?"
  here swaps the control keys for a while; some rope platforms tip.)
- **LONA.** Icicles down, penguins from igloos; across the ice to
  the crampons; at their sign they teleport Leon to the snow ramps —
  ski down past the flags; crampons again → the yeti, fought with
  snowballs, gives the next fragment.
- **SADES.** The air tank from the far island and its refilling
  grottoes; down, the anchor from a niche — a nudged boulder rolls
  and thins the enemies; the anchor un-corks the first air grotto at
  its sign; the short left tunnel hides a bonus and the ship's wheel,
  then past the seahorses to the giant mussel (passed, never killed;
  a thimble of air hides left of it); the cannon is avoided with a
  wide arc and a second tank waits under its rock; the spiking tunnel
  holds another corked grotto; then, met on the way down-right, the
  octopus-conspirator — beaten, the next element of the crown. Up
  right to the starfish holding a sign with a wheel: use the wheel;
  three periodically lifting stone columns close three roads — any
  road leads to the same place; out of the tunnel, a second
  wheel-marked grotto opens for later; mind the nets falling from the
  fishing cutter's wreck — inside its hull the planked hole carries a
  drawn target, the harpoon shatters the planks; through the hole,
  up, a few narrow corridors full of spiky residents — and the
  surface.
- **KADMAR.** Switches, the lift, the swing to the sphinx's paw; a
  timed switch opens the sphinx's-mouth tunnel; the whip up onto the
  platform by the left eye; the axe in the tree-tops; the axe on the
  sapling by the stone blocks makes a roller, the roller at the
  rightmost block performs its "strange metamorphosis"; the ninja-
  cats' ledges; the leopard-conspirator on the last ledge — another
  fragment; then "Camel Taxi" on the flying carpet to the column,
  hop the moving stairs, the leaf platforms, four pieces of an owl's
  shell taken from monkeys; give the whole shell to the owl at the
  lake and he carries Leon over. (End of chapter.)
- **KADMAR II.** The pyramid maze: one blower kind drains energy, the
  other snuffs the candle — and in the dark Leon dies of fear, so
  light the candle with the match; OK-paintings mark the right road
  and the chalk marks places visited; the sand machinery is crossed by
  running the one way the stairs allow; Alt crouches; the whip
  (Ctrl) on a ring over the chasm; under the statue's sword; the
  switch starts the old machinery; up along the pyramid's right edge
  to the statue-lift, stand on its hand, stairs fall from the other
  hand, mind the pendulum-hammer statue, down and around — done.
- **RAN.** Pure skill over the archipelago; the birds aim at the
  balloon's bowl, not at Leon — hide by a rock and when they near,
  shoot hard up; the vulture-boss fight is fleeing its bombs.
- **KARA.** Brooms between towers; take the bomb at the first tower;
  the rat; the dragon that becomes a frog — both must be beaten; the
  bomb clears the palisade and the ruined tower; the tower's inside
  ("that one with the column") with its stars; another bomb; the
  crown piece found; the slalom between spikes rising from floor and
  ceiling; into the well and turn left at once — land in the side
  corridor or the magic lift pays for the miss in energy; the rolling
  balls chased past wall alcoves into the kitchen — hop the pots only
  when their lids stay down; behind the closed door the magician-
  coyote, who strikes through walls; the bomb opens the door, "a
  moment of excitement", and the next element of the crown.
- **TUNGA (I + II), the last chapter — the item chain.** Neither
  sub-chapter can be taken at once; the game is walked "here and
  back". First visit to TUNGA II: take the egg above the entering
  branch, reach the nail below it by riding the two lower transport
  birds (their platform exists only mid-flight), and the mirror
  hidden on the rock reached by leaping from the descending lift —
  then back to TUNGA I: the pole found and (armed with key 8) used to
  cross where the water begins; through the village over the fires
  and rolling logs; up the tree-god's top onto the swinging stone,
  stone to stone, the log's far edge to the single log, the small
  platform, the breaking hanging stones to the last hanging branch
  (which holds), the swing to the static platform, the rope, the
  jump-only hanging bridge, two swings and the invisible platform —
  the tell: jump exactly when your platform starts to swing back —
  the rock bridge, the rope, down, and give the village chief the
  mirror from TUNGA II: in return, half of an axe. Now everything is
  simple: walk back left returning objects to the right animals — the
  signs say to whom — and the way out (marked with a red arrow)
  opens back onto TUNGA II. Second visit to TUNGA II: the axe's
  other half lies in the middle cave at the lower-left corner —
  transport birds again, then the troublesome mice; the bellows-
  blower waits in the lowest cave; back over the waterfall-less right
  side, up the birds and nests to the known lift, down the lift and
  the leap; the panther is easiest blown down; at its sign use the
  mallet-and-peg as one object — the fountain-lift rises; into the
  right cave set the whole axe at the marked place: you fall through
  a secret passage into the final duel.
- **FINAŁOWY POJEDYNEK — the finish.** A game of tag and hide-and-
  seek at once, won by catching the chief villain — the thief-
  chimpanzee (the story's monkey; eGildia saw him plainly as "boss-
  małpa"). He starts in the lower-right hut of the hanging
  construction. Trick: while standing inside a hut, use the machete
  and drop its roof — then the clever chimpanzee cannot hide there
  again. His next hide is the hut above-left (deal with the snake on
  the platform on the way), then the next hut up-right; then up onto
  the sinking platforms and leaping left — the penultimate hide:
  "potraktuj ją stanowczo" — and up-left, and that is the end of the
  game: "To już koniec zabawy!" [26].

What the solution does not describe is what the game itself shows
after the catch — no source transcribes the epilogue. The records
answer that part: the epilogue's own films and the credits material
stand in the disc's `PRAWA.IS` / `AUTORZY.IS` and the `screens`
bundle (`docs/provenance.md`, §"The two original trees"; the level-end
films law is `docs/gameplay-mechanics.md` §"The end of the level").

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
- **Walkthroughs.** Exactly one complete written solution exists on the
  net, verified by search 2026-12-03: `fajnegry.krakow.pl`'s solucja
  for Lew Leon (a `solucjegier.prv.pl` page) [26]. GRYOnline carries
  only the cheat sheet [13]; the **Gambler 06/1997 "Poradnik"** is
  indexed at archiwum.16bit.pl but only as a page scan, with no text
  layer to read (its own game-metryka there misnames the developer as
  "Black Legend", an error of that database) [21]. The fullest moving
  route is **Zax37's** let's-play series on YouTube (e.g. "Lew Leon
  (Leo the Lion) PL — Pierwsze Kroki"), which eGildia embeds as
  gameplay [8][22].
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
2. **World names — resolved 2026-12-03.** Web: "Zaria, Lona, Ran,
   Tunga" (a corrupted four-name fragment). The only complete solution
   heads its chapters exactly as the records do: ZARIA I/II, ENA I/II,
   LONA, SADES, KADMAR I/II, RAN, KARA, TUNGA I/II [26] — matching
   `data/original/des/` and every cooked bundle. The eGildia titles
   (*Pierwsze Kroki* …) are display names inside those chapters. The
   `XXJACK … w Kadmarze` cheat corroborates the same set [13].
3. **Crown fragments.** "każdemu kawałek" (Reset, count unstated) vs
   "8 fragmentów" (Pograne). The solution marks fragments taken from
   six named conspirators (ZARIA II's unnamed one, ENA II's owl,
   LONA's yeti, SADES's octopus, KADMAR's leopard, KARA's magician-
   coyote) and a final catch of the chimpanzee in the last duel —
   the count is still not stated. ⚔ The records (boss placements,
   crown spots) answer: `docs/gameplay-mechanics.md` §"Crowns and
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
26. solucje.fajnegry.krakow.pl/platformowe/leon.htm — the only
    complete solution found (retrieved and read in full
    2026-12-03); a solucjegier.prv.pl page, no author named; the
    per-chapter route quoted above is a faithful condensation, Polish
    item names kept where the record kinds match.

*Reading notes: MobyGames, Giant Bomb, polski-dubbing fandom and
dos.games refused direct fetch (bot walls); their text is used only via
archive.org mirrors or search-index quotes, and flagged as such above.
Every magazine quote above was read from the magazine's own OCR text
layer, not a snippet.*
