//! The game's own screens: the pictures, tunes and films that belong to
//! no level.
//!
//! A level bundle is cooked from a level descriptor; this one has none,
//! because what it carries is not a level. It is the media the shipped
//! game keeps for itself, in the containers' own words:
//!
//! - the `ANIMACJE` block `MENU` — the map's art: the island backdrop
//!   (`BACK.PCX`, whose own palette tail colours every word and arrow on
//!   it), the corner words (`WYJSCIE`, `RESTGRY`, `AUTORZY`, `OPCJE`),
//!   the chapter arrows (`LEVEL01`…`LEVEL11`), the option screens'
//!   plate and words, the pointer. 39 records, and the engine has been
//!   decoding them at play time out of the raw container until now;
//! - the `ETAPY` block `CHEATS` — seven portraits. The block's name is
//!   what the data calls it; the records are people (`TOMEK`, `DOC`,
//!   `BALTI`, `ADACHO`, `CYBERIUS`, `SCORPIK`, `TEPE`), which is what
//!   the game's own credits name, and the block carries nothing else;
//! - the two tunes in the `SOUND` archive that no level's `muzyka=` and
//!   no chapter's death-tune law names: `MAPKA.MOD` (the map) and
//!   `LOOSER.MOD` (the loser screen). Every other module in that
//!   archive is carried by some level bundle; these two were carried by
//!   nothing;
//! - the launch's own films — `LOGO.IS`, `PRAWA.IS`, `INTRO_P.IS` — and
//!   the credits film `AUTORZY.IS`, bytes verbatim as every film rides,
//!   in the order a boot walks them;
//! - the screens those blocks DEFINE — the `.MNU` records, which exist
//!   only in the HD twins (`data/original/hd/`, the same root `cook`
//!   reads): `GLOWNE` the map, `OPCJE` the option form, `RESETPL`,
//!   `POTW`, `KONTYN`, `KALIBRUJ`, and one `CHEAT0n` per portrait. A
//!   screen names no pixels: it is the original's own description of a
//!   whole screen, and it is carried line for line (`manifest.screens`,
//!   `screens_def.rs`);
//! - and what this repository authored for those screens, listed with its
//!   SHA-256 and never rewritten (see [`AuthoredArt`]).
//!
//! The manifest is the same contract as a level's ([`Manifest`]) with the
//! parts a level has and this has not left empty: no ground, no objects,
//! no world. Its `level.name` is the bundle's own authored name, `SCREENS`.

use crate::cook::{CookError, payload, read_file, write_bytes};
use crate::manifest::{AuthoredArt, FILM_BOOT, FILM_CREDITS, Film, Manifest, MusicTrack, SizeU32, SpriteSheet};
use crate::pictures;
use crate::pipeline::{bake_rgba, write_png};
use crate::screens_def;
use ll_format::{is, llrs, modmusic, pcm, pcx, seq};
use std::path::{Path, PathBuf};

/// The bundle's authored name — the map, the option screens, the credits
/// and the launch are one media set, and this is the slug they live under.
pub const SCREENS: &str = "SCREENS";

/// What a screen block is called in its container, and which container:
/// the map's art is in `ANIMACJE`, the portraits in `ETAPY`.
const BLOCKS: [(&str, &str); 2] = [("ANIMACJE", "MENU"), ("ETAPY", "CHEATS")];

/// The tunes the game's screens play, which no level names.
/// The archive's two screen tunes, named here because nothing else names
/// them — `cook_e2e.rs`'s census test asks the archive against this list,
/// the law file and the level descriptors, and refuses a module that
/// would belong to none of them.
pub const TUNES: [&str; 2] = ["MAPKA.MOD", "LOOSER.MOD"];

/// The films the game plays that belong to no level, in the order a
/// launch walks them, then the credits. The order is the user's (2026-12-02)
/// and the original's; `menu::chain` is the engine's copy of it.
const FILMS: [(&str, &str); 4] =
    [("LOGO.IS", FILM_BOOT), ("PRAWA.IS", FILM_BOOT), ("INTRO_P.IS", FILM_BOOT), ("AUTORZY.IS", FILM_CREDITS)];

/// The palette every picture of the map is drawn with is `BACK.PCX`'s own
/// tail: the block's records carry none, and the map is painted with
/// exactly that palette, so the words' greens and the arrows' reds are the
/// records' (measured against the engine's own reading, `menu::read_back`).
const BACKPLATE: &str = "BACK.PCX";

