//! RAN.01's balloon ride read from his own states: the chain whole
//! or not at all, who may author a ride, the pictures it names, and
//! the idle wait on its own time edge.

use super::*;

/// The read accepts the chain whole — including the asymmetric
/// boarding, the `_L` walk arriving through one more row than the
/// `_R` one — and refuses it by one broken link.
#[test]
fn the_balloon_ride_is_read_from_the_chain_of_his_own_states() {
    let ride = load_balloon_ride(&ran_chain_states()).expect("RAN's chain is read whole");
    assert_eq!(ride.stand.state, "A_STAY", "the chain closes on the pose that opened it");
    assert_eq!(ride.wear.state, "A_MA_KORONE", "the crown he wears calls the balloon");
    assert_eq!(ride.walk_left.state, "A_GO_TO_BALON_L", "the `_L` answer walks left");
    assert_eq!(ride.walk_right.state, "A_GO_TO_BALON_R", "the `_R` answer walks right");
    assert_eq!(
        ride.board_from_left.iter().map(|tl| tl.state.as_str()).collect::<Vec<_>>(),
        ["A_GO_BALON1", "A_GO_BALON"],
        "the left walk arrives through the one-row hitch the record writes"
    );
    assert_eq!(ride.board_from_right.len(), 1, "the right walk walks straight into the inflation");
    assert_eq!(ride.fly.state, "A_FLY_WUL", "one shared flight");
    // ZARIA's lion answers the meet signal from his fight states only
    // (`A_FIGHT_DOWN(1)=K_GEN1` toward his idle) — a chain that never
    // opens a balloon, and the read says nothing.
    let zaria = vec![
        ride_state("A_DRAP", &[("A_WALK", "K_FWD"), ("A_TO_BOR", "AC_TIME")]),
        ride_state("A_WALK", &[("A_TURN", "K_BKWD")]),
        ride_state("A_TURN", &[("A_DRAP", "AC_BREAK_NEXT")]),
        ride_state("A_FIGHT_DOWN", &[("A_DRAP", "K_GEN1")]),
        ride_state("A_TO_BOR", &[("A_BORRING", "AC_BREAK_NEXT")]),
        ride_state("A_BORRING", &[("A_TO_BOR", "AC_BREAK_NEXT")]),
    ];
    assert!(load_balloon_ride(&zaria).is_none(), "a lion with no balloon chain runs no ride");
    // One broken link is no chain: with the landing's second answer
    // gone, nothing set him down, and the read refuses the whole.
    let mut broken = ran_chain_states();
    for state in &mut broken {
        if state.state == "A_START_LAD1" {
            state.transitions.clear();
        }
    }
    assert!(load_balloon_ride(&broken).is_none(), "an open chain is not a ride");
}

/// The census, as a pin: over every bundle this repository carries,
/// RAN.01 is the ONLY lion whose states close the balloon chain, and
/// RAN.01 is the only lion record that placed a balloon. (Measured
/// 2026-12-06; the roadmap's honest counts rest on this.)
#[test]
fn only_rans_lion_authors_a_balloon_ride() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_ride = Vec::new();
    let mut with_mount = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        if load_balloon_ride(&manifest.animations).is_some() {
            with_ride.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
        }
        if level_build::the_mount_he_owns(&manifest).is_some() {
            with_mount.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
        }
    }
    assert_eq!(with_ride, ["ran-01"], "RAN.01's states are the only closed chain");
    assert_eq!(with_mount, ["ran-01"], "and RAN.01's lion record the only balloon he placed");
}

/// The pictures the ride draws: every state of the chain read from the
/// shipped bundle names a sheet THE BUNDLE HAS. RAN spells them
/// `uj01`/`uj02a`/`uj09`/`uj11` — the words no `seq=` lookup of this
/// engine asks by, which is what the picture and the body box fall back
/// to the state's own word for (`present::lion_sheet`,
/// `Lion::running_sheet`).
#[test]
fn the_states_of_the_ride_name_their_own_pictures_and_the_bundle_has_them() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    for state in [
        &kit.stand,
        &kit.wear,
        &kit.walk_left,
        &kit.walk_right,
        &kit.fly,
        &kit.steer_up,
        &kit.steer_down,
        &kit.steer_left,
        &kit.steer_right,
        &kit.land,
        &kit.set_down,
    ]
    .into_iter()
    .chain(kit.board_from_left.iter().chain(&kit.board_from_right))
    .chain(kit.bored.as_ref().into_iter().flat_map(|b| std::iter::once(&b.entry).chain(b.branches.iter().flatten())))
    {
        assert!(
            manifest.sheets.iter().any(|sheet| sheet.name == state.sheet),
            "{} names `{}` and the bundle holds it",
            state.state,
            state.sheet
        );
    }
}

/// THE WAIT IS READ FROM THE FLIGHT'S OWN EDGE, not from a name typed
/// here (the user, 2026-12-11: "uj06 animation should show up when lion
/// is not pressing keys for a while"). RAN.01's `A_FLY_WUL` writes
/// `A_BORING(1)=AC_TIME`; `[A_BORING]` answers `K_GEN1` with the
/// `uj07` wait and `K_GEN2` with the `uj06` one, and the hand-offs are
/// followed exactly as written — `AC_BREAK_NEXT` out of `[A_BORING1]`
/// and `[A_BOR_1]`, and the one continuation `[A_BOR_HUS]` writes only
/// on `|K_ANY`, into `[A_BOR_END]`. Both branches end at the flight.
/// A flight that writes no `AC_TIME` edge — ZARIA's, and the synthetic
/// chain here — gains no wait and rides exactly as it did.
#[test]
fn the_idle_wait_of_a_flight_is_read_from_its_own_ac_time_edge() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let kit = load_balloon_ride(&manifest.animations).expect("RAN's chain is read from the shipped bundle");
    fn names(chain: &[StateTimeline]) -> Vec<&str> {
        chain.iter().map(|s| s.state.as_str()).collect()
    }
    let bored = kit.bored.as_ref().expect("RAN's flight writes `A_FLY_WUL(1)=AC_TIME`");
    assert_eq!(bored.entry.state, "A_BORING", "the entry is the state that edge names");
    assert_eq!(
        names(&bored.branches[0]),
        ["A_BORING1", "A_BOR_1", "A_BOR_HUS", "A_BOR_END"],
        "the `K_GEN1` branch walks its hand-offs as written"
    );
    assert_eq!(names(&bored.branches[1]), ["A_BORING2"], "and the `K_GEN2` branch is the one long `uj06` wait");
    assert_eq!(bored.branches[1][0].sheet, "uj06", "the animation the word named is that state's own art");
    assert_eq!(bored.branches[0][0].sheet, "uj07", "and the other wait is `uj07`'s");
    // A flight with no such edge — the synthetic chain above, whose
    // `A_FLY_WUL` answers only keys — has no wait at all.
    let plain = load_balloon_ride(&ran_chain_states()).expect("that chain still reads whole");
    assert!(plain.bored.is_none(), "no `AC_TIME` edge, no wait: the ride rides as it did");
}
