---
type: explanation
---

# Gameplay mechanics — the laws of the game

Every game law of Lew Leon as the level's records state it: what the player can do, what costs what, what answers what. Where the readable data is silent and the engine decided, the law carries the
phrase **ENGINE LAW** — a law stated without its numbers is a broken transfer, so the numbers stay. The construction carrying these laws (row grammar, anchors, group expansion, feed clocks) is in
[engine conventions](engine-conventions.md); runnable recipes are in [testing and harness](testing-and-harness.md); sounds in [audio](audio.md). Coordinates are world px; clocks are the physics tick.

## Collectibles — everything on the map is authored

Coconuts are the red `POCISK`/`pocisk_kokos` balls on the big tree and the palms, exactly where the reference LP shows them — ground coconuts are never invented; one hop under the tree's low cluster
takes all three. Tools come from the level's own `GRABG` group headers, real sprites with the original's GWIAZDKI sparkles, and the group is ONE set: taking the tool takes its sparkles with it. The
stick sits in the left canopy at (190,210), hopped into from the shelf below; the pickaxe is authored into the far cliff face at 2113,350. Pickups work on touch. No shipped data spends the stick or
the pickaxe — a tool is never used up, and one stick opens all three boulders.

## The equipment slot — one framed slot, one key moves it

The lion starts carrying the machete and the packa: the belt's framed slot holds the machete from the first frame. Tab (`e` in a script; E/Q if the window manager keeps Tab) cycles the kit and is the
ONLY thing that moves it — a pickup joins the kit and stays there, because a pickup that equips itself reads as the game taking his weapon away mid-fight. Entries draw their authored art verbatim: the
framed `tools` icons (0 machete, 1 packa, 2 stick, 3 pickaxe) and, while fruit is carried, the bowl +count as the LAST entry. The belt places `hud_ikoko` exactly on `hud_tools`: the slot shows ONE
thing, and a full bag still answers the key. A collect logs no "equipment:" line.

THE THIRD TOOL SLOT IS THE LEVEL'S OWN (2026-12-03, ZARIA.02). ZARIA.02's `GRABG` group places `grabobj_konewka` at (1250,670) with its `GWIAZDKI` sparkles, and the level's cooked `hud/tools.png`
paints a watering can at slot 2 where ZARIA.01's paints the stick — compared pixel-for-pixel, slots 0, 1 and 3 are byte-identical. The records say the same thing their way: ZARIA.01's `[A_DRAP]`
raises `A_KAMIEN(1)=K_FIRE,K_F3` — the stick at the rock — and ZARIA.02's raises `A_KONEWKA(1)=K_FIRE,K_F3` in the same corner. The belt art and the raiser together name which tool stands in that
slot for that level, and no shipped level places both, so the can shares the stick's frame index (`items::tools_frame`) — the kit shape, the cycle and the other three icons are unchanged. The can is a
pickable like any `GRABG` member: `the_watering_can_of_zaria_02_is_a_pickable_with_its_group`.

THE POUR IS READ FROM THE RAISER AND THE ROWS, NOT INVENTED. `entities::load_wind_ups` reads a level's `A_KONEWKA` raise beside the `_PR` pairs, and `WindUp::runs_out` is derived from what the two
kinds of transitions write: a `_PR` state names its key releases (`!K_FIRE`) and is a HELD pose — it ends when the key does; `A_KONEWKA` names only `AC_BREAK_NEXT`, so its nine rows of the `water`
sheet run ONCE at the ÷4 state clock (0.68 s) and the state ends where its rows do (`the_watering_can_pours_once_and_ends_where_its_rows_do`, `zaria_02_writes_the_watering_can_and_it_runs_out_with_its_rows`).
No sound rides the pose — wind-up poses are silent here, the rock's sound rides its blows — and the level's `sample=25 konwa.wav` is carried, unsounded.

THE POUR ANSWERS A MACHINE BY THE KEY THAT MACHINE ASKS; THE BODY NEVER ASKS THOSE (2026-12-03, the user: "the watering-can pour does nothing… it should make JBRANCH plants grow so the lion can jump on them" and "ladder not roll down"). ZARIA.02 writes a second shape of wound machine: no `WAIT` row — the rest state's only start is keyed to the condition ON THE TRANSITION (`JBRANCHL.MOV` `[A_IDLE] A_GROW(1)=K_GEN1`, the ZTABL's `[A_IDLE] A_MORPH…(1)=K_GEN1`). That is the same waiting ZARIA.01's `DRAB.MOV` spells on the row (`[A_UP] WAIT K_GEN1`), and `gadgets::is_gadget` claims both shapes; `Gadget::answer` starts only the state the CURRENT state's rows keyed to the named condition, and a state whose rows end without an `AC_BREAK_NEXT` hand-off STAYS — a grown plant never rewinds to its seedling, and a ZTABL's `A_NUMBER` holds for the level. The press is the player's word: the ask lands on the tick the pose starts (the same edge-reading as the walk- and blow-ends-the-radio laws), and it reaches the machine's ROOT — its placed position, not its art box — within `pour_reach` sideways (an ENGINE-authored 150 px, no record states a reach, read off ZARIA.02's own geometry so standing on the floor reaches its first plant) and no more than `pour_up` above it (an ENGINE-authored 130 px, same date, the user: "150 pk is ok, by it shouldnt catch object when it is far upper place of pouring"). The two numbers are chosen between the level's own placements, and they are what separates its routes: from the floor at (1340,690) the plant rooted at (1308,575) answers at 115 px while the sign at (1310,545) — 145 px — and the ladder at (1350,505) — 185 px — wait for the pour taken from the plant the first one grew (the ladder has a nearer answer too — his body, from the walkway: §The climb); `gadget_touches` refuses the lion's body for `JBRANCH`/`ZTABL`: the can owns these asks, and the level placed them out of a mere jump's reach for exactly that reason; ZARIA.01's launch-arc reading of its ladders is superseded, and the ladder's own ask — the lion's body, on foot or from a jump below — is the law in §The climb; `gadgets::gadget_touches` carries the records it overrode. The same paragraph's 2026-12-03 reading — that the walkway pour answers the ladder too — is superseded a day later by §the can's word ends at its family in §The climb; `gadgets::is_cans_machine` now refuses the ladder's `WAIT K_GEN1` gate, the record cited in the code. A grown `JBRANCH` lays its authored `collide` polyline (`0,0;45,-1;105,30;`) as one-way ground at the `A_GROW` hand-off — the boulder's `A_STAND` is this engine's precedent for ground that appears during play — and the jump off it answers `[A_WAIT] A_JUMP(1)=K_GEN2` by ADDING `plant_spring` to the jump the lion already started (control over his own jump is kept). A THIRD ASK OF THAT SAME KEY IS A BRUSH — A BODY OFF ITS LINE. THE BRUSH IS THE ART BOX, MINUS THE GROUND IT LAID (2026-12-04, the user: "first plant (near rihno) should react on touch by animation of moving leafs" and "branches should react on touch using animation"; asked what a landing on a grown branch should ask, their own answer fixed the edge: the `A_JUMP` bend and throw alone, never the shake). A grown plant's `[A_WAIT]` is a rest that has already answered the can, and what it keys next is the level's question: `JBRANCH` keys `A_SHAKE(1)=K_GEN1` — the SAME condition its growth was keyed to, one more time on a different state, so asking it is not asking the grow again. `Gadget::shake` reads the TARGET, not the condition: it starts only the transition aimed at `A_SHAKE`, by whatever condition that record named — the `TREE` by the rhino spells its line `A_SHAKE(1)=AC_START`, a spelling no level key is, and `answer` would refuse it as an unknown condition while `shake` runs it as what its art asks. THE WAY HOME IS THE RECORD'S OWN HAND-OFF, BOTH SPELLINGS: `JBRANCH` breaks back on its `AC_BREAK_NEXT`; `TREE` writes `[A_SHAKE] A_WAIT(1)=AC_TIME` — the state's own clock running out — which `Gadget::step` now follows like the lion's `A_DEAD(33)=AC_TIME` line it already read. THE BRUSH IS THE ART BOX WITH REAL CONTACT (the palms' law) WITHOUT STANDING ON THE SHAPE `lay_grown_plant` LAID — `plant_body_asks` — and `Gadget::contact` fires a plant edge-only: one brush, one gesture, no loop while he leans on it. Pinned by `a_body_touch_asks_a_grown_plants_shake_and_never_its_growth`, `the_rhinos_tree_answers_the_touch_its_own_ac_start_line_names`, `a_plant_is_brushed_off_its_line_never_while_standing_on_it`, and the landing pin's own refusal — `the_grown_branch_throws_the_lion_that_lands_on_it` asserts a branch mid-`A_JUMP` "asks no second gesture of the same contact". ANOTHER ASK OF THE SAME KEY IS A LANDING — THE BRANCH IS A TRAMPOLINE (2026-12-04, the user: "branches (jbranch_jbranch.png) should works as trempoline, similar like catapolt mechanism on begining of zaria 1, but throwing higher"). Its `A_JUMP` rows end `AC_BREAK_NEXT` back to `A_WAIT`, so the record itself makes the gesture repeatable — what a branch that has thrown once is doing is waiting for the next landing, exactly as the catapult is a trampoline. `spring_the_jump` answers `K_GEN2` on the landing edge (fall on him the tick before, feet on the laid line now — the KATAPULT reads the same difference: a fling, not a brush; a step onto the shape's edge asks nothing) and `Lion::bounce` lets him go upward at `jump_velocity + plant_spring` — 1,190 px/s at the number §below measures, above the cat's 420: the pair the engine already named for this plant, no third number, and his horizontal motion and air control stay his (a bounce is neither a jump nor a fling — `Water::takes` reads those three apart, and the jump-cut cannot shorten what he never asked). ~~Positions, in the order the level means them: the floor at (1300,690) pours the plant rooted at (1308,575); one hop from the floor's edge at x=1340 lands him on the laid slope at (1397,597); the branch throws him to a foot line of 424 — 172 px above the landing, where a plain jump reaches 113 — and he comes down on the can's walkway `(1294,569)-(1361,569)`, the step the jump cap keeps out of a ground hop.~~ — struck 2026-12-04: the chain paragraph below measured what that arc reaches now, and it is the hill, not the walkway. Pinned by `the_grown_branch_throws_the_lion_that_lands_on_it`, and measured at `cargo run -q -p ll_game -- --level zaria-02 --mute --give "watering can" --spawn 1300,690 --steps 700 --script 'e0.2,e0.2,x0.3,i1.5,w0.2,j0.5,i1.0'`, whose log says `gadget jbranch answered by the level's pour`, `the plant at (1308,575) stands: its authored shape is ground`, then `the grown plant springs: its A_JUMP answers the landing on it at (1397,597), the lion let go at 1190 px/s`. A plant whose own record writes no `A_JUMP` row keeps no trampoline either: the `TREE` at (750,660) is that plant, and `answer` refuses a key it never wrote. ZARIA.02's three `DRABINKA` ladders are wound exactly as ZARIA.01's are, but this level names no catapult arc at all — what answers them is the lion's body first (§The climb, 2026-12-04) and the can only when the machine hangs above his reach — that half is superseded a day later by §the can's word ends at its family, which takes `DRABINKA` out of the can's family; unroll → park → climb is the unchanged path and `A_DROP` still asks its own `drab.wav` row. `pour_reach` and `plant_spring` are named properties like the fling pair (the ship file states the code's numbers); the census line they close is docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02. Pinned by `a_plant_waits_behind_its_keyed_ask_and_answers_only_that`, `a_pour_reaches_exactly_its_own_distance_and_no_terrace_above`, `the_grown_shape_reads_as_the_ground_it_was_laid_as`, `no_body_touches_a_plant_or_a_sign_their_growth_stays_the_pours`; the measured chains are `cargo run -q -p ll_game -- --level zaria-02 --give "watering can" --spawn 1340,690 --steps 400 --script 'e0.2,e0.2,x0.3,i3.0'` — from the floor, whose log names `gadget jbranch answered by the level's pour` and `the plant at (1308,575) stands: its authored shape is ground` and NOTHING else: the sign and the ladder refuse that height — and `cargo run -q -p ll_game -- --mute --level zaria-02 --give "watering can" --spawn 1330,569 --steps 400 --script 'i0.3,e0.2,e0.2,x0.3,i1.0'` — from the walkway the level raises its lion up to, where the body's own touch answers `drabinka` first and the one press answers `ztabl` and the plant below it — `drabinka` is not in that press's answer list any more (§the can's word ends at its family in
§The climb). **A SURFACE LAID DURING PLAY CLAIMS ITS OWN PLACE IN THE WALKING QUERY** (2026-12-05, the same user at the same level: "only second branch is solid after grown and keep lion" and "third
and first branch not react propertly on jump, it should throw up when lion staying on them nad press jump"). Measured off ZARIA.02 before anything was decided: its walkway `(1294,569)-(1361,569)`
stands 6 px ABOVE the line branch 1 lays when grown (`(1308,575)→(1353,574)`), and the top path `(859,283)…(1145,269)` runs ABOVE branch 3's laid line `(1138,291)→(1200,273)` — at those x the
lion was standing on the level's ground, never on the plant, so no ask of the plant was ever met; only branch 2, at (1140,440), hangs over open air and was his. Playing "the newest surface wins
everywhere" is wrong the other way: a body falling from above the walkway would then pass THROUGH the walkway onto the plant, which no record says. So the difference is WHICH query is asked, and it is
the engine's own standing/step test: `Terrain::support` — the one query that already steps a walking body over a low edge and follows it down — prefers a surface laid during play when one stands within
`CLAIM_TOL` of the nearest surface, an alias of `lion::STEP_TOL`: the plant is there to be stood on, one step is the most the engine ever asks a body to take, and no second knob is added.
`surface_below` and `surface_below_ignoring` — the fall queries — keep the plain first-hit reading, so a fall still meets the level's surface first, and `Terrain::ground` answers every surface, laid
or authored, because the claim is never a removal: the level's own ground is never displaced, and no surface laid before play began can claim at all (`Segment::laid` is set only by
`add_platforms`, the one path a surface enters the terrain mid-game — the boulder's `A_STAND` top and a palm's crown ride the load-time path and claim nothing). The user's "only second branch is
solid" is then the level's own geometry, stated correctly: all three hold a body, and the two the level buries under its ground are stood on at the plant's line, not the level's. Pinned by
`terrain::tests::a_laid_surface_claims_the_place_it_stands_in_for_a_walking_body` (the walkway's 574.51 against the plant's 587.95 at x=1330, and 21 px clear at x=1380 — no claim where the plant
stands past a step) and by `gadgets::tests::a_grown_branch_under_the_levels_ground_is_the_ground_a_body_stands_on`, grown from the level's own `manifest.ron`: the plant stands, a press lets go at
`jump_velocity + plant_spring`. The live halves are `cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --give "watering can" --spawn 1340,690 --frames 3500 --script 'e0.2,e0.2,x0.3,i1.5,w0.2,j0.5,i2.5,j0.6,i1.5'`
(`the plant at (1308,575) stands: its authored shape is ground`) and `--spawn 1100,255 --script 'e0.2,e0.2,x0.4,i2.5,w0.7,i0.5,j0.6,i1.5'` (walks off the top path onto branch 3, then `the grown
plant springs: its A_JUMP answers the jump off it at (1174,271)`). Measured with this law in place, standing on each grown branch a press still springs at 1,180–1,190, so §the chain the plants stair
keeps its numbers and no tunable moved.

THE CHAIN THE PLANTS STAIR IS WHAT SET THE SPRING — MEASURED, NOT TYPED (2026-12-04, the user: "from 1. branch should be possible jump to branch 2, from branch 2 should be possible to jump to branch 3, from branch 3 should be possible jump to next tree, on platform close of 2 parrots"). ZARIA.02's three `JBRANCH` plants stair up its right wall — (1308,575) under the can's walkway, (1140,440), (1138,275) on the top path the rope chain ends on — and the two `PARROT`s at (1450,220),(1550,210) patrol over the hill its ground lays at `(1412,318),(1448,306),(1477,284),(1497,275),(1519,275),(1538,268)`. The ask is that stair, level to level, and the level's own geometry is the only author of the number: `plant_spring` = 700, the plant's half of `jump_velocity + plant_spring` = 1,190 px/s. The superseded value was 160 (a 650 px/s let-go) — the reading the trampoline law shipped with, and it carried single hops off the valley floor and nothing above the first branch; the record it overrode is the same record the law cites (`[A_WAIT] A_JUMP(1)=K_GEN2` names the spring, never its size). The window was measured, and its floor is the last hop: at 500 the arc dips short of the hill's west end and lands on the shelf under it at (1439,501); at 600 only a take-off from the third branch's very east tip clears it; 700 is the middle, not the edge (the same take-off at 800 still stands on the hill at (1486,280)). Measured take-off to landing, from the free-air drop onto each branch that is the spring's landing edge: (1370,583) + west and an air-brake → branch 2 at (1175,440); (1155,448) + the drift cancelled → branch 3 at (1197,273); (1150,285), (1170,276), (1195,273) + east → the hill at (1415,317), (1433,311), (1455,300). The whole stair runs as one script — spawn on the walkway at (1330,567), walk off its east edge onto branch 1, `a` west with an air-brake onto branch 2, cancel the drift and rise to branch 3, hold east from before its spring, and the hill's ridge takes him; its springs fire at (1375,585), (1182,438), (1196,273)). Those numbers are the constant's doc, printed by `gadgets::tests::probes::branch_chain_probe_prints_the_hops` — an `#[ignore]`d probe, because it answers "what is the number today" and cannot fail; its knobs (`PROBE_SPRING`, `PROBE_DROP="x,y:script"`, `PROBE_SPAWN`/`PROBE_HOP`) and the commands that produced each row are in its commit (`feat[game][gadgets][zaria-02]: spring the branch chain to 700`). The chain needs no new mechanism — three trampolines and the lion's own air — which is why no other number moved: no golden anchor and no accepted route lands on a plant, and ZARIA.01 carries no `JBRANCH` at all. `plant_spring` stays a named property, so `config/game.ron` was regenerated from the code: one row moved, 160 → 700.

