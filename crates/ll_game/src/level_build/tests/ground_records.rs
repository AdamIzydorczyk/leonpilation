//! Ground the records write: the branch by the parrots laying
//! its own record line, which level's state ends of its own, and
//! every authored palm crown read as ground.

use super::*;

fn palm_at(trunk_left: i32, crown: [(i32, i32); 2]) -> ll_format::manifest::PlacedObject {
    let to_point = |point: (i32, i32)| ll_format::manifest::PointI32 { left: point.0, top: point.1 };
    ll_format::manifest::PlacedObject {
        kind: "PALMA".into(),
        pos: ll_format::manifest::PointI32 { left: trunk_left, top: 0 },
        raw: false,
        collision: crown.map(to_point).to_vec(),
        anims: Vec::new(),
        bounds: None,
        scope: Vec::new(),
        damage: None,
        energy: None,
        power: None,
        sound: None,
        physics: None,
        group: None,
        attached_to: None,
        plane: None,
        params: vec![],
        lions_own: false,
    }
}

#[test]
fn the_branch_by_the_parrots_lays_its_own_record_line() {
    // The `ANIPL2` dummy the level writes as `BRANCH,dummy,branch.mov,
    // 1532,279` with the collision `1 0,-10;80,-10;` — the cook
    // resolves that to the world line below, and it is the ground the
    // user asked for ("near parrots is branch without leafs it should
    // be solid", 2026-12-05). `gadgets::tend_branch` owns the other
    // half of that record: the break, and the regrowth that lays it back.
    let mut branch = palm_at(1_532, [(1_532, 269), (1_612, 269)]);
    branch.kind = "BRANCH".into();
    assert_eq!(
        branch_lines(std::slice::from_ref(&branch)),
        vec![vec![
            ll_format::manifest::PointI32 { left: 1_532, top: 269 },
            ll_format::manifest::PointI32 { left: 1_612, top: 269 },
        ]],
        "the line the record wrote, at the place the cook resolved it to"
    );
    // The family is named, not the shape: a palm's crown has its own
    // path, and a branch with no authored line lays nothing.
    assert!(branch_lines(std::slice::from_ref(&palm_at(1_532, [(1_532, 269), (1_612, 269)]))).is_empty());
    let mut bare = branch;
    bare.collision = Vec::new();
    assert!(branch_lines(std::slice::from_ref(&bare)).is_empty(), "no line, no ground");
}

/// THE ORDER AN END IS ASKED IN, read off the records: a level's end
/// is what its STATES, then its REGIONS, then its EDGE write
/// (docs/roadmap/v0.3-0.9.md, the RAN.01 census answer 7). This is
/// the first half of that sentence — the states' half — measured over
/// the bundles as they are accepted, dated 2026-12-06. ZARIA.01 ends
/// through its lion's `A_ODLOT` (`seq=end`, the vulture taking him);
/// ZARIA.02 through the word its crocodile's death rows write, `GEN
/// AC_XCHG_LEVEL`. RAN.01 writes NEITHER — no ending state, no
/// `AC_XCHG_LEVEL` in any placement — and names no region, which is
/// exactly the level its own far face answers for. Nothing here names
/// a level: the answer comes from the records.
#[test]
fn which_levels_state_an_end_of_their_own_is_what_their_records_write() {
    assert!(states_its_own_end(&zaria()), "ZARIA.01 states its end through its lion's departure rows");
    let zaria_02 = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.02 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    assert!(states_its_own_end(&zaria_02), "ZARIA.02 states its end through its crocodile's death rows");

    // ENA.03 states its end the third way — the lion's OWN state
    // table writing the change (`A_CHANGE_LEVEL`, walked to from
    // his `[A_FINISH_LEVEL]`): the v0.4 order's C6, 2026-12-12.
    // Measured at the bundle this sitting; it is exactly why the
    // far face must NOT end this level.
    let ena = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    assert!(
        states_its_own_end(&ena),
        "ENA.03 states its end through its lion's own finish rows — the change state is in his table"
    );
    assert!(
        ena.animations.iter().any(|state| state.state == "A_CHANGE_LEVEL" || state.state == "A_FINISH_LEVEL"),
        "…and it is his state table that says so: the change state and the walk to it, \
         no `A_ODLOT` and no placed object's word anywhere in the bundle"
    );
    assert!(
        !ena.animations.iter().any(|state| state.state == "A_ODLOT")
            && !ena.objects.iter().any(|object| object
                .anims
                .iter()
                .any(|anim| anim.signals.iter().any(|(_, word)| word == "AC_XCHG_LEVEL"))),
        "…the other two shapes are absent at ENA.03: this is the third shape alone"
    );

    let ran = {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
    };
    assert!(!states_its_own_end(&ran), "RAN.01 states no end at all: no ending state and no word to change the level");
    assert!(ran.regions.is_empty(), "…and no region asks one either, so its edge is what ends it");
    assert_eq!(
        ran.walls.iter().map(|blockade| blockade.left).max(),
        Some(ran.level.world_size.width as i32),
        "and the face the level ends at IS its world's width — the edge and the wall are one record"
    );
}

#[test]
fn every_authored_palm_crown_is_ground() {
    // All THREE ZARIA.01 palms carry authored crown lines, and
    // all three hold the lion — the crowns ARE the pond route
    // (549 rock -> 475 -> 380 -> 320).
    let objects = [
        palm_at(820, [(838, 475), (900, 475)]),
        palm_at(965, [(885, 380), (947, 380)]),
        palm_at(1010, [(930, 320), (992, 320)]),
    ];
    let crowns = palm_crowns(&objects);
    assert_eq!(crowns.len(), 3, "every authored crown becomes terrain");
    assert_eq!(
        crowns[1],
        vec![
            ll_format::manifest::PointI32 { left: 885, top: 380 },
            ll_format::manifest::PointI32 { left: 947, top: 380 },
        ]
    );
    // A palm without an authored line contributes no platform.
    let mut bare = palm_at(700, [(1, 2), (3, 4)]);
    bare.collision = Vec::new();
    assert!(palm_crowns(std::slice::from_ref(&bare)).is_empty(), "no crown line, no platform");
}
