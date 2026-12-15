//! The belt and its digits: the canonical font and palette the HUD
//! bakes against, the belt art and paint, and the HUD bake itself.

use crate::cook::{CookError, decode_text, find_record, payload};
use crate::manifest::{FrameInk, Manifest, PointI32, SizeU32, SpriteFrame, SpriteSheet};
use ll_format::llrs::{Container, Slot};
use ll_format::{des, pal, seq};
use std::path::Path;

use super::CookOptions;
use super::locate::fmt_err;
use super::pixels::{canonical_palette, dominant_ink, format_rgb, pal_rgb, write_png};

/// Bake the level's authored HUD (`belka=` in the descriptor): parse
/// the belt layout, bake each named SEQ (records inside the level's
/// ETAPY block, CD first then HD) into a strip PNG, and record the
/// placements. A level without a belt simply gets no HUD.
/// The interface digits, and the ONE record each of them is drawn from:
/// `CYFRYD.SEQ` counts the lives, `CYFRY_M.SEQ` counts the fruit.
/// ENGINE LAW (2026-12-06, at ZARIA.02: "hud in zaria 1 have other font
/// of lives and coconut counter that zaria 2, zaria 2 should have like
/// zaria 1", and the answer to it, "every level, one rule"). A level's
/// `belka.des` names its digit strips by the name its own `ETAPY` block
/// carries, and those names carry no meaning: seven names spell the two
/// counters across twelve blocks (`CYFRYD` once at 130×29, `CYFRY_D` eight
/// times at 120×21, `LITT`/`LIT`/`LITM`/`LITMM` — "little" in Polish — in
/// four more), the same name holds different bytes in every block that
/// uses it (seven `CYFRY_M.SEQ` records, seven payloads), and one name is
/// not even drawn at one size: `LITM.SEQ` is an 80×11 strip in ZARIA.02's
/// and ENA.03's blocks and a 140×23 one in KADMAR.07's. The census is a
/// test, not a story: `tests/digit_font_census.rs`. One interface, one
/// font: the digits come from the reference block's records
/// (`CANONICAL_BELT_FONT`), wherever its art lives. The name the level's
/// belt line wrote is kept as the sheet's name — the level's layout and
/// the game's role-ask of it (docs/gameplay-mechanics.md §the belt) are
/// the level's own — and the record this stands in the place of is said
/// in the log by name and by block.
pub(super) const INTERFACE_DIGITS: [&str; 2] = ["CYFRYD.SEQ", "CYFRY_M.SEQ"];

/// The belt is authored on the original 320-px screen and `place()` in
/// `ll_game::present` already reads that screen's middle as the belt's
/// two ends — the parts left of it hug the left corner, the rest the
/// right. The same line is what says which counter a digit strip counts
/// (`digit_kind`).
pub(super) const BELT_HALF_X: i32 = 160;

/// Which counter a digit strip counts, and `None` for anything that is
/// not a digit strip. The FAMILY is the name: `CYFR*` (the big
/// spellings) and `LIT*` (the small ones, "little" in Polish) are the
/// interface's digits, and no other belt word is one — `ENERGIA`,
/// `TOOLS`, `IKOKO`, `CROWN`, a head, a crown are never reached. WHICH
/// counter is the PLACE, not the name: every belt this repository has
/// read stands the lives digits at the left end (x = 40..50) and the
/// fruit count at the right (x = 285..291), while the words for the same
/// counter differ again and again — KADMAR.07 spells its LIVES strip
/// `LITM` and its fruit strip `LITMM`, ZARIA.01 spells them `CYFRYD`
/// and `CYFRY_M`, and eight blocks spell the lives `CYFRY_D`.
pub(super) fn digit_kind(stem: &str, across: i32) -> Option<usize> {
    let stem = stem.to_ascii_lowercase();
    if !(stem.starts_with("cyfr") || stem.starts_with("lit")) {
        return None;
    }
    Some(usize::from(across >= BELT_HALF_X))
}

/// The one font the interface digits are drawn in — the block whose
/// spelling of them the whole game reads by. Named because the user
/// asked for the belt to look like ZARIA.01's; the name is the level's
/// own `belka.des` line for it (`10 energia.seq … cyfryd.seq …`).
pub(super) const CANONICAL_BELT_FONT: &str = "ZARIA.01";

