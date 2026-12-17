# ENA.03 Level Implementation Status

Dedicated status tracker for the underwater stage **`ENA.03`**
(`assets_cooked/ena-03/`, Chapter 4 in `config/catalog.ron`). Separates verified
mechanics, applied fixes, and the audited aquatic cast from remaining sign-off
work so future sessions do not scatter ad-hoc comments in source code.

## Currently Implemented & Headlessly Verified Mechanics

All core ENA.03 progression legs are registered in `config/catalog.ron`,
scripted in `scripts/recipes/ena-03.sh` (9 log routes + 4 shot routes), and
verified deterministically with zero GPU/audio hardware via `cargo test-sim ena_`
(`headless::tests::ena_headless_*`):

- **Underwater swimming medium (`crates/ll_game/src/lion/swim.rs`):** Zero-gravity
  8-way water steering (`A_TO_SWIM`, `A_SWIM`, `A_UP`, `A_DOWN`, decorative
  `A_TURN`), `blokady=` side walls, `sufity=` ceiling clamping, bottom landing
  (`AC_DUP` → `A_STAND`), and coral stem ink faces (`aniback_krzak`).
- **Harpoon weapon family (`crates/ll_game/src/lion/fire.rs`,
  `crates/ll_game/src/harpoon.rs`):** Water (`A_FIRE_FWD`, `A_FIRE_UP`,
  `A_FIRE_DN`) and seabed (`Walk`/`Stand`) firing poses; a pose's shot and its
  sound ask at its THROW ROW — the first full-tempo row after any wind-up rows,
  where the picture actually throws (2026-12-17, replacing the `smpauto` row 0
  ask for the wind-up trio) — and the bolt leaves at that row's frame's drawn
  tool tip (ink-measured muzzles), straight-line bolt travel, animal hit damage,
  and destructible rock wall (`SKALA_A` → `SKALA` crumble uncovering `KORONA`
  checkpoint at `(1500, 350)`).
