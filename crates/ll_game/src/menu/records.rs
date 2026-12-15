//! The reading of the game's own screens. What the map wears and the
//! boot chain walks come first from the screens bundle the cook wrote
//! (`--screens`, `ll-cook screens`): its manifest names the films and
//! lists the pictures, and its sheets carry them already drawn. Only
//! where that bundle is not is the raw source read — the `MENU` block
//! of the `ANIMACJE` container decoded at play time, and the films
//! under `--data` — the reading this module shipped before the bundle
//! existed, kept as the fallback and pinned equal to the cooked one.
//! Nothing here draws or uploads: the shapes these return are `art`'s,
//! the places they land on are `laws`', and only `flow` puts a pixel
//! on a screen. A missing bundle, container, block or record is never
//! a launch's end — the layout still counts, and the layout stands on
//! its fallbacks. (Moved out of the module root on 2026-12-03, the
//! menu-structure step of docs/roadmap/v0.2.md; the readings,
//! measurements and skip laws below are unchanged, word for word where
//! they were written.)

use std::path::{Path, PathBuf};

use ll_format::{llrs, pcx, seq};

use super::{
    AUTHORED_LABEL_ROOT, AUTHORED_LABELS, ArrowArt, Art, CORNERS, Composed, MAX_CHAPTER_RECORDS, OPTION_ITEMS,
    ValueArt, WordArt,
};

/// The bundle the game's OWN media is carried in: the map's pictures,
/// the credits portraits, the two screen tunes, the boot and credits
/// films. The cook wrote it (`ll_cook::screens`, `ll-cook screens`); the
/// launch reads it like any other bundle — through its manifest — so the
/// menu and the boot screens no longer need the raw containers to be
/// present. It belongs to no level, so no `--assets` word names it: the
/// in-repo default, same spelling as the catalog and the authored label.
pub const SCREENS_BUNDLE: &str = "assets_cooked/screens";

/// The three raw boot films, under the names the game's own directory
/// carries them by — the fallback for a checkout with no cooked screens
/// bundle, which is what `--data` was for before the screens bundle
/// existed (`docs/asset-pipeline.md` §Input trees reference).
const RAW_BOOT_FILMS: [&str; 3] = ["LOGO.IS", "PRAWA.IS", "INTRO_P.IS"];

/// Read the screens bundle's manifest. `None` with the reason is the
/// same answer a level bundle gets when its manifest is not there or is
/// of another format version (`assets::load`): the parts it carried
/// stand without their art, and the game goes on.
pub fn read_screens_manifest(bundle: &Path) -> Option<ll_format::manifest::Manifest> {
    let file = bundle.join("manifest.ron");
    let text = match std::fs::read_to_string(&file) {
        Err(cause) => {
            log::debug!("no screens manifest in {}: {cause}", bundle.display());
            return None;
        }
        Ok(text) => text,
    };
    match ron::from_str::<ll_format::manifest::Manifest>(&text) {
        Ok(manifest) if manifest.format_version != ll_format::manifest::FORMAT_VERSION => {
            log::warn!(
                "the screens manifest is format_version {} (this engine knows {}) — re-cook it; the screens stand \
                 without what it lists",
                manifest.format_version,
                ll_format::manifest::FORMAT_VERSION
            );
            None
        }
        Ok(manifest) => Some(manifest),
        Err(cause) => {
            log::warn!("{} does not parse: {cause} — the screens stand without what it lists", file.display());
            None
        }
    }
}

/// The boot screens: the GAME's own three, in the order a launch walks
/// them — the company's logo film, the rights screen, the intro
/// (`LOGO.IS`, `PRAWA.IS`, `INTRO_P.IS`). The user set that order for
/// this engine on 2026-12-02 ("first company logo, then law informations,
/// than intro"); it is also the order the original boots in, which this
/// repository checked against the game's own records of its screens on
/// 2026-12-02 and now pins as its own (the test below; the earlier
/// order this module shipped is corrected in the dated JOURNAL entry of
/// that date).
///
/// **The order is read, not hardcoded, when the screens bundle is here**:
/// the cook lists the boot films in that order (`ll_cook::screens::FILMS`),
/// and `films:` with role `boot` IS the chain — a bundle that carries two
/// of them boots with two. Without the bundle the module's own name list
/// stands, as it did before the screens bundle was cooked, aimed at
/// `--data`, the local copy of the game's directory (those originals are
/// gitignored and hash-pinned in `docs/provenance.md`). Either way a file
/// that is not there is skipped with a word, exactly as a level bundle
/// without a card opens unframed — a game missing one boot screen still
/// starts (`a_launch_without_boot_screens_opens_on_the_menu`). The reader
/// (`ll_format::is`, byte-exact against the original's codec) is the same
/// one the level films ride.
#[must_use]
pub fn chain(bundle: &Path, data: &Path) -> Vec<PathBuf> {
    if let Some(manifest) = read_screens_manifest(bundle) {
        let queue: Vec<PathBuf> = manifest
            .films
            .iter()
            .filter(|film| film.role == ll_format::manifest::FILM_BOOT)
            .map(|film| bundle.join(&film.file))
            .filter(|path| path.is_file())
            .collect();
        if !queue.is_empty() {
            return queue;
        }
        log::info!("the screens bundle lists no boot films: passing to the raw ones");
    }
    RAW_BOOT_FILMS.iter().map(|film| data.join(film)).filter(|path| path.is_file()).collect()
}

/// The one film a screen asks for, by role (`FILM_CREDITS` for the map's
/// `autorzy`): the manifest's path if the bundle lists it and carries it,
/// `None` otherwise — the caller then answers as it does when a picture
/// is not, with words instead of a film.
#[must_use]
pub fn film_for_role(bundle: &Path, role: &str) -> Option<PathBuf> {
    let manifest = read_screens_manifest(bundle)?;
    let film = manifest.films.iter().find(|film| film.role == role)?;
    let path = bundle.join(&film.file);
    path.is_file().then_some(path)
}

/// The map's art: first the screens bundle's cooked sheets
/// (`read_art_cooked`), and only without them the records decoded out
/// of `<data>/ANIMACJE` (`read_art_raw`). Either way nothing here is a
/// failure worth stopping a launch for: an absent bundle, an absent
/// container, an absent block, an undecodable record all answer the
/// same way — that part stands without its art, and the layout still
/// counts: `words` always carries one entry per offered corner and
/// `arrows` one per chapter the map HAS — every chapter the records
/// carry in order, plus any the catalog lists beyond them — each
/// `None` where no art was read.
pub fn read_art(bundle: &Path, data: &Path, catalog_len: usize) -> Art {
    read_art_cooked(bundle, catalog_len).unwrap_or_else(|| read_art_raw(data, catalog_len))
}

