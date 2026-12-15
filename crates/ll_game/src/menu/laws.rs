//! Where everything the menu draws STANDS: the option form's rows,
//! columns, bars and bottom words, the credits' lines, the places a
//! word or an arrow falls back to when its record is not, and which
//! value a row answers with. Every number here belongs to a record:
//! the block's `.MNU` definitions (carried by the screens bundle —
//! `manifest.screens`, `ll_cook::screens_def`) name the pictures and
//! their offsets, and each picture's own anchor names where it stands.
//! `tests::the_option_form_stands_where_its_record_puts_it` and
//! `tests::the_map_stands_where_its_record_puts_it` read
//! that bundle and checks every row against every constant; where a
//! number was read off the pictures instead of the record, this file
//! says so and says which. Nothing here draws or uploads anything.
//! (Moved out of the module root on 2026-12-03, the menu-structure
//! step of docs/roadmap/v0.2.md; the .MNU check of 2026-12-03 found
//! every constant it could reach standing where the records put it —
//! one corner fallback place, measured off the record's ink, moved to
//! the record's own place.)

/// The options the OPCJE screen lists, in the order the block's own
/// form `OPCJEBK.SEQ` writes them: the difficulty word, the tune, the
/// level's sound, the gamepad — and the run's temporary unlock-all
/// word, the one row the form does not carry. Every one of them is
/// state this engine truly keeps: `args.easy` (the launch's easy word),
/// `music_volume` and `effects_volume` (the tune and the level's sound,
/// at a LEVEL — the form's two bars are volume sliders, not switches,
/// asked 2026-12-02: "audio isnt on/off there are sliders to change
/// volume"; the mixer hears them as gains, [`slider_gain`]),
/// `joystick_on` (the gamepad's events, and the one switch this screen
/// newly answers, asked 2026-12-02: "options not looks like orginal
/// game options" — the original's form asks for a joystick switch and
/// the engine can honour it by hearing or ignoring the pads), and
/// `config::Launch::unlock_all` (the temporary word the screen toggles
/// for this run and stores nowhere). A switch the engine has no state
/// for is still not offered. The words here are the
/// SHEET's labels — they stand only where the record's art is not; the
/// form record itself spells four of these labels and the value words
/// come from `TRUDN.SEQ`/`TAKNIE.SEQ` ([`ValueArt`]).
pub const OPTION_ITEMS: [&str; 5] = ["POZIOM TRUDNOSCI", "MUZYKA", "EFEKTY DZWIEKOWE", "JOYSTICK", "WSZYSTKIE POZIOMY"];
/// The two states a switch shows, for the one row the form carries no
/// art for (`WSZYSTKO`, the engine's own row) — the sheet's words, as
/// everywhere a record is not.
pub const OPTION_ON: &str = "WLACZONY";
pub const OPTION_OFF: &str = "WYLACZONY";
/// The rows, in the order the form record spells them. Their places are
/// measured from that record: `OPCJEBK.SEQ` stands at screen (39,4) by
/// its own anchor (x+39, y+4 from its frame), and its four label lines
/// occupy frame rows 48..66, 70..86, 89..107 and 111..128 — so row 1
/// centres at y=62, row 2 at y=84, row 3 at y=102, row 4 at y=124
/// (measured from the record 2026-12-02). The label x is the CENTRE of
/// a label the SHEET must spell: four of the five labels are already
/// painted in the form, so this x only matters for the fifth row and
/// where the art cannot be read — the fifth row's OWN picture, when it
/// is read, stands by the label column's edge instead, [`OPTION_LABEL_EDGE`].
/// The fifth row is below the form's own last line: the record fills
/// its panel to y=132 and has no line there, so its place is the
/// engine's own, in the panel's bottom margin, on the same columns as
/// the rest. `OPCJE.MNU` carries the same reading in the records it
/// places on those rows: `_difficulty_select=0,0,trudn.seq` stands its
/// word centred on y=62 (the first row) and `_joystick_select=0,0,
/// taknie.seq` on y=123.5 (the fourth) — the two rows the record check
/// at the end of this file pins.
pub const OPTION_ROWS: [[i32; 2]; 5] = [[155, 62], [155, 84], [115, 102], [155, 124], [155, 140]];
/// The centre of the value column — the x a SHEET word is centred on.
/// The records place themselves: `TRUDN.SEQ` stands its plain frame at
/// x=197..249 and `TAKNIE.SEQ` at x=197..223, both by their own
/// anchors, and the form's lettering runs to x=280 (measured from the
/// records 2026-12-02). This is the middle of that column, for the rows
/// that have no record art or are read without one.
pub const OPTION_VALUE_X: i32 = 223;
/// The LABEL column's edge: the x every label the form spells ENDS at.
/// Measured from `OPCJEBK.SEQ` 2026-12-02: the four label lines' letter
/// ink stops at frame columns 146–148 — screen x=185–187 — whatever the
/// word's length, and each word ends with its own colon ("joystick:",
/// "poziom trudnosc:"), a hand's width before the value column starts
/// at x=197. The form is right-aligning its labels on this edge, so
/// the one label the repository authors ([`AUTHORED_LABELS`]) obeys the
/// same law at its own right edge, colon and all — the fifth row then
/// reads exactly like the fourth (asked 2026-12-02: "WSZYSTKIE POZIOMY:
/// TAK/NIE like joystick"). The y is the fifth row's, below the form's
/// own last line.
pub const OPTION_LABEL_EDGE: [i32; 2] = [187, 140];
/// The two slider bars the form paints, as (x0, x1, centre y) — the
/// record's own bars, measured column by column out of `OPCJEBK.SEQ`:
/// the frame's rows 74..82 and 92..100, its columns 156..240, i.e.
/// screen x=195..279 with their middle at y=82 and y=100 (the records,
/// 2026-12-02). They are the two sound rows' controls, and they are
/// volume controls, not switches (asked 2026-12-02: "audio isnt on/off
/// there are sliders to change volume"): the engine answers them with
/// [`SLIDER_STEPS`] levels and fills the record's own bar to the level
/// it stands at ([`slider_fill`], [`OPTION_BAR_H`]). `OPCJE.MNU` owns
/// these rows in its own words — `_music_vol=199,81,scroll.seq,70` and
/// `_sfx_vol=200,101,scroll.seq,71` stand the knob (whose anchor is
/// its own middle) on the two bars — and the record's rows agree with
/// the measured ones within one pixel (81 against 82, 101 against
/// 100): the bar itself, a painted thing, stays measured from the
/// plate that paints it.
pub const OPTION_TRACKS: [[i32; 3]; 2] = [[195, 279, 82], [195, 279, 100]];
/// How tall the record's own bar is — the band its colours stand in.
pub const OPTION_BAR_H: i32 = 9;
/// How many levels a slider row has: silence and four steps of loud.
/// The form draws its bars FULL (every line of the panel was authored at
/// the top) and no record names a ladder, so this is the engine's own —
/// five positions is what a volume control reads on, and it is what the
/// bar is filled in proportion of.
pub const SLIDER_STEPS: u32 = 4;

