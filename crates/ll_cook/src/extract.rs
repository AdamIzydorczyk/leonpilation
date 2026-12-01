//! `ll-cook extract` — the record-level inputs, vendored byte-for-byte.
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
//!
//! `--slice RECORD=OUT` is the same rule at a smaller scale: one record,
//! or one reached through its index block as `BLOCK/RECORD`, written
//! verbatim where a test can read it, and named in `FIXTURES.ron` with
//! the container's SHA-256 and the slice's offset, length and hash. A
//! format's contract then holds on a machine that has no copy of the
//! game, and the slice can be re-made and compared rather than trusted.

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
        container: container_name(container),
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

/// The record written beside fixture slices: `<out>/FIXTURES.ron`. A
/// fixture is a slice of an original, kept so a format's contract can be
/// checked on a machine that has no copy of the game. What makes it a
/// fixture rather than a fake is this record — which container, at what
/// offset, for how long, and the slice's own SHA-256 — so the bytes can
/// be re-made and compared with the original instead of trusted.
/// `format_version` is this file's own number under the same discipline
/// as a bundle manifest: an addition bumps it and carries a default.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct FixtureManifest {
    pub format_version: u32,
    pub sources: Vec<FixtureSource>,
}

/// One original that slices came from, with its measured facts. Named by
/// file name only — `docs/provenance.md` is the only place a path into
/// the original game is written.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct FixtureSource {
    pub container: String,
    pub size: u64,
    pub sha256: String,
    pub slices: Vec<FixtureSlice>,
}

/// One slice: the record it is (through an index block as
/// `BLOCK/RECORD`), the file it was written to, its offset and length in
/// the original, its own SHA-256, and what it is.
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct FixtureSlice {
    pub record: String,
    pub out: String,
    pub offset: u64,
    pub bytes: u64,
    pub sha256: String,
    pub what: String,
}

/// The manifest's file name, and its own format number.
pub const FIXTURES_FILE: &str = "FIXTURES.ron";
pub const FIXTURES_VERSION: u32 = 1;

/// One `--slice` argument: `RECORD=OUT`, the record's name (through an
/// index block as `BLOCK/RECORD`) and the file to write it to, relative
/// to the output root.
#[derive(Debug, Clone)]
pub struct SliceSpec {
    pub record: String,
    pub out: String,
}

/// Reads one `--slice` argument. The split is on the first `=`: a slot
/// key is printable ASCII and an output path never holds one.
pub fn parse_slice_spec(arg: &str) -> Result<SliceSpec> {
    let (record, out) =
        arg.split_once('=').ok_or_else(|| anyhow!("--slice wants RECORD=OUT, got {arg:?}"))?;
    if record.trim().is_empty() || out.trim().is_empty() {
        return Err(anyhow!("--slice wants a record name and an output path, got {arg:?}"));
    }
    Ok(SliceSpec { record: record.trim().to_owned(), out: out.trim().to_owned() })
}

/// Resolve a `BLOCK/RECORD` path through nested index blocks: every step
/// after the first is looked for inside the block before it.
fn record_slot(c: &llrs::Container, path: &str) -> Result<llrs::Slot> {
    let mut steps = path.split('/').map(str::trim).filter(|s| !s.is_empty());
    let first = steps.next().ok_or_else(|| anyhow!("empty record path"))?;
    let mut slot =
        c.find(first).cloned().ok_or_else(|| anyhow!("no record {first:?} in the container"))?;
    for step in steps {
        slot = c
            .block_find(&slot, step)?
            .ok_or_else(|| anyhow!("no record {step:?} inside {:?}", slot.name))?;
    }
    Ok(slot)
}

