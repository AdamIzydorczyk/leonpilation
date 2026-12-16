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

THE POUR ANSWERS A MACHINE BY THE KEY THAT MACHINE ASKS; THE BODY NEVER ASKS THOSE (2026-12-03, the user: "the watering-can pour does nothing… it should make JBRANCH plants grow so the lion can jump on them" and "ladder not roll down"). ZARIA.02 writes a second shape of wound machine: no `WAIT` row — the rest state's only start is keyed to the condition ON THE TRANSITION (`JBRANCHL.MOV` `[A_IDLE] A_GROW(1)=K_GEN1`, the ZTABL's `[A_IDLE] A_MORPH…(1)=K_GEN1`). That is the same waiting ZARIA.01's `DRAB.MOV` spells on the row (`[A_UP] WAIT K_GEN1`), and `gadgets::is_gadget` claims both shapes; `Gadget::answer` starts only the state the CURRENT state's rows keyed to the named condition, and a state whose rows end without an `AC_BREAK_NEXT` hand-off STAYS — a grown plant never rewinds to its seedling, and a ZTABL's `A_NUMBER` holds for the level. The press is the player's word: the ask lands on the tick the pose starts (the same edge-reading as the walk- and blow-ends-the-radio laws), and it reaches the machine's ROOT — its placed position, not its art box — within `pour_reach` sideways (an ENGINE-authored 150 px, no record states a reach, read off ZARIA.02's own geometry so standing on the floor reaches its first plant) and no more than `pour_up` above it (an ENGINE-authored 130 px, same date, the user: "150 pk is ok, by it shouldnt catch object when it is far upper place of pouring"). The two numbers are chosen between the level's own placements, and they are what separates its routes: from the floor at (1340,690) the plant rooted at (1308,575) answers at 115 px while the sign at (1310,545) — 145 px — and the ladder at (1350,505) — 185 px — wait for the pour taken from the plant the first one grew (the ladder has a nearer answer too — his body, from the walkway: §The climb); `gadget_touches` refuses the lion's body for `JBRANCH`/`ZTABL`: the can owns these asks, and the level placed them out of a mere jump's reach for exactly that reason; ZARIA.01's launch-arc reading of its ladders is superseded, and the ladder's own ask — the lion's body, on foot or from a jump below — is the law in §The climb; `gadgets::gadget_touches` carries the records it overrode. The same paragraph's 2026-12-03 reading — that the walkway pour answers the ladder too — is superseded a day later by §the can's word ends at its family in §The climb; `gadgets::is_cans_machine` now refuses the ladder's `WAIT K_GEN1` gate, the record cited in the code. A grown `JBRANCH` lays its authored `collide` polyline (`0,0;45,-1;105,30;`) as one-way ground at the `A_GROW` hand-off — the boulder's `A_STAND` is this engine's precedent for ground that appears during play — and ~~the jump off it answers `[A_WAIT] A_JUMP(1)=K_GEN2` by ADDING `plant_spring` to the jump the lion already started (control over his own jump is kept)~~ — the ask is struck 2026-12-05 by §THE STAIR IS THE LEVEL'S: the branch answers the contact after a fall, and the added half of the let-go is measured per plant at the level, not typed at the property; the control over his own jump that clause protected is what the struck half now hands back to him. A THIRD ASK OF THAT SAME KEY IS A BRUSH — A BODY OFF ITS LINE. THE BRUSH IS THE ART BOX, MINUS THE GROUND IT LAID (2026-12-04, the user: "first plant (near rihno) should react on touch by animation of moving leafs" and "branches should react on touch using animation"; asked what a landing on a grown branch should ask, their own answer fixed the edge: the `A_JUMP` bend and throw alone, never the shake). A grown plant's `[A_WAIT]` is a rest that has already answered the can, and what it keys next is the level's question: `JBRANCH` keys `A_SHAKE(1)=K_GEN1` — the SAME condition its growth was keyed to, one more time on a different state, so asking it is not asking the grow again. `Gadget::shake` reads the TARGET, not the condition: it starts only the transition aimed at `A_SHAKE`, by whatever condition that record named — the `TREE` by the rhino spells its line `A_SHAKE(1)=AC_START`, a spelling no level key is, and `answer` would refuse it as an unknown condition while `shake` runs it as what its art asks. THE WAY HOME IS THE RECORD'S OWN HAND-OFF, BOTH SPELLINGS: `JBRANCH` breaks back on its `AC_BREAK_NEXT`; `TREE` writes `[A_SHAKE] A_WAIT(1)=AC_TIME` — the state's own clock running out — which `Gadget::step` now follows like the lion's `A_DEAD(33)=AC_TIME` line it already read. THE BRUSH IS THE ART BOX WITH REAL CONTACT (the palms' law) WITHOUT STANDING ON THE SHAPE `lay_grown_plant` LAID — `plant_body_asks` — and `Gadget::contact` fires a plant edge-only: one brush, one gesture, no loop while he leans on it. Pinned by `a_body_touch_asks_a_grown_plants_shake_and_never_its_growth`, `the_rhinos_tree_answers_the_touch_its_own_ac_start_line_names`, `a_plant_is_brushed_off_its_line_never_while_standing_on_it`, and the landing pin's own refusal — `the_grown_branch_throws_the_lion_that_lands_on_it` asserts a branch mid-`A_JUMP` "asks no second gesture of the same contact". ANOTHER ASK OF THE SAME KEY IS A LANDING — THE BRANCH IS A TRAMPOLINE (2026-12-04, the user: "branches (jbranch_jbranch.png) should works as trempoline, similar like catapolt mechanism on begining of zaria 1, but throwing higher"). Its `A_JUMP` rows end `AC_BREAK_NEXT` back to `A_WAIT`, so the record itself makes the gesture repeatable — what a branch that has thrown once is doing is waiting for the next landing, exactly as the catapult is a trampoline. `spring_the_jump` answers `K_GEN2` on the landing edge (fall on him the tick before, feet on the laid line now — the KATAPULT reads the same difference: a fling, not a brush; a step onto the shape's edge asks nothing) and `Lion::bounce` lets him go upward at `jump_velocity + plant_spring` — 1,190 px/s at the number §below measured on 2026-12-04, ~~1,190~~ now 690 at §the stair's re-measurement, same date: what the law names is the PAIR, the two numbers the engine already had for this plant, no third number; and the half of the sentence that made the let-go purely his own is superseded by §the spring carries him with the line he was going (a bounce is neither a jump nor a fling — `Water::column_at` reads those three apart, and the jump-cut cannot shorten what he never asked). ~~Positions, in the order the level means them: the floor at (1300,690) pours the plant rooted at (1308,575); one hop from the floor's edge at x=1340 lands him on the laid slope at (1397,597); the branch throws him to a foot line of 424 — 172 px above the landing, where a plain jump reaches 113 — and he comes down on the can's walkway `(1294,569)-(1361,569)`, the step the jump cap keeps out of a ground hop.~~ — struck 2026-12-04: the chain paragraph below measured what that arc reaches now, and it is the hill, not the walkway. Pinned by `the_grown_branch_throws_the_lion_that_lands_on_it`, and measured at `cargo run -q -p ll_game -- --level zaria-02 --mute --give "watering can" --spawn 1300,690 --steps 700 --script 'e0.2,e0.2,x0.3,i1.5,w0.2,j0.5,i1.0'`, whose log says `gadget jbranch answered by the level's pour`, `the plant at (1308,575) stands: its grown picture is ground`, then `the grown plant springs: its A_JUMP answers the landing on it at (1397,597), the lion let go at 1190 px/s`. A plant whose own record writes no `A_JUMP` row keeps no trampoline either: the `TREE` at (750,660) is that plant, and `answer` refuses a key it never wrote. ZARIA.02's three `DRABINKA` ladders are wound exactly as ZARIA.01's are, but this level names no catapult arc at all — what answers them is the lion's body first (§The climb, 2026-12-04) and the can only when the machine hangs above his reach — that half is superseded a day later by §the can's word ends at its family, which takes `DRABINKA` out of the can's family; unroll → park → climb is the unchanged path and `A_DROP` still asks its own `drab.wav` row. `pour_reach` and `plant_spring` are named properties like the fling pair (the ship file states the code's numbers); the census line they close is docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02. Pinned by `a_plant_waits_behind_its_keyed_ask_and_answers_only_that`, `a_pour_reaches_exactly_its_own_distance_and_no_terrace_above`, `the_grown_shape_reads_as_the_ground_it_was_laid_as`, `no_body_touches_a_plant_or_a_sign_their_growth_stays_the_pours`; the measured chains are `cargo run -q -p ll_game -- --level zaria-02 --give "watering can" --spawn 1340,690 --steps 400 --script 'e0.2,e0.2,x0.3,i3.0'` — from the floor, whose log names `gadget jbranch answered by the level's pour` and `the plant at (1308,575) stands: its grown picture is ground` and NOTHING else: the sign and the ladder refuse that height — and `cargo run -q -p ll_game -- --mute --level zaria-02 --give "watering can" --spawn 1330,569 --steps 400 --script 'i0.3,e0.2,e0.2,x0.3,i1.0'` — from the walkway the level raises its lion up to, where the body's own touch answers `drabinka` first and the one press answers `ztabl` and the plant below it — `drabinka` is not in that press's answer list any more (§the can's word ends at its family in
§The climb). **A SURFACE LAID DURING PLAY CLAIMS ITS OWN PLACE IN THE WALKING QUERY** (2026-12-05, the same user at the same level: "only second branch is solid after grown and keep lion" and "third
and first branch not react propertly on jump, it should throw up when lion staying on them nad press jump"). Measured off ZARIA.02 before anything was decided: its walkway `(1294,569)-(1361,569)`
stands 6 px ABOVE the line branch 1 lays when grown (`(1308,575)→(1353,574)`), and the top path `(859,283)…(1145,269)` runs ABOVE branch 3's laid line `(1138,291)→(1200,273)` — at those x the
lion was standing on the level's ground, never on the plant, so no ask of the plant was ever met; only branch 2, at (1140,440), hangs over open air and was his — those two quoted lines are the
level's own `collide` records laid as authored, and this law is written against them; later the same day §the surface a grown plant lays moved what a plant lays to the top edge its picture draws, and
with that both buried cases simply went away: branch 1's drawn arm comes within 3 px of that walkway and branch 3's line within 1.5 px of that path, one place rather than two. The reading below is
untouched — which query is asked is still the difference. Playing "the newest surface wins
everywhere" is wrong the other way: a body falling from above the walkway would then pass THROUGH the walkway onto the plant, which no record says. So the difference is WHICH query is asked, and it is
the engine's own standing/step test: `Terrain::support` — the one query that already steps a walking body over a low edge and follows it down — prefers a surface laid during play when one stands within
`CLAIM_TOL` of the nearest surface, an alias of `lion::STEP_TOL`: the plant is there to be stood on, one step is the most the engine ever asks a body to take, and no second knob is added.
`surface_below` and `surface_below_ignoring` — the fall queries — keep the plain first-hit reading, so a fall still meets the level's surface first, and `Terrain::ground` answers every surface, laid
or authored, because the claim is never a removal: the level's own ground is never displaced, and no surface laid before play began can claim at all (`Segment::laid` is set only by
`add_platforms`, the one path a surface enters the terrain mid-game — the boulder's `A_STAND` top and a palm's crown ride the load-time path and claim nothing). The user's "only second branch is
solid" is then the level's own geometry, stated correctly: all three hold a body, and the two the level buries under its ground are stood on at the plant's line, not the level's — a sentence about the
lines as authored; with the measured surfaces of §the surface a grown plant holds nothing is buried, and what the sentence decides is unchanged. Pinned by
`terrain::tests::a_laid_surface_claims_the_place_it_stands_in_for_a_walking_body` (the walkway's 574.51 against the plant's 587.95 at x=1330, and 21 px clear at x=1380 — no claim where the plant
stands past a step) and by `gadgets::tests::a_grown_branch_under_the_levels_ground_is_the_ground_a_body_stands_on`, grown from the level's own `manifest.ron`: the plant stands, a press lets go at
`jump_velocity + plant_spring`. The live halves are `cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --give "watering can" --spawn 1100,255 --frames 1400 --script
'e0.2,e0.2,x0.4,i2.5,w0.7,i0.5,j0.6,i1.5'` (walks off the top path onto branch 3, then `the grown plant springs: its A_JUMP answers the jump off it at (1170,253)` — the drawn line, 18 px above the
`(1174,271)` the authored line used to answer at), and the same level walked the other way: `--give "watering can" --spawn 1330,567 --script 'e0.2,e0.2,x0.3,i0.3,a0.6,j0.4,i2.0'` pours the plant
under the walkway, and the log then carries `the plant at (1308,575) stands: its grown picture is ground` followed by `gadget jbranch shakes: its A_SHAKE answers the touch at (1329,569)` and at
`(1214,527)` — a body walked west along the drawn arm from the walkway onto the branch and never left it, which is the report's "walk on it from tree" and "walk from branch back to tree" run live.
The recipe this paragraph carried on 2026-12-05 morning — `--spawn 1340,690 --frames 3500 --script 'e0.2,e0.2,x0.3,i1.5,w0.2,j0.5,i2.5,j0.6,i1.5'`, an east hop off the valley floor onto the authored
slope — is struck the same afternoon: with the branch drawn west it ends `the lion is down out of the level`, his `w0.2,j0.5` stepping east off the floor's edge at x=1366 into the gap. Measured with
this law in place, a press standing on each drawn branch let go at `jump_velocity + plant_spring` = 1,190 px/s (the standing ask at each branch's middle is printed by `PROBE_STAND="0@50% 1@50%
2@50%"` on the chain probe: let-go 1,190 at (1248,546), (1169,423) and (1167,258), apex 585-672 px above the plant) — that number is superseded the same afternoon by §the stair is one branch at a time
(690 px/s, and §the spring carries him with the line he was going adds the sideways half), and the ask at a branch's middle is no longer the picture's refusal: §feet at or under the line are on it
answers it.

**THE SURFACE A GROWN PLANT HOLDS IS THE TOP EDGE ITS OWN PICTURE DRAWS** (2026-12-05, the user at the same three plants, three reports of one thing: "first branch is penetrable is imposible to walk
on it from tree, should be solid"; "on second branch when lion walk from branch back to tree it falls so it seem be partly penetrable"; "same issue when lion try walk back to tree from third branch on
the top, its fall down"). The claim law above decided WHICH surface answers a walking body; it said nothing about WHICH LINE a plant lays, and this level's records and its art disagree. `anipl2.des`
writes a `collide` line for each `JBRANCH` — for the plant rooted at (1308,575), `0,0;45,-1;105,30;`, which resolves to `(1308,575)→(1353,574)→(1413,605)` — and the grown picture draws its branch
the other way: WEST from the root, 18-25 px above that line. Laid as authored, the branch a player can see held nothing: he walked off its drawn end and fell, which is what "penetrable" and "partly
penetrable" describe. So the laid line is now measured, at bundle load, from the sheet the grown state draws: `plant_art::PlantArt::measure` reads the ink of the plant's own `A_WAIT` picture (the same
`INK` cutoff `rope_art` reads — one cutoff, shared; a Ramer-Douglas-Peucker simplification at 1.5 px, kept under `lion::STEP_TOL` so no drawn step is smoothed away; a span under 24 px is a broken
picture's stub and lays nothing), `assets::read_plants` carries it by placement index, and `gadgets::plant_surface` is the ONE source the layer, the trampoline line and the brush-exclusion all ask —
one line for one branch, never three. Where no art can be measured (a test fixture, a sheet this repository does not carry) the authored `collision` line is the surface and the load says so at `warn`,
the same sentence shape the rope's fallback uses; with every sheet present a clean load says nothing, which is what the accept anchors pin. The load's sentence for a plant that stands now reads
`the plant at (x,y) stands: its grown picture is ground` — the measurements quoted in the paragraphs above carry that wording rather than the one printed on their own date, because a reader replays the
command, not the transcript.

The lines this measures, printed by `gadgets::tests::probes::plant_surface_probe_prints_every_plant` (an `#[ignore]`d probe: it answers "what does the plant lay today" and cannot fail), and refused
point by point by `a_grown_plants_surface_is_the_branch_its_picture_draws`: the plant at (1308,575) lays 15 points (1189,549)…(1308,572) where its record drew (1308,575)…(1413,605); the plant at
(1140,440) lays (1138,435)…(1200,423) where its record drew (1140,456)…(1202,438); the plant at (1138,275) lays (1136,270)…(1198,258) where its record drew (1138,291)…(1200,273). THE ANCHOR RULE
HOLDS, AND THAT IS WHY THE ART DRAWS WEST: the settled `A_IDLE` frame 0 of the first plant spans x 1292..1308 with its right edge exactly AT the root, and no cooked plant of this level carries a
`mirrored` flag — the placement anchor is the drawn picture's right edge, so the branch runs west from it, over the walkway the level puts there. And the level agrees with its own art at both joints
this law touches: the drawn arm of branch 1 meets the walkway `(1294,569)-(1361,569)` at y≈566-569, a 3 px step at most — one surface, not two — and branch 3's drawn line runs 1.5 px off the top path
`(859,283)…(1145,269)` at their overlap, so the case that law had to arbitrate, a plant buried under the level's ground, does not arise any more: the two are one place. Where art and record disagree
the picture rules; where they agree there is nothing to choose.

The same law at the level's other grown plant, pinned so that a reader can see it applied and not merely asserted: the `TREE` by the rhino at (750,660) writes `0,0;60,0;` → `(750,660)-(810,660)`, which
lies 100 px INSIDE the hill the level draws there, `(443,643)…(776,556)` — a surface buried in the ground, met by no body walking or falling — while its own crown draws (694,554)…(811,565), 4-23 px
above that hill line and the only surface at crown height east of the hill's end at (776,556). `the_rhinos_tree_lays_the_crown_its_picture_draws_and_its_line_as_fallback` reads both halves: the
crown laid as ground, and the record's line kept as the fallback. Whether a lion reads standing on that crown as right is the human's half, as always. Pinned by
`walking_onto_a_grown_branch_and_back_never_lets_his_feet_go` — a lion walked along all three drawn branches, out and back, his feet never leaving a surface; it FAILS when the authored line is laid
instead of the picture, which is the three reports stated as a test — and by the joint claims inside `a_grown_plants_surface_is_the_branch_its_picture_draws`. What stays for the window: `cargo run -q
-p ll_game -- --level zaria-02 --give "watering can"`, pour the three, walk the stair, and judge whether each branch now reads as the solid thing it draws.

**FEET AT OR UNDER THE LINE ARE ON IT — A WALK OF A BRANCH IS A STAND ON IT** (2026-12-05, the user, at the same three branches: "bouncable branches shoud make posible throw up not only at part on end of branch close leafs, from middle of branch to end should make bounce", and their own boundary when asked where it should fall: "mayby do it other way, first lowest branch should be bouncable from middle to end, two shorter should be bouncalbe on whole surface"). The morning's law made the branches walkable; this report says the throw still refuses the middle of them. Two readings made it refuse, and both asked the wrong question. THE FIRST IS THE BRUSH EXCLUSION: `plant_body_asks` refuses the `A_JUMP` ask while it reports a body standing on the shape `lay_grown_plant` laid — the brush law's own edge, 2026-12-04, cited here because it is kept and re-read, not dropped — and it asked that edge with feet exactly ON the line. That edge does not exist on this level's art: the drawn arm is a slope (48 px of fall over the first branch's 119 px of arm) and the engine's walk puts a body's feet up to `lion::STEP_TOL` INTO any surface it is stepping across — its `support` band, the same one §the claim law answers with. Measured walking the first branch west at `run_speed`: at x=1214 his feet stood 5 px into the picture, and at x=1250, feet at y=550 against the drawn edge at y=549.3. So the middle of the branch spent its time believing he was brushing its leaves — `gadget jbranch shakes: its A_SHAKE answers the touch`, `A_SHAKE` being seven rows of 500 — and while those rows ran the rest state was not the rest state, so `[A_WAIT] A_JUMP(1)=K_GEN2` was refused: every press made in the middle of a walked branch answered nothing. That is the report as a mechanism: the throw works only where the walk happens not to sink, and that is the end near the leaves. ONE QUESTION, ASKED ONCE: `gadgets::feet_on_polyline(poly, x, feet_y, tol)` is now the single reading of "am I standing on this plant", asked by the spring's press path and by the brush exclusion alike, and it reads what the engine's own step reads — at the line, or anywhere up to `lion::STEP_TOL` BELOW it, is on it. ABOVE the line only `gadgets::EXACT_PX` = 2 px counts; it is registered in `tunables::EXCEPTIONS` with its reason, which is the level's own: the walkway `(1294,569)-(1361,569)` holds his feet 5.5 px above the first plant's drawn line, and a plant under a floor is not a trampoline under that floor — widen that half symmetrically, as this fix's first attempt did, and the walkway becomes a trampoline, which is what `a_grown_branch_under_the_levels_ground_is_the_ground_a_body_stands_on` refuses. Pinned by `walking_the_free_arm_of_a_grown_branch_and_pressing_is_thrown`: the same body asked at two places of the plant at (1308,575) — walked west to x=1250, mid-arm, and to x=1300, its root. At both, a press is his own jump (`jump_velocity`, and the branch stays in `A_WAIT`) — §the stair is the level's, same day, is what struck the press as the branch's ask — and what the arm answers is his fall back onto it: thrown at `jump_velocity + plant_spring` at x=1250, and nothing at x=1300, the end its `A_JUMP` frames draw standing still. Measured live the level's own way — `cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --give "watering can" --spawn 1330,569 --steps 500 --script 'e0.2,e0.2,x0.5,i0.2,a0.8,i0.3,j0.6,i0.5'` — the log carries `the plant at (1308,575) stands: its grown picture is ground`, the leaves moving on the way up (`its A_SHAKE answers the touch at (1250,542)` — the brush law doing its work at a body that is NOT on the line), and then `the grown plant springs: its A_JUMP answers the landing on it at (1250,546)`: the middle of the arm — and no throw at all an hour earlier the same day, when the branch refused the landing because its leaves were still shaking.
**AND THE BRANCH THROWS WHERE ITS OWN PICTURE BENDS — THE ROPE'S LAW, MEASURED OFF THE PLANT'S SHEETS.** The second half of that report is a boundary, and the engine already knows how to measure one: §the rope's spring span is read off its own art, not typed. `plant_art::bend_span` makes that reading for a plant: its `A_JUMP` frames and its settled `A_WAIT` surface come from one sheet, the same width and the same `source_anchor`, so a ROW of the throw picture is matched, pixel for pixel, against the row of the surface it throws from — a row drawn at its resting place is standing still — and the first x at which any throw frame moves such a row is the joint where the branch meets its trunk. `PlantArt::spring_span` is that x-range in world coordinates; `gadgets::plant_throw_span` gates BOTH asks — the landing edge and the press — on it, so the surface, the picture and the ask stay one reading of one drawing. Measured, by `bend_span_probe_prints_where_a_branch_bends` (`#[ignore]`d — it answers "where does this branch bend today" and cannot fail; its knob is `PROBE_BEND`, the depth a row must move before the print calls it bent, defaulting to 3 px while the engine's own floor, `plant_art::MIN_BEND`, is 1 px — the sheets' drawing noise, measured: real bends on these sheets run 4-105 px): the plant at (1308,575) rests on 15 points `(1189,549)…(1308,572)` and throws **1189..1293** — its last 15 px are the root's own art, drawn standing still in every throw frame; the plants at (1140,440) and (1138,275) rest on `(1138,435)…(1200,423)` and `(1136,270)…(1198,258)` and throw **1149..1200** and **1147..1198** — the whole of the free arm each one lays, their first ~11 px being the same joint art at the other end (those two are rooted at their west end, the long one at its east). So the shape the user described is what the sheets say: the low branch throws from its middle to its end, the two short ones throw on their whole surface, with no typed half and no typed fraction anywhere in the code. A plant whose bundle carries no `A_JUMP` art, or whose throw frames never move a row, throws its whole surface — the answer the engine gave before the art was read, said at `warn` by the load, never a silent third shape.
**A PLANT WITH NO THROW IN ITS RECORD IS ONLY GROUND, AND THE ASK IS READ BY THE STATE IT ANSWERS, NOT BY THE KEY** (same day, at the plant by the rhino: "first plant close rihno now can throw up lion and grown withoud use water can (hard to reproduce), appears when i jumping on platform above", and the law asked for in the next breath: "that plant should simply grow up on use water can, and be after grown platform to go higher, no additional logic"). ZARIA.02 plants two `JBRANCH` kinds and one `TREE`, and `K_GEN2` is not one word across them: `JBRANCH.MOV` keys it to the throw, `[A_WAIT] A_JUMP(1)=K_GEN2`, while `TREE.MOV` keys the SAME condition to its growth, `[A_TO_GROW] A_GROW(1)=K_GEN2`, and writes no throw state at all. A spring that asked the condition grew that tree on the spot — its `A_GROW` rows starting as a body landed on it — and bounced the lion off a plant that draws no spring, which is the report, reproduced at the platform above it and nowhere else. TWO EDGES, BOTH THE RECORD'S. `spring_the_jump` does not ask a plant that names no `A_JUMP` state in its own rows: `TREE.MOV` is a grow and a rest, so the engine's answer is the crown it lays as ground and nothing else — the user's "no additional logic" is that record read exactly. And where a plant does have the state, the ask is resolved by the STATE it answers (`Gadget::answer_toward` reads the transition whose target is `A_JUMP` and asks the condition that line names), never by a condition name this engine has to know: one word, two asks, is the bug that just cost a tree. A plant with no throw state still grows at the pour (`the_tree_answers_the_pour_by_its_own_key_and_its_trunk_becomes_ground`), still lays its crown as ground (`the_rhinos_tree_lays_the_crown_its_picture_draws_and_its_line_as_fallback`), and now answers no body at all.

**THE BODY A PLANT THREW IS COMING BACK TO IT, NOT BRUSHING IT — THE TRAMPOLINE REPEATS** (2026-12-05, at the water-can sign, asked as a run: "lion using can, moving forward, jumping and beeing throw up, after fall when hit the ground branch throw it again"). The branch threw once and then went dead under him, and two records met in the air. `[A_WAIT] A_JUMP(1)=K_GEN2` hands off on its own line, `[A_JUMP] A_WAIT(1)=AC_BREAK_NEXT`, four rows of 100 — so the branch is back in its rest state 0.4 s after a let-go of 690 px/s, while he is still 100 px above it. His arc then takes him back DOWN through the same leaves, and §the brush exclusion reads a body in the picture that is not standing on the laid line as a brush: `A_SHAKE`, four rows of 500. Measured in the fixture: pressed at (1256,543); the branch is in `A_WAIT` again at t=0.20 s, at (1256,432); at t=1.28 s its leaves are brushed at (1256,528) and `A_SHAKE` starts — one tick before his feet reach the surface, which is why the landing asked nothing and he stood there. ONE BODY, ONE STORY: the body a plant let go is not brushing it, it is returning to it. `Gadget::thrown_off` is set by both throw paths and cleared by the one event that ends a flight — his feet finding ground, anywhere, not only that plant's line (`spring_the_jump`) — and `gadgets::shake_a_brush`, the plant's half of `answer_a_body`, refuses the brush while it is set. The plant's body ask is one function now, asked the same way by the live tick and by a pin that has no renderer to build a `LevelAssets` with. What is NOT changed: the shake itself, for a body the surface does not hold — falling through a crown, feet above its line, still moves its leaves (§feet at or under the line) — and one brush is still one gesture, `Gadget::contact` being edge-only for this family. Nothing re-arms a machine by hand: the repeat comes from the record's own hand-off back to `A_WAIT`, which is what makes the gesture repeatable at all. Pinned by `the_branch_chain_stairs_one_branch_at_a_time`'s no-steering case — he is set down in free air above the low branch and after that no key at all: the branch answers `A_JUMP` on one landing, then the same branch again on the next, as often as his feet come back to its surface. (The case that pin replaced, same law and the same numbers, pressed once from the walkway's west end where the walkway and the drawn surface meet at (1294,569) and asked the branch for the press as well as the landing; the press half of it is struck below by §THE STAIR IS THE LEVEL'S, and the walking that case measured is live-verified there.) Whether a second bounce READS as the branch's and not as a glitch stays the window's: `cargo run -q -p ll_game -- --level zaria-02 --give "watering can"`, pour the one by the sign, and stand on it.

~~**THE SPRING CARRIES HIM WITH THE LINE HE WAS GOING**~~ — struck the same day by §THE THROW IS STRAIGHT UP, in the user's own words. What that hour claimed, kept because the numbers are the level's geometry and not the carry's: `gadgets::plant_carry`, cited as replaced added `plant_forward` = 150 px/s to both asks, as a launch on `launch_vx` so his air intent steered around it. Measured from the top branch's free arm at x=1195, pressed walking east: 0 — he stands at (1425,503) on the shelf under the hill; 100 — the hill at (1501,275), the bare branch's near end at x=1532 not reached; 150 — the bare branch by the parrots at (1565,269); 200 — past it, at (1790,596); 300 — (1730,215), the branch the `BERLO` at (1920,190) hangs its fruit over. None of those rows is shipped.

**THE THROW IS STRAIGHT UP — HIS LINE WAS NEVER THE BRANCH'S BUSINESS** (same day, superseding the paragraph above: "throwing shouldnt consider vector of running, it always should be thoriwing line up"). A plant's `[A_WAIT] A_JUMP(1)=K_GEN2` is a spring under his feet: what it adds is UPWARD, at the landing and at the press alike, and it takes nothing from and adds nothing to the line his body is going. `plant_forward`, `gadgets::plant_carry`, `Lion::bounce_toward` and `Lion::carry_along` (all cited as replaced) are gone, and `config/game.ron` states one row less. The 2026-12-04 sentence "his horizontal motion and air control stay his", which that hour had halved, stands whole again, and that is the whole law: where his arc lands is the air-intent law's answer, his keys, so the level's stair is his to walk rather than the branch's to aim. WHAT IT COSTS, SAID PLAINLY — and cost less than this hour claimed: the top branch's free arm and the parrots' bare branch are 334 px apart, and ~~the one-throw crossing the carry used to make is not made any more — pressed at (1195,247) with his air intent held east all the way, a straight-up throw sets him down at (1430,502), the shelf under the hill~~. That measurement asked one typed spring at every branch; §THE STAIR IS THE LEVEL'S, same day, sized this branch for the hill itself and the crossing is made with no sideways half at all — his air intent held east walks the 218 px while the throw's height buys the time to walk them, and nothing else. The report's "make achivable next tree" is answered by the throw now, and the route down to the shelf and up the hill stays open as a route, not as a necessity. Pinned by `the_branch_chain_stairs_one_branch_at_a_time`'s third case: the press walking east and the press standing still begin with the SAME ask of the SAME plant and start the SAME arc — the arc is straight up either way — and the arc that reaches the hill is measured on it.

THE CHAIN THE PLANTS STAIR IS WHAT SET THE SPRING — MEASURED, NOT TYPED (2026-12-04, the user: "from 1. branch should be possible jump to branch 2, from branch 2 should be possible to jump to branch 3, from branch 3 should be possible jump to next tree, on platform close of 2 parrots"). ZARIA.02's three `JBRANCH` plants stair up its right wall — (1308,575) under the can's walkway, (1140,440), (1138,275) on the top path the rope chain ends on — and the two `PARROT`s at (1450,220),(1550,210) patrol over the hill its ground lays at `(1412,318),(1448,306),(1477,284),(1497,275),(1519,275),(1538,268)`. The ask is that stair, level to level, and the level's own geometry is the only author of the number: ~~`plant_spring` = 700, the plant's half of `jump_velocity + plant_spring` = 1,190 px/s~~ — struck 2026-12-05 by §the stair is one branch at a time, which re-measured the same stair asked standing. The superseded value was 160 (a 650 px/s let-go) — the reading the trampoline law shipped with, and it carried single hops off the valley floor and nothing above the first branch; the record it overrode is the same record the law cites (`[A_WAIT] A_JUMP(1)=K_GEN2` names the spring, never its size). The window was measured, and its floor is the last hop. Read against the AUTHORED lines on 2026-12-04 it was: at 500 the arc dips short of the hill's west end and lands on the shelf under it at
(1439,501); at 600 only a take-off from the third branch's very east tip clears it; 700 is the middle, not the edge (the same take-off at 800 still stands on the hill at (1486,280)) — struck
2026-12-05, when §the surface a grown plant holds moved every take-off 18-25 px up the wall. Re-measured from the free-air drop onto branch 3 at (1170,190): at 400 and 500 the arc still lands on the
shelf under the hill, standing at (1395,509) and (1422,504); at 600 it stands on the hill at (1414,317); at 700 at (1441,308); at 750 and at 800 at (1449,305). The floor is between 500 and 600 and
the value stays 700 — the same shape of window, measured on the level's geometry rather than on its records'. Measured take-off to landing, from the free-air drop onto each branch that is the spring's
landing edge: on the drawn lines a drop at (1250,500) springs at (1250,546) and `a0.45` lands him on branch 3 at (1188,251) — the drawn branch 1 sits high enough that one spring carries past branch 2,
which the stair only needs him to be able to out-reach, not to have to step on — a drop at (1160,390) springs at (1160,426) and, the drift never cancelled, lands him on branch 3 at (1160,260); drops
at (1170,190) and (1180,190) spring at (1170,258) and (1180,251) and `w2.0`/`w1.8` stand him on the hill at (1441,308) and (1431,312). The rows those replaced were measured on the authored lines —
(1370,583) + west and an air-brake → branch 2 at (1175,440); (1155,448) + the drift cancelled → branch 3 at (1197,273); (1150,285), (1170,276), (1195,273) + east → the hill at (1415,317), (1433,311),
(1455,300) — and they are struck with the lines they were measured on. The whole stair runs as one script: spawn above branch 1's drawn arm at (1250,540) — that arm begins at the walkway's WEST end,
not its east — `j0.4,a0.4` and the first spring carries him to branch 3, `j0.4,i0.2`, `w1.6`, and the hill takes him at (1418,316); its springs fire at (1250,546), (1194,251), (1297,566). Those numbers are the constant's doc, printed by `gadgets::tests::probes::branch_chain_probe_prints_the_hops` — an `#[ignore]`d probe, because it answers "what is the number today" and cannot fail; its knobs (`PROBE_SPRING`, `PROBE_DROP="x,y:script"`, `PROBE_SPAWN`/`PROBE_HOP`) and the commands that produced each row are in its commit (`feat[game][gadgets][zaria-02]: spring the branch chain to 700`). The chain needs no new mechanism — three trampolines and the lion's own air — which is why no other number moved: no golden anchor and no accepted route lands on a plant, and ZARIA.01 carries no `JBRANCH` at all. `plant_spring` stays a named property, so `config/game.ron` was regenerated from the code: one row moved, 160 → 700.

**~~THE STAIR IS ONE BRANCH AT A TIME — THE SPRING COMES DOWN TO 200 AND THE REACH BECOMES THE CARRY'S~~** — the *ask* this paragraph measured (a standing press on a branch) and the *one number* it chose for every branch are struck the same day, later, by §THE STAIR IS THE LEVEL'S: a press is the lion's own jump and the branch answers the contact after a fall, and the strength is read from the level per branch. What stands of this paragraph is its 200 — kept as the number that stands WHERE THE LEVEL CANNOT BE ASKED (`plant_spring`'s own doc says why) — and its window, which is the measurement that proved one typed value cannot answer both halves of "enought/not to big", and is why the engine was sent to the level instead. Read the table below as the evidence for that, not as the shipped numbers: the rows marked "shipped" were shipped for a few hours. (2026-12-05, the user, at the same three branches: "first branch throw to high, it should make achivable branch 2, not branch on the top"; "branch 2 should make achivable branch on top, but not throw to high"; "branch on top should throw bit forward not out of map, but still make achivable next tree".) The paragraph above sets `plant_spring` = 700; that number and the window that set it are struck here: **700 → 200**, a let-go of 690 px/s where his own jump is 490. The record it overrides is the one that paragraph already names — `[A_WAIT] A_JUMP(1)=K_GEN2` spells the spring and never its size — and the reason is the binding-invariant order, playability and consistency over a literal reading: one value, asked the same way at every branch that meets it. WHAT CHANGED THE MEASUREMENT IS THE QUESTION. That window asked the stair from a free-air DROP onto each branch — the trampoline's landing edge — and read the reach off those arcs. The reports ask what happens when he is STANDING on a branch and presses, which is what the level's own route makes him do: walk onto a branch, then press. Asked standing, reach and height are one number, so a value that overshoots one link reaches two — and "not branch on the top" becomes a measurement, an arc's top against the next-but-one branch's OWN surface. The fixture walks him onto the branch and stops him there before the press (never a fall: a fall asks the landing edge first, which is the question the old window answered), and `reach_probe_prints_where_a_throw_lands` prints it — `PROBE_REACH="1330,567@1195:x0.4,j0.9,x2.2 1130,400@1150:x0.4,j0.9,x2.2 1120,250@1190:w0.04,j0.9,w2.2"`, with `PROBE_SPRING` moving one number for one run and the print naming every plant's measured throw span beside it, so no row can be read without its gate:
| the press (standing) | `plant_spring` | let-go | the throws that answer, in the order they answer | the run's highest point |
|---|---|---|---|---|
| branch 1, feet at (1191,538) | 0 — his own jump | 490 | himself up and down on branch 1, the branch answering only his landings and adding nothing; branch 2's own line `(1138,435)…(1200,423)` is never met, the arc topping at y=429 | y=429 |
| | 50 | 530 | itself, then branch 2 at (1191,416) | y=297 |
| | 150 | 630 | branch 1, branch 2, the top branch at (1191,251) | y=83 |
| | **200 — shipped** | **680** | branch 1, branch 2 at (1191,416), the top branch at (1191,251) | y=56, inside the level (its top edge is y=0) |
| | 300 | 780 | branch 1, branch 2, the top branch | **y=-6 — out of the map** |
| branch 2, feet at (1154,425) | 100 | 580 | itself, over and over: the top branch's surface stands at y=266 and is missed by 6 px | y=272 |
| | 150 | 630 | itself, then the top branch at (1154,263) | y=95 |
| | **200 — shipped** | **680** | itself, then the top branch | y=68 |
| | 300 | 780 | itself, then the top branch | y=6 — 6 px from the map's edge |
| branch 3, feet at (1195,247), pressed walking east | **200 — shipped** | 680 | one throw, straight up; his air intent held east sets him down at (1430,502) — the shelf under the hill, and the parrots' branch is not this throw's to reach (§THE THROW IS STRAIGHT UP) | y=42 |
The floor of the window is the middle link: at 100 the top branch is missed by 6 px, at 150 it is met. The ceiling is the first link and the map edge: at 300 one press on the LOW branch ends with an arc outside the level, which is the report's "throw to high" in the engine's own units. 200 sits between them, and the third link is made by neither: that one is his own jump and the level's own ground, and §THE THROW IS STRAIGHT UP says what the branch stopped doing there. One branch at a time is then not a feeling but an assertion — `the_branch_chain_stairs_one_branch_at_a_time` runs the same three cases and `chain_throw` returns each plant whose `A_JUMP` answered WITH the highest point the arc had reached when it answered, so the arc that carries him from branch 1 to branch 2 is measured on its own: at the shipped numbers it tops at y=333, while the top branch's surface stands at 258..270 — that arc does not reach it, and the top branch answers only when he stands on branch 2 and asks again (its own arc tops at y=220, inside the level). At the shipped numbers the stair runs to its top: press on branch 1 → stands on branch 2; press there → the top branch; and the last crossing is no throw's — walked east off the top branch and pressed, he comes down at (1430,502) on the shelf under the hill and goes up the hill from there. `plant_spring` stays a named property, so `config/game.ron` was regenerated from the code: that row moved 700 → 200. No golden anchor and no accepted route lands on a plant, and ZARIA.01 carries no `JBRANCH` at all, so nothing else moved. What stays for the window is the feel of it: `cargo run -q -p ll_game -- --level zaria-02 --give "watering can"`, pour the low one, climb the stair, and judge whether each hop reads as ONE branch.

