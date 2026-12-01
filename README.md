# leo-v2 — a new 2D engine for "Lew Leon" (Longsoft, 1997)

A from-scratch Rust engine that loads the original game assets in `data/`,
converts them to modern formats, and runs the ZARIA.01 map with an
animated, player-controlled lion. Progress is versioned as tags per
[ROADMAP.md](ROADMAP.md): tagged baseline v0.0 (ZARIA.01 opening
slice), next v0.1 (ZARIA.01 complete), up to v1.0 (full game).

`data/` is treated as read-only original data — never modified.
`LL_RECOMPILE` (a sibling project) is used only as a *reference* for file
formats and layer conventions; no architecture was copied from it.

## Workspace

| Crate | Role |
|---|---|
| `crates/ll_format` | Hand-written, bounds-checked parsers for the legacy container formats (LLRS, PCX, PCM, SEQ, PAL, PLT, MOV, DES, MOD, IS) with `thiserror` diagnostics. |
| `crates/ll_cook` | Offline conversion pipeline + `ll-cook` CLI: dumps legacy data (`dump`, `cat`) and bakes a level bundle (`cook`) into PNGs + a RON manifest. |
| `crates/ll_render` | wgpu 30 renderer: orthographic camera, one instanced-quad pipeline, texture-batched sprites, two sprite draw modes (a frame's own pixels, or its edge only), offscreen render targets with pixel readback, a window-surface lifecycle generic over any window provider, and the letterbox law (`aspect_fit` → a `DrawRect` a pass runs inside, so a picture keeps ITS shape whatever shape the surface has). |
| `crates/ll_game` | The ZARIA.01 vertical slice: winit event loop, asset loading, lion input + timeline animation, follow camera, creatures/gadgets/collectibles with a corner HUD, debug overlays. |

## Asset pipeline (cook once, ship PNG+RON)

Legacy palettes are baked into RGBA at cook time — the runtime never
sees a palette. The manifest records world size, spawn, baked background
layers (z-order + parallax reference), sprite sheets (art keyed by the
`seq=` stem, shared across states), per-state frame timelines
(e.g. `A_WALK` → frame indices + legacy durations), placed level objects
(from the level's `animacje=`/`zwierzaki=`/`ani_plat=` lists: kind,
sheet, rest frame, in-place idle loop, world position) and ground
polylines.

```sh
cargo run -p ll_cook -q -- cook \
    --data data \
    --reference /home/aizy/Projects/LL_RECOMPILE/LL_CD \
    --out assets_cooked \
    --level ZARIA.01
```

Output: `assets_cooked/zaria-01/manifest.ron` + layer PNGs
(`plan1` 2240×700, `plan2`, `plan3`) + sprite-sheet PNGs (full lion
moveset) + the authored interface (the level's `belka.des` belt →
`hud/` sheets + `manifest.hud` positions). The manifest schema is
versioned (`FORMAT_VERSION`); the game refuses mismatched bundles.

## Running the slice

```sh
cargo run -p ll_game            # assets_cooked/zaria-01, 1280×720
```

| Key | Action |
|---|---|
| ← → or A/D | walk, turn |
| Space | jump — the ONLY jump key (variable height: release early for a hop) |
| ↑ / W | look up (authored A_LOOKUP pose) away from climbables; on an extended ladder/rope it grabs and climbs instead |
| ↓ / S | climb DOWN an extended ladder/rope; on the ground, the authored crouch (A_LOOKDOWN pose, held while the key is held) — the stance the Down-held attack rises from |
| Tab (E/Q also) | cycle the corner slot: the tools held, and the fruit bowl while any is carried |
| X | his own action verb: with a weapon in hand it is the attack (the pose his script picks — on the ground, with Down held, or in the air; held down it chains the packa, and one press is one blow with the machete); otherwise it answers the switch of the one thing the lion is standing at (the stick pries the boulder at his own step loose), or — in one place on ZARIA.01's east bank — puts the pickaxe into the rock and climbs. With the stick or the pickaxe in hand and NOTHING here to work, it is the tool held out at nothing (`A_KAMIEN_PR`/`A_KILOF_PR`), kept out while the key is held and lowered the moment the key or the tool goes (see below) |
| T | the throw (authored A_RZUT, `seq=throw`): ground only, and what goes is the fruit in the bag — the bowl in the corner counts it. The fruit leaves the hand at the row the animation opens it, and flies the `POCISK` record's line at the reach of his arm (see below) |
| G | ground-polyline overlay (solid lines) |
| B | backdrop off/on (test view): every background layer drops out and the ground draws as solid lines |
| R | reset to spawn |
| +/- | zoom (1×–6×) |
| F11 | fullscreen — the window's shape changes, the PICTURE's does not: it keeps its 16:9 and takes black margin (see "The picture's shape") |
| M | hush the level's tune / bring it back (the tune starts with the level) |
| Esc | quit |

Headless/CI check: `--frames N` exits after N presented frames — a
wall-clock bound, since the presented frames come from the window.
`--steps N` exits after exactly N physics steps of the fixed 120 Hz
step: with `--script`, whose keys are read per step, the picture at
step N is the same picture in every run, which is what a frame-accurate
scenario check (`--steps 95 … --shot pop.png`) needs.
`--shot level.png` renders one full-world still (all layers, every
placed object at its rest frame, lion at spawn) and exits — no window.
`--shot out.png --sim 12` advances the creature simulation 12 s on the
fixed step first and draws their live positions — movement, terrain
landing and bounds verified headless. `--spawn X,Y` starts the lion at
any world position (feet at y) — scenario tests begin right at the
mechanism under test instead of replaying the level opening.
`--give stick` (also `machete`/`packa`/`pickaxe`/`coconut`) puts a tool in
his kit on the first frame, so a mechanism that needs a held tool can be
tested without walking the level to its pickup. It joins the KIT and does
not choose his hand — nothing a pickup does moves the slot, so a scenario
that needs the tool held presses the equipment key (`e`) first.
`--water-speed PX` sets how fast the water of a running fall moves — game
feel is judged in the window, so tuning it never needs a recompile.
`--dry-falls` starts the level with every waterfall already closed, which is
where the level ends up once its three boulders have been worked and seated.
It is the same first tick the play reaches on its own — the supply is cut,
the pool goes still, and what the level placed inside its water comes out of
it — so that part of the level is a one-line scenario instead of an errand.
`--climbs-down` starts the level with its ladders and ropes already let down,
which is the state the level's own trigger reaches — the fling onto the
opening ladder, a jump to a hanging rope. Climbing is the one mechanism of
this level whose route to the first rung runs through the catapult, and a
mechanism has to be checkable from one command like every other part of it.
`--mute` runs the level silent — its samples and its tune both. By
default the level's OWN samples play
through the machine's output device at the rates the level asked for (see
the sound notes below), and its `.MOD` tune plays from the first frame
with them, looping as its own table loops; `M` hushes the tune alone,
live, and brings it back. A scenario replayed in a loop from the shell does
not have to be heard four times to be checked, and a machine with no
sound card gets this behaviour anyway. Nothing in the simulation is ever
asked about it: the same scenario with sound on and with `--mute` runs to
the same step and the same pixels.
`--no-bg` is the test view: the backdrop layers AND the painted
scenery placed as objects (`PICT`/`ANIBACK`/`ANITAB` — including the
`pict_plan*` backdrop pieces and `pict_lisc0` leaf clusters) all drop
out, the ground draws as SOLID lines, and what is left is exactly the
interactive level: palms and their crowns, water, ladders, ropes, the
catapult, fruit, tools, creatures and the lion. `B` toggles it live.
`--world-view` frames the WHOLE level at once, at the level's own
proportions, instead of following the lion — a run parameter, never the
default, and why it exists is told in "The picture's shape".
`--window W,H` opens the game in a window of another shape (fullscreen
is `F11`, live); the picture is the same at every shape, so this switch
exists to let that be checked — and with `--shot` it writes the whole
window, margin included.

## The picture's shape — 16:9, static (2026-11-30)

The user: *"full screen not works propertly it change proportion of screen,
by default it should be static"* and *"game by defaul should be in 16:9
proportion"*. So the picture's shape is the GAME'S, never the window's:

* every frame is drawn into the largest 16:9 rectangle that fits the
  surface, centered in it — `ll_render::aspect_fit` → a `DrawRect`, and the
  render pass runs inside that rectangle (viewport + scissor). The spare
  margin of the surface is cleared to black and nothing is ever stretched;
  a window that IS 16:9 gets all of it and no bars at all;
* **what the player sees depends on the zoom and on nothing else.** The
  view is the REFERENCE picture's px (`VIEW_REF`, 1280×720) over the zoom;
  the window's size decides only how big those world px are painted inside
  the letterbox. A fullscreen on a 1920×1200 panel frames the picture at
  1920×1080 and draws the very same 640×360 world px at 3× — never more
  of the level. (The first cut of this law divided the RECTANGLE's px by
  the zoom, and a fullscreen then showed the whole level "at once", which
  is the wrong thing: "when i press f11 i see whole level, inproper
  rendered".) `--window` and a dragged side therefore never move the
  camera; `--shot` writes the same 640×360 picture at any window size;
* the title card, the black-screen deflation of a lost life and the
  chapter films go through the same rectangle, so no part of the game can
  be stretched by the shape of a monitor;
* winit 0.30 has no aspect-ratio constraint on a window, so the
  letterbox is the only way to hold the shape — the window is still free
  to be any shape. `F11` frames the game fullscreen to check it.

**…and the whole level at once is an option, not the default.** Same
conversation: *"i think that opening whole world at once should also be
option, but as parametr on run not by defaul"*, and that frame must keep
the level's shape — *"whole level in its proportion not wtch changed to
16:9"*. `--world-view` frames the level itself: the camera shows the
level's whole rectangle and cannot move past it, and that rectangle is
fitted into the surface AT THE LEVEL'S PROPORTIONS (ZARIA.01 is 2240×700,
3.2:1), centered, with the margin taking the difference. Nothing is
stretched and no 16:9 box is imposed on the level; on a normal 16:9 or
16:10 panel the level fills the width and black bands sit above and below
it. The HUD rides the level's rectangle, so it stays in its corners.
`+`/`-` idle in this mode: the frame IS the level.

```sh
cargo run -p ll_game -q -- --world-view --window 1920,1080 --steps 200 \
    --script "i1" --mute --shot world.png
#   → the whole level across the 1919 px the WM kept, 599 rows deep and
#     centered: every station of the level at once at its own 3.2:1
#     shape, the belt at the corners of THAT frame.
cargo run -p ll_game -q -- --window 1000,1000 --spawn "1150,660" \
    --steps 400 --script "a1" --mute --shot /tmp/opencode/box.png
#   → a 1000×1000 frame whose picture is 1000×562, centered: black
#     margins of 219 px above and below, the level inside it at its right
#     proportions, the same world area the default window shows, and the
#     armor lens standing where the lion stands inside that picture
#     (checked against the same run wearing nothing: the changed pixels
#     are exactly his silhouette, at the picture's own scale —
#     `the_lens_stands_in_the_letterboxed_picture_not_the_surface`).
```

**The interface scales with the picture, at half its authored share.** The
belt is authored for the original's whole 320×200 screen, which at the
playing zooms filled a third of the picture. The user, same conversation:
*"hud is to big in current resolution, should be scaled down"*. So
`hud_sprites` measures the belt against HALF that screen
(the default `config::DEFAULT_HUD_SCALE = 0.5`): the head, the lives digits and the corner slot keep
their authored shape, order and distance from the picture's corners, at
half the share of the picture — the same at any window size and any zoom,
and at zoom 2 they are exactly the size the original drew them.

## Live test scenarios

Driving the game from the shell without a keyboard:

```sh
# walk to the opening palm, hop onto it, stand through the catch —
# expect: katapult triggered -> catapult fling -> drabinka triggered
cargo run -p ll_game -q -- --script "w2.8,i0.2,j0.6,i2.5"

# same, but walk off the plant during the cocking gesture — the
# throw must NOT happen (still-on check cancels it)
cargo run -p ll_game -q -- --script "w2.8,i0.2,j0.6,w0.8"

# the whole opening route: fling → ladder unrolls → walk onto it and
# CLIMB to the upper platform → run right (the rope drops on the way)
# → hop the gap onto the second floor
# expect: katapult triggered -> fling -> drabinka triggered
#         -> lion gripping the ladder -> lina triggered
cargo run -p ll_game -q -- --script "w2.8,i0.2,j0.6,i1.0,w0.5,u2.5,w2.2,j0.6,i2.0"

# the AUTHORED PALMA climb — every palm crown is one-way ground, and
# the crowns overlap in x, so the chain is climbed with straight-up
# held jumps at the overlap (verified with --spawn, start anywhere):
# rock edge -> crown 475: expect final x=838 y=475 grounded
cargo run -p ll_game -q -- --spawn "838,549" --script "i0.3,j0.6,i1.0"
# crown 475 -> crown 380: expect final x=895 y=380
cargo run -p ll_game -q -- --spawn "895,475" --script "i0.3,j0.55,i1.0"
# crown 380 -> crown 320: expect final x=935 y=320
cargo run -p ll_game -q -- --spawn "935,380" --script "i0.2,j0.45,i1.0"
# the LAKE — the authored crossing takes off from the rising shore
# ledge `(953,654)→(1051,633)`, NOT the low bank (from there the
# stone is out of range and isn't meant to be). What a hop that
# falls short now is: the LEVEL'S water, not a hole in the world —
# expect "the lion goes into the water at (1070,678)" → "A_WYJSCIE's
# exit (1020,692) has no ground at its own x: standing on the
# authored bank at (984,686)" → and he is back at the near bank,
# grounded, turned left by the state's own `ldir`.
# (The crossing itself is open in ROADMAP: the arc from that ledge
# reaches the water before the mid-lake stone at 1115..1183 does.)
cargo run -p ll_game -q -- --spawn "1000,600" --script "i0.3,w0.3,j0.9,i0.8"
# the stones are STEPS — the max leap off the ledge edge overshoots
# the stone into the water but never clears the whole lake; the water
# is what answers it now, not the level's answer for a body out of it
cargo run -p ll_game -q -- --spawn "1040,600" --script "i0.3,w0.12,j1.5,i0.4"
# and the level's first big hop — shore UP onto the rock terrace
# `(782,555)-(843,549)`, the ~128 px rise that floors the jump
# height. Expect final x~822 y~551 grounded mid-terrace
cargo run -p ll_game -q -- --spawn "700,640" --script "i0.3,w0.2,j0.7,i0.5"

# COLLECTIBLES (see items.rs). EVERYTHING on the map is authored:
# coconuts are the red `POCISK`/`pocisk_kokos` balls hanging on the
# big tree and the palms (exactly the spots the reference LP shows);
# never invent loose ground coconuts. One hop under the tree's low
# cluster takes all three: expect 3x "collected coconut … holding 3"
cargo run -p ll_game -q -- --spawn "85,640" --script "i0.3,j0.62,i0.6"
# and --shot shows the AUTHORED interface (level's belka.des belt):
# lion energy head + lives number bottom-left, and the framed item
# slot bottom-right — fruit bowl with red count digits over it
cargo run -p ll_game -q -- --spawn "85,640" --script "i0.3,j0.62,i0.6" --shot out.png
# The tools come from the level's own `GRABG` group headers (ANI2.DES
# + the .grp members in ANIMACJE) — real sprites with the original's
# twinkling GWIAZDKI sparkles, and the group is ONE set: collecting
# the tool takes its sparkles with it. The stick sits in the left
# canopy at (190,210): hop into it from the little shelf below;
# expect "collected stick at (224,237)" (see also: the pickaxe,
# authored into the far cliff face at 2113,350, reaches the kit on
# touch).
cargo run -p ll_game -q -- --spawn "205,295" --script "i0.3,j0.62,i0.3"
# EQUIPMENT: the lion starts the level carrying the machete and the
# packa (insect swatter) — like the reference, the slot holds the
# machete from the first frame. Tab (`e` in a script, E/Q also work
# if the window manager keeps Tab) cycles the kit, and it is the ONLY
# thing that moves the slot: what the lion picks up joins the kit and
# stays there, because a pickup that equips itself reads as the game
# taking his weapon away mid-fight. Each entry draws its authored art
# verbatim — the framed `tools` icons (0 machete, 1 packa, 2 stick,
# 3 pickaxe) and, while fruit is carried, the bowl +count as the LAST
# entry. The belt places hud_ikoko exactly on top of hud_tools: the
# slot shows ONE thing, so carrying fruit never pins it either — a
# full bag still answers the key.
cargo run -p ll_game -q -- --spawn "85,640" --script "i0.3,j0.62,i0.6,e,i0.2,e" --shot out.png
#   → "collected coconut … holding 3" with NO "equipment:" line beside
#     it, and only the two presses move the slot: "equipment: packa",
#     "equipment: coconut".

# THE WATERFALLS AND THEIR THREE BOULDERS (the level's own machinery,
# see mechanics.rs): ZARIA.01 starts with its three falls RUNNING. Three
# KAMIEN sit on the rock above the heads of the falls, each waiting for
# its switch. Hold the stick (`--give stick` then the equipment key, or
# walk to (190,210) and press it), stand at ONE stone's own step within
# a stick's length of it, face it, and press X: the lion works there
# with the level's own A_KAMIEN rows
# (the `stone` sheet, planted feet) and the stone comes loose at the row
# the art does it. One station works one stone — the three are on three
# different steps, so moving to the next one means walking to it. The
# stone rolls along the level's own rock to the x its placement names and
# stands up in the notch at its fall's head; that fall's column, crest
# and splash stop together. Close all three and the lake's supply is cut —
# the water becomes the still pool, the bank opens, and what the level
# placed in that water comes out of it: the creatures (two RYBA in the
# pool, PAJAK at the foot of its falls) and the two balloons that hang in
# it — (1270,460) in a fall's column and (990,608) at the lake's near edge.
cargo run -p ll_game -q -- --spawn "1560,140" --script "e,e,a0.6,x,i8" \
    --give stick --shot fall-cut.png
#   → "the lion works on the boulder at (1460,181)" → "boulder at (1460,181) pried loose"
#     → "boulder stands at (1115,312)" → "waterfall at (992,610) closed"; the other two keep running
cargo run -p ll_game -q -- --spawn "1500,190" --script "e,e,a0.5,x,i6" --give stick
#   → "the lion works on the boulder at (1420,231)" → "boulder stands at (1218,314)"
cargo run -p ll_game -q -- --spawn "1450,270" --script "e,e,a0.3,x,i6" --give stick
#   → "boulder stands at (1308,313)"
# one station, one stone: press again without moving and nothing answers
cargo run -p ll_game -q -- --spawn "1450,270" --script "e,e,x,i1.6,x,i1.6" --give stick
#   → the press that lands at the stone, then "nothing within reach to work on"
# in the WINDOW the same is one press per station: press X once, walk to
# the next stone, and nothing works it until X is pressed again (a press
# is one physics tick, never a state that stays on — the three stones are
# three presses). No script can say that: its `x` is already a press.
# going into one of those falls AT ITS TOP is the same water: every fall
# that still runs offers its own column to the lion's `AC_ONAIR,AC_DRECT`
# (see `Water::extra`), so walking off the rock at its head takes him in —
# `A_WPAD` runs, he is carried down the column with that column's water to
# the pool's surface, and the level's own `A_WYJSCIE` puts him out on the
# near bank. One per fall, from the rock above each head:
cargo run -p ll_game -q -- --spawn "1050,292" --script "w0.45"   # → in at (1077,295)
cargo run -p ll_game -q -- --spawn "1150,296" --script "w0.45"   # → in at (1176,297)
cargo run -p ll_game -q -- --spawn "1440,283" --script "a1.2"    # → in at (1325,283)
#   each then → "A_WYJSCIE's exit (1020,692) … standing on the authored
#   bank at (984,686)". A column is water, not a surface: what DROPS into
#   one, straight down its middle, is taken at the moment its body is in
#   it and never reaches the rock under the water.
cargo run -p ll_game -q -- --spawn "1300,313" --script "i1.0"
#   → "the lion goes into the water at (1300,313)": standing in the water
#   of a fall that runs is not a thing the level offers. Its rock BESIDE
#   the water (the head runs 1261..1338, its column only 1275..1325) is
#   stood on, and once the stone is planted the whole head is.
# The top of a running fall is NOT a wall: the level puts no barrier and no
# water at any crest, so a hop from the cliff carries him over the column.
cargo run -p ll_game -q -- --spawn "1360,283" --script "a0.3,j0.2,a0.3,i0.5"
#   → no "goes into the water"; he comes down at x≈1254 on the far rock
# THE WATER COSTS HIM LIFE. Nothing in the readable data says so — the
# level's `DRECT` box writes no number, and the reference build spends his
# energy in three places only (an animal's `damage=`, the balloon's `+32`,
# and the `-1` below the level) — so this number is ENGINE LAW, and the
# level supplies its own size: TEN, what the spider, the sep and the rhino
# all write as `damage=`, and exactly one frame of the ten-frame
# `hud_energia` face the HUD draws (`WATER_DIVE_DAMAGE`). It is paid when
# the level's region or one of its falls' columns takes him, and once per
# plunge however long that plunge runs. It used to be 5 — half a frame, and
# the meter's frame index rounds that to NO frame at all, so in play the
# water took nothing he could see (the user, 2026-11-30: "falling to water
# should give demage").
cargo run -p ll_game -q -- --energy 60 --spawn "1440,283" --steps 200 --script "a1.2"
#   → "the lion goes into the water at (1325,283) facing Left, down the
#     column to the pool at y=608: energy 50" — one cost at the crest, and
#     the same plunge carried down the column and out on the bank asks for
#     nothing further. Each of the other two heads says the same (`--spawn
#     "1050,292" --script "w0.45"` in at (1077,295), `--spawn "1150,296"
#     --script "w0.45"` in at (1176,297)`), and so does the lake itself:
#     `--energy 60 --spawn "1250,600" --steps 400 --script "i1"` answers
#     "the lion goes into the water at (1250,677) facing Right: energy 50"
#     and then the authored exit carries him out onto the bank at (984,686).
# THE LEVEL'S OWN WALLS (`blokady=zar.blk`, six records, read at load and
# never added by the engine — see `level_walls`). The original asks them of
# every mover's box every step, the lion's included, and its lion answers
# by walking against the face (`A_ZABLOK(x)=AC_BLOK`); stopping at the face
# is that settled end state (the walk-in-place pose is not implemented).
# Three of them are behind the boulder stations, and each one covers only
# the vertical band of its own step. With `RUST_LOG=ll_game=debug` a face
# that stops him is named once (not once per tick):
cargo run -p ll_game -q -- --spawn "1400,270" --script "w0.6"
#   → "a wall at 1462 stops him at (1430,284)": his edge at the face of
#     `1462,244,28` (started at 1450 he would already be past the face)
cargo run -p ll_game -q -- --spawn "1480,231" --script "w0.6"
#   → "a wall at 1540 stops him at (1508,232)"
cargo run -p ll_game -q -- --spawn "1560,140" --script "w0.4"
#   → "a wall at 1620 stops him at (1588,187)"
# and one stands inside the third fall's column (`1299,341,118`), from 28
# px UNDER its crest down to the bank shelf — so the walk along the bank
# under the falls is closed there, while the falls themselves are crossed
# at the top.
cargo run -p ll_game -q -- --spawn "1240,504" --script "w0.6"
#   → "a wall at 1299 stops him at (1267,504)", his edge at that face
# A stone that has COME TO REST joins them: its `A_STAND` carries the
# authored `SOLID` word and the original's SOLID pushes a body out of its
# sides, not only up, so seating a boulder puts the two faces of its body
# into the same terrain (`Boulder::side_walls`; a waiting or rolling
# stone carries no such word and presents nothing):
cargo run -p ll_game -q -- --give stick --spawn "1450,270" \
    --steps 700 --script "e,e,a0.3,x,i2,a2.5"
#   → "boulder stands at (1308,313)", "the seated stones are part of the
#     rock now: 2 faces added", and the walk back left ends with
#     "a wall at 1339 stops him at (1371,283)" — flush at the face of the
#     stone he planted. On the build before it the same script walks
#     THROUGH that stone and answers "the lion goes into the water at
#     (1225,378) … down the column to the pool" — through the rock and
#     off the cliff, at the foot of the fall he had just closed. He is not shut in: the same
#     run with `,j0.1,a1.2` after it takes him up onto the stone's top
#     (`x=1312 y=265`, the top as it is drawn) and off its far side, and
#     standing on one top he walks ACROSS it — a face starts at the top,
#     so his own band is never inside it.
# …and a fall whose stone stands in its head offers nothing. The same walk
# after that stone is planted (`a0.3,x` works the station at (1360,283)):
cargo run -p ll_game -q -- --spawn "1450,270" --script "e,e,a0.3,x,i1,a1.2" --give stick
#   → no "goes into the water": that column is closed, and the stone
#     standing in its head stops the walk short of the drop
# BODIES IN HIS WAY ARE AUTHORED, STATE BY STATE (see `main.rs::solid_word`,
# `body_push`). The reference build asks an object's CURRENT state for the
# SOLID-family word its `control=` line writes (`ll_level.c::FUN_00053ae0`:
# "an object is A when its CURRENT state carries SOLID"), and the words do
# different things: a plain `SOLID` neither side gives way — the other body is
# displaced by the whole penetration — while `SEMI_SOLID` answers a fifth of it
# and NOTHING for a touch of 5 px or less, and never holds anyone up. What
# this level writes, verbatim through the cook as `ObjectAnim::solid`: `SOLID`
# on `[A_STAND]` of the three stones and nowhere else (`KAMIEN1.MOV`) — that is
# exactly the difference above, a seated stone being rock and a held or rolling
# one not; `SEMI_SOLID` on `[A_RUN]`/`[A_ATAK]`/`[A_DOSTAL]` of the spider,
# rhinoceros and lizard, NOT on their `[A_DEAD]`; and no such word at all on
# the fish, so the fish never is a body. A pair is separated along its
# SHALLOWER overlap, and only if it overlaps on both axes at all — a meeting
# that is vertical is being on top of a thing or under it, and a body that
# gives way holds nobody up. This is what had closed the top boulder station:
# the spider hanging over that step (`PAJAK` at 1460,120) overlapped the lion
# 32 px sideways while their boxes did not meet top to bottom at all, and the
# old engine shoved him the whole 32 px — off the step's edge at 1402 — so the
# stone gesture, which is planted-feet work, cancelled on the next tick:
cargo run -p ll_game -q -- --give stick --spawn "1455,225" --steps 500 --script "e,e,a0.2,i0.3,x,i3"
#   → "the lion works on the boulder at (1420,231)" and THEN "boulder at
#     (1420,231) pried loose" → "boulder stands at (1218,314)", the authored
#     stop for that station. Before it the same script printed the first line
#     and nothing else, and no station could be finished this way. A body he
#     does meet still keeps its ground: walking into the rhino he is pushed
#     back out every tick and cannot pass through it, and its charge still
#     knocks him back (see the fight scenarios below).
# THE BLINK KEEPS THE BODIES OFF HIM TOO. The reaction's rows mean
# nobody is home to be bitten — and a body that is not there to hurt
# him is not there to shove him sideways either ("during i-frame
# phisical efect should also dont touch not only give no demage", the
# user, 2026-11-30). While `Lion::in_hit_window()` runs — the countdown
# of which the blink is only the visible half — `push_lion_off_-
# bodies` answers for every animal: nobody is moved, and no velocity is
# taken. The window is exactly the one `hit_from` armed — the same
# `A_DOSTAL` rows as the grace — so the moment the flicker ends the
# rhino he was standing against pushes again. It is a small thing on
# paper (a `SEMI_SOLID` body pays a fifth of the penetration) and a
# different game in the hand: with the key still down he comes back
# out of a hit at the animal instead of being dragged off it. Same
# walk into the same rhino (`--spawn "1600,660" --steps 900 --script
# "w6"`): frame 60 read `lion x=1619.2` while the blink ran and now
# reads 1614.6 — a nudge he no longer takes — while every sample
# outside a blink is byte-identical (frame 420: 1665.7 both). Test:
# `a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him`, on
# the level's own rhinoceros: the same meeting that moves a lion who
# can be hurt leaves the one whose rows are running exactly where he
# stands. Asked separately from the picture (2026-12-01: the blink goes
# at the rock and the boulder, see the fight block below), that is why
# the guard reads the window and not the flicker: up the rock with the
# pickaxe he is not blinking and still is not shoved.
# THE PICKAXE AND THE ONE ROCK IT CLIMBS (see `lion::ChiselZone`): the
# level authors exactly one place for it — `KILOF_PL,1760,590;1832,620`
# on the east bank, drawn over the platform `1755,626;1814,619`, and a
# `RECT,1820,380;1970,410` band at the top of that rock, over the ledge
# `1838,371;1925,347`. Stand on that platform inside the box, FACE RIGHT
# (that is the box's own verb, not our invention), hold the pickaxe
# (the GRABG at (2113,350), then the equipment key) and press X: `A_KILOF`
# answers — the level's own rows, `F=0,0 G=0,0` with `m 9,-40` words in
# the loop the state writes — no gravity, no walk, the `use` sheet
# chopping and an arm's length up the rock per pass. The climb ends where
# the state's own last row reads `AC_RECT`, and its only exit at the top
# is `A_JUMP_S`: the hop onto the authored ledge. Press X anywhere else
# and it is not this: the same key is the stone gesture, or — where
# neither answers — the tool held out (next section).
cargo run -p ll_game -q -- --spawn "1790,620" --script "e,e,i0.3,x,i4,w0.6" \
    --give pickaxe --shot top.png
