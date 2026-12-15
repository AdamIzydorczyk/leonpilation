// The combat law pins, by subject — the split this module's size asked
// for (docs/testing-and-harness.md §Where tests live): one child module
// per law group under combat/tests/. The shared vocabulary — the level
// manifests, the placed bodies and the ask-the-rows helpers more than
// one group uses — stays at this module root, which stays the same
// module: a child's `use super::*` sees them and the imports below.
// Test names are unchanged and stay citable; only the module path grew.
use super::*;
use crate::level_build::world_size;
use crate::tunables::Tunables;
use crate::{object_picture_box, placed_picture_box};

use crate::creatures;
use crate::creatures::LionStance;
use crate::rides_a_plane;
use crate::rows;
use crate::terrain::Terrain;
use ll_format::manifest::PointI32;
use ll_format::manifest::{Manifest, PlacedObject};
use std::path::Path;

/// What a test asks when it wants every animal in the level: the line the
/// picture begins at. Only a level's own end guard is held out before a
/// line, and none of these fixtures is one, so any view answers
/// `Creature::in_the_picture` — `f32::MAX` says "the view has reached
/// everything the level has".
const THE_WHOLE_PICTURE: f32 = f32::MAX;

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}
/// The other cooked level these two tests ask — ENA.03, read the same
/// way: its animals are its records, so the test reads them off the
/// shipped bundle rather than inventing a state shape.
fn ena() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ena-03");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ENA.03 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}
/// A placed animal of a cooked level, built the way the load builds one:
/// its record's own locomotion sheet for the rest picture, the water the
/// level authors, and the tunables the caller asks with — so a test never
/// types a level's numbers by hand.
fn placed_swimmer(manifest: &Manifest, kind: &str, props: Tunables) -> Creature {
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == kind)
        .unwrap_or_else(|| panic!("this level places its {kind}"));
    placed_at(manifest, index, object, props)
}
/// The same animal at the placement a test names — a chain's crown, say —
/// so a pin can cite the exact body the level's own route meets instead
/// of the first one in the list.
fn placed_swimmer_at(manifest: &Manifest, kind: &str, at: (i32, i32), props: Tunables) -> Creature {
    let (index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == kind && (object.pos.left, object.pos.top) == at)
        .unwrap_or_else(|| panic!("this level places its {kind} at ({}, {})", at.0, at.1));
    placed_at(manifest, index, object, props)
}
fn placed_at(manifest: &Manifest, index: usize, object: &PlacedObject, props: Tunables) -> Creature {
    let sheet = manifest
        .sheets
        .iter()
        .find(|sheet| sheet.name == object.anims[creatures::run_anim_index(object)].sheet)
        .expect("its swim sheet is baked");
    let rest = &sheet.frames[creatures::rest_frame(object)];
    let sea = crate::level_build::the_water_the_level_authors(manifest);
    Creature::from_placed(index, object, (rest.width as i32, rest.height as i32), props, None, sea)
        .unwrap_or_else(|| panic!("the {kind} is placed", kind = object.kind))
}
/// A state's row list of `n` rows of 400 ms (exactly 5 ticks each),
/// arming `atc` and writing `loops` — the shapes the lion's own
/// attack states write, without their art.
fn attack_rows(row_count: usize, atc: &[(usize, usize)], loops: &[(usize, usize)]) -> StateTimeline {
    StateTimeline {
        state: "A_TEST".to_string(),
        sheet: "fight".to_string(),
        timeline: (0..row_count).map(|frame_number| (frame_number % 8, 400)).collect(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: loops.to_vec(),
        transitions: Vec::new(),
        pull: Vec::new(),
        atc: atc.to_vec(),
        // The level's own word for what this state sounds like; these
        // fixtures are about the body, not the sound.
        sound: None,
        // The `time=` word is the box's own open-for; these fixtures are
        // about the body. (The schema fixture pins it below.)
        time: None,
        physics: None,
    }
}
/// The same rows with the one hand-off their record writes when they
/// run out: `[A_FIGHT]` names `A_FIGHT_END`, `[A_FG_PACKA]` names
/// `A_DRAP`. That line, not this engine, decides what an attack ends
/// with.
fn hands_off_rows(mut tl: StateTimeline, target: &str) -> StateTimeline {
    tl.transitions = vec![(target.to_string(), Some("1".to_string()), "AC_BREAK_NEXT".to_string())];
    tl
}

/// The bundle, held for a physics question with no picture in it:
/// the manifest and empty texture maps. The ending pass reads the
/// records — `world_size` and nothing else — so the test can ask it
/// with no renderer and no window.
fn records_only(slug: &str) -> LevelAssets {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug);
    let text = std::fs::read_to_string(dir.join("manifest.ron"))
        .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
    let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
    LevelAssets {
        manifest,
        light_px: ll_render::TexId::zero(),
        layers: Default::default(),
        sheets: Default::default(),
        screens_art: Default::default(),
        unclaimed: Default::default(),
        rope_pictures: Default::default(),
        plant_pictures: Default::default(),
        wall_pictures: Default::default(),
        weapon_pictures: Default::default(),
        plant_throws: Default::default(),
        // The painted first layer needs the bundle's own PNG, which a
        // records-only level does not read: its faces and its walkway are
        // empty here, and the tests that need them read the real bundle.
        painted_ground: Default::default(),
    }
}

