//! The game's own screens cooked from the containers that hold them: the
//! `ANIMACJE`/`MENU` map art, the `ETAPY`/`CHEATS` portraits, the two
//! tunes no level names, and the launch's and credits' films. Nothing here
//! is a level, so nothing here has a descriptor — which is why the ask is
//! its own (`ll_cook::screens`). Where the inputs come from is `common`'s
//! one rule (§Input roots in docs/testing-and-harness.md), and the suite
//! skips, with the reason, only when the CD's containers cannot be read
//! from either place.

mod common;

use common::{carried, data_root, reference_root};
use ll_cook::manifest::{FILM_BOOT, FILM_CREDITS};

#[test]
// One bundle, one test: the scenario is the assertion — what the game's
// own screens carry, in the order a launch walks them.
fn the_screens_bundle_carries_what_belongs_to_no_level() {
    let Some(data) = data_root() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let out = std::env::temp_dir().join("leo-cook-test-screens");
    let _ = std::fs::remove_dir_all(&out);
    let bundle = out.join("screens");

    // The repository's own label for the options screen rides the bundle
    // now (it is not the cook's output — the cook lists it and leaves it),
    // so the test puts it where a real bundle has it before cooking.
    let authored_dir = bundle.join("authored");
    std::fs::create_dir_all(&authored_dir).expect("the authored directory is made");
    let authored_src = carried("assets_cooked/screens/authored/wszystkie-poziomy.png");
    std::fs::copy(&authored_src, authored_dir.join("wszystkie-poziomy.png")).expect("the authored label is carried in");

    let summary = ll_cook::screens::run(&ll_cook::screens::ScreensOptions {
        data: &data,
        originals: &carried("data/original"),
        reference: &reference_root(),
        out: &out,
    })
    .expect("the screens cook runs");

    // The map's art, the credits' portraits, the two tunes, the four
    // films, the one authored label. Counted, because a bundle that
    // silently carries less is a bundle that lost something.
    assert!(summary.sheets >= 40, "the MENU block's 39 records plus the CHEATS portraits: {}", summary.sheets);
    assert_eq!(summary.tunes, 2, "the map's tune and the loser screen's, which no level names");
    assert_eq!(summary.films, 4, "the launch's three screens and the credits film");
    assert_eq!(summary.authored, 1, "the one label this repository authored");
    assert_eq!(summary.screens, 13, "the six screens the MENU block defines and the seven portraits' screens");

    let text = std::fs::read_to_string(bundle.join("manifest.ron")).expect("the manifest is written");
    let m: ll_cook::manifest::Manifest = ron::from_str(&text).expect("the manifest reads back");
    assert_eq!(m.level.name, ll_cook::screens::SCREENS, "the bundle names itself, not a level");
    assert!(m.objects.is_empty() && m.ground.polylines.is_empty(), "no level stands in it");

    let names: std::collections::BTreeSet<&str> = m.sheets.iter().map(|s| s.name.as_str()).collect();
    for asked in [
        "back", "wyjscie", "restgry", "autorzy", "opcje", "level01", "level11", "options", "opcjebk", "mouse", "tomek",
        "doc", "balti",
    ] {
        assert!(names.contains(asked), "the screens carry {asked}");
    }
    for sheet in &m.sheets {
        let img = image::open(bundle.join(&sheet.png))
            .unwrap_or_else(|e| panic!("{}: the sheet the manifest names decodes: {e}", sheet.name));
        assert_eq!(
            (img.width(), img.height()),
            (sheet.size.width, sheet.size.height),
            "{}: the size the manifest states is the picture's size",
            sheet.name
        );
    }

    let tunes: Vec<&str> = m.tunes.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(tunes, ["mapka", "looser"], "the two tunes the SOUND archive holds for the screens");
    for tune in &m.tunes {
        assert!(bundle.join(&tune.file).is_file(), "{} rides the bundle", tune.file);
    }

    let films: Vec<(&str, &str)> = m.films.iter().map(|f| (f.name.as_str(), f.role.as_str())).collect();
    assert_eq!(
        films,
        [("logo", FILM_BOOT), ("prawa", FILM_BOOT), ("intro_p", FILM_BOOT), ("autorzy", FILM_CREDITS)],
        "the launch walks its screens in the user's order and the original's, then the credits"
    );
    for film in &m.films {
        assert!(bundle.join(&film.file).is_file(), "{} rides the bundle verbatim", film.file);
    }

    assert_eq!(m.authored.len(), 1);
    let authored = &m.authored[0];
    assert_eq!(authored.name, "wszystkie-poziomy", "the row no record spells has the repository's own label");
    let bytes = std::fs::read(bundle.join(&authored.file)).expect("the authored label is in the bundle");
    assert_eq!(authored.sha256, ll_cook::sha256::hex(&bytes), "the hash the manifest states is the file's");
    assert_eq!(
        bytes,
        std::fs::read(&authored_src).expect("the repository's own copy"),
        "the cook lists what this repository authored and leaves the bytes alone"
    );
}

