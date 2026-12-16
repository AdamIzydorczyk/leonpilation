//! The machinery of the step: what the fixed step does to the
//! boulders, supplies, falls and pools the level set down — seating a
//! stone's faces into the rock, answering what the lake held, and the
//! mount's picture while he rides. This tier left `lib.rs` with the
//! root's size payment (2026-12-16, docs/JOURNAL.md); the world it
//! moves stays the parts' own (`mechanics.rs`, `world.rs`), and the
//! root's scheduler still calls it in the loop's own order.

/// One physics tick of the cliff head: the boulders roll under their
/// authored words to the x each of their own placements names, a
/// boulder that stands up becomes ground (its `A_STAND` is authored
/// `SOLID`), the waterfall whose column it now lies across stops, and
/// when every fall of the level is closed the pool's own edge is
/// answered — its supply is cut, its art becomes the still pool, and
/// the shore opens. True when any of that happened this tick, which is
/// when the terrain has to be rebuilt: a seated boulder is one-way
/// ground AND the faces of its body. `column_speed` is
/// how fast the water of a fall that still runs moves — the level's
/// word (`World::water_speed`, resolved from `manifest.gameplay`),
/// cooked at the art's own pattern `COLUMN_SPEED_PX_PER_S`.
use ll_format::manifest::Manifest;

use crate::creatures::Creature;
use crate::entities::Balloon;
use crate::lion::Lion;
use crate::lion::PHYS_DT;
use crate::mechanics::{Boulder, Supply, Waterfall};
use crate::terrain::Terrain;

pub(crate) struct MachineryEnv<'a> {
    pub(crate) manifest: &'a Manifest,
    pub(crate) world_height: f32,
    pub(crate) column_speed: f32,
    pub(crate) props: &'a crate::tunables::Tunables,
}

pub(crate) fn step_machinery(
    boulders: &mut [Boulder],
    falls: &mut [Waterfall],
    water: &mut Option<Supply>,
    terrain: &mut Terrain,
    env: &MachineryEnv<'_>,
) -> bool {
    let MachineryEnv { manifest, world_height, column_speed, props } = *env;
    if boulders.is_empty() {
        return false;
    }
    let mut new_ground = Vec::new();
    let mut new_faces = Vec::new();
    for boulder in boulders.iter_mut() {
        let Some(object) = manifest.objects.get(boulder.src_index) else { continue };
        if boulder.step(object, PHYS_DT, terrain, world_height, props) {
            if let Some(top) = boulder.platform() {
                new_ground.push(top);
            }
            // The same `SOLID` word that makes its top ground makes its
            // sides a wall: a stone that has come to rest is part of the
            // rock, and the next one along is IN FRONT of him, not under
            // his feet.
            if let Some(faces) = boulder.side_walls(object) {
                new_faces.extend(faces);
            }
        }
    }
    if !new_ground.is_empty() {
        terrain.add_platforms(&new_ground);
    }
    if !new_faces.is_empty() {
        terrain.add_walls(&new_faces);
        log::info!("the seated stones are part of the rock now: {} faces added", new_faces.len());
    }
    let mut changed = false;
    for fall in falls.iter_mut() {
        fall.step(PHYS_DT, column_speed);
        if fall.flowing() && boulders.iter().any(|boulder| fall.plugged_by(boulder)) {
            changed |= fall.cut();
        }
    }
    if !falls.is_empty()
        && falls.iter().all(|fall| !fall.flowing())
        && let Some(water) = water.as_mut()
        && let Some(object) = manifest.objects.get(water.src_index)
    {
        water.cut(object);
        changed = true;
    }
    changed
}

/// The lake answers its own creatures. With the supply cut, the ones it
/// placed under the water come out — the two fish of the head and the
/// spider at the foot of its falls — and are drawn and walk about from
/// then on. Held in manifest order, like every other live list here.
/// The supply is cut, and everything the level placed in its own water
/// comes back out of it: the fish of its pool and the spider at the foot
/// of its falls, and the balloons that hung under the lake (the user,
/// 2026-11-30: "baloon below water should appears after water dissapears
/// same way like fishes and spider"). One release for one law — see
/// `split_in_the_water`, which is what held them back at load. Both lists
/// go back in manifest order and their placements stop being hidden.
pub(crate) fn lake_answers_what_it_held(
    creatures: &mut Vec<Creature>,
    waiting: &mut Vec<Creature>,
    balloons: &mut Vec<Balloon>,
    waiting_balloons: &mut Vec<Balloon>,
    hidden: &mut Vec<usize>,
) {
    if waiting.is_empty() && waiting_balloons.is_empty() {
        return;
    }
    let let_go: Vec<usize> = waiting.iter().map(|creature| creature.src_index).collect();
    creatures.append(waiting);
    creatures.sort_by_key(|creature| creature.src_index);
    let free: Vec<usize> = waiting_balloons.iter().map(|balloon| balloon.src_index).collect();
    balloons.append(waiting_balloons);
    balloons.sort_by_key(|balloon| balloon.src_index);
    hidden.retain(|object_index| !let_go.contains(object_index) && !free.contains(object_index));
    log::info!("the water is gone: {} creatures and {} balloons come out of it", let_go.len(), free.len());
}

/// The mount's picture answers the chain that uses it. A balloon he
/// stepped into is drawn by HIS art, so the still picture the level
/// placed goes out of the world at the boarding (`Lion::take_ride_boarded`)
/// and comes back when the chain ends — its last row run out, or a fall
/// that ended it (`Lion::take_ride_ended`). The ride is a cycle (the law
/// and its records: docs/engine-conventions.md §The balloon ride runs as
/// the chain of states the lion wrote), so the same placement is walked to
/// again, and a mount that stayed hidden after its own ride would leave a
/// level with one balloon in it no balloon at all.
pub(crate) fn answer_the_mounts_picture(lion: &mut Lion, mount: Option<usize>, hidden: &mut Vec<usize>) {
    let (boarded, ended) = (lion.take_ride_boarded(), lion.take_ride_ended());
    let Some(mount) = mount else {
        return;
    };
    if boarded && !hidden.contains(&mount) {
        hidden.push(mount);
    }
    if ended {
        hidden.retain(|index| *index != mount);
    }
}