#   → "the lion puts the pickaxe into the rock at (1790,622)" → "the lion
#     cuts his way up the rock to (1844,380) and jumps out", on the ledge

# THE TOOL KEY AT NOTHING IS THE TOOL HELD OUT (`start_wind`,
# `Action::Wind`). Pressing X with the stick or the pickaxe in hand where
# neither a boulder's station nor the rock answers used to do nothing at
# all — no pose, no answer to a press. It turns out the record answers:
# his script writes the second branch itself, in the same state, with the
# same key and the same tool word and no target word at all:
#
#     [A_DRAP] A_KAMIEN(1)    = K_FIRE,AC_STONE,K_F3   the stone answers
#     [A_DRAP] A_KAMIEN_PR(1) = K_FIRE,         K_F3   nothing here
#     [A_DRAP] A_KILOF(1)     = K_FIRE,AC_KILOF,K_F4   the rock answers
#     [A_DRAP] A_KILOF_PR(1)  = K_FIRE,         K_F4   nothing here
#
# And the pose is not a new one either: both `_PR` states are the real
# gesture's own sheet — `seq=stone`, `seq=use` — and only frames the real
# gesture draws, `0,1,2,3,2,1,0`: the tool raised toward the target and
# back down, ending on the frame it began on, which is why playing the
# list once and HOLDING its last row is the pose (the test
# `the_level_writes_both_tool_wind_ups` reads exactly this off the shipped
# level). The clock is the state-feed ÷4 the real gestures run at, so the
# wind-up takes 0.53 s of the level's 2100 authored ms — the same pace as
# the work it stops short of. Its exits are the two its record names and
# no others: `!K_FIRE` (the key let go, read in `Lion::step`) and
# `!K_F3`/`!K_F4` (the tool out of his hand, which belongs to the kit, so
# the equipment key calls `end_wind`). While it runs the feet are planted
# like the gesture it stands in for: no walk, no jump — those two states
# name no arrow key and no jump at all. A weapon in hand never gets it
# (`A_FIGHT`'s raiser has no target word either, so the attack always
# answers first), and a level whose lion writes no `_PR` state gets
# nothing, as before: no invented shrug.
cargo run -p ll_game -q -- --spawn "1500,190" --steps 900 \
    --script "e,e,x1.2,i0.2,x,i2" --give stick
#   → "nothing here for the stick — the lion holds it out (A_KAMIEN_PR: 7
#     rows over 0.53 s)" TWICE, and the same script with one long hold
#     instead — `e,e,x3.2` — gets it ONCE: the pose follows the key, not a
#     repeating press (2 vs 1, counted from the log). Same place, the real
#     thing still wins: `--spawn "1500,190" --script "e,e,a0.5,x,i6"` walks
#     him to the boulder's station and answers with "the lion works on the
#     boulder at (1420,231)" → "pried loose", not with the pose. Facing the
#     other way at the pickaxe place it is the pose instead of the climb —
#     `--give pickaxe --spawn "1810,618" --script "e,e,a0.4,i0.3,x,i2"` →
#     "nothing here for the pickaxe — the lion holds it out (A_KILOF_PR:
#     7 rows over 0.53 s)" — because the box's own verb wants him facing
#     right. Pictures say nothing decisive here: the pose is drawn from
#     frames the real gestures already draw, and it ENDS on the frame it
#     began on, so the deciding measurements are these log counts and the
#     unit test that walks the whole cycle (`lion::
#     the_tool_key_at_nothing_holds_the_tool_out_until_the_key_is_let_go`).

# FIGHTING (see `FightKit`, `creatures::Creature`). Both of his weapons
# and every animal on the map are authored fight states: his `A_FIGHT`
# family (`seq=fight`, the machete) and `A_FG_PACKA` family (`seq=fight2`,
# the packa), each in the three poses HIS RAISERS pick — `A_FIGHT(1)=
# K_FIRE,K_F1` on the ground, `A_FIGHT_DOWN(1)=…,K_DOWN,…` with Down held,
# `A_FIGHT_UP(1)=…,K_GEN1,…` on air — then the end each of them NAMES
# (see the next block but one: the machete's is `A_FIGHT_END`, the packa
# carries its own), and `A_DOSTAL` (`seq=hit`) as the reaction his script
# raises out of EVERY state, `I -320,-250` and all.
# The animals carry their own `A_ATAK`/`A_DOSTAL`/`A_DEAD` too, and they
# are SOLID: they stop him and the only way past is over them. A hit lands
# ONLY inside the window a state arms — his own `ATC_ON`…`ATC_OFF` rows,
# cooked as `StateTimeline.atc`, and an animal's the same way: `A_ATAK`
# writes them too and they are cooked as `ObjectAnim.atc` (FORMAT_VERSION
# 20), which is what puts each bite where its own art has the weapon out.
# The window's OPENING is then held back to the row the animal's own art
# reaches on — `ObjectAnim.contact`, measured at bake time off the packed
# frames against the pose the animal stands in (FORMAT_VERSION 34). A
# record's `ATC_ON` says when a blow MAY land; the art says where it
# lands, and for the rhinoceros those are not the same row. The opening
# can only ever be moved LATER, never earlier and never past `ATC_OFF`.
# They are NOT one shape: the spider arms at `-7,400,ATC_ON` and lets go
# at `-12,400,ATC_OFF`, the last rows of twelve; the louse arms rows
# 4…8 of eight, the sep 5…10 of twelve, the rhino 4…8 of nine. Opened on
# the art, this level's four attacks are out from rows 7, 6, 6 and 5 (0.60,
# 0.50, 0.50 and 0.40 s) — for three of them the record had it exactly
# right, and the fourth was a row early. A touch
# outside the window never hurts. Life and bite are the placement's own
# `energy=`/`damage=` (worm 20/15, spider 50/10, sep 40 and 80/10, rhino
# 60/10, fish 20); the lion's
# is 22×16/10 = 35 (reference PR-550/PR-551). Out of energy costs a life
# and the next one starts at the level's 100, and the interface says both:
# `hud_energia`'s ten frames ARE the meter (the face fading to a bald
# head), `cyfryd` counts the lives.
cargo run -p ll_game -q -- --spawn "1240,500" --sim 4 --shot spider.png
#   → "actor 71 starts its attack at the lion 4 px to its right: 1.20 s
#     of rows, its bite out at 0.60..1.20 (its own ATC_ON…ATC_OFF rows,
#     opened on the row its art reaches on)"
#     — the spider on the ledge above the pool. The same command on the
#     build before it read `0.48..0.96`: the shape this engine guessed
#     opened the hit before the art had its fangs out and shut it while
#     the bite was still in the air, which is the desync — the lion was
#     hurt first and the attack was seen afterwards.
# ONE PRESS, ONE BLOW — and his states write more than one blow.
# `[A_FIGHT]` arms TWO strikes (`8,300,ATC_ON … 13,100,ATC_OFF`, then a
# second wind-up and `17,100,ATC_ON`), and `A_FG_PACKA` writes
# `15,200,GOTO 8`, its thrust run again. So the row list is read as the
# blows it writes (`state_blow_spans`, and `FightSpec.blows`): a press
# answers ONE of them, the rows after that blow are not played unless he
# asks, and a press made inside a swing is kept — his raisers say so:
# `A_FIGHT(x)=K_FIRE`, `A_FIGHT_DOWN(x)=K_FIRE`, `A_FG_PACKA(x)=K_FIRE`,
# `A_FG_PACKA_DN(x)=K_FIRE` raise the attack at ANY row of the one
# already running — and answered at the row where the next blow of the
# SAME state begins: the pose goes on, no sheathe stitched between.
# PAST the last blow his rows write, the same raisers answer by CYCLING
# them: the first blow's animation again, then the second's, as many
# times as he keeps asking — repeating only the LAST one would be one
# animal stuck on half its swing. A press made inside a swing is never
# dropped: `Lion::chain_asked` answers it at the junction where that
# blow ends and its next begins.
#
# WHETHER A KEY HELD DOWN asks as well as a press is NOT in the record —
# all four ground states write the same `X(x)=K_FIRE` line and the
# reference build matches such a line against the live key
# (`ll_play.c::live_bits_with`) — so it is `FightSpec::chain_on_hold`,
# ENGINE LAW at the player's word ("machete attack works the same for
# long pressing and for a key stroke — long pressing should not work
# like packa"): the PACKA runs while the key is down, which is also what
# its rows do by themselves, one thrust cycling into the next
# (`15,200,GOTO 8`); the MACHETE answers one press per blow. Hold X with
# the machete and he swings once, sheathes, and stands — however long
# the hand stays on the key. Press it in series and the chain runs with
# either weapon.
# `FightSpec::chain_on_press` is not a decision — it is the question
# "does this state's own header raise THIS state at row `x` on `K_FIRE`",
# read off the baked transitions, and the four ground states answer yes.
# ENGINE LAW is only how many times the chain may run: the record writes
# its continuation exactly ONCE (`[A_FIGHT]`'s `19,100,GOTO 11` is
# followed by a plain `19,100`, so the rows cycle twice and stop) while
# the raiser is written at EVERY row, and this engine answers as many
# chained blows as there are presses. A press after a finished chain is
# kept as a press for a whole new attack (`Lion::fight_queued`, the same
# shape as the jump key's buffer), so mashing never multiplies. The two
# air poses write no self-raiser at all — `[A_FIGHT_UP]` ends at row 9
# into the jump — and their attacks end at themselves, never chain. And
# a press made while the sheathe runs answers FROM the sheathe, because
# `[A_FIGHT_END]` raises `A_FIGHT(6)=K_FIRE,K_F1` in its own header: the
# weapon comes straight back out, and the hide after the new blow plays
# whole, not with the rows the interrupted one had left.
# THE CYCLE DOES NOT DRAW THE WEAPON AGAIN. `[A_FIGHT]`'s opening rows
# (`1,300 2,300 3,300`, frames 1-3 of `seq=fight`) show the lion
# reaching an EMPTY PAW behind his back and pulling the machete out;
# `[A_FG_PACKA]` opens the same way, the packa coming onto his paw.
# That is the weapon leaving the bag, and it belongs to the FIRST
# attack of a chain — by the time anything cycles, the paw holds it
# already. So cycling back to that blow plays the state's CYCLE version
# (`main.rs::cycle_replay` → `FightSpec::cycle_replay`): the same
# first blow's rows cut to begin at the state's OWN first `ATC_ON`
# row, the one line in the record that says the strike has begun —
# the same marker this engine already reads as where its attack
# exists. The drawer draws what the state ARMED (`Lion::
# fight_blow_rows`), not the spec by index, so a loop shows a swing
# and never a paw reaching behind a backpack. ENGINE LAW names only
# the cut: the row list cannot say which art holds the weapon, and the
# arming row is the only row that can.
# EACH HAND ENDS WITH ART OF ITS OWN. A state's own lines say where it
# hands off when its rows run out, and the cook keeps them verbatim now
# (`StateTimeline::transitions`: the state, the row OF THAT STATE the line
# names, the condition words; FORMAT_VERSION 19). Read that way the
# answers differ, and none of them is the other's:
#   * `[A_FIGHT]` writes `A_FIGHT_END(1)=AC_BREAK_NEXT` — the machete has
#     a sheathe, `seq=fight` walked back from frame 9 to 2.
#   * `[A_FG_PACKA]` writes `A_DRAP(1)=AC_BREAK_NEXT` and no sheathe at
#     all, because its own rows hide it: the five rows PAST its `GOTO`
#     (`6,200 5,200 4,200 3,200 2,200` of `fight2`) are the packa coming
#     off his paw, and they are walked only when the loop is NOT taken.
#     So a blow now ENDS at the row the state loops from (`state_blow_spans`
#     stops at that fork) and the put-away is the end of the attack, not
#     the last third of the swing — which is what made the packa take his
#     glove off in the middle of a punch and then sheathe a machete.
#   * `[A_FIGHT_DOWN]`/`[A_FG_PACKA_DN]` write no break (they stand back
#     up through their own `A_DRAP(1)=K_GEN1`) and `[A_FIGHT_UP]`/
#     `[A_FG_PACKA_UP]` hand to `A_JUMP(9)=AC_BREAK_NEXT`: neither owns
#     sheathe art, so neither is given any.
cargo run -p ll_game -q -- --give packa --no-bg --spawn "900,650" \
    --steps 285 --script "i1,e0.2,i0.3,x0.2" --shot packa-end.png
#   → "packa attacks (Ground): 2 blows, this one 90 ticks, strike open at
#     ticks [(48, 84)]" — the swing is 90 ticks, where it used to be 120
#     with the put-away inside it, and the strike window is untouched. At
#     step ~250 he is in his own five hide rows (`fight2` frames 5,4,3);
#     at step 285 he is standing. The same command on the build before it
#     is still sheathing at that step, with the machete's `fight` frames:
#     the difference is 867 px of his own body, in one 50x63 block at
#     rows 286-348, cols 288-337, and nothing else in the frame.
# THE SWING GIVES WAY. `[A_FIGHT(1)]=K_JUMP` and `[A_FG_PACKA(1)]=
# K_JUMP` name the jump as the state's own way out; this engine answers
# that key at ANY row of the pose or the sheathe, and the direction key
# on the far side of his facing with it — the step back. ENGINE LAW, and
# a wider reading on purpose: the authored raiser is written on row 1
# only, which in the window is a swing you cannot leave, and a good
# implementation outranks a faithful one here (`Lion::fight_gives_way`).
# THE BLOW STEPS HIM FORWARD — ONLY ASKED: `A_FIGHT` writes `FC 100,0`
# on row 9, `FC 90,0` on 10 and 11, `FC 100,0` on 15, `FC 120,0` on 19 —
# the engine's PULL channel (reference PR-250), cooked as the state's
# `pull` list and applied as a velocity for those rows only. Its units
# are the original's velocity register, where a walk settles at 180
# (PR-523/529's measured law), so `FC 100,0` is half this engine's
# walk. A pose whose rows write no `FC` — every air pose, the packa
# cut — stands its ground. And the ground rows carry only while the
# player HOLDS a direction toward the side he faces: the carry answers
# `StepInput::push`, what the keys actually say under the pose's
# planted shadow, not the shadow itself. ENGINE LAW, at the player's
# word ("character should go forward during attacking only when is
# pressed directional arrow"): a swing that slides him on its own reads
# as the animal lunging unasked. A key held AGAINST the facing is the
# step back (`fight_gives_way`), and the air poses carry with the air
# body as their own records raise them.
# BOTH ORDERS OF THE KEYS ANSWER. His script raises the ground attacks out
# of the WALK exactly as out of standing still — `[A_WALK]` writes the
# same `A_FIGHT(1)=K_FIRE,K_F1` and `A_FG_PACKA(1)=K_FIRE,K_F2` as
# `[A_DRAP]` — and a record that never says which key came first may not
# be implemented as if it did: arrow-then-X and X-then-arrow both start
# the blow. The pose stays planted: the stride's speed goes at the entry,
# exactly as a chained next blow drops it, and what moves him through the
# swing after that is that state's `FC` rows and nothing else. (The rule
# here before — a press dropped while walking, at an earlier word of the
# same player, "the original allow attack only on standing" — was wrong
# in the window: the answer he wanted was the blow.) The air `_UP` poses
# keep the air body, as their own records raise them only on air.
cargo run -p ll_game -q -- --give machete --spawn "900,688" \
    --steps 200 --script "i0.3,x0.3,i1.0"
#   → the attack runs and x never moves: 900.0 at every frame. The
#     capital script verbs (`W`/`A`: the key HELD, no walk before it)
#     say what the carry asks — `… --script "i0.3,W1.2,i0.5"` → x
#     910.9 mid-swing, ~17 px over the whole swing: those FC rows' own
#     measure (their 540 units × FC_PX_PER_UNIT over their 27 ticks).
#     And both orders: `w0.4,W1.2,i0.4` — walking, then the tool key
#     with the arrow still down — answers "machete attacks (Ground)" and
#     takes him 900 → 942.0 in the stride → 953.7 through the swing.
#     `w0.5,x0.5` (the arrow LET GO at the press) starts the same pose
#     and plants him at 946.2 for the rest of it: the walk's speed went
#     at the entry and no key is asking for the carry.
# THE THROW (`A_RZUT`, `seq=throw`): T asks for it and his own record
# answers — `[A_RZUT(1)]=K_ALT` out of the standing states, `A_DOSTAL` on
# `AC_ENEMY_ATC`, `A_FALL_DOWN` the moment he is on air. It is a ground
# gesture with planted feet: eight rows of 300 ms, no step in it, and a
# blow cancels it. What he throws is the fruit in the bag — the bowl in the
# corner counts it — because his script names no tool condition and no
# ammunition line anywhere, so the bag is the only place "he has nothing in
# his hand" can be answered. The fruit is spent at the row the hand OPENS,
# not at the keypress: a gesture cut short by a blow costs him nothing, and
# an empty bag never starts one.
# WHICH ROW opens the hand comes off the picture, not off this engine:
# frames 0..6 of the `throw` sheet still carry the 12×13 fruit — the very
# sprite the level's trees hang — and the last two draw the arm finished
# with nothing in it. So the release tick is asked of the same animator the
# window draws with, and it answers with the first tick that shows the
# gesture's LAST frame (64 of the 72 the state runs at this engine's row
# clock): the fruit leaves the hand on the last frame of the animation, and
# never one tick before it (`throw_state_ticks`, `Game::throw_release_rows`).
# The body that flies is the level's own `POCISK` class — the same record
# its trees hang, one script for the whole class — and its `[A_RZUT]`
# writes the whole flight in one row word: `F 1200,-300`, then `ATC_ON`
# (it reaches with its body from there on), then `WAIT K_NEVER`. The cook
# keeps that word as `ObjectAnim::launch`; the reference applies the same
# pair ONCE, at the row's admission, to the object's velocity register and
# scales its x side by the object's direction word (`ll_play.c::apply_row_pull`,
# PR-253) — so here too the x side follows the thrower's facing and the y
# side does not.
# ENGINE LAW ×3, and the standing steer (playable before exact) chose all
# three: (1) the pair is read at the unit this engine already reads his
# impulse words in — `I -320,-250` of `A_DOSTAL` is 320 and 250 px/s — and
# the body then falls under the WORLD's gravity, the pair his own body is
# under, not the state's `G=0,80`: at 80 px/s² that same launch floats for
# 7.5 s and crosses 9000 px, and a throw that never comes down is not a
# throw; (2) the size of that launch is this engine's (`THROW_ARM` =
# 620 px/s of forward), not the record's — the `F` line is a CLASS word,
# the same pair in the script of all 18 of the level's fruit, and read at
# full size it carries the body some 640 px, most of a screen, past
# anything the player is aiming at and anything that can bite him back.
# What is kept is what the word actually says: its 4:1 ratio, so the throw
# still has the record's line in it, at the size of a man's arm — 207 px
# of reach measured, a little past the reach of his own machete; (3) the
# record says only that the flight does not end by itself,
# so what ends it is the meeting — an animal (the reference's answer entry
# for `POCISK` SPENDS the object; the blow is his throw at the force of his
# arm, one fruit one machete blow, `LION_CONTACT_DAMAGE`, and one reach id
# per body so one fruit reaches each animal exactly once), then the ground,
# the map's edge, or 4 s of air. What it turns into is the record's own
# `A_DEAD`: seven rows of `pocisk_dym`, 0.35 s of smoke at the place it
# stopped. A body that finds no ground under it at all — this level has
# gaps in its ground lines, pits between one ledge and the next — leaves
# the level: the flight ends, and no puff is drawn, because there is no
# place in the level to draw one.
cargo run -p ll_game -q -- --give coconut --spawn "1550,660" --steps 400 \
    --script "i0.5,t0.2,i1"
