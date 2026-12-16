#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The state rows a bundle carries: every state that makes a
//! says which row and when, a row naming another sheet's art,
//! and the animation cell that declares no shape read as the art
//! hole it is. A subject group of the end-to-end cook (the split
//! `cook_e2e.rs`'s size asked for, 2026-12-16, docs/JOURNAL.md);
//! the inputs' rule and the cook harness are `common`'s.

mod common;

use common::cook_runs::{cooked, zaria};

/// What the level says its sounds are FOR. A script state's header names
/// a row of the list with `sample=`, and one of its rows writes `smpauto`
/// to say when to ask — the same word the placement property the crown
/// and the boxes already use (PR-432 read the verb, PR-551 the property;
/// both reach the same routine). This is the only way most of the level's
/// rows are pointed at: `nosor.wav` does not follow from `NOSOROG`'s
/// name, and the louse is answered by `liszka.wav`, a lizard. Seven of
/// this level's 27 rows could not be heard at all before it was carried.
#[test]
fn every_state_that_makes_a_says_which_row_and_when() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let lion = |state: &str| -> Option<(u32, Vec<usize>)> {
        manifest.animations.iter().find(|anim| anim.state == state).and_then(|anim| anim.sound.clone())
    };
    for (state, row, asks) in [
        // The lion's own verbs: the machete twice because the state
        // swings twice, the pickaxe once at a row its own loop reaches
        // twice, the stone he lifts and the coconut he throws.
        ("A_FIGHT", 0u32, vec![7, 13]),
        ("A_KILOF", 8, vec![5, 17]),
        ("A_KAMIEN", 24, vec![4]),
        ("A_RZUT", 7, vec![4]),
        ("A_JUMP", 1, vec![1]),
        ("A_DOSTAL", 12, vec![0]),
        ("A_WYJSCIE", 25, vec![11]),
        // …and the rest he takes out of his bag: `metal.wav`, asked from
        // the second row of the state where he has the headphones on.
        ("A_BORRING", 2, vec![1]),
    ] {
        assert_eq!(lion(state), Some((row, asks)), "{state} names row {row}");
    }
    assert_eq!(lion("A_PRE_JUMP"), Some((1, vec![])), "the crouch names the jump's own sound and writes no row for it");

    let placed = |kind: &str, state: &str| -> Option<(u32, Vec<usize>)> {
        manifest
            .objects
            .iter()
            .find(|object| object.kind == kind)
            .and_then(|object| object.anims.iter().find(|anim| anim.state == state))
            .and_then(|anim| anim.sound.clone())
    };
    for (kind, state, row, asks) in [
        // The louse: its bite, and the SAME row for being hit and for
        // dying — that is what its record writes, not an engine shortcut.
        ("LICHA", "A_ATAK", 20, vec![3]),
        ("LICHA", "A_DOSTAL", 13, vec![1]),
        ("LICHA", "A_DEAD", 13, vec![1]),
        // The rhino bellows from the first row it is hit on, and answers
        // its death four rows in.
        ("NOSOROG", "A_DOSTAL", 11, vec![0]),
        ("NOSOROG", "A_DEAD", 23, vec![4]),
        // The vulture's pain, one row into being hit; its egg goes out
        // with its own row, four rows into the attack it arms itself.
        ("SEP", "A_DOSTAL", 5, vec![1]),
        ("SEP", "A_ATAK", 21, vec![4]),
        // The spider's death hiss is asked from its first row; the ladder
        // is the ratchet of itself going down, second row of its drop.
        ("PAJAK", "A_DEAD", 16, vec![0]),
        ("DRABINKA", "A_DROP", 6, vec![1]),
        // The water names its own fall, and so does the catapult.
        ("SPLYW", "A_RUN", 26, vec![0]),
        ("KATAPULT", "A_RUN", 3, vec![6]),
    ] {
        assert_eq!(placed(kind, state), Some((row, asks)), "{kind}'s {state} asks for row {row}");
    }
    let sep = manifest.objects.iter().find(|object| object.kind == "SEP").expect("the level places a vulture");
    assert!(
        sep.anims
            .iter()
            .filter(|anim| anim.sound.is_some())
            .all(|anim| anim.state == "A_ATAK" || anim.state == "A_DOSTAL"),
        "and the vulture names nothing else: no `sepde`, so it dies silent"
    );
    // The fruit is the one row of this level's list that NO state and no
    // placement points at — where it is heard is this engine's reading.
    let named: std::collections::BTreeSet<u32> = manifest
        .objects
        .iter()
        .flat_map(|object| {
            object.sound.into_iter().chain(
                object
                    .anims
                    .iter()
                    .filter_map(|anim| anim.sound.as_ref().map(|(sample, _)| *sample))
                    .collect::<Vec<_>>(),
            )
        })
        .chain(manifest.animations.iter().filter_map(|anim| anim.sound.as_ref().map(|(sample, _)| *sample)))
        .collect();
    assert!(!named.contains(&9), "nothing in the level points at `kokos`");
}

