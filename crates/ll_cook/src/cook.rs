//! File-level helpers for the cook pipeline: locating input records and
//! writing output artifacts.
//!
//! `find_record` mirrors how the original game resolved assets: a name may
//! live at the container's top level (LEVELDES → ZARIA1.DES), inside a
//! nested index block (ETAPY → ZARIA.01 → PLAN1.PCM), or one level deeper
//! as a leaf table (ANIMACJE → ZARIA.01 → LEW.ZAR → WALK.SEQ).

use std::path::Path;

use thiserror::Error;

use ll_format::llrs::{Container, Slot};

#[derive(Debug, Error)]
pub enum CookError {
    #[error("cannot read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("{what} not found")]
    NotFound { what: String },
    #[error("{what}: {message}")]
    Format { what: String, message: String },
    #[error("writing {path}: {source}")]
    Image {
        path: String,
        #[source]
        source: image::ImageError,
    },
}

/// Reads a whole file from disk with context for the error message.
pub fn read_file(path: &Path) -> Result<Vec<u8>, CookError> {
    std::fs::read(path).map_err(|cause| CookError::Io { path: path.display().to_string(), source: cause })
}

/// Writes bytes to `dest`, creating parent directories.
pub fn write_bytes(dest: &Path, bytes: &[u8]) -> Result<(), CookError> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|cause| CookError::Io { path: parent.display().to_string(), source: cause })?;
    }
    std::fs::write(dest, bytes).map_err(|cause| CookError::Io { path: dest.display().to_string(), source: cause })
}

/// Decode a text record: UTF-8 when valid, otherwise a byte-preserving
/// Latin-1 mapping. The originals are Polish-era (CP-1250) files; a few
/// comment bytes decode as mojibake this way, but every structural token
/// in DES/MOV/PLT is pure ASCII, so parsing is unaffected either way.
pub fn decode_text(bytes: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    bytes.iter().map(|&byte| byte as char).collect()
}

/// Finds `record` in `container`: top level first, then inside the nested
/// block named `block`, then inside any nested block — recursing through
/// leaf tables.
/// Find a record inside the LEAF table `leaf` of block `block`. Art and
/// scripts are only unique inside their leaf (the original joins
/// LEAF → SCRIPT → ART): both the SEP and the LICHA leaf of ZARIA.01
/// carry `MOVE.SEQ`, and a flat scan picks the wrong creature.
pub fn find_leaf_record(container: &Container<'_>, block: &str, leaf: &str, record: &str) -> Result<Slot, CookError> {
    let top = container
        .find(block)
        .filter(|slot| slot.id == 2)
        .ok_or_else(|| CookError::NotFound { what: format!("block {block}") })?;
    let leaf_slot = container
        .block_find(top, leaf)
        .map_err(|cause| CookError::Format { what: format!("leaf {leaf}"), message: cause.to_string() })?
        .filter(|slot| slot.id == 2)
        .ok_or_else(|| CookError::NotFound { what: format!("leaf {leaf} (block {block})") })?;
    container
        .block_find(&leaf_slot, record)
        .map_err(|cause| CookError::Format { what: format!("record {record}"), message: cause.to_string() })?
        .ok_or_else(|| CookError::NotFound { what: format!("record {record} (leaf {leaf})") })
}

/// The name of the leaf under `block` that actually holds `record`
/// (used when a placement's own kind-leaf is absent: art must resolve
/// in the leaf owning the script, e.g. `SEP2.MOV` lives in `SEP`).
pub fn owning_leaf(container: &Container<'_>, block: &str, record: &str) -> Option<String> {
    let top = container.find(block).filter(|slot| slot.id == 2)?;
    for leaf in container.block(top).ok()?.iter().filter(|slot| slot.id == 2) {
        if container.block_find(leaf, record).is_ok_and(|found| found.is_some()) {
            return leaf.name.as_deref().map(str::to_lowercase);
        }
    }
    None
}

pub fn find_record(container: &Container<'_>, block: &str, record: &str) -> Result<Slot, CookError> {
    if let Some(slot) = container.find(record) {
        return Ok(slot.clone());
    }
    let mut roots: Vec<Slot> = Vec::new();
    if !block.is_empty() {
        // Resolve the named block at either depth (ZARIA.01 at top level,
        // or a leaf table like LEW.ZAR inside a level block).
        match container.find(block) {
            Some(top) if top.id == 2 => roots.push(top.clone()),
            _ => {
                for top in container.slots().iter().filter(|slot| slot.id == 2) {
                    let found = container.block_find(top, block).map_err(|cause| CookError::Format {
                        what: top.name.as_deref().unwrap_or("?").to_owned(),
                        message: cause.to_string(),
                    })?;
                    if let Some(leaf) = found
                        && leaf.id == 2
                    {
                        roots.push(leaf);
                    }
                }
            }
        }
    }
    if roots.is_empty() {
        roots = container.slots().iter().filter(|slot| slot.id == 2).cloned().collect();
    }
    for root in &roots {
        if let Some(found) = search_block(container, root, record, 0)? {
            return Ok(found);
        }
    }
    Err(CookError::NotFound { what: format!("record {record} (block {block})") })
}

fn search_block(container: &Container<'_>, parent: &Slot, record: &str, depth: u32) -> Result<Option<Slot>, CookError> {
    let entries = container.block(parent).map_err(|cause| CookError::Format {
        what: parent.name.as_deref().unwrap_or("?").to_owned(),
        message: cause.to_string(),
    })?;
    let found =
        entries.iter().find(|entry| entry.name.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(record)));
    if let Some(entry) = found {
        return Ok(Some(entry.clone()));
    }
    if depth < 2 {
        for entry in entries.iter().filter(|entry| entry.id == 2) {
            if let Some(inner) = search_block(container, entry, record, depth + 1)? {
                return Ok(Some(inner));
            }
        }
    }
    Ok(None)
}

/// Payload bytes for a located slot.
pub fn payload<'a>(container: &'a Container<'_>, slot: &Slot) -> Result<&'a [u8], CookError> {
    container
        .payload(slot)
        .map_err(|cause| CookError::Format { what: slot.name.clone().unwrap_or_default(), message: cause.to_string() })
}