#   → "the lion draws back the fruit he carries, 72 rows of A_RZUT", then
#     "the fruit leaves his hand at (1582,654): tick 64 of the throw, the
#     row its art has no fruit in it" — 32 px forward of his anchor and 33
#     above it, measured off that last frame — and "the thrown pocisk
#     reaches the nosorog at (1689,685): life 60 -> 25". Two fruit and the
#     rhino is beaten: one fruit and one machete blow are the same blow.
#     The reach of the arm, on open ground (`--spawn "1900,660"`) → "the
#     fruit leaves his hand at (1932,650) … comes down at (2139,679)":
#     207 px. Facing the other way the x word turns with him: `a0.3,t0.2`
#     → "the fruit leaves his hand at (1488,655) … is out of the level at
#     (1256,701)" — the same 230 px the other way, into the gap in the
#     level's ground south of the rhino.
#     And with an empty bag there is no gesture at all: `--script "i0.5,t0.2"`
#     (debug) → "nothing to throw at (1550,687): the bag is empty".
# THE BIRDS THROW WHAT THEIR OWN RECORDS CARRY. `ZWIERZ1.DES` ends each of
# the two bird records with a fifth line — `SEP,dummy,sep.mov,300,450 /
# damage=10 bounds=290,440 scope=40 energy=40 / POCISK,jajo.ani,jajo.mov,
# 0,0` — a body of the `POCISK` class in that class's own egg art, kept at
# the animal that wrote it (the cook law above). An animal whose record
# wrote no such line has no ammunition and never throws
# (`ThrowRecord::carried_by`, `Creature::carries_thrown_body`).
# What a throw is, in this engine:
#   * what the gesture is aimed WITH is one line: its own body where its
#     body reaches, the body it carries only past that. ENGINE LAW
#     (`MELEE_REACH` = 60 px), read off the art of the gesture itself:
#     `sep_attack` is twelve rows whose `ATC_ON` row is the egg leaving
#     the hand and whose next rows are the bird throwing its whole weight
#     after it — wings out, its drawn body reaching some 60 px past its
#     own anchor where its standing art ends at 30. So the throw's near
#     edge IS the body's far edge, and ONE box answers both questions —
#     what the animal swings at and where that blow lands — because an
#     animal that has to decline to hit what it could hit is only
#     confusing. An animal the level gave nothing to throw keeps the
#     40 px reach of the class box (`ATTACK_BOX`): a rhino, a lizard, a
#     fish are met at contact, which is what their rows are for;
#   * the release row is the animal's own `ATC_ON` — the row its reach
#     opens on — which is the row its bite is asked at, so the throw and
#     the gesture are one thing (`Creature::throw_due`; one body per
#     gesture, the same reading the lion's throw asks of its own animator);
#   * the target is what the animal can HIT. ENGINE LAW, and the level is
#     why: both its birds stand on a ledge that runs OVER the path below
#     them, so a lion walking that path is under the ground the bird
#     stands on — its body cannot reach him and a body let go there lands
#     on the perch, 180 px above him. `scope=` still says how far an
#     animal looks; for an animal carrying ammunition the ground also says
#     what it can see (`Terrain::line_crosses_ground`, an exact
#     segment-vs-segment test). A lion under the perch is no target at
#     all — neither chased nor thrown at — and the bird walks its ledge as
#     if he were not there;
#   * and a throw aims only at a lion who STANDS. The animal does not
#     commit to a body crossing its ledge in mid-air: the player jumping
#     up onto a terrace had the egg already on its way the moment his
#     head crossed the edge — a throw spent on a lion who only meant to
#     arrive and often fell back off. A thrown weapon aims at ground a
#     target holds: the animal waits for the landing, and a lion who
#     never lands is never a target (`Creature::step` asks
#     `Lion::grounded` for the throw line). A bite keeps its answer for
#     a lion in the air too — the body's reach is a contact, and contact
#     does not wait for landings;
#   * the flight is AIMED, not fired. ENGINE LAW, and the record's own
#     `F 1200,-300` is why: that is a fruit's line drive, and its `-300`
#     of lift raises the body 37 px — a bird 55 px tall throwing at a lion
#     standing on the same ledge would pass the egg under his feet. The
#     animal's throw keeps from its record the class, the art, the smoke,
#     the cost and the fact that the flight is a `POCISK` flight under the
#     world's gravity; what it solves for is the speed, so the body
#     arrives where the animal aimed (`Thrown::aimed_at`), and
#     `THROW_SECONDS` = 0.55 s is what makes that an arc the lion has the
#     time to answer. The solve is written against the two gravities this
#     world uses — rise under `GRAVITY_RISE`, fall under `GRAVITY_FALL` —
#     so the arrival is exact rather than approximate;
#   * and it is NOT aimed ahead of him. An animal throws at where the lion
#     STOOD when its gesture BEGAN — the aim is taken as the attack
#     starts, at the same moment a bite takes its aim, because the
#     wind-up and the throw are one gesture and a player who sees it
#     start is playing that one (the user, 2026-11-30: "targeting for
#     distance attack should be done on begining of animation, not same
#     way like mlee attacks"). That is what keeps the egg avoidable by
#     the one answer this game gives, and makes walking work twice: out
#     of the line during the wind-up, out of the landing during the
#     flight. A lion who never moves is met for the animal's authored
#     `damage=` — 10, the same number its bite carries — and a lion who
#     keeps walking walks out of it.
cargo run -p ll_game -q -- --spawn "430,500" --steps 1000 --script "i3"
#   → "the level's animals carry 2 thrown record(s): sep2 at (2120,200),
#     sep at (300,450)", then "the sep at (300,517) throws what its own
#     record carries: a pocisk leaves it at (318,476), aimed at (430,442),
#     10 off the lion" and "the thrown pocisk reaches the lion at
#     (435,454): energy 90". Walk AWAY from it instead (`--spawn "430,500"
#     --steps 700 --script "w1.5"`), and the aim it took at the start is
#     the aim it keeps: "a pocisk leaves it at (318,477), aimed at
#     (432,442)" while the lion is already at 521, and "the thrown pocisk
#     comes down at (458,505)" — behind him, never reaching him. On the
#     build before this reading the same steps logged `aimed at (472,449)`
#     and "the thrown pocisk reaches the lion at (491,482): energy 90":
#     walking during the wind-up bought nothing, only the flight did.
#     (Walking LEFT is not that answer: `--script "a3.0,a2.0"` walks him
#     into the animal, which walks at him, and the perch's own geometry
#     stops him near x=430 — that recipe lands a hit, and did before this
#     change too. Stand UNDER the
#     perch (`--spawn "360,680" --script "d3.0,a3.0"`) and the bird never
#     moves for you at all.)
# Meet it on ITS ledge, though (`--spawn "240,510" --steps 1500 --script
# "i1.2"`, `-p ll_game` with `RUST_LOG=ll_game=debug`), and the same
# animal answers twice, one gesture at a time: at 60 px it takes its own
# `sep_attack` rows out with no egg in them — "actor 75 starts its
# attack at the lion 60 px to its left: 1.20 s of rows, its bite out at
# 0.50..1.00 (its own ATC_ON…ATC_OFF rows, opened on the row its art
# reaches on)" and then "the sep hits the
# lion for 10 at (300,517): energy 90" — and at 112 px, one step past
# the reach of its body, the same rows end "…and the body it carries
# goes with it".
# ONE STARTED ATTACK, ONE BLOW ON THE LION. A strike window that
# outlasts the lion's own reaction used to land the SAME attack on him
# twice — his grace was the only clock between two aims of one gesture
# ("spiders and sep can do double hit", the user, 2026-11-30). Walk
# INTO that window and it shows: `--spawn "240,510" --steps 900
# --script "w2"` used to log `the sep hits the lion … energy 90` and
# `… energy 80` with NO second attack between them; now every
# "starts its attack" is followed by at most one hit, and the second
# one only comes from a new gesture (`Creature::lion_bitten` /
# `note_lion_bite` — `hit_by_lion`'s per-swing budget, this way
# round; a window wholly swallowed by his grace spends nothing, so
# the same gesture may still reach him once he can take it, exactly
# like the swing id).
# A DEATH RECORD THAT CARRIES ITS OWN `F` WORD IS ANIMAL SAYING: THIS BODY
# IS NO LONGER STANDING. `SEP.MOV`'s `[A_DEAD]` writes `G=0,70` and eight
# rows of `F 0,-70` — the only animal death record on this level with a
# vertical word of its own, and the one whose art (`sep_death`, 12 frames
# of it, 810x132 baked)
# IS the bird hanging under a parachute. ENGINE LAW ×2, and the record is
# why both are needed: (1) what is read from that word is the fact, not the
# direction — taken literally the same `-70` is written by EVERY row, which
# carries the bird off the top of the level, and the `T=20,30` beside it
# would hold the fall to a 30 px/s crawl the art has no need of. So the
# body is let go of the surface it died on, that surface is asked not to
# catch it on the way past (`Terrain::surface_below_ignoring`), and it
# falls under the `G=0,70` that same state writes, still cycling its dying
# art; (2) the state's clock ends the dying ART and gravity ends the
# falling BODY — they are not one clock, and taking the shorter of the
# two is what used to blink the bird out in mid-air: its 14 rows run at
# the ÷4 row clock in 1.6 s, its perch stands some 165 px above the path
# under it, and two seconds of falling is the difference. A body in the
# air is never `dying_finished`: the bottom edge of the map, or real
# ground, ends it (`Creature::left_the_level`). An ALIVE animal that
# falls into a pit is still put back on its post — that is the level's
# hazard answered, not a death.
# A STATE'S OWN JUMP WORD SAYS WHICH OF ITS ROWS REPEAT. `GOTO n` names
# one of the state's rows from 1, `GOTO_REL -n`/`GOTOREL -n` count back
# from the row that wrote them, and the cook keeps the word with the row
# that wrote it (`ObjectAnim::loops`, manifest v24 — the words were
# already read for the lion's states, and never once for an object's).
# `[A_DEAD]` of `SEP.MOV` ends `-12,400,GOTO_REL -3`, and that is the
# whole of what the bird does next: rows 11…14 of its own death, the four
# frames of it under an open parachute, again — never the standing and
# tumbling rows before them. The engine plays those rows once on the way
# in and cycles only the named ones after that
# (`Tempo::LegacyLoopFrom`, chosen in `Creature::advance_playback`).
# Cycling the whole row list instead is what sent the bird back onto its
# feet in mid-fall: the player saw a parachute for a moment and then the
# ordinary standing bird dropping out of the picture. Still read as spans
# rather than cycles today: the water's and the boulder's jump words
# (`STRUMIEN`, `SPLYW`, `KAMIEN`, `A_GO`) and the lion's own states —
# the same words, the same law waiting for them (ROADMAP).
# A STATE'S ROWS CAN NAME A DIFFERENT SHEET: `s <stem> <frame>,<dur>`.
# Census over the level's own scripts — `cargo run -p ll_cook -q
# --example art_switches -- <reference>/LEO_HDD/ANIMACJE ZARIA.01` —
# finds 12 such rows in its 33 scripts, and every one of them is the lion:
#
# ```text
# LEW.ZAR/LEW.MOV  [A_TO_BOR]  seq=idle
#     7,200 6,200 5,200 4,200 3,200 2,200          ← he sits down, on his
#                                                      own standing art
#     s borring 1,400,VOL_MUSIC 170
#     s borring 2,400,VOL_MUSIC 120                ← and over its LAST five
#     s borring 3,400,VOL_MUSIC 80                    rows the art is
#     s borring 4,400,VOL_MUSIC 40                    `borring`: the radio
#     s borring 5,400                                 he is taking up
#   [A_FALL_DOWN]  seq=fall_dn
#     s idle 1,300,GEN K_GEN1                      ← he leaves the ground in
#                                                      his standing pose
# ```
#
# …and the same six lines again in `LEWPL.MOV`, the swimming copy of that
# script. Nothing else in the level — no animal, no gadget, no water —
# writes one, and that is why the manifest carries this for the lion's
# states (`StateTimeline::art`) and not for an object's.
# The frame such a line names counts the frames of the sheet IT names:
# `borring` is 13, `idle` is 9, `fall_dn` is 8, so an index into one is
# not an index into the other. The cook checks each one against the sheet
# the line names (FORMAT_VERSION 29) — in ZARIA.01 every number happens to
# fit both, so no row moved and nothing here looked wrong; what was missing
# is the word about WHICH art to draw, and without it a renderer asked for
# frame 4 of `borring` at `idle` draws the wrong picture.
# ENGINE READING, one word of scope: the line says what a ROW draws, and
# the rows beside it say nothing, so the state keeps its own `seq=` and
# only that row is other art. The wider reading — "from here on, always" —
# cannot be right: `[A_FALL_DOWN]` writes two plain rows after its switch,
# and under that reading the state's own `seq=fall_dn`, the art the whole
# state exists to draw, would never be used.
# One of them is drawn now, and it is the reason the word was carried.
# THE WALKMAN IS WHAT THOSE ROWS ARE FOR. `[A_DRAP]` — his standing state,
# `seq=idle` — writes `A_TO_BOR(1)=AC_TIME`: when its own clock runs out
# and nothing has asked him for anything, he sits down and takes out a
# radio. That clock IS `[A_DRAP]`'s row list: 31 rows, which the idle art
# cycles whole, so the wait the level states is one pass of them — 14.5 s
# at their own pacing — and nothing else counts toward it, because standing
# is `[A_DRAP]` and walking, climbing, fighting or looking about are other
# states' rows (`main.rs::row_clock_seconds`). `time=350` on the same
# header is not it: at the row clock that would sit him down inside his own
# first standing row.
# ENGINE LAW: these three states run at the clock their ART plays at
# (`Tempo::LegacyHold`, and `LegacyLoopFrom` for the wait's own loop),
# because their rows are nothing but art — `F=0,0 G=0,0` on every one of
# them, no force, no target, no command. One clock is also what makes
# `smpauto` mean what it says: `[A_BORRING sample=2]` names row 2 of this
# level's list — `metal.wav`, the radio — from its SECOND row, so the ask
# lands 400 ms into the wait, on the frame that asks, once per wait
# (`row_start_clock_ticks`) — and what starts there STANDS: the state's
# first row writes `smp_loop 0`, so the song runs round again from its
# first sample under the whole wait (`Sound::stand_index`), one voice
# however many ticks re-ask it. The drawing follows the same row: rows 0…5 of
# `[A_TO_BOR]` come from `idle`, rows 6…10 from `borring`, and
# `StateTimeline::row_art` answers it (`Lion::anim_row`).
# ENGINE READING: the wait ends when the player asks, with any key.
# `[A_BORRING]`'s rows loop (`12,0` back to its fourth) and name no length
# at all; its only key-written line is `|K_ANY`, and the one reading that
# cannot trap a player in an endless pose is "any key stands him up" — into
# `[A_BOR_END]` rather than out of the pose, since the frames he is on have
# him sitting and its three are the ones that put him back up. A tool press,
# a blow or letting go answers first, and so does being hit: his script
# raises `A_DOSTAL` out of every state, and this is one of them.
# THE JUMP SAYS WHERE THE CYCLE ENDS. A state's row gives the rows it
# wants again both of their ends: from the row its jump returns TO, up to
# and including the row that CARRIES the jump. That is the reference
# build's own cursor law (`ported/ll_play.c` PR-323: "`goto N` /
# `GOTO_REL n` rewrite the ROW CURSOR at the row's close… the jump does
# not suppress THAT, only the step of the row that carries the word") —
# the marked row plays, then the cursor is elsewhere, and the rows after
# it are not reached while the jump keeps firing. `[A_BORRING]` is what
# that is worth: its `12,0` — frame 12 for no time, a marker — returns
# to its fifth row, and the five rows after the marker are the reverse
# pass back to the bag, `borring` frames 8,7,6,5,4 with the radio from
# his mouth back into his hands. Cycling to the end of the list plays
# those, so the radio went back into his hands and out of sight once
# every cycle — the user named it twice (2026-11-30: "animation with
# walkmen is badly looped, lion hiding headphones in loop", and after
# the first cut, which only trimmed the last row, "still badly looped,
# lion trying hide walkman during loop"). What the jump asks again is
# the dance in frames 9…12, which he does with the HEADPHONES ON (read
# off `borring.png`: 9…12 have them on his head, and 5…8 are him
# holding the set and putting it on). The reverse pass is the way OUT —
# the rows the state would play if the loop were not taken — and the
# reaching rows stay a way in, played once. The level writes the shape
# the same way everywhere: `[A_FG_PACKA]` returns at its row 15 to row 7
# and only then has 5,4,3,2,1; `[A_KILOF]` returns at row 11 to row 2
# and only then has the thirteen rows of letting go. `loop_rows` now
# takes the jump literally (`Tempo::LegacyLoopBetween(target, marked +
# 1)`); a state whose jump sits on its last row is the same thing as
# `LegacyLoopFrom`, which is what every other state here still gets.
# Not yet read the same way: the animals' states (`creatures.rs`), whose
# jump this engine ends at the end of the list. No animal on THIS level
# writes a `loops` pair at all, so nothing changes until ZARIA.02.
# THE SONG AND THE TUNE. Two of the level's own words say how the radio
# and its music belong to each other: `smp_loop 0` on `[A_BORRING]`'s
# first row — the song LOOPS, from its first sample — and the
# `VOL_MUSIC` numbers, 170→120→80→40 down the sit and 60→110→190 back up
# the stand: the level DUCKS ITS OWN TUNE for its radio. This engine
# reads their direction and says it plain, because the user asked it
# plain (2026-11-30): while the radio plays, `metal.wav` stands and the
# `.MOD` is OFF; the sit's rows already loop (`12,0` back to their
# fourth), so picture and song run the same loop until the player asks;
# putting the radio away takes the song with it, and the tune comes back
# — only if the player has it on, since `M` owns that switch. The shape
# of the `VOL_MUSIC` ramp (the exact numbers, ducking rather than off)
# stays unread; its direction is the law here. Also still unread:
# `[A_FALL_DOWN]`'s one `s idle` row, which is carried and checked but
# no state of this engine draws yet — the fall is drawn from its own
# `seq=fall_dn`.
cargo run -p ll_game -q -- --spawn "260,200" --steps 3400 --script "i20.0,j0.3"
RUST_LOG=debug  # a ledge, then standing for longer than `[A_DRAP]`'s pass:
#   [INFO ll_game::lion] the lion sits down and takes out his radio
#   [DEBUG ll_game::sound] sound: metal.wav plays for 2201 ms at the asked rate, standing
#   [DEBUG ll_game] sound: the radio stands, looping, and the level's tune is off
#   [DEBUG ll_game::lion] the radio is put away because he asked
#   [DEBUG ll_game] sound: the radio is away and the level's tune plays again
# And what the wait DRAWS while it stands, sampled through it (`-p ll_game`
# with `RUST_LOG=ll_game=debug`, the `frame N: lion … frame=F` line, every
# 60 steps = 0.5 s): the `action=Boring` samples are `frame=7` once, on the
# way in, then `10 9 12 11 10 12 9 12` — frames 9…12 only, the dance with
# the headphones on. Before this reading the same recipe sampled
# `7 10 8 5 12 6 10 7 9 12`: the radio back in his hands (8,7,6,5) came
# round again every cycle, which is the "lion trying hide walkman" the user
# saw. `--steps 1350 / 1420 / 1490` of that run, cropped at the lion, show
# it in the picture: three samples of the same pose, headphones on, radio
# out of the loop.
# Where it lands, from the row lists themselves: `[A_DRAP]`'s pass is 14.5
# s of standing before the sit is armed; `[A_TO_BOR]`'s rows are 3 200 ms,
# which is 384 steps of this engine's clock; the wait begins there, and
# `metal.wav` is asked 48 steps later — the 400 ms of `[A_BORRING]`'s first
# row. The `j0.3` written at 20 s is the key that stands him up, and
# `[A_BOR_END]`'s three rows — 800 ms, 96 steps — are between that and his
# feet being free again. Stopping the run partway through it instead
# (`--script "i15.5" --shot borring.png`) draws him bent over the radio: a
# `borring` frame, where `seq=idle` alone would have drawn one of his
# standing poses. That is the whole difference those five lines make.
# And the loop itself, over a long sit (`--spawn "900,600" --frames 3600
# --mute`, then `grep -oE "action=Boring frame=[0-9]+"`): frames 5…12 and
# never 4. Before this it drew 4 once a cycle, every second.
cargo run -p ll_game -q -- --spawn "180,510" --give coconut --give coconut \
    --give coconut --steps 4000 --script "i1.5,t0.3,t0.3,t0.3,i4"
#   → "the thrown pocisk reaches the sep at (290,520): life 5 -> -30, it
#     dies" — and two seconds later, on the path 163 px below the perch,
#     "the sep comes down at (290,683): its own death record took it off
#     its perch". Which of the two endings it is, is where the bird was
#     beaten: the path under the perch ends at x=408 while the bird walks
#     to 440, and past that the level has no floor at all — there the same
#     fall is ended by the bottom edge of the map instead, "the … is out of
#     the level at (440,740): the map's bottom edge took it". That second
#     ending is the one the test walks rather than the one measured from a
#     window (`a_dead_body_falls_out_of_the_level_instead_of_returning_to_
#     its_post`); every number above it, and the 163 px drop, are from the
#     command on this block.
# AN ANIMAL'S BITE IS AT THE STRIKE OF ITS ROWS, not their first row. Most
# of them write the window themselves — `SEP.MOV` arms `-5,400,ATC_ON` and
# lets go at `-10,400,ATC_OFF`, `PAJAKZ.MOV` at `-7,400` and `-12,400` —
# and those rows ARE the answer (`creatures::strike_rows`), the same words
# the lion's own states arm: the bird's bite is out at 0.40…1.00 of the
# 1.20 s its 12 attack rows run at this engine's row clock, at the art its
# own `.ANI` names (`sep_attack`, 12 frames, baked), and the egg it carries
# is let go at the opening row of that same window. Only a state that arms
# nothing is this engine's to shape, and it shapes it as startup/active/
# recovery — 0.4…0.8 of the state (creatures::STRIKE_START/STRIKE_END),
# calibrated on the art the animals actually draw (a worm's attack rows go
# five rearing-up frames and then the lunge). A touch during the wind-up
# or the pull-back is an animal standing with its mouth open.
# And after a hit lands, no second one reaches the body for exactly
# ONE window: the hurt reaction's OWN rows. The lion's immunity is the
# `A_DOSTAL` length his fight kit carries (`hit_from` counts the same
# `len_ticks` its art plays on), and a struck animal gets the same
# law over its own reaction (`Creature::hit_by_lion`, its `A_DOSTAL`
# rows at the 4× feed — 0.30…0.68 s by the animal). The visible part
# IS the invisible one: the body blinks — drawn every other 50 ms
# iteration of the original's engine clock — across that window and
# only that window (`Lion::blinking`, `Creature::blinking`), and
# inside it nobody is home to bite: a struck animal answers nothing,
# bite included (2026-11-30, the user: "after getting hit, lion and
# enemies should have some invincibility frame connected with
# blinking animation", then "i-frames [should have] same length like
# the damage taking animation"). The shipped game DID record a second
# gate — the contact verb's `[obj+0x102]=30` at 50 ms an iteration,
# 1.5 s, PR-89 corrected to 30 — but never a visual for it; the
# readable data arms a number and shows nothing, so this engine binds
# the invisible window to the animation the user's eye can see. The
# original's number stays noted here and in `lion.rs`, unspent.
# TWO STATES WEAR THAT LAW DIFFERENTLY, and a third wears it alone (the
# user, 2026-12-01). Up the rock with the pickaxe and at a boulder with
# the stick, his tool pose is the only thing on screen and no `A_DOSTAL`
# is ever played there, so the blink is NOT shown at all — "in case of
# using kilof on wall blink should dissapeard" — while the immunity is
# stretched over the whole rest of that animation, which is what the
# same message asked for: "for whole animation character should have
# i-frame(be immortal)". And it does not run out while that pose is
# still playing: the pickaxe's climb re-arms a pass at its own
# `AC_RECT,K_GEN1` row, and the window is held across every one of them
# — only a blow that landed arms it, so a tool at nothing has no window
# to hold. The test walks the climb across three pass boundaries
# (`the_pickaxe_climb_goes_on_while_the_rhino_takes_its_bite`). The
# stick answers the same way as the pickaxe
# ("same behaviour like with kilof should be with stick"), although
# `[A_KAMIEN]` does name an `A_DOSTAL` exit at its first row: the
# player's eye over the two tools outranks that record, and the work on
# the boulder goes on. A tool swung at NOTHING (`A_KAMIEN_PR` /
# `A_KILOF_PR`) or held out off the ground bought him nothing at all:
# there the reaction plays, blinks, and its window is its own rows and
# no longer ("using it in air not giving effect of immortality nor
# cancel blinking"). A ladder or a rope is the ordinary case: the blink
# ends when the i-frame timeout comes. And an animal that is already
# dying plays its `A_DEAD` with no blink over it — that art IS the
# answer to the blow that ended it ("death animation should cancel
# blinking in context of creatures") — while its window keeps running,
# since nothing else is asked of a body that is going out of the game.
cargo run -p ll_game -q -- --give pickaxe --spawn "1790,620" --steps 136 \
    --script "e,e,i0.3,x,i6" --shot kilof-hit.png
#   → "the lion puts the pickaxe into the rock at (1790,622)" then, mid-
#     climb, "the nosorog hits the lion for 10 at (1714,684): energy 90".
#     Counting the lion's own body colours in that frame at steps 88, 92,
#     … 136 — six-step apart, half the blink's 50 ms period — answers 608,
#     608, 619, 619, 619, 596, … 655: he is drawn in every one of them,
#     climbing. On the build before this law the same counts read 608,
#     608, 619, 619, 0, 596, 596, 0, 631, 631, 0, 655 — the same climb,
#     his body missing every 12 steps for the length of a reaction he was
#     never allowed to play. Same command at the worm, one machete blow
#     ("the lion's blow lands on the licha …: life 20 -> -15, it dies",
#     `--give machete --spawn "168,677" --script "a0.1,x,i1"`): the
#     frames of both builds at steps 70…142 are identical from 94 on and
#     differ only at 70 and 82, over the worm's own box (x 111..129,
#     y 320..340) — which is its whole body, drawn in one build and
#     blinked out in the other, while its death art was still running.
cargo run -p ll_game -q -- --spawn "200,640" --give machete --frames 700 --script "x,i0.3,x,i0.3,x"
#   → "machete attacks (Up): 1 blows, this one 36 ticks" (he is
#     still falling at the first press), then "machete attacks (Ground):
#     2 blows, this one 108 ticks, strike open at ticks
#     [(45, 99)]" — and the press made inside that blow is answered by
#     the SECOND strike of the same state: "the key answers with blow 2
#     of 2 of the same attack, not a new one". Run it with
#     `RUST_LOG=ll_game=debug` and the `frame N: lion x=…` lines go
#     201.9 → 225.6 with no direction key held: the `FC` rows of the
#     blow carried him ~24 px
cargo run -p ll_game -q -- --give machete --spawn "900,650" --steps 500 \
    --script "x0.1,x0.5,x0.9,x1.0,x1.0"
#   → presses in series, answered in series: "machete attacks (Ground):
#     2 blows", "the key answers with blow 2 of 2 of the same attack",
#     then "the key chains blow 3 — cycling the 2 its own rows write,
#     from the first again" and "…blow 4 — cycling…": the two authored
#     animations run in turn, a third and fourth swing with NO sheathe
#     between, and the hide comes only after the pressing stops. The
#     same command on the build before it stops at "blow 2 of 2" and
#     answers the third press with "the buffered press answers with the
#     next swing": a second attack, sheathe and all, stitched into what
#     the player meant as one chain. And the art of those cycles is the
#     STRIKE: with `RUST_LOG=ll_game=debug` the `action=Fight frame=F`
#     trace reads frame 8 — machete out, mid-swing — inside a cycle,
#     never frames 0-3, the reach into the backpack; the build before
#     this one stands at frame 3 at the very same step, pulling the
#     machete out again.
cargo run -p ll_game -q -- --give machete --spawn "900,688" \
    --steps 400 --script "i0.4,x1.5,i0.5"
#   → the SAME long press, run at the player's word: one line only,
#     "machete attacks (Ground): 2 blows, this one 108 ticks" — its two
#     authored blows and the hide, the key down the whole 1.5 s. The
#     chain needs presses (`x0.1,x0.5,…` above), and this is the same
#     command one build earlier answering "the key chains blow 3", "…
#     blow 4": holding the machete key was holding the packa key.
cargo run -p ll_game -q -- --give packa --spawn "900,688" \
    --steps 400 --script "i0.5,e0.2,i0.3,x1.6,i0.5"
#   → ONE press, then the key HELD 1.6 s: "packa attacks (Ground): 2
#     blows", "the key answers with blow 2 of 2 …", "the key chains
#     blow 3 — cycling…", "the key chains blow 4 — cycling…" — the
#     held key asks at every junction the way a press does, and the
#     chain runs while it is held. The release before the next
#     junction ends it: no fifth line, the hide plays, the lion
#     stands. `x0.2` in the same place is one thrust and the put-
#     away, exactly as before — a short tap never holds that long.
cargo run -p ll_game -q -- --spawn "390,660" --give machete --script "i0.5,x,i0.2,a"
#   → "machete attacks (Ground): 2 blows …" then "the swing gives way:
#     the key answers, not the pose" — the step back ends the pose and
#     the sheathe with it. Put `j` where the `a` is and the same press
#     jumps instead
cargo run -p ll_game -q -- --spawn "390,660" --give packa --script "i0.5,e,i0.3,x,i0.2,x"
#   → "packa attacks (Ground): 2 blows, this one 90 ticks, strike open
#     at ticks [(48, 84)]" — one press, one thrust; the next press, made
#     inside it, is answered by the thrust its own `15,200,GOTO 8` cycles
cargo run -p ll_game -q -- --spawn "200,560" --script "j0.15,x,i0.4"
#   → "machete attacks (Up): 1 blows, this one 36 ticks" → the
#     blow lands, and at its last row he is back in the air state: no
#     crouching recovery pose in mid-air
cargo run -p ll_game -q -- --spawn "200,640" --script "i0.2,x,i2,x,i2"
#   → "machete attacks (Up): 1 blows, this one 36 ticks, strike open at
#     ticks [(12, 36)]" → "the lion's blow lands on the licha at
#     (246,682): life 20 -> -15, it dies" — and the second press, made
#     on the ground, is a NEW attack: "machete attacks (Ground): 2 blows,
#     this one 108 ticks, strike open at ticks [(45, 99)]"
cargo run -p ll_game -q -- --spawn "1750,600" --script "i4"
#   → the rhino walks up, blocks the way and bites: "the nosorog hits the
#     lion for 10 …: energy 90" (its authored `damage=`), and the lion is
#     pushed clear of its body, never through it. With `RUST_LOG=…=debug`
#     the same run says when: "actor 77 starts its attack at the lion 50 px
#     to its right: 0.90 s of rows, its bite out at 0.40..0.80 (its own
#     ATC_ON…ATC_OFF rows, opened on the row its art reaches on)" — the hit
#     lands inside that window, never on the state's first row. That opened
#     edge is the animal's own art: `NOS.MOV`'s nine attack rows arm the
#     blow on row 4 (`ATC_ON`) and let go on row 8, and the horn comes DOWN
#     through those rows — its tip is at ground level, in the lion's legs,
#     only at row 5. Measured at bake time (`ObjectAnim.contact: 4` in
#     row numbers the game plays with), the blow is spent from 0.40 s and
#     not 0.30 s, which is where the picture actually arrives (the user,
#     2026-11-30: "the rhino's damage arrives before its attack art").
#     Check the frames: `--steps 48` shows the horn still swinging down and
#     the lion untouched, `--steps 54` shows it in his legs and the hit —
#     a run on the build before this one had the hit at `--steps 42`.
# AN ATTACK IS AIMED AT THE LION. The notice range this level authors
# (`scope=40,150`) is smaller than the reach that starts a swing: an
# animal's body box is as wide as its own drawn frame (the rhino's is
# 96 px) and the reach adds the 40 px the lion's own blow uses, so the
# rhino bites at 80 px and, until 2026-11-30, noticed at 40 (a rhino's
# sideways notice has a floor now — the entry below this one's pictures)
# — and until then the animal
# played its `A_ATAK` rows facing wherever its patrol happened to be
# going: art turned away from the lion whose energy it was taking.
# ENGINE LAW: the first row of the attack state turns the animal to face
# what it is attacking, and the rows hold that aim (`dir` is 0 while its
# state runs, so nothing turns it again) — the same answer the engine
# already gives the catapult, whose `Lion::launch` turns him toward what
# throws him.
cargo run -p ll_game -q -- --spawn "1900,600" --steps 320 --script "a1.5,i2"
#   → walked at the rhino from behind: "actor 75 starts its attack at the
#     lion 79 px to its right" — the same run before it says only "starts
#     its attack", because until now nothing ever turned the animal: it
#     played its rows facing the way its patrol was going (left here),
#     away from the bite it was landing. Everything else in the two runs
#     matches line for line — the hit, the energy, the lion's own
#     positions — because the aim is what the animal SHOWS; its reach
#     already measured the lion on either side. The picture says so too:
cargo run -p ll_game -q -- --no-bg --spawn "1900,600" --steps 340 \
    --script "a1.5,i2" --shot rhino-aim.png
