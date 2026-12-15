// The animals' law pins, by subject — the split this module's size
// asked for (docs/testing-and-harness.md §Where tests live): one child
// module per law group under creatures/tests/. The shared vocabulary —
// the animal builders and the level manifests more than one group asks
// — stays at this module root, which stays the same module: a child's
// `use super::*` sees them and the imports below. Test names are
// unchanged and stay citable; only the module path grew.
use super::*;
use crate::attached_pictures;
use crate::creatures;
use crate::level_build;
use crate::lion::{LION_CONTACT_DAMAGE, PHYS_DT};
use crate::terrain::Terrain;
use crate::tunables::Tunables;
use ll_format::manifest::Ceiling;
use ll_format::manifest::Manifest;
use ll_format::manifest::{ObjectPhysics, PointI32};
use std::path::Path;

mod bird_boss;
mod crocodile;
mod death;
mod fauna;
mod flock_fighting;
mod flock_flying;
mod on_ground;
mod rhinos;
mod targeting;
mod water_fauna;

fn worm() -> PlacedObject {
    PlacedObject {
        kind: "LICHA".into(),
        pos: PointI32 { left: 120, top: 650 },
        raw: false,
        collision: Vec::new(),
        anims: vec![
            ObjectAnim {
                state: "A_RUN".into(),
                sheet: "licha_move".into(),
                frame: 0,
                mirrored: true, // authored "-n": stored facing left
                // Real authored walk rows: 4 px per frame, BY_X.
                timeline: (0..4).map(|frame_index| (frame_index as usize, 4, true)).collect(),
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: true,
                // As `LICHA3.MOV` writes it: the moving, biting and hurt
                // states are `SEMI_SOLID`; the death is not.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                transitions: vec![],
                physics: None,
            },
            ObjectAnim {
                state: "A_ATAK".into(),
                sheet: "licha_attack".into(),
                frame: 0,
                mirrored: true,
                // Real authored combat rows: 300 ms per frame, time-fed.
                timeline: vec![(0, 300, true), (1, 300, true)],
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: false,
                // As `LICHA3.MOV` writes it: the moving, biting and hurt
                // states are `SEMI_SOLID`; the death is not.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                transitions: vec![],
                physics: None,
            },
            ObjectAnim {
                state: "A_DOSTAL".into(),
                sheet: "licha_hit".into(),
                frame: 0,
                mirrored: true,
                // The real `LICHA.MOV` reaction: six rows of 200 ms.
                timeline: (0..6).map(|frame_index| (frame_index as usize, 200, true)).collect(),
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: false,
                // As `LICHA3.MOV` writes it: the moving, biting and hurt
                // states are `SEMI_SOLID`; the death is not.
                solid: Some("SEMI_SOLID".into()),
                gate: None,
                transitions: vec![],
                physics: None,
            },
            ObjectAnim {
                state: "A_DEAD".into(),
                sheet: "licha_death".into(),
                frame: 0,
                mirrored: true,
                // And its death: ten rows of 400 ms.
                timeline: (0..10).map(|frame_index| (frame_index as usize, 400, true)).collect(),
                atc: Vec::new(),
                contact: None,
                // The level's own word for what this state sounds like; these
                // fixtures are about the body, not the sound.
                sound: None,
                // The `time=` word is the box's own open-for; these fixtures are
                // about the body. (The schema fixture pins it below.)
                time: None,
                signals: Vec::new(),
                loops: Vec::new(),
                launch: Vec::new(),
                by_x: false,
                solid: None,
                gate: None,
                transitions: vec![],
                physics: None,
            },
        ],
        bounds: Some([100, 180]),
        scope: vec![20],
        damage: Some(15),
        energy: Some(20),
        power: None,
        sound: None,
        physics: Some(ObjectPhysics { accel: [100.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 100.0] }),
        group: None,
        attached_to: None,
        plane: None,
        params: vec![],
        lions_own: false,
    }
}

/// The rest frame's size — `(w, h)` is the picture the body and the
/// foot line are read from: h = 31 → spawn foot = 681, the authored
/// foot line.
const FRAME: (i32, i32) = (32, 31);

/// A bird's ledge above the path it overlooks, and the path.
fn perch() -> Terrain {
    Terrain::from_polylines(
        &[
            vec![PointI32 { left: 280, top: 450 }, PointI32 { left: 460, top: 450 }],
            vec![PointI32 { left: 0, top: 690 }, PointI32 { left: 2000, top: 690 }],
        ],
        760.0,
    )
}

