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

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::screens_def;
use crate::unplaced;
use ll_format::llrs::{Container, Slot};
use ll_format::{blk, des, is, modmusic, mov, pal, pcm, pcx, plt, seq, suf, wav};

use crate::cook::{
    CookError, decode_text, find_leaf_record, find_record, owning_leaf, payload, read_file, write_bytes,
};
use crate::manifest::{
    self, BakedLayer, Blockade, Ceiling, FILM_GAME_END, FILM_LEVEL_END, Film, FrameInk, Ground, LevelInfo, Manifest,
    MusicTrack, ObjectAnim, ObjectPhysics, PlacedObject, PointI32, PowerUp, Region, SizeU32, SoundEvent, SoundFormat,
    SpriteFrame, SpriteSheet, StateTimeline, TitleCard,
};
use crate::objects;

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
#[allow(clippy::too_many_lines)]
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

fn fmt_err(what: &str) -> impl Fn(ll_format::FormatError) -> CookError + '_ {
    move |cause| CookError::Format { what: what.to_owned(), message: cause.to_string() }
}

fn load_first(candidates: &[PathBuf]) -> Result<Vec<u8>, CookError> {
    for path in candidates {
        if path.exists() {
            return read_file(path);
        }
    }
    Err(CookError::NotFound {
        what: format!("one of {:?}", candidates.iter().map(|path| path.display().to_string()).collect::<Vec<_>>()),
    })
}

/// Paths under the reference tree — and NO paths at all when no
/// reference was given. An empty `--reference` must not become
/// cwd-relative paths that could match something by accident: with no
/// disc, the disc's copies simply are not candidates.
fn disc_paths(opts: &CookOptions<'_>, rels: &[&str]) -> Vec<PathBuf> {
    if opts.reference.as_os_str().is_empty() {
        return Vec::new();
    }
    rels.iter().map(|rel| opts.reference.join(rel)).collect()
}

/// Locate the level's descriptor, with its chapter stem: the shipped
/// game names a chapter's film exactly after its descriptor
/// (`ZARIA1.DES` ↔ `ZARIA1.IS`), and the film search needs that name.
/// This repository's own records are read FIRST — `originals/des/
/// <NAME>.DES`, vendored one file per record by `ll-cook extract`
/// (J2a), the file named by the record's own key — and the original's
/// `LEVELDES` container answers only what is not carried here, which is
/// a fallback and says so.
fn find_level(opts: &CookOptions<'_>) -> Result<(String, des::LevelDes), CookError> {
    if let Some(found) = find_vendored_level(opts) {
        return found;
    }
    log::warn!(
        "{} is not one of this repository's records: reading its descriptor from {}",
        opts.level,
        if opts.reference.as_os_str().is_empty() {
            "no reference tree — pass --reference, or vendor the record with `ll-cook extract`"
        } else {
            "the reference tree"
        },
    );
    let candidates = disc_paths(opts, &["LEO/LEVELDES", "LEO_HDD/LEVELDES"]);
    let des_raw = load_first(&candidates)?;
    let des_c = Container::parse(&des_raw).map_err(fmt_err("LEVELDES"))?;
    find_level_des(&des_c, opts.level)
}

/// The descriptor among the records this repository carries, matched by
/// its own `dir=` line. `None` means "no such record here" — including
/// when there is no record directory at all, which is the same answer.
fn find_vendored_level(opts: &CookOptions<'_>) -> Option<Result<(String, des::LevelDes), CookError>> {
    let dir = opts.originals.join("des");
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|cause| cause.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("des")))
        .collect();
    files.sort();
    for path in files {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let bytes = match read_file(&path) {
            Ok(bytes) => bytes,
            Err(cause) => return Some(Err(cause)),
        };
        let Ok(parsed) = des::LevelDes::parse(&decode_text(&bytes)) else { continue };
        if parsed.get("dir").is_some_and(|dir_value| dir_value.eq_ignore_ascii_case(opts.level)) {
            return Some(Ok((stem, parsed)));
        }
    }
    None
}

/// The same answer from the original's `LEVELDES` container.
fn find_level_des(des_c: &Container<'_>, level: &str) -> Result<(String, des::LevelDes), CookError> {
    for slot in des_c.slots().iter().filter(|slot| slot.id == 1) {
        let name = slot.name.clone().unwrap_or_default();
        let is_des = name.to_ascii_lowercase().ends_with(".des");
        if !is_des {
            continue;
        }
        let text = decode_text(payload(des_c, slot)?);
        let Ok(parsed) = des::LevelDes::parse(&text) else { continue };
        if parsed.get("dir").is_some_and(|dir_value| dir_value.eq_ignore_ascii_case(level)) {
            let stem = name[..name.len() - 4].to_owned();
            return Ok((stem, parsed));
        }
    }
    Err(CookError::NotFound { what: format!("level descriptor for {level}") })
}

fn parse_point(text: &str) -> Option<PointI32> {
    let (left, top) = text.trim().split_once(',')?;
    Some(PointI32 { left: left.trim().parse().ok()?, top: top.trim().parse().ok()? })
}

/// How far the world goes — the extent the level's OWN records state.
/// ENGINE LAW (2026-12-06, the RAN.01 census answer 2, opening the
/// answer the ENA.03 census answer 1 confirmed): a painted backdrop is
/// what the view draws, never how far the level is. `back_rect=` IS the
/// statement — the rectangle the backdrop covers in world coordinates —
/// and RAN.01 states `back_rect=0,0,28800,400` over a `plan1.pcm`
/// picture 3200 wide: one tile of a nine-tile level. Where a level
/// states one, its walkable records extend it (the `platformy`
/// polylines and the `blokady` faces are the farthest things it says
/// you can stand against); where it states none, the backdrop it was
/// painted on stays the extent — the law ZARIA.01 and ZARIA.02 were
/// accepted under, and the reading that keeps their out-of-world catch
/// lines (`ZARIA_A.PLT` line 46, a floor at y=1500 to x=3000, and
/// `ZARIA_B.PLT` line 25, ending 49 px past a 2240-wide backdrop)
/// outside their worlds, because nothing there states them. The
/// farthest coordinate any of those records name wins, and the
/// `main_back` picture is always a floor: no record cuts a world below
/// what is drawn on it. A `back_rect=` that is present and unreadable
/// is said out loud and treated as no statement — the same safe reading
/// `speed=` takes.
///
/// A wall answers its FACE only, never its length: the depth of a world
/// is what it paints and where its ground line runs, and the catch row
/// (`level.death_line`) is what lives below that. Measured over the
/// twelve staged level trees the same day — the lengths run under the
/// floor everywhere (`RAN.BLK`'s left face is authored `0,450` over a
/// 400-tall level, ENA.03's two faces run 1000 deep under a 574 one,
/// KADMAR.07's to 770 and KARA.07's to 1005), so taking them would
/// silently deepen four accepted worlds and move the row that catches
/// what falls.
fn the_levels_own_extent(
    level_des: &des::LevelDes,
    painted: SizeU32,
    ground: &[Vec<PointI32>],
    walls: &[Blockade],
) -> SizeU32 {
    let Some(rect) = level_des.get("back_rect").filter(|rect| !rect.trim().is_empty()) else {
        return painted;
    };
    let Some((right, bottom)) = parse_rect(rect) else {
        log::warn!("{rect} states no readable extent: the level keeps the backdrop it was painted on");
        return painted;
    };
    let mut width = painted.width.max(right);
    let mut height = painted.height.max(bottom);
    for point in ground.iter().flatten() {
        width = width.max(point.left.max(0) as u32);
        height = height.max(point.top.max(0) as u32);
    }
    for wall in walls {
        width = width.max(wall.left.max(0) as u32);
    }
    SizeU32 { width, height }
}

/// A descriptor rectangle `left,top,right,bottom` — `back_rect=` and the
/// other `.DES` boxes are written this way — as the far coordinates it
/// states. Negative ones hold no edge, so they read as 0.
fn parse_rect(text: &str) -> Option<(u32, u32)> {
    let mut numbers = text.split(',').map(|value| value.trim().parse::<i64>());
    let (Some(_left), Some(_top), Some(right), Some(bottom)) =
        (numbers.next()?.ok(), numbers.next()?.ok(), numbers.next()?.ok(), numbers.next()?.ok())
    else {
        return None;
    };
    Some((right.max(0) as u32, bottom.max(0) as u32))
}

/// The level's authored backdrop scroll speeds: LEVELDES `speed=` holds
/// one `x,y` percent per `tlo` layer, `;`-separated and in the same
/// order (`39,40;85,66;100,100` for ZARIA.01 — the far layer creeps,
/// the middle layer drifts sideways faster than up, and the main
/// backdrop moves with the world). Percent of the world's own pace;
/// a missing or broken entry scrolls at 100, the safe reading.
fn parse_scroll(text: &str) -> Vec<[u32; 2]> {
    text.split(';')
        .map(|pair| pair.trim())
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let nums: Vec<u32> = pair.split(',').map(|value| value.trim().parse::<u32>().unwrap_or(100)).collect();
            match nums.as_slice() {
                // One number means both axes; none means the world's pace.
                [x] => [*x, *x],
                [x, y, ..] => [*x, *y],
                _ => [100, 100],
            }
        })
        .collect()
}

fn bake_palette(etapy_hd: &Container<'_>, level: &str, level_des: &des::LevelDes) -> Result<pal::Palette, CookError> {
    let record = find_record(etapy_hd, level, level_des.get("paleta").unwrap_or(""))?;
    pal::parse(payload(etapy_hd, &record)?).map_err(fmt_err("paleta"))
}

/// Bake every `tlo=` background in list order; z-order follows the list.
/// Returns the `main_back` picture's size: the floor of the world's
/// extent (`the_levels_own_extent`), not the extent itself. Every colour
/// these pictures stand is counted into `backdrop` as they are baked —
/// the same pass, the same bytes — because that census, and no opinion,
/// is what says whether this level's own interface digits would be
/// readable on it (`interface_colour`, `bake_hud`).
#[allow(clippy::too_many_arguments)] // the level's own art roots, its palette, and the two outputs this pass writes
fn bake_layers(
    opts: &CookOptions<'_>,
    level_dir: &Path,
    etapy_cd: &Container<'_>,
    etapy_hd: &Container<'_>,
    level_des: &des::LevelDes,
    palette: &pal::Palette,
    backdrop: &mut crate::interface_colour::Backdrop,
    manifest: &mut Manifest,
) -> Result<SizeU32, CookError> {
    let tlo = level_des.get("tlo").unwrap_or("");
    let main_back: usize = level_des.get("main_back").and_then(|value| value.trim().parse().ok()).unwrap_or(0);
    let scroll = parse_scroll(level_des.get("speed").unwrap_or(""));
    let mut world = SizeU32 { width: 0, height: 0 };

    for (layer_number, spec) in tlo.split(',').map(|spec| spec.trim()).filter(|spec| !spec.is_empty()).enumerate() {
        let found = find_record(etapy_cd, opts.level, spec).or_else(|_| find_record(etapy_hd, opts.level, spec))?;
        let bytes = payload(etapy_cd, &found).or_else(|_| payload(etapy_hd, &found))?;

        let stem = spec.rsplit_once('.').map_or(spec, |(spec, _)| spec).to_ascii_lowercase();
        let (width, height, rgba) = match spec.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
            "pcx" => {
                let img = pcx::PcxImage::decode(bytes).map_err(fmt_err(spec))?;
                let own_pal: Vec<[u8; 3]> = img.palette.as_chunks::<3>().0.to_vec();
                (img.width, img.height, bake_rgba(&img.indices, None, &own_pal))
            }
            "pcm" => {
                let layer = pcm::PcmLayer::decode(bytes).map_err(fmt_err(spec))?;
                (layer.width, layer.height, bake_rgba(&layer.indices, Some(&layer.painted), &pal_rgb(palette)))
            }
            other => {
                return Err(CookError::Format {
                    what: spec.to_owned(),
                    message: format!("unknown layer type .{other}"),
                });
            }
        };

        let rel = format!("layers/{stem}.png");
        backdrop.paint_rgba(&rgba);
        write_png(&level_dir.join(&rel), width, height, &rgba)?;
        manifest.layers.push(BakedLayer {
            name: stem,
            depth: layer_number as i32,
            png: rel,
            size: SizeU32 { width: width as u32, height: height as u32 },
            scroll: scroll.get(layer_number).copied().unwrap_or([100, 100]),
        });
        if layer_number == main_back {
            world = SizeU32 { width: width as u32, height: height as u32 };
        }
    }
    if world.width == 0 || world.height == 0 {
        return Err(CookError::Format {
            what: "main_back".into(),
            message: "main backdrop layer missing or empty".into(),
        });
    }
    Ok(world)
}

pub(crate) fn pal_rgb(palette: &pal::Palette) -> Vec<[u8; 3]> {
    palette.rgb.to_vec()
}

pub(crate) fn bake_rgba(indices: &[u8], mask: Option<&[u8]>, palette: &[[u8; 3]]) -> Vec<u8> {
    let mut out = vec![0u8; indices.len() * 4];
    for (pixel_index, &palette_index) in indices.iter().enumerate() {
        if mask.is_some_and(|mask| mask[pixel_index] == 0) {
            continue;
        }
        let [red, green, blue] = palette[palette_index as usize];
        out[pixel_index * 4..pixel_index * 4 + 4].copy_from_slice(&[red, green, blue, 255]);
    }
    out
}

pub(crate) fn write_png(path: &Path, width: usize, height: usize, rgba: &[u8]) -> Result<(), CookError> {
    std::fs::create_dir_all(path.parent().unwrap_or(path))
        .map_err(|cause| CookError::Io { path: path.parent().unwrap_or(path).display().to_string(), source: cause })?;
    image::save_buffer_with_format(
        path,
        rgba,
        width as u32,
        height as u32,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(|cause| CookError::Image { path: path.display().to_string(), source: cause })
}

/// Bake sprite sheets for every SEQ stem the .MOV state machine references,
/// plus one timeline per state that plays a sheet.
/// Everything the sprite bakers need that is shared across levels and
/// stages: both ANIMACJE trees (CD art, HD scripts) and the level
/// palette. Bundling it keeps the bake functions under the argument
/// limit instead of growing signatures every time a stage needs one more.
struct BakeCtx<'a> {
    opts: &'a CookOptions<'a>,
    level_dir: &'a Path,
    anim_cd: &'a Container<'a>,
    anim_hd: &'a Container<'a>,
    palette: Vec<[u8; 3]>,
}

impl<'a> BakeCtx<'a> {
    fn new(
        opts: &'a CookOptions<'a>,
        level_dir: &'a Path,
        anim_cd: &'a Container<'a>,
        anim_hd: &'a Container<'a>,
        palette: &pal::Palette,
    ) -> Self {
        Self { opts, level_dir, anim_cd, anim_hd, palette: pal_rgb(palette) }
    }
}

