#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Every fixture in this workspace is the slice its record claims.
//!
//! A fixture is a byte slice of an original, committed under a crate's
//! `tests/fixtures/` so that crate's format pins run on a machine with no
//! copy of the game. What keeps a fixture a fixture and not a fake is
//! `FIXTURES.ron` beside it — the container's SHA-256, and each slice's
//! record path, offset, length and hash — written by `ll-cook extract
//! --slice`. This test reads those records back with the same types that
//! wrote them and re-derives every slice from the original, so a fixture
//! cannot drift, be hand-edited, or quietly become a re-encoding.
//!
//! Where an original is, is the harness's one order (§Input roots in
//! docs/testing-and-harness.md): the local copy under `data/`, else the
//! disc named by `$LL_CD`. With neither, the source's check is announced
//! as not run — the fixture files themselves are checked either way,
//! including against their own recorded length and hash.

mod common;

use common::{input, repo_root};
use ll_cook::extract::{FIXTURES_FILE, FixtureManifest};

/// Every fixture root in the workspace, found rather than listed, so a
/// new crate's fixtures are covered without editing this test.
fn fixture_manifests() -> Vec<(std::path::PathBuf, FixtureManifest)> {
    let root = repo_root();
    let mut found = Vec::new();
    for crate_dir in ["crates/ll_format", "crates/ll_cook", "crates/ll_game", "crates/ll_render"] {
        let path = root.join(crate_dir).join("tests/fixtures").join(FIXTURES_FILE);
        if !path.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("reading the fixture manifest");
        let manifest: FixtureManifest =
            ron::from_str(&text).unwrap_or_else(|cause| panic!("{}: {cause}", path.display()));
        assert_eq!(
            manifest.format_version,
            ll_cook::extract::FIXTURES_VERSION,
            "{}: an unknown format version",
            path.display()
        );
        found.push((path.parent().unwrap().to_path_buf(), manifest));
    }
    assert!(!found.is_empty(), "no FIXTURES.ron anywhere — the fixture harness went quiet");
    found
}

#[test]
fn every_fixture_is_the_record_its_manifest_claims() {
    for (dir, manifest) in fixture_manifests() {
        for source in &manifest.sources {
            // The slice's own record must be self-consistent even with
            // no original to compare against.
            for slice in &source.slices {
                let bytes = std::fs::read(dir.join(&slice.out))
                    .unwrap_or_else(|cause| panic!("{}: {cause}", dir.join(&slice.out).display()));
                assert_eq!(bytes.len() as u64, slice.bytes, "{}: length", slice.out);
                assert_eq!(ll_cook::sha256::hex(&bytes), slice.sha256, "{}: hash", slice.out);
            }

            let Some(container) = input(&format!("data/{}", source.container), &format!("LEO/{}", source.container))
            else {
                eprintln!(
                    "skip: {} is not here, so its {} fixture slices are checked against their \
                     own records only (docs/provenance.md says where the original lives)",
                    source.container,
                    source.slices.len()
                );
                continue;
            };
            let raw = std::fs::read(&container).expect("reading the original container");
            assert_eq!(raw.len() as u64, source.size, "{}: the container's size", source.container);
            assert_eq!(
                ll_cook::sha256::hex(&raw),
                source.sha256,
                "{}: this is not the container the manifest was written against",
                source.container
            );
            for slice in &source.slices {
                let end = slice.offset as usize + slice.bytes as usize;
                let original = raw
                    .get(slice.offset as usize..end)
                    .unwrap_or_else(|| panic!("{}: nothing at {}..{end}", source.container, slice.offset));
                let here = std::fs::read(dir.join(&slice.out)).expect("the fixture file");
                assert_eq!(
                    here, original,
                    "{} is not {} at {}..{end} — re-make it with `ll-cook extract --slice`",
                    slice.out, source.container, slice.offset
                );
            }
        }
    }
}
