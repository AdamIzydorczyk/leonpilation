//! What one level's records say, one named part per family: the lion's
//! rows, his tools and his fight, the level's props, animals and set
//! pieces, its surface, its machinery, its water's cargo and its
//! collectibles. `World::load` calls these parts in the order the records
//! are asked — that order IS the load's law (the animals are armed before
//! the surface is built and caught after it; what the water holds is split
//! only once the machinery exists) — and they stay in this module, beside
//! the `World` they fill, because world.rs is the unit that loads and
//! unloads whole (docs/architecture.md, "Inside ll_game: the module
//! families as they are").
//!
//! Nothing here names a level and nothing here holds state: each part
//! reads its family off the bundle's manifest into the `World` the load
//! is building. That is what keeps a new level its data plus one catalog
//! entry (`tests/level_seam.rs`), and it is why twelve levels add no
//! engine code — a new mechanic family gets a part here and its own
//! module, not conditionals in the old ones.

use super::World;
use crate::PRY_PUSH_ROW;
use crate::assets::LevelAssets;
use crate::combat::load_fight;
use crate::config::{Args, spawn_point};
use crate::creatures::Creature;
use crate::entities::{
    Balloon, chisel_pass, level_balloons, level_chisel, level_crowns, level_surprises, load_wind_ups,
};
use crate::items::{self};
use crate::kind_of;
use crate::level_build::{
    Lightning, actors, branch_ground, corridor_current, level_falls, level_gadgets, level_walls, level_water,
    object_animator, ownership, palm_platforms, split_in_the_water, states_its_own_end, the_air_the_level_authors,
    the_chain_hung_anchors, the_dripping_ceilings, the_levels_lightning, the_line_the_levels_balloons_hang_at,
    the_mount_he_owns, the_volcanoes, the_water_the_level_authors, throw_state_ticks,
};
use crate::lion::{PHYS_DT, load_balloon_ride, load_level_finish, load_mount_ride, load_swim_medium};
use crate::mechanics::{Boulder, Supply};
use crate::playback::{find_timeline, look_timeline, walked_and_standing};
use crate::present::sheet_frame;
use crate::rows;
use crate::terrain::Terrain;
use crate::thrown::{THROW_ARM, ThrowRecord};

/// The lion's own rows, read off his script: the walk, the stand, the
/// jump, the two climbs, the two looks, the Walkman and the wait it comes
/// out of, and the stone gesture — each worth exactly what its rows say.
pub(super) fn read_the_lions_rows(world: &mut World, level: &LevelAssets) {
    world.walk_timeline = find_timeline(&level.manifest.animations, "A_WALK", "walk").cloned();
    // A_DRAP is the real idle performance: a long pose/breathing
    // loop (~15 s of source durations). There is no "A_IDLE" state.
    world.idle_timeline = find_timeline(&level.manifest.animations, "A_DRAP", "idle").cloned();
    // RAN.01 names neither: its lion script spells its ground poses
    // `A_STAY`/`A_WALK_FWD`/`A_WALK_BKWD` on a sheet it calls `uj09`.
    // The records say what they are in the shape of the key map — the
    // pair the direction keys write, each answering its release back to
    // one pose that answers no up key — and that pair IS this level's
    // walk and stand (the RAN.01 census answer 5; `walked_and_standing`
    // holds the law and its air-pair exclusion, and measured, RAN.01 is
    // the only record that reaches here).
    if world.walk_timeline.is_none()
        && world.idle_timeline.is_none()
        && let Some((walk, stand)) = walked_and_standing(&level.manifest.animations)
    {
        log::info!(
            "the level's lion names no walk this engine asks by: the pair his states write is read — \
             {} walks, {} stands, on the `{}` sheet",
            walk.state,
            stand.state,
            walk.sheet
        );
        world.walk_timeline = Some(walk.clone());
        world.idle_timeline = Some(stand.clone());
    }
    world.jump_timeline = find_timeline(&level.manifest.animations, "A_JUMP", "jump").cloned();
    world.ladder_timeline = find_timeline(&level.manifest.animations, "A_WSP", "climb").cloned();
    world.rope_timeline = find_timeline(&level.manifest.animations, "A_WSP_LIN", "climb_r").cloned();
    world.lookup_timeline = look_timeline(&level.manifest.animations, "A_LOOKUP", "look_up", None);
    world.lookdown_timeline = look_timeline(&level.manifest.animations, "A_LOOKDOWN", "look_dn", Some(4));
    // The Walkman, and the wait it comes out of. `[A_DRAP]` writes
    // `A_TO_BOR(1)=AC_TIME`: when its own clock runs out and nothing
    // else has asked him for anything, he sits down with a radio. That
    // clock IS its row list — 30 rows of standing and breathing, which
    // the idle art cycles whole — so the wait the level states is one
    // pass of them, 14.5 s at their own pacing (pinned by
    // `the_levels_stand_is_a_measured_wait_in_fixed_steps`). `[A_TO_BOR]` and
    // `[A_BOR_END]` are art and nothing else (`F=0,0 G=0,0` on every
    // row), so their states run exactly as long as their rows play.
    world.walkman_sit = find_timeline(&level.manifest.animations, "A_TO_BOR", "idle").cloned();
    world.walkman_play = find_timeline(&level.manifest.animations, "A_BORRING", "borring").cloned();
    world.walkman_end = find_timeline(&level.manifest.animations, "A_BOR_END", "borring").cloned();
    world.walkman_sit_ticks = world.walkman_sit.as_ref().map_or(0, rows::row_clock_ticks);
    world.walkman_end_ticks = world.walkman_end.as_ref().map_or(0, rows::row_clock_ticks);
    world.standing_cycle = world.idle_timeline.as_ref().map_or(0.0, rows::row_clock_seconds);
    // The stone gesture, at the same state-feed scale the climb
    // poses use (the .MOV rows are written 4× the state's own
    // clock): the whole gesture, and the row where the art has the
    // stick bite — frames 0..6 are the lion working at the stone,
    // frame 7 is the stone gone and the lion going over backwards.
    world.pry_timeline = find_timeline(&level.manifest.animations, "A_KAMIEN", "stone").cloned();
    let (ticks, push) = world.pry_timeline.as_ref().map_or((0, 0), |timeline| {
        let feed_rows = |duration: u32| rows::row_tick(duration, rows::TIME_FEED_SCALE);
        let push: i64 = timeline.timeline[..PRY_PUSH_ROW].iter().map(|(_, duration)| feed_rows(*duration)).sum();
        (timeline.timeline.iter().map(|(_, duration)| feed_rows(*duration)).sum(), push)
    });
    world.pry_ticks = ticks;
    world.pry_push_ticks = push;
    // The lion's throw: both records his script writes the same ask
    // in — the standing gesture and its ask on air — and the
    // `POCISK` body they throw. Read in one place, because the
    // second is the first's ask taken off the ground.
    read_throw(world, level);
    // The balloon ride his own states author, and the balloon his own
    // descriptor placed (the RAN.01 census answer 5). The chain is
    // read whole or not at all — `load_balloon_ride` follows it to
    // the flight, to the landing, and back to the stand that opened
    // it, and asks nothing of a level whose lion writes no such
    // thing. Measured over all thirteen bundles: RAN.01 is the only
    // lion whose states close the chain, and `lewran.des` is the only
    // lion record that placed a balloon.
    world.balloon_ride = load_balloon_ride(&level.manifest.animations);
    if let Some(ride) = &world.balloon_ride {
        log::info!(
            "the lion's balloon ride is read from his states: {} wears the turned crown, {} walks to \
             the balloon and {} inflates it, {} is the ride, {} and {} land him",
            ride.wear.state,
            ride.walk_left.state,
            ride.board_from_right.last().map_or_else(|| "the ride itself".to_owned(), |board| board.state.clone()),
            ride.fly.state,
            ride.land.state,
            ride.set_down.state,
        );
    }
    world.balloon_mount = the_mount_he_owns(&level.manifest);
    if let Some(mount) = world.balloon_mount {
        let balloon = &level.manifest.objects[mount];
        // THE PLACE THAT BALLOON IS MOORED, carried with the records that
        // walk to it: the placement's own anchor point. His chain asks for it
        // at the boarding's first row and at its last, and the arena is no
        // answer there — the arena is stated only while the level's bird
        // holds his stage (`crate::bird_plate`, its plate reading asks
        // him), so the walk back to his balloon after that fight ran the
        // whole boarding chain with no mooring at all and left him at the
        // foot of the picture: "baloon with lion when controls back is on
        // the ground, not in place where animation was finished" (the
        // forty-third word, 2026-12-09, at this same balloon).
        if let Some(ride) = &mut world.balloon_ride {
            ride.moor = Some((balloon.pos.left as f32, balloon.pos.top as f32));
        }
        log::info!(
            "the lion's own balloon: {} at ({},{}) — his chain walks to it",
            balloon.kind,
            balloon.pos.left,
            balloon.pos.top
        );
    }
    // And the line a level that opens ON its balloon opens him at: the
    // height the level hangs its own balloons at, read from its own
    // placements (see `World::balloon_line` for the record it stands
    // over). Read once here; the two places that open a run ask it.
    world.balloon_line = the_line_the_levels_balloons_hang_at(&level.manifest);
    if let (Some(_), Some(line)) = (&world.balloon_ride, world.balloon_line) {
        log::info!("the level's balloon line: y={line:.0} — a run that opens on the balloon opens there");
    }
    // And the roof his ride answers to: the level's `sufity=` lines
    // themselves (RAN.01: `20,100,28800`), the same records the air
    // span was read from at Step 3. Read whenever the level wrote them;
    // only a riding lion is ever asked against them.
    world.balloon_roof = level
        .manifest
        .ceilings
        .iter()
        .map(|roof| (roof.left as f32, roof.left.saturating_add(roof.width) as f32, roof.top as f32))
        .collect();
    // THE WATER THAT IS THE LEVEL: the swim family his own states
    // author, read by the words those states write, whole or not at
    // all — the ride's chain law applied to the medium (`lion::
    // load_swim_medium`). Measured over the staged bundles (2026-12-12,
    // at the v0.4 order): ENA.03 is the only lion that writes the
    // family; ZARIA's answers nothing of the shape and RAN's flight
    // answers the vertical pair but writes no art pair. A level without
    // it is asked nothing, and its water — a pool, a fall — stays the
    // places and costs the platformer already knows; this family's
    // medium authors no `DRECT` and pays nothing for being entered
    // (docs/engine-conventions.md, §The water that IS the level).
    world.swim_medium = load_swim_medium(&level.manifest.animations);
    if let Some(medium) = &mut world.swim_medium {
        // What roofs that water is the level's own `sufity=` lines —
        // the same records the ride's roof is built from.
        medium.roofs = world.balloon_roof.clone();
        log::info!(
            "the water that IS this level: the swim family is read — {} is the gait and {} its other \
             art cycle, {} is the way in, {} and {} steer, on {} row-cycles of their own",
            medium.swim.state,
            medium.swim_back.state,
            medium.enter.state,
            medium.up.state,
            medium.down.state,
            medium.swim.timeline.len() + medium.swim_back.timeline.len(),
        );
    }
    // THE MOUNT THE LEVEL PLACES, and the arrival its own `ZONE`
    // marks: read whole or not at all, the medium's own law applied
    // to the second ride — `read_the_levels_mount`.
    read_the_levels_mount(world, level);
    // THE CORRIDOR THAT CARRIES HIM across this level's water, measured
    // from the lane blocks and the dripping ceiling the level itself
    // stands — `level_build::corridor_current`, `lion::current`. Asked
    // of the same placements the school is seated across, so the corridor
    // the lion is carried along and the corridor the school is the hazard
    // of cannot drift apart.
    read_the_levels_corridor(world, level);
    // The weapon poses this same lion states write, read by the role
    // they play, beside the rows they hang on.
    read_the_levels_own_weapons(world, level);
    // THE END THE LION'S OWN ROWS STATE — the finish walk and the
    // change it names, read whole at the load or not at all.
    read_the_levels_own_end(world, level);
}