#[allow(clippy::too_many_arguments)]
// Baking every `.SEQ` of the level in one pass: art is looked up in
// the CD tree first and the HD tree after, the palette is resolved
// once, and the rest frame of each loop stays first
// (docs/asset-pipeline.md, "The pipeline's laws").
#[allow(clippy::too_many_lines)]
fn bake_animations(
    ctx: &BakeCtx<'_>,
    level_des: &des::LevelDes,
    sheets: &mut BTreeMap<String, usize>,
    sheet_list: &mut Vec<SpriteSheet>,
    timelines: &mut Vec<StateTimeline>,
    poses: &mut BTreeMap<String, Vec<(i32, i32)>>,
) -> Result<(), CookError> {
    // `lew=Class,LeafBlock,Script.MOV,Script.DES` — the leaf table names
    // the hero's own art tables.
    let lew = level_des.get("lew").unwrap_or("");
    let fields: Vec<&str> = lew.split(',').map(str::trim).collect();
    let leaf = fields[1].to_lowercase();
    let script_name = fields.get(2).copied().unwrap_or("lew.mov");
    let mov_rec = find_record(ctx.anim_hd, ctx.opts.level, script_name)?;
    let script = mov::parse(&decode_text(payload(ctx.anim_hd, &mov_rec)?)).map_err(fmt_err(script_name))?;

    // The states this record declares. A `TARGET(ROW)=COND` line is only
    // a hand-off when TARGET is one of them: `[A_DRAP]`'s `time=350`
    // reaches the parser as a line whose target is `time`, and that is a
    // property of the state, not a state it hands to.
    for (state, mstate) in &script.states {
        let Some(stem) = mstate.seq.as_deref().map(str::to_lowercase) else { continue };
        if mstate.frames.is_empty() {
            continue;
        }
        let sheet_idx = match sheets.get(&stem) {
            Some(index) => *index,
            None => {
                let sheet = bake_sheet(ctx, &leaf, &stem, &stem, poses)?;
                sheet_list.push(sheet);
                let index = sheet_list.len() - 1;
                sheets.insert(stem.clone(), index);
                index
            }
        };
        let frame_count = sheet_list[sheet_idx].frames.len();
        // NOTE: unlike object scripts (see `object_timeline`), the lion's
        // `0,duration` pacing rows are dropped here: the hero's timing is
        // separately tuned and window-verified (`lion` module), not fed
        // by the row clock, so the authored holds must not change it.
        let mut timeline: Vec<(usize, u32)> = Vec::new();
        // An `m dx,dy` word on a frame row moves the BODY while that row's
        // art is drawn. Kept with the row it belongs to: `A_KILOF`, the
        // pickaxe climb, is the only lion state that writes one, and its
        // whole climb is those words (`10,300,m 9,-40`).
        let mut moves: Vec<(usize, i32, i32)> = Vec::new();
        let mut loops: Vec<(usize, usize)> = Vec::new();
        // ATC_ON arms the state's attack, ATC_OFF disarms it; paired as
        // they are written, inclusive. This is how the original lets a
        // hit land — damage flows only through these windows.
        let mut atc: Vec<(usize, usize)> = Vec::new();
        // `smpauto` on a row is the script asking for the sound its
        // `sample=` names, on THAT row: the sword of `[A_FIGHT]` is
        // asked from two rows because the state swings twice, the
        // pickaxe of `[A_KILOF]` from one row the state's own loop
        // reaches twice. See `StateTimeline::sound`.
        let mut asked: Vec<usize> = Vec::new();
        // An `s <stem> <frame>,<dur>` line names the art for its OWN row,
        // which may be a different sheet than the state's `seq=`. Carried
        // as `(row, sheet)` and checked against the sheet it names — see
        // [`StateTimeline::art`]. ZARIA.01's `[A_TO_BOR]` sits down on
        // `idle` and takes up his radio on `borring`; the frames of those
        // five rows were being checked against `idle`, which has more
        // frames than `borring`, so nothing looked wrong and the picture
        // was simply the wrong art.
        let mut art: Vec<(usize, String)> = Vec::new();
        let mut pull: Vec<(usize, f32, f32)> = Vec::new();
        let mut armed: Option<usize> = None;
        for frame in &mstate.frames {
            let Some(frame_index) = frame.frame_index_1based.checked_sub(1) else { continue };
            let frame_index = frame_index as usize;
            // This row's sheet: found or baked exactly like the state's
            // own, because a state that names art the level does not carry
            // is a data error either way.
            let switch = match frame.art_stem.as_deref() {
                Some(stem) => {
                    let stem = stem.to_lowercase();
                    let index = match sheets.get(&stem) {
                        Some(index) => *index,
                        None => {
                            let sheet = bake_sheet(ctx, &leaf, &stem, &stem, &mut BTreeMap::new())?;
                            sheet_list.push(sheet);
                            let index = sheet_list.len() - 1;
                            sheets.insert(stem, index);
                            index
                        }
                    };
                    Some((index, sheet_list[index].name.clone()))
                }
                None => None,
            };
            let frame_count = match switch {
                Some((index, _)) => sheet_list[index].frames.len(),
                None => frame_count,
            };
            if frame_index >= frame_count {
                continue;
            }
            let row = timeline.len();
            if let Some((_, name)) = switch {
                art.push((row, name));
            }
            if asks_for_its_sound(&frame.directives) {
                asked.push(row);
            }
            if let Some(mv) = commanded_move(&frame.directives) {
                moves.push((row, mv.0, mv.1));
            }
            if let Some(pl) = commanded_pull(&frame.directives) {
                pull.push((row, pl.0, pl.1));
            }
            if let Some(to) = loop_target(&frame.directives, row) {
                loops.push((row, to));
            }
            for directive in &frame.directives {
                if directive.eq_ignore_ascii_case("ATC_ON") {
                    armed.get_or_insert(row);
                } else if directive.eq_ignore_ascii_case("ATC_OFF")
                    && let Some(from) = armed.take()
                {
                    atc.push((from, row));
                }
            }
            timeline.push((frame_index, frame.duration_ms));
        }
        // An attack armed but never disarmed stays armed to the state's
        // last row — that is what the script wrote, and the original's
        // getter reads the window open until the state ends.
        if let Some(from) = armed {
            atc.push((from, timeline.len() - 1));
        }
        // A loop that jumps past the rows this state actually has is
        // dropped with the rest of what the sheet cannot draw.
        loops.retain(|&(_, to)| to < timeline.len());
        // The hand-offs the state's own lines name — `A_FIGHT_END(1)
        // =AC_BREAK_NEXT`, `A_FG_PACKA(x)=K_FIRE` — in the order the
        // record wrote them. Which state an attack hands to, and which
        // key keeps it running, is the record's business: the packa's
        // answer is not the machete's.
        let transitions: Vec<(String, Option<String>, String)> =
            mstate.transitions.iter().filter(|(target, _, _)| script.states.contains_key(target)).cloned().collect();
        // A line that draws no art but writes a directive is the script
        // speaking to the object, not to the animator: `0,0,pos 1020,692`
        // places the body, `0,0,ldir` turns it. Kept verbatim, in the
        // order they appear; the `0,400` rows without a directive stay
        // dropped with the rest of the hero's authored holds.
        let commands: Vec<String> = mstate
            .frames
            .iter()
            .filter(|frame| frame.frame_index_1based == 0 && !frame.directives.is_empty())
            .map(|frame| frame.directives.join(",")) // the parser split on ',': put it back
            .collect();
        if !timeline.is_empty() {
            timelines.push(StateTimeline {
                state: state.clone(),
                sheet: sheet_list[sheet_idx].name.clone(),
                timeline,
                art,
                commands,
                moves,
                loops,
                transitions,
                pull,
                atc,
                // A state with no `sample=` asks for nothing, whatever
                // its rows say; one that names a sound and writes no
                // `smpauto` row keeps an empty list, which the game
                // reads as "ask it at the first row".
                sound: mstate.sample.map(|sample| (sample, asked)),
                time: mstate.time,
                // The `F`/`T`/`G` the state's header commands, carried
                // like an object script's — the ride runs by them and
                // the RAN.01 census answer 5 forbids inventing a gait
                // the record already wrote (`FORMAT_VERSION` 43).
                physics: match (mstate.f, mstate.t, mstate.g) {
                    (Some(accel), Some(cap), Some(gravity)) => Some(ObjectPhysics {
                        accel: [accel[0] as f32, accel[1] as f32],
                        cap: [cap[0] as f32, cap[1] as f32],
                        gravity: [gravity[0] as f32, gravity[1] as f32],
                    }),
                    _ => None,
                },
            });
        }
    }
    Ok(())
}

/// The row a `GOTO n` / `GOTO_REL n` / `GOTOREL n` word jumps back to, as
/// an index into the rows kept here. The absolute spelling numbers its
/// rows from 1. A relative word counts back from the row that wrote it:
/// `[A_DEAD]` of `SEP.MOV` ends `-12,400,GOTO_REL -3`, which names its
/// own last four rows — the bird hanging under its parachute, over and
/// over, and NOT the standing and tumbling rows before them. ENGINE
/// READING of the spellings: the shipped scripts write all three and never
/// disagree about which row is meant, and a negative number cannot name a
/// row from 1.
fn loop_target(directives: &[String], current: usize) -> Option<usize> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "GOTO" && head != "GOTO_REL" && head != "GOTOREL" {
        return None;
    }
    let target: i64 = rest.trim().parse().ok()?;
    if target > 0 { (target as usize).checked_sub(1) } else { current.checked_sub((-target) as usize) }
}

/// The `m dx,dy` a frame row commands the body, when it writes one. The
/// `.MOV` parser splits a frame line on commas, so the word's two numbers
/// arrive as two directive pieces (`"m 9"`, `"-40"`): put them back the
/// way `commands` does.
fn commanded_move(directives: &[String]) -> Option<(i32, i32)> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "m" {
        return None;
    }
    let (dx, dy) = rest.split_once(',')?;
    Some((dx.trim().parse().ok()?, dy.trim().parse().ok()?))
}

/// The `FC dx,dy` word on a frame row: the state's request on the
/// engine's PULL channel, kept with the row that wrote it (see
/// `StateTimeline::pull`). Same comma-split shape as `m`.
fn commanded_pull(directives: &[String]) -> Option<(f32, f32)> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "FC" {
        return None;
    }
    let (dx, dy) = rest.split_once(',')?;
    Some((dx.trim().parse().ok()?, dy.trim().parse().ok()?))
}

/// The text of every object-placement list the level's DES names
/// (`animacje=`, `zwierzaki=`, `ani_plat=`), in the order the DES names
/// them, each with the CELL it is: its position in that key's comma
/// list, counting the `none` placeholders as cells. Both the placements
/// and the region lines live in these records.
///
/// The cell number is not cosmetic: it is what says which parallax
/// plane the cell's objects ride (`plane_for_cell`, the level's own
/// `plany=` line). A list that is one bare `none` is the game's own
/// "nothing here" keyword and has no cells at all.
fn placement_list_texts(etapy_hd: &Container<'_>, level: &str, level_des: &des::LevelDes) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for key in ["animacje", "zwierzaki", "ani_plat"] {
        let list = level_des.get(key).unwrap_or("").trim().to_owned();
        if list.is_empty() || list.eq_ignore_ascii_case("none") {
            continue;
        }
        for (cell, list_name) in list.split(',').map(str::trim).enumerate() {
            if list_name.is_empty() || list_name.eq_ignore_ascii_case("none") {
                continue; // a cell the level leaves empty still counts
            }
            let Ok(rec) = find_record(etapy_hd, level, list_name) else {
                continue; // list not present for this level
            };
            match payload(etapy_hd, &rec) {
                Ok(payload) => out.push((cell, decode_text(payload))),
                Err(cause) => log::warn!("{key} cell {cell} ({list_name}) for {level}: {cause}"),
            }
        }
    }
    out
}

/// Which `tlo` layer a placement cell rides, from the level's
/// `plany=` line: one `|`-separated spec per layer, in `tlo` order,
/// read as a program where each `A` in order names the next cell of
/// every placement key. The cell rides the number of `|` before its
/// `A`; when the `A`s run out it rides the last layer. That is how the
/// level itself says the background snake in `ANI3.DES` (cell 0 of
/// ZARIA.01's `animacje=`) belongs to the mid plan, while the animals
/// in `ZWIERZ1.DES` belong to the world.
fn plane_for_cell(plany: &str, cell: usize) -> usize {
    let mut pipes = 0usize;
    let mut seen = 0usize;
    for ch in plany.chars() {
        match ch {
            '|' => pipes += 1,
            'A' => {
                if seen == cell {
                    return pipes;
                }
                seen += 1;
            }
            _ => {}
        }
    }
    pipes
}

/// Carry the level's region lines (`DRECT,…`) into the manifest, token
/// and coordinates verbatim. ZARIA.01's is the box its lion scripts put
/// every state on — walk, jump, fall — as the entry condition
/// `AC_DRECT`, i.e. "the water": the authored dive starts when the
/// ground query FAILS inside it, so no water physics is involved.
fn bake_regions(etapy_hd: &Container<'_>, level: &str, level_des: &des::LevelDes) -> Vec<Region> {
    let mut out = Vec::new();
    for (_, text) in placement_list_texts(etapy_hd, level, level_des) {
        for region in objects::parse_regions(&text) {
            out.push(Region { kind: region.kind, rect: region.rect });
        }
    }
    out
}

/// The walls of the file the level's `blokady=` entry names, records
/// verbatim. Resolved through the same level block as `platformy=`, which
/// is how the original resolves it too.
fn bake_walls(etapy_hd: &Container<'_>, level: &str, level_des: &des::LevelDes) -> Result<Vec<Blockade>, CookError> {
    let Some(name) = level_des.get("blokady") else {
        return Ok(Vec::new());
    };
    let Ok(rec) = find_record(etapy_hd, level, name) else {
        log::warn!("blokady {name} not found for {level}: no authored walls");
        return Ok(Vec::new());
    };
    let text = decode_text(payload(etapy_hd, &rec)?);
    let walls = blk::parse(&text).map_err(fmt_err("blokady"))?;
    Ok(walls
        .into_iter()
        .map(|blockade| Blockade { left: blockade.face, top: blockade.top, length: blockade.length })
        .collect())
}

/// The ceilings of the file the level's `sufity=` entry names, records
/// verbatim. The levels that name `none.des` name a real record — the
/// number 0 — and carry nothing; only a name the block does not hold
/// says so at warn, as every record-not-found fallback does.
fn bake_ceilings(etapy_hd: &Container<'_>, level: &str, level_des: &des::LevelDes) -> Result<Vec<Ceiling>, CookError> {
    let Some(name) = level_des.get("sufity") else {
        return Ok(Vec::new());
    };
    let Ok(rec) = find_record(etapy_hd, level, name) else {
        log::warn!("sufity {name} not found for {level}: no authored ceilings");
        return Ok(Vec::new());
    };
    let text = decode_text(payload(etapy_hd, &rec)?);
    let ceilings = suf::parse(&text).map_err(fmt_err("sufity"))?;
    Ok(ceilings.into_iter().map(|roof| Ceiling { left: roof.left, top: roof.top, width: roof.width }).collect())
}

/// The module the level's `muzyka=` names, copied VERBATIM into the
/// bundle — the same law every shipped sound obeys: what plays it is
/// the game, and a `.MOD` is a program, not a baked asset. What the
/// game's module player (`ll_format::modmusic`) will make of it is not
/// decided here; the bytes are carried exactly as the archive holds
/// them, and the parse below only says so out loud at bake time.
fn bake_music(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    level: &str,
    name: &str,
) -> Result<Option<MusicTrack>, CookError> {
    let stored = name.to_lowercase();
    bake_music_as(level_dir, sound_c, level, name, &stored)
}

/// The same copy, under a name the GAME asks by rather than the
/// archive's own — which is what the death tune needs (see
/// [`death_tune`]): no descriptor names it, so the bundle carries it by
/// its role.
fn bake_music_as(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    level: &str,
    name: &str,
    stored: &str,
) -> Result<Option<MusicTrack>, CookError> {
    let Some(sounds) = sound_c else {
        log::warn!("{level} names music {name} but no SOUND archive was given: no music");
        return Ok(None);
    };
    let Some(slot) = sounds.find(name) else {
        log::warn!("{level} names music {name}; the SOUND archive has no such record");
        return Ok(None);
    };
    let bytes = payload(sounds, slot)?;
    match modmusic::Module::parse(bytes) {
        Ok(module) => log::info!(
            "{level} music: {name} — {} channels, {} positions, {} pattern slots",
            module.channels,
            module.positions.len(),
            module.patterns
        ),
        Err(cause) => log::warn!("{level} music: {name} is not a readable module ({cause})"),
    }
    let music_dir = level_dir.join("music");
    std::fs::create_dir_all(&music_dir)
        .map_err(|cause| CookError::Io { path: music_dir.display().to_string(), source: cause })?;
    write_bytes(&music_dir.join(stored), bytes)?;
    Ok(Some(MusicTrack { name: stored.to_string(), file: format!("music/{stored}") }))
}

/// The tune a chapter plays when a life is lost. NOTHING in the level
/// data names it: no `.DES` key carries it, and the lion's `A_DEAD`
/// writes no `sample=` in ANY shipped level — while every animal's
/// `A_DEAD` does. What identifies it is the archive's own gap: beside
/// the tunes levels DO name with `muzyka=` sit ones NO level names, and
/// they are one per chapter — `SADESDEA`, `TUNGADEA`, `KARADE`,
/// `LONADE`, `KADMDEAD`, `K2DEAD`, `ENA2ED`, and RAN's own `RAN1`,
/// the record that gap leaves over once the two screen tunes and the
/// chapter-less common tune are set aside. The census that says so, and
/// what the user's word asked, is where the table lives.
///
/// The death tune of this level, chosen by the law file (`bake_laws`),
/// copied verbatim into `music/death.mod`. The law's own history — the
/// chapter tunes, what the user heard — is documented there too.
fn bake_death_music(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    level: &str,
    laws: &crate::bake_laws::BakeLaws,
) -> Result<Option<MusicTrack>, CookError> {
    let tune = laws.tune_for(level);
    bake_music_as(level_dir, sound_c, level, tune, "death.mod")
}

/// The cutscene films that frame this level, copied VERBATIM into the
/// bundle — the same law as every sound and the music module: what
/// plays a film is the game (`ll_format::is` + its own player), and
/// the parse below only says out loud at bake time what the game will
/// be asked to play.
///
/// WHICH films and WHEN is not a record: nothing in the data names or
/// orders a film. It is the shipped game's own naming read honestly —
/// the film carrying a level's own name (`ZARIA1.DES` ↔ `ZARIA1.IS`)
/// is that level's ENDING, its decoded frames being the SEP carrying
/// the lion away over the jungle — and the user's asked scope of
/// 2026-11-30: a level ends with that flight (`KONIEC` ends the GAME,
/// which this build does not reach). A first pass put the named film
/// at the level's start; the user's eye at the original corrected it
/// (the start is the green title card — see [`bake_title`]). A film
/// no tree carries is a warning, not a failure: the level still cooks,
/// and the game frames it with nothing.
fn bake_films(level_dir: &Path, opts: &CookOptions<'_>, chapter: &str) -> Result<Vec<Film>, CookError> {
    let wanted = [(FILM_LEVEL_END, chapter.to_owned()), (FILM_GAME_END, "KONIEC".to_owned())];
    let films_dir = level_dir.join("films");
    let mut out = Vec::new();
    for (role, stem) in wanted {
        let upper = format!("{}.IS", stem.to_ascii_uppercase());
        let mut candidates = vec![opts.data.join(&upper)];
        candidates.extend(disc_paths(opts, &[&format!("LEO/{upper}"), &format!("LEO_HDD/{upper}")]));
        let Some(path) = candidates.iter().find(|plane| plane.exists()) else {
            log::warn!("{} carries no film {upper}: the game frames it with nothing", opts.level);
            continue;
        };
        let bytes = read_file(path)?;
        match is::Stream::parse(&bytes).and_then(|stream| stream.decode()) {
            Ok(film) => {
                let holds: u64 = film.frames.iter().map(|plane| u64::from(plane.hold)).sum();
                log::info!(
                    "{upper}: {} presented frames over {} s of audio clock, {} channels",
                    film.frames.len(),
                    holds as f64 / 70.0,
                    film.channels,
                );
            }
            Err(cause) => log::warn!("{upper}: not a readable cutscene ({cause})"),
        }
        std::fs::create_dir_all(&films_dir)
            .map_err(|cause| CookError::Io { path: films_dir.display().to_string(), source: cause })?;
        let stored = stem.to_ascii_lowercase();
        write_bytes(&films_dir.join(format!("{stored}.is")), &bytes)?;
        out.push(Film { name: stored.clone(), file: format!("films/{stored}.is"), role: role.to_owned() });
    }
    Ok(out)
}

