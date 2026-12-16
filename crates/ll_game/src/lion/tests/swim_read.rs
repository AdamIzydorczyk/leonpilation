//! ENA.03's water that IS the level — read from his own states
//! whole or not at all: the medium it writes, a body with no floor,
//! steered, that costs nothing.

use super::*;

// ── The water that IS the level: the swim family ──────────────────────

/// The read follows the family by the words its states write, whole
/// or not at all: the family reads with its reaction named; a missing
/// half of the art pair is no family; and the shape a RAN flight
/// writes — the vertical pair with its releases, no art pair — is a
/// ride, not a medium.
#[test]
fn the_swim_family_is_read_from_his_own_states_whole_or_not_at_all() {
    let medium = load_swim_medium(&swim_family_states()).expect("ENA's family is read whole");
    assert_eq!(medium.swim.state, "A_SWIM", "the gait is the state the steers return to");
    assert_eq!(medium.swim_back.state, "A_SWIM_WB", "the art pair cycles back");
    assert_eq!(medium.enter.state, "A_TO_SWIM", "the keyless state is the way in");
    assert_eq!(medium.hit.as_ref().map(|h| h.state.as_str()), Some("A_HIT"), "the reaction is the one they raise");
    // The clock is the gait's, not the rows': a fixture of 100 ms rows
    // and a bundle of 400 ms ones are DRAWED at the same rate — the law
    // and the records it answers are at `lion::GAIT_CLOCK_SECONDS`. What
    // the rows DO set is how long each of the gait's two art cycles
    // stands, because that hand-off is the records' own `AC_BREAK_NEXT`
    // edge (`lion::swim`, and the pin is
    // `lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`).
    let gait = gait_clock();
    let fixture_cycle = (200f32 / 1_000.0 / PHYS_DT).round() as i64;
    assert_eq!(
        (medium.entering_ticks, medium.cycle_ticks, medium.cycle_back_ticks),
        (gait, fixture_cycle, fixture_cycle),
        "the way in is one row list of the gait clock; the two art cycles are their own two rows of 100 ms each"
    );

    // The art pair is half the family: with the pair's way back gone,
    // no gait runs.
    let mut broken = swim_family_states();
    for state in &mut broken {
        if state.state == "A_SWIM_WB" {
            state.transitions.retain(|(_, _, word)| word != "AC_BREAK_NEXT");
        }
    }
    assert!(load_swim_medium(&broken).is_none(), "an open art pair is not a family");

    // RAN's flight: the vertical pair and its releases — but its
    // `AC_BREAK_NEXT` answers no cycle, and no keyless state ends
    // into it. That is a ride, and the ride is read from its chain.
    let flight = vec![
        swim_state("A_FLY_WUL", &[("A_UP_WUL", "K_UP"), ("A_DOWN_WUL", "K_DOWN"), ("A_START_LAD1", "K_GEN2")], 2),
        swim_state("A_UP_WUL", &[("A_FLY_WUL", "!K_UP")], 1),
        swim_state("A_DOWN_WUL", &[("A_FLY_WUL", "!K_DOWN")], 1),
    ];
    assert!(load_swim_medium(&flight).is_none(), "the flight is a ride, not a medium");
}

/// The census, as a pin: over every bundle this repository carries,
/// ENA.03 is the only lion whose states write the swim family
/// (measured 2026-12-12, at the v0.4 order).
#[test]
fn only_enas_lion_writes_a_water_that_is_the_whole_level() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked");
    let mut with_medium = Vec::new();
    for entry in std::fs::read_dir(&root).expect("the cooked tree is carried here") {
        let dir = entry.expect("a bundle directory").path();
        let Ok(text) = std::fs::read_to_string(dir.join("manifest.ron")) else { continue };
        let manifest: Manifest = ron::from_str(&text).expect("manifest.ron parses");
        if let Some(medium) = load_swim_medium(&manifest.animations) {
            with_medium.push(dir.file_name().expect("a bundle name").to_string_lossy().into_owned());
            assert_eq!(medium.swim.state, "A_SWIM", "and the gait it reads is the gait of the records");
            assert_eq!(medium.hit.as_ref().map(|h| h.state.as_str()), Some("A_HIT"), "with the reaction named");
        }
    }
    assert_eq!(with_medium, ["ena-03"], "ENA.03's states are the only medium-everywhere lion");
}

