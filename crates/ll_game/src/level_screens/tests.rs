// The module's law pins, grouped by subject as §Where tests
// live asks of a module owning more than one law (2026-12-16, the
// same size payment, docs/JOURNAL.md). The shared fixtures stay at
// this tests-module root, reachable at the paths other pins cite;
// a child's `use super::*` sees them. Test names are unchanged and
// stay citable; only the module path they are reached through grew.
use super::*;
use crate::config::Args;
use crate::flow::tests::zaria_01;
use clap::Parser;
use ll_format::manifest::Manifest;
use ll_render::Renderer;
use std::path::Path;

mod carry_the_run;
mod pages_and_keys;
mod records_place;

/// One shipped bundle, read exactly as the game reads it. These
/// manifests are inputs this repository carries and stages
/// (docs/provenance.md): a missing one is a broken checkout.
fn bundle(slug: &str) -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(format!("assets_cooked/{slug}"));
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .unwrap_or_else(|_| panic!("{slug}'s bundle is staged here and is not: docs/provenance.md"));
    ron::from_str(&text).expect("a shipped manifest parses")
}

fn picture<'a>(page: &'a Page, sheet: &str) -> &'a Picture {
    page.pictures.iter().find(|picture| picture.sheet == sheet).unwrap_or_else(|| panic!("the screen draws {sheet}"))
}