/// The green title card the original shows before a level begins (the
/// user, 2026-11-30: "at begginig should be green titles with name of
/// level like in orginal"). It is authored, and it is a STILL, not a
/// film: the level's own `ETAPY` block carries it as `<chapter stem>.PCX`
/// — ZARIA.01 carries `ZARIA1.PCX`, "ZARIA I pierwsze kroki" in green
/// on blue, 320×200, the original's whole picture. The cook decodes it
/// like every other `.PCX` (8-bit indexed, its own embedded palette)
/// and writes it to the bundle; the game holds it in front of the
/// window for a short beat before the level speaks. A level that
/// carries no title card is a warning, not a failure — the same law
/// as the films: the level cooks, and the game opens it with nothing.
fn bake_title(
    level_dir: &Path,
    opts: &CookOptions<'_>,
    etapy_cd: &Container<'_>,
    etapy_hd: &Container<'_>,
    chapter: &str,
) -> Result<Option<TitleCard>, CookError> {
    let upper = format!("{chapter}.PCX");
    let Ok(found) = find_record(etapy_cd, opts.level, &upper).or_else(|_| find_record(etapy_hd, opts.level, &upper))
    else {
        log::warn!("{} carries no title card {upper}: the game opens it with nothing", opts.level);
        return Ok(None);
    };
    let bytes = payload(etapy_cd, &found).or_else(|_| payload(etapy_hd, &found))?;
    let img = pcx::PcxImage::decode(bytes).map_err(fmt_err(&upper))?;
    // The card is indexed into the game's OWN screen palette, and
    // index 0 is that screen's black — the recovered menu DAC (the
    // reference's `ll_menu_dac.h`: "idx 1 = near-black key", index 0
    // captured as 0x000000) and the original's own title screen both
    // say so (the user's screenshot of it, 2026-11-30: black behind
    // the green name, no blue anywhere). The file's own entry 0 reads
    // pure blue — an authoring key never shown, the blue stands for
    // "the screen behind me". Everything from entry 1 up bakes
    // straight through: the card's greens match that recovered DAC
    // two steps at a time. So bake the key as the black it shows.
    let mut own_pal: Vec<[u8; 3]> = img.palette.as_chunks::<3>().0.to_vec();
    own_pal[0] = [0, 0, 0];
    let rgba = bake_rgba(&img.indices, None, &own_pal);
    let rel = "title/title.png";
    write_png(&level_dir.join(rel), img.width, img.height, &rgba)?;
    log::info!("the title card {upper}: {}x{} cooked to {rel}", img.width, img.height);
    Ok(Some(TitleCard { name: chapter.to_ascii_lowercase(), png: rel.to_owned() }))
}

/// The level's own sound list, resolved to real samples, plus the music
/// track its descriptor names.
///
/// `sample=` names a list file the level's own `ETAPY` block carries
/// (`SAMPLE.DES`; KADMAR.07 writes its variant as `SAMPLE.LST`). Its row
/// order IS the index every authored `sample=N` on a placement addresses —
/// which is how ZARIA.01's `KORONA` placements mean `korona.wav` and its
/// `SURPRISE` boxes mean `surprise.wav`. Each row's second number is the
/// rate to play the file AT, and the samples live in the CD `SOUND`
/// archive under the same name. Every file is copied VERBATIM into the
/// bundle — it is already plain PCM, playable as it stands — and its
/// `fmt ` is read once here, so the engine never has to guess a width or
/// a rate.
///
/// A level that names no list, names one it does not carry, or ships no
/// `SOUND` archive has no sounds: the level is unchanged, not broken.
fn bake_sounds(
    level_dir: &Path,
    sound_c: Option<&Container<'_>>,
    etapy_hd: &Container<'_>,
    level: &str,
    level_des: &des::LevelDes,
) -> Result<(Vec<SoundEvent>, Option<MusicTrack>), CookError> {
    let music = match level_des.get("muzyka") {
        Some(name) => bake_music(level_dir, sound_c, level, name)?,
        None => None,
    };
    // `sample=none` is the authored word for "this level has no sounds",
    // the same keyword `belka=none` carries — JUNCTION.DES writes both,
    // lines 12 and 19 — and the law is the one §The pipeline's laws of
    // docs/asset-pipeline.md states: a key whose value is the keyword
    // `none` names no record, so nothing is looked for and nothing is
    // missing to warn about. Only the hub writes it; every level names a
    // real list.
    let Some(list_name) = level_des.get("sample").filter(|name| !name.eq_ignore_ascii_case("none")) else {
        return Ok((Vec::new(), music));
    };
    let Some(sounds) = sound_c else {
        log::warn!("{level} names {list_name} but no SOUND archive was given: no sounds");
        return Ok((Vec::new(), music));
    };
    let Ok(rec) = find_record(etapy_hd, level, list_name) else {
        log::warn!("sample list {list_name} not found for {level}: the level has no sounds");
        return Ok((Vec::new(), music));
    };
    let text = decode_text(payload(etapy_hd, &rec)?);
    let sound_dir = level_dir.join("sounds");
    std::fs::create_dir_all(&sound_dir)
        .map_err(|cause| CookError::Io { path: sound_dir.display().to_string(), source: cause })?;
    let list_label = rec.name.clone().unwrap_or_else(|| "sample list".into());
    let mut out = Vec::new();
    let mut written: BTreeSet<String> = BTreeSet::new();
    for (index, line) in text.lines().map(str::trim).filter(|line| !line.is_empty()).enumerate() {
        let mut fields = line.split(',').map(str::trim);
        let name = fields.next().filter(|field| !field.is_empty());
        let rate = fields.next().filter(|field| !field.is_empty());
        let (Some(name), Some(rate)) = (name, rate) else {
            log::warn!("{level} sample row {index}: {line:?} is not `name,rate`");
            continue;
        };
        let Some(slot) = sounds.find(name) else {
            log::warn!("{list_label} names {name}; the SOUND archive has no such record");
            continue;
        };
        let bytes = payload(sounds, slot)?;
        let wave = match wav::Wave::parse(bytes) {
            Ok(wave) => wave,
            Err(cause) => {
                log::warn!("{name} ({level} sample {index}) is not a readable WAV: {cause}");
                continue;
            }
        };
        let play_rate = match rate.parse::<u32>() {
            Ok(rate_value) if rate_value > 0 => rate_value,
            _ => {
                log::warn!(
                    "{level} asks {name} for an unusable rate {rate:?}: playing its own \
                     {} Hz",
                    wave.format.rate
                );
                wave.format.rate
            }
        };
        // The file is copied verbatim — 8-bit unsigned or 16-bit signed
        // PCM mono is what the game plays — under the lowercase name, the
        // convention every baked path here uses. Two rows MAY name one
        // file at different rates (SADES.06 does exactly that with
        // `strzal1.wav`, at 32 000 and 8 200): the row is the index, not
        // the file, so both events exist and the bytes land on disk once.
        let stored = name.to_lowercase();
        if written.insert(stored.clone()) {
            write_bytes(&sound_dir.join(&stored), bytes)?;
        }
        out.push(SoundEvent {
            // Row order IS the index. A text list of dozens of rows: this
            // count cannot approach u32.
            index: index as u32,
            name: stored.clone(),
            file: format!("sounds/{stored}"),
            play_rate,
            format: SoundFormat { bits: wave.format.bits, channels: wave.format.channels, rate: wave.format.rate },
            // A shipped sound is ≤ 300 kB: its frame count cannot
            // approach u32 either.
            frames: wave.frames() as u32,
            duration_s: wave.duration_seconds(),
        });
    }
    Ok((out, music))
}

