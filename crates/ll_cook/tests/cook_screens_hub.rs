#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The level's screens and the hub: the hub cooking with no
//! belt and no sounds, every picture the level's screens name,
//! the screens riding its manifest, and the art inside a frame's
//! own canvas carried. A subject group of the end-to-end cook
//! (the split `cook_e2e.rs`'s size asked for, 2026-12-16,
//! docs/JOURNAL.md); the inputs' rule and the cook harness are
//! `common`'s.

mod common;

use common::carried;
use common::cook_runs::{cooked, zaria};

/// `JUNCTION` — the hub between levels, which is not a level — is the
/// record that writes `belka=none` and `sample=none`: the authored word
/// for "this level draws no belt" and "this level has no sounds", the
/// `animacje=`/`zwierzaki=` cells. Reading either as a record name had
/// the cook say a not-found warn about a thing the record says the hub
/// does not have — "none: belt not found in either ETAPY tree", and,
/// until 2026-12-03, "sample list none not found for JUNCTION". The
/// hub's records are carried here, so this pin needs no disc.
#[test]
fn the_hub_writes_no_belt_no_sounds_and_cooks_without_them() {
    let Some((manifest, _dir)) = cooked("JUNCTION") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(manifest.hud.is_empty(), "a level that says it has no belt gets no belt");
    assert!(manifest.sounds.is_empty(), "a level that says it has no sounds gets none");
    assert_eq!(manifest.level.name, "JUNCTION", "and the hub cooks under its own authored name");
}

/// Every level block also carries the game's interface *screens* — not
/// pictures: `.MNU` records, which say what a screen shows and which key
/// answers it (`PAUZA.MNU` is `anime=0,0,pauza.seq,2`; `DOMENU.MNU` is a
/// `powrot.seq` plate with `tak`/`nie` buttons on `T`/`N`/Esc; `POMOC1…3`
/// are the level's own help pages, naming the `POMOC##` words, the
/// `ANIM0x` frames and the `NEXT`/`PREV` arrows). Nothing here reads the
/// screen yet — `ll_game`'s menu layout was measured from the pictures
/// instead (docs/provenance.md §The game's own screens) — but the picture
/// half of that debt is exact and belongs pinned: a level's bundle carries
/// every picture its own screens name, whoever named it. Measured the same
/// way over all thirteen blocks on 2026-12-03: every one of them holds;
/// the pin stands for the shipped level.
#[test]
fn the_level_carries_every_picture_its_own_screens_name() {
    let Some((manifest, _)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let bytes = std::fs::read(carried("data/original/hd/ETAPY")).expect("the HD twin is carried here");
    let hd = ll_format::llrs::Container::parse(&bytes).expect("the HD twin parses");
    let block = hd.find("ZARIA.01").and_then(|slot| hd.block(slot).ok()).expect("the level's block");
    let screens: Vec<String> = block
        .iter()
        .filter(|listed| {
            listed.id != 2
                && listed.name.as_deref().is_some_and(|record_name| record_name.to_ascii_lowercase().ends_with(".mnu"))
        })
        .map(|listed| String::from_utf8_lossy(hd.payload(listed).expect("the record's bytes")).into_owned())
        .collect();
    assert!(!screens.is_empty(), "the level's own block carries its interface screens");
    let has: std::collections::BTreeSet<&str> = manifest
        .screens_art
        .iter()
        .map(|sheet| sheet.name.as_str())
        .chain(manifest.unclaimed.iter().map(|sheet| sheet.name.as_str()))
        .chain(manifest.sheets.iter().map(|sheet| sheet.name.as_str()))
        .chain(manifest.layers.iter().map(|layer| layer.name.as_str()))
        .collect();
    let mut asked = 0;
    for screen in &screens {
        for line in screen.lines() {
            let Some(fields) = line.split_once('=').map(|(_, value)| value) else { continue };
            for field in fields.split(',') {
                let field = field.trim().to_ascii_lowercase();
                let Some(stem) = ["pcx", "pcm", "seq"]
                    .iter()
                    .find(|ext| field.ends_with(&format!(".{ext}")))
                    .and_then(|_| field.rsplit_once('.'))
                    .map(|(stem, _)| stem)
                else {
                    continue;
                };
                asked += 1;
                assert!(has.contains(stem), "the screen {line:?} names {stem}; the bundle carries it");
                assert!(
                    manifest.unclaimed.iter().all(|sheet| sheet.name != stem),
                    "the screen {line:?} CLAIMS {stem} — the cook sorts it into screens/, not unclaimed/"
                );
            }
        }
    }
    assert!(asked >= 20, "the screens ask for their art by name ({asked} asks seen)");
}

/// And the record half of the same debt: the `.MNU` screens ride the
/// bundle's manifest line for line, in the container's own order
/// (`screens_def::bake`, `ll_format::mnu`). ZARIA.01's block writes four —
/// two help pages, the pause plate, the back-to-menu ask — and the pause
/// plate is worth pinning whole: its `anime` names `pauza.seq` at a pace
/// of 2 and `key=0,1` is the engine's own "any key continues" answer.
/// Nothing reads the section yet (step 4 of the roadmap does); carrying
/// it is what the cook does with everything the records hold.
#[test]
fn the_screens_the_level_defines_ride_its_manifest() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let names: Vec<&str> = manifest.screens.iter().map(|sheet| sheet.name.as_str()).collect();
    assert_eq!(names, ["pomoc1", "pomoc2", "pauza", "domenu"], "the block's own four screens, in its own order");
    let pauza = manifest.screens.iter().find(|sheet| sheet.name == "pauza").expect("the pause plate is one of them");
    use ll_cook::manifest::ScreenEntry;
    assert_eq!(
        pauza.entries,
        [
            ScreenEntry {
                kind: "anime".into(),
                value: None,
                left: 0,
                top: 0,
                file: Some("pauza.seq".into()),
                arg: Some(2)
            },
            ScreenEntry { kind: "key".into(), value: None, left: 0, top: 1, file: None, arg: None },
        ],
        "the pause plate, exactly as PAUZA.MNU writes it"
    );
    let ask =
        manifest.screens.iter().find(|sheet| sheet.name == "domenu").expect("the back-to-menu ask is one of them");
    let plate = ask.entries.iter().find(|cause| cause.kind == "static").expect("a plate stands behind the ask");
    assert_eq!(plate.file.as_deref(), Some("powrot.seq"), "and it is the record's own plate");
}

