//! The pins beside `harpoon.rs`: what the bullet kit draws, the line a
//! pose names, where a bolt is met and what it answers there, and the
//! ENA.03 set piece walked end to end.
use super::*;
use crate::lion::{BODY_HALF, BODY_TOP};
use crate::terrain::{Terrain, Wall};
use crate::{creatures, present};
use ll_format::manifest::Manifest;
use ll_format::manifest::PointI32;
use std::path::Path;

fn pt(across: i32, line: i32) -> PointI32 {
    PointI32 { left: across, top: line }
}

/// The bundle, held for a physics question with no picture in it:
/// the manifest and empty texture maps — `step_bolts` asks the
/// manifest's world size and the animals' records, never pixels,
/// so this is enough (`thrown`'s fixture of the same shape).
fn level_records(slug: &str) -> LevelAssets {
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
        painted_ground: Default::default(),
    }
}

/// THE UNCLAIMED KIT, NAMED BY THE SAME WORD THE POSES' SOUND IS:
/// ENA carries `pocisk_harpun` unclaimed and `harpun.wav` as the
/// sound every pose asks (census answer 5) — the role search
/// finds one from the other. No sample word, no kit. And each
/// direction draws the kit frame that points its line: horizontal,
/// diagonal, straight down — the three frames the sheet measures
/// 12×5, 12×13, 6×13, the law stated at `bullet_picture`.
#[test]
fn the_bullet_kit_is_named_by_the_word_the_poses_sound_is_and_its_frame_by_the_axis() {
    let level = level_records("ena-03");
    assert_eq!(find_bullet_art(&level, Some(3)).as_deref(), Some("pocisk_harpun"));
    assert_eq!(
        find_bullet_art(&level, Some(3)).as_deref().and_then(|name| {
            level.manifest.unclaimed.iter().find(|sheet| sheet.name == name).map(|sheet| {
                (
                    sheet.frames[0].width,
                    sheet.frames[0].height,
                    sheet.frames[1].width,
                    sheet.frames[1].height,
                    sheet.frames[2].width,
                    sheet.frames[2].height,
                )
            })
        }),
        Some((12, 5, 12, 13, 6, 13)),
        "the kit the census names: a horizontal bar, an up-forward diagonal and a down-forward diagonal"
    );
    assert_eq!(find_bullet_art(&level, None), None, "no ask word, no kit named");
    assert_eq!(
        (0, false),
        bullet_picture(ShotAxis::Across(Facing::Right)),
        "a straight shot draws the level bar unmirrored"
    );
    assert_eq!((0, true), bullet_picture(ShotAxis::Across(Facing::Left)), "the same bar, flipped, going the other way");
    assert_eq!(
        (1, false),
        bullet_picture(ShotAxis::Up(Facing::Right)),
        "the up shot draws the diagonal frame pointing up-forward"
    );
    assert_eq!((1, true), bullet_picture(ShotAxis::Up(Facing::Left)), "flipped for the side he faces");
    assert_eq!(
        (2, false),
        bullet_picture(ShotAxis::Down(Facing::Right)),
        "the down shot draws the diagonal frame pointing down-forward"
    );
    assert_eq!(
        (2, true),
        bullet_picture(ShotAxis::Down(Facing::Left)),
        "and the same diagonal flipped for the other side"
    );
}

/// THE LINE THE POSE ASKS, AND NOTHING ELSE: a straight line at the
/// engine's constant, no gravity — every physics pair of this level's
/// own records writes `G=0,0` (the module header). The forward pose
/// flies the facing, the up pose the tilt at the picture's 45° — the
/// line the pose art and the bullet kit draw, which the owner's one
/// 2026-12-16 sitting lowered to 25° and asked back the same day —
/// and the down pose the same tilt below it (the owner's
/// rulings of 2026-12-15, docs/JOURNAL.md, the second correcting the
/// first); the speed holds along the line, not per axis. WHERE the launch
/// stands is a separate law and has its own pin —
/// `lion::tests::the_bolt_leaves_the_picture_the_pose_draws` — so
/// these asks pass `muzzle: None`, the fallback that stands at the
/// BODY's own numbers (its forward edge and its middle, the same point
/// for every axis), and read the flight from there.
fn step_bolts_in(
    bolts: &mut Vec<Bolt>,
    creatures: &mut [crate::creatures::Creature],
    gadgets: &mut [crate::gadgets::Gadget],
    env: &BoltStepEnv<'_>,
) {
    step_bolts(bolts, &mut BoltTargets { creatures, gadgets }, env);
}

