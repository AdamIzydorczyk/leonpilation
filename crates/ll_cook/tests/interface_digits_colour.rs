#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The colour half of "the interface digits are one font" — one font AND one
//! colour wherever a level's own palette would bury its number
//! (`ll_cook::interface_colour`, docs/gameplay-mechanics.md §the belt). Like
//! `digit_font_census.rs` this is a census of what the shipped inputs answer,
//! asked end to end: it cooks the four accepted levels and compares the belt
//! parts they get. The inputs are `common`'s one order (§Input roots in
//! docs/testing-and-harness.md); the suite skips, with the reason, when the CD's
//! containers cannot be read.

mod common;

use common::{carried, data_root, reference_root};
use std::path::{Path, PathBuf};

/// One level, cooked into this test's own directory. `None` only when the CD's
/// containers are nowhere to be read — the suite's one honest skip.
fn cook(level: &str, out: &Path) -> Option<PathBuf> {
    let data = data_root()?;
    let originals = carried("data/original");
    ll_cook::pipeline::run(&ll_cook::pipeline::CookOptions {
        data: &data,
        originals: &originals,
        reference: &reference_root(),
        out,
        level,
        laws: &ll_cook::bake_laws::BakeLaws::load(&carried("config/bake_laws.ron")).expect("the law file loads"),
    })
    .unwrap_or_else(|cause| panic!("{level} cooks: {cause}"));
    Some(out.join(level.to_lowercase().replace('.', "-")))
}

fn bytes(bundle: &Path, part: &str) -> Vec<u8> {
    std::fs::read(bundle.join(part)).unwrap_or_else(|_| panic!("{part} is a belt part of a bundle that just cooked"))
}

/// ONE INTERFACE, ONE COLOUR WHERE A LEVEL'S OWN WOULD BURRY IT. ENA.03's
/// records give its belt the reference block's digit art in ENA.03's own
/// palette — measured at the water its own planes stand, WCAG 1.19 with 80% of
/// it under 1.5:1 and nothing further than ΔE 18.4 (and 1.02/ΔE 4 for its other
/// counter): the number IS the water, which is the picture the owner sent on
/// 2026-12-14 ("number of lifes on hud have wrong color should be whole red —
/// that asset seems bugged, use same as in ZARIA's"). So its two digit strips
/// come out byte-identical to ZARIA.01's — one font and one colour, the shape
/// already was — and every other part of its belt stays exactly as its own
/// records have it.
///
/// AND NOTHING ELSE IS REACHED, measured the same way. RAN.01's lives digits
/// stand at WCAG 10.34 / ΔE 79.4 against RAN.01's own backdrop and ZARIA.02's at
/// 2.86 / ΔE 103.4: numbers that read keep the colours their own level gave
/// them, byte for byte, and ZARIA.01 — the reference, at ΔE 103 from its own
/// green — is not touched at all. Cross-checked against the game's own window on
/// 2026-12-15: at the digits' real place, every one of their 160 pixels matching
/// their strip, 86% of the box behind ENA.03's number is under 1.5:1 to it.
#[test]
fn the_digits_a_levels_own_palette_would_bury_are_drawn_in_the_reference_colours() {
    let out = std::env::temp_dir().join("leo-interface-digits-colour");
    let Some(ena03) = cook("ENA.03", &out) else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let zaria01 = cook("ZARIA.01", &out).expect("ZARIA.01 cooks");
    let ran01 = cook("RAN.01", &out).expect("RAN.01 cooks");
    let zaria02 = cook("ZARIA.02", &out).expect("ZARIA.02 cooks");

    // ENA.03: both counters, the reference record AND the reference colours.
    for (mine, canonical) in [("hud/cyfry_d.png", "hud/cyfryd.png"), ("hud/litm.png", "hud/cyfry_m.png")] {
        assert_eq!(
            bytes(&ena03, mine),
            bytes(&zaria01, canonical),
            "ENA.03's {mine} is ZARIA.01's {canonical}, pixel for pixel — one font and one colour"
        );
    }
    // …and nothing else about its belt: the head, the bowl, the tool slot and
    // the panel are the level's own parts, and this law reaches no one else.
    for part in ["hud/energia.png", "hud/ikoko.png", "hud/tools.png"] {
        assert_eq!(
            bytes(&ena03, part),
            bytes(&common::carried("assets_cooked/ena-03"), part),
            "ENA.03's {part} is unchanged: the readability ask is the digits, not the belt"
        );
    }

    // The three other accepted bundles, byte for byte what this repository
    // already carries: their numbers separate from their own backdrops, so the
    // rule never speaks.
    for (slug, bundle) in [("zaria-01", &zaria01), ("ran-01", &ran01), ("zaria-02", &zaria02)] {
        let carried_bundle = common::carried(&format!("assets_cooked/{slug}"));
        for entry in std::fs::read_dir(bundle.join("hud")).expect("a cooked bundle has its belt") {
            let path = entry.expect("a belt entry").path();
            let name = format!("hud/{}", path.file_name().expect("a named belt part").to_string_lossy());
            assert_eq!(
                bytes(bundle, &name),
                bytes(&carried_bundle, &name),
                "{slug}'s {name} is unchanged — its own palette leaves its numbers readable"
            );
        }
    }
}
