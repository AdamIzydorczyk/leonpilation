//! Loads a cooked level bundle (manifest.ron + PNGs) into GPU textures or
//! pure-CPU geometry caches (for headless simulation).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use ll_format::manifest::{Manifest, PlacedObject};
use ll_render::{Renderer, TexId};

pub struct LevelAssets {
    pub manifest: Manifest,
    /// The one white pixel this engine uploads for itself. The storm lays it
    /// across the whole view with its alpha drawn down to brighten the picture
    /// while one of the level's lightnings stands (`present::the_storms_light`):
    /// the level drew no whole-screen light, so the light has no colour of its
    /// own to be, and no record names this one.
    pub light_px: TexId,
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
    /// Roped springs' pictures read as surfaces, by the placement's
    /// index in `manifest.objects` — the line each frame of a `JROPE`
    /// actually draws, and where each of its deflections bends. Read
    /// from the same PNGs uploaded above, once, here: a rope's surface
    /// is its art and not the two-point array its record writes, and
    /// only this load has both in hand (`rope_art`, and
    /// `gadgets::rope_surface` for the law). Empty for every level that
    /// places no `JROPE`, which is every level but ZARIA.02.
    pub rope_pictures: BTreeMap<usize, crate::rope_art::RopeArt>,
    /// Grown plants' pictures read as surfaces, by the placement's index
    /// in `manifest.objects` — the top edge the branch each `JBRANCH`
    /// settles into draws. Read from the same PNGs uploaded above, once,
    /// here, for the same reason as a rope's line: the branch the player
    /// sees is what he must be able to stand on, and only this load has
    /// the art and the records in hand (`plant_art`, and
    /// `gadgets::plant_surface` for the law). Empty for every level that
    /// places no grown plant.
    pub plant_pictures: BTreeMap<usize, crate::plant_art::PlantArt>,
    /// `SOLID` pictures read as the faces they stand, by the placement's
    /// index in `manifest.objects` — the side edges its states' own art
    /// draws, stepped down the height of the picture. Read from the same
    /// PNGs uploaded above, once, here, for the same reason again: the
    /// shape the player sees is the shape that stops him, and the frame
    /// box around it is 57-68 px of open water at ENA.03's coral
    /// (`wall_art`, and `gadgets::wall_faces` for the law). Empty for a
    /// level whose pictures this engine has no art for, which is every
    /// test fixture; those levels stand the box, as they did.
    pub wall_pictures: BTreeMap<usize, crate::wall_art::WallArt>,
    /// The lion's weapon poses' pictures, decoded for the load that
    /// measures where the tool in them ends (`read_weapon_pictures`,
    /// `lion::fire::the_tools_point`). Empty for a level whose lion writes
    /// no tool key — every level of this repository but ENA.03, and every
    /// test fixture — and those poses answer with their frames' boxes.
    pub weapon_pictures: BTreeMap<String, image::RgbaImage>,
    /// How hard each grown plant throws, measured from the level: the next
    /// platform that plant's step goes to and the least let-go that reaches
    /// it (`plant_throw`). Read here, at the load, because the question needs
    /// the level's ground polylines and every plant's drawn surface together.
    /// Empty for a level with no grown plant, and a plant missing from it
    /// throws at the floor `gadgets::PLANT_SPRING`.
    pub plant_throws: BTreeMap<usize, crate::plant_throw::PlantThrow>,
    /// The level's painted first layer, read as the ground it paints: the
    /// front-most backdrop layer authored to follow the world at the
    /// world's own pace, its drawn top per column, tiled across the world
    /// exactly as the renderer draws it (`layer_art`). Its faces answer a
    /// ride, by `combat::answer_the_painted_faces`, and answer nothing of
    /// a lion on foot; its last-repetition line is the level's end stage,
    /// which owns its end-guard bird (`level_build::actors`). Empty for a
    /// level whose first layer drifts, which is a level whose picture is
    /// scenery, and no end stage for a level whose picture is placed once.
    pub painted_ground: crate::layer_art::PaintedGround,
}

