//! The menu: the frame a framed launch stands on between levels
//! (docs/archive/REFACTOR-PLAN.md P5, docs/roadmap/v0.2.md: "losing
//! ALL lives brings up
//! the MAIN MENU; finishing a level … starts the NEXT level …, until then the
//! window lets go"). The arrows are EXACTLY the level catalog (`levels`):
//! implemented means on the map — a level select can name no level that cannot be
//! played, and it cannot hide a level that can.
//!
//! The map wears the GAME's own pictures: the island map of the original
//! (`ANIMACJE` → `MENU` → `BACK.PCX`), its corner words (`WYJSCIE/
//! RESTART/OPCJE/AUTORZY.SEQ`, each with the normal and the emphasized
//! variant), the level arrows and names (`LEVEL01…LEVEL11.SEQ` — a
//! four-frame chain per chapter: arrow, arrow-and-START, a second arrow
//! pose, the level's own cursive name) and its mouse pointer
//! (`MOUSE.SEQ`). Those records belong to the game and not to any level,
//! so — like the boot screens of `chain` below, and by the same law —
//! they are read RAW from the `--data` tree at runtime; the cook carries
//! a level's art, no level owns the map. The container records carry no
//! palette of their own: `BACK.PCX`'s own tail IS the menu palette, and
//! it is the one this engine reads the words and arrows with (the greens
//! and the reds it draws are the ones in the records — measured
//! 2026-12-02). And the records carry their PLACES: every word, arrow
//! and name frame's anchor IS the negated position on the 320×200 map it
//! stands at — drawing each frame at spot (0,0) through the same
//! anchor subtraction the whole renderer obeys places the menu exactly
//! as the original drew it (verified against the reference recordings
//! and pinned by `the_map_records_are_the_pictures_the_menu_claims`). Where the records
//! are not, the same layout stands on the game's black screen at the
//! `FALLBACK_*` places with drawn frames and labels, exactly as a level
//! with no card keeps its row.
//!
//! The map's words ARE the original's: the corner words and every
//! level's own cursive name sit in the records, so a map read from them
//! needs no letters of this engine's. The 5×7 sheet below is what the
//! map falls back to when the container is not (and to the START
//! invitation word a chapter record does not carry): the menu's first
//! reading — "there is no letter sheet in the authored art, so the menu
//! invents none" (docs/roadmap/v0.2.md, 2026-12-01) — stands only as
//! that fallback; the user's shape ("arrow to first level with START …
//! other arrow with ZARIA level name", 2026-12-02) is what the records
//! themselves draw.
//!
//! The corner OPTIONS: the map shows every corner its records carry —
//! `WYJSCIE`, `RESTART`, `OPCJE`, `AUTORZY` — and honours the ones the
//! engine can answer: `WYJSCIE` (let go of the window) and `RESTART`
//! (back to the level the run stands on). Asking for `OPCJE` or
//! `AUTORZY` says so plainly and keeps the map standing — they wait for
//! an options screen and credits (docs/roadmap/v0.2.md, "Not built").
//! Showing a corner is not promising an answer; hiding none keeps the
//! map the picture its records say it is.
//!
//! The map answers MOUSE as well as keys: the pointer is the record's
//! own (`MOUSE.SEQ`), standing ON the picture; over a standing arrow or
//! corner it HOLDS that ask — the same cursor the keys walk — and a
//! click confirms it, exactly as the jump key does. The chosen ask
//! answers visibly: an arrow adds its record's second pose and its
//! name, a corner word takes its emphasized variant.
//!
//! The KEYS reuse the shipped map (`keymap`) with no new actions, read
//! on the original menu's two axes: the move keys LEFT/RIGHT step within
//! the standing arrows or among the corner words, UP/DOWN switch which
//! of the two the keys are walking, the jump key — Space, its only
//! shipped binding — confirms, and Escape lets go. One key law, read
//! differently by the state that owns the window, exactly as every
//! other state reads it.

use std::path::{Path, PathBuf};