/// THE MOUNT THE LEVEL PLACES, and the arrival its own `ZONE` marks:
/// read whole or not at all (the v0.4 order, C4; the law,
/// docs/engine-conventions.md §THE MOUNT ANSWERS THE REINS ITS LEVEL
/// MARKS). ENA.03 alone writes the pair (measured 2026-12-12): the
/// `KONIK` at (4 996,450) — no physics, no damage, no energy on the
/// record, the animal that only paces — and its `ZONE` at
/// (5 044,444,5 056,456) east of it. The corridor's second zone,
/// (5 170,0,5 300,1000), stands AT the wall the corridor is behind,
/// outside any mount's reach: no read here names it, and its meaning
/// stays with the corridor's wall. The ride's FURTHER mark is read with
/// the mount (`load_mount_ride`): the question box this level stands in
/// its own corridor at (6 515,160), the column the ride ends at.
pub(super) fn read_the_levels_mount(world: &mut World, level: &LevelAssets) {
    world.mount_ride = load_mount_ride(&level.manifest);
    if let Some(mount) = &world.mount_ride {
        let placed = &level.manifest.objects[mount.object];
        log::info!(
            "the mount is read: {} at ({},{}) — the ride runs when a body reaches the mark at \
             ({},{})-({},{}) with the reins in his hand, asked with their key",
            placed.kind,
            placed.pos.left,
            placed.pos.top,
            mount.zone.0 as i32,
            mount.zone.1 as i32,
            mount.zone.2 as i32,
            mount.zone.3 as i32,
        );
    }
}

/// THE CORRIDOR THAT CARRIES HIM, read from the placements the level
/// itself stands: its lane blocks (`RBLOK`) make the passage and give its
/// far wall, and the dripping ceiling (`KROPLA`) it hangs at the passage's
/// mouth is where the carrying begins — the end of the level's own
/// teaching water. Measured over the bundles this cook carries
/// (2026-12-16): ENA.03's four `RBLOK` stair chains and seven dripping
/// ceilings, x=2 202…4 880 of carried water; no other staged level
/// writes lane blocks at all, so none is asked. The law, the scope and
/// what the pace is not: `lion::current` and `level_build::corridor_current`.
pub(super) fn read_the_levels_corridor(world: &mut World, level: &LevelAssets) {
    let is_water = world.swim_medium.is_some() && the_water_the_level_authors(&level.manifest).is_some();
    world.corridor_current = corridor_current(&level.manifest.objects, is_water);
    if let Some(band) = world.corridor_current {
        log::info!(
            "the corridor that carries him is read: x={:.0}…{:.0}, past the level's own dripping ceiling \
             to its last lane block — the water moves east at its own pace and the view past that wall \
             gives no ground back",
            band.mouth(),
            band.far_wall(),
        );
    }
}

/// THE END THE LION'S OWN ROWS STATE, read whole or not at all (the
/// v0.4 order's C6, ENA.03, 2026-12-12; `lion::load_level_finish`).
/// ENA.03 alone writes the pair (measured at the bundles this sitting,
/// and the answer-7 census measured RAN.01's state table empty of
/// `A_CHANGE_LEVEL` on 2026-12-06 — this re-run agrees): its
/// `[A_FINISH_LEVEL]` is the walk off the mount, its one exit
/// `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT` is the change of the level
/// itself, and the walk's end IS the level's end — which is also why
/// the far face asks nothing there: states before edge, census
/// answer 7, read by `level_build::states_its_own_end`. WHERE the ride
/// reaches that walk is the mark the level places east of its mount —
/// for ENA.03 its own question box at x=6 515 (`ride::MountRide::
/// arrival`, the owner's word of 2026-12-13); only a level that places
/// nothing there still rides to its own face.
pub(super) fn read_the_levels_own_end(world: &mut World, level: &LevelAssets) {
    world.level_finish = load_level_finish(&level.manifest.animations);
    if let Some(walk) = &world.level_finish {
        log::info!(
            "the ending his own rows state is read: {} runs its rows once, its one exit walks {} \
             at AC_BREAK_NEXT — the level ends at his stated rows; the ride reaches it at {}",
            walk.finish.state,
            walk.change.state,
            // WHERE that walk is reached is the level's own placement, never
            // a point this engine picks: the nearer thing it stands east of
            // its mount (`ride::MountRide::arrival`). A level that places
            // nothing there keeps its own face, as the C6 reading shipped.
            match world.mount_ride.as_ref().and_then(|mount| mount.arrival) {
                Some(x) => format!("the mark the level places at x={x:.0}"),
                None => "the world's own face".to_string(),
            }
        );
    }
}

/// THE WEAPON POSES HIS STATES WRITE, read by the role they play —
/// the model beside the rows it hangs on, asked of the same records
/// `read_the_lions_rows` just resolved. Whole halves or not at all;
/// a level whose lion names no tool-key state is asked nothing.
pub(super) fn read_the_levels_own_weapons(world: &mut World, level: &LevelAssets) {
    // THE WEAPON POSES HIS STATES WRITE, read by the role they play
    // (`lion::load_fire_family`, docs/engine-conventions.md §The
    // weapon is asked by the role its poses play). Measured over the
    // staged bundles at the same sitting as the medium above: ENA.03
    // is the only lion that names a tool-key state at all — the
    // water trio anchored on the gait the medium read, and the walk
    // pair anchored on the walk state the rows beside this call
    // resolved. A level whose
    // lion writes none is asked nothing, and its fight stays
    // `load_fight`'s. The flying body the poses throw has NO record
    // in this level — no `POCISK` placement, no `launch` word — so
    // its flight is the engine's numbers at `harpoon.rs`, and its
    // art is the unclaimed kit named by the same word the poses' own
    // sound row names (census answer 5, confirmed 2026-12-06).
    world.fire_family = crate::lion::load_fire_family(
        &level.manifest.animations,
        world.swim_medium.as_ref().map(|medium| &medium.swim),
        world.walk_timeline.as_ref(),
        &level.manifest.sheets,
        &level.weapon_pictures,
    );
    if let Some(family) = &world.fire_family {
        world.bolt_kit = crate::harpoon::find_bullet_art(level, family.sound_sample);
        // The muzzles are named in the same line because they ARE part
        // of what was read: each pose's point — where the tool its own
        // ask-row frame holds actually ends — is measured off that frame
        // at the load (`FireFamily::muzzles`, `the_tools_point`), and an
        // anchor that could see them is the difference between a law and a
        // number in a struct. The line says which reading the bundle gave,
        // because the two are different laws and a reader is entitled to
        // know which one this level's art answered.
        let point = |pose: usize| match family.muzzles[pose] {
            None => "unread, so the body's own numbers".to_string(),
            Some(muzzle) => match muzzle.up {
                Some(up) if muzzle.read == crate::lion::MuzzleRead::ToolsPoint => {
                    format!("{} px along the facing, {} px up", muzzle.across, up)
                }
                Some(up) => format!("{} px along, {} px up — its box, no ink to read", muzzle.across, up),
                None => format!("{} px along, no origin named, so the body's line", muzzle.across),
            },
        };
        log::info!(
            "the weapon this lion's states write is read: {} poses on the tool key, \
             {} asking sample {:?} at their first row, the bolt drawn from {}; \
             the muzzle is the tool's own point in the frame its ask row draws: \
             forward {}, up-pose {}, down-pose {}, walked {}, stood {}",
            family.fwd.is_some() as usize
                + family.up.is_some() as usize
                + family.dn.is_some() as usize
                + family.walk.is_some() as usize
                + family.stand.is_some() as usize,
            if family.shot_ticks.iter().all(Vec::is_empty) { "none" } else { "every pose" },
            family.sound_sample,
            world.bolt_kit.as_deref().unwrap_or("no kit this level carries"),
            point(0),
            point(1),
            point(2),
            point(3),
            point(4),
        );
    }
}

