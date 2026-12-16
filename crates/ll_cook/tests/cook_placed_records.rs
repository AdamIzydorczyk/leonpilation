#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! What the level's own records place: the clouds arriving with
//! their patrol and gait, a generated group's patrol arriving
//! with its member, the ceiling records, and the lion's record
//! placing his balloon. A subject group of the end-to-end cook
//! (the split `cook_e2e.rs`'s size asked for, 2026-12-16,
//! docs/JOURNAL.md); the inputs' rule and the cook harness are
//! `common`'s.

mod common;

use common::cook_runs::cooked;

/// The level's sky arrives as its own records describe it. RAN.01's
/// `chmury.des` writes 184 animals — kind `ZWIERZ`, `damage=100`,
/// `bounds=40,6550`, `scope=0,0`, `energy=150`, walking `chmura1.mov`'s
/// `[A_RUN] BY_TIME F=-10,0 T=5,5` — and every one of them reached the
/// bundle with no physics, because only the `BY_X` control word and the
/// `DANGER` flag drove that field. The patrol box, the damage and the
/// energy are an animal's own words; what was missing was the gait
/// (`pipeline::owns_a_movers_gait`, the RAN.01 census answer 4).
#[test]
fn the_levels_clouds_arrive_with_their_own_patrol_and_gait() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let clouds: Vec<_> = manifest.objects.iter().filter(|placed| placed.kind.eq_ignore_ascii_case("ZWIERZ")).collect();
    assert_eq!(clouds.len(), 184, "chmury.des writes the count line 184 and 184 placements");
    for cloud in &clouds {
        assert!(
            cloud.physics.is_some(),
            "a body whose own rows command 5 px/s carries that gait: ({},{})",
            cloud.pos.left,
            cloud.pos.top
        );
        assert!(
            cloud.bounds.is_some(),
            "with the patrol box its record authored, which is what the load already asked for"
        );
    }
}

/// The birds of RAN.01's `ptaki.des` sit under generated `GEN_RAN`
/// group blocks; each block authors one patrol strip (`x_start=`/
/// `x_end=`) before its entry line, and that strip IS the member's
/// bounds (the RAN.01 census answer 4, `objects::parse_placements`).
/// Measured from the record: two blocks run 0..12250, three run
/// 16200..28600; the vulture below the last block authored no box and
/// gets none from this reading.
#[test]
fn a_generated_group_s_patrol_arrives_with_its_member() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let birds: Vec<_> = manifest.objects.iter().filter(|placed| placed.kind.eq_ignore_ascii_case("GPTAK_RA")).collect();
    assert_eq!(birds.len(), 5, "ptaki.des: five entries under five GEN_RAN blocks");
    let mut strips: Vec<[i32; 2]> =
        birds.iter().map(|bird| bird.bounds.expect("the strip its own group authored")).collect();
    strips.sort_unstable();
    assert_eq!(
        strips,
        [[0, 12250], [0, 12250], [16200, 28600], [16200, 28600], [16200, 28600]],
        "each member carries its own block's numbers, none carries another's"
    );
    let vulture = manifest
        .objects
        .iter()
        .find(|placed| placed.kind.eq_ignore_ascii_case("SEP_RAN"))
        .expect("the vulture is placed");
    assert!(vulture.physics.is_some(), "its DANGER word answers its physics, as it always did");
    assert_eq!(vulture.bounds, None, "and it is the level's one animal whose record authors no box");
}

/// A level's `sufity=` file is its ceiling record, and the bundle
/// carries it like the `blokady=` walls (the RAN.01 census answers 4
/// and 5): `ran.suf` is `1` then `20,100,28800` — one span at y=100
/// over almost the whole world, the ride's roof. Six levels name
/// `none.des`, which is the record `0` — no ceiling — and carries no
/// warn.
#[test]
fn the_levels_ceiling_records_arrive_in_the_bundle() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert_eq!(
        manifest.ceilings,
        vec![ll_cook::manifest::Ceiling { left: 20, top: 100, width: 28800 }],
        "ran.suf verbatim"
    );
    let Some((zaria, _dir)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(zaria.ceilings.is_empty(), "ZARIA.01 names none.des, and none.des is the record 0");
}

/// The fourth `lew=` field is the lion's own placement record (the RAN.01
/// census, answer 5): `lewran.des`, carried by the level's own `LEW.RAN`
/// leaf table, is `BAL_RAN,dummy,balon.mov,14520,210` — the balloon that
/// hangs there until he calls it, and his chain walks to it. ZARIA's
/// fourth fields carry only class definitions — `POCISK,kokos.ani,
/// kokos.mov,0,0` says what his throw IS — and those stay out of the
/// world, the same empty-slot reading the (0,0) law already gives a bird
/// record's unclaimed line.
#[test]
fn the_lions_own_record_places_his_balloon() {
    let Some((manifest, _dir)) = cooked("RAN.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    let mount =
        manifest.objects.iter().find(|object| object.kind == "BAL_RAN").expect("the lion's own balloon is placed");
    assert!(mount.lions_own, "and the bundle says HIS record placed it — the engine asks who, not what shape");
    assert_eq!((mount.pos.left, mount.pos.top), (14520, 210), "lewran.des verbatim");
    assert_eq!(mount.plane, Some(2), "it rides the plane the level gives its own balloons");
    assert!(!mount.anims.is_empty(), "and it is baked like any other placement — `balon.mov` is a still balloon");
    // …and the ride's OWN states carry the `F`/`T`/`G` their headers
    // command: the ride will run by the record, not by an invented gait
    // (`FORMAT_VERSION` 43, the RAN.01 census answer 5).
    let ride = |state: &str| manifest.animations.iter().find(|tl| tl.state == state).expect("the ride state is baked");
    let up = ride("A_UP_WUL");
    assert_eq!(
        up.physics.map(|p| (p.accel, p.cap)),
        Some(([0.0, 1000.0], [11.0, 90.0])),
        "`F=0,1000 T=11,90` verbatim"
    );
    let fly = ride("A_FLY_WUL");
    assert_eq!(fly.physics.map(|p| (p.cap, p.gravity)), Some(([90.0, 90.0], [0.0, 0.0])), "`T=90,90 G=0,0` verbatim");
    let Some((zaria, _dir)) = cooked("ZARIA.01") else {
        eprintln!("skip: the CD containers cannot be read from data/ or from $LL_CD");
        return;
    };
    assert!(
        !zaria.objects.iter().any(|object| object.pos.left == 0 && object.pos.top == 0),
        "ZARIA's lion record places nothing: its lines are his equipment's classes, not world objects"
    );
}
