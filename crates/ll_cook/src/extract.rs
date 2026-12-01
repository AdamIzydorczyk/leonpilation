//! `ll-cook extract` — the record-level inputs, vendored byte-for-byte
//! (docs/structure-plan.md J2, decision J2a).
//!
//! One input the cook needs from the original tree is a 431 MB
//! container holding ~12 KB: `LEVELDES`, whose 17 records are a few
//! hundred bytes each. Vendoring the whole file is absurd; naming a
//! neighbour checkout is the dependency this project refuses. So
//! `extract` writes every named record of a container into its own
//! file under the output root — `.DES` records under `des/`, the rest
//! under `records/` — and writes a `MANIFEST.ron` naming the original
//! container, its SHA-256, its size, and what each record is. The
//! rule that keeps this honest is the rule every derived input here
//! follows: the bytes are a **verbatim slice of the original**, never a
//! re-encoding, and the record beside them says where they came from.
//!
//! The descriptor-name law survives the move: the shipped game names a
//! chapter's film after its descriptor record (`ZARIA1.DES` ↔
//! `ZARIA1.IS`), so the record's name becomes the file's name and the
//! chapter stem stays readable from it.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use ll_format::{des, llrs};

use crate::sha256;

/// The record written beside the vendored files:
/// `<out>/MANIFEST.ron`. Every field is a measured fact about the
/// original container as it was read, not a hand-kept note. The
/// container is named by its file name only — `docs/provenance.md` is
/// the only place a path into the original game is written.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct ExtractManifest {
    /// The container's file name, as it is named in the original game.
    pub container: String,
    pub size: u64,
    pub sha256: String,
    /// What the container is, in one line.
    pub what: String,
    pub records: Vec<VendoredRecord>,
}

/// One vendored record: the original key, the file written here
/// (relative to the output root), its byte length, and what it is.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VendoredRecord {
    pub name: String,
    pub out: String,
    pub bytes: u64,
    pub what: String,
}

/// Extract every printable-named record of `container` into `out` and
/// write the manifest. Returns it for the CLI to report.
pub fn extract(container: &Path, out: &Path) -> Result<ExtractManifest> {
    let raw = std::fs::read(container).with_context(|| format!("reading {}", container.display()))?;
    let c = llrs::Container::parse(&raw).with_context(|| format!("parsing {}", container.display()))?;

    let mut manifest = ExtractManifest {
        container: container
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| container.display().to_string()),
        size: raw.len() as u64,
        sha256: sha256::hex(&raw),
        what: format!("llrs container, {} records", c.actual()),
        records: Vec::new(),
    };

    // Deterministic order, whatever order the slots came in.
    let mut slots: Vec<&llrs::Slot> = c.slots().iter().filter(|s| s.name.is_some()).collect();
    slots.sort_by_key(|s| s.name.clone().unwrap().to_ascii_lowercase());

    let mut seen: Vec<String> = Vec::new();
    for slot in slots {
        let name = slot.name.clone().unwrap();
        let file = record_file_name(&name)?;
        if seen.iter().any(|s| s.eq_ignore_ascii_case(&file)) {
            return Err(anyhow!("record names {name:?} collide after sanitising to {file:?}"));
        }
        seen.push(file.clone());
        let dir = if file.to_ascii_lowercase().ends_with(".des") { "des" } else { "records" };
        let rel = format!("{dir}/{file}");
        let payload = c.payload(slot).with_context(|| format!("record {name}"))?;
        let path = out.join(&rel);
        std::fs::create_dir_all(path.parent().unwrap())
            .with_context(|| format!("creating {}", path.parent().unwrap().display()))?;
        std::fs::write(&path, payload).with_context(|| format!("writing {rel}"))?;
        manifest.records.push(VendoredRecord {
            name,
            out: rel,
            bytes: payload.len() as u64,
            what: describe(&c, slot),
        });
    }

    let ron = ron::ser::to_string_pretty(&manifest, ron::ser::PrettyConfig::default())
        .context("serialising MANIFEST.ron")?;
    std::fs::create_dir_all(out)
        .with_context(|| format!("creating {}", out.display()))?;
    std::fs::write(out.join("MANIFEST.ron"), ron.as_bytes())
        .with_context(|| format!("writing {}/MANIFEST.ron", out.display()))?;
    Ok(manifest)
}

