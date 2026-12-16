//! The shared cook-run harness for this crate's end-to-end binaries:
//! what a cook run is given, and the two ways a test asks for a
//! cooked bundle. Moved out of `cook_e2e.rs` whole when that file's
//! size asked for the split (2026-12-16, docs/JOURNAL.md); the
//! inputs' one rule stays `common`'s, §Input roots in
//! docs/testing-and-harness.md.

// Test-side code: the same permission every end-to-end binary carries
// at its root — a missing input is a skip, but a broken one says so
// loudly.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::{data_root, reference_root};
use crate::common::carried;
use std::path::PathBuf;

pub fn bake_laws() -> ll_cook::bake_laws::BakeLaws {
    ll_cook::bake_laws::BakeLaws::load(&carried("config/bake_laws.ron")).expect("the shipped law file loads")
}

/// What a cook run is given: the CD containers from wherever they can be
/// read, the text layer this repository carries, and the disc only when
/// one is named (an empty reference root means the disc's copies are not
/// candidates at all).
pub struct Inputs {
    pub data: PathBuf,
    pub originals: PathBuf,
    pub reference: PathBuf,
}

pub fn inputs() -> Option<Inputs> {
    Some(Inputs { data: data_root()?, originals: carried("data/original"), reference: reference_root() })
}

/// The cooked ZARIA.01 manifest, once per test binary. `None` when the
/// CD's containers are nowhere to be read, which is how this suite skips.
pub fn zaria() -> Option<&'static ll_cook::manifest::Manifest> {
    use std::sync::OnceLock;
    static CACHED: OnceLock<Option<ll_cook::manifest::Manifest>> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            let index = inputs()?;
            let out = std::env::temp_dir().join(format!("leo-cook-test-e2e-manifest-{}", std::process::id()));
            ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
                data: &index.data,
                originals: &index.originals,
                reference: &index.reference,
                out: &out,
                level: "ZARIA.01",
                laws: &bake_laws(),
            })
            .ok()?;
            let text = std::fs::read_to_string(out.join("zaria-01").join("manifest.ron")).ok()?;
            ron::from_str(&text).ok()
        })
        .as_ref()
}

/// Cook one named level and read its manifest back — the same run, the
/// same inputs, the same law file, for any level. `None` is this suite's
/// one skip: the CD's containers are readable from neither place. Each
/// caller cooks into a tree of its OWN: the harness runs the tests of one
/// binary concurrently, and two tests that cooked the same level into one
/// shared tree raced — one deleted it while the other read its sheets
/// (measured 2026-12-06: `the_level_carries_the_interface_art_its_own_block_repeats`
/// failed about one run in five, in the full suite and in this binary
/// alone). A test thread's name IS its test path, so it names the tree.
pub fn cooked(level: &str) -> Option<(ll_cook::manifest::Manifest, PathBuf)> {
    let index = inputs()?;
    let slug = level.to_lowercase().replace('.', "-");
    let who = std::thread::current().name().unwrap_or("anon").replace("::", "-");
    let out = std::env::temp_dir().join(format!("leo-cook-test-{slug}-{who}"));
    let _ = std::fs::remove_dir_all(&out);
    ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
        data: &index.data,
        originals: &index.originals,
        reference: &index.reference,
        out: &out,
        level,
        laws: &bake_laws(),
    })
    .ok()?;
    let dir = out.join(&slug);
    let text = std::fs::read_to_string(dir.join("manifest.ron")).ok()?;
    Some((ron::from_str(&text).ok()?, dir))
}