- **Reins & seahorse ride (`crates/ll_game/src/items.rs`,
  `crates/ll_game/src/lion/ride.rs`):** Collectible `GRABOBJ` reins at
  `(330, 500)` occupying belt frame 1, `KONIK` seahorse mount trigger at
  `(5044, 444)–(5056, 456)`, east corridor traversal past `x=5170` to
  the mark the level stands at its own corridor mouth (the `ZONE`
  `(5170, 0)–(5300, 1000)`, so the ride ends at `x=5268`, a body half short
  of that band's face — `MountRide::corridor_face`),
  the pair turned to face the way it is going, the ride splitting the sit-once
  animation from the seated-riding cycle (`LevelFinish::ride_cycle_start`,
  `Lion::still_boarding_the_mount`) with the mount standing its ground while
  the pair climbs on (`Lion::boarded_at`), that ending sheet drawn at one
  horizontal registration so the pair stays one figure (`LevelFinish::
  pair_registration`), and level-end handoff
  (`A_FINISH_LEVEL` → `A_CHANGE_LEVEL` → `Action::ChangeLevel`).
- **The carried corridor (`crates/ll_game/src/lion/current.rs`,
  `crates/ll_game/src/level_build.rs`):** the lane-block passage from its
  first lane block (`x=1600`) to its far wall (`x=4880`) carries a
  body east at the named property corridor_current_px_s (150 px/s) as a
  floor on any eastward ask — the gait and the seabed walk both — and
  inside that band the up and down arrows steer without the swim key; past
  that wall the view gives no ground back, the sawfish school draws no pass,
  and only a level-named place (`Lion::respawn`) reopens the way back.

## Aquatic Cast Audit (`assets_cooked/ena-03/manifest.ron`)

Verified by `headless::tests::ena_headless_aquatic_cast_loads_and_steps_every_authored_species`
and cross-checked against `crates/ll_game/tests/animation_reach.rs`:

| Kind | Count | Role & verified behavior |
| --- | ---: | --- |
| `PILARYB` | 46 authored → 8 seeded | Unpositioned `(0, 0)` deathless sawfish templates seeded as 8 staggered corridor cruisers across the `RBLOK` corridor (`x=1720..4880`, `UNPRICED_HAZARD_PRICE = 30` on body contact) |
| `RBLOK` | 44 | Diagonal corridor lane blocks (`UNPRICED_HAZARD_PRICE = 30`, killable) |
| `RYBKA` | 16 | Green corridor fish (`damage = 30`, body-holds in water; its authored `energy = 5` ends at one bolt, and the end it plays is the tip-and-bubbles state its own record drew — 2026-12-16) |
| `PERLOPL` | 13 | Opening pearl-oyster ladder (`GIVE_UP_SCHOOL_PRICE = 5`, holds rungs, killable) |
| `KROPLA` / `KROPLAS` | 7 / 7 | Ceiling drip generators releasing timed falling drops priced on contact |
| `KOLC` | 4 | Sea urchins (`damage = 30`) |
| `KOTWICA` | 2 | Chain-hung anchors on parallax plane `(130, 130)`; the price is asked at a 60 px box at the metal, `level_build::ANCHOR_METAL_SIDE_PX` measured off the swing frames (2026-12-16), never at the chain or the picture's canvas |
| `PIRANIA`, `KRAB`, `ROZGW` | 2 each | Corridor & seabed fauna (`damage = 30`, killable) |
| `RMLOT`, `RPILA`, `REKIN` | 1 each | Hammerhead, sawshark, and shark hazards (`damage = 30`) |
| `SKALA_A` / `SKALA` | 1 / 1 | 3-bolt destructible rock wall hiding `KORONA` checkpoint |
| `KONIK`, `GRABOBJ` | 1 / 1 | Seahorse mount (`(4996, 450)`) and collectible reins (`(330, 500)`) |
| `PILAGEN` | 2 | Sawfish generators (`A_GEN` unasked; unpositioned `PILARYB` templates are seeded directly across the `RBLOK` corridor at build time) |

## Applied Mechanics Fixes

The following defects in `ENA.03` were fixed and pinned with unit and headless
route tests (run via `cargo test-sim ena_`):

1. **Per-pose shot tick isolation (`crates/ll_game/src/lion/fire.rs`):**
   Replaced flattened `FireFamily.shot_ticks: Vec<i64>` with per-pose
   `shot_ticks: [Vec<i64>; 5]`. Each pose now reads only its own `smpauto` shot
   ticks instead of merging all five poses into a single shared list.
2. **Belt-slot re-validation on water fire loop restart
   (`crates/ll_game/src/lion/fire.rs`):** Re-checks
   `asks_with_the_slot_in_hand` at each loop boundary while `use_held` is true,
   so switching from slot 0 (harpoon) to slot 1 (reins) mid-burst stops firing
   instead of continuing indefinitely.
3. **Aim and drive separated at the controls (control order of 2026-12-16,
   `crates/ll_game/src/lion/fire.rs`, `crates/ll_game/src/lion/swim.rs`):**
   the direction keys AIM and the swim key DRIVES in this level's water
   (`swim::gait_intent`); `water_pose` reads `input.up`/`input.down`
   alone, so only the vertical keys tilt the harpoon and the drive with
   the tool asks `Pose::Fwd`. (This narrows the 2026-12-13 pair-ask —
   `water_pose` had queried `asked_up` (`up || jump_held`) so Space also
   aimed Up; that pair now stands only at the seabed push-off,
   `swim::leaves_the_bottom`.)
4. **Axis-aware harpoon surface collision (`crates/ll_game/src/harpoon.rs`):**
   Vertical bolts (`ShotAxis::Up`/`Down`) skip horizontal `wall_ahead` checks
   and test upward ceiling hits through the shared `CeilingSpan` helper.
5. **Panic-free, zero-clone swimming & firing hot path
   (`crates/ll_game/src/lion/swim.rs`, `crates/ll_game/src/lion/fire.rs`):**
   Removed the last non-test `.expect()` and per-tick `roofs.clone()` in
   `step_swimming`, and wrapped `FireFamily` in `Arc` to eliminate per-tick
   deep cloning during firing.
6. **Level-scoped belt slot ownership at spawn
   (`crates/ll_game/src/items.rs`, `crates/ll_game/src/world.rs`,
   `crates/ll_game/src/level/mod.rs`):** Wired `BeltLayout::from_manifest` into
   `Inventory::starting_for` so `ENA.03` no longer cycles onto an unpainted,
   non-firing `Packa` slot before the player collects `grabobj_lejce`.
7. **Corridor sawfish (`PILARYB`) placement & contact damage
   (`crates/ll_game/src/level_build.rs`, `crates/ll_game/src/creatures.rs`,
   `crates/ll_game/src/creatures/step.rs`):** Replaced the 46 unpositioned
   `(0, 0)` zero-damage `PILARYB` templates with 8 deathless corridor cruisers
   seeded across the `RBLOK` corridor (`x = 1720..4880`, safely east of the
   `KORONA` checkpoint) across four staggered vertical lanes, dealing
   `UNPRICED_HAZARD_PRICE` (`30`) on body contact without halting on the
   5-second `A_ATAK` wind-up.
8. **Shot axis follows the aim pose (one tilt, the owner's angle)
   (`crates/ll_game/src/lion/fire.rs`, `crates/ll_game/src/harpoon.rs`):**
   Holding an aim key while firing a Walk/Stand pose aims the bolt along the
   tilt the pose names (`Pose::Up`/`Down` → `ShotAxis::Up`/`Down`), and the
   muzzle is the tilted tool's own ink tip — measured from the pose's own
   left-side muzzle, the bolt flies the tilt (pinned by
   `harpoon::tests::the_bolt_flys_the_straight_line_the_pose_named_and_nothing_pulls_it_down`
   and `ena_tilted_bolt_runs_over_a_low_face_and_ends_at_the_roof_span`).
   The tilt's own angle is **45° from the level line** — the line the pose
   art and the bullet kit are drawn at (`harpoon::TILT_ACROSS` =
   `harpoon::TILT_UP` = 1/√2), one line for both tilts. CITED, NOT KEPT:
   the owner's word of 2026-12-16 ("reduce angle of shoting during aiming
   up and down, from 45' to 25'") lowered the flight to cos 25°/sin 25°
   for one sitting, and the same sitting asked the projectile's angle back
   to the picture's line ("back to 45' angle of projectile on shoting up
   and down", docs/JOURNAL.md); the pictures were never touched.
9. **Harpoon limited range (`crates/ll_game/src/harpoon.rs`,
   `crates/ll_game/src/tunables.rs`):** A bolt ends at the engine's named
   property `harpoon_range_px` (default 480 px = half the picture's width),
   replacing the unbounded 1.5 s time-guard; a bolt over the opened wall
   place flies past every face and drops at the limit
    (`harpoon::tests::four_bolts_at_the_marked_place_loosen_the_base_and_bring_the_pile_down`).
10. **The standing wall blocks its whole column
    (`crates/ll_game/src/gadgets/surfaces.rs`):** While a `SKALA` stands in
    any state before the last, its faces are the column that corridor holds
    — from the top of the map to the bottom of the picture (`close_the_column`):
    the east face at its art's outer edge, the WEST face at the west edge of
    the `RBLOK` stair the level places this wall in (`stair_west_line`, the
    kind classified once as `level::ObjectRole::WallStair`, the reach a
    reading of the records named `WALL_BAND_REACH_PX`) — because the level
    paints that corridor closed across ~430 px and one 138 px picture is not
    the whole of it (the owner's three blocking scenarios of 2026-12-15).
    No lane wraps the silhouette's stepped waist or rises through the 17 px
    gap to the ceiling (pinned by
    `gadgets::tests::the_wall_stands_the_faces_its_states_write…` and the
    corridor sweep `…closes_the_corridor_at_every_line_he_can_reach`).
11. **A wall loosens one row of its OWN cycle per bolt, and the fourth
     bolt brings the pile down (`crates/ll_game/src/gadgets.rs`,
     `crates/ll_game/src/tunables.rs`):** The named property
     `wall_crumble_shots` (the owner's count of 2026-12-15, **five**
     then; **4** since 2026-12-16, his word that the wall should need
     one shot less)
     counts the BOLTS; which picture each may show is read off the shipped
     sheet. Measured over `skala_0001` with every frame aligned to its own
     anchor: frames 0-1 are the wall intact (frame 1 differs from frame 0
     by zero px), frames 2…6 work the BASE SLAB out while the tower
     stands, and the first `A_DESTROY` row (frame 7) is where the tower
     breaks — so the loosening lives in the wall's own `A_RUN` cycle. The
     taps before the fall park its row clock at
     `loosen_row(total_rows, tap)` — **rows 2, 3 and 4** of the
     record's seven, in order, one moving row per tap, past the measured
     `STANDING_LEAD_IN_ROWS` — and the
     last one lets that clock GO, so the cycle's remaining rows walk at
     their own holds and only then does the record's own `AC_BREAK_NEXT` run
     its thirteen `A_DESTROY` rows whole, at their own 300 ms. CITED AS
     REPLACED: this sitting's first reading cut those `A_DESTROY` rows
     into five frozen stages (`stage_rows`, `crumble_frozen`) and stood
     the first tap at their first frame — the owner refused the whole
     tower coming down on shot one; and the count of 2026-12-15 stood the
     taps two rows apart at 2, 4 and 6 and ended the last one by parking
     the clock at the cycle's closing row, which skipped every loosening
     picture still after the last hold — the owner's report of 2026-12-16
     that before the crumble shot the wall looks like a stone frozen in
     air asked for the rows in order
     and the last shot for the rest of the animation, run continuously. Picture, faces and sound order stand
     unchanged through the parks (pinned by
     `gadgets::tests::the_wall_loosens_one_row_per_bolt_until_the_fourth_brings_the_fall`).
12. **The wall's marked plate is gone after its first shot
    (`crates/ll_game/src/gadgets.rs`):** When the `AC_BREAK_NEXT` edge would
    carry the `SKALA_A` mark to its second keyed line, the mark is instead
    retired (`Gadget::gone`) — not drawn, not asked, standing no face, and
    it still owns its marked zone. A
    mark no bolt ever met keeps flashing, and the harpoon four-bolt route
    walks the whole order at the wall (`harpoon::tests`).
13. **Water predators notice and hunt the lion
   (`crates/ll_game/src/creatures.rs`, `crates/ll_game/src/creatures/step.rs`,
   `crates/ll_game/src/tunables.rs`):** Swimming predators
   (`RPILA`/`REKIN`/`RMLOT`/`PIRANIA`, keyed on `hunts_in_water`) notice at
   `predator_notice_px` (**120 px** since 2026-12-15 — the owner's
   follow-up that the animals notice far too soon; the 260 px first
   reading carried the rhino's floor to the water, and their authored
   `scope=50` stays cited and floored at the named property), chase including
   vertically within `predator_vertical_px` (140 px), and return to the
   authored patrol the moment the lion leaves the notice box; the hunt wears
   the records' own `A_RUN_UP`/`A_RUN_DN` sheets.
14. **Corridor sawfish join the screen-crossing stream, and the stream
    tracks the lion (`crates/ll_game/src/creatures/flock.rs`,
    `crates/ll_game/src/creatures.rs`, `crates/ll_game/src/level_build.rs`):**
    Corridor-seated sawfish (`corridor_patrol`) are enrolled in the flock's
    view-following stream: each pass ends at the picture's west edge and the
    next pass is re-armed randomly (`CORRIDOR_SAWFISH_GAP_S` +
    `CORRIDOR_SAWFISH_GAP_RAND_S`) at the east edge, entering at the seating
    cap `CORRIDOR_SAWFISH_SPEED_PX_S` (the fast edge-to-edge crossing).
    Since 2026-12-15 the passage is re-pointed at the lion's picture
    (`Creature::seat_in_corridor`) and the school keeps to its own water:
    `CORRIDOR_TRACK_APPROACH_PX` is 0 px, not the 700 px the first reading
    of this law used — the owner's same-day follow-up asked that these
    animals be the corridor's hazard, not the approach's. The owner's
    earlier ask that the school track the lion as the RAN flock's eagle does
    stands, and the RBLOK-band strip of the first reading is still cited
    there as the dead water that ask refused.
15. **The bullet's picture stands on its own line
    (`crates/ll_game/src/harpoon.rs`):** `bullet_picture` returns the
     `pocisk_harpun` frame whose drawn line IS the shot's axis — the 12×5 bar
     for a straight shot, the 12×13 diagonal for `ShotAxis::Up` and the 6×13
     diagonal for `ShotAxis::Down`, each flipped for the side he faces (both
     tilts fly one line, at the 45° these frames are drawn at — `TILT_ACROSS`
     and `TILT_UP`; the owner's one-sitting 25° of 2026-12-16 stands cited
     at the constants, and the frames are drawn exactly as the sheet carries
     them whatever the flight's
     angle) — replacing the first
     reading that drew one of two bars for every ask and a straight-down bolt
     (pinned by
     `harpoon::tests::the_bullet_kit_is_named_by_the_word_the_poses_sound_is_and_its_frame_by_the_axis`).
16. **The bolt flies a fifth faster (`crates/ll_game/src/harpoon.rs`,
    `crates/ll_game/src/tunables.rs`):** `harpoon_speed` 520 → 624 px/s at
    the owner's 2026-12-15 ask; range, muzzle and guard untouched.
17. **The wall is asked only at its own marks, and its plate's line is
    visible (`crates/ll_game/src/harpoon.rs`, `crates/ll_game/src/gadgets.rs`,
    `crates/ll_game/src/tunables.rs`):** A bolt reaching the `SKALA` column
    outside a zone its `SKALA_A` mark's picture stands (`wall_mark_zones`,
    gated in `ask_the_set_pieces`) is spent at the face and asks NOTHING —
    no state, no stage; **five** marked taps, each its own press, walk the
    crumble's stages. THE ZONE IS MEASURED, x=1 563…1 945 by the plate's shot
    line down to the wall's foot (`the_marked_place_is_the_plate_widened_to_the_
walls_own_column`): the plate's box widened to the column the world stands and
its top grown by `lion::BODY_HALF`, because a body stood level with the plate
throws 10.5 px over its own line. WHAT EACH HALF IS MET AT is the surface the
world stands, not a picture's box (`harpoon::aim_surface`). The answered
`A_MOVE1` line runs at the named property
    `mark_line_speedup` (8×, `MARK_LINE_SPEEDUP`) so the plate's retirement
    reads at the controls; the unasked flash keeps the record's 1.3 s
    (pinned by `harpoon::tests::a_bolt_outside_the_marked_place_spends_at_
the_rock_and_asks_the_wall_nothing`).
18. **A fish at its post still swims (`crates/ll_game/src/creatures.rs`):**
    A swimmer's `BY_X` art rows feed at their own tempo as well as by
    distance — `creatures::SWIMMER_ROW_PX_S` (30 px/s, the named property on
    `Tunables::swimmer_row_px_s`), so a water animal whose patrol is vertical or whose
    post it holds walks its own frames instead of sliding. The feed is
    additive and refused for every walker and flyer (pinned by
    `creatures::tests::a_swimmer_at_its_post_walks_its_own_art_rows`).
19. **The corridor's school keeps to its own water
    (`crates/ll_game/src/level_build.rs`):** `CORRIDOR_TRACK_APPROACH_PX` is
    0 px — the school's water is the `RBLOK` band's own strip. Seating,
    lanes, gaps, speeds and the picture law are the previous item's; what
    moved is that no member is seated or re-armed west of the first block,
    so the approach to the corridor is calm water and the corridor is the
    hazard (pinned by
    `headless::tests::ena_headless_corridor_sawfish_tracks_the_lion_inside_its_water`).
20. **The stroke's own clock (`crates/ll_game/src/lion/swim.rs`,
    `crates/ll_game/src/tunables.rs`):** the moving gait — `[A_SWIM]`,
    `[A_SWIM_WB]` and the two steers — drew its twelve paddling rows at the
    walk's 0.5 s cycle, 24 frames a second, a flutter at the window. It now
    runs at the water's own named tempo `lion::SWIM_GAIT_CYCLE_SECONDS`
    (property swim_gait_cycle_seconds, 1.2 s a pass): this level's two
    stroke records each write twelve rows of 400 ms, and a state whose
    length its physics decide is read at `rows::TIME_FEED_SCALE` — exactly
    100 ms a row, one pass of those rows in 1.2 s. The states of the family
    whose length IS one row list (the way in, the stand, the spin, the blow
    taken) keep the walk's clock, so their pictures still end with their
    states (pinned by
    `lion::tests::the_family_draws_its_states_at_the_clock_their_lengths_belong_to`).
21. **The bolt's picture stands on its flight line
    (`crates/ll_game/src/present/sprites.rs`):** hanging the 12×5 px
    `pocisk_harpun` bar from the FOOT of its art — the law for a body that
    stands on ground — drew the whole bar above the line the bolt's own
    collision box runs at, so a shot read as leaving from above the harpoon
    rather than out of it. `present::sprites::bolt_sprite` hangs a bolt by
    the CENTRE of its art, so the drawn bar sits on the line the shot meets
    things with. No muzzle or flight number moved (pinned by
    `present::tests::placements::the_bolts_picture_stands_on_the_line_it_flys`).
 22. **The school crosses its own middle, one animal at a time
     (`crates/ll_game/src/creatures/flock.rs`):** the owner's ask at the
     window of 2026-12-16 — no sawfish in the middle of the corridor, and
     several at once when they came. Measured first: six of the school
     stood on one picture at x=3 200, seven on the accepted corridor line,
     and the corridor's first stretch held none. The flock's sky gate asks
     a member's strip a whole BODY west of the view, so a school whose
     strip begins at the corridor's first `RBLOK` column (x=1 600) was
     never armed while the camera stood at the wall fight; and no ask
     counted how many of a school may cross together. A `corridor_patrol`
     member is now gated at the picture's own edge and its pass is flown
     at the picture's lines (`Creature::fly_the_picture`), and its entry
     ask is the school's run, not an entry line (`entry_is_clear`): a
     member west of the line it would enter at is the run that is running
     and every other member re-draws its gap and waits. The seating,
     lanes, gaps, speeds, the approach law of item 19 and the far-wall
     park of 2026-12-15 stand unchanged (pinned by
     `headless::tests::ena_headless_corridor_sawfish_crosses_the_middle_one_at_a_time`).
22. **The corridor carries him, its school stops at its far wall, and the
     way back closes there (`crates/ll_game/src/lion/current.rs`,
     `crates/ll_game/src/level_build.rs`, `crates/ll_game/src/creatures/flock.rs`,
     `crates/ll_game/src/lib.rs`):** the owner's ask at this stretch of
     2026-12-16 — the second stage should move right on its own, faster
     than the first; the sawfish should stop spawning at its end; and the
     view should not run back west there. THE BAND IS THE LEVELS MEASURE:
     `level_build::corridor_current` reads the passage from the placements
     the level itself stands — its mouth at its FIRST lane block (`RBLOK`,
     x=1 600, the same owner's next word the same day, that the auto-move
     starts earlier) to its far wall at the last lane block (x=4 880) —
     and says it to the body at
     the load beside the medium (`Lion::set_his_levels_current`), logging
     `the corridor that carries him is read: x=1600…4880`. THE LAW IS A
     FLOOR, NOT A PUSH AND NOT A KEY: inside that band the asked eastward
     velocity has a floor at the named property corridor_current_px_s
     (default 150 px/s, above the gait's 90, the seabed walk's 100 and the
     mount's 120; ~22 s of carried water, one lane block per ~2.5 s). A
     held back key cannot take it away, the swim key is not asked for it —
     his own thrust stays gated on that key — and the same floor answers
     the gait's targets and the seabed walk, because a body stood on a
     corridor's floor is in its water. THE SAME BAND ANSWERS THE ARROWS
     UN-DRIVEN (his same-day word): where the current holds him the up and
     down keys ask their line with no swim key — the water drives, the
     arrows aim (`Lion::the_currents_answer_the_vertical`) — and outside
     the band the control order's gate stands whole. PAST THE FAR WALL the
     view gives no
     ground back — the frame loop extends RAN.01's `FollowCam::keep_his_-
     ground` ask with `Lion::stands_past_his_levels_corridor`, latched, and
     `FollowCam::his_pictures_west_face` holds him at his picture; only a
     place the level names west of the wall (`Lion::respawn`) releases it.
     THE SCHOOL IS THE CORRIDORS: its strip now ends at the far wall and
     `water_holds_the_picture` draws no pass once the picture has left that
     water. CITED, NOT DROPPED: for one day this laws mouth hung at the
     eastmost dripping ceiling (`KROPLA`, x=2 202, read as the end of the
     levels teaching water), and the tracked-school law of 2026-12-15
     stocked the far water with this same school. The law and its
     measurements:
     docs/engine-conventions.md §The corridor that CARRIES him,
     docs/gameplay-mechanics.md §Water and waterfalls, and
     docs/rendering-and-camera.md for the latch. Pinned by
     `headless::tests::ena_headless_the_corridor_carries_him_from_its_mouth_-
     and_not_before_it`, `headless::tests::ena_headless_the_school_stops_at_-
     the_corridors_far_wall`,
     `headless::tests::ena_headless_the_view_past_the_corridor_gives_no_-
     ground_back` and the seven pins of `lion::tests::corridor`.

23. **The chain-hung anchors ask their blow at the metal's own size
   (`crates/ll_game/src/level_build.rs`):** The box the `KOTWICA` metal costs a
   body a blow in was the square of the swing frame's narrow side, so a cell
   whose chain lies out along its own width (`kotwica_0001`'s first row, a
   254×111 cell) answered an 111×111 box over a 58×52 piece of metal — the
   anchors reached far past anything the level drew. Measured off the shipped
   sheets of both swings (36 rows): the part of a frame a 9×9 block of its ink
   fits inside, the anchor's body against its 4…8 px chain, never spans more
   than 61 px on a side, so the box is `ANCHOR_METAL_SIDE_PX` = 60 px, still
   stood at the corner away from the frame's ring and still following the row
   the chain has reached. Measured at the level: the (1580,50) anchor's opening
   row moves from (1 327,46)-(1 438,157) to (1 327,97)-(1 387,157); the
   (1400,50) anchor's box does not move at all, because that picture is no
   taller than its metal. `ena-03-wall`, the one route that swims that lane,
   pays 30 once instead of three times, keeps its line to the upper balloon
   string and ends its window full. Pinned by
   `level_build::tests::the_anchors_part_of_the_picture_is_the_metal_at_the_end_away_from_its_chain`
   (no row of either swing asks a wider box) and
   `combat::tests::the_anchor_asks_at_the_metal_and_never_at_the_cells_canvas`.
   The law, with the 2026-12-13 reading it replaces named:
   docs/gameplay-mechanics.md §TWO PICTURES HANG ON A CHAIN.

24. **A face answers a body that was shoved past it
   (`crates/ll_game/src/terrain.rs`):** `wall_ahead` asks a face inside the
   FORWARD half of a moving body's span, not only one its leading edge
   crosses on the step. Body-to-body separation (`combat::separate_from_-
   body`) owns no terrain — an animal's hold or a blow's throw can set the
   lion across a wall's face — and under the pure sweep law the crossed
   face then answered nothing, so at ENA.03's set piece an enemy's push
   could carry him through the standing wall to its far side (the owner,
   2026-12-16, at that wall). A face in the REAR half keeps answering
   nothing: a body with the face behind it has already left it, and the
   mount ride passes the column the ride's own law gives it
   (pinned by `terrain::tests::a_wall_stops_the_body_at_its_face_from_-
   either_side`).
25. **A build-consumed placement draws no picture in its empty place
   (`crates/ll_game/src/present.rs`, `crates/ll_game/src/harness.rs`):**
   ENA.03 stacks 46 origin `PILARYB` templates at (0,0) and the build
   keeps eight for the school (`level_build::seed_corridor_sawfish`);
   a template whose body the build dropped drew its REST PICTURE at its
   authored spot through the actor path's fallback — a mirrored sawfish
   standing in the map's corner (the owner, 2026-12-16). The draw, window
   and still alike now ask the same law: an `Owner::Actor` placement no
   body owns and the build named as consumed draws NOTHING — the same
   reading `--no-creatures` already gave every animal placement.
26. **A corridor pass sounds its record's attack, once per pass
   (`crates/ll_game/src/creatures/step.rs`):** The tracked school never
   wears its `A_ATAK` — nothing turns a crosser aside — so that state's
   recorded sound never played and the crossing that meets and prices the
   lion was silent (the owner, 2026-12-16, asked the attack to be heard).
   `sound_of_the_pass` asks the SAME sample its `[A_ATAK]` row carries
   (`ask_attack`) at the first tick the pass's reach covers the lion,
   once per crossing, re-armed when the pass lets him go; the pass itself,
   its rows, its art and its GEN words are unchanged
   (pinned by `creatures::tests::water_fauna::the_corridor_sawfish_-
   sounds_its_pass_once_and_its_record_sounds_it`).
27. **A standing lane block notices at the water's distance
   (`crates/ll_game/src/creatures.rs`, `crates/ll_game/src/tunables.rs`):**
   The `RBLOK` family writes no `scope=`; read literally a puffer neither
   turned nor wound up, and meeting one meant only holding against its
   body — late, short, and no exchange to play (the owner, 2026-12-16).
   The notice is the engine's, lane_block_notice_px — the water's
   predator distance of 2026-12-15, one notice for this water — and it
   asks ONLY the walk's notice turn and the notice-range gesture ask: the
   puffer still holds its post (`F=0,0 G=0,0`, the sentry law), and the
   bite stays the record's own `ATC_ON…ATC_OFF` window
   (pinned by `creatures::tests::water_fauna::the_standing_puffer_turns_-
   and_winds_up_at_a_lion_in_its_water`).
28. **The mount's meet is asked at the engine's reach around its mark
   (`crates/ll_game/src/lion/ride/step.rs`, `crates/ll_game/src/lion/ride.rs`):**
   The seat asked the level's `ZONE` extent exactly — 12 px of room —
   while this level's own water floats a swimming lion one px above that
   box, so the reins could never answer at the surface (the open question
   left here on 2026-12-15, refused outright by the owner on 2026-12-16:
   the interaction area is to be larger). The meet now widens the mark's
   box by mount_meet_reach_px (120 px) on every side — the same reach
   the load already uses to decide a `ZONE` belongs to this mount. The
   mark's authored extent stays what it is, and a body clear of the
   reach asks nothing (pinned by `lion::tests::mount::the_reins_answer_-
   across_the_marks_reach_and_not_past_it`).

29. **A pumped lane block reaches the middle of the place between it and
   its neighbour (`crates/ll_game/src/creatures.rs`,
   `crates/ll_game/src/tunables.rs`):** The 2026-12-13 law asks a blow in
   the picture the body stands in, and at this level's puffers that left a
   measured hole: the `RBLOK` chains step Δ(20,100) while the resting art
   is 54×31, so 69 px of lane answered nothing between two blocks whose
   `A_ATAK` art — a 76×76 spiked ball — was drawn across it. The owner's
   word of 2026-12-16 asked that two pumped puffers leave no space without
   a price between them, one block holding half of that place in its
   hitbox. So `Creature::blow_box` asks a lane block in its
   `Creature::pumped_lane_ask` while `A_ATAK` runs: the picture's side
   faces stay exactly the picture, its top and bottom stand at its own
   middle ± lane_block_pumped_half_px (50 px, half the level's own step, a
   named property). A block at rest still asks exactly its picture, and
   `attack_box` is still only what wakes and aims (pinned by
   `creatures::tests::water_fauna::the_pumped_puffer_prices_the_lane_to_its_-neighbour`).
   CITED AS REPLACED, this sitting's first reading: it grew the box on all
   four sides by the same 50 px, and that price fell twice over — the
   stair's faces as much as the lane — stopping the accepted threading
   route at the wall it opens. The lane's new cost is re-recorded honestly
   in the anchors: `ena-03-boxes` pays one more 30 at (3 680,510) and
   `ena-03-toll` now rides its corridor to an empty belt.
30. **The view stands the seated pair at the middle of its picture and
   walks it there (`crates/ll_game/src/follow.rs`,
   `crates/ll_game/src/lion/ride/queries.rs`):** The mount ride reported
   its drive as a bare "the level holds this ride" flag, so the pair was
   stood at the balloon's carry line — 120 px of 640 from the picture's
   left edge — and a view already east of that line never came back. The
   drive now carries WHERE the ride is stood: `Lion::ride_drive` answers
   `(pace, Some(share))`, the balloon keeping `follow::RIDE_CARRY_VIEW`
   and the mount ride answering `follow::MOUNT_RIDE_CARRY_VIEW` = 0.5, the
   middle, on the owner's word of 2026-12-16 that the camera be centred on
   the seahorse once its run begins and come to that centre fluently,
   during the mounting rows. Nothing is cut there: the view comes to the
   line at `smooth_rate`, the same smoothing every other camera move runs
   with. CITED, NOT DROPPED: the balloon's carry share, the accepted
   `ran-01-*` anchors that stand at it, and the held view's "never
   retreats past a ride" law are untouched — only the line a ride the
   ENGINE holds is stood at moved (pinned by
   `follow::tests::a_ride_the_engine_holds_is_walked_to_the_middle_and_-
   stands_there`, and at the mount ride's own answer by
   `lion::tests::mount::the_mount_answers_the_reins_at_the_mark_and_an_-
   empty_hands_arrival_is_refused`).
31. **What throws him and what only prices is one rule, read from the
   source of the blow (`crates/ll_game/src/combat.rs`,
   `crates/ll_game/src/lion.rs`):** On the owner's word at this level
   (2026-12-16, twice) the push of a hit must be consistent and gentle.
   THE RULE: the throw-back belongs to the ATTACK — a blow a creature
   armed from its own rows, and the chain-hung metal, which swings at
   him — while the price of a TOUCH asks health, window and reaction
   and moves him nothing: the touch-biters at his water (`Creature::
   bites_on_contact` — the `RYBKA` fields, the `PERLOPL` school), the
   ceiling drops (`combat::hazards`, the drips ask through `Lion::
   price_without_throw`), and ANY blow inside the corridor his stage 2
   is (`Lion::stands_in_his_levels_corridor` — the carried water owns
   his place there) pay through `Lion::price_without_throw`, the form
   the give-up school of 2026-12-14 and the balloon ride already took.
   THE GENTLENESS is this level's section of `config/levels.ron`:
   `hit_impulse_across`/`hit_impulse_up` 320/250 → 160/125 px/s, half
   the code's own numbers, cited against ZARIA's and RAN's accepted
   throws which stand unmoved (`tunables::tests::the_shipped_files_are_
   the_codes_own_numbers` carries the decision). The anchor's chains
   hang at x=1 400 and 1 580, west of the corridor's x=1 600 mouth, so
   its throw and the corridor's refusal never meet; the anchor path
   still asks `Lion::hit_from`. Pinned by
   `combat::tests::meets::the_push_of_a_blow_belongs_to_the_attack_and_
   the_corridor_refuses_it` at the touch, the attack and the corridor,
   and by the drips' and anchors' own tests for the other two halves.
32. **A pose run under the gait draws its own art, and the reaction
   stands its full pass (`crates/ll_game/src/lion.rs`,
   `crates/ll_game/src/lion/swim.rs`):** The owner's ENA.03 word at his
   `0014`/`0015` sheets named a picture fault, not a state fault: the
   aim pose, the shot ask and the picture's ROWS all answered the pose
   while the picture's SHEET was still the gait's — `Lion::running_
   sheet` asked the gait before the family, so the frames advanced along
   the pose's rows over the gait's art and `0014`/`0015` never stood at
   the window. The picture now asks the order `Lion::action()` states
   (reaction, pose, gait), which is the order `present::lion_playback`
   already feeds the rows by; his BODY under a pose keeps its own answer
   untouched (`Lion::gait_body_sheet`). And at the same window's ask
   about his `0016a` sheet — the hit animation must stand fully when a
   push effect is invoked: a throwing blow's window is at least one
   pass of the family's `[A_HIT]` list at the family's one clock
   (`SwimMedium::reaction_ticks`, `Lion::hit_from`), the same pairing
   the way in, the stand and the spin carry; the no-throw form keeps
   the caller's window, as its school and ride law always did (the
   reins route's rungs prove it unmoved). Pinned by
   `lion::tests::weapon::the_pose_run_under_the_gait_draws_its_own_-
   pose_art`, its (c) half standing the reaction past a caller's five
   ticks.
33. **The shot asks at its pose's throw row, not the first row of its
   wind-up (`crates/ll_game/src/lion/fire.rs`):** The owner's 2026-12-17 word:
   at ENA's water the projectile appeared BEFORE the lion's throwing
   animation, aiming up, down and forward alike, and the projectile's start
   should stand where the held harpoon is when the throw happens. ENA's water
   fire poses hold 120 ms wind-up rows before 100 ms cycle rows — their
   `smpauto` word sits on the wind-up's first row, and the bolt and its sound
   were asked there, some fraction of a second before the picture throws. Now
   `the_throws_rows` reads the wind-up: leading rows held slower than the
   pose's cycle rows end where the throw begins, and the shot's tick
   (`the_throws_moments`) and the muzzle frame (`the_pictures_muzzles`) are
   read at that FIRST FULL-TEMPO row — rows 3, 7 and 6 of `A_FIRE_FWD`/
   `A_FIRE_UP`/`A_FIRE_DN` at the shipped records, each measured out of the
   sheets as the row that reaches its tool out (maximum reach along the
   facing; the tip 84 px off the line; the tool thrown down-forward). The
   muzzle's primary tier is now the drawn tip itself —
   `the_tools_tip_point`, the extreme of the frame's red tip-ink along the
   shot's line — giving 54/26.5 px FWD, 26/84 UP, 24/1 DN and 18/43 for the
   one-tempo walked pair; the 2026-12-14 outer-ink tier stays as the answer
   where no tip ink is drawn, its old census cited as the wind-up frames'
   points. CITED, NOT KEPT: the records' own `smpauto [0]` ask row for the
   water trio — playability over a literal reading (docs/engine-conventions.md
   §THE BOLT HAS NO RECORD, docs/JOURNAL.md). Pinned by
   `lion::tests::weapon::the_pose_asks_its_shot_at_the_end_of_its_own_-
   windup` and the re-scan in `the_bolt_leaves_the_picture_the_pose_draws`.


## Remaining Work Before Human Sign-Off

- **Documented unasked secondary states (`crates/ll_game/tests/animation_reach.rs`):**
  `PILAGEN::A_GEN` (sawfish generator spawn trigger), `PILAGEN`/`KROPLA`
  `A_DEAD`, and remaining secondary animal states (`KRAB`/`ROZGW` `A_READY`
  alert chains) remain intentionally registered as unasked unless gameplay
  recordings show they are required. (Two families have left this list.
  The vertical hunt variants `A_RUN_UP`/`A_RUN_DN` left it on 2026-12-15:
  the water hunt asks them by role for every swimmer whose record writes
  both. `RYBKA::A_ESCAPE` left it on 2026-12-16 — the owner reported at the
  controls that no fish of this level ever shows its end, and the record's
  own wound line is now read as that fish's death: its eight rows are the
  tip, the break and the thread of bubbles, and the blank row after them is
  where the level takes the body out
  (`classify::the_death_a_wound_line_drew`; the law is
  docs/gameplay-mechanics.md §Animals — AN END THE RECORD DREW WITHOUT
  NAMING IT IS AN END).)
- **The fish's end, at the window (`RYBKA`, reached 2026-12-16):** the
  bubble end its own record drew now runs wherever a bolt reaches one of
  the sixteen — measured at a scripted bolt and in `--shot` frames across
  its 0.45 s (docs/JOURNAL.md, 2026-12-16). NO accepted route of
  `scripts/recipes/ena-03.sh` spears one of those fish, so the picture
  stands at that measurement and not at an accept anchor; whether the
  bubble thread reads as a death at the keys rather than a script, and an
  `ena-03-*` route that carries it, are the open half of this item.
- **Audio & ambience pass:** Core in-level sound triggers (`harpun.wav`,
  `korona.wav`) are verified headlessly against the cooked `ena-03` bank by
  `headless::tests::ena_headless_audio_bank_and_cues_trigger`; real-device
  mix balance, seahorse ride ambience, and level-end film audio remain to be
  spot-checked on a windowed run.
- **Human playtest feel sign-off (`scripts/recipes/ena-03.sh` `feel_cmd`):**
  Windowed visual and control feel verification (swimming drag/buoyancy, near
  coral foreground occlusion, tight `KONIK` mount-meet window, `KOTWICA`
  anchor swing legibility, and since 2026-12-16 the hit's push at the
  controls — the half-strength impulses of the `ena-03` section, the
  no-push touches, drops and corridor, the full `A_HIT` pass at a thrown
  blow — and the aim poses' art standing at the window).
- **The seat band at the water's own surface (opened 2026-12-15, closed at
  the controls 2026-12-16):**
  The mark's seat asked for standing on the `KONIK` zone with the reins in
  hand — foot line 444…512 — but the level's open water floats a swimming
  lion at foot 443, one px under that band, so no walked or swum lane seats
  the mount at the controls as written. The accept anchors met the mark
  with `--spawn 5050,480 --give reins` for that reason. The owner refused
  it on 2026-12-16 — the interaction area for the reins is to be larger —
  and the meet is now asked at mount_meet_reach_px (120 px) around the
  mark, the engine's own mount-adjacency distance; the mark's own extent
  stands cited and untouched (status item 27).