#[test]
fn the_bolt_flys_the_straight_line_the_pose_named_and_nothing_pulls_it_down() {
    let level = level_records("ena-03");
    let props = Tunables::default();
    let terrain = Terrain::from_polylines(&[vec![pt(0, 1000), pt(6000, 1000)]], 1074.0);
    let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &[], view_left: 0.0, props: &props };
    let lion = Lion::new(100.0, 500.0, props);
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, 7, &props)];
    let (x0, line0, axis) = bolts[0].pose();
    assert_eq!(axis, ShotAxis::Across(Facing::Right), "out along the facing, at the muzzle line");
    assert_eq!((x0, line0), (100.0 + BODY_HALF, 500.0 - BODY_TOP / 2.0));
    for tick in 1..=24 {
        step_bolts_in(&mut bolts, &mut [], &mut [], &env);
        let (x, line, axis) = bolts[0].pose();
        assert_eq!(axis, ShotAxis::Across(Facing::Right), "still the same straight line");
        assert!(line == line0, "nothing pulls it down: tick {tick} still at {line0}");
        let expected = x0 + props.harpoon_speed * PHYS_DT * tick as f32;
        assert!((x - expected).abs() < 0.01, "the engine's own pace, tick on tick: {x} vs {expected}");
    }
    assert_eq!(bolts.len(), 1, "the guard is not spent and it meets nothing");

    // The tilt pair: the picture's 45°, the line the pose art points
    // its tool and the kit draws its diagonals at — the owner's ask of
    // 2026-12-16 back to it after one sitting at 25°. The line runs
    // AND rises, leg for equal leg,
    // and the speed is kept ALONG the line — the same distance a
    // forward bolt covers.
    let mut up = vec![Bolt::launch(&lion, ShotAxis::Up(Facing::Right), None, 8, &props)];
    for _ in 0..12 {
        step_bolts_in(&mut up, &mut [], &mut [], &env);
    }
    let (x, line, axis) = up[0].pose();
    assert_eq!(axis, ShotAxis::Up(Facing::Right), "the ask, drawn and asked alike, is the tilt toward the facing");
    let (run, rise) = (x - x0, line0 - line);
    assert!(run > 0.0 && rise > 0.0, "up-forward, as the pose's picture points it");
    assert!((rise - run).abs() < 0.01, "the picture's 45°, leg for equal leg: run {run}, rise {rise}");
    let along = (run * run + rise * rise).sqrt();
    let expected = props.harpoon_speed * PHYS_DT * 12.0;
    assert!((along - expected).abs() < 0.01, "the speed holds along the line, not per axis: {along} vs {expected}");

    // And the DOWN tilt: the same 45° below the horizontal, the
    // owner's follow-up of 2026-12-15 refusing the straight-down
    // line this engine first drew (docs/JOURNAL.md) — the kit's
    // third picture is the same ask, a down-forward diagonal. It
    // launches off the lion's side like the other asks, running one
    // leg and falling the equal one.
    let mut down = vec![Bolt::launch(&lion, ShotAxis::Down(Facing::Left), None, 9, &props)];
    let (dx0, dline0) = {
        let (x, line, _) = down[0].pose();
        (x, line)
    };
    for _ in 0..12 {
        step_bolts_in(&mut down, &mut [], &mut [], &env);
    }
    let (x, line, axis) = down[0].pose();
    assert_eq!(axis, ShotAxis::Down(Facing::Left));
    assert!(line - dline0 > 0.0, "down");
    let (drift, fall) = (dx0 - x, line - dline0);
    assert!(drift > 0.0, "and toward the side he faces: {drift}");
    assert!((fall - drift).abs() < 0.01, "the same 45° below the up line, leg for equal leg: {drift} vs {fall}");
    let along = (drift * drift + fall * fall).sqrt();
    let expected = props.harpoon_speed * PHYS_DT * 12.0;
    assert!((along - expected).abs() < 0.01, "the speed holds along the line: {along} vs {expected}");
}

