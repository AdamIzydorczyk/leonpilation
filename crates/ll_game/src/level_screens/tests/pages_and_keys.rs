//! The records' pages and keys: the help pages in the records'
//! own order, every key the shipped records named spoken by the
//! engine, which screens hide the system cursor, and the one
//! table answering every level screen.

use super::*;

/// The help board is the level's OWN: every bundle answers for its
/// own pages — zaria-01 two, junction three (the records say so,
/// and junction's `background=junction.pcx` names its own
/// background LAYER, read as the whole plane), ena2 one. The page
/// each `next`/`prev` button jumps to is the number the record
/// writes as its arg, wrap included.
#[test]
fn the_help_pages_are_the_levels_own_in_the_records_own_order() {
    let manifest = bundle("zaria-01");
    let pages = screens_of(&manifest, ScreenKind::Help).expect("zaria-01 carries POMOC1/2.MNU");
    assert_eq!(
        pages.iter().map(|page| page.name.as_str()).collect::<Vec<_>>(),
        ["pomoc1", "pomoc2"],
        "the records' own page numbers order the pages"
    );
    assert_eq!(
        (pages[0].next, pages[0].prev),
        (Some(1), Some(1)),
        "p1: next→pomoc2, prev→pomoc2 — the record's own numbers"
    );
    assert_eq!((pages[1].next, pages[1].prev), (Some(0), Some(0)));
    let back = picture(&pages[0], "back");
    assert_eq!(back.frames.len(), 1, "one board background");
    assert_eq!(back.frames[0].2, 320, "the authored canvas it covers");

    let junction = bundle("junction");
    let pages = screens_of(&junction, ScreenKind::Help).expect("junction carries three help pages");
    assert_eq!(pages.len(), 3);
    assert_eq!((pages[0].next, pages[0].prev), (Some(1), Some(2)), "the wrap is written in the records, page by page");
    assert_eq!((pages[2].next, pages[2].prev), (Some(0), Some(1)));
    assert_eq!(picture(&pages[0], "junction").frames[0].2, 320, "its own background LAYER stands behind it");

    let ena02 = bundle("ena2");
    let pages = screens_of(&ena02, ScreenKind::Help).expect("ena2 carries one help page");
    assert_eq!(pages.len(), 1, "a block that defines one page shows one page");
    assert_eq!((pages[0].next, pages[0].prev), (None, None), "and its record names no turning");
}

/// The engine speaks every key the shipped records name — code 0
/// (the wildcard) or one `record_key` bridges. A record keying a
/// word the engine does not speak is said out loud by `compose`
/// for a bundle from another tree; for these bundles it never is.
#[test]
fn the_engine_speaks_every_key_the_shipped_records_name() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("assets_cooked");
    let mut seen = 0;
    for entry in std::fs::read_dir(&root).expect("the staged bundles are here") {
        let dir = entry.expect("a bundle entry").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let Ok(manifest) = ron::from_str::<Manifest>(&text) else { continue };
        for screen in &manifest.screens {
            for entry in screen.entries.iter().filter(|entry| entry.kind == "key") {
                seen += 1;
                assert!(
                    entry.left == 0 || record_key(entry.left).is_some(),
                    "{} keys {}, no word for it",
                    screen.name,
                    entry.left
                );
            }
        }
    }
    assert!(seen >= 66, "every block's screens carry their keys — saw {seen}");
}