**THE STAIR IS THE LEVEL'S: THE STRENGTH IS MEASURED PER BRANCH, THE BRANCH ANSWERS THE CONTACT, AND THE STAIR IS CLIMBED IN ORDER** (2026-12-05, later the same day, at the same three branches — four reports: "apply all behaviours of that branch to rest 2 branches, only check that strenght of throwing will be enought/not to big to achive, from first branch second, from second third and from third platform close to two parrots"; "third branch can throw lion out of up line of level, but only that much as neccessary to achive next platform"; "branch should reacts not on jump but on contact after fall, so it throw up not when lion standing on branch nad presing jump, should after press jump normally go up, and bounce after hit surface of branch"; "branches must be use in order, it is imposible to jump instantly form third branch, first must be jump from first to second, and from second to third, but it is possible to jump multiple time on same branch since jump to next, on fail lion must start on first"). FOUR LAWS, ONE READING OF THE LEVEL, AND NO NEW NUMBER ANYWHERE.

**WHY ONE TYPED NUMBER CANNOT DO IT — MEASURED FIRST, AND THAT IS WHY THE ENGINE WAS SENT TO THE LEVEL.** The paragraph above found 200 as the one value that stairs the three branches; the first report asks two things of it at once — "enought" for each link and "not to big" for each link — and at ZARIA.02 no value does both: +150 over his own jump misses the top branch by 6 px, +200 stairs the branches and never makes the crossing to the parrots' hill, +400 skips branch 2 and lands on the top one, +600 reaches the hill with ~240 px of arc above the map's top edge. The invariant — one rule, applied the same way in every case that meets it — is kept by measuring one rule per plant, not by typing three.

**THE STRENGTH IS READ FROM THE LEVEL AT THE LOAD, PER PLANT — `plant_throw::measure`, called from `assets::load`, carried in `LevelAssets::plant_throws`.** The load is the one place that holds the level's ground polylines and every plant's drawn surface together, which is what the question needs. Asked of a plant that has a throw in its own rows (`gadgets::is_spring` — the `TREE` by the rhino has none, so its crown is a target and never a chain step): the LEAST straight-up let-go whose arc comes down on one of the level's platforms. A platform is another spring plant's drawn surface first — the stair the level drew — and only where none of those is a step, the level's own ground polylines, its shelves, hills and walkways: that is the second half of "from third platform close to two parrots", and it is the level's ground, not another plant. A candidate more than one body below (`plant_throw::REACH_DROP_PX`, one `lion::BODY_TOP` plus `lion::STEP_TOL`) is the way DOWN, and falling needs no spring — which is why the top branch is sized for the hill and not for the shelf 240 px under it. Nothing is asked past `plant_throw::REACH_LIMIT_PX_PER_S`, a bound on the search, not a feel knob. And no platform his own legs reach is asked at all: his legs are asked HONESTLY — with `lion::JUMP_VELOCITY` from the point of his own surface nearest the target, and the sideways half his body gives him (`lion::AIR_ACCEL` up to `lion::AIR_INTENT`) — and asked of the platform as ONE platform: if any part of it is a step he can already take, it is a place he can stand and the branch is not asked to compete with his keys. (Asked point by point, this level's top branch was sized for the far end of the level's own top path 60 px west of it — its near end is a step across a gap his jump takes, and its far end a cheaper ask than the hill, which is the step the report names.) Of the platforms left, the cheapest is the next one, and the strength is the least its nearest point asks. The arc is the engine's gravity (`lion::GRAVITY_RISE`/`GRAVITY_FALL`) and the margin one walking step, because that is what his feet meet a surface by.

**WHAT ZARIA.02 ANSWERS** (cross-checked 2026-12-05 at `jump_velocity=490`; printed, not asserted, by `gadgets::tests::probes::branch_chain_probe_prints_the_hops`, and pinned by `the_level_writes_its_branch_stair`):

| the branch | its next platform | its own least let-go | and only after |
|---|---|---|---|
| (1308,575) | branch 2's own surface, at (1200,423) | +106 px/s over his own jump = 596 | nothing: it is the stair's first step, any arrival |
| (1140,440) | the top branch, at (1198,258) | +199 = 689 | the branch at (1308,575) threw him |
| (1138,275) | the hill the two `PARROT`s patrol over, at (1412,318) | +605 = 1095 | the branch at (1140,440) threw him |

A STEP THE STAIR CONTINUES FROM GETS A SMALL HEIGHT BUFFER — `plant_throw::CHAIN_STEP_BUFFER_PX`, half a body, 28 px of rise added to the measured let-go (2026-12-05, later the same day, at the same three branches: "first and second branch should have little buffer of jump high"). The bare minimum is the arc that just lands a body on the next surface; when the lion is thrown at a branch he will be thrown FROM again, grazing its edge is a landing the stair cannot continue from, and the two reports of that hour asked for the hop to read as a hop. **ONE RULE, NOT TWO KNOBS**: the buffer rides a step whose target surface belongs to a plant whose own rows name `A_JUMP` — a platform the engine knows it will be asked again from — and a chain-end (the level's ground, a hill, a shelf, a `TREE` crown that throws nothing) keeps the bare minimum, which is the third report of the earlier hour still holding: "only that much as neccessary to achive next platform". At ZARIA.02 that key is exactly branches 1 and 2 and nothing else: their asks went +46 → **+106** and +149 → **+199**, and the third step, aimed at the parrots' hill — ground, not a plant — stayed at its measured +605. The record this overrides is the same paragraph's own "the strength is the least its nearest point asks": least is now least-plus-a-half-body where the stair continues, cited in `plant_throw`'s module doc and registered as an exception in the `tunables` census; no `config/` file carries it. Pinned by `the_level_writes_its_branch_stair` (the two buffered sizes and the un-buffered third) and climbed end to end by `the_branch_chain_stairs_one_branch_at_a_time`; the probe prints all three (596 → 689 → 1095) at `cargo test -q -p ll_game --lib branch_chain_probe -- --ignored --nocapture`. The hill crossing is the narrow part of the level and it moved with the buffer: the descending arc must come down through y=318 inside x∈[1412..1538] or it sits on the shelf at y≈502, so the climb script the pins run was re-cut at the same commit, and the accepted route's anchors re-recorded with it.

Three different numbers for three different steps — 125 px, 165 px, and a 214 px crossing — and none of them is in a file: not in `config/levels.ron` (a per-level section may never reach what the level's own `manifest.ron` states), and not in `config/game.ron`. `plant_spring` (200, the number the paragraph above measured) is what stands WHERE THE LEVEL CANNOT BE ASKED — a test fixture, a level that places one isolated branch, a bundle whose art this repository does not carry — and it does NOT over-ride an answer the level gave: "only that much as neccessary to achive next platform" is a maximum as well as a minimum, and a property that over-rode the level's answer would be this engine answering instead. The third row's arc is the one throw in the level that leaves the map: it tops ~240 px above the top edge, which is what buying the ~1.5 s of air his own intent needs to walk 214 px costs, which the report allowed, and which a minimum takes no further than the hill itself — `the_branch_chain_stairs_one_branch_at_a_time` keeps the top under 400 px over the edge and the landing on the hill.

**THE ORDER IS THE SAME MEASUREMENT READ FROM ITS OTHER END — `PlantThrow::previous`:** the platform this branch is sized for belongs to a branch that had to throw him there first, and where that platform is another plant, that plant is named. `spring_the_jump` answers only a body whose last throw (`Lion::thrown_from`, set at every throw, both families) is that branch or THIS branch — so he may bounce on one branch as often as he lands on it, which is the second half of the report's sentence, and he may not enter the stair at its top, which is the first. And `gadgets::ends_the_flight` clears the history where his feet find the level's own ground — asked about every plant in play at once, because standing on one branch is not the end of the flight to the branch under it — so "on fail lion must start on first" is what his feet do: no teleport, no respawn, no new state. A fall puts him on the level, the level ends the flight, and the only branch that answers an arrival there is the one with nothing before it.

**THE ASK IS HIS BODY HITTING THE SURFACE, NOT HIS FINGER ON THE JUMP KEY.** A press while he stands on a branch is `lion::JUMP_APEX_PX` and nothing else — his own jump, and the machine stays in `A_WAIT`; the branch answers the meeting: feet on the surface it laid (`feet_on_polyline`, the one standing question) while the tick before found him in the air and falling. That is what makes it a trampoline rather than a launch pad, and it is the half of the 2026-12-04 law that is struck here — `Gadget::stood_on`, cited as replaced went with it. Measured live, the level's own route (grow the low one from the can's walkway, walk west up the drawn arm, press once, and let the branch do the rest): `cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --give "watering can" --spawn 1330,569 --steps 500 --script 'e0.2,e0.2,x0.5,i0.2,a0.8,i0.3,j0.6,i0.5'` — he goes up 113 px with his own jump, and the log says `the grown plant springs: its A_JUMP answers the landing on it at (1250,546), the lion let go at 596 px/s`, then the same line again at the same place on the next landing: 596 is 490 + the 106 the level asked — its minimum 46 plus the half-body the stair continues with, not 690.

**THE STRONGER ASK CUTS THE WEAKER ONE SHORT — `Gadget::answer_at_rest`.** What made the paragraph above work at all, found in the window and not in the pins: measured live before the fix, the same jump got up, came down, and the branch refused him — because on the way UP his body had brushed its leaves (`gadget jbranch shakes: its A_SHAKE answers the touch at (1250,542)`), and four rows of 500 ms of shake were standing between the landing and the rest state's `A_JUMP`. The brush is a real ask and keeps its gesture; the contact outranks it, and the user's sentence says the bounce comes when he HITS the surface. So the landing asks, and where the machine is not standing where that ask lives it takes the record's own way there first: end the state that names the ask (its rows running out is what `Gadget::step` does anyway), or follow the current state's own `AC_BREAK_NEXT`/`AC_TIME` line one step nearer the rest state. Nothing is invented, no state is skipped by name, and a machine whose states name no way home answers nothing, exactly as before.

Pinned by `the_level_writes_its_branch_stair` (the three sizes, the three `previous` links, and what each one is aimed at) and `the_branch_chain_stairs_one_branch_at_a_time` (the stair climbed with NO key after the first jump, every landing a throw and each throw asked only by the step before it; the same branch throwing him again and again with no steering at all; a short fall onto either later branch with no stair behind it answering NOTHING and still holding him — the state a failed step leaves him in; and the same stair with ONE number swapped back, the top branch at `plant_spring`: the stair still climbs and the hill is not reached, which is what the measured +605 is for). The measurement is printed by `cargo test -q -p ll_game --lib branch_chain_probe -- --ignored --nocapture`; `PROBE_PLAN=0` takes the level's sizes away and prints the same runs at the property's number, which is how both halves of "enought/not to big" were compared. Claiming nothing new in the level, no load line and no anchor moved: the three `JBRANCH`es were already armed and ZARIA.01 carries none. What stays for the window is the feel of the stair and of a repeated bounce: `cargo run -q -p ll_game -- --level zaria-02 --mute --give "watering can" --spawn 1330,569` — pour the low one, walk up its arm, and climb it in order. The census line this closes is docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02.
**THE PARROTS' BRANCH IS GROUND, HOLDS THE LENGTH OF A WALK, THEN FALLS AND GROWS BACK** (2026-12-05, the user: "near parrots is branch without leafs it should be solid and after while of touching it should fall down with animation branch_branch.png"; and the same day at the same branch: "branch near 2 parrots should give more time before fall, it should make achivable next tree close of the berlo using standard jump"). ZARIA.02 places exactly one `BRANCH`, at (1532,279), and its `collision` `0,0;80,0;` is a line `(1532,269)-(1612,269)` drawn out over the hill the level itself lays at `(1412,318)…(1538,268)`, under the two `PARROT`s at (1450,220),(1550,210). The engine had drawn it and ignored it: `BRANCH.MOV` is a wound machine and a whole cycle of one — `[A_IDLE] A_WAIT(1)=AC_START` (the rest state's only start is the engine's own start: it waits for a body), `[A_WAIT] A_BREAK(1)=AC_TIME` and `A_IDLE(1)=AC_OFF`, `[A_BREAK]` six rows of 200 with `sample=33` ending `AC_BREAK_NEXT`, and `[A_GROW]` handing back to the rest — the art is one sheet, `branch_branch`, twelve frames: the rest state holds frame 5, `A_BREAK` walks frames 6-11 in six rows of 200, `A_GROW` walks 0-4 in five of 300. So the record wrote the behaviour and only its art was ever run. THE GROUND IS THE RECORD'S LINE: unlike a plant, this machine's picture and its `collision` record say one place — the level drew the branch and its art draws the same branch — so the surface is the authored polyline, laid at the load and taken away when `A_BREAK` starts, coming back only when the record's own regrowth reaches `A_IDLE`: `level_build::branch_ground`, and the surface moving with the state is the same law the boulder's `A_STAND` and `lay_grown_plant` already run — ground that appears and goes during play. THE ASKS ARE THE BODY'S, EDGE BOTH WAYS: standing inside the box of the frame it is drawing asks `AC_START`; walking off before it breaks asks `AC_OFF` and the branch hangs again, so one stand is one fall (`Gadget::contact` is edge-only for this family, as it is for the plants). TWO RECORD FACTS THE ENGINE CANNOT CARRY, AND THE LAW WHERE EACH LANDS: `[A_WAIT] time=10,30` is a RANGE and `ll_format::mov` carries `time` as one `Option<u32>`, so no number reaches the engine with the state — the while a touched branch waits is the named property `branch_hold_ticks`, which is why it is a property and not a literal. And `[A_BREAK] A_TO_GROW(1)=AC_BREAK_NEXT` names a state the bundle cannot carry at all: `[A_TO_GROW]` writes no `seq=`, so the cook has no sheet to bake and `ll_cook::pipeline` drops the state; that block's only line is `A_GROW(1)=AC_TIME` and `[A_GROW]` begins at the frame `[A_TO_GROW]`'s single row draws, so the chain continues into `A_GROW` and what is lost is an artless beat. No other family this engine drives hands off to a dropped state. THE WHILE IS MEASURED AS THE LEVEL'S CROSSING, NOT AS A FEELING: the branch is 80 px and `run_speed` is 100 px/s, so walking all of it and taking a jump off its far end is 0.8 s plus ~0.7 s of flight — and the value went 96 (0.8 s, one crossing, which is what "after while of touching" read as in the morning's build) → 150 → **300 ticks = 2.5 s, three crossings**, room to walk it, stop, aim, and jump, while a body that simply stands there still gets the break. That the break comes at all is what the second report asked to be possible: from the bare branch's far end his OWN jump — `jump_velocity`, no plant, no spring — reaches the branch the `BERLO` at (1920,190) hangs its coconuts over, the level's own polyline `(1718,215)…(1820,242)`; the standard jump from the bare branch's west end does not, which is the level's reason for the walk. Pinned by `touched_branch_breaks_off_and_grows_back_taking_its_ground_with_it` (its line as ground, the touch asking `A_WAIT`, the hold outlasting 200 ticks and the break coming by ~260, the ground gone with the break, the level's own hill not displaced, and `A_BREAK` → `A_GROW` → `A_IDLE` by the record's own hand-offs), `a_body_leaving_a_waiting_branch_asks_it_to_hang_again` (`AC_OFF`), and `the_bare_branch_holds_long_enough_to_walk_off_and_jump_to_the_berlo` — step on at its west end, walk all 80 px of it with the machine stepped as the engine steps it, stop, and jump east: it is still `A_WAIT` at the let-go, its line is still ground under him, and he comes down on the `BERLO`'s branch. Whether 2.5 s READS as a while, and whether that jump reads as a fair one, stay the window's: `cargo run -q -p ll_game -- --level zaria-02` and walk out to the parrots.

THE ROPED SPRING THROWS A LANDING ONLY WHERE ITS PICTURE BENDS, WITH ITS OWN ART (2026-12-04, the user, of "the line on the top": "line on the top should work like trampoline, throw lion up sync with animation", and on the same object "in context o line only middle part of them shoud throw lion, in place when it is scraped, rest of line should not invoke animation and throwing", and three reports later at the same rope: "as long as i keeps bouncing around middle it shouldnt fall, before first knot and after last knot line should be penetrable and lion shouldnt bounce"). ZARIA.02's `JROPE` at (490,230) is that line: its `collision` array is (490,235)…(695,230), tied at its left end to the level's own ledge polyline (460,235)…(495,235), crossing the 164 px gap to the next ground (859,283)…(1145,269), with the platform (520,433)…(682,446) 200 px below it. Until this law the level had a picture of it and no body: it was a plain prop. Its record winds itself like the other ZARIA.02 machines do — `[A_IDLE]` keys three gestures to the level's three conditions, `A_JUMP1(1)=K_GEN1`, `A_JUMP2(1)=K_GEN2`, `A_JUMP3(1)=K_GEN3`, each on its own sheet (`jrope_bat3/2/1`), each six rows (150,150,150,200,200,200 units = 263 ms on the ÷4 row clock) and each ending `AC_BREAK_NEXT` back to the rest, so the gesture is repeatable by the record's own hand-off. And its art is a spring's art: frame 0 is the line at rest, frames 1-4 are the same line drawn DEEPER (63→113 px below its anchor — the sag under a weight), frame 5 moves the anchor up 39 px and draws the head ABOVE it (the recoil), frames 6-7 are rest.

