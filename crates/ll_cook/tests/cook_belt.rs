#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The interface the cook assembles: one digit font across
//! levels, the parts a level's block does not carry borrowed, and
//! the interface art a level's own block repeats. A subject group
//! of the end-to-end cook (the split `cook_e2e.rs`'s size asked
//! for, 2026-12-16, docs/JOURNAL.md); the inputs' rule and the
//! cook harness are `common`'s.

mod common;

use common::cook_runs::cooked;

/// ONE INTERFACE, ONE FONT, end to end: ZARIA.02's belt line writes the
/// small spellings — `litt.seq`, `litm.seq` — and its bundle now carries
/// the SAME digit sheets ZARIA.01's does, byte for byte, because the digits
/// are one interface and one font (`pipeline::INTERFACE_DIGITS`) and these
/// two levels share a palette; where a level's palette differs its sheet is
/// the reference's geometry in its own colours, which is what
/// `every_belt_draws_the_one_digit_font` pins. What stays ZARIA.02's own is
/// everything the level authored: where each part stands, which parts it has
/// at all (its `crown.seq`), and the name each sheet is asked by. (The
/// user, 2026-12-06: "hud in zaria 1 have other font of lives and coconut
/// counter that zaria 2, zaria 2 should have like zaria 1".)
#[test]
fn zaria_02_belt_digits_are_zaria_01s_picture_and_keeps_its_own_layout() {
    let Some((z1, dir1)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let Some((z2, dir2)) = cooked("ZARIA.02") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    for (small, canonical) in [("hud_litt", "hud_cyfryd"), ("hud_litm", "hud_cyfry_m")] {
        let mine =
            z2.sheets.iter().find(|sheet| sheet.name == small).expect("ZARIA.02's belt names its digits `litt`/`litm`");
        let reference =
            z1.sheets.iter().find(|sheet| sheet.name == canonical).expect("ZARIA.01 carries the canonical digits");
        let (reference_png, mine_png) = (dir1.join(&reference.png), dir2.join(&mine.png));
        assert_eq!(
            std::fs::read(&reference_png).expect("the reference sheet is in the bundle"),
            std::fs::read(&mine_png).expect("the level's digit sheet is in the bundle"),
            "{small} draws {canonical}'s glyphs, not the small strip its own block carries"
        );
        assert_eq!(mine.frames, reference.frames, "and the glyph boxes are the reference's, row for row");
    }
    // The level's own layout, untouched: every part stands where its
    // `belka.des` line put it, and the parts only it names are still its own.
    let at = |manifest: &ll_cook::manifest::Manifest, sheet: &str| {
        manifest.hud.iter().find(|item| item.sheet == sheet).map(|item| (item.left, item.top))
    };
    for (sheet, want) in
        [("hud_energia", (3, 165)), ("hud_litt", (40, 175)), ("hud_litm", (291, 169)), ("hud_crown", (85, 55))]
    {
        assert_eq!(at(&z2, sheet), Some(want), "ZARIA.02's belt still lays {sheet} at its own place");
    }
    assert!(at(&z1, "hud_crown").is_none(), "the crown is ZARIA.02's own belt line, not a borrowed part");
    for sheet in ["hud_energia", "hud_ikoko"] {
        assert_eq!(
            std::fs::read(dir1.join(format!("hud/{}.png", sheet.trim_start_matches("hud_")))).ok(),
            std::fs::read(dir2.join(format!("hud/{}.png", sheet.trim_start_matches("hud_")))).ok(),
            "{sheet} is the records' own shared art — the digit law changes nothing that is not a digit"
        );
    }
    assert_ne!(
        std::fs::read(dir1.join("hud/tools.png")).unwrap(),
        std::fs::read(dir2.join("hud/tools.png")).unwrap(),
        "`tools.png` is each level's own belt art and stays so: the third slot is the level's"
    );
}

/// ONE INTERFACE, ONE FONT, over the belts the records carry. Each of
/// these levels spells its digits with its own word — `cyfryd`/`cyfry_m`
/// (ZARIA.01), `litt`/`litm` (ZARIA.02), `cyfry-d`/`litm` (ENA.03),
/// `litm`/`litmm` (KADMAR.07, whose LIVES strip is the word another level
/// uses for its fruit), `lit`/`litm` (RAN.01), `cyfry_d`/`cyfry_m`
/// (KADMAR2, TUNGA.11) — and the records are not even one picture per
/// name: the CD carries two renderings of `CYFRY_M.SEQ`, ZARIA.01's and
/// another seven blocks'. Every one of those sheets is now the reference
/// block's record, glyph box for glyph box, standing where the level
/// authored it; nothing else in the bundle moves
/// (`ll_cook::pipeline::{INTERFACE_DIGITS, digit_kind, CANONICAL_BELT_FONT}`).
/// The PIXELS stay the level's own, and that is a different law: every
/// sheet is baked through the level's own palette, so ENA.03 draws
/// ZARIA.01's shapes in ENA.03's colours. The pin is the geometry — the
/// sheet size and its ten glyph boxes — which is what a font is. The
/// byte-for-byte case, where two levels' palettes agree, is
/// `zaria_02_belt_digits_are_zaria_01s_picture_and_keeps_its_own_layout`.
#[test]
fn every_belt_draws_the_one_digit_font() {
    let skip = || eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
    let Some((z1, _dir1)) = cooked("ZARIA.01") else {
        skip();
        return;
    };
    let lives = z1.sheets.iter().find(|sheet| sheet.name == "hud_cyfryd").expect("ZARIA.01 carries the lives digits");
    let fruit = z1.sheets.iter().find(|sheet| sheet.name == "hud_cyfry_m").expect("ZARIA.01 carries the fruit digits");
    for level in ["ZARIA.02", "ENA.03", "KADMAR.07", "RAN.01", "KADMAR2", "TUNGA.11"] {
        let Some((manifest, _dir)) = cooked(level) else {
            skip();
            return;
        };
        let mut digits = 0;
        for item in &manifest.hud {
            // The cook's own rule, read here from the shipped manifest:
            // the digit FAMILY by name, the COUNTER by the belt half the
            // part stands in (`pipeline::digit_kind`, `BELT_HALF_X`).
            let stem = item.sheet.trim_start_matches("hud_");
            if !(stem.starts_with("cyfr") || stem.starts_with("lit")) {
                continue;
            }
            digits += 1;
            let want = if item.left >= 160 { fruit } else { lives };
            let mine = manifest
                .sheets
                .iter()
                .find(|sheet| sheet.name == item.sheet)
                .expect("the part names a sheet the bundle carries");
            assert_eq!(mine.size, want.size, "{level}'s {stem} at x={} is the reference sheet", item.left);
            assert_eq!(mine.frames, want.frames, "and its glyph boxes are the reference's, row for row");
        }
        assert!(digits >= 1, "{level}'s belt names its digits and this test would prove nothing");
    }
}

/// A belt names its interface parts one by one, and the CD is not whole:
/// RAN.01's `belka1.des` lays out six parts while its `ETAPY` block
/// carries three of them — `LITM.SEQ`, `IKOKO.SEQ` and `CROWN.SEQ` are in
/// other levels' blocks, never in its own. Before 2026-12-03 that hole
/// ended the cook with an error, and RAN.01 could not be cooked at all;
/// from 2026-12-03 it was said at `warn` and passed over, as a film the
/// data does not hold still is. Neither answer stands for the interface:
/// a belt's parts are the game's one interface, so a level that cannot
/// carry one of them is answered by the block that does — the digits by
/// the one font (`pipeline::INTERFACE_DIGITS`,
/// `every_belt_draws_the_one_digit_font`) and the two icons on the same
/// shape with the level's own record asked FIRST, so a borrow only ever
/// fills a hole (`pipeline::icon_art`; the RAN.01 census answer 3,
/// docs/roadmap/v0.3-0.9.md).
///
/// Which record is which is in the bytes, measured over `data/ETAPY` on
/// 2026-12-06 and read back here as geometry: `IKOKO.SEQ` is ONE record
/// five blocks carry byte for byte (ZARIA.01, ZARIA.02, ENA.03, KADMAR2,
/// TUNGA.11 — 0x159, drawn 28×31) and a DIFFERENT one in KADMAR.07
/// (0x181, drawn 28×30), which is why its own block still answers it;
/// `CROWN.SEQ` is three different records (ZARIA.02 292×90, ENA2 292×91,
/// KARA.07 296×93), so the container's own slot order decides which one
/// answers a level that carries none, and ENA2 stands first in that order
/// (`pipeline::belt_record`). RAN.01's own crown art (`KORONA.SEQ`,
/// 296×93) keeps its own slot: the belt line places the two crowns at two
/// places under two words, and no record is drawn at an unauthored place.
#[test]
fn the_belt_borrows_the_interface_parts_a_levels_block_does_not_carry() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let mut held: Vec<&str> = manifest.hud.iter().map(|item| item.sheet.as_str()).collect();
    held.sort_unstable();
    assert_eq!(
        held,
        ["hud_crown", "hud_gotowe", "hud_ikoko", "hud_korona", "hud_lit", "hud_litm"],
        "all six authored parts answer: three are RAN.01's own, the digits are one font, and the two icons are borrowed"
    );
    assert!(
        manifest.hud.iter().all(|item| manifest.sheets.iter().any(|sheet| sheet.name == item.sheet)),
        "every part of a shipped belt names a sheet the bundle carries"
    );
    assert!(
        !manifest.objects.is_empty(),
        "and the level it frames is still placed: {} objects",
        manifest.objects.len()
    );

    let borrows = belt_geometry("RAN.01");
    // One record, one icon: what RAN.01 borrows is what the blocks that
    // carry the record draw, and KADMAR.07's variant stays its own.
    assert_eq!(
        borrows["hud_ikoko"],
        belt_geometry("ZARIA.01")["hud_ikoko"],
        "RAN.01's coconut icon is the one record, not a drawing of it"
    );
    assert_ne!(
        belt_geometry("KADMAR.07")["hud_ikoko"],
        belt_geometry("ZARIA.01")["hud_ikoko"],
        "KADMAR.07's IKOKO.SEQ is a different record and its own block answers it first"
    );
    // And where no two blocks agree, the container's order is the answer.
    assert_eq!(
        borrows["hud_crown"],
        belt_geometry("ENA2")["hud_crown"],
        "ENA2 stands first in the container's order, so its CROWN.SEQ answers the hole"
    );
    assert_ne!(
        borrows["hud_crown"],
        belt_geometry("ZARIA.02")["hud_crown"],
        "which is not ZARIA.02's record: three blocks, three crowns"
    );
    assert_ne!(
        borrows["hud_crown"], borrows["hud_korona"],
        "the level's own crown keeps its own slot; the borrow fills the other"
    );
}

