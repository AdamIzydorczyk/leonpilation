//! The menu: the frame a framed launch stands on between levels
//! (docs/archive/REFACTOR-PLAN.md P5, docs/roadmap/v0.2.md: "losing
//! ALL lives brings up
//! the MAIN MENU; finishing a level … starts the NEXT level …, until then the
//! window lets go"). The arrows are EXACTLY the level catalog (`levels`):
//! implemented means on the map — a level select can name no level that cannot be
//! played, and it cannot hide a level that can.
//!
//! The map wears the GAME's own pictures: the island map of the original
//! (`ANIMACJE` → `MENU` → `BACK.PCX`), its corner words (`WYJSCIE/RESTART
//! .SEQ`, each with the normal and the emphasized variant) and the level
//! arrows (`LEVEL01…LEVEL11.SEQ`, one red arrow per chapter). Those records
//! belong to the game and not to any level, so — like the boot screens of
//! `chain` below, and by the same law — they are read RAW from the `--data`
//! tree at runtime; the cook carries a level's art, no level owns the map.
//! The container records carry no palette of their own: `BACK.PCX`'s own
//! tail IS the menu palette, and it is the one this engine reads the words
//! and arrows with (the greens and the reds it draws are the ones in the
//! records — measured 2026-12-02). Where the records are not, the same
//! layout stands on the game's black screen with drawn frames and labels,
//! exactly as a level with no card keeps its row.
//!
//! The map's words are the original's (the cursive art); its level names
//! and the START invitation are letters THIS engine authored: the original
//! drew those as engine text whose sheet the records do not carry, and the
//! menu's first reading — "there is no letter sheet in the authored art,
//! so the menu invents none" (docs/roadmap/v0.2.md, 2026-12-01) — is the
//! record this shape overrides: the user asked for "arrow to first level
//! with START … other arrow with ZARIA level name" (2026-12-02), and
//! playability outranks fidelity (AGENTS.md). The cited record stays;
//! `LABELS` below is the sheet authored in its place.
//!
//! The corner OPTIONS follow the same law as the arrows, applied to
//! options: the map may offer no option it cannot honour, and it cannot
//! hide one it can. Today that is exactly two: `WYJSCIE` (let go of the
//! window) and `RESTART` (back to the level the run stands on). The
//! original drew two more, `OPCJE` and `AUTORZY`; they wait for an
//! options screen and credits to honour (docs/roadmap/v0.2.md, "Not
//! built") and join the corners when they exist.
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

/// A corner the map can offer. The menu may offer no option it cannot
/// honour and cannot hide one it can — the catalog law of the arrows,
/// applied to options; the order is the original's corner cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    /// Let go of the window — the map's `WYJSCIE`, answered by the run's
    /// existing end law.
    Wyjscie,
    /// Back to the level the run stands on — the map's `RESTART`,
    /// answered by `Progress::restart_target` through `start_level`.
    Restart,
}

/// The corners on the map today: exactly what the engine can honour.
pub const CORNERS: [Corner; 2] = [Corner::Wyjscie, Corner::Restart];

impl Corner {
    /// The ANIMACJE/MENU record whose cursive art draws this corner.
    pub fn record(self) -> &'static str {
        match self {
            Self::Wyjscie => "WYJSCIE.SEQ",
            Self::Restart => "RESTART.SEQ",
        }
    }
    /// The word itself, for where the art is not: the map still names
    /// its corners, in the original's own words.
    pub fn word(self) -> &'static str {
        match self {
            Self::Wyjscie => "wyjscie",
            Self::Restart => "restart",
        }
    }
}

/// Where the two offered corner words land, in the same 320×200 map
/// space as `MAP_SPOTS` — one per `CORNERS` entry, at the two lower
/// sea corners of the picture, clear of the islands (THE ENGINE'S OWN,
/// like the arrow spots: the records carry the words, never their
/// places). `the_arrows_all_stand_on_the_map` keeps both inside.
pub const CORNER_SPOTS: [[i32; 2]; 2] = [[40, 168], [280, 168]];

