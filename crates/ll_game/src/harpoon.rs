//! The body a fire pose throws: a bolt flying the straight line the
//! pose's name says — the only thrown body in this engine that no
//! record places.
//!
//! THE RECORD'S ABSENCE, NAMED (the census's answer 5 on the bullet
//! art, confirmed 2026-12-06, and the v0.4 order's C2): ENA.03 states
//! the throw — the five poses, `harpun.wav` on their first row, and
//! the bullet's own art carried unclaimed as `pocisk_harpun` ("the
//! bullet art no record word reaches", the census) — but it states no
//! flying body: no `POCISK` placement, no `launch` word, no `F` pair.
//! Every other thrown body this engine runs is a level's own record
//! ([`crate::thrown`] — the fruit, the egg); this one has none, so
//! its numbers are the engine's, cited at the constants here in the
//! same grammar the swim gait's and the ride's vertical boost use:
//! the record's word kept for everything it does say — the shot's
//! MOMENT is the pose's own row zero, its SOUND is the pose's own
//! `sample=` row, its DIRECTION is the pose's own name and cross-
//! lines — and the engine's numbers named for what none gives.
//!
//! WHY NO GRAVITY: a body the water carries falls under none — every
//! physics pair of this level's own records writes `G=0,0`, the lion's
//! poses included (docs/engine-conventions.md, §The water that IS the
//! level). The bolt flies the line the pose names and stops at what
//! it meets, with the land throw's ends in the same order (it ends
//! when it meets an animal, when it meets the level's ground, faces
//! or roof, when it leaves the map, or after the guard —
//! `thrown.rs`), and no arc.
//!
//! WHAT IT COSTS is not this module's to invent: the animals pay
//! their authored `energy` through the one blow law the machete and
//! the fruit throw already use (`Creature::hit_by_lion`, one hit per
//! gesture id); the level's bodies — its `blokady=` faces, its
//! ground, its `sufity=` roof — stop it.

use crate::assets::LevelAssets;
use crate::combat::boxes_hit;
use crate::creatures::{LionBlow, Phase};
use crate::lion::{BODY_HALF, BODY_TOP, Facing, Lion, PHYS_DT, ShotAxis};
use crate::tunables::Tunables;

/// How hard the shot goes, px/s. ENGINE LAW at a cited absence: no
/// record states the flight (the module header). The magnitude is set
/// to outrun every body in this level — his own 90 px/s gait, the
/// drifting boxes — at a pace a player can follow across a gap: 8.4 px
/// a physics tick, which cannot carry a level face past a bolt
/// (swept asks aside, `docs/engine-conventions.md`, the tunnelling
/// law). A property (`tunables`, `harpoon_speed`).
pub const HARPOON_SPEED: f32 = 520.0;

/// How long a bolt may fly when it meets nothing, seconds. ENGINE LAW
/// on `thrown::FLIGHT_GUARD`'s grammar — a body whose record states
/// no end needs the engine's. The guard here is the level's own word
/// sized: "narrow passages, moving hazards, and tight gaps" (the
/// second reading of the order, 2026-12-12) — a bolt that has crossed
/// less than a screen (960 px at this speed is 1.5 s) and met nothing
/// was aimed past everything. A property (`tunables`,
/// `harpoon_guard_seconds`).
pub const HARPOON_GUARD_SECONDS: f32 = 1.5;

/// The unclaimed picture this family's bolt draws, found at the load
/// by ROLE and not by a name baked here: the kit's own name names the
/// same thing the poses' sound row names. `pocisk` is this engine's
/// known class-word for a bullet (`thrown.rs`), and ENA's kit is
/// `pocisk_harpun` beside the level's `harpun.wav` — the art and the
/// sound share the record's word for the weapon. A level whose poses
/// name no sample, or carry no such kit, throws an unseen bolt; the
/// load that installed the family says so.
pub fn find_bullet_art(level: &LevelAssets, sound_sample: Option<u32>) -> Option<String> {
    let word = sound_sample
        .and_then(|sample| level.manifest.sounds.get(sample as usize))
        .map(|entry| entry.name.trim_end_matches(".wav").to_owned())?;
    let hit = level.manifest.unclaimed.iter().find(|sheet| {
        let name = sheet.name.to_ascii_lowercase();
        name.contains("pocisk") && name.contains(&word.to_lowercase())
    })?;
    Some(hit.name.clone())
}

