# Domain & Legacy Format Glossary

Canonical mapping between 1996 *Lew Leon* (*Leo the Lion*, Longsoft Multimedia)
Polish file/record vocabulary and `leonpilation` Rust identifiers.

## Original Level Progression & Codes

The 1996 DOS game spans twelve stages across six themed worlds (plus an opening
logo/intro film chain and credits). Four stages are currently active in
`leonpilation`:

| Code | Slug | Theme / Role | Status |
|---|---|---|---|
| `ZARIA.01` | `zaria-01` | Jungle — island opening, machete, fruit throwing, pickaxe, cave | Implemented |
| `ZARIA.02` | `zaria-02` | Jungle — watering can puzzle, rope climb, scepter (`BERLO`), animals | Implemented |
| `RAN.01` | `ran-01` | Sky / Clouds — hot-air balloon ascent, wind/clouds, bird arena | Implemented |
| `ENA.03` | `ena-03` | Underwater — swimming medium, harpoon, destructible coral/rock, seahorse (`KONIK`) ride | In progress (see [ENA_STATUS.md](ENA_STATUS.md)) |

Remaining original stages staged in `config/bake_laws.ron` and `assets_cooked/`
for future milestones: `SADES.06`, `KADMAR.07`, `KADMAR2`, `KARA.07`,
`TUNGA.11`, `TUNGA2.12`, plus remaining transition chapters per
[roadmap/index.md](roadmap/index.md).

## Legacy File Formats (`crates/ll_format/src/`)

| Extension / Format | Meaning | Parser Module |
|---|---|---|
| `LLRS` | Packed binary container (`ANIMACJE`, `ETAPY`, `SOUND`, `LEVELDES`) | `crates/ll_format/src/llrs.rs` |
| `.DES` | Level descriptor text (layers, ground polylines, objects, walls, roofs, sounds) | `crates/ll_format/src/des.rs` |
| `.MOV` | Actor/object state machine timeline and transition scripts | `crates/ll_format/src/mov.rs` |
| `.SEQ` | Indexed-color multi-frame sprite sequence blob | `crates/ll_format/src/seq.rs` |
| `.PCM` | Run-length-encoded background/parallax layer image | `crates/ll_format/src/pcm.rs` |
| `.PCX` | Standard PCX bitmap (screens, palettes, HUD frames) | `crates/ll_format/src/pcx.rs` |
| `.PAL` / `.PLT` | 256-color VGA palette tables | `crates/ll_format/src/pal.rs`, `crates/ll_format/src/plt.rs` |
| `.IS` | Full-motion cutscene video + interleaved audio stream | `crates/ll_format/src/is.rs` |
| `.MOD` | ProTracker music module | `crates/ll_format/src/modmusic.rs` |
| `.MNU` | Menu layout and hotspot descriptor | `crates/ll_format/src/mnu.rs` |
| `.BLK` | HUD belt (`belka`) panel layout | `crates/ll_format/src/blk.rs` |
| `.SUF` | Ceiling (`sufity`) horizontal span file | `crates/ll_format/src/suf.rs` |

## Polish Record Keywords → Engine Identifiers