/// The same art read out of the screens bundle the cook wrote: the
/// sheets ARE the block's records, drawn once with the block's own
/// palette (`ll_cook::screens::bake_block`), their frames carried by
/// the manifest exactly as the records authored them. `None` — with the
/// reason said once — when the bundle or the map's own backdrop is not
/// in it; the caller then asks the container, as it did before the
/// bundle existed. The two readings are the same picture, pixel for
/// pixel and anchor for anchor — `the_cooked_sheets_are_the_same_
/// pictures_the_records_decode` pins that against both inputs.
fn read_art_cooked(bundle: &Path, catalog_len: usize) -> Option<Art> {
    let manifest = read_screens_manifest(bundle)?;
    let find = |name: &str| -> Option<&ll_format::manifest::SpriteSheet> {
        manifest.sheets.iter().find(|sheet| sheet.name == name)
    };
    // The map has one arrow per chapter it HAS, exactly as through the
    // container: every chapter the bundle carries in order from
    // `level01`, and the catalog's count too, whichever is more.
    let chapters =
        (1..=MAX_CHAPTER_RECORDS).take_while(|chain_index| find(&format!("level{chain_index:02}")).is_some()).count();
    let image = |name: &str| -> Option<image::RgbaImage> {
        let sheet = find(name)?;
        image::ImageReader::open(bundle.join(&sheet.png))
            .ok()?
            .with_guessed_format()
            .ok()?
            .decode()
            .ok()
            .map(|img| img.to_rgba8())
    };
    let mut art = Art { words: CORNERS.iter().map(|_| WordArt::default()).collect(), ..Art::default() };
    // The authored labels come first here too: they belong to the
    // repository, not to either carrier, and a game with no pictures
    // still shows them.
    read_authored_at(Path::new(AUTHORED_LABEL_ROOT), &mut art);
    art.arrows = (0..chapters.max(catalog_len)).map(|_| None).collect();
    let back = image("back")?;
    let (bw, bh) = (back.width() as usize, back.height() as usize);
    art.back = Some((back.into_raw(), bw, bh));
    // The palette question is answered at cook time: every `.SEQ` in
    // the bundle was drawn with `BACK.PCX`'s own tail, and every
    // `.PCX` with its own. A bundle cooked without the block's palette
    // carries no word sheets at all, and every read below answers
    // `None` — the same stand-without-art as the container path.
    for (chain_index, corner) in CORNERS.iter().enumerate() {
        // The sheet's name is the record's stem, lowercased — the cook's
        // spelling (`ll_cook::screens::bake_block`), one rule for both.
        let stem = corner.record().rsplit_once('.').map_or(String::new(), |(sheet, _)| sheet.to_ascii_lowercase());
        if let (Some(img), Some(sheet)) = (image(&stem), find(&stem)) {
            art.words[chain_index] = word_pair_sheets(&img, &sheet.frames);
        }
    }
    for (chain_index, slot) in art.arrows.iter_mut().enumerate() {
        let stem = format!("level{:02}", chain_index + 1);
        if let (Some(img), Some(sheet)) = (image(&stem), find(&stem)) {
            // Frame 2 is not read: it is a grey repainting of the
            // arrow (the why is ArrowArt's own doc); the press is a move.
            *slot = Some(ArrowArt {
                pose: compose_frames(&img, &sheet.frames, |frame_index| frame_index == 0),
                start: compose_frames(&img, &sheet.frames, |frame_index| frame_index == 1),
                name: compose_frames(&img, &sheet.frames, |frame_index| frame_index == 3),
            });
        }
    }
    if let (Some(img), Some(sheet)) = (image("opcjebk"), find("opcjebk")) {
        art.form = compose_frames(&img, &sheet.frames, |frame_index| frame_index == 0);
    }
    let pair = |stem: &str| -> ValueArt {
        let (Some(img), Some(sheet)) = (image(stem), find(stem)) else { return ValueArt::default() };
        let one = |plain: usize, emph: usize| WordArt {
            plain: compose_frames(&img, &sheet.frames, |frame_index| frame_index == plain),
            emphasis: compose_frames(&img, &sheet.frames, |frame_index| frame_index == emph),
        };
        let frames = sheet.frames.len();
        ValueArt { off: Some(one(0, 1)), on: if frames >= 4 { Some(one(2, 3)) } else { None } }
    };
    art.values.difficulty = pair("trudn");
    art.values.yes_no = pair("taknie");
    let word = |stem: &str| -> WordArt {
        let (Some(img), Some(sheet)) = (image(stem), find(stem)) else { return WordArt::default() };
        word_pair_sheets(&img, &sheet.frames)
    };
    art.ok = word("plok");
    art.cancel = word("anuluj");
    art.slider = word("scroll");
    if let (Some(img), Some(sheet)) = (image("options"), find("options")) {
        // `OPTIONS.PCX` is a whole plate with its own colours: one
        // frame, no anchor, no cutting-out.
        art.options = Some((img.into_raw(), sheet.size.width as usize, sheet.size.height as usize));
    }
    if let (Some(img), Some(sheet)) = (image("mouse"), find("mouse")) {
        art.pointer = compose_frames(&img, &sheet.frames, |frame_index| frame_index == 0);
    }
    Some(art)
}

/// One word record's pair, read from its sheet: frame 0 plain, the
/// rest emphasized — the same pair law as `word_pair`, whichever
/// carried the frames.
fn word_pair_sheets(img: &image::RgbaImage, frames: &[ll_format::manifest::SpriteFrame]) -> WordArt {
    WordArt {
        plain: compose_frames(img, frames, |frame_index| frame_index == 0),
        emphasis: compose_frames(img, frames, |frame_index| frame_index > 0),
    }
}

/// The chosen frames of one sheet, composed into ONE picture. Frames
/// are read **frame-locally** — a pixel of frame `k` stands at `pixel
/// − that frame's own anchor` — which is the raw path's law exactly:
/// a `.SEQ`'s poses are authored to land at ONE place, each frame's
/// anchor written to compensate its own canvas, so adding the strip's
/// `frame.left` offset here (the offset the RENDERER needs to find a
/// frame inside the PNG) would slide every pose after the first a
/// canvas-width to the right. `the_cooked_sheets_are_the_same_pictures_
/// the_records_decode` is what keeps that arithmetic pinned: anchors
/// must match, not just pixels. Opaque pixels only: the cook's mask
/// holes are transparent, and alpha-0 is what the raw mask's 0 meant.
fn compose_frames(
    img: &image::RgbaImage,
    frames: &[ll_format::manifest::SpriteFrame],
    take: impl Fn(usize) -> bool,
) -> Option<Composed> {
    let mut placed: Vec<(i32, i32, [u8; 4])> = Vec::new();
    for (frame_index, frame) in frames.iter().enumerate() {
        if !take(frame_index) {
            continue;
        }
        for row in 0..frame.height {
            for column in 0..frame.width {
                let pixel = img.get_pixel(frame.left + column, frame.top + row);
                if pixel[3] == 0 {
                    continue;
                }
                placed.push((column as i32 - frame.source_anchor.left, row as i32 - frame.source_anchor.top, pixel.0));
            }
        }
    }
    compose_rgba(&placed)
}