/// THE THROW'S OWN ENDS, in the throw's own order: it ends when
/// it meets a `blokady=` face, the level's ground going down, its
/// `sufity=` roof going up, or the map's edge — and after the
/// guard when it meets nothing. Each end asked on its own, with
/// nothing else near.
#[test]
fn the_bolt_ends_at_the_face_ground_roof_edge_or_guard_it_meets() {
    let level = level_records("ena-03");
    let props = Tunables::default();
    let open = || Terrain::from_polylines(&[], 1074.0);

    // A face: the swept ask the walk and the swim ask, at the
    // bolt's band.
    let mut walled = open();
    let line = 500.0 - BODY_TOP / 2.0;
    walled.add_walls(&[Wall { face: 300.0, top: line - 40.0, bottom: line + 40.0 }]);
    let lion = Lion::new(100.0, 500.0, props);
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, 7, &props)];
    let walled_env = BoltStepEnv { level: &level, terrain: &walled, roofs: &[], view_left: 0.0, props: &props };
    let mut ticks = 0;
    while !bolts.is_empty() && ticks < 100 {
        step_bolts_in(&mut bolts, &mut [], &mut [], &walled_env);
        ticks += 1;
    }
    assert!(bolts.is_empty() && ticks < 100, "a face stops it");
    let stopped = 100.0 + BODY_HALF + props.harpoon_speed * PHYS_DT * (ticks - 1) as f32;
    assert!(stopped <= 300.0 + 1.0, "stopped AT the face, not through it: {stopped}");

    // The ground going down and the roof going up. (The ground
    // line sits INSIDE the map: ENA's own frame bottoms at its
    // stated height, and a line below the frame would answer as
    // the edge, not the ground.)
    let ground = Terrain::from_polylines(&[vec![pt(0, 550), pt(4000, 550)]], 1074.0);
    let ground_env = BoltStepEnv { level: &level, terrain: &ground, roofs: &[], view_left: 0.0, props: &props };
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Down(Facing::Right), None, 7, &props)];
    let mut fell = 0.0;
    while !bolts.is_empty() {
        fell = bolts[0].pose().1;
        step_bolts_in(&mut bolts, &mut [], &mut [], &ground_env);
    }
    assert!(fell > 540.0 && fell < 555.0, "the ground took it at its line: {fell}");
    let open_terrain = open();
    let roof_env = BoltStepEnv {
        level: &level,
        terrain: &open_terrain,
        roofs: &[(50.0, 900.0, 300.0)],
        view_left: 0.0,
        props: &props,
    };
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Up(Facing::Right), None, 7, &props)];
    let mut ticks = 0;
    while !bolts.is_empty() && ticks < 100 {
        step_bolts_in(&mut bolts, &mut [], &mut [], &roof_env);
        ticks += 1;
    }
    assert!(bolts.is_empty() && ticks < 100, "the `sufity=` roof took the tilted line going up");

    // The map's edge: a leftward bolt from its first pixel.
    let open_env = BoltStepEnv { level: &level, terrain: &open_terrain, roofs: &[], view_left: 0.0, props: &props };
    let at_edge = Lion::new(BODY_HALF + 1.0, 500.0, props);
    let mut bolts = vec![Bolt::launch(&at_edge, ShotAxis::Across(Facing::Left), None, 7, &props)];
    step_bolts_in(&mut bolts, &mut [], &mut [], &open_env);
    assert!(bolts.is_empty(), "what leaves the map is gone, as every thrown body's law says");

    // The range guard: nothing met, the owner's limited range spent
    // (the same 2026-12-15 ruling that the harpoon must be limited).
    let guarded = Tunables { harpoon_range_px: 100.0, ..Tunables::default() };
    let guarded_env =
        BoltStepEnv { level: &level, terrain: &open_terrain, roofs: &[], view_left: 0.0, props: &guarded };
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, 7, &guarded)];
    let mut ticks = 0;
    while !bolts.is_empty() && ticks < 40 {
        step_bolts_in(&mut bolts, &mut [], &mut [], &guarded_env);
        ticks += 1;
    }
    let expected = (100.0 / (guarded.harpoon_speed * PHYS_DT)).floor() as usize + 1;
    assert_eq!(ticks, expected, "100 px of range, no arc, no second life: {ticks}");
}

