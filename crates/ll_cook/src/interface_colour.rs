//! Can this level's own interface ink be SEEN on this level's own backdrop?
//!
//! The interface digits are one font, and since 2026-12-15 they are one colour
//! wherever a level's own palette would bury them (docs/gameplay-mechanics.md
//! §the belt): the owner's word was *"number of lifes on hud have wrong color
//! should be whole red — that asset seems bugged, use same as in ZARIA's"*, and
//! the record it overrides is the level's own `paleta=` colour set applied to the
//! borrowed `CYFRYD.SEQ`/`CYFRY_M.SEQ` art. The ask is not taste and not a level
//! name: it is whether the number separates from the picture it stands on, which
//! is measurable at the cook, because the cook has just baked the very pictures
//! that stand behind the interface.
//!
//! THE MEASURE. `Backdrop` keeps a histogram of every colour the level's own
//! `tlo=` planes actually stand — counted per painted pixel, in whichever
//! palette that layer was baked with (a PCM layer answers with the level's own,
//! a PCX layer carries its own), from `bake_layers` as the pictures are written.
//! `Backdrop::separates` compares one ink colour with that histogram on two axes:
//!
//! * **luminance**, WCAG 2.1's relative-luminance ratio — the ratio a reader of
//!   text uses, and the reason a dark number on dark water disappears; and
//! * **perceptual distance**, CIE76 ΔE in CIE Lab — the reason a *saturated*
//!   number on a dark backdrop of similar luminance still reads: ZARIA.01's red
//!   digits sit at a WCAG median of 2.92 against ZARIA.01's own green backdrop,
//!   which a luminance test alone would call a failure, and at ΔE 103, which is
//!   a hard edge anyone can read.
//!
//! A strip is buried, and takes the reference record's colours, when BOTH axes
//! say the ink is indistinguishable from what this level stands behind it: most
//! of the backdrop is within a hair of the ink's luminance, AND the typical
//! distance to it is below what an eye reads as an edge. The bars are stated as
//! numbers below, with the measurements that set them — and THEY ARE OURS, not
//! the record's: no `.DES`, `.SEQ` or `.PAL` in the shipped archive carries a
//! contrast, a readable flag or an interface palette of its own, and the game
//! states nothing about legibility. What the records carry is the palette; this
//! file says when the palette is overridden, and the census that shows what each
//! level's answer was is at docs/asset-pipeline.md §The interface digits are one
//! colour, where a level's own would bury them. Nothing here is asked per level.

use std::collections::BTreeMap;

/// Half the level's own backdrop within this WCAG ratio of the ink…
const FLAT_LUMINANCE_RATIO: f64 = 1.5;

/// …over this share of its painted area, counted by pixel.
const FLAT_AREA_SHARE: f64 = 0.5;

/// …and no further than this CIE76 ΔE from it, typically. ΔE 25 is a wide,
/// unmistakable difference between two colours; below it, at the 13×29 px size
/// these glyphs are drawn at, the number and the picture are one colour.
const NO_EDGE_DELTA_E: f64 = 25.0;

/// The colours a level's own backdrop stands, weighted by the area it stands
/// them. Built while the level's `tlo=` layers are baked (`pipeline::bake_layers`
/// — the same pass that writes them), asked while its belt is baked.
#[derive(Default, Debug, Clone)]
pub(crate) struct Backdrop {
    painted: BTreeMap<[u8; 3], u64>,
    total: u64,
}

impl Backdrop {
    /// Count what one baked layer stands: every pixel it paints, in whichever
    /// palette it was baked with — a PCM layer answers with the level's own, a
    /// PCX layer carries its own. Called from the same pass that writes the
    /// layer's picture (`pipeline::bake_layers`), so what is counted is exactly
    /// the picture the game will stand behind the interface.
    pub(crate) fn paint_rgba(&mut self, rgba: &[u8]) {
        for pixel in rgba.as_chunks::<4>().0 {
            if pixel[3] == 0 {
                continue;
            }
            *self.painted.entry([pixel[0], pixel[1], pixel[2]]).or_insert(0) += 1;
            self.total += 1;
        }
    }

    /// Does this ink colour separate from this backdrop? False is the honest
    /// word for a number that cannot be read: both axes have to say the ink is
    /// the same thing as the picture behind it. An empty backdrop separates
    /// from nothing and asks nothing — a level with no `tlo=` art to stand
    /// behind its belt keeps the colours its own records give it.
    pub(crate) fn separates(&self, ink: [u8; 3]) -> bool {
        if self.total == 0 || self.painted.is_empty() {
            return true;
        }
        let flat = self.share_below(ink, |a, b| luminance_ratio(a, b) < FLAT_LUMINANCE_RATIO);
        flat < FLAT_AREA_SHARE || self.median(ink, delta_e) >= NO_EDGE_DELTA_E
    }