/// A family read from the shipped bundle names sheets THE BUNDLE HAS,
/// and its rows are the records' own — and the strongest authored
/// fact of the family stands in the bundle: no gravity in any state
/// of it, and a cap equal on both axes.
#[test]
fn the_states_of_the_family_name_their_own_pictures_and_the_bundle_has_them() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    let medium = load_swim_medium(&manifest.animations).expect("ENA's family is read from the shipped bundle");
    assert_eq!(medium.enter.state, "A_TO_SWIM", "the way in is the state that names no key and no reaction");
    for state in [&medium.swim, &medium.swim_back, &medium.enter, &medium.up, &medium.down] {
        assert!(
            manifest.sheets.iter().any(|sheet| sheet.name == state.sheet),
            "{} draws `{}` and the bundle carries it",
            state.state,
            state.sheet
        );
    }
    for state in [&medium.swim, &medium.swim_back, &medium.enter] {
        assert_eq!(state.physics.as_ref().map(|p| p.gravity), Some([0.0, 0.0]), "{} stands no gravity", state.state);
    }
    assert_eq!(
        medium.swim.physics.as_ref().map(|p| p.cap),
        Some([10.0, 10.0]),
        "the record's cap is equal on both axes — the shape the gait keeps"
    );
}

/// A body with no floor in a level that is all water IS the gait: no
/// gravity owns it, and it stays where the water found it until a key
/// asks. This is the medium law against the platformer's air — the
/// same body on a level without the family falls.
#[test]
fn the_medium_owns_a_body_with_no_floor_and_holds_it_still() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(300.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "unsupported in the medium: the gait, not the air pose");
    let (before_x, before_y) = (lion.centre, lion.foot_line);
    for _ in 0..120 {
        lion.step(&still, &water, 4000.0);
    }
    assert_eq!((lion.centre, lion.foot_line), (before_x, before_y), "no gravity in any state of the family");

    // The same body without the family is the platformer's.
    let mut plain = Lion::new(300.0, 300.0, Tunables::default());
    for _ in 0..120 {
        plain.step(&still, &water, 4000.0);
    }
    assert!(plain.foot_line > 300.0, "and a level that is not water falls through it");
}

/// THE KEYS AIM, THE SWIM KEY DRIVES (the owner's control order,
/// 2026-12-16, docs/JOURNAL.md). The direction keys run the gait's own
/// states — `[A_UP]` answers the held up key with the same picture,
/// driven or not, which is what targeting LOOKS like — and the direction
/// key turns him on its tick without running him anywhere. Only the swim
/// key puts velocity on the aimed line; then the gait is 8-way and caps
/// each axis on its own, the record's `cap (10,10)` shape, magnitudes
/// the engine's own, and a released key returns to the gait, never to a
/// stop: the water coasts him down, which is what `!K_UP →A_SWIM` asks
/// for. CITED, NOT DROPPED: before that order the direction keys drove
/// by themselves, which is what the family's records write — playability
/// and consistency outrank the 1996 reading, and the records keep their
/// half: the steer states still answer their own keys, at their words.
#[test]
fn the_gait_aims_on_the_direction_keys_and_drives_on_the_swim_key() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));

    // The aim alone: `[A_UP]` runs on the held up key — and the body
    // holds its place: no drive, no motion (the owner's control order
    // of 2026-12-16, docs/JOURNAL.md), pinned.
    let aim_up = StepInput { up: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&aim_up, &water, 4000.0);
    }
    assert!(matches!(lion.action(), Action::SwimUp), "the held up key runs `[A_UP]`");
    assert_eq!((lion.speed_across, lion.speed_down), (0.0, 0.0), "the aim alone moves nothing");

    // A left/right key changes his side and does not run him.
    let aim_left = StepInput { dir: -1, push: -1, ..StepInput::default() };
    for _ in 0..20 {
        lion.step(&aim_left, &water, 4000.0);
    }
    assert!(
        matches!(lion.facing, Facing::Left),
        "the direction key turns him directly — `A_TURN` cited and overridden"
    );
    assert_eq!((lion.speed_across, lion.speed_down), (0.0, 0.0), "turning is not running");

    // The swim key drives the aimed line: up, to the engine's cap.
    let swim_up = StepInput { up: true, jump_held: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&swim_up, &water, 4000.0);
    }
    assert_eq!(lion.speed_down, -lion.props.swim_speed, "the axis is capped at the engine's number");
    let risen = 300.0 - lion.foot_line;
    assert!(risen > 10.0, "and he rose: {risen:.1} px");

    // Up AND right, driven: both axes, each to its own cap — a
    // diagonal is a diagonal.
    let up_right = StepInput { dir: 1, push: 1, up: true, jump_held: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&up_right, &water, 4000.0);
    }
    assert_eq!(lion.speed_across, lion.props.swim_speed);
    assert_eq!(lion.speed_down, -lion.props.swim_speed);
    assert!(matches!(lion.facing, Facing::Right), "and the aim still turns him on the tick of the key");

    // Let go of everything: `[A_UP(1)]=!K_UP →A_SWIM`. The gait runs
    // again and the water glides him down to rest — over about a third
    // of a second, not one tick, and never by a push the other way.
    let still = StepInput::default();
    lion.step(&still, &water, 4000.0);
    assert!(matches!(lion.action(), Action::Swim), "the release is the way back to the gait");
    let still_gliding_up = lion.speed_down < 0.0;
    for _ in 0..120 {
        lion.step(&still, &water, 4000.0);
    }
    assert!(still_gliding_up, "the glide keeps carrying him the way he was going");
    assert_eq!((lion.speed_across, lion.speed_down), (0.0, 0.0), "and brings him to rest in the water");
}