use ll_format::{llrs, pcx, seq};

/// The menu screen the records are drawn at: `BACK.PCX`'s own size. The
/// original presented the map in a 640×400 mode over the same art; this
/// engine scales the band it frames, so the authored 320×200 is the one
/// coordinate space `MAP_SPOTS` speaks.
pub const BACK_W: usize = 320;
pub const BACK_H: usize = 200;

/// One menu entry: the level, from the catalog. The pictures its arrow
/// stands with are uploaded beside the map by the viewer (`flow`), not
/// carried here; a level whose art will not read keeps its arrow, drawn
/// as a plain frame with its name, because a registered level is playable
/// whatever art it has.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub slug: String,
    /// The level's name as it writes itself — the log line, and the
    /// word the map names the arrow with.
    pub name: String,
    pub bundle: PathBuf,
}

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

/// The cursor's one law, over any list the menu walks — the standing
/// arrows, the corner words: it stays on the list, and stepping past an
/// end arrives at the other one. Two levels, Up from the first, wrap
/// to the last — the same law any count of levels has.
pub fn move_cursor(count: usize, at: usize, up: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if up { (at + count - 1) % count } else { (at + 1) % count }
}

/// How far the run has come, for as long as the run stands: which levels
/// it started, which it finished, which it last stood on. This is the
/// map's memory, not the world's — the menu is a frame, not a
/// simulation, and no measurement ever sees it (the determinism law,
/// `docs/architecture.md` §The determinism law). `flow` marks the two
/// edges: `start_level` has started, and `level_chain_on` has seen the
/// ending. It is not written down between runs: a finished run's
/// progress lives as long as the run, and the map a new process opens
/// starts again at its beginning.
#[derive(Debug, Default, Clone)]
pub struct Progress {
    started: Vec<String>,
    won: Vec<String>,
    last: Option<String>,
}

impl Progress {
    /// The run has begun a level — from an arrow, from a restart, from
    /// the chain: every real level start goes through `start_level`.
    pub fn start(&mut self, slug: &str) {
        if !self.started.iter().any(|s| s == slug) {
            self.started.push(slug.to_owned());
        }
        self.last = Some(slug.to_owned());
    }
    /// The run has seen a level's ending: the arrow to the NEXT level
    /// unlocks with it (docs/roadmap/v0.2.md, the user's shape:
    /// "finishing levels unlock new arrows to next levels").
    pub fn win(&mut self, slug: &str) {
        if !self.won.iter().any(|s| s == slug) {
            self.won.push(slug.to_owned());
        }
    }
    /// Whether this run has begun ANY level yet: before that, the map
    /// shows the START invitation; after it, the levels' own arrows.
    pub fn ever_started(&self) -> bool {
        !self.started.is_empty()
    }
    /// The levels this run has finished — the map reads them through
    /// `unlocked`, and the flow's tests ask for them directly.
    pub fn wins(&self) -> &[String] {
        &self.won
    }
    /// The level a corner `RESTART` restarts: the one the run last stood
    /// on; where it never stood on one, the next one the map offers. One
    /// rule for both cases — restart is the level the game would put the
    /// player back at.
    pub fn restart_target(&self, slugs: &[String]) -> Option<usize> {
        if let Some(last) = &self.last
            && let Some(at) = slugs.iter().position(|s| s == last)
        {
            return Some(at);
        }
        let unlocked = unlocked(slugs, &self.won);
        (0..unlocked).find(|i| !self.started.iter().any(|s| *s == slugs[*i])).or((unlocked > 0).then_some(0))
    }
}

/// How many of the listed levels the map may offer: the leading ones the
/// run has finished, plus the first it has not — that one is the level to
/// play, so its arrow stands whether or not it has ever been started. The
/// catalog's order is the game's order (`levels::next`), so "unlocked" is
/// a prefix and nothing else.
pub fn unlocked(slugs: &[String], won: &[String]) -> usize {
    let first_unfinished = slugs.iter().take_while(|s| won.iter().any(|w| w == *s)).count();
    (first_unfinished + 1).min(slugs.len())
}