/// The record a belt part is drawn from, asked in a block order: the
/// blocks named, in that order, then any block the container holds — its
/// own slot order, so the answer is the same on every run of the same
/// bytes. What comes back names the block it came from, because the
/// borrow is said out loud by that name. `None` is the honest hole: no
/// block holds it. Both callers are the interface, and the order is all
/// that differs between them (`digit_art`, `icon_art`).
pub(super) fn belt_record<'c>(
    tree: &'c Container<'_>,
    blocks: [&str; 2],
    name: &str,
) -> Option<(&'c Container<'c>, Slot, String)> {
    for block in blocks {
        let Some(top) = tree.find(block).filter(|slot| slot.id == 2) else { continue };
        if let Ok(Some(record)) = tree.block_find(top, name) {
            return Some((tree, record, top.name.clone().unwrap_or_else(|| block.to_string())));
        }
    }
    tree.record_block(name).ok().flatten().and_then(|(block, record)| Some((tree, record, block.name?)))
}

/// The interface digits: the reference block first, so one font is one
/// record in every bundle (what stays the level's own is its palette,
/// applied by the caller, and the sheet's name and place).
pub(super) fn digit_art<'c>(
    tree: &'c Container<'_>,
    level: &str,
    name: &str,
) -> Option<(&'c Container<'c>, Slot, String)> {
    belt_record(tree, [CANONICAL_BELT_FONT, level], name)
}

/// An interface icon — the coconut meter, the crown: the level's OWN
/// block first, so a level that carries its own variant of an icon keeps
/// drawing it, and only a hole is borrowed. Swapping the first two steps
/// of the digit order is a stated difference, not an accident: a font is
/// one record every level should be moved onto, while an icon's own
/// variant is that level's own part (the RAN.01 census answer 3,
/// docs/roadmap/v0.3-0.9.md). KADMAR.07's `IKOKO.SEQ` is a different
/// record from the one five blocks carry, and it answers itself.
pub(super) fn icon_art<'c>(
    tree: &'c Container<'_>,
    level: &str,
    name: &str,
) -> Option<(&'c Container<'c>, Slot, String)> {
    belt_record(tree, [level, CANONICAL_BELT_FONT], name)
}

/// The belt art of one part, and whether it was borrowed. The interface
/// digits come from the canonical record; every other part is its own
/// record's art, its level's own block answering first, as it always
/// has. A part that block does not carry is an interface the level cannot
/// draw for itself, and the game's one record answers it (`icon_art`).
/// Both ask the CD's `ETAPY` before the HD twin. `None` is the honest
/// hole: a part no block holds at all, which is said out loud and passed
/// over — what is left to it are the films and the cards the data does
/// not hold.
pub(super) fn belt_art<'a>(
    stem: &str,
    left: i32,
    etapy_cd: &'a Container<'_>,
    etapy_hd: &'a Container<'_>,
    level: &str,
) -> Option<(&'a Container<'a>, Slot, Option<String>)> {
    let own = format!("{stem}.seq");
    if let Some(kind) = digit_kind(stem, left) {
        for tree in [etapy_cd, etapy_hd] {
            if let Some((tree, record, from)) = digit_art(tree, level, INTERFACE_DIGITS[kind]) {
                return Some((tree, record, borrowed(from, level)));
            }
        }
    }
    for tree in [etapy_cd, etapy_hd] {
        if let Ok(record) = find_record(tree, level, &own) {
            return Some((tree, record, None));
        }
    }
    for tree in [etapy_cd, etapy_hd] {
        if let Some((tree, record, from)) = icon_art(tree, level, &own) {
            return Some((tree, record, borrowed(from, level)));
        }
    }
    None
}

/// A record that turned out to be the level's own is not a borrow and
/// says nothing about itself; one from another block is named by that
/// block in the log.
pub(super) fn borrowed(from: String, level: &str) -> Option<String> {
    (from != level).then_some(from)
}