/// Resolve the level's object-placement lists into world instances:
/// kind, every art state of the object's script (rest loop first), the
/// authored position, and the authored behaviour data (bounds=, scope=,
/// F/T/G physics) that makes creatures walk.
// The level's placement lists resolved into world instances in the
// one order the records give them, with the authored behaviour data
// that makes a creature walk and an attached body hang off its parent
// (docs/asset-pipeline.md, "Level descriptor reference").
#[allow(clippy::too_many_lines)]
fn bake_objects(
    ctx: &BakeCtx<'_>,
    etapy_hd: &Container<'_>,
    level_des: &des::LevelDes,
    sheets: &mut BTreeMap<String, usize>,
    sheet_list: &mut Vec<SpriteSheet>,
    poses: &mut BTreeMap<String, Vec<(i32, i32)>>,
) -> Result<Vec<PlacedObject>, CookError> {
    let mut placements = Vec::new();
    for (cell, text) in placement_list_texts(etapy_hd, ctx.opts.level, level_des) {
        let plane = plane_for_cell(level_des.get("plany").unwrap_or(""), cell);
        placements.extend(objects::parse_placements(&text).into_iter().map(|placed| (plane, placed)));
    }

    // THE LION'S OWN PLACEMENTS. `lew=`'s fourth field names the lion's
    // own descriptor, and it is a placement record (the RAN.01 census,
    // answer 5): RAN's `lewran.des` — carried in the level's own
    // `LEW.RAN` leaf table — is `BAL_RAN,dummy,balon.mov,14520,210`, the
    // balloon his chain walks to and rides. Its lines join the bundle
    // like any other placement. A line whose position is (0,0) is a class
    // of his equipment, not a thing at the world origin — ZARIA's
    // `POCISK,kokos.ani,kokos.mov,0,0` says what his throw IS — the same
    // empty-slot reading the (0,0) pass below already gives an unclaimed
    // bird-record line. A block that carries no such record answers, it
    // is not a hole: that lion carries nothing extra and every state of
    // his comes from the third field's `.MOV` — so this speaks at
    // `debug`, and the clean-cook law stands untouched (the census's
    // honest counts keep the thirteen-target loop at its three film
    // warns). The mount rides the plane the level gives a balloon of its
    // own, or its own kind if the level placed one: it IS one of them.
    let lion_fields: Vec<&str> = level_des.get("lew").unwrap_or("").split(',').map(str::trim).collect();
    let own_record = lion_fields.get(3).copied().filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("none"));
    if let Some(name) = own_record
        && let Ok(record) = find_record(ctx.anim_hd, ctx.opts.level, name)
    {
        let text = decode_text(payload(ctx.anim_hd, &record)?);
        for placed in objects::parse_placements(&text) {
            if placed.left == 0 && placed.top == 0 {
                continue; // a class of his equipment, not a world object
            }
            let plane = placements
                .iter()
                .find(|(_, other)| other.kind.eq_ignore_ascii_case(&placed.kind))
                .or_else(|| placements.iter().find(|(_, other)| other.kind.eq_ignore_ascii_case("BAL")))
                .map_or(0, |(plane, _)| *plane);
            let mut placed = placed;
            placed.lions_own = true;
            placements.push((plane, placed));
        }
    } else if let Some(name) = own_record {
        log::debug!("the lion's own record {name} is not carried: that lion carries nothing extra");
    }

    // Group expansion: `<TOKEN>,x,y,stem.grp` headers place the members
    // written in the `.grp` record (ANIMACJE, leaf table TOKEN) at
    // offsets from the header — how the original places its pickables
    // (ZARIA.01: stick 190,210, pickaxe 2113,350) and its waterfalls
    // (ZWODOSPD 992,610 / 1090,610 / 1190,600).
    let mut expanded = Vec::new();
    for (plane, placed) in placements {
        let Some(grp) = placed.group.clone() else {
            expanded.push((plane, placed));
            continue;
        };
        let found = find_record(ctx.anim_hd, ctx.opts.level, &grp)
            .map(|record| (ctx.anim_hd, record))
            .or_else(|_| find_record(ctx.anim_cd, ctx.opts.level, &grp).map(|record| (ctx.anim_cd, record)));
        let Ok((cont, rec)) = found else {
            log::warn!("group {grp} not found ({} at {},{})", placed.kind, placed.left, placed.top);
            continue;
        };
        let text = decode_text(payload(cont, &rec)?);
        for mut state in objects::parse_placements(&text) {
            state.left += placed.left;
            state.top += placed.top;
            // Remember the header: the members of one group are one
            // authored set (the game removes the whole set together).
            state.from_group = Some((placed.left, placed.top));
            expanded.push((plane, state));
        }
    }
    let placements = expanded;

    let mut script_cache: BTreeMap<(String, String), Option<ObjectScript>> = BTreeMap::new();
    let mut out = Vec::new();
    for (plane, placed) in placements {
        // A scripted (0,0) line no animal's own record claimed: an empty
        // ammo slot, not an object at the world origin. The ones a bird's
        // record DID write come through as that animal's own — placed at
        // the animal, with `attached_to` set (`objects::parse_placements`).
        if placed.left == 0 && placed.top == 0 && matches!(placed.kind.as_str(), "POCISK" | "ZARROW") {
            continue;
        }
        // Field 1 of a placement names the ANIMACJE leaf table; art and
        // scripts resolve inside it (SEP and LICHA both own a MOVE.SEQ).
        let kind_leaf = placed.kind.to_lowercase();
        let script = match (&placed.seq_stem, &placed.mov) {
            (Some(stem), _) => Some(ObjectScript {
                leaf: kind_leaf.clone(),
                states: vec![ObjState {
                    stem: stem.clone(),
                    name: String::new(),
                    lines: Vec::new(),
                    directives: Vec::new(),
                    // A `seq=`-only placement has no script, so no state
                    // header: no `sample=` and no `time=` either.
                    sample: None,
                    time: None,
                    by_x: false,
                    // No script, so no `control=` words: nothing in the
                    // data says this placement is a body.
                    solid: None,
                    gate: None,
                    transitions: Vec::new(),
                    physics: None,
                }],
                physics: None,
            }),
            (None, Some(mov_name)) => match script_cache.get(&(kind_leaf.clone(), mov_name.clone())) {
                Some(hit) => hit.clone(),
                None => {
                    let hit = parse_object_script(ctx, &kind_leaf, mov_name);
                    script_cache.insert((kind_leaf.clone(), mov_name.clone()), hit.clone());
                    hit
                }
            },
            (None, None) => None,
        };
        let Some(script) = script else { continue };

        // Bake every art state of the script; index 0 is the rest state.
        let mut anims = Vec::new();
        for st in &script.states {
            // Leaf-qualify object sheet names: the same stem (move,
            // attack, death…) legitimately exists in several leaves.
            let sheet_name = format!("{}_{}", script.leaf, st.stem);
            let sheet_idx = match sheets.get(&sheet_name) {
                Some(index) => *index,
                None => match bake_sheet(ctx, &script.leaf, &st.stem, &sheet_name, poses) {
                    Ok(sheet) => {
                        let index = sheet_list.len();
                        sheet_list.push(sheet);
                        sheets.insert(sheet_name.clone(), index);
                        index
                    }
                    Err(_) => continue, // art hole: skip this state
                },
            };
            // Retarget to 0-based sheet indices; the authored 0 ("draw
            // nothing") and out-of-range frames are dropped.
            let frame_count = sheet_list[sheet_idx].frames.len();
            let timeline: Vec<(usize, u32, bool)> = object_timeline(&st.lines, frame_count);
            let atc = object_atc(&st.lines, &st.directives, frame_count);
            let loops = object_loops(&st.lines, &st.directives, frame_count);
            let sound = st.sample.map(|sample| (sample, object_asks(&st.lines, &st.directives, frame_count)));
            let launch = object_launch(&st.lines, &st.directives, frame_count);
            let signals = object_gen(&st.lines, &st.directives, frame_count);
            let (frame, mirrored) = timeline
                .iter()
                .find(|(index, _, _)| *index != manifest::NO_ART_FRAME)
                .map_or((0, false), |&(index, _, state)| (index as u32, state));
            anims.push(ObjectAnim {
                state: st.name.clone(),
                sheet: sheet_name,
                frame,
                mirrored,
                timeline,
                atc,
                loops,
                launch,
                sound,
                time: st.time,
                signals,
                by_x: st.by_x,
                solid: st.solid.clone(),
                gate: st.gate.clone(),
                transitions: st.transitions.clone(),
                physics: st.physics,
                contact: None,
            });
        }
        // WHERE each armed state's blow belongs: the row inside its own
        // `ATC_ON`…`ATC_OFF` window whose art is furthest out of the
        // animal's rest pose. The window's first row is the swing under
        // way, not the swing landed.
        if let Some(rest) = poses.get(&rest_pose_key(&anims)).cloned() {
            for anim in anims.iter_mut() {
                anim.contact = contact_row(poses, &rest, anim);
            }
        }
        if anims.is_empty() {
            continue;
        }

        let prop = |name: &str| {
            placed.props.iter().find(|(key, _)| key == name).map(|(_, value)| {
                value.split(',').filter_map(|sample| sample.trim().parse().ok()).collect::<Vec<i32>>()
            })
        };
        // The power-up words are TEXT properties, not number lists, so
        // they do not go through `prop`; and a level that writes them
        // writes them on a box (`power_up`, `PowerUp`).
        let power = power_up(&placed.props);
        // `sample=` is a different thing, and the shape of the data says
        // so: ZARIA.01 writes it on three placements, and the crown's is
        // NOT a power-up record — the crown writes that one word alone.
        // It is an index into the level's own sound list, so the cook
        // keeps it on the placement whatever class wrote it.
        let sound = placement_sound(&placed.props);
        let bounds = prop("bounds")
            .filter(|value| value.len() == 2)
            .map(|value| [value[0].min(value[1]), value[0].max(value[1])]);
        // Authored collision polyline: `x,y` offsets resolved to world.
        let collision = placed
            .props
            .iter()
            .find(|(key, _)| key == "collide")
            .map(|(_, value)| {
                value
                    .split(';')
                    .filter_map(|pt| {
                        let (left, top) = pt.split_once(',')?;
                        Some(PointI32 {
                            left: placed.left + left.trim().parse::<i32>().ok()?,
                            top: placed.top + top.trim().parse::<i32>().ok()?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(PlacedObject {
            kind: placed.kind.clone(),
            pos: PointI32 { left: placed.left, top: placed.top },
            raw: placed.kind.eq_ignore_ascii_case("PICT"),
            collision,
            anims,
            bounds,
            scope: prop("scope").unwrap_or_default(),
            damage: prop("damage").into_iter().flatten().next(),
            energy: prop("energy").into_iter().flatten().next(),
            power,
            sound,
            physics: script.physics,
            group: placed.from_group.map(|(left, top)| PointI32 { left, top }),
            attached_to: placed.attached_to.map(|(left, top)| PointI32 { left, top }),
            plane: Some(plane),
            params: placed.params,
            lions_own: placed.lions_own,
        });
    }
    // Backdrop pictures first so actors draw on top of them.
    out.sort_by_key(|entry| u8::from(!entry.raw));
    Ok(out)
}

/// The sound a placement was authored to make: its own `sample=` word,
/// kept as the index into the level's sound list that it is. Read for
/// EVERY placement, not only the boxes: ZARIA.01 writes it on five, and
/// the word is not always alone — the two tool groups author it on their
/// member lines (`leaf GRABG → KIJ.GRP` / `KILOF.GRP`: `GRABOBJ,kijek.
/// seq,0,0` then `sample=10`, `FKey=3`), the crown writes it alone
/// (`sample=18`, which is why a lone `sample=` is not a power-up
/// record), and the boxes write it among their power-up words
/// (`sample=19`). The row names confirm the reading: 10 is `przedm.wav`
/// — `przedmiot`, "object", the sound of taking a thing off the map —
/// 18 is `korona.wav`, 19 is `surprise.wav`.
fn placement_sound(props: &[(String, String)]) -> Option<u32> {
    props.iter().find(|(key, _)| key == "sample").and_then(|(_, value)| value.trim().parse::<u32>().ok())
}

/// The four power-up words of one placement, kept as the one record the
/// class's property reader reads them as (`PowerUp`: `0x3e5e0` parses
/// `sample=`, `effects=`, `count=`, `div=`, in that order, into four
/// fields of the same object). `None` is a placement that writes none
/// of them — which is every placement in the shipped levels except the
/// 50 `SURPRISE` boxes. One placement writes `sample=` alone and is
/// therefore NOT a box: ZARIA.01's `KORONA`, whose word is a sound
/// (`PlacedObject::sound`, not this record).
///
/// Two of the readings are the original's own defaults, not inventions:
/// a `count=` that is missing is no box at all, a `count=` of 0 or less
/// is a dead box (`0x3e6b6: cmp [obj+0xf2],0` → the pick does nothing),
/// and `div=` absent or ≤ 0 is forced to 1 (`0x3e637`…`0x3e64b`). The
/// letters of `effects=` are kept verbatim, upper-cased, and are not
/// interpreted: what they mean is not readable yet (see
/// `PowerUp::effects`).
fn power_up(props: &[(String, String)]) -> Option<PowerUp> {
    let text = |name: &str| props.iter().find(|(key, _)| key == name).map(|(_, value)| value.trim().to_owned());
    if props.iter().all(|(key, _)| key != "count" && key != "effects") {
        return None;
    }
    Some(PowerUp {
        sample: text("sample").and_then(|value| value.parse().ok()).unwrap_or(0),
        effects: text("effects")
            .unwrap_or_default()
            .chars()
            .filter(|letter| letter.is_ascii_alphabetic())
            .map(|letter| letter.to_ascii_uppercase())
            .collect(),
        // Kept as authored, including 0 and a missing word: the pick
        // verb asks `cmp [obj+0xf2],0` and does NOTHING when the count
        // is gone, so an authored 0 is a dead box and this cooker
        // invents no charges. (`div=` is the one word the original's
        // own reader forces: absent or ≤ 0 becomes 1.)
        count: text("count").and_then(|value| value.parse().ok()).unwrap_or(0),
        div: text("div").and_then(|value| value.parse().ok()).filter(|divisor| *divisor > 0).unwrap_or(1),
    })
}

/// A parsed object script: its art states in document order (the game's
/// own first art state is the rest pose — alphabetical order would pick
/// a worm's A_ATAK over its A_RUN), and the locomotion parameters of
/// its walking (BY_X) state.
#[derive(Clone)]
struct ObjectScript {
    /// Leaf the script (and therefore its art) actually lives in.
    leaf: String,
    states: Vec<ObjState>,
    physics: Option<ObjectPhysics>,
}

/// Authored frame lines of a state: (1-based index, mirror, step).
/// The step is a duration in ms for time-fed states, or a per-frame
/// distance threshold in px when the state is BY_X.
type FrameLines = Vec<(u32, bool, u32)>;

/// Bake authored frame lines into a playable timeline: 1-based indices
/// map to sheet frames; a `0,duration` pacing line becomes a
/// [`manifest::NO_ART_FRAME`] hold (draw nothing new, keep the current
/// picture — every shipped object loop ends with one, e.g. the fish's
/// `0,4400,GOTO 2` rests at its surface-ring frames between leaps);
/// indices outside the sheet are dropped.
fn object_timeline(lines: &FrameLines, frame_count: usize) -> Vec<(usize, u32, bool)> {
    lines
        .iter()
        .filter_map(|(frame, mirrored, duration)| match *frame {
            0 => Some((manifest::NO_ART_FRAME, *duration, *mirrored)),
            frame if (frame as usize) <= frame_count => Some(((frame - 1) as usize, *duration, *mirrored)),
            _ => None,
        })
        .collect()
}

/// Whether a row asks for the sound its state names: the `smpauto` word
/// on it. PR-432's read of the verb table — `smp` plays a row written on
/// the line, `smpauto` plays the `sample=` the state header carries — and
/// every `sample=` in the shipped scripts is paired with a row written
/// this way, so the word is where the sound belongs, not the state's
/// first frame.
fn asks_for_its_sound(directives: &[String]) -> bool {
    directives.iter().any(|directive| directive.eq_ignore_ascii_case("smpauto"))
}

/// The rows of one of these states that ask for its sound, numbered in
/// the COOKED timeline exactly as [`object_atc`] numbers its windows: a
/// word written on a row the sheet cannot draw is a word nobody hears.
/// Empty means the state names a sound and writes no row for it.
fn object_asks(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<usize> {
    let mut rows = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        if asks_for_its_sound(words) {
            rows.push(row);
        }
        row += 1;
    }
    rows
}

/// The attack windows one of these states arms for itself: `ATC_ON`
/// opens a hit, `ATC_OFF` closes it — the same words the lion's states
/// write, and an animal's `A_ATAK` is no different: `PAJAKZ.MOV` ends
/// its `-7,400,ATC_ON` … `-12,400,ATC_OFF` at the last row its spider
/// draws, `NOS.MOV` closes its charge at `-8,400,ATC_OFF`. Rows are
/// numbers in the COOKED timeline, so the words are read off the rows
/// that survive `object_timeline`: a directive written on a row the
/// sheet cannot draw is a word nobody hears. A window the state opens
/// and never closes stays open to its last row, as the lion's does.
fn object_atc(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, usize)> {
    let mut windows = Vec::new();
    let mut armed: Option<usize> = None;
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        for directive in words {
            if directive.eq_ignore_ascii_case("ATC_ON") {
                armed.get_or_insert(row);
            } else if directive.eq_ignore_ascii_case("ATC_OFF")
                && let Some(from) = armed.take()
            {
                windows.push((from, row));
            }
        }
        row += 1;
    }
    if let Some(from) = armed {
        windows.push((from, row.saturating_sub(1)));
    }
    windows
}

/// The row loops one of these states writes for itself: `GOTO n`,
/// `GOTO_REL n`, `GOTOREL n` — the state saying "these rows again". Read
/// off the rows that survive [`object_timeline`], exactly as
/// [`object_atc`] reads its words, so a jump written on a row the sheet
/// cannot draws is a word nobody hears.
fn object_loops(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, usize)> {
    let mut jumps = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        if let Some(to) = loop_target(words, row) {
            jumps.push((row, to));
        }
        row += 1;
    }
    jumps
}

/// The `F dx,dy` words one state writes, each with the row that wrote it
/// — rows numbered the way [`object_timeline`] numbers them, so a row the
/// sheet cannot draw does not move a word off its row. Only the throw
/// word is read here; the state's own `F=`/`T=`/`G=` line is the
/// object's physics and is carried in [`ObjectAnim::physics`].
fn object_launch(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, f32, f32)> {
    let mut flings = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        if let Some((dx, dy)) = commanded_launch(words) {
            flings.push((row, dx, dy));
        }
        row += 1;
    }
    flings
}

/// The `F dx,dy` a frame row writes: the velocity the body takes at that
/// row. The `.MOV` parser splits the line on commas, so the word's two
/// numbers arrive as two directive pieces (`"F 1200"`, `"-300"`) — the
/// same comma-split shape [`commanded_pull`] puts back together.
fn commanded_launch(directives: &[String]) -> Option<(f32, f32)> {
    let joined = directives.join(",");
    let (head, rest) = joined.split_once(' ')?;
    if head != "F" {
        return None;
    }
    let (dx, dy) = rest.split_once(',')?;
    Some((dx.trim().parse().ok()?, dy.trim().parse().ok()?))
}

/// The `GEN <command>` words one state writes, each with the row that
/// wrote it — rows numbered the way [`object_atc`] numbers its windows.
/// The word is the level signalling the engine from inside an animation;
/// its command is carried verbatim and read by the game, exactly as the
/// `WAIT …` gate word is carried for the game to answer. The one this
/// cook found first is ZARIA.02's `[A_DEAD]`: `GEN AC_SHOW_CROWN` on
/// its first row and `GEN AC_XCHG_LEVEL` on its last. The `.MOV`
/// parser splits on commas, so the whole `GEN …` phrase is one piece.
fn object_gen(lines: &FrameLines, directives: &[Vec<String>], frame_count: usize) -> Vec<(usize, String)> {
    let mut signals = Vec::new();
    let mut row = 0usize;
    for (line, words) in lines.iter().zip(directives) {
        if line.0 != 0 && (line.0 as usize) > frame_count {
            continue;
        }
        for directive in words {
            if directive.len() > 4 && directive[..4].eq_ignore_ascii_case("GEN ") {
                signals.push((row, directive[4..].trim().to_string()));
            }
        }
        row += 1;
    }
    signals
}

/// One art state of an object script as parsed from its .MOV.
#[derive(Clone)]
struct ObjState {
    stem: String,
    name: String,
    lines: FrameLines,
    /// The directive words written on each line, in the same order as
    /// `lines` — `ATC_ON`/`ATC_OFF` (the state arming its own attack),
    /// `WAIT …`, `GOTO …`, `I dx,dy`, `smpauto`. Kept apart from the
    /// rows because the rows are re-indexed by `object_timeline` and the
    /// words belong to the row they were written on.
    directives: Vec<Vec<String>>,
    by_x: bool,
    /// The SOLID-family word this state's `control=` writes, verbatim
    /// (`SOLID`, `SEMI_SOLID`, `SOLID2`), `None` when it writes none:
    /// whether the object is a body WHILE IN THIS STATE. Carried as
    /// written because the words differ in what they do — a plain
    /// `SOLID` neither gives way, `SEMI_SOLID` mostly does — and that
    /// difference belongs to the game, not to the cook.
    solid: Option<String>,
    /// First row's WAIT condition ("K_GEN1", "K_NEVER", …), if any.
    gate: Option<String>,
    /// The row of the level's sound list this state names with
    /// `sample=`, if it names one. Paired with the rows that write
    /// `smpauto` when the animation is built — see [`ObjectAnim::sound`].
    sample: Option<u32>,
    /// `time=N` on the state header, verbatim — see [`ObjectAnim::time`].
    time: Option<u32>,
    /// Transition lines (target state, condition), verbatim.
    transitions: Vec<(String, String)>,
    /// This state's own `F`/`T`/`G` words: the physics the object
    /// obeys while it is in this state, which the shipped scripts write
    /// out per state (a stone holds still but falls in `A_STOP`, and
    /// rolls down the cliff in `A_GO`).
    physics: Option<ObjectPhysics>,
}

fn parse_object_script(ctx: &BakeCtx<'_>, kind_leaf: &str, mov_name: &str) -> Option<ObjectScript> {
    // The script lives in the leaf the placement names (its art tables
    // live there too); a flat scan is only a fallback — and then the
    // OWNING leaf wins (SEP2.MOV lives in leaf SEP).
    let mut found =
        find_leaf_record(ctx.anim_hd, ctx.opts.level, kind_leaf, mov_name).map(|record| (ctx.anim_hd, record)).or_else(
            |_| find_leaf_record(ctx.anim_cd, ctx.opts.level, kind_leaf, mov_name).map(|record| (ctx.anim_cd, record)),
        );
    if found.is_err() {
        found = find_record(ctx.anim_hd, ctx.opts.level, mov_name)
            .map(|record| (ctx.anim_hd, record))
            .or_else(|_| find_record(ctx.anim_cd, ctx.opts.level, mov_name).map(|record| (ctx.anim_cd, record)));
    }
    let (container, slot) = found.ok()?;
    // Art resolves in the leaf the PLACEMENT names — that is where its
    // class's tables live (GWIAZDKI owns a ZARIA.SEQ even when its
    // script zaria01.mov lives under SURPRISE: the same script drives
    // both, the class picks the art). The owner of the mov only wins
    // when the placement's kind names no leaf table at all.
    let names_leaf = container.find(ctx.opts.level).is_some()
        && [ctx.anim_hd, ctx.anim_cd].iter().any(|container| find_record(container, ctx.opts.level, kind_leaf).is_ok());
    let leaf = if names_leaf {
        kind_leaf.to_owned()
    } else if container.find(ctx.opts.level).is_some() {
        owning_leaf(container, ctx.opts.level, mov_name).unwrap_or_else(|| kind_leaf.to_owned())
    } else {
        kind_leaf.to_owned()
    };
    let script = mov::parse(&decode_text(payload(container, &slot).ok()?)).ok()?;
    let mut states = Vec::new();
    let mut physics = None;
    for name in &script.order {
        let mstate = &script.states[name];
        let Some(stem) = mstate.seq.as_deref().map(str::to_lowercase) else { continue };
        let lines =
            mstate.frames.iter().map(|flag| (flag.frame_index_1based, flag.mirrored, flag.duration_ms)).collect();
        // The words written on each row, kept in the rows' own order:
        // `ATC_ON`/`ATC_OFF` arm the state's hit, `WAIT …` gates it,
        // `I dx,dy` moves it, `smpauto` sounds it. They belong to the
        // row they were written on, and `object_timeline` renumbers the
        // rows, so they are carried beside them rather than inside them.
        let directives = mstate.frames.iter().map(|flag| flag.directives.clone()).collect();
        let by_x = mstate.control_flags.iter().any(|flag| flag == "BY_X");
        // The SOLID-family word, as written: which of them it is changes
        // what the contact does, and that is the game's question, so the
        // word is copied rather than read here.
        let solid = mstate
            .control_flags
            .iter()
            .find(|flag| matches!(flag.as_str(), "SOLID" | "SOLID2" | "SEMI_SOLID"))
            .cloned();
        // The first row's WAIT directive gates the state: it holds the
        // rest pose until the named condition (K_GEN1 = lion contact).
        let gate = mstate.frames.first().and_then(|flag| {
            flag.directives.iter().find_map(|directive| directive.strip_prefix("WAIT ").map(str::to_owned))
        });
        let transitions =
            mstate.transitions.iter().map(|(target, _, conditions)| (target.clone(), conditions.clone())).collect();
        // The sound this state names, and the rows that ask for it, are
        // carried apart because `object_timeline` renumbers the rows —
        // the same reason the `ATC_ON` words are.
        let sample = mstate.sample;
        let time = mstate.time;
        // The physics this state itself commands, when it writes any.
        let state_physics = match (mstate.f, mstate.t, mstate.g) {
            (Some(accel), Some(cap), Some(gravity)) => Some(ObjectPhysics {
                accel: [accel[0] as f32, accel[1] as f32],
                cap: [cap[0] as f32, cap[1] as f32],
                gravity: [gravity[0] as f32, gravity[1] as f32],
            }),
            _ => None,
        };
        states.push(ObjState {
            stem,
            name: name.clone(),
            lines,
            directives,
            by_x,
            solid,
            gate,
            sample,
            time,
            transitions,
            physics: state_physics,
        });
        // The walking/moving state drives the physics: its own rows
        // command a gait (`owns_a_movers_gait`), with the authored F
        // (accel), T (speed cap) and G (gravity).
        if physics.is_none()
            && let Some(gait) = state_physics.as_ref().filter(|gait| owns_a_movers_gait(&mstate.control_flags, gait))
        {
            physics = Some(*gait);
        }
    }
    (!states.is_empty()).then_some(ObjectScript { leaf, states, physics })
}

/// What makes the body this script drives a mover: the control word the
/// record writes (`BY_X`), the authored hostile flag (`DANGER` — the
/// fish, `BY_TIME|DANGER`), or the gait its own rows command: an
/// `F`/`T` pair with a number that moves it.
///
/// ENGINE LAW (2026-12-06, the RAN.01 census answer 4,
/// docs/roadmap/v0.3-0.9.md). The record this extends is the one this
/// file wrote — physics from `BY_X` or `DANGER` only — and the record it
/// answers is RAN.01's `chmury.des`: 184 placements of kind `ZWIERZ`,
/// each with `damage=100`, `bounds=40,6550`, `scope=0,0` and `energy=150`
/// authored, walking `chmura1.mov`'s `[A_RUN] BY_TIME F=-10,0 T=5,5`.
/// The patrol box, the damage and the energy are an animal's own words;
/// only the two control words failed to reach them, so every cloud
/// arrived with no physics and the load said `creatures alive: 0`. A gait
/// that commands speed IS locomotion, whatever word controls its clock.
/// The animated-backdrop answer is untouched by this: RAN.01's bats
/// (`niet1/2*.mov`), smoke, lava and lightning, and the `ANIBACK` cells
/// of every level, command no `F` and no `T` at all — a loop of pictures,
/// which stays the decor it is.
fn owns_a_movers_gait(control_flags: &[String], gait: &ObjectPhysics) -> bool {
    control_flags.iter().any(|flag| flag == "BY_X" || flag == "DANGER") || (gait.accel[0] != 0.0 || gait.cap[0] != 0.0)
}

/// Bake the level's authored HUD (`belka=` in the descriptor): parse
/// the belt layout, bake each named SEQ (records inside the level's
/// ETAPY block, CD first then HD) into a strip PNG, and record the
/// placements. A level without a belt simply gets no HUD.
/// The interface digits, and the ONE record each of them is drawn from:
/// `CYFRYD.SEQ` counts the lives, `CYFRY_M.SEQ` counts the fruit.
/// ENGINE LAW (2026-12-06, at ZARIA.02: "hud in zaria 1 have other font
/// of lives and coconut counter that zaria 2, zaria 2 should have like
/// zaria 1", and the answer to it, "every level, one rule"). A level's
/// `belka.des` names its digit strips by the name its own `ETAPY` block
/// carries, and those names carry no meaning: seven names spell the two
/// counters across twelve blocks (`CYFRYD` once at 130×29, `CYFRY_D` eight
/// times at 120×21, `LITT`/`LIT`/`LITM`/`LITMM` — "little" in Polish — in
/// four more), the same name holds different bytes in every block that
/// uses it (seven `CYFRY_M.SEQ` records, seven payloads), and one name is
/// not even drawn at one size: `LITM.SEQ` is an 80×11 strip in ZARIA.02's
/// and ENA.03's blocks and a 140×23 one in KADMAR.07's. The census is a
/// test, not a story: `tests/digit_font_census.rs`. One interface, one
/// font: the digits come from the reference block's records
/// (`CANONICAL_BELT_FONT`), wherever its art lives. The name the level's
/// belt line wrote is kept as the sheet's name — the level's layout and
/// the game's role-ask of it (docs/gameplay-mechanics.md §the belt) are
/// the level's own — and the record this stands in the place of is said
/// in the log by name and by block.
const INTERFACE_DIGITS: [&str; 2] = ["CYFRYD.SEQ", "CYFRY_M.SEQ"];

/// The belt is authored on the original 320-px screen and `place()` in
/// `ll_game::present` already reads that screen's middle as the belt's
/// two ends — the parts left of it hug the left corner, the rest the
/// right. The same line is what says which counter a digit strip counts
/// (`digit_kind`).
const BELT_HALF_X: i32 = 160;

/// Which counter a digit strip counts, and `None` for anything that is
/// not a digit strip. The FAMILY is the name: `CYFR*` (the big
/// spellings) and `LIT*` (the small ones, "little" in Polish) are the
/// interface's digits, and no other belt word is one — `ENERGIA`,
/// `TOOLS`, `IKOKO`, `CROWN`, a head, a crown are never reached. WHICH
/// counter is the PLACE, not the name: every belt this repository has
/// read stands the lives digits at the left end (x = 40..50) and the
/// fruit count at the right (x = 285..291), while the words for the same
/// counter differ again and again — KADMAR.07 spells its LIVES strip
/// `LITM` and its fruit strip `LITMM`, ZARIA.01 spells them `CYFRYD`
/// and `CYFRY_M`, and eight blocks spell the lives `CYFRY_D`.
fn digit_kind(stem: &str, across: i32) -> Option<usize> {
    let stem = stem.to_ascii_lowercase();
    if !(stem.starts_with("cyfr") || stem.starts_with("lit")) {
        return None;
    }
    Some(usize::from(across >= BELT_HALF_X))
}

/// The one font the interface digits are drawn in — the block whose
/// spelling of them the whole game reads by. Named because the user
/// asked for the belt to look like ZARIA.01's; the name is the level's
/// own `belka.des` line for it (`10 energia.seq … cyfryd.seq …`).
const CANONICAL_BELT_FONT: &str = "ZARIA.01";

/// The record a belt part is drawn from, asked in a block order: the
/// blocks named, in that order, then any block the container holds — its
/// own slot order, so the answer is the same on every run of the same
/// bytes. What comes back names the block it came from, because the
/// borrow is said out loud by that name. `None` is the honest hole: no
/// block holds it. Both callers are the interface, and the order is all
/// that differs between them (`digit_art`, `icon_art`).
fn belt_record<'c>(
    tree: &'c Container<'_>,
    blocks: [&str; 2],
    name: &str,
) -> Option<(&'c Container<'c>, Slot, String)> {
    for block in blocks {
        let Some(top) = tree.find(block).filter(|slot| slot.id == 2) else { continue };
        if let Ok(Some(record)) = tree.block_find(top, name) {
            return Some((tree, record, top.name.clone().unwrap_or_else(|| block.to_string())));
        }
    }
    tree.record_block(name).ok().flatten().and_then(|(block, record)| Some((tree, record, block.name?)))
}

/// The interface digits: the reference block first, so one font is one
/// record in every bundle (what stays the level's own is its palette,
/// applied by the caller, and the sheet's name and place).
fn digit_art<'c>(tree: &'c Container<'_>, level: &str, name: &str) -> Option<(&'c Container<'c>, Slot, String)> {
    belt_record(tree, [CANONICAL_BELT_FONT, level], name)
}