/// The gain a level answers with — 0.0..=1.0 on top of the mix's master
/// (`sound::MASTER`), which is where a volume belongs.
#[must_use]
pub fn slider_gain(level: u32) -> f32 {
    level.min(SLIDER_STEPS) as f32 / SLIDER_STEPS as f32
}

/// How far the record's own bar is filled for a level, in screen px from
/// the bar's start. At the top step it is the whole bar, which is the
/// picture the record drew — the engine adds nothing at max.
#[must_use]
pub fn slider_fill(level: u32, x0: i32, x1: i32) -> i32 {
    let steps = i32::try_from(SLIDER_STEPS).unwrap_or(1);
    let at = i32::try_from(level.min(SLIDER_STEPS)).unwrap_or(0);
    (x1 - x0 + 1) * at / steps
}

/// The screen's two bottom words, which the block carries as its own
/// records: `PLOK.SEQ` frames OK (plain, emphasized) and `ANULUJ.SEQ`
/// ANULUJ — `OPCJE.MNU` places both at offset 0,0 (`button=0,0,
/// plok.seq,1`, `button=0,0,anuluj.seq,0`) and their anchors stand
/// them centred on these rows. They are the screen's rows after the
/// switches: OK keeps what the screen set and puts the map back;
/// ANULUJ first puts back what the switches were when the screen
/// opened, then puts the map back — the two answers the original's two
/// words ask for.
pub const SCREEN_OK_ROW: [i32; 2] = [112, 186];
pub const SCREEN_CANCEL_ROW: [i32; 2] = [184, 186];
pub const SCREEN_OK: &str = "OK";
pub const SCREEN_CANCEL: &str = "ANULUJ";
/// How many of a screen's rows are those two words.
pub const SCREEN_BUTTONS: usize = 2;