/// WHAT IT COSTS IS THE ANIMAL'S OWN: the bolt reaches a level
/// animal through the one blow law the machete and the fruit use
/// — the authored pay is `lion_contact_damage`, the same a thrown
/// fruit pays — and the meeting spends the bolt. The animal is
/// ENA's own, built from its own record.
#[test]
fn the_bolt_reaches_a_levels_own_animal_once_and_pays_its_authored_energy() {
    let level = level_records("ena-03");
    let props = Tunables::default();
    let index = level
        .manifest
        .objects
        .iter()
        .position(|object| object.kind.to_ascii_lowercase().contains("krab"))
        .expect("ENA places its crabs (the census names them)");
    let object = &level.manifest.objects[index];
    let anim_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
    let frame = present::sheet_frame(&level, &object.anims[anim_index].sheet, creatures::rest_frame(object))
        .expect("the animal's own rest frame is in the bundle");
    let mut animal = creatures::Creature::from_placed(index, object, present::frame_body(frame), props, None, None)
        .expect("the level's own animal stands");
    let (left, top, right, bottom) = animal.body_box();
    assert!(left < right && top < bottom);

    // The lion stands facing it, muzzle line at the body's middle.
    let lion = Lion::new(left - 80.0 - BODY_HALF, (top + bottom) / 2.0 + BODY_TOP / 2.0, props);
    let terrain = Terrain::from_polylines(&[], 1074.0);
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, 7, &props)];
    let before = animal.hp();
    let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &[], view_left: 0.0, props: &props };
    let mut ticks = 0;
    while !bolts.is_empty() && ticks < 200 {
        step_bolts_in(&mut bolts, std::slice::from_mut(&mut animal), &mut [], &env);
        ticks += 1;
    }
    assert!(bolts.is_empty() && ticks < 200, "the bolt met what it was aimed at");
    assert_eq!(
        before - animal.hp(),
        props.lion_contact_damage,
        "one hit, the pay the machete and the fruit pay — no invented bolt damage"
    );
}