#   → compared with the same frame from the build before it, the only
#     pixels that differ are the animal's own art: a 58x41 block at
#     rows 285-342, cols 267-307, every one of its colours from the
#     `nosorog_*` sheets. The lion stands behind it and is identical.
# A RHINO IS MEANT TO BE SEEN COMING (the user, 2026-11-30: "rihno aggro
# should be bit increased"). Its record is the only one on this level with a
# notice box that is tall and thin — `scope=40,150`: 150 px up and down, 40
# px along the path. Forty px is INSIDE its own strike (its drawn body is 96
# px wide and the reach adds the 40 px the lion's blow uses, so the horn
# comes out at 80 px), so read literally the animal first notices a lion it
# is already hitting. And the `accel=(180,0)` its `A_RUN` writes — the
# hardest-starting locomotion of any animal here, where the spiders and
# lizards write 100 and the seps 110, every one of them capped at the same
# 40 px/s — was never asked for anything: a lion walking at 180 px/s spends
# those 40 px in a fifth of a second, while the rhino's horn comes out 1.2 s
# into its nine 400 ms attack rows. ENGINE LAW: a NOSOROG's sideways notice
# is floored at its own record's OTHER number, 150 px
# (`creatures::RHINO_NOTICE_PX`) — not an invented range but the one the
# record already claims, and inside the range the level uses sideways (the
# spiders 100, the SEP2 on the terrace 200). A floor, not a replacement: a
# record asking for more keeps more, and the `bounds=1680,1950` it was given
# are untouched, so it still never leaves its own strip.
cargo run -p ll_game -q -- --mute --spawn "1800,660" --steps 900 --script "i6"
#   with `RUST_LOG=ll_game=debug`, the animal standing at (1700,600): the
#   first "actor 77 starts its attack at the lion 80 px to its right" comes
#   inside the first half-second instead of a second later, and because it
#   keeps up with a lion its own body is shoving down the strip, a fourth
#   blow lands — "the nosorog hits the lion for 10 at (2025,682)" — one the
#   build before it never got around to in the same 900 steps. Met from the
#   other side (`--spawn "1500,660" --steps 600 --script "w1.2"`) it takes
#   the lion at x=1680 rather than 1691, the near edge of its strip: the
#   record's `bounds=` leave it 20 px of room toward a lion coming from the
#   left, and that is the wall this does not cross.
# AN ANIMAL'S RECORD CAN CARRY ITS OWN PICTURE. The rhino's entry does not
# end at `energy=60`: one more line follows, `PICT,panc.seq,20,29`, written
# INSIDE that record. My parser read any `.seq` line as a placement, so those
# two numbers became a world position and the picture hung at the map's
# top-left corner (20,29) while the animal it belongs to walked 1700 px away.
# The shape of the list says otherwise, and the reference build reads it the
# same way (PR-95: "a static line that directly follows a placed entry, or
# one of that entry's property lines, is that object's CHILD"). The cooker
# keeps such a line with the entry that carried it (`Placement::attached_to`
# → the manifest's `attached_to`, cooked position = parent + offset;
# FORMAT_VERSION 18).
# THAT LAW HAS A SECOND CASE, and this one is not a picture. Each of the
# level's two bird records ends with a fifth line — `SEP,dummy,sep.mov,
# 300,450 / … / POCISK,jajo.ani,jajo.mov,0,0` — a body of the `POCISK`
# class, in that class's own EGG art, standing at the animal rather than
# anywhere on the map. It is ammunition, not a decoration it leaves behind:
# the same arm of the parser keeps it AT the animal that wrote it (its
# position is the animal's own, `attached_to` names it), and `attached_pictures`
# — which is what draws a defeated animal's leftovers — had to be scoped to
# `PICT`, because a bird that dies does not leave its egg on the ground.
# FORMAT_VERSION 23, and the level's 80 placements became 82. The reference
# build never instantiates these children (PR-544/OI-134, "the 0,0 POCISK
# children"), so what they are FOR is this engine's to say.
# WHAT IT IS FOR is the animal's END, not its back. It is not drawn while the
# animal walks — the rhino patrols `bounds=1680,1950`, and a picture riding
# that walk reads as a prop glued to its hindquarters — and not at the
# coordinates its line names either. It is drawn where the animal is
# DEFEATED, and stays there: the blow that beats it is what puts the picture
# down (`Game::left_behind` keeps the body's place, the level its feet
# stood on and its facing from that instant, and `left_behind_sprite` draws
# it from then on). WHERE is answered by the animal's own art: `A_DEAD`
# (`nosorog_0004`) ends by throwing the body off and leaving the armour on
# the ground, and the picture's art fits pixel-for-pixel into frame 9 — the
# LAST frame that still draws it, past which the rows are streaks and dust.
# That frame anchors bottom-centre at the creature, exactly as `actor_sprite`
# anchors every animal frame, so the picture belongs at the body's FALLING
# place, bottom at its FEET, offset and oriented as those death frames
# offset and orient it for the face the animal died in: −20 unmirrored
# facing left (the authored art's natural face), mirrored +20 facing right —
# which is the record's own `PICT,…,20,29` measured for the face it was
# authored in. ENGINE LAW is only the reading — that the picture belongs to
# the end of the animal's art. Counting the offset always +20 with nothing
# mirrored put it on the BACK of a left-facing rhino and floating off the
# ground; measuring it from the death frames puts it exactly where the last
# one draws it.
cargo run -p ll_game -q -- --give machete --spawn "1645,650" --steps 2600 \
    --script "x0.6,x1.2,x1.8,x2.4,x3.0,x3.6,x4.2,x4.8" --shot rhino-end.png
#   → "the lion's blow lands on the nosorog …: life 60 -> 25" and then
#     "life 25 -> -10, it dies", followed by "the nosorog leaves its
#     picture at (1700,685), facing Left". Template-matching the picture's
#     own sheet art over the frame answers UNMIRRORED (error 4.7/255; the
#     mirrored fit only 34.9) with its bottom row on y 685 — the feet
#     line it died at. From 1760 (`a0.4`, then presses every 0.5 s) it
#     dies facing Right — "leaves its picture at (1916,682), facing
#     Right" (one px off the number this block carried while a mid-walk
#     press was dropped: now the first of those presses answers out of
#     the stride, and the swing's own `FC` rows move him) — and the
#     picture in that frame is the MIRRORED fit with its bottom on that
#     death's feet line too.
#     Before, the offset ignored the face — 40 px off a left-facing
#     rhino's back, nothing mirrored — and the height, read from the
#     animal's DROP point, floated the mat ~25 px above its body.
cargo run -p ll_game -q -- --give machete --spawn "1560,680" --steps 240 \
    --script "i2.0" --no-bg --shot rhino-walk.png
#   → and with the animal still walking, the same pair of frames differs by
#     1246 px in one block at rows 288-318, cols 385-450: the mat it used to
#     drag about, now simply not drawn.
# THE FISH (`RYBA`, two, in the pool): their record writes `damage=20`
# and ONE art state, `A_RUN`. There are no attack rows, so there is no
# strike window and no attack box — and an authored number that is
# never asked of anybody is a number the level wrote for nothing.
# ENGINE LAW, and a small one: an animal with `damage=` and no attack
# state is met by its BODY (`Creature::bites_on_contact`); an animal
# that has attack rows is still only ever asked at the strike of them,
# which is the rule above, unchanged. In the water his own states hold
# the body (`F=0,0 G=0,0`, rows under `lock`), so the bite costs energy
# and does not interrupt the plunge — the same answer the mid-climb hit
# gives, and for the same reason: the original's hit line is the same
# whether the reaction runs. Under water that window IS still shown as a
# blink — down there nothing else would say the bite landed — which is
# the opposite of the answer at the rock and the boulder, where the tool
# pose says the act itself (see the fight block above). They are only
# there to be met once the
# lake's supply is cut (see the falls above), which `--dry-falls` starts.
cargo run -p ll_game -q -- --dry-falls --spawn "1090,620" --energy 60 \
    --steps 700 --script "i2"
#   → "the water is gone: 3 creatures and 2 balloons come out of it", then
#     "the ryba hits the lion for 20 at (1090,680): energy 40" — and no
#     `A_DOSTAL`: the plunge runs its rows and the level's own exit puts
#     him out on the bank at (984,686)
# THEIR LEAP IS DRAWN 25% TALLER than the frames pack it, and only the
# fish rises (see the swimmer law under "Renderer quirks":
# `swimmer_lift_px`, `swimmer_parts`). The measurement is two boxes in a
# `--world-view --dry-falls` still over the lake, where world px and image
# px are the same number: the fish's own green body, and the teal ellipse
# its art paints at the water. Same scenario (`--dry-falls --spawn
# "900,600" --script "i6"`) at the same steps, on this build and the one
# before it: the body rises — step 440 its top reads y 595 → 574, step 400
# 620 → 605, step 520 669 → 666 — while its splash does not move at all:
# 40 teal px at y 680..685 at step 400 and 40 at y 680..686 at step 520,
# the same pixels in both builds. The FIRST version of this lifted the
# whole frame, ring with it, and the ring read y 665..670 at step 400:
# the fish's own water sitting 15 px above the pond, which is exactly
# what the player reported. The green and teal pixel COUNTS match the old
# build at every step — the same frames, the fish higher, no new art.
# BALLOONS (`BAL`, six on ZARIA.01): the reference's shipped pickup path
# (PR-536) — the pickup is skipped outright at full energy, it gives +32
# and never past 100, and its authored `A_DEAD` (`bal_dym`) is the pop.
# `--energy` is the scenario flag that puts him below full. The pop is a
# STATE of the placement, so it is drawn as one: the row its animator
# reached is read out of `A_DEAD`, the state the balloon body says it is
# showing (`shown_state_sprite`, `Balloon::showing`) — reading the same
# rows out of the placement's first state drew frame 0..5 of the balloon
# itself, so the pop looked like the balloon shaking.
# TWO OF THE SIX HANG IN THE LEVEL'S OWN WATER — (1270,460) in the column
# of its middle fall, (990,608) at the near edge of its lake — and they
# wait there with everything else the level put in that water until the
# supply is cut: one predicate and one release for the fish, the spider and
# the balloons (`Supply::lives_in_the_water`, `split_in_the_water`,
# `lake_answers_what_it_held`; the user, 2026-11-30: "baloon below water
# should appears after water dissapears same way like fishes and spider").
# With the falls running there is nothing at (1270,460) to pop, so these
# recipes start with the supply cut (`--dry-falls`, see the falls above).
cargo run -p ll_game -q -- --dry-falls --spawn "1262,420" --energy 60 \
    --steps 700 --script "i0.5,w0.3,j0.6,w0.2,j0.6"
#   → "the water is gone: 3 creatures and 2 balloons come out of it", then
#     "the balloon at (1270,460) pops: energy 92" — and the same run without
#     `--energy` pops nothing at all, as the original does
cargo run -p ll_game -q -- --dry-falls --spawn "1262,420" --energy 60 --steps 95 \
    --script "i0.5,w0.3,j0.6" --shot pop.png
#   → the burst mid-flight above his head, on `bal_dym`'s own rows; the
#     same step, three runs, draws the same scenario (`--steps`)
# WHAT HE MEETS, for every balloon, box, fruit and tool: his box and
# the box of the PICTURE the level placed — `boxes_hit` (the reference
# build's own `rect_class_answer`) with `object_picture_box`. ENGINE
# LAW, and a deviation said out loud: the shipped pickup code asks a
# balloon ONE point, `pos` + (10,10). A point is not a thing a player
# can aim at, and one placement is what that costs: the balloon east of
# the three rolling stones is a 24×49 picture hanging over the east end
# of the ledge at (1402,231)–(1546,232), and the level's own ground
# puts nothing at all under its point — the valley floor is 400 px
# below it. Asking the picture instead is what makes walking off that
# ledge pop it.
cargo run -p ll_game -q -- --spawn "1530,231" --energy 60 --steps 300 --script "w0.3"
#   → "the balloon at (1542,272) pops: energy 92"
#   Measured the other way, so the geometry is on the record: that
#   balloon is NOT reachable by jumping the 82 px gap east off the
#   terrace at (1322,283)–(1460,284). His arc (apex 113 px, 140 px/s
#   of air) carries him up into the terrace at (1427,180)–(1658,190),
#   which catches him one body above the balloon. If that route is
#   wanted, the jump is what has to change, not the meet.
# THE QUESTION-MARK BOXES (`SURPRISE`, two: (680,450) and (1720,250)):
# authored pickups on the original's own pick verb, reached through the
# same `rect_class_answer` test as the fruit, the tools and the
# balloons — his box and the box of the picture (`object_picture_box`),
# which is how the one at (680,450) is met: it hangs 228 px over the
# ground, and he opens it falling past it.
# WHAT A BOX GIVES IS AUTHORED ON THE BOX, AND HALF OF IT IS NOT
# READABLE. The level's own roster text writes property lines under each
# placement — ZARIA.01: `SURPRISE,dummy,zaria01.mov,680,450` and then
# `sample=19`, `effects=CCA`, `count=1` — and the class's property
# reader (`LEO.EXE` `0x3e5e0`) reads exactly those four words into four
# fields of the object: `sample` → `[obj+0xf6]`, `effects` →
# `[obj+0xfe]`, `count` → `[obj+0xf2]`, `div` → `[obj+0xfa]`, with its
# own default for the last one (absent or ≤ 0 becomes 1,
# `0x3e637`…`0x3e64b`). The cooker carries that record verbatim as
# `PlacedObject::power`, and this level's two boxes come out
# `19/CCA/1/1` and `19/CAFG/1/1`
# (`the_two_boxes_carry_their_authored_powerup_records`).
# WHAT THE LETTERS MEAN IS NOT READABLE, SO THE POOL IS STILL THE
# BOOK'S. Each pick takes one letter out of `effects=` — `strlen ×
# rand / 0x7fff`, `0x3e6c3`…`0x3e6fc` — and sends it to the player
# object as `letter - 'A'`, with `div=` beside it (`0x3e711: sub
# bl,0x40`, `0x3e71a: call 0x52b10`). That signal, id `0xb`, has
# exactly ONE sender in the whole EXE — this class — and the player's
# answer to it has not been traced. Across the shipped rosters the
# letters used are A(54) C(51) F(14) G(14) E(9) H(1): six of them, and
# six is exactly what the game's own instruction book lists — health
# restoration, an additional life, invisibility, invincibility ("the
# predator's armor"), flight, inverted controls. Six counts is not a
# reading, so the engine draws from the book's list and carries the
# letters without believing them
# (`the_authored_letters_are_carried_and_not_yet_believed`); naming
# them is the open RE work (ROADMAP). The book's list is the source of
# what a box CAN hand over here, and the draw is the engine's
# (`powerups`).
# THE CHARGES ARE AUTHORED TOO, AND THE SHIPPED NUMBERS ARE SMALL.
# Counted over all 50 `SURPRISE` placements of the shipped rosters:
# `count=1` ×44, `count=2` ×5, `count=3` ×1. The five and the one are
# named by their own art: the five are `run1/2/3.mov` boxes — the RAN
# running level — and they are also the only five in the game that write
# `div=` (`3` ×4, `2` ×1), which is the book's "the same effect is
# shorter on the RAN level"; the three-pick box is `kad3.mov`, one of
# KADMAR.07's four. Nothing author more than three picks: a box is not a
# dispenser.
# A LEVEL HONOURS ONLY WHAT ITS OWN ROSTER SUPPORTS (`power_effects`):
# flight belongs to a propeller the level has to place — `SMIGLO`, and
# the shipped rosters give that class to the KADMAR levels only, which
# is the book's "this effect is only accessible in KADMAR I". ZARIA.01
# places no prop, so its boxes change the lion: his health, on the
# level's own balloon law (the same +32, the same refusal at full
# energy — so at full energy a box is never a dud, it gives the other
# thing); one more of the lives the interface counts; invisibility; the
# predator's armor; or his controls turned round. THE THREE TIMED ONES
# ARE ENGINE NUMBERS (ENGINE LAW): the book's "approximately 7
# seconds", since no readable word carries a duration. INVISIBILITY
# answers for animals only — their blows
# and their bodies take nothing, their thrown bodies too — while the
# water, a fall and a pit still take him, exactly as the book says, and
# while it runs he is DRAWN as the book says too: his outline and nothing
# else (`Powers::lion_mode`, see below). THE ARMOR goes both ways, as the
# user confirmed: the animals never reach him, and his own body ends
# theirs. The book's "defeats enemies just by
# touching them once" is read as carrying the animal's own authored life
# (the rhino's 60, the bird's 40), so one touch does end it; the meet is
# the animal's own reach box against his body, the only touch this
# level's geometry has since solid bodies push each other apart. Its
# `ARMOR_TOUCH` id is one hit per animal — the book's "bosses may still
# require few hits" needs a class that says it is a boss, and no readable
# data does. TURNED CONTROLS reach the player's own hands and nothing
# else: `steer_input` answers the effect ONCE, on the direction he steers
# with and the aim that comes with it, before anything in the world reads
# an intent — so his walk, his facing and where a blow points all go the
# other way — while a jump, a swing and a throw still go where he pressed
# them, the tool key he holds stays held, and the up and down that take
# him along the level's own ladders and ropes are places in the level and
# not directions, so they are untouched. ENGINE LAW in its extent: the
# book names the effect and no readable word says what it covers, and the
# two power-up props the shipped rosters place (a mask, a propeller)
# carry no words either. Ask for one effect by name with `--power health|
# life|invisibility|armor|inverted`, fix the order of the draw with
# `--seed`, and start the level under one with `--under`, because what an
# effect DOES has to be verifiable without finding a box first.
cargo run -p ll_game -q -- --spawn "700,645" --steps 1200 \
    --script "i0.3,j0.55,a0.15,i0.4,j0.55" --power life
#   → "the question-mark box at (680,450) opens: an extra life — energy
#     100, 6 lives". Drop `--power` and add `--seed 8`: the same run
#     draws it at random; with `--energy 50 --seed 7` that box draws
#     health instead — "…opens: health — energy 82, 5 lives".
# THE LIFE COUNTER IS ONE DIGIT WIDE. `hud_cyfryd` is the authored
# `cyfryd` strip asked for a single value — the belt's fruit count is a
# different field drawn two glyphs wide (`hud_cyfry_m`, `{fruit:02}`) — and
# the reward that adds a life had no ceiling on it, so a level placing
# enough charges would have had the interface draw a second glyph (the
# user, 2026-11-30: "verify that counter of lifes is caped at 9, if not
# fix it"). ENGINE LAW: nine is the most it holds (`MAX_LIVES`), and a box
# offering a tenth life refuses it exactly as it refuses a balloon at full
# energy — `draw.give` moves down the level's own roster and the box hands
# over something else instead of wasting itself. ZARIA.01 cannot reach the
# ceiling: its two boxes write `power.count=1,1` (`--easy` doubles them to
# `2,2`), so the most this level can add is four, landing on nine exactly.
cargo run -p ll_game -q -- --easy --power life --spawn "700,645" --steps 2000 \
    --script "j0.6,i0.4,j0.6,i0.4,j0.6,i0.4"
#   (`-p ll_game` with `RUST_LOG=ll_game=info`) → the near box pays twice:
#     "an extra life — energy 100, 6 lives", then "…7 lives" — and then
#     "the question-mark box at (680,450) is out of picks and goes". What
#     cannot be reached here is what the test pins:
#     `the_lives_the_interface_counts_stop_at_nine`.
cargo run -p ll_game -q -- --under armor --spawn "1660,590" \
    --steps 900 --script "w1.5"
#   → "the lion's armor ends the nosorog at (1699,663): it reached him",
#     and the rhino's own picture is left where it fell. `--under
#     invisibility` into the lizard at (120,650) instead: "the licha bites
#     at the lion at (117,681) and takes nothing", where the same run
#     without it loses 15 energy twice; a SEP's thrown egg reaches him at
#     (186,468) and takes nothing too. Held long enough, the effect ends
#     on the clock the world moves on — 840 steps — "the lion is no
#     longer under the predator's armor".
cargo run -p ll_game -q -- --under inverted --spawn "700,645" \
    --steps 140 --script "w1.0"
#   → "the lion is down out of the level": a second of walking right goes
#     left, into the pit west of where he stands. The whole 2×2 of that
#     scenario, counted from the log — falls with `w1.0` then `a1.0`:
#     plain 0 then 2, inverted 2 then 0 — and the picture the inverted
#     `w1.0` ends on is pixel-for-pixel the picture of a plain `a1.0`
#     (0 of the frame's 640×360 pixels differ), while it differs from
#     the plain `w1.0` by 191138. From a box instead, in the run that
#     already opens the one at (680,450): "…opens: inverted controls —
#     energy 100, 5 lives", "the lion is under inverted controls for 840
#     steps (7.0 s)", and the `w1.0` that follows it falls. Held past its
#     clock — `--script "a1.0,i6.2,a2.5"` — the first second of walking
#     left goes right and never reaches the pit, then "the lion is no
#     longer under inverted controls" and the walking left after it falls
#     as it does from the start with no effect at all.
# A BOX SPENDS WHAT IT WAS AUTHORED, AND POPS BEFORE IT PICKS AGAIN.
# `SurpriseBox` carries the level's `count=` as picks, and the pick
# verb's own cycle: `A_IDLE` answers the meet signal `K_GEN1` with
# `A_WAIT`, `A_WAIT` ends at the level's `time=350` and goes back to
# `A_IDLE` — so a box that still has a pick in it is ready again 350 ms
# later, and one meet can never spend two. What the pop DRAWS is
# nothing of its own: that state's single row is the pacing hold
# `0,100`, so the box stands there holding its last picture (ENGINE LAW
# in one word only — the hold's meaning, which this engine already
# honours for every other class's pacing rows). When the last charge is
# spent the box goes, which is what the original's `-1` in the box's own
# energy field does to any object.
# THE BOX TURNS, AND IT TURNS AT THE CROWN'S CLOCK (the user, 2026-11-30:
# "increasing rotation of question mark suprise box, to pace like activated
# checkpoint crown"). `A_IDLE` is 31 rows of 200 — row for row, count for
# count and duration for duration, the same turn the level's crown writes
# for `A_TWIST` (see the crown below: one turn per 1.55 s). The engine ran
# the crown's rows at the state-feed clock (`crown_twist_seconds`,
# `creatures::anim_seconds`) and a prop's rest loop at the milliseconds
# exactly as written, so the box turned once per 6.2 s: the same picture,
# four times slower than the thing whose turning it is. One turn clock for
# both now (`object_animator` → `Tempo::Cycle(anim_seconds)`): 31 rows of
# 50 ms, the same 1.55 s, and both numbers are sums of the rows the level
# wrote, not a speed someone chose. Checked where the box is the only thing
# moving — `--world-view --no-bg`, the level at its own 1:1 scale, one
# frame every 15 steps for a second of the world's clock — the mark passes
# through 8 different rows of its turn in those 8 samples; on the old clock
# the same 8 samples show 5, each row held twice. The turn is a state of
# the placement, so it stops while the box is spent on a pick: the `A_WAIT`
# hold above still draws its one held row, and the turn goes on afterwards.
cargo run -p ll_game -q -- --no-bg --world-view --spawn "680,600" \
    --script "i1" --steps 120 --shot box-turn.png