/// Where each level arrow's anchor point stands on the 320×200 map, by
/// its position in the catalog — one per `LEVEL01…LEVEL11.SEQ`, the
/// eleven the container carries. THE ENGINE'S OWN, said plainly: the
/// records carry the arrows, never their places (the original's places
/// were code, not data), so this table is authored here, one spot per
/// island or sea it points at, and the map is what it looks like:
///   index 0 the central great isle, 1 the green isle above it, 2 the
///   rocky isle, 3 the coral isle, 4 the sea at the ice, 5 the ice isle,
///   6 the deep sea right, 7 the sea below the coral, 8 the rock at the
///   corner, 9 the sea left, 10 the sand at the lower shore.
/// `the_arrows_all_stand_on_the_map` keeps every spot inside the map.
pub const MAP_SPOTS: [[i32; 2]; 11] = [
    [132, 62],  // the great isle's head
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
    /// The level arrows, one per catalog entry (index `i` is
    /// `LEVEL{i+1:02}.SEQ`, the record for the (i+1)-th chapter);
    /// beyond the eleven the container carries there is no art, and the
    /// arrow draws plain.
    pub arrows: Vec<Option<Composed>>,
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
    let palette = match find("BACK.PCX").and_then(|p| pcx::PcxImage::decode(&p).ok()) {
        Some(img) => {
            art.back = Some((pcx_rgba(&img), img.width, img.height));
            Vec::from_iter(img.palette.chunks(3).map(|c| [c[0], c[1], c[2]]))
        }
        None => return art,
    };
    for (i, c) in CORNERS.iter().enumerate() {
        let Some(payload) = find(c.record()) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        // The word's frames are complete pictures, not a delta chain —
        // the probe of 2026-12-02 drew the first one whole and the
        // second the same word emphasized; that second variant is what
        // the original used for the selection.
        art.words[i].plain = compose(&blob, blob.frames(), |k| k == 0, &palette);
        art.words[i].emphasis = compose(&blob, blob.frames(), |k| k > 0, &palette);
    }
    for (i, slot) in art.arrows.iter_mut().enumerate() {
        // The record for the (i+1)-th chapter, the name the container's
        // own index carries. Its first frame is the standing arrow; the
        // rest of its chain is the original's animation, and a menu that
        // animates an arrow later picks those frames the same way.
        let Some(payload) = find(&format!("LEVEL{:02}.SEQ", i + 1)) else { continue };
        let Ok(blob) = seq::SeqBlob::parse(&payload) else { continue };
        *slot = compose(&blob, blob.frames(), |k| k == 0, &palette);
    }
    art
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

/// The map's letter sheet, authored HERE for the reasons named in the
/// module's head: a 5×7 grid per glyph (rows top to bottom, the high
/// bit of each row the leftmost column), for the words the map must
/// say — the levels' own names as the catalog writes them and the
/// invitation word. It draws uppercase only; anything it has no grid
/// for is a space.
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

    /// The map offers exactly what the engine can honour: today the
    /// exit and the restart, each named by the original's own record;
    /// no option stands that has no answer, and an option that has an
    /// answer is never hidden — the catalog law, on options.
    #[test]
    fn the_map_offers_only_what_it_can_honour() {
        assert_eq!(CORNERS, [Corner::Wyjscie, Corner::Restart]);
        for c in CORNERS {
            assert!(!c.record().is_empty() && c.record().ends_with(".SEQ"));
            assert!(!c.word().is_empty());
        }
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

    /// Every arrow the table places stands inside the map it is drawn
    /// on — the authored spots may be the engine's, but none of them
    /// may fall off the picture.
    #[test]
    fn the_arrows_all_stand_on_the_map() {
        assert_eq!(MAP_SPOTS.len(), 11, "the container carries LEVEL01…LEVEL11");
        for [x, y] in MAP_SPOTS.iter().chain(CORNER_SPOTS.iter()) {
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

    /// The map's records are what the module says they are — the island
    /// map at its authored size, a readable pair of variants for every
    /// corner the map offers, and a composed picture for the first
    /// chapter's arrow. Asked of the container only where one is (the
    /// names and counts below are this repository's own pins against the
    /// records it reads, cross-checked 2026-12-02): BACK is 320×200,
    /// every offered word carries its plain+emphasized pair, and the
    /// chapter arrows are four-frame chains whose first frame composes
    /// to the whole arrow.
    #[test]
    fn the_map_records_are_the_pictures_the_menu_claims() {
        let Some(path) = container() else { return };
        let bytes = std::fs::read(&path).expect("the container reads");
        let c = llrs::Container::parse(&bytes).expect("the container parses");
        let block = c.find("MENU").expect("the MENU block stands");
        let recs = c.block(block).expect("the block reads");
        let find = |name: &str| -> Vec<u8> {
            let r = recs.iter().find(|r| r.id != 0 && r.name.as_deref() == Some(name)).expect(name);
            c.payload(r).expect("payload").to_vec()
        };
        let back = pcx::PcxImage::decode(&find("BACK.PCX")).expect("the map decodes");
        assert_eq!((back.width, back.height), (BACK_W, BACK_H), "the map is its authored size");
        for corner in CORNERS {
            let payload = find(corner.record());
            let blob = seq::SeqBlob::parse(&payload).expect("the word parses");
            assert!(blob.frames().len() >= 2, "{} carries the pair", corner.word());
        }
        // A whole arrow, not a speck: the frame's declared box is
        // 32×32, and the composed ink reaches a good part of it.
        let payload = find("LEVEL01.SEQ");
        let one = seq::SeqBlob::parse(&payload).expect("the arrow parses");
        assert_eq!(one.frames().len(), 4, "the chapter arrows are four-frame chains");
        let art = read_art(path.parent().unwrap(), 1);
        let arrow = art.arrows.first().and_then(|a| a.as_ref()).expect("the arrow composes");
        assert!(arrow.w >= 16 && arrow.h >= 16, "a whole arrow");
        assert!(art.words.iter().all(|w| w.plain.is_some()), "every offered corner has its word");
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