/// THE WALL ANSWERS ONLY ITS MARK. A bolt along a line the marked
/// place does not stand on is spent at the rock's face and asks the
/// wall NOTHING — no stage, no state, no crumble (the owner's
/// follow-up at the set piece, 2026-12-15, docs/JOURNAL.md: the
/// wall is destroyed only by shots at the round target). Measured
/// at the wall's own high face, above where the target's plate is
/// painted — and the marked place now reaches from the plate's line
/// down to the wall's foot (the owner's same-day ask that a shot
/// at that part change the state too), so the refusal is the high
/// line ALONE. The same test then asks at the plate's line: the
/// mark walks and the wall's state changes on that same first
/// press — the order `four_bolts_at_the_marked_place_loosen_the_base_-
/// and_bring_the_pile_down` then walks to the rubble, four presses
/// and all.
#[test]
fn a_bolt_outside_the_marked_place_spends_at_the_rock_and_asks_the_wall_nothing() {
    let level = level_records("ena-03");
    let props = Tunables::default();
    let air = crate::level_build::the_air_the_level_authors(&level.manifest);
    let water = crate::level_build::the_water_the_level_authors(&level.manifest);
    let owners = crate::level_build::ownership(&level.manifest.objects, air, water);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, props);
    let mut terrain =
        Terrain::from_polylines(&level.manifest.ground.polylines, level.manifest.level.world_size.height as f32);
    crate::gadgets::arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let rock = gadgets
        .iter()
        .position(|gadget| level.manifest.objects[gadget.src_index].kind.eq_ignore_ascii_case("SKALA"))
        .expect("the level places its wall");
    let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &[], view_left: 0.0, props: &props };
    let fly = |lion: &Lion, gadgets: &mut [crate::gadgets::Gadget]| {
        let mut bolts = vec![Bolt::launch(lion, ShotAxis::Across(Facing::Right), None, 7, &props)];
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 400 {
            step_bolts_in(&mut bolts, &mut [], gadgets, &env);
            ticks += 1;
        }
        ticks < 400
    };

    // High on the rock, where no plate is painted: the wall keeps
    // its gate and its state. (The line is the picture's own
    // muzzle at foot 240, inside the drawn column's rows and far
    // outside the target's.)
    let high = Lion::new(1500.0, 240.0, props);
    assert!(fly(&high, &mut gadgets), "the high bolt is spent at the face");
    assert!(gadgets[rock].held() && gadgets[rock].state_index() == 0, "the rock asks nothing outside its mark");

    // And the marked place still asks. The plate's own line first:
    // the mark answers and the wall's gate opens on the SAME press —
    // the owner's ask of 2026-12-15 that the first shot change the
    // wall's state (docs/JOURNAL.md), against the first reading
    // where the wall waited behind the mark for its own next bolt.
    let target = gadgets
        .iter()
        .position(|gadget| level.manifest.objects[gadget.src_index].kind.eq_ignore_ascii_case("SKALA_A"))
        .expect("the level marks its target");
    let at_mark = Lion::new(1500.0, 500.0, props);
    assert!(fly(&at_mark, &mut gadgets), "the bolt at the mark flies");
    assert_ne!(gadgets[target].state_index(), 0, "the marked place asks its mark as ever");
    assert!(
        !gadgets[rock].held(),
        "…and the SAME press answers the wall's gate: it leaves its wait and its rows run from that press (the owner's ask of 2026-12-15, docs/JOURNAL.md)"
    );
}

/// THE MARKED PLACE, MEASURED: the zone is the plate's first-state
/// picture widened to the wall's own drawn column — the owner's ask
/// at the set piece that a shot at the band under and beside the
/// plate changes the wall's state too (2026-12-15, docs/JOURNAL.md),
/// against this function's first reading of the plate's box alone.
/// The numbers are the shipped bundle's own: the plate at
/// x=1 807…1 901, the column's faces at x=1 563 (the `RBLOK` stair
/// the level stands in front of the wall — `stair_west_line`) and
/// x=1 945, its foot at y=525, and the top the plate's line grown
/// by a body half — the shot line a body level with the plate throws
/// at (measured 2026-12-15, `wall_mark_zones`).
#[test]
fn the_marked_place_is_the_plate_widened_to_the_walls_own_column() {
    let level = level_records("ena-03");
    let zones = wall_mark_zones(&level, &level.manifest.objects);
    assert_eq!(
        zones.iter().map(|(_, zone)| *zone).collect::<Vec<_>>(),
        vec![(1_563.0, 422.0, 1_945.0, 525.0)],
        "one zone, the plate's shot line to the wall's foot, the column's full width"
    );
    assert_eq!(
        level.manifest.objects[zones[0].0].kind.as_str(),
        "SKALA_A",
        "…and it is carried by the level's one marked target"
    );
}