/// The level's bird as `ZWIERZ1.DES` writes it: perched on a ledge
/// above the path, its `A_ATAK` arming its reach from its own rows
/// (`SEP.MOV`: `-5,400,ATC_ON … -10,400,ATC_OFF`), and a notice box
/// wide enough that the authored box alone would see a lion on the
/// path under it — which is exactly what the line law answers.
fn bird() -> PlacedObject {
    let mut object = worm();
    object.kind = "SEP".into();
    object.pos = PointI32 { left: 300, top: 419 }; // foot line at 450, on its perch
    object.bounds = Some([290, 440]);
    object.scope = vec![300];
    object.damage = Some(10);
    object.energy = Some(40);
    object.anims[1].timeline = (0..12).map(|frame_index| (frame_index as usize, 400, true)).collect();
    object.anims[1].atc = vec![(4, 9)];
    // `SEP.MOV`'s `[A_DEAD]` verbatim — `G=0,70`, eight rows that each
    // write `F 0,-70`, and a last row that says `GOTO_REL -3`: the
    // only animal death record on this level with an `F` word of its
    // own (the level saying this body is not standing any more) and
    // the only one that says which rows to repeat while it falls.
    object.anims[3].timeline = vec![
        (0, 100, true),
        (0, 500, true),
        (1, 600, true),
        (2, 600, true),
        (3, 600, true),
        (4, 600, true),
        (5, 600, true),
        (6, 600, true),
        (7, 500, true),
        (7, 100, true),
        (8, 400, true),
        (9, 400, true),
        (10, 400, true),
        (11, 400, true),
    ];
    object.anims[3].loops = vec![(13, 10)];
    object.anims[3].physics = Some(ObjectPhysics { accel: [0.0, 0.0], cap: [20.0, 30.0], gravity: [0.0, 70.0] });
    object.anims[3].launch = (1..=8).map(|row| (row, 0.0, -70.0)).collect();
    object
}

fn flat() -> Terrain {
    // The real ZARIA start ground sits at y≈681 for these placements
    // (`pos.top + rest-frame height`): spawn exactly on the surface.
    Terrain::from_polylines(&[vec![PointI32 { left: 0, top: 681 }, PointI32 { left: 900, top: 681 }]], 700.0)
}

fn spawn() -> Creature {
    Creature::from_placed(0, &worm(), FRAME, Tunables::default(), None, None).expect("worm is an actor")
}

/// The ZARIA.02 sentry, as its records write it: `SNAKE.MOV`
/// `[A_RUN]` is `BY_TIME F=0,0 T=0,0` — a station-keeping coil, 11
/// rows at 400 ms — and `[A_ATAK]` arms `ATC_ON` on row 4 and
/// `ATC_OFF` on row 8 of ten 200…400 ms rows. `ZWIERZ2.DES` gives it
/// `scope=100`, `energy=60`, `damage=10`, and degenerate
/// `bounds=1190,1190`: its post, not a strip.
fn sentry() -> PlacedObject {
    let mut snake = worm();
    snake.kind = "SNAKE".into();
    snake.pos = PointI32 { left: 1190, top: 650 };
    // The authored physics: `F=0,0 T=0,0 G=0,100` — no locomotion.
    snake.physics = Some(ObjectPhysics { accel: [0.0, 0.0], cap: [0.0, 0.0], gravity: [0.0, 100.0] });
    snake.bounds = Some([1190, 1190]);
    snake.scope = vec![100];
    snake.damage = Some(10);
    snake.energy = Some(60);
    // The authored strike window: rows 4…8 (0-based 3…7) of a
    // ten-row state.
    if let Some(atak) = snake.anims.iter_mut().find(|anim| anim.state == "A_ATAK") {
        atak.timeline = (0..10).map(|frame_index| (frame_index as usize, 400, true)).collect();
        atak.atc = vec![(3, 7)];
    }
    snake
}

/// RAN.01's vulture, as its records write it: `ptaki.des` places
/// `SEP_RAN,dummy,sep_old.mov,14800,230` with `damage=20` and no box;
/// `sep_old.mov` sits (`[A_STAY] F=110,0 T=40,10 DANGER`) and takes to
/// the air through states named in the flight word. The level's sky is
/// the span its `sufity=` record authors — `ran.suf` covers 20..28820
/// (the RAN.01 census answer 4: the medium is its bounds, the same
/// thing the pond already gives a swimmer; the engine invents no
/// patrol of its own).
fn vulture() -> PlacedObject {
    let mut bird = worm();
    bird.kind = "SEP_RAN".into();
    bird.pos = PointI32 { left: 14800, top: 230 };
    bird.bounds = None;
    bird.physics = Some(ObjectPhysics { accel: [110.0, 0.0], cap: [40.0, 10.0], gravity: [0.0, 0.0] });
    bird.damage = Some(20);
    // `sep_old.mov` has no strike window: it sits and takes to the air.
    if let Some(run) = bird.anims.iter_mut().find(|anim| anim.state == "A_RUN") {
        run.state = "A_STAY".into();
    }
    if let Some(atak) = bird.anims.iter_mut().find(|anim| anim.state == "A_ATAK") {
        atak.state = "A_FLY_L".into();
        atak.atc = Vec::new();
    }
    bird
}

