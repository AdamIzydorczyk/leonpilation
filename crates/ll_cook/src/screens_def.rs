//! The screens the block's own `.MNU` records define — the last kind of
//! record the cook did not read.
//!
//! Measured record by record on 2026-12-03: 66 `.MNU` records live in
//! the two HD containers (`docs/provenance.md` §The `.MNU` records) —
//! six in `ANIMACJE/MENU` (`GLOWNE` the map, `OPCJE` the option form,
//! `RESETPL`/`POTW`/`KONTYN` the asks, `KALIBRUJ` the calibration),
//! four or five per level block of `ETAPY` and `ANIMACJE` (`PAUZA`,
//! `DOMENU`, `POMOC1…3`), and seven in `ETAPY/CHEATS`, one per
//! portrait. They name no pixels: they describe a whole screen — the
//! plate behind it, the pictures on it and where they stand, and which
//! key answers which. That makes them the one class of record a bundle
//! cannot bake into a PNG; what a bundle can do is carry them, line for
//! line, which is what this pass does. `ll_format::mnu` is the reader;
//! nothing here interprets a kind beyond copying it.
//!
//! A level's own screens come from the HD twins, because that is the
//! only place the records exist: the CD's `ANIMACJE` and `ETAPY` carry
//! no `.MNU` at all (measured the same day across both shipped
//! containers). So a level cooked without an HD tree carries none, and
//! says so once at `warn` like every input that is not there.

use crate::cook::{CookError, payload};
use crate::manifest::{Manifest, ScreenDef, ScreenEntry};
use ll_format::{llrs::Container, mnu};

/// Copy every `.MNU` record of `block` into the manifest, in the
/// container's own order; `from` and `of` say whose block it is, for
/// the words said when a record does not parse. The screen's name is
/// the record's stem, lower-cased like every other name in a bundle.
/// A record that will not parse is a `warn` and no rows — the same
/// answer an undecodable picture gets; the rest of the block still
/// stands.
pub(crate) fn bake(
    container: &Container<'_>,
    block: &str,
    from: &str,
    of: &str,
    manifest: &mut Manifest,
) -> Result<usize, CookError> {
    let Some(slots) = container.find(block).and_then(|slot| container.block(slot).ok()) else {
        return Ok(0);
    };
    // `ANIMACJE` keeps its records inside leaf blocks as well as flat
    // in the level block (`unplaced` walks the same shape); an `.MNU`
    // is looked for in both. `ETAPY` keeps none — one walk finds all.
    let (flat, leaves): (Vec<_>, Vec<_>) = slots.into_iter().partition(|slot| slot.id != 2);
    let mut groups = vec![flat];
    for leaf in leaves {
        if let Ok(records) = container.block(&leaf) {
            groups.push(records);
        }
    }
    let mut baked = 0;
    for slots in groups {
        for slot in slots.iter().filter(|slot| slot.id != 0) {
            let Some(record) = slot.name.clone() else { continue };
            if record.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() != Some("mnu") {
                continue;
            }
            let name = record.rsplit_once('.').map_or(record.as_str(), |(name_stem, _)| name_stem).to_ascii_lowercase();
            if manifest.screens.iter().any(|screen| screen.name == name) {
                // The same screen in the second container: one copy, said
                // once. (Measured 2026-12-03: no `.MNU` name appears in
                // both of an install's containers, so today this is a law
                // with no case — and the law is why it stays.)
                log::debug!("{from}/{of}/{record}: {name} is already carried");
                continue;
            }
            let text = crate::cook::decode_text(payload(container, slot)?);
            let screen = match mnu::parse(&text) {
                Ok(screen) => screen,
                Err(cause) => {
                    log::warn!("{from}/{of}/{record}: not a screen this reader can parse ({cause})");
                    continue;
                }
            };
            manifest.screens.push(ScreenDef {
                name,
                entries: screen
                    .entries
                    .iter()
                    .map(|entry| ScreenEntry {
                        kind: entry.kind.clone(),
                        value: entry.value.clone(),
                        left: entry.left,
                        top: entry.top,
                        file: entry.file.clone(),
                        arg: entry.arg,
                    })
                    .collect(),
            });
            baked += 1;
        }
    }
    Ok(baked)
}