/// PLAYABILITY — the line the ride opens at is raised when the level's
/// own picture stands its ground above it (docs/engine-conventions.md
/// §THE FIRST LAYER IS A WALL FOR A RIDE, and the user's words of
/// 2026-12-07: "solid on fly" and "it can not say on the top of
/// terrain"). The record it overrules is cited, not dropped:
/// `World::balloon_line` reads the height the level hangs its own
/// balloons at, and at RAN.01 that is the `BAL` at (3424,252) — while
/// the front layer of that same level, `plan1.png`, draws its first
/// cone with its top at y=233 forty px east of the ride's start. A ride
/// opened at 252 is INSIDE that cone, and the law that makes the layer a
/// wall for a ride then holds it there: measured, the auto-driving
/// balloon stopped at x=81 and the level could not be begun.
///
/// So the line is asked of the sky in front of it: the answer is the
/// LOWEST line that meets no face the layer stands across the screen the
/// ride opens on, which is what the ride's own first seconds of flight
/// need of it. At RAN.01 that is y=218 — and 218 is that level's own
/// corridor, measured the same day: its clouds' lowest box edge is
/// y=116 and the balloon's flying box is 100 px tall, so a ride at or
/// under 218 flies under all 184 of them, and the record's 252 flies
/// into its mountains. A level whose picture draws no ground, or whose
/// record line is already clear, keeps what it states.
pub(crate) fn raise_the_opening_line_above_the_painted_ground(world: &mut World, level: &LevelAssets, centre: f32) {
    let Some(recorded) = world.balloon_line else { return };
    let ahead = centre + crate::view::view_size(1.0).0;
    let Some(highest) = level.painted_ground.the_highest_face_across(centre, ahead) else {
        return;
    };
    if highest >= recorded {
        return;
    }
    log::info!(
        "the balloon line the level states (y={recorded:.0}) stands inside the level's own painted ground \
         (its highest face across the opening screen tops y={highest:.0}); the ride opens at y={highest:.0}"
    );
    world.balloon_line = Some(highest);
}

/// The tools the level gives its own key: the place for the pickaxe, from
/// the boxes the level wrote, and the tool states it names for the key at
/// nothing.
pub(super) fn read_the_lions_tools(world: &mut World, level: &LevelAssets) {
    // The place for the pickaxe, from the level's own boxes: the
    // `KILOF_PL` that raises its state and the `RECT` that ends it.
    // What one pass of the climb is worth is read out of the state's
    // own rows — the loop it writes and the `m 9,-40` inside it — so
    // the engine invents neither the reach of a pull nor its pace.
    world.chisel_timeline = find_timeline(&level.manifest.animations, "A_KILOF", "use").cloned();
    let pass = world.chisel_timeline.as_ref().and_then(|timeline| chisel_pass(timeline, &world.tunables));
    if let (Some(timeline), Some(chisel)) = (world.chisel_timeline.as_mut(), &pass) {
        // Keep only the rows the cycle actually runs. The authored
        // list continues past the `GOTO_REL` (the `GEN K_GEN1/K_GEN2`
        // rows the exit plays) and opens with the rdir/lock entry
        // rows; the state re-plays the loop span and nothing else
        // while it climbs, so that span alone is what the animator
        // may cycle — playing the whole list made the art walk into
        // poses it never reaches and stall a full second in them.
        timeline.timeline = timeline.timeline[chisel.from..=chisel.to].to_vec();
        timeline.moves.retain(|(row, ..)| *row >= chisel.from && *row <= chisel.to);
        for row in &mut timeline.moves {
            row.0 -= chisel.from;
        }
        timeline.loops.clear();
    }
    world.chisel_zone = match &pass {
        Some(chisel) => level_chisel(&level.manifest.regions).map(|mut zone| {
            zone.pass_ticks = chisel.ticks;
            zone.chop_ticks = chisel.chop;
            zone.step = chisel.step;
            zone
        }),
        None => None,
    };
    world.chisel_seconds = pass.as_ref().map_or(0.0, |chisel| chisel.ticks as f32 * PHYS_DT);
    if let Some(zone) = &world.chisel_zone {
        log::info!(
            "the level's place for the pickaxe: box ({:.0},{:.0};{:.0},{:.0}) up to y={:.0}, \
                 {} px a pull over {:.2} s, the blow at {:.2} s into each pull",
            zone.left,
            zone.top,
            zone.right,
            zone.bottom,
            zone.end_line,
            zone.step.1,
            world.chisel_seconds,
            zone.chop_ticks as f32 * PHYS_DT
        );
    }
    // The tool states the level writes for its tool key at nothing,
    // from the same script: the answer when neither the level's
    // stone nor its rock is here — and on ZARIA.02 the one pour of
    // its watering can. All are the level's own states on their own
    // sheets, so what they cost and look like is read, never
    // guessed (see `lion::start_wind`).
    world.wind_ups = load_wind_ups(&level.manifest.animations);
    log::info!(
        "the level's tool wind-ups: {}",
        if world.wind_ups.is_empty() {
            "this level's lion has none — the tool key at nothing stays silent".to_string()
        } else {
            world
                .wind_ups
                .iter()
                .map(|(tool, wind_up)| {
                    if wind_up.runs_out {
                        format!(
                            "{} works {} once: {} rows over {:.2} s, ending where its rows do",
                            tool.label(),
                            wind_up.state,
                            wind_up.timeline.timeline.len(),
                            wind_up.seconds
                        )
                    } else {
                        format!(
                            "{} holds {} out for {:.2} s with {} rows of {}",
                            tool.label(),
                            wind_up.state,
                            wind_up.seconds,
                            wind_up.timeline.timeline.len(),
                            wind_up.timeline.sheet
                        )
                    }
                })
                .collect::<Vec<_>>()
                .join("; ")
        }
    );
}

/// The lion's fight kit, from his own state records: both weapons, the
/// three poses each, and the windows their rows arm.
pub(super) fn read_the_lions_fight(world: &mut World, level: &LevelAssets) {
    // The lion's fight kit, from his own state records: both
    // weapons, the three poses each, and the windows their rows arm.
    world.fight = load_fight(&level.manifest.animations);
    world.hit_timeline = find_timeline(&level.manifest.animations, "A_DOSTAL", "hit").cloned();
    if world.hit_timeline.is_none()
        && let Some(hit) = world.swim_medium.as_ref().and_then(|medium| medium.hit.clone())
    {
        // A medium-level's reaction is named by its family's states,
        // with the `AC_ENEMY_ATC` word they all write — ENA.03 spells
        // it `A_HIT` where ZARIA spells `A_DOSTAL` and neither writes
        // a `seq=hit` word. One reaction law, read by whichever word
        // the level uses.
        log::info!("the lion's hit reaction is the one the swim states raise: {}", hit.state);
        world.hit_timeline = Some(hit);
    }
    log::info!(
        "the lion's fight: {}",
        match &world.fight {
            Some(fight) => format!(
                "{} hand(s), {} attack state(s)",
                fight.hands.len(),
                fight.hands.iter().map(|(_, slots)| slots.iter().filter(|slot| slot.is_some()).count()).sum::<usize>()
            ),
            None => "this level's lion has no attack states".into(),
        }
    );
}

/// The level's props and the marks of its run: its balloons,
/// question-mark boxes and crowns, and the place a lost life comes back
/// to — the spawn it started at.
pub(super) fn read_the_levels_props(world: &mut World, args: &Args, level: &LevelAssets) {
    // The level's balloons, question-mark boxes and crowns, and the
    // lives the HUD counts: the original's level-start verb lands
    // energy 100 and 5 lives (reference PR-550). A life comes back
    // at the level's start until a crown marks somewhere else.
    world.balloons = level_balloons(&level.manifest.objects);
    // The difficulty word: the level's own law unless the command
    // asked for one run (`Args::easy`, `manifest.gameplay.easy`).
    let easy = args.easy.unwrap_or(level.manifest.gameplay.easy);
    world.surprises = level_surprises(&level.manifest.objects, easy);
    if !world.surprises.is_empty() {
        let charges: Vec<String> = world.surprises.iter().map(|surprise| surprise.charges.to_string()).collect();
        log::info!(
            "the level's question-mark boxes: {} wearing {} {}",
            world.surprises.len(),
            charges.join(","),
            if easy {
                "— the difficulty word has doubled what the level authored"
            } else {
                "— exactly what the level authored"
            }
        );
    }
    world.crowns = level_crowns(&level.manifest.objects, &world.tunables);
    for crown in &world.crowns {
        if let Some(wall) = crown.waits_for_wall {
            log::info!(
                "the crown at ({:.0},{:.0}) stands behind the wall the level places at ({},{}) in the same corridor: \
                 it is drawn and marks a checkpoint only after that wall has come down",
                crown.centre,
                crown.foot_line,
                level.manifest.objects[wall].pos.left,
                level.manifest.objects[wall].pos.top,
            );
        }
    }
    for crown in &world.crowns {
        if let Some(bird) = crown.waits_for {
            log::info!(
                "the crown at ({:.0},{:.0}) stands in the arena of the level's own {} at ({},{}): its own leaf \
                 writes a fight, so this crown is that stage's checkpoint and its end pays this level's part",
                crown.centre,
                crown.foot_line,
                kind_of(&level.manifest.objects, bird),
                level.manifest.objects[bird].pos.left,
                level.manifest.objects[bird].pos.top,
            );
        }
    }
    world.checkpoint = spawn_point(args, level);
    // A life lost in the sky comes back in the sky: the spot a driven
    // ride re-opens at is this marked spot, so it carries the same line
    // the level opened on. The same exemption applies as to the opening
    // itself — a `--spawn` scenario begins and returns at the spot it
    // named, and opens no ride (`world::load`) — and to `--aboard`, which
    // names its own sky and must be answered at that line, not at the
    // level's, on the second try any more than the first.
    if args.spawn.is_none()
        && args.aboard.is_none()
        && let Some(line) = world.balloon_line
    {
        world.checkpoint.1 = line;
    }
}