/// The arrows standing on the map, as indexes into the listed levels,
/// in the catalog's order. One law with two faces, in the run's own
/// words (the user, 2026-12-02): "on beginnig should be arrow to first
/// level with START, after first lauch other arrow with ZARIA level
/// name, finishing levels unlock new arrows to next levels" — before the
/// run has begun any level, exactly ONE arrow stands, an invitation to
/// the first level; once it has, every UNLOCKED level stands, named,
/// and a finished level opens the arrow after it.
pub fn arrows(slugs: &[String], progress: &Progress) -> Vec<usize> {
    let open = unlocked(slugs, &progress.won);
    if !progress.ever_started() {
        // The invitation points at the first level the run has not
        // begun — while nothing is begun, the first level.
        let next = slugs[..open].iter().position(|s| !progress.started.iter().any(|p| p == s)).unwrap_or(0);
        if open > 0 { vec![next] } else { Vec::new() }
    } else {
        (0..open).collect()
    }
}

/// A corner of the map. The map shows every corner its records carry;
/// `honoured` says which the engine can answer today — asking for the
/// rest says so and keeps the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    /// Let go of the window — the map's `WYJSCIE`, answered by the run's
    /// existing end law.
    Wyjscie,
    /// Back to the level the run stands on — the map's `RESTART`,
    /// answered by `Progress::restart_target` through `start_level`.
    Restart,
    /// Credits — the map's `AUTORZY`. Shown; no credits screen yet.
    Autorzy,
    /// Options — the map's `OPCJE`. Shown; no options screen yet.
    Opcje,
}

/// The corners on the map: exactly the four the records carry, in the
/// picture's own order (the anchors that place them, top-left, top-right,
/// bottom-left, bottom-right).
pub const CORNERS: [Corner; 4] = [Corner::Wyjscie, Corner::Restart, Corner::Autorzy, Corner::Opcje];

impl Corner {
    /// Whether the engine has an answer for this corner today.
    pub const fn honoured(self) -> bool {
        matches!(self, Self::Wyjscie | Self::Restart)
    }
    /// The ANIMACJE/MENU record whose cursive art draws this corner.
    pub fn record(self) -> &'static str {
        match self {
            Self::Wyjscie => "WYJSCIE.SEQ",
            Self::Restart => "RESTART.SEQ",
            Self::Autorzy => "AUTORZY.SEQ",
            Self::Opcje => "OPCJE.SEQ",
        }
    }
    /// The word itself, for where the art is not: the map still names
    /// its corners, in the original's own words.
    pub fn word(self) -> &'static str {
        match self {
            Self::Wyjscie => "wyjscie",
            Self::Restart => "restart",
            Self::Autorzy => "autorzy",
            Self::Opcje => "opcje",
        }
    }
}

/// The ask the pointer holds or a click answers: one of the standing
/// arrows — by its position in the standing list, the same index space
/// the keyboard's cursor uses — or one corner word. One ask, whichever
/// of the two inputs named it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Arrow(usize),
    Corner(usize),
}

/// Where the corner words fall back to when their records are not —
/// the same four places the records' own anchors name (THE ENGINE'S
/// OWN only for that fallback; `the_fallback_places_stand_on_the_map`
/// keeps them inside).
pub const FALLBACK_WORD_SPOTS: [[i32; 2]; 4] = [[8, 4], [255, 3], [4, 180], [260, 183]];

/// Where a NAME label falls back to when the chapter's record is not —
/// one per catalog position, in the sea clear of the islands (THE
/// ENGINE'S OWN, for that fallback alone: where the record IS, its own
/// anchor places the arrow and name and this table is never asked).
pub const FALLBACK_ARROW_SPOTS: [[i32; 2]; 11] = [
    [79, 17],   // the first chapter's, at the spot its own record names
    [112, 8],   // the green isle, upper edge
    [172, 4],   // the rocky isle, upper edge
    [196, 22],  // the coral isle, left edge
    [96, 150],  // the ice isle, lower edge
    [96, 92],   // the ice isle, upper edge
    [286, 96],  // the open sea right of the map
    [244, 96],  // the sea below the coral isle
    [272, 10],  // the far rock at the corner
    [8, 96],    // the open sea left of the map
    [150, 172], // the lower shore's sand
];

