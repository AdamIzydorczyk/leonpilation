//! Schema round-trip guard: what `ll-cook` writes, `ll-game` must be able
//! to read back exactly. No data files required.

use ll_cook::manifest::{
    AuthoredArt, BakedLayer, Blockade, Ceiling, FILM_LEVEL_END, FORMAT_VERSION, Film, Gameplay, Ground, HudItem,
    LevelInfo, Manifest, MusicTrack, ObjectAnim, ObjectPhysics, PlacedObject, PointI32, Region, ScreenDef, ScreenEntry,
    SizeU32, SoundEvent, SoundFormat, SpriteFrame, SpriteSheet, StateTimeline, TitleCard,
};

// A whole manifest, field for field: what `ll-cook` writes, `ll-game`
// must read back (docs/asset-pipeline.md, "Bundle and manifest
// reference"). One literal per type is what makes a new field
// impossible to ship untested.
#[allow(clippy::too_many_lines)]
fn sample() -> Manifest {
    Manifest {
        format_version: FORMAT_VERSION,
        level: LevelInfo {
            name: "ZARIA.01".into(),
            world_size: SizeU32 { width: 2240, height: 700 },
            spawn: PointI32 { left: 50, top: 640 },
            death_line: 1200,
        },
        layers: vec![BakedLayer {
            name: "plan1".into(),
            depth: 2,
            png: "layers/plan1.png".into(),
            size: SizeU32 { width: 2240, height: 700 },
            scroll: [100, 100],
        }],
        props: vec![],
        sheets: vec![SpriteSheet {
            name: "walk".into(),
            png: "sheets/walk.png".into(),
            size: SizeU32 { width: 668, height: 66 },
            frames: vec![SpriteFrame {
                left: 0,
                top: 0,
                width: 66,
                height: 64,
                ink: None,
                anchor: PointI32 { left: 32, top: 63 },
                source_anchor: PointI32 { left: 32, top: 31 },
                water_line: None,
            }],
        }],
        animations: vec![StateTimeline {
            state: "A_WALK".into(),
            sheet: "walk".into(),
            timeline: vec![(9, 6), (10, 6)],
            art: Vec::new(),
            // The one command a state can write: where the script puts
            // the body (`A_WYJSCIE`, out of the water).
            commands: vec!["pos 1020,692".into()],
            // …and the motion and the loop, which the lion's pickaxe
            // climb is the only states to write.
            moves: vec![(1, 9, -40)],
            loops: vec![(1, 0)],
            // …and the hand-offs its own lines name: the state it hands
            // to, the row OF THAT STATE the line names, and the condition
            // words, verbatim (the lion's fight states are the only ones
            // the manifest carries these for).
            transitions: vec![("A_FIGHT_END".into(), Some("1".into()), "AC_BREAK_NEXT".into())],
            // …and the attack window: armed at one row, disarmed at another.
            atc: vec![(0, 1)],
            // …and the sound the state names for itself, asked from one of
            // its own rows (`sample=12`, `smpauto`) — the level's word for
            // when a sound belongs.
            sound: Some((12, vec![1])),
            // …and the `time=` the state holds for itself. `[A_WAIT]` of
            // the level's boxes writes 350, and the game reads it as the
            // box's open-for.
            time: Some(350),
            // …and the `F`/`T`/`G` a state's header commands — carried
            // like an object's. A lion state of a not-yet-accepted level
            // writes them and its ride will run by them; the field is
            // here so the round trip cannot drop it.
            physics: Some(ObjectPhysics { accel: [0.0, 1000.0], cap: [11.0, 90.0], gravity: [0.0, 0.0] }),
            pull: vec![(1, 100.0, 0.0)],
        }],
        objects: vec![PlacedObject {
            kind: "LICHA".into(),
            pos: PointI32 { left: 120, top: 650 },
            raw: false,
            collision: Vec::new(),
            anims: vec![ObjectAnim {
                state: "A_RUN".into(),
                sheet: "licha_move".into(),
                frame: 0,
                mirrored: true,
                timeline: vec![(1, 400, true), (2, 400, true)],
                atc: Vec::new(),
                // …and the row inside such a window where the state's own
                // ART reaches: measured at bake time off the packed
                // frames, so a fixture with no art has none to carry.
                contact: None,
                loops: Vec::new(),
                // The throw word, with the row that wrote it: the fruit's
                // `[A_RZUT]` is the only state that writes one, and a
                // field like this is caught being dropped right here.
                launch: vec![(0, 1200.0, -300.0)],
                by_x: true,
                // The SOLID-family word, verbatim: the schema test is
                // where a field like this is caught being dropped.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                // What the animal's own state says it sounds like: the
                // louse answers with `liszka.wav`, row 13 of the level's
                // list, asked from its second row.
                sound: Some((13, vec![1])),
                time: None,
                // The level's `GEN …` word with the row that wrote it:
                // the schema test is where a field like this is caught
                // being dropped. ZARIA.02's crocodile writes one on each
                // end of its `[A_DEAD]`.
                signals: vec![(0, "AC_SHOW_CROWN".into()), (2, "AC_XCHG_LEVEL".into())],
                transitions: vec![],
                physics: None,
            }],
            bounds: Some([100, 180]),
            scope: vec![20],
            damage: Some(15),
            energy: Some(20),
            power: None,
            // The authored `sample=` word, kept as the index it is: the
            // schema test is where a dropped one would be caught.
            sound: Some(11),
            physics: Some(ObjectPhysics { accel: [100.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 100.0] }),
            // The two fields the level's own text carries verbatim: a
            // group header's position (ZARIA.01's pickables and its
            // waterfalls) and the parameter after the coordinates
            // (its KAMIEN lines). And the parent of an image authored
            // inside another object's record (its rhino's armour).
            group: Some(PointI32 { left: 992, top: 610 }),
            attached_to: Some(PointI32 { left: 1700, top: 600 }),
            plane: None,
            params: vec![1308],
            // Carried true here on purpose: the word must survive the
            // round trip, and false is the skip-if-default that would
            // ship it untested.
            lions_own: true,
        }],
        ground: Ground {
            polylines: vec![vec![PointI32 { left: -100, top: 1500 }, PointI32 { left: 3000, top: 1500 }]],
        },
        hud: vec![HudItem { sheet: "hud_ikoko".into(), left: 285, top: 165 }],
        // The level's own region line, verbatim (ZARIA.01 ANI2.DES).
        regions: vec![Region { kind: "DRECT".into(), rect: [988, 645, 1340, 750] }],
        // …and the walls of the `blokady=` file the level names (zar.blk),
        // and the ceilings of the `sufity=` file another level names (ran.suf).
        walls: vec![Blockade { left: 1299, top: 341, length: 118 }],
        ceilings: vec![Ceiling { left: 20, top: 100, width: 28800 }],
        // …and the level's own sound list, one row of it as the cook
        // writes it: index, name, path, the rate the level asks for, and
        // what the file really is.
        sounds: vec![SoundEvent {
            index: 0,
            name: "miecz.wav".into(),
            file: "sounds/miecz.wav".into(),
            play_rate: 16_400,
            format: SoundFormat { bits: 8, channels: 1, rate: 22_050 },
            frames: 1_486,
            duration_s: 0.067_392_29,
        }],
        music: Some(MusicTrack { name: "zaria.mod".into(), file: "music/zaria.mod".into() }),
        // The tune a lost life plays, which no level descriptor names —
        // the round trip must prove the game reads that field too.
        death_music: Some(MusicTrack { name: "death.mod".into(), file: "music/death.mod".into() }),
        films: vec![Film { name: "zaria1".into(), file: "films/zaria1.is".into(), role: FILM_LEVEL_END.into() }],
        title: Some(TitleCard { name: "zaria1".into(), png: "title/title.png".into() }),
        // FORMAT_VERSION 36's sections with a value in each, and 38's
        // split of the carried art: the round trip must prove the game
        // reads them, not just that an absent one keeps working — same
        // rule as `gameplay` below. The plate the level's OWN screens
        // name stands with the screens; the art no record names stays
        // under `unclaimed`.
        screens_art: vec![SpriteSheet {
            name: "pauza".into(),
            png: "screens/pauza.png".into(),
            size: SizeU32 { width: 300, height: 20 },
            frames: vec![SpriteFrame {
                left: 0,
                top: 0,
                width: 10,
                height: 20,
                ink: None,
                source_anchor: PointI32 { left: 5, top: 10 },
                anchor: PointI32 { left: 5, top: 10 },
                water_line: None,
            }],
        }],
        unclaimed: vec![SpriteSheet {
            name: "pocisk_test".into(),
            png: "unclaimed/pocisk_test.png".into(),
            size: SizeU32 { width: 12, height: 8 },
            frames: vec![SpriteFrame {
                left: 0,
                top: 0,
                width: 12,
                height: 8,
                ink: None,
                source_anchor: PointI32 { left: 6, top: 4 },
                anchor: PointI32 { left: 6, top: 4 },
                water_line: None,
            }],
        }],
        tunes: vec![MusicTrack { name: "mapka".into(), file: "music/mapka.mod".into() }],
        authored: vec![AuthoredArt {
            name: "wszystkie-poziomy".into(),
            file: "authored/wszystkie-poziomy.png".into(),
            sha256: "0000000000000000000000000000000000000000000000000000000000000000".into(),
        }],
        // FORMAT_VERSION 37's section: the screens the block's `.MNU`
        // records define, copied line for line — the pause plate here,
        // as a level's own block writes it.
        screens: vec![ScreenDef {
            name: "pauza".into(),
            entries: vec![
                ScreenEntry {
                    kind: "anime".into(),
                    value: None,
                    left: 0,
                    top: 0,
                    file: Some("pauza.seq".into()),
                    arg: Some(2),
                },
                ScreenEntry { kind: "key".into(), value: None, left: 0, top: 1, file: None, arg: None },
            ],
        }],
        // The per-level run law (docs/archive/REFACTOR-PLAN.md P4) —
        // deliberately NOT the defaults: the round trip must prove every field
        // survives the text, not just that an absent section keeps working.
        gameplay: Gameplay {
            energy_at_start: 70.0,
            water_speed: 200.0,
            dry_falls: true,
            climbs_down: true,
            easy: true,
            climb_pace_min: 15.0,
            climb_pace_max: 90.0,
            death_line_below: 600,
        },
    }
}