/// Where the repository's own drawings for these screens live — inside
/// the bundle that uses them, so they ride with the game's own screens.
/// The cook lists these and never writes them; the manifest carries the
/// list for the records' sake, and the game reads the one label by this
/// path inside the bundle (`crates/ll_game/src/menu/art.rs`,
/// `AUTHORED_LABEL_ROOT`), not through the manifest (measured across the
/// screens chain, 2026-12-03).
const AUTHORED: &str = "authored";

/// What was produced, for the CLI report.
#[derive(Debug, Default)]
pub struct ScreensSummary {
    pub dir: PathBuf,
    pub sheets: usize,
    pub tunes: usize,
    pub films: usize,
    pub authored: usize,
    /// The `.MNU` screens the two blocks define (`screens_def::bake`)
    /// — counted like every other pass.
    pub screens: usize,
}

/// Options: the CD containers (`data`), this repository's own records
/// and HD twins (`originals`, the same root `cook` reads — the only
/// place `.MNU` screen records exist), the original tree if there is one
/// (`reference`) and where to write. No level, no law file: nothing here
/// needs a chapter's law.
pub struct ScreensOptions<'a> {
    pub data: &'a Path,
    pub originals: &'a Path,
    pub reference: &'a Path,
    pub out: &'a Path,
}

/// Cook the screens bundle. Deterministic like every other cook: same
/// inputs, same bytes out.
pub fn run(opts: &ScreensOptions<'_>) -> Result<ScreensSummary, CookError> {
    let dir = opts.out.join(SCREENS.to_lowercase());
    std::fs::create_dir_all(&dir).map_err(|cause| CookError::Io { path: dir.display().to_string(), source: cause })?;

    let anim_raw = read_file(&opts.data.join("ANIMACJE"))?;
    let etapy_raw = read_file(&opts.data.join("ETAPY"))?;
    let anim = llrs::Container::parse(&anim_raw).map_err(fmt_err("ANIMACJE"))?;
    let etapy = llrs::Container::parse(&etapy_raw).map_err(fmt_err("ETAPY"))?;
    let sound = sound_archive(opts)?;

    let mut manifest = Manifest::new(SCREENS);
    let mut summary = ScreensSummary { dir: dir.clone(), ..Default::default() };

    // The map's palette first, because every other picture on the map is
    // drawn with it. `None` is the block's own hole, said at `warn` the
    // way every other missing input is: the words then have no colours,
    // and the game draws the map without them, as it does today when the
    // container is not there at all.
    let palette = back_palette(&anim, BACKPLATE);
    if palette.is_none() {
        log::warn!("the MENU block carries no {BACKPLATE}: its words and arrows have no palette to be drawn with");
    }

    for (container, block) in BLOCKS {
        let parsed = if container == "ANIMACJE" { &anim } else { &etapy };
        bake_block(&mut manifest, &dir, parsed, block, palette.as_deref());
    }
    summary.sheets = manifest.sheets.len();

    // The screens the two blocks DEFINE — the map, the option form, the
    // asks, the portraits. `.MNU` records exist only in the HD twins,
    // never in the CD containers (measured 2026-12-03), and this
    // repository carries those twins itself (`data/original/hd/`), so
    // the ask is the same root `cook` reads and the disc only answers
    // what is not there. A record is not a picture: its lines are
    // carried, not drawn (screens_def.rs).
    let mut anim_hd_candidates = vec![opts.originals.join("hd/ANIMACJE")];
    let mut etapy_hd_candidates = vec![opts.originals.join("hd/ETAPY")];
    if !opts.reference.as_os_str().is_empty() {
        for rel in ["LEO_HDD", "LEO"] {
            anim_hd_candidates.push(opts.reference.join(format!("{rel}/ANIMACJE")));
            etapy_hd_candidates.push(opts.reference.join(format!("{rel}/ETAPY")));
        }
    }
    match (
        anim_hd_candidates.into_iter().find(|candidate| candidate.exists()),
        etapy_hd_candidates.into_iter().find(|candidate| candidate.exists()),
    ) {
        (Some(anim_hd), Some(etapy_hd)) => {
            let anim_raw = read_file(&anim_hd)?;
            let etapy_raw = read_file(&etapy_hd)?;
            let anim_hd = llrs::Container::parse(&anim_raw).map_err(fmt_err("hd/ANIMACJE"))?;
            let etapy_hd = llrs::Container::parse(&etapy_raw).map_err(fmt_err("hd/ETAPY"))?;
            summary.screens = screens_def::bake(&etapy_hd, "CHEATS", "ETAPY (HD)", "CHEATS", &mut manifest)?;
            summary.screens += screens_def::bake(&anim_hd, "MENU", "ANIMACJE (HD)", "MENU", &mut manifest)?;
        }
        _ => log::debug!("no HD twins: the bundle carries no .MNU screen definitions"),
    }

    for name in TUNES {
        bake_tune(&mut manifest, &dir, sound.as_ref(), name);
    }
    summary.tunes = manifest.tunes.len();

    for (file, role) in FILMS {
        bake_film(&mut manifest, &dir, opts, file, role);
    }
    summary.films = manifest.films.len();

    bake_authored(&mut manifest, &dir);
    summary.authored = manifest.authored.len();

    let ron = ron::ser::to_string_pretty(&manifest, ron::ser::PrettyConfig::default())
        .map_err(|cause| CookError::Format { what: "manifest".into(), message: cause.to_string() })?;
    write_bytes(&dir.join("manifest.ron"), ron.as_bytes())?;
    Ok(summary)
}