    /// The typical value of a measure across this backdrop, weighted by the area
    /// it is stood at: the median, not the mean, because a backdrop is a few
    /// large fields and a long tail of dither.
    fn median(&self, ink: [u8; 3], measure: impl Fn([u8; 3], [u8; 3]) -> f64) -> f64 {
        let mut values: Vec<(f64, u64)> =
            self.painted.iter().map(|(colour, count)| (measure(ink, *colour), *count)).collect();
        values.sort_by(|a, b| a.0.total_cmp(&b.0));
        let half = self.total.div_ceil(2);
        let mut walked = 0u64;
        for &(value, count) in &values {
            walked += count;
            if walked >= half {
                return value;
            }
        }
        values.last().map_or(0.0, |(value, _)| *value)
    }

    /// The share of the backdrop's painted pixels a predicate holds for.
    fn share_below(&self, ink: [u8; 3], holds: impl Fn([u8; 3], [u8; 3]) -> bool) -> f64 {
        let under: u64 = self.painted.iter().filter(|(colour, _)| holds(ink, **colour)).map(|(_, count)| *count).sum();
        under as f64 / self.total as f64
    }

    /// The WCAG 2.1 ratio between this ink and the most common colour the level's
    /// own backdrop stands — the number the cook's own `info` line prints, and
    /// the reading the accepted bundles are pinned at (`crates/ll_cook/tests/
    /// interface_digits_colour.rs`, docs/asset-pipeline.md §The interface digits
    /// are one colour, where a level's own would bury them).
    pub(crate) fn worst_common_ratio(&self, ink: [u8; 3]) -> Option<f64> {
        self.painted.iter().max_by_key(|(_, count)| **count).map(|(colour, _)| luminance_ratio(ink, *colour))
    }

    /// The CIE76 ΔE to that same colour.
    pub(crate) fn worst_common_delta_e(&self, ink: [u8; 3]) -> Option<f64> {
        self.painted.iter().max_by_key(|(_, count)| **count).map(|(colour, _)| delta_e(ink, *colour))
    }
}

/// WCAG 2.1 relative luminance of an sRGB colour.
fn relative_luminance(rgb: [u8; 3]) -> f64 {
    let channel = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.039_28 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

/// WCAG 2.1's contrast ratio: what one text standard says about two colours.
fn luminance_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (one, two) = (relative_luminance(a), relative_luminance(b));
    let (high, low) = if one > two { (one, two) } else { (two, one) };
    (high + 0.05) / (low + 0.05)
}