/// Read one bundle's manifest and hold the cook→load contract: a
/// manifest of another `FORMAT_VERSION` is not this engine's to read.
fn read_manifest(dir: &Path) -> Result<Manifest> {
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .with_context(|| format!("reading manifest in {}", dir.display()))?;
    let manifest: Manifest = ron::from_str(&text).context("parsing manifest.ron")?;
    if manifest.format_version != ll_format::manifest::FORMAT_VERSION {
        anyhow::bail!(
            "manifest format_version {} unsupported (engine knows {}) — re-cook the assets",
            manifest.format_version,
            ll_format::manifest::FORMAT_VERSION
        );
    }
    Ok(manifest)
}

impl LevelAssets {
    /// Load a level bundle for pure-CPU headless simulation (no GPU textures
    /// uploaded). Only PNGs needed to derive CPU collision/muzzle geometry are
    /// decoded, and each needed PNG is decoded at most once.
    #[allow(dead_code)]
    pub fn load_headless(dir: &Path) -> Result<Self> {
        let manifest = read_manifest(dir)?;
        let wanted_sheets = geometry_sheet_names(&manifest);
        let mut cached_sheets = BTreeMap::new();
        for sheet in &manifest.sheets {
            if !wanted_sheets.contains(sheet.name.as_str()) {
                continue;
            }
            match decode_png(&dir.join(&sheet.png)) {
                Ok(img) => {
                    cached_sheets.insert(sheet.name.clone(), img);
                }
                Err(error) => {
                    log::warn!("reading sheet {} at {} failed: {error}", sheet.name, sheet.png);
                }
            }
        }
        let mut cached_layers = BTreeMap::new();
        if let Some(layer_name) = crate::layer_art::painted_ground_layer_name(&manifest)
            && let Some(layer) = manifest.layers.iter().find(|entry| entry.name == layer_name)
            && let Ok(img) = decode_png(&dir.join(&layer.png))
        {
            cached_layers.insert(layer.name.clone(), img);
        }
        let (rope_pictures, plant_pictures, wall_pictures, weapon_pictures, plant_throws, painted_ground) =
            derive_geometry(&manifest, dir, &cached_sheets, &cached_layers);
        Ok(Self {
            manifest,
            light_px: TexId::zero(),
            layers: BTreeMap::new(),
            sheets: BTreeMap::new(),
            screens_art: BTreeMap::new(),
            unclaimed: BTreeMap::new(),
            rope_pictures,
            plant_pictures,
            wall_pictures,
            weapon_pictures,
            plant_throws,
            painted_ground,
        })
    }

    /// Release the decoded CPU weapon-pose bitmaps once `World::load` has
    /// finished measuring harpoon muzzle tips.
    pub fn clear_weapon_pictures(&mut self) {
        self.weapon_pictures.clear();
    }
}