#   → the "?" of the box at (680,450) drawn mid-turn: one second of the
#     world's clock is row 20 of its 31, a row the milliseconds-as-written
#     clock only reaches three seconds later
# THE CROWN AND THE BOX SHARE NOTHING ELSE: the crown's turn starts at the
# touch and never ends (`Crown::turned`), the box's is its rest state and
# runs from the first frame of the level; what they share is the clock.
cargo run -p ll_game -q -- --easy --spawn "700,645" --steps 6000 \
    --script "i0.3,j0.55,a0.15,i0.4,j0.55,i1.0,a2.0,i0.8,\
i0.3,j0.55,a0.15,i0.4,j0.55" --power armor
#   → the load says what the boxes hold: "the level's question-mark
#     boxes: 2 wearing 2,2 — the difficulty word has doubled what the
#     level authored"; without `--easy` the same line says "2 wearing
#     1,1 — exactly what the level authored". The scenario reaches the
#     box at (680,450) twice: with the word it opens twice and then
#     "…is out of picks and goes", and the SAME script without it opens
#     once (1 open vs 2, counted from the log). And a meet spends one,
#     never two: dropped inside that box's picture with two charges in
#     it — `--easy --spawn "680,440" --steps 400 --script "i1.5"` — it
#     opens once, because the pick holds the box in its `A_WAIT` for
#     those 350 ms.
# NOT YET HERE, and written as open work: flight, which needs the
# `SMIGLO` prop and the KADMAR level that places it; whether turned
# controls should be marked on the screen at all — nothing readable says
# how the original showed them, and this engine changes no picture for
# them; and what the six letters of `effects=` really are, which is the
# only thing standing between this engine's book-authored pool and the
# per-box pool the levels actually wrote (ROADMAP).
# A `sample=` ON A PLACEMENT IS AN INDEX INTO THE LEVEL'S OWN LIST, and
# that list is in the shipped data. `ZARIA1.DES` names it — `sample=
# sample.des` — and the level's own `ETAPY` block carries that file
# (`SAMPLE.DES`, 476 bytes): 27 rows of `name,rate` in the order the
# level wrote them, and ZARIA.01's are the game's own verbs — `miecz`,
# `jump`, `metal`, `katapult`, `wpad`, `sep`, `drab`, `rzut`, `kilof`,
# `kokos`, `przedm`, `nosor`, `au`, `liszka`, `balon`, `pajakat`,
# `pajakde`, `spider`, `korona`, `surprise`, `liszkat`, `sepat`,
# `nosoat`, `nosode`, `lewglaz`, `lewzwody`, `wodospad`. ROW ORDER IS
# THE INDEX, and five placements of this level use it:
#
# ```text
# leaf GRABG → KIJ.GRP / KILOF.GRP   GRABOBJ,kijek.seq,0,0
#                                            sample=10, FKey=3   → przedm.wav
# ANI2.DES                                KORONA,dummy,zkorona.mov,1510,620
#                                            sample=18           → korona.wav
# ANI1.DES                                SURPRISE,…,680,450 / …,1720,250
#                                            sample=19           → surprise.wav
# ```
#
# The rows say the reading is right: 10 is `przedm` = `przedmiot`,
# "object" — the sound of taking a thing off the map, authored by both
# tool groups on their member lines; 18 is `korona` for the `KORONA`; 19
# is `surprise` for the `SURPRISE`. So a box's `sample=` was never a
# global sound id. The reference project wrote this map off as absent
# from the shipped data ("`.des sample=sound.des` (logical-name → WAV
# map) is absent", its PLAN §SFX); it is not absent, and the law holds
# level to level — KADMAR.07 writes its list as `SAMPLE.LST`, SADES.06
# as `SOUND.DES`, and SADES.06 names `strzal1.wav` TWICE, at 32 000 and
# at 8 200. The row is the index, not the file: both rows exist, the
# bytes are one. The names carry one more law: a row is named for THE
# THING THAT MAKES THE SOUND, with `-at` for its attack and `-de` for its
# death — `pajakat`/`pajakde` for the `PAJAK`, `nosoat`/`nosode` for the
# `NOSOROG`, `sepat` for the `SEP` — and a two-word row names the pair:
# `lewglaz` is `lew` + `głaz` (the lion and the boulder), `lewzwody` is
# `lew` + `wody` (the lion in the water). That law is what the level's
# rows LOOK like; the engine uses it to reach a row only for things the
# level's own scripts do not speak for — its `A_*` states do all the
# talking for anything that has a script.
# BUT THE NAMES ARE NOT THE BINDING — the states are, and the level says
# so on their own headers. A script state writes `sample=N` and puts
# `smpauto` on one of its rows: N is a row of the list above, and the row
# carrying the word is where it is asked. This is the same property the
# crown and the boxes use under their placements (`PlacedObject::sound`,
# read in the reference as PR-432 for the row verb and PR-551 for the
# property — they reach one routine), and ZARIA.01 writes it for 47 of
# its script states — the lion's verbs (in both his scripts, walking and
# swimming), every animal's attack, hurt and death, its own waterfall,
# its catapult and its ladder — naming 22 of the level's 27 rows:
#
# ```text
# LEW.ZAR/LEW.MOV   [A_FIGHT]   sample=0   two rows ask it, `9,100,smpauto`
#                               and `15,100,smpauto` — and the first of
#                               them is the row that writes ATC_ON: the
#                               blow, not the wind-up
#                 [A_KILOF]   sample=8   `5,300,smpauto` written twice in
#                                          the state, and its own loop
#                                          word re-runs the rows around
#                                          the first of them (a press of
#                                          the pickaxe is more than one
#                                          swing, which is what this
#                                          engine already plays)
#                 [A_KAMIEN]  sample=24  · [A_RZUT] 7 · [A_JUMP] 1
#                 [A_DOSTAL]  sample=12 from its first row
#                 [A_BORRING] sample=2   `7,400,smpauto`  ← `metal.wav`
# LEW.ZAR/LEWPL.MOV the same script again (the swimming lion)
# LICHA3.MOV      [A_ATAK]    sample=20  · [A_DOSTAL] 13 · [A_DEAD] 13
# NOS.MOV         [A_ATAK]    sample=22  · [A_DOSTAL] 11 · [A_DEAD] 23
# SEP.MOV/SEP2.MOV[A_ATAK]    sample=21  · [A_DOSTAL] 5   · no A_DEAD
# PAJAKZ.MOV      [A_ATAK]    sample=15  · [A_DEAD] 16
# SPLYW.MOV       [A_RUN]     sample=26  ← the water names its own fall
# KAT.MOV         [A_RUN]     sample=3   · DRAB.MOV [A_DROP] sample=6
# ```
#
# Three things this settles, and one it does not. It is why the louse is
# answered by `liszka.wav` — a LIZARD's row, for a class named `LICHA`,
# a louse: nothing about the name could have said so, and the same row is
# written for being hit AND for dying. It is why `SEP` has no death sound
# at all (no `A_DEAD` row exists in its script, so the level's vulture
# dies silent, and that is the level's silence). And it is why
# `metal.wav` — the row no name law could explain, `metal` for a lion —
# is not a sound effect at all: it is the rest of his Walkman, which is the
# next item here. What it does NOT
# settle is `kokos.wav`: no state and no placement of this level points
# at it. The engine used it where a thrown fruit's flight stopped — the
# ground, or a body — and the ear refused that reading (2026-11-30): an
# impact answering with the thrown thing's own name is the wrong sound,
# and the pickups the level DOES author answer with `przedm.wav`, the
# row for objects, never with what they are. The fruit's row is unplayed
# now: the impact is as silent as the level left it, and whatever was
# hit says so with its own state's word, if its state says anything.
# A STATE ALSO HOLDS A NUMBER FOR ITSELF: `time=N`, which one of its
# `TARGET(ROW)=AC_TIME` lines acts on. ZARIA.01 writes `time=350` on
# `[A_WAIT]` of both question-mark boxes — where 350 ms of open box is
# what the box does on screen, and the engine read that number out of
# `transitions` until this was parsed as the property it is — `time=220`
# on `[A_DEAD]`, and `time=350` on `[A_DRAP]` with `A_TO_BOR(1)=AC_TIME`,
# which is the lion's rest handing to his Walkman. The unit is not
# readable from the data: it is not frames, not one of the row clock's
# milliseconds, and 350 ms would sit the lion down inside his own first
# standing row. The number is carried (`ObjectAnim::time`,
# `StateTimeline::time`) and NOT used for the lion: the wait that state
# states is one pass of its OWN row list — 31 rows, 14.5 s at their own
# pacing — which the game reads from the rows at load
# (`main.rs::row_clock_seconds`). The Walkman itself is drawn below.
# THE SECOND NUMBER IS THE RATE TO PLAY AT, and it is not the rate the
# file was recorded at. ZARIA.01 asks 16 400 Hz for 26 of its sounds and
# 13 400 Hz for one — `lewzwody.wav`, the lion in the water — while the
# files behind them are recorded at 11 025/16 000/16 726/22 050 Hz. And
# of the whole bank, exactly ONE file is recorded at 16 400: a bank made
# FOR this list. So playback resamples, and a sound played at its own
# recorded rate is not the sound the level authored.
# THE BANK IS THE CD's `SOUND` CONTAINER: 291 records — 269 `.WAV` and
# 22 `.MOD` — and every WAV payload is a plain RIFF/WAVE stored verbatim.
# All 269 are PCM MONO; 262 are 8-bit UNSIGNED (`0x80` is silence —
# measured over every file, since a signed reading clicks on every one)
# and 7 are 16-bit. Two of them, `OGIEN1.WAV` and `K2KROK1.WAV`, declare
# a trailing `LIST` of 2.68 GB and 2.32 GB in a 15 kB file, so a chunk
# claiming more than the payload holds is CLAMPED and skipped rather than
# an error: `fmt ` and `data` come first in every shipped file, and
# losing a playable sound over a corrupt trailer is the wrong trade. Both
# files are named in the tests so the clamping stays a decision.
# WHAT THE COOK DOES NOW: it reads the level's own list, copies each file
# VERBATIM into the bundle (`assets_cooked/zaria-01/sounds/`, 27 files,
# 384 kB), and keeps every row in `manifest.sounds[]` — index, name,
# path, the asked `play_rate`, and the `fmt ` read off the file itself
# (FORMAT_VERSION 25). The music the descriptor names (`muzyka=zaria.mod`)
# is carried as BYTES, verbatim into `music/`, like every sound is
# (FORMAT_VERSION 30): a `.MOD` is a program, not a baked asset, and a
# chiptune stand-in would be this engine's music, not the level's.
# `ll_format::modmusic` reads and renders it — see the module notes
# below. PLAYING the event sounds is the other half: the events this
# level already names in its own log lines — the sword, the jump, the
# boulder's `metal`, the pickaxe, the crown, the box, the falls — are
# what answers with these files, at the rate the level asked for.
# WHAT THE ENGINE DOES WITH THEM NOW: it plays them, at the rate the row
# asks for, through the machine's own output device (`cpal`, opened once
# at load, in `crates/ll_game/src/sound.rs`). The asked rate is applied
# ONCE, at load, because it is a PITCH and a LENGTH at once — not a
# playback hint:
#
# output[k] = input(k · play_rate / device_rate)        ENGINE LAW
#
# so a loaded sample holds `frames · device_rate / play_rate` samples and
# lasts `frames / play_rate` SECONDS, and playback after that is a
# straight read, one frame per device frame. Linear interpolation only:
# every rate this level asks (16 400, and 13 400 for `lewzwody`) is
# BELOW a modern device's, so the conversion only ever interpolates and
# never folds anything back, and there is nothing to filter away. A row
# whose rate does not read like a sound card at all (0 Hz, 4 MHz) is
# played at the rate its own file was recorded at, and the level says so
# — the alternative is a sample stretched to nothing or to everything.
# NO VOLUME is authored anywhere in the shipped data, neither in a level
# nor in the bank, so one master gain is ENGINE LAW: 0.55, which is
# head-room, because the bank's peaks sit at full scale and two of them
# landing in the same frame must not clip. The mix sums in f32 and
# converts to the device's own format once per frame, so a mono sample
# reaches both channels at one gain, never two.
# A SAMPLE ENDS IN THE MIDDLE OF A CALLBACK, not at its edge: the device
# asks for a block of frames at a time and sounds stop whenever they stop,
# so a voice contributes until its last frame and silence after it, and is
# dropped at the start of the NEXT callback (one callback of latency, and
# the only cost of that shape is that a finished voice is seen late — a
# thing no part of the world can observe). The first version of the mixer
# indexed instead of asking, and a long run proved it: the audio thread
# died with "index out of bounds: the len is 17382 but the index is
# 17382", and the ALSA stream closed after it.
# The device is OPTIONAL, and so is hearing it: with no output device, or
# with `--mute`, this is a quiet level and the simulation cannot tell the
# difference — sound is an output of the world here, never an input to
# it, and every scenario in this file stays reproducible with or without
# a sound card.
# What answers with them so far is EXACTLY what this level authored — its
# five placements, and the lion's own body and hands. Nothing is invented
# between the event and the file: the events are matched to rows BY THE
# ROW'S OWN NAME, which is the level's naming law doing the work — a row
# is named for the thing that makes it, the lion's rows are named for him,
# a two-word row names the PAIR (`lewglaz` = `lew` + `głaz`: the lion at
# the boulder), and a tool's row is the very class name the level puts on
# that tool (`kilof` for the `KILOF` it places). Its two tools play
# `przedm` when they are picked up, its question-mark boxes play
# `surprise` as they open (whether or not they had anything to hand over —
# the word is on the opening), and its crown plays `korona` as it turns;
# of the lion himself, the jump off the ground plays `jump`, the water
# taking him plays `wpad` — the same word the authored `A_WPAD` this state
# is made of — the way back out plays `lewzwody` (`lew` + `wody`), and the
# blow that reaches him plays `au`, the only cry in the list; and of his
# hands, every pull of the pickaxe at the rock plays `kilof` at the blow
# of its own `m`-word row, the work on
# a boulder
# plays `lewglaz`, the fruit leaving his hand plays `rzut` and that
# flight's end plays nothing the level authored, a blade's strike plays
# `miecz`, and a
# balloon plays `balon` as it pops; and the level's WATER
# stands: while any of its three authored columns runs, the row named
# `wodospad` — "waterfall", the same word as the class `ZWODOSPD` the
# level places — runs with them. The engine asks for those rows by their
# authored name; a level whose list does not carry that word is silent
# for that event, so a different level's list changes what is heard and
# nothing else.
# THE ANIMALS ARE NOT ASKED BY NAME — THEY ASK. Every animal here has a
# script, and its states say what they sound like (`sample=` + `smpauto`,
# above), so the name law is not needed for them and the row number goes
# straight to `Sound::play_index`: the louse's bite is `liszkat`, its pain
# AND its death are the one row `liszka`; the rhino's attack is `nosoat`,
# its pain `nosor` and its death `nosode` — three DIFFERENT rows, and the
# middle one is not `noso` + anything, which is why no name law could ever
# have found it; its vultures answer with `sepat`, hurt with `sep`, and
# die without a sound because `SEP.MOV` writes no `A_DEAD` row. That is
# the level's silence, not an oversight here, and a test keeps it:
# `an_animal_the_level_says_nothing_about_makes_nothing`. What an animal
# asks, when it asks it, is `Creature::just_asked`; one state asks once,
# so one attack, one pain and one death are one row each, and the animal's
# states own the clock — `ask_at` turns the state's `smpauto` row into
# seconds by the same sum of row durations `strike_rows` uses for its
# reach, so the sound and the art are on the same frame.
# WHERE AN ATTACK IS HEARD: AT THE BLOW. An animal's sound is its
# state's own row, and the level does not agree with itself about where
# that row sits: `[A_ATAK]` of `SEP.MOV` and `LICHA3.MOV` write
# `smpauto` on the very row that arms `ATC_ON` (rows 4 and 3), so their
# cry is on the bite, while `PAJAKZ.MOV` and `NOS.MOV` write it on their
# FIRST row and arm the bite at rows 6 and 3 — taken as written the
# spider hisses through its whole wind-up and the rhino grunts 0.3 s
# before anything can reach the lion. This engine moved such early asks
# to the blow once (`27b16b9`), reverted to the record (`e34959a`), and
# lost the argument to the game itself: asked again with the level
# running, the ear called the wind-up hiss a desync (2026-11-30), and
# playability outranks the record here. An animal's ATTACK is now asked
# at the LATER of the row written and the row that opens its reach
# (`ask_at_strike`), so the hiss rides the bite. HURT and death stay
# exactly as written — they are reactions, and `NOS.MOV`'s `[A_DOSTAL]`
# bellows on its first row because its first row IS the tick the blow
# lands. The BITE also stays where `ATC_ON`…`ATC_OFF` arm it
# (`strike_rows`) — which is precisely the point: now the word and the
# blow share one tick, which is what
# `an_ask_written_before_its_bite_is_caught_up_to_the_bite` pins. The
# lion has no state-driven ask yet, so his blade is taken at the same
# point by the older route:
# `Lion::fight_hit_open` is the first tick of the `ATC_ON`…`ATC_OFF`
# window his own records arm.
# The sounds are short (`pajakat` is 0.24 s) and one state asks once, not
# one row per tick of the window. The same ask-when-the-row-comes law answers
# a state that LOOPS: `A_KILOF`'s rows end in `GOTO_REL 3` and
# every pass of them is one pull at the rock — the level's own log says
# "-40 px a pull over 1.00 s, the blow at 0.80 s into each pull" — so
# `kilof.wav`, 0.1 s of one chip, is asked at the BLOW of every pass
# (`Lion::just_chopped`): the row its `m` word commands the lift is the row
# the art draws fully extended into the rock, and its animation cycles the
# retained rows at uniform steps, so that row IS the visible blow — 96 ticks
# into its 120. Asked at the pass's first tick, the chip rang a whole 0.8 s
# before the picture hit the wall, and the ear called it a desync
# (2026-11-30). Played at the key
# press alone, a seven-pull climb sounded like one tap; played per pass it
# is what the state says it is: seven pulls. What is NOT repeated is the
# press: the press is one sound, and it is the row, not the key, that
# repeats.
# A STANDING SOUND IS NOT AN EVENT, AND IT IS HEARD WHERE IT IS.
# `Sound::stand(name, level)` / `stand_off(name)` take the row's NAME and
# are idempotent, so the caller asks from the STATE of the world every tick
# — `a fall is flowing, and its water is this far off` — instead of hunting
# for the tick that state began, and the sound cannot drift out of step with
# the water. The distance is the level's geometry: `Waterfall::water_distance`
# measures to the `STRUMIEN` column it drew, crest to pool. What a distance
# is WORTH is the engine's, and that number is the most invented one here:
# full within 150 px, silence past 450, a straight line between them
# (`sound::carry`). ENGINE LAW, because nothing in the shipped data states a
# volume or a reach — no level, no object, no sample row. The two numbers are
# read off this level's own geometry: its columns are 50 px of water placed
# at x = 1 076, 1 174, 1 274 — 200 px apart — so "full" is a column plus a
# stride and "gone" is well inside the gap to the next one. The lion's
# authored start (50,640) is a thousand px along x from the nearest of them
# and the falls are NOT heard from where the level begins, while walking down
# to the pool is a rise. Asking once per physics tick (8.3 ms) is a fade for
# anything that walks and a cut for anything that teleports — and a cut is
# what a teleport is.
# One voice, not three: the level wrote ONE row for its three columns, and
# three copies of one sample in a frame is three times the same noise, so
# the sound is aimed at the nearest column that still flows. A standing
# voice starts again at its first frame when it reaches its end: the level
# authored a LENGTH and not loop points, so the join is the raw one (ENGINE
# LAW) and the sound of running water is heard as running. It is never
# dropped to make room in the voice pool — it says what is running, and
# dropping it would be a lie about the world. The pool itself is silent,
# because this level's list has no row for a lake: `lewzwody` is the lion in
# the water, `wodospad` is the falling of it, and nothing else.
# THE PLACE THE NAME LAW STILL NEEDS, AND THE PLACE IT WAS WRONG.
# 1. `miecz` means sword, and ZARIA.01 has exactly one blade row while the
# blades it puts in his hand are the machete and the packa — so that row
# answers a blade's blow (ENGINE READING). It is played at the FIRST TICK
# of `Lion::fight_hit_open`, the `ATC_ON`…`ATC_OFF` window the original's
# one law of damage opens, so the sound sits on the row the blow actually
# lands rather than on the key press: a swing interrupted before its
# window opens is silent, because nothing was swung. 2. THE ANIMAL HALF OF
# THAT LAW WAS THIS ENGINE GUESSING. It read the class name off the
# placement and added the act — `PAJAK` + `at` → `pajakat`, and the
# rhino's row found through the level's own abbreviation `noso` — and it
# worked for exactly the rows that happen to be shaped that way, while
# `nosor` (the rhino's pain), `liszka` (the louse's pain AND its death)
# and `sep` (the vulture's) stayed unplayed because no class is named
# `nosor`. The level writes those three on its states instead, and the
# guess is gone with the code that made it: no class name is matched to a
# row anywhere in the runtime now. `spider` still plays on no event,
# because nothing in this level names it (states included) — and `metal`
# is no longer unbound by any reading: it is `[A_BORRING] sample=2`, the
# lion's Walkman, which is the next thing here to be played.
# WHY `lewzwody` MATTERS MORE THAN ITS NAME: of the 27 rows, 26 ask 16 400
# Hz and exactly ONE asks lower — 13 400 — and that one is the lion in the
# water. The level pitched his underwater voice DOWN, and it wrote it as a
# number in its own list rather than as an effect: this is what the
# asked-rate law above is for, and the log line below is what it sounds
# like.
cargo run -p ll_game -q -- --spawn "260,200" --steps 500 --script "a3"
RUST_LOG=info,ll_game::sound=debug  # and the level says, in its own words:
#   [INFO ll_game::sound] sound: Default Audio Device at 44100 Hz — 27 samples
#                          ready, played at the rates the level asked for
#   [INFO ll_game] collected stick at (224,237) — holding 1
#   [DEBUG ll_game::sound] sound: przedm.wav plays for 1300 ms at the asked rate
# 1300 ms is the law, measured: that file is 21 328 frames at its OWN 11 025
# Hz — 1.93 s — and 21 328 / 16 400 is 1.30 s, which is what the level asked
# for and what plays. (`korona.wav`: 15 298 frames at 16 000 → 956 ms of file,
# 933 ms played. `lewzwody.wav` is the one row asked DOWN: 16 298 at 16 000 →
# 1.02 s, played at 13 400 → 1 216 ms.) The same run with `--mute` logs
# "sound: --mute — the level runs silent" and ends on the SAME picture
# (both halves of `--spawn "260,200" --steps 500 --script "a3"` write
# a693cea36a737f3077ee1029240ccecde2a7b3f521cb14392d7080afbd956b7d); with
# sound on, `--spawn "1500,190" --steps 600 --script "w4.9"` still ends at
# 4540867407946da84208f441ad3e1083ef5ab0c86c0123aebe3b6aca09be2edb — the
# audio thread never reaches the simulation.
cargo run -p ll_game -q -- --spawn "1150,660" --steps 400 --script "a1"
RUST_LOG=info,ll_game::sound=debug  # the lion's own verbs, same one line each:
#   [INFO ll_game::lion] the lion goes into the water at (1143,674) facing Left
#   [DEBUG ll_game::sound] sound: wpad.wav plays for 1513 ms at the asked rate
#   [DEBUG ll_game::sound] sound: lewzwody.wav plays for 1216 ms at the asked rate
#   [INFO ll_game] the nosorog hits the lion for 10 at (1699,671): energy 90
#   [DEBUG ll_game::sound] sound: au.wav plays for 394 ms at the asked rate
#   [DEBUG ll_game::sound] sound: jump.wav plays for 642 ms at the asked rate
# Nothing about the run changes: `--spawn "1150,660" --steps 400 --script
# "a1"` with `--mute` and without it both write
# 0c463c00ee3378073a65f8abeb29c3530a8193b8a338400c43423dbe7b9baefc. (That
# value moved once, on 2026-11-30, and the reason is the law above: the
# walk used to end with "the balloon at (990,608) pops: energy 100", which
# healed the dive's 10 straight back off the meter — and the balloon hung
# in running water to do it. Now it waits under the water with the rest of
# what the level put there, the dive is not healed, and the face shows 90.)
cargo run -p ll_game -q -- --give stick --spawn "1455,225" --steps 500 \
    --script "e,e,a0.2,i0.3,x,i3"
RUST_LOG=info,ll_game::sound=debug  # his hands: the work on a boulder,
#   [INFO ll_game] the lion works on the boulder at (1420,231)
#   [DEBUG ll_game::sound] sound: lewglaz.wav plays for 466 ms at the asked rate
#   [INFO ll_game] boulder at (1420,231) pried loose
# and the pickaxe at the rock — the level's own clock for it is in that
# first line, and the row is heard once per pull of it, seven times up:
cargo run -p ll_game -q -- --give pickaxe --spawn "1790,620" --steps 700 \
    --script "e,e,i0.3,x,i6"
#   [INFO ll_game] the level's place for the pickaxe: box (1760,590;1832,620)
#                  up to y=380, -40 px a pull over 1.00 s
#   [INFO ll_game] the lion puts the pickaxe into the rock at (1790,622)
#   [DEBUG ll_game::sound] sound: kilof.wav plays for 107 ms at the asked rate
#   …×7, one a second, until "the lion cuts his way up the rock to
#     (1844,380) and jumps out"
# and the throw, at the row its own art has no fruit in — and the fruit's
# own row where its flight is stopped by a body:
cargo run -p ll_game -q -- --give coconut --spawn "1550,660" --steps 400 \
    --script "i0.5,t0.2,i1"
#   [DEBUG ll_game::sound] sound: rzut.wav plays for 657 ms at the asked rate
#   [INFO ll_game] the fruit leaves his hand at (1582,654): tick 64 of the throw
#   [INFO ll_game] the thrown pocisk reaches the nosorog at (1689,685): life 60 -> 25
#   [DEBUG ll_game::sound] sound: kokos.wav plays for 527 ms at the asked rate
# and the level's machines, which ASK like its animals do — the plant's
# `[A_RUN]` names `katapult` at its SEVENTH row of ten, so the whip is
# heard before the impulse, and a cycle that re-arms asks again because it
# is another throw:
cargo run -p ll_game -q -- --spawn "320,560" --steps 700 --script "i4"
#   [INFO ll_game] gadget katapult triggered
#   [DEBUG ll_game::sound] sound: katapult.wav plays for 685 ms at the asked rate
#   [INFO ll_game] catapult fling at (320,607)
# That row was played by NAME before (`katapult` for the class
# `KATAPULT`), at the impulse; `sample=3` on `[A_RUN]` is the level's own
# word for the same sound, at its own second, and it also says where —
# which is why the fling no longer plays it.
# And the LADDER. This is the sound no reading of the names could ever
# have produced: row 6 of the list is `drab`, which is not a class, not an
# act, and not two words at all — and `DRAB.MOV`'s `[A_DROP]` asks it at
# its SECOND row, 0.1 s into the ladder unrolling. Until this the ladder
# moved silently:
cargo run -p ll_game -q -- --spawn "320,560" --steps 900 --script "i0.3,a1.0,a1.0"
#   [INFO ll_game] gadget katapult triggered
#   [DEBUG ll_game::sound] sound: katapult.wav plays for 685 ms at the asked rate
#   [INFO ll_game] catapult fling at (320,607)
#   [INFO ll_game] gadget drabinka triggered
#   [DEBUG ll_game::sound] sound: drab.wav plays for 806 ms at the asked rate
# (`drab` is recorded at 11 025 Hz and its row asks 16 400, so it plays
# UP: 13 232 frames, 1.20 s of file, become 806 ms — what the line says.)
cargo run -p ll_game -q -- --spawn "1262,420" --energy 60 --steps 400 \
    --script "i0.5,w0.3,j0.6,w0.2,j0.6"
#   [DEBUG ll_game::sound] sound: balon.wav plays for 369 ms at the asked rate
#   [INFO ll_game] the balloon at (1270,460) pops: energy 92
# and a blade, at the row the state armed as the strike — the first tick
# of the window its own record writes between `ATC_ON` and `ATC_OFF`:
cargo run -p ll_game -q -- --give machete --spawn "1000,600" --steps 600 --script "x,i2"
#   [INFO ll_game] machete attacks (Up): 1 blows, this one 36 ticks,
#                  strike open at ticks [(12, 36)]
#   [DEBUG ll_game::sound] sound: miecz.wav plays for 90 ms at the asked rate
# and the animals, asked by their own states at the rows those states
# write, wherever the level put them: the rhino's `A_ATAK` asks `nosoat`
# on its FIRST row — three rows before its bite, because `NOS.MOV` says so
# — being hit is `nosor` at once, and dying is `nosode` four rows into its
# `A_DEAD`:
cargo run -p ll_game -q -- --give coconut --give coconut --give coconut \
    --spawn "1660,590" --steps 1400 --script "i0.5,t0.2,i2.5,t0.2,i2.5,t0.2,i2"