/// sRGB → CIE Lab (D65). The intermediate values are the plain sRGB ones the
/// original game's art was authored in; no colour management of ours is claimed
/// beyond making the distance between two colours agree with an eye.
fn to_lab(rgb: [u8; 3]) -> [f64; 3] {
    let channel = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.040_45 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (channel(rgb[0]), channel(rgb[1]), channel(rgb[2]));
    let to = |row: [f64; 3], white: f64| (row[0] * r + row[1] * g + row[2] * b) / white;
    let (x, y, z) = (
        to([0.4124, 0.3576, 0.1805], 0.950_47),
        to([0.2126, 0.7152, 0.0722], 1.0),
        to([0.0193, 0.1192, 0.9505], 1.088_83),
    );
    let f = |t: f64| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIE76 colour distance: the straight line between two colours in Lab.
fn delta_e(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (one, two) = (to_lab(a), to_lab(b));
    ((one[0] - two[0]).powi(2) + (one[1] - two[1]).powi(2) + (one[2] - two[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn backdrop(painted: &[([u8; 3], u64)]) -> Backdrop {
        let mut out = Backdrop::default();
        for (colour, count) in painted {
            let mut rgba = Vec::new();
            for _ in 0..*count {
                rgba.extend_from_slice(&[colour[0], colour[1], colour[2], 255]);
            }
            out.paint_rgba(&rgba);
        }
        out
    }

    /// A NUMBER THAT IS THE WATER. ENA.03's lives digits, in ENA.03's own
    /// palette, against the colours ENA.03's own planes stand: the two measures
    /// agree, and they are the numbers the owner's picture shows. The live game
    /// was asked the same question at its own window on 2026-12-15, the number
    /// found at its real place with every one of its 160 px matching the strip's
    /// own colours: at the wall's place, 1.11:1 median and 100% of the box under
    /// 1.5:1 (1.16:1 against the colour most of that box is); at the opening
    /// shallows, 1.33:1 median and 86% under 1.5:1. The cooked-bundle reading is
    /// pinned at `crates/ll_cook/tests/interface_digits_colour.rs`, and the same
    /// place after the law — 3.39:1 median, 0% under 1.5:1 — is quoted at
    /// `scripts/recipes/ena-03.sh`, whose `ena-03-wall-down` picture is the one
    /// anchor of this repository that draws the interface.
    #[test]
    fn an_ink_that_is_the_same_colour_as_the_backdrop_is_not_separated() {
        let water = backdrop(&[([0, 49, 108], 60), ([3, 50, 98], 20), ([6, 38, 70], 20)]);
        assert!(!water.separates([19, 27, 52]), "dark blue digits on dark blue water: no number");
        assert!(luminance_ratio([19, 27, 52], [0, 49, 108]) < FLAT_LUMINANCE_RATIO, "no luminance to read");
        assert!(delta_e([19, 27, 52], [0, 49, 108]) < NO_EDGE_DELTA_E, "and no edge either");
    }

    /// THE MODEL HE NAMED. ZARIA.01's red digits are not bright — against
    /// ZARIA.01's own green backdrop the WCAG ratio is barely 1.5:1 — but the
    /// colour distance is enormous and the number reads. A luminance rule alone
    /// would have repainted the one interface he asked to copy.
    #[test]
    fn a_saturated_number_on_a_dark_backdrop_still_separates() {
        let green = backdrop(&[([9, 90, 0], 60), ([8, 102, 0], 20), ([12, 36, 0], 20)]);
        assert!(green.separates([211, 0, 0]), "red digits on green grass: a number, and ZARIA.01's");
        assert!(luminance_ratio([211, 0, 0], [9, 90, 0]) < 3.0, "and this is NOT a bright number");
        assert!(delta_e([211, 0, 0], [9, 90, 0]) > 90.0, "it is a far colour, which is what reads");
    }

    /// BOTH AXES HAVE TO SAY IT. A pale number on a dark field separates on
    /// luminance and on distance; a near-black number on a near-black field says
    /// nothing on either — and the flat share alone would not catch a saturated
    /// colour, which is why the distance test is the second half and not the
    /// whole rule.
    #[test]
    fn one_axis_saying_it_is_not_enough() {
        let dark = backdrop(&[([8, 12, 19], 100)]);
        assert!(dark.separates([196, 196, 196]), "grey on near-black is a wide ratio and a wide ΔE — RAN.01's");
        assert!(!dark.separates([3, 4, 19]), "near-black on near-black is nothing at all — ENA.03's other counter");
        let flat_but_far = backdrop(&[([9, 90, 0], 100)]);
        assert!(flat_but_far.separates([211, 0, 0]), "flat on the luminance axis alone is not buried");
    }

    /// A level with no backdrop art asks nothing of its interface: its own
    /// records answer for it, as they have always done.
    #[test]
    fn an_empty_backdrop_separates_from_nothing() {
        assert!(Backdrop::default().separates([0, 0, 0]));
        assert!(Backdrop::default().worst_common_ratio([0, 0, 0]).is_none());
    }

    /// The measure's own arithmetic, pinned so the constants above are not
    /// folklore: WCAG 2.1's ratio for black on white is 21:1, the sRGB→Lab path
    /// puts identical colours ΔE 0 apart, and a midpoint of one backdrop sits at
    /// the median of its areas, not the mean of its colours.
    #[test]
    fn the_two_measures_are_the_standards_they_are_named_as() {
        assert!((luminance_ratio([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 0.01, "WCAG 2.1's own example");
        assert!(delta_e([123, 45, 67], [123, 45, 67]) < 1e-9, "the same colour is nowhere from itself");
        assert!(delta_e([0, 0, 0], [255, 255, 255]) > 95.0, "black and white are as far as Lab gets");

        // The median is taken over AREA, not over the colour list: one field of
        // a far colour and a small dither of a near one is a backdrop with an
        // edge, and a mean of two colours would say otherwise.
        let mostly_far = backdrop(&[([9, 90, 0], 90), ([19, 27, 52], 10)]);
        assert!(mostly_far.separates([19, 27, 52]), "the number is buried in 10% of the picture, not most of it");
        let mostly_near = backdrop(&[([19, 27, 52], 90), ([9, 90, 0], 10)]);
        assert!(!mostly_near.separates([19, 27, 52]), "the same number buried in 90% of it is not a number");
    }
}
