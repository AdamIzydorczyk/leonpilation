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
    let manifest = manifest()?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/original");
    let mut descriptor_files = 0;
    for listed in &manifest.records {
        let bytes =
            std::fs::read(root.join(&listed.out)).with_context(|| format!("the manifest names {}", listed.out))?;
        assert_eq!(bytes.len() as u64, listed.bytes, "{} has drifted from the manifest", listed.out);
        if listed.what.starts_with("level descriptor record") {
            descriptor_files += 1;
            let text = String::from_utf8_lossy(&bytes);
            let descriptor = ll_format::des::LevelDes::parse(&text)
                .with_context(|| format!("{} is not a descriptor any more", listed.out))?;
            assert!(descriptor.get("dir").is_some(), "{} names no level", listed.out);
        }
    }
    assert_eq!(descriptor_files, 13, "the shipped game wires thirteen chapters, one descriptor each");
    Ok(())
}

/// Which record answers which level, and under what name: the cook finds
/// a level by its `dir=` word and takes the CHAPTER NAME from the
/// record's own file name — the naming the shipped game itself uses for
/// the chapter's film (`ZARIA1.DES` ↔ `ZARIA1.IS`). That is a property
/// of this inventory, not of the descriptor's contents, which
/// `ll_format`'s parser pins.
#[test]
fn each_descriptor_answers_one_level_under_its_own_name() -> Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/original/des");
    let mut by_level: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(&root)? {
        let path = entry?.path();
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let bytes = std::fs::read(&path)?;
        let descriptor = ll_format::des::LevelDes::parse(&String::from_utf8_lossy(&bytes))
            .with_context(|| format!("{} is not a descriptor", path.display()))?;
        let dir_word = descriptor.get("dir").context("a descriptor with no `dir=` answers nothing")?;
        by_level.push((dir_word.to_ascii_lowercase(), stem.to_ascii_uppercase()));
    }
    by_level.sort();
    // Thirteen chapters, one record each, and the keys are the shipped
    // level keys — dotted, and NOT the file name: `zaria.01` is the
    // chapter `ZARIA1`, which is also why the chapter's film is
    // `ZARIA1.IS`. A cook that guessed the name from the key would open
    // the level with nothing in front of it.
    assert_eq!(
        by_level,
        [
            ("ena.03".to_string(), "ENA1".to_string()),
            ("ena2".to_string(), "ENA2".to_string()),
            ("junction".to_string(), "JUNCTION".to_string()),
            ("kadmar.07".to_string(), "KADMAR1".to_string()),
            ("kadmar2".to_string(), "KADMAR2".to_string()),
            ("kara.07".to_string(), "KARA".to_string()),
            ("lona.05".to_string(), "LONA".to_string()),
            ("ran.01".to_string(), "RAN".to_string()),
            ("sades.06".to_string(), "SADES".to_string()),
            ("tunga.11".to_string(), "TUNGA1".to_string()),
            ("tunga2.12".to_string(), "TUNGA2".to_string()),
            ("zaria.01".to_string(), "ZARIA1".to_string()),
            ("zaria.02".to_string(), "ZARIA2".to_string()),
        ],
        "the whole level set as the shipped game wired it"
    );
    Ok(())
}