#   [DEBUG ll_game::sound] sound: nosoat.wav plays for 643 ms at the asked rate
#   [INFO ll_game] the nosorog hits the lion for 10 at (1699,671): energy 90
#   [INFO ll_game] the thrown pocisk reaches the nosorog at (1761,684): life 60 -> 25
#   [DEBUG ll_game::sound] sound: kokos.wav plays for 527 ms at the asked rate
#   [DEBUG ll_game::sound] sound: nosor.wav plays for 757 ms at the asked rate
#   [INFO ll_game] the thrown pocisk reaches the nosorog at (1829,683): life 25 -> -10, it dies
#   [DEBUG ll_game::sound] sound: kokos.wav plays for 527 ms at the asked rate
#   [DEBUG ll_game::sound] sound: nosode.wav plays for 1 104 ms at the asked rate
# `nosor` and `nosode` are two different rows for two different states —
# and being hit made no sound at all before this, because the level wrote
# it where no name law looks. The louse is the other half of the same
# record: its bite is `liszkat` at its `ATC_ON` row and its pain and its
# death are the one row `liszka`, a LIZARD's word for a class named
# `LICHA`, a louse.
cargo run -p ll_game -q -- --spawn "200,640" --script "i0.2,x,i2,x,i2"
#   [INFO ll_game] the lion's blow lands on the licha at (246,682): life 20 -> -15, it dies
#   [DEBUG ll_game::sound] sound: liszka.wav plays for 375 ms at the asked rate
#   [DEBUG ll_game::sound] sound: liszkat.wav plays for 231 ms at the asked rate
# and its vultures, which have a pain (`sep`, one row into `A_DOSTAL`)
# and no death: `SEP.MOV` names no `A_DEAD` sample, so the throw that ends
# one is heard as the fruit and then silence — the level's silence.
cargo run -p ll_game -q -- --spawn "180,510" --give coconut --give coconut \
    --give coconut --steps 4000 --script "i1.5,t0.3,t0.3,t0.3,i4"
#   [DEBUG ll_game::sound] sound: sepat.wav plays for 677 ms at the asked rate
#   [INFO ll_game] the thrown pocisk reaches the sep at (290,520): life 40 -> 5
#   [DEBUG ll_game::sound] sound: kokos.wav plays for 527 ms at the asked rate
#   [DEBUG ll_game::sound] sound: sep.wav plays for 1 125 ms at the asked rate
#   [INFO ll_game] the thrown pocisk reaches the sep at (290,520): life 5 -> -30, it dies
#   [DEBUG ll_game::sound] sound: kokos.wav plays for 527 ms at the asked rate
#   …and no row after it: the vulture dies quiet, and a rhino roars.
# and the level's water: standing while its columns run, silent where the
# level starts with them cut, and silent a thousand px away — one line
# each, because asking 120 times a second for a row that already stands
# changes nothing:
cargo run -p ll_game -q -- --spawn "1500,190" --steps 600 --script "w4.9"
#   [DEBUG ll_game::sound] sound: wodospad.wav plays for 2685 ms at the asked
#                            rate, standing
cargo run -p ll_game -q -- --dry-falls --spawn "1090,620" --steps 700 --script "i2"
#   …and no `wodospad` line at all: the sound follows the state of the
#     water, not the existence of the level. Closing one of the three
#     columns (pry the boulder at (1420,231) and let it settle —
#     "waterfall at (1090,610) closed") leaves the sound running, because
#     two of them still flow: it stops with the last one.
cargo run -p ll_game -q -- --steps 700 --script "w6"
#   …and no `wodospad` line either: that walk starts at the level's own
#     (50,640), a thousand px along x from the nearest column. Near the
#     water it is there — `--spawn "780,600" --steps 600 --script "w2"`
#     logs the standing line — and what is heard between the two is a
#     slope (`sound::carry`: full at 150 px, gone past 450).
# Every one of those scenarios ends on the same picture it ended on before
# any of this existed, sound on or with `--mute`: `w4.9` from (1500,190)
# at 45408674…, `a1` from (1150,660) at 0c463c00…, `a3` from (260,200) at
# a693cea3…. Two of the three have never moved, and each time one of them
# did it was because the frame it ends on was not the honest one. `a1`
# moved twice, both on 2026-11-30: first the frame itself, which is now
# the 16:9 picture, whose shape is the game's and never the window's (see
# "The picture's shape") — a window the WM hands back at 1280×721, which is
# what this desktop does, now shows exactly the 640×360 world px a
# 1280×720 one shows, where before the odd pixel made the view 360.5 rows
# deep, so the pin was less steady than it is — then the balloon: that walk
# used to end with "the balloon at (990,608) pops: energy 100", the +32 of
# a balloon hanging in the level's own RUNNING water healing the dive's 10
# straight off the meter. It waits under that water now, with the fish and
# the spider, the meter stays at 90, and the face in the corner says so.
# (The water's cost going 5 → 10 the same day moved no picture here for the
# same reason: the pop topped him to full either way.) `w4.9` moved once,
# the same day, and the reason is the question-mark box at (1720,250): that
# walk's last frame has that box in it, and the row of its turn it stands
# on at step 600 is another row once the box turns at the crown's clock
# (see the boxes, above). A picture-diff of the two frames is 239 px inside
# one 20×22 area at cols 544..564, rows 238..260 — the mark of the "?" and
# nothing else; the level, the lion and the interface are pixel for pixel
# what they were.
# THE TUNE. The level names it, the bundle carries it, the engine plays
# it. `ZARIA1.DES`: `muzyka=zaria.mod`, and the SOUND record behind that
# name is 177 836 bytes — exactly 1084 of header, 25 pattern slots of
# 4×256, and the 151 152 bytes of samples it declares — so the record IS
# a whole module, and the cook copies it VERBATIM to `music/zaria.mod`
# (FORMAT_VERSION 30). `crates/ll_format/src/modmusic.rs` reads and
# renders it, and it reads it the way the shipped files are built:
# the repacks' header is SHUFFLED — the title, then the 31 sample
# records from byte 20, then the song length at 950 and the pattern
# table at 952, the `M.K.` tag at 1080; ZARIA.MOD is 4 channels,
# 43 positions, 25 pattern slots, 18 non-empty samples. An instrument
# whose declared volume is 0 plays FULL, sample loops clamp to the
# declared length, and both of those are load-bearing for this file.
# The player is the tracker's own law: the period tables,
# `inc = 5270959/period` at 16.16, a 64-position sine vibrato, effect
# memory, B/D at row end, ED note delays, the E subset, tempo as
# 110 250/tempo per tick with the frame fraction carried; `EE` is the
# infinite row loop — a row re-arms itself at every tick 0 until an
# `EE0` or the row itself changes (ZARIA uses none of it, but the
# engine must not misread a module that does).
# THE MIX IS THE AMIGA'S: four voices PAN L,R,R,L with a quarter
# cross-feed, master at half for head-room. That is authored, so it is
# carried: the game's mixer gained a stereo voice for it, and a
# one-channel device gets the MEAN of the two sides — nothing in the
# data names a speaker count, and quietly dropping half of an authored
# pan would be the louder invention (ENGINE LAW).
# RENDER IS ONE PASS, and the pass says where it loops: it stops at the
# first row it has ENTERED before, so what comes back is the loop the
# table actually plays, and `loop_frame` marks where that loop begins —
# a song that returns mid-table with `B` plays its intro exactly once,
# because the original player loops the TABLE, not the file. A song that
# holds a row forever with `EE` has no end to reach, so a render is
# capped at ten minutes and what it returns is still what the original
# would have played (ENGINE LAW: a bound so that `render` is a function
# that returns).
# THE WHOLE THING IS CHECKED BIT-FOR-BIT against the shipped game's OWN
# player — the reverse-engineered engine's `ll_mod.c`: my render is
# byte-identical through 175 s of the real ZARIA.MOD, and the pass
# length, peak and FNV over the interleaved words are pinned in
# `crates/ll_format/tests/zaria.rs`. ZARIA's pass is 8 016 498 frames,
# 181.8 s, and its loop seam is frame 0 — its table walks forward and
# wraps, its 29 `D` breaks only move FORWARD — and the game then loops
# it the way it loops a standing sound: raw, at the seam.
cargo run -p ll_game -q -- --spawn "260,200" --steps 500 --script "a3"
RUST_LOG=info  # and the level says of its tune, at load:
#   [INFO ll_game::sound] sound: zaria.mod ready — 4 channels, 25 pattern
#                          slots, 181 s of music at 44100 Hz
#   [INFO ll_game::sound] sound: zaria.mod plays for 181 s, looping at frame 0
# `M` hushes it and brings it back at its start, and never anything
# else. That run ends at a693cea3… with the tune ON, exactly as it ends
# with `--mute`: the tune is an output of the world like every other
# sound, never an input to it.
# THE CUTSCENE CODEC. A chapter's film carries the chapter's own name:
# `ZARIA1.DES` is the chapter descriptor and `ZARIA1.IS` is its film —
# the same naming the boot chain uses (LOGO, INTRO_P, PRAWA, KONIEC).
# The reader is `crates/ll_format/src/is.rs`: header at 0x59/0x5B/0x5D,
# chunks from 0x5F (`u8 kind, u32 len, u16 tail`), and ONE opcode
# stream inside them — bands (SOLID/LUT1/LUT2/LUT4/RAW/SKIP/EOB over
# four segment cursors — Mode X planar at 320×200, linear at 640×480)
# interleaved with control (ESC = the movie's audio, PAL = a full
# 6-bit palette, RPT8/RPT16 = the clock, END = a tail follows).
# THERE IS NO FPS IN THE FILE: the clock is the AUDIO — PCM s16 LE at
# 22 050 Hz fed in DMA blocks of 315 samples, 1/70 s each, and the DMA
# interrupt counts a repeat down before fetching the next chunk (the
# header byte 0x5D is its initial value, not a frame rate). So each
# chunk is one frame held `repeat × 1/70 s`, and the pairing
# `region bytes = repeat × 630` (mono) or `× 1260` (stereo) holds
# chunk-for-chunk across every shipped file; the channel count follows
# from the totals, never from a flag (measured: INTRO_P, PRAWA and
# ZARIA1 mono; LOGO and KONIEC stereo). ZARIA1 is the proof of the
# arithmetic: 243 chunks, 1 944 holds = 27.77 s, and 1 219 680 bytes
# of mono audio run 27.66 s — a film ends when its audio does.
# THE DECODE IS PINNED FRAME-FOR-FRAME against the reverse-engineered
# reference decoder (`is_decode.py`, FNV-1a over every presented frame
# plus the palette in force): PRAWA (silent — the clock works without
# any PCM), LOGO (stereo, 171 held presentations from 125 frame
# decodes — the codec holds a frame across audio-only chunks), ZARIA1
# (the Mode X path) and KONIEC, in `crates/ll_format/tests/is.rs`.
# PLAYING them is DONE for the level's own frame, and WHERE they belong
# is now what the frames themselves say (2026-11-30, the user at the
# original: "on start of level appears animation that should be appears
# at end, at begginig should be green titles with name of level like in
# orginal"). `ZARIA1.IS` decodes start-to-end as the SEP carrying the
# lion over the jungle — it is the level's ENDING film, not its opening;
# what opens a level is its green title CARD, and that is authored too:
# the level's own `ETAPY` block carries `<chapter stem>.PCX` (ZARIA.01
# → `ZARIA1.PCX`, "ZARIA I pierwsze kroki"), cooked to a still PNG
# under `title/` (`pipeline::bake_title`, manifest v32: roles
# `level_end`/`game_end` and the `title` field). The card's palette IS
# the game's screen palette — its greens match the reference's recovered
# menu DAC two steps at a time — and index 0 is that screen's BLACK:
# the file's own entry 0 reads pure blue, an authoring key that never
# shows (the e2e pins the black and the greens). A real start of the
# game shows the card full-screen as large as fits — the window's spare
# shape is that same black — for a beat or until any key takes it down
# (`show_title`/`frame_title`, `config::DEFAULT_TITLE_BEAT` is this engine's number,
# not a record's), and the level and its tune start as the card does.
# The films ride VERBATIM under `films/` like every sound and the music
# module, a film being a program the game plays, not a baked asset
# (`pipeline::bake_films`). The player (`ll_game::films`) decodes at
# play time with the pinned reader and presents frames on the film'S
# OWN clock — the codec has no fps, its holds are whole DMA blocks of
# 1/70 s, so the film's audio (through the level's own mixer) is its
# length; a key skips it — but only a key NEWLY DEPRESSED. A HELD key
# auto-repeats (X11 re-sends Pressed for every repeat), and those
# repeats were ending every cutscene at its first frame: winning with
# a hand still on the attack key cut the flight film to one
# presentation (the user, 2026-11-30: "saw the grab, no film"). A
# held key is not a press; the level's ENDING film further asks to be
# SEEN for 2 s (`END_FILM_SEEN`, this engine's number) before even a
# fresh key may end it — it starts seconds after a fight the player is
# still keyed up in. A win plays BOTH parts of the level's own
# ending: `A_ODLOT` inside the world, the vulture taking him, then the
# level's named film carrying the two of them over the jungle to the
# credits, and only then does the game let go of the window — a live
# run traced it: "it takes him and flies away", "the film zaria1
# starts: 243 presentations over 27.8 s", "the level's end has played".
# THE ENDING IS ONE CUT, NOT TWO WITH A GAP: the film is asked for the
# tick the flight's rows are done — its 32 rows of 300 ms at the ÷4 state
# clock, 2.4 s of picture, and then the film, no held still between them
# (the user, 2026-11-30: "the lag between the level's catch animation and
# the end film"). There used to be a 2 s beat on the flight's last frame,
# a second guard for a film that could not survive being skipped at its
# first frame; it is paid for twice now — the film is SEEN for
# `END_FILM_SEEN` on its own, and a held key stopped being a press — and
# a still held in the middle of a wing-beat is exactly the stall the eye
# counted. The still the engine would have held is the flight's own last
# row (`departure_end`, `Tempo::LegacyHold`): it stays as the picture for
# the tick or two a film takes to open, and for a run that never frames
# a film at all.
# A `--script` or `--steps` measurement never sees a card or a film —
# the pinned scenarios stay exactly the pictures they were
# (`--films-always` walks the chain for tests). `KONIEC` stays the
# GAME's end (role `game_end`), which this one-level build does not
# reach. The chain from there is v0.3's: that flight lands in ZARIA.02,
# and a lost run frames through the menu (ROADMAP).
# THE LOOK OF THEM — what the original actually draws. Its power-ups are
# PROPS with their own art, placed by the level that can offer them:
# KARA.07 places `KMASKA` (`MASKA.MOV`: `A_IDLE` is one frame of
# `seq=maska`, and the pixels are `MASKA.SEQ`, 0x7d1d, in the CD's
# KARA.07 block) — that is the "Predator's armor… mainly because of the
# graphic effect" of the book, a mask — and KADMAR.07 places `SMIGLO`,
# the propeller. ZARIA.01 places neither: its `ANI2.DES` carries no
# power-up prop, and the only effect-like art on this level is the
# `GWIAZDKI` star set it hangs at its two tool pickups (four placements,
# sheet `gwiazdki_zaria`, already cooked). So there is no authored sprite
# here to hang on the armor or the invisibility, and what the book says
# of the invisible lion is a RENDER rule ("completely invisible except
# for the character's outline"), not a picture — so it is run as one.
# `Powers::lion_mode` asks for `ll_render::SpriteMode::Outline`: a pixel
# of the body is kept only where one of its four neighbours is
# transparent, and every other body pixel is dropped. The figure goes,
# its edge stays, and it stays in the character's OWN colours — no
# outline colour is invented because none is authored anywhere. It is one
# more instance attribute and a branch-free fragment, not a second pass:
# the draw order, the batching and every ordinary sprite are untouched
# (a normal sprite multiplies its alpha by exactly 1.0).
cargo run -p ll_game -q -- --under invisibility --spawn "700,645" \
    --script "i0.4" --shot lion-outline.png
#   → compared pixel by pixel with the same run without `--under` — the
#     world is identical either way, so only his art can differ: his body
#     is 36×56 px, 777 px of it are gone, and the 225 px that stand are
#     exactly the ring around that region, every one of them bordering
#     the gone interior, in his own border colours ((38,19,6),
#     (255,128,0)). Nothing else in the frame changed. Run past the
#     clock — `--script "i8.5"` — and the log says "invisibility is off
#     the lion now"; the picture that ends that run is pixel-for-pixel
#     the picture of a run that never had the effect (0 of the frame's
#     640×360 pixels differ).
# THE ARMOR IS WORN AS A LENS, NOT AS A MARK. The book says the armor is
# "seen… mainly because of the graphic effect", this level places none of
# the original's power-up props (`KMASKA`, `SMIGLO`), and this engine's
# first answer — an even ring of the level's own `GWIAZDKI` sparkles
# round the body — was refused: the mark must read as a lens, the
# background behind him staying visible but distorted, stretched and
# shifted along the body's edges (the user's ask, 2026-11-30). So while
# the armor runs the
# lion is NOT drawn among the world at all: his frame's ALPHA becomes a
# silhouette through which the already-drawn world shows, and along the
# shape's edge that world is pulled inward — sampled from deeper inside
# the silhouette, so it reads stretched along the outline. Past the band
# the middle of him shows the background EXACTLY itself, and outside the
# silhouette the frame is byte-for-byte the ordinary picture. This is the
# engine's first two-pass render: `ll_render::Renderer::draw_with_lens`
# draws the world into an offscreen scene, then one fullscreen triangle
# (`lens.wgsl`) re-writes the target through the figure. ENGINE KNOBS,
# settled by eye against the user's screen and stated here because no
# level writes them: the pull is 4 px and the band 12 px
# (`ARMOR_BEND_PX`, `ARMOR_BAND_PX`); the user compared the same frame
# at pulls of 2, 4, 8, 12 and 16 px and chose 4 — "4px seems looks
# best". The figure still keeps everything else about him: the same
# rows, the same frame, the same place, the same mirror.
cargo run -p ll_game -q -- --under armor --spawn "700,645" \
    --script "i0.4" --shot lens.png
#   → compared pixel by pixel with the same run wearing nothing: every
#     pixel outside his frame's alpha is identical (0 of them differ),
#     and inside it 1035 px are — the shape of him itself (his body
#     spans x 299..336, y 251..308 in that picture, and every differing
#     pixel falls in exactly that box), the rock behind now showing
#     where his body was, its edge rows pulled in along the outline.
#     `ll_render`'s own test draws the same law on a world
#     that names its own pixels: outside unchanged, the middle showing
#     the world itself, and one pixel in from the edge showing the
#     world from six px deeper.

# THE CROWN (`KORONA`, one: (1510,620), hanging in the leaves above the
# path at the foot of the rock). Its own record is the whole law: its
# `A_IDLE` is ONE frame held behind `K_NEVER`, and its only transition
# is `A_TWIST` on `K_GEN1` — the meet signal, the condition the cook's
# own field docs spell "contact with the lion" and the same one the
# reference build grounds on BALONIK, DRABINKA, KATAPULT and KORONA.
# `A_TWIST` is 31 rows of 200 ms, played at the row clock every other
# time-fed object state rides (`TIME_FEED_SCALE`) — and it writes NO gate
# and NO transition of its own, so the state has no way out: reached, the
# crown turns, and keeps turning, one turn per 1.55 s, for as long as the
# level runs — and it is that 1.55 s the level's question-mark boxes ride
# now, because their `A_IDLE` writes the identical 31 rows of 200 (see the
# boxes above). Its `A_DEAD` names NO frame at all, so the crown is never
# taken either. (This was read wrong here before: the engine treated the
# rows as a countdown, put the placement back on its one-frame `A_IDLE`
# when they finished, and never re-armed it — one turn and a still crown,
# which is what the window reported as "crown animation stop working".
# `Crown::turned` is the whole of it now: reached is reached.)
# ENGINE LAW: what it marks is a
# CHECKPOINT. The touch writes the crown's spot into the game's respawn
# point, and a life spent — at zero energy or in the level's pit, one law
# (`lose_a_life`) — starts there instead of the level's start (`Game::checkpoint`).
cargo run -p ll_game -q -- --spawn "1470,680" --script "i0.2,w1.5"
#   → nothing: walking past it on the ground never touches it (its
#     picture is above his head) — the level put it where reaching it
#     costs a hop
cargo run -p ll_game -q -- --spawn "1510,680" --script "i0.3,j0.4" --shot crown.png
#   → "the crown at (1510,620) turns: a lost life comes back there",
#     and in the window the PICTURE walks those 31 rows — and walks them
#     again: over a 500-step run the drawn frames go 0…30, 0…30, and are
#     still going (0,2,3,4,…,15) at the last one; before, the same run
#     drew 0…30 ONCE and then sat on frame 0 for the 139 frames after it.
#     Who drives it matters here: a crown's standing state is
#     gated (`K_NEVER`), so the data reads it as a wound set piece, and
#     the machine holds a placement on its rest frame — it drew the
#     crown still for the whole twist while `Crown` ran the rows on an
#     animator the placement did not even have. One owner per placement
#     (`machine_owns`, `level_gadgets`, `level_crowns`)
cargo run -p ll_game -q -- --spawn "1500,600" --energy 15 --frames 600 --script "i0.3,j0.5,i0.3,w10"
#   → the crown turns, then the rhino at (1700,600) bites twice: "the
#     lion is out of energy: 4 lives left" — and the `frame N: lion x=…`
#     trace has him back at x≈1510, the crown's spot, not the level's

# WHAT A LIFE COSTS, AND WHERE THE LEVEL ENDS. Two things spend the lives
# the interface counts, and they are ONE law here (`lose_a_life`): running
# out of energy, and falling past the line this level puts out of its own
# world. The line is NOT the bottom of the picture. `ZARIA1.DES` writes
# `main_back=2` — `plan1.pcm`, 2 240×700 — and the shipped law measures
# the line 500 px below that backdrop, so here it is y = 1 200: half a
# screen below anything drawn (`LevelInfo::death_line`, cooked from the
# descriptor; the reference's per-level census prints 1 200 for this
# level and 3 500 for SADES.06, 1 074 for ENA.03 — every level measures
# its own art, and no `.DES` writes a line). A body therefore leaves what
# the player can see and keeps falling, which is what makes a pit read as
# a pit, and only then is the life spent: the next one starts at the last
# spot he marked with his energy back at the level's number, because that
# is what a new life is — and what it looks like when one is spent is
# the lion's OWN authored animation, shown the way the original shows
# it (the user, 2026-11-30): the screen goes BLACK and he deflates like
# a balloon at its CENTRE — a cutscene, not something watched inside the
# level (`death_screen_sprites` scales the frames to the same fraction
# of the screen they held on the original's). That is his `A_DEAD` on
# the `death` sheet (31 rows, 400 units each, its tail looped to the
# state's own exit row). The cut PAUSES the level — animals, water and
# props hold their places while it plays, exactly as the original's
# black scene does — and in front of it no key, no weight and no animal
# moves him. The state's own record says its ways out —
# `A_DEAD(33)=AC_TIME` is its length (the ÷4 row clock like every
# authored state here, ~3.3 s of its 31 rows), `|K_ANY` a skip, which any
# key honors (2026-11-30, the user: "Air is escaping from the lion side
# like from a balloon"). A lost life is heard with a tune of its own
# (`music/death.mod`, 14.8 s — see "The sounds" for how the archive names
# it), and a cut that stops in the middle of its own music reads as a
# picture that was cut off, so the deflation is held to that tune's
# length by REPEATING the state's own tail loop until the tune ends —
# 151 rows over ~15.1 s here — every row still the authored 400 units it
# was written with, one pace from the cut's first row to its last
# (`stretch_deflation`; the user again, same day: "bit longer couse it
# seems be cutted, and music is longer than animation"). A measured run
# budgets the cut: the step and script clocks keep moving while it plays,
# so a scenario that crosses itself again after a death must give the
# deflation its seconds. Before this the pit took NOTHING, so the level's
# one lethal feature was a lift and the lives moved only at zero energy.
# The reference is blunt about the law and tested it on THIS level: five
# falls and the interface reads `4,3,2,1,0`, then the run ends (PR-531).
# What it does AT the zero — its level loop's exit into its own
# game-over routine — is not implemented here: at zero the count stops and
# says so in the log, because the frame to hand the run back to is v0.2's.
# THE SECOND HALF OF THE CUT TRAVELS. Held on one vertical line the
# deflation reads as a stamp, and its second half is not a standing body:
# frames 20…30 of `death` are streaks — his head at the RIGHT edge of the
# box, his fur streamed off to the left — drawn to go somewhere (the user,
# 2026-11-30: "on dead animation screen second part of animation shouldnt
# be centred, lion without air should go right"). The puffing half keeps
# the centre the original framed it by; the deflated half is carried right
# at `DEFLATION_CARRY_VIEW_PER_S` — a share of the PICTURE per SECOND of
# its own animation, measured in the same unit the camera is framed in.
# Not at a share of the LENGTH of the cut — that length belongs to the
# tune it is heard with, and a travel measured against it crawls
# ("animation is ok, but it runing slower than animation indicate"); not
# from the moment the life was spent either, which put a jump on the
# screen and then eased to a standstill ("now it doing some jump right
# and walking in place"); and not per ROW of the animation, because a row
# of the deflated half is no longer one length — the tune's beat holds it
# (below), and a travel counted in rows would speed up and slow down with
# it. The carry starts AT the first deflated row —
# `DEFLATION_STREAK_FRAME`, where the cooked box stops being a body
# (42 px tall) and becomes a streak (13 px) — and its limit
# `DEFLATION_CARRY_VIEW` is reached with the longest cut this level has,
# so nothing about a spent life rests in one place. Measured off the
# frames themselves (`--spawn "1000,1150" --frames N --shot`, N = 200…
# 900): his centre holds 316 px as the air goes out and walks 369, 422,
# 465, 556, 622 through the deflated half, out past the right edge of a
# 640 px picture, at one speed whatever length the tune gave the cut.
# ONE PACE, FIRST ROW TO LAST. The cut's LENGTH comes from repeating its
# own loop and never from holding its rows: every row of a held deflation
# runs at the length the record wrote, so the settled half moves at the
# pace of the puffing half. That is a decision, not an oversight. The
# same user, minutes earlier, had asked for the settled half to stand on
# the tune's tones ("tempo of animation is improper vs sound, there are 2
# tones first should be where 'back' are up, second when move forward"),
# and it CAN be done — `death.mod` really does strike a grid, 720 ms
# between its tones, read off the rendered audio, and its settled loop
# really is two poses, his back up (frames 24, 28, 32 of `death`, each a
# third taller than the streaks round them) and his body stretched
# forward, so holding each settled row for half a tone puts the arch on
# one tone and the stretch on the next, and the loop keeps that grid for
# the whole tune. It was built, and it measured exactly as asked (the
# arch up at frames 245 and 335, the forward stretch 45 frames after
# each). It was also REJECTED, same sitting: "second part of animation
# after lost life is still to slow, mayby change strategy and try to sync
# it with first part". And that is the arithmetic of it — a tone every
# 720 ms and a loop of four rows is a row every 360 ms, against the 100
# ms the first half runs at: a visible switch into slow motion half way
# through the cut, which reads worse than any tone it lands on. The tune
# keeps its length and the animation keeps its pace; the two meet at the
# cut's ENDING, which is what the player was asking about in the first
# place.
cargo run -p ll_game -q -- --spawn "300,650" --steps 3000 --script "w6,w5,w6"
#   → "the lion is down out of the level: 4 lives left", then the same
#     at "3", "2", "1": the pit west of the lake, four times, and each
#     time the black deflation cutscene, then the world comes back with
#     him at (300,650), energy whole. The cut PAUSES the level — animals
#     and water hold their places while it plays (as the original's does)
#     — but a measured run still spends its real seconds on it, so a
#     scenario that crosses the pit again budgets one cut per crossing.
RUST_LOG=info cargo run -p ll_game -q -- --spawn "1000,1150" --steps 2400
#   → the level's tune starts WITH the level; the first fall answers
#     "the lion is down out of the level: 4 lives left" and
#     "sound: death.mod plays for 14 s for a spent life" — and NOTHING
#     else is on the speakers while the cut runs: the level's tune and the
#     standing water are taken off the mix and every other ask is silence
#     (the user, 2026-11-30: it "should mute all other and play own").
#     When the cut ends, "sound: zaria.mod plays for 181 s for the level"
#     — the level's tune returns only because the player has it on; `M`
#     off before a death and nothing but the water comes back — and the
#     next life is spent to the SAME tune over the SAME 151 rows, because
#     the holding always starts from the state's own rows, never from an
#     already-held cut (`death_rows`).