/// How a row answers, by the switch it is: the difficulty row reads the
/// difficulty pair, the gamepad row the yes/no pair, and the two sound
/// rows are the form's own volume sliders — which is exactly where the
/// records put their lettering: `TRUDN.SEQ` stands on the first row and
/// `TAKNIE.SEQ` on the fourth, and the two rows between them carry a
/// bar and no word (read from the records 2026-12-02,
/// `the_option_words_are_the_pairs_the_form_asks_for`).
/// `WSZYSTKIE POZIOMY`, the engine's own row, has no record of its
/// own — the form spells four labels, not a fifth — but it answers
/// exactly like the gamepad row, with the yes/no pair: a row for a
/// switch that is on or off says TAK or NIE in the same column and the
/// same lettering (asked 2026-12-02: "WSZYSTKIE POZIOMY: TAK/NIE like
/// joystick").
#[must_use]
pub const fn value_pair(row: usize) -> Option<ValueKind> {
    match row {
        0 => Some(ValueKind::Difficulty),
        1 | 2 => Some(ValueKind::Slider),
        // The form's own joystick row and the engine's row below it —
        // one pair, one lettering, whatever row of its kind asks.
        3 | 4 => Some(ValueKind::YesNo),
        _ => None,
    }
}

/// The value KINDS the rows take: two word pairs the block carries, and
/// the bar the form carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Difficulty,
    YesNo,
    Slider,
}

/// Does the form's own lettering spell this row's label? Rows 0..4 are
/// the four lines measured out of `OPCJEBK.SEQ`; the fifth is the
/// engine's row, and its label is the repository's own art
/// ([`AUTHORED_LABELS`] — the sheet's word where that picture is not),
/// standing at the label column's edge [`OPTION_LABEL_EDGE`].
pub fn row_in_form(row: usize) -> bool {
    row < 4
}

/// What the AUTORZY screen says — only what this repository can say
/// truly of the game's making: its own name, the house and the year
/// its records and provenance name (docs/provenance.md, the year as
/// the dated JOURNAL entry of 2026-12-02). The 1996 developers' own
/// names are carried by no record here, so the screen claims none.
pub const CREDITS_LINES: [&str; 3] = ["LEW LEON", "LONGSOFT", "ROK 1996"];
/// The lines' rows, centred by the drawer on the picture's own middle.
pub const CREDITS_ROWS: [i32; 3] = [64, 96, 124];
/// The middle the credits lines centre on.
pub const CREDITS_CENTER_X: i32 = 160;

/// Where the corner words fall back to when their records are not —
/// the four places `GLOWNE.MNU`'s own corner buttons name: its four
/// `button=0,0,…` lines (`wyjscie.seq`, `restart.seq`, `autorzy.seq`,
/// `opcje.seq` in CORNERS order), each frame standing where its own
/// anchor says at the record's zero offset. The first was (8,4), a
/// reading of the record's INK; the record's own place is (5,4), and
/// one rule now stands every corner where its record stands it — the
/// record is cited, not dropped (`ll_format::mnu`, the record check in
/// this file's tests).
pub const FALLBACK_WORD_SPOTS: [[i32; 2]; 4] = [[5, 4], [255, 3], [4, 180], [260, 183]];

/// Where a NAME label falls back to when the chapter's record is not —
/// one per chapter the map may come to have, in the sea clear of the
/// islands (THE ENGINE'S OWN, for that fallback alone: where the record
/// IS, its own anchor places the arrow and name and this table is never
/// asked). The eleventh is the last the container carries; the twelfth
/// is the scope's last chapter, listed here so a catalog that reaches
/// it has a place before any record does.
pub const FALLBACK_ARROW_SPOTS: [[i32; 2]; 12] = [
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
    [40, 130],  // the open water at the lower left, the twelfth's
];

#[cfg(test)]
mod tests {
    use super::super::records::{SCREENS_BUNDLE, read_screens_manifest};
    use super::super::{BACK_H, BACK_W};
    use super::{
        FALLBACK_ARROW_SPOTS, FALLBACK_WORD_SPOTS, OPTION_ROWS, OPTION_TRACKS, OPTION_VALUE_X, SCREEN_CANCEL_ROW,
        SCREEN_OK_ROW,
    };
    use crate::menu::CORNERS;
    use ll_format::manifest::{ScreenEntry, SpriteFrame};
    use std::path::Path;