/// One picture this engine has drawn or decoded for the map: RGBA pixels
/// with the anchor the original's records registered it by (0,0 for
/// anything this module draws itself). `flow` uploads these; nothing here
/// touches a GPU.
#[derive(Debug, Clone, PartialEq)]
pub struct Composed {
    pub rgba: Vec<u8>,
    pub w: usize,
    pub h: usize,
    pub anchor: [i32; 2],
}

/// A corner word: the plain variant and the one the original ships for
/// the selection (the .SEQ records carry the normal/emphasized pair —
/// the only selection animation the records hold).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct WordArt {
    pub plain: Option<Composed>,
    pub emphasis: Option<Composed>,
}

/// A chapter arrow, exactly as its record carries it: the standing
/// pose, the START pose (its frame 1 — the arrow with the invitation
/// word drawn into it), the second pose the original drew alongside for
/// the chosen ask, and the level's own cursive name. Every frame keeps
/// its own record anchor, which IS its place on the map — the map
/// needs no spots of its own for these.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ArrowArt {
    pub pose: Option<Composed>,
    pub start: Option<Composed>,
    pub pose2: Option<Composed>,
    pub name: Option<Composed>,
}

/// The map's authored pictures, read from the `MENU` block of the
/// game's own `ANIMACJE` container. Every part is optional: a game that
/// cannot read one draws that part plain (`flow::frame_menu`), and says
/// so once.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Art {
    /// `BACK.PCX` — the island map itself, the whole frame's ground.
    pub back: Option<(Vec<u8>, usize, usize)>,
    /// The corner words, one per `CORNERS` entry.
    pub words: Vec<WordArt>,
    /// The chapter arrows and names, one per catalog entry (index `i` is
    /// `LEVEL{i+1:02}.SEQ`, the record for the (i+1)-th chapter);
    /// beyond the eleven the container carries there is no art, and the
    /// arrow falls back to a label at `FALLBACK_ARROW_SPOTS`.
    pub arrows: Vec<Option<ArrowArt>>,
    /// `MOUSE.SEQ` — the pointer the original drew for the map's mouse.
    pub pointer: Option<Composed>,
}