# THE END OF THE LEVEL — the data itself splits the level's two
# vultures. `SEP` at (300,450) dies the way an animal does: 13 rows of
# its own `sep_death`, no gate. `SEP2` at (2120,200), the one above the
# rhino, has an `A_DEAD` of ONE row of its own walk sheet behind
# `K_NEVER` — a condition that never fires. That is a HOLD, not dying
# art: beating the last one is not a kill, so the animal stays where it
# stopped and the level answers instead (`Creature::death_holds`;
# `dying_finished` never fires for it). What it answers with is the
# lion's own `A_ODLOT` (`seq=end`) — the vulture taking him and
# carrying him off. His record describes the whole scene: `lock` on
# every row until the `unlock` at 20, `G=0,0` (his weight is not his
# own here), `T=30,30`, `2,300,RDIR` turning the pair to the right, and
# one way out — its own length (`A_DEAD(32)=AC_BREAK_NEXT`). The frames
# ARE the two of them, so the animal's own placement stops being drawn
# at that moment: one picture of one event. Up to that moment its own
# states are what the player sees — `SEP2` gates ONE row, its `A_DEAD`,
# and a gated rest state is what makes a set-piece machine, so it is an
# animal and nothing takes it over (`gadgets::is_gadget`, and
# `level_gadgets` for who owns what). It used to be claimed by the
# machine, which held the level's last vulture on one standing frame
# while its body went on chasing and hitting him. ENGINE LAW: the script
# stops at that `A_DEAD` and this engine has no end-of-level screen to
# hand him to, so when the rows have run out nothing is asked of him —
# no key, no gravity, no grip (`Lion::departed`) — and the last row of
# the `end` sheet, the two of them gone, is what the level keeps
# showing. Nothing else in the level changes: walk into the first
# vulture and it still dies in the open.
#   The plain scenario is TIMING-CRITICAL: sep2's bites stun the lion,
#   a stunned lion swallows the next press, and whether all three blows
#   fit inside a frame budget depends on how fast this machine presents
#   frames. `--under armor` makes the check what it is meant to be —
#   the armor ("Predator's armor" power) keeps the blows off him and no
#   press is lost. Ask for it the way the game means a win to end:
cargo run -p ll_game -q -- --spawn "2200,250" --frames 900 \
    --script "i0.3,a0.4,x,i2,x,i2,x,i2,x" --under armor --films-always
#   → three presses take its authored 80 life down ("life 80 -> 45",
#     "45 -> 10", "10 -> -25, it dies" — and the extra presses inside a
#     swing report nothing, `hit_by_lion` says whether a blow was that
#     hit), then "the lion has beaten the level's last sep2: it takes
#     him and flies away", the departure plays out INSIDE the world, and
#     the level's OWN film follows it to the credits ("the film zaria1
#     starts: 243 presentations over 27.8 s of film" … "the level's end
#     has played: the game lets go of the window"); with
#     `RUST_LOG=…=debug` the trace walks
#     `action=Departure` through the grab and the flight while he stands
#     at (2208,290) the whole time, because a body being carried does not
#     walk — and every animal stops chasing a lion who has left
#   Why the last vulture looks so quiet from below: its own record puts
#   it at (2120,200) with `scope=200` (the range in which it notices
#   him) and an `A_RUN` of `by_x` rows, which advance by ground
#   covered. Its physics ground it, so it falls to its ledge, patrols
#   its authored bounds (2060..2200) and bites anything that comes
#   inside that range — but a lion 400 px below is outside it, and a
#   patrol with nothing to notice has no attack, only the walk.
#   `--spawn "2200,250"` is inside the range, and the debug log then
#   says "actor 73 starts its attack at the lion 78 px to its right: 1.20 s
#   of rows, its bite out at 0.50..1.00 (its own ATC_ON…ATC_OFF rows,
#   opened on the row its art reaches on)".

# BACKDROP / PARALLAX: the depth drift is the level's own data. Its
# LEVELDES block says `tlo=plan3.pcx,plan2.pcm,plan1.pcm` and
# `speed=39,40;85,66;100,100` — one x,y percent pair per plan — and
# the cook keeps it (`manifest.layers[].scroll`). So the far plan
# crawls at 39% sideways / 40% up, the mid plan drifts at 85%/66%,
# the main backdrop is pinned to the world: the plans slide against
# each other AND against the player, in every direction the camera
# goes. A plan keeps its authored ground-line alignment but never
# uncovers the top of the view (the far plan is 475px of a 700px
# world — the LP shows its own sky band up top, never a void and
# never a repeated band).
cargo run -p ll_game -q -- --spawn "100,640" --script "i0.2" --shot left.png
cargo run -p ll_game -q -- --spawn "2100,640" --script "i0.2" --shot right.png
#   compare the two: the plans have slid against the ground line.
# THE SAME PLANS CARRY SOME OF THE LEVEL'S OWN OBJECTS. The level says
# which in `plany=` — one `|`-separated spec per `tlo` plan, read as a
# program where the k-th `A` names the k-th cell of each placement key
# and the cell rides the plan that `A` sits on. ZARIA.01 writes
# `plany=T|TA|TALAB` over `animacje=ani3.des,ani2.des,ani1.des`, so
# `ANI3.DES` — the two background animals, the spider web at (1280,390)
# and the snake at (1613,415) — rides plan2, the mid plan, and every
# other cell (the ladders, the ropes, the crown, the balloons, the
# coconuts, the boards) rides plan1, the 100,100 plan that IS the
# world. The cook keeps that as `manifest.objects[].plane`; the engine
# draws a plan's objects with the plan, at the level's own drift law:
# an object at x on an 85% plan stands at `x - 0.85·camera` on screen,
# which is the measure the reference build reads for that snake. Read
# as raw world coordinates it hung in mid-air above the rhino, which is
# what it is not: it is a coil in the background jungle, and it drifts.
cargo run -p ll_game -q -- --spawn "1700,640" --script "i0.2" --shot snake.png
#   the snake is at the right edge, in the mid plan's leaves, and it
#   walks leftwards out of the picture as the camera goes right
# --no-bg (or `B` in the window) is the test view: the backdrop layers
# and the painted scenery (PICT/ANIBACK/ANITAB, the pict_plan* pieces
# and the leaf clusters included) drop out and the ground draws as solid
# lines, so what remains is the interactive level — palms, water,
# ladders, ropes, the catapult, fruit, tools, creatures — plus the
# collision silhouette. `G` shows those lines over the painted level.
cargo run -p ll_game -q -- --spawn "100,640" --script "i0.2" --no-bg --shot out.png