/// THE BAKE SAYS WHERE THE ART IS INSIDE THE CANVAS IT WAS GIVEN. A
/// `.SEQ` element declares a canvas and draws on part of it, and the
/// two are not the same thing: RAN.01's flock carries the same red bird
/// two ways — `gptak_ra_uj01` baked cell-by-cell around the creature,
/// `gptak_ra_nowy01` baked as 25 full 200×151 element canvases with a
/// 45×30 bird painted inside each — and nothing in the manifest said so.
/// The game stands its actors on the picture it is told is there, so it
/// gave the second member a body four times the size of the bird and
/// hung that bird off the body: the break the user pointed at
/// ("animation of red bird is broken ([gptak_ra_nowy01.png] probably
/// that", 2026-12-10). The mask exists only in the bake, so the bake is
/// the one place this can be written down (`FrameInk`; the law the game
/// reads it under: `docs/engine-conventions.md`, "A body is its ink, not
/// its canvas"). The PNG this test's sheet is drawn into is byte-for-byte
/// what it was: the ink is a reading, never a re-crop.
#[test]
fn the_bake_carries_the_art_inside_a_frame_s_canvas() {
    let Some((manifest, _)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let sheet = |name: &str| {
        manifest
            .sheets
            .iter()
            .find(|listed| listed.name == name)
            .unwrap_or_else(|| panic!("{name} is baked"))
            .frames
            .clone()
    };
    let canvas = sheet("gptak_ra_nowy01");
    let rest = canvas.get(3).expect("the flight state's rest frame");
    assert_eq!((rest.width, rest.height), (200, 151), "the element's whole canvas");
    let ink = rest.ink.expect("the bake walked its own pixels");
    assert_eq!(
        (ink.left, ink.top, ink.width, ink.height),
        (144, 48, 45, 30),
        "and the bird it paints, where the artist put it"
    );
    assert!(
        canvas.iter().all(|frame| frame.ink.is_some()),
        "every frame that paints answers its ink — a per-frame reading, not a per-sheet guess"
    );

    // A frame baked around its creature answers its own cell, to the
    // pixel: nothing about the animals this game has always stood on
    // their art moves.
    let tight = sheet("gptak_ra_uj01");
    for frame in tight.iter().take(6) {
        let ink = frame.ink.expect("a frame that paints answers its ink");
        assert!(
            ink.left <= 1
                && ink.top <= 1
                && ink.width.abs_diff(frame.width) <= 2
                && ink.height.abs_diff(frame.height) <= 2,
            "{}×{} painted {}×{} at ({},{})",
            frame.width,
            frame.height,
            ink.width,
            ink.height,
            ink.left,
            ink.top
        );
    }

    // A frame that declares a canvas and paints NOTHING keeps no ink: its
    // geometry is real and nothing may claim a smaller one — the same
    // reading the bake already refuses for the ropes of ENA2 and the light
    // holders of KADMAR2. RAN.01 carries such frames in its own art: the
    // plume's first frame and its lightning's.
    for name in ["dngani_niet1", "pior_ran_piorun1"] {
        let frames = sheet(name);
        let blank = frames.iter().filter(|frame| frame.width > 0 && frame.height > 0 && frame.ink.is_none()).count();
        assert!(blank >= 1, "{name} paints nothing on at least one of its frames and says so");
    }
}