/// The same bundle twice, byte for byte — the determinism law holds for a
/// bundle with no level and no descriptor in it.
#[test]
fn cooking_the_screens_twice_writes_the_same_bytes() {
    let Some(data) = data_root() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let run = |out: &std::path::Path| {
        ll_cook::screens::run(&ll_cook::screens::ScreensOptions {
            data: &data,
            originals: &carried("data/original"),
            reference: &reference_root(),
            out,
        })
    };
    let a = std::env::temp_dir().join("leo-cook-test-screens-a");
    let b = std::env::temp_dir().join("leo-cook-test-screens-b");
    for dir in [&a, &b] {
        let _ = std::fs::remove_dir_all(dir);
        run(dir).expect("the screens cook runs");
    }
    let digest = |dir: &std::path::Path| -> String {
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir.join("screens"))
            .expect("the bundle is written")
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        files.sort();
        files
            .iter()
            .map(|f| {
                format!(
                    "{} {}",
                    ll_cook::sha256::hex(&std::fs::read(f).unwrap()),
                    f.file_name().unwrap().to_string_lossy()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(digest(&a), digest(&b), "the same inputs write the same bundle");
}

/// The screens the two blocks DEFINE, not just the pictures they carry:
/// every `.MNU` record copied line for line into `manifest.screens`
/// (`screens_def::bake`, `ll_format::mnu`). The map is the one worth
/// pinning whole — eleven chapter arrows, four corner buttons, its own
/// backdrop — and the option form's two sliders, the only non-zero
/// offsets any `.MNU` writes, which the engine's own row constants are
/// checked against (crates/ll_game/src/menu/laws.rs).
#[test]
fn the_screens_bundle_defines_the_screens_its_records_name() {
    let Some(data) = data_root() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let out = std::env::temp_dir().join("leo-cook-test-screens-defs");
    let _ = std::fs::remove_dir_all(&out);
    ll_cook::screens::run(&ll_cook::screens::ScreensOptions {
        data: &data,
        originals: &carried("data/original"),
        reference: &reference_root(),
        out: &out,
    })
    .expect("the screens cook runs");
    let text = std::fs::read_to_string(out.join("screens").join("manifest.ron")).expect("the manifest is written");
    let m: ll_cook::manifest::Manifest = ron::from_str(&text).expect("the manifest reads back");

    let screens: std::collections::BTreeSet<&str> = m.screens.iter().map(|s| s.name.as_str()).collect();
    for asked in ["glowne", "opcje", "resetpl", "potw", "kontyn", "kalibruj", "cheat00", "cheat06"] {
        assert!(screens.contains(asked), "the screens define {asked}");
    }
    let map = m.screens.iter().find(|s| s.name == "glowne").expect("the map's own screen definition");
    let of = |kind: &str| map.entries.iter().filter(|e| e.kind == kind).collect::<Vec<_>>();
    assert_eq!(of("background")[0].value.as_deref(), Some("back.pcx"), "the map stands on its own plate");
    assert_eq!(of("arrow").len(), 11, "one arrow per chapter the records carry");
    assert_eq!(of("arrow")[0].file.as_deref(), Some("level01.seq"), "the first arrow is the first chapter's chain");
    assert_eq!(of("button")[0].file.as_deref(), Some("wyjscie.seq"), "and its corners are the records' words");
    let form = m.screens.iter().find(|s| s.name == "opcje").expect("the option form's own screen definition");
    let slider = |kind: &str| {
        let e = form.entries.iter().find(|e| e.kind == kind).unwrap();
        (e.left, e.top, e.file.clone().unwrap(), e.arg.unwrap())
    };
    assert_eq!(
        slider("_music_vol"),
        (199, 81, "scroll.seq".into(), 70),
        "the tune bar's track, as the record writes it"
    );
    assert_eq!(slider("_sfx_vol"), (200, 101, "scroll.seq".into(), 71), "and the level sound's");
}