/// An interface icon — the coconut meter, the crown: the level's OWN
/// block first, so a level that carries its own variant of an icon keeps
/// drawing it, and only a hole is borrowed. Swapping the first two steps
/// of the digit order is a stated difference, not an accident: a font is
/// one record every level should be moved onto, while an icon's own
/// variant is that level's own part (the RAN.01 census answer 3,
/// docs/roadmap/v0.3-0.9.md). KADMAR.07's `IKOKO.SEQ` is a different
/// record from the one five blocks carry, and it answers itself.
fn icon_art<'c>(tree: &'c Container<'_>, level: &str, name: &str) -> Option<(&'c Container<'c>, Slot, String)> {
    belt_record(tree, [level, CANONICAL_BELT_FONT], name)
}

/// The belt art of one part, and whether it was borrowed. The interface
/// digits come from the canonical record; every other part is its own
/// record's art, its level's own block answering first, as it always
/// has. A part that block does not carry is an interface the level cannot
/// draw for itself, and the game's one record answers it (`icon_art`).
/// Both ask the CD's `ETAPY` before the HD twin. `None` is the honest
/// hole: a part no block holds at all, which is said out loud and passed
/// over — what is left to it are the films and the cards the data does
/// not hold.
fn belt_art<'a>(
    stem: &str,
    left: i32,
    etapy_cd: &'a Container<'_>,
    etapy_hd: &'a Container<'_>,
    level: &str,
) -> Option<(&'a Container<'a>, Slot, Option<String>)> {
    let own = format!("{stem}.seq");
    if let Some(kind) = digit_kind(stem, left) {
        for tree in [etapy_cd, etapy_hd] {
            if let Some((tree, record, from)) = digit_art(tree, level, INTERFACE_DIGITS[kind]) {
                return Some((tree, record, borrowed(from, level)));
            }
        }
    }
    for tree in [etapy_cd, etapy_hd] {
        if let Ok(record) = find_record(tree, level, &own) {
            return Some((tree, record, None));
        }
    }
    for tree in [etapy_cd, etapy_hd] {
        if let Some((tree, record, from)) = icon_art(tree, level, &own) {
            return Some((tree, record, borrowed(from, level)));
        }
    }
    None
}

/// A record that turned out to be the level's own is not a borrow and
/// says nothing about itself; one from another block is named by that
/// block in the log.
fn borrowed(from: String, level: &str) -> Option<String> {
    (from != level).then_some(from)
}

/// The colour a belt strip would be drawn in most — what its number READS
/// as, and the only colour the readability question is about (`interface_colour`).
fn dominant_ink(rendered: &[seq::RasterFrame], rgb: &[[u8; 3]]) -> Option<[u8; 3]> {
    let mut counts: BTreeMap<[u8; 3], u64> = BTreeMap::new();
    for pane in rendered {
        for (index, &palette_index) in pane.indices.iter().enumerate() {
            if pane.mask.get(index) == Some(&0) {
                continue;
            }
            let Some(&colour) = rgb.get(usize::from(palette_index)) else {
                continue;
            };
            *counts.entry(colour).or_insert(0) += 1;
        }
    }
    counts.into_iter().max_by_key(|(_, count)| *count).map(|(colour, _)| colour)
}

/// The palette the reference block's own interface records are drawn with:
/// `CANONICAL_BELT_FONT`'s descriptor among the level records this
/// repository carries (all thirteen are here — `data/original/des`), and its
/// `paleta=` record read exactly as a level reads its own (`bake_palette`).
/// `None` is the honest hole, and it is only reachable on a tree that lacks
/// those records; the caller says so and leaves the level's own colours.
fn canonical_palette(opts: &CookOptions<'_>, etapy_hd: &Container<'_>) -> Option<pal::Palette> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(opts.originals.join("des"))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("des")))
        .collect();
    files.sort();
    for path in files {
        let Ok(bytes) = read_file(&path) else { continue };
        let Ok(parsed) = des::LevelDes::parse(&decode_text(&bytes)) else { continue };
        if parsed.get("dir").is_some_and(|dir| dir.eq_ignore_ascii_case(CANONICAL_BELT_FONT)) {
            return bake_palette(etapy_hd, CANONICAL_BELT_FONT, &parsed).ok();
        }
    }
    None
}

/// A colour as the log says it, so a reader can put it next to the game's.
fn format_rgb(rgb: [u8; 3]) -> String {
    format!("rgb({},{},{})", rgb[0], rgb[1], rgb[2])
}

/// The colour set a belt strip is baked with: the level's own palette, or
/// the reference block's where the level's own would bury the number.
///
/// ONE INTERFACE, ONE COLOUR — WHERE A LEVEL'S OWN WOULD BURRY IT (the
/// owner, 2026-12-14, at a picture of ENA.03's lives number: "number of
/// lifes on hud have wrong color should be whole red — that asset seems
/// bugged, use same as in ZARIA's"). The digits have been drawn from the
/// reference record since 2026-12-06 (`INTERFACE_DIGITS`, `digit_art`);
/// what stayed the level's own was its palette. Measured at ENA.03, that
/// palette puts its lives number at WCAG 1.19 against the water ENA.03's
/// own planes stand, 80% of that water under 1.5:1 and nothing further
/// than ΔE 18.4 — the number IS the water; at its real place on the
/// screen, 1.11:1 with every pixel of the box under 1.5:1. Asked the same
/// way, ZARIA.01's red sits ΔE 103 from its own green backdrop and reads,
/// which is why the question is measured on two axes and never on a level
/// name (`interface_colour`). When both axes say the ink is the picture,
/// the very same indices are coloured with the reference block's own
/// palette, and the record this stands in the place of — this level's
/// `paleta=` colours — is said by name. Nothing else moves: only a digit
/// strip is asked, the sheet keeps its name, frames, place and role rules,
/// and every other belt part keeps its own art in its own level's colours.
fn belt_paint(
    opts: &CookOptions<'_>,
    stem: &str,
    left: i32,
    rendered: &[seq::RasterFrame],
    palette_rgb: &[[u8; 3]],
    backdrop: &crate::interface_colour::Backdrop,
    etapy_hd: &Container<'_>,
) -> Vec<[u8; 3]> {
    let Some(ink) = digit_kind(stem, left)
        .and_then(|_| dominant_ink(rendered, palette_rgb))
        .filter(|ink| !backdrop.separates(*ink))
    else {
        return palette_rgb.to_vec();
    };
    let Some(reference) = canonical_palette(opts, etapy_hd) else {
        log::warn!(
            "{}'s belt digits would stand {} on its own backdrop and {} carries no palette to take its place: \
             the level's own colours stand",
            opts.level,
            format_rgb(ink),
            CANONICAL_BELT_FONT
        );
        return palette_rgb.to_vec();
    };
    log::info!(
        "{}'s belt digits in its own palette measure WCAG {} and ΔE {} against the colour its own backdrop \
         stands most — the interface digits are one colour wherever a level's own would bury them, so {}'s \
         colours stand here and {}'s `paleta=` colours do not",
        opts.level,
        backdrop.worst_common_ratio(ink).map_or("no backdrop".to_string(), |ratio| format!("{ratio:.2}:1")),
        backdrop.worst_common_delta_e(ink).map_or("none".to_string(), |delta| format!("{delta:.0}")),
        CANONICAL_BELT_FONT,
        opts.level
    );
    pal_rgb(&reference)
}

#[allow(clippy::too_many_arguments)] // the level's own belt records, its palette, the backdrop census, and the manifest this pass writes
fn bake_hud(
    opts: &CookOptions,
    level_dir: &Path,
    level_des: &des::LevelDes,
    etapy_cd: &Container,
    etapy_hd: &Container,
    palette: &pal::Palette,
    backdrop: &crate::interface_colour::Backdrop,
    manifest: &mut Manifest,
) -> Result<usize, CookError> {
    // `belka=none` is the authored word for "this level draws no belt":
    // JUNCTION, the hub between levels, writes exactly that, and the
    // same keyword already answers for the `animacje=`/`zwierzaki=`
    // cells in `placement_list_texts`. A name that is that keyword is
    // not a record to look for.
    let Some(belt_name) = level_des.get("belka").filter(|name| !name.eq_ignore_ascii_case("none")) else {
        return Ok(0);
    };
    let found = find_record(etapy_hd, opts.level, belt_name)
        .map(|pane| (etapy_hd, pane))
        .or_else(|_| find_record(etapy_cd, opts.level, belt_name).map(|pane| (etapy_cd, pane)))
        .map_err(|_| CookError::Format {
            what: belt_name.into(),
            message: "belt not found in either ETAPY tree".into(),
        })?;
    let text = decode_text(payload(found.0, &found.1)?);
    let belt = des::parse_hud(&text).map_err(fmt_err("belka"))?;
    // A belt that asks for something says so out loud: the switch is
    // the authored level's word for its interface, heard now and
    // answered by the work that owns it (no silent guessing).
    if !belt.switches.is_empty() {
        let said: Vec<String> = belt.switches.iter().map(|(key, value)| format!("{key}={value}")).collect();
        log::info!("{}'s belt carries authored switches: {said:?}", opts.level);
    }
    let palette_rgb = pal_rgb(palette);
    let mut baked = 0;
    for item in &belt.items {
        let stem = item.name.rsplit_once('.').map_or(item.name.as_str(), |(blue, _)| blue);
        // A belt part whose art no ETAPY tree carries is the CD's hole,
        // said out loud and passed over — the same law as a film or a
        // title card the data does not hold. What is NOT left to a hole
        // is the interface: a level's `belka.des` line spells its parts
        // in its own words and its block does not always carry them, and
        // the interface is the game's one interface, not a level's parts.
        // So the digits come from the reference block's records and an
        // icon the level's own block lacks comes from the block that
        // carries one (`belt_art`, `INTERFACE_DIGITS`, `icon_art`;
        // RAN.01 asked for both on 2026-12-06, its `belka1.des` laying
        // out six parts while its block carries three).
        let Some((tree, record, borrow)) = belt_art(stem, item.left, etapy_cd, etapy_hd, opts.level) else {
            log::warn!("{}'s belt names {} — no such art in either ETAPY tree", opts.level, item.name);
            continue;
        };
        if let Some(from) = borrow {
            // The borrow is said by name: what the level asked for, what
            // was taken instead, and whose block carries it.
            let law = if digit_kind(stem, item.left).is_some() {
                "the interface digits are one font"
            } else {
                "an interface icon is the game's one record, not a level's part"
            };
            log::info!(
                "{}'s belt names {} — {law}, taking {} from {}",
                opts.level,
                item.name,
                record.name.as_deref().unwrap_or(item.name.as_str()),
                from
            );
        }
        let blob = seq::SeqBlob::parse(payload(tree, &record)?)
            .map_err(|cause| CookError::Format { what: item.name.clone(), message: cause.to_string() })?;
        // Flat strip, one source canvas per frame: HUD art has no
        // foot anchor and no water ring — the game draws frame boxes
        // at the belt's positions verbatim.
        let rendered: Vec<_> = blob
            .frames()
            .iter()
            .map(|frame| blob.render(frame))
            .collect::<Result<_, _>>()
            .map_err(|cause| CookError::Format { what: item.name.clone(), message: cause.to_string() })?;
        let canvas_width: usize = rendered.iter().map(|pane| pane.width).sum();
        let height: usize = rendered.iter().map(|pane| pane.height).max().unwrap_or(0);
        let paint_rgb = belt_paint(opts, stem, item.left, &rendered, &palette_rgb, backdrop, etapy_hd);
        let mut rgba = vec![0u8; canvas_width * height * 4];
        let mut frames = Vec::with_capacity(rendered.len());
        let mut column_offset = 0usize;
        for pane in &rendered {
            for row in 0..pane.height {
                for column in 0..pane.width {
                    let src = row * pane.width + column;
                    if pane.mask[src] == 0 {
                        continue;
                    }
                    let [red, green, blue] = paint_rgb[pane.indices[src] as usize];
                    let dst = (row * canvas_width + column_offset + column) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&[red, green, blue, 255]);
                }
            }
            frames.push(SpriteFrame {
                left: column_offset as u32,
                top: 0,
                width: pane.width as u32,
                height: pane.height as u32,
                ink: ink_box(&pane.mask, pane.width, pane.height),
                anchor: PointI32 { left: 0, top: 0 },
                source_anchor: PointI32 { left: 0, top: 0 },
                water_line: None,
            });
            column_offset += pane.width;
        }
        let rel = format!("hud/{stem}.png");
        write_png(&level_dir.join(&rel), canvas_width, height, &rgba)?;
        let sheet_name = format!("hud_{stem}");
        manifest.sheets.push(SpriteSheet {
            name: sheet_name.clone(),
            png: rel,
            size: SizeU32 { width: canvas_width as u32, height: height as u32 },
            frames,
        });
        manifest.hud.push(crate::manifest::HudItem { sheet: sheet_name, left: item.left, top: item.top });
        baked += 1;
    }
    Ok(baked)
}

