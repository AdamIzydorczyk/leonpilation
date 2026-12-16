// The present module's law pins, by subject. One file per law group —
// the split this module's size asked for (docs/testing-and-harness.md
// §Where tests live). What more than one group asks stays at this
// module root: the shipped-bundle fixtures (`zaria`, the belt art in
// hand) and the belt-law list reading. A child's `use super::*` sees
// them and the imports below — the same module the tests always were.
// Test names are unchanged and stay citable; only the module path
// they are reached through grew.
use super::*;
use crate::attached_pictures;
use crate::config;
use crate::lion::{ENERGY_AT_START, PHYS_DT, StepInput};
use crate::playback::stretch_deflation;
use crate::terrain::Terrain;
use crate::tunables::Tunables;
use ll_format::manifest::Manifest;
use ll_render::Renderer;
use std::path::Path;

mod deflation;
mod flocks;
mod hud_belt;
mod lion_sheets;
mod placements;
mod planes;
mod water_rows;

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}

/// Belt art in hand, or nothing to say: skip like the ll_render
/// offscreen tests skip without an adapter. The device stays alive
/// with the returned assets — the TexIds are its ids.
fn belt_bundle() -> Option<(Renderer, assets::LevelAssets)> {
    belt_bundle_at("zaria-01")
}

fn belt_bundle_at(slug: &str) -> Option<(Renderer, assets::LevelAssets)> {
    let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
        return None;
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets_cooked/{slug}"));
    let level = assets::load(&mut renderer, &dir).expect("the cooked bundle loads");
    Some((renderer, level))
}

/// The belt law as a list (P0 characterization for the present
/// module): the head first, then the lives digits, the corner slot
/// LAST — later = on top is list position, so everything authored
/// for the right half of the screen forms a suffix. The head is the
/// energy meter (first frame at full, last at empty), lives are one
/// frame per digit, the bowl is one more entry of the equipment
/// cycle. And the launch's default share: authored px against
/// HALF the authored screen (`config::DEFAULT_HUD_SCALE`),
/// identical at any view size.
/// The reading a belt test asks with: the run's numbers in the shape
/// `hud_sprites` is handed. Nothing has been won — true of every belt
/// test that is not about the crown, which name the crown's own halves
/// (`crown_parts`, `crown_won_at`) themselves.
fn a_belt_reading(energy: f32, full: f32, lives: u32) -> HudReading {
    HudReading { energy, full, lives, crown_parts: 0, crown_won_at: None, phys_steps: 0 }
}