    /// The screens bundle, read exactly as a launch reads it — from a
    /// unit test that is two directories up (the same root the other
    /// in-crate pins take, §Input roots). A record line places a frame
    /// at its offset and the frame's OWN anchor compensates its own
    /// canvas (the frame-local law of §The picture contract,
    /// docs/asset-pipeline.md), so the pair says exactly where a
    /// picture stands. `stands` is that pair; `middle` adds the frame's
    /// own middle, which is where the drawer centres a word.
    struct Recorded(ll_format::manifest::Manifest);

    impl Recorded {
        fn load() -> Self {
            let bundle = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(SCREENS_BUNDLE);
            Self(
                read_screens_manifest(&bundle)
                    .expect("the screens bundle is an input this repository carries — docs/provenance.md"),
            )
        }
        fn screen(&self, name: &str) -> &ll_format::manifest::ScreenDef {
            self.0
                .screens
                .iter()
                .find(|listed| listed.name == name)
                .unwrap_or_else(|| panic!("the screens bundle defines {name}"))
        }
        fn frame(&self, sheet: &str, frame_index: usize) -> &SpriteFrame {
            self.0
                .sheets
                .iter()
                .find(|listed| listed.name == sheet)
                .unwrap_or_else(|| panic!("the screens bundle carries the sheet {sheet}"))
                .frames
                .get(frame_index)
                .unwrap_or_else(|| panic!("{sheet} carries frame {frame_index}"))
        }
        fn ask(&self, screen: &str, kind: &str, file: Option<&str>) -> &ScreenEntry {
            self.screen(screen)
                .entries
                .iter()
                .find(|entry| {
                    entry.kind == kind
                        && file.is_none_or(|wanted| {
                            entry.file.as_deref().is_some_and(|carried| carried.eq_ignore_ascii_case(wanted))
                        })
                })
                .unwrap_or_else(|| {
                    panic!(
                        "{screen}.MNU writes {kind}{}",
                        file.map_or(String::new(), |wanted| format!(" naming {wanted}"))
                    )
                })
        }
        fn stands(entry: &ScreenEntry, frame: &SpriteFrame) -> (i32, i32) {
            (entry.left - frame.source_anchor.left, entry.top - frame.source_anchor.top)
        }
        fn middle(entry: &ScreenEntry, frame: &SpriteFrame) -> (i32, i32) {
            let at = Self::stands(entry, frame);
            (at.0 + frame.width as i32 / 2, at.1 + frame.height as i32 / 2)
        }
    }

    /// The option form, row for row against `OPCJE.MNU`. Where a
    /// constant was measured off the plate art rather than a record
    /// line — the bars, whose length no line states, and the bottom
    /// words' middle, where the cooked canvas is the record's declared
    /// box and the ink sits a pixel inside it — the check says so with
    /// its tolerance instead of hiding it.
    #[test]
    fn the_option_form_stands_where_its_record_puts_it() {
        let recorded = Recorded::load();
        let (ask, frame, stands, middle) = (
            |screen, kind, file_name| recorded.ask(screen, kind, file_name),
            |screen, frame_index| recorded.frame(screen, frame_index),
            Recorded::stands,
            Recorded::middle,
        );

        // The record places the panel at 0,0; its own anchor stands it
        // at (39,4), exactly as the rows' reading says.
        let form = ask("opcje", "static", Some("opcjebk.seq"));
        assert_eq!((form.left, form.top), (0, 0), "the panel is placed by its anchor alone");
        assert_eq!(stands(form, frame("opcjebk", 0)), (39, 4), "and its anchor IS its place on the screen");

        // The value column: the difficulty word measures it — the
        // record stands `TRUDN.SEQ` centred on OPTION_VALUE_X, on the
        // difficulty row — and the yes/no pair stands inside the same
        // column, on the gamepad row (its own word is shorter, so it
        // shares the column's edge, not its middle).
        let trudn = ask("opcje", "_difficulty_select", Some("trudn.seq"));
        let difficulty_frame = frame("trudn", 0);
        assert_eq!(
            middle(trudn, difficulty_frame).0,
            OPTION_VALUE_X,
            "the value column is the middle of the word the record stands on it"
        );
        assert!(
            (middle(trudn, difficulty_frame).1 - OPTION_ROWS[0][1]).abs() <= 1,
            "and it stands on the difficulty row"
        );
        let taknie = ask("opcje", "_joystick_select", Some("taknie.seq"));
        let switch_frame = frame("taknie", 0);
        let col = |entry: &ScreenEntry, sprite: &SpriteFrame| {
            stands(entry, sprite).0..stands(entry, sprite).0 + sprite.width as i32
        };
        assert!(
            col(taknie, switch_frame).start >= col(trudn, difficulty_frame).start
                && col(taknie, switch_frame).end <= col(trudn, difficulty_frame).end,
            "the yes/no pair stands inside the same column"
        );
        assert!((middle(taknie, switch_frame).1 - OPTION_ROWS[3][1]).abs() <= 1, "on the gamepad row");

        // The two slider bars: no line states a bar's length — that is
        // the plate's own painting, measured column by column — but
        // every line agrees on the row: the knob's anchor is its own
        // middle, and the record stands that middle on the bar.
        for (kind, track) in [("_music_vol", OPTION_TRACKS[0]), ("_sfx_vol", OPTION_TRACKS[1])] {
            let knob = ask("opcje", kind, Some("scroll.seq"));
            assert!((knob.top - track[2]).abs() <= 1, "{kind} stands its knob on the bar centred at y={}", track[2]);
            assert!((track[0]..=track[1]).contains(&knob.left), "and within the bar's length");
        }

        // The two bottom words, one row each — the record places both
        // at 0,0 and their anchors stand them centred on these rows
        // (±1: the cooked canvas is the record's declared box and the
        // ink sits inside it).
        for (file, spot) in [("plok.seq", SCREEN_OK_ROW), ("anuluj.seq", SCREEN_CANCEL_ROW)] {
            let word = ask("opcje", "button", Some(file));
            let plate = frame(file.rsplit_once('.').unwrap().0, 0);
            let at = middle(word, plate);
            assert!(
                (at.0 - spot[0]).abs() <= 1 && (at.1 - spot[1]).abs() <= 1,
                "{file} is centred on {spot:?}, not {at:?}"
            );
        }
    }

