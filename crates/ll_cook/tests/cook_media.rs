#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The media the level carries: its end films verbatim, its
//! own authored title card, the tune a lost life plays, and every
//! module the sound archive carries named to its role. A subject
//! group of the end-to-end cook (the split `cook_e2e.rs`'s size
//! asked for, 2026-12-16, docs/JOURNAL.md); the inputs' rule and
//! the cook harness are `common`'s.

mod common;

use common::cook_runs::{bake_laws, zaria};
use common::{carried, data_root, ll_cd};

/// The films the level is framed with: its own ending flight, named
/// exactly as the shipped game names it (after the chapter descriptor),
/// and the game's one end film — carried VERBATIM, in play order.
#[test]
fn the_level_carries_its_end_films_verbatim() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    // The films are the one input this repository does not carry as an
    // INPUT (they ride bundles verbatim), so a cook with no disc has no
    // films to compare — and that is said, not asserted away.
    let Some(disc) = ll_cd() else {
        eprintln!("skip: the chapter films come off the disc and $LL_CD names no tree");
        return;
    };
    // A level's OWN named film is its ENDING (the SEP flight), and
    // `KONIEC` the GAME's — never this level's.
    let roles: Vec<(&str, &str)> =
        manifest.films.iter().map(|frame| (frame.name.as_str(), frame.role.as_str())).collect();
    assert_eq!(roles, [("zaria1", "level_end"), ("koniec", "game_end")]);
    let dir = std::env::temp_dir().join("leo-cook-test-e2e-manifest").join("zaria-01");
    for (stem, source) in [("zaria1", disc.join("LEO/ZARIA1.IS")), ("koniec", disc.join("LEO/KONIEC.IS"))] {
        let carried = std::fs::read(dir.join(format!("films/{stem}.is"))).unwrap();
        let shipped = std::fs::read(source).unwrap();
        assert_eq!(carried, shipped, "{stem} must ride the bundle byte for byte");
    }
}

/// The green title card the level opens with: its own `ZARIA1.PCX`
/// cooked to the authored 320×200 picture, present in the bundle and
/// named in the manifest so the game can open the level with it. This
/// is a STILL, not a film, and it comes from the level's own `ETAPY`
/// block — so unlike the films, it needs no disc to pin.
#[test]
fn the_level_opens_with_its_own_authored_title_card() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let dir = std::env::temp_dir().join("leo-cook-test-e2e-manifest").join("zaria-01");
    let title = manifest.title.as_ref().expect("ZARIA.01 carries ZARIA1.PCX: the title card");
    assert_eq!(title.name, "zaria1");
    assert_eq!(title.png, "title/title.png");
    let img = image::open(dir.join(&title.png)).expect("title card PNG cooked").into_rgba8();
    assert_eq!((img.width(), img.height()), (320, 200), "the authored card's picture");
    // And BLACK behind the green name, not the blue the file's entry 0
    // claims: the user's eye at the original (2026-11-30) is the law —
    // index 0 is the game's screen black, the greens are entries 1..22.
    assert_eq!(img.get_pixel(5, 5).0[..3], [0, 0, 0], "the card's background is black");
    assert!(
        img.pixels().any(|pixel| pixel.0[1] > 150 && pixel.0[0] < 60 && pixel.0[2] < 60),
        "the level's name shows in the authored greens"
    );
}

/// The tune a LOST LIFE plays, which is in no level's list of sounds and
/// no state's rows: the lion's `A_DEAD` names no `sample=` in any shipped
/// level, while every animal's `A_DEAD` does. What carries it is the
/// archive's own gap — one end tune per chapter that no level names — and
/// ZARIA has none of its own, in neither of its levels, so the bundle
/// carries the archive's chapter-less tune, whose header title is the
/// author's word `deatd`, under the role the game asks it by.
#[test]
fn the_bundle_carries_the_tune_a_lost_life_plays() {
    let Some(manifest) = zaria() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let death = manifest.death_music.as_ref().expect("the bundle has no tune for a lost life");
    assert_eq!(death.file, "music/death.mod", "carried by its role, not its archive name");
    assert_ne!(
        death.file,
        manifest.music.as_ref().expect("ZARIA.01 names zaria.mod").file,
        "and it is not the level's own tune"
    );
    let dir = std::env::temp_dir().join("leo-cook-test-e2e-manifest").join("zaria-01");
    let bytes = std::fs::read(dir.join(&death.file)).unwrap();
    let module = ll_format::modmusic::Module::parse(&bytes).expect("the death tune is a module");
    assert_eq!(module.title.trim(), "deatd", "the shipped author's own word for it");
    // ZARIA has no end tune of its own, which is why the SAME tune
    // answers both its levels — the user heard exactly this in the
    // original (2026-11-30: it "is shared for zaria 1 and zaria 2
    // death"). The chapter table that decides it is tested in
    // `pipeline::tests::a_lost_life_plays_its_chapter_s_own_tune_or_the_common_one`.
}

