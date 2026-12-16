---
type: explanation
---

# Rendering and camera — the picture's shape, the modes, the follow

This page explains why the picture is a static 16:9 letterbox whatever shape the window
has, why a given window shows exactly as much of the level as it does, why the belt
sizes itself the way it does, what the renderer's two special pixel modes (the outline
and the armor lens) are and why they are shaped as they are, how the level's own
parallax data is read, and why the follow camera is measured in shares of the picture.
It is discussion, not procedure. The commands here are real and runnable, but the menu
of runnable recipes is [testing and harness](testing-and-harness.md), and the dated
record of who asked for what and when is [the journal](JOURNAL.md). Each law is stated
once, here.

## The picture's shape — 16:9, static

The picture's shape is the GAME'S, never the window's:

- every frame is drawn into the largest 16:9 rectangle that fits the surface, centered
  in it — `ll_render::aspect_fit` → a `DrawRect`, and the render pass runs inside that
  rectangle (viewport + scissor). The spare margin of the surface is cleared to black
  and nothing is ever stretched; a window that IS 16:9 gets all of it and no bars at
  all. The default window, 1280×720, is exactly this shape, so normally no margin is
  ever drawn;
- **what the player sees depends on the zoom and on nothing else.** The view is the
  REFERENCE picture's px (`VIEW_REF`, 1280×720) over the zoom (`view::view_size`); the
  window's size decides only how big those world px are painted inside the letterbox.
  A fullscreen on a 1920×1200 panel frames the picture at 1920×1080 and draws the very
  same 640×360 world px at 3× — never more of the level. (The first cut of this law
  divided the RECTANGLE's px by the zoom, and a fullscreen then showed the whole level
  "at once", which is the wrong thing. That accident survives below, as an option.);
- `--window` and a dragged side therefore never move the camera, and `--shot` writes
  the same 640×360 picture at any window size. `--window W,H` exists precisely so the
  shape law can be checked from one command; with `--shot` it then writes the whole
  window, margin included — that margin is what such a check is about;
- the title card, the black-screen deflation of a lost life and the chapter films go
  through the same rectangle, so no part of the game can be stretched by the shape of a
  monitor. The world, a title card, a chapter film and a captured window all ask one
  entry point, `view::frame_for`, so they can never disagree about it;
- winit 0.30 has no aspect-ratio constraint on a window, so the letterbox is the only
  way to hold the shape — the window is still free to be any shape. `F11` frames the
  game fullscreen to check it.

### The whole level at once is an option, not the default

`--world-view` frames the level itself: the camera shows the level's whole rectangle and
cannot move past it, and that rectangle is fitted into the surface AT THE LEVEL'S
PROPORTIONS (ZARIA.01 is 2240×700, 3.2:1), centered, with the margin taking the
difference. Nothing is stretched and no 16:9 box is imposed on the level; on a normal
16:9 or 16:10 panel the level fills the width and black bands sit above and below it.
The HUD rides the level's rectangle, so it stays in its corners. `+`/`-` idle in this
mode: the frame IS the level. It is a run parameter, never the default.

In code this is one branch: `view::camera_view` hands the world's own rect to the camera
as the view, and the follow camera's clamp centers any axis the view covers whole — so
the level sits in the middle of its frame and nothing moves. This is what a fullscreen
did BY ACCIDENT before the picture got its own shape, and it survived because the user
asked to keep it as a choice, not as the default (the dated ask is in the journal).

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

### A whole-world picture is ONE image, whatever the card

`--shot` draws the level as one texture, one pass, one PNG. A device's 2D-texture
ceiling — Vulkan's `maxImageDimension2D`: 16 384 px on an AMD card, 32 768 on an
NVIDIA one; hardware numbers the driver only reports — is therefore no reason a
28 880 px RAN.01 rest shot must wait for one vendor: `ll_game::harness` asks the
renderer for the device's own number (`Renderer::max_texture_side`) and draws the
picture as tiles within it, moving the camera to each tile and stitching the pieces
on the CPU. The pixels cannot move: the draw path computes every vertex as
`dst − camera.left` and sends every sprite to every pass, so a world under the
ceiling is exactly one tile — the same single pass, byte for byte, as ever — and
where it is not, the tile's arithmetic differs from the whole pass only by an
exact-integer shift, the source pixels and blend order are untouched, and the GPU
clips each pass at its own viewport. The identity is pinned, not argued:
`ll_render/tests/offscreen.rs::a_tiled_picture_is_the_same_picture` compares a
multi-tile stitch against the one-pass buffer byte for byte (2026-12-12).

### The interface scales with the picture, at half its authored share

The belt is authored for the original's whole 320×200 screen; at the playing zooms that
filled about a third of the picture. So `present::hud_sprites` measures the belt against
HALF that screen — the default `config::DEFAULT_HUD_SCALE = 0.5`, overridable by the
config file's `hud_scale`. The head, the lives digits and the corner slot keep their
authored shape, order and distance from the picture's corners, at half the share of the
picture — the same at any window size and any zoom — and at zoom 2 they are exactly the
size the original drew them. Like the original, the interface belongs to the SCREEN, not
to the world: it scales with the picture and hangs at its authored distance from the
picture's corners, and under `--world-view` it rides the level's rectangle instead — so
it stays in its corners there too.

## Draw order is exactly sprite-push order

Later means on top. The renderer batches per texture but places each texture's batch
where that sheet FIRST appears in the pushed list. Sorting by texture id instead lets
any sheet paint over later-pushed art — it put the ladder over the climbing lion.
There is no z-order to fight: the game owns the picture through the order it pushes
sprites in.

One level's own records put one of its planes in front of its actors rather than behind
them; that is a record reading, not a layer of z-order, and it is
§THE NEAR PLAN IS THE FOREGROUND PLANE.

## Three modes: the outline, the lens, and the light over the picture