/// A ROW can name a DIFFERENT sheet than the state: `s <stem> <frame>,
/// <dur>`. Two of ZARIA.01's 33 scripts write one and both are the lion's,
/// both of them things no single sheet can show — `[A_TO_BOR]` sits down on
/// `seq=idle` and takes up his radio over its last five rows on `borring`,
/// `[A_FALL_DOWN]` starts on his standing art before the falling art. The
/// frame number in such a line counts frames of the sheet it NAMES: here
/// both ranges happen to fit inside both sheets, so what was wrong was not
/// a dropped row but an undrawable one — `borring`'s fifth frame asked of
/// `idle`, which has nine.
#[test]
fn a_row_can_name_another_sheet_s_art() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let state = |name: &str| {
        manifest.animations.iter().find(|anim| anim.state == name).unwrap_or_else(|| panic!("{name} timeline"))
    };
    let mut written: Vec<&str> =
        manifest.animations.iter().filter(|anim| !anim.art.is_empty()).map(|anim| anim.state.as_str()).collect();
    written.sort_unstable();
    assert_eq!(written, ["A_FALL_DOWN", "A_TO_BOR"], "these two states and no others");

    let sit = state("A_TO_BOR");
    assert_eq!(sit.sheet, "idle", "he sits down on his standing art");
    // Rows 0…5 are six plain rows of `idle` (frames 7 down to 2: getting
    // down); then five rows that each name `borring` — the same rows that
    // walk VOL_MUSIC from 170 to 40 as he settles and puts the headphones
    // on. Their frames 1…5 are 0-based 0…4 here, and that is a legal index
    // into `idle` too, which is exactly how the level went on drawing the
    // wrong sheet for them.
    assert_eq!(
        sit.art,
        (6..=10).map(|row| (row, "borring".to_string())).collect::<Vec<_>>(),
        "the radio is taken up over the last five rows"
    );
    let borring = manifest.sheets.iter().find(|sheet| sheet.name == "borring").expect("the radio art");
    assert_eq!(
        sit.timeline[6..],
        [(0, 400), (1, 400), (2, 400), (3, 400), (4, 400)],
        "and those rows are `borring` frames 1…5, not idle's"
    );
    assert!(
        sit.art.iter().all(|(row, _)| *row < sit.timeline.len())
            && sit.timeline[6..].iter().all(|(frame, _)| *frame < borring.frames.len()),
        "every switched row and every switched frame stays inside its own art"
    );
    // And what each row actually DRAWS — the reason the word is carried.
    // This is the state the game sits him down with (`A_TO_BOR`), so the
    // reading of a row is not a detail: the first six rows are his standing
    // art, and the last five are the radio, each from the sheet its own
    // line names.
    let drawn = |anim: &ll_cook::manifest::StateTimeline| -> Vec<(String, usize)> {
        (0..anim.timeline.len())
            .map(|row| anim.row_art(row).unwrap_or_else(|| panic!("{} row {row} is the state's own art", anim.state)))
            .map(|(sheet, frame)| (sheet.to_string(), frame))
            .collect()
    };
    assert_eq!(
        drawn(sit),
        (0..sit.timeline.len())
            .map(|row| (if row < 6 { "idle" } else { "borring" }.to_string(), sit.timeline[row].0))
            .collect::<Vec<_>>(),
        "the rows before the switch draw `seq=idle` and the rows that name \
         another sheet draw that one, at the frame each row writes"
    );

    let fall = state("A_FALL_DOWN");
    assert_eq!(
        fall.art,
        vec![(0, "idle".to_string())],
        "the fall OPENS on his standing art (`s idle 1,300,GEN K_GEN1`) and its \
         own rows are `fall_dn` again — which is why the line is read as its \
         row'sheet, not as 'from here on, always'"
    );
    assert_eq!(
        drawn(fall),
        vec![("idle".to_string(), 0), ("fall_dn".to_string(), 6), ("fall_dn".to_string(), 7),],
        "and `row_art` keeps that scope: one row of standing art, then the \
         sheet the state'sheet own `seq=` names — the art the state exists to draw"
    );
    assert_eq!(sit.row_art(sit.timeline.len()), None, "past the last row is not this state's art at all");

    for anim in manifest.animations.iter().filter(|anim| !anim.art.is_empty()) {
        for (row, other_art) in &anim.art {
            assert_ne!(*other_art, anim.sheet, "{} row {row} names other art", anim.state);
            assert!(
                manifest.sheets.iter().any(|sheet| sheet.name == *other_art),
                "{} row {row} names `{other_art}`, which this level does not carry",
                anim.state
            );
        }
    }
}