pub fn load(renderer: &mut Renderer, dir: &Path) -> Result<LevelAssets> {
    let manifest = read_manifest(dir)?;
    let mut wanted_layers = BTreeSet::new();
    if let Some(name) = crate::layer_art::painted_ground_layer_name(&manifest) {
        wanted_layers.insert(name.to_owned());
    }
    let wanted_sheets = geometry_sheet_names(&manifest);
    let mut cached_layers = BTreeMap::new();
    let mut cached_sheets = BTreeMap::new();

    let layers = upload_all_retaining(
        renderer,
        dir,
        manifest.layers.iter().map(|layer| (layer.name.as_str(), layer.png.as_str())),
        &wanted_layers,
        &mut cached_layers,
    )?;
    let sheets = upload_all_retaining(
        renderer,
        dir,
        manifest.sheets.iter().map(|sheet| (sheet.name.as_str(), sheet.png.as_str())),
        &wanted_sheets,
        &mut cached_sheets,
    )?;
    // The art no PLACEMENT names is still the level's own: its `.MNU`
    // screens claim some of it by file (`screens_art`, drawn by
    // `level_screens`) and nothing claims the rest (`unclaimed`, carried
    // for the records' sake). The load log keeps its exact shipped line
    // — the goldens pin it — and a screen says its own count when it
    // stands.
    let screens_art =
        upload_all(renderer, dir, manifest.screens_art.iter().map(|art| (art.name.as_str(), art.png.as_str())))?;
    let unclaimed = upload_all(
        renderer,
        dir,
        manifest.unclaimed.iter().map(|picture| (picture.name.as_str(), picture.png.as_str())),
    )?;
    let (rope_pictures, plant_pictures, wall_pictures, weapon_pictures, plant_throws, painted_ground) =
        derive_geometry(&manifest, dir, &cached_sheets, &cached_layers);
    log::info!(
        "loaded level {} ({} layers, {} sheets, {} ground polylines)",
        manifest.level.name,
        layers.len(),
        sheets.len(),
        manifest.ground.polylines.len()
    );
    // The backdrop's parallax is the level's own numbers; naming them
    // here makes the drift checkable from the shell.
    log_backdrop_drift(&manifest);
    if !painted_ground.for_a_ride.is_empty() {
        let highest = painted_ground.for_a_ride.iter().map(|wall| wall[1]).fold(f32::MAX, f32::min);
        let end_stage = match painted_ground.end_stage {
            Some(from) => format!("it lays no ground for a lion anywhere; the level's end stage — its last whole picture — begins at x={from:.0}"),
            None => "it lays no ground for a lion anywhere, and its picture is placed once, so the level has no end stage of its own".to_owned(),
        };
        log::info!(
            "the level's painted first layer stands as {} walls for a ride, at the size it draws; its highest top is y={highest:.0}; {end_stage}",
            painted_ground.for_a_ride.len(),
        );
    }
    // THE ONE WHITE PIXEL, for the storm's light over the picture. It is not
    // read from the bundle: no level drew a whole-screen light, and the light
    // that brightens the sky at a strike has no colour of its own to be, so it
    // is the white every blend starts from (`present::the_storms_light`).
    let light_px = renderer.upload_rgba("storm-light-px", 1, 1, &[255, 255, 255, 255]);
    Ok(LevelAssets {
        manifest,
        light_px,
        layers,
        sheets,
        screens_art,
        unclaimed,
        rope_pictures,
        plant_pictures,
        wall_pictures,
        weapon_pictures,
        plant_throws,
        painted_ground,
    })
}

/// Sheet names whose decoded RGBA pixels are required to derive CPU geometry
/// (ropes, grown plants, `SOLID` wall silhouettes, and lion weapon muzzles).
fn geometry_sheet_names(manifest: &Manifest) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for object in &manifest.objects {
        let needed = crate::gadgets::is_rope_spring(&object.kind)
            || (crate::gadgets::is_plant(&object.kind) && object.collision.len() >= 2)
            || crate::gadgets::ever_stands_a_face(object);
        if needed {
            for anim in &object.anims {
                names.insert(anim.sheet.clone());
            }
        }
    }
    for state in crate::lion::states_the_tool_key_reaches(&manifest.animations) {
        names.insert(state.sheet.clone());
        for (_, art_name) in &state.art {
            names.insert(art_name.clone());
        }
    }
    names
}

type DerivedGeometry = (
    BTreeMap<usize, crate::rope_art::RopeArt>,
    BTreeMap<usize, crate::plant_art::PlantArt>,
    BTreeMap<usize, crate::wall_art::WallArt>,
    BTreeMap<String, image::RgbaImage>,
    BTreeMap<usize, crate::plant_throw::PlantThrow>,
    crate::layer_art::PaintedGround,
);

/// Derive all pixel-measured CPU geometry from the already-decoded PNG caches.
fn derive_geometry(
    manifest: &Manifest,
    dir: &Path,
    cached_sheets: &BTreeMap<String, image::RgbaImage>,
    cached_layers: &BTreeMap<String, image::RgbaImage>,
) -> DerivedGeometry {
    let rope_pictures = read_ropes(manifest, dir, cached_sheets);
    let plant_pictures = read_plants(manifest, dir, cached_sheets);
    let wall_pictures = read_walls_cached(manifest, dir, cached_sheets);
    let weapon_pictures = read_weapon_pictures_cached(manifest, dir, cached_sheets);
    let plant_throws = crate::plant_throw::measure(manifest, &plant_pictures);
    let painted_ground = crate::layer_art::painted_ground_with_cache(manifest, dir, cached_layers);
    (rope_pictures, plant_pictures, wall_pictures, weapon_pictures, plant_throws, painted_ground)
}

