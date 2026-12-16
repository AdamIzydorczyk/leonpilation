// The lion's law pins, by subject. One file per law group, named for
// the section of docs/gameplay-mechanics.md it pins — the split this
// module's size asked for (docs/testing-and-harness.md §Where tests
// live). What more than one group asks stays at this module root:
// the geometry and staging fixtures, the gesture inputs, and the
// record-shaped builders. A child's `use super::*` sees them and the
// imports below — the same module the tests always were. Test names
// are unchanged and stay citable; only the module path they are
// reached through grew.
use super::*;
use crate::combat::load_fight;
use crate::level_build;
use crate::playback::{self, look_timeline};
use crate::rows::{self, Tempo};
use ll_format::manifest::Manifest;
use ll_format::manifest::PointI32;
use std::path::Path;

mod climb;
mod corridor;
mod end_rows;
mod fight;
mod ground;
mod life;
mod mount;
mod ride_drive;
mod ride_land;
mod ride_read;
mod swim_read;
mod swim_turn;
mod swim_walk;
mod throw;
mod tools;
mod walls;
mod water;
mod weapon;

fn pt(across: i32, line: i32) -> PointI32 {
    PointI32 { left: across, top: line }
}

fn flat_terrain() -> Terrain {
    Terrain::from_polylines(&[vec![pt(-100, 680), pt(5000, 680)]], 700.0)
}

fn settle(lion: &mut Lion, terrain: &Terrain) {
    let input = StepInput::default();
    for _ in 0..60 {
        lion.step(&input, terrain, 2240.0);
    }
    assert!(lion.grounded(), "settle failed at x={}, y={}, vy={}", lion.centre, lion.foot_line, lion.speed_down);
}

fn timeline() -> Vec<(usize, u32)> {
    vec![(9, 6), (10, 6), (11, 6), (12, 6)]
}

/// A lion state of RAN's shape: one row, named, answering the words
/// given — the chain of bare signals `load_balloon_ride` follows,
/// without his art.
fn ride_state(name: &str, answers: &[(&str, &str)]) -> StateTimeline {
    StateTimeline {
        state: name.into(),
        sheet: "uj09".into(),
        timeline: vec![(0, 400)],
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: answers
            .iter()
            .map(|(to, word)| (to.to_string(), Some("1".to_string()), word.to_string()))
            .collect(),
        atc: Vec::new(),
        sound: None,
        time: None,
        physics: None,
        pull: Vec::new(),
    }
}

/// RAN.01's states, in the shape his `LEW.MOV` writes them (the
/// census answer 5): `A_STAY → A_MA_KORONE → A_GO_TO_BALON_L/R →
/// [A_GO_BALON1 →] A_GO_BALON → A_FLY_WUL → A_START_LAD1 → A_LADOW
/// → A_STAY`, the flight answering the four control keys and the
/// landing word.
fn ran_chain_states() -> Vec<StateTimeline> {
    vec![
        ride_state("A_STAY", &[("A_WALK_FWD", "K_FWD"), ("A_MA_KORONE", "K_GEN1")]),
        ride_state("A_WALK_FWD", &[("A_STAY", "!K_FWD")]),
        ride_state("A_MA_KORONE", &[("A_GO_TO_BALON_L", "K_GEN1"), ("A_GO_TO_BALON_R", "K_GEN2")]),
        ride_state("A_GO_TO_BALON_L", &[("A_GO_BALON1", "K_GEN3")]),
        ride_state("A_GO_TO_BALON_R", &[("A_GO_BALON", "K_GEN3")]),
        ride_state("A_GO_BALON1", &[("A_GO_BALON", "AC_BREAK_NEXT")]),
        ride_state("A_GO_BALON", &[("A_FLY_WUL", "AC_BREAK_NEXT")]),
        ride_state(
            "A_FLY_WUL",
            &[
                ("A_DOWN_WUL", "K_DOWN"),
                ("A_UP_WUL", "K_UP"),
                ("A_RIGHT_WUL", "K_FWD"),
                ("A_LEFT_WUL", "K_BKWD"),
                ("A_START_LAD1", "K_GEN2"),
            ],
        ),
        ride_state("A_UP_WUL", &[("A_FLY_WUL", "!K_UP")]),
        ride_state("A_DOWN_WUL", &[("A_FLY_WUL", "!K_DOWN")]),
        ride_state("A_LEFT_WUL", &[("A_FLY_WUL", "!K_BKWD")]),
        ride_state("A_RIGHT_WUL", &[("A_FLY_WUL", "!K_FWD")]),
        ride_state("A_START_LAD1", &[("A_LADOW", "K_GEN2")]),
        ride_state("A_LADOW", &[("A_STAY", "AC_BREAK_NEXT")]),
    ]
}

/// The same chain with the `F`/`T`/`G` the real `ran-01` manifest
/// carries on those states — what the ride runs by is the records'
/// numbers, so the runtime test carries them verbatim from
/// `assets_cooked/ran-01/manifest.ron`.
fn ran_chain_running() -> BalloonRide {
    let mut states = ran_chain_states();
    for tl in &mut states {
        let (accel, cap, gravity) = match tl.state.as_str() {
            "A_MA_KORONE" => ([600.0, 0.0], [90.0, 90.0], [0.0, 0.0]),
            "A_GO_TO_BALON_L" | "A_GO_TO_BALON_R" => ([0.0, 0.0], [90.0, 90.0], [400.0, 0.0]),
            "A_FLY_WUL" | "A_LADOW" => ([0.0, 0.0], [90.0, 90.0], [0.0, 0.0]),
            "A_UP_WUL" => ([0.0, 1000.0], [11.0, 90.0], [0.0, 0.0]),
            "A_DOWN_WUL" => ([0.0, 1000.0], [1.0, 90.0], [0.0, 0.0]),
            "A_LEFT_WUL" | "A_RIGHT_WUL" => ([1000.0, 0.0], [90.0, 1.0], [0.0, 0.0]),
            "A_START_LAD1" => ([0.0, 0.0], [90.0, 90.0], [0.0, 200.0]),
            _ => continue,
        };
        tl.physics = Some(ll_format::manifest::ObjectPhysics { accel, cap, gravity });
    }
    load_balloon_ride(&states).expect("RAN's chain is read whole")
}