/// Two pointers never stand at once, and which screens say so is
/// the records' own: every shipped ask and help page names a
/// `cursor=` — the system cursor must stand aside there — and no
/// shipped pause plate does, so the system's stays over the
/// plate. Read per page, per staged bundle (asked 2026-12-03:
/// "system and game cursor are visible in same time").
#[test]
fn the_records_say_which_screens_hide_the_system_cursor() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join("assets_cooked");
    let mut seen = [0; 3];
    for entry in std::fs::read_dir(&root).expect("the staged bundles are here") {
        let dir = entry.expect("a bundle entry").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let Ok(manifest) = ron::from_str::<Manifest>(&text) else { continue };
        for (kind_index, kind) in [ScreenKind::QuitAsk, ScreenKind::Help, ScreenKind::Pause].iter().enumerate() {
            let Some(pages) = screens_of(&manifest, *kind) else { continue };
            seen[kind_index] += pages.len();
            let drawn = !matches!(kind, ScreenKind::Pause);
            for page in 0..pages.len() {
                let show = ScreenShow {
                    kind: *kind,
                    pages: pages.clone(),
                    page,
                    clock: 0.0,
                    grab: None,
                    hover: None,
                    art: BTreeMap::new(),
                };
                assert_eq!(
                    hides_system_cursor(&show),
                    drawn,
                    "{}/{} page {page}: the record {} a cursor= line",
                    dir.file_name().unwrap().to_string_lossy(),
                    kind.what(),
                    if drawn { "names" } else { "names no" }
                );
            }
        }
    }
    assert!(seen.iter().all(|seen| *seen >= 12), "every staged block carries all three screens — saw {seen:?}");
}

/// One table, every screen's law. A press only (releases never
/// answer), F11 never the screen's, the records' letters for the
/// ask, the walk and confirm of the interactive ask (asked
/// 2026-12-03), and one wildcard for the pause — the same any-key
/// exit a deflation's own record names.
#[test]
fn one_table_answers_every_level_screen() {
    use KeyAction as K;
    use KeyCode as C;
    let table: Vec<(ScreenKind, Option<K>, Option<C>, ScreenAsk)> = vec![
        (ScreenKind::Pause, None, Some(C::KeyM), ScreenAsk::Resume),
        (ScreenKind::Pause, Some(K::MoveRight), None, ScreenAsk::Resume),
        (ScreenKind::Pause, Some(K::ToggleFullscreen), None, ScreenAsk::Nothing),
        (ScreenKind::QuitAsk, None, Some(C::KeyT), ScreenAsk::Yes),
        (ScreenKind::QuitAsk, None, Some(C::KeyN), ScreenAsk::No),
        (ScreenKind::QuitAsk, Some(K::Quit), Some(C::Escape), ScreenAsk::No),
        (ScreenKind::QuitAsk, None, Some(C::Enter), ScreenAsk::Confirm),
        (ScreenKind::QuitAsk, Some(K::Jump), Some(C::Space), ScreenAsk::Confirm),
        (ScreenKind::QuitAsk, Some(K::MoveRight), Some(C::ArrowRight), ScreenAsk::GrabRight),
        (ScreenKind::QuitAsk, Some(K::MoveLeft), Some(C::ArrowLeft), ScreenAsk::GrabLeft),
        (ScreenKind::QuitAsk, Some(K::ZoomIn), None, ScreenAsk::Nothing),
        (ScreenKind::Help, Some(K::Quit), Some(C::Escape), ScreenAsk::No),
        (ScreenKind::Help, Some(K::Help), Some(C::F1), ScreenAsk::No),
        (ScreenKind::Help, Some(K::MoveLeft), None, ScreenAsk::Prev),
        (ScreenKind::Help, Some(K::MoveRight), None, ScreenAsk::Next),
        (ScreenKind::Help, None, Some(C::ArrowLeft), ScreenAsk::Prev),
        (ScreenKind::Help, None, Some(C::ArrowRight), ScreenAsk::Next),
        // The confirm word turns the page, as the reference
        // build's selector reads its pages.
        (ScreenKind::Help, Some(K::Jump), None, ScreenAsk::Next),
        (ScreenKind::Help, None, Some(C::Enter), ScreenAsk::Next),
        (ScreenKind::Help, Some(K::ToggleFullscreen), None, ScreenAsk::Nothing),
    ];
    for (kind, action, code, asked) in table {
        assert_eq!(asked_by(kind, action, code), asked, "{kind:?}: {action:?}/{code:?}");
    }
}