/// Walk every machine's rows one engine tick at a time — the same
/// calls the live world makes, in its order — until the asked word
/// holds. Each test names its own wait; the walk is one law.
fn walk_the_machines(
    level: &LevelAssets,
    gadgets: &mut [crate::gadgets::Gadget],
    terrain: &mut Terrain,
    asked: &dyn Fn(&[crate::gadgets::Gadget]) -> bool,
) {
    for _ in 0..4_000 {
        for gadget in gadgets.iter_mut() {
            let object = &level.manifest.objects[gadget.src_index];
            let was = object.anims[gadget.state_index()].state.clone();
            gadget.step(object, PHYS_DT);
            crate::gadgets::reface_wall(gadget, &was, object, level, terrain);
        }
        if asked(gadgets) {
            return;
        }
    }
}

/// The state one machine of this level stands in, by NAME — asked of the
/// level's own records, which is the list the machine indexes into.
fn state_of(level: &LevelAssets, walked: &[crate::gadgets::Gadget], which: usize) -> String {
    level.manifest.objects[walked[which].src_index].anims[walked[which].state_index()].state.clone()
}

/// The moment this set piece waits again between presses. At the load the
/// walk stops at once: the wall stands parked behind its own gate word,
/// which is what `gadgets::tests::the_wall_answers_the_bolt_and_never_the_lions_body`
/// pins. After a press, BOTH machines have to have reached the next place
/// they wait — the mark out of the level (`gone`), and the wall parked at
/// the row the last press left it at (`wall_park_holds`; or already
/// rubble, once its hand-off has been taken, which is the last press's
/// walk).
fn wall_waits_again(
    level: &LevelAssets,
    walked: &[crate::gadgets::Gadget],
    rock: usize,
    mark: usize,
    first_press: bool,
) -> bool {
    first_press
        || (walked[mark].gone() && (walked[rock].wall_park_holds() || state_of(level, walked, rock) == "A_IDLE"))
}

/// What the wall looks like when a press between the first and the last
/// has been answered: still STANDING, parked at the next row of its own
/// cycle, the base slab out one step further. `frames` is the row →
/// frame list of that cycle, which this record writes in order (the
/// measurement is at the test).
fn assert_stands_loosening(
    level: &LevelAssets,
    walked: &[crate::gadgets::Gadget],
    rock: usize,
    press: usize,
    frames: &[usize],
) {
    assert_eq!(
        state_of(level, walked, rock),
        "A_RUN",
        "press {press} finds the wall still standing — the taps walk its own cycle, and the tower only breaks at the first row of `A_DESTROY`, which no press before the last reaches (the owner's correction at this wall of 2026-12-15, docs/JOURNAL.md)"
    );
    assert!(walked[rock].wall_park_holds(), "press {press} is the ask that park waits for");
    let rock_object = &level.manifest.objects[walked[rock].src_index];
    assert_eq!(
        walked[rock].current_frame(rock_object).0,
        frames[press - 2],
        "press {} stands the wall at frame {} of its own cycle: the base slab out a little further than the last press, the tower above it unmoved",
        press,
        frames[press - 2],
    );
}

/// What the machines look like the instant a press has been answered: the
/// mark's line walked and the wall's own cycle answering from the SAME
/// press — and the fourth press leaving nothing between the wall and the
/// hand-off the record wrote.
fn assert_answered(level: &LevelAssets, walked: &[crate::gadgets::Gadget], rock: usize, mark: usize, press: u32) {
    if press == 1 {
        assert_ne!(state_of(level, walked, mark), "A_RUN1", "the first press walked the target's first keyed line");
        assert!(
            !walked[rock].held(),
            "…and the SAME press answered the wall's gate too — its own cycle answers from this press, not from a later one (the owner's ask of 2026-12-15, docs/JOURNAL.md)"
        );
    }
    if press == 4 {
        assert!(
            !walked[rock].wall_park_holds(),
            "the fourth press leaves nothing between the wall and its fall: the hand-off the record wrote is what comes next"
        );
    }
}

