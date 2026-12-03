//! The reading of the game's own files: the boot chain's three named
//! screens, and everything the map wears, decoded out of the `MENU`
//! block of the game's `ANIMACJE` container. Nothing here draws or
//! uploads: the shapes these return are `art`'s, the places they land
//! on are `laws`', and only `flow` puts a pixel on a screen. A missing
//! container, block or record is never a launch's end — the layout
//! still counts, and the layout stands on its fallbacks. (Moved out of
//! the module root on 2026-12-03, the menu-structure step of
//! docs/roadmap/v0.2.md; the readings, measurements and skip laws
//! below are unchanged, word for word where they were written.)

use std::path::{Path, PathBuf};

use ll_format::{llrs, pcx, seq};

use super::{
    AUTHORED_LABEL_ROOT, AUTHORED_LABELS, ArrowArt, Art, CORNERS, Composed, MAX_CHAPTER_RECORDS, OPTION_ITEMS,
    ValueArt, WordArt,
};

/// The boot screens: the GAME's own three, in the order a launch walks
/// them — the company's logo film, the rights screen, the intro
/// (`LOGO.IS`, `PRAWA.IS`, `INTRO_P.IS`). The user set that order for
/// this engine on 2026-12-02 ("first company logo, then law informations,
/// than intro"); it is also the order the original boots in, which this
/// repository checked against the game's own records of its screens on
/// 2026-12-02 and now pins as its own (the test below; the earlier
/// order this module shipped is corrected in the dated JOURNAL entry of
/// that date). The cook carries `.IS` files verbatim everywhere else,
/// but these belong to no level, so no bundle carries them: they stay
/// raw, read from `--data`, which is a local copy of the game's own
/// directory (the six originals are gitignored and hash-pinned in
/// `docs/provenance.md`). The reader (`ll_format::is`, byte-exact
/// against the original's codec) is the same one the level films ride.
/// A file that is not there is skipped with a word, exactly as a level
/// bundle without a card opens unframed — a game missing one boot screen
/// still starts (`a_launch_without_boot_screens_opens_on_the_menu`).
pub fn chain(data: &Path) -> Vec<PathBuf> {
    ["LOGO.IS", "PRAWA.IS", "INTRO_P.IS"].iter().map(|f| data.join(f)).filter(|p| p.is_file()).collect()
}

/// Read the map's records from `<data>/ANIMACJE`. Nothing here is a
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
pub fn read_art(data: &Path, catalog_len: usize) -> Art {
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
        let rec = records.iter().find(|r| r.id != 0 && r.name.as_deref() == Some(name))?;
        container.payload(rec).ok().map(|p| p.to_vec())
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
    (1..=MAX_CHAPTER_RECORDS).take_while(|i| find(&format!("LEVEL{i:02}.SEQ")).is_some()).count()
}

/// The map's own backdrop, and with it the palette every other picture
/// on it uses: `BACK.PCX`'s own tail. `None` when that record is not
/// there or will not decode — then no picture stands with art.
fn read_back(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art) -> Option<Vec<[u8; 3]>> {
    let payload = find("BACK.PCX")?;
    let img = pcx::PcxImage::decode(&payload).ok()?;
    art.back = Some((pcx_rgba(&img), img.width, img.height));
    Some(Vec::from_iter(img.palette.chunks(3).map(|c| [c[0], c[1], c[2]])))
}