/// The belt geometry a bundle draws — sheet name to size. A sheet's
/// colours are the level's own palette and its geometry is the record's,
/// which is what says which record a borrowed part was drawn from.
fn belt_geometry(level: &str) -> std::collections::BTreeMap<String, (u32, u32)> {
    let (bundle, _dir) = cooked(level).expect("the CD carries this level");
    bundle
        .sheets
        .iter()
        .filter(|part| part.name.starts_with("hud_"))
        .map(|part| (part.name.clone(), (part.size.width, part.size.height)))
        .collect()
}

/// Every level's own block carries the game's interface art — `PAUZA` (the
/// pause word, thirty frames of it), `TAK`/`NIE`, `POWROT`, `NEXT`/`PREV`,
/// `MOUSE`, the `POMOC##` help words, the `ANIM0x` frames and the
/// `BACK.PCX` island — and no descriptor, script or placement list ever
/// asks for one of them by name. The original keeps a copy inside every
/// level rather than in a shared archive, so a level's bundle carries its
/// own. The user asked for exactly this on 2026-12-03 ("cook EVERY asset
/// in game, used and non used"); the level's own `.MNU` records then
/// claimed the lot, so the split says where each picture stands (asked
/// 2026-12-03: "unclaimed now seems be misleading name for dir"): the
/// screen-named art under `screens/`, and `unclaimed` holds only the
/// art NO record names. What the pass owes is pinned here: the art is
/// carried, the art a record DOES reach by is never doubled under a
/// second name, and every picture a manifest names decodes at the size
/// it states.
#[test]
fn the_level_carries_the_interface_art_its_own_block_repeats() {
    let Some((manifest, dir)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let screen_named: std::collections::BTreeSet<&str> =
        manifest.screens_art.iter().map(|sheet| sheet.name.as_str()).collect();
    for asked in ["pauza", "tak", "nie", "powrot", "next", "prev", "mouse", "back", "anim00", "pomoc00"] {
        assert!(
            screen_named.contains(asked),
            "the level's screens name {asked}, so the bundle carries it under screens_art"
        );
        assert!(
            manifest.unclaimed.iter().all(|sheet| sheet.name != asked),
            "{asked} is claimed by the screens — it stands in screens/, not in unclaimed/"
        );
    }
    let named: std::collections::BTreeSet<&str> = manifest
        .sheets
        .iter()
        .map(|sheet| sheet.name.as_str())
        .chain(manifest.layers.iter().map(|layer| layer.name.as_str()))
        .collect();
    for sheet in manifest.screens_art.iter().chain(&manifest.unclaimed) {
        assert!(!named.contains(sheet.name.as_str()), "{} stands once in the bundle, not twice", sheet.name);
        let img = image::open(dir.join(&sheet.png))
            .unwrap_or_else(|cause| panic!("{}: the sheet the manifest names decodes: {cause}", sheet.name));
        assert_eq!(
            (img.width(), img.height()),
            (sheet.size.width, sheet.size.height),
            "{}: the size the manifest states is the picture's size",
            sheet.name
        );
    }
}