/// THE WALL LOOSENS ONE ROW PER PRESS AND THE FOURTH PRESS BRINGS THE
/// PILE DOWN, ON THE LEVEL'S OWN RECORDS (the owner's count and his
/// correction at the set piece, 2026-12-15, and his count lowered by one
/// on 2026-12-16): the first
/// press walks the mark's keyed line AND answers the wall's gate, presses
/// two and three take the next row of the wall's own standing cycle
/// each — the base slab out a little further, the tower standing — and
/// the fourth takes the record's hand-off, after which its crumble rows
/// run whole. Between presses the machines are walked to the moment they
/// wait again — the wall parks behind its `WAIT K_GEN1` at the load
/// and, once a bolt has met it, waits at its PARK
/// (`wall_park_holds`: the park never sets `held`, it is its own flag).
/// CITED AS CHANGED: this walked `gadgets[target].held()` between
/// presses before the mark's flash law of the same day, which leaves the
/// mark never held.
#[test]
// One live recipe on the shipped bundle — the level loaded, four
// bolts walked at the mark, the wall loosened one row per press and
// brought down by the fourth.
// Splitting it would move the bolts away from the level they cite.
fn four_bolts_at_the_marked_place_loosen_the_base_and_bring_the_pile_down() {
    let level = level_records("ena-03");
    let props = Tunables::default();
    let air = crate::level_build::the_air_the_level_authors(&level.manifest);
    let water = crate::level_build::the_water_the_level_authors(&level.manifest);
    let owners = crate::level_build::ownership(&level.manifest.objects, air, water);
    let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, props);
    assert_eq!(
        gadgets.len(),
        3,
        "the wall, its marked target, and the mount the C4 law claims (it answers no bolt — `answer_shot` refuses it — so the four-press line runs unchanged), and no other placement of this level"
    );
    let mut terrain =
        Terrain::from_polylines(&level.manifest.ground.polylines, level.manifest.level.world_size.height as f32);
    crate::gadgets::arm_the_wall_faces(&mut gadgets, &owners, &level, &mut terrain);
    let which = |kind: &str| {
        gadgets
            .iter()
            .position(|gadget| level.manifest.objects[gadget.src_index].kind.eq_ignore_ascii_case(kind))
            .expect("the level places its set piece")
    };
    let (rock, target) = (which("SKALA"), which("SKALA_A"));
    // One bolt, fired and followed to its end. The engine's order:
    // `step_bolts` asks, `tick_gadgets` walks the rows — here both
    // are walked by hand, the same calls in the same order.
    let lion = Lion::new(1500.0, 500.0, props);
    // The frames the owner's first presses park the wall at, asked
    // of its own standing cycle: the first row whose picture moves the
    // base slab, then the NEXT moving row at every press, in order
    // (rows 2, 3 and 4, `loosen_row` one frame per tap — the owner's
    // reading of 2026-12-16). This record's
    // `A_RUN` rows name frames 0..6 in order, so the row IS the frame
    // the wall stands at (measured over `skala_0001` on 2026-12-15:
    // frames 0-1 are the wall intact, frames 2…6 work the base slab out
    // while the tower stands, frame 7 is where the tower breaks).
    let loosen_frames = [2usize, 3, 4];
    for id in 1..=4u32 {
        walk_the_machines(&level, &mut gadgets, &mut terrain, &|walked| {
            wall_waits_again(&level, walked, rock, target, id == 1)
        });
        if id >= 2 {
            assert!(gadgets[target].gone(), "the mark retired at its one line's end — the walk above walked it");
        }
        if (2..=3).contains(&id) {
            assert_stands_loosening(&level, &gadgets, rock, id as usize, &loosen_frames);
        }
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, id, &props)];
        let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &[], view_left: 0.0, props: &props };
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 400 {
            step_bolts_in(&mut bolts, &mut [], &mut gadgets, &env);
            ticks += 1;
        }
        assert!(ticks < 400, "bolt {id} ended, as every meet does");
        assert_answered(&level, &gadgets, rock, target, id);
    }

    // The fourth press's hand-off, then the record's crumble whole —
    // rows, faces and all.
    let saw_the_whole_fall = std::cell::Cell::new(false);
    walk_the_machines(&level, &mut gadgets, &mut terrain, &|walked| {
        saw_the_whole_fall.set(saw_the_whole_fall.get() || state_of(&level, walked, rock) == "A_DESTROY");
        state_of(&level, walked, rock) == "A_IDLE"
    });
    assert!(
        saw_the_whole_fall.get(),
        "the fall runs `A_RUN → A_DESTROY` on the record's own edge, with no engine hold cut into its rows (the owner's correction at this wall of 2026-12-15, his count lowered by one on 2026-12-16: only the last press brings the pile down)"
    );
    assert_eq!(state_of(&level, &gadgets, rock), "A_IDLE", "crack → crumble → rubble, the states the record wrote");
    assert_eq!(
        terrain.wall_faces().collect::<Vec<_>>(),
        vec![209.0, 375.0, 1734.0, 1958.0, 1716.0, 2040.0],
        "the coral the owner stood at the opening, armed at the load and untouched by any of this, then the foot stone's two faces in the order the load stands them, then the rubble's — the wall's own faces are gone, x=1734..1958 to the sand is what stands"
    );

    // A bolt along the water line now passes the place entirely:
    // the target answers nothing more, and the rubble's band starts
    // below the line it flies. What ends the bolt is not a face at
    // all but the engine's own range (`harpoon_range_px`, the owner's
    // same-day ruling that the harpoon must have a limited range) —
    // it flies past the wall's columns, over the pile's faces, and
    // drops at the limit.
    let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &[], view_left: 0.0, props: &props };
    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, 9, &props)];
    let mut flown = 0.0;
    for _ in 0..150 {
        step_bolts_in(&mut bolts, &mut [], &mut gadgets, &env);
        if bolts.is_empty() {
            break;
        }
        flown = bolts[0].pose().0;
    }
    let limit = 1_500.0 + BODY_HALF + props.harpoon_range_px;
    assert!(
        bolts.is_empty() && flown > 1_958.0 && flown <= limit + 1.0,
        "nothing in the opened place stops the shot: it clears the foot stone's x=1 958 and ends at its own range, x={flown} ≤ {limit:.0}"
    );
}