/// The corner words, one entry per offered corner, each `None` where no
/// art was read.
fn read_words(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    for (i, c) in CORNERS.iter().enumerate() {
        let Some(payload) = find(c.record()) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        art.words[i] = word_pair(&blob, palette);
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
        plain: compose(blob, blob.frames(), |k| k == 0, palette),
        emphasis: compose(blob, blob.frames(), |k| k > 0, palette),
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
    for (i, slot) in art.arrows.iter_mut().enumerate() {
        let Some(payload) = find(&format!("LEVEL{:02}.SEQ", i + 1)) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        let frame = |k: usize| compose(&blob, blob.frames(), |n| n == k, palette);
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
        art.pointer = compose(&blob, blob.frames(), |k| k == 0, palette);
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
            let (_, _, file) = AUTHORED_LABELS.into_iter().find(|(r, _, _)| *r == row)?;
            let path = root.join(file);
            let img = image::ImageReader::open(&path).ok()?.with_guessed_format().ok()?.decode().ok()?.to_rgba8();
            let (w, h) = (img.width() as usize, img.height() as usize);
            Some((img.into_raw(), w, h))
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
        art.form = compose(&blob, blob.frames(), |k| k == 0, palette);
    }
    let pair = |name: &str| -> ValueArt {
        let Some(payload) = find(name) else { return ValueArt::default() };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { return ValueArt::default() };
        let one = |plain: usize, emph: usize| WordArt {
            plain: compose(&blob, blob.frames(), |k| k == plain, palette),
            emphasis: compose(&blob, blob.frames(), |k| k == emph, palette),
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
    let pal: Vec<[u8; 3]> = img.palette.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let mut rgba = vec![0u8; img.indices.len() * 4];
    for (i, &idx) in img.indices.iter().enumerate() {
        let [r, g, b] = pal[idx as usize];
        rgba[i * 4] = r;
        rgba[i * 4 + 1] = g;
        rgba[i * 4 + 2] = b;
        rgba[i * 4 + 3] = 255;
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
    let mut placed: Vec<(i32, i32, u8)> = Vec::new();
    for (i, f) in frames.iter().enumerate() {
        if !take(i) {
            continue;
        }
        let Ok(raster) = blob.render(f) else {
            continue;
        };
        let [ax, ay] = f.anchor.unwrap_or([0, 0]);
        for y in 0..raster.height {
            for x in 0..raster.width {
                let p = y * raster.width + x;
                if raster.mask[p] != 0 {
                    placed.push((x as i32 - ax, y as i32 - ay, raster.indices[p]));
                }
            }
        }
    }
    if placed.is_empty() {
        return None;
    }
    let min_x = placed.iter().map(|(x, _, _)| *x).min()?;
    let min_y = placed.iter().map(|(_, y, _)| *y).min()?;
    let w = (placed.iter().map(|(x, _, _)| *x).max()? - min_x + 1) as usize;
    let h = (placed.iter().map(|(_, y, _)| *y).max()? - min_y + 1) as usize;
    let mut rgba = vec![0u8; w * h * 4];
    for (x, y, idx) in placed {
        let [r, g, b] = palette[idx as usize];
        let p = ((y - min_y) as usize * w + (x - min_x) as usize) * 4;
        rgba[p] = r;
        rgba[p + 1] = g;
        rgba[p + 2] = b;
        rgba[p + 3] = 255;
    }
    Some(Composed { rgba, w, h, anchor: [-min_x, -min_y] })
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
        let empty = std::env::temp_dir().join("leo-no-such-boot-dir");
        assert!(chain(&empty).is_empty(), "no files, no chain");
        let dir = std::env::temp_dir().join("leo-boot-chain");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a fixture dir");
        // Written out of order on purpose, with a film the game does
        // not boot with (`ZARIA1.IS` — a LEVEL's ending, in a level
        // bundle) among them: the chain is a name list, not a
        // directory listing.
        for name in ["INTRO_P.IS", "ZARIA1.IS", "PRAWA.IS", "LOGO.IS"] {
            std::fs::write(dir.join(name), b"").expect("a fixture file");
        }
        let names = |dir: &std::path::Path| -> Vec<String> {
            chain(dir).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
        };
        assert_eq!(
            names(&dir),
            ["LOGO.IS", "PRAWA.IS", "INTRO_P.IS"],
            "the company first, then the rights, then the intro — the order the user set on 2026-12-02 and this \
             repository pins as its own"
        );
        // One screen absent: skipped, not fatal, and the others keep
        // their order — the same law as a level bundle with no card.
        std::fs::remove_file(dir.join("PRAWA.IS")).expect("drop one");
        assert_eq!(names(&dir), ["LOGO.IS", "INTRO_P.IS"], "a boot screen that is not there is passed over");
        let _ = std::fs::remove_dir_all(&dir);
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
        if let Some(cd) = std::env::var_os("LL_CD").map(PathBuf::from) {
            let disc = cd.join("LEO/ANIMACJE");
            if disc.is_file() {
                return Some(disc);
            }
            eprintln!("skip: no ANIMACJE in the tree named by $LL_CD ({})", cd.display());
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
        let art = read_art(path.parent().unwrap(), 3);
        let (_, w, h) = art.back.as_ref().expect("the island map reads");
        assert_eq!((*w, *h), (BACK_W, BACK_H), "the map is its authored size");
        let at = |c: &Composed| (-c.anchor[0], -c.anchor[1]); // where a frame STANDS
        for (j, word) in art.words.iter().enumerate() {
            assert!(word.plain.is_some() && word.emphasis.is_some(), "{} carries its pair", CORNERS[j].word());
        }
        // The four corners of the picture, in the CORNERS order — the
        // places the original's own anchors name, not this engine's.
        let placed: Vec<(i32, i32)> = art.words.iter().map(|wd| at(wd.plain.as_ref().unwrap())).collect();
        assert!(placed[0].0 < 90 && placed[0].1 < 60, "wyjscie stands top-left, at {:?}", placed[0]);
        assert!(placed[1].0 > 200 && placed[1].1 < 60, "restart stands top-right, at {:?}", placed[1]);
        assert!(placed[2].0 < 90 && placed[2].1 > (h - 60) as i32, "autorzy stands bottom-left, at {:?}", placed[2]);
        assert!(placed[3].0 > 200 && placed[3].1 > (h - 60) as i32, "opcje stands bottom-right, at {:?}", placed[3]);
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
            let want = AUTHORED_LABELS.iter().any(|(r, _, _)| *r == row);
            assert_eq!(read.is_some(), want, "row {row} carries an authored label exactly when one is authored for it");
        }
        let Some((rgba, w, h)) = art.options_labels[ENGINE_ROW].as_ref() else {
            panic!("the engine's row has its authored label");
        };
        assert!(*w > *h * 6, "a WORD, wide lettering ({w}x{h})");
        assert!(rgba.chunks(4).any(|p| p[3] > 200), "and it paints");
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
        let art = read_art(path.parent().unwrap(), 3);
        let stands = |c: &Composed| (-c.anchor[0], -c.anchor[1]);
        let middle = |c: &Composed| (stands(c).0 + c.w as i32 / 2, stands(c).1 + c.h as i32 / 2);

        // The form: one panel, its own title, labels and tracks.
        let form = art.form.as_ref().expect("the OPCJE form reads");
        assert_eq!((form.w, form.h), (242, 129), "the form is the panel the record draws");
        assert_eq!(stands(form), (39, 4), "and it stands where its own anchor says");

        // The form's labels are RIGHT-ALIGNED on one edge: measured
        // 2026-12-02, the letter ink of each of the four label lines
        // stops at frame column 147-148 — whatever the word's length —
        // and its last drawn mark is a colon (at most 4 px tall: two
        // dots), so every label ends a hand's width before the value
        // column at frame x=158 (screen 197). The fifth row's authored
        // label obeys that same edge.
        let green = |x: usize, y: usize| -> bool {
            let p = (y * form.w + x) * 4;
            let (r, g, b) = (form.rgba[p], form.rgba[p + 1], form.rgba[p + 2]);
            g > 150 && r < 120 && b < 120
        };
        for band in [48usize..66, 70..86, 89..107, 111..128] {
            let ink: Vec<usize> = (2..150).filter(|x| band.clone().any(|y| green(*x, y))).collect();
            let last = *ink.last().unwrap_or_else(|| panic!("the form spells a label in rows {band:?}"));
            assert!((145..=148).contains(&last), "its label ink ends at frame 146-148, not {last}");
            let tall = band.clone().filter(|y| green(last, *y)).count();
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
                assert_eq!(em.w, plain.w + 2, "{kind} {which}: the emphasized frame is the same word, outlined");
                assert_eq!(em.h, plain.h + 1, "{kind} {which}: and one px taller");
                assert!(stands(em).0 < stands(plain).0, "the outlined word keeps its centre");
            }
        }
        // Which word is which: the difficulty pair's first word is the
        // LONGER one ("trudny" over "łatwy"), the yes/no pair's first
        // the shorter ("nie" under "tak"). The widths are the records'.
        let d = &art.values.difficulty;
        let n = &art.values.yes_no;
        let w = |c: &Option<WordArt>| c.as_ref().unwrap().plain.as_ref().unwrap().w;
        assert!(w(&d.off) > w(&d.on), "the difficulty pair stands trudny first ({}, {})", w(&d.off), w(&d.on));
        assert!(w(&n.off) < w(&n.on), "the yes/no pair stands nie first ({}, {})", w(&n.off), w(&n.on));

        // Where they stand: the panel's value column, on the rows the
        // screen draws them on. One pair per kind, never per row — the
        // form reuses one column for every answer.
        let col = |c: &Composed| (-c.anchor[0]) >= 150 && (-c.anchor[0]) + c.w as i32 <= 290;
        let on_row = |c: &Composed, row: usize| (middle(c).1 - OPTION_ROWS[row][1]).abs() <= 1;
        for pair in [&d.off, &d.on] {
            let c = pair.as_ref().unwrap().plain.as_ref().unwrap();
            assert!(col(c), "the difficulty pair stands in the form's value column");
            assert!(on_row(c, 0), "on the difficulty row");
        }
        for pair in [&n.off, &n.on] {
            let c = pair.as_ref().unwrap().plain.as_ref().unwrap();
            assert!(col(c), "the yes/no pair stands in the same column");
            assert!(on_row(c, 3), "on the row the record was drawn for");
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
            let c = word.plain.as_ref().expect("the block carries the screen's bottom words");
            assert_eq!(middle(c), (spot[0], spot[1]), "{spot:?} is the middle the record stands its word at");
        }

        // The bars' knob. It is the one record of the block anchored
        // INSIDE itself: a positive anchor is a point of the picture,
        // and this one is the picture's own middle — the knob is a
        // thing the game stands AT a spot (the filled edge of its
        // bar), not by a corner.
        for which in [&art.slider.plain, &art.slider.emphasis] {
            let c = which.as_ref().expect("the block carries the bars' knob");
            assert!(c.anchor[0] > 0 && c.anchor[1] > 0, "the knob is anchored inside itself");
            let off = (c.anchor[0] * 2 - c.w as i32, c.anchor[1] * 2 - c.h as i32);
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
        let art = read_art(path.parent().unwrap(), 3);
        let at = |c: &Composed| (-c.anchor[0], -c.anchor[1]); // where a frame STANDS
        assert_eq!(art.arrows.len(), 11, "the map has every chapter the records carry");
        for (i, chain) in art.arrows.iter().enumerate() {
            let chain = chain.as_ref().unwrap_or_else(|| panic!("chapter {} reads", i + 1));
            assert!(chain.pose.is_some() && chain.name.is_some(), "chapter {} carries its arrow and name", i + 1);
        }
        // The block carries the screens' plate too.
        let Some((_, ow, oh)) = art.options.as_ref() else { panic!("the OPTIONS.PCX plate reads") };
        assert_eq!((*ow, *oh), (BACK_W, BACK_H), "a full-screen plate, the picture's own size");
        // A whole chapter arrow, a START frame and a
        // WIDE name, all of them on the picture: the first chapter is
        // read through the same call a launch makes.
        let one = art.arrows.first().and_then(|a| a.as_ref()).expect("the chapter reads");
        for part in [&one.pose, &one.start, &one.name] {
            let c = part.as_ref().expect("a frame of the chapter chain");
            let (x, y) = at(c);
            assert!(
                x >= 0 && y >= 0 && x + c.w as i32 <= BACK_W as i32 && y + c.h as i32 <= BACK_H as i32,
                "the frame stands on the map"
            );
        }
        assert!(one.pose.as_ref().unwrap().w >= 16, "a whole arrow, not a speck");
        assert!(one.name.as_ref().unwrap().w > one.name.as_ref().unwrap().h * 3, "a NAME is wide lettering");
    }

    /// One frame of a chain, decoded to the facts the pin asks: the
    /// pixels it places in its anchor's space, how many of them are
    /// painted in the given greys of all it paints, and the shades.
    fn frame_paint(
        blob: &seq::SeqBlob<'_>,
        k: usize,
        greys: &[u8],
    ) -> (std::collections::HashSet<(i32, i32)>, usize, usize, std::collections::HashSet<u8>) {
        let f = &blob.frames()[k];
        let r = blob.render(f).expect("the frame renders");
        let a = f.anchor.unwrap_or([0, 0]);
        let mut pts = std::collections::HashSet::new();
        let mut idx = std::collections::HashSet::new();
        let (mut all, mut grey) = (0usize, 0usize);
        for y in 0..r.height as i32 {
            for x in 0..r.width as i32 {
                let p = (y as usize) * r.width + x as usize;
                if r.mask[p] != 0 {
                    pts.insert((x - a[0], y - a[1]));
                    let ix = r.indices[p];
                    idx.insert(ix);
                    all += 1;
                    grey += usize::from(greys.contains(&ix));
                }
            }
        }
        (pts, all, grey, idx)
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
        let c = llrs::Container::parse(&bytes).expect("the container parses");
        let recs = c.block(c.find("MENU").expect("the MENU block")).expect("the block reads");
        let greys = [87u8, 88, 89, 252];
        for i in 0..11 {
            let name = format!("LEVEL{:02}.SEQ", i + 1);
            let rec = recs
                .iter()
                .find(|r| r.name.as_deref() == Some(name.as_str()))
                .unwrap_or_else(|| panic!("{name} is here"));
            let blob = seq::SeqBlob::parse(c.payload(rec).expect("the payload")).expect("the chain parses");
            let (p0, _a0, _g0, i0) = frame_paint(&blob, 0, &greys);
            let (p2, a2, g2, _i2) = frame_paint(&blob, 2, &greys);
            assert!(i0.is_disjoint(&greys.into()), "{name}: the standing arrow paints no grey");
            assert!(g2 * 10 >= a2 * 9, "{name}: the record's second pose is painted in greys");
            if i < 4 {
                assert_eq!(p0, p2, "{name}: for the first chapters it does not even move — a repain alone");
            }
        }
    }

    /// The same reading the game runs — through `read_art`, from the
    /// directory an actual launch would carry — with no container at
    /// all: no part has art, but the layout still counts, and nothing
    /// fails. The drawing's law needs no art to hold.
    #[test]
    fn the_map_stands_without_its_art_when_the_container_is_not() {
        let art = read_art(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../no-such-tree"), 3);
        assert_eq!(art.back, None, "no container, no map, no error");
        assert!(art.words.iter().all(|w| *w == WordArt::default()));
        assert_eq!(art.arrows, vec![None; 3], "the layout still counts the levels");
    }
}