/// The record key becomes a file name as written, save for the
/// characters that cannot be one (slot keys allow any printable
/// ASCII, space included).
fn record_file_name(name: &str) -> Result<String> {
    let file: String = name
        .trim()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') { ch } else { '_' })
        .collect();
    if file.is_empty() || file == "." || file == ".." {
        return Err(anyhow!("record name {name:?} has no usable file name"));
    }
    Ok(file)
}

/// One line on what a record is, read from its own bytes — never a
/// guess dressed as a fact. A nested index block is named by what it
/// points at, because that is what its bytes are.
fn describe(c: &llrs::Container, slot: &llrs::Slot) -> String {
    if slot.id == 2 && let Ok(block) = c.block(slot) {
        let mut names: Vec<String> = block.iter().filter_map(|r| r.name.clone()).collect();
        names.sort();
        names.dedup();
        return format!("nested index block of {} records naming {}", block.len(), names.join(", "));
    }
    let Ok(payload) = c.payload(slot) else {
        return "record with an out-of-range payload".to_owned();
    };
    if let Ok(text) = std::str::from_utf8(payload) {
        if let Ok(d) = des::LevelDes::parse(text) {
            if let Some(dir) = d.get("dir") {
                return format!("level descriptor record (dir={dir})");
            }
            return format!("key=value text record, {} keys", d.entries.len());
        }
        let first = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
        let first: String = first.chars().take(48).collect();
        return format!("text record, first line: {first}");
    }
    format!("raw binary record, {} bytes", payload.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Writes a NUL-padded slot key at `at` (the surrounding bytes are zero).
    fn put_key(bytes: &mut [u8], at: usize, name: &str) {
        bytes[at..at + 14][..name.len()].copy_from_slice(name.as_bytes());
    }

    /// A hand-built llrs container — the grammar from
    /// `ll_format::llrs`'s module doc, three records with a gap
    /// between them, the slot table padded to capacity.
    fn container() -> (Vec<u8>, Vec<(&'static str, &'static [u8])>) {
        let recs: Vec<(&'static str, &'static [u8])> = vec![
            ("ZARIA1.DES", b"dir=zaria.99\npozycja=1,2\n"),
            ("ENG", b"NEW GAME|LOAD|\n"),
            ("BELKA.DES", b"3,158\n10 energia.seq\n"),
        ];
        let header_len = 0x14usize;
        let slot_len = 26usize;
        let cap = recs.len();
        let data_start = header_len + slot_len * cap;
        let mut offsets = Vec::with_capacity(cap);
        let mut size = data_start;
        for (i, (_, payload)) in recs.iter().enumerate() {
            // A gap before each record: offsets are absolute, nothing
            // may assume contiguity.
            size += 7 + i * 5;
            offsets.push(size);
            size += payload.len();
        }
        let mut bytes = vec![0u8; size];
        bytes[0..4].copy_from_slice(b"llrs");
        bytes[4..8].copy_from_slice(&1u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&(cap as u32).to_le_bytes());
        bytes[16..20].copy_from_slice(&(cap as u32).to_le_bytes());
        for (i, (name, _)) in recs.iter().enumerate() {
            let at = header_len + slot_len * i;
            bytes[at..at + 14][..name.len()].copy_from_slice(name.as_bytes());
            bytes[at + 14..at + 18].copy_from_slice(&1u32.to_le_bytes());
            bytes[at + 18..at + 22].copy_from_slice(&(offsets[i] as u32).to_le_bytes());
            bytes[at + 22..at + 26].copy_from_slice(&(recs[i].1.len() as u32).to_le_bytes());
        }
        for (i, (_, payload)) in recs.iter().enumerate() {
            bytes[offsets[i]..offsets[i] + payload.len()].copy_from_slice(payload);
        }
        (bytes, recs)
    }

    fn stage(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("leo-extract-test-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a staged tree");
        dir
    }

    /// The whole point of the vendoring: what lands on disk is the
    /// record, byte-for-byte, and the manifest says where it came
    /// from — the container's own SHA-256 and size, each record's
    /// name, output path, length, and a reading of what it is.
    #[test]
    fn extract_writes_each_record_verbatim_and_a_manifest_that_names_it() {
        let dir = stage("verbatim");
        let (bytes, recs) = container();
        let src = dir.join("CONTAINER");
        std::fs::write(&src, &bytes).unwrap();

        let m = extract(&src, &dir.join("out")).expect("the staged container extracts");
        assert_eq!(m.size, bytes.len() as u64);
        assert_eq!(m.sha256.len(), 64, "a lowercase SHA-256 hex digest");
        assert_eq!(m.records.len(), 3);

        for (name, payload) in &recs {
            let rec = m.records.iter().find(|r| r.name == *name).unwrap_or_else(|| panic!("{name}"));
            let written = std::fs::read(dir.join("out").join(&rec.out)).unwrap();
            assert_eq!(written, *payload, "{name} is a verbatim slice, not a re-encoding");
            assert_eq!(rec.bytes, payload.len() as u64);
            let expect = if name.ends_with(".DES") { "des/" } else { "records/" };
            assert!(rec.out.starts_with(expect), "{name} → {}", rec.out);
            assert!(!rec.what.is_empty());
        }
        let des_rec = m.records.iter().find(|r| r.name == "ZARIA1.DES").unwrap();
        assert_eq!(des_rec.what, "level descriptor record (dir=zaria.99)");

        // The manifest parses back with the strictest reading.
        let text = std::fs::read_to_string(dir.join("out/MANIFEST.ron")).unwrap();
        let parsed: ExtractManifest = ron::from_str(&text).expect("MANIFEST.ron round-trips");
        assert_eq!(parsed.records.len(), 3);
        assert_eq!(parsed.sha256, m.sha256);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A slot key is any printable ASCII; the file name keeps it as
    /// written except where a character cannot be one. A collision
    /// after sanitising stops rather than silently overwriting.
    #[test]
    fn record_names_survive_to_file_names_or_stop_the_extract() {
        assert_eq!(record_file_name("ZARIA1.DES").unwrap(), "ZARIA1.DES");
        assert_eq!(record_file_name("ENG").unwrap(), "ENG");
        assert_eq!(record_file_name("POL ORG ").unwrap(), "POL_ORG");
        assert!(record_file_name("  ").is_err());
    }

    /// `LEVELDES` carries four records that are not text at all: they
    /// are nested index blocks (id 2) pointing at the chapter
    /// descriptors, one per language. A record like that is described
    /// by what it names, because that is what its bytes are.
    #[test]
    fn a_nested_index_block_is_named_by_the_records_it_points_at() {
        let dir = stage("nested");
        let des_payload = b"dir=zaria.99\n";
        let cap = 2usize;
        let data_start = 0x14 + 26 * cap;
        let off_des = data_start + 3;
        let off_block = off_des + des_payload.len() + 5;
        let block_len = 4 + 26;
        let mut bytes = vec![0u8; off_block + block_len];
        bytes[0..4].copy_from_slice(b"llrs");
        bytes[4..8].copy_from_slice(&1u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&(cap as u32).to_le_bytes());
        bytes[16..20].copy_from_slice(&(cap as u32).to_le_bytes());
        // Top level: the descriptor, and one language block.
        put_key(&mut bytes, 0x14, "ZARIA1.DES");
        bytes[0x14 + 14..0x14 + 18].copy_from_slice(&1u32.to_le_bytes());
        bytes[0x14 + 18..0x14 + 22].copy_from_slice(&(off_des as u32).to_le_bytes());
        bytes[0x14 + 22..0x14 + 26].copy_from_slice(&(des_payload.len() as u32).to_le_bytes());
        put_key(&mut bytes, 0x14 + 26, "ENG");
        bytes[0x14 + 40..0x14 + 44].copy_from_slice(&2u32.to_le_bytes());
        bytes[0x14 + 44..0x14 + 48].copy_from_slice(&(off_block as u32).to_le_bytes());
        bytes[0x14 + 48..0x14 + 52].copy_from_slice(&(block_len as u32).to_le_bytes());
        bytes[off_des..off_des + des_payload.len()].copy_from_slice(des_payload);
        // Inside the block: one record, its offset ABSOLUTE in the file.
        bytes[off_block..off_block + 4].copy_from_slice(&1u32.to_le_bytes());
        let inner = off_block + 4;
        put_key(&mut bytes, inner, "ZARIA1.DES");
        bytes[inner + 14..inner + 18].copy_from_slice(&1u32.to_le_bytes());
        bytes[inner + 18..inner + 22].copy_from_slice(&(off_des as u32).to_le_bytes());
        bytes[inner + 22..inner + 26].copy_from_slice(&(des_payload.len() as u32).to_le_bytes());

        let src = dir.join("LEVELDES");
        std::fs::write(&src, &bytes).unwrap();
        let m = extract(&src, &dir.join("out")).expect("the staged container extracts");
        let eng = m.records.iter().find(|r| r.name == "ENG").expect("ENG");
        assert_eq!(eng.what, "nested index block of 1 records naming ZARIA1.DES");
        assert!(eng.out.starts_with("records/"), "a block is not a .des: {}", eng.out);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