THE ROPED SPRING THROWS A LANDING ONLY WHERE ITS PICTURE BENDS, WITH ITS OWN ART (2026-12-04, the user, of "the line on the top": "line on the top should work like trampoline, throw lion up sync with animation", and on the same object "in context o line only middle part of them shoud throw lion, in place when it is scraped, rest of line should not invoke animation and throwing", and three reports later at the same rope: "as long as i keeps bouncing around middle it shouldnt fall, before first knot and after last knot line should be penetrable and lion shouldnt bounce"). ZARIA.02's `JROPE` at (490,230) is that line: its `collision` array is (490,235)…(695,230), tied at its left end to the level's own ledge polyline (460,235)…(495,235), crossing the 164 px gap to the next ground (859,283)…(1145,269), with the platform (520,433)…(682,446) 200 px below it. Until this law the level had a picture of it and no body: it was a plain prop. Its record winds itself like the other ZARIA.02 machines do — `[A_IDLE]` keys three gestures to the level's three conditions, `A_JUMP1(1)=K_GEN1`, `A_JUMP2(1)=K_GEN2`, `A_JUMP3(1)=K_GEN3`, each on its own sheet (`jrope_bat3/2/1`), each six rows (150,150,150,200,200,200 units = 263 ms on the ÷4 row clock) and each ending `AC_BREAK_NEXT` back to the rest, so the gesture is repeatable by the record's own hand-off. And its art is a spring's art: frame 0 is the line at rest, frames 1-4 are the same line drawn DEEPER (63→113 px below its anchor — the sag under a weight), frame 5 moves the anchor up 39 px and draws the head ABOVE it (the recoil), frames 6-7 are rest.

