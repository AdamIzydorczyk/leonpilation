//! Loads a cooked level bundle (manifest.ron + PNGs) into GPU textures.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use ll_cook::manifest::Manifest;
use ll_render::{Renderer, TexId};

pub struct LevelAssets {
    pub manifest: Manifest,
    /// Layer name → texture.
    pub layers: BTreeMap<String, TexId>,
    /// Sheet name → texture.
    pub sheets: BTreeMap<String, TexId>,
    /// Screen-art-sheet name → texture: the pictures the level's own
    /// `.MNU` screens name (`manifest.screens` → the `level_screens`
    /// module), listed by the cook under `manifest.screens_art`
    /// (2026-12-03).
    pub screens_art: BTreeMap<String, TexId>,
    /// Unclaimed-sheet name → texture: pictures of the level's own
    /// containers that NO record names — no placement and no screen
    /// line (the split the screens made, 2026-12-03). Carried for the
    /// records' sake; drawn by nothing.
    pub unclaimed: BTreeMap<String, TexId>,
}

/// Read one bundle's manifest and hold the cook→load contract: a
/// manifest of another `FORMAT_VERSION` is not this engine's to read.
fn read_manifest(dir: &Path) -> Result<Manifest> {
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .with_context(|| format!("reading manifest in {}", dir.display()))?;
    let manifest: Manifest = ron::from_str(&text).context("parsing manifest.ron")?;
    if manifest.format_version != ll_cook::manifest::FORMAT_VERSION {
        anyhow::bail!(
            "manifest format_version {} unsupported (engine knows {}) — re-cook the assets",
            manifest.format_version,
            ll_cook::manifest::FORMAT_VERSION
        );
    }
    Ok(manifest)
}

pub fn load(renderer: &mut Renderer, dir: &Path) -> Result<LevelAssets> {
    let manifest = read_manifest(dir)?;
    let layers = upload_all(renderer, dir, manifest.layers.iter().map(|l| (l.name.as_str(), l.png.as_str())))?;
    let sheets = upload_all(renderer, dir, manifest.sheets.iter().map(|s| (s.name.as_str(), s.png.as_str())))?;
    // The art no PLACEMENT names is still the level's own: its `.MNU`
    // screens claim some of it by file (`screens_art`, drawn by
    // `level_screens`) and nothing claims the rest (`unclaimed`, carried
    // for the records' sake). The load log keeps its exact shipped line
    // — the goldens pin it — and a screen says its own count when it
    // stands.
    let screens_art =
        upload_all(renderer, dir, manifest.screens_art.iter().map(|s| (s.name.as_str(), s.png.as_str())))?;
    let unclaimed = upload_all(renderer, dir, manifest.unclaimed.iter().map(|s| (s.name.as_str(), s.png.as_str())))?;
    log::info!(
        "loaded level {} ({} layers, {} sheets, {} ground polylines)",
        manifest.level.name,
        layers.len(),
        sheets.len(),
        manifest.ground.polylines.len()
    );
    // The backdrop's parallax is the level's own numbers; naming them
    // here makes the drift checkable from the shell.
    log::info!(
        "backdrop drift (authored speed): {}",
        manifest
            .layers
            .iter()
            .map(|l| format!("{} {}%/{}%", l.name, l.scroll[0], l.scroll[1]))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(LevelAssets { manifest, layers, sheets, screens_art, unclaimed })
}

/// One named picture list → name → texture: the same upload for every
/// list the manifest carries (layers, sheets, and the screen pictures
/// no placement names).
fn upload_all<'a>(
    renderer: &mut Renderer,
    dir: &Path,
    named: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<BTreeMap<String, TexId>> {
    let mut out = BTreeMap::new();
    for (name, png) in named {
        let tex = upload_png(renderer, name, &dir.join(png))?;
        out.insert(name.to_owned(), tex);
    }
    Ok(out)
}

fn upload_png(renderer: &mut Renderer, label: &str, path: &Path) -> Result<TexId> {
    let img = image::ImageReader::open(path)
        .with_context(|| format!("opening {}", path.display()))?
        .with_guessed_format()
        .with_context(|| format!("guessing format of {}", path.display()))?
        .decode()
        .with_context(|| format!("decoding {}", path.display()))?;
    let rgba = img.to_rgba8();
    Ok(renderer.upload_rgba(label, rgba.width(), rgba.height(), rgba.as_raw()))
}