/// A state's art is not always one sheet. A row written `s <stem> <frame>,
/// <dur>` names the art for ITS OWN row, and the frame number in it counts
/// frames of THAT sheet, not of the one the state opened with. ZARIA.01
/// writes these in exactly two states of its lion, and both are things he
/// does that a single sheet cannot show: `[A_TO_BOR]` sits down on `idle`
/// and takes the radio up over its last five rows on `borring`, and
/// `[A_FALL_DOWN]` leaves the ground in his standing pose before the
/// falling art begins. No object script of this level writes one.
#[test]
fn a_row_can_name_another_sheets_art() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let mut with_art: Vec<&str> =
        manifest.animations.iter().filter(|anim| !anim.art.is_empty()).map(|anim| anim.state.as_str()).collect();
    with_art.sort_unstable();
    assert_eq!(with_art, ["A_FALL_DOWN", "A_TO_BOR"], "the level switches art in these two states and nowhere else");

    let sit = manifest.animations.iter().find(|anim| anim.state == "A_TO_BOR").expect("A_TO_BOR timeline");
    assert_eq!(sit.sheet, "idle", "he sits down on his standing art");
    // Rows 0..5 are plain rows of `idle` (frames 6 down to 1: the sit
    // down); the last five rows each write `s borring 1,400` …
    // `s borring 5,400` — the same five rows that walk VOL_MUSIC from
    // 170 down to 40 as he settles and puts the headphones on.
    assert_eq!(sit.art, (6..=10).map(|row| (row, "borring".to_string())).collect::<Vec<_>>());
    assert!(sit.art.iter().all(|(row, _)| *row < sit.timeline.len()), "and they stay inside the state's own rows");

    let fall = manifest.animations.iter().find(|anim| anim.state == "A_FALL_DOWN").expect("A_FALL_DOWN timeline");
    assert_eq!(
        fall.art,
        vec![(0, "idle".to_string())],
        "the first row of the fall is his standing art (`s idle 1,300,GEN K_GEN1`), \
         and the rows after it are `fall_dn` again"
    );

    // The sheet a switch names is a real sheet of this level, and it is
    // NOT the one the state opened with — which is the whole point.
    for anim in manifest.animations.iter().filter(|anim| !anim.art.is_empty()) {
        for (row, other_art) in &anim.art {
            assert_ne!(*other_art, anim.sheet, "{} row {row} names other art", anim.state);
            assert!(
                manifest.sheets.iter().any(|sheet| sheet.name == *other_art),
                "{} row {row} names `{other_art}`, which this level does not carry",
                anim.state
            );
        }
    }
}

/// The CD also carries animation cells that declare no shape at all: the
/// `ANIBACK` cells named by the `dymy.des`/`wulkany.des` lists of
/// SADES.06 and RAN.01 are `EDGE####.SEQ` elements with zero shape
/// rows. Such a cell has no canvas to bake, so it is an art hole and the
/// state naming it is passed over the way every other art hole is — it
/// is NOT a reason to stop cooking, which is what it was until
/// 2026-12-03: the foot-line search of a zero-height frame subtracted
/// and panicked. What every sheet that DOES reach the manifest owes is
/// pinned here too: it decodes, at the size the manifest states.
#[test]
fn an_animation_cell_that_declares_no_shape_is_an_art_hole() {
    let Some((manifest, dir)) = cooked("SADES.06") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(!manifest.sheets.is_empty(), "SADES.06 has real art to bake");
    assert!(
        manifest.sheets.iter().all(|sheet| sheet.size.width > 0 && sheet.size.height > 0 && !sheet.frames.is_empty()),
        "no canvas of no shape reaches a manifest"
    );
    for sheet in &manifest.sheets {
        let img = image::open(dir.join(&sheet.png))
            .unwrap_or_else(|cause| panic!("{}: the sheet the manifest names decodes: {cause}", sheet.name));
        assert_eq!(
            (img.width(), img.height()),
            (sheet.size.width, sheet.size.height),
            "{}: the size the manifest states is the picture's size",
            sheet.name
        );
    }
}
