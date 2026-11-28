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
}

pub fn load(renderer: &mut Renderer, dir: &Path) -> Result<LevelAssets> {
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

    let mut layers = BTreeMap::new();
    for layer in &manifest.layers {
        let tex = upload_png(renderer, &layer.name, &dir.join(&layer.png))?;
        layers.insert(layer.name.clone(), tex);
    }
    let mut sheets = BTreeMap::new();
    for sheet in &manifest.sheets {
        let tex = upload_png(renderer, &sheet.name, &dir.join(&sheet.png))?;
        sheets.insert(sheet.name.clone(), tex);
    }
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
    Ok(LevelAssets { manifest, layers, sheets })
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
