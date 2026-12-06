//! The pictures the map wears: what a composed picture IS in this
//! module (RGBA pixels with the anchor the record registered it by),
//! the shapes the `MENU` block's records decode into (corner words,
//! value words, chapter arrows, the screens' plate), the one label the
//! repository authors, and the letter sheet the map falls back to when
//! a record is not here. Nothing in this file reads a container or
//! touches a window: reading is `records`, drawing is `flow`. (Moved
//! out of the module root on 2026-12-03, the menu-structure step of
//! docs/roadmap/v0.2.md; the laws and measurements quoted below are
//! unchanged, word for word where they were written.)

/// One picture this engine has drawn or decoded for the map: RGBA pixels
/// with the anchor the original's records registered it by (0,0 for
/// anything this module draws itself). `flow` uploads these; nothing here
/// touches a GPU.
#[derive(Debug, Clone, PartialEq)]
pub struct Composed {
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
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

/// A value a switch may show, as the block carries it: two words, each
/// in the record's plain and emphasized frame. `TRUDN.SEQ` is the
/// difficulty pair (trudny, łatwy) and `TAKNIE.SEQ` the yes/no pair
/// (nie, tak) — one record per value KIND, four frames each, the
/// emphasized variant being the one the original showed on the row the
/// ask stood on (read from the records 2026-12-02; the frame order is
/// pinned by `the_option_words_are_the_pairs_the_form_asks_for`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ValueArt {
    pub off: Option<WordArt>,
    pub on: Option<WordArt>,
}

/// The screen's value words, one per value KIND the records carry —
/// never one per row, because the original reuses its words exactly as
/// it reuses its lettering: the difficulty row reads the difficulty
/// pair, and the gamepad row — and the engine's row below it — read
/// the yes/no pair. The two sound rows read neither: the form carries
/// their bars, and [`Art::slider`] their knob. Every part is optional:
/// where a record is not, that row speaks with the sheet's words
/// ([`OPTION_ON`], [`OPTION_OFF`]) like every other missing picture.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Values {
    /// `TRUDN.SEQ` — trudny / łatwy.
    pub difficulty: ValueArt,
    /// `TAKNIE.SEQ` — nie / tak.
    pub yes_no: ValueArt,
}

/// The map stands one arrow per chapter it HAS: the chapters the
/// container carries in order from `LEVEL01.SEQ`, and any the catalog
/// lists beyond them. The container runs to `LEVEL11`; the twelfth
/// chapter of the scope has no arrow record, and the probe stops there
/// (the container's own limit — cross-checked against the records
/// 2026-12-02, `the_map_records_are_the_pictures_the_menu_claims`).
/// The probe bound is the scope's chapter count, so a fuller container
/// would still be read; a listed level is never hidden.
pub const MAX_CHAPTER_RECORDS: usize = 24;

/// A held arrow's press: the picture gives way by this many map px —
/// a button's own press is the move down, not a change of colour
/// (asked 2026-12-02: "hold on arrow shouldnt change color, should
/// give pressed effect"). The record's own second pose is a grey
/// repainting of the arrow, not a moved one, so the engine authors
/// the move and keeps every colour the records painted.
pub const PRESS_SHIFT: [i32; 2] = [0, 1];

/// A chapter arrow, exactly as its record carries it: the standing
/// pose, the START pose (its frame 1 — the arrow with the invitation
/// word drawn into it), and the level's own cursive name. The record's
/// frame 2 is read and dropped: it is the record's own answer to a
/// held arrow, but it is painted in its palette's greys — for the
/// first chapters even frame 0's shape unchanged — a recolour, and the
/// owner asked that a pressed arrow not change colour at all ("hold on
/// arrow shouldnt change color, should give pressed effect",
/// 2026-12-02; measured in `the_records_second_pose_is_a_repaint_not_a_move`).
/// The map's press is a position shift instead
/// ([`PRESS_SHIFT`], drawn by `Game::arrow_base`).
/// Every frame keeps its own record anchor, which IS its place on the
/// map — the map needs no spots of its own for these.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ArrowArt {
    pub pose: Option<Composed>,
    pub start: Option<Composed>,
    pub name: Option<Composed>,
}

/// The map's authored pictures, read from the `MENU` block of the
/// game's own `ANIMACJE` container. Every part is optional: a game that
/// cannot read one draws that part plain (`screens::frame_menu`), and says
/// so once.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Art {
    /// `BACK.PCX` — the island map itself, the whole frame's ground.
    pub back: Option<(Vec<u8>, usize, usize)>,
    /// The corner words, one per `CORNERS` entry.
    pub words: Vec<WordArt>,
    /// The chapter arrows and names, one per chapter the map HAS: index
    /// `i` is `LEVEL{i+1:02}.SEQ`, the record for the (i+1)-th chapter.
    /// The container carries the chains through `LEVEL11` — the
    /// twelfth chapter of the scope has no arrow record, and the probe
    /// stops at the first chapter whose record is not; a chapter the
    /// records do not carry but the catalog lists is a `None` slot, and
    /// its arrow falls back to a label at `FALLBACK_ARROW_SPOTS`.
    pub arrows: Vec<Option<ArrowArt>>,
    /// `OPTIONS.PCX` — the full-screen plate the block carries for the
    /// corner screens (`Screen::Opcje`, `Screen::Autorzy`). Read with
    /// its OWN palette tail: it is a whole picture, not a decoupage.
    pub options: Option<(Vec<u8>, usize, usize)>,
    /// `OPCJEBK.SEQ` — the OPCJE screen's own FORM: its title, its
    /// four labels and its two slider tracks, one composed picture
    /// standing where its own anchor says (39,4). This is what made our
    /// options screen look nothing like the original's: the original
    /// spells its form, we were spelling ours ([`OPTION_ROWS`]).
    pub form: Option<Composed>,
    /// The value words the rows show (`TRUDN.SEQ`, `TAKNIE.SEQ`) and
    /// the screen's two bottom words (`PLOK.SEQ` = OK, `ANULUJ.SEQ` =
    /// ANULUJ).
    pub values: Values,
    pub ok: WordArt,
    pub cancel: WordArt,
    /// `SCROLL.SEQ` — the knob the form's two volume bars move with
    /// (asked 2026-12-02: "audio isnt on/off there are sliders to
    /// change volume"). Two frames, plain then emphasized, like every
    /// word record — and the one record of the block anchored INSIDE
    /// itself: its anchor is its own middle, so it is the picture you
    /// stand at a spot rather than by a corner. `screens::draw_slider`
    /// stands it at the bar's filled edge.
    pub slider: WordArt,
    /// The authored labels for rows no record spells, read from
    /// [`AUTHORED_LABEL_ROOT`], one per option row (`None` except where
    /// [`AUTHORED_LABELS`] names a picture for that row).
    pub options_labels: Vec<Option<(Vec<u8>, usize, usize)>>,
    /// `MOUSE.SEQ` — the pointer the original drew for the map's mouse.
    pub pointer: Option<Composed>,
}