WHAT PART OF THE LINE ANSWERS IS READ OFF THE PICTURE, NOT TYPED — this is the engine's second reading of the same rope, and it replaces the first (`spring_end`, a flat fraction kept silent at each end of the authored line, 0.25 then 0.2). The picture is 460 px wide and its own `source_anchor` (14,·) puts column 0 at world x=476, so it draws a rope from x=476 to x=935 — far past the record's own far point at x=695. Its thick blobs (columns of ink far deeper than the drawn line's own 5-6 px) are where it is tied and where its segments meet: x≈491-507, 613-623, 799-805, 904-922. The first and last of those are the ties the rope hangs from; the segment drawn sagging lies between the middle two. The level authored its surface as x=490..695, so the FIRST free knot stands inside the record's own line and everything left of it is tie into the level's ground polyline, which ends at x=495. THE BEND IS THE SEGMENT BETWEEN THE TWO FREE KNOTS AND THE SURFACE RUNS TO IT, PAST THE RECORD'S LAST POINT (the user's third word at this rope, same day: he pasted the level's own rope art with a red line drawn at each of its two free knots — x≈625 and x≈810 in the world's coordinates — and wrote "it shows when should be in the middle arrea when lion should jump on rope, it is similar to implemented"; his earlier words had asked for "the middle part" twice and for "before first knot and after last knot line should be penetrable"). So `spring_start` = 0.649 (x=623, the first knot's far edge) and `spring_stop` = 1.507 (x=799, the second knot's NEAR edge, symmetric with the start), both fractions of the authored line's length (named properties; the code's numbers are `gadgets::SPRING_START`/`SPRING_STOP`). A stop past 1.0 is the engine's one override of this record, cited where it runs: `line_under` reads the authored line ON past its last point, along that last segment's own direction, to where the picture's next knot stands, and the fraction keeps the record's scale (`1.0` stays the point the level wrote). Measured off the same sheet before it was allowed: the drawn rope's top edge across that 104 px is straight — a fit of its columns between the two knots leaves at most 1.3 px of residual — and the record's direction diverges from that edge by under 4 px over the whole stretch, so continuing the line continues the picture instead of inventing a shape. (That measurement argued that the record's line could STAND for the picture's across that stretch; the surface law below supersedes the argument — the height is read from the sheet now. The extension itself stands for what the picture says: the ask ends at its own next knot.) Everything outside the two knots asks NOTHING: no gesture, no hold, no throw; a body falls through the picture — including the 104 px of drawn rope the record never wrote and the tie right of the second knot. `the_ropes_spring_span_is_what_its_art_draws` decodes the cooked sheet and refuses if either end of the span disagrees with the knots as drawn, so both numbers are the art's and not remembered ones.

THE SURFACE UNDER HIM IS THE LINE THE PICTURE DRAWS, NOT THE ONE THE RECORD WRITES (2026-12-04, at the same object: "bumping surface shouldnt by flat it should follow the line shape(be lower)"). ZARIA.02's `JROPE` writes `collision` as a straight two-point line — y=235 at x=490 to y=230 at x=695 — while its own sheets draw a sagging one: measured off the cooked bundle, its UPPER edge hangs 17-24 px BELOW that line at every x of the bend (at x=711 the record's line is y=230 and the drawn edge is y=253). The engine stood him on the record's array first and on the authored polyline second, and both left him ~20 px above his own rope while its art bent under him (rendered at `--shot`, and the live log took him at y=230). So the surface is read FROM THE PICTURE: `rope_art` measures each of the rope's frames once when the bundle loads (`LevelAssets::rope_pictures`, from the same PNGs the renderer is given) and the ask, the hold and the throw all look that up at the x he is at, in the frame the row clock is playing (`Gadget::current_frame`) — picture and physics one reading, no typed sag, no parabola, no per-format table. THE RECORD THAT IS OVERRIDDEN, AND ONLY IN HEIGHT: `JROPE`'s `collision` array's y. Its line still decides WHERE a surface exists at all — its ends, `line_runs_to` past its last point, and the span fractions above, which are the knots this same picture draws. A rope whose art gives no line to stand on says so at `warn` and runs on its record's line: the honesty the cook's unknown-record fallbacks hold to, which is what a clean cook's silence and the accept harness depend on. THE BED GIVES, AND THE HOLD MAY FOLLOW IT NO FURTHER THAN IT MOVED (same words): the format he landed on draws a bed 74-79 px deep, and what bounds the carry is that picture's own step — the distance its surface moved under him since the last tick (`Gadget::held_surface`), never a typed slack. A body rising on his own key is never pulled: the hold keeps its bed under him, it does not reel him in. The hold and the throw share that one test (`on_the_line`), which is what stops the picture's own recoil from cancelling the throw its recoil row is supposed to make. Pinned by `the_ropes_surface_is_the_line_its_picture_draws` — the picture's numbers at x=711, a body caught on the drawn edge and carried down the bed the cycle draws.

WHICH OF THE THREE DEFLECTIONS A LANDING ASKS IS THE ONE WHOSE ART BENDS NEAREST WHERE HE LANDED (2026-12-04, at the same object: "in cooked graphic there are 3 rope deflection formats that should be different dependly of possition"). THE SUPERSEDED READING, cited where it ran: `spring_the_rope` asked `K_GEN2` alone — the same reading this engine gave the grown branch's `A_JUMP(1)=K_GEN2` (the lion's own jump IS the level's second condition, §above), on the reasoning that `K_GEN1` is the can's word, the can owns no rope, and nothing in this level says what `K_GEN3` waits for. That is why every landing at every x drew one bend. WHAT THE ART SAYS: the three formats are the same gesture drawn at three places. Their deepest rows hang 77 px (`jrope_bat1`, drawn by `A_JUMP3`), 76 px (`jrope_bat2`/`A_JUMP2`) and 78 px (`jrope_bat3`/`A_JUMP1`) below their own rest picture, with centres of deflection at x≈703, 712 and 719 — one format bending left of the sag's middle, one at it, one right of it. So the engine asks the format whose `rope_art::RopeArt::bend` stands nearest the x his feet met the line at; no table of positions is written in the engine, and `the_ropes_three_deflections_answer_three_places` refuses if the sheets stop agreeing with those centres or the ask stops following them. The choice CANNOT move a cycle, which is what makes it a picture law and not a timing one: the three states' row timelines are identical (150,150,150,200,200,200 source ms) and all three hand back through the one `AC_BREAK_NEXT` — asserted by that pin, not assumed. With no picture to measure — a test fixture, or a record whose art this repository does not carry — the engine asks `K_GEN2`: the reading before the art was read, and what keeps a rope with no sheet answerable at all.

THE ASK IS A CROSSING, NOT A STAND: the line is not terrain and nothing holds the lion there, so the ask is his feet crossing it with fall on him (`feet_above_line` the tick before, on or past it now). THE THROW IS SYNCED, NOT EARLY: the rope takes him (`Gadget::catch_lion`), keeps the line its PICTURE draws under his feet through the sag and the recoil, WHEREVER HE HAS WALKED TO (`carry_on_rope` — this is the hold `carry_on_winding` is for the cat's art box, read from the rope's own frames instead of from a picture box: it holds a SURFACE, not a place, and the surface under him is the line at his own x. THE HOLD IS THE SURFACE, NOT A PIN (2026-12-04, the fifth report at this rope: "when im pressing button forward on rope lion barerly moving forward"): the first reading wrote his x back to the x that took him for the whole of its rows — 210 ms of the 263 ms cycle deaf to his key, a cycle carrying him the ~8 px his air made, which is the report; measured, every sideways keep from 0.2 to 1.0 answered the same one throw and a fall. Pinned by `the_ropes_bump_is_vertical_and_its_hold_walks_with_him`: mid-bend with a direction held he travels 18 px along the line through one hold (659 → 641) and is let go where he walked to), and lets go at `FLING_MOMENT` into its own rows — the one law the cat's plant already runs, which on this record is 210 ms of the 263 ms cycle, on that recoil row. THE BUMP IS ALONG THE LINE: `rope_throw` returns his landing speed with the throw, so he leaves going straight up — a deflection is a line bending back up and has no sideways half — and his air is the level's one air from the throw on (§below). THE HEIGHT IS A BUMP, NOT THE PLANT'S LAUNCH (the user, back at the rope in play: "rope trampoline should continously bumping lion, not only once", "rope trampoline throw lion to high", "as long as i keeps bouncing around middle it shouldnt fall"; and once the bed followed its own picture, "lion on rope should be bump higher"): `rope_bounce` is the code's 300 px/s (`gadgets::ROPE_BOUNCE`), and the shipped `config/game.ron` states the same number. A bump's height is TWO numbers — the impulse and the bed's own recoil — and at the drawn bed the impulse adds `lift²/2g` on top of the ~30 px the bed gives him before any impulse is applied, because the throw lands on the recoil row (`FLING_MOMENT`), which is already lifting him past the place the line caught him. Measured standing at one x on the middle of the bend (`--spawn 711,150 --script 'i12.0'`, the highest point above the catch point): 240 px/s → 53 px, 280 → 61, **300 → 66**, 320 → 71, 360 → 82. 300 px/s is the highest number that keeps both laws those reports asked for: standing on it the rope re-asks forever (16 takings and 16 throws in 12 s at one x, the ground never taken, no drift) and his rise stays under his own jump's 100 px, where a jump and not a spring decides (`the_ropes_bump_stays_under_his_own_jump`). WHY THE OLD 240 GOES: it measured 24 px up because its bed was FLAT — a straight 205 px array, an ask that stopped at 72 px of drawn sag, and a hold that pinned his x. The 320 px/s that was measured as a launch — 43 px of height, ~50 px of drift per bounce, one landing of a walking lion already past the knot — argued about the WIDTH of the bed, and that bed is now the picture's own bend: at this one 300 px/s drifts nothing when he asks nothing and carries him across when he holds a direction.

HIS AIR IS HIS OWN — THE LEVEL'S ONE AIR (2026-12-04, the same two reports: "when im pressing button forward on rope lion barerly moving forward", and asked how it should answer, "when lion is bumped up it should works similar like during jump in air"). The throw is `Lion::bounce`, the engine's one way a machine lets a body go, and it keeps his air control: there is no roped exception. The superseded one was `rope_sideways` (the code's 0.2, `Lion::roped`, cited as replaced), written the same morning to hold the two earlier asks together — "as long as i keeps bouncing around middle it shouldnt fall" and "before first knot and after last knot line should be penetrable" — and its own reasoning is why it goes: a 72 px bend and the level's free air (140 px/s of intent, the same his jump gets) cannot both be true, and that reading bought the bend out of his control. What bounds a bounce is the throw's height and the hold, not his intent: a body that asks nothing comes back down on the part of the picture that bends (13 throws in 2 s at one place; a 12 s standing run never reaches the ground), and a body that holds a direction travels the level's own speeds — on the line while its rows run, in the air after it — to wherever the picture's line ends, which is what a rope is drawn for. Pinned by `a_machines_throw_leaves_his_air_his_own` (in `lion::tests`): his own jump and a machine's throw reach the same sideways speed at the same air cost; a machine's number is a height, never a control. The plants are untouched (`catapult_throw`, `spring_the_jump`).

Measured live, with the level's animals out of the way (`--no-creatures`, §the launch flags table in docs/testing-and-harness.md): `cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --spawn 660,150 --steps 900 --script 'i2.0'` says `the rope takes the landing at (660,252): its A_JUMP3 asks, the lion is held on the line its picture draws` and `the rope throws: its A_JUMP3 recoil lets the lion go at (660,224) at 300 px/s, 38 px up` — ten times, every one at x=660, and with the LEFT format's bend because x=660 is where that format's art bends (§above) A HELD direction toward the tie, the same command with `--script 'a1.0,i4.0'`: he is taken at x=675 and thrown at x=653, back past the knot the ask lives behind — the ask is the crossing, and the release only asks that the line is under him (`on_the_line`, `rope_surface`). A HELD direction toward the gap, `--script 'w1.0,i4.0'`: the takings walk right with him and the last release stands at x=769 (`takes the landing at (747,253): its A_JUMP1 asks`, thrown at 769); past the picture's second knot the line stops bending and the level's own ground takes him. Where the line is NOT under him the release is refused — `the rope's throw cancelled: the lion left the line`, at `debug`, and the walk-off chain in `a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go` is what exercises it. Asked anywhere on the drawn bend the line asks: `--spawn 640,150`, `700,150`, `750,150`, `790,150` with `--script 'i2.0'` each take 10 landings and throw 10 times — the higher bump is a longer arc, so fewer cycles fit in the same 900 steps; asked at x=810 or x=830 — the same picture, right of the second knot — it asks not once. THE CHAIN THE PICTURE POINTS AT, END TO END: `--spawn 711,150 --steps 3000 --script 'i1.2,w1.6,j0.4,w2.4'` falls on the middle of the drawn bend, is taken at (711,253) and thrown there, taken again and thrown at 717, then the held direction carries him to the next taking at (778,252) near the second knot — each time with the format whose bend stands there; the script's jump (which the grammar takes with the running direction still on him, `inputs::Script`) puts him on the level's own top path at x≈971, y≈267 and he walks it to its end at x=1145 — the ground its `JBRANCH` at (1138,275) stands on. The same chain with a STANDING jump ends at (1132,271) on that path, which is what the pin asserts; the numbers of both are printed by `chain_probe_prints_the_walk`. That chain is what the extension was for: before it, the record's surface stopped at x=695 and the top path begins at x=859, and ~50 px of air was missing. Pinned by `the_rope_throws_the_lion_that_falls_on_the_middle_of_its_line` (the crossing asks `K_GEN2`; nothing is thrown while the line is still bending; the release lands on its recoil row; the gesture re-arms), `the_ropes_line_asks_nothing_where_its_picture_is_tied` (its tie and the left of its knot: no gesture, no hold, no throw — and the bend of the same line does ask), `a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it`, `a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go` (taken mid-bend, up, and down on the level's own ground: the walk-off chain), `the_ropes_bump_is_vertical_and_its_hold_walks_with_him`, `the_ropes_bump_stays_under_his_own_jump`, `a_machines_throw_leaves_his_air_his_own` (in `lion::tests`), `the_ropes_spring_span_is_what_its_art_draws` (both ends of the span measured off the cooked sheet), and `the_ropes_bend_carries_him_across_to_the_ground_its_branch_stands_on` — that chain, run on the level's OWN records: its rope, every ground it writes, and the `JBRANCH` it places; `the_ropes_surface_is_the_line_its_picture_draws` (the surface read off its sheets, the body caught on it and carried down the bed), and `the_ropes_three_deflections_answer_three_places` (the three formats, their measured centres, and that they are one timeline). The measurements these laws quote are printed, not asserted, by `crates/ll_game/src/gadgets/tests/probes.rs`: `cargo test -q -p ll_game --lib gadgets::tests::probes -- --ignored --nocapture` with `PROBE_SCRIPT` and `PROBE_BOUNCE` in the environment. Claiming the family moves ZARIA.02's load line from `gadgets armed: 34` to `35`, which is the one word its accept anchors re-recorded for; the census line it closes is docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02.

THE ENGINE ASKS NO MACHINE BY A KEY IT NEVER WROTE, AND THE CAN SPEAKS ONLY TO ITS OWN FAMILY (2026-12-03, the user: "that puring close rigno should invoke growing of tree_tree asset", and "plant should answer when lion staing on platform"). The condition a pour carries is not a class constant: `gadgets::pour_ask` reads it off the machine's own rest state — the condition on its `A_GROW`/morph transition — and asks THAT one. ZARIA.02's `TREE` (the `ANIPL2` dummy `tree.mov` at (750,660), the one by the rhino) writes `[A_TO_GROW] A_GROW(1)=K_GEN2` and never names `K_GEN1`, so a `K_GEN1` ask left it standing there unused while every other wound machine answered; asked by its own key it grows and its authored `collide` line `0,0;60,0;` stands as ground, exactly as the `JBRANCH`es lay theirs. It is claimed as a plant and poured at like one, and it takes the spring law with the family — but its own grown `A_WAIT` writes no `A_JUMP` row, so it carries no spring: the spring belongs to a plant whose record names one, and the engine invents no lift the rows don't. The other half of the same law is a family gate: `answer_the_pour` answers only plants, signs and ladders, because those are the machines the can owns. A word that reaches everything is not the can's word — this is what stopped the level's 24 `POCISK` bodies (they too wait on `K_GEN1`) from being watered into flight. Pinned by `the_tree_answers_the_pour_by_its_own_key_and_its_trunk_becomes_ground` and `the_can_answers_only_its_own_machines_and_no_other_placement`; the measured chain at the rhino is `cargo run -q -p ll_game -- --level zaria-02 --give "watering can" --spawn 715,669 --steps 700 --script 'e0.2,e0.2,x0.5,i4.0'` — its log says `gadget tree answered by the level's pour` and `the plant at (750,660) stands: its grown picture is ground`.

**A SIGN'S NUMBER BELONGS TO THE BRANCH IT WAS LAID BESIDE, AND A PLANT UNDER HIS BOOTS IS NOT ONE THE WATER LANDS ON** (2026-12-05, the user at ZARIA.02: "number sign next to branch should appears after use water can next to it, currently using can on branch 3 shows number 3 on top and number 2 next to branch below"). The level's three `ZTABL` number-plates are not level-wide scoreboards: the records lay each one beside exactly one `JBRANCH`, and the distances are the level's own — (1310,545) stands 30 px above (1308,575), (1090,390) 71 px from (1140,440), (1090,235) 63 px from (1138,275) — while the NEXT branch of every one of those stands 125 px away or further. `gadgets::paired_branch` reads that pairing (nearest, within `SIGN_BRANCH_PX`); the constant is only the bound the reading needs and it sits in the record's own gap — 71 px is the furthest pair the level wrote, 125 px the nearest pair it never wrote — so it is a bound on reading a record, not a feel knob, and it is in the tunables census for that reason. Two halves follow:

- **A POUR NEVER ASKS THE MACHINE HIS FEET ARE ON.** `the_water_lands_on` is the one pre-pass that says which of the can's machines the water reached: every one of the family (§above, the can's family) the reach covers — `pour_reach` sideways, `pour_up` above — except the plant his feet are standing on. The standing test is the same line the chain law and the trampoline law read (`feet_on_polyline`, `lion::STEP_TOL`), so the three questions cannot disagree: what the plant counts as a stand, the can counts as a stand. A branch he is standing on is not a branch he is pouring on, and the report's lower number came from exactly that: he was on the middle branch and the water went above him.
- **A SIGN ANSWERS ONLY WITH THE WATER THAT REACHED ITS BRANCH.** The plate may well be inside the reach — (1090,390) is 63 px above the walkway at 433 — and it still stays dark unless the same pour reached (1140,440). One watered branch, one number. The plant itself is asked by the water on itself, sign law or no sign law (`the_pour_asks`).

Before this, the reach answered every machine it covered and the lower plate answered with the pour taken for the upper branch: the level showed two numbers for one watering, which is the report. Pinned by `a_signs_number_answers_with_the_branch_it_stands_beside` — it reads all three pairings off the cooked bundle, refuses if the record ever lays a sign nearer a branch this engine would not pair it with, and then asks the reported pour itself — and by `a_plant_the_lion_stands_on_is_never_one_the_water_lands_on` (his feet on its line at x=1330, nothing 40 px up the same x, nothing past where its line ends).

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

**A LEVEL CAN BE ALL WATER, AND THEN NOTHING COSTS** (the v0.4 order, 2026-12-12). ENA.03 writes no `DRECT` at all — the two laws above ask it, and it answers nothing, so on that level there is no
plunge and no cost to pay. Its water is the medium the whole level runs in, and the way through
it is the lion's swim family, under the control order of 2026-12-16 (docs/JOURNAL.md): the
direction keys AIM — they land his facing and run the steer art — and the swim key DRIVES the
aimed line, capped per axis; let go of the swim key and the body is not driven, the water gliding
him to rest rather than stopping him; a bottom stands him — walking the seabed and the record's
pair off it (`|K_JUMP,K_UP`) are the ground's laws, the one place the order does not reach — and
the level's own faces and `sufity=` lines are its walls and roof. Air does not
threaten there — the bubbles are scenery — and five seconds of swimming spend exactly nothing. The whole law, with the records it cites and the three it overrides, is
[engine conventions](engine-conventions.md) §The water that IS the level.

**AND ONE PASSAGE OF IT CARRIES HIM — THE CORRIDOR'S WATER MOVES EAST ON
ITS OWN** (the owner's word at that stretch, 2026-12-16, docs/JOURNAL.md:
the second stage goes right by itself and goes faster than the first, and
his next word the same day moved its start to the corridor's first block
and put the vertical on the arrows alone). A level's own lane blocks
(`RBLOK`) make a passage; from that passage's MOUTH — its first lane
block's own column — to its FAR WALL — the last lane block's column — the
asked eastward velocity has a FLOOR at corridor_current_px_s (150 px/s at
this engine's numbers, above the gait's 90 and the seabed walk's 100).
What that means at the controls: he goes east with nothing held, a held
back key cannot pull him west through it, and his keys keep everything
else — the direction keys still aim, and inside this band up and down
steer him on their own, no swim key asked (the water drives, the arrows
aim; outside the band the control order's gate stands), the tool still
fires, and standing on the corridor's floor is the same case as swimming
in its water, so the carry holds there too. It is a floor, not a push:
nothing is added to his speed, and outside that band — the level's first
stage, or its ride past the far wall — his own speed is the only answer.
Past that far wall the way back is closed as well: the view gives no
ground back and the picture's left edge holds him, the same ask RAN.01's
lava band already makes, and it is released only where the level names a
place west of the wall — a life sent back to its own crown. And the
sawfish school belongs to the corridor: east of its last lane block no
fish is drawn and none re-arms, while a body stood anywhere inside that
water is still met again and again. CITED, NOT DROPPED: the tracked-school
law of 2026-12-15 stocked the far water with this same school, and for one
day the carry's beginning hung at the level's last dripping ceiling
(`KROPLA`, x=2 202 here) — the end of its teaching water — before the
owner asked the earlier start; the corridor's own measure is the band now.
The law, its measurements and its pins are
[engine conventions](engine-conventions.md) §The corridor that CARRIES him.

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

WHAT IS A BODY IS THE ENGINE'S, NOT THE WORD'S (**RETIRED 2026-12-13**, opened 2026-12-02 at the user: "on ZARIA 1 map SEP and SEP2 models are permeable"). The census above is the whole of what the
level wrote, and it has a hole in it: the two vultures carry no SOLID-family word in ANY state, so read literally they are not bodies at all and the lion walks through a bird that is pecking at him.
Playability then outranked the gap: an animal with attack rows — one that stands, walks or flies on the level's own ground — was a body in every state but its dying one, word or no word
(`Creature::is_body`, cited as replaced, retired with the law below), and the default was the giving-way kind, `SEMI_SOLID`, because that is what the level itself wrote for every other land animal: the bird was met, not
a wall stood in mid-air. What stayed NOT a body was the animal whose body IS its bite (`Creature::bites_on_contact` — a record with no attack rows at all, the lake's two fish): what reaches him there is
the water he is standing in, and it hurts him where it stands already. The word still said WHICH body — hard or giving-way — and every word the level wrote won where it exists; the default only filled
the hole. WHAT THAT HOLE WAS, KEPT: it was exactly one family in this repository's twelve bundles — ZARIA.01's `SEP` and `SEP2` — and the reading of "permeable" it stood against was that a pecking bird
stops a body; the owner's words of 2026-12-13 take that reading back and keep his own, and the measurement of both is in the law that replaces this one.

NOTHING STANDS A BODY BUT THE WORD ITS OWN STATE WRITES (**ENGINE LAW**, 2026-12-13, at the owner's ENA.03 correction window: told that a plant would hold him and asked what "solid" means for an
animal's body, the answer was **"Hurts, doesn't hold"**, with the standing list — "for now nothing is solid except that elements that i mentioned, i will tell what should be solid step by step"). The
word at the state the meeting happens in is the whole answer: `SOLID` holds and displaces the other body by the whole penetration, `SEMI_SOLID` gives way a fifth (and nothing for a touch of 5 px or
less), and **no word stands no body at all** — `combat::push_lion_off_bodies` asks the live state through `solid_word` and, where it writes nothing, asks no push in either direction. His "hurts" is
the other half and is NOT folded in: an animal's price is still asked in the picture it stands in (the law further down this section) word or no word, so ENA.03's 44 `RBLOK` blocks, its `KOLC` fields
and the bird above all still price a body that walks through them, and none of them moves him a pixel. Why the default is retired and not narrowed: he names his solid elements one at a time, which is
the opposite of a class-wide default, and the one family the default existed for is a family he had already named permeable two days earlier — a standing default was the engine standing between his
words and the game. WHAT THE DEFAULT MEASURED, KEPT NOT DROPPED: without it the lion walks THROUGH the vulture that is pecking at him — at ZARIA.01's own placement, 120 steps of the walk key carry him
clean past the body's box (`combat::tests::a_lion_walks_through_the_bird_the_owner_called_permeable`), and one meeting in that bird's picture still prices him; under the default the same meeting stopped
him at the near side and shoved him west. THE CENSUS, read of the records themselves so a reader can see what this law reaches: of the animals in the twelve bundles this repository carries, the families
whose states write a SOLID-family word — ZARIA.01/02's `PAJAK`/`NOSOROG`/`LICHA`/`CROCODIL`/`PARROT`/`SNAKE` and the animals of KADMAR.07, KARA.07, SADES.06 and TUNGA.11 — answer their meetings exactly
as before, and the families that write none — ENA.03's `PERLOPL`/`KOLC`/`REKIN`/`RYBKA`/44 `RBLOK`, ZARIA.01's `SEP`/`SEP2` — stand him nothing on the land; in the water a lion's own rows told of, every living animal of this family answers the giving-way half (2026-12-14, the paragraph below that one). Pinned by
`creatures::tests::what_a_meeting_is_is_what_the_state_it_is_met_in_writes` (ZARIA.01 read whole: the two bird families write no word in any state, the animals that answer wrote `SEMI_SOLID` themselves,
the fish write none) and by `combat::tests::nothing_stands_a_body_but_the_word_its_own_state_writes` (ENA.03's block and its urchin field answer one and the same nothing, down to the speed pressing into
the meeting). WHAT THE ROUTES SAID AFTER IT, CITED: at that acceptance the threading lanes of `ena-03-gaps`/`-wall`/`-ride`/`-corridor` no longer bounced off the block chains, their bolt lines moved by a few px, and the
mount's mark was answered from its band's TOP edge at (5 012,456) instead of its middle at (5 012,502) — that lane is retired by the paragraph below, which re-authored the routes whole; what the anchors record now, with its numbers, stands in `scripts/recipes/ena-03.sh`.

EVERY LIVING ANIMAL HOLDS A LION SWIMMING IN THE WATER HIS OWN ROWS TOLD OF (2026-12-14, at the owner's second ENA.03 list: **"enemies should be blocking, not penetrable, same like in zarias level"**. Asked at the measured controls which of ZARIA's two effects he means — that level's rhinoceros shoves him out of its body (into it at x=1 645, out at 1 631) before its bite throws him, and the throw-back alone already exists everywhere — **"A hold — bodies physically stop him"**; asked which of ENA's animals, against the PERLOPL ladder and the 13-px gaps measured here in 2026-12-02, **"Every living animal holds"**). WHAT THIS NARROWS IS THE ENGINE LAW ABOVE, CITED NOT DROPPED: "nothing stands a body but the word its own state writes" keeps its whole ground half — his 2026-12-02 retirement of `Creature::is_body`, cited as replaced stands, ZARIA's `SEP` and RAN's birds and every painted or unworded thing on land move him not one pixel — and the narrowing is keyed on the medium, not on a level name: the widened answer runs exactly where a lion runs the swim gait his own states author (`Lion::in_his_water`; `load_swim_medium` is the census, and measured again 2026-12-14 no other staged bundle's lion rows speak it, so the other three bundles answer their meetings exactly as the paragraph above pins, anchor for anchor). WHAT THE ANIMAL THEN ANSWERS IS ZARIA'S OWN NUMBER, CARRIED NOT INVENTED: the giving-way half of `mechanics::body_push` — a fifth of the penetration, nothing at a touch of 5 px or less, the speed pressing into the meeting left his — the same `separate_from_body` numbers the measured rhino gave; a `SOLID`-worded state keeps its own harder answer wherever one is met, and these bodies still never hold anyone up or pull anyone down. "LIVING" is read as the loop already reads it: a `Dying` animal, an animal the level has taken out of its picture, and a body under his own reaction's window — the paragraph below — hold nothing; and a placement that never became an animal at all (the `KROPLA` family, read by `creatures::is_actor` and outside this loop entirely) is unworded on land too and holds nothing here, which is what §The ceiling drips at seven points keeps — the drops
that family releases are priced at the picture and never held at the body. THE ELEMENT HE NAMED PERMEABLE ON 2026-12-13 — the green `RYBKA`, "Hurts, doesn't hold" — is taken back by his own later word: "every living animal" reaches the school, the fields and the blocks alike, and their prices are untouched. Pinned by `combat::tests::every_animal_holds_a_lion_swimming_in_the_water_his_rows_told_of` (ENA.03's unworded block and urchin field, the same 14-px meeting the ground-day pin asked, answered out of the body by 14/5 px under the gait, speed his) while `nothing_stands_a_body_but_the_word_its_own_state_writes` keeps the ground answer asked side by side. WHAT THIS MAKES THE OTHER HALF OF: a body that holds him is *answering that meeting*, and since 2026-12-15 the same meeting may not also bite him — the price of a row-armed animal in his water asks that its gesture had something to reach, and it is refused at exactly this census (`Lion::in_his_water`), the ground reading untouched. The law, its measurements and its pins: §Animals, “A BLOW HAS TO REACH HIM”.

THE BLINK KEEPS THE BODIES OFF HIM TOO: while `Lion::in_hit_window()` runs — the countdown of which the blink is only the visible half — no animal is moved and no velocity is taken. The guard reads
the window `hit_from` armed, the reaction's rows with the grace floor under them, not the flicker: up the rock with the pickaxe he is not blinking and still is not shoved.

NOTHING STANDS A FACE BUT WHAT THE OWNER NAMES (**ENGINE LAW**, 2026-12-13, at the same window, a day later: "for now nothing is solid except that elements that i mentioned, i will tell what should be solid step by step"). The list, as he has named it, is the wall and its foot — the `SKALA` at (1 896,704), for which his words were "the wall: before it solid, after fall penetrable, and after fall should appears check point crown" and "SKALA should be solid", and the głaz under it, the same picture in the same column, which his answer about that column keeps standing with the wall — and NOTHING ELSE in that level: not the coral bush at (305,610) ("the first one is not solid") — a word he took back at the same window an hour later, and the plant is the ONE element of that family he has stood since, in the next paragraph — not the ship's art or the oil film, not the kelp, not the anchors ("should hurt but not block"), not the painted `plan1a` scenery his first X was on, and not the `RBLOK` blocks. What the engine already refused (the painted atmosphere at `gadgets::is_painted_atmosphere`, the picture layer at `layer_art::PaintedGround::for_a_ride`, asked of a ride and nothing else) is what this list refuses too; the one thing it takes back is the block law of the day before, retired below with its measurement kept, not dropped.

THE PLANT AT THE OPENING IS THE ONE PICTURE HE HAS STOOD OUT OF THAT REFUSAL (**ENGINE LAW**, 2026-12-13, the same window, pointing at the coral the opening lane swims into: **"here lion should be blocked, find best way to do it, solid plant is option"**, and asked how much of it, **"coral whole box"**). The step-by-step list above is what makes one element of a refused family stand without the family changing: it is named by its own records — the `ANIBACK` placement that draws `aniback_krzak`, exactly one placement in the twelve bundles (`gadgets::is_a_solid_plant`) — and the `SOLID`-family word its state writes is still what stands the faces (`wall_faces`) — since the paragraph below, standing them at the plant's own drawing, 27 of them, from its top ink at y=206 down to the sand at y=611. The consequence is the level's shape, not an obstacle: the opening lane is walled, the tool the level hands its lion at (330,500) lies at the bottom of that column, and the only way in or out is over the top of it at a foot line above its top ink y=206, through the `RYBKA` gauntlet the level authored there. MEASURED, AND KEPT AS THE ODDS AGAINST IT: the reason this was refused — his own "the first one is not solid" of the same day, and the level starting its lion west of the box and putting its TOOL inside it — is exactly what he has now made a walled pocket, so the accepted routes cross high (their `u3.3` leg is what carries them over the faces' top edge, bolts out at the gauntlet) and dive in from above, which is what `ena-03-reins` and the threading prefixes of `ena-03-gaps`/`-ride`/`-corridor` now do. CITED, NOT DROPPED, the two numbers of that day this replaces: "the plant's are x=209..375, y=206..612" and "held east at any depth the body stops at centre x=177" — one face and one stop for every depth, which is the box the paragraph below moves; held east now stops the body at centre 177 at foot 300, 220 at foot 500 and 243 at the sand, where its own drawing is. The ship's art and the oil film beside it keep their refusals and their measurements; nothing else was named.

THE FACES A WORD STANDS ARE THE EDGES ITS OWN PICTURE DRAWS, AT THE HEIGHT THAT PICTURE DRAWS (**ENGINE LAW**, 2026-12-14, at the owner's controls on this level's opening: **"this plant is to thick… i cannot get to the reins"**, and asked what the wall should become: **"the wall can be as thin as possible, but it should be tall enough that the oysters can't be easily bypassed, so the wall should align with the plant's stem"**). His two sentences are the two halves of one law, and the record it overrides is his own answer of 2026-12-13 about the same plant — "coral whole box" — which is CITED, not dropped: the pocket he asked for stands whole (the tool at its bottom, the top edge as the only way in and out, the school and the `RYBKA` field pricing the way over), and what is taken back is the width of the wall. WHAT THE BOX DID, MEASURED AT THE CONTROLS AND AT THE SCRIPT: the plant's box is 166 px wide, the level's own tool is drawn at x=323..343, y=489..516 and is taken by the overlap of the lion's body box (`items::WorldItem::collect`, no reach of its own), and a body cannot stand where the wall's face is — so the only body that could hold the tool was one standing INSIDE the wall, in 166 px of wall. The accepted opening leg of that day, `u3.3,w1.5,d3.3,w0.8`, prints nothing at all now: the body comes to rest at centre 276 and never at the tool. WHAT THE INK MAKES: `wall_art::measure` reads the state's own shipped frames, row by row, and takes the outermost ink of each side; a face is stood for each stretch of rows whose edge keeps within `wall_art::EDGE_TOL` = 8 px of where that stretch began, no face spans more than `wall_art::MAX_SPAN` = `lion::BODY_TOP` rows, and a row with no ink ends the stretch; the east faces stand on the drawn pixel's outer boundary (+1) and the mirror and anchor are `lib.rs::frame_box`'s, the rectangle `present` paints, so the face is the ink and nothing outside it. The stem there is 38 px wide at its neck (x=270..308, y≈478..539) against the 64 px of a body, so a body down there is squeezed to one side of it, and the dive of `ena-03-reins` — `u3.3,w2.2,d3.3` — holds the tool at centre 304.6, foot 500, its east edge across the item's box: `collected reins at (333,516)`. WHAT IS NOT BENT is the height: the faces run from that state's topmost ink down, so the plant still walls the whole 406 px from y=206 to the sand with no gap in the run of bands, the way over is still its top edge, and the `PERLOPL` ladder is still the crossing that pays for it (§the school below, price 5 unchanged). A `SOLID` state whose frames cannot be read stands its BOX, as every word did before: that is the fallback, and it is what every test fixture of this repository — a manifest with no sheets to read — runs on. The other `SOLID` things that level names are unmoved for their own reasons, not this one: its `blokady=` strip is its own `walls` record, read by `level_build::the_water_the_level_authors`, and ZARIA.01's three `KAMIEN` are seated stones whose faces come when they come to rest (`Boulder::side_walls`), never at the load. THE LOAD AND THE MEETING READ THE SAME LAW (`gadgets::ever_stands_a_face`): asked whether a worded placement is a wall at all, the load reads the same art, which is why ENA.03 now says `the faces this level's SOLID words stand are armed: 81` where it said 6 — 27 the plant, 10 the głaz, 44 the skala's standing state — and the wall's face-swap lines in the accepted logs now move 44 faces at `A_RUN → A_DESTROY` and 17 at `A_DESTROY → A_IDLE` where they moved two and two. THE GŁAZ'S OWN MEASUREMENT STANDS UNCHANGED, and that is the test of what this law is not: `--spawn 1500,600 --script w8.0` still comes to rest at centre 1 702, because the rock is 24 px wide at the sand and its drawn edge lands on its box edge; what changes there is that it now stands ten faces hugging the drawing instead of two boxing it. Pinned by `gadgets::tests::the_solid_word_stands_faces_whatever_the_picture_is` (the whole armed list at the bundle, per kind, the plant's height and the edges of the bands at the opening lane, the głaz and the skala's probes) and `gadgets::tests::the_wall_stands_the_faces_its_states_write_and_they_follow_it_state_by_state` (44 / 44 / 17, state by state, off the shipped frames); the accepted numbers every route of this level now carries are at `scripts/recipes/ena-03.sh`.

THE GREEN FISH HE NAMED IS ANSWERED, AND NO LAW IS BUILT FOR IT (2026-12-13). Asked which element of his list the word about solidity reached, he pointed at the green fish — the `RYBKA` family, its green sheet `rybka_3001`, placed at (400,190), (1 040,200) and (1 050,400) among its 16 — and asked what "solid" means for it, the answer was **"Hurts, doesn't hold"**. That is what the two laws below already answer, so what landed is the element named INSIDE them, pinned by `combat::tests::the_green_fish_the_owner_named_hurts_and_holds_nothing`: its price is its record's own (`damage=30` on all 16 placements — the code's `LANE_BLOCK_PRICE` never reaches a family the records priced), its blow is asked in the picture it stands in, and the meeting holds nothing at its plainest degree: `A_RUN` and `A_ESCAPE` only, no `ATC_ON`…`ATC_OFF` rows and no bite gesture anywhere, which is the shape `creatures::bites_on_contact` names — the animal whose body IS its blow, therefore no body, moving the lion not one pixel where the block above gives way a fifth. Measured at the bundle the day the answer was given: `--spawn 1010,150 --script d1.0,w1.0` pays `the rybka hits the lion for 30 at (1040,165): energy 70` and swims on to the next animal 300 px west.

THE BLOCKS A LEVEL LANES ITS PASSAGES WITH WERE NAMED, AND THE NAME NO LONGER STANDS A BODY (**RETIRED 2026-12-13**, opened 2026-12-12 at the owner's window: "i got some bugs, first walls doesnt works" — then, asked directly about these walls, "Solid AND they hurt"). ENA.03 places 44 `RBLOK` in four diagonal chains across its corridor (x=1 600…1 980, 2 600…2 980, 3 600…3 980, 4 500…4 880), five steps and a foot stone each, and the record makes every one of them a swimmer: `[A_RUN] physics cap=(25,0) accel=(0,0)`, an `A_ATAK` state with `AC_ENEMY` lines, and NO `SOLID`-family word in any state — which the census above reads as a body that GIVES WAY. For one day the family was named at `creatures::is_a_standing_block`, cited as replaced and answered the hard half of `mechanics::body_push`, so a lion could not come to rest inside a wall the level placed. THAT IS TAKEN BACK: the family name stands no body — what it stands is the two laws below — and the block gives way like every other animal of this level whose record writes no word. WHAT THE MEASUREMENT SAID, KEPT NOT DROPPED — held east into the first chain's second step (`--spawn 1500,225 --script w8.0`) the body comes to rest at x=1 572.8, 4.7 px deeper into the step than the held body stopped (x=1 568), and stands there; the level's lane between two steps (`--spawn 1500,350 --script w12.0`) runs clean past the whole chain to the wall's own face at x=1 775 either way. The geometry is the level's own and is unchanged by this: its picture is 54×31 and its steps stand 100 px apart, a slot of 69 px against the 56 of body height `lion::BODY_TOP`. WHAT THE SECOND HALF OF HIS SENTENCE STILL OWNS: "and they hurt" was not withdrawn, and it is the family's price and the box its blow is asked in — the two laws below — not a face. The block goes on walking `A_RUN`, turning on `AC_ENEMY` into its own `A_ATAK`, and going down to his bolts (the accepted anchors read that five times).

"HURT" IS THE HALF THE RECORDS DO NOT WRITE — and the number is the owner's, named the day it was asked. What a blow costs the lion is the placement's `damage=` at the level's price scale (`Creature::attack_damage`), and ENA.03 authors one for every hazard it put in the water — `KOLC` 30, `REKIN` 30, `RYBKA` 30, `KRAB` 30, `RPILA` 30, `PIRANIA` 30, `RMLOT` 30, `ROZGW` 30 — and none for any of its 44 blocks (measured over the bundle 2026-12-12 and re-read the day this law landed, 44 placements and 0 prices; the same read shows ZARIA.01 authoring 10 and RAN.01 323). Asked, the answer was **"Price them at 30"** (2026-12-13): that is `creatures::LANE_BLOCK_PRICE`, cited as replaced, paid only where the placement writes no `damage=`, because the authored number wins wherever a level states one — and this same level puts its zigzag step at (2 980,540) in the `DANGER` list at `damage=10`, which `ena-03-wall` measures unchanged at 10. The number lives in the code and is registered in `tunables::EXCEPTIONS`, not in `config/levels.ron`: it belongs to a family this repository named, and no level authors it. It is paid where the family's blow is asked, which is the paragraph below. The same ask priced the anchors the owner named unpriced ("should hurt but not block"), and the same 30 is what their metal costs now — the paragraph TWO PICTURES HANG ON A CHAIN, AND ONLY THE METAL COSTS below. The constant that day was `LANE_BLOCK_PRICE`; it is `creatures::UNPRICED_HAZARD_PRICE` since the second family arrived, because the number belongs to the shape "the records wrote no price", not to the first family that asked for it.

THE BLOW IS ASKED IN THE PICTURE THE BODY STANDS IN (**ENGINE LAW**, 2026-12-13, asked at one window twice over: "lion is hurt to much, its one hit and im not even touch it", then, with the boxes measured out of the shipped bundle and read to him, "Exactly the picture it draws… Every animal's blow"). The meet asked its blow in the animal's ATTACK box — the body reached out by `ATTACK_BOX`, 40 px of side and 10 px of line (`Creature::attack_box`) — a box whose whole point is that a striking animal REACHES past itself. And the body that box is built on is not the picture either: `from_placed` sizes it from the art's ink cell LESS 16 px of side and 4 px of line (`half_width`, `top_off`), so the red puffer of ENA.03 was asked in a 38×27 box over a 54×31 fish, the urchin field 38×26 over 54×30, the crab 30×50 over a 46×54 picture. A fringe of art that answered nothing, and 40 px of air outside the art that answered everything: that one measurement is his whole report — "I am touching it and nothing happened" and "nothing touched me and I paid" are both true of that box. So the ask is `Creature::blow_box` = `Creature::picture_box`: the ink cell stood on the body point, the same rectangle `present::actor_sprite` paints (the pin reads its size off the baked frame rather than typing it), for EVERY body — fauna, the level's puffers, the armor touch of `combat::answer_the_volcanoes`' neighbour in the same pass alike. THE REACH IS KEPT WHERE IT IS USED: `attack_box` stays what WAKES and AIMS (`reach_covers`, `notice_range_covers`) — `[A_ATAK]` inflates the puffer to 76×76 out of the 54×31 it rests in, a bird sees him with its wings out, and a gesture is a question about attention, not about who pays. WHAT THE CLASS BOX DID TO THIS LEVEL, MEASURED THE SAME DAY AND KEPT: with the price in place and that box, the accepted threading route paid seven 30s at the first chain and never reached its mark — the box prices the 4 px the swimming lion's own picture keeps clear of the crown blocks (`present::lion_body` reaches him to y=77 at the water's line; the crown at (1 600,80) draws its art from y=81) with its 10 px of line. Asked at the picture, that lane is a lane and the route pays nothing at those chains; one puffer of the corridor, at (4 820,370), does price the route, and the route finishes the level having paid it — which is the level the owner asked for. Pinned by `combat::tests::every_blow_is_asked_in_the_picture_it_stands_in`: for three families of this level the ask equals the baked frame's cell, the physics body sits 8 px inside each side and 4 px under the art's top, the class reach still extends past the picture, and a body 20 px past the art — in the gap the level drew — is met by nobody. CITED, NOT DROPPED: the class box is the reference recompile's own answer (0x61b6e) and the physics inset is what keeps a picture's fringe from stopping a body or spending a push; both stay where they do their work, and only the asking moves.

A PUMPED LANE BLOCK PRICES THE PLACE BETWEEN IT AND ITS NEIGHBOUR (**ENGINE LAW**, 2026-12-16, at ENA.03's second chain: "two red fugu fish 'pumped' between them should have no space without demage between in context of size of hitboxes (one fugu fish pumped, half of place between in hitbox)"). The paragraph above is right and stands — the ask is the picture the body stands in — and it left a hole this level measures exactly: `RBLOK` chains step Δ(20,100) (measured over the 44 placements 2026-12-16), the resting art is 54×31, so between two pumped puffers 69 px of their lane answered nothing while the `A_ATAK` art — a 76×76 spiked ball — was drawn across most of it. His word is about the boxes, not the art: no gap without a price, one block's share being half the place between. So `Creature::blow_box` asks a lane block's `A_ATAK` state in `Creature::pumped_lane_ask`: the picture's SIDE faces unchanged, its top and bottom reached out from the picture's own middle to ±`LANE_BLOCK_PUMPED_HALF_PX` — 50 px, half of the level's own 100 px step, the number named as a property (tunables, lane_block_pumped_half_px) because it is the kind of measure the owner moves by ear. Two pumped blocks then price the whole of the place between them, and a body anywhere in it pays. WHAT THE ASK IS NOT, CITED AND KEPT: it is not a square around the art — this sitting's own first reading reached the box out on all four sides by the same 50 px and was replaced before it landed, because that price fell twice over (the stair's own faces as much as the lane), it doubled what the accepted threading route pays, and it stopped that route at the wall it opens; the lane, the direction the level chains these blocks along, is the only thing his word reached. And nothing at rest moves: a block not in `A_ATAK` asks exactly its picture, the 2026-12-13 pin that a body 20 px past that art is met by nobody stands unchanged, and `attack_box` is still what WAKES and AIMS and never what hurts. Pinned by
`creatures::tests::water_fauna::the_pumped_puffer_prices_the_lane_to_its_-neighbour` — at rest the ask equals the picture, pumped its side faces still equal the picture's, its top and bottom stand at exactly the picture's middle ± the half-step, and the mid-point of the lane before the neighbour the level drew there falls inside the ask and outside the resting art. What the lane now costs at the level's own routes is re-recorded in the accepted anchors, honestly: `ena-03-boxes` pays one more 30 at (3 680,510), and `ena-03-toll` pays its corridor through to an empty belt — which is what "no space without demage" is worth, and the school's own law says so at `headless::tests::ena_headless_corridor_sawfish_crosses_the_middle_one_at_a_time`, where the lane's price is stood aside on purpose and pinned where it belongs instead.

TWO PICTURES HANG ON A CHAIN, AND ONLY THE METAL COSTS A BLOW (**ENGINE LAW**, 2026-12-13, the same window and the same list: "the chain and anchor are moving and he takes dmg for hit but only for the hit in the anchor part… they moving and hurt but only by touch anchor part not chain"). ENA.03 hangs two `KOTWICA` — Polish for the anchor — at (1 580,50) and (1 400,50), over the high lane of its opening, and their records answer nothing he asked: one `A_RUN` state each (`kotwica_0001`: frames 0..15 and back, 31 rows of 260…410 ms, one swing 10.31 s; `kotwica_1001`: 0..19 and back, 39 rows, 13.75 s), NO `physics=`, NO `SOLID` word, no ATC window, no `damage=`, no hand-off. They are the level's own moving: their frames run the anchor from lying out along its chain to hanging under it — row 0 of the first is a 254×111 cell with the chain stretched along its width, row 5 a 128×247 cell with the same chain hung straight down — and both placements ride `plan1a`, whose authored scroll is (130,130), so the plan's drift against the view carries them across the level. So (1) THE FAMILY IS NAMED BY ITS KIND WORD (`level_build::is_a_chain_hung_anchor`), as every element here is, and measured over the bundles this cook carries ENA.03 is the only level that hangs any, twice; (2) THE SWING RUNS ON THE PHYSICS CLOCK, exactly as the volcano cycle and the lightning do — one clock has to answer for a picture and for the box that picture's price is asked in (`combat::answer_the_chain_hung_anchors` in `step_fight`, `present::anchor_sprite` in the plane pass, and the load takes away the generic placed-object animator's slots for these two so nothing else drives them); their own `sound=19,[0,15]`/`[0,19]` — `kotwica.wav` — is asked at the rows it names, gated to the picture like every other row word (`combat::ask_the_rows_word`); and (3) THE PRICE IS ASKED AT THE ANCHOR PART AND NOWHERE ELSE, so the chain a body swims through costs nothing. THE ANCHOR PART IS READ OFF THE FRAMES, not invented: the chain leaves the cell through the edge its ring stands on, and the ring IS the point the picture is drawn by — `frame.source_anchor`, which `placed_picture_box` stands at the placement's own point — so the metal is stood at the edge away from the ring and its box is the metal's OWN SIZE: `level_build::ANCHOR_METAL_SIDE_PX` = 60 px, read off these frames (2026-12-16) — over the 36 rows of both swings, the part of the picture a 9×9 block of its ink fits inside, the anchor's body against the 4…8 px line of its chain, never spans more than 61 px on a side — so the ask is 60×60 at (1 327,97)-(1 387,157) for `kotwica_0001`'s first frame (a 254×111 cell, ring (253,4), its metal 58×52 at that row) and 57×57 at (1 222,26)-(1 279,83) for `kotwica_1001`'s (a 180×57 cell, ring (178,24)), whose picture is no taller than its metal and keeps the box it had. THE CELL'S CANVAS IS NOT THE METAL'S SIZE (**CORRECTED 2026-12-16**; the box was opened 2026-12-13): what stood here was the square of the cell's narrow side — 111×111 at that first row, over a 58×52 piece of metal, its price asked in 9 300 px² of air the level never drew — and that canvas-wide box, not the anchor, is the reach reported on 2026-12-16 (these two reach too far, their boxes are too big). Playability and consistency outrank a literal reading of the canvas (AGENTS.md §Invariants); the 2026-12-13 reading is named here, not dropped, and its other half stands unchanged: the box belongs to the row the chain has reached, because a box that stood still through the swing would price air where the metal is not. The number is the paragraph above's: `creatures::UNPRICED_HAZARD_PRICE` at the level's own price scale, ONE price per touch, re-armed when the touch ends exactly as a touch-biting animal is (`Anchor::met`, `Creature::open_touch_window`), the lion's own grace window the only other gap. WHAT THE OWNER DID NOT ASK stays unwritten and his own list keeps it: the anchor is not solid — §Nothing stands a face but what the owner names refuses it by name — it holds nothing, and no blow ends it, because the records write no life in it; and this engine adds no motion of its own to a swing or a drift. MEASURED, AND KEPT: the plane pass draws the anchor bit for bit as the generic animator did — `ena-03-rest`'s picture is `cdc03301…` unchanged — and the high lane of `ena-03-wall` is where these two hang, so that route now pays ONCE — `the chain-hung anchor at (1580,50) hits the lion for 30 at (1 424,219)` — and the body the canvas-wide box met three times on that lane rides on to the balloon at (1 150,70) and ends its 3 000-step window at 100; no other route of the level pays anything at them, and no other level can. CITED, NOT DROPPED, that lane's older recording under the 111×111 box: three 30s, at (1 320,232), (1 362,135) and (1 323,154), the window ending at 10 energy and the upper balloon string never reached. CITED, NOT DROPPED: `combat::the_state_loops_its_own_rows` was widened to loop the rows of a state that names no way out at all — the anchors' `A_RUN` writes no edge, which is what a forever-swing means — and the volcano clock shares that helper; measured the same day over every bundle this repository carries, no state of the volcano class that clock runs writes no edge (RAN.01's nine machines and five lava channels every name one), pinned by `combat::tests::no_state_of_the_class_this_clock_runs_names_no_way_out_at_all`, so no volcano moves by one frame. Pinned by `level_build::tests::the_anchors_part_of_the_picture_is_the_metal_at_the_end_away_from_its_chain` — both placements, every row of both swings, the box inside its own row's picture, the ring never inside it, no row asking a body in a box wider than the metal, and the opening rows' numbers read off the shipped frames — by `combat::tests::the_chain_hung_anchor_prices_its_metal_and_never_its_chain`: the gait this level states pays 30 in the metal and nothing in the chain of the same picture, one touch pays once, the plan's drift moves the metal and the pay with it, and one second of this clock moves the picture along its rows and the box with it — and by `combat::tests::the_anchor_asks_at_the_metal_and_never_at_the_cells_canvas`: at the (1 580,50) anchor's opening row one body at the top of that row's canvas, inside the picture and nowhere in its metal, pays nothing, and one body at that same column's metal pays.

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

## The reins are the belt slot this level's own art paints

ENA.03's one `GRABOBJ` — `grabobj_lejce` at (330,500), placed as one group with its
GWIAZDKI sparkles and asking sample 18, `przedm.wav`, at the placement itself — IS the
reins (the owner, 2026-12-12: "use the reins on the seahorse"), and `ItemKind::Reins` is
what names it: the load's one census warn (`unknown GRABOBJ art grabobj_lejce — not
pickable`) ends by being KNOWN, not silenced, and every pickup law the ZARIA tools
already run does the rest — the one-ask meeting, the authored group taken whole, the
placement's own sound played at the meeting (v0.4 order C3, 2026-12-12). WHAT SLOT IT
TAKES IS THE LEVEL'S ART, NOT A TABLE: this level's cooked `hud/tools.png` is two
28×31 frames — a red-tipped shaft at frame 0, the harpoon its lion's poses are drawn
with, and a LOOPED STRAP at frame 1 — where ZARIA.01's sheet is four frames and its
second is the fly-swatter, and its `litm` is the digit strip in both (the v0.4 plan
expected an icon of its own; cited and corrected — the engine adds none). So frame 1 is
the reins here and the kind whose icon this level does not paint has no place in this
level's cycle: with the reins carried the packa steps out of the cycle while the kit
still holds it (`Inventory::in_the_cycle`, and the earlier reading of those two frames
as EMPTY — which made the reins "carried as a count, never in the cycle, never the
slot" — is cited and corrected at `ItemKind::tools_frame`; the measurement re-taken
against ZARIA.01's second frame says they are not empty).
Pinned by `the_reins_ena_places_are_a_pickable_kept_and_held_at_the_levels_own_frame`
and
`the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing`.
What spends it is the tool key asked at the mount's meet with that slot in his hand —
and that half belongs to the ride law, the v0.4 order's C4, which cites this kind.

WHAT THE FRAME SHOWS UNTIL THEY ARE CARRIED IS THE OWNER'S ANSWER (2026-12-14, at his
picture of this belt at the level's first moment: *"reins shouldnt be in equip on start,
should be collectible"*; asked which the empty frame should hold — the swatter's real icon
borrowed from the reference belt, `ll_cook::pipeline::CANONICAL_BELT_FONT`, or nothing at
all — he answered NOTHING, 2026-12-15). The collect half of that word was already true: the
kind enters only through `WorldItem::collect` at the authored placement, and the mount asks
nothing of a body that never carried them (§THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS).
What was not true is the drawing. The starting swatter borrows the strap's index, so a lion
holding a swatter was shown a pair of reins. **A frame a level places a thing at is that
thing's picture and nothing else's**: the framed corner paints nothing while the thing this
level placed there is not in his hand (`ItemKind::belt_slot_frame`). It asks the level's own
`GRABOBJ` placements exactly as `items::authored_pickups` reads them and keeps no table of
frames, because one frame answers two kinds — the stick's and the watering can's are both
frame 2, since where a level gives the can it wears the stick's slot. The cycle law above
stands untouched, and it is what makes the second half of the word follow: after the pickup
this level's kit is the machete and the reins, so the empty frame fills with the strap exactly
when they are carried and with nothing before. THE BOUNDARY, MEASURED 2026-12-15, IS ONE
LEVEL and says nothing about which level: of the bundles this repository accepts, only ENA.03
places, at a frame another kind would paint, a thing the run does not start holding. ZARIA.01
places its pickaxe and stick at frames 3 and 2 and nothing at the machete's or the swatter's,
so each of that level's pictures is asked only for the thing it is; ZARIA.02 places only its
watering can, at the frame the can owns; RAN.01's belt names no framed slot at all, and its
corner has drawn nothing since its own records were read. The whole table — including the two
answers that can never be reached, the stick at ZARIA.02 and the can at ZARIA.01 — is pinned
at `items::tests::the_belt_slot_pictures_only_the_thing_a_levels_records_place_at_that_frame`,
and the drawing at
`present::tests::the_belt_slot_paints_nothing_before_the_thing_it_places_is_carried`, which
asks the source rectangles this level's own frame table carries rather than counting sprites.
AT THE PICTURE (`ena-03-belt-wait`, the level's first moment with `--script e1.0`): the two
builds' pictures of that route differ at exactly 840 px — the whole of that frame's ink, in the
box 605,325…632,354, which lies inside the 28×31 cell the authored (285,165) stands at in the
640×360 window — before, that cell
held this level's own `hud/tools.png` frame 1 at 840 of 840 ink px byte for byte; now it
holds 0 of 840 and its own pixels are the water. Walking the level's own reins route, taking
the pickup and pressing the same key leaves a picture byte-identical on both builds with that
same frame at 840/840 in the cell. No accepted anchor of this level moved, measured rather
than assumed: no accepted route presses the equipment key before the pickup, and the two that
press `e` (`ena-03-ride`, `ena-03-corridor`) press it after the reins are carried.

## The mount carries him through the wall — the ride the reins were for

The same level that made him pick up the reins built the wall he cannot pass without
them: ENA.03's `blokady=` at x=5 170 stands the world's whole height, and its only
mount — the `KONIK` the owner names the seahorse — waits on the near side of it with
the level's own arrival mark, a 12 px band of `ZONE`, 31 px past the animal's box
(v0.4 order C4, 2026-12-12). Swim into that mark with the reins IN HIS HAND and press
the tool key there and the ride opens — the slot and its key are the player's half of
the ask, the mark is the level's (2026-12-14, the owner asked what the belt's second
slot is for: *"if is selected reins x on seahorse should start animation"*, and arriving
with them was ruled not the ask; the carry-alone reading that shipped before that date is
cited there, not dropped): the animal runs its own `A_RUN` rows for the whole length of it (it paced for
a rider before that, and answers nothing else — neither a brush nor a harpoon), and
what carries him is the level's own swim gait under a constant east drive — the
mount's record writes no speed, so the drive is the code's named number,
`mount_ride_speed`; its pace is the owner's, chosen when he asked that the swim be
slow: 120 px/s (2026-12-13), its absence from the record stated the way the plan
asked. How long a ride is at that pace is what the level's own mark decides, and
that mark moved on 2026-12-16, below. Up and down stay HIS keys; the way he is going
is the ride's. The drive passes through the wall the level built (it is the only way
through the level wrote), the seabed never sets him down, and no hit pose brakes it —
the blow still costs, combat answering as everywhere. Death drops the ride like every
ride; the mark stays, and a new life that reaches it with the reins rides again. The
law, with every record it leans on and the ones it overrides, is
[engine conventions](engine-conventions.md) §THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS.

THE MEET SEATS HIM (the owner, 2026-12-13: "after use reins lion should sit on
seahorse … and slowly swim to the edge of map and should start ending movie, short
sequence"). On a level that states its own end, the meet starts his finish walk at the
mark, and the picture for the whole corridor is `A_FINISH_LEVEL`'s own cells: they
draw lion and seahorse as ONE seated figure (ENA.03's sheet `0021`, read at the baked
frames — 21 rows at a 200 ms pace, and that slow cycling IS the swimming), so no bare
mount sprite stands at his feet under a picture that already carries the animal. A
fire cycle running at the meet ends AT the meet — the seated pair raises no pose and
asks no bolt along the ride (cited: the same day measured that cycle alive before the
law, the rider posing and throwing from (5 172,548) through (6 162,568)). The vertical
keys keep steering the pair through the water: `ena-03-corridor`'s `u3.5` climb is
what lifts the pair off the meet's line while the drive runs, and the mark is met a
foot line higher for it. `lion::tests::the_meet_seats_the_pair_and_no_pose_outlives_it`.

THE RIDE ENDS AT THE MARK THE LEVEL STANDS AT ITS OWN CORRIDOR MOUTH, AND
THAT IS THE END HIS ROWS STATE
(v0.4 order C6, 2026-12-12; the meet-start restated by the owner's words of
2026-12-13, and the ride's far mark restated by his words of 2026-12-16,
just above). His stated rows run from the meet — the getting-on frames once,
with the mount standing its ground at the meet through them (`LevelFinish::
ride_cycle_start`, `Lion::still_boarding_the_mount`, `Lion::boarded_at`, the
owner's word that
the sit and the move be separate) — and HOLD their last frame, the walk's
own clock never allowed to ask its exit mid-corridor, while the drive runs
east, the map scrolling under it, to the east face of the region the level
places at its corridor mouth: `MountRide::corridor_face`, from the `ZONE`
regions east of the meet and beyond its reach — for ENA.03 the clamp at
x=5 268, a body half short of the 5 300 that band writes. THE PAIR IS TURNED
to face the level's right
edge (`Lion::running_his_levels_end_on`): its `0021`/`0022` cells are
authored LEFT-facing and are drawn turned by his facing, not sliding
backwards. AND THE SHEET IS ONE PICTURE AT ONE PLACE: every row of it is drawn at
the horizontal registration of the row the ride runs (`LevelFinish::
pair_registration`, asked by `Lion::his_levels_end_registration`), because those
cells recorded origins run from +48 px to −11 and back to +50 — placed for a
screen sequence, not a body — and row by row the animal stood up to 50 px off
the body the physics drives and jumped sideways between rows, the lion apart
from the seahorse; the vertical stays each rows own, since each origin already
stands at its own inks bottom (the owner at the window, 2026-12-16). At that mark the rows' ONE exit walks — `[A_CHANGE_LEVEL]`, its
short 36 ms sequence, the ending movie of the picture — and their ending
raises the same ending door the departure and the death-word raise, film and
chain included. CITED AS REPLACED, the readings this retires, in order, all
of 2026-12-16: the level's own edge — the far face at x=7 500, the width the
level's own `world_size` states, the only ground line that far, some twenty
seconds of riding; and before it, for 2026-12-13
to that word, the nearer thing the level
placed east of its mount — its chain-hung question box at (6 515,160),
`ride::MountRide::arrival` cited as replaced, read from the placement — a
reading of the owner's earlier word and the recording he named
(`OvbbJTmp79I`, 26:02–26:21); that field is gone. A level whose lion
writes no such pair just keeps riding — to its own mark if it places one, to
the clamp its `world_size` states if it does not: the mark ends the ride
only for the level whose own rows say so. Whether the pair sitting once,
holding, then crossing a screen of water reads as the level
letting go is the acceptance window's.

## The ceiling drips at seven points, and every drop falls on its own record's numbers (2026-12-15, the order of 2026-12-12)

THE ORDER THAT OPENED IT, CARRIED NOW AND NOT BEFORE (*"should be implemented droped drops — dripping at designated points, dealing damage on contact"*, 2026-12-12, quoted at docs/JOURNAL.md and docs/gameplay-mechanics.md §Who raises a condition). WHAT THE RECORD ALREADY CARRIES IS A WHOLE MACHINE, NOT A PICTURE: ENA.03 places seven `KROPLA` at plane 2 — (1 655,30), (1 734,38), (1 882,45), (2 037,45), (2 112,40), (2 137,40), (2 202,42) — and seven `KROPLAS` right after them. The generator's chain is a loop with a beat of nothing in it: `[A_IDLE]` is twenty-six rows of 500 ms — a 13.0 s swell whose frames walk its own sheet — and hands to `[A_GEN]` by `AC_TIME`; `[A_GEN]` is ONE blank row of 100 ms carrying the level-list word `sample=17`, and hands back to `[A_IDLE]` by `AC_BREAK_NEXT`. The member carries the falling and the end: `physics=(0,100)` gravity under a `cap=(0,20)` — 20 px/s is its terminal speed — a single 100 ms row at frame 5 as its fall picture, and `[A_DEAD]` one blank row of 1 000 ms. WHAT THE RECORD DOES NOT WRITE IS THE PAIRING: every `attached_to=` of this bundle is `None` (measured at the shipped manifest, 2026-12-15), and every `KROPLAS` stands at (0,0) — a corner, not a place; this engine drew them there and that corner draw was this engine's bug, not the record's, and it is gone (no member is drawn at its post; only what a generator releases is drawn). SO THE PAIRING IS THE RECORD'S OWN ORDER: each generator owns the `KROPLAS` placed next after it (`level_build::the_dripping_ceilings`) — the same reading of authored order the placement chains already use. CITED, NOT DROPPED, because it is the one inference in this machine.

THE MACHINE RUNS ON THE PLACEMENT'S OWN ROWS CLOCK, LIKE THE CHAIN-HUNG ANCHORS AND THE PLUMES (`combat::advance_the_placements_chain`, the one chain clock docs/engine-conventions.md §THE LEVEL'S VOLCANOES RUN THE STATE CHAINS THEIR OWN RECORDS WRITE lays out): `combat::answer_the_dripping_ceiling` advances each generator's chain on the physics pass, and at the row that chain leaves the ceiling empty — the `A_GEN` row, the same row its `sample=` asks its word at (`combat::hazards::ask_the_rows_word`, picture-gated like every row-word) — it releases ONE copy of its member at the place the level's drifting plan stands that generator for this camera: the same `plane_shift` answer the anchors ask, asked once for the whole column. A drop drips from where its point IS on the screen, not from where its record wrote it — which is the level's own word, since the points live on a plan that drifts. The copy falls on the member's own `physics=` numbers (100 of gravity, held to the record's 20 by `CeilingDrip::fall_numbers`), and the ground it lands on is the level's swept landing answer, `Terrain::surface_below` — the same query an animal's body gives the terrain. Where it stands, the box sits on that surface and the record's blank `[A_DEAD]` runs its second of nothing (`the_end_rows_length`), and the drop is gone; the generator's chain goes on and drips again next cycle. THE DROP IS DRAWN IN THE PLANES PASS, with the plan it was released from (`present.rs`, the same branch that draws the chain-hung anchors): the falling picture belongs to a drifting plan, so the pass that knows the drift draws it, and the generator's own swell draws at the row its chain reached — a blank row draws nothing, the lightning's reading of an empty frame (`draws_any_ink`). WHICH PASS DRAWS IT IS A PICTURE QUESTION ONLY: the price is asked in the physics, at the same row the draw shows, so no paint order — this level's, or the front plane item 11 will add — changes what a drop costs. THE PRICE IS ASKED AT THE DROP, NEVER AT THE SWELL: a drop is not an animal — it never joins `world.creatures`, and `creatures::is_actor` reads the family out of the animal loop — and its record writes no `damage=`, so a touch costs what an unpriced hazard costs at this class's scale (`creatures::UNPRICED_HAZARD_PRICE` through `Tunables::price_of`: 30 here) — THE SAME CONSTANT the `RBLOK` lanes and the chain-hung anchors pay, not a new number (§"HURT" IS THE HALF THE RECORDS DO NOT WRITE) — ONCE per touch, re-armed off-contact — SINCE 2026-12-16 NOT THROUGH `hit_from` ANY MORE: at foot the drop asks
`Lion::price_without_throw`, the touch form of the one throw rule §Animals carries (the owner's same-sitting word that a drop
must not invoke the push effect — a falling drop is a touch like the ceiling it swells from), while a ride pays it in the air
exactly as before. CITED, NOT DROPPED: until that word the drop paid the throw like the chain-hung anchors, and the paragraph's
earlier "the body pushed not one pixel" described the hold, not the impulse — the test of that name now pins the no-throw form
too. THE BOX IS THE PICTURE (`CeilingDrip::the_drops_box` asks `placed_picture_box` of the member's own state and frame), and the box floors of `creatures::the_boxes_the_art_sizes` are asked of this family's 6×3 raindrop like every other placement's — that helper cites this picture as one of the bodies the floors exist for; cited, not "fixed". It holds nobody — a falling picture is the unworded kind §the body law of 2026-12-14 leaves alone, and that paragraph's sentence about this family still stands — and the swell itself never meets anyone anywhere.

MEASURED AT THE SHIPPED BUNDLE, 2026-12-15: every point drips on one 13.1 s loop — the first release at 13.0 s, the swell's own face value — and a drop takes ~26 s at the 20 px/s cap from ceiling to floor, so from t≈39 on the seven columns are never empty; and the columns ride their plan, so at the camera that crosses them (x≈1 400…1 700) they stand at x≈1 340…1 790, exactly on the sand lane the accepted routes used to dip onto. Run against the untouched scripts, all three crossing routes — `ena-03-gaps`, `ena-03-ride`, `ena-03-corridor` — met the FIRST drop at (1 783,468) for 30 at 20 energy and died there, and nothing east of it played. THE RE-AUTHORING IS ONE SEGMENT IN ALL THREE, NOT A NEW ROUTE: the dip to the sand moved two legs east — `d2.0,W2.0,W2.0,W2.0` became `W2.0,W2.0,d2.0,W2.0` — so the body crosses the curtain at its shot line (y≈344, above every drop that has reached a floor) and takes the sand east of the last dripping point at x=2 202, where the plan has already carried the columns behind it. Everything downstream is unchanged, anchor for anchor: the `skala` still stands its faces across its column (x=1 815…2 012 as the art alone read it that
day — since the same day's blocking scenarios the column is the corridor, x=1 563…1 945, §THE WALL STANDS THE FACES
ITS STATES WRITE) and falls, the crown at (1 500,350) still turns, the bolts still take the rblok at (1 920,370) and (2 660,410) at the same y, the mount still answers at (5 057,447), and the rides still reach their marks at (6 516,447) and (6 516,162). The `ena-03-wall` route pays one drop — the (1 734,38) point meets it at (1 430,52) for 30 inside the anchor field — and its anchor still ends at `energy 0`, four lives left, the shape it has always recorded. (SUPERSEDED AT THAT ROUTE ON 2026-12-16, cited and not dropped: the anchor's ask now stops at the metal’s own size — §TWO PICTURES HANG ON A CHAIN — that lane meets the anchor once and rides on to its balloon, and no route of `scripts/recipes/ena-03.sh` meets a falling drop any more. The drop law, its numbers and its pins stand untouched.) The four routes that never cross the curtain (`open`, `reins`, `boxes`, `animals-off`, `rest`) changed by the load line and nothing else: `the level drips from 7 ceiling points at …, each swell and release runs on its own rows clock, its drop falls on its own physics= numbers to the levels ground, and the price is asked at the drop, never the swell`. PINNED by `combat::tests::the_ceiling_releases_on_its_rows_clock_and_the_drop_falls_on_its_own_numbers` (the chain, the release exactly at the `A_GEN` row, the fall capped at the record's 20, the landing on the terrain's own surface, and the blank end row ending the drop) and `combat::tests::a_drip_prices_his_touch_at_its_picture_and_holds_him_not_one_pixel` (30 at the drop's picture box, one price per touch re-armed off-contact, the body pushed not one pixel, and the generator's picture unmoved by any of it). The reach audit carries the machines: `CEILING_DRIP` and `RELEASED_DROP` stand in the table of §Who raises a condition, and the census moved from "95 reached, 22 registered" to "97 reached, 20 registered" — what is left unasked of this family is only the generator's own `A_DEAD`, which nothing ends. WHAT STAYS THE WINDOW'S: whether a ceiling that drips on a 13.1 s loop at 20 px/s reads as weather a player times a swim around — the lanes that thread it were found at the scripts, and whether it reads as authored weather or as a wall of bad luck is the owner's at the controls.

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

THE BOLT LEAVES THE PICTURE'S OWN HARPOON (the owner, 2026-12-13, asked what law the
harpoon follows: "Leave the picture, not the body"; and at the pictures again on
2026-12-14: *"The harpoon projectile appears too high, it should shoot out of the
harpoon tip"*). The weapon ENA's lion states is a picture over the gait, and its throw has no record — the flight is this engine's
numbers, and where the bolt appears was standing at his body's midline, so a bolt came
out of his belly rather than out of the harpoon his pose holds. It now appears at the
point that picture's tool reaches, measured at the load out of the ink of the frame the
ask row paints: 41 px ahead of him and 10.5 px above his foot line for the forward pose,
43 and 42 px ahead at that same line for `[A_FIRE_UP]`/`[A_FIRE_DN]` — the row those
records ask the throw at draws the same levelled harpoon in all three water poses, which
is why the aimed poses start at their tool as well: his hands throw it, not the middle of
his body — and 22 px ahead at 37.5 up for the walked and stood pair. The point is the
outermost inked column of that frame, on the middle line of the ink in its last three
columns (`lion::fire::the_tools_point`), at the ink cutoff `wall_art`, `plant_art`,
`rope_art` and `layer_art` read their art at: the edge that stops a body and the point a
bolt leaves from come out of one picture, by one rule. CITED, NOT DROPPED: the law this
refines read the frame's BOX instead — 46.5 px ahead (half the 93-px ink box that row
paints) on the line its `source_anchor` stands its body at, 18 px up — which stood the
bolt 5.5 px past the tool's end and 7.5 px above its line, and that 18 px is what his
next word named. The box-and-anchor reading is still what a pose gets where no ink can
be read — a fixture's sheet, a frame that draws no ink — and the load says which of the
two it was. The shot
still travels the way the pose's name says, because the kit's art is a horizontal bar
and a vertical bar and this renderer turns no sprite; asked with that said, he chose the
edge of the picture over an angle invented from it.

THE FIRST VERSION OF THAT LINE STOOD AT THE PICTURE'S BODY (asked at the same window, a
few
minutes after the paragraph above, at the picture itself: "harpoon bolts looks like they going from the
eyes"). The forward edge was right and the HEIGHT was not: a horizontal bolt left at
`BODY_TOP / 2` — 28 px above the foot line, a fifth of the lion's drawn height above the
line his art holds the harpoon at — which is what put the bolt at his eyes. Baked frames
carry two anchors: `anchor`, which the cook normalizes to the art's foot line, and
`source_anchor`, "the source anchor verbatim… the point the level's object placements were
authored against" (`ll_cook::manifest::SpriteFrame`) — the point the original stood THIS
body at while it held the thing. The distance between them was the line that picture holds
its tool at: `line = anchor.top − source_anchor.top`, **18 px** for the 38 px-tight frame
`[A_FIRE_FWD]`'s row 0 paints, against the 28 the body's own middle asked for. A frame
whose source names no anchor — the bake writes `source_anchor.top` 0 for that — asks
nothing of this and the launch keeps the body's middle, exactly as it did before; that
fallback is where a body number still starts a bolt, and no level of this
repository reaches it (the load says so at `debug` if one ever does). The forward reach
was left at the box's edge that day — it is the same measurement today, kept as the tier
that answers when the ink cannot be read — and `[A_FIRE_UP]`/`[A_FIRE_DN]` needed no line at
all, since their shots travel along it. The day's next word moved the line off the body
and onto the tool. The load names what it measured and which reading gave
it — `the muzzle is the tool's own point in the frame its ask row draws: forward 41 px
along the facing, 10.5 px up, …` — and the
level reads the same numbers back: ENA.03's walk's first lane holds the body at foot line ≈325 and
every bolt that lane sends now flies at y=314, and its sand line under the first chain
reads ≈540 and y=530 (`scripts/golden/ena-03-gaps.log`). CITED:
at the line this level's plant
stood its BOX faces on, that same lane read ≈334 and y=316; the muzzle of 2026-12-13
put those bolts at y=344 and that day's face law at y=351 — the lane has moved again
since the animals began to hold, and the muzzle with it
(2026-12-14, §the faces a word stands are the edges its own picture draws). Pinned by
`lion::tests::the_bolt_leaves_the_picture_the_pose_draws` — which scans the point out of
the shipped PNG, and walks the box reading and the no-anchor fallback, built by taking the
anchors out of the sheets — and the
construction law at [engine conventions](engine-conventions.md) §THE BOLT HAS NO RECORD.

THE PICTURE STANDS ON THE LINE THE FLIGHT ALREADY ASKS (his word at the picture again,
2026-12-16: the bolt looked as though it flew out from ABOVE the harpoon rather than out
of the harpoon itself). Nothing about the muzzle moved — the launch measures the tool's
point and the flight line stands where the 2026-12-14 paragraph above put it. What stood
wrong was the DRAWING: every body in this engine hangs from the foot of its art
(`present::sprites::art_anchor`), which is the law for a body that stands on ground, and
the bolt has no foot — its `line` IS the middle of the box it meets things with
(`harpoon::Bolt::reach`, "the bolt meets what its picture touches"). Standing the 12×5 px
horizontal bar ON that line drew the whole bar above the line, so a shot left the harpoon
about 2–3 px higher than the line its own collision runs at, and read as leaving from
above the weapon. A bolt is now hung by its CENTRE — `present::sprites::bolt_sprite`,
which anchors the frame at its middle instead of its foot and takes the pair the caller
already holds — so picture and box are one shape again, the same reading as
[engine conventions](engine-conventions.md) §A body is its ink, not its canvas, applied to
a body whose ink has no foot line. Pinned by `present::tests::placements::the_bolts_picture_stands_on_the_line_it_flys`,
which asks the shipped `pocisk_harpun` kit what a forward shot draws and refuses any bar
that falls wholly above or wholly below the line its shot flies at.

THE STEERERS AIM THE WEAPON WHEN THE TOOL KEY IS DOWN (2026-12-14, the owner's second
ENA.03 list, item 3: *"When you press the up and down buttons, the lion should tilt… and
projectile should follow direction of tilt"*). In the water, with the tool key down, the
records' own cross-lines are asked: the key alone runs `[A_FIRE_FWD]` and its bolt
travels the way he faces; the key with Up runs `[A_FIRE_UP]` and asks a bolt UP; the key
with Down runs `[A_FIRE_DN]` and asks one DOWN — each at its own first row, with its own
`sample=3` sound and the muzzle measured off its own ask-row picture
(`lion::fire::water_pose`, `lion::fire::step_firing`, `lion::fire::ask_shot`). Both keys
held asks Up, the first of the two the pose list spells, stated because the records leave
that tie open. SINCE THE CONTROL ORDER OF 2026-12-16 (docs/JOURNAL.md) the swim key is
not one of the keys that ask — it is the drive, not an up-aim — so drive with the tool
runs `[A_FIRE_FWD]` and only the vertical keys tilt (`lion::fire::water_pose` reads
`input.up`/`input.down` alone; the pair-ask of 2026-12-13 that made the swim key ask Up
here stands cited at that day's entry). A held steerer also carries a running cycle into
the pose it names at its
loop boundary — that IS the records' self-line chain.

CITED, NOT DROPPED — THE LAW THIS REVERSES IS "THE STEERERS DO NOT AIM THE WEAPON" of
2026-12-13 (same correction list, his wording paraphrased there: he had asked that the
vertical keys move him). Its tension has not gone away: in this medium `K_UP`/`K_DOWN`
ARE the swim's steering (`A_UP`/`A_DOWN`), and that law's reason for retiring the cross-
lines — one key cannot mean two things at the player's hand — was a fair one. His own
later word decides which meaning wins WHEN THE TOOL KEY IS DOWN, because the tilt is what
the pose he is asking for looks like; and the other meaning stands in full when the tool
key is not held, which is what the nine ENA.03 anchors record and keep recording: their
routes hold no steerer and the tool key at once. The one part of the old retirement that
stays retired is WHERE the cross-line is asked: not at every tick of a running cycle (the
1996 build's live-key reading cut a pose short under a hand that was only steering), but
at the cycle's own boundary, where its record writes the chain.

WHAT THE BODY PAYS IS NOTHING, AND THAT IS WHAT LETS BOTH READINGS LIVE: a fire pose is a
picture over the gait, and its physics pair IS the gait's (`cap: (10,10)`, `G=0,0` on
every row of every water pose), so the steerer that aimed the weapon goes on steering the
body the whole time the pose runs — the standing rule that an animation must not block
movement, asked here by measurement and pinned by the same-name comparison in
`lion::tests::the_gait_pressed_on_the_tool_key_runs_its_pose_and_asks_its_shot`: forty
ticks of a held Up key walk the aimed lion and the bare gait to the same place.
`Action::FireUp`/`FireDn` draw their states' own art, which the bake carries — 12 rows
each of `0014`/`0015`, their tilt walking the tool from 10.5 px above the foot line to
51.5 and back — and the bolt they ask leaves at that tool's point and flies the axis the
pose's name says. On the ground nothing changes, and the reason is the same rule read off
the other medium's records: the walked and stood poses are raised by the tool key alone,
and `K_FIRE,K_DOWN,K_F1` on the ground is the machete family's authored `A_FIGHT_DOWN`,
not this weapon's — down is not how this lion walks.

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
still touches what it bit. **THE PICTURE ANSWERS TWO QUESTIONS AND THE EARLIER ANSWER WINS** (2026-12-05, at ZARIA.02's snake: "check that snake attack is synced with animation and demage is taken
when animation is extended as far as possible during the attack, same bahaviour like all mlee atackikng animals should have"). The field did not change and no number was added, so `FORMAT_VERSION`
stays 39 — what changed is the measurement, and every bundle's `contact:` was re-run (44 lines across nine bundles, all of them `contact:`, no sheet byte moved). Two measures of the same rows:

- **ITS REACH** — the ink a pose puts OUTSIDE the silhouette the animal stands in, measured sideways from where it stands. This is the strike itself: a snake's head, a bird's beak, a crocodile's jaw.
- **ITS CHANGE** — how far the pose has moved from the pose it stands in. This is the one the first reading asked, and it is right about a lunge and wrong about the moment a limb is out.

Each peaks somewhere inside the window; the EARLIER peak is the row the blow belongs on, because any later row is a pose already coming back. Asked by the change alone, ZARIA.02's snake answered row 6
of its ten 400 ms rows — and its head stands out at x=−92 px on row 5 and is already back at −72 on row 6, so the bite landed as the head came IN. Asked by the reach, it answers row 5. Measured on
ZARIA.02 with both signals, the level's seven attacks open on rows 5 (snake, bird, sep, louse), 6 (spider), 7 (crocodile) and 4 (rhino) — 0.50, 0.50, 0.50, 0.50, 0.60, 0.70 and 0.40 s into their
rows; three of the seven moved a row earlier with this reading. The rhino's horn comes DOWN through its rows, its tip at ground level in the lion's legs only at the row its art reaches furthest
(`ObjectAnim.contact: 4`, in the row numbers the game plays with): its blow is spent from 0.40 s of its nine 400 ms rows, not 0.30 s — where the picture actually arrives. Pinned by
`the_row_its_reach_is_out_wins_over_the_row_its_body_moves_most` and `a_blow_belongs_to_the_row_its_art_reaches_on` in the cooker, and on the level's own art by
`every_attack_of_the_census_level_names_the_row_its_art_reaches_on`; and the snake's bite is timed off its own bundle by `the_snake_of_zaria_02_bites_where_its_own_head_is_out`.

A BLOW HAS TO REACH HIM — WHERE A BODY ALREADY HOLDS HIM ITS ROWS PRICE NOTHING (2026-12-14, his second ENA.03 list: *“rest of enemies shouldn’t give damage on touch but by dedicated animation and
demage must be sync with giving damage (like in zaria level)”*). **FIRST THE HALF THAT WAS ALREADY TRUE, MEASURED AND NOT ASSUMED**, because that sentence has two halves and one of them is this
engine’s law already. *The damage must be sync with the giving of it* — it is, at this level, for every family of it, and a run now prints the proof: `combat`’s bite loop names at `debug` the moment a
blow lands against the window that armed it, and every ENA.03 price lands on the row its art reaches on — the `rblok` at 0.43 s of the 1.23 s its 22 attack rows run at this clock (its `atc=(3,18)`
would arm 0.27; its `contact: 6` holds the opening to 0.43; window 0.43…1.08), the `krab` at 0.31 of 1.00, the `rekin` at 1.01 of 1.25, the `rpila` at 1.06 of 1.33, the `rmlot` at 0.48 of 1.62. The
same-day read of the row lists of all four staged bundles, which is the comparison his “(like in zaria level)” invites: ZARIA.01, ZARIA.02 and RAN.01 arm windows of **5–6 rows**, 41–62% of their
attack states; ENA.03 arms **9–19 rows**, 18–78%. Nothing was narrowed and no number was authored here, because the measurement says the length of the window is not what prices him.

**WHAT IS NOT RIGHT IS THE REACH.** This level’s hazards are *stood in his lane* — 44 puffers in four chains, 4 urchins, a shark, a sawfish, a crab, two starfish, two piranhas — and the class reach
their own records write wakes them the moment he is near: measured opening `A_ATAK` at 90, 86, 75, 70, 59, 54, 44, 40, 37, 30, 20, 12, 7 and 0 px centre to centre. At 40 px, against a 54 px picture and
the lion’s own cell, his picture already stands inside the animal’s — so the window opens half a second later on a body he has been pressed against since he arrived, and what he sees is a price with no
blow in it. And since the sitting of 2026-12-14 that same meeting is *already answered*: every living animal of this level holds his body (§Walls and SOLID). The law, therefore: **the price of a
row-armed animal asks that its gesture had something to reach.** `Creature::picture_holds_him` is asked on the tick the gesture opens — no later tick can tell “he came at me” from “I was already standing
on him” — of the same two points `reach_covers` asks (his feet and the middle of his body), against `blow_box`, the picture its blow is asked in, so the question is exactly the price’s own question and no
wider; the split between an ask made of points and a hit measured between boxes is the engine’s existing one (§the parrot above the reach law, 2026-12-03). Where it answers *holding*, the animal is not
stopped and not muted: it turns to him, it plays the rows its record wrote, its `sample=` is asked at its own row — the `A_ATAK` stays the warning the owner asked to read — and it prices nothing. Where
it answers *reaching*, the price is asked exactly as before, in the same window and the same picture. **THE BOUNDARY IS THE HOLD, NOT THE LEVEL:** the question only exists where the body already answers
the meeting, which is the medium census — `Lion::in_his_water`, `lion::load_swim_medium`, measured over the staged bundles for ENA.03 alone. On the ground the word decides the body and the rows decide
the blow, and both are asked of one meeting: measured the same day at ZARIA.01’s vulture, which opens its `A_ATAK` with the lion 20 px away and puts its blow on him at 0.85 s of its 1.20 s state
(window 0.50…1.00) — that is the reading his “(like in zaria level)” keeps. THE ACCEPTED READINGS STAND UNCHANGED ON ALL FOUR BUNDLES, AND THAT WAS MEASURED, NOT ASSUMED: every ENA.03 lane was
run at `debug` with its own recipe arguments and its prices counted — `open` 0, `rest` 0, `animals-off` 0, `reins` 4, `boxes` 1, `wall` 4, `gaps` 6, `ride` 6, `corridor` 6 — and `./scripts/accept.sh
record ena-03` moved **not one line** of the nine anchors, which is the same statement made byte for byte; `opening-cat`, the `zaria-02-*` and the `ran-01-*` anchors are unchanged too. THE LAW DOES FIRE
IN ONE LANE — `boxes`, where the lion stands pressed in the first puffer chain, has 78 of those asks refused — and that lane still pays its one price, the `rblok` at (2 940,470), because the gesture that
reaches him there opened at 35 px, out of the picture; asked with the refusal switched off, the same lane pays exactly one price before as after. What the law changes is the play BETWEEN the lanes, which is
what he described. **THE TOUCH-BITERS ARE NOT
THIS LAW’S:** the `RYBKA` fields (no `A_ATAK` at all, `damage=30`) and the `PERLOPL` school (a give-up school, the same owner’s word of the same day) price the meeting of the two bodies, rows or no
rows; and the level’s unpriced hazards — the chain-hung anchors’ metal (§Two pictures hang on a chain), the ceiling’s drops (§The ceiling drips at seven points) — price a touch, which is what he asked
each of them to price. ASKED AT THE CONTROLS: `--spawn 620,440 --steps 1500 --script w4.0` before this law took 30 of 100 from the crab at (600,456), a gesture opened at 20 px; the same probe after it
takes nothing, and the crab’s rows still run. `--spawn 1500,450 --steps 3000 --script u2.8,w1.0,x0.3,w2.0,i6.0,a4.0` — the `ena-03-wall` lane — still pays the puffer at (1 620,210), whose gesture
opened at 59 px and had something to reach, and pays the two anchors and the drop it paid before. Pinned by
`combat::tests::a_blow_in_his_water_has_to_reach_him_and_a_body_he_stands_in_does_not_bite_him`: this level’s own block at its own placement, the standing meeting priced nothing through a whole window
while its picture held him. Its other half is pinned by `combat::tests::a_blow_that_had_to_reach_the_lion_prices_him_and_a_lion_out_of_his_water_is_never_refused` — the same block at 45 px, its points
outside that picture, paid the 30 the records leave unpriced, and ZARIA.01’s vulture’s flag at the measured 20 px, a level whose lion is never in his water and whose gestures never open as refused —
and by `combat::tests::the_schools_that_price_the_meeting_of_two_bodies_still_price_it_in_his_water`, the `RYBKA` still paying on the body.

WHAT THROWS HIM AND WHAT ONLY PRICES IS ONE RULE, READ FROM THE SOURCE OF THE BLOW (2026-12-16, at the owner's words at ENA.03 that
the push of a hit is too strong and inconsistent: a fish's touch and the ceiling's drops shouldn't invoke it, the creatures that
attacked him and the chain-hung anchors should, and the corridor his stage 2 is invokes it nowhere — docs/JOURNAL.md). THE RULE, AT
`combat::answer_blow`: the throw-back belongs to the ATTACK — a blow the striker armed from its own rows (`Creature::striking`,
asked at the same state the reach law above asks) and the level's chain-hung metal, which swings at him — while the price of a
TOUCH asks health, window and reaction and moves him nothing. So at the water his own states author: the touch-biters asked with
no rows of their own, the drops (§The ceiling drips at seven points — the ask now goes through `Lion::price_without_throw` at the
drop), and ANY blow inside the corridor his stage 2 is (`Lion::stands_in_his_levels_corridor`, the same band
`level_build::corridor_current` measures and carries him through) all pay through `Lion::price_without_throw`, the no-throw form
the give-up school of 2026-12-14 and the balloon ride already took — that family law stands, now one named case of this one
rule. THE GENTLENESS IS THE LEVEL'S OWN WORD, MOVED TO `config/levels.ron`: an `ena-03` section sets `hit_impulse_across` 320 →
160 and `hit_impulse_up` 250 → 125 px/s, half the code's numbers, because the same throw reads far harder at a swim body — no
friction eats it, and a thrown lion loses a lane he is steering — while ZARIA's and RAN's accepted throws stand exactly as their
anchors and goldens pin them; the section says the why, and `tunables::tests::the_shipped_files_are_the_codes_own_numbers`
carries the decision. THE TWO ASKS NEVER MEET AT AN ANCHOR: the chains hang at x=1 400 and 1 580, west of the corridor's x=1 600
mouth, so the metal keeps its (now gentler) throw by the same word that refuses the corridor's. Pinned by
`combat::tests::the_push_of_a_blow_belongs_to_the_attack_and_the_corridor_refuses_it` — this level's own field pricing the touch
with his speed untouched, this level's own puffer throwing at the properties the run carries, the same puffer and the same band
refusing the throw inside the corridor — and by the drips' and anchors' own tests, `combat::tests::drips` and
`combat::tests::anchors`. AND AT HIS WATER A THROWING REACTION'S WINDOW IS THE FAMILY'S OWN: the caller's `for_ticks` belongs to
the ground reaction's records — ZARIA's `[A_DOSTAL]` rows — while this lion's states write `A_HIT` at twelve rows of their own,
so `Lion::hit_from` counts a window that is at least one pass of the family's record (`SwimMedium::reaction_ticks`), the picture
ending with its rows as the way in, the stand and the spin's already do (the owner's same-window ask that the hit animation stand
fully when its push effect is invoked; docs/ENA_STATUS.md item 32). The no-throw form keeps the caller's window as ever — it
invokes no push, and the school's ladder ran unmoved across the sitting (pinned by section (c) of
`lion::tests::weapon::the_pose_run_under_the_gait_draws_its_own_pose_art` standing the reaction past a caller's five ticks).

ONE STARTED ATTACK, ONE BLOW ON THE LION: a window longer than the lion's own reaction can land the SAME attack on him twice; now every started attack is followed by at most one hit, a second only
from a new gesture (`Creature::lion_bitten` / `note_lion_bite` — `hit_by_lion`'s per-swing budget, this way round). The aim is spent by REACHING him, not by hurting him (**ENGINE LAW**, the user,
2026-12-02: "hitling lion during blinking(iframe) still invoke animation of getting hit and lion is pushable"): a blow that arrives while his grace is holding spends itself on the grace
(`combat::answer_blow`), so the same attack cannot bite him again the moment the window closes. It used to be kept armed — "a reach swallowed whole by his grace spends nothing" — and that is what let one
long `A_ATAK` answer him twice, a bite at the opening of his window and a second one a tenth of a second after it closed: no energy between them, but the reaction's art and its throw-back back on screen
while he was still visibly blinking, which reads as an i-frame that does not hold. A touch-biter re-arms at its next contact (`open_touch_window`).

THE IMMUNITY A BLOW ARMS IS THE GRACE FLOOR, AND ONE LAW RUNS BOTH SIDES OF A HIT. After a blow lands, no second reaches the body for `lion::HIT_GRACE_TICKS` (the property
`hit_grace_ticks`, 90 steps = 0.75 s) — the same window the lion's body keeps over his own reaction (`hit_from` counts the same `for_ticks` its art plays on). It used to be
`max(the reaction's rows, the grace)`, and the rows half is what this engine dropped (2026-12-05, at ZARIA.02's boss: "fight with crocodile should be tuned, currently it is possible to spam
machete attack and crocodile have no chance to answer by his attack and take damage"). ZARIA.02 names its boss a 23-row blade reaction (`[A_DOSTAL_MIECZEM]`, 4 600 source ms = 1.15 s of this
engine's clock) and his machete swing runs 108 steps = 0.90 s, so under the rows reading the next blow was kept off the boss for LONGER than its own reel: a pressed key reached it only after the
reel had finished by itself, and its 200 of authored life came down as a row of stunned flinches. **What a reaction's ROWS govern is its art and its hold** — `phase_seconds`, and `blinking()` reads
that too — **not the immunity.** (2026-12-02, the user: "hitling lion during blinking(iframe) still invoke animation of getting hit and lion is pushable"): this level's own numbers do not agree with
each other. The lion's `A_DOSTAL` is nine rows of 200 row-ms — 54 steps, 0.45 s — while the animals the same level ships for him hold 0.68 s (the bird, nine of 300), 0.70 s (the spider, seven of
400) and 1.10 s (the rhinoceros, eleven of 400); every animal on the map was authored a longer immunity than the player. The floor is what answers that: it puts one window, the lion's own, on both
sides of a hit. The shipped game recorded a second gate — the contact verb's `[obj+0x102]=30`, 1.5 s at 50 ms an iteration — but never a visual for it; the readable data arms a number and shows
nothing, so this engine binds the invisible window to the number its own player's body already uses, and the original's number stays noted, unspent.

THE GESTURE AN ANIMAL IS IN IS ITS OWN, AND SO IS THE REEL (2026-12-05, same report). The immunity is one clock; what a body is DOING is a different question, and `hit_by_lion` now asks it before it
writes anything. Three answers, in the order the question falls out:

- a blow on a body that stands: its life, and the reaction the record named for that kind of blow starts (`begin_reel`);
- **a blow on a body that is already reeling: its life, and the reel runs its own rows to the end.** A reaction entered again from its first row is an animal that never stands up; ZARIA.02's boss
  spent the whole of its fight flinching because its 1.15 s reel was restarted every 0.90 s. The rows a record wrote for a reaction are the animal's own time, whatever landed in between;
- **a blow in the middle of the animal's own gesture: its life at once, the gesture runs to the end its record wrote, and the reaction it earned waits for it** (`pending_hit`, spent by
  `run_attack_gesture`). The record's bite is the animal's answer and the player's blade does not take it away.

The same law has its other half on the lion's side: `Creature::may_bite_now` replaces the bite loop's `phase != Alive || hurt_window > 0` gate, so an animal whose gesture was already under way when it
was struck still puts that blow on him — the blink means nobody is home to START a bite, not that a begun one is cancelled. Measured on the level's own boss at the level's own pace — the machete's
`[A_FIGHT]` chain, two blows per press (108 steps, its strike open from step 45; then 39 steps, open at step 21), key kept held: **six swings land, the boss begins four of its own gestures and every
one of them arrives** (`landed=6 began=4 arrived=4 cut_by_death=0`, 6.6 s). Before this law the same run had it begin six gestures and arrive with one: each was cut about 11 steps into a 147-step
state, which is exactly "no chance to answer by his attack". Its life and the lion's were the same before and after — the report asked for the boss to be ABLE to answer and to be HURT, not for a
tougher boss. Pinned by `a_second_blow_on_a_reeling_boss_costs_it_life_and_leaves_its_reel_running`,
`a_blow_in_the_middle_of_an_animal_s_own_bite_does_not_take_the_bite_away`, `a_struck_animal_s_immunity_is_the_grace_the_lion_keeps_too` and
`the_crocodile_of_zaria_02_answers_a_fight_fought_at_the_levels_own_pace` (the last one derives its landing times from the lion's own rows, so a change to `[A_FIGHT]` moves the measurement with it).
The record this overrides is named on the branch: most of the animals this repository has read key a reaction out of their own attack state — `KRAB.MOV`, `LICHA.MOV`, `WAZ.MOV` and the rest all write
`A_ATAK … AC_ENEMY_ATC → A_DOSTAL` — and that literal reading is the one being overridden here, on the playability and consistency law. For the animal in front of us the record does not even ask for
it: `CROCODIL.MOV` keys its reactions (`K_GEN3`, `K_GEN4`) to `[A_RUN]` alone and `[A_ATAK]` names no way out of itself at all.

THE BLINK AND THE I-FRAME WINDOW ARE TWO NUMBERS. The body blinks — drawn every other 50 ms iteration of the original's engine clock — across the window and only that window. Where a reaction can play
— ground, ladder, rope — the two are one count, the reaction's rows; on a ladder or rope the blink ends at the i-frame timeout. Where his body is held by an animation that plays no reaction, they
separate by design: up the rock with the pickaxe (which names no `A_DOSTAL` exit at all) and at a boulder with the stick, the blink is NOT shown while the immunity is stretched over the whole rest of
that animation and HELD there — the climb re-arms a pass at its own `AC_RECT,K_GEN1` row and the window does not run out while the pose plays, so the whole act is the i-frame window. Only a blow that
landed arms it, so a tool at nothing buys no immunity: at `A_KAMIEN_PR`/`A_KILOF_PR` or off the ground the reaction plays, blinks, and its window is its rows and no longer. The stick answers like the
pickaxe although `[A_KAMIEN]` names an `A_DOSTAL` exit at row 1: the player's word over the two tools outranks that record and the boulder work goes on. Under water the window IS shown as a blink —
down there nothing else would say the bite landed — the opposite answer from the rock and boulder, where the tool pose says the act itself. An animal already dying plays its `A_DEAD` whole with no
blink — that art IS the answer to the blow that ended it — while its window keeps running. **ON A RIDE THE BLINK IS THE PICTURE OF THE BLOW THAT PAID**: while the balloon carries him, a blow that pays writes the blink for the window it armed, the same length and the same phase as a blow he pays with his own energy, and the picture it hides is the whole ride — `present::lion_sheet` draws the balloon and the lion inside it as one frame, and that is the body his body is IN (2026-12-08, two sentences of the same day: "lion in baloon blinking for some reason in intervals i should only when get demage", and "blinking on hit not works". The first refused a blow he could not see as a blow; what was written then took the blink off every paid blow a ride paid, which is the second. Since the word of 2026-12-11 there is one health to pay a blow from, so there is one order and no second ledger to branch on: what stands is the order `lion::Lion::hit_in_the_air` keeps, through `lion::Lion::pay_a_blow`: a meet the window keeps off pays NOTHING and writes nothing at all — no window, no blink, no sound — and a meet that pays writes its blink. Pinned by `lion::tests::a_blow_the_balloon_pays_is_blinked_like_any_other_blow`, which counts the blink out to the grace it armed.)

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
100, the SEP2 on the terrace 200). A floor, not a replacement: more stays more, and `bounds=1680,1950` stands — it still never leaves its strip. **THE FLOOR IS BOTH HALVES OF THE BOX, AND THE TWO
RHINOS ARE ONE ANIMAL** (2026-12-05, the user at ZARIA.02: "rihno seems be inconsistent in context of attack moment with zaria 1 rihno"). ZARIA.02 writes its `NOSOROG` at (500,650) with `scope=60` —
one number, so its vertical half repeats it — where ZARIA.01's at (1700,600) writes `scope=40,150`. Read literally the second rhino notices 60 px along its path, which is INSIDE its own ~80 px strike:
it would be bitten before it ever noticed, which is what the report describes. What the two records DO spell alike is the animal — `accel=(180,0)`, the same cap, nine 400 ms attack rows with the horn at
the same rows — and the notice box's height is what decides whether the animal CHASES, hence where it stands when the lion arrives. One floor, both axes, both levels; the level's own `bounds=` strips and
energies stay different (340…700 at 80 against 1680…1950 at 60) because those are the placement's, not the animal's. The record this overrides is that `scope=60` line, named at
`creatures::RHINO_NOTICE_PX` and pinned by `the_two_rhinos_of_the_two_levels_are_driven_by_one_law`, which builds both animals from their own bundles, asks them the same approach, and refuses if the two
records ever start spelling their rhinos differently. The rest of the aggro census is the records as written:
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

AN END THE RECORD DREW WITHOUT NAMING IT IS AN END (2026-12-16, the owner at the controls: "all fishes death
animation in ena are not appears", with the six cooked `rybka_*` sheets beside the word). ENA.03's sixteen `RYBKA`
placements write TWO states and no `A_DEAD`: `[A_RUN]`, four rows of the swim, and `[A_ESCAPE]`, which `[A_RUN]` keys
to the wound word alone — `A_ESCAPE(1)=AC_ENEMY_ATC`, the same word every other record of these bundles keys its
wound reel with. What `[A_ESCAPE]` rows draw is no flight: frame 0 stands, 3 tips, 4 holds five times as long as its
neighbours while the body breaks, 5…8 are a thread of bubbles, and the last row names no picture at all. **ENGINE
LAW**: an animal's end is read from that SHAPE, never from a state name — a record with no `A_DEAD`, and a state that
only the wound words enter, writes no way out of itself, and ends on the blank row the record's grammar means as *no
art any more*, IS that animal's death. The felled body wears it on the same clocks as a named one: its rows at the ÷4
row clock (1 800 source ms, 0.45 s here), its row sounds at their own rows, and its blank row — the record's word that
there is nothing to draw — is where the level takes the body out. What the reading does NOT touch is the meeting law:
`RYBKA` stays an animal whose body IS its blow and which holds nothing — the green-fish answer under §Walls and SOLID
and the unworded-animal law in §The fish — because the state its body meets is still its walk and this read asks
nothing of a living body. MEASURED AT THE RUNNING GAME the same day: a bolt from (973,290) reaching the fish at
(988,301) prints `the rybka … and it goes down`, and the frames shot across that window draw the whole fish, the tip,
the break, and a thread of bubbles thinning to nothing — the picture the sheets always carried and the level never
showed. CITED, NOT DROPPED: the reach audit of 2026-12-14 registered this very state as asked by
nothing, on the reading that an animal's reactions are asked by name only; the owner's report at the controls is what
overrode that reading — playability at the controls outranks a literal reading of the records — and the register line
came out with the law. THE CENSUS, measured over every staged bundle that day: exactly those sixteen `RYBKA`
placements (all six of its sheets) answer this shape; no other record that writes no `A_DEAD` holds a state entered
only by a wound word, ended by a blank row and with no way out — pinned by
`animation_reach::the_shape_read_of_an_unnamed_end_fires_on_the_records_that_drew_one`, with the seam at
`creatures::tests::a_felled_rybka_plays_the_end_its_own_record_drew_and_goes_out_at_its_blank_row` and the reading at
`classify::the_death_a_wound_line_drew`.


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

A WALK TO THE END OF AN AUTHORED STRIP IS A TURN, NOT A STOP (2026-12-05, the user at the ZARIA.02 parrot: "parrot when rotating left and right stuck for moment"). The bounds rule turns the INTENT at
the strip's edge, and the ordinary intent law then braked the body through zero and re-accelerated it — so a patroller spent about 150 of the ~240 ticks of its own crossing standing at an end, which is
what read as stuck. `Creature::walk_the_authored_path` mirrors the velocity when the intent opposes the body: at the turn `speed_across = -speed_across`, capped as every speed is capped, and the authored acceleration is
untouched everywhere else. The record gives `bounds=` and `accel=`; neither says the animal must come to a halt at the edge of the strip it was authored to walk, and a bird that stops in mid-air reads
as a stalled machine rather than a patrol. Pinned by `a_patrol_turn_never_brakes_the_body_through_zero`: 1 800 ticks of one parrot's own strip, both ends reached (≥2 turns), and no tick after it is up
to speed below half its authored cap — the same run answered ~150 slow ticks before this.

A BLOW ANSWERS WITH THE REACTION THE RECORD NAMED FOR IT (2026-12-03, ZARIA.02). CROCODIL.MOV names two hurt states by the blow that raises them: `[A_DOSTAL_KOKOSEM]` raised by
`A_DOSTAL_KOKOSEM(1)=K_GEN3`, `[A_DOSTAL_MIECZEM]` by `A_DOSTAL_MIECZEM(1)=K_GEN4`. The engine already tells those hits apart at its hit sites — a thrown body (`thrown.rs`), the blade and the
armour (`combat.rs`) — so `hit_by_lion` carries which kind landed and the reaction played is the record's own for that kind: its state, its rows at the object row clock, its own `sample=` word. A
record that names none — every other animal shipped — answers both blows with its plain `A_DOSTAL`, exactly as before; the death is not varied. `zaria_02_s_crocodile_answers_each_blow_with_the_reaction_it_named`.

THE LEVEL'S OWN BIRD FLYS THE STAGE HIS OWN LEAF WRITES, AND HIS BODIES FALL WHERE HE LETS GO OF THEM (2026-12-07/08, RAN.01, the eleventh and twelfth words: "in the middle of the lava volcanoes, the character should get out of the balloon, after which the vulture should take flight and drop bombs on the lion walking on the ground; after a while, it should stop, and a crown animation should appear" … "vulture fly out, lion back to baloon, meantime on center appears crown with blinking restored crown part and flying is continue"). The stage is the record's, word for word: his `[A_STAY]` answers `K_GEN1` by rising, four flight states walk his circle on `K_GEN2`, and `[A_ODLOT_L]`/`[A_ODLOT_R]` are his ways off the arena; his `F`/`T`/`G` and his row lengths move him at the same clock every other state runs at, and the state that writes no force on an axis holds him there instead of carrying the old speed through (`creatures/fight.rs`, and the law in docs/engine-conventions.md §A STATE THAT WRITES NO FORCE WRITES A PLACE TO HOLD — without it this bird climbed out of his own level). Two things the record leaves open are the level's own, not this engine's: the LINE he holds is the ground his stage is fought over raised by `BOSS_FLIGHT_LIFT_PX` (225 px — the line the player drew across the top of this arena, feet at y=114; the earlier 90 px off his rock came from the level's own roof record `ran.suf` standing at y=100, which is a ceiling for a RIDE and not a lid on the boss's picture; "boss should fly bit higher" and then the arena screenshot with the line where he should fly, both 2026-12-08, and his circle states are corrected back to that line at their own `T` cap), and the GROUND he holds it over is the polyline the level drew under that stone, x=14 450…14 950 (`Creature::stage_ground`, said at the load): his circle states are held at its two ends and his leaving states are not, because the way off the arena is his record's own. He is reached by the lion's BODY, not by a distance the record never wrote: at a bird that holds the air, meeting him takes a jump, and that same meeting is how a player ends the stage early — on THIS arena the lion is given no hop (below), so what the recorded routes show is the stage run to its stated length. A body he lets go of is DROPPED under the force his own flight state states (`G=0,65`, no launch numbers in his `POCISK` row at all), takes 2.7 s from the flight line to the arena's floor, and costs what his record authors: `damage=20`, on foot or on the balloon alike.

**ENGINE LAW**: four things his leaf does not state are stated by name, and each says which gap it answers. `boss_fight_seconds = 20` is "after a while, it should stop" — at its end the engine raises the bird's OWN leaving word; his leaf states no length, and its only `time=` is the 150 ms of the leaving states, shorter than their own rows. `boss_bomb_seconds = 2` is the interval between his bodies, raised as his record's own `K_GEN2` by the burst of the body he last let go; 4.0 s was measured walking him 600 px west of his own arena. `boss_flight_lift_px = 225` is his LINE above the ground his stage is fought over — RAN.01's arena floor is y=339, so his feet stand at 114, above the level's painted roof line; the earlier 90 px above his seat is the reading that took `ran.suf` as a lid on his picture (above). `boss_stop_px = 350` and `boss_arena_px = 600` are which bird a ride or a lion on foot is AT — the first is the same line the ride asks the ground for anywhere in this level, and 600 measured putting a ride onto the body of a volcano at x=14 200, which is why the two lines differ. What a bird's arena IS, once one is reached, is not a distance at all: it is the plate the level laid under his stone, x=14 450…14 950 at y=339, and its geometry decides where the ride is brought to and set down (the crown the level stood on that plate, at its own x=14 520; where no crown stands there, the first place its own walls leave free), how far back that ride may be steered over it (its west end), where the ride is held at the plate's west end while the level drives it to that ground and the claim arms there (ahead of the set-down line) — while what ENDS the drive first, and starts it again, is not this polyline at all: it is the crown the level hangs before that ground, x=12 760, and the crown it hangs past it, x=16 100, the band's law above), what raises the bird (the lion's feet on that plate, which the set-down's own last row reaches him at), and THE LINE HIS OWN BALLOON STANDS AT (the level places it over this same plate — RAN.01: `BAL_RAN` at (14 520, 210) — and that `y` is where the ride is set down, where its ladder goes down from, and where the balloon stays while it does: the forty-first word, 2026-12-09, "currently baloon first land on groud and when lion throw ladder baloon rises, baloon should stay in air and ladder should reach ground"; and it is the line he is taken aboard AT when his stage is over and he walks back to it, the balloon drawn standing there WITHOUT its ladder down to the bushes, both halves of that cycle run at one clock, 4.6 s each and not 18.4 s (the forty-second word, 2026-12-09: "animation of back to ballon after fight is too slow", "anchor back still seems bring baloon down"); docs/engine-conventions.md §THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS STONE), what refuses him a hop, the two faces the level stands at the ends of that ground, which are where his walk is held while the stage runs
and the same two faces bound the line his own circle does not cross (`world::level_records::his_arena_bounds`) — one reading of one polyline and the faces stood on it, and the whole of the thirteenth word ("control should give possibility move forward and back (still with auto move camera)" … "auto camera move should be stopped and camera should follow controled baloon (with no possibility of go back)" … "when lion go out from baloon it doing it in wrong place should at begining of platfrom" … "boss should fly into air after lion will be on platform" … "lion shouldnt jump on the ground", all 2026-12-08; docs/engine-conventions.md §THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS STONE). A crown inside that plate's width belongs to that stage (§THE ARENA'S CROWN STANDS FROM THE FIRST FRAME, AND HIS STAGE'S END PAYS IT, below). All five numbers, with the ride's own reach for the ground, are properties of `config/game.ron`, regenerated from the code and pinned by `tunables::the_shipped_files_are_the_codes_own_numbers`; the plate, the beginning and the bounds are read from the level's records and no number of theirs is in that file. Accepted by three routes of the level's own recipe: `ran-01-ride` (on foot on his plate: the ground refusing him a hop, his walk held to the plate's two ends while the stage runs, his nine bodies over their own bounds, the crown his stage stands on marking its checkpoint and paying the level's part at the stage's end, the balloon called, the lion aboard), `ran-01-sky` (the ride held over his plate, brought to the crown the level stood on it and set down there, and the camera turned to follow from that line), `ran-01-ride-edge` (the stage, then the level's whole width in the air).

## ENA.03's cast answers its own water, and one of its animals answers no end (the v0.4 order's C5, 2026-12-12)

The level whose lion rows speak swimming owns every unboxed animal in it: the strip between the level's own
`blokady` barriers (x=0..5 170) is their bounds, and the engine invents no patrol beyond that (the whole law, with
its measurements, is docs/engine-conventions.md §THE WATER THAT IS THE LEVEL OWNS ITS ANIMALS). What that casts into
the level, read at the shipped bundle: 46 sawfish (`PILARYB`, generator members of `PILAGEN`) and 44 `RBLOK` columns
beside the 42 the authored numbers already brought — the load says `creatures alive: 42 → 132`. What each of them IS
stays the record's: the sawfish rows write `G=300,0` in the drive slot and hold their authored depth, so the fish
cruises the sea at its 20 px/s cap and turns at the level's walls — the patrolling cast the owner's word named; the
`RBLOK` write no force at all, so each is a still sentry at its authored column with its `A_ATAK` window armed, and
the diagonal lane the level placed them in stands between the lion and his mount. Killability is the animals' own:
`PIRANIA` (60) and `PERLOPL` (40) come down to two harpoon bolts each, "the harpoon does fell fauna after several
shots (their authored energy answers, not a new rule)" (the owner, 2026-12-12); the `RBLOK` that names no `energy=`
keeps this engine's stated default (20 — one bolt is more than it, cited at the read); and the sawfish answers no
end at all — "Sawfish unkillable" (the same word), its record's silence stated as an unspendable life by name,
every blow still landing and spent. Pinned at the bundle by `creatures::tests::the_water_that_is_the_level_owns_
its_animals_and_its_barriers_are_their_strip` and `the_sawfish_answers_no_end_and_the_fauna_answer_their_own_
energies_to_the_bolt`; the anchored `--script` run that walks a bolt into an `RBLOK` ("reaches the rblok at
(1920,370) and it goes down") is measured in the commit body and the acceptance recipe. What the herds' placement at
one point and the lane's read AT THE CONTROLS are stays with the level's acceptance window, as the order reserves.

THE CORRIDOR'S SCHOOL TRACKS THE LION'S PICTURE, AND ITS MODEL TURNS WITH ITS SWIM (2026-12-15, the owner's follow-up
list at this level, docs/JOURNAL.md — he asked that the sawfish track the lion, in the shape the eagle's hunt over
RAN.01 already works, and refused a model whose picture faced away from the way it was moving). TWO LAWS, each at the
family that names it. **THE STRIP IS THE VIEW, NOT A BOX**: the first reading of the corridor order seeded the
unpositioned `PILARYB` templates into the `RBLOK` band's own min/max strip — correct on the map and wrong at the
controls, because a strip is a strip: past its last block the water was dead, and the school never came. The members
are now enrolled like the level's generated flock birds (`Creature::seat_in_corridor`): the band's lanes still seat
them and still hold their draw order and their depth, but their passage is re-pointed at the lion's picture —
**and the school keeps to its own water**: the same day's follow-up at this level asked that these animals be the
corridor's hazard, not the approach's, so `CORRIDOR_TRACK_APPROACH_PX` is **0 px**, not the 700 px the first
reading of this law used. CITED, NOT DROPPED, that reading: it is what closed the dead zone the map showed — a
strip is a strip, and past its last block the school never came — and it answered too well, meeting a lion who had
not reached the passage. So: no member is seated west of the first block, the passage is re-pointed at the lion's
picture only once that picture stands inside the band, and outside it the animals hold their lanes at the band's
edges; the approach water is calm and the corridor is the hazard, at the seating cap
`CORRIDOR_SAWFISH_SPEED_PX_S` (200 px/s, the property corridor_sawfish_speed_px_s carries). The
RAN eagle is the cited shape: the screen-crossing flock stream the level's birds already swim in, the orzel's own
passage re-pointed at the lion's picture (docs/engine-conventions.md §THE EAGLE OF THE FLOCK FLIES THE SHAPE ITS
OWN SHEETS DRAW), and
`predator_notice_px`, the hunt's notice range, came down with this ask from 260 px to **120 px** (the owner's word
that the animals notice far too soon; the authored `scope=50` of these records stays below that floor and is never
what arms the hunt). **THE PICTURE TURNS WITH THE BODY**: `PILARYB` art rests WEST, unlike the sea swimmers whose
art rests east, and 44 of the level's 46 placements carry a mirror flag that does not match their drive — the row's
flag used to decide the draw, so a fish swimming one way was drawn facing the other (the owner's words about the
second stage's models). `Creature::mirrors_with_facing` makes the draw flip follow the body's facing and nothing
else, set only for the corridor school at the seed (`level_build::seed_corridor_sawfish`,
`creatures::classify::is_a_corridor_sawfish` — the templates are the ones with no position, the corridor is the band
the `RBLOK` columns make). Pinned by `headless::tests::ena_headless_corridor_sawfish_tracks_the_lion_inside_its_water`
(each member's picture faces the way its own `dir` moves it; the school's passage stands around the lion's
view when he is in the band, and nothing meets a body held west of it) and
`headless::tests::ena_headless_corridor_sawfish_prices_one_contact_at_30`; the ride anchors
`ena-03-ride`/`ena-03-corridor` of the acceptance recipe run the corridor with
the fauna laned out, and the fauna-on prices of this same water stand at the `ena-03-toll` anchor.

THE CORRIDOR’S SCHOOL CROSSES ITS OWN MIDDLE, AND ONE OF IT AT A TIME (2026-12-16, the
owner’s ask at the window of this level, docs/JOURNAL.md — its animals were absent from the
middle of the corridor and came seven-deep when they came). TWO LAWS, both keyed on
`Creature::corridor_patrol` and leaving every bird of the sky at its own. **THE STRIP IS
WHICH WATER, THE PICTURE IS THE RUN**: the flock’s sky gate asks a member’s authored strip
against the view before it will draw a pass — RAN.01’s law of 2026-12-10, keeping a bird
from walking in place at its sky’s west end — and it asks it a whole BODY west of that
line. Read at a school whose strip is the corridor, that margin is the corridor’s own mouth:
this school’s strip begins at its first `RBLOK` column (x=1 600) while the level’s camera
stands at 1 130…1 700 through the wall fight there, so no pass was ever drawn for the
mouth, and the lane past it opened only once the view had left it. A school member is now
asked at the picture’s own edge, and its PASS is flown at the picture’s lines
(`Creature::fly_the_picture`) instead of being clipped at the strip’s box — the run stays
one edge of the screen to the other (the ask of 2026-12-15) and no animal is left standing
at a strip edge inside the picture, which is the corner that margin was there to keep. The
strip still decides WHERE the school is: no member crosses for a view west of its water,
and it is held at that strip’s far wall while the view stands there — re-measured the same
day, that far-wall hold is what keeps a sawfish out of the picture at the wall fight; with
the school instead parked a body beyond that picture, the wall’s own anchor printed two
bolts spent on an animal the player could not see. **THE SCHOOL RUNS ONE OF ITSELF AT A
TIME**: the ask that keeps two of a flock from entering on top of each other (`FLOCK_ENTRY_-
CLEAR_PX`, the twentieth word of RAN.01) is an entry line, and at eight members with a
1.5–5 s gap against a crossing of some four seconds it keeps nothing apart — measured at a
lion stood at x=3 200, six of the school stood on one picture at once, seven on the level’s
own line. For the school the ask is its RUN (`flock::entry_is_clear`): a member of it
standing west of the line it would enter at is the run that is running, every other member
sits out another gap drawn from the same stream until that run ends, and members whose gap
ran out at the same frame queue behind the earlier seat — the order the positions are read
in. A member already standing in the picture finishes its crossing: the ask holds the ones
at the line. Pinned by `headless::tests::ena_headless_corridor_sawfish_crosses_the_middle_
one_at_a_time`, which is the census the ask was measured with — 30 seconds at x=3 200 with
never two in the picture and one of them present in 16 of them, and the accepted
`ena-03-gaps` line, fauna standing, likewise never two at once; the `ena-03-boxes` anchor
carries the difference at the prices — four sawfish touches where it paid five, met at
the deeper lanes, and the second life it used to spend at the corridor’s east end kept.
The gaps and their drawing, the lanes, the speed and the seating of the section above
stand unchanged.

THE PASS SOUNDS ITS RECORD'S ATTACK, AND THE STANDING LANE BLOCK NOTICES AT
THE WATER'S DISTANCE (2026-12-16, the owner's list at this level, docs/JOURNAL.md —
the corridor sawfish had no attack sound, and the red puffer met him too late and too
short to trade a blow with). TWO ASKS, each at the family that names it. **THE SOUND IS
AT THE CROSSING'S STRIKE**: a tracked member never wears its `A_ATAK` — nothing turns a
crosser aside — so the sound its record writes on that state's row never ran, and the
crossing that meets and prices the lion was silent. `creatures::step::sound_of_the_pass`
asks the SAME sample that row carries (`ask_attack`) at the first tick the pass's reach
covers the lion, once per crossing, re-armed when the pass lets him go; the pass itself,
its rows, its art and its GEN words stay unplayed. Pinned by
`creatures::tests::water_fauna::the_corridor_sawfish_sounds_its_pass_once_and_its_record_sounds_it`,
which pins the asked index at the shipped `PILARYB`'s own `sound=(8, …)`. **THE NOTICE
IS THE ENGINE'S, THE ANSWER IS THE RECORD'S**: the `RBLOK` family writes no `scope=` at
all, so read literally a puffer neither turned nor wound up and meeting one meant only
holding against its body. The family's notice floor is the named property
lane_block_notice_px — the water's predator distance of 2026-12-15, one notice for
this water — asked ONLY at the walk's notice turn and the notice-range gesture ask: the
puffer still holds its post (`F=0,0 G=0,0`, the sentry law), and the bite stays the
record's own `ATC_ON…ATC_OFF` window. Pinned by
`creatures::tests::water_fauna::the_standing_puffer_turns_and_winds_up_at_a_lion_in_its_water`.

THE SCHOOL'S FOUR PHASES ARE ITS RECORD'S, PHASE BY PHASE (2026-12-14). Asked whether the `PERLOPL` has an attack at
all — the report, in a table the level's cast was walked through row by row, was that the school costs nothing to touch,
warns of nothing, and dies in one step — the reading went back to the leaf the placements name and its four states, and
was measured against the running game the same day. The phases ARE the record's and this engine already runs them at the
record's numbers; what the report saw is what a moving lion does to them. The placements, all thirteen (x=50…270,
y=30…390): `damage=60 energy=40 scope=20`, and no `bounds=` — their strip is the sea between the level's own walls,
the law above. `[A_RUN]` is a BY_X list: its numbers are px, not ms — one art step per 4 px travelled, 62 px a cycle,
the same shape every swimmer's patrol writes (`RYBKA` 4/24, `KOLC` 8/32, `REKIN` 33/132; docs/engine-conventions.md
§Row grammar — and since 2026-12-15 a swimmer's rows have a second, temporal feed, `creatures::SWIMMER_ROW_PX_S`). `[A_ATAK]` is 18 rows of 15 200 ms → 3.80 s at this engine's ÷4 row tempo; its
`ATC_ON…ATC_OFF` stands at rows 1…16 and its `contact` row is 11 — the row its shells reach open — so the tell is 2.4 s
of shells opening on a clam that STANDS through its own rows (the coast-out is its authored drive braking, 8 px
measured, then it holds). A lion swimming past covers the ask
in a third of a second and outruns the whole gesture: seen from the saddle that is "no tell, costs nothing", and it is
the 20 px `scope`, not a missing state. `[A_DOSTAL]` is 47 rows of 20 000 ms → 5.00 s, and its
last ten cycles are frames 7…10 — the flag held. The record keys `AC_ENEMY_ATC` to that state from BOTH of its live
states and keys `AC_BREAK_NEXT` back to `[A_RUN]`: a wound has one way out, and a flag that is not answered walks back
to the patrol at its rows' end. While the flag runs the clam starts no gesture and lands no bite — the flag stops
hurting — and its body already holds nobody (2026-12-13, above). THE COUNT THE LEVEL PRICES: the authored 40
against this engine's one throw price (35) is what makes the first bolt a wound and never an end — hit 1 raises the
flag, hit 2 takes it under zero; the second throw is refused only by the grace floor every hit on both sides keeps
(0.75 s), never by the flag. `[A_DEAD]` is eight 200 ms rows → 0.40 s of burst, and then the level takes the body
out. NO ROW CLOCK HERE IS THIS ENGINE'S — both states run at the face value the bundle writes, at the one ÷4 reading
every animal's rows already get. WHAT THE OWNER ORDERED OVER THOSE ROWS THE SAME DAY, AND ITS NUMBERS: *"in context of
that enemy, it shouldnt blink on give up animation, and lion not getting demage on touch (phicical contact between lion
and enemy model), touching should be only way to get demage from that enemy"*. Four things follow, each stated at the
family (`creatures::is_a_giving_up_school`, named because no record word says it — the same grammar that names `PILARYB`
deathless and `RBLOK` a priced lane) and each with the record it answers or overrides named on it. THE GIVE-UP IS NOT A
WOUND, SO NOTHING FLICKERS OVER IT: the struck look this engine puts over a reaction (`present` asks `Creature::
blinking`) is refused for this family — over a held flag it reads as invulnerability, not as giving up; its grace window
still runs, what is turned off is the picture, never the law. THE TOUCH IS THE ONLY ASK: the price is met at the meeting
of the two models — `bites_on_contact`, at `body_box`, the one ask the green fish below are met at, with the fish law
that re-arms the blow only when the touch ends — and the reach its rows name asks nothing: `striking()` refuses the
`ATC_ON…ATC_OFF` window at rows 1…16 opened on row 11, the 2.40…3.40 s of its 3.80 s tell this page just described. The
gesture itself stays — the art, the standing, the rows — because that tell is what was asked to be readable; what its
rows no longer arm is the REACH. ITS PRICE IS THIS ENGINE'S NUMBER, NOT THE RECORD'S: measured at the shipped bundle,
the ask the order names is a 26×16 px model (the 43×20 rest ink less the standing 16 px of side and 4 px of line), and
the thirteen placements lay those models as a LADDER across the level's only opening — rungs at y=34, 64, 94 … 410,
30 px apart, 16-px bodies and 13-px gaps, never moving in line, each walking 100…200 px across its own strip; and the
one way out of the opening is UP that ladder, because the `ANIBACK` plant's faces stand from its top ink at y=206 down to the world's own floor with no gap in the run of bands (§the faces a word stands are the edges its own picture draws, below — CITED as the shape this sentence first read: x=209…375 to the floor at 574, one face per side) and the tool the level hides sits in the cavity inside them. So the accepted dive to the reins meets landed touches on its way down — six at the line the box faces made, four at the stem's neck today, in its first 2 s — and the authored 60 each is 360 against the 100 a life starts with — the
level cannot be left at its own number. Asked what the school should cost, the owner chose the lower price (the record's
`damage=60` cited here, not quietly dropped), and the number was measured rather than named: at **10** the dive still
walked its marks (60 for the crossing) but the level's three long routes — the four zigzag walls, the ride, the corridor
— ran out of energy mid-level and never reached their marks, because the level prices its own fields at 30 each on top
of it; at **5** every accepted route walks its line and pays for the crossing at that price — **20** on the recorded dive
of today, four landed touches of the ladder, and **30** on the six it met at the line the box faces made, cited there and
at `ena-03-reins`. `GIVE_UP_SCHOOL_PRICE` = **5**,
then, stated at the family and paid at the level's scale exactly like `UNPRICED_HAZARD_PRICE`, never in
`config/levels.ron`. AND THE TOUCH PRICES HIM WITHOUT
THROWING HIM: with the price lowered the line still broke, because every landed touch sets his speed to the hit
reaction's impulse (`hit_impulse_across` — the amount priced is nothing to it) and six of them hurried the dive from its
own marks to 400 px east of them; asked, the owner refused the throw for this family too, a give-up school's touch being
no blow. The form is the ride's, already written: the health, the window and the blink are paid and the reaction's rows
are shown, and nothing moves him (`Lion::price_without_throw`, asked at `combat::answer_blow`). NO STATE OF THIS FAMILY
WRITES AN `I` IMPULSE OF ITS OWN, so the throw refused was never the clam's word — it is this engine's general reaction,
and what is refused is its application to a body that gives up. THE LINE, MEASURED AFTER: the accepted `ena-03-reins`
dive climbs the ladder's west side (its four landed touches printed at (51,409), (47,349), (78,260) and (119,169)),
and since the animals began to hold the next day, bolts a gap in the rung that walls the crossing — the tap sends from (141,200) and (141,186) and takes the model at (190,199) `down` —
crosses the plant's top ink, and comes down the stem's neck at x≈305 to the tool — 4 touches × 5, 20 of the 100 it
starts with — where at the record's 60 it was out of energy at the second touch and
never reached the tool; `ena-03-gaps`, `ena-03-ride` and `ena-03-corridor` carry the same four lines and still reach the
mark and the level's end. CITED, the line this replaces: the same three routes at the box faces went "x=100 up to y≈196,
east to x≈242, down the cavity" and paid 6 touches × 5 — the price asked and refused here is unchanged by the wall's
width; what the width changed is how many of the school's models a dive swims through on its way in. Pinned at the bundle by `combat::tests::the_clam_school_prices_the_meeting_of_its_model_with_
his`: the record's 60 read and cited, the 10 asked, the two boxes shown apart, the touch paying without moving him, and
nothing asked at all while the flag runs. THE NUMBERS THAT REACHED THE REPORT, CITED AND DROPPED: energy 100, scope 50 and a
bounds box of (650,950) were quoted for the school; the first two are this level's `REKIN` row (30/100, scope 50 —
the shark, the urchins and the puffer all act at 50 and the clam alone at 20), and no placement of any kind in this
bundle carries a `bounds=` at all. THE READING THAT CALLED IT CORAL: roadmap answer 2 ("it is not ground… animated
coral, an `ANIBACK` cousin") was half right — it is not ground — and wrong about what it is: the placements live in a
`PERLOPL` leaf with ten `.SEQ` tables and a four-state script, and the cook has carried them as animals since the
level was staged (`creatures alive: 132` counts them). Pinned end to end at the bundle by
`creatures::tests::the_clam_school_answers_the_four_phases_its_own_record_writes`: the patrol art, the standing tell
with its bite at its own rows, the first bolt into the flag, the flag holding the bite off, the return to `[A_RUN]`
at the rows' end, the second bolt into the burst, and the burst run out to `dying_finished`.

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

~~A FRUIT THE LEVEL HANGS UNDER A BRANCH IS MET AT THE BRANCH, NOT AT THE FRUIT.~~ — struck the same day, one hour later, by the paragraph below, in the user's own words at this same level, and the reading it built on too: a fruit was met by a typed band around a derived point, and for the one day that band was repeated AT the surface a hanging fruit dangled from. What the records say stands and is kept here: `POCISK` names its rest state `A_WISI` — Polish for "it hangs" — and says so three times (one held frame `0,0`, `physics` `gravity=(0,0)`, gate `K_NEVER`): the fruit STAYS where it was placed, and that is all it says. ZARIA.02 writes that state for 21 of its 23 coconuts, and two hang far under a branch: placed at (186,499),(210,503), pictures ending 112 and 128 px below the surface the level draws as the line (117,384)…(456,399) — the branch by the ladder at (180,245) under the SEP's tent.

COLLECTING A FRUIT IS THE LION'S MODEL MEETING ITS PICTURE — ONE ASK, THE ONE THE ENGINE ALREADY RUNS (2026-12-05, later the same day, at this level's middle branch: two screenshots, the lion walking the branch and the red cluster that hung under it gone in the next frame — "lion collecting coconuts below platform, but shouldnt"; asked what rule he wanted, one phrase: ONLY by touching the fruit, the 2026-12-04 walk-collect with it. And the shape of the ask he asked for in his own words: "why coconuts cant be simply get only by touch (colision betwen coconut and lion model)"). `WorldItem::collect` is now that one question, the same one this engine has always asked of boxes, balloons and tools (§Boxes and powers): the lion's model — `lion::BODY_HALF` wide about his x, `lion::BODY_TOP` up from his feet — swept along the physics step he just took, against the box the item's OWN drawn frame says (`WorldItem::at`: placement minus `source_anchor` plus the frame's w,h). What went is the band that stood in between: a ±22 px / 34 px halo around a derived point, plus the branch-length second band of the struck law. The sweep is not decoration — `lion::PHYS_DT` is 1/120 s and a picture is 13 px tall, so an un-swept box test misses the fruit a fast body passed through; the halo was never honest anti-tunnelling either, it was 22 px of reach. The fruit's `A_WISI` state now carries no rule at all: `hangs_from`, `surface_over` and the second band are gone from `items`, and the load-time census of which fruit have ground over them lives only in the pin. A body ABOVE a picture never meets it, which IS the report: measured through the window, the walk that took five (`--level zaria-02 --spawn 122,383 --script 'w2.5'`) now takes none — his feet are the branch surface and his body is 56 up, while every cluster picture starts BELOW his feet: the two SEP coconuts 112 and 128 px down, and even the three whose draw anchors sit 1, 2 and 5 px under the line hang their 13 px pictures 12–18 px below it. Pinned by `items::tests::a_fruit_hanging_under_a_branch_is_not_collected_through_it` — walking the branch at the fruit's x, 140 px up, or past it asks nothing; the floor under it asks nothing (head stops at 634, the pair's pictures end at 516); a standing jump from that floor tops 9 px SHORT; and a body at the fruit's height, or dropping through the 500s, is on it, once. And it keeps the level playable the only way the report can mean: every one of ZARIA.02's five under-surface fruit is met by touching it — `--spawn 155,520 --steps 200` stands on the level's own ledge at (150,523)…(166,528) and takes the (192,512) coconut with his torso, the ledge under the tree cluster, and `--script 'j0.7'` from that ledge takes the cluster's other three. The (216,516) one hangs over open floor with no perch under it — it is the level's ask, met from a plant's throw or an arc. The zaria-02-climb anchor moved as asked: it no longer logs `collected coconut at (216,516)` on the branch walk and now takes `collected coconut at (243,189)` — the fruit on the SEP's ledge his body brushes at the top of the climb — with every other line of that route unchanged. The same model runs over ZARIA.01 and its anchors; runtime platforms are not special either way — a fruit under a grown plant is met by reaching it, as every other fruit is. What stays the window's: the feel of taking a hanging coconut by brushing it mid-hop, and of walking a branch over one and keeping it.

A BALLOON A MEET REACHES FILLS WHAT THE RUN SPENDS, BY THE ONE AMOUNT A
BALLOON FILLS (the user, 2026-12-07: "balloons should restore hp"). Since
the word of 2026-12-11 there is ONE health in this game, so there is one
ledger to fill and one amount to fill it with: `Lion::heal` takes
`props.balloon_energy`, aboard or on foot, under the never-past-full half of
the PR-536 law. WHAT THAT AMOUNT IS is a per-level property, and the
reference build's pickup path — +32 — is the code's own number and every
level's; RAN.01 states its own at its section of `config/levels.ron`, and
there it is one full bar. That is not a record's number: no `BAL` of this
level (or of any other) carries an `energy=` at all, so no record states a
fill — the amount is this engine's authored decision, and the reason is the
same word's measurement: the level hangs 11 balloons along a sky whose own
accepted flight asks 282 of the one run before its arena even starts, at
half of its records' prices
(docs/engine-conventions.md §THE PRICE OF A BLOW IS THE RECORD'S NUMBER AT
THE LEVEL'S SCALE). A level that hangs a balloon every 1 000–3 000 px of its
own sky line means it as a lifeline. CITED, NOT KEPT: until 2026-12-11 this
level's balloons filled a ride's SEPARATE shell back to `ride_shell_energy`
and a foot pickup +32 — one balloon was worth 2 400 aboard and 32 on foot,
which is what made that sky weightless and brought the tuning word by name
("demage should be tuned, currently lion almost not getting demage",
2026-12-11). ONE ACT, ONE AMOUNT is what survived that word: the amount is
one number, asked of one bar, whoever is carrying him. A full bar leaves the
balloon hanging, exactly as the original skips the pickup at full energy; and
NO ride hears the pop's row-`6,100,GEN K_GEN2` landing word — neither the one
the LEVEL opened, which has endings of its own, nor one his own crown called
(the user, 2026-12-10, choosing between the record's reading and this
engine's: "Never end the ride at a balloon"). A health balloon ends nothing:
the chain's endings are the level's own, the plate its bird waits on
(`Lion::ask_to_be_set_down`), its crowns, its far face. The word is still
raised on foot, as the record writes it, and the pop still plays its rows,
its art and its spend. Pinned
by `combat::tests::a_balloon_the_drive_reaches_fills_the_one_health_and_the_ride_flys_on`
— spent-then-met aboard, the same balloon asked of a body aboard and a body
on foot from the same amount spent (one health, one amount), a ride at a
full bar, and the on-foot fill with its landing word —
and `combat::tests::a_health_balloon_a_called_ride_reaches_at_a_full_bar_stays_hanging`;
the amount a level asks is pinned off its own shipped section by
`combat::tests::a_levels_own_section_prices_its_records_for_its_own_run`.
No RECORDED RAN.01 route before 2026-12-11 reached a `BAL` at all — at a
full second pool every meet was refused — so its old anchors carry no pop;
that was the routes' arithmetic, not the law's, and the level hangs its
balloon line at y=252…300 exactly where the sky stage's one lifeline is.
The probe that does reach one is quoted at the next paragraph and at
`scripts/recipes/ran-01.sh`.

WHICH RIDE A BALLOON MAY END IS WHICH RIDE IT IS, NOT WHO HOLDS ITS KEYS
THIS TICK (the user, 2026-12-09, at RAN.01's volcano band: "when i want to
get baloon between erupting vulcanos lion go out from baloon", then the act
itself — "i pressing key down to fly in direction of healt restore baloon,
and after that lion go out" — and the shape of what he wanted, twice over in
the same sitting: "lion should olny move out own baloon during boss fight",
"during boss fight no fly, only moving"). Since the band handed the level's
OWN ride to the player's four keys (§the level's own lava spans the stretch
its ride is the player's, docs/engine-conventions.md), `Lion::ride_driven`
answers `false` between those two crowns — and the balloon meet read exactly
that flag, so in that one stretch of sky it treated the level's drive as a
ride a CROWN had called: the health balloon popped, raised its `A_DEAD`
row-6 landing word, and set him down in the middle of the erupting
volcanoes, where that level has no ground and he died. Measured on the level's
own keys, at the `BAL` it hangs at (13 330,300): the old read logs `the
popped balloon's word lands him: A_START_LAD1` one line after the pop and
then a lost life; the new one logs the fill and the ride goes on.
`lion::Lion::ride_is_the_levels_own` answers WHICH ride it is — the one
`open_ride_in_air` opened in the level's own sky — for that ride's whole
life, and it does not move at a crown: handing a ride to the player's keys
ends the level's PACE, never the ride's identity. The same flag gates the
arena's claim, and it is the flag the meet's own log names when it refuses a
record. CITED,
NOT KEPT: the reading this engine held until 2026-12-10 — that the ride a
crown called ends at that word and nothing else, so at IT
the meet still had to pop and land him — is refused for every ride by the
user's word ("Never end the ride at a balloon"). What survives it is the
on-foot half of the test above
(with its `GEN` word raised) and
`combat::tests::the_end_of_his_stage_asks_him_back_to_his_own_balloon`, the
cycle that walk-and-call, stand untouched; and a ride at a full bar still
leaves its balloon hanging, in the band as everywhere else, which under the
old read it did NOT (the band's balloon popped at a full bar — the same
defect with nothing spent). Pinned by
`combat::tests::a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`,
at the level's own band balloon with its two crowns told to the lion (x=12 760,
16 100), and at the picture by the probe quoted in `scripts/recipes/ran-01.sh`:
`--level ran-01 --steps 24000 --script` of the sky route's legs up to its
band, then `w3,d2,` then `w0.5,d0.5` five times — the descent to that balloon
is where the level's balloon picture stands (its picture box is
x=13 319…13 343, y=268…323, while a ride at the level's stated line y=252 is
100 px above it, so the fill needs a DOWN key, exactly as the word says). What
stays the window's: whether flying down to a health balloon between the
volcanoes and being carried on past it READS as the sky's own reward — and
that the boss stage holds him on foot only, which is what the same sitting
asked and this engine already answers (the set-down is the plate's, and while
the bird's stage runs no state of the sky answers his keys).

## Boxes and powers — what is authored, what is readable, and what is the book's

The question-mark boxes (`SURPRISE`, two: (680,450) and (1720,250)) are authored pickups on the original's own pick verb, met by the same picture-box test as fruit, tools and balloons — which is how
the one at (680,450) is met: it hangs 228 px over the ground, and he opens it falling past it.

WHAT A BOX GIVES IS AUTHORED ON THE BOX, AND HALF OF IT IS NOT READABLE. The roster writes property lines under each placement — `sample=19`, `effects=CCA`, `count=1` — and the class's property reader
(`LEO.EXE` `0x3e5e0`) reads exactly those four words into four fields: `sample`, `effects`, `count`, `div`, defaulting the last (absent or ≤ 0 becomes 1). The cooker carries the record verbatim as
`PlacedObject::power`; the two boxes come out `19/CCA/1/1` and `19/CAFG/1/1`. WHAT THE LETTERS MEAN IS NOT READABLE, SO THE POOL IS STILL THE BOOK'S: each pick takes one letter out of `effects=`
(`strlen × rand / 0x7fff`) and sends the player object `letter - 'A'`; that signal, id `0xb`, has exactly ONE sender in the whole EXE — this class — and the player's answer to it has not been traced.
Across the shipped rosters the letters used are A(54) C(51) F(14) G(14) E(9) H(1): six of them — and six is exactly what the game's instruction book lists: health restoration, an additional life,
invisibility, invincibility ("the predator's armor"), flight, inverted controls. Six counts is not a reading, so the engine draws from the book's list and carries the letters without believing them;
naming them is open RE work. What the census DOES show is a split: A and C stand in 43 of the 50 boxes, and a box carrying one of the other four letters carries one of those two as well — KADMAR.07's
single `H` box is the game's one exception, and `H` is the letter only KADMAR, the chapter the book says gives flight, ever writes (pinned by `powerups::tests::the_letters_the_boxes_carry_split_into_two_common_and_four_rare`).
THE CHARGES ARE AUTHORED TOO, AND THE SHIPPED NUMBERS ARE SMALL: over all 50 `SURPRISE` placements, `count=1` ×44, `count=2` ×5, `count=3` ×1. The five are the
`run1/2/3.mov` boxes of the RAN running level — also the game's only five writing `div=` (`3` ×4, `2` ×1), the book's "the same effect is shorter on the RAN level"; the three-pick box is `kad3.mov`
(KADMAR.07). Nothing authors more than three picks: a box is not a dispenser.

A LEVEL HONOURS ONLY WHAT ITS OWN ROSTER SUPPORTS (`power_effects`): flight belongs to a propeller the level has to place — `SMIGLO`, given by the shipped rosters to the KADMAR levels only, the book's
"this effect is only accessible in KADMAR I". ZARIA.01 places no prop, so its boxes change the lion: his health, on the balloon law (the same +32, the same refusal at full energy — so at full energy a
box is never a dud, it gives the other thing); one more of the lives the interface counts; invisibility; the predator's armor; or his controls turned round — unless the level has said which of those it refuses, which is the law below
("A LEVEL ASKS WHICH OF ITS OWN CHANGES ITS BOXES MAY HAND OVER"). THE THREE TIMED ONES ARE **ENGINE
NUMBERS**: the book's "approximately 7 seconds", since no readable word carries a duration — 840 steps of the world's clock. INVISIBILITY answers for animals only — their blows and bodies take
nothing, their thrown bodies too — while the water, a fall and a pit still take him, exactly as the book says; while it runs he is DRAWN as the book says, his outline and nothing else. THE ARMOR goes
both ways as the player confirmed: the animals never reach him, and his own body ends theirs — "defeats enemies just by touching them once" carries the animal's own authored life (the rhino's 60, the
bird's 40), so one touch does end it; the meet is the animal's own reach box against his body, the only touch this level's geometry has since solid bodies push each other apart, and the `ARMOR_TOUCH`
id is one hit per animal — "bosses may still require few hits" needs a class that says it is a boss, and no readable data does. TURNED CONTROLS reach the player's hands and nothing else: the effect is
applied ONCE, in `steer_input`, to the direction he steers with and the aim that comes with it — walk, facing and where a blow points go the other way — while a jump, a swing and a throw still go
where he pressed them, the tool key he holds stays held, and the up and down of the level's ladders and ropes are places, not directions, so untouched. **ENGINE LAW** in its extent: the book names the
effect and no readable word says what it covers. Ask for one effect by name with `--power health|life|invisibility|armor|inverted`, fix the draw order with `--seed`, start the level under one with
`--under` — what an effect DOES must be verifiable without finding a box first.

A LEVEL ASKS WHICH OF ITS OWN CHANGES ITS BOXES MAY HAND OVER (the user,
2026-12-10, at RAN.01: "in suprise question mark boxes shouldnt be
invisibility and reverse key direction in that level"). The six are cut
along WHAT THE PLAYER CAN SEE WORKING (`Effect::shows_itself`): the bar
moving, the life digits moving, the armor drawn on him and ending animals
at his touch — against invisibility, which takes his own picture away, and
turned controls, which change nothing on screen at all (the open work above
is exactly that: no anchor has ever been able to say how the original
showed them). `BOX_EFFECTS_ARE_VISIBLE` is the level's word; `1` is in
RAN.01's section of `config/levels.ron` and nowhere else, so its boxes
hand over health, a life and the armor, and every other level keeps the
book's list. CITED, NOT DROPPED, twice over: the level's five boxes DO say
what they hold — `effects=ACC`, `CEF`, `AAC`, `ACFG`, `CGG`, with `count=2`
and `div=3` on each, the game's only five writing `div=` — and those
letters stay unread, so it is the player's word that answers, not a
letter's; and the two effects are not removed from the game — they stay in
the engine, reachable by name at any level with `--power` and `--under`,
whose test-aid words are unchanged. Nothing is left with nothing to give:
three effects stand, and the sky's accepted route now draws health and a
life where it drew turned controls twice. Pinned by
`powerups::tests::a_level_that_asks_for_what_is_seen_keeps_the_rest_of_the_book_for_everyone_else`
(both sides: the cut, and the same boxes drawing the whole list at the
code's own 0) and by `tunables::tests::the_shipped_files_are_the_codes_own_numbers`
(that section, with that value, is authored and is the only one).

A BOX SPENDS WHAT IT WAS AUTHORED, AND POPS BEFORE IT PICKS AGAIN. The box carries the level's `count=` as picks and the pick verb's own cycle: `A_IDLE` answers the meet signal `K_GEN1` with `A_WAIT`,
and `A_WAIT` ends at the level's `time=350` and returns to `A_IDLE` — a box with a pick left is ready again 350 ms later, and one meet can never spend two. What the pop DRAWS is nothing of its own:
that state's single row is the pacing hold `0,100`, so the box holds its last picture. When the last charge is spent the box goes — what the original's `-1` in any object's energy field does.

THE PICK ANSWERS THE CROSSING, NOT THE TIME SPENT INSIDE IT (the user, 2026-12-07: "suprise boxes seems give rewards twice"). One meet is one ask: `SurpriseBox::arrives` raises the class's `K_GEN1` on the EDGE — his body coming INTO the picture's box — and asks nothing again while he stays in it. A balloon hanging over a box, or a lion pressed against one, takes ONE reward, not one per turn of the box's own cycle. The cycle above stands untouched — `A_IDLE → A_WAIT → A_IDLE` and its `time=350` still decide when a box with a pick left is ready again; what moved is only WHO raises the word, and the answer is the crossing. MEASURED at RAN.01: the sky flight crosses three of that level's five boxes and opens every one of them exactly once, where the same keys opened two of them twice (`scripts/golden/ran-01-sky.log`). Pinned by `entities::tests::a_box_picks_once_per_meet_and_not_once_per_pop`.

THE BOX THAT HAS GIVEN IS SPENT AND GOES (the user, 2026-12-08:
"question marks/suprise boxes should disappeard after collect"). The
exhaustion path above is the whole of it — a box at no picks ends its turn
and is taken out when its pop's rows have run, saying `the question-mark
box at (x,y) is spent and goes` — and what moved is that the SIXTEENTH
word's boxes were never at no picks: every `SURPRISE` placement in RAN.01
authors `count=2`, so a box crossed once still had a pick left and turned
again forever. `entities::SurpriseBox::spend` empties the box on the pick
that was asked of it. CITED, NOT DROPPED: that `count=2` — it is still
read, still said in the load log as that box's capacity, and the class's
leaf in `LEO.EXE` writes no state for a second or third meet (the word
`0x3e742: movl $-1,[obj+0xad]` is the record saying a box stops being in
use when it has answered); playability's standing order decides that a
crossed box is not scenery the player has already paid for, and the record
is named in the code. MEASURED on the same route: the three boxes it
crosses are gone by the time the ride reaches the arena.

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
stays undrawn. What that rule used to leave out is the crown, and it no longer does — the crown has its role, `hud_crown`, and its ask is a word the level writes (§the crown below). What a belt DOES once found is unchanged by this, and so is the fruit count's own condition — it draws when the slot holds a fruit, exactly as ZARIA.01's has all along, which is why the
report's second half ("seems not show coconuts") is the same missing part, not a second law. Pinned by `the_belt_of_the_level_that_names_its_digits_differently_draws_the_same_numbers`: ZARIA.02's
belt is loaded from its own manifest and must draw the same 9 interface items ZARIA.01's does — on the unfixed tree it fails `left: 0, right: 1`. The picture itself is not pinned as a golden: the
`--shot` anchors are rest-frame shots and the belt is drawn only in play, which is why every anchor hash held across this fix. **ENGINE LAW**: nine is the most the counter holds (`MAX_LIVES`), and a box offering a tenth life refuses it exactly as it refuses a
balloon at full energy — `draw.give` moves down the level's own roster and the box hands over something else instead of wasting itself. ZARIA.01 cannot reach the ceiling: its boxes write
`power.count=1,1` (`--easy` doubles them to `2,2`) and the level starts the lion at 5 lives, so the most this level can add is four, landing on nine exactly. The cap is on the counter, not the reward:
spending a life opens the offer again. NOT YET HERE, as open work: flight (needs the `SMIGLO` prop and a KADMAR level), any screen mark for turned controls (nothing readable says how the original
showed them, and this engine changes no picture for them), and what the six letters really are — the only thing between this engine's book-authored pool and the per-box pool the levels actually wrote.

THE ROLES ARE READ FROM THE BELT'S PLACEMENT, NOT FROM A LIST OF NAMES (2026-12-07, the RAN.01 film reading, docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q7). The 2026-12-05 seam named the roles but
asked them by a list of the two spellings ZARIA happens to use, and the twelve belts this repository has cooked spell the same parts eleven other ways. Measured across those twelve manifests: the energy
head is `energia` eight times, `glowa`/`glowa1` (Polish "head", LONA.05 and KADMAR.07) and `gotowe` once (RAN.01) — and in every one of the twelve it is the belt's leftmost part on its bottom row
(x=3..10, y=152..165), while the only other parts a belt places, its crown pictures, stand at y=30..55. The digit strips are `cyfry_d` seven times, plus `cyfryd`, `litt`, `lit` (RAN.01), `litm` once as a
LIVES strip and `litmm` once as a fruit strip (KADMAR.07 spells them that way round) — which counter a strip counts is its PLACE, left or right of the screen's middle, the same reading the cook already
applies (`ll_cook::pipeline::digit_kind`, §"The interface digits are one font" in docs/asset-pipeline.md). So `present::hud_sprites` now finds the head as the leftmost non-digit part of the bottom row and
each counter as the digit-family strip on its own side. WHAT THIS LEAVES ASKED BY NAME, ON PURPOSE: the fruit bowl's panel and the tool slot are authored at exactly the same place (285,165), so no
placement tells them apart and they keep their own names — LONA.05's `kula` and KARA.07's `igwiaz` variants wait for the level that lists them. The evidence that this was a real hole is the game's own:
both recordings of RAN.01 draw a lion's head and a red lives digit at the bottom-left of that level, at the places its own `belka1.des` gives them, and RAN.01's belt lays those two parts at (3,165) and
(40,175) — the same places and roles ZARIA.02's gives its `energia` and `litt`. The head drawn there is RAN's own `GOTOWE.SEQ` art: the meter is the level's part and only the digit GLYPHS are the game's
one font. Pinned by `every_belt_spelling_draws_its_head_and_its_lives_number` (three bundles, three spellings; on the tree with the name lists it fails at RAN.01's head line). As before, no `--shot` anchor
moves: the belt is drawn only in play.

THE HEAD SHOWS THE HEALTH THE RUN IS ACTUALLY LOSING — AND SINCE 2026-12-11 THERE IS ONE OF IT (the user, 2026-12-07: "taking damage seems not works or hud lion head to show health not works"). The head's fill has always been a ratio; what was wrong is WHICH ledger it asked. `Lion::health_at_stake` is the one decider and `present::HudReading` carries the number AND the full it is a share of, so the belt draws the health that is being spent rather than the one sitting untouched underneath it. The complaint was not imaginary and neither was the damage: on RAN.01 every cloud is paint and every `dngani_dym` carries `damage=0`, so the flight's real costs are the flock's authored 20s and 15s and the volcano pictures' 33s — and every one of them was being paid out of a pool the interface did not show. Measured with the picture asked directly: `--tune ride_shell_energy=40` against the same run at a full shell moves 4 630 pixels of the bottom-left corner, where before the two pictures were identical. THAT SECOND POOL IS WHAT THE WORD OF 2026-12-11 ENDED — "balloon shell and lion shouldnt have separated hp" (docs/engine-conventions.md §THE HIT SURFACE OF THE RIDE IS THE WHOLE BALLOON WITH THE LION UNDER IT) — so `health_at_stake` now answers one pair, his energy against the full his level states, standing or riding, and the numbers that paragraph priced itself on — RAN's `ride_shell_energy: 1357`, the 2 400 and 1 000 one balloon was worth, the 1.47% step the head never showed — are cited at docs/JOURNAL.md and gone from `config/levels.ron`. What the pin asks now is that same complaint, one ledger narrower: the number the belt is given walks down with a blow landed on the balloon, against one full, aboard exactly as on foot. Pinned by `lion::tests::the_meter_is_shown_the_health_the_run_is_actually_losing`.

THE BELT'S TWO COUNTERS ARE DRAWN IN ONE FONT (2026-12-06, the user, at the belt that had just started working: "hud in zaria 1 have other font of lives and coconut counter that zaria 2, zaria 2 should have
like zaria 1"; asked how far to carry it, "every level, one rule"). The role law above made ZARIA.02 show its numbers; it drew them in another typeface, because the records hold no one typeface and their names
mean nothing: seven names spell the two counters across twelve level blocks — `CYFRYD.SEQ` once at 130×29, `CYFRY_D.SEQ` eight times at 120×21, and `LITT`/`LIT`/`LITM`/`LITMM` ("little" in Polish) in four more —
the same name carries different bytes in every block that uses it (seven `CYFRY_M.SEQ` records, seven payloads), and one name is not even drawn at one size (`LITM.SEQ` is 80×11 in ZARIA.02's and ENA.03's blocks
and 140×23 in KADMAR.07's). Twenty-two records for the two counters every player reads as one interface; the census is pinned by `ll_cook/tests/digit_font_census.rs`. The interface is two counters, not a level's. **THE LAW LIVES IN THE COOK, NOT THE DRAWING**
(`ll_cook::pipeline::{INTERFACE_DIGITS, digit_kind, CANONICAL_BELT_FONT}`, §"The interface digits are one font" in docs/asset-pipeline.md): every level's digits are baked from the reference block's records — ZARIA.01's, the belt the user named — and every other belt part whose art the level's own block carries keeps that record's art, including the meter, the tool slot, the fruit bowl and the level's own crown. A part its block does NOT carry is a hole in the interface, not a hole in the level, and the game's one record answers it (`icon_art`, the same order with the level's block asked first; extended 2026-12-06 by the RAN.01 census answer 3 — that level's `belka1.des` lays out six parts while its block carries three, so its coconut meter is drawn from the one `IKOKO.SEQ` five blocks share and its second crown from the first `CROWN.SEQ` the container's own order reaches, ENA2's, while its own `KORONA.SEQ` keeps its own authored place). Which digits a part draws is read from its OWN PLACE, not its name:
the lives stand at the left end of the authored belt (x=40..50) and the fruit count at the right (x=285..291), and the words cross over — KADMAR.07 spells its LIVES strip `LITM` and its fruit strip `LITMM`.
WHAT THIS OVERRIDES, CITED: 23 belt lines across 11 bundles ask for digits their own block carries at another size — and ZARIA.01's two lines, which ask for the reference records themselves, are the only ones still drawing their own level's art. The cook says which it took, at
`info`, one line per part ("ZARIA.02's belt names litt.seq — the interface digits are one font, taking CYFRYD.SEQ from ZARIA.01"), never quietly. What does NOT move is the level's: the sheet keeps the name its belt line wrote, so `hud_litt` and
`hud_litmm` are still what the role law above asks and this engine's code is untouched; every part still stands at its authored x,y; and every sheet is still baked through the level's own palette, so a level
draws the one font in its own colours — that last half is the part the readability law of 2026-12-15 took back, below. Measured on 2026-12-06 over the staged tree: 25 digit sheets in 12 bundles, all the same 130×29 lives geometry and the same 102×15 fruit geometry, alpha identical,
colours the level's. Pinned by `pipeline::tests::the_digit_rule_reads_the_family_in_the_name_and_the_counter_in_the_place`, `pipeline::tests::the_digits_answer_from_the_reference_block_whatever_the_level_names`,
and `cook_belt::every_belt_draws_the_one_digit_font`; the ZARIA.02 case byte-for-byte, with its placements, is `cook_belt::zaria_02_belt_digits_are_zaria_01s_picture_and_keeps_its_own_layout`. The picture is still
not a golden — the `--shot` anchors are rest-frame shots and the belt draws only in play — so what proves it here is the geometry, and what proves the play is the window.

THE COUNTERS ARE ONE COLOUR WHERE A LEVEL'S OWN WOULD BURRY THEM (2026-12-14, the owner, at a picture of ENA.03's lives number: "number of lifes on hud have wrong color should be whole red — that
asset seems bugged, use same as in ZARIA's"). The font law left the palette the level's; at ENA.03 that palette paints the number in the colours of the water the level IS — measured at the cooked
bundle, WCAG 1.19 against its own planes with 80% of them under 1.5:1 and nothing further than ΔE 18.4, and 1.34:1 with 86% of the box under 1.5:1 at the game's own window. **THE LAW IS A MEASUREMENT,
NOT A LEVEL NAME** (`ll_cook::interface_colour`, §"The interface digits are one colour, where a level's own would bury them" in docs/asset-pipeline.md, where the eleven-bundle census and both bars are
stated): the cook counts the colours its own `tlo=` planes stand while it bakes them, and when a digit strip's ink is that picture on BOTH axes — luminance (WCAG 2.1) and perceptual distance (CIE76 ΔE) —
the same indices are coloured with the reference block's palette. The distance axis is what keeps the owner's model standing: ZARIA.01's red digits are only 2.92:1 against ZARIA.01's own green and sit ΔE
103 away, so a luminance-only rule would have repainted the interface he named as the answer. Both counters are in the law — ENA.03's `cyfry_d` and its borrowed `litm` (a `CYFRY_M.SEQ` strip, as every
level's) come out byte-identical to ZARIA.01's — and nothing else on the belt is: the head, the meter, the slot, the bowl and the level's own crown keep their own art in their own level's colours, and
RAN.01 (10.34:1), ZARIA.01 and ZARIA.02 (ΔE 103) are byte-for-byte what this repository already carries. Pinned end to end by
`interface_digits_colour::the_digits_a_levels_own_palette_would_bury_are_drawn_in_the_reference_colours` and, for the measure itself, by `interface_colour`'s tests.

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
(`music/death.mod` — one play of the chapter's own tune: ZARIA's 14.8 s, RAN's 7 s, and which one that is is the chapter table in [audio.md](audio.md)), and a cut stopping mid-tune reads as a picture cut off: the deflation is held to the length of ONE PLAY of that tune by REPEATING the state's own tail loop until the tune ends — 149 rows
over ~14.8 s — every row still the authored 400 units, one pace from the cut's first row to its last (`stretch_deflation`). THE LAST TURN IS CUT WHERE THE TUNE ENDS: whole turns ran the cut 15.1 s against the
file's 14.8 s, and this tune STANDS — looping at frame 0, like every tune here — so the jingle started again under its own picture (the user, 2026-12-10: "death animation have wrong sound"). A script that writes
no loop of its own is held on its LAST picture, the hold its own record already writes (RAN.01's `[A_DEAD]`: 63 rows of 250 and a last of 1 220), so its cut and its jingle end together the same way.
THE ASK IS IN MILLISECONDS, NOT IN ROWS (`deflation_was_held`): a loop-repeating state gains rows and a no-loop state gains one row's LENGTH and no row, and asked by row count the second of those was never
applied — measured the same day as the paragraph above, RAN.01's cut ran "64 rows in 4.2 s" while its tune ran on for 7 s. Held, it reads "64 rows over 7.7 s" and the jingle ends with the picture
(`the_hold_is_applied_whether_it_adds_rows_or_adds_length_to_one_row`).
THE CUT'S LENGTH comes from repeating its own loop, never from holding rows:
settling the second half on the tune's tone grid was built, measured and REJECTED — the tune strikes a grid 720 ms between tones and its settled loop really is two poses (his back up at frames 24, 28,
32 of `death`, each a third taller than the streaks round them), but a tone every 720 ms over a four-row loop is a row every 360 ms against the 100 ms the first half runs at — a visible switch into
slow motion half way through. The tune keeps its length and the animation its pace; they meet at the cut's ENDING.

THE SECOND HALF OF THE CUT TRAVELS: frames 20…30 of `death` are streaks — his head at the RIGHT edge of the box, fur streamed left — drawn to go somewhere. The puffing half keeps the centre the
original framed it by; the deflated half is carried right at `DEFLATION_CARRY_VIEW_PER_S`, a share of the PICTURE per SECOND of its own animation — not of the cut's length (that belongs to the tune,
and a travel measured against it crawls), not from the moment the life was spent (that puts a jump on screen), not per row (a deflated row is no longer one length; a travel counted in rows would speed
up and slow down with the tune's beat). The carry starts AT the first deflated row, `DEFLATION_STREAK_FRAME`, where the cooked box stops being a body (42 px tall) and becomes a streak (13 px); its
limit `DEFLATION_CARRY_VIEW` is reached with the longest cut this level has. Measured off the frames: his centre holds 316 px as the air goes out, then walks 369, 422, 465, 556, 622 through the
deflated half, past the right edge of a 640 px picture, at one speed whatever length the tune gave the cut. During the cut the level's tune and standing water are off the mix and nothing else plays;
when it ends the tune returns only because the player has it on, and every spent life plays the SAME tune, once, over the SAME 149 rows — the holding always starts from the state's own rows. A measured run
budgets the cut: step and script clocks keep moving while it plays, so a scenario crossing the pit again must budget one cut per crossing — four falls from (300,650) answer "the lion is down out of
the level: 4 lives left" down to "1", and the world comes back with him at (300,650), energy whole.

THE NEW LIFE STANDS AT THE MARKED SPOT, AND THE PICTURE STANDS THERE WITH HIM (the user, 2026-12-11: "after death lion can respawn not in baloon, it happens when
die in erupting vulcano segment after boss fight, backing to checkpoint in place where was boss fight cousing respawn without baloon"). "The last spot he marked" is a
PLACE, not a direction: the next life stands at that x,y, runs its cut there, and is met there by whatever that place asks — the crown's own chain on RAN.01's arena
plate, the level's own bird starting his stage again on it. What went wrong in its level's volcano band is not the life law but the picture: that band's view is told to
give no ground back and owes its body a west face, and that face answered the new life too, at the frame its cut ended, and carried it back to the place it had died
in — 1 215 px east of its own mark, on foot in the lava, its balloon parked where it had fallen. So the engine says, when it puts a body at a mark of the level's
choosing, that the view owes that place (`Lion::respawn` → `Lion::view_is_owed`, spent by the frame loop's camera block with the same hard cut every teleport uses).
Nothing about the cost, the mark or the cut changes: one life, one spot, one cut. (The view's law with its measurements: [Engine conventions](engine-conventions.md)
§THE PLACE THE LEVEL NAMED IS WHERE ITS VIEW STANDS, and [Rendering and camera](rendering-and-camera.md); pinned at the level by its `ran-01-respawn` anchor — a life
spent at the columns east of the arena's crown answered by `the turned crown asks his own record: A_MA_KORONE puts it on and calls the balloon on his right` and `the
inflation runs out and he is aboard`, where before that fix nothing answered it at all.)

THE CROWN THE LEVEL ASKS FOR STANDS ON THE SCREEN, AND THE PART IT JUST WON FLASHES (2026-12-05, the user at ZARIA.02's ending: "after defeat crocodile should appears crown on the screen with first
recovered part before start animation", and the same hour: "crown should sow in center part of screen, and restored crown part should blinking"). Two halves, and neither is this engine's invention.
WHERE — AND WHERE NOT: ZARIA.02's `belka.des` lays `crown.seq` out at (85,55) and writes the switch `crown=on` beside it — a belt part the cook already carried and named and nothing drew. **THE
PLACE THE RECORD GIVES IT IS NOT WHERE IT STANDS, AND THAT IS AN OVERRIDE, NAMED HERE.** A belt is a strip hugged to the screen's bottom corners — every part keeps its authored distance from the
bottom edge and the near side, which is what makes it a belt at any window size — so (85,55) of the 320×200 canvas is a lower-left place, and the first answer drew it there. The user asked twice
("crown should sow in center part of screen", then at the picture: "crown after kill crocodile should appears in the center of screen not in the left down corner"), so the crown stands at the middle of
the view. What stays the record's is the role (`hud_crown`), the art, the part and the moment; what the ask owns is the place, and the place alone: it is drawn at the canvas' own share
(`view_width / 320`), the size the art holds in the records' canvas, and not at the belt's `hud_scale` share — this is one picture about the whole level, not a widget of the belt (§the belt's share, and
`a_launch_hud_scale_scales_the_belt`, are untouched). WHICH PART, WHEN: the level's own word, on the level's own rows. Its CROCODIL.MOV writes `GEN AC_SHOW_CROWN`
on the FIRST row of its `[A_DEAD]` and `GEN AC_XCHG_LEVEL` on its last, so the crown goes up with its first part BEFORE the dying art has run a row and the level ends after it — the order the report
asked for is the order the record writes. Each such word raises `World::crown_parts` by one — and since 2026-12-08 one other thing raises it: the END of the stage a bird whose own leaf writes one, his
leaving states carrying him out of the picture, which pays the part to the crown that stands in his arena (§THE ARENA'S CROWN STANDS FROM THE FIRST FRAME, AND HIS STAGE'S END PAYS IT, below — the only way this show is ever asked on RAN.01, whose records write no `AC_SHOW_CROWN`
anywhere). WHAT: the art's own two frames, frame 1 the crown with a jewel set in it and frame 0 the crown with nothing
set in it, so the first recovered part really is the first picture, and a count past the frames the sheet holds draws its last — the art is the ceiling and no crown art is added. THE FLASH is the two
frames alternating at `present::CROWN_BLINK_TICKS` — 24 steps, four of the engine's own 50 ms iterations, so 0.2 s with the part and 0.2 s without. It is
**ENGINE LAW** in that number and in nothing else: `crown.seq` carries no rows, so no readable word gives this part a pace, and the only blink clock this engine owns is the hurt body's 50 ms beat —
whole, which reads as damage, so the part takes four of them. A level
whose belt places no crown part draws none whatever its records ask — ZARIA.01's belt names none. AND THE SHOW ENDS (the user,
2026-12-08, at the cooked `hud/korona.png` itself: "should dissapear after while, now not disapearing"): the crown at the middle of the view is the picture of a part JUST won, not a banner the run
carries. It stands for `present::CROWN_SHOW_TICKS` — six whole cycles of the blink above, 144 steps of the fixed beat, 2.4 s, long enough to read the part set and see it flash twice — from the step the
part was won at, and after that nothing draws it under either frame at either place, and no counter crown stands in its place: the belt places none and this engine adds none. The step is the win's own
(`World::crown_won_at`, raised at the same moment as the count by both places a part is won — a level's own `AC_SHOW_CROWN` row and a stage's end alike), so no reader has to be told twice and no second
pass over the same stage re-arms the show. No record states a length: `crown.seq` is two pictures and carries no rows, so this length is the engine's and it is one length for every ask. Pinned by `the_crocodile_s_death_asks_its_words_at_their_own_rows` for the word and its rows, and by
`the_crown_a_level_word_wins_stands_in_the_middle_and_blinks` for the picture, which asks all four states: no part won (nothing under any name, at no place), one part won (the crown with its jewel, at
the view's centre), that place is NOT the belt's (85,55) — read back through the belt's own placement math and named in the failure message — and half a flash cycle on (the same place and size, the
crown without it, never both frames at once) — and the show's own end: the last step it stands, the first step it is gone under either frame at either place, and a later part standing from its own step
for the same length and ending the same way.

A SCEPTER KEPT BUYS ONE MORE TRY, AND THE GAME ASKS ABOUT IT IN ITS OWN WORDS (2026-12-05, the user at ZARIA.02: "berlo should be collectable, it give additional chance when lion lost all lifes,
after that should appears green titles with continuation ask, amount of berlo and option yes or no (similar behavior like esc button but)… if player press yes should start level again with 5 lives and
lost berlo"). The record it overrides is a reading, not a line: `BERLO` at (1920,190) was census'd as decor on the strength of a measured answer in docs/research/lew-leon-internet.md, and that
citation is what this replaces — the item is now `ItemKind::Berlo`, a pickup at its authored place, held as a count on the run, and never an item in the equipment slot (its art is a scepter on the
ground, not a thing to hold: `the_scepter_a_level_places_is_a_pickable_and_never_a_slot`). Nothing else about the run changes while it is carried — the ask comes only when the counted lives reach zero,
and a run that kept none ends exactly as it always did: at zero the count stops, says so in the log, and hands the run to the map.

THE ASK IS THE SCREENS BUNDLE'S OWN `kontyn` RECORD, not a screen this engine wrote. The record names its title, its two options (`tak` and `nie`, spelled `ctak`/`cnie` by the bundle because they are
that screen's) and an `x` mark; the count the ask shows is composed in — the run's kept number drawn through the bundle's own `numbers` strip, at the mark's right edge, because the mark is where the
record says a number goes and the strip is the only digits the bundle carries. The green the report describes is that art's green: the ask is composed by `level_screens::continue_pages` from the same
`ContinueAsk` read once per process (the game's ask, not a level's — never re-parsed, never re-uploaded) exactly as the map's pictures are. WHO ANSWERS IS THE RECORD'S OWN, and it keys its words: `kontyn`
writes `key=84,1`/`key=116,1` on its `ctak` (T, t) and `key=78,0`/`key=110,0`/`key=27,0` on its `cnie` (N, n, Escape), so the word answers wherever a stand is — the same answering table the quit ask
(`QuitAsk`) uses, because that screen spells its words the same way. A word can also be STOOD and then answered: the left/right actions walk the choice and the confirm action (Space, Enter) answers the
stood word, and a click answers the word the pointer stands on — the map's walk and hold law, which is what this engine brings, since the record names no walk key. NIE, or Escape, or a run with no
berlo, goes to the map, exactly as a run that kept none always did. A measured run is never asked (§the determinism law in docs/testing-and-harness.md). Pinned by
`the_continuation_ask_stands_where_its_record_puts_it`, `the_continuation_ask_shows_the_kept_count_where_its_own_art_places_it`,
`a_run_that_kept_a_scepter_is_asked_and_may_go_on` and `a_run_that_answers_its_ask_on_nie_goes_to_the_map`.

TAK SPENDS ONE SCEPTER AND PUTS THE LION BACK AT THE SPOT THE LEVEL MARKED, ON THE LEVEL'S STARTING LIVES — it does not begin the level again. Asked first as "if player press yes should start level
again with 5 lives and lost berlo" and re-asked at the picture the same day — **"after chose yes to continue on use buawa lion should back to last checkpoint with 5 lives"** — and that second ask is
the one that stands; the first's "at its beginning" is superseded, and this is the record of it. The return is the one a spent life already makes: `world.checkpoint` is the spot the last crown marked
(§Crowns and checkpoints, below) and `lose_a_life` stands a body there with its energy back — `flow::continue_the_run` is that return with the two things the bought chance owns and nothing else: the count
the interface holds goes to `tunables.start_lives` (five on ZARIA.02 — the level's own number, the same number every other beginning stands on, not a word this engine chose) and **no life is paid for
the return**. The level is not restarted, which is the half that matters for the map: what the run already did — the crocodile beaten, the plant grown, the fruit taken, the crown part won — stays done,
because the chance buys a chance to go ON, not a replay. The ask is taken down as every screen here is taken down: the level plays on exactly where it stopped, its tune still playing. A run whose world
holds no lion has nowhere to stand up again, and its answer is the map, exactly as a NIE is. Pinned by `a_run_that_kept_a_scepter_is_asked_and_may_go_on`, which sets a marked spot away from the
spawn, stands the lion elsewhere with his energy spent, wins a crown part and takes a fruit, and then asks for TAK: he is at the marked spot, on five lives, energy whole, the crown part and the taken
fruit still as the run left them.

THE COUNT IS THE RUN'S, AND IT GOES ON TO THE NEXT LEVEL (asked 2026-12-05, in the same breath: **"bulawa should be passed to next levels"**). The scepter count sits on `World::berlo` but its scope is
a run, not a chapter: what a chapter's ending held is what the chapter after it begins with, by the same one rule the lives already followed (docs/roadmap/v0.2.md, "The lives CARRY") — the map's memory (`menu::Progress`)
writes both numbers at the one ending edge (`level_chain_on`) and reads both back at the one level-beginning edge (`map_memory::carried_into`, into `world::Carry`), so the chain in this process and a
later process off the map answer alike. `menu::kept_for` is the answer's other half, and unlike `menu::carry_for` it returns a plain number and not an option: no level's records and no launch word name
a starting scepter — a chance is only ever something the lion picks up — so a chapter with no finished predecessor begins with none, and `world::apply_carry` is the one place a count enters a world.
What the two numbers share does not stop at the shape: while the unlock-all word stands, no chapter hands anything on and no ending writes a number, so the values an earlier run kept stand untouched
under the word and come back when it comes down. A picked-up scepter is therefore worth more than one chapter: the count adds up across the walk, and the levels' own `BERLO` placements stand again when
their runs do. Pinned by `the_scepters_an_ending_left_start_the_next_chapter` (one shape, both numbers, and the two answering independently — an ending on no lives still hands the chance on),
`the_unlock_all_word_carries_no_lives_and_keeps_the_saved_ones` and `the_maps_memory_returns_to_the_next_process`, which carries a real ZARIA.01 ending through a real file into what the next chapter
begins on.

## Crowns and checkpoints — one turn, one spot, one law

The crown (`KORONA`, one: (1510,620), in the leaves above the path at the rock's foot): its own record is the whole law. `A_IDLE` is ONE frame held behind `K_NEVER`, and its only transition is
`A_TWIST` on `K_GEN1`, the meet signal the cook's own field docs spell "contact with the lion" — the same condition the reference build grounds on BALONIK, DRABINKA, KATAPULT and KORONA. `A_TWIST` is
31 rows of 200 ms at the row clock every other time-fed object state rides (`TIME_FEED_SCALE`), and it writes NO gate and NO transition of its own: reached, the crown turns, and keeps turning, one
turn per 1.55 s, for as long as the level runs (and it is that 1.55 s the question-mark boxes ride). Its `A_DEAD` names NO frame at all: the crown is never taken. Its rest state is gated, so the
set-piece machine must not own it — one owner per placement, or the placement holds the crown on its rest frame while a separate animator runs the rows unseen.

**ENGINE LAW**: what it marks is a CHECKPOINT. The touch writes the crown's spot into the game's respawn point, and a life spent — at zero energy or in the pit, one law (`lose_a_life`) — starts there
instead of the level's start. The level put the crown where reaching it costs a hop: walking past it never touches it — its picture is above his head.

ONE MEET SIGNAL, ASKED OF EVERY RECORD THAT LISTENS TO IT (2026-12-06, RAN.01, its census answer 6). The `K_GEN1` ring above belongs to the meet, not to the crown: the ask goes out to every record that
answers that signal. ZARIA's lions answer nothing and their crowns stay exactly the checkpoints above — the belt's `crown=on` switch, `crown_parts` and `AC_SHOW_CROWN` remain the engine's checkpoint
reading, asked by that switch, and `A_TWIST` at the meet remains the turn. RAN.01's lion answers from his stand: `LEW.RAN` writes `A_MA_KORONE(1)=K_GEN1` on every one of his on-foot states, so the same
touch puts the turned crown ON him and, from inside that state, calls the balloon his own record placed (`lew=` naming `lewran.des`) — in that level a crown is its progress token, and calling the
balloon is all it does for him beyond the checkpoint (`Lion::call_balloon`, `combat::answer_the_crowns`, and the accepted route `ran-01-ride`, with `lion::tests::the_ride_runs_the_chain_his_own_states_author`
running the chain from its own records). Two answers to one signal, no branch anywhere on which level is loaded — the ZARIA goldens and both ZARIA recipes are byte-identical through it. And the ask is
not a moment: a lion who meets the crown in the air, where NO state of his answers `K_GEN1`, is not refused — the ask stands while the meet stands, and the chain opens the first tick a ground state can
take it, because walking away from a crown he touched mid-hop is not a lost ride.

THE ARENA'S CROWN STANDS FROM THE FIRST FRAME, AND HIS STAGE'S END PAYS IT (the same sitting, 2026-12-08, RAN.01). The `KORONA` the level places at the middle of its volcano band — (14 520,300), 280 px west of its own bird — is in its level the way every other crown is: drawn, met, a checkpoint, from the first frame ("checkpoint crown shouldnt appears at the end of fight should be on beginig"). CITED, NOT DROPPED: the earlier reading of the eleventh word ("after a while, it should stop, and a crown animation should appear") held it out of the level with `world.hidden_objects` until its bird's stage ended — which made the level's own checkpoint unreachable for the whole fight it is the checkpoint FOR, and the thirteenth word's set-down a few dozen px west of it. The pairing still says which stage a crown belongs to (`entities::level_crowns` → `Crown::waits_for`), and since this word it names two things: **the ride is set down at that crown's own x** (§THE ARENA IS THE PLATE…, docs/engine-conventions.md — "before boss fight lion should land exacly in place where is crown check point"), and **the stage's END restores a part of the level's crown** — the bird in his own `A_ODLOT` leaving rows, after the player has taken his bodies for `boss_fight_seconds` ("when boss fly out should appears crown but hud element, it should appears after boss fight", the level's own cooked `hud/korona.png` pasted; "boss fight mehanic is simpy, lion must avoids bombs by some time and boss fly out"). That is the picture the fourteenth word asked for at this crown's own picture, and it is the picture this game already draws for a won part: §THE CROWN THE LEVEL ASKS FOR STANDS ON THE SCREEN below stands the belt part at the middle of the view, blinks what was just won, and puts the picture away after `present::CROWN_SHOW_TICKS` — the show of a part won, not a banner the run carries (the thirty-third word, at that same cooked picture: "should dissapear after while, now not disapearing"). What stays is the count. Nothing on this level gives a part any other way; the sky checkpoint 1 760 px west and every crown of every other level restore nothing, and their levels' own words stay the only ask (ZARIA.02's crocodile writes `AC_SHOW_CROWN` on the first row of its `[A_DEAD]`). While the stage waits or runs the meet asks no balloon — the fight holds the ground, and the chain opened at the set-down would carry him off the plate before his bird ever rose; from the stage's end that SAME meet is the level's own ask again — the meet, not a memory of one, which is why an accepted route walks him back INTO the crown's picture before its stage ends — and it opens the walk to his balloon and the track on ("lion should go back to baloon and continue track"). A run that did not load the bird at all (`--no-creatures`) has no stage and pays nothing; the crown stands as the plain checkpoint it is. Pinned by `entities::tests::the_crown_in_the_arena_of_the_levels_own_bird_stages_his_prize`, `combat::tests::the_stage_of_the_levels_own_bird_pays_the_part_the_interface_shows` and `combat::tests::the_crown_a_stage_waits_on_marks_its_spot_and_pays_nothing`, and carried by the two RAN.01 routes that end the stage.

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

THE ORDER IS ONE SENTENCE: A LEVEL'S END IS WHAT ITS STATES, THEN ITS REGIONS, THEN ITS EDGE WRITE (2026-12-06, RAN.01). RAN.01 names no ending state and no `AC_XCHG_LEVEL` anywhere in its block, and
its `regions:` list is empty (measured state by state; `level_build::states_its_own_end` reads exactly those two shapes, and `which_levels_state_an_end_of_their_own_is_what_their_records_write` holds the
answer over the shipped bundles). What its records DO state is where its world ends: `ran.blk`'s last face at x=28880 and the level's own rectangle, which the cook carries as the bundle's `world_size` (the
extent became its geometry the same day, Step 1). So reaching that face — the body band meets the width the level itself states, and `step_move` clamps a walking lion to exactly that face — IS this
level's word that it is over. It raises the SAME door the animal's word raises (`World::level_change_asked`), asks the level's own `level_end` film (`films: [(name: "ran", role: "level_end")]`, the role
ZARIA.01's `zaria1.is` carries), and adds no new state and no per-level branch: `answer_the_levels_endings` stays the one place that asks whether a level is over, and its edge clause answers only behind a
`states_its_own_end` of `false`, read once at load. That gate is what keeps the accepted levels ending as their acceptance pinned them; `the_far_face_ends_only_the_level_whose_records_state_no_end` asks the
three answers on the real bundles — RAN.01's face ends it, one pixel short of that face ends nothing, and ZARIA.01's face ends nothing either, because its lion's `A_ODLOT` rows state its end. The order is
not decoration: where a level names an end, its edge never gets to answer twice.

THE THIRD SHAPE IS THE LIONS OWN TABLE, AND THE MOUNT RIDE IS THE WALK TO IT (2026-12-12, ENA.03, the v0.4 orders C6). ENA.03 states no `A_ODLOT`, places no `AC_XCHG_LEVEL` word, and names no ending
region — but its lion writes the change himself: `[A_FINISH_LEVEL]`, 21 rows summing 5 000 ms with `F=0,0 G=0,0` on every one of them, whose single exit is `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT`. Since answer 7
puts STATES first, `states_its_own_end` now reads that table too (measured over the staged bundles: his is the only such table, and the answer-7 census had measured RAN.01's empty of the word — the re-run
agrees), which is exactly why a marked end is the ONE end the ride walks to — not nothing, the ride runs to it. The walk to the end is the mount ride: the drive carries him east, the map
scrolling under him, to the region the level stands at its own corridor mouth — `MountRide::corridor_face`, the east face of the level's `ZONE` regions that stand east of the meet and beyond the meet's
reach (ENA.03 places one, (5 170,0,5 300,1000), so the ride ends at the clamp x=5 268 a body half short of 5 300); a level that places no such region keeps its `world_size` face — never chosen here (the owner at his window on
2026-12-16, his hand drawn across the picture from the meet: the ride ends at the end of that line, close after the reins are used; CITED AS REPLACED, the two readings of that same day in order — the level's own edge at
x=7 468, some twenty seconds of riding, and before it, from 2026-12-13, the nearer thing the level stood east of its mount, its chain-hung box at (6 515,160), `ride::MountRide::arrival` cited as replaced, read from the placement and the recording he named, `OvbbJTmp79I`, whose frames ride the corridor) — and there the ride hands him to his stated rows (`ride::step_mount` → `Lion::step_finish`): the finish plays its
own art at its own clock — pure-art rows, so the art clock IS the state clock (600 ticks), the getting-on frames run once with the mount standing its ground at the meet and only the compact seated cycle loops (`LevelFinish::ride_cycle_start`, `Lion::still_boarding_the_mount`, `Lion::boarded_at`, the sit and the move kept apart at the owner's word of 2026-12-16), every row of that sheet drawn at ONE horizontal registration
(`LevelFinish::pair_registration` — the recorded origins of those 21 cells run from +48 px to −11 and back to +50, placed for a screen sequence and not for a body, so row by row the animal stood up to 50 px off the body the physics drives), then the changes nine 4 ms rows (4 ticks), and its last frame holds with the word said while the flow that already
ends levels takes the run — the SAME door, `level_change_asked`, the same `level_end` film and chain. What closes the ride is the mark the level stands at its own corridor mouth. The pair is turned to face the way it is going — its `0021`/`0022` cells are authored left-facing and drawn by his facing (`Lion::running_his_levels_end_on`). CITED: the nearer box at (6 515,160) was the arrival from 2026-12-13 until a 2026-12-16 word; that word's own successor, the same day, left the box east of the ride's end entirely. A level whose lion writes no such pair still rides — to its own mark if it places one, to the world's own clamp if not. `only_enas_lion_states_the_end_his_own_rows_walk`, `the_finish_walk_is_read_whole_at_the_records_own_numbers_or_not_at_all`,
`the_ride_ends_at_the_corridors_mark_and_walks_its_own_end` and `a_ride_in_a_level_that_states_no_end_walks_no_exit` hold the shape and the numbers; the live proof is the C4 route of
§The mount carries him through the wall run past the wall (its tail legs take the ride to the mark and its `u3.5` climb is the corridor's own vertical, met on the way) — it logs the read, the mark, and the end;
the corridor's one `SURPRISE` at (6 515,160) stands east of that mark and no route reaches it now, the box law accepted whole at `ena-03-boxes` as it always was.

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
ladder's art is met where the ladder hangs, and asks; a body UNDER it asks only where ~~the level puts ground within one held jump beneath that art~~ **the ground under HIS OWN COLUMN** is within one
held jump of that art — `lion::JUMP_APEX_PX`, the measured 113 px, the same number the jump law's own window holds (the analytic v²/2g was rejected: it disagrees with that window). The narrowing to
the body's own column is that law's fourth report of the same ladder, the same day (`gadgets::stands_on_the_platform_it_hangs_over`, 2026-12-05: "ladder behind snake still fall down when lion jump
to it direction"): the band reading answered a lion on the valley floor for a ladder hung across the walkway 121 px above him, a man one storey below the route pulling down a ladder that cannot
reach him. The reach stays the level's; the QUESTION is the body's — the surface asked is the one under his own x, and it claims the ask only as the ground within one jump of the bundle, which is
the platform he stands on or jumped from and no other. ZARIA.02's three ladders are decided by that measurement: (180,245) hangs its bundle 247…295
over the level's platform `(117,384)…(456,399)` — 93 px — and (1350,505) hangs 507…555 over the walkway `(1294,569)-(1361,569)` — 14 px — so a lion on that walkway answers it exactly as
2026-12-04 asked and a lion on the valley floor under it does not, his own jump short of the walkway it would lead him to; the one at
(1590,490) has the ridge it hangs onto `(1368,513)…(1656,509)` running THROUGH its art while the nearest surface below its bundle is the valley floor `(1596,687)…(2289,691)` — 147 px, past one jump —
so a lion on that floor asks nothing however he jumps there, and a lion standing on the ridge, inside its art, is answered. What this narrows is the sentence above — "he jumps up to it from the
platform the level puts under it" — read as ANY platform below; that report's own two routes are what it meant, and both still answer. A rope keeps the unchanged ask: let down it brings its own line to
the body that touched it, so it is a route from wherever it is met (ZARIA.01's rope at (525,525) is asked at the foot of an arc, not from a platform). Pinned by
`the_ladder_behind_the_snake_is_asked_from_the_ridge_it_hangs_from`, which reads the level's OWN ground out of its manifest — with the gate removed it fails "a body at (1621,574) — its own jump off the
valley floor — rolled this ladder down" — and by the live halves of the same commands:
`cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures --spawn 1621,600 --frames 900 --script 'i0.5,j0.6,i0.6,j0.6,i0.6,j0.6,i1.0'` logs NO `gadget drabinka triggered` at all, while
`--spawn 1621,470` (the ridge) logs it and `--spawn 1330,567` (the walkway) logs it. The body's own half is pinned by
`the_ladder_across_the_walkway_is_not_asked_from_the_valley_floor_under_it` and counted live the same day — at `--spawn 1250,660 --script 'w0.6,j0.6,w0.4,j0.6'` and at `--spawn 1480,660
--script 'w0.6,j0.6,w0.4,j0.6,w0.4,j0.6'` the count of `gadget drabinka triggered` is 0 (the report: it was 1), while `--spawn 1330,567 --script 'j0.6'` and `--spawn 1621,470 --script 'j0.6'` each
count 1. `a_lion_standing_at_its_foot_pulls_it_down` moved from x=1370 to x=1350: the level's own line ends at 1361, so a body at 1370 stands on nothing and the ask stops with it. The family's other pins now say which sky they ask against (`gadgets::tests::no_ground`), so a level's say is the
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

## The idle chain his own gait opens — ENA.03's `A_BORING` family (the owner's list of 2026-12-14, items 5, 7 and 8)

ONE LAW, ASKED ONLY OF A LEVEL WHOSE GAIT NAMES IT. A water gait that writes `=AC_TIME → A_BORING` at its own rows —
ENA.03 spells it at `[A_SWIM]` and `[A_SWIM_WB]` — opens the chain when its own rows have run out with nothing asked:
one pass of the gait's own rows at their face value is the entry clock, the same reading of `AC_TIME` as ZARIA.01's
sit trigger (`lib::tick_sit_trigger`, which counts the standing state's rows and reaches the Walkman that way). The
chain then walks the stages the root's `K_GEN*` words name — ENA.03 writes four — each ONE pass of its own rows at
their face value; the root holds the picture between two stages for the engine's wait, `lion::ladder.BORED_CHAIN_GAP_SECONDS`
(14.504 s — OURS, marked in `tunables::EXCEPTIONS`: ENA's idle rows are twelve of 5 ms, a gait cell and not a wait,
so the number is taken at ZARIA.01's own scale, that level's `[A_DRAP]` one pass, 14 504 ms, cited and not shared);
the first stages are a coin from the pool the level writes — from the run's seeded stream, mixed and run-on at the
seeding like `creatures::CallDraw`, because a chain is only two draws and a bare small-seeded xorshift repeats itself
(measured the same day) — and one stage, `A_BORING3` (sheet `0012`), is ALWAYS LAST and loops its own rows until a key
ends it. WHAT THIS OVERRODE, SAID RATHER THAN DROPPED: the list of that day asked this to work *"similar like walkman
zaria animation"* and asked the boring pictures *"somehow"* — his settled shape makes the first stage a coin, not the
fixed alternation the record's equal `K_GEN*` words imply, and names `0012` (with `0010`, `0011`, `0020`) as his
pictures; and the same list said "in both media" while ENA.03's records hang the chain off the water gait alone — the
ground's idle chain IS ZARIA.01's Walkman, armed by that level's own `A_WALK → A_DRAP → A_TO_BOR` edges, which ENA.03
does not write. The entry stays the record's own edge, in whatever medium the record wrote it; nothing is invented on
the ground.

IT IS HIS PICTURE AND NOTHING ELSE — the standing rule of that same day, again. The chain owns the state drawn and
the sheet shown, exactly as a weapon pose runs under the gait: `action()` stays Swim or SwimTurnBack, `gait_body_sheet`
keeps answering the gait's cell, and movement, tools, jump and steering answer their keys on this tick as ever. What
ends it is ANY key (`asked_to_go` — the records themselves say this at the stages with their `K_FWD`/`K_UP`/`K_DOWN`/
`K_FIRE` words and their `AC_BREAK_NEXT` returns), a wound (their `AC_ENEMY_ATC` words), leaving the gait (`AC_DUP`
at the bottom, a mount, a crown's respawn), and the chain's own end where the level writes no last stage. A held key
is no idle: the entry clock counts only while the gait runs and nothing is asked, and resets on every ask. The code is
`lion/ladder.rs`, read with the family by `lion::swim::load_swim_medium`; the tests are the four it names
(`the_water_gait_that_names_a_bored_chain_loads_it_as_the_record_writes_it` and its three) and they show the shape —
root, a stage, root, a stage, root, a stage, root, `0012`.

THE SCOPE IS THE EDGE ITSELF. A gait that writes no such word is asked nothing: RAN.01's `A_BORING` family hangs off
its balloon's flight state and is the ride's wait (`lion::ride::bored`, untouched), and ZARIA.01 and ZARIA.02 write no
`A_BORING` at all — their lion's idle chain is the Walkman and stays as it is.

## Who raises a condition — the machines of this engine, and the states that stay unasked (the owner's last bullet, 2026-12-14)

*"last bullet, veryfication that every animation is used especialy in context of creatures"*. Asked that way the
question has a census, not an answer: over the four bundles this repository stages, **390 `(kind, state)` pairs** are
written — 117 at ENA.03 over 30 kinds, 109 at ZARIA.02 over 24, 93 at ZARIA.01 over 26, 71 at RAN.01 over 11. The
audit that counts them is a test, `crates/ll_game/tests/animation_reach.rs`; the record side of it — what a `gate:` or
a `transitions:` line means for reachability, and the census line it pins — is docs/asset-pipeline.md §Every state a
level writes is read or named. What THIS page owns is the raiser table: a state is reached only if a machine of this
engine stands on it, so the table of who raises which word is the whole of the answer, and it is checked against the
code by `the_audit_table_names_words_the_cited_code_still_raises` — a row that outlives the literal it cites fails
there first.

THE RAISERS, AS THE CODE STANDS THEM. Each row is one machine, the words it follows a line or a gate on, and the role
names it asks a state by — read as §A name names its role, not its letter means they are meant to be read. Nothing here
invents a word: a machine that reads a switch word off the record (`Boulder::waits_for`) raises that word and no other,
and a machine that never follows a line raises none. ONE reading is not by name at all: the animal's machine also reads
an end that the record never named, off the SHAPE of its rows and lines (the last row of this page's §Animals — AN END
THE RECORD DREW WITHOUT NAMING IT, 2026-12-16), and the audit carries that reading as its fourth way beside rest,
role and chain.

| machine | module | follows a line or gate on | asks a state by name |
|---|---|---|---|
| the animal's own play | `creatures` | `AC_ENEMY`, `AC_XCHG_LEVEL`, `K_NEVER` | `A_RUN`, `A_RUN1`, `A_ATAK`, `A_DEAD`, `A_DOSTAL*` — and, read from the record's shape where it names no `A_DEAD`, the end its own wound line drew |
| a flying animal's chain | `creatures::fight` | `K_GEN1`, `K_GEN2`, `AC_BREAK_NEXT` | `A_START_FLY`, `A_ODLOT`, and the `A_FLY*` grammar |
| a set piece's machine | `gadgets` | `AC_BREAK_NEXT`, `AC_TIME`, `AC_START`, `AC_OFF`, `K_GEN*`, `K_NEVER` | `A_RUN`, `A_IDLE`, `A_WAIT`, `A_GROW`, `A_BREAK`, `A_SHAKE`, `A_DROP`, `A_JUMP` |
| the water and its boulders | `mechanics` | `AC_BREAK_NEXT`, and the held state's own switch word | `A_RUN`, `A_STOP`, `A_GO`, `A_STAND` |
| the plant that grows | `plant_art` | `K_GEN2`, `AC_BREAK_NEXT` | `A_GROW`, `A_WAIT` |
| the crown, the box, the pickable | `entities` | `AC_BREAK_NEXT` | `A_DEAD`, `A_DRAP`, `A_WAIT`, `A_TWIST`, `A_*_PR`, `A_KONEWKA` |
| the body the level throws | `thrown` | `K_GEN2` | `A_RZUT`, `A_RZUT_UP`, `A_DEAD` |
| the lion on the ground | `world::level_records` | `AC_TIME` (the standing state's own clock raises the Walkman) | his walk, stand, jump, looks, climb, dive, throw, death |
| the lion's blows and aim | `combat` | `AC_BREAK_NEXT`, `AC_TIME`, `AC_SHOW_CROWN`, `AC_XCHG_LEVEL`, `K_FIRE`, `K_GEN1` | `A_FIGHT*`, `A_FG_PACKA*`, `A_DOSTAL`, `A_DEAD`, `A_TWIST` |
| the props in his hands | `entities` | nothing — asked by name only | `A_KAMIEN_PR`, `A_KILOF_PR`, `A_KONEWKA`, `A_TWIST`, `A_WAIT` |
| the lion's water gait | `lion::swim` | `AC_BREAK_NEXT`, `AC_DUP`, `AC_ENEMY_ATC`, and any key its own `asks_a_key` reads | no name — the family is read out of the words its states write |
| the idle chain his gait opens | `lion::ladder` | `AC_TIME` (the gait's own rows running out), `K_GEN1`, `K_GEN2`, `K_GEN3`, `K_GEN4` | the `A_BORING*` family the root's words name, at load |
| the lion's aim on the water | `lion::fire` | `K_FIRE`, `K_F1`, `AC_BREAK_NEXT`, `AC_ENEMY_ATC` | the poses their ask words name, at load |
| the lion's balloon ride | `lion::ride` | `AC_TIME`, `K_GEN1`, `K_GEN2`, `K_GEN3`, `AC_BREAK_NEXT`, `K_FWD`, `K_BKWD`, `K_UP`, `K_DOWN` | `A_CHANGE_LEVEL`, `A_FINISH_LEVEL`, and the flight grammars |

WHAT THAT LEAVES UNASKED, AND WHY — every one of the 37 pairs the register carries today is written out with its
reason in the test's `REGISTER`,
and the test refuses both directions: a state the engine reaches that is still listed, and a state nothing reaches that
is not. Read by family, since the owner asked about the creatures first:

- **Four animal states.** The crab (`KRAB`) and the star (`ROZGW`) chain an alert stage — `A_READY = AC_TIME →
  A_FOLLOW`, and `A_RUN = K_GEN2 → A_FOLLOW` — and none of it is asked, because the animal machine asks its play
  **by role** — the walk, the strike at its own `contact:` row, the wound, the death — and never walks an animal's
  script. That is the reading of 2026-12-11 ("what makes an animal here is the authored play, not the legs") carried
  to its census: the records' alert and turn stages are art this engine does not stand on. Nothing was reached to make
  the count green — the owner's own words in that same bullet forbid it — and each of these is a candidate for a later
  sitting with a word at the controls, not a fix for this one. TWO families have left this list since it was first
  written, each with a reason at the controls rather than a count: the swimmers' vertical hunt variants `A_RUN_UP`/
  `A_RUN_DN`, asked by role since the water hunt of 2026-12-15, and the little fish's (`RYBKA`) `A_ESCAPE`, which the
  owner's report at the controls turned into that animal's end on 2026-12-16 — the shape read at the head of this
  page, not a line the machine walks.
- **Three generator states, two of them a generator's own end.** The drop family was the shape this bullet used
  to name; the owner's order of 2026-12-12 was carried on 2026-12-15, and its release and its drops' end are asked
  now — `combat::answer_the_dripping_ceiling` runs the generators' chains and the falling copies (§The ceiling
  drips at seven points). What stays unread is the DEATH of a generator, which nothing in this engine ends: the
  drop generator (`KROPLA`) and the saw generator (`PILAGEN`) each spell an `A_DEAD` no line leads to, and
  `PILAGEN`'s own `A_GEN` stands where it always did — the sawfish are their own placements, and that generator
  releases nothing. That half of the order stays open work, and the register line says so.
- **Seven set-piece ends.** ENA.03's wall, its target and the mount spell an `A_DEAD` that nothing names and no line
  leads to, because their records end them another way: the wall through `A_DESTROY`, the target at `A_RUN3` with no
  line out, the ride on its own rows; and ZARIA.02's branch, its broken branch, the climbing rope and the sign each
  write an `A_DEAD` this engine ends by taking the thing out, not by playing a state.
- **Three painted pictures** — the atmosphere family (`ANIBACK`) is drawn at the state its record puts first and asked
  by nothing (`gadgets::is_painted_atmosphere`): its `A_WAIT`/`A_SHOW`/`A_BLINK` are not states of anything.
- **Ten of ZARIA's own lion and water states.** `AC_EDGE`, `AC_BLOK`, `AC_ONAIR` are words no machine of this engine
  raises: the climb's entry and exit (`A_SCIAG`, `A_PODCIAG`), the blocked walk (`A_ZABLOK`), the jump-down and the
  fall (`A_JUMP_DOWN`, `A_FALL_DOWN`), and the flow's after-variant (`WODA A_RUN_AF`, spelled `A_RUN = K_GEN1 →
  A_RUN_AF` with no line out) stay on
  the page unread. The engine reads the climb by state name (`A_WSP`, `A_WSP_LIN`) and the air as its own `Action::Air`
  — so this is not a hole in ZARIA's play, which is what the accepted routes measure; it is the shape of what this
  engine chose to read, and the census says it out loud instead of leaving it to be discovered.
- **RAN.01's emitters, and a second spelling of one state.** The volcano gun and the flame jet chain nine stages
  (`A_RUN → A_MIDDLE → … → A_HIGH2 → A_RUN`) on `AC_TIME`/`K_GEN1`; the engine reads an emitter's rows for its `F=`/
  `T=` words and its children for the generator's own strip, and walks no stage ladder. And RAN.01 spells its lion's
  death twice — `A_DEAD` and `A_DEAD1` — where the engine asks the death by one name.

THE SCOPE HOLDS AS THE OWNER ORDERED IT. The audit reads records and changes no behaviour: every anchor of every staged
level is byte-identical under it, and the two other things the list asked for at the same sitting (items 13 and 14) are
where the generator and the animal rows above can start being reached — each with its own reason at the controls, cited
against these lines.

## Further reading

- [engine conventions](engine-conventions.md) — the construction these laws ride: row grammar and jump words,
  anchors, group headers, feed clocks, who owns each placement's animator.
- [testing and harness](testing-and-harness.md) — the `--script` / `--steps` / `--shot` recipes pinning these laws,
  and the `--script` DSL verbs used above.
- [audio](audio.md) — the sounds these laws ask for, including `death.mod`.