Everything the game draws goes through one instanced sprite batcher — one pipeline, one
uniform, one bind group layout, every sprite one GPU instance, batched per texture. Two
states ask for more than their own pixels, and each is shaped so that everything else
pays nothing for it.

### Invisibility is a render rule: `SpriteMode::Outline`

The original's power-ups are PROPS with their own art, placed by the level that can
offer them: KARA.07 places `KMASKA` (`MASKA.MOV`: `A_IDLE` is one frame of
`seq=maska`, and the pixels are `MASKA.SEQ`, 0x7d1d, in the CD's KARA.07 block) — that
is the "Predator's armor… mainly because of the graphic effect" of the book: a mask.
KADMAR.07 places `SMIGLO`, the propeller. ZARIA.01 places neither: its `ANI2.DES`
carries no power-up prop, and the only effect-like art on this level is the `GWIAZDKI`
star set it hangs at its two tool pickups (four placements, sheet `gwiazdki_zaria`,
already cooked). So there is no authored sprite here to hang on the armor or the
invisibility; and what the book says of the invisible lion — "completely invisible
except for the character's outline" — is a RENDER rule, not a picture. So it is run as
one.

The law: `Powers::lion_mode` asks for `ll_render::SpriteMode::Outline`. A pixel of the
body is kept only where one of its four neighbours is transparent, and every other body
pixel is dropped. The figure goes, its edge stays, and it stays in the character's OWN
colours — no outline colour is invented because none is authored anywhere.

It is one more instance attribute and a branch-free fragment, not a second pass: the
draw order, the batching and every ordinary sprite are untouched — a normal sprite
multiplies its alpha by exactly 1.0.

```sh
cargo run -p ll_game -q -- --under invisibility --spawn "700,645" \
    --script "i0.4" --shot lion-outline.png
#   → compared pixel by pixel with the same run without `--under` — the
#     world is identical either way, so only his art can differ: his body
#     is 36×56 px, 777 px of it are gone, and the 225 px that stand are
#     exactly the ring around that region, every one of them bordering
#     the gone interior, in his own border colours ((38,19,6),
#     (255,128,0)). Nothing else in the frame changed.
```

Run past the clock — `--script "i8.5"` instead of `i0.4` — the log says "invisibility
is off the lion now", and the picture that ends that run is pixel-for-pixel the picture
of a run that never had the effect: 0 of the frame's 640×360 pixels differ. The
comparison can be trusted because the offscreen scene and readback format is raw RGBA
bytes, no sRGB transform (`OFFSCREEN_FORMAT`): cooked palette values survive
byte-for-byte through the pipeline.

### The armor is worn as a lens, not a mark

The book says the armor is "seen… mainly because of the graphic effect", this level
places none of the original's power-up props (`KMASKA`, `SMIGLO`), and this engine's
first answer — an even ring of the level's own `GWIAZDKI` sparkles round the body — was
refused: the mark must read as a LENS, the background behind him staying visible but
distorted, stretched and shifted along the body's edges.

The law: while the armor runs, the lion is NOT drawn among the world at all. His
frame's ALPHA becomes a silhouette through which the already-drawn world shows, and
along the shape's edge that world is pulled inward — sampled from deeper inside the
silhouette, so it reads stretched along the outline. Past the band the middle of him
shows the background EXACTLY itself, and outside the silhouette the frame is
byte-for-byte the ordinary picture. The figure keeps everything else about him: the same
rows, the same frame, the same place, the same mirror.

This is the engine's first two-pass render: `ll_render::Renderer::draw_with_lens` draws
the world into an offscreen scene, then one fullscreen triangle (`lens.wgsl`) re-writes
the target through the figure. A `Lens` carries the figure exactly as any sprite places
it — source rectangle and world rectangle, a negative width mirroring the lens with it
— and the mask's own pixels are never drawn: its frame's alpha IS the shape, and its
rectangle is where the lens reaches.

ENGINE KNOBS, settled by eye against the running screen and stated here because no level
writes them: the pull is 4 px and the band 12 px (`ARMOR_BEND_PX`, `ARMOR_BAND_PX`);
the same frame was compared at pulls of 2, 8, 12 and 16 px, and 4 was chosen.

```sh
cargo run -p ll_game -q -- --under armor --spawn "700,645" \
    --script "i0.4" --shot lens.png
#   → compared pixel by pixel with the same run wearing nothing: every
#     pixel outside his frame's alpha is identical (0 of them differ),
#     and inside it 1035 px are — the shape of him itself (his body
#     spans x 299..336, y 251..308 in that picture, and every differing
#     pixel falls in exactly that box), the rock behind now showing
#     where his body was, its edge rows pulled in along the outline.
```

`ll_render`'s own tests draw the same law on a world that names its own pixels —
outside unchanged, the middle showing the world itself, one pixel in from the edge
showing the world from six px deeper
(`the_lens_shows_the_world_through_the_shape_and_bends_it_at_the_edge`) — and pin the
lens to the PICTURE, not the surface: at a window of another shape it stands at the
letterboxed picture's own scale (`the_lens_stands_in_the_letterboxed_picture_not_the_surface`),
which is what the square-window run under "The picture's shape" measures on the real
level.

### The storm lights the whole picture: `SpriteMode::Lit`

A level's lightning is one of its own records, and its bolt is a 45×36 px picture
hung at the top of the world. What the word asked for is bigger than that: "should
be flash effect on whole screen", and when asked what a flash effect is, "brightes
of screen should be increase for lighting appears" (2026-12-10). The level drew no
whole-screen light — there is no such frame in any bundle — so the light is drawn
from no art: `assets::load` uploads one white pixel (`LevelAssets::light_px`) and
`present::the_storms_light` lays it across the camera's view.

The law: a `Lit(strength)` sprite keeps its own pixels at `strength` of their
alpha. It is one more instance attribute and one multiplication in the fragment —
`attrs.y`, which every other sprite carries as exactly 1.0 — so the draw order, the
batching and every ordinary picture in the game are untouched, exactly as with
`Outline`. The strength is the storm's: full at the strike, out at the end of the
record's own flash (`level_build::Lightning::the_strikes_length_seconds` — the row
durations of the states that draw ink), and the wash goes over the level's art and
under the interface, because a bolt brightens the sky and never the HUD that counts
the lion's lives. Pinned in `ll_render` by
`a_lit_sprite_raises_the_picture_by_the_strength_it_is_given`: nothing at 0.0, half
way up at 0.5, white at 1.0, and a `Normal` sprite undimmed.

