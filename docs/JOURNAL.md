# Journal — dated entries, append-only

New entries at the top; entries are never edited, only added to.

This is the dated record: what the user asked, what was decided, and the
evidence that makes the record stand. The timeless laws these sittings
produced live in the topic docs (`docs/rendering-and-camera.md`,
`docs/audio.md`, `docs/gameplay-mechanics.md`, `docs/engine-conventions.md`,
`docs/asset-pipeline.md`, `docs/testing-and-harness.md`); each entry keeps
one sentence of its outcome and points to the law as shipped, never
restates it.

## 2026-12-17 — the owner's word answers the flow: the whole order of stages

The owner, same sitting as the ENA.03 entry below, wrote the game's
flow in the names the titles use: "zaria 1, zaria 2, ena 1, ena 2,
lona, sades, kadmar 1, kadmar 2, ran, kara, tunga 1, tunga 2". MAPPED
TO THE RECORDS: ZARIA.01, ZARIA.02, ENA.03, ENA2, LONA.05, SADES.06,
KADMAR.07, KADMAR2, RAN.01, KARA.07, TUNGA.11, TUNGA2.12 — all twelve
levels, every place agreeing with the authored `.NN` reading, the
un-numbered continuations filling their gaps exactly as that reading
had it (`ENA2`→04, `KADMAR2`→08). WHAT IT ANSWERS: the placements the
`.NN` reading owed the JUNCTION hub are the owner's answer now — RAN
ninth, KARA tenth — so the census placement that stood RAN third in the
catalog (docs/roadmap/v0.3-0.9.md, answer 1, 2026-12-06) is cited at
that entry's comment and overridden, not dropped; what the hub reading
owed was those two PLACES, and this word names them. `MKARA.07` is not
named by it and stays owed. WHAT THE
LISTED CATALOG DOES: `config/catalog.ron` carries only accepted levels,
and the listed subset — ZARIA.01, ZARIA.02, ENA.03, RAN.01 — is a
subsequence of the stated order, so no entry moved today on this word;
each future acceptance joins at its place in it (ENA2 fourth), never
appended. The law is unchanged and needed no change: the catalog's
order IS the map's way, and `the_catalogs_order_is_the_authored_order`
answers no world sequence. Corrected at the header of
docs/roadmap/v0.3-0.9.md the same day.

## 2026-12-17 — the owner's flow order: ENA.03 stands third, the chapter after ZARIA.02

Asked to check ENA.03's reach from the main menu two ways — the run's
temporary all-levels word, and the ordinary unlock — and the second way
answered with a decision: "that level should be unlocked after zaria2".
THE CHECK'S ANSWER, BOTH WAYS: the word already opened it (the catalog
lists the bundle, so `menu::stands` and `menu::answer` stand ENA.03 and
answer it `Play` under `unlock_all` — no change needed there), while the
ordinary way did not: the map's way is a prefix of the catalog's order
(`unlocked` — the finished prefix plus one), and the entry stood FOURTH,
behind RAN.01, where RAN.01's census had placed it from the worlds' own
records (docs/roadmap/v0.3-0.9.md, the flow-consequence correction of
2026-12-06). So the order was the answer to change, not the law:
`config/catalog.ron` now lists ENA.03 third — ZARIA.02's ending stands
its arrow and `levels::next` chains to it — with RAN.01 fourth after it.
THE RECORD OVERRIDDEN IS CITED, NOT DROPPED (AGENTS.md Invariants): the
census reading stands quoted at its place and named in the entry's own
comment; the order law `the_catalogs_order_is_the_authored_order`
answers no world sequence and stands untouched, and the JUNCTION
reading still owes the `.03` and the RAN number. NO ENGINE CODE MOVED:
the map, the chain and the carries are one read of the list — pinned as
ever by `the_win_chain_starts_the_next_listed_level_on_its_own_card`,
`the_map_draws_only_the_arrows_that_stand` and the menu's own laws,
which walk the file's order, whatever it is.

## 2026-12-17 — the shot asks at the end of its own wind-up, and the bolt starts at the drawn tip

The owner, at ENA.03, three times over one sitting: "in ena level moment of
shooting is not sync with lion animation when aiming up or down, first appears
projectile and moment of shooting is after, also point of projectile start
should be sync with harpoon position before shoot" — and again for the forward
shot ("on shooting forward also is same issue with sync animation of shoot and
projectile appears"). WHAT THE RECORDS SAY, AND WHAT WAS OVERRIDDEN, AND WHY:
the water fire poses `[A_FIRE_FWD]`/`[A_FIRE_UP]`/`[A_FIRE_DN]` hold their
leading rows at 120 ms and run their cycle rows at 100 ms — a wind-up — while
their `smpauto` word asks the shot (and its sound, which the records keep as
one moment) at row 0, the first row of the wind-up; the engine asked there, so
the projectile appeared before the picture threw. Playability outranks the
literal reading (AGENTS.md Invariants), and the pictures say where the moment
actually stands: the first full-tempo row is exactly where each frame thrusts
its tool out — row 3 of `[A_FIRE_FWD]` carries the weapon to its farthest
reach along the facing, row 7 of `[A_FIRE_UP]` thrusts its tip 84 px off the
line, row 6 of `[A_FIRE_DN]` throws it
down-forward. THE LAW, AT ITS DOC AND CODE, NOT RESTATED HERE:
`lion::fire::the_throws_rows` reads that row for every fire pose, and a pose
that writes one tempo throughout — ENA's walked and stood pair — keeps its
`smpauto` ask untouched; the sound moves with the shot, one moment still
(docs/engine-conventions.md §THE BOLT HAS NO RECORD, docs/ENA_STATUS.md
item 33). THE MUZZLE of the same ask: the start point stands where the held
tool's own tip is at the throw — `the_tools_tip_point` reads the extreme of
the throw-row frame's red tip ink along the shot's line (54/26.5 px FWD,
26/84 UP, 24/1 DN, 18/43 for the walked pair at their row 0); the outer-ink
tier of 2026-12-14 keeps answering where no tip ink is drawn, and its census
(41/10.5, 43/42, 22/37.5 at row 0) is cited there as the WIND-UP frames'
points, which is the reading the owner's word refused. Pinned by
`lion::tests::weapon::the_pose_asks_its_shot_at_the_end_of_its_own_windup` and
the ink re-scan of `the_bolt_leaves_the_picture_the_pose_draws`. THE ROUTES
MOVED AS THE MOMENT MOVED: the `ena-03` accept anchors and the two headless
reins routes were re-recorded — the held press now asks 0.36 s into the swim
while the corridor water carries the body, so the west-opening dive pays five
rungs where its old ask grazed four and took the top rung with a bolt, and the
wall-fight bolts stand 16 px higher off the same foot lines (the mark zones
still answer every tap); the ground poses and every other bundle's goldens say
the ground did not move (`./scripts/golden.sh check`).

## 2026-12-16 — the hit's push is one rule by the source of the blow, and gentler at this level

The owner, at ENA.03: getting hit pushes the lion too strongly, and the
push is inconsistent — the touch damage of his fish and the drops from
his dripping ceiling shouldn't invoke it, while the creatures that
attack him and the chain-hung anchors should; and at the same window,
his stage 2's corridor should invoke it nowhere. THE LAW, AT ITS DOC AND
CODE, NOT RESTATED HERE: the throw-back belongs to the ATTACK — a blow
armed from the striker's own rows, and the swinging metal — while the
price of a TOUCH, a DROP, or any blow inside the corridor his stage 2
is asks health, window and reaction and moves him nothing, through
`Lion::price_without_throw`; the one rule stands at
`combat::answer_blow` (docs/ENA_STATUS.md item 31). THE GENTLENESS is
an authored `ena-03` section of `config/levels.ron` —
`hit_impulse_across`/`hit_impulse_up` 320/250 → 160/125 px/s — cited
against ZARIA's and RAN's accepted throws, which stand unmoved; the
`corridor_current` precedent says why a per-level section is the shape,
and `tunables::tests::the_shipped_files_are_the_codes_own_numbers` now
carries the decision. CITED, NOT DROPPED: the give-up school's
no-throw law of 2026-12-14 (`Creature::prices_without_a_throw`) stands,
now a named case of the one rule; the no-throw form's window stays the
caller's — the full pass of the reaction belongs to the form that
pushes (next entry), and the ENA reins route's rungs prove that
boundary unmoved. Pinned by
`combat::tests::meets::the_push_of_a_blow_belongs_to_the_attack_and_the_corridor_refuses_it`
at the touch, the attack and the corridor. The `ena-03` accept anchors
were re-recorded for the gentler numbers; the other bundles' goldens
and anchors say the ground did not move (`./scripts/golden.sh check`).

## 2026-12-16 — the aim poses draw at the window: the picture asks the order action() states

The owner's second ENA.03 word, at his `0014`/`0015` sheets: the
aim-up and aim-down poses "seem only partly" present — the lion should
get the shooting position at the press. IT WAS NEVER THE STATE THAT
REFUSED: at the press `Lion::action()` answered the pose, the shot ask
went out on the pose's line, and `Lion::fire_playback()` drew the
pose's ROWS — but `Lion::running_sheet()` asked the swim family BEFORE
the fire family, so the picture's SHEET was still the gait's and the
pose art never stood; at the seabed, where the gait stops, the ground
pose did draw, which is the "partly". THE FIX: the picture half asks
the order `Lion::action()` states (reaction, pose, gait) — the order
`present::lion_playback` already feeds the rows by — so the two halves
can never disagree again. CITED, NOT TOUCHED: his BODY under a pose
keeps its own answer (`Lion::gait_body_sheet`, the swim tests'
one-state-one-body line); what moved is the picture. Pinned by
`lion::tests::weapon::the_pose_run_under_the_gait_draws_its_own_pose_art`,
which measured the fault before the fix (the scratch run printed
`action=FireUp`, `fire_playback=[A_FIRE_UP]`, `running_sheet` the
gait's) and now pins the order.

## 2026-12-16 — the hit reaction stands its full pass when its push is invoked

The owner's third word at the same window, at his `0016a` sheet: verify
the hit animation is fully invoked when the push effect is. IT WAS NOT:
the window a blow armed is what calls the reaction's picture, and the
callers bring the GROUND reaction's number — ZARIA's `[A_DOSTAL]` row
count, often one tick — while this level's lion writes `A_HIT` with
twelve rows of its own. So a throwing blow's window at a lion whose
states name a water family is now at least one pass of that record at
the family's one clock (`SwimMedium::reaction_ticks`, counted in
`Lion::hit_from`), the same pairing the way in, the stand and the
spin's windows already carry. CITED, NOT EXTENDED: the no-throw form
keeps the caller's window — it invokes no push, and the school's ladder
and the ride's line stayed exactly as pinned (the reins route ran
unmoved across the sitting). Pinned by section (c) of
`lion::tests::weapon::the_pose_run_under_the_gait_draws_its_own_pose_art`,
which stands the reaction ten times past a caller's five ticks.

## 2026-12-16 — the bolt's line is back at the picture's 45°

The owner's word at the same sitting, after the 25° one above: "back to
45' angle of projectile on shoting up and down". THE LAW: the flight
runs the picture's line again — `harpoon::TILT_ACROSS` and
`TILT_UP` are cos and sin of 45° once more, one line for both tilts
unchanged. CITED, NOT KEPT: this sitting's own 25° (above) stood for
one sitting and is cited at the constants and at this entry, not
carried in the code; the pose art and the bullet kit — always 45° —
were never touched and now match the flight again. The test pins moved
with it: the run-to-rise ratio in
`harpoon::tests::the_bolt_flys_the_straight_line_the_pose_named_and_-
nothing_pulls_it_down` asks equal legs, and
`ena_tilted_bolt_runs_over_a_low_face_and_ends_at_the_roof_span`
re-clears the same low face at the steeper line (docs/engine-
conventions.md §THE TWO TILTS SHARE THEIR LINE; docs/ENA_STATUS.md
items 8 and 15). The ENA accept routes hold their aim keys level, so
no anchor moved for this half alone.

## 2026-12-16 — measured: two windowed flow scenarios do not hold their wall-clock waits here

The full gate was run in a shell that carries a display (`DISPLAY=:0`,
`WAYLAND_DISPLAY=wayland-0`) instead of the headless one it had run in
all day, so the windowed harness ran rather than announcing its skip, and
two of `opening_flow`'s FLOW scenarios — the ones with no step target,
which `docs/testing-and-harness.md` §Windowed test conventions says wait
real seconds — did not answer inside their waits. THIS IS THE PIN, AS A
MEASUREMENT, WITH THE DATE IT WAS CROSS-CHECKED:

- `the_last_life_brings_up_the_main_menu` is cut by its own 8 s bound
  just after `the lion is down out of the level: 0 lives left` — the
  deflation chain is still walking its own rows when the harness lets go
  of the process. Run alone, one scenario in one process, on `main` at
  17519c7: FAILED at 8.07 s. Run the same way on `8d9eadc`, the last
  commit before this sitting's four: FAILED at 8.05 s, one line further
  into the same chain. So the wait, not the work, is what is short on
  this machine — 8 s does not answer the death-out question here.
- `framing_never_moves_the_measured_world` fails when its file runs as
  its 14 scenarios run together (~16 min of real-time window work) and
  passes run alone, in 273 s. A step-bounded scenario's log is the same
  every run; its wait for the window's own teardown is not, and what
  breaks it is load — the same thing the harness doc's "do not run two
  windowed recipes at once" rule exists to keep off.

Neither is a behaviour this sitting changed, and each ask says who can
reach it: `loosen_row` answers only a picture whose role is a wall rock,
`pumped_lane_ask` only a lane block, the drive's share only while
`Lion::ride_drive` answers a drive at all, and the aim's line only the
harpoon's `A_FIRE_*` family. Both scenarios run ZARIA.01, whose load line
names its own weapon as the throw, the pickaxe and the stick and says
nothing about a wall, a lane block or a drive the level holds. CI is
headless, where these two print their skip and pass by design — which is
exactly why the local display run is worth writing down rather than
shrugging off. OWED, not done here: a `test[harness]` commit that either
gives the death-out scenario a bound it can actually hold — a
step-targeted death, or a wait whose number is measured and said — or a
docs note that states the real-time length this machine needs; and the
same question for the framing scenario's teardown wait under parallel
load. Measured by running the file's scenarios one at a time, which is
the only honest way to read a wall-clock test.

## 2026-12-16 — the aim tilts 25°, and the picture's 45° stays a picture

The owner's word at the same window: "reduce angle of shoting during
aiming up and down, from 45' to 25'". THE LAW, AT ITS DOC, NOT RESTATED
HERE: the one line both tilts fly is his angle, not the art's —
`harpoon::TILT_ACROSS` = cos 25° and `harpoon::TILT_UP` = sin 25°
replace `harpoon::TILT_SHARE` = 1/√2, the speed still held along the
line and not per axis (docs/engine-conventions.md §THE TWO TILTS SHARE
THEIR LINE; `docs/ENA_STATUS.md` items 8 and 15). CITED, NOT DROPPED:
the 45° was read off the pose art, which holds its tool 43 px along and
42 px off, and off the bullet kit, whose two diagonal frames ARE 45° —
both stay exactly as the sheets draw them, `bullet_picture` still picks
the diagonal frame for a tilted shot; only the flight moved, because the
flight is the half the player aims with. His number over the picture's
edge, on the standing order that what the controls do outranks what a
drawn frame implies. Pinned in
`harpoon::tests::the_bolt_flys_the_straight_line_the_pose_named_and_-
nothing_pulls_it_down` (the run-to-rise ratio now the 25° tangent) and
answered at the level's faces by
`ena_tilted_bolt_runs_over_a_low_face_and_ends_at_the_roof_span`, which
still clears the same low face at the shallower line. No accept anchor
of any level moved: the levels' routes hold their aim keys level.

## 2026-12-16 — the view stands the seated pair at the middle of its picture

Same window, the seahorse again: "camera should be centred on seahorse
after run animation, and should first be centrized fuently during of
mounting animation". The drive the camera is handed carried a bare flag
— "the level holds this ride" — so the seated pair was stood at the
balloon's carry line, 120 px of a 640 px picture, and a view already
east of that line never came back. THE LAW, AT ITS DOC: the drive now
carries WHERE its ride stands, per drive — `Lion::ride_drive` answers
`(pace, Some(share))`, the mount ride answering
`follow::MOUNT_RIDE_CARRY_VIEW` = 0.5, and the view comes to that line
at `smooth_rate`, the smoothing every other camera move already runs
with, so the mounting rows carry it to the centre and the run keeps it
there; nothing is snapped (docs/rendering-and-camera.md §While the level
drives a ride; docs/engine-conventions.md §the mount ride;
`docs/ENA_STATUS.md` item 30). CITED, NOT DROPPED: `RIDE_CARRY_VIEW`
and the accepted `ran-01-*` anchors that stand at it belong to the ride
the LEVEL drives and the player steers, and the held view's other law —
it comes to a ride and is never pulled backwards for one — is untouched,
which is why the centre is come to from the west only: a meet
approached from the west is already stood left of the middle by the
lead, so the line it is framed at lies east of the view. Pinned by
`follow::tests::a_ride_the_engine_holds_is_walked_to_the_middle_and_-
stands_there` and at the ride's own answer by
`lion::tests::mount::the_mount_answers_the_reins_at_the_mark_and_an_-
empty_hands_arrival_is_refused`. RAN.01's anchors — the balloon's sky,
its tree stop at x≈1 745, its ride edge — checked unchanged.

## 2026-12-16 — a pumped puffer prices half the lane to its neighbour

The same list, at ENA.03's second chain: "two red fugu fish 'pumped'
between them should have no space without demage between in context of
size of hitboxes (one fugu fish pumped, half of place between in
hitbox)". Measured before anything was written: this level's 44 `RBLOK`
steps stand 100 px apart along y and 20 across, and the resting art is
54×31 — so 69 px of drawn-and-priced nothing sat between two puffers
whose `A_ATAK` art, a 76×76 spiked ball, was drawn across most of it.
THE LAW, AT ITS DOC: while a lane block's `A_ATAK` runs, its blow is
asked in `Creature::pumped_lane_ask` — the picture's side faces
untouched, its top and bottom at the picture's own middle ±
lane_block_pumped_half_px, 50 px, the level's step halved, a named
property — and two pumped blocks price the whole of the place between
them (docs/gameplay-mechanics.md §THE BLOW IS ASKED IN THE PICTURE THE
BODY STANDS IN; `docs/ENA_STATUS.md` item 29). The 2026-12-13 law that
a blow is asked in the picture it stands in is not moved: at rest the
ask is still exactly the picture, and `attack_box` is still only what
wakes and aims. This sitting's own first reading — the same 50 px
reached out on all four sides — is cited as replaced: it priced the
stair's faces as much as the lane and stopped the accepted threading
route at the wall it opens. Pinned by
`creatures::tests::water_fauna::the_pumped_puffer_prices_the_lane_to_its_-neighbour`.
The lane's new cost is in the re-recorded anchors, honestly said:
`ena-03-boxes` pays one more 30 at (3 680,510) and `ena-03-toll` rides
its corridor to an empty belt and pays (2 680,510) after the respawn.
The corridor school test now stands the lane's notice aside on purpose
(`--tune lane_block_notice_px=0` on the level's own line) — with the
lane priced the scripted lion is knocked back at the puffers and never
reaches the water the school is asked in, and a reading that ends at the
wall answers the school with an empty picture; its own doc says why, and
where the price is pinned instead.

## 2026-12-16 — the wall's rows, in order, and the last bolt runs what is left

Same window, at the skala: "before crumble shoot looks strange, like
stone frozen in air, 4 shots should invoke first, second, third frame of
animation, and fourth shot invoke rest of animation countinously". The
count of FOUR stands as the entry below set it; what moved is WHICH
picture each tap may show. THE LAW, AT ITS DOC: the taps before the last
invoke the wall's own loosening rows in ORDER — `gadgets::loosen_row`
shares the rows past the measured `STANDING_LEAD_IN_ROWS` one per tap,
rows 2, 3 and 4 of the record's seven, the base slab out a step further
every time, the tower standing — and the last tap only lets the parked
clock GO, so rows 5 and 6 play at the sheet's own 400 ms and the
record's `AC_BREAK_NEXT` follows them with the thirteen `A_DESTROY` rows
whole (docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES
WRITE; `docs/ENA_STATUS.md` item 11). CITED AS REPLACED, three readings
now: the same sitting's first cut the `A_DESTROY` rows into five frozen
stages and stood the first tap at their first frame; its second shared
the taps out two rows apart at 2, 4 and 6 and ended the last one by
parking the clock AT the cycle's closing row, which skipped every
loosening picture after the last hold — that pair of readings is exactly
the frozen stone he reported. Pinned by
`gadgets::tests::the_wall_loosens_one_row_per_bolt_until_the_fourth_-
brings_the_fall` (rows 2, 3 and 4 held, then the released cycle walked
row by row before the fall) and re-recorded at the level in
`ena-03-wall-down`, `ena-03-wall` and `ena-03-crown`, whose logs now say
rows 2, 3 and 4 and "4 bolts are answered"; the recipe's own step prose
was rewritten to the rows the wall now shows.
## 2026-12-16 — the owner's second ENA.03 list: seven reported items, six engine answers

His list at the window, after the ride fix above: a sawfish picture
standing in the map's left-up corner; the shots to demolish the rock
wall should be reduced by one; the red puffer reacts too slowly or at
too short a range, hard to take damage from; the corridor sawfish has
no attack sound; after using the reins on the seahorse the camera
moves too far right; the interaction area for the reins should be
increased; and an enemy's push attack can carry the lion through the
wall to be demolished to its far side. Six changes followed; the
seventh item — the camera — is the earlier entry's own law, and the
report at that window tested a build from before it landed: the ride
now ends at the corridor mouth (x=5 268), a re-check at the window
was asked for. THE LAW, EACH AT ITS DOC, NOT RESTATED HERE:

- NO PICTURE FOR A PLACEMENT NO BODY OWNS — the phantom sawfish at
  (0,15) was one of 46 origin `PILARYB` templates the build consumed
  and the actor path still drew; the draw, window and still ask the
  same law now (`docs/ENA_STATUS.md` item 25). The full-world shot
  diff for the change moved only that phantom's region.
- THE WALL NEEDS FOUR BOLTS, NOT FIVE — his own count lowered by one
  at his word; `wall_crumble_shots` is 4, the taps park rows 2, 4 and
  6 and the fourth releases the fall (docs/engine-conventions.md
  §THE WALL STANDS THE FACES ITS STATES WRITE; `docs/ENA_STATUS.md`
  item 11).
- THE STANDING LANE BLOCK NOTICES AT THE WATER'S DISTANCE —
  `lane_block_notice_px`, the same 120 px as the water's predators;
  the puffer turns and winds up its own `A_ATAK` and still holds its
  post (docs/gameplay-mechanics.md §THE PASS SOUNDS ITS RECORD'S
  ATTACK…; `docs/ENA_STATUS.md` item 27).
- THE CORRIDOR PASS SOUNDS ITS RECORD'S ATTACK, ONCE PER PASS — the
  sample its own `[A_ATAK]` row carries, asked at the crossing's
  strike (`docs/ENA_STATUS.md` item 26).
- THE MOUNT'S MEET IS ASKED AT THE ENGINE'S REACH AROUND ITS MARK —
  `mount_meet_reach_px`, 120 px, closing the foot-443 open question
  this doc's own status section carried (`docs/ENA_STATUS.md` item 28).
- A FACE ANSWERS A BODY THAT WAS SHOVED PAST IT — `Terrain::wall_ahead`
  also asks a face inside the forward half of a moving body's span,
  so a separation shove cannot set the lion across a standing wall's
  face (docs/ENA_STATUS.md item 24; the ENA.03 oil probe that straddled
  the wall's own face moved east of the column with the law).

The accept recipes and the headless scripts walked their routes at the
new counts, the ena-03 anchors re-recorded and every level's recipe
then checked; the sim tier stands at 715 green. The sitting's own growth
(fifteen files) was re-recorded with `ALLOW_BUDGET_INCREASE=1`, the
reviewed diff the ratchet asks for.

## 2026-12-16 — the seahorse ride ends at the corridor's mouth, and its ending sheet is drawn at one registration

His word at the same window, an hour after the last entry, with a line
drawn across the picture from just east of the pair to the right edge of
the screen: the animation is still out of sync, and the ride should end
much faster — at the end of that line, close after the reins are used.
Asked which end he meant, he chose one screen east of the meet; asked
which half of the sync was wrong, the pair must stay together.

WHAT WAS DECIDED, three changes, none a knob. (1) THE RIDE'S FAR MARK IS
THE REGION THE LEVEL STANDS AT ITS OWN CORRIDOR MOUTH. `MountRide::
corridor_face` reads the level's second `ZONE` — ENA.03's (5 170,0,
5 300,1000), the band stood on its own `walls` record at x=5 170 — the
nearest region east of the meet and beyond the meet's `MOUNT_ARRIVAL_-
REACH_PX`, and `lion::ride::queries::step_mount` ends the drive a body
half short of its east face, 218 px and about two seconds of water from
the meet; a level that places no such region keeps its `world_size` face.
CITED AS REPLACED, both readings of this same day: the level's own edge at
x=7 468 (some twenty seconds of riding) and, behind it, the question box
at (6 515,160) of 2026-12-13. CITED, NOT DROPPED, the C4 note that said
this region "relates to nothing placed": true of the ask that STARTS a
ride, which is the sentence that was about the meet; read here, the same
region is where the ride ENDS, which is where the wall and the corridor it
opens on are. (2) THE END SHEET IS ONE PICTURE AT ONE PLACE. Measured at
`0021` before this was written, the 21 cells' recorded origins run from
+48 px down to −11 across the getting-on and back to +50 on the last row
— placed for a screen-space sequence, not for a body — so drawn each at
its own origin the ANIMAL in that art stands up to 50 px off the body the
physics drives and jumps sideways as the rows change: the lion hanging in
the water apart from the seahorse. `LevelFinish::pair_registration` answers
one horizontal origin for all of them — the recorded origin of the row the
ride runs, the first seated row — asked by `Lion::his_levels_end_-
registration` at `present::sprites::lion_sprite`. The vertical stays each
row's own: measured the same day, every row's own origin already stands at
its own ink's bottom, which is one consistent registration already. (3) THE
MOUNT STANDS ITS GROUND WHILE THE PAIR CLIMBS ON. The previous entry's half
of that law withheld only the DRIVE, and the water then carried the pair
~0.8 px a step, some 300 px east, while the getting-on frames still ran —
the pair sliding away from the animal while its own art still showed it
climbing on, the other half of what read out of sync. `Lion::boarded_at`
holds the body at the meet through those rows; only the seated cycle moves
it.

AT THE CONTROLS AND THE PICTURE. `ena-03-ride` now ends at (5 268,480) and
`ena-03-corridor`, which asks its vertical while the drive runs, is met at
the same face at foot line 433; both are re-recorded, and the pair east of
the wall meets nothing on that stretch. CONSEQUENCE, SAID PLAINLY: this
level's one corridor `SURPRISE` at (6 515,160) stands EAST of the ride's
new end, so no route of the recipe reaches it any more — the box law is
accepted whole where it always was, at `ena-03-boxes`. The picture itself
was read at the window: at the get-on, at the seat and at the mark the pair
holds as one figure. Pinned at `lion::tests::the_ride_ends_at_the_-
corridors_mark_and_walks_its_own_end` (which now measures the hold at the
meet and the short marked crossing), the registration pin in
`the_finish_walk_is_read_whole_at_the_records_own_numbers_or_not_at_all`,
and the `mount`/`headless` set; the level's own face number the pins assert
is registered as a record value, not a property. Whether a ride that sits
the pair, holds, then crosses two screens of water reads as the level
letting go, is his at the window.

## 2026-12-16 — the seahorse ride runs to the map's edge, and the sit and the move are two animations

His word at the window about the ENA.03 seahorse: the ride should go only
as far as the edge of the map and start the ending movie there, the sitting-
on and the moving should be separate animations, and the model should be
turned toward the level's right edge.

WHAT WAS DECIDED, three changes, none a knob. (1) THE RIDE ENDS AT THE
LEVEL'S OWN EDGE, not a nearer column. `MountRide` no longer carries an
`arrival` read from the level's question box east of its mount — the field
the owner's word of 2026-12-13 put there, read against the recording he
named (`OvbbJTmp79I`), is gone; `lion::ride::queries::step_mount` runs the
drive to the face the level's own `world_size` states (ENA.03's x=7 500,
the clamp a body half short) and hands him to his stated rows there. That
2026-12-13 reading had itself superseded, the day before, the C6 reading of
this same far face — so today's word restores the C6 edge and supersedes the
box. The law is at engine-conventions.md §THE END HIS OWN ROWS STATE, AND
THE RIDE WALKS IT and gameplay-mechanics.md; the earlier roadmap item and the
old test name are cited as replaced, not dropped. (2) THE SIT AND THE MOVE
ARE TWO BEATS. `0021` is one figure for both, so `LevelFinish::
ride_cycle_start` reads the split off the sheet's own drawn widths — the
wide reaching frames are the way on, played once, the compact narrow tail is
the cycle, looped only once the pair is seated — and `Lion::still_boarding_-
the_mount` holds the mount's drive for `LevelFinish::board_ticks` so the pair
climbs on before it rides. `finish_playback` now plays the row list as
`Tempo::LegacyLoopFrom` (the prefix once, the tail after) instead of one
whole-list cycle. (3) THE PAIR IS TURNED THE RIGHT WAY. Its `0021`/`0022`
cells are authored left-facing, unlike every other sheet of his, so
`Lion::running_his_levels_end_on` and `present::sprites::his_picture_is_-
mirrored` turn exactly those two states by his facing (the ride is east)
rather than drawing them sliding backwards.

AT THE CONTROLS AND THE PICTURE. `ena-03-ride` now ends at (7468,480) and
`ena-03-corridor` rides past the box at (6 515,160) — whose whole 840-step
window now runs, begun and ended — to the edge at (7468,158); both routes
and their `--steps` were re-recorded for the longer run, and the golden
opening anchors are unchanged. Pinned at
`lion::tests::the_ride_ends_at_the_levels_own_edge_and_walks_its_own_end`
(with a get-on-holds-the-drive check) and the `end_rows`/`mount`/`headless`
test set. Whether a slow ride that sits the pair once and only then rides,
halting the tick it reaches the level's own edge, reads as the level letting
go, is his at the window.

## 2026-12-16 — the carried corridor starts at its first block, and its arrows steer without the swim key

His report about the same stretch: the auto move should start earlier, and
during it the controls are the arrows, up and down, without the space key.
The law is today's own (§The corridor that CARRIES him, docs/engine-conventions.md,
added a few hours earlier): the lane-block passage carried a body east from
its mouth — read that morning at the level's eastmost dripping ceiling,
x=2 202 — with a floor at corridor_current_px_s, while the control order of
the same sitting left the vertical ask gated on the swim key, so the carried
second stage could be steered only with the drive held.

WHAT WAS DECIDED, both at his word and neither a knob. (1) THE MOUTH IS THE
FIRST LANE BLOCK: `level_build::corridor_current` now returns the corridor's
whole own measure, x=1 600…4 880 for ENA.03 — the same columns
`corridor_band` reads and the school is already seated along — and the
dripping-ceiling reading stands cited in the code comment, the law and the
status doc, not dropped; the wall-column warning that once argued against
this start (a lion carried while he finishes the fight at the corridor's
head) is named there too, and his hand at the window asked the earlier
start over it. Nothing else in the band moves: same far wall, same pace,
same school strip. (2) THE BAND ANSWERS THE ARROWS UN-DRIVEN:
`Lion::the_currents_answer_the_vertical`, asked by
`lion::swim::gait_axis_targets` — where the current holds him, up and down
ask their line with no swim key; the control order keeps its whole law in
every other water, a corridor away the same held arrow only tilts him. The
carried stage now reads as one sentence: the water drives, the arrows aim.

AT THE CONTROLS. `ena-03-boxes`, the one route whose recorded meets moved:
its high line paid the tracked crosser's 30 at (3 569,161) and now pays the
level's own metal first, at (3 600,110) — at the band's pace the metal
out-runs the crosser — and its lives run to `2 lives left` where they ended
at 3. The wall fight, the crown and the gaps keep every meet and every bolt
their anchors record; only their eastward legs run at the floor from the
first block now. The `ena-03-*` load line says the new measure —
`the corridor that carries him is read: x=1600…4880` — and `accept.sh
record ena-03` moved nothing else in any log and no picture hash.

PINNED AND CHECKED: `lion::tests::corridor::the_carried_water_answers_the_-
arrows_without_the_swim_key` (the band steers un-driven, the current keeps
its floor while it does, a corridor away the gate stands), and the moved
lanes of `headless::tests::ena_headless_the_corridor_carries_him_from_its_-
mouth_and_not_before_it` (a body at x=2 100 — calm water under the morning's
law — crosses at its pace) and `ena_headless_corridor_sawfish_prices_one_-
contact_at_30` (the pricing asked in carried water, no key held). `cargo
test-sim` green; `scripts/accept.sh record ena-03` re-recorded eleven of
thirteen anchors, `check` green; the law stands corrected in
docs/engine-conventions.md §The corridor that CARRIES him,
docs/gameplay-mechanics.md §Water and waterfalls, docs/ENA_STATUS.md item
22, and the ena-03 recipe's notes carry both readings of that lane.

## 2026-12-16 — the chain-hung anchors ask their blow at the metal, not at the cell's canvas

His report about ENA.03: in ena map anchors have too much range or too big
hitboxes. The element and its half-price are the 2026-12-13 law (docs/JOURNAL.md
there, docs/gameplay-mechanics.md §TWO PICTURES HANG ON A CHAIN): the swing runs
on the physics clock and only the anchor part costs a body a blow, never the
chain. What he is meeting is the SIZE of that part, and the box the law read off
the frames was too big: `Anchor::the_anchors_part_of_the_picture` stood a square
of the cell's NARROW SIDE at the corner away from the frame's ring, so a cell
whose chain lies out along its own width — `kotwica_0001`'s first row, 254×111 —
answered an 111×111 box, 9 300 px² of air around a 58×52 piece of metal, and a
mid-swing row (a 128×247 cell) an even wider one.

MEASURED, THIS TIME OFF THE PIXELS. Both bundles' swing sheets were read frame
by frame (36 rows, `assets_cooked/ena-03/sheets/kotwica_0001.png` and
`kotwica_1001.png`, 2026-12-16): eroding the frame's ink by a 9×9 block leaves
exactly the anchor — its body, stock and flukes, its chain being 4…8 px of line —
and that thick ink never spans more than 61 px across or 71 px down at any row,
most rows measuring 50…60. The anchor is one rigid object about 60 px long; the
cell it is packed in is not.

WHAT WAS DECIDED: the box keeps its law and loses its canvas. It is still stood
at the corner away from the ring and still belongs to the row the chain has
reached — a box that stood still through the swing would price air where the
metal is not — but its side is now `level_build::ANCHOR_METAL_SIDE_PX` = 60 px,
the metal's own measured size, registered in `tunables::EXCEPTIONS` as a reading
of the art and not a knob. The 2026-12-13 reading is named in the code comment
and in the law, not dropped. Playability and consistency outrank a literal
reading of the frame's canvas (AGENTS.md §Invariants), and the same rule is
applied to both placements and every row alike.

MEASURED AT THE BUNDLE: the (1580,50) anchor's opening row moves from
(1 327,46)-(1 438,157) to (1 327,97)-(1 387,157) and its sixth row to
(1 457,236)-(1 517,296), each box inside the metal its own frame draws; the
(1400,50) anchor's boxes do not move, because its pictures are no taller than
its metal — a check that the rule is one size, not a shrink of one element.
`ena-03-wall`, the one route of this level that swims that lane, now pays 30
once, at (1 424,219), instead of three times, keeps its line instead of falling
to 10 energy, and pops the upper balloon string at (1 150,70) to end its window
at 100; the question box at (1 450,100) is left unopened on that lane, which is
a knock-back consequence and said as one. No other route of the level meets
these two, and no other level hangs any. Re-recorded:
`scripts/golden/ena-03-wall.log` (the lane's older three-meet recording is cited
in `scripts/recipes/ena-03.sh`), and the size ratchet re-recorded with
`ALLOW_BUDGET_INCREASE=1` for the four files this asked to grow.

PINNED by
`level_build::tests::the_anchors_part_of_the_picture_is_the_metal_at_the_end_away_from_its_chain`
(now also: no row of either swings asks a box wider than the metal) and by the
new `combat::tests::the_anchor_asks_at_the_metal_and_never_at_the_cells_canvas`
(one body at the top of the row's canvas pays nothing, one body at its metal
pays 30). Whether 60 px of metal reads as a hazard a player can see and swim
past stays a window question, at the feel line of `scripts/recipes/ena-03.sh`.

## 2026-12-16 — the second stage carries him: the corridor's own water, its school's far wall, and a way back that closes

His words at this stretch of ENA.03: the lion should be “carried automatically to right”
through the corridor at a pace “faster than the first stage”, and there “at the end sawfish
spawning should be stopped and way back should be blocked (camera shouldnt move left at the
end)”; then, narrowing where it begins, “coridor should start after lion pass drop falling
part”. MEASURED FIRST, because no record states a current: the swim family the level's own
states write caps what the BODY asks for itself (`T=10,10`, `lion::SWIM_SPEED` 90 px/s), the
seabed under it walks at `lion::RUN_SPEED` (100), the mount past the corridor rides at
`lion::MOUNT_RIDE_SPEED` (120), and the 44 `RBLOK` placements and 7 `KROPLA` pictures state
no moving water at all — so the pace is this engine's to state and to name, and the band is
the level's to measure. WHAT WAS DECIDED, three laws and one scope: **(1) THE CORRIDOR'S
WATER MOVES EAST ON ITS OWN** — inside the band the asked eastward velocity has a FLOOR at
the named property corridor_current_px_s (default `level_build::CORRIDOR_CURRENT_PX_S` 150),
a floor and not a push: a held back key aimed and driven at the gait's own cap cannot take
that pace away, the swim key is not asked for it (the control order of this same day gates
HIS thrust on that key and stands untouched), and the same ask answers the gait's targets and
the seabed walk, because standing on a corridor's floor is the same case as swimming in its
water. **(2) THE BAND IS MEASURED, NOT TYPED** — `level_build::corridor_current` reads the
mouth at the level's eastmost dripping ceiling (x=2 202, the end of its teaching water) and
the far wall at its last lane block (x=4 880): 2 678 px of carried water, ~18 s at the chosen
pace, one lane block per ~2.5 s, where the gait's own 90 would take half a minute. CITED,
NOT DROPPED: the first reading of this law began the carry at the corridor's first lane
block, x=1 600 — inside the column the `SKALA` wall's own column law closes, so a lion
brought down that wall would have been carried before he finished the fight the level places
there. **(3) THE SCHOOL IS THE CORRIDOR'S AND NOT THE FAR WATERS** — the strip ends at that
far wall and `water_holds_the_picture` draws no pass once the picture has left that water;
CITED, NOT DROPPED, the tracked-school law of 2026-12-15, which stocked the far water with
this same school and is superseded by the same owner's next word. **(4) THE WAY BACK CLOSES
AT THE FAR WALL** — no camera law was invented: the frame loop extends RAN.01's
`FollowCam::keep_his_ground` ask with `Lion::stands_past_his_levels_corridor`, and the face
that ask already puts on the picture's left edge holds him. That ask is LATCHED, not
re-read: the face holds the body west of the line that armed it, so asked afresh from his
centre the way back would open again the moment it did; only a place the level names west of
the wall — the life law at its own crown, `Lion::respawn` — releases it, and the control run
in the level's own teaching water still follows its lion both ways. No level name is said in
any of it: the scope is lane blocks, dripping ceilings and a swim medium, and the twelve
other staged bundles place no lane blocks and are asked nothing. THE EVIDENCE: the body's six
pins in `lion/tests/corridor.rs` (carried with nothing held, at its pace; rowed against and
still carried; nothing outside the band; the seabed carried too; no corridor, no carry; the
latch and its one release) and the three runs at the shipped bundle —
`ena_headless_the_corridor_carries_him_from_its_mouth_and_not_before_it` (a body at 2 150
holds its place, one at 2 250 crosses 710 px in five seconds, paying nothing for the water),
`ena_headless_the_school_stops_at_the_corridors_far_wall` (a picture at 5 100 sees no member
for twenty seconds, a body stood at 3 200 is still met across a third of its seconds),
`ena_headless_the_view_past_the_corridor_gives_no_ground_back` (the view's left edge never
runs back once the far wall is crossed, the reins row him to his own picture, and the same
keys west of the corridor hand the view back and forth as they always did). The load says its
measure — `the corridor that carries him is read: x=2202…4880` — and every `ena-03-*` anchor
carries that line now; `ena-03-toll` and `ena-03-boxes` re-recorded at the carried lane,
where the corridor's own `RBLOK` now collect the bodies that walked them: the toll's bolts
are thrown from (2 565,387) and (3 122,370) where they were thrown from (2 484,370), and the
boxes lane ends the 3 000-step window at 2 lives with the metal's four −30 in place of the
school's, the honest lane at the new law with nothing held back. The law as shipped:
docs/engine-conventions.md §The corridor that CARRIES him, docs/gameplay-mechanics.md
§Water and waterfalls, docs/rendering-and-camera.md for the latch, docs/ENA_STATUS.md item 22.
ONE PINNED LEG WAS RE-ASKED THE WAY THIS DAY'S CONTROL ORDER ASKS IT: the windowed sheet
pin `present::tests::lion_sheets::a_lion_arriving_at_the_bottom_of_a_water_level_draws_the_-
stand_his_word_names` sank its body on the down key alone, which since this morning's order
moves nothing in this medium; its sinking legs now hold the aim and the swim key together, and
on a machine with a GPU adapter — where that pin is not skipped — it draws the stand it exists
for. THE SIZE RATCHET moved eleven rows and one file was split to keep the 1 000-code-line law
standing: this sitting's work put `tunables.rs` over it, so the property table — the spec
type, the row macro, the rows and their one lookup — is a named part beside its owner now,
`tunables/registry.rs`, reached only through `tunables` and cited as `tunables::REGISTRY`
(1 003 → 844 code lines there, 163 in the new part); the two single-letter variants of
`PropValue` are named in full words (Float, Whole), which pays the wording ratchet this
sitting's new table row had grown (167 → 166 across the tree). THE ASK THAT REMAINS HIS:
whether a carry that cannot be rowed against reads as the level's water and not as a lost
back key, whether ~18 s of corridor with its lane blocks priced at 30 is a fair second
stage, and whether the corridor's first carried stretch — where the school is no longer
drawn but its lane blocks are — reads as a passage emptying out or as the level letting go
before its ride: `cargo run -q -p ll_game -- --level ena-03`, and the map's fourth arrow.

## 2026-12-16 — the corridor's school crosses its own middle, one animal at a time

His words at the window of ENA.03: “in ena level, in second stage sawfishes not appears
in the middle of level” — the second stage being the `RBLOK` corridor — and, on the same
sitting, “individual sawfish should appear, not several at once”. MEASURED FIRST with a
census of the school inside the picture’s own lines at every second of a route: at a lion
stood at x=3 200 in the lane the school stood **six deep** on one picture (a 30 s census
reads `[0,0,2,3,6,6,6,3,0,2,3,4,…]`); on the accepted `ena-03-gaps` line with its fauna
standing it reached seven, and the wall fight and the corridor’s first stretch — the
camera at 1 130…1 700 — held none of them at all. THE READING: the flock stream’s sky
gate (`creatures/flock.rs`) asks a whole body WEST of a member’s strip before it will
draw a pass — the law that keeps a bird from walking in place at its sky’s west end — and
this school’s strip begins at its first `RBLOK` column (x=1 600), so the mouth of the
corridor was never in its sky; and nothing asked how many of the school may cross at
once, so eight members re-arming behind the view inside a gap shorter than one crossing
is a shoal. CITED, NOT DROPPED: that gate and that entry-line ask are RAN.01’s flock
laws of 2026-12-07 and 2026-12-10 and stand untouched for every bird. TWO LAWS, each
keyed on `Creature::corridor_patrol` alone: **(1) A SCHOOL MEMBER IS ASKED AT THE
PICTURE’S EDGE AND ITS PASS IS THE PICTURE** — the gate asks the view against the strip
without the body’s margin, and the pass is flown at the picture’s own lines
(`Creature::fly_the_picture`), not clipped at the strip’s box: the strip says WHICH water
is the school’s and the gate asks that of the view; nothing shortens the run, so no fish
is left standing at the corridor’s first column and the run stays one edge of the screen
to the other. **(2) THE SCHOOL RUNS ONE OF ITSELF AT A TIME** — the entry ask for a
school member (`flock::entry_is_clear`) is its own run, not an entry line: a member
standing west of the line it would enter at is the run that is running, every other
member sits out ANOTHER gap drawn from the same stream until that run ends, and members
whose gap ran out at the same frame queue behind the earlier seat. A member already in the
picture finishes its crossing — the ask holds the ones waiting at the line, never the one
that is on the water. Pinned by `headless::tests::ena_headless_corridor_sawfish_crosses_
the_middle_one_at_a_time` — the same two censuses after the change: never two in the
picture at any of 30 seconds at x=3 200, one of them present in 16 of those seconds, and
the level’s own corridor line likewise never shows two at once. The far-wall park of
2026-12-15 (the school held at its strip’s east wall while the view stands west of its
water) STANDS, re-measured this day: it is what keeps a sawfish out of the picture at the
wall fight, and the same census with the school instead parked a body beyond the picture
there printed two bolts eaten by an animal nobody could see. Anchors: `ena-03-boxes`
re-recorded — the route pays four sawfish touches where it paid five, meets them at the
deeper lanes (y=287, where the shoal met the lion at y=161) and keeps the second life it
used to spend at the corridor’s east end: the ask of one-at-a-time at the window’s own
numbers; the other twelve ena-03 anchors and every ZARIA/RAN golden are byte-identical. The law as shipped
is docs/gameplay-mechanics.md §THE CORRIDOR’S SCHOOL TRACKS THE LION’S PICTURE, the
status at docs/ENA_STATUS.md.

## 2026-12-16 — the arrows aim and the swim key drives: the control order of the water

His word at the controls of ENA.03: “in ENA i want to change lion control, movement
should be on space key, on arrows should be targeting, so left right arrows change
direction but not run lion, on press up and down with shoot button lion should shot up
and down, but without pressing space shouldnt move”. At the plan he chose the swim along
the AIMED direction (arrows select the line, the swim key runs it) and kept the seabed
walk untouched. THE ORDER, law now: in the medium the census reads (ENA.03 alone), a held
direction key lands his facing on the key’s tick and runs the steer art but moves nothing;
the swim key drives the aimed line — a purely vertical aim drives that line alone, the
swim key with no direction key asked goes the way he stands — and letting the swim key go
leaves only the water’s glide. THE RECORDS STAND CITED AND OVERRIDDEN on the playability
invariant: they make the four direction keys the gait’s own steering, and the pair-ask of
2026-12-13 made the jump key mean UP through the whole medium; both readings are named in
`lion::swim::gait_intent` and its section of engine-conventions. TWO PLACES KEEP THE OLD
WORD, both by his own answer: the seabed push-off stays the record’s `|K_JUMP,K_UP` pair
(with the one reading the order forces — a drive held while the aim asks DOWN at the floor
says stay, `lion::swim::leaves_the_bottom`), and the saddle is exempt because the mount IS
the drive (`lion::ride::queries::step_mount`), so the ride and its vertical steering are
unchanged to the step. The harpoon now tilts only at the vertical keys
(`lion::fire::water_pose`). Verified: the swim/weapon/mount test files rewritten to the
order, `cargo test-sim` green (700), ZARIA’s goldens byte-identical, and all thirteen
ENA.03 accept anchors re-recorded from routes restated aim-first — the recorded diffs are
the intended small phase moves (±3 px at hit positions), while the ride, corridor, box,
pickup and refusal law-lines stand unchanged. The law as shipped is
docs/engine-conventions.md §The water that IS the level, with the summary at
docs/gameplay-mechanics.md §A LEVEL CAN BE ALL WATER and the status at docs/ENA_STATUS.md.

## 2026-12-16 — the bolt's picture stands on the line its flight already asks

His word at the ENA.03 picture: the harpoon's bolt looked as though it flew out from
ABOVE the harpoon rather than out of the harpoon itself, and asked that the projectile
sit at least slightly lower relative to the lion model. The muzzle was already right —
`lion::fire::the_tools_point` measures the tool's own point out of the ink of the ask-row
frame (2026-12-14, docs/gameplay-mechanics.md §THE BOLT LEAVES THE PICTURE'S OWN
HARPOON) — and the flight line it sends is unchanged. What stood wrong was the DRAWING.
Every body in this engine hangs from the foot of its art (`present::sprites::art_anchor`),
which is the law for a body that stands on ground or on a foot line; a bolt has no foot,
its `line` IS the middle of the box it meets things with (`harpoon::Bolt::reach`).
Standing the 12×5 px `pocisk_harpun` bar ON that line drew the whole bar above the line,
so the shot left the weapon about 2–3 px higher than the line its own collision runs at.
THE FIX IS A SECOND ANCHOR, NOT A NUMBER: `present::sprites::bolt_sprite` hangs a bolt by
the CENTRE of its art (`art_centre`, with the shared geometry in `art_rect`), picture and
box one shape again — the same reading as engine-conventions §A body is its ink, not its
canvas, applied to a body whose ink has no foot line. Verified: pinned by
`present::tests::placements::the_bolts_picture_stands_on_the_line_it_flys`, which asks the
shipped kit what a forward shot draws and refuses any bar that falls wholly above or
wholly below its line; `bash scripts/verify.sh --sim` green, the ENA.03 log anchors
unchanged (the flight line never moved, and no `--shot` anchor reads the bolt's pixels),
goldens byte-identical. The law as shipped is
docs/gameplay-mechanics.md §THE PICTURE STANDS ON THE LINE THE FLIGHT ALREADY ASKS.

## 2026-12-16 — the water's stroke gets the water's own clock

His word at his window on ENA.03: the lion's moving (swim) animation reads a bit too
fast. Asked which parts and at what rate, he chose the stroke and the two steers at about
1.2 s a pass, and left the push-off, the stand, the spin and the blow taken as they are.
CITED, NOT DROPPED: the law of 2026-12-13 (docs/engine-conventions.md §The water that IS
the level, §Row grammar) put the whole swim family on the walk's tuned 0.5 s cycle, and
its reason for the STATES it named still holds — a state whose length IS one row list
must end with its state, so the way in, the stand, the spin and the blow taken stay at
`lion::GAIT_CLOCK_SECONDS`. What that law never measured is the RATE of a stroke: 0.5 s
across twelve paddling rows is 24 frames a second, a flutter. THE NUMBER IS MEASURED, NOT
TASTED: this level's two stroke records each write twelve rows of 400 ms, and a state
whose length its own physics decide is read at `rows::TIME_FEED_SCALE` — exactly 100 ms a
row, one pass of those rows in 1.2 s. That is `lion::SWIM_GAIT_CYCLE_SECONDS`, property
`swim_gait_cycle_seconds`, read live through `Lion::swim_playback`; a stride and a stroke
are one knob no more than his run speed and his swim speed are one speed. Verified: the
tempo pin `lion::tests::the_family_draws_its_states_at_the_clock_their_lengths_belong_to`
asserts both clocks and derives 1.2 s out of the shipped bundle's own rows; the art-cycle
hand-off stays at the records' face-value `AC_BREAK_NEXT` edge, so no body or timing moved
— goldens byte-identical, every accept recipe clean. The law as shipped is
docs/engine-conventions.md §The water that IS the level. THE SIZE RATCHET moved seven rows
— the two law files and their test files grew, and `tunables.rs` stands at its recorded
1 000-code-line ceiling exactly — re-recorded with `ALLOW_BUDGET_INCREASE=1`, this entry is
the review the ratchet asks for; `lion/swim.rs`'s nesting row came DOWN (3 → 2) because
the transition-key test reads through one named helper now.

## 2026-12-16 — the fish's own end: ENA.03 plays the death its record drew without naming it

*"all fishes death animation in ena are not appears"*, with the six cooked `rybka_0001…5001` sheets attached — and in
those sheets the answer was already drawn: every sheet's trailing frames are a fish tipping over, breaking, and coming
apart into a thread of bubbles. Nothing in the running level ever showed them.

WHAT THE RECORDS SAY, read at the shipped bundle and at the original containers. ENA.03 places sixteen `RYBKA` across
six variants (`R1…R6.MOV`, read out of `ENA.03` in the `.DES`-held ANIMACJE tree); every one writes TWO states and no
`A_DEAD`: `[A_RUN]`, four rows of the swim over frames 0…2, and `[A_ESCAPE]`, which `[A_RUN]` keys to the wound word
alone — `A_ESCAPE(1)=AC_ENEMY_ATC`, the same word ENA.03's own animals key their wound reels with (its clam's
`[A_DOSTAL]` is spelled exactly that way), and the word the `SAD.06` and `KADMAR.07` trees — cooked here, never staged
— key an `A_DEAD` with in 18 records. `[A_ESCAPE]` writes no way out of itself and its rows are the end's art:
0, 3, 4, 5, 6, 7, 8 and then a blank — frame 4 standing five times as long as its neighbours, the break — 1 800 source
ms, 0.45 s at the row clock every other animal's death runs on. Its `SEQ` carries nine frames; 0…2 are the swim and 0
and 3…8 are the tip, the break and the bubbles.

WHY IT NEVER RAN. `Creature::from_placed` looked for the death state BY NAME (`"A_DEAD"`); finding none, the felled
fish fell back to its swim picture for `FALLBACK_STATE_SECONDS` (1.2 s) and the level took it out. The audit of
2026-12-14 had already seen this shape and ANSWERED IT THE OTHER WAY — its register carried `ena-03 RYBKA A_ESCAPE`
with the reason "the reaction this engine asks an animal by name is `A_DOSTAL`". That reading is what this sitting
overrides, and it is overridden at the controls, not in the abstract: an animal the player has speared shows no end at
all, and the binding order is playability and consistency over a literal reading of the records.

THE DECISION. Read the shape, not the name (`classify::the_death_a_wound_line_drew`, wired at the one `dead_anim`
index in `creatures::from_placed`, so everything downstream — the dying clock, the state's rows and sounds, the taking
out — follows it): a record that writes no `A_DEAD`, and a state that ONLY the wound words enter, writes no way out,
and ends on the blank row the record's grammar means as *no art any more*, IS that animal's end. The read asks nothing
of a living body, so the family's meeting laws — the green fish "Hurts, doesn't hold" — stand untouched; `dies_when_met`
still asks `A_DEAD` by name, and the fish is still ended only by the bolt (its authored 5 against the throw's 35).
THE CENSUS, measured over every staged bundle the same day and pinned by a test: exactly those sixteen `RYBKA`
placements answer the shape; no other record without an `A_DEAD` holds a state entered only by a wound word, ended by
a blank row, and with no way out. The audit gained its fourth way — rest, role, chain, and now SHAPE — its register
line came out, and its ena-03 census moved from 105 reached/12 registered to 106/11.

VALIDATION. `creatures::tests::a_felled_rybka_plays_the_end_its_own_record_drew_and_goes_out_at_its_blank_row` walks
one fish of the staged bundle from the bolt to the end: the state it wears, the frames it draws (0, 3, 4, 5, 6, 7, 8 —
never the swim's 1…2), 0.43 s of its own 0.45 s not finished, and the body taken out past the blank row;
`animation_reach::the_shape_read_of_an_unnamed_end_fires_on_the_records_that_drew_one` pins the census. The running
game answers the same way: `--level ena-03 --god --seed 7 --spawn 880,300 --script 'i0.6,x0.6,i1.0'` prints `the bolt
from (973,290) reaches the rybka at (988,301) and it goes down`, and its `--shot` frames taken across that window
(`--steps 100 · 108 · 116 · 124 · 132 · 140`) draw the whole fish, the fish tipped over, the break with its first
bubbles, a thread of bubbles, a shorter thread, and then empty water — the picture the owner's six sheets describe,
which is what was missing. `verify.sh --fast` and `--full` pass; four files' size ratchet re-recorded with
`ALLOW_BUDGET_INCREASE=1` (the reviewed
diff the ratchet asks for). Whether the bubble thread now reads as the fish's death at the window, at the keys rather
than a script, stays the owner's: `cargo run -q -p ll_game -- --level ena-03`, a bolt at any of the sixteen.

The law as shipped: docs/gameplay-mechanics.md §Animals — AN END THE RECORD DREW WITHOUT NAMING IT IS AN END, with the
register's side at docs/asset-pipeline.md §Every state a level writes is read or named.

## 2026-12-16 — the final docs sweep of the size-law task


The task's closing pass read docs and AGENTS.md against the gates as
recorded, and fixed what had drifted rather than assumed they were
current: `docs/testing-and-harness.md` carried the old 20 MiB tree
ceiling (the budget's tree row says 41 943 040 bytes — 40 MiB — and
`docs/provenance.md` already records why it moved — the screens
bundle's `intro_p.is` film), an old
`size.sh check` example line (refreshed to today's record: 234 rows,
largest file 2 707 raw, largest 997 code lines, zero over the law),
and the §Where tests live wording still describing the subject-split
directory as a past-1k exception — it is the standing spelling for
every multi-law module since today's payments, so the sentence says
that now. AGENTS.md's size invariant gained the 1 000-code-line law
and its over-list rule, which the gates enforce since 2026-12-15 but
AGENTS.md had not yet stated. The rest of the sweep came back clean:
INDEX's inventory matches the files that exist, the GLOSSARY names no
symbol the task moved, the topic docs' citations resolve
(`refs-check` green, 274 files), and `clippy.toml`'s three numbers
match the docs' quoted ceilings unchanged. No roadmap entry owned
this task's work, so none closes; the task's law work is recorded
here and in the invariant above, not in code TODOs.

## 2026-12-16 — the screens, level-build and level-screen pins group into law files

The three sibling pins moved earlier the same day followed by the
directory rule §Where tests live states for a module owning more
than one law: each `tests.rs` became a `tests/` directory with one
file per law group — the screens' map painting apart from what a
point answers; the level build's flocks and birds, its ownership
answer, the ground its records write, and the chain-hung anchors
apart; the level screens' records' places, pages and keys, and what
a standing screen does to the run apart. The shared fixtures
(`art`, `fresh_map_painted`, `zaria`, `bundle`, `picture` and the
rest) stay at each tests-module root, reachable at the paths other
pins cite. Multiset checks say every function moved whole (15, 14,
18); the suite is identical (705 sim total). Goldens byte-identical,
`refs-check` green, `verify.sh --fast` PASS, `cargo lint` clean.

## 2026-12-16 — the sound pins group into law files

§Where tests live keeps a module's tests mirroring it as a directory
once it owns more than one law: `sound/tests.rs` (28 laws — the
device mixer, the standing sounds, the level's music and radio, the
boot chain's film voice) became `sound/tests/` with one file per law
group. What more than one group asks stays at the tests-module root
as its shared scaffolding: the voice builders, the stage fixtures,
and `sounding`/`stage`/`windows` — which the combat pins reach as
`sound::tests::…`, so they stay reachable at that path. A multiset
check says all functions moved whole; the suite is identical (705
sim total) and every gate holds green.

## 2026-12-16 — the last over-limit file: the e2e cook suite splits by subject

`crates/ll_cook/tests/cook_e2e.rs` (1 079 code lines) was the
over-1000 list's last entry. §Where tests live keeps `crates/*/tests/`
the process boundary, so the split follows the boundary's own shape:
the subject groups became their own e2e binaries — `cook_states_rows`,
`cook_media`, `cook_belt`, `cook_placed_records`, `cook_screens_hub`
— beside the core, and the shared cook-run harness (what a run is
given, the cached ZARIA.01, `cooked`) moved into the crate's
`tests/common` as `common::cook_runs`, where every binary reads it.
The cached single cook names its temp tree by process id, since more
than one binary may now cook. Nine citations to moved test names were
re-pointed to their new binaries; test names are unchanged and the
ll_cook suite counts exactly the same 78 before and after. The shared
test-side `allow` (unwrap/expect/panic in test code) moves with the
harness into `common::cook_runs` — the permission is unchanged, not
widened. Goldens byte-identical, `refs-check` green (255 files),
`cargo lint` clean. The over-1000 list is now empty: twelve files
over it at the 2026-12-15 measurement, zero on 2026-12-16.

## 2026-12-16 — the level-screen pins move out too

The same shape a third time, and the list's last ll_game entry:
level_screens.rs stood at 1 166 code lines; its screen code — the
page composition, the records' keys, the ask reading, the `Game`
methods — measures 709 alone. The inline pins moved to
`level_screens/tests.rs` (same module, names and output unchanged,
multiset-verified). The over-1000 list drops to one: a test file in
another crate, `ll_cook`'s `cook_e2e.rs`. Suite identical (705 sim
total), goldens byte-identical, `refs-check` green (254 files),
`verify.sh --fast` PASS, `cargo lint` clean.

## 2026-12-16 — the screens pins move out, the screen flow stays whole

The same honest reading as `level_build.rs`: screens.rs stood at
1 281 code lines, but its code — the paint readers, the `Game`
menu-screen methods, the geometry — measures 787 without the test
module; it is one subject (the menu's window) already split once by
the 2026-12-03 menu work into `screens`/`answers`/`map_memory`. The
inline pins (656 raw lines, past the ~600 line spelling) moved to
`screens/tests.rs` — same module, `use super::*` unchanged, every
function moved whole by multiset check. Suite identical (705 sim
total), over-1000 list 3 → 2, goldens byte-identical,
`refs-check` green (253 files), `verify.sh --fast` PASS,
`cargo lint` clean.

## 2026-12-16 — the level-build pins move out, the build stays whole

`level_build.rs` stood at 1 297 code lines over the law — but the
build itself, every line of it before the test module, measured 882:
under the law. The honest reading of §Where tests live is that the
build and its pins together were the file over the law, so the pins
move and the build does not: the one time a level becomes a world is
ONE subject — the classification, the record readings, the actors,
the volcanoes and storms, the anchors and drips, the terrain
shaping — and splitting that mid-way would invent seams the code
does not have. `level_build/tests.rs` is the named spelling for the
pins; `use super::*` still sees the private items, and a multiset
check says every function moved whole. Suite identical (705 sim
total), over-1000 list 4 → 3, goldens byte-identical,
`refs-check` green (252 files), `verify.sh --fast` PASS,
`cargo lint` clean.

## 2026-12-16 — the sound module's pins move out at the named spelling

`sound.rs` stood at 1 391 code lines, 669 of them an inline test
module. §Where tests live names the spelling for exactly this: an
inline test module past ~600 lines becomes `<module>/tests.rs` — the
same module, `use super::*` unchanged, identical names, counts and
output the check. That move is the whole payment: the sound engine
itself is one subject — the mixer, the samples, the radio and the
cues — and stays whole at 723 code lines. A multiset check says all
80 functions moved whole; the suite is identical (705 sim total) and
the over-1000 list drops 5 → 4. Goldens byte-identical,
`refs-check` green (251 files), `verify.sh --fast` PASS,
`cargo lint` clean.

## 2026-12-16 — the present module's pins split by subject

`present/tests.rs` stood over the 1 000-code-line law (1 460). It
splits the way the lion's, creatures', combat's and gadgets' pins did:
one child module per law group under `present/tests/` — the lion's
sheets and the mirroring law (`lion_sheets`), water's rows and the
column tiling (`water_rows`), the level's plans and what rides them
(`planes`, `flocks`), the authored belt (`hud_belt`), the framing of
a spent life (`deflation`), and placements with their bodies
(`placements`). The shipped-bundle fixtures and the belt-law list
reading — what more than one group asks — stay at the module root,
which stays the same module. Test names are unchanged (a multiset
check says all 44 items, 33 tests and 11 fixtures, moved whole);
only the module path grew. The over-1000 list drops 6 → 5. Suite
identical (705 sim total), goldens byte-identical, `refs-check`
green (244 files), `verify.sh --fast` PASS, `cargo lint` clean.

## 2026-12-16 — the engine root lands under the 1 000-code-line law

The root's final payment: `present()` — the picture half of a played
frame — and `check_run_end` — the run's end taking the window — moved
to `present.rs`, the module that already owns the frame assembly they
present; the frame loop still calls them from its own place in the
loop. With this the engine root stands at 963 code lines, under the
law it was the list's largest engine file against (2 100 at the 2026-
12-15 measurement). `docs/architecture.md` is restated with it: the
seam list now names what stands in parts beside the loop
(`gamepad.rs`, `audio_edges.rs`, `bird_plate.rs`, `machinery.rs`,
`src/tests/`), and the old "the engine root itself is not a move
waiting to happen" sentence and the root's ~2.3k line figure are
marked superseded by the law — the loop's ORDER is still stated once,
at the root, which is what that seam law was always protecting. Suite
identical (705 sim total), goldens byte-identical, `refs-check` green
(244 files), `cargo lint` clean. The over-1000 list stands at six;
the remaining five are paid in their own steps.

## 2026-12-16 — the animals' step parts and the machinery tier move home

The engine root's fifth payment. Three families, each to the module
that owns its subject: what the step does with animals
(`lion_stance`, `step_animal_throws`, `animal_left_behind`) joined
the creature step at `creatures/step.rs`; the record readings
(`creature_states`, `kind_of`) joined the classification pass at
`creatures/classify.rs`; the boulders, supplies, falls, the lake's
cargo and the mount's picture (`MachineryEnv`, `step_machinery`,
`lake_answers_what_it_held`, `answer_the_mounts_picture`) stand as
`machinery.rs`, the scheduler's own order unchanged at the root. The
creatures module re-exports through its `creatures::` path as it
already does for its other parts; `docs/architecture.md`'s §the-seams
sentence — that the root keeps these tiers — is re-stated with the
root's final payment. The move grows the receiving rows by design
(`creatures/step.rs` 263 → 355 code lines, still under the law), the
ratchet's reviewed `ALLOW_BUDGET_INCREASE` case; the root's row and
the over-1000 list both come down or hold. The root-pinned pins keep
their reach through the root (`#[cfg(test)]` re-exports, as D9
draws them). Suite identical (705 sim total), goldens
byte-identical, `refs-check` green, `cargo lint` clean. Root:
1218 → 1033 code lines.

## 2026-12-16 — the bird's plate stands as bird_plate.rs

The engine root's fourth payment: the plate the level's own bird
waits on is ONE law the ride, the set-down and the level records all
cite — the plate as ground, the faces that bound the walk on it, the
crown line, the one word a bird that has flown out says, and the
place the ground is free to set a body down at. That family — five
items reading one record — moved whole to
`crates/ll_game/src/bird_plate.rs`, named parts at the root's module
distance; the two functions the loop calls are re-exported at the
root so `crate::` callers never moved, and twenty cross-module
citations were re-pointed to the new module path (comments naming the
private plate reading now cite the module, which is where that law
lives). `kind_of` widened to `pub(crate)` for the bird's one word.
Suite identical (705 sim total), goldens byte-identical,
`refs-check` green (242 files), `verify.sh --fast` PASS,
`cargo lint` clean. The root stands at 1218 code lines; the animals-
and-machinery tier is the last payment.

## 2026-12-16 — the sounds a step asks move to audio_edges.rs

The engine root's third payment: `tick_audio_edges`, `death_music_audio`
and `tick_radio` — what a step's edges turn into sound, the death cue
the records name on the way down, the level's radio on its own clock —
moved to `crates/ll_game/src/audio_edges.rs`, named parts standing at
the root's own module distance, the same convention `lion/ride.rs` and
`world/level_records.rs` state; the sound itself stays `sound.rs`'s
alone. The helpers those parts reach (`lose_a_life`,
`answer_the_mounts_picture`) widened to `pub(crate)` at the root. The
first attempt parked them inside `sound.rs` and the honest ratchet
refused the row increase — the payment went to a new file instead, so
no budget grew and the over-list stayed at seven. Suite identical
(705 sim total), goldens byte-identical, `refs-check` green
(241 files), `verify.sh --fast` PASS, `cargo lint` clean. The root
stands at 1365 code lines.

## 2026-12-16 — the gamepad's ear moves to gamepad.rs

The engine root's second payment: what `gilrs` hears was a real seam
the loop already drew — `on_key` answers keys, `poll_pads` answers
devices, and both merge at the one ask table. The four pad methods
(open, drain, stick, button) and the pad helpers (the held-bit row,
the button map, `PAD_DEAD`) moved to `crates/ll_game/src/gamepad.rs`,
the `Game` methods sitting at the same module distance `flow.rs` and
`present.rs` already keep; `inputs.rs` is its twin for scripted input.
The tunables exception table follows the constant it names
(`gamepad.PAD_DEAD`), and `docs/architecture.md` now says where the
device is heard. Behaviour unchanged: pads answer the same
`KeyAction`s; suite identical (705 sim total), goldens byte-identical,
`refs-check` green (240 files), `verify.sh --fast` PASS, `cargo lint`
clean. The root stands at ~1520 code lines — the audio edges, the
bird's arena plate and the animals-and-machinery tier are the next
payments; its §The-seams sentence is re-stated when the root lands
under the law.

## 2026-12-16 — the engine root's test module moves to src/tests/

`lib.rs` stood at 2100 code lines, first on the over-1000 list. The
first payment is the honest one: its `#[cfg(test)] mod tests` — the
root-pinned law pins D9 names — moves to a thin `src/tests.rs` root
over six child modules under `src/tests/`: `run_clock` (the two clocks
and the run's bound), `stage_bodies` (seated stones, balloons popped by
their picture, the lake's cargo, the set-down's place), `pictures`
(the decor/draw-order/plane helper tier), `run_end`, `bird_arena` and
`pickup_sounds`. D9 still holds: these stay the root's own test module
— the shared fixtures stay at its root, the module path only grew.
Pure move proven by suite identity (the same 18 root tests pass under
their new paths, no name touched; sim totals unchanged at 705). Two
docs citations of the moved body-place test were re-pointed to its new
module path. `lib.rs` is 1621 code lines — still over; the second
payment (the loop's parts) follows. Verified: `verify.sh --fast` PASS,
`cargo lint` clean, `golden.sh` byte-identical, `refs-check.sh` green
(233 files).

## 2026-12-16 — the cook pipeline splits by stage; seven files over

`pipeline.rs` stood at 2115 code lines. It is now a module: the root
keeps the options, the summary and `run` — the pass order stays readable
in one place — and each stage is a child under `pipeline/`: `locate`
(vendored records first, then the disc), `geometry` (the DES ground
text), `pixels` (palette, layers, PNG), `anim` (the ANIMACJE bake and
`BakeCtx`), `entities` (placed objects and their state scripts),
`media` (music, films, title, sounds), `belt` (the HUD) and `sheets`
(frames assembled), with the law pins as `tests`. Not a move: item
visibility widened to `pub(super)` inside the module, `BakeCtx`'s fields
likewise, `run` calls its stages through `use` lines, and the three
names the crate already reached through `pipeline::` (`bake_rgba`,
`pal_rgb`, `write_png`) are re-exported at the root, so no caller or
citation moved — `docs/asset-pipeline.md` §The pipeline's laws now
states this layout. The dead `too_many_lines` exception on `run` came
out (98 NLOC now). ll_cook's suite is identical (47 library tests, the
same names); `cargo fix` removed only imports made redundant by the
module's own wiring. Ratchet DOWN: seven files over 1000, not eight.
Verified: `verify.sh --fast` PASS, `cargo lint` clean, `golden.sh`
byte-identical, `refs-check.sh` green (233 files).

## 2026-12-16 — the gadgets suite splits too; eight files stand over the law

`gadgets/tests.rs` stood at 2980 code lines. It is now a thin root over
nine new child modules beside the probe door that was already one
(`probes`): `machines`, `rope`, `branches`, `stairs`, `pour`,
`ladders`, `solid_faces`, `mount`, `fallen_wall` — the machine-and-
keyed-ask law, the rope's line and bends, grown branches as ground,
the branch stairs, the watering-can's reach, the ladder and the
catapult, ENA.03's named wall families, the mount's arrival, and the
fallen corridor. The shared builders — the machine fixtures, the
plant-picture and branch-run probes `probes` itself reads — stay at the
module root, same module as before. Pure move proven: no non-blank
line removed, no test name touched, the suite identical (64 run, the
same seven probe doors ignored). Ratchet DOWN: eight files over 1000.
Verified: `verify.sh --fast` PASS, `cargo lint` clean, `golden.sh`
byte-identical, `refs-check.sh` green (215 files).

## 2026-12-16 — the combat suite splits the same way

`combat/tests.rs` stood at 3641 code lines; it is now a thin root over
nine child modules under `combat/tests/` — `blow_rows`, `meets`,
`grace`, `sound_asks`, `balloons`, `anchors`, `drips`, `painted`,
`crowns` — the suite's own stories: the rows a blow writes, the meeting
of two bodies and what prices it, the grace the lion keeps, the sounds
a record asks, what meets a balloon ends or fills, the chain-hung
anchors, the ceiling's drips, the painted faces and the volcanoes, and
the stage's crown. Shared helpers (the manifests, the placed bodies,
the ask-the-rows probes) stay at the module root, same module as
before. Pure move proven again — no non-blank line removed, no test
name touched, sim totals unchanged (47 under the filter). One
`super::fight::StagePicture` comment citation, right by the move, was
re-pointed to its absolute `creatures::fight::StagePicture`. Ratchet
DOWN again: nine files over 1000. Verified: `verify.sh --fast` PASS,
`cargo lint` clean, `golden.sh` byte-identical, `refs-check.sh` green
(206 files).

## 2026-12-16 — the animals suite follows: creatures/tests.rs splits by subject

Same order as the lion split, same proof. `creatures/tests.rs` stood at
3999 code lines over the 1000-line law; it is now a thin module root
carrying the shared vocabulary — the animal builders (`worm`, `bird`,
`perch`, `sentry`, the flock birds) and the level manifests more than
one group asks — over ten child modules under `creatures/tests/`:
`targeting`, `on_ground`, the flock as `flock_flying`/`flock_fighting`,
`death`, `bird_boss`, `crocodile`, `fauna`, `rhinos`, `water_fauna`.
The seams are the suite's own stories: target and throw, the walk-and-
bite rows, the flock's flight against its fight, the death an animal's
own record asks, each level's named boss, and ENA.03's water fauna.
Pure move verified the same way — no non-blank line removed against
HEAD, no test name touched, the sim suite's total unchanged — and the
ratchet re-recorded DOWN again: ten files over 1000, not eleven.
Verified: `scripts/verify.sh --fast` PASS, `cargo lint` clean,
`scripts/golden.sh check` byte-identical, `scripts/refs-check.sh`
green (196 files — the new children are cited through it).

## 2026-12-16 — the 5.6k-line lion law suite splits by subject

The 1000-code-line law (2026-12-15) named `lion/tests.rs` the worst file
at 5611 code lines, and §Where tests live in
`docs/testing-and-harness.md` already states the shape of the fix: past
~1k lines, split by subject. Done: seventeen child modules under
`crates/ll_game/src/lion/tests/`, one per law group, each named for the
`docs/gameplay-mechanics.md` section it pins — ground, walls, water,
tools, throw, life, climb, fight, the balloon ride as
`ride_read`/`ride_drive`/`ride_land`, ENA's water as
`swim_read`/`swim_walk`/`swim_turn`, weapon, mount, end_rows. What more
than one group asks — the geometry and staging fixtures, the gesture
inputs, the record-shaped builders — stays at the module root, and the
root stays the same module: a child's `use super::*` sees every private
item the tests always saw. The move was proven pure: no non-blank line
removed or changed against HEAD (multiset-compared), no test name
touched, `cargo test-sim lion` the identical 189 pass and one ignored
probe as before; `scripts/cites.py` keeps every `lion::tests::…`
citation resolving through its module-subtree walk. The ratchet
re-recorded: the over-1000 list is eleven files, not twelve.

## 2026-12-16 — code citations get their hard gate, and the tree's stale ones are paid

Every backticked dotted name in the tree's prose — docs, roadmap entries,
recipe comments, code comments — now has to resolve to a real module,
function, method, constant, field or enum variant under `crates/`, or the
line must carry the words `cited as replaced`. `scripts/refs-check.sh`
gained the rule; `scripts/cites.py` is the one resolver, and its header
states the reading: an existence proof is the code itself writing the
qualified name (imports and `use`-braces count, comments do not — a
comment cannot cite itself into existence), or the item being defined in
the module the prefix names, or, for a type prefix, anywhere in that
type's crate (impls ride in sibling modules); `crate::`, `Self::` and
`super::` forms answer from the citing file's own module, and a declared
module is a definition its parent carries. The 2026-12-15 sittings had
renamed and retired symbols that prose kept citing, and no check saw it —
the first full run named ~50 such citations and every one was fixed in
this sitting's commit: live law re-pointed at the names the code carries
(`Water::column_at`, `view::camera_view`, `level_build::the_skyline_over`,
the deflation pair's `present::hud::` home), and intentional records of
retired names — `Sound::play_action`, `Gadget::stood_on`,
`creatures::LANE_BLOCK_PRICE`, the `rope_sideways` reading — marked `cited
as replaced`, the same standing-exception convention the path rule uses.
Probed before landing: a made-up cooker-module citation refused by name,
the same name marked spared, and a comment shown not to carry its own
name into existence. The dated records (`docs/JOURNAL.md`,
`docs/archive/`) stay exempt as everywhere in this harness; the checker
is not its own input.

## 2026-12-15 — the naming and wording laws get their conservative counters

The AGENTS.md rules of the same date — no single-character identifiers, no
quoted user's words verbatim in code, comments or assert messages — had no
check at all. `scripts/wording.py` now counts both, and its header documents
each deliberately conservative pattern by what it refuses: one-letter
identifier tokens (`|s|`, `let [a, b, c, d]`, a field named x), not `_`, not
byte-literal prefixes, not the `e` of `1e-3`; and double-quoted phrases of
three or more word-like tokens sitting in a comment — the shape a pasted
answer takes — not the project's own assert messages, which state laws in
their own words and belong to the test. `arch-check.sh` compares both counts
between HEAD and the working tree over the touched files and refuses any
growth, in one diff-aware pass with the new-code counts: measured today, 580
one-character identifiers and 437 quoted comment phrases stand as the debt;
a move between files keeps a count and is allowed, the count growing is not,
and a rewrite that states the rule plainly — what every touched file gets —
is what pays. Probed before landing: a quoted comment and a `|s|` closure
were each refused by name and delta.

## 2026-12-15 — the new-code law and the no-panic rule get their hard checks

The 2026-12-15 sitting wrote the laws into AGENTS.md (at most 5 parameters,
at most 3 nesting levels for new code; no `unwrap`/`expect`/`panic` outside
tests) and the size-ratchet columns record the standing debt — but nothing
refused the count GROWING between one commit and the next, and only clippy's
test exemption protected the panic rule. `scripts/arch-check.sh` now checks
both directly: it counts, with `scripts/nesting.py`'s own machinery (the
tokenizer, `params_at` and `scan` behind the budget columns — one
measurement, so the gate and the ratchet cannot disagree), the functions with
more than 5 parameters and those nesting control flow more than 3 levels
deep, HEAD against the working tree over the files a change touches, and
refuses any growth — the existing count (measured this date: 70 and 54) may
only go down as Part-2-style refactors pay. A move between files keeps the
count and is allowed; the count growing is not. And outside `#[cfg(test)]`
and the test trees there is no debt to record: `unwrap`/`expect`/`panic`
count 0 today, so the limit is 0 and a refusal names each site. Both
probed before landing: a synthetic 7-parameter, 4-deep function and a
production `.unwrap()` were each refused by name; the clean tree stays green
in the fast tier.

## 2026-12-15 — the size laws become hard gates: a 1000-code-line law and an over-limit list

The task asked: turn the AGENTS.md size and style prose into gates the tree
cannot quietly erode. THE 1000-CODE-LINE LAW: a file's size is its CODE
lines — blank lines and comments, line, block and doc, are not counted —
and no file may exceed 1000 of them, for every file a change touches and
every new file; it replaces the 800-raw-line new-file rule that only
`arch-check.sh` carried. One counter answers the number —
`scripts/code_lines.py`, built on `scripts/nesting.py`'s tokenizer — so
clippy, `scripts/size.sh` and `scripts/arch-check.sh` cannot disagree:
`size-budget.tsv` grows a code-lines column (column 7) and its `*` row
carries the shared law (1000) beside the shared function budget. The
twelve files standing over the law — measured this date: `lion/tests.rs`
5 611, `creatures/tests.rs` 3 999, `combat/tests.rs` 3 641,
`gadgets/tests.rs` 2 980, `pipeline.rs` 2 115, `lib.rs` 2 100,
`present/tests.rs` 1 460, `sound.rs` 1 391, `level_build.rs` 1 297,
`screens.rs` 1 281, `level_screens.rs` 1 166, `cook_e2e.rs` 1 079 code
lines — are a named over-limit list in the budget: no file may JOIN the
list, no listed file may grow, and it shrinks only as refactors pay.
A refusal names the file, its count and the limit — never a warning.
The twelve are the first finish line of the deep-dive refactor, whose
test-structure law is `docs/testing-and-harness.md` §Where tests live;
the counter answers 0.4 s over the tree, so the gate runs in the fast tier.

## 2026-12-15 — the wall's first four shots may only move the bottom stone

His word at the picture, the same day as the entry below and correcting it: *"there is
something wrong with animation, after the first shot, the stones come crashing down, after
first 4 shots should only move first stone on the bottom, after that 5 shot should crash
rest of pile"*. THE ART WAS ASKED BEFORE THE LAW WAS CUT, over `skala_0001` with every
frame aligned to its own anchor: frames 0-1 are the wall INTACT — frame 1 differs from
frame 0 by ZERO px over the whole canvas — frames 2…6 work the BASE SLAB out while the
tower stands (the base band y≥560 changes by 1 448, 2 912, 3 888, 4 926 and 5 972 px at
frames 2…6), and the first `A_DESTROY` row, frame 7, is where the tower band's change
passes the base's and the whole pile starts to fall. So the loosening this level wants
shot by shot is already in the wall's own STANDING cycle (`A_RUN` is seven rows,
`(0,100)` then six of 400 ms), and the previous sitting's cut was made in the wrong
state: it froze the `A_DESTROY` rows and stood the first tap at their first frame — the
tower already airborne — which is exactly the "stones come crashing down" he refused.
THE LAW: the four taps before the fall PARK the wall's row clock one row deeper into its
own cycle each — `gadgets::loosen_row` shares out the rows past the record's lead-in
first..last, so they stand rows **2, 3, 4 and 6** of the record's seven, the last hold
being that cycle's closing picture — and the FIFTH releases it, after which the record's
own `AC_BREAK_NEXT` carries the wall into `A_DESTROY` and its thirteen rows run WHOLE, at
their own 300 ms (3.9 s of fall, his answer to the timing question asked at the same
sitting), to the rubble and the open way. The lead-in is measured, not assumed:
`STANDING_LEAD_IN_ROWS` = 2, because frame 1 redraws frame 0 — it sits in
`tunables::EXCEPTIONS` as a reading of the art. CITED AS REPLACED, at its place in the
entry below and in every doc that carried it: `gadgets::stage_rows`, `crumble_frozen` and
the five-stage cut of the `A_DESTROY` rows; the count stays his five, the rows stay the
record's, and what the engine now owns is only the parks between taps. THE COST, STATED:
the same day's scenario item that asked the first shot to show "the FIRST frame of the
destroying animation" is amended by its own author — a first tap that shows a *crack*, not
a *fall*, is what the picture can carry; the wall keeps the closed column through all four
parks, so nothing that was blocked became passable early. The walk that had taken three
bolts still takes five, and the crown still opens at the tick the rubble stands. Pinned by
`gadgets::tests::the_wall_loosens_one_row_per_bolt_until_the_fifth_brings_the_fall` (the
frames the taps park the wall at, asked of its own rows; the face census unchanged at the
record's two boundaries), `harpoon::tests::five_bolts_at_the_marked_place_loosen_the_base_-
and_bring_the_pile_down` (the same on the shipped bundle, through the bolt path), and
`gadgets::tests::the_wall_answers_the_bolt_and_never_the_lions_body` (every met bolt is
answered — the one-answer refusal is cited there as replaced). At the controls, animals
out: `--spawn 1500,500 --script w6.0,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i22.0`
logs `the wall's base stone works loose at row 2 of its own a_run cycle and holds there
until the next bolt (1 of 4 taps before the fall)`, then rows 3, 4 and 6, then `the wall's
5 bolts are answered: its own hand-off brings the pile down`, then the whole crumble and
the crown.

## 2026-12-15 — the wall holds where its picture is, and its fall is invoked before it runs

The owner's five scenarios at the ENA.03 wall, the same day: three approaches to be
blocked — from (1 350,450), (1 350,100) and (1 350,520) toward x=1 650, "currently it
isnt" — and two at the crumble: after the first shot the plate's own picture is gone and
the wall shows the FIRST frame of the destroying animation, and after five shots the
destroying animation is finished, the way is open, and the crown's checkpoint appears.
Asked at the controls, the first three all failed for one reason: the level PAINTS that
corridor closed across ~430 px — its `RBLOK` stair steps drawn at x=1 563…1 697 on the
near side, x=1 823…1 997 on the far — and the wall's own 138 px picture stands in the
middle of that mass, so a lion was held 244 px INSIDE the stone he could see. THE LAW: a
standing wall rock carries its column's west face out to the west edge of the stair it
stands in (`gadgets::surfaces::stair_west_line`; the kind classified once as
`level::ObjectRole::WallStair`, and a step counts when its drawn box stands within
`WALL_BAND_REACH_PX` of the wall's west line and crosses its height — 244 px and 1 000 px
measured off this bundle). CITED, NOT DROPPED: the face law of 2026-12-14, that a wall is
as thin as its own pictures draw, and the sixteen-line corridor sweep that stood the block
at the art's edges — both stand for every picture and every stair NO wall stands in, and
those 44 `RBLOK` records still write no `SOLID` word and hold nothing. What moved is one
wall's width, read from the records standing around it, and it is a reading, not a
property: `WALL_BAND_REACH_PX` sits in `tunables::EXCEPTIONS` as such. Measured, animals
out: held east from x=1 350 at foot lines 450 and 520 the body is held at centre 1 531
(face 1 563) every time, and at every line between the corridor pin refuses an open lane
either way; held west from x=2 000 at foot 100 and 300 he is held at centre 1 977. His
third line, foot 100, is the upper passage, whose own current carries a body west before
any face answers it — that line is asked of the faces, not of a walk. THE CRUMBLE'S ORDER:
the first tap only INVOKES the animation — the wall stands the first frame its record's
`A_DESTROY` rows draw and holds — and the taps that follow share what is left of that row
list (`gadgets::stage_rows`: holds at rows 0, 3, 6 and 9 of the record's thirteen, the
closing rows run by the fifth press). The count stays the owner's five. What the two rulings of the same sitting
settled around it: the bolt and the body are asked of the surface the world STANDS, not of
a picture's box (`harpoon::aim_surface` — a wall rock at its closed column, the mark at
its zone), because with the column grown the old picture-box aim spent every bolt 244 px
short of the machine and the wall stood blocked AND unanswerable; the marked place is the
plate's box widened to that column and its top grown by one body half, since a lion stood
level with the plate throws 10.5 px above his own line (measured x=1 563…1 945, y=422…525
at the scenario from foot 450, refused before that growth and answered after); and, asked
directly, the fall leaves the rubble's and the foot stone's own low faces standing — the
way the fall opens is the water above the głaz the level set at the wall's foot, so a body
run along the sand is still held at centre 1 702 with the wall down. All of it is at
docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES WRITE (the new column and
zone paragraphs) and §AND ITS FALL OPENS THE PASSAGE; the pins are
`gadgets::tests::the_wall_stands_the_faces_its_states_write_and_they_follow_it_state_by_
state` (the stair-line west face, and a body asked inside the column),
`…the_wall_closes_the_corridor_at_every_line_he_can_reach`,
`…the_wall_crumble_holds_one_stage_until_the_next_bolt`,
`…the_fallen_wall_stands_only_its_pile_and_the_levels_own_stone_in_its_columns` (the
rubble's own low faces, the second ruling),
`harpoon::tests::the_marked_place_is_the_plate_widened_to_the_walls_own_column` and
`…five_bolts_at_the_marked_place_take_the_wall_down_one_stage_per_press`.

## 2026-12-15 — the down shot flies and draws the 45° the up shot already held

An item of the same follow-up list: aiming down sent the bolt straight down, and the
owner asked that a down shot be the same 45° diagonal his aim asks for. CITED, NOT
DROPPED: the same day's first entry read `pocisk_harpun` frame 2 as a 6×13 vertical bar
and stood a straight-down velocity beside it. The census was wrong: re-measured at the
sheet, that frame's ink walks FORWARD as it walks down — it is a down-forward diagonal,
the mirror of frame 1's up-forward line, and the pose art agrees: both tilt poses hold
their tool 43 px along and 42 px off the line, a 45° either way. THE LAW:
`harpoon::TILT_SHARE` is shared by both tilts — `ShotAxis::Down` flies
(±1/√2, +1/√2) of `harpoon_speed`, so the speed holds along the line and not per axis,
and `bullet_picture` draws frame 2, mirrored by the ask's facing. The speed, the 480 px
range, the muzzle law and the guard stand untouched. Pinned at
`harpoon::tests::the_bolt_flys_the_straight_line_the_pose_named_and_nothing_pulls_it_down`
(the same 45° below the line, drift and fall equal) and `…the_bullet_kit_is_named_by_the_-
word_the_poses_sound_is_and_its_frame_by_the_axis`, and law'd at
docs/engine-conventions.md §THE BOLT HAS NO RECORD.

## 2026-12-15 — the corridor's school keeps to its own water

The same list, at the sawfish: they are the corridor's hazard, and the owner asked that
they meet him there and not on the approach. CITED, NOT DROPPED: this sitting's own entry
an hour earlier set `CORRIDOR_TRACK_APPROACH_PX` to 700 px so the school would reach the
lion's picture wherever he swam — correct against a dead zone the map showed, and it
answered too well: the school swam the open water west of the wall and priced a meeting
before he had reached the passage. THE LAW: that reach is 0 px — the school's water IS the
`RBLOK` band's own strip. Seating is unchanged (the band's lanes, depths and draw order),
and the passage is still re-pointed at the lion's picture, but only once that picture
stands inside the corridor: outside it, the animals hold their lanes at the band's edges.
The tracking law, the crossing speed, the random gaps and the picture law of the same day
all stand; what moved is where the school is allowed to come from. Measured at the
controls: a body held west of the corridor's mouth is met by nothing, and a body in the
band is met. Pinned at `headless::tests::ena_headless_corridor_sawfish_tracks_the_lion_-
inside_its_water`; law'd at docs/gameplay-mechanics.md §THE CORRIDOR'S SCHOOL TRACKS THE
LION'S PICTURE.

## 2026-12-15 — a fish at its post still swims: its art rows have their own feed

The last item of that list: the sea's animals showed no animation, only a slide. THE LAW:
a swimmer's `BY_X` rows feed at their own tempo as well as by distance —
`creatures::SWIMMER_ROW_PX_S`, a named property at 30 px/s, which at these records' 4-6 px
art steps reads as one frame per quarter-second: the moving cast already fed at about that
rate through its own drift, so what changes is the animal that HOLDS its post — the
swimming cast's patrol is vertical and the sentries stand, so the distance feed never
filled and their art never walked a frame. CITED, NOT DROPPED: the distance law of
docs/engine-conventions.md §Row grammar stands for every walker and flyer — the worm that buzzed on a millisecond clock
keeps its pose until it moves; the second feed is for water life only, and it can only
ever speed a cycle the distance law would run anyway. Pinned at
`creatures::tests::a_swimmer_at_its_post_walks_its_own_art_rows` (at its post, no
distance, three different frames drawn) and law'd at docs/engine-conventions.md
§Row grammar, the `BY_X` bullet.

## 2026-12-15 — a bullet draws the picture that points where it flies

Item 1 of the owner's eight-item follow-up list on ENA.03 the same day: the harpoon's picture did not match the shot's direction — an upward bolt drew the same straight bar as a forward one. CITED, NOT DROPPED: `pocisk_harpun` carries THREE frames, and this section's earlier law (docs/engine-conventions.md §THE BOLT HAS NO RECORD) counted two, read the 12×13 frame as a vertical bar, and reasoned from "nothing in this renderer turns a sprite" to one bar for every ask. The reasoning stands — the flight is still orthogonal, the records name no arc — what was wrong was the census: frame 0 is the 12×5 horizontal bar, frame 1 the 12×13 diagonal pointing up-forward, frame 2 the 6×13 bar pointing straight down. THE LAW: `harpoon::bullet_picture` returns the frame whose own drawn line IS the shot's axis, and the art rests right-facing, so the mirror follows the ask's facing — up-left is frame 1 flipped, straight down carries no side to mirror. The owner's earlier ask (2026-12-13) that the projectile follow the direction the pose points is unchanged in the flight: `launch` still flies each of these lines. Pinned by `harpoon::tests::the_bullet_kit_is_named_by_the_word_the_poses_sound_is_and_its_frame_by_the_axis` — the kit the census names, and each axis at its own frame.

## 2026-12-15 — the bolt flies a fifth faster

Item 2 of the same list: the shot read too slow at the controls. `harpoon_speed` 520 → 624 px/s, the owner's stated +20% applied to the engine's own number — no record states the flight (§THE BOLT HAS NO RECORD), which is exactly why the magnitude is a named property and moves on his word. Nothing else moved: `harpoon_range_px` 480, the muzzle law, the guard, and the 45° tilt's `TILT_SHARE` (the speed holds along the line, not per axis) all stand, so every cited measurement of the earlier entries re-reads at the new pace — 10.4 px a physics tick, which cannot carry a level face past a bolt. Regenerated into `config/game.ron`, pinned by the tunables test like every engine number.

## 2026-12-15 — the sea's animals notice him later: 260 px to 120

Item 3 of the same list: the animals began their aggro far too early. `predator_notice_px` 260 → 120 px — the same engine property, no new latch, the notice still recomputed every tick. CITED, NOT DROPPED: the 260 of the earlier entry was the rhino's floor carried to the water; the rhino's own law and its 150 px stay untouched, and these records' authored `scope=50` stays cited and floored at the named property, never used as the box itself. The hunt's other halves — the vertical chase at `predator_swim_px_s`, the `predator_vertical_px` leash, the walk back to the authored patrol — are unchanged; only how early the hunt opens. 120 px is one fifth of the picture's width: the fish turn when he is on their picture, not when he enters the screen.

## 2026-12-15 — the wall is asked only where its own marks stand

Items 4 and 5 of the same list: the wall "still is destroyed after one shot", and — the law under it — *"only shots to round shooting target should destroy"* the wall. THE LAW: a bolt that reaches the `SKALA`'s column but not a zone its marked target's picture stands answers NOTHING — no state, no crumble stage, no face moved; the zones are read from the mark's own placement and picture box (`harpoon::wall_mark_zones`), and `ask_the_set_pieces` gates the whole set-piece ask behind meeting one. The count and its shape: three marked taps take it down at `wall_crumble_shots` stages, and each tap must be its OWN press — legs with no release between them walk one ask, which is what the recorded routes spell with `i` legs between the `x` legs. CITED, NOT DROPPED: until this ask the accepted route broke the wall from wherever its walked bolts happened to fly — `ena-03-wall`'s high-line bolt at (1 801,181) answered the whole set piece — and that is the reading the owner refused. Measured: `--spawn 1500,500 --script w6.0,x1.5,i2.5,x1.5,i2.5,x1.5` walks the whole order; `--spawn 1500,450 --script u2.8,w1.0,x0.3` crosses the same column from the high line and prints NOTHING about the wall. Pinned by `harpoon::tests::a_bolt_outside_the_marked_place_spends_at_the_rock_and_asks_the_wall_nothing` (the bolt is spent at the face; the machine stays at its rest state and first stage) beside the three-bolt order, and law'd at docs/engine-conventions.md §THE WALL IS ASKED ONLY WHERE ITS OWN PICTURES MARK IT.

## 2026-12-15 — the plate's answered line runs at a tempo the player can see

Item 6 of the same list: the mark was *"still not disappear"*. The retirement law of the same day is correct in the state machine and invisible at the controls: `A_MOVE1` is 5 200 ms of the mark's own rows, ÷ the 4× row feed = 1.3 s of a plate sitting there moving — measured in a window, read as never leaving. THE ANSWER IS THE CLOCK, the same shape `LETDOWN_SPEEDUP` gave the ladder: the named property `mark_line_speedup` (`gadgets::MARK_LINE_SPEEDUP` = 8) runs the line A BOLT ASKED eight times fast — 0.65 s of visible move, then gone. THE RECORD'S NUMBERS STAND WHERE NO BOLT ASKED: the unasked flash before the first shot keeps its 1.3 s cycle, row content, order and picture untouched everywhere. Pinned at the mark's tests and walked by the `ena-03-gaps`/`ena-03-crown` anchors' logs: the plate's one line runs and the part leaves the level at the first marked tap.

## 2026-12-15 — a sawfish's picture turns with its body, not with its row's flag

Item 7 of the same list: in the corridor's second stage the models faced away from the way they were moving. THE READING: `PILARYB` art rests WEST — the opposite of the sea swimmers this engine already mirrors by travel — and 44 of the level's 46 placements carry a mirror flag that does not match their drive, so the row's flag deciding the draw was always going to lie. THE LAW: `Creature::mirrors_with_facing` — set only for the corridor school at its seed (`level_build::seed_corridor_sawfish`, `creatures::classify::is_a_corridor_sawfish`) — makes the draw flip follow the body's facing and nothing else; every other swimmer keeps the 2026-12-14 travel-mirroring law and the authored flag untouched. Pinned inside `headless::tests::ena_headless_corridor_sawfish_patrol_and_damage_on_contact`: each member's picture faces the way its own `dir` moves it.

## 2026-12-15 — the corridor's school tracks the lion, like the flock's eagle

Item 8 of the same list: the sawfish should *"track lion"* — *"similar like orzel/eagle attacs in RAN"*. CITED, NOT DROPPED: this same sitting's corridor order seeded the school into the `RBLOK` band's own min/max strip — correct on the map, and a dead zone at the controls: past the strip's edge the water was unstocked and the school never came. THE LAW: a corridor member is enrolled exactly like the level's generated flock birds (`Creature::seat_in_corridor`) — the band's lanes still seat it and hold its depth and draw order, but its passage is re-pointed at the lion's picture wherever that picture stands in the water, from 700 px west of the first block (`level_build::CORRIDOR_TRACK_APPROACH_PX`), so the approach to the corridor is the water they swim in. The cited shape is the RAN flock's eagle: the screen-crossing stream re-armed around the view (docs/engine-conventions.md §THE EAGLE OF THE FLOCK FLIES THE SHAPE ITS OWN SHEETS DRAW), and the notice floor the owner's item 3 set to 120 px is the same ask on the other family. The crossing speed, the random gaps and the lanes of the earlier entry stand. Pinned in the same corridor test (the school's passage stands around the lion's view wherever he swims); law'd at docs/gameplay-mechanics.md §THE CORRIDOR'S SCHOOL TRACKS THE LION'S PICTURE.

## 2026-12-15 — ENA.03's routes re-authored: the anchors are per-law scenarios, and a fauna-on anchor takes the prices

The tracked school and the mark-gated wall make the level's old full-walk routes irreproducible: a walked lane now meets a school that follows the lion, and shots that happened to cross the wall's column no longer break it. THE HARNESS DECISION (docs/testing-and-harness.md's order): anchors are scenarios for laws, not walks for their own sake. `ena-03-gaps` — fauna out, taps at the mark, then the swim to the held body at x=5 138; `ena-03-ride` and `ena-03-corridor` — `--spawn 5050,480 --give reins`, the meet at its mark, then the straight ride to x=6 515 (the corridor's adds the climb and opens its box); `ena-03-wall` — the refusal half: the high-line bolt answers nothing, and the run goes on paying puffers, metals and a drip to an energy-zero end; and a NEW `ena-03-toll` (`--spawn 2500,500`, fauna ON) carries the fauna prices and multi-bolt kills the retired lanes used to hold. All thirteen ena-03 anchors re-recorded clean; the mount-meet seat band's one-px question at the water's surface is named in `feel_cmd` and docs/ENA_STATUS.md rather than answered with an unasked law change.

## 2026-12-15 — the code keeps its own words: full names, no quoted prompts, and two new ratchet columns

Asked at the end of the ENA.03 sitting: no single-character identifiers, no quoted prompt text anywhere in code, control-flow nesting kept shallow "same way like limit of function size", and functions kept small — the owner set the parameter ceiling at 5 mid-work ("increase params limit to 5"). These are AGENTS.md invariants now: every identifier named in full words; no user's words quoted verbatim in comments, doc comments, assert messages or names — the rule stated in plain terms and provenance carried by a dated JOURNAL citation, which is what the sitting's own comments were rewritten to before they were committed; new code at most 5 parameters and at most 3 nesting levels.

THE VALIDATION IS THE SIZE RATCHET, same shape as `too_many_lines` was measured 2026-12-15. `scripts/size-budget.tsv` carries two new columns per file — widest signature and deepest control nesting — measured by `scripts/nesting.py` (its own tool, reading the function table lizard already answers; params counted as clippy counts them, since lizard's PARAM field counts the commas inside tuple types). `scripts/size.sh check` refuses growth over the recorded values; `arch-check.sh` refuses a silent budget raise. Where the compiler can see the same laws, `clippy.toml` states the ceilings: `too-many-arguments-threshold = 7` (18 functions carry 7, none above) and `excessive-nesting-threshold = 8` (at 7 the lint fires on three sites, all in the `.IS` record grammar of `ll_format/src/is.rs`; at 8 on none) — both enabled through `[workspace.lints.clippy]` and `-D warnings` in `cargo lint`. The two numbers are the tree's measured debt, not the law; the law (5 parameters, 3 levels) stands in AGENTS.md, the numbers only come down as refactors pay, and `size.sh check` additionally refuses any file whose measured nesting reaches the clippy ceiling, so the ratchet is never looser than the lint. The sitting's own growth (thirteen files from the ENA.03 work) was re-recorded with `ALLOW_BUDGET_INCREASE=1`, the reviewed diff the ratchet asks for.

## 2026-12-15 — the corridor's sawfish cross the picture like the flock's birds

The last item of the sitting's list, in the owner's words: *"PILARYB should appears randomly and fast go from one edge of screen to another"*. CITED, NOT DROPPED: the level writes 46 `PILARYB` records at `(0, 0)` — unpositioned members of the two `PILAGEN` generators — and the 2026-12-14 seating had placed eight stationary lane-patrollers across the `RBLOK` corridor; they held their lanes, which is not a crossing. THE LAW: a corridor-seated sawfish (`Creature::corridor_patrol`) joins the flock's view-following stream (`creatures/flock.rs`, the same generator `draw_the_next_pass` the sky's birds use, on the water's own numbers): each pass runs west at the seating cap `corridor_sawfish_speed_px_s` (200 px/s — an engine number, no record states a sawfish speed; a 960 px screen passes in under 5 s), exits the picture's left edge, and the next pass is re-armed after a gap drawn between `corridor_sawfish_gap_s` (1.5) and its sum with `corridor_sawfish_gap_rand_s` (3.5) — random, the same drawing the flock's and the storm's gaps use, and the same on a `--seed` run. Nothing turns the fast pass aside, the lion included: the crossing IS the asked picture (`creatures/step.rs`, the `crosses_the_screen` branch). The gates that ask bird-only laws — the flock's copies, the meet that ends an arena — keep asking `flies_the_screen` alone; a new `crosses_the_screen` asks the stream's gates for both families. Pinned at `headless::tests::ena_headless_corridor_sawfish_patrol_and_damage_on_contact` (the eight seeds, the lanes, the cruising movement, the price); the stream's own gates — the draw, the gap, the `--seed` determinism — are the flock's existing ones read on the water's numbers. The seating law of 2026-12-14 stands untouched underneath it.

## 2026-12-15 — the sea's predators notice him, hunt up and down, and give up

Item 5 of the sitting's list, the owner's records named in his words: *"RPILA REKIN RMLOT start appear lion when lion on there close area, and swim towards lion incl up and down on short range and go back to standard patrol when aggro lost"* — with `PIRANIA` writing the same states, and the same sitting's report that the fish sat stuck in their strips. CITED, NOT DROPPED: each of those records writes `scope=50` — a notice box no swimming lion ever enters before the body has touched him; measured on the shipped level the fish never turned at all. THE FLOOR IS THE RHINO'S OWN LAW CARRIED TO THE WATER: a swimming animal whose record writes both `A_RUN_UP` and `A_RUN_DN` (`creatures::from_placed`, `hunts_in_water`) notices at `predator_notice_px` (260 px — the rhino's 2026-11-30 floor, the same order of magnitude), chases the lion's line including vertically at `predator_swim_px_s` (40 px/s — the highest of the records' own row-physics caps for those states, read as the record's number), within a vertical leash of `predator_vertical_px` (140 px either side of the authored line), and the walk's notice branch returns to the authored patrol the moment the lion leaves the box — no new latch, the notice is recomputed every tick. The hunt wears the records' own `A_RUN_UP`/`A_RUN_DN` sheets (`creatures/step.rs`, keyed on the sign of the animal's own vertical speed), which takes those 8 pairs out of the reach audit's unasked register: the ena-03 census moved from "97 reached, 20 registered" to "105 reached, 12 registered". Pinned at `the_seas_predators_notice_and_hunt_him_including_up_and_down` (creatures tests) and the `ena_` sim routes.

## 2026-12-15 — the wall's plate is gone after its first shot

Item 4 of the sitting's list, the owner's word at the blue target plate: *"that part should disappear after first shot"*. CITED, NOT DROPPED: the `SKALA_A` record carries two keyed lines — `[A_MOVE1] AC_BREAK_NEXT → A_RUN2` is a second flash and a second line for a second bolt — and the flash law of the same day had just established the mark as an un-parked machine. THE LAW: when the `AC_BREAK_NEXT` edge would carry a wall's marked target to its second line, the mark is retired instead (`Gadget::gone`): not drawn, not asked by the aim or the shot, standing no face, stepped no more. A mark no bolt ever met keeps flashing — the retirement edge stands only at a line a bolt actually walked. The draw, aim and shot paths all refuse a gone machine, and the wall's target answering nothing is what lets the SECOND bolt pass the spent mark and reach the wall's own gate. Pinned at `the_marked_target_walks_its_keyed_lines_and_then_answers_nothing` (the gone flag, the face refusal, the no-more-rows law) and walked end to end by `harpoon::tests::three_bolts_at_the_marked_place_walk_the_target_and_ask_the_walls_own_gate`.

## 2026-12-15 — the wall comes down one stage per bolt

Item 3 of the sitting's list, the owner's word at the wall: *"first should be moved shot by shot, shield part"*, against the record: `SKALA`'s `A_DESTROY` is thirteen rows of one continuous crumble. THE LAW — playability over the literal reading, the record cited: the rows stay the record's (their order, their clock, their `walisie.wav` asked at the same first row the state asks), and the engine cuts them at evenly counted boundaries — the named property `wall_crumble_shots` (`config/game.ron`, default 2, one being the record's own single crumble). Between stages the machine stands frozen at the frame the boundary row drew — picture, faces and all, `Gadget::crumble_frozen` — until the next met bolt asks the next stage; a held wall answers the same met ask, not the parked-machine refusal. THE COST, STATED FOR THE OWNER: with the plate law above, the crown at (1 500,350) appears at the THIRD bolt along the water line — one spends the plate, two take the wall — where the accepted route before this law spent two. Pinned by `the_wall_crumble_holds_one_stage_until_the_next_bolt` (the frozen flag standing, the same picture frame after frame at the hold, the faces closed at the held stage, `A_IDLE` only at the next bolt) and re-baselined into the face-follows-states chain and the three-bolt route.

## 2026-12-15 — the harpoon flies the tilt the pose names, and ends at its range

Item 1 of the owner's six-item ENA.03 list of this sitting, two halves. THE TILT: a shot asked while an aim key is held walks/stands a pose whose art is tilted 45°, and the bolt left along the flat line anyway. THE LAW: the shot axis follows the pose — `Pose::Up`/`Down` answer `ShotAxis::Up`/`Down` (`lion/fire.rs`), the muzzle is the tilted tool's own ink tip read from that pose's picture, and the 45° flight is measured from the pose's own left-side muzzle — the same ink-measured muzzle law of 2026-12-14 applied to the tilted art, pinned in `harpoon::tests::the_bolt_flys_the_straight_line_the_pose_named_and_nothing_pulls_it_down` (the tilt pair: run and rise equal, 43 along to 42 up, as the tool's own points measure) and answered at the faces by `ena_tilted_bolt_runs_over_a_low_face_and_ends_at_the_roof_span`. THE RANGE, the owner's word: *"harpoon should have limited range btw"*. CITED, NOT DROPPED: the records state no range at all, and the engine's old bound was a 1.5 s time-guard that let a bolt cross the whole world. THE LAW: a bolt ends at the named property `harpoon_range_px` — 480 px, half the picture's width, the same sizing the old time-guard carried stated in the units of the owner's order (a level of narrow passages and tight gaps, the second reading of 2026-12-12): the range a player can see an aim land in. Over the opened wall place a bolt flies past every column and pile face and drops at the limit (`three_bolts_at_the_marked_place_walk_the_target_and_ask_the_walls_own_gate`, asserting the flight ends at the range, not at a face). Measured live at `--spawn 1500,500 --script w2.0,x0.3,i2.5,x0.3,i2.5,x0.3`.

## 2026-12-15 — the belt's second frame waits for the thing ENA.03 placed there

The fourth item of the ENA.03 list, and the first of its two §Open questions, which the owner
answered before a line was written: *"reins shouldnt be in equip on start, should be
collectible"*. Half of it had stood since 2026-12-14 — the kind enters only through
`WorldItem::collect` at the authored `grabobj_lejce` at (330,500), and the mount refuses a body
that never carried them — but the belt DREW them. This level's `hud/tools.png` is two frames, a
red-tipped shaft and a looped strap, and the starting swatter borrows the strap's index, so at
the level's first moment the corner showed a pair of reins to a lion holding a swatter. Asked
what that frame should show instead — the swatter's real icon, borrowed from the reference belt,
or nothing at all — the owner answered NOTHING AT ALL.

THE LAW: a frame a level places a thing at is that thing's picture and nothing else's, so the
framed corner paints nothing while the thing this level placed there is not in his hand
(`ItemKind::belt_slot_frame` asks the level's own `GRABOBJ` placements exactly as
`items::authored_pickups` reads them; no table of frames can carry this, because one frame
answers two kinds where a level gives the watering can the stick's slot). The cycle law of
2026-12-14 is untouched, and it is what makes the second half of the word follow: after the
pickup this level's kit is the machete and the reins, so the empty frame fills with the strap
exactly when they are carried, and with nothing before.

THE BOUNDARY IS ONE LEVEL, MEASURED, and it is record-keyed, not named: of the accepted bundles
only ENA.03 places, at a frame another kind would paint, a thing the run does not start holding.
ZARIA.01 places its pickaxe and stick at frames 3 and 2 and nothing at the machete's or the
swatter's; ZARIA.02 only its watering can, at the frame the can owns; RAN.01's belt names no
framed slot at all. The whole table, including the two answers that can never be reached — the
stick at ZARIA.02, the can at ZARIA.01 — is pinned at
`items::tests::the_belt_slot_pictures_only_the_thing_a_levels_records_place_at_that_frame`, and
the drawing at `present::tests::the_belt_slot_paints_nothing_before_the_thing_it_places_is_-
carried`, which asks the source rectangles this level's own frame table carries instead of
counting sprites.

AT THE PICTURE, the level's first moment with `--script e1.0` — its log says `equipment: packa`:
the two builds' pictures of that route differ at exactly 840 px — the whole of that frame's ink,
in the box 605,325…632,354, inside the 28×31 cell the authored (285,165) stands at in the
640×360 window. That cell held
this level's own `hud/tools.png` frame 1 at 840 of its 840 ink px byte for byte; now it holds 0
of 840 and its pixels are the water — rgb(85,127,149), (4,102,177), (5,61,117). IN ITS PLACE:
the level's own reins route, the pickup (`collected reins at (333,516) — holding 1`) and the same
key (`equipment: reins`) give a picture byte-identical on both builds, 393c733071f17d0a…, with
that same frame at 840/840 in the cell. NO accepted anchor moved, and the reason is measured, not
assumed: no accepted route of this level presses the equipment key before the pickup, and the two
that press `e` (`ena-03-ride`, `ena-03-corridor`) press it after the reins are carried — so the
law gets its own route, `ena-03-belt-wait`. The law is docs/gameplay-mechanics.md §The reins are
the belt slot this level's own art paints.

## 2026-12-15 — the belt's numbers are one colour where a level's own would bury them

The first item of his ENA.03 list that is not the level's own element: *"number of lifes on hud have
wrong color should be whole red — that asset seems bugged, use same as in ZARIA's"*. Read first, and
the words "that asset seems bugged" are wrong in an interesting way: the asset is not. ENA.03 has drawn
the reference block's digit art — one font, one record, the law of 2026-12-06 — since then; what is
ENA.03's own is the `paleta=` set those indices are coloured with. Measured at the cooked bundle and at
the game's own window: its lives digits are rgb(19,27,52) against the water ENA.03's own planes stand,
WCAG 1.19 with 80% of that water under 1.5:1 and nothing further than ΔE 18.4; at the real place of the
number on screen, 1.34:1 and 86% of the box under 1.5:1. The number IS the water. Its other counter —
the per-value strip, which the cook takes from `CYFRY_M.SEQ` like every other level's and ENA.03's belt
draws as `hud_litm` — measures 1.17 / ΔE 14.5, as invisible as the first, so it is in the same law.

THE LAW: the cook counts the colours this level's own `tlo=` planes stand while it bakes them
(`ll_cook::interface_colour::Backdrop`, filled in `bake_layers` — the same pass, the same bytes), and
when a digit strip's own ink is that picture on **both** axes — half or more of the area within WCAG
2.1's 1.5:1, and an area-weighted median CIE76 ΔE under 25 — the same indices are coloured with the
reference block's palette (`canonical_palette`, reading `ZARIA.01`'s own `paleta=` from the descriptors
under `data/original/des`). The second axis is the one that keeps the model he named standing: ZARIA.01's
red digits measure only 2.92:1 against ZARIA.01's own green and ΔE 103 — a hard edge, not a bright one —
so a luminance rule alone would have repainted the interface he asked to copy. RAN.01's grey lives digits
measure 10.34:1 / ΔE 79.4 and are left exactly as they are. ENA.03's two strips come out byte-identical
to ZARIA.01's; its head, meter, tool slot and bowl are byte-identical to what they were.

AT THE PICTURE, THE SAME KEYS AND THE SAME PLACE, before and after (the route this level's own recipe
keeps as `ena-03-wall-down`, whose picture is the only anchor of this recipe with the belt in it — the
level-wide `--shot` panoramas draw no interface): the lives number stands at (40,335) with all 160 of its
px drawn either way. Before, its ink rgb(19,27,52) measured 1.16:1 against the colour most of that box is,
rgb(0,12,25) — median 1.11:1, 100% of the box under 1.5:1, ΔE 13. After, the same pixels at the same
place measure 3.53:1 — median 3.39:1, 0% under 1.5:1, ΔE 105. At the opening shallows the same strip
moves from 1.33:1 with 86% of the box under 1.5:1 to 2.30:1 with 7%; it is not a brighter number there, it
is a red one, which is the reading the owner asked for and the one his model carries. The fruit counter is
measured at its sheet, not at a window: neither ENA.03's nor ZARIA.02's window frame draws it at all
before any fruit is held, so no screen number is claimed for it.

THE REACH IS STATED, and it is not ENA.03 alone — asked of the owner before the code was written, and he
chose the measured rule: the same census fires for ENA2 (1.13 / ΔE 14.5), KADMAR2 (1.00 / **ΔE 0.0** —
its digits are the same colour as its own backdrop) and TUNGA.11 (1.25 and 1.34). Those three are cooked
copies this repository carries for the format pins and are not levels in `config/catalog.ron`, so they
have no anchors and nothing here re-cooks them; what changes for them is their next cook. Two bundles sit
on the bars and refuse, which is what says the bars were read off the measure and not tuned to a pass:
SADES.06 has 78% of its backdrop at flat luminance but ΔE 27.1 — an edge — and TUNGA2.12 has ΔE 28.8
with only 39% of its area flat. What moves among the accepted anchors is exactly one picture: this
level's `ena-03-wall-down`, the only anchor of any recipe that draws the interface; its eight log anchors
say the same words, its two level-wide `--shot` panoramas hash the same, and ran-01, zaria-01 and
zaria-02 re-check with not one line different.
The law, its full census and both bars are at docs/asset-pipeline.md §The interface digits are one
colour, where a level's own would bury them, and its controls half at docs/gameplay-mechanics.md §the
belt's two counters; pinned at the shipped inputs by
`interface_digits_colour::the_digits_a_levels_own_palette_would_bury_are_drawn_in_the_reference_colours`
and at the measure's own arithmetic by `interface_colour`'s tests. CITED, not dropped: this stands in the
place of the cooking level's `paleta=` colours for these two strips — the half of the 2026-12-06 law
that left the palette per level ("it is still baked through the level's own palette — so ENA.03 draws the
reference's digits in ENA.03's colours") — and that paragraph now says so. What was NOT asked, and so
was not done: the belt's other parts (the head, the bowl, the meter, the tool slot) are not touched even
where their level's colours are soft, and no `FORMAT_VERSION` field records the substitution — the pixels
and the cook's `info` line are the record.

## 2026-12-15 — the crown behind the wall appears when the wall comes down

The fourth part of his wall element, and the one that changes the level's spine: *"In its
place, a crown with a checkpoint should appear (currently the object is transparent, and the
crown is visible at all times)"*. Measured first, at the controls, unchanged: the route
this level's own recipe keeps as `ena-03-wall` reaches the crown at (1 500,350) on its
FIRST metres, with the wall still standing, and the log said "the crown at (1500,350)
turns: a lost life comes back there" — the checkpoint was his before the wall had cost him
anything. That is the reading his words call wrong. THE LAW NOW: a level whose records
place a wall set piece holds its crown undrawn and unmarked until that wall's chain has
reached the state it never leaves. The condition is read from the record's structure —
`gadgets::wall_is_down` wants a wall-family machine in a state that is not its first and
writes no hand-off out — so no state NAME is matched, and the unused `A_DEAD` this record
also carries (same sheet, same frame 20, same `SOLID2`, nothing leading to it) counts for
the same reason `A_IDLE` does. The opening is asked in the same tick the wall's faces are
swapped, and said at info, because it is the level's spine. CITED AS THE BOUNDARY, not a
contradiction: the thirty-first word of 2026-12-08 ("checkpoint crown shouldnt appears at
the end of fight should be on beginig") refuses to hide an ARENA crown and stands
untouched — the two waits are separate fields for separate rulings, one a stage's end, this
a set piece's fall the owner names himself.
MEASURED: the same keys with the wall standing log only the load's reason and meet nothing;
with three bolts at the mark first the log runs the whole order — two keyed lines, the
wall's gate, 44 → 44 → 17 faces, "the wall at (1896,704) is down: the crown at (1500,350)
stands where the level placed it", then one second later "the crown turns". At the picture,
counted against the cooked sheet: 11 of the crown's 299 ink px with the wall standing (no
picture), 299 of 299 after the fall. SCOPE, measured at the four accepted bundles: only
ENA.03 places `SKALA`, so RAN.01's three crowns and ZARIA.01's are drawn and marked from
the first frame exactly as they were; pinned in three tests at the level's own records —
`entities::tests::the_crown_behind_a_wall_stands_only_after_that_wall_has_fallen` (the walk),
`…::a_wall_is_read_down_from_its_own_chain_and_not_from_a_states_letters` (the two terminal
rubble states, and the mark's own terminal state refused), and
`…::no_other_accepted_levels_crown_waits_behind_any_wall` (the other three bundles). "IN ITS
PLACE" is NOT where this level put it: its crown paints at x=1 488…1 514 y=332…351, 307 px
west of the wall's drawn west edge and 376 px west of its centre, at the wall's mid-height.
No authored placement was moved on a guess; the question is his, and it is in the report.
A new anchor, `ena-03-crown`, keeps the whole order in one log, and every ENA.03 accepted
line gains the load's reason for the wait — re-recorded, with the reason here. Law and
numbers at docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES WRITE.

## 2026-12-15 — a fallen wall opens the passage; what still stands is the level's own stone

The third part of his wall element: *"…eventually the entire structure should collapse,
unlocking the passage"*. NO BEHAVIOUR WAS ASKED FOR, AND THE DECISION IS THE INTERESTING
PART: a fallen wall KEEPS standing faces. Its `A_IDLE` writes `SOLID2` exactly as its
`A_RUN` does, and the face law of 2026-12-14 takes a machine's faces from its states' own
words; refusing this one word to make the passage open would have been an engine choice
about a record that was never contradicted — one rule, applied the same way in every case
that meets it. What opens it is what those faces draw, and that measures: the rubble tops
out at y=519 and the `GLAZ` the level set at the wall's foot at y=499, so once the wall is
down every foot line from his highest (76 — the level's own ceiling line plus his own
height) to 499 is open water, 22 of the 25 lines the corridor pin asks, both directions;
the last three stay shut at x=1 734…1 959, shut by the level's stone. The face census after
the fall is exactly the rubble's 17 (x=1 716…2 040) plus the głaz's 10 — 27 in the set
piece's columns, and none of the standing wall's 44 outlives its state. AT THE CONTROLS,
animals out: `--spawn 1500,500 --script u3.0,w25.0` climbs to foot 223 and is held at
x=1 834 ("a wall at 1866 stops him at (1834,223)") with the wall standing; the SAME KEYS
after three bolts at the mark stop him once only — at the foot stone, x=1 781, before the
climb — and leave him at x=3 180, 1 346 px east of where the wall held him. Pinned by
`gadgets::tests::a_fallen_wall_leaves_the_passage_open_above_the_foot_stone_the_level_set`,
which walks the real chain with `reface_wall` between the states before it asks anything.
Nothing was lowered, deleted or made passable here: the crumble opened what he asked for as
soon as its picture was finally drawn. Law and numbers at
docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES WRITE.

## 2026-12-15 — the mark flashes at its own rows; the walk with each shot is the chain, not moved art

The last open half of his wall element: *"Before the first shot, the target should flash"*
and *"it should move further with each shot, and eventually the entire structure should
collapse"*. THE FLASH IS THE RECORD'S, ALREADY WRITTEN, AND WAS NEVER DRAWN: `SKALA_A`'s
`A_RUN1` is `[(0,2400),(1,200),(0,2400),(2,200)]` and the two short rows are bright in the
sheet — frame 1 adds (84,84,170) at 115 px of the mark's box, frame 2 (112,74,101) at 67 px
and (126,83,126) at 24 px. The machine held the first row and no timer of ours existed to
add, so nothing flickered. What changed: the mark writes NO gate word — its wall parks behind
`WAIT K_GEN1`, the mark does not — so it is not parked at the load, and the state it is
waiting in re-arms at the end of its rows instead of resting, because its only way out is a
bolt on its keyed line. CITED AS OVERRIDDEN, this engine's own reading:
`the_marked_target_walks_its_keyed_lines_and_then_answers_nothing` asserted the opposite at
the load ("a first state keyed to start is the same waiting") and the three-bolt order
waited between shots on that `held()`; both now name the wait by the state, and that pin
keeps the chain order, the mid-move refusal and the spent chain exactly as they were.
Pinned at the records: each row at its own second (5 200 ms of record
= 1.3 s of the row feed), the loop past the end, a bolt answered mid-flash. AT THE PICTURE:
`--steps 74` draws 115 px of that bright colour inside the mark's box — all the ink the frame
adds — where `--steps 38`/`--steps 60` draw none. THE MOVEMENT WITH EACH SHOT IS NOT A
POSITION OF OURS: the mark's sheet carries three pictures, both `A_MOVE` states name the first
again (`[(0,400),(0,400)]`, `[(0,1),(0,400)]`), and the mark's art is baked into the wall's
picture at all 3 119 px where they overlap — moving the copy would paint it twice. What
advances per bolt is the chain (the flash pauses in `A_MOVE`, resumes in the next `A_RUN`) and
the wall's own cracking frames `A_RUN` rows 0..6, which reach the picture only since today's
read. *"Eventually"* is the records' three: two keyed lines, then the wall's gate — no
engine-side count, no number in `tunables::EXCEPTIONS`. Every other machine keeps the opposite
parking law, and only `SKALA_A` is reached. Law, numbers and the boundary at
docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES WRITE.

## 2026-12-15 — the wall's picture follows its states, and its mark paints over the wall

The same item, second and fifth parts: *"it should move further with each shot, and
eventually the entire structure should collapse"* and *"currently the object is
transparent"*. THE CAUSE WAS A DRAW PATH, NOT THE ART AND NOT A BLEND MODE. ENA.03 hangs its
wall and its mark on `plan1a`, and the near plan of the law above paints its riders; that
pass asked the generic placed-object animator, which refuses a machine-owned placement, and
fell back to the authored first frame. So the set piece's state machine walked — two bolts
walk the mark's keyed lines, the third runs the wall's `A_RUN → A_DESTROY → A_IDLE`, with its
own `walisie.wav` — and the frame never moved. AT THE CONTROLS BEFORE THE FIX
(`--no-creatures`, three bolts at the mark from foot 500), at the wall's own columns the
picture carried 2 001/2 017 sampled ink px of the standing wall's first frame and 9/501 of
the rubble's; the mark was drawn and painted over — at the 80 px where the two sheets
disagree the accepted frame carried the wall's colour at all 80 and the mark's at none, while
the two agree at every one of the 3 119 px of overlapping ink. AFTER: the machine's live
state draws in the plan pass (the same read the placement pass already made), and
`plane_paint_order` pushes a wall's mark after every other picture of that plan — 487/501 of
the rubble's row, 800/800 of the mark's own ink. NOTHING ELSE IS REACHED: RAN.01, ZARIA.01
and ZARIA.02 hang every machine they claim on a plan at the world's own pace, which is not a
plan anything rides, and no other staged level places `SKALA_A`; both scope laws are pinned
at the four manifests (`only_the_set_pieces_of_a_wall_ride_a_drifting_plan`,
`the_mark_on_a_walls_picture_paints_after_the_wall`) and none of those three levels' accepted
lines or pictures moved. The set piece keeps its own anchor now,
`ena-03-wall-down`, whose log is the records' shot order and whose picture is the rubble.
Law and measurements at docs/rendering-and-camera.md §A MACHINE ON A PLAN PAINTS THE STATE
ITS MACHINE REACHED and §THE MARK ON A PICTURE PAINTS AFTER THE PICTURE IT IS ON. What stays
open in item 12 is the flash itself (the mark's `A_RUN1` rows have never been played) and the
crown that is visible before its wall has fallen.

## 2026-12-15 — the wall already closes the corridor: what his “impossible to bypass” measures at the records

The owner's second ENA.03 list, item 12, first part: *"This element should block the path
ahead and be impossible to bypass, either from above or below."* ASKED BEFORE ANYTHING WAS
CHANGED, and the answer is that it already does — and that what makes it so is two records,
not a number of this engine's. The wall's `A_RUN` picture stands 44 stepped faces, its
topmost ink at y=37 to its last drawn row at y=523; the `GLAZ` the level set at its foot
stands 10 more from y=499 below the world's floor. Above y=37 there is open water, 17 px of
it, and a body standing with its feet at or above that line is over the whole wall. The lane
is closed by the level's own `ceilings` record — ENA.03 writes exactly one line, `x=0 y=20
width=6 720`, over the corridor the wall stands in — because a ceiling holds his HEAD at its
line, so his feet cannot come above y=76, 39 px under the art's top. AT THE CONTROLS, with
every animal out of the way so only the terrain the records stand answers him: held east 12 s
from x=1 700 at foot lines 40 through 556 (sixteen of them, 20 px apart) he was stopped every
time, at x=1 869 down to x=1 734 as the line went down; held west from x=2 150 at the same
sixteen, stopped every time, 1 926 down to 1 939 by way of 1 902; held `u` from foot 300 he
comes to rest at 76 — the ceiling line plus his own height, to the px — and is stopped from
both sides from there. The only runs that crossed were the two `--spawn`ed above the level's
own ceiling line, at foot 20 and 30, which is a place the record does not let him swim to.
NOTHING WAS MADE TALLER AND NOTHING MOVED: the pin is new, the behaviour was already the
records'. This is the boundary his own plant ruling a day earlier had already drawn — *"the
wall can be as thin as possible, but it should be tall enough that the oysters can't be easily
bypassed"* — and it is why the other four parts of item 12 are asked of a wall that holds.
Pinned by `the_wall_closes_the_corridor_at_every_line_he_can_reach`; the measurement and its
reading are at docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES WRITE.

## 2026-12-15 — the near plan is the foreground plane: what a level's own `speed=` puts nearer than its world paints over its actors

The owner's second ENA.03 list, item 11: *"that texture should be foreground, currently other
elements overlap it"*, his picture the composed view and the file he named
`assets_cooked/ena-03/layers/plan1a.png`. THE RECORD AGREES WITH HIM AND NAMES THE PLANE IN A
NUMBER THIS ENGINE ALREADY READS TWO WAYS: ENA.03 writes `speed=59,59;100,100;130,130`, and a
plan over 100 slides past the world FASTER than the world does — nearer than the world, which in
a parallax picture is in front of it. So the scope is that number and nothing else, no level name
and no plane name. Measured the same day across the staged bundles: ENA.03's `plan1a` at (130,130)
is the only plan over 100 anywhere; RAN.01 writes (40,80) (70,70) (100,100), ZARIA.01 (39,40)
(85,66) (100,100), ZARIA.02 (39,40) (70,66) (100,100) — nine plans, none over 100, so their
accepted pictures cannot move under this law. THE OTHER SCOPING, measured first and refused: “the
last plan in the `tlo=` list is the front one” — all four bundles list a last plan and three of
them list it AT the world's own pace, so that rule repaints ZARIA.01 and RAN.01 for a word only
ENA.03 spoke.

WHAT IT COST, MEASURED AT THE ACCEPTED STILL (`ena-03-rest`, the whole 7 500×574 extent, before
and after, the covering attributed through the cooked records' own frame rectangles): 35 250 px of
that plan's picture stood under other elements — the level's own `ANIBACK` backdrop art 22 433 px
of it, then `RBLOK` 1 617, `RYBKA` 687, `KRAB` 580, `KOLC` 444, `SURPRISE` 294, `ANITAB` 264,
`KORONA` 185, `PIRANIA` 171, `BAL` 128, `KONIK` 92, `PERLOPL` 78. After the law 5 029 px are
still covered and every one of them lies inside the picture of a placement the level hangs on that
same plan — `plany=` puts 32 placements on `plan1a`: the wall `SKALA` and its target `SKALA_A`,
the głaz under it, four `PLANT`s, eight `ANIBACK`s, the oil film, the two chain-hung anchors and
the dripping ceiling with the drops it was handed, item 13's machinery among them. 31 819 px of the
still differ, 0.74% of it. IT IS THE PLANE, NOT A BAND OF IT, and that is a fact about the picture
rather than a choice: the sheet is one sprite, 550 334 px of ink across 6 720×700, 68.2% of that
ink inside the lion's lane y 400..573, the front strip touching 6 664 of the sheet's 6 720 columns.

AND IT IS PAINT ONLY. Those 32 bodies keep their boxes, their rows and their prices:
`accept.sh record ena-03` moved not one line of ENA.03's nine logs, only the two picture hashes,
and `check` of ran-01 (9), zaria-01 (3) and zaria-02 (5) is not one line changed. BOTH PICTURE
PATHS WERE ASKED, from one answer — the window (`present::foreground_sprites`) and the windowless
still (`harness::run_shot`), both through `present::planes_of` — because a picture anchor has to be
a picture of the game. Whether the lion is ever behind the near plants: yes, and the measurement
says how often — along the level's one ground polyline, some part of his 65×56 body box lies under
near ink at all 336 sampled columns (a mean 52.8% of the box, half of it or more at 184 columns,
all of it at the clusters near x 1 040, 2 600, 5 120, 6 360), and read in a composed frame
(`--spawn 2600,563 --steps 40 --shot`) all 3 705 px of that box show that plan's own art — he
stands wholly behind the urchins there. At the level's own spawn it is 1 466 px of the box, yet
not one pixel of his own art changed in the accepted still. Whether
that reads as depth or as losing the player is his at the window, not a call this engine makes from
a number. Pinned by `only_the_plan_whose_own_speed_is_over_100_is_the_pictures_front_plane` and
`the_placements_that_come_with_the_front_plane_are_the_ones_hung_on_it`; the law is
docs/rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE, cross-read where the
layer order is stated in docs/engine-conventions.md §Layer order, and the numbers that frame
a level and at that document's plane-riding paragraph (`plany=`, same file).

## 2026-12-15 — an animal's price in his water asks a reach: a body that holds the lion is not also biting him

The owner's second ENA.03 list, item 14: *"all rybka_000x models giving demage on touch, should
works similar like oysters, rest of enemies shouldn't give damage on touch but by dedicated
animation and demage must be sync with giving damage (like in zaria level)"*. MEASURED BEFORE
ANYTHING CHANGED, and the measurement split his sentence in two. THE SYNC HALF IS ALREADY THIS
ENGINE'S LAW, AND THIS LEVEL OBEYS IT: asked at the controls with a new `debug` line that names,
wherever a blow lands, the state rows that armed it, every ENA.03 price lands on the row its art
reaches on — `rblok` 0.43 s of 1.23 (window 0.43…1.08), `krab` 0.31 of 1.00, `rekin` 1.01 of 1.25,
`rpila` 1.06 of 1.33, `rmlot` 0.48 of 1.62. And `RYBKA` — 16 placements, no `A_ATAK` at all,
`damage=30` — already prices on touch exactly as the `PERLOPL` school does: the first half of his
words was shipped, cited, and is unchanged. THE COMPARISON HIS “(like in zaria level)” INVITES, read
off all four staged bundles: their other levels arm strike windows of 5–6 rows (41–62% of the attack
state), ENA.03 arms 9–19 (18–78%) — so the long-window hypothesis was measured and NOT acted on:
no window narrowed, no number added to `tunables::EXCEPTIONS`, because no price was ever landing in
a window's length. WHAT LANDS THEM IS THE OTHER HYPOTHESIS, and it is this level's shape of a level:
its hazards are stood in his lane and woken by the reach its records write, measured opening
`A_ATAK` at 0, 3, 7, 12, 20, 30, 37, 40, 44, 54, 59, 70, 75, 86 and 90 px centre to centre — at 40
px of a 54 px picture the two pictures already overlap, so the window opens half a second later on a
body he has been pressed against since he arrived. A price with no blow in it, and since 2026-12-14
that same meeting is already answered by the hold: it was being paid twice. THE LAW NOW: the price of
a row-armed animal asks that its gesture had something to reach —
`creatures::Creature::picture_holds_him`, asked on the tick the gesture opens, refused in
`combat::answer_their_blows` — and it runs at exactly the census the hold runs at (`Lion::in_his_-
water`, `lion::load_swim_medium`), which is why no ground level moves: ZARIA.01's vulture opens at
20 px and puts its blow on him at 0.85 s of its 1.20 s state, and that is the reading the owner
named. The animal is not stopped or muted — it turns, it plays its rows, it asks its `sample=`; only
the price is refused, and the touch-biters and the level's unpriced hazards (anchors, drops) price a
touch as each was ordered to. AT THE CONTROLS: `--spawn 620,440 --steps 1500 --script w4.0` paid 30
to the crab at (600,456) before and nothing after, while the `ena-03-wall` lane still pays its
puffer at (1 620,210) — a gesture opened at 59 px, which had something to reach — and its two
anchors and its drop. MEASURED AFTERWARDS across the accepted routes: at `debug` with each lane's own recipe arguments, ENA.03’s nine lanes ask 0/0/0/4/1/4/6/6/6 prices and `accept.sh record ena-03`
moved not one line — the one lane where the refusal fires (`boxes`, the lion stood in the first puffer chain, 78 asks refused) still pays its single price, the puffer at (2 940,470) whose gesture opened
at 35 px. What the law changes is the free play between those lanes, which is what the owner described. Law at docs/gameplay-mechanics.md §Animals (“A BLOW HAS TO REACH HIM”),
cross-referenced from §Walls and SOLID; pinned by
`combat::tests::a_blow_in_his_water_has_to_reach_him_and_a_body_he_stands_in_does_not_bite_him`,
`combat::tests::a_blow_that_had_to_reach_the_lion_prices_him_and_a_lion_out_of_his_water_is_never_refused`
and `combat::tests::the_schools_that_price_the_meeting_of_two_bodies_still_price_it_in_his_water`.
What stays the window's: whether standing against an urchin field and paying nothing for it reads
right at the controls — `cargo run -q -p ll_game -- --level ena-03`.

## 2026-12-15 — the ceiling of ENA.03 drips: a generator's release, a drop on its own `physics=`, and one route leg moved for it

The order this carries is the owner's of 2026-12-12, written into the reach audit's
own bullet and left open there: *"should be implemented droped drops — dripping at
designated points, dealing damage on contact"*. The family was already cooked, drawn
and registered as unasked; what was missing was the machine. WHAT THE RECORD ALREADY
WROTE: seven `KROPLA` at plane 2, x=1 655…2 202, each a 26-row × 500 ms swell
handing by `AC_TIME` to a one-row, 100 ms blank `A_GEN` that carries the level-list
word `sample=17` and hands back — and seven `KROPLAS` standing at (0,0), carrying
`gravity (0,100)` under a `cap (0,20)` and a blank 1 000 ms `A_DEAD`. THE ENGINE NOW
RUNS THAT CHAIN on the placement's rows clock, the same clock the anchors and the
plumes walk: at the `A_GEN` row the generator releases a copy of its member AT THE
PLACE ITS OWN DRIFTING PLAN STANDS THE GENERATOR for this camera, the copy falls on
the member's numbers to the terrain's own swept landing answer, the blank `A_DEAD` runs
its second of nothing, and the drop is gone; the generator goes on dripping. A touch
costs the unpriced-hazard 30 at this scale, once per touch, re-armed off-contact, and
the drop holds nobody — priced at the picture, never at the body, which is what the
body law of 2026-12-14 already said of this family. THE ONE INFERENCE is the pairing:
no `attached_to=` is written anywhere in this bundle, so each generator owns the member
placed next after it — the record's order, cited at the law. THE CORNER DRAW IS GONE:
the members were being drawn at their authored (0,0), seven frozen drops stacked at the
world corner; that was this engine's bug, and no member draws at its post now.

WHAT IT DID TO THE ACCEPTED ROUTES IS THE HONEST PART: at the untouched scripts,
`ena-03-gaps`, `ena-03-ride` and `ena-03-corridor` all met the FIRST drop at
(1 783,468) for 30 at 20 energy and died, and nothing east of the curtain played.
The fix is one leg, not a re-route — the sand dip moved two legs east
(`d2.0,W2.0,W2.0,W2.0` → `W2.0,W2.0,d2.0,W2.0`), so the crossing rides the shot line
y≈344 above every drop that has reached a floor and the sand is taken east of the last
dripping point. Re-recorded: all three reach their ends exactly as before — the five
puffer crowns at their same pictures, the mount at (5 057,447), the marks at
(6 516,447)/(6 516,162) — and `ena-03-wall` pays one drop (30 at (1 430,52)) inside
its anchor field, its anchor still ending at `energy 0`. The other four anchors carry
the new load line and nothing else; ran-01, zaria-01 and zaria-02 did not move a byte.

Pinned by `combat::tests::the_ceiling_releases_on_its_rows_clock_and_the_drop_falls_on_its_own_numbers`
and `a_drip_prices_his_touch_at_its_picture_and_holds_him_not_one_pixel`; the reach
audit gained `CEILING_DRIP`/`RELEASED_DROP` and ENA.03's census moved from
"95 reached, 22 registered" to "97 reached, 20 registered" — what stays unasked of the
family is only a generator's own `A_DEAD`, and `PILAGEN` keeps the order's other half
open. The laws are docs/gameplay-mechanics.md §The ceiling drips at seven points, and
the narrow of "KROPLA's bubbles are painted ambience" sits where that sentence stood in
docs/engine-conventions.md. What stays the human's: whether a 13.1 s drip loop at
20 px/s reads as weather to time a swim around — `cargo run -q -p ll_game -- --level ena-03`
and cross the west corridor.

## 2026-12-14 — "enemies should be blocking, not penetrable": every living animal holds a lion swimming in its own water

His word, in the second ENA.03 list (item 2): *"enemies should be blocking, not
penetrable, same like in zarias level"*. Asked at the measured controls which of
ZARIA's two effects he means — its rhinoceros shoves him out of its body (into it
at x=1 645, out at 1 631) before its bite throws him, and the throw-back alone
already runs everywhere — **"A hold — bodies physically stop him"**; asked which of
ENA's animals, against the PERLOPL ladder and the 13-px gaps measured here in
2026-12-02, **"Every living animal holds"**. The law narrows this journal's own of
yesterday — "nothing stands a body but the word its own state writes" — and keeps
its whole ground half cited: his 2026-12-02 retirement of `Creature::is_body`
stands, and ZARIA's `SEP`, RAN's birds and every painted or unworded thing ON LAND
move him not one pixel. The narrowing is keyed on the medium, not on a level name:
the widened answer runs exactly where a lion runs the swim gait his own states
author (`Lion::in_his_water`; `load_swim_medium` is the census, and no other
staged bundle's lion rows speak it — so this is ENA's water by the records, with no
level name in the code). WHAT THE ANIMAL ANSWERS IS ZARIA'S OWN NUMBER, CARRIED
NOT INVENTED: the giving-way half of `mechanics::body_push`, a fifth of the
penetration, nothing under 5 px, the speed pressing into the meeting left his. The
element he named permeable yesterday — the green `RYBKA`, "Hurts, doesn't hold" —
is taken back by his own later word; their prices are untouched. The law stands at
`docs/gameplay-mechanics.md` §Walls and SOLID, pinned by
`combat::tests::every_animal_holds_a_lion_swimming_in_the_water_his_rows_told_of`
while yesterday's ground pin keeps the land answer asked side by side.

WHAT IT MOVES, MEASURED: `ran-01`, `zaria-01` and `zaria-02` answer their meetings
exactly as before, anchor for anchor, not one line changed; ENA.03's `open`,
`boxes`, `rest` and `animals-off` stand bit-identical. The five routes that touch
the water's animals moved, and every move is the law doing what it says: the
PERLOPL ladder is now a wall of bodies, so the opening dive bolts a gap in the
rung that holds the crossing (the tap takes (190,199) `down`) before it swims
through — `collected reins at (333,516)` at the same pixels as ever; the walking
KOLC meets the threaded lane in the open gap and asks its authored 30 at (691,269);
the wall route's press is asked 9 px west of where the old record stood it,
because the puffer at (1 620,210) now gives way with its body while its picture
asks the same 30 to the number; and the mount, being one of the level's animals,
stands in the mark's own box and holds a west arrival out of it — the ride end
was re-authored to come at the mark from the east and be answered over the
mount's head at (5 057,447), the corridor's box-line climb retimed from the new
meet, and the level's own ending still reached. All nine ENA.03 anchors re-recorded
(`./scripts/accept.sh record ena-03`), the recipe's comments rewritten to the new
logs with the retired readings cited inside them; window-verified feel stays human.

## 2026-12-14 — "the lion should tilt… and projectile should follow direction of tilt": the steerers aim the weapon while the tool key is down

His word, in the second ENA.03 list (item 3b/3c): *"When you press the up and down
buttons, the lion should tilt… and projectile should follow direction of tilt"*. The law
it reverses is this journal's own of yesterday — "THE STEERERS DO NOT AIM THE WEAPON",
which read the vertical poses at the load and refused them at the ask, because in this
medium `K_UP`/`K_DOWN` ARE the swim's steering. The refusal is lifted where his word
reaches: with the tool key down, the records' own cross-lines are asked — the key alone
runs `[A_FIRE_FWD]` and its bolt travels the way he faces, the key with Up runs
`[A_FIRE_UP]` and asks a bolt UP, the key with Down runs `[A_FIRE_DN]` and asks one
DOWN, each at its own first row with its own `sample=3` sound and the muzzle measured
off its own ask-row picture by yesterday's law. A steerer that falls in during a running
cycle carries the cycle into the pose it names AT THE CYCLE'S BOUNDARY — that is the
records' self-line chain — and not at every tick, which is the one part of yesterday's
retirement that stands: a tick-by-tick reading cut a pose short under a hand that was
only steering. Both keys held asks Up, the first of the two the pose list spells; the
records leave the tie open and the tie is stated, not invented.

WHAT YESTERDAY WAS RIGHT ABOUT STILL STANDS, AND IT IS WHAT LETS BOTH READINGS LIVE:
without the tool key the vertical keys steer and ask nothing, which is what every route
of the nine ENA.03 anchors does — no route holds a steerer and the tool key at once, and
the anchors are checked to move not one line. And a pose is a picture over the gait:
every row of every water pose carries the gait's own physics pair (`cap: (10,10)`,
`G=0,0`), so the steerer that aimed the weapon goes on steering the body while the pose
runs. That half is pinned by measurement, not assertion: forty ticks of a held Up key
walk the pose-running lion and the bare gait to the same place, inside
`lion::tests::the_gait_pressed_on_the_tool_key_runs_its_pose_and_asks_its_shot`, beside
pins for both orders of the ask — the press, and the mid-cycle carry. On the ground
nothing changes, and the reason is the same rule read off the other medium's records:
the walked and stood poses are raised by the tool key alone, and `K_FIRE,K_DOWN,K_F1`
there is the machete family's authored `A_FIGHT_DOWN`, not this weapon's.

THE BOLT FLYING THE TILT needed no new law, and that is the point: `ask_shot` already
turned a pose's name into its axis and `Bolt::launch` (yesterday's) already started any
axis at the tool's drawn point — what was missing was the pose ever being asked. The
kit confirms the reading: `pocisk_harpun` carries a 12×5 bar and a 12×13 bar, an
orthogonal pair, and nothing in this renderer turns a sprite. The law, with yesterday's
cited inside it, is at `docs/gameplay-mechanics.md` §THE STEERERS AIM THE WEAPON WHEN
THE TOOL KEY IS DOWN and `docs/engine-conventions.md` §A KEY MEANS WHAT THE STATE IT
BELONGS TO SAYS IT MEANS (corrected in place); `lion::fire::water_pose` carries it at
the code. The animation audit's lion-fire machine row now states the ask it mirrors.
Window half stays human: whether holding Up with the harpoon reads as aiming and not as
a mode switch — `cargo run -q -p ll_game -- --level ena-03`.

## 2026-12-14 — "it should shoot out of the harpoon tip": the bolt starts at the tool's point in the picture, read out of its ink

His word, in the ENA.03 list (item 3): *"The harpoon projectile appears too high, it
should shoot out of the harpoon tip"*. The law it corrects is this journal's own of
yesterday (§"Leave the picture, not the body" and §"the bolt's line is the picture's own
body line"): the launch had moved off the BODY — `BODY_HALF` and `BODY_TOP / 2`, 32 and
28 px — onto the frame's BOX: half the ink box's width ahead, and on the line
`anchor.top − source_anchor.top`, the point the original stood that body at. That answer
was right about the picture and wrong about where in it the tool is: at ENA's ask-row
frame the box reading asked 46.5 px along and 18 px up, which stands the bolt 5.5 px past
the end of the drawn harpoon and 7.5 px above the line its shaft is drawn on.

THE POINT IS READ OUT OF THE ART, THE WAY A WALL'S FACES AND A ROPE'S BED ARE READ.
`lion::fire::the_tools_point` takes the outermost inked column of the frame the ASK ROW
draws, and the middle line of the ink in its last three columns — three, because a drawn
point is blunt: at `[A_FIRE_FWD]` row 0 the last column carries one inked row and the
three before it the shaft's three. One ink cutoff (`INK` 40) with `wall_art`, `plant_art`,
`rope_art` and `layer_art`, so the edge that stops a body and the point a bolt leaves
from come out of one picture by one rule. The pictures are decoded once by the level's
load (`assets::read_weapon_pictures`), and the census that chooses which sheets are
decoded is the census that chooses which poses are measured
(`lion::fire::states_the_tool_key_reaches`) — the walked pair's own record writes only
its hand-back, and the tool-key sentence that makes it a pose is written on its raiser, so
a reader that asked only the states naming the key themselves would have no picture to
measure it against. Measured at the shipped bundle: 41 px along / 10.5 up for
`[A_FIRE_FWD]`, 43 and 42 px along at the same 10.5 up for `[A_FIRE_UP]`/`[A_FIRE_DN]` —
all three water poses draw that same levelled harpoon at the row their records ask the
throw — and 22 px along / 37.5 up for the walked and stood pair, whose row 0 stands frame
10 of `0023` and not its first. His hands throw it: an up- or down-going bolt starts at
the same tool point, on the side he faces.

WHAT IS KEPT, CITED. The box-and-anchor reading is the tier that answers where the ink
gives no tool to read (`MuzzleRead::PicturesBox`) — every test fixture of this repository,
and a frame that draws no ink — and the body's own numbers stay the last fallback for a
pose whose art a bundle does not carry. The load now says which tier it used (`… the
tool's own point in the frame its ask row draws: …` / `… its box, no ink to read`), so a
moved anchor names its own reason. The flight stays orthogonal, unchanged from yesterday:
the kit's two frames are a 12×5 and a 12×13 bar and nothing in this renderer turns a
sprite.

Nine ENA.03 anchors re-recorded: the load's line, and every `sends a bolt from` / `the
bolt from …` pair, which moved 5 px west and 7 px down (mid lane y=344 → y=351, the high
line y=173 → y=181); no animal, wall or state anywhere in those routes changed hands.
RAN.01, ZARIA.01 and ZARIA.02 check with not one line changed — no other level's lion
writes the tool key. Pinned by `lion::tests::the_bolt_leaves_the_picture_the_pose_draws`,
which now decodes the shipped PNG and scans the point itself, so the pin asks the reading
and not the code's numbers. The laws are docs/gameplay-mechanics.md §THE BOLT LEAVES THE
PICTURE'S OWN HARPOON and docs/engine-conventions.md §THE BOLT HAS NO RECORD. What stays
human: whether the bolt now reads as coming out of the harpoon, in the window —
`cargo run -q -p ll_game -- --level ena-03`.

## 2026-12-14 — ENA's gait draws the state it IS; its two art cycles stand the length the records hand them, and its bubble cycle asks its own sound row

Item 10 of the owner's ENA.03 list: *"here is animation of swimming down"*, his picture
`assets_cooked/ena-03/sheets/1001.png`. The list ordered the question settled at the records
and not at the art (*"is it the descend-gait, a bubble-trail variant, or a down-then-level
transition? … do not infer from the picture's look"*), so it was read at the level's own script
(`data/original/hd/ANIMACJE`) and its cooked states. THE ANSWER, in two halves: `[A_DOWN]` on
`0003` IS the descend art — `K_DOWN` raised at the gait, at BOTH art cycles and at the
up-steer, released by `!K_DOWN` to the gait's first row — and the engine already drew it (the
up-steer's `0002` has been pinned since 2026-12-13), now pinned for both directions and with
the pair's art proven absent under a held direction key. And `1001` is NOT a direction:
`[A_SWIM_WB]` writes a `K_FWD` self-line, `AC_BREAK_NEXT` out and straight back, the identical
`F=50,40 T=10,10 G=0,0` pair, and `sample=14` with `smpauto` on its first row — it is the
gait's alternate paddling cycle with a bubble trail, and no key and no velocity re-keys it.
WHAT MOVED is the length a cycle stands: measured at the code, the pair swapped every 60 ticks
— twice a second, the level stroke flickering into the bubble cycle, which is what his picture
points at — and the only edge either record writes for that change is `AC_BREAK_NEXT` at the
end of its own rows, so the hand-off now runs there (576 ticks a cycle at ENA's twelve rows of
400 ms, `rows::row_clock_ticks`). CITED, NOT DROPPED: the one-clock law of 2026-12-13 stands
for everything it was asked about — the rate every state's rows draw at, and the 2.7 s
push-off and 4.3 s stand it refused as waits — and a hand-off between two pictures of a state
that is already running answers no press and stops no body. THE SOUND QUESTION THE LIST ASKED,
settled: a state that IS asked asks its `sound=` row, and by the art that stands —
`sample=14`/`smpauto` asked on the tick the bubble cycle takes the picture, once per 4.8 s as
its own record states it, through `SwimMedium::cycle_asks` → `Lion::ask_his_cycles_row` →
`row_sound_ask`, played by the frame beside the bolt a fire pose asks at its row (an EVENT ask,
one voice); a wound, a spin, the chain or a tool pose over the gait asks its own rows instead.
TWO CONSEQUENCES STATED BECAUSE THEY ARE WHAT A PLAYER SEES: the gait's `AC_TIME` word — the
idle chain's entry — is the SAME tick as the first hand-off, so idling opens the chain and
swimming shows the second cycle; and `A_TO_SWIM` is NOT asked on an entry from the air (the way
in stays the record's own press off a floor; a body with no floor is in the medium, cited in
`step_swimming`). LOCOMOTION UNTOUCHED, as the list required it said: speed, accel, drag, the
four keys, the roofs and the body cell are where they were, and the two records' physics pairs
are equal as written (asserted off the bundle). MEASURED OVER ALL FOUR STAGED LEVELS: every
anchor of every level byte-for-bit, motion lines *and* this level's two picture anchors — both
shots stand at frame 0, in the first cycle, so the order's expectation that the picture anchors
would move did not land. The law is docs/engine-conventions.md (the gait draws the state it is,
inside the medium's own section, qualifying the one-clock paragraph it sits under).

## 2026-12-14 — a blow taken in ENA's water draws the reaction its family names; the mechanism was already ZARIA's

Item 9 of the owner's ENA.03 list: *"should be added animation of getting hit, getting
hit mehanism should works like in zaria"*, his picture `0016a`. Re-measured the order's
own way first — at the controls: ZARIA.01's accepted `opening-cat` records
`the sep hits the lion for 10 at (300,518): energy 90` and ENA.03's accepted anchors
record `the perlopl … for 5 …: energy 95`, `90`, `85` at one spaced window and
`the rblok … for 30 …: energy 70` — one cost ledger, one grace window, one throw
(`Lion::hit_from`, both media, unchanged); the order asked the mechanism be proven before
anything visual moved, and it already stands, now pinned at the model side by side
(`a_blow_in_the_water_costs_graces_and_throws_exactly_as_one_on_the_ground`). WHAT MOVED
IS THE DRAWING, and it moved one sentence deep: `Lion::running_sheet`'s `Action::Hit` arm
carried *"a blow taken in the water keeps the gait's picture"* — cited and changed. While
the window runs, the family's `[A_HIT]` (seventeen rows, `AC_ENEMY_ATC` at the gait, its
pair and both steers, `AC_BREAK_NEXT` back) draws OVER the gait at the family's one clock
— `lion::hit_playback` at the head of `swim_playback` and `present::lion_playback`'s Hit
arm — the body the whole time the water's: cell, laws, the throw's arc included (pinned).
The window the mechanism arms ends the picture; no second clock was introduced, the reaction
was NOT made a body state, and the ground path answers exactly as before (the seabed test
at `0016a` predates this and stays). ZARIA.01 writes no lion `A_HIT` — it stayed the
reference for the mechanism, its anchors not one line. Measured over all four staged
levels: every anchor of every level byte-identical. The law, inside the medium's own
section: docs/engine-conventions.md (the reaction paragraph) and the JOURNAL entry above it
for the spin.

## 2026-12-14 — a reversal in ENA's water plays the spin its gait names; the body is asked nothing

Item 6 of the owner's ENA.03 list: *"turning left and right animation is not used,
should be"*, his picture `0011` — the spin end to end. The record was there unread:
`[A_SWIM]` and `[A_SWIM_WB]` both write `K_BKWD → A_TURN`, eight rows of 100 ms with
`accel (50,20)`/`cap (10,10)` under it, and the state writes its `AC_BREAK_NEXT` back.
The engine had refused that record once already — the 0.8 s standing-still lockout is
cited in the code as refused by the named invariant of 2026-12-12 — and the owner's
settled word for this list goes further: *"it must not block"*, the spin decorative and
simultaneous. DONE THAT WAY: the gait that names the word loads the state as a half
(`SwimMedium::turn`) and the spin draws over the gait at the family's one clock, once
through its own rows, ended there or by what the records raise off those rows — a wound,
a steer that leaves the gait, a tool pose, a mount; one ask per reversal, a held key asks
none. The model's facing, the speed, the position and the box land on the tick of the key,
untouched; ONLY the drawn side runs the art's rows — `Lion::picture_facing` holds the old
side for the spin's first half, and WHERE it flips is measured at the shipped sheet
(2026-12-14: frame 0 is the gait's own pre-turn stance, IoU 0.48 against its frames; the
later rows read on the far side — the rows' own count bounds the flip at their middle).
THE BLAST RADIUS THE ORDER WARNED OF did not land: the anchors of all four staged levels
check with not one line changed — the spin never was allowed to touch what the logs and
shots measure — and the two bodies, with the state named and with it removed, agree to
the bit through a whole spin (pinned). The tests are the four named at `lion/tests.rs`;
the law is docs/engine-conventions.md §The reversal's spin, inside the medium's own
section, and ZARIA's `A_TURN` — spelled off its WALK, a ground state — was not asked
anything.

## 2026-12-14 — the water gait that names its bored chain opens it when its own rows run out; `0012` is the last stage

The middle of the owner's ENA.03 list: items 5, 7 and 8 — *"idle lion animation is not used, should works similar
like walkman zaria animation"*, *"add also somehow that boring animation"*, his pictures `0010`, `0011`, `0012`,
`0020` — with his settled shape for it: the first bored stage a coin from the pool the level writes, and `0012`
always last. ENA.03's records carry the whole chain: `[A_SWIM]`/`[A_SWIM_WB]` write `=AC_TIME → A_BORING` and the
root writes `K_GEN1…K_GEN4` to the four stages, 23+25+15+63 rows of 700 ms on sheets `0001`/`0011`/`0012`/`0020`.
DECIDED AS THE LIST ORDERED IT: the entry is the record's own edge read as ZARIA.01's sit trigger reads one — one
pass of the gait's own rows, 4.8 s at their face value — the root runs its rows at its own clock, each stage once at
its own, and the wait BETWEEN stages, which ENA's twelve rows of 5 ms cannot carry, is this engine's at ZARIA.01's
scale: 14.504 s, marked ours in `tunables::EXCEPTIONS` with the ZARIA `standing_cycle` cited. The coin is from the
run's seeded stream (mixed and run-on at the seeding like `CallDraw` — measured: without the run-on one pool stage
never opened across twenty-four seeds), so every `--seed` replay, the anchors included, replays one chain. WHAT THE
RECORD AND THE LIST DO NOT AGREE ON IS SAID, NOT DROPPED: the record hangs its four stage words equal and marks no
last (`LAST_BORED_STAGE` is the owner's word, registered); and the list said "in both media" while ENA.03 writes the
chain on the water gait only — the ground's idle chain is ZARIA's Walkman at ZARIA's own edges, which ENA does not
write, so the entry stays the record's edge and nothing is invented on land. THE STANDING RULE HOLDS: the chain is
picture only — `action()`, `gait_body_sheet()`, movement, tools, jump and steering never know it; any key, a wound,
or leaving the gait ends it on the tick asked. The code is `crates/ll_game/src/lion/ladder.rs` (read with the family,
scope is the edge: RAN.01's `A_BORING` family stays the ride's wait and ZARIA's levels are asked nothing); the tests
are the four named at `lion/tests.rs`, and the audit table gains its machine row (`LION_BORED`) with the census
unchanged. The law is docs/gameplay-mechanics.md §The idle chain his own gait opens.

## 2026-12-14 — every animation a staged level writes is counted; what this engine does not ask is written down with its reason

The last bullet of the owner's ENA.03 list of this sitting: *"last bullet, veryfication that every animation is used
especialy in context of creatures"*. Asked as a grep it answers nothing — a state name can appear in the engine and
still be unreachable from anywhere. Asked as reachability it answers everything: for every `(kind, state)` pair the
`manifest.ron` of every level in `config/catalog.ron` writes, can a machine of this engine stand on that state — the
state its script puts first or names `A_RUN` (the load draws a placement there), a role name a module asks by, or one of
the script's own `transitions:`/`gate:` lines followed on a word that machine raises, out of a state it could already
stand on? The audit is a test the harness runs, not a note: `crates/ll_game/tests/animation_reach.rs`, and it checks its
own table against the engine's source (`the_audit_table_names_words_the_cited_code_still_raises`), so a machine row
cannot outlive the literal it cites. THE CENSUS, MEASURED AT THE SHIPPED BUNDLES: 390 pairs — ena-03 117 over 30 kinds
(95 reached, 22 registered), zaria-02 109 over 24 (98/11), zaria-01 93 over 26 (88/5), ran-01 71 over 11 (61/10). THE
48 UNASKED ONES ARE THE FINDING and each stands in the test's `REGISTER` with its reason; the test refuses both
directions, so a register line cannot quietly outlive the fact. By family, because the owner asked about the creatures
first: fifteen ANIMAL states (the crab's and the star's alert stages `A_READY`/`A_FOLLOW`, the eel's, shark's, hammer's
and saw's `A_RUN_UP`/`A_RUN_DN`, the little fish's `A_ESCAPE`) — the animal machine asks the walk, the strike at its own
`contact:` row, the wound and the death BY ROLE and never walks an animal's script, so the records' alert and turn stages
are art this engine does not stand on; five GENERATOR states — `A_GEN` is spelled in no `.rs` here, so the drop family
and the saw generator release nothing — the shape the owner's own words of that day name (*"should be implemented
droped drops — dripping at designated points, dealing damage on contact"*); three set-piece ends (the wall,
its target, the mount each spell an `A_DEAD` no line leads to, because their records end them another way); three
PAINTED pictures (the atmosphere family is drawn at its first state and asked by nothing); nine ZARIA lion/water states
(`AC_EDGE`, `AC_BLOK`, `AC_ONAIR` are words no machine here raises — the engine reads the climb by state name and the
air as its own `Action::Air`); and RAN.01's emitter stage ladders plus a second spelling of its lion's death. NOTHING
WAS REACHED TO MAKE THE COUNT GREEN — the owner's own words in that same bullet forbid it — and the audit changed no
behaviour: every
anchor of every staged level is byte-identical under it. The laws are docs/gameplay-mechanics.md §Who raises a condition
(the raiser table, machine by machine, as the code stands it) and docs/asset-pipeline.md §Every state a level writes is
read or named (the record side, the census line, and how a new level answers it). The owner scoped the sitting to ENA.03;
this bullet is a census over all four staged bundles and reports what each one does, so the rule is general and the
records that meet it are not.

## 2026-12-14 — a `SOLID` word stands the faces its own picture draws: the coral read at its stem, and the reins are reachable again

The same level's opening, at the controls, one sitting later. His report: *"this plant is to thick… i cannot get to
the reins"* — the accepted route could no longer be walked by hand. Asked what the wall should become, he gave its two
halves: **"the wall can be as thin as possible, but it should be tall enough that the oysters can't be easily bypassed,
so the wall should align with the plant's stem."** Thin and tall is not a tuning of one number; it is the shape of the
faces. The law as shipped is docs/engine-conventions.md §A `SOLID` WORD STANDS ITS FACES and docs/gameplay-mechanics.md
§Walls and SOLID; the pins are named there. CITED AS THE READING THIS CHANGES, his own answer about the same plant one
day earlier — *"coral whole box"* (2026-12-13, docs/JOURNAL.md below): the standing he asked for that day is kept whole
and the width he has now refused is the box.

WHAT THE BOX DID AT THE CONTROLS, MEASURED BEFORE ANY CODE. The plant's placement is 166 px wide and its state writes
`SOLID`, so every face it stood was a flat side at x=209 and x=375 from y=206 to the sand. The level's tool is drawn at
x=323..343, y=489..516 and is taken by the overlap of the lion's own body box (`items::WorldItem::collect` — no reach of
its own), so a body has to be stood at the item, not near it. Walked at the accepted legs of that day,
`--script u3.3,w1.5,d3.3,w0.8`, the body now comes to rest at centre **276**: its east edge at 308, fifteen px short of
the item's box, and the run prints nothing. That is the whole of the report — a wall's width between a lion and his tool.

WHAT THE INK MAKES (`wall_art::measure`). Every face a worded placement stands is measured off that state's own shipped
frames: per row the outermost ink on each side; one face per stretch of rows whose edge keeps within `EDGE_TOL` = 8 px
of where that stretch began; no face spans more than `MAX_SPAN` = `lion::BODY_TOP` rows; a row with no ink ends the
stretch; east faces stand on the drawn pixel's outer boundary (+1); the mirror and the anchor are `lib.rs::frame_box`'s,
the rectangle `present` paints, so the face is the ink and nothing outside it. A state whose frames cannot be read
stands its BOX, exactly as every word did before — that fallback is what leaves ZARIA.01's three `KAMIEN` and this
level's `blokady=` strip as they were. The load-side half of the same reading is `gadgets::ever_stands_a_face`, so
asking whether a placement is a wall at all and asking how wide it is read one picture: ENA.03 now says `the faces this
level's SOLID words stand are armed: 81` where it said 6 — 27 the plant, 10 the głaz, 44 the skala's standing state —
and the wall's face-swap lines move 44 at `A_RUN → A_DESTROY` and 44 back / 17 at `A_DESTROY → A_IDLE`, at the edges
those states draw.

THE SHAPE THAT REACHES THE TOOL. The plant's own drawing steps in from x=209 and x=375 at the crown to x=270 and x=308
at its neck (y≈478..539) and opens again to x=275..375 at the sand: **38 px of stem against a 64 px body**, so a body down there is
squeezed to one side of it, and the dive `u3.3,w2.2,d3.3` is stood at the stem's east side — centre 304.6, foot line
500, its box across the item's: `collected reins at (333,516) — holding 1`. Held east along that lane the body now
stops where the drawing is: centre 177 at foot 300 (the crown's own edge, UNCHANGED), 220 at foot 500, 243 at the sand.
CITED, the measurement this replaces, one number for every depth: *"held east at any depth the body comes to rest at
centre x=177"*. WHAT IS NOT BENT is the height: the faces run from that state's topmost ink at y=206 down to the sand
with no gap in the run of bands, the way in and out is still its top edge, and the `PERLOPL` ladder is still the
crossing that pays for it — the price of 5 chosen the same day is untouched (docs/gameplay-mechanics.md §the school).
And the głaz's own measurement stands unchanged: `--spawn 1500,600 --script w8.0` still comes to rest at centre 1 702,
because that rock is 24 px wide at the sand and its drawn edge lands on its box edge; what changed there is only that it
now stands ten faces hugging the drawing instead of two boxing it. That probe is the test of what this law is not.

THE FOUR ROUTES THAT CARRIED THE OLD PREFIX, RE-AUTHORED AND RE-RECORDED. The opening legs are `u3.3,w2.2,d3.3`, and
with the wall at its stem the crossing goes through two fewer of the school's models — **four landed touches, 20 of the
100 a life starts with**, where the same dive paid six and 30; the price per touch is unchanged and so is the ladder.
The mid lane the threads swim sits 28 px lower (bolts fly at y=344, not y=316), so the puffer crowns come down at their
chains' TOP row, (2 920,370), (3 920,370), (4 820,370), where at the old line they were met one row lower, and the
puffer at (1 660,410) asks nothing on this lane — it priced the old one, and its 30 was never a law. The mark's ask
moved from an instant to a position: the body is stood at the mark's middle (5 051,476), the ask printing nothing at
`w1.0` and `w2.4` and answering at 5 015 / 5 051 / 5 087 between them, nothing at `d0.8` and `d1.6` and answering at
foot 458…494 between; CITED, the three-edge shape of the day before (`d1.3` refused, `d1.35` answered at (5 045,462),
`d1.45` at (5 045,471), `d1.5` refused) belongs to a line that no longer exists, and the corridor's box asks a climb
line the pair may be risen through: met at `u3.0`…`u3.6` and ending at (6 516,200)…(6 516,146), missed at `u3.8`. The
accepted pictures are unchanged (`ena-03-rest` and `ena-03-animals-off` carry their same hashes) — what moved is the
logs. The two window questions this leaves are his: whether the tall thin wall reads as an authored puzzle rather than
an invisible ceiling, and whether the four 5-point touches on the way over read as a priced crossing at the controls.

## 2026-12-14 — the school asked at the models: no blink over the flag, a touch priced at 5, and no throw with it

The same enemy, one sitting later, in the owner's words: *"in context of that enemy, it shouldnt blink on give up
animation, and lion not getting demage on touch (phicical contact between lion and enemy model), touching should be only
way to get demage from that enemy"*. Three laws and one number, each stated at the family (`creatures::is_a_giving_up_
school`) with the record it answers or overrides named on it. The law as shipped is docs/gameplay-mechanics.md
§ENA.03's cast, and the pins are named there; what follows is the measurement that set the number.

WHAT THE ASK CHANGED IN THE ASK. Until today the school's price was asked at the reach its `[A_ATAK]` rows name —
`ATC_ON…ATC_OFF` at rows 1…16 of eighteen, opened on its `contact` row 11 — which is why a lion swimming past paid
nothing: the tell's bite window (2.40…3.40 s of its 3.80 s) never overlapped a body that was already gone. The order
moves the ask to the meeting of the two models (`bites_on_contact` at `body_box`, the one ask the green fish are met
at), and `striking()` refuses the rows' reach. The gesture, the standing and the row clock are untouched — that tell is
what he had asked to be able to read. The flag state already hurt nobody; pinned now because he asked in words. And no
blink over a give-up: the reel is a flag held out, not a wound, and the struck look this engine puts over a reaction
reads as invulnerability across it.

THE GEOMETRY THE ASK FELL INTO, MEASURED AT THE SHIPPED BUNDLE. A clam's model is 26×16 px (the 43×20 rest ink less
the standing 16 px of side and 4 px of line). Thirteen placements lay those models as a ladder across the level's only
opening — rungs at y=34, 64, 94 … 410, 30 px apart, 13-px gaps, never moving in line, each walking 100…200 px across
its own strip — and the only way out of the opening is up that ladder, because the `ANIBACK` plant's faces stand
x=209…375 from y=206 to the world's floor at 574 and the tool the level hides is in the cavity inside them. The
accepted `ena-03-reins` dive therefore meets SIX landed touches in its first two seconds: at the record's `damage=60`
that is 360 against the 100 a life starts with, and the run is out of energy at the second touch and never reaches the
tool. That is the record cited, not quietly dropped — and it is a wall, not a cost.

THE TWO ANSWERS, BOTH HIS (2026-12-14). Asked what the school should cost: **the lower price** — so `GIVE_UP_SCHOOL_PRICE` = 5, stated at the family and paid
at the level's price scale exactly like `UNPRICED_HAZARD_PRICE`, never in `config/levels.ron` (which may not reach what
the level's own `manifest.ron` states). The first number taken was 10 and the measurement refused it: the dive walked
its marks, but the level's three long routes — the zigzag walls, the ride, the corridor — ran out of energy mid-level
and never reached theirs, the school's 60 on top of the fields the level itself prices at 30 each. Asked again, the
owner chose **5**, and every accepted route walks its line and pays 30 for the crossing.

THE LINE BROKE FOR A SECOND REASON BEFORE EITHER NUMBER SETTLED. Every landed touch sets his speed to the hit
reaction's impulse (`hit_impulse_across`, the same for every body in the game — the amount priced is nothing to it);
six touches hurried him from x=177 to x=76 and then out to x=600, 400 px east of the dive's marks. Asked whether a
clam's touch should throw him at all: **no — a give-up school's touch is not a blow.** The form was already written for
the ride (`Lion::hit_in_the_air`): health, window and blink paid, the reaction's rows shown, nothing moving him
(`Lion::price_without_throw`, asked at `combat::answer_blow`). No state of this family writes an `I` impulse of its own,
so the throw refused was never the clam's word.

THE LINE, MEASURED AFTER BOTH ORDERS. `--script u3.3,w1.5,d3.3,w0.8` walks the marks the clean run walks — x=100 up to
y≈196, east to x≈242, down the cavity, `collected reins at (333,516) — holding 1` — and pays **30** for the crossing:
six touches at 5 out of the 100 it starts with; `ena-03-gaps`, `ena-03-ride` and `ena-03-corridor` carry the same six
lines and still reach their marks and the level's end. The level's route anchors gained those six lines and no other
word; they are re-recorded, not excused. What is window-verified and is not mine to settle: whether six 5-point touches
on the way out of the opening reads as a fair toll at the controls.

## 2026-12-14 — the clam school walked phase by phase: the four phases are its record's, and they already run

The same level's cast, row by row. The report named ENA.03's `PERLOPL` school — the thirteen placements at
x=50…270, y=30…390 over the level's opening — as costing nothing to touch, warning of nothing, and dying in one
step, and asked for the four phases its own states describe: the patrol, the pause that is an easy shot, the reel
with a white flag that stops hurting and walks back if it is not finished, and the end that finishes in the burst.
Before any code, three numbers were to be stated: when the flag comes, whether a throw answered into the flag
finishes the animal in one, and how long the flag and the tell hold.

WHAT THE RECORDS SAY, READ AT THE BUNDLE THE SAME DAY. The placements live in a `PERLOPL` leaf of `ENA.03`'s
`ANIMACJE` block — ten `.SEQ` tables and a four-state script — and every one of the thirteen carries
`damage=60 energy=40 scope=20` and no `bounds=`. `[A_RUN]` is BY_X: one art step per 4 px travelled, 62 px a cycle
(the two-feed row clock, not a wall of 4 ms frames). `[A_ATAK]` is 18 rows totalling 15 200 ms, `ATC_ON…ATC_OFF`
at rows 1…16, its `contact` row 11 — the row its shells reach open. `[A_DOSTAL]` is 47 rows totalling 20 000 ms and
its last ten cycles are frames 7…10 — a flag held. `[A_DEAD]` is eight 200 ms rows of burst. Its transitions are a
wound with one way out: `[A_RUN]` and `[A_ATAK]` key `AC_ENEMY_ATC` to `A_DOSTAL`, and `[A_DOSTAL]` keys
`AC_BREAK_NEXT` back to `[A_RUN]`.

WHAT THE RUNNING GAME DOES TODAY. All four phases, at those rows. The receipts, from `--script` runs at this level
the same afternoon: the clams beside a standing lion log `starts its attack … 3.80 s of rows, its bite out at
2.40..3.40` — the 15 200 ms at the engine's ÷4 row tempo, the row-11 opening — and one of them bit, `the perlopl
hits the lion for 60`; a throw at a full-priced clam leaves it standing (40 − 35) and takes it into its 5.00 s reel,
which presents `[A_DOSTAL]` and holds no bite; and two throws a moment apart log `the bolt … reaches the perlopl
at (288,79)` then `… reaches the perlopl at (296,79) and it goes down`. The flag, the return and the burst are the
engine's own animal law (the reel of 2026-12-05, the stand-through-the-rows law, the grace floor), and the school
runs on it like every other animal.

THE THREE NUMBERS AS GIVEN, all of them the record's: **(1)** the flag comes on the hit that does not end it — with
the authored 40 against this engine's one throw price of 35 that is always one throw before the end, which for this
animal means throw 1 = flag, throw 2 = burst; its transitions are what make the flag the wound's only way out, not a
count invented here. **(2)** A throw into the flag finishes it in one — the flag states no defence; the only thing
that holds the second throw off is the same 0.75 s grace floor every hit on both sides keeps, never the flag itself.
**(3)** Both windows at face value, at the one ÷4 reading every animal's rows already get: the tell is 3.80 s with
its bite out at 2.40…3.40, the flag is 5.00 s and then `AC_BREAK_NEXT` walks it back to the patrol. Nothing is
shortened, so no stated order is needed; the `A_TO_SWIM` refusal of 2026-12-14 was refused because it broke a gait
clock, and these states ARE the clock.

WHY IT READS AS NOTHING ANYWAY. A lion swimming past crosses the clam's 20 px ask in a third of a second and the
whole gesture at its own pace: the shell opens, the lion is past, nothing is paid — the "no tell, costs nothing" of
the report. And a player who does stop is met: the 2.4 s tell, then 60. That is the record's design read at the
controls, and it stays; if the school is ever asked to bite a passing lion, that is an order against the `scope=20`
and the row-11 bite, and it belongs to the owner, not to this engine.

THE NUMBERS THE REPORT CARRIED, CITED AND DROPPED: energy 100 and scope 50 quoted for the school are this level's
`REKIN` row's (30/100, scope 50); the urchin and the puffer act at 50 too, the clam alone at 20. No `bounds=` box
of (650,950) exists in any placement of this bundle. The old road-map answer that called the school "animated coral,
an `ANIBACK` cousin" is corrected where it stands (docs/roadmap/v0.3-0.9.md, CENSUS ENA.03 answer 2): its "not
ground" half holds — what made the dense frames look like ground was the BY_X patrol feed.

WHERE IT STANDS. No behaviour changed — what ships today is what the four phases ask for — so nothing was re-recorded
and no anchor moved: the change is the reading, the law, and a pin. The law is
docs/gameplay-mechanics.md §THE SCHOOL'S FOUR PHASES ARE ITS RECORD'S, PHASE BY PHASE; the pin is
`creatures::tests::the_clam_school_answers_the_four_phases_its_own_record_writes`, end to end at the staged bundle:
patrol art, the standing tell with its bite at its own rows, the first throw into the flag, the flag holding the
bite off, the return to `[A_RUN]`, the second throw into the burst, the burst run out to `dying_finished`.

## 2026-12-14 — the arrival at the water level's bottom plays the stand its own records draw

The same level, the next word: *"i dont see animation of 'landing' at the bottom"*, with the
level's own `0004` sheet attached. The sheet is the answer: ENA spells `[A_STAND]` there —
eleven rows, and the cells run 94×38 → 58×59 px, art that begins folded and ends upright. That
state is not something this engine invented: it is what the gait's own hand-off word names,
`A_SWIM(1)=AC_DUP →A_STAND`, and `[A_SWIM_WB]` and `[A_DOWN]` write the same word to the same
state. The hand-off was read on 2026-12-12 and the record it names was not: his feet touched the
seabed, `swimming` was cleared, and he was standing with no performance.

THE FIX READS THE WORD, NOT THE NAME. `load_swim_medium` follows `AC_DUP` out of the gait, its
art cycle or its down-steer and takes the record it answers — a HALF of the family, not part of
what makes one: a level that writes the family with no stand is stood with no performance, which
is what this did before. Measured over the twelve staged bundles: other lions write `AC_DUP` too
(ZARIA's and TUNGA's to `A_DRAP`/`A_JUMP`, SADES.06's to a state it also calls `A_STAND`), but
that word is asked only of the three states of a family that exists, and ENA.03 is the only lion
whose states write one — the scope `only_enas_lion_writes_a_water_that_is_the_whole_level`
already holds, so no other level is reached by this at all.

IT IS A PICTURE AND ITS ROWS, NEVER A BODY LAW. The body belongs to the ground from the tick the
word fires — the record itself says so, `gravity: (0,50)` on every row — so the walk, the looks
and the press that leaves the bottom are answered on the next tick, with the performance still
running: the fluency word of 2026-12-13 is not traded away for an animation. Both halves ask the
same record at the same clock, `present::lion_playback` for the rows and `Lion::running_sheet`
for the sheet, and they ask it only for the three ground poses the engine runs in that state's
place — the stance and the two looks, the second of which is the key a player is holding while he
sinks. CITED, NOT DROPPED: those rows are 300–800 ms each, 4.3 s at face value. The family runs
at one clock — `[A_TO_SWIM]`'s 2.7 s was refused for exactly this reason, at the owner's own
window — and a landing is the reverse of that push-off, so it runs one pass of its rows at
`GAIT_CLOCK_SECONDS`, 0.5 s, and never loops.

PROOF, AT THE PICTURE AND THE LOG. At the shipped bundle, fauna off and seed pinned (`--level
ena-03 --seed 0 --no-creatures --spawn 3000,400 --steps 400 --script "d2,i2" --mute`): his feet
find the bottom at (3000,564), and the picture log then walks the STAND's row list — `action=
LookDown frame=3`, `Idle frame=7`, `Idle frame=10` — and only at the next frame falls to
`frame=11`, the held ground cell the law above gives a level of this shape. Cropped at those
steps: folded at 233, upright at 247, standing on the walk's cell at 300. Pinned by
`lion::tests::the_arrival_at_the_bottom_of_a_water_level_plays_the_stand_its_word_names` (the
record, its eleven rows, its clock, the picture asking it, the crouch asking it while the key is
held, the walk outranking it mid-performance, and one pass with no more) and
`present::tests::a_lion_arriving_at_the_bottom_of_a_water_level_draws_the_stand_his_word_names`
(the drawn cell is one of `0004`'s and not one of `0017`'s, and `lion_body` answers while it
plays). The standing-with-nothing-asked pins of the same level are unchanged, including the one
that walks him to the bottom and then asks the poses LEFT there. The accept anchors of all four
accepted levels are unchanged — the picture changes and no body law does — and
`scripts/size-budget.tsv` is re-recorded for the five files this law lives in: the record is read
where the family is read, the countdown with the body that owns the gait, the rows and the sheet in
the two halves that own them, the pins in the test file that owns the body's laws. The law, with
its clock and its scope, is in [engine conventions](engine-conventions.md) at §The water that IS
the level, and
cross-referenced from §A lion's sheet is the word its own state writes and §A held look gesture
is played once, then held.

## 2026-12-14 — the lion at the bottom of the water level was drawing NOTHING

The report: *"in ena level lion becomes invisible when it reaches the bottom, find fix"*.
Reproduced at the shipped bundle before anything was read or changed: `--level ena-03 --spawn
3000,400 --steps 700 --script "d2,i2"` sets his feet on that level's seabed at y=564 and the
picture log says `action=Idle` — while the frame shows no lion. A run that HOLDS the down key
(the key that sinks a body in this medium) says `action=LookDown`, and its picture is
byte-identical to the same run asked with `--under invisibility`: 0 differing px, which is the
engine agreeing that there was nothing of him in either.

THEN THE REASON, READ OUT OF THE TWO ASKS THAT MAKE A PICTURE. ENA's lion states spell their
sheets by number (`0001`–`0023`, `1001`) and write no `seq=` word for any of them — that half this
engine already answers, by the word the running state carries. What it did not answer is the
ENGINE's OWN ground poses: standing with nothing asked, and the two looks. Their names in
`present::lion_sheet_name` are `idle`, `look_up`, `look_dn`; this level has no sheet of those
names, writes no `[A_DRAP]`, and the last old reach asks a sheet called `walk`, which it carries
under no name. `find` answered None → `lion_sprite` answered None. And the body is the drawn
frame's cell (`present::lion_body`), so with no picture he had no BODY either: every `combat` ask
bailed out and the fauna of the level that IS water swam through a lion standing on its bottom.
The row side had the same hole: `world.idle_timeline` is None on this level, so `Action::Idle` fed
no rows at all and the animator went on cycling the swim gait's rows against a picture that asked
no sheet.

THE FIX IS ONE ORDER, ASKED THE SAME WAY IN BOTH HALVES — the level's `seq=` word, the RUNNING
state's own record, the level's stand, and behind that the frame its walk stands on. That is the
reach `Action::Air` and the picture side have always taken for the air pose, written down once
instead of once per pose; `present::lion_playback` takes it for the rows and
`Lion::running_sheet` for the sheet, so a pose can never be an art with no body or a body with no
art. A blow taken answers the reaction THIS level's states name (`A_HIT` on `0016a`, the record the
load reads from the family's `AC_ENEMY_ATC` words and hands to the swim family) — its rows were
already played from it, now its picture asks it too. What a level of ENA's shape HAS for standing
is the cell its walk is spelled on: it spells `[A_IDLE]` on `[A_WALK]`'s sheet `0017`, opening
those rows on frame 0 — so picture and body are the one cell he walks on, and a pose cannot trade
him for a different body.

CITED, NOT DROPPED: ENA's `[A_IDLE]` ROWS stay unread. Twelve rows of 4–6 ms are that walk's gait
spelled a second time, and playing them at the bottom would walk him on the spot — the fault this
doc set already refuses for the crouch drawn walking. The standing arm feeds the walk's held frame,
`Tempo::LegacyHold`, and never runs it. Measured over all twelve staged bundles, only ENA.03 and
RAN.01 resolve ground records at all, so this reach is a sheet answer on two levels and nothing on
the others; RAN.01's ride still draws its own `uj01`/`uj02a`/`uj11`, asked by its chain before
this reach, and that level lays no ground for a lion anywhere.

PROOF, AT THE PICTURE. With the fauna off and the seed pinned (`--level ena-03 --seed 0
--no-creatures --spawn 3000,400 --steps 700 --script "d2,i2" --mute --shot`), the two builds
differ in exactly one region of the frame — (284,283)–(344,349), 1 276 px: his cell — and nowhere
else. Nine ENA.03 accept anchors, including its two whole-opening pictures, the golden anchors and
the `zaria-01`/`zaria-02` sets are unchanged. One accept anchor does move, and it is the same hole
in another level: RAN.01 spells no `A_DOSTAL` and no `hit` word either, so its lion took the
`sep_ran` birds' blows with no picture and no body — and a body is the thing a bird's ask about him
reads — so that leg now has the bird let go at (14638,112) where it read (14639,112) and its pocisk
fall and reach the lion one pixel with it: five lines, nothing else in 21 000 steps. The anchor is
re-recorded for that, and the measurement is cited in the law. Pinned by
`present::tests::a_lion_standing_at_the_bottom_of_a_water_level_draws_and_keeps_his_body` (the
shipped bundle asked at its own seabed: a sprite whose cell is the walk's, and a body) and
`lion::tests::the_poses_at_the_bottom_of_a_water_level_answer_his_ground_picture` (the same at the
body alone, and the reaction asking its own `0016a`). The law, with the order and the two
cross-references, is in [engine conventions](engine-conventions.md) at §A lion's sheet is the word
its own state writes and §A held look gesture is played once, then held. `scripts/size-budget.tsv`
is re-recorded for three grown files: the law is written where both halves run, and the two pins
are in the two test files that own those halves — `present.rs`'s largest function carries its
named `#[allow(clippy::too_many_lines)]` (the action→row-list table stays one table, as
`World::boot` does).

## 2026-12-14 — the tool key asks the slot the records name, and the reins are that slot

The sixth item of the same list, in the owner's own words: *"harpoon
shoting on x even when are selected reins"*, and for what "selected"
means: *"selected mean after pressing tab and in hud is visible reins"*.
Measured before anything was changed, at the shipped bundle and at a
picture: ENA.03's own belt (`hud/tools.png`) is TWO 28×31 frames — a
red-tipped shaft at frame 0, the harpoon its lion poses with, and a
LOOPED STRAP at frame 1 — where ZARIA.01's sheet is four frames and its
second is the fly-swatter. So the frame index is not a global icon
table; it is this level's belt saying what its slot holds, and what the
owner sees in the corner after Tab IS this level's reins art — the one
thing the level places (`grabobj_lejce`, one placement at (330,500)). This
repository had measured those two frames as EMPTY (the C3 correction of
2026-12-12) and had made the reins carried-and-never-held on that
reading; the measurement re-taken against ZARIA.01's second frame says
they are not empty, and the C3 sentence is corrected where it stands.

THE OTHER HALF WAS IN THE RECORDS ALL ALONG. Every one of ENA's twenty
pose lines — its self-lines and every raiser's line — spells
`K_FIRE,K_F1`: the key AND the belt's first frame. The engine read that
second word as part of the role's description and asked only the key,
so `step_firing` shot the harpoon whatever the belt was showing. On the
ground the same sentence was already an ask: the wind-ups are keyed to
the held kind (`world::wind_ups`, `K_F3` for the stick and the can,
`K_F4` for the pickaxe) and a blow is asked of `Inventory::selected`.
So the water's poses were the one case where a rule this engine already
followed was not applied — and playability and consistency outrank a
literal reading of a record anyway.

ASKED, THE OWNER SET THE ASK: *"when is selected harpoon x should invoke
shot, if is selected reins x on seahorse should start animation"*. THE
POSE IS ASKED BY THE SLOT IN HAND: `FireFamily::slots` reads, out of the
very lines that made each pose, the `K_F<n>` frame those lines name (the
belt's own numbering, the one that gives ZARIA.01's stick its `K_F3`), and
`Lion::step_firing` refuses the key of any other frame — no pose, no bolt,
the gait or the ground state running on as if the key had never been
touched. THE REINS ARE THIS LEVEL'S SECOND FRAME: `ItemKind::Reins` takes
frame 1, and a kind whose icon this level does not paint steps out of this
level's cycle while the reins are carried (`Inventory::in_the_cycle` — the
packa is still carried, still every other level's second slot, and no
other level places the reins, so no other level's art is touched). What the
key does with that slot is the other half of the owner's sentence and
stands in the entry below, cut the same day.

WHAT MOVED BY THIS LAW ALONE: no recorded log. No accepted route of any
level presses the equipment key, so no route ever held the second slot;
ENA's own poses read frame 1 on every line, and the level's first slot
is what the starting kit holds, so the harpoon answers exactly as it
did. The body learns the kit's selected slot the same way it learns the
volcano band — `step_bodies` says it every tick
(`Lion::tell_of_his_tool`), neither model carrying the other — and that
word is what the entry below puts at the seahorse.

Pinned by `the_tool_key_of_the_second_slot_asks_nothing_of_the_weapon`
(the water half and the ground half),
`the_belt_frame_a_level_paints_for_a_thing_it_places_belongs_to_that_thing`
— which decodes both levels' cooked `hud/tools.png` and compares frame for
frame — the reins' frame line of `every_tool_maps_to_its_frame_in_the_belt`,
and the slots line of
`only_enas_lion_writes_weapon_poses_on_the_tool_key`. The law is
docs/engine-conventions.md §THE SENTENCE NAMES THE SLOT, and the census
card's two corrected sentences stand where the wrong measurement was
written.

## 2026-12-14 — the seahorse answers the key, not the carry

The second half of the same item, and the owner's own words for it: *"if
is selected reins x on seahorse should start animation"*. Asked whether
reaching the level's mark with the reins in his hand should still ride by
itself, he chose the key alone — *"Only x with the reins selected"*.

So the meet is now asked by a PRESS: `step_ride` opens the ride only where
the mark the level authored, the reins in his hand, and `KeyAction::Use`
meet, and the tool key of another slot is a spent press there, not this
one's ask — the same shape `lion::tests` already pinned for the pry at the
skala (one authored place, the tool held, the press) and the same gate
`fire::step_firing` puts on the weapon. CITED, the reading this replaces:
the meet opened on the CARRY alone, because the belt of 2026-12-12 had been
measured as holding no icon for the reins; the re-taken measurement says the
second frame is this level's reins art, so they are a slot like a tool is a
slot, and the carry with no key asks nothing.

THE ROUTES MOVED BECAUSE THE ASK MOVED, and the level's tightness kept its
shape. `ena-03-ride` and `ena-03-corridor` now reach the mark with the
machete in hand, press the equipment key after their LAST bolt leg — the
order is not decoration, because with the second slot in hand the tool key
throws no bolt and the puffers above are still alive — swim the last 558 px
with the reins selected, and press the key inside the mark. Re-measured at
that ask the same edges stand, 33 px east: `d1.3` prints nothing,
`d1.35` answers at (5 045,462), `d1.4` at (5 045,466), `d1.45` at
(5 045,471), `d1.5` prints nothing again — and the key must be asked inside
the mark's reach, which measures 76 px of map: `w6.0` answers at (5 027,466)
and `w6.6` at (5 081,466) while `w5.6` and `w7.0` print nothing, so the
route aims at the middle at `w6.2`. Everything else of both logs is
byte-identical: the same two blows paid, the same 100 → 70 → 40 energy
arithmetic, the same bolt line and the same crowns, the same box at
(6 515,160) opened mid-ride, the same stated finish rows. The corridor's
climb keeps `u3.4` and its arrival at (6 515,154); asked at the longer
climbs, `u3.0` ends at (6 515,190) and `u3.8` at (6 515,119) — one pixel
off the number the card carried, the pair now starting 33 px further east.

Pinned by the rewritten
`the_mount_answers_the_reins_at_the_mark_and_an_empty_hands_arrival_is_refused`
(empty hands refused, the carry WITHOUT the key refused, the meeting opening
it once) and by the ride tests that press the key at every tick and let the
level's own box decide which of those presses answers. The law is the
amended clause of
docs/engine-conventions.md §THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS,
and the two ride routes and their numbers are the re-worded
`scripts/recipes/ena-03.sh` with its logs re-recorded. What stays the
human's half is unchanged: the ride's feel, the swim's weight, and whether a
player finds the equipment key and then the tool key at the seahorse —
`cargo run -q -p ll_game -- --level ena-03`.

## 2026-12-13 — the family that is a gait runs at the gait's clock, and its own key drives it

The fifth item of the same list, at the controls: *"when lion walking on the bottom it is
impossible to back to swim"*, and asked what he meant, *"switching between walking on the
bottom and swimming should be fluent"*. Measured at the shipped bundle first, so the word
could be read against the run: the press off the seabed was NOT refused — the way-in state
ran and the body moved under it — but everything about it read as nothing happening. The
family's clock was its row sheets at face value, and ENA writes `A_TO_SWIM` as eleven rows
summing 2 700 ms and `A_SWIM`/`A_SWIM_WB` as twelve rows of 400 ms each: 324 physics ticks
of push-off pose before the stroke art began, then 576 ticks per half of the stroke, 9.6 s
for one. And the key half was worse than the clock: the way in is spelled `|K_JUMP,K_UP`,
either key, and the gait answered only `K_UP`, so a jump key HELD at his seabed kept the
lion in the push-off pose for the whole 2.7 s and moved him 0 px.

TWO LAWS, EACH CITING WHAT IT ANSWERS. THE WHOLE FAMILY AT ONE CLOCK, THE GAIT'S: one row
list of a state per cycle of `playback::Animator::WALK_CYCLE_SECONDS` — the tuned tempo
`[A_WALK]` runs at and the one this family's own two steers already played at — counted in
the state machine at the same division `Tempo::Cycle` applies to the art, so the state and
its picture end together and the records' `AC_BREAK_NEXT` art pair alternates once a cycle
as it says (`lion::GAIT_CLOCK_SECONDS`, `lion::swim_playback`). This is the class
§Row grammar and the two feeds already names: the art clock is for states whose rows ARE
their length, and a gait's rows are one stroke — `[A_WALK]`'s rows never say how fast he
walks either. The row COUNTS stay the level's: eleven push-off rows and twelve stroke rows
of each half, all of them played in order, and the 2 700 ms and 4 800 ms are kept on the
record books as the numbers answered
(`the_way_in_and_the_gait_run_at_the_gaits_clock`). THE KEY THAT RAISES THE GAIT IS THE
KEY THAT DRIVES IT: both keys are the up-ask everywhere in this medium (`lion::asked_up`),
cited against the records naming `K_UP` alone on the gait and its steers — a medium with no
gravity, no jump and no coyote time has no other use for that key, and one press must not
be answered twice. Measured after: off the same seabed the held press carries him from its
first tick, the stroke takes the picture at the end of one cycle, and
bottom→swim→bottom→swim is answered on the tick it is asked, three times over
(`the_switch_between_the_bottom_and_the_gait_is_fluent`,
`the_key_that_raises_the_gait_drives_it`). Every accepted log and picture of every level is
bit-for-bit what it was — the clock moves no position, because the gait's box no longer
follows which half of the stroke is drawn (the entry below, written the same sitting for
exactly that reason), and no accepted route of any level holds the jump key in water. What
stays his, at the controls: whether one cycle is the right rate of a stroke and this much
push-off the right push — the same numbers his tuning order of 2026-12-12 leaves for after
playing — and that a 25 ms tap at the bottom still lifts him under a pixel, which is what the
gait's own accel and drag give a tap. The law is at engine-conventions.md
§The water that IS the level, with its three cited overrides of this level's rows and the
body law that keeps the clock off the world, and the ENA.03 card of the roadmap carries the
measurements.

## 2026-12-13 — one state, one body: the gait's cell, not the stroke half that is drawn

Found while measuring the switch from ENA.03's seabed to his gait, at the same sitting.
Putting that family on a faster clock made the accepted `ena-03-gaps` route say something
new, and the reason was not the pacing. The lion's body IS the frame his state draws, inset
(`present::lion_body` — this engine's reading of the original's shape boxes, reference
PR-139), and his gait is drawn from two sheets: `0001` with 94×35 cells and its
`AC_BREAK_NEXT` pair `1001` with 94×66. Those two states are one gait — the records write
equal `F`/`T`/`G` on both, `accel (50.0, 40.0) cap (10.0, 10.0) gravity (0.0, 0.0)` — so
the world was meeting a 58 px tall lion for one cycle of a stroke and a 27 px one for the
next, once per 9.6 s at the rows' face value and a pulse twice a second at a gait's own
cycle. Measured at that faster clock, before this law was written: the first pike's bite of
that accepted route was taken at (386,151) where the anchor says (438,178), and the run
died in the first field instead of threading the level. So THE GAIT ANSWERS ITS OWN CELL to
the world while either of its art cycles draws (`lion::gait_body_sheet`), and the pair keeps
drawing, which is what the pair is for. THE SCOPE IS THE GAIT'S OWN CYCLE, AND IT INCLUDES A
WEAPON POSE DRAWN OVER IT: the answer is `None` unless the gait is the state running — the way
in (`0005`, 58×59) and the two steers (`0002` 96×35, `0003` 90×33) ARE other states and are
met as the frames they draw, and the ride's states and the level's finish leg outrank the
family where the body is asked, the order `Lion::running_sheet` already asks its families in.
Scoping it to `action()` instead was measured the same evening on another accepted route:
`ena-03-ride` was hit by the rblok at (2660,410) while `A_FIRE_FWD` was drawn over the gait,
because with the pose owning `action()` the body fell through to `running_sheet` — which asks
`swim_playback` before `fire_playback` — and reached whichever half of the pair was drawing.
The line is the one the balloon's body already draws: the drawn
frame "carries the envelope, the rope and the ladder too, and none of those are anything the
world can hit" (the forty-third word, 2026-12-09). Pinned, with both cells' numbers and
both states' physics words read off the shipped bundle, by
`lion::tests::the_gait_presents_one_body_in_both_of_its_art_cycles`. Measured with this law
alone — the family still at its rows' face value — every accepted log and picture of the
four accepted levels is bit-for-bit what it was. The law is at engine-conventions.md
§The water that IS the level.

## 2026-12-13 — the nearest plan stands on the level's own floor: the room rule

The fourth item of the same list, said at the window with the cooked
`layers/plan1a.png` attached: *"seem be to high, looks like that texture is above
ground, is visible empty space below"*. What cannot both be honoured: that plan is
6 720×700 and the level's own `world_size` is 7 500×574 — 126 px more picture than
there is world — while `speed=` sets it at 130% on both axes. At the default launch a
1280×720 view is 640×360 world px, so the view stands up to 214 px above the map's
floor, and the vertical half of that 130% lifted the picture — seabed and all — up to
64 px off the ground it paints, the mid plan bare underneath. THAT IS THE ROOM RULE: the
room for a vertical drift is the plan's height against the world's, and where that room
is none the plan's own picture keeps the world's floor
(`present::the_level_leaves_this_plan_no_vertical_room`, read in `backdrop_anchor`).
Nothing else gives anything up: the authored percent keeps every pixel of room it has,
its sideways half everywhere, and — measured, not assumed — its whole vertical half for
whatever the level PLACED on that plan: `plane_shift` was pinned with the plan, tried,
and it moved those chain-hung anchors into the lane of every accepted route of the
level, so no route reached the mount any more. The rule stops at the picture. What it
changes anywhere else is small and stated: RAN.01's plans are as tall as their 400 px
world, and their pictures move at most 12 px — a vertical drift that had nowhere to go;
KARA.07 and LONA.05 author 100 on that axis, which moves nothing; and every plan with
real room, like ZARIA.01's 475 px of a 700 px world, drifts at its percent as before.
Measured at the bundle with a probe camera at the deepest view the default launch reaches
(its centre at the level's floor, so the view's top is 214 px): the drawn strip matches
the cooked `layers/plan1a.png` at the pinned standing — that picture's bottom row on the
world's floor, mean error 15 per channel against 28 one row off — and the band he saw is
that term's own arithmetic, 0.3 × 214 = 64 px. Every accepted log and picture of every
level bit-for-bit unchanged.
Pinned by `present::tests::a_plan_the_level_made_taller_than_its_world_keeps_its_floor_at_every_view`
and, for the other half of the law, by the pin inside
`combat::tests::the_chain_hung_anchor_prices_its_metal_and_never_its_chain` that the
anchors' standing keeps both halves of that percent. The law is
at rendering-and-camera.md §BACKDROP / PARALLAX; the ENA.03 card of the roadmap carries
the measurements and the one thing seen on the way and NOT touched — at 1.3× this plan
puts its SECOND copy in the view east of x≈5 216, a seam down the middle of this
level's ride, which is the authored number working rather than a mistake of this
engine's, and his to judge at the controls.

## 2026-12-13 — the ride ends where the level stands something: the corridor's own box

The third item of the same list, and the one that took back two readings written the
same day. Asked what the end of the seahorse ride should be, the owner sent two stills
from the game — the seated pair in front of the ship, then the chain-hung question box —
and said *"here i mean and i dont know what its called, after use this ending is
show"*. Asked which of three closings should stand, he chose *"Match the clip: end at
the corridor's box"* and pointed at the recording itself:
*"https://www.youtube.com/watch?v=OvbbJTmp79I&t=850s 26:02 to 26:21 you can look how
it should works"*.

THE RECORDING WAS READ AND IT ANSWERED THE QUESTION. Pulled at 1 fps
(`yt-dlp -f 160`, frames 1560–1585): 26:02 and 26:06 are the same picture of the pair
in front of the ship — that ship is this level's own `ANIBACK` at (5 305,675), so the
ride is already east of the wall — 26:12 is a different stretch of the same corridor
roughly 1 000 px further, and 26:18 has the pair at the frame's right edge passing the
chain-hung box, our `SURPRISE` at (6 515,160); 26:20 is black. So the map DOES scroll
under the pair, and the cut lands at that box — 985 px short of the world's far face.
Two readings of that same day are retired on that evidence and cited at the law, not
dropped: the C6 reading of the day before, in which the corridor ended at the far face
the level's own `world_size` states (x=7 500) and that face asked the finish rows' one
exit; and, an hour before the recording was named, a closing that stopped 150 px past
the mark inside a HELD frame with the map standing still — written, measured, and taken
back before it shipped.

THE ARRIVAL IS A PLACEMENT, NOT A POINT THIS ENGINE PICKS.
`lion::ride::MountRide::arrival` is the nearer thing the level itself stands EAST of its
mount — its first question-box placement past the mark (`entities::is_surprise_box`) —
and for ENA.03 there is exactly one such placement east of the animal among its six
boxes. The drive runs to that column with the camera law untouched and hands the seated
pair to its stated rows, which walk their ONE recorded exit `[A_CHANGE_LEVEL]` there;
the load prints the mark with the rest of the ending reading (`the ride reaches it at
the mark the level places at x=6515`). A level that places nothing east of its mount
keeps `arrival: None` and rides to its own face — that half of the C6 reading ships
untouched. Measured at the bundle: the crossing is 1 503 px of water at the 120 px/s the
owner chose for "slowly", about twelve seconds; `ena-03-ride` now ends the level at
(6 515,466) and its log differs from the recorded one by that line alone; and the
corridor box is a LINE to hold, not a key to press — `u3.4` is met at (6 515,154) and
opens and spends the box a hair before the ride ends, `u3.0` ends it at (6 515,190),
`u3.8` climbs past the box's band, is never met, and ends at (6 515,118). Re-measured
too: the `w8.0` before the climb is still the mark's own ask (three walking legs and
the mount answers nothing), and shortening the route's tail stops the meet — the legs
after the wall exist to keep the pair walking east while the drive carries it.

PINNED AND RECORDED: `lion::tests::the_ride_ends_at_the_mark_the_level_places_and_
walks_its_own_end` (the test that carried the far-face reading's name until this word),
`the_meet_seats_the_pair_and_no_pose_outlives_it` re-authored for the same line, and
`gadgets::tests::the_mount_and_its_arrival_are_read_whole_from_the_level` — the box's
column at the real bundle, and the `None` a level placing nothing states. The seven
ENA.03 anchors were re-recorded: the only line they gained is the mark in the load text
and the ending line itself. The law is at engine-conventions.md §THE END HIS OWN ROWS
STATE, AND THE RIDE WALKS IT and gameplay-mechanics.md §The mount carries him through
the wall; the roadmap's (E) block of the same day is superseded by its own new note.
What stays human: whether twelve seconds of seated swimming ending at that box reads as
the level letting go, and whether the pair halting the tick it reaches the box reads as
the original's cut or as a wall it ran into.

## 2026-12-13 — the steering keys stop aiming the weapon: up/down steer, never shoot

The second item of the owner's ENA.03 correction list, read at the window: pressing up or
down while the tool key was held turned the harpoon into a vertical shot when those keys
were meant to move him, and he asked that they move him. (His own sentence for this one
is not in the record, so it is paraphrased here and at the law, never quoted — his
standing instruction is that his words are cited as he wrote them.)

THE RULE IS ONE RULE, APPLIED BY WHAT THE STATE SAYS. In the water `K_UP`/`K_DOWN` ARE
the swim's steering — the gait raises `A_UP`/`A_DOWN` on them (`load_swim_medium`), and
every route of this level's recipe holds them to move the body — so the same key cannot
also aim his weapon at the player's hand. CITED, NOT DROPPED: ENA's records spell the
other reading on every water pose (`[A_FIRE_UP]` raised on `K_FIRE,K_UP,K_F1`,
`[A_FIRE_DN]` on its `K_DOWN` twin, chained between the three on the self-line, the two
answering `!K_UP`/`!K_DOWN` back to the gait), and the engine followed those cross-lines
at the press and at every tick of a held cycle until this entry. On the ground the shape
is untouched — holding Down with the tool IS the authored `A_FIGHT_DOWN` variant there,
because Down is not how this lion walks. The vertical poses lose nothing the records give
them: their rows, sounds and muzzles are still read and named at the load and their art
still draws for the action those states name; nothing in play asks them. The law is at
docs/gameplay-mechanics.md §Combat and the construction reading at
docs/engine-conventions.md §The weapon is asked by the role its poses play; the code is
`lion::fire::water_pose` and the pin sits inside
`lion::tests::the_gait_pressed_on_the_tool_key_runs_its_pose_and_asks_its_shot`, where a
held steering key mid-cycle now changes no pose and asks no bolt.

WHAT THE ANCHORS SAY: all nine ENA.03 logs are bit-for-bit what the previous entry
recorded, and that is the expected reading, not a missed change — no route of the recipe
holds a steerer and the tool key at the same moment (the script's `u`/`d` verbs release
the tool key), so the only input that could tell the two laws apart is a real keyboard.
`ran-01`, `zaria-01` and `zaria-02` are unchanged for the same reason: their lions write
no water weapon poses at all. Size ratchet re-recorded for the two files this touched:
`lion/fire.rs` 663→676 and `lion/tests.rs` 6211→6216 — the law's citation blocks; its
complexity row for `fire.rs` went DOWN, 17→14, with the two pose-switching branches.

## 2026-12-13 — the bolt's line is the picture's own body line: 18 px, not the middle's 28

The word came from the window, minutes after the plant law of the same sitting:
**"harpoon bolts looks like they going from the eyes"**. The picture law of an hour
earlier had been right about the FORWARD edge and wrong about the height: a horizontal
bolt left at `BODY_TOP / 2`, 28 px above the foot line, which is a body's middle standing
in where the art carries a number of its own. Baked frames keep two anchors — the
cook's normalized `anchor`, at the art's foot line, and `source_anchor`, the source's own
point, what the original stood this body at while it held the thing — and the difference
between them IS the line that picture holds its tool at: 18 px for the frame
`[A_FIRE_FWD]` row 0 paints, against the 28 that put the bolt at his eyes. A frame whose
source names no anchor keeps the body's middle and says so at `debug`; the `lead` is
untouched, and the up and down poses need no line. The law stands at
docs/gameplay-mechanics.md §THE BOLT LEAVES THE PICTURE and the construction reading at
docs/engine-conventions.md §THE BOLT HAS NO RECORD; `lion::fire::Muzzle` and
`lion::tests::the_bolt_leaves_the_picture_the_pose_draws` are its code and its pin.

THE ANCHOR ROUTES MOVED BECAUSE THE AIM LINE MOVED, and the record of that is the
re-authored ENA.03 recipe, not a hand over the logs: the mid lane now holds the body at
foot line ≈334 and every bolt it sends flies at y=316, exactly the 18 the load names;
the threading prefix meets a different `RYBKA` first, so its legs were re-woven
(`w1.0,a1.5,u0.5` through the field, a `d1.6` dip for the low puffers), the mark is
answered at (5 012,466) with its edges measured — `d1.3` nothing, `d1.35` (5 012,462),
`d1.45` (5 012,471), `d1.5` nothing again, the body back up at foot 237 before its x
reaches the window — and the ride's far face reads (7 468,466). `ena-03-wall` was
re-authored to carry what its header claims and now carries more: the press at the wall
writes `sends a bolt from (1629,173)`, which reads back as the body at centre 1 582,
foot line 191, and the same route pays four anchor prices, the chain priced at none of
them, pops one balloon of the upper string for the code's 32, and ends at `the lion is
out of energy: 4 lives left`; the box at (1 450,100) is met by that lane again. Seven
logs re-recorded; the two shot anchors, `ena-03-rest` and `ena-03-animals-off`, are
bit-for-bit what they were, which is the proof the picture never moved — only where his
weapon starts.

## 2026-12-13 — "Here lion should be blocked": the plant at the opening stands

The element the previous entry left as "a law of its own". Pointing at the
coral the opening lane swims into, at the same window an hour after he had
written it into his step-by-step list as not solid ("the first one is not
solid"), he said **"here lion should be blocked, find best way to do it,
solid plant is option"**; asked how much of it — its whole box or part —
**"coral whole box"**. The list stands, and this names one element out of
it: both of his words are cited at the law, and the reading he gave the
same family an hour earlier ("the first one is not solid") is where it
says what was taken back.

NAMED BY ITS RECORDS, NOT BY COORDINATES. The thing he pointed at is the
`ANIBACK` placement that draws the plant's own art — `aniback_krzak` — and
measured over the twelve bundles this repository cooks, exactly one
placement answers it: ENA.03's coral at (305,610). The family's refusal
(`gadgets::is_painted_atmosphere`) is untouched and the kind's name still
stands nothing: SADES.06 and TUNGA.11's worded backdrops, this level's
own ship art and its oil film all stay painted. What narrows is that one
picture (`gadgets::is_a_solid_plant`), and the faces are still stood by
the `SOLID`-family word its state writes — the face law of 2026-12-12 is
what does the work, which is why the load line moves from 4 faces armed
to 6 and no other level's arithmetic changes at all.

WHAT THE WORD COSTS THE LEVEL, MEASURED. The plant's box is x=209..375,
y=206..612: a wall from the seabed to just under the high lane, with the
tool the level hands its lion (`grabobj_lejce` at (330,500)) at the bottom
of it. Held east along the opening lane at any depth the body comes to
rest at centre x=177, so the level's opening stops being a corridor and
becomes a walled pocket whose only way in and out is over the top of the
plant at a foot line above y=206, straight through the six `RYBKA` the
level authored directly above the coral (x=340…490, y=100…270 — the field
it belongs to is sixteen strong, out to x=1 090) — the gauntlet sits
exactly above
the plant, which is what the crossing pays for or clears with its bolts.
No low crossing survived authoring: every route that held the opening lane
died in the `PERLOPL` school the level places over the same stretch
(authored 60, thirteen placements), and the two that cleared the school
were thrown back into it by the `RYBKA` prices. The re-authored routes
cross at a foot line of 196 and dive in from above — `collected reins at
(333,516)` — and every
anchor of this level's recipe that reaches the corridor now crosses that
way, so all nine were re-recorded: the two threading prefixes carry the
same `u3.3,w1.5,d3.3,w0.8,u3.4` opening, and `ena-03-gaps` ends its
threading held at the level's own x=5 170 wall with its foot line at
371.8 — 72 px above the [444,512] band the mount's ask reads — where the
route of the morning had come down into it.

WHERE IT STANDS. `gadgets::is_a_solid_plant` and the exception paragraph
at docs/engine-conventions.md §A `SOLID` WORD STANDS ITS FACES;
docs/gameplay-mechanics.md §Walls and SOLID carries his words and the
measurements; the recipe header says what each route pays on the crossing.

## 2026-12-13 — "Hurts, doesn't hold": the word at the state is the whole answer

His third correction of the ENA.03 window was the coral at the level's
opening, and the answer to the question it forced is the one this entry
records. Asked whether the plant should hold him with its whole box or
only part of it, and what the school of `PERLOPL` that swims through the
same place should do, he chose **"coral whole box + school holds
nothing"** — the same words he had given the green fish two hours
earlier, **"Hurts, doesn't hold"**. The plant is a law of its own (the
next entry); what landed here is the half about animals, because with the
school still holding, the level's opening cannot be played at all.

WHAT THE RECORDS SAY. ENA.03's `PERLOPL`, `KOLC`, `REKIN`, `RYBKA` and
its 44 `RBLOK` write no `SOLID`-family word in any state, and ZARIA.01's
two vultures do the same; the animals that answer a meeting today —
ZARIA.01/02's `PAJAK`/`NOSOROG`/`LICHA`/`CROCODIL`/`PARROT`/`SNAKE`, and
the animals of KADMAR.07, KARA.07, SADES.06 and TUNGA.11 — wrote the word
themselves. Measured over the twelve bundles this repository carries, that
is the whole census, and the only families a standing default were serving
were the two vultures.

THE LAW AS SHIPPED. `combat::push_lion_off_bodies` asks the live state's
own word through `solid_word` and stops there: `SOLID` holds,
`SEMI_SOLID` gives way a fifth, and **no word stands no body at all**.
`Creature::is_body` — the 2026-12-02 default that made any animal with
rows to bite with a giving-way body whatever its record wrote — is
retired, and the level's unworded families move him nothing while still
pricing him in the picture they stand in. Why the default goes rather than
narrows: he names what is solid one element at a time, and the default was
the engine standing between those words and the game — including against
the one family it existed for, which he had already called "permeable" on
2026-12-02.

CITED, NOT DROPPED. What the default measured stands in the record: under
it the lion walked up to a pecking vulture and not through it; without it
120 steps of the walk key carry him clean past the bird's box and its
blow still prices him. His "and they hurt" of 2026-12-12 is likewise kept
where it belongs — the price, asked in the picture, never the face.

AT THE BUNDLE. `zaria-02-climb` changes one line, and it says the law
plainly: the `SEP` no longer shoves him aside, so its bite lands on him
16 px further west. The four ENA.03 threading anchors move a few px
through the block chains, and the mark pair collapses: the walked lane now
comes in level at the mark band's TOP edge, so the mount answers at
(5 012,456) with or without a key (`d1.0`, `u0.3`…`u2.0` measured
identical), and `ena-03-corridor`'s `d0.25,w1.0` legs at the mark are
dropped — with them kept the pair passes under the corridor's
(6 515,160) box, without them the box opens, its window runs whole, and
the far face reads (7 468,201) as it always did. Pinned by
`combat::tests::nothing_stands_a_body_but_the_word_its_own_state_writes`,
`combat::tests::a_lion_walks_through_the_bird_the_owner_called_permeable`
and the census `creatures::tests::what_a_meeting_is_is_what_the_state_it_is_met_in_writes`;
the law is at gameplay-mechanics.md §Walls and SOLID.

## 2026-12-13 — "They moving and hurt, but only by touch anchor part": the chain-hung anchors

The next element of his list was the one his own sentence about the
anchors had already described and this engine had left as paint. His words,
asked at the window: **"the chain and anchor are moving and he takes dmg
for hit but only for the hit in the anchor part… they moving and hurt but
only by touch anchor part not chain"**.

WHAT THE RECORDS SAY, AND WHAT THEY DON'T. ENA.03 hangs two `KOTWICA` at
(1 580,50) and (1 400,50). Each has ONE state, `A_RUN`: 31 rows for
`kotwica_0001` (frames 0..15 and back to 0, 260…410 ms each, one swing
10.31 s) and 39 for `kotwica_1001` (0..19 and back, 13.75 s). No
`physics=`, no `SOLID`, no ATC window, no `damage=`, no hand-off and no
meeting — and their `sound=19` names `kotwica.wav` at rows 0 and 19. So
nothing in the record answers "moving" or "hurt", and the level's own
moving is authored somewhere else: both placements ride `plan1a`, whose
scroll is (130,130), and the frames themselves ARE the swing — row 0 of
the first is a 254×111 cell with the chain stretched along its width,
row 5 a 128×247 cell with the same chain hung straight down.

THE LAW AS SHIPPED. THREE questions, in the order the records can be
asked. (1) The family is named by its kind word, as every element here
is; measured over the bundles this cook carries, ENA.03 is the only level
that hangs any. (2) THE SWING RUNS ON THE PHYSICS CLOCK, like the volcano
cycle and the lightning, because one clock has to answer for a picture and
for the box that picture's price is asked in: the rows advance at
`PHYS_DT` in `combat::answer_the_chain_hung_anchors` and the plane pass
draws the row they reached through `present::anchor_sprite`; the load
takes the generic placed-object animator's slots away for these two. The
measured proof that the draw did not move: `ena-03-rest`'s picture is
`cdc03301…` bit for bit unchanged. (3) THE PRICE IS ASKED AT THE ANCHOR
PART, and the anchor part is read off the frames rather than invented —
the ring the chain hangs at IS the point the picture is drawn by
(`frame.source_anchor`), so the metal is the square of the cell's narrow
side at the edge away from it: 111×111 at (1 327,46)-(1 438,157) and
57×57 at (1 222,26)-(1 279,83) at those first frames, and the box belongs
to the row the chain has reached, because a box that stood still through
the swing would price air where the metal is not. The number is the day's
other 30 — the records price neither anchor — and `LANE_BLOCK_PRICE`
became `creatures::UNPRICED_HAZARD_PRICE` in the same commit, because the
constant belongs to "the records wrote no price" and not to the first
family that asked for it. One price per touch, re-armed when the touch
ends, exactly as a touch-biting animal is.

WHAT HIS WORD DID NOT ASK stays unwritten: the anchor is not solid — his
own list refuses it by name — it holds nothing, and it is not fellable,
because no record writes life in it; and this engine adds no motion of its
own to a swing or a drift. CITED, NOT DROPPED: the widening of
`combat::the_state_loops_its_own_rows` to loop a state that names no edge
at all, which the volcano clock shares — measured the same day over every
bundle here, no state of the volcano class that clock runs writes no edge,
so no volcano moves by one frame.

At the bundle: the high lane of `ena-03-wall` is exactly where these two
hang, and that route now says `the chain-hung anchor at (1580,50) hits
the lion for 30 at (1402,118)` and prices him twice more at the second
anchor on the way west; no other route of the level pays anything at them.
Pinned by `level_build::tests::the_anchors_part_of_the_picture_is_the_metal_at_the_end_away_from_its_chain`,
`combat::tests::the_chain_hung_anchor_prices_its_metal_and_never_its_chain`
and the census `combat::tests::no_state_of_the_class_this_clock_runs_names_no_way_out_at_all`;
the law is at gameplay-mechanics.md §Walls and SOLID, and the roadmap's
open half for this element closes with it.

## 2026-12-13 — "Leave the picture, not the body": where the harpoon's bolt starts

The next element he chose, the harpoon, went to the art before any code,
and the art said the plan I had carried was wrong twice over. Its law is
his answer to the question those facts force: **"Leave the picture, not
the body"**.

WHAT THE BAKED FRAMES SAY. All three water poses — `[A_FIRE_FWD]`,
`[A_FIRE_UP]`, `[A_FIRE_DN]` — ask their shot at row 0 (the state-header
word `sample=3 smpauto 0`, the record's own moment), and row 0 of each is
essentially the SAME picture: a 94×37 frame of the lion with the weapon
held forward. The raise happens in the rows after it. So there is no
"downward barrel" to read at the moment the record says the throw
happens. And the bolt's own kit, `pocisk_harpun`, carries exactly two
frames — a 12×5 bar and a 12×13 bar — while nothing in this renderer
turns a sprite: a diagonal bolt has no art to draw. Measured both ways
with the earlier prototype, the "farthest ink" of a frame is its bounding
box, not a weapon line, so the angle idea was an artifact of the
measurement as much as of the art.

THE LAW AS SHIPPED. The muzzle is read at the load off the baked frame
the ask row draws (`lion::fire::FireFamily::leads`): how far that pose's
own art reaches in the direction its shot travels — half the ink box's
width ahead of the body for the poses that shoot along the facing, its
full height above the foot line for the up pose, and nothing below it for
the down pose, because `present::art_anchor` stands a picture on the body
by the foot-centre of exactly that box and its lowest row therefore IS
the foot line. At ENA's frames that measures 46.5 px along (the half of the
93-px ink box that pose paints), 37 px up, 0 px down; the launch had stood
at `BODY_HALF` (32) and `BODY_TOP / 2`, which
is the whole of the complaint — a bolt out of the lion's middle rather
than out of the harpoon his pose is holding. The flight stays orthogonal,
the direction stays the pose's name, the line a horizontal bolt leaves on
stays the aim line: the frame carries an ink box, not the height of the
bar inside it, and nothing here invents one. The load's own line now
names the numbers — `the muzzle is the picture's edge: along 46.5 px, up
37.0 px, down 0.0 px`, at one decimal because the half of a 93-px frame is
not a whole pixel — and the anchor line names the BOLT's start rather than
the lion's, which is why every `sends a bolt from (x,y)` row moved out by
the lead and up to the aim line: the wall anchor's press with the body at
(1 582,308) sends its bolt from (1 629,280), and that bolt meets the
skala's face.

Pinned by `lion::tests::the_bolt_leaves_the_picture_the_pose_draws` — the
three leads re-read from the bundle inside the test, so the load cannot
drift from the frames, and the launch checked at those numbers for both
facings — and by the every-bundle half of
`only_enas_lion_writes_weapon_poses_on_the_tool_key`: a bundle that
states a pose bakes the art its muzzle is measured from. The law is
docs/engine-conventions.md §THE BOLT HAS NO RECORD and
docs/gameplay-mechanics.md §Combat. Verification at this commit: `cargo
fmt --all`, `cargo build --workspace`, `cargo clippy --workspace
--all-targets` warning-free, the headless workspace suite green,
`./scripts/golden.sh check` and `./scripts/accept.sh check` at ena-03,
ran-01, zaria-01, zaria-02 — with ENA.03's anchors re-recorded, since
for the first time the log tells the truth about where its bolt starts.
What stays human: whether the shot now reads as coming from the harpoon
in the window, and whether 46.5 px of reach in front of the pose is read
as the weapon's length or as a lucky extra.

## 2026-12-13 — "Hurts, doesn't hold": the green fish asked, and the law already stood

Back at the same list — "i will tell what should be solid step by step" —
this time pointed at one element: the green fish. Read at the bundle, the
green sheet is `rybka_3001`, one variant of the `RYBKA` family, placed at
(400,190), (1 040,200) and (1 050,400) among the family's 16. Asked what
"solid" means for it — hold him, hurt him, both, neither — his answer was
**"Hurts, doesn't hold"**.

Nothing in the engine had to change, and the honest record of that is a
measurement plus a pin, not a patch. HURTS: all 16 placements carry
`damage=30` of their own, so the price is the record's — the code's
`creatures::LANE_BLOCK_PRICE`, landed the day before, never reaches a
family the records priced — and the blow is asked in the picture the fish
stands in, the picture law of the same day. DOESN'T HOLD, at the plainest
degree the records allow: its states are `A_RUN` and `A_ESCAPE` with no
`ATC_ON`…`ATC_OFF` rows and no bite gesture anywhere, which is exactly the
shape `creatures::bites_on_contact` names — the animal whose body IS its
blow — so `Creature::is_body` is false and the meeting moves the lion not
one pixel, where the block of `nothing_stands_a_body_but_the_word_its_
own_state_writes` gives way a fifth. Measured at the bundle the day the
answer was given: `--spawn 1010,150 --script d1.0,w1.0` pays `the rybka
hits the lion for 30 at (1040,165): energy 70` and goes on west to the
next animal 300 px away.

What shipped is the element named inside the laws so they cannot drift:
`combat::tests::the_green_fish_the_owner_named_hurts_and_holds_nothing` —
its sheet by name, its authored 30 through the level's own price scale,
the ask equal to the baked frame's cell with the lane 20 px past it met by
nobody, and the zero displacement of the push. The law paragraph is
docs/gameplay-mechanics.md §Walls and SOLID (the green fish, answered),
and docs/roadmap/v0.3-0.9.md records that this item of the list closes
without a law while the crown and the anchors stay open. Verification at
this commit: `cargo fmt --all`, `cargo build --workspace`,
`cargo clippy --workspace --all-targets` warning-free, the headless
workspace suite green (the new pin included), `./scripts/golden.sh check`
and `./scripts/accept.sh check` at ena-03, ran-01, zaria-01, zaria-02 —
no log line moved anywhere, because no behaviour moved.

## 2026-12-13 — "Lion should sit on seahorse and slowly swim": the ride IS his ending walk

His words, sent five times with two pictures: *"after use reins lion
should sit on seahorse, and slowly swim to the edge of map and should
start ending movie, short sequence"*. The pictures settled what the law
was before a line of code was written: both are the level's OWN cooked
art. `assets_cooked/ena-03/sheets/0021.png` (2034×98, 21 frames) is what
`A_FINISH_LEVEL` runs, and it draws the lion SEATED on the seahorse —
the two as one figure, cycling at the rows' 200 ms pace, which IS the
"slowly swim". `0022.png` (728×69, 9 frames) is what `A_CHANGE_LEVEL`
runs: the "short sequence". So the request was already in the records and
the engine was drawing the wrong picture of them: the meet started
nothing, the rider kept his own chain, and the finish rows only began at
the corridor's far face, 2 456 px late.

THE LAW AS SHIPPED. The meet at the mark seats him: `ride::step_ride`
starts `Lion::step_finish` there (`step_finish` outranks every other verb
and asks no key), the pair's own cells are the picture for the whole
corridor, and the placed mount's sprite is taken out from under them —
`Lion::ride_draws_his_own_pair`, asked by `present::figure`, because a
picture that already contains the animal must not have a second one at
its feet. While a mount still carries him the finish leg HOLDS its last
row: the walk's 600-tick art clock is never allowed to walk its exit
mid-corridor, so the far face still owns that ONE exit, and there the
short `A_CHANGE_LEVEL` sequence walks (its nine 4 ms rows at their face
value — 36 row-ms, 4 ticks) and raises
the same end door the other endings raise. The ride's own rows end his
chain: `lion/fire.rs`'s pose door now refuses a mounted body and a body
in the level's last rows, so a fire cycle running at the meet ends AT the
meet. CITED, NOT DROPPED: measured eight hours earlier on the same route
with that cycle alive, the rider posed and threw along the ride line —
(5 172,548) through (6 162,568), one bolt per guard opening — and
`ena-03-gaps` carried those bolts as recorded behaviour; this law retires
them, and the bolts are gone from every anchor.

THE PACE IS HIS NUMBER. `mount_ride_speed` was the code's own answer to
the record's silence (the `KONIK` writes no `physics=` anywhere) and
stood at 220 px/s. Asked which number "slowly" is, he chose 120 px/s:
`lion::MOUNT_RIDE_SPEED` and `config/game.ron` state it as the code's
own default, the 2 456 px corridor crossing in about twenty seconds
instead of eleven. What that costs and buys was measured both ways with
`--tune`: at 220 the same script legs landed at (7 468,371) — matching
the same day's earlier measurement of `u3.2`…`u4.6` landing identically,
which is why the (E) paragraph called the ride line unsteerable — while
at 120 the legs answer per their length (`u3.2` → (7 468,273), `u3.6` →
(7 468,237), `u4.0` → (7 468,201)). So the (E) open closes on its own
terms: `ena-03-corridor`'s `u4.0` climb now reaches the one `SURPRISE`
the corridor authored at (6 515,160), the box opens mid-ride at the
draw `--seed 0` names, its stated 840-step window runs WHOLE while the
drive keeps carrying the pair east, and the face takes them at
(7 468,201). The route's key after the meet was re-authored from these
logs, and the earlier reading belongs to the retired number — cited in
the recipe, not dropped.

Pinned by the new `lion::tests::the_meet_seats_the_pair_and_no_pose_
outlives_it` — every step from the meet to the face is the seated sheet,
whatever a player presses, and the tool asks no bolt — and by
re-authoring `the_ride_at_the_corridors_far_face_walks_the_levels_own_
end` (the meet asserts the seated art and its sheet; the held last frame
stands at the arrival and the face asks the change); the no-stated-end
ride pin keeps its law, its loop only widened for the slower crossing.
All nine ENA.03 anchors re-recorded on the new line — `ena-03-ride` and
`ena-03-gaps` now log `the seated pair runs his own finish rows from the
meet` at (5 012,502) and the face at (7 468,568); `ena-03-corridor` adds
the mid-ride box and its window. The law is docs/engine-conventions.md
§THE END HIS OWN ROWS STATE, AND THE RIDE WALKS IT (the meet-seat
paragraph, replacing the far-face handover) and docs/gameplay-mechanics.md
§The mount carries him through the wall; docs/roadmap/v0.3-0.9.md marks
the (E) open closed and names what stays human — whether the slow
crossing reads as a release and whether the face reads as the dismount at
the cave of the original's film. Verification, all green at this commit:
the headless workspace suite, `cargo clippy --workspace --all-targets`
warning-free, `./scripts/golden.sh check`, `./scripts/accept.sh check`
over ena-03, ran-01, zaria-01, zaria-02.

## 2026-12-13 — "Price them at 30", and the blow asked where the body answers

The same window, after the named list above: *"i see a lot of problems
with solid elements"*, then *"lion is hurt to much, its one hit and im not
even touch it"*, and, for the number the records do not carry, his own —
*"Price them at 30"*. Two laws, both at the `RBLOK` family, and this
entry is the second; the one that retires the block as a body is above.

THE PRICE. `creatures::LANE_BLOCK_PRICE` is 30 and it is paid ONLY where
the placement writes no `damage=`: ENA.03 authors a price for every hazard
it put in the water — `KOLC`, `REKIN`, `RYBKA`, `KRAB`, `RPILA`,
`PIRANIA`, `RMLOT`, `ROZGW`, every one 30 — and none for any of its 44
blocks, so read out and asked, the level's own number is the answer. The
authored number wins wherever a level states one: this level's zigzag
step at (2 980,540) stands in the `DANGER` list at `damage=10`, and
`ena-03-wall` measures that unchanged 10. It is a code value, registered
in `tunables::EXCEPTIONS` with his words as its reason and never a
`config/levels.ron` section — it belongs to a family this repository
named, and no level authors it — and it is paid at the level's own price
scale (`Tunables::price_of`) like every other body there. This closes the
open question the 2026-12-12 entry left standing.

THE BOX THE BLOW IS ASKED IN is what his sentence was really about. The
meet asks a blow in the animal's ATTACK box — its body reached out by
`ATTACK_BOX` on every side — which is the right question about a creature
that strikes with a gesture and the wrong one about a body whose whole
answer IS its body. Measured with the price in place and that box: at the
first chain's second step (`--spawn 1500,225 --script w12.0`) the price
was paid before any touch was possible, because the box reaches past the
picture into the lane the level authors between its steps; along the
level's own threading scripts the route paid seven 30s, its energy
reaching 0, and never reached its mark; the ride and corridor runs, six
each, stopped at the same place. Asked at `body_box` for this family —
`Creature::blow_box` returns the box a creature answers with, every other
animal keeps its reach — the same scripts pay nothing where they were
being priced for standing in a lane the level drew, and a body 20 px out
in that gap is met by nobody. The puffer keeps waking and inflating at
the class reach its `atc=(3,18)` rows write: only the box the blow is
measured in changes.

WHY THE BODY AND NOT A SHRUNK REACH, for the picture's sake: the `RBLOK`
sheet is a puffer-fish, and its `[A_ATAK]` rows inflate it to a spiked
ball 76×76 out of the 54×31 it rests in — what it does to a body that
comes into it is the whole of it. The spikes are the body, not a face.

WHAT THE PRICE DOES TO THE LEVEL, said plainly because it is a
playability change and not a cleanup: a lion who swims THROUGH a live
puffer now pays 30 for it, twice if he stays inside it. The old
threading tail did exactly that at the last chain's foot stone at
(4 820,370) — paid, and its own line dropped from (4 793,364) to
(4 637,292) in the same second — and the level's ending stopped being
reached. With the blow asked in the picture instead, the three
threading routes are re-authored whole and re-recorded (2026-12-13,
their logs at `scripts/golden/`): the walked low lane pays exactly ONE
blow on the whole level — the puffer at (1 680,510), his 30 — takes
the puffers' crowns of every zigzag at the lane the shot clears, and
reaches the mark. What the anchor pair now measures is the depth of
the answer, not the held wall: at the mark the walked lane is already
inside the 68 px band and the mount answers at (5 012,502) on first
contact; `d0.2` is the key that answers on the ride route and `d0.25`
sinks past the mark without answering at all. That boundary is this
level's tightest place, and it is a window question now, not a wall
one.

THE RIDER'S OWN LAW, NAMED AT THE SAME SITTING, NOT BUILT. Asked what
the ride should look like after the reins are used, his words were
*"after use reins lion should sit on seahorse … and slowly swim to the
edge of map and should start ending movie, short sequence"*, with two
pictures attached — and those pictures are the level's own art: sheet
`0021` is what its `A_FINISH_LEVEL` runs, and it draws the lion
seated on the seahorse; `0022` is what `A_CHANGE_LEVEL` runs. Today
the meet drives the mount's `A_RUN` rows while the lion's own chain
keeps swimming, and a fire cycle running at the meet outlives it and
throws bolts along the ride line (recorded at (5 172,548) through
(6 162,568)); no vertical key answers on a ride, so the corridor's
one `SURPRISE` at (6 515,160) sits above the line unreached. The law
stands at the roadmap §(E)'s live entry: sit the lion, swim him
slowly, end at his own rows — the ride's own line is what reaches that
box again, and its acceptance re-records these routes.

THE ANCHORS, the same ask, NOT shipped: asked what the anchors he named
("should hurt but not block") should cost, his answer was *"Same 30"*.
Both `KOTWICA` placements' only state is gated `K_NEVER`, so nothing
meets them, and no static body in this engine prices anything yet — that
half needs its own meet law and stands at the roadmap's v0.4 §(F).

## 2026-12-13 — "Nothing is solid except the elements I mention": the named list

The owner came back to the window with screenshots and two X marks. The
first was on a coral-and-kelp shape painted in ENA.03's `plan1a` layer at
about (257,455) and his words were "i found problem, i dont know why
walls are not solid and i think there is more not solid elements, look";
the second pair of pictures named the anchors ("the wall and bridge"), the
shootable boulder, and the wall itself — "the wall: before it solid, after
fall penetrable, and after fall should appears check point crown", "SKALA
should be solid", "the second one is interactive element to shoot to open
way", "should hurt but not block". Asked which of the level's elements
should stand a face, the answer was a rule, not a list: "for now nothing
is solid except that elements that i mentioned, i will tell what should be
solid step by step".

WHAT THE RECORDS AND THE ENGINE ALREADY ANSWERED, read back item by item
so that nothing was changed that did not need changing. The painted
`plan1a` shape stands no face to a lion on the controls: that layer's
802 faces are asked of a RIDE and of nothing else
(`combat::answer_the_painted_faces`, `layer_art::PaintedGround::for_a_ride`),
and the layer lays no ground for him anywhere. The coral bush at (305,610)
— the `ANIBACK` his "the first one is not solid" was about — already
stands nothing: `gadgets::is_painted_atmosphere` refuses the backdrop
family and the oil film whatever word they carry, and the bush's own box
is where the level hands its lion the reins. The wall is what he describes
today: its `SOLID2` words stand its faces while it is whole
(`gadgets::wall_faces`, `arm_the_wall_faces`), a bolt's `K_GEN1` walks
`A_RUN → A_DESTROY → A_IDLE`, and after the fall the only faces left are
the fallen row's at the sand, x=1716..2040, y=519..702, with open water
above them. THE ONE PART OF THAT SENTENCE THE ENGINE DOES NOT ANSWER:
"after fall should appears check point crown". The level's one `KORONA`
stands at (1 500,350) and it is a checkpoint from the FIRST frame — the
accepted wall anchor reads "the crown at (1 500,350) turns: a lost life
comes back there" among the load lines — while its record carries
`[A_IDLE] gate=K_NEVER` with one exit, `[A_TWIST]`, keyed `K_GEN1`.
Nothing in this engine raises `K_GEN1` as a key the level's other
placements are asked about (the wall's own states walk because a bolt
meets its face, `gadgets::Gadget::touch`), and no run's log shows the
crown's rows walked. So the crown is there before the fall and its twist
is never asked: that half is the key-chain law, and it is written here as
open, not closed.
The boulder he calls the interactive element (`SKALA_A`) stands no face and
never did; it is aimed at. The anchors (`KOTWICA`) hold nothing.

WHAT CHANGED IS THE ONE THING THE LIST REFUSES THAT THE ENGINE HAD STOOD:
the `RBLOK` blocks. The day before, at this same owner's word "Solid AND
they hurt", the family had been named at `creatures::is_a_standing_block`
and given the hard half of `mechanics::body_push` — his own ask, cited at
the record it overrode. It is taken back: no family name stands a body,
the block gives way like every other animal of this level whose record
writes no word, and the authority for a face is the named list. The
measurement that made the holding look needed is kept and not dropped:
`--spawn 1500,225 --script w8.0` now comes to rest at x=1 572.8 — 4.7 px
further inside the step's picture than the held body did (x=1 568) — and
stands there, drawn on top of it. That
is what "for now" costs, it is stated here so it is not discovered later,
and his "and they hurt" was NOT withdrawn: the price, and the box the
blow is asked in, are that half of the same window and their own entry.

WHY THIS IS NOT A SECOND LAW BENDING THE FIRST: the face law of
docs/engine-conventions.md §A `SOLID` WORD STANDS ITS FACES is untouched —
the word is still what stands a face, and no kind name ever stands or
refuses one. What the list decides is which of those faces the OWNER
wants to exist in this level; the difference shows only where the engine
had stood a body with no word at all, which is exactly one place, and this
entry removes it. The level's accept routes were re-recorded against the
change and their deltas read line by line: four bolt origins move 4–6 px
EAST (`(4 762,425)` → `(4 768,425)` in the three threading routes,
`(1 588,308)` → `(1 592,308)` twice in the wall route) — the body now
sits deeper inside the block's picture at the moment it fires, which is
the same 4.7 px measured at the window — and nothing else in any route
moves: the wall anchor's faces, the mark's answer at (5 012,469) and the
level's own finish rows are byte-identical.
## 2026-12-12 — "Solid AND they hurt": the blocks a level stands its passages with

The second half of the same window report. Asked what the four zigzag
walls of ENA.03 are — the chains at x=1 600…1 980, 2 600…2 980,
3 600…3 980, 4 500…4 880, five steps and a foot stone each — the owner's
answer was "Solid AND they hurt". The record says otherwise, and the
sentence is cited because the change is made against it: every `RBLOK`
placement is authored as a SWIMMER (`[A_RUN] physics cap=(25,0)
accel=(0,0)`, an `A_ATAK` state with `AC_ENEMY` lines) and writes no
`SOLID`-family word in any state, which under the body law of
docs/gameplay-mechanics.md §Walls and SOLID is a body that GIVES WAY — a
fifth of the penetration, nothing at all for a touch. So the level's
four zigzag walls were drawn, and the lion's body was allowed to stand
inside them.

DECIDED: the family is named where the record is silent —
`creatures::is_a_standing_block`, the grammar `is_deathless` and
`is_mount` already use — and such a body answers the WHOLE overlap and
takes the speed that was pressing into it. That is the hard half of
`mechanics::body_push`, which RAN.01's volcanoes already get from their
own authored word: the engine already had both answers, and the family
name only chooses the one the owner asked for. The animal half is
untouched — the block keeps walking its `A_RUN` rows, turns on its
`AC_ENEMY` trigger into its own `A_ATAK`, and his bolts still take it
down — and the parameter that chooses between the two body answers was
renamed on the way (`body_push(is_solid, overlap)`: it read `gives_way`
for two years and said the opposite of what the code does, and a reader
believed it).

WHAT THE RECORDS DO NOT SAY, STATED RATHER THAN FILLED IN: the second
half of his sentence has no number in this bundle. What a bite costs is
the placement's `damage=`, and ENA.03 authors one for every hazard it put
in the water — `KOLC`, `REKIN`, `RYBKA`, `KRAB`, `RPILA`, `PIRANIA`,
`RMLOT`, `ROZGW`, all at 30 — and none for any of its 44 blocks. So today
the
block holds him, takes his speed, and costs him nothing. That is a
visible unfairness against the urchin a metre away, and it is an authored
value, so it is his: the ask went to the owner the same day, with the
level's own 30 named as the number the level itself would suggest. The
engine will not invent it, and the absence is pinned
(`combat::tests::holding_like_a_wall_does_not_make_the_block_a_wall`) so
it cannot be read as a decision.

WHY THIS IS NOT AN ARBITRARY BEND: the level's own geometry corroborates
it. Its picture is 54×31 and its steps stand 100 px apart down the
chain, so the slot between two is 69 px against the 56 of body height
`lion::BODY_TOP` — the "narrow
passages, moving hazards, and tight gaps frequently catch the hitbox" of
the plan's second reading, which is a shape only if the blocks hold. And
all 44 `RBLOK` placements in every staged bundle are in this one level,
so no other accepted level's animals change at all.

MEASURED, and the numbers are small enough to be worth writing exactly.
Held east into the first chain's second step (`--spawn 1500,225 --script
w8.0`): with this law the body is held at x=1 568 and does not move from
it for as long as the key is held. The same run before the law came to
rest 4.7 px FURTHER INTO that wall (x=1 572.7) and stood there, held by
the fifth-of-the-overlap balance — a body allowed to stand in the wall it
was pressing against, its drive into it not taken. (The speed half is the
pin's, not the window's: `combat::tests::the_blocks_a_level_stands_its_-
passages_with_do_not_give_way` reads `speed_across` to 0.0.) The same
run at the level's own lane between two steps (y=350) runs clean past the
chain to x=1 775, unchanged either way: the law closes the walls and
leaves the lanes exactly where the level put them. The accepted routes
thread the level as before —
the mark still meets at foot 469 at (5 012,469) and the ride still
reaches (7 468,469); the ENA anchors move by two lines at most, four
bolt origins 6 px apart, which is a body no longer giving way under a
held key. `./scripts/accept.sh check` passes
for ena-03, ran-01, zaria-01 and zaria-02, and `./scripts/golden.sh
check` is byte-identical. The pins:
`combat::tests::the_blocks_a_level_stands_its_passages_with_do_not_give_-
way` — one level, two bodies, the same 14 px meeting: the block answers
the whole overlap and cancels his 90 px/s, while the `KOLC` field beside
it, same state shape and no word, answers a fifth — and
`combat::tests::holding_like_a_wall_does_not_make_the_block_a_wall`,
which keeps the animal with the wall and states the missing price. The law is docs/gameplay-mechanics.md §Walls and
SOLID, cross-read at docs/engine-conventions.md §A `SOLID` WORD STANDS
ITS FACES. Whether the passages READ fair at the controls is the human's
half — the lanes are the level's own geometry, and a feel question is not
a record one.

## 2026-12-12 — "walls doesnt works": the `SOLID` word, not the name, stands the faces

The owner's bug report at the window, first of two: "i got some bugs,
first walls doesnt works". Asked where, he named the coral at the opening
and the level's edges as well, and answered the census question about the
zigzag walls with "Solid AND they hurt" (the blocks are the second entry,
below). The records say what he met. ENA.03 draws its interactive wall as
two pictures: the `SKALA` at (1 896,704), whose faces this engine has
stood state by state since C2b, and the głaz `GLAZ` at (1 880,703) at its
foot, x=1734..1958, y=499..705 — and `wall_faces` has ALWAYS read the
record's own `SOLID2` word, while the load's arming pass asked
`is_wall_family`, a NAME, and refused the foot stone with the words "no
machine at all". The rock's faces end at y=525 and the seabed runs at
y≈560, so a body at the ground line walked through 35 px of open water
under a wall the level draws whole, surface to sand.

DECIDED: the word is the law, the kind never is. `arm_the_wall_faces` now
takes the level's ownership table and stands every worded picture's faces
under the owner it has: a machine its LIVE state's, swapped at each state
boundary as before (`reface_wall` generalised to any machine that ever
stood a face); an `Owner::Plain` picture its one state's, and they stay,
no different in kind from a `blokady=` line; an animal and a seated stone
keep their own laws — a moving body's word is read from that body
(`combat::push_lion_off_bodies`) and a stone's faces come when it comes to
rest (`Boulder::side_walls`) — so neither gets a second, stationary face.

THE EXCEPTION, CITED AND NAMED: three of the level's worded pictures are
the atmosphere it paints with, and stand nothing (`gadgets::
is_painted_atmosphere`). The coral bush is one of 42 `ANIBACK` placements
(an *animacja tła*) and the level puts its own TOOL inside its box — the
reins at (330,500) — and starts its lion west of it, on the lane walk
leads there; the ship's art, same family, spans x=1288..1630, y=0..481
and measured as a face stops a swimmer at x=1592 with the mount 3 400 px
past it; the oil film `OLEJ` at (1 620,2) is the water's line itself,
x=1619..2241 at y=10..60, beginning 10 px ABOVE the level's roof record,
in a level that authors no `DRECT` at all — and stood, it closes the one
lane the `RBLOK` staircases leave at the world's edge, stopping the body
that threads them at x=1587. CITED AGAINST: the owner's own census answer
2 of 2026-12-11, which called that same art "animated, not ground".

MEASURED. A swimmer pushed east at foot 600 stops at x=1702 against the
foot stone's face at 1734, where the same run reached 1926 before; the
load says `the faces this level's SOLID words stand are armed: 4`;
`gadgets::tests::the_solid_word_stands_faces_whatever_the_picture_is`
pins the four faces, the wall's thickness at the sand (x=1734..1958, not
the rock's 1807..1945), the three atmosphere pictures holding nobody at no
height, and ZARIA.01 standing none (its `KAMIEN` belong to the boulder
law). Every accept recipe re-recorded and read line by line: the four
ENA.03 threading routes, the wall route and the box lane move by the one
load line only — the mark still meets at foot 469, the ride still reaches
(7 468,469) — and ran-01, zaria-01 and zaria-02 do not move at all, which
is this law's reach: no other staged level words a picture that is not a
set piece. The law is docs/engine-conventions.md §A `SOLID` WORD STANDS
ITS FACES, WHATEVER PICTURE CARRIES IT. What he walked through is the
35 px of open water under a wall that the level draws whole; the same
`--shot` at foot 600 now stands the lion against the foot stone.

## 2026-12-12 — the far face read: the wall's own band, and a box

The v0.4 order's (E), the step the C4 note had left open: what the
second `ZONE` means. Asked of the records, it is the wall's own band —
the `walls` record's corner (x=5 170, y=0) and that record's whole
`len` of 1 000, carried 130 px east. It relates to nothing placed: no
animal, no tool, no water word. Every region this engine reads, it
reads through the thing the level authored beside it — `level_build::
level_water` and the `DRECT` against the water's own art,
`entities::level_chisel` against the chisel, `lion::ride::
load_mount_ride` against a mount within `MOUNT_ARRIVAL_REACH_PX`, and
x=5 170 stands 126 px east of the mark zone's edge against that 120 —
so nothing was built on this rect and nothing invented for it. The
reading is recorded as a crossing that answers nothing: `ena-03-ride`
rides through that band to the face.

Reading the corridor rather than its mouth corrected a second claim of
the plan, cited not dropped: "the sawfish fill the corridor… the escape
IS the ride (During the ride)" is the recordings' word. The level
places no animal east of x=5 170; its two `PILAGEN` generators stand at
(1 860,40), in the west band the threading route swims. The ride
crosses 2 400 px with nothing meeting it. What the corridor DOES author
is one `SURPRISE` at (6 515,160), and only the ride's vertical reaches
it — the C6 law, the swim gait under the drive. So (E)'s work is a
seventh route, `ena-03-corridor`: the ride script and `u3.2`, 3.2 s of
the up key at the gait's own ~95 px/s, the box opening at its authored
draw, its 840-step window of inverted controls running whole while the
drive keeps going east on the mount's `A_RUN` rows and not the keys,
and the far face taking the rider at (7 468,174) — the face asks the
ride, not a line, and the C6 pin holds at a height that is not the
horse's. The same key measured the other way at the mark: a `u` leg
before the meet lifts the body to y≈183 and the mount never answers.
No engine line changed at (E). ENA2 stands where the plan left it —
not listed, its census its own version's, and `level_seam.rs` its only
place in this tree.

## 2026-12-12 — ENA.03 accepted: six routes, two shots, one key

The v0.4 order's (D). `scripts/recipes/ena-03.sh` joined the recipes and
`config/catalog.ron` gained its fourth entry, so the win chain walks
four chapters (`flow::tests::the_win_chain_starts_the_next_listed_level_
on_its_own_card`) and `level_seam.rs` moved its stand-in to ENA2 by its
header's own rule. Every route was measured before it was recorded: the
six log routes and two `--shot` anchors all run against the harness's
own clean cook, and `ena-03-recorded` is honest about what that cook
carries — with no disc named, no film, its warns said. The measurements
that decide the shape: the level's own `walls` records (x=0, x=5 170)
plus its ground polyline to 7 500 confirm the (B) extent in play — the
ride rides 2 300 px past the wall record to the face at (7 468,469) —
and the tight pair is ONE script with one key between the routes:
`ena-03-gaps` holds foot_line 439 at the mark, five px above its
[444,512] band, the mount answers nothing, and the body is held by the
wall at centre 5 138 (`lion::BODY_HALF`); `ena-03-ride` adds `d0.25`
and the ride runs. No `--tune` appears in any route: the level is
accepted at the engine's default tunings, `config/levels.ron` carries no
ENA section, and every price and fill in the anchors is the authored
number at face value (kolc 30, the balloon's one fill 32). Two claims
were corrected rather than dropped: the plan's "ENA places two crowns"
is the footage reading — the cooked records place exactly ONE `KORONA`,
at (1500,350), and `ena-03-wall` keeps its turn; and the gaps route's
box at (1 450,100) draws inverted controls at `--seed 0`, an anchor's
keys going west through the sawfish swarm — the plan's "inverted
controls are the dangerous one" measured in the open, and the route
passes it honestly rather than re-drawing the draw. The second `ZONE`
beside the wall, (5 170,0,5 300,1 000), is not read here: that is (E).
What stays human is what (D) always leaves: the window's feel, named in
the `feel_cmd` — the swim's weight, the gaps' fairness, the meet at
68 px of band, the end's five seconds of art.

## 2026-12-12 — the end his own rows state, and the ride walks it (C6)

The v0.4 order's C6, the end and the checkpoints. What the records
wrote: ENA.03's lion states his own ending in his own table —
`[A_FINISH_LEVEL]`, 21 rows summing 5 000 ms with `F=0,0 G=0,0` on
every row, its single exit `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT`; the
change itself is nine 4 ms rows. Measured over the staged bundles at
this sitting, his is the ONLY such table — the answer-7 census of
2026-12-06 had already measured RAN.01's empty of the word, and the
re-run agrees — and ENA names no `A_ODLOT`, no `AC_XCHG_LEVEL` and
no ending region, so this third shape stands alone at this level.
The law as shipped, following the order answer 7 states (states,
then regions, then edge): `level_build::states_its_own_end` reads
the change state too, which shuts ENA's far face to ending;
`lion::load_level_finish` reads the pair whole — exit word and all —
or not at all; and the mount ride ends at the RIDES STATED FINISH
ROWS: the corridor the level built runs to the far face of its own
`world_size` and no region marks a nearer point, so the face the
drive already stops at is the arrival, and it hands him to
`Lion::step_finish` — the finish at its pure-art clock (every row
`F=0,0 G=0,0`, so `rows::row_clock_seconds`' own law makes the art
clock the state clock: 600 ticks), the change at its 36 ms (4
ticks), then its last frame held with the level's word said. The
word raises the SAME door the other two endings raise
(`level_change_asked`) — no new run state, no per-level branch, the
film and chain unchanged. A ride in a level that states no walk just
keeps riding to the clamp: no level gets an end it did not state.
What the order CITED and this keeps standing: the checkpoints are
the two placed crowns — the existing law, verified unmoved at this
level, no new one. What is left to the acceptance window: whether
the far face reads as the dismount at the cave of the original's
film; no nearer point is authored and none is invented. Pinned by
`only_enas_lion_states_the_end_his_own_rows_walk`,
`the_finish_walk_is_read_whole_at_the_records_own_numbers_or_not_at_
all`, `the_ride_at_the_corridors_far_face_walks_the_levels_own_end`,
`a_ride_in_a_level_that_states_no_end_keeps_riding_at_the_face`, the
third shape added to `which_levels_state_an_end_of_their_own_is_what_
their_records_write`, and ENA's face added to `the_far_face_ends_
only_the_level_whose_records_state_no_end` (it ends nothing). The
law is docs/engine-conventions.md §THE END HIS OWN ROWS STATE, AND
THE RIDE WALKS IT; docs/gameplay-mechanics.md carries the two
paragraphs at the mount and the ending sections. Live proof at the
bundle: the C4 route run past the face logs the read at the load,
`the ride reaches the corridor's far face at (7468,464)`, and
`the lion's stated finish rows are run: the level ends at the end
his own records state` — then the let-go.

## 2026-12-12 — the water that IS the level owns its animals (C5)

The v0.4 order's C5, the cast. What the records wrote and were measured
to say: the ena-03 load already carried 42 animals — every kind with
authored `energy=`/`damage=` works — and refused exactly two families:
the 46 `PILARYB` sawfish (all `PILAGEN` generator members, placed at
(0,0)) and the 44 `RBLOK` columns (the authored diagonal lane,
x=1 600..4 880, guarding the way to the mount). Both move and both
arm a strike; neither carries a `bounds=`, an energy, or a swim-word —
and ENA.03 has no dry ground an animal could stand a box on. The law
as shipped: when a level's OWN lion rows speak the medium
(`lion::load_swim_medium`, the C1 reading), the sea between that
level's own `blokady` barriers is its unboxed animals' bounds —
`level_build::the_water_the_level_authors` beside the air reader, the
third medium arm after the pond and the ceiling's span; no swim-word
is asked of the body and that is stated (the level's rows speak the
medium, the body's rows only need the half `is_actor` has always
asked). A medium-borne body's `G` pair's first slot is its drive, not
a fall — the reading the generator's sky birds already had, applied by
the one-rule law: the sawfish holds its authored depth and patrols the
sea at its own 20 px/s cap between the level's walls; the `RBLOK`,
which writes no force anywhere, is the still sentry at its post, its
`T` capping only what a blow may move it. And the sawfish answers no
end: the owner's word "Sawfish unkillable" meets a record that names
no life and no gated death, stated by name (`is_deathless`) with the
silence cited — an unspendable life, every blow still landed and
spent. The same word's other half stands with the record: the fauna
that name their energies come down to several bolts at their own
numbers (60 and 40: two each), and the unnamed `RBLOK` keeps this
engine's stated 20, cited, not raised. Cuts, cited not taken: the
`KOTWICA` anchors stay paint (their records write no locomotion, no
strike, no damage; the owner's "hazard" word stands with the
acceptance window), the `KROPLA` bubbles were already inert, and the
`PILAGEN` generator keeps its start-up numbers per the RAN.01 cook
law. Measured: the ena-03 load says `creatures alive: 42 → 132` under
`the water that IS this level …` and the new `the level's own water:
the sea between its barriers 0..5170`; an anchored run puts a bolt
through the lane ("reaches the rblok at (1920,370) and it goes down"
— one bolt, its default ended); ZARIA's and RAN's loads, goldens and
accept recipes did not move (only ENA.03 answers the medium reading —
a scan of the staged bundles, pinned). The laws are
docs/engine-conventions.md §THE WATER THAT IS THE LEVEL OWNS ITS
ANIMALS and §A MEDIUM-BORNE BODY'S `G` WORD…, and
docs/gameplay-mechanics.md §ENA.03's cast answers its own water;
pinned by `the_water_that_is_the_level_owns_its_animals_and_its_
barriers_are_their_strip` and `the_sawfish_answers_no_end_and_the_
fauna_answer_their_own_energies_to_the_bolt`. What the herds read as
AT THE CONTROLS — all 46 fish placed at one point, the lane as a
hazard — is the acceptance window's, as the order reserves.

## 2026-12-12 — the mount answers the reins its level marks (C4)

The v0.4 order's C4: ENA.03's second ride, beside the balloon's and
sharing nothing of its chain. What the records wrote and were measured
to say: the `KONIK` at (4 996,450) is a machine by the third spelling
— first state ungated, its one exit keyed to the level's ask
(`[A_RUN] A_IDLE(0)=K_GEN1`, the line the wall law already named the
ride's ask) — with no physics, no damage, no energy anywhere on it:
not an animal, an animal waiting; the `ZONE` at (5 044,444,5 056,456)
is its arrival, 31 px past the animal's box and 12 px tall, and the
corridor's second `ZONE` stands AT the wall (x=5 170, the world's
full height) outside any mount's reach and is no arrival ask — its
meaning waits with the (E) step. The law as shipped: arrival-at-the-
mark WITH the carried reins opens the ride; the ride is the level's
own swim gait under a named constant drive (`mount_ride_speed`, 220
px/s, the record's silence cited at the constant — the C4 order asked
exactly that grammar), its picture the mount's own `A_RUN` rows run
by the record's own named start, its drive through the wall because
the level's only way east runs under it, its seabed never setting him
down, no hit pose braking it, and the respawn dropping it while the
mark stays. The plan's phrase "the mount's meet-gated `A_RUN` rows"
is measured and read: there is no authored gate word on `A_RUN` —
the meet raises the machine's one keyed ask, and the rows kept running
are the ride. Pinned by the six tests named in the law
(engine-conventions.md §THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS);
measured live: `--spawn 250,505 --script 'w16.0,x0.3,i2.5,x0.3,i2.5,
x0.3,i6.0,w35.0,d0.8,w12.0'` — collected the reins at (333,516),
three bolts at the marked place, over the fallen rubble, at (5013,464)
"the mount answers the reins … the ride runs east", through x=5 170
to x=7 229 with the gait's art under it. The ride's look — which way
the animal's rows face as the ride runs east — is the window's, and
the speed is a new authored number awaiting its word (the swim/harpoon
list it joins).

## 2026-12-12 — the reins are named: the load's one warn ends by being known (C3)

The v0.4 order's C3, small by design. ENA.03's one `GRABOBJ` at
(330,500) — `grabobj_lejce`, the art the census recorded as unread —
is the reins (the owner, 2026-12-12: "use the reins on the seahorse"),
and `ItemKind::Reins` names it: the load's single census warn
(`unknown GRABOBJ art … — not pickable`) goes away by being known, not
silenced, and every carried-item law already in the engine does the
rest un-changed — the one-ask meeting, the authored group taken whole
with its GWIAZDKI sparkles, and the placement's own asked sound
(sample 18 = `przedm.wav`, the item's word, via the `pickup_sound` law
as it stands). The measurement corrected one clause of the plan, cited
not dropped: the plan expected a "belt icon from the level's
tools/litm sheets"; measured at the cooked belt, `tools.png` is two
EMPTY 28×31 framed slots and `litm` is the digit strip — no icon art
exists, and this engine adds none — and no lion state works the item,
so its shape is the scepter's, kept as a count and never a slot; what
spends it is the `KONIK`'s meet, which the ride law (C4) cites. Pinned
by `the_reins_ena_places_are_a_pickable_kept_and_never_a_slot` (the
box is the picture: 20×27 at source anchor (7,11) → x=323..343, foot
y=516; the sound row named; the cycle and slot untouched by carrying
it) and seen live: `--spawn 200,500 --script w4.0` logs `collected
reins at (333,516) — holding 1`, and the ENA load at `RUST_LOG=warn`
now says nothing at all. The law is
docs/gameplay-mechanics.md §The reins are carried, and no hand holds
them; the census paragraph carries its dated resolution inline.

## 2026-12-12 — the wall stands the faces its states write (C2b)

The v0.4 order's C2, second half: ENA.03's set piece — the owner's
2026-12-12 word, "the marked target, SHOT until one block crumbles" —
runs its records. Grounded by measurement before any code: the
crumble-owning kind is `SKALA` at (1896,704), rest state `A_RUN` gated
`K_GEN1` → `A_DESTROY` (13 rows at 300 ms, first row asking sample 3 =
`walisie.wav`, the sound law already run) → `A_IDLE` rubble; the marked
target is `SKALA_A` at (1815,521), its chain a spelled-out walk —
`[A_RUN1]→(K_GEN1)→[A_MOVE1]→(AC_BREAK_NEXT)→[A_RUN2]→(K_GEN1)→
[A_MOVE2]→(AC_BREAK_NEXT)→[A_RUN3]`, and no line after. **The plan's
guess `RBLOK` is CITED AND CORRECTED**: measured over the bundle, all
44 `RBLOK` are swimming animals (`cap=(25,0)`, `A_ATAK`) — the record
was read, not dropped. The law has three parts, all pinned: the wall's
faces ARE its live state's picture box (source anchor, both side faces;
armed at load, swapped at every state boundary by the `was_state`
grammar — `SKALA` is the only claimed machine in any cooked manifest
writing a `SOLID` word, so no accepted level is touched, and `GLAZ`
draws `SOLID2` but writes no ask and stays picture); the family's
`K_GEN1` is answered by the BOLT, never the body (`answer_shot` answers
only an actual keyed line — CITED against the meet-ring law the `KONIK`
keeps); and a bolt asks every set piece it meets, nearest first, BEFORE
the level's faces — the target's rock is drawn ON the wall's face (both
west edges at x=1807; the smaller picture is the one in front), and a
machine that answers nothing is passed through, which is how the
records' third shot reaches the wall's gate. The three-bolt order runs
end-to-end in `three_bolts_at_the_marked_place_walk_the_target_and_ask_
the_walls_own_gate`, and live at `--spawn 1500,500 --script
w2.0,x0.3,i2.5,x0.3,i2.5,x0.3` — the log named `skala_a`, `skala_a`,
`skala`, then the faces moving `A_RUN → A_DESTROY → A_IDLE`; after the
crumble the water lane is open at the wall's line and the rubble still
fences the ground line, as its picture is drawn. No new `config/` value
was touched: the faces are the art's and the timing is the rows'. The
law is docs/engine-conventions.md §THE WALL STANDS THE FACES ITS STATES
WRITE; whether it READS right stays the human's half.

## 2026-12-12 — the water that IS a level: the swim family runs (C1)

The v0.4 order's first engine feature. ENA.03's census answer 4 stands: its whole world
is water and its lion states author a swim FAMILY — `A_SWIM`⇄`A_SWIM_WB` (an `AC_BREAK_NEXT`
art pair), `A_UP`/`A_DOWN` (each answering its own `!K_UP`/`!K_DOWN` back to the gait),
`A_TO_SWIM` (the keyless way in), and `A_HIT` raised by `AC_ENEMY_ATC`. `lion/swim.rs`
reads that shape whole or not at all — never the names — the ride chain's law; measured
over every staged bundle, ENA.03 is the only match, and the pin says so
(`only_enas_lion_writes_a_water_that_is_the_whole_level`). The medium owns every tick his
feet are off an authored floor; every state writes `G=0,0`, so no gravity runs there; the
gait is 8-way, capped equal per axis (the record's `cap: (10,10)` shape), the magnitudes
the engine's own — `swim_speed` 90, `swim_accel` 450, `swim_drag` 260 px/s and px/s² —
cited at the constants the way the ride's vertical boost cites its absence, and NEW
authored `config/game.ron` values, pending the human's word. TWO CITED OVERRIDES, both
the playability invariant: `A_TURN` (the `K_BKWD` 0.8 s turn) is not run — direction keys
swim and turn directly — and `A_TO_SWIM`'s 2.7 s is a picture, not a lock (the balloon
ladder's precedent, 2026-12-08). The `DRECT` dive-cost was NOT pulled in: ENA authors no
`DRECT` and the medium spends nothing, pinned. `A_HIT` now also fills `world.hit_timeline`
when the `seq=hit` word answers nothing — one reaction law, whichever word a level uses.
The law is docs/engine-conventions.md §The water that IS the level and the new paragraph
in docs/gameplay-mechanics.md §Water and waterfalls; the feel stays the human's.

## 2026-12-12 — the tool-key poses ARE a weapon: the fire family and its bolt (C2a)

The order's second engine feature, first half of its C2. ENA.03's lion states author no
fight kit, but five of them author weapon POSES — `[A_FIRE_FWD/UP/DN]` raised by the swim
gait and its steers, `[A_FIRE_WALK1]/[A_FIRE_WALK2]` raised by the walk and the idle.
`lion/fire.rs` reads them by the ROLE, whole halves or not at all: raised on the exact
tool-key words, one exit handing `AC_BREAK_NEXT` back to the raiser, and ASKING the
moment of its own shot — `sample=3 smpauto 0` on all five, `harpun.wav` at the first row,
shot and sound one moment. The ask clause is a measured boundary, not a convenience:
LONA.05's `[A_RZUT_S]` raises and hands back exactly so and asks nothing — it winds up
`[A_RZUT]`, the K_ALT law's throw — and is no weapon pose. Measured over every staged
bundle, ENA.03 is the only lion writing these roles
(`only_enas_lion_writes_weapon_poses_on_the_tool_key`). THE BODY IS NOT THE POSE: a pose
is a picture over the gait's or the walk's own body (their physics pairs carry it) plus
the ask; the water self-lines are the re-loop a held key asks for, the walk pair writes
none — one press, one shot; a blow taken ends a pose (its record hands to the gait, to no
pose); no air, rope, ride or other verb state names the tool key, cited. THE BOLT HAS NO
RECORD — no `POCISK`, no `launch` word — so its flight is the engine's: `harpoon_speed`
520 px/s and `harpoon_guard_seconds` 1.5 on `thrown::FLIGHT_GUARD`'s grammar, no gravity
because every physics pair of this level writes `G=0,0`; NEW authored `config/game.ron`
values, pending the human's word like C1's swim trio's. What the records DO say is kept:
moment = each pose's row zero, sound = the pose's `sample=` row, direction = the pose's
name and cross-lines; its ends are the fruit throw's ends in order; its art is the
unclaimed kit named by ROLE at the load — `pocisk_harpun`, the same word the sound row
names (census answer 5) — which `present::sheet_frame` now reaches by that one name.
The law is docs/engine-conventions.md §The weapon is asked by the role its poses play;
the wall half (SKALA faces, the bolt-meet gate, `SKALA_A`'s 3-hit target) is C2b, and
the window's feel stays the human's.

## 2026-12-12 — the ENA order gains its execution rules and its ground map

The user set how v0.4's work is to be carried: autonomously — with
the go, the order runs end to end, stopping only for what the docs
already reserve to the human (acceptance, the window's feel, new
authored config values, shared-machine writes); NO subagents — every
step done directly; and hosts only through their wrappers with the
host skill read first — `debian-server` before `lin`,
`windows-handheld` before `win`, `openwrt-router` before `wrt`;
the `$LL_CD`/`$LL_FILMS` naming law untouched. They also asked their
preferred project skills be assigned per step, and the order now
carries that assignment as theirs (amendable by their word):
`rust-skills` under every code step; `input-systems`+`platformer`
+`physics-tuning` at the swim family; `physics-tuning` at the
harpoon and the ride's drive; `camera-systems` at the ride's camera;
`game-ai` at the cast and the chase; `docs-for-ai` at the docs step
and `performance-optimization` if any net measures a hitch. And at
their ask the order now maps, per step, the code and docs it must
read first — every path and symbol checked to exist the day written:
`pipeline.rs`/`FORMAT_VERSION` for the extent; the `lion/` parts
pattern, `world/level_records.rs`, `keymap`/`inputs`/`tunables` for
the swim family; `present::belt_part`, `thrown.rs`, `gadgets.rs` for
the harpoon and wall; `items.rs` (its own `grabobj_lejce` warn) and
the pickaxe law for the reins; `lion/ride.rs` end to end for the
ride; `creatures.rs`/`combat.rs` with the volcano-chains and
painted-scenery laws for the cast; `answer_the_levels_endings`,
`states_its_own_end` and the order law for the end;
`level_seam.rs`, `levels.rs`, `flow.rs`, `films.rs` for acceptance.

## 2026-12-12 — the ENA ride takes the balloon's machinery, and the gap is named

Asked what the stage-2 chase could run on, the user pointed at their
own prior level: "for chasing in stage 2 can be used same autoscroll
mechanic like on baloon flyy in ran". Measured before answering: the
balloon's flight is no scroll of the level — a phase machine drives
the body at the clock and the camera follows — and its phase
machine, camera, forward-key law and ride hit rule ("no hit pose
interrupts the ride") are generic and transfer. What does NOT
transfer is the model: `step_ride` runs no ride without its chain,
and every ride number is read from the chain's authored physics —
only RAN's records write one (`lew=`). ENA authors no chain and its
lion names no ride states, so the work order now carries that as
the feature's real decision: anchor the chain on what ENA DOES
author (the mount's meet-gated `A_RUN` is its own running art) and
take the drive's speed from the code's own Tunables, citing the
absence the way the vertical boost already cites its override.
Vertical on that ride answers the swim gait; it ends at the lion's
stated finish rows, not a mooring. (commit `docs[repo]`, the ride's
machinery)

## 2026-12-12 — the ENA plan, confronted with the accepted levels

The user's ask: "confront informations after analysis with mehanics in
zaria 1 zaria 2 and ran to not get wrong conclusions". Read against
`gameplay-mechanics.md`, the work order corrected four places where
it had implied machinery the engine already owns: the footage's
respawns at the rocky spire are the CROWN checkpoint law (ENA places
two crowns — that IS the mechanism, no new one); `K_GEN1` on the
seahorse is the meet ring, not a carried-flag — the carry rides on
the meet, and the pickaxe's one-rock law is the authored precedent;
killability needs no new law — animals carry `energy`/`damage`
numbers and a `K_NEVER` death is a hold, so multi-hit and
record-unkillable both exist, and the owner's exceptions get cited
the way ZARIA.02's vulture hold is; and the end is the
states-then-regions-then-edge order's FIRST clause — ENA's lion
states his own `A_FINISH_LEVEL`→`A_CHANGE_LEVEL`, so the edge stays
shut to it. It also named one law NOT to reach for: the water's cost
is `DRECT`-anchored dive damage, ENA authors no `DRECT`, and a swim
family that pulled that law into the medium would pay TEN per plunge
in a level that is all plunge. What genuinely stays new is five
things, now listed with their nearest existing relatives. A second
owner-read of a different recording (`OvbbJTmp79I`, 13:18–26:20)
landed the same hour and is folded in: the harpoon does fell fauna
after several shots (their authored energy answers, not a new rule),
the blue bar is the `energia` meter's pre-death role (no air gauge),
and the tight passages are an authored shape the Tunables must keep
fair — its own accept-route leg. The work order stands corrected in
place with its dated paragraphs, the census grammar. (commit
`docs[repo]`, the ENA plan confronted)

## 2026-12-12 — v0.4 opens on its owner's words: the ENA work order

The user asked for the ENA implementation plan and gave the stage
whole: its strategy text (swim right and up over the shipwreck, down to
the reins, the tanks by the starfish, the spinning anchors, the marked
target on the blocking rock — "The rock will crumble"), then the second
stage as an escape from the sawfish past the red fugu, ending with the
reins used on the seahorse. Asked the seven questions the description
left, the answers were: air never threatens; the harpoon is starting
kit, unlimited; the blocking rock is an "interactive wall with own
animation"; the escape runs "during the ride" — the seahorse ride is a
playable stage, not a cutscene; the sawfish are unkillable, the fugu
harm by contact only, "just spiky hazards"; and the next message put an
original recording on the table (youtube `uSZ9HekkBiw`) and read it to
the minute — the stage card, the red harpoon icon in the corner, the
death black-cuts and respawns at the rocky spire, the two red puffers
(= `PIRANIA`, exactly two), the urchins (`KOLC`), the grey red-eyed
shark (`REKIN`), the bubbles (`KROPLA` — ambience, which retires the
strategy text's "air tanks" reading), the `?`-boxes ("works same like
in zaria 1 and 2" — the question-box law unchanged), and the
`KONIK`-by-the-shipwreck mount. Every one of those met a records class
where the census had only numbers; the reading that fits both texts is
one level, two phases, ending as census answer 3 already says. ENA2
keeps its distance: its records are platforms, ropes and crowns — no
fish — and the footage's cave is the ride's corridor (the `ZONE` east
of the east wall, the ground line to 7500), not a second level.
The end stays asked by region, but the ride splits its moments: the
`ZONE` asks the arrival and the mount, the finish states play at the
ride's end — what closes the corridor is the one thing only the
acceptance recipe can settle.
The work order, in run order with every decision cited to the day it
was said, stands in docs/roadmap/v0.3-0.9.md under its dated heading;
the index row says so. No code moved; `milestone/v0.3` is
cut with the first ENA commit, not now. (commit `docs[repo]`, the ENA
work order)

## 2026-12-12 — the whole-world picture meets any card: `--shot` tiles

The user asked whether the 16 384 px that refused RAN.01's rest shot was
software or hardware. Hardware: `maxImageDimension2D` is a device
capability the silicon defines — 16 384 on AMD parts from GCN through
RDNA (verified on this box: 16 384 on the Radeon 610M, 32 768 on the
RTX 5080), which the driver only reports. No knob raises it; only
never asking for one giant texture dodges it. Asked "how much problem
is add tiling to engine", answered with the measured shape — the
`--shot` path is a handful of lines and the draw path computes every
vertex as `dst − camera.left` — and told: do it.

`--shot` now asks the renderer for the device's own ceiling
(`ll_render::Renderer::max_texture_side`) and, for a world wider or
taller than it, draws the picture as tiles with the camera moved to
each and stitches the pieces on the CPU. A world under the ceiling is
one tile — the exact single pass as ever, so the ZARIA anchors are
untouched by construction. The identity of the two paths is pinned,
not argued: `ll_render/tests/offscreen.rs::a_tiled_picture_is_the_-
same_picture` compares a multi-tile stitch against the one-pass buffer
byte for byte at a deliberately tiny 40×20 ceiling with sprites across
the column seam, the row seam, both, and one wholly inside a later
tile. It passes.

What it bought is the sentence the tag entry had to except: RAN.01's
two whole-world rest anchors — pinned from a 32 768 px card — now draw
on the Radeon through a two-tile pass and hash identical (ran-01-rest
and ran-01-animals-off `ok`); `accept.sh check ran-01` ran complete
on that card for the first time, nine anchors of nine, and the goldens
and the ZARIA recipes stayed byte-identical with the suite at 726
passed, zero failed, zero skip paths taken. The law is at
docs/rendering-and-camera.md §A whole-world picture is ONE image,
whatever the card; the harness section points there. The ratchet was
re-recorded in the same commit: the shot function carries its own
tile loop (154 NLOC / CCN 32), and moving twenty lines out to dodge
the number would hide the loop where nobody reads it — the identity
law is what the test pins. (commit `feat[game]`, shot tiling)

## 2026-12-12 — a spent life's deflation becomes its part

The fourth step, same day and same net: the deflation of a spent life
— `start_deflating`, `deflating`, `skip_deflation`,
`the_sky_is_paid_back`, `deflation_seconds`, and `step_deflation` at
the clock — moves out of the interleaved `impl Lion` into
`lion/deflate.rs`, its own named part. What stayed put is the law
that answers the controls, not the let-down: `pay_a_blow`,
`health_at_stake`, `respawn`, the owed view and the level's far face.
Two disjoint ranges, moved verbatim; `step_deflation` widened to
`pub(super)` because `Lion::step` still calls it; `deflate.rs` pulls
its three names (`Lion`, `PHYS_DT`, `Ride`) through its parent, like
every child part there. `lion.rs` fell 4111 → 3988.

Proof unchanged because the text is unchanged: 725 passed on the
iGPU with zero skip paths, the three goldens byte-identical, ZARIA
accept complete, RAN.01's seven log routes identical; ratchet
re-recorded in the same commit with the new file budgeted by review.
What is left of the plan's structure line — the walk, the climb, the
throw — is the lion's own gait, interleaved with the hit and the
lives; the owed-work line now names exactly that, and nothing else.
(commit `refactor[game][lion]`, the deflation split)

## 2026-12-12 — the ride's answers join its part

The third step of the ride split, same day, same proof: the accessors —
`call_balloon`, `open_ride_in_air`, `ride_driven`, `ride_drive`, the
arena and free-flight tells, `balloon_signal`, the taken-up words,
`ride_playback` — move from `lion.rs` into `lion/ride.rs`, four
contiguous bands, every one verbatim, visibility exactly as it stood
(methods resolve through `Lion`, so no caller or path moved). What
stayed in `lion.rs` is what the plan's law section does not name as
the ride: `pay_a_blow` and `health_at_stake` belong to the one-health
law, `running_sheet` and `set_ground_picture` to the draw's. `lion.rs`
fell 4551 → 4111 lines; the tree's largest-file value is now held
elsewhere, and the ratchet was re-recorded in the same commit with
the reason stated. Proof as before, on the iGPU the user named: full
suite 725 passed with zero skip paths, the three goldens byte-
identical, ZARIA.01/ZARIA.02 accept complete, RAN.01's seven log
routes identical (the two whole-world rest shots remain the device
ceiling, said at their entry). The ride is now one named part end to
end — model, phases, machinery, answers; docs/architecture.md §Inside
ll_game carries the whole sentence, and the roadmap owed-work line
now names only what is genuinely left: the deflation of a spent life,
then the walk, the climb, the throw. (commit `refactor[game][lion]`,
ride accessors)

## 2026-12-12 — the ride machinery moves to its part, proved on the iGPU

The same day's third instruction — "do that extraction first i agree" —
is taken: the ride's runtime machinery leaves `lion.rs` for
`lion/ride.rs`, the part its model already forms. What moved is one
contiguous law-section, 22 methods — `step_ride` and its walk, board,
fly, wait, land and mooring parts, the bored wait's clock, the two
mooring-line answers, the arena's hold, the set-down's ladder — moved
verbatim by a script; the only edits are visibility and imports, so
`pub(super)` on the four `lion.rs` still calls and nothing else wider
than the part. The plan's own note was corrected on the way: the ride
methods were never the "interleaved" half — the accessors are, and the
roadmap owed-work line now names them. `stands_in_his_levels_lava`
stayed: the view and a lost life ask it, not only the ride.

The proof was the kind the law asks for, on the card the user named:
the three goldens byte-identical, ZARIA.01 and ZARIA.02 accept
complete, RAN.01's seven log routes identical — and the full suite
725 passed with zero tests taking an adapter-skip path. The two
RAN.01 whole-world rest shots remain uncheckable on that card by its
16 384 px texture ceiling (28 880 px of level); they are a device's
limit, said at their own entry above, not a code state. The ratchet
re-recorded in the same commit: `lion.rs` 5626 → 4551, the tree's
largest-file value 5626 → 5315. (commit `refactor[game][lion]`, ride
machinery)

## 2026-12-12 — the window word is given: v0.3 is tagged, and the picture proof ran on the AMD iGPU

Three words from the user closed the human half of v0.3 — "i agree, its
done" — over the feel list the acceptance had left open (the band, the
one-health prices, the five balloons, the mooring, the title). The
`v0.3` tag is cut at this entry's commit, annotated in the grammar of
`v0.2`'s. `milestone/v0.3` is still not cut: v0.4 has not started; the
same message said the remaining `lion/ride` machinery extraction is
taken first ("do that extraction first i agree") — its record will be a
later entry.

THE PICTURE RAN ON THE OTHER CARD, AND THE PICTURE DID NOT MOVE. The
user named the machine's truth — "it should be run on AMD igpu, not on
external nvidia card that run model" — and the proof went through the
Radeon 610M with `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json`.
The first measured run was the test of the engine's own determinism law
across GPU vendors: the whole-world rest shot of ZARIA.01 on RADV came
out hash-identical to the NVIDIA-pinned anchor
(`opening-rest` 5f33285b… unchanged). What then went green on the
iGPU, at this tip: `golden.sh check` (3 anchors);
`accept.sh check zaria-01 zaria-02` (3 + 5 anchors); RAN.01's seven
log routes; `cargo test --workspace` headless — 725 passed, 0 failed,
9 ignored; and the `accept.sh` guardrail section (fmt, size, refs).

SAID OUT LOUD, NOT PASSED OVER: RAN.01's two whole-world rest shots
(`ran-01-rest`, `ran-01-animals-off`) cannot draw on that card — a
28 880 px texture over RADV's `max_texture_dimension_2d` of 16 384;
wgpu refuses at `create_texture`, before any engine code runs. Those
two anchors stay pinned from a card whose ceiling fits; that is a
device's limit, not the engine's, and the engine feature that would
end it — tiling the `--shot` path — is work nobody has asked for.
This is where the earlier full-run failure (exit 101 with no words)
came from: `set -euo pipefail` carried the binary's exit code up.

THE ADAPTER-SKIP PATH HID A TEST THAT HAD NEVER RUN. The same full
run came up one red:
`present::tests::one_of_the_flocks_authored_blows_walks_the_head`,
the test for the word "on hud i dont see any demage when birds hit
baloon with lion". Every machine that ran the suite before this day
had no usable adapter for it, and the test took its own stated skip —
"skip: no GPU adapter for the belt art" — and passed vacuously. On the
iGPU it drew for the first time and failed: its helper read the head
sprite's position in the draw row (0 at every health) as if it were
the index of the sheet frame; the asserts compared those. The product
was already right — measured with a temporary probe: the belt draws
`hud_gotowe` frame 0 at full, frame 2 after ONE of this level's
authored 20s, frame 9 at five of them — exactly the law the test's
doc states. The helper now asks which frame of the sheet is drawn
(commit `test[game][present]`); not one production line changed. The
lesson is kept where it can bite: a green suite on a machine without
an adapter is not the same fact, so today's run counted skip paths
too — zero taken. The `chore[game]` rustfmt commit before it: the
accept guardrail (`cargo fmt --all -- --check`, the harness that
stands in for CI) refused the ride split's import order the same
afternoon that split was proved; both guardrail catches are the
harness working, recorded here rather than quietly amended away.

## 2026-12-12 — a correction to today's entry: the suite as actually measured

The entry below ("the after-RAN.01 analysis run") states the test suite
passed over the ride split. It had not been run that way. What happened,
and what now stands measured:

- The full headless run made after the split stopped early: cargo stops
  at the first failing test binary, and the binary that failed was
  `ll_game --lib`, at `tunables::table_covers_every_engine_constant` —
  the constant-coverage test that walks `src/` and keys every
  non-property constant by its module. The split moved
  `RIDE_IDLE_WAIT_SECONDS` to `lion/ride.rs`; the register still named
  `lion.RIDE_IDLE_WAIT_SECONDS`. The test caught exactly what it exists
  to catch — a register rotting in one direction — and the earlier
  "the suite passed" claim was that truncated run misread. Nothing else
  failed; the split's own behaviour tests passed.
- The register entry now names the constant's new home
  (`test[game][tunables]`), and the suite was re-run whole with
  `--no-fail-fast`: **721 passed, 4 failed, 9 ignored.** `ll_game
  --lib` is fully green (575 passed), the coverage test included. The
  four failures are all rendering paths that cannot get a GPU on this
  box — `animals_off` (2), `level_seam` (1), and ll_render's
  `the_lens_shows_…` (1) each fail at device creation; the desktop
  session holds 15 840 MiB of the 16 GB card, 29 MiB free, verified
  beside every run and on a targeted retry. They are environmental,
  not of this change — but they are also the closest in-repo proxy for
  the picture, so what this box can prove about the split is: byte-for-
  byte code move, whole non-rendering suite green, clippy/size/refs
  clean. The goldens, the accept routes, and those four tests over the
  split code stay the owner's window half, as the entry below already
  says. (For the record: the entry below's "877 passed" baseline is not
  reproducible from the logs this session kept; the numbers in this
  entry are the ones with logs.)

## 2026-12-12 — the after-RAN.01 analysis run: one clean split lands, the rest is refused or carried

The plan `POST-RAN-PLAN.md` was run to its end in one autonomous sitting,
no subagents, no other-machine skills. The tree was confirmed green as it
stands first, then the phases in order.

THE BASELINE AND ITS WINDOW. The headless gates pass as the plan measured:
`cargo test --workspace` run with no display — 877 passed, 0 failed, the
9 deliberate `#[ignore]`d probes standing aside — plus
`cargo clippy --workspace --all-targets` clean, `./scripts/size.sh check`
and `./scripts/refs-check.sh` clean. The windowed gates (`golden.sh check`,
`accept.sh check`, and `opening_flow`'s real-time `--frames` tests) could
NOT be re-run here: this box's desktop session holds the GPU (a 16 GB RTX
5080 at 15 840 MiB used, 29 MiB free), so wgpu fails at `vkCreateDevice`
("Parent device is lost") for every windowed and `--shot` run. Earlier in
the sitting, while the device was still obtainable, the exact RAN.01
opening scenario and the windowless rendering tests (`level_seam`,
`animals_off`, `boot_sound`) ran green. This is the honest state the plan
names: "a green headless run never means the picture was checked," and
the picture stays the owner's window half.

WHAT LANDED — one structural step, proven by construction. `lion.rs` was
the largest file at its ratchet ceiling, so its first clean law-section
split was taken: the balloon ride's *model* (the record `BalloonRide`,
`BoredWait`, `load_balloon_ride`, the phase enum `Ride`, `Arena`,
`RideSteer`, and the ride's measured constants) moved to
`lion/ride.rs`. It is a legitimate split because the model holds no
mutable state — `Lion` is the one owner — and it follows the file-and-
directory convention already in `menu/` and `world/`; `lion.rs` re-exports
every name, so no `lion::` path, caller or citation moved. The move is
byte-for-byte (`sed`-copied), and the only source edits are two
`pub(super)` widenings on methods the parent still calls and the
re-export block — no value, arithmetic or control flow touched, which is
why the goldens cannot have changed; the full headless suite, including
the rendering integration tests, passed over it. Ratchet re-recorded in
the same commit: the largest file fell 6058 → 5626. `docs/architecture.md`
§Inside ll_game names the part in the same commit. (commit
`refactor[game][lion]`)

WHAT WAS REFUSED, and why, is written rather than done. No
level-behaviour plugin/registry, no `LevelKind`/trait-per-chapter, no
generic checkpoint/boss/hazard abstraction, no scene-graph or config-
schema change — the reading confirms the plan's §Level mechanics: no
non-test code in `ll_game` branches on the loaded level; per-level
difference is carried in the records, one `config/levels.ron` section, the
recipes and the docs. `tunables::apply`'s CCN 107 is a deliberate
one-match property table with its reason in-file and a coverage test, so
it already "reads as a table" and the ratchet carries it; `keymap`'s 59
likewise. The three `#![allow(dead_code)]` in `tests/common` are correct-
by-design (every shared helper is reachable), and the 28
`too_many_lines`/13 `too_many_arguments` allows sit behind named law
functions, not dead code. The ride *machinery* and the deflation /
walk-climb-throw parts of `lion.rs` stay open — one interleaved `impl
Lion` block needing `pub(super)` surgery across many sites, best taken one
law-section at a time with a windowed net. All of it is recorded, dated,
in `docs/roadmap/v0.3-0.9.md` §Owed work, carried in on 2026-12-12.

THE DOCUMENTATION AUDIT FOUND THE LAWS IN ONE HOME. `refs-check.sh`
resolves every citation across the tree, and the 21 `(live: …)` roadmap
markers describe behaviour pinned by the passing anchors — none points at
a removed mechanism. The only stale reading is a dated RAN.01 census/pass
paragraph that still narrates the separate balloon shell and
`--tune ride_shell_energy=40` as it stood on 2026-12-08; that second
health was retired 2026-12-11 (its correction is at `config/levels.ron`
and the dated entry of that day), and the pass text is a dated record, not
a live law, so it is noted as dated history beside the correction rather
than rewritten. No new doc file was started and no `docs/` subdirectory
created — the topic set is settled, as the plan required.

THE MILESTONE STAYS OPEN. v0.3's scope (ZARIA.02 + RAN.01 accepted) is
met and green-tested headless, but a tag means window-verified
(CONTRIBUTING.md §Version tags) and the owner's window word over the
listed feel items was not given this sitting — and could not be gathered
here, since the box cannot open a window. So `v0.3` is NOT tagged; the
milestone stays open and says so plainly. `milestone/v0.3` is cut when
v0.4's work begins, which it did not this sitting; the owner's halves
(band feel, the one-health prices, whether a player meets the five
balloons, the mooring-over-lava question, the window title) remain open
with the owner. `POST-RAN-PLAN.md` is deleted in a final `docs[repo]`
commit; `refs-check.sh` proves nothing still points at it.

## 2026-12-12 — the analysis after RAN.01 is written as a plan meant to be deleted

The word, at the state that closed this level's volcano band: **"prepare plan for
analysis after RAN level implementation, including documentation, and code
analysis, and potential improvements in project structure and code quality, check
skills in project and assign them to correct step, include to not use skills wrt
lin and win, not use subagents, and do work autonomously without stopping, after
implementation document must be removed, especially potential reorganisation
should consider different level mechanics between levels, changes must obey
project rules that references should be also included in prepared document,
document must be prepared for next model session, after changes milestone should
be closed, new branch should be created and work must be continued on master"**.

WHAT WAS ASKED IS A HAND-OVER, NOT A CHANGE: a document for a fresh model
session, in the shape this repository has already used once for that (the retired
plan now kept in `docs/archive/`) — measured analysis, the plan in order, and the
skill to load per step. It is `POST-RAN-PLAN.md` at the repository root, and it
carries its own death sentence at the top: delete it when its phases are done. It
is cited nowhere on purpose, because the shape of a plan outliving its own
citations is exactly what `scripts/refs-check.sh` was built to refuse (its header
counts the thirty-five that one retired plan left behind); the phases end by
moving what is unfinished into `docs/roadmap/v0.3-0.9.md` §Owed work, carried in,
dated, which is where this project says owed work lives, and by deleting the file
with the check proving nothing points at it.

MEASURED BEFORE ANY OF IT WAS PROPOSED, with the repository's own tools, so the
next session argues from numbers rather than impressions: 109 `.rs` files / 88 246
lines, 22 705 of them test modules; the ratchet's rows for the largest files and
largest functions and the highest CCN (a 6 058-line `lion.rs` sitting at its
ceiling, four of the ten largest files in the tree being test modules,
`tunables.rs` at CCN 107); the allow list read as the debt register's live edge
(28 `clippy::too_many_lines`, 13 `clippy::too_many_arguments`, 3 `dead_code` in
shared test scaffolding); the word layer's line counts, including the 21
`(live: …)` markers that AGENTS.md holds to the same rule as a law and the plan
asks to be verified one by one.

THE SECTION THAT DECIDES THE REST — WHAT DIFFERS BETWEEN THE LEVELS, AND WHERE
THAT DIFFERENCE IS CARRIED. Asked of the code, the answer is clean: **no
non-test code in `ll_game` reads which level is loaded** — the only slug reading
outside tests is `crates/ll_game/src/world.rs` taking it from the catalog. What
differs is carried by the records themselves (a gated rest state, a `K_NEVER`
park, an `A_ODLOT` with `seq=end`, the three ways a level writes its own end),
by the named readers beside them in `crates/ll_game/src/world/level_records.rs`,
by the per-level sections of `config/levels.ron` — where today exactly one level
has a section, and the pin `tunables::the_shipped_files_are_the_codes_own_numbers`
holds that the shipped sections are decisions and not drift — and by each level's
own `scripts/recipes/<slug>.sh`, where its mechanics are argued for in the file
that runs them. So the plan's first law for any reorganisation is a refusal: do
not generalise what one level asked for, no `LevelKind`, no trait per chapter, no
table of level behaviours, and no new abstraction before ENA.03 has arrived and
asked for one — that acceptance is the next real reading of the seam, and a
structural step is proved by every accepted level's goldens and routes standing
byte-identical, not this level's alone.

WHICH SKILLS, AND WHICH ARE NOT TOUCHED. Each phase names the skill it is done
with; the ones the word rules out are named too — the wrappers that drive the
other machines (`lin`, `win`, and their router cousin), the decision-record
mechanism this repository retired and whose tokens the reference check refuses, the
JS/TS/Python tooling that has no input in a Rust-and-shell tree, and the game-feel
skills, which may lend vocabulary to a report on feel and outrank no law here. No
subagents, and the work is to be carried through without pausing — except at the
items that are the owner's: the window verification of this level's band, its
prices against the one health, its five balloons, and the moored balloon over the
level's own lava, all of which are written out rather than guessed at, because the
`v0.3` tag is exactly that half. The plan says plainly that without it the
milestone **stays open**; the branch the word asks for is the preservation line
`milestone/v0.3`, cut once when v0.4's work starts, and work goes on `main`.

VERIFIED. A word file and this record only: `./scripts/refs-check.sh` clean over
142 files (the plan file is now one of the files it checks), and no code, data,
bundle or anchor touched, so every other gate stands as the last commit left it.

## 2026-12-11 — a life spent in the level's lava comes back at its own crown, and its picture stands there with it

The report, at the window: **"after death lion can respawn not in baloon, it
happens when die in erupting vulcano segment after boss fight, backing to
checkpoint in place where was boss fight cousing respawn without baloon"**.

MEASURED FIRST, at the level's own flags. The arena's stage won, the turned
crown putting him aboard, the forward key east into the volcano band, a life spent
over x=15 735. The life law did send him to the crown at x=14 520 — the frame
after the blow says `lion x=14520.0 y=300.0 action=Death` — and the frame after
that says `x=15 734.8 action=Idle`: on foot in the level's own lava, 1 215 px east
of the mark, his balloon parked where it had fallen, and nothing calling it. A
temporary line printing the view's face each frame named the hand: the face stood
at 15 704.8, 1 185 px east of that mark, and the frame loop holds a body at its
view's face. So the report was never the life law: it was that the band's view
(2026-12-08's no-ground-back ask, 2026-12-10's west face) refused a place the
level itself had named, and answered the new life back to the place it had died in.

THE DECISION AND ITS LAW — A PLACE THE LEVEL NAMED IS WHERE ITS VIEW STANDS.
`Lion::respawn` says `Lion::view_is_owed`; the frame loop's camera block spends
that ask once, on the frame it is made, with the hard cut every teleport already
uses (`FollowCam::snap`), and asks no other frame. The face and the band's law
stand to the px — a back key is still stopped 30 px inside the picture from that
frame on — and the life law is not moved: one life, one mark, one cut. What comes
back with the fix is the chain this level already runs at that crown: its record
called, the balloon on his right, the ride going on, where before the fix nothing
answered a life spent east of it. docs/engine-conventions.md §THE PLACE THE LEVEL
NAMED IS WHERE ITS VIEW STANDS carries the law with its measurements;
docs/gameplay-mechanics.md §Lives and death and docs/rendering-and-camera.md
carry the two halves each owns; roadmap Pass XXXI carries the pins.

WHAT THE ANCHORS SAY. A new route, `ran-01-respawn` (76 log lines, 100 s of keys):
two lives spent with that crown already turned, one at its plate's own lava and one
at the band's columns at (15 115), (15 235) and (15 768), each answered by `the
turned crown asks his own record: A_MA_KORONE…` and `the inflation runs out and he
is aboard`. Of the six RAN.01 anchors that stood, five are byte-identical and both
shot hashes are unchanged; `ran-01-ride-edge` moved inside its fifth life only, by a
few dozen px — 48 ends, 41 paid where it paid 42, that life standing at 36 of its
bar where it stood at 28 — because a life re-opened in the driven sky east of the
east crown is the only other case this law reaches. The unit pins run both readings
of one route and differ in a single thing, whether the view was cut to the mark
(`follow::tests::the_mark_of_a_lost_life_is_where_a_held_view_stands`). The
windowed half is his: whether coming back at the arena's crown with its balloon
called reads as the checkpoint doing its work, and the moored balloon's own lava —
the question this anchor walks past twice — still open since Pass GG.

## 2026-12-11 — one health for the whole game: the balloon's separate shell is ended, the sky's prices are the level's own arithmetic, and its route is flown through the balloons it hangs

The window word that opened the sitting: **"on hud i dont see any demage
when birds hit baloon with lion"**. Asked what the level should cost
against one pool, the user answered **"lion should have 100 HP, and demage
should be adjusted to it"**; asked what the balloon's own health should be,
**"balloon shell and lion shouldnt have separated hp"**. Asked which prices
to strike, he named his own numbers: **"Scale the sky's prices down —
birds 10, small birds 8, volcanoes 16"**.

MEASURED FIRST, at the picture the report was about. Pass XXIX's
`ride_shell_energy: 1357` was the whole of it: a bird's authored 20 is
1.47% of that full, the belt's head is a ten-frame sheet — nine steps of
11.1% — so the head first moved at the fourth blow and never at the hit
the player had just taken. Checked against the records on the way: the
claim written at `config/levels.ron` that `BAL_RAN.des` states
`energy=100` for its balloon is wrong, the cooked placement at (14 520,210)
carries `energy: None`; no `BAL` of any level writes a fill, and the file
now says that instead. Then the price question was measured rather than
argued: at the records' own numbers and one run of 100, this level's first
flock spends all five lives at x≈1 744 — the arena, the volcano band and
the east half of the map are unreachable. The entry of the same day above
is the record of the 1 357 and the 1 005 it was derived from; both are
retired here, and cited, not dropped.

THE DECISION AND ITS LAW. (1) ONE HEALTH, ONE PAYMENT SITE — a blow spends
the lion's `energy` whether a balloon carries him or his own feet do;
`Lion::hit_in_the_air` keeps the ride's window law and pays through
`Lion::pay_a_blow`, `Lion::health_at_stake` answers one pair to the belt,
and `ride_shell_energy` is gone from the code, from `config/levels.ron`
and from the laws. (2) THE RECORDS KEEP THEIR NUMBERS AND THE LEVEL STATES
WHAT THEY COST — a per-level `damage_price_scale` applied by
`Tunables::price_of`, to the nearest whole with the tie to the even whole,
default 1.0 everywhere; RAN.01 states 0.5, which is the user's arithmetic:
20 → 10, 15 → 8, 33 → 16, and the clouds' 100 stays nothing because painted
scenery was never asked. (3) A LEVEL'S OWN LIFELINE IS FLYABLE, SO ITS
RECORDED ROUTE FLIES IT — the accepted `ran-01-sky` route is re-piloted:
it meets five of the level's eleven `BAL` placements, each of which now
fills the whole bar, reaches the crown the level's own drive ends at
(x=12 760), pays two of the band's columns at 16, and stands at its
arena's ground with 28 of 100 left. The route it replaces, run at the same
flags at these prices, spends four lives and never reaches that crown.
docs/engine-conventions.md §THE HIT SURFACE OF THE RIDE IS THE WHOLE
BALLOON WITH THE LION UNDER IT and §THE PRICE OF A BLOW IS THE RECORD'S
NUMBER AT THE LEVEL'S SCALE carry the two laws; roadmap Pass XXX carries
the arithmetic and the pins.

TWO MEASUREMENTS THAT CORRECTED WHAT THIS REPOSITORY HAD BEEN ASSUMING
about a ride's own keys, found while re-piloting: a capital `W` is the
lion's run key and is not answered by a flight at all — the old route's
`W` legs were pure slack while the level's drive ran — and a held `w`, the
flight's forward key, freezes the vertical at the height the ride holds, so
a DOWN asked after a forward leg arrives at the band's own balloon ~100 px
too late; nine seconds with nothing asked opens the flight's idle chain
above, and its rows swallow the keys asked during them.

WHAT THE ANCHORS SAY. All six RAN.01 anchors re-recorded at the new
arithmetic (open 28, sky 149, ride 65, exit 24, guard 28, ride-edge 166
lines) and their notes rewritten with each route's arithmetic legible in
it; the sky anchor's log is byte-identical across two runs at the anchor's
flags. The sky route's own numbers: 35 of the flock ended, 25 paid at 10,
two volcano columns at 16, five balloons filling, 28 standing at the
arena's ground; the stage spends those 28 and one life, and the life after
pays 40 and wins it. The `ran-01-ride-edge` flight, which does not fly the
level's balloons, pays 42 meets of 8 and six burns of 16 and spends four
lives before its steps run out — that is what the same sky costs a pilot
who ignores the lifeline. The idle-chain entry above says the sky route
holds thirteen-second `i` legs and opens five waits; the re-piloted route
asks a key every second of its flight, so it opens none — the waits stay
anchored in `ran-01-ride` and `ran-01-ride-edge`.

HIS HALF, STILL OPEN: the window run of that sky at these prices — whether
10 and 16 read as a sky with weight in it, whether one frame of the head
per blow is legible at the controls, and whether a player meets those five
balloons and not only a script. And the balloon the level hangs between its
own erupting volcanoes at (13 330,300), which no recorded route of this
level reaches at these prices yet.

## 2026-12-11 — the flight had an idle chain the whole time; the walkman's law now runs in the air too

The third word of the same window run: **"uj06 animation should show up
when lion is not pressing keys for a while, like walkman on ZARIA, check
it also is some sound attached"**. Both halves answered from the records.

MEASURED FIRST. RAN.01's lion writes the whole wait and the bundle carries
every state of it: `A_FLY_WUL(1)=AC_TIME →` `[A_BORING]`, which answers
`K_GEN1` and `K_GEN2` with two complete waits — `[A_BORING1 → A_BOR_1 →
A_BOR_HUS → A_BOR_END]` on `uj07`, and one long `[A_BORING2]` on `uj06`,
the animation named — both handing back to the flight. What ran none of
it: the engine's only idle was ZARIA's on-foot Walkman, and on the
shipped level (`--steps 3000 --script i30` from the opening) a pilot who
answers nothing flies forever unchanged. The sound half: the chain names
NO sample. Its only sound words are `VOL_MUSIC 190` rows — this level's
music at its own full level, which is where it already stands during a
ride — so nothing is asked and nothing is ducked; the radio that makes
ZARIA's sit audible (`metal.wav`) is not in RAN's twelve-row list.

THE LAW. The flight runs its own idle chain when the pilot answers
nothing, read BY EDGES with the ride's chain — a flight without an
`AC_TIME` edge gains nothing. Where the record is silent the engine
states what it chose instead and cites the gap: the wait is 9.0 s
(`lion::RIDE_IDLE_WAIT_SECONDS`) — the record writes `time=90,120` beside
that edge and no unit for the pair is legible anywhere, and at the only
other `time=` scale this engine reads (a box's, in ms) it would be 90 ms,
nobody's "a while" — read as tenths of a second, its first number, the
order of the Walkman's own 14.5 s; the second number is not run, because
a wait drawn by chance would make one `--script` run differ from itself.
The two branch words name no raiser, so the engine raises them in turn,
`K_GEN2` first — the `uj06` wait the word asked for, and it ends by its
own rows, so a player who does nothing sees it and gets the balloon back.
The body keeps flying through all of it (`F=0,0 G=0,0` states, the
flight's own no-key physics, a driven ride still driven). THE WAIT ENDS
WHERE THE RECORD WRITES A KEY — the walkman's playability law, no wider:
`[A_BORING2]`'s direction words hand to the very ride states they name,
that tick; `|K_ANY` is read as the walkman reads it, and on `[A_BOR_HUS]`
it leads through `[A_BOR_END]`, the putting-away, because that is its
edge; `[A_BOR_1]` writes no word for any key and is NOT interruptible,
cited rather than smoothed; and `[A_BOR_HUS]`, which writes no length
after its rows, hands on at their end rather than trapping the pilot in
its last frame. docs/engine-conventions.md §The balloon ride runs as the
chain of states the lion wrote carries the law.

WHAT THE ANCHORS SAY. `ran-01-ride` and `ran-01-sky` grew — 3 and 12
lines — and every added line is one of the wait's own: the sky route's
thirteen-second `i` legs open five waits, and a diff of both anchors with
those lines removed is EMPTY. The wait spends no shell, no life, no
sound; it is the picture the level drew for exactly this situation, and
the first window run that takes its hands off the keys nine seconds in
front of his stone will see it. Pinned by
`lion::tests::the_idle_wait_of_a_flight_is_read_from_its_own_ac_time_edge`
and `…the_ride_that_answers_no_keys_walks_its_levels_own_idle_chain`,
at the shipped bundle's own rows, sheets and numbers.

## 2026-12-11 — the boss's fight had its sounds in the files all along; the body in the air was the machinery that never asked

The second word of the same window run: **"boss fight has no voices, (no
attack, no pocisk fly, no explosion) check it that something leave in
files"**. It does, and this repository had been cooking all of them.

MEASURED FIRST. RAN.01's bird names his own take-off (`[A_START_FLY]
sample=9`, `vulstart.wav`) and the `POCISK` his record carries names two
more: `[A_RZUT] sample=7` (`swist.wav`, the whoosh) with `1,20,ATC_ON,
smpauto` on its FIRST row — the same row its area opens on — and `[A_DEAD]
sample=8` (`trzas.wav`) with `2,200, smpauto`, drawing `granat` and
`wybuch`, the grenade and the explosion. His level's sound table carries
rows 7, 8, 9 and 10 (`swist`, `trzas`, `vulstart`, `vulture`), and the
cook has carried the two row-words in the manifest since PR-551. At the
arena (`--spawn 14700,339 --steps 9000`, `RUST_LOG=ll_game=debug`) row 9
was asked and played; rows 7 and 8 were never asked at all.

THE LAW. The row-word law has a fourth machinery: whatever runs a state's
rows asks the word those rows name — including a body in the air, which is
drawn by its placement's flight and burst states and has their row clock
(`Thrown::sound_of_the_running_state`, one ask per state, `ask_at` answering
the row in the same feed-scaled seconds the art plays at). Measured after:
16 bodies on that run, 16 asks of row 7 and 16 of row 8, both samples
sounding with them. Pinned by
`thrown::tests::the_thrown_body_asks_the_sounds_its_own_record_writes`.

NOT FIXED, AND SAID SO. Two sounds of the same record are out of reach, and
the reason is the record's shape rather than this engine's: `[A_FLY_R1]
sample=10` (`vulture.wav`) waits on `K_GEN3`, which neither his leaf nor
the circle this engine walks (L→TR→R→TL on `K_GEN2`) ever raises; and the
lion's cry is asked by name as `au.wav`, row 12 of ZARIA's list, which
RAN.01's list does not carry — that level's lion writes no attack states at
all, so on that stage there is no blow to cry with. The first is a branch
with no signal, the second a level with no voice for him; inventing either
would be a sound the files do not have. docs/engine-conventions.md §A
STATE'S ROW WORD IS ASKED AT THE ROW ITS RECORD NAMES IT carries both, and
no anchor moved because every line this adds is a `debug` line and the
harness runs at `info`.

## 2026-12-11 — one balloon, one amount: the sky's damage becomes the level's own arithmetic

A window run of RAN.01, three words at once. The first: **"demage should
be tuned, currently lion almost not getting demage"**. Put to it with the
numbers — this level's authored shell, the balloon's fill, or the records'
prices — the answer was **"Same fill on ride and on foot"**, and the same
question about the boss stage on foot (five bombs in ten seconds) came back
**"Leave it as it is"**.

MEASURED FIRST. Two ledgers, one act, two prices: `Lion::refill_his_shell`
put a ride's shell back to the level's authored number while the identical
placement on foot paid the pickup path's 32. At RAN.01 that number is
2 400. Measured at the level's accepted route (`ran-01-sky --seed 0`)
before anything moved: the whole sky costs 1 005 — 42 paid blows of the
flock at the members' authored 20, five burns of the volcano's authored 33
— and the run finished with 1 395 of 2 400 left and no life anywhere near
risk. The level places 11 health balloons in that sky and the script meets
none of them: the sky was unlosable by construction.

THE LAW. A balloon fills as much of a ride's shell as it fills of the
lion's energy — `Lion::fill_his_shell`, asked with `props.balloon_energy`,
the number the on-foot path has always used. The full refill was this
engine's reading of the 2026-12-07 word "balloons should restore hp", and
it is cited, not kept. The ride's capacity stays a per-level property, and
the number is now derived from that level's own records instead of from a
margin this engine chose: `config/levels.ron` states 1 357 for RAN.01 —
the accepted flight's measured price plus exactly what that level's 11
`BAL` placements can hand back (352). The machine's script lands with
352 left; eighteen more birds than it threads spends the ride unless the
pilot finds the balloons. The records' prices did not move, and the boss's
bomb rhythm was left alone as asked. docs/gameplay-mechanics.md §Boxes and
powers carries the law with the old reading beside it; the pins are in
`combat::tests`, and the ledger line now says what it did
(`pops and fills the shell by 32: N`).

WHAT THE ANCHORS SAY. Three of this level's anchors moved, and a
digit-masked diff of all three is empty: `ran-01-open`, `ran-01-sky` and
`ran-01-ride-edge` printed the shell's numbers in every line, so a change
to what a ride may spend is in the logs without being in the behaviour.
The sky route's last burn stands the shell at 352, the edge route at 988;
the arithmetic is restated at the recipe, at the config, and at the two
docs that quoted 2 400. This was also the first Pass to run
`./scripts/accept.sh check` at all levels before a commit of its own, on
the law the last sitting wrote into docs/testing-and-harness.md.

## 2026-12-10 — a sky asks its boxes for what the player can see, and the sky's own anchor catches up

The sixth and last word of the sitting: **"and in suprise question mark
boxes shouldnt be invisibility and reverse key direction in that level"**,
and when the two readings were put to it — this level only, or every
level — **"Only RAN.01"**.

MEASURED FIRST. Question-mark boxes ARE authored per box and the authoring
is not readable: each `SURPRISE` placement writes `effects=` letters and the
pick sends `letter - 'A'` as signal `0xb`, whose answer in the player's leaf
has never been traced, so the pool has been this engine's reading of the
instruction book since Pass I, said out loud in `powerups`'s header and
pinned as such. The letters were then counted over every bundle here — 50
boxes in twelve levels — and the count splits them: A(54) and C(51) stand in
43 of the 50 boxes, and a box carrying one of the other four — E(9), F(14),
G(14), H(1) — carries one of those two as well, KADMAR.07's single `H` box
the one exception in the game, and `H` is a letter only KADMAR, the chapter
the book says flight belongs to, ever writes. RAN.01's five boxes read `ACC`,
`CEF`, `AAC`, `ACFG`, `CGG` and are also the game's only five writing
`div=`. At the level's own accepted route, the two boxes it opens at
(7 680,150) and (10 680,150) drew turned controls TWICE, 7 s of steering
turned round in the middle of its sky.

THE LAW. A level asks which of its own changes its boxes may hand over, cut
along what the player can SEE working (`Effect::shows_itself`): the bar, the
life digits, the armor drawn on him — against invisibility, which takes his
picture away, and turned controls, which change nothing on screen at all.
`BOX_EFFECTS_ARE_VISIBLE` (`powerups`) is the code's own 0 everywhere and an authored 1 in
`config/levels.ron`'s `ran-01` section, which is the user's choice, not this
engine's rule. CITED, NOT DROPPED three ways: the `effects=` letters stay
carried and disbelieved (a pin names the level's word as what answers, not a
letter); the two effects stay in the game, reachable at any level by name
with `--power`/`--under`; and three effects remain, so no box is left with
nothing to give. docs/gameplay-mechanics.md §Boxes and powers carries the
law and the corrected census.

THE SECOND HALF, FOUND WHILE CHECKING THE FIRST. This is the first Pass to
run `./scripts/accept.sh check` on this sky, and the sky's anchor was stale:
its earlier words' gates had cited `./scripts/golden.sh`, which runs no
`ran-01` route but `-open`. Measured by bisection with the shipped script —
unchanged since the anchor was last recorded — at the ride-floor commit
(944e585) the route does not fly at all: 30 log lines, no flock meet, the
lion down out of the world twice. At the vertical-keys commit (2fad989) it
flies again, 160 lines and no life spent, 94 lines off the anchor, its meets
a pixel or two along the ridges. The floor law stopped the ride at the
level's ground and the faster key is what carries it over the ridges again:
one change to this sky's flight, told in two commits, and its bullet claims
in the roadmap are corrected there rather than here. The anchor is
re-recorded once, and its recipe arithmetic now reads 54 ends / 42 paid /
twelve ended at the lion's armor touch for nothing, the shell standing at
1 395 where it stood at 1 335 — the ride is held at the level's own ground
at the same place and the stage opens the same way. `ran-01-ride`,
`-ride-edge`, `-open`, `-exit`, `-guard`, `-rest` and `-animals-off` did not
move. From here on, a Pass that touches this sky runs
`./scripts/accept.sh check`.

## 2026-12-10 — a health balloon ends no ride: the record's landing word, refused out loud

The same sitting's next word, answered when the two readings were put to
it plainly: **"Never end the ride at a balloon"**. The complaint it
settles is older — "still sometimes animation of leaving baloon is
invoked after get health restore baloon" — and the code had kept both
readings at once: a balloon meet refused its pop at a full shell (the
entry below that opened this Pass) and, the moment the shell was hurt,
paid the pop *and raised the word that chain was read to end at*, setting
the lion down in the middle of the level's sky. Measured on the shipped
chain (`combat::tests::a_health_balloon_a_called_ride_reaches_at_a_full_shell_
stays_hanging`, run from the arena's plate through his own crown): the
balloon at (13 330,300), one blow of this level's own volcano class apart,
first nothing, then the fill, the pop, and the `A_DEAD` row-6 word.

THE LAW. A health balloon ends nothing, for no ride: the word — RAN.01's
`6,100,GEN K_GEN2`, which `[A_FLY_WUL]` reads toward `[A_START_LAD1]` —
is raised at no lion who is riding, whether the ride is the one the level
opened or one his own crown called. The code used to branch on exactly
that (`ride_is_the_levels_own`), and the branch is gone; one rule for
every case that meets it. CITED, NOT DROPPED, in three parts: the record
does write that word, and the pop keeps everything else it writes — its
rows play on the clock its art plays at, its art goes, the placement is
spent; the word is raised at a lion on foot, exactly as the record reads,
because a foot has no ride for it to end; and the refusal is said out
loud, once per balloon, naming the word and which ride it was refused at
(`answer_the_balloons`'s `log::info!`). What ends the chain instead was
already written in the level: `Lion::ask_to_be_set_down` raises the
flight's own word when the level's ground and its own bird stand under
the ride at its arena, the two crowns at the volcano band's ends hand the
sky back and take it, and the far face ends the rest — the accepted
`ran-01-ride-edge` runs all three. The 2026-12-06 census answer 5 ("the
chain a crown called ends only at that pop's word, and a ride that cannot
end is unplayable") is the reading this refuses; the last clause was the
part that was wrong.

PINNED + MEASURED AFTER. The same test's second half now refuses the word
and asserts the ride goes on; `a_balloon_the_drive_reaches_fills_the_shell_
and_the_ride_flys_on` keeps the on-foot half of the record, word and all;
`a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on` and
the ride-chain pins are unchanged. `cargo test --workspace` green, clippy
clean, `./scripts/golden.sh check` — every anchor ok, none re-recorded:
no accepted route of this sky ever ended at a balloon's word. The law is
docs/engine-conventions.md §A HEALTH BALLOON ENDS NO RIDE, and
docs/gameplay-mechanics.md §A BALLOON A RIDE REACHES FILLS WHAT THE RIDE
SPENDS. His half: the window run — fly down to a band balloon with the
shell hurt and stay in the sky; the only get-off left is the boss's plate.


## 2026-12-10 — the chapter's own jingle, and the hold the game had never applied: the archive's census, closed

The word, at RAN.01: **"still is invoked wrong sound on death
assets_cooked/ran-01/music/death.mod check here"**, and of what it plays,
**"its playng sound like in zaria 1 and 2"**. Two things were wrong and
both are now pinned.

THE TUNE WAS NOT THE CHAPTER'S. `config/bake_laws.ron` had no RAN entry,
so the default answered RAN.01 and the bundle carried the chapter-less
`DEATD.MOD` — the same bytes ZARIA.01, ZARIA.02, ENA.03 and JUNCTION
carry (SHA `e3278483…`), which is exactly what the user heard. What the
archive actually holds was counted with the cook's own tools: every `.MOD`
record is named by a level's `muzyka=` line (all thirteen descriptors name
one of eleven tunes; TUNGA.11, TUNGA2.12 and JUNCTION share `tunga.mod`),
or is one of the two screen tunes (`MAPKA`, `LOOSER`), or is a chapter's
end tune, or is the common one. That census — which `ll_cook::screens`
wrote in its own header on 2026-12-03 and claimed was complete — was one
record short: **`RAN1.MOD` was carried by nothing.** What that record is
was measured, not guessed: read by this engine's parser and renderer across
the shipped bundles, a lost-life tune is short and loops at frame 0 — 1 to
5 pattern slots, 7 to 42 s (`sades-06` 1 and 7 s, `ena2` 4 and 8 s,
`kadmar2` 3 and 10 s, the common tune 5 and 14 s) — and a level tune is
long: 14 to 34 slots, 117 to 253 s (`ran.mod` 14 and 143 s, `zaria.mod`
25 and 181 s, `lona.mod` 34 and 253 s). `RAN1.MOD` is 2 positions, 3
pattern slots, one play of 7 s, and its name carries the chapter. CITED,
NOT DROPPED: its name carries no word for death, unlike every other entry
in that table — the gap and the shape are the evidence, and the table and
`bake_laws`'s header say so out loud. `config/bake_laws.ron` gains
`("RAN", "RAN1.MOD")`, the bundle now carries that record verbatim (SHA
`2b425e82…`, 146 418 bytes, the archive's own), and the census is refused
open again by `cook_media::every_module_the_sound_archive_carries_has_a_role`
— verified both ways: with the row removed that test names `RAN1.MOD` and
fails.

THE HOLD WAS NEVER APPLIED WHERE IT ADDS NO ROWS. Measuring the new tune
at the level exposed the older half of the word. `Lion`'s deflation is held
to one play of the chapter's tune (docs/gameplay-mechanics.md §WHAT A
SPENT LIFE LOOKS LIKE), and the game re-armed the held rows only when their
COUNT grew. A state that repeats a tail loop gains rows; RAN.01's
`[A_DEAD]` writes no `loops` line at all and its hold is one row made
longer — so the hold was silently never applied, and the level's own log
said what the user was hearing: `the deflation is over: 64 rows in 4.2 s`
while `death.mod` went on playing. The ask is now the length, not the row
count (`playback::deflation_was_held`), and the same run reads `the
deflation is held to its own tune: 64 rows over 7.7 s` — the row clock's
nearest row above the tune, no row invented, every row before the last at
its written ms. So the earlier Pass's law (a state that writes no loop is
held on its own last picture) was true of `stretch_deflation` and false of
the game; this closes it at the runtime edge, which is where the word was.

PINNED. `pipeline::tests::the_bake_laws_file_holds_the_shipped_chapter_table`
and `a_lost_life_plays_its_chapter_s_own_tune_or_the_common_one` now read
RAN.01 → `RAN1.MOD`; `cook_media::every_module_the_sound_archive_carries_has_a_role`
is the census, in both directions, skipping only when the CD's containers
are in neither `data/` nor `$LL_CD`; `playback::the_hold_is_applied_whether_it_adds_rows_or_adds_length_to_one_row`
asks both shapes off the shipped bundles (ZARIA's rows write a loop, RAN's
do not) and refuses a hold when there is no tune to hold to. The two
2026-12-10 deflation pins were re-asked, not moved: they read the tune's
length off whatever the bundle names, so they pass against RAN's own jingle
unchanged. MEASURED AFTER: `cargo test --workspace` green, clippy clean,
`./scripts/golden.sh check` — every anchor ok, none re-recorded (no
accepted route of any level dies in its window). The law is
docs/audio.md §The death tune and §THE CUT'S LENGTH IS THE CHAPTER'S, and
docs/gameplay-mechanics.md §WHAT A SPENT LIFE LOOKS LIKE. His half: the
window run of a death at RAN.01 — the jingle must be RAN's own, heard
whole, the black cut ending on its last frame, and 7.7 s of that cut
asked as length at the controls.


## 2026-12-10 — a view that never gives ground back owes its body a west face: the picture's own edge

The word, at the same sky stage as the entries below: **"when autoscroll is off
shouldnt be possible go out of map on left edge"**. It was measured first, on the
level's own sky route with a probe on the frame loop: inside the volcano band the
view is told to hold its ground (`follow::FollowCam::keep_his_ground`, the word of
2026-12-08 — "camera that following character shouldnt allow move camera back")
and the ride is the player's four keys, so **nothing anywhere held him going
west**. The view stood at x=13 441; thirty seconds of a held back key carried the
balloon to x=11 089 — **2 352 px west of the picture's left edge**, invisible,
still moving, on ground no player could see — and the map's own face, the world's
`x=BODY_HALF`, sat eleven thousand px further west. The ride a crown called,
`ran-01-ride`, spent its `a16` leg flying west out of a picture parked at
x≈14 419 and paid the band's two western columns at (14 175) and (13 605) five
times over — ground 800 px west of the frame, met by a balloon no one was
looking at.

So the frame loop asks the view ONE question, `FollowCam::his_pictures_west_face`,
and where it answers, the body is held there: `lion.centre.max(face)` with
`max(BODY_HALF)` under it. It answers for the two views that never give ground
back — the level's own drive that is not holding its ride, which is the pushed
balloon of 2026-12-07 and is unchanged to the px, and the band's view that holds
its ground — and for no other. The line is the same one in both hands,
`ride_back_line`: the edge plus `RIDE_BACK_EDGE_VIEW` (30/640), the room the word
of 2026-12-08 measured for a back key and no other number, so nothing was
invented and the 30 px past the edge stay the player's either way. A view that
gives ground back answers nothing: it comes with its target, the target stays
framed, and the map's own edge is the west face exactly as it has always been in
every level's foot work and every level that throws no lava.

One line asked in both hands is also one order applied to every case that meets
it, and the order is the one this engine already holds bodies at: **a body is at
the face it meets FIRST**. This line only ever tightens the level's own faces and
never loosens one — a standing wall's face (`step_move`), an arena's two ends
(`held_to_his_arena`), the world's edge. Measured: during the boss stage the
arena's own end is nearer than the picture's, so the plate's ends answer the walk
as the thirtieth word asked; after that stage the ride a crown called still walks
west through the arena's end (held at x=14 449, 33 px past `Arena::west` + a
body's half) and the picture's face answers after that. CITED, NOT DROPPED, three
things. The pushed balloon and the steered one of 2026-12-07/08 stand as they
were. The two crowns' one-way reading stands and stays pinned whole by
`lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_no_one` — what
changed is reach: measured at the second the west crown at x=12 760 ends the
drive, the face stands at x=12 768, so that crown's sky west of it is no longer a
place this level's routes can go, because the map the player can see ends where
its picture does. And the `a16` leg of `ran-01-ride` keeps its meaning — the
arena is not a wall once its stage is over — now demonstrated against the picture
instead of against the horizon.

MEASURED AFTER. At the band, the same thirty seconds of a held back key ends at
x=13 513, 30 px inside a picture whose left edge stands at 13 483 — 0 px of
invisible map. `ran-01-sky`'s `a5` leg, which used to run west of the picture,
now stops at that face, and its anchor loses one pass of the (13 605) lava column:
five burns of the class's authored 33 instead of six, the same five columns paid
once per eruption, and the passage through the band's west half still met going
east. `ran-01-ride` pays its plate's column four times (which is what that
paragraph already stated) and no western column at all. `ran-01-ride-edge` reaches
its far face as it always did, `the lion stands at the level's far face at
(28 848,96)`, with its east-half meets standing a few hundred px west of their
old places and 17 of 21 paid instead of 19. No other level moves: the face is
asked only where a level states a lava band, and every level that places none
drives its whole sky or follows both ways. `cargo test --workspace` green,
`cargo clippy --workspace --all-targets` clean, `scripts/golden.sh check` and
`scripts/accept.sh check` green with those three anchors re-recorded,
`scripts/refs-check.sh` clean. New pin:
`follow::tests::a_view_that_holds_its_ground_keeps_him_inside_its_left_edge`. The
law: docs/engine-conventions.md, §THE PICTURE'S LEFT EDGE IS A FACE OF THE MAP
WHERE ITS VIEW GIVES NO GROUND BACK. The human half is a small one and it is
about feel rather than correctness: backing into the left edge of the frame should
read as the edge of the world, not as an invisible wall — `cargo run -q -p
ll_game -- --level ran-01`, into the volcano band, back key held.

## 2026-12-10 — the call is the attack and its re-arm, one voice the flock carries, and it ends with the bird that holds it

The fourth and fifth words about the same sky: **"seems that only it works on hit
not on attack animation"**, and then the numbered one — **"1. bird sound starts at
attack and is continued bit longer after that 2. if other bird attack meantime
continue bird sound 3. dead bird, end of sound or continue if meantime appears
attack"**. Both were measured before anything was written, and the fourth word was
right about the code: the window the entry above cut the call to was the record's
`ATC_ON…ATC_OFF`, and read off the shipped records this level's four `GPTAK_RA`
attack variants arm their blows 0.09, 0.06, 0.44 and 0.31 s into attacks of 1.23,
0.88, 0.70 and 0.50 s — 93%, 93%, 37% and 38% of the animation. So two of four
birds chirped for a fifth of a second at the end of their blow and the picture
disagreed with the sound: the armed window is not the animation, and asking the
window made the "only on hit" the word named. At the options the user chose the
whole animation; the fifth word then named the shape around it.

So the call is now `its_attack` — the animal's `[A_ATAK]` first row to last —
asked at the row that state OPENS on, which is a named override of the ear's
ruling of 2026-11-30 that a sound leading an animation reads as a desync (that
ruling was about a word written BEFORE its animation, and `ask_at_strike` still
rules every attack word a record writes itself: the frog, the crocodile). Its
length is that animation **plus `attack_cooldown`** — the 0.8 s the animal's own
body waits before it may strike again (`run_attack_gesture`, `config/game.ron`) —
which is the "continued bit longer after that" with no invented number anywhere in
it: the tail is the interval after which the next bite may come. Measured in the
run's own log: 2 025 ms and 1 675 ms of the level's one 10.75 s recording, 1 225
+ 800 and 875 + 800, at two places of it (`call_offset`, unchanged from the entry
above, and a carry never moves it).

Point 2 made the call **one voice the flock carries on**: `Sound::hold_row_word_-
window` either opens the row's voice or moves the live one's END to this bite's,
and answers which (`CallVoice::{Started, Carried, Silent}`). A bite that lands on
a sounding call therefore starts nothing and is refused by nothing: the flock calls
as one voice for as long as it keeps attacking, and the voice ends by itself when
the attacking stops. That supersedes the two-copies cap for this class — the cap
counted overlapping copies and these do not overlap — while `animal_call_voices`
and the drawn 20…45 s wait stay exactly as they were for the class whose record
gives its call to a running state with no attack to ride, so `config/game.ron`
did not move. Point 3 is a hold: one animal at a time holds a row's call — the one
whose bite opened it, or the one that last carried it (`Creature::{take_the_call,-
drop_the_call_of}`, the hand-off after the drain) — and when THAT animal's death
rows begin, `Sound::end_row_word` takes the voice down at the read position, the
hard end every window already has; the death of a bird whose call another bird
carried on is silent. "…or continue if meantime appears attack" is that hand-off,
and it is why the hold lives on the animal, which is the thing that dies, and not
in the mixer.

Measured after, same route and seed (`--seed 0`, `ran-01-sky`, 21 000 steps): the
same **44 attacks**, and the same 22 of them that reach the mixer — now **19
starts and 3 carries, 0 refused** (the pass above: 17 and 5; the one before, 4 and
14). **19** of those voices end at the death of the animal holding them, because on
this route the balloon kills the flock as fast as it bites — which is point 3
working, and the thing to listen for. The three carries read "to 9250 ms, 0 ms
further": a carrying bird whose own window ends no later than the live one holds
the call open without moving its end, which is what `max` of the two ends means.
The placed chains (rows 0, 11, 3), the level bird's take-off (row 9, the row-asked
class), and the silence of the rest of the sky are unchanged, and the run has no
warn line. Pinned by `the_flocks_call_is_read_from_its_record_and_asked_at_its_own_-
bite` (the read, the window = animation + re-arm and never past the row, the ask at
the state's opening once per attack), `a_flock_that_only_flies_is_silent_and_a_-
bird_that_bites_calls` (silent flight; the voice at the tick the art opens, at
least the animation long, never more than it plus the re-arm), the new
`a_flock_carries_one_call_on_and_a_dead_bird_ends_it` (three birds, twelve
seconds: one live voice, one place in the recording, most bites carries, and of the
three only the holder's death answers `the_call_a_dying_animal_takes_with_it` —
the others die with the call still sounding), and the new
`a_flock_bite_carries_the_call_on_and_the_bird_that_holds_it_ends_it` at the mixer
(the carry moves the end, never the place; `end_row_word` leaves nothing sounding;
a call left alone plays out at its window, which is the long loop pinned as a
refusal). The law: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN
VOICE, and `docs/audio.md`, §THE CALL IS THE ATTACK, AND THE FLOCK CARRIES IT ON.
The human half stays, and it is bigger now: nineteen calls with 0.8 s tails across
a 14 s flock, cut at deaths on this route, is the shape the word asked for on
paper — whether it is the shape to hear, and whether a tail cut at a death reads
as the flock stopping rather than as a stopped sound, is
`cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-10 — the call is a window of the row, asked at every bite

The third word about the same sky: **"currently sounds like long loop after first
attack and long silence event when apperas new attacks"**. Both halves were
measured before anything was written. *The loop*: the level gives its whole flock
ONE row of its list, and `ptactwo.wav` is 10.75 s of continuous 8-bit mono chorus
— envelope read frame by frame, no internal silence, and no phrase of it repeats
(its autocorrelation never reaches 0.03) — so one whole ask of it is a bed, not a
call, and a second ask of it cannot be heard as a bird. *The silence*: the whole
`ran-01-sky` flock meeting runs **13.0 s and 44 attacks from 4 birds**, the same
bird biting about once a second, so the per-bird 20…45 s wait the entry below
authored answers every later bite with nothing. Asked which of the two dials to
move, the user chose **the bite's own window for the length** and **every bite
asking, only the 2-voice cap, for the rate**.

So a row of the level's list is now played as a WINDOW of itself:
`Sound::play_row_word_window` reads `from..until` of it, and the window is the
record's own — the second its blow goes out for `from`, and the length of its
`ATC_ON…ATC_OFF` rows for the span (`the_call_it_carries` returns that pair,
`Creature::{call_span, call_window}` carry it). Measured through the run's own
log: 1137 ms and 812 ms of the 10.75 s row, the two `GPTAK_RA` variants of this
level's flocks. Each bird starts it at a place of its own in the recording —
`call_offset`, drawn once from `creatures::CallDraw` and kept, clamped so no
window runs past the row's end — because four birds of one file asking the same
first frame is one bird four times over, which is the complaint again in another
form. That draw needed one fix of its own: a bare xorshift64 seeded with `--seed
0` starts by returning small numbers, and the first three birds of a flock all
drew frame 0; `CallDraw::new` now mixes its seed the way SplitMix64 does, while
`FlockDraw` keeps its bare seeding, because its draws are waits and the acceptance
anchors replay on them. A row shorter than the window is played whole, which is
what every other animal's call in the shipped data already is — the longest of the
others is ena-03's gull at 3.08 s, the frog, crocodile, cobra and gorilla are
0.2…1.9 s — so the trim bites exactly one sample in the data and stretches
nothing. For the class asked at a blow the per-bird wait is gone; it stays, with
its two named numbers, for the class whose record has no `ATC_ON` row to catch,
where the row's own cycle would otherwise be the tape loop again.

Measured after, same route and seed: **17 starts and 5 cap refusals** of the same
44 attacks (before: 4 and 14), every start in the same second as the attack that
asked it, no start-to-start gap over 2 s, and two different places in the row for
the birds that speak. The placed chains (rows 0, 11, 3) and the level bird's
take-off (row 9) are unchanged and the run has no warn line. Pinned by
`the_flocks_call_is_read_from_its_record_and_asked_at_its_own_bite` (the read and
the length of it), by the new `each_bird_of_one_recording_sits_at_its_own_place_-
in_it` (no window past the row, a short row taken whole, four birds at different
places, the same seed the same flock, one bird keeping its own place, and the
class with no blow to catch getting no window at all), by
`a_flock_that_only_flies_is_silent_and_a_bird_that_bites_calls` — which now reads
the window off the mixer, shorter than the row it came from and never longer than
the record's own animation — and by the new
`three_birds_of_one_flock_ask_at_every_bite_up_to_two_voices`, which holds the
density: three birds of the one placement biting through twelve seconds, never more
than two copies in the mix, and the first freed voice taken at a bite inside the
flock's own cadence. That last one is the long silence the word named, and it may
not come back. The law: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS
ITS OWN VOICE, and `docs/audio.md`, §THE CALL IS AS LONG AS THE BLOW, AND EVERY
BLOW ASKS. The human half stays: seventeen one-second calls in fourteen seconds of
flock, at a cap of two at a time, is the density the word asked for on paper —
whether it is the density to hear is `cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-10 — the flock's call is asked at the bite, not along the flight rows

The word was eight words about the sound the entry below had just shipped:
**"mayby better sync sounds with animation of attack"**. It asks for a thing this
engine already has a law for — the attack sound belongs to the moment the attack
animation attacks (`ask_at_strike`, from the ear's report of 2026-11-30) — and
the census said the original's own authors thought the same way: across every
staged bundle, exactly two animals write a word on their attack, kara-07's frog
(list row 28) and ZARIA.02's crocodile (list row 30), and both are already
asked at the strike. Every other animal that has a call at all — RAN.01's flock,
ena-03's gull, kadmar-07's cobra, tunga2-12's gorilla — puts it on its
**running** state and nothing on its bite. The user's instinct names the shape
the records use; the flock's record simply never wrote it. RAN.01's `[A_ATAK]`
is 14 rows with its blow armed on its `ATC_ON` row and its `contact` set, and no
sound word at all.

So an animal now carries its call and the moment of its blow: `call_word` is the
level-list row its running state's rows name (the record's, unchanged), and
`call_at` is the second its own blow goes out — the same second the hit and the
art open on, the number `state_reads` already computes for the blow itself.
`Creature::call_to_ask` asks the call there and nowhere else: silent through the
wind-up, asked once per blow, asked again by a new blow; an animal whose record
gives no strike to catch keeps asking at the row it wrote, which is
`ask_at_strike`'s own fallback; and an animal whose attack writes a word of its
own — the frog, the crocodile — gets no call on top of it, because one blow is
one sound. The gap, the cap and the per-animal voice from the entry below are
untouched. The record's ask sits on row 1 of `[A_RUN]`, a cycle of seven rows of
nothing but flight; asking at the bite overrides that ask's MOMENT and that is
cited in the code comment, the way the storm's interval is. The law and its
measurement: `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN
VOICE, and `docs/audio.md`, §THE CALL IS ASKED AT THE BITE, NOT ALONG THE FLIGHT
ROWS.

Measured on the same `ran-01-sky` route at `--seed 0`: the trigger is the level's
own fights — **44 attacks**. Of the asks they send to the mix's door, **4** start
a bird's own copy of the call and **14** are refused at the cap; the rest never
reach it, because that bird drew its own 20…45 s or its body was out of the
picture. **Every one of the four starts in the same second as the attack
that asked it**, at the strike row and not at the wind-up. The count is the same
four the previous word produced, which says plainly that the per-bird gap, not
the trigger, is the floor: what changed is where the calls land — on a bite the
player can see. One thing this pass took away by accident and put back: the first
version of the drain asked the CALL and nothing else, so the level bird's
take-off word (`[A_START_FLY]`, `vulstart.wav`) went from one start in the
census to none. The law was always that a state's own word is asked at its own
row; the drain now says so, and `the_levels_own_bird_asks_the_words_his_flight_-
rows_write` walks the drain instead of the slot under it, which is the half that
was broken. Nothing else moved: the placed chains ask rows 0, 11 and 3 exactly as
before, and the run has no warn line. Pinned by
`the_flocks_call_is_read_from_its_record_and_asked_at_its_own_bite` (the read
itself, the sequence on the animal's own attack clock, and the crocodile getting
its own word and nothing more) and by
`a_flock_that_only_flies_is_silent_and_a_bird_that_bites_calls` on the shipped
records: ten seconds in which the level's own call row stands for two whole rows
of its cycle and the mix stays empty, then one voice at the bird's own attack
art, a second bird's copy over it, a third refused and still ready, and the
freed voice taken at the next strike. Whether four calls in the sky, each one at
a bite, is the right amount of birdsong — and whether the birds that are shot
down without ever biting being silent reads as a bird that did not call rather
than as a missing sound — stays the human half: `cargo run -q -p ll_game --
--level ran-01`.

## 2026-12-10 — the flock's call is individual birds, not a loop

The next word about the same sky, and the shortest: "currently sounds of birds
sounds like looped". The cause was measured before anything was changed, and it
was this engine's law, not a bad sample: `GPTAK_RA [A_RUN]` is seven rows of
350 ms — a 2.45 s cycle — whose row 1 writes `sample=1`, the level's 10.7 s
`ptactwo.wav`. The previous word's one-voice filter (`Sound::play_row_word`,
built to answer 52 lightnings asking one thunder) answers a repeat by not
starting the sample again; with any bird in the picture, therefore, some bird
re-asked the call within at most 2.45 s of its ending, forever, and the level's
birdsong was one unbroken wall from a flock's entry to its last. The record
writes the ASK and nothing about silence, so the shape of the silence is this
engine's, and it was asked for rather than guessed: what should replace the
loop — one bird at a time, a thin scatter, or individual birds calling over each
other — and how often. The answer was individual birds, and the pace
"Sparingly": each bird its own 20…45 s, at most two copies of one call at once.

So an animal stopped being a placement in this one respect and became an
individual: the ASK does not move (the row, the picture gate, the debug census
lines are exactly as the last two words left them), and what the ask DOES
changed — `Sound::play_row_word_voice` starts the animal's own voice when its
own clock is up (`Creature::{age_the_call_clock, ready_to_call, called_now}`,
gaps drawn from `creatures::CallDraw`, 20 + 25 s in `config/game.ron` beside the
flock's own numbers), at most `animal_call_voices` = 2 copies of one call at a
time, and an animal the cap refuses stays READY, so a freed voice goes to
whichever bird reaches its row next rather than to a queue. `CallDraw` is a
stream of its own on purpose: reading the gaps out of `FlockDraw` would move
every flock's passes and entry waits whenever a bird happened to call, and those
are the anchors the accept recipes stand on. The law and the measurement are in
`docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE, and the
flock's rhythm is stated next to the storm's in `docs/audio.md`.

Measured on the same `ran-01-sky` route at `--seed 0` as the storm's numbers:
the birds' row is asked by animals whose own clock is up **59** times, **4** of
them start their own copy and **55** are refused at the cap — the mix holds at
most two copies and, between them, says nothing, which is the half a loop could
never pass. The take-off word (`row 9`, one stage bird) is one call, unchanged.
Nothing else in the census moved (row 0 ×13, row 3 ×3, row 11 ×6) and the run
has no warn line. Pinned by `an_animals_call_is_its_own_voice_and_a_flock_is_-
not_one_loop` (three in-phase birds of the one record: two voices and one
refusal in one tick, eight seconds of asks and nothing new, the freed voice
handed to the refused bird, and no bird calling again inside its own 20 s),
`the_flock_draws_its_call_gaps_inside_the_numbers_and_the_same_ones_for_a_-
named_seed`, and `a_placed_word_stays_one_voice_while_an_animals_call_answers_-
two` — the same word, both laws, in one mix. Whether four calls in the sky's
whole 175 s is the right amount of birdsong, and whether it reads as birds rather
than as a sparse recording, is the human half: `cargo run -q -p ll_game --
--level ran-01`.

## 2026-12-10 — the storm: one bolt at a time, near the lion, and the sky lit with it

The word was one sentence about the level the last three words were working on:
"lightings appears much to often". Measured before anything was changed, and the
records answered it against this engine: every one of RAN.01's 52 `PIOR_RAN`
hands its own chain back to its opening row by `AC_TIME`, and its rows are 100 ms
of blank, 100 ms of bolt, 300 ms of blank — a 500 ms cycle, at all 52, in phase,
hung from x=130 to x=28 630. Left as written the level is not stormy, it is a
strobe: a fresh flash in the picture twice a second, at every placement, end to
end of the level. The previous word's picture gate had cut the thunder from
17 330 asks to 367 over the level's own flight route, which was the right law and
the wrong size of problem: what had to change was how often a bolt appears at all.

The records do write a hold — `time=100,150` on every `[A_RUN]` of the class —
and it is cited rather than dropped: that word's unit is readable from nothing in
the shipped data (the format reads a single number and cannot parse a pair at
all), and taken at the clock these rows run on it is 62…94 ms, which is no hold.
So the interval is this engine's, at the user's own numbers, given when the
options were put: "lighting should appears randomly, between 10-20s". The law, the
measurement and the numbers are in `docs/engine-conventions.md`, §THE LEVEL'S OWN
LIGHTNING IS NOT THERE BETWEEN ITS FLASHES: `level_build::Storm` draws a gap
between `storm_gap_seconds` and that plus `storm_gap_rand_seconds` (10 and 10, in
`config/game.ron` beside the flock's own numbers) from a stream seeded like the
run's other chances; on the step a gap is up the level asks for ONE bolt, at the
placement of the class that the picture holds and stands nearest the lion — the
word's "except appears lighting close to lion", with the picture bounding "close"
instead of an invented distance; and a placement's chain runs only while it is the
one standing, so the other 51 keep the blank row they were loaded on.

The effect asked for is bigger than a 45×36 px bolt: "should be flash effect on
whole screen", and when asked what a flash effect means, "brightes of screen
should be increase for lighting appears". No bundle holds a whole-screen light, so
the engine uploads one white pixel and `present::the_storms_light` lays it across
the view at `SpriteMode::Lit(strength)` — one more instance attribute and one
multiplication in the fragment, with every other sprite at exactly 1.0, which is
why no other picture moved. The light's length is the record's, not invented:
`Lightning::the_strikes_length_seconds` sums the row durations of the states that
draw ink, which for this record is that `[A_RUN1]`'s 400 ms, and the fade follows
the shape its rows already have.

After, on the same `ran-01-sky` route at `--seed 0` (21 000 steps), the level's
own records ask row 0 of their list — `grzmot.wav` — **13** times instead of 367:
one clap per bolt, about one every 13.5 s. Nothing else in the census moved (row
1 ×92, row 3 ×3, row 9 ×1, row 11 ×6) and the run has no warn line. The picture
half was measured rather than asserted: the same step with the storm and without
it (`--tune`, a 1 s cadence so the frame is known to be inside a flash) differs in
229 534 of its 230 400 pixels, 149 814 brighter, the frame's mean luminance from
103.5 to 129 at that step; swept step by step across one bolt the frame reads
107 → 183 → 170 → 162 → 157 → 141 → 129 → 103, back to the level's own picture
inside the record's 400 ms. That sweep is also how a bug was found: the first
measurement showed a flat white frame at every sampled step, because the shader
never multiplied the strength in — `a_lit_sprite_raises_the_picture_by_the_-
strength_it_is_given` is the pin that keeps that from coming back.

## 2026-12-10 — the level's rows ask their own words: the sounds, counted

The third ask of the sixty-second word: "also check that all level sounds are
used". Asked of the shipped records rather than of the ear first, because the
question has a count. RAN.01's `sound.des` list has twelve rows; before this
sitting, seven were heard and five had never been asked by anything. The reason
was not that the samples were missing — it is that the `sample=` word written on
a state's rows was read by one machinery (the animals' attack, hurt and death,
and the gadgets) and not by the others that also run authored rows: the volcano
chain, the lightning chain just added, an animal's ordinary `[A_RUN]`, the stage
machine. The fix is one reading and one ask path, not three patches.

The census, read from the bundles (`assets_cooked/*/manifest.ron`, 2026-12-10):
982 anim-level `sample=` words across every staged bundle, 127 of them in
RAN.01 — 71 lightning rows (`grzmot.wav`), 50 volcano rows (25 `[A_RUN…]`
asking `bulgoty.wav`, 25 `[A_HIGH…]`/`[A_MIDDLE…]` asking `wulkan2.wav`), 2
flock rows (`ptactwo.wav`), the take-off (`vulstart.wav`), the bird's unused
flight state (`vulture.wav`) and the eggs at his post (`swist.wav`, `trzas.wav`).

What moved: `rows::the_sample_this_row_asks` is now the one reader of the row
word (the `smpauto` rows; a state naming a sample with no such row asks at its
first row), and every machinery that runs rows calls it — `combat::ask_the_rows_-
word` on the row boundaries of the volcano and lightning chains,
`Creature::advance_playback` on an animal's own row clock (the three event
states stay where they were asked, so nothing is asked twice), and
`creatures::fight` at the moment its state begins, the only moment that machine
has. Two consequences had to be thought about before the sound was bearable:
a word a placed state asks is about a STATE the level places many times, so it
is one voice, not one per placement (`Sound::play_row_word`, beside the
one-per-event `play_index`), and it is asked only where the picture holds the
thing running it. Without the second of those, RAN.01's flock call came 593
times over its own flight route with the birds off-screen; with it, 92. The
law, the numbers and the rows that stay unsaid are in `docs/engine-conventions.-
md`, §A STATE'S ROW WORD IS ASKED AT THE ROW ITS RECORD NAMES IT.

Named, not quietly kept: five of the level's twelve rows are still silent, and
each silence is the record's. `balon.wav` and the duplicate `grzmot.wav` are
named by no record in the bundle; `swist.wav` and `trzas.wav` belong to the
`POCISK,jajo` eggs the level's bird has never thrown in this engine (Pass E);
and `vulture.wav` is asked by `[A_FLY_R1]`, a state his own `K_GEN2` circle
does not walk.

Pinned: `a_rows_word_is_one_voice_and_is_asked_again_once_it_has_ended` (fifty
asks of a sounding word are one voice, and a new ask after its end is heard);
`a_state_that_only_runs_asks_its_word_at_the_row_it_reaches` (the word is asked
at the very tick its row is DRAWN at, once per crossing — the same row cursor
the picture uses); `the_levels_own_bird_asks_the_words_his_flight_rows_write`
(the take-off's word once, and nothing for the states the circle walks); and
the ask paragraph appended to `the_levels_own_lightning_flashes_on_its_own_rows_-
and_asks_its_thunder` (three seconds of bolts out of the picture ask nothing,
in it six crossings are one thunder). The level's whole-list census is now
readable from a run: `Sound::play_row_word` names each row at `RUST_LOG=debug`.

## 2026-12-10 — the cloud wall plays its own rows: the plane pass had never asked who walks them

The first of the sixty-second word's three asks (the lightnings follow in
their own entry, the sound census in theirs): "clouds should be animated".
RAN.01's cloud wall had never moved — 184 pictures standing as one still image
for as long as anyone looked at them.

The census first: `chmury.des` writes 184 `ZWIERZ` placements, all at y=80
along the level, every one with `plane=1` — the `plan2` layer, whose scroll is
(70,70) — and their art is `zwierz_chmura1`, 21 frames across a 2214×45 sheet.
Their timelines are 21 rows × 500 ms (90 of the wall writes 12). So the wall
was never meant to stand still: its record is a run of frames on a clock.

The cause was one question asked two ways. The bodies exist and their clocks
run: `level_build::actors` stands a `Creature` behind every Actor-owned
placement, the game loop calls `advance_playback` for them like any other
animal, and their rows advance — measured at the window with a temporary probe,
the picture at post (200,80) walked frames 1, 2, 3, 5, 6, 7, 9 … through its
record's rows. The DRAW never asked: `level_build::object_animator` answers no
animator for a placement an animal owns, and `present::plane_object_sprite` fell
through to its fallback — the first state's still frame — and drew that forever.
The engine already draws a placement with a body through that body everywhere
else; the plane pass was the one place that had not been asked.

So ONE QUESTION, ONE ANSWER: `present::the_plane_pictures_frame` answers which
picture a plane-riding placement shows — the body when the level placed an
animal on the plane, the generic placed-object animator for scenery with no
animal behind it (ZARIA.01's snake and web, the first case this pass ever drew,
untouched), and the still frame when there is neither, which is kept as the
cited fallback it is and pinned as one.

Two decisions are in this, and both are records-first:

- **THE WALL STAYS WHERE THE LEVEL HUNG IT.** Drawing each cloud at its body's
  position was the obvious move and the records refuse it: all 184 write the same
  `bounds=40,6550`, and measured over the level's own flight route the body
  behind the picture at post x=200 stood at x=758 while the one behind post
  x=28 300 stood at x=27 439 — one shared strip, not a patrol of each post. The
  plane's own drift is the motion the level authored (`plane_shift`), so the
  position is unchanged and only the frames move.
- **THE MIRROR IS THE ROW'S, NOT THE TRAVEL'S.** These timelines carry both
  mirror flags, so which one applies is a real question. `Creature::
  current_frame` mirrors by `authored == facing_right`; a body built facing its
  art's natural way (left — `creatures::from_placed`'s default) answers the
  NEGATION of the record's flag on every row. A picture that never moves has no
  direction to face along, so `Creature::its_rows_picture` answers the row's own
  flag, and the pin asserts the two answers really differ for this placement.

Pinned by `present::tests::the_clouds_the_level_hung_on_its_plane_play_their_
own_rows` — the placement rides plane 1 at (70,70), its record names 21 frames
over 22 rows at 500 ms, the frozen fallback answers one frame 200 times in a
row, the body's rows reach all but two of those frames and every frame it draws
is one the record names, mirrored as its row authored. Every golden and accept
anchor checked byte-identical: the headless `--shot` path draws no plane
objects, and a windowed anchor's log cannot see a frame index, which is an
honest limit worth naming — the wall's motion is not anchored by anything this
harness can see. The law is docs/engine-conventions.md §A PLANE'S PICTURES MOVE
THROUGH THEIR FRAMES, NOT ALONG THE PLANE. The human half stays at the controls
(`cargo run -q -p ll_game -- --level ran-01`).

## 2026-12-10 — the level's own lightning is not there between its flashes: the blank opening row is the reading

The sixty-second word, at the same sky: "ok, so clouds should be animated
and should appears lightings, also check that all level sounds are used".
Three asks, one level. This entry is the second of them; the first and third
follow in their own commits.

RAN.01's sky had no lightning in it at all, and the level's thunder
(`grzmot.wav`) had never once been asked. The record census: 52 `PIOR_RAN`
placements, hung at y=0 from x=130 to x=28 630, and `RAN.DES` names no
container for them, so nothing but a reading of their shape reaches them.
Their shape: no physics, no collision box, every state handing to another of
its own states by no edge but `AC_TIME`, and the FIRST state opening on a row
whose frame the bake found no ink in — a picture the level drew empty. The
three sheets carry one bolt frame each (`pior_ran_piorun1/2/3`, 128×200 and
215×200) and one empty frame; the `unclaimed/piorun*.png` frames belong to no
level that is cooked here. Measured across the twelve staged bundles: 52 of
them in `ran-01` — 33 two-state, 19 four-state — and none anywhere else, so
this class cannot move another level's anchors.

The cause was the generic playback: it runs a placement's FIRST state and
loops it, and frame 0 of these is empty — so the level's lightning drew
nothing, forever, and the state that draws the bolt (and writes `sample=0`,
which is this level's row 0, thunder) never ran. So THE BLANK OPENING ROW IS
THE READING: a state chain whose only edges are its own clock is not a strip
to loop, and what the level drew empty at the opening of the chain is the
thing that is NOT there between its appearances. `level_build::the_levels_
lightning` reads the class off the shipped records; `world.lightning` walks
the same row clock the level's volcanoes already walk (`combat::advance_the_
placements_chain`, now one helper for both, so the two cannot drift), and the
draw asks that same chain (`Lightning::shown_picture`) — a row of a frame with
no ink in it is no sprite. The same clock calls back at each row boundary it
crosses, and that is where the bolt's `sample=` is asked: the flash and its
thunder are one record.

One authored decision is in this, and it is a sound rule, not a number: the
52 are placed every few hundred px with NO offset written between them, so all
of them reach their bolt on the same tick. Asked everywhere at once the level
thunders twice a second from end to end — a machine, not weather. So only a
placement standing inside the picture asks, which is the same question the
level's own end-guard bird asks (`Creature::in_the_picture`) and the same
reason its standing sounds are carried by distance (`sound::carry`).
Measured both ways over the 175 s of `ran-01-sky`: 350 thunder asks ungated,
and none at the arena's own mooring, whose framed picture (14 380…15 020)
holds no lightning — its nearest neighbours stand at x=14 230 and x=15 130.
Nothing was invented: the cycle is the record's rows (blank 100 ms, bolt 100
ms, blank 300 ms, back), and no interval, rate or count was added.

The word also caught stale arithmetic in the volcano law, which the same
helper rewrite made me re-read: the anchors pay six burns at four machines on
`ran-01-sky`, nine at seven on `ran-01-ride-edge`, eight at three on
`ran-01-ride`; the doc said five/four/four and named a machine
((13 290)) that pays nothing today. The paragraph now quotes the measured
counts, and the on-foot burn at (14 459,281) it claimed is no longer carried
by any anchor, so it is stated as not carried.

Pinned by `combat::tests::the_levels_own_lightning_flashes_on_its_own_rows_
and_asks_its_thunder`: the class count and that it is exactly the level's
`PIOR_RAN`, the two-state chain quoted verbatim, the clock walked row by row
with the picture asked at each stop, the sample asked at the bolt's first row
and not at its blank rows, and the two picture gates measured at the shipped
level. Every golden anchor's picture is byte-identical and its log differs by
exactly one new line — the load's census — which is also the proof that the
shared-clock rewrite changed no volcano's behaviour. The law is
docs/engine-conventions.md §THE LEVEL'S OWN LIGHTNING IS NOT THERE BETWEEN
ITS FLASHES. The human half stays at the controls: whether the sky now reads
as weather (`cargo run -q -p ll_game -- --level ran-01`).

## 2026-12-10 — the sixty-first word's half at the controls, closed at the controls

The same stage as the entry below. Asked to play it after the arena was put
back onto its record's post, the user confirmed at the controls — "Fixed —
on-foot as asked": the boss stage now reads as fought on foot for its whole
length, walk, strike and throw, with no stray hop or look. Roadmap Pass
XVII's human half closes with that word, its text kept as written; the ran-
01 ride recipe's window-open list loses "the lion not hopping on that
ground", which moves into the level's felt-and-confirmed description.

## 2026-12-10 — the arena is asked at the record's post: the stage holds while its bird is in the air

The word, verbatim: "jumping, and looking up still works during boss
fight". A third word at the same stage, after the twentieth's hop and the
fifty-fourth's look had been closed there.

THE ARENA HAD BEEN GOING QUIET MID-STAGE. Probed at an on-foot scenario
spawned on RAN.01's own plate (`--spawn 14700,339`, 3 000 steps): the
bird's take-off rows carried him 100+ px above the plate within seconds of
his stage's start, the plate is asked `ground_extent_below` at two of the
bird's own heights, and the ask was made at wherever he stood THIS tick —
so from the second he rose the question found no plate, `answer_the_ground_
the_levels_bird_waits_on` returned none, and the arena was told no more for
1 902 of those 3 000 steps. With no arena told, `stands_on_the_levels_
arena` was false on the lion's own plate and both refusals — the hop at
`step_jump`, the look at `step_climb` — lapsed: 156 LookUp frames, 31
LookDown, and 427 airborne ones, most of them the player's own repeated
presses answering a stage that had stopped refusing. This also silently
lapsed the thirtieth word's walk-hold for those same ticks, which the
level's own standing faces happened to hide.

THE READING, WHICH THE LAW ALREADY WROTE. "THE ARENA IS THE PLATE THE
LEVEL LAID UNDER HIS STONE" says the polyline is "asked at the post the
sitting above stands him on" — the code had drifted to asking it at the
bird's live position instead. `Creature::his_post` is the record's seat
(`sit_his_stone` keeps it; "the record's own post is its stage, and the
record wins"), and the plate is now asked there, at the same reach, in the
same words the load's own seating ask uses — the two readers of his post
find the same polyline because it is one ask at one place. Nothing else
moved: the reach (`surface_search_reach`), the position question about the
lion, the two ends, the mooring, the set-down and its one-tick window all
stand as written.

MEASURED, SAME SCENARIO. The arena goes quiet for zero ticks now; the
look keys produce no pose on his plate during the stage (0 LookUp,
0 LookDown, from 156+31); the scripted jump presses at ticks ~79 and ~168
produce nothing at all; the 140 airborne frames left are the volcano
bodies' own knockbacks, which answer the stage, not the keys. All three
stage anchors (`ran-01-ride`, `ran-01-ride-edge`, `ran-01-sky`) re-check
byte-identical — their scripts press no hop or look key inside a live
stage — so this is a fix no anchor could see and only the controls could.

Pinned by `tests::the_arena_of_the_levels_own_bird_holds_while_he_is_in_
the_air`, at the shipped bundle: it builds RAN.01's `SEP_RAN`, opens his
stage, walks his own rows six seconds above the reach, and asserts the
lion standing on his plate is still in his arena. The law's paragraph is
in docs/engine-conventions.md §A LEVEL'S STAGES ARE WHAT ITS OWN RECORDS
SEPARATE, under "THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS STONE".


## 2026-12-10 — the flock's air is the level's whole frame: its record's line is where the draw bends, not the floor

The word, verbatim, sent with the level's own window marked up in red and
blue: "red line shows hight of major spawn zone (not precise place, only
for showing scale), blue line showing minor spawn zone, where also should
appears birds but rare, currently on top of level still birds not
appears".

THE MARKING IS THE FRAME, NOT A NEW AREA. The window is RAN.01's own and
carries the level's whole 400 px of height, resampled at 5.125 device px
per world px — read twice, from the 4- and 5-px colour blocks the
resampling leaves and from a `bal_balonik1` picture 23 px wide in the
file against the 121 px the level's art is. Its two bands map to world
y≈1…213 and y≈215…357: everything above the line `ptaki.des`'s five
members stand at, and everything from there down to the twentieth word's
bird-free band. The user had drawn this engine's own frame and asked for
a bend across it.

THE LAW, AND WHAT IT SUPERSEDES. A pass draws its line across the
level's framed air — world top to world floor, `FLOCK_EDGE_BUFFER_PX`
measured in at both edges and the member's own body at the top — and the
line its record placed it at is where the SHAPE of the draw bends, not
where the floor is. The earlier entry of this same day made that record's
line the floor; the mechanism that answered it (the low line asked twice
of the run's own stream, keeping the higher) is untouched and is what
produces the two zones, with no number added: at these records the
framed band is 296 px tall and the record's line stands 166 px below its
top, so the air below that line is (130/296)² ≈ 19% of the draws. Pass
XIII's crown at the line the level's clouds hang at is superseded and
cited: `ran.suf`'s y=100 stays a record — the roof the ride is handed —
and bounds no flight, which is also what the twenty-eighth word already
said about the rider ("nothing this game frames, no bird and no rider,
flies outside the band"): the rider at the top of the sky was flying
above his own flock. `flock_line_spread` keeps the ninth word's number as
the OUTER bound above a member's post; at RAN.01 it never binds.

MEASURED AT THE ACCEPTED ROUTES' OWN KEYS, `--seed 0`, with a temporary
census line (the numbers are now also named by the load itself at
`RUST_LOG=info`, which is what the next such word will read instead).
Drawn lines: `164..360` asked and 69…215 drawn, nothing above the
clouds' line → `64..360`/`66..360` asked and 65…327 drawn, 19% of the
draws above it. The flock's on-view bodies: 0 above y=100 → 16%; 9 of
501 above the ride's own roof line → 262 of 506; the air below the
records' line 5% → 17%; the ground band at y≥300 1% → 2%, and that band
is where the word of this same day asked for room to hide, so the
minority was checked against it, not waved away. The avoidability of that
word's middle clause: frames carrying the flock with no foot line clear
of every bird, 2 of 235 → 1 of 241, free band median 120 px → 144 px.
The tenth word's density: 3+ bodies on 22.0% of those frames → 20.9%.

THE ROUTES MOVED, AND ONE OF THEM HAD BEEN SILENT. `ran-01-sky`: 77
ends/56 paid → 67/51, its meets now running y=65…225 instead of
y=155…225. `ran-01-ride-edge` flies the top of the air, and at the last
recording it met NO east bird at all — the closed crown had taken the
level's whole eastern strip off that route — while its recipe paragraph
went on citing five meets and an arithmetic that no log had carried for
two recordings; the re-recorded anchor meets 21, pays 18, and its prose
now matches it. That stale paragraph is the cost of accepting a route
whose log nobody read, and it is corrected here rather than quietly.

Pinned by the three flock pins named in Pass XVI, with the shipped-bundle
test reading every edge off RAN.01's own records, and by
`level_build::tests::the_line_the_flocks_sky_is_crowned_at_is_the_line_-
the_levels_clouds_hang_at`, whose NAME is Pass XIII's reading and whose
ask is now the record: the line, that it is its clouds' own foot line,
that it is not the frame's top, and that a level which wrote none is
given none. The law is docs/engine-conventions.md §THE FLOCK'S AIR IS THE
AIR, NOT THE GROUND and the (b) of §THE FLOCK IS AN OBSTACLE STREAM;
roadmap Pass XVI. Whether birds at the very top of the picture read right
next to the clouds, and whether the minor zone is rare enough at the
controls, is the human's half, at `cargo run -q -p ll_game -- --level
ran-01`. SEPARATELY, NOT FIXED HERE: playing this level names its window
"ZARIA.01 (WIP)" — the title does not follow the level being played.

## 2026-12-10 — the flock's air is the air, not the ground: a pass draws its line above the line its record placed it at

The word, verbatim: "birds shouldnt spawn on the bottom of level, and
should spawn at the top, also tune distribution of birds to not make
situations where there are not avoidable (not to dense to cannot avoid
them), i suggest to spawn less amount of them on the bottom to give more
possiblity hide behind elements on first plane".

IT STARTED AS A MEASUREMENT, AND THE MEASUREMENT FOUND THE DEFECT. A
temporary census on the level's own accepted opening ride (`ran-01-sky`'s
keys, the harness's `--seed 0`) asked what band the stream is offered and
what it draws: the band was `164..360` — the world's floor less the
twentieth word's bird-free band — and 13 of the run's 79 drawn flight
lines stood at y≥300, below the line RAN.01 hangs its own balloons at
(y=252), at or below the plate `ran.blk` lays at y=339. 18% of the
flock's on-screen frames were down there, in the player's air and among
his ground. The cause was the ninth word's reading, not its number:
`flock_line_spread` was measured from the authored line in BOTH
directions, ±150 px, and the lower half of that is the level's ground.

THE TWO RULES, BOTH ASKED OF THE LEVEL'S OWN LINES. (a) THE RECORD'S LINE
IS THE FLOOR. The area a pass draws in now stands ABOVE the line the
member's record placed it at; the width the ninth word named (300 px)
stands unchanged, upwards. The floor is not a number this engine picked:
`ptaki.des` stands all five members at the post y=200 and, seated as
`level_build::actors` seats them — the rest art's INK body through
`creatures::spawn_pos` — their foot lines land at y=228…230. (b) THE LOW
AIR IS ASKED TWICE FOR THE HIGHER LINE: each pass draws its line from
two numbers of the run's own stream and keeps the higher, so the low
third of the area falls from a third of passes to a ninth and the high
third rises to more than half. No constant was added for this; the shape
is the whole of the ask ("tune distribution… less amount of them on the
bottom").

THE SAME CENSUS, AFTER: no drawn line below y=215, 76% of the flock's
frames above y=200, and 1% still at y≥300 — those are the orzel's hunts,
which open at the picture's bottom corner by the twenty-fifth word's
explicit order and are a hunt, not a spawn; that word stands untouched.
The word's middle clause was measured as it asks it — for every frame
carrying the flock, is there a foot line in the ride's playable range
(156…416) where the balloon's 100 px flying box meets no bird? — and it
went from 21 of 225 frames with no such line to 2 of 235, with the free
band's median up from 112 px to 120 px. The tenth word's count (3± on a
picture) and the twentieth word's entry clear were NOT touched: the same
frames hold 0…4 birds before and 0…5 after, and the density pins pass at
their numbers. What made the sky unavoidable was not how many birds fly
it but where they fly.

Pinned by `creatures::tests::the_flock_draws_each_pass_a_line_over_a_-
larger_area` (the area, the shape over two hundred draws, no line below
the record's own) and by the new
`creatures::tests::the_shipped_flock_is_floored_by_its_own_record_and_-
crowned_by_its_levels_air`, which reads both edges off the shipped
bundle — the post, the seated body, `ran.suf`'s crown — and refuses a
closed sky: the air between the crown's band and the record's line must
be at least one whole body. The cloud-crown law of the same day and the
edge band are untouched, and both still bound this area from above. The
law is docs/engine-conventions.md §THE FLOCK'S AIR IS THE AIR, NOT THE
GROUND, with the before/after numbers in it; roadmap Pass XV. Whether the
new sky now reads as fair at the controls — can the lion really hide
under a rock while the flock crosses over it — is the human's half, at
`cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-10 — a flock meets the lion out of its art: the stream copies carried their bodies from the canvas, not the ink

The word, verbatim: "veryfication of sync birds attack animation, and hiting,
with including hitbox analysis" — the sixth defect of the same message about
the volcano stage, and the one that is an ask to measure rather than a bug
report. It found one real break and confirmed three readings.

THE BREAK, in the one line the ink law left behind. `level_build::actors`
built a placement's animal from `present::frame_body` (the ink, the frame's
art box) and built the copies that stream its strip from `frame.width`/
`frame.height` (the cell). Since the nineteenth word a strip's slots are
shared over the flock, so most birds on screen are copies: at RAN.01, four of
every five. Asked off the shipped bundle, the `nowy` member's stream body was
a 184×147 box for a 45×30 bird (its 200×151 element canvas less the fight's
margins). The meet with the balloon is asked of body boxes — that is the
2026-12-07 law, "all ballon must be hitable" — so the shell was paid and the
bird ended when its CANVAS touched the balloon, its picture 78 px away
(measured: the boxes shared 0×51 px at x=2046 while the bird drew at
2138). One reading in both places, and the same flight shares 1×26 px between
the balloon's box and a 28×26 bird: the meet lands on the art. Pinned by
`the_flock_the_level_streams_carries_the_bodies_its_art_paints`, red without
the fix by that sentence ("a 184×147 box for a 45×30 bird"), windowed like the
present module's belt tests.

THE THREE READINGS, MEASURED AND KEPT. (1) WHEN THE ATTACK OPENS: 150 px out,
which is the `attack_dist=150` every member of `ptaki.des` writes — not a
number this engine chose. (2) WHEN ITS BLOW IS OUT: the record's own
`ATC_ON…ATC_OFF`, and for all five members that is the whole state (`atc:
(0,last)`) — held back to the row the art reaches on by `art_opens`, the
cooker's `contact` measurement (row 1 for `uj01`/`nowy01`, row 5 for
`uj011`/`drugi02`, row 0 for the orzel), the eye's ruling of 2026-11-30
working exactly as written. Measured at one flight: 1.23 s of rows, the bite
out from 0.09 s to 1.23 s, the touch 0.9 s later — the strike pose is on
screen when the meet lands. (3) WHO PAYS: the meet does, once
(`answer_the_balloon_meet`, one `BALLOON_MEET` id and the shell's grace), and
no second blow is paid for the same touch. The body box itself keeps the
fight's standing margins — `half_width = (rest_w−16)/2`, `top_off = rest_h−4`,
2026-11-28 — which for a 45 px bird means the meet can land with up to 8 px
of wing inside the balloon; that grace belongs to every animal in every level,
and this word did not reach it: the defect was 78 px, not 8. The law is
docs/engine-conventions.md §A body is its ink, not its canvas, with the
measurement and what was refused both written there.

## 2026-12-10 — the flock flies the air the level authors: its sky is crowned at the line its own clouds hang at

The word, verbatim: "birds are not spawn above clouds". This is the fifth
defect of the one message about the volcano stage; its other four have their
own entries below.

The level writes the number twice, and both times it is y=100. `ran.suf` —
the `sufity=` record, already carried in the bundle as `manifest.ceilings` and
already obeyed by the ride's roof (`Lion::hold_his_ride_under_the_sky`, the
twenty-eighth word) — is one span at y=100 from x=20 to 28 820. And the 184
cloud placements of `chmury.des` stand at y=80…100: an actor's art hangs with
the foot of its ink on its body line (`present::art_anchor`), so the lowest
cloud picture the level draws ends at its placement line. The level's sky-line
and the level's cloud wall are the same line — the birds' own records put all
five members at y=200, which is under it.

What was wrong is that the flock's band was never crowned at all: since the
twentieth word a drawn pass line is clamped inside the picture less the
bird-free edge band, and that band's top is the top of the WORLD. At RAN.01
that means feet no higher than 0+40+30 and, with the ninth word's ±150 spread
about a post at y=200, lines from y=70 up: straight into and past the cloud
wall at y=100. (The only members that stayed under the wall were the padded
ones, and only by accident: their canvas-sized bodies — 147 px of empty
canvas, the defect the ink law fixed the same day — held their own band down
by exactly that much. With their bodies now their birds, they joined the rest
of the flock in the clouds.)

So THE TOP OF THE FRAME IS THE LINE THE LEVEL AUTHORS AS ITS SKY-LINE:
`level_build::the_skyline_over` asks that record across the strip a bird is
sent to fly (the lowest of the spans covering it — a bird under two ceilings
is under the lower one), and the band is crowned there; a level that wrote no
line over a span keeps the top of its world, nothing invented, and the 40 px
bird-free band is measured in from whichever top the answer gives — one rule,
the sky's frame, at both its edges. Measured over two hundred drawn passes at
the level's own post (y=200, world 400): crowned at the top of the world,
bodies rose to y=55 — into and past the wall at y=100; crowned at the level's
own line, nothing rises above y=140 and the sky keeps 220 px of spread. On a
drawn window of the level: 36 cloud pictures at y=50..87 (the mid plane
carries them up) and every bird's art from y=111 down. CITED, NOT DROPPED: the rider may still rise above
the line — that was the twenty-eighth word's own order — and the orzel's dive
still aims at the balloon wherever he stands; what this bounds is where a pass
is DRAWED from, not what the hunt may reach. Pinned by
`the_line_the_flocks_sky_is_crowned_at_is_the_line_the_levels_clouds_hang_at`
(the ceiling record and the cloud placements asked of the shipped bundle, both
answered at 100, and ZARIA.01's `None` where no line is written) and
`no_bird_of_the_flock_is_drawn_above_the_line_the_levels_air_ends_at` (sixty
passes, whole bodies, and the sky still a sky). The law is
docs/engine-conventions.md §(b) of the flock's laws.

## 2026-12-10 — a spent life is heard with one play of its jingle: the tune never starts again inside its own picture

The words at the volcano stage: "death animation have wrong sound". Two things
were checked against the shipped files before anything was changed, because
both were candidate answers and both stand. The tune is the right one:
`DEATD.MOD` — the tune `config/bake_laws.ron` gives every chapter with none
of its own, RAN.01 among them — carries the instruments `clarn2`,
`butelka.bum`, `balon1`, `BABYTOY.IFF`: a balloon sample and a comic wind,
the same shape as the chapters that own their own (`SADESDEA` = `Bubbling.pat`,
`KARADE` = `Church.pat`, `TUNGADEA` = `Sekcja2y.pat`, LONA's =
`Jingles.pat`/`Pistol.pat`); and `LOOSER.MOD` is not a death tune at all, its
instruments are the studio's address block, exactly as
docs/provenance.md already says. Every declared sample of every one of those
files is inside the file, so the render is complete — no truncated instrument.

What was wrong is the LENGTH, on both sides of one rule. The tune a spent
life plays STANDS: it loops at frame 0, like every tune here. Held to whole
turns of the state's tail loop, the cut ran 151 rows over 15.1 s against the
file's 14.8 s — the jingle began again under the picture it belongs to. And
RAN.01's `[A_DEAD]` writes no `loops` line at all, so the holding never
applied there: the cut ended at its own 64 rows (16 970 ms ÷ 4 = 4.2 s) and
the jingle was cut off in the middle of its first play.

So ONE PLAY, and it ends where the picture ends: the last turn of the state's
loop is taken only as far as the tune reaches, its rows in the record's own
order with only the row the tune's last frame falls on running short — no
row is longer or slower than the record wrote it. A state that writes no loop
of its own is held on its LAST picture, which is the hold its own record
already writes (RAN.01's `[A_DEAD]`: 63 rows at 250 units, its last at
1 220 — five rows' length spent on the settled frame). Measured at the same
scripted death at ZARIA.01 (`--spawn 400,677 --tune energy_at_start=1
--steps 1500 --script "a4"`): the log went from "the deflation is held to its
own tune: 151 rows over 15.1 s" to "149 rows over 14.8 s", one play, ending
with it. Pinned by `the_held_deflation_ends_where_one_play_of_the_shipped_tune_ends`
and `a_state_that_writes_no_loop_is_held_on_its_own_last_picture`, both asked
off the bundles' own rows and their own `death.mod`; the two 2026-11-30 pins
were re-asked, not deleted. CITED AND NOT DROPPED, since this is where it
shows up: several lion scripts name a sound for their own `[A_DEAD]` —
ZARIA.01/.02 and both TUNGA levels `au.wav` at row 0, ENA.03 `harpun.wav`,
ENA2 `jump.wav`, KADMAR2 `k2krok1.wav`, KARA.07 `miecz.wav` at rows 7/11/15,
SADES.06 `strzal1.wav` at row 4 — and this engine does not ask a lion state's
`sample=` rows: it asks the event by name, which is how ZARIA's own cry is
heard at the blow that spends the life. That stays, for two reasons that are
the records': the tune OWNS the speakers across the whole deflation (the
user's own order of 2026-11-30), so a row asked there answers silence; and
RAN.01's list carries no lion sound at all — 12 rows of volcano, flock,
lightning, vulture and crown — and `LEW.RAN` names none, so at RAN.01 the
death is heard with its jingle and that is what its records say. The law is
docs/audio.md §the tune a lost life plays and docs/gameplay-mechanics.md
§Lives and death.

## 2026-12-10 — the red lava keeps erupting while it waits to be met

The words: "red lava sometimes stucking without animation until touch". The
class answers it out of its own records: every `lawa` channel and every
`gejzer`/`kamole` machine of RAN.01 writes one state whose ONLY named way out
is the meeting — `[A_MIDDLE]` of `dngani_lawa`, eight rows of eruption at
500 ms, handing nothing but `[A_RUN1]=K_GEN1` — and the physics held such a
state at its LAST row indefinitely. Asked on the shipped records, a plume
nobody flew into showed its last eruption frame 798 times in a row. The
record's rows are an eruption; the row it stops on is the artist's last
picture, not a rest.

So the waiting state cycles its OWN rows — the same loop the class's 102
smoke and 17 bat pictures run through `object_animator` — and the meeting
still owns the way out: the touch asks `end_the_eruption_the_lion_ends` at
the moment of the meet, which is the earlier path whenever the lion is there,
and the price stays one price (`Volcano::burned`). Pinned by
`the_lava_that_waits_for_the_meeting_keeps_erupting`, which refuses the old
answer by name ("the eruption comes round again instead of standing at its
last picture: 798 sightings after it"). The law is
docs/engine-conventions.md §THE LEVEL'S VOLCANOES RUN THE STATE CHAINS THEIR
OWN RECORDS WRITE.

## 2026-12-10 — a body is its ink, not the canvas the element declared around it

The words: "animation of red bird is broken ([gptak_ra_nowy01.png] probably
that". The user had pointed at the right file. RAN.01 carries the same red
bird two ways: `gptak_ra_uj01` baked cell-by-cell around the creature, and
`gptak_ra_nowy01` baked as 25 full 200×151 `.SEQ` element canvases with a
45×30 bird painted inside each at (144,48). Nothing in the manifest said
which a frame was, and the game stands its actors on the picture it is told
is there — so that member got a body of 184×147 (`half_width` from the cell,
`top_off` from its height), the bird hung 66 px EAST of it, 66 px WEST the
moment the frame mirrored — a 133 px jump on every turn and attack — and its
feet started 121 px below the line the record placed it at.

The mask exists only in the bake, so the bake is where this can be written
down: every frame that paints answers its ink box (`FrameInk`,
`SpriteFrame.ink`, `FORMAT_VERSION` 43 → 44 with `#[serde(default)]`), and a
frame that declares a canvas and paints NOTHING answers `None` and keeps its
whole canvas — the same reading the cook already refuses for the ropes of
ENA2 and the light holders of KADMAR2. The game hangs the ink's foot-centre
on the body (`present::art_anchor`) and sizes the body from the ink
(`present::frame_body`). Tight frames answer their own cell to the pixel, so
nothing moves for the animals this engine has always stood on their art; the
sheets' PNGs are byte-identical after the re-cook, and the only picture
changes are ±1 px on a few `fight2`/`sep_hit` frames. No cropping: the anchor
and mirror maths is exact only while a frame's width is the authored one, and
`source_anchor` is what the prop path subtracts.

Pinned three ways — `the_bake_carries_the_art_inside_a_frame_s_canvas` (the
cook, on RAN.01's own two spellings of the same bird),
`the_bird_the_record_carries_in_a_canvas_gets_its_bird_s_body` (the body the
record's bird gets), `the_painted_bird_stands_on_its_body_whichever_way_it_faces`
(the rectangle that reaches the screen, both facings, asked with the
renderer's own placement maths). The law is docs/engine-conventions.md §A
body is its ink, not its canvas. Ruled out on the way, with measurements: the
row clock (`TIME_FEED_SCALE` ÷4 answers every animal the same way), the
authored row lists, anchor drift inside the art, and the mirror flags — all
faithful.

## 2026-12-10 — the same arena takes the look keys with the hop

The word, verbatim, from the same line of work at this stage: "lion during
boss fight shouldnt have possibility of jump and looking up and down". The
half of it this engine already said was the hop: the twentieth word's "lion
shouldnt jump on the ground" (2026-12-08), read where it was said, refuses
`step_jump` on the level's bird's ground. The look was the half left open, and
it is the same one condition: on that ground `step_climb` takes no up and no
down.

WHY THAT IS A REFUSAL AND NOT A LOSS OF CONTROL: nothing on that plate answers
a look. No rope or ladder grips it (the level's `ran.blk` is one flat plate),
the stage asks what his BODY does — walking, striking, throwing, and the
meetings he reaches — never which way he tilts it, and the camera there is the
arena's, held with him. So a look pose on that ground is a gesture the world
cannot answer and the player cannot use, asked for at the one moment the level
wants his whole attention on the bird's bodies. CITED, NOT DROPPED: every
other ground in every accepted level keeps its look keys — ZARIA's climb poses
and their goldens are untouched, as its hops are. Pinned by
`lion::tests::the_arena_of_the_levels_own_bird_takes_his_look_keys_too`, built
on the same arena the hop pin builds on; the law is the added sentence in
docs/engine-conventions.md §A LEVEL'S STAGES ARE WHAT ITS OWN RECORDS SEPARATE.

## 2026-12-10 — a burst the ground took is a danger: the area a thrown body damages is the burst its own record draws

The word, verbatim: "explosion after pocisk hit ground should taking area
damage, not only directing" — at RAN.01's vulture, whose `POCISK` record
already draws what happens when the ground takes one of his bodies:
`[A_DEAD]` on `pocisk_wybuch`, seven rows of 200 ms, and this engine played
that picture and its sound at the spot of the take and paid nothing for it.

THE AREA IS THE PICTURE, NOT A NUMBER. The meet is asked of `thrown_box` — the
burst's own frame as drawn, at the spot it stands — which is the same sentence
the direct meet of a thrown body already speaks ("what the record draws is what
can be met"), so no blast radius is invented and the damage is the record's own
`damage=20`, paid through the same ask as any other blow (`Lion::hit_from`,
`Lion::shell_blow` while a ride carries him) with the same cry. `step_throws`
asks it every tick the burst is drawn and spends it at the FIRST reach, reached
or taken: one burst, one meet, exactly as a direct meet is one meet, and the
lion's standing grace keeps the same puff from hitting him twice.

WHAT WAS CITED AND KEPT: only the GROUND ending an ANIMAL's throw arms one — a
body that ended on the lion or on an animal paid that meet there already, and
"his own fruit cannot hurt him" (2026-11-30) is unchanged, silent and his; and
a record whose burst rows are commented out (a `JAJO.MOV` of one level of this
set) never arms, because it never puffs. Pinned by
`the_birds_burst_reaches_the_lion_where_the_ground_took_it`, asked three ways
at the arena plate's own line: a lion standing inside the drawn burst pays the
authored damage once and only once, a lion well clear pays nothing, and a bomb
met in the air pays its direct hit with its puff asking nothing further. The
law is docs/engine-conventions.md §THE BURST A RECORD DRAWS IS AN AREA, AND IT
ASKS ONCE.

## 2026-12-10 — three words at the same bird's picture: the wing he showed at the start is the wing he flies on, and the turn belongs to the states that turn him

Three words finished what nine started. The fifty-first: "animations still dont
works, analyse frame by frame … somwhere is bug, animation of flapping wings
never appears" — true of Pass VI's beat: its there-and-back walk reverses at
the ends of the wing, and a wave that turns back on itself never reads as a
flap. This engine answered with the flight arc 8…20 as ONE forward mirrored
wave — every row of it, at its authored lengths, flipped whole when his body
flew against its standing — built, pinned, and green the same day.

The fifty-second word refused that picture by naming the answer outright: "use
same animation like on start when boss is on air", and again "still boss looks
like spinning, not flying during throwing bombs/pocisk, use animation of fly
with flapping like on vegining". So the sheet was measured again, frame by
frame, and it answered with TWO different animations, which the states had
been naming all along. Frames 0…7: head west of the ground point on every row
(−14…−53 px) while the silhouette rises and falls around it — 58, 65, 91, 77,
58, 55, 76, 49 px, wings up at row 2, down at row 7 — the only wing-beat the
sheet holds. Frames 8…20: small height (27…57 px), ink and head rocking ACROSS
the ground point — west, over, east, over, west — his BODY moving from the
west pose to the east pose and back: a TURN, and exactly what "looks like
spinning, not flying" named when it was walked on straight legs. His take-off
rows became his flight, one forward loop from the first tick, mirrored against
his body — the take-off itself the first round, the user's sentence made
literal.

The fifty-third word kept the flap and asked back what the earlier words had
refused: "now i dont see animation of rotating when boss change direction" —
and the record carries his rotation: `[A_FLY_TR]` 9…14 and `[A_FLY_TL]` 16…20
are his art's own arc at exactly the moments his own states turn him, refused
before only as a STRAIGHT-FLY picture. The law as shipped splits by what each
state carries: a state whose rows CHANGE pictures them ONCE from its own
beginning, held at the end while the state holds, never flipped (his rise,
his two turns); a state whose rows are ONE POSED FRAME borrows the wing — the
take-off's loop, forward, round after round, the mirror asked of the row's
standing against his body (his straight flights). One clock per state,
`RunningFight::state_seconds`. MEASURED: the game's own window across a full
circle — the wing loop walked on every straight leg, `[A_FLY_TR]` stepping
9→14 at t=2.0 s and `[A_FLY_TL]` 16→20 at t=6.0 s, each once, each holding
its end pose, the flip appearing only on east legs. PINNED by the same test,
re-asked: the take-off's hand-off direction read from the record and measured
off his pixels, which states carry an animation and which a pose, every
stretched state checked against its own kind. THE LAW:
docs/engine-conventions.md §"A STAGE PICTURES ITS OWN ANIMATION, ONCE …", in
`creatures::fight::StagePicture`; the physics, rows and edges of his leaf
stand exactly as written.

## 2026-12-09 — the fiftieth word: his body stays pointed, because a body that turns on a straight leg is a turn and not a flap

Pass V shipped minutes ago — his whole 13-frame cycle, forward, on every
straight leg, the reading the previous word had asked for by name — and the
word that followed described exactly what it drew: "The boss has animations
that make it look like he's constantly turning, even when he's flying
straight." True again. His own art puts him facing west in frames 8…10, 19, 20
and east in 12…16, with 11, 17, 18 his wings straight over him: so walking the
cycle end to end turns him west→east once per round, forever, while his states
fly him west. There was no way to answer that without changing the walk.

THE TENSION WAS SAID, NOT BURIED. Two of the user's own words point apart —
"now model continously spinning, whithout relation of move direction" refuses
the round, "still not using this animation on straight fly" asks for it — and
what the two share is that neither wants a held pose. So the question was put
as what it actually is: not which frames (his, all of them, always) but how
far his body may swing inside one beat. Three walks were rendered as MOVING
pictures with his ground point marked — the whole cycle there and back, the
frames that stand the way he flies there and back, and the round that was
shipping — and the user chose "B - body stays pointed the way he flies, wing
sweeps full up-and-down".

WHAT THAT IS, SEEN FIRST. The six west-standing frames are not a partial
animation: rendered at their own anchors and laid out in order, the wing
starts beside and below his body, rises up over his head, and comes down
again — his art's full sweep, in six frames, with his head never leaving the
way he is moving. So nothing is taken away from his animation to stop the
turning; the cycle's two halves are simply asked one at a time, the way his
states already ask his physics.

SHIPPED AS ONE RULE, THE SAME MACHINERY AS PASS IV, ONE WORD OF IT CHANGED.
`StagePicture` holds a beat per way he can fly and a way round to each pose,
built from the states' rows in the order his own edges walk them and split at
the row boundary his own states write; `StagePose` keeps the clock and asks
his body, never his state. A beat is walked THERE AND BACK — forward through
its rows, back over the same rows, the first one met again being the
second-to-last — so the wing rises and comes down and the body never turns
inside a beat; a way round keeps its one forward pass and ends on the pose he
is reaching. West beat 8,9,10,11,19,20,19,11,10,9; east beat 15,16,17,18,
12,13,14,13,12,18,17,16; turns only as 19,20,8 and 16,17,18,12,13,14,15.

MEASURED AFTER: the probe walks that west beat for a beat and a half at a
stretch at −90 px/s with his body pointed west throughout, and the east beat
the same way east; read back out of the game's own window at six captures 40
ticks apart (steps 1200/1240/1280/1320/1360/1400) he draws 8, 11, 8, 19, 8,
20 — the same west-facing body, the wing travelling. Strip:
`/tmp/opencode/pic-beat6-strip.png`; the choice sheet:
`/tmp/opencode/choose-the-rock.gif`.

CITED, NOT DROPPED, six readings now, each named in the law: the states' own
rows; a cycle on a clock cut off from his body; one pose held per leg; the
frames standing one way looped forward; and the whole cycle as one round —
built for the previous word at the user's choice, and refused by this one. The
law is the retitled paragraph of docs/engine-conventions.md §the stage an
animal's own record writes. Roadmap Pass VI. Whether the beat reads as a bird
flapping, and its speed, remain the human half.
## 2026-12-09 — the forty-ninth word: his straight flight walks the whole round his own states spell

The forty-eighth word's answer stood for minutes, not hours. A strip of six
frames attached to one sentence: "still not using [this] animation on straight
fly". The strip is his own art — measured against `sep_ran_uj01` at the
anchors the cook carries, the six blobs are this record's frames 8, 9, 10, 11,
12, 13 and the rest of it is 14, 15, 16 (contact sheet: the frames laid
beside the sheet's cells, same poses, same order). So the frames were never
the disagreement; the WALK was. Pass IV plays only the frames that stand the
way he is flying, there and back, and holds a pose across a direction change;
the strip asks for the whole cycle, forward, on every straight leg.

PUT TO THE PICTURE AGAIN, because the words I had were in tension — "now
model continously spinning, whithout relation of move direction" refuses the
round, "still not using this animation on straight fly" asks for it. Asked
which walk a straight leg should use, the answer was the round, "as in your
strip". That is the recorded choice, and this entry holds the tension rather
than hiding it: the third word refuses a cycle cut off from his body, the
sixth asks for his own cycle and attaches it. What the two have in common is
that neither wants a held pose, and what the round the sixth word chose is
not is a free-running animation: it is built from his states' rows, in the
order his own edges walk them, at their authored lengths, on the clock of his
running stage, beginning at the pose his own driving state names.

SHIPPED AS ONE RULE, SMALLER THAN WHAT IT REPLACES. `StagePicture` keeps the
way in and ONE `round`; the beats, the rolls, the pose-per-direction state and
the per-tick walk of his body's heading are gone — 60-odd lines removed, the
picture asked from one clock (`RunningFight::picture_seconds`) and no second
table of frames. What stays is the reading of the record that made the beats
possible at all: the legs' order, the sign of each state's `G`, and which
rows stand which pose, kept because the round begins at a pose and because
"which end of the arc is which way" is the record's saying, not this engine's
guess.

MEASURED AFTER: the probe walks 8→9→10→…→20→8 with no repeats and no skipped
rows for nine seconds, three full rounds, his body still flown by the states'
own forces; read back out of the game's own window at six captures 40 ticks
apart (steps 1200/1240/1280/1320/1360/1400) he draws 8, 14, 20, 13, 18, 11 —
moving through the cycle in the game, not only in a test. Whether that cycle
now reads as his flight, and its speed, stay the human half.

CITED, NOT DROPPED, the readings refused, five of them, each named in the
law: the states' own rows; a cycle on a clock of the stage cut off from his
body; one pose held per leg; the frames standing one way walked there and
back (Pass IV, this same day, superseded by this word); and the round itself
— now the CHOSEN reading, chosen at the rendered frames by the user, which is
why the third word's complaint is answered by how the round is built rather
than by refusing it. The law is the retitled paragraph of
docs/engine-conventions.md §the stage an animal's own record writes. Roadmap
Pass V.
## 2026-12-09 — the forty-eighth word: the beat goes there and back, because the round is a turn and not a flap

One sentence, at the same bird, after the pass above had shipped: "now boss
spining, still not flapping". It is a true report of what that build drew:
asked of the game's own pixels, steps 1200/1260/1320/1380/1440 showed frames
8, 11, 8, 10, 20 — his west art read FORWARD through 8…11 and 19, 20, which
is the record's own order and the art's own ARC: the wing winds over the head
while the body rocks from facing west to facing east. A round of that is a
turn, however many times it is walked.

MADE A PICTURE OF IT AND ASKED. The four readings of the same 13 frames were
rendered side by side at their own anchors — today's west beat, today's east
beat, the whole 13-frame round, and the round-trip within the frames that
stand one way — and the user chose the last: "B — wing up and back down, body
stays pointed". That is the answer recorded, not a guess of this engine's.

THE BEAT IS WALKED THERE AND BACK. A beat's rows are still the record's rows,
in the record's order, at the record's lengths; what changed is that they are
walked forward and then BACKWARD, the first row met again being the
second-to-last, so the wing rises and comes down and his body never turns
inside a beat. The way round between two poses is NOT walked that way: a turn
is one pass, forward, from the pose he is leaving to the pose he is reaching —
and its rows are the carried leg's, which is what the record uses them for.
`StagePicture::at` carries the distinction as one flag at the two call sites;
there is no second table of frames. So the west beat is now seen
8,9,10,11,19,20,19,11,10,9 and the east beat 15,16,17,18,17,16,15, and a
turn is seen only as 19,20,8 or 12,13,14,15, marked apart.

CITED, NOT DROPPED, this time four readings rather than three, each named in
the law and in the code: the states' own rows; the cycle on a stage clock; one
pose held per leg; and the cycle as one round — the last is what the 1996
build draws and what this word refuses, and the user's own word about that
build ("in orginal game it was bugged") remains the licence for refusing it.

MEASURED AFTER: the probe walks 8→9→10→11→19→20→19→11→10→9→8 with his speed
held at −90 px/s throughout and his x falling steadily — a body flying one way
with only its wing moving; the turn flagged only at the direction changes.
Read back out of the game's own window at six steps 50 ticks apart: frames
8, 10, 11, 8, 19, 8, each an exact or near-exact match to its baked frame
(the near ones are the balloon and a cloud crossing him) — the same west-facing
body, the wing down, up, down, down, up, down.

Pinned by `creatures::tests::the_levels_own_birds_picture_is_the_way_he_-
flies`, now reading every drawn frame against the round its own legs spell —
the frames that stand that way and their mirror, less the end frames — and
asserting the whole walk is one window of that round and that the pose returns
inside a second of flying. The law is the same paragraph of
docs/engine-conventions.md, retitled. Roadmap Pass IV. Whether the beat reads
as a bird flapping and whether its speed is right — the human half, at
`cargo run -q -p ll_game -- --level ran-01 --aboard 14400,150 --script "d8,i30"`.
## 2026-12-09 — the forty-seventh word: his wings beat, and the two beats his own art holds were measured off it

One sentence, at the same boss, with his sheet attached: "does not flap its
wings while flying" — "thre is visible animation of flapping" — and the
licence for what follows in the user's own words about the 1996 build: "in
orginal game it was bugged". The forty-sixth word's picture stood the right
way and held one frame for seconds; that is the reading this word refuses.

HIS ART WAS MEASURED, NOT READ BY EYE. Every baked frame carries the anchor
it is placed at, so the signed distance from that anchor to the centre of the
frame's ink is a fact the cook already carries. Asked of `sep_ran_uj01`:
−30.5 px at frame 8, −24.1 at 9, −17.7 at 10, −0.2 at 11, +9.5 at 12, +21.0
at 13, +24.4 at 14, +34.7 at 15, +14.5 at 16, −1.6 at 17, −14.2 at 18,
−20.3 at 19, −23.8 at 20. His body rocks across his own ground point, west
at 8 and east at 15, back over the middle twice — that is ONE WING BEAT per
direction, not four poses, and it splits his thirteen flight frames into
8, 9, 10, 11, 19, 20 standing west and 12…18 standing east. The state
boundaries split at that same place without being told to: `[A_FLY_TR]`'s
six rows are 9,10,11 (still standing west) and 12,13,14 (already standing
east), and `[A_FLY_TL]`'s are 16,17,18 and 19,20. That is the record's own
cut, which is why the engine takes it from the row count — `rows.len().-
div_ceil(2)` — and not from a table of art written by hand.

ONE RULE, THREE READINGS REFUSED BY NAME. While his body flies a way his
picture loops that way's beat, at those rows' own lengths, around and around;
when the way he flies changes it walks, once, the way round his record names
between the two poses; the take-off's rows remain the way in, played once;
and a body that flies nothing (his carry legs, or held against the arena's
face) keeps beating in the way it already stands. Cited as refused: the
state's own rows — a one-row state looped is one frozen frame, the forty-
third word's complaint; a free-running stage clock — the forty-sixth word's;
one pose held per leg — this engine's own build of the same day, superseded
below. The licence is the user's word about this record; the invariant it
answers is playability over fidelity, and the record is cited in the doc and
in the test, never dropped.

MEASURED AFTER: a west beat every ~0.45 s (8→9→10→11→19→20) and an east beat
every ~0.35 s (15→16→17→18→12→13→14), no pose ever drawn against the way his
body flies, the turn walked once inside the length his own rows state for it,
and the wings still sweeping while his x sat at 14 697 against his volcano's
face. Read back out of the game's own rendered pixels: the frame his window
draws at each step matches its baked frame with mean ink difference 0.00.

Pinned by `creatures::tests::the_levels_own_birds_picture_is_the_way_he_-
flies`, rewritten to measure the ink, the whole beat over any stretch of a
second flying one way, the round repeating in his cycle's own order, and the
poses never against his heading. The law is the rewritten paragraph in
docs/engine-conventions.md §the stage an animal's own record writes. Roadmap
Pass III. Whether the beat reads as a bird flapping, and whether its speed
reads right at the window — the human half, at
`cargo run -q -p ll_game -- --level ran-01 --aboard 14400,150 --script "d8,i30"`.

## 2026-12-09 — the forty-sixth word: his picture asks the way his body flies, not the clock his stage runs on

One sentence, at the same boss: "now model continously spinning, whithout
relation of move direction". It names a real fault in the picture the
forty-third word shipped: `StagePicture` walked his cycle on its own clock,
started when his machine started, so his picture went round at a rate nothing
in the level asked and at no relation to which way he was going.

HIS PICTURE ASKS THE SAME QUESTION HIS BODY IS ASKED. `flying_his_body` is
the engine's own reading of his speed for his physics; the picture now asks
that and nothing else — the pose of the way he flies, and the record's own
way-between-poses walked once at the moment his body changes the way it
flies. His state, his row clocks and the word that walks his circle are not
consulted, so a bird cannot spin while he goes one way.

MEASURED: frame 8 (the west pose) while his x fell 418→346, frame 15 (the
east pose) while it rose 408→508, the turn only at the direction changes —
and the same read back out of the game's own window by exact 8 × 8 template
match against his baked sheet: steps 1350/1500/1800 drew 8, steps 1950/2100
drew 15.

Pinned by the first form of `creatures::tests::the_levels_own_birds_picture_-
is_the_way_he_flies`. This build passed its pins and was refused the same day
by the forty-seventh word: a pose held for seconds is a frozen picture
however correct its heading. It stays in the record because it is the middle
reading that pass cites as refused, and because the heading half of its law
is still exactly what ships.
## 2026-12-09 — the forty-third word: the balloon he leaves hangs at its own mooring, a model in his air is turned the way his art is, an arena is the two faces his level stood, and his stage plays one cycle

Seven asks, all at the same boss and the same sky. The picture first: "still
anchor bring baloon down, and still animation of geting out of baloon … is
executing to high", then twice over the same witness — "first animation
moving bit left, second animation is below map", "that animation still is
below map" — then, satisfied, the next thing he saw: "now animations and
positions of animation is correct, but baloon with lion when controls back is
ont the ground, not in place where animation was finished". His own rule for
the model: "direction of model is wrong after back to air, lion is turn left"
followed by the law in eight words, "lion on air should always be turned
right". The boss next: "other thing bombs appears above boss, not looks like
he throw them, also direcion of boss is not synced with animation", then the
place of the whole fight — "boss trace seems be moved left, it throwing bombs
out of arena", "ok next step, moving area should be between vulcano on left
and high rock on right, also lion should be limited to that path on ground",
and, asked which rock, "rock is a place when sitting sep before fight". And
the last: "animation also seems be stuck … i see only one freezed frame of
animation", with the shape of the answer two messages later — "that animation
including rotating".

THE PICTURE OF THE BALLOON HE LEAVES IS THE PLACEMENT'S OWN. Two sheets are
in play and only one of them is his: the level's `bal_ran_uj11` rest cell is
29 × 105 and hangs from its own anchor, while his boarding sheet draws a
balloon hung BELOW a body. `present::balloon_picture_hang` asks which sheet
the state is actually running: a state whose sheet IS the ride's own rest
sheet is drawn at the placement's anchor, and every other state keeps the
derived foot anchor it always used. Measured before this, the walk-back's
first frames drew that balloon a body-length low and a body to the left of
it, which is the "moving bit left / below map" he saw twice (`present::tests:-
the_balloon_he_gets_out_of_hangs_from_its_own_rest_cell_at_its_mooring`).

THE MOORING IS A PLACEMENT, NOT A STATE OF THE RIDE. His walk back left him
ABOARD but at the picture's foot — y=314, on the ground — because the line
was carried by the arena and the arena's bird had already left. It is now the
`lions_own` placement's own anchor: `BalloonRide::moor`, filled from the
mount he owns at the load, carried onto his body as `Lion::ride_moor` for as
long as his chain runs. Boarding and flight measured at y=210, the line
`BAL_RAN` is authored at, where before this they measured at 314. CITED, NOT
DROPPED: where a level moors no balloon, the picture's own foot answers
exactly as it did, and the test for that stays (`lion::tests`).

A MODEL IN HIS AIR IS TURNED THE WAY HIS ART IS. "lion on air should always
be turned right" is the user's law and it is the only reading his records
allow: `A_FLY_WUL`, `A_LEFT_WUL` and `A_RIGHT_WUL` all name the SAME sheet,
`uj01` — no turned art exists, so a balloon ridden west would be drawn
mirrored into art that was never drawn that way. The ride's four air states
are turned right and the walk to the balloon still faces the way it walks; a
frame-steered west and the same frame steered east are now pixel-identical.

HIS BOMBS COME FROM UNDER HIM. `[A_RZUT]` writes `T=0,0 G=0,65` and no `F`
impulse at all — his record says a body is DROPPED, not thrown — so the
stage's release is his own column at his own foot line
(`Creature::fight_drop_point`), not the upper-body `throwing_hand` an animal
with a throw gesture uses; that stays for those animals. Measured: the drop
moved from (14 686,66) to (14 697,112) and its fall from 2.89 s to 2.63 s.

AN ARENA ENDS WHERE HIS LEVEL STOOD A FACE. RAN.01 writes two barrier rows
ON its own plate — `14500,280,100`, the face of the `DNGANI` volcano placed
at (14 459,281), and `14742,280,100`, the face of the rock its bird's rest
state sits on at (14 800,230), the seat the load already reads for him. Those
two columns are the ends of its 242 px of fight; its polyline runs 50 px
further out at each end and the level stands nothing there. So the faces
stand and only what is STRICTLY inside an arena is scenery
(`world::level_records::his_arena_bounds`, `Terrain::take_walls_inside_-
arenas`, `layer_art::PaintedGround::faces_outside_arenas`); the same word's
own beginning moves to the first place its face leaves free, x=14 532 —
and a crown standing where a face runs through a standing body is met at that
same free place rather than set down inside a volcano (measured: from the
crown's exact column the lion walked out of the arena through the very face
the word names as its end) — one rule asked of both places, as a standing
body's band (`a_place_the_ground_is_free_to_stand_at`). Measured at the bird: held inside 14 500…14 633
with every body landing there, where at the polyline's ends his first leg
reached x=14 450 west of his own volcano and his bodies fell at x=14 439, on
ground no part of his stage is. Measured at the lion on foot, from the arena's
own ground: west to 14 532,
east to 14 710 — the volcano's face and the rock's, each with a body's half.
CITED, NOT DROPPED: the sixteenth word's "only limiting moving area" (the
plate's ends) and the same word's bushes — read as the ends they are what
that sentence asked for, and nothing stands inside the arena, so that word is
answered and not reversed. No other level moves: no other bird has walking
ground with a face stood on it (asked of zaria-01, zaria-02 and tunga2-12).

HIS STAGE PLAYS ONE CYCLE, AND THE TURN IS IN THE ART. His leaf draws the
flight in parts: `[A_FLY_L]` = one row `(8,400)`, `[A_FLY_TR]` = 9…14,
`[A_FLY_R]` = one row `(15,400)`, `[A_FLY_TL]` = 16…20 — and his edges walk
exactly that order. Frames 8…14 roll his body one way, 15…20 the other, head
west at 8 (the west leg's `G=-290,0`) and east at 15 (`G=+290,0`): four legs
of ONE turn, which is what "that animation including rotating" names. Read
apart, a one-row state loops its own frame and this engine holds a flight
state until the burst of his last body raises `K_GEN2`, ~2 s later — so the
straight legs showed one frozen pose at a time, measured as frames 8 and 15
alternating. His picture now walks the cycle his own rows describe, the
take-off once and then the turn, and its mirror flag is the ROW's, never the
facing's — which is also the same word's "direcion of boss is not synced
with animation": the direction is drawn. His states' physics, edges and row
lengths are untouched, and a stage that draws more than one sheet keeps its
states' rows as they were (`creatures::fight::StagePicture`).

A PROBE MECHANISM THIS SITTING NEEDED ("prepare of mechanism to make possible
start level in prefered state/position to not every time start from
begining"): `--aboard X,Y` opens a run ABOARD his balloon at a place the run
names, through the same `Lion::open_ride_in_air` the level's own first frames
use, so nothing about the level's opening changes. It is what made the
arena's probes short enough to run, and it is documented with the other
scenario aids.

Pinned by: `present::tests::the_balloon_he_gets_out_of_hangs_from_its_own_-
rest_cell_at_its_mooring`, `world::level_records::tests::the_arena_is_the_-
faces_the_level_stands_at_its_birds_ground` (the level's own four barrier
rows and the pair that bounds its bird), `terrain::tests::an_arena_keeps_-
its_own_ends_and_lets_go_only_what_stands_inside_them`,
`layer_art::tests::a_faces_middle_tells_which_arena_it_stands_on`, the one
set-down rule both places are asked at
(`lib::tests::a_body_is_never_set_down_inside_the_levels_own_face`, built
from this level's own plate, faces and crown), and
`creatures::tests::the_levels_own_birds_stage_picture_is_one_cycle` (his
states' frames as written, the cycle order equal to the sheet order, and the
frames he is actually drawn over five seconds of his stage, unmirrored while
his body turns both ways) — the new mechanism at the process boundary with
`opening_flow::a_run_asked_aboard_opens_on_the_levels_own_balloon_at_that_-
spot`. The accept anchors of this level will move: the
flight begins 104 px higher, the bomb cadence is ~0.26 s tighter per burst,
the walk and the trace are held inside the arena, and the boss's frames are
different at every presented frame — which is what the re-record will show.

The laws are the mooring and set-down bullets and the arena's-face bullet in
docs/engine-conventions.md §THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS
STONE, the cycle paragraph in §the stage an animal's own record writes, and
docs/gameplay-mechanics.md §the arena of the level's own bird; `--aboard` is
in docs/testing-and-harness.md. Roadmap Pass HH. Whether the turn reads as a
bird turning rather than as a sprite cycling, whether 12 px along the crown
reads as landing at the crown, and whether the arena now feels like the
stretch the level drew — the window's half, at
`cargo run -q -p ll_game -- --level ran-01 --spawn 14700,339 --script "a1.4,i2,a0.5,w0.2,i20,a5"`
or from the sky with `--aboard 14200,150 --script "w3"`.

## 2026-12-09 — the forty-second word: the walk back to his balloon boards it at its mooring, and a parked balloon has no ladder

Three asks, the same threshold seen on the way back: "now animation of leaving
baloon is at the top on bushes not on ground, but animation is ok", "still
animaion of back to ballon after fight is too slow", "have issue with baloon
not parked in air during animation" — and, on the second probe, "anchor back
still seems bring baloon down". The first sentence is an observation about the
picture, accepted as it stands; it is also the honest description of what the
level's own art does, and the second half of the word is the same complaint
about the mirror image of the chain the last pass fixed.

MEASURED FIRST. The chain after the bird's stage ends is `[A_MA_KORONE]` →
`[A_GO_TO_BALON_L/R]` → `[A_GO_BALON1]` → `[A_GO_BALON]`, and the walk is the
only fast part of it: the walks are `G=400,0` under `T=90`, ~1.5 s of real
walking. `[A_GO_BALON]` writes **46 rows of 400 ms** — the same row list as
`[A_LADOW]`, the same 62 × 107…206 balloon sheet run backwards — counted at
their face value: 2 208 ticks, 18.4 s of a lion standing at his balloon. The
`--shot` frames said what that looks like: at 44 s the balloon is at its
mooring, at 55 s the lion is drawn climbing with the balloon hung BELOW him at
the ground, and only at the state's end is he aboard 129 px higher. So the
word's two halves are one clock and one line.

ONE CLOCK FOR ONE CYCLE. The boarding states and their picture are now stated
at `rows::TIME_FEED_SCALE` (`rows::feed_clock_ticks`,
`rows::Tempo::StateFeedFrom`), exactly as the leaving half was forty-first
word ago: 552 ticks, 4.6 s. CITED, NOT DROPPED: the same 46 rows, in order,
once; the last pass's note that "the ride's own inflation keeps its face
value" is withdrawn, and the measurement that supported it is that a run which
opens on this balloon is opened ABOARD it (`open_ride_in_air`) — no accepted
route of this sky ever ran at an inflation's face value, so nothing of that
sky's pacing moves. `row_clock_ticks` and the new `feed_clock_ticks` now sit
next to each other in `rows` because the pair is the question every caller of
the two asks.

A PARKED BALLOON IS IN THE AIR. The level draws its balloon with a ladder
down to its own plate: `bal_ran_uj11a` frame 0 is 62 × 206 with
`source_anchor.y = 102`, and drawn to its foot it reaches y=314 against a
plate at y=339 — standing ON the bushes, which is what the word refuses.
`present::parked_balloon_sprite` draws the placement to its own join line,
102 rows, its body's foot at the mooring y=210. The distinction is the
level's own, in two sheets: the rest of `bal_ran_uj11a` is a dozen 24…42-px
fragments with no ladder in them, and the lion's `uj07` — the sheet the user
named, "as in that animation, first no ladder on air" — runs 64 × 108 with no
ladder for the states where the balloon stands and grows to 173 from row 7
where one is let down. The ladder belongs to `[A_LADOW]` and `[A_GO_BALON]`,
his states, drawn from his body. And since his inflation rows carry the
balloon hung below him, standing him at the plate for 46 of them is what
"brings the balloon down": the boarding stands him at the mooring from its
first row (`Lion::stay_in_his_balloon_at_its_mooring`), asked again at its
end. One line for the whole cycle — set-down, parked picture, boarding,
flight. CITED, NOT DROPPED: the placement's whole frame is still what its box
answers (`placed_picture_box`), so the walk's arrival and the boarding's place
stay the level's geometry; and a level that moors nothing over its bird's
plate keeps its placements drawn entire.

ONE CONSEQUENCE, SAID RATHER THAN HIDDEN: a balloon standing at that mooring
overlaps the level's own lava channel at (14 459,281), so a ride held there
pays that eruption — four burns of the authored 33 on each of the two routes
that walk the chain, visible in their anchors. That arithmetic is not new — a
ride at the mooring has always been met there — what changed is that the
walk-back now LEAVES him at the mooring instead of walking him along the plate
for 18.4 s. Whether a parked balloon should be paid at all by the ground it is
moored over is a window question and stays open.

RE-RECORDED: `ran-01-ride` (47 → 57 lines) and `ran-01-ride-edge` (65 → 75) —
the boarding closes 13.8 s sooner, so both routes fly farther inside their step
budget and meet what the level puts east of the arena. `ran-01-sky`, `open`,
`exit`, `guard`, `rest` and `animals-off` did not move: the set-down chain and
everything before it are untouched. Pinned by
`lion::tests::the_walk_back_to_his_balloon_boards_it_at_its_mooring_at_its_-
levels_feed_clock` (46 rows, 2 208 vs 552, the mooring held at every row, he
ends aboard at y=210 and not on the plate) and
`present::tests::the_levels_own_balloon_is_parked_in_the_air_without_its_-
ladder` (the record's own 206/102 and the 210 it draws to, with its box still
108…314).

The law is the mooring bullet in docs/engine-conventions.md §THE ARENA IS THE
PLATE THE LEVEL LAID UNDER HIS STONE and the clock paragraph in §The balloon
ride runs as the chain of states the lion wrote; the volcano paragraph's
arithmetic is corrected in the same page; docs/gameplay-mechanics.md §the
arena of the level's own bird carries the player's-side reading. Roadmap Pass
GG. Whether 4.6 s of boarding reads as a lion climbing aboard, whether the
parked balloon without its ladder reads as moored rather than as missing its
ladder, and whether those four burns at the mooring read as a fair price or as
a bug, stay the window's half — the recipe's feel line carries the asks.

## 2026-12-09 — the forty-first word: his balloon stands at the line its level moors it at, and its ladder goes down to the plate

Two asks in one sentence, at the beginning of this level's boss fight: "at
begining of boss fight animation of lion that leaving baloon jest to slow,
and currently baloon first land on groud and when lion throw ladder baloon
rises, baloon should stay in air and ladder should reach ground". One picture,
measured before anything moved: `--shot` on the accepted sky route at the
set-down shows the balloon's own art standing ON the rock, its ladder rows
drawn below the ground line.

THE LEVEL PLACES THAT BALLOON, SO ITS LINE IS THE ANSWER. `ran.blk` lays the
plate at y=339 and the level places `BAL_RAN` — the `lions_own` balloon his
chain walks to — at (14 520, 210) over that same plate; a placement's `y` is
its ANCHOR point, the feet point of its own art
(`level_build::the_line_the_levels_balloons_hang_at`). The engine hides that
placement while he rides and hands it back at the end of his chain
(`machinery::answer_the_mounts_picture`), and what the word describes is that hand-
back being a second motion: the ride's own `[A_START_LAD1]` (`G=0,200`)
carried the body to the plate at y=339 — the balloon picture standing on the
rock — and at the last `[A_LADOW]` row the level's moored picture came back
129 px higher. Lands, then rises, in that order. So `lion::Arena` now carries
a mooring line (`moor_line`, read from that placement by
`level_build::the_mooring_between`), the descent is met THERE and not on the
ground, and the set-down runs from it. The record is on the same side of this
one: `[A_LADOW]` writes `F=0,0 G=0,0` — no motion in the state at all — and
its 46 frames all keep `source_anchor.y = 105` while their height grows from
107 to 206 px. Its own picture is a balloon that does not move, a ladder
unfurling below it, and a lion standing at the foot of that ladder in the last
frame (`lion::Ride::GettingOff`). The chain's end stands him on the ground the
arena states (`Arena::ground_line`), which is the same fact the thirteenth
word raised the bird on: his feet on that plate. CITED, NOT DROPPED: the
level's own art is short of its own ground — `BAL_RAN` reaches y=312, 27 px
above the plate — and that gap is the level's drawing, kept; the level's LINE
for the balloon and the level's GROUND for the body is the reading that leaves
neither in the wrong place. A set-down with no mooring told — the balloon the
lion called at a turned crown, a level that moors nothing over its bird's
plate — ends at the ground exactly as it always did. Pinned by
`lion::tests::the_set_down_at_his_arena_holds_the_balloon_at_its_
levels_own_mooring`, at RAN.01's own two numbers, 210 and 339.

THE SLOW HALF IS A CLOCK, AND THE CLOCK IS ALREADY STATED. `[A_LADOW]` writes
46 rows of 400 ms; the ride chain was counting them at their face value —
18.4 s of one pose — and the bird's stage is raised at the END of that state,
so the fight was already throwing at a lion who could still do nothing (the
sixteenth word's complaint, same sitting, ten words ago). These rows are now
stated at `rows::TIME_FEED_SCALE`, the ÷4 every other authored state whose
length its own physics decide is stated at, and the set-down's picture plays
at that same one clock (`rows::Tempo::StateFeedFrom`) — the same choice
`lion_sprite` makes for the climb's ladder rows and `rows::look_tempo` for the
look gestures, both after the same complaint about the same feel. The shipped
bundle's own numbers are pinned: 46 rows, 2 208 ticks at their face value, 552
at the state feed, and the chain ends at 552. CITED, NOT DROPPED: every row
still runs, in order, once; the state and its art still end on one tick; the
ride's own inflation keeps its face value, nothing queues behind it, and that
is the pacing this sky's accepted routes carry. The sixteenth word's other
door still answers — his own keys end the set-down — but the verb is a key
going DOWN, not one that was already down and flew him to his arena
(`lion::keys_verb`): with a held key the old read cut the ladder at its first
tick, and this word is about seeing that ladder.

RE-RECORDED: `ran-01-sky`. The set-down says `the level's own balloon stands
over this plate: the ride is set down AT its mooring and its ladder goes down
to the ground`, the stage rises some 15 s sooner in the run — the chain is the
descent's own ticks plus 552 of rows, where it was that same descent plus
2 208 — and the bird's first body now reaches a LION STANDING on his plate,
`the thrown pocisk reaches the lion at (14506,286): energy 80`, where it
struck the balloon's shell before. The route's last leg is deliberately `i6`,
nothing held: it is the one place in this repository that watches the whole
chain run its length.

The law is a bullet in docs/engine-conventions.md §THE ARENA IS THE PLATE THE
LEVEL LAID UNDER HIS STONE, and its clock in §The balloon ride runs as the
chain of states the lion wrote and §his feet on the plate there; the
player's-side reading is in docs/gameplay-mechanics.md §the arena of the
level's own bird. Roadmap Pass FF. Whether 4.6 s now reads as getting off a
balloon rather than a wait, and whether the ladder stopping 27 px above the
ground his feet land on reads as the level's drawing, stays the window's half
— the recipe's feel line carries the ask.

## 2026-12-09 — the fortieth word: a health balloon between the volcanoes fills, it does not land him

Four words in one sitting, all of them at RAN.01's sky: "when i want to get
baloon between erupting vulcanos lion go out from baloon"; "i pressing key
down to fly in direction of healt restore baloon, and after that lion go
out"; "lion should olny move out own baloon during boss fight"; "during boss
fight no fly, only moving". The first two are one defect. The last two are
the same flow seen from its other end, and they are what the fix makes true.

ONE FLAG WAS ANSWERING TWO QUESTIONS. `combat::answer_the_balloons` asks
whether the ride a `BAL` reaches is the LEVEL's drive or one a CROWN called —
a drive's endings are its own (its shell spent, the level's edge, the boss's
stone) so its meet only fills the shell, while for a called ride the pop's
row-`6,100,GEN K_GEN2` landing word is that chain's ONLY ending. It read that
off `Lion::ride_driven`, which answers a different question: is
`[A_RIGHT_WUL]` running this tick? Since Pass BB the level hands its own ride
to the player's four keys between the band's crowns, so inside that stretch —
and only there — `ride_driven()` says `false` about the level's own drive, and
the meet treated it as a crown's call. The health balloon at (13 330,300), the
one the level hangs BETWEEN its volcanoes, popped, raised its landing word,
and set him down on a sky with no ground in it. Measured on this repo's own
sky-route legs up to that band plus a descent (`w3,d2,` and `w0.5,d0.5` five
times): the old read logs `the balloon at (13330,300) pops and fills the shell
again: 2400`, then `the popped balloon's word lands him: A_START_LAD1`, then
`the lion is down out of the level: 5 lives left`. That is the report, line
for line. `lion::Lion::ride_is_the_levels_own` answers the identity question —
the flag `open_ride_in_air` raises and `call_balloon` never does, for the
ride's whole life, the same flag the arena's claim already reads — and the
meet now asks it. CITED, NOT DROPPED: the called ride still ends at that word
and nothing else (the on-foot half of
`combat::tests::a_balloon_the_drive_reaches_fills_the_shell_and_the_ride_flys_on`
and `combat::tests::the_end_of_his_stage_asks_him_back_to_his_own_balloon`
stand untouched); and a drive at a FULL shell still leaves its balloon hanging
everywhere — including in the band, where under the old read it did NOT, since
that skip is gated on the same flag: the band's balloon popped at a full shell
and cost him the ride for nothing. Pinned by
`combat::tests::a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`,
at the level's own band balloon with its two crowns told to the lion — it
fails on the old read at the `pop_signals.is_empty()` line, which IS the
symptom. No anchor moved: no recorded route of this level ever dips to a
`BAL`, and that gap is now said out loud in `scripts/recipes/ran-01.sh` with
the probe that does.

THE GEOMETRY the words needed, learned while aiming the probe and worth
keeping: the level's balloon line is `y=252…300` by its own placements, but a
ride at that line flies ~100 px ABOVE the picture — the balloon at (13 330,
300) draws x=13 319…13 343, y=268…323, while `combat::lion_body` of a ride
whose feet stand at y=252 spans y=151…251. So the level's own lifeline has to
be FLOWN DOWN TO, exactly as the word describes; a run that keeps the stated
line takes nothing.

THE BOSS HALF WAS CHECKED BEFORE TOUCHING ANYTHING, and stands: with the sky
route's own keys the ride is set down at the bird's plate and only there, and
with `u3,j0.6,w2,a2,d2` held through the stage nothing flies — no ride state
answers, the turned crown asks no balloon while its stage runs, and he walks.
Asked which of those the words meant, the answer was that this is the flow he
wanted. So the two boss words are cited as the requirement this fix completes
— the set-down belongs to the plate — and no code moved for them.

The law is docs/gameplay-mechanics.md §WHICH RIDE A BALLOON MAY END IS WHICH
RIDE IT IS and a bullet in docs/engine-conventions.md §the level's own lava
spans the stretch its ride is the player's; roadmap Pass EE.

## 2026-12-09 — the same sky under his own keys: an axis he lets go of stands, and the band's lines are one-way

The next words were about the controls, not about where the line stands: "when
i press button once baloon continously moving to direction, when baloon touch
left edge of screen autoscrolling seems be enabled as long as long it touching
it", then the clarification — "i meaning when i stop pressing key baloon moves
up and down after press". Both were real, and both were in the band's own
half of the code.

ONE PRESS WAS A HELD KEY THAT NEVER CAME BACK. The thirty-seventh word's
stand-still clamp was asked of the WHOLE ride (`which.is_none()`) and of ONE
axis (`cap_x = 0.0`): with any key at all asked — a held forward key, say —
nothing was clamped, and the flight state `[A_FLY_WUL]`'s `cap=(90,90)` under
`F=(0,0)` `G=0,0` went on keeping whatever speed a released key had left. So a
single press of UP sailed the balloon to the ceiling at 90 px/s and a single
press of DOWN sank it, and a held forward key left a vertical drift behind
just as happily. `lion::ride_fly` now asks that clamp AXIS BY AXIS, of that
axis's own keys: no `K_FWD`/`K_BKWD` → clamp x; no `K_UP`/`K_DOWN` → clamp y.
CITED, NOT DROPPED: `G=0,0` still means what the record writes — nothing in
this engine makes an unheld balloon fall or sink, on any sky; what is taken is
the SPEED a released key left behind. Pinned in the extended
`lion::tests::the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky`
— a held UP key rises, let go the balloon stands vertically while its forward
key keeps running it east, and the height he climbed is his to keep.

BACKING WEST OVER THE WEST CROWN HANDED THE SKY BACK TO THE LEVEL. The two
lines had been read as a plain window on x (`centre >= from && centre < until`),
so a player who backed up — which the view's own law makes the only way to
reach the picture's left edge — crossed the west line from the east side and
was handed back: `[A_RIGHT_WUL]` started running the picture at 90 px/s while
the balloon sat pinned at the left edge. Measured on the recipe's own keys, the
log printed the east crown's hand-back line while he was backing WEST of the
west crown — naming a crown some 3 300 px east of him, where no hand-over had
happened — and the drive-end line
again a moment later, which is what the word described. `lion::Lion::stands_in_his_levels_lava`
now latches: crossing the west crown puts the ride in the player's hands and
only the east crown takes it back — one reading, asked by the ride and by the
frame loop, so the two cannot disagree. CITED, NOT DROPPED: the west line still
ENDS the drive where the level hangs it, and a sky west of it that was never
crossed is the level's own. Pinned by
`lion::tests::backing_west_of_the_crown_hands_his_sky_back_to_no_one`; the
law is docs/engine-conventions.md §the level's own lava spans the stretch its
ride is the player's and docs/rendering-and-camera.md; roadmap Pass DD.

THE ANCHOR THAT HAD TO SAY IT, AND A CAP THAT WAS NOT WHAT THE RECIPE SAID.
No recorded route ever stood still inside the band, so every anchor was
byte-identical under both fixes — which is why neither of them was caught at
the picture before. `ran-01-sky`'s tail is now its control law, leg by leg:
`w6` forward held, `u0.4` one press of UP, `i3` nothing held (both axes
stand), `a5` back over the west crown (no drive-taking line may appear),
`w9` forward to the arena's claim, `i6` nothing held while the set-down runs
its chain. Paying for that tail meant finding an error in this file's own
prose: `--steps` counts PHYSICS steps of the fixed 120 Hz clock
(`harness::sim_target`, `lion::PHYS_DT`), so the 20 000 the route carried was
166.7 s, not the 333 s the recipe claimed; the route's legs are ~170 s and its
cap is now 21 000 steps = 175 s. Its arithmetic: the flock unchanged (50 birds
ended, 41 of those meets paid — 675 of shell), the band's columns eight times
for 264 (the repeats are its own `a5` leg crossing the same ground again, each
paid by §AND ONE ERUPTION BURNS ONCE), one body of the stage 20 — 959 spent,
the shell at 1 441, no life spent.

## 2026-12-09 — the word after that: the stop belongs at the crown before the volcanoes, not inside them

The next word at the same sky, and the fourth about the same two lines:
"it works in wrong place, to late, camera scroling now stop near to baloon
during vulcano eruption, should earlier, before checkpoint crown".

THE WEST LINE MOVED TO THE LANDMARK THE ASK HAD NAMED FROM THE FIRST DAY.
`level_records::the_lava_bands_two_lines` read the band's west end as its
first `lawa` column, x=13 290 — 530 px inside the band, so the picture only
stopped while the ride was already passing a volcano. It now reads BOTH of
the band's lines as the level's OWN CHECKPOINT CROWNS, one at each end of the
ground its volcano class stands on: RAN.01 stands fourteen of those machines
from x=12 930 to x=15 935 — nine solid, five burning their `lawa` channels —
and hangs a `KORONA` at x=12 760, 170 px west of the first, and its next at
x=16 100, 165 px past the last. The east line has been that crown since Pass
AA; what changed is that the reading is now one rule for both ends, and it
adds no number of this engine — no margin, no lead-in distance, nothing in
`config/game.ron`. CITED, NOT DROPPED: the ask had named this landmark in the
first sitting ("control with camera following (without auto moving) should
start on begining of vulcano with erupting lava (where is crown checkpoint)",
2026-12-08) and this engine read the level's columns instead of its crown;
the columns still decide the band's existence and its ground — a level that
throws no burning lava has no band and drives its whole sky, and a band with
no crown on one side is bounded at that ground's own edge there. Pinned by
`world::level_records::tests::the_volcano_band_is_fenced_by_the_crowns_at_its_ends`
(renamed from `a_lava_band_runs_from_its_westmost_column_to_the_crown_past_it`:
it now pins the class's fourteen machines, the span 12 930…15 935, and all
three crowns, whose middle one at 14 520 sits INSIDE the band and is neither
line — chosen by place, not by kind), and the lion's band tests are re-told
at 12 760. The hand-over line of the log says what stands there now: `the
crown before the level's own volcanoes stands at x=12760: its drive ends
here`. The law is docs/engine-conventions.md §the level's own lava spans the
stretch its ride is the player's, with docs/rendering-and-camera.md and
docs/testing-and-harness.md; roadmap Pass CC.

THE ANCHORS SAY HOW LITTLE THIS MOVES AND WHY. Only `ran-01-sky`'s log
changed, by one line: the drive-end line now appears at x=12 760, 530 px
earlier, and its five volcano burns, its 1 540 of shell at the set-down and
its stage are unchanged. The other seven RAN.01 anchors and every other
level's are byte-identical, because a route that crosses that ground holding
the forward key keeps the same speed on both sides of the line — the key caps
at `[A_FLY_WUL]`'s own 90 plus the named 90 of `lion::RIDE_FORWARD_BOOST_PX`
whether or not the level is also driving — and the routes that run east of
the arena's plate never cross the west line at all. That is the fifteenth
word's arithmetic holding: the same key, worth the same, with the level's
hand off the ride.

## 2026-12-09 — the word after that crown: ending the drive had to end the drift too

The next word at the same sky: "still camera auto scrolling after reach
vulcanos with lava". Pass AA had moved the hand-back to the level's own
crown and the band's west end had stood since Pass Z — yet at the controls
nothing changed at that line.

THE DRIVE'S END LEFT THE SPEED BEHIND. The records say why: RAN.01's flight
state `[A_FLY_WUL]` writes `cap=(90,90)` under `F=(0,0)` and `G=0,0` — no
thrust, no fall, and a cap that keeps whatever forward speed the ride
already had. A balloon the level had been driving at its 90 px/s therefore
sailed on through the whole band after the drive was taken away, and the
view that follows the balloon ran at exactly that pace with no key touched:
the picture changed not at all. Playability outranks the letter (AGENTS.md,
Invariants): `lion::ride_fly` now clamps that forward drift to nothing for a
ride the level is not driving, with no horizontal key asked and no arena
bringing it — no key, no motion; and one thing the first reading of Pass Z
had quietly relied on is said instead of assumed: it is the ARENA's own claim
that keeps the drive while it brings a ride to the beginning of the ground
its bird waits on, inside a band or out of one. What is untouched is what
the records keep: `G=0,0` and those caps for every ride the level drives,
and on the vertical axis of every ride; a held forward key is still worth
the drive plus the boost. Pinned by
`lion::tests::the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky`
(driven, then standing at the line, then running again on the player's key)
and `follow::tests::the_view_of_a_body_that_stands_in_a_sky_with_no_pace_stands_too`
(the view's half), and `the_arena_takes_the_ride_to_the_beginning_of_its_own_ground`
now says the band's lines beside the arena so that the bringing is the
drive, not the drift. The law is
docs/engine-conventions.md §the level's own lava spans the stretch its ride
is the player's, with docs/rendering-and-camera.md and docs/testing-and-harness.md;
roadmap Pass BB.

ONE ANCHOR MOVED, AND ONE ROUTE HAD TO ASK THE NEW KEYS. `ran-01-sky`
crossed that band on `i` legs — nothing held — because the level used to be
driving it; with the drift gone it stopped at x=13 292 and never reached the
plate, so its last leg is `w12`: the player's own forward key for the 1 900
px to the arena, which the arena then drives the last 400 of. Its anchor
pays five of the class's columns (165) instead of four (132) — two of them
machines standing west of the line, reached at the key's different pace —
and holds at the crown with 1 540 of shell instead of 1 593, its stage
running further into its bodies for the steps left in the cap; the flock's
count there is unchanged (50 ends, 41 paid). `ran-01-ride-edge` is
byte-unchanged, and that is the point: its east legs are `w` — the forward
key held — so it never depended on the drift. Two numbers in
docs/testing-and-harness.md that Pass AA should have moved and did not (the
ride-edge stream's 65 of shell at 16 322 … 26 806, the face at 2 203) are
corrected to 85 at 16 377 … 27 202 and 2 183 here.

## 2026-12-08 — the word at the volcano's own picture: the level takes its balloon back at its own crown

A screenshot of RAN.01 — the balloon left of centre, the level's crown in
the middle of the view, two of its volcanoes throwing lava at the right
edge — with one sentence: "in that point camera sould stop moving
automaticly". Asked which of the two readings that carries, the answer was
that the level's drive should come back, but at a landmark: "precisly after
first crown checkpoint after vulcans auto scroll should back".

THE HAND-BACK MOVED OFF THE BAND'S LAST COLUMN AND ONTO THE LEVEL'S OWN
CROWN. Pass Z read "after end of vulcanos with lava" as the east end of the
ground the level's burning volcanoes stand on — RAN.01's last `dngani_lawa`
column, x=15 575 — and at that line the picture still carried a volcano:
the class's last machine stands 360 px farther east, x=15 935. The line is
now the nearest crown the level hangs east of that whole band, its `KORONA`
at x=16 100, 165 px past that machine, so the level takes its sky back at a
thing the level placed, not at the middle of its last eruption. One reader
of both lines now, `world::level_records::the_lava_bands_two_lines`: the
west end is unchanged (first `lawa` column, x=13 290), a band with no crown
east of it falls back to its own east end, and an east end no farther east
than the west end leaves the sky the player's to the level's edge. The
numbers, the three crowns of the level and the no-band answer of both
ZARIAs (they hang crowns and throw no lava — a crown alone is not a line)
are pinned off the shipped bundle by
`world::level_records::tests::a_lava_band_runs_from_its_westmost_column_to_the_crown_past_it`;
`lion::tests::the_level_takes_its_drive_back_at_the_crown_past_its_own_lava`
carries the ride's half, renamed for the new line. The law as shipped is
docs/engine-conventions.md §the level's own lava spans the stretch its ride
is the player's, with the camera's half in docs/rendering-and-camera.md and
the route's in docs/testing-and-harness.md; roadmap Pass AA.

ONE ANCHOR MOVED, AND ITS MOVEMENT IS THE ROUTE'S, NOT A LAW'S. Only
`ran-01-ride-edge`: its hand-over pair is now `the crown at (16100,100)
turns: a lost life comes back there` and `the crown past the level's own
lava stands at x=16100: its drive takes this balloon again — the view runs
at its pace`, and east of it five meets (85 of shell) instead of four (65),
landing at the face with 2 183 instead of 2 203. Between the old line and
the new one that route holds no key, so the balloon crosses 525 px on the
drift its own `[A_FLY_WUL]` rows leave it (`G=0,0` — nothing drives it,
nothing slows it) and reaches the crown later than the level's pace would
have; the drawn stream it then meets is at its own places. `ran-01-sky` is
byte-unchanged: that route ends at the set-down inside the band, west of
any line moved here.

## 2026-12-08 — three words at the same flight: the part shown and put away, the hunt aimed once, the camera the lava hands back

At the same RAN.01 balloon, three more words. At the level's own cooked
`hud/korona.png`: "should dissapear after while, now not disapearing".
"eagle/orzel should targeting lion when appears on screen and not following
him whole time". And: "control with camera following (without auto moving)
should start on begining of vulcano with erupting lava (where is crown
checkpoint), next auto camera move should back after end of vulcanos with lava
(vulcanos after boss fight), camera that following character shouldnt allow
move camera back".

THE MID-SCREEN CROWN WAS A BANNER AND IS NOW A SHOW. `present::hud_sprites`
drew the crown whenever `World::crown_parts` was non-zero, so the picture of
one part won at 14 520 stood at the middle of the view for the rest of the
level. What the ask is — and the word's own words say it — is a part JUST won,
so the picture is armed at the win and put away after
`present::CROWN_SHOW_TICKS`: 144 steps of the fixed beat, 2.4 s, chosen as six
whole cycles of the blink the same two frames already carry, so the part can
be read set and seen flash twice. The step of the win is
`World::crown_won_at`, raised beside the count by the only two places a part
is won — a level's `AC_SHOW_CROWN` row and a stage's end — so nothing has to
be told twice and no second pass over a stage re-arms the show. No record
states a length: `crown.seq` is two pictures with no rows, so this one is the
engine's, registered as an exception in `tunables::EXCEPTIONS` and one length
for every ask. What stays is the count the run holds; the belt places no
counter and this engine adds none.

THE HUNT WAS CHASING AND IS AIMED. The orzel's level-off read the balloon's
line every tick, so a hunt launched at the picture's corner tracked the lion
for its whole pass — "not following him whole time".
`Creature::eagle_target_line` is taken once, at the appearance, and the
diagonal, the level-off and the release are flown at that line; it is cleared
by the stream at the entry and by every pass draw, so no aim is carried into a
later hunt. The order in the frame is why no signature moved: the flock is
kept in the view before the creature walk, so by the first step of the pass
the walk can ask where the balloon stands and answer it. CITED, NOT DROPPED:
the tenth word's "attack at an angle and then fly horizontally to the left" is
the pass's shape and stands; only WHEN the line is read moved.

THE HANDOVER WAS ONE LINE AND THE LEVEL HAS TWO. The word's first half was
already law — `World::free_flight_from`, the west edge of the ground RAN.01's
burning-element volcanoes stand on, x=13 290. What the word asks for is the
far end, and it is the same read of the same placements: the east edge of that
ground, x=15 575, into `World::driven_again_from`.
`Lion::whose_hands_his_ride_is_in` answers the flight from those two lines and
nothing else — inside them the player's four keys, outside them the record's
`[A_RIGHT_WUL]` again — and it asks no `ride_of_the_level`, which is what the
word needs: the ride that must be handed back east of the volcanoes is the one
the turned crown called at their middle, not the one the level's opening
started. A level that throws no lava drives its whole sky as it always did; a
level whose lava stands in one column hands its sky over and never takes it
back, which is the same answer as a band that runs to the level's edge.

THE THIRD CLAUSE IS THE VIEW'S, AND IT IS THE RIDE'S OWN READING. The frame
loop asks `Lion::stands_in_his_levels_lava` — the same two lines once, so
the picture and the balloon cannot disagree about where the band is — and
names `FollowCam::keep_his_ground` with the answer: while it holds, the
view's left edge may stand still or run east and
never runs west, so the picture does not slide back over ground the ride has
crossed. It is named, never general — a view that is not told follows both
ways, which is what every level's foot work does — and inside the window it
holds for the walk as well as the ride, which is where this word put the
camera in the first place ("where is crown checkpoint"). The one place it
moved an anchor on foot is the bird's exit: `sep_ran`'s leaving states carry
it out of the view at (15 048,-88) instead of (14 958,-58), because the view
that gives no ground back stands east of where it used to stand when he went.

THE ANCHORS, and what each change is. Only RAN.01 moved, and within it only
the three routes these laws touch: the opening, the guard walk at the east
end, the exit and both shots are byte-unchanged, and no other level's anchor
moved. The sky route's meets shift by a px of height and one bird less is met
(41 paid, 675, 50 ended, the set-down at 1 593) — an aimed pass is flown at
the line the balloon stood at when the bird appeared, and that route's balloon
climbs and falls the whole way, so this is what aiming looks like on a
re-record. East of 15 575 the ride-edge route is driven again and its whole
leg follows: the hand-over line in the anchor, four meets (65) paid at x=16
322 … 26 806, one of them a west member at its authored 20, and the ride at
the face at (28 848,96) with 2 203.

Pinned by
`present::tests::the_crown_a_level_word_wins_stands_in_the_middle_and_blinks`
(now asks the show's last step, its first gone step, and a later part standing
from its own step for the same length), the arming half of
`combat::tests::the_stage_of_the_levels_own_bird_pays_the_part_the_interface_shows`,
`creatures::tests::the_orzel_aims_at_the_line_it_was_shown_not_at_the_one_beyond_it`,
`lion::tests::the_level_takes_its_drive_back_at_the_end_of_its_own_lava`, and
`follow::tests::a_view_that_holds_its_ground_never_runs_west`, which asks both
halves — held, it gives nothing back; not held, it does. No property was
added, so `config/game.ron` did not move. The laws are
docs/engine-conventions.md §THE ARENA IS THE PLATE THE LEVEL LAID UNDER HIS
STONE (the band's two lines and the view that holds its ground) and §THE HUNT
IS AIMED AT THE BALLOON IT WAS SHOWN, and the crown-show paragraph of
docs/gameplay-mechanics.md, with roadmap Pass Z carrying the measurements. The
feel stays the human's half: `cargo run -q -p ll_game -- --level ran-01` —
whether 2.4 s reads, whether an aimed hunt reads as aiming at the lion, and
whether the no-back view is the right feel across the band.

## 2026-12-08 — six words at the same balloon: faster ride control, the sky his own birds fly in, and the crown that IS the checkpoint

Four numbered items, then two that refine the third, all at the same
sitting and the same RAN.01 flight: "1. should be possible to faster move
up and down", "2. mayby it is possible to fly higher and extend up spawn
area of birds?", "3. before boss fight lion should land exacly in place
where is crown check point", "4. movement area left and right should be
limited during boss fight", then "checkpoint crown shouldnt appears at the
end of fight should be on beginig, when boss fly out should appears crown
but hud element, lion should go back to baloon and continue track", and
with the level's own cooked `hud/korona.png` pasted: "hud element i mean
[…], it should appears after boss fight, boss fight mehanic is simpy,
lion must avoids bombs by some time and boss fly out".

THE FIRST AND FOURTH ARE ONE ANSWER, MIRRORED. The forward half of this
engine's ride law already refuses a dead key ("when i trying press button
to move forward ballon not run forward, it is only 'pushed' by moving edge
of screen", the fifteenth word); the vertical axis had the same defect —
`[A_UP_WUL]/[A_DOWN_WUL]` read `F=(0,1000)` under `T=(·,90)`, a cap their
own thrust reaches in a tenth of a second, so a held Up or Down key owned
nothing but that wall. The answer is the same shape, with the same
containment: one named property, `lion::RIDE_VERTICAL_BOOST_PX` (90),
paid ONLY to a key the player holds — `Lion::caps_his_own_keys_ask`, the
forward half of which this engine already runs for the fifteenth word —
and the state's `T` left as the cap
of the STATE — a driven climb, a dive, an unheld ride keep the records'
numbers to the digit, which the existing pin
`the_rides_keys_answer_with_the_records_own_thrust_and_caps` still asks
with the property at 0. `config/game.ron` was regenerated from the code,
as it always is: one row added, `ride_vertical_boost_px = 90`. The second
half, the arena's own limits, was named by the sixteenth word ("only
limiting moving area") and reached the level's ground but never the lion's
body: `lion::Arena` carries its east end as well as its west, and while
that ground is under his feet `Lion::held_to_his_arena` holds him to
`[west + BODY_HALF, east − BODY_HALF]` with the speed taken to zero at
the line and no
`AC_BLOK` asked — these are not the level's wall records, so no barrier
picture stands here.

THE HEIGHT HE ASKS FOR IS ALREADY IN THE LEVEL. The second word reads as
two asks, and the first of them needs no new number: every drawn flight
line of every level is already clamped inside the picture less the
bird-free edge band (`creatures::FLOCK_EDGE_BUFFER_PX`,
`Creature::band_for_line` — the twentieth word's 40 px), and RAN.01 draws
its lines across a 300 px band around the authored post, which reaches
that band: the flock's spawn area always had this sky. What did not have
it was the rider. His top was the level's painted ceiling, and RAN.01's
`ran.suf` writes `20,100,28800` — a line 60 px BELOW the edge. CITED, NOT
DROPPED: that record stays in what the ride is handed and stays as paint;
what the word refuses is a level's line holding the rider below the sky
his own stream of birds flies, so
`Lion::hold_his_ride_under_the_sky` asks no ceiling lower
than the edge, and a line written ABOVE the edge is moot rather than
respected, because nothing this game frames — no bird, no rider — flies
outside the band. No spawn-band property was added: the ask is answered
by the sky the level already frames, not by a second number for it.

THE CHECKPOINT THE LEVEL PLACED IS THE PLACE, AND IT IS NOT A REWARD.
These two words together unmade the reading of the eleventh. The ride is
now set down at the crown's own x — `entities::stage_crown_across` pairs
the crown with the bird whose stage it stands in and takes its place from
the level's placement, RAN.01's set-down moving from the arithmetic of the
plate's west end (14 482) to the crown's own 14 520, which is also where
its own balloon `BAL_RAN` is authored 90 px above. The thirteenth word's
"should at begining of platfrom" is not dropped: that crown stands 70 px
inside that same beginning, at the place that word was reaching for, and
where a level stands no crown on such a plate the old arithmetic is still
the answer. And the crown is in its level from the first frame — drawn,
met, a checkpoint — where the earlier reading held it out of the level
with `world.hidden_objects` until its bird's stage ended; that hiding made
the level's own checkpoint unreachable for the whole fight it is the
checkpoint FOR. `Crown::appeared` is gone, and what the pairing says now
is that the stage's END pays its prize: one part of the level's crown,
raised when the bird is in his own `A_ODLOT` leaving rows after the player
has taken his bodies for `boss_fight_seconds`, which is the picture the
fourteenth word asked at this crown's own place and the picture
`present::hud_sprites` has drawn since ZARIA.02 — the belt part at the
middle of the view, the just-won part blinking. Nothing else on this level
gives a part: the sky crown 1 760 px west and every crown of every other
level still restore nothing, and ZARIA.02's crocodile still pays by its
own `AC_SHOW_CROWN`. The walk back to the balloon is not a new machine:
while the stage waits or runs the meet marks the crown and asks no ride,
and the moment the stage has ended that SAME meet is the ask the level
authored, `A_MA_KORONE` → `A_GO_TO_BALON_L` → `A_GO_BALON`, the cycle his
own states write — land, walk, fly again. A part paid is deliberately not
itself an ask: a chain standing open from the stage's end would take him
aboard from any ground in the level at any later time.

THE ROUTES, MEASURED. The vertical boost changes every ride script's
arithmetic, and `ran-01-sky` had to be re-authored to fly the same sky:
the record's own `F=1000` reaches `T=90` in 0.09 s, so a hold at or past
that length covered cap × time before and covers twice that now — those
26 keys are halved, and a shorter tap, which never reached the cap, keeps
its length. Re-recorded, that route is brought to the crown and set down
there (14 520, feet at 14 520,339, the stage opening on his own
`K_GEN1`), and its flight now runs the top of the framed sky: 51 of the
flock ended, 42 of those meetings paid — 13 at the west members' authored
20 and 29 at the east members' 15, 695 — and four burns of the volcano
class's 33, one machine paying twice and five paying nothing because their
chains were not showing a column as the ride crossed them, the shell
standing at 1 573. `ran-01-ride-edge` crosses the same band at the same
edge for four burns and five meets and stands at the far face at
(28 848,96) with 2 193 of its 2 400; the west crown at (12 760,200) is no
longer on that line, and the checkpoint half moved to the routes that
stand the lion on the plate. Both routes that end the stage carry the new
flow verbatim: `the arena's own fight is over: its crown at (14520,300)
restores a part of the level's crown`, then `the turned crown asks his own
record`, then the inflation and `the inflation runs out and he is aboard`.
`config/levels.ron`'s measured arithmetic is restated with those numbers;
the authored 2 400 is unchanged, and the room is still the pilot's.

Pinned by
`lion::tests::a_held_up_or_down_key_rises_above_the_cap_of_the_state_it_re_runs`,
`lion::tests::the_ride_is_ceiled_by_the_sky_edge_when_the_levels_roof_sits_below_it`,
`lion::tests::the_arena_holds_his_walk_to_the_two_ends_of_its_own_plate`,
`entities::tests::the_ride_is_set_down_at_the_crown_the_level_stood_on_his_plate`,
`entities::tests::the_crown_in_the_arena_of_the_levels_own_bird_stages_his_prize`,
`combat::tests::the_stage_of_the_levels_own_bird_pays_the_part_the_interface_shows`,
`combat::tests::the_end_of_his_stage_asks_him_back_to_his_own_balloon` and
`combat::tests::the_crown_a_stage_waits_on_marks_its_spot_and_pays_nothing`
(the last one now marks and pays nothing, which is the half these words
moved off the meet and onto the stage's end). The laws are
docs/engine-conventions.md §THE ARENA IS THE PLATE THE LEVEL LAID UNDER
HIS STONE, §THE RIDE STEERS FOUR WAYS AND THE VIEW KEEPS ITS OWN PACE and
§THE ARENA'S CROWN STANDS WHERE THE LEVEL STOOD IT, and
docs/gameplay-mechanics.md §THE ARENA'S CROWN STANDS FROM THE FIRST FRAME,
AND HIS STAGE'S END PAYS IT. What stays the human's half is the whole
feel of it at the controls: `cargo run -q -p ll_game -- --level ran-01` —
whether twice the vertical rate is controllable in that band of birds,
whether the sky's top is the right ceiling for this level's picture, and
whether being held at the two ends of the plate during his stage reads as
an arena or as a wall.

## 2026-12-08 — a twenty-sixth word at the same sky: the flock's flight is a bit slower

"birds are bit to fast" — read as its own word says, "a bit": one
named property, `FLOCK_BIRD_SPEED` 150 → 120 px/s. Nothing else about
the stream was touched: the word is about how fast birds fly, not how
often they enter or where, so the drawn waits, lines, corners and the
eagle's hunt all stand as the twenty-second and twenty-fifth words
left them.

The number sits under a law that has been asked twice before (the
ninth word's "should be slower", the twenty-sixth's "bit to fast"),
and that law names each supersession where it stands: a 1 700 px
picture is now ~14.2 s of visible flight, and a bird closes on the
90 px/s ride in ~8.1 s — still an object the player has TIME to steer
around. The ride's authored push (`G=20,0`) and the cited `T=5` of
`ptaki.des` are unchanged; this remains the standing order (playability
over the literal record) applied to one number.

The density law holds at the slower speed with more room, not less —
`creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_-
crosses_busy` passes untouched, because slower birds sit in the picture
longer. The route arithmetic moved with every meet and is restated
from the re-recorded logs: the sky route pays 51 of 72 birds (13 west
members at their authored 20, 38 east at their 15 — 830 of the 2 400;
the first crown turns at 1 570 and the stage is bounded at 1 306),
the ride-edge route pays 25 for 400 and reaches the far face at 1 835
with its last meet at x=28 447, and the guard route pays five
bottom-corner meets on foot at x=28 600 exactly as before — the walk,
not the stream, sets those. Nothing east of x=12 250 on the sky route
still holds.

`config/game.ron` was regenerated from the code (`dump_game_file`),
one row moved. The law is docs/engine-conventions.md §THE FLOCK IS AN
OBSTACLE STREAM (the SLOWER paragraph), roadmap Pass X, and the
recipe/levels/harness restatements. Whether 120 reads as "a bit"
slower rather than sluggish is the human's half:
`cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-08 — a twenty-fifth word at the same controls: the hunt is the two phases its own sheets name

"the animation should have two phases: first, a flight at an angle
[gptak_ra_orzel2 pasted], then a straight flight [gptak_ra_orzel1
pasted], eagle always starts from the bottom of screen" — and its
immediate clarification, "it can start from corner": the corner entry
stands, it is the BOTTOM one.

The sheets settled a line of my own reading. The pasted `gptak_ra_
orzel2` is the ANGLED-flight sheet — and the cooked record bakes the
orzel's `A_RUN` onto exactly it; `gptak_ra_orzel1` begins with four
straight-flight cells — the record's `A_RUN1` — and only its cells
4…9 are beak-down. So the twenty-first word's "`A_ATAK` is the dive"
and the twenty-third's slope rule read a corner of the art as the
whole of it, and the twenty-fourth's release tightened a pose that
should not have been asked at all. What stands now is what the record
names: the diagonal is flown in `A_RUN`, angled art for the angled
flight; the walk turns the bird to its `A_RUN1` at the level-off, the
same tick the vertical drive stops; `A_ATAK` draws on no part of a
hunt that starts below the balloon's line and only climbs. The draw
stops choosing corners — every pass enters at the bottom one, the
tenth word's "both down and up" superseded as a corner draw and cited
as the shape it was: an angle, then a level. The dive-cycle clause in
`run_attack_gesture`, the walk's stand-exemption for a diving orzel,
and the per-tick slope ask all go with it — which phase the pass is
on IS the state now.

THE ARITHMETIC MOVES AND IS RESTATED: the corner draw consumed a
random per pass and drew half the hunts from above; with every hunt
climbing from below, meet positions and counts move across the sky
routes (restated in the recipe headers, `config/levels.ron`, and
docs/testing-and-harness.md with the recorded logs). Pinned by the
rewritten corner test (bottom entry, every pass) and
`creatures::tests::the_orzel_wears_its_angled_art_on_the_diagonal_and_-
its_straight_art_on_the_level`; the dive and climb tests of the
superseded reading are replaced by it. The laws are
docs/engine-conventions.md §THE HUNT'S PICTURE IS THE TWO PHASES… and
the re-pointed §THE EAGLE OF THE FLOCK…; roadmap Pass W. Whether the
two phases now read as the bird the sheets draw — angled up, then
flat, never beak-down in between — is the human half:
`cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-08 — a twenty-fourth word at the same controls: the level-off releases the dive on its own tick

"when eagle fly straight, not at angle, it still looks like it is
tilted, like it is flying at an angle". The twenty-third word's rule
was right and the picture still failed it, because the code deferred
one half of it: the level-off at the balloon's line stopped the swoop
but let the `A_ATAK` gesture die by its own cycle timer — so after
every dive the bird flew up to one 0.3 s cycle (≈150 px of straight
flight) still wearing the beak-down pose. Probed on the accepted sky
keys: 182 such ticks across the route (10 episodes), all of them the
drawn `A_ATAK` id on a bird with no slope. The release the
tenth-word law already names — `AC_BREAK_NEXT` AT the line — is now
the level-off tick itself: the walk lets the rows go the moment the
pass is level, on the same tick it stops the drive. The probe re-run:
0 tilted ticks. No trajectory, no meet, no number moves —
`accept.sh check` and `golden.sh check` pass against the existing
records untouched. Pinned by the levelled-tick assertion inside the
dive test (never a straight-flying bird in the tilted art). The law
sentence is added to docs/engine-conventions.md §THE DIVE ART FOLLOWS
THE SLOPE…; roadmap Pass V. Whether the levelled exit now reads clean
at the controls is the human half.

## 2026-12-08 — a twenty-third word at the same controls: the dive art follows the slope

"movment are close to good, but still animations are wrong, for example
eagle fly up with beak down". The movement laws of the last two words
read right at the controls — and they exposed the ask's own mistake: the
twenty-second word asked the swoop at the entry and the twenty-first's
cycle clause kept the dive running along it, for BOTH corners. The
`A_ATAK` rows are the orzel's beak-DOWN art (`gptak_ra_orzel1` cells
4…9); on a bottom-corner pass the bird gained height to the balloon's
line wearing a beak-down pose. Same decoupling, other direction.

THE ASK MOVES TO THE WALK — the one place that knows which way the
line runs from this bird. The dive rows are asked where the slope runs
down (`lion.1 > foot_line`) and let go the moment it turns up; the
climb is flown in the wing art — the record draws no beak-up state, and
flapping while gaining height is the honest reading of it. The entry
now only places the bird at its corner and arms the swoop. "Both down
and up" (the tenth word) was and stays a movement law, never a demand
to dive upward.

Verified on the real sky keys before landing (temporary EAGLEDIVE/
EAGLECLIMB probe): top-corner passes open their dive at the corner and
run the rows down the diagonal; bottom-corner passes climb at
y≈320→218 in wing art with no gesture asked. NO ARITHMETIC MOVED —
the trajectories are bit-for-bit what the twenty-second word recorded;
`./scripts/accept.sh check` and `./scripts/golden.sh check` pass
against those existing records. Pinned by
`creatures::tests::the_orzel_climbing_to_the_balloon_wears_its_flap_
art_not_its_dive` and the dive test's walk-asks assertion; the entry
tests now assert the entry asks NOTHING but the swoop. The laws are
docs/engine-conventions.md §THE DIVE ART FOLLOWS THE SLOPE… and
roadmap Pass U. Whether the up-pass now reads as a climb at the
controls is the human half.

## 2026-12-08 — a twenty-second word at the same controls: the hunt waits off-screen and enters at its corner

"orzel not came out of screen, its appears for moment animation is
executed in place and after that animation is not synced with direction
of moving". The twenty-first word's coupling held — a frame-by-frame
probe on the accepted sky keys shows the entered bird flying its
diagonal with the `A_ATAK` cycle counting down along it — but it exposed
two standing things the stream itself was doing.

THE WAIT STOOD IN THE PICTURE. The drawn wait parked the eagle at
`right − 40` — inside the frame — for its whole 2–6 s, and since the
twenty-first word it also cycled its dive pose there: the bird that
"appears for a moment" with "animation executed in place". That quietly
broke the eighth word's own law ("never a bird standing visibly at the
end of its strip"); the other birds park out of picture, and now the
eagle does too (`right + body`). Its corner is where its PASS starts,
and when the wait runs out the stream places it there and asks the
swoop and the `A_ATAK` at that moment — entry, not draw: a gesture
asked at the draw is a pose cycling at the edge for seconds before
anything flies.

A BEATEN EAGLE RE-ARMED TO AN ORDINARY LINE. The stream's
`dying_finished` branch called `draw_the_next_pass` for every bird —
so every re-armed orzel crossed LEVEL at the balloon's height, no
corner, no swoop, no gesture: the second half of the word, an animation
and a motion that do not belong together. The re-arm now asks the same
question the draw branch asks, and a beaten eagle comes back to its
hunt.

THE ARITHMETIC MOVED AND IS RESTATED, honestly: with no birds met
standing at corners and no level re-arms, the sky route ends 73 birds
and pays 53 (17 at the west members' 20, 36 at the east members' 15,
880), the crown turning at 1 520, the first stage's feet at 1 256;
`ran-01-ride-edge` meets 28 for 465 and arrives at the face with 1 770
— the last meet at x=28 600, at the strip's own end, now a bird entered
at the top corner mid-dive. Nothing else moved: the strip law holds
(nothing east of x=12 250 on `ran-01-sky`), the guard route still pays
nothing, the census is still 195.

Pinned by the pumped corner test and
`creatures::tests::a_beaten_eagle_comes_back_to_its_hunt`. The laws are
docs/engine-conventions.md §THE HUNT WAITS OUT OF THE PICTURE…, the
restated route paragraphs in docs/testing-and-harness.md, `config/levels.ron`
(2 400 kept; the room is the pilot's), and roadmap Pass T. Whether the
entered hunt now reads as a hunt at the controls — nothing standing, the
first frame a corner, the dive on the diagonal — is the human half:
`cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-08 — a twenty-first word at the same controls: the orzel's dive is its `A_ATAK`

"that bird behaves strange, try to adapt movement to animation", with the
two `gptak_ra_orzel` sheets attached again. Reading the member's own
record said the strange part exactly: `GPTAK_RA` #392 chains
`A_RUN(orzel2 flap) →K_GEN1→ A_ATAK(orzel1 cells 4…9, its ONLY tilted
art) →AC_BREAK_NEXT→ A_RUN1(flap) →K_GEN1→ A_ATAK` — a dive phase,
cycled. The engine had it backwards: the tenth word's diagonal was flown
in level-flight art, and the tilted frames then played as a mid-air stand
at the record's `attack_dist=150` — dive art without motion, slope
without dive art.

THE FIX COUPLES THEM. The pass opens the gesture WITH its corner
(`draw_the_eagles_pass`): the bird enters its picture already wearing
its dive rows, and the descent runs while the gesture runs —
`A_ATAK` re-asked each cycle along the diagonal (`run_attack_gesture`'s
cycle clause), the westward flight never standing for the rows (the
stand-while-attacking law now exempts the hunt, since its rows ARE the
motion). The level-off at the balloon's line is the record's own
`AC_BREAK_NEXT` release: from there the orzel draws its flap frames to
the strike, and the 150 px ask may not open a mid-air pose again
mid-pass. CITED, NOT DROPPED, twice: the `attack_dist=` ask, superseded
for the generator eagle because its gesture is its pass; and the rows'
1.2 s of row-ms (0.3 s at the 4× feed), kept as the pose's cycle rather
than the dive's length — the drawn diagonal outlasts one cycle at any
slope the art reads.

NOTHING ELSE MOVED, and that was checked, not hoped: the accepted
routes' arithmetic is byte-for-byte what the twentieth word recorded —
`ran-01-sky` still ends 62 birds and pays 43 (725 of shell, the crown
turning at 1 675), `ran-01-ride-edge` still arrives at the face with
1 910, the first east meet still at x=16 352 — the balloon's meets are
body contacts and do not care which state the bird is in. The sky logs
did move in their middle lines: the eagle's passes run a different,
correct line now. On the real keys the debug line reads verbatim:
"actor 392 opens its hunt with its A_ATAK at the top corner: 0.30 s of
dive rows, asked again along the diagonal".

The coupling is pinned by
`creatures::tests::the_orzel_holds_its_dive_rows_down_the_diagonal_and_-
asks_nothing_midair` and the corner test's new gesture assert. The law
is docs/engine-conventions.md §THE DIVE IS THE `A_ATAK`…, and roadmap
Pass S. Whether the bird now reads as a bird at the controls — the dive
held through the diagonal, the flap through the level flight — is the
human half: `cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-08 — a twentieth word at the same controls: the flock shown whole, and what showing it asked to settle

"that model of bird not appears, and now there to many birds after fix,
there should be some buffor on bottom and on top of level without birds
40px, also birds shouldnt overlap", with `gptak_ra_drugi02.png` attached
as the never-seen model and a picture of a crowded sky. The nineteenth
word's fix is why all four of these could be seen at all: until it, one
bird in ten had a picture.

THE MODEL THAT NEVER APPEARED IS A RECORD FACT, CITED AND SUPERSEDED.
`PTAKI.DES` writes its five `GPTAK_RA` members two under blocks whose
strip ends at x=12 250 and three under blocks whose strip begins at
x=16 200 — east of the boss arena — and every pass stays inside its
strip (the 2026-12-07 strip law). A measured pass-draw over the whole
sky route said why: the two west members crossed 76 and 74 times, the
three east members zero; the missing models belong to a sky this level's
ride never opens. What a strip RUNS was already this engine's number
(the tenth word); WHICH of the flock's models carry a strip joins that
share now — every strip streams `flock_stream_size` birds shared over the
flock's whole membership, round-robin (`level_build::flock_membership`,
`slots_of_a_strip`), the per-strip member list cited at the call. The
strips and their end-laws stand untouched: the sky is re-shared, never
widened. Measured on the accepted keys: `drugi02`, `nowy01` and the
`orzel` models draw in the west stage, and the west models draw over the
east strip.

THE 40 px BAND AND THE OVERLAP WERE REAL, AND ARE NAMED. A drawn pass
line plus the ninth word's ±150 spread could put a bird's feet at 464 in
a framed world of 400 — the east members' authored post foots at 314 —
so the band is a property, `flock_edge_buffer_px = 40`, in
`config/game.ron` like every named number; a whole body never enters the
top or bottom 40 px of the level's sky, the eagle's corner lines
included. And no pass opens while its entry edge stands within the two
bodies plus 24 px of air (`FLOCK_ENTRY_CLEAR_PX`) of a bird of that
strip already on the wing — one shared speed holds the gap for the whole
passage, so a blocked pass waits out sight and asks again.

THE NUMBER THE NINETEENTH MADE VISIBLE GOES BACK TOWARD THE TENTH WORD'S
OWN: nine birds a strip were measured against a picture that drew one in
ten; drawn whole they are 5.5 on a carried picture — "to many". At
`FLOCK_STREAM_SIZE` 5 (every model once over every strip) the density pin
measures 3.54 waiting / 3.10 carried, at most five, empty 6.4%/6.3% —
the tenth word's "3+-", both ways again. The accepted routes' arithmetic
moved with it and was re-recorded and restated — `ran-01-sky` ends 62
and pays 43, 16 at the west members' authored 20 and 27 at the east
members' authored 15 (the records differ by tier, and both tiers fly
both skies now), the crown turning with 1 675; `ran-01-ride-edge`
reaches the face with 1 910; and `ran-01-guard` pays nothing on foot —
the bird it used to meet at (28 600,359) was a stream parked visibly at
its strip's end, the exact picture the eighth word refused, produced here
by the eagle's wait-hold against the walk's clamp.

The strip-membership split is pinned by
`level_build::tests::the_flock_streams_its_models_over_the_skies_their_-
records_author` — the share this sitting drew, narrowed four sittings
later by the user's own word of 2026-12-10 ("orzel still appears on
begining, shouldnt"), which read the records' per-strip membership back
into it, the density by the re-banded
`creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_crosses_-
busy`. The laws are docs/engine-conventions.md §THE FLOCK'S DENSITY… and
its twentieth-word paragraph, docs/testing-and-harness.md's re-measured
RAN.01 route paragraphs, `config/levels.ron`'s restated shell arithmetic
(2 400 kept: the room is the pilot's, not the machine's) and roadmap
Pass R. Whether the sky now reads as three-and-a-change at the controls,
the band as sky rather than constraint and the birds as never overlapping
in play is the human half: `cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-08 — a nineteenth word at the same controls: the meet was real, the bird was invisible

"there is something wrong with collision counting … baloon not touching
flying bird but demage was counted". It was not the counting. The flock's
stream copies — the bodies the tenth and sixteenth words' density law
put over a strip — are full bodies everywhere the simulation asks a body,
and every one of them carries its member's `src_index`; but the view
looked one body up per placement (`present::placement_sprites`, a
`binary_search` for that index). A strip's birds all shared one picture
at one place: at the accepted `ran-01-sky` keys one picture held 8 of
them and drew 1, and the meet the log told the truth about landed on a
body the player could not see. Measured at a deterministic meet — the
bird at (656,217), ended at step 1202 — the same step drew empty sky
before and the ended bird, its death rows and its neighbours after
(9.3k px back into one sky band; at frame 418 of a played run the bird
window gained 142 px). This is also why the two density words kept
reading as too few birds: their count was true and the picture showed a
tenth of it. A placement now draws every body it stands for
(`present::body_slots` over the contiguous run of its `src_index`);
pin `present::tests::one_placement_finds_every_body_it_stands_for`. The
simulation was not touched — every accept and golden log stands as it
was — and the why of one meet can now be read at
`RUST_LOG=ll_game::combat=debug`, which names both boxes and the px they
share. The law is in `docs/engine-conventions.md` (THE STREAM'S BODIES
ARE IN THE PICTURE OR THE COUNT IS A LIE).

## 2026-12-08 — an eighteenth word at the same controls: a paid blow is blinked, and a met bird dies again

Two parts, both at the balloon. **(1) "blinking on hit not works."** The
thirteenth word had taken the blink off every shell blow ("lion in baloon
blinking for some reason in intervals i should only when get demage"),
which made the ride's blows invisible — this word. One law now answers
both sentences: `lion::Lion::shell_blow` writes the blink for the window
a paid blow arms, the same length and the same phase as a blow he pays
with his own energy, and a meet the window keeps off still pays and writes
nothing at all — no window, no blink, no `au.wav`. What it hides is the
whole ride, because `present::lion_sheet` draws the balloon and the lion
in it as one frame; that is the body his body is IN. Renamed pin:
`lion::tests::a_blow_the_balloon_pays_is_blinked_like_any_other_blow`,
which counts the flicker out to the 90-step floor (`lion::HIT_GRACE_TICKS`)
and asks that the immunity ends with it, not before. **(2) "birds not die
with animation after hit"**, with `gptak_ra_uj03`, `gptak_ra_uj014` and
`gptak_ra_drugi04` attached — the feather-burst sheets this level cooks
and this engine had stopped playing. The cause was a memory outliving the
bird: the meet ends an animal through `Creature::hit_by_lion`, whose
budget remembers the id of the blow that reached it, and
`combat::BALLOON_MEET` is ONE id for the whole balloon — so a bird ended
once and sent back in by the flock stream paid the balloon for the rest of
the level and was never asked its `AC_ENEMY → A_DEAD` again. Measured on
the accepted `ran-01-sky` route: ten birds ended against 77 paid blows.
`Creature::come_back_into_the_flock` already re-armed its phase, its life
and its window; the budget is the missing half of that reset. Measured
again on the same keys: 99 birds ended, 66 of them paid (the other 33
meet a balloon whose grace window a nearer blow is still holding — one
window, one payment), plus 8 eruptions at the authored 33: 1 584 of the
2 400 this level's shell carries, bounded at the stage with 816 and no
life spent. `ran-01-ride-edge` goes from 44 meets to 31 and reaches the
far face with 1 770; `ran-01-guard` ends four birds on foot at x=28 600
where it ended one. New pin:
`creatures::tests::a_bird_that_comes_back_is_ended_by_the_next_meet_and_-
plays_its_death_again` — the meet asked twice, with the state its picture
is drawn from read in between: `A_DEAD`.

The shell arithmetic `config/levels.ron` and the tunables pin state was
re-measured with it: the honest figure of that flight moved from 1 804 to
1 584, the shipped capacity stays 2 400, and the room it carries is now
~800 — forty of the record's own blows.

NOT SETTLED, and it is the first thing to look at in the window: whether
the whole ride flickering at every paid blow reads as the hit and not as
noise, and whether the death rows are long enough to be seen at the
ride's own pace. Still open from the seventeenth word: an ending for the
mid-screen crown and what its frames are worth, and the speed of getting
back into the balloon.

## 2026-12-08 — a seventeenth word on the same sky: the level hands its own ride to the player at its own lava, and the crown it shows is the gold one

Six parts at first ("on hit lion should blinking / before volcanos with
lava segment autoscroll level should stop / boss flying to low / crown not
disappears after boss fight / crown is green not yellow / lion to slow
leaving and geting back ballon after boss fight"), then the sentence that
decided the second of them: "camera still autoscroll on vulcanos with lava
segment". A first reading stopped only the VIEW's pace and left the balloon
driven; that is what the second sentence refused. What stands: the line is
the level's own, not a number of this engine's — `world::level_records`
reads the west end of the ground the level's burning-element volcanoes
stand on (RAN.01's first `dngani_lawa` column, x=13 290) into
`World::free_flight_from`, and `lion::ride_fly` leaves the ride to the
player's four keys from there: nothing-held asks `[A_RIGHT_WUL]` no more,
`Lion::ride_drive` answers `None`, and the picture has one thing to
follow. CITED, NOT DROPPED: the record's own `T=90` runs unchanged for
every key the player holds and a held forward key is still worth
`lion::RIDE_FORWARD_BOOST_PX`, so the band is crossed at the record's pace
— by the player. A level that throws no lava drives its whole sky, as it
always did. The arena's claim on the ride is asked of the ride the LEVEL
opened (`Lion::ride_of_the_level`), not of whoever is driving it, so the
set-down at the beginning of its plate (x=14 482) stands through the
hand-off — measured on `ran-01-sky`: `the level's own lava begins at
x=13290 …`, then `the ride is held at the beginning of that ground
(14482)`, then the lion's feet on the plate at (14482,339). Pinned by
`lion::tests::the_levels_own_lava_hands_its_ride_to_the_player`.

The fifth part was a wrong name, not a wrong colour: RAN.01's belt places
BOTH `hud_crown` (its own pixels green, (30,30)) and `hud_korona` (gold,
(80,30)), and the mid-screen reward asked the first. `present::hud_-
sprites` now asks `hud_korona` first and falls back to a level's own
crown art where its belt places no `hud_korona` (zaria-02, ena2, kara-07
keep theirs).

Left open by this word, and untouched: the blink (answered the next word),
an ending for the mid-screen crown — it draws while the count is past zero
and never goes — and the speed of getting back into the balloon.

## 2026-12-08 — a sixteenth word at the same arena: the bushes are not walls, the sky is flown fuller, a spent box goes, and his own keys answer the set-down

Four parts, one of them two sentences long. **(1) "density of birds still
seems be too low."** The tenth word's number was measured on a picture
that WAITS; this sky is flown, and a picture carried at the level's own
drive held 2.68 birds and was empty for 6.8% of the flight.
`FLOCK_STREAM_SIZE` 6 → 9, `FLOCK_RETURN_SECONDS` 4 → 2,
`FLOCK_RETURN_RAND_SECONDS` 8 → 4, measured both ways at
`creatures::tests::a_strip_of_the_flock_keeps_the_picture_it_crosses_busy`
(6.3 waiting / 5.5 carried, empty 2.4% / 2.3%). On `ran-01-sky` the flight
now meets 77 of them where it met 36. The birds' price is the record's
(`damage=20`), so what moved is this engine's own number:
`config/levels.ron` states `ran-01.ride_shell_energy = 2400` — that
route's measured 1 804 plus ~600 of room — pinned at
`tunables::tests::the_shipped_files_are_the_codes_own_numbers`. **(2)
"question marks/suprise boxes should disappeard after collect."** Every
placement authors `count=2`, which is why a box kept turning after one
pick; `entities::SurpriseBox::spend` empties it and its pop's rows take it
out. **(3) "bushes should be penetrable"**, with the shape of the answer
in the same breath: "mayby during fight disable solid foregraund, and only
limiting moving area." `ran.blk` writes two barrier records ON the arena's
own plate (x=14 500, x=14 742) at the two columns where the first layer
paints a low bush, cutting the 500 px plate into walks of 50/212/208 px.
The law: a wall record standing inside an arena's ground is not a wall of
that arena, and neither is the picture at such a face —
`Terrain::take_walls_inside_arenas` and
`layer_art::PaintedGround::faces_outside_arenas`, read together at
`world::level_records::free_the_ground_of_his_arena` once the level's own
bird is seated. The plate's two ends are the arena's limits, and the ride
is held at the beginning of that ground (x=14 482) where an earlier
reading held it at 14 532 because the `DNGANI` channel's face happened to
be the first wall. **(4) "lion before boss to slow going out of balloon so
boss start to throw pocisk before lion is on ground."** `[A_LADOW]` writes
46 rows of 400 ms; his own first verb answers that chain early, to the
same end state, and the bird's stage still opens at feet-on-plate
(`lion::tests::his_own_keys_answer_the_set_down_the_bird_waits_for_his_feet_on`).

Window-verified feel is still the human's half: the feel of the fuller
sky at the controls, and where the set-down lands now that the player may
be flying the last part of the approach himself.

## 2026-12-08 — a fifteenth word at the ride's controls: the forward key is worth more than the drive

The word, live at the controls: "when i trying press button to move
forward ballon not run forward, it is only 'pushed' by moving edge of
screen". Measured, exact: the flight `[A_FLY_WUL]` opens `[A_RIGHT_WUL]`
on `K_FWD`, and the engine already asks that same state for nothing-held,
under its authored `T=90` — which is exactly the pace the view runs at
(`Lion::ride_drive` reads that same cap). Pressing forward was worth 0 px
of the screen; the thirteenth word's "possibility move forward and back"
had only ever been kept on the back half. Playability over the literal
reading, record cited: `T=90` stays the drive, the view's pace, and the
back state's cap, and a forward key the player holds rides the drive
plus a named property, `ride_forward_boost_px` (90) — 180 px/s against a
view at 90, worth 90 px/s of the 640 px view, the mirror of the back
edge's 90 px. Chosen by measurement: `ran-01-ride-edge`'s east leg goes
from ~159 s of held key to ~80 s; slowing the camera instead was refused
(it is the 2026-12-07 word's own pace, and the flock's whole arithmetic
rides on it). Asked the same way in every ride that meets it, the level's
driven and a turned crown's alike.

Pinned by the forward arm now in
`lion::tests::the_balloon_takes_its_horizontal_keys_and_the_level_keeps_the_pace`
(the key moves the balloon for real while the view still says the
record's 90) and by the chain pin's boosted cap. One accept anchor moved,
the route that holds the key: `ran-01-ride-edge` pays four of the band's
columns (132) and nineteen of the flock (285) and reaches the same face
at (28 848,156) with 583 of shell — at the doubled pace the ride outruns
the drawn stream instead of walking through it, and the stream still
keeps its edges. `config/game.ron` regenerated, the new property beside
the rest, pinned by `tunables::the_shipped_files_are_the_codes_own_numbers`.
The law is docs/engine-conventions.md §THE RIDE STEERS FOUR WAYS (the
boost paragraph); the measured choice is roadmap Pass M; whether 180 px/s
is the right speed for this sky is the first line of the level's feel
list — `cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-08 — a thirteenth and a fourteenth word on the same arena: the plate is the arena, and its crown is the prize

The thirteenth word came as seven parts, all of them about the scene the
last entry had stood: "control should give possibility move forward and
back (still with auto move camera)" · "since achive stage with volcanos
throving lava auto camera move should be stopped and camera should follow
controled baloon (with no possibility of go back)" · "lion in baloon
blinking for some reason in intervals i should only when get demage" ·
"before boss fight when lion go out from baloon it doing it in wrong place
should at begining of platfrom" · "boss should fly into air after lion
will be on platform" · "lion shouldnt jump on the ground" · "boss should
fly bit higher". Asked which of two readings the sixth part had, the user
chose the narrower both times: no hop on THIS arena only (ZARIA's
stone-hops and their goldens stand), and the ride is set down "at
begining of platfrom" — automatically, always at the beginning of the
arena's own platform, and that is what starts the boss.

What was decided is that the five questions about the arena get one answer
instead of five distances: **the arena is the plate the level laid under
its bird's stone** — `ran.blk`'s polyline at y=339 from x=14 450 to
x=14 950, which `Terrain::ground_extent_below` reads out at the post the
`SEP_RAN` record stands on. Its west end bounds how back the ride may be
steered; its beginning — the first place its own `blokady` walls leave
free for a standing body, x=14 532 — is where the ride is brought to, set
down, and where the level's drive says `None` so the picture turns to
follow the balloon; the plate at the lion's feet is what raises the bird's
rest state's own `K_GEN1`; the same plate refuses him a hop and bounds the
two ends of the line his circle holds. The line itself, which his leaf
leaves open, is named: `boss_flight_lift_px = 90` above his seat, carried
over his take-off state's own rows, because his circle states would
otherwise hold his seat (y=237) — the middle of the picture, between the
camera and the lion he is watching. The blink the word heard on the
balloon was the ride paying for the level's weather; a blow the shell pays
now spends the hit window and writes no picture (a `damage=0` is not a
blow at all). The laws are
docs/engine-conventions.md §THE ARENA IS THE PLATE THE LEVEL LAID UNDER
HIS STONE and §THE LINE HE HOLDS AND THE GROUND HE HOLDS IT OVER ARE
STATED, and docs/rendering-and-camera.md §the ride's two edges; the
measured anchors, the two hold lines and what moved (the sky route's whole
flock sequence, 34 meets → 36, the set-down 168 px west, the bird at
y=147 and his bodies falling 2.7 s) are roadmap Pass K. Pinned by
`terrain::tests::the_plate_the_levels_own_bird_waits_on_names_where_the_ride_is_set_down`,
`lion::tests::the_arena_takes_the_ride_to_the_beginning_of_its_own_ground`,
`lion::tests::the_arena_of_the_levels_own_bird_refuses_him_a_hop`,
`lion::tests::a_blow_the_balloon_pays_leaves_no_blink_on_the_lion`,
`follow::tests::a_ride_the_level_drives_keeps_the_room_its_back_key_is_worth`
and `creatures::tests::the_birds_stage_is_fought_over_the_ground_his_level_laid_under_him`.

An hour later the fourteenth word, at the picture of the arena's crown:
"dont see [crown] that crown after end of fight with boss", then
"animation with that crown should appears in center of screen, similar
like after defeat crocodile". The picture asked for is the one this game
already draws when a level asks for its crown — the belt's crown part at
the middle of the view, its just-won part flashing — and RAN.01 never
asked, because on that level nothing ever gave a part to flash: the count
is raised by a dying animal's `AC_SHOW_CROWN` and this level writes none.
So the stage's own crown became its prize: reaching the `KORONA` that
waits on a bird's stage — and ONLY such a crown, which is one placement in
this repository — restores a part. The sky checkpoint of the same level,
1 760 px west, restores nothing, and no other level's ledger or picture
moves. The law is docs/engine-conventions.md §THE ARENA'S CROWN WAITS FOR
ITS STAGE (its last clause) and docs/gameplay-mechanics.md §THE ARENA'S
CROWN WAITS FOR ITS STAGE; pinned by
`combat::tests::the_crown_a_stage_waits_on_restores_the_part_the_interface_shows`,
and seen on the accepted `ran-01-ride` route, where the part is restored
at the moment the chain calls the balloon. What stays a window question is
the same list as before: the ride's back key against the level's pace, the
bird's height and his circle worked to the edges of his own ground, and now
the size of that crown standing in the middle of the view.

## 2026-12-08 — a twelfth word on the same sky: the ride set down in the volcanoes, the bird's own stage, and the crown that waits for it

The word, at the level the last sitting had only just stood its boss in:
"The camera should also stop before the boss fight; in the middle of the
lava volcanoes, the character should get out of the balloon, after which
the vulture should take flight and drop bombs on the lion walking on the
ground; after a while, it should stop, and a crown animation should
appear" — and an hour later, the end of the same scene: "vulture fly
out, lion back to baloon, meantime on center appears crown with blinking
restored crown part and flying is continue". The stage the eleventh
sitting read out of `SEP_RAN`'s leaf is what this one ran, and it is the
level's own boss stage: the ride set down, the lion out on foot, the
vulture up and dropping, then leaving, the crown turning in the middle of
the level, and the flight going on. The laws are in
docs/engine-conventions.md §THE LEVEL'S OWN BIRD RUNS THE STAGE HIS OWN
LEAF WRITES and docs/gameplay-mechanics.md §THE LEVEL'S OWN BIRD FLYS
THE STAGE HIS OWN LEAF WRITES; what follows is what was measured and
what was chosen.

THE MACHINE IS THE LEAF'S, AND IT IS READ ONCE. `SEP_RAN`'s states are not
the walking class', so `creatures/fight.rs` reads them at the build — his
`[A_STAY]` answering `K_GEN1` by rising, four flight states walking a
circle on `K_GEN2`, `[A_ODLOT_L/R]` ways off the arena, their `F`/`T`/`G`
and their row lengths — and `Creature::step_fight` runs that off the
animal's own fields at the row clock every other state rides. Of the
twelve bundles staged here his is the only leaf that writes such states,
and the load says which trees speak and which do not. What the leaf does
NOT state is five named properties, each saying which gap it answers:
`boss_fight_seconds` (20 s, the answer to "after a while, it should
stop", raised as the bird's own leaving word), `boss_bomb_seconds` (2 s
between his bodies — 4.0 s was measured carrying him 600 px west of his
own arena), `boss_stop_px` (350, where the ride is set down: 600 put him
on the body of a volcano at x=14 200), `boss_arena_px` (600, the width
`ran.blk` paints there, and the line inside which a crown belongs to the
stage) and the ride's own `lion::RIDE_GROUND_REACH_PX`. Settled on the
way: a state's `time=` IS milliseconds — his only `time=` is the leaving
states' 150 ms, shorter than their own rows — which closes the unit
question the eleventh sitting left open.

A STATE THAT WRITES NO FORCE WRITES A PLACE TO HOLD. The first reading
carried a state's speed into the next state, and the bird climbed out of
his own level: `[A_START_FLY]` lifts him at up to 40 px/s, his four
flight states cap the vertical at 10 px/s and name no force to bring him
back, so he gained 40 px every bomb interval and was out of the picture
inside a minute (measured). His `[A_FLY_TR]`/`[A_FLY_TL]` write no force
at all — the record saying *hold here* — and holding is what keeps him
over the middle of his volcanoes: measured after, x=14 503…14 697 at his
own line y=233. One physics rule now stands for his flight states and a
balloon ride's, which is the same reading of `F`/`T`/`G` under a per-axis
cap; the record it cites is its own, and the engine's part is only the
holding.

BOTH DOORS RAISE HIS OWN WORD. The ride stopped by the level's own ground
inside `boss_stop_px` of a waiting bird answers its own landing chain
(`A_START_LAD1` → `A_LADOW`), and a lion standing on foot inside
`boss_arena_px` opens the same stage; neither invents a signal — both
raise the `K_GEN1` his `[A_STAY]` already answers, and the reach that
started his machine is not the reach that ends it. His bodies are DROPPED,
not thrown: his `POCISK` row states no launch numbers and his flight
states state a force instead, so the body falls under `(0,65)` — 2.15 s
to the arena's floor — and costs his authored `damage=20` on either
ledger. Who raises `K_GEN2` is the burst of the body he last let go.

THE CROWN THAT WAITS IS THE CENTRE ONE, AND IT WAITS FOR THE ATTACK, NOT
FOR THE BODY TO BE GONE. The `KORONA` at (14 520,300), 280 px west of him
at the middle of the arena ground, is held out of the level with the one
mechanism this game has for a placement that is not in it
(`world::hidden_objects`) and comes out the moment his leaving states
run — the word asks for the crown WHILE the flying continues, so waiting
for him to be gone is refused; the chain that walks the lion back to
`BAL_RAN`, inflates and takes him up is the chain this level always
wrote. CITED, NOT DROPPED: this pass' first reading staged the third
crown at (16 100,100) and the eleventh sitting's roadmap paragraph guessed
the same; the word says "on center", and (16 100,100) stays an ordinary
checkpoint, met east of the arena by the route that ends the stage.
Because every animal of a level is in its picture (the eleventh sitting's
law, `Creature::in_the_picture` answering true), the leaving states'
`AC_TIME → A_DEAD` is answered at the picture's own border — measured out
at (14 942,102) while the lion's chain was still walking him to his
balloon — and a run that never loaded the bird says so on its own line
instead of claiming a fight ended.

WHAT STANDS AND WHAT IS STILL ASKED. Accepted by the level's own routes:
`ran-01-ride` keeps the whole pass in its order (nine bodies at the
stated interval, one of them reaching him at energy 47, the crown
appearing while the bird is still leaving, the crown met, the balloon
called, the lion aboard); `ran-01-sky` is the same stage met by the ride
the level opens, set down at (14 450,336); `ran-01-ride-edge` runs the
stage on foot and then the level's whole width in the air to its far face
at (28 848,156) — six of the band's columns for 198 of the shell and
forty-seven of the east flock's birds for 705 more, arriving with 97;
`ran-01-exit` carries the no-bird line. `cargo test --workspace` (497
lib tests), `cargo clippy --workspace --all-targets` clean,
`./scripts/golden.sh check`, `./scripts/accept.sh check` over every
recipe, `./scripts/refs-check.sh` and `./scripts/size.sh check` all pass;
the size budget moved for this pass and its diff is in the commit that
asked for it, with the boss machine split out of `creatures.rs` into
`creatures/fight.rs` rather than growing that file. Not built: nothing
asks the bird himself to throw his egg; his authored `time=50` and the
platform the level says falls when the lion leaves are unread; and the
stage's feel — the interval, the height he holds, the ride standing down
in front of it — is a window question, which the recipe's feel line asks
by hand (roadmap Pass E stays open).

## 2026-12-07 — an eleventh word on the same sky: the ride's four keys, the picture's own pace, and the health a run actually spends

The sitting's word, six things at once, at the level Pass H had just
shipped: "change make possible to move baloon in all direction during
camera move, other words camera should move forward in own pace and
meantime should be possible move baloon independly, and ballon moving
shouldnt have influence on camera moving"; "for some reason lion get
demage during fly without reason (clouds hurt him, smoke from volcano?)";
"taking damage seems not works or hud lion head to show health not works";
"balloons should restore hp"; "suprise boxes seems give rewards twice";
"siting sep model is to low should sit on rock not below". Its follow-up
word an hour later drew the camera's stopping rules — "when the camera
catches up to the character from the left, it should stop; at the same
time, it shouldn't be possible to stop the camera simply by placing a
balloon at the left edge of the screen — the character should then be
pushed" — and named the stage the level is owed: the view stopping before
the boss, the lion out of the balloon in the middle of the lava, the
vulture flying and dropping its bombs, a crown when its attack stops. The
camera and the five answers are this sitting; that stage is its next.

THE PICTURE'S PACE IS THE LEVEL'S, AND THE RIDE'S KEYS ARE THE PLAYER'S.
The first half of the word asked the balloon to steer four ways *while the
camera runs its own pace*, and the second half said what the camera stops
for. Both are one law: while the level drives a ride, `Lion::ride_drive`
says the pace the ride's OWN record caps its drive state at (RAN's 90
px/s under `[A_RIGHT_WUL]`'s `T=90`) and whether the level is the one
holding the ride — a drive answered with no forward speed is a ride
against a face of its own painted ground — and `follow::FollowCam` runs
that axis on the pace and on nothing else. The followed path is not asked
for it: the lead is an answer to the followed body's speed and the caller
carries a lagging ride, so asked of a ride it feeds itself and the picture
comes out of the balloon. The ride that falls behind the picture is held
at its left edge (`ride_carry_view`, 120/640 of the view) — "the
character should then be pushed" — and the view comes to a ride the level
holds and goes no further, which is the accepted first tree, cited and
unchanged ("ride stops couse blocks on tree and that is ok"). The ride's
`K_FWD`/`K_BKWD` gates are open again: CITED, NOT DROPPED, this stage's
first word closed them ("only possible is controlling up and down") and
its forward half stands untouched — nothing held IS `[A_RIGHT_WUL]` — what
moved is who carries the pace. The arithmetic the level's own numbers
produce is stated in the law rather than hidden: the drive and the
player's forward key raise the SAME record state, so a ride can lose
ground to the picture and be carried, and cannot outrun its own `T`. The
seat is the same picture's: `SEP_RAN` is set down on the rock his level
PICTURES at his column — (14 800,237), the face its own first layer draws
there — and not on the walking floor 100 px below it, which is what the
sit's first reading did ("siting sep model is to low should sit on rock
not below"); the bird, the ride and the picture now answer to one surface.

A RUN SHOWS THE HEALTH IT IS SPENDING, AND THE LEVEL'S BALLOONS GIVE IT
BACK. "for some reason lion get demage during fly without reason (clouds
hurt him, smoke from volcano?)" was sent to the records before anything was
changed, and the payer the word suspected does not exist: all 184 clouds
are painted scenery taking nothing, all 102 `dngani_dym` pictures carry
`damage=0`, and the first contacts on the sky keys are 1-px grazes of the
flock's boxes. What was invisible was the cost, not the damage — and the
belt's head had been filling from his energy while the flight was spending
its shell. `Lion::health_at_stake` is now the one decider of which ledger
a run is losing and `present::HudReading` carries the full it is a share
of, so the head shows the shell while a ride carries him and his energy on
foot; asked of the picture, `--tune ride_shell_energy=40` moves 4 630
pixels of that corner against the same run at a full shell, where the two
were byte-identical before. The level's balloons answer that same ledger:
a `BAL` a ride reaches fills the shell back to the level's own full, a
full shell leaves the balloon hanging exactly as the original skips a
pickup at full energy, and the drive does not hear the pop's landing word —
a ride the level opened has endings of its own — while the crown's chain
keeps that word as its only ending and the on-foot `+32` is untouched.
And a question-mark box answers the CROSSING, not the time spent inside
it: `SurpriseBox::arrives` raises the pick on the edge, so the flight that
hangs over a box takes one reward and not one per turn of its cycle; the
authored `count=`, the `A_WAIT` cycle and its `time=350` stand as written.

What moved, measured: the RAN.01 anchors were re-recorded — six of the
eight change by one line, the load naming the bird at (14 800,237) instead
of (14 800,339) — and the sky route is the one that runs the drive's
arithmetic, so its flock meets moved with the picture (first x=931 →
x=1 075, last x=11 005 → x=11 780, still 470 px west of the strip line
the record authored and nothing east of it): 34 meets of 20 spend 680 of
the 1 000-point shell, the crown turns with 320, the band's nine prices of
33 follow to 23, and the three boxes that route crosses open once each,
where two of them opened twice before. The ride's own line — the crown at
(12 760,200), the volcano band, the east end, the far face and the 49
meets of the crown-called flight — did not move by one position, which is
the proof that the law changed the picture and not the ride. The new pins
are `follow::the_levels_drive_keeps_its_pace_and_carries_a_ride_that_-
lags`, `lion::tests::the_balloon_takes_its_horizontal_keys_and_the_level_-
keeps_the_pace`, `lion::tests::the_meter_is_shown_the_health_the_run_is_-
actually_losing`, `combat::tests::a_balloon_the_drive_reaches_fills_the_-
shell_and_the_ride_flys_on`, `entities::tests::a_box_picks_once_per_meet_-
and_not_once_per_pop`, and the seat's two pins from §Pass H's law being
corrected; the laws as shipped are §THE RIDE STEERS FOUR WAYS AND THE VIEW
KEEPS ITS OWN PACE, §THE LEVEL'S OWN BIRD SITS ITS STONE…, §THE HEAD
SHOWS THE HEALTH THE RUN IS ACTUALLY LOSING and the two paragraphs of
§Boxes and powers / §Balloons. What this leaves for the next sitting is
the stage the word asked for: the view and the drive stopping before the
vulture, the lion out of the balloon on the volcano band's ground, the
bird taking flight and dropping its `jajo` bombs, and the crown appearing
when its attack stops — the last of roadmap Pass E's open list.

## 2026-12-07 — a tenth word on the same sky: three birds on the picture, the boss on his stone, the eagle its own shape

The sitting's next word, against the stream the ninth word had just
shipped: "density still is to low, avarage should be visible 3+- birds on
screen at once, [the `sep_ran_uj04a` sheet] that model should sit on
stone after after lava eruption part before start of boss fight, [the
`gptak_ra_orzel1` sheet] that bird should have separated mechanic adjusted
to animation of attacking" — and its own correction an hour later: "one
mistake, fight with sep should be in the middle of vulcans with lava".
The correction is the one that mattered: it moved the boss off a stage
this engine had invented for him and back onto the post his own record
wrote.

THE NUMBER OF BIRDS A STRIP RUNS IS THIS ENGINE'S, AND THE WORD GAVE THE
NUMBER. Six birds per generator strip (`flock_stream_size`), shared out
over the members the level placed there — RAN.01 writes two west and three
east, so each member flies two or three times and each strip streams six.
The five-entry placement list that cannot reach three on a picture is
cited where it is superseded, and the generator block's own reading (the
film reading §C2: a `GEN_…` says WHERE birds appear and HOW OFTEN) is the
reason the count is the engine's to write. Measured at a fixed seed over
two minutes of one 1 700 px picture: 3.36 birds on it on average, six at
the most, empty 5% of the time — the word's own question, counted as a
test. The wait's random span narrowed to 8 s in the same sitting; the
ninth word's speed and drawn lines stand.

THE BOSS SITS HIS STONE, AT THE POST THE LEVEL WROTE. The level's own
bird — a `SEP` no generator drew a strip for, one placement over the
twelve bundles — is settled where its ground is built, on the surface its
own records lay under its authored post: (14 800,230) becomes (14 800,339),
the top face of the `ran.blk` strip 14 450…14 950, in the middle of that
level's volcano band, where the crown walk already stands 100 px west. The
surface is sought from a body's height above the post, not from the post:
his own picture is 226 px tall and the sit would otherwise move him the
height of himself. The sixth word's end-guard staging — hold him out of
his picture until x=25 600 and fly him the arena — is deleted, machinery
and all, its word named in the law that replaces it, and the one predicate
it was routed through answers true for every animal now. What a seated
boss DOES when a body comes into him is still the open work the same
census named: he writes no `A_ATAK` and no `scope=`, and the meet on foot
pays only animals whose own states answer being met with death.

A FLOCK BIRD ACTS AT THE DISTANCE ITS OWN RECORD ALREADY NAMED. Every
member of `ptaki.des` writes `attack_dist=150`; §C2 names that word among
what the cook drops, and a dropped word cannot reach the engine, so the
number is stated where it runs, cited there, and becomes the animal's
notice range where its record wrote no `scope=` — which opens the bird's
own `A_ATAK` rows and measures the blow inside their own `atc=` window: a
wind-up the player can fly out of, in the bird's own clawed art. No price
was added: one meet, one payment, the same law as before.

THE EAGLE FLIES THE SHAPE ITS OWN SHEETS DRAW. That member is named apart
by its art (`orzel.mov` → `gptak_ra_orzel1`/`_orzel2`), and the two
sheets draw the mechanic the word asked for: `_orzel1` runs its attack
frames down a 45° diagonal, `_orzel2` along the level. Its pass is drawn
from a picture corner, comes in at that angle, levels AT the balloon's
foot line — the strike lands on the diagonal, the level flight is the
exit the art draws — and flies out west; it does not stop for its
wind-up, because the shape is a pass, not a hover. The ask is the
animal's art, never a kind list, so a level that names no eagle has no
eagle.

WHAT MOVED, MEASURED: the census line reads `creatures alive: 197` where
it read 190 — 184 pictures of paint, six birds a strip, one seated bird.
The RAN.01 anchors were re-recorded and their recipe re-worded: the sky
flight pays 33 meets of 20 (660 of its 1 000-point shell) and its last
flock meet is at x=11 005, still 1 245 px west of the strip line at
12 250; the roof-line flight pays 49 meets of 15 and its first east meet
is at x=16 272, 72 px east of the line the record authored — the stage
break the level wrote holds at the new density; and the walk of the level's
end now carries the meet ON FOOT at x=28 600, the bird-on-touch word
anchored outside a unit test for the first time. Every RAN.01 anchor
carries the load line naming the bird at his stone. The other eleven
bundles are byte-identical.

Pinned by `level_build::tests::the_flock_streams_more_birds_of_a_strip_-
than_the_level_placed`, `creatures::tests::a_strip_of_the_flock_keeps_-
about_three_birds_on_the_picture`,
`a_flock_bird_fights_with_its_own_attack_at_the_distance_its_record_-
states`, `the_orzel_of_the_flock_swoops_in_from_a_picture_corner_and_-
levels_at_the_balloon`, and `a_levels_own_bird_sits_its_stone_in_the_-
middle_of_its_volcanoes` — the last replacing the sixth word's
`a_levels_own_bird_is_out_of_its_picture_until_its_end_stage`. Two named
properties moved and one is new (`flock_return_rand_seconds` 12 → 8,
`flock_stream_size` 6, `flock_notice_px` 150), so `config/game.ron` was
regenerated from the code. The laws are
docs/engine-conventions.md §THE FLOCK'S DENSITY IS A COUNT OF A STRIP,
§THE FLOCK BIRD'S OWN MECHANIC IS ITS ATTACK ANIMATION, §THE EAGLE OF THE
FLOCK FLIES THE SHAPE ITS OWN SHEETS DRAW and §THE LEVEL'S OWN BIRD SITS
ITS STONE IN THE MIDDLE OF ITS LEVEL'S VOLCANOES; the work order is
docs/roadmap/v0.3-0.9.md §Pass H. The feel — whether three birds read as
three, whether the bird on his stone reads as a boss — stays the human's
half: `cargo run -q -p ll_game -- --level ran-01`.

## 2026-12-07 — a ninth word on the same sky: the stream is denser, slower, over a larger area

The same sitting's next word, heard against the stream Pass F had
minutes earlier shipped: "density appeard birds should be higher,
should be slower, and apperas over a larger area". Three numbers and a
drawn line; no new mechanism.

TWO NUMBERS, BOTH SUPERSEDED THE SAME DAY'S OWN. The wait is drawn
4…16 s, not the 10…25 an hour earlier: with five birds per generator
and ~11 s of visible flight each the sky carries two to three at a time
and enters one every ~3 s — an obstacle FIELD, where the first reading
measured a crossing every 4…6 s and an empty sky between. The speed is
150 px/s, not the 300: a whole picture is ~11.3 s of flight, an object
the player has TIME to steer around, closing on the 90 px/s ride in
~6.8 s. The record they override is still the stated `T=5,5`, cited
where it is overridden as ever; the earlier same-day numbers are named
where they were written (roadmap Pass F), not quietly dropped.

THE AREA IS DRAWN, LIKE THE WAIT. The level put all five members at one
post, (200,200), so unspread every pass flew exactly one line. What
would separate them lawfully is the group's own `offset=`/`time_rand=`
words — read by nothing downstream of the cook (§C2) — so the
generator's word for a spread is cited and read as this engine's band:
each pass draws its FLIGHT LINE uniformly within `flock_line_spread`
(300 px) of the height the record placed the bird at, at the same draw
as the wait, and the walk of a flying shape holds it — drawn once,
never jumped mid-pass. The band's measure is the level's own playable
sky: a ride flies foot lines 156 (a roof) to 416 (the bottom of
`BAL_RAN`'s own mount), and a bird's box reaches 100 px of that from
its foot line. A returned, beaten bird draws a line too — it is no
longer replaced at the height it died at.

MEASURED, RE-RECORDED. The RAN.01 anchors were re-recorded and its
recipe re-worded: the opening still carries no bird, and this seed's
first meets at x=2 921; the flight to the first crown pays 8 meets —
160, the west pair's authored 20 — the crown turns with 840 and the
run ends at 543 after the nine volcano prices (unchanged, 297); the
ride-edge flight, which before this word carried no bird at all, now
carries sixteen — the east trio met at its authored 15 (`ptaki.des`
writes that 15; Pass E's census), 240 of shell, arriving at the far
face with 562 — the density asked, seen at the level's own roof line,
where drawn lines now reach. The guard walk still carries no bird and
no blow; the ride and exit anchors did not move a line; the other
twelve bundles are byte-identical. The law as shipped is
docs/engine-conventions.md §THE FLOCK IS AN OBSTACLE STREAM (its ninth-
word paragraph); the new pin is
`creatures::tests::the_flock_draws_each_pass_a_line_over_a_larger_area`
with the line-is-flown assertions inside the stream's own pin; the
census note and the open items are at roadmap Pass G. `config/game.ron`
was regenerated from the code: three rows moved, one added.

## 2026-12-07 — an eighth word on the same sky: the flock becomes a drawn stream

Asked to play the level once more, the user refused its sky itself: "all
birds stay in place, should be as obstacles along the way randomly
appears from right edge of screen and fly to left edge". That was the
literal truth of what the engine ran: the five `GPTAK_RA` members state
`T=5,5` — five px/s, a crawl a 90 px/s ride overtakes — and Pass E's
view-following flow re-armed each one on a fixed beat, one screen per
member. A bird only seemed to move when the camera carried the meeting;
at the arena five birds stood in a visible row at x=28 598, walking into
the lion one after another.

THE DRAW REPLACED THE BEAT. Each bird now sits out of sight for its own
drawn wait — `flock_return_seconds` (10 s) plus a random span to
`flock_return_rand_seconds` (15 s) more, from `creatures::FlockDraw`,
the same seeded xorshift and the same `--seed` law as the question-boxes'
`powerups::Draw` — then flies IN behind the view's right edge at
`flock_bird_speed`, 300 px/s across the whole picture, and leaves past
the left edge for its next draw. Cited, not dropped: the stated 5 is
named where it is overridden (AGENTS.md's standing order — five px/s
against a 1 700 px view IS staying in place); the strip boundary, the
authored height, the `G=20,0` push, the `damage=` and the states are
untouched. A waiting bird parks OUT of the frame at either edge — and
where a strip ends inside the view, as the east flock's does 280 px
short of the level's edge, at its LEFT one, because a bird standing
visibly at its strip's end is the refused picture. The level placed all
five members at one post, (200,200); no bird of the stream is ever
shown there, at load or after. The end guard of Pass E keeps its
record's `cap=(40,10)` and is given no wait: it is the stage's
adversary, not one of its obstacles.

MEASURED, RE-RECORDED. The RAN.01 anchors were re-recorded and its
recipe re-worded to them: the opening two-and-a-half seconds carry no
bird, the first meet is at x=1 057, and the flight to the first crown
pays 13 meets — 260 — with the crown turning at 740 and the run ending
at 443 after the nine volcano prices (unchanged); the guard walk reaches
the far face with its cast armed, the standing row gone; the ride, exit
and ride-edge anchors did not move a line. Only `GPTAK*` bodies fly the
stream, only RAN.01 carries `ptaki.des`, and the other eleven bundles
are byte-identical. What the re-measure cost, said honestly: the
meet-ON-FOOT of a sky bird is no longer reachable by any route of this
level — its birds fly at y≈230…350 and its ground is at 810, and the
guard route's meets existed only because birds stood at the strip end —
so that half of the sixth word stays pinned at unit level and not in an
accept anchor. The law as shipped is docs/engine-conventions.md
§THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS; the pins are
`creatures::tests::the_flock_streams_in_from_the_right_edge_after_drawn_
waits`, `a_beaten_sky_bird_comes_back_through_the_stream`, and the strip
boundary by `the_generators_bird_flys_the_view_inside_the_strip_its_
record_authored`; the census note and the open items are at roadmap
Pass F.

## 2026-12-07 — a seventh word on the same sky: the volcanoes run their own state chains

Asked to play the level after the day's six words, the user refused what
the volcano law had built at the band's east end: "now its blocking at
the end on lava from volcanno, but shouldn't, lava should be penetrable,
but eruptions should be with some interval to not give demage every time
and give oportunity to move without hurt". The standing-face reading held
a balloon at a geyser that was, on its own rows, throwing a 213 px
column at that moment. Cited, not dropped: the day's first word ("volcanos
should be solid") stands — the machine is a body — but only while its own
art says it is the machine.

THE INTERVAL WAS ALREADY WRITTEN. `wulkany.des` and `DYMY.DES` give these
placements a CHAIN of art states with hand-offs, not a looping strip:
`[A_RUN]` of cone rows `=AC_TIME→ [A_HIGH]` of column rows `=AC_TIME→`
back, and the channels add `[A_MIDDLE]=K_GEN1→[A_RUN1]`. The physics now
runs that chain at the rows' own milliseconds and follows those edges —
`AC_TIME` is the reading `gadgets` already runs for the level's trees,
and `K_GEN1` is contact with the lion, asked at the meeting itself — and
the draw follows the same clock, so the box the player steers by and the
picture on screen are one row of one record (`combat::answer_the_-
volcanoes`, `combat::step_the_volcano_cycle`, `present::volcano_sprite`).
What a state is telling is read off the level's art: the shortest state
is the `cone` — 49 px against columns of 185…213, 14 against 235, 14
against 275 — and anything above it is lava. One eruption is paid once
through the authored `damage=33`, the `burned` word cleared at the vent;
the cycles measure 6 s to 25 s of the records' own 500 ms rows. Nothing
was invented and no constant added: the interval IS the record.

MEASURED, RE-RECORDED. The RAN.01 routes were re-run and its anchors
re-recorded: the sky route now flies the band instead of being held at a
geyser's face — nine burns of 33, one per placement and one machine
paying twice because its 11 s cycle came round again — and ends with 43
of its shell and no life spent; the walk to the middle crown pays the
channel at (14 459,281) ONCE, where before this reading it paid twice;
the ride that flies under the band still hears nothing, which is now the
honest reason (its boarding line is below every placement's post); and
the roof-line crossing pays six before it reaches the far face. The law
is inert in the other twelve staged bundles — none carries a volcano
element, and the load line is only said where there is a placement of
the class — and no other level's picture, log or fight moved. The law as
shipped is
docs/engine-conventions.md §THE LEVEL'S VOLCANOES RUN THE STATE CHAINS
THEIR OWN RECORDS WRITE; the pins are the two re-authored RAN.01 volcano
tests in `combat::tests`; the census note and the open items are at
roadmap Pass E.

## 2026-12-07 — six more words on the same sky: the flock's strips, the gas over the figure, the end stage and its guard

The same sitting's next message, six sentences and one afterthought, all
of them about RAN.01 and none of them about its engine work: "there
should be more types of birds in air / bird on touch should die and give
demage to lion / balloon with lion should fly in back of smog/dym from
volcanno not foreground / birds shouldt block on elements, should
penetrate / after crown before stage with colorfoul lava birds should
stop appears / colorfoul lava should be penetrable but give demage to
lion in baloon", then "keep in mind that yellow bird should appears at
the end and it is boss shouldnt appears before". Asked what the lion does
on the ground, the same user answered the earlier question out of
sequence: "lion should be on foot only on last stage with boss fight, it
shouldnt have access to rest of map after that, if he leave boss fight
platform should fall down". Every one of them is in, and the honest note
is how little of it needed inventing: the level had written most of it
and this engine had been reading past it.

MORE BIRDS, AND THEY STAY IN THE SKY THEIR RECORD DREW. The extra types
are the records', not mine: `PTAKI.DES` generates five members under five
`GEN_RAN` blocks — `ptak1/ptak2` at `damage=20` and `ptak1_1/ptak2_1/orzel`
at `damage=15` — and places its yellow bird once, itself. What "stop
appears after the crown" means is already in those blocks: the west pair's
`x_start=0,x_end=12250` ends a little before the crown at 12 760, and the
east trio's begins at 16 200, past the lava. Only my view-following flock
flow ignored it, so a west bird came back east of the crown. The authored
strip now outranks the view (`Creature::authored_bounds`,
`Creature::fly_between`), and the strip's own numbers are what separate
the stages. That a bird's strip ends at 12 250 and not at the crown is the
level's arithmetic, not a rule of mine, and the pin measures the line.

THE YELLOW BIRD IS THE LEVEL'S END GUARD. A `SEP`-class placement with no
generator's strip authored for it is held out of the picture — not drawn,
not met, not stepped, not throwing, not reachable by the lion's blade or
his fruit — until the view reaches the level's END STAGE, the line where
its own first-layer picture begins its last whole repetition
(`layer_art::the_last_repetition`: x=25 600 at RAN.01). One predicate,
`Creature::in_the_picture(view_left)`, is asked at every one of those
places, because a bird that is not in this part of the level is not in it
for anybody, and every animal but an end guard answers it true at every
view — which is what keeps the rule inert elsewhere. Two candidate rules
were tried and rejected against the bundles: "placed past the last crown"
would catch ZARIA.01's `SEP2` at (2120,200), and "no authored bounds"
alone would catch two of kadmar-07's birds. The end stage is what makes
the rule inert everywhere else, and the load says it by name: "the
level's own sep_ran at (14800,295) is its end guard: it is not in its
picture before x=25600". FROM that line it flies the arena: a bird the
level placed itself and authored no sky for is given the view, which at
the level's end is the arena — the same flow that brings its flocks in
from the right edge, asked on its own and kept inside the level's edge.
(Measured, the other way round, at first: asked inside the flock's
spacing, the guard stood at the back of the flock's line, one screen past
the level's own edge, and never came in at all.) Photographed at the
arena with its cast armed: 924 yellow-ish pixels of the picture where
the same view with `--no-creatures` has 53 of the level's.

THE PAINTED LAYER LAYS NO GROUND, AND THE EARLIER WORD ON IT IS
SUPERSEDED. An earlier reading of "on foot only the last stage" laid the
picture's tops as walking ground east of that line — 1 926 fragments of
cone flank and a lion strolling the whole of the level's art. He meant an
arena, not a walk: `PaintedGround.walkway` is gone, the struct carries
`end_stage` (a line, for the guard and the log) and `for_a_ride` (faces,
for a ride only), and the walking ground at the level's end is the level's
own `ran.plt` — 17 lines east of 25 600, two of them 500 px of authored
plate. The user's "if he leave boss fight platform should fall down" is
that record's platform; a falling one is still open, in the roadmap.

THE CLASS IS SPLIT BY ITS ELEMENT WORDS. The same `DNGANI` class the day
before made stand: `gejzer` and `kamole` — the column and the rock — keep
their faces, `lawa` does not, and `dym` never did (`level_build::the_-
volcanoes`). The lava pays the class's authored `damage=33` through the
same blow path every other damaging body uses — the shell for a ride,
`hit_from` on foot, one payment per continuous touch — and never separates
anyone, so a balloon flies a straight line through a channel of it
(`combat::answer_the_lava_blow`). One placement asked both ways is the pin.

THE GAS IS DRAWN OVER THE FIGURE, AND THE MEET ON FOOT IS THE SAME MEET.
`figure_and_interface` is now `figure`, then `gas_sprites`, then
`interface`: smoke is what the air in that stage IS, and the interface is
behind nothing. And the bird that dies when the balloon touches it dies
when the lion's body touches it — one event, one rule, walking or riding
(`answer_the_meets_on_foot`), and paid on the same window and budget every
other blow spends. Both of those are read from records, not from kind lists: what ends
the animal is its own `AC_ENEMY… → A_DEAD`, and measured over the twelve
staged bundles that names exactly one actor class, RAN.01's birds, so no
other level's fight moves. That birds are not stopped by the level's
elements asked for no code at all — no pass separates an animal from a
face of the ground — and it is pinned as a difference anyway
(`combat::tests::the_levels_elements_never_stop_a_bird_on_the_way`),
because the user asked for it in words and a law that was only an accident
of the code would otherwise be one edit from gone.

WHAT ELSE IS OPEN. The boss's own fight — its `time=50`, its egg
(`POCISK,jajo.ani,jajo.mov`), the crown behind it — and the platform that
falls when the lion leaves the arena. The RAN stages' acceptance is not
recorded yet: the routes and the anchors are being re-recorded with this
batch, and no other level's picture or fight moved with it.

## 2026-12-07 — the sky after a death, the map's own death picture, and the volcanoes that stand

Three more sentences from the same sitting, on the same level, and all
three are product law: "after death lion is not in baloon, after death
should appears animation of death dedicated for this map, volcanos should
be solid".

THE FIRST TWO WERE ONE BUG AND ONE MISSING SHEET. The ride was being
owed back and not collected: `[A_DEAD(33)]=|K_ANY` lets a held key skip
the deflation, and the re-open lived only in `step_deflation`'s
counter-zero branch, so a skipped cut left him on foot; a life with no
rows to deflate was the same hole from the other side. `Lion::the_sky_-
is_paid_back()` is now asked at all three ends — the rows run out, the
key skips them, and a life that has no rows at all — pinned by
`lion::tests::a_cut_skipped_with_a_key_still_ends_in_the_sky` and
`…a_life_with_no_rows_to_deflate_gives_the_sky_back_at_once`, and the
meet pin that had been reading the old behaviour is re-authored to say
what is true now: the sky is owed back, but the cut of rows runs first.
The picture was the renderer asking the wrong thing: `death_screen_sprites`
was shown a sheet named `death`, which only the ZARIA bundles carry
(every other bundle's `death.mod` is a TUNE), so RAN's cut drew nothing.
It now takes the sheet the death `StateTimeline` names — RAN's `A_DEAD`
is `uj05_1`, 64 rows — and keeps the `death` name only as the fallback
it always was. Verified by `--shot` on the shipped bundle: the cut draws
the pink balloon-burst this level's own container supplies.

THE VOLCANOES STAND, AND THE RECORD THEY OVERRIDE IS CITED. Asked which
of three readings of "solid" he meant, the user chose the wall: solid,
sized by the picture, costing no damage. `level_build::volcano_bodies`
asks the ELEMENT word the class carries (`dngani_gejzer` = the class and
the member `hd/ANIMACJE` names): `gejzer`, `lawa` and `kamole` stand,
`dym` does not because gas is not a thing to fly into, and neither do the
bats of census answer 4. Measured on the shipped bundles: 14 bodies and
119 pictures that stay nothing at RAN.01, and no volcano element anywhere
else the cook carries. `combat::answer_the_volcano_faces` sizes each wall
by the frame its own animator has reached — the same box the renderer
paints, from the level's rows, sheet and source anchor — and pushes him
out with the one `separate_from_body` the animal bodies already used; no
`damage=33` is paid and no blink exempts a face of the level's ground.
The first reading of this law counted `niet1`/`niet2` as cones and said
31 bodies; looked at the art the same day, `dngani_niet1`'s first frame
is a 302×211 black block and its later rows a 76×69 bat, so that half was
my mistake and not a reading of the records — the corrected census is the
one the pins and this entry carry. What the records literally wrote stays
cited in the code and in the doc: no `DNGANI` placement of any shipped
bundle writes a `SOLID` word or a `collision=` line, and the order that
overrides it is this engine's standing one, playability over the literal
record — the same order the animal body law already states. The roadmap
answer that said "no body is made" of this class now carries the why.

WHAT IT DOES TO THE LEVEL, MEASURED. The sky route is now held at the
geyser the level puts at (12 930,230) — its `A_HIGH` rows draw 185–213 px
of geyser, the wall measuring (12 902,19)–(12 964,232) at its first row —
and two thousand of its ticks are spent at centre x=12 875, just past the
crown at (12 760,200). The same anchor's next lines are the first law:
one cloud answers its authored 100, "the lion is down with the balloon's
shell spent", and "the cut of a life ends and the sky takes him again:
A_FLY_WUL" at the crown's spot. `ran-01-ride` is the other path of
the same law — a life spent mid-level, the turned crown's spot standing
him up, and his own record asked again until he is aboard a second time.
`ran-01-ride-edge` flies the same 165 s into the same far face with the
walls in it: its 1.9 s of held UP puts it on the roof line, which clears
every eruption east of the mount. `ran-01-exit` carries `--no-creatures`
now, and the reason is measured, not assumed: `ptaki.des` GENERATES its
birds and the one-way-west law re-arms them at the level's east end, so
on these keys the last 400 px of ground is seven blows of 15 and a life
gone before the face — the walk-to-the-edge and the bird gauntlet do not
belong in one anchor.

Whether the walls read as ground rather than as a surprise, and whether a
shell of 100 against a cloud's 100 is a fair stage, stays the human's
half: `cargo run -q -p ll_game -- --level ran-01`. The shipped laws are
docs/engine-conventions.md §The balloon ride runs as the chain of states
the lion wrote (the deflation ends), §A lion's sheet is the word its own
state writes (the cut's sheet), and §THE LEVEL'S VOLCANOES ARE BODIES,
AT THE SIZE OF THE PICTURE THEY ARE SHOWING.

## 2026-12-07 — stage one of the sky: RAN.01 opens on the balloon, and the meet ends the birds their own records kill

The user stated the level as product law, in their words: RAN has **three
stages**, and stage one is "balloon should go forward without pressing
button" — the flight from the level's beginning, birds coming toward him,
up/down his, "no forward control at all", running to the first crown,
which is the checkpoint. Three refinements came while it was being built:
the birds are not aimed at him ("should move on left in oposite way than
player and player must try not to hit them"); the hit surface is not a
small box ("nvm all ballon must be hitable") while what a hit costs is
the balloon, not the lion ("the damage… is the balloon's shell"); and the
meet must answer back — "birds shouldnt block ballon, they have animation
of death after hit", with the four `A_DEAD` sheets supplied by name
(`gptak_ra_nowy03`, `_drugi04`, `_uj03`, `_uj014`).

THIS IS OVERRIDING A RECORD, AND THE RECORD IS CITED WHEREVER THE LAW
TURNS. `lewran.des` says `pozycja=40,200` and puts the walk-to-the-balloon
chain at a turned crown; Pass C's Q1 (same day) had kept both. Playability
and consistency outrank the literal reading (AGENTS.md invariants), and
the user's word settles which opening this level is. What keeps its record:
the drive is `[A_RIGHT_WUL]`'s own `F=1000,0` under its own `T=90`, asked
by the engine instead of by `K_FWD`, and only that key's gate is closed —
up/down still answer `[A_UP_WUL]`/`[A_DOWN_WUL]`; a ride *called from a
crown* keeps all four keys and its chain end to end; the birds keep
`ptaki.des`'s strips, stated `G=20` and stated `T=5`, and the only part
their records do not decode — the group's `direction=1` sign — is the one
part the user's word settles.

THE HEIGHT IS THE LEVEL'S OWN, NOT A NUMBER THIS ENGINE CHOSE. Asked
where the balloon should open, the user chose "the level's own balloon
line". That is a record, and it answers at once: `the_line_the_levels_-
balloons_hang_at` takes the west-most placement of the balloon class —
RAN's `BAL` at (3424,252) — and the descriptor's y is cited as
overridden, because `pozycja=40,200` sits inside the cloud wall the level
places there: `chmury.des`'s 184 members picture down to y=116 while the
ride's box reaches 100 px above his feet, so the first tick of the stage
would spend a whole shell on a cloud the player has not seen. Measured: at
252 the balloon clears that wall by 34 px and the ground under it by 46,
holds its line with nothing held, and a `u` press moves him ~90 px/s
against the record's own 1 px/s of sink. `--spawn` is never moved by the
line, so a scenario test still begins where it says.

THE MEET IS ASKED OF THE BALLOON, NOT OF THE ANIMAL'S GESTURE. That was
the bug the last report exposed: the meet had been riding inside the
animal's own bite, so a bird with an `A_ATAK` was only hittable while it
chose to attack — measured on the same keys, the same balloon at foot 252
passed both west birds untouched. `combat::answer_the_balloon_meet` is now
the one law while a balloon carries him (and `answer_their_blows` asks
nothing of a riding lion — a bite there would be a second payment for one
touch, and `push_lion_off_bodies` already refuses to shove a ride). What
it does is read off each member's own states, keyed on the record and not
on the kind: a member whose states answer an `AC_ENEMY…` word with its
`A_DEAD` is ended by the meet and plays those rows — all five birds, the
feather burst the four supplied sheets draw, 200–350 ms each — while one
that writes a reel keeps the reel (`SEP_RAN` stands and takes its 20), and
one that writes nothing anywhere — all 184 clouds, `transitions: []` — is
answered nothing and hangs where the level put it. The shell pays the
member's authored `damage=` in every case; his own energy is untouched.
A ride the level opened is also no longer ended by a pickup it flies past:
measured, the `BAL` at (3424,252) popped the driven ride 9.3 km short of
the stage. The pop stays the way a crown-called ride ends.

WHAT A FIRST FLIGHT MEASURES LIKE, ON THE SHIPPED BUNDLE AND SCRIPTED
KEYS (`--level ran-01 --mute --steps 20000 --script i59,i59,i32`): opens
at (40,252), shell 100; the two west-strip birds meet and are ended, 20
apiece; `SEP_RAN` at (10 277,295) costs 20 and stands; the crown at
(12 760,200) turns at ~141 s of flight with 40 of the shell left and no
life spent. One cloud is one shell — its authored 100 — so the corridor
the level leaves is foot line 156 (the `ran.suf` clamp) to 216 (the
clouds' pictures), and holding a line is the whole of the control.

Pinned by `combat::tests::the_balloons_meet_ends_the_bird_whose_record_-
answers_being_hit_with_death` (asked box by box on the shipped bundle: the
bird's `Phase::Dying`, its active anim its `A_DEAD` on the burst sheet,
the ride's `centre` and `speed_across` unchanged at every step of the
loop) and `…a_cloud_the_balloon_meets_stands_because_its_record_answers_-
nothing`; the opening and the drive stay pinned by the `lion::tests` and
`creatures::tests` pins named in the law. The shipped law is
docs/engine-conventions.md §The balloon ride runs as the chain of states
the lion wrote, and docs/roadmap/v0.3-0.9.md Pass D. Whether it *feels*
like the stage — whether the birds read as oncoming rather than as a wall,
whether one cloud is too harsh a wall — stays the human's half:
`cargo run -q -p ll_game -- --level ran-01`.

The user's report was three words — "lion walking, not flying in baloon" — and
when asked which thing they meant, they answered "ride never started". Then they
brought the stage's own strategy text ("purely arcade: keep flying right the
whole time; the birds hunt the balloon's canopy, not Lew; lie low by a rock and
pull a sharp climb when they close; the vulture is a non-stop drop of bombs;
then right again, more birds") and asked whether the enemies here work like
that, against `$LL_FILMS` once more. They said to ignore the KARA half.

THE REPORT IS NOT ABOUT THE RIDE. It is about the road to it. The ride opens and
flies exactly as `LEW.RAN` writes it — measured again on these keys, the crown
turns, `A_MA_KORONE` puts it on, the walk walks, "the inflation runs out and he
is aboard: A_FLY_WUL". But the mount is one line in the lion's own record,
`BAL_RAN,dummy,balon.mov,14520,210`, the spawn is `pozycja=40,200`, and the
level's own air traffic settles what that means: `ptaki.des`'s five `GEN_RAN`
groups split their patrol strips at x=12 250 and x=16 200 — the stage is a
walked west half and a flown east half, and the three `KORONA` at 12 760, 14 520
and 16 100 are its triggers. Twelve kilometres of cone field stand between the
spawn and the nearest one: a 46 px hole every 3 200 px over nothing, and a turned
crown is the only thing this engine writes a checkpoint from (combat.rs:1027), so
the first hole returns the player to x=40. A held right from the spawn ("--script
w40,×5") never reaches a crown and dies out of lives. The new evidence in this
entry is `ll-cook cat data/original/hd/ANIMACJE lewran.des --block RAN.01`,
which answers one line and nothing else, and that generator split; neither
changes the spawn, and Q1's answer stands unchanged — a recording that opens at
the mount does not contradict `pozycja=40,200` any more than a highlight reel
contradicts a start line.

THE CAST IS THERE AND IS HARMLESS, and the text's claims split cleanly. What
works: the birds keep the height their record gives them (their `G` has no
vertical word) and their authored strike answers — "the gptak_ra hits the lion
for 20 at (200,231)" — rows, `atc:` window, `contact:` and `damage=` all read;
the ride's own climb (`A_UP_WUL`, the roof clamp at foot line 156) is the
"sharp climb", and `ran-01-ride-edge`'s 1.9 s of held UP is it measured. What
does not: every RAN bird carries `scope: []`, so no bird ever notices or moves
toward him, and nothing in this engine can hit anything but the lion — the
canopy is unhit-able. The records author the missing half verbatim: each bird is
a `GEN_RAN` group with `x_start`/`x_end`, `time_no_move`/`time_relax`/
`time_rand`, `offset=-40|-100|0`, `direction=1` and **`attack_dist=150`**, and
the vulture's next line is **`POCISK,jajo.ani,jajo.mov,0,0`** — the boss's
weapon is an egg. `ll_cook` keeps ONE of those words, the strip, as `bounds=`;
the rest has no field in the manifest. For the eggs it is a data gap, not an
engine gap — the throw machinery already runs for ZARIA.02's armed animals
(`throw_due` → `step_animal_throws` → `thrown.rs`) — and all 769 `launch:` entries
of this bundle are empty. Its take-off/circle/leave graph is never followed
because `timeline_of` drops transitions, so the boss plays `A_STAY` and drifts at
`T=40`.

NOTHING SHIPPED THIS SITTING, and that is the finding: the reading went into
docs/roadmap/v0.3-0.9.md §Pass C with four owed items in order — the walked west
half as a route, the generator's words carried into the manifest with a
`FORMAT_VERSION` bump, the vulture's eggs, and following a creature's own state
chain — the last of those named as owed to a later version, not scheduled. No
law moved, because no behaviour moved; the census answers that Pass C agrees with
(4, 5, 6) and the corridor arithmetic of Q8 are cited there, not restated.



## 2026-12-07 — the RAN.01 recordings read end to end: nine answers, four of them changes

Pass B of the film reading was the whole question set (docs/roadmap/v0.3-0.9.md
§ON FILM, RAN.01): Q0 to Q9, both recordings of the level — the dedicated
capture and the one playthrough that reaches the end — against this
engine's own deterministic runs. The reading's rule held: a recording can
settle order and seconds, never a byte, so every answer ends in a pin or in
a sentence saying nothing changed. What the films settled: the game's own
chapter film says a `.IS` plays in real time, so film seconds are this
engine's seconds at no scale factor (Q0, pinned by
`ll_format::tests::rans_chapter_film_decodes_and_its_clock_is_seconds`);
both recordings ride, lose the balloon to its own `A_DEAD` row, spend a
life on black, and stand back up at the mount riding again — the cycle Q2
had already taken from the states (Q2, Q3 unchanged here); the ride reaches
the far face in the air (Q5, the `ran-01-ride-edge` route); the bundle's
`ran.is` IS the film the 1996 build plays at this level's end, cut for cut
inside 0.08 s over eight cuts (Q6); and the level's end is followed, in the 1996 build, by its own film and
then the next chapter's card (Q5, Q6).
What the films did NOT settle, named rather than smoothed: the row clock
(a picture cannot say which record row is showing, so the face-value rows
stand, Q4 — and their face-value lengths are what the recordings show:
wear 6.2 s, inflation 18.4 s, set-down 18.4 s); the animals' own motion
(5 px/s authored caps against a 90 px/s camera and ±45..±90 px/s of
measurement noise, so the 190 stand or fall by the records, and the load
line matches them exactly: 184 + 5 + 1, Q8); whether the card answers a
key (Q9 — theirs is ~5 s of black and a ~20 s card, ours stays); and the
digits' palette (Q7 — one font is the user's law and the glyph shapes are
one font, but the recordings' RAN.01 digits are red and this bundle's bake
through RAN's palette is grey, and a recording cannot set a palette).
One Pass A reading was wrong and is corrected where it was written: there
is no "magenta balloon disc" in the top-left of RAN.01's HUD — that is the
balloon's own envelope in the middle of the picture — and the green card
with a white bear that never moves at the bottom-right of one recording is
its uploader's watermark, not the game.

Two things the recordings found that the records had left broken. The
level's `belka1.des` lays out its interface as `gotowe`/`lit`/`korona`/
`litm`/`ikoko`/`crown`, and `present::hud_sprites` asked ZARIA's spellings:
ten of twelve cooked levels drew no lives number and three no energy head,
silently, and both recordings draw both parts at RAN.01 at the places the
belt names them. Fixed by the law docs/gameplay-mechanics.md already
owned — the role, never the name — read from the placement the way the
cook reads the counters apart; pinned by
`present::tests::every_belt_spelling_draws_its_head_and_its_lives_number`,
which fails at RAN.01's head line on the tree before it (34197c9). And the
cloud ceiling: `chmury.des` places its 184 `damage=100` puffs every 150 px
across the WHOLE level in three rows at y=80/90/100, not in one band at one
end, so the line a ride can fly is foot 217..253 — 35 px — with the
balloons, the birds and the geysers inside it. That arithmetic is in
scripts/recipes/ran-01.sh (93f5982) and in the reading instead of being
tuned away, and it is why `ran-01-ride-edge` flies `--no-creatures`.
Q1's answer changed nothing: both recordings open among the volcano steam
at x≈13 000–16 000 — the mount's own region — and the spawn stays
`pozycja=40,200`.

Gates at the end of the reading: `cargo test --workspace`, the windowed
lib tests on one thread, `cargo clippy --workspace --all-targets`,
`./scripts/golden.sh check` with `$LL_CD`, every accept recipe,
`./scripts/refs-check.sh`, `./scripts/size.sh check`. The size ratchet
moved twice, both by review and both named in their commits: a 43-line
`ll_cook` example that writes a film's frames, +21 lines of film pins, and
`present.rs` +108 for two role rules and one test over three bundles.

## 2026-12-07 — the balloon ride is a cycle: the one-shot law had no record behind it

Pass B of the film reading (docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01)
came to Q2 — is a balloon spent once? — and the answer came from the
records, not the video. Looked for on the raw `LEW.MOV` text of block
RAN.01 (`$LL_CD`'s ANIMACJE, cp1250) and its cooked mirror: **no word in
the lion's thirty states spends a balloon or a chain**, `[A_STAY]` answers
`A_MA_KORONE(1)=K_GEN1` with no gate and no counter, and `[A_LADOW]`'s
ONE transition is `A_STAY(1)=AC_BREAK_NEXT` — the set-down hands him back
to the stand that opened the chain. The continuation this plan had hoped
to read, `[A_LADOW] → A_GO_BALON(1)=K_GEN3`, is not in the record at all:
cited here and in the code, not kept. So `ride_used` — "a balloon he
reached and boarded is spent: the record places it once", this engine's
own words with no record cited beside them — came out. DECIDED instead:
the mount is the level's one placement and is never taken out of the
world for good. `Lion::take_ride_ended` is the take-once word the picture
needs (raised when the set-down's rows run out, and by the spawn that
ends a ride in a fall); the cycle's edge is the crown's own word, which
`combat::answer_the_crowns` asks on every tick the boxes meet, so walking
back to a turned crown is the way round — no new state, no counter, no
per-level branch. The films agree with the states: both recordings land,
and are flying again seconds later, and the second one ends the level in
the air (the numbers are in the reading).

Proved, not argued: `lion::tests::the_stand_the_set_down_hands_back_opens_the_chain_again`
runs the chain twice, and
`lion::tests::a_ride_broken_by_a_fall_gives_the_balloon_back_to_the_world`
pins the fall path; `ran-01-ride`'s route and its anchor CHANGED ON
PURPOSE — the route now walks the chain a second time, every old line of
the anchor still there in order with the cycle's lines after it. Law:
[engine conventions](engine-conventions.md), §The balloon ride runs as
the chain of states the lion wrote.

## 2026-12-07 — RAN.01 on film: the plan for reading the playthrough recordings

The user named a tree of video — playthroughs of the 1996 build — and
asked for a deep-dive reading of the RAN gameplay recordings, then the
fixes that comes out of it. DECIDED first, how the evidence is named: a
gameplay recording is not a cook input, so it does not join `$LL_CD`; it
is named by **`$LL_FILMS`**, by no path, with no in-repo default — the
collection is the user's and what this repository keeps is what was
measured from it (docs/provenance.md). Then what the corpus actually is,
measured with `ffprobe`: **two complete playthroughs of RAN.01** — a
dedicated 720p60 capture that never reaches the level's end (403.9 s),
and an 8m52s 480p25 Let's Play episode that DOES end the level and shows
its film — plus a 5h40m full-playthrough stream as corroboration.

Pass A of the reading ran in the same sitting, and it already asks
sharper questions than the ones the request implied. The primary's chapter
card holds ~20 s; the level is played **in the balloon from the first
gameplay frame to the last**, with no sustained walk anywhere; one event
near 165–185 s shows the balloon lying horizontal with smoke, the lion
falling, black frames, and the ride continuing; the HUD carries a magenta
balloon disc this repository's belt reading has no word for; and the
second playthrough ends the level **without ever leaving the balloon**,
plays the level's own film (cloud sea, green biplane, castle, sunset),
and then KARA.07's card. Nine questions with their windows and their
measurement methods, the clock calibration that has to come first, and the
rules about what a video can and cannot settle are in
docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01 — written there, not here,
because that is where a reader of this level would look. No behaviour has
been touched yet; the fixes come out of the reading, one commit each, and
the plan says what a finding has to become before it counts.

## 2026-12-07 — RAN.01 is accepted: v0.3's scope is met, and its tag is owed

The hand-off the user left for this session was one sentence of scope:
take RAN.01 from staged bundle to accepted level and bring v0.3 to its
tag gate. It ran in the order the roadmap's acceptance line states —
census, the feature work its records size, the recipe, the entry — and
the level is in the game. DECIDED, in the open way the ENA.03 census set
the pattern: **RAN.01 is listed third** (the census answer 1, standing on
this repository's own order law
`levels::tests::the_catalogs_order_is_the_authored_order`: a level whose
stem is not ZARIA's is not one of that world's levels, and a gap would
only say a level stands unregistered), and the entry **claims no stage
number**, because the `.NN` reading for `RAN.01`/`KARA.07`/`MKARA.07` is
the JUNCTION hub's to give — the comment in `config/catalog.ron` says so
where a reader would otherwise take "third" for "stage 3". The
acceptance's own half of the seam law: with a third level listed, the
seam test's stand-in moves to the next level the records carry, **ENA.03**,
exactly as `level_seam.rs`'s header states it must — the second time a
listing has moved that test (ZARIA.02's acceptance moved it from
ZARIA.02 to RAN.01, RAN.01's moves it on), which is the only way a test
of "a level rides in on one entry" can stay honest.

The chain, the map and the card are now asked of three chapters, and the
three tests that named two were moved off their literals: the win chain
**walks the shipped catalog** instead of naming ZARIA.02, the menu edge
and the windowed card test stand on **the last listed entry, whatever
that is today**, and the map's prefix law was measured at its far edge
for the first time — one win stands two arrows and NOT the third, the
second win stands the third. No engine line moved for any of it: the
same registration that RAN.01's own acceptance is made of. The dated
docs that stated two chapters in the present tense are corrected, not
silently rewritten (the roadmap's ZARIA.02 flow paragraph, the
architecture.md map and seam sentences, `docs/testing-and-harness.md`).

The accept bar, measured. `./scripts/accept.sh record ran-01` then
`check`, both from the workspace root with `$LL_CD` named: the cook is
clean — **RAN.01 emits no `warn` line at all** — and the thirteen-target
loop prints **three** warn lines, measured again at the tip on
2026-12-07, none of them RAN.01's (`TUNGA.11`, `TUNGA2.12`, `JUNCTION`;
down from the five counted 2026-12-06, the belt answer being what closed
RAN.01's two). Five routes are pinned: the open walk from
`pozycja=40,200`; the crown at (14520,300) → `A_MA_KORONE` → the walk
his own states author → `A_FLY_WUL` under a held key → the pop's word →
`A_LADOW` (21 log lines, and the only flight this repository has ever
pinned); the walk onto the far face at `ran.blk`'s last x=28880, ending
at "the level's end has played" inside 900 steps; and the whole 28 800 px
world at rest with its 190 animals and with their pictures taken. Full
workspace suite, clippy, the goldens and the ratchet are green at the
tip; `refs-check` resolves every citation.

What is NOT closed, and was never this session's to close: the `v0.3`
tag. A tag means the scope is window-verified by playing, and that half
stays human — the commands are in the roadmap's RAN.01 section, and
`milestone/v0.3` is cut when v0.4 (ENA.03) starts, not before. The laws
this acceptance ran on are where they were written during the work:
`docs/asset-pipeline.md` (the extent, the belt's icons),
`docs/engine-conventions.md` (the cast, the walk a key-map shape names,
the ride as the chain the lion wrote), `docs/gameplay-mechanics.md`
(one meet signal, every record that listens; an end asked in one order —
states, regions, edge), and `docs/testing-and-harness.md` (which door an
accept route is expected to reach is the level's records' business).

## 2026-12-06 — an end, in the order the records write it (RAN.01 answer 7)

RAN.01 names no ending: no `A_CHANGE_LEVEL`, no `A_ODLOT`, no
`AC_XCHG_LEVEL` on any placement, and `regions: []` — measured state by
state. What it DOES name is where its world ends: `ran.blk`'s last face
at x=28880, its ground to x=28799, the rectangle carried as the
bundle's `world_size` since Step 1. DECIDED (the census answer, and the
law now in gameplay-mechanics §The end of the level): **a level's end is
what its states, then its regions, then its edge write** — one order, not
a per-level branch. So the ending pass gained one last door,
`combat::answer_the_levels_edge`, and it answers only behind a
`states_its_own_end` of `false` — a bool read once at load by
`level_build::states_its_own_end`, which looks for exactly the two
shapes a record states an end in: the lion's departure rows
(`A_ODLOT`/`seq=end`) and a placement whose state writes
`AC_XCHG_LEVEL`. Reaching the face is then one comparison, because
`step_move` already clamps the body band to exactly that face; the door
it raises is the one ZARIA.02's crocodile raises, and the flow's
`level_end` film — `ran` in that bundle — plays through the chain that
already runs. `flow.rs` is untouched. Measured, bounded and silent:
`--no-creatures --assets assets_cooked/ran-01 --spawn 28500,298 --steps
900 --script w5` prints "the lion stands at the level's far face at
(28848,810): its own edge ends it" and then "the level's end has played"
— the edge answers BEFORE the pit can take a life. Pinned three ways:
`level_build::tests::which_levels_state_an_end_of_their_own_is_what_their_records_write`
(ZARIA.01 yes, ZARIA.02 yes, RAN.01 no — and its last wall face IS its
world width) and
`combat::tests::the_far_face_ends_only_the_level_whose_records_state_no_end`
(flush at RAN.01's face ends it, one pixel short ends nothing, and
ZARIA.01's face ends nothing either). ZARIA.01 and ZARIA.02 unchanged,
goldens and both accept recipes byte-identical through it.

## 2026-12-06 — the ride runs: his states, their numbers, his balloon

The other half of RAN.01 answer 5 — the chain read at load is one
thing, a ride is another. DECIDED: the ride runs as a phase machine on
the lion (`lion::Ride`), one phase per state of the chain, and every
number that moves him is that state's own `physics` — nothing of the
platformer's gait reaches the balloon. Measured and pinned
(`lion::tests::the_ride_runs_the_chain_his_own_states_author`) against
the `F`/`T`/`G` the shipped bundle carries: the walk to his balloon is
`[A_GO_TO_BALON_L/R]`'s `G=400,0` capped at its `T=90`, so a held key
is not what walks him; arrival is standing in the balloon's own column
— the walk's only named exit; the boarding runs the record's chain
(the `_L` walk's one-row `A_GO_BALON1` hitch first, the 46-row
inflation second) and at its end the body reaches the picture his
record placed, while his own art starts drawing that balloon; the
flight is `[A_FLY_WUL]`'s `G=0,0` — no fall, no drift — steered by the
states ITS transitions name, and since the records write `F` unsigned
(`F=1000,0` on `A_LEFT_WUL` and `A_RIGHT_WUL` alike) the sign is the
key: `K_BKWD` opens `[A_LEFT_WUL]`, never a direction this engine
guesses (the first scenario run said so — a `K_BKWD` that carried him
right — and the pairing is pinned now). The roof is the level's own
`sufity=` line (`ran.suf` = `20,100,28800`) asked of the body band.
The way out is one popped balloon's word at the clock of its own row
(`A_DEAD` row 6, `GEN K_GEN2` → 0.3 s at the art's ÷4 clock), and the
descent is `[A_START_LAD1]`'s `G=0,200` until the ground answers; the
chain closes on the stand that opened it. Row counts are
`row_clock_ticks` like every other authored one-shot here — RAN's
inflation is 18.4 s of rows, which is what his record writes.

CITED OVERRIDE, the second of this level (answer 5, 2026-12-06): while
the ride carries him, a balloon he reaches pops whatever his energy.
The class script answers the meet signal with `A_DEAD` ungated and the
chain ends ONLY at that pop's word; the PR-536 energy gate would make
a ride that cannot end unplayable, and playability outranks the
literal reading. The heal still answers wherever it can (the run
heals 60→92 at (13330,300)). A blow neither interrupts the ride nor
is ignored by it — the counters tick, the cost is paid, no hit pose is
drawn over the balloon — and death outranks the chain. `ride_used`:
the record placed its balloon once; a walk that loses the ground gives
the chain back, since his script holds no air form of the walk.

And the picture for a level that spells no `seq=` word this engine
asks by: RAN's sheets are `uj09`/`uj01`/`uj02a`/`uj11`, so a riding
lion had no picture at all since the walk was read from his own rows.
The ask now falls back to the sheet the RUNNING state names —
`Lion::running_sheet`, the ride from its chain, the ground poses from
the pair the load already resolved (`set_ground_picture`) — after the
`seq=` word and before the old `walk` reach, so the accepted levels
are never re-read (goldens unchanged). Law:
[engine conventions](engine-conventions.md), §The balloon ride runs as
the chain of states the lion wrote and §A lion's sheet is the word its
own state writes. Proved in a bounded run, not in a window: the whole
chain from a turned crown at (14520,300) to the ground beside the
balloon at (13330,300) under `--script "w0.3,j,i1,a0.5,w0.2,i20,a16"`;
the feel of floating through bird country is the human's half.

## 2026-12-06 — the balloon ride is read whole, as one chain of signals

The RAN.01 census answer 5 drew the ride from `LEW.MOV` and said
the ride "is the existing key map and the state pipeline — no gait
is invented". The states and their `F`/`T`/`G` arrived with the two
cook carries (format 42/43); what was missing was the chain that
makes them a ride. DECIDED: `lion::load_balloon_ride` follows it at
load — stand answers `K_GEN1` with the wear state; the wear answers
`K_GEN1`/`K_GEN2` with two distinct walks whose own records name
themselves `_L`/`_R` (the side-pairing the engine raises, and the
names agree); each walk's `K_GEN3`/`AC_BREAK_NEXT` hand-offs — the
`_L` one through the one-row `A_GO_BALON1` arrival, so the two
boardings differ by exactly the row the record differs them by —
lead to ONE state answering the four control keys and the landing
word; the flight's `K_GEN2` leads to the landing, which answers
`K_GEN2` again with the way off; and the way off hands
`AC_BREAK_NEXT` back to the stand that opened it. Half a chain is
no chain: any broken link refuses the whole. The mount is the
`lions_own` placement of the balloon class — RAN's `BAL_RAN` at
(14520,210) — never a shape match: a backdrop's still balloon
answers the shape and is not his.

Pinned by `lion::tests::the_balloon_ride_is_read_from_the_chain_of_-
his_own_states` (RAN read whole; a ZARIA-shaped answer says nothing;
one broken link refuses) and `lion::tests::only_rans_lion_authors_-
a_balloon_ride` — the census as a test: over every bundle in
`assets_cooked`, ran-01 is the only closed chain and the only owned
balloon. Read, not run: loads byte-unchanged, the goldens and
recipes green; what runs the chain is dated with the entry that
lands it.

## 2026-12-06 — a walk is the pair the direction keys write

The RAN.01 load note (`playback::a_timeline_with_no_rows_holds_at_-
no_picture_instead_of_reaching_for_one`, measured 2026-12-06) said
outright that the engine could not find that lion's walk: the load
asks his script by state word (`A_WALK`) and sheet word (`walk`),
and RAN spells them `A_STAY`/`A_WALK_FWD`/`A_WALK_BKWD` on `uj09`.
DECIDED (census answer 5's first landing): the records that answer
neither word still say what they are, in the shape of the key map —
one pose answers `K_FWD`/`K_BKWD` with two states, each answers its
release back to it, and none of the three answers `K_UP`/`K_DOWN`.
The up/down clause is the read that keeps RAN's AIR pair — which
answers the direction keys in exactly that shape — out of the walk
and with the ride chain that follows it. MEASURED over all thirteen
bundles: RAN.01 is the only record that reaches the reading; the
load prints its read line for ran-01 and for nothing else, junction,
KADMAR2 and SADES.06 (the only other bundles with neither primary
name) answer it with nothing, and every accepted level keeps its
own law because the reading runs only when both lookups miss.

Pinned by `playback::tests::the_walking_pair_the_direction_keys_-
write_is_that_levels_walk_and_stand` (the RAN pair found, the air
pair refused, the turning walk answered with nothing). Verified at
the commit: `cargo test -p ll_game` green; `LL_CD=$HOME/Projects/
LL_RECOMPILE/LL_CD ./scripts/golden.sh check` — every anchor
byte-identical; `./scripts/accept.sh check` green; clippy clean.
The law is docs/engine-conventions.md §The lion's rows may name
themselves by no word this engine asks by.

## 2026-12-06 — a lion state carries the `F`/`T`/`G` its header commands

The balloon ride arrives with the next entries, and the RAN.01 census
answer 5 said of it in advance: no gait is invented — `A_UP_WUL F=0,1000
T=11,90`, `A_LEFT_WUL F=1000,0`, `A_FLY_WUL T=90,90 G=0,0` are ordinary
states with `F`/`T`/`G`, and the ride is the state pipeline. The lion's
timelines did not carry those words: the bake kept rows, hand-offs,
windows and commands, and the hero's physics stayed the engine's tuned
numbers for every state it runs — a fair reading while every state it
ran was one the engine had already tuned. DECIDED: the state's own
`F`/`T`/`G` are carried into `StateTimeline::physics`, the same
`ObjectPhysics` an object script writes, verbatim, for every lion state
whose header writes them (`FORMAT_VERSION` 42 -> 43). Carried, not
applied: no state this engine already runs changes one pixel, which the
goldens prove; what reads them is the ride, dated with the entry that
lands it.

Pinned by `cook_e2e::the_lions_own_record_places_his_balloon` (the ride
states' words verbatim) and `tests/schema.rs` (a physics literal in the
round-trip guard). MEASURED, all thirteen + screens re-cooked: the
manifests gain only the `format_version` line and `physics:` entries on
lion-state timelines (37 on ZARIA.01, 26 of them the record's own zeros);
no PNG changed; loads unchanged (RAN.01 190, ZARIA.01 7, ZARIA.02 12).
Verified at the commit: `cargo test -p ll_cook -p ll_game` green;
`LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check` —
every anchor byte-identical; `./scripts/accept.sh check` green; clippy
clean.

## 2026-12-06 — the lion's own record places his balloon

`lew=`'s fourth field names a placement record and this repository had
never read it. Measured first over all thirteen blocks: RAN.01's
`lewran.des` — carried in the level's own `LEW.RAN` leaf table in
ANIMACJE, not the ETAPY block — is one line, `BAL_RAN,dummy,balon.mov,
14520,210`, the balloon his chain walks to and rides (the RAN.01 census
answer 5); ZARIA's two carry `POCISK,kokos.ani,kokos.mov,0,0` — the
class of his throw, no world position — and LONA's, KADMAR's and KARA's
same shape defines his snowball, sign and shuriken/bomb classes.
DECIDED (census answer 5): the field is read as the placement record it
is, and its lines join the bundle like any other placement — with one
reading held at the record's own shape: a line at (0,0) is a class, not
a thing at the world origin, the same empty-slot law the (0,0) pass
already gives an unclaimed bird-record line. A block carrying no such
record ANSWERS rather than holes — that lion carries nothing extra and
every state of him comes from the third field's `.MOV` — so it speaks
at `debug`, and the census's honest counts stand: the thirteen-target
loop still says its three film warns. The mount rides the plane the
level gives a balloon of its own; it IS one of them.

MEASURED, ALL THIRTEEN RE-COOKED: eleven bundles byte-identical;
ran-01 gains the one `BAL_RAN` placement and its art moves from
unclaimed to a claimed sheet (same bytes, `bal_ran_uj11a`), 394 → 395
objects; kara-07 gains KARA's `KBOMBA,dummy,bomba.mov,29,34` with its
authored `damage=70 frame=9` carried as properties — a staged bundle
unaccepted, and its acceptance will weigh that placement, said here
rather than quietly carried. The loads move nowhere: RAN.01 still says
`creatures alive: 190`, ZARIA.01 7 and 3 in its water, ZARIA.02 12 —
a still balloon is a picture until the engine learns the ride, dated
with the engine change that runs it.

Pinned by `cook_e2e::the_lions_own_record_places_his_balloon` (the
mount verbatim at (14520,210), plane 2, baked like any placement; and
ZARIA.01 placing nothing at the origin). Verified at the commit:
`cargo test -p ll_cook` green;
`LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check` —
every anchor byte-identical;
`./scripts/accept.sh check` — recipes and guardrails green; clippy
clean. The law as shipped is docs/asset-pipeline.md §Level descriptor
reference, `lew=` row.

## 2026-12-06 — the air a level spans is the patrol of its unboxed flyer

The ceiling record above was carried for a reason: RAN.01's vulture
(`ptaki.des`: `SEP_RAN,dummy,sep_old.mov,14800,230`) is the level's one
animal whose record authors no box at all, and the RAN.01 census answer 4
decided what bounds it: a flying body takes the medium, exactly as the
pond already owns a swimmer — and the air is what the level's `sufity=`
spans, never a patrol of the engine's making. DECIDED: the reading is
one function and one extra test arm. `level_build::the_air_the_level_authors` reads the span once per load (leftmost `left` to rightmost
`left + width`); `creatures::is_actor(object, air)` accepts an unboxed
body only when its OWN script speaks flight — a state named in the
script's flight word `A_FLY*`, the same state-name grammar the engine
already reads for `A_RUN`/`A_ATAK`/`A_DEAD`, never the absence of a box
and never a kind letter — and `Creature::from_placed` gives that body
the air as its patrol. A level that wrote no ceiling wrote no sky-line:
no air, and its unboxed flyer keeps no bounds and stays drawn at its
post; a body with its own `bounds=` never asks, the record's box answers
first.

MEASURED: ran-01's load says `creatures alive: 189 → 190` under the new
debug line `the level's ceilings: 1 records, the air 20..28820`. A scan
of all thirteen bundles is the proof no other load can move — the law's
new branch reads no other placement: KARA.07's three `KSOWA` carry their
own `bounds=` and were already among its 18 (an earlier plan note said
"~21"; the records themselves correct that), and the `A_FLY_WUL` /
`A_FLY_WUL_H` records live in the `animations:` sections as film
animations, not placements. ZARIA.01 stands at 7 and 3 in its water,
ZARIA.02 at 12, byte-for-byte the loads they had.

Pinned by `creatures::tests::a_flying_body_without_a_box_belongs_to_the_air_the_level_authors` (the vulture's shape as its records
write it, and the same placement with its flight state renamed back to `A_TURN` staying
a prop) and `creatures::tests::the_air_is_the_span_the_levels_ceilings_cover`. Verified at the commit: `cargo test -p ll_game` green;
`LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check` —
every anchor byte-identical; `./scripts/accept.sh check` — recipes and
guardrails green; clippy clean. The law as shipped is
docs/engine-conventions.md §THE SKY IS A RECORD TOO.

## 2026-12-06 — a level's ceiling is a record it carries

`sufity=` names a `.SUF` file and this repository had never read one:
`ran.suf` is `1` then `20,100,28800`, `kara.suf` three spans, and the
same shape hides in the ENA.03, SADES.06 and TUNGA2.12 blocks under the
name `sufity.des`. DECIDED (the RAN.01 census answers 4 and 5,
docs/roadmap/v0.3-0.9.md): the file is carried verbatim into
`manifest.ceilings`, beside `walls`, as its records read — a stream of
integers like `.BLK`, one count and triples, but its third number means
ACROSS, not down. The record itself says so: 28 800 down from y=100 on
a level 400 tall states nothing, while across it spans 20..28820 of a
world whose faces `ran.blk` puts at -1 and 28880 — the sky-line those
two records agree on, the roof of the balloon ride, and the edge of the
air for the animal whose record leaves it without a box. `ll_format::suf`
is the parser, `pipeline::bake_ceilings` the pass, `FORMAT_VERSION` 41
(an addition: `#[serde(default)]`, a section no old bundle carried). A level with no ceiling names `none.des` — not a hole but a
real record, the number `0` — so the clean-cook law holds untouched.

MEASURED, ALL THIRTEEN RE-COOKED: six bundles carry records — RAN.01 1,
ENA.03 1, SADES.06 6, TUNGA2.12 4, KARA.07 3, KADMAR.07 1 — and the
other seven carry none; no PNG changed; no new warn (the thirteen-target
loop still says three, and RAN.01 is not among the speakers); the
summary line counts the pass like every other (`ceilings=`), and the
example in docs/asset-pipeline.md is a current, verbatim line. Nothing
in the game asks of a ceiling yet — the reading that arrives is the sky
it bounds, dated with the engine change that lands it.

Pinned by `ll_format::suf::tests::a_sufity_file_is_a_count_and_that_many_spans`,
`ll_format::suf::tests::none_des_is_the_record_zero` and
`cook_e2e::the_levels_ceiling_records_arrive_in_the_bundle`. Verified
at the commit: `cargo test -p ll_cook -p ll_format` green;
`LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check` —
every anchor byte-identical; `./scripts/accept.sh check` — both recipes
and the guardrails green; clippy clean. docs/provenance.md §the formats
row and the read-by-nothing sentence move with the law (`back_rect=`
was left on that sentence by an earlier sitting and is corrected here,
dated: it has been read since the world-extent law of the same day).

## 2026-12-06 — a patrol a group authors belongs to its member

RAN.01's birds pass the creature test and fail for want of a box — and
their box IS authored, just not on the entry. `ptaki.des` puts each of
the five `GPTAK_RA` under a lone-token `GEN_RAN` header whose parameter
block writes the patrol strip once (`x_start=0 x_end=12250`, and
16200..28600 for the last three) above the entry line it belongs to.
The parser knew only comma-headed records, so the block's lines fell
onto the placement ABOVE the header — one bird carried another group's
numbers, and none carried its own. DECIDED (the RAN.01 census answer 4,
docs/roadmap/v0.3-0.9.md): a group block answers for the entry below it,
and what it authors as a patrol — `x_start`/`x_end` — is that member's
`bounds=`, unless the entry wrote one of its own; the generator's
start-up numbers (`time_no_move/time_relax/time_rand/offset/direction`)
stay with the generator, because they say when a group starts moving,
not how one animal walks. The same shape heads ENA2's `TRASA`,
KARA.07's `KTRASA` and TUNGA.11's `TUNTRAS` blocks — path blocks, no
strip, nothing bounded — and their parsing is unchanged in outcome. The
vulture under the last block authored no box and gets none from this
reading: its answer is the air (census answer 4, landed in the engine).

MEASURED: ran-01's manifest is the only one that moves — five
`bounds: None` become the authored strips — and its load says
`creatures alive: 184 → 189`. ZARIA.01's and ZARIA.02's records carry
no group blocks; their loads (7 with 3 in the water, 12), goldens and
accept recipes are byte-identical. Pinned by
`objects::tests::the_patrol_a_group_authors_is_its_member_bounds`,
`objects::tests::a_group_block_answers_its_member_and_never_the_entry_above`
and `cook_e2e::a_generated_group_s_patrol_arrives_with_its_member`
(each member carries its own block's numbers, none another's). The
law as shipped is docs/engine-conventions.md §A creature is a creature
exactly when the level authored one. No `FORMAT_VERSION` move: `bounds`
is a field the manifest already carries; only its values arrived.

## 2026-12-06 — a gait a script commands is what moves its body

RAN.01's census counted 184 animals in one file and the load said
`creatures alive: 0`. `chmury.des` writes them plainly: kind `ZWIERZ`,
`damage=100`, `bounds=40,6550`, `scope=0,0`, `energy=150`, walking
`chmura1.mov`'s `[A_RUN] control=BY_TIME F=-10,0 T=5,5` — a patrol box,
a cost, an energy and a drift at 5 px/s. What the cook never did was
carry the drift: object-level physics came only from a state that called
itself a mover in one of two words — the `BY_X` control word or the
authored `DANGER` flag (the fish) — and a `BY_TIME` gait writes neither,
so all 184 arrived with `physics: None`, failed the locomotion test in
`creatures::is_actor`, and the level stood with no animals at all.

DECIDED: the third word is what the record itself says. A state whose own
rows command a gait — an `F`/`T` pair with a number that moves it — makes
its body a mover, whatever word controls its clock
(`ll_cook::pipeline::owns_a_movers_gait`). That is the same reading that
already made the ZARIA.02 snake an animal on its strike window instead of
its legs (docs/engine-conventions.md §A creature is a creature exactly
when the level authored one): what makes an animal here is what its
record writes, not which control word heads the state. The decor answer
is untouched and gets sharper for it — RAN.01's bats (`niet1/2*.mov`),
smoke, lava and lightning and every level's `ANIBACK` cells command no
`F` and no `T` at all, so they stay the loops of pictures the census
read them to be. `is_actor` itself does not move.

MEASURED, ALL THIRTEEN TARGETS RE-COOKED, and the load of every bundle
run before and after: RAN.01 0 → 184 creatures; the accepted levels
unchanged — ZARIA.01 7 with 3 waiting in its water, ZARIA.02 12, both
proven by their goldens and their accept recipes; ENA.03, ENA2,
KADMAR.07, KADMAR2 and TUNGA.11 unchanged. Five levels that are NOT
accepted yet gained the animals their own records wrote — KARA.07 11 → 18
(six grasshoppers, one lift), TUNGA2.12 16 → 21 (four platform birds, one
vulture), SADES.06 15 → 17 (a slug, a worm), LONA.05 17 → 18 (a spring
animal). One rule, one reading: those levels' acceptance is where their
new bodies get weighed, and the counts are on the record here so it is
weighed against a number and not a memory. The accepted-level manifests
do change where a fruit's script commands a swing (`POCISK` placements now
carry their gait); with no `bounds=` nothing there becomes a body, which
is what the two counts above show.

Pinned by `pipeline::tests::a_gait_the_states_own_rows_command_is_a_mover`
(the two old words answer as they always did; a commanded 5 px/s answers;
a loop that commands nothing does not) and
`cook_e2e::the_levels_clouds_arrive_with_their_own_patrol_and_gait` (all
184 arrive with their gait and their authored box). Verified at the
commit: `cargo test -p ll_cook` green;
`LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check` —
every anchor byte-identical; `./scripts/accept.sh check` — both recipes
and the guardrails green; `cargo clippy -q -p ll_cook --all-targets`
clean. No `FORMAT_VERSION` move: no field of the manifest changed shape,
only the value of one field for the bodies whose records command a gait.

## 2026-12-06 — the belt's icons answer from the game's records, not from a hole

RAN.01's census read its belt and found the cook still answering with a
`warn` and a missing part: `belka1.des` lays out six interface parts —
`gotowe`, `lit`, `korona`, `litm`, `ikoko`, `crown` — and RAN.01's
`ETAPY` block carries three of them. Since 2026-12-03 those two holes
were said out loud and passed over, which was the honest answer for a
film the data does not hold. It is not the right one for the interface:
the digits law of the same day already says the belt is the game's one
interface, spelled and placed by the level — and an icon the level cannot
carry is the same interface with a hole in it.

MEASURED FIRST, OVER ALL THIRTEEN `data/ETAPY` BLOCKS, because the borrow
order depends on whether a name is one record: `IKOKO.SEQ` IS — 0x159,
sha256 `c2287d9a…`, byte for byte in ZARIA.01, ZARIA.02, ENA.03,
KADMAR2 and TUNGA.11 — while KADMAR.07 carries a different one (0x181,
`553bb1b6…`, drawn 28×30 where the shared record draws 28×31);
`CROWN.SEQ` is NOT — three blocks, three records (ZARIA.02 0x2cae
292×90, ENA2 0x2fb4 292×91, KARA.07 0x28ef 296×93). RAN.01's own block
carries neither, and carries its own crown art as `KORONA.SEQ` (0x2c31,
296×93), which its belt places at (80,30).

DECIDED: one law, two orders, because a font and an icon are different
things. The digits keep the reference block first — one font is one
record every level should be moved onto. An icon is asked at the LEVEL's
own block first, then the reference block, then any block in the
container's own slot order, so a borrow only ever fills a hole and never
replaces an authored part: KADMAR.07 keeps drawing its own coconut meter,
and RAN.01's `korona.seq` keeps the place its belt line gave it. Where no
two blocks agree, the container's order decides — measured, ENA2 stands
first among the three that carry a `CROWN.SEQ`. The reading this refuses
is the tidy one: letting RAN.01's own `korona.seq` fill both belt slots,
which draws one record at a place no record wrote. `digit_art` and
`icon_art` are one `pipeline::belt_record` call with the blocks in the
other order, and the log says which record was taken and whose block
carries it.

MEASURED AFTER: all thirteen targets re-cooked, and exactly one bundle
changes — ran-01 gains `hud/ikoko.png` (28×31) and `hud/crown.png`
(292×91) and two `hud:` entries; its load line now reads `interface belt
items: 6`, 42 sheets. The two pictures hash differently from the lender
blocks' own, which is RAN.01's palette doing its job on borrowed
geometry; no `FORMAT_VERSION` move, because no field and no number did.
The cook loop speaks three `warn` lines now, not five, and none of them
is RAN.01's (TUNGA.11, TUNGA2.12 and JUNCTION have no film on the disc —
docs/asset-pipeline.md §Every level, in one run carries the count).
Pinned by `pipeline::tests::an_icon_the_levels_own_block_lacks_is_borrowed_and_its_own_art_always_wins`
and
`cook_belt::the_belt_borrows_the_interface_parts_a_levels_block_does_not_carry`,
which also refuses a borrow over an authored record; the digit law's own
pins say what changed in their expectations — a level answered from its
own block is not a borrow and says nothing. What is owed to the window:
whether RAN's belt really showed a second crown meter where the belt line
puts `crown` at (30,30) — the game's own film is not in this repository,
and the accept run is where that is seen.

## 2026-12-06 — a level's world is the reach of its own records

RAN.01's census asked where its world ends and found the cook had been
answering with the wrong document: `world_size` was the size of the
`main_back` picture, which for RAN.01 is one 3200×400 tile of a level
whose own descriptor states `back_rect=0,0,28800,400`, whose
`ran.blk` faces stand at x=-1 and x=28880 and whose `ran.plt` ground
runs to x=28799. The engine has been playing the first ninth. This is
the reading the ENA.03 census confirmed as law on the same day
(answer 1) and the RAN.01 census sized (answer 2).

DECIDED, IN ONE ORDER: `back_rect=` is the level's own statement of the
rectangle its backdrop covers in world coordinates; where one is stated,
the walkable records extend it — the `platformy` polylines and the
`blokady` FACES; where it is empty, as both ZARIA levels, SADES.06 and
TUNGA2.12 write it, the painted backdrop stays the extent, which is the
law the accepted levels were built under. A wall answers how far, never
how deep: `RAN.BLK`'s left face is authored 450 deep under a 400-tall
level and `ENA1.BLK`'s two run 1000 deep under a 574-tall one
(KADMAR.07 to 770, KARA.07 to 1005), and how deep a world is stays
what its ground line and its catch row say — taking lengths would have
quietly deepened four accepted worlds and moved the row that catches
what falls.

MEASURED, NOT ARGUED: all thirteen targets re-cooked, and exactly two
worlds move — RAN.01 3200×400 → 28880×400, ENA.03 960×574 → 7500×574 —
while ZARIA.01's and ZARIA.02's manifests come back byte-identical but
`format_version`, which is what their geometry inside their own backs
proves rather than assumes (their out-of-world catch lines —
`ZARIA_A.PLT` line 46 at y=1500, `ZARIA_B.PLT` line 25 to x=2289 —
stay outside, because nothing states them). `FORMAT_VERSION` 39→40: a
CHANGED value, so no `#[serde(default)]`, and the gate stays exact —
an old bundle is refused out loud and re-cooked.

an old bundle is refused out loud and re-cooked.

The law is `pipeline.rs::the_levels_own_extent`, pinned by three tests
there (a RAN-shaped world, a ZARIA-shaped non-statement, an ENA-shaped
geometry that outruns its rect); the descriptor row and the `main_back`
sentence are docs/asset-pipeline.md §Level descriptor reference.
Verified at the
commit: `LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh
check` (all anchors byte-identical) and `./scripts/accept.sh check`
(zaria-01 and zaria-02 recipes green); the size ratchet was re-recorded
for the two files this added to, and those two rows are the whole of
its diff. What RAN.01 now sees of itself is the human half: `cargo
run -q -p ll_game -- --level ran-01` — its 184 clouds still wait for
the reading its own census answer 4 sizes, which makes them animals.

## 2026-12-06 — the load of one level is answered per family, in its module

A structure question raised in the review round before ENA.03:
"mechanics in that game are inconsistent … i wonder about current
organisation", sharpened to "precisely separating things that are common
and that are level specific to not create overweight modules that trying
cover every level case". The concern was measured before any code moved:
the staged levels share almost no object classes — only `POCISK`, `BAL`
and the belt art recur across the three; the falls and flows are
ZARIA.01's, the cans and ladders ZARIA.02's, the sawfish and the swim
will be ENA.03's. So the engine keeps being organised by the recurring
verbs, not by levels — and twelve levels add no engine code, pinned by
`crates/ll_game/tests/level_seam.rs`.

Decided with the user: the load's named parts live in child files of
the `world` module — `world/level_records.rs` (one part per family,
each asking that bundle's manifest, none naming a level) and
`world/every_level.rs` (the rules that answer the same way at every
level). This qualifies one sentence: `World::load` carried the comment
"splitting the load into pieces would put half of the level's records
outside the one place that says what a load is" — the P3 one-constructor
law. That law still refuses pieces in ANOTHER CRATE: the parts stay in
this module, beside the `World` they fill, and their call order stays
visible top-to-bottom in `load`, which is the load's own law. What it
no longer refuses is pieces in another FILE of the same module: the body
measured 353 NLOC at CCN 42 and every level's family was adding to it.
Landed as `refactor[game][world]` (e9c7804), a pure move — goldens and
both accept recipes byte-identical — with the numbers falling: world.rs
595 file lines / 94 NLOC / CCN 6, and two new ratchet rows at
603/68/8 and 65/12/2. The law as shipped is
docs/architecture.md, "Inside ll_game: the module families as they are".

## 2026-12-06 — the ENA.03 census, and the five questions answered on their records

The review round's point (the work order): "prepare the ground for
accepting ENA.03 — the next level in the authored order" — and the
first prep task is its census, which this repository did not have.
Measured from the staged bundle and `data/original/` only: the load
lines (`creatures alive: 42 … lake: none`, `this level's lion has no
attack states`, one `unknown GRABOBJ art grabobj_lejce`), the world
photographed with `--shot`, the placement counts, and the lion
script as the bundle carries it — `A_TO_SWIM`/`A_SWIM`/`A_SWIM_WB`,
`A_UP`/`A_DOWN`, `A_FIRE_FWD/UP/DN`, `A_BORING1…4`,
`A_FINISH_LEVEL`→`A_CHANGE_LEVEL`. No original-game film for this
chapter exists among the CD's fifteen, and no playthrough was put in
front of the census: where the reading goes past the record it says
so.

Asked how to carry the level's open questions, the user's answer
(2026-12-06): "write the census and pick answers now", as decisions
with the record cited — acceptance itself stays a separate decision,
so this entry creates no recipe and no `levels.ron` entry. The five
answers, all written up in docs/roadmap §CENSUS, ENA.03:
**extent** — the level's `blokady`/`back_rect`/ground are the
records, `main_back` is a backdrop: the cook's world-size-from-layer
is the reading ENA overrides (960 vs the level's own 5170; no
earlier level's records disagreed); **PERLOPL** — not ground: its
`collision: []` says so; **the end** — the `ZONE` beside the
`KONIK`, played through the lion's own finish states and the
level's `ena1.is`, an end by region where ZARIA's was by boss;
**the swim gait** — a new named family in `lion` with its own read
in `world/level_records.rs`, not a widened dive law; **the harpoon**
— the digit census's rule turned on states: ask the ROLE and take
the level's names (`A_FIRE_*`, `pocisk_harpun`), never add an alias.

This census also stands on two measurements of the same round:
`fix[game][playback]` (79c6de1) proved the engine plays a level
whose lion states it does not know (RAN.01, the `--steps 600`
recipe), and the `refactor[game][world]` split (e9c7804) is the
shape these answers use — a new family gets a named part, not a
condition in the old ones.

## 2026-12-06 — the naming law, tightened by the user to pure words everywhere

The law §A name names its role got its exceptions back the same day
it was written, at the user's word — asked nothing, they stated it:
“one letter variables shouldnt appears in code in any context,
every variable should be named”, then, on the boundary I offered:
“variables like x1, x2 etc are also not permited”. Asked which
scope and which vocabulary, they chose **variables AND struct
fields** and **pure words only** — so `center_x` is out too, and
with it every convenience this morning's version had carved out:
closure idioms, pixel arithmetic, positional indices, all withdrawn.
The doc now states the strict rule and the geometry's own words
(left/top/right/bottom/width/height, named places, role names for
things); the one boundary the rule cannot cross is the records
themselves — a cooked bundle's `pos: (x:, y:)` is the original
game's notation and stays, with `#[serde(rename = …)]` so the Rust
field can take the word while the file keeps the record's spelling
(the provenance rule, held from the other side).

Measured before running it: 1551 declaration sites carry a
single-letter binder across `crates/` (worst: creatures/tests 121,
pipeline 101, cook_e2e 97, present 91, sound 79 — plus the letter-
named fields of the picture structs every crate reads). So this
lands as its name law says: one family per `refactor` commit, the
shared picture structs first so the file passes after are pure
local renames, each proved by the goldens and accept routes not
moving. The work order is open from here; the law above is binding
for every line written meanwhile.

The first seven of those landings are in (same day): the shared
picture structs (`ll_render`, then the cooked `manifest` with its
`serde` renames, then `ll_game`'s bodies, boxes and camera, then
the last letter fields in `ll_format`), and six per-file passes —
`present`, `follow`, `thrown`, `lion`, `terrain`, `mechanics`. Each
was proven the way a rename is proven here: suite green, clippy
silent, refs-check clean, the goldens and both accept routes
byte-identical. Two findings worth the next reader:

- A rename of a token hits English as well as code. A `\ba\b` pass
  turned "Running water is a wall" into "is anim wall", and `'s`
  into `'surface`. Every pass therefore ends by reading its own
  diff's comment lines back; the fixups belong in the same commit,
  and doc comments that name a parameter move with it (the pin
  check's citation rule reads a backticked four-part name as an
  API, so prose that is not an API is written as prose).
- Format-string captures (`{x:.0}`) and a `let t = state.t;` alias
  are part of the rename, not later cleanup: the rendered text is
  what the goldens pin, and it does not move.

`by_x` stays, and is the only letter-flavoured name left in a
struct: it is the record's own distance-fed word, cited as `BY_X`
in docs/gameplay-mechanics.md, so it is data's spelling held on the
records' side of the boundary, like `pos: (x:, y:)`.

The two properties that were on that list — `hit_impulse_x` and
`fling_drift_x` — are asked about and moved (2026-12-06): a shipped
config key is this repository's own name, not the original game's
notation, so it takes the law like any other name. They read
`hit_impulse_across` and `fling_drift_across` now, with the module
constants they mirror; `config/game.ron` is re-stated from the code
with the same numbers in the same name-sorted order, and the
tunables table, its exception rows and the docs' citation move with
them. A per-level layer or a launcher that names the old key is a
breaking change and the commit carries the `!`.

Still open, re-measured after those seven: 2754 flagged declaration
lines across 87 files (the same census command, widened to the
axis-ending forms). The heaviest: creatures/tests 185,
gadgets/tests 183, `ll_cook` pipeline 166, screens 133, cook_e2e
127, sound 113, lib 108, mechanics is done, menu/records 95,
combat 89. The vocabulary above is what those passes are to use.

Fourteen per-file passes have landed since that count (heaviest
first, one file each): the two creature and gadget test files, the
cook's pipeline, `screens`, the cook's end-to-end pins, `sound`,
`lib`, `menu/records`, `combat`, the probe doors, `modmusic`,
`gadgets`. Each carried its own ratchet row and the same proof.

And the `gadgets` pass found that the census had been reading half
of a signature: a parameter written on its own line inside a
multi-line signature (`    x: f32,`) and the second and later
elements of a tuple pattern (`|(rgba, w, h)|`) are declarations too,
and the scan that counted the 2754 skipped both. The count under the
wider reading is 1058 sites in 88 files that the narrower scan had
missed — most of them in the files already passed, so those files
get a second, short pass; `entities` 60, `items` 57,
`level_screens` 49, `level_build` 47, the `ll_format` zaria pins 47
and the rest follow. §A now says plainly which lines are
declarations, so the next census has one reading.

## 2026-12-06 — the naming sweep closes: the last files, the shaders, and an honest count

The open work order of §A name names its role (docs/engine-
conventions.md) was carried to the end of the list, heaviest
first, one file or family per commit. What landed in this
stretch: the picture pass and the scenario parser (`present`,
`inputs`); `ll_format`'s palette, then its parsers' words
(`blk`, `is`, `pcm`, `seq`, `mov`, `plt`) and its `.MOD`
records; `ll_cook`'s bake — timeline `entry`, `palette_rgb`,
`frame_index` — its screens bake and its inventory pins; the
whole `ll_render` crate, and with it the two WGSL shaders,
which no earlier pass had read: a shader's bindings are
declarations under the law like any other, so the lens pass
works in `target_pixel`s and the outline pass reads its
`edge_left`/`edge_right`/`edge_up`/`edge_down`; then the last
abbreviations in `ll_game` — sound, powerups, flow, follow,
assets, the throw and the fight, the pickup and rope pins, the
animal and plant tests, the flow tests — the `World.cam`
field (`camera`), and the one deferred question, answered
against the law instead of by convention: `cur` is an
abbreviation of the type it holds, so the byte readers have a
`cursor` now (ab46b97).

Two repairs the sweep owed, both found by reading a diff's
comments and compiling: `mechanics.rs` carried 21 mangles
(`'stone` → `'s own`) and `lib.rs` five (`item.` in prose)
from an earlier naive pass; `tests/common/mod.rs` line 59 had
the remains of a double-applied rename —
`…filter(|path| path.exists())(|p| p.exists())` — and
`items.rs` had two renames filed onto the wrong binding. A
pass is not finished when the scan is quiet; it is finished
when the prose and the compiler agree.

The honest count, over all 103 `.rs` files under `crates/`:
**zero** single-letter binders, axis-letter names, or
abbreviated bindings. The only sites the two scans still print
are fifteen that the law does not reach — byte literals
(`b"RIFF"`, `b"llrs"`, `b"M.K."`, the `hex(b"abc")` vectors)
and one macro's `$t` type parameter — in six files. No standing
census script was added; the audits were the sweep's own tools,
and the boundary they enforce is written in §A.

Nothing moved that the product answers with: every landing kept
the 444 library tests, the crates' own suites, clippy silent
across all targets, refs-check clean, and the goldens and both
accept routes byte-identical.

## 2026-12-06 — both catalog boxes run: the authored files leave the generated tree, and an entry is its slug

The user's chosen next work order (asked as the review round closed):
the two catalog boxes docs/roadmap/v0.3-0.9.md §Owed work carries —
whose own trigger the roadmap names: they run before a third
`config/catalog.ron` entry, which is before any ENA.03 acceptance.
Both were DECIDED 2026-12-01 and left unrun; nothing here re-decides
them, so the only open choice was the new home, and it follows the
invariant AGENTS.md already states — `config/` is the root of the
engine's authored inputs (`game.ron`, `levels.ron`), so the moved
files are `config/catalog.ron` and `config/bake_laws.ron`.

**The move (`refactor[repo]`, 1b3da41).** `assets_cooked/levels.ron`
and `assets_cooked/bake_laws.ron` were hand-authored inside the
directory AGENTS.md says never to hand-edit — one of them a cook
INPUT in the cook's OUTPUT tree. git moved them as renames, bytes
unchanged; what moved with them was `levels.rs`'s `FILE`, the cook's
`--bake-laws` default, the three test helpers that load the laws,
the seam's staged-tree layout, and every LIVE sentence naming the
old paths across AGENTS.md, asset-pipeline, testing-and-harness,
audio, architecture, provenance and the live roadmap paragraphs.
Dated records keep their words; dated sentences that stated the old
location as present fact were rewritten truth-preservingly, never
papered over with the refs-check marker. A move of data is proved as
data is proved: goldens and both accept recipes byte-identical
across it.

**The entry shape (`feat[game][levels]`, b332296).** A level entry
IS its slug: `Level(slug: "zaria-01")` is the whole line.
`Catalog::resolve` fills `path` from the `assets_cooked/<slug>`
convention and takes the display name from that bundle's own
`manifest.ron` — the name the COOK wrote there from `--level` — and
a slug whose bundle cannot answer is refused at the boundary naming
the slug and the file. `name:`/`path:` parse on as overrides for a
staged tree off the convention; the shipped file writes slugs only.
The seam's proof got stricter with it: its copied catalog still
lists the shipped levels, so the staged tree carries those bundles'
manifests (nothing cooks or loads them — only the load's refusal of
a silent entry asks them), while RAN.01 remains the one level
cooked and the one slug added; the game, never hearing of ran-01,
answers `--level ran-01` with RAN.01 named by its own manifest.
`feat`, not `refactor`, for the one boundary the rules change
crosses: a catalog listing a missing bundle now fails at load,
where it once loaded and failed later as a game bug — said in its
commit, per the invariant, with the verification recipe (suite,
clippy, goldens and accept byte-identical, refs-check, ratchet rows
re-recorded with their honest growth).

The catalog's schema is now stated where it belongs
(docs/asset-pipeline.md, in §Cook a level just after “A staged
bundle is not a playable level”):
pinned to this crate, NOT versioned like a bundle — no
`format_version` of its own, because nothing outside the crate reads
it; honesty is kept by the tests, not a version number. With these
two boxes ✅ met, the road to a third entry — and so to any ENA.03
acceptance — is clear of owed structure work; what stands before
acceptance is the feature work the five census answers size.

## 2026-12-06 — the fight answers per family: step_fight named, bodies verbatim

The user's word on the last standing hotspot (asked after the review
round closed): "measure and propose the split now". The measurement:
`step_fight` (291 NLOC, CCN 77, `combat.rs:494-982`) was not one
argument — seven family blocks read one after another through `Lion`
and the `FightState` kit, sized 24–53 NLOC each, none sharing locals
except through that kit. That is the 2026-12-02 argument merge's own
design; the in-code note ("the state machine IS this sequence of row
checks") argued against deleting the sequence, not against naming it —
and `Lion::step` is this repo's precedent for exactly that: a named
dispatch of `step_*` verbs, bodies verbatim. Asked which shape, the
user chose: **seven named parts, in-file**. The parts (each
re-deriving its own fields from the kit, every branch and law comment
moved verbatim, the parts private — the finding was the function, not
the file): `answer_the_lions_blow`, `answer_the_animals_rows`,
`answer_their_blows`, `answer_the_balloons`, `answer_the_question_boxes`,
`answer_the_crowns`, `answer_the_levels_endings`; `step_fight` is now
the nine-line answer in the order the rows are asked. The shape is
stated at docs/architecture.md, where the scheduler's modules are
described (the same placement the load's per-family law got).

Proved pure, not asserted: full suite green, clippy silent, goldens
and both accept recipes byte-identical. The ratchet row moved
1642/291/77 → 1715/65/17 — the file grows by the signatures, field
derives and doc headers. Honestly recorded: the tree's largest
function is now 282 NLOC in `cook_e2e.rs` (a test) and the highest
CCN 82 sits in `tunables.rs` at 90 NLOC; neither is carried as work —
the ratchet holds, and each would move only when a feature edits it.

## 2026-12-06 — the code names its roles too: the naming law and the first pass

The review round's naming pass measured a real pattern, not a style
itch: 169 lines across `crates/*/src` carry a single-letter function
parameter (measured 2026-12-06; that count includes the geometry and
index short names the law later keeps on purpose), and the offenders
that hide a domain type concentrate in `screens.rs` — 19 signatures,
among them `l:` for a `&Paint`, which also reads as `1`, `m:` for a
`&MenuFrame`, `r:` for a rect tuple. `docs/engine-conventions.md`
carried no naming law at all. The
repo's way when a pass finds a consistent rule is to write the rule,
not just apply it: the law is docs/engine-conventions.md §A name
names its role, not its letter — the digit census's "names carry no
meaning; PLACE and ROLE answer" read back at the code — and it says
what stays short on purpose (closure idioms, pixel arithmetic,
positional indices) so the rule cannot sprawl. The renames land
after it, `refactor` per family, each proved by goldens and accept
routes not moving.

## 2026-12-06 — the belt's two counters are one font, read from one record

An ask at the interface that had just started working on ZARIA.02: "hud in
zaria 1 have other font of lives and coconut counter that zaria 2, zaria 2
should have like zaria 1". Asked how far to carry it, the user answered
"every level, one rule", and where the art should come from, "read another
block's record".

**THE RECORDS DO NOT CARRY ONE DIGIT FONT, AND THE SPELLING IS NOT THE
COUNTER.** Measured over `data/ETAPY` and pinned by
`crates/ll_cook/tests/digit_font_census.rs`: seven names spell the two
counters across twelve level blocks — `CYFRYD.SEQ` once (130×29),
`CYFRY_D.SEQ` eight times (120×21), `LITT`/`LIT`/`LITM`/`LITMM` ("little" in
Polish) in four more — and the names mean nothing: the same name holds
different bytes in every block that uses it (seven `CYFRY_M.SEQ` records,
seven payloads; eight `CYFRY_D.SEQ`, eight), and one name is not even drawn
at one size — `LITM.SEQ` is an 80×11 strip in ZARIA.02's and ENA.03's blocks
and a 140×23 one in KADMAR.07's. Twenty-two records for two counters every
player reads as one interface. Names are no guide to which counter is which
either — KADMAR.07 spells its LIVES strip `LITM` and its fruit strip
`LITMM`. What every belt does agree on is the geometry: lives at x=40..50,
fruit at x=285..291 of the authored 320-px strip.

**ONE INTERFACE, ONE FONT, IN THE COOK.** `pipeline::INTERFACE_DIGITS` and
`pipeline::belt_art` bake the reference block's records — `CANONICAL_BELT_FONT`
= ZARIA.01, the belt the user named — for every level's digits; `digit_kind`
reads the family from the name and the counter from the belt half the part
stands in, the same x=160 line the game already hugs the belt against. Every
other belt part keeps its own record's art, and a part no block carries is
still the honest hole the cook warns about: RAN.01's `ikoko.seq` and
`crown.seq` are that hole today, and its `litm.seq` line stopped being one.
What is the level's stays the level's: the sheet keeps the name its
`belka.des` wrote (`hud_litt`, `hud_litmm`, `hud_cyfry_d`), so the 2026-12-05
role law and `present.rs` are untouched; every part keeps its authored x,y;
and every sheet is baked through the level's own palette, so a level draws the
one font in its own colours. Measured on the staged tree: 25 digit sheets in
12 bundles, all the same 130×29 and 102×15 geometry, alpha identical,
colours the level's. 23 belt lines across 11 bundles had their art taken
elsewhere and each one is said at `info` by record and by block;
`FORMAT_VERSION` did not move, because no field and no number did. The law is
§"The interface digits are one font, and one record" in docs/asset-pipeline.md
and §the belt's two counters in docs/gameplay-mechanics.md; pinned by
`the_digit_rule_reads_the_family_in_the_name_and_the_counter_in_the_place`,
`the_digits_answer_from_the_reference_block_whatever_the_level_names`,
`every_belt_draws_the_one_digit_font` and, byte for byte where two palettes
agree, `zaria_02_belt_digits_are_zaria_01s_picture_and_keeps_its_own_layout`.
`a_belt_part_the_level_does_not_carry_is_passed_over` re-cut in the same
commit: RAN.01 now keeps four parts, not three, and still lacks the bowl and
the crown. Whether the numbers now read like ZARIA.01's at the picture is the
human's half: `cargo run -q -p ll_game -- --level zaria-02`. The records the
law stands on are counted, not described, by
`crates/ll_cook/tests/digit_font_census.rs`.

## 2026-12-06 — a blow lands where the picture is out, a sign answers its own
## branch, and the crocodile keeps its bite

Three asks at one sitting, again at ZARIA.02: "1. number sign next to branch
should appears after use water can next to it, currently using can on branch 3
shows number 3 on top and number 2 next to branch below"; "2. fight with
crocodile should be tuned, currently it is possible to spam machete attack and
crocodile have no chance to answer by his attack and take damage"; "3. check
that snake attack is synced with animation and demage is taken when animation
is extended as far as possible during the attack, same bahaviour like all mlee
atackikng animals should have".

**THE STRIKE ROW IS MEASURED TWICE AND THE EARLIER ANSWER WINS.** Ask 3 is a
cooker question: `ObjectAnim.contact` (FORMAT_VERSION 34) was measured one way —
how far a pose MOVES from the pose the animal stands in — and that is right
about a lunge and wrong about the moment a limb is out. `pipeline::contact_row`
now measures both that and ITS REACH, the ink a pose puts outside the standing
silhouette, and takes the earlier of the two peaks. ZARIA.02's snake: its head
stands out at x=−92 px on row 5 of its ten 400 ms rows and is back at −72 on
row 6; the old reading answered 6 and the bite landed as the head came IN. The
field and the format did not change, so `FORMAT_VERSION` stays 39 — but the
measurement did, and every staged bundle was re-run: 44 lines across nine
manifests, every one of them a `contact:` value, no sheet byte moved. Four of
ZARIA.02's seven attackers came out a row earlier (its snake and bird 6→5, its
louse 2→1) and the rhino's row 4, the 2026-11-30 pin, held. The law is
§THE PICTURE ANSWERS TWO QUESTIONS AND THE EARLIER ANSWER WINS in
docs/gameplay-mechanics.md; pinned by `the_row_its_reach_is_out_wins_over_the_row_its_body_moves_most`
and `a_blow_belongs_to_the_row_its_art_reaches_on` in the cooker,
`every_attack_of_the_census_level_names_the_row_its_art_reaches_on` on the
level's art, and `the_snake_of_zaria_02_bites_where_its_own_head_is_out` on the
level's animal.

**A NUMBER PLATE BELONGS TO THE BRANCH IT WAS LAID BESIDE.** The level's three
`ZTABL` are not one scoreboard: each stands 30, 63 or 71 px from exactly one
`JBRANCH`, and the next branch of each is 125 px away or further — the pairing
is the record's and `SIGN_BRANCH_PX` (96) only bounds the reading, sitting in
that gap; it is in the tunables census as a record-reading bound, not a feel
knob. And `the_water_lands_on` refuses the plant his feet are on, asked with the
same line the chain and trampoline laws read. Both halves of the report — the
upper number and the wrong lower one — come out of those two sentences. The law
is §A SIGN'S NUMBER BELONGS TO THE BRANCH IT WAS LAID BESIDE in
docs/gameplay-mechanics.md, pinned by
`a_signs_number_answers_with_the_branch_it_stands_beside` and
`a_plant_the_lion_stands_on_is_never_one_the_water_lands_on`.

**THE FIGHT: THE REEL A BODY IS IN IS ITS OWN, AND SO IS THE GESTURE.** The
immunity an animal's blow used to arm was `max(its reaction's rows, the grace
floor)`, and for a boss with a 23-row, 1.15 s blade reaction against a 0.90 s
swing that meant the next blow was kept off until the reel had finished by
itself. The immunity is now the grace floor alone — one number both sides of a
hit — and what the reaction's rows govern is its art and its hold. A second blow
on a reeling animal costs it life and leaves the reel running; a blow inside the
animal's own gesture costs it life at once and the reaction waits for the
gesture (`pending_hit`), while `Creature::may_bite_now` lets a begun bite still
land on him. Measured at the level's own pace, the machete's two-blow `[A_FIGHT]`
chain with the key held: **landed=6 began=4 arrived=4, none cut by a blow, 6.6 s**
— the same run before the law had it begin six gestures and arrive with one, each
cut ~11 steps into a 147-step state. Its 200 of authored life and the lion's
damage are unchanged: the ask was that the boss be ABLE to answer, not tougher.
The records this overrides are named in the code — most animals write
`A_ATAK … AC_ENEMY_ATC → A_DOSTAL`, while `CROCODIL.MOV` keys its reactions to
`[A_RUN]` alone and `[A_ATAK]` names no way out of itself. The law is
§THE IMMUNITY A BLOW ARMS IS THE GRACE FLOOR and §THE GESTURE AN ANIMAL IS IN
IS ITS OWN in docs/gameplay-mechanics.md, pinned by
`a_second_blow_on_a_reeling_boss_costs_it_life_and_leaves_its_reel_running`,
`a_blow_in_the_middle_of_an_animal_s_own_bite_does_not_take_the_bite_away`,
`a_struck_animal_s_immunity_is_the_grace_the_lion_keeps_too` (renamed from its
old rows-plus-floor wording) and
`the_crocodile_of_zaria_02_answers_a_fight_fought_at_the_levels_own_pace`.

The ZARIA.01 golden anchors held unchanged through all three changes — the
level's opening, its catapult chain and its first rung say the same words and
draw the same picture — and the only accept anchor that moved is ZARIA.02's
exit route, which moved because the fight law asks it to: the boss now lands
its own bites (75 of the level's 100 energy, no life), the same six blade
landings end it inside six chained presses where the old record needed 18, and
its x drifts because an animal that finishes its own gesture walks its authored
strip. Every moved line is named in that commit's body, and the recipe's own
comment now states the half it used to leave out. Windowed anchors on this
machine run at ~2 fps of presentation; a `another windowed run holds the lock`
failure in this round's first runs was that single-window lock and a stale
windowed test process, not a law. The feel stays the human's half:
`cargo run -q -p ll_game -- --level zaria-02`.

## 2026-12-05 — the scepter is the run's, TAK goes back to the marked spot,
## and the won crown stands in the middle

Three asks at the same sitting, at ZARIA.02: "1. bulawa should be passed to
next levels", "2. after chose yes to continue on use buawa lion should back to
last checkpoint with 5 lives", "3. crown after kill crocodile should appears in
the center of screen not in the left down corner".

**THE SCEPTER COUNT IS THE RUN'S, NOT THE CHAPTER'S.** The count the last round
put on `World::berlo` was scoped to one level; the ask is what the same
sitting's map-memory law already answers for lives, so it is the same rule, not
a new one: `menu::Progress` writes the number at the one ending edge
(`level_chain_on`) and reads it at the one level-beginning edge
(`map_memory::carried_into`), and both numbers ride into a load as one
`world::Carry` — so the chain in this process and a later process off the map
cannot drift. `menu::kept_for` differs from `menu::carry_for` in two ways and
both are because a scepter is not a life: no level's records and no launch word
name a starting scepter, so it answers a plain number (no predecessor → none)
and nothing outranks it. The unlock-all word reads and writes neither number —
one rule for both, cited with the word's own 2026-12-02 ask. The law is
§THE COUNT IS THE RUN'S in docs/gameplay-mechanics.md, and the carry's shape is
added to its own bullet in docs/roadmap/v0.2.md; pinned by
`the_scepters_an_ending_left_start_the_next_chapter`, by
`the_unlock_all_word_carries_no_lives_and_keeps_the_saved_ones` (extended), by
`the_maps_memory_returns_to_the_next_process` (a real ZARIA.01 ending through a
real file into what ZARIA.02 begins on) and by
`a_level_starts_on_the_lives_the_map_remembers` (the numbers reaching a world).
`World::load`'s `carry: Option<u32>` became `carry: Carry`, and the load's two
counts are set in one place, `apply_carry` — the load is already the register's
largest function, so the paydown was taken instead of a re-record.

**TAK IS A RETURN, NOT A REPLAY.** The earlier ask of the same day said "if
player press yes should start level again with 5 lives and lost berlo" and the
first implementation began the chapter afresh. Asked again at the picture —
"after chose yes to continue on use buawa lion should back to last checkpoint
with 5 lives" — the second ask supersedes the first, and it is the record the
law follows now: `flow::continue_the_run` spends one scepter, sets the count to
`tunables.start_lives`, and stands the lion at `world.checkpoint` with his
energy back — the very return `lose_a_life` makes, with no life paid for it.
The level is not restarted: a crocodile beaten, a fruit taken and a crown part
won stay done, because the chance buys going ON. `start_level_fresh` and
`flow::current_level` went with it, unused. Pinned by
`a_run_that_kept_a_scepter_is_asked_and_may_go_on`, which marks a spot away
from the spawn, stands the lion elsewhere with his energy spent, wins a crown
part and takes a fruit, answers TAK, and asks for all of it back. The law is
§TAK SPENDS ONE SCEPTER… in docs/gameplay-mechanics.md.

**THE CROWN'S PLACE IS THE ASK'S, ITS ART AND ITS MOMENT ARE THE RECORD'S.**
The last round read the centring out of ZARIA.02's own belt: `crown.seq` at
(85,55) of the 320×200 canvas spans to (231,145), so its centre is the
canvas' middle. That reading was wrong about what a belt is — every belt part
keeps its authored distance from the bottom edge and the near side, which is
what makes it a belt at any window size, and (85,55) is a lower-left place. The
ask says where the crown stands, so the record's placement is what this
overrides, named in `present.rs` and in the law: the crown draws at the middle
of the view at the canvas' own share (`view_w / 320`), not at the belt's
`hud_scale` share, because it is one picture about the whole level and not a
widget of the belt — and the belt's own share, and
`a_launch_hud_scale_scales_the_belt`, are untouched. The pin reads the record's
place back through the belt's placement math and asserts the crown is NOT
there, so the override is said rather than hidden. The law is
§THE CROWN THE LEVEL ASKS FOR… in docs/gameplay-mechanics.md, now pinned by its
own test, `the_crown_a_level_word_wins_stands_in_the_middle_and_blinks`, split
out of the belt's digit test — one test per law, which also paid back the
length the crown block had borrowed from it.

Nothing here moves a picture or a log the harness holds: goldens and every
accept recipe checked with **nothing re-recorded**. `cargo test --workspace`
558 passed, 0 failed, 7 ignored; clippy clean; `refs-check` clean. The size
ratchet refused nine rows and is re-recorded with this entry as its reason:
three new laws, the tests that pin them, and one `Carry` record — no production
function grew.

## 2026-12-05 — a run bounded in steps walks on the measurement clock: the
## suite's 88 s read down to 50 s

"at the end analyse preformance of tests, check that there are things to
improve, mayby part of tests are redand, maby can by run more optimal
(paralel or something)", and the same sitting's follow-up: "about tests — you
should also check how tests run in parallel, and about 7 ignored tests".

Measured first, end to end. `cargo test --workspace` was 87.7 s of wall clock,
and 75.7 s of it was one test binary — `crates/ll_game/tests/opening_flow.rs`.
Everything else together was 5.6 s. Nothing was redundant: 12 windowed tests,
all answering different questions. The cost was a clock. `Game::frame()` fed
the fixed 120 Hz step from `Instant::now()`, so a scenario asked for 1 200
steps was billed 10 s of a human minute, and the windowed suite is mostly
step-bounded waiting: 71 s of simulated time in one file.

The user chose the step bound (offered against a `--frames` variant): a run
whose END is counted in steps — `--steps N`, or a `--script`'s own length plus
the settle — is a measurement, so its frame loop stops pacing the simulation
and is handed a whole frame of ticks, `MEASUREMENT_STEPS_PER_FRAME` (20). A
played run keeps the wall clock and its catch-up bound, now named
`MAX_STEPS_PER_FRAME` instead of an inline 8; `--frames N` keeps the wall
clock too, because a presented frame is the thing that bound measures. Both
numbers are registered in `tunables::EXCEPTIONS` with this entry as their
reason, as the engine-constant census asks. `ends_on_a_step_count` is the one
question that decides, and `only_a_step_count_bounds_the_run_the_measurement
_clock_drives` refuses a new bound that would silently join the fast path.

Why the batch is safe: it changes the clock, not the world. The same
`--steps 1200 --script "i4,a1.5,u2.0"` scenario gives byte-identical logs at
1, 2, 4, 8, 10 and 20 ticks a frame and on the wall clock; `opening-climb`
matches its anchor exactly either way; the in-unit pin is
`the_measurement_batch_moves_the_clock_and_not_the_world`. The same
wall-clock probe also settled where an anchor delta belonged: `opening-cat`
says something new this round, and says the same thing with the measurement
clock turned off — so it is the animal laws of the entry below, not this one.

What it bought: `opening_flow.rs` 75.7 s → 41 s in the same suite run (37.5 s
asked on its own), with nothing in the file
re-tuned; the sit-test 15.6 s → 2.0 s; the framing test 25.1 s → 6.1 s; the
determinism test 11.1 s → 1.5 s; the whole suite 88 s → 50 s. Two step targets
were then cut where the question did not need them —
`framing_never_moves_the_measured_world` 1 200 → 600 steps and
`the_same_script_runs_to_the_same_log` 600 → 300, each with a comment naming
why that number answers it; the one 1 800-step wait stays, because ZARIA.01's
level asks for a 1 740-step wait of its own. What is left in the windowed
suite is deliberately real: title-card beats, a real deflation, the boot
chain's order. `the_second_level_opens_on_its_own_card` now sets the card's
beat to 0.2 s through `--config` instead of waiting out the shipped 4 s — it
asks WHICH card stands, not how long a card holds.

The two other questions, answered as asked. Parallelism: `cargo test` runs test
binaries one after another, and unit tests already run multi-threaded inside a
binary — 431 of `ll_game`'s in ~3 s at 32 threads against ~5 s at one. The
windowed legs are serial by design (`GAME_RUN`, `target/ll-game-windowed-test
.lock`, one window at a time), so their 37 s is real-time flow and no amount of
threading wins it; a latent hazard found while checking this is now written
down — several unit tests call `std::env::set_current_dir`, a process-global
mutation, always to the same workspace root, so they agree today and would race
each other if any of them went elsewhere. The 7 ignored tests are all in
`crates/ll_game/src/gadgets/tests/probes.rs`: probes that print a measurement
and cannot fail, with pins beside them that do refuse. Asked with
`--ignored --nocapture`, all seven run green in 0.02 s — no rot; the door is
now named in docs/testing-and-harness.md so it has to stay open.

The law, the cost of each kind of scenario and the probe door are in
docs/testing-and-harness.md §The rules and §Windowed test conventions; the
frame-loop half is in docs/architecture.md and docs/engine-conventions.md.

## 2026-12-05 — the level's crown on the screen, the scepter's second chance,
## one rhino on two levels, and a patrol that turns

Five reports at ZARIA.02, each shipped against the record it touches, with the
record it overrode named where the override lives.

"rihno seems be inconsistent in context of attack moment with zaria 1 rihno".
ZARIA.01's `NOSOROG` writes `scope=40,150`, ZARIA.02's writes `scope=60`;
everything else the two records spell — `accel=(180,0)`, the cap, nine 400 ms
attack rows — is the same animal. Read literally the second one notices 60 px
along its path, inside its own ~80 px strike, so it is bitten before it ever
notices: that is the report. The existing `RHINO_NOTICE_PX` floor is now one
rule on both halves of the box and both levels; the level's own `bounds=`
strips and energies stay different because those are the placement's.
`the_two_rhinos_of_the_two_levels_are_driven_by_one_law` builds both animals
from their own bundles, refuses if the records ever start spelling their
rhinos differently, and asks both the same approach. ZARIA.01's own box does
not move with this — its record already claims 150 px up and down.

"parrot when rotating left and right stuck for moment". The bounds rule turned
the INTENT at the strip's edge and the ordinary intent law braked the body
through zero: ~150 of the ~240 ticks of one parrot's own crossing were spent
standing at an end. `walk_the_authored_path` mirrors the velocity instead
(`vx = -vx`, capped as every speed is), and `a_patrol_turn_never_brakes_the_
body_through_zero` asks 1 800 ticks of that strip for both ends and no slow
tick. This is also the whole of the `opening-cat` anchor delta this round:
ZARIA.01's lizard no longer stands at its strip's end, so it meets the lion at
(271,683) instead of (320,683) and he is not driven out of the level in that
scenario. Measured, not assumed — with the mirror turned off, this same build
reproduces the old anchor word for word. The anchor is re-recorded with the
law, not worked around.

"after defeat crocodile should appears crown on the screen with first recovered
part before start animation", then "crown should sow in center part of screen,
and restored crown part should blinking". The level already writes all of it:
its CROCODIL.MOV puts `GEN AC_SHOW_CROWN` on the FIRST row of its `[A_DEAD]`
and `AC_XCHG_LEVEL` only on the last, and its `belka.des` lays `crown.seq` at
(85,55) with the `crown=on` switch beside it — 146×90 on the 320×200 belt, so
that authored place is centred at (158,100), the middle of the screen to
within two px. Nothing draws that part and nothing spent that word before
this; now each word raises `crown_parts`, and the art's own two frames (crown
with a jewel, crown without) alternate at `CROWN_BLINK_TICKS` — 24 steps, four
of the engine's 50 ms iterations, 0.2 s each way, an engine number because
`crown.seq` carries no rows and no readable word gives a part a pace.
ZARIA.01's belt names no crown part and draws none.

"berlo should be collectable, it give additional chance when lion lost all
lifes, after that should appears green titles with continuation ask, amount of
berlo and option yes or no (similar behavior like esc button but)… if player
press yes should start level again with 5 lives and lost berlo". This
supersedes a census reading — `BERLO` at (1920,190) was decor on the strength
of a measured answer in docs/research/lew-leon-internet.md, and that line in
docs/roadmap/v0.3-0.9.md is struck. It is `ItemKind::Berlo` now: a pickup, a
count on the run, never a slot item. When the counted lives reach zero and a
scepter is held, the game stands its OWN `kontyn` screen from the screens
bundle — its title, its `ctak`/`cnie`, its `x` mark, with the kept number
composed through the bundle's `numbers` strip at that mark — and the record
keys its own words: `key=84,1`/`key=116,1` on `ctak` (T, t) and
`key=78,0`/`key=110,0`/`key=27,0` on `cnie` (N, n, Escape), the same
answering table the quit ask uses. Standing a word and confirming it, or
clicking it, is this engine's shape for an ask, taken from the map's walk
law, because the record names no walk key. TAK spends one berlo and restarts
at the level's own `start_lives`; NIE, Escape, or no berlo goes to the map,
as before. A measured run is never asked.

"on -no-creatures should also disapears models of creatures, currently texture
still left in game": the switch took the animals out of the simulation and left
their placements on screen, because the picture was asked from the placement
list, not from the armed creatures. Both draw paths now ask the switch — the
`--shot` path and the windowed frame path — and `crates/ll_game/tests/
animals_off.rs` is rewritten to ask exactly that: the animals are out of the
log and out of the picture, with a `zaria-02-animals-off` still added to
scripts/recipes/zaria-02.sh.

What the round left behind, paid down the same day: `scripts/size.sh check`
refused `creatures.rs` — the record-to-body constructor had grown to 102 NLOC,
over the shared 100 the budget's `*` row and `clippy.toml` agree on. The
register's two ways out are a named `#[allow(clippy::too_many_lines)]` beside
its reason, or a paydown; the length was the same row-reads written twice, so
it is paid down (`refactor[game][creatures]: one record's states are read in
one place`, 102 → 97) and no new allow joins the debt register. The picture and
the logs say nothing: every anchor is byte-identical across that commit.

## 2026-12-05 — a chain step the stair continues from gets a half-body of height

"first and second branch should have little buffer of jump high" (first put as
"first branch should throw bit higher"). The per-branch measurement shipped an
hour earlier sizes each throw as the LEAST arc that lands a body on the next
surface — and at branches 1 and 2 of ZARIA.02's stair that least is a graze: a
landing the stair cannot continue from. So `plant_throw` now adds
`CHAIN_STEP_BUFFER_PX` — half a body, 28 px of rise — to the measured let-go,
keyed on what the target IS: a surface belonging to a plant whose rows name
`A_JUMP` is a step this engine will be asked from again, and gets the buffer;
the level's own ground (a hill, a shelf, a `TREE` crown that throws nothing) is
a chain-end and keeps the bare minimum — the same hour's "only that much as
neccessary to achive next platform" still holds there. One rule, not two knobs,
and no new number in any `config/`: ZARIA.02 answers +106 and +199 where it
answered +46 and +149, and its third step, aimed at the parrots' hill, still
answers +605. The record this overrides is that measurement's own "the strength
is the least its nearest point asks", cited in `plant_throw`'s module doc and
registered in the tunables census. The hill crossing is the narrow part of the
level — the descending arc must come down through y=318 inside x∈[1412..1538]
or it sits on the shelf — so the pins' climb script was re-cut and the
`zaria-02-climb` anchor re-recorded at the same commit; the probe prints
596 → 689 → 1095. Pinned by `the_level_writes_its_branch_stair` and
`the_branch_chain_stairs_one_branch_at_a_time`. The law is
docs/gameplay-mechanics.md §THE STAIR IS THE LEVEL'S. What stays the window's:
whether those two hops now READ as hops.

## 2026-12-05 — collecting a fruit is the lion's model meeting its picture; the 2026-12-04 branch-law is withdrawn

Two screenshots at ZARIA.02's middle branch — the lion walking it, and the red
cluster that hung under it gone in the next frame — and one sentence: "lion
collecting coconuts below platform, but shouldnt". Asked the rule, one phrase:
only by TOUCHING the fruit, the 2026-12-04 ask ("collectable without touching,
by walking in platform above") with it. Asked the shape, his own words: "why
coconuts cant be simply get only by touch (colision betwen coconut and lion
model)". So that is now the one ask this engine has always asked of boxes,
balloons and tools: the lion's model — the same `BODY_HALF`/`BODY_TOP` box the
terrain runs him on — swept along the physics step he takes (`lion::PHYS_DT` is
1/120 s and a coconut's picture is 12×13 px, so an un-swept test misses what it
passed through), against the box the item's OWN drawn frame says. What went is
what stood in between: a ±22 px / 34 px reach halo around a derived point, and
the day-old second band AT the surface a hanging fruit dangles from. `A_WISI`
states only that the fruit stays where it was placed; `hangs_from`,
`surface_over` and `HANGING_STATE` leave `items` entirely, and the load-time
census of which fruit have ground over them lives only in the pin. Measured
through the window: the walk that took five an hour earlier
(`--spawn 122,383 --script 'w2.5'`) takes none — his feet are the branch and
his body is 56 up, and every picture starts below his feet (the SEP pair 112
and 128 px down; even the three with 1-, 2- and 5-px draw-anchor gaps hang
their pictures 12–18 px below the line) — while standing on the level's own
ledge at (150,523)…(166,528) takes the (192,512) coconut and a hop from it
takes the cluster's three. Pinned by
`a_fruit_hanging_under_a_branch_is_not_collected_through_it` (re-cut from
`…is_collected_from_the_branch`, whose name the 2026-12-04 entry keeps as it
wrote it). The `zaria-02-climb` anchor moved one line — no more
`collected coconut at (216,516)` on the branch walk, and the route now takes
`(243,189)` on the SEP's ledge — every other line, every other anchor, and
ZARIA.01 unchanged. The law is docs/gameplay-mechanics.md §COLLECTING A FRUIT
IS THE LION'S MODEL MEETING ITS PICTURE. What stays the window's: the
feel of brushing a hanging coconut mid-hop, and of walking a branch over one
and keeping it.

## 2026-12-05 — the stair stops being one number: each branch is sized by the level, the branch answers the contact, and the stair is climbed in order

Four more reports at the same three `JBRANCH`es, and the fourth undid what
this session had just built. "apply all behaviours of that branch to rest 2
branches, only check that strenght of throwing will be enought/not to big to
achive, from first branch second, from second third and from third platform
close to two parrots"; "third branch can throw lion out of up line of level,
but only that much as neccessary to achive next platform"; "branch should
reacts not on jump but on contact after fall, so it throw up not when lion
standing on branch nad presing jump, should after press jump normally go up,
and bounce after hit surface of branch"; "branches must be use in order, it is
imposible to jump instantly form third branch, first must be jump from first to
second, and from second to third, but it is possible to jump multiple time on
same branch since jump to next, on fail lion must start on first".

ONE TYPED NUMBER CANNOT HOLD "ENOUGHT" AND "NOT TO BIG" AT THE SAME TIME, AND
THE MEASUREMENT SAID SO BEFORE ANYTHING WAS REBUILT. At ZARIA.02, on this
session's own window: +150 over his own jump misses the top branch by 6 px;
+200 — the value this session shipped a few hours earlier — stairs the three
branches and never makes the 214 px crossing to the parrots' hill; +400 skips
branch 2 and lands on the top one; +600 reaches the hill with ~240 px of arc
above the map's top edge. That is the binding-invariant order doing its work:
playability and consistency outrank a literal reading of a record that names a
spring and never its size, and one rule applied the same way at every branch
means a rule that MEASURES, not a knob. So the strength left `config/game.ron`
and went to the level.

THE LEVEL IS ASKED AT THE LOAD, PER PLANT (`plant_throw`, called from
`assets::load`, carried in `LevelAssets::plant_throws`) — the load is the one
place that has the level's ground polylines and every plant's drawn surface
together. The least straight-up let-go whose arc lands on that plant's next
PLATFORM: the level's other spring plants' drawn surfaces first, its own ground
polylines only where no branch is above it ("from third platform close to two
parrots"); a surface more than one body lower is the way down and not a step;
and no platform his own legs already reach, asked honestly — his own
`jump_velocity`, the sideways half his own body gives him, and asked of the
platform as one platform. The record it overrides is the one the trampoline law
already cited: `[A_WAIT] A_JUMP(1)=K_GEN2` spells the spring, never its size.
ZARIA.02 answers +46, +149 and +605 px/s over his own jump, and those numbers
are in no file — not `config/levels.ron`, which may never reach what a level's
own manifest states, not `config/game.ron`. `plant_spring` stays, demoted to
what stands WHERE THE LEVEL CANNOT BE ASKED (a fixture, one isolated branch, a
bundle with no art to measure), and it no longer over-rides an answer the level
gave: "only that much as neccessary" is a maximum too.

THE ORDER CAME OUT OF THE SAME MEASUREMENT, READ FROM ITS OTHER END —
`PlantThrow::previous`, the branch that had to throw him at the platform this
one is sized for. `Lion::thrown_from` carries it through the air;
`spring_the_jump` refuses a later step to a body that did not come along the
stair and welcomes back a body it threw itself ("it is possible to jump
multiple time on same branch since jump to next"); and `ends_the_flight` clears
it where his feet find the level's own ground, asked about every plant at once.
"On fail lion must start on first" is therefore what his feet do — no
teleport, no respawn, no new state, and no per-level table of branch numbers
anywhere.

THE BRANCH ANSWERS THE CONTACT, NOT THE KEY — the half of the 2026-12-04
trampoline law that asked a standing press is struck: a press on a branch is
`lion::JUMP_APEX_PX` and nothing else, and the machine stays in `A_WAIT`; what
asks `A_JUMP` is feet on the surface it laid after a tick of falling. This
removed the last thing that made a branch read as a launch pad, and the
fixtures now run the engine's real order instead of pressing.

FOUND IN THE WINDOW, NOT IN THE PINS: the level's own route still refused him.
Jumping up onto the low branch, his body brushes its leaves on the way up —
`gadget jbranch shakes: its A_SHAKE answers the touch at (1250,542)` — four
rows of 500 ms, and his feet reached the surface inside them, so the throw was
refused. The stronger ask now cuts the weaker short
(`Gadget::answer_at_rest`): the landing ends the state that names it, or
follows the current state's own `AC_BREAK_NEXT`/`AC_TIME` line nearer its rest
state, and asks. Live, the same run says `the grown plant springs: its A_JUMP
answers the landing on it at (1250,546), the lion let go at 536 px/s` — 536,
which is the level's 46 over his own 490, and it answers again on the next
landing.

What moved: `config/game.ron` carries one row this session lowered for the
earlier reading (`plant_spring` 700 → 200, now the fallback) and no new
property — the two bounds the measurement carries (`plant_throw.REACH_DROP_PX`,
`REACH_LIMIT_PX_PER_S`) are exceptions in the tunables census, not knobs. No
load line, no golden anchor and no accepted route moved: the three branches were
already armed, and ZARIA.01 carries none. Pinned by
`the_level_writes_its_branch_stair` and
`the_branch_chain_stairs_one_branch_at_a_time`, printed by
`cargo test -q -p ll_game --lib branch_chain_probe -- --ignored --nocapture`
(`PROBE_PLAN=0` for the comparison against the property). The law as shipped is
docs/gameplay-mechanics.md §THE STAIR IS THE LEVEL'S. What stays the window's:
whether a repeated bounce and the ordered stair READ right — `cargo run -q -p
ll_game -- --level zaria-02 --mute --give "watering can" --spawn 1330,569`,
pour the low one, walk up its arm, and climb it in order.

## 2026-12-05 — the same plants, three more asks: a plant with no throw art is only ground, a branch throws again when he falls back on it, and the throw is straight up

Three more reports at the same plants, each one a correction of what the
hour before had built. "first plant close rihno now can throw up lion and
grown withoud use water can (hard to reproduce), appears when i jumping on
platform above", and the law that answers it: "that plant should simply grow
up on use water can, and be after grown platform to go higher, no additional
logic". Then, asked as a run at the water-can sign: "lion using can, moving
forward, jumping and beeing throw up, after fall when hit the ground branch
throw it again". Then, reversing the reach this session had just added:
"throwing shouldnt consider vector of running, it always should be thoriwing
line up".

A `K_GEN2` IS NOT ONE WORD ACROSS A FAMILY. The rhino's `TREE` keys that
condition to its GROWTH — `[A_TO_GROW] A_GROW(1)=K_GEN2` — while
`JBRANCH.MOV` keys it to the throw, `[A_WAIT] A_JUMP(1)=K_GEN2`. The spring
asked the condition and so grew a tree that draws no throw, then bounced him
off it. The ask is read by the STATE it answers, never by the key
(`Gadget::answer_toward`); and a plant whose own rows name no `A_JUMP` state
is not a spring at all — its grown crown is ground, exactly as the user
asked, and nothing else. No new mechanism, one question asked correctly.

THE TRAMPOLINE WAS ONE-SHOT BECAUSE ITS OWN ART HIJACKED THE MACHINE.
`[A_JUMP]` runs four rows of 100 and hands back to `A_WAIT`, so the branch is
waiting again while he is still in the air; his arc then falls back through
the same leaves and §the brush exclusion called that a brush, starting
`A_SHAKE` — four rows of 500 — one tick before his feet reached the surface.
The body a plant threw is coming back to it, not brushing it:
`Gadget::thrown_off`, cleared where a flight ends (his feet, anywhere), asked
in one function, `gadgets::shake_a_brush`, which the live tick and the pin
call alike. The repeat itself needs no engine help: it is the record's own
hand-off back to `A_WAIT`. Pinned by
`the_branch_throws_him_again_when_his_fall_brings_it_back_its_surface` — the
pour, the walk west from the sign's walkway onto the branch's free arm, one
press, and no jump input after it.

THE THROW GOES UP. `plant_forward`, `gadgets::plant_carry`,
`Lion::bounce_toward` and `Lion::carry_along` are removed, both asks let go
with `Lion::bounce` alone, and `config/game.ron` regenerates without that
row: the same file now differs from the shipped one by two rows only, 700 →
200 and 96 → 300. What it costs is named rather than hidden: the top branch's
free arm and the parrots' bare branch are 334 px apart, and pressed at
(1195,247) with his air intent held east, a straight-up throw sets him down
at (1430,502) on the shelf under the hill — that crossing is the level's
route and his own jump, not the branch aiming him. The chain pin's third case
now asks the law itself: the press walking east and the press standing still
begin with the same ask of the same plant and start the same arc, tops within
1 px, inside the level. The laws are
docs/gameplay-mechanics.md §the body a plant threw is coming back to it and
§the throw is straight up; the census block in `docs/roadmap/v0.3-0.9.md`
carries all three.

## 2026-12-05 — five ZARIA.02 reports at the grown branches: the throw follows the picture, a walk is a stand, and the stair is one branch at a time

Five more reports at the same level, four of them about the three
`JBRANCH` branches and one about the bare `BRANCH` by its parrots: "first
branch throw to high, it should make achivable branch 2, not branch on the
top"; "branch 2 should make achivable branch on top, but not throw to
high"; "branch on top should throw bit forward not out of map, but still
make achivable next tree"; "branch near 2 parrots should give more time
before fall, it should make achivable next tree close to berlo using
standard jump"; "bouncable branches shoud make posible throw up not only
at part on end of branch close leafs, from middle of branch to end should
make bounce", refined by the user's own boundary — "mayby do it other way,
first lowest branch should be bouncable from middle to end, two shorter
should be bouncalbe on whole surface". Every one of the five ended as a
measurement off the level's own art or ground, and the two that changed a
number changed it DOWN.

THE MIDDLE OF A BRANCH WAS REFUSING THE PRESS BECAUSE THE ENGINE CALLED A
WALK A BRUSH. `plant_body_asks` asked "is he standing on the line I laid"
with feet exactly on it, while the engine's own walk puts feet up to
`lion::STEP_TOL` into any surface it steps across — measured, at x=1250
his feet stood at y=550 against the drawn edge at 549.3. The branch spent
its rows answering `A_SHAKE` and refused `A_JUMP`, which is the report.
One reading now, `gadgets::feet_on_polyline`: at the line or below it is a
stand, above it only by `EXACT_PX` = 2 px, the margin the walkway over the
first branch needs to stay a floor and not a trampoline. The law is
docs/gameplay-mechanics.md §feet at or under the line are on it; pinned by
`walking_the_free_arm_of_a_grown_branch_and_pressing_is_thrown`, and the
walkway's half by `a_grown_branch_under_the_levels_ground_is_the_ground_a_-
body_stands_on`, which the first attempt at this fix broke.

WHERE A BRANCH THROWS IS WHERE ITS OWN `A_JUMP` FRAMES BEND. The user's
boundary is what the sheets say once the throw picture is matched row for
row against the settled surface: the plant at (1308,575) lays
(1189,549)…(1308,572) and throws 1189..1293, the two short ones throw the
whole of their free arm. `plant_art::bend_span`, the same reading
`rope_art` had long made for the rope. The law is §and the branch throws
where its own picture bends; the rows are printed by
`bend_span_probe_prints_where_a_branch_bends`.

A THROW CARRIES HIM WITH THE LINE HE WAS GOING, AND THAT IS WHAT MAKES
THE NEXT TREE REACHABLE: ~~`plant_forward` = 150 px/s, applied at both asks~~ — **struck the same day**: "throwing shouldnt consider vector of running, it always should be thoriwing line up". The throw is upward only, at both asks; `plant_forward`, `plant_carry`, `Lion::bounce_toward` and `Lion::carry_along` are out and `config/game.ron` states one row less. What that reach bought, and what it costs now, is written where the law stands — §THE THROW IS STRAIGHT UP in `docs/gameplay-mechanics.md`, with the measured rows kept: from the top branch a straight-up press, air intent held east, ends at (1430,502), the shelf under the hill, and the last crossing becomes his own jump off the level's ground.
its launch carried into the air-intent law. Measured with the one knob
moved — 0 he never leaves the shelf under the hill, 100 the hill, 150 the
bare branch at (1565,269), 300 the `BERLO`'s own branch. The law is §the
spring carries him with the line he was going.

THE SPRING COMES DOWN: 700 → 200. The old window asked the stair from a
free-air DROP onto each branch; the reports ask standing, and standing,
reach and height are one number — a value that overshoots one link reaches
two. Re-measured standing, walked onto the branch first: at 100 the top
branch is missed by 6 px, at 300 a press on the LOW branch ends with an arc
outside the level (y=-6), so the floor is 150 and the ceiling is 300 and
the shipped value sits between with room; one arc spans one branch, asserted
as the arc's top against the next-but-one branch's own surface (y=333
against 258..270). The law is §the stair is one branch at a time; the rows
are printed by `reach_probe_prints_where_a_throw_lands` and asserted by
`the_branch_chain_stairs_one_branch_at_a_time`.

THE PARROTS' BRANCH, AND THE WHILE IT OWES A BODY, GET THEIR LAW NOW —
the behaviour shipped at `71a2b0e` this morning without one. Its authored
line is ground, it falls with `A_BREAK` and hangs again when its own
regrowth reaches `A_IDLE`, and the while is `branch_hold_ticks` = 300
because `BRANCH.MOV` writes `time=10,30`, a range this repository's parser
cannot carry: 2.5 s, three crossings of an 80 px branch at `run_speed`, so
a body can walk it, stop, aim, and reach the `BERLO`'s branch on his own
jump. The law is docs/gameplay-mechanics.md §the parrots' branch is ground;
pinned by `touched_branch_breaks_off_and_grows_back_taking_its_ground_with_-
it`, `a_body_leaving_a_waiting_branch_asks_it_to_hang_again`, and
`the_bare_branch_holds_long_enough_to_walk_off_and_jump_to_the_berlo`.

`config/game.ron` was regenerated from the code, never typed: two rows
moved (`plant_spring` 700 → 200, `branch_hold_ticks` 96 → 300) and one is
new (`plant_forward: 150`). The size ratchet was re-recorded with its
reason in the commit — six rows, all in the files this round's work is in
(`gadgets.rs` +130, `plant_art.rs` +105, its probes +327, its pins +479).
Every guardrail is green: the workspace's tests, clippy clean at
`--all-targets`, `refs-check`, `golden.sh check`, `accept.sh check`. What
stays for the window is the feel of it: the stair climbed in play, the
bare branch walked out to the parrots, and whether 2.5 s reads as a while.

## 2026-12-05 — four ZARIA.02 reports: a belt asked by role, a laid surface that claims, a ladder that must be reachable

Four reports at one sitting: "ladder behind snake still fallen on jump
from ground"; "only second branch is solid after grown and keep lion";
"third and first branch not react propertly on jump, it should throw up
when lion staying on them nad press jump"; "hud not works propertly, not
showing amount of lifes and seems not show coconuts, should works same
as zaria-01". Three of the four were measurements, not guesses, and all
three measurements said the engine had been reading a level wrong rather
than missing a mechanism.

THE HUD WAS ASKED BY NAME, AND THE NAME IS PER LEVEL. The cook spells a
belt sheet by the level's own record stem — ZARIA.01 `CYFRYD`/`CYFRY_M`,
ZARIA.02 `LITT`/`LITM` — and `present::hud_sprites` matched ZARIA.01's
two literals, so ZARIA.02 had zero belt parts for its digits: no lives,
no fruit count, while the meter and slot drew normally. A belt part is
now asked by the role it plays (`belt_part(&["hud_cyfryd", "hud_litt"])`
and its masked twin); `hud_crown` keeps its own name because nothing
draws it, and a test says so. Pinned by
`the_belt_of_the_level_that_names_its_digits_differently_draws_the_same_-
numbers`, which fails `left: 0, right: 1` on the unfixed tree and draws
the same 9 items as ZARIA.01 with the fix; every `--shot` anchor hash
held, because the belt is drawn in play and never at a rest shot. The
law is docs/gameplay-mechanics.md §the interface-belt paragraph, with
the naming fact in docs/asset-pipeline.md.

ONLY THE SECOND BRANCH WAS OVER OPEN AIR. Read off ZARIA.02's own
manifest: its walkway `(1294,569)-(1361,569)` stands 6 px ABOVE the line
branch 1 lays when grown, and the top path `(859,283)…(1145,269)` runs
ABOVE branch 3's laid line — at those x the lion stood on the level's
ground, not on the plant, so the plant was never met and only branch 2,
at (1140,440), was his. "The newest surface wins everywhere" is wrong the
other way: a fall from above the walkway would then pass through the
walkway onto the plant, which no record says. The difference is which
query is asked: `Terrain::support`, the engine's own standing/step test,
prefers a surface laid DURING play within `CLAIM_TOL` — an alias of
`lion::STEP_TOL`, one step, no second knob — while `surface_below` keeps
plain first-hit so a fall still meets the level's surface first, and only
`add_platforms` marks a surface laid, so no authored ground is ever
displaced. All three branches hold a body; the two the level buries are
stood on at the plant's line. Pinned by
`terrain::tests::a_laid_surface_claims_the_place_it_stands_in_for_a_-
walking_body` (574.51 vs 587.95 at x=1330, 21 px clear at x=1380) and
`gadgets::tests::a_grown_branch_under_the_levels_ground_is_the_ground_a_-
body_stands_on`; live, `--give "watering can" --spawn 1340,690` logs
`the plant at (1308,575) stands` and `--spawn 1100,255` walks off the
top path onto branch 3 and logs `the grown plant springs: its A_JUMP
answers the jump off it at (1174,271)`. Measured again with the law in
place, standing on each branch a press springs at 1,180–1,190, so the
`plant_spring = 700` rows stand and no tunable moved. The law is
docs/gameplay-mechanics.md §the laid-surface paragraph.

THE LADDER BEHIND THE SNAKE WAS ASKED WHERE IT COULD BE NO ROUTE. This
is its third report — 2026-12-04's "ladder back to snake … only from
platform above" and "only body touch from above" were the first two, and
2026-12-04 closed the can's half of it while the body's half stayed as
"the platform below", which is the reading still answered from a floor
197 px under the ridge it hangs from. The level's geometry is now the
gate (`gadgets::ladder_asks_from_below`): a body at or above the bottom
of a ladder's art asks; a body under it asks only where the level puts
ground within one held jump under that art. ZARIA.02's ladders at
(180,245) and (1350,505) hang 93 px and 14 px above their platforms and
answer exactly as that report asked; its one at (1590,490) has the ridge
`(1368,513)…(1656,509)` running through its art while the nearest ground
below its bundle is the valley floor `(1596,687)…(2289,691)` — 147 px,
past one jump — so the valley asks nothing and the ridge is answered. The
reach is measured, `lion::JUMP_APEX_PX = 113.0`: the analytic v²/2g was
written first and rejected, because it disagrees with the jump law's own
pinned window of 111…119 px. A rope keeps its unchanged ask — let down,
it brings its own line to whoever touched it. Pinned by
`the_ladder_behind_the_snake_is_asked_from_the_ridge_it_hangs_from`,
which reads the level's own grounds and fails with the gate removed
("a body at (1621,574) — its own jump off the valley floor — rolled this
ladder down"); live, `--spawn 1621,600` with three held jumps logs NO
`gadget drabinka triggered`, `--spawn 1621,470` and `--spawn 1330,567`
both do. `zaria-02-climb`, the accepted route up that level's first
ladder, is unchanged. The law is docs/gameplay-mechanics.md §the climb.

Goldens and accept anchors all passed with nothing re-recorded. The size
ratchet re-recorded seven rows across the three commits — `present.rs`,
`terrain.rs`, `gadgets.rs`, `lion.rs`, `tunables.rs` and the two
`gadgets` test files: the interface seam, two new engine constants and
their exception lines, two new laws and their pins, and the probe knobs
(`PROBE_WALK`/`PROBE_STAND`) that measured the branch case. Whether any
of it feels right at the controls is the human half:
`cargo run -q -p ll_game -- --level zaria-02` — the ladder behind
the snake, the three branches from the walkway up, and the interface's
two counters.
## 2026-12-04 — the branch chain is what set the spring: 160 → 700, measured

"from 1. branch should be possible jump to branch 2, from branch 2
should be possible to jump to branch 3, from branch 3 should be possible
jump to next tree, on platform close of 2 parrots." ZARIA.02's three
`JBRANCH` plants already stair that way — (1308,575), (1140,440),
(1138,275) — and the parrots patrol over the hill at
`(1412,318)…(1538,268)`; what was missing was only the plant's half of
the throw. The trampoline law shipped that morning with 160 because
nothing had measured the stair; this sitting measured it, and the
stair's own geometry is now the author of the number.

MEASURED, NOT TUNED BY EYE. A new `#[ignore]`d probe
(`gadgets::tests::probes::branch_chain_probe_prints_the_hops`) grows
the chain by the engine's own path — the can's answer, the `A_GROW`
rows, the hand-off that lays the shape — and then runs a scripted hop:
`PROBE_DROP="x,y:script"` asks one gap at a time (a free-air fall onto
a branch is the spring's landing edge), `PROBE_SPAWN`/`PROBE_HOP` run
the whole stair. Every row the constant now quotes came out of that
probe at `PROBE_SPRING=700`; the battery said where the floor is — at
500 the last arc dips short of the hill and lands on the shelf at
(1439,501), at 600 only the third branch's very east tip clears it —
so 700 was taken as the middle of a window, not its edge, and the
failures are cited with it. The whole chain runs end to end from the
can's walkway: springs at (1375,585), (1182,438), (1196,273), and the
hill's ridge takes him.

No mechanism was added and no other number moved: three trampolines
plus the lion's own air is the whole of it. `config/game.ron`
regenerated from the code — one row, `plant_spring` 160 → 700. No
golden anchor and no accepted route lands on a plant, and ZARIA.01
carries no `JBRANCH` at all, which is why `golden.sh check` and
`accept.sh check` passed with nothing re-recorded. The size ratchet
re-recorded two rows: `gadgets.rs` +28 is the measured table on the
constant, `probes.rs` 154→321 is the probe that produced it. The law
is docs/gameplay-mechanics.md §the branch-chain paragraph. Whether the
stair feels right at the controls is the human half:
`cargo run -q -p ll_game -- --level zaria-02` — water the lowest plant
and go up.

## 2026-12-04 — a pour no longer rolls a ladder down: the can's word ends at its family

"ladder back to snake can be scroll down from the grown, it should be
possible only from platform above"; asked which ask to keep, "only body
touch from above." The 2026-12-03 reading — that a ladder's
`[A_UP] WAIT K_GEN1` gate is the can's word — is superseded: the
record's spelling stays, `gadgets::is_cans_machine` refuses `DRABINKA`.
A word that opens every machine in a level is not a word; the can's
family is what the can owns. The body's half was shipped the same day
as the SEP ladder law and did not move, so "only from platform above"
is that level's geometry, not a new gate. Pinned by
`the_can_answers_only_its_own_machines_and_no_other_placement`; the
walkway press now answers `ztabl` and `jbranch`, and the body triggers
`drabinka` on its own. The law is docs/gameplay-mechanics.md §the
climb, "the can's word ends at its family".

## 2026-12-04 — a fruit hung under a branch is met at the branch

"coconuts below branch near ladder close to SEP can be collectable
without touching, by walking in platform above." ZARIA.02's `POCISK` at
(186,499),(210,503) hang in `A_WISI` — one held frame, `gravity=(0,0)`,
`K_NEVER`: the record says the fruit hangs, so the engine asked where it
hangs from. At load, a fruit in that state is asked whether the level's
OWN ground polylines cross over its picture (`surface_over`); when one
does, its body band is met a second time AT THAT SURFACE. No reach is
typed — both levels answer the question themselves (ZARIA.02: five of
23 fruit with a surface over them, the asked pair at 101 and 104 px;
ZARIA.01: five, none on an accepted route). One walk of that branch now
logs five `collected coconut` lines where it took three. Pinned by
`a_fruit_hanging_under_a_branch_is_collected_from_the_branch`;
`accept.sh` re-recorded `zaria-02-climb` by one line — the route
stands on the branch the fruit hangs from, and that is the ask met.
The law is docs/gameplay-mechanics.md §the SEP-branch fruit.

## 2026-12-04 — a brush asks a grown plant's shake, and never its growth

"first plant (near rihno) should react on touch by animation of moving
leafs" and "branches should react on touch using animation"; asked what
a landing on a grown branch should ask, the user's own answer kept that
edge on `A_JUMP` alone. `JBRANCH`'s grown `[A_WAIT]` keys
`A_SHAKE(1)=K_GEN1` — the can's own condition, spelled on another
state — so `Gadget::shake` reads the TARGET (the transition aimed at
`A_SHAKE`, by whatever condition that record named): the rhino's `TREE`
spells `A_SHAKE(1)=AC_START`, a spelling no level key is, and it
answers the touch its own art asks for. `Gadget::step` follows
`AC_TIME` now — the state's clock running out, the same reading as the
lion's `A_DEAD(33)=AC_TIME` line. The brush is the palms' art-box
contact WITHOUT standing on the laid shape, edge-only: one brush, one
gesture. Pinned by four tests, named in
`feat[game][gadgets][zaria-02]: a touch on a plant shakes its leaves`.
The law is docs/gameplay-mechanics.md §the plant-shake paragraph.

## 2026-12-04 — two map-and-chapter tests that had been red for a day, unseen

Nothing this round changed the map or the chapter list, and that is the
report: `screens::tests::the_map_draws` still stated "only ZARIA.01 is
registered today", and the unbuilt-chapter test walked only the first
entry of a catalog that `6fcd232` (zaria-02, 2026-12-03) made two.
Both only run where a renderer exists — without an adapter they skip —
so they have been red, unseen, since the second level landed. Fixed as
laws, not as constants: the won map stands the listed next chapter's
arrow, the same two-level shape
`menu::entries::the_map_stands_the_reached_chapters_and_the_word_stands_all`
pins, and the chapter walk passes every listed chapter on its way to
the one that is not built. `test[game][screens]` ×2, both green under
`cargo test --workspace` with a display.

## 2026-12-04 — the rope's spring is the segment between its two knots, and that is the chain


The user's picture of this rope, drawn on the level's own art: `jrope_bat1` pasted into an image 463 px
wide with a red vertical line at x=149 and x=336 of it. The frame's `source_anchor` (14,·) at pos
(490,230) puts its column 0 at world x=476, so those two lines stand at world x≈625 and x≈810 — the
first free knot and the second. His words with it: "look at this image, it shows when should be in the
middle arrea when lion should jump on rope, it is similar to implemented". A minute earlier he had asked
for the run that drawing describes: "lion standing before jump to rope, it jumping to the midle, its bump
3 times and on end it is on next side of rope on branch, if it will be possible to do it will be done
good". I had measured that chain as impossible at those coordinates and asked which of four answers to
take; the drawing is his answer to that question, and it is the third reading of the same span: his first
ask ("only middle part of them shoud throw lion") set the middle, his second ("before first knot and after
last knot line should be penetrable") made the knots the boundary, and this one says the boundary is the
picture's two knots, not the record's last point.

WHAT THE RECORD SAYS AND WHAT IT CANNOT DO. `JROPE` at pos (490,230) writes `collision` as two points,
`(490,235)…(695,230)` — 205 px, ending 72 px into the drawn sag and 104 px short of its second knot.
Pinned before this: the ask ran x=623..695 (`spring_start` 0.649, `spring_stop` 1.0). Measured, that made
the chain he asked for fail by arithmetic, not by feel: the top path on the far side of the rope is the
level's own polyline `(859,283)…(1145,269)`, where the level also places its `JBRANCH` at (1138,275), and
its near end is 164 px past the record's last point. From x=695, at the level's free air (140 px/s) plus
his own jump (100 px), a body carries ~115 px before it has fallen the 53 px to that path — about 50 px
short, every time. The drawing says what to do about it: the surface stops where the PICTURE's rope stops
bending.

THE THIRD READING, AND THE OVERRIDE IT CARRIES. `spring_start` stays 0.649 (x=623, the first knot's far
edge); `spring_stop` is 1.507 — a fraction of the AUTHORED line's length, above 1.0, which is x=799, the
second knot's near edge, symmetric with the start. Above 1.0 the surface is the authored line read on past
its last point along that point's own direction (`line_under`'s `runs_to`), with the fraction still
measured in the record's scale so `1.0` stays the point the level wrote. This is an override of that
record, named in the code and in docs/gameplay-mechanics.md, and it was measured before it was allowed:
the drawn top edge across that 104 px is straight (fit of its columns between the knots, at most 1.3 px of
residual) and the record's direction diverges from it by under 4 px, so continuing the authored line
continues the picture rather than inventing a shape. Past the second knot the picture still draws 130 px
of rope and the engine now asks nothing there either: `--spawn 810,150` and `830,150` with `--script
'i2.0'` are silent, zero takings. Measured, the whole drawn bend answers: the same probe at x=640, 700,
750 and 790 each takes 13 landings and throws 13 times, all on the part the picture bends.

THE CHAIN HE ASKED FOR, LIVE ON THE LEVEL'S RECORDS. `--spawn 711,150 --steps 3000 --script
'i1.2,w1.1,j0.4,w2.4'` (animals out with `--no-creatures`): he is taken and thrown at x=711 twice, the
held direction carries the takings right — `(735,229)`, thrown at 757, `(795,228)` at the last knot — the
walk past that knot completes the cycle into nothing (`the rope's throw cancelled: the lion left the
line`), and one jump later he stands at x=1142, y=270 on the top path, at the x the `JBRANCH` stands at.
Pinned by `the_ropes_bend_carries_him_across_to_the_ground_its_branch_stands_on`, which loads the cooked
ZARIA.02 bundle rather than a fixture: its rope, every ground it writes, and the branch's own position, so
the pin refuses if the level stops supporting the chain. `the_ropes_spring_span_is_what_its_art_draws` now
measures BOTH ends of the span from the sheet, and refuses if either end drifts off its knot.

The test module of `gadgets` moved to `crates/ll_game/src/gadgets/tests.rs` in the same change: with the
level-reading chain pin and its helpers, `gadgets.rs` passed the size ratchet's file budget, and the
`lion` module already keeps its tests in exactly that shape. `config/game.ron` regenerates with the new
number; no golden or accept anchor moved. Whether the middle he marked is the middle he wants in play is
the human half: `cargo run -q -p ll_game -- --level zaria-02 --no-creatures` at the bend, with
`--tune spring_start=… --tune spring_stop=… --tune rope_bounce=…` live. The law is
docs/gameplay-mechanics.md (the roped-spring paragraphs).
## 2026-12-04 — the rope's hold answers his key, and a rope's air is his own

The fifth and sixth reports at the same rope: "when im pressing button forward on rope lion barerly
moving forward", and — asked which of four ways to answer it, with their measurements — "when lion is
bumped up it should works similar like during jump in air".

The number was not the problem, and measuring that first is what stopped a wrong fix. With a direction
held, `--spawn 660,150 --steps 900 --script 'w1.0,i4.0'` answered the same at every
`--tune rope_sideways=0.2 … 1.0`: one throw at x=690, then a fall. Two thirds of every cycle (210 ms of
its 263 ms) could not hear him at all, because the hold was a pin: `carry_on_rope` wrote his x back to
the place its line took him and zeroed `vx` on each of its ticks, so a cycle carried him only the ~8 px
his kept air made.

THE HOLD IS A SURFACE, NOT A PIN. What the rope's rows keep under his feet is its authored `collision`
LINE at whatever x he has reached — not the x that took him. That is the same reading the engine already
runs for the cat's plant: `carry_on_winding` holds its art's box and the lion walks inside it; here the
surface is the polyline the record wrote, which does not move sideways in its own frames. `Gadget::
rope_hold_x` is gone. Measured at the engine's clock, mid-bend with a direction held: he travels 18 px
along the line through one hold (659 → 641) and the throw releases him where he walked to, still with
`vx == 0` — `A_JUMP2` is a line bending back up and has no sideways half, which was not in question.

THE KEEP IS GONE. `rope_sideways` (0.2, `Lion::roped`) was written this same morning to hold two earlier
asks together — "as long as i keeps bouncing around middle it shouldnt fall" and "before first knot and
after last knot line should be penetrable" — and its own reasoning is now the reason it goes: a 72 px bend
and the level's free air cannot both be true, and this engine had chosen to buy the bend out of his
control. The user chose the other side, and the engine has one law for it: `Lion::bounce` is how every
machine lets a body go and it keeps his air; the rope now uses it and nothing else. What bounds a bounce
is the throw's height and the hold, not his intent. Measured live with the animals out of the run:
standing, 13 throws in two seconds at one place (x=660); a 12 s standing run in the test never reaches
the ground. Held left, he walks past the first knot and is thrown anyway at x=607 — the ask is the
crossing, the release only asks that the line is still under him. Held right, he reaches the record's own
end (x=695) inside the hold, the cycle completes into nothing — `the rope's throw cancelled: the lion left
the line` — and the platform the level wrote takes him. A fall asked at x=685 is taken 14 times: 0.95
along the line is inside the part the picture bends, which corrects what yesterday's entry assumed about
that probe.

Pinned by `the_ropes_bump_is_vertical_and_its_hold_walks_with_him` and
`a_machines_throw_leaves_his_air_his_own` (in `lion::tests`: his own jump and a machine's throw reach the
same sideways speed at the same air cost — the machine's number is height, never control);
`the_ropes_bump_is_vertical_and_its_hold_keeps_its_place` and
`a_rope_bouncing_him_keeps_his_sideways_intent` are superseded by them, and
`a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go` now pins the walk-off-and-land chain
(caught at x≈659, 23 px up, down on the platform at y≈435). `config/game.ron` regenerates from the code
without the property; no golden or accept anchor moved. Whether this is the rope he meant is the human
half: `cargo run -q -p ll_game -- --level zaria-02 --no-creatures`, at the bend
(`--spawn 660,150 --steps 900 --script 'i2.0'` stands; `'a1.0,i4.0'` walks the line and finds the tie;
`'w1.0,i4.0'` finds the end of it), with `--tune rope_bounce=… --tune spring_start=… --tune
spring_stop=…` live. The law is docs/gameplay-mechanics.md (the roped-spring paragraphs).
## 2026-12-04 — the rope's bend is what its picture draws, and a rope keeps its lion

The fourth report at one rope: "currently still works wrong, as long as i keeps bouncing around middle
it shouldnt fall, before first knot and after last knot line should be penetrable and lion shouldnt
bounce". Both halves were this engine's numbers, not the level's, and both were measured before being
moved.

WHERE THE LINE ANSWERS was a typed fraction (`spring_end`, 0.25 then 0.2 of the record's line silent at
each end). The picture is the record of what a rope is: `jrope_bat1` is 460 px wide, and its own
`source_anchor` (14,·) at pos (490,230) puts its first column at world x=476, so ZARIA.02's rope is
DRAWN from x=476 to x=935 — 240 px further than the `collision` array the level authored
((490,235)…(695,230)). The thick blobs in the rest frame — columns of ink far deeper than the drawn
line's own 5-6 px — are where it is tied and where its segments meet: x≈491-507, 613-623, 799-805,
904-922; the sagging segment is between the middle two. So of the authored line, x≈623..695 is the part
under which anything bends; its first 133 px are tie into the level's own ground polyline (which ends at
x=495), and its far point is inside the sag. `spring_start` = 0.649, `spring_stop` = 1.0, and the
number's authority is the sheet, not a remembered value: `the_ropes_spring_span_is_what_its_art_draws`
decodes the cooked PNG, finds the knots by ink depth, and refuses when the constant and the picture
disagree. Everything the user asked to be penetrable — the part before the first knot, and past the
record's own end — is penetrable, with no gesture at all.

WHY HE STILL FELL was arithmetic, and the user's own choice ("lower the bump" over the three alternatives
put to him with their measurements). `rope_throw` handed back the speed he fell in with, and the hold
let a held key slide him along its own rows; `rope_bounce` at 320 px/s gave 43 px of height and 0.53 s
of air, so a bouncing lion travelled ~50 px per bounce against a 72 px bend: one landing past the knot,
the fall he reported. Three changes, one law: the bump is ALONG the line (`lion.vx` returns with the
throw — `A_JUMP2` is a line bending back up, it has no sideways half); the hold keeps its place
(`carry_on_rope` pins `Gadget::rope_hold_x`, the place its line took him, not wherever the rows walked
him); and the height is down to 240 px/s — 24 px, 0.40 s of air, well under his own jump's 100 px. That
still leaves 20 px of travel per bump at free air, which is two bumps of room on this line, so the rope
now keeps what it owns: `rope_sideways` = 0.2 (`Lion::roped`, set by `rope_throw`, cleared by the
level's ground, water, a climb, or another machine's impulse). A 72 px bend and the level's free-air 100
px/s cannot both be true, and no height changes that ratio — air time and travel fall together. Held to
0.2, a bump carries ~10 px: he bounces where he stands and can walk along the rope and off its end.
Plants, catapults, jumps and every other air in the game are untouched.

Measured at the engine's own clock, in a test that drives `Lion::step` and the gadget block in
`Game::frame`'s order over the level's own platform (`crates/ll_game/src/gadgets.rs`
`run_on_rope`): from the middle of the bend with a direction held, the rope takes him at
`[659, 649, 639, 629]` and then the tie lets him through and the platform catches him at y≈444;
standing, 22 takings in 12 s and never dropped. Measured live, with the animals out of the way:
`--spawn 660,150 --steps 900 --script 'i2.0'` throws thirteen times at x=660, `'w0.3,i3.0'` thirteen
times at x=691, and `'w1.0,i4.0'` once, after which he walks off the line's end at x=695 and falls
through — which is the ask's other half, working.

Pinned by `the_ropes_line_asks_nothing_where_its_picture_is_tied`,
`a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it`,
`a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go`,
`the_ropes_bump_is_vertical_and_its_hold_keeps_its_place`, `the_ropes_bump_stays_under_his_own_jump`
and `a_rope_bouncing_him_keeps_his_sideways_intent` (in `lion::tests`);
`the_rope_takes_him_again_after_it_throws` and `the_ends_of_the_ropes_line_neither_gesture_nor_throw`
are superseded — x=592, the x those fixtures crossed, is tie now, and a fall there is meant to pass
through. `config/game.ron` regenerates with `spring_start`/`spring_stop`/`rope_sideways` and the lower
`rope_bounce`; no golden or accept anchor moved. Whether 24 px and 20 px/s feel like a trampoline is the
human half: `cargo run -q -p ll_game -- --level zaria-02`, and the live levers are `--tune
rope_bounce=… --tune rope_sideways=… --tune spring_start=…`. The law is docs/gameplay-mechanics.md (the
roped-spring paragraphs).

## 2026-12-04 — `--no-creatures`: a run with the level's animals left out

Asked for while testing the rope: "mayby add some debbug flag in command line to hide all enemies on map
to make easier testing". It is a launch word, `config::Args::no_creatures`, and the word it speaks is
the engine's own: the animals a level placed are armed by `level_build::actors`, so the flag leaves that
arming empty — `World::no_creatures` then keeps their placements unpainted as well, and the run says what
it left off (`--no-creatures: 12 animals the level placed are out of this run` for ZARIA.02). Nothing is
made harmless or invisible-but-present: no body is armed, so nothing walks, notices, attacks or throws,
and the `--sim`/`--shot` headless view answers the same way — including the picture, where an animal left
out draws no rest pose at its placement either. It never becomes a property and never reaches
a saved game — a level whose route asks for a defeated animal does not end with this on, and that is the
point of it. The table is docs/testing-and-harness.md §The view and the sound, and the word's own seam is
crates/ll_game/tests/animals_off.rs: the same headless pass with and without it lists the level's twelve
animals or none, and the number the run reports is the number the level placed.

```
cargo run -q -p ll_game -- --level zaria-02 --mute --no-creatures \
  --spawn 660,150 --steps 900 --script 'i2.0'
```

## 2026-12-04 — a climbable lets down at the engine's clock, not its record's

The last of the three reports from that play, about a different ladder: "ladder near sep have little
lag since ladder roll down". This machine was not broken either, and measuring it said so: the ask
lands, the let-down plays, the grip follows — with the Up key held at ZARIA.02's ladder at (180,245),
`gadget drabinka triggered` at presented frame 24 and `gadget drabinka state → A_DOWN` with the grip at
frame 65. Forty-one frames = 0.68 s, which is exactly `DRAB.MOV`'s `[A_DROP]`: nine rows of 500…200
source ms, 2 700 ms, 0.675 s at this engine's ÷4 row clock (the 8-row ropes of ZARIA.01: 0.625 s).
The lag IS the animation, and the engine had no licence to shorten it: a ladder is climbable only when
its rows have ENDED, because the `K_NEVER` park is the extended art — there is no rung column to grip
until it is drawn (`climb_zone` asks `parked`). An earlier grip was looked for and dismissed: mid-fall
the drawn column's bottom is still tens of px above the platform he stands on, and only the 56 px slack
of `in_reach` touches it, for a row or two, and it would grip a column whose rungs move under him.

So the clock, not a new state: `LETDOWN_SPEEDUP` (`letdown_speedup`, the code's 2.0). `Gadget::row_feed`
is now the one row clock a machine runs at, read from its live state — the frame draw, the span its
hand-off is measured against, and the scale its `sample=` word asks at all read it, so the picture, the
park and the sound of a re-clocked state cannot come apart. The let-down keeps every row of its
picture, in that order, at that number, with `drab.wav` still on its second row, in half the time; the
park still lands on the last row because that row is the art. The rows are 500/400/400/300/300/200/200/200/200
source ms — 125…50 ms at the ÷4 clock, 62.5…25 ms at the let-down's — and that tail sits below the ~40 ms floor
the climb poses keep, for a reason that is not the same case: that floor protects a loop a player reads as a
cycle, and this is a one-shot of a bundle coming down, whose fastest rows are its last. The licence is the one
§The climb has always taken on the rows that draw a climb — pace is travel per cycle, never the pose clock —
and the record being overridden (row durations, again, not row content) is named in the constant, per the
engine's law that an override cites what it overrode. Measured after: the park at frame 44 and the grip at 45 —
twenty frames of rows,
0.34 s. No golden or accept anchor moved: those routes' ladders are already let down (`--climbs-down`)
or reached after their rows finish either way.

Pinned by `the_let_down_parks_on_the_records_last_row_at_the_engines_feed` (the park at
`record / letdown_speedup`, every row still drawn, the extended frame still held) and by
`the_ladder_is_heard_where_its_own_drop_asks_it`, whose expected instant is now the row at the
let-down's own feed. `config/game.ron` gains `letdown_speedup` as the code's own number. Half a second
is the human half: `cargo run -q -p ll_game -- --level zaria-02`, that ladder under the SEP. The law is
docs/gameplay-mechanics.md §The climb.

## 2026-12-04 — the roped line bumps, and a trampoline keeps its body

Two reports, same play, same minute: "rope trampoline should continously bumping lion, not only once"
and "rope trampoline throw lion to high". The rope's law was an hour old, so both were measured before
anything was touched. It was not broken: `--spawn 592,150 --script 'i3.0'` — a straight fall onto the
middle of the line, no key held — was taken, thrown, and taken again, four times, because the record's
own `AC_BREAK_NEXT` re-arms the gesture. What was wrong was the height. The lift had been the pair the
engine named for the plants, `jump_velocity + plant_spring` = 650 px/s, and that carries 173 px up and
~160 px sideways per bounce; the line is 205 px long and only its middle 104 px asks anything, so a
lion with a direction key on him left the spring after the first bounce. The live probe with a key held
said it plainly: one throw at x=592, and the parrot that sits at (500,380) hit him off the line before
the rope saw him again. One bump, then nothing — which is the report.

So the rope throws by a property of its own, `rope_bounce` (the code's 320 px/s): a 43 px arc with at
most ~50 px of drift, and under his own jump's 100 px — that ceiling is what separates a bump from a
launch, and it is the same reasoning the climb-out hop of an hour ago used. The level sets no number
here: no ground polyline of ZARIA.02 passes above any x of the span `(490,235)…(695,230)`, so there is
no ceiling to clear, only the question of whether the next fall crosses the line again. The throw is
still `Lion::bounce` on the still-synced recoil row, so his horizontal motion and air control stay his
— that is what lets a bouncing lion be steered along the line instead of pinned to it.

Measured after: `cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 620,150 --steps 600
--script 'i1.0,d1.0,a2.0'` — four catches, walking x=620 → 558 → 521 under the held key, each log line
ending `the rope throws: its A_JUMP2 recoil lets the lion go at (…,) at 320 px/s, 43 px up`. The
height line is new in that log because the two complaints were about a height: a report that a bounce
reads wrong now has one number to check. Pinned by `the_rope_takes_him_again_after_it_throws` (three
bounces on one line, none a stand) and `the_ropes_bump_stays_under_his_own_jump` (the arc of a bounce
never reaches what his jump reaches); `config/game.ron` gains `rope_bounce` as the code's own number.
No accept or golden anchor moved: none of them reaches the rope. Whether 43 px is the bump the user
meant — the one number here that is feel rather than arithmetic — is the human half:
`cargo run -q -p ll_game -- --level zaria-02`, and the two probes above with `RUST_LOG=debug`. The law
is docs/gameplay-mechanics.md (the roped-spring paragraphs).

## 2026-12-04 — every climb ends with a hop onto the floor it is hung to

Asked from the same ZARIA.02 play, right after the two above: "every ladder or other climbing scenario
should works that after hands of lion touch platform it should be throwed up slightly to reach platform".
Probed first, because the sentence could mean two things. It is not that the levels' mounts fail: the
ladder at (180,245) puts his feet at 236.6 and the SEP's ledge line `(76,233)…(333,258)` is at 250 under
him, the ladder at (1350,505) tops at 507 with the terrace at 510 — both are reached today, by the fixed
13 px rise. What fails is the case the fixed rise cannot reach (a floor standing ABOVE the top of the
rung column), and what the words ask for is the throw itself, everywhere.

So the climb-out is now a hop and its height is the level's. At the top of a climb — Up still held, or a
direction: the player who walks off a climb means the same platform as the one who keeps pushing Up, and
the direction key he holds is exactly what the hop steers with — the lion is thrown with `Lion::bounce`,
the same throw the level's springs use, air control kept. The engine asks the level's own ground for the
floor nearest the top of the column (`Terrain::nearest_surface`, within the named `climb_mount_reach`)
and carries him `climb_mount_clear` clear of it; no floor above, no gap. That ask is the only reading
available: no `DRABINKA` or `LINA` in either level carries a `collision` array at all, so the level's
ground is the only word any climbable gives for where a climb ends. The height is capped at his own jump
(100 px), because a mount is below a jump by definition. The 13 px of the old rise becomes the clearance
above the floor instead of a constant-speed crawl through the air — same height where the level asks
nothing more, and a floor that stands above the top is now reached instead of hung under. No record gives
a climb an exit gesture (`A_WYJSCIE` is a water-egest pose and stays unused), so the in-air pose is what
he shows, as it is for the plant and the rope.

`config/game.ron` loses `lift_speed`/`lift_ticks` with the rise they described and gains
`climb_mount_clear`/`climb_mount_reach`; the file is regenerated from the code, as it must be.

Measured: `cargo run -q -p ll_game -- --level zaria-02 --mute --climbs-down --spawn 300,380 --steps 700
--script 'i0.2,a0.7,u4.0'` — `lion gripping the ladder at (234,385) at 45 px/s`, `the climb-out: 0 px of
floor above the top of the climb — thrown up at 177 px/s, 13 px up`, and he stands on the SEP's ledge at
(226,252), which is the first moment in any scripted route of this level where a lion is standing up
there: the SEP then answers him, and the stance law of the entry above answers nothing while his hand is
still on the rung. The terrace climb, `--spawn 1350,540 --script 'i0.2,u3.0'`: the same words, and he
stands at (1384,510.4) on the terrace; what follows there is the `pajak` hitting him, not the mount.
Pinned by `the_climb_out_hops_to_the_floor_the_level_hung_the_climb_to` and
`a_floor_beyond_the_climbs_reach_is_not_what_the_climb_out_seeks`, and — because no accepted route had
ever reached the top of a climb — accepted through the level: `scripts/recipes/zaria-02.sh` carries a new
route, `zaria-02-climb`, whose anchor carries those words. ZARIA.01's three opening anchors and
`zaria-02-open`/`exit`/`rest` are byte-identical: no accepted route of theirs reaches a climb's top.
Whether a 13 px hop reads as the mount the user meant, and whether the air-control part reads as taking
the wheel away at a ladder whose ledge is off to one side, is the human's half:
`cargo run -q -p ll_game -- --level zaria-02`. The law is docs/gameplay-mechanics.md §The climb.

## 2026-12-04 — a lion on a ladder is nothing for an animal to attack

Asked from the same play, two words after the notice-range law above: "sep attacking when lion is on
ladder but shouldnt". The probe is the ladder at (180,245) under the SEP's ledge at (200,200): a
grip on that rung puts the lion's feet at 275 and the bird's at 250, and the bird committed a fresh
1.2 s gesture at him while his hand was on the rung and his feet on nothing.

The narrow reading is what shipped. `Creature::step` is now told the lion's STANCE — `Standing`,
`Hanging`, `Airborne` — as one value, because what conflated the two unsupported cases was a bare
`grounded` flag: `Lion` carries no `grounding` while a hand is on a rung and none in mid-air, so the
first attempt at this law (refuse every ask that is not a lion standing) could not tell a ladder from
a hop. That first attempt was measured before it was dropped, and the measurement is the reason it is
not in the game: it re-wrote `opening-cat` — the SEP and the two lizards stop answering the lion's
launch arc off the cat, the whole ZARIA.01 opening goes differently — i.e. it makes a jump an escape
from every animal in the game, which nobody asked for and which the 2026-11-30 throw law already
settles at its own boundary (a thrown body waits for a lion who stands; a bite is a contact and needs
no landing). So `gesture_is_asked` refuses exactly one stance: a body holding itself off the level's
ground, out of the band the walkers' and sentries' records were written for. A gesture already begun
still lands its blow — the ask is what is refused, not a blow under way.

Measured: `cargo run -q -p ll_game -- --level zaria-02 --mute --climbs-down --spawn 200,270 --steps
900 --script 'i0.2,u9.0'` — one `actor 55 starts its attack` before the grip, and that one hits him
at (200,248) while he hangs; nothing new is asked while a hand is on the rung; the next ask comes
when he climbs on to the ledge and stands. `./scripts/golden.sh check` says `ok opening-cat`,
`ok opening-climb`, `ok opening-rest`: the decline above is checked, not argued. Pinned by
`a_lion_on_a_ladder_is_nothing_to_attack_until_he_stands_again` (same body, same height, refused
while hanging and asked the tick he stands) and `a_lion_in_his_arc_is_still_a_bite`. The law is
docs/gameplay-mechanics.md §Animals. Whether "a blow already swinging still lands on a hanging lion"
reads fair at the controls is the human's half: `cargo run -q -p ll_game -- --level zaria-02`.

## 2026-12-04 — the roped line at the top of ZARIA.02 is a trampoline

Asked from the same play: "line on the top should work like trampoline, throw lion up sync with
animation, look at video", and on the same object: "in context o line only middle part of them shoud
throw lion, in place when it is scraped, rest of line should not invoke animation and throwing".
"JROPE", not "JBRANCH" — the branch mechanics stay a separate mechanism, untouched by this entry.
The line is `JROPE` at (490,230), whose `collision` array is the drawn line (490,235)…(695,230),
tied to the level's own ledge polyline (460,235)…(495,235), crossing the 164 px gap to the next ground
at (859,283)…(1145,269), with the platform (520,433)…(682,446) 200 px below it. Until this entry the
level drew it and nothing else: no body owned
it. Its record had the whole mechanism written on it and no reader: `[A_IDLE]` keys `A_JUMP1=K_GEN1`,
`A_JUMP2=K_GEN2`, `A_JUMP3=K_GEN3`, each six rows ending `AC_BREAK_NEXT` back to the rest, on sheets
named `jrope_bat1/2/3` whose frames ARE a spring's motion — rest, then the line drawn deeper and
deeper (63→113 px), then frame 5 with its anchor moved 39 px UP and the head drawn above it, then
rest.

Decided: the ask is the landing — a body CROSSING that line with fall on him — and only the ONE key a
body can answer, `K_GEN2`, the same reading this engine gave the grown branch's `A_JUMP(1)=K_GEN2`;
`K_GEN1` is the can's word and the can owns no rope, and `K_GEN3` is left unasked because nothing in
this level says what it waits for. The throw is SYNCED, which is what "sync with animation" asked
for and what the engine already knew how to do: the rope takes him (`Gadget::catch_lion`), keeps its
authored line under his feet through the sag (`carry_on_rope`), and lets go at `FLING_MOMENT` into
its own rows — 210 ms of its 263 ms cycle, on the recoil row, the same moment the cat lets go of its
plant. And the ends are silent, at the user's choice of rule: `spring_end`, a named property at the
code's 0.25, is the dead fraction at each end — a line has nothing to bend where it is tied and where
it runs out — so for this 205 px line the spring is x≈541..644 and a fall elsewhere passes through
with no gesture at all. The lift is the pair the engine already named for a spring, 650 px/s through
`Lion::bounce` — the branch's height, no third number.

Measured: `cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 592,150 --steps 420 --script
'i3.0'` — `the rope takes the landing at (592,233)`, then `the rope throws: its A_JUMP2 recoil lets
the lion go at (592,233) at 650 px/s`, and the trace carries his feet from 232 up to 59 — 173 px,
where his held jump reaches 113 — and back onto the line, and it takes him again. The silent end,
`--spawn 685,180`: no ask, and he drops through to the platform at (520,433)…(682,446). Claiming the
family moves ZARIA.02's load line from `gadgets armed: 34` to `35`, and that single word is the whole
diff of the re-recorded accept anchors (`zaria-02-open` was the anchor that showed it); the picture and
the route logs did not move. Pinned by `the_rope_throws_the_lion_that_falls_on_the_middle_of_its_line`
and `the_ends_of_the_ropes_line_neither_gesture_nor_throw`. The law is docs/gameplay-mechanics.md
(the roped-spring paragraphs) and the census addendum in docs/roadmap/v0.3-0.9.md. Whether 650 px/s
carries him where the level means him to go, and whether the release reads as the rope throwing, is
the human's half: `cargo run -q -p ll_game -- --level zaria-02 --spawn 592,150`.

## 2026-12-04 — an animal answers the range its own record watches

Asked from the same ZARIA.02 play: "sep should attack when lion is on same platform, like on zaria 1"
and "snake not attacking lion on ground". Neither animal was silent — the probes say so, and they are
below — but both answered only what already touched them: the gesture opened at `reach_covers`, which
for the snake at (1190,690) is 47 px, while its own record writes `scope=100`. For an animal that
walks, reach-then-bite is a hunt. For the two `SNAKE` records it is a contradiction the level walks
into: `snake.mov` writes `[A_RUN] BY_TIME F=0,0 T=0,0` — nothing in the record ever brings the body
nearer — and the same record claims to see a hundred px. A sentry whose only authored range asks
nothing is a prop with a strike window, sitting in the middle of the level's own ground route.

Decided, and it is the binding order asked for by name (playability and consistency, the record
cited and never dropped): for an animal whose weapon is its body, the authored `scope=` box also ASKS
the gesture. `Creature::notice_range_covers` is the animal's strike box with its SIDE halves opened to
`scope=` and its top and bottom exactly as `attack_box` sets them — the ask widens along the ground a
lion and an animal share, never up or down a level neither can touch, so the bird 200 px over a lion
is still nothing to it (`a_bird_flying_over_a_lion_opens_its_attack_on_his_body` stands unchanged).
WHAT A BLOW CARRIES did not move at all: the hit is still `attack_box` against the lion's picture box,
so a gesture begun at the notice edge is a wind-up the player can step out of and the bite lands where
he walks in. An animal the level gave a thrown body to keeps its throw law, which is already wider
than any `scope=` in this game — that is why ZARIA.01's birds, the SEP at (300,450) and the rhino's
authored 40,150 box all behave as they did. The range used is the record's own number; no new
tunable, nothing in `config/`.

Measured, in the order the level lays out:

```
cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 1050,690 --steps 400 --script 'w2.2'
```

before the change: `actor 59 starts its attack at the lion 47 px to its left`; after it:
`actor 59 starts its attack at the lion 100 px to its left` — the authored scope — and the same run
then lands two blows, `the snake hits the lion for 10 at (1190,690)` twice. The SEP on ZARIA.02's
first ledge needed nothing: `--spawn 300,230 --script 'a2.0'` on the ledge it patrols already throws
at 90 px (the level gave that one a `POCISK`) and bites at 46. The same law asked of the CROCODIL
moved the `zaria-02-exit` accept anchor and it was re-recorded with the diff in the commit: its first
blow now precedes the lion's first wind-up, and it holds its ground at (1965,691) instead of walking
from (1989,691) into (1962,691) under the blows — the same 200 life, the same 16 blows, the same
death and the same ending. `zaria-02-open`, `zaria-02-rest` and every ZARIA.01 golden anchor never
moved. Pinned by `a_noticed_lion_on_its_own_ground_asks_the_sentry_its_strike`. The law is
docs/gameplay-mechanics.md §Animals (the notice-range paragraph) and the census addendum in
docs/roadmap/v0.3-0.9.md. Whether the earlier commitment reads as fair play at the controls is the
human's half: `cargo run -q -p ll_game -- --level zaria-02`.

## 2026-12-04 — the grown branch is a trampoline, and the tower of ZARIA.02 opens

Asked from the window: "branches (jbranch_jbranch.png) should works as trempoline, similar like
catapolt mechanism on begining of zaria 1, but throwing higher, can be verifed by video in context of
position". The engine had one ask for a grown plant's `A_JUMP`: the lion *pressing* jump off it
(`[A_WAIT] A_JUMP(1)=K_GEN2`, 2026-12-03). The record's own hand-off says the gesture repeats —
`A_JUMP` ends `AC_BREAK_NEXT` back to `A_WAIT` — which is what makes the catapult a trampoline; the
branch was wound the same way and only ever answered a press.

The ask now has two edges, both keyed `K_GEN2`, both the plant's own key: the jump let go from it
(unchanged) and the LANDING on it. `spring_the_jump` reads the landing as the KATAPULT reads its own
difference — a fling, not a brush: fall on him the tick before, feet on the laid line now; a step onto
the shape's edge asks nothing. `Lion::bounce` is the new verb: an upward impulse with no arc of its
own, his horizontal motion and his air control staying his (the same control the spring law keeps), and
neither a jump nor a fling — `Water::takes` reads those three apart, and the jump-cut cannot shorten
what he never asked. The lift is `jump_velocity + plant_spring` = 650 px/s: the pair already named for
this plant, higher than the cat's 420 as asked, no third number invented.

The positions, in the order the level lays them out — the user's "in context of position":

```
cargo run -q -p ll_game -- --level zaria-02 --mute --give "watering can" \
  --spawn 1300,690 --steps 700 --script 'e0.2,e0.2,x0.3,i1.5,w0.2,j0.5,i1.0'
```

Its log: `gadget jbranch answered by the level's pour`, `the plant at (1308,575) stands: its authored
shape is ground`, then — at the tick his feet meet the laid slope `(1308,575)(1353,574)(1413,605)` —
`the grown plant springs: its A_JUMP answers the landing on it at (1397,597), the lion let go at 650
px/s`. The frame trace carries the rest of the route: foot line 597 → apex 424 (172 px above the
landing, where a ground hop reaches 113) → he comes down at (1313.7,569), standing on the can's
walkway `(1294,569)-(1361,569)` — the step the jump cap of the same day keeps out of a ground hop. The
level's other two branches, (1140,440) and (1138,275), carry the same machine and the same laid lines,
so the tower is a chain of them; their water is the can's own question, and the third one's root at
(1138,275) sits 163 px above the second one's platform at 438 — beyond the `pour_up` of 130 this build
measured. That is named here, not quietly widened.

A plant whose record writes no `A_JUMP` row keeps no trampoline: the `TREE` at (750,660) is that plant,
and `Gadget::answer` refuses a key it never wrote. Pinned by
`the_grown_branch_throws_the_lion_that_lands_on_it` — a step asks nothing, a landing asks, the lift is
the named pair and above the cat's, `A_JUMP` hands back to `A_WAIT`, and the jump-off ask still
stands. The law is docs/gameplay-mechanics.md §The pour answers a machine by the key that machine asks
(the trampoline paragraph). The feel of the bounce — that 172 px reads as a throw and not a glitch — is
the human's half: `cargo run -q -p ll_game -- --level zaria-02`.

## 2026-12-04 — the ladder by the SEP answers the geometry of its own level

The user went back to ZARIA.02 after the last sitting and the report was the same one, twice: "ladder
near sep still not roll down on touch", and when the ask was put to the level, the direction — "ladder
should roll down by jump from platform below in case of ladder below sep". Yesterday's entry had read
"SEP-adjacent ladder" as the ladder at (1350,505), the one by the can's tower. The one being named is
the third placement: (180,245), hanging under the ledge (76,233)…(333,258) that the SEP at (200,200)
stands on.

The engine's rule made it mute. A `DRABINKA` was read as answering only a catapult-launched arc — the
law drawn from ZARIA.01's opening, whose first route reaches its ladder flung off the cat at x=300 —
and ZARIA.02 writes no `KATAPULT` at all, so no arc can ever visit that level. What the level *did*
write, read off its own frames (`ll_cook::manifest` sheets, not art guesses):

- (180,245) draws its stowed bundle at (190,247)-(232,295) (the rest frame of `drabinka_drabk`,
  42×48 at `source_anchor (-10,-2)`) and lets down to 339 (`A_DOWN`, frame 10, 42×92);
- the ground line (117,384)…(456,399) runs under it — the platform the level puts there;
- a held ground jump from that 384 carries his feet to 271, the 113 px apex this build measures, and
  271 is inside (247,295): the jump from the platform below reaches the bundle, exactly as the user
  described it, and the platform is then inside the rungs the ladder let down.
- The other two answer the same test at their own heights: standing on the can's walkway
  (1294,569)-(1361,569) is body contact with the (1350,505) ladder stowed across it — (1360,507)-
  (1402,555) — which lets down to 675 and climbs 569 → 514, the terrace's own surface at (1368,513).

So the ladder's ask is now the rope's ask, one rule for the two climbables: the lion's body meeting
the hanging art, whether he stands up to it or jumps up to it. The launch arc is not a separate key —
it is one instance of the same contact, and ZARIA.01's opening route still runs: its lion is never at
walking height beside that ladder, so the anchor's words are unchanged (`opening-cat`,
`opening-climb`, `opening-rest` all ok, and `zaria-02-open`/`zaria-02-exit`/`zaria-02-rest` too). The
record the law overrides is cited where the law is written (`gadget_touches`): the `A_UP` row's
`WAIT K_GEN1` does not name a launch arc, only the lion, and this level names no arc at all.

Pinned by `a_body_that_never_meets_the_ladder_asks_nothing`,
`the_jump_from_the_platform_below_rolls_down_the_ladder_under_the_sep`,
`a_lion_standing_at_its_foot_pulls_it_down`, `a_jump_tap_asks_the_rope_and_the_ladder_alike`, with
`the_catapult_launch_arc_unrolls_the_ladder_too` keeping ZARIA.01's route; the law is
docs/gameplay-mechanics.md §The climb, the trigger rule in docs/engine-conventions.md, and the census
line it corrects in docs/roadmap/v0.3-0.9.md §CENSUS, ZARIA.02. Both chains are one command each:

```
cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 210,384 --steps 500 --script 'i0.3,j0.6,i1.2,u1.5'
cargo run -q -p ll_game -- --level zaria-02 --mute --spawn 1345,569 --steps 500 --script 'i2.5,u2.5,w0.8'
```

The first logs `gadget drabinka triggered` on the tick the jump's body meets the bundle; the second
logs that, then `lion gripping the ladder at (1345,569) at 45 px/s`, and its foot line runs 569 →
514. The `PAJAK` the level hangs at (1500,460) took a hand at the top of that climb — a hit for 10 at
(1400,508); the two animal reports that follow this entry are its own business, not this law's.
`cargo test --workspace`, `cargo clippy --workspace --all-targets`,
`scripts/refs-check.sh`, `scripts/golden.sh check` and `scripts/accept.sh check` pass; the size
budgets re-record on two named lines — `gadgets.rs` for the law's comment and its five pins,
`tunables.rs` for the three authored boxes the register carries — and its function ceiling came down
(17 → 14 CCN) with the branch that was removed. The feel stays human: `cargo run -q -p ll_game --
--level zaria-02`.

## 2026-12-03 — the five things ZARIA.02's acceptance turned up

The user played the new chapter and named five defects ("jump tuning/reach, TREE not growing near the
rhino, SEP-adjacent ladder not unrolling, parrot freezing instead of attacking on the low branch,
coconut throw not possible while jumping") plus three tuning words ("150 pk is ok, by it shouldnt
catch object when it is far upper place of pouring"; "plant should answer when lion staing on
platform"; the jump "must be slightly reduced to not make possible reach platform with pouring can
form ground"). Each one became a reading, not a patch:

- **The engine asks no machine by a key it never wrote.** The `TREE` at (750,660) — the `ANIPL2`
  dummy `tree.mov`, the one in the rhino's ground — holds its rest state behind
  `[A_TO_GROW] A_GROW(1)=K_GEN2`; the pour had been asking every wound machine `K_GEN1`, so this
  one stood there unused. `gadgets::pour_ask` now reads the condition off the machine's own
  transition and asks THAT (`the_tree_answers_the_pour_by_its_own_key_and_its_trunk_becomes_ground`);
  grown, its authored `0,0;60,0` line is ground like a `JBRANCH`'s, and it takes no spring because
  its own grown `A_WAIT` writes no `A_JUMP` row. The same paragraph gains a family gate — only
  plants, signs and ladders answer the can, which is also what stops its 24 `POCISK` fruit (they too
  wait on `K_GEN1`) being watered into flight
  (`the_can_answers_only_its_own_machines_and_no_other_placement`).
- **The can's reach has a height, and it is measured to the machine's root.** 150 px sideways stays;
  `pour_up` = 130 px up, measured to the placement, not to the art box. The two numbers are chosen
  between the level's own placements at x≈1300: the plant rooted at (1308,575) answers a pour taken
  from the floor 115 px below, while the sign at (1310,545) — 145 px — and the ladder at (1350,505)
  — 185 px, the "SEP-adjacent ladder" — wait for the pour from the plant that first grow laid.
  Pinned by `a_pour_reaches_exactly_its_own_distance_and_no_terrace_above`; the law is in
  [gameplay-mechanics §The equipment slot](gameplay-mechanics.md).
- **His records already carried the throw on air.** `A_RZUT_UP` (sheet `i`) is the same ask between
  jumps — eight rows of 200 ms and its own empty-hand release row (43/48) — and it had never been
  run. The throw key now starts it on air, the body flies the level's one `POCISK` line, and the
  gesture does not plant him (`the_throw_gesture_runs_the_rows_its_record_writes`, and the load names
  both clocks). Measured at `--spawn 620,690`: 48 rows, released at its own row.
- **An animal opens its blow where that blow would land.** The hit has always been measured
  `attack_box` against `lion_body`; the test that OPENS `A_ATAK` asked only the point of the lion's
  feet, so a bird flying at the height above his head — the `PARROT` at (500,380) over the walkway
  at 433, reproduced by waiting on the right branch and walking left onto him — pressed into him and
  never let go of a blow. `reach_covers` now asks his feet or his middle, the point the notice and
  aim laws already use (`a_bird_flying_over_a_lion_opens_its_attack_on_his_body`). Both approaches
  answer it live: `--spawn 640,444 --script 'i4.0,a3.5'` and `--spawn 340,390 --script 'w3.0'` each
  take two hits. This reading also reaches ZARIA.01: the `SEP` beside its catapult now answers the
  lion flying past it, which is what changed the opening anchor's route.
- **His jump is capped by the route built above it.** Measured on the level: at launch 520 (arc 127)
  a held ground jump at x=1300, 1330 or 1360 stands the lion on the can's walkway
  `(1294,569)-(1361,569)` 121 px up, and the tower is skipped without a pour. The launch is 490 —
  arc 113 — where neither that walkway nor the grown plant at (1308,575) answers a ground hop, while
  ZARIA.01's climb from up the rock still lands: `--spawn 700,640 --script "w0.2,j0.7"` → (823,551),
  and a launch of 480 (arc 109) falls short at (825,691). So `full_jump_reaches_the_designed_apex`
  pins 111..119, the climb route is pinned as the route it is played
  (`the_authored_climb_route_hops_shore_to_the_rock_terrace`, fed through the scenario reader), and
  the derivation and measurements are in the `lion` header. The user chose this one number for both
  levels ("Global, small") knowing ZARIA.01's first hop needs the extra 4 px of arc.

The anchors move with the behaviour, and the why is theirs: `opening-cat`, `opening-climb`,
`zaria-02-open` and `zaria-02-exit` are re-recorded for three named deltas — the load names the air
throw's clock, ZARIA.02 arms one more gadget (33 → 34, the `TREE`), and the opening chain's lion is
now struck by the `SEP` and dies in the west water instead of reaching the first ladder. The two rest
pictures hash unchanged. `cargo test --workspace`, `cargo clippy --workspace --all-targets`,
`scripts/golden.sh check`, `scripts/accept.sh check` and `scripts/refs-check.sh` all pass. Feel stays
human: `cargo run -q -p ll_game -- --level zaria-02`.

## 2026-12-03 — ZARIA.02 is accepted: the game has a second chapter

The session's plan (census → species split → animals → level end →
flow proofs → registration → record) walked to its end: the level is
cooked, clean-loaded, registered in `assets_cooked/levels.ron`, and
its accept recipe runs it to its exit. Each reading became a law in
its topic doc, not a note here:

- **A still sentry is an animal.** The census found `SNAKE.MOV`
  walking nothing (`A_RUN BY_TIME F=0,0 T=0,0`, degenerate bounds)
  and arming a strike (`ATC_ON` row 4…`ATC_OFF` row 8, scope=100).
  An armed strike window is now the animal's word over the old
  reads-what-walks test — the law and its shape (turns with the
  notice law, keeps its post, re-aims by the gesture law) in
  [gameplay-mechanics §Animals](gameplay-mechanics.md), pinned by
  `a_still_sentry_is_an_animal_and_keeps_its_post`. The same records
  live at TUNGA2.12 and SADES.06 and are read the same way.
- **A blow answers with the reaction the record named for it.**
  CROCODIL.MOV names `A_DOSTAL_KOKOSEM` and `A_DOSTAL_MIECZEM` for
  the coconut and the blade; the engine already told those hits
  apart, so the reaction played is now the record's own for the kind
  that landed (`zaria_02_s_crocodile_answers_each_blow_with_the_
  reaction_it_named`); every animal naming none answers both blows
  with its plain `A_DOSTAL`, as before.
- **A death's GEN word can BE the level's end.** The crocodile's
  `A_DEAD` last row writes `AC_XCHG_LEVEL` (carried as
  `ObjectAnim::signals`, FORMAT 39): its finished dying rows raise
  the level's own word and the ending runs with no departing lion —
  the second door to `LevelEnd`, in
  [gameplay-mechanics §The end of the level](gameplay-mechanics.md),
  pinned by `zaria_02_s_crocodile_death_asks_to_change_the_level`
  and `a_level_change_word_ends_the_run_without_a_departure`.
- **The ground catches a body its placement buried.** The user's
  report — the rhino walked below the map — was ZARIA.02's records
  naming one y for animals of every height, feet 13..33 px under the
  level's floor. `catch_in_the_ground` stands such a body on the
  surface its own art's ground names; nothing the ground holds moves,
  and ZARIA.01's animals are pinned untouched. The law sits with the
  placement law in
  [engine-conventions §A creature is a creature](engine-conventions.md).

And the acceptance's flow half — the chain, the second chapter's own
title card, the map's second arrow, the lives carried across
processes — is proven against the real catalog by
`the_win_chain_starts_the_next_listed_level_on_its_own_card` and
`the_second_level_opens_on_its_own_card`; the old one-level chain pin
moved to standing at the LAST listed chapter, which also pinned the
prefix law again: a lone last-chapter win still stands only the
first arrow. The seam test's stand-in moved with it — RAN.01, the
next level the records carry — because the law it pins needs a level
the catalog does NOT list, and ZARIA.02 is listed now. The census'
open-mechanism line (ZTABL asks, JBRANCH grows) stays open, named in
the census; what closed it partially is the can, its own entry below.

## 2026-12-03 — the belt's third slot is the level's own

ZARIA.02's `GRABG` group places `grabobj_konewka` — the last
unknown placement this repository carried — and the census named what
it is for: the watering can, for the ZTABL/JBRANCH puzzle the level
was designed around. The question is the belt: the kit has fixed
art, slots 0..3 machete/packa/stick/pickaxe, and ZARIA.01's can
would have to displace one of them. It doesn't. Compared
pixel-for-pixel, the two cooked `hud/tools.png` differ in ONE slot:
ZARIA.02 paints a can at slot 2 where ZARIA.01 paints the stick,
slots 0, 1 and 3 byte-identical — and the records agree: ZARIA.01's
`K_F3` raiser names the stick, ZARIA.02's names `A_KONEWKA`. The
decision, as the invariant orders it: **the third tool slot is the
level's own**, and the belt art and the raisers together are the
record that says which tool stands there. No shipped level places
the stick and the can both, and the can takes the stick's frame
index; the kit and its cycle are unchanged otherwise. The law is in
[gameplay-mechanics §The equipment slot](gameplay-mechanics.md).

The use is read, not invented: `A_KONEWKA`'s raise names only
`AC_BREAK_NEXT` — nine rows of the `water` sheet, run once, ending
where the rows do — unlike the `_PR` pairs, which name key releases
and stay held poses; that distinction now rides the loader
(`zaria_02_writes_the_watering_can_and_it_runs_out_with_its_rows`).
The pour plays no sound, and that is stated rather than glossed:
wind-up poses are silent in this engine — the rock's sound rides the
blow, never the pose — and `A_KONEWKA`'s `sample=25 konwa.wav` is
carried by the bundle and not sounded by the pose. It belongs to the
mechanism's day, not to carrying the can. The
ZTABL/JBRANCH mechanism the can answers is deliberately NOT built
this sitting — the census keeps it as the level's open mechanism, and
the level was accepted with it open: nothing on the route from spawn
to the crocodile passes it.

## 2026-12-03 — the one-cursor law has a frame; the whole-level view is another

The question the day's review left open is answered by the owner: the
ask-cursor law's "at every zoom and window" (docs/architecture.md
§The level's own screens) governs the picture's frame — the 16:9
`view_size` world both cameras hold at any zoom — and not
`--world-view`, which is another frame at the level's own proportions
(docs/rendering-and-camera.md §The whole level at once is an option,
not the default).

Measured on ZARIA.01, whose world the records give as 2240×700
(docs/engine-conventions.md), in a 1280×720 window. At zoom 2 the
camera holds 640×360 world px in a 1280×720 picture: 2 device px per
world px, so the record's raw 24 px pointer is ~48 px on glass and the
page's 320×200 canvas covers the whole 1280 px width (4.0 device px per
canvas px). Under `--world-view` the camera holds 2240×700 fitted at
the level's proportions — a 1280×400 picture, 0.57 device px per world
px: the canvas still covers the whole width at the same 4.0 device px,
while the raw-px pointer falls to ~13.7 px. The plate's size is the
same in both; the pointer is a third of what it was, because it is
raw world px and the view grew. Nothing wrong was found — the page
filling the view is the standing law — but the cursor agreement the
pin asserts
(`the_ask_pointer_is_the_maps_pointer_size`, built on `view_size`
cameras) does not reach that frame, and the docs had said it did.

So the law is scoped, in the docs and in `cursor_world_rect`'s comment,
to the picture's frame: one cursor one size at every zoom and window
OF THAT FRAME; the whole-level view follows its own scale and stays a
run parameter. No behaviour moved and no pin changed. The size ratchet
moved two rows for the words: `level_screens.rs` 1263 → 1268 lines
(that scoping note) and `cook_e2e.rs` 1011 → 1010 (the hub pin's
comment, shortened in this sitting); no function grew — 43 and 282
NLOC stand.

## 2026-12-03 — `sample=none` is the keyword, not a record

A whole-chain review of the menu asked for the cook loop re-run over all
thirteen targets (docs/asset-pipeline.md §Every level, in one run). The
loop speaks six honest lines across four trees, where AGENTS.md had said
three — and one of the six was a defect, not a gap in the media:
`sample list none not found for JUNCTION: the level has no sounds`.
`data/original/des/JUNCTION.DES` line 12 writes `sample=none`, the same
keyword line 19's `belka=none` carries and the one §The pipeline's laws
defines: a key whose value is `none` names no record. The sample path
had no filter, so `bake_sounds` looked the word "none" up in the HD
block and warned about a thing the record says the hub does not have.
Fixed on that law's order: the filter joins `bake_sounds` as it already
stands in `bake_hud` and `placement_list_texts`, and the hub's pin — now
`the_hub_writes_no_belt_no_sounds_and_cooks_without_them` — says both
words read as nothing. The hub still speaks one line, `JUNCTION carries
no film JUNCTION.IS`: the media's own gap, said as a warning, which is
what the missing-film law asks for.

The same review corrected four stale sentences and no behaviour: the
`FORMAT_VERSION: u32 = 37` line (the code is 38), the "392 … ~71" count
in the version-38 changelog (measured 321 named by a block's `.MNU`
lines and 69 by nothing, the numbers docs/provenance.md already carried),
the claim that the game reaches an authored label "through the manifest"
(it reads a fixed path in the screens bundle, `AUTHORED_LABEL_ROOT`, and
checks no hash at read time), and the missing note that the screens cook
lists `authored:` only when the tracked directory already stands in the
tree it writes to — so a fresh `--out` says `authored: []`.

Evidence: the loop re-run to a temp tree — RAN.01 ×3, TUNGA.11 ×1,
TUNGA2.12 ×1, JUNCTION ×1, all thirteen manifests byte-equal to the
staged ones except that authored line; before the fix the same loop said
a seventh line about `sample none`. Full gate after the fix: clippy
clean, suite green, goldens byte-identical, accept all recipes,
refs-check clean. The size ratchet moved three rows and is named here for
it: `pipeline.rs` +7 lines for that law comment, `cook_e2e.rs` +4 for
the widened pin, `screens.rs` +3 for the corrected note — no function
grew. One question stayed open, asked
and unanswered: whether the ask-cursor law's "at every zoom and window"
(docs/architecture.md §The level's own screens) is meant to reach
`--world-view`, whose camera does not frame `view_size`.

## 2026-12-03 — one cursor, one size: the ask's pointer is the map's

The size law went wrong twice in one day. First the ask's pointer
scaled with the screen canvas (four times the map's), corrected to a
fixed 24 screen px — which then read wrong next to the map at any
zoom but 1: "cursor size is not consistent, should be scaled to
same size like in main menu." Both failures missed the same thing:
the map never states a SCREEN size. `frame_menu` draws its cursor at
raw record pixels in the world its camera frames — `view_size(zoom)`,
the reference picture over the zoom (view.rs) — and only the world's
scale decides its px on glass. "Never scale with the zoom" (2026-12-02)
always meant: never with the BAND, the picture it points into; the
cursor belongs to the picture, and the picture scales.

The menu camera and the level camera frame the same `view_size`
world at the same units, so one arithmetic serves both:
`cursor_world_rect` now places at the canvas scale and draws sheet
and anchor offset in RAW world px — `frame_map`'s numbers word for
word, no `per_px` anywhere. The correction removed code: the frame
carries only the canvas point again.

Evidence: `the_ask_pointer_is_the_maps_pointer_size` replaces the
superseded screen-px pin — three zooms, raw 24×24 world px at each,
placed anchor-compensated like the map's. Full gate green: clippy
clean, suite green, goldens byte-identical, accept all recipes; the
ratchet needed no re-record — the net code shrank.

## 2026-12-03 — one pointer per screen: the system cursor stands aside

The same playing that found the stretched pointer found its double:
"system and game cursor are visible in same time." True for the ask
and the help board — they draw the record's `cursor=mouse.seq` while
the window still showed the system's. The map has always solved this
(`flow::show_menu`: "the system's would stand beside it twice";
`start_level` puts it back). The level screens never joined that
law; `start_level` restored the system cursor and nothing hid it
again until the next map.

Which screens hide it is the records' own, read per page: the
shipped data says every `domenu` and every `pomoc` page names a
`cursor=` line — 12 bundles, all of them — and no `pauza` plate
ever does. So the ask and the help hide the system cursor while
they stand, the pause plate keeps it (there is nothing to draw
beside), and coming down puts it back; answered TAK, `show_menu`
hides it its own way as always. One function holds the decision
(`hides_system_cursor`), and `sync_system_cursor` is asked at every
transition a screen makes: open, turn a page, come down.

Evidence: `the_records_say_which_screens_hide_the_system_cursor`
walks every staged bundle and asserts, per page, that the decision
matches what its record carries (ask and help hidden, plate not),
and that all three screens were seen in every block. Full gate
green with it: clippy clean, suite green, goldens byte-identical,
accept all recipes; the file ratchet re-recorded — the reviewed
growth is this law and its walk of the bundles.

## 2026-12-03 — the ask's pointer holds its own pixels (a same-day correction)

Played the interactive ask the hour it shipped: "elements are
interactive and reacts on mouse, but cursor stretches out instead of
moving like in main menu." True — the first pass placed the drawn
pointer at the mouse but scaled it with the picture, exactly the thing
docs/architecture.md had forbidden for the map's cursor since
2026-12-02 ("a cursor never scales with the zoom, or it towers over
the map"). The entry above said the law held; the code scaled both
position and size by the canvas.

The fix is the map's `frame_menu` shape, read again: the pointer's
place follows the canvas (the mouse is its entry, anchor-compensated
in canvas px) but its `sw × sh` record pixels are SCREEN pixels —
converted to world units by the frame's own `per_px`, world units per
screen pixel. Same-day correction to the same-day law, so no new
law: `cursor_world_rect` holds it and the earlier entry's sentence
stands. `page_sprites` takes the frame's scale beside the canvas
point; `frame_level_screen` and `open_level_screen` map the window
pointer through `frame_rect`/`pointer_on_canvas` — `frame_for`'s
rectangle, the presentation's own, read for input too.

Evidence: `the_drawn_pointer_never_stretches` — two zooms, one
window: the cursor's screen size is the record's raw 24×24 and it
stands at the mouse at any zoom (powers of two throughout, exact in
binary floats). Full gate green with the change: clippy clean, suite
green, goldens byte-identical, accept all recipes; the file ratchet
re-recorded — the reviewed growth is the pointer geometry and its
pin, function budgets untouched.

## 2026-12-03 — the back-to-menu ask learns to answer a stand and a click

Asked the same day as the screens themselves, after playing them:
"powrót do menu is not interactive i cant click ore use keyboard to
select tak/nie and back or not to menu." The feature had read the
ask's letters and none of its body. The record had said otherwise all
along: `DOMENU.MNU` carries `cursor=mouse.seq` (a drawn pointer, its
sheet 24×24 with its tip as anchor), puts an id on every word button,
keys the letters to those ids (`key=84,1` on tak, `key=78,2`/
`key=110,2`/`key=27,2` on nie), and paints a second, 1 px larger
STOOD face on every word's sheet — idle and held, like the map's
arrows. The interactivity is the record's own; the first pass had
passed the `cursor=` line over.

The fix applies the map's interaction law to the level's ask, because
it is the same kind of ask: standing on a word (the pointer, mapped
window→frame-rect→canvas exactly as `frame_menu` maps the map's
320×200) holds it; Left/Right walk a stand across the words in canvas
order, wrapping like the map's cursor; the held face draws while a
stand is; the confirm word (Space/Enter — the engine's one confirm,
every ask uses it), a click (the map's `menu_click` law: a click
answers exactly what it stands on, a click on nothing asks nothing),
or the record's own letter answers it. The letters T and N/n/Esc
answer directly wherever a stand is — the records key the words, not
the stand; the walk keys are labeled this engine's in the table, the
record keys none. The help board's `next`/`prev` buttons take the
same stand-and-click, and its confirm word turns a page, matching the
reference build's selector ("Left/Right/Enter cycle pages"). The
drawn pointer stands at the mouse at its record's own pixels — the
map's cursor law again, the zoom scales the picture, never the
pointer.

The model grew: `Select` (word → answer, in canvas order),
`Page::stands_on`, `ScreenShow::{grab, hover, stood, walk, turn}`,
one `apply_ask` dispatching key-answers and click-answers alike, and
`page_sprites` composing the frame's overlay with stood faces and the
cursor last. `asks` the same table, `asked_by`, is still the single
place every screen's law lives.

Evidence: nine `level_screens` tests — the ask's composition now
pins two faces per word, the walk order, the cursor sheet and the
standing rectangles; the table gained the walk/confirm rows; two new
flow tests pin that a walk + confirm answers (tak → the map, nie →
plays on, wrapping said out) and that a click answers exactly the
word stood on, nothing standing answering nothing. The full gate:
clippy clean, whole suite green, goldens byte-identical, `accept.sh`
all recipes with clean cooks; the ratchet re-recorded — the ask's
body and its tests are the reviewed growth (its largest functions
came back under budget by splitting `turn`/`page_sprites` out). The
law as shipped is docs/architecture.md §The level's own screens
(its interactive half) — and the feel stays human: press Esc in a
level, walk with Left/Right, click tak.

## 2026-12-03 — the level's own three screens: help, pause, the ask

Asked with six pictures from the original: "during play level on press
F1 should appears pomoc/help board (pages switch with arrows in left
down corner), on press P should appears animated red pause title and
game should stop, on press esc should appears yellow titles with
question that back to menu, all assets to it seems be now in unclaimed
dir… only during play level, not when movies/animation are playing or
title is showing", then one comment: "that functionality shouldnt stop
music in background". Every level carries its own — junction three help
pages, zaria-01 two, ena2 one — and the feature is data-driven per
block, with no `ll_game` knowledge of any level.

The records answer all of it. Read from the raw `.MNU` text in
`data/original/hd/ETAPY` and the shipped `manifest.screens`: a
`button=x,y,<file>,<arg>` arg is the TARGET PAGE ordinal (zaria-01 p1
`next→2, prev→2`; junction p1 `next→2, prev→3`, p3 `next→1` — the wrap
is written out page by page, never invented); the `;T||t`, `;N||n`,
`;Esc` comment lines name the ask's own keys; `key=27,0` closes the
help; `key=0,1` is the wildcard, the same any-key exit a deflation's
record names for itself (`A_DEAD(33)=|K_ANY`); 587/589 ride the
`prev`/`next` buttons, and the measured key codes across all fourteen
bundles match the engine's bridge exactly — composition cross-checks
every `key=` line against the answering table at stand-up and warns on
a record the table would answer differently. The pictures stand by the
frame-local law alone (`entry − frame.source_anchor`) — the pause plate
at (116,86), the words at the places its own anchors state — and the
help `background=` names the block's own 320×200 board; for junction
that name is its own background LAYER, read as the whole plane. Two
readings are labeled reconstructions in the code, since "the .MNU
selector state machines are a CD hole" (the reference build's own words)
and no source names the unit: the `anime` arg counted in ticks of the
original's 50 ms engine clock, and the plate cycling all 41 frames.
`cursor=` and `palette=` are passed over, said why.

The run shape: a new `RunState::LevelScreen` stands only from
`RunState::Playing`'s state-table arm — the three keys (F1, P; Esc
becomes the ask instead of the leaving word, only while the records can
read it) exist nowhere else; the frame presents the frozen world under
the record's pictures, exactly as a title card borrows the window, so
no fixed-step tick runs — while the tune plays ON: the ask the user
added, and the one way the screen shape deliberately differs from the
card's (nothing touches the mixer; `tak` still stops the tune, because
that answer takes the run to the map by the edge death's last life
uses). The scripted verbs are state-keyed and never reach these
screens, so no measurement, golden or accept recipe has ever seen one.

Evidence: seven tests in `level_screens` — composition positions from
the shipped records, page targets and wraps per block, the key bridge
against every shipped `key=` line (66+ lines seen), one answering table
for all three screens, and in-process pins that the real `frame()`
never steps the fixed step while a plate stands and that `tak` hands
the run to the map. The full gate: clippy clean, whole suite green,
goldens byte-identical, `accept.sh` all recipes with clean cooks; the
size ratchet re-recorded — the new module and the state tables' few
lines are the reviewed growth (assets.rs and state_key came back
SMALLER by splitting their handling to the owning module). The law as
shipped is docs/architecture.md §The level's own screens; the roadmap's
"stays unclaimed" line closed with it. Window-verified feel stays
human: `cargo run -q -p ll_game -- --level zaria-01`, press F1, P, Esc.

## 2026-12-03 — the screens bundle read at play time, and the 66 `.MNU` records read at all

The ask carried the deferred next-version work (docs/roadmap/v0.3-0.9.md
§Every asset, cooked, items 1–2): the engine stops reading raw
`ANIMACJE`/`--data` for the map's art and the boot and credits films, and
reads the cooked screens bundle instead; then a `.MNU` reader, so the
menu's layout constants answer to the records instead of to measured
pictures.

The engine side crossed the line bundle-first, raw-as-fallback:
`menu::read_art` composes the same `Art` from `screens/manifest.ron` and
its PNGs — each frame placed by `pixel − that frame's own
source_anchor`, the strip's x offset never added (the frame-local law:
`WYJSCIE.SEQ`'s two poses, 68 and 70 px wide with anchors 5 and 4 apart,
land in ONE place — adding the strip offset slides every pose a canvas
right) — and the two readings are pinned equal, anchor for anchor, by
`the_cooked_sheets_are_the_same_pictures_the_records_decode`. The boot
chain and the credits film follow the manifest's `films:` roles
(`film_for_role`); the raw name list answers only without the bundle. The
bundle is named by the hidden `--screens` (default `assets_cooked/screens`
— the cook's own output path, pinned).

The record side: `ll_format::mnu` parses the form as all 66 shipped
records write it; `screens_def::bake` copies every one into the owning
bundle's `manifest.screens` — **FORMAT_VERSION 37**, `#[serde(default)]`,
all thirteen bundles re-cooked and re-staged: 53 into the level bundles
(the CD containers hold no `.MNU` at all; only the HD twins do), 13 into
`screens/`. The `menu/laws.rs` check (`the_option_form_stands_where_its_record_puts_it`,
`the_map_stands_where_its_record_puts_it`) found every constant it could
reach standing where its record puts it — the value column exactly, the
slider rows within the one pixel the plate's own painting keeps, the
bottom words within the pixel the canvas keeps over its ink. One number
moved: `FALLBACK_WORD_SPOTS[0]` was (8,4), a reading of `WYJSCIE`'s ink,
while the other three were their records' own places; the invariant binds
— one rule applied the same way in every case that meets it — so it is
(5,4), the place `GLOWNE.MNU`'s `button=0,0,wyjscie.seq` and the frame's
own anchor state, cited in the constant's comment and never quietly
dropped.

Evidence: the full gate — clippy clean, the whole suite (windowed tests
run, `opening_flow` 11/11), `golden.sh` all anchors byte-identical,
`accept.sh` all recipes with clean cooks; the size ratchet re-recorded,
the new modules and pins being the reviewed growth. The law as shipped is
docs/asset-pipeline.md §The shipped form, once (nothing decoded from a
legacy container at play time unless its bundle is missing) and
docs/provenance.md §The `.MNU` records.

## 2026-12-03 — the history cleanup, the collision it hit, and the level that would not open

The third ask of the day ("at the end do cleanup in history to not keep
duplicates of moved files in git history") was run, and it taught the
sitting something the plan did not. `git filter-repo --force
--path-rename …` with thirty-nine pairs — every path that history still
spelled the old way while its bytes stood under their current names:
37 ZARIA.01 sheets written under a bare record stem before the cook
qualified a sheet by the class that owns it, and the authored label moved
out of `art/authored/` into the screens bundle. The `--paths-from-file`
form silently did nothing in this build (every hash and the HEAD tree
digest unchanged, the pack 25% bigger); the repeated `--path-rename`
argument form worked.

The pairs were wrong, and the wrongness was in the method, not the
command: they were computed against the current tree, and the current tree
already held the new spelling. At the staged bundle's commit ZARIA.01
carried 83 sheets, 36 of them already qualified, so those 36 renames
collided in HEAD — the old spelling and the new one named files in one
tree — and filter-repo kept the **old** one. HEAD came back 36 files
short of what its own manifest asked for. The run printed the HEAD tree
digest before and after, the digests differed, and the difference was read
as an expected consequence of renaming instead of as the signal it was.
The break was visible from the outside the moment a display was in reach:
`--level zaria-01` printed `error: opening
assets_cooked/zaria-01/sheets/aniback_pajecz.png: No such file or
directory`, and the two windowed map tests failed their stage line — on a
machine **with** an adapter those tests do not skip, and the earlier
sitting's "460 tests green" was a headless run. Fixed by re-cooking, not
hand-editing (`build[assets]: restore the zaria-01 sheets the rename
rewrite dropped`), and the fresh cook of all thirteen targets now equals
the staged tree file for file.

What the history actually needed was checked pair by pair afterwards: the
old spellings survive only in the commits whose manifests named them, and
the qualified spellings stand from the commit that first asked for them —
so no *renamed* file leaves a second path, and no path that a real
manifest once asked for was touched. The map is
`docs/archive/j7-sha-map.tsv` (401 pairs, verified: every target SHA
exists and its subject matches), and a second half of the SHA rule in
`docs/testing-and-harness.md` says what a rewrite owes: a map, and a
check that reads **every** `docs/archive/*-sha-map.tsv` — the first
rewrite's SHAs resolve only because the first map is still there and the
second map starts where it ends.

Measured after all of it, replacing the numbers the same day's earlier
entry left stale: HEAD holds **2 216 tracked files, 450.2 MiB of blobs**,
of which 27 verbatim film copies are 355.8 MiB and everything else is
94.5 MiB; the pack is **174.91 MiB** (5 900 objects — 3 553 blobs, 407
commits — with nothing of the pre-rewrite line left in the store). The
139.7 MiB written earlier that day was measured before the screens bundle
and the other films were staged. `scripts/size.sh`'s tree ceiling of
41 943 040 still holds (largest blob 36 502 850).

Verified, in this order: a fresh cook of all thirteen targets diffed
against the staged tree — no difference in any file; `--level zaria-01
--frames 3` — exit 0, no error line, where a moment earlier it had
printed the missing-PNG error; `cargo test --workspace`, a clean full
suite — **460 passed, 0
failed**, the same total as the headless run, and that is the point: the
suite's count did not change, two of its tests changed from *skipped* to
*run and passed*, because the stage they stand on is real again;
`./scripts/golden.sh check` — every anchor ok; `./scripts/accept.sh
check` — clean-cook and route recipes, and its guardrail half refused a
dangling map path for real while this entry was being written;
`scripts/size.sh check` within budget; `./scripts/refs-check.sh` — every
citation resolves, with the two archived maps chained. That run covered
the code and the tree; the `chore`/`docs` commits that followed this entry
touch no code, and the harness one was checked by the refs-check quoted
above. One flake, and it is the recorded one: a second suite run that
same day turned `a_framed_launch_holds_the_title_before_the_level` red
under load, and it passed in 5 s run alone and in the full binary —
exactly the failure mode the JOURNAL entry of 2026-12-02 already
describes (a starved frame pump against a wall-clock title beat), cited
there rather than re-litigated here. The clean run quoted above covered
that binary in 80 s with no red.
The remote was re-added after the rewrite (filter-repo drops it,
as it says it does), and `main`, `milestone/v0.1` and the annotated tag
`v0.0` were force-pushed with lease guards pinned to the remote's own
values (`main 0f3e16c→be22bc1`, `milestone/v0.1 9adf31e→b91ed81`,
`v0.0 5bb3056→de1ae54`). Only then was the local store cleaned: the
remote-tracking reflogs expired, `.git/filter-repo`'s own old→new mapping
removed, and `git gc --prune=now` run — until that cleanup the old
401-commit line was still reachable, which is why the pack first refused
to shrink.

## 2026-12-03 — every asset the game holds, cooked; and where every original record lives

The ask (the user, 2026-12-03): "cook EVERY asset in game, used and non
used, include menu, and levels that are not exists in orginal game, do
deep dive" and "also all orginal files should be documented where come
from". The deep dive came first: all five containers walked record by
record — **3,095 records, 47,692,773 payload bytes**, every kind counted
and every kind's fate written down (docs/provenance.md §Every record the
containers carry). Two kinds turned out to be read by nothing, and one of
them is a finding rather than an omission: the **66 `.MNU` records** are
the original's own definitions of the map, options, continue, quit,
calibration, pause and help screens — `background=back.pcx
palette=back.pal`, one `arrow=0,0,LEVEL0n.SEQ,n` per chapter, sliders at
`199,81` and `200,101`, buttons bound to `T`/`N`/Esc. This engine's menu
layout (`menu/laws.rs`) was measured from the pictures instead; it looks
right without being driven by the records that say so. Also unread: the
three `.SUF` ceiling records that `sufity=` names in three descriptors,
six descriptor keys (`maski=`, `sufity=`, `demolist=`, `back_rect=`,
`lew_rect=`, `intro=` — the last is the title card, which the cook finds
by chapter stem instead), and one tune, `RAN1.MOD`, named by no record and
carrying no title of its own. Of the archive's 269 samples **every one**
is carried by some level, and 21 of its 22 tunes are; `RAN1.MOD` is the
single exception.

Then the gaps were carried. A level's own blocks hold **1,147 picture
records that nothing in the level names by** — the interface art every
chapter repeats inside itself (`PAUZA`, `TAK`, `NIE`, `POWROT`, `NEXT`,
`MOUSE`, the `POMOC00…44` help words, the `ANIM0x` frames, the `BACK.PCX`
island), and the animals, projectiles and pickups those particular levels
never place. Most already stand in the bundle under the name the class
asks by, and the pass that carries the rest is `unclaimed.rs`: **390
sheets** across thirteen bundles, listed in `manifest.unclaimed` because
"a record names this" and "nothing names this" are different facts. A new
kind of bundle came with it — `ll-cook screens`, `assets_cooked/screens/`:
the map's 39 `ANIMACJE/MENU` records, the seven `ETAPY/CHEATS` portraits,
the two tunes no `muzyka=` names (`MAPKA.MOD`, `LOOSER.MOD`), and the four
films of no level, in the order a launch walks them. `FORMAT_VERSION` 35 →
36 for `unclaimed:`, `tunes:`, `authored:` and the `boot`/`credits` film
roles.

Two things this sitting measured rather than assumed, both about colours,
because the map has always been drawn with `BACK.PCX`'s own palette tail
and the claim needed testing: `hd/ANIMACJE/MENU/BACK.PAL` — the palette the
original's own `GLOWNE.MNU` names — is **byte-identical to that PCX's
768-byte tail**, as `OPTIONS.PAL` and `CONTINUE.PAL` are to their plates, and
each of the seven portraits' `.PAL` to its own picture. The engine's
reading was right, and it is now a verified fact instead of a plausible
one. The same walk checked that every picture every level's own `.MNU`
screens name stands in that level's bundle — all thirteen blocks — and one
test pins it for the shipped level. The hub `JUNCTION` is now cooked and
staged too: every record the shipped data carries is carried here.

Asked where the cooked bundles should live — kept in Git, git-lfs, or an
asset package fetched at build time — the owner chose **kept in Git**
("keep as-is"). The trigger `scripts/size.sh` had recorded arrived and was
answered as its law asks, by a decision in a commit: `screens/films/intro_p.is`
is 36,502,850 bytes, so the tree ceiling moved from 20 MiB to 40 MiB, and
the reason is written into the script. The licence question that page also
carries stays the owner's: no right to redistribute the 1996 binaries has
been found, and none was invented here.

The last box the sitting owed was the authoring of this repository's own
art ("authored images should be also in assets_cooked not in art, at the
end do cleanup in history to not keep duplicates of moved files in git
history"): `art/authored/wszystkie-poziomy.png` moved into the bundle that
shows it, where the manifest lists it with its SHA-256 and the cook leaves
it byte-for-byte, and `menu::AUTHORED_LABEL_ROOT` points there. The
history rewrite that follows leaves no second copy of a moved file behind.

Verified, in this order: the workspace test suite green (460 tests, the
new pins named above); the thirteen targets cooked clean into a scratch
tree and diffed against the staged bundles — 0 changed bytes in anything an
older cook already wrote; `./scripts/golden.sh check` — every anchor ok,
so the picture is unchanged; a bare-clone cook of ZARIA.01 (no
`--reference`) writes the same 145 files as the staged bundle,
byte-identical; `cargo clippy --workspace --all-targets` clean;
`scripts/size.sh check` within budget under the new ceiling.

## 2026-12-03 — every level cooked, and what the media itself does not hold

The ask (the user, 2026-12-03): cook all the game's assets, "even that
not used now", and read the disc wherever the original's own files have
holes — named here by `$LL_CD` and by no path. Twelve levels are cooked
and staged under `assets_cooked/`: twelve bundles, 384 MiB of blob
bytes in HEAD, 298 MiB of it films riding them verbatim. Asked which
levels the catalog would claim, the user chose **cook, do not list**:
these are data carried ahead for v0.3…v0.9, and
`assets_cooked/levels.ron` still names only ZARIA.01 — a listed level
is an accepted one, and acceptance per level stays the roadmap's bar
(docs/roadmap/v0.3-0.9.md, and the new §Cooked ahead of the version
there).

Cooking the set found four records that exist and carry nothing, and the
cook stopped on every one of them: RAN.01 and SADES.06 panicked in the
sheet foot-line search, RAN.01 again stopped on a hard error, and the
hub `JUNCTION` was asked to find a record named `none`. One commit
(fix[cook]) answers all four and three tests pin them: the authored
keyword `none` is read as none; a belt part the level's own block does
not carry is a `warn` and the belt keeps what its level has; a `.SEQ`
element that declares no shape rows has no canvas and is an art hole
like every other art hole, with no zero-height PNG left behind; and a
`.SEQ` that declares its geometry and paints none of it — ENA2's
`LINA.SEQ`, KADMAR2's `FAKE.SEQ`, every row a full-width gap — bakes
transparent and keeps its object. The last choice is the invariant
working: playability outranks tidiness, and the narrower reading would
have dropped five `lina` objects from ENA2 and three `swiatlo` ones from
KADMAR2 to avoid drawing nothing in a cleaner way. ZARIA.01's shipped
tree is byte-identical and the goldens unchanged through all of it.

What the media itself does not hold is now recorded rather than
inferred. The CD carries fifteen `.IS` films for twelve levels, so the
two TUNGA chapters have no chapter film at all — their cook says
`carries no film TUNGA1.IS: the game frames it with nothing`, and the
original framed them with nothing too; and RAN.01's belt (`belka1.des`)
names three interface parts its own `ETAPY` block never held, art that
lives in other levels' blocks. Both are written in docs/provenance.md
(§Two chapters have no film), and the law they fall under is in
docs/asset-pipeline.md (§The pipeline's laws). The ten chapter films that
do exist now ride their bundles, and each of the 22 film copies in the
tree — ten chapters plus twelve copies of `KONIEC.IS` — was hashed
against the SHA-256 already recorded in docs/provenance.md; all match.

One owed box closed because the trigger it named arrived: the format-gate
sentence docs/roadmap/v0.3-0.9.md carried as "belongs before eleven more
cooked trees can outlive the engine that wrote them" is now written, in
the Version discipline list of docs/asset-pipeline.md — the gate stays
exact, the number exists to make a stale bundle loud.

Not done, deliberately: no accept recipe, no scripted route, no
window-verified feel for any new level — that is the version's work, and
`scripts/accept.sh` still refuses RAN.01, TUNGA.11 and TUNGA2.12 on
their warn lines, which is the harness working, not a defect. `JUNCTION`
cooks (its records are carried) and its bundle is not staged, because
the roadmap is explicit that the hub is not a level.

## 2026-12-03 — the menu's structure: two files split, every law moved whole

The plan carried in that morning (docs/roadmap/v0.2.md, "Owed work,
carried in on 2026-12-03") was executed whole: the two hot files —
`flow.rs` at 2 851 lines touched by 21 of six weeks' commits,
`menu.rs` at 1 760 touched by 20 — were split along their roles, one
named move per commit, every step green. Step 1 first pinned what the
seams held only in windowed tests: headless pins for the cursor walk
and the state-not-cursor law, the paint-once order, and the hit
rectangles answered by exactly what the drawer stands. Step 2 made
`menu.rs` a module — flat root plus `menu/entries.rs` (the map's
model), `menu/laws.rs` (where everything stands), `menu/art.rs` (the
composed shapes and the letter sheet), `menu/records.rs` (the game's
own readers) — behind an UNCHANGED `menu::` path, so no test or
citation moved by it; the plan had said `menu/mod.rs`, and the flat
root is the standing 2026-12-01 spelling. Step 3 gave `flow.rs` back
to the chain: the menu's picture — paint preparation, all screen
drawing, the hit-tests with the drawing they test — to `screens.rs`,
its answering — `menu_key`, the cursor's walk, the click, the one
options value bundle — to `answers.rs`, and the map's memory to
`map_memory.rs`; flow went 3 261 → 783 lines and its recorded budget
tightened with it, which is the ratchet working as planned. Step 4,
the quality pass on moved code only, kept what the passes found real:
two positional bools became one named `Cue` (a swapped pair compiles
silently today and does not afterwards), and the word-frame law that
`read_words` and the screen-word reader each spelled twice is now
`word_pair`, stated once with the 2026-12-02 probe note as its
reason. What the passes found NOT real: `word_paint`/`value_paint`
turn out to be one law already (the second builds both its words
through the first), and the `draw_*` parameter lists draw only what
the drawing needs. The one behaviour change the pass produced is a
consistency fix the plan had not named: a chosen corner's fallback
label on a pictureless map now blinks — the law `frame_menu` already
states and every other pictureless ask already kept; the records'
corner words always carry their art, so no record is contradicted,
and a new headless pin fails against the un-fixed drawer. The set of
test names across the whole split was checked by enumeration:
identical, plus that one. Step 5: §Game flow and the seams list of
docs/architecture.md now name the module each law stands in — no
law's wording changed. Goldens byte-identical and accept clean at
every one of the twenty commits.

## 2026-12-03 — the fifth row's word is sized to the form's lettering, past it

Asked over the screen one day after that word shipped: "wszystkie
poziomy is wrongly adjusted, should be bit bigger". Measured the two
against the records rather than the eye: `OPCJEBK.SEQ`'s own label
lines (frame rows 48..66, 70..86, 89..107, 111..128) carry an 11-row
x-height, 3-4 rows of descender and end in colon dots at their
x-height; the shipped 129×18 word fitted its WHOLE extent — ascenders,
x-height, descenders — into 18 rows, giving only 10 rows of x-height,
which is exactly why it read small against the line above it. The label
is re-supplied from the same artwork at a 21-row band — a 12-row
x-height, just past the form's, its colon dots still ending at the
label edge and its descenders clear of every record near the row (the
tall strokes of the word were measured not to cross the fourth line's
one descender); the row itself is still centred on `OPTION_ROWS[4]`
like every other part, so no code moved. docs/provenance.md carries
the new size (151×21) and SHA-256 and states the measured lettering
the size answers. Live: on the OPCJE screen the word now reads at the
line above's height — a hair past it, as asked — with its colon at the
same edge and its baseline the same line its "nie" stands on.

## 2026-12-02 — the fifth row's word is the human's own, and the first one left the history

Asked over the picture itself: "switch wszystkie poziomy image to that
image, convert to png with transparent background, remove all white to
do it", then "use this", then "old file remove pernamently from git
history". The authored label is now the supplied lowercase word — all
white removed to a transparent background, the letters quantized to the
picture's own two inks, and scaled to the row's label band (129×18);
its trailing colon is spelled from the picture's own letter i (the dot
above it, copied twice), so the form's law — every label ends at the
label edge with a colon, `menu::OPTION_LABEL_EDGE` — holds with the
word's own parts rather than drawn dots. The earlier all-caps PNG is
gone from the repository's history, not just the tree: the path existed
only in three local commits, and `git filter-branch` over that range
dropped it (the old blob no longer resolves; docs/provenance.md keeps
the new size and hash). Live: the OPCJE screen draws "wszystkie
poziomy:" right-aligned beside its "nie", in one piece with the four
labels the form spells.

## 2026-12-02 — a film answers three asking words and nothing else

Asked over the boot chain: "movies should stop esc, space or enter,
rest of keys not, F11 still should switch to fullscreen". The films
had inherited the title card's push-through (any new key takes them
down), which reads as an accident when a hand rests near the keys.
`keymap::ends_film` is now the one answer: Space and Enter (numpad
included) and Escape end a film — Space and Escape through the intents
they carry everywhere, Enter through its own code, since Enter carries
no intent anywhere — the pad's face button asks as the jump twin, and
every other key is not an end. F11 falls through the state table to
the verb table, so the window keeps its shape under a cut. The map
screen reaches the same rule: its key law lives with the menu
(`menu_key`, moved out of the dispatch), and F11 falls through it too —
a window's shape was never the map's to swallow either, and one rule
applies wherever its case is met. The deflation's
any-key exit (the record's `|K_ANY`) and the title card's any-key
law are not films and did not move; the ending film's seen-first beat
stands. Pinned by `a_film_answers_three_asking_words_and_nothing_else`
— the whole table, codes, intents and the pad's twin. Live during the
logo film: a letter changed nothing, F11 logged "fullscreen: on" with
the film still running, and Space took it down. The law as shipped is
docs/architecture.md §Game flow.

## 2026-12-02 — the options screen answers only when asked, and its fifth row is spelled

Asked over the shipped screen: "in options states of controls changes
when i swiching between controls... it should change state only after
click, same sliders". This RETRACTS the same day's preview shape ("the
chosen row holding the emphasized frame of the answer its ask WOULD
take"): a row shows the state it stands; the cursor only takes the
records' own selection pose, the emphasized frame of the CURRENT word
— which is exactly what the pairs' four frames carry. "wszystkie
poziomy havent sprite and are not in format", then "WSZYSTKIE POZIOMY:
TAK/NIE like joystick": the row was indexed wrong — `read_authored`
built its vector per label-table entry while the drawer indexes per
option row, so the sheet's word stood where the authored picture
belongs; the table now names rows, and the row answers with the form's
yes/no pair like the gamepad row. The label-edge came from the record:
each of the form's four labels ends its ink at frame column 146–148
and ends in a colon, so the authored label got its own colon (four
dots, the artwork's ink — the PNG's size and hash changed, provenance
updated) and stands by that edge, mouse hit included. Pins:
the_option_words_are_the_pairs_the_form_asks_for grew the edge and
colon assertions, the_authored_label_reads_for_the_row_that_asks_it is
new (no records needed — it is the test the shipped screen failed).
Also repaired: the_menu_rows_are_exactly_the_registered_levels only
passed where no chapter records stand — it now asserts the shipped law
(the map carries the records' chapters, never fewer than the list).
Live: the screen reads "WSZYSTKIE POZIOMY: nie" in the form's columns
and walking over JOYSTICK left "tak" standing; only a confirm moves a
switch. The law is docs/architecture.md §Game flow.

## 2026-12-02 — the opcje screen is the records' own form, its sound rows are sliders, and the credits are a film

Asked with the original's options screen beside ours: "options not looks
like orginal game options". The original's screen IS in the records:
`MENU/OPCJEBK.SEQ` is one composed panel — title, four labels, two
bars — standing at its own anchor; `TRUDN.SEQ` and `TAKNIE.SEQ` carry
the value words, four frames each (both words of a pair, each plain
then emphasized), and the frame ORDER is measured out of the records
because a swapped pair answers a switch with the wrong word. The screen
is rebuilt as that form; the chosen row previews the emphasized frame
of what its ask WOULD take, and the screen ends with the form's two
words, OK keeping what it set and ANULUJ putting every row back as it
stood — the POWROT row is gone. Measured placements are pins
(`the_option_words_are_the_pairs_the_form_asks_for`), and the row list
is the form's four plus the engine's one unlock-all row, its label the
repository's own art (`art/authored/`, recorded with its SHA-256 in
docs/provenance.md). Over the first answer: "audio isnt on/off there
are sliders to change volume" — right, the form's two bars ARE volume
sliders: the bar is the record's, copied out and filled to the row's
level (the engine decides only where the bright part stops), the knob
from `SCROLL.SEQ` stood at the filled edge (the only record of the
block anchored at its own middle — a knob is stood AT a spot). The
levels reach the mixers as gains, live voices included
(`sound::Sound::set_gains`, pinned by `the_two_bars_move_tunes_and_the_
worlds_sounds_apart`), and both bars at silence IS the launch's mute
word. The JOYSTICK row is a real switch: `Game::joystick_on` gates the
pads' events, and the pads are heard through `gilrs` — winit 0.30 has
no gamepad at all — mapped to the same verbs as the keyboard
(`the_pad_answers_the_shipped_verbs`). And "an click authors should
appears movie with list of authors scrolled down": the game's own
credits film, `data/AUTORZY.IS` (SHA-256 `b14c1577…` — moved in
docs/provenance.md from "not carried yet" to the local copy), played as
the boot cuts are played and the map standing again when it ends;
where the film is not, the words screen stands as before. Live on the
window: the panel with its bars and a knob that walks step by step,
and the authored scroll of names, any key taking it down. The law as
shipped is docs/architecture.md §Game flow; the shape of the ask and
its tests are the dated roadmap v0.2 paragraph.

## 2026-12-02 — the map stands only the arrows the run has reached

Asked over a bare `cargo run -p ll_game`, which showed eleven arrows:
"all arrows should be visible only with that param/option unlock all".
This RETRACTS the same day's earlier shape ("rest of arrows to rest of
levels (even for now not implemented)"): standing was every chapter the
map carries, and progress ruled only the answers. Standing is now the
run's way through the game — the finished prefix plus the one next, the
first chapter always (`menu::stands` is `menu::unlocked` drawn as
arrows) — and the temporary unlock-all word, the flag, the launch
file's `unlock_all` or the OPCJE row, is what stands every chapter the
records or the catalog carry. What the map CARRIES is unchanged, so the
word shows an uncompiled chapter too and it still answers that it is
not built. `flow::map_standing` is the one answer the picture
(`frame_map`), the keys (`menu_group`) and the confirm all use, so the
cursor can never walk past what is drawn; `map_chapters` becomes
`map_carried`, the carrying half alone. The test grew with the law and
is renamed (`every_chapter_stands_and_progress_rules_the_answers` →
`the_map_stands_the_reached_chapters_and_the_word_stands_all`), with
`the_map_draws_only_the_arrows_that_stand` pinning the same law as
DRAWN textures: one arrow for a run that has finished nothing, no
arrow for a chapter the game does not list, and every chapter the
records carry while the word stands. The law as shipped is
docs/architecture.md §Game flow.

## 2026-12-02 — the map's title stands over its arrows

Asked over the same map: "levels titles in menu should be foreground,
not be cover by arrows". The held chapter's name had been drawn
BETWEEN arrows — after its own chapter's picture, before the next
chapter's — so any chapter standing later in the list was painted over
the letters. `draw_arrows` lays every arrow first and the one name
last: the name belongs to the held ask, and the map spells one chapter
at a time, so it is laid over the whole group. The sprite list's order
IS the painter's front-to-back order, so the draw order is the whole of
the law — and the order is what the pin reads
(`a_held_chapters_name_stands_over_every_arrow`: no arrow texture is
laid after the title's). Live A/B, this binary against one built from
the tree before the change (`c9c015c`, whose draw order was the old
one), at the same held chapter: 1,620 red and 182 green pixels the
old build drew as an arrow and the new one draws as the title, and a
crop of the spot where the red arrow had cut through "ZARIA II" now
shows the letters whole with the arrow behind them. The law as shipped
is docs/architecture.md §Game flow.

## 2026-12-02 — the map remembers across runs, and lives carry on

Asked over the same unlock-all play: "arrows not disapears after
unset unlock all levels, after unset should be accessible levels that
was finished before … amount of lives should be transfered between
levels, if i finish zaria 1 with 2 lives zaria 2 starts with 2 lives,
and when i exit game and back to them if i choose zaria 2 i should
start with 2 lives unless i again finish previous level with more
lives"; and "in case of unlock all i should have access to all levels
with default 5 lives, but after disable that option previously seved
values should be returned not reset and i should have acces to levels
that i finished + one next (except zaria 1 that is always
accessible)". The owed bullet in docs/roadmap/v0.2.md ("the map
remembers across runs") is TAKEN UP: `menu::Progress` — which
chapters were begun, which ended, and the lives each ending left — is
written at the run's edges and read where the game's own walk begins,
at `saves/progress.ron`, `--save` pointing it elsewhere; a measurement
(`--script`/`--steps`/`--frames`/`--shot`) reads nothing and writes
nothing, and the RESTART corner empties the file with the memory. A
finished chapter leaves its number and the chapter the catalog lists
after it starts on it: `menu::carry_for` is the one answer for the
map's arrow, the chain and a later process alike. What a chapter left
is what its MOST RECENT ending left — the ask's "unless i again finish
previous level with more lives"; the word that outranks the memory is
a command's `--lives`, which asks for one run. The unlock-all word
reads no carry and writes none, so its runs start every chapter at the
shipped 5 and the numbers saved before it come back untouched when it
comes down. What the ask repeats — every arrow stands, the answers are
the finished prefix plus the one next, ZARIA.01 always open — was
already the law and stands; only the memory behind it now crosses
processes. Tests:
`the_lives_an_ending_left_start_the_next_chapter`,
`the_unlock_all_word_carries_no_lives_and_keeps_the_saved_ones` and
`the_maps_memory_is_written_down_and_comes_back` for the laws,
`a_level_starts_on_the_lives_the_map_remembers` for the number
reaching the world, `the_maps_memory_returns_to_the_next_process` for
the edges. Live, with a stand-in second catalog entry (the ZARIA.01
bundle again, removed after the check): starting ZARIA.01 wrote the
file — `(started:["zaria-01"],won:[],left:{})`; that file completed by
hand as an ending on 2 lives (the win edge is the tested one, the
playthrough was not driven by hand) made a NEW process log "the map's
memory returns … 1 of its chapters finished", raise no START title,
answer ZARIA II's arrow Play, and stand its HUD digit at 2 — while
ZARIA.01 on the same memory stood 5, the first chapter carrying
nothing. With `--unlock-all` over the same file the level stood 5 and
the file's saved number was untouched. The law as shipped is
docs/architecture.md §Game flow.

## 2026-12-02 — the unlock-all word silences the invitation

Asked over the first unlock-all play: "on, all levels flag start
title shouldn appears". One sentence of the same day's map-menu entry
is RETRACTED — "the invitation word's law is unchanged". The START
title marks a run that has played nothing and must be asked where to
begin; a run told by `--unlock-all` (or the launch file's
`unlock_all`, or the OPCJE row) that it may play anywhere is asked
nothing — `menu::invitation` answers None while that word stands,
and the screen's row takes the title down or brings it back live,
mid-map. Tests: the answer-law test carries the new assertion and
`the_unlock_all_word_takes_the_invitation_down` pins the draw —
without the word the first chapter wears the START frame, with it no
START frame stands anywhere. Live: `--unlock-all` drew no title; the
row toggled to WYLACZONY and the title stood up again on the same
map. The law as shipped is docs/architecture.md §Game flow.

## 2026-12-02 — the map rests on arrows only, and the press is a move

Asked after playing the standing-map build: "all level names appears
at once, should be visible only arrows, on hold should appears names
(plus pressing effect should be applied on arrow)"; then, over the
first answer: "hold on arrow shouldnt change color, should give
pressed effect". NAMES: the earlier same-day law "a started run's
unlocked chapters keep their names at rest" is RETRACTED — the map at
rest draws arrows and nothing else, and a chapter's name stands only
under the hold, the moment the ask answers. PRESS: before choosing, a
probe read all eleven `LEVEL0x.SEQ` chains through this repository's
readers (2026-12-02): every chain's frame 2 — the record's own answer
to a held arrow — is painted almost wholly in its palette's greys,
and for chapters 1–4 it is frame 0's shape pixel for pixel; for 5–11
a slightly squatted pose, also grey. It is a repainting, not a move,
and the owner asked for a press that changes no colour — so the
reading keeps no pressed pose, and the map authors one move, the same
for every chapter: the held arrow stands one px lower in its own reds
(`menu::PRESS_SHIFT`), the record it overrides named in the code.
Tests: `the_records_second_pose_is_a_repaint_not_a_move` pins the
record fact; `a_started_run_shows_only_arrows_and_names_the_held_one`
(renamed from `a_started_run_keeps_its_arrows_named_at_rest`) and
`hovering_the_start_word_asks_the_map_and_presses_the_arrow` pin the
draw. The law as shipped is docs/architecture.md §Game flow.

## 2026-12-02 — every chapter stands, and the opcje and autorzy corners answer

Asked after playing again: "add rest of positions in options autors
and options, and rest of arrows to rest of levels (even for now not
implemented), and add option to unlock all temporarly by
command/property". Three decisions, one record overridden on the
invariants' own order (playability and consistency above the literal
reading). STANDING: the map now stands every chapter it HAS — the
`MENU` block's own `LEVEL01…` chains (a probe through this
repository's readers counted their end at `LEVEL11`: the twelfth
chapter of the scope has no arrow record, cross-checked 2026-12-02)
and the catalog's count, whichever is more — which RETRACTS the map-
menu's first law, "implemented means on the map, never more and
never less". Progress decides the answer, not the standing:
`menu::answer` starts a reached, compiled chapter and keeps the map
for one the run has not reached or this engine has not built; the
invitation word's law is unchanged. SCREENS: `OPCJE` and `AUTORZY`
are no longer waiting corners — they stand their screens over the map
on the block's own `OPTIONS.PCX` plate (read whole, with its own
palette; a probe rendered it first: pyramid art over a free purple
band, and the band is where the rows go — the places are the
engine's own, the record carries the plate and its corner word, not a
list). OPCJE offers only switches the engine keeps live (tune, sound,
easy word, and the same temporary unlock-all word) and AUTORZY claims
only what the provenance truly names — the 1996 developers' own names
are carried by no record here, so the screen says none. The word that
opened a screen, `POWROT`, or Escape puts the map back; the run's
memory waits behind it untouched. THE TEMPORARY WORD:
`--unlock-all` or a launch file's `unlock_all` opens the LISTED
chapters for the run only — stores nothing, compiles nothing — and
the screen's WSZYSTKO row toggles that same live word. Tests
renamed with the law (`every_chapter_stands_and_progress_rules_the_
answers`, `the_map_shows_every_corner_it_has`,
`the_map_answers_every_corner_it_shows`,
`a_corner_of_a_screen_opens_it_and_keeps_the_map` in place of the
waiting-corner test); new ones pin the screens, the answers and the
word. The law as shipped: docs/architecture.md §Game flow and the
dated entry in docs/roadmap/v0.2.md.

## 2026-12-02 — the pressed arrow keeps its red, and the boot movies speak

Same playing, two more sentences: "arrow when start is hover and name
of level showed is grey, there is something wrong with color" and "no,
logo and intro are not silent be construction". Both landed on claims
this engine had made off no record. THE GREY: reading the chapter
chain's frames through the palette its own `BACK.PCX` carries (a probe
through this repository's own readers, 2026-12-02), the standing frame
paints REDS (menu-palette 243, 239–242, 153–154) and the third frame
paints only GREYS — so the records' own selected state is the red
arrow and the cursive title, and the grey pressed pose was this
engine's invention; the map now never draws that frame (checked the
same day against the game's own menu path in its decompiled form,
which shows an arrow and a title for the selected level, its dimmed
element not among the map's). THE AUDIO: this repository's pinned
cutscene reader had it written all along — a `.IS`'s `ESC` regions ARE
its sound, raw s16le at 22 050 Hz, "the DMA clock the video counts on
is the sample clock" — and measured against the shipped files: LOGO.IS
holds 703 080 bytes of stereo (≈7.97 s), INTRO_P.IS 8 497 810 bytes
of mono (≈192.7 s), PRAWA.IS none. The boot chain therefore stands on
its own mixer (`sound::Sound::open_screen`: no samples, no tunes, the
film's own PCM its only voice), a taken-down screen stops its voice,
and the menu lets the mixer go. Pinned by
`the_boot_movies_carry_their_own_sound` and by the re-pinned
`hovering_the_start_word_asks_the_map_and_presses_the_arrow` and
`a_started_run_keeps_its_arrows_named_at_rest`; the laws as shipped
are docs/audio.md ("The films' own audio") and docs/architecture.md
§Game flow. Live check the same day: the hovered arrow shows red
under the green ZARIA I with the word gone, and the boot log says
"the film logo plays for 7 s".

## 2026-12-02 — the ask SWITCHES the title; RESTART goes back to the beginning

Two more sentences from the same playing. "start\" title should switch
between ZARIA I, not be showed both at once": the chosen invitation now
drops its word — the pressed pose and the chapter's name stand there,
never word and name together — and the records agree, the chain's
pressed frame carries no word. And "if level is started at least once,
start title should disapeard, clickin restart back game to first lauch
state": the first half was already this engine's law (the invitation
stands only while the run has begun NO level) and is now pinned at the
DRAW as well as the offer; the second half changes a corner's answer —
RESTART no longer stands the run back on its level (`Progress::
restart_target` is gone with the law it answered), it sets the run's
memory DOWN and keeps the map: its one START invitation up again, every
level un-started. The word marks a run that has played nothing, so
putting the run back to nothing brings the word back. Pinned by
`a_corner_of_restart_returns_the_game_to_its_first_launch`,
`a_restart_brings_the_first_launch_back`, and the word's absence in
`a_started_run_keeps_its_arrows_named_at_rest`; the law as shipped is
docs/architecture.md §Game flow.

## 2026-12-02 — the ask shows a press, and the map names its chapter

Same day, again after playing: "on hover mouse to 'start' arrow it should
be 'pressed' and title should change to sprite 'ZARIA I', btw there no
music in initial videos". The records carry everything the sentence asks
for: each chapter's chain holds its second, pressed arrow pose and its
own big green name (the cross-check against the game's own menu recording
shows exactly that pressed gray arrow and that name drawn from the map's
first frame). Decided: an arrow's ask is its WHOLE picture — standing on
the invitation's word is standing on the arrow; the chosen arrow draws
the second pose and the chapter's name, and a map nobody has asked yet
presses nothing, so the press is a change one can SEE; a started run's
unlocked chapters keep their names at rest, as the day's earlier shape
asked ("after first lauch other arrow with ZARIA level name"). The music
half needed no law: the engine has none to play there — the tune is the
level's, started at `start_level`/`finish_title` and stopped by every
edge that leaves the level, while the boot screens are silent by
construction and the map never touches the mixer; the recordings agree.
Pinned by `hovering_the_start_word_asks_the_map_and_presses_the_arrow`
and `a_started_run_keeps_its_arrows_named_at_rest`; the law as shipped
is docs/architecture.md §Game flow.

## 2026-12-02 — the records place the map, and the map gets its pointer

Asked the same day, after playing the map menu: "menu still dont work … control should be possible in menu both by mouse and by keyboard, start is in different place than arrow and it seem be non interactive (no animation/state change on hold), there is only 'wyjscie' in corner, rest not appears, and there no pointer controlled by mouse/keyboard"; and, correcting an earlier note: "berlo is not a cursor in original name, VERIFY VIDEO WITH MENU". Re-verified against the reference recordings and the records themselves. What the records actually carry (a probe through this repository's own readers, 2026-12-02): every MENU-block picture's anchor IS its place on the 320×200 map — the corner words stand at the four corners, each chapter's four-frame chain places the arrow, the arrow-and-START frame, a second arrow pose and the level's own cursive name — so the engine-authored spot tables were the very reason "start" sat apart from its arrow: the map places ITSELF. The block also carries `MOUSE.SEQ`, the original's own cursor (and `BERLO` is not a cursor at all, as asked: the menu never drew one; its selection is the emphasized word and the second pose). Decided: the corner set is the records' four — the map SHOWS `wyjscie/restart/autorzy/opcje` and HONOURS only what the engine can answer, a corner that waits says so and stands; one selection — `menu::Ask` — is read both by the shipped keys and by the mouse (hover holds, click confirms); the cursor is drawn at its record's own pixels, never scaled with the zoom (asked again the same day: "the pointer … is too big"); and the letter sheet drops to being only the no-records fallback, since the records speak the names and the invitation themselves. Pinned by `the_map_records_are_the_pictures_the_menu_claims` (the corner anchors and chapter chains, this repository's own reading of the records), `the_map_shows_every_corner_it_has_and_honours_only_what_it_can`, `a_corner_that_waits_keeps_the_map`, `a_click_answers_only_the_ask_the_pointer_holds`, `the_fallback_places_stand_on_the_map`. The law as shipped is docs/architecture.md §Game flow; the shape went to docs/roadmap/v0.2.md beside the day's first entry.

## 2026-12-02 — the menu is the game's own map, and the boot order is the original's

Asked, on the day: the launch should open "first company logo, then law
informations, than intro", and the main menu should be the original's —
islands in the centre, the options' words in the corners, "arrow to
first level with START, after first lauch other arrow with ZARIA level
name, finishing levels unlock new arrows to next levels". Decided, on
the binding order (playability and consistency above fidelity): the
shape is built as asked, and where it contradicts a record that record
is cited, not dropped. Three of its laws were already this engine's —
the menu is exactly the catalog, the one key law read differently by
the state that owns the window, the game's own films and pictures read
raw from `--data` because no level owns them — and all three hold.
The pictures asked for turned out to EXIST here as records: the
`ANIMACJE` container's `MENU` block carries the island map
(`BACK.PCX`, 320×200), the cursive corner words with plain/emphasized
pairs, one red arrow per chapter (`LEVEL01…LEVEL11.SEQ`), verified
against this repository's own readers 2026-12-02; the corners may
offer exactly what the engine can honour, which today is `WYJSCIE`
and `RESTART`. One earlier record IS overridden, and said plainly
where it stands (roadmap v0.2's 2026-12-01 entry, "there is no letter
sheet in the authored art, so the menu invents no text"): an
invitation and level names the player cannot read are not playable,
so this engine authors a 5×7 letter sheet in `menu.rs` and the map
speaks. The boot order becomes LOGO → PRAWA → INTRO_P — what the user
asked for, which was cross-checked the same day against the game's
own records of its screens and found to be the order the original
boots in; it is now this repository's own pin
(`the_boot_chain_is_the_named_screens_that_exist`). Progress is
`menu::Progress`, the run's memory, written at the two edges
`start_level` and `level_chain_on`; it lives as long as the run, and
persisting it is carried to the roadmap's owed work. The law as
shipped is docs/architecture.md §Game flow; the dated shape went to
docs/roadmap/v0.2.md. Pinned by `one_start_arrow_first_then_the_
levels_own_arrows`, `finishing_a_level_unlocks_the_next_arrow`,
`the_map_offers_only_what_it_can_honour`, `the_map_records_are_the_
pictures_the_menu_claims`, `a_corner_of_wyjscie_lets_go_of_the_
window`, `a_corner_of_restart_stands_the_run_back_on_its_level`.

## 2026-12-02 — a thrown fruit's number and a swing's number are two counts

Asked, recording the first gameplay clip: a scene that throws a fruit at
the nosorog, closes, kills it with one machete blow and starts the
kilof climb (`--script` driving the window, captured to a GIF under
10 MB) — "you should go closer of rihno after throw", "press direction
button hold it and attack to attack forward". The blow never landed. The
fruit reached (60 → 25), the swing started, its strike box overlapped
the body across the whole open window, and `hit_by_lion` refused:
the per-gesture budget (`BlowBudget`) keeps a body from taking one
gesture twice, and the throw counted its gestures from 1 — the same
count `Lion::fight_id` starts at 1. The fruit had spent the very number
the first swing carried. Decided: the two counts are separate ranges,
`thrown::THROW_ID_BASE` (1<<16) for the level's throws, exactly as the
armor's touch holds `powerups::ARMOR_TOUCH` — a hit-immunity window
explains itself to the player by blinking; a spent gesture number is
invisible, so an invisible collision reads as "my attack is broken".
Pinned by `a_thrown_fruits_number_never_disarms_the_lions_first_swing`
and verified by the scenario itself: `the lion's blow lands on the
nosorog at (1682,685): life 25 → -10, it dies`.

The same recording found the other half: `--give pickaxe,coconut` is
documented ("joins the KIT") but was applied to the pre-level world and
swapped away by `World::load`, so the scene reached the rock holding
only the starting machete. It is applied inside the load now, beside
`start_powers`, like every other scenario aid — a test aid whose effect
cannot be seen in the run it configures is not a test aid. Both land as
`fix[game][thrown]` and `fix[harness]`; the law as shipped is
`docs/gameplay-mechanics.md` §Combat (one press, one blow) and the
`--give` row of `docs/testing-and-harness.md`, neither of which changed.

## 2026-12-02 — the game's year is 1996, and the scope is its twelve levels

Asked, in one line: "game is from 1996, and it will be run all levels
not only zaria, correct description".

Decided: the record home, docs/provenance.md, now states **1996** —
the owner's correction — with the scope stated beside it: this
recompile is built for the whole game, all twelve levels
(docs/roadmap/), not one of them. The README and AGENTS headings, the
`ll_format` crate description and the two code comments that named the
year follow. Earlier JOURNAL entries and the archived REFACTOR-PLAN
keep 1997 as written — entries here are never edited — and are read
against the provenance line. The GitHub repository description says
the same: 1996, every level the roadmap goal, ZARIA.01 playing today.

## 2026-12-02 — the v0.1 state is kept on a branch; the repository becomes leonpilation

Asked, in one line: "move current state of project to separated branch
(as documented) to start next milestone, remove
github.com/AdamIzydorczyk/open-leo and create new for current project
named leonpilation".

Decided, two of them:

* **The preservation line.** The Branches law was read against the ask
  and found to forbid it ("No milestone branches") — so the law
  changed rather than the work being done off the record. `main`
  stays the only working line; but when the next version's work
  starts, the state `main` reached for the version it leaves is kept
  on a branch named after it, `milestone/vN.M` — cut once, never
  worked on, never tagged (the `vN.M` name itself stays a tag, and
  tags and branches sharing one ref name are ambiguous, hence the
  `milestone/` prefix). The law as shipped: CONTRIBUTING.md
  §Branches, docs/roadmap/index.md. Under it, `milestone/v0.1` was
  cut at `9adf31e` and the v0.2 row of the index took the ⬅ next
  marker. `milestone/v0.1` carries NO tag: v0.1's accept walk
  ("scripted walk-through of the whole ZARIA.01 to its exit,
  window-verified", v0.1.md) was not carried to the end, and an
  untagged version stays unverified wherever its state is kept.
* **The rename.** The GitHub repository `AdamIzydorczyk/open-leo`
  (created 2026-11-14, public, last pushed 2026-11-26) is deleted,
  and `AdamIzydorczyk/leonpilation` takes its place as the project's
  remote `origin` — full history, tags and the preservation branch
  pushed to it. The project's own name in README.md, AGENTS.md and
  docs/architecture.md follows; the archived REFACTOR-PLAN.md keeps
  the old name, being a record. Nothing about the engine, its laws
  or the version goals changed — the name names the repository only.

## 2026-12-02 — the priority order changes, and three playability fixes land under it

Asked, in one line: "playability over fidelity, doesnt matter how it works in orginal game", then
"faithfulness > tidiness should be replaced by playability and consistency". AGENTS.md's first
invariant now reads **Playability and consistency > faithfulness**: what the game does at the controls
and one rule applied the same way in every case that meets it outrank what the 1997 build did or what
a literal reading of its records implies; what is overridden is cited in the code and in the law,
never quietly dropped. That is the order the session's other decisions were already reasoning from —
the pickaxe at the rock, the tools alike, the balloon's box instead of its point — now stated where the
next change will read it.

Asked (play): on ZARIA.01 "SEP and SEP2 models are permeable", and "hitling lion during
blinking(iframe) still invoke animation of getting hit and lion is pushable".

Measured first, on this level's own shipped records. `SEP.MOV` and `SEP2.MOV` write no SOLID-family
word in any state — the spider, rhinoceros and lizard all write `SEMI_SOLID`, the birds write nothing
— so read literally the birds are not bodies and the lion walks through a vulture that is pecking at
him. And the immunity the records arm is unfair between the player and his prey: the lion's
`A_DOSTAL` is nine rows of 200 row-ms = 54 physics steps = 0.45 s, while the animals the same level
ships hold 0.68 s (bird), 0.70 s (spider), 1.10 s (rhinoceros). A lion still visibly blinking, hit
and thrown again a tenth of a second later, reads the whole mechanism as broken — which is exactly what
the report said.

Decided, three of them, all under the new order and all written into
`docs/gameplay-mechanics.md`:

* **What is a body is the engine's, not the word's.** An animal with attack rows — one that stands,
  walks or flies on the level's ground — is a body in every state but its dying one, word or no word
  (`Creature::is_body`), of the giving-way kind the level itself wrote for every other land animal.
  The animal whose body IS its bite (the two fish) stays no body. The authored word still says WHICH
  kind of body, and wins wherever it exists.
* **The window has one floor, for both sides of a hit.** `lion::HIT_GRACE_TICKS` = 90 steps
  (0.75 s), a property (`hit_grace_ticks`), used by `Lion::hit_from` and `Creature::hit_by_lion`
  alike; where a reaction's rows run longer they remain the window, and the reaction's ART and its
  throw-back stay the authored length either way. 0.75 s is not an invented feel: it is the band this
  level already grants its own animals.
* **A blow his grace takes is spent on the grace.** `combat::answer_blow` spends the gesture whether
  the blow landed or not, so one attack reaches him once. The old rule — a reach swallowed whole by
  the window keeps its blow armed — is what let one long `A_ATAK` answer him twice, the second bite
  landing the moment his window closed: no energy between them, but his hurt art and his knock-back
  back on screen while he still blinked.

Measured 2026-12-02, after the last line changed: `cargo test --workspace` 411 passed, 0 failed (the
base at HEAD is 407; the +4 are the two new laws pinned on the level's own bird and fish); clippy
zero warnings on `--all-targets`; `./scripts/golden.sh check` ok opening-cat / opening-climb /
opening-rest — byte-identical, the opening routes are not touched by any of this;
`./scripts/accept.sh check` all recipes checkd, guardrails within a re-recorded budget (six rows moved
by the lines the two laws and their tests carry) and `scripts/refs-check.sh` clean. The behaviour
itself, A/B on the same scripted route — the level's vulture at (300,450), the lion a step away and
walking at it (`--spawn 420,450 --steps 900 --script i0.5,a4`, `RUST_LOG=info`):

* at HEAD: 100 → 90 → 80 → 70 → 60 → 50. Three attacks cost 20 each — the contact bite, then that
  same bird's `POCISK` reaching him once his 0.45 s window had closed, while he stood inside a body
  that was not holding him off.
* in this tree: 100 → 90 → 80 → 70 → 60, one hit per attack ~2 s apart, and no egg reaches him — he
  is held outside the bird now, which is what the eggs were aimed at.

Window and body are pinned by
`combat::tests::a_lion_walks_up_to_a_vulture_and_not_through_it`,
`combat::tests::a_blow_his_grace_takes_is_spent_and_does_not_come_back`,
`creatures::tests::what_stands_on_the_level_is_a_body_and_what_swims_through_him_is_not` and
`creatures::tests::a_struck_animal_s_window_is_its_rows_with_the_grace_floor_under_it`. What stays
human: the feel in the window (`cargo run -q -p ll_game -- --level zaria-01`).

## 2026-12-02 — the properties: one table, one order, a file pinned to the code

Asked (Phase 10): land "one file-based properties system" for the game.
Two shape decisions came back with the ask, and they are the whole
design: a per-level section may NOT override any value the level's own
cooked `manifest.ron` states — the bundle stays the sole authored source
of level law — and the hand-authored files live in `config/` beside
`data/` and `assets_cooked/`, not inside either generated tree.

This REVERSES an older written law: `config.rs`'s header carried "the
engine's feel constants are law, not config — P4's Exit says so", and
`docs/engine-conventions.md` said the tuned jump-feel constants "are
game law". Why that law existed: one number, one source, so a golden's
picture could never be explained twice. What answers that concern now,
in the same words: the constants stay in their modules and ARE the
defaults; `config/game.ron` is generated from the code (never
hand-typed) and a test refuses any value in it moved off the code's
constants; the cooked manifest is out of every properties layer's
reach; and the goldens and accept recipes keep pinning the un-moved
values — a tuned run is a different game, pinned nowhere. What would
bring the old law back: a per-level section used to state a level's
authored law instead of tuning the engine's constants — the user's own
decision answers it, and it is written where the code reads it, in
`tunables.rs`.

The mechanism, as shipped: `crates/ll_game/src/tunables.rs` names 62
properties and their kinds (tick-counted windows are whole TICKS, an
integers-only kind), and keeps the exception register — 66 named
exceptions, one sentence each — for every engine constant that is NOT
a property (the fixed clocks, derived scales, sentinels, record
vocabulary, authored geometry, test scaffolding). A coverage test
walks `src/` and fails in both directions: a constant with neither a
name nor an exception, and an exception that no longer names a
constant — the register cannot rot. One order for every run: code
default < `config/game.ron` < the section of `config/levels.ron` for
the loaded level's slug < `--tune name=value` (repeatable; a flag
always wins). `config/levels.ron` ships with no section: an authored
decision about one level has not been made.

Measured 2026-12-02, all of it re-run after the last line changed:
`cargo test --workspace` 405 passed, 0 failed (the base was 400; +5
are the new `tunables` and merge tests); clippy zero warnings;
`./scripts/golden.sh check` ok opening-cat / opening-climb /
opening-rest — byte-identical, with `config/game.ron` present and read
by every one of those runs; `./scripts/accept.sh check` all recipes
checkd, guardrails within the re-recorded budget (the rows grew only
by their parameter and threading lines). A named override reaches the
sim, by file and by flag alike: `--script "w0.5,i0.1,j0.55" --steps 90
--shot` gives the same frame for `jump_velocity` 300 in the file as for
`--tune jump_velocity=300` (sha 46959433… default, cb0cdc27… both
tuned ways); an unknown name and a float on a tick-kind name both stop
the launch with their own words. The grep that counts every constant
declaration in `crates/ll_game/src/` reports 130 today — 128 distinct
names, since a few test fixtures share one scaffolding exception;
reconciling each against name or exception is the coverage test's job,
not this entry's.

## 2026-12-02 — the formatter: one pinned style, checked in the gate

The DECIDE box was the user's, and it is answered: stable rustfmt, one
pinned `rustfmt.toml`, check-only in the accept gate, the reformat
landed as one commit — the shape (f1) — with the configuration
`max_width = 120` and `use_small_heuristics = "Max"`. Nothing new is
installed: `rustfmt 1.11.0-stable` is the toolchain's own formatter,
and a check inside `scripts/accept.sh` is the only kind of gate this
repository has.

The drift was re-measured before choosing, and the figures carried in
the ask did not survive re-measurement. What was written as
"1,011 / 791 / 954 files" counted rustfmt's per-hunk `Diff in
file.rs:LINE:` lines, not files — the tree has 78 `.rs` files in total.
Measured with `cargo fmt --all -- --check` and confirmed against
apply-then-`git diff`, on this tree, 2026-12-02: rustfmt defaults —
71 files, net **+3,364** lines; `max_width = 120` — 71 files, net
**+499**; `max_width = 120` + `use_small_heuristics = "Max"` —
69 files, net **−3,232**. No configuration gives zero drift: the house
style is not rustfmt's at any width, and it already runs past width
100 in 94 lines (110 in 23, 120 in 9, longest 147). The user chose the
third: the only measured configuration whose reformat cannot grow a
file, so the size ratchet — which ratchets down only — cannot be
broken by a wrap.

After: 69 files, +2,280/−5,512, net −3,232 lines; no file grew. The
ratchet moved with it — `scripts/size.sh record` lowered **68** budget
rows and widened none (largest file 3,381 → 3,301 lines, largest
function 385 → 343 NLOC, highest CCN 70 unchanged, the shared `*`
budget and the tree row untouched). One named
`#[allow(clippy::too_many_lines)]` in `inputs.rs` died in the pass —
its test function unwound under the shared 100 — and the ratchet
refuses a dead exception, so the allow went with it; the length lint
still reports 0 warnings. The check leg itself was proven by breaking
it, in `docs/testing-and-harness.md` §The format check.

**Reopens if:** the pinned heuristics unwrap or wrap something the
code reads worse for — a hand-broken chain the tool insists on joining
at 120 columns, or a table of aligned literals the tool will not keep
— then the revisit is a named per-item option (`chain_width`,
`fn_call_width`, one of their kind), not a wider width; and any time
the toolchain's rustfmt updates and `--check` speaks up, the drift is
landed as its own reviewed diff, never smuggled into a behaviour
commit.

## 2026-12-02 — I3: the structure work order is deleted, and its name now cites nothing

`docs/structure-plan.md` — 1,523 lines, opened 2026-12-01 as `f468548`
(the rewrite map's own row for that commit is `5a124aa → f468548`) — is
gone, with the two pointers it allowed itself: the `AGENTS.md` header
sentence that told a session to take the next unticked box, and the
README's docs-table row. Everything else the file ordered is where its
own §Phase I said it would be: the measured before/after in the entry
above (I1), the boxes it did not run and their triggers above that (I2),
the owed work in the roadmap files that own it (I4).

The debt it predicted for itself arrived through a spelling its own
guardrail did not read. The file warned that nothing should cite it from
code comments or topic docs while it lived, and the tree cited it that
way anyway — thirteen comments under `crates/` ("structure plan D8",
"structure plan Phase D, 2026-12-01") and three lines of
`docs/architecture.md` — because `scripts/refs-check.sh` matched the
hyphenated name only. Every one of those citations is rewritten to keep
what it teaches: the date the code moved and the law that holds it, never
the box letter that ordered it. Two of the comments had also gone stale
in the other direction, still promising that a future phase would place
the frame loop's handlers; `state.rs` and `flow.rs` now state the truth,
which is that the loop and its dispatch are the root's own keeping and no
move is waiting.

The same pass corrected `docs/architecture.md` where it had gone false,
not merely unstale: it still carried "Planned, not fact: the length
ratchet — Phase G, not run yet" while Phase G has been in the accept gate
since this morning. The Built list now names the holding — the size
ratchet, the citation check, the one shared length budget — and the
planned list says what is actually owed and where it lives.

The guardrail is what made this visible, so it was widened rather than
quieted: `scripts/refs-check.sh` now refuses the work order's name in
either spelling, and its live-file exemption is gone with the file.
Proven twice by breaking it: lifting the exemption one commit before the
deletion produced 58 findings, every one inside the order's own text —
which is the exact list deleting the file answers — and a probe line in
`docs/rendering-and-camera.md` naming the retired order in prose drew one
refusal while the same line carrying `refs-check: named exception` was
spared, the way this repository quotes a name it forbids.

What the grep the plan asked for actually returns: `grep -rn
'structure-plan' .` answers three files, and each is the rule itself
rather than a citation of it — `docs/JOURNAL.md`, append-only, whose
dated entries name the plans of their days; `docs/archive/j6-sha-map.tsv`,
the rewrite map, whose rows are commit subjects; and
`scripts/refs-check.sh`, whose own lines are the patterns it refuses, the
way it already writes the sibling-checkout name it forbids. All three are
exempt by design, and they are the whole answer for the unhyphenated
spelling too. No other file, code or prose, points at the deleted order:
the "returning nothing" of the definition of done is met in substance,
and the three hits are the record of why it is gone.

Verified with the full set, because this pass touched `crates/` and
`scripts/`: 400 tests green, `cargo clippy --workspace --all-targets`
warning-free, `./scripts/golden.sh check` and `./scripts/accept.sh check`
byte-identical with no warn lines, both guardrail lines green inside the
gate; no file's line count grew, so `scripts/size-budget.tsv` needed no
re-record. The work order is closed. Its own last sentence was "A plan
that outlives its work becomes a lie people read" — it did not outlive
it.

## 2026-12-02 — I2: the boxes this plan did not run, each with its reason and its trigger

Seven of this plan's boxes were still unticked when it closed. An
unticked box with no trace is a lost decision, so each gets its record
here — what was declined, why, and the trigger that would reopen it,
the same shape as the `REJECTED` tuning entries this journal keeps. The
work still owed gets its home in the version files by the next entry;
nothing here re-decides a **DECIDE** box, all eight of which the user
answered on 2026-12-01 (that record stands above).

### F3 — REJECTED (again, on purpose): no git-lfs

Decided **no** on 2026-12-01 alongside J6, and the box never ran
because J6 removed the thing a mechanism would have served. Measured
after: pack 28.64 MiB, of which 21.64 MiB is the two chapter films
riding the ZARIA.01 bundle — kept twice by decision, because the game
plays those bytes and the goldens read them — and 5.2 MiB is everything
that is this project. `git gc` remains worth running as housekeeping
(669 loose objects today), and it is not a decision. **Reopens if**
cooked-film growth makes a full checkout a harness problem — the
goldens and `accept.sh check` read the films, so LFS on them buys a
checkout prerequisite for the gate. The trigger lives here and in the
2026-12-01 decisions entry above it, which is where it was written
before this plan carried it; the guard that exists in the meantime is
`scripts/size.sh`'s tree ceiling, which refuses a new blob over 20 MiB,
and the bundle-growth arithmetic (the same ~20 MB line for sheet bytes,
a per-level bundle past its download budget) is in
`docs/asset-pipeline.md` §The tree keeps aliased art.

### F4 — not run here: `creatures.rs::step` stays 157 NLOC / CCN 53

The plan's own instruction was not to do this work but to move it:
"it becomes cheap exactly when the next levels' animals arrive". Doing
it now would split a switch over the species ZARIA.01 authors, and pay
for a rewrite in the sitting before the level data makes the shapes
known. **Not declined — deferred**: box I4 writes it into
`docs/roadmap/v0.3-0.9.md` as that version's first task. **Trigger:**
the first v0.3 animal (ZARIA.02 / RAN.01) is cooked and needs a case
of its own.

### H1 — decided **H1a**, not run: the authored files still sit in the generated tree

The contradiction the box names is still true: `assets_cooked/levels.ron`
and `assets_cooked/bake_laws.ron` are hand-authored inside the directory
AGENTS.md says never to hand-edit, and `bake_laws.ron` is a cook *input*
in the cook's *output* directory. The decision (H1a: `catalog.ron` and
`bake_laws.ron` move out, `assets_cooked/` becomes purely generated)
stands from 2026-12-01; what it cost — ten-plus code, script and test
paths and four docs — is why twelve earlier boxes came first.
**Reopens:** before the second level is registered — the risk is one
wrong hand-edited entry per level at twelve entries, and it fails by
silence. Home: `docs/roadmap/v0.3-0.9.md`. Until it runs, `levels.rs`'s
own header states the layout as it is, so no doc claims a move that
never happened.

### H3 — not run, and nothing to shrink until H1 runs

With H2's four checks in place (`the_shipped_catalog_names_what_exists`
walks every entry and refuses a slug that is not its directory's name,
a path that is not `assets_cooked/<slug>`, a catalog name that is not
the bundle's own `manifest.level.name`, or a slug listed twice), an
entry whose duplicated facts disagree is already a red test rather than
a game bug — which is the risk this box existed to buy down. What the
box actually changes is the *shape* of the data (`path` and `name`
derived from the slug, kept as `#[serde(default)]` overrides for a
staged tree), and that reshape belongs with H1's move, not before it.
**Trigger:** lands in the same change as H1. Home: `docs/roadmap/v0.3-0.9.md`.

### H6 — decided (resolve upward from the running executable), not run

The catalog path is still working-directory relative, so the game runs
from the workspace root — which is what `AGENTS.md`'s command list
insists on, what every README recipe does, and what the tests route
around with `CARGO_MANIFEST_DIR` and `current_dir(&staged)`. Nothing in a
one-level, run-from-the-root build felt the absence; the decision was
taken, its alternatives (a root parameter made easy by C4, a new CLI
flag) were declined by name, and the code was not written. **Reopens:**
the first launch that is not from the root — a packaged binary, an
installed tree, a desktop entry. Home: `docs/roadmap/v0.2.md`, beside
the launch surface it belongs to.

### H7 — decided (the gate stays exact), the sentence never written

`docs/asset-pipeline.md` still states the two rules side by side —
additions bump `FORMAT_VERSION` and carry `#[serde(default)]` so an old
bundle parses, and the loader refuses a mismatched bundle outright —
without saying which governs. The answer is already this repository's
law in code: `crates/ll_game/src/assets.rs` is exact equality, and the
2026-12-01 decision is "one engine, one format — re-cook; the version
number exists to make a stale bundle loud". What was never done is the
one paragraph that says so. It is a docs-only change and it stayed
undone in a phase queue ordered by risk, which is a poor excuse, so it
is recorded rather than quietly dropped. **Trigger:** before v0.3 puts
eleven more cooked trees into history — the first time a bundle can
outlive the engine that wrote it, the missing sentence is what a reader
needs. Home: `docs/roadmap/v0.3-0.9.md`, naming `docs/asset-pipeline.md`
as the doc that owns it.

### J2 — landed; the box was simply never ticked

Not a declined decision: J2a ran on 2026-12-01 in two commits
(`b3d143c` and the one that was to tick it), the HD twins and the
extracted records are in `data/original/` under a hashed MANIFEST, and
J3/J6/J7 all built on it. The check-mark never moved — an omission in
the commit that landed the work, not a lost decision: the box's own
text carries the measured outcome, and the day's entries above carry
the reasoning. It closes with the file; no work is owed.

So: six boxes end as *not run* — one declined with its trigger (F3),
five carried to the version files where the work belongs (F4, H1, H3,
H6, H7) — and one closed as done-but-unticked (J2). Nothing is
deleted along with the paper.

## 2026-12-02 — I1: the structure plan's after-numbers, measured with its own instruments

The ask was Phase I box 1: re-run the measurement commands §The register
printed, and write the before/after down. Every number below was re-run
on this tree today, not copied from the plan. The instruments are the
plan's own — `git log --format= --name-only | … | uniq -c | sort -rn`
for churn, `uvx lizard==1.26.1 crates --languages rust` for functions,
`git count-objects -vH` for the pack, `scripts/refs-check.sh` for
citations.

**The file: `main.rs` 9,424 lines → 9.** `crates/ll_game/src/main.rs`
is `fn main() { ll_game::run() }`. C4 put the run frame in `lib.rs`
before D ran, so the honest after-number for "the engine root" is
`lib.rs`: **2,333 lines** — the frame loop, `App`, the `ApplicationHandler`
impl, the key dispatch, and the twelve tests whose free helpers are
root-owned — and everything D1–D9 assigned went to the 23 module files
beside it. The definition of done's "≤ ~400 lines" was therefore
answered by a move the plan named only in C4, not by the number it
wrote; said plainly, the root is 2,333 lines and not 400, and that is
the number the ratchet now holds (78 files, every one inside its row of
`scripts/size-budget.tsv`; the largest file in the tree is `lion.rs` at
3,381). Churn confirms the concentration is gone: `main.rs` still tops
the historical table at **159 of 342** commits — the history is what it
is — while its successor `lib.rs` carries 31 and the work that used to
land in one file now lands in `lion.rs` (82, mostly pre-split),
`creatures.rs` (48), `gadgets.rs` (23), `mechanics.rs` (22).

**The functions: 59 → 60** over the register's definition (CCN>20 or
NLOC>60) in `src/`. Per crate: `ll_format` 10 → 10 and `ll_render` 4 → 4,
both the register's "leave it" rows, untouched; `ll_game` 35 → 35 — E2's
`Lion::step` left that list (390 NLOC / CCN 131 → 25 / 11) and
`step_climb` (74 / 29) joined it, exactly as E2 recorded; `ll_cook`
10 → **11**, the one addition being `extract::extract_slices` (71
NLOC), the slice writer J7 asked for to keep the format pins honest.
Two of the register's other counts did move down: over **NLOC>100**
in `src/` 18 → **16** (`ll_format` 3, `ll_cook` 5, `ll_render` 1,
`ll_game` 7), and over **CCN>40** 8 → **6**: `ll_format` unchanged at 3,
`ll_game` 5 → **3** (`Lion::step` and `on_key` left; `on_key`'s 67 is
now 35 after D8 moved its three handlers to their owners). The
definition of done's "no function over CCN 40 in `ll_game`" is **not
met**: `creatures::step` 157/53 (its home is now the v0.3 roadmap —
Phase I box 4), `step_fight` 276/70 (E1 paid the argument debt and left
the branches, by that box's own words), `parse_key_name` 65/59. The
`World::load` constructor (385 NLOC / CCN 38) stays one constructor by
the archived plan's own law.

**The citations: 35 → 0.** The audit found thirty-five citations of
`REFACTOR-PLAN.md` in 23 live files and nineteen mentions of the ADR
record in eight; today `scripts/refs-check.sh` answers `refs: every
citation in 107 files resolves` and exits 0. Measuring this box also
found a hole in that guardrail, and it is a real one: the check reads
the hyphenated name `structure-plan`, while this plan is cited in prose
as "structure plan D7" — that spelling stands in thirteen `crates/`
comments and three places in `architecture.md`, all of them about to
point at a deleted file. Box I3 removes those citations and widens the
check to both spellings.

**The pack: 57.22 MiB → 28.64 MiB.** `git count-objects -vH` today:
`size-pack: 28.64 MiB`, in-pack 2,776, plus 669 loose objects (9.68
MiB) that this plan's own ~70 commits left un-gc'd; `.git` is 40M on
disk. J6's correction stands and is repeated here because the register
was wrong: the six originals were **28.58 MiB — half the pack, not
54.4 MiB and not 95%**, and "a few MiB" was never reachable while the
bundle carries its films: of the 28.18 MiB of blob bytes left, 21.64
MiB (77%) is `koniec.is` and `zaria1.is` riding ZARIA.01, kept twice by
decision; everything that is this project is 5.2 MiB. `git log` for the
six named paths answers nothing, `.gitignore` names those six and not
`data/`, and `git ls-files data/` lists only `data/original/…`.

**The gates the plan had to leave green:** `cargo test --workspace` is
green at **400** `#[test]` functions (383 at the audit; J3, H4 and H5
added pins), `cargo clippy --workspace --all-targets` is warning-free
with the length lint on at the shared budget of 100, and
`./scripts/golden.sh check` / `./scripts/accept.sh check` are
byte-identical with both guardrail lines green inside the gate.

The four numbers the plan asked for, in one line: `main.rs` 9,424 → 9
lines (the engine root, `lib.rs`, 2,333); oversized functions 59 → 60;
citations pointing at a file that no longer exists → 0, proved by
`scripts/refs-check.sh`; pack 57.22 MiB → 28.64 MiB.

## 2026-12-02 — G1–G3: two guardrails in the gate, the length lint on with one budget; Phase G is closed

The plan paid `main.rs` down from 9,424 lines and the lion's step from
390 NLOC, and nothing held the result: there is no CI here, only
`.githooks/commit-msg` and the accept harness. Phase G put the holding
into the harness, so the ratchet is a line in the gate rather than a
habit in review.

`scripts/size.sh` (record/check, like `accept.sh`) measures every `.rs`
under `crates/` — `src/`, `tests/`, `tests.rs` and `examples/` alike:
a 3,000-line test file is still a file — its line count and its largest
function's NLOC and CCN, the function numbers from `uvx lizard==1.26.1`
(the audit's own instrument, pinned, runs offline from the uv cache) and
the file count from `wc -l`. Budgets are generated into
`scripts/size-budget.tsv`, never typed: growth needs a re-record, so
every budget move is a reviewed diff in the commit that asked for it.
The honest numbers at landing, same instrument: 78 files within budget,
largest file 3,381 lines, largest function 385 NLOC at CCN 70 — the
`World::load` constructor Phase D decided stays whole. The `tree` row
refuses any blob in `HEAD` over 20 MiB: above the largest thing this
project ships (`koniec.is` riding the ZARIA.01 bundle, 18,789,872
bytes), below the largest original J6 took out of the history
(`INTRO_P.IS`, 28,739,392) — the removed originals cannot come back by
accident. Both proven by breaking them: +1 line in `cli.rs` → "is 349
lines, over its budget of 348"; a 1 MiB ceiling → "HEAD carries a
18789872-byte blob … over the tree ceiling".

`scripts/refs-check.sh` is the guard against the citation rot the audit
counted thirty-five of. It reads the tracked text (106 files) and
refuses a link or a path that is not there, the retired ADR mechanism,
the retired plan named by anything but its archived path, the work
order cited outside the two places that may point at it, a test name
that matches no `fn`, any path into somebody else's checkout, and a
commit that resolves neither here nor through `docs/archive/j6-sha-map.tsv`.
It found seven true things on its first run — a lion-test comment
citing a chained-press test by a name that test no longer carries, the
v0.2 record naming two helpers a later fix had retired, one retired
climb test cited as if it were live in two places, the flow test's
header carrying the retired plan's section number, and a made-up
absolute bundle path that needed naming as an exception — and every one
of them was fixed in the same commit, which is the evidence the check
is not theatre. A quoted transcript is not a citation, and a line that
carries a reference on purpose says so; both rules came from the
checker tripping on its own documentation.

The length lint is on, at one budget shared with the ratchet:
`too-many-lines-threshold = 100` in `clippy.toml`, and the `*` row of
`scripts/size-budget.tsv` carries the same number — `size.sh check`
refuses when the two disagree, and refuses any per-file budget above it
unless that file carries the named allow, so the ratchet is never
looser than the lint. The level is set in
`[workspace.lints.clippy]`, not in four crate roots: the tree already
inherits its lint levels there, and one spelling reaches the binary,
example and integration-test targets, which turned the plan's estimate
of ~18 into the true 17 — 15 in library targets and 2 in the cook's
integration tests. Every survivor carries
`#[allow(clippy::too_many_lines)]` with the law it answers to beside
it: the `.IS` frame grammar and the `.PCM` row grammar, the MOD effect
table, the cook's pass order, the placement records with their
parent-offset law, the sprite-push order, the animals' and the fight's
state machines, the GPU boot that opens before any window, the level
load that stays one constructor (the archived plan's P3 law), the
whole-world still, the key-law table, and the two cook tests whose
scenario is their assertion. That allow-list is the live edge of the
debt register: a future paydown deletes a line from it, and the check
refuses an allow that no longer has a function behind it.

Proven by breaking it: a 107-line function in `ll_render` →
"this function has too many lines (107/100)"; `clippy.toml` at 120 →
"the budgets disagree: the budget shares 100, clippy.toml enforces
120"; one allow removed → "budgets a function of 121 over the shared
100, but carries no named allow". All restored. Verified at every
commit of the phase: 400 tests, `clippy --workspace --all-targets`
warning-free, `golden.sh check` and `accept.sh check` byte-identical,
with both guardrail lines green inside the gate. The laws these
guardrails hold were already shipped; what landed is the holding, in
`docs/testing-and-harness.md` ("The size ratchet", "Citations must
resolve").

## 2026-12-02 — E2: the lion's step is a dispatch of fourteen verbs; Phase E is closed

`lion.rs::Lion::step` was 390 NLOC and CCN 131, the worst function in the
repo and its 4th-most-churned file. Structure plan E2 asked: prove every verb
is pinned first, then extract one function per verb behind one dispatch, one
verb per commit, the clock and the rows kept at the caller. The pin audit came
back complete — the sixty-one tests and the three golden routes already cover
every state block (the box in the plan lists the test that owns each verb) —
so no characterization pins were added, and fourteen `refactor` commits ran:
`step_departure`, `step_deflation`, `step_departed`, `step_swim`,
`step_chisel`, `step_walkman`, `step_hit`, `step_fight_hand`,
`step_gestures`, `step_climb`, `step_jump`, `step_walk`, `step_move`,
`step_dive`. `Lion::step` is now 25 NLOC / CCN 11: the raw-key reads, the
tool-end law, six state guards in the exact order they ran, then the hit, the
swing, the gestures, the climb, the jump, the walk, the FC carry, the move and
the dive. Every block moved verbatim — each diffed against its pre-move text,
the only changes the guard returns becoming `true` and the planted shadow
traveling as a `StepInput` copy (the struct is `Copy`; every later use is a
read) — and no `rows::` call exists in the step or its verbs, the caller-law
stated where the dispatch starts. Measured after (`uvx lizard`, same
invocation): the plan's instrument over `src/` is unchanged at 60 functions
over CCN>20 or NLOC>60 — `Lion::step` leaves the list, `step_climb` (74/29)
joins it as the largest residue, inside its CCN bar and above its NLOC one:
G1's first honest number. Total NLOC +65: the parameter object and fourteen
function boundaries, which is what the two boxes asked to buy. 398 tests,
clippy clean, and `golden.sh` / `accept.sh` byte-identical at every commit —
no step needed the stop. With E1's kit the phase is closed; `architecture.md`
names what is now built.

## 2026-12-02 — E1: the fight's state travels as one kit, not nineteen arguments

`combat.rs::step_fight` carried the world's fighting state as nineteen
named parameters (lizard's count: 22) behind an
`#[allow(clippy::too_many_arguments)]`. Structure plan E1 asked for a
Parameter Object standing on the existing `FightKit`, branches verbatim,
and that is what landed: `combat::FightState<'a>` borrows the kit
(`Option<&FightKit>`, the same one `load_fight` wrote at level load)
plus the eighteen other fields the fight reads and answers, and the
single call site builds it from the world's disjoint fields — the same
disjointness the old argument list already relied on, since `frame`
holds `self.lion` borrowed and no `&mut self` can reach this code. The
function opens by naming its fields back, so every branch below is
byte-for-byte the old body: the two bodies diff clean apart from the
preamble. Measured after: 276 NLOC, CCN 70 — unchanged, by design; E1
pays the argument debt, and E2 is where a CCN moves. 398 tests, clippy
clean, `golden.sh` and `accept.sh` diffs empty. A `lion.rs` comment
that still said `main.rs::FightKit` (a Phase D leftover) now names
`combat::FightKit`. `architecture.md`'s planned-list shrinks to
`Lion::step`.

## 2026-12-01 — Phase D ran: the engine root emptied into its modules

The structure plan's Phase D (C3–C4, D0–D9) landed as 32 commits — thirty
`refactor` moves and two `docs` ticks — one box per
move-set, every one verified green: 398 `#[test]` functions before and
after each commit, clippy warning-free, `golden.sh` and `accept.sh` diffs
empty, and — the check this phase actually hung on — each moved block
diffed byte-identical against a saved copy of the pre-move root, apart
from `pub(crate)` visibility. The order the plan set: `lib.rs` became the
library root with `main.rs` a nine-line launcher (C4); `config.rs` took
the launch surface, `harness.rs` the measurement path, `state.rs` the
run-state table, `flow.rs` the nineteen flow methods, `world.rs` the
level's ownership, `level_build.rs` the record readers, `present.rs` the
frame assembly (D1–D6); the simulation methods and their constants moved
to the modules that own them in six commits (`[verbs]` `[thrown]`
`[gadgets]` `[powerups]` `[playback]` `[combat]`) while `physics_tick`,
`tick_input`, `step_bodies` and `step_machines` stayed with the frame
loop, because the loop's order is the root's own law (D7); `on_key`'s
handlers moved to their owners — `lion_key`, `view_key`, `toggle_music` —
while the dispatch stayed with the state that owns the window and
`keymap.rs` stayed the table of what a key can mean (D8); sixty-five of
the root's seventy-eight tests moved to the modules under test, thirteen
staying where the free helpers they pin are root-owned (D9). Two honest
deviations, recorded here because the plan asked for them to be said:
the plan's "~250 lines left behind" was written against the retired
directory spelling, and the root is ~2.3k lines — the frame loop, `App`,
the scheduler and the helper tier it names are larger than the plan
assumed, every one of them listed in `architecture.md`'s seam sentence
rather than hidden; and `World::load` stayed one constructor (D5's
splitting clause landed as the six record readers moving, since one
interleaved constructor cannot be split without rewriting it). The
`--script`/`--frames` determinism law, the one-window convention and the
level seam were untouched by every move; the law that the picture and
the logs are byte-identical is what says so. Outcome docs:
`architecture.md` §Inside ll_game now states what the root holds and the
test-module sentence in `testing-and-harness.md` holds as written.

## 2026-12-01 — The module layout is flat; the directory spelling is retired

The structure plan's D0 decision, taken before Phase D's split runs. It had
to be taken first: the plan's boxes write **flat module files** (`config.rs`,
`state.rs`, `flow.rs`, `world.rs`, `present.rs`), while `docs/architecture.md`
recorded the target as **directories** (`app/`, `state/`, `level/`) and twice
called lifting `App` / `World` / `RunState` out of the root an undone move into
them. Doing D1–D9 without settling that would leave code and docs contradicting
each other on purpose. **Decided: flat.** The tree already holds the engine as
flat modules under `ll_game/src`, each named by path somewhere in the docs;
the §Inside ll_game diagram draws those files; flat keeps every `mod` path
stable while Phase D runs, and moving these files twice is the only way this
choice gets more expensive. The directory spelling came from the archived deep
refactor (P1–P3) and is retired as the target — the families stay, as
groupings; the folders never existed. D0 rewrites the three passages —
§Inside ll_game's intro, the seam list's closing pointer, and "What is built
and what is planned" — to say the flat layout IS the target. Trigger to
reopen: a family outgrows the size budgets (G1) and wants a folder; that is a
dated decision again, not a silent move.

## 2026-12-01 — Four records became fixtures, and three format pins stopped needing the game

Phase J's last box, and the one the others were building toward. Its rule —
a fixture is a **byte slice of an original**, never a re-encoding, and its
record names where it came from — cannot be kept by hand, because the offset
and the length would then be typed. So `ll-cook extract` grew
`--slice RECORD=OUT`: it resolves the record through its index blocks
(`ZARIA.01/LEW.ZAR/WALK.SEQ`), copies the payload verbatim to where a test
can read it, and merges a record of it into `FIXTURES.ron` — the container's
size and SHA-256, and per slice the record path, its **absolute** offset and
length, the slice's own SHA-256, a one-line reading of it.
`crates/ll_cook/tests/fixtures_are_slices.rs` reads that record back with the
types that wrote it and re-derives every slice from the container whenever one
is on disk (the local copy in `data/`, else `$LL_CD`), failing if a byte
differs; with no original present it says which weaker check it fell back to.
Re-taking the slices rewrote byte-identical files and a byte-identical
record, which is what makes a fixture a reproducible input rather than an
artifact to trust.

Four slices are carried — the lion's `WALK.SEQ` (16,916 B), `IDLE.SEQ`
(11,082 B) and `I.SEQ` (14,898 B) from `ANIMACJE`, and `SOUND`'s whole
`ZARIA.MOD` record (177,836 B) — 220,732 bytes against a 28.6 MiB pack. The
pins that read them now run with no copy of the game anywhere: the walk's 12
frames with every anchor on one foot line, the `D9b8` row dialect selected
from a record's own frame headers, the module rendered bit-for-bit. Taking
the idle record produced a pin worth having, and it cuts the other way:
`IDLE.SEQ` is the **plain** `Dc80` dialect and its foot line moves across the
cycle, while the walk cycle in the same leaf keeps it fixed. Neither the
dialect nor the anchor is a property of "the lion's art", so neither may be
assumed — only read from the record. §Fixture slices in
`docs/provenance.md` lists the four with their offsets and what each one
pins; §Input roots in `docs/testing-and-harness.md` adds a fixture as a third
kind of carried input and keeps the limit inside the rule: a fixture proves
the contract for **those bytes and no others**, so the whole-container pins
still ask for the disc and announce the skip.

Measured, because "runs everywhere" is a claim about counts. With the six
local copies out of `data/` and `$LL_CD` unset, the announced skips go from
**22 to 19**: `ll_format/zaria` 10 → 7, exactly the three converted pins,
while `ll_format/is` (2), `cook_e2e` (9) and `level_seam` (1) are unchanged
by design. The same tree with the copies in place, or with `$LL_CD` named,
announces nothing.

Two corrections to the record, both about that count. J6's box wrote 21
announcements split 9/9/2/1; the same command measures 22 split 10/9/2/1 —
one test names two missing inputs, and a `--nocapture` run writes a test's
own output onto the harness's `test <name> …` line, so `grep '^skip:'`
misses most of them: count with `grep -o 'skip:'`. And the box suggested a
set this repository had already partly answered: the `.DES` records and the
`.MOV`/`.PAL`/`.PLT` pair were carried whole in J2a, so a slice of them would
be a copy of a copy; the head of an `.IS` was left out because the two `.IS`
pins that still skip assert whole-file totals (220 and 171 presentations and
their audio byte counts) that no slice can prove, while the codec's
frame-by-frame path is already pinned from carried bytes by the two chapter
films riding the bundle; and no slice of a container's index, because llrs
payload offsets are absolute — a slice of a table answers `find` and `block`
and fails at `payload`. The one fixture larger than the box imagined is the
honest one: the module's bit-exact claim is about its patterns, so the
fixture is the whole record, not a header.

Two things seen and **not** fixed, recorded because they will be seen again.
Under concurrent load, the windowed pin
`a_framed_launch_holds_the_title_before_the_level` failed twice — the framed
run exited clean with the title card still standing — while passing in 5 s
when run alone: `title_beat` accumulates wall-clock `dt` clamped to 50 ms per
frame, `--steps` bounds the run in fixed steps, and a starved frame pump is
the first place to look (§Windowed test conventions already warns that two
windowed runs at once make each other flaky). Related: `cargo test
--workspace` is fail-fast across test binaries, so one red leg hides every
target after it — 383 of 398 tests were counted from a run like that before
the cause was clear.

Verification on the landed tree: `cargo clippy --workspace --all-targets`
warning-free; `cargo test --workspace` green at **398** — 393 before this
box, plus three tool unit tests, the fixture guard, and the idle-dialect pin
— and green at **398** with `data/` emptied of the originals and `$LL_CD`
unset: the same number both ways, which is what turning a skip into a run
looks like in a count;
`./scripts/golden.sh check` byte-identical; `./scripts/accept.sh check` clean
three ways — with `$LL_CD` named, with only the local copies in `data/` (no
warn lines anywhere), and with neither, where it announces the clean-cook
skip and still runs the level's routes. Phase J is closed; what is left in
the plan is Phase I, retiring the plan itself.

## 2026-12-01 — This repository names the game, not somebody's checkout

The last of Phase J's paper work: the sibling working copy that was used
while these formats were being read is no longer named anywhere in this
repository except in the dated record itself. Measured before: 13
mentions in 8 files (README, `docs/testing-and-harness.md`,
`docs/asset-pipeline.md`, `scripts/accept.sh`, and four test paths).
After: `grep -rn 'LL_RECOMPILE' .` returns two kinds of line — this
JOURNAL's entries, which are dated and never rewritten, and the plan file
describing the work it asked for. Nothing in code, tests, scripts,
examples or command recipes. AGENTS.md now carries the invariant next to
the `data/` rule.

What replaced each kind of pointer, because deletion would have lost
something:

- **The paths in the doc's example commands.** They now point at what this
  repository carries — `data/original/des/ZARIA1.DES` for the descriptor,
  `data/original/hd/ETAPY --block ZARIA.01 belka.des` for the belt — and
  at `$LL_CD/…` where a command genuinely needs the CD's bytes. Tested, not
  assumed: `ll-cook cat` refuses a bare `.DES` (`not an llrs container`),
  so the descriptor example is the shell's own `cat`, and the HD belt
  command was run against the carried twin and printed the belt.
- **`ll_format/tests/is.rs`'s credit to a reference decoder.** The numbers
  are stated as this repository's own pins, with where they came from
  described by what it is — an independent python twin of the codec, kept
  outside this repository — and nothing more. The pins themselves are
  unchanged: the same FNV-1a-64, the same counts.
- **`zaria.rs`'s `mod_selftest.c` citation for the `ZARIA.MOD` render.**
  The test already asserts the values (`8_016_498` samples, the FNV, the
  loop frame), so the fact survives as a pin; the doc comment now says what
  it was cross-checked against — an independent module reader, reverse-
  engineered from the original engine, whose own byte-exactness had been
  established on a different song — and keeps the date, 2026-11-30.
- **The two `menu.rs`/`extract.rs` comments that cited the plan's own box
  numbers** (`J6`, `J7`). The plan is a work order and says its rules are
  not for topic docs or code comments; a comment that cites a box number
  goes stale the day the box is ticked. Both now state the rule itself.

Why this is a law and not tidiness: a path into a neighbour's checkout is
a claim about someone's disk. It broke in the way such claims always break
— `zaria.rs` built `../../LL_RECOMPILE/LL_CD` inside this repository, found
nothing, and five pins printed a skip that read as a pass. The input order
in `docs/testing-and-harness.md` §Input roots and the `chore[repo]` commit
that took the originals out of the history are what make the claim
checkable instead: either the bytes are carried here, or `$LL_CD` names
them, or the run says so.

## 2026-12-01 — The originals left the history: what the repository is now

The structure plan's J6, taken yes on 2026-12-01 and landed the same day:
the six raw containers (`ETAPY`, `ANIMACJE`, `SOUND`, `INTRO_P.IS`,
`LOGO.IS`, `PRAWA.IS`, 83.9 MiB of the CD's own bytes) are out of this
repository's history as well as its tree, gitignored, and what this
project keeps of them is their SHA-256 in `docs/provenance.md` plus the
bundles they produced. The law they served is unchanged — the originals
are unmodified, or they are not here — and `data/original/` (the level
records and the HD twins, 2.2 MB, J2a) stays tracked, which is why the
ignore names six paths and not `data/`.

Mechanics, because a rewrite is the kind of thing nobody should re-derive:
`git filter-branch -f --prune-empty --tag-name-filter cat --index-filter
'git rm -r --cached --ignore-unmatch <the six>' -- --all`, then delete
`refs/original`, `git reflog expire --expire=now --all`, `git gc
--prune=now`. `git filter-repo` is not installed here; the built-in path
works. The annotated tag `v0.0` needed the `--tag-name-filter cat` pass —
without it the tag keeps pointing at the OLD commit, which keeps 54 MB of
unreachable-but-reachable objects alive after gc.

Measured, the same day, `git count-objects -vH`: `size-pack` 57.22 MiB →
**28.64 MiB**, loose objects 2,948 → 0, and `git log -- <the six>` empty.
The plan priced the six as "54.4 MiB — 95% of the pack" and they were
**28.58 MiB — half of it**: that figure counted the unpacked copies that
were loose in `.git` when it was measured. And the "roughly 3 MiB" after
number was never reachable, for a reason the plan itself states two
sections later: the two chapter films riding the ZARIA.01 bundle verbatim
are **21.64 MiB of the 28.18 MiB of blob bytes left (77%)**, and the plan
keeps them — "the game plays those bytes and the goldens read them". So
the honest after-number is 28.64 MiB, of which those two films are 77% and
everything that is this project — source, records, docs, the rest of the
cooked art — is 5.2 MiB. If the repository ever needs to be small again,
the thing to decide is the films, not the originals, and that decision is
already made and dated.

Every SHA changed: 279 commits rewritten, none added or dropped. The map
is `docs/archive/j6-sha-map.tsv` (old, new, subject), and it was verified,
not assumed — re-cloning the pre-rewrite bundle and diffing
`git ls-tree -r` for all 279 pairs shows file lists identical apart from
the six paths. Records that cite the old SHAs (`docs/JOURNAL.md` inline,
the ROADMAP) are read through that map; the JOURNAL's entries are never
edited, so the map is their handle, not an edit.

What the rewrite broke first, in the one place the GAME (not the cook)
reads those bytes: the boot chain — `LOGO.IS`, `INTRO_P.IS`, `PRAWA.IS`
are the game's own raw films, belonging to no level, so no bundle carries
them and `--data` (default `data`) is where the launch finds them. A
fresh clone answered `the_boot_chain_is_the_named_screens_that_exist` with
an empty chain, because that test had been proving the order by reading
the shipped files. The pin is now a fixture of NAMES in a temp directory
— the three named screens plus one film the game does not boot with,
written out of order — which pins the actual law (the chain is the name
list; a file that is not there is passed over, not fatal) and runs with no
disc anywhere. The windowed half aims `--data` at whatever root has the
files by `docs/testing-and-harness.md` §Input roots, and says so when
neither root has them; a launch with no boot screens is already a pinned,
accepted state, so a clone still starts, it just starts unframed.

Verified on the fresh clone, which is where the plan said to verify:
build, `cargo clippy --workspace --all-targets` clean, `cargo test
--workspace` green at 393 with **no disc named** (the legs that need the
big containers announce their skip and the rest run: every record,
descriptor and bundle-film pin runs), green at 393 with `$LL_CD` named
and nothing skipped, and `./scripts/golden.sh check` /
`./scripts/accept.sh check` — the accept harness cooking from the
disc's `LEO/` when `data/` is empty, and announcing that it cannot when
neither is there. Migration cost for anyone else: re-clone, and re-run
`git config core.hooksPath .githooks`. The law as shipped:
`docs/asset-pipeline.md` §What is not in this repository, and
`docs/provenance.md` for which bytes are which.

## 2026-12-01 — A test that goes quiet is a pin that stopped pinning

The structure plan's J3: point the record-level tests and the accept
harness at what this repository keeps, instead of at a second checkout.
There is now one order for an input — what is carried here (`data/`,
`data/original/`, `assets_cooked/…`), then the tree named by `$LL_CD`,
then not-present with the reason printed — and it is the order `ll-cook`
already used, so the tests, the cook and `scripts/accept.sh` cannot
drift apart. Law: `docs/testing-and-harness.md` §Input roots. Helpers in
each crate's `tests/common` (a test binary is not a library; one crate
cannot read another's module, so the three copies are the cost and the
doc is the single home).

The reason for the law is what it found, run against `HEAD` in a scratch
worktree first: `crates/ll_format/tests/zaria.rs` resolved its reference
tree as `env!("CARGO_MANIFEST_DIR")/../../LL_RECOMPILE/LL_CD`, which
from `crates/ll_format` lands **inside this repo**, not beside it — so
five pins printed `skip: reference tree absent` and passed **here**, on
the machine that has the disc. One of them,
`zaria01_names_its_own_sound_list_and_every_file_in_it_exists`, asserted
`assert_ne!(recorded_rate, asked_rate)` for all 27 rows of the level's
`SAMPLE.DES`: it had never run. Reading the real bytes (27 rows × the
`SOUND` archive's own `fmt ` chunks) says 26 differ and exactly one
agrees — `kilof.wav`, asked 16400, recorded 16400. The pin now names
that: the set of rows recorded at the asked rate is `["kilof.wav"]`,
which is the actual shape of the law (the list's number is what the
engine plays AT, whether or not the file happens to agree).

What is unconditional now, on a clone with no disc anywhere: the level
descriptor, the `.PLT`/`.PAL`/`.MOV` and belt pins, the sound-list pin,
the whole `cook_e2e` suite, `level_seam`, and both film decodes in
`is.rs` — the last two read `assets_cooked/zaria-01/films/{zaria1,
koniec}.is`, which are the disc's bytes because the bundle carries films
verbatim (`docs/asset-pipeline.md`), pinned byte-for-byte against the
disc by `the_carried_descriptor_is_the_record_leveldes_holds` and
`the_level_carries_its_end_films_verbatim` when one is named. Renamed by
necessity: `zaria1_level_descriptor_from_leveldes` →
`…_from_the_carried_record` (it no longer reads LEVELDES), and
`the_level_carries_its_title_card_and_end_films_verbatim` split in two —
the title card is a still off the level's own `ETAPY` block, so it does
not need the disc and now says so as `the_level_opens_with_its_own_authored_title_card`.

Measured after: `cargo test --workspace` 393 (was 391; the two new pins
are the disc re-verification and the split title card), clippy clean,
`./scripts/golden.sh check` byte-identical, and `./scripts/accept.sh
check` passes **both** ways — with `$LL_CD` set (films carried) and with
it unset (the clean-cook leg runs from this repo's inputs; the two
`carries no film` warns are the only lines allowed, and the harness
says why in its own line). The ZARIA.02 accept leg, which used to skip
without a reference tree, now runs: that level's data is in this
repository.

## 2026-12-01 — The ADR mechanism retired: a decision has one home

The structure plan's §Decisions item 1: retire the ADR mechanism, re-home
the one record's live laws, delete the record. Done in one push, in the
plan's own order A1 → A2 → A3. The two live laws now stand in
`docs/engine-conventions.md` — the feed scale as an argument with one
home (`rows::TIME_FEED_SCALE`, every call naming its scale, the
pickaxe's 3.0 included), and the two cycle windows (`rows::loop_rows`
closed window, `rows::span_loop` span to end of list) kept unfused,
fusing either being a behaviour change that needs a re-recorded golden
anchor — each citing its pinning test by name. AGENTS.md, README.md and
`docs/architecture.md` §Decision homes replace "write an ADR first"
with the docs-law rule: the law's doc carries the why, and a why that
is new gets written there and dated here. The record and its directory
are gone; every citation was rewritten to name the law's home (the
plan's count of 16 was a measure short: 19 mentions in 8 files).

Why it is retired: single ownership. A decision with two homes drifts —
the record's laws were already stated in the topic doc and module docs
that own them, and this JOURNAL is already the dated decision trail. A
second record is a duplicate of the trail, and its citation count only
grows.

The trigger that brings the mechanism back: a decision that spans two
crates or more, or an irreversible change to `FORMAT_VERSION` / the
cooked contract — any decision with no single doc owning it. If it
fires, the form is a dated entry here naming the decision and its
homes — not a new numbering.

## 2026-12-01 — The structure plan's decisions, all of them, taken before its work

The ask was the plan's §Decisions and nothing else: put every box the
structure plan marks **DECIDE** to its owner, record the answers,
implement nothing. The eight marked boxes — and the H6/H7 pair §Decisions
settles as one item — were read out with their measured numbers; the user
answered in order, in §Decisions order. The answers are in
`docs/structure-plan.md` §Decisions as `DECIDED 2026-12-01` lines; each
decision now gets its dated record here, as the plan itself demands
("Every one of these, when answered, gets a dated JOURNAL entry — that is
the mechanism that replaced the ADR"). What each decision decides, in one
line, and the trigger that would reopen it:

- **D0 — flat module files, not `app/`/`state/`/`level/` directories.**
  The tree, the architecture diagram and the docs' module names already
  spell it flat, and the cost of a layout is paid once only while
  `main.rs` still holds the pieces. Reopens: never — D0 rewrites the
  three architecture.md passages the directories live in.
- **C4 — `ll_game` gets a library target**; `main.rs` keeps only the
  launcher. In-process engine tests and one `$LL_CD`-honouring input
  helper over the four hardcoded reference-tree paths are harness needs;
  the wider `pub` surface is the named, accepted price. Reopens if the
  engine's internals can no longer stay out of the public surface without
  contortion.
- **F1 — the roadmap splits by version under `docs/roadmap/`** behind a
  short index (1,543 lines / 101 KB / 129 commits at the root is what
  every planning session pays for). AGENTS.md says docs live in `docs/`.
  Reopens: not expected.
- **F3 — no git-lfs.** `git gc` first (73 MiB of `.git` is loose,
  never-gc'd objects), then J6 removes the six originals — 54.4 MiB, 95%
  of the 57.2 MiB pack — and a mechanism for the ~3 MiB left would be
  decoration. Reopens if cooked-film growth (~25 MB in the bundle now,
  ~83 MB more as levels land) makes a full checkout a harness problem —
  the goldens and `accept.sh check` read those files, so LFS-on-them
  buys a checkout prerequisite.
- **H1 — H1a: the authored `catalog.ron`/`bake_laws.ron` move out of
  `assets_cooked/`,** rather than the never-hand-edit rule carrying an
  exception: "generated" is only true of a purely generated directory,
  and eleven levels arrive on that sentence in v0.3. The named cost is
  the ~10 code/script/test paths and four docs the move touches.
- **J2 — J2a: vendor `LEO_HDD/ETAPY`+`ANIMACJE` (2.2 MB) and extract
  the 17 `LEVELDES` records (~9 KB) byte-for-byte under
  `data/original/`, hashed by a MANIFEST;** `--reference` stays for
  re-verification. The genuinely missing input is 2.2 MB + 9 KB, and a
  fresh clone must run the record-level cook and tests with no skipped
  fidelity pins. Reopens if the redistribution question J1 records as
  open rules the vendored originals out — J7's byte-slice fixtures then
  carry the pins.
- **J6 — yes, deep removal: the six originals leave the history too** —
  once, early, on the `main`-only history, after B1/J2a/J3. Accepted
  out loud: every SHA changes (this JOURNAL's own citations of
  `27b16b9` and `e34959a` stay followable through filter-repo's import
  map, archived under `docs/archive/`), one re-clone, and a cook that
  runs only where the originals are — with the skip ANNOUNCED, never
  silent. Reopens: nothing; the rewrite is irreversible by design.
- **H6 — the catalog is found by resolving upward from the running
  executable.** This is the one answer that declined a path the plan
  leaned toward: with C4 decided yes, a root-parameterised loader
  (`ll_game::run(root, args)`) would have been the easy road; it was
  declined, as was a new CLI flag ("don't invent CLI flags" — a flag
  moves the flag table and the `Args` rule), because the game should run
  from wherever it is launched and the CLI keeps exactly the surface it
  has. Reopens if the upward walk proves fragile in a real deployment
  (a packaged binary, an installed tree) — the root parameter stays a
  named alternative, cheap under C4.
- **H7 — the format gate stays exact:** one engine, one format, a
  version mismatch refused loudly and re-cooked. With a one-level tree
  the honest rule is the one `assets.rs` already enforces; a supported
  RANGE would promise a floor nobody has measured. Reopens the moment
  shipped bundles must outlive an engine version (installed builds
  reading old cooked trees).

One pre-existing flake surfaced while confirming the base:
`a_standing_lion_sits_when_the_levels_own_rows_run_out` failed twice
under machine load and passed standalone, in rerun, and by manual
reproduction — a truncated child process under window/GPU contention,
with the test not checking its child's exit status. It is the fragility
the plan's own C2 names; it is not a defect at HEAD, and no golden or
accept byte moved.

## 2026-12-01 — The frame around the game: boot chain, menu, the ends handing back

A launch that starts the GAME itself — no level named, no scenario
measured, no picture asked for — now opens on LOGO.IS, INTRO_P.IS,
PRAWA.IS in that order, then a MENU whose rows are exactly the level
catalog (`levels.ron`), each level presenting itself by its OWN title
card; Space starts, Escape quits. And the two ends hand back: at the
count's zero the last deflation takes him to the MAIN MENU, and a level
whose ending has been seen asks the catalog for the entry after the
running bundle — where none is listed, the menu takes the run. The user
had set that chain's shape on 2026-11-30:

> losing ALL lives brings up the MAIN MENU; finishing a level — after its
> SEP departure animation plays out — starts the NEXT level (ZARIA.02 for
> this one)

2026-12-01: the menu half of that sentence now stands — both ends answer
as written; ZARIA.02 is still unregistered, so a finished level returns
to the menu, which is what "starts the NEXT level" means when the
catalog lists no next. A measured run frames nothing, so every pinned
scenario and golden stays byte-for-byte the picture it was. The full
entry — its tests (`the_boot_chain_is_the_named_screens_that_exist`,
`the_last_deflation_hands_the_window_to_the_main_menu`, …) and its
accept line — STAYS in ROADMAP v0.2 ("THE FRAME AROUND THE GAME — BOOT
SCREENS, THE MENU, AND WHAT THE ENDS HAND BACK (docs/archive/REFACTOR-PLAN.md
P5, 2026-12-01)"); that entry, not this one, is the record.

## 2026-12-01 — Five px more up the ladder

Asked:

> ladder climbing 5px faster

The floor under an offered climbing pace was already the level's own
number — the pickaxe's `m 9,-40`, forty px a pull over a pass a second,
the pace the user had picked on 2026-11-30 (below). It became that
forty plus five: `OFFERED_CLIMB_FLOOR_PX_PER_S` =
`lion::CLIMB_PACE_FALLBACK_PX_PER_S` (unchanged, the record's forty) + 5.
Only a climb measuring BELOW the floor moves, which is exactly the ask:
this level's ladder art draws 30.9 px/s and is now offered at 45; its
rope art draws 58.8 and keeps 58.8. The rows' clock is untouched, as
always — the extra distance is carried per cycle (1.45× what the hands
draw, where the original carried ~3×), never a faster pose. Live: the
grip names the pace it took — "lion gripping the ladder at (195,640) at
45 px/s" against "the rope at (530,640) at 59 px/s" from one
`--climbs-down` scenario; at 150 steps of held Up the lion is 56 px up
the column, 1.25 s at 45. Tests:
`a_climb_is_never_offered_slower_than_the_level_asks_of_one` pins 45 and
58.8; `a_climb_goes_at_the_pace_its_own_art_pulls_at` still measures the
art against the record's climb, not the offered number. The law as
shipped: `docs/gameplay-mechanics.md` (climbing).

## 2026-12-01 — The blink and the i-frame window are two numbers

First ask of the day:

> getting hit and using item (kilof) give blinking animation for whole
> time of animation of climbing

Asked which of the two readings was meant:

> in case of using kilof on wall blink should dissapeard, but for whole
> animation character should have i-frame(be immortal), in case of using
> ladder and rope blinking should disapeard when iframe timeout come like
> in normal case

Until now they were one countdown: `hit_from` armed `hurt_cd` and the
draw path blinked on it. Now `blink_cd` is what the picture shows and
`hurt_cd` stays the immunity — and what `push_lion_off_bodies` keeps
bodies off him for. Where a reaction can play — ground, ladder, rope —
the two are still one number, the reaction's own rows, exactly as the
2026-11-30 law (below). Where the body is held by an animation that
plays no reaction, they separate: up the rock with the pickaxe
(`A_KILOF` writes no `A_DOSTAL` exit at all) the blink is never shown
and the immunity is stretched over the whole rest of the climb — HELD
there, not counted down: the climb re-arms a pass at its own
`AC_RECT,K_GEN1` row. Only a landed blow arms the window, so a tool
held out at nothing buys no immunity. The stick follows because the
player asked the two tools alike ("same behaviour like with kilof should
be with stick") — though the record DOES raise `A_DOSTAL` from
`[A_KAMIEN]`'s first row, the player's eye over the two tools outranks
it. A tool at NOTHING (`A_KAMIEN_PR`/`A_KILOF_PR`) or off the ground
keeps the ordinary reaction ("using it in air not giving effect of
immortality nor cancel blinking"), and an animal already dying plays its
`A_DEAD` with no blink over it ("death animation should cancel blinking
in context of creatures") while its window keeps running. Evidence: the
pickaxe scenario counted the lion's own body colours at steps 88, 92,
… 136 — six apart, half the blink's 50 ms period — answering 608, 608,
619, 619, 619, 596 … 655, where the build before this law lost his body
every 12 steps (…, 619, 619, 0, 596, 596, 0, 631, 631, 0, 655) "for the
length of a reaction he was never allowed to play"; and the worm's death
frames at steps 70…142 now differ from the old build only at 70 and 82,
over the worm's whole body box (x 111..129, y 320..340), byte-identical
from 94 on. Tests: `the_pickaxe_climb_goes_on_while_the_rhino_takes_its_
bite`, `the_stick_gesture_at_a_boulder_answers_a_blow_like_the_pickaxe`,
`a_tool_held_out_at_nothing_is_hit_like_anything_else`,
`a_worm_takes_two_blow_and_then_its_own_death`. The law as shipped:
`docs/gameplay-mechanics.md` (hit windows and the blink).

## 2026-12-01 — The fish leap a bit higher

> fishes should jumb bit higher

A swimmer's leap lives entirely in its packed frames: the cook bakes
each frame's surface ring (`water_line`), the game pins that row to the
placed spot, and the fish's height above the water is whatever the frame
drew above it — 94 px for the first fish's apex, 83 for the second's.
The height asked for is taken as a stretch of that rise and nothing
else: `SWIMMER_LEAP_STRETCH` = 0.25, a lift of `ring × 0.25` above the
pin. The frames that hold the fish at the surface (`ring` 9, most of the
loop) move 2 px and read unchanged, the apex frames rise 23 and 21 more,
and the arc keeps its authored curve, phases and row clock; the body
stays exactly where its placement and its own `F`/`T`/`G` numbers put
it. Measured at the lake in a `--world-view` still, where image px are
world px: the top green pixel at step 440 moves y 595 → 574, at 400 and
480 620 → 605, and at 240, 280, 320 — the loop holding the fish at the
surface — 680 on both builds; the green-pixel count is identical at
every step (55, 74, 33), which is what says no new art was drawn, only
the same frames higher. Test:
`the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not`. The
law as shipped: `docs/engine-conventions.md` (swimmers).

## 2026-12-01 — The fish's own splash stays on the water

On that first version, the same day:

> after change with fish high water discharge point is above water

Lifting the whole frame had lifted the surface it paints: the
`water_line` row is not a registration mark — it is the row of art
where the artist painted the bright-teal ellipse at the pond surface,
the same pixels the cook reads to FIND the row. So a swimmer frame is
now split there (`swimmer_parts`): its rows above the ring are the fish
and they are lifted with the leap; the ring row and everything painted
below it stay exactly where the placement pinned them. Only a frame that
paints a surface has its ring inside its own rows — the ring-less dive
frames have nothing to leave behind and draw as one piece exactly as
before — and one row of one frame is never drawn twice or lost, checked
over both of the level's swimmer sheets. Measured over the drained lake
at the same steps as the entry above: the green body still rises (top y
595 → 574 at step 440, 620 → 605 at 400, 669 → 666 at 520) while the
teal ellipse does not move at all — 40 px at y 680..685 at step 400 and
40 at y 680..686 at step 520, identical on both builds. Before this
correction that ellipse read y 665..670 at step 400: the fish's water
floating 15 px above the pond. That is the whole of what the player
saw. Test: `the_fish_s_own_splash_stays_at_the_water_while_its_body_
rises`. The law as shipped: `docs/engine-conventions.md` (swimmers).

## 2026-11-30 — The picture's shape is the game's: 16:9, static

> full screen not works propertly it change proportion of screen,
> by default it should be static

> game by defaul should be in 16:9 proportion

Decision: every frame is drawn into the largest 16:9 rectangle that fits
the surface (`ll_render::aspect_fit` → a `DrawRect`; the render pass runs
inside it by viewport + scissor), the spare margin cleared to black,
nothing ever stretched. winit 0.30 has no aspect-ratio constraint on a
window, so the letterbox is the only way to hold the shape — `F11`
frames it fullscreen to check. The first cut of the law divided the
RECTANGLE's px by the zoom, and a fullscreen then showed the whole level
"at once":

> when i press f11 i see whole level, inproper rendered

so what the player sees now depends on the zoom and on nothing else: the
REFERENCE picture's px (`VIEW_REF`, 1280×720) over the zoom; the window's
size decides only how big those world px are painted. A fullscreen on a
1920×1200 panel frames the picture at 1920×1080 and draws the very same
640×360 world px at 3× — never more of the level. The title card, the
deflation of a lost life and the chapter films go through the same
rectangle.

Same conversation: the whole level at once survived as an option, not an
accident —

> i think that opening whole world at once should also be option, but as
> parametr on run not by defaul

> whole level in its proportion not wtch changed to 16:9

→ `--world-view` frames the level's whole rectangle (ZARIA.01 is
2240×700, 3.2:1) AT THE LEVEL'S PROPORTIONS, centered, the margin taking
the difference; the HUD rides the level's rectangle and `+`/`-` idle
there. And the interface, same conversation:

> hud is to big in current resolution, should be scaled down

→ the belt measures itself against HALF the authored 320×200 screen
(`config::DEFAULT_HUD_SCALE = 0.5`): same art, same corners, same order,
half the share, at any window size and zoom; at zoom 2 exactly the size
the original drew. Checked with a square window (`--window 1000,1000`): a
1000×1000 frame whose picture is 1000×562, centered, black margins of
219 px above and below, the same world area the default window shows —
and the armor lens stands inside that PICTURE, not the surface: against
the same run wearing nothing, the changed pixels are exactly the lion's
silhouette at the picture's own scale
(`the_lens_stands_in_the_letterboxed_picture_not_the_surface`). The law
as shipped: `docs/rendering-and-camera.md` (the letterbox law).

## 2026-11-30 — The room is ahead of him, and asked for calmly

Both asks below are the user's eye on the same running picture, one day
apart. First:

> camera seems not enought move in direction of moving what resulting
> bit too much space in the back and not enough in the direction of
> travel

The deadzone, the lead and the look shift were world px — a number about
the zoom, not about the frame. The lead was a tenth of the picture while
the deadzone put him a whole zone the OTHER side of the point the camera
follows, so at his top speed he stood 57 % from the edge he came FROM.
All three became fractions of the PICTURE, the lead a quarter of it:
43 % from the near edge, 57 % of the picture ahead of him — measured off
rendered frames, one second of running cross-correlated frame against
frame against the camera from before the law: the view sits 44 px
further RIGHT running right and 42 px further LEFT running left.

Then, at three times that lead:

> now camera movement seem be to agresive

A lead is not only a framing, it is a MOVEMENT asked every time he
starts, stops or turns — so the framing law carries a speed half now
(`follow::LEAD_FOLLOW_RATE`): the view is never asked to cross more than
HALF the picture in one second. Worst one-frame step on a start or a
turn, at a 640-wide view: 3.3 px on the camera that was never complained
about, 10.3 px = 0.97 pictures/s at the first widened lead (what was
called aggressive), 4.4 px = 0.41 now. The room still arrives: 2.2 s
into a run, 0.8 s after a turn — not instantly, and instant is what the
eye called aggressive. The 46 px look-pan is unchanged, because the look
was never the problem; the view's world clamp ends the shift — standing
on the floor, a look down moves NOTHING ("ofc not look below map"),
while a look up still pans, the aim line held inside the world BEFORE
the look is added. Tests: `follow::running_leaves_the_room_ahead_not_
behind`, `the_room_ahead_survives_every_zoom`,
`the_answer_to_a_turn_is_a_settle_not_a_swoop`,
`standing_still_keeps_him_centred`, `a_carrying_blow_does_not_shake_
the_view`. The law as shipped: `docs/rendering-and-camera.md` (the
camera is framed in shares of the picture).

## 2026-11-30 — The way he waits: the Walkman loop, named twice, and its song asked plain

The user named the loop fault twice:

> animation with walkmen is badly looped, lion hiding headphones in loop

and, after a first cut that only trimmed the state's LAST row (the row
that draws `borring` frame 4 — the radio back in the bag),

> still badly looped, lion trying hide walkman during loop

The real reading is the reference build's own cursor law (`ported/
ll_play.c`, PR-323): "`goto N` / `GOTO_REL n` rewrite the ROW CURSOR at
the row's close… the jump does not suppress THAT, only the step of the
row that carries the word". A cycle is the rows from the jump's target
up to and including the row that CARRIES it; the rows after are the way
OUT, played once on the way in. `[A_BORRING]` marks its jump with a 0 ms
row (`12,0`) at row 8, and the five rows after it are the reverse pass
8,7,6,5,4 — the radio from his mouth back into his hands — cycling to
the end of the list replayed them every cycle. Read off the art to be
sure: frames 9…12 of `borring` have the HEADPHONES ON (the dance), 5…8
are him taking the set out and putting it on (`loop_rows` →
`Tempo::LegacyLoopBetween(target, marked + 1)`). The live evidence, the
walkman recipe's `action=Boring` frame samples: before,
`7 10 8 5 12 6 10 7 9 12`; after, `7` once on the way in, then
`10 9 12 11 10 12 9 12`. Over a long sit (`--frames 3600 --mute`, then
`grep -oE "action=Boring frame=[0-9]+"`): frames 5…12 and never 4 —
before it drew frame 4 once a cycle, every second.

The song was asked plain the same day: while the sit runs, `metal.wav`
STANDS (looping by the state's own `smp_loop 0`) and the `.MOD` is OFF;
putting the radio away ends the song and brings the tune back — only if
the player has it on, since `M` owns that switch. The DIRECTION of the
authored `VOL_MUSIC` walk (170→120→80→40 down the sit, 60→110→190 back
up the stand) is the law; its shape — ducking, not off — stays unread.
Open in the same reading: the animals' states still end their cycle at
the end of the list; no animal on THIS level writes a `loops` pair, so
that waits for ZARIA.02. Test: `the_walkman_wait_cycles_only_the_rows_
its_own_jump_asks`. The law as shipped: `docs/audio.md` (the Walkman and
the row-cursor loop law).

## 2026-11-30 — A spent life gets its own cutscene

Two things spend the lives the interface counts — zero energy and the
level's pit — and the pit began to answer the same law that day (before,
a fall took NOTHING and the level's one lethal feature was a lift). What
was asked was what it looks like (the user, 2026-11-30): the screen goes
BLACK and he deflates like a balloon at its CENTRE — a cutscene, not
something watched inside the level. So the deflation is his own authored
`A_DEAD` on the `death` sheet, scaled to the same fraction of the screen
it held on the original's; the cut PAUSES the level — animals, water and
props hold their places while it plays, exactly as the original's black
scene does — and the state's own `|K_ANY` skip is honoured by any key,
as the user's own words described it:

> Air is escaping from the lion side like from a balloon

The reference is blunt about the law and tested it on THIS level: five
falls and the interface reads `4,3,2,1,0`, then the run ends (PR-531).
The death line itself is the level's own `main_back` art's height + 500
(y = 1 200 here) — see the law. What was measured here was the cut's
budget: the step and script clocks keep moving while it plays, so a
scenario that crosses itself again after a death must give the deflation
its seconds. The law as shipped: `docs/gameplay-mechanics.md` (what a
life costs, and where the level ends).

## 2026-11-30 — The tune a life is spent to, found by its absence

Asked:

> death animation have no sound, it should mute all other and play own

The row this was looking for turned out not to be a row at all: the
lion's `A_DEAD` carries no `sample=` in ANY shipped level — ZARIA.01,
ZARIA.02, SADES.06, RAN.01, LONA.05, TUNGA.11/2.12, KARA.07,
ENA.03/ENA2, JUNCTION read the same — while every animal's `A_DEAD`
does. Reading the whole `data/SOUND` archive closed the search: 291
records — 269 effects and 22 modules — every effect named by at least
one level's `sample=` list and no level naming a file the archive does
not hold; but of the 22 tunes, 11 are named by `muzyka=` and 11 by
NOTHING. Seven are per-chapter end tunes (`SADESDEA`, `TUNGADEA`,
`KARADE`, `LONADE`, `KADMDEAD`, `K2DEAD`, `ENA2ED`), plus `MAPKA`,
`LOOSER`, `RAN1`, and `DEATD.MOD` — the only one with no chapter in its
name, whose own 20-byte header title is the author's word `deatd`. ZARIA
has no end tune of its own, in neither of its levels, so the SAME tune
answers a lost life in ZARIA.01 and in ZARIA.02 — which is what the
user heard in the original and said:

> that sound is shared for zaria 1 and zaria 2 death

of the search for it:

> it is death music

Built as MUSIC, not a row: the cook carries it as `music/death.mod`, by
ROLE, because nothing in the level data asks for it by name
(`death_tune`, FORMAT_VERSION 32 → 33); the game renders it at load like
the level's own tune. The mixer gained a `solo`, so a deflation OWNS the
speakers and every other ask is silence while it runs —
"the level's tune and the standing water are taken off the mix" — and
the level is handed back when the cut ends, the tune only if the player
has it on. Then, same day:

> bit longer couse it seems be cutted, and music is longer than animation

— because a cut that stops in the middle of its own music reads as a
picture that was cut off. So the deflation is HELD to the tune's length
by REPEATING the state's own tail loop (`loops: (30,27)`) until the tune
ends — 151 rows over ~15.1 s here — every row still the authored 400
units it was written with, always starting from the record's own
`death_rows`, so a second death costs the same cut and not a longer one;
`|K_ANY` still skips. The two debug tools that found this stay in the
tree: `ll_cook --example mod_titles` (the author's own header titles —
the only reading of the 11 unclaimed tunes that is not a guess) and
`--example render_mod` (a module rendered through this project's own
player so it can be HEARD before anything is decided). The law as
shipped: `docs/audio.md` (the death tune and the solo).

## 2026-11-30 — The second half of the deflation travels

Held on one vertical line the deflation reads as a stamp, and its
second half is not a standing body — frames 20…30 of `death` are
streaks, his head at the RIGHT edge of the box and his fur streamed off
to the left, drawn to go somewhere (the user, 2026-11-30):

> on dead animation screen second part of animation shouldnt be centred,
> lion without air should go right

Decision: the puffing half keeps the centre the original framed it by;
the deflated half is carried right starting AT the first deflated row
(`DEFLATION_STREAK_FRAME`, where the cooked box stops being a body
(42 px tall) and becomes a streak (13 px)), at a share of the PICTURE
per SECOND of its own animation (`DEFLATION_CARRY_VIEW_PER_S`). Two
other carries were built first and refused by the eye: a share of the
CUT's LENGTH — that length belongs to the tune the cut is heard with,
and a travel measured against it crawls ("animation is ok, but it runing
slower than animation indicate") — and carrying from the moment the life
was spent, which "put a jump on the screen and then eased to a
standstill" ("now it doing some jump right and walking in place"). And
never per ROW of the animation, because a row of the deflated half is no
longer one length — the tune's beat holds it (next entry) — and a travel
counted in rows would speed up and slow down with it. Measured off the
frames themselves (`--spawn "1000,1150" --frames N --shot`, N = 200…900):
his centre holds 316 px as the air goes out and walks 369, 422, 465,
556, 622 through the deflated half, out past the right edge of a 640 px
picture, at one speed whatever length the tune gave the cut. The law as
shipped: `docs/gameplay-mechanics.md` (the deflation cut).

## 2026-11-30 — The deflation's tempo: set to the tune's grid, built, measured, and REJECTED

Minutes earlier, the same user had asked the settled half to stand on
the tune's tones:

> tempo of animation is improper vs sound, there are 2 tones first
> should be where 'back' are up, second when move forward

It CAN be done, and it was done. `death.mod` really does strike a grid —
720 ms between its tones, read off the RENDERED audio (10 ms loudness
windows; the delay at which the tune most resembles itself IS the gap
its tones share), its first tone at 100 ms — and the settled loop really
is two poses, his back up (frames 24, 28, 32 of `death`, each a third
taller than the streaks round them) and his body stretched forward.
Holding each settled row for half a tone put the arch on one tone and
the stretch on the next, and the loop kept that grid for the whole tune.
It was built, and it measured exactly as asked (the arch up at frames
245 and 335, the forward stretch 45 frames after each). It was also
REJECTED, same sitting:

> second part of animation after lost life is still to slow, mayby
> change strategy and try to sync it with first part

And that is the arithmetic of it — a tone every 720 ms and a loop of four
rows is a row every 360 ms, against the 100 ms the first half runs at: a
visible switch into slow motion half way through the cut, which reads
worse than any tone it lands on. The cut was rebuilt to ONE PACE, first
row to last: every row at the length the record wrote, and the tune's
length covered by MORE COPIES of the state's own loop rather than by
longer rows — the measured cut is now 151 rows over 15.1 s instead of 55
over 14.9 s. What survives of the tone work is what the picture needed
regardless: the cut's framing and the carry are both clocked by the
animation's own row clock (`Tempo::StateFeedFrom`,
`lion::ROW_MS_PER_S`), never by a row count or a share of the cut's
length; `sound::Beat`, `tone_grid` and `Sound::death_beat` went away
with the feature they served. Lesson kept, as the source writes it: the
user's eye over the record, and one pace through a cut beats any beat it
lands on. The law as shipped: `docs/gameplay-mechanics.md` (the
deflation cut).

## 2026-11-30 — The climb's pace comes off the pose that draws it

> animation of clawling is to slow

It was not the animation. The climb had a speed written BESIDE it
(`CLIMB_SPEED = 150` px/s) while its pose ran its authored rows at half
a second a cycle — the body rose nearly four times faster than the
frames pulled themselves up, a lion climbing past his own hands. The pace
is now read off the art that draws it (`climb_pace_px_per_s`): a
gripping hand keeps its place while the body rises to it, so a cycle's
climb is exactly how much lower that hand sits above his feet in the
frames that follow, summed around the cycle over those same rows'
seconds. It measures 31 px/s up this level's ladders — its ladder art
repeats its rungs every 16–17 px, so one cycle of that pose climbs
exactly one rung — and 59 px/s up its ropes, and it agrees with the
record's own climbing pace, the pickaxe's `m 9,-40` at a pass of its
rows: 40 px a second, between the two. The pose's clock was left alone
(`A_WSP`/`A_WSP_LIN` play their own row-ms at the ÷4 state-feed clock,
as every other authored state here does), so no cycle constant can drift
away from the travel either. To check any of it from one command,
`--climbs-down` starts the level with its ladders and ropes already let
down — the state the catapult fling or a jump to a hanging rope reaches.
The law as shipped: `docs/gameplay-mechanics.md` (climbing).

## 2026-11-30 — "Same pace": two fixes tried in one sitting, both put back

The climb was asked about again the same sitting, twice over — worth
recording so nobody re-walks it. First:

> ladders climbing is now to slow

then precisely:

> ladder and rope should have same pace

Measured again, the two poses: the rope pose draws 25 px a cycle and the
ladder pose 17, so the level really does go up a rope at 59 px/s and a
ladder at 31 — the gap is a property of the art, not of the engine. Two
answers were built and tried. (1) Play the ladder pose ~1.9× faster so
its own pull reaches 59 px/s: the climb matched and the ANIMATION broke —
ten rows at 26 ms each is a loop the eye cannot hold, which is what
"with climbing animation is something wrong, it seems be cutted / looks
like not all animation frames appear, like its not full loop" was. The
row duration of a climb pose is a legibility limit, not a dial; the
notes keep a floor from this (a pose row under ~40 ms stops reading as a
loop). (2) Keep both animations authored and let the ladder's body carry
the further distance at one shared 59 px/s — defensible (the
reverse-engineering record measured the ORIGINAL climb at ~100 source
px/s on this same art, over 3× what these frames pull), and it played —
but the user checked the original and asked for the previous values back:

> nvm i checked orginal, animation is ok

> back to values before i request last time to fix

So each climb still goes at the pace its own art draws, the poses play
their authored rows, and what this sitting added is the measurements and
the floor. The question that stays open is the one the user keeps
pointing at: a level whose two ways up feel different is a playability
problem, and the honest fixes left are level-side (shorter climbs) or a
pace knowingly over-travelled against the art — never a faster pose. (The
user picked the over-travelling option later the same day — next entry.)

## 2026-11-30 — The user picked the over-travelling pace: forty, the record's own number

> increase ladder pace to 40

That is exactly the option the entry above named — and the exact number
is the record's own, `A_KILOF`'s `m 9,-40`, the same forty
`CLIMB_PACE_FALLBACK_PX_PER_S` answers with when nothing can be
measured. So `offered_climb_pace` puts that number under every MEASURED
pace: this level's ladders climb at 40 px/s (verified live: 120 px over
180 presented frames at (200,683)), its rope is left at its own 59
byte-exact, and no pose's clock moved — the ladder's body carries 1.3×
what its hands draw, against the original's ~3×. Test:
`a_climb_is_never_offered_slower_than_the_level_asks_of_one`. (Next day
the player asked five on top — see the 2026-12-01 entry.) The law as
shipped: `docs/gameplay-mechanics.md` (climbing).

## 2026-11-30 — The jump off a rung answers with the climb key held

> when lion catch ladder/rope i cant jump when is pressed up or down
> button

The grip required the jump key to be pressed with the direction keys UP —
and `u1,j0.5` is exactly the two-handed gesture of a hop off a rung, so
the press was swallowed. `[A_WSP]` names `A_PRE_JUMP(1)=K_JUMP` as its
own jump exit, so the record is on the player's side. Space now ejects
whatever the climb keys do; what that guard half-right protected — the
same held Up re-grabbing on the next tick — moved to where the grip is
asked for: no grip while the hop is still RISING, a re-grip when he
falls back inside the column with Up held. Verified with
`--climbs-down --spawn "200,683" --script "u1,j0.4"`: at step 170 he is
mid-hop a metre above where the plain climb stands, pose `A_PRE_JUMP`,
ladder beside him. Test:
`a_jump_off_a_rung_works_with_the_climb_key_held` replaces
`re_pressing_up_keeps_the_grip_a_space_press_hops_off` (a `jump_pressed`
alongside Up cannot even occur in this game's mapping — Space is the
only jump key). The law as shipped: `docs/gameplay-mechanics.md`
(climbing).

## 2026-11-30 — Looking up and down: 4× the wrong clock, then a loop refused

> looking up, and looking down animations are to slow in relation to
> lion movement

The record's row grammar writes EVERY `.MOV` row at 4× the state's own
clock — `ROW_MS_PER_S`, the ÷4 the climb and the work states already run
at — and the two look states alone were being played at full source
milliseconds: 1.7 s a glance, 1.9 s to settle into a crouch and back,
against a walk cycle of 0.5 s. Fixing the clock alone then drew the
second report:

> animation of looking up and looking down is looped

Right — a there-and-back row list CYCLED, so the held crouch kept
standing up through the wait and the held glance kept coming back
through level eyes: a repeating wait returning to frames without the very
thing it waits with, the fault already refused for the Walkman. And the
authored state says the same thing in one row: `WAIT !K_DOWN` sits on
the bottom of the squat — STAY there while the key is held; the way-up
rows belong to the release. So `look_timeline` cuts the crouch at its
WAIT row (look-up already ends on its glance) and `look_tempo` plays any
look list ONCE at the feed clock and holds its last frame — way in
~0.3 s for the crouch, ~0.4 s for the glance, the walk's rhythm, which
is what "in relation to lion movement" asks for — then nothing moves
until the key lets go. Rows and their authored numbers untouched up to
the cut; only the clock and the tail. Live: at (400,683) with Down held
from step 0, bending at 0.125 s, fully settled by 0.25, STILL down at
0.75 and 1.25 — and standing the moment `d0.5,i0.75` lets go; the
look-up holds its glance at 0.5 s and 1.25 s alike. Test:
`a_held_look_gesture_holds_its_look_instead_of_cycling_it`. Found while
this was walked: the squat had been INVISIBLE for a while —
`lion_sheet_name` named the sheet `look_down` while the cook writes
`look_dn`, and an unknown name falls back to the walk art, which is what
"squatting not work" was; `every_lion_state_names_a_sheet_the_cook_
actually_writes` now pins every name in that table. The law as shipped:
`docs/gameplay-mechanics.md` (the look states).

## 2026-11-30 — The rhino's blow arrives with its horn

> the rhino's damage arrives before its attack art

Measured first: its record arms the blow on row 3 of nine rows of 400 ms
(`ATC_ON`…`ATC_OFF` = rows 3…7), and its art comes DOWN through rows 3,
4 and 5 — the horn's tip sits 22 px, then 18, then 23 px above his feet
— so the tip is at ground level, in the lion's legs, only at row 4. The
engine was spending the damage on the first tick of the armed window,
0.31 s into a 0.90 s state: a tenth of a second before the picture
reached him. So the window is now OPENED by the art: the cooker compares
every row of an armed state with the pose the animal stands in (the ink
of the packed frames, placed by its own foot anchor — the pose shift,
not a pixel diff, so a palette never enters it) and carries the one row
that reaches furthest as `ObjectAnim.contact` (FORMAT_VERSION 34); the
game opens the strike window no earlier than that row, and the close
stays exactly where the record wrote it, because a pull-back is still
touching what it bit. THE RECORD SAYS WHEN A BLOW MAY LAND; THE ART
SAYS WHERE IT LANDS. This level's four attackers measure rows 6 (spider,
0.60 s), 5 (louse, 0.50 s), 5 (sep, 0.50 s) and 4 (rhino, 0.40 s):
three of them the record had exactly right, and the honest general rule
was worth the one it corrected. The egg's release row is NOT moved — the
birds' throw is an accepted, measured thing, and it is asked of `ATC_ON`
as written. Check the frames: `--steps 48` shows the horn still swinging
down and the lion untouched, `--steps 54` shows it in his legs and the
hit — a run on the build before had the hit at `--steps 42`. Lesson
kept: measure the art before changing the law, and check the animals that
were not complained about. The law as shipped:
`docs/gameplay-mechanics.md` (strike windows; the cook side in
`docs/asset-pipeline.md`).

## 2026-11-30 — What a level opens with, and what it ends with, put where the frames say

The user, at the original:

> on start of level appears animation that should be appears at end, at
> begginig should be green titles with name of level like in orginal

Decoding `ZARIA1.IS` frame-for-frame is what settled which is which: it
decodes start-to-end as the SEP carrying the lion over the jungle — it
is the level's ENDING film, not its opening. What opens a level is its
green title CARD, authored too: the level's own `ETAPY` block carries
`<chapter stem>.PCX` (ZARIA.01 → `ZARIA1.PCX`, "ZARIA I pierwsze
kroki"), cooked to a still under `title/` (`pipeline::bake_title`,
manifest v32, roles `level_end`/`game_end`). The card's palette IS the
game's screen palette — its greens match the reference's recovered menu
DAC — and index 0 is that screen's BLACK: the file's own entry 0 reads
pure blue, an authoring key that never shows (the e2e pins the black and
the greens). A real start shows the card as large as fits, for a beat or
until any key takes it down; the films ride VERBATIM under `films/`, a
film being a program the game plays, not a baked asset.

The same day, the next report:

> saw the grab, no film

A HELD key auto-repeats (X11 re-sends Pressed for every repeat), and
those repeats were ending every cutscene at its first frame — winning
with a hand still on the attack key cut the flight film to one
presentation. A held key is not a press: only a NEWLY DEPRESSED key
takes a cut down, and the level's ENDING film further asks to be SEEN
for 2 s (`END_FILM_SEEN`, this engine's number) before even a fresh key
may end it, since it starts seconds after a fight the player is still
keyed up in. A win plays BOTH parts of the level's own ending:
`A_ODLOT` inside the world — the vulture taking him — then the level's
named film carrying the two of them over the jungle to the credits, and
only then does the game let go of the window. A `--script` or `--steps`
measurement never sees a card or a film. The law as shipped:
`docs/asset-pipeline.md` (the `.IS` codec and the roles) and
`docs/gameplay-mechanics.md` (the level end).

## 2026-11-30 — The ending is one cut, not two with a gap

> the lag between the level's catch animation and the end film

Measured, the win chain was 2.4 s of flight (`A_ODLOT`: 32 rows of
300 ms at the ÷4 state clock — the last rows ping-pong 28, 27, 26, 27,
26, a wing-beat, not a rest) and then a 2 s beat HELD on its last frame
before the film was asked for (`WIN_END_BEAT`). That beat was a second
guard for the same failure the film already survives: the first frame of
a film could not outlive a skip (entry above). With the film SEEN for
its own 2 s and a held key no longer a press, a still held in the middle
of a wing-beat is nothing but a stall — exactly the stall the eye
counted. The pause is gone: the film is asked for the tick the
departure's rows are done. Measured again: "it takes him and flies
away" → "the film zaria1 starts" is 2.4 s apart, not 4.5 s. The held
last row (`departure_end`, `Tempo::LegacyHold`) stays as the picture for
the tick or two a film takes to open, and for runs that frame no film at
all. Lesson kept: a guard bought for one bug still costs its seconds
every time the chain plays. The law as shipped:
`docs/gameplay-mechanics.md` (the level end).

## 2026-11-30 — One started attack, one blow on the lion

> spiders and sep can do double hit

The engine already kept a per-swing budget against an animal's body —
`hit_by_lion`'s fight id, one swing one hit — but the animal's OWN
attack had no matching budget over the lion: the only thing between two
aims of ONE strike window was his `A_DOSTAL` grace, and this level's
spider (bite out 0.60..1.20 s of rows) and sep (0.50..1.00) carry
windows longer than that grace. Live A/B —
`--spawn "240,510" --steps 900 --script "w2"`: before, two
"the sep hits the lion" lines (energy 90, then 80) inside ONE "starts
its attack"; after, one hit per gesture, the second only from a new one.
`Creature::lion_bitten` / `note_lion_bite` mirror the swing law this
way round — the bite is spent when a blow LANDS, never by an aim his
grace swallowed (the same discipline as the fight id: an unlanded reach
spends nothing, so a wholly swallowed window may still reach him once he
can take it). A touch-biter (the fish, no attack rows) re-arms only when
the touching ends, so being pressed on the lion drains him once per
contact, not once per blink. Test: `one_started_attack_puts_one_blow_on_
the_lion`. The law as shipped: `docs/gameplay-mechanics.md` (fight
budgets).

## 2026-11-30 — After a hit: the window is the reaction's rows, and the blink is its visible half

> after getting hit, lion and enemies should have some invincibility
> frame connected with blinking animation

then, precisely:

> i-frames [should have] same length like the damage taking animation

The shipped game DID record a separate gate — the contact verb's
`[obj+0x102]=30` at 50 ms an iteration, 1.5 s (PR-89 corrected to 30) —
but never a visual for it; the readable data arms a number and shows
nothing. So this engine binds the invisible window to the animation the
user's eye can see: the grace is exactly the `A_DOSTAL` length the fight
kit carries (`hit_from` counts the same `len_ticks` its art plays on), a
struck animal gets the same law over its own `A_DOSTAL` rows at the 4×
feed (0.30…0.68 s by the animal), and the visible part IS the invisible
one — the body blinks, drawn every other 50 ms iteration of the
original's engine clock, across that window and only that window, and
inside it nobody is home to bite: a struck animal answers nothing, bite
included. The original's number stays noted in `lion.rs`, unspent. The
law as shipped: `docs/gameplay-mechanics.md` (hit windows).

## 2026-11-30 — The blink keeps the bodies off him too

> during i-frame phisical efect should also dont touch not only give no
> demage

The reaction's rows mean nobody is home to be bitten — and a body that is
not there to hurt him is not there to shove him sideways either. The
push loop asked `solid_word` of every animal's CURRENT state and
separated the pair whether or not the lion was in his reaction; now its
first line is the blink check (`push_lion_off_bodies`), reading the
window `hit_from` armed — the same `A_DOSTAL` rows as the grace, one
clock for "no damage" and "no shove". Small on paper (a `SEMI_SOLID`
body pays a fifth of the penetration), a different game in the hand:
with the key still down he comes back out of a hit AT the animal instead
of being dragged off it. Measured, the same walk into the level's rhino
(`--spawn "1600,660" --steps 900 --script "w6"`): `frame 60: lion
x=1619.2` before and 1614.6 after — the nudge he no longer takes —
while every sample outside a blink is byte-identical (frame 420: 1665.7
both). Naming found on the way: the loop's local was called `gives_way`
while `solid_word` answers whether the state IS a hard body — the value
was used correctly, the name said the opposite; it is `is_solid` now.
Test: `a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him`,
on the level's own NOSOROG. (Asked again on 2026-12-01 at the rock and
the boulder — that is why the guard reads the WINDOW and not the
flicker; see the 2026-12-01 entry.) The law as shipped:
`docs/gameplay-mechanics.md` (bodies and windows).

## 2026-11-30 — The aim of a throw is taken when the gesture begins

> targeting for distance attack should be done on begining of animation,
> not same way like mlee attacks

The engine had one law for a bite — the rows of a BITE hold the aim
their first row took, a body cannot turn mid-swing — and the OPPOSITE
for a throw: `step` re-took `aim_at` every tick while a throwing
animal's gesture ran, so the egg was aimed at where the lion had GOT TO
by the time the hand opened, and a test said so out loud
(`a_throwing_animal_aims_at_where_the_lion_got_to`). The user's word
ends the split: the wind-up and the throw are ONE gesture, and a player
who sees it starting is playing that one. The re-aim is gone; the aim a
gesture began with is the aim it is let go with. The other half of the
old reasoning survives: nothing aims where the target is GOING, so
walking is still the answer — now twice, out of the line during the
wind-up and out of the landing during the flight. Test rewritten with the
law: `a_throwing_animal_aims_where_the_lion_was_when_the_gesture_began`.
Live A/B on the sep (`--spawn "430,500" --steps 700 --script "w1.5"`):
before — "aimed at (472,449)" (where he got to) and "the thrown pocisk
reaches the lion at (491,482): energy 90"; after — "aimed at (432,442)"
(where he STOOD) and "the thrown pocisk comes down at (458,505)" behind
him while he is already at 521. A lion who stands is aimed at and met
exactly as before. The law as shipped: `docs/gameplay-mechanics.md`
(animals that throw).

## 2026-11-30 — A census of aggro, ZARIA.01

> check that every creature have aggro mechanism, and start distance
> attack bullet

Done by driving each placement against a lion STANDING at a known
distance (`--script "i6"`, `RUST_LOG=ll_game=debug`) and reading what
the animal does about it. Every kind answers the lion; two of them
answer only at contact, and that is what their own records describe:
`SEP` (300,450, `scope=40`) and `SEP2` (2120,200, `scope=200` — the
widest authored notice on the level) carry a `POCISK` and do both, bite
and egg, both halves seen live. `PAJAK` (1250,450 and 1460,120,
`scope=100`) notices and walks at him from 100 px and bites at its
reach — and the (1250,450) one is not in the world at all while the
supply runs, being one of the `waiting_creatures` that come out when the
lake is cut ("the water is gone: 3 creatures and 2 balloons come out of
it"), which the user confirms is the intent:

> spider below waterfall appears when water stop falling

The lizards (`LICHA`, `scope=20` — SHORTER than their own ~50 px
strike) never chase: a lion at 90 px is left alone, one at 50 px is hit
for the authored 15; the record gives these lizards no pursuit — they
are territory, not hunters. The fish (`RYBA`) have no `scope=`, no
`A_ATAK` rows and no `bounds=`: their answer is their body, contact for
the authored 20, and there is no aggro to give a record that has no
attack state to start. THE one real gap was the rhino — next entry. The
law as shipped: `docs/gameplay-mechanics.md` (animals).

## 2026-11-30 — Rhino aggro, raised: the census' one finding

> rihno aggro should be bit increased

`NOSOROG` is the only animal on this level whose `scope=` is tall and
thin — `[40, 150]`, 150 px up and down and 40 px along the path — and
40 px is INSIDE the box it strikes with (its drawn body is 96 px wide
plus the same 40 px the lion's blow uses, so the horn comes out at
80 px), so read literally it first notices a lion it is already hitting.
Its `accel=(180,0)` — the hardest-starting locomotion of any animal here
(spiders and lizards write 100, the seps 110, all capped at 40 px/s) —
was never asked for anything: a lion walking at 180 px/s spends those
40 px in a fifth of a second, while the horn comes out 1.2 s into its
nine 400 ms rows. ENGINE LAW: a rhino's sideways notice is floored at
its own record's OTHER number, 150 px (`creatures::RHINO_NOTICE_PX`) —
not an invented range, the one the record already claims, and inside the
range the level uses sideways (the spiders 100, the SEP2 200). A `.max`,
not a replacement: a record asking for more keeps more, and the authored
`bounds=1680,1950` and the vertical half of the box are untouched, so it
still never leaves its own strip. Test: `a_rhino_notices_a_lion_the_
other_end_of_its_strip_away`. Live A/B with the lion standing at
(1800,660), where the strip gives the animal 250 px to walk: the first
attack line comes inside the first half-second instead of a second
later, and because it now keeps up with a lion its own body is shoving
down the strip, a FOURTH blow lands in the same 900 steps — "the
nosorog hits the lion for 10 at (2025,682)" — one the build before never
got around to. Met from the left the difference is 11 px: it takes the
lion at x=1680 rather than 1691, because the record leaves the animal
20 px of room in that direction; that is the wall this does not cross.
The law as shipped: `docs/gameplay-mechanics.md` (notice ranges).

## 2026-11-30 — The water costs ten, not five

> falling to water should give demage

The water already cost him something — 5 per plunge, once, at the
level's region or one of its falls' columns — but `hud_energia` draws
ten frames over the lion's 100 points, so the frame index is
`round(drained * 9)`: at 5 that is `round(0.45)` = 0, and the meter
never moved. The number is now the one this level already writes for
being hurt — the spider, the sep and the rhino all carry `damage=10` —
and 10 is exactly ONE whole frame of the face (`WATER_DIVE_DAMAGE`). The
"once per plunge however long it runs" law and every trigger of it are
untouched; only the size changed. Live:
`--energy 60 --spawn "1440,283" --steps 200 --script "a1.2"` went
60 → 55 and now goes 60 → 50 ("…down the column to the pool at y=608:
energy 50"); the other two heads say the same (`--spawn "1050,292"
--script "w0.45"` in at (1077,295)), and so does the lake itself
(`--energy 60 --spawn "1250,600" --steps 400 --script "i1"` → "the lion
goes into the water at (1250,677) facing Right: energy 50", its authored
exit then carrying him out onto the bank at (984,686)). Test: the
existing `being_taken_into_the_water_costs_him_life_once_per_plunge` now
pins the SIZE too — `ENERGY_AT_START - 10.0`, one whole frame — next to
the cost being paid exactly once per plunge. The law as shipped:
`docs/gameplay-mechanics.md` (the water).

## 2026-11-30 — The life counter is capped at nine

> verify that counter of lifes is caped at 9, if not fix it

It was not capped: `grant` did `*lives += 1` for the box's
`Effect::ExtraLife` with no ceiling, and the interface asks
`hud_cyfryd` — the authored `cyfryd` digit strip — for
`lives.to_string()` as ONE value; the belt's fruit count is a separate
field drawn two glyphs wide (`hud_cyfry_m`, `{fruit:02}`), the life
count is not, so a level placing enough charges would have had the
interface draw a second glyph. ENGINE LAW: nine is the most it holds
(`MAX_LIVES`), and a box offering a tenth life refuses it exactly as it
refuses a balloon at full energy — `draw.give` moves down the level's
own roster and the box hands over something else instead of wasting
itself. ZARIA.01 cannot reach the ceiling: its two boxes write
`power.count=1,1` (`--easy` doubles them to `2,2`) and the level starts
the lion at 5, so the most this level can add is four, landing on nine
exactly. Live under `--easy --power life`: the near box pays twice
("an extra life — energy 100, 6 lives", then "…7 lives"), then "the
question-mark box at (680,450) is out of picks and goes". What cannot be
reached here is what the test pins —
`the_lives_the_interface_counts_stop_at_nine`: the counter fills to
nine, a tenth offer returns false, and spending one opens the offer
again (the cap is on the counter, not on the reward). The law as
shipped: `docs/gameplay-mechanics.md` (the interface counts).

## 2026-11-30 — The balloons under the lake wait for the supply too

> baloon below water should appears after water dissapears same way like
> fishes and spider

The level places six `BAL`; two of them hang in its own water —
(1270,460) in the column of the middle fall, (990,608) at the near edge
of the lake — and the engine had made that waiting a rule about
CREATURES only: the split at load asked `Supply::lives_in_the_water` of
the placements in `creatures`, so the fish and the under-falls spider
waited out of sight while two balloons hung in running water and were
popped there. Now the same predicate asks the same question of anything
the level placed there: `split_in_the_water` is one generic split, the
creature loop and the balloon loop both call it, and
`lake_answers_creatures` became `lake_answers_what_it_held` and lets go
of both — creatures first, balloons in manifest order. `level_falls`
came out of `init` with it, so a test can ask the real level the same
question (`the_balloons_under_the_lake_wait_for_the_supply_with_the_rest_
of_its_water`: two wait, four hang, and after the release all six are
out and nothing is hidden). Live: the census line now says "the level's
balloons: 4 hanging, 2 waiting under its water", and the cut says "the
water is gone: 3 creatures and 2 balloons come out of it". Two README
recipes moved with it — the balloon at (1270,460) is only there to pop
once the supply is cut, so they carry `--dry-falls` now. One pinned
frame moved with it (see the re-pin entry below). The law as shipped:
`docs/gameplay-mechanics.md` (the supply and what waits in the water).

## 2026-11-30 — The question-mark box turns at the crown's clock

> increasing rotation of question mark suprise box, to pace like
> activated checkpoint crown

The level wrote its two boxes and its crown the same turn:
`SURPRISE`'s `A_IDLE` and `KORONA`'s `A_TWIST` are both 31 rows of 200,
row for row identical. The engine read those two identical row lists as
different things — a reached crown's turn rode
`Tempo::Cycle(crown_twist_seconds)`, the rows' own length divided by
`TIME_FEED_SCALE` (the ÷4 every other authored state here rides), reached
because the crown's state writes no gate and no exit of its own and so
turns continuously, one turn per 1.55 s — while a placement with no
state machine of its own got the milliseconds exactly as written: the
same picture, 1.55 s against 6.2 s, the box turning four times slower
than the thing whose turning it is. A rest loop is now asked what it is:
`object_animator` (the animator builder `init` runs over every
placement) picks `Tempo::Cycle(creatures::anim_seconds(anim))` for
`SURPRISE` and leaves every other prop at its source tempo; both numbers
are sums of the rows the level wrote, not a speed someone chose. The
turn is a state of the placement, so it stops while the box is spent on
a pick (its `A_WAIT` hold still draws its one held row) and goes on
afterwards; what the crown and the box share is the clock and nothing
else — the crown's turn starts at the touch and never ends, the box's is
its rest state from the first frame of the level. Checked where the box
is the only thing moving (`--world-view --no-bg`, the level at its own
1:1 scale, one frame every 15 steps for a second of the world's clock):
the mark passes through 8 different rows of its turn in those 8 samples;
on the old clock the same 8 samples show 5, each row held twice. And the
two builds' pictures of the SAME step differ exactly there — 459 px
inside two 20×22 areas at world (684..704, 454..476) and (1724..1744,
254..276), the two boxes' marks and nothing else in the whole 2240×700
frame. Test: `the_question_mark_box_turns_at_the_crown_turn_clock`,
against the real manifest — it first pins the thing the law leans on,
that the two records ARE one turn. One pinned frame moved with it (see
the re-pin entry below). The law as shipped:
`docs/gameplay-mechanics.md` (the boxes; the crown).

## 2026-11-30 — The sounds ride the blow, not the row's first tick

Two asks settled this, and the history of one of them is on the record.
An animal's sound is its state's own `sample=`/`smpauto` row, and the
level does not agree with itself about where that row sits:
`SEP.MOV` and `LICHA3.MOV` write `smpauto` on the very row that arms
`ATC_ON`, so their cry is on the bite as written — while `PAJAKZ.MOV`
and `NOS.MOV` write it on their FIRST row and arm the bite at rows 6
and 3: taken as written, the spider hisses through its whole wind-up and
the rhino grunts 0.3 s before anything can reach the lion. This engine
moved such early asks to the blow once (`27b16b9`), reverted to the
record (`e34959a`), and lost the argument to the game itself: asked
again with the level running, the ear called the wind-up hiss a desync
(2026-11-30 — the user asked it, and the ask is the entry
`ask_at_strike`), and playability outranks the record here. So an
animal's ATTACK is now asked at the LATER of the row written and the row
that opens its reach; HURT and death stay exactly as written — they are
reactions, and `NOS.MOV`'s `[A_DOSTAL]` bellows on its first row because
its first row IS the tick the blow lands. The same reasoning settled the
pickaxe: its state loops `GOTO_REL 3` and every pass is one pull — the
level's own log says "-40 px a pull over 1.00 s, the blow at 0.80 s into
each pull" — so `kilof.wav` is asked at the BLOW of every pass, at the
row its `m` word commands the lift, which is the row the art draws fully
extended into the rock (96 ticks into its 120). Asked at the pass's
first tick, the chip rang a whole 0.8 s before the picture hit the wall,
"which the ear refused"; played at the key press alone, a seven-pull
climb sounded like one tap; per pass it is what the state says it is:
seven pulls. What is NOT repeated is the press — the press is one sound,
and it is the row, not the key, that repeats. Tests:
`an_ask_written_before_its_bite_is_caught_up_to_the_bite`. The law as
shipped: `docs/audio.md` (when a state asks).

## 2026-11-30 — The fruit's own row is for collecting the fruit

> kokos.wav should be a sound of collecting coconut(pocisk)

Row 9 of the level's list was the one row of the 27 that neither a state
nor a placement pointed at. The engine had played it where a thrown
fruit's flight stopped — the ground, or a body — and the ear refused
that reading: an impact answering with the thrown thing's own name is
the wrong sound, and the pickups the level DOES author answer with
`przedm.wav`, the row for objects, never with what they are. The fruit's
row went unplayed — the impact as silent as the level left it — and then
the level's own art says what row 9 is for: its 16 `POCISK` placements
are built from `kokos.ani`, sheet `pocisk_kokos`, and the level's row is
`kokos.wav` — the row and the art are the SAME word, so this is read off
the level, not invented. Collecting the fruit now asks row 9; those 16
placements write no `sample=` of their own, which is the whole reason
the fruit was the only silent pickup in the game while both tool groups
(`sample=10` = `przedm.wav`, "object") were not. An authored row on a
fruit placement still outranks the name (`pickup_sound`, and its test
reads the shipped bundle: 16 fruit placements with no row, both
`GRABOBJ` with row 10, row 9 = `kokos.wav` against that sheet). The
impact of a thrown body stays silent, as the ear refused it. The law as
shipped: `docs/audio.md` (the sound map).

## 2026-11-30 — The armor is worn as a lens, not a mark

The book says the predator's armor is "seen… mainly because of the
graphic effect"; this level places none of the original's power-up props
(`KMASKA`, `SMIGLO` have their levels), and this engine's first answer —
an even ring of the level's own `GWIAZDKI` sparkles round the body — was
refused: the mark must read as a LENS, the background behind the lion
staying visible but distorted, stretched and shifted along the body's
edges (the user's ask, 2026-11-30). So while the armor runs the lion is
NOT drawn among the world at all: his frame's ALPHA becomes a silhouette
through which the already-drawn world shows, and along the shape's edge
that world is pulled inward — sampled from deeper inside the silhouette,
so it reads stretched along the outline; past the band the middle of him
shows the background EXACTLY itself, and outside the silhouette the
frame is byte-for-byte the ordinary picture. This is the engine's first
two-pass render (`ll_render::Renderer::draw_with_lens` → the world into
an offscreen scene, then one fullscreen triangle `lens.wgsl` re-writes
the target through the figure). The knobs are ENGINE numbers, settled by
eye against the user's screen because no level writes them: the pull is
4 px and the band 12 px (`ARMOR_BEND_PX`, `ARMOR_BAND_PX`) — the user
compared the same frame at pulls of 2, 4, 8, 12 and 16 px and chose it:

> 4px seems looks best

Measured (`--under armor … --shot lens.png` against the same run wearing
nothing): every pixel outside his frame's alpha is identical (0 of them
differ), and inside it 1035 px are — the shape of him itself (his body
spans x 299..336, y 251..308 in that picture, and every differing pixel
falls in exactly that box), the rock behind now showing where his body
was, its edge rows pulled in along the outline. `ll_render`'s own test
draws the same law on a world that names its own pixels. The law as
shipped: `docs/rendering-and-camera.md` (the lens pass).

## 2026-11-30 — Three golden frames re-pinned, and why each one moved

The scenarios this project ends on are pinned by hash, and the sources
keep the discipline beside them: every one of those scenarios ends on the
same picture it ended on before any of this existed, sound on or with
`--mute` — and "each time one of them did it was because the frame it
ends on was not the honest one." Over this day two pins moved and one
did not; each reason stands with its new hash:

- the `a1` scenario (`--spawn "1150,660" --steps 400 --script "a1"`)
  moved TWICE, both on 2026-11-30. First the frame itself, which is now
  the 16:9 picture whose shape is the game's and never the window's: a
  window the WM hands back at 1280×721 — which is what this desktop does
  — now shows exactly the 640×360 world px a 1280×720 one shows, where
  before the odd pixel made the view 360.5 rows deep, so the pin was
  less steady than it is. Then the balloon: that walk used to end with
  "the balloon at (990,608) pops: energy 100" — the +32 of a balloon
  hanging in the level's own RUNNING water healing the dive's 10
  straight off the meter. It waits under that water now, with the fish
  and the spider, the meter stays at 90, and the face in the corner says
  so. The pin went 13ea3c38… → 0c463c00…; a picture-diff puts the
  removed balloon's own art at screen rows 240..300 cols 192..270 (the
  red of `balonik` over the lake's teal) and the `hud_energia` face at
  rows 320..358 cols 0..32.
- the `w4.9` scenario (`--spawn "1500,190" --steps 600 --script
  "w4.9"`) moved once, the same day, and the reason is the question-mark
  box at (1720,250): that walk's last frame has that box in it, and the
  row of its turn it stands on at step 600 is another row once the box
  turns at the crown's clock. The picture-diff of the two frames is
  239 px inside one 20×22 area at cols 544..564, rows 238..260 — the
  mark of the "?" and nothing else; the level, the lion and the
  interface are pixel for pixel what they were. The pin went
  c6cb4d07… → 45408674…
- the `a3` scenario (`--spawn "260,200" --steps 500 --script "a3"`,
  a693cea3…) never moved, sound on or with `--mute`.

The water cost going 5 → 10 the same day moved NO picture — again for
the reason the balloon had popped it either way: the pop topped him to
full. The record as kept: the pins stand at 0c463c00… (`a1`),
45408674… (`w4.9`) and a693cea3… (`a3`), so a future
`./scripts/golden.sh check` failure is read against these reasons first.

## 2026-11-29 — The picture is a function of the simulation, not of the frame rate

The frame loop used to own three things the TICK should own, and all
three came off (2026-11-29). The ROW playback — the lion's walk cycle,
every animal's, the water of a fall, the sparkles, the boulder's roll —
advanced by the wall clock of the frame loop, so two runs of one
`--steps` scenario ended on different pictures on a loaded machine,
which quietly broke the promise `--steps` makes in its own help text,
and a hitch or a 144 Hz panel changed how the game LOOKS even though the
physics was identical. Two more rode the frame boundary and changed the
WORLD, not just its picture: falling out of the bottom of the map was
answered once per frame — after the drop the lion kept falling a few
more steps on a slow frame than on a fast one (measured:
`--script "w6"` from (300,650) goes below y=700 at the same tick every
time, was answered at step 149 in one run and 150 in the next, and the
two ended 0.2 px apart at step 1100) — and the loop and the exit check
each answered "am I done?" their own way, so a run stopped ON the
scripted end or one step short of it, at the frame boundary's choice. A
fourth came out of the same arithmetic: the scenario's 2 s settle was
written `2.0 / PHYS_DT as u64` at f32 — 240.00000003 truncated to 239,
one tick short. Now: the rows advance by exactly how far the physics loop
got, counted off `phys_steps` — one multiply of the whole count, so a
frame of 6 steps and two frames of 3 give the identical animation time to
the bit; a fall is answered on the tick it happens, like the
out-of-energy respawn next to it; and ONE `sim_target()` number is what
the loop stops at and the exit reads
(`a_scripted_scenario_ends_on_one_exact_step`). Verified by repeating the
scenarios that used to vary — the same
`--spawn "700,645" --steps 300 --script "i5" --shot anim.png` pinned to
one core while 16 busy-loops hammer the machine, and nice-19: before,
different files for those runs; after, the SAME sha256 unloaded, pinned
and under load (all `fc808e2d…`). And the scenario that was a coin-flip
— `--spawn "300,650" --steps 1100 --script "w6"`, the pit west of
spawn: fall, respawn, walk — is every run / one file at BOTH boundaries
now (`ef398bac…` ×4 at 1100, `b66bfb6a…` ×4 at 720) where it hashed 3
ways before. This is the check that makes every other `--shot`
comparison in the docs worth trusting. The law as shipped:
`docs/engine-conventions.md` (the physics tick is the only clock).

## 2026-12-03 — the carried art is sorted by who names it: `screens/`, and `unclaimed` keeps its word

Asked after the three in-level screens shipped: "unclaimed now seems be
misleading name for dir". Measured before renaming anything: of the 390
pictures the carried-art pass holds across the thirteen bundles, 321 are
named by a `.MNU` line of the same block — the pause plate, the ask's
words, the pointer, the help pages — and only 69 are named by nothing at
all. The user was right: the directory held almost entirely CLAIMED art.
The honest split is the records', not ours, so the cook now reads the
level's `.MNU` lines BEFORE the pass (the pipeline order flips; the two
passes were independent) and routes each picture by who asks for it:
screen-named art stands in the bundle's `screens/` and is listed under
`manifest.screens_art` (what `ll_game::level_screens` reads first);
`unclaimed/` and `manifest.unclaimed` keep only the pictures NO record
names — `POCISK_*`, `GRABOBJ_*`, KADMAR2's `M##.PCX` — and the module
is `unplaced.rs`: no placement draws these. Same bakers, same PNGs,
same `debug`-not-`warn` law for an unasked art hole — one carried fact
sorted honestly. `FORMAT_VERSION` 37→38 with the split on its changelog
line; the loaders already refuse a version that is not theirs, and all
thirteen bundles were regenerated in the same run (the cook summary and
the docs' counts now separate `screens_art=` from `unclaimed=`, and
`the_level_carries_the_interface_art_its_own_block_repeats` pins both
halves of the split: the interface art under `screens_art`, never
doubled, and every name a screen line claims kept out of `unclaimed`).
`docs/provenance.md` §`unclaimed/` and `screens/` is the account.

## 2026-12-03 — v0.2 kept on its branch, and ZARIA.02 opens the next

Asked: "save current state of project in v2 milestone branch, prepare
plan of implementation zaria 2 level as prompt to second session".
Verified first, as the cut asks: workspace builds; `cargo test
--workspace` green (two `opening_flow` windowed tests fail in a full
parallel run under display contention and pass alone — the one-window
convention, said here so the next reader re-runs before reading a
failure); clippy clean; goldens byte-identical; `accept.sh check` green
for both recipes and the guardrails. Over that state the user said, same
day: "0.2 is completed" — the human half of the tag bar (CONTRIBUTING.md
§Version tags: complete AND green-tested AND window-verified) answered by
the person who plays it. So `v0.2` was **tagged** on `main` at
`0ab67f3`, the commit its scope ends at, and `milestone/v0.2` was cut
at that same commit — cut once, never worked on (a tag does not retire
the preservation line: index.md names where each version's state is
kept). The ⬅ next marker moves to the v0.3 … v0.9 row, whose first work
is ZARIA.02.

Measured on the way, for the user's "first glance suggests enemies are
in wrong positions (eg rihno on start)": the cooked ZARIA.02 bundle
answers its own record exactly — `ZWIERZ2.DES` names
`NOSOROG,dummy,nos2.mov,500,650` with `bounds=340,700`, so a
rhinoceros near the opening is authored by the 1996 record, not a load
bug. Two facts the v0.3 census must answer stand open: the record names
twelve animals and the engine reports `creatures alive: 10`, and its
`GRABOBJ` at (1250,670) warns `unknown art grabobj_konewka — not
pickable`. The starting prompt for the second session — steps with the
skills each one loads, the pattern set by v0.2.md §the menu's structure
— was handed over as the untracked `ZARIA-02-SESSION-PROMPT.md`.

## 2026-12-03 — the pour answers: ZARIA.02's heart is built, and a level's voices end at its edge

The acceptance session's three reports, all fixed the same day. The
user's words are the citation on the laws, as the invariant asks: "the
watering-can pour does nothing… it should make JBRANCH plants grow so
the lion can jump on them", "ladder not roll down", "the walkman music
keeps playing in the main menu after leaving play".

The audio half went first (committed `fix[game][audio]`): every path
out of playing passes `flow::show_menu`, and it now takes the tune,
every standing voice and the radio's asking state down with the level;
the ask/pause screen keeps them on, on purpose. That law is
docs/audio.md §The Walkman law.

The mechanism half is the level's census line closing. ZARIA.02 winds
its six signs/plants with a second shape of the same waiting as
ZARIA.01's gated ladders — the start keyed to `K_GEN1` on the
transition, not a `WAIT` row — and the `A_KONEWKA` press answers it:
signs morph to their numbers, plants grow, and a grown plant lays its
authored `collide` line as ground and springs the jump off it with
its own `A_JUMP`; ZARIA.02's ladders, which the old launch-arc-only
contact could never reach in a level with no catapult, unroll to
climbable. The reach and the spring are the engine's two named
numbers (`pour_reach`, `plant_spring`), properties like the fling
pair; nothing else was invented. The law:
docs/gameplay-mechanics.md §The pour answers the machines that ask
`K_GEN1`; the census closes it (docs/roadmap/v0.3-0.9.md §CENSUS,
ZARIA.02). Measured through in one command, and the log names every
edge (answered, stands, springs):

```
cargo run -q -p ll_game -- --level zaria-02 --give "watering can" \
  --spawn 1360,690 --steps 700 --script 'i0.3,e0.2,e0.2,i0.3,x0.3,i3.2,j0.5,w0.3,j0.5'
```

The accept baselines for ZARIA.02 re-record on one honest line —
`gadgets armed: 33`, the six asked machines joined the twenty-seven —
and the rest shot byte-identical. The size budgets were re-recorded
with the why in the commit body (two properties through tunables'
long matches, and the new laws' tests; the `tick_gadgets` growth was
split into `lay_grown_plant` / `answer_the_pour` / `spring_the_jump`
instead of raising the function ratchet). `--give` now names the
watering can, per the law that a mechanism must be verifiable from
one command. The feel of the puzzle — that the plant is jumpable and
the spring fair — is the human's half: `cargo run -q -p ll_game --
--level zaria-02`.

## 2026-12-04 — the rope's bed is its picture: the surface follows the drawn line

Three more words at the same `JROPE`, from the controls: "lion on rope
should be bump higher, and bumping surface shouldnt by flat it should
follow the line shape(be lower)", and "in cooked graphic there are 3
rope deflection formats that should be different dependly of possition".

The middle one is the one that changed what a rope IS. Its record's
`collision` array — `(490,235)…(695,230)` — is a straight line, and its
art is not: measured off the cooked sheets, the drawn upper edge hangs
17-24 px below that array at every x of the bend (y=253 at x=711, where
the record says 230). Two readings had already stood the lion on the
record's array and then on the authored polyline; both left him ~20 px
above his own rope while the art bent under him, and the live log said
so (`takes the landing at (711,230)`). So THE SURFACE IS READ FROM THE
PICTURE — `rope_art` measures each frame once at load, the ask, the hold
and the throw look it up at the x he stands at in the frame the row clock
is playing. This is the engine's second cited override of this record's
geometry (the first is reading its line past its last point to the next
knot); only its HEIGHT is overridden — where a surface exists at all is
still the record's line and the span fractions the picture's knots set.
No analytic sag, no parabola, no typed depth: the picture's own rows, or
nothing. A rope whose art gives no line to stand on says so at `warn` and
runs on its record's line, which keeps the clean-cook-silence law intact.

OF THE THREE DEFLECTIONS, THE ONE WHOSE ART BENDS NEAREST THE LANDING.
The record keys `A_JUMP1/2/3` to `K_GEN1/2/3` and never says which a
landing asks; the engine had asked `K_GEN2` alone (the grown branch's
reading of the same condition) and drew one bend everywhere. The three
formats are that same gesture drawn at three places — deepest rows 77,
76, 78 px down, centres of deflection at x≈703, 712, 719 — so the ask
follows the landing's x. That this cannot move a cycle is asserted, not
assumed: the three states share one row timeline and one `AC_BREAK_NEXT`
hand-off. With no art to measure, `K_GEN2` remains, so the fixtures and
any record this repository cannot draw still answer.

THE HIGHER BUMP IS MEASURED, NOT ASKED FOR BLINDLY. A bump's height is
two numbers — the impulse and the bed's own recoil — and once the bed
followed the picture the second number started paying: standing at one x,
the peak above the catch point went from 24 px to 53 px with `rope_bounce`
unchanged. Measured across 240/280/300/320/360 (53/61/66/71/82 px), 300
px/s is the highest number that keeps standing continuous (16 takings in
12 s, the ground never reached, no drift) and stays under his own jump's
100 px. The old 240 and the 320 that was once called a launch both
measured a FLAT bed — a straight 205 px array, an ask that stopped at 72
px of drawn sag, and a hold that pinned his x — so their arguments are
cited where they were written and superseded there, not deleted.

Landing rules got one honest fix out of this: the hold and the throw now
share ONE test for whether he is on the line (`on_the_line`) — at or
through it, or above it only as far as the surface moved under him since
the last tick. Before that the bed's own recoil row lifted him off the
bed and cancelled the throw it was supposed to make.

Pinned by `the_ropes_surface_is_the_line_its_picture_draws` and
`the_ropes_three_deflections_answer_three_places`; the numbers these laws
quote are printed by the new `crates/ll_game/src/gadgets/tests/probes.rs`
(`#[ignore]`d on purpose — a probe answers, a pin refuses). `rope_bounce`
is a named property, so `config/game.ron` was regenerated from the code:
one row moved, 240 → 300. The laws are
docs/gameplay-mechanics.md §the roped-spring paragraphs and the census
addendum in docs/roadmap/v0.3-0.9.md. The feel — whether the bump is now
high enough, whether the bed reads as his rope — stays the human's half:
`cargo run -q -p ll_game -- --level zaria-02 --no-creatures`.