fn fmt_err(what: &str) -> impl Fn(ll_format::FormatError) -> CookError + '_ {
    move |cause| CookError::Format { what: what.to_owned(), message: cause.to_string() }
}

/// The `SOUND` archive, from the CD copy or the original tree. `None`
/// means the two tunes are not cooked and the cook says so.
fn sound_archive(opts: &ScreensOptions<'_>) -> Result<Option<llrs::Container<'static>>, CookError> {
    let mut candidates = vec![opts.data.join("SOUND")];
    if !opts.reference.as_os_str().is_empty() {
        candidates.extend(["LEO/SOUND", "LEO_HDD/SOUND"].map(|rel| opts.reference.join(rel)));
    }
    let Some(path) = candidates.into_iter().find(|candidate| candidate.exists()) else {
        log::warn!("no SOUND archive: {} and {} are not carried", TUNES[0], TUNES[1]);
        return Ok(None);
    };
    // The archive outlives the bytes read here, so the container is given
    // a 'static lifetime over a leaked copy of them: it is a few MiB and
    // the process is a cook.
    let bytes = Box::leak(read_file(&path)?.into_boxed_slice());
    Ok(Some(llrs::Container::parse(bytes).map_err(fmt_err("SOUND"))?))
}

/// `BACK.PCX`'s own palette tail, in the form the sheet bakers take.
fn back_palette(anim: &llrs::Container<'_>, record: &str) -> Option<Vec<[u8; 3]>> {
    let block = anim.find("MENU").and_then(|slot| anim.block(slot).ok())?;
    let slot = block.iter().find(|slot| slot.name.as_deref() == Some(record))?;
    let img = pcx::PcxImage::decode(payload(anim, slot).ok()?).ok()?;
    Some(img.palette.as_chunks::<3>().0.to_vec())
}

/// Bake every picture of one block. A `.SEQ` is drawn with the block's
/// palette when it has one; a `.PCX` carries its own palette tail and is
/// drawn with that, because it is a whole picture, not a piece cut out of
/// someone else's colours (the same reading as the engine's, and as the
/// level layers' — `pipeline::bake_layers`).
fn bake_block(
    manifest: &mut Manifest,
    dir: &Path,
    parsed: &llrs::Container<'_>,
    block: &str,
    palette: Option<&[[u8; 3]]>,
) {
    let Some(slots) = parsed.find(block).and_then(|slot| parsed.block(slot).ok()) else {
        log::warn!("no {block} block: the bundle carries none of it");
        return;
    };
    for slot in slots.iter().filter(|slot| slot.id != 2) {
        let Some(record) = slot.name.clone() else { continue };
        let Some(bytes) = payload(parsed, slot).ok() else { continue };
        let ext = record.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let stem = record.rsplit_once('.').map_or(record.as_str(), |(stem, _)| stem).to_ascii_lowercase();
        let drawn = match ext.as_str() {
            // A `.SEQ` with no block palette to draw it has no colours, and
            // guessing a palette would be inventing a picture.
            "seq" if palette.is_some() => seq::SeqBlob::parse(bytes)
                .map_err(fmt_err(&record))
                .and_then(|blob| pictures::seq_strip(&blob, &record, palette.unwrap())),
            "pcx" => pcx::PcxImage::decode(bytes).map_err(fmt_err(&record)).map(|image| {
                let own: Vec<[u8; 3]> = image.palette.as_chunks::<3>().0.to_vec();
                pictures::whole(image.width, image.height, bake_rgba(&image.indices, None, &own))
            }),
            // A `.PCM` carries no palette of its own — it is a bitmap cut
            // out of the block's colours — so it is drawn with the block's
            // palette, the same one every word and arrow on the map is
            // drawn with. Without one there is nothing to draw it with.
            "pcm" if palette.is_some() => pcm::PcmLayer::decode(bytes).map_err(fmt_err(&record)).map(|layer| {
                pictures::whole(
                    layer.width,
                    layer.height,
                    bake_rgba(&layer.indices, Some(&layer.painted), palette.unwrap()),
                )
            }),
            other => {
                log::debug!("{block}/{record}: a .{other} is not a picture this cook draws");
                continue;
            }
        };
        let pane = match drawn {
            Ok(pane) if pane.width > 0 && pane.height > 0 => pane,
            Ok(_) => {
                log::debug!("{block}/{record}: no canvas");
                continue;
            }
            Err(cause) => {
                log::warn!("{block}/{record}: not a picture this cook can read ({cause})");
                continue;
            }
        };
        let rel = format!("sheets/{stem}.png");
        if let Err(cause) = write_png(&dir.join(&rel), pane.width, pane.height, &pane.rgba) {
            log::warn!("{block}/{record}: writing the sheet failed ({cause})");
            continue;
        }
        manifest.sheets.push(SpriteSheet {
            name: stem,
            png: rel,
            size: SizeU32 { width: pane.width as u32, height: pane.height as u32 },
            frames: pane.frames,
        });
    }
}

/// One tune, verbatim, named by what plays it. A module the archive does
/// not hold is said at `warn` — the same answer a level gets when its
/// `muzyka=` names nothing.
fn bake_tune(manifest: &mut Manifest, dir: &Path, sound: Option<&llrs::Container<'_>>, record: &str) {
    let Some(archive) = sound else { return };
    let Some(slot) = archive.find(record) else {
        log::warn!("the SOUND archive has no {record}: the screens play without it");
        return;
    };
    let Ok(bytes) = payload(archive, slot) else { return };
    match modmusic::Module::parse(bytes) {
        Ok(module) => {
            log::info!("{record}: {} channels, {} positions", module.channels, module.positions.len())
        }
        Err(cause) => log::warn!("{record}: not a readable module ({cause})"),
    }
    let stored = record.rsplit_once('.').map_or(record, |(stem, _)| stem).to_ascii_lowercase();
    let file = format!("music/{stored}.mod");
    if write_bytes(&dir.join(&file), bytes).is_err() {
        return;
    }
    manifest.tunes.push(MusicTrack { name: stored, file });
}

/// One film, bytes verbatim, under the role that says when it plays.
fn bake_film(manifest: &mut Manifest, dir: &Path, opts: &ScreensOptions<'_>, file: &str, role: &str) {
    let mut candidates = vec![opts.data.join(file)];
    if !opts.reference.as_os_str().is_empty() {
        candidates.extend([format!("LEO/{file}"), format!("LEO_HDD/{file}")].map(|rel| opts.reference.join(rel)));
    }
    let Some(path) = candidates.into_iter().find(|candidate| candidate.exists()) else {
        log::warn!("the tree carries no {file}: the game opens without it");
        return;
    };
    let Ok(bytes) = read_file(&path) else { return };
    match is::Stream::parse(&bytes).and_then(|stream| stream.decode()) {
        Ok(movie) => {
            log::info!("{file}: {} presented frames, {} channels", movie.frames.len(), movie.channels)
        }
        Err(cause) => log::warn!("{file}: not a readable cutscene ({cause})"),
    }
    let stored = file.rsplit_once('.').map_or(file, |(stem, _)| stem).to_ascii_lowercase();
    let file = format!("films/{stored}.is");
    if write_bytes(&dir.join(&file), &bytes).is_err() {
        return;
    }
    manifest.films.push(Film { name: stored, file, role: role.to_owned() });
}

/// The repository's own drawings for these screens, listed with a hash so
/// a change is a fact in the manifest, and left exactly as they are.
fn bake_authored(manifest: &mut Manifest, dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir.join(AUTHORED)) else { return };
    let mut files: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|path| path.is_file()).collect();
    files.sort();
    for path in files {
        let Some(stem) = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()) else {
            continue;
        };
        let Ok(bytes) = read_file(&path) else { continue };
        let name = path.file_name().map_or_else(|| stem.clone(), |name| name.to_string_lossy().into_owned());
        manifest.authored.push(AuthoredArt {
            name: stem,
            file: format!("{AUTHORED}/{name}"),
            sha256: crate::sha256::hex(&bytes),
        });
    }
}