/// THE SOUND ARCHIVE CARRIES NO TUNE WITHOUT A ROLE. Every `.MOD` in it
/// is named by a level's own `muzyka=` line, or is one of the two screen
/// tunes (`screens::TUNES`, the map and the loser screen), or is a
/// chapter's tune for a lost life, or is the chapter-less common tune.
/// That is the census `screens.rs` wrote on 2026-12-03 and `bake_laws.rs`
/// relies on — and it was one record short: `RAN1.MOD` was carried by
/// nothing, which is how RAN.01 came to play ZARIA's jingle until the
/// user refused it (2026-12-10: "its playng sound like in zaria 1 and
/// 2"). What that record is was measured, not guessed — 2 positions, 3
/// pattern slots, one play of 7 s, looping at frame 0: the shape of every
/// lost-life tune these bundles carry (the loader reads them at 1–5
/// pattern slots and 7–42 s) and of no level tune (14–34 slots, 117–253
/// s) — and its name carries the chapter. This test refuses the gap
/// opening again: a module the archive holds that no level, no screen and
/// no chapter claims; and, the other way, a tune any of them names that
/// the archive does not hold, which at cook time is a warn and a bundle
/// with no music.
#[test]
fn every_module_the_sound_archive_carries_has_a_role() {
    let Some(data) = data_root() else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let bytes = std::fs::read(data.join("SOUND")).expect("the SOUND archive is readable");
    let archive = ll_format::llrs::Container::parse(&bytes).expect("the SOUND archive parses");
    let modules: std::collections::BTreeSet<String> = archive
        .slots()
        .iter()
        .filter_map(|slot| slot.name.clone())
        .map(|name| name.to_ascii_uppercase())
        .filter(|name| name.ends_with(".MOD"))
        .collect();
    assert!(modules.len() > 10, "the archive holds its tunes: {} modules", modules.len());

    // What the levels themselves name…
    let mut claimed: std::collections::BTreeSet<String> =
        named_modules(&carried("data/original/des")).into_iter().collect();
    assert_eq!(
        claimed.len(),
        11,
        "thirteen descriptors name eleven tunes: TUNGA.11, TUNGA2.12 and JUNCTION share `tunga.mod`"
    );
    // …what the screens name…
    claimed.extend(ll_cook::screens::TUNES.iter().map(|tune| (*tune).to_string()));
    // …and what the chapter law names.
    let laws = bake_laws();
    claimed.insert(laws.default.clone());
    claimed.extend(laws.owned.iter().map(|(_, tune)| tune.clone()));

    let ownerless: Vec<&String> = modules.iter().filter(|module| !claimed.contains(*module)).collect();
    assert!(ownerless.is_empty(), "the archive carries {ownerless:?}, which no level, screen or chapter claims");
    for tune in &claimed {
        assert!(modules.contains(tune), "{tune} is named as a role but the SOUND archive has no such record");
    }
}

/// The `.MOD` names a directory of records spells out — today the level
/// descriptors, each of which names its own tune with `muzyka=`.
fn named_modules(dir: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("the level records are carried here") {
        let path = entry.expect("a directory entry").path();
        let text = String::from_utf8_lossy(&std::fs::read(&path).expect("the record's bytes")).to_ascii_lowercase();
        let bytes = text.as_bytes();
        let mut from = 0;
        while let Some(found) = text[from..].find(".mod") {
            let end = from + found + 4;
            let mut start = from + found;
            while start > 0 && matches!(bytes[start - 1], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_') {
                start -= 1;
            }
            if start < end - 4 {
                out.push(text[start..end].to_ascii_uppercase());
            }
            from = end;
        }
    }
    out.sort();
    out
}