/// The colour set a belt strip is baked with: the level's own palette, or
/// the reference block's where the level's own would bury the number.
///
/// ONE INTERFACE, ONE COLOUR — WHERE A LEVEL'S OWN WOULD BURRY IT (the
/// owner, 2026-12-14, at a picture of ENA.03's lives number: "number of
/// lifes on hud have wrong color should be whole red — that asset seems
/// bugged, use same as in ZARIA's"). The digits have been drawn from the
/// reference record since 2026-12-06 (`INTERFACE_DIGITS`, `digit_art`);
/// what stayed the level's own was its palette. Measured at ENA.03, that
/// palette puts its lives number at WCAG 1.19 against the water ENA.03's
/// own planes stand, 80% of that water under 1.5:1 and nothing further
/// than ΔE 18.4 — the number IS the water; at its real place on the
/// screen, 1.11:1 with every pixel of the box under 1.5:1. Asked the same
/// way, ZARIA.01's red sits ΔE 103 from its own green backdrop and reads,
/// which is why the question is measured on two axes and never on a level
/// name (`interface_colour`). When both axes say the ink is the picture,
/// the very same indices are coloured with the reference block's own
/// palette, and the record this stands in the place of — this level's
/// `paleta=` colours — is said by name. Nothing else moves: only a digit
/// strip is asked, the sheet keeps its name, frames, place and role rules,
/// and every other belt part keeps its own art in its own level's colours.
pub(super) fn belt_paint(
    opts: &CookOptions<'_>,
    stem: &str,
    left: i32,
    rendered: &[seq::RasterFrame],
    palette_rgb: &[[u8; 3]],
    backdrop: &crate::interface_colour::Backdrop,
    etapy_hd: &Container<'_>,
) -> Vec<[u8; 3]> {
    let Some(ink) = digit_kind(stem, left)
        .and_then(|_| dominant_ink(rendered, palette_rgb))
        .filter(|ink| !backdrop.separates(*ink))
    else {
        return palette_rgb.to_vec();
    };
    let Some(reference) = canonical_palette(opts, etapy_hd) else {
        log::warn!(
            "{}'s belt digits would stand {} on its own backdrop and {} carries no palette to take its place: \
             the level's own colours stand",
            opts.level,
            format_rgb(ink),
            CANONICAL_BELT_FONT
        );
        return palette_rgb.to_vec();
    };
    log::info!(
        "{}'s belt digits in its own palette measure WCAG {} and ΔE {} against the colour its own backdrop \
         stands most — the interface digits are one colour wherever a level's own would bury them, so {}'s \
         colours stand here and {}'s `paleta=` colours do not",
        opts.level,
        backdrop.worst_common_ratio(ink).map_or("no backdrop".to_string(), |ratio| format!("{ratio:.2}:1")),
        backdrop.worst_common_delta_e(ink).map_or("none".to_string(), |delta| format!("{delta:.0}")),
        CANONICAL_BELT_FONT,
        opts.level
    );
    pal_rgb(&reference)
}

