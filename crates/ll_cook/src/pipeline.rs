//! The `cook` pipeline: locate the original assets of one level, bake them
//! to PNG, and describe everything in a RON manifest for the engine.
//!
//! Layout of the input trees, in the order the cook asks:
//! - `--data` (CD): image/bitmaps — ETAPY (layers), ANIMACJE (sprite SEQs).
//! - `--originals` (this repository, `data/original/`): the text layer it
//!   carries itself — `des/<NAME>.DES` records extracted from `LEVELDES`,
//!   and the `hd/ETAPY`/`hd/ANIMACJE` twins holding `.DES`, `.PAL`,
//!   `.PLT`, `.MOV` records (J2a; hashed in `docs/provenance.md`).
//! - `--reference` (the original tree): the same text layer on real media
//!   — `LEO/LEVELDES`, the `LEO_HDD/` twins — asked only for what the
//!   records above do not carry, which is what re-verification means.
//!   Empty means no disc: those paths are not looked for at all, and the
//!   level still cooks — what is missing is each input's own announced
//!   fallback. The exact order per input is in docs/asset-pipeline.md.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::screens_def;
use crate::unplaced;
use ll_format::llrs::Container;
use ll_format::plt;

use crate::cook::{CookError, decode_text, find_record, payload, read_file, write_bytes};
use crate::manifest::{Ground, LevelInfo, Manifest, PointI32, SpriteSheet, StateTimeline};

/// What to cook and where to read/write.
pub struct CookOptions<'a> {
    pub data: &'a Path,
    /// The text layer this repository carries: `des/<NAME>.DES`
    /// records and the `hd/{ETAPY,ANIMACJE}` twins, vendored
    /// byte-for-byte under `data/original/` (J2a) and identified by
    /// hash in `docs/provenance.md`. Searched FIRST: this repo is
    /// authoritative for the records.
    pub originals: &'a Path,
    /// The original game's tree (the disc copy): `LEO/`, `LEO_HDD/`.
    /// Answers what `originals` does not carry, and re-verifies a
    /// vendored record when it is pointed at real media. Empty means
    /// no reference tree: those paths are not looked for, and each
    /// input's own fallback (warn, or nothing) applies.
    pub reference: &'a Path,
    pub out: &'a Path,
    /// Level block key, e.g. `ZARIA.01`.
    pub level: &'a str,
    /// The cook's authored law about the archive (`bake_laws`): what
    /// to know about a chapter that its records never state. Data,
    /// not Rust (P6) — the CLI reads `config/bake_laws.ron`
    /// by default.
    pub laws: &'a crate::bake_laws::BakeLaws,
}

/// What was produced, for CLI reporting.
#[derive(Debug, Default)]
pub struct CookSummary {
    pub dir: PathBuf,
    pub layers: usize,
    pub sheets: usize,
    /// The pictures the level's OWN screen records name (`unplaced::bake`,
    /// routed to `screens/`) — counted in the summary like every other pass.
    pub screens_art: usize,
    /// The pictures the level's own blocks carry that NO record names
    /// (`unplaced::bake`) — counted in the summary like every other pass.
    pub unclaimed: usize,
    pub animations: usize,
    pub objects: usize,
    pub polylines: usize,
    pub regions: usize,
    pub walls: usize,
    pub ceilings: usize,
    pub hud: usize,
    pub sounds: usize,
    pub films: usize,
    /// The `.MNU` screens the level's own HD blocks define
    /// (`screens_def::bake`) — counted like every other pass.
    pub screens: usize,
}