```sh
# the same step with the storm and without it. `--tune` is the door the
# property table already has; the cadence is forced to one second here so
# the frame under the lens is known to be inside a flash, and `1000` means
# no bolt arrives within the run. `<sky-route>` is the `ran-01-sky` script
# written out by scripts/recipes/ran-01.sh. Measured on the shipped level
# (ran-01, `--seed 0`, 640×360):
cargo run -p ll_game -q -- --level ran-01 --seed 0 --mute --steps 1212 \
    --tune storm_gap_seconds=1.0 --tune storm_gap_rand_seconds=0.0 \
    --script "<sky-route>" --shot at-the-bolt.png
cargo run -p ll_game -q -- --level ran-01 --seed 0 --mute --steps 1250 \
    --tune storm_gap_seconds=1000 --tune storm_gap_rand_seconds=0.0 \
    --script "<sky-route>" --shot never-a-bolt.png
#   → 229 534 of the frame's 230 400 pixels differ, 149 814 of them
#     brighter; the frame's mean luminance goes from 103.5 to 128.9 at that
#     step, and on a step-by-step sweep of one bolt's flash it reads 107 →
#     183 → 170 → 162 → 157 → 141 → 129 → 103 and back to the level's own
#     picture — the record's 400 ms, fading the way its rows fade. The peak
#     of the first frame is between the samples: `--steps` renders after the
#     frame's physics, and the frame clock is wall-clock (scripts/golden.sh
#     says why an end-shot is not a pin).
```

## BACKDROP / PARALLAX — the depth drift is the level's own data

The depth is not tuned by this engine; it is the level's data, carried verbatim.
ZARIA.01's LEVELDES block says `tlo=plan3.pcx,plan2.pcm,plan1.pcm` and
`speed=39,40;85,66;100,100` — one x,y percent pair per plan — and the cook keeps it as
`manifest.layers[].scroll`. So the far plan crawls at 39% sideways / 40% up, the mid
plan drifts at 85%/66%, and the main backdrop is pinned to the world: the plans slide
against each other AND against the player, in every direction the camera goes
(`backdrop_anchor` scales the camera position by `1.0 − the authored speed` on each
axis).