/// How a container is named in a manifest: by file name, never by a path
/// that only makes sense on the machine that read it.
pub fn container_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Write the named slices verbatim under `out` and merge them into
/// `<out>/FIXTURES.ron`: this call's container replaces its own record
/// there and every other container's stays as it was, so slices taken
/// from two originals share one honest manifest.
pub fn extract_slices(
    container: &Path,
    out: &Path,
    specs: &[SliceSpec],
) -> Result<FixtureManifest> {
    let raw = std::fs::read(container).with_context(|| format!("reading {}", container.display()))?;
    let c = llrs::Container::parse(&raw).with_context(|| format!("parsing {}", container.display()))?;
    let name = container_name(container);

    let mut source = FixtureSource {
        container: name.clone(),
        size: raw.len() as u64,
        sha256: sha256::hex(&raw),
        slices: Vec::new(),
    };
    for spec in specs {
        let slot = record_slot(&c, &spec.record)
            .with_context(|| format!("record {} of {}", spec.record, name))?;
        let payload =
            c.payload(&slot).with_context(|| format!("record {} of {}", spec.record, name))?;
        let path = out.join(&spec.out);
        std::fs::create_dir_all(path.parent().unwrap())
            .with_context(|| format!("creating {}", path.parent().unwrap().display()))?;
        std::fs::write(&path, payload).with_context(|| format!("writing {}", path.display()))?;
        source.slices.push(FixtureSlice {
            record: spec.record.clone(),
            out: spec.out.clone(),
            offset: slot.data_off as u64,
            bytes: payload.len() as u64,
            sha256: sha256::hex(payload),
            what: describe(&c, &slot),
        });
    }

    let path = out.join(FIXTURES_FILE);
    let mut manifest = match std::fs::read_to_string(&path) {
        Ok(text) => ron::from_str::<FixtureManifest>(&text)
            .with_context(|| format!("reading {}", path.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            FixtureManifest { format_version: FIXTURES_VERSION, sources: Vec::new() }
        }
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    if manifest.format_version != FIXTURES_VERSION {
        return Err(anyhow!(
            "{}: format version {} is not the {} this build writes",
            FIXTURES_FILE,
            manifest.format_version,
            FIXTURES_VERSION
        ));
    }
    let written: Vec<String> = source.slices.iter().map(|s| s.out.clone()).collect();
    match manifest.sources.iter_mut().find(|s| s.container == name) {
        Some(existing) => {
            existing.size = source.size;
            existing.sha256 = source.sha256.clone();
            existing.slices.retain(|s| !written.contains(&s.out));
            existing.slices.append(&mut source.slices);
        }
        None => manifest.sources.push(source),
    }
    for s in &mut manifest.sources {
        s.slices.sort_by(|a, b| a.out.cmp(&b.out));
    }
    manifest.sources.sort_by(|a, b| a.container.cmp(&b.container));

    let ron_text = ron::ser::to_string_pretty(&manifest, ron::ser::PrettyConfig::default())
        .with_context(|| format!("serialising {FIXTURES_FILE}"))?;
    std::fs::create_dir_all(out)
        .with_context(|| format!("creating {}", out.display()))?;
    std::fs::write(&path, ron_text.as_bytes())
        .with_context(|| format!("writing {}", path.display()))?;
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

    /// The same grammar with one nested index block: a top-level record
    /// and a block whose own slot points back at that record by an
    /// ABSOLUTE offset — the shape `LEVELDES` and `ANIMACJE` use, and
    /// the reason `BLOCK/RECORD` has to be resolved through the block.
    fn container_with_a_block() -> Vec<u8> {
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
        bytes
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
        let bytes = container_with_a_block();

        let src = dir.join("LEVELDES");
        std::fs::write(&src, &bytes).unwrap();
        let m = extract(&src, &dir.join("out")).expect("the staged container extracts");
        let eng = m.records.iter().find(|r| r.name == "ENG").expect("ENG");
        assert_eq!(eng.what, "nested index block of 1 records naming ZARIA1.DES");
        assert!(eng.out.starts_with("records/"), "a block is not a .des: {}", eng.out);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn slice_arguments_are_read_or_refused() {
        let s = parse_slice_spec("LEW.ZAR/WALK.SEQ=animacje/walk.seq").unwrap();
        assert_eq!((s.record.as_str(), s.out.as_str()), ("LEW.ZAR/WALK.SEQ", "animacje/walk.seq"));
        // An output path may hold directories; the split is the first `=`.
        let s = parse_slice_spec("ZARIA.MOD=sound/zaria.mod").unwrap();
        assert_eq!(s.out, "sound/zaria.mod");
        assert!(parse_slice_spec("ZARIA.MOD").is_err(), "an output path is not optional");
        assert!(parse_slice_spec("=sound/zaria.mod").is_err(), "nor is a record name");
    }

    /// `--slice` is the same law at one record's size: the bytes are the
    /// record verbatim, reached through its index block when it has one,
    /// and `FIXTURES.ron` says which container (by its SHA-256), which
    /// offset, what length and what hash — so the file can be re-made
    /// and compared instead of trusted.
    #[test]
    fn a_slice_is_the_record_verbatim_and_the_manifest_names_it() {
        let dir = stage("slices");
        let bytes = container_with_a_block();
        let src = dir.join("CONTAINER");
        std::fs::write(&src, &bytes).unwrap();
        let out = dir.join("fixtures");
        let specs = [parse_slice_spec("ENG/ZARIA1.DES=text/zaria1.des").unwrap()];

        let m = extract_slices(&src, &out, &specs).expect("the staged record slices");
        assert_eq!(m.sources.len(), 1);
        let source = &m.sources[0];
        assert_eq!(source.container, "CONTAINER");
        assert_eq!(source.size, bytes.len() as u64);
        assert_eq!(source.sha256, sha256::hex(&bytes));
        let slice = &source.slices[0];
        assert_eq!(slice.record, "ENG/ZARIA1.DES");
        assert_eq!(slice.out, "text/zaria1.des");
        assert_eq!(slice.bytes, 13, "the record's own length, not the block's");
        assert_eq!(slice.sha256, sha256::hex(b"dir=zaria.99\n"));
        assert!(!slice.what.is_empty());
        // The offset is absolute in the original, which is what makes the
        // slice checkable.
        let written = std::fs::read(out.join(&slice.out)).unwrap();
        assert_eq!(written, b"dir=zaria.99\n", "a verbatim slice, not a re-encoding");
        assert_eq!(&bytes[slice.offset as usize..][..slice.bytes as usize], written);

        let text = std::fs::read_to_string(out.join(FIXTURES_FILE)).unwrap();
        let parsed: FixtureManifest = ron::from_str(&text).expect("FIXTURES.ron round-trips");
        assert_eq!(parsed.format_version, 1);
        assert_eq!(parsed.sources[0].slices.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One test tree's fixtures come from more than one original, and
    /// they share one manifest: re-taking a slice leaves every other
    /// record — from this container or another — exactly as it was.
    #[test]
    fn slices_from_two_containers_share_one_manifest() {
        let dir = stage("two-sources");
        let out = dir.join("fixtures");
        let first = dir.join("SOUND");
        std::fs::write(&first, container().0).unwrap();
        let second = dir.join("ANIMACJE");
        std::fs::write(&second, container().0).unwrap();

        extract_slices(&first, &out, &[parse_slice_spec("ENG=records/eng").unwrap()])
            .expect("the first container");
        extract_slices(&second, &out, &[parse_slice_spec("BELKA.DES=records/belka").unwrap()])
            .expect("the second container");
        // Re-taking one slice rewrites its record and leaves the rest.
        extract_slices(&first, &out, &[parse_slice_spec("ENG=records/eng").unwrap()])
            .expect("the first container again");

        let text = std::fs::read_to_string(out.join(FIXTURES_FILE)).unwrap();
        let m: FixtureManifest = ron::from_str(&text).expect("one manifest, two sources");
        let names: Vec<&str> = m.sources.iter().map(|s| s.container.as_str()).collect();
        assert_eq!(names, ["ANIMACJE", "SOUND"], "a stable order, whatever the calls'");
        let total: usize = m.sources.iter().map(|s| s.slices.len()).sum();
        assert_eq!(total, 2, "two records, not three: the re-take replaced its own");
        assert!(std::fs::read(out.join("records/eng")).is_ok());
        assert!(std::fs::read(out.join("records/belka")).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
