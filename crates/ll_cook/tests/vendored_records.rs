//! The records this repository carries for the cook (J2a), checked
//! against the manifest written beside them. The manifest is not a
//! comment: it is the extract's own account of the original container —
//! its size and SHA-256, and for every record its original key, its
//! file here, and its exact length. So a vendored file that was edited,
//! truncated or re-encoded by hand fails here, in the same run as the
//! cook, without needing the disc it came from.
//!
//! What this does NOT claim: that the manifest's container SHA-256 still
//! matches the real 431 MB file. Only a run against that file can say
//! that, and `docs/provenance.md` records when one last did.

use anyhow::{Context, Result};
use ll_cook::extract::ExtractManifest;

/// The repository's own input root, read the way the cook's default
/// does — from the workspace root, which is where every command in
/// AGENTS.md runs from.
fn manifest() -> Result<ExtractManifest> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/original/MANIFEST.ron");
    let text = std::fs::read_to_string(&path).context("reading the vendored record manifest")?;
    Ok(ron::from_str(&text)?)
}

/// Every record the manifest names is here, at the length it states, and
/// every level descriptor still says which level it is: the two facts
/// the cook reads.
#[test]
fn the_vendored_records_are_the_lengths_the_manifest_states() -> Result<()> {
    let m = manifest()?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/original");
    let mut descriptor_files = 0;
    for r in &m.records {
        let bytes = std::fs::read(root.join(&r.out))
            .with_context(|| format!("the manifest names {}", r.out))?;
        assert_eq!(bytes.len() as u64, r.bytes, "{} has drifted from the manifest", r.out);
        if r.what.starts_with("level descriptor record") {
            descriptor_files += 1;
            let text = String::from_utf8_lossy(&bytes);
            let d = ll_format::des::LevelDes::parse(&text)
                .with_context(|| format!("{} is not a descriptor any more", r.out))?;
            assert!(d.get("dir").is_some(), "{} names no level", r.out);
        }
    }
    assert_eq!(
        descriptor_files, 13,
        "the shipped game wires thirteen chapters, one descriptor each"
    );
    Ok(())
}

/// The descriptor the shipped ZARIA.01 is cooked from, and the chapter
/// name its record's file carries — the naming the film search depends
/// on (`ZARIA1.DES` ↔ `ZARIA1.IS`). Pinned from the carried bytes: this
/// is the record, not a copy of what it once said.
#[test]
fn the_zaria_01_descriptor_is_the_record_the_cook_reads() -> Result<()> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/original/des/ZARIA1.DES");
    let text = std::fs::read_to_string(&path)?;
    let d = ll_format::des::LevelDes::parse(&text)?;
    assert_eq!(d.get("dir"), Some("zaria.01"));
    assert_eq!(d.get("pozycja"), Some("50,640"), "the protagonist's start");
    assert_eq!(d.get("platformy"), Some("zaria_a.plt"), "the ground polylines");
    assert!(text.contains("\r\n"), "the record keeps the CRLF the original wrote");
    Ok(())
}