/// Ask the volcano law about the placements the test has named, on the
/// rows their own state chains are running (`pose_it_at` puts them there):
/// nothing else in the level is asked, so whatever moves or burns the lion
/// is one of the placements the test named. `volcanoes` is what the level's
/// class read says are its machines and `lava` what it says is its lava —
/// a test never names a cone or a size, only placements and the ends of a
/// record's own range.
fn ask_this_class_of_ground(
    level: &LevelAssets,
    lion: &mut Lion,
    volcanoes: &mut [crate::level_build::Volcano],
    lava: &mut [crate::level_build::Volcano],
) {
    ask_this_class_of_ground_at(level, &Tunables::default(), lion, volcanoes, lava);
}

/// The same ask at a level's OWN properties, which is what a run makes of
/// it: the properties a level resolves at its load are what the class's
/// authored `damage=` is priced at (`combat::DAMAGE_PRICE_SCALE`).
fn ask_this_class_of_ground_at(
    level: &LevelAssets,
    props: &Tunables,
    lion: &mut Lion,
    volcanoes: &mut [crate::level_build::Volcano],
    lava: &mut [crate::level_build::Volcano],
) {
    let mut creatures: Vec<Creature> = Vec::new();
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The volcanoes' own animation is no longer here: the physics runs their
    // chains from the placement lists (`step_the_volcano_cycle`), so the
    // animator slots stay empty and the machines are only what they are.
    let mut no_animator: Vec<Option<crate::playback::Animator>> = Vec::new();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props,
        creatures: &mut creatures,
        volcanoes,
        lava,
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: &[],
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut no_animator,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_volcanoes(lion, &mut state);
}

/// The class read of a level with only the named placements left in it. The
/// split by element, the rest lines and the per-eruption memory all come
/// from the load's own reading, so a test that asks one of the level's
/// volcanoes asks the one the engine has.
fn only_this_class(level: &LevelAssets, objects: &[usize]) -> crate::level_build::VolcanoClass {
    let mut class = crate::level_build::the_volcanoes(&level.manifest);
    class.solid.retain(|asked| objects.contains(&asked.object));
    class.burning.retain(|asked| objects.contains(&asked.object));
    class.smoke.retain(|index| objects.contains(index));
    class
}

/// Where in the placement's own state chain the picture at the given end of
/// its range is drawn: `false` asks for the vent — the shortest frame of
/// the state whose top is the cone the load itself read — and `true` the
/// tallest frame any of its states draws. A test names the ends of the
/// record's range, never a state number or a row, and reads the same
/// `cone`/`state_heights` the physics does (`level_build::the_volcano`).
fn the_picture_at_the_end_of_its_range(
    level: &LevelAssets,
    asked: &crate::level_build::Volcano,
    tallest: bool,
) -> (usize, usize) {
    let manifest = &level.manifest;
    let object = &manifest.objects[asked.object];
    let named = |state: usize| -> Vec<(usize, u32)> {
        let anim = &object.anims[state];
        let sheet = manifest.sheets.iter().find(|sheet| sheet.name == anim.sheet).expect("its sheet is baked");
        anim.timeline
            .iter()
            .filter_map(|&(frame, ..)| sheet.frames.get(frame).map(|picture| (frame, picture.height)))
            .collect()
    };
    let state = if tallest {
        (0..object.anims.len())
            .filter(|state| !named(*state).is_empty())
            .max_by_key(|state| named(*state).iter().map(|(_, height)| *height).max())
            .expect("the class's placements draw their own art")
    } else {
        asked
            .state_heights
            .iter()
            .position(|top| *top == asked.cone && *top > 0)
            .expect("the cone the load read is one of the placement's own states")
    };
    let frames = named(state);
    let chosen = if tallest {
        frames.iter().max_by_key(|(_, height)| *height)
    } else {
        frames.iter().min_by_key(|(_, height)| *height)
    };
    (state, chosen.expect("and that state names the frames it draws").0)
}

