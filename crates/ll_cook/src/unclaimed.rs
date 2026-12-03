//! The pictures a level's own containers carry that nothing in the level
//! names — the second half of "cook what the game holds".
//!
//! Measured record by record across every block on 2026-12-03, at the
//! user's ask ("cook EVERY asset in game, used and non used"): the level
//! blocks hold picture records their own descriptors, scripts and
//! placement lists never ask by. Two kinds, and both are the shipped
//! data's own holdings:
//!
//! - the interface art every chapter block repeats inside itself —
//!   `PAUZA.SEQ` (the pause word, thirty frames of it), `TAK`/`NIE`,
//!   `POWROT`, `NEXT`/`PREV`, `MOUSE.SEQ` (the pointer), the `POMOC##`
//!   help words, the `ANIM0x` frames and the `BACK.PCX` island. The
//!   original ships them per level, so each level's bundle carries its
//!   own copy of them: a pause screen drawn faithfully is drawn from the
//!   level's art, which is where the original kept it;
//! - the art of animals, projectiles and pickups the shipped levels never
//!   place — SADES.06's `POCISK_*` cannon and arrow art, TUNGA2.12's
//!   `GRABOBJ_*` pickups, KADMAR2's `M##.PCX` pictures.
//!
//! They are baked by the same packers into the same PNG form and listed
//! under [`Manifest::unclaimed`] — a separate list because "a record
//! names this" and "nothing names this" are different facts, and that
//! difference is exactly what a later version reads — and it is here:
//! the level's own `.MNU` screens, `ll_game::level_screens` (2026-12-03).
//!
//! Not here: any record a sheet already stands for — the names the
//! level's own passes baked are collected first and passed over, which
//! covers the class-aliased art (`KAMIEN` + `K1.SEQ` is already the
//! bundle's `kamien_k1`) — and anything with no canvas. An element that
//! declares no shape rows is an art hole wherever it is found; an
//! unasked art hole is not a fallback, so it is said at `debug`, not
//! `warn`: the clean-cook law answers a level that was asked for
//! something it does not hold, and nothing asked for this.

use crate::cook::{CookError, payload};
use crate::manifest::{Manifest, SizeU32, SpriteSheet};
use crate::pictures::{self, Drawn};
use crate::pipeline::{CookOptions, bake_rgba, pal_rgb, write_png};
use ll_format::{
    llrs::{Container, Slot},
    pal, pcm, pcx, seq,
};
use std::collections::BTreeSet;
use std::path::Path;

/// The picture kinds this pass bakes. Everything else in a level block is
/// a record the cook already reads as text or law (`.DES`, `.MOV`,
/// `.PLT`, `.PAL`, `.BLK`) or holds verbatim (`.WAV`, `.MOD`).
const PICTURES: [&str; 3] = ["seq", "pcx", "pcm"];

/// One picture this pass found, with the leaf it sits in: `None` for a
/// record directly in the level's own block (every `ETAPY` picture is one
/// of those), `Some(leaf)` for a record inside an `ANIMACJE` leaf — the
/// class the original groups a mover's frames by.
struct Found<'a> {
    leaf: Option<String>,
    name: String,
    bytes: &'a [u8],
}

/// Bake every unclaimed picture of one level's two blocks into its
/// bundle. The count is returned for the cook's summary, which is what
/// the accept recipes read.
pub(crate) fn bake(
    opts: &CookOptions<'_>,
    level_dir: &Path,
    etapy_cd: &Container<'_>,
    anim_cd: &Container<'_>,
    palette: &pal::Palette,
    manifest: &mut Manifest,
) -> Result<usize, CookError> {
    let named = named_names(manifest);
    let mut found: Vec<Found<'_>> = Vec::new();
    if let Some(block) = etapy_cd.find(opts.level).and_then(|slot| etapy_cd.block(slot).ok()) {
        collect(etapy_cd, &block, None, &mut found);
    }
    // `ANIMACJE` keeps its art inside leaf blocks (`LEW.ZAR`, `PAJAK`,
    // `ANIBACK`, …) with a few records flat in the level block. Both are
    // walked and the leaf is remembered: record names repeat across
    // leaves — `PAJAK/0001.SEQ` and `NOSOROG/0001.SEQ` are different
    // pictures — and one name would overwrite the other.
    if let Some(block) = anim_cd.find(opts.level).and_then(|slot| anim_cd.block(slot).ok()) {
        let (flat, leaves): (Vec<Slot>, Vec<Slot>) = block.into_iter().partition(|slot| slot.id != 2);
        collect(anim_cd, &flat, None, &mut found);
        for leaf in leaves {
            let leaf_name = leaf.name.clone().unwrap_or_default();
            if let Ok(records) = anim_cd.block(&leaf) {
                collect(anim_cd, &records, Some(leaf_name), &mut found);
            }
        }
    }

    let pal = pal_rgb(palette);
    let mut baked = 0;
    for item in found {
        // The name a sheet for this record would carry: an `ETAPY`
        // picture by its stem, an `ANIMACJE` one by leaf and stem —
        // which is how the object pass names a placed class's art
        // (`KAMIEN` + `K1.SEQ` → `kamien_k1`) and how the lion's pass
        // names by the bare stem. Either standing means the picture is
        // already in the bundle.
        let stem = item.name.rsplit_once('.').map_or(item.name.as_str(), |(s, _)| s).to_ascii_lowercase();
        let sheet_name = match item.leaf.as_deref() {
            Some(leaf) if !leaf.is_empty() => {
                format!("{}_{}", leaf.to_ascii_lowercase().replace(['.', ' '], "_"), stem)
            }
            _ => stem.clone(),
        };
        if named.contains(&stem) || named.contains(&sheet_name) {
            continue;
        }
        if draw(opts, level_dir, &sheet_name, &item, &pal, manifest)?.is_some() {
            baked += 1;
        }
    }
    Ok(baked)
}