/// Normalize placed pixels into one picture — the union's bounds, and
/// the anchor that keeps it standing where its frames' own anchors
/// stood (docs/engine-conventions.md §Sprite anchors are subtracted).
/// Shared by both readings: the raw path feeds it indices through the
/// palette, the cooked path pixels already drawn.
fn compose_rgba(placed: &[(i32, i32, [u8; 4])]) -> Option<Composed> {
    if placed.is_empty() {
        return None;
    }
    let left_edge = placed.iter().map(|(left, _, _)| *left).min()?;
    let top_edge = placed.iter().map(|(_, top, _)| *top).min()?;
    let width = (placed.iter().map(|(left, _, _)| *left).max()? - left_edge + 1) as usize;
    let height = (placed.iter().map(|(_, top, _)| *top).max()? - top_edge + 1) as usize;
    let mut rgba = vec![0u8; width * height * 4];
    for (left, top, [red, green, blue, alpha]) in placed {
        let pixel = ((*top - top_edge) as usize * width + (*left - left_edge) as usize) * 4;
        rgba[pixel] = *red;
        rgba[pixel + 1] = *green;
        rgba[pixel + 2] = *blue;
        rgba[pixel + 3] = *alpha;
    }
    Some(Composed { rgba, width, height, anchor: [-left_edge, -top_edge] })
}

/// Read the map's records from `<data>/ANIMACJE`, decoded at play time
/// — the reading that stood before the screens bundle was cooked, kept
/// as the fallback for a checkout without it and the cross-check the
/// cooked sheets are pinned against. Nothing here is a
/// failure worth stopping a launch for: an absent container, an absent
/// block, an undecodable record all answer the same way — that part
/// stands without its art, and the layout still counts: `words` always
/// carries one entry per offered corner and `arrows` one per chapter
/// the map HAS — every chapter the container carries in order, plus
/// any the catalog lists beyond them — each `None` where no art was
/// read. The palette is `BACK.PCX`'s own tail:
/// the block's records carry none, and the map is drawn with exactly
/// that palette, so the words' greens and the arrows' reds are the
/// records'. `OPTIONS.PCX` is read with its OWN palette: it is a whole
/// plate, not a picture cut out of one.
pub fn read_art_raw(data: &Path, catalog_len: usize) -> Art {
    let mut art = Art { words: CORNERS.iter().map(|_| WordArt::default()).collect(), ..Art::default() };
    // The authored labels come first: they belong to the repository, not
    // to the container, and a game with no records still shows them.
    read_authored_at(Path::new(AUTHORED_LABEL_ROOT), &mut art);
    let Ok(bytes) = std::fs::read(data.join("ANIMACJE")) else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let Ok(container) = llrs::Container::parse(&bytes) else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let Some(block) = container.find("MENU") else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let Ok(records) = container.block(block) else {
        art.arrows = (0..catalog_len).map(|_| None).collect();
        return art;
    };
    let find = |name: &str| -> Option<Vec<u8>> {
        let found = records.iter().find(|listed| listed.id != 0 && listed.name.as_deref() == Some(name))?;
        container.payload(found).ok().map(|payload| payload.to_vec())
    };
    // The map has one arrow per chapter it HAS: every chapter the
    // container carries in order from LEVEL01, and the catalog's count
    // too, whichever is more — a listed level never goes unarrowed, and
    // an uncompiled chapter the record carries stands on its own art.
    art.arrows = (0..chapter_count(&find).max(catalog_len)).map(|_| None).collect();
    let Some(palette) = read_back(&find, &mut art) else { return art };
    read_words(&find, &mut art, &palette);
    read_arrows(&find, &mut art, &palette);
    read_options(&find, &mut art);
    read_screen_words(&find, &mut art, &palette);
    read_pointer(&find, &mut art, &palette);
    art
}

/// How many chapter chains the block carries, counted from `LEVEL01`
/// and stopping at the first whose record is not (the container runs to
/// `LEVEL11`; the bound is the scope's ceiling, not the records').
fn chapter_count(find: &impl Fn(&str) -> Option<Vec<u8>>) -> usize {
    (1..=MAX_CHAPTER_RECORDS)
        .take_while(|chapter_number| find(&format!("LEVEL{chapter_number:02}.SEQ")).is_some())
        .count()
}

/// The map's own backdrop, and with it the palette every other picture
/// on it uses: `BACK.PCX`'s own tail. `None` when that record is not
/// there or will not decode — then no picture stands with art.
fn read_back(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art) -> Option<Vec<[u8; 3]>> {
    let payload = find("BACK.PCX")?;
    let img = pcx::PcxImage::decode(&payload).ok()?;
    art.back = Some((pcx_rgba(&img), img.width, img.height));
    Some(Vec::from_iter(img.palette.chunks(3).map(|colour| [colour[0], colour[1], colour[2]])))
}

/// The corner words, one entry per offered corner, each `None` where no
/// art was read.
fn read_words(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    for (corner_index, corner) in CORNERS.iter().enumerate() {
        let Some(payload) = find(corner.record()) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        art.words[corner_index] = word_pair(&blob, palette);
    }
}

/// One word record as the pair the menu asks for: its frames are
/// complete pictures, not a delta chain — the probe of 2026-12-02
/// drew the first one whole and the second the same word emphasized;
/// that second variant is what the original used for the selection,
/// and it is the emphasized frame of the pair (`word_pair` is the
/// one law `read_words` and `read_screen_words`' words both follow).
fn word_pair(blob: &seq::SeqBlob, palette: &[[u8; 3]]) -> WordArt {
    WordArt {
        plain: compose(blob, blob.frames(), |frame_index| frame_index == 0, palette),
        emphasis: compose(blob, blob.frames(), |frame_index| frame_index > 0, palette),
    }
}