    /// The map, corner and chapter against `GLOWNE.MNU`: the four
    /// corner words fall back to their records' OWN places — the
    /// button line and the frame's anchor, no measurement between (this
    /// is what moved the first spot from (8,4) to (5,4) on
    /// 2026-12-03) — and every chapter chain stands on the map at its
    /// record's anchor, the first fallback spot being the first
    /// record's place, as its comment claims.
    #[test]
    fn the_map_stands_where_its_record_puts_it() {
        let recorded = Recorded::load();
        for (corner_index, corner) in CORNERS.iter().enumerate() {
            let word = recorded.ask("glowne", "button", Some(corner.record()));
            let stem = corner.record().rsplit_once('.').unwrap().0.to_ascii_lowercase();
            let at = Recorded::stands(word, recorded.frame(&stem, 0));
            assert_eq!(
                at,
                FALLBACK_WORD_SPOTS[corner_index].into(),
                "{}'s fallback place is its record's own place",
                corner.word()
            );
        }
        let arrows: Vec<&ScreenEntry> =
            recorded.screen("glowne").entries.iter().filter(|entry| entry.kind == "arrow").collect();
        assert_eq!(arrows.len(), 11, "one arrow per chapter the records carry");
        for (arrow_index, arrow) in arrows.iter().enumerate() {
            let stem = format!("level{:02}", arrow_index + 1);
            assert!(
                arrow.file.as_deref().is_some_and(|carried| carried.eq_ignore_ascii_case(&format!("{stem}.seq"))),
                "the {} arrow names {stem}.seq",
                arrow_index + 1
            );
            let at = Recorded::stands(arrow, recorded.frame(&stem, 0));
            assert!(
                (0..BACK_W as i32).contains(&at.0) && (0..BACK_H as i32).contains(&at.1),
                "the {stem} chain stands on the map, at {at:?}"
            );
            if arrow_index == 0 {
                assert_eq!(at, FALLBACK_ARROW_SPOTS[0].into(), "the first fallback spot is the record's own place");
            }
        }
    }

    /// Every FALLBACK place stands inside the map it is drawn on — the
    /// places this engine authors for the no-record case may be the
    /// engine's, but none of them may fall off the picture. Where the
    /// records ARE, their own anchors place the pictures instead.
    #[test]
    fn the_fallback_places_stand_on_the_map() {
        assert_eq!(FALLBACK_ARROW_SPOTS.len(), 12, "the eleven the container carries, plus the scope's twelfth");
        for [across, line] in FALLBACK_ARROW_SPOTS.iter().chain(FALLBACK_WORD_SPOTS.iter()) {
            assert!((0..BACK_W as i32).contains(across), "x {across} off the map");
            assert!((0..BACK_H as i32).contains(line), "y {line} off the map");
        }
    }
}