/// The one log line that names the backdrop's authored drift.
fn log_backdrop_drift(manifest: &Manifest) {
    log::info!(
        "backdrop drift (authored speed): {}",
        manifest
            .layers
            .iter()
            .map(|layer| format!("{} {}%/{}%", layer.name, layer.scroll[0], layer.scroll[1]))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// Upload every named PNG to GPU, retaining decoded CPU bitmaps only for names
/// in `retain` so downstream geometry readers never decode the same PNG twice.
fn upload_all_retaining<'a>(
    renderer: &mut Renderer,
    dir: &Path,
    named: impl Iterator<Item = (&'a str, &'a str)>,
    retain: &BTreeSet<String>,
    retained: &mut BTreeMap<String, image::RgbaImage>,
) -> Result<BTreeMap<String, TexId>> {
    let mut out = BTreeMap::new();
    for (name, png) in named {
        let rgba = decode_png(&dir.join(png))?;
        let tex = renderer.upload_rgba(name, rgba.width(), rgba.height(), rgba.as_raw());
        out.insert(name.to_owned(), tex);
        if retain.contains(name) {
            retained.insert(name.to_owned(), rgba);
        }
    }
    Ok(out)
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

/// The pictures a SCREEN record names, from a bundle that is not a
/// level's — the game's own screens bundle, read by the continuation
/// ask in `level_screens`. The same cook→load contract as `load` (the
/// manifest's own names, the manifest's own `png` paths), without the
/// ground, ropes or plants a level's load reads: a screen has none.
/// A name the manifest does not list is left out, as the composer
/// already said it was.
pub(crate) fn upload_screens<'a>(
    renderer: &mut Renderer,
    dir: &Path,
    manifest: &Manifest,
    names: impl Iterator<Item = &'a str>,
) -> Result<BTreeMap<String, TexId>> {
    let listed: BTreeMap<&str, &str> = manifest
        .screens_art
        .iter()
        .chain(&manifest.unclaimed)
        .chain(&manifest.sheets)
        .map(|picture| (picture.name.as_str(), picture.png.as_str()))
        .collect();
    upload_all(renderer, dir, names.filter_map(|name| listed.get(name).copied().map(|png| (name, png))))
}

fn upload_png(renderer: &mut Renderer, label: &str, path: &Path) -> Result<TexId> {
    let rgba = decode_png(path)?;
    Ok(renderer.upload_rgba(label, rgba.width(), rgba.height(), rgba.as_raw()))
}

/// One PNG → its pixels. The renderer's upload and a rope's surface are
/// the two things that need them, and both read from this one path.
pub(crate) fn decode_png(path: &Path) -> Result<image::RgbaImage> {
    let img = image::ImageReader::open(path)
        .with_context(|| format!("opening {}", path.display()))?
        .with_guessed_format()
        .with_context(|| format!("guessing format of {}", path.display()))?
        .decode()
        .with_context(|| format!("decoding {}", path.display()))?;
    Ok(img.to_rgba8())
}

/// Read every roped spring's pictures in this bundle. The sheets its
/// own states draw are decoded once each — the same files
/// `upload_all` handed to the renderer — and `RopeArt::measure` follows
/// the line in them. A rope whose art gives no line to follow says so
/// at `warn` and runs on its record's line: the same honesty the cook's
/// unknown-record fallbacks hold to, and the reason the accept harness
/// can hear it.
fn read_ropes(
    manifest: &Manifest,
    dir: &Path,
    cache: &BTreeMap<String, image::RgbaImage>,
) -> BTreeMap<usize, crate::rope_art::RopeArt> {
    let mut out = BTreeMap::new();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !crate::gadgets::is_rope_spring(&object.kind) {
            continue;
        }
        let pixels = sheet_pixels(manifest, dir, object, cache);
        if let Some(art) = crate::rope_art::RopeArt::measure(manifest, object, &pixels) {
            out.insert(index, art);
        } else {
            log::warn!(
                "{} at ({},{}) draws no line this engine can stand on: its own record's line is the surface",
                object.kind,
                object.pos.left,
                object.pos.top
            );
        }
    }
    out
}

