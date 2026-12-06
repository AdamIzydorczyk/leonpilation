//! The rules that answer the same way at every level. They are applied
//! once per load, to every level alike; the law itself lives with the
//! family that owns it (the ground-catch is `creatures::catch_in_the_ground`,
//! the rank of the words of the interface is the body of `apply_carry`),
//! and these parts only apply it at the load. Like `super::level_records`,
//! none of them names a level.

use anyhow::Result;

use super::{Carry, World};
use crate::assets::LevelAssets;
use crate::config::Args;
use crate::creatures::{self};
use crate::terrain::Terrain;

/// The one ground-catch, applied once at load to every body the level's
/// own placement buried (`creatures::catch_in_the_ground`).
pub(super) fn catch_the_buried_bodies(wd: &mut World, terrain: &Terrain) {
    // Some levels' animal records place their bodies under their own
    // ground (see `creatures::catch_in_the_ground`); the level's
    // surface catches them here, at load, once — before the water
    // split, the counts, or a single step is taken.
    for creature in &mut wd.creatures {
        creatures::catch_in_the_ground(creature, terrain);
    }
}

/// The two numbers a run brings into a level, set into its world — the
/// one place a count enters a world. The lives follow the order the words
/// rank, which is `lives_at_start`'s to state. The chance the run kept
/// stands above nothing: no level's records and no launch word name a
/// starting scepter — a chance is only ever something the lion picks
/// up — so what the chapter before held at its ending is the whole
/// answer, and a level begun with nothing carried holds none (asked
/// 2026-12-05: "bulawa should be passed to next levels").
pub(super) fn apply_carry(wd: &mut World, args: &Args, carry: Carry) {
    wd.lives = lives_at_start(args, wd.tunables.start_lives, carry.lives);
    wd.berlo = carry.berlo;
    if carry.berlo > 0 {
        log::info!("the run carries {} berlo into this level", carry.berlo);
    }
}

pub(super) fn lives_at_start(args: &Args, start_lives: u32, carry: Option<u32>) -> u32 {
    if let (None, Some(carry)) = (args.lives, carry) {
        log::info!("the level starts on {carry} lives — what the chapter before left, remembered by the map");
    }
    args.lives.or(carry).unwrap_or(start_lives)
}

/// The one law a load refuses at its door: a level whose own numbers
/// contradict each other stops here, so nothing half-read runs. Asked the
/// same way of every level — the level's records answer, no level is named.
pub(crate) fn refuse_a_self_contradicting_level_law(args: &Args, level: &LevelAssets) -> Result<()> {
    let law = &level.manifest.gameplay;
    if law.climb_pace_min > law.climb_pace_max {
        anyhow::bail!(
            "{}: the climb band is empty (min {} above max {})",
            args.bundle().display(),
            law.climb_pace_min,
            law.climb_pace_max
        );
    }
    Ok(())
}
