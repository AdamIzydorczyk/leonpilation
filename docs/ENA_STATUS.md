# ENA.03 Level Implementation Status

Dedicated status tracker for the underwater stage **`ENA.03`**
(`assets_cooked/ena-03/`, Chapter 4 in `config/catalog.ron`). Separates verified
mechanics, applied fixes, and the audited aquatic cast from remaining sign-off
work so future sessions do not scatter ad-hoc comments in source code.

## Currently Implemented & Headlessly Verified Mechanics

All core ENA.03 progression legs are registered in `config/catalog.ron`,
scripted in `scripts/recipes/ena-03.sh` (8 log routes + 4 shot routes), and
verified deterministically with zero GPU/audio hardware via `cargo test-sim ena_`
(`headless::tests::ena_headless_*`):

- **Underwater swimming medium (`crates/ll_game/src/lion/swim.rs`):** Zero-gravity
  8-way water steering (`A_TO_SWIM`, `A_SWIM`, `A_UP`, `A_DOWN`, decorative
  `A_TURN`), `blokady=` side walls, `sufity=` ceiling clamping, bottom landing
  (`AC_DUP` → `A_STAND`), and coral stem ink faces (`aniback_krzak`).
- **Harpoon weapon family (`crates/ll_game/src/lion/fire.rs`,
  `crates/ll_game/src/harpoon.rs`):** Water (`A_FIRE_FWD`, `A_FIRE_UP`,
  `A_FIRE_DN`) and seabed (`Walk`/`Stand`) firing poses, ink-measured tool tip
  muzzles, straight-line bolt travel, animal hit damage, and destructible rock
  wall (`SKALA_A` → `SKALA` crumble uncovering `KORONA` checkpoint at
  `(1500, 350)`).
- **Reins & seahorse ride (`crates/ll_game/src/items.rs`,
  `crates/ll_game/src/lion/ride.rs`):** Collectible `GRABOBJ` reins at
  `(330, 500)` occupying belt frame 1, `KONIK` seahorse mount trigger at
  `(5044, 444)–(5056, 456)`, east corridor traversal past `x=5170` to
  `(6515, 160)`, and level-end handoff (`A_FINISH_LEVEL` → `A_CHANGE_LEVEL` →
  `Action::ChangeLevel`).

## Aquatic Cast Audit (`assets_cooked/ena-03/manifest.ron`)

Verified by `headless::tests::ena_headless_aquatic_cast_loads_and_steps_every_authored_species`
and cross-checked against `crates/ll_game/tests/animation_reach.rs`:

| Kind | Count | Role & verified behavior |
| --- | ---: | --- |
| `PILARYB` | 46 authored → 8 seeded | Unpositioned `(0, 0)` deathless sawfish templates seeded as 8 staggered corridor cruisers across the `RBLOK` corridor (`x=1720..4880`, `UNPRICED_HAZARD_PRICE = 30` on body contact) |
| `RBLOK` | 44 | Diagonal corridor lane blocks (`UNPRICED_HAZARD_PRICE = 30`, killable) |
| `RYBKA` | 16 | Green corridor fish (`damage = 30`, body-holds in water) |
| `PERLOPL` | 13 | Opening pearl-oyster ladder (`GIVE_UP_SCHOOL_PRICE = 5`, holds rungs, killable) |
| `KROPLA` / `KROPLAS` | 7 / 7 | Ceiling drip generators releasing timed falling drops priced on contact |
| `KOLC` | 4 | Sea urchins (`damage = 30`) |
| `KOTWICA` | 2 | Chain-hung anchors on parallax plane `(130, 130)` (metal half `30`) |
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
3. **Consistent upward aim with Jump/Space key
   (`crates/ll_game/src/lion/fire.rs`, `crates/ll_game/src/lion/swim.rs`):**
   `water_pose` now queries `swim::asked_up(input)` (`up || jump_held`) so
   holding Space to swim upward aims `Pose::Up` consistently with Up arrow.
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

## Remaining Work Before Human Sign-Off

- **Documented unasked secondary states (`crates/ll_game/tests/animation_reach.rs`):**
  `PILAGEN::A_GEN` (sawfish generator spawn trigger), `PILAGEN`/`KROPLA`
  `A_DEAD`, and 15 secondary animal states (`KRAB`/`ROZGW` `A_READY` alert
  chains, vertical patrol variants `A_RUN_UP`/`A_RUN_DN`, and `RYBKA::A_ESCAPE`
  flee state) remain intentionally registered as unasked unless gameplay
  recordings show they are required.
- **Audio & ambience pass:** Core in-level sound triggers (`harpun.wav`,
  `korona.wav`) are verified headlessly against the cooked `ena-03` bank by
  `headless::tests::ena_headless_audio_bank_and_cues_trigger`; real-device
  mix balance, seahorse ride ambience, and level-end film audio remain to be
  spot-checked on a windowed run.
- **Human playtest feel sign-off (`scripts/recipes/ena-03.sh` `feel_cmd`):**
  Windowed visual and control feel verification (swimming drag/buoyancy, near
  coral foreground occlusion, tight `KONIK` mount-meet window, and `KOTWICA`
  anchor swing legibility).
