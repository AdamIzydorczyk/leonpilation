use super::*;

use std::collections::BTreeMap;

use ll_format::des;

use crate::manifest::{self, Blockade, ObjectAnim, ObjectPhysics, PointI32, SizeU32};

use super::belt::*;
use super::entities::*;
use super::geometry::*;
use super::sheets::*;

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
/// `cook_media::every_module_the_sound_archive_carries_has_a_role`.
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
    let zaria =
        power_up(&props(&[("sample", "19"), ("effects", "CCA"), ("count", "1")])).expect("the box says what it gives");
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
    let plain =
        vec![vec!["ATC_ON".into()], vec!["WAIT K_GEN1".into()], vec!["GOTO_REL 2".into()], vec!["I -320,-250".into()]];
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
/// geometry — is `cook_belt::every_belt_draws_the_one_digit_font`, and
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
    let (_, record, from) = belt_art("ikoko", 285, &cd, &hd, "RAN.01").expect("five blocks carry the one IKOKO.SEQ");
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
    let des = des::LevelDes::parse("back_rect=0,0,28800,400\nlew_rect=0,0;28800,400\n").expect("a stated rect parses");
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