/// Read every grown plant's picture in this bundle. Its grown state — the
/// one its own `A_GROW` hands off to — is measured as the surface its art
/// draws; a plant whose art gives no edge to stand on says so at `warn` and
/// lays the `collide` line its record wrote, the same honesty the rope's
/// fallback holds to.
fn read_plants(
    manifest: &Manifest,
    dir: &Path,
    cache: &BTreeMap<String, image::RgbaImage>,
) -> BTreeMap<usize, crate::plant_art::PlantArt> {
    let mut out = BTreeMap::new();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !crate::gadgets::is_plant(&object.kind) || object.collision.len() < 2 {
            continue;
        }
        let pixels = sheet_pixels(manifest, dir, object, cache);
        if let Some(art) = crate::plant_art::PlantArt::measure(manifest, object, &pixels) {
            out.insert(index, art);
        } else {
            log::warn!(
                "{} at ({},{}) draws no branch this engine can stand on: its own record's line is the surface",
                object.kind,
                object.pos.left,
                object.pos.top
            );
        }
    }
    out
}

/// Read every `SOLID` picture's faces in this bundle — the pictures whose
/// own records stand side faces, which is what `wall_faces` asks faces for.
#[cfg(test)]
pub(crate) fn read_walls(manifest: &Manifest, dir: &Path) -> BTreeMap<usize, crate::wall_art::WallArt> {
    read_walls_cached(manifest, dir, &BTreeMap::new())
}

fn read_walls_cached(
    manifest: &Manifest,
    dir: &Path,
    cache: &BTreeMap<String, image::RgbaImage>,
) -> BTreeMap<usize, crate::wall_art::WallArt> {
    let mut out = BTreeMap::new();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !crate::gadgets::ever_stands_a_face(object) {
            continue;
        }
        let pixels = sheet_pixels(manifest, dir, object, cache);
        if let Some(art) = crate::wall_art::WallArt::measure(manifest, object, &pixels) {
            out.insert(index, art);
        }
    }
    out
}

/// The pictures the lion's WEAPON poses draw, decoded once for the load
/// that measures them.
#[cfg(test)]
pub(crate) fn read_weapon_pictures(manifest: &Manifest, dir: &Path) -> BTreeMap<String, image::RgbaImage> {
    read_weapon_pictures_cached(manifest, dir, &BTreeMap::new())
}

fn read_weapon_pictures_cached(
    manifest: &Manifest,
    dir: &Path,
    cache: &BTreeMap<String, image::RgbaImage>,
) -> BTreeMap<String, image::RgbaImage> {
    let mut pixels = BTreeMap::new();
    for state in crate::lion::states_the_tool_key_reaches(&manifest.animations) {
        let mut sheets = vec![state.sheet.clone()];
        sheets.extend(state.art.iter().map(|(_, name)| name.clone()));
        for name in sheets {
            if pixels.contains_key(&name) {
                continue;
            }
            if let Some(img) = cache.get(&name) {
                pixels.insert(name, img.clone());
                continue;
            }
            let Some(sheet) = manifest.sheets.iter().find(|listed| listed.name == name) else {
                continue;
            };
            match decode_png(&dir.join(&sheet.png)) {
                Ok(img) => {
                    pixels.insert(sheet.name.clone(), img);
                }
                Err(error) => {
                    log::warn!(
                        "reading the lion's {} pose art {} at {} failed: {error}",
                        state.state,
                        sheet.name,
                        sheet.png
                    );
                }
            }
        }
    }
    pixels
}

/// The pixels of the sheets one placement draws — pulled from `cache` when
/// already decoded during GPU upload, or decoded on demand otherwise.
fn sheet_pixels(
    manifest: &Manifest,
    dir: &Path,
    object: &PlacedObject,
    cache: &BTreeMap<String, image::RgbaImage>,
) -> BTreeMap<String, image::RgbaImage> {
    let mut pixels = BTreeMap::new();
    for anim in &object.anims {
        if pixels.contains_key(&anim.sheet) {
            continue;
        }
        if let Some(img) = cache.get(&anim.sheet) {
            pixels.insert(anim.sheet.clone(), img.clone());
            continue;
        }
        let Some(sheet) = manifest.sheets.iter().find(|listed| listed.name == anim.sheet) else {
            continue;
        };
        match decode_png(&dir.join(&sheet.png)) {
            Ok(img) => {
                pixels.insert(sheet.name.clone(), img);
            }
            Err(error) => {
                log::warn!("reading {}'s picture {} at {} failed: {error}", object.kind, sheet.name, sheet.png);
            }
        }
    }
    pixels
}