/// Render one SEQ blob into a horizontal strip PNG (one full source canvas
/// per frame, so anchor and mirror math stay exact). Art is looked up in
/// the CD tree first, then the HD tree.
/// The box of pixels a baked frame paints, walked off its own mask —
/// `None` when the frame paints nothing at all, which is the honest
/// answer for an element that declares a canvas and carries no shape
/// (`LINA.SEQ`, `FAKE.SEQ`: their geometry is real and nothing else may
/// claim a smaller one). This is the only place the difference between a
/// cell and an art is known: the mask is in the bake's hand and never
/// reaches the game, which reads PNGs. The `.SEQ` records that carry
/// their art inside a bigger element canvas — RAN.01's four `GPTAK_RA`
/// sheets are 200×151 and 252×151 canvases with a 45×30 and a 64×33
/// bird in them — are what this answers for; every frame baked tight
/// answers its own cell, and the engine reading of this field changes
/// nothing for them.
fn ink_box(mask: &[u8], width: usize, height: usize) -> Option<FrameInk> {
    let (mut left, mut top) = (width, height);
    let (mut right, mut bottom) = (0usize, 0usize);
    for row in 0..height {
        for column in 0..width {
            if mask[row * width + column] == 0 {
                continue;
            }
            left = left.min(column);
            top = top.min(row);
            right = right.max(column + 1);
            bottom = bottom.max(row + 1);
        }
    }
    (right > left && bottom > top).then(|| FrameInk {
        left: left as u32,
        top: top as u32,
        width: (right - left) as u32,
        height: (bottom - top) as u32,
    })
}

/// Bake one `.SEQ` into a sheet PNG. `poses` collects, per baked frame,
/// the ink of that frame as offsets from its own anchor — the pose the
/// object draws there, which is what `contact_row` below compares. Only
/// the object sheets need it; the lion's pass and the layer pass pass an
/// empty map they never read.
// One `.SEQ` rendered into one strip PNG, one full source canvas per
// frame, because the anchor and mirror math has to stay exact
// (docs/engine-conventions.md, "Sprite anchors are subtracted, and two
// anchors are kept").
#[allow(clippy::too_many_lines)]
fn bake_sheet(
    ctx: &BakeCtx<'_>,
    leaf: &str,
    stem: &str,
    sheet_name: &str,
    poses: &mut BTreeMap<String, Vec<(i32, i32)>>,
) -> Result<SpriteSheet, CookError> {
    let name = format!("{stem}.seq");
    // Leaf-scoped first (the original's join), flat scan only as fallback.
    let found = find_leaf_record(ctx.anim_cd, ctx.opts.level, leaf, &name)
        .map(|picture| (ctx.anim_cd, picture))
        .or_else(|_| find_leaf_record(ctx.anim_hd, ctx.opts.level, leaf, &name).map(|picture| (ctx.anim_hd, picture)))
        .or_else(|_| find_record(ctx.anim_cd, ctx.opts.level, &name).map(|picture| (ctx.anim_cd, picture)))
        .or_else(|_| find_record(ctx.anim_hd, ctx.opts.level, &name).map(|picture| (ctx.anim_hd, picture)))
        .map_err(|_| CookError::Format { what: name.clone(), message: "not found in either ANIMACJE tree".into() })?;
    let blob = seq::SeqBlob::parse(payload(found.0, &found.1)?)
        .map_err(|cause| CookError::Format { what: name, message: cause.to_string() })?;

    let frames = blob.frames();
    let mut canvas_width = 0usize;
    let mut height = 0usize;
    let mut rendered = Vec::with_capacity(frames.len());
    for frame in frames {
        let picture = blob
            .render(frame)
            .map_err(|cause| CookError::Format { what: format!("{stem}.seq"), message: cause.to_string() })?;
        canvas_width += picture.width;
        height = height.max(picture.height);
        rendered.push((picture, frame));
    }

    // A `.SEQ` whose every element declares no shape rows has no canvas
    // to draw on. The original holds such records — the `ANIBACK` cells
    // of the `dymy.des`/`wulkany.des` lists of RAN.01 and SADES.06 name
    // `EDGE####.SEQ` elements with no rows at all — and no canvas is no
    // art to draw: it is an art hole, and every caller already answers an
    // art hole by passing that state over. Writing a zero-height PNG for
    // it would only put a file nothing can decode into the bundle.
    //
    // NOT the same case as a frame that declares rows and paints none of
    // them (`LINA.SEQ` of ENA2, `FAKE.SEQ` of KADMAR2: every row is a
    // full-width gap). There the geometry — width, height, anchor — is
    // real, so the sheet bakes as a transparent canvas and the object
    // naming it stays in the level: dropping those would take climbable
    // ropes and light holders out of two levels to say what a
    // transparent picture already says.
    if canvas_width == 0 || height == 0 {
        return Err(CookError::Format {
            what: format!("{leaf}/{stem}.seq"),
            message: "no element declares a shape: no canvas to bake".into(),
        });
    }

    let mut rgba = vec![0u8; canvas_width * height * 4];
    let mut placed = Vec::with_capacity(rendered.len());
    let mut column_offset = 0usize;
    for (picture, frame) in &rendered {
        for row in 0..picture.height {
            for column in 0..picture.width {
                let pixel_index = row * picture.width + column;
                if picture.mask[pixel_index] == 0 {
                    continue;
                }
                let [red, green, blue] = ctx.palette[picture.indices[pixel_index] as usize];
                let dst = (row * canvas_width + column_offset + column) * 4;
                rgba[dst..dst + 4].copy_from_slice(&[red, green, blue, 255]);
            }
        }
        // The source anchor.left (the body origin, used for centring and
        // mirroring) is kept. The source anchor.top is a body-mid origin
        // (a constant ~31 in LEO data) while the art is packed to the
        // feet, so we normalize anchor.top to the foot line: the last row
        // from the bottom that holds opaque pixels, +1 — drawing with
        // the feet at the ground line then places the lion exactly on
        // the terrain.
        // A frame that declares no shape rows (`shape_rows <= 0`) renders
        // to nothing, and a sheet may hold one between frames that do
        // carry art (only a sheet whose EVERY element is like that has no
        // canvas — see the rule above). There is no foot line to find in
        // such a frame; the old reading subtracted from a zero height and
        // panicked on the first one, which is what stopped RAN.01 and
        // SADES.06 cooking at all.
        let foot_row = (0..picture.height)
            .rev()
            .find(|row| (0..picture.width).any(|column| picture.mask[row * picture.width + column] != 0))
            .unwrap_or(picture.height.saturating_sub(1));
        let anchor_across = frame.anchor.map_or(picture.width as i32 / 2, |anchor| anchor[0]);
        // Water-life frames: the bright-teal ring ellipse the art
        // paints at the pond surface (a palette signature: high G+B,
        // low R). Find it from the bottom up: the ring is the widest
        // teal band near the frame bottom; its top row is the water
        // line of that frame. Frames without a ring get None (the
        // game falls back to their foot line).
        let water_line = {
            let mut counts = vec![0u32; picture.height];
            for (row, tally) in counts.iter_mut().enumerate() {
                for column in 0..picture.width {
                    let pixel_index = row * picture.width + column;
                    if picture.mask[pixel_index] == 0 {
                        continue;
                    }
                    let [red, green, blue] = ctx.palette[picture.indices[pixel_index] as usize];
                    if green > 140 && blue > 140 && red < 80 {
                        *tally += 1;
                    }
                }
            }
            counts.iter().any(|&count| count >= 6).then(|| {
                let base = (0..picture.height).rev().find(|&row| counts[row] >= 3).unwrap_or(0);
                let mut top = base;
                while top > 0 && counts[top - 1] >= 1 {
                    top -= 1;
                }
                top as i32
            })
        };
        let mut pose = Vec::new();
        for row in 0..picture.height {
            for column in 0..picture.width {
                if picture.mask[row * picture.width + column] != 0 {
                    pose.push((column as i32 - anchor_across, row as i32 - foot_row as i32));
                }
            }
        }
        poses.insert(format!("{sheet_name}:{}", placed.len()), pose);
        placed.push(SpriteFrame {
            left: column_offset as u32,
            top: 0,
            width: picture.width as u32,
            height: picture.height as u32,
            ink: ink_box(&picture.mask, picture.width, picture.height),
            anchor: PointI32 { left: anchor_across, top: foot_row as i32 + 1 },
            source_anchor: frame
                .anchor
                .map_or(PointI32 { left: 0, top: 0 }, |anchor| PointI32 { left: anchor[0], top: anchor[1] }),
            water_line,
        });
        column_offset += picture.width;
    }

    // sheet_name (not stem) keys the PNG: the same stem exists in several
    // leaves (LICHA and SEP both own move.SEQ) and each needs its file.
    let rel = format!("sheets/{sheet_name}.png");
    write_png(&ctx.level_dir.join(&rel), canvas_width, height, &rgba)?;
    Ok(SpriteSheet {
        name: sheet_name.to_owned(),
        png: rel,
        size: SizeU32 { width: canvas_width as u32, height: height as u32 },
        frames: placed,
    })
}

/// The pose an actor stands in: the first real art frame of its standing
/// state. The same reading the engine uses for what to draw an object
/// that is doing nothing (`ll_game::creatures::rest_frame`): A_RUN when
/// the script has one, the first state otherwise, authored `0,duration`
/// pacing rows skipped.
fn rest_pose_key(anims: &[ObjectAnim]) -> String {
    let Some(anim) = anims.iter().find(|anim| anim.state == "A_RUN").or_else(|| anims.first()) else {
        return String::new();
    };
    let frame = anim
        .timeline
        .iter()
        .find(|(frame, _, _)| *frame != manifest::NO_ART_FRAME)
        .map_or(anim.frame as usize, |(frame, _, _)| *frame);
    format!("{}:{}", anim.sheet, frame)
}

/// How far one pose sits from another: the share of the smaller of the two
/// that the two do not cover together. Zero is the same pose; one is an
/// arm's-length swing of the body; two would be no shared ink at all. This
/// is a pose comparison, not a picture comparison — the palette and the
/// sheet a frame came from do not enter it, so a state may be measured
/// against a rest pose baked from a different sheet.
fn pose_shift(first: &[(i32, i32)], second: &[(i32, i32)]) -> f64 {
    if first.is_empty() || second.is_empty() {
        return 0.0;
    }
    let owned: BTreeSet<(i32, i32)> = first.iter().copied().collect();
    let shared = second.iter().filter(|pose| owned.contains(pose)).count();
    (first.len() + second.len() - 2 * shared) as f64 / first.len().min(second.len()) as f64
}