// The cook in its pass order — layers, sheets, animations, objects,
// polylines, regions, walls, HUD, sounds, films. That order is the
// law (docs/asset-pipeline.md, "The pipeline's laws": cook once, ship
// PNG + RON, the manifest the only contract), and a summary that
// counts every pass is what the accept recipes read.
pub fn run(opts: &CookOptions) -> Result<CookSummary, CookError> {
    let level_dir = opts.out.join(opts.level.to_lowercase().replace('.', "-"));
    std::fs::create_dir_all(&level_dir)
        .map_err(|cause| CookError::Io { path: level_dir.display().to_string(), source: cause })?;

    // Load every input container once. (Files are small; the CD trees are
    // a few MiB.) The text layer is read from THIS repo first — the
    // vendored records and HD twins under `originals` (J2a) — and the
    // `reference` tree answers only what they do not carry, so a cook
    // with real media re-verifies and a cook without still runs.
    let etapy_cd = read_file(&opts.data.join("ETAPY"))?;
    // The text layer, in the order this repository is honest about: its
    // own `data/original/hd` copy first, the disc copy only as a
    // fallback, and no disc path at all when no reference was given.
    let mut etapy_candidates = vec![opts.originals.join("hd/ETAPY")];
    etapy_candidates.extend(disc_paths(opts, &["LEO_HDD/ETAPY", "LEO/ETAPY"]));
    let etapy_hd = load_first(&etapy_candidates)?;
    let anim_cd = read_file(&opts.data.join("ANIMACJE"))?;
    let mut anim_candidates = vec![opts.originals.join("hd/ANIMACJE")];
    anim_candidates.extend(disc_paths(opts, &["LEO_HDD/ANIMACJE", "LEO/ANIMACJE"]));
    let anim_hd = load_first(&anim_candidates)?;

    // The sound bank, if the tree has one: NOT part of a level's own
    // data — the CD's `SOUND` archive, which each level's sample list
    // indexes into by name. Optional on purpose: cooking a level whose
    // tree carries no archive (or which names no sounds) must still work.
    let mut sound_candidates = vec![opts.data.join("SOUND")];
    sound_candidates.extend(disc_paths(opts, &["LEO/SOUND", "LEO_HDD/SOUND"]));
    let sound_raw = sound_candidates.into_iter().find(|path| path.exists()).map(|path| read_file(&path)).transpose()?;

    let etapy_cd = Container::parse(&etapy_cd).map_err(fmt_err("ETAPY (CD)"))?;
    let etapy_hd = Container::parse(&etapy_hd).map_err(fmt_err("ETAPY (HD)"))?;
    let anim_cd = Container::parse(&anim_cd).map_err(fmt_err("ANIMACJE (CD)"))?;
    let anim_hd = Container::parse(&anim_hd).map_err(fmt_err("ANIMACJE (HD)"))?;
    let sound_c = sound_raw.as_deref().map(Container::parse).transpose().map_err(fmt_err("SOUND"))?;

    let (chapter_stem, level_des) = find_level(opts)?;
    let mut manifest = Manifest::new(opts.level);

    let palette = bake_palette(&etapy_hd, opts.level, &level_des)?;

    let mut summary = CookSummary { dir: level_dir.clone(), ..Default::default() };

    // Background layers (tlo list). `main_back` is the layer the view
    // stands on: its picture is the FLOOR the world's extent may never
    // fall below, and it is no longer the answer itself — see
    // `the_levels_own_extent`, which reads the extent from the level's
    // own records and so is asked after the surface ones are baked.
    // The same pass counts what these pictures stand, which is the only
    // honest measure of whether this level's own belt colours would leave
    // its numbers readable (`interface_colour`).
    let mut backdrop = crate::interface_colour::Backdrop::default();
    let painted =
        bake_layers(opts, &level_dir, &etapy_cd, &etapy_hd, &level_des, &palette, &mut backdrop, &mut manifest)?;
    summary.layers = manifest.layers.len();

    // Ground polylines.
    let ground_rec = find_record(&etapy_hd, opts.level, level_des.get("platformy").unwrap_or(""))?;
    let doc = plt::parse(&decode_text(payload(&etapy_hd, &ground_rec)?)).map_err(fmt_err("platformy"))?;
    manifest.ground = Ground {
        polylines: doc
            .polylines
            .iter()
            .map(|path| path.points.iter().map(|&[left, top]| PointI32 { left, top }).collect())
            .collect(),
    };
    summary.polylines = manifest.ground.polylines.len();

    // Authored trigger regions (`DRECT,988,645;1340,750`): the box the
    // lion's own states name as their entry condition. Copied verbatim.
    manifest.regions = bake_regions(&etapy_hd, opts.level, &level_des);
    summary.regions = manifest.regions.len();

    // The level's walls (`blokady=zar.blk`): the vertical barriers its
    // physics step asks of every mover, the lion included. Copied
    // verbatim; a level that names none, or names a file it does not
    // carry, has none.
    manifest.walls = bake_walls(&etapy_hd, opts.level, &level_des)?;
    summary.walls = manifest.walls.len();

    // The level's ceilings (`sufity=ran.suf`): the sky-line it authored.
    // Copied verbatim beside the walls — the same stream-of-numbers
    // record shape, the third number meaning across rather than down
    // (`ll_format::suf`; the RAN.01 census answers 4 and 5).
    manifest.ceilings = bake_ceilings(&etapy_hd, opts.level, &level_des)?;
    summary.ceilings = manifest.ceilings.len();

    // Protagonist start, and how far his world goes — read off the
    // records above, which is why this block stands after them.
    let world = the_levels_own_extent(&level_des, painted, &manifest.ground.polylines, &manifest.walls);
    manifest.level = LevelInfo {
        name: opts.level.to_owned(),
        world_size: world,
        spawn: parse_point(level_des.get("pozycja").unwrap_or("0,0"))
            .ok_or_else(|| CookError::Format { what: "pozycja".into(), message: "expected x,y".into() })?,
        // The catch row is the level's own law now (`manifest.gameplay`,
        // docs/archive/REFACTOR-PLAN.md P4). Nothing in a `.DES` writes a line
        // of its own, so the shipped levels cook at the recorded default — this
        // reads it rather than keeping a second copy.
        death_line: world.height + manifest.gameplay.death_line_below,
    };

    // Hero animations: the .MOV state machine names SEQ sheets via `seq=`.
    let bake = BakeCtx::new(opts, &level_dir, &anim_cd, &anim_hd, &palette);
    let mut sheet_idx_by_stem: BTreeMap<String, usize> = BTreeMap::new();
    let mut sheets: Vec<SpriteSheet> = Vec::new();
    // Per baked frame, the pose it draws (ink offsets from its own
    // anchor): recorded while the sheet is packed, read below by the
    // objects' pass. ONE map for the whole bake — a sheet baked for an
    // earlier placement is reused by a later one, and its poses have to
    // survive the trip.
    let mut poses: BTreeMap<String, Vec<(i32, i32)>> = BTreeMap::new();
    let mut timelines: Vec<StateTimeline> = Vec::new();
    bake_animations(&bake, &level_des, &mut sheet_idx_by_stem, &mut sheets, &mut timelines, &mut poses)?;
    manifest.sheets = sheets;
    manifest.animations = timelines;
    summary.sheets = manifest.sheets.len();
    summary.animations = manifest.animations.len();

    // Level objects (statics + idle actors), placed at their map coords.
    manifest.objects =
        bake_objects(&bake, &etapy_hd, &level_des, &mut sheet_idx_by_stem, &mut manifest.sheets, &mut poses)?;
    summary.objects = manifest.objects.len();

    // The interface itself: `belka.des` lays out the original HUD
    // (energy head + lives digits bottom-left, item slot
    // bottom-right) and names the SEQ art of every part. Bake it
    // like any sheet; the game draws it at the authored positions.
    summary.hud = bake_hud(opts, &level_dir, &level_des, &etapy_cd, &etapy_hd, &palette, &backdrop, &mut manifest)?;

    // The level's sound list (`sample=`), its samples copied verbatim
    // into the bundle, and the music track it names. ZARIA.01: 27 rows —
    // `miecz, jump, metal, katapult, wpad, sep, drab, rzut, kilof,
    // kokos, przedm, nosor, au, liszka, balon, pajakat, pajakde, spider,
    // korona, surprise, liszkat, sepat, nosoat, nosode, lewglaz,
    // lewzwody, wodospad` — the game's own verbs, and `zaria.mod`.
    let (sounds, music) = bake_sounds(&level_dir, sound_c.as_ref(), &etapy_hd, opts.level, &level_des)?;
    manifest.sounds = sounds;
    manifest.music = music;
    summary.sounds = manifest.sounds.len();

    // The tune a lost life plays, which no descriptor names: the
    // law file says which tune each chapter names for itself (P6 made
    // that table data; `bake_laws`).
    manifest.death_music = bake_death_music(&level_dir, sound_c.as_ref(), opts.level, opts.laws)?;

    // The cutscenes that frame the level: its OWN green title card
    // before play, and the films — a level's named film is that
    // level's ending flight, `KONIEC` the game's end (never reached
    // by this one-level build).
    manifest.title = bake_title(&level_dir, opts, &etapy_cd, &etapy_hd, &chapter_stem)?;
    manifest.films = bake_films(&level_dir, opts, &chapter_stem)?;
    summary.films = manifest.films.len();

    // The two halves of the same authored thing, checked against each
    // other: a placement's `sample=N` addresses the level's list BY
    // POSITION, so an N past the end of that list is a contradiction in
    // the data (or a list this cook mis-read), and silence is the wrong
    // way to find that out.
    let last = manifest.sounds.len() as u32;
    for object in &manifest.objects {
        if let Some(sample) = object.sound
            && sample >= last
        {
            log::warn!(
                "{} at ({},{}) names sample={sample}, but {}'s sound list has {last} rows",
                object.kind,
                object.pos.left,
                object.pos.top,
                opts.level
            );
        }
    }

    // The screens the block's own `.MNU` records define — the pause
    // plate, the back-to-menu ask, the help pages. They exist only in
    // the HD twins, and a record is not a picture: the lines are
    // carried, not drawn (screens_def.rs). `ETAPY` first: like its
    // interface art, the level's own copy of a screen is the one that
    // is carried. Read BEFORE the carried-art pass below: the screen
    // lines say which pictures the level claims, and that is the split
    // that pass routes by.
    summary.screens = screens_def::bake(&etapy_hd, opts.level, "ETAPY (HD)", opts.level, &mut manifest)?;
    summary.screens += screens_def::bake(&anim_hd, opts.level, "ANIMACJE (HD)", opts.level, &mut manifest)?;

    // The pictures the level's own blocks carry that no placement
    // draws: the interface art every chapter repeats inside itself —
    // now routed to the bundle's `screens/`, claimed by the screen
    // lines above — and the art of animals the shipped levels never
    // place, which nothing claims and stays under `unclaimed`
    // (unplaced.rs).
    let (screens_art, unclaimed) = unplaced::bake(opts, &level_dir, &etapy_cd, &anim_cd, &palette, &mut manifest)?;
    summary.screens_art = screens_art;
    summary.unclaimed = unclaimed;

    let ron = ron::ser::to_string_pretty(&manifest, ron::ser::PrettyConfig::default())
        .map_err(|cause| CookError::Format { what: "manifest".into(), message: cause.to_string() })?;
    write_bytes(&level_dir.join("manifest.ron"), ron.as_bytes())?;
    Ok(summary)
}

// The pipeline, by subject — the split this module's size asked for
// (docs/testing-and-harness.md §Where tests live). The option and
// summary structs and `run` stay here; each child is one stage of the
// bake. Names the rest of the crate reaches through `pipeline::` are
// re-exported below, so no caller or citation moved.
use anim::{BakeCtx, bake_animations};
use belt::bake_hud;
use entities::bake_objects;
use geometry::{bake_ceilings, bake_regions, bake_walls, parse_point, the_levels_own_extent};
use locate::{disc_paths, find_level, fmt_err, load_first};
use media::{bake_death_music, bake_films, bake_sounds, bake_title};
use pixels::{bake_layers, bake_palette};
pub(crate) use pixels::{bake_rgba, pal_rgb, write_png};

mod anim;
mod belt;
mod entities;
mod geometry;
mod locate;
mod media;
mod pixels;
mod sheets;

#[cfg(test)]
mod tests;
