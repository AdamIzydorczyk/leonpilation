//! Finding one level's records: the vendored copy first, then the
//! disc, and the first container that answers.

use crate::cook::{CookError, decode_text, payload, read_file};
use ll_format::des;
use ll_format::llrs::Container;
use std::path::PathBuf;

use super::CookOptions;

pub(super) fn fmt_err(what: &str) -> impl Fn(ll_format::FormatError) -> CookError + '_ {
    move |cause| CookError::Format { what: what.to_owned(), message: cause.to_string() }
}

pub(super) fn load_first(candidates: &[PathBuf]) -> Result<Vec<u8>, CookError> {
    for path in candidates {
        if path.exists() {
            return read_file(path);
        }
    }
    Err(CookError::NotFound {
        what: format!("one of {:?}", candidates.iter().map(|path| path.display().to_string()).collect::<Vec<_>>()),
    })
}

/// Paths under the reference tree — and NO paths at all when no
/// reference was given. An empty `--reference` must not become
/// cwd-relative paths that could match something by accident: with no
/// disc, the disc's copies simply are not candidates.
pub(super) fn disc_paths(opts: &CookOptions<'_>, rels: &[&str]) -> Vec<PathBuf> {
    if opts.reference.as_os_str().is_empty() {
        return Vec::new();
    }
    rels.iter().map(|rel| opts.reference.join(rel)).collect()
}

/// Locate the level's descriptor, with its chapter stem: the shipped
/// game names a chapter's film exactly after its descriptor
/// (`ZARIA1.DES` ↔ `ZARIA1.IS`), and the film search needs that name.
/// This repository's own records are read FIRST — `originals/des/
/// <NAME>.DES`, vendored one file per record by `ll-cook extract`
/// (J2a), the file named by the record's own key — and the original's
/// `LEVELDES` container answers only what is not carried here, which is
/// a fallback and says so.
pub(super) fn find_level(opts: &CookOptions<'_>) -> Result<(String, des::LevelDes), CookError> {
    if let Some(found) = find_vendored_level(opts) {
        return found;
    }
    log::warn!(
        "{} is not one of this repository's records: reading its descriptor from {}",
        opts.level,
        if opts.reference.as_os_str().is_empty() {
            "no reference tree — pass --reference, or vendor the record with `ll-cook extract`"
        } else {
            "the reference tree"
        },
    );
    let candidates = disc_paths(opts, &["LEO/LEVELDES", "LEO_HDD/LEVELDES"]);
    let des_raw = load_first(&candidates)?;
    let des_c = Container::parse(&des_raw).map_err(fmt_err("LEVELDES"))?;
    find_level_des(&des_c, opts.level)
}

/// The descriptor among the records this repository carries, matched by
/// its own `dir=` line. `None` means "no such record here" — including
/// when there is no record directory at all, which is the same answer.
pub(super) fn find_vendored_level(opts: &CookOptions<'_>) -> Option<Result<(String, des::LevelDes), CookError>> {
    let dir = opts.originals.join("des");
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|cause| cause.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("des")))
        .collect();
    files.sort();
    for path in files {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let bytes = match read_file(&path) {
            Ok(bytes) => bytes,
            Err(cause) => return Some(Err(cause)),
        };
        let Ok(parsed) = des::LevelDes::parse(&decode_text(&bytes)) else { continue };
        if parsed.get("dir").is_some_and(|dir_value| dir_value.eq_ignore_ascii_case(opts.level)) {
            return Some(Ok((stem, parsed)));
        }
    }
    None
}

/// The same answer from the original's `LEVELDES` container.
pub(super) fn find_level_des(des_c: &Container<'_>, level: &str) -> Result<(String, des::LevelDes), CookError> {
    for slot in des_c.slots().iter().filter(|slot| slot.id == 1) {
        let name = slot.name.clone().unwrap_or_default();
        let is_des = name.to_ascii_lowercase().ends_with(".des");
        if !is_des {
            continue;
        }
        let text = decode_text(payload(des_c, slot)?);
        let Ok(parsed) = des::LevelDes::parse(&text) else { continue };
        if parsed.get("dir").is_some_and(|dir_value| dir_value.eq_ignore_ascii_case(level)) {
            let stem = name[..name.len() - 4].to_owned();
            return Ok((stem, parsed));
        }
    }
    Err(CookError::NotFound { what: format!("level descriptor for {level}") })
}
