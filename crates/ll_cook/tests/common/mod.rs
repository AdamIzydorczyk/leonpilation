//! The shared harness for this crate's end-to-end tests: where an input
//! IS, in the one order this repository is honest about
//! (`docs/testing-and-harness.md` §Input roots — the same order
//! `ll-cook` itself uses):
//!
//! 1. the bytes this repository carries — `data/…` for the CD's own
//!    containers, `data/original/…` for the records and HD twins it
//!    vendored (J2a), `assets_cooked/…` for the films a bundle carries
//!    verbatim;
//! 2. the original game's tree named by `$LL_CD` — for re-verifying a
//!    carried copy against real media, and for the originals that are
//!    not carried here;
//! 3. not present — said out loud, because a test that goes quiet is a
//!    pin that stopped pinning.
//!
//! The same three helpers exist in `ll_format`'s and `ll_game`'s
//! `tests/common`: a test binary is not a library, so a crate cannot
//! read another's. What must not drift is the order, and that is the
//! doc's, not this file's.
#![allow(dead_code)]

pub mod cook_runs;

use std::path::{Path, PathBuf};

/// The workspace root — the one place a test derives a repository path
/// from, never a path into another checkout.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An input this repository carries, by path from its root. There is no
/// fallback: a carried input that is missing is a broken checkout, not a
/// missing disc, and the message says where its provenance is written.
pub fn carried(rel: &str) -> PathBuf {
    let path = repo_root().join(rel);
    assert!(path.exists(), "{rel} is an input this repository carries and it is not here — see docs/provenance.md");
    path
}

/// The original game's tree, named by `$LL_CD` and by nothing else.
/// Unset, or pointing at nothing, means there is no disc here — which is
/// a cook the pipeline answers by its own announced fallbacks, not an
/// error.
pub fn ll_cd() -> Option<PathBuf> {
    std::env::var_os("LL_CD").map(PathBuf::from).filter(|path| path.exists())
}

/// The reference root a `CookOptions` should get: the disc when one is
/// named, and an empty path when none is — which `pipeline` reads as
/// "the disc's copies are not candidates".
pub fn reference_root() -> PathBuf {
    ll_cd().unwrap_or_default()
}

/// The tree a cook run reads as `--data`: this repository's copy of the
/// CD, and where only a disc exists, the disc's own `LEO/` — it holds
/// the same containers. Neither: the reason, and `None`.
pub fn data_root() -> Option<PathBuf> {
    let here = repo_root().join("data");
    if here.join("ETAPY").exists() {
        return Some(here);
    }
    match ll_cd() {
        Some(tree) if tree.join("LEO/ETAPY").exists() => Some(tree.join("LEO")),
        Some(tree) => {
            eprintln!("skip: no CD containers in the tree named by $LL_CD ({})", tree.display());
            None
        }
        None => {
            eprintln!(
                "skip: data/ETAPY is not carried here and $LL_CD names no original tree \
                 (docs/provenance.md says where it lives in the game)"
            );
            None
        }
    }
}

/// An input that may come from either place: this repository's copy
/// first, the disc's copy second, and an announced skip third. `in_repo`
/// is a path from the workspace root, `on_disc` one from `$LL_CD`.
pub fn input(in_repo: &str, on_disc: &str) -> Option<PathBuf> {
    let here = repo_root().join(in_repo);
    if here.exists() {
        return Some(here);
    }
    match ll_cd() {
        Some(tree) if tree.join(on_disc).exists() => Some(tree.join(on_disc)),
        Some(tree) => {
            eprintln!("skip: {on_disc} is not in the tree named by $LL_CD ({})", tree.display());
            None
        }
        None => {
            eprintln!(
                "skip: {in_repo} is not carried here and $LL_CD names no original tree \
                 (docs/provenance.md says where it lives in the game)"
            );
            None
        }
    }
}