| Original Polish / Record Term | Literal Meaning | Engine Module / Identifier |
|---|---|---|
| `belka` / `TOOLS` | HUD belt bar / tool slot | `Inventory`, `BeltLayout` (`crates/ll_game/src/items.rs`, `crates/ll_game/src/level/mod.rs`) |
| `maczeta` | Machete (slot 0 default weapon) | `ItemKind::Machete` |
| `packa` | Fly swatter (slot 1 on land levels) | `ItemKind::Packa` |
| `kilof` | Pickaxe | `ItemKind::Pickaxe` |
| `kij` | Stick | `ItemKind::Stick` |
| `konewka` | Watering can | `ItemKind::WateringCan` |
| `grabobj_lejce` / `lejce` | Reins (slot 1 in `ENA.03`, mounts seahorse) | `ItemKind::Reins`, `BeltLayout::frame1_is_reins` |
| `kokos` / `hud_ikoko` | Coconut / fruit bowl | `ItemKind::Coconut` |
| `berlo` (`BERLO`) | Scepter (extra continue chance) | `ItemKind::Berlo` |
| `korona` (`KORONA`) | Crown checkpoint / win trigger | `ObjectRole::Crown` (`crates/ll_game/src/entities.rs`) |
| `konik` (`KONIK`) | Seahorse mount (`ENA.03`) | `lion::ride`, `MountRide`, and its ride's far mark `MountRide::corridor_face` (the east face of the level's own corridor-mouth `ZONE`; no such region, no mark) (`crates/ll_game/src/lion/ride.rs`); the sit/ride split `LevelFinish::ride_cycle_start` / `board_ticks` with the body held at the meet (`Lion::boarded_at`), and the one registration every row of the end sheet is drawn at (`LevelFinish::pair_registration`, asked by `Lion::his_levels_end_registration`); while the engine holds that ride the pair stands at the MIDDLE of the picture and is walked there, not cut there — `Lion::ride_drive`'s share, `follow::MOUNT_RIDE_CARRY_VIEW` through `FollowCam::set_levels_drive` |
| `balon` (`BALON`) | Hot-air balloon ride (`RAN.01`) | `lion::ride`, `ObjectRole::Balloon` |
| `harpun` (`A_FIRE_*`) | Underwater harpoon weapon family (`ENA.03`) — a pose's shot and its sound ask at its THROW ROW: the first full-tempo row of a wind-up, else its own `smpauto` row (2026-12-17) | `FireFamily`, `Bolt`, `the_throws_rows` (`crates/ll_game/src/lion/fire.rs`, `crates/ll_game/src/harpoon.rs`) |
| `rblok` (`RBLOK`) | The lane blocks a corridor is stair-chained of (`ENA.03`) | `creatures::is_a_lane_block` and `level_build::corridor_band` / `corridor_current` — the band that seats the school and the water that carries him, its first block the carried corridors mouth (`lion::current`, `CorridorCurrent`, `Lion::the_currents_ask`, `Lion::the_currents_answer_the_vertical`); also `ObjectRole::WallStair` where a wall stands in one; docs/engine-conventions.md §The corridor that CARRIES him |
| `kropla` (`KROPLA`) | Ceiling drip picture and generator (`ENA.03`) | `level_build::the_dripping_ceilings` / `is_a_ceiling_drip_generator`; docs/gameplay-mechanics.md §The ceiling drips at seven points |
| `sufity=` | Ceiling spans blocking upward motion | `CeilingSpan` (`crates/ll_game/src/level/mod.rs`) |
| `blokady=` | Solid vertical wall barriers | `Terrain::walls` (`crates/ll_game/src/terrain.rs`) |
| `zwierzaki=` | Placed enemy/animal roster | `Creature` (`crates/ll_game/src/creatures.rs`); its `BY_X` art rows feed by distance, and for water life also at their own tempo, `SWIMMER_ROW_PX_S` |
| `skala` / `skala_a` | Destructible underwater wall & keyed target (`ENA.03`) | `Gadget`, `ObjectRole::WallRock` / `ObjectRole::WallTarget`, and `ObjectRole::WallStair` for the `RBLOK` stair a wall stands in (the kind table `ROLE_BY_KIND`, `crates/ll_game/src/level/mod.rs`); column law `close_the_column` + the stair-line west face `stair_west_line` / `WALL_BAND_REACH_PX` (`gadgets/surfaces.rs`), the loosening count `wall_crumble_shots` with the ask that parks it
`Gadget::answer_the_wall` and its row law `loosen_row` /
`STANDING_LEAD_IN_ROWS` / `row_start_seconds` and the park flag
`wall_parked`, spent mark `Gadget::gone`, mark-only ask `wall_mark_zones` / `drawn_column` / `ask_the_set_pieces` and the meet-at-surface rule `aim_surface` (`crates/ll_game/src/harpoon.rs`), answered-line tempo `MARK_LINE_SPEEDUP` |
| `pocisk_harpun` | Harpoon bullet kit: three frames, each naming its line (`ENA.03`) | `harpoon::bullet_picture` (frame by `ShotAxis`, mirror by facing) and `harpoon::TILT_ACROSS` / `harpoon::TILT_UP`, the one 45° both tilts fly — the line the kit's own diagonals are drawn at; the owner's one-sitting 25° of 2026-12-16 stands cited at the constants (`crates/ll_game/src/harpoon.rs`) |
| `pilaryb` / `pilagen` | Deathless blue sawfish & generator (`ENA.03`) | `Creature` (`corridor_patrol`, stream via `crosses_the_screen`, picture by `mirrors_with_facing`), `seed_corridor_sawfish` / `CORRIDOR_TRACK_APPROACH_PX` (0 px: the school keeps to the band's own water, and `water_holds_the_picture` ends that water at the corridor's far wall) (`crates/ll_game/src/level_build.rs`), `is_a_corridor_sawfish` (`creatures/classify.rs`); the stream's two school laws — the picture-edge gate and the run ask (`stream_one_flock_bird` / `entry_is_clear`, `crates/ll_game/src/creatures/flock.rs`; passes flown by `Creature::fly_the_picture`) — docs/gameplay-mechanics.md §THE CORRIDOR’S SCHOOL |
| `rpila` / `rekin` / `rmlot` / `pirania` | Water predators that notice and hunt the lion (`ENA.03`) | `Creature` (`hunts_in_water`), `PREDATOR_NOTICE_PX` / `PREDATOR_SWIM_PX_S` / `PREDATOR_VERTICAL_PX` (`crates/ll_game/src/creatures.rs`) |
| `rblok` | Red pufferfish lane-block wall (`ENA.03`) | `creatures::is_a_lane_block`, `UNPRICED_HAZARD_PRICE`, and the pumped ask that reaches half the level's own lane step — `LANE_BLOCK_PUMPED_HALF_PX` with `Creature::pumped_lane_ask` inside `Creature::blow_box` (`crates/ll_game/src/creatures.rs`) |
| `rybka` / `A_ESCAPE` | The little corridor fish (`ENA.03`, `energy=5`) and the one end its record drew without naming it — no `A_DEAD`, `[A_RUN] = AC_ENEMY_ATC → [A_ESCAPE]` only | `Creature`'s death index read from the record's shape: `classify::the_death_a_wound_line_drew` (`crates/ll_game/src/creatures/classify.rs`); the blank last row ends the body (`Creature::dying_finished`) |
| `perlopl` | Opening pearl-oyster ladder (`ENA.03`) | `creatures::is_a_giving_up_school`, `GIVE_UP_SCHOOL_PRICE` (`crates/ll_game/src/creatures.rs`) |
| `kotwica` / `kropla` | Swinging chain anchor & ceiling drip (`ENA.03`) | `Anchor`, `Drip` (`crates/ll_game/src/mechanics.rs`) |
| `K_FIRE`, `K_F1`, `K_UP`, `K_DOWN` | Legacy `.MOV` transition key conditions | `StepInput`, `FireFamily::slots` (`crates/ll_game/src/lion/fire.rs`) |
| `AC_BREAK_NEXT` | Legacy transition: hand control back when timeline ends | `StateTimeline::transitions` (`crates/ll_format/src/manifest.rs`) |
| `A_SWIM` / `A_SWIM_WB` / `A_UP` / `A_DOWN` | Legacy `.MOV` states of the lion's water gait | `lion::swim_playback` (`crates/ll_game/src/lion/swim.rs`); the moving gait's rows draw at `lion::SWIM_GAIT_CYCLE_SECONDS` (property swim_gait_cycle_seconds) — its length is the medium's, not the row list's — while the family's one-list-per-state members keep `lion::GAIT_CLOCK_SECONDS` |
| aim / drive (the control order of 2026-12-16) | In a water that IS the level, the direction keys AIM (facing and steer art only) and the swim key DRIVES the aimed line; the mount is its rider's drive | `lion::swim::gait_intent`, `lion::swim::drive_side`, `lion::swim::leaves_the_bottom` (`crates/ll_game/src/lion/swim.rs`), `lion::ride::queries::step_mount`; dated `docs/JOURNAL.md`, law at `docs/engine-conventions.md` §The water that IS the level |
| `AC_DUP` | Legacy transition: feet touched ground surface | `Lion::step_swimming` (`crates/ll_game/src/lion/swim.rs`) |
| `AC_XCHG_LEVEL` | Legacy transition: finish and advance to next level | `Action::ChangeLevel` |
| `smpauto` | Legacy `.MOV` row-triggered sound index list | `StateTimeline::sound` (`crates/ll_format/src/manifest.rs`) |