/// Which frame of the bullet kit a direction draws: the kit's first
/// frame is the 12×5 horizontal bar, its second the 12×13 vertical.
/// THE ENGINE'S CHOICE, cited: the record says which art and no clock
/// or frame order — the bolt is one moment, not a cycle — so the
/// longest-axis frame of the asked direction is the honest reading.
pub fn bullet_frame(axis: ShotAxis) -> usize {
    match axis {
        ShotAxis::Across(_) => 0,
        ShotAxis::Up | ShotAxis::Down => 1,
    }
}

/// One bolt in the water: its place, the velocity the pose's name
/// said, the id that keeps its hit one hit, and the guard's clock.
#[derive(Clone, Copy, Debug)]
pub struct Bolt {
    centre: f32,
    line: f32,
    vx: f32,
    vy: f32,
    id: u32,
    flown: f32,
}

impl Bolt {
    /// Launch: the body leaves where the pose's name says — along the
    /// facing at the muzzle line, straight up or down from the
    /// middle — at the engine's speed.
    pub fn launch(lion: &Lion, axis: ShotAxis, id: u32, props: &Tunables) -> Self {
        let muzzle = lion.foot_line - BODY_TOP / 2.0;
        let (centre, line, vx, vy) = match axis {
            ShotAxis::Across(Facing::Right) => (lion.centre + BODY_HALF, muzzle, props.harpoon_speed, 0.0),
            ShotAxis::Across(Facing::Left) => (lion.centre - BODY_HALF, muzzle, -props.harpoon_speed, 0.0),
            ShotAxis::Up => (lion.centre, muzzle, 0.0, -props.harpoon_speed),
            ShotAxis::Down => (lion.centre, muzzle, 0.0, props.harpoon_speed),
        };
        Self { centre, line, vx, vy, id, flown: 0.0 }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// Where it is, for the draw: centre, line, and the direction its
    /// velocity says — which frame the kit draws.
    pub fn pose(&self) -> (f32, f32, ShotAxis) {
        let axis = if self.vx != 0.0 {
            ShotAxis::Across(if self.vx > 0.0 { Facing::Right } else { Facing::Left })
        } else if self.vy < 0.0 {
            ShotAxis::Up
        } else {
            ShotAxis::Down
        };
        (self.centre, self.line, axis)
    }

    /// The box it reaches with — the kit's own bar, a few px at
    /// most: the bolt meets what its picture touches.
    pub fn reach(&self) -> (f32, f32, f32, f32) {
        let (centre, line, axis) = self.pose();
        let (half_across, half_down) = match axis {
            ShotAxis::Across(_) => (6.0, 3.0),
            ShotAxis::Up | ShotAxis::Down => (3.0, 6.0),
        };
        (centre - half_across, line - half_down, centre + half_across, line + half_down)
    }

    /// Still flying: the guard not spent and no meeting had.
    fn flying(&self) -> bool {
        self.flown < f32::MAX
    }

    /// The meeting spends the body — the land throw's own law, "it
    /// ends when the body meets what it was thrown at".
    fn spent(&mut self) {
        self.flown = f32::MAX;
    }
}

/// What one physics tick does to the bolts in the water: move, ask
/// what they meet, end what met. The asks in the order `thrown.rs`
/// states its own ends — the animals first (the one blow law the
/// machete and the fruit use; the animal's authored `energy` is the
/// only number it costs), then the level's faces, ground and roof,
/// then the map's edges and the guard.
pub(crate) fn step_bolts(
    bolts: &mut Vec<Bolt>,
    creatures: &mut [crate::creatures::Creature],
    level: &LevelAssets,
    terrain: &crate::terrain::Terrain,
    roofs: &[(f32, f32, f32)],
    view_left: f32,
    props: &Tunables,
) {
    let objects = &level.manifest.objects;
    for bolt in bolts.iter_mut() {
        if !bolt.flying() {
            continue;
        }
        bolt.flown += PHYS_DT;
        let (prev_x, prev_line) = (bolt.centre, bolt.line);
        bolt.centre += bolt.vx * PHYS_DT;
        bolt.line += bolt.vy * PHYS_DT;
        let reach = bolt.reach();
        // An animal in the picture, reached: one hit, the gesture's
        // id keeping it one (`hit_by_lion`'s own law), the force the
        // engine's throw law already carries (`lion_contact_damage`,
        // what the fruit throw pays).
        for creature in creatures.iter_mut() {
            if !creature.in_the_picture(view_left) || creature.phase() == Phase::Dying {
                continue;
            }
            if !boxes_hit(reach, creature.body_box()) {
                continue;
            }
            if creature.hit_by_lion(bolt.id, props.lion_contact_damage, LionBlow::Thrown) {
                log::info!(
                    "the bolt from ({prev_x:.0},{prev_line:.0}) reaches the {} at ({:.0},{:.0}){}",
                    crate::kind_of(objects, creature.src_index),
                    creature.centre,
                    creature.foot_line,
                    if creature.phase() == Phase::Dying { " and it goes down" } else { "" }
                );
                bolt.spent();
            }
        }
        if !bolt.flying() {
            continue;
        }
        // The level's faces, asked of the swept path — the same
        // `wall_ahead` the walk and the swim ask, at the bolt's band.
        if terrain
            .wall_ahead(prev_x, bolt.centre, 1.0, bolt.line - 3.0, bolt.line + 3.0)
            .is_some_and(|face| (bolt.centre - face).abs() < props.harpoon_speed * PHYS_DT + 2.0)
        {
            bolt.spent();
            continue;
        }
        // The level's ground going down and its `sufity=` roof going
        // up — the same records the swimmer is stopped at.
        if bolt.vy > 0.0 && terrain.surface_below(bolt.centre, prev_line, bolt.line).is_some() {
            bolt.spent();
            continue;
        }
        if bolt.vy < 0.0
            && roofs.iter().any(|(left, right, top)| {
                *left <= bolt.centre && *right >= bolt.centre && *top >= bolt.line && *top <= prev_line
            })
        {
            bolt.spent();
            continue;
        }
        // The map's edges and the guard — the throw's own ends.
        let (width, height) = crate::level_build::world_size(level);
        if bolt.centre < 0.0
            || bolt.centre > width
            || bolt.line < 0.0
            || bolt.line > height
            || bolt.flown > props.harpoon_guard_seconds
        {
            bolt.spent();
        }
    }
    bolts.retain(|bolt| bolt.flying());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::{BODY_HALF, BODY_TOP};
    use crate::terrain::{Terrain, Wall};
    use crate::{creatures, present};
    use ll_cook::manifest::Manifest;
    use ll_cook::manifest::PointI32;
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
            plant_throws: Default::default(),
            painted_ground: Default::default(),
        }
    }

    /// THE UNCLAIMED KIT, NAMED BY THE SAME WORD THE POSES' SOUND IS:
    /// ENA carries `pocisk_harpun` unclaimed and `harpun.wav` as the
    /// sound every pose asks (census answer 5) — the role search
    /// finds one from the other. No sample word, no kit. And the
    /// frame the direction draws is the kit's longest-axis one: the
    /// 12×5 bar horizontal, the 12×13 vertical straight up or down.
    #[test]
    fn the_bullet_kit_is_named_by_the_word_the_poses_sound_is_and_its_frame_by_the_axis() {
        let level = level_records("ena-03");
        assert_eq!(find_bullet_art(&level, Some(3)).as_deref(), Some("pocisk_harpun"));
        assert_eq!(
            find_bullet_art(&level, Some(3)).as_deref().and_then(|name| {
                level.manifest.unclaimed.iter().find(|sheet| sheet.name == name).map(|sheet| {
                    (sheet.frames[0].width, sheet.frames[0].height, sheet.frames[1].width, sheet.frames[1].height)
                })
            }),
            Some((12, 5, 12, 13)),
            "the kit the census names: a horizontal bar and a vertical bar"
        );
        assert_eq!(find_bullet_art(&level, None), None, "no ask word, no kit named");
        assert_eq!(bullet_frame(ShotAxis::Across(Facing::Right)), 0);
        assert_eq!(bullet_frame(ShotAxis::Up), 1);
        assert_eq!(bullet_frame(ShotAxis::Down), 1);
    }

    /// THE LINE THE POSE NAMED, AND NOTHING ELSE: a straight line at
    /// the engine's constant, no gravity — every physics pair of this
    /// level's own records writes `G=0,0` (the module header). Each
    /// axis keeps its own line; the velocity never turns.
    #[test]
    fn the_bolt_flys_the_straight_line_the_pose_named_and_nothing_pulls_it_down() {
        let level = level_records("ena-03");
        let props = Tunables::default();
        let terrain = Terrain::from_polylines(&[vec![pt(0, 1000), pt(6000, 1000)]], 1074.0);
        let lion = Lion::new(100.0, 500.0, props);
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), 7, &props)];
        let (x0, line0, axis) = bolts[0].pose();
        assert_eq!(axis, ShotAxis::Across(Facing::Right), "out along the facing, at the muzzle line");
        assert_eq!((x0, line0), (100.0 + BODY_HALF, 500.0 - BODY_TOP / 2.0));
        for tick in 1..=24 {
            step_bolts(&mut bolts, &mut [], &level, &terrain, &[], 0.0, &props);
            let (x, line, axis) = bolts[0].pose();
            assert_eq!(axis, ShotAxis::Across(Facing::Right), "still the same straight line");
            assert!(line == line0, "nothing pulls it down: tick {tick} still at {line0}");
            let expected = x0 + props.harpoon_speed * PHYS_DT * tick as f32;
            assert!((x - expected).abs() < 0.01, "the engine's own pace, tick on tick: {x} vs {expected}");
        }
        assert_eq!(bolts.len(), 1, "the guard is not spent and it meets nothing");

        // Straight up: the line falls and the across holds.
        let mut up = vec![Bolt::launch(&lion, ShotAxis::Up, 8, &props)];
        for _ in 0..12 {
            step_bolts(&mut up, &mut [], &level, &terrain, &[], 0.0, &props);
        }
        let (x, line, axis) = up[0].pose();
        assert_eq!(axis, ShotAxis::Up);
        assert_eq!(x, 100.0);
        assert!(line < line0, "up is up, and only up");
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
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), 7, &props)];
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 100 {
            step_bolts(&mut bolts, &mut [], &level, &walled, &[], 0.0, &props);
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
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Down, 7, &props)];
        let mut fell = 0.0;
        while !bolts.is_empty() {
            fell = bolts[0].pose().1;
            step_bolts(&mut bolts, &mut [], &level, &ground, &[], 0.0, &props);
        }
        assert!(fell > 540.0 && fell < 555.0, "the ground took it at its line: {fell}");
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Up, 7, &props)];
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 100 {
            step_bolts(&mut bolts, &mut [], &level, &open(), &[(50.0, 200.0, 300.0)], 0.0, &props);
            ticks += 1;
        }
        assert!(bolts.is_empty() && ticks < 100, "the `sufity=` roof took it going up");

        // The map's edge: a leftward bolt from its first pixel.
        let at_edge = Lion::new(BODY_HALF + 1.0, 500.0, props);
        let mut bolts = vec![Bolt::launch(&at_edge, ShotAxis::Across(Facing::Left), 7, &props)];
        step_bolts(&mut bolts, &mut [], &level, &open(), &[], 0.0, &props);
        assert!(bolts.is_empty(), "what leaves the map is gone, as every thrown body's law says");

        // The guard: nothing met, a short level-sized guard spent.
        let guarded = Tunables { harpoon_guard_seconds: 0.2, ..Tunables::default() };
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), 7, &guarded)];
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 40 {
            step_bolts(&mut bolts, &mut [], &level, &open(), &[], 0.0, &guarded);
            ticks += 1;
        }
        assert_eq!(ticks, 24, "0.2 s of physics ticks, no arc, no second life: {ticks}");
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
        let mut animal = creatures::Creature::from_placed(index, object, present::frame_body(frame), props, None)
            .expect("the level's own animal stands");
        let (left, top, right, bottom) = animal.body_box();
        assert!(left < right && top < bottom);

        // The lion stands facing it, muzzle line at the body's middle.
        let lion = Lion::new(left - 80.0 - BODY_HALF, (top + bottom) / 2.0 + BODY_TOP / 2.0, props);
        let terrain = Terrain::from_polylines(&[], 1074.0);
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), 7, &props)];
        let before = animal.hp();
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 200 {
            step_bolts(&mut bolts, std::slice::from_mut(&mut animal), &level, &terrain, &[], 0.0, &props);
            ticks += 1;
        }
        assert!(bolts.is_empty() && ticks < 200, "the bolt met what it was aimed at");
        assert_eq!(
            before - animal.hp(),
            props.lion_contact_damage,
            "one hit, the pay the machete and the fruit pay — no invented bolt damage"
        );
    }
}