/// Every name the level's own passes already stand for, so this pass
/// adds only what they do not. A sheet's name is its record's stem,
/// except the belt's art, which `pipeline::bake_hud` names `hud_<stem>`,
/// and a layer's, named by its own stem.
fn named_names(manifest: &Manifest) -> BTreeSet<String> {
    let mut named: BTreeSet<String> = manifest.layers.iter().map(|layer| layer.name.clone()).collect();
    for sheet in &manifest.sheets {
        named.insert(sheet.name.clone());
        named.insert(sheet.name.strip_prefix("hud_").unwrap_or(&sheet.name).to_owned());
    }
    if let Some(title) = &manifest.title {
        named.insert(title.name.clone());
    }
    named
}

/// The picture records out of a list of slots.
fn collect<'a>(container: &'a Container<'a>, slots: &[Slot], leaf: Option<String>, out: &mut Vec<Found<'a>>) {
    for slot in slots {
        let Some(name) = slot.name.clone() else { continue };
        let Some((_, ext)) = name.split_once('.') else { continue };
        if !PICTURES.contains(&ext.to_ascii_lowercase().as_str()) {
            continue;
        }
        if let Ok(bytes) = payload(container, slot) {
            out.push(Found { leaf: leaf.clone(), name, bytes });
        }
    }
}

/// Draw one record, write its PNG and list its sheet. `None` when it is
/// not a picture this reader can draw — the record is there, it holds no
/// canvas, and the answer is the same as everywhere an art hole is met:
/// the picture is not invented.
fn draw(
    opts: &CookOptions<'_>,
    level_dir: &Path,
    sheet_name: &str,
    item: &Found<'_>,
    pal: &[[u8; 3]],
    manifest: &mut Manifest,
) -> Result<Option<()>, CookError> {
    let ext = item.name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let drawn = match ext.as_str() {
        "seq" => match seq::SeqBlob::parse(item.bytes) {
            Ok(blob) => pictures::seq_strip(&blob, &item.name, pal).map(Some),
            Err(e) => {
                log::debug!("{}: unclaimed {} is not a readable .SEQ ({e})", opts.level, item.name);
                Ok(None)
            }
        },
        "pcx" => match pcx::PcxImage::decode(item.bytes) {
            Ok(img) => {
                let own: Vec<[u8; 3]> = img.palette.as_chunks::<3>().0.to_vec();
                Ok(Some(pictures::whole(img.width, img.height, bake_rgba(&img.indices, None, &own))))
            }
            Err(e) => {
                log::debug!("{}: unclaimed {} is not a readable .PCX ({e})", opts.level, item.name);
                Ok(None)
            }
        },
        _ => match pcm::PcmLayer::decode(item.bytes) {
            Ok(layer) => Ok(Some(pictures::whole(
                layer.width,
                layer.height,
                bake_rgba(&layer.indices, Some(&layer.painted), pal),
            ))),
            Err(e) => {
                log::debug!("{}: unclaimed {} is not a readable .PCM ({e})", opts.level, item.name);
                Ok(None)
            }
        },
    }?;
    let pane: Option<Drawn> = drawn.filter(|p| p.w > 0 && p.h > 0 && !p.frames.is_empty());
    let Some(pane) = pane else {
        log::debug!("{}: unclaimed {} draws nothing", opts.level, item.name);
        return Ok(None);
    };
    let rel = format!("unclaimed/{sheet_name}.png");
    write_png(&level_dir.join(&rel), pane.w, pane.h, &pane.rgba)?;
    manifest.unclaimed.push(SpriteSheet {
        name: sheet_name.to_owned(),
        png: rel,
        size: SizeU32 { w: pane.w as u32, h: pane.h as u32 },
        frames: pane.frames,
    });
    Ok(Some(()))
}