/// One entry per catalog level, each `None` where no art was read. A
/// chapter's record is the (i+1)-th, the name the container's own index
/// carries; its four frames are the arrow, the arrow carrying the
/// invitation word, a second pose, and the level's own cursive name —
/// each anchored at its own place on the map (measured against the
/// records and the reference recordings of the menu, 2026-12-02;
/// `the_map_records_are_the_pictures_the_menu_claims` keeps that
/// reading pinned).
fn read_arrows(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    for (chain_index, slot) in art.arrows.iter_mut().enumerate() {
        let Some(payload) = find(&format!("LEVEL{:02}.SEQ", chain_index + 1)) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        let frame = |frame_index: usize| compose(&blob, blob.frames(), |number| number == frame_index, palette);
        // Frame 2 is not read: it is a grey repainting of the arrow
        // (the why is ArrowArt's own doc); the press is a move.
        *slot = Some(ArrowArt { pose: frame(0), start: frame(1), name: frame(3) });
    }
}

/// The map's own mouse pointer, its first frame.
fn read_pointer(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    if let Some(payload) = find("MOUSE.SEQ")
        && let Ok(blob) = seq::SeqBlob::parse(&payload)
    {
        art.pointer = compose(&blob, blob.frames(), |frame_index| frame_index == 0, palette);
    }
}

/// The screens' plate: `OPTIONS.PCX`, the block's own full picture,
/// read with its own palette tail — it is a whole screen, not a
/// decoupage cut from the map's palette.
fn read_options(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art) {
    let Some(payload) = find("OPTIONS.PCX") else { return };
    let Ok(img) = pcx::PcxImage::decode(&payload) else { return };
    art.options = Some((pcx_rgba(&img), img.width, img.height));
}

/// The options' authored labels, read from the screens bundle's
/// `authored/` beside the rest of the screen's words: one entry per
/// OPTION ROW (the vector a
/// drawer indexes by row, `None` on every row the repository authors
/// nothing for and on any row whose file is not — that row then speaks
/// with the sheet's words, as everywhere a picture is not).
fn read_authored_at(root: &Path, art: &mut Art) {
    art.options_labels = (0..OPTION_ITEMS.len())
        .map(|row| {
            let (_, _, file) = AUTHORED_LABELS.into_iter().find(|(label_row, _, _)| *label_row == row)?;
            let path = root.join(file);
            let img = image::ImageReader::open(&path).ok()?.with_guessed_format().ok()?.decode().ok()?.to_rgba8();
            let (width, height) = (img.width() as usize, img.height() as usize);
            Some((img.into_raw(), width, height))
        })
        .collect();
    // A tracked file that fails to read is a bug, not a missing record:
    // say so once. (A clone without the file at all stays silent, as
    // every missing picture does.)
    for (row, _, file) in AUTHORED_LABELS {
        if art.options_labels[row].is_none() && root.join(file).exists() {
            log::warn!("the authored label {file} is there but did not read");
        }
    }
}

/// The OPCJE screen's own words, every one of them the block's record:
/// `OPCJEBK.SEQ` is the form (one frame, a whole panel of lettering),
/// `TRUDN.SEQ`/`TAKNIE.SEQ` are the value pairs, `PLOK.SEQ`/`ANULUJ.SEQ`
/// the two bottom words. A value record is four frames — two words,
/// each plain then emphasized, the pairs read in the record's own order
/// (pinned against the frames 2026-12-02); a word record is two frames,
/// plain then emphasized, exactly like the corner words. Nothing here
/// is required: an absent record leaves that row to the sheet's words.
fn read_screen_words(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    if let Some(payload) = find("OPCJEBK.SEQ")
        && let Ok(blob) = seq::SeqBlob::parse(&payload)
    {
        art.form = compose(&blob, blob.frames(), |frame_index| frame_index == 0, palette);
    }
    let pair = |name: &str| -> ValueArt {
        let Some(payload) = find(name) else { return ValueArt::default() };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { return ValueArt::default() };
        let one = |plain: usize, emph: usize| WordArt {
            plain: compose(&blob, blob.frames(), |frame_index| frame_index == plain, palette),
            emphasis: compose(&blob, blob.frames(), |frame_index| frame_index == emph, palette),
        };
        let frames = blob.frames().len();
        ValueArt { off: Some(one(0, 1)), on: if frames >= 4 { Some(one(2, 3)) } else { None } }
    };
    art.values.difficulty = pair("TRUDN.SEQ");
    art.values.yes_no = pair("TAKNIE.SEQ");
    let word = |name: &str| -> WordArt {
        let Some(payload) = find(name) else { return WordArt::default() };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { return WordArt::default() };
        word_pair(&blob, palette)
    };
    art.ok = word("PLOK.SEQ");
    art.cancel = word("ANULUJ.SEQ");
    art.slider = word("SCROLL.SEQ");
}

/// The PCX's pixels through its own palette — the menu's palette.
fn pcx_rgba(img: &pcx::PcxImage) -> Vec<u8> {
    let palette: Vec<[u8; 3]> = img.palette.chunks(3).map(|colour| [colour[0], colour[1], colour[2]]).collect();
    let mut rgba = vec![0u8; img.indices.len() * 4];
    for (pixel_index, &palette_index) in img.indices.iter().enumerate() {
        let [red, green, blue] = palette[palette_index as usize];
        rgba[pixel_index * 4] = red;
        rgba[pixel_index * 4 + 1] = green;
        rgba[pixel_index * 4 + 2] = blue;
        rgba[pixel_index * 4 + 3] = 255;
    }
    rgba
}

/// Normalize the chosen frames of one record into ONE picture. A frame
/// is rasterized and placed at `pixel − anchor` — the same subtraction
/// the whole renderer obeys for placed art (docs/engine-conventions.md
/// §Sprite anchors are subtracted) — and the picture keeps that anchor
/// origin in `Composed::anchor` so it lands on the map where the record
/// would have landed it. Chosen frames only ever overlap for a word's
/// variants today; the union keeps that harmless.
fn compose(
    blob: &seq::SeqBlob<'_>,
    frames: &[seq::SeqFrame],
    take: impl Fn(usize) -> bool,
    palette: &[[u8; 3]],
) -> Option<Composed> {
    let mut placed: Vec<(i32, i32, [u8; 4])> = Vec::new();
    for (frame_index, frame) in frames.iter().enumerate() {
        if !take(frame_index) {
            continue;
        }
        let Ok(raster) = blob.render(frame) else {
            continue;
        };
        let [anchor_across, anchor_line] = frame.anchor.unwrap_or([0, 0]);
        for row in 0..raster.height {
            for column in 0..raster.width {
                let pixel = row * raster.width + column;
                if raster.mask[pixel] != 0 {
                    let [red, green, blue] = palette[raster.indices[pixel] as usize];
                    placed.push((column as i32 - anchor_across, row as i32 - anchor_line, [red, green, blue, 255]));
                }
            }
        }
    }
    compose_rgba(&placed)
}

