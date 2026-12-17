---
type: explanation
---

# Engine conventions — the construction kept from the originals

This page explains *why the engine is built the way it is*: the construction conventions taken
verbatim from the shipped level data and the original binary, because that construction **is** the
game — a rule rewritten here changes the picture, the timing, or the feel. These conventions are
load-bearing: they were kept from the originals on purpose, and the tests named below exist to
keep them from drifting. The game-law side of the same systems — what the player can do, the
combat and throw meaning — lives in [gameplay mechanics](gameplay-mechanics.md); the cook that
reads the originals is [the asset pipeline](asset-pipeline.md); the checks named here are recipes
in [testing and harness](testing-and-harness.md).

## Sprite anchors are subtracted, and two anchors are kept

Sprite anchors are subtracted when drawing; a negative `dst.w` mirrors a sprite across its frame
width with the anchor pinned exactly at the world position.

The cook keeps each frame's SOURCE anchor (`source_anchor`, verbatim) and adds a normalized one:
`anchor.y` is rewritten to the art's foot line — the source value is a constant body-mid origin
(~31) while the art is packed to the feet — and `anchor.x` keeps the source body origin. Physics
actors (the lion) use the foot anchor; STATIC level objects must use the source anchor, because
their authored positions subtract it and drawing them with the foot anchor would sink them ~31 px.
Live creatures are the deliberate exception: their body point is a bottom line of their own — see
[A creature is a creature exactly when the level authored one](#a-creature-is-a-creature-exactly-when-the-level-authored-one).

## A body is its ink, not its canvas

A `.SEQ` element declares a canvas and paints part of it: the two are not the same thing, and the
manifest said nothing about the difference until 2026-12-10. RAN.01 carries the same red bird two ways —
`gptak_ra_uj01` baked cell-by-cell around the creature, `gptak_ra_nowy01` baked as 25 full 200×151
element canvases with a 45×30 bird painted inside each — and the game stood its actors on the picture it
was told was there. The second member got a body four times the size of the bird (half-width from the
cell, top offset from its height) and the bird hung off that body: 66 px east of the thing it fights
with, 66 px west the moment the frame mirrored, and its feet 121 px below the line the record placed it
at (the user, 2026-12-10: "animation of red bird is broken ([gptak_ra_nowy01.png] probably that").

SO THE BAKE WRITES DOWN WHERE THE ART IS (`FrameInk`, `SpriteFrame.ink`, format 44): the mask the cook
already walks for the anchor answers the ink box of every frame that paints, and a frame that paints
nothing — `LINA.SEQ`, `FAKE.SEQ`, RAN.01's own plume and lightning first frames — answers `None` and
keeps its whole canvas. The game then stands an actor on the art: `present::art_anchor` hangs the ink's
foot-centre on the body, and `present::frame_body` sizes the body from the ink. A frame baked around
its creature answers its own cell, to the pixel, so nothing moves for the animals this engine has always
stood on their art — the change is ±1 px on a handful of `fight2`/`sep_hit` frames.

Two things this law deliberately does NOT do. It does not crop cells: the full source canvas stays in
the sheet, because the anchor and mirror maths is exact only while the frame's own width is the authored
one, and `source_anchor` is what the prop path subtracts. And it does not read the ink anywhere but the
bake: the mask exists at cook time and not at run time. Pinned by
`the_bake_carries_the_art_inside_a_frame_s_canvas` (the cook, on RAN.01's own sheets) and
`the_bird_the_record_carries_in_a_canvas_gets_its_bird_s_body` /
`the_painted_bird_stands_on_its_body_whichever_way_it_faces` (the body and the picture, both facings).

THE SAME BODY IS WHAT EVERY COPY OF AN ANIMAL CARRIES. The fight asks its meetings of `Creature::
body_box()` — the balloon's meet, the meet on foot, an animal's own blow, the push — and that box is
built from the rest frame's size with the fight's standing margins taken off it (`half_width =
(rest_w−16)/2`, `top_off = rest_h−4`, the grace `feat[game][fight]` gave every animal in 2026-11-28).
So the frame the load passes in decides the hitbox, and the load passed the wrong one for the stream
copies of a flock: the placement's own animal was built from `present::frame_body` (the ink) while the
copies its strip streams were built from `frame.width`/`frame.height` (the cell). At RAN.01 that is four
birds of every five met out of an empty rectangle: measured on the shipped records, the `nowy` member's
stream body was a 184×147 box for a 45×30 bird, and its meet with the balloon landed at `x=2046` with
the bird's picture still 78 px away (the box's edge, not the art's). Asking the same reading everywhere
lands the meet on the picture: the same scripted flight now shares 1×26 px between the balloon's box and a
28×26 bird before the blow is paid (the user, 2026-12-10, asking for "veryfication of sync birds attack
animation, and hiting, with including hitbox analysis"; pinned by
`level_build::tests::the_flock_the_level_streams_carries_the_bodies_its_art_paints`, red without it by
that sentence).

WHAT THE SAME ASK FOUND AND DID NOT CHANGE, because the records say it: the ATTACK ITSELF. A RAN.01 flock
bird opens its `A_ATAK` 150 px out — the `attack_dist=150` every member of `ptaki.des` writes — and its
blow window is its own `ATC_ON…ATC_OFF` rows, which for all five members is the WHOLE state (`atc:
(0,last)`), opened no earlier than the row its own art reaches on (`art_opens`, the cook's `contact`
measurement: row 1 for `uj01`/`nowy01`, row 5 for `uj011`/`drugi02`, row 0 for the orzel). Measured at
the same flight: 1.23 s of rows, the bite out from 0.09 s to 1.23 s, the touch 0.9 s later — the strike
pose is on screen when the meet lands, and the pay is the meet's (`answer_the_balloon_meet`), not a
second blow. Nothing is invented there; the level's own rows hold the pose through the approach.

## Row grammar: `.MOV` numbers, mirroring, and the row clock

`.MOV` frame numbers are 1-based, and a NEGATIVE sign on a row means the sprite is mirrored — not
a negative index. States are ordered as authored, and an object's document-first art state is its
rest pose: a worm's `A_RUN`, not the alphabetically-first `A_ATAK`.

All animal art is authored `-n` — its natural pose faces left — so creatures draw flipped facing
right and unflipped facing left: a playing creature must face its travel direction, and the flip
sign in the data is the art's, not the game's.

The row clock has two feeds, and mixing them was the pacing bug this law prevents:

- `BY_TIME` states carry per-entry durations that are real ms — but they are authored as
  multiples of the engine's 100-unit row clock (the reference's census), so creature combat plays
  at a `TIME_FEED_SCALE` of that: attacks read snappy, not 400 ms a frame.
- `BY_X` walk states are fed by DISTANCE — their per-frame numbers are px thresholds (4–7 px in
  this game), not ms — so legs stay synced to the stride and a standing creature holds its pose.
  Playing `BY_X` on a millisecond clock buzzes: a worm cycle in 36 ms is ≈ 14× the lion's tempo.
  **WATER LIFE HAS THE SECOND FEED** (2026-12-15, the owner's word that the sea's animals show
  no animation but a slide, docs/JOURNAL.md): a swimmer's rows also feed at
  `creatures::SWIMMER_ROW_PX_S`, a named property at 30 px/s, because a fish whose patrol is
  vertical or whose post it holds accumulates no x-distance at all and its art never walked a
  frame. The feed is additive — it can only speed a cycle the distance law would run — and it is
  refused for every walker and flyer, so the worm that buzzed on a millisecond clock keeps its
  pose until it moves. At 30 px/s these records' 4–6 px steps read as about one frame per
  quarter-second, which is the tempo the moving members already feed at near their own drift.
  Pinned at `creatures::tests::a_swimmer_at_its_post_walks_its_own_art_rows`.

The scale is an argument with one home, `rows::TIME_FEED_SCALE`; every call names its scale,
`chisel_pass`'s 3.0 included — face-value art clocks pass `1.0`, state-feed call sites pass
`TIME_FEED_SCALE`, and the pickaxe pull passes its documented 3.0 through the same API rather
than hiding a third divisor in a local formula. What a record says when it writes NO durations
stays on the creature side (`FALLBACK_STATE_SECONDS`): that is an animal law, not a row-maths
one.

Idle/ambient loops play at source tempo; only walk tempo is tuned — and a gait that is not a
walk rides its OWN tuned tempo, not the walk's (2026-12-13 put the lion's swim family on the
walk's clock, cited below; the owner's word at his window on 2026-12-16 moved the water's
MOVING gait — the stroke's two art cycles and the two steers — onto the water's own named
tempo, `lion::SWIM_GAIT_CYCLE_SECONDS`, property swim_gait_cycle_seconds, its number the
records' own rows at `TIME_FEED_SCALE`: twelve rows of 400 ms are 100 ms a frame and one pass
1.2 s, not 0.5 s. A stride and a stroke are one knob no more than a run and a swim are one
speed; §The water that IS the level carries the law, the split and the measurement). What
2026-12-13 refused still stands for what it was asked about — his stroke is twelve rows of
400 ms on the page and 4.8 s a half cycle is not a stroke, and the states of that family
whose length IS one row list (the way in, the stand, the spin, the blow taken) still ride the
walk's clock so their pictures end with their states. One rest loop is not tuned
either, because it shares a clock: the question-mark box's `A_IDLE` is a turn, and its 31 rows of
200 are row for row what the level's crown writes for its `A_TWIST` — so the box rides the
crown's clock (50 ms a row, one turn per 1.55 s; `object_animator`, `Tempo::Cycle`).

### Loop words: `GOTO` and `GOTO_REL`

A state's own jump word says which of its rows repeat. `GOTO n` names one of the state's rows
from 1; `GOTO_REL -n`/`GOTOREL -n` count back from the row that wrote them; and the cook keeps
the word with the row that wrote it (`ObjectAnim::loops`, manifest v24 — the words were already
read for the lion's states, and never once for an object's).

`[A_DEAD]` of `SEP.MOV` ends `-12,400,GOTO_REL -3`, and that is the whole of what the bird does
next: rows 11…14 of its own death — the four frames of it under an open parachute — again, never
the standing and tumbling rows before them. The engine plays those rows once on the way in and
cycles only the named ones after that (`Tempo::LegacyLoopFrom`, chosen in
`Creature::advance_playback`). Cycling the whole row list instead is what sent the bird back onto
its feet in mid-fall: the player saw a parachute for a moment and then the ordinary standing bird
dropping out of the picture. The same words on the water's and the boulder's jump words
(`STRUMIEN`, `SPLYW`, `KAMIEN`, `A_GO`) and on the lion's own states are still read as spans
rather than cycles today — the same words, the same law waiting for them
(`docs/roadmap/v0.1.md`).

The engine reads those words through two windows: `rows::loop_rows` closes a cycle at the row
that carries its own jump (the lion's states — the Walkman's reverse pass back to the bag must
not come round with the cycle), while `rows::span_loop` spans to the END of the list (animals,
water, boulders — their authored trailing rest rows ARE the pause between cycles). The two cycle
windows stay unfused; fusing one is a behaviour change that needs a re-recorded golden anchor.
Each window is pinned by its own test: `the_walkman_wait_cycles_only_the_rows_its_own_jump_asks`
(`ll_game`'s library-root test module) holds the closed window, and
`a_dying_body_repeats_the_rows_its_own_death_asks_for` (`creatures.rs`'s test module) holds the
span — the bird stays under its parachute, never standing and tumbling mid-fall.

### Signal words: `GEN …`

A row can carry a signal word: `GEN K_GENn` for the raise-style signals the lion's states and the
machinery already act on, and `GEN AC_XCHG_LEVEL` for the one level-changing word the records
name. Signals are part of the rows, so the cook carries them per state with them
(`ObjectAnim::signals`, FORMAT_VERSION 39) rather than reading them away — the census of which
state of which animal writes which word is exactly what a bundle must be able to answer offline.
What the words DO is a gameplay law, not a row-maths one: the [end-of-level law in
gameplay-mechanics](gameplay-mechanics.md) says what `AC_XCHG_LEVEL` answers, and the raise
signals ride the state machines as described there and in §The level's machinery.

### Art-switch rows: `s <stem> <frame>,<dur>`

A state's rows can name a different sheet: `s <stem> <frame>,<dur>`. The census is the level's
own, run over its own scripts:

```sh
cargo run -p ll_cook -q --example art_switches -- <reference>/LEO_HDD/ANIMACJE ZARIA.01
```

It finds 12 such rows in the level's 33 scripts, and every one of them is the lion:

```text
LEW.ZAR/LEW.MOV  [A_TO_BOR]  seq=idle
    7,200 6,200 5,200 4,200 3,200 2,200          ← he sits down, on his own standing art
    s borring 1,400,VOL_MUSIC 170
    s borring 2,400,VOL_MUSIC 120                ← and over its LAST five rows
    s borring 3,400,VOL_MUSIC 80                    the art is `borring`:
    s borring 4,400,VOL_MUSIC 40                    the radio he is taking up
    s borring 5,400
  [A_FALL_DOWN]  seq=fall_dn
    s idle 1,300,GEN K_GEN1                      ← he leaves the ground in his standing pose
```

and the same six lines again in `LEWPL.MOV`, the swimming copy of that script. Nothing else in
the level — no animal, no gadget, no water — writes one, and that is why the manifest carries
this for the lion's states (`StateTimeline::art`) and not for an object's.

The frame such a line names counts the frames of the sheet IT names: `borring` is 13, `idle` is
9, `fall_dn` is 8, so an index into one is not an index into the other. The cook checks each one
against the sheet the line names (FORMAT_VERSION 29) — in ZARIA.01 every number happens to fit
both, so no row moved and nothing here looked wrong. What was missing is the word about WHICH
art to draw, and without it a renderer asked for frame 4 of `borring` at `idle` draws the wrong
picture. ENGINE READING, one word of scope: the line says what a ROW draws, and the rows beside
it say nothing, so the state keeps its own `seq=` and only that row is other art. The wider
reading — "from here on, always" — cannot be right: `[A_FALL_DOWN]` writes two plain rows after
its switch, and under that reading the state's own `seq=fall_dn`, the art the whole state exists
to draw, would never be used. What those `borring` rows are for is a sound story, in
[audio](audio.md).

## Layer order, and the numbers that frame a level

The layer order is the authored one: `plan1` (back, parallax ~40%) → `plan2` (~70%) → `plan3` /
gameplay (100%). Within the gameplay pass, backdrop kinds (`PICT`, `ANIBACK`, `ANITAB`, `WODA`,
and the decorative `PALMA` palms) draw before interactive props and actors: the shipped bake order
lists the central palms after their coconuts (`kokos`), which hid the fruit behind the leaves.

That order among the planes is the record's, and it says nothing about the actors — the
silence is filled by one reading of the same word: a plane whose own `speed=` is over 100
is nearer than the world, and nearer-than-the-world paints last. The law, its scope and its
measurements are in rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE; ENA.03
is the only level whose records write such a number.

The world of ZARIA.01 is 2240×700; spawn is (50, 640).

## A creature is a creature exactly when the level authored one

A placed object is a live creature exactly when the level authored it as one: a `bounds=`
interval **and** a script that moves it — a `BY_X` state carrying `F`/`T`/`G`, an authored
`DANGER` flag, or a gait its own rows command (`F`/`T` with a number that moves it, whatever
word controls the clock). Everything else is drawn statically at its authored spot.
THE GAIT ARM IS NEW, 2026-12-06 (the RAN.01 census answer 4): the level's 184 clouds are
kind `ZWIERZ` with `damage=100`, `bounds=40,6550`, `energy=150` and
`[A_RUN] control=BY_TIME F=-10,0 T=5,5`, and the two control words do not reach a `BY_TIME`
gait, so every one arrived with no physics and the load said `creatures alive: 0`. A gait that
commands speed is the record saying its body moves; `ll_cook::pipeline::owns_a_movers_gait`
is that reading, and it is why the `ANIBACK`, bat, smoke and lava answer stays decor — those
scripts command no `F` and no `T` at all. Measured over the staged tree the same day, the arm
changes nothing about the accepted levels (ZARIA.01 stands at 7 creatures and 3 in its water,
ZARIA.02 at 12, both byte-for-byte the load they had) and gives the not-yet-accepted ones the
animals their own records wrote — KARA.07's six grasshoppers, TUNGA2.12's four platform birds,
SADES.06's slug and worm, LONA.05's spring animal: their acceptance weighs them, dated in
docs/JOURNAL.md.

A `bounds=` can be authored by a group, not only by the entry (the same census, answer 4):
RAN.01's five `GPTAK_RA` sit under lone-token `GEN_RAN` blocks in `ptaki.des`, and each block
writes its patrol strip once — `x_start=0 x_end=12250` — above the entry line it belongs to.
`ll_cook::objects::parse_placements` reads that shape: the header opens a block, the block's
lines answer to the entry below it (never to the entry above — that misreading used to hang a
group's numbers on the previous placement), and its `x_start`/`x_end` are that member's bounds
unless the entry authored its own. The generator's own start-up numbers
(`time_no_move/time_relax/time_rand/offset/direction`) stay with the generator: they are not a
walk law. ENA2's `TRASA`, KARA.07's `KTRASA` and TUNGA.11's `TUNTRAS` blocks share the shape,
author no strip, and bound nothing. Measured: the ran-01 bundle is the only manifest that
moves (five `bounds: None` → the authored strips), its load says `creatures alive: 184 → 189`;
the accepted levels carry no group blocks and their loads, goldens and recipes did not move.

THE SKY IS A RECORD TOO, AND AN UNBOXED FLYER BELONGS TO IT (the same census, answer 4,
2026-12-06). RAN.01's vulture (`SEP_RAN`, `sep_old.mov` at (14800,230)) passes the physics test —
its `[A_STAY] F=110,0 T=40,10 DANGER` gait is baked — and fails the bounds test like the birds,
but no group authors it a strip: it is the staged tree's one placement that speaks flight and
carries no box. `creatures::is_actor` now takes the level's **air**: the span its `sufity=`
ceilings cover, read once per load by `level_build::the_air_the_level_authors` (the leftmost
`left` to the rightmost `left + width`, from the records the cook has carried since
`FORMAT_VERSION` 41). A body belongs to that air exactly as the pond owns a swimmer — the medium
is its bounds — and only when its OWN script speaks flight: a state named in the script's flight
word (`A_FLY*`, the same state-name grammar this engine reads for `A_RUN`/`A_ATAK`/`A_DEAD`),
never the absence of a box and never a kind letter (§A name names its role, not its letter). A
level that wrote no ceiling wrote no sky-line and the engine invents none: such an unboxed flyer
keeps no bounds and stays drawn at its post, and a body with its own `bounds=` never asks — the
record's box answers first. Measured: ran-01's load says `creatures alive: 189 → 190` under the
debug line `the level's ceilings: 1 records, the air 20..28820`, and a scan of all thirteen
bundles is the proof nothing else can move — the only other `A_FLY` records are KARA.07's three
`KSOWA`, which carry their own `bounds=` and were already among its 18, and the `animations:`
sections' `A_FLY_WUL`/`A_FLY_WUL_H` film animations, which are not placements.

The one extension is authored **swimmers** (`RYBA`): they carry `F`/`T`/`G` plus a DANGER flag —
the cook extracts physics from DANGER states too, not only `BY_X` — but no `bounds=`, because the
pond owns them. Their art (a ripple ellipse at every frame's bottom; grow → leap → turn → dive)
shows a **spot loop**, not a side swim: they hold their post, are never mirrored (the loop turns
the fish itself), and they draw by their **water line**. The cook detects the bright-teal surface
ring each frame paints — a palette signature, baked as `frame.water_line` — and the game pins
that row to the placed spot. The art packs the ring wherever each leap needs it, so no global
anchor rule (bottom-line OR source anchor) keeps such a loop in one piece; the ring row does.

The dive frames are drawn WITHOUT any ring: their water line is interpolated between the
neighbouring ringed frames, so the fish visibly sinks back into the pond instead of teleporting.
Every leap frame is anchored at its OWN ring row — the frame is split
there (`swimmer_parts`) and only the rows above it move with the fish;
what the leap is stretched by, and why its extra never touches the
water, is the [fish law in
gameplay-mechanics](gameplay-mechanics.md). Only a frame that
paints a surface has its ring inside its own rows; the ring-less dive frames get a virtual ring
standing past their foot, they paint nothing at the water, and they draw as one piece exactly as
before, lifted by the rise that ring stands at. The authored curve, the phases and the row clock
are untouched: the fish moves, the water does not — the same licence the climb takes on travel
per cycle, and the physics takes no part in it. The tests
`the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not` and
`the_fish_s_own_splash_stays_at_the_water_while_its_body_rises` hold the line.

A swimmer's loop rides the same engine row clock as every other authored object script, and every
shipped loop's trailing `0,duration` rest row is kept as a `NO_ART_FRAME` hold — draw nothing
new, hold the picture — so the fish parks at its surface-ring frames between leaps.

Creature movement uses the authored numbers verbatim: `F` is acceleration, `T` the speed cap, `G`
gravity in px/s². The originals *are* the feel, so — unlike the lion's tuned constants — these
are not retuned. `bounds=` is a hard interval, `scope=` is the notice range, and `G=0` means the
script keeps its authored height (nothing falls). Contact damage, `energy=` and attack art are
baked into the manifest but not applied to the lion yet.

Creature physics is the lion's physics: the same 120 Hz step, the same one-way swept polylines,
the same `STEP_TOL` ledge tolerance. Their body point is the rest frame's **bottom line**, which
is why they land standing on the ground instead of floating by the source anchor.

THE GROUND CATCHES A BODY ITS PLACEMENT BURIED (2026-12-03). That placement law — `pos.top` is the sprite's top line, the foot is `pos.top + h_rest` — meets records that do not hold it: ZARIA.02's
`ZWIERZ2.DES` gives the lizard, both snakes and the rhino one and the same y whatever their art's height, and those feet come 13..33 px UNDER that level's floor (690). A body under every surface in
its column has nothing to land on: it only falls, and the pit law hauls it back forever — the user saw the rhino walking below the map. **ENGINE LAW**: `creatures::catch_in_the_ground` is the one
rule, applied at load to every case that meets it — a body with nothing under its feet and its own art's ground above them is stood on that surface; a body the ground already holds, or stands above, is
the record's own placement and is untouched. The level's ground and the original's own playthrough say the animals stand on the floor: the records name the surface, not the depth. Measured on the
bundles (`the_ground_catches_an_animal_the_placement_buried`, `zaria_01_s_animals_are_placed_on_their_ground_and_the_catch_touches_none`): five ZARIA.02 bodies are caught, no ZARIA.01 animal moves,
and other levels carry the same buried placements (TUNGA2.12's snakes, LONA.05's penguins) to be caught the same way.

A CREATURE'S TICK IS ITS LAWS, IN NAMED PARTS (2026-12-03). The owed-work item the v0.3 roadmap carried in closed: `creatures::step` no longer runs one switch over the animals ZARIA.01 authors — it
runs the tick in the order the laws in this repository were written (`run_clocks`, `noticed_the_lion`, `run_attack_gesture`, `sound_of_the_running_state`, `walk_the_authored_path`, `fall_or_stand`),
each part carrying its own law comments. New parts read the SHAPES the records write, not the species names — the still sentry (no sideways `F=`) and the flying shape (`G=0`) are data tests, and the
only species-named branch left is the rhino's notice floor, taken at load like every other load-time reading (`run_anim_index`, `named_reactions`: state names resolve to indices there and once). A
further kind needs a case only when its records break a shape, and that case belongs in the part whose law it answers. Structure only throughout: goldens and every route byte-identical across the split.

THE WATER THAT IS THE LEVEL OWNS ITS ANIMALS (the v0.4 order's C5, 2026-12-12). The third medium arm, parallel to the
two above. `creatures::is_actor` now takes the level's **water** beside its air: the sea between the barriers the level
authored for it — its `walls` records, the `blokady=` word — read by `level_build::the_water_the_level_authors`, and it
**exists only when the level's own lion rows speak the medium**: the whole-or-not reading `lion::load_swim_medium`
answers, the same reading §The water that IS the level keeps. Such a level has no dry ground an animal could stand a box
on, and its unboxed animals belong to that water exactly as the pond owns a swimmer and the ceiling's span owns a flyer.
No swim-word is asked of the body, and that is stated, not hidden: ENA.03's 46 `PILARYB` (sawfish) and 44 `RBLOK` rows
write no swim state — only `A_RUN` with a commanded gait and an armed `A_ATAK` — while the level's own lion rows
(`A_TO_SWIM`, `A_SWIM`, `A_UP`, `A_DOWN`) are what speak the medium; the half asked of the body is the half this law has
always asked (locomotion or an armed strike window) and the medium half is the level's word, never a kind letter.
ENA.03's `ena.blk` stands walls at x=0 and x=5 170 across the world's whole height, and that is the strip, to the
pixel. Measured: the ena-03 load says `creatures alive: 42 → 132` under the debug line `the level's own water: the sea
between its barriers 0..5170`, and of every staged bundle only ENA.03's animations answer `load_swim_medium` (measured
at the C1 sitting and re-run at this one), so ZARIA's and RAN's loads, goldens and accept recipes cannot move here; the
scan of the staged bundles is pinned by `the_water_that_is_the_level_owns_its_animals_and_its_barriers_are_their_strip`.

A MEDIUM-BORNE BODY'S `G` WORD DRIVES IT, IT DOES NOT FALL IT — the reading this engine already makes of the
generator's sky birds (`walk_force` in `creatures::from_placed`; the `G=20,0` push is cited as the record's at
§A LEVEL'S STAGES ARE WHAT ITS OWN RECORDS SEPARATE), extended to the water's animals by the first law: one rule
applied the same way in every case that meets it (2026-12-12). ENA.03's sawfish rows write `F=0,0 T=20,40 G=300,0`:
force stated only in the `G` pair's FIRST slot, the
y slot 0. The water bears the fish exactly as the air bears the bird — the fish holds the depth the level placed it at
and drives along the sea at its authored 20 px/s cap, turning at the level's own walls (measured: its body holds the
placed line to 0.01 px over a simulated 20 s and covers the ~400 px its cap and that time give, pinned beside the
census test above). The `RBLOK` of that same level writes no force in either slot, and the still-sentry law above stands
for it unchanged: a record that names no drive names a place to hold, and its `T` only caps what a blow may move it.

THE SAWFISH ANSWERS NO END (the owner's word at the ride's chase, 2026-12-12: "Sawfish unkillable"). Its record cannot
say it — no `energy=`, no `damage=`, and its `A_DEAD` carries no `K_NEVER` gate, so the last vulture's hold is not what
asks here either — and nothing is quietly dropped: `creatures::is_deathless` names the one family (kind `PILARYB`), the
silence is cited at the `from_placed` life read, and the engine's answer is an unspendable life, not a big number. Every
blow still lands, spends itself and is answered — the fish reels and runs its rows — and only ENDING is refused. The
other half of that same sitting's word stands with the record: "the harpoon does fell fauna after several shots (their
authored energy answers, not a new rule)" — the fauna that name their life answer at their own numbers (`PIRANIA` 60,
`PERLOPL` 40: two bolts of the engine's own 35 each), and the `RBLOK` that names none keeps this engine's stated default
20, cited there, not raised to a new number. Measured at the shipped bundle
(`the_sawfish_answers_no_end_and_the_fauna_answer_their_own_energies_to_the_bolt`): the puffer takes two throws and
reels between them, the unnamed column falls to one, the fish answers twelve and stays.

## THE LEVEL'S VOLCANOES RUN THE STATE CHAINS THEIR OWN RECORDS WRITE

(the user, 2026-12-07, at stage one of the sky: "volcanos should be
solid" — and at the end of that level's second stage, the same day: "now
its blocking at the end on lava from volcanno, but shouldn't, lava should
be penetrable, but eruptions should be with some interval to not give
demage every time and give oportunity to move without hurt". The second
order reads the first: the machine is a body while it is the machine, and
it is lava while it is throwing. Neither half quietly drops the other.)

WHAT THE CLASS IS, the level says: `RAN.DES` writes
`animacje=none,wulkany.des,dymy.des` — its animation lists are the
volcanoes and the smokes — and the placements those two containers write
are the class `DNGANI`. Measured over the cooked bundles on 2026-12-07:
133 at `ran-01`, and 20 / 4 / 1 at `kara-07` / `tunga-11` / `kadmar2`
(only `ran-01` of these is a listed level, and no other bundle this cook
carries holds a volcano element at all — the whole of this law is inert in
the other twelve). The class carries more than volcanoes, and the ELEMENT
a placement's own states name says which it is
— the sheet is the class and the element (`dngani_gejzer`), the element
being the member `hd/ANIMACJE` names — so `level_build::the_volcanoes`
asks that word and splits the class by it: `gejzer` and `kamole` (the
geyser's column and the rock it throws) are the machines, and `lawa` —
the colourful lava that runs in a channel — is the class's other half,
what the machines throw; which of them stands and which never does is
below. `dym` — "smoke", 102 of RAN.01's 133 — is no kind of body at all:
gas is not a thing to fly into, and it is drawn over the figure it covers
(§A LEVEL'S GAS IS DRAWN OVER WHAT IT COVERS). Neither do `niet1`/`niet2`,
the 17 bats the census answered as animated decor (the RAN.01 census
answer 4, which
this law leaves exactly where it put them: looked at against the art the
same day, `dngani_niet1`'s first frame is a 302×211 black block and its
later rows a 76×69 bat, so an earlier reading of this very law called
those placements volcano cones — a mistake of mine, not a reading of the
records). At RAN.01 that is 9 machines (6 `gejzer`, 3 `kamole`),
5 channels of `lawa`, and 119 pictures that stay nothing.
`--no-creatures` leaves every volcano where it stands, because they are
the level's ground and not its animals.

CITED, NOT DROPPED: no `DNGANI` placement of any shipped bundle writes a
`SOLID` word in any state, and none carries a `collision=` line — read
literally, nothing here is a body at all. The order that overrides it is
this engine's standing one, playability over the literal record
(AGENTS.md invariants), and the same order the animal body law already
states two sections up: a thing that stands on the level's ground is a
body whatever its record wrote.

ONE CLOCK FOR THE PICTURE AND THE BODY. A volcano is not a strip to
loop: `wulkany.des` and `DYMY.DES` write these placements a CHAIN of art
states with hand-offs — the geyser at (12 930,230) is `[A_RUN]`, four
rows of 500 ms, `=AC_TIME→ [A_HIGH]`, eight rows of 500 ms, `=AC_TIME→`
back; the lava channel at (14 459,281) adds `[A_MIDDLE]`, with a
`K_GEN1` edge out of it. So the PHYSICS runs that chain: the load takes
the placement's animation over from the draw (`world/level_records.rs`
empties the animator slot), `combat::step_the_volcano_cycle` plays the
rows at the milliseconds those rows were written in and follows the
edges — `AC_TIME` is the state's own clock running out, the reading
`gadgets` already runs for the level's trees, and `K_GEN1` is contact
with the lion, asked at the meeting itself, which is what that key says
it means (`ll_format::manifest::ObjState::transitions`) — and
`present::volcano_sprite` draws the row it reached. The box the body
answers and the picture on screen are always the same row of the same
record: the player steers by what is standing. A state that names no
timed hand-off keeps its last row, as `rows::Tempo::LegacyHold` means
elsewhere — EXCEPT a state whose only named way out is the meeting: every
`lawa` channel and every `gejzer`/`kamole` machine of RAN.01 writes one
such state (`[A_MIDDLE]`, eight rows of eruption at 500 ms, handing only
`[A_RUN1]=K_GEN1`), and holding its last row left the level's own ground
standing stiff in the middle of an eruption for as long as nobody flew
into it (the user, 2026-12-10: "red lava sometimes stucking without
animation until touch"). Its rows are a run of eruption pictures, so the
state cycles its own rows while it waits, the same loop the class's smoke
and bat pictures run through `object_animator`; the meeting still owns the
way out, because `end_the_eruption_the_lion_ends` is asked at the touch
itself and is the earlier path whenever the lion is there, and the price
stays one price (`Volcano::burned`). Pinned by
`the_lava_that_waits_for_the_meeting_keeps_erupting`.

The clock this runs on is `combat::advance_the_placements_chain` — the one
row clock every placed state chain in this engine walks, so the volcano and
the level's own lightning (the next section) cannot drift apart. The helper
also calls back at every row boundary the chain crosses, which is where a
state's own `sample=` belongs.

WHAT THE STATE IS TELLING, the level's own art says: `the_volcano` reads
the TALLEST picture each state names; the state whose top is shortest is
the placement's vent, its `cone`, and every state above that line is an
eruption. Measured on the shipped bundle, 2026-12-07: a geyser is 49 px
of cone against columns of 185…213, a lava channel 14 px against
235, the thrown rock 14 px against 275 — and the cycles, summed from the
rows' own milliseconds, run 6 s (geyser) to 11 s and 21.4 s (channels).
So ONE question, for every placement of the class:

- **AT ITS VENT** the machine stands: `gejzer` and `kamole` are faces of
  the level's ground for a walk and a ride alike, on the same
  `separate_from_body` the animals' bodies answer, with the same
  exception (a surface at or under his feet is a thing he is above, not a
  thing in his way) and no damage asked — the user chose a wall for those
  in his first order, and three touches of scenery would spend a
  100-point run. `lawa` at its vent is a channel on the ground and
  stops nobody: its own stage's word was that its lava is flown through.
- **ERUPTING** it is lava, whatever its element was: `separate_from_body`
  is never reached — that is the block the second order refused — the
  drive keeps its line, and the class's authored `damage=33` is paid
  through the same blow path every other damaging body pays
  (`Lion::hit_in_the_air` for a ride, `Lion::hit_from` on foot).

AND ONE ERUPTION BURNS ONCE: the placement carries a `burned` word, set
when a blow of its lands and cleared when it is back at its vent. A ride
held inside a column pays for that eruption once and nothing more until
the cone comes back; a ride that waits the eruption out, or crosses while
the vent is showing, pays nothing at all. THE INTERVAL IS IN THE LEVEL,
NOT IN THIS ENGINE: no timer, constant or tunable was added — the
chain's own rows are the interval, and on the states whose record names
`K_GEN1` the eruption that reached him ENDS at that touch
(`combat::end_the_eruption_the_lion_ends`), so the record itself says a
throw that landed is a throw spent. The accept anchors keep the
arithmetic: `ran-01-sky` pays six burns of 33 to fly the band at the top
of the sky the level frames — (12 930), (13 105) and (14 175) once each, and
(13 605) three times, the machine that stands under the point where the
level's drive ends and the script holds the ride: three separate eruptions of
it reached that hold, each a new cone — and the columns that pay nothing are
ones whose chains were not showing a column as that ride passed them;
`ran-01-ride-edge` pays nine at seven machines along the band's line, the
channel at (14 459,281) among them, which since the forty-second word the
walk-back leaves him moored at instead of running along the plate for 18.4 s;
`ran-01-ride` pays eight, six of them the same (13 605) while the ride held
at its mooring. No anchor carries an on-foot burn at that channel today. A ride flown
UNDER the band, below every placement's post, pays nothing; a ride flown at
the framed edge pays what the columns are showing where it crosses them,
which is what moved these counts when the twenty-eighth word's line was
re-authored (2026-12-08) — the record's rows are still the only interval,
and the same rows answer twice in ten seconds.

What this law still does NOT do: ask a blink. The hit-window keep-off in
`push_lion_off_bodies` is about a body that is not there to hurt him; a
face of the level's ground is not a thing his being briefly unhittable
can undo, and letting him stand inside a volcano for a second of flicker
is a picture, not a mercy. (`powers.takes_damage()` still gates the
blow, as it does every other one, so two things meeting him in one tick
are one price.)

(Pinned, on the shipped records, by
`combat::tests::the_levels_volcanoes_are_faces_while_quiet_and_lava_while_they_erupt`
and
`combat::tests::the_levels_lava_is_no_wall_at_any_row_and_its_eruption_is_paid_once`
— one geyser and one channel asked at both ends of their own ranges.)

**THE FIRST LAYER IS THE WORLD'S GROUND — FOR A RIDE** (the same report,
2026-12-07: "not all vulcanos are solid, all first layer should be
solid", with the balloon standing inside a painted cone. The first half of
that sentence is the section above; this is its second half, and it is
the bigger one: RAN.01's mountains are not placements at all.)

WHAT THE PICTURE IS, the records say: `RAN.DES` writes
`warstwa=3,tlo,plan3,tlo,plan2,tlo,plan1` and `speed=39,40;85,66;100,100`
— three layers, and the third of them stands still in the world at the
world's own pace while the other two drift past. RAN.01's `plan1` is one
3200×400 PNG tiled nine times across its 28 880 px. Measured against the
descriptor's ground polylines, its **plate tops agree within ~2 px** (the
median drawn top is y=307 against the walk line at ~314) — and its
**cones stand above that line**: at 65.7% of the columns the picture is
above the walk line, by a median 69 px and up to 217 px. The records
author the plates and say nothing about the cones; the balloon was flying
through them. Four cooked bundles carry such a layer — `plan1` at
`ran-01`, `tunga-11`, `zaria-01`, `zaria-02`, each one full-height and
pinned to the world at 100/100.

WHAT THE LAW IS, and where it stops, is the user's own answer to the
question the measurement raised, and its correction the same day
(2026-12-07: "all first layer should be solid … solid on fly, on foot
solid only platform to final boss fight at the end of level"): the
painted field is a wall **for a ride**, everywhere in the level; a lion
on foot keeps his level's recorded ground exactly as its polylines write
it, and gains painted ground only over the level's last picture
repetition — for RAN.01, its ninth and last 3200 px tile, from
x=25 600, where the boss fight is. Measured first, that is the only
answer that keeps the level walkable — the cones reach 217 px while the
lion's own jump carries his feet 56 — and it keeps one rule in one
place: a balloon is the only thing in this engine that flies through a
picture of the world's ground, so that picture answers to the balloon.
`combat::answer_the_painted_faces` is asked of every body, riding or on
foot, and returns at once for anyone who is not riding; the walking
lion's ground stays the level's polylines and nothing else — the picture
lays no `GroundLine` anywhere, at its last tile or at any other
(`layer_art::PaintedGround` carries faces for a ride and one line, its
`end_stage`, for the level's own bird; §THE END STAGE'S GROUND IS THE
LEVEL'S OWN).

HOW THE PICTURE BECOMES BOXES is `layer_art`, at the load, from the same
PNGs the renderer is handed — the one rule `rope_art` and `plant_art`
already state for a rope's line and a branch's platform: the topmost ink
row of every column, then columns joined into a wall while its drawn top
stays within 8 px of itself. The wall takes the LOWEST row of its run, so
it never stands higher than any part of the picture it covers; the worst
case is a ride grazing 8 px into a flank it could see coming. Only a
layer authored to follow the world at the world's own pace, and whose
picture maps onto that world one pixel per pixel, is read at all — a
drifting layer is scenery, and one placed by the renderer's cover rule
would name a surface the player is not shown. Measured on the shipped
bundle: 3 983 walls, the tallest top at y=187 where the picture's own
highest ink row is y=182 — at or below the art, always, and never
burying more than the 8 px. The walls are sorted by their tops and the
meet asks them up to the ride's own foot line and no further, so a ride
above the painted ground meets a handful of faces, not the map. Like the
machines of the volcano class above at their vents, it asks no damage and
no blink: what stops the ride is the rock, and `damage=` belongs to the
meets of the
bodies that are — the class's own lava, and the animals — which is what
the section "PAINTED SCENERY TAKES NOTHING" below keeps apart.

A FACE, NEVER A SHELF (the user's next word the same day: "baloon shoudnt
can land, in first phase should be can to block but it can not say on the
top of terrain"). Every one of these walls reaches the world's bottom, and
`separate_from_body` answers a shallower side on the horizontal axis ONLY,
so a painted cone can stop a ride and can never hold one up: the balloon
is blocked, it is not parked. The opening of the level is where that bit
of the law bit first — the level states the line a ride opens at (its
west-most `BAL`, y=252) and its own picture stands the first cone above
that line within 40 px, half a second of the ride's own drive: measured,
the flight stopped at x=81. So the opening line is asked of the layer, not
of the `BAL`: `world::level_records::raise_the_opening_line_above_the_
painted_ground` takes the lowest line that meets no face across the screen
the ride opens on — y=225 for RAN.01, which is inside the corridor the
level's own two edges leave (the clouds' lowest box edge is y=116, the
flying box is 100 px) — and that corrected line is what the checkpoint
remembers, so a death puts the ride back at the same clear height. A level
that draws no painted ground, or states no balloon line, keeps its own.
(Pinned by `layer_art::tests::the_levels_painted_first_layer_stands_at_the_size_it_draws`,
`layer_art::tests::the_ride_opens_above_the_ground_its_levels_picture_draws`,
`layer_art::tests::the_last_repetition_is_the_levels_own_last_tile_of_picture`
and, for the ride-not-on-foot half, by
`combat::tests::the_painted_first_layer_blocks_a_ride_and_never_carries_it`.)

CITED, NOT DROPPED: no `tlo` layer carries a `collision=` line anywhere in
the original's records, and the ground polylines stop at the plates —
read literally, these cones are scenery and a balloon may pass through
them, which is what the build did. The order that overrides it is this
engine's standing one, playability over the literal record (AGENTS.md
invariants), the same order the two sections above state.

## THE LEVEL'S OWN LIGHTNING IS NOT THERE BETWEEN ITS FLASHES

(the user, 2026-12-10, in the same word as the clouds: "should appears
lightings". RAN.01's sky had no lightning in it at all, and its thunder had
never been asked.)

WHAT THE RECORDS ARE — the class is the SHAPE of a record, not a kind word:
a placement that names no physics and no collision box, whose every state
hands off to another of its own states and by no edge but `AC_TIME` (its
clock run out — no meeting, no key, no distance), and whose first state
OPENS on a row whose frame the bake found NO ink in. A frame with no ink is
nothing on the screen: `ll_cook::pipeline::ink_box` writes no `ink` box for a
frame with no untransparent pixel, and a picture the level drew empty at the
opening of its own chain is a thing that is NOT there between its
appearances. Measured over every bundle this cook carries (2026-12-10): 52
placements in `ran-01` — 33 with two states, 19 with four — and NONE in any
other level. They are the game's own `PIOR_RAN` (`piorun1/2/3.ani`), hung at
y=0 from x=130 to x=28 630, and `RAN.DES` names no list for them, so nothing
but this reading reaches them. `level_build::the_levels_lightning` is the
read; `world.lightning` is its list.

WHY IT NEVER FLASHED: the generic playback of a placement runs its FIRST
state's rows and loops them (`level_build::object_animator`), and frame 0 of
these is empty — so the level's lightning drew nothing, forever, and the
state that draws the bolt never ran at all. A state chain whose only edges
are its own clock is not a strip to loop; that is the reading the volcano
class carries above, and this asks the same clock. The draw asks the same
chain (`level_build::Lightning::shown_picture`), and a row of a frame with no
ink in it is NO sprite, so the picture and the sound cannot disagree. Pinned
by `the_levels_own_lightning_flashes_on_its_own_rows_and_asks_its_thunder`,
which quotes the two-state chain from the shipped bundle and walks the clock:
blank for the record's 100 ms, the bolt for 100 ms, blank for its 300 ms, and
round again — 500 ms is the record's, not this engine's.

THE FLASH AND ITS THUNDER ARE ONE RECORD: the bolt's state writes
`sample=0`, and row 0 of this level's `sound.des` is `grzmot.wav`. The ask
belongs at the row the chain comes to, so the row clock calls back at every
boundary it crosses and `rows::the_sample_this_row_asks` reads that state's
`sample=` (the one reader, and the law of it is the section below); a chain
does not ask for the state it was LOADED standing in, only
for the rows and hand-offs after it. Measured on the day of the word, the
whole 175 s flight of `ran-01-sky` asked two samples in all — `surprise.wav`
twice and `korona.wav` once.

ASKED IN THE PICTURE, NOT ALONG THE WHOLE LEVEL: the 52 are placed every few
hundred px with no offset written between them, so all of them reach their
bolt on the same tick; asked everywhere at once the level would thunder twice
a second from end to end — a machine, not weather. Only a placement standing
inside the picture asks (`combat::answer_the_lightning`, gated by the camera
in `FightState::view_left`/`view_right`; a run with no camera has the whole
level in its picture). That is the same question the level's own end-guard
bird asks (`Creature::in_the_picture`) and the same reason its standing sounds
are carried by distance (`sound::carry`). Measured on the same route over the
same 175 s (`ran-01-sky`, 2026-12-10, counted at `RUST_LOG=debug`): **17 330
thunder asks with the gate off, 367 with it on**, and none at the arena's own
plate — the picture its mooring frames (14 380…15 020) holds no lightning,
because its nearest neighbours stand at x=14 230 and x=15 130. That measurement
is the picture-gate's, and the gate still holds; the next word below cut the
number of bolts themselves, and after it the same route asks the thunder a
dozen times — one clap per bolt, which is what the row-word law above asks for.

ONE BOLT AT A TIME, AT THE STORM'S PACE — AND THE WHOLE SKY IS LIT WHEN IT
COMES. Run as its records read, this class is not weather: every one of the 52
hands its chain back to its own opening row by `AC_TIME` on a **500 ms** cycle
(100 ms blank, 100 ms of bolt, 300 ms of blank again), in phase with its
neighbours, so the level draws a bolt twice a second at every one of them —
all 52 in phase, a fresh flash in the picture twice a second end to end of the
level. That is what the next word refused
("lightings appears much to often", 2026-12-10). CITED, NOT DROPPED: those
same records write a hold — every `[A_RUN]` of `pior_run`/`pior_seq` carries
`time=100,150` — but the unit of that word is readable from nothing in the
shipped data (the format reads a single value and cannot read the pair at all,
`ll_format::mov`), and at the clock these rows run on the pair is 62…94 ms: no
hold, and a bolt on screen almost always. So the hold is this engine's, at the
user's own numbers ("lighting should appears randomly, between 10-20s"):
`level_build::Storm` draws a gap between `storm_gap_seconds` (10 s) plus
`tunables.storm_gap_rand_seconds` of room (10 s) from the run's own seeded
stream,
and on the step a gap is up it asks for **one** bolt, at the placement of
the class that the picture holds and stands nearest the lion — the word's
"appears close to lion", with the picture, not an invented distance, bounding
what
"close" means. A placement's chain runs ONLY while it is the one standing; the
other 51 keep the blank row they were loaded on, which is what nothing looks
like, and an appearance ends when the record's own `AC_TIME` comes back to that
row. Nothing is asked for a bolt the picture does not hold.
THE PICTURE IS LIT WITH IT: the word for the effect was "should be flash effect
on whole screen", and when asked what a flash effect is, "brightes of screen
should be increase for lighting appears" — so `present::the_storms_light` lays
one white pixel (`assets::LevelAssets::light_px`, uploaded because the level
drew no whole-screen light) across the view at `SpriteMode::Lit(strength)`,
full at the strike and out at the end of the record's own flash:
`level_build::Lightning::the_strikes_length_seconds` sums the row durations of
the states that draw ink, which for this record is that `[A_RUN1]`'s **400 ms**,
and the fade follows the shape those rows already have — their ink stands for
one row and their next draws none. The light goes over the level's art and
under the interface. Both halves are pinned:
`the_storm_asks_for_one_bolt_at_a_time_at_the_nearest_and_lights_the_screen`
walks 10 s of nothing, then the strike at the nearest of the ones in view, its
chain, its one `grzmot.wav`, and the light out by the record's 400 ms;
`the_storm_draws_its_gaps_inside_the_numbers_and_the_same_ones_for_a_named_seed`
holds the interval inside 10…20 s, spread rather than alternating, and holds
that a named seed draws the same storm twice — which is what makes a `--seed`
measurement one.

## A STATE'S ROW WORD IS ASKED AT THE ROW ITS RECORD NAMES IT

(the third ask of the user's sixty-second word, 2026-12-10: "also check that
all level sounds are used". RAN.01's list has twelve rows; seven had been heard
and five had never been asked at all.)

THE LAW IS ONE SENTENCE, AND EVERY MACHINERY THAT RUNS ROWS OBEYS IT: a state
that writes `sample=N` asks row N of the level's list **at the row its own
record names** — the rows carrying `smpauto`, and a state that names a sample
and writes no such row asks it at its FIRST row (the reading `ll_cook` already
states for the lion's own states, `StateTimeline::sound`). `rows::the_sample_-
this_row_asks` is the one reader of that word, so no two machineries can
disagree about WHEN a level's sound is said. It is not this engine's guess: the
word is on the row, and the row is a clock this engine already runs.

WHAT ASKS, AND WHERE:

* **a placed state chain** — `combat::answer_the_volcanoes` and
  `combat::answer_the_lightning` both run their rows through
  `advance_the_placements_chain`, which calls back at every row boundary; the
  callback is `combat::ask_the_rows_word`. RAN.01 is the level that shows this:
  its 133 `DNGANI` write `sample=3` (`bulgoty.wav`) on row 0 of their quiet
  `[A_RUN…]` states — a vent bubbling — and `sample=11` (`wulkan2.wav`) on row
  0 of their eruption states; the 71 lightning rows ask `grzmot.wav`. Before
  this word, the class's only sound was the blow a vent costs a body that came
  through it.
* **an animal's own states** — `Creature::advance_playback` IS that state's row
  clock, so the word belongs there. The three states that answer an EVENT
  (`A_ATAK`/`A_DOSTAL`/`A_DEAD`) stay on the path that asks them at the event
  (`sound_of_the_running_state`, `ask_at`, `ask_at_strike`) — one law, and
  nothing is asked twice. What was never asked at all is a word written on a
  row of a state that merely RUNS: RAN.01's flock (`GPTAK_RA [A_RUN] sample=1`,
  `ptactwo.wav`), and the same shape in every bundle staged here — the frog of
  kara-07 writes it on `[A_RUN]` rows 6 and 20, the seagull of ena-03 on rows 0
  and 15, the cobra of kadmar-07, the gorilla of tunga2-12 and the crocodile of
  zaria-02 on their first row. **The WORD is that record's and this engine reads
  it off those rows; the MOMENT an animal's running-state word is said now
  belongs to the law below** (§AN ANIMAL'S OWN CALL IS ITS OWN VOICE), which asks
  it at the animal's own blow — cited, not dropped, and the row it overrides is
  named in the code comment where the override happens.
* **the stage machine** (`creatures::fight`) has no row-indexed clock at all —
  its picture is its own, and `StagePicture` states why — so what it can honour
  is the word a state asks **as it begins**, which is what both of RAN.01's
  records write: `[A_START_FLY] sample=9` (`vulstart.wav`, the take-off) and
  `[A_FLY_R1] sample=10`. A stage state that asked a word on a LATER row is a
  record this engine would have to read further before it could be asked at its
  moment; that limit is stated, not assumed away. `A_FLY_R1` is the case that
  limit never reaches, and it is not the row: that state is one of the two
  right-hand legs his leaf writes, and its edge is `A_FLY_R1(1)=K_GEN3` — a
  word nothing in his leaf, and nothing in this engine's circle (which walks
  L→TR→R→TL on `K_GEN2`), ever raises. So `vulture.wav` is carried, named, and
  unheard, and the load-time census says which rows of a level its records do
  reach.
* **a body in the air** — the fourth machinery, found by the word of 2026-12-11
  ("boss fight has no voices, (no attack, no pocisk fly, no explosion) check it
  that something leave in files"). A thrown body is not a separate kind of
  thing: it is drawn by states of its placement's record — `A_RZUT` for the
  flight, `A_DEAD` for the burst — and those rows carry a row clock of their
  own (`Thrown::advance_playback`, the same `playback::Animator` every other
  state walks). So the ask belongs there, and RAN.01's `POCISK` names both of
  them: `[A_RZUT] sample=7` (`swist.wav`) with `1,20,ATC_ON, smpauto` on its
  FIRST row — the row its area opens on, so the reach and the whoosh begin
  together, nothing to catch up — and `[A_DEAD] sample=8` (`trzas.wav`) with
  (`2,200, smpauto`), 200 row-ms into the burst's rows. `Thrown::sound_of_the_running_state`
  asks one per state, on that clock, in the order the record's
  states run; the law and the numbers are pinned by
  `thrown::tests::the_thrown_body_asks_the_sounds_its_own_record_writes`.
  What the word also found is named rather than fixed: the lion's own cry is
  asked by name (`au.wav`, row 12 of ZARIA's list) and RAN.01's list does not
  carry it — that level's lion writes no attack states at all, so on that
  stage there is no blow to cry with.

ASKED IN THE PICTURE. A word about a STATE is asked only where the level's
picture holds the thing that runs it: a placement by the camera's span
(`ask_the_rows_word`), an animal by its own body (`Creature::stands_in_the_-
view`, drained in `combat::answer_the_animals_rows`). This engine runs every
animal the level placed on every tick, so an ungated word is heard the whole way
across the level: measured 2026-12-10, the flock's call came 593 times over the
`ran-01-sky` route with the birds mostly off-screen, and 92 times gated. An
EVENT ask is not gated — an animal biting, being hit or dying is already a thing
happening to the lion. **An animal's CALL is the exception and stays gated**: it
is now asked at a bite (the law below), but the sound is of the bird, not of a
blow that reaches the lion, so the body test still stands between it and the
mix; the gate is one of the three floors between the sky route's 44 bites and
the 4 calls that start there — the others are the cap and the animal's own gap,
both below.

ONE VOICE PER WORD, NOT ONE PER PLACEMENT (`Sound::play_row_word`, set beside
`Sound::play_index` which keeps one voice per event): a word a placed chain asks
is about a STATE, and a level places the same state many times at the same
offset. RAN.01 places 52 lightnings with nothing written between them, so every
one of them reaches its bolt on the same tick — asked as separate voices, the
picture gate alone still says a 1.6 s thunder 367 times in the 175 s of its own
flight route, and with the gate off 17 330 times; the same arithmetic on its
volcanoes is 191 asks for `bulgoty` and 199 for `wulkan2` ungated against 3 and
6 in the picture, and on its flock a 10.7 s bird call started 593 times.
That is not weather and not a flock, it is a wall of noise, so a word that is
already sounding is not asked again; the same reasoning `stand`/`stand_index`
already state for the level's running sounds, the difference being only that
these records end. **This is the law for a word said ABOUT A PLACED STATE** —
the volcano, the thunder, the crown. An ANIMAL's own call is not that: it is
below, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE. Pinned by
`a_rows_word_is_one_voice_and_is_asked_again_once_it_has_ended` and by
`a_placed_word_stays_one_voice_while_an_animals_call_answers_two`, and by the
last paragraph of
`the_levels_own_lightning_flashes_on_its_own_rows_and_asks_its_thunder`.

WHAT THIS LEAVES UNSAID, SAID OUTRIGHT — of RAN.01's twelve rows, seven are now
asked (thunder, birds, bubbling, crown, surprise, take-off, eruption) and five
are not, each for a reason in the record: `balon.wav` (row 2) and the duplicate
`grzmot.wav` (row 4) are named by no record in the bundle at all, so no reading
reaches them; `swist.wav` and `trzas.wav` (rows 7 and 8) belong to the `POCISK,
jajo` eggs at (14 800,230) — the level's bird's own ammunition, placed at his
post and never thrown by this engine yet (roadmap Pass E); and `vulture.wav`
(row 10) is asked by `[A_FLY_R1]`, a state his own `K_GEN2` circle never walks
(his circle is `[A_FLY_L] → [A_FLY_TR] → [A_FLY_R] → [A_FLY_TL]`, measured on
the shipped leaf). `RUST_LOG=debug` names every row a run's own records reach
(`Sound::play_row_word`), which is how that census is read.

## AN ANIMAL'S OWN CALL IS ITS OWN VOICE, asked at its own attack, for that attack and the re-arm after it, carried on by the next bite, and ended by the death of the one that holds it

(Five words, all 2026-12-10, all about the flock of the same sky stage. The
first: "currently sounds of birds sounds like looped" — and asked what should
replace it, the user chose individual birds calling and named the density,
"Sparingly": each bird its own 20…45 s, at most two copies of one call at a
time. The second, one pass later: "mayby better sync sounds with animation of
attack". The third, the pass after that: "currently sounds like long loop after
first attack and long silence event when apperas new attacks" — and asked which
of the two dials to move, the user chose the bite's own window for the LENGTH
and every bite asking, with only the 2-voice cap, for the RATE. The fourth:
"seems that only it works on hit not on attack animation" — and at the options,
the whole attack animation, not the armed window. The fifth, which is the shape
this section describes now:

> 1. bird sound starts at attack and is continued bit longer after that
> 2. if other bird attack meantime continue bird sound
> 3. dead bird, end of sound or continue if meantime appears attack
)

THE FILTER WAS BUILT FOR THE WRONG THING HERE. `play_row_word` answers a repeat
by not starting the sample again; the mixer then let the one voice run out, and
the next animal to reach the row started it again. Read as a law about a state
that is right; read as a law about a flock it is a tape loop: RAN.01's
`GPTAK_RA [A_RUN]` is a 2.45 s cycle of seven rows and row 1 asks the level's
10.7 s `ptactwo.wav`, so with any bird at all in the picture some bird re-asked
the call within at most 2.45 s of its ending, forever. Measured on the shipped
`ran-01-sky` route (2026-12-10): the row was asked 92 times, the mix held one
voice at a time, and the level's birdsong was one unbroken wall from the first
flock's entry to the last — which is exactly what the word named.

THE ROW WAS NEVER THE RIGHT MOMENT EITHER. That cycle is seven rows of nothing
but flight: there is no event in it to hear. And the same record's `[A_ATAK]` —
14 rows, its blow armed on its `ATC_ON` row, its `contact` set — writes **no
word at all**. The shipped data does write attack sounds when its authors wanted
them: kara-07's frog writes a word on a row of `[A_ATAK]` (list row 28) and
ZARIA.02's crocodile on its first attack row (list row 30), and this engine
already asks both at the strike
(`ask_at_strike`, whose own law is the ear's ruling of 2026-11-30 that a sound
leading the animation reads as a desync). Across every staged bundle those two
are the only animals with an attack word; every other one — RAN.01's flock,
ena-03's seagull, kadmar-07's cobra, tunga2-12's gorilla — carries its call on
its running state and nothing on its bite.

SINCE THESE WORDS, AN ANIMAL IS AN INDIVIDUAL AND ITS CALL IS SOMETHING IT
DOES — and a thing it does has a moment, a LENGTH, and an ending. The read is
`creatures::the_call_it_carries`, taken once off the same rows the body is built
on; the machinery is `Creature::{call_word, call_at, call_span, call_offset,-
call_window, call_to_ask, call_is_an_event, take_the_call, drop_the_call_of,-
the_call_a_dying_animal_takes_with_it, age_the_call_clock, ready_to_call,-
called_now}` and `Sound::{play_row_word_voice, hold_row_word_window,-
end_row_word}`, drained in `combat::answer_the_animals_rows`:

* **the moment is the animal's attack state**: the call is asked at the row its
  own `[A_ATAK]` opens on, so the sound is the attack the player sees, and not
  the row its blow is armed on (`ATC_ON`). This is an override, named here in the
  open, of two things: of the record's ask-MOMENT, which stands on a flight row —
  the same kind of override as the storm's interval — and of the ear's ruling of
  2026-11-30 that a sound leading an animation reads as a desync, which was about
  a word written BEFORE its animation and still rules every attack word a record
  writes itself (`ask_at_strike`, the frog and the crocodile). The WORD is
  untouched and stays the record's: the level-list row its running state names.
  Why the animation and not the armed window, measured on the shipped records the
  same day: this one record's four attack variants arm their blows 0.09, 0.06,
  0.44 and 0.31 s into attacks of 1.23, 0.88, 0.70 and 0.50 s — the armed window
  is 93%, 93%, 37% and 38% of the animation, so a law about the window makes two
  of four birds chirp at the hit and the picture disagrees with the sound. One
  rule, the animation, is what the fourth word asked for and what makes four
  birds of one flock behave alike.
* **the length is that attack and the re-arm after it**: the row of the level's
  list is played for the seconds `[A_ATAK]` runs, first row to last, PLUS
  `attack_cooldown` — 0.8 s, the clock the animal's own body waits before it may
  strike again (`run_attack_gesture`, named in `config/game.ron`) — and no longer
  (`Creature::call_window`, `Sound::hold_row_word_window`). Measured through
  `RUST_LOG=debug`: 2 025 ms and 1 675 ms of the level's one 10.75 s recording,
  which is 1 225 + 800 and 875 + 800 — the two `GPTAK_RA` variants this level
  places. That is the "continued bit longer after that" of the fifth word, with
  no invented number in it: the tail is the engine's own shipped re-arm, the same
  interval after which the next bite may come. The row itself, for contrast, is
  10.75 s of continuous chorus with no silence inside it and no phrase that
  repeats (its autocorrelation never reaches 0.03) and is handed to the level's
  WHOLE flock: asked whole it outlives the event it belongs to and is heard as a
  bed, which is the "long loop" of the third word. A row SHORTER than the window
  is played whole: the trim only ever bites the long ones. Measured over the
  staged data, every other animal's call sample already is a short event —
  kara-07's frog 0.35 s, ZARIA.02's crocodile 0.2 s, kadmar-07's cobra 0.85 s,
  tunga2-12's gorilla 1.86 s, ena-03's seagull 3.08 s — so for them this law
  changes nothing about the length. Nothing is stretched and no audio is invented:
  the row is what the level's list carries, cut at seconds the record and the
  engine's own clocks write.
* **one voice, and the next bite carries it on**: a bite that lands while that
  row's call is sounding starts nothing — it moves the voice's END to its own
  (`Sound::hold_row_word_window` answers `Started` or `Carried`), so the flock
  calls as one voice for as long as it keeps attacking, and the voice ends on its
  own when the attacking stops. That is point 2 of the fifth word, and it
  supersedes the two-copies cap of the first word for this class: the cap counted
  overlapping copies of one call, and here none overlap. The cap —
  `animal_call_voices` (2) — stays for the class below whose record gives no
  attack to ride, and nothing about `config/game.ron` moved.
* **the sound ends with the animal that holds it**: one animal at a time holds a
  row's call — the one whose bite opened it, or the one whose bite last carried
  it on (`Creature::{take_the_call, drop_the_call_of}`, the hand-off in
  `combat::answer_the_animals_rows`) — and when THAT animal's own death rows
  begin, the voice is taken down (`Sound::end_row_word`, cut at the read
  position: the same hard end every window has, no invented fade). A bird whose
  call another bird's bite carried on no longer holds it, so its death is silent:
  that is point 3, "or continue if meantime appears attack", and it is why the
  hold lives on the animal and not in the mixer. An animal that leaves the level
  while it holds a call is not reached by this: its window's own end is the last
  word it said.
* **each bird sits at its own place in the recording**: the first frame of the
  window is drawn ONCE per animal from `creatures::CallDraw` and kept
  (`call_offset`), so four birds of one record answering one meeting are four
  birds, not one bird four times. The draw is a place, not a length, and it is
  clamped so the window never runs past the end of the row. A carry does not move
  it: the voice another bird carries on is still read from where it started,
  because the flock is one recording and not four jumping between them.
* **the per-animal gap is only the class with no attack to ride.** A call asked
  at an attack state is an event and needs no wait of its own; the wait —
  `tunables.animal_call_gap_seconds` and `tunables.animal_call_gap_rand_seconds`
  (20 and 25, named in `config/game.ron`) drawn from the same seeded stream —
  still runs for a record whose running state asks a word with no `ATC_ON` row
  anywhere near it, because there the row's own cycle IS the clock and, unchecked,
  it is the tape loop again. A new animal of that class starts with its gap UP, so
  a flock announces its arrival;
* **an animal the record gives no attack to ride keeps asking at the row its
  record names** — `ask_at_strike`'s own fallback, stated and not assumed away;
* **an animal whose attack writes a word of its own gets no call on top**: one
  blow, one sound (the frog and the crocodile, and no other record in the data);
* **exactly one word moves, and it is the call.** Every other word an animal's
  states write on their rows — RAN.01's own bird (`SEP_RAN`) asks `[A_START_FLY]
  sample=9` (`vulstart.wav`) and `[A_FLY_R1] sample=10` as those states begin —
  keeps asking at the row its record names, and an animal with no call of its
  own (no word on its running state) asks its states' words exactly as before.
  That is not a detail: the first pass of this law drained the call only, and
  the take-off went from one start in the census to none; the drain
  itself is what the pin walks now.

Nothing in the shipped records says anything about silence, so the wait is this
engine's authored number at the user's words, cited the same way the storm's
interval is (the paragraph above §THE LEVEL'S OWN LIGHTNING IS NOT THERE BETWEEN
ITS FLASHES). The law covers EVERY animal's running-state word — the frogs,
seagulls, cobra and crocodile named above are the same class of record in every
bundle — because one rule applied the same way in every case that meets it is
the engine's.

MEASURED AFTER THESE LAST TWO WORDS, the same route, the same seed (`--seed 0`,
`ran-01-sky`, 21 000 steps): the level's flock still sends **44 attacks** at the
lion across its 14 s of encounters, and **22** of them reach the mixer — **19**
start the row's voice and **3** carry one on, with **0** refused: the cap does not
gate this class any more. (The pass before this one: 17 starts and 5 refusals; the
pass before that: 4 and 14.) The windows the mixer is asked for are
"2025 ms of it, from 3336 ms" and "1675 ms of it, from 7575 ms" — 1 225 + 800 and
875 + 800, which is the two `GPTAK_RA` variants' own attack rows plus the shipped
0.8 s re-arm, at two places of the one 10.75 s recording, each bird keeping its
own. **19** of those voices were taken down by the death of the animal holding
them: on this route the balloon kills birds as fast as they bite, so the tail is
cut short often, and what a player hears is the flock stopping when the flock
dies, which is the third point asked for. The three carries read "to 9250 ms,
0 ms further" — a carrying bird whose own window ends no later than the live one
holds the call without moving its end, which is what `max` of the two ends is. The
same 22 asks of 44 attacks as the pass before: the rest are refused by the picture
gate or belong to birds that died before their rows came round.
Nothing else about the level's sound moved: the placed chains ask their rows
exactly as before (row 0 thirteen times, row 11 six, row 3 three) and the
vulture's take-off word (`row 9`, a state's own word asked as its state begins,
not a call) is one start, as it was — the pass that moved the call to the bite
swallowed it for one run, which is why the drain is what that pin walks. The sky
is otherwise silent, which is what the first word asked for, and a clean cook and
a clean run carry no warn line. `RUST_LOG=debug` names the three lines apart —
"an animal starts its own copy of row N … N ms of it, from N ms", "another bird's
bite carries row N's call on — to N ms, N ms further", and "the bird that held
row N's call is gone — <row.wav> ends with it" — which is how this census is
read; starts, carries and ends at a named seed are what a `--seed` run measures,
which voice the mixer was hearing at a given instant never is.

Pinned by `the_flocks_call_is_read_from_its_record_and_asked_at_its_own_bite` —
the read itself (`call_word = 1` off `[A_RUN]`, `call_at` at the first row of its
own `[A_ATAK]`, `call_span` the whole animation, and the window the mixer is
asked for that animation plus `attack_cooldown` and never past the row), the
sequence on the animal's own attack clock (the ask at the state's opening, once
per attack, nothing for the rest of its rows, a new attack opened through its own
step asking again), and the crocodile's record getting its own word and no call —
and by `a_flock_that_only_flies_is_silent_and_a_bird_that_-
bites_calls` on the shipped records: ten seconds in which the level's own call
row is the picture for two whole rows of its cycle and the mix stays empty, then
one voice at the very tick its attack art opens, shorter than the row it was cut
from, at least as long as that animation and never more than it plus the re-arm.
The shape of the fifth word is the test under it,
`a_flock_carries_one_call_on_and_a_dead_bird_ends_it`: three birds of the one
placement biting through twelve seconds, never more than one live voice of the row
in the mix, one place in the recording across all of ≥6 bites and most of them
answered by carrying that voice on; and of those three birds exactly one answers
`the_call_a_dying_animal_takes_with_it`, the other two die with the call still
sounding, and the taking-down of the holder's voice is what ends it. At the mixer
itself, `a_flock_bite_carries_the_call_on_and_the_bird_that_holds_it_ends_it`:
the carry moves the END and never the place, `end_row_word` leaves nothing
sounding, a call nothing carries on plays out at its own window and is gone (the
long loop, pinned as a refusal), and a window that has read itself out is opened
again rather than carried. `each_bird_of_one_recording_sits_at_its_own_-
place_in_it` holds the place and the hold: the window never runs past the row, a
row shorter than the call is taken whole, four birds do not start at one place,
the same seed is the same flock, one bird keeps its own place across its next
attack, one animal at a time holds a row's call, and the class with no attack to
ride gets no window at all.
`the_flock_draws_its_call_gaps_inside_the_numbers_and_the_same_ones_for_a_-
named_seed` holds the numbers of the wait that is left, for that class only. And
`the_levels_own_bird_asks_the_-
words_his_flight_rows_write` walks that same drain from the other side: a bird
with no call of his own must still get his take-off word to the mix, at the row
his record names.

## PAINTED SCENERY TAKES NOTHING, and one stage's danger is what its level puts in it

(The user, 2026-12-07, at the sky stage: "clouds never hurts", and of
RAN.01's first stage "only birds hurting". The whole sentence names both
stages: "on first stage only birds hurting, on next stage volcanos with
colorfoul lava" — and the second half is the volcano section above, whose
`gejzer`/`lawa`/`kamole` bodies begin east of the first crown.)

THE TEST IS THE PLANE, not a record's silence. A placement the level rides
on one of its drifting parallax planes is part of its picture, not of its
melee: `crate::rides_a_plane` already says which placements those are, for
the renderer, and `level_build::actors` asks it once at the read and marks
the animal `painted_scenery`. From there `Creature::attack_damage()` is
zero, which is the single question every meet asks — `answer_their_blows`
for a lion on foot, `answer_the_balloon_meet` for a ride — so a picture
cannot bite, be paid for, or cost him anything; it is drawn where its plane
carries it and nothing else. `bites_on_contact` asks the same number, so a
picture is not even a body that is touched.

WHY NOT "no `A_ATAK` state means harmless", which is the tempting rule and
is wrong: measured over the twelve staged bundles, that test would disarm
`ROZ_KOLC`, `ROBALE`, `SLIMAK`, `PANTERA`, `FOKA`, `RYBKA` and the bosses
— every animal whose reach is its body and whose record writes no attack
rows, which is most of what the accepted levels fight. The plane test
touches exactly one set of placements in all of them: RAN.01's 184
pictures of `chmury.des`, every one on `plan2` at 70/70 while every bird,
volcano, crown, balloon and lion state of the level rides `plan1` at
100/100. That is what the load's log says by count ("184 of the level's
animals ride its drifting planes: painted scenery, they take nothing"), so
a run through the cloud wall reads as one that knows the clouds are paint.

CITED, NOT DROPPED: `chmury.des` authors each of those 184 placements
`damage=100` and `energy=150`, and one of them is exactly the life the game
starts him with (`lion::ENERGY_AT_START` = 100), so read literally the
first touch of this sky spends a run. What the level did with them —
behind the sky it plays in, at its second plane's slower pace, in a wall
184 deep — is what makes it scenery. The same order as the sections above
(playability over the literal record), and the number is not hidden: it is
in `docs/roadmap`'s census of the level, and the section below says what the
first stage costs instead — the flock at half of its authored 20, 250 of it
for the measured flight across the level's west strip (25 meets through a
drawn stream, the first at x=577 and the last of them at x=11 669 and
nothing of the flock east of its
own strip line x=12 250), against one run of 100 and the five of the
level's eleven balloons that flight meets. (Pinned by
`combat::tests::a_cloud_the_balloon_meets_is_paint_and_takes_nothing` and,
at the level's own scale, by
`combat::tests::a_levels_own_section_prices_its_records_for_its_own_run`.)

THE BURST A RECORD DRAWS IS AN AREA, AND IT ASKS ONCE. A thrown body that the GROUND takes
ends its flight and plays, at that spot, the burst its own record draws — RAN.01's `POCISK`
`[A_DEAD]` on `pocisk_wybuch`, seven rows of 200 ms — and that picture is now itself a danger:
`thrown::step_throws` asks its meet against the lion at every tick the burst is drawn. The area is
the burst's own frame as drawn, asked of `thrown_box` — the same sentence as a thrown body's
direct meet ("what the record draws is what can be met"), so no radius is invented and the puff
that reaches him costs the authored `damage=` through the same ask (`Lion::hit_from` on foot,
`Lion::hit_in_the_air` while a ride carries him) and the same cry. Three things bound it, all of them
one-meet rules this engine already had: only the ground ending an ANIMAL's throw arms a blast (a
body that ended on the lion or an animal paid that meet already; the lion's own fruit stays his,
and silent); it is spent at its first reach whether his powers take it or not, exactly as a direct
meet is, and his standing grace keeps one puff from hitting him twice; and a record whose burst
rows are commented out — a `JAJO.MOV` of one level of this set — never arms, because it never
puffs. (The user, 2026-12-10, at RAN.01's vulture: "explosion after pocisk hit ground should
taking area damage, not only directing"; pinned by
`thrown::tests::the_birds_burst_reaches_the_lion_where_the_ground_took_it`, which asks the burst
three ways at the arena plate's own line — inside it, clear of it, and met in the air.)

## THE PRICE OF A BLOW IS THE RECORD'S NUMBER AT THE LEVEL'S SCALE

(The user, 2026-12-11, at RAN.01's sky, two sentences in one word: "lion
should have 100 HP, and demage should be adjusted to it". The first half is
§THE HIT SURFACE OF THE RIDE IS THE WHOLE BALLOON WITH THE LION UNDER IT:
one health, 100, the reference build's own level-start number. This section
is the second half.)

ONE RULE, ASKED WHERE THE LEVEL'S RECORDS ARE READ. A body's price is the
`damage=` its own record wrote, at that level's `damage_price_scale`, taken
to the whole point — `Tunables::price_of` is that arithmetic, asked at
`creatures::from_placed` for every animal and at
`combat::answer_the_volcanoes` for the volcano class, so it is the same
sentence for a bird, a vulture's thrown body, its burst, and a column of
lava. A scale of `1.0` — the code's own number, `combat::DAMAGE_PRICE_-
SCALE`, and every level's until it says otherwise — leaves the record's
number standing exactly as written. The records are never rewritten: the
cooked bundle still carries `damage=20`, `damage=15`, `damage=33` for
RAN.01's flock and its lava, and the level's section states what those ask
of its run.

WHY A WHOLE POINT, AND NOT THE EXACT HALF. The belt's head is a ten-frame
sheet — one frame is a tenth of the bar — so half a point asks the picture
for nothing, and this whole word exists to make a blow visible as it is
paid. A tie goes to the even whole, which is what holds the two numbers the
word named: this level's `damage=15` asks 8 and its `damage=33` asks 16.

WHY THIS LEVEL ASKS A SCALE AT ALL, MEASURED. Asked first, the answer was
to keep the record's prices unchanged, and it was measured with one health
before it was refused: the flight this repository's recipe carried when the
scale was settled pays 1 005 of the one health at the records' own numbers
(42 blows of the flock, 5 burns of the volcano band), one run of 100 plus
every balloon the level hangs west of that arena at the reference build's
pickup amount (six of +32) is 292, and a lost life re-opens the
ride at the spot he marked — whose next mark is the crown 12.7 km east. So
at the records' own prices the first flock spends all five lives at
x≈1 744 and the arena, the volcano band and the east half of the level
cannot be reached at all. Playability and consistency outrank the literal
record (AGENTS.md), and the word's own second half already said what to do
instead. This level therefore asks `0.5`. THE ROUTE THAT PRICES IT NOW is
the one its recipe flies at these prices — re-piloted because a route that
spends five lives before the level's own crown is not a route, and the
first one did exactly that at these numbers. Measured at the anchor's own
flags (`--seed 0 --steps 21000`, `scripts/golden/ran-01-sky.log`): 282 of
the one health to its arena's ground — 25 meets of the level's west flock
at 10 and two of the band's columns at 16 — met against FIVE of the
level's eleven `BAL` placements, each one filling the bar, and the ride
stands at the ground its own arena begins at with 28 of 100 left. That is
what the level's own lifeline is for (`config/levels.ron`, and
docs/gameplay-mechanics.md §Balloons).

WHAT IT DOES NOT TOUCH. The animals' own `energy=` — their hit points — the
lion's bite (`lion::LION_CONTACT_DAMAGE`), and the painted clouds, whose
ask is 0 at any scale because the level rides them on a parallax plane
(§PAINTED SCENERY TAKES NOTHING). And no other level: the scale is a
per-level property, and `config/levels.ron` carries the one section. (Both
halves pinned by
`combat::tests::a_levels_own_section_prices_its_records_for_its_own_run`,
which arms the same shipped placements at the code's own number and at this
level's, and by `tunables::the_shipped_files_are_the_codes_own_numbers`,
which pins the section's three names.)

## A PLANE'S PICTURES MOVE THROUGH THEIR FRAMES, NOT ALONG THE PLANE

(the user, 2026-12-10, at the same sky: "clouds should be animated". RAN.01's
184-picture cloud wall had never once moved: it stood as one still picture for
as long as you looked at it.)

WHAT STANDS ON A PLANE. `plany=` says which parallax plane a placement cell
belongs to, and `rides_a_plane` answers which plane a placement rides — only a
plane that actually scrolls; `[100,100]` is the world's own pace and rides
nothing. The plane pass (`present::backdrop_sprites`) draws those placements
with their plane's art, at the authored post shifted by `plane_shift`, and the
main object pass skips them. ZARIA.01's background snake and web (`ANI3.DES`)
were the first case. RAN.01's `chmury.des` wall is the second, and its 184
pictures are also `ZWIERZ` animals — so the level's own read stands a body of
this engine behind every one of them (`level_build::actors`), and then puts
them in the picture rather than the melee (`Creature::sit_in_the_picture`, the
section above). A plane's picture is ONE picture, and it moves as one: when a level's
records put a plane in front of its actors, the placements hung on that plane come with
its art and stay after it (`present::planes_of`, `harness::shot_placements`;
rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE, 2026-12-15, ENA.03's 32
wall-ceiling-and-plant placements). What travels is the paint: those bodies keep the
boxes, rows and prices they had.

THE BUG IS ONE QUESTION ASKED TWICE, DIFFERENTLY. The bodies' row clocks
already ran: `Creature::advance_playback` is called for these placements as for
any other animal, and their rows walk — measured on the day of the word, the
wall's first picture walked frames 1,2,3,5,6,7,… at its record's 500 ms per
row. The DRAW never asked: `level_build::object_animator` answers no animator
for a placement an animal owns (their own state machines drive them), and the
plane pass fell through to its fallback — the first state's still frame —
forever. Everywhere else in this engine a placement with a body is drawn
through that body; the plane pass was the one place that did not ask it.

ONE QUESTION, ONE ANSWER — `present::the_plane_pictures_frame`. A plane-riding
placement shows the frame the machinery that owns it walked to: the body when
the level placed an animal there, the generic placed-object animator when it
placed scenery with no animal behind it, and the first state's still frame when
there is neither — that last being the fallback that caused this, kept and
pinned as the fallback it is, not dropped. The mirror is the ROW's own flag:
a picture that never moves has no direction to be facing along. Measured on
these same records, whose rows carry both flags, the animal answer
(`Creature::current_frame`) is `authored == facing_right`, so a body built
facing its art's natural way — left, `creatures::from_placed`'s own default —
would have answered the negation of the record's flag on every row. `Creature::
its_rows_picture` is the row's answer, and the pin asserts the two really
differ for this placement.

THE WALL STAYS WHERE THE LEVEL HUNG IT — a cited reading, not a shortcut. The
obvious next step was to draw each cloud where its body now stands, and the
records refuse that: all 184 write the same `bounds=40,6550` with
`[A_RUN] control=BY_TIME F=-10,0 T=5,5` (why those words give these bodies a
gait at all is the "gait arm" paragraph of §Layer order, above), so a body's x
is a drift inside one shared strip 6 510 px wide. Measured over this level's
own flight route: the picture at post x=200 had its body at x=758, and the one
at post x=28 300 had its body at x=27 439. Those are not patrols of their
posts — that is the plane's pace, which the level already draws with
`plane_shift`. So the POSITION is the authored post plus the plane's drift,
exactly as it has always been drawn, and only the FRAMES move. The same
measurement is why the cloud bodies are not a per-cloud patrol for anything
else either; their physics exists because their record wrote one, and the wall
is the level's picture. CITED HERE BECAUSE IT TOUCHES THIS READING: the room
rule of 2026-12-13 (rendering-and-camera.md §BACKDROP / PARALLAX,
`present::the_level_leaves_this_plan_no_vertical_room`) pins a plan's own
PICTURE to the world's floor where the level gave it no vertical room —
RAN.01's full-height plans are such plans — and it asks nothing of the drift
above, which is what the level PLACED on the plan, not the plan. The x above
is that measurement, before and after the rule alike.

(Pinned by `present::tests::the_clouds_the_level_hung_on_its_plane_play_their_
own_rows`: the placement rides plane 1 at scroll (70,70); its `[A_RUN]` names
21 frames over 22 rows at 500 ms; the frozen fallback answers one frame 200
times in a row; the body's rows reach all but two of the frames that record
names, and every frame it draws is one it names, mirrored as its row authored;
and the fighting animal's mirror is asserted to be the other one. No anchor
picture or log moved — the headless `--shot` path draws no plane objects, and a
windowed anchor's log cannot see a frame index — so whether the wall now reads
as weather stays the human half at the controls: `cargo run -q -p ll_game --
--level ran-01`.)

## A LEVEL'S STAGES ARE WHAT ITS OWN RECORDS SEPARATE

(The user, 2026-12-07, on the same level: "after crown before stage with
colorfoul lava birds should stop appears"; "yellow bird should appears at
the end and it is boss shouldnt appears before"; "lion should be on foot
only on last stage with boss fight, it shouldnt have access to rest of map
after that, if he leave boss fight platform should fall down"; "balloon
with lion should fly in back of smog/dym from volcanno not foreground";
"bird on touch should die and give demage to lion". None of it needed a
new object invented: the level had written almost all of it and the engine
was reading past it.)

THE STRIP ITS RECORD AUTHORED OUTRANKS THE VIEW. `keep_the_flock_in_the_view`
runs the flock as a stream — birds enter behind the view's right edge
after drawn waits and cross to its left one (below) — but it may not
carry a bird outside the strip its own record drew, which is the
`x_start`/`x_end` of the `GEN_…` block that generated it, carried by the
cook as `bounds=` (`Creature::authored_bounds`). Where the two do not
overlap, the stream has no bird to place in that view. RAN.01 wrote its
own stage break with those numbers — its two west birds end their strip
at x=12 250, a little before its first crown at 12 760, and its three
east birds begin theirs at 16 200, past the colourful lava — and only my
view-following flow ignored it, so a west bird came back into the sky east
of the crown. The record wins.

THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS (the user,
2026-12-07, at the level's end: "all birds stay in place, should be as
obstacles along the way randomly appears from right edge of screen and
fly to left edge"). A generator's bird is never a thing that stands at
its authored post — all five members share one, (200,200), and their
stated cap is `T=5,5`, five px/s: against a 1 700 px view that is a bird
that stays in place, and the films cannot even tell it moves (the level
census §Q8). It is a draw: it waits out of sight behind the view's right
edge for `tunables.flock_return_seconds` + a random span up to
`tunables.flock_return_rand_seconds` more — every bird its own draw from the run's
seeded stream (`creatures::FlockDraw`, the same xorshift and the same
`--seed` law as the question-boxes' `powerups::Draw`) — then flies IN at
`flock_bird_speed` west across the whole picture, and is gone past the
left edge, where the next draw takes it. A bird never waits half-in the
picture: the place it sits out a draw is out of the frame — behind the
right edge, or, when the strip (or the level's own edge) ENDS inside
this view and there is no invisible way in at the east, behind the left
one. A bird sitting visibly at the end of its own strip is exactly the
picture this word refused (measured at the RAN.01 arena before this
rule: the east flock's strip ends at 28 600, and five birds stood there
in a row in front of the lion). That speed cites and
overrides the stated 5 (AGENTS.md's standing order: playability over the
literal record, the record named in the code); the wait is what "randomly
appears" means: five independent draws, so five birds arrive at no
shared rhythm, and `--seed` replays the same sky. The earlier reading —
every bird on one fixed beat, a screen per member — is what this word
refused; its spacing is gone. The view keeps owning both ends; the strip
still outranks the view above; the `G=20,0` push, the authored `damage=` and
the states stay the record's. A beaten bird comes back
through the stream too — wound to its fly state by `come_back_into_the_
flock` and then given a drawn wait, so it is not instantly replaced in
front of the balloon. (Pinned, on invented records, by
`creatures::tests::the_flock_streams_in_from_the_right_edge_after_drawn_-
waits`, `a_beaten_sky_bird_comes_back_through_the_stream`, and the strip
boundary by `the_generators_bird_flys_the_view_inside_the_strip_its_-
record_authored`.)

A SKY IS STREAMED ONLY TO A VIEW THAT STANDS INSIDE IT (the user's
word of 2026-12-10, at the level’s last stage: "that eagle should appears on last stage
of level (after lavel scrolling back after boss fight and erupting
vulcano segment checkpoint)m also sometimes that
bird is stucked on plane 1 texture"). The word's premise — the eagle
belongs to the level's last stage — is the record's already: RAN.01's
eastern sky is drawn from x=16 200, past the band's east crown where the
level's own drive resumes, and the hunt was already arriving in that
stage thirteen times on the accepted route. What was broken is the west
end. `fly_between` asks only whether some part of the strip lies within
the view's reach, so a view STANDING WEST of a sky streamed it anyway:
measured at the band's held view (15 472, 16 112), an orzel was placed
at that picture's corner (16 438) and walked west against the sky's own
west end at 16 200 — 238 px of hunt over the stage before the sky
begins, and once the view's left edge passed that end, a bird standing
visibly at the end of its own sky: that word's stuck bird, its first
half and second half the same frame. The east end already had this
answer above — where the strip ends inside the view there is no
invisible way IN; this is the same question at the end every pass walks
out to. So: NO pass of a bird — a hunt included — is drawn, and none
re-arms, unless the whole picture stands inside the sky its record
authored: the sky's west end at or west of `left − body`, the very line
this stream parks every off-picture bird behind. No new number. THE
REFUSAL HOLDS AS WELL AS BLINDS — the user's standing word of
2026-12-10 ("birds still can stuck, especialy in last stage") was the
other half of the same frame at the last stage's resume: the gate
stopped the PASSES, but the bird's own walk still clamped it to its
strip, and measured on the shipped level all five eastern birds stood at
x=16 200 — their sky's west end, inside the picture, walking in place —
for 2.2 s while the drive reached its sky (`creatures::tests::the_last_-
stage_flock_prints_every_frame_it_stands_in_the_picture`, a probe: it
prints those spans; the pin beside it refuses them). So a bird this gate
refuses is HELD at that same park line, `left − body`, one body clear of
the picture's west edge, for exactly as long as the view sits outside
its sky — and it is drawn into its flow at the entry line the frame the
gate opens, one line and one number the stream already owned. CITED,
NOT DROPPED: the strip law stands for every PASS — no flight of the
bird leaves the record's strip; what waits outside it is a body no view
sees, kept there by the picture's own bounds the way every wait of this
stream already is. (Pinned, with the sitting-out below, by
`creatures::tests::a_bird_of_the_flock_never_stands_still_inside_the_-
picture`.)

THE SAME SITTING'S NINTH WORD SET THE STREAM'S THREE NUMBERS AND ADDED
A FOURTH ("density appeard birds should be higher, should be slower, and
apperas over a larger area", 2026-12-07). DENSITY is the wait: drawn
4…16 s, not the 10…25 the first reading shipped an hour earlier — with
five birds per generator and ~11 s of flight each, the sky carries two
to three at a time and enters one every ~3 s. SLOWER is the speed:
150 px/s, not the 300 that first reading shipped — and the twenty-sixth
word asked slower again (2026-12-08: "birds are bit to fast"), read as
"a bit": 120 px/s now, ~14.2 s of visible flight across a whole
picture, closing on the 90 px/s ride in ~8.1 s — an object the player
has TIME to steer around, at the word's own pace. (Both supersede numbers
this same day wrote; that is the record of this sitting, and
`config/game.ron` carries today's.) LARGER AREA is drawn, not given (its
WIDTH stands; which side of the authored line that area lies on was
re-drawn by the user's word of 2026-12-10 — see §THE FLOCK'S AIR IS
THE AIR, NOT THE GROUND):
every pass draws its FLIGHT LINE as it draws its wait — uniformly
within `flock_line_spread` px of the height the record placed the bird
at, so the five birds of one shared post cross a band of sky, not one
line. What would lawfully separate them is the generator's own
`offset=`/`time_rand=` words — read by nothing downstream of the cook
(the film reading, §C2) — so the generator's word for a spread is cited
and read here as this engine's band. Its measure is the level's own
playable sky: a ride flies foot lines 156 (a roof) to 416 (the bottom
of `BAL_RAN`'s own mount), and a bird's box reaches 100 px of that from
its foot line — ±150 about the authored line meets a balloon at EVERY
line the level lets it fly. A drawn line is FLOWN, never jumped: the
walk of a flying shape holds the height it is given, and the line is
drawn once per pass, at the same draw as the wait. (Pinned by
`creatures::tests::the_flock_draws_each_pass_a_line_over_a_larger_-
area`; the drawn line is flown through the pass inside the stream's own
pin.)

THE FLOCK'S DENSITY IS A COUNT OF A STRIP, AND THE WORD GAVE THE NUMBER
("density still is to low, avarage should be visible 3+- birds on screen
at once", 2026-12-07, the tenth word). The ninth word's answer — shorter
waits over the five birds the level placed — was measured and is not
enough: five bodies over two disjoint strips (x≤12 250 and x≥16 200)
cannot put three on one 1 700 px picture. What a strip RUNS is therefore
this engine's number, `flock_stream_size`, shared out over the flock's
members by `level_build::slots_of_a_strip`. CITED, NOT DROPPED: the
five-entry placement list, superseded on the standing order (playability
before the literal record), and the reading of the `GEN_…` block at §C2 —
it says WHERE birds appear and HOW OFTEN, which is a stream over a range,
not a census of bodies; what the copies carry is each member's own
record, its art, states and `damage=`. The wait's random span narrowed
to 8 s at the same sitting, the other half of the number. Measured on
the shipped records at a fixed seed over two minutes of one picture:
3.36 birds on it on average, six at the most, empty for 5% of the time —
the word's own question, counted.

THE SIXTEENTH WORD SAYS THAT NUMBER IS STILL NOT THE SKY ("density of
birds still seems be too low", 2026-12-08), and the measurement shows
why: the count above is of a picture that WAITS. The sky this level is
flown through is a picture that is CARRIED, at the pace the ride record
states (`T=(90,1)`, `lion::ride_drive`), and a carried picture outruns a
bird crossing it: at those numbers it held 2.68 of them on average and was
EMPTY for 6.8% of the flight. So the three numbers moved together —
`FLOCK_STREAM_SIZE` 6 → 9 a strip, `FLOCK_RETURN_SECONDS` 4 → 2,
`FLOCK_RETURN_RAND_SECONDS` 8 → 4 — and the measurement is now asked BOTH
ways, waiting and carried, at
`creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_crosses_busy`.
On the level's own accepted routes the same flight meets 77 of them where
it met 36; the price is the records' `damage=` at the level's own scale
(§THE PRICE OF A BLOW IS THE RECORD'S NUMBER AT THE LEVEL'S SCALE), which
is why `config/levels.ron` states what this level's bodies cost.

THE TWENTIETH WORD WATCHES THE PICTURE THE NINETEENTH FIXED, AND SETTLES
ALL FOUR OF ITS ASKS ("that model of bird not appears, and now there to
many birds after fix, there should be some buffor on bottom and on top of
level without birds 40px, also birds shouldnt overlap", 2026-12-08). The
nineteenth word's fix is why these asks could be seen at all: until it,
one bird in ten had a picture. (a) EVERY MODEL FLIES THE SKIES ITS RECORD
DOES NOT REFUSE: `ptaki.des` lists its five members two-on-west,
three-on-east, and a
player who never crosses the arena never met the eastern three — the
missing model of the word. What a strip runs was already this engine's
share; WHICH of the flock's models carry it joins that share:
`level_build::actors` reads the flock's whole membership
(`flock_membership`) and streams `flock_stream_size` birds per strip
shared over the members that answer it, by placement order —
`slots_of_a_strip` replaces birds_of_a_strip, which shared only within
one strip's listed members. ANSWERING A SKY IS THE RECORD'S, WHERE THE
RECORD SPEAKS: the user's word of 2026-12-10 ("orzel still appears on
begining, shouldnt") is `ptaki.des` read, not overridden — its orzel
member stands under the block whose strip begins at x=16 200, the
level's last stage, so the corner-hunting model of the eastern sky is
carried into no other member's sky, and the word-20 share stands for
what the records leave unsaid: a member that names no `bounds=` of its
own answers every sky of its flock. On RAN.01 the west strip is thus
shared by its two western records (three birds and two) and the east by
its three eastern ones (two, two and one) — the tenth word's count
stands at five a strip either way. The strip laws of 2026-12-07 are untouched:
no west bird crosses the crown line, no east bird comes before the lava —
only the skies are re-shared, never widened (pinned by
`level_build::tests::the_flock_streams_its_models_over_the_skies_their_-
records_author`). (b) THE LEVEL'S SKY KEEPS A BIRD-FREE BAND AT ITS EDGES,
MEASURED IN AT BOTH OF THE WORLD'S OWN EDGES:
flock_edge_buffer_px = 40, in `config/game.ron` like every named
property — a drawn pass line, the flock's or the eagle's corner, is
clamped so no whole body enters the top or bottom 40 px of the framed
world (`Creature::band_for_line` measures the top edge in by the band AND
the member's own body, the bottom by the band alone, since a body stands
above its own foot line). This was no imaginary overflow: read against the
CANVAS at the
time, the east `nowy` member's post footed at y=314 and the ninth word's
±150 spread put feet at 464, below the world's own 400; the ink reading
of §A body is its ink, not its canvas re-numbers that post to y≈230, and
what still breaks the frame is the area's UPPER half — 300 px above it
reaches y=−70, clean out of the world — which is what this band caps.
THE TOP OF THAT FRAME IS THE WORLD'S OWN TOP EDGE, AND A LINE THE LEVEL
AUTHORS BELOW IT BOUNDS THE RIDE'S ROOF AND NO FLIGHT. The word of
2026-12-10 that pointed at this level's clouds read its sky-line record
as the top of the flock's air: `level_build::the_skyline_over` asked the
same `sufity=` record the ride's roof asks (`Lion::hold_his_ride_under_the_-
sky`) across the strip the bird flies, and `level_build::actors` crowned
that bird's band there — no line invented for a level that wrote none. At
RAN.01 the two records that word pointed at are one number: `ran.suf`
writes its line at y=100 from x=20 to 28 820, and the 184 clouds of
`chmury.des` stand at y=80…100, an actor's art hanging with the foot of
its ink on its body line (`present::art_anchor`), so that line IS the
line the level hangs its clouds at. Measured at that reading over two
hundred drawn passes at RAN.01's own post (y=200, world 400): with the
world's top as the crown bodies rose to y=55, into and past the line at
y=100; asked at the level's own line, no body rose above y=140, and on a
drawn window of the level 36 cloud pictures stood at y=50..87 with every
bird's art from y=111 down. THAT READING LASTED ONE WORD. Its next word
marked this level's own picture and asked the top of it back
("currently on top of level still birds not appears", §THE FLOCK'S AIR IS
THE AIR, NOT THE GROUND), and the twenty-eighth word's ruling about the
rider is the same order — "nothing this game frames, no bird and no
rider, flies outside the band" — so a bird the rider may rise above is
not a bird this frame holds out of. Both of the frame's edges are the
world's own. (Pinned by `level_build::tests::the_line_the_flocks_sky_is_-
crowned_at_is_the_line_the_levels_clouds_hang_at`, which pins the RECORD —
that line, that it is its own clouds' foot line, that a level which wrote
none is given none — and by `creatures::tests::no_bird_of_the_flock_is_-
drawn_above_the_line_the_levels_air_ends_at`, which pins the frame and
that the top of the level is actually flown.) (c) BIRDS OF ONE STRIP DO
NOT OVERLAP: a
pass is not drawn while its entry edge stands within the two bodies plus
24 px of air (`FLOCK_ENTRY_CLEAR_PX`, the shape asked, not a number the
word gave) of a bird of that strip already on the wing; one shared speed
holds the gap for the whole passage, so the blocked pass simply waits out
sight and asks again. (d) THE NUMBER GOES BACK TOWARD THE TENTH WORD'S
OWN: nine a strip was measured against a picture that drew one bird in
ten; drawn whole it is a swarm ("now there is to many birds"). At
`flock_stream_size` 5 — every model once over every strip — the picture
measures 3.54 birds waiting / 3.10 carried, at most five, empty 6.4%/6.3%
of the time: the tenth word's "3+-", both ways again. The same thinning
moved the accepted routes' arithmetic, as every later word's numbers did —
measured that day, 62 meets end and 43 pay on
`ran-01-sky` (16 at the west members' authored 20, 27 at the east
members' authored 15, both tiers now flying the west sky), and
`ran-01-ride-edge` arrives at the face with 1 910 of the 2 400 — which
is why `config/levels.ron` says what this level's bodies cost. MEASURED
AGAIN ON 2026-12-11, at the word that made one balloon fill as much of the
run as of anything else, and again the same day at the word that ended the
second health and halved what this level's records price
(§THE PRICE OF A BLOW IS THE RECORD'S NUMBER AT THE LEVEL'S SCALE above,
and the balloon paragraph of docs/gameplay-mechanics.md §Boxes and
powers): the second pool is
gone and with it the 1 357 this section held — the sky's own measured
price plus its own balloons — and a route that flies the lifeline the
level hung in its own sky pays 282 of one 100-point run as far as its
arena, five of the level's eleven `BAL` placements filling the bar on the
way. The route that one replaced, run at the same flags at these prices,
spends four lives and never reaches the level's own crown at x=12 760 —
which is why it was re-piloted. The numbers above are that day's own
measurement and stay as it recorded them; what this level's routes pay now
is at `scripts/recipes/ran-01.sh` and its anchors.

THE FLOCK'S AIR IS THE AIR, NOT THE GROUND ("birds shouldnt spawn on the
bottom of level, and should spawn at the top, also tune distribution of
birds to not make situations where there are not avoidable (not to dense
to cannot avoid them), i suggest to spawn less amount of them on the
bottom to give more possiblity hide behind elements on first plane", the
user, 2026-12-10, on this sky). THE AREA A PASS
DRAWS ITS LINE IN IS THE LEVEL'S WHOLE FRAMED AIR, AND THE LINE ITS
RECORD PLACED THE BIRD AT IS WHERE THE SHAPE OF THE DRAW BENDS, NOT
WHERE THE FLOOR IS. The ninth word's `flock_line_spread` measured that
area from the authored line both ways, ±150 px; its lower half reaches
into the level's ground. Measured on RAN.01's own opening ride (its
accepted `ran-01-sky` keys at the harness's own `--seed 0`, 2026-12-10):
the band the stream asked was `164..360` — the world's own floor less the
twentieth word's band — and 13 of its 79 drawn lines stood at y≥300,
below the line the level hangs its own balloons at (y=252) and at or
below the plate `ran.blk` lays at y=339; 18% of the flock's on-screen
frames were down there. THE FIRST ANSWER THAT DAY SET THE FLOOR FROM THE
RECORD: `ptaki.des` stands all five members at the post y=200, and seated
as `level_build::actors` seats them — their rest art's INK body
(`present::frame_body`) through `creatures::spawn_pos` — their foot lines
land at y=228…230. That line became the bottom of the draw and the level's
own sky-line its crown (the paragraph above). Measured over the same route
after that: no drawn line stood below y=215 and 76% of the flock's
on-screen frames stood above y=200. ITS NEXT WORD REFUSED THE CROWN, in
the level's own picture: it marked a zone running from the top edge of the
view down past the middle of the level and a second zone below it — "red
line shows hight of major spawn zone (not precise place, only for showing
scale), blue line showing minor spawn zone, where also should appears
birds but rare, currently on top of level still birds not appears". Read
against the level's geometry that marking IS this engine's frame: the
marked window carries the level's whole 400 px height, and its two bands
map to world y≈1…213 and y≈215…357 — the first is everything above the
line those five records stand their members at, the second everything
from there down to the bird-free band. So the frame is the world's own,
top to bottom, with the twentieth word's band measured in at either edge
and a whole body measured in at the top (`Creature::band_for_line`), and
nothing else is added. `flock_line_spread` keeps its ninth word's meaning
as the OUTER bound on how far above its post a member may be drawn: at
RAN.01 that bound never binds, because the air this level leaves above
its birds' own line is 166 px, inside it; a taller level re-reads it at
its own acceptance. (Pinned on the shipped bundle by
`creatures::tests::the_shipped_flock_is_floored_by_its_own_record_and_-
crowned_by_its_levels_air`, and the load NAMES the air it framed at
`RUST_LOG=info` — the members' posts, the lines a pass may stand between,
and the authored ceiling that bounds no flight — so these numbers are
read from an anchor log and not from a temporary probe again.)

AND THE LOW AIR IS ASKED TWICE FOR THE HIGHER LINE: a pass draws its
line from two numbers of the run's own stream and keeps the higher, so
the low third of the area takes a ninth of the passes it used to take and
the high third more than half. No number is added by this law — the
area's width, the count, the waits and the frame stay the ninth and
tenth words' and the records'; what moved is the SHAPE of the draw over
that area, which is what the word asked for ("tune distribution… less
amount of them on the bottom"), and the shape the next word marked is the
same mechanism over the wider frame: at RAN.01's records the framed band
a line is drawn over stands 64…360 for the shortest member and 66…360
for the tallest, and the members' own line at y=230 is 166 px below its
top — so the air below it is (130/296)² ≈ 19% of the draw and the air
above it the rest, with no weight added for either zone. WHAT IT IS FOR
is the word's middle
clause, and it is measured as that clause asks: for every frame of that
route on which the flock is on the picture, is there a foot line in the
ride's own playable range (156…416, §The balloon ride) where the
balloon's 100 px flying box meets no bird on that picture? Before: 21 of
225 such frames had none, and where one existed the free band was 112 px
at the median. After the first word: 2 of 235, median 120 px. Measured
again at the wider frame, the same keys and the same census: 1 of 241,
median 144 px — the top of the air is not where the ride is flown, and
opening it moved the flock out of the player's air again. The count the tenth word
gave is untouched — the same frames carry 0…4 birds before and 0…5 after,
and the density pins at `a_strip_of_the_flock_keeps_the_picture_it_-
crosses_busy` stand at their numbers — and the twentieth word's entry
clear stands too. The answer to "cannot avoid them" was not fewer birds;
it was birds out of the player's air. (Pinned by `creatures::tests::the_-
flock_draws_each_pass_a_line_over_a_larger_area`, which measures the
shape over two hundred draws, refuses any line outside the level's frame,
and refuses a closed-off minor zone.)

AT THE PICTURES, THE TOP OF THE LEVEL IS FLOWN AND THE GROUND BAND IS
NOT. The same census over the accepted `ran-01-sky` keys, 350 sampled
frames of which 241 carry the flock, 506 on-view bird-samples: 16% stand
above the line `ran.suf` writes and its clouds hang at (y<100), 36% in
the air between that line and the frame's top band, 31% in the air
between there and the records' own line, 16% below that line and 2% in
the ground band at y≥300 — where the word's "hide behind elements on
first plane" happens. Before this frame, that last band held 1% and
NOTHING stood above the clouds' line, which is the picture the word was
written on. The orzel's hunts still open at the picture's BOTTOM corner
by the twenty-fifth word's own order; they are a hunt, not a spawn, and
that word stands unchanged.

THE STREAM'S BODIES ARE IN THE PICTURE OR THE COUNT IS A LIE ("baloon not
touching flying bird but demage was counted", 2026-12-08, the nineteenth
word). The copies are full bodies at every pass that asks a body — the
meets, the throws, the guards all asked them — except the VIEW:
`present::placement_sprites` looked one body up per placement (a
`binary_search` for its `src_index`), and every copy carries that same
index. One bird in ten had a picture, and the meet that counted read as
damage out of nowhere; it is also why the density words of 2026-12-07 and
-08 kept reading as too few birds in play while their count was true.
The law: a placement draws EVERY body it stands for — the animals list is
built in manifest order, so a placement's bodies are one contiguous run
and `present::body_slots` finds the whole of it. Measured at the accepted
`ran-01-sky` keys: one picture carried 8 bodies and drew 1; with the law
held, the same frame carries the met bird, its death state and the birds
around it — 9.3k px of birds came back into one sky band — and a
deterministic meet (step 1202, the bird at (656,217)) shows the bird
being ended, where the same step with the lookup drew empty sky. (Pinned
by `present::tests::one_placement_finds_every_body_it_stands_for`; the
why of any single meet is now readable at `RUST_LOG=ll_game::combat=debug`,
which names both boxes and the px they share.)

THE FLOCK BIRD'S OWN MECHANIC IS ITS ATTACK ANIMATION, AT THE DISTANCE
ITS RECORD ALREADY NAMED ("that bird should have separated mechanic
adjusted to animation of attacking", same word). `ptaki.des` writes
`attack_dist=150` on every member — the generator's word for how far off
a bird ACTS, and §C2 already names it among the fields the cook drops. A
word the cook drops cannot reach the engine, so the number is stated
where it runs (`creatures::FLOCK_NOTICE_PX`, cited there) and becomes
that animal's NOTICE range where its record wrote no `scope=`: the ask at
150 px opens the bird's own `A_ATAK` rows, the blow is measured inside
their own `atc=` window, and the player can fly out of the wind-up. No
other record in the carried data writes that word, and none that writes
it also writes a `scope=`, so nothing else's notice range moves. The
PRICE is unchanged and stays one law: what a balloon meets pays is what
a balloon meets pays (`combat::answer_the_balloon_meet`), and a bird
already riding past is not asked to pay twice — which is why this is a
mechanic and not a second damage source. (Pinned by
`creatures::tests::a_flock_bird_fights_with_its_own_attack_at_the_-
distance_its_record_states`.)

THE EAGLE OF THE FLOCK FLIES THE SHAPE ITS OWN SHEETS DRAW ("this orzel
should attack from right corner both down and up, should attack at an
angle and then fly horizontally to the left", same word — the corner is
the picture's BOTTOM one, always: the twenty-fifth word's "eagle always
starts from the bottom of screen", followed by its own clarification
"it can start from corner", settles the entry; the tenth word's "both
down and up" stands as the SHAPE — an angle and a level — never as a
top-corner draw). One member of
RAN.01's flock is named apart by its art — `orzel.mov`, arriving as the
sheets `gptak_ra_orzel1` and `_orzel2` — and the two sheets draw the
answer: the hunt is a diagonal CLIMB into the level — up from the
bottom corner at `EAGLE_SWOOP_SLOPE`, the angle its own flight rows
draw — until it crosses the line it was AIMED at, where it levels off
(`EAGLE_LEVEL_AT`, level AT the crossing; what that line IS, and when it
is read, is §THE HUNT IS AIMED AT THE BALLOON IT WAS SHOWN, below) and
flies horizontally WEST out of the picture. It is asked from the animal's art (`anim.sheet`
contains `orzel`), never from a kind list,
so no other bird's flight changes and a level that names no eagle has no
eagle. Its strike is a FLY-THROUGH: the eagle does not stop for its
wind-up the way the other flock birds do, because the shape the word and
the sheets give is a pass, not a hover. (Pinned by
`creatures::tests::the_orzel_of_the_flock_swoops_in_from_a_picture_corner_-
and_levels_at_the_balloon`.)

THE HUNT WAITS OUT OF THE PICTURE AND ENTERS AT ITS CORNER (the user,
2026-12-08, the twenty-second word: "orzel not came out of screen, its
appears for moment animation is executed in place and after that
animation is not synced with direction of moving"). Two decouplings of
the stream's, both real, both seen: the drawn WAIT parked the eagle at
`right − EAGLE_CORNER_INSET` — 40 px inside the frame — for its whole
2–6 s, where the player watched it cycling a pose standing still; and a
beaten eagle's re-arm drew it an ordinary flock LINE — no corner, no
swoop — so it crossed level at the balloon's height in its walk, which
is the animation and the motion of the word's second half. So: the
eagle waits wholly clear of the picture, like every other bird of the
stream (the eighth word's "never a bird standing visibly" law, which
this had quietly broken); when the wait
runs out the stream PLACES it at its corner and opens the swoop there —
entry, not draw, because the draw can be seconds away; the
re-arm branch asks the same question the
draw branch asks — `eagle_hunt` answers `draw_the_eagles_pass`. The
tenth word's "seen from its first frame" now means exactly that: the
first frame is the corner, and nothing before it is on screen. The
word of 2026-12-10 ("sometimes that bird is stucked on plane
1 texture") closed the one exception this law still carried — "waits
`right + body`" was unconditional, and NO OVERFLOW held there: at a
strip's last hundred pixels the walk's clamp dragged the waiting bird
back to the strip's east end and kept it INSIDE the picture, standing
and flapping while the view slid past it (measured on the shipped
level's final stretch: 186 frames frozen at x≈28 595, view (28 000,
28 640)). The wait now sits out on the invisible side exactly as the
shared park chooses — east of the right edge while the bird's own sky
reaches past it, capped at that sky's east end, and its sky's WEST end
once the view has passed the east one; and the corner entry is capped
the same way (`east_end − half_width`): entered east of its own sky,
the walk's clamp holds the hunt at that end, the stream reads an exit,
and the wait re-draws — a one-frame flash at the edge, and at the west
strip's east end it was the difference between a flock that churned
there and the hunts that now cross the balloon's line whole (why
`ran-01-sky`'s anchor moved along its whole length that day). Neither
cap can put a hunt west of a picture the sky gate says stands wholly
inside that sky. (Pinned
by the corner test's pumped wait and
`creatures::tests::a_beaten_eagle_comes_back_to_its_hunt`, and both
caps by `a_bird_of_the_flock_never_stands_still_inside_the_picture`.)

THE HUNT'S PICTURE IS THE TWO PHASES ITS OWN SHEETS NAME (the user,
2026-12-08, the twenty-fifth word, its two sheets pasted: "The
animation should have two phases: first, a flight at an angle
[`gptak_ra_orzel2`], then a straight flight [`gptak_ra_orzel1`], eagle
always starts from the bottom of screen"). The cooked orzel's record
says which art wears which phase: its `A_RUN` is baked onto
`gptak_ra_orzel2` — the ANGLED-flight sheet — and its `A_RUN1` onto
`gptak_ra_orzel1` cells 0..3, the straight flight. So the diagonal is
flown in `A_RUN` — angled art for the angled flight — and the walk
turns the bird to its `A_RUN1` at the level-off, the same tick the
vertical drive stops. CITED, NOT DROPPED, the whole
twenty-first-through-twenty-fourth sitting that read `gptak_ra_orzel1`
cells 4..9 — the beak-DOWN `A_ATAK` rows — as the orzel's ONLY tilted
art and made the descent a cycled dive gesture: the user's sheets show
the angled flight is a sheet of its own, the record's `A_RUN`, so the
chain `A_RUN →K_GEN1→ A_ATAK →AC_BREAK_NEXT→ A_RUN1` is not the pass,
and `A_ATAK` draws on no part of a hunt that starts below the balloon's
line and only climbs. What those words learned stays where it was
true: a gesture asked at a draw seconds away is a pose cycling out of
sight (the twenty-second word's entry clause stands), and a bird
flying straight must never wear an angled pose — which is now
structural, the level phase's art IS the straight one. The dive-cycle
clause in `run_attack_gesture` and the walking stand-exemption for a
diving orzel are removed with it, and the picture needs no per-tick
slope ask: which phase the pass is on IS the state. (Pinned by
`creatures::tests::the_orzel_wears_its_angled_art_on_the_diagonal_and_-
its_straight_art_on_the_level` and the corner test's bottom-corner
assert.)

THE HUNT IS AIMED AT THE BALLOON IT WAS SHOWN, NOT THE ONE IT COULD
CHASE (the user, 2026-12-08: "eagle/orzel should targeting lion when
appears on screen and not following him whole time"). The line a pass
levels out at is taken ONCE, on the frame the bird appears at its corner
— `Creature::eagle_target_line`, cleared by the stream at that entry and
by every pass draw, and taken by the walk on its first step after, since
the walk is the party that knows where the balloon stands. The rest of
the pass is flown at that line: a balloon that climbs away over the
seconds the diagonal takes is not followed up, and one that drops is not
followed down. CITED, NOT DROPPED: the tenth word's "should attack at an
angle and then fly horizontally to the left" is the SHAPE of the pass and
stands unchanged; what moved is WHEN the line is read. (Pinned by
`creatures::tests::the_orzel_aims_at_the_line_it_was_shown_not_at_the_-
one_beyond_it`, and the corner test, which asks the same pass against a
balloon that holds its line.)

THE LEVEL'S OWN BIRD SITS ITS STONE IN THE MIDDLE OF ITS LEVEL'S
VOLCANOES. A bird of the `SEP` class that no generator authored a strip
for — the level placed it itself, once — is set down, at load, on the
surface his own level PICTURES at the column the level wrote (`level_-
build::seat_the_levels_own_bird`, called where the ground is built, both
venues; `Creature::sit_his_stone`): RAN.01 places `SEP_RAN` at
(14 800,230), and at that world column the level's first-layer picture
IS a rock — `plan1.png` column 2 000 first inks at row 229, and the face
this engine builds from that picture (`layer_art::PaintedGround::-
the_highest_face_across`) stands at y=237, so his feet come to the top of
the rock he is drawn on, at (14 800,237). The search asks the picture
FIRST and the walking ground only where no picture stands (`ran.blk`'s
14 450…14 950 strip, top face y=339, is the fallback), bounded by two of
the animal's own heights (`Creature::height_above_foot`) so a surface the
post was never meant to sit on answers nothing. CITED, NOT DROPPED: the
sit's first reading asked the level's WALKING ground, found the floor of
the volcano band, and stood him at the FOOT of the rock his own picture
draws him on top of — the eleventh word refused that ("siting sep model
is to low should sit on rock not below", 2026-12-07), and the same face
is what stops a ride there (§THE LEVEL'S PAINTED FIRST LAYER IS A WALL
FOR A RIDE): the bird, the ride and the picture answer to one surface.
The search for a surface starts above the
post, within the body's own search reach (`Creature::surface_search_reach`) — from the post itself the
first surface below is the one the body already stands in, and the sit
would move him the height of himself. From there he is the still sentry
the walk already knows (`cap = 0` or perched: neither driven nor turned
by what he notices), he is never a bird of the flock's stream, and the
picture does not hold him out: he is drawn, met and hit from the level's
first frame, at the post his own record wrote. The tenth word asked it
twice and the second word corrected the first ("that model should sit on
stone after after lava eruption part before start of boss fight", then
"one mistake, fight with sep should be in the middle of vulcans with
lava"); the record's post IS the middle of that level's volcano band, so
the record wins over this engine's earlier staging. CITED, NOT DROPPED —
this law supersedes the same sitting's sixth word, which held this bird
out of its picture until the level's END STAGE (the line where the level's
first-layer picture begins its last whole repetition, `layer_art::the_-
last_repetition`) and flew it the arena at x=25 600; that law's machinery
is gone — the flag its read carried, the flow's re-aim at the end stage,
and a picture test that could answer false for one animal — and
`Creature::in_the_picture(_)` stands only as the one routing
point every ask goes through, answering `true` for every animal. What the
end stage still is: the level's own last picture, named by the load's log,
and the arena's ground is still the level's `ran.plt` and not its
wallpaper (below). Measured over the staged bundles the placement this
law sits is still one: ZARIA.01, ZARIA.02 and TUNGA2.12 all author strips
for their `SEP`/`SEP2` birds, and those stay the flock's own — a bird
WITH a strip is an obstacle of it, not a boss. (Pinned by
`creatures::tests::a_levels_own_bird_sits_its_stone_in_the_middle_of_its_-
volcanoes` and by `layer_art::tests::the_rock_under_the_levels_own_bird_-
is_its_own_post`, and said at the load: every RAN.01 accept anchor carries
the line naming where he sits.)

THE LEVEL'S OWN BIRD RUNS THE STAGE HIS OWN LEAF WRITES. The sitting above
is where he waits, not what he does: a placed animal whose leaf carries
states that are not the walking class' — `SEP_RAN`'s `[A_STAY]` answering
`K_GEN1` with `[A_START_FLY]`, four flight states walking a circle on
`K_GEN2`, `[A_ODLOT_L]`/`[A_ODLOT_R]` ways of leaving — is read once at
the build into `creatures::fight::FightScript` and run off it
(`Creature::has_own_fight`, `Creature::step_fight`). The state names,
their `F`/`T`/`G`, their row lengths and their edges are the record's, at
the same row clock every other state in this game runs at; where a record
ends a state with a word and answers some of its own endings with
`AC_BREAK_NEXT` at the rows running out, the state holds and keeps its
physics until a word leads on. No behaviour of the walking class — patrol,
notice, gesture — runs beside his machine, and nothing else in the level
moves him: the borrow in `step_fight` hands the animal's own fields to the
state, one at a time, because the record's state moves the body and never
the body the state. (Pinned by
`creatures::tests::the_levels_own_bird_fights_the_fight_his_own_leaf_writes`
against the `ran-01` bundle, and said at the load: every RAN.01 anchor
that arms the cast carries the line naming his ten states, the rise on
`K_GEN1` and the circle on `K_GEN2`.) His physics is ONE RULE with a
balloon ride's: the same signed force per axis under the state's own
per-axis cap that `lion::ride_fly` reads (§THE RIDE STEERS FOUR WAYS AND
THE VIEW KEEPS ITS OWN PACE).

A STATE THAT WRITES NO FORCE WRITES A PLACE TO HOLD. The same reading one
step further, and the engine's own words about it: a state that names no
force and no gravity on an axis says nothing about moving on that axis, so
its speed is HELD AT ZERO rather than carried in from the state before.
Measured the day this law was written, an engine that carried it had this
bird climbing out of his own level — `[A_START_FLY]` lifts him at up to
40 px/s, his four flight states cap the vertical at 10 px/s and name no
force to bring him back, and he gained 40 px every interval and was out of
the picture inside a minute. His `[A_FLY_TR]` and `[A_FLY_TL]` write no
force at all, which is the record saying *hold here*: with that read his
circuit is the two legs his own caps and the engine's word interval give
him, the west leg and the east leg the same length, and he stays over the
middle of the volcanoes the level placed him and his crown at.

THE LINE HE HOLDS AND THE GROUND HE HOLDS IT OVER ARE STATED. The record
names no height for the stage — `[A_START_FLY]`'s `G=-50,-40` under its
own `T=(40,10)` cap carries ~5 px over its eight rows of 250 ms (2 s of
row time, which this engine runs at `rows::TIME_FEED_SCALE`, a half second
of clock), and his flight
states then hold whatever line they were reached at — so the flight line
is the engine's and a named property: `BOSS_FLIGHT_LIFT_PX`, and the
sixteenth word's picture says where that line is: a line drawn across the
arena at its very top (2026-12-08: the arena screenshot, the red line the
arena's width and the blue line where the boss should fly — measured off
that picture at y≈47 of a 400 px air). The number is therefore **225 px
above the ground his stage is fought over**, not above the rock he sits
on: RAN.01's arena floor is y=339, so his feet stand at 114 and his 67 px
body sits just under the line the player drew, inside the level's own air.
CITED, NOT DROPPED: this repository held him 90 px off his rock (feet 147)
because the level's own roof record `ran.suf` (`20,100,28800`) stands at
y=100 and a bird higher than that shows above it; that line is a CEILING
FOR A RIDE (`lion::ride_fly`), not a lid on the boss's picture, and the
word asked the bird at the top of the sky, so the roof is what is
overridden here. The earlier word's refusal stands unchanged: the twelfth
word left him at his seat's own y=237, which put his body between the
camera's eye and the lion it was watching ("boss should fly bit higher",
2026-12-08). And the line is HELD, not remembered: several of his circle
states write a force on y and walked him back down to 233, so
`creatures::fight::fly_his_body` corrects him back to it at his own `T`
cap — no new number, and no correction faster than the state that drifted
him says he may move. The climb to that
line is carried over his take-off state's OWN rows — the height divided
by their length, his rising picture all the way up to it — and his circle
states keep their no-force-on-y read of *hold here* and hold what the
rise reached. And the circle is bounded at the two ends of the ground his
level laid under his stone (`Creature::stage_ground`, said at the load by
`level_build::seat_the_levels_own_bird`, asked of his rising and circle
states and NOT of his leaving ones — the way off the arena is his record's
own and ends out of the picture). His states' legs are not symmetric:
`[A_FLY_L]` runs 400 ms under a 90 px/s cap while `[A_FLY_TR]` writes no
force at all and holds 1.2 s, so a stage walked through 20 s of them does
not return to where it started — measured the day the line was raised, the
circle carried him 687 px west of the rock his own record placed him on,
to x=14 113, and his bodies came down on ground that is no part of his
stage. What bounds him is NOT the polyline's two ends but the two faces
the level stands ON that ground — its own ends, below, the same pair that
stops the lion's walk there (`world::level_records::his_arena_bounds`;
measured at this arena: under the polyline's ends his first leg reached
x=14 450, west of his own volcano, and his bodies fell at x=14 439, on
ground no part of his stage is; at the faces he is held inside 14 500…
14 633 and every body he lets go lands there). (Pinned by
`creatures::tests::the_levels_own_bird_fights_the_-
fight_his_own_leaf_writes` and
`creatures::tests::the_birds_stage_is_fought_over_the_ground_his_level_-
laid_under_him`.)

**A STAGE PICTURES ITS OWN ANIMATION, ONCE — AND WHERE IT HAS ONLY A POSE IT
BORROWS THE WING, TURNED THE WAY ITS BODY FLIES**
(the user, 2026-12-09 and 2026-12-10, at this same boss, in thirteen words at
one picture — "animation also seems be stuck … i see only one freezed frame of
animation"; "now model continously spinning, whithout relation of move
direction"; "does not flap its wings while flying"; "still not using this
animation on straight fly" — with a six-frame strip attached that measures out
as this record's frames 8…13 of `sep_ran_uj01`; "The boss has animations that
make it look like he's constantly turning, even when he's flying straight";
"animations still dont works … somwhere is bug, animation of flapping wings
never appears"; "use same animation like on start when boss is on air"; "still
boss looks like spinning, not flying during throwing bombs/pocisk, use
animation of fly with flapping like on vegining"; and, at the picture that
flapped, "now i dont see animation of rotating when boss change direction".
The days' JOURNAL entries carry the contact sheets and every superseded build,
with their word on what the record is worth: "in orginal game it was
bugged"). His leaf draws the flight in PARTS: `[A_START_FLY]` = frames 0…7 at
250 ms, `[A_FLY_L]` = **one row** `(8,400)` under `G=-290,0`, `[A_FLY_TR]` =
frames 9…14 at 200 ms, `[A_FLY_R]` = **one row** `(15,400)` under `G=+290,0`,
`[A_FLY_TL]` = frames 16…20 — and his own edges walk exactly that order
(`K_GEN2` L→TR→R→TL, `AC_BREAK_NEXT` closing TL→L). Two states carry a
force; the two between carry none. Looping each state's rows literally holds
ONE frame for seconds — the frozen picture the first word saw.

WHAT HIS ART IS, measured off the packed pixels: TWO ANIMATIONS, and the
states name which is which. Frames 0…7: his head sits WEST of his ground
point on every row (−14 … −53 px) while his silhouette RISES AND FALLS around
it — 58, 65, 91, 77, 58, 55, 76, 49 px — wings up at row 2, wings down at
row 7: the only wing-beat the sheet holds. Frames 8…20: his height stays
small (27…57 px) while his ink and head ROCK across his ground point — west
at 8…10, over it at 11, east at 12…16, over it at 17, 18, west at 19, 20:
his BODY going from the west pose to the east pose and back — a TURN, and
the arc his words named as "turning"/"spinning" the moment it was walked on a
straight leg.

So: each state pictures ITS OWN animation, from its own beginning, on
`RunningFight::state_seconds` reset at every state's start. A state whose
rows CHANGE (more than one row, more than one frame, no `NO_ART` pacing row)
pictures those rows ONCE, at their authored lengths, holding the last while
the state holds — for this bird exactly his rise and his two turns, at the
moments his own machine turns him; that art turns inside itself and is never
flipped. A state whose rows are ONE POSED FRAME borrows the WING — the
take-off's own rows, at their lengths, forward, round after round from that
state's beginning, the take-off itself the first round ("use same animation
like on start when boss is on air"). The mirror is asked only of the borrowed
rows: a row is flipped whenever the way IT STANDS — the way of flying his
take-off's row-end edge hands him to, `[A_FLY_L]`, west, corroborated off his
art's head-side — is the way his body is NOT flying (`row_mirror`); his
states' row clocks are never consulted. CITED, NOT DROPPED: `[A_START_FLY]`'s
own `F=+110` pushes him EAST, contradicting its art and its own hand-off —
the record argues with itself, this record the user calls bugged; the picture
follows the edge and the art, the body follows `F`. EIGHT readings are
refused here and named as refused: the states' own rows looping (a frozen
pose); a cycle cut off from his body (the "spinning … whithout relation of
move direction" word); one pose held per leg (no flap); the one-way frames
looped FORWARD (a day's build, refused at its jump-cut at the pose); the same
frames THERE AND BACK (a wave that turns back is not a wave); the arc 8…20
as one forward mirrored wave — shipped as the fifty-first word's answer and
refused by the fifty-second, the rocking above; the take-off rows as his ONLY
picture — shipped minutes later, refused by the last word for what it left
out, its flap KEPT as the borrowed wing; and a hand-written frame table,
refused by this repository's own invariant — the standing comes from the
record, the packed pixels are its asserted corroboration, never its author.
His states keep their physics, row lengths and edges exactly as their records
write: the picture changes nothing about where he goes or when he lets a body
go. The reading applies only to a stage whose states all draw ONE sheet and
write no pacing row, whose take-off writes rows, and whose row-end edge leads
a state that flies him; anything else keeps its states' rows exactly as they
were. The law is in `creatures::fight::StagePicture` and its mirror in
`row_mirror`; the take-off rows and their hand-off direction taken from the
record, the wing measured off his pixels (head west on every row, silhouette
rising and falling), the turns identified as exactly the states whose rows
change, the fact that across eight seconds every posed state walks the wing
forward with no held row, reversed step or foreign frame and every turn walks
its own arc once and holds its end pose unflipped, and that the drawn mirror
is his body's asking at every tick — all asserted by
`creatures::tests::the_levels_own_birds_picture_is_the_way_he_flies`.)

THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS STONE, AND THE RIDE IS
BROUGHT TO THE BEGINNING OF IT. The stage's ground is not a distance this
engine draws around a bird: it is the polyline the level's own records put
under that bird's post — `Terrain::ground_extent_below` asked at the post
the sitting above stands him on, whose two ends ARE its name (RAN.01:
`ran.blk`'s plate at x=14 450…14 950, y=339, the bird at its middle) —
and ONE reading of that polyline answers every question the thirteenth
word asked about this stage (`lib::answer_the_ground_the_levels_bird_-
waits_on`; the user, 2026-12-08: "control should give possibility move
forward and back (still with auto move camera)" … "camera should be
stopped and camera should follow controled baloon (with no possibility of
go back)" … "before boss fight when lion go out from baloon it doing it
in wrong place should at begining of platfrom" … "boss should fly into
air after lion will be on platform" … "lion shouldnt jump on the
ground"):

That ask is made AT THE POST, and not wherever the bird stands this tick.
Measured on 2026-12-10 it had been asked live: seconds into his 30 s stage
his own take-off rows carry him above the reach his ground is asked at (his
own bird-heights, two of them, and the plate stood 100+ px below his feet),
the live ask found no plate, and the whole arena went quiet mid-stage —
1 902 of 3 000 steps of an on-foot scenario at the plate ran with no arena
told at all, the lion on his own ground had his hop and his look back
("jumping, and looking up still works during boss fight", the sixty-first
word, 2026-12-10), and the walk-hold below lapsed with it. The record's
post is his stage and the record wins (`sit_his_stone`): a stage does not
end because the bird left the ground it names. (Pinned by
`tests::the_arena_of_the_levels_own_bird_holds_while_he_is_in_the_air`,
which walks the bird's own rows into the air over the plate and asks the
whole reading at the lion standing on it.)

 * **the plate's west end** is the farthest back the level's ride may be
   steered while it flies over it, and the line the ride is held at once
   it is over his plate (`Lion::arena_claims_his_ride`, held by
   `Lion::hold_his_ride_at_the_arena`, which `step_ride` asks every
   frame — so the claim runs through the flight, the descent and the
   set-down alike);
 * **its beginning** — the west end with a standing body's half, so no
   body is set down hanging off the ground the level drew, asked at the one
   rule **A BODY IS NEVER SET DOWN INSIDE ONE OF THE LEVEL'S OWN FACES**
   (`a_place_the_ground_is_free_to_stand_at`, which asks
   `Terrain::first_wall_from` as a standing body's band — `lion::BODY_HALF`
   each side of the anchor, `lion::BODY_TOP` tall — and steps to the first
   place no face stands in, never past the bird; RAN.01: x=14 532, because
   the two barrier records its `ran.blk` writes ON that plate, x=14 500 and
   x=14 742, ARE that arena's ends and stand, below), and never past the
   bird the
   arena belongs to — is where the ride is set down. A body is never set
   down behind a wall it could not walk through, and it is not set down
   in the middle of the stage: the ride is brought there
   (`lion::ride_at_the_arena_beginning`) and its OWN landing word is
   asked there (`Lion::ask_to_be_set_down`, `A_START_LAD1` → `A_LADOW`,
   under the ride's own `lion::RIDE_GROUND_REACH_PX`). **AND WHEN THE
    LEVEL STOOD A CROWN ON THAT PLATE, THAT CROWN'S OWN PLACE IS THE
    SET-DOWN** (the twenty-ninth word, 2026-12-08: "before boss fight lion
    should land exacly in place where is crown check point"): the level's
    placement IS the checkpoint, so the ride is brought to it and not to an
    arithmetic of the plate's end — `entities::stage_crown_across` pairs
    the crown with this bird and keeps the same guard (never past the bird
    the arena belongs to). CITED, NOT DROPPED: this reading's own first
    form, the thirteenth word's "should at begining of platfrom" — the
    crown the level placed stands inside that same beginning, at the place
    that word was reaching for; the reading stands and the placement now
    names it — and the two readings answer the SAME place on this level,
    because its own face stands at the crown's column. The log says which:
    **the lion stands on the level's own platform at (14 532,339)** — the
    plate's own beginning moved clear of the volcano's face, which is also
    the crown's column (x=14 520, the place its own balloon, `BAL_RAN`, is
    authored 90 px above) moved clear of that same face, 12 px along the
    ground. **A CROWN'S PLACE IS USED WHERE THE LEVEL'S GROUND IS FREE TO
    STAND A BODY ON IT**: the one rule above, asked of the crown's column as
    of the plate's beginning, because the forty-third word (2026-12-09)
    named those faces as the lion's own ground path ("also lion should be
    limited to that path on ground"). That crown stands 20 px east of the
    volcano's face and a standing body reaches 32 px each side of its
    anchor, so a lion set down at the crown's exact column is set down
    INSIDE the volcano: measured, walking west from there he walked out of
    the arena through the very face that word names as its end, into the
    lava channel at (14 459,281). Pinned by the pairing in
    `entities::tests::the_ride_is_set_down_at_the_crown_the_-
    level_stood_on_his_plate` and by the rule both places are asked at,
    built from this level's own plate, faces and crown, in
    `ll_game::tests::stage_bodies::a_body_is_never_set_down_inside_the_levels_own_face`.
 * **the line the level moors its OWN balloon at, over that plate, is
   where the ride is set down** (the forty-first word, 2026-12-09, at this
   boss: "currently baloon first land on groud and when lion throw ladder
   baloon rises, baloon should stay in air and ladder should reach
   ground"). The level does not only lay a plate: it places its own lion's
   balloon over that plate — `BAL_RAN` at (14 520, 210), the `lions_own`
   placement his chain walks to — and that `y` is the placement's ANCHOR
   point, the feet point of its own art (§Sprite anchors are subtracted,
   and two anchors are kept, and its reading of a placed picture's `y`).
   The engine hides that placement while he rides and hands it back at the
   end of his chain (`machinery::answer_the_mounts_picture`), so
   either the two lines are ONE line or the balloon visibly moves at the
   hand-back: measured before this law, the ride's own descent carried it
   to the plate at y=339 — his balloon's picture standing ON the rock, its
   ladder rows drawn under the ground — and the level's moored picture
   came back 129 px higher. So the arena carries that line
   (`lion::Arena::moor_line`, read by `level_build::the_mooring_between`
   of the same `lions_own` word), the descent is met THERE and not on the
   ground (`Lion::hold_his_ride_at_the_mooring`, raising a ride that came
   in below it, and `Lion::at_his_levels_mooring`), and the set-down runs
   from it. That is also what the record's own set-down says: `[A_LADOW]`
   writes `F=0,0 G=0,0` — no motion in the state at all — and its frames
   ARE the going down: every one of its 46 frames keeps
   `source_anchor.y = 105` at the body's anchor while its height grows
   from 107 to 206 px, so the ladder unfurls below a balloon that never
   moves and the last frame draws him standing at its foot
   (`lion::Ride::GettingOff`). The chain's end then stands him on the
   ground the arena states (`Arena::ground_line`,
   `Lion::stand_at_the_ground_his_ladder_feet_reach`) — his feet on the
   plate, which is what the bird's stage waits for, below.
   CITED, NOT DROPPED: `[A_START_LAD1]`'s `G=0,200` under its `T=90,90`
   stays the descent, and the pace this reading asks of a ride below its
   mooring is that same stated 90 px/s — `[A_FLY_WUL]` writes the same
   `T=90,90` — never a number this engine keeps; its `(1)=K_GEN2` row
   still re-asks the word; and a set-down with NO mooring told — the
   balloon the lion called at a turned crown, a level that moors nothing
   over its bird's plate — ends at the ground exactly as it always did,
   which is what `the_ride_runs_the_chain_his_own_states_author` and
   `his_own_keys_answer_the_set_down_the_bird_waits_for_his_feet_on`
   keep. The level's own art is short of its own ground: `BAL_RAN`'s
   picture reaches y=312 while `ran.blk` lays that plate at y=339, 27 px
   below the ladder's foot. That gap is the level's drawing and stands:
   the level's LINE for the balloon, the level's GROUND for the body,
   which is the reading that leaves neither of them in the wrong place.
   **AND A PARKED BALLOON IS DRAWN WITHOUT ITS LADDER** (the same word,
   2026-12-09: "baloon not parked in air during animation", and asked
   which picture he means, the lion's own `uj07` sheet — "as in that
   animation, first no ladder on air"). Drawn to its foot, `BAL_RAN`'s
   frame reaches y=314, five px above the plate: a balloon STANDING ON the
   bushes, which is what the word refuses. `present::parked_balloon_sprite`
   draws the placement down to the frame's OWN join line instead —
   `source_anchor.y = 102`, the row its art hangs the ladder from — so its
   body's foot is the mooring line, y=210, the air the level placed it in.
   The level writes that distinction in two of its own sheets: those 13
   rows of `bal_ran_uj11a` are a 206-px balloon-with-ladder and then a
   dozen 24…42-px fragments, no ladder anywhere, and `uj07` runs 64 × 108
   — no ladder — for the states where the balloon simply stands, growing to
   173 from row 7 where one is let down. The ladder is not part of a
   parked balloon: it is the thing that goes DOWN when he leaves and comes
   back up when he boards, and both of those are HIS states, drawn from
   his own body (`lion::ride_playback`), which is why the same word saw the
   balloon "brought down" at the boarding too — his inflation rows carry
   the balloon hung below him, so a body left on the plate for 46 of them
   puts his level's balloon in its bushes and hands it back 129 px higher
   when the state ends. So the boarding stands him AT the mooring from its
   first row (`Lion::stay_in_his_balloon_at_its_mooring`, asked again at
   its end), and the line is one line for the whole cycle: set-down, parked
   picture, boarding, flight. CITED, NOT DROPPED: the whole 206-row frame
   is still the record's picture and still what the placement's BOX answers
   (`placed_picture_box` reads the whole frame — the walk's arrival and the
   boarding's place are the level's geometry, not the shortened drawing);
   nothing is drawn that the sheet does not carry; and a level that moors
   nothing keeps its placements drawn entire, exactly as every other
   placement in every level is drawn. Pinned by
   `lion::tests::the_walk_back_to_his_balloon_boards_it_at_its_mooring_at_its_levels_feed_clock`
   and `present::tests::the_levels_own_balloon_is_parked_in_the_air_without_its_ladder`,
   and the mooring half by
   `lion::tests::the_set_down_at_his_arena_holds_the_balloon_at_its_levels_own_mooring`.
 * **the two faces the level STANDS ON that ground are that arena's ends;
   only a face strictly inside them is scenery.** RAN.01's `ran.blk` writes
   four barrier rows, and two of them stand ON the plate — `14500,280,100`
   and `14742,280,100`, each exactly a standing body's height — at the face
   of the `DNGANI` volcano placed at (14 459,281) and at the face of the
   rock its bird's rest state sits on at (14 800,230), the seat the load
   reads for him out of the level's own picture. Those two columns are what
   the level drew as the ends of this fight — 242 px of it, while its
   polyline runs 50 px further out at each end and nothing the level stands
   is out there. (The user, 2026-12-09, at this arena: "moving area should
   be between vulcano on left and high rock on right", and, asked WHICH
   rock, "rock is a place when sitting sep before fight" — its own seat;
   and the word that brought it up: "boss trace seems be moved left, it
   throwing bombs out of arena".) So his stage is bounded AT those faces
   (`world::level_records::his_arena_bounds`, `Creature::stage_ground`) and
   the lion's ground path is stopped by them as any wall stops it, a body's
   half at each: he walks west to x=14 532 and east to x=14 710, measured
   from the arena's own ground (`--spawn 14650,339` and `w10`/`a10`). SAID,
   NOT HIDDEN: those two columns stop a body the way any face does, so a
   scenario that `--spawn`s one INSIDE a face — at x=14 520, say, 20 px east
   of the volcano's face, where a standing body already straddles it — is
   standing in the volcano and walks out of the arena from there (measured:
   x=14 180). That is what the set-down rule above is for: no place the run
   reaches for, the plate's beginning or the crown's column, ever sets him
   there.
   and every body the bird lets go lands inside 14 500…14 633. CITED, NOT
   DROPPED: this reading's first form took the PLATE's two ends, because the
   sixteenth word (2026-12-08: "bushes should be penetrable" … "problem is
   only during boss fight, bush blocking lion, mayby during fight disable
   solid foregraund, and only limiting moving area") named the plate, and
   these two rows were read as the low bushes its first layer paints there —
   read as walls they cut its 500 px into three walks of 50, 212 and 208 px
   and the lion set down between them never reached the bird the fight is
   against, which is what that word refused, and so
   `Terrain::take_walls_inside_arenas` was written to leave them out. What
   that same sentence asked for — "only limiting moving area" — is what they
   are: the level's own ends. Nothing stands INSIDE the arena any more than
   it did, so the sixteenth word is answered, not reversed; only a face
   strictly inside an arena's walking ground goes, painted faces with it
   (`layer_art::PaintedGround::faces_outside_arenas`, still asked at the
   middle of a face's span, so a face drawn across an arena's end keeps its
   claim on the world outside it). Measured under the plate's ends: his
   circle's first leg reached x=14 450 — west of his own volcano — and his
   bodies fell at x=14 439, on ground no part of his stage is. Every other
   wall stands exactly as the file wrote it — the world's faces at x=-1 and
   x=28 880, and any face outside an arena's ground — and the load says
   which pair it built. The plate is read once at the load beside the bird
   it belongs to (`World::arena_plates`), so `--no-creatures` cannot change
   which ground is an arena's, and the walk across it is pinned by
   `the_arena_plate_is_walked_end_to_end_and_its_pictures_are_not_walls`,
   the ends by `world::level_records::tests::the_arena_is_the_faces_the_-
   level_stands_at_its_birds_ground` and
   `terrain::tests::an_arena_keeps_its_own_ends_and_lets_go_only_what_-
   stands_inside_them`, the painted half by
   `layer_art::tests::a_faces_middle_tells_which_arena_it_stands_on`. What
   the same level's earlier word asked of its volcanoes stands untouched
   (2026-12-07: "volcanos should be solid"): those are the volcano machines
   and the painted faces, asked elsewhere, and not one of these four rows;
 * **the level's own lava spans the stretch its ride is the player's**: the
   drive ends at the crown the level hangs BEFORE its volcanoes and starts
   again at the crown it hangs past them.
   `world::level_records::the_lava_bands_two_lines` reads BOTH lines off the
   level's records, and both are its OWN CHECKPOINT CROWNS, one on each side
   of the ground its volcano class stands on: RAN.01 stands fourteen of those
   machines from x=12 930 to x=15 935 — nine solid, five burning their
   `lawa` channels — and hangs a `KORONA` at x=12 760, 170 px west of the
   first, and its next at x=16 100, 165 px past the last. The level's own
   landmarks, no number of this engine between them, pinned by
   `world::level_records::tests::the_volcano_band_is_fenced_by_the_crowns_at_its_ends`.
   `lion::Lion::whose_hands_his_ride_is_in` puts the ride in the player's
   hands between those two lines and back in the level's outside them:
   inside, nothing-held asks no `[A_RIGHT_WUL]`,
   `Lion::ride_drive` answers `None`, and the picture has one thing to
   follow; past that crown the record's pace runs again (the user,
   2026-12-08, in one sitting: "before volcanos with lava segment autoscroll
   level should stop", then, refusing a first reading that stopped only the
   view's pace while the balloon stayed driven, "camera still autoscroll on
   vulcanos with lava segment", then "next auto camera move should back
   after end of vulcanos with lava (vulcanos after boss fight)", then, at a
   picture with that band's last volcano still on the screen, "in that
   point camera sould stop moving automaticly", and the landmark itself:
   "precisly after first crown checkpoint after vulcans auto scroll should
   back"). That pair moved the east line — it had first read as the band's
   own last column, x=15 575, which started the level's pace again with one
   of its volcanoes in the picture — and the word after it moved the WEST
   line, which had read as that band's first column, x=13 290: the picture
   only stopped 530 px inside the band, under the volcano the ride was
   already passing (2026-12-09: "it works in wrong place, to late, camera
   scroling now stop near to baloon during vulcano eruption, should earlier,
   before checkpoint crown"). That ask had named the landmark in its first
   sitting — "control with camera following (without auto moving) should
   start on begining of vulcano with erupting lava (where is crown
   checkpoint)" — and this engine had read the level's columns instead of the
   crown it hung there.

   THOSE TWO LINES ARE READ **ONE WAY**: crossing the west crown puts the
   ride in the player's hands, and only the east crown takes it back. The
   latch lives in the ONE reading both halves ask —
   `lion::Lion::stands_in_his_levels_lava`, asked every tick by the ride
   (`whose_hands_his_ride_is_in`) and by the frame loop for its view — so the
   balloon and the picture never hold different copies of where the band is.
   The word that asked it stood at the same sky (2026-12-09: "when baloon
   touch left edge of screen autoscrolling seems be enabled as long as long it
   touching it"). The view that band arms never gives ground back, so the only
   way a player gets to that water is by backing up to the picture's left
   edge — and the west crown stands EAST of where that edge is when the drive
   ends, so backing there crosses the west line and, read as a plain x window,
   handed the ride back to the level: its `[A_RIGHT_WUL]` started running the
   picture at the level's pace with the balloon pinned at the edge — an
   auto-scroll that came back because he let go of the forward key. CITED, NOT
   DROPPED: the west line still ENDS the drive where the level hangs it, and a
   sky west of it that was never crossed is the level's own
   (`lion::tests::the_levels_own_lava_hands_its_ride_to_the_player` is that
   case); what is one-way is the handing BACK, because the picture of that
   stretch is one-way — the same user's "camera that following character
   shouldnt allow move camera back" (2026-12-08). Pinned by
   `lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_no_one` and
   carried at the picture by this level's own route, whose `a5` leg crosses
   that crown westward and whose anchor carries no drive-taking line.

   One answer for every ride of such a level: the ride its own
   opening starts and the ride the lion's chain boards after his stage are
   placed by the same two lines, because the lines are about the level's
   ground, not about who boarded. CITED, NOT DROPPED: `[A_RIGHT_WUL]` and
   its `T=90` run unchanged for every key the player holds, and a held
   forward key is worth the drive (`lion::RIDE_FORWARD_BOOST_PX`), so the
   band is crossed at the record's own pace by the player instead of at the
   level's pace for him. AND THE END OF THE DRIVE TAKES THE DRIFT WITH IT:
   the flight state `[A_FLY_WUL]` carries `cap=(90,90)` under `F=(0,0)` and
   `G=0,0`, which is the record's letter for a ride no key asks — no thrust,
   no fall, and whatever forward speed it already had kept. So a ride the
   level had been driving sailed on at the level's 90 px/s for the whole band
   after its drive ended, and the view that follows the balloon ran at that
   pace with nothing touched at the controls: the picture changed not at all
   at the line. The next sentence of the same ask refused that (2026-12-08:
   "still camera auto scrolling after reach vulcanos with lava"), and
   `lion::ride_fly` clamps that forward drift to nothing for a ride in the
   player's hands with no horizontal key asked and no arena bringing it —
   AND IT ASKS THAT AXIS BY AXIS, of that axis's own keys, because the next
   word of the same ask found the other half of the same hole (2026-12-09:
   "i meaning when i stop pressing key baloon moves up and down after
   press"): one press is not a held key, and a ride the player has let go of
   stands on the axis he let go of — at the height he had climbed to, not
   drifting on to the ceiling. A held forward key leaving a vertical speed
   behind and a held UP leaving a forward one are the same thing, and the
   answer is the same line asked per axis. CITED, NOT DROPPED: `G=0,0` and
   those caps stand for every ride the LEVEL drives — its own sky outside the
   band — and they stand in the sense the record writes them on every sky:
   nothing in this engine makes an unheld balloon fall or sink; what is taken
   is the SPEED a released key left behind. And an arena
   keeps the drive until it has brought a ride to the beginning of the ground
   its own bird waits on, which is what still lands him at that crown. This
   ends motion, not control: the same key that was worth the drive is worth
   the drive plus the boost. Pinned by
   `lion::tests::the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky`
   and, at the picture, `follow::tests::the_view_of_a_body_that_stands_in_a_sky_with_no_pace_stands_too`.
   A level that throws no lava drives its whole sky, as it always did; a band
   with no crown on one side is bounded at that ground's own edge there; and
   a band whose east line stands no farther east than its own west line —
   one machine — hands its sky to the player and never takes it back, which
   is the same sky as a band that runs to the level's edge.
 * **what the band hands over is WHO HOLDS THE KEYS, never WHICH ride it
   is**: the ride stays the one the LEVEL opened in its own sky for its whole
   life, and `lion::Lion::ride_is_the_levels_own` answers that — it is the
   flag `open_ride_in_air` raises and `call_balloon` never does, the same one
   the arena's claim already reads. `Lion::ride_driven` answers whether the
   level's `[A_RIGHT_WUL]` is running THIS tick, and inside the band it is
   not; reading a ride's identity off it made the balloon meet treat the
   level's drive as one a crown had called in that stretch alone, and a
   health balloon set the lion down between the erupting volcanoes (the user,
   2026-12-09: "when i want to get baloon between erupting vulcanos lion go
   out from baloon", "i pressing key down to fly in direction of healt
   restore baloon, and after that lion go out"). The law and its pin are
   docs/gameplay-mechanics.md §WHICH RIDE A BALLOON MAY END IS WHICH RIDE IT
   IS, and the same flag stands at the arena, which claims the level's ride
   and no other.
 * **the view that follows him inside that stretch gives no ground back**:
   the frame loop asks the ride's own reading — `Lion::stands_in_his_levels_lava`,
   the same two lines once, so the picture and the balloon cannot disagree
   about where the band is — and names `follow::FollowCam::keep_his_ground`
   with the answer; while it holds, the view's left edge may stand still or run
   east and never runs west — the picture does not slide back over ground the
   ride has already crossed (the user, 2026-12-08, of exactly that segment:
   "control with camera following (without auto moving) should start on
   begining of vulcano with erupting lava (where is crown checkpoint) …
   camera that following character shouldnt allow move camera back"). Named,
   never general: a view that is not told follows both ways, which is what
   every level's foot work does, and both halves are pinned by
   `follow::tests::a_view_that_holds_its_ground_never_runs_west`. The west face
   that same view owes the body it frames is the face of the map it may not walk
   out through — docs/engine-conventions.md §THE PICTURE'S LEFT EDGE IS A FACE OF
   THE MAP WHERE ITS VIEW GIVES NO GROUND BACK.
 * **the drive ends where the arena's claim arms**: `Lion::ride_drive`
   says `None` once the arena holds the ride — which is the moment the
   ride flies over his plate, i.e. at the plate's WEST END (RAN.01:
   14 450), the same line the ride is held at from behind — so the
   level's pace stops being the picture's and the picture follows the
   balloon from there: the thirteenth word's camera. It is asked a few
   body-widths before the set-down line below, and deliberately so:
   between the two lines the balloon is the player's alone — its own
   forward state carries it to the set-down line, and the picture never
   runs ahead of it again;
 * **his feet on the plate** is what raises the bird. The plate at his
   feet, within a body's own settling band, with his feet on the ground
   (`Lion::stands_on_his_plate`) — not the balloon over it: the set-down
   chain this level authored runs 46 × 400 ms of rows, 18.4 s at their face
   value, and a stage that waited for those rows would wait that long. It
   does not wait for them: his feet are on the plate at the END of the
   chain, and the chain's own end stands him on the ground the arena
   states, above. Two things the forty-first word, 2026-12-09,
   asks of that wait — "at begining of boss fight animation of lion that
   leaving baloon jest to slow". ONE: those rows are stated at
   `rows::TIME_FEED_SCALE`, the ÷4 every other authored state whose length
   its own physics decide is stated at (§Row grammar: `.MOV` numbers,
   mirroring, and the row clock), and its picture plays at that same one
   clock — the ladder is 4.6 s and not 18.4 s, and the state and its art
   still end on one tick. TWO: the chain still does not hold him: the first
   verb the player asks ends it
   (`step_ride`'s `Ride::GettingOff` → the stand, the same end state the
   rows reach). A VERB HE ASKS, not a key that happens to be down: the ride
   is brought to its arena under a key that carried it there, so a key that
   was already down when its own word was raised asks nothing new at the
   set-down — and `lion::keys_verb` is the mask this reading compares, tick
   against the one before. That word wants this ladder SEEN; the sixteenth
   word wanted the wait SHORT. Both readings stand, and the two belong
   together — the sixteenth word said why:
   "lion before boss to slow going out of balloon so boss start to throw
   pocisk before lion is on ground" (2026-12-08): with the stage raised at
   his feet and 15 s of getting-off art still to run, the bird's first body
   reached a lion who had no way to answer it. CITED, NOT DROPPED: those
   rows still run their length for a player who lets them, and the stage
   still waits for his feet and not for his balloon. Pinned by
   `his_own_keys_answer_the_set_down_the_bird_waits_for_his_feet_on` and by
   the clock half of
   `the_set_down_at_his_arena_holds_the_balloon_at_its_levels_own_mooring`;
   neither door raises a word of this engine's: both raise the rest state's
   OWN `K_GEN1`, the edge his record already writes;
 * **its two ends are the line his circle does not cross**, below, and
   the two ends his WALK is held to while his stage runs (the thirtieth
   word, 2026-12-08: "movement area left and right should be limited
   during boss fight"). The sixteenth word's reading already named those
   ends as the arena's limits — "only limiting moving area" — but it
   reached the level's ground, not the lion's body: the balloon has held
   itself there since the thirteenth, and a lion on foot still walked off
   the edge the picture had stopped at. `lion::Arena` now carries its east
   end as well as its west, and `Lion::held_to_his_arena` holds his body to
   `[west + BODY_HALF, east − BODY_HALF]` while the arena is under his
   feet: the ends answer his walk as standing faces answer any other, with
   the speed taken to zero at the line and no pose asked — these are not
   the level's wall records, so no `AC_BLOK` stands here. When the stage
   ends the arena is no longer told, and the level's ground runs its own
   life again. (Pinned by `lion::tests::the_arena_holds_his_walk_to_the_-
   two_ends_of_its_own_plate`.)

CITED, NOT DROPPED: the twelfth word's law read the arena as a distance
— a ride set down wherever its ground rose within `boss_stop_px` of a
waiting bird, a lion on foot within `boss_arena_px` west of one — and
measured, that set the lion down at (14 700,339), 168 px east of the
beginning of the plate, with the picture still running on the level's
pace behind him. Both distances are still the *question* (they decide
which bird a lion or a ride is at, and are the line the level's crown is
staged by); what moved is that the ANSWER is the plate's own geometry.
The reach that STARTS his machine is not also the reach that ends it —
the rise his record authored gets its rows — and a lion who wants to END
it walks into him again, which is `Creature::reached_by` raising the same
word. On his plate the level's ground also refuses him a hop: the same
arena says so to `step_jump`, because a stage fought on one flat plate
with no gap on it is not a stage of stone-hops (the thirteenth word's
"lion shouldnt jump on the ground"; ZARIA's hops and their goldens are
untouched — the refusal is the arena's, not the ground's). THE SAME REFUSAL
TAKES THE LOOK KEYS: on that ground his up/down ask no pose either — the
stage reads what his body DOES, not which way he tilts it, no rope grips that
ground to climb, and the camera there is the arena's, held; one condition,
`stands_on_the_levels_arena`, with the hop's. (The user, 2026-12-10, at the
same stage: "lion during boss fight shouldnt have possibility of jump and
looking up and down"; pinned by `lion::tests::the_arena_of_the_levels_own_-
bird_takes_his_look_keys_too`.) (Pinned by
`terrain::tests::the_plate_the_levels_own_bird_waits_on_names_where_the_-
ride_is_set_down`, `lion::tests::the_arena_takes_the_ride_to_the_beginning_-
of_its_own_ground` and `lion::tests::the_arena_of_the_levels_own_bird_-
refuses_him_a_hop`.)

THE GAPS HIS LEAF LEAVES ARE STATED BY NAME. `SEP_RAN`'s leaf states no
length for the stage (his only `time=` is the 150 ms of the leaving states,
shorter than their own rows), no interval for his bodies, and no word for
who raises `K_GEN2`. Those three are the engine's and each is a named
property, not a number in an `if`: `boss_fight_seconds` (the answer to
"after a while, it should stop" — at its end the engine raises the bird's
own leaving word), `boss_bomb_seconds` (the burst of the body he last let
go raises `K_GEN2`, `thrown::step_throws` cites it there; 4.0 s was
measured carrying him 600 px west of his own arena, which is why it is
2.0), `boss_stop_px` and `boss_arena_px` (the *question* of which bird a
ride or a foot-bird is at: 350 px is how far ahead of the balloon a bird
may stand and still be the one asked, and 600 px — the width `ran.blk`
paints there, the crown standing 280 px west of him inside it — is the
line on foot and the line the level's crown is staged by; neither is the
ARENA, which is the plate, above), and `BOSS_FLIGHT_LIFT_PX` (225 px above
the ground his stage is fought over: the record states no height for the
stage, and the line is the one the player drew at the top of this arena —
§THE LINE HE HOLDS AND THE GROUND HE HOLDS IT OVER ARE STATED above).
Those five are properties in `config/game.ron` as the code's own
defaults, regenerated and
pinned by `tunables::the_shipped_files_are_the_codes_own_numbers`. A body the bird
lets go of is DROPPED, not thrown: `ThrowRecord::own_force` reads the
force his flight state states (`G=0,65`, and his `POCISK` row carries no
launch numbers at all), and `Thrown::dropped` flies it under THAT, not
under world gravity — 2.7 s from the flight line to the arena's floor
(2.15 s was the same body falling from his seat's own line, before the
flight line was raised), and its price is his
authored `damage=20`. (Pinned by
`thrown::tests::a_body_the_levels_own_bird_lets_go_of_falls_under_its_own_record`.)

A BIRD THAT HAS FLOWN OUT OF THE PICTURE HAS ENDED ITS STAGE. His leaving
states end with `AC_TIME → A_DEAD` at 150 ms, a time shorter than their
own rows, and the tenth word's law is that every animal of a level is in
its picture (`Creature::in_the_picture` answers `true` — no animal is held
out of the level it was placed in). So the record's edge is answered where
the level has an edge that can answer it: at the picture's own borders,
`Creature::stands_in_the_view(view_left, view_right)` with `view_right =
camera.left + camera.view_width` (`f32::MAX` where no camera runs), asked
from the creature loop (`crate::bird_plate::say_a_bird_that_has_flown_out`) — the body
is asked nothing else, and its stage being over is what
`mark_fight_gone` records. A run that never had the bird at all
(`--no-creatures`) says that on its own line instead.

A STAGE WAITS FOR THE LION, NOT FOR A CLOCK HE IS NOT STANDING IN: A
LIFE SPENT MID-STAGE PUTS THE STAGE BACK TO ITS FIRST SECOND (the user's
word at this same boss, 2026-12-10: "fail during boss fight should reset
timer of waiting to boss fly away"). `boss_fight_seconds` is the player's
UNBROKEN try — his engine counts it from the frame the bird's rising
begins, and this repository's own anchors priced what the clock ignores:
a lion carried back to a checkpoint with the bird still circling was met
by a stage already two-thirds spent, flying out seconds into the new
life and ending a fight he never fought. So the life law
(`lose_a_life`, asked the same way for the pit and for the emptied energy
— since the word of 2026-12-11 about the one health there is one emptied
energy, on foot or in the air) now asks every body of the level: a bird whose leaf
writes a stage and whose machine runs stands down to the stone his level
seated him on — his machine back to `fight_waits`, his body back to that
post, its speeds zeroed (`Creature::stand_down_to_his_stone`) — and the
new life's ride-stop or walk raises the rest state's own `K_GEN1` again,
exactly as at the first attempt. CITED, NOT DROPPED: a bird already in
his LEAVING states is not called back — that stage finished on its own
terms and the part it pays was paid (the thirty-first word), and no lost
life takes a won stage back; the record's states, edges, and the 150 ms
of its leaving are untouched, and no new number is added — the clock is
the same `boss_fight_seconds`, only wound with the lion. (Pinned by
`creatures::tests::a_life_spent_mid_stage_starts_the_birds_clock_again`,
asked of the record's own length — half a stage paid, then the WHOLE one
still standing after the restart — and carried end to end by the
`ran-01-ride` recipe, whose keys fail the stage at energy 0 and play the
second one out.)

THE ARENA'S CROWN STANDS WHERE THE LEVEL STOOD IT, AND ITS STAGE'S END
PAYS ITS PRIZE. A `KORONA` that stands inside `boss_arena_px` of a bird
whose leaf writes a stage carries a `Crown::waits_for` (`entities::
level_crowns`, `entities::stage_the_bird_waits_on`), and since the
thirty-first word (2026-12-08) that pairing says TWO things and hides
nothing: the place the ride is set down at is that crown's own place
(`entities::stage_crown_across`, above), and the stage's END — the bird in
his own leaving states, his `A_ODLOT` rows carrying him out of the picture
after the player has taken his bodies for `boss_fight_seconds` — is what
restores a part of the level's crown. CITED, NOT DROPPED: the eleventh
word ("after a while, it should stop, and a crown animation should appear")
was read as holding the placement out of the level until its stage ended,
through `world::hidden_objects` — and that made the level's own checkpoint
unreachable for the whole fight it is the checkpoint FOR. The same word's
other half is what the stage's end answers, in the picture the fourteenth
word asked: "when boss fly out should appears crown but hud element, it
should appears after boss fight", the level's own cooked `hud/korona.png`
pasted — `present::hud_sprites` already stands that belt part at the middle
of the view and blinks the part just won, and asking it for one is what a
stage's end now does (`combat::answer_the_crowns`, paid once per stage).
While the stage waits or runs the meet asks no ride: the fight holds the
ground, and a chain opened at the set-down would carry him off the plate
before his bird ever rose; the moment the stage has ended the SAME meet is
the level's own ask again — the walk to his crown, and from it the walk to
his balloon, the inflation, the flight on (`Lion::call_balloon`, the cycle
his states write, roadmap §ON FILM RAN.01 Q2). The part paid is not itself
an ask: a chain standing open from the stage's end would take him aboard
from any ground in the level at any later moment, and the walk to his
crown is the walk the word describes. "boss fight mehanic is simpy, lion
must avoids bombs by some time and boss fly out" (2026-12-08) is that
machine as the player names it, and it is the authored one: nothing here
asks a kill. Its `A_TWIST` rows, its checkpoint mark and the lion's
`A_MA_KORONE` answer are untouched — the chain that walks him back to his
balloon and takes him up again is the chain RAN.01 always wrote. A crown
that waits on nobody is exactly what it always was: it turns, it marks its
checkpoint, nothing is counted; there the level's word stays the only ask
(ZARIA.02's crocodile writes `AC_SHOW_CROWN` on the first row of its
`[A_DEAD]`). (Pinned by `entities::tests::the_crown_in_the_arena_of_the_-
levels_own_bird_stages_his_prize`, `combat::tests::the_stage_of_the_levels_-
own_bird_pays_the_part_the_interface_shows`, and
`combat::tests::the_crown_a_stage_waits_on_marks_its_spot_and_pays_nothing`.)

WHAT THE BOSS STILL DOES NOT DO. He is in the level, he runs his stage and
his bodies cost what his record says; he still writes no `A_ATAK`, no
`scope=` and no `attack_dist=`, and the meet on foot pays only animals
whose own states answer being met with death (`Creature::dies_when_met`),
so walking into a seated bird still costs nothing and he does not die when
walked into. His egg (`POCISK,jajo.ani,jajo.mov` — his own art resolves
now and the bundle draws its two pictures) is dropped as his flight states
state, but nothing asks HIM to throw it; his authored `time=50` and the
platform the level says falls when the lion leaves are open work, roadmap
Pass E. The stage's length, its bomb interval and where the ride is set
down are the engine's five named numbers above and stay window-questions
of feel: `scripts/recipes/ran-01.sh` says so in its feel line.

THE END STAGE'S GROUND IS THE LEVEL'S OWN, AND THE PAINTED LAYER LAYS NO
GROUND ANYWHERE. An earlier reading of the same words laid the picture's
tops as walking ground east of that line — 1 926 fragments of cone flank,
and a lion strolling the whole of the level's art. That was wrong and is
superseded: `PaintedGround` carries `end_stage` (a line, for the load's
log) and `for_a_ride` (faces, asked of a ride only) and lays no
`GroundLine` for anybody. What the level's `ran.plt` records east of
x=25 600 are — 17 lines, two of them 500 px of authored plate — is the
arena; the lion stands there because the level drew a floor there, not
because its wallpaper has edges. (Pinned by
`layer_art::tests::the_painted_layer_lays_no_ground_for_a_lion_anywhere`.)

THE MEET ON FOOT IS THE SAME MEET. An animal whose own states answer being
met with its death is ended by the lion's body coming into it exactly as
it is ended by the whole balloon: one rule, one event, walking or riding
(`answer_the_meets_on_foot`), and paid on the same window and the same
budget every other blow spends (`answer_blow`), so the animal's own
gesture is never a second price for one meeting. What ends the animal is
read from ITS record (`Creature::dies_when_met`), never from a kind list.

A LEVEL'S GAS IS DRAWN OVER WHAT IT COVERS. The `dym` pictures are not
behind the figure they hide — they are what the air there IS, so a balloon
that flies into a plume is seen inside it. The draw order is the level's
art, the figure, the gas, then the interface, which is never behind
anything (`present::gas_sprites`). The element word is the discriminator,
and the gas asks no body anywhere. (Pinned by the element counts in
`combat::tests::the_levels_volcanoes_are_faces_while_quiet_and_lava_while_they_erupt`.)

## Palms are platforms, and physics boxes mirror with the art

Palms (`PALMA`) are plain platforms, exactly as the original authored them: each placement carries
a `1 x,y;x,y` collision line — its crown surface — which the cook resolves to world coordinates
(`PlacedObject::collision`) and the level bakes as one-way terrain (`palm_platforms`). ALL
authored crowns hold the lion: they are the pond route itself (549 rock → 475 → 380 → 320). This
is also why the lion's full jump has a designed apex of ~113 px: the authored crown rises are
+95 px, and the physics must clear its own level (see the `lion` module docs). Palms are NOT
climbables — the original's `A_PALMA` lion state is an action-button interaction, a different
mechanic, in [gameplay mechanics](gameplay-mechanics.md). The sway is edge-triggered: real body
contact with the art box starts exactly one sway cycle (`Gadget::contact`); standing on a crown
never re-arms it.

Physics boxes follow the renderer exactly, mirroring included: a flipped frame draws at
`pos + anchor - width .. pos + anchor` (`frame_box`). The level's palms are mostly the mirrored
`palml` variant — ignoring the flip leaves their physics one frame-width (~94 px) away from the
art, and the palms "never react".

## The level's machinery is a module apart from its set pieces

The level's own machinery (the lake, its waterfalls, the boulders on its head) is a separate
module (`mechanics`) from the gated set pieces (`gadgets`): these are the objects whose script
says *when to change state* instead of *what the lion touches*. ZARIA.01 writes it out. `WODA`
runs `wod.mov` (`A_RUN` → `A_RUN_AF` at `K_GEN1` — the same pool drawn by a second sheet). Its
three waterfalls are GROUP HEADER lines (`ZWODOSPD,992,610,wodospad.grp`) whose members are the
column (`STRUMIEN`), the crest over its head (`SPLYW`) and the splash at its foot (`PIANA`), at
offsets from the header. The cook expands ANY `<TOKEN>,x,y,<stem>.grp` header and keeps the
parameters written after the coordinates verbatim (`PlacedObject::group` / `::params`), and the
game gathers a waterfall by the header that placed it.

Each `KAMIEN` placement carries one more number — `…,1360,250,1308` — and `A_GO`'s exit is
literally `A_STAND(x)`: that number is where the boulder is authored to stop, and all three land
in the three stream columns. `A_GO` is `BY_X`, so a boulder is NOT a body in flight: its x is the
walk law and `CHECK_LN` is the level's rock under its feet. The route is the level's own
polylines — over the ridges between the falls, into the notch in front of one — the roll frames
are fed by the distance, and a placement's authored y is only where it is DROPPED from, so all
three wait ON the ground.

Standing is authored `SOLID` — the word is written on `[A_STAND]` ALONE (`KAMIEN1.MOV`:
`control=BY_X|CHECK_LN|CHECK_ANI|CHECK_LEW|SOLID`; `[A_STOP]` and `[A_GO]` carry none) — so a
seated boulder becomes one-way terrain, at the height of the stone AS DRAWN. Those sheets pack
one stone in eight poses of different sizes (`kamien_k1` runs 48..58 px tall), and the top the
lion stands on is the box of the frame its `A_STAND` state draws (`Boulder::standing_box`) — not
the tallest pose of its roll, which left him standing on 6..14 px of air above the stone.
`SOLID` is not only a surface UNDER him either: in the original it pushes a body out of its SIDES
as well as holding it up (`ll_level.c::FUN_00053ae0` — "SOLID alone displaces B by the
penetration r horizontally, message {1, r, 0}", and "a push UP (dy < 0) is standing on the
object"). So the stone that comes to rest also presents the two FACES of its body over the band
from its drawn top down to its feet (`Boulder::side_walls`), put into the terrain in the same
pass that makes its top ground. A stone standing in front of the lion IS in his way: walking
along the top of one toward the next is stopped at its face instead of walking through the rock
he can see. Faces start AT the top, so standing on a stone he is not inside its own band, and
walks across it and off its edge. And only the seated state carries the word: a waiting stone and
a rolling one present nothing, exactly as the original's solidity follows the CURRENT state.

Two readings are the engine's, named as such in the module docs: *cutting a fall* (a boulder
seated across its column) and *the supply being cut* (every fall closed, which answers the lake's
own edge). Nothing in the shipped data says what answers the boulders' `WAIT K_GEN1` — that is
the lion using the stick (`X`), and its game law is in
[gameplay mechanics](gameplay-mechanics.md). The press answers ONE stone: the one whose own step
the lion stands at, within a stick's length and on the side it rolls away from
(`Boulder::pry_reach`) — the level's three sit on three steps, so one station never moves more
than the stone it is at. The work itself is the level's own animation: `A_KAMIEN`'s 14 rows of
the `stone` sheet, played once across exactly the ticks the physics give the gesture, the stone
released at the row its own art stops drawing it.

The walls that stand in the lion's way are the level's own, not the engine's: its LEVELDES says
`blokady=zar.blk`, and that block of ETAPY carries six records — the world's two faces, one
inside the third fall's column from 28 px UNDER its crest down to the bank shelf under it, and
three at the cliff top behind the boulder stations, each covering only the band of its own step
(which is what makes the cliff top a route and not a wall). `ll_cook` copies them verbatim into
`manifest.walls` and the game adds them to `Terrain` at load; the faces of a stone that comes to
rest during play join them, same query (see `Boulder::side_walls` above). The original asks them
of every mover's box on every step (`ll_block_hit` over the box the frame is DRAWN at; the first
record that answers telescopes the body flush to its face) and its lion answers `AC_BLOK` by
walking against it (`A_ZABLOK(x)=AC_BLOK`): stopping at the face is that state's settled end,
and the walk-in-place pose is not done yet. Named difference: this engine refuses the CROSSING
and sets the body flush at the face; it does not push out a body that is ALREADY inside one,
which in the level's own geometry happens only where a lion is standing at a station the stone
has just rolled out of.

## A running fall draws its whole group, and the water keeps what it held

A fall that runs draws all three of its members moving. Its column is one tall strip with NO
frames — what the group gives it instead is `offset=5`/`speed=6`, whose meaning the shipped data
does not say — so its water is the strip's OWN pattern run down the column and started again,
inside the column's own box: never a gap at the head, never an overshoot past the pool. The
column is built from the strip's own chevron repeat (27 px, measured from the art) tiled end to
end, so the joins carry on in step rather than throwing the chevrons a whole repeat out of phase
— a 349 px strip is NOT a whole number of those repeats (12×27+25) — and rotating the strip
instead leaves a horizontal line running down the fall. Its speed is the group's own `speed=6`
read as pattern repeats a second (~160 px/s); the reference footage runs faster, which reads as a
torrent on screen, so the rate is a tuned value and `--water-speed` sets it from the command
line. The crest and the splash play the row lists they already carry; a closed fall draws none of
its three.

What the level placed inside its water is not there while that water runs: the two `RYBA` in the
pool and the `PAJAK` at the foot of the falls wait (`Supply::lives_in_the_water`) and come out
when the supply is cut — and so do the two `BAL` balloons that hang in that same water, (1270,460)
in a fall's column and (990,608) at the near edge of the lake. One predicate and one release for
all of it: `split_in_the_water` and `lake_answers_what_it_held`. That last part is the engine's
reading too: no creature script of this level waits on a switch.

## Going into the water is the lion's own script, not the level's

Seven of the lion's states (`A_WALK`, `A_JUMP`, `A_JUMP_S`, `A_PRE_JUMP`, `A_FALL_DOWN`,
`A_TURN`, `A_DRAP`) all raise `A_WPAD(1)=AC_ONAIR,AC_DRECT` — the ground query FAILING and the
body inside the level's region box — and the reference build's reading of that raiser adds
`[asker+0xc6] > 0`: moving DOWN. ZARIA.01 writes exactly one such box, `DRECT,988,645;1340,750`
in `ANI2.DES` (carried verbatim as `manifest.regions`; the shipped set has 25 region lines and
only this one is acted on), so the game offers it to the lion like a climbable is — and a level
that writes no `DRECT` has no water.

`A_WPAD` is `seq=wet`, `A_WYJSCIE` is `seq=dry`, and each is played once across exactly the
ticks its rows give it, at the same ÷4 row scale as the climb and the stone gesture (0.5 s,
2.4 s). Both are `F=0,0 G=0,0` with their rows under `lock`, so the platformer is simply not
running in the water: the body holds where the trigger found it, nothing is thrown, and each
state ends only at its own length (`AC_BREAK_NEXT`) — the last handing to `A_DRAP`, which is
what this engine already draws as the ordinary ground state. The pool is roofed by its own bank
shelf and floored by the stones at x 1115..1183, so a falling body only reaches the box where the
level has no floor: the near side, and past the stones.

Two ENGINE READINGS, named: the box is tested against the MIDDLE of the lion's own body band,
because the feet — the anchor the ground query and the sprite use — put the box's top at y=645
above the stones it must be possible to stand on, topped at 655..662, and the head never reaches
645 at all; and the exit's `pos 1020,692` has no ground under it — the level's bank line ends at
(984,686), 36 px away — so he is set down on the nearest authored ground within 40 px, which is
where the state's own art of hauling himself out puts him. Direction belongs to the states:
`A_WPAD` writes no direction and keeps the one of the fall; `A_WYJSCIE` writes `ldir` and turns
him left.

One sheet is the exception to the way the lion's art is drawn: `dry` (the way out) puts his
muzzle on the LEFT of its frames while `walk`, `idle`, `jump`, `climb`, `look_up`, `stone` and
`wet` all put it on the right, so `dry` alone flips the other way round. And the `.MOV` row
signs are no guide to it: `A_KAMIEN` writes every row negative from a right-facing sheet, while
`A_WYJSCIE`'s negative rows and `A_WPAD`'s positive ones come from sheets facing opposite ways.

## A waterfall that still runs is the same water

ZARIA.01 places three `wodospad` columns — x 1077..1127, 1175..1225, 1275..1325 — pouring from
crests at y≈302..312 into that one pool, and its region box begins at the pool's bottom: as
written, a body that steps off one of those heads falls 300 px through falling water and is only
taken into the water at the end of it. So every fall that still runs also offers its own column,
from its crest down to the surface of the pool it falls into, to the same test — the same
`AC_ONAIR,AC_DRECT`, the same `A_WPAD` rows, the same `A_WYJSCIE` with its `pos` and its turn. A
fall whose stone has been planted offers nothing, since nothing is falling there.

Two things follow, and both are named in `lion.rs`. The column's box starts a WHOLE body band
above its crest: the point a region is tested against is the middle of the lion's body, and the
level's own ground under its falls is not consistent — the first fall's head is AT its crest
(both y=312), the second's is 2..3 px under it (312 / 314..315), and the third's is 11 px under
it (302 / 313). A box drawn at the crest, or lifted by only half a band, takes the lion off one
fall and nothing on the other two, which catch his feet a whole step before his middle reaches
the water; a full band is the smallest lift on which no body can reach that ground without having
entered the water first. And a body taken in there goes DOWN with that column's water, at the
rate that column's art scrolls, to the pool's surface: the two states put no force on the body at
all (`F=0,0 G=0,0`, their rows under `lock`) and the level never meant them to run in mid-air —
its box is under the water line. The way out is then the level's own and unchanged.

What that lift would cost is the level's top walk — a box a whole band above a crest would eat
every leap across the falls too — so the two boxes are asked differently (`Water::region_at`,
`Water::column_at`). The level's own region keeps its states' gate exactly: the ground query
failing and the body moving down. A column does not, because a column is water and not a
surface: it takes what DROPS into it — straight down its middle, over the lip of its head — and
it takes what would REST in it, which is the only place in the level where its ground and its
falling water are the same place. Standing in the water of a fall that runs is not offered: the
rock BESIDE its water (the head runs 1261..1338, the column only 1275..1325) is stood on and
walked along, and once the stone is planted the whole head is. The one body a column leaves
alone is one in the arc of a jump (`Lion::in_jump`) — that split is the engine's, and the level
never asks for it: its own region is only the pool, and the one wall it puts in a fall's column
(`1299,341,118`) starts 28 px below the third crest, so at the crest the original walks and
jumps across dry water. Walking off a head is the way in; a hop goes over it.

## The water that IS the level: a medium read whole from the lion's own states

Two of the two water laws above are about PLACES — a box, a column, a cost. ENA.03 is the
third kind (the owner's word, the v0.4 order 2026-12-12, and the §CENSUS answer 4): its
whole world is water and the level authors no `DRECT` at all. There the water is not a
place the platformer interrupts; it is the medium the platformer runs in, and the gait in
it is again the lion's own script: six states of his `LEW.MOV` — `A_SWIM`, `A_SWIM_WB`,
`A_UP`, `A_DOWN`, `A_TO_SWIM`, `A_HIT` — written as one FAMILY and read whole or not at
all by `lion::load_swim_medium`, by the SHAPE of their records, never their names (the
ride chain's reading, applied to a gait): the gait answers `K_UP`/`K_DOWN` with two
steers, each steer answers its own release (`!K_UP`, `!K_DOWN`) back to the gait; the gait
hands `AC_BREAK_NEXT` to a second cycle of its own art and that cycle hands it back — an
open pair is not a family; one keyless, reaction-less state ends into the gait and IS the
way in; `AC_ENEMY_ATC` names the reaction. Measured over every staged bundle (2026-12-12,
pinned by `only_enas_lion_writes_a_water_that_is_the_whole_level`): ENA.03 is the only
lion whose states write this shape — ZARIA's answer nothing of it, and RAN's flight
answers the vertical pair but writes no art pair, which is why the flight is a ride and
stays read from its chain.

The medium owns every tick his feet are NOT on an authored floor — at a spawn, at a
crown's respawn, and at the press that leaves a bottom (`[A_IDLE(1)]=|K_JUMP,K_UP
→A_TO_SWIM`). No gravity owns a body in it: every row of every state of the family writes
`G=0,0`, and a body with no key pressed stays where the water left it. THE SWIMMER'S
TWO HANDS, THE OWNER'S CONTROL ORDER OF 2026-12-16 (docs/JOURNAL.md): **the direction
keys AIM, the swim key DRIVES.** A held direction key lands his facing on the tick of
the key (and the spin his reversal names) and asks the steer art — the family's two
steer states and their `!K_UP`/`!K_DOWN` releases ARE that picture — but it moves the
body only under the swim key (`lion::swim::gait_intent`); with the swim key let go he
holds his place and only the water's drag runs his speed down. Under the drive the aim
is read whole: a held side key runs that line, a purely VERTICAL aim runs its line
alone and never drifts to the side he happens to face, and the swim key with no
direction key asked means go the way he stands (`lion::swim::drive_side`). The drive
caps each axis on its own — the record's `cap: (10.0, 10.0)` shape, equal per axis, so
a diagonal is a diagonal — at magnitudes the ENGINE owns
(`swim_speed`/`swim_accel`/`swim_drag`): the records give the shape and no px/s, the same
grammar the ride's vertical boost cites its absence with. CITED, NOT DROPPED, twice: the
records make the four direction keys the gait's own steering — that IS the 1996 reading,
what the steer states were read as until this order — and the pair-ask of 2026-12-13
made the jump key mean UP through the whole medium; playability and consistency outrank
those readings (the AGENTS.md invariant) and the owner's own hand at the window asked
for this one. TWO PLACES STAND OUTSIDE THE ORDER, both named in `lion/swim.rs`. THE
SEABED: walking the ground and pushing off it are the ground's laws and the owner kept
them — the gait's laws begin where his feet left a floor, the ask off the bottom is
still the record's pair, with the one reading the order forces: a swim key held while
the vertical aim asks DOWN at the floor says stay, not the record's `|K_JUMP` press,
which asks the way up (`lion::swim::leaves_the_bottom`). THE SADDLE, by the order's
converse: **the mount is the drive** — `lion::ride::queries::step_mount` asks the
gait's drive flag for the seated pair, so at the saddle the vertical keys steer without
any swim key, exactly as they always did. The levels' own `blokady=` faces
stop the swimmer at their faces — the one wall law, asked of the same body band — and the
`sufity=` lines roof the water exactly as they roof the ride, the first line met going up.
Feet on an authored bottom END the gait and hand him to the ground law: that is the
family's own word, `A_SWIM=AC_DUP →A_STAND`. ENA.03 authors exactly one floor — its
seabed, the single ground line (1,560)→(7500,570) spanning the world end to end — so on
that level the gait ends at the bottom, he stands, and the press off it is the way in
again; the level's death line (1 074) stands under the seabed, unreachable except past
where the seabed is.

THREE CITED OVERRIDES, all the playability invariant and all named in `lion/swim.rs`:
`A_TURN` (`K_BKWD`, eight 100 ms rows — 0.8 s of turning before the other way may be
swum) is NOT run: the aim lands his facing on the tick of the key, as on the ground, and
the drive runs what he aims, so nothing waits 0.8 s to be answered — a turn-lockout in
a level whose passages are its hard part is what the invariant refuses. And `A_TO_SWIM` is a picture, never a lock: the body answers its keys
while the entry's rows run (the balloon ladder's precedent, the user 2026-12-08), and those
rows no longer run at their face value — the third override, the clock, is stated below,
just after the body law it had to be measured against.
`A_TURN` and its lockout stay refused for the body, cited — but its art is now READ, as
a picture only: see THE REVERSAL'S SPIN below (item 6 of the owner's list of 2026-12-14,
*it must not block* — the model's facing and the body still answer on the tick of the key).
The reaction is real — `action()` answers the hit state ahead of the gait — and the gait's
laws keep running under it with no intent asked; and the PICTURE asks it now too, over the
gait, while the mechanism's window runs (item 9 of that same list, *"should be added
animation of getting hit, getting hit mehanism should works like in zaria"* — the mechanism
already WAS one law for both media, `Lion::hit_from` untouched, and the drawing now matches
it: `lion::hit_playback` feeds the family's `A_HIT` at the family's one clock, pinned
side by side with the ground's by `lion::tests::a_blow_in_the_water_costs_graces_and_throws_exactly_as_one_on_the_ground`
and drawn by `a_blow_taken_in_the_water_draws_the_reaction_his_family_names`). And
`world.hit_timeline` takes the family's `A_HIT` when the `seq=hit` word answers
nothing: one reaction law, read by whichever word the level uses.

ONE STATE, ONE BODY — EVEN WHEN THE RECORDS GIVE IT TWO PICTURES. `[A_SWIM]` and
`[A_SWIM_WB]` are one gait's art pair: ENA writes equal `F`/`T`/`G` words on both
(`accel (50.0, 40.0)`, `cap (10.0, 10.0)`, `gravity (0.0, 0.0)`) and hands one to the other
with `AC_BREAK_NEXT` forever, which is why the state machine here runs them as one `Gliding`
whose `back` flag picks the picture only. Their CANVASES are not equal: the level spells
`0001` as 94×35 cells and `1001` as 94×66. The body the world meets IS the drawn frame's
cell inset (`present::lion_body`, the engine's reading of the original's shape boxes —
reference PR-139), so following the pair made him a 58 px tall box for one cycle of the
stroke and a 27 px one for the next: a body growing and shrinking as he paddles. Measured
2026-12-13, with this family counted at a half-second cycle instead of its rows' 9.6 s: the
accepted `ena-03-gaps` route changed at its first pike — a bite taken at (386,151) where
the anchor says (438,178) — and that run never reached the level's second half. So the gait
answers its OWN cell while either cycle draws (`lion::gait_body_sheet`), and the pair keeps
drawing, which is what the pair is for. THE SCOPE IS THE GAIT'S OWN CYCLE, AND IT INCLUDES
A WEAPON POSE DRAWN OVER IT: the answer is `None` unless the gait is the state running, so
the way in and the two steers ARE other states and are met as the frames they draw, and the
ride's states and the level's finish leg outrank the family exactly where the body is asked —
the order `Lion::running_sheet` already asks its families in. Scoping that answer to
`action()` instead — so a water pose, whose `action()` the pose owns while the gait raises it,
would answer its own frame — was measured the same sitting on the accepted `ena-03-ride`
route: the rblok at (2660,410) hit him while `A_FIRE_FWD` was drawn and the gait's taller
half was running underneath, because that is the sheet `running_sheet` reaches for.
CITED, NOT DROPPED: the frame-is-the-box law stands — the way in (`0005`, 58×59) and the two
steers (`0002` 96×35, `0003` 90×33) are met as the frames they draw —
and this is the same line the balloon's body already draws: the drawn frame "carries the
envelope, the rope and the ladder too, and none of those are anything the world can hit"
(the forty-third word, 2026-12-09). Pinned, with both cells' numbers and both states'
physics words read off the shipped bundle, by
`lion::tests::the_gait_presents_one_body_in_both_of_its_art_cycles`.

THE FAMILY RUNS AT TWO CLOCKS, AND THE SPLIT IS WHICH ONE A STATE'S LENGTH BELONGS TO —
the way in, the stand his feet are met with, the spin his reversal names and the blow taken
are ONE row list of their rows per state, and they run at this engine's gait clock,
`playback::Animator::WALK_CYCLE_SECONDS` (§Row grammar's tuned tempo, the one `[A_WALK]`
runs at), counted in the state machine at the same division `Tempo::Cycle` applies to the art
— one clock for that picture and that body, as the volcano's chain has one
(`lion::GAIT_CLOCK_SECONDS`, `lion::swim_playback`). The MOVING gait — `[A_SWIM]` and
`[A_SWIM_WB]`, and the two steers `[A_UP]`/`[A_DOWN]` — has no length its rows state: it
ends at a key, at the bottom, or at the next art cycle, never at its last row. Its picture
runs at the water's own tempo, `lion::SWIM_GAIT_CYCLE_SECONDS` (the property
swim_gait_cycle_seconds): one pass of the stroke in 1.2 s. CITED, NOT DROPPED — the law of
2026-12-13 that this narrows put every state of the family on the walk's clock, and its
reason for the STATES it named still holds and still runs them; what it never measured was
the RATE of a stroke, and 0.5 s across twelve paddling rows is 24 frames a second, a flutter
at the window (the owner's word at his own window, 2026-12-16, docs/JOURNAL.md). The number
is not a taste: this level's two stroke records each write twelve rows of 400 ms, and a state
whose length its physics decide is read at `rows::TIME_FEED_SCALE` — the class §Row grammar
and the two feeds names — which is exactly 100 ms a row and one pass of those rows in 1.2 s.
A stride and a stroke are one knob no more than his run speed and his swim speed are one
speed (`RUN_SPEED` and `SWIM_SPEED` stand apart for the same reason).
That is the RATE at which a state's rows are drawn; how long one of the gait's two art cycles STANDS
is the next paragraph's law, not this one's.
CITED, NOT DROPPED, and the record keeps its half: ENA spells the way in as eleven rows of
200–400 ms (2 700 ms) and each half of the stroke as twelve of 400 ms (4 800 ms), and read
at that face value the press off his seabed held the push-off pose for 2.7 s and one stroke
took 9.6 s — measured at the shipped bundle at 324 and 576 fixed-step ticks, and pinned
with its face-value numbers and its row counts beside the clock that answers them by
`lion::tests::the_way_in_and_the_gait_run_at_the_gaits_clock`. The row COUNTS still say
what each state is: all eleven push-off rows and all twelve stroke rows play, in their
order, and each state's picture ends with the state. What the clock refuses is the LENGTH
those milliseconds give a gait, and §Row grammar and the two feeds already names the class:
a state whose length its own physics decide is not read at the art clock. A gait's rows are
one stroke, and how often a body strokes is the medium's — `[A_WALK]`'s rows never say how
fast he walks either. The order that moved it is the owner's, at his own window on this
level (2026-12-13: "when lion walking on the bottom it is impossible to back to swim", and
asked what he meant, "switching between walking on the bottom and swimming should be
fluent"); the switch itself is pinned both ways by
`lion::tests::the_switch_between_the_bottom_and_the_gait_is_fluent`. And because the gait's
box stopped following the cycle being drawn (above), the clock moves no body: every golden
and every accepted route of the four accepted levels is bit-for-bit what it was — verified
the same day with only the clock changed and with only the body law changed.

THE GAIT DRAWS THE STATE IT IS; THE TWO ART CYCLES STAND THE LENGTH THEIR RECORDS HAND THEM
(2026-12-14, the owner's list, item 10: *"here is animation of swimming down"*, his picture
`assets_cooked/ena-03/sheets/1001.png`). The ask was settled at the records before any picture
moved, as that list ordered (*"is it the descend-gait, a bubble-trail variant, or a down-then-level
transition? Read the `.SEQ`/`.des` rows … do not infer from the picture's look"*), and the records
answer it in two halves:

* **The direction he takes is the art he draws, and the level's keyed states are what say it.**
  `[A_DOWN]` on `0003` IS the descend art — raised by `K_DOWN` at the gait, at BOTH of its art
  cycles and at the up-steer, released by `!K_DOWN` back to the gait at its first row — and
  `[A_UP]` on `0002` is the rise, keyed `K_UP` the same way. This half was already this engine's
  law; it is pinned again with the pair's art proven absent through a whole hand-off held under
  a direction key, by `lion::tests::a_direction_key_draws_the_state_it_names_and_holds_his_other_cycle_off_the_picture`.
* **`1001` is not a direction.** `[A_SWIM_WB]` writes a `K_FWD` self-line, `AC_BREAK_NEXT` from
  the gait and straight back, the same `F=50,40 T=10,10 G=0,0` words `[A_SWIM]` writes, and
  `sample=14` with `smpauto` on its first row — this level's bubble stream, `bombel1.wav`. It is
  the gait's ALTERNATE cycle of paddling with a bubble trail over it; no direction key and no
  velocity of the body asks it, and it stays one locomotion state's second picture — the body law
  above is what keeps its taller canvas from becoming his box.

WHAT MOVED IS THE LENGTH EACH CYCLE STANDS. Measured at this code and the shipped bundle the same
day: at one row list per gait clock the pair swapped every 60 ticks — twice a second, the level
stroke flickering into the bubble cycle and back — and that cycle is what the owner's picture
points at. The only edge either state writes for the change is its `AC_BREAK_NEXT` at the end of
its own rows, so that is where it happens: ENA's twelve rows of 400 ms each, 576 fixed-step ticks
a cycle, the same face-value count `rows::row_clock_ticks` states and `lion::ladder` reads the
chain's entry at. CITED, NOT DROPPED: the clock above, of 2026-12-13, stands for every one of the
things it was asked about — the rate every state's rows draw at, and the 2.7 s push-off and 4.3 s
stand it refused as waits — and its reason does not reach a hand-off between two art cycles of a
state that is already running: it answers no press and stops no body, and no number that moves him
comes from either side of it, because the two records write the SAME `F`/`T`/`G` pair (read off the
shipped bundle and asserted beside the pin,
`lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`). Two
consequences of that same edge, stated because they are what a player sees: the gait's `AC_TIME`
word — the idle chain's entry, one pass of its own rows — is the SAME tick as the first hand-off,
so idling opens the chain and it is swimming that shows the second cycle (`lion::ladder`); and a
state's own sound row, read below, lands with its art.

AND A ROW'S SOUND GOES WITH THE ART THAT STANDS (the same list's settled answer to its own
question, *"whether a state that is asked asks its `sound=` row (`combat::ask_the_rows_word`) or
why not"*): it does, and by the cycle that draws. `sample=14` on `[A_SWIM_WB]`'s header with
`smpauto` on its first row is asked on the tick that cycle takes the picture and nowhere else —
once each 4.8 s of swimming, which is the interval the record's own cycle states, not twice a
second as the old hand-off would have asked it. A wound, a spin, the chain or a tool pose over the
gait draws another state's art and asks THAT state's rows (`lion::fire`'s shot rows, `[A_HIT]`'s
own ask), never these. A row becomes a tick along the state's own row list — row `r` of `n` at
`cycle × r ÷ n` — which for row 0, the only row any lion state here names, is that cycle's first
tick, the same tick its art stands (`SwimMedium::cycle_asks`, `lion::swim::the_cycle_ask`,
`Lion::ask_his_cycles_row`; the pins are at
`lion::tests::his_bubble_cycle_asks_the_sound_his_own_row_names`). The play is the frame's, because
a `Lion` step owns no sound desk: the ask waits in `row_sound_ask` beside the bolt a fire pose
asked at its own row, and it is an EVENT ask — one voice per event, `sound.rs` and
docs/audio.md §Things ask at the row their own art plays at.

WHAT THIS DID NOT TOUCH, as the same list ordered it said (*"explicitly that the drawing change
does not re-derive or alter the locomotion numbers already read from those rows"*): the swim speed,
accel and drag are still the engine's numbers with the records' pairs cited in their headers
(`lion::SWIM_SPEED`, `lion::SWIM_ACCEL`, `lion::SWIM_DRAG`), the four keys' asks, the roofs and the
body cell are untouched, and no route's motion line moved — every anchor of all four accepted levels
checked byte-for-bit that day, positions, `sends a bolt from` and `hits the lion for` alike; this
level's two picture anchors did not move either, because both stand at frame 0, in the first cycle.
AND `A_TO_SWIM` IS NOT ASKED ON AN ENTRY FROM THE AIR: the way in is the record's own press off a
floor (`[A_IDLE(1)]=|K_JUMP,K_UP →A_TO_SWIM`); a body with no floor under it IS in the medium and
the gait owns it from that tick — at a spawn, a crown's respawn, the end of a stand — and no record
writes an entry from falling in, because no authored floor of this level has an edge to fall off
(the citation is carried in `lion::swim::step_swimming`). The scope is the family: only ENA.03's
lion writes it (`lion::tests::only_enas_lion_writes_a_water_that_is_the_whole_level`), and
ZARIA.01, ZARIA.02 and RAN.01 were asked nothing by any of it.

AND THE KEY THAT RAISES THE GAIT IS THE KEY THAT DRIVES IT — at the bottom through the
push-off, and from the first gait tick on, as the drive that needs no up-key: the way in
is spelled `|K_JUMP,K_UP`, either key, and that pair stays the ask AT THE BOTTOM — the
control order of 2026-12-16 narrowed it to that edge, and in the gait the swim key
drives alone (`lion::swim::leaves_the_bottom`, `lion::swim::gait_intent`). CITED, NOT
DROPPED, the reading that order superseded: on 2026-12-13 both keys were made the up-ask
through the WHOLE medium, one key one meaning, measured at the shipped bundle where a
jump key held at the seabed kept the lion in the push-off pose for its face-value 2.7 s
and moved him 0 px — that fault stays refused at the edge it belongs to. What the pin
now reads: the held pair off a bottom drives from the push-off's very first tick; after
the entry ends the held drive keeps running and the AIMED up key runs the steer; and a
drive with no aim lets the vertical line glide out to rest while the gait draws its own
picture (`lion::tests::the_key_that_raises_the_gait_drives_it`).

HIS FEET ON THE BOTTOM ARE ANSWERED BY THE STAND THAT WORD NAMES (2026-12-14, at the
owner's second word about this level: *"i dont see animation of 'landing' at the bottom"*).
`A_SWIM(1)=AC_DUP →A_STAND` does not only END the gait: it names a STATE, and the level draws
it — `0004`, eleven rows of art that begins folded and ends upright, measured at the sheet as
cells of 94×38 → 58×59 px, a body coming out of the gait into a stand. `load_swim_medium`
reads that record by the hand-off WORD, never the state's name (the gait writes it, and so do
`[A_SWIM_WB]` and `[A_DOWN]`, all three to the one state), and it is a HALF, not part of what
makes the family: a level whose gait writes no such word is stood at the bottom with no
performance, exactly as this engine did until the word was read. The six states that make the
family are unchanged; nothing here reaches a level that does not write the word, and measured
over the staged bundles ENA.03 is the only one that does.

IT IS A PICTURE AND ITS ROWS, NEVER A BODY LAW, and it is asked in both halves at once:
`present::lion_playback` feeds `[A_STAND]` at the gait clock and `Lion::running_sheet` draws
the same record, for the three ground poses the engine runs in that state's place — the stance
and the two looks, one of which is the key a player is HOLDING when he sinks. The body belongs
to the ground from the tick the word fires, and the record agrees with that: `[A_STAND]`
carries `gravity: (0,50)` and `cap: (10,10)` on every row, a state under the ground's laws,
not the water's — which is where the hand-off already put him. The walk, the blows and the
weapon poses are states with their own art and they outrank it, on the tick a key asks them,
with the performance still running: the owner's fluency word of 2026-12-13 stands, and a
landing is never what a press is made to wait for. CITED, NOT DROPPED: those eleven rows are
300–800 ms each, 4.3 s at face value — the family runs at ONE clock (the paragraph above),
and this is the family's own hand-off, the reverse of `[A_TO_SWIM]`, whose face value was
refused for the same reason. Pinned at the shipped bundle by
`lion::tests::the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names`
(the record, its clock, the picture asking it, the walk outranking it mid-performance, and one
pass with no more) and by
`present::tests::a_lion_arriving_at_the_bottom_of_a_water_level_draws_the_stand_his_word_names`
(the drawn cell IS one of `0004`'s and not one of `0017`'s, and a body the world can meet
while it plays). Measured at the picture: the same run at `--seed 0 --no-creatures --spawn
3000,400 --script "d2,i2"` draws the folded cell at step 233, the upright one at step 247, and
the held ground cell — which is the pose LEFT after those rows, §a lion's sheet is the word its
own state writes — from step 300.

The medium is locomotion, NOT a cost: nothing in it spends his energy. The `DRECT`
dive-cost law (TEN, once per plunge) stays exactly where the records put it — at pools
that author a `DRECT` — and must never be pulled into a medium that authors none (the v0.4
order, 2026-12-12). Air does not threaten here either: the census answer stands, and
KROPLA's swell is painted ambience — what meets a body from that family is only the drop a
generator releases, priced at its picture and holding nobody (2026-12-15,
docs/gameplay-mechanics.md §The ceiling drips at seven points). The picture follows the states: every state of the
family draws its own rows at the one gait clock its state machine counts them at (above) —
and ENA spells every sheet as a number, so the state that runs IS the picture
(`Lion::running_sheet`, and `lion_sheet_name`
answers `""` for the family as it does for the ride's states).

THE REVERSAL'S SPIN IS A STATE OF THE PICTURE, NOT OF THE BODY (the owner's list of
2026-12-14, item 6 — *"turning left and right animation is not used, should be"*, his
picture `0011`, the spin drawn end to end). A gait that names one — ENA.03 writes
`K_BKWD → A_TURN` at BOTH halves of its art pair, eight rows of 100 ms — is asked it: the
spin draws over the gait at the family's one clock, once through its own rows, and ends
there with no key asked to end it. WHAT THE RECORD WOULD HAVE DONE, CITED NOT DROPPED:
`A_TURN` carries `accel (50,20)`, `cap (10,10)` and face-value 0.8 s of standing still
before the swimmer may go the other way, and the engine refused that lockout by the named
invariant on 2026-12-12; the owner settled it further the same week — *"it must not block"*
— so the model's facing, the speed, the position and the body box land on the tick of the
key exactly as this engine has always run them, and ONLY the drawn side runs the art's
rows: `Lion::picture_facing` answers the old side for the spin's first half and the new
side from its middle, because the shipped sheet says so — measured at it on 2026-12-14,
frame 0 IS the gait's pre-turn stance (IoU 0.48 against its frames) while the later rows
read on the far side. The spin is a picture over the gait in every other way too: same
standing as a weapon pose and the bored chain — the action, the cell and every physics tick
stay the gait's (`lion::swim::step_turn_spin`, `Lion::turn_playback` fed at
`swim_playback`'s head). It is asked once per reversal — a fresh reversal mid-spin is a
fresh ask, a key merely held asks none — and what ends it is its own rows or the states
the records themselves raise off those rows: a wound (`AC_ENEMY_ATC`), any state of the
family that is not the gait, a tool pose (`K_FIRE,K_F1`), a mount. THE SCOPE IS THE EDGE
ITSELF: ZARIA's levels spell an `A_TURN` off their WALK — that is the ground's machine and
its own, and its anchors did not move a line — and RAN.01 spells none. Pinned at the
shipped bundle by the four tests named at `lion/tests.rs`
(`the_water_gait_that_names_a_turn_state_loads_it_as_the_record_writes_it` and its three),
which also prove the two bodies — with the spin named and with it removed — agree to the
bit through the whole spin.

## The corridor that CARRIES him: the water a level's own lane blocks make

§The water that IS the level above says what a body asks of itself in this
medium: the aim on the direction keys, the drive on the swim key, the caps
per axis, the glide when nothing is held. That is the level's FIRST stage —
its teaching water — and the owner's word at ENA.03's second stage,
2026-12-16 (docs/JOURNAL.md), asked for something the records do not hold:
**that stretch moves him of itself, and faster than the first stage moves
him.** So this engine states a current as its own number and bounds it by
the level's own placements, both of which is what the invariant asks of an
invention — the law's why here, the magnitude as a named property, the
band measured from records and never typed.

THE BAND IS MEASURED, NOT AUTHORED (`level_build::corridor_current`, read
at the load by `read_the_levels_corridor` and installed on the body beside
the medium, `Lion::set_his_levels_current`): a level's lane blocks
(`RBLOK`) make its passage end to end — the carry begins at the corridor's
FIRST lane block, its MOUTH, and ends at its FAR WALL, the last block's
own column. That is the corridor's own measure and nothing else; for this
engine the second stage IS the lane-block passage, from the first column
the level stairs to the last. Measured over the bundles this cook carries
(2026-12-16, its mouth moved earlier the same day at the owner's next
word): ENA.03's four `RBLOK` stair chains, x=1 600…4 880, 3 280 px of
carried water; no other staged level writes lane blocks at all. CITED,
NOT DROPPED, one later reading of the mouth that stood for a day: the
carry began at the level's eastmost dripping ceiling (`KROPLA`), x=2 202
here, read as the end of the level's teaching water and the place the
owner had asked the carry to begin after; and the wall's own column law
(`gadgets::surfaces::stair_west_line`) warns that a lion brought down the
wall at the corridor's head is carried while he finishes that fight. The
same owner's hand at the window then asked the earlier start, and the
far wall, the pace and the school's strip stand untouched.

THE LAW IS A FLOOR ON AN ASKED VELOCITY, NOT A PUSH AND NOT A KEY (**ENGINE
LAW**): inside the band, the asked eastward velocity has a FLOOR at
corridor_current_px_s. It is not an added offset — a held back key, aimed
and driven at the gait's own cap, cannot take that pace away — and it is
not gated on the swim key, because the water is not what his keys drive:
the control order of 2026-12-16 gates HIS OWN thrust on that key
(`lion::swim::gait_intent`) and stands untouched beside this. The ask
belongs to the body and is asked by whichever state owns it — the gait of
its targets (`lion::swim::gait_axis_targets`) and the seabed walk of its
own (`lion::step::step_walk`) — because standing on the floor of a corridor
is the same case as swimming in it, and one rule answers both (`Lion::the_-
currents_ask`). Outside the band, and in every level that measured no
corridor, those lines are the lines they were.

THE SAME BAND ANSWERS THE ARROWS WITHOUT HIS THRUST (**ENGINE LAW**, the
same owner's next word of 2026-12-16, docs/JOURNAL.md): where the current
holds him, the up and down keys ask their line with NO swim key — in the
carried water the water drives and the arrows aim
(`Lion::the_currents_answer_the_vertical`, `lion::swim::gait_axis_targets`).
The control order keeps its whole law in every other water: a corridor
away, the same held arrow only tilts him and the swim key still buys the
climb. A stage that runs of itself while no key answers the height is a
tube slid through, not a lane aimed at its gaps — the gaps are what this
level's `RBLOK` stair chains ARE.

THE PACE IS THE ENGINE'S, STATED AS A PROPERTY. No record states a current:
ENA.03's swim states author `T=10,10`, which is a cap on what the body
asks for itself, and the lane blocks state no moving water (§The water that
IS the level, §A name names its role, not its letter). So the magnitude is
this engine's, named corridor_current_px_s with its default
`level_build::CORRIDOR_CURRENT_PX_S` and reachable by `--tune` and a
level's own section like every other number — and the geometry is NOT in
that table, because the band is the level's measure and a per-level section
may never reach what the level's own records state. WHY 150: the first
stage IS the gait's own speed, `lion::SWIM_SPEED` (90 px/s), with the
seabed walk's `lion::RUN_SPEED` (100) under it and the mount's
`lion::MOUNT_RIDE_SPEED` (120) past the corridor's wall, where the level
places its ride and this law does not reach; 150 stands above all three by
the asking. And it is measured against the passage rather than tasted:
3 280 px of carried water is ~22 s, one lane block's 380 px per ~2.5 s —
a beat to read the gap and answer the animal crossing it — where the gait's
own 90 would take half a minute, which is the walk the owner called slow.

THE SAME BAND CLOSES THE WAY BACK. East of the far wall the view gives no
ground back: the frame loop's `FollowCam::keep_his_ground` ask, written for
RAN.01's lava band, is answered a second time by
`Lion::stands_past_his_levels_corridor`, and the picture's left edge
becomes a face of the map for this body too
(`FollowCam::his_pictures_west_face`) — nothing is added to the camera for
it, and no level is named by it (§THE PICTURE'S LEFT EDGE IS A FACE OF THE
MAP WHERE ITS VIEW GIVES NO GROUND BACK, and [Rendering and
camera](rendering-and-camera.md) for the latch). The ask is LATCHED at the
first centre east of the wall, not re-read from his centre each frame: the
face that ask puts on the picture would hold him back west of the line it
just armed, and the way back would open again the moment it did. Only a
place the LEVEL names west of the wall lets it go — the life law sending
him back to its own crown (`Lion::respawn`).

THE SCHOOL IS THE CORRIDOR'S, AND NOT THE WATER EAST OF IT. The same
measure ends the sawfish: the school's strip now runs to the corridor's far
wall rather than to the level's end, and a member of a corridor school is
asked for a pass only while the picture still stands west of that wall
(`water_holds_the_picture`, `crates/ll_game/src/creatures/flock.rs`), so
east of the last lane block no pass is drawn and none re-arms — the water
there is the level's ride, not the school's. CITED, NOT DROPPED: the
tracked-school law of 2026-12-15 opened this school as far as the level's
own end, because a strip stopping at the last block left the stretch past
it unstocked; the same owner's next word named that far water something
else. The tracked ask stands whole INSIDE the corridor — any body in that
water is met again and again, from its first lane block to its last — and
nothing here shortens a run in flight: a member already crossing finishes
it, and only the ones waiting at the entry line are held.

Pinned, at the shipped bundle, by `ena_headless_the_corridor_carries_him_-
from_its_mouth_and_not_before_it`, `ena_headless_the_view_past_the_-
corridor_gives_no_ground_back` and `ena_headless_the_school_stops_at_the_-
corridors_far_wall`; at the body by the six pins of
`lion/tests/corridor.rs` — `the_corridor_carries_a_body_with_no_key_held`,
`a_rowed_back_key_cannot_pull_him_west_through_the_corridor`,
`the_carried_water_answers_the_arrows_without_the_swim_key`,
`nothing_carries_him_outside_the_corridor_the_level_measured`,
`the_seabed_of_a_corridor_is_carried_like_its_water` and
`a_level_that_drew_no_corridor_keeps_its_gaits_own_ask` — and by
`the_way_back_closes_at_the_far_wall_and_reopens_only_where_the_level_-
names_a_place` for the latch; and the band's own measure is said at the
load — `the corridor that carries him is read: x=1600…4880`, which every
ena-03 anchor now prints.

## The weapon is asked by the role its poses play

ENA.03's lion states author no fight kit — nothing `load_fight` reads — yet they DO
author a weapon: five POSES in his `LEW.MOV`, read by `lion::load_fire_family` as a
family whole or not at all, by the ROLE each state plays — never its name. Three
clauses, all read off the records' own words: the state is RAISED on the tool key
(`K_FIRE,K_F1`, and on every water pose `K_UP`/`K_DOWN` are spelled with it — the
cross-lines the records write, which the engine no longer asks in play: see the law at
the end of this section); its one exit HANDS BACK to that same raiser
(`AC_BREAK_NEXT` → the gait, the walk, or the idle; `AC_ENEMY_ATC` and the vertical
lines ask nothing of the exit); and it ASKS the moment of its own shot — a
state-header `sample=` word with an `smpauto` row, `sample=3 smpauto 0` on all five of
ENA's, the shot and its sound one moment at the pose's FIRST row. The third clause is
a measured boundary: LONA.05's `[A_RZUT_S]` raises and hands back exactly so and asks
nothing — and the throw it winds up is `[A_RZUT]`'s, which the K_ALT law already runs.
A wind-up that asks no shot is no weapon pose. Measured over every staged bundle
(2026-12-12, pinned by `only_enas_lion_writes_weapon_poses_on_the_tool_key`): ENA.03
is the only lion whose states write these roles, and ZARIA's, KARA's and TUNGA's
tool-key wind-ups answer the ask clause with nothing.

THE SENTENCE NAMES THE SLOT, AND THE SLOT IS PART OF THE ASK (2026-12-14). That
first clause spells TWO words — `K_FIRE` and `K_F1` — and the second is a belt
frame, not a decoration: `K_F<n>` is the belt's own frame `ItemKind::tools_frame`
counts from zero, the same reading that gives ZARIA.01's stick its `K_F3` and its can
the same frame in ZARIA.02 (the note above `ItemKind` in `items.rs`). So the pose is
asked by the tool key AND by the frame the records name, and the key of another
slot asks nothing of the weapon: no pose, no bolt, and the body's state runs on as
if the key had never been touched. `FireFamily::slots` reads the frame per pose out
of the very lines that made it a pose (its self-line and every raiser's line; a
pose whose lines name no frame, or more than one, is left unasked-by-slot and that
absence is cited, never guessed — no level of this tree writes one), and
`Lion::step_firing` asks it. THE GROUND VERBS ALREADY WORKED THIS RULE — a wind-up
is keyed to the held kind (`world::wind_ups`) and a blow to it (`combat` asks
`Inventory::selected`) — so this is one rule applied the same way in every case
that meets it, not an ENA quirk. CITED, NOT DROPPED: the engine read `K_F1` as
part of the role's description and asked only the key, so the harpoon answered
whatever the belt happened to be showing. Asked what the belt's second slot is
FOR, the owner chose the ask: *"when is selected harpoon x should invoke shot, if
is selected reins x on seahorse should start animation"*. Pinned by
`the_tool_key_of_the_second_slot_asks_nothing_of_the_weapon` (the water and the
ground halves) and by the slots line of
`only_enas_lion_writes_weapon_poses_on_the_tool_key` (every pose line of the
shipped bundle names frame 1 and no other).

THE BODY IS NOT THE POSE. A pose is a picture over a body the running state already
owns plus the ask its rows name — it never ends a tick and never touches a velocity.
In the medium the water poses carry the gait's own physics (`cap: (10,10)`, `G=0,0`
on every row) and the gait's step runs under them; on the ground the walk pair carries
the walk class's pair (`G=0,50`) and the walk's step runs. The records' own boundaries
stand as laws: the water poses' self-lines (`x` while the key is held) ARE the re-loop
a held key asks for, while the walk pair writes no self-line — one press, one shot; a
blow taken ends a pose, because `[A_HIT]` hands `AC_BREAK_NEXT` to the gait and to no
pose; and no air, rope, ride, fight, pickaxe or throw state names the tool key, so a
pose starts only from the gait, the walk or the idle (cited absences, in every one of
his state lists). The poses cost the body nothing — the dive-cost law stays the pools'
own.

THE BOLT HAS NO RECORD, and the absence is named where its numbers stand
(`harpoon.rs`): ENA states no `POCISK` placement and no `launch` word, so the flight
is the engine's — `harpoon_speed`, 520 px/s from 2026-12-12 and **624 px/s** since
the owner's ask of 2026-12-15 that the shot read too slow, a fifth more with its
range and its muzzle law untouched (docs/JOURNAL.md) — and `harpoon_guard_seconds`
1.5 on `thrown.rs`'s grammar, no gravity because every physics pair of this level writes
`G=0,0` — while everything the records DO say is kept: the shot's MOMENT is each
pose's own THROW ROW (below), its SOUND is the pose's own `sample=` row asked at
that same moment, its DIRECTION is the pose's own name and cross-lines. THE SHOT'S
MOMENT IS THE END OF ITS OWN WIND-UP (2026-12-17): a fire pose whose records hold
their LEADING rows at a longer tempo than their cycle rows is drawing the tool up,
and the shot — the bolt and its sound, which the records keep as ONE moment — is
asked at the FIRST FULL-TEMPO ROW, the row the pose's own picture reaches its tool
out along the shot's line; at ENA's water poses three to six rows of 120 ms
wind-up stand before the 100 ms cycle rows, and the throw lands at row 3 of
`[A_FIRE_FWD]`, row 7 of `[A_FIRE_UP]` and row 6 of `[A_FIRE_DN]` — measured out
of the sheets: that FWD row carries the weapon to its farthest reach along the
facing, that UP row thrusts its tip 84 px off the line, that DN row throws it
down-forward at the 45° its picture stands at. CITED, NOT KEPT: those records' own
`smpauto [0]` word puts the ask at row 0 — the first row of the wind-up, the
picture BEFORE the throw — and the bolt and its sound stood asked there; a bolt
appearing before the picture throws it reads as a desync at the controls, and the
standing law puts what the controls do over a literal reading of the records
(AGENTS.md Invariants, docs/JOURNAL.md). A pose that writes one tempo throughout
keeps its `smpauto` ask unchanged: ENA's walked and stood pair holds every row at
one tempo and asks at its row 0, which already stands the lion at the shooting
position. The reading is `lion::fire::the_throws_rows` and its clock
`the_throws_moments`, pinned by
`lion::tests::the_pose_asks_its_shot_at_the_end_of_its_own_windup`. THE LAUNCH STANDS AT THE PICTURE'S OWN TOOL (the
owner, 2026-12-13, asked which law the harpoon follows: "Leave the picture, not the
body"; asked again at the picture itself on 2026-12-14 — *"The harpoon projectile
appears too high, it should shoot out of the harpoon tip"* — and this is that second
answer). `lion::fire::FireFamily::muzzles` measures at the load, for each pose, where
the art that pose draws holds the thing it throws: THE TOOL'S DRAWN TIP in the frame
its THROW row paints — the extreme, along the line the shot flies, of the red tip ink
that frame draws (`lion::fire::the_tools_tip_point`, at the same ink cutoff as the
outer-tool tier below, so the point a bolt leaves from and the edge that stops a body
are read out of one picture by one rule). The frame is the same rectangle
`present::actor_sprite` paints and `present::art_anchor` stands on the body, so what
is measured is what is drawn. At ENA's throw-row frames that reads 54 px along the
shot's line and 26.5 px up for `[A_FIRE_FWD]` row 3, 26 along at 84 up for
`[A_FIRE_UP]` row 7, 24 along at 1 up for `[A_FIRE_DN]` row 6, and 18 along at 43 up
for the walked and stood pair at their row 0, which stands frame 10 of `0023`, the
frame the draw is stood on and not the sheet's first. WHERE NO TIP INK IS DRAWN the
outer tier answers — THE TOOL'S OUTER INK (the law of 2026-12-14,
`lion::fire::the_tools_point`): the outermost inked column of the throw-row frame
along the facing, on the middle line of the ink in its last three columns. A
THREE-COLUMN BAND and not one column because a drawn point is blunt: at
`[A_FIRE_FWD]` row 0 the last inked column carries one row of ink and the three
before it the shaft's three, and their middle is the shaft's line. That tier's
2026-12-14 census — 41 px along at 10.5 up for `[A_FIRE_FWD]`, 43 and 42 along at
the same 10.5 up for `[A_FIRE_UP]`/`[A_FIRE_DN]`, 22 along at 37.5 up for the walked
pair — is CITED, NOT DROPPED: it was read at row 0 of the water poses, which the
wind-up law of 2026-12-17 names as wind-up frames, the picture before the throw; the
walked pair's reading stands at its own ask row, superseded in value only by the
drawn tip above.
The launch used to stand at `BODY_HALF` (32) and `BODY_TOP / 2`, which is
what made a bolt appear out of the lion's middle — at his EYES, in the owner's word —
rather than out of the harpoon his pose is holding. THE FLIGHT IS A STRAIGHT LINE because the
record says so — no `launch` word and no arc anywhere in this level's physics pairs —
and THE PICTURE OF THE BOLT STANDS ON THAT SAME LINE (2026-12-15, correcting this
paragraph's first reading): `pocisk_harpun` carries THREE frames, not the two this
section counted — the 12×5 horizontal bar (frame 0), a 12×13 bar that is the 45°
diagonal pointing up-forward (frame 1, read as a vertical bar until the owner asked
why an upward shot drew a straight one), and a 6×13 bar that is the same 45° below the
line, pointing DOWN-forward (frame 2 — its ink walks forward as it walks down,
re-measured at the sheet the same day; the first reading called it a straight-down bar
and drew a straight-down bolt, which is the picture the owner refused) —
and `harpoon::bullet_picture` draws the frame whose own line IS the shot's axis:
forward on 0, up-forward on 1 and down-forward on 2, each flipped for the side he faces
(`ShotAxis::Up`, `ShotAxis::Down`). THE TWO TILTS SHARE THEIR LINE
(the same day's next word, that a down aim is the same angle as an up aim): one line,
its across-axis share `harpoon::TILT_ACROSS` and its up-axis share `harpoon::TILT_UP`,
so `harpoon_speed` holds along the line and not per
axis, and the down bolt drifts as far as it falls. The angle of that line is
the kit's own — the 45° pair of `harpoon::TILT_ACROSS` and `harpoon::TILT_UP`,
cos and sin of the edge the bullet frames are drawn at. CITED,
NOT KEPT: the owner's word of 2026-12-16 morning — "reduce angle of shoting
during aiming up and down, from 45' to 25'" — did lower the shares to cos 25°
and sin 25° for one sitting, and the same sitting asked the projectile's angle
back ("back to 45' angle of projectile on shoting up and down", docs/JOURNAL.md);
the 25° pair is `TILT_SHARE`'s and that afternoon's, cited there, not carried.
The 45° reading is the kit's and stands: the three bullet frames are drawn for 45° —
the pictures stay exactly
as the sheet draws them (`harpoon::bullet_picture` still picks frame 1 for an up bolt
and frame 2 for a down bolt) and the flight runs their line again. Nothing in this
renderer turns a sprite. Since the throw-row reading of 2026-12-17 the frames those
poses throw from DO draw their own thrusts — `[A_FIRE_UP]` row 7 stands its tip 26 px
along and 84 px up, a steeper line than the bolt flies — and the flight line stays
the bullet kit's 45°, which is the line the owner asked back on 2026-12-16; the
older evidence for that line, row 0 of all three water poses holding the same
forward-held weapon (94×37) at 43 px along and 42 off, is cited above as the
wind-up frames' outer-ink census. Asked with the three frames in
front of him,
the owner chose the picture's edge over an invented angle in 2026-12-15; his word of
2026-12-16 that the angle was too steep at the controls stands cited at the constants,
and the same sitting's ask to restore the picture's line is what this section carries;
2026-12-14's word is
where inside that picture the edge is. THE LINE THE BOLT LEAVES ON IS THE TOOL'S OWN
LINE, not the picture's body line: this section's reading of 2026-12-13 —
`cell.anchor.top − cell.source_anchor.top`, the frame's normalized foot line under the
anchor its source named, 18 px above the foot line at ENA, against the 28 px the body's
own middle asked for — CITED AND KEPT as the tier that answers where the ink gives no
tool to read (`MuzzleRead::PicturesBox`): a caller with no decoded pictures, which is
every test fixture of this repository, and a frame that draws no ink. Its numbers stay
on the record books: that reading asked 46.5 px along (the half of the 93-px ink box
`[A_FIRE_FWD]` row 0 paints) at line 18 px up, 37 px up, 0 px down — 5.5 px past the
drawn point and 7.5 px above it, and asking 18 px is what the owner's next word named.
NOTHING IS INVENTED WHERE THE PICTURE IS SILENT: a baked frame whose source
names no anchor (the cook's marker is `source_anchor.top` 0) carries no such line, and the
launch falls back to the body's middle — the number this law replaced — and says so at
`debug` (`the {} pose's throw-row art is not in this bundle: its bolt leaves at the body's
own numbers`); no bundle of this repository reaches that branch, and a fixture built by
taking the anchors out of the sheets proves it answers. The load names what it read and
WHICH READING gave it — `the muzzle is the tool's own point in the frame its throw row
draws: forward 54 px along the shot's line, 26.5 px up — the drawn tip, up-pose 26 px
along the shot's line, 84 px up — the drawn tip, …, walked 18 px along the shot's line,
43 px up — the drawn tip`, or the outer-ink or `… its box, no ink to read` tier at a
frame that draws no tip ink, at one decimal because the
middle of an inked band is not a whole pixel — and an
anchor's
`sends a bolt from (x,y)` line names the BOLT's start and not the lion's place, which
is where the difference can be read at a recorded run. Pinned by
`lion::tests::the_bolt_leaves_the_picture_the_pose_draws` — which scans the point out of
the shipped PNG itself, so the pin asks the reading and not the code's numbers — and by the every-bundle
half of `only_enas_lion_writes_weapon_poses_on_the_tool_key`: a bundle that states a
pose bakes the art its muzzle is measured from. Its ends are the fruit throw's ends in the throw's
own order — an animal (the one blow law, `lion_contact_damage`, the authored energy
the only number it costs), the `blokady=` faces, ground and `sufity=` roof, the map's
edges, the guard. Its art is the kit no record word reaches, named by ROLE at the load:
`pocisk_harpun`, the unclaimed sheet carrying the same word the poses' sound row
names — the census answer 5, and `present::sheet_frame` reaches unclaimed by that one
name.

A KEY MEANS WHAT THE STATE IT BELONGS TO SAYS IT MEANS (2026-12-13, at the owner's
ENA.03 correction list — he reported that holding up or down while the tool key was held
sent the bolt up or down when he meant those keys to move him, and asked that they move
him; his own wording is not recorded here, so this is a paraphrase, not a quote). IN
WATER THE TOOL KEY AND A HELD STEERER TOGETHER ASK THE POSE THAT STEER NAMES
(`lion::fire::water_pose`): the tool key alone runs the forward pose, the key with Up
runs `[A_FIRE_UP]` and asks its bolt up, the key with Down runs `[A_FIRE_DN]` and asks
one down — and a steerer that falls in during a running cycle carries the cycle into that
pose at ITS OWN boundary, the records' self-line chain, not at every tick. SINCE THE
CONTROL ORDER OF 2026-12-16 the pair-ask is out of the pose too: the swim key is the
drive, not an up-aim, so drive with the tool asks the FORWARD pose and only the vertical
keys tilt the harpoon (`lion::fire::water_pose` reads `input.up`/`input.down` alone).
CITED, NOT
DROPPED — THIS IS THE 2026-12-14 CORRECTION (item 3 of the owner's second list: *"When
you press the up and down buttons, the lion should tilt… and projectile should follow
direction of tilt"*) OF THIS PARAGRAPH'S FIRST SENTENCE, which on 2026-12-13 read "the
tool key asks the forward pose and the steerers only steer" and refused the records'
cross-lines outright. The tension it named is real and unargued away: ENA's swim gait
steers on the vertical keys (`A_UP`/`A_DOWN`, `load_swim_medium`), so the same key means
two things at the player's hand. His later word settles which meaning wins WHEN THE TOOL
KEY IS DOWN — the tilt is what the pose he asks for looks like — and the 2026-12-13
meaning stands in full while the tool key is not held, which is what every route of the
nine ENA.03 anchors does and why they are bit for bit unchanged: no route holds a
steerer and the tool key at once. What stays of the old retirement is WHERE the
cross-line is asked — at the cycle's boundary, where its record writes the chain, not at
every tick, which cut a pose short under a hand that was only steering — and the ground
half of this law is untouched: the walked and stood poses are raised by the tool key
alone, and on the ground `K_FIRE,K_DOWN,K_F1` is the machete family's authored
`A_FIGHT_DOWN` because Down is not how this lion walks. What the vertical poses keep is
everything their records say: their rows, sounds and muzzles are read and named at the
load, and `present` draws their cells for the action those states name — and since
2026-12-14 play asks them, at the key pair the records spell. Pinned inside
`lion::tests::the_gait_pressed_on_the_tool_key_runs_its_pose_and_asks_its_shot`, where
the press and the mid-cycle carry both answer, and where the body under an aimed pose is
walked side by side against the bare gait and comes to the same place — a pose is a
picture over the gait and never blocks the steering (the standing rule; the physics pair
of every water pose IS the gait's).

## The pickaxe climbs exactly the one rock the level prepares for it

The level's ANI2 writes two of its region lines for this, and the game reads both
(`level_chisel`): `KILOF_PL,1760,590;1832,620` at the east bank, over the authored platform
`1755,626;1814,619`, and `RECT,1820,380;1970,410` at the top, over the ledge
`1838,371;1925,347`. The original raises `A_KILOF` only when the box answers AND its facing verb
is positive (`rect_class_answer` case 3), and the state's raiser is `K_FIRE,AC_KILOF,K_F4` —
`K_F4` is the pickaxe, as `K_F3` is the stick for `A_KAMIEN`; the same key away from the box is
the stone gesture, never this. (What those keys do for the player is
[gameplay mechanics](gameplay-mechanics.md).)

What a pass of the climb IS is read, not invented (`chisel_pass`): the
state writes its own row loop and the pull is written on rows of that
loop — the span of rows IS a pass and their words ARE its step. In the
manifest those rows ride as `StateTimeline.moves` and `.loops`
verbatim; `A_KILOF` and `A_SCIAG` (the rope slide) are the only states
in any shipped level that move their own body, and like the water
states they run `F=0,0 G=0,0`: no gravity, no walk, no jump, the sheet
played once per pass at the rows' own scaled clock
(`KILOF_ROW_MS_SCALE`). The pass's worth, its clock's value and what
the player does: [the pickaxe law in
gameplay-mechanics](gameplay-mechanics.md).

ENGINE READING, named in `lion.rs`: the loop runs until the body reaches the top of the `RECT` —
that is the state's own last row, `A_KILOF(25)=AC_RECT,K_GEN1`, at this clock for its rows —
with one pass's displacement spread across the pass rather than jumped at its end, and the exit
is the script's own next state (`A_JUMP_S(2)=AC_BREAK_NEXT`), the lion's jump. The authored
climb starts from a hang on the rock's east edge (`A_DRAP` is not modelled here), so feet
planted on the platform inside the box is how this engine asks the same place.

## Scripted set pieces run their authored row machines

Palms/catapult, ladder `DRABINKA`, ropes `LINA`: each runs its authored row machine. A state
whose first row says `WAIT K_GEN1` holds its rest frame until lion contact; `AC_BREAK_NEXT` ends
a one-shot into its parked state; a `WAIT K_NEVER` gate never releases — a parked ladder stays
parked. The catapult *catches* the lion on contact and releases him with the upswing of the
authored one-shot gesture: full cocking motion first, impulse at ~80% of the cycle
(`FLING_MOMENT`), never after it settles — and only if the lion is still on the plant when the
release lands, else the cycle completes into nothing.

Trigger rules differ per family (`gadget_touches`): a `DRABINKA` ladder and a `LINA` rope are both
asked by the lion's body meeting the hanging art — he stands up to one, or he jumps up to it from
the platform the level puts under it (2026-12-04; the earlier rule, "only contact inside a launch arc
(`Lion::launched`)", was read from ZARIA.01's opening and is superseded — the levels that write no
`KATAPULT` have no arc to ask with). A plant or a sign refuses the body: the can owns those asks. The
throw's aim (`FLING_VELOCITY`/`FLING_DRIFT_ACROSS`) is a balanced tuning pair that lands the lion
beside the ladder, never above it; what the fling and the throw mean in play belongs to
[gameplay mechanics](gameplay-mechanics.md).

## THE WALL STANDS THE FACES ITS STATES WRITE

An ENA.03 set piece (the v0.4 order's C2b, the owner's 2026-12-12 word —
"the marked target, SHOT until one block crumbles"): the level's
interactive wall `SKALA` at (1896,704) and its marked target `SKALA_A`
at (1815,521) are machines, and the physics they answer belongs to the
BOLT. Both are claimed by family name (`gadgets::is_wall_family`), and
nothing else is: the plan's earlier guess `RBLOK` is CITED AND CORRECTED
— measured over the bundle, all 44 `RBLOK` are swimming animals
(`cap=(25,0)`, `A_ATAK`); the crumble-owning kind is `SKALA`, whose rest
state `A_RUN` waits behind `K_GEN1` and whose chain answers it with
`A_DESTROY` (13 rows at 300 ms, its first row asking sample 3 —
`walisie.wav`, the sound law `ask_of_state` already runs) into the
`A_IDLE` rubble. The law has three parts:

- **The faces are the states' art, and the WORD stands them — not the
  name** (corrected at the owner's window the same day, see the section
  below): a claimed machine's LIVE state presents both side faces of
  that state's picture box — the box built from the SOURCE anchor, the
  same construction as `frame_box` (§Sprite anchors are subtracted below
  is the anchor law). At the load `arm_the_wall_faces` stands every
  `SOLID` word in the level, and every state boundary swaps exactly the
  records it stood and no others (`reface_wall`, called from
  `tick_gadgets` with the same `was_state` grammar as `lay_grown_plant`).
  What a machine keeps on itself is its own state's faces; what a picture
  no body owns keeps is the one state its record carries.
  `SKALA` is the only claimed machine in any cooked manifest that writes
  a solid word; the pictures that do are settled by the law below, which
  is where the `GLAZ` at (1 880,703) is read now — CITED AS CHANGED, it
  first stood unclaimed with the words "no machine at all" and the lion
  walked through the wall's foot — while the target writes no solid word
  in any state, so it is aimed at, never met.
- **The ask belongs to the bolt.** This family's `K_GEN1` is answered
  by a met bolt (`answer_shot`), not by the lion's body — the body's
  `touch` returns false for the family, CITED NOT DROPPED against the
  meet-ring law the `KONIK` still keeps. One met bolt, one answer, and
  `answer_shot` answers ONLY an actual `K_GEN1` line — a gate or a keyed
  transition — unlike `touch`'s restart fallback.
- **The bolt asks every set piece it meets, nearest first, at the surface
  the world stands.** In
  `step_bolts` the family is asked after the animals and BEFORE the
  level's faces, because the target's 94×69 rock is drawn ON the wall's
  face and a face that swallows a bolt can never be asked what the bolt
  was aimed at; of two meets on one face the smaller picture meets first,
  because the picture says that surface is in front. WHAT EACH HALF IS MET
  AT is the geometry the world stands, not the picture's box
  (`harpoon::aim_surface`): a wall rock at its closed COLUMN — the same
  two lines every body is blocked by, the stair-line west edge included —
  and the mark at the ZONE its place marks, its picture box widened to
  that column. Asked of the picture boxes instead, a bolt thrown at a wall
  whose column reaches further out than its art is spent at the face a
  hundred-odd pixels short of the art and never reaches the machine at
  all; measured at the owner's three blocking scenarios of 2026-12-15,
  the wall then stood blocked AND unanswerable. A machine that answers nothing does not stop
  the bolt: the target once its one keyed line has run is
  passed through, and the next ask — the wall's own gate — is the record's
  third shot. At the marked place one press asks EVERY machine of the set
  piece, nearest first: the mark's line walks and the wall behind it opens
  its gate on the same press (the owner's ask of 2026-12-15 that the first
  shot change the state, cited against this function's first reading of one
  answer per bolt). The whole order is pinned end-to-end by
  `harpoon::tests::five_bolts_at_the_marked_place_take_the_wall_down_one_-
  stage_per_press`.

**IT CLOSES THE CORRIDOR — MEASURED, AND IT ALREADY DOES** (the owner's list of
2026-12-15, his wall element: *"This element should block the path ahead and be
impossible to bypass, either from above or below."*). Asked at the controls before
anything was changed, and the answer is that the set piece already does what he asks,
by two records read together rather than by any number of this engine's. The wall's own
`A_RUN` picture stands 44 stepped faces from its topmost ink at y=37 down to its last
drawn row at y=523; the `GLAZ` the level set at its foot stands 10 more from y=499 to
below the world's floor. Above y=37 there IS open water — 17 px of it, and a body whose
foot line stands at or above y=37 is over the whole wall. What closes that lane is the
level's own `ceilings` record: ENA.03 writes exactly one line, `x=0 y=20 width=6 720`,
over the corridor the wall stands in, and a ceiling holds his HEAD at its line, so his
feet can never come above y=76 — 39 px below the top of the art. Measured with every
animal out of the way (`--no-creatures`, so only the terrain the records stand answers
him), held east 12 s from x=1 700 at foot lines 40, 60, 90, 120, 150, 200, 250, 300,
350, 400, 450, 480, 500, 520, 540, 556 he was stopped every time, at x=1 869, 1 869,
1 869, 1 861, 1 861, 1 866, 1 866, 1 823, 1 823, 1 823, 1 807, 1 807, 1 781, 1 781,
1 781, 1 734; held west from x=2 150 at the same sixteen lines, stopped every time too
(1 926, 1 926, 1 935, 1 935, 1 935, 1 908, 1 921, 1 931, 1 920, 1 945, 1 945, 1 943,
1 924, 1 902, 1 902, 1 939). Held
`u` first from foot 300 he comes to rest at 76 — the ceiling line plus his own height,
to the px — and is still stopped, at 1 869 from the west and 1 926 from the east. The two
runs that did cross started above the level's ceiling line, at foot 20 and 30: `--spawn`
can put a body there, the level's record does not let him swim there. Pinned by
`gadgets::tests::the_wall_closes_the_corridor_at_every_line_he_can_reach`, which asks
every foot line from the ceiling's own line to the seabed in both directions and refuses
any lane, and refuses any face that is not one of these two pictures' drawn edges — the
same boundary the owner set for the plant at the opening one day earlier: *"the wall can
be as thin as possible, but it should be tall enough that the oysters can't be easily
bypassed"*. Nothing was made taller, and nothing moved: this is the record's doing, and
it is why the parts below are asked of a wall that already holds.

**THE COLUMN IS THE PASSAGE THE LEVEL DRAWS CLOSED, NOT THE ONE PICTURE** (the owner's
three blocking scenarios at this wall, later the same day, docs/JOURNAL.md). Asked at the
controls, the reading above answered "nothing blocks between the level's first and second
stage": the level paints that corridor closed across ~430 px — its `RBLOK` stair steps
drawn at x=1 563…1 697 on the near side and x=1 823…1 997 on the far — and the wall's own
138 px picture stands in the middle of that mass, so a body was held INSIDE the stone it
saw, 244 px east of the wall's drawn near edge. THE LAW: a standing wall rock carries its
column's WEST face out to the west edge of the stair it stands in —
`gadgets::surfaces::stair_west_line`, the kind classified once as
`level::ObjectRole::WallStair`; a step counts when its own drawn box stands within
`WALL_BAND_REACH_PX` of the wall's west line and crosses its height (measured off this
bundle: the stair it stands in is 244 px off, that level's next stair 1 000 px further
on, so the reach keeps the one and refuses the rest). CITED, NOT DROPPED: the sixteen-line
sweep above, which stood the block at the art's edges, and the face law of 2026-12-14 that
a wall is as thin as its own pictures draw — both stand for every picture and every stair
NO wall stands in: those 44 `RBLOK` records write no `SOLID` word and hold nothing, exactly
as the body-word law says, and what moved is one wall's width, read from the records
standing around it. MEASURED AT THE CONTROLS, animals out: held east from x=1 350 at foot
lines 450 and 520 the body is held at centre 1 531 (face 1 563 minus `lion::BODY_HALF`)
every time, and at every line between it is asked of the faces by the corridor pin, which
refuses an open lane from the ceiling's line to the seabed in either direction; held west
from x=2 000 at foot lines 100 and 300 it is held at centre 1 977, the column's east face;
a body already inside the column is held by the foot stone at x=1 734/1 781 as before. His
third line, foot 100, is the upper passage, whose own current carries a body west before
any face answers, so that line is asked of the faces and not of a walk.

**THE MARK FLASHES AT THE ROWS IT WRITES, AND THE WALK IS THE CHAIN, NOT MOVED ART**
(his same list: *"When you shoot at the target visible in its center, it should move
further with each shot, and eventually the entire structure should collapse"* and
*"Before the first shot, the target should flash"*). The flash is not an engine timer:
the mark's own state writes it. `SKALA_A`'s `A_RUN1` is four rows,
`[(0,2400),(1,200),(0,2400),(2,200)]`, and the two short rows are bright in the sheet —
frame 1 adds **(84,84,170) at 115 px** of its 94×69 box and frame 2 **(112,74,101) at
67 px plus (126,83,126) at 24 px** over the dark (22,37,71) they sit on (measured
2026-12-15). What this engine changed is only that the mark is never parked: it writes
no `WAIT` gate word anywhere — its wall parks behind `WAIT K_GEN1`, the mark does not —
so it runs its rows from the first frame of the run, and the state it is waiting in
re-arms at the end of those rows instead of resting, because its only way forward is a
bolt on its keyed line. Pinned at the records by
`gadgets::tests::the_marked_target_flashes_at_the_rows_it_writes_until_a_bolt_answers`:
each row drawn at the second its own rows state (the 5 200 ms of record is 1.3 s of the
row feed), the loop past the end of them, and a bolt answered mid-flash walking the one
line keyed to it. CITED AS CHANGED, not dropped: this engine's own pin
`gadgets::tests::the_marked_target_walks_its_keyed_lines_and_then_answers_nothing` read
the opposite — `assert!(gadget.held(), "a first state keyed to start is the same
waiting")` — and the end-to-end harness at the marked place (now
`harpoon::tests::five_bolts_at_the_marked_place_loosen_the_base_and_bring_the_pile_-
down`) waited between shots on that `held()`. Both now name the wait by the
state the records leave the mark in; that pin keeps owning the chain order, the mid-move
refusal and the spent chain answering nothing, all unchanged, and the bolt order at the
mark still passes as it did, the wall's own cycle one row deeper at each press. AT THE PICTURE, the same
day: `--spawn 1500,500 --steps 74` draws
**115 px of frame 1's bright colour** inside the mark's box — all of the ink that frame
adds — where `--steps 38` and `--steps 60`, stopped inside its dark rows, draw none.

ITS BOUNDARY, IN THE SAME BREATH AS THE LAW ABOVE: every other machine this engine runs
waits at a parked frame when its rows end — the sign's answer number, the branch's
shake, the catapult's cock, and this same wall's gated `A_RUN` — and `is_wall_target`
is `SKALA_A`, a kind no staged level but ENA.03 places. Same for the ask: `answer_shot`
takes a bolt at any point of the flash for this one family, and for every other machine
a bolt is asked only by a parked state. The mark's own mid-move refusal is the records',
not that relaxation: its `A_MOVE` states name no `K_GEN1` line and write no gate, so a
bolt that meets the mark mid-shake starts nothing (both halves pinned in
`the_marked_target_walks_its_keyed_lines_and_then_answers_nothing`).

THE WALL IS ASKED ONLY WHERE ITS OWN PICTURES MARK IT (2026-12-15, the owner's
follow-up list at this set piece — he asked that only shots to the round shooting
target destroy the wall, docs/JOURNAL.md). A bolt that reaches the rock's COLUMN but
not one of the zones its marked target's picture stands answers NOTHING: no state, no
stage, no face moved, the passage closed as it was. The zones are read, not drawn by
us — `wall_mark_zones` takes the marked target's own placement and picture box, and
`ask_the_set_pieces` gates the whole set-piece ask behind meeting one of them. CITED,
NOT DROPPED: until this ask the accepted route of this level BROKE the wall from
wherever its walked bolts happened to fly — `ena-03-wall`'s high-line bolt at
(1 801,181) and the threading lane's shots at every height — and the wall answered its
face, its states and its fall to any of them; that reading is what the owner refused.
THE COUNT AND ITS SHAPE: FOUR marked taps take it down — `wall_crumble_shots`, the
owner's count of the same day (FIVE on 2026-12-15, lowered by one at his word of
2026-12-16, docs/JOURNAL.md) — and WHAT EACH TAP MAY SHOW is read
off the sheet the level ships, not invented. Measured over `skala_0001` with every frame
aligned to its own anchor: frames 0-1 are the wall intact (frame 1 differs from frame 0 by
ZERO px), frames 2…6 work the BASE SLAB out while the tower stands — the base band
y≥560 changes by 1 448, 2 912, 3 888, 4 926 and 5 972 px at frames 2…6 — and the first
`A_DESTROY` row, frame 7, is where the tower band's change passes the base's and the pile
starts to fall. So the wall's own STANDING cycle is where the base loosens, and each tap
before the last parks its row clock one row deeper into it — `gadgets::loosen_row`
shares out the rows past the record's two-row lead-in (`STANDING_LEAD_IN_ROWS`, measured
above) in ORDER, one per tap, so the taps stand **rows 2, 3 and 4 of the record's
seven** and each shot moves the bottom stone a step further than the one before it. THE
LAST TAP RUNS THE REST OF THE ANIMATION, IT DOES NOT JUMP ITS END (the owner's word of
2026-12-16: "4 shots should invoke first, second, third frame of animation, and fourth
shot invoke rest of animation countinously" — docs/JOURNAL.md). CITED AS REPLACED, the
reading his word refused, twice over in one day: the count of 2026-12-15 stood the taps
at rows 2, 4 and 6, two rows apart, so nothing between them ever moved a step at a time;
and that same reading ended the last tap by parking the clock AT the cycle's closing row,
which skipped every loosening picture still after the last hold and cut straight to the
hand-off — the "stone frozen in air" he reported. What the last tap does now is let the
parked clock GO: rows 5 and 6 walk at their own 400 ms holds, and only then does the record's own `AC_BREAK_NEXT` carry the wall into `A_DESTROY`, whose thirteen rows then run WHOLE,
at their own 300 ms, with no engine hold cut into them. CITED AS REPLACED, the same
sitting's first reading: it cut the `A_DESTROY` rows into five frozen stages and stood the
first tap at their first frame — the owner saw the whole tower come down on shot one and
refused it (docs/JOURNAL.md, later the same day). Each tap must be its OWN press —
consecutive legs with no
release between them walk one ask, which is what the recorded route spells with `i`
legs between its `x` legs. AT THE CONTROLS, animals out, from the corridor's mouth:
`--spawn 1450,450 --script w3.0,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,x1.5` — the
column's west face holds the body at centre 1 531, every throw reads from one line
("the tool-key pose sends a bolt from (1572,440)"), and the log is the set piece's whole
order: the plate spent,
"the wall's base stone works loose at row 2 of its own a_run cycle and holds there until
the next bolt (1 of 4 taps before the fall)", rows 3, 4 and 6 the same way, then "the
wall's 5 bolts are answered: its own hand-off brings the pile down", the whole crumble,
the rubble's 17
faces stood, "the wall at (1896,704) is down". The same level from the high line,
`--spawn 1500,450 --script u2.8,w1.0,x0.3`, throws from (1 572,181) across the same
column and prints NOTHING about the wall. Pinned by
`harpoon::tests::a_bolt_outside_the_marked_place_spends_at_the_rock_and_asks_the_wall_-
nothing` (the bolt is spent at the rock's face, the machine stays in its rest state, its
cycle not even started), by the zone's own measure below, and by the five-bolt order at
`harpoon::tests::five_bolts_at_the_marked_place_loosen_the_base_and_bring_the_pile_-
down`.

THE ZONE IS MEASURED, NOT GUESSED (same day, at his three blocking scenarios). The marked
place is the plate's own picture box **widened to the wall's own column** — the same two
lines every body is blocked by, so the west edge stands at the stair-line, not at the
plate's art — and its TOP is grown by one body half: a lion stood level with the plate
throws from the tool's point **10.5 px above** his own foot line (`lion::TOOL_FORWARD_PX`, cited as replaced
/ `lion::TOOL_ABOVE_PX`, cited as replaced), so a shot taken at the plate's own height left the box before
it reached the wall. Measured on this bundle that is x=**1 563**…1 945, y=**422**…525,
the plate's box (1 807…1 901, 432…501) grown to the column and by the half body; the
measure itself is the pin `harpoon::tests::the_marked_place_is_the_plate_widened_to_the_
walls_own_column`, and the owning placement is asked of the wall's state so a spent mark
still owns its zone.

AND THE PLATE'S ANSWERED LINE RUNS AT A TEMPO THE PLAYER CAN SEE (2026-12-15, the
same list: the target "should disappear after first shot", and the owner's follow-up
that it still did not). The retirement law above is correct in the state machine and
was invisible at the controls: `A_MOVE1` is 5 200 ms of the mark's own rows, ÷ the 4×
row feed = 1.3 s of a plate sitting there moving, and in a window that reads as never
leaving. THE CLOCK IS THE ANSWER, the same shape `LETDOWN_SPEEDUP` gave the ladder:
the named property `mark_line_speedup` (`gadgets::MARK_LINE_SPEEDUP` = 8) runs the
line a BOLT ASKED eight times fast — 0.65 s of visible move, then the retirement —
row content, order and picture untouched. THE UNASKED FLASH KEEPS THE RECORD'S NUMBERS
exactly: the cycle before the first shot is the record's 1.3 s, and nothing else in
this family's clock is touched.

And *"move further with each shot"* is answered at the records, not with a position of
ours. The mark's sheet carries THREE pictures, and both of its `A_MOVE` states name the
first of them again — `A_MOVE1` is `[(0,400),(0,400)]`, `A_MOVE2` is `[(0,1),(0,400)]`
— so there is no moved art to walk, and the mark's art is baked into the wall's own
picture at every one of the 3 119 px where the two sheets overlap (measured, see
[rendering and camera](rendering-and-camera.md) §THE MARK ON A PICTURE PAINTS AFTER THE
PICTURE IT IS ON): a position of ours would paint the mark twice. What advances per
bolt is the chain itself — the flash pauses in the `A_MOVE` state and starts again in the
next `A_RUN` — and the wall's own cracking frames, `A_RUN` rows 0..6, which reach the
picture for the first time since that read was fixed. *"Eventually"* is the count the
owner gave this set piece (FIVE the same day he asked for it, FOUR since his word of
2026-12-16, docs/JOURNAL.md): the mark's two keyed lines, then the wall's own gate,
three parks standing between. That number IS an engine-side
count now — `wall_crumble_shots` in `config/game.ron`, in `tunables::EXCEPTIONS` beside
it — and it carries no frames of its own: every picture the wall shows between those
presses is a row of the record's own `A_RUN`, shared out by `loosen_row` past the
measured `STANDING_LEAD_IN_ROWS`.

**AND ITS FALL OPENS THE PASSAGE; WHAT STILL STANDS IS THE LEVEL'S OWN STONE**
(his same list: *"…eventually the entire structure should collapse, unlocking the
passage"*). THE DECISION FIRST, BECAUSE IT IS THE KIND THAT GETS QUIETLY CHANGED: a
fallen wall **keeps** standing faces. Its `A_IDLE` writes `SOLID2` exactly as its
`A_RUN` does, and §A `SOLID` WORD STANDS ITS FACES, WHATEVER PICTURE CARRIES IT
above takes a machine's faces from its states' own words, so refusing this one
word would be an engine choice about a record that was never contradicted — one rule,
applied the same way in every case that meets it. What his word asks is instead answered
by what those faces draw, and it measures out favourably: `A_IDLE`'s rubble tops out at
**y=519** and the `GLAZ` the level set at the wall's foot at **y=499**, so once the wall
is down every line he can stand from his highest (foot **76**, the level's own ceiling
plus his own height) to **499** is open water — **22 of the 25 lines** the corridor pin
asks, both directions — and the last three are shut by the level's stone at x=1 734…1 959,
not by the fallen wall. The face census after the fall is exactly the rubble's 17 faces
(x=1 716…2 040) plus the głaz's 10: **27 faces in the set piece's columns, and none of
the standing wall's 44 outlive their state**. AT THE CONTROLS, re-measured the same day
after the column law above, animals out:
`--spawn 1500,500 --script u3.0,w25.0` climbs to foot 223 and is held at **centre 1 531**
(the column's west face at the stair-line, 1 563 minus `lion::BODY_HALF`) with the wall
standing; the same keys after
four bolts at the mark (`w3.0,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i3.0,` in
front of them) stop him only once, at the foot stone (x=1 781) *before* the
climb, and leave him at **x=3 788** — 2 257 px east of where the wall held him, through
the lane its fall opened, at a foot line the head stone cannot reach. Pinned by
`gadgets::tests::a_fallen_wall_leaves_the_passage_open_above_the_foot_stone_the_level_-
set`, which walks the real chain (`answer_shot` → `A_RUN` → `A_DESTROY` → `A_IDLE`) with
`reface_wall` between the states and then asks every foot line. Nothing was lowered,
removed or made passable by this engine: the crumble already opened what the owner asked
for, as soon as its picture was finally drawn.

**AND ITS CROWN AND CHECKPOINT APPEAR WITH ITS FALL** (his same list: *"In its place, a
crown with a checkpoint should appear (currently the object is transparent, and the crown
is visible at all times)"*). THE ASK, THEN THE RECORD IT MEETS. The level places one
`KORONA` at (1 500,350) — its own record is the ordinary one, `A_IDLE` parked behind
`K_NEVER` and keyed `A_TWIST = K_GEN1`, `sample=24` = `korona.wav` — and it places one
wall, `SKALA` at (1 896,704), whose chain ends in a state that names no way out of
itself. The crown's record says nothing about waiting; the owner's word does, at that
wall. So the condition is the wall, read from the machine's structure:
`gadgets::wall_is_down` asks for a wall-family machine whose live state is not its first
and writes no hand-off out — ENA.03's `A_IDLE`, and the unused `A_DEAD` the same record
carries at the same frame with the same `SOLID2` word, which is why no state NAME is
matched. Until that tick the crown is drawn by nothing (`present::placement_sprites` does
not reach it) and answers no meet (`combat::answer_the_crowns` passes it by: no turn, no
marked checkpoint); at that tick, in the same tick the wall's faces are swapped by
`reface_wall`, `entities::open_the_fallen_walls_crowns` opens it and says so at info, and
from there it is an ordinary crown of this engine. CITED AS THE BOUNDARY of the
thirty-first word of 2026-12-08 at `Crown::waits_for` — *"checkpoint crown shouldnt
appears at the end of fight should be on beginig"* refuses to hide an ARENA crown and
stands untouched; the two fields are kept apart in the struct because the two rulings are
apart, one a stage's end and this a set piece's fall.

MEASURED AT THE CONTROLS, RE-READ THE SAME DAY. With the wall standing and the body rising
through the crown's own place (`--spawn 1500,450 --script u2.8,w1.0`), the engine as it
was logged `the crown at (1500,350) turns: a lost life comes back there` on the way IN —
the checkpoint before the wall had cost anything — while this tree logs only the load's
own reason ("the crown at (1500,350) stands behind the wall the level places at
(1896,704)…") and meets nothing. The same keys with four bolts at the mark first
(`w3.0,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i3.0,u1.4,a3.0`, from foot line 450)
run the records' order end to end — the first bolt spends the plate and answers the wall's
gate, the next three take rows 3, 4 and 6 of its own loosening, and the fifth hands the
wall to its fall and meets the
wall — and then: *"the wall at (1896,704) is
down: the crown at (1500,350) stands where the level placed it, and a life lost from here
comes back there"*, one second before *"the crown at (1500,350) turns"*. AT THE PICTURE,
counting the crown's own art against the cooked sheet: a frame at that place with the
wall standing carries **11 of its 299 ink px** — no picture, the same count anywhere in
the window — and the same place after the fall carries **299 of 299**, every px of the
level's own art, unshifted, at its own place. Pinned at the level's own records by three
tests: `entities::tests::the_crown_behind_a_wall_stands_only_after_that_wall_has_fallen`
walks the real machine, state by state, and opens the crown at the tick its rubble stands;
`…::a_wall_is_read_down_from_its_own_chain_and_not_from_a_states_letters` holds the two
terminal rubble states and refuses the mark's own one ("it is not a wall"); and
`…::no_other_accepted_levels_crown_waits_behind_any_wall` measures the scope at the other
three accepted bundles: no `SKALA` anywhere, every crown open from the first frame.

*"IN ITS PLACE"* — MEASURED, AND NOT MOVED. The crown's picture stands at
**x=1 488…1 514, y=332…351** (the placement's (1 500,350) with its frame's own anchor
(12,18) subtracted); the wall's `A_RUN` art stands at x=1 807…1 945. So the level's
crown is **307 px west of the wall's drawn west edge**, 376 px west of its centre, at the
wall's own mid-height — a corridor stop in front of the wall, not in its place. No
authored placement was moved on a guess: the engine keeps (1 500,350), and the reading is
the owner's to make — if he wants the crown in the rubble's columns, that is an authored
placement to re-author, and this engine will follow the record, not the guess. WHAT THE
COLUMN LAW OF THE SAME DAY DID here is worth stating plainly: the west face a body is held
at is now x=1 563, **49 px** east of that crown's own east edge, so a lion stopped in
front of the wall stands AT the crown's place — which is exactly the ground his fifth
scenario is asked from, and why every tap of the recorded route reads from one line.

## A `SOLID` WORD STANDS ITS FACES, WHATEVER PICTURE CARRIES IT

The owner's first word at ENA.03 was "i got some bugs, first walls doesnt
works" (2026-12-12), and the records say why it did. In one sentence:
**every `SOLID` word a level's record writes stands the side faces its
own state's PICTURE draws — stepped, one face per stretch of the drawing
that keeps its edge, at the height the picture draws — and the two side
faces of that state's box only where no art can be read. Whoever owns the
picture decides who is ASKED, never how wide the face is.** With one
family refused by its own letters, the level's painted atmosphere, and one
picture of that family stood back by the owner naming it. The kind's name
never stands a face and never refuses one.

- **The faces are measured off the shipped frames** (`wall_art::measure`,
  2026-12-14, at the owner's controls on ENA.03's opening: his report was
  that the coral there is *too thick* and the tool it walls is out of
  reach): for each row of the state's own frames the outermost ink on
  each side, one face stood for each stretch of rows whose edge keeps
  within `wall_art::EDGE_TOL` = 8 px of where it started, no face spanning
  more than `wall_art::MAX_SPAN` = `lion::BODY_TOP` rows, and a row with
  no ink ending the stretch. The east faces stand on the drawn pixel's
  outer boundary (+1); the mirror and the anchor of `lib.rs::frame_box`
  are the same rectangle `present` paints, so the face IS the ink. `INK`
  is `wall_art::INK` = 40, the same alpha floor `ll_cook::anim::crop_to_
  content` trims by — the picture's edge, not a new number. The three are
  art readings, not tuning, and sit in `tunables::EXCEPTIONS`.
  A state whose frames cannot be read stands its box, which is what every
  `SOLID` word stood before: the fallback is what keeps every test fixture
  of this repository, whose manifest carries no sheets, and any worded
  picture whose sheet cannot be decoded, standing exactly what they stood.
  What that law never armed stays armed the same way for its own reason:
  a `KAMIEN` is a seated stone, so its faces come when it comes to rest
  (`Boulder::side_walls`) and never from the load, and the `blokady=`
  faces are the level's own `walls` records, read by
  `level_build::the_water_the_level_authors`.
- **The height is NOT trimmed.** A word stands faces from the topmost ink
  of that state down, so a wall keeps the height it draws and a body
  still has to go over it. That half of the old box reading is kept on
  purpose, and the owner's own condition asked for it (2026-12-14, asked
  what the wall should become: **"the wall can be as thin as possible,
  but it should be tall enough that the oysters can't be easily bypassed,
  so the wall should align with the plant's stem"**). Thin at the ink,
  whole in height: the two halves of that sentence are the two bullets
  above.

- **The word is read, once, at `wall_faces`.** Who KEEPS the faces
  follows the owner of the picture, and nothing else: a set-piece machine
  keeps its live state's faces so its boundaries swap state by state
  (the law above); a picture no body owns (`level_build::Owner::Plain`)
  stands the faces of the one state its record carries and they stay,
  no different in kind from a `blokady=` line; an animal's word is read
  from its MOVING body (`combat::push_lion_off_bodies` through
  `mechanics::solid_word`) and a seated stone's faces come when it comes
  to rest (`Boulder::side_walls`), so the load stands NEITHER of those a
  second, stationary face. ENA.03 writes the word on five of its
  pictures; two stand faces — the wall's own states and the głaz `GLAZ`
  at (1 880,703), whose box x=1734..1958, y=499..705 is the wall's foot.
- **Why that głaz is the bug.** The rock's own faces ended at y=525 and the
  seabed runs at y≈560: a body at the ground line walked through 35 px of
  open water under a wall the level DRAWS whole, from the surface to the
  sand. Measured, same day: with the foot stone stood, a swimmer pushing
  east at foot 600 stops at x=1702 instead of swimming through to 1926.
  `gadgets::tests::the_solid_word_stands_faces_whatever_the_picture_is`
  pins both numbers and the whole face list. MEASURED AGAIN THE DAY THE
  FACES MOVED TO THE ART (2026-12-14): the same probe, `--spawn 1500,600
  --script w8.0`, still comes to rest at centre 1 702 — the rock's art is
  24 px wide there and its own west edge lands on the box's, so that
  measurement is untouched — while the rock now stands ten faces instead
  of two, hugging the drawing: west 1 734 at the sand, 1 781 at
  y=499..555, and east 1 939 at y=555..611, 1 902 at y=499..555.
- **The exception is the atmosphere, and the level's own records name it**
  (`gadgets::is_painted_atmosphere`): the backdrop family `ANIBACK`
  (*animacja tła*) and the surface film `OLEJ`. Three of ENA.03's 42
  `ANIBACK` placements… — two of them, the coral plant at (305,610) and
  the ship's art at (1 467,0) — and its one `OLEJ` at (1 620,2) carry
  the word. ONE of the three is no longer refused — the owner's word later
  on the day of his list stood the plant, and the bullet below carries it —
  so TWO stay refused at the records: the ship and the oil: the ship's box
  x=1288..1630, y=0..481 walls the mid corridor (measured with it
  stood a swimmer at y=300 stops dead at x=1592 and the level's own ride
  never reaches its mount); the oil film's box x=1619..2241, y=10..60 IS
  the water's line — it begins 10 px above the level's own roof record at
  y=20, and the level authors no water word at all (no `DRECT`, §THE
  WATER THAT IS THE LEVEL OWNS ITS ANIMALS), so nothing there asks the
  surface to stand 40 px lower over an eighth of the corridor; measured,
  it closes the one lane the level's eight `RBLOK` staircases leave at
  the world's edge. The owner's census answer 2 of 2026-12-11 said the
  same of that art — "animated, not ground" — and his words of 2026-12-13
  about this family's first element ("the first one is not solid") are
  cited at the bullet below, which is where he took them back.
- **The plant he pointed at stands, and it is named as the records name
  everything** (`gadgets::is_a_solid_plant`, 2026-12-13, at the same
  window: "here lion should be blocked, find best way to do it, solid
  plant is option", and asked how much of it, "coral whole box"). It is
  the `ANIBACK` placement that draws the plant's OWN art — `aniback_krzak`,
  the *krzak* whose sheet he attached to the ask — and measured over every
  bundle this repository cooks exactly one placement answers it: ENA.03's
  coral at (305,610). Its picture's ink runs from y=206 down to the sand
  at y=611, and its drawn stem is NOTHING like the box: the edges step in
  from x=209 and x=375 at the crown to x=270 and x=308 at the neck
  (y≈478..539), 38 px of stem against a 166 px of box. Twenty-seven faces
  stand it, one per stretch of the drawing. CITED, NOT DROPPED, the
  measurement that opened this: **"the wall can be as thin as possible,
  but it should be tall enough that the oysters can't be easily bypassed,
  so the wall should align with the plant's stem"** (2026-12-14) — and the
  record it overrode is his own answer of 2026-12-13, "coral whole box",
  which is the SHAPE that is taken back, not the standing: the plant keeps
  every face it had, at the same height, and what changes is that the
  faces sit at the ink instead of at the box. What the box made at the
  controls, measured the same day: a shaft 166 px wide, so the tool the
  level hands its lion there — `grabobj_lejce` at (330,500), its drawn box
  x=323..343, y=489..516, taken by the overlap of the lion's own box
  (`items::WorldItem::collect`) — could only be reached by a body STANDING
  inside the wall's own faces, and the accepted opening leg `u3.3,w1.5,
  d3.3,w0.8` (the old prefix) is exactly a body that no longer gets there:
  it comes to rest at centre 276, never at the tool. What the ink makes:
  the neck is narrower than the 64 px body (`lion::BODY_HALF` × 2), so a
  body down there is squeezed to one side of the stem, and the dive of
  `ena-03-reins` — `u3.3,w2.2,d3.3` — takes the tool at centre 304.6,
  foot 500, its east edge at 336.6 across the item's box. Held east
  along the opening lane the body now stops where the drawing is: centre
  177 at foot 300 (UNCHANGED, that depth is the crown's own edge), 220 at
  foot 500, 243 at the sand. CITED, the box reading those numbers replace:
  "held east at any depth to the seabed the body comes to rest at centre
  x=177", one number for every depth, which is what a 166 px face is.
  Crossing at a foot line above the faces' y=206 edge (the accepted routes'
  `u3.3` leg is what carries them over it, and the picture's top ink is
  still exactly
  y=206 — the height is not trimmed) the plant is passed at the surface
  and the tool is reached by diving in from above, `collected reins at
  (333,516)`; and the level authored its `RYBKA` gauntlet exactly above
  the plant, which is what the accepted routes pay or clear with the bolts
  they fly on that crossing. The worded backdrops of SADES.06 and TUNGA.11
  draw other art and stay painted, as does this level's own ship and oil
  beside it: he names elements one at a time, and nothing else was named.
- **What is NOT bent:** every other `SOLID` word in every staged bundle
  stands its faces exactly as above — measured (2026-12-12) the other
  worded pictures are `BRAMA`, `STULBIA`, `KOLUMNA` set pieces and
  ZARIA.01's three `KAMIEN`, and the columns and seated stones keep the
  moving/resting laws they already had; no other accepted level's anchor
  moved by one line.

The family names that CLAIM a machine (`is_wall_family`, `is_mount`,
`is_deathless`) decide who is ASKED and who drives. This law decides what
HOLDS. They are different questions and are kept in different functions.

ONE WORD ABOUT THE CENSUS'S AUTHORITY, and it is the owner's (2026-12-13).
The `SOLID` word is this engine's EVIDENCE for a face, not its authority.
At the window his standing instruction is "for now nothing is solid except
that elements that i mentioned, i will tell what should be solid step by
step", so the authority is the named list — in ENA.03, the wall and its
foot, and nothing else — and the same day took back the one time a family
NAME ever stood a body instead of a word (`creatures::is_a_standing_block`, cited as replaced
at `combat::push_lion_off_bodies`, one day old, his own "Solid AND they
hurt" of 2026-12-12). The list, the measurements it stands on and what it
retires are at gameplay-mechanics.md §Walls and SOLID.

## THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS

A level that places the mount family (`gadgets::is_mount` — ENA.03's
`KONIK` at (4 996,450)) and marks its arrival with a `ZONE` at the
mount's reach east authored a SECOND ride, beside the balloon's and
sharing nothing of its chain (v0.4 order C4, 2026-12-12; the owner's
own word at that animal: "use the reins on the seahorse"). The law
in its one sentence: a body that reaches the mark the level authored,
with the reins in his hand, ASKED WITH THEIR KEY, rides — and the
ride is the GAIT WITH THE LEVEL'S DRIVE UNDER IT.

The parts, each at its record:

- THE MARK IS THE LEVEL'S. `lion::load_mount_ride`
  reads the pair from one manifest and accepts it only whole: the
  placement of the family, a state it names `A_RUN`, and a `ZONE` at
  the mount's box reach east sharing its vertical band (ENA.03's mark
  stands 31 px past the animal's box; its corridor zone stands 157 px
  away AT the wall and is not an arrival ask — `MOUNT_ARRIVAL_REACH_PX`
  is the exception-list reading that keeps that distinction honest).
  The ride has NO further mark of its own: it runs to the level's own
  edge, the face its `world_size` states (CITED AS REPLACED: this read
  once also took the ride's FURTHER mark from the level — its first
  question box past the mark, `MountRide::arrival` cited as replaced —
  where the ride ended; that field is gone, see §THE END HIS OWN ROWS
  STATE, AND THE RIDE WALKS IT).
- THE SLOT IN HAND AND ITS KEY ARE THE OTHER HALF (2026-12-14). The
  ride opens where the mark meets the tool key asked BY THE REINS:
  `step_bodies` says the kit's selected slot to the body every tick
  (`Lion::tell_of_his_tool`) exactly as it says the volcano band
  (`tell_of_his_free_flight`) — neither model carries the other — and
  `step_ride` opens the ride only on that key with that slot in hand.
  THE REINS ARE HELD, NOT MERELY CARRIED: this level's own belt paints
  a LOOPED STRAP at its second frame (`hud/tools.png`, measured against
  ZARIA.01's fly-swatter at the same frame — the two frames are not the
  same picture, so a frame index is a level's art, not a global icon
  table), which is the shape of the one thing the level places
  (`grabobj_lejce`); `ItemKind::Reins` takes that frame and the kind
  whose icon this level does not paint steps out of this level's cycle
  (`Inventory::in_the_cycle`, pinned by
  `the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing`).
  CITED, AND CORRECTED: the earlier reading of those two frames as
  EMPTY made the reins carried-and-never-held and the meet opened on
  the CARRY alone; the level's art says otherwise, and the owner's word
  of this date says what the key does with that slot — *"if is selected
  reins x on seahorse should start animation"* — and, asked whether
  arriving with them still rides, chose the key alone. The ride's
  further half is unchanged: a body at the mark with nothing in hand,
  or with another slot's key, asks nothing
  (`the_mount_answers_the_reins_at_the_mark_and_an_empty_hands_arrival_is_refused`).
- THE MEET IS ASKED AT THE ENGINE'S REACH AROUND THE MARK, NOT AT THE
  MARK'S OWN TWELVE PIXELS (2026-12-16, the owner's word that the
  interaction area for the reins must be larger, docs/JOURNAL.md). The
  seat first asked the `ZONE` extent exactly; this level's zone is
  12 px on a side and its own water floats a swimming lion one px
  ABOVE that box, so no swum lane could ever meet it at the surface —
  the measurement the open question left at `docs/ENA_STATUS.md` on
  2026-12-15 named. The meet now widens the mark's box by the named
  property mount_meet_reach_px (120 px) on every side — deliberately
  the SAME reach the load law above uses to decide a `ZONE` belongs to
  this mount, so one distance answers both adjacency questions. The
  mark's authored extent is the level's and stands untouched, and a
  body clear of the reach asks nothing
  (`the_reins_answer_across_the_marks_reach_and_not_past_it`).
- THE PICTURE IS THE MOUNT'S OWN MACHINE. The `KONIK` is claimed by
  family name as the third spelling of a wound machine (first state
  ungated, its only exit keyed to the level's ask —
  `[A_RUN] A_IDLE(0)=K_GEN1`, the very line the wall law names "the
  ride's ask"). It is held at the load on `A_RUN`'s first row, waits
  for the rider, and answers NOTHING else: a body brushing it asks no
  idle hop (`body_never_asks`), a bolt asks it not (`answer_shot`
  refuses the family — the shot law is the wall's alone). The ride's
  picture runs those same rows for the ride's whole length by the
  record's own named start (`[A_IDLE] A_RUN(0)=AC_BREAK_NEXT` is the
  word for starting `A_RUN`; `Gadget::start_named` runs it at every
  row-machine re-arm — `gadgets::keep_the_mount_running`). The placed
  mount goes out of the world at the meet (`take_mount_boarded` —
  the balloon's `answer_the_mounts_picture` is its twin) and the
  picture is drawn at his feet from the live machine, under his art
  (`present::figure`) — except on a level that states its end in the
  seated-pair art, where his own rows' cells already carry the
  animal and no second mount may stand at his feet under them
  (`Lion::ride_draws_his_own_pair`, the owner's law of 2026-12-13,
  stated under §THE END HIS OWN ROWS STATE, AND THE RIDE WALKS IT).
- THE BODY IS THE MEDIUM'S. The ride takes no art of its own: the
  vertical, the hit-through law and the roof are the level's own swim
  gait (`Lion::step_mount` runs `step_swimming` with the direction
  keys' push taken back). The drive — a constant the code owns,
  `lion::MOUNT_RIDE_SPEED`/`mount_ride_speed`, its header citing the
  record's silence (the animal writes no `physics=` anywhere; its
  500 ms rows are an art clock) — is applied to the body's column
  every tick, east, and the ride runs east because the level built
  its wall (`blokady=` x=5 170, y 0..1000, the full height) with the
  mount on the near side of it and the corridor behind: the face it
  built there cannot also be what stops the ride (`swim_sideways` —
  cited, and kept in full for every body the level carries itself).
  `AC_DUP`'s stand belongs to a swimmer, not to a rider: feet finding
  the seabed stop the feet and the ride runs on. No hit pose
  interrupts the drive — the gait already runs under a reaction; what
  a blow costs, `combat` answers unchanged. While it drives, the view
  runs the level's drive law (`ride_drive` answers the pace to
  `FollowCam::set_levels_drive`). WHERE THE SEATED PAIR STANDS IN THAT
  PICTURE IS THE OWNER'S WORD OF 2026-12-16 ("camera should be centred on
  seahorse after run animation, and should first be centrized fluently
  during of mounting animation", docs/JOURNAL.md): the drive says its
  share, `follow::MOUNT_RIDE_CARRY_VIEW` = 0.5 — the middle — and the
  view comes to that line at the smoothing every other camera move already
  runs with, so the mounting rows carry it there and the run keeps it
  there; no `snap`, no cut. CITED, NOT DROPPED: `RIDE_CARRY_VIEW` (120 px
  of 640) is the share of the ride the LEVEL drives and the player steers,
  the balloon's accepted `ran-01-*` anchors stand at it unchanged, and the
  held view's other law — it comes to a ride and never retreats past it —
  is untouched; only the line the pair is stood at moved, and only for a
  ride the engine itself holds.
- THE RESPAWN DROPS IT. The deflation outranks the ride in the step
  order and `Lion::respawn` clears it with everything else; the
  level's mark and mount stay, and the same arrival answers the new
  life — one law, asked the same way twice.

Pinned end-to-end by `lion::tests::the_mount_answers_the_reins_at_the_
mark_and_an_empty_hands_arrival_is_refused`,
`the_ride_carries_him_through_the_wall_the_level_builds_and_never_
stands_at_the_bottom`, `a_blow_while_ridden_spends_its_cost_and_the_
drive_does_not_wait`, `a_spent_life_ends_the_ride_and_the_level_keeps_
its_mark`, `gadgets::tests::the_mount_and_its_arrival_are_read_whole_
from_the_level` and `the_mount_is_a_machine_asked_only_by_the_arrival`.

## THE END HIS OWN ROWS STATE, AND THE RIDE WALKS IT

A level whose lion's OWN state table walks the change — `[A_FINISH_
LEVEL]` whose one `AC_BREAK_NEXT` exit names `[A_CHANGE_LEVEL]` —
states the first clause of the order an end is asked in, above its
regions and above its edge (the census answer 7, read once per load
by `level_build::states_its_own_end` — its edge therefore ends
nothing, whatever else the level looks like). ENA.03 is such a level
(v0.4 order C6, 2026-12-12; measured over the staged bundles: his is
the only such table — the answer-7 census measured RAN.01's empty of
the word on 2026-12-06 and this re-run agrees). The law:

- THE PAIR IS READ WHOLE OR NOT AT ALL. `lion::load_level_finish`
  accepts the two states only with the exit between them named — a
  finish state without its `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT` is asked
  nothing, because the walk is the record's, not an engine order.
  Each leg runs exactly the ticks its own rows give at their face
  value (`rows::row_clock_ticks`): `[A_FINISH_LEVEL]` is 21 rows
  summing 5 000 ms with `F=0,0 G=0,0` on every row — pure art, so
  by `rows::row_clock_seconds`' own law the art clock IS the state
  clock (600 ticks); `[A_CHANGE_LEVEL]` is nine 4 ms rows — the
  change of the screen itself, 4 ticks, then its last frame held.
  Nothing is invented for either, and no `seq=` word names them:
  the state that runs IS the picture (`Lion::finish_playback`,
  `Lion::running_sheet` — the swim family's reading).
- THE MEET SEATS HIM, AND THE MARK THE LEVEL PLACES ASKS THE ROWS ONE
  EXIT. The owner's law of 2026-12-13 — "after use reins lion should sit
  on seahorse … and slowly swim to the edge of map and should start
  ending movie, short sequence" — and the level's own cells agree with it:
  sheet `0021` is `A_FINISH_LEVEL`'s art and draws lion and seahorse as
  ONE seated figure (21 rows at a 200 ms pace), `0022` is `A_CHANGE_
  LEVEL`'s nine 4 ms rows (read off the baked frames, 2026-12-13). So the
  meet starts the walk (`ride::step_ride` → `Lion::step_finish`, which
  outranks every other verb in the step order and asks no key — except
  that while a mount carries him the leg does not own the tick: the drive
  keeps running it), the pair rides the corridor, and while a mount still
  carries him the finish leg HOLDS its last row — the walk's art clock is
  never allowed to walk its exit mid-corridor. CITED, NOT DROPPED: the
  earlier law started the walk at the far face, and the fire cycle a meet
  caught running outlived it, the rider posing and throwing along the
  ride line (`ena-03-gaps` recorded (5 172,548)…(6 162,568) the same
  day); this law ends that cycle AT the meet and refuses a pose to a body
  in the level's last rows (`lion/fire.rs::poseable_state`).
- WHERE THE RIDE ENDS IS THE REGION THE LEVEL STANDS AT ITS OWN
  CORRIDOR MOUTH (2026-12-16, later the same day). The owner's word at the
  window, his hand drawn across the picture from the meet to the right edge
  of the screen: the ride ends at the end of that line, close after the
  reins are used — about one screen east of the meet, not the corridor's
  whole length. The level marks that place itself: `MountRide::
  corridor_face` reads the level's `ZONE` regions east of the meet and
  BEYOND the meet's `MOUNT_ARRIVAL_REACH_PX` (a region that far from the
  animal is not another way to START a ride), takes the nearest such
  region's east face, and the drive ends a body half short of it — ENA.03's
  band at (5 170,0,5 300,1000) gives x=5 268, 218 px and about two seconds
  of water. A level that places no such region keeps its `world_size` face
  as the ride's end, exactly as the edge reading of an hour earlier shipped
  it, and there the seated pair's rows walk their ONE recorded exit:
  `[A_CHANGE_LEVEL]`, the change
  itself, the level's word, its `level_end` film and the chain. The load
  says it with the rest of the ending reading (`the ride reaches the mark
  the level stands at its own corridor mouth`). CITED AS REPLACED, both
  readings of that same day, in order: the level's own edge, its `world_
  size` face at x=7 468 — some twenty seconds of riding — and before it the
  nearer-mark reading, for 2026-12-13 to this word the ride
  ended at the thing the level itself stood EAST of its mount — its first
  question-box placement past the mark (`entities::is_surprise_box`, for
  ENA.03 the box at (6 515,160)) — `ride::MountRide::arrival` cited as replaced,
  a reading of the owner's earlier word and a recording he named
  (`OvbbJTmp79I`, 26:02–26:21); that field is gone from `MountRide`. That
  reading had itself superseded, the day before, the C6 law in which the
  corridor's end was the far face the level's own records state. CITED,
  NOT DROPPED, the C4 reading of the second `ZONE` — that it relates to
  nothing placed, is 126 px past what a mount's reach is, and so is not an
  arrival ask: true of the MEET, which is what that sentence measured; the
  same region is read now as the ride's far end, which is where the wall
  and the corridor it opens on are (docs/JOURNAL.md, 2026-12-16). A ride in a level
  that states no such walk just keeps riding — to its own mark if the level
  places one, to the world's own clamp if it does not: no
  level gets an end it did not state. Whether the pair sitting once,
  holding, then crossing a screen of water reads as the level
  letting go is the acceptance window's.
- THE END SHEET IS ONE PICTURE AT ONE PLACE (2026-12-16). The same word at
  the window named the other half: the lion hangs in the water apart from
  the seahorse, the two out of sync. Measured at `0021` before that law was
  written, the 21 cells' recorded origins (`SpriteFrame::anchor.left`) run
  from +48 px down to −11 across the getting-on and back to +50 on the last
  row — those cells were placed for a screen-space sequence, not for a body
  — so drawn each at its own origin the ANIMAL in the art stands up to 50 px
  off the body the physics drives and jumps sideways as the rows change.
  Every row of an `A_FINISH_LEVEL`/`A_CHANGE_LEVEL` sheet is drawn instead
  at ONE horizontal registration — `LevelFinish::pair_registration`, the
  recorded origin of the row the ride runs, the first seated row — asked by
  `Lion::his_levels_end_registration` at `present::sprites::lion_sprite` and
  only while those rows are the picture. The vertical stays each row's own:
  measured the same day, every row's own origin already stands at its own
  ink's bottom, which is one consistent registration already. Nothing is
  measured off the ink here: the registration is a recorded number from the
  row the ride actually runs, and a sheet this load has no row for answers
  `None` and keeps each row's own origin.
- THE SIT AND THE MOVE ARE TWO BEATS (the owner's word
  of the same day): the animation of sitting on the seahorse and the
  animation of moving are separate, and the model is turned to face the
  level's right edge. `0021` is ONE figure for both, so it is played in two
  beats — the getting-on frames (the lion drawn wide, reaching, the sheet's
  widest rows) run ONCE at the meet and the mount NEITHER DRIVES NOR
  DRIFTS until they are out, and only then does the compact seated cycle
  (the narrow rows) come round again while the pair rides. `LevelFinish::ride_cycle_start`
  reads that split off the sheet's own drawn widths (the compact tail no
  wider than seven-tenths of the widest frame is the cycle, the wide frames
  before it are the way on, played once), and `Lion::still_boarding_the_-
  mount` holds the body for `LevelFinish::board_ticks`, the rows before it:
  `Lion::boarded_at` stands it at the meet, the pair's place while climbing
  on being the animal's. CITED AS REPLACED, the first half of that law
  withheld only the DRIVE, and the water then carried the pair east some 300
  px while the getting-on frames still ran — the pair sliding away from the
  animal while its own art still showed it climbing on, the other half of
  what read out of sync.
  The pair is TURNED to face where it is going (`Lion::running_his_levels_-
  end_on`, `present::sprites::his_picture_is_mirrored`): unlike every other
  sheet of his, these two cells are authored LEFT-facing and are drawn
  turned by his facing rather than sliding backwards. CITED AS REPLACED, the
  old `finish_playback` ran the whole row list on one even cycle, so the
  pair visibly got back on every cycle.
- THE WORD RAISES THE SAME DOOR THE OTHER ENDINGS RAISE. When the
  change's rows are out the level's word stands (`level_finished`)
  and `combat::answer_the_levels_endings` raises `level_change_
asked` — no new run state, no per-level branch; the `level_end`
  film and the win chain belong to the flow that already runs
  (`walk_level_end`).

Pinned by `level_build::tests::which_levels_state_an_end_of_their_
own_is_what_their_records_write` (the third shape, at the real
bundles), `combat::tests::the_far_face_ends_only_the_level_whose_
records_state_no_end` (ENA's face now ends nothing), and
`lion::tests::only_enas_lion_states_the_end_his_own_rows_walk`,
`the_finish_walk_is_read_whole_at_the_records_own_numbers_or_not_at_
all` (which pins the pair's one registration too), `the_ride_ends_at_
the_corridors_mark_and_walks_its_own_end`
—which stood as `the_ride_at_the_corridors_far_face_walks_the_levels_-
own_end`, then `the_ride_ends_at_the_mark_the_level_places_and_walks_-
its_own_end`, then `the_ride_ends_at_the_levels_own_edge_and_walks_its_
own_end`, one name per retired reading —
`the_meet_seats_the_pair_and_no_pose_outlives_it` and
`a_ride_in_a_level_that_states_no_end_walks_no_exit` (its earlier name
`a_ride_in_a_level_that_states_no_end_keeps_riding_at_the_face` — refs-check: named exception,
it stands for the retired reading of that same day). The
mount and its marked arrival are read whole at `gadgets::tests::the_mount_-
and_its_arrival_are_read_whole_from_the_level`, which also holds that
stripping every box east of the mount still reads the ride whole — the
ending is the mount and its mark, not a placement down the line.

## The climb poses play their authored rows and nothing else

The climbing body is drawn by the authored climb states — `A_WSP` (sheet
`climb`) for ladders, `A_WSP_LIN` (sheet `climb_r`) for ropes, the
gripped kind choosing which — and the engine's construction laws around
them are strict. The poses play their authored row clocks untouched
(`A_WSP` 2200 / `A_WSP_LIN` 1700 row-ms at the ÷4 state-feed clock:
0.55 s and 0.425 s a cycle), and NO climb pose is ever played faster to
reach a pace: rows at 26 ms each do not read as a loop, and the notes
keep that floor (~40 ms) — an experiment that sped the pose was exactly
the "cut" animation the player reported. No speed is written beside the
animation any more, and that is the point: one was — 150 px/s — and at
a half-second pose cycle the body rose nearly four times as fast as the
frames pulled, so the lion climbed past his own hands. What a pace IS
here — measured off the pose, the forty-plus-five floor under an
offered one, the travel-per-cycle licence — has ONE home: the
[climb law in gameplay-mechanics](gameplay-mechanics.md); it is a game
law, not a construction one. The engine-side knob for checking it:
`--climbs-down` starts the level with its ladders and ropes already let
down, and the grip names the pace it took.

## A held look gesture is played once, then held

Up held on the ground away from a climbable plays the authored look-up gesture (`A_LOOKUP`, sheet
`look_up`); Down held is the authored crouch (`A_LOOKDOWN`, sheet `look_dn`). The construction
rule is the same for both: the rows play ONCE at the state-feed clock — `look_tempo` is the ÷4
every other authored state here runs at, ~0.4 s in for the look, ~0.3 s to settle for the
crouch — and the look is then HELD while the key is held. Neither moves anything. The authored
state says the hold in one row: `WAIT !K_DOWN`. The reason a repeating hold fails is a repeating
wait that returns to frames WITHOUT the thing it waits with — the crouch back through standing,
the glance back through level eyes — the same fault already refused for the Walkman (see
[audio](audio.md)); `a_held_look_gesture_holds_its_look_instead_of_cycling_it` pins the one-pass
then-hold.

The crouch was once INVISIBLE through a name bug worth keeping as a warning: `lion_sheet_name`
named the sheet `look_down` while the cook writes `look_dn`, and an unknown name falls back to
the walk art — a crouching lion was DRAWN walking.
`every_lion_state_names_a_sheet_the_cook_actually_writes` now pins every name in that table to a
sheet the level actually has; the template-matching check on a squat shot answers frame 1 of
`look_dn` at error 0.0/255 where the walk sheet scores 46.1 (recipe in
[testing and harness](testing-and-harness.md)). The Down-held blow rises from this stance
(`A_LOOKDOWN(4)=K_FIRE,K_F1` starts `A_FIGHT_DOWN` from row 4 of these rows) — that is a combat
law, in [gameplay mechanics](gameplay-mechanics.md).

**A LEVEL THAT WRITES NO LOOK RECORD IS ANSWERED THE GROUND IT HAS** (2026-12-14, at the
invisible lion of ENA.03). The two poses above are the ENGINE's, not states every level writes:
ENA.03 spells no `A_LOOKUP`, no `A_LOOKDOWN` and no stand, so both reaches of the name table came
up empty and the pose asked no rows and no sheet — it drew NOTHING. Both arms now reach past the
look to the level's stand and then to the frame its walk stands on, which is the reach the air
pose has always taken (`Action::Air` → the walk's held frame), and the picture half asks the same
order (`Lion::running_sheet`) so the pose can never be a body with no art or an art with no body.
What the level does have is what is used: its own `A_LOOKDOWN` before any of it, and the hold at
its last row unchanged — only the SHEET of a pose the level never drew is its ground picture, and
that is the same cell its walk stands on, so one state keeps one body
(§[A lion's sheet is the word its own state writes](#a-lions-sheet-is-the-word-its-own-state-writes)).
AT THE MOMENT HE ARRIVES, NEITHER OF THOSE REACHES IS ASKED FIRST: at a water level's bottom his
feet are answered by the state the gait's own `AC_DUP` word names (`[A_STAND]`), and the crouch
and the glance are played from that record while its rows run — the water law, §[the water that
IS the level](#the-water-that-is-the-level-a-medium-read-whole-from-the-lions-own-states).

## THE PICTURE IS A FUNCTION OF THE SIMULATION, NOT OF THE FRAME RATE

This is the engine's determinism law, written once here; every other doc points at it. Physics
AND the row playback run on a fixed 120 Hz step with a render-frame accumulator (clamped
substeps); only the FRAME loop runs on the window's clock, and the two are kept apart on purpose,
so the feel — and the picture — is the same at any frame rate. A run whose END is counted in
steps takes the further step: there the frame loop does not pace the simulation at all, it is
handed a whole frame of ticks (`MEASUREMENT_STEPS_PER_FRAME`, against the played run's
`MAX_STEPS_PER_FRAME`). That is safe only because the batch is not the world — one scenario,
byte-identical logs at 1, 2, 4, 8, 10 and 20 ticks a frame and on the wall clock (verified
2026-12-05) — and the law, the door and the cost are stated once in
[testing and harness](testing-and-harness.md). Ground is the cooked polylines as
one-way swept surfaces; the tuned jump-feel constants are still game law in
[gameplay mechanics](gameplay-mechanics.md) — as DEFAULTS now: each stays in the module
that owns it, and one ordered door (`crates/ll_game/src/tunables.rs`: code <
`config/game.ron` < the loaded level's section of `config/levels.ron` < `--tune`) is the
only way to tune them. Every golden and accept pin runs at the shipped values, which
`config/game.ron` states exactly as the code states them — a tuned run is a different
game, pinned nowhere. Even the camera's smoothing —
`1 - exp(-rate·dt)` — is fed the simulation's dt and not the frame's, so the view moves with the
world it is looking at.

The physics tick is the only clock. Nothing in the world advances on the frame's wall clock: no
state, no respawn, no animation row, and not the end of a run. The row playback advances by
exactly the steps the loop actually ran, counted off `phys_steps` — one multiply of the whole
count, so a frame of 6 steps and two frames of 3 give the identical animation time to the bit.

Why it had to be this way: the ROWS — the lion's walk cycle, every animal's, the water of a fall,
the sparkles, the boulder's roll — once advanced by the wall clock of the frame loop. Two runs of
one `--steps` scenario therefore ended on different pictures on a loaded machine, which quietly
broke the promise `--steps` makes in its own help text, and a hitch or a 144 Hz panel changed how
the game LOOKS — the walk tempo with it — even though the physics was identical. Two more things
rode the FRAME boundary and came off with it, and these changed the WORLD, not just its picture:
falling out of the bottom of the map was answered once per frame, so after the drop the lion kept
falling a few more steps on a slow frame than on a fast one (measured: `--script "w6"` from
(300,650) goes below y=700 at the same tick every time, but was answered at step 149 in one run
and 150 in the next, and the two ended 0.2 px apart at step 1100); and the loop and the exit
check each answered "am I done?" their own way, so the run stopped ON the scripted end or one
step short of it, at the frame boundary's choice. A fall is now answered on the tick it happens —
like the out-of-energy respawn next to it — and ONE `sim_target()` number is both where the loop
stops and what the exit reads (`a_scripted_scenario_ends_on_one_exact_step`). That is what makes
"the picture at step N is the same picture in every run" true rather than mostly true.

The check: one `--shot` command run unloaded, pinned to one core, and under 16 busy-loops hammering the machine (and nice-19) yields the same sha256 in all three; before the law, idle, water and the plants animated at the frame rate of the machine and the files differed. The scenario that was a coin-flip — `--spawn "300,650" --steps 1100 --script "w6"`, the pit west of spawn: fall, respawn, walk — is every run / one file at BOTH boundaries now (`ef398bac…` ×4 at 1100, `b66bfb6a…` ×4 at 720) where it hashed 3 ways before. This is the check that makes every other `--shot` comparison in the docs worth trusting; the commands are recipes in [testing and harness](testing-and-harness.md).

## The lion's rows may name themselves by no word this engine asks by

The load asks the lion's script by state word first and sheet word
second (`playback::find_timeline`) — that order is the law every
accepted level stands on. RAN.01 answers neither for its ground
poses: its lion script calls them `A_STAY`, `A_WALK_FWD` and
`A_WALK_BKWD` on a sheet it calls `uj09` (measured 2026-12-06 over
all thirteen bundles — it is the only record that reaches here). A
level whose lion rows are unknown is not a level whose lion has no
walk: the rows themselves say what they are, in the shape of the
key map. One pose answers `K_FWD` and `K_BKWD` with two states,
each of those answers its own release (`!K_FWD`, `!K_BKWD`) back to
that pose, and none of the three answers `K_UP` or `K_DOWN` — and
that last clause is not decoration: RAN's AIR pair (`A_FLY_WUL` and
its steers) answers the two direction keys in exactly the same
shape and IS a ride, not a walk, and the ride is read from its own
chain (the RAN.01 census answer 5, `docs/roadmap/v0.3-0.9.md`).
`playback::walked_and_standing` holds that reading; the load reaches
it only when both primary lookups miss, so no level that names its
walk is re-read, which the ZARIA goldens and recipes prove
unchanged. (Pinned by `playback::tests::the_walking_pair_the_direction_keys_write_is_that_levels_walk_and_stand`.)

## The balloon ride runs as the chain of states the lion wrote

`lion::step_ride` runs the chain `load_balloon_ride` read (§The lion's
rows may name themselves by no word this engine asks by): one phase per
state, and every number that moves him is THAT state's own `F`/`T`/`G`
— the `physics` the cook carries on each `StateTimeline`
(`ll_cook` FORMAT 43). Measured from `assets_cooked/ran-01` and pinned
by `lion::tests::the_ride_runs_the_chain_his_own_states_author`: the
walk to the balloon is `[A_GO_TO_BALON_L/R]`'s `G=400,0` under `T=90`
(a held key is not what walks him); the flight is `[A_FLY_WUL]`'s
`G=0,0` (a balloon holds no fall), steered by the states its OWN
transitions name — the records write `F` UNSIGNED (`F=1000,0` on both
`A_LEFT_WUL` and `A_RIGHT_WUL`), so the sign is which state the key
opens, `[A_LEFT_WUL]` under `K_BKWD`, never a direction this engine
guesses; the thrust is `|F|` under that state's `T`. Row counts are the
caller's ticks, and BOTH halves of the balloon cycle are stated at the
same clock: `rows::feed_clock_ticks` for the walk's arrival and the
boarding chain, `rows::state_ticks(·, TIME_FEED_SCALE)` for the set-down —
the ÷4 every authored `.MOV` duration is written at (§Row grammar: `.MOV`
numbers, mirroring, and the row clock), and each half's picture plays at
that same one call (`rows::Tempo::StateFeedFrom`), so the state and its
art end on one tick. RAN writes 46 rows of 400 ms on BOTH — `[A_GO_BALON]`
up and `[A_LADOW]` down, the same 62 × 107…206 balloon sheet run backwards,
2 208 ticks of standing at a balloon each at their face value and 552, 4.6
s, at the state feed. THE WALK-BACK HALF IS NOT THE AUTHORED PAUSE IT LOOKED
LIKE (the forty-second word, 2026-12-09, at the same boss: "animation of
back to ballon after fight is too slow"): the cycle is one picture — walk
to the balloon, board, inflate — and a 18.4 s pause in the middle of a walk
reads as a wait and not as a lion climbing aboard. Forty-first word ago the
same reading was taken of the leaving half, because the bird's stage queues
behind THAT state; the walk-back queues behind nothing in the level, and it
was asked by the player's own word, which is what outranks it here. CITED,
NOT DROPPED: the same 46 rows, in the same order, once, on both halves, and
one clock for one cycle is the rule the row grammar already keeps — a level
whose ride OPENS on the balloon is opened ABOARD it (`open_ride_in_air`),
so no accepted route of this sky ever ran at an inflation's face value.
`rows::row_clock_ticks` — the face value, the clock the Walkman sit is
counted at — stays what the states whose picture IS their length use, and
`rows::feed_clock_seconds` sits beside it precisely because the pair is the
question every caller of the two asks. The roof is the level's own `sufity=`
line asked of the body band (the ride's top is
the one the level wrote for the air; the interior `blokady=` are not
asked mid-ride). The way out is a popped balloon's word alone, raised
at the clock of the pop's own row (`entities::pop_signal_delays`); the
descent is `[A_START_LAD1]`'s `G=0,200` — to its level's own mooring
where that arena moors one (above), and to the ground where none does.

Two orders sit under it, both stated where they run. **ONE GATE FOR EVERY
MEET: A BALLOON IS ASKED ONLY WHERE IT HAS SOMETHING TO FILL** (the user,
2026-12-10: "health restoring baloon shouldnt react when lion have full
hp"). His energy, on foot or in the air — the reference build's own pickup
gate, PR-536, unchanged — and since the word of 2026-12-11 about the one
health there is ONE energy to be full of (§The hit surface of the ride is
the whole balloon with the lion under it, and what a blow spends is the
lion's own energy), a full bar *is* a full health, and a
balloon that bursts while filling nothing is the reaction the word
refuses. CITED, NOT DROPPED (the RAN.01 census answer 5, and the reading
this repository kept for it: "while the ride carries him a balloon he
reaches pops whatever his energy", because the class script answers the
meet signal with `A_DEAD` ungated and the chain a crown called was read to
end only at that pop's word): it was kept on that last clause alone. The
clause is what the next word measured out — see **A HEALTH BALLOON ENDS NO
RIDE** below. Refusing the meet takes no ending away in any case: the
refused balloon is not spent, it hangs whole and is asked again the next
frame, and the first blow that hurts the health gets its act; every ride
this level has runs its volcano band, which spends that health on its own
columns (the accepted `ran-01-ride-edge` pays six). What the word was
about, measured on the level's own `BAL` at
(13 330,300) before anything changed: a ride HIS OWN CROWN called — the
post-boss ride, and any ride called at one of the band's crowns — burst
that balloon at a full bar, filled nothing, and raised the landing word
that chain was read to end at, setting him down in the middle of the sky.
Same placement, same frame, one line of `present`'s belt apart:
the LEVEL's own ride was already refused that meet. One rule now, every
case that meets it. (Pinned by
`combat::tests::a_health_balloon_a_called_ride_reaches_at_a_full_bar_-
stays_hanging`, run on the shipped chain from the arena's plate: nothing at
the full bar; one blow later, the fill, the pop, and no word.)

**A HEALTH BALLOON ENDS NO RIDE** (the user, 2026-12-10, asked which of the
two readings to keep — the record's, or this engine's: "Never end the ride
at a balloon"; the words before it, at the same sky, were the complaint,
"still sometimes animation of leaving baloon is invoked after get health
restore baloon"). The word a popped balloon's `A_DEAD` writes on its row 6
— `6,100,GEN K_GEN2` — is a LANDING word: `[A_FLY_WUL]` reads it toward
`[A_START_LAD1]`. It is raised at no lion who is riding, whether the ride
is the one the level opened in its own sky or one his own crown called —
one rule for every case that meets it, where the code used to branch on
which ride it was. A balloon that has just filled the bar is not where this
level's sky ends. CITED, NOT DROPPED, and the record keeps everything else
it writes: the pop still plays its rows and its art and spends the
placement, and on foot the word is raised exactly as the record reads it
(a lion on foot has no ride for it to end). The chain's endings are the
level's own and are pinned where they are written — `Lion::ask_to_be_set_down`
raises the flight's own word when the level's ground and its own bird are
under the ride at its arena, the crowns hand the sky back and take it at
the band's two ends, and the level's far face ends the rest. (Pinned by
the second half of
`combat::tests::a_health_balloon_a_called_ride_reaches_at_a_full_shell_
stays_hanging`, and by `combat::tests::a_balloon_the_drive_reaches_fills_
the_shell_and_the_ride_flys_on`, which keeps the on-foot half of the
record. The refusal says itself out loud once per balloon — `answer_the_
balloons`'s `log::info!`, naming the word and which ride it was refused
at.)

The older half of that order is what the word of 2026-12-11 collapsed: the
RAN.01 census answer 5 read the meet as popping **whatever his energy**,
and with ONE health that is the same question as the on-foot gate — the
two readings now ask one number, and there is no second pool a full bar
could be hiding. What the census's reading keeps, untouched, is the rest
of it: the heal answers wherever it can, and a balloon is asked only where
the health
has something to take it. A
blow does not
interrupt the ride (its counters tick, its cost is paid, no hit pose is
drawn over the balloon) and death outranks it (the deflation runs
above `step_ride`, the respawn drops the ride). A ride **the level
opened** is a second case, cited against the same record: nothing in the
lane takes that balloon away — a `BAL` placement it flies past is met for
the fill alone (`Lion::ride_driven`), because the drive has endings of its
own (the level's own ground under its own bird, the level's edge) and the
first pickup, at (3424,252), ended
the flight 9.3 km short of the first crown. That ending was read as the
crown-called ride's only way out; the word of 2026-12-10 above refused it
for every ride, and what ends that chain instead — the plate, the crowns,
the far face — is named there.

**The meet, and what it does to the animal on the other side** (the
user, 2026-12-07: "all ballon must be hitable", "birds shouldnt block
ballon, they have animation of death after hit"). While a balloon carries
him, bodies are met by `combat::answer_the_balloon_meet`, not through the
animal's own gesture — `answer_their_blows` asks nothing of a riding
lion, since a bird that never chose to attack would otherwise be
unhittable, and its bite would be a second payment for one touch. The
meet is the whole balloon's box against the body as it stands, and all
three of its answers come from records:

- the ONE HEALTH pays the member's authored `damage=` at the level's own
  price scale (never his energy; `Lion::hit_in_the_air`, the same amount
  and the same grace window as a blow on foot —
  §The hit surface of the ride is the whole balloon with the lion under it;
  one payment per continuous
  touch);
- what being hit does to the animal is what ITS OWN states say: a member
  whose states answer an `AC_ENEMY…` word with its `A_DEAD` is ended by
  the meet and plays those rows (`Creature::dies_when_met` — all five
  `ptaki.des` birds, the feather burst their `gptak_ra_uj03`/`_uj014`/
  `_nowy03`/`_drugi04` sheets draw), while one that writes a reel keeps
  the reel and one that writes nothing — all 184 clouds, `transitions:
  []` — is answered nothing and hangs where the level put it;
- and no body is ever a wall to the ride: `push_lion_off_bodies` asks
  nothing of a riding lion, so a bird's body neither stops the drive nor
  shoves it off its line.

A BIRD THE STREAM SENDS IN AGAIN IS A NEW BIRD — EVERYTHING THE LIFE IT
SPENT CARRIED GOES WITH IT (the user, 2026-12-08: "birds not die with
animation after hit", with `gptak_ra_uj03`, `gptak_ra_uj014` and
`gptak_ra_drugi04` attached: the feather-burst sheets this level does cook
and this engine had stopped playing). The meet is ended through
`Creature::hit_by_lion`, whose per-blow budget is what keeps one meeting
from being ten: `combat::BALLOON_MEET` is ONE id for the whole balloon,
and a struck creature remembers the id that last reached it. Left alone,
that memory outlived the bird: a bird ended once took the balloon for the
rest of the level — its `damage=20` paid, its body flown straight through
his, its `AC_ENEMY → A_DEAD` never asked again. Measured on the recorded
`ran-01-sky` route: ten birds ended in the first 1 200 px and 67 meets
that ended nothing. So `Creature::come_back_into_the_flock`, which already
gives back the life the record wrote and re-arms the window, re-arms the
budget too — a bird the flow sends in again is the same record's answer,
askable again. Measured on the same route after it: 99 birds ended, 66 of
them paid, the 33 that did not meeting a balloon whose own grace window
was still running from a nearer blow. (Pinned by
`creatures::tests::a_bird_that_comes_back_is_ended_by_the_next_meet_and_-
plays_its_death_again`, which asks the meet twice and reads the state name
its picture is drawn from — `A_DEAD` — in between.)

**STAGE ONE OF THE SKY — the level opens the ride itself** (the user,
2026-12-07; playability over the literal record-reading, AGENTS.md
invariants). A level whose lion states author a balloon ride — measured
over every bundle, only RAN.01's do — opens ON the balloon:
`world::load` calls `Lion::open_ride_in_air`, and `step_deflation`
re-opens that ride at the marked spot when the next life's deflation
ends. The spot is the descriptor's x at **the line the level hangs its
own balloons at** (`level_build::the_line_the_levels_balloons_hang_at`:
the west-most placement of the balloon class — RAN's `BAL` at (3424,252)).
CITED OVERRIDE: its `pozycja=40,200` is a point inside the cloud wall the
level places there — `chmury.des`'s 184 members picture down to y=116 and
the ride's box reaches 100 px above his feet — so the stage would open by
losing the balloon to a cloud the player has not seen yet; measured on the
same keys, 252 clears that wall by 34 px and the ground under it by 46.
The records this overrides are cited, not dropped: RAN's chain opens the
ride at a turned crown, walked to at `[A_GO_TO_BALON]`; §ON FILM Q1 (2026-12-07) first
kept that opening — and BOTH recordings' first frames show the balloon
aloft, §C1 argued the walk is the west half's design. The user's word
settles it: the sky is the level, its first stage flown from the start
(birds west-bound to meet you, up/down yours, the first `KORONA` your
checkpoint), and the walked chain stays exactly where the records put
it — as the way a *crown-called* ride opens. A `--spawn` scenario is the
other half of one rule, not an exception to it: that flag names a spot
precisely to skip the opening chain, and for this level the opening chain
IS the ride — so a scenario begins on foot where it says, the chain still
read and armed for the crown that calls it, and the balloon line moves
nothing it named. Pinned together by
`opening_flow::the_opening_ride_belongs_to_the_opening_not_to_the_level`.
What the driven ride runs by is still only the records: the drive is
`[A_RIGHT_WUL]`'s `F=1000,0` under its own `T=90`, asked by the engine
instead of by `K_FWD`, and a driven climb or dive keeps that same forward
line under `[A_UP_WUL]`/`[A_DOWN_WUL]`'s own caps. A ride *called from
the crown* keeps the four keys.

**THE RIDE STEERS FOUR WAYS AND THE VIEW KEEPS ITS OWN PACE** (the user,
2026-12-07: "make possible to move baloon in all direction during camera
move, other words camera should move forward in own pace and meantime
should be possible move baloon independly, and ballon moving shouldnt
have influence on camera moving" … "when the camera catches up to the
character from the left, it should stop; at the same time, it shouldn't
be possible to stop the camera simply by placing a balloon at the left
edge of the screen — the character should then be pushed"). CITED, NOT
DROPPED: this stage's first word closed the ride's `K_FWD`/`K_BKWD` gates
— "balloon should go forward without pressing button, only possible is
controlling up and down" — and the forward half of that word stands
untouched: nothing held IS `[A_RIGHT_WUL]`, the engine asks it, and its
numbers are the record's. What moved is WHO carries the forward pace.
While a level's ride flies outside the stretch its own lava spans — the
band's two lines, and who is handed the ride between them, are §THE ARENA
IS THE PLATE THE LEVEL LAID UNDER HIS STONE — `Lion::ride_drive` says the
pace
its own record caps the drive at (RAN's 90 px/s, `[A_RIGHT_WUL]`'s `T`)
and, when the LEVEL is holding the ride, WHERE that ride stands in the
picture (a share of its width: the balloon's `RIDE_CARRY_VIEW`, the
engine's mount ride at its middle, §the mount ride above) — a drive asked
and answered
with no forward speed, which is a ride against a face of its own painted
ground; `follow::FollowCam::set_levels_drive` hands that to the camera,
and the camera's horizontal axis then runs on it and on nothing else. The
followed path is not asked for that axis at all: its lead is an answer to
the followed body's speed, and asked of a carried ride it feeds itself —
the view creeps, the caller carries the ride, the carried ride paces the
lead — and the picture's pace comes out of the balloon, not out of the
record. Three
consequences, one for each of the user's sentences: the frame advances at
the pace whatever the ride does, its own speed forward or back moving the
view no more than the pace asks; a ride that falls behind the picture is
HELD at its left edge and not left behind by it, so parking a balloon at
that edge cannot stall the view — it is carried. Which line it is held at
is the second half of the same word: the thirteenth sitting added "control
should give possibility move forward and back (still with auto move
camera)" (2026-12-08), and a ride pinned at `FollowCam::ride_carry_line`
— the view's left edge plus `ride_carry_view` (120/640) — answers no back
key at all, because its own drive can take it back exactly as far as the
view pushes it forward there. While the LEVEL drives and its own ground
does not hold the ride, the frame loop therefore keeps him from passing
`FollowCam::ride_back_line`: the left edge plus `RIDE_BACK_EDGE_VIEW`
(30/640), 90 px of a 640 px view that are the player's. (The ask is one
call today — `FollowCam::his_pictures_west_face`, the paragraph below, which
answers the same line for a view the band has told to hold its ground.)
`ride_carry_line`
is what it was — the line the view comes to a ride the LEVEL is holding,
where it stops and nobody is pushed through the rock — and CITED here, not
dropped, because the same word of 2026-12-07 asked for both: the pushed
balloon and the steered one. The one
thing the view stops for is a ride the LEVEL holds, where it comes to him
and goes no further and nobody is pushed through the rock — the accepted
picture of the first tree (`ran-01-sky`: the drive stops at x≈1 745,
"ride stops couse blocks on tree and that is ok"). Inside the volcano
band a ride is the player's whoever called it, crown or chain, and then
`ride_drive` says `None`: the view follows him as it does on foot — under
the band's no-ground-back ask above — and nothing is pushed. Outside that
band the same ride is the level's again, its record's pace running, and
that is the case this paragraph's push law is about. A ride the ARENA has
taken says `None` too, at its beginning line, which is the
thirteenth word's "camera should follow controled baloon". Because the
level's drive and the player's forward key raise the SAME record state,
the arithmetic of the key was the level's too — and the fifteenth word
refused what that arithmetic leaves the key worth: "when i trying press
button to move forward ballon not run forward, it is only 'pushed' by
moving edge of screen" (2026-12-08). The forward half of the thirteenth
word's "possibility move forward and back" had never been worth anything:
pressing the key that opens the state the engine already runs for free
capped at the record's own `T`, which is exactly the pace the view runs
at, so the balloon sat at its place on the screen and only the scrolling
moved it. CITED, NOT DROPPED: `[A_RIGHT_WUL]`'s `T=90` stays the DRIVE —
nothing-held is that state at that cap, the view keeps that pace
(`ride_drive` says it whatever the keys do), and the backward state keeps
its own `T` unchanged. What the engine adds is a named property,
`RIDE_FORWARD_BOOST_PX` (90): a forward key the PLAYER holds rides the
drive plus the same again — world speed 180 against a view at 90 — worth
90 px/s of the 640 px view, the mirror of the 90 px the back key's edge
won. Chosen by measurement: `ran-01-ride-edge`'s east leg, 14 297 px of
held key, goes from ~159 s to ~80 s of flight. The boost is a held key's,
asked the same way whether the LEVEL drove the ride or a turned crown
called it — one rule for every case that meets it. (Pinned by
`follow::tests::the_levels_drive_keeps_its_pace_and_carries_a_ride_that_-
lags`, `follow::tests::a_ride_the_level_drives_keeps_the_room_its_back_-
key_is_worth` and `lion::tests::the_balloon_takes_its_horizontal_keys_and_the_-
level_keeps_the_pace`, which states the view's pace while the key is held.)

THE PICTURE'S LEFT EDGE IS A FACE OF THE MAP WHERE ITS VIEW GIVES NO GROUND
BACK (the user, 2026-12-10: "when autoscroll is off shouldnt be possible go out
of map on left edge"). Measured on the shipped level's own sky route before
anything was written: inside the volcano band that view stands still — x=13 441
while the ride is the player's four keys — and a held back key carried the
balloon from x=13 472 to x=11 089, 2 352 px WEST of a picture that would not
follow it, on ground no player could see, with the world's own face eleven
thousand px further west. A view that may not run west has no west limit for its
target at all except the world's edge, and in a level whose map is 28 880 px
that edge is nowhere near the picture: what the player is given is a body that
leaves the map without ever meeting a face. So the frame loop asks ONE question
of the view, `FollowCam::his_pictures_west_face`, and it answers for the two
cases that never give ground back and for no other: while the LEVEL drives a ride
it is not holding — the pushed balloon above, unchanged to the px — and while the
band's `keep_his_ground` holds. The line is the same one in both hands:
`ride_back_line`, the left edge plus `RIDE_BACK_EDGE_VIEW` (30/640), the room
the word of 2026-12-08 measured for a back key. One rule, both hands, because the
picture's edge is the same edge whoever holds the keys, and the 30 px past it are
the player's either way. A view that gives ground back answers nothing and needs
nothing: it comes with its target and the map's own edge is the face, which is
every level's foot work and every level that throws no lava.
* **This line only ever TIGHTENS the level's own faces, never loosens them.** A
  body is at the line it meets FIRST — the order `lion::step_move` already holds
  at a standing wall and `lion::held_to_his_arena` at an arena's two ends — and
  the frame loop keeps the line off anything inside a body's half
  (`max(BODY_HALF)`), so the world's edge stays the harder face and a world
  narrower than the picture, which its own clamp centres, cannot be walked out
  of. Where an arena's ends are nearer, they answer; where the picture's edge is
  nearer, a player walking west stops at an edge he can SEE instead of at one
  two thousand px behind it.
* **CITED, NOT DROPPED — what this reaches.** The word of 2026-12-08 that won the
  90 px of back room and the pushed balloon of 2026-12-07 stand unchanged; this
  is the same line asked of one more hand. The two crowns' one-way reading
  (§THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS STONE) is unchanged and still
  pinned whole by `lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_-
  no_one`; what changed is that RAN.01's own west crown at x=12 760 is no longer
  reachable going west, because measured at the second that crown ends the drive
  the face stands at x=12 768, 8 px east of it — the map the player can see ends
  where its picture does. And the ride a turned crown called, after its stage,
  still walks west through the arena's own end (measured: held at x=14 449, 33 px
  past `Arena::west` + a body's half) — the arena is not a wall once its stage is
  over — and it is the picture's face that answers after that.

(Pinned by `follow::tests::a_view_that_holds_its_ground_keeps_him_inside_its_-
left_edge`: no face for a view that gives ground back, and it follows him out
west; the face for a view that holds its ground, at the edge plus the back
margin, holding him framed where 30 s of back key alone would have left him 2 000
px further west and still inside the world; the driven case answering its own line
in both of its halves; and the narrow world's line falling west of the world's
edge, which is why the caller takes the max.)

THE PLACE THE LEVEL NAMED IS WHERE ITS VIEW STANDS — THAT FACE IS NOT A VETO ON A
CHECKPOINT (the user, 2026-12-11: "after death lion can respawn not in baloon, it
happens when die in erupting vulcano segment after boss fight, backing to
checkpoint in place where was boss fight cousing respawn without baloon"). The face
answers a body that STEERS itself out of the map the player can see. It was also
answering the place the ENGINE put him. The life law puts the next life at the spot
the level's own crown turned at (`lose_a_life`, and that crown's own word, `the
crown at (14520,300) turns: a lost life comes back there`) and runs its cut there;
in the band that mark stands WEST of an edge that has stopped giving ground back,
so the face carried the new life back to the place it had died in. Measured at
RAN.01's own keys and the anchor's own flags before a line was written: a life
spent at the top of the sky over x=15 735 put him at the crown at x=14 520 for one
frame, and on the frame after — 4.2 s of cut later — at x=15 734.8, `Idle`, on
foot in the level's own lava, his balloon parked where it had fallen and the mark
he had been sent to outside the picture. So: a place the level named is where the
view stands. `Lion::respawn` says `Lion::view_is_owed`, and the frame loop's
camera block spends that ask on the ONE frame it is asked, with the hard cut every
teleport already uses (`FollowCam::snap`); no other frame is asked and the ask is
never twice spent. What this hands back is the chain the level already runs at that
crown — its record called, the balloon on his right, the ride going on
(`combat::tests::the_end_of_his_stage_asks_him_back_to_his_own_balloon`) — instead
of a life standing in the lava with no balloon in its picture.
* **CITED, NOT DROPPED — what this reaches.** The two words that made this view
  hold its ground and made its edge a face (2026-12-08, 2026-12-10) stand to the
  px: from the frame the cut is paid at, the band holds its ground again and a back
  key is still stopped 30 px inside the picture, and both of their own pins are
  untouched. The life law itself is not moved either — the mark, the cost and the
  cut are `docs/gameplay-mechanics.md` §Lives and death, and what is added here is
  only that the picture stands where the body was put. A continuation bought at the
  black screen stands at that same mark (`flow::Game::continue_the_run` asks
  `Lion::respawn`, so its view comes there too; and a level whose view gives
  ground back was never refusing anything — it came with its target already. (The
  view's half is pinned by `follow::tests::the_mark_of_a_lost_life_is_where_a_held_view_stands`,
  which runs both readings of one route — the view that refuses
  its mark ends that life at its own face, east of the mark; the view cut to the
  mark keeps him there and still stops his back key at that picture — and the ask
  itself at `lion::tests::the_place_the_life_law_puts_him_owes_him_its_view`. The
  chain end to end at the level's own placements is the `ran-01-respawn` anchor,
  two lives spent with that crown already turned.)

THE SAME ASK ON THE OTHER AXIS, AND THE SKY IS THE SAME SKY HIS BIRDS
FLY IN. "should be possible to faster move up and down" (2026-12-08, the
twenty-seventh word, at the same ride). The steer states read `F=(0,1000)`
under `T=(·,90)`, a cap their own thrust reaches in a tenth of a second,
so on that axis a held key owned nothing but the 90 px/s wall — the same
dead key the fifteenth word refused sideways. The answer is this engine's
own forward-boost law, mirrored, with the same shape: a named property,
`lion::RIDE_VERTICAL_BOOST_PX`, paid only to a key the PLAYER holds
(`Lion::caps_his_own_keys_ask`, which raises both axes the same way), and
the state's `T` left as the cap of the STATE — a driven climb, a dive, an
unheld ride keep the records' numbers, which
`lion::tests::the_rides_keys_answer_with_the_records_own_thrust_and_caps`
still pins with the property at 0. (Pinned by
`lion::tests::a_held_up_or_down_key_rises_above_the_cap_of_the_state_it_-
re_runs`.) THE NUMBER WAS REFUSED IN ITS TURN — "fying up and down should
be faster" (2026-12-10, the same ride): the 90 the first word bought made
a held key worth twice its state's cap, 180 px/s, and the sky that pace
crosses is the level's own measure — the rider's line is held between
y=96 (the edge band plus his body's top, below) and RAN.01's ground at
y=339, 243 px of sky, while the danger in it is answered on the volcano
class's own row clock, rows of 500 ms (§ONE CLOCK FOR THE PICTURE AND
THE BODY). 180 px/s takes that sky in 1.35 s and buys 90 px inside one
row; the property now states 180, which is the level's own vertical cap
twice over (`T=90` × 2) — a held key runs at 270 px/s, the same sky in
0.90 s and 135 px inside a row. The number is still the record's, twice
told rather than once; what the state is — its `T` — is untouched, and
every golden anchor of this sky checked ok across the change, none
re-recorded: the routes hold their vertical keys to the sky's own edge,
which both paces end at. "mayby it is possible to fly higher and extend up spawn area of
birds?" (the twenty-eighth word, the same sitting) asked the height, and
the height it names is already in the level: every drawn flight line of
every level is clamped inside the picture less the bird-free edge band
(`creatures::FLOCK_EDGE_BUFFER_PX`, `Creature::band_for_line` — the
twentieth word's "there should be some buffer on bottom and on top of
level without birds 40px"), and RAN.01's flock lines are drawn across a
300 px band around the authored post, which reaches that top edge; the
flock's spawn area always had this sky. What had not was the rider: the
ride's top was the level's painted ceiling, and `ran.suf`'s `20,100,28800`
holds him 60 px BELOW the edge band. CITED, NOT DROPPED: that record stays
in what the ride is handed and stays as paint; what the word refuses is a
level's line holding the rider below the sky his own stream of birds
flies, so `Lion::hold_his_ride_under_the_sky` asks no ceiling lower than
the edge, and the
rider's top is that edge — `foot_line` at the band's line plus his body's
top, y=96 for a standing body's 56 px on RAN.01. A level line written
ABOVE the edge is moot rather than respected: nothing this game frames, no
bird and no rider, flies outside the band. (Pinned by
`lion::tests::the_ride_is_ceiled_by_the_sky_edge_when_the_levels_roof_-
sits_below_it`, and by the two ride chains' own tops.)

THE SAME SKY HAS A FLOOR, AND IT IS THE LEVEL'S OWN GROUND. The sentence
the last paragraph ends on — nothing this game frames flies outside the
band — was only ever asked of the top. The user's word of 2026-12-10
("it is possible to fly below map") is the bottom of the same frame, and
the probe that answers it (`lion::tests::the_floor_under_a_ride_and_the_
distance_a_held_down_key_gives_it`) printed the picture as it stood: a
held DOWN key carried the balloon from its own line at y=210 past the
frame's bottom at y=400 in 2.2 s and on to y=1 094 after ten seconds,
through this level's ground (its plates stand at y=339…399) as if that
ground were paint, until the level's own `death_line` at y=900 answered
far below anything the player can see. So `Lion::hold_his_ride_on_his_
levels_ground` holds the flight at the lower of two lines the level
already states, and adds no number of its own: **the surface of its own
column** — the same `surface_below` query `Ride::Landing` and
`[A_START_LAD1]`'s descent already ask, made from the top of the sky the
ride is let into, so it answers the highest ground of that column and the
balloon never flies inside a hill (RAN.01 has no ground above its ride's
own line at any x — the probe says so) — and **the frame's bottom less
the bird-free edge band** (`creatures::FLOCK_EDGE_BUFFER_PX`), the exact
sky every
drawn flight line is already clamped inside (`Creature::band_for_line`).
The second line is not decoration: this level's ground runs out for a few
dozen px near x=4 530 where its plates step down, and a ride over a gap
has no surface to stand on. CITED, NOT DROPPED, twice. The rider is
clamped at its LINE, not whole-body: the birds are clamped whole, but
this level places its own balloon with its ladder drawn down through the
ground it moors it over (§THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS
STONE — y=210 over ground at y=339), so art past the frame's bottom is
the level's own picture and what must not leave the frame is the body the
player steers. And the clamp is asked of the FLIGHT only: the descent, the
set-down and the mooring keep their lines, and the pit law
(`fell_out_of_the_world` at the record's own `death_line`) stands
untouched for everything that is not a ride. No state's `F`/`T` is
touched either: this is a wall at the level's surface, not a slower
descent. (Pinned by
`lion::tests::the_ride_is_floored_by_the_ground_its_level_put_under_it`,
run 30 s and 2 700 px of the level's own drive with the key held.)
**The hit surface of the ride is the whole balloon with the lion under
it, and the blow is paid from the one health the run has** — the same
energy, at the authored price the body carries, whether a balloon is
carrying him or his own feet are (the user, 2026-12-07, asked for the hit
surface; the user, 2026-12-11, asked for the ledger: "balloon shell and
lion shouldnt have separated hp", and one breath before it, at this same
sky, "on hud i dont see any demage when birds hit baloon with lion").
`Lion::hit_in_the_air` keeps `hit_from`'s window law — the same grace
floor, no hit pose, no throw-back (the flight's own states ARE its
physics), and the BLINK — and pays through `Lion::pay_a_blow`, the one
place a price comes off, against the one full, `energia_at_start`.
WHAT THAT RETIRES IS CITED, NOT DROPPED. From 2026-12-07 a ride carried
its own second pool, `ride_shell_energy` (`lion::RIDE_SHELL_ENERGY`, cited as replaced = 100,
raised to 1 357 for RAN.01 by its own section), because the belt was
drawing his energy while the run spent something else. No record ever
stated a balloon's life: the level's own balloon, `BAL_RAN` at
(14 520,210), is cooked with `energy: None`, and the claim that its record
wrote `energy=100` was checked against the cooked placement on 2026-12-11
and corrected at `config/levels.ron`. What the records DO state is one
scale — the reference build lands the lion at energy 100 (PR-550) and its
animals are authored `damage=20`/`15`/`33` against it — and the arithmetic
that ended the second pool is that scale's own: a bird's 20 was 1.47% of a
1 357 full, the belt's head is a ten-frame sheet, nine steps of 11.1%, and
at the accepted route the head first moved at the fourth blow and never at
the hit the player had taken (docs/gameplay-mechanics.md §Boxes and
powers, the head-meter paragraph).

**THE PRICE OF A BLOW IS THE RECORD'S NUMBER AT THE LEVEL'S SCALE**, and
with one health that is the only reading a price has: `damage_price_scale`
and `Tunables::price_of` are that section's law, and the hit surface here
is where its consequence lives — one number, spent the same way whether a
balloon carries him or his own feet do.

THE BLINK IS THE PICTURE OF A BLOW THAT PAID, WHEREVER ITS PRICE IS
PAID. Two sentences at the same controls, both 2026-12-08, and one law
answers both. The thirteenth word's "lion in baloon blinking for some
reason in intervals i should only when get demage" refused a blow that was
invisible AS a blow — measured then, every interval he saw was a paid meet
or a completed eruption — and the answer written that day was the wrong
one: it took the blink off every blow a ride paid. That is the eighteenth word:
"blinking on hit not works". This engine's reading of the first sentence
is therefore "only when he takes damage" — not "never while he rides" —
and the two are the same order. What stands is
the order `hit_in_the_air` keeps for the window and the sound: a meet
the grace window keeps off pays NOTHING and writes nothing at all — no
window, no blink, no `au.wav` — and a meet that pays writes the
blink for the window it armed, the same length and the same phase as a
blow he pays standing on his own feet (§THE BLINK AND THE I-FRAME WINDOW). The
picture it hides is the whole ride, because `present::lion_sheet` draws
the balloon and the lion in it as one frame: that is the body his body is
IN, and the flicker reads as the balloon taking the hit. A `damage` of 0
is not a blow at all and is asked of nothing
(`lion::tests::a_blow_the_balloon_pays_is_blinked_like_any_other_blow`). A run spent out in the sky answers the life law — `answer_the_balloon_-
meet` spends it, at the spot he marked — and the driven ride re-opens
there: what the
recordings show of this level (land, lose the balloon, be flying again
seconds later, §Q2). A set-down ends a driven ride like any ride: from
the ground up, the crown's chain answers again.

**THE CUT OF A SPENT LIFE ENDS TWO WAYS, AND THE SKY IS OWED BACK AT
BOTH** (the user, 2026-12-07, at the same stage: "after death lion is not
in baloon"). The state's own record writes both exits — its rows running
out, and `A_DEAD(33)=|K_ANY`, any key at all — so
`Lion::the_sky_is_paid_back` is the one place the owed ride is paid, and
it is called at the end of the rows (`step_deflation`), at the end a key
takes (`skip_deflation`), and at once when the level carries no rows to
run (`start_deflating` with no ticks). Measured on the level: every
scripted route re-opened the ride — a `--steps` run touches no key while
the cut runs — and the one played run, a player still holding up or down
or answering the black screen with the very key the record invites, kept
him on foot at the spot he marked. Paying the sky at one of the two ends
was a law that held only for the runs that never answered the record's own
way out, which is not one rule applied the same way in every case that
meets it. Pinned by
`lion::tests::a_cut_skipped_with_a_key_still_ends_in_the_sky` and
`lion::tests::a_life_with_no_rows_to_deflate_gives_the_sky_back_at_once`;
the rows' own end was already held by
`lion::tests::the_driven_ride_reopens_at_the_spot_he_marked`, and
`combat::tests::a_cloud_the_balloon_meets_is_paint_and_takes_nothing`
now asks the meet and the cut apart, so the life law and the owe-back stay
separate claims.
And the level's generated birds fly: `ptaki.des` GENERATES five
`GPTAK_RA` under `GEN_RAN` headers (strips `0..12250` and `16200..28600`
— the level's own halves; §C2 read the fields and the cook carries the
strip and the physics) — a `GPTAK*` body crosses the view WEST, into the
oncoming balloon, and its next pass is drawn, not scheduled
(§THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS); the
group's `direction`/`offset`/`time_*` have no reading downstream and are
cited at the law (sign: the user's word; the push: the member's stated
`G=20`; its stated `T=5` is cited and overridden by `FLOCK_BIRD_SPEED`).
Pinned by `lion::tests::the_level_opens_on_the_balloon_and_the_balloon_drives_itself`,
`…a_blow_on_the_ride_spends_the_one_health_like_a_blow_on_foot`,
`…the_driven_ride_reopens_at_the_spot_he_marked`,
`creatures::tests::the_generators_bird_flys_west_and_holds_its_course_to_the_strips_end`
and `the_flock_streams_in_from_the_right_edge_after_drawn_waits`,
and `combat::tests::the_balloons_meet_ends_the_bird_whose_record_answers_being_hit_with_death`
— asked on the shipped bundle, box by box, with the ride's own line
unchanged — and its other half,
`combat::tests::a_cloud_the_balloon_meets_is_paint_and_takes_nothing`.

**The ride is a cycle, not a run** (the film reading,
docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q2, 2026-12-07).
Nothing in `LEW.RAN` spends a balloon or a chain: `[A_STAY]` answers
`A_MA_KORONE(1)=K_GEN1` with no gate and no counter, and `[A_LADOW]`'s
ONE transition is `A_STAY(1)=AC_BREAK_NEXT` — the set-down hands him
back to the same stand that opened the chain, and that stand answers the
meet again the next time the boxes meet. So the mount is never taken out
of the world for good: `Lion::take_ride_boarded` hides its placement
while his own art draws the balloon, and `Lion::take_ride_ended` —
raised when the set-down's rows run out, and by the spawn that ends a
ride in a fall — puts it back, so the level still has the balloon to
walk to. What this repository ran before was a `ride_used` flag — "a
record places its balloon once, so one chain per balloon" — an engine
law with no record behind it: looked for on 2026-12-07 in the raw
`LEW.RAN` text and in its cooked mirror, no spend-word exists, and the
transition this plan had hoped for (`[A_LADOW]` → `A_GO_BALON`) is not
in the record either. The cycle's edge is the crown's own word, and
walking back to a turned crown is the way round. The walk is walkable:
the level's ground runs end to end (measured over its `platformy=`: 153
faces, 28.8 kr, no gap wider than a hop), and `ran-01-ride` now walks
the chain twice — the anchor says so.

**THE FLIGHT RUNS ITS OWN IDLE CHAIN WHEN THE PILOT ANSWERS NOTHING** (the
user, 2026-12-11, at the boss arena: "uj06 animation should show up when
lion is not pressing keys for a while" — like the ZARIA walkman, and asked
whether a sound is attached: it is not. `[A_BORING]` names no `sample=`,
and its only sound words are `VOL_MUSIC 190` rows, this level's music at
its own full level — nothing to duck, and the walkman's radio is the only
thing in this corpus that ever ducked it). THE RECORD WRITES IT END TO END:
`A_FLY_WUL(1)=AC_TIME →` `[A_BORING]`, which answers `K_GEN1` and `K_GEN2`
with two complete waits — `[A_BORING1 → A_BOR_1 → A_BOR_HUS → A_BOR_END]`
on `uj07` and one long `[A_BORING2]` on `uj06` — and both hand back to the
flight. `load_balloon_ride` reads it with the chain, BY EDGES: the entry is
the state the flight's `AC_TIME` edge names, and a branch is followed
through the hand-offs as written, `AC_BREAK_NEXT` or — RAN's `[A_BOR_HUS]`
is the one state that writes its continuation on no other word — the edge
only `|K_ANY` names. A flight that writes no such edge gains no wait, and
`lion::tests::the_idle_wait_of_a_flight_is_read_from_its_own_ac_time_edge`
pins both halves. THREE THINGS THE RECORD DOES NOT STATE, AND THE ENGINE
STATES BY NAME: (1) the wait's length — the flight writes `time=90,120`
beside that edge and nothing in this corpus states the pair's unit; read at
the only other scale this engine reads a `time=` (a box's `A_WAIT`, ms) it
is 90 ms, nobody's "a while", so the pair is read as tenths of a second
and `lion::RIDE_IDLE_WAIT_SECONDS` states the first number, 9.0 s — the
order of the only other wait this engine runs, the Walkman's one pass of
`[A_DRAP]`'s rows at 14.5 s — and the second number is NOT run, because a
wait drawn by chance would make one `--script` run differ from itself; (2)
which branch runs — `K_GEN1`/`K_GEN2` name no raiser, so the engine raises
them IN TURN, the `K_GEN2` one first: it is the `uj06` wait the word named
and it ends by its own rows, so a player who does nothing sees it and gets
the balloon back, and the alternation is deterministic; (3) the end of
`[A_BOR_HUS]`, which writes no length and no word but `|K_ANY` after its
rows — held at its last frame forever it would trap the pilot in a pose the
level gave no end to, so its rows running out raise that same edge.
PLAYABILITY, AND IT IS THE WALKMAN'S OWN LAW AGAIN: the wait ends where the
record writes a key — `[A_BORING2]` answers the four direction words with
the ride states they name and the flight opens that very state that very
tick; `[A_BORING1]` and `[A_BOR_HUS]` answer `|K_ANY`, read as the
walkman reads it, and the second leads through `[A_BOR_END]`, the putting-
away, because that is what its edge says; `[A_BOR_1]` writes no word for
any key, so its four and a half seconds are not interruptible, and the
record is cited saying so rather than smoothed over. THE BODY KEEPS FLYING
through all of it: the wait is a picture and its states carry `F=0,0 G=0,0`;
the flight's own no-key physics run — a ride the level drives stays driven,
a ride the player owns stays stood still by the same clamp as before — and
the states draw at their own rows, `rows::row_clock_ticks` with
`Tempo::LegacyHold`, the one clock every state whose picture IS its length
uses. Measured at the shipped anchors after: `ran-01-ride` and `ran-01-sky`
grew only the wait's own `info` lines — five waits on the sky route, whose
scripts leave the keys for nine seconds at a time — and a digit-masked diff
of every other line of both is empty: the picture idles and the physics
move not. Pinned by
`lion::tests::the_ride_that_answers_no_keys_walks_its_levels_own_idle_chain`.

## A lion's sheet is the word its own state writes

The picture asks the lion by `seq=` word (`present::lion_sheet_name`) —
every level this engine has accepted answers that ask. A level whose
lion states spell their art themselves (RAN.01: `uj09` for both ground
poses, `uj01`/`uj02a`/`uj11` for the ride — measured: no `walk`,
`idle` or `jump` word in its sheets) is drawn by the word the RUNNING
state carries: `Lion::running_sheet` answers the ride from its chain,
which says its own state every tick, and the ground poses from what the
load resolved for them — the load is the one that said which record IS
the walk and the stand, so it carries those words to the body
(`world::World::load` → `Lion::set_ground_picture`). It is the SECOND
ask, after the `seq=` word and before the old `walk` reach, so no level
that names its sheets is re-read: the ZARIA goldens and recipes prove
the picture unchanged. The body box is drawn from the same sheet, so
the physics box and the picture cannot disagree about what he is
wearing. (Pinned by
`lion::tests::the_states_of_the_ride_name_their_own_pictures_and_the_bundle_has_them`.)

**THE GROUND POSES A LEVEL NEVER DREW ARE ANSWERED ITS OWN GROUND PICTURE** (2026-12-14, at the
reported bug — *"in ena level lion becomes invisible when it reaches the bottom"*). ENA.03 is a
level whose lion states spell their sheets by NUMBER and write no `seq=` word for any of them, and
no `[A_DRAP]`: the load resolves his `[A_WALK]` (`A_WALK`, sheet `0017`) and the swim family, and
nothing answers the stand. So `world.idle_timeline` is None, and the name table (`idle`, `look_up`,
`look_dn`) and the old `walk` reach both miss — measured at the shipped bundle, `lion_sprite`
answered NOTHING for standing-with-nothing-asked and for both looks, which are the ENGINE's poses,
not states such a level writes. And with no picture there is no body: `present::lion_body` answers
None from the drawn frame, so every `combat` ask bailed out — at the bottom of the level that IS
water the fauna swam through a lion standing on its seabed. The order is now stated once and asked
in both halves, `present::lion_playback` for the rows and `Lion::running_sheet` for the picture:
the level's `seq=` word, the RUNNING state's own record, the level's stand, and behind that the
frame its walk stands on. What a level of that shape HAS for standing is the cell its walk is
spelled on — it spells `[A_IDLE]` on `0017` too, opening those rows on frame 0 — so the picture and
the body are the one cell he walks on and a pose can never trade him for a different body (the
one-state-one-body line of `Lion::gait_body_sheet`).

CITED, NOT DROPPED: ENA's `[A_IDLE]` ROWS stay unread. Its twelve rows of 4–6 ms are the walk's
gait spelled a second time, and running them at the bottom would walk him on the spot — the fault
this doc already refuses for the crouch drawn walking (§[a held look gesture is played once, then
held](#a-held-look-gesture-is-played-once-then-held)); the standing arm feeds the walk's frame at
`Tempo::LegacyHold`, held and never run. And this reach answers a SHEET, never a new state: a
level that answers the `seq=` words — every accepted one — never comes here, and
`present::tests::every_lion_state_names_a_sheet_the_cook_actually_writes` keeps that true of
ZARIA's, so the reach can no longer hide a mistyped name. Measured proof, at the shipped bundle
with the fauna off and the seed pinned (`--level ena-03 --seed 0 --no-creatures --spawn 3000,400
--steps 700 --script "d2,i2" --mute --shot`): the two builds differ in exactly one region of the
picture, (284,283)–(344,349), 1 276 px — his cell — and nowhere else. Pinned by
`present::tests::a_lion_standing_at_the_bottom_of_a_water_level_draws_and_keeps_his_body` and
`lion::tests::the_poses_at_the_bottom_of_a_water_level_answer_his_ground_picture`.

THE SAME REACH REACHES A LEVEL THAT NAMES NO REACTION EITHER, and the accept harness said so.
RAN.01 spells no `A_DOSTAL` and no `hit` word either (measured at its bundle: neither), so at the
blows its `sep_ran` birds price it drew NOTHING — no cell, and with no cell no body, which is the
very thing a bird's ask about him reads. Its `ran-01-sky` leg moves once he has one: the bird lets
go at (14638,112) where it read (14639,112) and the pocisk it releases falls and reaches the lion
one pixel with it — five lines of that leg, and nothing else in those 21 000 steps says a word
differently. Cited as the worth of this law past the reported level: the reaction is a pose the
engine runs in every level, and a body the world can meet is the same body in every pose
(§one state, one body, `Lion::gait_body_sheet`).

THE FIRST OF THOSE FOUR IS NOT THE WALK'S CELL BUT THE STATE HIS FEET ARE MET WITH, at the moment
he arrives. `AC_DUP` names `[A_STAND]` (`0004`) and that record's rows play once at the water's
own clock over a body the ground already owns; the stand and the two looks are answered from it
while its rows run, and only after them does the reach fall through to the ground picture above.
That half is the water law, with its clock, its scope and its measurements: §[the water that IS
the level](#the-water-that-is-the-level-a-medium-read-whole-from-the-lions-own-states), at “his
feet on the bottom are answered by the stand that word names”.

**THE CUT OF A SPENT LIFE DRAWS THE SHEET THE DYING STATE NAMES** (the
user, 2026-12-07, at stage one of the sky: "after death should appears
animation of death dedicated for this map"). A life is paid for with the
level's lion script's `A_DEAD` rows, and those rows are numbers in one
sheet, so the sheet is part of the record of the picture: `present::death_-
screen_sprites` asks the sheet the death `StateTimeline` itself names and
falls back to a sheet called `death` only when that ask answers nothing —
the same order `playback::find_timeline` keeps. Measured over the shipped
bundles: ZARIA's lion states name their `death` sheet themselves, so
asking the record moves nothing there; RAN.01 writes `A_DEAD`/`A_DEAD1` on
`uj05_1` — its own balloon-burst with the lion in it, 64 rows — and carries
no sheet called `death` at all (its `death.mod` is a tune, not a sheet), so
on the level that asked for its death animation the cut was a black screen
with nothing on it. Pinned by
`present::tests::the_deflation_blacks_out_before_its_cut_and_a_placement_asks_its_rest_frame`.

## A name names its role, not its letter

The digit census's law — *names carry no meaning; PLACE and ROLE
answer* (docs/asset-pipeline.md §The interface digits are one font)
— is read back at the code itself (the naming pass, 2026-12-06). A
parameter typed `l: &Paint` reads as `1`: the letter stops the
reader asking what the thing IS, which is the same failure the
engine refuses in a record when it matches a belt by name instead
of role.

The rule, at the user's word of 2026-12-06 — "one letter variables
shouldnt appears in code in any context, every variable should be
named", and on the two boundary asks, "Variables AND struct fields"
and "Pure words only":

- **No single-letter name anywhere.** Not a parameter, not a `let`,
  not a loop or closure binder. `|s|`, `for i in`, `let h =` are
  all refused. The exceptions this law's first writing made —
  closure idioms, pixel arithmetic, positional indices — are
  withdrawn the same day: a one-line scope is no reason for a name
  a reader cannot read. Every binding a signature or a pattern
  writes is one of these names: a parameter on its own line inside a
  multi-line signature, and each element of a tuple or array
  pattern — `|(rgba, w, h)|` names three things, not one.
- **No axis letter with a subscript.** `x1`, `x2`, `y0` are letters
  wearing a digit, not names.
- **No name ending in an axis letter.** `center_x`, `spawn_y` are
  refused too: the leading word does not carry a letter's
  meaninglessness. Names are pure words.
- **The words are the geometry's own.** A box is `left`, `top`,
  `right`, `bottom`, `width`, `height`; a place is named for the
  corner or thing it is (`corner_near`, `spawn`, `origin`,
  `anchor`); a count is `count`; an index is `index` or
  `row_index`; a thing is named for its role (`sprite`, `object`,
  `creature`, `word`, `channel`). Where two coordinates of one box
  would meet as bare numbers, the box gets its four words instead.
  The pairs a pass actually writes, so the next file reads the
  same words: a mover's place is `centre`/`foot_line` and its
  velocity `speed_across`/`speed_down`; a surface's ends are
  `from_across`/`from_line` and `to_across`/`to_line`, a standing
  wall's across is its `face`; a point query asks at
  `at_across`/`at_line` and a sweep falls `from_line`/`to_line`;
  the properties a body, animal or machine runs by are held as
  `props`; a record's authored place is `authored_left`/
  `authored_top` and where it lands on screen is
  `screen_left`/`screen_top`; an animation's rows are `anim`,
  `frame_index` and a row's `hold`; a thing being iterated is the
  thing (`|fall|`, `|stone|`, `|sheet|`, `|part|`, `|object|`).
  What the law does NOT reach: the records' own words kept as data
  (`by_x`, the positional `[x1,y1,x2,y2]` of a `.des` line), the
  literal text of a pinned log, and a name that merely ends in a
  letter inside a word (`index`).
- **Fields are named too.** `Sprite.x` → `left`, `Paint.w` →
  `width`, `Band.x0` → `left`. Where a struct is what the cook
  WRITES into a bundle, the Rust field takes the word and the file
  keeps the record's own spelling (`#[serde(rename = …)]`): the
  original game's notation is data, not code's vocabulary to
  rename — the manifest's `pos: (x:, y:)` stays exactly as the
  record wrote it, and `docs/provenance.md`'s rule cuts the other
  way here.

A rename lands with ALL its occurrences, uses, tests and doc
mentions — `./scripts/refs-check.sh` proves nothing dangles — as a
`refactor` proved by the goldens and accept routes not moving, one
family per commit; the shared picture structs other crates read
(`ll_render::Sprite`, `ll_cook::manifest`) go first, so the file
passes after them are pure local renames.

## Further reading

- [Gameplay mechanics](gameplay-mechanics.md) — the game laws: what the lion and the animals do, combat, throw, jump feel, the climb as played.
- [Asset pipeline](asset-pipeline.md) — the cook that reads the originals, the manifest, `FORMAT_VERSION` discipline.
- [Testing and harness](testing-and-harness.md) — runnable recipes for every check named here.
- [Rendering and camera](rendering-and-camera.md) — sprite-push draw order and the camera laws.
- [Audio](audio.md) — the Walkman rows and the sound laws.