#[test]
fn manifest_round_trips_through_ron() {
    let text = ron::ser::to_string_pretty(&sample(), ron::ser::PrettyConfig::default()).unwrap();
    let back: Manifest = ron::from_str(&text).unwrap();
    assert_eq!(sample(), back);
}

/// A level that says nothing about how it runs is not broken: the
/// section is optional (`serde-default-compat`) and reading it back
/// yields the engine's shipped defaults — the same numbers every
/// shipped level has always run by. An unknown name inside the
/// section is refused (`serde-deny-unknown-fields`).
#[test]
fn a_manifest_without_the_gameplay_section_runs_by_the_defaults() {
    let quiet = {
        let mut quieted = sample();
        quieted.gameplay = Gameplay::default();
        quieted
    };
    let text = ron::ser::to_string_pretty(&quiet, ron::ser::PrettyConfig::default()).unwrap();
    text.find("gameplay:").expect("the sample cooks the section");
    // Cut the whole section: the gameplay section holds only numbers,
    // bools and names, so matching its parens is honest surgery.
    let start = text.find("gameplay:").unwrap();
    let open = start + text[start..].find('(').unwrap();
    let mut depth = 0usize;
    let mut end = None;
    for (offset, ch) in text.char_indices().skip(open) {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let mut past = offset + 1;
                    if text[past..].starts_with(',') {
                        past += 1;
                    }
                    end = Some(past);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end.expect("the section closes");
    let cut = format!("{}{}", &text[..start], &text[end..]);
    let back: Manifest = ron::from_str(&cut).expect("the file without the section parses");
    assert_eq!(back.gameplay, Gameplay::default());

    let typo = text.replace("dry_falls:", "dry_fall:");
    assert!(ron::from_str::<Manifest>(&typo).is_err(), "a misspelled run-law name is refused, not ignored");
}