/// Put the machine on the row of its own state that draws `frame`, at the
/// start of that row: the same place a run of the level reaches by playing
/// the rows before it, and one where the physics' first step of the test
/// (`step_the_volcano_cycle`) keeps it. The test names no durations.
fn pose_it_at(
    volcano: &mut crate::level_build::Volcano,
    object: &ll_format::manifest::PlacedObject,
    state: usize,
    frame: usize,
) {
    let row = object.anims[state]
        .timeline
        .iter()
        .position(|&(drawn, ..)| drawn == frame)
        .expect("that state of the placement's own chain draws that frame");
    volcano.state = state;
    volcano.row = row;
    volcano.clock = 0.0;
}

/// The frame a placement's first state opens on — the row a run of the
/// level is on from its first tick, whether that is a vent or a column.
fn the_frame_it_opens_on(level: &LevelAssets, index: usize) -> usize {
    level.manifest.objects[index].anims[0].timeline[0].0
}

/// The other half of the same reading, and the one the user settled on
/// 2026-12-07 ("clouds never hurts"; of this level's first stage, "only
/// birds hurting"): the 184 pictures of `chmury.des` write no answer to
/// being met (`transitions: []` on every one of them) and the level rides
/// every one of them on `plan2`, a plane that scrolls at 70/70 while its
/// playing field — every bird, volcano and crown — rides `plan1` at
/// 100/100. A picture behind the sky the game is played in is part of the
/// picture: it is drawn at its plane's pace, it is left exactly where its
/// plane carries it, and its authored `damage=100` is asked of nobody.
/// One tick of the fight, for the two tests below that ask what the
/// LEVEL's own bodies do to a bird: the meets first, then the volcanoes —
/// the faces and the lava asked as the one class they are — then the
/// painted ground, in the order `step_fight` asks them, with the caller's
/// creatures and the caller's placement lists, and a lion nobody is
/// fighting.
fn asked_about_them(
    level: &LevelAssets,
    lion: &mut Lion,
    creatures: &mut Vec<Creature>,
    volcanoes: &mut [crate::level_build::Volcano],
    lava: &mut [crate::level_build::Volcano],
    walls: &[crate::layer_art::Wall],
) {
    let mut balloons = Vec::new();
    let mut surprises = Vec::new();
    let mut draw = Draw::new(None, Some(0));
    let mut powers = Powers::default();
    let mut crowns = Vec::new();
    let mut inventory = Inventory::default();
    let mut object_anims = Vec::new();
    let mut hidden = Vec::new();
    let mut left_behind = Vec::new();
    let mut asked = false;
    let mut crown_parts = 0;
    // The same ledger's other half: where a won part's picture was armed.
    let mut crown_won_at = None;
    let mut lives = 5;
    let mut checkpoint = (0.0, 0.0);
    let quiet = sound::Sound::default();
    // The storm this run's sky runs, at the shipped numbers. A test that wants
    // a bolt at a moment of its own draws the gap on its own properties.
    let mut the_storm = crate::level_build::Storm::new(Some(0));
    let mut the_call_draw = crate::creatures::CallDraw::new(Some(0));
    let mut state = FightState {
        props: &Tunables::default(),
        creatures,
        volcanoes,
        lava,
        lightning: &mut [],
        anchors: &mut [],
        drips: &mut [],
        terrain: None,
        camera: None,
        storm: &mut the_storm,
        view_left: 0.0,
        view_right: 0.0,
        painted_walls: walls,
        fight: None,
        active: &mut None,
        balloons: &mut balloons,
        surprises: &mut surprises,
        draw: &mut draw,
        powers: &mut powers,
        crowns: &mut crowns,
        inventory: &mut inventory,
        object_anims: &mut object_anims,
        hidden: &mut hidden,
        left_behind: &mut left_behind,
        level_change_asked: &mut asked,
        call_draw: &mut the_call_draw,
        crown_parts: &mut crown_parts,
        crown_won_at: &mut crown_won_at,
        phys_steps: 0,
        lives: &mut lives,
        checkpoint: &mut checkpoint,
        departure_ticks: 0,
        death_ticks: 0,
        sound: &quiet,
        level,
        ride: None,
        mount: None,
        roof: &[],
        states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
    };
    answer_the_meets_on_foot(lion, &mut state);
    answer_their_blows(lion, &mut state);
    answer_the_volcanoes(lion, &mut state);
    answer_the_painted_faces(lion, &mut state);
}

mod anchors;
mod balloons;
mod blow_rows;
mod crowns;
mod drips;
mod grace;
mod meets;
mod painted;
mod sound_asks;