/// RAN.01's birds, as `ptaki.des` GENERATES them: a `GEN_RAN` header
/// (`x_start=0, x_end=12250`, `time_no_move`, `time_relax`, `time_rand`,
/// `offset`, `direction` — fields nothing downstream of the cook reads,
/// the film reading §C2) over a member `GPTAK_RA,ptak1.mov` with
/// `damage=20` and physics `T=5,5 G=20,0`. THE FLOCK STREAM (the user,
/// 2026-12-07, eighth word): these birds cross the view WEST at
/// `FLOCK_BIRD_SPEED` — a stated 5 px/s is a bird that stays in place,
/// which is what that word refused, and the constant cites it — they are
/// gone past its left edge, and their next pass is drawn, not scheduled.
/// The push (the stated 20), the height, the damage and the states stay
/// the record's.
fn generator_bird() -> PlacedObject {
    let mut bird = worm();
    bird.kind = "GPTAK_RA".into();
    bird.pos = PointI32 { left: 60, top: 200 };
    bird.bounds = Some([0, 12250]);
    bird.physics = Some(ObjectPhysics { accel: [0.0, 0.0], cap: [5.0, 5.0], gravity: [20.0, 0.0] });
    bird.damage = Some(20);
    // …and the generator's word for how far off it ACTS. Every member of
    // `ptaki.des` writes `attack_dist=150` and no `scope=` at all — the
    // shipped manifest says so, and roadmap §C2 names both among the
    // fields the cook drops. The tenth word asked that distance to run
    // (2026-12-07), and `FLOCK_NOTICE_PX` carries it, cited.
    bird.scope = Vec::new();
    bird
}

/// THE EAGLE OF THE FLOCK — the same member, with the art the level's
/// own list named apart: `ptaki.des` gives this one `orzel.mov`, and its
/// sheets arrive as `gptak_ra_orzel1`/`_orzel2`. That name is the only
/// thing that separates it; the engine asks its art, never a kind list.
fn eagle_bird() -> PlacedObject {
    let mut bird = generator_bird();
    bird.anims[0].sheet = "gptak_ra_orzel2".into();
    bird.anims[1].sheet = "gptak_ra_orzel1".into();
    // Mirrors the baked record exactly (ran-01's manifest): `A_RUN1`
    // sits between the two, on `gptak_ra_orzel1` — the straight
    // flight of the hunt's second phase (the twenty-fifth word).
    let mut run1 = bird.anims[0].clone();
    run1.state = "A_RUN1".into();
    run1.sheet = "gptak_ra_orzel1".into();
    bird.anims.insert(1, run1);
    bird
}

/// The flow call as `World::step_bodies` asks it: before the step, at
/// this frame's edges, from this run's numbers and chance. A test that
/// drives the stream keeps ONE `FlockDraw` for its run, exactly as the
/// world does.
fn flow(flock: &mut [Creature], view: (f32, f32), draw: &mut creatures::FlockDraw) {
    let (left, right) = view;
    creatures::keep_the_flock_in_the_view(
        flock,
        (left, right, 0.0, 960.0),
        28_880.0,
        PHYS_DT,
        &Tunables::default(),
        draw,
    );
}

/// The cooked level, read the way the game reads it: a crown's
/// contract is its own record, not this engine's invention, so the
/// test reads that record off the shipped bundle.
fn zaria() -> Manifest {
    crate::level::cached_manifest("zaria-01")
}

/// ZARIA.02 the same way — the census level (docs/roadmap/v0.3-0.9.md
/// §CENSUS, ZARIA.02): twelve animals named by `ZWIERZ2.DES`, and the
/// acceptance line requires all twelve alive and shaped as their
/// records describe.
fn zaria02() -> Manifest {
    crate::level::cached_manifest("zaria-02")
}

/// RAN.01 the way the game reads it — the bundle the cook carries, with
/// its five `GPTAK_RA` flock birds and the one `SEP_RAN` the level
/// places itself.
fn ran() -> Manifest {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
    let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
    ron::from_str(&text).expect("parse manifest.ron")
}

/// Builds the first animal of a kind from a shipped bundle exactly as the
/// game does at level start — its own rest frame sizes it, the level's
/// own ground catches it — so a pin can ask what the engine makes of a
/// record rather than what this file says about one.
fn built_animal(manifest: &Manifest, kind: &str) -> Creature {
    let world_height = manifest.level.world_size.height as f32;
    let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
    let (frame_index, object) = manifest
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| object.kind == kind)
        .unwrap_or_else(|| panic!("the level places a {kind}"));
    let run = object.anims.iter().position(|anim| anim.state == "A_RUN").expect("the animal has its moving state");
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == object.anims[run].sheet).expect("its art is baked");
    let rest = &sheet.frames[rest_frame(object)];
    let mut animal = Creature::from_placed(
        frame_index,
        object,
        (rest.width as i32, rest.height as i32),
        Tunables::default(),
        None,
        None,
    )
    .expect("the animal is an actor");
    creatures::catch_in_the_ground(&mut animal, &terrain);
    animal
}
