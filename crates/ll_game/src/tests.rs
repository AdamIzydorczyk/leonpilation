// The root-pinned law pins (D9): what the frame loop, the scheduler
// and the helper tier owe the docs — the split this module's size
// asked for (docs/testing-and-harness.md §Where tests live): one child
// module per law group under src/tests/. The shared fixtures — the
// cataloged level, its manifest, the ground-line and palm builders —
// stay at this module root, which stays the same module: a child's
// `use super::*` sees them and the imports below. Test names are
// unchanged and stay citable; only the module path grew.
use super::*;
use crate::entities::level_balloons;
use crate::follow::FollowCam;
use crate::level_build::{level_falls, split_in_the_water};
use crate::present::plane_shift;
use crate::tunables::Tunables;
use std::path::Path;

/// The shipped catalog's one entry: what a started run stands on,
/// named the way the catalog names it (slug, name, bundle).
fn zaria_01() -> levels::Level {
    levels::Level { slug: "zaria-01".into(), name: "ZARIA.01".into(), path: "assets_cooked/zaria-01".into() }
}

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}

/// The y of every ground segment of the level that runs across one
/// column. Test-only on purpose: whether a placement can be
/// reached is a fact about the cooked data, so it is asked of the
/// cooked data, not of a hand-written pair of numbers.
fn ground_at(manifest: &Manifest, across: f32) -> Vec<f32> {
    manifest
        .ground
        .polylines
        .iter()
        .flat_map(|poly| poly.windows(2))
        .filter_map(|segment| {
            let (from_point, to_point) = (segment[0], segment[1]);
            let (left_end, right_end) = (from_point.left.min(to_point.left), from_point.left.max(to_point.left));
            if across < left_end as f32 || across > right_end as f32 || from_point.left == to_point.left {
                return None;
            }
            let fraction = (across - from_point.left as f32) / (to_point.left - from_point.left) as f32;
            Some(from_point.top as f32 + fraction * (to_point.top - from_point.top) as f32)
        })
        .collect()
}

fn palm_at(across: i32, crown: [(i32, i32); 2]) -> ll_format::manifest::PlacedObject {
    let point = |placed: (i32, i32)| ll_format::manifest::PointI32 { left: placed.0, top: placed.1 };
    ll_format::manifest::PlacedObject {
        kind: "PALMA".into(),
        pos: ll_format::manifest::PointI32 { left: across, top: 0 },
        raw: false,
        collision: crown.map(point).to_vec(),
        anims: Vec::new(),
        bounds: None,
        scope: Vec::new(),
        damage: None,
        energy: None,
        power: None,
        sound: None,
        physics: None,
        group: None,
        attached_to: None,
        plane: None,
        params: vec![],
        lions_own: false,
    }
}

mod bird_arena;
mod pickup_sounds;
mod pictures;
mod run_clock;
mod run_end;
mod stage_bodies;