/// The water the level placed and the endings its records write: the
/// dive and its exit, the departure and the cut of a lost life, and
/// whether the level states an ending at all — the question the
/// level's own edge answers only behind a `false`.
pub(super) fn read_the_lions_water_and_leaving(world: &mut World, level: &LevelAssets) {
    // The water, from the level's own records: the `DRECT` it places
    // over its pool, the two lion states that run there, and what the
    // exit state commands. A level that places no box has no dive.
    world.dive_timeline = find_timeline(&level.manifest.animations, "A_WPAD", "wet").cloned();
    world.exit_timeline = find_timeline(&level.manifest.animations, "A_WYJSCIE", "dry").cloned();
    // The ending: the lion's own departure state, at the same ÷4 row
    // clock its art plays at, so the two of them leave together.
    world.departure_timeline = find_timeline(&level.manifest.animations, "A_ODLOT", "end").cloned();
    // …and whether the level states an ending AT ALL, which is the first
    // half of the order an end is asked in: its states, then its
    // regions, then its edge (docs/roadmap/v0.3-0.9.md, the RAN.01
    // census answer 7, 2026-12-06). Read once here, because it is a fact
    // about the records; only a level that writes NEITHER is ended by
    // the far face of its own world (`combat::answer_the_levels_edge`).
    world.states_its_own_end = states_its_own_end(&level.manifest);
    world.departure_ticks =
        world.departure_timeline.as_ref().map_or(0, |tl| rows::state_ticks(tl, rows::TIME_FEED_SCALE));
    world.departure_seconds = world.departure_ticks as f32 * PHYS_DT;
    // What a life costs, in rows: the deflation played once, plus the
    // looped rows up to the state's OWN exit — `A_DEAD(33)` on a
    // 31-row state is its tail loop once more (`loops: (30,27)`),
    // read from the transitions rather than invented. The state's
    // other exit, `|K_ANY`, is the skip key, not a clock. What a lost
    // life is HEARD with is a tune of its own (see
    // `ll_format::manifest::Manifest::death_music`), so the cut is
    // stretched to that tune's length when the life is spent —
    // `stretch_deflation`, and the frame that starts the tune is the
    // frame that asks for it.
    world.death_rows = find_timeline(&level.manifest.animations, "A_DEAD", "death").cloned();
    world.death_timeline = world.death_rows.clone();
    // The row its own `GOTO_REL` cycles back to: the cut's picture is
    // played once through the puffing half and then cycles those rows
    // and only those, however many copies the tune asks for.
    world.death_loop = world.death_rows.as_ref().map_or(0, rows::tail_loop_start);
    world.death_ticks = world.death_timeline.as_ref().map_or(0, |timeline| {
        let all: u32 = timeline.timeline.iter().map(|(_, duration)| *duration).sum();
        let exit = timeline
            .transitions
            .iter()
            .find(|(state, _, condition)| state == &timeline.state && condition == "AC_TIME")
            .and_then(|(_, row, _)| row.as_deref()?.parse::<usize>().ok())
            .unwrap_or(timeline.timeline.len());
        let loop_start = rows::tail_loop_start(timeline);
        let extra: u32 = timeline
            .timeline
            .iter()
            .skip(loop_start)
            .take(exit.saturating_sub(timeline.timeline.len()))
            .map(|(_, duration)| *duration)
            .sum();
        rows::row_tick(all + extra, rows::TIME_FEED_SCALE)
    });
    world.death_seconds = world.death_ticks as f32 * PHYS_DT;
    // What stays on screen when those rows have run out: the last of
    // them, held. The state ends at `A_DEAD`, which is where the
    // shipped script stops asking about him; this engine has no
    // end-of-level to hand him to, so the last picture of the `end`
    // sheet — the two of them, gone — is what the level is left
    // showing.
    world.departure_end = world.departure_timeline.as_ref().map(|timeline| {
        let mut held = timeline.clone();
        held.timeline = timeline.timeline.last().map_or_else(Vec::new, |last| vec![*last]);
        held
    });
    world.water_box = level_water(&level.manifest.animations, &level.manifest.regions);
    if let Some(pool) = &world.water_box {
        log::info!(
            "the level's water: box ({},{};{},{}), {} + {} rows, exit {:?}{}",
            pool.left,
            pool.top,
            pool.right,
            pool.bottom,
            pool.dive_ticks,
            pool.exit_ticks,
            pool.exit_pos,
            if pool.exit_left { ", turned left" } else { "" }
        );
        world.dive_seconds = pool.dive_ticks as f32 * PHYS_DT;
        world.exit_seconds = pool.exit_ticks as f32 * PHYS_DT;
    }
}