# add --shot out.png to save the final frame (works with --script
# and with --frames N: the last simulated frame is captured). The
# interface scales with the view: at any window size the belt keeps
# its original proportion (the 320x200 screen scaled to fit).
```

DSL: comma-separated `w<s>` walk right, `a<s>` walk left, `i<s>`
idle, `j<s>` jump (press + hold `<s>` seconds; short `<s>` = low
tap hop), `u<s>` hold up / `d<s>` hold down (ladder & rope
climbing), `e<s>` cycle equipment (one press at the step's start),
`x<s>` use the held tool (one press at the step's start — `X` in the
window: it answers the switch of whatever the lion is standing next to,
such as prying a boulder loose), `t<s>` the throw (one press at the
step's start — `T` in the window; the gesture it raises has rows of its
own, so holding the key asks for one gesture, not a longer one).
Durations are seconds; defaults 1 s / 0.4 s (jump) / 0.2 s
(equipment, use, throw). A `j` step inherits the previous step's direction, so
run-up jumps land forward like a player's do, and its climb keys: `u2,j0.5`
is Space pressed while Up is still held — the hop off a rung. A scenario run exits
by itself (scenario + 2 s settle); parser errors abort startup.

## The sounds — every row the level names, and what asks for it

`ZARIA1.DES` names the level's own sound list — `sample=sample.des` —
and the level's `ETAPY` block carries that file: **27 rows of
`name,rate`**, and ROW ORDER IS THE INDEX. The engine keeps that law:
it never carries a table of its own, it asks for a row by INDEX (an
authored `sample=` word on a state, a creature or a placement) or by the
level's OWN WORD (a name from that list, at the edge of a state the
simulation already runs). Every sample is played **at the rate the level
asked for** (`16400`, and `13400` for the one row that asks lower) —
the asked-rate law is part of the authored sound, not a detail.

This is the whole list, and what makes each row heard in this game
today. Lengths are at the asked rate.

| row | the level's word | len | who asks, and when |
|---|---|---|---|
| 0 | `miecz.wav` | 0.07 s | the lion's weapon blow — asked at the row of `A_FIGHT*` where the arm reaches, one per blow, never one per press |
| 1 | `jump.wav` | 0.48 s | the edge of the jump (`A_JUMP`, `A_JUMP_S`) |
| 2 | `metal.wav` | 1.64 s | **standing**: the radio's song. The sit's own rows ask row 2 (`A_BORRING`, `sample=2` at its first `smpauto` row); the voice stands and loops while the radio is on, and the level's tune ducks under it — the authored `VOL_MUSIC` walk 170→120→80→40 down the sit, 60→110→190 back up the stand |
| 3 | `katapult.wav` | 0.51 s | the catapult asks it at the seventh row of its own ten-row `A_RUN` — the whip of the throw. The fling itself does not play it |
| 4 | `wpad.wav` | 1.13 s | the edge of going into the water (`A_WPAD`, "fall in") |
| 5 | `sep.wav` | 0.84 s | the SEP in pain, asked by its own `A_DOSTAL` rows |
| 6 | `drab.wav` | 1.20 s | the ladder's `A_DROP`, at its second row |
| 7 | `rzut.wav` | 0.65 s | the fruit leaving the hand (`A_RZUT` row 4, `A_RZUT_UP` row 4) |
| 8 | `kilof.wav` | 0.11 s | one pull of the pickaxe at the rock — at the state's `m`-word row, which IS the visible blow. Asked at the press it rang 0.8 s before the picture hit the wall |
| 9 | `kokos.wav` | 0.52 s | **collecting the coconut** (2026-11-30, the user: "kokos.wav should be a sound of collecting coconut(pocisk)"). The 16 `POCISK` placements name no row at all, which is why the fruit was the only silent pickup; the level's row and the fruit's art are the SAME word — `kokos.wav` against `kokos.ani`, sheet `pocisk_kokos` — so this is read off the level, not invented. An authored `sample=` on a fruit placement would outrank it |
| 10 | `przedm.wav` | 1.30 s | taking a TOOL off the map: both tool groups write `sample=10` on their member lines (`KIJ.GRP`, `KILOF.GRP`) — `przedmiot`, "object" |
| 11 | `nosor.wav` | 0.74 s | the rhino in pain, asked by its own rows |
| 12 | `au.wav` | 0.40 s | the lion's cry — answers the HIT (teeth or a thrown body), not the animal that dealt it, and never the fruit's row |
| 13 | `liszka.wav` | 0.37 s | the lizard in pain |
| 14 | `balon.wav` | 0.36 s | a balloon popped for energy: the class's own word (`balonik.ani`), authored on its `A_DEAD` too |
| 15 | `pajakat.wav` | 0.23 s | the spider attacking, at its first row |
| 16 | `pajakde.wav` | 0.37 s | the spider dying |
| 17 | `spider.wav` | 0.37 s | **silent** — nothing in the shipped data names it and the spiders' rows are `pajakat`/`pajakde`. The bundle keeps it because the level wrote it |
| 18 | `korona.wav` | 0.96 s | the crown's placement (`sample=18`), at the touch that marks the checkpoint |
| 19 | `surprise.wav` | 0.34 s | a question-mark box opening — both its lines write `sample=19`, and it plays whether or not the box had a gift: the word is on the opening |
| 20 | `liszkat.wav` | 0.24 s | the lizard attacking, at its third row |
| 21 | `sepat.wav` | 0.69 s | the SEP attacking, at its fourth row |
| 22 | `nosoat.wav` | 0.66 s | the rhino attacking, at its first row |
| 23 | `nosode.wav` | 1.13 s | the rhino dying, at its fourth row |
| 24 | `lewglaz.wav` | 0.48 s | the boulder: asked at the press that STARTS the work — `lew` + `głaz`, the lion and the boulder, the only row naming that pair |
| 25 | `lewzwody.wav` | 1.02 s @13400 | the way out of the water (`A_WYJSCIE`, "the lion in the water"). The one row of the list that asks a LOWER rate: the sound of him in the water is pitched down |
| 26 | `wodospad.wav` | 2.63 s | **standing**: the falls run. Asked every physics tick while a column flows, its level re-set by the distance law (`sound::carry`) — walking up to the water is a rise, not a switch |

Around those rows:

* **the level's tune** — `zaria.mod` for ZARIA.01 (`lew.mod` for
  ZARIA.02), rendered once at load, looping at the frame the module's
  own table comes back to. It starts with the level (after the title
  card comes down), `M` stops it and starts it again, the radio stands
  over it, and it is off while a chapter film owns the speakers;
* **the films' own audio** — the `.MOV` tracks, played by `play_film`
  for exactly as long as the film runs;
* **the tune a lost life plays** — not a row of the level's list, and no
  descriptor names it: the archive's OWN gap does. Seven chapters carry an
  end tune that no level names (`SADESDEA`, `TUNGADEA`, `KARADE`,
  `LONADE`, `KADMDEAD`, `K2DEAD`, `ENA2ED`), and the one tune with no
  chapter in its name is `DEATD.MOD`, whose own 20-byte header title is
  the author's word `deatd`. ZARIA has none of its own, in neither of its
  levels, so the SAME tune answers a deflation in ZARIA.01 and in
  ZARIA.02 — which is what the user heard in the original
  (2026-11-30: that sound "is shared for zaria 1 and zaria 2 death"; of
  the search for it, "it is death music"). The cook carries it as
  `music/death.mod`, by its ROLE, because nothing in the level data asks
  for it by name (`ll_cook::pipeline::death_tune`, format 33); the game
  renders it at load like the level's own tune and starts it at the first
  tick of a deflation. It OWNS the speakers while it runs — the mixer's
  `solo` takes the level's tune and the standing water away and answers
  every other ask with silence — and when the cut ends the level is
  handed back: the tune again if the player has it on, the water from the
  state that asks for it every tick. A cut that ends in the middle of its
  own music reads as a picture that was cut off (the user, same day:
  "bit longer couse it seems be cutted, and music is longer than
  animation"), so the deflation is HELD to the tune's length — its own
  rows at the pace they were written at, then its own tail loop
  (`loops: (30,27)`, the settled balloon still settling) repeated until
  the tune ends: 151 rows over 15.1 s here, every row at the length the
  record wrote, and `|K_ANY` still skips it (`stretch_deflation`);
* **the silences** — `--mute` or no output device and the level runs
  silent (the same code paths, no voices at all); a state, creature or
  placement the level said nothing about is silent, and that silence is
  the level's, not a gap in the engine.

Two laws carry most of the table, and they are why the game sounds like
the level rather than like an engine guessing:

* **a thing asks at the row its own art plays at** — creatures
  (`Creature::just_asked`) and machines (`Gadget::just_asked`) report
  the row their `smpauto` rows name, on the clock their art runs at.
  Nothing in the engine decides *when* a hit, a drop or a throw sounds;
* **standing sounds state the world, they do not edge it** — the caller
  says "water is flowing at x" every tick and the mixer hears one voice
  whose level drifts with the walk.

## Engine conventions (load-bearing, kept from the originals)

- Sprite anchors are subtracted; negative `dst.w` mirrors a sprite across
  its frame width with the anchor pinned exactly at the world position.
  The cook keeps each frame's SOURCE anchor (`source_anchor`, verbatim)
  and adds a normalized one: anchor.y rewritten to the art's foot line
  (the source value is a constant body-mid origin ~31 while the art is
  packed to the feet); anchor.x keeps the source body origin. Physics
  actors (the lion) use the foot anchor; STATIC level objects must use
  the source anchor — their authored positions subtract it, so drawing
  with the foot anchor would sink them ~31px. (Live creatures are the
  deliberate exception: see the conventions below.)
- `.MOV` frame numbers are 1-based and a NEGATIVE sign means mirrored
  (not a negative index); states are ordered as authored and an object's
  document-first art state is its rest pose (a worm's `A_RUN`, not the
  alphabetically-first `A_ATAK`). Creatures draw flipped when facing
  right and unflipped facing left — all animal art is authored `-n`
  (its natural pose faces left), and play shows creatures must face
  their travel direction. Per-entry durations are real ms for
  `BY_TIME` states — but they are authored as multiples of the engine's
  100-unit row clock (the reference's census), so creature combat plays
  at a `TIME_FEED_SCALE` of that (attacks read snappy, not 400 ms/
  frame); `BY_X` walk states are fed by DISTANCE — their per-frame
  numbers are px thresholds (4–7 px in this game), not ms, so legs
  stay synced to the stride and a standing creature holds its pose.
  Playing BY_X on a millisecond clock buzzes (a worm cycle in 36 ms ≈
  14× the lion's tempo — the pacing bug this law prevents).
  Idle/ambient loops play at source tempo; only walk tempo is tuned.
   ONE rest loop is not: the question-mark box's `A_IDLE` is a turn, and
   its 31 rows of 200 are row for row what the level's crown writes for
   its `A_TWIST`, so the box rides the crown's clock — 50 ms a row, one
   turn per 1.55 s (`object_animator`, `Tempo::Cycle`).
- Layer order: `plan1` (back, parallax ~40%) → `plan2` (~70%) →
  `plan3` / gameplay (100%). Within the gameplay pass, backdrop kinds
  (`PICT`, `ANIBACK`, `ANITAB`, `WODA`, and the decorative `PALMA`
  palms) draw before interactive props and actors: the shipped bake
  order lists the central palms after their coconuts (`kokos`),
  which hid the fruit behind the leaves.
- World size for ZARIA.01 is 2240×700; spawn (50, 640).
- A placed object is a live creature exactly when the level authored it
  as one: a `bounds=` interval **and** a script with a `BY_X` state
  carrying `F`/`T`/`G`. Everything else is drawn statically at its
  authored spot. The one extension: authored **swimmers** (`RYBA`)
  carry `F`/`T`/`G` + a DANGER flag (the cook extracts physics from
  DANGER states too, not only `BY_X`) but no `bounds=` — the pond
  owns them. Their art (ripple ellipse at every frame's bottom,
  grow → leap → turn → dive) shows a **spot loop**, not a side
  swim: they hold their post, are never mirrored (the loop turns
  the fish itself), and they draw by their **water line**: the cook
  detects the bright-teal surface ring each frame paints (palette
  signature, baked as `frame.water_line`), and the game pins that
  row to the placed spot — the art packs the ring wherever each
  leap needs it, so no global anchor rule (bottom-line OR source
  anchor) keeps such a loop in one piece; the ring row does. The
  dive frames are drawn WITHOUT any ring: their water line is
  interpolated between the neighbouring ringed frames, so the fish
  visibly sinks back into the pond instead of teleporting. Their leap is
  drawn a little TALLER than the art packs it (`SWIMMER_LEAP_STRETCH`,
  25%), and the extra never touches the water: the frame is SPLIT at its
  ring row (`swimmer_parts`) — the rows above it are the fish and they
  rise by `ring × 0.25`, while the ring row and the ellipse it paints
  stay exactly where the placement put them. That row IS the pond's
  surface at that spot, so lifting it with the fish would float the
  fish's own splash above the water (the user, same day, on the first
  version of this: "with fish high water discharge point is above
  water"). Only a frame that paints a surface has its ring inside its
  own rows; the ring-less dive frames get a virtual ring standing past
  their foot, they paint nothing at the water, and they draw as one
  piece exactly as before, lifted by the rise that ring stands at. The
  authored curve, the phases and the row clock are untouched: the fish
  moves, the water does not — the same licence the climb takes on
  travel per cycle, and the physics takes no part in it. Tests:
  `the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not`,
  `the_fish_s_own_splash_stays_at_the_water_while_its_body_rises`.
  Their loop
  rides the same engine row clock as every other authored object
  script, and every shipped loop's trailing `0,duration` rest row is
  kept as a `NO_ART_FRAME` hold (draw nothing new, hold the picture):
  the fish parks at its surface-ring frames between leaps. Creature movement uses the authored numbers verbatim
  (`F` = acceleration, `T` = speed cap, `G` = gravity px/s²) — the
  originals *are* the feel, so unlike the lion's tuned constants these
  are not retuned. `bounds=` is a hard interval, `scope=` is the notice
  range, `G=0` means the script keeps its authored height (nothing
  falls). Contact damage, `energy=` and attack art are baked into the
  manifest but not applied to the lion yet.
- Creature physics is the lion's physics: same 120 Hz step, same
  one-way swept polylines, same `STEP_TOL` ledge tolerance. Their body
  point is the rest frame's **bottom line**, which is why they land
  standing on the ground instead of floating by the source anchor.
- The physics tick is the only clock. Nothing in the world advances on
  the frame's wall clock: no state, no respawn, no animation row, and
  not the end of a run — the row playback advances by exactly the steps
  the loop actually ran, a fall below the map is answered on the tick it
  happens, and one `sim_target()` number is both where the loop stops
  and what the exit reads. That is what makes "the picture at step N is
  the same picture in every run" true rather than mostly true.
- Scripted set pieces (palms/catapult, ladder `DRABINKA`, ropes
  `LINA`) run their authored row machines: a state whose first row
  says `WAIT K_GEN1` holds its rest frame until lion contact;
  `AC_BREAK_NEXT` ends a one-shot into its parked state, and a
  `WAIT K_NEVER` gate never releases (a parked ladder stays parked).
  The catapult *catches* the lion on contact and releases him with
  the upswing of the authored one-shot gesture — full cocking motion
  first, impulse at ~80% of the cycle (`FLING_MOMENT`), never after
  it settles; and only if the lion is still on the plant when the
  release lands, else the cycle completes into nothing. Trigger
  rules differ per family (`gadget_touches`): a plain jump never
  triggers a `DRABINKA` ladder — only contact inside a launch arc
  does (`Lion::launched`) — while a `LINA` rope drops on ANY body
  contact (its spot is above walkable ground: the lion taps it on
  the way past). The throw's aim
  (`FLING_VELOCITY`/`FLING_DRIFT_X`) is a balanced tuning pair that
  lands the lion beside the ladder, never above it.
- Climbing: a PARKED ladder/rope (its `K_NEVER` gate) offers its
  extended art box as a `ClimbZone` (`climb_zone` → `Lion::set_climb`,
  same ±18 px offer window as the trigger slack). Up/down inside it
  swaps the platformer laws for a steady hand-over-hand climb (no
  gravity, body drawn onto the rung column) at a pace MEASURED OFF THE
  POSE THAT DRAWS IT — `climb_pace_px_per_s`: a climbing hand keeps its
  grip while the body rises to it, so what one cycle of the pose climbs
  is exactly how much lower the gripping hand sits above his feet in the
  frames that follow, summed around the cycle and divided by those same
  rows' seconds at the ÷4 state-feed clock. This level measures 31 px/s
  up a ladder — its ladder art repeats its rungs every 16-17 px, so one
  cycle of that pose climbs exactly one rung — and 59 px/s up a rope;
  the record's own climbing pace sits between them (the pickaxe writes
  `m 9,-40` on a pass of its rows, 40 px a second). That 40 is the base
  of the FLOOR under an offered pace (`offered_climb_pace`,
  `OFFERED_CLIMB_FLOOR_PX_PER_S`): a measured pace below it is a climb a
  player cannot finish in time, and the player asked for that number by
  name (2026-11-30: "increase
  ladder pace to 40") and then five over it ("ladder climbing 5px
  faster", 2026-12-01) — the ladders of this level are climbed at forty,
  the speed its own record writes for a climb, plus the five the player
  asked for; the rope, drawing more, is left at its measure byte-exact.
  What gives way for the ladder is travel per cycle (1.45x what its hands
  draw), never its clock: the
  original used that licence harder, ~100 source px/s on this same art
  per the reverse-engineering record. A measured pace outside
  the level's own band (`manifest.gameplay.climb_pace_min..=max`) is not a climb a player can steer, and a
  level with no climb art at all falls
  back to that 40 px/s (`lion::CLIMB_PACE_FALLBACK_PX_PER_S`). There is
  no speed written beside the animation any more, and that is the point:
  one was — 150 px/s — and at a pose cycle of half a second the body
  rose nearly four times as fast as the frames pulled, so the lion
  climbed past his own hands (the user, 2026-11-30: "animation of
  clawling is to slow"). The pose itself plays its authored rows at the
  state-feed clock, untouched (`A_WSP` 2200 / `A_WSP_LIN` 1700 row-ms,
  ÷4 = 0.55 s and 0.425 s a cycle) — and NO climb pose is ever played
  faster to reach a pace: an experiment that did was exactly the
  "cut" animation the user reported (rows at 26 ms each do not read as
  a loop; the notes keep that floor, ~40 ms). Check it from one command
  with `--climbs-down`: held Up at (530,650) rises 59 px a second, at
  (195,640) 45 — and the grip says which one it took: "lion gripping the
  ladder at (195,640) at 45 px/s", because a pace is the one number of a
  climb a player can feel. Holding still hangs on and the climb pose
  FREEZES — the
  animation advances only while the grip actually moves. The jump key
  lets go of the rung and hops EVEN WITH a climb key held — `[A_WSP]`
  names `A_PRE_JUMP(1)=K_JUMP` as its own jump exit, and the same Up
  re-grabbing the rung on the next tick is answered where the grip is
  asked for: no grip while the hop he just left it for is still rising,
  a re-grip when he comes back down inside the column (the user,
  2026-11-30: "when lion catch ladder/rope i cant jump when is pressed
  up or down button"). At either end a walk-off steps onto that floor
  (the authored
  ends sit exactly on the floor/platform lines). Pushing UP at the
  top ends the climb with a CLIMB-OUT: a plain, brief straight rise
  over the edge with the pose held — NO animation (the authored
  `A_WYJSCIE` "exit" is a water-egest gesture, wrong on a ladder;
  it stays unused) — then normal physics resumes onto the platform
  the ladder tops into. Near the top, Up never (re)grabs (no
  bounce); Down still descends. Poses are the authored climb
  states: `A_WSP` (sheet `climb`) for ladders, `A_WSP_LIN` (sheet
  `climb_r`) for ropes — chosen by which kind is gripped.
- Jump is the Space key ALONE. Up held on the ground away from a
  climbable plays the authored look-up gesture (`A_LOOKUP`, sheet
  `look_up`): the rows play ONCE at the state-feed clock (`look_tempo`:
  the ÷4 every other authored state here runs at — ~0.4 s in), and the
  GLANCE is then HELD while the key is held; he never cycles back
  through level eyes. And moves nothing.
- Down held on the ground is his authored crouch (`A_LOOKDOWN`, sheet
  `look_dn`): the way-down rows play once on the same feed clock
  (~0.3 s to settle) and the squat is HELD at its bottom — the
  authored state says so in one row: `WAIT !K_DOWN` — and he stands
  the moment the key is let go (the record's way-up rows belong to
  that release, which in this engine leaves for Idle). A held gesture
  that keeps replaying itself was the user's second report on these
  states ("animation of looking up and looking down is looped",
  2026-11-30, after "…are to slow in relation to lion movement"): a
  repeating wait that returns to frames WITHOUT the thing it waits
  with — the crouch back through standing, the glance back through
  level eyes — the same fault already refused for the Walkman. So:
  one pass, then the hold (`a_held_look_gesture_holds_its_look_instead_of_cycling_it`).
  It is the stance his Down-held blow rises from (`A_LOOKDOWN(4)=
  K_FIRE,K_F1` starts `A_FIGHT_DOWN` from row 4 of these rows), and it
  moves nothing: a direction key with Down held walks, because the state
  has no walk in it. (The squat was INVISIBLE for a while: `lion_sheet_
  name` named the sheet `look_down` while the cook writes `look_dn`, and
  an unknown name falls back to the walk art — a crouching lion was
  DRAWN walking, which is what "squatting not work" was.
  `every_lion_state_names_a_sheet_the_cook_actually_writes` now pins
  every name in that table to a sheet the level actually has.)
cargo run -p ll_game -q -- --spawn "900,688" --steps 72 \
    --script "i0.2,d1.0" --shot squat.png
#   → the crouch in the frame, art and all: template-matching the shot
#     answers frame 1 of `look_dn` at error 0.0/255 (the walk sheet,
#     what it drew before, scores 46.1).
- Palms (`PALMA`) are plain platforms, exactly as the original
  authored them: each placement carries a `1 x,y;x,y` collision line
  (its crown surface), which the cook resolves to world coordinates
  (`PlacedObject::collision`) and the level bakes as one-way terrain
  (`palm_platforms`). ALL authored crowns hold the lion — they are
  the pond route itself (549 rock → 475 → 380 → 320). This is also
  why the lion's full jump has a designed apex of ~113 px: the
  authored crown rises are +95 px, and the physics must clear its
  own level (see `lion` module docs). Palms are NOT climbables
  (the original's `A_PALMA` lion state is an action-button
  interaction, a different mechanic). The sway is edge-triggered:
  real body contact with the art box starts exactly one sway cycle
  (`Gadget::contact`); standing on a crown never re-arms it.
- Physics boxes follow the renderer exactly, mirroring included: a
  flipped frame draws at `pos + anchor - w .. pos + anchor`
  (`frame_box`). The level's palms are mostly the mirrored `palml`
  variant — ignoring the flip leaves their physics one frame-width
  (~94 px) away from the art, and the palms "never react".
- The level's own machinery (the lake, its waterfalls, the boulders on
  its head) is a separate module (`mechanics`) from the gated set pieces
  (`gadgets`): these are the objects whose script says *when to change
  state* instead of *what the lion touches*. ZARIA.01 writes it out:
  `WODA` runs `wod.mov` (`A_RUN` → `A_RUN_AF` at `K_GEN1`, the same
  pool drawn by a second sheet), its three waterfalls are GROUP HEADER
  lines (`ZWODOSPD,992,610,wodospad.grp`) whose members are the column
  (`STRUMIEN`), the crest over its head (`SPLYW`) and the splash at its
  foot (`PIANA`) at offsets from the header — the cook expands ANY
  `<TOKEN>,x,y,<stem>.grp` header and keeps the parameters written after
  the coordinates verbatim (`PlacedObject::group` / `::params`), and the
  game gathers a waterfall by the header that placed it. Each `KAMIEN`
  placement carries one more number — `…,1360,250,1308` — and `A_GO`'s
  exit is literally `A_STAND(x)`: that number is where the boulder is
  authored to stop, and all three land in the three stream columns.
  `A_GO` is `BY_X`, so a boulder is NOT a body in flight: its x is the
  walk law and `CHECK_LN` is the level's rock under its feet — the route
  is the level's own polylines (over the ridges between the falls, into
  the notch in front of one), the roll frames are fed by the distance,
  and a placement's authored y is only where it is DROPPED from, so all
  three wait ON the ground. Standing is authored `SOLID` — the word is
  written on `[A_STAND]` ALONE (`KAMIEN1.MOV`:
  `control=BY_X|CHECK_LN|CHECK_ANI|CHECK_LEW|SOLID`; `[A_STOP]` and
  `[A_GO]` carry none), so a seated
  boulder becomes one-way terrain, at the height of the stone AS DRAWN:
  those sheets pack one stone in eight poses of different sizes
  (`kamien_k1` runs 48..58 px tall), and the top he stands on is the box
  of the frame its `A_STAND` state draws (`Boulder::standing_box`) — not
  the tallest pose of its roll, which left him standing on 6..14 px of
  air above the stone. `SOLID` is not only a surface UNDER him either:
  in the original it pushes a body out of its SIDES as well as holding it
  up (`ll_level.c::FUN_00053ae0` — "SOLID alone displaces B by the
  penetration r horizontally, message {1, r, 0}", and "a push UP (dy < 0)
  is standing on the object"). So the stone that comes to rest also
  presents the two FACES of its body over the band from its drawn top
  down to its feet (`Boulder::side_walls`), put into the terrain in the
  same pass that makes its top ground. A stone standing in front of him
  IS in his way: walking along the top of one toward the next is stopped
  at its face instead of walking through the rock he can see (that was
  the report — "chodil po kamenu a před ním další kámen, tak s ním
  nekolidoval"). Faces start AT the top, so standing on a stone he is not
  inside its own band and walks across it and off its edge. And only the
  seated state carries the word: a waiting stone and a rolling one
  present nothing, exactly as the original's solidity follows the CURRENT
  state. Cutting a fall (a boulder seated across its
  column) and the supply being cut (every fall closed, which answers the
  lake's own edge) are the engine's reading, named as such
  in the module docs; nothing in the shipped data says what answers the
  boulders' `WAIT K_GEN1` — that is the lion using the stick (`X`). The
  press answers ONE stone: the one whose own step the lion stands at,
  within a stick's length and on the side it rolls away from
  (`Boulder::pry_reach`) — the level's three sit on three steps, so one
  station never moves more than the stone it is at. The work itself is
  the level's own animation: `A_KAMIEN`'s 14 rows of the `stone` sheet,
  played once across exactly the ticks the physics give the gesture, the
  stone released at the row its own art stops drawing it.
  The walls that stand in the lion's way are the level's own, not the
  engine's: its LEVELDES says `blokady=zar.blk`, and that block of ETAPY
  carries six records — the world's two faces, one inside the third
  fall's column from 28 px UNDER its crest down to the bank shelf under
  it, and three at the cliff top behind the boulder stations, each
  covering only the band of its own step (which is what makes the cliff
  top a route and not a wall). `ll_cook` copies them verbatim into
  `manifest.walls` and the game adds them to `Terrain` at load — the
  faces of a stone that comes to rest during play join them, same query
  (see `Boulder::side_walls` above). The
  original asks them of every mover's box on every step (`ll_block_hit`
  over the box the frame is DRAWN at; the first record that answers
  telescopes the body flush to its face) and its lion answers `AC_BLOK`
  by walking against it (`A_ZABLOK(x)=AC_BLOK`); stopping at the face is
  that state's settled end, and the walk-in-place pose is not done yet.
  (Named difference: this engine refuses the CROSSING and sets the body
  flush at the face; it does not push out a body that is ALREADY inside
  one, which in the level's own geometry happens only where a lion is
  standing at a station the stone has just rolled out of.)
  A fall
  that runs draws all three of its members moving. Its column is one
  tall strip with NO frames — what the group gives it instead is
  `offset=5`/`speed=6`, whose meaning the shipped data does not say —
  so its water is the strip's OWN pattern run down the column and
  started again, inside the column's own box: never a gap at the head,
  never an overshoot past the pool. The column is built from the strip's
  own chevron repeat (27 px, measured from the art) tiled end to end, so
  the joins carry on in step rather than throwing the chevrons a whole
  repeat out of phase — a 349 px strip is NOT a whole number of those
  repeats (12x27+25), and rotating the strip instead leaves a horizontal
  line running down the fall. Its speed is
  the group's own `speed=6` read as pattern repeats a second (~160
  px/s); the reference footage runs faster, which reads as a torrent on
  screen, so the rate is a tuned value and `--water-speed` sets it from
  the command line. The crest
  and the splash play the row lists they already carry; a closed fall
  draws none of its three. And what the level placed inside
  its water is not there while that water runs — the two `RYBA` in the
  pool and the `PAJAK` at the foot of the falls wait
  (`Supply::lives_in_the_water`) and come out when the supply is cut, and
  so do the two `BAL` balloons that hang in that same water — (1270,460)
  in a fall's column and (990,608) at the near edge of the lake (the user,
  2026-11-30: "baloon below water should appears after water dissapears
  same way like fishes and spider": one predicate and one release for all
  of it, `split_in_the_water` and `lake_answers_what_it_held`).
  That last part is the engine's reading too: no creature script of this
  level waits on a switch.
- Going into the water is the lion's own script, not the level's: seven of
  his states (`A_WALK`, `A_JUMP`, `A_JUMP_S`, `A_PRE_JUMP`, `A_FALL_DOWN`,
  `A_TURN`, `A_DRAP`) all raise `A_WPAD(1)=AC_ONAIR,AC_DRECT` — the ground
  query FAILING and the body inside the level's region box — and the
  reference build's reading of that raiser adds `[asker+0xc6] > 0`: moving
  DOWN. ZARIA.01 writes exactly one such box, `DRECT,988,645;1340,750` in
  `ANI2.DES` (carried verbatim as `manifest.regions`; the shipped set has
  25 region lines and only this one is acted on), so the game offers it to
  the lion like a climbable is, and a level that writes no `DRECT` has no
  water. `A_WPAD` is `seq=wet`, `A_WYJSCIE` is `seq=dry`, and each is
  played once across exactly the ticks its rows give it, at the same ÷4 row
  scale as the climb and the stone gesture (0.5 s, 2.4 s). Both are
  `F=0,0 G=0,0` with their rows under `lock`, so the platformer is simply
  not running in the water: the body holds where the trigger found it,
  nothing is thrown, and each state ends only at its own length
  (`AC_BREAK_NEXT`), the last handing to `A_DRAP` — which is what this
  engine already draws as the ordinary ground state. The pool is roofed by
  its own bank shelf and floored by the stones at x 1115..1183, so a
  falling body only reaches the box where the level has no floor: the near
  side, and past the stones. Two readings, named: the box is tested against
  the MIDDLE of the lion's own body band, because the feet (the anchor the
  ground query and the sprite use) put the box's top at y=645 above the
  stones it must be possible to stand on, topped at 655..662, and the head
  never reaches 645 at all; and the exit's `pos 1020,692` has no ground
  under it — the level's bank line ends at (984,686), 36 px away — so he is
  set down on the nearest authored ground within 40 px, which is where the
  state's own art of hauling himself out puts him. Direction belongs to the
  states: `A_WPAD` writes no direction and keeps the one of the fall,
  `A_WYJSCIE` writes `ldir` and turns him left. One sheet is the exception
  to the way the lion's art is drawn: `dry` (the way out) puts his muzzle
  on the LEFT of its frames while `walk`, `idle`, `jump`, `climb`,
  `look_up`, `stone` and `wet` all put it on the right, so `dry` alone
  flips the other way round — and the `.MOV` row signs are no guide to it,
  since `A_KAMIEN` writes every row negative from a right-facing sheet,
  while `A_WYJSCIE`'s negative rows and `A_WPAD`'s positive ones come from
  sheets facing opposite ways.
- A waterfall that still runs is the SAME water. ZARIA.01 places three
  `wodospad` columns — x 1077..1127, 1175..1225, 1275..1325 — pouring from
  crests at y≈302..312 into that one pool, and its region box begins at the
  pool's bottom: as written, a body that steps off one of those heads falls
  300 px through falling water and is only taken into the water at the end
  of it. So every fall that still runs also offers its own column, from its
  crest down to the surface of the pool it falls into, to the same test —
  the same `AC_ONAIR,AC_DRECT`, the same `A_WPAD` rows, the same
  `A_WYJSCIE` with its `pos` and its turn — and a fall whose stone has been
  planted offers nothing, since nothing is falling there. Two things follow
  and both are named in `lion.rs`. The column's box starts a WHOLE body
  band above its crest. The point a region is tested against is the middle
  of the lion's body, and the level's own ground under its falls is not
  consistent: the first fall's head is AT its crest (both y=312), the
  second's is 2..3 px under it (312 / 314..315) and the third's is 11 px
  under it (302 / 313) — so a box drawn at the crest, or lifted by only
  half a band, takes the lion off one fall and nothing on the other two,
  which catch his feet a whole step before his middle reaches the water. A
  full band is the smallest lift on which no body can reach that ground
  without having entered the water first. And a body taken in there goes DOWN with that column's water,
  at the rate that column's art scrolls, to the pool's surface: the two
  states put no force on the body at all (`F=0,0 G=0,0`, their rows under
  `lock`) and the level never meant them to run in mid-air — its box is
  under the water line. The way out is then the level's own and unchanged.
  What that lift would cost is the level's top walk — a box a whole band
  above a crest would eat every leap across the falls too — so the two
  boxes are asked differently (`Water::region_at`, `Water::column_at`). The
  level's own keeps its states' gate exactly: the ground query failing and
  the body moving down. A column does not, because a column is water and
  not a surface: it takes what DROPS into it — straight down its middle,
  over the lip of its head — and it takes what would REST in it, which is
  the only place in the level where its ground and its falling water are
  the same place. Standing in the water of a fall that runs is not offered;
  the rock BESIDE its water (the head runs 1261..1338, the column only
  1275..1325) is stood on and walked along, and once the stone is planted
  the whole head is. The one body a column leaves alone is one in the arc
  of a jump (`Lion::in_jump`) — that split is the engine's, and the level
  never asks for it: its own region is only the pool, and the one wall it
  puts in a fall's column (`1299,341,118`) starts 28 px below the third
  crest, so at the crest the original walks and jumps across dry water.
  Walking off a head is the way in; a hop goes over it.
- The pickaxe climbs exactly the one rock the level prepares for it. The
  level's ANI2 writes two of its region lines for this and the game reads
  both (`level_chisel`): `KILOF_PL,1760,590;1832,620` at the east bank,
  over the authored platform `1755,626;1814,619`, and `RECT,1820,380;
  1970,410` at the top, over the ledge `1838,371;1925,347`. The original
  raises `A_KILOF` only when the box answers AND its facing verb is
  positive (`rect_class_answer` case 3), and the state's raiser is
  `K_FIRE,AC_KILOF,K_F4` — `K_F4` is the pickaxe, as `K_F3` is the stick
  for `A_KAMIEN`; the same key away from the box is the stone gesture,
  never this. What a pass of the climb is worth is read, not invented
  (`chisel_pass`): the state writes its own row loop (`1,300,GOTO_REL 3`)
  and the pull is written on rows of that loop (`10,300,m 9,-40`) — so
  the span of rows IS a pass and their words ARE its step, up an arm's
  length and a hand's width across. In the manifest these rows are kept
  as `StateTimeline.moves` and `.loops`, verbatim; `A_KILOF` and
  `A_SCIAG` (the rope slide, `m 0,1`) are the only states in any shipped
  level that move their own body. Like the water states it runs `F=0,0
  G=0,0`: no gravity, no walk, no jump, and the `use` sheet is played
  once per pass at the rows' own clock — for this one state that clock
  is the authored ms at a third (`KILOF_ROW_MS_SCALE`, named and
  derived in place: ÷4 reads as a scramble, face value as a crawl;
  1 s a pull, 40 px/s, reads right in the window). ENGINE READING, named in
  `lion.rs`: the loop runs until the body reaches the top of the `RECT`
  — that is the state's own last row, `A_KILOF(25)=AC_RECT,K_GEN1`, at
  this clock for its rows — with one pass's displacement spread across
  the pass rather than jumped at its end, and the exit is the script's
  own next state (`A_JUMP_S(2)=AC_BREAK_NEXT`), the lion's jump; the
  authored climb starts from a hang on the rock's east edge (`A_DRAP` is
  not modelled here), so feet planted on the platform inside the box is
  how this engine asks the same place.
- Draw order is exactly sprite-push order (later = on top): the
  renderer batches per texture but places each texture's batch where
  that sheet FIRST appears in the list. Sorting by texture id
  instead lets any sheet paint over later-pushed art (it put the
  ladder over the climbing lion).
- Numeric tuning (speeds, animation cycles, parallax percentages,
  camera feel) is clean tuned values — the legacy `speed=`/`.MOV`
  durations are kept in the manifest as reference, not chased 1:1.
  Three camera laws are the player's, not tuned numbers. THE PICTURE IS
  FRAMED IN SHARES, NOT WORLD PX: the box he may move in without moving
  the view (`follow::DEAD_ZONE_VIEW`), the lead he walks with
  (`follow::LEAD_VIEW`) and the look shift (`follow::LOOK_VIEW`) are all
  fractions of the PICTURE, because the picture's size in world px is the
  zoom's and `+`/`-` are live keys — a camera written in world px
  re-frames the run the moment the player touches one. Each share is
  written as the share of the 640×360 view it was tuned on, so the px
  value at the opening zoom stays readable in the source, and
  `follow::standing_still_keeps_him_centred` holds the line that a lead
  is a LEAD: nothing is asked of a body that is not travelling.
  When he LOOKS (the `A_LOOKUP`/`A_LOOKDOWN` states), the view shifts
  that way, so the thing being looked at is on screen.
  And the lead he WALKS with is asked of a followed speed, never of one
  tick's sign: `follow::LEAD_FULL_V` is the speed the FULL lead is asked
  at (his own top speed), so half that speed leans the view half
  as far and a shove leans it a little. The `FC` rows of a carrying
  swing pulse his speed forward–stopped–forward several times a second,
  and a lead switched on that pulse moved the view 8 px in a frame, over
  and over — the view shaking on the beat of the machete. The test
  (`follow::a_carrying_blow_does_not_shake_the_view`) measures exactly
  that: the change in the view's step per frame, 8.1 px under the
  switched rule, 0.32 px now against a limit written as 1 % of the lead
  itself, so a wider lead does not rewrite the test.
  And THE ROOM IS AHEAD OF HIM, NOT BEHIND — and asked for CALMLY. Both
  are the user's eye on the same running picture, one day apart
  (2026-11-30). First: "camera seems not enought move in direction of
  moving what resulting bit too much space in the back and not enough in
  the direction of travel". The lead was a tenth of the picture while the
  deadzone put him a whole zone the OTHER side of the point the camera
  follows, so at his top speed he stood 57 % from the edge he came FROM —
  the wider half of the picture was the ground behind him. A quarter of
  the picture puts him at 43 %, running into the wider half (57 % of the
  picture ahead of him). Then, at three times that lead: "now camera
  movement seem be to agresive" — because a lead is not only a framing,
  it is a MOVEMENT, asked for every time he starts, stops or turns. So
  the same paragraph carries a SPEED law now: `follow::LEAD_FOLLOW_RATE`
  is how fast the lead is asked for, and the view is never asked to cross
  more than HALF the picture in one second
  (`follow::the_answer_to_a_turn_is_a_settle_not_a_swoop`). Measured at a
  640-wide view, worst one-frame step on a start or a turn: 10.3 px =
  0.97 pictures/s at the first widened lead — what was called aggressive;
  4.4 px = 0.41 pictures/s now; the camera that was never complained
  about ran 3.3 px = 0.30. The room still arrives: 2.2 s into a run,
  0.8 s after a turn — not instantly, and instant is what the eye called
  aggressive. `follow::running_leaves_the_room_ahead_not_behind` pins the
  framing at his top speed and at half of it, and
  `follow::the_room_ahead_survives_every_zoom` the same asymmetry at 320-,
  640- and 1280-wide views — what does NOT scale is the smoothing's own
  few px of lag, a lag in TIME, which thins the room at a tight zoom and
  can never reverse it.
  The view's own world clamp ends the shift — standing on the floor
  of the level, a look down moves NOTHING (the view already sits on
  the map's bottom edge: "ofc not look below map"), and from that
  same floor a look up still pans, because the aim line is held
  inside the world BEFORE the look is added, not after.
cargo run -p ll_game -q -- --spawn "360,385" --steps 200 \
    --script "i0.5,d1.2" --shot cam-dn.png
#   (same with `i0.5,i0.8` as the control): cross-correlating the two
#   frames answers a 46 px down-pan of the view, exactly the lead a
#   72-frame hold of an 8 Hz smoothing reaches. From the floor at
#   (900,688) the same test with `u1.2` pans 46 px UP, and `d1.2`
#   matches the flat frame at shift 0 (error 0.4/255) — the clamp.
cargo run -p ll_game -q -- --spawn "700,600" --steps 120 --script "w1.0" --shot run-r.png
cargo run -p ll_game -q -- --spawn "1000,600" --steps 120 --script "a1.0" --shot run-l.png
#   one second of running, the same level and lion, cross-correlated frame
#   against frame against the camera from BEFORE this law: the view sits
#   44 px further RIGHT running right and 42 px further LEFT running left,
#   and it is still travelling when the second ends — the rest of the room
#   arrives over the next second, which is the point of the speed law.
#   Held to the end of a run it is there: 43 % from the edge he came
#   from, 57 % of the picture ahead of him.
- Physics AND the row playback run on a fixed 120 Hz step (see "THE
  PICTURE IS A FUNCTION OF THE SIMULATION" below); only the FRAME loop
  runs on the window's clock, and the two are kept apart on purpose, so
  the feel — and the picture — is the same at any frame rate. The
  camera's smoothing is `1 - exp(-rate·dt)`, but it is fed the
  simulation's dt and not the frame's, so the view moves with the world
  it is looking at.
- Physics runs on that fixed 120 Hz step with a render-frame accumulator
  (clamped substeps); ground is the cooked polylines as one-way swept
  surfaces. Jump feel: ~96 px apex at 0.45 s, coyote 12 ticks, jump
  buffer 14 ticks, release-cut tap hop, asymmetric gravity with apex
  hang — tuned targets, verified by unit tests.

# THE PICTURE IS A FUNCTION OF THE SIMULATION, NOT OF THE FRAME RATE
# (`frame`). Forces and collisions run on the fixed 120 Hz step, but
# until now the ROWS — the lion's walk cycle, every animal's, the water
# of a fall, the sparkles, the boulder's roll — advanced by the wall
# clock of the frame loop. Two runs of one `--steps` scenario therefore
# ended on different pictures on a loaded machine, which quietly broke
# the promise `--steps` makes in its own help text, and a hitch or a
# 144 Hz panel changed how the game LOOKS even though the physics was
# identical: the walk tempo with it. The rows now advance by exactly how
# far the physics loop got, counted off `phys_steps` — one multiply of
# the whole count, so a frame of 6 steps and two frames of 3 give the
# identical animation time to the bit.
#
# Two more things rode the FRAME boundary and came off with it, and
# these changed the WORLD, not just its picture: falling out of the
# bottom of the map was answered once per frame, so after the drop the
# lion kept falling a few more steps on a slow frame than on a fast one
# (measured: `--script "w6"` from (300,650) goes below y=700 at the
# same tick every time, was answered at step 149 in one run and 150 in
# the next, and the two ended 0.2 px apart at step 1100); and the loop
# and the exit check each answered "am I done?" their own way, so the
# run stopped ON the scripted end or one step short of it, at the frame
# boundary's choice. A fall is now answered on the tick it happens —
# like the out-of-energy respawn next to it — and ONE `sim_target()`
# number is what the loop stops at and the exit reads
# (`a_scripted_scenario_ends_on_one_exact_step`).
cargo run -p ll_game -q -- --spawn "700,645" --steps 300 --script "i5" \
    --shot anim.png   # and the SAME command pinned to one core while
                      # 16 busy-loops hammer the machine, and nice-19
#   before: different files for those runs (idle, water and the plants
#   had animated at the frame rate of the machine); after: the same
#   sha256 unloaded, pinned and under load (all `fc808e2d…`). And the
#   scenario that was a coin-flip — `--spawn "300,650" --steps 1100
#   --script "w6"`, the pit west of spawn: fall, respawn, walk — is
#   every run / one file at BOTH boundaries now (`ef398bac…` ×4 at
#   1100, `b66bfb6a…` ×4 at 720) where it hashed 3 ways before. This
#   is the check that makes every other `--shot` comparison in this
#   file worth trusting.

## Quality gates

```sh
cargo clippy --workspace --all-targets   # must be warning-free
cargo test --workspace                   # parser pins, cook e2e, GPU round-trips, sim unit tests
```

## Git conventions

Commits use tagged subject lines — `type[area][part...]: subject`.
The type vocabulary follows Conventional Commits (`feat`, `fix`,
`chore`, …); tags each get their own square brackets: area first
(`[lion]`, `[gadgets]`, `[cook]`, `[harness]`, …), deeper tags for
subsystems (`chore[repo][git]: …`), and a level slug as the last
tag when a change is specific to that level
(`feat[gadgets][zaria-01]: …`). Annotated `v0.N` tags mark
window-verified milestones.
Full rules and the vocabulary lists:
[CONTRIBUTING.md](CONTRIBUTING.md). The format is checked by
`.githooks/commit-msg`; after cloning:

```sh
git config core.hooksPath .githooks
```