A plan keeps its authored ground-line alignment but never uncovers the top of the view:
the far plan is 475 px of a 700 px world, and the vertical anchor keeps it
bottom-aligned — the LP shows its own sky band up top, never a void and never a
repeated band. (That bottom-alignment is this engine's choice; the object coordinates
below belong to the level's world, not to the plan image.)

THE ROOM RULE — a plan the level drew as tall as its own world, or taller, stands its
PICTURE on the world's floor: that picture takes no vertical drift (2026-12-13, the
owner at the window: "seem be to high, looks like that texture is above ground, is
visible empty space below"). The room for a vertical drift is the difference between the
two heights, and for such a plan the difference is none: any vertical motion at all
lifts the ground the level painted off the ground a body stands on. ENA.03 is where this
bites —
`tlo=plan3.pcx,plan2a.pcm,plan1a.pcm` with `speed=59,59;100,100;130,130`, and
`plan1a.pcm` is 6 720×700 of picture standing in the 7 500×574 world the level's own
records state: 126 px more picture than there is world, and it is the only picture in
this level that paints a seabed. At the default launch a 1280×720 view is 640×360 world
px, so the view can stand 214 px above the map's floor; the 130% on the vertical axis
lifted that plan up to 64 px off the floor — 0.3 × 214 — and the level's ground line
stood bare under its own painted seabed. So `present::backdrop_anchor` asks the plan's
height of the world's height first: no room pins it at `world_height − its height`, at
every camera; wherever the level leaves room, the authored percent runs exactly as the
two paragraphs above describe. CITED, NOT DROPPED: the 130 on the vertical axis is the
level's own number and nothing here deletes it — its whole sideways half still runs, it
is the number that makes this level's chain-hung anchors drift at all
(`combat::answer_the_chain_hung_anchors`), and what a level with no vertical room
cannot buy with it is a lift of its own ground.

THE RULE STOPS AT THE PLAN'S PICTURE. What a level PLACES on a plan is not the plan:
its coordinates belong to the level's world, and `plane_shift` adds the authored percent
on both axes, at every plan and every camera, exactly as before. Pinning the two
together was tried and measured on 2026-12-13, because the paragraph above asks whether
a body should meet an anchor where its plan now stands: it moves that anchor's metal
into the lane this level's routes swim — `ena-03-gaps`, `ena-03-ride` and
`ena-03-corridor` each pay 30 to the (1 580,50) anchor at (1 283,288), the lion is out
of energy twice, and no route of this level reaches its mount at all. No record asks
for that and the word was about a texture, so the drift stands; the cost of keeping them
apart is that the chain-hung pictures of ENA.03 drift up to 64 px against a near plan
that now stands still, which is the authored percent doing what it says.

Where this rule changes any picture: ENA.03's near plan, and the full-height plans of
RAN.01 (`speed=40,80;70,70;100,100` over a 28 880×400 world) lose at most 12 px of a
vertical drift that had nowhere to go — 0.3 × the 40 px of camera travel that world
has. KARA.07 and LONA.05 author 100 on that axis and change not at all. No accepted log
or picture moved: the `--shot` path runs a camera at the top of the map, where the
drift this rule retires is zero.

```sh
cargo run -q -p ll_game -- --level ena-03   # at the window: the seabed ends at the bottom of the view, never a band of empty water under it
```

```sh
cargo run -p ll_game -q -- --spawn "100,640" --script "i0.2" --shot left.png
cargo run -p ll_game -q -- --spawn "2100,640" --script "i0.2" --shot right.png
#   compare the two: the plans have slid against the ground line.
```

### The same plans carry some of the level's own objects

The level says which objects ride a plan in `plany=` — one `|`-separated spec per `tlo`
plan, read as a program where the k-th `A` names the k-th cell of each placement key
and the cell rides the plan that `A` sits on. ZARIA.01 writes `plany=T|TA|TALAB` over
`animacje=ani3.des,ani2.des,ani1.des`, so `ANI3.DES` — the two background animals, the
spider web at (1280,390) and the snake at (1613,415) — rides plan2, the mid plan, and
every other cell (the ladders, the ropes, the crown, the balloons, the coconuts, the
boards) rides plan1, the 100,100 plan that IS the world. The cook keeps that as
`manifest.objects[].plane`; the engine draws a plan's objects with the plan, at the
level's own drift law (`plane_shift`): an object at x on an 85% plan stands at
`x - 0.85·camera` on screen, which is the measure the reference build reads for that
snake. Read as raw world coordinates it hung in mid-air above the rhino, which is what
it is not: it is a coil in the background jungle, and it drifts. A placement the level
never put on a moving plane — or put on a plane that moves at the world's own pace —
stays exactly where it was placed.

```sh
cargo run -p ll_game -q -- --spawn "1700,640" --script "i0.2" --shot snake.png
#   the snake is at the right edge, in the mid plan's leaves, and it
#   walks leftwards out of the picture as the camera goes right.
```

### THE NEAR PLAN IS THE FOREGROUND PLANE

A plan's `speed=` percent has three readings, and this engine already used two of them:
under 100 the plan slides slower than the world and stands behind what the world holds;
at 100 it moves with the world and IS the world (`rides_a_plane`, and the paragraph
above). The third case is the one ENA.03 writes, and it has a plain meaning — over 100
the plan slides past the world FASTER than the world does, which in a parallax picture
is what nearer than the world is. **So a plan whose own `speed=` is over 100 on either
axis is the picture's front plane: it paints after every animal, prop and the lion
himself, and together with the placements the level hung on it**
(`present::is_the_foreground_plane`,
`present::planes_of`, and the passes `Game::backdrop_sprites` / `Game::foreground_sprites`;
the windowless still runs the same answer — `harness::shot_planes`, `shot_placements` —
because a picture anchor is a picture of the game, not a second drawing of it). A plane's
picture stays ONE picture: its art, then what `plany=` puts on it. (2026-12-15, the owner,
at his own X of the composed view: *"that texture should be foreground, currently other
elements overlap it"* — the file in his picture was `assets_cooked/ena-03/layers/plan1a.png`.)

THE SCOPE IS THE RECORD'S NUMBER, NOT THE LEVEL'S NAME. Measured across the staged
bundles the day this was written: ENA.03 authors `speed=59,59;100,100;130,130` and its
`plan1a` at (130,130) is the only plan over 100; RAN.01 writes (40,80) (70,70) (100,100),
ZARIA.01 (39,40) (85,66) (100,100) and ZARIA.02 (39,40) (70,66) (100,100) — nine plans,
none over 100, so their pictures cannot move under this law and did not. The other scoping
that was measured first — *the last plan in the `tlo=` list is the front one* — is refused:
all four bundles list a last plan, and three of them list it AT the world's pace, so that
rule repaints ZARIA.01's and RAN.01's main backdrop over their own actors for a word only
ENA.03 spoke. Pinned by `only_the_plan_whose_own_speed_is_over_100_is_the_pictures_front_plane`.

IT IS THE PLAN, NOT A BAND OF IT. `plan1a` is 6 720×700 with 550 334 px of ink — 11.7%
of the sheet, and the sheet is one picture the engine draws as one sprite, so there is no
front band to select without a second baked layer no record names. Where that ink lies:
48.5% of it in the bottom 70 rows of the sheet (world y 504..573, the seabed strip the
plan paints), 14.8% in the band above that, and 375 071 px — 68.2% of the whole — inside
the lion's lane, world y 400..573; along that lane the strip touches 6 664 of the sheet's
6 720 columns. Above the plan's highest wall top (y=112) lie 25 436 px, 4.6% — twigs and
the ship's hull that stands off the top of the world.

WHAT THE ORDER COST, MEASURED AT THE ACCEPTED STILL (`ena-03-rest`, the whole 7 500×574
extent, before and after, compared pixel by pixel and attributed through the cooked records):

- before: 35 250 px of that plan's picture were painted over by other elements — 3.3% of
  the plan's ink the frame shows (6.6% of the first tile). Whose pictures those pixels sit
  under, read off the cooked records' own frame rectangles. (A pixel inside two rectangles is
  counted in both, so these sums come to more than 35 250; claiming each pixel once, by the
  first rectangle that holds it, gives 26 973 of them to the mid plan's placements.) Under a
  placement that rides the 100,100 mid plan: `ANIBACK` 22 510, `RBLOK` 1 701, `RYBKA` 687,
  `KRAB` 603, `KOLC` 603, `SURPRISE` 294, `ANITAB` 264, `PERLOPL` 231, `BAL` 219, `KORONA`
  185, `PIRANIA` 171, `KONIK` 92, `GWIAZDKI` 36. Under one of the near plan's OWN
  placements: `PLANT` 5 107, `GLAZ` 2 537, `ANIBACK` 630, `OLEJ` 1 — the covering this law
  keeps, 5 029 px of it after the reorder; the difference is where the mid plan's art had
  been standing between the two.
- after: 5 029 px remain covered, and **every one of them lies inside the picture of a
  placement the level hangs on that same plan** (checked against the 32 placements' own
  frame rectangles: 0 outside). The two anchor pictures differ by 31 819 px — 0.74% of
  the still — from world x 170 to 5 001.
- the 32 riders that come with the plan, as their records name them: the wall (`SKALA`,
  1 896,704) and its target (`SKALA_A`, 1 815,521), the głaz under it (1 880,703), four
  `PLANT`s, eight `ANIBACK`s, the oil film (1 620,2), the two chain-hung anchors
  (`KOTWICA`, 1 580,50 and 1 400,50) and the dripping ceiling with the drops it was
  handed (`KROPLA`×7 at y 30..45, `KROPLAS`×7). Pinned by
  `the_placements_that_come_with_the_front_plane_are_the_ones_hung_on_it`. **Paint only:**
  those bodies keep their boxes, their rows and their prices exactly where they were —
  `ena-03-wall` still pays its `rblok` at (1 620,210), the anchors and the drops still
  price the lion, and `accept.sh record ena-03` moved not one line of the nine logs, only
  the two picture hashes.

IS THE LION EVER BEHIND THEM? Yes, and that is the ask: measured along the level's one
ground polyline ((1,560) to (7 500,570)), the near plan paints some part of a 65×56 body
box standing on it at **every** one of 336 sampled columns — a mean of 52.8% of the box,
half of it or more at 184 columns, all of it at the plant clusters near x 1 040, 2 600,
5 120 and 6 360. At the level's own spawn (100,500) 38.9% of that box overlaps near ink,
yet in the accepted still not one pixel of the lion's own art changed. Read in the composed
frame itself (`--spawn`, `--steps 40`, `--shot`, then counted against the plan's own sheet):
stood at (2 600,563) — the urchin cluster — **3 705 of the 3 705 px** of his body box show
the plan's art: he is wholly behind the plants there. Stood at (600,558) it is 980 px (26%
of the box) and at the level's own spawn (100,500) 1 466 px (40%). Whether that reads as
depth or as losing the player is his at the window, not a decision this engine may make from
a number; `ena-03`'s recipe carries the question with these numbers.

```sh
cargo run -q -p ll_game -- --level ena-03 --spawn 2600,563 --steps 40 --shot coral.png
#   the lion stands behind the near urchins: his whole body box is the plan's own art
```

```sh
./scripts/accept.sh check ena-03    # the nine logs unchanged; ena-03-rest / -animals-off carry the new hashes
cargo test -p ll_game --lib         # the two scope pins above
```

### A MACHINE ON A PLAN PAINTS THE STATE ITS MACHINE REACHED

A plan's own pictures are its art and the placements its `plany=` hangs on it
(`rides_a_plane`), and a placement this engine runs as a machine draws **the state its
machine reached** — `Gadget::current_frame` and `Gadget::state_index`, the one read
`placement_sprites` makes for every machine that does NOT ride a plan. There is no second
draw path. This is the other half of the set piece's picture (the owner's list of
2026-12-15, his wall element: *"…it should move further with each shot, and eventually the
entire structure should collapse"*): ENA.03 hangs its wall `SKALA` and its mark `SKALA_A`
on `plan1a`, and since §THE NEAR PLAN IS THE FOREGROUND PLANE that plan's riders paint in
the plane pass. That pass asked the generic placed-object animator, and
`level_build::object_animator` refuses a machine-owned placement (it answers only
`Owner::Crown` and `Owner::Plain`), so `the_plane_pictures_frame` had no animator to ask and
fell back to the authored first row. **The state machine walked and the frame never moved.**
Measured at the controls the day the read was fixed (`--no-creatures`, three bolts at the
mark from foot line 500, the route `scripts/recipes/ena-03.sh` now keeps as
`ena-03-wall-down`): the log ran the wall's chain `A_RUN → A_DESTROY → A_IDLE` and the
picture still carried **2 001 of 2 017** sampled ink px of the standing wall's first frame
and **9 of 501** of the rubble's. At the same probe after the read: **487 of 501** carry the
rubble's row and 403 of 2 017 the standing one — the collapse reaches the picture.

ITS BOUNDARY, MEASURED OVER EVERY STAGED LEVEL. A placement on a plan that moves at the
world's own pace does not ride it (`rides_a_plane`), and RAN.01, ZARIA.01 and ZARIA.02 hang
every machine they claim on exactly that plan — their `plan1` at `speed=100,100` (3, 29 and
38 claimed placements) — so they are drawn by the placement pass, as they have always been.
The only claimed machines on a drifting plan in this repository are those two ENA.03
placements; `present::tests::only_the_set_pieces_of_a_wall_ride_a_drifting_plan` pins that
census at the manifests, and `./scripts/accept.sh check` moved not one line of any other
level's logs or pictures.

### THE MARK ON A PICTURE PAINTS AFTER THE PICTURE IT IS ON

The set piece's mark is drawn **on** its wall: the two cooked sheets carry the same colour at
every one of the **3 119 px** where their ink overlaps. So the mark's own picture — the flash
its `A_RUN1` rows spell, the frames its `A_MOVE*` states name — is invisible under the wall's
art, and that, not a blend mode or a colour key, is what the owner saw as
*"currently the object is transparent"* (same list). Checked as he asked
(whether `present`'s blend or an ink-thin dark sheet keyed away was eating it): the mark **is**
drawn, and painted over. Counted over the whole mark box: 3 119 px where both sheets have ink
and the two sheets agree at every one of them, and at the **80 px** where they disagree the
accepted frame carried the wall's colour at all 80 and the mark's at none. `present::plane_paint_order`
answers: within one plan, a wall's marked target is pushed after every other picture of it.
`sort_by_key` is stable, so the level's own order among everything else on the plan is
untouched, and the scope is the family, not the level — `is_wall_target` is `SKALA_A`, which
no staged level but ENA.03 places. After the fix the same probe carries **800 of 800**
sampled px of the mark's own ink, where 33 of them had carried the wall's colour.
`present::tests::the_mark_on_a_walls_picture_paints_after_the_wall` pins both halves: the
mark last on the plan it hangs on, and every other plan in the repository at the manifest's
own order. What that makes visible at the controls — the mark's own flash rows, and the
chain that pauses and restarts with each bolt — is the set piece's own law at
[engine conventions](engine-conventions.md) §THE WALL STANDS THE FACES ITS STATES WRITE.

```sh
./scripts/accept.sh check ena-03   # the set piece's own anchor is `ena-03-wall-down`
cargo test -p ll_game --lib        # the two scope pins above
```

### `--no-bg` is the test view

`--no-bg` drops the backdrop layers AND the painted scenery placed as objects
(`PICT`/`ANIBACK`/`ANITAB` — including the `pict_plan*` backdrop pieces and the
`pict_lisc0` leaf clusters); the ground draws as SOLID lines; and what is left is
exactly the interactive level: palms and their crowns, water, ladders, ropes, the
catapult, fruit, tools, creatures and the lion. `B` toggles it live. `G` shows the
collision silhouette lines over the painted level.

```sh
cargo run -p ll_game -q -- --spawn "100,640" --script "i0.2" --no-bg --shot out.png
```

## The camera — framed in shares of the picture

Numeric tuning in this engine is clean tuned values (see
[engine conventions](engine-conventions.md)). The three camera laws here are the
player's, not tuned numbers: what the eye asked for, and when, is
[journal](JOURNAL.md)'s; this section carries each law, its constants, and the bounds
its tests hold. The commands that measured the bounds are recipes in
[testing and harness](testing-and-harness.md).

### The picture is framed in shares, not world px

The box he may move in without moving the view (`follow::DEAD_ZONE_VIEW`,
`100.0/640.0` of the picture's width), the lead he walks with (`follow::LEAD_VIEW`, a
quarter of the picture's width) and the look shift (`follow::LOOK_VIEW`, `70.0/360.0`
of the picture's HEIGHT) are all fractions of the PICTURE, because the picture's size in
world px is the zoom's and `+`/`-` are live keys — a camera written in world px
re-frames the run the moment the player touches one, and the framing the eye asked for
would drift with it. Each share is written as the share of the 640×360 view it was
tuned on (the 2× opening zoom), so the px value at that zoom stays readable in the
source.

Each share keeps its own restraint:

- a lead is a LEAD: nothing is asked of a body that is not travelling —
  `follow::standing_still_keeps_him_centred` holds that line;
- when he LOOKS (the `A_LOOKUP`/`A_LOOKDOWN` states), the view shifts that way, so the
  thing being looked at is on screen;
- the deadzone works the other way: the focus moves only by the overflow beyond the
  box, so a walk inside the box costs no view at all.

### The lead is asked of a followed speed, never of one tick's sign

`follow::LEAD_FULL_V` is the speed the FULL lead is asked at — his own top speed,
`lion::RUN_SPEED` — so half that speed leans the view half as far and a shove leans it
a little. A raw sign does neither. The `FC` rows of a carrying swing pulse his speed
forward–stopped–forward several times a second, and a lead switched on that pulse moved
the view 8 px in a frame, over and over — the view shaking on the beat of the machete.
The test `follow::a_carrying_blow_does_not_shake_the_view` measures exactly that: the
change in the view's step per frame, 8.1 px under the switched rule and 0.32 px under
the followed-speed rule, against a limit written as 1 % of the lead itself — so a wider
lead does not rewrite the test.

### The room is ahead of him, not behind — and asked for calmly

The framing half: a quarter of the picture of lead puts him, at his top speed, at 43 %
from the edge he came from, running INTO the wider half — 57 % of the picture ahead of
him. Before the law, the lead was a tenth of the picture while the deadzone put him a
whole zone the OTHER side of the point the camera follows, so at his top speed he stood
57 % from the edge he came from: the wider half of the picture was the ground behind
him.

The speed half: a lead is not only a framing, it is a MOVEMENT, asked for every time he
starts, stops or turns. `follow::LEAD_FOLLOW_RATE` (`1.2`/s, deliberately slower than
the view's own exponential smoothing, `follow::SMOOTH_RATE`) is how fast the lead is
asked for: the pulse of one swing is smoothed away, and a lead asked faster than this is
not a framing but a sweep — at `3.0`/s the widened room swept the view across a whole
picture in one second. The bound: the view is never asked to cross more than HALF the
picture in one second, pinned by `follow::the_answer_to_a_turn_is_a_settle_not_a_swoop`.
Measured at a 640-wide view, worst one-frame step on a start or a turn: the camera that
was never complained about ran 3.3 px = 0.30 pictures/s; the first widened lead reached
10.3 px = 0.97 pictures/s, the number called aggressive; now 4.4 px = 0.41 pictures/s.
The room still arrives: 2.2 s into a run, 0.8 s after a turn — not instantly, and
instant is what the eye called aggressive.

The framing is pinned at his top speed and at half of it (`follow::running_leaves_the_room_ahead_not_behind`)
and the same asymmetry at 320-, 640- and 1280-wide views
(`follow::the_room_ahead_survives_every_zoom`). What does NOT scale is the smoothing's
own few px of lag — a lag in TIME, which thins the room at a tight zoom and can never
reverse it.

### The view's world clamp ends every shift

The clamp is the last word, not the look or the lead: standing on the floor of the
level, a look down moves NOTHING — the view already sits on the map's bottom edge — and
from that same floor a look up still pans, because the aim line is held inside the world
BEFORE the look is added, not after. Asked the other way round, a look up at the floor
of a shallow world would be swallowed whole by the clamp. The 46 px look-pan is
unchanged by the lead law: the look was never the problem. And nothing here touches the
world clamp itself: the room ahead ends at the map, and `--world-view` still frames the
whole level without moving at all.

### While the level drives a ride, the level owns the pace

One case takes the horizontal axis away from the followed path entirely.
On a ride the LEVEL opened (RAN.01's sky, opened at its own load), the
game says the camera the ride's own record states — `Lion::ride_drive`
answers `(the pace that record caps its drive state at, where the ride
stands in the picture while the level is the one holding it — a share of
the view's width, or `None` when the level only drives the pace)` and
`follow::FollowCam::set_levels_drive`
holds it for the frame. The view then advances that far every tick and
nothing more from the target: the deadzone, the lead and the smoothing
are not asked for that axis at all. Asking them was tried first and it
is a loop, not a framing: the lead is an answer to the followed body's
speed, and the caller carries a ride that falls behind, so the carried
ride paces the lead and the led view moves the ride — on the level the
picture's pace came out of the balloon's own speed and its lead offset,
and the picture slowed or stopped exactly when the ride did. (The user,
2026-12-07: "camera should move forward in own pace and meantime should
be possible move baloon independly, and ballon moving shouldnt have
influence on camera moving".)

The rest of that word is the arithmetic of the two edges, both stated as a
share of the picture. While the LEVEL drives a ride, the frame advances at
the drive's own pace and the ride is kept from passing the picture's LEFT
EDGE — `world` sets his centre at `FollowCam::ride_back_line` (the left
edge plus `RIDE_BACK_EDGE_VIEW`, default 30/640), so parking a balloon at
that edge cannot stall the view, it is carried, and the 30 px that are
left are the player's own back key (the user, 2026-12-08: "control should
give possibility move forward and back (still with auto move camera)";
held at the other line below, the same key measured worth 0 px). The
other line is `FollowCam::ride_carry_line` (the left edge plus
`ride_carry_view`, default 120/640): the line the view comes to when the
LEVEL is the one holding the ride — a drive asked and answered with no
forward speed is a ride against a face of its own painted ground, and
there the view comes to him, goes no further, and nobody is pushed through
the rock. A ride that
outruns the pace is followed, but only past the deadzone every other
target is held inside, and the view is never pulled backwards for a ride.
A RIDE THE ENGINE HOLDS IS STOOD AT THE MIDDLE OF ITS PICTURE (the owner,
2026-12-16, at ENA.03's seahorse: "camera should be centred on seahorse
after run animation, and should first be centrized fluently during of
mounting animation"). The drive says where it stands, per drive: the mount
ride answers `MOUNT_RIDE_CARRY_VIEW`, default 0.5, and the same smoothing
every other camera move runs with (`smooth_rate`) is what walks the view
there — the mounting rows carry it to the middle and the run keeps it
there; no `snap`, no cut, and no jump east to the balloon's 120 px that
was the picture his word refused. CITED, NOT DROPPED: this line is come to
from the west only, exactly as the carry line above is — the view comes to
a ride and never retreats for one — and that is enough for this meet,
because a body walking in from the west is already stood left of centre by
the lead, so the line he is asked at lies east of the view. The balloon's
share and the accepted `ran-01-*` anchors stand at 120/640 unchanged
(pinned by
`follow::tests::a_ride_the_engine_holds_is_walked_to_the_middle_and_-
stands_there`).
And a ride the ARENA has taken says it is not the level's drive at all
(`Lion::ride_drive` → `None` from the moment the ride flies over that
ground — its west end, the line the arena's claim arms at), so from that
line the ordinary follow rules again and
the picture follows the balloon — the thirteenth word's "auto camera move
should be stopped and camera should follow controled baloon (with no
possibility of go back)".

That last clause was asked again at the volcano band, and there it is the
band's own ask, not the arena's. The frame loop asks the ride where it
stands — `Lion::stands_in_his_levels_lava`, ONE reading of the two lines
the level's own lava gives, `World::free_flight_from` and
`World::driven_again_from`, so the view and the balloon cannot disagree
about where the band is — and names `FollowCam::keep_his_ground` with the
answer. The band's own law, and the two lines, are §THE ARENA IS THE PLATE
THE LEVEL LAID UNDER HIS STONE in [Engine conventions](engine-conventions.md).
While the ask holds, the follow branch clamps `left` to where the frame
began: the view may stand still or run east and never runs west, so
backing off does not slide the picture back over ground the ride has
already crossed. It is named from those two lines and never general — a
view that is not told follows both ways, which is what every level's foot
work has always done — and inside the band it is asked the same way for the
walk on the level's plate as for the ride over it, because that stretch is
the one the word names. (The user, 2026-12-08: "control with camera
following (without auto moving) should start on begining of vulcano with
erupting lava (where is crown checkpoint) … camera that following character
shouldnt allow move camera back". Pinned by
`follow::a_view_that_holds_its_ground_never_runs_west`, which asks both
sides: held, it gives nothing back; not held, it does.)

THE SAME VIEW THEN OWES ITS BODY A WEST FACE. A view that may not run west has
no west limit for what it frames except the world's own edge, and in a map 28 880
px wide that edge is nowhere near the picture: measured at the volcano band, the
view stood at x=13 441 and a held back key carried the balloon to x=11 089, 2 352
px west of a frame that would not follow it, out of the map as anything the player
can see (the user, 2026-12-10: "when autoscroll is off shouldnt be possible go
out of map on left edge"). So the frame loop asks one question of the view,
`FollowCam::his_pictures_west_face`, and holds him at the answer where there is
one: the left edge plus `RIDE_BACK_EDGE_VIEW`, the same `ride_back_line` the
driven case above is held at, because the picture's edge is the same edge whoever
holds the keys and the 30 px inside it stay the player's either way. It answers
for a drive the level is not holding and for a view that holds its ground, and for
no other; a view that gives ground back needs no face, since it comes with its
target and the map's own edge answers. This line only ever tightens the level's
own faces — a body is at the wall face or arena end it meets FIRST, and the
caller keeps the line off anything inside a body's half — so the plate's ends
still answer the walk during a stage, and the world's edge stays the harder face
everywhere. (The law with its measurements and what it reaches:
[Engine conventions](engine-conventions.md), §THE PICTURE'S LEFT EDGE IS A FACE OF
THE MAP WHERE ITS VIEW GIVES NO GROUND BACK; pinned by
`follow::tests::a_view_that_holds_its_ground_keeps_him_inside_its_left_edge`.)

A FACE OF THE PICTURE NEVER ANSWERS BACK OVER A PLACE THE LEVEL NAMED. The face
above is the answer to a body that steers itself west out of the map the player can
see; it is not a veto on a spot the level's own crown marked. When the life law
puts the next life at that mark (`Lion::respawn`) the picture is asked to stand
there too — one hard cut (`FollowCam::snap`) on the frame the ask is made, and the
band's no-ground-back law resumes from that frame, its back-key margin unchanged
(the user, 2026-12-11: "after death lion can respawn not in baloon, it happens when
die in erupting vulcano segment after boss fight, backing to checkpoint in place
where was boss fight cousing respawn without baloon"). Measured at that band before
this: a life spent east of the arena's crown was sent to it for one frame and
carried back to x=15 734.8 by that face, on foot in the lava, with the mark outside
the picture. (The law, its measurements and its pins: [Engine
conventions](engine-conventions.md), §THE PLACE THE LEVEL NAMED IS WHERE ITS VIEW
STANDS; and the life's half at [Gameplay mechanics](gameplay-mechanics.md) §Lives
and death.)

A view with nothing to follow stands: inside that band the level's pace is
taken back (`Lion::ride_drive` answers `None`) and, since the thirty-seventh
word, so is the ride's own drift — a ride no key holds stands in the sky, on
either axis (`lion::ride_fly`) — so the left edge is moved by nothing. That
word was the picture of the band after the drive was ended there: "still
camera auto scrolling after reach vulcanos with lava" (2026-12-08) — the
balloon had carried on at the level's pace on the speed its drive had left it,
the records' own `[A_FLY_WUL]` cap with `G=0,0` keeping it, and the view had
followed faithfully. Pinned at the view by
`follow::tests::the_view_of_a_body_that_stands_in_a_sky_with_no_pace_stands_too`.

AND THE ASK IS ONE-WAY, because this view is: it never gives ground back, so
the only way to that water is backing up to the picture's left edge, and the
band's west crown stands EAST of where that edge sits when the drive ends.
Read as a plain window between two x values, backing there handed the ride
back to the level and its drive started running the picture again while the
balloon sat pinned at the edge — the word at it (2026-12-09: "when baloon
touch left edge of screen autoscrolling seems be enabled as long as long it
touching it"). The two lines are therefore latched: the west crown puts the
ride in the player's hands and only the east crown takes it back, and that
latch is in the one reading the ride and this view share
(`lion::Lion::stands_in_his_levels_lava`, pinned by
`lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_no_one`). What
stands at that edge is a balloon and a sky that both wait for his keys.

THE SAME ASK ANSWERS A SECOND TIME, IN ANOTHER LEVEL'S WATER, AND ITS LATCH IS
THE BODY'S. ENA.03 carries its lion east along the passage its own lane blocks
make (the owner's word at that stretch, 2026-12-16, docs/JOURNAL.md); east of
that passage's last lane block the way back is closed exactly as this band
closes its own — the frame loop says
`camera.keep_his_ground(… || lion.stands_past_his_levels_corridor())`, and the
picture's west face does the rest, with nothing new in the camera and no level
named in it. That ask is LATCHED rather than re-read: the face it puts on the
picture's left edge holds the body back WEST of the line that armed it, so
asked afresh from his centre each frame the way back would open again the
moment the face did — the same one-way shape the band's two crowns keep above,
arrived at by a different route. Only a place the LEVEL names west of that wall
lets the latch go, and this engine has exactly one such place: the life law
sending him back to its own crown (`Lion::respawn`), after which §A FACE OF THE
PICTURE NEVER ANSWERS BACK OVER A PLACE THE LEVEL NAMED stands the view at that
mark and the hold resumes from there. Pinned at the body by
`the_way_back_closes_at_the_far_wall_and_reopens_only_where_the_level_names_a_-
place` and at the run by `ena_headless_the_view_past_the_corridor_gives_no_-
ground_back`, which also proves the other half: west of the corridor, where the
level taught its water, the view still follows its lion both ways.

The vertical axis keeps the followed path in every case: a balloon's
climb and dive are the player's. Pinned by
`follow::the_levels_drive_keeps_its_pace_and_carries_a_ride_that_lags` and
`follow::a_ride_the_level_drives_keeps_the_room_its_back_key_is_worth`;
the ride's own side of the law — who raises which state, and what a key
can do against the level's cap — is §THE RIDE STEERS FOUR WAYS AND THE
VIEW KEEPS ITS OWN PACE in [Engine conventions](engine-conventions.md).

The camera itself is a box deadzone on x, a lead in the direction of travel, and
exponential smoothing of the form `1 − exp(−rate·dt)` — frame-rate independent, so the
settle converges identically at any frame rate — with the view clamped to the world
rectangle, centering any axis smaller than the view (which is how `--world-view` sits
still, centered, at the whole level).

## Further reading

- [Testing and harness](testing-and-harness.md) — the runnable recipes, the `--script`
  DSL, `--shot`/`--frames` capture, and the camera cross-correlation measurements.
- [Engine conventions](engine-conventions.md) — the construction conventions and the
  fixed-step frame law.
- [Journal](JOURNAL.md) — the dated record: each of these laws' user asks and the
  sittings that set the bounds.
- [Architecture](architecture.md) — the crate boundary around `ll_render`: it knows
  nothing about windows, and the letterbox law (`aspect_fit` → a `DrawRect`) lives in
  it.
- [Gameplay mechanics](gameplay-mechanics.md) — the power-up props and the lion's
  states the outline and the lens hang on.
- [Asset pipeline](asset-pipeline.md) — the cook that keeps `layers[].scroll` and
  `objects[].plane` from the level's own `tlo=`, `speed=` and `plany=`.