fn walk() -> StateTimeline {
    StateTimeline {
        state: "A_WALK".into(),
        sheet: "walk".into(),
        timeline: timeline(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // The level's own word for what this state sounds like; these
        // fixtures are about the body, not the sound.
        sound: None,
        // The `time=` word is the box's own open-for; these fixtures are
        // about the body. (The schema fixture pins it below.)
        time: None,
        physics: None,
        pull: Vec::new(),
    }
}

fn fight_spec(windows: Vec<(i64, i64)>) -> FightSpec {
    fight_of(vec![blow(24, windows)])
}

/// One blow of a test attack: `ticks` of rows, its strike open at
/// `windows`, and no pull of its own.
fn blow(ticks: i64, windows: Vec<(i64, i64)>) -> Blow {
    Blow { timeline: walk(), atk_ticks: ticks, windows, pull: Vec::new() }
}

/// An attack writing those blows, and the 12-tick end its chain
/// names after them. Nothing chains on a press unless a test says
/// so — that is the air poses' shape, and the plain fixture keeps
/// it, so the tests below ask for the chaining states on purpose.
fn fight_of(blows: Vec<Blow>) -> FightSpec {
    FightSpec {
        variant: FightVariant::Ground,
        blows,
        end_timeline: Some(walk()),
        end_ticks: 12,
        chain_on_press: false,
        chain_on_hold: false,
        cycle_replay: None,
    }
}

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}

/// The one clock the family is counted at — one row list of it per gait
/// cycle (`lion::GAIT_CLOCK_SECONDS`, cited there with the row times it
/// answers). Written out here so a test states the number it expects.
fn gait_clock() -> i64 {
    (crate::playback::Animator::WALK_CYCLE_SECONDS / PHYS_DT).round() as i64
}

/// A swim family of the shape ENA.03's `LEW.MOV` writes — the words
/// and the hand-offs, at short rows so a test can count them.
fn swim_state(name: &str, answers: &[(&str, &str)], rows: usize) -> StateTimeline {
    let mut base = ride_state(name, answers);
    base.sheet = "0001".into();
    base.timeline = (0..rows).map(|row| (row, 100)).collect();
    base
}

/// ENA.03's family as his states write it: the gait answers both
/// vertical keys and its releases come back to it; the art pair hands
/// `AC_BREAK_NEXT` both ways; one keyless state ends into the gait;
/// the reaction rides `AC_ENEMY_ATC`.
fn swim_family_states() -> Vec<StateTimeline> {
    vec![
        swim_state(
            "A_SWIM",
            &[
                ("A_UP", "K_UP"),
                ("A_DOWN", "K_DOWN"),
                ("A_SWIM_WB", "AC_BREAK_NEXT"),
                ("A_HIT", "AC_ENEMY_ATC"),
                ("A_STAND", "AC_DUP"),
            ],
            2,
        ),
        swim_state(
            "A_SWIM_WB",
            &[("A_UP", "K_UP"), ("A_DOWN", "K_DOWN"), ("A_SWIM", "AC_BREAK_NEXT"), ("A_STAND", "AC_DUP")],
            2,
        ),
        swim_state("A_UP", &[("A_SWIM", "!K_UP")], 1),
        swim_state("A_DOWN", &[("A_SWIM", "!K_DOWN")], 1),
        swim_state("A_TO_SWIM", &[("A_SWIM", "AC_BREAK_NEXT")], 2),
        swim_state("A_HIT", &[("A_SWIM", "AC_BREAK_NEXT")], 2),
    ]
}

/// The east face of the region ENA.03 stands at its own corridor mouth
/// (`ZONE` (5 170,0,5 300,1000), `manifest.ron`) — where its mount ride
/// ends (`ride::MountRide::corridor_face`). A body stops a half-width
/// short of the face it is asked at, so the arrival is at 5 268.
pub(crate) const ENA_CORRIDOR_FACE: f32 = 5_300.0;

/// A model of ENA.03's records for the body tests: the mark the
/// level authored (its `ZONE`, (5 044,444)-(5 056,456)) at a mount
/// placement index no body test reads art from, and the far mark the same
/// level stands at its corridor mouth (`ENA_CORRIDOR_FACE`).
fn ena_mount_mark() -> MountRide {
    MountRide { object: 77, zone: (5044.0, 444.0, 5056.0, 456.0), corridor_face: Some(5300.0) }
}

/// THE MEET'S ASK AT THE CONTROLS: the reins in his hand and the tool
/// key pressed. Every test that rides presses it — the owner's word of
/// 2026-12-14, asked what the belt's second slot is for: *"if is
/// selected reins x on seahorse should start animation"*.
fn the_key_at_the_mark() -> StepInput {
    StepInput { use_pressed: true, ..StepInput::default() }
}

/// ENA.03's records, for the ending-walk tests: the level is the one
/// whose lion states his own end — read from the shipped bundle, so
/// the pins below name no numbers the records do not carry.
fn ena_manifest() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    ron::from_str::<Manifest>(&text).expect("parse manifest.ron")
}
