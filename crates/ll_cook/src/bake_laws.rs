//! The cook's authored law about the archive (docs/archive/REFACTOR-PLAN.md
//! P6).
//!
//! This is what the cook must know about the shipped game that no
//! level's own records state — today, exactly one thing: the tune a
//! lost life plays in each chapter (the archive never names it;
//! `death_tune`, format 33, was this table as Rust before it was
//! data). Everything else the cook names per level comes from the
//! level's own descriptor — its `dir=` stem leads the title card and
//! the level's own film — so no other per-level law changes when a
//! level is added.
//!
//! The chapter tunes are `SADESDEA`, `TUNGADEA`, `KARADE`, `LONADE`,
//! `KADMDEAD`, `K2DEAD`, `ENA2ED`. Their abbreviations are the authors'
//! own (KADMAR.07 → `KADM`, KADMAR2 → `K2`), so the table reads as what
//! the shipped archive holds rather than a rule derived from a level
//! name. ZARIA has no tune of its kind — neither of its two levels —
//! and the archive's one chapter-less tune, whose own header title is
//! `deatd`, is `DEATD.MOD`: the SAME tune answers a lost life in
//! ZARIA.01 and in ZARIA.02, which is exactly what the user heard
//! (2026-11-30: "that sound is shared for zaria 1 and zaria 2 death",
//! and, of the search for it, "it is death music"). The map and loser
//! screens ride the same mechanism (`MAPKA.MOD`, `LOOSER.MOD`); this
//! build shows neither, so only the death tune is carried.
//!
//! The file sits beside the game's level catalog
//! (`assets_cooked/levels.ron`): that one lists the levels the game
//! runs, this one says how the cook reads each chapter. Adding a
//! level = its data + one catalog entry + its accept recipe; a new
//! chapter owning its own tune edits this file, not Rust.

use std::path::Path;

use anyhow::{Context, Result};

/// The law file's shape, in RON (`assets_cooked/bake_laws.ron`).
/// A name outside this shape is refused out loud, as everywhere
/// (`serde-deny-unknown-fields`).
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BakeLaws {
    /// The tune for every chapter named nowhere below: the common,
    /// chapter-less one.
    pub default: String,
    /// Chapter prefix → the tune that chapter names for itself,
    /// matched in the order written — longest prefix first, because
    /// KADMAR2 is a different chapter from KADMAR.
    pub owned: Vec<(String, String)>,
}

impl BakeLaws {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        ron::from_str(&text).with_context(|| format!("parsing bake laws {}", path.display()))
    }

    /// The tune a level block's chapter asks to be answered with.
    pub fn tune_for(&self, level: &str) -> &str {
        let chapter = level.split('.').next().unwrap_or(level).to_ascii_uppercase();
        self.owned
            .iter()
            .find(|(prefix, _)| chapter.starts_with(prefix.as_str()))
            .map_or(self.default.as_str(), |(_, tune)| tune.as_str())
    }
}