#[allow(clippy::too_many_arguments)] // the level's own belt records, its palette, the backdrop census, and the manifest this pass writes
pub(super) fn bake_hud(
    opts: &CookOptions,
    level_dir: &Path,
    level_des: &des::LevelDes,
    etapy_cd: &Container,
    etapy_hd: &Container,
    palette: &pal::Palette,
    backdrop: &crate::interface_colour::Backdrop,
    manifest: &mut Manifest,
) -> Result<usize, CookError> {
    // `belka=none` is the authored word for "this level draws no belt":
    // JUNCTION, the hub between levels, writes exactly that, and the
    // same keyword already answers for the `animacje=`/`zwierzaki=`
    // cells in `placement_list_texts`. A name that is that keyword is
    // not a record to look for.
    let Some(belt_name) = level_des.get("belka").filter(|name| !name.eq_ignore_ascii_case("none")) else {
        return Ok(0);
    };
    let found = find_record(etapy_hd, opts.level, belt_name)
        .map(|pane| (etapy_hd, pane))
        .or_else(|_| find_record(etapy_cd, opts.level, belt_name).map(|pane| (etapy_cd, pane)))
        .map_err(|_| CookError::Format {
            what: belt_name.into(),
            message: "belt not found in either ETAPY tree".into(),
        })?;
    let text = decode_text(payload(found.0, &found.1)?);
    let belt = des::parse_hud(&text).map_err(fmt_err("belka"))?;
    // A belt that asks for something says so out loud: the switch is
    // the authored level's word for its interface, heard now and
    // answered by the work that owns it (no silent guessing).
    if !belt.switches.is_empty() {
        let said: Vec<String> = belt.switches.iter().map(|(key, value)| format!("{key}={value}")).collect();
        log::info!("{}'s belt carries authored switches: {said:?}", opts.level);
    }
    let palette_rgb = pal_rgb(palette);
    let mut baked = 0;
    for item in &belt.items {
        let stem = item.name.rsplit_once('.').map_or(item.name.as_str(), |(blue, _)| blue);
        // A belt part whose art no ETAPY tree carries is the CD's hole,
        // said out loud and passed over — the same law as a film or a
        // title card the data does not hold. What is NOT left to a hole
        // is the interface: a level's `belka.des` line spells its parts
        // in its own words and its block does not always carry them, and
        // the interface is the game's one interface, not a level's parts.
        // So the digits come from the reference block's records and an
        // icon the level's own block lacks comes from the block that
        // carries one (`belt_art`, `INTERFACE_DIGITS`, `icon_art`;
        // RAN.01 asked for both on 2026-12-06, its `belka1.des` laying
        // out six parts while its block carries three).
        let Some((tree, record, borrow)) = belt_art(stem, item.left, etapy_cd, etapy_hd, opts.level) else {
            log::warn!("{}'s belt names {} — no such art in either ETAPY tree", opts.level, item.name);
            continue;
        };
        if let Some(from) = borrow {
            // The borrow is said by name: what the level asked for, what
            // was taken instead, and whose block carries it.
            let law = if digit_kind(stem, item.left).is_some() {
                "the interface digits are one font"
            } else {
                "an interface icon is the game's one record, not a level's part"
            };
            log::info!(
                "{}'s belt names {} — {law}, taking {} from {}",
                opts.level,
                item.name,
                record.name.as_deref().unwrap_or(item.name.as_str()),
                from
            );
        }
        let blob = seq::SeqBlob::parse(payload(tree, &record)?)
            .map_err(|cause| CookError::Format { what: item.name.clone(), message: cause.to_string() })?;
        // Flat strip, one source canvas per frame: HUD art has no
        // foot anchor and no water ring — the game draws frame boxes
        // at the belt's positions verbatim.
        let rendered: Vec<_> = blob
            .frames()
            .iter()
            .map(|frame| blob.render(frame))
            .collect::<Result<_, _>>()
            .map_err(|cause| CookError::Format { what: item.name.clone(), message: cause.to_string() })?;
        let canvas_width: usize = rendered.iter().map(|pane| pane.width).sum();
        let height: usize = rendered.iter().map(|pane| pane.height).max().unwrap_or(0);
        let paint_rgb = belt_paint(opts, stem, item.left, &rendered, &palette_rgb, backdrop, etapy_hd);
        let mut rgba = vec![0u8; canvas_width * height * 4];
        let mut frames = Vec::with_capacity(rendered.len());
        let mut column_offset = 0usize;
        for pane in &rendered {
            for row in 0..pane.height {
                for column in 0..pane.width {
                    let src = row * pane.width + column;
                    if pane.mask[src] == 0 {
                        continue;
                    }
                    let [red, green, blue] = paint_rgb[pane.indices[src] as usize];
                    let dst = (row * canvas_width + column_offset + column) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&[red, green, blue, 255]);
                }
            }
            frames.push(SpriteFrame {
                left: column_offset as u32,
                top: 0,
                width: pane.width as u32,
                height: pane.height as u32,
                ink: ink_box(&pane.mask, pane.width, pane.height),
                anchor: PointI32 { left: 0, top: 0 },
                source_anchor: PointI32 { left: 0, top: 0 },
                water_line: None,
            });
            column_offset += pane.width;
        }
        let rel = format!("hud/{stem}.png");
        write_png(&level_dir.join(&rel), canvas_width, height, &rgba)?;
        let sheet_name = format!("hud_{stem}");
        manifest.sheets.push(SpriteSheet {
            name: sheet_name.clone(),
            png: rel,
            size: SizeU32 { width: canvas_width as u32, height: height as u32 },
            frames,
        });
        manifest.hud.push(crate::manifest::HudItem { sheet: sheet_name, left: item.left, top: item.top });
        baked += 1;
    }
    Ok(baked)
}

/// Render one SEQ blob into a horizontal strip PNG (one full source canvas
/// per frame, so anchor and mirror math stay exact). Art is looked up in
/// the CD tree first, then the HD tree.
/// The box of pixels a baked frame paints, walked off its own mask —
/// `None` when the frame paints nothing at all, which is the honest
/// answer for an element that declares a canvas and carries no shape
/// (`LINA.SEQ`, `FAKE.SEQ`: their geometry is real and nothing else may
/// claim a smaller one). This is the only place the difference between a
/// cell and an art is known: the mask is in the bake's hand and never
/// reaches the game, which reads PNGs. The `.SEQ` records that carry
/// their art inside a bigger element canvas — RAN.01's four `GPTAK_RA`
/// sheets are 200×151 and 252×151 canvases with a 45×30 and a 64×33
/// bird in them — are what this answers for; every frame baked tight
/// answers its own cell, and the engine reading of this field changes
/// nothing for them.
pub(super) fn ink_box(mask: &[u8], width: usize, height: usize) -> Option<FrameInk> {
    let (mut left, mut top) = (width, height);
    let (mut right, mut bottom) = (0usize, 0usize);
    for row in 0..height {
        for column in 0..width {
            if mask[row * width + column] == 0 {
                continue;
            }
            left = left.min(column);
            top = top.min(row);
            right = right.max(column + 1);
            bottom = bottom.max(row + 1);
        }
    }
    (right > left && bottom > top).then(|| FrameInk {
        left: left as u32,
        top: top as u32,
        width: (right - left) as u32,
        height: (bottom - top) as u32,
    })
}
