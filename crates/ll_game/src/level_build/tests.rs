// The module's law pins, grouped by subject as §Where tests
// live asks of a module owning more than one law (2026-12-16, the
// same size payment, docs/JOURNAL.md). The shared fixtures stay at
// this tests-module root, reachable at the paths other pins cite;
// a child's `use super::*` sees them. Test names are unchanged and
// stay citable; only the module path they are reached through grew.
use super::*;
use crate::entities::{Crown, level_crowns};
use crate::thrown::ThrowRecord;
use crate::tunables::Tunables;
use ll_format::manifest::Manifest;
use std::path::Path;

mod anchors;
mod flocks_birds;
mod ground_records;
mod ownership;

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}