WHAT PART OF THE LINE ANSWERS IS READ OFF THE PICTURE, NOT TYPED — this is the engine's second reading of the same rope, and it replaces the first (`spring_end`, a flat fraction kept silent at each end of the authored line, 0.25 then 0.2). The picture is 460 px wide and its own `source_anchor` (14,·) puts column 0 at world x=476, so it draws a rope from x=476 to x=935 — far past the record's own far point at x=695. Its thick blobs (columns of ink far deeper than the drawn line's own 5-6 px) are where it is tied and where its segments meet: x≈491-507, 613-623, 799-805, 904-922. The first and last of those are the ties the rope hangs from; the segment drawn sagging lies between the middle two. The level authored its surface as x=490..695, so the FIRST free knot stands inside the record's own line and everything left of it is tie into the level's ground polyline, which ends at x=495. THE BEND IS THE SEGMENT BETWEEN THE TWO FREE KNOTS AND THE SURFACE RUNS TO IT, PAST THE RECORD'S LAST POINT (the user's third word at this rope, same day: he pasted the level's own rope art with a red line drawn at each of its two free knots — x≈625 and x≈810 in the world's coordinates — and wrote "it shows when should be in the middle arrea when lion should jump on rope, it is similar to implemented"; his earlier words had asked for "the middle part" twice and for "before first knot and after last knot line should be penetrable"). So `spring_start` = 0.649 (x=623, the first knot's far edge) and `spring_stop` = 1.507 (x=799, the second knot's NEAR edge, symmetric with the start), both fractions of the authored line's length (named properties; the code's numbers are `gadgets::SPRING_START`/`SPRING_STOP`). A stop past 1.0 is the engine's one override of this record, cited where it runs: `line_under` reads the authored line ON past its last point, along that last segment's own direction, to where the picture's next knot stands, and the fraction keeps the record's scale (`1.0` stays the point the level wrote). Measured off the same sheet before it was allowed: the drawn rope's top edge across that 104 px is straight — a fit of its columns between the two knots leaves at most 1.3 px of residual — and the record's direction diverges from that edge by under 4 px over the whole stretch, so continuing the line continues the picture instead of inventing a shape. (That measurement argued that the record's line could STAND for the picture's across that stretch; the surface law below supersedes the argument — the height is read from the sheet now. The extension itself stands for what the picture says: the ask ends at its own next knot.) Everything outside the two knots asks NOTHING: no gesture, no hold, no throw; a body falls through the picture — including the 104 px of drawn rope the record never wrote and the tie right of the second knot. `the_ropes_spring_span_is_what_its_art_draws` decodes the cooked sheet and refuses if either end of the span disagrees with the knots as drawn, so both numbers are the art's and not remembered ones.

THE SURFACE UNDER HIM IS THE LINE THE PICTURE DRAWS, NOT THE ONE THE RECORD WRITES (2026-12-04, at the same object: "bumping surface shouldnt by flat it should follow the line shape(be lower)"). ZARIA.02's `JROPE` writes `collision` as a straight two-point line — y=235 at x=490 to y=230 at x=695 — while its own sheets draw a sagging one: measured off the cooked bundle, its UPPER edge hangs 17-24 px BELOW that line at every x of the bend (at x=711 the record's line is y=230 and the drawn edge is y=253). The engine stood him on the record's array first and on the authored polyline second, and both left him ~20 px above his own rope while its art bent under him (rendered at `--shot`, and the live log took him at y=230). So the surface is read FROM THE PICTURE: `rope_art` measures each of the rope's frames once when the bundle loads (`LevelAssets::rope_pictures`, from the same PNGs the renderer is given) and the ask, the hold and the throw all look that up at the x he is at, in the frame the row clock is playing (`Gadget::current_frame`) — picture and physics one reading, no typed sag, no parabola, no per-format table. THE RECORD THAT IS OVERRIDDEN, AND ONLY IN HEIGHT: `JROPE`'s `collision` array's y. Its line still decides WHERE a surface exists at all — its ends, `line_runs_to` past its last point, and the span fractions above, which are the knots this same picture draws. A rope whose art gives no line to stand on says so at `warn` and runs on its record's line: the honesty the cook's unknown-record fallbacks hold to, which is what a clean cook's silence and the accept harness depend on. THE BED GIVES, AND THE HOLD MAY FOLLOW IT NO FURTHER THAN IT MOVED (same words): the format he landed on draws a bed 74-79 px deep, and what bounds the carry is that picture's own step — the distance its surface moved under him since the last tick (`Gadget::held_surface`), never a typed slack. A body rising on his own key is never pulled: the hold keeps its bed under him, it does not reel him in. The hold and the throw share that one test (`on_the_line`), which is what stops the picture's own recoil from cancelling the throw its recoil row is supposed to make. Pinned by `the_ropes_surface_is_the_line_its_picture_draws` — the picture's numbers at x=711, a body caught on the drawn edge and carried down the bed the cycle draws.

WHICH OF THE THREE DEFLECTIONS A LANDING ASKS IS THE ONE WHOSE ART BENDS NEAREST WHERE HE LANDED (2026-12-04, at the same object: "in cooked graphic there are 3 rope deflection formats that should be different dependly of possition"). THE SUPERSEDED READING, cited where it ran: `spring_the_rope` asked `K_GEN2` alone — the same reading this engine gave the grown branch's `A_JUMP(1)=K_GEN2` (the lion's own jump IS the level's second condition, §above), on the reasoning that `K_GEN1` is the can's word, the can owns no rope, and nothing in this level says what `K_GEN3` waits for. That is why every landing at every x drew one bend. WHAT THE ART SAYS: the three formats are the same gesture drawn at three places. Their deepest rows hang 77 px (`jrope_bat1`, drawn by `A_JUMP3`), 76 px (`jrope_bat2`/`A_JUMP2`) and 78 px (`jrope_bat3`/`A_JUMP1`) below their own rest picture, with centres of deflection at x≈703, 712 and 719 — one format bending left of the sag's middle, one at it, one right of it. So the engine asks the format whose `rope_art::RopeArt::bend` stands nearest the x his feet met the line at; no table of positions is written in the engine, and `the_ropes_three_deflections_answer_three_places` refuses if the sheets stop agreeing with those centres or the ask stops following them. The choice CANNOT move a cycle, which is what makes it a picture law and not a timing one: the three states' row timelines are identical (150,150,150,200,200,200 source ms) and all three hand back through the one `AC_BREAK_NEXT` — asserted by that pin, not assumed. With no picture to measure — a test fixture, or a record whose art this repository does not carry — the engine asks `K_GEN2`: the reading before the art was read, and what keeps a rope with no sheet answerable at all.

THE ASK IS A CROSSING, NOT A STAND: the line is not terrain and nothing holds the lion there, so the ask is his feet crossing it with fall on him (`feet_above_line` the tick before, on or past it now). THE THROW IS SYNCED, NOT EARLY: the rope takes him (`Gadget::catch_lion`), keeps the line its PICTURE draws under his feet through the sag and the recoil, WHEREVER HE HAS WALKED TO (`carry_on_rope` — this is the hold `carry_on_winding` is for the cat's art box, read from the rope's own frames instead of from a picture box: it holds a SURFACE, not a place, and the surface under him is the line at his own x. THE HOLD IS THE SURFACE, NOT A PIN (2026-12-04, the fifth report at this rope: "when im pressing button forward on rope lion barerly moving forward"): the first reading wrote his x back to the x that took him for the whole of its rows — 210 ms of the 263 ms cycle deaf to his key, a cycle carrying him the ~8 px his air made, which is the report; measured, every sideways keep from 0.2 to 1.0 answered the same one throw and a fall. Pinned by `the_ropes_bump_is_vertical_and_its_hold_walks_with_him`: mid-bend with a direction held he travels 18 px along the line through one hold (659 → 641) and is let go where he walked to), and lets go at `FLING_MOMENT` into its own rows — the one law the cat's plant already runs, which on this record is 210 ms of the 263 ms cycle, on that recoil row. THE BUMP IS ALONG THE LINE: `rope_throw` returns his landing speed with the throw, so he leaves going straight up — a deflection is a line bending back up and has no sideways half — and his air is the level's one air from the throw on (§below). THE HEIGHT IS A BUMP, NOT THE PLANT'S LAUNCH (the user, back at the rope in play: "rope trampoline should continously bumping lion, not only once", "rope trampoline throw lion to high", "as long as i keeps bouncing around middle it shouldnt fall"; and once the bed followed its own picture, "lion on rope should be bump higher"): `rope_bounce` is the code's 300 px/s (`gadgets::ROPE_BOUNCE`), and the shipped `config/game.ron` states the same number. A bump's height is TWO numbers — the impulse and the bed's own recoil — and at the drawn bed the impulse adds `lift²/2g` on top of the ~30 px the bed gives him before any impulse is applied, because the throw lands on the recoil row (`FLING_MOMENT`), which is already lifting him past the place the line caught him. Measured standing at one x on the middle of the bend (`--spawn 711,150 --script 'i12.0'`, the highest point above the catch point): 240 px/s → 53 px, 280 → 61, **300 → 66**, 320 → 71, 360 → 82. 300 px/s is the highest number that keeps both laws those reports asked for: standing on it the rope re-asks forever (16 takings and 16 throws in 12 s at one x, the ground never taken, no drift) and his rise stays under his own jump's 100 px, where a jump and not a spring decides (`the_ropes_bump_stays_under_his_own_jump`). WHY THE OLD 240 GOES: it measured 24 px up because its bed was FLAT — a straight 205 px array, an ask that stopped at 72 px of drawn sag, and a hold that pinned his x. The 320 px/s that was measured as a launch — 43 px of height, ~50 px of drift per bounce, one landing of a walking lion already past the knot — argued about the WIDTH of the bed, and that bed is now the picture's own bend: at this one 300 px/s drifts nothing when he asks nothing and carries him across when he holds a direction.

HIS AIR IS HIS OWN — THE LEVEL'S ONE AIR (2026-12-04, the same two reports: "when im pressing button forward on rope lion barerly moving forward", and asked how it should answer, "when lion is bumped up it should works similar like during jump in air"). The throw is `Lion::bounce`, the engine's one way a machine lets a body go, and it keeps his air control: there is no roped exception. The superseded one was `rope_sideways` (the code's 0.2, `Lion::roped`), written the same morning to hold the two earlier asks together — "as long as i keeps bouncing around middle it shouldnt fall" and "before first knot and after last knot line should be penetrable" — and its own reasoning is why it goes: a 72 px bend and the level's free air (140 px/s of intent, the same his jump gets) cannot both be true, and that reading bought the bend out of his control. What bounds a bounce is the throw's height and the hold, not his intent: a body that asks nothing comes back down on the part of the picture that bends (13 throws in 2 s at one place; a 12 s standing run never reaches the ground), and a body that holds a direction travels the level's own speeds — on the line while its rows run, in the air after it — to wherever the picture's line ends, which is what a rope is drawn for. Pinned by `a_machines_throw_leaves_his_air_his_own` (in `lion::tests`): his own jump and a machine's throw reach the same sideways speed at the same air cost; a machine's number is a height, never a control. The plants are untouched (`catapult_throw`, `spring_the_jump`).

Measured live, with the level's animals out of the way (`--no-creatures`, §the launch flags table in docs/testing-and-harness.md): `cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --spawn 660,150 --steps 900 --script 'i2.0'` says `the rope takes the landing at (660,252): its A_JUMP3 asks, the lion is held on the line its picture draws` and `the rope throws: its A_JUMP3 recoil lets the lion go at (660,224) at 300 px/s, 38 px up` — ten times, every one at x=660, and with the LEFT format's bend because x=660 is where that format's art bends (§above) A HELD direction toward the tie, the same command with `--script 'a1.0,i4.0'`: he is taken at x=675 and thrown at x=653, back past the knot the ask lives behind — the ask is the crossing, and the release only asks that the line is under him (`on_the_line`, `rope_surface`). A HELD direction toward the gap, `--script 'w1.0,i4.0'`: the takings walk right with him and the last release stands at x=769 (`takes the landing at (747,253): its A_JUMP1 asks`, thrown at 769); past the picture's second knot the line stops bending and the level's own ground takes him. Where the line is NOT under him the release is refused — `the rope's throw cancelled: the lion left the line`, at `debug`, and the walk-off chain in `a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go` is what exercises it. Asked anywhere on the drawn bend the line asks: `--spawn 640,150`, `700,150`, `750,150`, `790,150` with `--script 'i2.0'` each take 10 landings and throw 10 times — the higher bump is a longer arc, so fewer cycles fit in the same 900 steps; asked at x=810 or x=830 — the same picture, right of the second knot — it asks not once. THE CHAIN THE PICTURE POINTS AT, END TO END: `--spawn 711,150 --steps 3000 --script 'i1.2,w1.6,j0.4,w2.4'` falls on the middle of the drawn bend, is taken at (711,253) and thrown there, taken again and thrown at 717, then the held direction carries him to the next taking at (778,252) near the second knot — each time with the format whose bend stands there; the script's jump (which the grammar takes with the running direction still on him, `inputs::Script`) puts him on the level's own top path at x≈971, y≈267 and he walks it to its end at x=1145 — the ground its `JBRANCH` at (1138,275) stands on. The same chain with a STANDING jump ends at (1132,271) on that path, which is what the pin asserts; the numbers of both are printed by `chain_probe_prints_the_walk`. That chain is what the extension was for: before it, the record's surface stopped at x=695 and the top path begins at x=859, and ~50 px of air was missing. Pinned by `the_rope_throws_the_lion_that_falls_on_the_middle_of_its_line` (the crossing asks `K_GEN2`; nothing is thrown while the line is still bending; the release lands on its recoil row; the gesture re-arms), `the_ropes_line_asks_nothing_where_its_picture_is_tied` (its tie and the left of its knot: no gesture, no hold, no throw — and the bend of the same line does ask), `a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it`, `a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go` (taken mid-bend, up, and down on the level's own ground: the walk-off chain), `the_ropes_bump_is_vertical_and_its_hold_walks_with_him`, `the_ropes_bump_stays_under_his_own_jump`, `a_machines_throw_leaves_his_air_his_own` (in `lion::tests`), `the_ropes_spring_span_is_what_its_art_draws` (both ends of the span measured off the cooked sheet), and `the_ropes_bend_carries_him_across_to_the_ground_its_branch_stands_on` — that chain, run on the level's OWN records: its rope, every ground it writes, and the `JBRANCH` it places; `the_ropes_surface_is_the_line_its_picture_draws` (the surface read off its sheets, the body caught on it and carried down the bed), and `the_ropes_three_deflections_answer_three_places` (the three formats, their measured centres, and that they are one timeline). The measurements these laws quote are printed, not asserted, by `crates/ll_game/src/gadgets/tests/probes.rs`: `cargo test -q -p ll_game --lib gadgets::tests::probes -- --ignored --nocapture` with `PROBE_SCRIPT` and `PROBE_BOUNCE` in the environment. Claiming the family moves ZARIA.02's load line from `gadgets armed: 34` to `35`, which is the one word its accept anchors re-recorded for; the census line it closes is docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02.

THE ENGINE ASKS NO MACHINE BY A KEY IT NEVER WROTE, AND THE CAN SPEAKS ONLY TO ITS OWN FAMILY (2026-12-03, the user: "that puring close rigno should invoke growing of tree_tree asset", and "plant should answer when lion staing on platform"). The condition a pour carries is not a class constant: `gadgets::pour_ask` reads it off the machine's own rest state — the condition on its `A_GROW`/morph transition — and asks THAT one. ZARIA.02's `TREE` (the `ANIPL2` dummy `tree.mov` at (750,660), the one by the rhino) writes `[A_TO_GROW] A_GROW(1)=K_GEN2` and never names `K_GEN1`, so a `K_GEN1` ask left it standing there unused while every other wound machine answered; asked by its own key it grows and its authored `collide` line `0,0;60,0;` stands as ground, exactly as the `JBRANCH`es lay theirs. It is claimed as a plant and poured at like one, and it takes the spring law with the family — but its own grown `A_WAIT` writes no `A_JUMP` row, so it carries no spring: the spring belongs to a plant whose record names one, and the engine invents no lift the rows don't. The other half of the same law is a family gate: `answer_the_pour` answers only plants, signs and ladders, because those are the machines the can owns. A word that reaches everything is not the can's word — this is what stopped the level's 24 `POCISK` bodies (they too wait on `K_GEN1`) from being watered into flight. Pinned by `the_tree_answers_the_pour_by_its_own_key_and_its_trunk_becomes_ground` and `the_can_answers_only_its_own_machines_and_no_other_placement`; the measured chain at the rhino is `cargo run -q -p ll_game -- --level zaria-02 --give "watering can" --spawn 715,669 --steps 700 --script 'e0.2,e0.2,x0.5,i4.0'` — its log says `gadget tree answered by the level's pour` and `the plant at (750,660) stands: its authored shape is ground`.

## Water and waterfalls — three falls, three boulders, and what the water costs

ZARIA.01 starts with its three falls RUNNING, columns at x 1077..1127, 1175..1225, 1275..1325 from crests at y≈302..312 into one pool; one fall's column, crest and splash stop together. Three KAMIEN
boulders wait on the rock above the heads, each for its own switch. The station law: hold the stick (`--give stick`, then the equipment key), stand at ONE stone's own step within a stick's length,
face it, press X: the lion works with the level's own `A_KAMIEN` rows — 14 rows of the `stone` sheet, planted feet — and the stone comes loose at the row the art does it. One station works one stone:
the press answers only the stone whose step he stands at, within reach and on the side it rolls away from (`Boulder::pry_reach`); a press is one physics tick, never a state that stays on, so three
stones are three presses and pressing again without moving answers nothing. The stone rolls the level's own ground under the `BY_X` distance law to the stop-x its placement names — its line's third
number: 1115, 1218, 1308 — and stands in the notch at its fall's head; its authored y is only a drop height, so all three wait ON the ground.

Close all three and the lake's supply is cut: the pool answers its own `A_RUN → A_RUN_AF` edge — still-pool art, the bank opens — and what the level placed in that water comes out: two RYBA in the
pool, the PAJAK at its falls' foot, and the two balloons hanging there, (1270,460) in a fall's column and (990,608) at the lake's near edge. One predicate and one release for all of it
(`Supply::lives_in_the_water`, `split_in_the_water`, `lake_answers_what_it_held`) — the engine's reading, since no creature script in the data waits on a switch.

Going into the water is the lion's own script, not the level's: seven states (`A_WALK`, `A_JUMP`, `A_JUMP_S`, `A_PRE_JUMP`, `A_FALL_DOWN`, `A_TURN`, `A_DRAP`) raise `A_WPAD(1)=AC_ONAIR,AC_DRECT` — the
ground query FAILING and the body inside the level's region box — and the reference reading adds: moving DOWN. ZARIA.01 writes exactly one such box, `DRECT,988,645;1340,750` (of 25 region lines
shipped, the only one acted on); no `DRECT` = no water. `A_WPAD` (`seq=wet`) and `A_WYJSCIE` (`seq=dry`) each play once across exactly the ticks their rows give, at the ÷4 row scale — 0.5 s and 2.4 s
— `F=0,0 G=0,0` under `lock`: the platformer is not running in the water. `A_WPAD` keeps the fall's direction; `A_WYJSCIE` writes `ldir` and turns left, and its authored `pos 1020,692` has no ground
under it, so he is set down on the nearest authored ground within 40 px, where its own hauling-out art puts him.

A running waterfall is the SAME water: every running fall offers its column, crest to pool surface, to that same test, and the column's box starts a WHOLE body band above its crest — the level's
ground under its falls is inconsistent (heads sit AT, 2..3 px under, and 11 px under their crests) and a full band is the smallest lift on which no body can reach that ground without entering the
water first. A body taken in goes DOWN with that column's water, at the rate that column's art scrolls, to the pool's surface. A column is water, not a surface: what DROPS into its middle, or would
REST in it, is taken; standing in a running fall's water is not offered — the rock BESIDE the water (a head runs 1261..1338, its column only 1275..1325) is stood on, and once the stone is planted the
whole head is. The one body a column leaves alone is one in the arc of a jump (`Lion::in_jump`) — the engine's split, and what lets a hop cross a crest: the top of a running fall is NOT a wall,
walking off a head is the way in, a hop goes over. A fall whose stone stands in its head offers nothing.

THE WATER COSTS HIM LIFE — **ENGINE LAW**. Nothing readable says so: the `DRECT` writes no number, and the reference build spends his energy in exactly three places (an animal's `damage=`, the
balloon's `+32`, the `-1` below the level). The level supplies its own size: TEN (`WATER_DIVE_DAMAGE`) — what the spider, the sep and the rhino all write as `damage=`, and exactly one frame of the
ten-frame `hud_energia` face (it was 5 once — half a frame, which the meter's frame index rounds to no frame at all). Paid when the region or a column takes him, once per plunge however long that
plunge runs.

## Walls and SOLID — the level's own, never the engine's

The level's walls are `blokady=zar.blk`: six records read at load, and the engine adds none of its own. Two faces seal the world (`0,0,700`, `2240,0,700`); one stands inside the third fall's column
(`1299,341,118`) from 28 px UNDER its crest to the bank shelf — closing the bank walk under the falls while the falls are crossed at the top; three close the cliff top behind the boulder stations,
each covering only its own step's vertical band, which is what makes the cliff top a route and not a wall. They are asked of every mover's box every step; the lion answers by walking against the face
(`A_ZABLOK(x)=AC_BLOK`) — stopping at the face is that state's settled end, and the walk-in-place pose is not implemented. This engine refuses the CROSSING and sets the body flush at the face; it does
not push out a body already inside one.

A resting stone joins them: `SOLID` is written on `[A_STAND]` ALONE (`KAMIEN1.MOV`), and the original's SOLID pushes a body out of its SIDES, not only up — seating a boulder puts the two faces of its
body into the terrain from drawn top to feet (`Boulder::side_walls`), in the same pass that makes its top ground. The top he stands on is the box of the frame its `A_STAND` draws
(`Boulder::standing_box`) — those sheets pack one stone in eight poses of different sizes (`kamien_k1` runs 48..58 px tall), and the tallest roll pose once left him standing on 6..14 px of air. Faces
start AT the top, so on a stone he walks across it, never inside its band; a waiting or rolling stone carries no such word and presents nothing.

BODIES IN HIS WAY ARE AUTHORED, STATE BY STATE: the reference asks an object's CURRENT state for the SOLID-family word its `control=` line writes, and the words differ. A plain `SOLID` neither side
gives way — the other body is displaced by the whole penetration — while `SEMI_SOLID` answers a fifth of it and NOTHING for a touch of 5 px or less, and never holds anyone up. A pair is separated
along its SHALLOWER overlap, and only if it overlaps on both axes at all — a meeting that is vertical is being on top of a thing or under it, and a body that gives way holds nobody up. (An animal's 32
px sideways overlap once closed the top boulder station: the whole-penetration shove put him off the step's edge at 1402 and cancelled the planted-feet gesture.) This level writes, verbatim through
the cook: `SOLID` on `[A_STAND]` of the three stones and nowhere else; `SEMI_SOLID` on `[A_RUN]`/`[A_ATAK]`/`[A_DOSTAL]` of the spider, rhinoceros and lizard, NOT their `[A_DEAD]`; no such word on the
fish, so the fish never is a body. A body he does meet keeps its ground: walking into the rhino he is pushed back out every tick and cannot pass through it.

WHAT IS A BODY IS THE ENGINE'S, NOT THE WORD'S (**ENGINE LAW**, 2026-12-02, the user: "on ZARIA 1 map SEP and SEP2 models are permeable"). The census above is the whole of what the level wrote, and it
has a hole in it: the two vultures carry no SOLID-family word in ANY state, so read literally they are not bodies at all and the lion walks through a bird that is pecking at him. Playability outranks the
gap: an animal with attack rows — one that stands, walks or flies on the level's own ground — is a body in every state but its dying one, word or no word (`Creature::is_body`), and the default is the
giving-way kind, `SEMI_SOLID`, because that is what the level itself wrote for every other land animal: the bird is met, not a wall stood in mid-air. What stays NOT a body is the animal whose body IS its
bite (`Creature::bites_on_contact` — a record with no attack rows at all, the lake's two fish): what reaches him there is the water he is standing in, and it hurts him where it stands already. The word
still says WHICH body — hard or giving-way — and every word the level wrote wins where it exists; the default only fills the hole.

THE BLINK KEEPS THE BODIES OFF HIM TOO: while `Lion::in_hit_window()` runs — the countdown of which the blink is only the visible half — no animal is moved and no velocity is taken. The guard reads
the window `hit_from` armed, the reaction's rows with the grace floor under them, not the flicker: up the rock with the pickaxe he is not blinking and still is not shoved.

## The pickaxe and the one rock it climbs — and the tool key at nothing

The level authors exactly one place for the pickaxe: `KILOF_PL,1760,590;1832,620` on the east bank over the platform `1755,626;1814,619`, and a `RECT,1820,380;1970,410` band at the top, over the ledge
`1838,371;1925,347`. Stand on that platform inside the box, FACE RIGHT (the box's own verb, not an invention), hold the pickaxe (the GRABG at (2113,350), then the equipment key), press X: `A_KILOF`
answers — `F=0,0 G=0,0` with `m 9,-40` on the loop the state itself writes (`1,300,GOTO_REL 3`, the pull on row `10,300`): no gravity, no walk, the `use` sheet chopping, an arm's length up and a
hand's width across per pass. Its clock is the authored ms at a third (`KILOF_ROW_MS_SCALE`: ÷4 reads as a scramble, face value as a crawl; 1 s a pull, 40 px/s, reads right). The climb ends where the
state's own last row reads `AC_RECT` (`A_KILOF(25)=AC_RECT,K_GEN1`), one pass's displacement spread across the pass rather than jumped at its end; its only exit at the top is
`A_JUMP_S(2)=AC_BREAK_NEXT`, the hop onto the authored ledge. Press X anywhere else and it is not this: the same key is the stone gesture, or, where neither answers, the tool held out.

THE TOOL KEY AT NOTHING IS THE TOOL HELD OUT (`start_wind`, `Action::Wind`). His script writes that second branch itself: `[A_DRAP]`'s `A_KAMIEN_PR(1)=K_FIRE,K_F3` and `A_KILOF_PR(1)=K_FIRE,K_F4`
beside the raised versions naming `AC_STONE`/`AC_KILOF` — same state, same key, same tool word, NO target word. The pose is the real gesture's own sheet (`seq=stone`, `seq=use`) and only the frames
the real gesture draws — `0,1,2,3,2,1,0`, ending on the frame it began on — so playing the list once and HOLDING its last row IS the pose. Its clock is the state-feed ÷4 the real gestures run at: 0.53
s of the level's 2100 authored ms — the same pace as the work it stops short of. Its exits are the two its record names: `!K_FIRE` (key let go) and `!K_F3`/`!K_F4` (tool out of his hand — the
equipment key calls `end_wind`). Feet planted; a weapon in hand never gets it (the attack answers first); a long hold gets the pose ONCE, following the key, not a repeating press; a level whose lion
writes no `_PR` state gets nothing — no invented shrug. Where a station or the rock answers, the real work wins.

## Combat — one press, one blow, and the hands keep their own endings

Both weapons are authored fight states — his `A_FIGHT` family (`seq=fight`, the machete) and `A_FG_PACKA` family (`seq=fight2`, the packa) — raised in the three poses HIS RAISERS pick:
`A_FIGHT(1)=K_FIRE,K_F1` on the ground, `…K_DOWN…` with Down held, `…K_GEN1…` on air; plus `A_DOSTAL` (`seq=hit`), raised out of EVERY state, `I -320,-250` and all: that pair reads at 320 and 250
px/s, the unit this engine reads every impulse word in. A hit lands ONLY inside the window a state arms — its `ATC_ON`…`ATC_OFF` rows cooked as `StateTimeline.atc` — and a touch outside the window
never hurts. Life and bite are the placement's own `energy=`/`damage=` (worm 20/15, spider 50/10, sep 40 and 80/10, rhino 60/10, fish 20); the lion's is 22×16/10 = 35. Out of energy costs a life and
the next starts at the level's 100; `hud_energia`'s ten frames ARE the meter and `cyfryd` counts the lives.

ONE PRESS, ONE BLOW — and his states write more than one. `[A_FIGHT]` arms TWO strikes (`8,300,ATC_ON … 13,100,ATC_OFF`, a second wind-up, `17,100,ATC_ON`); `A_FG_PACKA` writes `15,200,GOTO 8`, its
thrust run again. The row list is read as the blows it writes (`state_blow_spans`, `FightSpec.blows`): a press answers ONE of them, the rows after that blow are not played unless he asks, and a press
made inside a swing is KEPT — his raisers (`A_FIGHT(x)=K_FIRE`, `A_FG_PACKA(x)=K_FIRE`, and the two Down forms) answer at ANY row of the running state — and is answered at the row where the next blow
of the SAME state begins: the pose goes on, no sheathe stitched between. PAST the last blow its rows write, the same raisers answer by CYCLING: first blow, then second, as asked. The record writes its
continuation exactly ONCE (`[A_FIGHT]`'s `19,100,GOTO 11` is followed by a plain `19,100`, so the rows cycle twice and stop) while the raiser is written at EVERY row — this engine answers as many
chained blows as there are presses. A press after a finished chain is kept as a press for a whole new attack (`Lion::fight_queued`, the same shape as the jump key's buffer), so mashing never
multiplies. The air poses write no self-raiser, end at themselves, and never chain. A press while the sheathe runs answers FROM the sheathe: `[A_FIGHT_END]` raises `A_FIGHT(6)=K_FIRE,K_F1` in its own
header — the weapon comes straight back out, and the hide after the new blow plays whole.

WHETHER A HELD KEY asks as well as a press is NOT in the record — all four ground states write the same `X(x)=K_FIRE` line — so it is `FightSpec::chain_on_hold`, **ENGINE LAW** at the player's word:
the PACKA runs while the key is down, which is also what its rows do by themselves; the MACHETE answers one press per blow — hold X and he swings once, sheathes, and stands. (`chain_on_press` is no
decision: it asks "does this state's header raise THIS state at row `x` on `K_FIRE`", read off the baked transitions; the four ground states answer yes.)

THE CYCLE DOES NOT DRAW THE WEAPON AGAIN: the opening rows (`1,300 2,300 3,300`, `seq=fight` frames 1-3) show the lion pulling the machete from an EMPTY PAW behind his back, and that belongs to the
FIRST attack of a chain. Cycling back to that blow plays the state's CYCLE version (`cycle_replay`), its first blow's rows cut to begin at the state's OWN first `ATC_ON` row. **ENGINE LAW** names only
the cut: the row list cannot say which art holds the weapon, and the arming row is the only row that can.

EACH HAND ENDS WITH ART OF ITS OWN, kept verbatim as `StateTimeline::transitions` (FORMAT_VERSION 19): `[A_FIGHT]` writes `A_FIGHT_END(1)=AC_BREAK_NEXT` — the machete has a sheathe, `seq=fight` walked
back from frame 9 to 2. `[A_FG_PACKA]` names no sheathe because its own rows hide it: the five rows PAST its `GOTO` (`6,200 5,200 4,200 3,200 2,200` of `fight2`) are the packa coming off his paw,
walked only when the loop is NOT taken — a packa blow ENDS at the row the state loops from (90 ticks, strike open at ticks (48, 84)); the put-away is the end of the attack, not its last third. The
Down poses write no break (they stand up through their own `A_DRAP(1)=K_GEN1`); the air poses hand to `A_JUMP(9)=AC_BREAK_NEXT`: neither owns sheathe art, so neither is given any.

THE SWING GIVES WAY: `[A_FIGHT(1)]=K_JUMP` and `[A_FG_PACKA(1)]=K_JUMP` name the jump as the state's own way out, and this engine answers that key at ANY row of pose or sheathe; with the direction key
on the far side of his facing it is the step back. **ENGINE LAW**, a wider reading on purpose: the authored raiser sits on row 1 only, which in the window is a swing you cannot leave, and a good
implementation outranks a faithful one here (`Lion::fight_gives_way`).

THE BLOW STEPS HIM FORWARD — ONLY ASKED. `A_FIGHT` writes `FC 100,0` on row 9, `FC 90,0` on 10 and 11, `FC 100,0` on 15, `FC 120,0` on 19 — the engine's PULL channel, applied as a velocity for those
rows only, in the original's velocity register where a walk settles at 180 (so `FC 100,0` is half this engine's walk). A pose whose rows write no `FC` — every air pose, the packa cut — stands its
ground, and the ground rows carry ONLY while the player holds a direction toward the side he faces (`StepInput::push`): **ENGINE LAW** at the player's word — a swing that slides him on its own reads
as the animal lunging unasked. BOTH ORDERS OF THE KEYS ANSWER: the walk raises the ground attacks exactly as standing still does, and the stride's speed goes at the entry — what moves him through the
swing after that is that state's `FC` rows and nothing else.

## The throw — the fruit in the bag, and what the birds' records carry

T asks for the throw and his record answers: `[A_RZUT(1)]=K_ALT` out of the standing states, `A_DOSTAL` on `AC_ENEMY_ATC`, `A_FALL_DOWN` the moment he is on air. It is a ground gesture with planted
feet: eight rows of 300 ms, no step in it, and a blow cancels it. What he throws is the fruit in the bag — his script names no tool condition and no ammunition line anywhere, so the bag is the only
place "he has nothing in his hand" can be answered. The fruit is spent at the row the hand OPENS, not at the keypress: a gesture cut short by a blow costs nothing, and an empty bag never starts one.
Which row opens the hand comes off the picture: frames 0..6 of the `throw` sheet still carry the 12×13 fruit, the last two draw the arm finished and empty — the release is the first tick showing the
gesture's LAST frame, 64 of the 72 the state runs at this engine's row clock, never one tick before it.

THE SAME ASK ON AIR IS HIS RECORD'S OTHER STATE, `A_RZUT_UP` (2026-12-03, the user: "isnt possible throwing on jump, animation seems be in assets"). His records spell it twice: `[A_RZUT(1)]=K_ALT` out
of the standing states, and the `i`-sheet record `A_RZUT_UP` for the same ask taken between jumps — eight rows of 200 ms, half the standing gesture's pace, and its own last empty-hand frame is where its
fruit leaves (43 of the 48 ticks it runs at the same row clock, read off its own art by the same last-row law). One press, whichever ground he is on: the throw key starts `A_RZUT` on the floor and
`A_RZUT_UP` on air, and the body it lets go of flies the level's one `POCISK` line — neither record names a second flight, so the engine invents none. The air gesture does not plant him: it counts rows
like any other and his arc goes on decelerating under it. This record sat in every cooked manifest unread until today ("not run yet", as this file said); the standing gesture's rows, clock and
cancellation are untouched. Pinned inside `the_throw_gesture_runs_the_rows_its_record_writes`, and the load names both clocks — `the lion's throw:` and `the lion's throw on air:` — because a level whose
records carry no `i` sheet has no air throw and says nothing.

The body that flies is the level's own `POCISK` class — the same record its trees hang — whose `[A_RZUT]` writes the flight in one row word: `F 1200,-300`, then `ATC_ON`, then `WAIT K_NEVER`, kept as
`ObjectAnim::launch` and applied ONCE at the row's admission to the velocity register; the x side follows the thrower's facing, the y side does not. **ENGINE LAW** ×3, the standing steer (playable
before exact) choosing all three: (1) the pair is read at the unit this engine already reads his impulse words in, and the body falls under the WORLD's gravity, not the state's `G=0,80` — at 80 px/s²
that launch floats 7.5 s and crosses 9000 px, and a throw that never comes down is not a throw; (2) the size is this engine's — `THROW_ARM` = 620 px/s forward — not the record's, which is a CLASS word
shared by all 18 of the level's fruit and at full size carries the body some 640 px; what is kept is the word's 4:1 ratio, at the size of a man's arm — 207 px of reach measured, a little past his own
machete's; (3) the record says only that the flight does not end by itself, so what ends it is the meeting — an animal (the reference SPENDS the object on the blow: one fruit one machete blow,
`LION_CONTACT_DAMAGE`, one reach id per body so one fruit reaches each animal exactly once — two fruit beat the rhino), then the ground, the map's edge, or 4 s of air. What it turns into is the
record's own `A_DEAD`: seven rows of `pocisk_dym`, 0.35 s of smoke where it stopped; a body that finds no ground under it leaves the level with no puff, since there is no place to draw one.

THE BIRDS THROW WHAT THEIR OWN RECORDS CARRY. `ZWIERZ1.DES` ends each bird record with a fifth line — `POCISK,jajo.ani,jajo.mov,0,0` under the bird's own properties — a `POCISK` body in that class's
own egg art, kept at the animal that wrote it (`ThrowRecord::carried_by`); an animal whose record wrote no such line has no ammunition and never throws. What the gesture is aimed WITH is one line: its
own body where its body reaches, the body it carries only past that — **ENGINE LAW**, `MELEE_REACH` = 60 px, read off the gesture's art (`sep_attack`'s drawn body reaches some 60 px past its anchor
where its standing art ends at 30), so ONE box answers what the animal swings at and where the blow lands; an animal given nothing to throw keeps the 40 px reach of the class box (`ATTACK_BOX`) —
rhino, lizard, fish are met at contact, which is what their rows are for. The release row is the animal's own `ATC_ON`, the row its bite is asked at: throw and gesture are one thing, one body per
gesture. The target is what the animal can HIT — **ENGINE LAW**, and the level is why: both birds stand on a ledge OVER the path, so a lion under the perch cannot be reached and an egg let go there
lands on the perch 180 px above him; `scope=` still says how far an animal looks, but for an animal carrying ammunition the ground also says what it can see (`Terrain::line_crosses_ground`), and a
lion under the perch is no target at all, neither chased nor thrown at. A throw aims only at a lion who STANDS (`Creature::step` asks `Lion::grounded` for the throw line) — a bite keeps its answer for
a lion in the air too, because contact does not wait for landings. The flight is AIMED, not fired: `F 1200,-300` is a fruit's line drive and its `-300` of lift raises the body 37 px, and a bird 55 px
tall throwing at a lion on the same ledge would pass the egg under his feet; the animal keeps its record's class, art, smoke, cost and world-gravity and solves only for the speed (`Thrown::aimed_at`,
against `GRAVITY_RISE` and `GRAVITY_FALL`), and `THROW_SECONDS` = 0.55 s is what makes the arc one the lion has time to answer. The aim is taken where the lion STOOD when the gesture BEGAN, the moment
a bite takes its aim — wind-up and throw are one gesture — which keeps the egg avoidable by the one answer this game gives and makes walking work twice: out of the line during the wind-up, out of the
landing during the flight. A lion who never moves is met for the animal's authored `damage=` — 10, the number its bite carries.

## Animals — the strike window, the bite, the immunity, the aggro, the end

A hit lands at the STRIKE of an animal's rows, not their first row. Most write the window themselves — `SEP.MOV` arms `-5,400,ATC_ON` and lets go at `-10,400,ATC_OFF`, `PAJAKZ.MOV` at `-7,400` and
`-12,400` — and those rows ARE the answer (`creatures::strike_rows`): the bird's bite is out at 0.40…1.00 of the 1.20 s its 12 attack rows run at this engine's row clock, and its egg is let go at that
window's opening row. Only a state that arms nothing is the engine's to shape, and it shapes it as startup/active/recovery — 0.4…0.8 of the state (`STRIKE_START`/`STRIKE_END`), calibrated on the art
(a worm's attack goes five rearing-up frames, then the lunge). A touch during the wind-up or pull-back is an animal standing with its mouth open.

The window's OPENING is held back to the row the animal's own art reaches on — `ObjectAnim.contact`, measured at bake time off the packed frames against the pose it stands in (FORMAT_VERSION 34).
`ATC_ON` says when a blow MAY land; the art says where it lands, and for the rhinoceros those are not the same row; the opening moves only LATER, never earlier, never past `ATC_OFF` — a pull-back
still touches what it bit. The louse arms rows 4…8 of eight, the sep 5…10 of twelve, the rhino 4…8 of nine; opened on the art, this level's four attacks are out from rows 6, 5, 5 and 4 (0.60, 0.50,
0.50 and 0.40 s) — for three the record had it exactly right, the fourth was a row early. The rhino's horn comes DOWN through its rows, its tip at ground level in the lion's legs only at the row its
art reaches furthest (`ObjectAnim.contact: 4`, in the row numbers the game plays with): its blow is spent from 0.40 s of its nine 400 ms rows, not 0.30 s — where the picture actually arrives.

ONE STARTED ATTACK, ONE BLOW ON THE LION: a window longer than the lion's own reaction can land the SAME attack on him twice; now every started attack is followed by at most one hit, a second only
from a new gesture (`Creature::lion_bitten` / `note_lion_bite` — `hit_by_lion`'s per-swing budget, this way round). The aim is spent by REACHING him, not by hurting him (**ENGINE LAW**, the user,
2026-12-02: "hitling lion during blinking(iframe) still invoke animation of getting hit and lion is pushable"): a blow that arrives while his grace is holding spends itself on the grace
(`combat::answer_blow`), so the same attack cannot bite him again the moment the window closes. It used to be kept armed — "a reach swallowed whole by his grace spends nothing" — and that is what let one
long `A_ATAK` answer him twice, a bite at the opening of his window and a second one a tenth of a second after it closed: no energy between them, but the reaction's art and its throw-back back on screen
while he was still visibly blinking, which reads as an i-frame that does not hold. A touch-biter re-arms at its next contact (`open_touch_window`).

THE IMMUNITY IS THE REACTION'S ROWS, WITH ONE FLOOR UNDER THEM. After a hit lands, no second reaches the body for exactly ONE window: the hurt reaction's rows, never shorter than
`lion::HIT_GRACE_TICKS` (the property `hit_grace_ticks`, 90 steps = 0.75 s). The lion's immunity is the `A_DOSTAL` length his fight kit carries (`hit_from` counts the same `len_ticks` its art plays
on); a struck animal gets the same law over its own reaction — its `A_DOSTAL` rows at the 4× feed — and while that window runs it answers nothing, bite included. **ENGINE LAW, and a measured one**
(2026-12-02, the user again: "hitling lion during blinking(iframe) still invoke animation of getting hit and lion is pushable"): this level's own numbers do not agree with each other. The lion's
`A_DOSTAL` is nine rows of 200 row-ms — 54 steps, 0.45 s — while the animals the same level ships for him hold 0.68 s (the bird, nine of 300), 0.70 s (the spider, seven of 400) and 1.10 s (the
rhinoceros, eleven of 400). Every animal on the map was authored a longer immunity than the player, and a lion still blinking, hit and thrown again a tenth of a second later, read the whole mechanism as
not working. The floor puts his window inside the band the level already gives its animals; where the rows are longer, the rows still rule, and the reaction's ART and its throw-back stay the authored
length either way. The shipped game recorded a second gate — the contact verb's `[obj+0x102]=30`, 1.5 s at 50 ms an iteration — but never a visual for it; the readable data arms a number and shows
nothing, so this engine binds the invisible window to the animation an eye can see, and the original's number stays noted, unspent.

THE BLINK AND THE I-FRAME WINDOW ARE TWO NUMBERS. The body blinks — drawn every other 50 ms iteration of the original's engine clock — across the window and only that window. Where a reaction can play
— ground, ladder, rope — the two are one count, the reaction's rows; on a ladder or rope the blink ends at the i-frame timeout. Where his body is held by an animation that plays no reaction, they
separate by design: up the rock with the pickaxe (which names no `A_DOSTAL` exit at all) and at a boulder with the stick, the blink is NOT shown while the immunity is stretched over the whole rest of
that animation and HELD there — the climb re-arms a pass at its own `AC_RECT,K_GEN1` row and the window does not run out while the pose plays, so the whole act is the i-frame window. Only a blow that
landed arms it, so a tool at nothing buys no immunity: at `A_KAMIEN_PR`/`A_KILOF_PR` or off the ground the reaction plays, blinks, and its window is its rows and no longer. The stick answers like the
pickaxe although `[A_KAMIEN]` names an `A_DOSTAL` exit at row 1: the player's word over the two tools outranks that record and the boulder work goes on. Under water the window IS shown as a blink —
down there nothing else would say the bite landed — the opposite answer from the rock and boulder, where the tool pose says the act itself. An animal already dying plays its `A_DEAD` whole with no
blink — that art IS the answer to the blow that ended it — while its window keeps running.

AN ATTACK IS AIMED AT THE LION: an animal's body box is as wide as its drawn frame (the rhino's is 96 px) and the reach adds the 40 px the lion's own blow uses, so the rhino bites at 80 px — while its
authored notice said 40. An animal must not play `A_ATAK` facing wherever its patrol happened to be going: **ENGINE LAW**, the first row of the attack state turns the animal to face what it attacks,
and the rows hold that aim (`dir` is 0 while its state runs).

AN ANIMAL OPENS ITS BLOW WHERE THAT BLOW WOULD LAND (2026-12-03, the user, on ZARIA.02's low branch: "parrot freezing instead of attacking"). The reach test that lets an animal into `A_ATAK` must ask
the same question the hit asks. A hit is measured with `attack_box` against `lion_body` — the lion's whole picture box — so an opening that tested only the point of his feet was a SMALLER question than
the blow: a bird flying at the height above his head (the `PARROT` at (500,380) over the walkway at 433) pressed its body into a lion standing on the branch and never let go of a blow, because his feet
were outside its reach while his body was inside it. `creatures::reach_covers` asks his feet OR his middle — the same point the notice and aim laws already use — and nothing wider: the strike box says
where a blow lands, a lion two bodies down is still nothing to it, and the line between a blow and a thrown body stays the animal's own `MELEE_REACH`. Pinned by
`a_bird_flying_over_a_lion_opens_its_attack_on_his_body`; the same reading is what answered the `SEP` beside ZARIA.01's catapult on the opening anchor, where it had watched the lion fly past it.

A RHINO IS MEANT TO BE SEEN COMING. Its record is the only one with a tall, thin notice box — `scope=40,150`: 150 px up and down, 40 along the path — and forty px is INSIDE its own 80 px strike, so
read literally it first notices a lion it is already hitting; its `accel=(180,0)` — the hardest-starting locomotion here (spiders and lizards write 100, seps 110, every one capped at the same 40 px/s)
— was never asked for anything, because a lion walking at 180 px/s spends those 40 px in a fifth of a second while the horn comes out 1.2 s into its nine 400 ms rows. **ENGINE LAW**: a NOSOROG's
sideways notice is floored at its own record's OTHER number, 150 px (`RHINO_NOTICE_PX`) — not an invented range but the one the record already claims, inside the range the level uses sideways (spiders
100, the SEP2 on the terrace 200). A floor, not a replacement: more stays more, and `bounds=1680,1950` stands — it still never leaves its strip. The rest of the aggro census is the records as written:
the lizards carry `scope=20`, SHORTER than their own ~50 px strike, so they never chase — territory, not hunters; the fish has no `scope=`, no attack rows, no bounds — its answer is its body, and
there is no aggro to give it.

THE NOTICE RANGE IS ALSO AN ASK (2026-12-04). Playing ZARIA.02 asked for the other half of the aggro: "sep should attack when lion is on same platform, like on zaria 1" and "snake not 
attacking lion on ground". The engine had the notice box answer ONE thing — walking — and opened a gesture only where the body already reached (`reach_covers`), 47 px for the snake at 
(1190,690). For an animal that walks, that is a hunt: it closes, then it bites. For the still sentries it is a contradiction, because their records write `F=0,0 T=0,0` — nothing ever brings 
the body nearer — and the same records write `scope=100`: a sentry that claims to see a hundred px and answers only what stands on it is a prop with a strike window, which is exactly what 
the level's own ground route met. **ENGINE LAW**: for an animal whose weapon is its body, the authored `scope=` box also ASKS the gesture — the animal's own `A_ATAK` rows, the wind-up — with 
one bound: `notice_range_covers` is the animal's strike box with its SIDE halves opened to `scope=` and its top and bottom left exactly as `attack_box` sets them, so the ask widens along the 
ground a lion and an animal share and never up or down a level neither can touch (a bird 200 px over a lion stays nothing to it, however wide its own scope — 
`a_bird_flying_over_a_lion_opens_its_attack_on_his_body` still stands). WHAT A BLOW REACHES is unchanged, still `attack_box` measured against the lion's picture box: a gesture begun at the 
edge of the notice range is a wind-up the player can see and step out of, and the bite lands where he walks in. Nothing is asked of an animal with something to throw — its throw law 
(`throw_reach_covers`: a clear line, a lion who STANDS at the end of it, `THROW_RANGE`) is already wider than any `scope=` this game ships, which is why ZARIA.01's birds behave as they 
always did. The records this overrides are the walk-less `A_RUN`s, cited in the clause of `run_attack_gesture`; the range is the record's own number, invented by nobody. Pinned by 
`a_noticed_lion_on_its_own_ground_asks_the_sentry_its_strike` — the ask at 90 px, the blow still `attack_box`, the same gesture landing on a lion who walks in, and nothing asked up a level 
it cannot reach — and measured live:

```
cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 1050,690 --steps 400 --script 'w2.2'
```

says `actor 59 starts its attack at the lion 100 px to its left` — the snake's authored range, where the same run used to wait for 47 px — then `the snake hits the lion for 10 at 
(1190,690)`. The accept anchor for the same level's exit route moved with it and was re-recorded: the crocodile now commits at its own notice edge and STANDS through its gesture, so its 
position under the lion's blows holds at (1965,691) where it used to walk in to (1962,691), and its first blow lands before the lion's first wind-up instead of after it. The lion's damage, 
the 16 blows that end the crocodile and the level's ending are unchanged — `ok zaria-02-open` and `ok zaria-02-rest` never moved.

A LION HANGING FROM A RUNG IS NOTHING TO ATTACK; A LION IN HIS ARC IS (2026-12-04, the user: "sep attacking when lion is on ladder but shouldnt"). `Creature::step` is now told how the lion's body is committed this tick — `LionStance::Standing`, `Hanging`, `Airborne` — as ONE value, because the two unsupported cases are different questions and a bare `grounded` flag conflated them: `Lion` carries no `grounding` while a hand is on a rung, and none in mid-air (`Lion::gripping` is the grip state itself). `gesture_is_asked` refuses the first and keeps the second exactly as the strike window has always had it. The reading: a body on a ladder or a rope holds itself off the level's ground, out of the band every walker's and sentry's records were written for, and no record gives an animal a word for striking up there; a lion in his jump arc is still met, because a bite is a contact and contact never needed the landing first — that is the 2026-11-30 law of `throw_reach_covers` and the bite, unchanged, and `a_lion_in_his_arc_is_still_a_bite` now pins that boundary beside the new one. Widening the refusal to the air was considered and DECLINED: it would quietly make a hop an escape from every animal in the game, no report asked for it, and the three ZARIA.01 opening anchors — where the SEP's and the lizards' blows land on the lion's launch arc off the cat — are byte-identical through this change, which is how the decline was checked rather than argued. The refusal is of the ASK only: a gesture already under way is still measured in its own strike window against the lion's picture box, so a blow the player let the animal begin before he reached for the rung still lands — what the machine will not do is COMMIT a new gesture to a lion hanging there. Pinned by `a_lion_on_a_ladder_is_nothing_to_attack_until_he_stands_again` (the same body at the same height, refused while `Hanging` and asked the tick it stands) and by the air test beside it; measured live:

```
cargo run -q -p ll_game -- --level zaria-02 --mute --climbs-down --spawn 200,270 --steps 900 --script 'i0.2,u9.0'
```

— the lion grips the ladder at (206,307) and hangs on it; `actor 55 starts its attack` is heard ONCE, before the grip, and that gesture lands its blow as above; nothing new is asked while a hand is on the rung, and the next ask comes only when he has climbed on to the ledge and stands.

A DEATH RECORD CARRYING ITS OWN `F` WORD SAYS: THIS BODY IS NO LONGER STANDING. `SEP.MOV`'s `[A_DEAD]` writes `G=0,70` and eight rows of `F 0,-70` — the only animal death record here with a vertical
word of its own, and the one whose art (`sep_death`) IS the bird under a parachute. **ENGINE LAW** ×2: (1) what is read from that word is the FACT, not the direction — taken literally a `-70` written
by every row carries the bird off the level, and the `T=20,30` beside it would hold the fall to a 30 px/s crawl the art has no need of — so the body is let go of the surface it died on, that surface
is asked not to catch it on the way past, and it falls under the `G=0,70` that same state writes, still cycling its dying art; (2) the state's clock ends the dying ART and gravity ends the falling
BODY — not one clock, and taking the shorter blinked the bird out mid-air: its 14 rows run in 1.6 s at the ÷4 row clock while its perch stands some 165 px above the path, and two seconds of falling is
the difference. A body in the air is never `dying_finished` — the map's bottom edge, or real ground, ends it. An ALIVE animal fallen into a pit is put back on its post: the level's hazard answered,
not a death. And a jump word says which rows repeat: `SEP.MOV`'s `[A_DEAD]` ends `-12,400,GOTO_REL -3`, so rows 1…10 play once on the way in and only rows 11…14 cycle, the four frames under the open
parachute (`Tempo::LegacyLoopFrom`); cycling the whole list put the bird back on its feet in mid-fall.

AN ANIMAL'S RECORD CAN CARRY ITS OWN PICTURE, and the list shape says such a line is the ENTRY'S CHILD, not a placement: `PICT,panc.seq,20,29` inside the rhino's record is kept with the entry that
carried it (`Placement::attached_to`, cooked position = parent + offset, FORMAT_VERSION 18). It belongs to the animal's END, not its back: never drawn while it walks, never at the coordinates its line
names — it is drawn where the animal is DEFEATED and stays there (`World.left_behind`). WHERE is answered by the animal's own art: its `A_DEAD` ends by throwing the body off and leaving the armour on
the ground, and the picture's art fits pixel-for-pixel into frame 9, the LAST frame that still draws it; the picture anchors bottom-centre at the creature's feet line, offset and mirrored as those
death frames orient it for the face it died in — −20 unmirrored facing left, +20 mirrored facing right, the record's `PICT,…,20,29` measured for the face it was authored in. **ENGINE LAW** is only the
reading: the picture belongs to the end of the animal's art. The bird's `POCISK` child (FORMAT_VERSION 23) is ammunition, not a picture — `attached_pictures` is scoped to `PICT`, because a bird that
dies does not leave its egg down.

A BODY THAT WALKS NOTHING AND ARMS A STRIKE IS STILL AN ANIMAL — A SENTRY (2026-12-03, ZARIA.02). The animal/prop line above asked what a body can walk, and the ZARIA.02 census found records that walk
nothing and arm a bite instead: `SNAKE.MOV` `[A_RUN] BY_TIME F=0,0 T=0,0` with `[A_ATAK]` armed `-4`…`-8` (`ATC_ON` row 4, `ATC_OFF` row 8), `scope=100`, `energy=60`, `damage=10`, and degenerate
`bounds=` — the post, not a strip. Read literally those bodies were props, and a lion walking into a coiled snake at (1190,690) walked through it: the level's own ground route standing in the middle of
its exit path. **ENGINE LAW**: an armed strike window is an animal's word, and it outranks the locomotion test — the binding-invariant order, playability and consistency over a literal reading; the
records cited as the reading this overrides are the walk-less `A_RUN`s themselves, and they are cited in `creatures::is_actor`. The still shape adds nothing invented: no edge rules, no patrol intent,
the head turns with the notice law and the body keeps its post, and the strike re-aims by the existing gesture law (`a_still_sentry_is_an_animal_and_keeps_its_post`,
`a_still_sentry_turns_to_the_lion_and_bites_from_its_own_rows` — the bite pinned to the record's rows, not the fallback window); the range in which that gesture is ASKED is the notice-range paragraph  every case that meets it: TUNGA2.12's twelve `ZWIERZ`-named
above, which is what makes this shape answer the level's ground route rather than only what stands on top of it. One rule, every case that meets it: TUNGA2.12's twelve `ZWIERZ`-named
snake sentries and SADES.06's `MEWA` at `scope=0` were props before this and are animals now, exactly as their records count them.

A BLOW ANSWERS WITH THE REACTION THE RECORD NAMED FOR IT (2026-12-03, ZARIA.02). CROCODIL.MOV names two hurt states by the blow that raises them: `[A_DOSTAL_KOKOSEM]` raised by
`A_DOSTAL_KOKOSEM(1)=K_GEN3`, `[A_DOSTAL_MIECZEM]` by `A_DOSTAL_MIECZEM(1)=K_GEN4`. The engine already tells those hits apart at its hit sites — a thrown body (`thrown.rs`), the blade and the
armour (`combat.rs`) — so `hit_by_lion` carries which kind landed and the reaction played is the record's own for that kind: its state, its rows at the object row clock, its own `sample=` word. A
record that names none — every other animal shipped — answers both blows with its plain `A_DOSTAL`, exactly as before; the death is not varied. `zaria_02_s_crocodile_answers_each_blow_with_the_reaction_it_named`.

## The fish — met by the body, drawn at the water line

The two RYBA in the pool write `damage=20` and ONE art state, `A_RUN`. No attack rows means no strike window and no attack box — and an authored number never asked of anybody is a number the level
wrote for nothing. **ENGINE LAW**, a small one: an animal with `damage=` and no attack state is met by its BODY (`Creature::bites_on_contact`); an animal with attack rows is still only ever asked at
their strike. A lion pressed against a fish is drained once per contact, not per blink. In the water the lion's own states hold his body (`F=0,0 G=0,0`, rows under `lock`), so the bite costs energy
and does not interrupt the plunge — the original's hit line is the same whether the reaction runs — and under water the window is still shown as a blink. The fish are only there to be met once the
lake's supply is cut.

Their loop is a SPOT loop, not a side swim: they hold their post, are never mirrored (the loop turns the fish itself), and draw by their water line — the bright-teal ring each frame paints (baked as
`frame.water_line`) pinned to the placed spot; ring-less dive frames get a virtual ring and visibly sink back instead of teleporting. THEIR LEAP IS DRAWN 25% TALLER than the frames pack it, and only
the fish rises (`SWIMMER_LEAP_STRETCH` = 0.25): the frame is SPLIT at its ring row (`swimmer_parts`) — the rows above are the fish and rise by `ring × 0.25`, the ring row and its ellipse stay exactly
where the placement put them. That row IS the pond's surface at that spot, so lifting it with the fish floats the fish's own splash above the water — an early version read 15 px above the pond, which
is what the player reported. The art's own apex is 94 px above the water for the first fish, 83 for the second; surface frames move ~2 px and read unchanged, apex frames rise 23 and 21 more, and green
and teal pixel counts match the old build at every step — the same frames, the fish higher, no new art. The authored curve, phases and row clock are untouched, and physics takes no part.

## Balloons — +32, never past 100, and met at the picture

Six `BAL` on ZARIA.01, on the reference's shipped pickup path: the pickup is skipped outright at full energy, it gives +32 and never past 100, and its authored `A_DEAD` (`bal_dym`) is the pop. The pop
is a STATE of the placement, so it is drawn as one — the row its animator reached, read out of `A_DEAD`, the state the balloon body says it shows; reading the placement's first state instead drew the
balloon itself shaking. TWO OF THE SIX HANG IN THE LEVEL'S OWN WATER — (1270,460) in the middle fall's column, (990,608) at the lake's near edge — and wait with everything else the level put in that
water until the supply is cut (the same one predicate and release as the fish and the spider); with the falls running there is nothing at (1270,460) to pop, and after the cut, at `--energy 60`, the
meet answers "the balloon at (1270,460) pops: energy 92" — while the same run without `--energy` pops nothing, as the original does.

WHAT HE MEETS, for every balloon, box, fruit and tool: his box and the box of the PICTURE the level placed (`boxes_hit` with `object_picture_box`). **ENGINE LAW**, a deviation said out loud: the
shipped pickup code asks a balloon ONE point, `pos` + (10,10). A point is not a thing a player can aim at, and one placement is what that costs: the balloon east of the three rolling stones is a 24×49
picture over the east end of the ledge at (1402,231)–(1546,232), and the level's ground puts nothing under its point — the valley floor is 400 px below. Asking the picture is what makes walking off
that ledge pop it. The geometry, the other way: that balloon is NOT reachable by jumping the 82 px gap east off the terrace at (1322,283)–(1460,284) — his arc (apex 113 px, 140 px/s of air) carries
him into the terrace at (1427,180)–(1658,190), which catches him one body above the balloon. If that route is wanted, the jump has to change, not the meet.

A FRUIT THE LEVEL HANGS UNDER A BRANCH IS MET AT THE BRANCH, NOT AT THE FRUIT. `POCISK` names its rest state `A_WISI` — Polish for "it hangs" — and says so three times: the row is one held frame
(`0,0`), its `physics` are `gravity=(0,0)`, and its gate is `K_NEVER`. ZARIA.02 writes that state for 21 of its 23 coconuts, and two of them hang UNDER a branch: (186,499) and (210,503), 101 and
104 px below the surface the level draws as the line (117,384)…(456,399) — the branch that stands by the ladder at (180,245) under the SEP's tent (the user, 2026-12-04: "coconuts below branch near
ladder close to SEP can be collectable without touching, by walking in platform above"). **ENGINE LAW**, and no new number: at load a fruit in that state is asked whether the level's OWN ground
polylines cross over it (`surface_over`), and if one does, the same body band is met a second time AT THAT SURFACE. ZARIA.02 answers the question by itself and separates cleanly — of its 23 fruit
five have a surface over them (three at gaps of 1, 2 and 5 px, the two under the branch at 101 and 104 px) and the other eighteen have nothing above them at all, so they stay what they were: fruit
the lion must reach himself. Pinned by `items::tests::a_fruit_hanging_under_a_branch_is_collected_from_the_branch`, and measured through the window: `--level zaria-02 --spawn 122,383 --script 'w2.5'`
walks the branch once and the log ends `collected coconut at (148,408) … (161,413) … (173,411) … (192,512) … (216,516)` — five fruit taken without the lion ever coming near the last two. Before
this, that walk took three. The same reading over ZARIA.01 finds five of its fruit under surfaces too (two 130 and 136 px under the shelf at (70,380)–(149,395), three at 3–6 px); none of that level's
accept routes walk those surfaces, and its anchors do not move. The zaria-02-climb route does: walking the branch west to the foot of the ladder — the log grips it at (234,385), on the branch line — now
logs `collected coconut at (216,516)`; the route stands on the branch the fruit hangs from, and that is the ask met. Runtime platforms are not in that reading — a fruit hanging under a grown plant is met
by reaching it, as every other fruit is.

## Boxes and powers — what is authored, what is readable, and what is the book's

The question-mark boxes (`SURPRISE`, two: (680,450) and (1720,250)) are authored pickups on the original's own pick verb, met by the same picture-box test as fruit, tools and balloons — which is how
the one at (680,450) is met: it hangs 228 px over the ground, and he opens it falling past it.

WHAT A BOX GIVES IS AUTHORED ON THE BOX, AND HALF OF IT IS NOT READABLE. The roster writes property lines under each placement — `sample=19`, `effects=CCA`, `count=1` — and the class's property reader
(`LEO.EXE` `0x3e5e0`) reads exactly those four words into four fields: `sample`, `effects`, `count`, `div`, defaulting the last (absent or ≤ 0 becomes 1). The cooker carries the record verbatim as
`PlacedObject::power`; the two boxes come out `19/CCA/1/1` and `19/CAFG/1/1`. WHAT THE LETTERS MEAN IS NOT READABLE, SO THE POOL IS STILL THE BOOK'S: each pick takes one letter out of `effects=`
(`strlen × rand / 0x7fff`) and sends the player object `letter - 'A'`; that signal, id `0xb`, has exactly ONE sender in the whole EXE — this class — and the player's answer to it has not been traced.
Across the shipped rosters the letters used are A(54) C(51) F(14) G(14) E(9) H(1): six of them — and six is exactly what the game's instruction book lists: health restoration, an additional life,
invisibility, invincibility ("the predator's armor"), flight, inverted controls. Six counts is not a reading, so the engine draws from the book's list and carries the letters without believing them;
naming them is open RE work. THE CHARGES ARE AUTHORED TOO, AND THE SHIPPED NUMBERS ARE SMALL: over all 50 `SURPRISE` placements, `count=1` ×44, `count=2` ×5, `count=3` ×1. The five are the
`run1/2/3.mov` boxes of the RAN running level — also the game's only five writing `div=` (`3` ×4, `2` ×1), the book's "the same effect is shorter on the RAN level"; the three-pick box is `kad3.mov`
(KADMAR.07). Nothing authors more than three picks: a box is not a dispenser.

A LEVEL HONOURS ONLY WHAT ITS OWN ROSTER SUPPORTS (`power_effects`): flight belongs to a propeller the level has to place — `SMIGLO`, given by the shipped rosters to the KADMAR levels only, the book's
"this effect is only accessible in KADMAR I". ZARIA.01 places no prop, so its boxes change the lion: his health, on the balloon law (the same +32, the same refusal at full energy — so at full energy a
box is never a dud, it gives the other thing); one more of the lives the interface counts; invisibility; the predator's armor; or his controls turned round. THE THREE TIMED ONES ARE **ENGINE
NUMBERS**: the book's "approximately 7 seconds", since no readable word carries a duration — 840 steps of the world's clock. INVISIBILITY answers for animals only — their blows and bodies take
nothing, their thrown bodies too — while the water, a fall and a pit still take him, exactly as the book says; while it runs he is DRAWN as the book says, his outline and nothing else. THE ARMOR goes
both ways as the player confirmed: the animals never reach him, and his own body ends theirs — "defeats enemies just by touching them once" carries the animal's own authored life (the rhino's 60, the
bird's 40), so one touch does end it; the meet is the animal's own reach box against his body, the only touch this level's geometry has since solid bodies push each other apart, and the `ARMOR_TOUCH`
id is one hit per animal — "bosses may still require few hits" needs a class that says it is a boss, and no readable data does. TURNED CONTROLS reach the player's hands and nothing else: the effect is
applied ONCE, in `steer_input`, to the direction he steers with and the aim that comes with it — walk, facing and where a blow points go the other way — while a jump, a swing and a throw still go
where he pressed them, the tool key he holds stays held, and the up and down of the level's ladders and ropes are places, not directions, so untouched. **ENGINE LAW** in its extent: the book names the
effect and no readable word says what it covers. Ask for one effect by name with `--power health|life|invisibility|armor|inverted`, fix the draw order with `--seed`, start the level under one with
`--under` — what an effect DOES must be verifiable without finding a box first.

A BOX SPENDS WHAT IT WAS AUTHORED, AND POPS BEFORE IT PICKS AGAIN. The box carries the level's `count=` as picks and the pick verb's own cycle: `A_IDLE` answers the meet signal `K_GEN1` with `A_WAIT`,
and `A_WAIT` ends at the level's `time=350` and returns to `A_IDLE` — a box with a pick left is ready again 350 ms later, and one meet can never spend two. What the pop DRAWS is nothing of its own:
that state's single row is the pacing hold `0,100`, so the box holds its last picture. When the last charge is spent the box goes — what the original's `-1` in any object's energy field does.

THE BOX TURNS AT THE CROWN'S CLOCK: `SURPRISE`'s `A_IDLE` is 31 rows of 200 — row for row, count for count and duration for duration, the same turn the level's crown writes for `A_TWIST` — and both
ride ONE turn clock: 31 rows of 50 ms, one turn per 1.55 s (`Tempo::Cycle(anim_seconds)`); both numbers are sums of the rows the level wrote, not a speed someone chose. A prop's rest loop used to be
read as milliseconds exactly as written — the same picture four times slower (6.2 s) than the thing whose turning it is. The turn is a state of the placement, so it stops while the box is spent on a
pick and goes on afterwards. THE CROWN AND THE BOX SHARE NOTHING ELSE: the crown's turn starts at the touch and never ends, the box's is its rest state running from the level's first frame; what they
share is the clock.

THE LIFE COUNTER IS ONE DIGIT WIDE. `hud_cyfryd` is the authored `cyfryd` strip asked for a single value — the belt's fruit count is a different field drawn two glyphs wide (`hud_cyfry_m`,
`{fruit:02}`) — and the life-granting reward had no ceiling. **THE BELT'S PARTS ARE ASKED BY ROLE, NEVER BY ONE LEVEL'S NAMES** (2026-12-05, the user at ZARIA.02: "hud not works propertly, not
showing amount of lifes and seems not show coconuts, should works same as zaria-01"). The names are not a shared vocabulary: the cook spells a belt sheet by the record stem the level's own `belka.des`
carries, and each level spells its digits its own way — ZARIA.01 `CYFRYD`/`CYFRY_M`, ZARIA.02 `LITT`/`LITM`, RAN.01 `litm`/`ikoko`/`crown` (§the belt in docs/asset-pipeline.md). Matching the
 literals was what made ZARIA.02's interface lose both counters: `present::hud_sprites` asked the two names ZARIA.01 writes, found no belt part, and drew nothing there while the energy meter and the
item slot drew normally. The seam is a ROLE for every part the interface uses — the lives digits, the fruit digits, the meter, the slot frame — and a level's naming is its own; a part no role names
stays undrawn, and a part that has no role has no caller: `hud_crown` is still asked by its own name because nothing draws it, and that is pinned so a future "crown in the corner" is a decision, not
an accident. What a belt DOES once found is unchanged by this, and so is the fruit count's own condition — it draws when the slot holds a fruit, exactly as ZARIA.01's has all along, which is why the
report's second half ("seems not show coconuts") is the same missing part, not a second law. Pinned by `the_belt_of_the_level_that_names_its_digits_differently_draws_the_same_numbers`: ZARIA.02's
belt is loaded from its own manifest and must draw the same 9 interface items ZARIA.01's does — on the unfixed tree it fails `left: 0, right: 1`. The picture itself is not pinned as a golden: the
`--shot` anchors are rest-frame shots and the belt is drawn only in play, which is why every anchor hash held across this fix. **ENGINE LAW**: nine is the most the counter holds (`MAX_LIVES`), and a box offering a tenth life refuses it exactly as it refuses a
balloon at full energy — `draw.give` moves down the level's own roster and the box hands over something else instead of wasting itself. ZARIA.01 cannot reach the ceiling: its boxes write
`power.count=1,1` (`--easy` doubles them to `2,2`) and the level starts the lion at 5 lives, so the most this level can add is four, landing on nine exactly. The cap is on the counter, not the reward:
spending a life opens the offer again. NOT YET HERE, as open work: flight (needs the `SMIGLO` prop and a KADMAR level), any screen mark for turned controls (nothing readable says how the original
showed them, and this engine changes no picture for them), and what the six letters really are — the only thing between this engine's book-authored pool and the per-box pool the levels actually wrote.

## Lives and death — the line, the cost, and the cut

Two things spend the lives the interface counts, and they are ONE law (`lose_a_life`): running out of energy, and falling past the line this level puts out of its own world. The line is NOT the bottom
of the picture: `ZARIA1.DES` writes `main_back=2` — `plan1.pcm`, 2 240×700 — and the shipped law measures the line 500 px below that backdrop, so here it is y = 1 200, half a screen below anything
drawn. Every level measures its own art (the reference's census prints 3 500 for SADES.06, 1 074 for ENA.03), and no `.DES` writes a line. A body leaves what the player can see and keeps falling —
which is what makes a pit read as a pit — and only then is the life spent: the next starts at the last spot he marked, energy back at the level's number. At zero the count stops and says so in the
log; the frame that hands a finished run back to the menu is not here yet. The reference tested this law on THIS level: five falls and the interface reads `4,3,2,1,0`, then the run ends.

WHAT A SPENT LIFE LOOKS LIKE is the lion's OWN authored animation, shown the way the original shows it: the screen goes BLACK and he deflates like a balloon at its CENTRE — a cutscene, not something
watched inside the level, its frames scaled to the same fraction of the screen they held on the original's. It is his `A_DEAD` on the `death` sheet: 31 rows of 400 units each, tail looped to the
state's own exit row. The record says its ways out — `A_DEAD(33)=AC_TIME` is its length (the ÷4 row clock, ~3.3 s of its 31 rows) and `|K_ANY` a skip, honoured by any key. The cut PAUSES the level —
animals, water and props hold their places — exactly as the original's black scene does, and in front of it no key, no weight and no animal moves him. A lost life is heard with a tune of its own
(`music/death.mod`, 14.8 s), and a cut stopping mid-tune reads as a picture cut off: the deflation is held to the tune's length by REPEATING the state's own tail loop until the tune ends — 151 rows
over ~15.1 s — every row still the authored 400 units, one pace from the cut's first row to its last (`stretch_deflation`). THE CUT'S LENGTH comes from repeating its own loop, never from holding rows:
settling the second half on the tune's tone grid was built, measured and REJECTED — the tune strikes a grid 720 ms between tones and its settled loop really is two poses (his back up at frames 24, 28,
32 of `death`, each a third taller than the streaks round them), but a tone every 720 ms over a four-row loop is a row every 360 ms against the 100 ms the first half runs at — a visible switch into
slow motion half way through. The tune keeps its length and the animation its pace; they meet at the cut's ENDING.

THE SECOND HALF OF THE CUT TRAVELS: frames 20…30 of `death` are streaks — his head at the RIGHT edge of the box, fur streamed left — drawn to go somewhere. The puffing half keeps the centre the
original framed it by; the deflated half is carried right at `DEFLATION_CARRY_VIEW_PER_S`, a share of the PICTURE per SECOND of its own animation — not of the cut's length (that belongs to the tune,
and a travel measured against it crawls), not from the moment the life was spent (that puts a jump on screen), not per row (a deflated row is no longer one length; a travel counted in rows would speed
up and slow down with the tune's beat). The carry starts AT the first deflated row, `DEFLATION_STREAK_FRAME`, where the cooked box stops being a body (42 px tall) and becomes a streak (13 px); its
limit `DEFLATION_CARRY_VIEW` is reached with the longest cut this level has. Measured off the frames: his centre holds 316 px as the air goes out, then walks 369, 422, 465, 556, 622 through the
deflated half, past the right edge of a 640 px picture, at one speed whatever length the tune gave the cut. During the cut the level's tune and standing water are off the mix and nothing else plays;
when it ends the tune returns only because the player has it on, and every spent life plays the SAME tune over the SAME 151 rows — the holding always starts from the state's own rows. A measured run
budgets the cut: step and script clocks keep moving while it plays, so a scenario crossing the pit again must budget one cut per crossing — four falls from (300,650) answer "the lion is down out of
the level: 4 lives left" down to "1", and the world comes back with him at (300,650), energy whole.

## Crowns and checkpoints — one turn, one spot, one law

The crown (`KORONA`, one: (1510,620), in the leaves above the path at the rock's foot): its own record is the whole law. `A_IDLE` is ONE frame held behind `K_NEVER`, and its only transition is
`A_TWIST` on `K_GEN1`, the meet signal the cook's own field docs spell "contact with the lion" — the same condition the reference build grounds on BALONIK, DRABINKA, KATAPULT and KORONA. `A_TWIST` is
31 rows of 200 ms at the row clock every other time-fed object state rides (`TIME_FEED_SCALE`), and it writes NO gate and NO transition of its own: reached, the crown turns, and keeps turning, one
turn per 1.55 s, for as long as the level runs (and it is that 1.55 s the question-mark boxes ride). Its `A_DEAD` names NO frame at all: the crown is never taken. Its rest state is gated, so the
set-piece machine must not own it — one owner per placement, or the placement holds the crown on its rest frame while a separate animator runs the rows unseen.

**ENGINE LAW**: what it marks is a CHECKPOINT. The touch writes the crown's spot into the game's respawn point, and a life spent — at zero energy or in the pit, one law (`lose_a_life`) — starts there
instead of the level's start. The level put the crown where reaching it costs a hop: walking past it never touches it — its picture is above his head.

## The end of the level — the data splits the level's two vultures

`SEP` at (300,450) dies as an animal does: 13 rows of its own `sep_death`, no gate. `SEP2` at (2120,200), the one above the rhino, has an `A_DEAD` of ONE row of its own walk sheet behind `K_NEVER` — a
condition that never fires. That is a HOLD, not dying art: beating the last one is not a KILL; the animal stays where it stopped and the level answers instead (`Creature::death_holds`;
`dying_finished` never fires for it). What it answers with is the lion's own `A_ODLOT` (`seq=end`) — the vulture taking him off. His record describes the whole scene: `lock` on every row until the
`unlock` at 20, `G=0,0` (his weight is not his own here), `T=30,30`, `2,300,RDIR` turning the pair right, one way out — its own length (`A_DEAD(32)=AC_BREAK_NEXT`): 32 rows of 300 ms at the ÷4 state
clock, 2.4 s of flight, its last rows ping-ponging 28, 27, 26, 27, 26 — a wing-beat, not a rest. The frames ARE the two of them, so the animal's placement stops being drawn at that moment: one picture
of one event. Up to that moment its own states are what the player sees — a gated rest state is what makes a set-piece machine, but it is an ANIMAL and nothing takes it over (`gadgets::is_gadget`); a
machine that once claimed it held the level's last vulture on one standing frame while its body went on chasing and hitting him.

**ENGINE LAW**: the script stops at that `A_DEAD` and there is no end-of-level screen to hand him to, so when the rows have run out nothing is asked of him — no key, no gravity, no grip
(`Lion::departed`) — and the last row of the `end` sheet, the two of them gone, is what the level keeps showing. Nothing else changes: walk into the first vulture and it still dies in the open. The
end film is asked for the tick the departure's rows are done — the level's ending is ONE cut, 2.4 s of flight then the film, nothing between; a held beat was built there as a guard and removed,
because a still in the middle of a wing-beat is a stall and a guard bought for one bug still costs its seconds every time the chain plays. The held last row (`departure_end`, `Tempo::LegacyHold`)
stays as what is drawn while the film opens, and for runs that frame no film at all. A carried body does not walk, and every animal stops chasing a lion who has left. Why the last vulture looks quiet
from below is its record: `scope=200` and an `A_RUN` of `by_x` rows — it falls to its ledge, patrols its authored bounds (2060..2200) and bites anything inside that range, but a lion 400 px below is
outside it, and a patrol with nothing to notice has no attack, only the walk. The plain win scenario is timing-critical (a stunned lion swallows the next press), so it is checked under `--under
armor`, which keeps the blows off and loses no press.

A DEATH'S `GEN` WORD CAN BE THE LEVEL ENDING ITSELF (2026-12-03, ZARIA.02). The other way a level ends is read off a creature record, not the lion's: ZARIA.02's CROCODIL.MOV `[A_DEAD]` writes
`GEN AC_XCHG_LEVEL` on its last row — the level's own word to change the level, carried through the cook as `ObjectAnim::signals` (FORMAT_VERSION 39) because the signal table is part of the rows, not
an afterthought beside them. When an animal whose death carries that word has finished its dying rows, the world raises the word (`World::level_change_asked`) and the run-state mirror answers it as it
answers a departing lion — end film asked, then the chain — with no `A_ODLOT` and no lion taken off anywhere: for this level the animal's death IS its ending, said by the level itself
(`zaria_02_s_crocodile_death_asks_to_change_the_level`, `a_level_change_word_ends_the_run_without_a_departure`). A measured run has no film and frames none (the determinism law), so it lets go of the
window at the word — that is the accept route's end line, `scripts/recipes/zaria-02.sh`. The vulture half of this section is untouched: ZARIA.01 still ends by its `K_NEVER` hold and its `seq=end`
flight, and the two ways are just that — two ways, each read from the records that name them.

## The climb — pace measured off the art, and the palms it is not

A PARKED ladder or rope (its `K_NEVER` gate) offers its extended art box as a `ClimbZone` — the same ±18 px offer window as the trigger slack. WHO MAY ASK A STOWED LADDER IS THE SAME TEST AS A ROPE:
the body meets the hanging art — he stands up to it, or he jumps up to it from the platform the level puts under it (2026-12-04, the user: "ladder near sep still not roll down on touch", then "ladder
should roll down by jump from platform below in case of ladder below sep"). The engine had read ZARIA.01's opening as a law — its first route reaches that level's ladder flung off the cat at x=300, so
only a launch arc unrolled one — and the record overrides that reading here, which is why this law is now the shared one: ZARIA.02 writes no `KATAPULT` at all, and its ladder at (180,245) hangs its
stowed bundle at (190,247)-(232,295) (the rest frame of `drabinka_drabk`, 42×48 at `source_anchor (-10,-2)`) exactly one held jump above the ground line (117,384)…(456,399) that level draws under
it — from its 384 the apex this build measures, 113 px, carries his feet to 271, inside that span — and that ladder lets down to 339, a column the same platform stands inside. Its other ladder,
(1350,505), is stowed across the walkway at (1294,569)-(1361,569): standing there asks it, it lets down to 675, and the climb up it ends at the terrace edge (1368,513). Pinned by
`a_body_that_never_meets_the_ladder_asks_nothing`, `the_jump_from_the_platform_below_rolls_down_the_ladder_under_the_sep`, `a_lion_standing_at_its_foot_pulls_it_down`,
`a_jump_tap_asks_the_rope_and_the_ladder_alike`, `the_catapult_launch_arc_unrolls_the_ladder_too`; the measured chain is
`cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 1345,569 --steps 500 --script 'i2.5,u2.5,w0.8'` — its log says `gadget drabinka triggered`, then
`lion gripping the ladder at (1345,569) at 45 px/s`, and his foot line runs 569 → 514, the terrace's own height; the same words come from
`cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 210,384 --steps 500 --script 'i0.3,j0.6,i1.2,u1.5'` at the ladder under the SEP. **A LADDER OVER A FALL IS ASKED AT THE LEVEL IT HANGS
FROM, NOT FROM A FLOOR THAT COULD NEVER USE IT** (2026-12-05, the user: "ladder behind snake still fallen on jump from ground" — the third report of this one ladder; 2026-12-04's "ladder back to
snake can be scroll down from the grown, it should be possible only from platform above" and its clarification "only body touch from above" were the first two). A let-down ladder is a route between
two levels; asked where it can be no route, its 0.675 s of `A_DROP` is paid for nothing. The level's own geometry is the gate (`gadgets::ladder_asks_from_below`): a body at or above the bottom of the
ladder's art is met where the ladder hangs, and asks; a body UNDER it asks only where the level puts ground within one held jump beneath that art — `lion::JUMP_APEX_PX`, the measured 113 px, the same
number the jump law's own window holds (the analytic v²/2g was rejected: it disagrees with that window). ZARIA.02's three ladders are decided by that measurement: (180,245) hangs its bundle 247…295
over the level's platform `(117,384)…(456,399)` — 93 px — and (1350,505) hangs 507…555 over the walkway `(1294,569)-(1361,569)` — 14 px — so both answer exactly as 2026-12-04 asked; the one at
(1590,490) has the ridge it hangs onto `(1368,513)…(1656,509)` running THROUGH its art while the nearest surface below its bundle is the valley floor `(1596,687)…(2289,691)` — 147 px, past one jump —
so a lion on that floor asks nothing however he jumps there, and a lion standing on the ridge, inside its art, is answered. What this narrows is the sentence above — "he jumps up to it from the
platform the level puts under it" — read as ANY platform below; that report's own two routes are what it meant, and both still answer. A rope keeps the unchanged ask: let down it brings its own line to
the body that touched it, so it is a route from wherever it is met (ZARIA.01's rope at (525,525) is asked at the foot of an arc, not from a platform). Pinned by
`the_ladder_behind_the_snake_is_asked_from_the_ridge_it_hangs_from`, which reads the level's OWN ground out of its manifest — with the gate removed it fails "a body at (1621,574) — its own jump off the
valley floor — rolled this ladder down" — and by the live halves of the same commands:
`cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --spawn 1621,600 --frames 900 --script 'i0.5,j0.6,i0.6,j0.6,i0.6,j0.6,i1.0'` logs NO `gadget drabinka triggered` at all, while
`--spawn 1621,470` (the ridge) logs it and `--spawn 1330,567` (the walkway) logs it. The family's other pins now say which sky they ask against (`gadgets::tests::no_ground`), so a level's say is the
only variable left in the pins that read a real level. Up/down inside the zone swaps the platformer laws for a steady hand-over-hand climb: no gravity, the body drawn onto the rung column.

THE CAN'S WORD ENDS AT ITS FAMILY — A POUR NO LONGER ROLLS A LADDER DOWN (2026-12-04, the user, of the ladder under the walkway on the way back from the snake: "ladder back to snake can be scroll down from the grown, it should be possible only from platform above"; asked which ask to keep, their word: "only body touch from above"). THE SUPERSEDED READING, this paragraph's own predecessor spelled it: the walkway pour at (1330,569) answered the ladder at (1350,505) along with the sign and the plant below it — the record's gate read as the can's, because `[A_UP] WAIT K_GEN1` names the can's condition. The record's spelling stands; the ask was never the water's. A word that opens every machine in the level is not a word: `gadgets::is_cans_machine` refuses `DRABINKA`, and the can's family is what the can owns — plants that grow, signs that teach. The body's half is unchanged and was shipped the same day as this level's SEP law (the paragraph above: who may ask a stowed ladder — standing on the platform it hangs over, or up from a jump below it), so "only from platform above" is that geometry, not a new gate. Pinned by `the_can_answers_only_its_own_machines_and_no_other_placement`, which names `DRABINKA` among the machines wound for another body, and measured at `cargo run -q -p ll_game -- --mute --level zaria-02 --no-creatures --give "watering can" --spawn 1330,569 --frames 700 --script 'i0.3,e0.2,e0.2,x0.3,i1.0'`: the body logs `gadget drabinka triggered` on its own, and the press answers two machines, not three — `gadget ztabl answered by the level's pour`, `gadget jbranch answered by the level's pour`. No accepted route pours a ladder, which is why no anchor moved.

THE LET-DOWN RUNS AT TWICE THE RECORD'S ROW CLOCK (2026-12-04, the user, from the same play: "ladder near sep have little lag since ladder roll down"). Nothing was broken in the machine — the complaint
is a wait, and the wait is the rows. `DRAB.MOV`'s `[A_DROP]` is nine rows of 500…200 source ms = 2 700 ms, 0.675 s at this engine's ÷4 row clock (ZARIA.01's eight-row ropes: 0.625 s), and NOTHING is
climbable before those rows END: the `K_NEVER` park is the extended art, so until it is drawn there is no rung column to grip — `climb_zone` asks `parked`. Measured at ZARIA.02's ladder at (180,245)
with Up held through the fall: the ask at presented frame 24, the park and the grip at frame 65 — 41 frames, 0.68 s, the rows exactly. There is no earlier grip to be had for the asking: the rung column
IS that extended art, and mid-fall the drawn column's bottom still stands tens of px above the platform he is on — only the 56 px slack of `in_reach` reaches it, for a row or two, and it would hand him
a column whose rungs move under him. So the answer is the clock, not a new state: `LETDOWN_SPEEDUP` (the property `letdown_speedup`, the code's 2.0) re-clocks that one state — `Gadget::row_feed` is the
row clock `current_frame` draws at, the span the state's hand-off is measured against, and the scale its `sample=` word is asked at, all three read from the live state so they cannot disagree. Same
nine frames, same order, same number, `drab.wav` still on its second row, in half the time; the park still lands on the LAST row because that is the art. The licence is the one the climb's own pace has
always taken on the rows that draw it (the next paragraph: pace is travel per cycle, never the pose clock) — and it is bounded the same way, by what the rows still read as. The record's rows are
500/400/400/300/300/200/200/200/200 source ms: 125…50 ms at the ÷4 clock, 62.5…25 ms at the let-down's. That tail is below the ~40 ms floor the climb poses keep, and it is kept for a different reason
than those rows were written: a loop a player must read as a cycle must not flicker, and this is a one-shot of a falling bundle whose fastest rows are its last, which is what a falling thing looks like.
The record being overridden (row durations) is named in the constant. Measured after: the same probe parks at frame 44 and is gripped at 45 — twenty frames, 0.34 s. Pinned by
`the_let_down_parks_on_the_records_last_row_at_the_engines_feed` (the park at
`record / letdown_speedup`, every row still drawn, the extended frame still held) and by
`the_ladder_is_heard_where_its_own_drop_asks_it` (the sound row rides the re-clocked picture). Whether half a second reads right at the controls is the human half: `cargo run -q -p ll_game --
--level zaria-02`, that ladder under the SEP.

The pace is MEASURED OFF THE POSE THAT DRAWS IT (`climb_pace_px_per_s`): a climbing hand keeps its grip while the body rises to it, so what one cycle climbs is exactly how much lower the gripping hand
sits above his feet in the frames that follow, summed around the cycle and divided by those rows' seconds at the ÷4 state-feed clock. This level measures 31 px/s up a ladder — its art repeats rungs
every 16-17 px, so one cycle climbs exactly one rung — and 59 px/s up a rope; the record's own pace sits between them (the pickaxe writes `m 9,-40` per pass, 40 px/s). THE FLOOR under an offered pace
is that record's number: `OFFERED_CLIMB_FLOOR_PX_PER_S` is the forty (`CLIMB_PACE_FALLBACK_PX_PER_S`, unchanged — still what a bundle with no climb art falls back to) plus the five the player asked
for: this level's ladders are climbed at 45 px/s, its rope is left at its measured 58.8/59 byte-exact, and only a climb measuring below the floor moves. What gives way is TRAVEL PER CYCLE (1.45× what
its hands draw; the original carried ~3×, ~100 source px/s on this same art), never the clock. NO climb pose is ever played faster to reach a pace: rows at 26 ms each do not read as a loop, and the
notes keep that floor (~40 ms); the pose clock is never the dial. A measured pace outside the level's own band (`manifest.gameplay.climb_pace_min..=max`) is not a climb a player can steer. The grip
names the pace it took — "lion gripping the ladder at (195,640) at 45 px/s" — a pace being the one number of a climb a player can feel; `--climbs-down` starts the level with its ladders and ropes
already let down.

Holding still hangs on and the climb pose FREEZES — the animation advances only while the grip moves. The jump key lets go of the rung and hops EVEN WITH a climb key held: `[A_WSP]` names
`A_PRE_JUMP(1)=K_JUMP` as its own jump exit, and the same Up re-grabbing next tick is answered where the grip is asked for — no grip while the hop he just left it for is still rising, a re-grip coming
back down inside the column. AT EITHER END a walk-off steps onto that floor (the authored ends sit exactly on the floor/platform lines), AND AT THE TOP BOTH KEYS END THE CLIMB THE SAME WAY: WITH THE
CLIMB-OUT HOP (2026-12-04, the user: "every ladder or other climbing scenario should works that after hands of lion touch platform it should be throwed up slightly to reach platform"). The moment his
hands are at the top of the rung column — Up still held, or a direction, whichever ends the climb — he is THROWN UP, `Lion::bounce` again and his air control kept, so the direction key he is holding is
what steers him onto the ledge. HOW FAR is the level's, not a number typed here: the engine asks the level's own ground for the floor nearest the top of the column (`Terrain::nearest_surface`, within
`climb_mount_reach`) and makes the hop carry him `climb_mount_clear` CLEAR of it; where no floor stands above him the ask answers nothing and the hop is the clearance alone. No `DRABINKA` or `LINA`
carries a `collision` of its own in either level cooked here, so the level's ground is the only word any of them gives for where a climb ends — and every ladder in both levels is in fact hung so that its
column's top already stands a few px ABOVE the floor line it leads to (ZARIA.02's (180,245): his feet top out at 247.9 against the SEP's ledge line `(76,233)…(333,258)`, 250 at his x; (1350,505): top at
507 against the terrace, 510 there), which is why the ask answers 0 px at those two and the hop is exactly the clearance — `the climb-out: 0 px of floor above the top of the climb — thrown up at 177 px/s,
13 px up`. The height is capped at his own jump (100 px): a mount is below a jump by definition, and a floor higher than that is the level's question, not the climb's. What this replaces is the old fixed
13 px constant-speed rise with the pose held — the same height, now ballistic, so a floor that DOES stand above the top of a column is reached instead of hung under. No record gives a climb an exit
gesture — the authored `A_WYJSCIE` is a water-egest pose and stays unused — so the in-air pose is what he shows, as it is for the level's springs. Pinned by
`the_climb_out_hops_to_the_floor_the_level_hung_the_climb_to` (a floor 20 px above the column: he is thrown, and stands on that floor after; the walk-off at the top is answered the same way) and
`a_floor_beyond_the_climbs_reach_is_not_what_the_climb_out_seeks` (90 px above: the hop stays the clearance); and accepted through the level — `scripts/recipes/zaria-02.sh` now carries `zaria-02-climb`,
whose anchor records `lion gripping the ladder at (234,385) at 45 px/s`, then the climb-out line above, then the SEP answering a lion standing on its ledge. No accepted route had reached the top of a
climb before it. `config/game.ron`: the two `lift_*` properties go with the rise they described, and the two `climb_mount_*` are their successors — the file remains the code's own numbers, regenerated.
Near the top, Up never (re)grabs (no bounce); Down still descends. Poses are the authored climb states, `A_WSP` (sheet `climb`) for ladders and `A_WSP_LIN` (sheet
`climb_r`) for ropes, chosen by which kind is gripped.

PALMS ARE NOT CLIMBABLES — they are the route. Palms (`PALMA`) are plain platforms, exactly as the original authored them: each placement carries one `1 x,y;x,y` collision line (its crown surface),
cooked to world coordinates and baked as one-way terrain (`palm_platforms`). ALL authored crowns hold the lion — they are the pond route itself (549 rock → 475 → 380 → 320). This is also why the
lion's full jump has a designed apex of ~113 px: the authored crown rises are +95 px, and the physics must clear its own level. The original's `A_PALMA` lion state is an action-button interaction, a
different mechanic. The sway is edge-triggered: real body contact with the art box starts exactly one sway cycle (`Gadget::contact`); standing on a crown never re-arms it.

## Look and crouch — one pass, then the hold

Jump is the Space key ALONE. Up held on the ground away from a climbable plays the authored look-up gesture (`A_LOOKUP`, sheet `look_up`): its rows play ONCE at the state-feed clock (`look_tempo`: the
÷4 every other authored state runs at — ~0.4 s in), and the GLANCE is then HELD while the key is held; he never cycles back through level eyes, and it moves nothing.

HIS JUMP IS CAPPED BY THE ROUTE THE LEVEL BUILT ABOVE IT — **ENGINE LAW** (2026-12-03, the user: the jump "must be slightly reduced to not make possible reach platform with pouring can form ground").
ZARIA.02's watering-can route stands on its floor `(0,690)…(1366,690)` with a walkway `(1294,569)-(1361,569)` 121 px over it: at launch 520 — an arc of 127 px — a held jump from x=1300, 1330 or 1360
stands the lion ON that walkway, and then the pour is never asked for and the tower is skipped. The shipped launch is 490, an arc of 113 px, and from none of those spots does the walkway answer a ground
hop — nor the plant's grown shape at (1308,575), 115 px up. What the levels ask stays under the cap by their own geometry, not by luck: the tallest step either level's lines ask is +103 (ZARIA.02's
terrace `(625,570)…(695,557)` off the grown tree's top at 660), the palms' crown rises are +95, and ZARIA.01's climb takes off from up the rock — its steps `(688,649)` and `(715,623)…(790,587)` up to
the terrace `(782,555)-(843,549)` — which needs an arc between the 109 a launch of 480 gives and the 114 that 490 does. So `full_jump_reaches_the_designed_apex` pins 111..119: a floor as well as a
ceiling, because both ends of the window are level geometry. That climb is pinned as the route it is played, through the same scenario reader `--script` uses
(`the_authored_climb_route_hops_shore_to_the_rock_terrace`; in the level, `--spawn 700,640 --script "w0.2,j0.7"` lands the lion at (823,551)). `apex_threshold` is 40% of the launch and moves with it —
that is why the catapult arcs inside the opening anchors moved when the launch did, and those re-recorded anchors are the record of it. The full derivation, the numbers and the measurements sit in the
`lion` module's header. And the margin is named rather than hidden: the grown plant's top at (1308,575) is 115 px over that floor against an arc of 113, so ZARIA.02's tower is climbed on the plant's
sloped right edge (85 px up at x≈1400), not on its crown — the first thing a hand at the controls should look at, and the number a level's own `config/levels.ron` section exists to move if the feel
says otherwise.

Down held on the ground is his authored crouch (`A_LOOKDOWN`, sheet `look_dn`): the way-down rows play once on the same feed clock (~0.3 s to settle) and the squat is HELD at its bottom — the state
says so in one row: `WAIT !K_DOWN` — and he stands the moment the key is let go (the record's way-up rows belong to that release, which leaves for Idle). A held gesture that keeps replaying itself is
the fault: a repeating wait returning to frames WITHOUT the thing it waits with — the crouch back through standing, the glance back through level eyes — the same fault already refused for the Walkman
and the jump cycle. One pass, then the hold. The crouch is the stance his Down-held blow rises from (`A_LOOKDOWN(4)=K_FIRE,K_F1` starts `A_FIGHT_DOWN` from row 4 of these rows), and it moves nothing:
a direction key with Down held walks, because the state has no walk in it.

## Further reading

- [engine conventions](engine-conventions.md) — the construction these laws ride: row grammar and jump words,
  anchors, group headers, feed clocks, who owns each placement's animator.
- [testing and harness](testing-and-harness.md) — the `--script` / `--steps` / `--shot` recipes pinning these laws,
  and the `--script` DSL verbs used above.
- [audio](audio.md) — the sounds these laws ask for, including `death.mod`.