/// THE TILT MEETS THE LEVEL'S SURFACES ON BOTH AXES AT ONCE: the
/// tilted line (the picture's 45°, asked back on 2026-12-16) runs over a low face
/// in its path — that face stands below the line it crosses at the x
/// it meets — and the roof span closes its climb. Cited against the
/// law this replaces (the axis-aware ask of 2026-12-14, which existed
/// only because a straight-up bolt crossed no face): the tilt line
/// sweeps both axes, so both are asked, and the surfaces answer where
/// the drawn bar of the bolt is.
#[test]
fn ena_tilted_bolt_runs_over_a_low_face_and_ends_at_the_roof_span() {
    let level = level_records("ena-03");
    let props = Tunables::default();
    let mut terrain = Terrain::from_polylines(&[], 1074.0);
    // A low face stands in the firing column: the tilted line is
    // above its top edge at the x it crosses, and the roof closes its
    // climb.
    terrain.add_walls(&[crate::terrain::Wall { face: 640.0, top: 500.0, bottom: 1000.0 }]);
    let roofs = [(400.0_f32, 900.0_f32, 320.0_f32)];
    let lion = Lion::new(500.0, 480.0, props);
    let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &roofs, view_left: 0.0, props: &props };

    let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Up(Facing::Right), None, 1, &props)];
    let mut highest_y = f32::INFINITY;
    let mut ticks = 0;
    while !bolts.is_empty() && ticks < 200 {
        step_bolts_in(&mut bolts, &mut [], &mut [], &env);
        if let Some(bolt) = bolts.first() {
            highest_y = highest_y.min(bolt.pose().1);
        }
        ticks += 1;
    }
    assert!(
        bolts.is_empty() && ticks > 1 && ticks < 200,
        "the tilt line climbs clean and ends at the roof (ticks={ticks})"
    );
    assert!(highest_y >= 320.0, "bolt must stop at roof y=320, not tunnel past it (highest_y={highest_y})");
}