/// Letting go of the SWIM key alone stops the drive at once — the body
/// does not keep running because a direction key is still aimed. The
/// aim holds its state; the drive is the key's, not the aim's.
#[test]
fn releasing_the_swim_key_stops_the_drive_under_a_held_aim() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let swim_right = StepInput { dir: 1, push: 1, jump_held: true, ..StepInput::default() };
    for _ in 0..40 {
        lion.step(&swim_right, &water, 4000.0);
    }
    assert_eq!(lion.speed_across, lion.props.swim_speed, "driven: he runs the aimed line");

    // The aim keys stay held; the swim key is let go. The body glides
    // out to rest, and the gait stays where the water left it.
    let aimed = StepInput { dir: 1, push: 1, ..StepInput::default() };
    let at_release = (lion.centre, lion.foot_line);
    for _ in 0..120 {
        lion.step(&aimed, &water, 4000.0);
    }
    assert_eq!((lion.speed_across, lion.speed_down), (0.0, 0.0), "no drive, no asked velocity");
    assert!(
        (lion.centre - at_release.0).abs() < 30.0,
        "a glide, not a run: {:.0} px after release",
        lion.centre - at_release.0
    );
    assert!(matches!(lion.facing, Facing::Right), "the held aim keeps its side");
}

/// The medium is locomotion and not a cost: nothing in it spends his
/// energy. (The `DRECT` dive-cost law — TEN once per plunge — stays
/// where the records put it, at pools that author one; ENA authors no
/// `DRECT` and the medium must not pull that law in — see
/// docs/engine-conventions.md, §The water that IS the level.)
#[test]
fn being_in_the_medium_costs_him_nothing() {
    let water = Terrain::from_polylines(&[], 574.0);
    let mut lion = Lion::new(2000.0, 300.0, Tunables::default());
    lion.set_swim_medium(load_swim_medium(&swim_family_states()).expect("the family is read whole"));
    let steer = StepInput { dir: 1, push: 1, down: true, jump_held: true, ..StepInput::default() };
    for _ in 0..600 {
        lion.step(&steer, &water, 4000.0);
    }
    assert_eq!(lion.health_at_stake().0, lion.props.energy_at_start, "five seconds of water spent nothing");
}

#[test]
fn ena_swimming_without_medium_disengages_cleanly_without_panicking() {
    let water = Terrain::from_polylines(&[], 4000.0);
    let mut lion = Lion::new(1000.0, 500.0, Tunables::default());
    lion.swimming = Some(swim::Swimming::Gliding { back: false, left: 10 });
    lion.swim_medium = None;

    lion.step(&StepInput::default(), &water, 4000.0);
    assert!(lion.swimming.is_none(), "missing swim medium disengages swimming cleanly instead of panicking");
}