/// The row of an armed state's own window where its ART is OUT: the row a
/// blow belongs on. Every comparison is against the animal's standing pose,
/// so a walk cycle's own bob never reads as a swing. None if the state
/// arms no window, draws no art, or never moves its pose.
///
/// THE PICTURE SAYS IT TWO WAYS AND THE EARLIER WAY WINS (2026-12-05, at
/// ZARIA.02's snake: "check that snake attack is synced with animation and
/// demage is taken when animation is extended as far as possible during the
/// attack, same bahaviour like all mlee atackikng animals should have").
/// Each way names the row where ITS OWN measure peaks; the earlier of the
/// two is the row a blow belongs on, because any later row is a pose
/// already coming back. This only ever holds a blow back — the window the
/// record armed still bounds what is answered.
///
/// - ITS REACH — the ink the pose puts OUTSIDE the silhouette the animal
///   stands in, measured sideways from where it stands. This is the strike
///   itself: a snake's head, a bird's beak, a crocodile's jaw. Asked
///   alone, the old comparison answered the snake one row late: its head
///   stands out at x=−92 px on row 5 of its ten 400 ms attack rows and is
///   back at −72 on row 6, and the row named was 6 — the bite landed as
///   the head came IN.
/// - ITS CHANGE — how far the pose has moved from the pose it stands in
///   ([`pose_shift`]). This answers for a blow that IS the body arriving,
///   where nothing reaches outside the standing silhouette: the
///   rhinoceros's horn comes DOWN into the lion's legs, and the row a
///   person read off that animation on 2026-11-30 is what this finds.
///
/// Taking the earlier of the two leaves every row someone has checked in
/// play where it stands — the rhinoceros's 4 of nine, the bird's 5, the
/// crocodile's 7, the spider's 6 — and moves the ones where the picture
/// had already started coming back. That is a measurement, not a scale:
/// the game keeps reading one row, the same `contact:` field, and the
/// window stays the record's (`ATC_ON`…`ATC_OFF` bound what is measured,
/// and the row can only ever narrow it).
fn contact_row(poses: &BTreeMap<String, Vec<(i32, i32)>>, rest: &[(i32, i32)], anim: &ObjectAnim) -> Option<usize> {
    let (from, to) = *anim.atc.first()?;
    if rest.is_empty() || anim.timeline.is_empty() {
        return None;
    }
    let to = to.min(anim.timeline.len() - 1);
    let standing: BTreeSet<(i32, i32)> = rest.iter().copied().collect();
    let stands_wide = rest.iter().map(|(across, _)| across.abs()).max()?;
    let mut reached: Option<(usize, i32)> = None;
    let mut changed: Option<(usize, f64)> = None;
    for row in from.min(to)..=to {
        let frame = anim.timeline[row].0;
        if frame == manifest::NO_ART_FRAME {
            continue;
        }
        let pose = poses.get(&format!("{}:{}", anim.sheet, frame))?;
        let out =
            pose.iter().filter(|pose| !standing.contains(pose)).map(|(across, _)| across.abs()).max().unwrap_or(0);
        if reached.is_none_or(|(_, best)| out > best) {
            reached = Some((row, out));
        }
        let shift = pose_shift(rest, pose);
        if changed.is_none_or(|(_, best)| shift > best) {
            changed = Some((row, shift));
        }
    }
    let reaching = reached.filter(|(_, out)| *out > stands_wide).map(|(row, _)| row);
    let moving = changed.filter(|(_, shift)| *shift > 0.0).map(|(row, _)| row);
    [reaching, moving].into_iter().flatten().min()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The path of the cook's law file, the same one the CLI reads by
    /// default — the recipe always runs from the workspace root.
    fn bake_laws_path() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/bake_laws.ron")
    }

    /// The chapter table is DATA (P6): the law file sits beside the
    /// game's level catalog, and a new chapter owning its tune edits
    /// that file, not Rust. This pins the file's rows to the shipped
    /// law — the exact table the Rust `death_tune` held, plus RAN's own
    /// tune, named 2026-12-10 — including the longest-prefix order
    /// (KADMAR2 before KADMAR) and the common tune as its default.
    #[test]
    fn the_bake_laws_file_holds_the_shipped_chapter_table() {
        let laws = bake_laws();
        assert_eq!(laws.default, "DEATD.MOD", "the chapter-less tune is the default");
        assert_eq!(
            laws.owned,
            [
                ("SADES".to_string(), "SADESDEA.MOD".to_string()),
                ("TUNGA".to_string(), "TUNGADEA.MOD".to_string()),
                ("KARA".to_string(), "KARADE.MOD".to_string()),
                ("LONA".to_string(), "LONADE.MOD".to_string()),
                ("KADMAR2".to_string(), "K2DEAD.MOD".to_string()),
                ("KADMAR".to_string(), "KADMDEAD.MOD".to_string()),
                ("ENA2".to_string(), "ENA2ED.MOD".to_string()),
                ("RAN".to_string(), "RAN1.MOD".to_string()),
            ],
            "the rows the Rust table held, in its order, and RAN's own tune beside them"
        );
    }

    /// Which tune a lost life plays is the archive's naming, not a rule
    /// invented here: eight chapters carry a tune of their own that no
    /// level names, and the rest — both ZARIA levels, ENA.03, JUNCTION —
    /// take the one tune with no chapter in its name, whose own header
    /// title is `deatd`. That is what makes the
    /// SAME tune answer a deflation in ZARIA.01 and in ZARIA.02, which is
    /// what the user hears (2026-11-30). The longest prefix is matched
    /// first because KADMAR2 is a different chapter from KADMAR — and
    /// since P6 the table itself is the law FILE, so a new chapter names
    /// its tune there; this test is the whole behaviour, unchanged.
    /// RAN was in the common half of that list until 2026-12-10, and the
    /// word that moved it is the reason the census is pinned where it is:
    /// "its playng sound like in zaria 1 and 2". RAN owns a tune of its
    /// own in the archive (`RAN1.MOD`) — what says so is measured in
    /// `bake_laws`'s header and refused by
    /// `cook_e2e::every_module_the_sound_archive_carries_has_a_role`.
    #[test]
    fn a_lost_life_plays_its_chapter_s_own_tune_or_the_common_one() {
        let laws = bake_laws();
        for (level, tune) in [
            ("ZARIA.01", "DEATD.MOD"),
            ("ZARIA.02", "DEATD.MOD"),
            ("KADMAR.07", "KADMDEAD.MOD"),
            ("KADMAR2", "K2DEAD.MOD"),
            ("SADES.06", "SADESDEA.MOD"),
            ("ENA2", "ENA2ED.MOD"),
            ("ENA.03", "DEATD.MOD"),
            ("LONA.05", "LONADE.MOD"),
            ("TUNGA.11", "TUNGADEA.MOD"),
            ("TUNGA2.12", "TUNGADEA.MOD"),
            ("KARA.07", "KARADE.MOD"),
            ("RAN.01", "RAN1.MOD"),
            ("JUNCTION", "DEATD.MOD"),
        ] {
            assert_eq!(laws.tune_for(level), tune, "{level}");
        }
    }

    /// A law file that is not there is a stopped cook, not a silent
    /// default: the recipes name one and the CLI defaults to it, so a
    /// missing law file is a broken working tree.
    #[test]
    fn a_missing_law_file_names_itself() {
        let cause = bake_laws_at(std::path::Path::new("no/such/laws.ron")).unwrap_err();
        assert!(cause.to_string().contains("no/such/laws.ron"), "{cause}");
    }

    fn bake_laws() -> crate::bake_laws::BakeLaws {
        bake_laws_at(&bake_laws_path()).expect("the shipped law file loads")
    }

    fn bake_laws_at(path: &std::path::Path) -> anyhow::Result<crate::bake_laws::BakeLaws> {
        crate::bake_laws::BakeLaws::load(path)
    }

    /// The level's `speed=` line is the backdrop's own parallax data,
    /// one `x,y` percent per `tlo` entry; ZARIA.01's says the far plan
    /// crawls at 39/40, the middle one drifts sideways faster than up,
    /// and the main backdrop moves with the world.
    #[test]
    fn authored_scroll_speeds_carry_both_axes() {
        assert_eq!(parse_scroll("39,40;85,66;100,100"), vec![[39, 40], [85, 66], [100, 100]]);
        // A single number means both axes; nothing readable means the
        // world's own pace, never a guess of our own.
        assert_eq!(parse_scroll("50"), vec![[50, 50]]);
        assert_eq!(parse_scroll(""), Vec::<[u32; 2]>::new());
    }

    /// `plany=` is the level saying which of its own parallax planes a
    /// placement rides: one `|`-separated spec per `tlo` layer, and the
    /// k-th `A` names the k-th cell of every placement key. ZARIA.01
    /// writes `plany=T|TA|TALAB` under `tlo=plan3,plan2,plan1` and
    /// `animacje=ani3.des,ani2.des,ani1.des` — so `ANI3.DES` (the two
    /// background animals: the web and the snake) rides plan2, the mid
    /// plan, and everything else rides plan1, the world.
    #[test]
    fn the_level_names_the_plane_its_placements_ride() {
        let plan = "T|TA|TALAB";
        assert_eq!(plane_for_cell(plan, 0), 1, "animacje cell 0 = the mid plan");
        assert_eq!(plane_for_cell(plan, 1), 2, "the ladder, the tools, the crown");
        assert_eq!(plane_for_cell(plan, 2), 2, "and the coconuts");
        // Past the last `A` the cell rides the last layer, and a level
        // that says nothing leaves everything on the world plane.
        assert_eq!(plane_for_cell(plan, 3), 2);
        assert_eq!(plane_for_cell("", 0), 0);
        assert_eq!(plane_for_cell("", 1), 0);
    }

    /// What a question-mark box holds is authored ON THE BOX: the four
    /// words the class's own property reader reads. ZARIA.01 writes
    /// them under each of its two placements, in the same roster record
    /// that places the box at (680,450).
    #[test]
    fn a_box_carries_the_powerup_record_the_level_wrote_on_it() {
        let props = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
            pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
        };
        // ZARIA.01's first box, verbatim from its own record.
        let zaria = power_up(&props(&[("sample", "19"), ("effects", "CCA"), ("count", "1")]))
            .expect("the box says what it gives");
        assert_eq!(
            (zaria.sample, zaria.effects.as_str()),
            (19, "CCA"),
            "the letters survive exactly: they are what the pick reads"
        );
        assert_eq!((zaria.count, zaria.div), (1, 1), "one pick, no divisor");
        // The RAN running level: two picks, and the only level of the
        // shipped rosters that writes a divisor — the book's "the same
        // effect is shorter on the RAN level".
        let ran = power_up(&props(&[("sample", "6"), ("effects", "ACC"), ("count", "2"), ("div", "3")]))
            .expect("…and the running level's boxes");
        assert_eq!((ran.effects.as_str(), ran.count, ran.div), ("ACC", 2, 3), "the divisor is carried, not guessed at");
        // KADMAR.07's: the one box of the game with three picks and one
        // letter.
        let kadmar = power_up(&props(&[("sample", "35"), ("effects", "H"), ("count", "3")]));
        assert_eq!(kadmar.as_ref().map(|power| (power.effects.as_str(), power.count)), Some(("H", 3)));
        // And an authored `count=0` stays 0: the original's own test on
        // that field makes a dead box, and this cooker invents no
        // charges of its own.
        let dead = power_up(&props(&[("effects", "CA"), ("count", "0")])).expect("still a box");
        assert_eq!(dead.count, 0);
        // A placement that writes none of these words is not a box.
        assert!(
            power_up(&props(&[("bounds", "1680,1950"), ("energy", "60")])).is_none(),
            "an animal's properties are not a power-up record"
        );
    }

    /// `sample=` is NOT part of the power-up record: it is an index into
    /// the level's own sound list, and any class may write it. ZARIA.01
    /// writes it on three placements — the crown, alone and with nothing
    /// else (`KORONA,dummy,zkorona.mov,1510,620` then `sample=18`, in
    /// ANI2.DES), and its two boxes, inside their power-up words.
    #[test]
    fn a_lone_sample_word_names_a_sound_and_not_a_box() {
        let props = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
            pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
        };
        // The crown, verbatim: one word only, so it is not a box — but
        // the crown the level authored is `korona.wav`, row 18.
        let crown = props(&[("sample", "18")]);
        assert_eq!(placement_sound(&crown), Some(18));
        assert!(power_up(&crown).is_none(), "a crown is not a question-mark box");
        // The box: both readings see the same number, because the box
        // authored both a sound and a pick.
        let boxed = props(&[("sample", "19"), ("effects", "CCA"), ("count", "1")]);
        assert_eq!(placement_sound(&boxed), Some(19));
        assert_eq!(power_up(&boxed).map(|power| power.sample), Some(19));
        // Everything else the shipped rosters write is not a sound.
        assert_eq!(placement_sound(&props(&[("effects", "CA")])), None);
        assert_eq!(
            placement_sound(&props(&[("sample", "0")])),
            Some(0),
            "row 0 is a sound (`miecz.wav` on ZARIA.01), not a missing word"
        );
    }

    #[test]
    fn object_timelines_keep_the_authored_pacing_rows() {
        // The shape of the shipped `ryba1.mov` A_RUN: 1-based frame
        // lines, a commented-out line (the mov parser already drops
        // it), an out-of-range frame, and the trailing `0,4400` rest.
        let lines: FrameLines = vec![(1, false, 100), (2, false, 400), (99, false, 400), (0, false, 4400)];
        assert_eq!(
            object_timeline(&lines, 22),
            vec![(0, 100, false), (1, 400, false), (manifest::NO_ART_FRAME, 4400, false),],
            "frames map to sheet indices, the pacing row survives as NO_ART"
        );
    }

    #[test]
    fn an_animal_s_attack_is_armed_by_its_own_rows() {
        // `[A_ATAK]` of `PAJAKZ.MOV`, twelve 400 ms rows: the web's bite
        // opens at `-7,400,ATC_ON` and is let go at `-12,400,ATC_OFF`.
        let words = |rows: usize, on: usize, off: usize| -> Vec<Vec<String>> {
            (1..=rows)
                .map(|row_number| match row_number {
                    _ if row_number == on => vec!["ATC_ON".into()],
                    _ if row_number == off => vec!["ATC_OFF".into()],
                    _ => Vec::new(),
                })
                .collect()
        };
        let spider_rows: FrameLines = (1..=12u32).map(|row_number| (row_number, true, 400)).collect();
        assert_eq!(
            object_atc(&spider_rows, &words(12, 7, 12), 12),
            vec![(6, 11)],
            "the rows the state arms, in the row numbers the cooked timeline uses"
        );

        // `[A_ATAK]` of `LICHA3.MOV` — `-4,400,ATC_ON,smpauto` …
        // `-8,400,ATC_OFF`: a third of its own state in, and open to the
        // last row. Not the same fraction as the spider's: that is why
        // one window shape cannot answer for both animals.
        let eight: FrameLines = (1..=8u32).map(|row_number| (row_number, true, 400)).collect();
        assert_eq!(object_atc(&eight, &words(8, 4, 8), 8), vec![(3, 7)]);

        // A window the state never closes stays armed to its last row —
        // the same reading the lion's states get — and a row the sheet
        // cannot draw is not counted, so the words stay on their rows.
        assert_eq!(object_atc(&eight, &words(8, 6, 99), 8), vec![(5, 7)]);
        let missing: FrameLines = vec![(99, false, 400), (1, false, 400), (2, false, 400)];
        assert_eq!(
            object_atc(&missing, &[vec![], vec!["ATC_ON".into()], vec![]], 2),
            vec![(0, 1)],
            "the row the sheet has no art for is dropped, and its neighbour \
             is still row 0"
        );
        assert_eq!(object_atc(&eight, &words(8, 0, 0), 8), Vec::new());
    }

    #[test]
    fn a_state_that_names_a_says_which_row_asks_for_it() {
        // `[A_ATAK]` of `LICHA3.MOV`: `sample=20` on the header, and the
        // sound is asked from `-4,400,ATC_ON,smpauto` — the same row that
        // arms the bite. A row the sheet cannot draw is not counted, so
        // the word stays on its row exactly as `ATC_ON` does.
        let rows: FrameLines = (1..=8u32).map(|row_number| (row_number, true, 400)).collect();
        let words = |at: usize| -> Vec<Vec<String>> {
            (1..=8)
                .map(|row_number| if row_number == at { vec!["ATC_ON".into(), "smpauto".into()] } else { vec![] })
                .collect()
        };
        assert_eq!(
            object_asks(&rows, &words(4), 8),
            vec![3],
            "the louse asks on the fourth row, whatever number that row \
             has in the cooked timeline"
        );
        let missing: FrameLines = vec![(99, false, 400), (1, false, 400), (2, false, 400)];
        assert_eq!(
            object_asks(&missing, &[vec![], vec!["smpauto".into()], vec![]], 2),
            vec![0],
            "the row with no art for it is dropped; its neighbour is row 0"
        );
        // `[A_PRE_JUMP]` of `LEW.MOV` names `sample=1` and writes no
        // `smpauto`: the empty list is the level's silence, and the game
        // reads it as "ask at the first row".
        let three: FrameLines = vec![(1, false, 225), (2, false, 100), (3, false, 300)];
        assert_eq!(object_asks(&three, &[vec![], vec![], vec![]], 8), Vec::new());
        // `smpauto2` is not the word: this level writes only `smpauto`,
        // and a second spelling would be a second sound, not this one.
        assert_eq!(object_asks(&three, &[vec!["smpauto2".into()], vec![], vec![]], 8), Vec::new());
    }

    #[test]
    fn an_animal_s_own_rows_say_which_rows_repeat() {
        let word = |rows: usize, at: usize, written: &str| -> Vec<Vec<String>> {
            (1..=rows).map(|row_number| if row_number == at { vec![written.into()] } else { Vec::new() }).collect()
        };
        // `[A_DEAD]` of `SEP.MOV`: fourteen rows over a twelve-frame
        // sheet — the first frame held for two rows and frame 8 for two
        // more — the last one writing `GOTO_REL -3`. A negative word
        // counts back from the row that wrote it, and that cycle is the
        // bird hanging under its parachute, never the standing frames
        // before it.
        let death: FrameLines =
            vec![1, 1, 2, 3, 4, 5, 6, 7, 8, 8, 9, 10, 11, 12].into_iter().map(|frame| (frame, true, 400)).collect();
        assert_eq!(
            object_loops(&death, &word(14, 14, "GOTO_REL -3"), 12),
            vec![(13, 10)],
            "a negative word counts back from its own row"
        );
        // `[A_RUN]` of the same record: `-11,5,GOTO 4`. The absolute
        // spelling numbers this state's own rows from 1, so its walk
        // cycle is rows 4..11 and the three before them are the way in.
        let walk: FrameLines = (1..=11u32).map(|row_number| (row_number, true, 5)).collect();
        assert_eq!(object_loops(&walk, &word(11, 11, "GOTO 4"), 11), vec![(10, 3)]);
        // `GOTOREL` is the same word without the underscore, and a jump
        // written on a row the sheet cannot draw is a word nobody hears.
        assert_eq!(object_loops(&death, &word(14, 14, "GOTOREL -4"), 12), vec![(13, 9)]);
        let missing: FrameLines = vec![(1, true, 400), (99, true, 400)];
        assert!(object_loops(&missing, &word(2, 2, "GOTO_REL -1"), 1).is_empty());
    }

    #[test]
    fn the_throw_word_stays_on_the_row_that_wrote_it() {
        // `[A_RZUT]` of the shipped `KOKOS.MOV`, exactly as its lines
        // parse: the fling on the first row, the hit armed on the second,
        // and the third row holding the picture forever. The sheet has
        // one frame, so all three rows survive and keep their numbers.
        let rows: FrameLines = vec![(1, false, 1), (1, false, 1), (1, false, 0)];
        let words = vec![vec!["F 1200".into(), "-300".into()], vec!["ATC_ON".into()], vec!["WAIT K_NEVER".into()]];
        assert_eq!(
            object_launch(&rows, &words, 1),
            vec![(0, 1200.0, -300.0)],
            "the fruit's own record gives it its speed, and the cooker keeps it"
        );
        assert_eq!(object_atc(&rows, &words, 1), vec![(1, 2)], "…beside the window that state arms for itself");

        // A row the sheet cannot draw is dropped, and the word written on
        // the row after it stays on the row the game will actually play.
        let beyond: FrameLines = vec![(9, false, 400), (1, false, 1), (1, false, 0)];
        assert_eq!(object_launch(&beyond, &[vec![], words[0].clone(), vec![]], 1), vec![(0, 1200.0, -300.0)]);

        // The state's own `F=`/`T=`/`G=` line is physics, not a fling,
        // and no other row word reads as one.
        assert_eq!(object_atc(&rows, &[vec!["F 1200".into()], vec![], vec![]], 1), Vec::new());
        let plain = vec![
            vec!["ATC_ON".into()],
            vec!["WAIT K_GEN1".into()],
            vec!["GOTO_REL 2".into()],
            vec!["I -320,-250".into()],
        ];
        assert_eq!(object_launch(&rows, &plain, 1), Vec::new());
    }

    /// ZARIA.02's `[A_DEAD]` — the crocodile of `CROCODIL.MOV`, as its
    /// lines parse: fifteen art rows, the crown word on the first, a
    /// long picture-hold, and the level-change word on the row after it.
    /// The word stays on its row — including the rows that draw nothing,
    /// which are rows the game plays and count in the numbering.
    #[test]
    fn the_level_change_word_stays_on_the_row_that_wrote_it() {
        let mut rows: FrameLines = (1..=15).map(|row_number| (row_number, false, 200)).collect();
        rows.push((0, false, 7000));
        rows.push((0, false, 100));
        let mut words: Vec<Vec<String>> = rows.iter().map(|_| vec![]).collect();
        words[0] = vec!["lock".into(), "smpauto".into(), "GEN AC_SHOW_CROWN".into()];
        words[16] = vec!["GEN AC_XCHG_LEVEL".into()];
        assert_eq!(
            object_gen(&rows, &words, 15),
            vec![(0, "AC_SHOW_CROWN".into()), (16, "AC_XCHG_LEVEL".into())],
            "the death's two words keep their rows, holds counted"
        );
        // A row the sheet cannot draw is dropped, and its word with it —
        // the same law as the attack windows: a word on an unplayable
        // row is a word nobody hears.
        rows.push((30, false, 200));
        words.push(vec!["GEN AC_BREAK_NEXT".into()]);
        assert_eq!(
            object_gen(&rows, &words, 15),
            vec![(0, "AC_SHOW_CROWN".into()), (16, "AC_XCHG_LEVEL".into())],
            "a word on a row the sheet cannot draw goes with the row"
        );
        // No word, nothing carried — every other animal's states.
        assert_eq!(object_gen(&rows, &words.iter().map(|_| vec![]).collect::<Vec<_>>(), 15), Vec::new());
    }

    /// A test state: a named sheet, a timeline of frame indices, and the
    /// one window it arms. Everything else an `ObjectAnim` carries is not
    /// in play here.
    fn pose_state(sheet: &str, frames: &[usize], atc: Vec<(usize, usize)>) -> ObjectAnim {
        ObjectAnim {
            state: "A_ATAK".into(),
            sheet: sheet.into(),
            frame: 0,
            mirrored: false,
            timeline: frames.iter().map(|frame| (*frame, 400, true)).collect(),
            atc,
            contact: None,
            loops: Vec::new(),
            launch: Vec::new(),
            sound: None,
            time: None,
            signals: Vec::new(),
            by_x: false,
            solid: None,
            gate: None,
            transitions: Vec::new(),
            physics: None,
        }
    }

    /// THE NAME RULE AND THE PLACE RULE, on words this repository's belts
    /// really write. The FAMILY is the name — `CYFR*`/`LIT*` is the
    /// interface's digits, nothing else is — and WHICH counter a strip
    /// counts is its authored place, never its spelling: KADMAR.07 writes
    /// `LITM` for its lives and `LITMM` for its fruit, ZARIA.01 writes
    /// `CYFRYD` and `CYFRY_M`, and ZARIA.02, ENA.03, RAN.01, KADMAR2 and
    /// SADES.06 each spell a counter differently again. The end-to-end half
    /// of the law — every one of them drawing the reference block's
    /// geometry — is `cook_e2e::every_belt_draws_the_one_digit_font`, and
    /// the records themselves are counted by `tests/digit_font_census.rs`.
    /// (The user, 2026-12-06: "hud in zaria 1 have other font of lives and
    /// coconut counter that zaria 2, zaria 2 should have like zaria 1".)
    #[test]
    fn the_digit_rule_reads_the_family_in_the_name_and_the_counter_in_the_place() {
        // The lives end of every belt this repository has read is x=40..50;
        // the fruit end is x=285..291. Half the authored screen is the line.
        for stem in ["cyfryd", "cyfry-d", "cyfry_d", "litt", "lit", "litm", "CYFRY_M", "litmm"] {
            assert_eq!(digit_kind(stem, 40), Some(0), "{stem} at the lives end counts the lives");
            assert_eq!(digit_kind(stem, 50), Some(0), "{stem} at KADMAR.07's lives end counts the lives");
            assert_eq!(digit_kind(stem, 291), Some(1), "{stem} at the fruit end counts the fruit");
        }
        // Not digits, at either end: the meter, the slot, the bowl, the crown.
        for stem in ["energia", "tools", "ikoko", "crown", "glowa1", "korona", "gotowe", "igwiaz"] {
            assert_eq!(digit_kind(stem, 40), None, "{stem} is not a digit strip");
            assert_eq!(digit_kind(stem, 291), None, "{stem} is not a digit strip");
        }
    }

    /// The digit records of the reference block answer for every block
    /// this repository has read, and no other belt part is reached.
    #[test]
    fn the_digits_answer_from_the_reference_block_whatever_the_level_names() {
        let Some(root) = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data").canonicalize().ok() else {
            eprintln!("skip: the CD's ETAPY is not here, and `data/` is a local copy of the originals");
            return;
        };
        let cd = std::fs::read(root.join("ETAPY")).expect("the CD's ETAPY reads");
        let cd = ll_format::llrs::Container::parse(&cd).expect("the CD's ETAPY parses");
        let hd = std::fs::read(root.join("original/hd/ETAPY")).expect("the HD ETAPY is carried here");
        let hd = ll_format::llrs::Container::parse(&hd).expect("the HD ETAPY parses");
        // Every spelling the staged belts write, at both ends of the belt.
        for (level, stems) in [
            ("ZARIA.01", ["cyfryd", "cyfry_m"]),
            ("ZARIA.02", ["litt", "litm"]),
            ("ENA.03", ["cyfry_d", "litm"]),
            ("KADMAR.07", ["litm", "litmm"]),
            ("RAN.01", ["lit", "litm"]),
            ("KADMAR2", ["cyfry_d", "cyfry_m"]),
            ("SADES.06", ["cyfry_d", "cyfry_m"]),
        ] {
            for (across, kind) in [(40usize, 0usize), (291, 1)] {
                for stem in stems {
                    let (_, record, from) = belt_art(stem, i32::try_from(across).unwrap(), &cd, &hd, level)
                        .expect("the interface digits answer from some block: the CD carries them");
                    assert_eq!(
                        record.name.as_deref(),
                        Some(INTERFACE_DIGITS[kind]),
                        "{level}'s {stem} at across={across} draws the one digit font"
                    );
                    assert_eq!(
                        from.as_deref(),
                        (level != CANONICAL_BELT_FONT).then_some(CANONICAL_BELT_FONT),
                        "from the reference block for every level that is not the reference block — its own block answering is no borrow to say"
                    );
                }
            }
        }
        // The parts that are not digits keep their own record's art.
        for level in ["ZARIA.02", "ENA.03"] {
            for stem in ["energia", "ikoko", "tools"] {
                let (_, record, from) = belt_art(stem, 3, &cd, &hd, level).expect("the level carries its own part");
                assert_eq!(record.name.as_deref(), Some(format!("{}.SEQ", stem.to_uppercase()).as_str()));
                assert_eq!(from, None, "{level}'s {stem} is its own record's art, digit law or no digit law");
            }
        }
    }

    /// A gait the state's own rows command IS locomotion. RAN.01's 184
    /// clouds are `BY_TIME` drifters with authored `bounds=`, `damage=`
    /// and `energy=` (chmury.des), and the load said `creatures alive: 0`
    /// because only the `BY_X`/`DANGER` words reached the placement's
    /// physics (the RAN.01 census answer 4). A loop that commands nothing
    /// — the bats, the smoke, the `ANIBACK` cells — stays decor.
    #[test]
    fn a_gait_the_states_own_rows_command_is_a_mover() {
        let flags = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect::<Vec<String>>();
        let still = ObjectPhysics { accel: [0.0, 0.0], cap: [0.0, 0.0], gravity: [0.0, 0.0] };
        let drift = ObjectPhysics { accel: [-10.0, 0.0], cap: [5.0, 5.0], gravity: [0.0, 0.0] };
        assert!(owns_a_movers_gait(&flags(&["BY_X"]), &still), "the control word answers, as it always did");
        assert!(
            owns_a_movers_gait(&flags(&["BY_TIME", "DANGER"]), &still),
            "the authored hostile flag answers, as it always did"
        );
        assert!(
            owns_a_movers_gait(&flags(&["BY_TIME"]), &drift),
            "a BY_TIME gait that commands 5 px/s moves the body: RAN's clouds"
        );
        assert!(
            !owns_a_movers_gait(&flags(&["BY_TIME"]), &still),
            "a loop of pictures that commands no speed is decor: the bats, the smoke, the ANIBACK cells"
        );
    }

    /// The same borrow for an interface ICON, with the first two steps
    /// swapped: the level's own block answers first, and only a hole is
    /// borrowed — the reference block, then any block in the container's
    /// own order (`pipeline::icon_art`, the RAN.01 census answer 3,
    /// docs/roadmap/v0.3-0.9.md). The bytes are the census's, measured
    /// over `data/ETAPY` on 2026-12-06: RAN.01's block carries no
    /// `IKOKO.SEQ` and no `CROWN.SEQ`; five blocks carry one and the same
    /// `IKOKO.SEQ` and KADMAR.07 another one; three blocks carry three
    /// different `CROWN.SEQ`, and ENA2 stands first in the container's
    /// order.
    #[test]
    fn an_icon_the_levels_own_block_lacks_is_borrowed_and_its_own_art_always_wins() {
        let Some(root) = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data").canonicalize().ok() else {
            eprintln!("skip: the CD's ETAPY is not here, and `data/` is a local copy of the originals");
            return;
        };
        let cd = std::fs::read(root.join("ETAPY")).expect("the CD's ETAPY reads");
        let cd = ll_format::llrs::Container::parse(&cd).expect("the CD's ETAPY parses");
        let hd = std::fs::read(root.join("original/hd/ETAPY")).expect("the HD ETAPY is carried here");
        let hd = ll_format::llrs::Container::parse(&hd).expect("the HD ETAPY parses");

        // RAN.01's two holes are answered, and by the record the census
        // measured: the one `IKOKO.SEQ` is one icon, so the reference
        // block answers it as it answers the digits.
        let (_, record, from) =
            belt_art("ikoko", 285, &cd, &hd, "RAN.01").expect("five blocks carry the one IKOKO.SEQ");
        assert_eq!(record.name.as_deref(), Some("IKOKO.SEQ"));
        assert_eq!(
            from.as_deref(),
            Some(CANONICAL_BELT_FONT),
            "an interface hole is answered by the reference block, as a digit hole is"
        );

        // `CROWN.SEQ` is not one record, so the container's own order is
        // what decides — read here, not remembered from the census.
        let (_, record, from) = belt_art("crown", 30, &cd, &hd, "RAN.01").expect("three blocks carry a CROWN.SEQ");
        assert_eq!(record.name.as_deref(), Some("CROWN.SEQ"));
        let first_holder = cd
            .slots()
            .iter()
            .filter(|slot| slot.id == 2)
            .find(|slot| cd.block_find(slot, "CROWN.SEQ").ok().flatten().is_some())
            .and_then(|slot| slot.name.clone());
        assert_eq!(from.as_deref(), first_holder.as_deref(), "the first block the container's order reaches");
        assert_eq!(first_holder.as_deref(), Some("ENA2"), "measured 2026-12-06: ENA2 stands first of the three");

        // A borrow fills a hole; it never replaces an authored record.
        // KADMAR.07 spells its coconut meter and its crown `IKOKO` and
        // `KOR`, and both of them are its own.
        for (level, stem) in [
            ("ZARIA.01", "ikoko"),
            ("ZARIA.02", "crown"),
            ("KADMAR.07", "ikoko"),
            ("KADMAR.07", "kor"),
            ("RAN.01", "korona"),
        ] {
            let (_, record, from) = belt_art(stem, 30, &cd, &hd, level).expect("{level} carries its own {stem}");
            assert_eq!(record.name.as_deref(), Some(format!("{}.SEQ", stem.to_uppercase()).as_str()));
            assert_eq!(from, None, "{level}'s {stem} is its own record's art: a borrow only ever fills a hole");
        }
    }

    /// The row a blow belongs on is the row its ART reaches on, inside the
    /// window the record armed — not the window's opening row, which is
    /// the swing under way. Compared against the pose the animal stands
    /// in, so a walk cycle's own bob never reads as a swing; a state whose
    /// art neither reaches out nor moves names no row at all, and the
    /// engine keeps its own reading of that strike.
    #[test]
    fn a_blow_belongs_to_the_row_its_art_reaches_on() {
        let ink = |dx: i32| -> Vec<(i32, i32)> {
            (0..20).map(|column| (column + dx, 0)).chain((0..20).map(|row| (0, row))).collect()
        };
        let mut poses: BTreeMap<String, Vec<(i32, i32)>> = BTreeMap::new();
        for row_number in 0..9 {
            let dx = match row_number {
                3 => 1,
                4 => 9,
                5 => 2,
                _ => 0,
            };
            poses.insert(format!("atk:{row_number}"), ink(dx));
        }
        poses.insert("rest:0".into(), ink(0));

        let anim = pose_state("atk", &(0..9).collect::<Vec<_>>(), vec![(3, 7)]);
        assert_eq!(
            contact_row(&poses, &ink(0), &anim),
            Some(4),
            "the furthest pose inside 3..=7, one row after the window opens"
        );

        // A window the art never reaches out inside arms nothing: the
        // engine keeps its own reading of that strike.
        let still = pose_state("atk", &(0..9).collect::<Vec<_>>(), vec![(0, 2)]);
        assert_eq!(contact_row(&poses, &ink(0), &still), None);

        // No window, and no standing pose to compare against: the same.
        let unarmed = pose_state("atk", &(0..9).collect::<Vec<_>>(), Vec::new());
        assert_eq!(contact_row(&poses, &ink(0), &unarmed), None);
        assert_eq!(contact_row(&poses, &[], &anim), None);
    }

    /// THE REACH OUTRANKS THE CHANGE, AND THE EARLIER ROW WINS (the user,
    /// 2026-12-05, on ZARIA.02's snake: "demage is taken when animation is
    /// extended as far as possible during the attack"). Here the pose that
    /// puts its ink furthest out is row 4 — a head as far extended as it
    /// goes; the pose that moves the body most is row 5, which is a body
    /// already thrown past it. Asked the old way, by the change alone, the
    /// answer was 5 and the blow landed on the way back.
    #[test]
    fn the_row_its_reach_is_out_wins_over_the_row_its_body_moves_most() {
        let stands = |dx: i32| -> Vec<(i32, i32)> {
            (0..20).map(|column| (column + dx, 0)).chain((0..20).map(|row| (0, row))).collect()
        };
        let mut poses: BTreeMap<String, Vec<(i32, i32)>> = BTreeMap::new();
        for row_number in 0..9 {
            let pose = match row_number {
                // Row 4: the strike itself — ink to x=28, the body barely
                // moved. The widest the picture ever gets.
                4 => stands(9),
                // Row 5: the same reach is already in (x=27) and the whole
                // animal has shifted clear off its standing pose.
                5 => (0..20).map(|column| (column + 8, -20)).chain((0..20).map(|row| (0, row - 20))).collect(),
                _ => stands(0),
            };
            poses.insert(format!("atk:{row_number}"), pose);
        }
        poses.insert("rest:0".into(), stands(0));

        let anim = pose_state("atk", &(0..9).collect::<Vec<_>>(), vec![(3, 7)]);
        assert_eq!(
            contact_row(&poses, &stands(0), &anim),
            Some(4),
            "row 4 is where the picture is out furthest; row 5 only moves the body further, \
             and a blow there is a blow spent as the strike comes back in"
        );
    }

    /// The pose an actor is measured FROM is the one it stands in: the
    /// first real art row of A_RUN, authored pacing rows skipped, and the
    /// first state of the script when it has no A_RUN at all.
    #[test]
    fn a_pose_is_measured_from_the_standing_pose_of_the_same_object() {
        let mut run = pose_state("move", &[], Vec::new());
        run.state = "A_RUN".into();
        run.timeline = vec![(manifest::NO_ART_FRAME, 0, true), (2, 4, true)];
        assert_eq!(rest_pose_key(&[run.clone()]), "move:2");

        let other = pose_state("atk", &[0], Vec::new());
        let one = std::slice::from_ref(&other);
        assert_eq!(
            rest_pose_key(&[one[0].clone(), run.clone()]),
            "move:2",
            "A_RUN, whatever order the script wrote its states in"
        );
        assert_eq!(rest_pose_key(one), "atk:0", "and the first state it has, when there is no A_RUN");
    }

    /// The descriptor is read from the records THIS repository carries,
    /// and the chapter stem comes from the record's own name — the same
    /// naming the shipped game uses for the chapter's film. No disc, no
    /// reference tree: the path is unreachable and the cook never asks.
    #[test]
    fn the_level_descriptor_is_read_from_the_vendored_records() {
        let root = std::env::temp_dir().join("leo-pipeline-test-vendored-des");
        let _ = std::fs::remove_dir_all(&root);
        let des = root.join("originals/des");
        std::fs::create_dir_all(&des).expect("a staged record dir");
        // Two records: the level's, and a sibling it must not answer with.
        std::fs::write(des.join("ZARIA1.DES"), "dir=zaria.01\npozycja=50,640\nplatformy=zaria_a.plt\n").unwrap();
        std::fs::write(des.join("KARA.DES"), "dir=kara.07\npozycja=1,2\n").unwrap();

        let laws = crate::bake_laws::BakeLaws { default: "DEATD.MOD".into(), owned: Vec::new() };
        let opts = CookOptions {
            data: &root,
            originals: &root.join("originals"),
            // Unreachable on purpose: the record is here, so it is not asked for.
            reference: &root.join("no-such-disc"),
            out: &root.join("out"),
            level: "ZARIA.01",
            laws: &laws,
        };
        let (stem, level_des) = find_level(&opts).expect("the staged record answers");
        assert_eq!(stem, "ZARIA1", "the record's name is the chapter stem");
        assert_eq!(level_des.get("pozycja"), Some("50,640"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The world is the extent the level's OWN records state, not the
    /// size of the picture one of its layers happens to be. The shape is
    /// RAN.01's (the census, docs/roadmap/v0.3-0.9.md §CENSUS, RAN.01,
    /// answer 2): `RAN.DES` states `back_rect=0,0,28800,400`, its
    /// `ran.blk` puts faces at x=-1 and x=28880, its `ran.plt` runs the
    /// ground to x=28799 — and the `main_back` picture is 3200 wide, a
    /// ninth of the level. Today's cook plays the first 3200 of it.
    #[test]
    fn a_levels_world_is_the_extent_its_own_records_state() {
        let des =
            des::LevelDes::parse("back_rect=0,0,28800,400\nlew_rect=0,0;28800,400\n").expect("a stated rect parses");
        let ground = vec![
            vec![PointI32 { left: 0, top: 399 }, PointI32 { left: 28799, top: 399 }],
            vec![PointI32 { left: -1, top: 0 }],
        ];
        let walls = vec![
            // RAN.BLK's own faces: the left one runs to y=450, fifty px
            // under a 400-tall level. A face says how far, never how deep.
            Blockade { left: -1, top: 0, length: 450 },
            Blockade { left: 28880, top: 0, length: 400 },
        ];
        let world = the_levels_own_extent(&des, SizeU32 { width: 3200, height: 400 }, &ground, &walls);
        assert_eq!((world.width, world.height), (28880, 400), "the farthest coordinate its records name");
    }

    /// A level that states NO extent keeps the picture it was painted
    /// on — the law its acceptance was measured under. ZARIA.01 and
    /// ZARIA.02 write `back_rect=` empty, and their own `.PLT` records
    /// carry lines far outside their worlds: ZARIA.01's
    /// `ZARIA_A.PLT` line 46 is a floor at y=1500 running to x=3000,
    /// ZARIA.02's `ZARIA_B.PLT` line 25 ends 49 px past its 2240-wide
    /// backdrop. Nothing states those as the world's edge, so nothing
    /// moves an accepted level's camera.
    #[test]
    fn a_level_that_states_no_extent_keeps_the_backdrop_it_was_painted_on() {
        let des = des::LevelDes::parse("lew_rect=0,0;1000,1000\nback_rect=\n").expect("an empty back_rect parses");
        let ground = vec![
            vec![PointI32 { left: -100, top: 1500 }, PointI32 { left: 3000, top: 1500 }],
            vec![PointI32 { left: 2230, top: 699 }],
        ];
        let world = the_levels_own_extent(&des, SizeU32 { width: 2240, height: 700 }, &ground, &[]);
        assert_eq!((world.width, world.height), (2240, 700), "no statement, no move");
    }

    /// A stated rect that its own geometry outruns is extended by the
    /// geometry: ENA.03 states 5169 while its ground runs to 7500 (the
    /// ENA.03 census, answer 1 — `blokady` at 0/5170, the descriptor's
    /// rect, the polyline to 7500). The statement opens the door; the
    /// walkable records widen it.
    #[test]
    fn geometry_that_outruns_a_stated_rect_widens_it() {
        let des = des::LevelDes::parse("back_rect=0,0,5169,574\n").expect("a stated rect parses");
        let ground = vec![vec![PointI32 { left: 0, top: 570 }, PointI32 { left: 7500, top: 570 }]];
        // ENA1.BLK, verbatim: both faces are authored 1000 deep, under a
        // level that is 574 tall. They say where the world stops, not how
        // far down it goes.
        let walls = vec![Blockade { left: 0, top: 0, length: 1000 }, Blockade { left: 5170, top: 0, length: 1000 }];
        let world = the_levels_own_extent(&des, SizeU32 { width: 960, height: 574 }, &ground, &walls);
        assert_eq!((world.width, world.height), (7500, 574), "the farthest record wins");
    }
}