/// Read the map's records from `<data>/ANIMACJE`. Nothing here is a
/// failure worth stopping a launch for: an absent container, an absent
/// block, an undecodable record all answer the same way — that part
/// stands without its art, and the layout still counts: `words` always
/// carries one entry per offered corner and `arrows` one per catalog
/// level, each `None` where no art was read. The palette is `BACK.PCX`'s
/// own tail: the block's records carry none, and the map is drawn with
/// exactly that palette, so the words' greens and the arrows' reds are
/// the records'.
pub fn read_art(data: &Path, catalog_len: usize) -> Art {
    let mut art = Art {
        words: CORNERS.iter().map(|_| WordArt::default()).collect(),
        arrows: (0..catalog_len).map(|_| None).collect(),
        ..Art::default()
    };
    let Ok(bytes) = std::fs::read(data.join("ANIMACJE")) else { return art };
    let Ok(container) = llrs::Container::parse(&bytes) else { return art };
    let Some(block) = container.find("MENU") else { return art };
    let Ok(records) = container.block(block) else { return art };
    let find = |name: &str| -> Option<Vec<u8>> {
        let rec = records.iter().find(|r| r.id != 0 && r.name.as_deref() == Some(name))?;
        container.payload(rec).ok().map(|p| p.to_vec())
    };
    let Some(palette) = read_back(&find, &mut art) else { return art };
    read_words(&find, &mut art, &palette);
    read_arrows(&find, &mut art, &palette);
    read_pointer(&find, &mut art, &palette);
    art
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
/// art was read. A word's frames are complete pictures, not a delta
/// chain — the probe of 2026-12-02 drew the first one whole and the
/// second the same word emphasized; that second variant is what the
/// original used for the selection.
fn read_words(find: &impl Fn(&str) -> Option<Vec<u8>>, art: &mut Art, palette: &[[u8; 3]]) {
    for (i, c) in CORNERS.iter().enumerate() {
        let Some(payload) = find(c.record()) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        art.words[i].plain = compose(&blob, blob.frames(), |k| k == 0, palette);
        art.words[i].emphasis = compose(&blob, blob.frames(), |k| k > 0, palette);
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
        *slot = Some(ArrowArt { pose: frame(0), start: frame(1), pose2: frame(2), name: frame(3) });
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

/// The map's letter sheet, authored HERE for the fallback the module's
/// head names: where the records carry a word, that word IS the map's
/// and this sheet is never asked. A 5×7 grid per glyph (rows top to
/// bottom, the high bit of each row the leftmost column), for the words
/// the map must still say without its records — the levels' own names
/// as the catalog writes them and the invitation word. It draws
/// uppercase only; anything it has no grid for is a space.
pub const INVITATION: &str = "START";

/// The letter grids, one per row bit — A–Z, 0–9, `.` and `-`, and the
/// space last. Authored by this engine; a label of only these letters
/// is what `label` draws.
const FONTS: [(char, [u8; 7]); 39] = [
    ('A', [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('B', [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E]),
    ('C', [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E]),
    ('D', [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E]),
    ('E', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F]),
    ('F', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10]),
    ('G', [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F]),
    ('H', [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('I', [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('J', [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C]),
    ('K', [0x11, 0x11, 0x12, 0x1C, 0x12, 0x11, 0x11]),
    ('L', [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F]),
    ('M', [0x11, 0x11, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11]),
    ('O', [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('P', [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10]),
    ('Q', [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D]),
    ('R', [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11]),
    ('S', [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E]),
    ('T', [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('V', [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04]),
    ('W', [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A]),
    ('X', [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11]),
    ('Y', [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04]),
    ('Z', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F]),
    ('0', [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E]),
    ('1', [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('2', [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F]),
    ('3', [0x1F, 0x01, 0x02, 0x06, 0x01, 0x11, 0x0E]),
    ('4', [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02]),
    ('5', [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E]),
    ('6', [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E]),
    ('7', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E]),
    ('9', [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C]),
    ('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C]),
    ('-', [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00]),
    (' ', [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
];

/// A label's pixels: the word `text` in the sheet above, at the given
/// pixel scale, white ink on nothing. The map draws the levels' names
/// and the invitation; no other words are this engine's to say.
pub fn label(text: &str, scale: usize) -> Option<Composed> {
    let scale = scale.max(1);
    let chars: Vec<usize> = text
        .chars()
        .map(|c| {
            let up = c.to_ascii_uppercase();
            FONTS.iter().position(|(g, _)| *g == up).unwrap_or(FONTS.len() - 1)
        })
        .collect();
    if chars.is_empty() {
        return None;
    }
    let cw = 6 * scale; // 5 px of grid + one px between
    let w = cw * chars.len() - scale;
    let h = 7 * scale;
    let mut rgba = vec![0u8; w * h * 4];
    for (gi, &fi) in chars.iter().enumerate() {
        let rows = FONTS[fi].1;
        for (ry, row) in rows.iter().enumerate() {
            for cx in 0..5usize {
                if row & (1 << (4 - cx)) != 0 {
                    let px = gi * cw + cx * scale;
                    for sy in 0..scale {
                        let p = ((ry * scale + sy) * w + px) * 4;
                        rgba[p] = 255;
                        rgba[p + 1] = 255;
                        rgba[p + 2] = 255;
                        rgba[p + 3] = 255;
                    }
                }
            }
        }
    }
    Some(Composed { rgba, w, h, anchor: [0, 0] })
}

#[cfg(test)]
mod tests {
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

    /// The cursor stays on the list at any count and wraps at both
    /// ends — one level does not move, two toggle, three cycle. The
    /// same law walks the arrows and the corner words alike.
    #[test]
    fn the_cursor_stays_on_the_list_and_wraps() {
        assert_eq!(move_cursor(1, 0, true), 0);
        assert_eq!(move_cursor(1, 0, false), 0);
        assert_eq!(move_cursor(2, 0, false), 1);
        assert_eq!(move_cursor(2, 1, false), 0, "past the last, the first");
        assert_eq!(move_cursor(2, 0, true), 1, "before the first, the last");
        let mut at = 0;
        for _ in 0..4 {
            at = move_cursor(3, at, false);
        }
        assert_eq!(at, 1, "three levels cycle");
    }

    fn slugs(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("lvl-{i}")).collect()
    }

    /// The map's map of progress: the first level stands whether or not
    /// anything is finished, and only a FINISHED level opens the arrow
    /// after it — a prefix, one level at a time, exactly the catalog's
    /// order.
    #[test]
    fn finishing_a_level_unlocks_the_next_arrow() {
        let three = slugs(3);
        let p = Progress::default();
        assert_eq!(unlocked(&three, &p.won), 1, "the first level always stands");
        let mut p = Progress::default();
        p.start("lvl-0");
        p.win("lvl-0");
        assert_eq!(unlocked(&three, &p.won), 2, "the win opens the next");
        let mut p = p.clone();
        p.win("lvl-1");
        assert_eq!(unlocked(&three, &p.won), 3, "and the next");
        p.win("lvl-2");
        assert_eq!(unlocked(&three, &p.won), 3, "never past what is listed");
        // Started-but-not-won does NOT open the next: the ending, not
        // the visit, is what unlocks.
        let mut p = Progress::default();
        p.start("lvl-0");
        p.start("lvl-1"); // via a restart through a win-less chain
        assert_eq!(unlocked(&three, &p.won), 1, "the ending, not the visit, is what unlocks");
    }

    /// The run's own words, both faces of one law: before it has begun
    /// any level the map stands ONE arrow, the invitation at the first
    /// level; once it has, every unlocked level stands by itself — and
    /// a win opens the next level's arrow while the invitation stays
    /// gone.
    #[test]
    fn one_start_arrow_first_then_the_levels_own_arrows() {
        let two = slugs(2);
        // A fresh run: one arrow, at the first level.
        let p = Progress::default();
        assert_eq!(arrows(&two, &p), vec![0]);
        // The first launch: the level stands named; nothing else opens
        // until it is finished.
        let mut p = Progress::default();
        p.start("lvl-0");
        assert_eq!(arrows(&two, &p), vec![0]);
        // The win: the arrow to the next level joins it.
        p.win("lvl-0");
        assert_eq!(arrows(&two, &p), vec![0, 1]);
        // A run with nothing listed stands no arrows at all (the frame
        // that could list them let go of the window earlier).
        assert_eq!(arrows(&[], &Progress::default()), Vec::<usize>::new());
    }

    /// The map shows every corner its records carry — all four, in the
    /// picture's own order. Showing a corner is not promising an answer
    /// (the user asked for the corners to appear, 2026-12-02); each is
    /// named by the original's own record.
    #[test]
    fn the_map_shows_every_corner_it_has_and_honours_only_what_it_can() {
        assert_eq!(CORNERS, [Corner::Wyjscie, Corner::Restart, Corner::Autorzy, Corner::Opcje]);
        for c in CORNERS {
            assert!(!c.record().is_empty() && c.record().ends_with(".SEQ"));
            assert!(!c.word().is_empty());
        }
    }

    /// Of the corners the map shows, the engine ANSWERS exactly two —
    /// `wyjscie` and `restart`; the rest wait (docs/architecture.md
    /// §Game flow). No answer stands for an option the engine has none
    /// for — the law the map-menu's first shape named this.
    #[test]
    fn the_map_offers_only_what_it_can_honour() {
        let honoured: Vec<_> = CORNERS.iter().filter(|c| c.honoured()).collect();
        assert_eq!(honoured, vec![&Corner::Wyjscie, &Corner::Restart]);
    }

    /// The restart answers one rule in both cases: the level the run
    /// last stood on, or — never having stood on one — the next the
    /// map offers.
    #[test]
    fn a_restart_returns_to_the_level_the_run_stands_on() {
        let two = slugs(2);
        let p = Progress::default();
        assert_eq!(p.restart_target(&two), Some(0), "never started: the first level");
        let mut p = Progress::default();
        p.start("lvl-0");
        p.win("lvl-0");
        assert_eq!(p.restart_target(&two), Some(0), "the one it last stood on, even when more are open");
        let mut p2 = Progress::default();
        p2.start("lvl-1");
        p2.last = Some("gone".into());
        assert_eq!(p2.restart_target(&two), Some(0), "a level no list carries answers with the next the map offers");
    }

    /// Every FALLBACK place stands inside the map it is drawn on — the
    /// places this engine authors for the no-record case may be the
    /// engine's, but none of them may fall off the picture. Where the
    /// records ARE, their own anchors place the pictures instead.
    #[test]
    fn the_fallback_places_stand_on_the_map() {
        assert_eq!(FALLBACK_ARROW_SPOTS.len(), 11, "the container carries LEVEL01…LEVEL11");
        for [x, y] in FALLBACK_ARROW_SPOTS.iter().chain(FALLBACK_WORD_SPOTS.iter()) {
            assert!((0..BACK_W as i32).contains(x), "x {x} off the map");
            assert!((0..BACK_H as i32).contains(y), "y {y} off the map");
        }
    }

    /// The letter sheet answers every word the map has to say: the
    /// invitation and the names the shipped catalog writes (uppercase,
    /// digits, the dot). An unknown letter draws a gap, never a fail.
    #[test]
    fn the_sheet_draws_every_word_the_map_writes() {
        let start = label(INVITATION, 2).expect("the invitation draws");
        assert_eq!(start.w, (6 * 5 - 1) * 2, "five glyphs at the sheet's cell");
        assert_eq!(start.h, 14, "the 7-row grid at two px a row");
        assert!(start.rgba.iter().any(|p| *p > 0), "white ink, not an empty frame");
        let names: Vec<Composed> = ["ZARIA.01", "ENA.03", "KADMAR.07", "TUNGA2.12"]
            .iter()
            .map(|n| label(n, 2).unwrap_or_else(|| panic!("the name {n} does not draw")))
            .collect();
        assert!(names.iter().all(|n| n.rgba.iter().any(|p| *p > 0)));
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
    /// corner of the picture; every chapter arrow is a four-frame chain
    /// — arrow, arrow with the invitation word, a second pose, the
    /// level's own cursive name — each frame landing inside the map at
    /// its own anchor; and the block carries the mouse pointer.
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
        // A whole chapter arrow, a START frame, a second pose and a
        // WIDE name, all of them on the picture: the first chapter is
        // read through the same call a launch makes.
        let one = art.arrows.first().and_then(|a| a.as_ref()).expect("the chapter reads");
        for part in [&one.pose, &one.start, &one.pose2, &one.name] {
            let c = part.as_ref().expect("a frame of the chapter chain");
            let (x, y) = at(c);
            assert!(
                x >= 0 && y >= 0 && x + c.w as i32 <= BACK_W as i32 && y + c.h as i32 <= BACK_H as i32,
                "the frame stands on the map"
            );
        }
        assert!(one.pose.as_ref().unwrap().w >= 16, "a whole arrow, not a speck");
        assert!(one.name.as_ref().unwrap().w > one.name.as_ref().unwrap().h * 3, "a NAME is wide lettering");
        assert!(art.pointer.is_some(), "the block carries its mouse pointer");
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
