//! Loads a cooked level bundle (manifest.ron + PNGs) into GPU textures.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use ll_cook::manifest::{Manifest, PlacedObject};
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
    let layers =
        upload_all(renderer, dir, manifest.layers.iter().map(|layer| (layer.name.as_str(), layer.png.as_str())))?;
    let sheets =
        upload_all(renderer, dir, manifest.sheets.iter().map(|sheet| (sheet.name.as_str(), sheet.png.as_str())))?;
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
    // A roped spring's surface is its PICTURE, not the two-point array
    // its record writes: read the drawn line here, where the bundle's
    // own files are in hand, and carry it with the textures.
    let rope_pictures = read_ropes(&manifest, dir);
    // A grown plant's platform is its PICTURE too: where its drawn branch
    // stands is where the lion must be able to walk (the reports, and the
    // measurements, are in `plant_art`).
    let plant_pictures = read_plants(&manifest, dir);
    // A `SOLID` word's wall is its PICTURE too: the coral the owner cannot
    // get past is 44-79 px of drawn plant inside a 166 px frame, and the
    // faces that stop him must be the plant's edges, not the frame's
    // (`wall_art`, at his window 2026-12-14).
    let wall_pictures = read_walls(&manifest, dir);
    // THE TOOL HIS POSES HOLD, decoded for the load that measures where
    // its point is: a bolt leaves the harpoon's own tip in the frame the
    // pose asks its shot at, and the tip is a thing in the pixels, not a
    // number in the manifest (the owner, 2026-12-14: *"The harpoon
    // projectile appears too high, it should shoot out of the harpoon
    // tip"*). `lion::fire::load_fire_family` does the measuring; nothing
    // else asks these pictures, and a level whose lion writes no tool key
    // decodes nothing.
    let weapon_pictures = read_weapon_pictures(&manifest, dir);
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
    // HOW FAR EACH GROWN BRANCH THROWS, read from the level: the question needs
    // every plant's drawn surface and the level's own ground polylines in one
    // place, and this is the only place that has both (`plant_throw`).
    let plant_throws = crate::plant_throw::measure(&manifest, &plant_pictures);
    // THE PICTURE THAT IS THE GROUND. One level's first layer is a
    // 3200×400 mountain range tiled nine times across 28 880 px; the
    // records' ground polylines stop at its flat plate and say nothing
    // about the 217 px its cones stand above it. Read the drawn top of
    // the layer that follows the world at the world's own pace, here,
    // where the bundle's files are in hand (`layer_art`; its faces stop a
    // ride in `combat::answer_the_painted_faces` and ask nothing of a
    // lion on foot, and its last repetition's line is the level's end
    // stage, who owns that ground is the level's own `platformy=` record).
    let painted = crate::layer_art::painted_ground(&manifest, dir);
    if !painted.for_a_ride.is_empty() {
        let highest = painted.for_a_ride.iter().map(|wall| wall[1]).fold(f32::MAX, f32::min);
        let end_stage = match painted.end_stage {
            Some(from) => format!("it lays no ground for a lion anywhere; the level's end stage — its last whole picture — begins at x={from:.0}"),
            None => "it lays no ground for a lion anywhere, and its picture is placed once, so the level has no end stage of its own".to_owned(),
        };
        log::info!(
            "the level's painted first layer stands as {} walls for a ride, at the size it draws; its highest top is y={highest:.0}; {end_stage}",
            painted.for_a_ride.len(),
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
        painted_ground: painted,
    })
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
fn read_ropes(manifest: &Manifest, dir: &Path) -> BTreeMap<usize, crate::rope_art::RopeArt> {
    let mut out = BTreeMap::new();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !crate::gadgets::is_rope_spring(&object.kind) {
            continue;
        }
        let pixels = sheet_pixels(manifest, dir, object);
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
fn read_plants(manifest: &Manifest, dir: &Path) -> BTreeMap<usize, crate::plant_art::PlantArt> {
    let mut out = BTreeMap::new();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !crate::gadgets::is_plant(&object.kind) || object.collision.len() < 2 {
            continue;
        }
        let pixels = sheet_pixels(manifest, dir, object);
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
/// Its art is read at every state that writes the word, because a state
/// boundary is where the picture changes and the faces change with it
/// (`gadgets::reface_wall`). No `warn` here where the rope's and the
/// plant's readers warn: a picture with no art to read still stands the
/// faces its record's box gives, which is what every test fixture of this
/// repository runs on and no level of the game's needs saying.
pub(crate) fn read_walls(manifest: &Manifest, dir: &Path) -> BTreeMap<usize, crate::wall_art::WallArt> {
    let mut out = BTreeMap::new();
    for (index, object) in manifest.objects.iter().enumerate() {
        if !crate::gadgets::ever_stands_a_face(object) {
            continue;
        }
        let pixels = sheet_pixels(manifest, dir, object);
        if let Some(art) = crate::wall_art::WallArt::measure(manifest, object, &pixels) {
            out.insert(index, art);
        }
    }
    out
}

/// The pictures the lion's WEAPON poses draw, decoded once for the load
/// that measures them: the sheets of the states the tool key reaches
/// (`lion::fire::states_the_tool_key_reaches` — the poses, and the raisers
/// whose lines make them poses: the same sentences `load_fire_family` reads
/// a weapon family from), with the sheets an authored `s <stem>` line names
/// for one of their rows. Their muzzles are the tool's own point in those
/// frames (`lion::fire::the_tools_point`), and that is a reading of pixels,
/// not of the manifest's boxes: the same art
/// `wall_art`/`plant_art`/`layer_art` are handed, for the same reason —
/// only this load has the pictures and the records in hand. Empty for every
/// level whose lion writes no tool key, which is every level of this
/// repository but ENA.03, and for every test fixture: those poses answer
/// with their frames' boxes, as the law of 2026-12-13 states it.
pub(crate) fn read_weapon_pictures(manifest: &Manifest, dir: &Path) -> BTreeMap<String, image::RgbaImage> {
    let mut pixels = BTreeMap::new();
    for state in crate::lion::states_the_tool_key_reaches(&manifest.animations) {
        let mut sheets = vec![state.sheet.clone()];
        sheets.extend(state.art.iter().map(|(_, name)| name.clone()));
        for name in sheets {
            if pixels.contains_key(&name) {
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

/// The pixels of the sheets one placement draws — each sheet
/// decoded once, whether several states share it. A sheet that cannot be
/// read is said at `warn` and left out, which leaves the machine with a
/// shorter set of rows to find a line in and that machine back on its
/// record's line; the level itself loaded, so nothing else here fails
/// over it.
fn sheet_pixels(manifest: &Manifest, dir: &Path, object: &PlacedObject) -> BTreeMap<String, image::RgbaImage> {
    let mut pixels = BTreeMap::new();
    for anim in &object.anims {
        if pixels.contains_key(&anim.sheet) {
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