#[cfg(test)]
mod tests {
    use super::super::{
        BACK_H, BACK_W, ENGINE_ROW, OPTION_LABEL_EDGE, OPTION_ROWS, OPTION_VALUE_X, SCREEN_CANCEL_ROW, SCREEN_OK_ROW,
        ValueKind, row_in_form, value_pair,
    };
    use super::*;

    /// The chain is exactly the three named screens, in the named
    /// order, and only files that exist join it. Pinned with a
    /// fixture of NAMES, not with the game's bytes: which files join
    /// the chain, in what order, and what a missing one does is a law
    /// of this module, and it holds whether or not anyone here has a
    /// copy of 1996 on disk. (The bytes themselves are
    /// `ll_format`'s decode pins, and what a launch with no chain
    /// does is `a_launch_without_boot_screens_opens_on_the_menu`.)
    #[test]
    fn the_boot_chain_is_the_named_screens_that_exist() {
        let nowhere = std::env::temp_dir().join("leo-no-such-screens-bundle");
        let empty = std::env::temp_dir().join("leo-no-such-boot-dir");
        assert!(chain(&nowhere, &empty).is_empty(), "no files, no chain");
        let dir = std::env::temp_dir().join("leo-boot-chain");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a fixture dir");
        // Written out of order on purpose, with a film the game does
        // not boot with (`ZARIA1.IS` — a LEVEL's ending, in a level
        // bundle) among them: with no bundle the chain is a name list,
        // not a directory listing.
        for name in ["INTRO_P.IS", "ZARIA1.IS", "PRAWA.IS", "LOGO.IS"] {
            std::fs::write(dir.join(name), b"").expect("a fixture file");
        }
        let names = |paths: &[PathBuf]| -> Vec<String> {
            paths.iter().map(|path| path.file_name().unwrap().to_string_lossy().into_owned()).collect()
        };
        assert_eq!(
            names(&chain(&nowhere, &dir)),
            ["LOGO.IS", "PRAWA.IS", "INTRO_P.IS"],
            "the company first, then the rights, then the intro — the order the user set on 2026-12-02 and this \
             repository pins as its own"
        );
        // One screen absent: skipped, not fatal, and the others keep
        // their order — the same law as a level bundle with no card.
        std::fs::remove_file(dir.join("PRAWA.IS")).expect("drop one");
        assert_eq!(
            names(&chain(&nowhere, &dir)),
            ["LOGO.IS", "INTRO_P.IS"],
            "a boot screen that is not there is passed over"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// With the screens bundle, **the manifest is the chain**: the
    /// order is the cook's (`ll_cook::screens::FILMS`, written out to
    /// `films:`), the role `boot` says which films boot and which do
    /// not, and a listed film whose bytes are not in the bundle is
    /// passed over. Built from the manifest type and a hand-typed
    /// order — no game bytes needed, so it runs everywhere.
    #[test]
    fn the_boot_chain_reads_the_screens_manifest() {
        use ll_format::manifest::{FILM_BOOT, FILM_CREDITS, Film};
        let dir = std::env::temp_dir().join("leo-screens-chain");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("films")).expect("a fixture bundle");
        let manifest = |films: Vec<Film>| {
            let mut manifest = ll_format::manifest::Manifest::new("SCREENS");
            manifest.films = films;
            ron::ser::to_string_pretty(&manifest, ron::ser::PrettyConfig::default()).expect("a manifest")
        };
        // The order the fixture writes is NOT the boot order: the
        // chain must follow the manifest, and the credits film must
        // not boot.
        std::fs::write(
            dir.join("manifest.ron"),
            manifest(vec![
                Film { name: "autorzy".into(), file: "films/autorzy.is".into(), role: FILM_CREDITS.into() },
                Film { name: "intro_p".into(), file: "films/intro_p.is".into(), role: FILM_BOOT.into() },
                Film { name: "logo".into(), file: "films/logo.is".into(), role: FILM_BOOT.into() },
                Film { name: "prawa".into(), file: "films/prawa.is".into(), role: FILM_BOOT.into() },
            ]),
        )
        .expect("write the manifest");
        for film_name in ["intro_p.is", "logo.is", "prawa.is"] {
            std::fs::write(dir.join("films").join(film_name), b"").expect("a fixture film");
        }
        let raw = std::env::temp_dir().join("leo-raw-boot-never-asked");
        let got = chain(&dir, &raw);
        assert_eq!(
            got.iter().map(|path| path.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>(),
            ["intro_p.is", "logo.is", "prawa.is"],
            "the manifest's order and role decide the chain, and the raw names are not asked"
        );
        assert!(got.iter().all(|path| path.starts_with(&dir)), "the chain points inside the bundle");
        // A listed film the bundle does not carry is passed over; the
        // launch still boots what IS there.
        std::fs::remove_file(dir.join("films/logo.is")).expect("drop one");
        assert_eq!(
            chain(&dir, &raw)
                .iter()
                .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            ["intro_p.is", "prawa.is"],
            "a film the bundle lost is skipped, as a missing boot screen always was"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The shipped default is the bundle the cook writes, and the
    /// authored-label root is inside it: one spelling for the game's
    /// own media, checked against the constant rather than trusted.
    #[test]
    fn the_screens_bundle_default_is_the_cooks_own_path() {
        use clap::Parser as _;
        assert_eq!(SCREENS_BUNDLE, "assets_cooked/screens");
        assert_eq!(super::super::AUTHORED_LABEL_ROOT, format!("{SCREENS_BUNDLE}/authored"));
        assert_eq!(
            crate::config::Args::parse_from(["ll-game"]).screens.to_str().unwrap().replace('\\', "/"),
            SCREENS_BUNDLE,
            "`--screens` defaults to the bundle the screens cook writes"
        );
    }
    // --- the authored pictures themselves, on the machine that has them ---

    /// The container the map is read from, in the order the tests are
    /// honest about (docs/testing-and-harness.md §Input roots): a local
    /// copy under `data/`, else the tree named by `$LL_CD`, else the
    /// reason this leg cannot run.
    fn container() -> Option<std::path::PathBuf> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let here = root.join("data/ANIMACJE");
        if here.is_file() {
            return Some(here);
        }
        if let Some(disc_root) = std::env::var_os("LL_CD").map(PathBuf::from) {
            let disc = disc_root.join("LEO/ANIMACJE");
            if disc.is_file() {
                return Some(disc);
            }
            eprintln!("skip: no ANIMACJE in the tree named by $LL_CD ({})", disc_root.display());
            return None;
        }
        eprintln!("skip: data/ANIMACJE is not carried here and $LL_CD names no original tree (docs/provenance.md)");
        None
    }

    /// The map's records are what the module says they are — and they
    /// place themselves. Asked of the container only where one is (the
    /// names, counts and places below are this repository's own pins
    /// against the records it reads, cross-checked 2026-12-02 against
    /// the records themselves and the reference recordings of the
    /// original menu): BACK is 320×200; every corner word carries its
    /// plain+emphasized pair and its composed anchor puts it at that
    /// corner of the picture; and the block carries the mouse pointer.
    /// The chapter chains and the screens' plate are the other half of
    /// the same reading — `the_map_carries_every_chapter_chain_and_the_
    /// plate`.
    #[test]
    fn the_map_records_are_the_pictures_the_menu_claims() {
        let Some(path) = container() else { return };
        let art = read_art_raw(path.parent().unwrap(), 3);
        let (_, back_width, back_height) = art.back.as_ref().expect("the island map reads");
        assert_eq!((*back_width, *back_height), (BACK_W, BACK_H), "the map is its authored size");
        let at = |composed: &Composed| (-composed.anchor[0], -composed.anchor[1]); // where a frame STANDS
        for (word_index, word) in art.words.iter().enumerate() {
            assert!(word.plain.is_some() && word.emphasis.is_some(), "{} carries its pair", CORNERS[word_index].word());
        }
        // The four corners of the picture, in the CORNERS order — the
        // places the original's own anchors name, not this engine's.
        let placed: Vec<(i32, i32)> = art.words.iter().map(|word| at(word.plain.as_ref().unwrap())).collect();
        assert!(placed[0].0 < 90 && placed[0].1 < 60, "wyjscie stands top-left, at {:?}", placed[0]);
        assert!(placed[1].0 > 200 && placed[1].1 < 60, "restart stands top-right, at {:?}", placed[1]);
        assert!(
            placed[2].0 < 90 && placed[2].1 > (back_height - 60) as i32,
            "autorzy stands bottom-left, at {:?}",
            placed[2]
        );
        assert!(
            placed[3].0 > 200 && placed[3].1 > (back_height - 60) as i32,
            "opcje stands bottom-right, at {:?}",
            placed[3]
        );
        assert!(art.pointer.is_some(), "the block carries its mouse pointer");
    }

    /// The fifth row's authored label is read FOR ITS ROW: the vector
    /// `read_authored_at` returns is indexed as the drawer indexes it —
    /// one entry per option row, the picture standing on the row the
    /// table names (2026-12-02: the shipped screen drew the sheet's
    /// word instead, because the row looked its label up by the label
    /// table's index. "wszystkie poziomy havent sprite"). The art is
    /// this repository's own, so this test needs no game records.
    #[test]
    fn the_authored_label_reads_for_the_row_that_asks_it() {
        let mut art = Art::default();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/screens/authored");
        read_authored_at(&root, &mut art);
        assert_eq!(art.options_labels.len(), OPTION_ITEMS.len(), "one entry per option row");
        for (row, read) in art.options_labels.iter().enumerate() {
            let want = AUTHORED_LABELS.iter().any(|(label_row, _, _)| *label_row == row);
            assert_eq!(read.is_some(), want, "row {row} carries an authored label exactly when one is authored for it");
        }
        let Some((rgba, w, h)) = art.options_labels[ENGINE_ROW].as_ref() else {
            panic!("the engine's row has its authored label");
        };
        assert!(*w > *h * 6, "a WORD, wide lettering ({w}x{h})");
        assert!(rgba.chunks(4).any(|pixel| pixel[3] > 200), "and it paints");
    }

    /// The OPCJE screen is the records' own form, not the engine's
    /// picture of one (asked 2026-12-02: "options not looks like orginal
    /// game options"). What the block carries, pinned against it — this
    /// repository's own reading, cross-checked with the records the same
    /// day: `OPCJEBK.SEQ` is one composed panel standing at (39,4);
    /// `TRUDN.SEQ` and `TAKNIE.SEQ` carry four frames each — the two
    /// words of the pair, each plain then emphasized — and the pairs
    /// stand in the panel's own value column, the difficulty pair on the
    /// first row and the yes/no pair on the fourth; `PLOK.SEQ` and
    /// `ANULUJ.SEQ` are the screen's two bottom words at their own
    /// places. The frame ORDER is what this test is really for: rows
    /// 0..3 of the screen show one pair or the other, and a swapped pair
    /// would answer a switch with the wrong word.
    #[test]
    fn the_option_words_are_the_pairs_the_form_asks_for() {
        let Some(path) = container() else { return };
        let art = read_art_raw(path.parent().unwrap(), 3);
        let stands = |composed: &Composed| (-composed.anchor[0], -composed.anchor[1]);
        let middle = |composed: &Composed| {
            (stands(composed).0 + composed.width as i32 / 2, stands(composed).1 + composed.height as i32 / 2)
        };

        // The form: one panel, its own title, labels and tracks.
        let form = art.form.as_ref().expect("the OPCJE form reads");
        assert_eq!((form.width, form.height), (242, 129), "the form is the panel the record draws");
        assert_eq!(stands(form), (39, 4), "and it stands where its own anchor says");

        // The form's labels are RIGHT-ALIGNED on one edge: measured
        // 2026-12-02, the letter ink of each of the four label lines
        // stops at frame column 147-148 — whatever the word's length —
        // and its last drawn mark is a colon (at most 4 px tall: two
        // dots), so every label ends a hand's width before the value
        // column at frame x=158 (screen 197). The fifth row's authored
        // label obeys that same edge.
        let green = |column: usize, row: usize| -> bool {
            let pixel = (row * form.width + column) * 4;
            let (red_value, green_value, blue_value) = (form.rgba[pixel], form.rgba[pixel + 1], form.rgba[pixel + 2]);
            green_value > 150 && red_value < 120 && blue_value < 120
        };
        for band in [48usize..66, 70..86, 89..107, 111..128] {
            let ink: Vec<usize> = (2..150).filter(|column| band.clone().any(|row| green(*column, row))).collect();
            let last = *ink.last().unwrap_or_else(|| panic!("the form spells a label in rows {band:?}"));
            assert!((145..=148).contains(&last), "its label ink ends at frame 146-148, not {last}");
            let tall = band.clone().filter(|row| green(last, *row)).count();
            assert!(tall <= 4, "and ends on a colon ({tall}px tall), as the record draws every label");
        }
        assert_eq!(OPTION_LABEL_EDGE[0], 39 + 148, "the edge the screen right-aligns its own label on is the form's");
        assert!(OPTION_LABEL_EDGE[0] + 9 < OPTION_VALUE_X, "and keeps the column clear");

        // The two value pairs, each four frames.
        for (kind, pair) in [("TRUDN", &art.values.difficulty), ("TAKNIE", &art.values.yes_no)] {
            for (which, word) in [("off", &pair.off), ("on", &pair.on)] {
                let word = word.as_ref().unwrap_or_else(|| panic!("{kind} carries its {which} word"));
                let (plain, em) = (
                    word.plain.as_ref().unwrap_or_else(|| panic!("{kind} {which} carries its plain frame")),
                    word.emphasis.as_ref().unwrap_or_else(|| panic!("{kind} {which} carries its emphasized frame")),
                );
                // The emphasized frame is the same word with its edge
                // thickened — one px wider on each side. That is what
                // makes frames 0/1 and 2/3 one word's pair, and 0..1 the
                // word the record put up first.
                assert_eq!(
                    em.width,
                    plain.width + 2,
                    "{kind} {which}: the emphasized frame is the same word, outlined"
                );
                assert_eq!(em.height, plain.height + 1, "{kind} {which}: and one px taller");
                assert!(stands(em).0 < stands(plain).0, "the outlined word keeps its centre");
            }
        }
        // Which word is which: the difficulty pair's first word is the
        // LONGER one ("trudny" over "łatwy"), the yes/no pair's first
        // the shorter ("nie" under "tak"). The widths are the records'.
        let difficulty = &art.values.difficulty;
        let yes_no = &art.values.yes_no;
        let word_width = |composed: &Option<WordArt>| composed.as_ref().unwrap().plain.as_ref().unwrap().width;
        assert!(
            word_width(&difficulty.off) > word_width(&difficulty.on),
            "the difficulty pair stands trudny first ({}, {})",
            word_width(&difficulty.off),
            word_width(&difficulty.on)
        );
        assert!(
            word_width(&yes_no.off) < word_width(&yes_no.on),
            "the yes/no pair stands nie first ({}, {})",
            word_width(&yes_no.off),
            word_width(&yes_no.on)
        );

        // Where they stand: the panel's value column, on the rows the
        // screen draws them on. One pair per kind, never per row — the
        // form reuses one column for every answer.
        let col =
            |composed: &Composed| (-composed.anchor[0]) >= 150 && (-composed.anchor[0]) + composed.width as i32 <= 290;
        let on_row = |composed: &Composed, row: usize| (middle(composed).1 - OPTION_ROWS[row][1]).abs() <= 1;
        for pair in [&difficulty.off, &difficulty.on] {
            let composed = pair.as_ref().unwrap().plain.as_ref().unwrap();
            assert!(col(composed), "the difficulty pair stands in the form's value column");
            assert!(on_row(composed, 0), "on the difficulty row");
        }
        for pair in [&yes_no.off, &yes_no.on] {
            let composed = pair.as_ref().unwrap().plain.as_ref().unwrap();
            assert!(col(composed), "the yes/no pair stands in the same column");
            assert!(on_row(composed, 3), "on the row the record was drawn for");
        }
        assert_eq!(value_pair(0), Some(ValueKind::Difficulty), "the form asks the difficulty pair for its first row");
        assert_eq!(value_pair(3), Some(ValueKind::YesNo), "and the yes/no pair for its fourth");
        assert_eq!(
            value_pair(4),
            Some(ValueKind::YesNo),
            "and the engine's own row reads the same pair as the gamepad row (asked 2026-12-02)"
        );
        assert!(!row_in_form(4), "the form spells four labels, not the fifth");

        // The two bottom words: their records' own places, which are the
        // places the screen stands them on.
        for (word, spot) in [(&art.ok, SCREEN_OK_ROW), (&art.cancel, SCREEN_CANCEL_ROW)] {
            let composed = word.plain.as_ref().expect("the block carries the screen's bottom words");
            assert_eq!(middle(composed), (spot[0], spot[1]), "{spot:?} is the middle the record stands its word at");
        }

        // The bars' knob. It is the one record of the block anchored
        // INSIDE itself: a positive anchor is a point of the picture,
        // and this one is the picture's own middle — the knob is a
        // thing the game stands AT a spot (the filled edge of its
        // bar), not by a corner.
        for which in [&art.slider.plain, &art.slider.emphasis] {
            let composed = which.as_ref().expect("the block carries the bars' knob");
            assert!(composed.anchor[0] > 0 && composed.anchor[1] > 0, "the knob is anchored inside itself");
            let off = (composed.anchor[0] * 2 - composed.width as i32, composed.anchor[1] * 2 - composed.height as i32);
            assert!(off.0.abs() <= 3 && off.1.abs() <= 3, "and its anchor is its middle: {off:?} off");
        }
    }

    /// The other half of the reading: EVERY chapter the container
    /// carries stands on the map — the chains run LEVEL01…LEVEL11 and
    /// the reading counts them all, whatever the catalog happens to
    /// list. (The twelfth chapter of the scope has no arrow record;
    /// the probe stops at the records' end — this repository's own
    /// reading, cross-checked 2026-12-02.) Each chain is a four-frame
    /// arrow — arrow, arrow with the invitation word, a second pose,
    /// the level's own cursive name — each frame landing inside the
    /// map at its own anchor; and the block carries the screens'
    /// plate, a full-picture `OPTIONS.PCX`.
    #[test]
    fn the_map_carries_every_chapter_chain_and_the_plate() {
        let Some(path) = container() else { return };
        let art = read_art_raw(path.parent().unwrap(), 3);
        let at = |composed: &Composed| (-composed.anchor[0], -composed.anchor[1]); // where a frame STANDS
        assert_eq!(art.arrows.len(), 11, "the map has every chapter the records carry");
        for (chain_index, chain) in art.arrows.iter().enumerate() {
            let chain = chain.as_ref().unwrap_or_else(|| panic!("chapter {} reads", chain_index + 1));
            assert!(
                chain.pose.is_some() && chain.name.is_some(),
                "chapter {} carries its arrow and name",
                chain_index + 1
            );
        }
        // The block carries the screens' plate too.
        let Some((_, ow, oh)) = art.options.as_ref() else { panic!("the OPTIONS.PCX plate reads") };
        assert_eq!((*ow, *oh), (BACK_W, BACK_H), "a full-screen plate, the picture's own size");
        // A whole chapter arrow, a START frame and a
        // WIDE name, all of them on the picture: the first chapter is
        // read through the same call a launch makes.
        let one = art.arrows.first().and_then(|chain| chain.as_ref()).expect("the chapter reads");
        for part in [&one.pose, &one.start, &one.name] {
            let composed = part.as_ref().expect("a frame of the chapter chain");
            let (left, top) = at(composed);
            assert!(
                left >= 0
                    && top >= 0
                    && left + composed.width as i32 <= BACK_W as i32
                    && top + composed.height as i32 <= BACK_H as i32,
                "the frame stands on the map"
            );
        }
        assert!(one.pose.as_ref().unwrap().width >= 16, "a whole arrow, not a speck");
        assert!(one.name.as_ref().unwrap().width > one.name.as_ref().unwrap().height * 3, "a NAME is wide lettering");
    }

    /// One frame of a chain, decoded to the facts the pin asks: the
    /// pixels it places in its anchor's space, how many of them are
    /// painted in the given greys of all it paints, and the shades.
    fn frame_paint(
        blob: &seq::SeqBlob<'_>,
        frame_index: usize,
        greys: &[u8],
    ) -> (std::collections::HashSet<(i32, i32)>, usize, usize, std::collections::HashSet<u8>) {
        let frame = &blob.frames()[frame_index];
        let rendered = blob.render(frame).expect("the frame renders");
        let anchor = frame.anchor.unwrap_or([0, 0]);
        let mut placed = std::collections::HashSet::new();
        let mut shades = std::collections::HashSet::new();
        let (mut painted, mut greyed) = (0usize, 0usize);
        for row in 0..rendered.height as i32 {
            for column in 0..rendered.width as i32 {
                let pixel = (row as usize) * rendered.width + column as usize;
                if rendered.mask[pixel] != 0 {
                    placed.insert((column - anchor[0], row - anchor[1]));
                    let shade = rendered.indices[pixel];
                    shades.insert(shade);
                    painted += 1;
                    greyed += usize::from(greys.contains(&shade));
                }
            }
        }
        (placed, painted, greyed, shades)
    }

    /// A chapter chain's second pose — the record's own answer to a
    /// held arrow — is a REPAINING, not a move: measured 2026-12-02,
    /// every chain's frame 2 paints almost wholly in its palette's
    /// greys (87, 88, 89, 252), where the standing frame 0 paints no
    /// grey at all; and for the first four chapters its shape is frame
    /// 0's pixel for pixel. The owner asked that a pressed arrow
    /// change no colour ("hold on arrow shouldnt change color, should
    /// give pressed effect"), so the map reads no pressed pose: the
    /// press it draws is `PRESS_SHIFT`, a move, in the record's own
    /// colours.
    #[test]
    fn the_records_second_pose_is_a_repaint_not_a_move() {
        let Some(path) = container() else { return };
        let bytes = std::fs::read(&path).expect("the container is here");
        let container = llrs::Container::parse(&bytes).expect("the container parses");
        let menu_records = container.block(container.find("MENU").expect("the MENU block")).expect("the block reads");
        let greys = [87u8, 88, 89, 252];
        for frame_number in 0..11 {
            let name = format!("LEVEL{:02}.SEQ", frame_number + 1);
            let record = menu_records
                .iter()
                .find(|listed| listed.name.as_deref() == Some(name.as_str()))
                .unwrap_or_else(|| panic!("{name} is here"));
            let blob = seq::SeqBlob::parse(container.payload(record).expect("the payload")).expect("the chain parses");
            let (standing, _standing_painted, _standing_greyed, standing_shades) = frame_paint(&blob, 0, &greys);
            let (held, held_painted, held_greyed, _held_shades) = frame_paint(&blob, 2, &greys);
            assert!(standing_shades.is_disjoint(&greys.into()), "{name}: the standing arrow paints no grey");
            assert!(held_greyed * 10 >= held_painted * 9, "{name}: the record's second pose is painted in greys");
            if frame_number < 4 {
                assert_eq!(standing, held, "{name}: for the first chapters it does not even move — a repain alone");
            }
        }
    }

    /// The same reading the game runs — through `read_art`, from the
    /// directory an actual launch would carry — with no bundle and no
    /// container at all: no part has art, but the layout still counts,
    /// and nothing fails. The drawing's law needs no art to hold.
    #[test]
    fn the_map_stands_without_its_art_when_the_container_is_not() {
        let nowhere = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../no-such-tree");
        let art = read_art(&nowhere, &nowhere, 3);
        assert_eq!(art.back, None, "no container, no map, no error");
        assert!(art.words.iter().all(|word| *word == WordArt::default()));
        assert_eq!(art.arrows, vec![None; 3], "the layout still counts the levels");
    }

    /// The two readings are ONE picture. Asked of the cooked screens
    /// bundle and of the raw container, the map answers field for
    /// field — the same bytes, the same sizes, the same anchors — so
    /// the launch may read the bundle and every pin measured against
    /// the records (this module's, `screens`' and the goldens') keeps
    /// its word. The cook draws the block's `.SEQ`s with `BACK.PCX`'s
    /// own tail and its `.PCX`s with their own, exactly as the play-time
    /// decode does; this test is what that "exactly" means, byte for
    /// byte. Needs both inputs: the bundle this repository carries and
    /// a copy of the container, and says so when the copy is not here
    /// (docs/testing-and-harness.md §Input roots).
    #[test]
    fn the_cooked_sheets_are_the_same_pictures_the_records_decode() {
        let Some(path) = container() else { return };
        let bundle = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(SCREENS_BUNDLE);
        if !bundle.join("manifest.ron").is_file() {
            eprintln!(
                "skip: no screens bundle at {} — run `ll-cook screens` (docs/asset-pipeline.md)",
                bundle.display()
            );
            return;
        }
        let raw = read_art_raw(path.parent().unwrap(), 3);
        let cooked = read_art_cooked(&bundle, 3).expect("the shipped bundle reads");
        assert_eq!(raw.back, cooked.back, "the island map is the same picture");
        assert_eq!(raw.options, cooked.options, "the corner screens' plate is the same picture");
        assert_eq!(raw.words, cooked.words, "every corner word is the same pair, standing the same place");
        assert_eq!(raw.arrows, cooked.arrows, "every chapter arrow is the same three pictures");
        assert_eq!(raw.form, cooked.form, "the OPCJE form is the same panel");
        assert_eq!(raw.values, cooked.values, "the value pairs are the same words");
        assert_eq!(
            (raw.ok, raw.cancel, raw.slider),
            (cooked.ok, cooked.cancel, cooked.slider),
            "the screen's words and the slider knob are the same pairs"
        );
        assert_eq!(raw.pointer, cooked.pointer, "the pointer is the same picture");
    }
}