/// The one authored art the screens carry: the PNG for the fifth row's
/// label, the word the block has no record for. The owner authored it
/// (2026-12-02, over the OPCJE screen: "here is tekst for option
/// WSZYSTKO, find way to convert it to png without background"); it is
/// repository content, tracked and recorded in docs/provenance.md, never
/// cooked — but it is carried where the game reaches it: inside the
/// screens bundle, `assets_cooked/screens/authored/`, listed by that
/// bundle's manifest (`authored:`) and left byte-for-byte by the cook
/// (see `ll_cook::screens::bake_authored` and `manifest::AuthoredArt`).
/// The root is the working directory, the same in-repo default
/// `config/` and `assets_cooked/` are, and a game run from elsewhere
/// simply shows the sheet's word instead. The spelling is pinned
/// against `records::SCREENS_BUNDLE` by a test.
pub const AUTHORED_LABEL_ROOT: &str = "assets_cooked/screens/authored";
/// Which row is the engine's own — the one the form spells no label
/// for. [`AUTHORED_LABELS`] names its rows by this index.
pub const ENGINE_ROW: usize = 4;
/// (row, word, file): the label, per ROW, that the repository authors.
pub const AUTHORED_LABELS: [(usize, &str, &str); 1] = [(ENGINE_ROW, "WSZYSTKIE POZIOMY", "wszystkie-poziomy.png")];

/// The word of the map's invitation — the START the first chapter's
/// arrow carries while the run has played nothing (`entries`'
/// `invitation` says which arrow rides it). Where the chapter's record
/// does not carry the word, the letter sheet below draws it.
pub const INVITATION: &str = "START";

/// The map's letter sheet, authored HERE for the fallback the module's
/// head names: where the records carry a word, that word IS the map's
/// and this sheet is never asked. A 5×7 grid per glyph (rows top to
/// bottom, the high bit of each row the leftmost column), for the words
/// the map must still say without its records — the levels' own names
/// as the catalog writes them and the invitation word. It draws
/// uppercase only; anything it has no grid for is a space.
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
    let glyphs: Vec<usize> = text
        .chars()
        .map(|letter| {
            let upper = letter.to_ascii_uppercase();
            FONTS.iter().position(|(glyph, _)| *glyph == upper).unwrap_or(FONTS.len() - 1)
        })
        .collect();
    if glyphs.is_empty() {
        return None;
    }
    let cell_width = 6 * scale; // 5 px of grid + one px between
    let width = cell_width * glyphs.len() - scale;
    let height = 7 * scale;
    let mut rgba = vec![0u8; width * height * 4];
    for (letter_index, &font_index) in glyphs.iter().enumerate() {
        let rows = FONTS[font_index].1;
        for (row_index, row) in rows.iter().enumerate() {
            for column in 0..5usize {
                if row & (1 << (4 - column)) != 0 {
                    let pixel_left = letter_index * cell_width + column * scale;
                    for row_pixel in 0..scale {
                        let pixel_offset = ((row_index * scale + row_pixel) * width + pixel_left) * 4;
                        rgba[pixel_offset] = 255;
                        rgba[pixel_offset + 1] = 255;
                        rgba[pixel_offset + 2] = 255;
                        rgba[pixel_offset + 3] = 255;
                    }
                }
            }
        }
    }
    Some(Composed { rgba, width, height, anchor: [0, 0] })
}

#[cfg(test)]
mod tests {
    use super::{Composed, INVITATION, label};

    /// The letter sheet answers every word the map has to say: the
    /// invitation and the names the shipped catalog writes (uppercase,
    /// digits, the dot). An unknown letter draws a gap, never a fail.
    #[test]
    fn the_sheet_draws_every_word_the_map_writes() {
        let start = label(INVITATION, 2).expect("the invitation draws");
        assert_eq!(start.width, (6 * 5 - 1) * 2, "five glyphs at the sheet's cell");
        assert_eq!(start.height, 14, "the 7-row grid at two px a row");
        assert!(start.rgba.iter().any(|byte| *byte > 0), "white ink, not an empty frame");
        let names: Vec<Composed> = ["ZARIA.01", "ENA.03", "KADMAR.07", "TUNGA2.12"]
            .iter()
            .map(|name| label(name, 2).unwrap_or_else(|| panic!("the name {name} does not draw")))
            .collect();
        assert!(names.iter().all(|name| name.rgba.iter().any(|byte| *byte > 0)));
    }
}