/// The level's animals: who owns what picture, which bodies the engine
/// drives, and which of them the level gave something to throw.
pub(super) fn read_the_levels_animals(world: &mut World, args: &Args, level: &LevelAssets) {
    // Placed objects animate their own baked idle loops in place;
    // whatever another body of this engine drives is kept away from
    // the generic playback by the one `Owner` table — computed
    // here, once, and asked by name everywhere else.
    world.object_owners = ownership(
        &level.manifest.objects,
        the_air_the_level_authors(&level.manifest),
        the_water_the_level_authors(&level.manifest),
    );
    world.object_anims = level
        .manifest
        .objects
        .iter()
        .zip(&world.object_owners)
        .map(|(object, owner)| object_animator(object, *owner, world.tunables.fallback_state_seconds))
        .collect();
    world.creatures = actors(level, &world.object_owners, world.tunables);
    // THE VOLCANOES ARE NOT ANIMALS: they are the level's ground, so
    // `--no-creatures` leaves them exactly where they stand and the body
    // law asks them like asks a wall (`level_build::the_volcanoes states
    // which placements these are, split by the ELEMENT each one's own
    // states name, and names the record it overrides).
    let class = the_volcanoes(&level.manifest);
    world.volcanoes = class.solid;
    world.lava = class.burning;
    world.volcano_smoke = class.smoke;
    // The band's two lines — where the level hands its drive to the player
    // and where it takes it back — are `the_lava_bands_two_lines` below.
    let (free_flight_from, driven_again_from) =
        the_lava_bands_two_lines(&world.volcanoes, &world.lava, &world.crowns, |index| {
            level.manifest.objects[index].pos.left as f32
        });
    world.free_flight_from = free_flight_from;
    world.driven_again_from = driven_again_from;
    // Their animation belongs to the physics from here: a volcano is a state
    // chain with hand-offs (`AC_TIME`, `K_GEN1`), not a strip to loop, and
    // one clock has to answer for the picture and the body. So the animator
    // this load built for them is taken away and the draw asks the
    // placement's own state instead (`combat::step_the_volcano_cycle`,
    // `present::volcano_sprite`).
    for volcano in world.volcanoes.iter().chain(world.lava.iter()) {
        if let Some(slot) = world.object_anims.get_mut(volcano.object) {
            *slot = None;
        }
    }
    if !world.volcanoes.is_empty() || !world.lava.is_empty() {
        log::info!(
            "the level's volcanoes: {} machines that stand while their own states show the vent and are flown \
             through, burning, while they show the column; its {} pictures of colourful lava are never a wall; its {} \
             other pictures of that class stay nothing",
            world.volcanoes.len(),
            world.lava.len(),
            class.not_volcanoes
        );
    }
    // THE LEVEL'S OWN LIGHTNING. The same reading as the class above, one
    // step further, kept in its own function: `read_the_levels_lightning`.
    read_the_levels_lightning(world, level);
    // THE CHAIN-HUNG ANCHORS, on the same reading again: `read_the_levels_
    // chain_hung_anchors`.
    read_the_levels_chain_hung_anchors(world, level);
    // THE DRIPPING CEILINGS, on the same reading once more: `read_the_levels_
    // dripping_ceilings`.
    read_the_levels_dripping_ceilings(world, level);
    // PAINTED SCENERY — the placements the level rides on one of its
    // drifting planes belong to its picture, not to its melee, and take
    // nothing from anybody who comes into them (`Creature::sit_in_the_
    // picture`). Said by count: a run through RAN.01's 184-picture cloud
    // wall has to read as one that knows the clouds are paint.
    let scenery = world.creatures.iter().filter(|animal| animal.is_painted_scenery()).count();
    if scenery > 0 {
        log::info!("{} of the level's animals ride its drifting planes: painted scenery, they take nothing", scenery);
    }
    if args.no_hazards {
        disable_environmental_hazards(world);
    }
    // `--no-creatures`: the animals stay unarmed, so nothing walks, throws
    // or is drawn, and the count left out is said — such a run has to look
    // like one, not like a level that never had animals.
    world.no_creatures = args.no_creatures;
    if world.no_creatures {
        log::info!("--no-creatures: {} animals the level placed are out of this run", world.creatures.len());
        world.creatures.clear();
    }
    // Which of them the level gave something to throw. ZARIA.01 ends
    // both its bird records with `POCISK,jajo.ani,jajo.mov,0,0` — a
    // body of the fruit class, in that class's own egg art, standing
    // at the animal — and an animal whose record wrote no such line
    // has no ammunition and never throws.
    world.ammo = world
        .creatures
        .iter()
        .filter_map(|creature| {
            let parent = level.manifest.objects[creature.src_index].pos;
            ThrowRecord::carried_by(&level.manifest.objects, "POCISK", parent, &world.tunables)
                .map(|record| (creature.src_index, record))
        })
        .collect();
    for creature in &mut world.creatures {
        if world.ammo.contains_key(&creature.src_index) {
            creature.carries_thrown_body();
        }
    }
    if !world.ammo.is_empty() {
        log::info!(
            "the level's animals carry {} thrown record(s): {}",
            world.ammo.len(),
            world
                .ammo
                .keys()
                .map(|src_index| format!(
                    "{} at ({},{})",
                    kind_of(&level.manifest.objects, *src_index),
                    level.manifest.objects[*src_index].pos.left,
                    level.manifest.objects[*src_index].pos.top
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    // …and which of them writes a stage of its own. A leaf that carries
    // the whole machine — a rest state whose `K_GEN1` rises, flight
    // states that walk a circle on `K_GEN2`, and ways of leaving — is run
    // by its OWN record, not by this engine's animal AI (`creatures::
    // FightScript`, the RAN.01 vulture the user's word of 2026-12-07
    // asks for). Nothing is invented here: the states, their physics and
    // their edges are the records', read once at the build.
    for creature in world.creatures.iter().filter(|creature| creature.has_own_fight()) {
        let object = &level.manifest.objects[creature.src_index];
        log::info!(
            "the level's own {} at ({},{}) writes a fight of its own: {} states, the rise on K_GEN1, the \
             circle on K_GEN2, its own leaving states",
            kind_of(&level.manifest.objects, creature.src_index),
            object.pos.left,
            object.pos.top,
            object.anims.len()
        );
    }
}

/// THE LEVEL'S OWN LIGHTNING, read and stood up. These placements' pictures
/// are state chains, not strips to loop, so their animator slot is taken away
/// here and the draw asks the row their chain reached; `level_build::
/// Lightning` names the records and the measurements, and `combat::
/// answer_the_lightning` runs the clock. The load says what it found, with the
/// sample their own states ask named as this level named it — the flash and
/// its thunder are one record.
fn read_the_levels_lightning(world: &mut World, level: &LevelAssets) {
    world.lightning = the_levels_lightning(&level.manifest)
        .into_iter()
        .map(|object| Lightning { object, state: 0, row: 0, clock: 0.0, striking: false })
        .collect();
    for flash in &world.lightning {
        if let Some(slot) = world.object_anims.get_mut(flash.object) {
            *slot = None;
        }
    }
    if world.lightning.is_empty() {
        return;
    }
    let posts: Vec<i32> = world.lightning.iter().map(|flash| level.manifest.objects[flash.object].pos.left).collect();
    let asked: Vec<String> = world
        .lightning
        .iter()
        .flat_map(|flash| level.manifest.objects[flash.object].anims.iter())
        .filter_map(|anim| anim.sound.as_ref())
        .map(|(sample, _)| {
            level
                .manifest
                .sounds
                .iter()
                .find(|row| row.index == *sample)
                .map_or_else(|| format!("row {sample} of the level's list"), |row| row.name.clone())
        })
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    log::info!(
        "the level's own lightning: {} placements at y={} from x={} to x={}, blank at the opening of their own \
         chains and asking {} at the flash",
        world.lightning.len(),
        level.manifest.objects[world.lightning[0].object].pos.top,
        posts.iter().min().unwrap_or(&0),
        posts.iter().max().unwrap_or(&0),
        if asked.is_empty() { "nothing".to_string() } else { asked.join(" and ") }
    );
    // …and what this engine adds to them: the storm that decides when one of
    // them may appear at all. Run as their records read they are a bolt every
    // 500 ms at every one of the 52, in phase; the word refused that, and the
    // interval is the user's own (`level_build::Storm`, and the law is
    // docs/engine-conventions.md §THE LEVEL'S OWN LIGHTNING IS NOT THERE
    // BETWEEN ITS FLASHES).
    log::info!(
        "the storm brings one of them up at a time, at the one its picture holds nearest the lion, drawn between \
         {:.0} and {:.0} s apart",
        world.tunables.storm_gap_seconds,
        world.tunables.storm_gap_seconds + world.tunables.storm_gap_rand_seconds
    );
}

/// THE CHAIN-HUNG ANCHORS — ENA.03's two `KOTWICA` pictures, let down on
/// their chains from the top of the level's opening (the element the owner
/// named 2026-12-13: "the chain and anchor are moving and he takes dmg for
/// hit but only for the hit in the anchor part… they moving and hurt but
/// only by touch anchor part not chain"). They are read like the level's
/// volcanoes and its lightning are read above, for the same reason: the
/// swing is a state chain, and one clock has to answer for that picture and
/// for the metal's box — the box the price is asked in
/// (`level_build::Anchor`, `combat::answer_the_chain_hung_anchors`).
/// `--no-hazards`: clear environmental hazards (volcanoes, lava vents,
/// lightning, chain-hung anchors, and ceiling drips) while keeping level
/// geometry and gadgets intact.
fn disable_environmental_hazards(world: &mut World) {
    let total =
        world.volcanoes.len() + world.lava.len() + world.lightning.len() + world.anchors.len() + world.drips.len();
    log::info!(
        "--no-hazards: {} environmental hazards disabled (volcanoes={}, lava={}, lightning={}, anchors={}, drips={})",
        total,
        world.volcanoes.len(),
        world.lava.len(),
        world.lightning.len(),
        world.anchors.len(),
        world.drips.len()
    );
    world.volcanoes.clear();
    world.lava.clear();
    world.volcano_smoke.clear();
    world.lightning.clear();
    world.anchors.clear();
    world.drips.clear();
}

fn read_the_levels_chain_hung_anchors(world: &mut World, level: &LevelAssets) {
    world.anchors = the_chain_hung_anchors(&level.manifest);
    for anchor in &world.anchors {
        if let Some(slot) = world.object_anims.get_mut(anchor.object) {
            *slot = None;
        }
    }
    if world.anchors.is_empty() {
        return;
    }
    log::info!(
        "the level hangs {} chain-hung anchors at {}; their swing runs on the physics clock, and the price is asked \
         at the anchor part of the picture, never the chain",
        world.anchors.len(),
        world
            .anchors
            .iter()
            .map(|anchor| {
                let pos = level.manifest.objects[anchor.object].pos;
                format!("({},{})", pos.left, pos.top)
            })
            .collect::<Vec<_>>()
            .join(" and ")
    );
}

/// THE DRIPPING CEILINGS — ENA.03's seven `KROPLA` generators at its roof (the
/// element the owner named in his second ENA.03 list, 2026-12-14: "should be
/// implemented droped drops — dripping at designated points, dealing damage on
/// contact"). Read like the level's anchors, volcanoes and lightning and for the
/// same reason: the swell is a state chain, and one clock must answer for that
/// picture and for the moment it releases — and for the box the drop's price is
/// asked in (`level_build::CeilingDrip`, `combat::answer_the_dripping_ceiling`).
/// The seven family members the records place at (0,0) lose their generic
/// animators with their generators: the record does not place them, it hands them
/// to the generator, and drawing them at their authored post is the bug this
/// machine replaces — CITED, NOT DROPPED, the plane pass had stood all seven of
/// them, frozen at their one still drop frame, stacked at the world corner (0,0)
/// since the level was first cooked. From this reading the family draws from its
/// machine or not at all.
fn read_the_levels_dripping_ceilings(world: &mut World, level: &LevelAssets) {
    world.drips = the_dripping_ceilings(&level.manifest);
    for drip in &world.drips {
        for claimed in [Some(drip.object), drip.member].into_iter().flatten() {
            if let Some(slot) = world.object_anims.get_mut(claimed) {
                *slot = None;
            }
        }
    }
    if world.drips.is_empty() {
        return;
    }
    log::info!(
        "the level drips from {} ceiling points at {}; each swell and release runs on its own rows clock, its drop \
         falls on its own `physics=` numbers to the levels ground, and the price is asked at the drop, never the swell",
        world.drips.len(),
        world
            .drips
            .iter()
            .map(|drip| {
                let pos = level.manifest.objects[drip.object].pos;
                format!("({},{})", pos.left, pos.top)
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// THE TWO LINES OF A LEVEL'S OWN VOLCANO BAND: where it hands its drive
/// to the player, and where it takes it back. Both lines are the level's
/// OWN CHECKPOINT CROWNS, one on each side of the volcanoes it places —
/// this engine adds no number of its own to the span.
///
/// The band's ground is the span of its volcano class, machines and burning
/// columns alike: RAN.01's first machine stands at x=12 930 and its last at
/// x=15 935. The WEST line is the last crown the level hangs BEFORE that
/// ground — its `KORONA` at x=12 760, 170 px west of the first volcano —
/// and its EAST line the first crown east of it, the `KORONA` at x=16 100,
/// 165 px past the last machine (`lion::Lion::ride_drive` carries the west
/// law, `lion::Lion::ride_fly` the east one). The same sitting asked both
/// ends: "control with camera following (without auto moving) should start
/// on begining of vulcano with erupting lava (where is crown checkpoint)";
/// "next auto camera move should back after end of vulcanos with lava";
/// then, at a picture of the band's last erupting volcano still on the
/// screen, "in that point camera sould stop moving automaticly" and
/// "precisly after first crown checkpoint after vulcans auto scroll should
/// back" — which moved the east line off the band's own last `lawa` column,
/// x=15 575. And the next word moved this one, which had been read as that
/// first `lawa` column, x=13 290: "it works in wrong place, to late, camera
/// scroling now stop near to baloon during vulcano eruption, should earlier,
/// before checkpoint crown" (2026-12-09). CITED, NOT DROPPED: the word's
/// "begining of vulcano with erupting lava (where is crown checkpoint)" is
/// the ask both ends answer — the level hung a crown at that beginning, and
/// this engine first looked at its columns instead of at its landmark.
///
/// A level that throws no burning lava has no band and drives its whole sky,
/// as it always did; a band with no crown on one side is bounded at its own
/// edge there; and a band whose east line stands no farther east than its
/// west line leaves the sky the player's to the level's edge — the same
/// answer as a band that runs to that edge.
fn the_lava_bands_two_lines(
    machines: &[crate::level_build::Volcano],
    burning: &[crate::level_build::Volcano],
    crowns: &[crate::entities::Crown],
    left: impl Fn(usize) -> f32,
) -> (Option<f32>, Option<f32>) {
    if burning.is_empty() {
        return (None, None);
    }
    let placed = machines.iter().chain(burning.iter()).map(|volcano| left(volcano.object));
    let (band_west, band_east) = (placed.clone().min_by(f32::total_cmp), placed.max_by(f32::total_cmp));
    let hung = crowns.iter().map(|crown| crown.centre);
    let (west, east) = (
        hung.clone().filter(|x| Some(*x) < band_west).max_by(f32::total_cmp).or(band_west),
        hung.filter(|x| Some(*x) > band_east).min_by(f32::total_cmp).or(band_east),
    );
    match (west, east) {
        (Some(from), Some(until)) if until > from => (Some(from), Some(until)),
        _ => (None, None),
    }
}

/// The level's set pieces, armed from its own placements, and the
/// `--climbs-down` word that parks its ladders and ropes first.
pub(super) fn arm_the_levels_machines(world: &mut World, args: &Args, level: &LevelAssets) {
    world.gadgets = level_gadgets(&level.manifest.objects, &world.object_owners, world.tunables);
    // `--climbs-down`: the level's ladders and ropes, already let down
    // to the state their own trigger parks them in. Nothing else is
    // arranged by hand — the grip window, the pose and the climb are
    // the level's from the first tick.
    if args.climbs_down.unwrap_or(level.manifest.gameplay.climbs_down) {
        let mut let_down = 0;
        for gadget in world.gadgets.iter_mut() {
            let object = match level.manifest.objects.get(gadget.src_index) {
                Some(object) => object,
                None => continue,
            };
            let climbable = object.kind.eq_ignore_ascii_case("LINA") || object.kind.eq_ignore_ascii_case("DRABINKA");
            if climbable && gadget.park(object) {
                let_down += 1;
            }
        }
        log::info!("--climbs-down: {let_down} ladder/rope let down at start");
    }
}

/// The surface and the faces: the level's own polylines, the platforms
/// its palms and grown branches lay, the ground its own first layer
/// paints over its last repetition, and the walls of the file its
/// `blokady=` names. The one `Terrain` everything else is asked against.
pub(super) fn build_the_ground_and_walls(world: &mut World, level: &LevelAssets) -> Terrain {
    // The level's walking surface, built first: the boulders of the
    // cliff head are placed ON it (their authored position is where
    // they are dropped from) and it is the route they roll along.
    let mut ground = level.manifest.ground.polylines.clone();
    ground.extend(palm_platforms(level));
    // …and the branch the level's hill ends on, which its own record
    // breaks off and regrows (`level_build::branch_ground`).
    ground.extend(branch_ground(level));
    // …and NOTHING from the level's painted first layer. The user asked
    // for it there on 2026-12-07 ("on foot solid only platform to final
    // boss fight at the end of level") and refused it the same day at the
    // level's end ("lion should be on foot only on last stage with boss
    // fight, it shouldnt have access to rest of map after that, if he
    // leave boss fight platform should fall down"): the painted layer is a
    // wall for a ride and no surface for a lion anywhere, and the end
    // stage's arena is the level's own `platformy=` ground — 17 of
    // RAN.01's 153 lines east of its last picture repetition, the two
    // widest 500 px each at y=399 (`layer_art`, which carries the whole
    // law and the measurement that decided it).
    let world_height = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&ground, world_height);
    // The level's own walls: the records of the file its `blokady=`
    // entry names (ZARIA.01: `zar.blk`). The original asks them of
    // every mover's box on every step, the lion's included, and its
    // lion answers by walking against the face (`A_ZABLOK(x)=
    // AC_BLOK`); they are the only walls this engine has.
    let walls = level_walls(level);
    // The faces of this file that stand inside a stage arena's own ground
    // are taken back out a little later, once that arena is known — see
    // `free_the_ground_of_his_arena`.
    if log::log_enabled!(log::Level::Debug) && !walls.is_empty() {
        log::debug!(
            "the level's walls: {} records: {}",
            walls.len(),
            walls
                .iter()
                .map(|wall| format!("x={} y={}..{}", wall.face, wall.top, wall.bottom))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    // …and the sky-line of the file its `sufity=` entry names — not a
    // surface to stand on; the air the actor pass asks of a flyer whose
    // record authored no box (`level_build::the_air_the_level_authors`).
    // Named beside the walls so the load says every boundary record the
    // level carried (the RAN.01 census answer 4).
    let air = the_air_the_level_authors(&level.manifest);
    if log::log_enabled!(log::Level::Debug) && !level.manifest.ceilings.is_empty() {
        log::debug!(
            "the level's ceilings: {} records, the air {}",
            level.manifest.ceilings.len(),
            air.map_or("not one span".to_owned(), |[left, right]| format!("{left}..{right}"))
        );
    }
    // THE WATER'S EDGES, NAMED THE SAME WAY (the v0.4 order's C5):
    // the sea between the level's own barriers exists only when its
    // lion rows speak swimming, and it is the strip its unboxed
    // animals move on (`level_build::the_water_the_level_authors`).
    // No line at all for a level that authored no swim family — the
    // air's rule, one step further.
    let water = the_water_the_level_authors(&level.manifest);
    if let Some([left, right]) = water {
        log::debug!("the level's own water: the sea between its barriers {left}..{right}");
    }
    terrain.add_walls(&walls);
    // …and the walls the level set among its props stand too: every
    // picture whose live state writes a `SOLID` word is armed with the
    // faces of that state's own picture — a machine's follow its states
    // (`gadgets::arm_the_wall_faces`, `reface_wall`: ENA.03's
    // interactive wall at its passage, the v0.4 order's C2b) and a
    // picture no body of this engine owns stands the one state its
    // record carries. These are the level's boundaries like the
    // `blokady=` records above: the picture and the ask are the
    // record's, and this only asks them of the body.
    crate::gadgets::arm_the_wall_faces(&mut world.gadgets, &world.object_owners, level, &mut terrain);
    // The same lines the physics uses, for the test view.
    world.ground_lines = ground;
    terrain
}

/// WHAT GROUND THIS LEVEL'S ARENAS ARE, and what stops fencing them in.
/// Asked once the level's own bird is seated — `seat_the_levels_own_bird`
/// is the one reader of the polyline he was placed over, and its two ends
/// are the arena, so this step only repeats what that one read said
/// (`Creature::his_stage_ground`) and holds it for the rest of the run
/// (`World::arena_plates`: the ride's beginning and its back line, the
/// line his circle does not cross, the walls that are not his arena's).
/// Then BOTH kinds of the level's own records that stand INSIDE such a
/// plate are taken out of what the run is asked against: its wall file's
/// faces (`Terrain::take_walls_inside_arenas`) and the faces its painted
/// first layer draws there, which are the foreground a ride is stopped by
/// (`layer_art::PaintedGround::faces_outside_arenas`, kept in
/// `World::ride_faces` for `combat::answer_the_painted_faces`). The user
/// asked both in one sitting (2026-12-08: "bushes should be penetrable"
/// and the shape of the answer in their own words — "mayby during fight
/// disable solid foregraund, and only limiting moving area"); the plate's
/// two ends are the arena's limits, and they are the level's ground
/// records, which stay.
///
/// A run with `--no-creatures` has no bird seated and so no arena: the
/// level's walls and its pictures then stand exactly as its records wrote
/// them, which is what that flag says — the animals are out of this run —
/// and is said here rather than by keeping a phantom arena alive.
pub(super) fn free_the_ground_of_his_arena(
    world: &mut World,
    terrain: &mut Terrain,
    painted: &crate::layer_art::PaintedGround,
    level: &LevelAssets,
) {
    // THE MOVING AREA IS BETWEEN THE FACES HIS LEVEL STANDS ON THAT GROUND,
    // not between the ends of the polyline, where the level stands a face
    // inside them (the user, 2026-12-09, at this arena: "boss trace seems
    // be moved left, it throwing bombs out of arena", and the bounds in
    // their own words — "moving area should be between vulcano on left and
    // high rock on right", "rock is a place when sitting sep before
    // fight"). RAN.01 stands both on its own plate: `ran.blk` writes a
    // barrier record at `x=14500 y=280..380` — the face of the `DNGANI`
    // volcano placed at (14 459,281) — and another at `x=14742 y=280..380`,
    // the face of the rock its bird's rest state sits on at (14 800,230),
    // the seat the load reads for him from the level's picture. Those two
    // columns are what the level drew as the ends of this fight; its
    // polyline runs 50 px further out at each end and nothing of the level's
    // stands out there. CITED, NOT DROPPED: this step used to take the
    // polyline's ends, reading the sixteenth word's "only limiting moving
    // area" as the plate's ends and leaving the two faces out as the bushes
    // they were read for (`Terrain::take_walls_inside_arenas`, below).
    // Measured under that reading, at this arena: the circle's first leg
    // carried him to x=14 450 — the plate's own west end, west of the
    // volcano — and his bodies fell at x=14 439, outside his arena and on
    // ground no part of it is. What those words asked against was a face
    // standing in the middle of the lion's walk and cutting his ground into
    // three short walks; here the two faces ARE the ends, so nothing stands
    // inside the arena and the same word is answered, not reversed. Where a
    // level stands no face on the ground under its bird, the polyline's ends
    // answer exactly as they did.
    for creature in world.creatures.iter_mut().filter(|creature| creature.has_own_fight()) {
        let Some(ground) = creature.his_stage_ground() else { continue };
        let kind = level.manifest.objects[creature.src_index].kind.to_ascii_lowercase();
        match his_arena_bounds(ground, terrain.wall_faces()) {
            // The westmost face is his west limit and the eastmost his east
            // one. His own post sits EAST of the east face, because he sits
            // ON the rock that face belongs to: the air he keeps his stage
            // in is in front of it, which is the place the word names.
            Some((left, right)) => {
                creature.tell_of_his_stage_ground((left, ground.1, right));
                log::info!(
                    "the level's own {} keeps his stage between the faces its own records stand on that \
                     ground: x={left:.0} and x={right:.0}, at the line y={:.0}",
                    kind,
                    ground.1
                );
            }
            None => {
                log::info!(
                    "the level's own {} keeps his stage between that ground's own ends: x={:.0} and \
                     x={:.0}, at the line y={:.0}",
                    kind,
                    ground.0,
                    ground.2,
                    ground.1
                );
            }
        }
    }
    world.arena_plates = world
        .creatures
        .iter()
        .filter(|creature| creature.has_own_fight())
        .filter_map(|creature| creature.his_stage_ground().map(|(west, _, east)| (west, east)))
        .collect();
    let (outside_his_arena, inside_his_pictures) = painted.faces_outside_arenas(&world.arena_plates);
    world.ride_faces = outside_his_arena;
    let inside_his_arena = terrain.take_walls_inside_arenas(&world.arena_plates);
    if !inside_his_arena.is_empty() {
        log::info!(
            "the level's arena keeps its own ground free: {} of its wall records stand inside that ground and are \
             not part of the arena: {}",
            inside_his_arena.len(),
            inside_his_arena
                .iter()
                .map(|wall| format!("x={} y={}..{}", wall.face, wall.top, wall.bottom))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !inside_his_pictures.is_empty() {
        let (west, east) = inside_his_pictures
            .iter()
            .fold((f32::MAX, f32::MIN), |(west, east), face| (west.min(face[0]), east.max(face[2])));
        log::info!(
            "…and the picture on that ground is scenery, not a wall: {} of the level's first-layer faces stand on \
             it (x={west:.0}..{east:.0}) and a ride is never stopped by them there",
            inside_his_pictures.len()
        );
    }
}

/// HIS ARENA IS BETWEEN THE FACES THE LEVEL STANDS ON ITS OWN GROUND. Given
/// the walking ground his stage was read to be on — its two ends and its line
/// (`Creature::his_stage_ground`) — and every wall face the level wrote, the
/// two columns the level itself drew as the ends of that ground: the
/// westmost and eastmost face standing strictly inside its polyline's ends.
/// `None` says the level stands no such pair, and then the polyline's own
/// ends bound his stage exactly as they always did. The words and the
/// measured numbers are at `free_the_ground_of_his_arena`, where this is
/// asked; RAN.01 answers x=14 500 (the face of its `DNGANI` volcano) and
/// x=14 742 (the face of the rock its bird's rest state sits on).
fn his_arena_bounds((west, _line, east): (f32, f32, f32), faces: impl Iterator<Item = f32>) -> Option<(f32, f32)> {
    let inside: Vec<f32> = faces.filter(|face| *face > west && *face < east).collect();
    let left = inside.iter().copied().reduce(f32::min)?;
    let right = inside.into_iter().reduce(f32::max)?;
    (left < right).then_some((left, right))
}

/// The level's machinery, built from the placements' boxes so the physics
/// bodies match the art: its lake, the boulders on its head, and the
/// falls those boulders close.
pub(super) fn build_the_levels_machinery(world: &mut World, args: &Args, level: &LevelAssets, terrain: &Terrain) {
    let world_height = level.manifest.level.world_size.height as f32;
    // The lake and the boulders above it: the level's own
    // machinery, built from the placements' boxes so the physics
    // bodies match the art.
    world.water = level.manifest.objects.iter().enumerate().find(|(_, object)| Supply::is_water(object)).and_then(
        |(object_index, object)| {
            let (width, height) =
                sheet_frame(level, &object.anims[0].sheet, 0).map(|frame| (frame.width, frame.height))?;
            Supply::from_placed(object_index, object, (width, height))
        },
    );
    world.boulders = level
        .manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| Boulder::is_boulder(object))
        .filter_map(|(object_index, object)| {
            // The body a boulder blocks and stands on is the pose it
            // comes to rest in — the frame its `A_STAND` state draws
            // once seated — not the tallest pose of its roll.
            let (width, height) = Boulder::standing_box(object, &level.manifest.sheets)?;
            Boulder::from_placed(object_index, object, (width, height), terrain, world_height)
        })
        .collect();
    if log::log_enabled!(log::Level::Debug) && !world.boulders.is_empty() {
        log::debug!(
            "the stones and the bodies they present: {}",
            world
                .boulders
                .iter()
                .map(|boulder| format!(
                    "x={:.0} foot={:.0} body {:.0}x{:.0}",
                    boulder.centre, boulder.foot_line, boulder.width, boulder.height
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    // The waterfalls: every `ZWODOSPD,…,wodospad.grp` header's
    // members are one authored set — the column, the flow over its
    // head, the splash at its foot. They are gathered by the header
    // that placed them, and their column is where its art is drawn,
    // so the boulder that lies across it is the one that closes it.
    world.falls = level_falls(&level.manifest);
    // `--dry-falls`: the level as it stands after the three boulders
    // have been worked and seated. Nothing else is arranged by hand
    // — the supply is cut by the same first tick that cuts it in
    // play, and the creatures that wait in that water come out by
    // the same call.
    if args.dry_falls.unwrap_or(level.manifest.gameplay.dry_falls) {
        for frame in world.falls.iter_mut() {
            frame.cut();
        }
    }
}

/// What the level placed in its own water waits for the supply to be cut
/// — one law, one predicate, one release (`split_in_the_water`).
pub(super) fn split_what_the_water_holds(world: &mut World, level: &LevelAssets) {
    // The creatures the level placed IN its own water are not there
    // while that water runs: the fish of the head and the spider at
    // the foot of its falls wait, unseen, until the supply is cut
    // (`Supply::lives_in_the_water`).
    if let Some(water) = &world.water {
        let (dry, wet) = split_in_the_water(
            std::mem::take(&mut world.creatures),
            |creature: &Creature| creature.src_index,
            &level.manifest.objects,
            water,
            &world.falls,
            &mut world.hidden_objects,
        );
        world.creatures = dry;
        world.waiting_creatures = wet;
    }
    // …and the balloons the level placed in that same water wait for
    // the supply to be cut exactly the same way (the user,
    // 2026-11-30: "baloon below water should appears after water
    // dissapears same way like fishes and spider"). One law, one
    // predicate, one release: see `split_in_the_water`.
    if let Some(water) = &world.water {
        let (dry, wet) = split_in_the_water(
            std::mem::take(&mut world.balloons),
            |balloon: &Balloon| balloon.src_index,
            &level.manifest.objects,
            water,
            &world.falls,
            &mut world.hidden_objects,
        );
        world.balloons = dry;
        world.waiting_balloons = wet;
        if !world.waiting_balloons.is_empty() {
            log::info!(
                "the level's balloons: {} hanging, {} waiting under its water",
                world.balloons.len(),
                world.waiting_balloons.len()
            );
        }
    }
}

/// Collectibles for this level: every one read off the level's own
/// authored placements — `POCISK` fruit and the expanded `GRABG` groups'
/// `GRABOBJ` tools — drawn by the object pipeline with their real sprites
/// until collected. The HUD needs nothing extra either: its art is the
/// level's cooked belt sheets (`manifest.hud`).
pub(super) fn read_the_pickables(world: &mut World, level: &LevelAssets) {
    // Collectibles for this level: every one read off the level's
    // own authored placements — `POCISK` fruit and the expanded
    // `GRABG` groups' `GRABOBJ` tools — drawn by the object
    // pipeline with their real sprites until collected. The HUD
    // needs nothing extra either: its art is the level's cooked
    // belt sheets (`manifest.hud`).
    world.items = items::authored_pickups(&level.manifest);
    log::info!(
        "pickables on the map: {} (all authored); interface belt items: {}",
        world.items.len(),
        level.manifest.hud.len()
    );
}

/// The count the interface shows when a level starts, in the order the
/// words rank. The command's `--lives` first: it exists so the LAST
/// life and the frame that follows it are a scenario, not an errand
/// through the level, and it asks for one run (same shape as
/// `--energy` beside the level's own `energy_at_start`). Then `carry` —
/// the map's memory of the chapter BEFORE this one, the lives that
/// ending left (`menu::carry_for`, handed down by `flow`; asked
/// 2026-12-02: "if i finish zaria 1 with 2 lives zaria 2 starts with 2
/// lives"). The level's own `start_lives` last, which is what the
/// first chapter and every chapter whose predecessor was never finished
/// stand on. The rare middle case is named in the log, so a play reads:
/// a level that starts below its own count says whose number it wears.
/// The lion's throw, read from the two records his own script writes
/// the same ask in. The standing gesture (`A_RZUT`, `seq=throw`) is
/// eight 300 ms rows at the state-feed scale, and the tick its LAST row
/// begins at is where the fruit leaves the hand: frames 1..6 of the
/// `throw` sheet still hold the coconut (the exact 12×13 sprite is in
/// frames 3, 4 and 5), and the last two draw the arm finished with
/// nothing in it. His air ask (`A_RZUT_UP`, the `i` sheet) is the same
/// ask between jumps — its own row list at 200 ms and its own release
/// row, read off its own art by the same last-row law. A level whose
/// records carry no `i` sheet has no air throw and says nothing.
pub(super) fn read_throw(world: &mut World, level: &LevelAssets) {
    world.throw_timeline = find_timeline(&level.manifest.animations, "A_RZUT", "throw").cloned();
    let (rows, release) = world.throw_timeline.as_ref().map_or((0, 0), throw_state_ticks);
    world.throw_rows = rows;
    world.throw_release_rows = release;
    world.air_throw_timeline = find_timeline(&level.manifest.animations, "A_RZUT_UP", "i").cloned();
    let (air_rows, air_release) = world.air_throw_timeline.as_ref().map_or((0, 0), throw_state_ticks);
    world.air_throw_rows = air_rows;
    world.air_throw_release_rows = air_release;
    // The thrown body is the level's own `POCISK`, the same class as
    // the fruit hanging on its trees: one script for the whole class,
    // so the first placement that writes a flight answers for all.
    world.throw_record = ThrowRecord::find(&level.manifest.objects, "POCISK", &world.tunables);
    if let (Some(timeline), Some(record)) = (&world.throw_timeline, &world.throw_record) {
        let object = &level.manifest.objects[record.src_index];
        log::info!(
            "the lion's throw: {} rows of the `throw` sheet ({} physics ticks), the fruit let go \
             {}/{} ticks in, flying the {} record at ({},{}) — its line ({:.0},{:.0}) at his \
             arm's {:.0} px/s, {:.2}s of smoke when it lands",
            timeline.timeline.len(),
            rows,
            release,
            rows,
            object.kind,
            object.pos.left,
            object.pos.top,
            record.launch.0,
            record.launch.1,
            THROW_ARM,
            record.smoke_seconds,
        );
    }
    if let (Some(timeline), Some(record)) = (&world.air_throw_timeline, &world.throw_record) {
        log::info!(
            "the lion's throw on air: {} rows of the `i` sheet ({} physics ticks), the fruit let \
             go {}/{} ticks in, on the same {} flight the ground gesture throws",
            timeline.timeline.len(),
            air_rows,
            air_release,
            air_rows,
            level.manifest.objects[record.src_index].kind,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{his_arena_bounds, the_lava_bands_two_lines};
    use crate::entities::level_crowns;
    use crate::level_build::the_volcanoes;
    use crate::tunables::Tunables;
    use ll_format::manifest::Manifest;
    use std::path::Path;

    /// A cooked level, read the way the game reads it: these two lines are
    /// the level's records, so the test reads them off the shipped bundle.
    fn cooked(slug: &str) -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug);
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
        ron::from_str(&text).expect("parse manifest.ron")
    }

    /// THE VOLCANO BAND IS FENCED BY THE CROWNS THE LEVEL HANGS AT ITS ENDS
    /// — not by this engine's arithmetic (the words are quoted at
    /// `the_lava_bands_two_lines`). RAN.01 stands fourteen volcano machines
    /// from x=12 930 to x=15 935 — nine solid, five burning their `lawa`
    /// channels —
    /// and the crowns it hangs on either side of that ground are its own
    /// checkpoints: x=12 760, 170 px west of the first volcano, and
    /// x=16 100, 165 px past the last. CITED, NOT DROPPED: the first two
    /// readings of the same ask took the band's own columns — its last
    /// `lawa` at x=15 575 for the east end and its first at x=13 290 for
    /// the west — which started the level's pace again with one of its
    /// volcanoes on the screen and only stopped it 530 px into the band,
    /// past the crown the level hung at its beginning. And the level's
    /// middle crown, at 14 520, stands INSIDE the band, on its stage's
    /// plate: neither line, chosen out by its own place and not by its kind.
    #[test]
    fn the_volcano_band_is_fenced_by_the_crowns_at_its_ends() {
        let ran = cooked("ran-01");
        let class = the_volcanoes(&ran);
        let crowns = level_crowns(&ran.objects, &Tunables::default());
        let left = |index: usize| ran.objects[index].pos.left as f32;
        assert_eq!(class.burning.len(), 5, "RAN.01 burns in five lava channels");
        assert_eq!(
            crowns.iter().map(|crown| crown.centre as i32).collect::<Vec<_>>(),
            [12_760, 14_520, 16_100],
            "three crowns, where the level placed them"
        );
        let placed: Vec<i32> =
            class.solid.iter().chain(class.burning.iter()).map(|volcano| left(volcano.object) as i32).collect();
        assert_eq!(placed.len(), 14, "fourteen volcano machines stand on that ground — nine solid, five burning");
        let (band_west, band_east) = (*placed.iter().min().unwrap(), *placed.iter().max().unwrap());
        assert_eq!((band_west, band_east), (12_930, 15_935), "the ground its volcano class stands on");
        assert_eq!(
            the_lava_bands_two_lines(&class.solid, &class.burning, &crowns, left),
            (Some(12_760.0), Some(16_100.0)),
            "the ride is the player's from the crown before its volcanoes to the crown past them"
        );
        // A level with no burning lava has no band: it drives its whole sky,
        // as it did before any of this — the other eleven bundles this cook
        // carries are all of that kind, the two accepted with them asked.
        for slug in ["zaria-01", "zaria-02"] {
            let level = cooked(slug);
            let class = the_volcanoes(&level);
            let crowns = level_crowns(&level.objects, &Tunables::default());
            let left = |index: usize| level.objects[index].pos.left as f32;
            assert!(class.burning.is_empty(), "{slug} throws no lava");
            assert!(!crowns.is_empty(), "{slug} hangs crowns and still has no band — a crown alone is not a line");
            assert_eq!(the_lava_bands_two_lines(&class.solid, &class.burning, &crowns, left), (None, None));
        }
    }

    /// HIS MOVING AREA IS BETWEEN THE TWO FACES HIS LEVEL STOOD ON ITS OWN
    /// GROUND (the user, 2026-12-09, at RAN.01: "moving area should be
    /// between vulcano on left and high rock on right" and "rock is a place
    /// when sitting sep before fight", after "boss trace seems be moved
    /// left, it throwing bombs out of arena"). The numbers are the level's
    /// own: its plate runs x=14 450…14 950 and its four barrier records
    /// stand at x=-1, 14 500, 14 742 and 28 880 — the volcano's face and
    /// the face of the rock its `SEP_RAN` sits on. Asked at its bird, that
    /// plate bounds his stage at 14 500…14 742, the 242 px of fight the
    /// level drew; under the earlier reading (the polyline's own ends, the
    /// sixteenth word) his circle reached x=14 450 — west of the volcano —
    /// and his bodies fell at x=14 439, outside the arena. Where a level
    /// stands nothing on the ground under its bird, its ends answer exactly
    /// as they did.
    #[test]
    fn the_arena_is_the_faces_the_level_stands_at_its_birds_ground() {
        let ran = cooked("ran-01");
        let faces: Vec<f32> = ran.walls.iter().map(|wall| wall.left as f32).collect();
        assert_eq!(faces, [-1.0, 14_500.0, 14_742.0, 28_880.0], "RAN.01 writes four barrier records");
        assert_eq!(
            his_arena_bounds((14_450.0, 339.0, 14_950.0), faces.iter().copied()),
            Some((14_500.0, 14_742.0)),
            "the volcano's face and the rock its bird sits on are the arena's ends"
        );
        // The world's own two faces and any of the level's ground outside a
        // plate answer with the ends, untouched.
        // A ground spanning the whole world still answers with the faces the
        // level stands INSIDE it: the world's own two faces are its ends, not
        // an arena's, and the level's bird is fenced by its volcano and rock.
        assert_eq!(his_arena_bounds((-1.0, 300.0, 28_880.0), faces.iter().copied()), Some((14_500.0, 14_742.0)));
        assert_eq!(his_arena_bounds((12_926.0, 314.0, 13_102.0), faces.iter().copied()), None);
        assert_eq!(his_arena_bounds((14_450.0, 339.0, 14_950.0), std::iter::empty()), None);
    }
}
