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
use crate::lion::{BODY_HALF, BODY_TOP, Facing, Lion, Muzzle, PHYS_DT, ShotAxis};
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
    /// Launch: the body leaves where the POSE'S OWN PICTURE puts its
    /// tool — the point the ask-row frame's ink reaches along the facing
    /// and above the foot line, whichever way that pose's name says the
    /// shot travels (`lion::fire::FireFamily::muzzles`, `the_tools_point`:
    /// the owner's law of 2026-12-13, asked which law the harpoon follows,
    /// "Leave the picture, not the body", read off his word of 2026-12-14
    /// that it must be the harpoon's own point and not the picture's
    /// middle: *"The harpoon projectile appears too high, it should shoot
    /// out of the harpoon tip"*). `muzzle` is what the load measured off
    /// that frame; the body's own numbers are the fallback only for a pose
    /// whose art this bundle does not carry, which no level of this
    /// repository does (the debug line at the load says so if one ever
    /// did). The point is drawn on the side he faces, so a shot going up
    /// or down leaves from the tool in his hands too — it is his hands, not
    /// the middle of his body, that throw it.
    pub fn launch(lion: &Lion, axis: ShotAxis, muzzle: Option<Muzzle>, id: u32, props: &Tunables) -> Self {
        let (across, up) = muzzle.map_or((BODY_HALF, None), |muzzle| (muzzle.across, muzzle.up));
        let up = up.unwrap_or(BODY_TOP / 2.0);
        let (side, vx, vy) = match axis {
            ShotAxis::Across(Facing::Right) => (Facing::Right, props.harpoon_speed, 0.0),
            ShotAxis::Across(Facing::Left) => (Facing::Left, -props.harpoon_speed, 0.0),
            // The axis says where the shot goes; the lion says which way
            // the tool is held.
            ShotAxis::Up => (lion.facing, 0.0, -props.harpoon_speed),
            ShotAxis::Down => (lion.facing, 0.0, props.harpoon_speed),
        };
        let (across, line) = (
            match side {
                Facing::Right => across,
                Facing::Left => -across,
            },
            lion.foot_line - up,
        );
        Self { centre: lion.centre + across, line, vx, vy, id, flown: 0.0 }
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
/// then the map's edges and the guard. Between the animals and the
/// faces stand the set pieces a bolt is AIMED at — ENA's wall and its
/// marked target (`gadgets::answer_shot`): they are asked first
/// because the wall's own face is among the faces below, and a face
/// that swallows a bolt can never be asked what the bolt was aimed
/// Mutable world entities a harpoon bolt can interact with during a physics tick.
pub(crate) struct BoltTargets<'a> {
    pub creatures: &'a mut [crate::creatures::Creature],
    pub gadgets: &'a mut [crate::gadgets::Gadget],
}

/// Immutable level/viewport environment consulted while stepping harpoon bolts.
pub(crate) struct BoltStepEnv<'a> {
    pub level: &'a LevelAssets,
    pub terrain: &'a crate::terrain::Terrain,
    pub roofs: &'a [(f32, f32, f32)],
    pub view_left: f32,
    pub props: &'a Tunables,
}

/// at. A machine that answers nothing does not stop the bolt either:
/// the target once its chain has run out is passed through, and what
/// stops the bolt there is the level's face behind it — which is the
/// record's own three-shot order (two met bolts walk the target's
/// keyed lines, the third meets the wall's gate).
pub(crate) fn step_bolts(bolts: &mut Vec<Bolt>, targets: &mut BoltTargets<'_>, env: &BoltStepEnv<'_>) {
    let BoltTargets { creatures, gadgets } = targets;
    let BoltStepEnv { level, terrain, roofs, view_left, props } = *env;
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
        // The set piece the bolt was aimed at, asked before any face —
        // the whole law is `ask_the_set_pieces` below.
        if ask_the_set_pieces(bolt, prev_x, prev_line, gadgets, objects, level) {
            bolt.spent();
        }
        if !bolt.flying() {
            continue;
        }
        // The level's own surfaces — faces, ground, roof — in the
        // order `meets_the_levels_surface` states.
        if meets_the_levels_surface(bolt, prev_x, prev_line, terrain, roofs) {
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

/// The level's surfaces a bolt can end at, asked in the order the
/// throw's own ends are stated: the level's FACES, asked of the swept
/// path — the same `wall_ahead` the walk and the swim ask, at the
/// bolt's band; then the level's ground going down and its
/// `sufity=` roof going up — the same records the swimmer is stopped
/// at. True is what the caller pays with: the meet spends the body.
fn meets_the_levels_surface(
    bolt: &Bolt,
    prev_x: f32,
    prev_line: f32,
    terrain: &crate::terrain::Terrain,
    roofs: &[(f32, f32, f32)],
) -> bool {
    // Only test vertical walls along horizontal travel so purely vertical
    // (`ShotAxis::Up`/`Down`) bolts sweep surfaces cleanly on their own axis.
    if bolt.vx != 0.0 && terrain.wall_ahead(prev_x, bolt.centre, 1.0, bolt.line - 3.0, bolt.line + 3.0).is_some() {
        return true;
    }
    // The level's ground going down and its `sufity=` roof going
    // up — the same records the swimmer is stopped at.
    if bolt.vy > 0.0 && terrain.surface_below(bolt.centre, prev_line, bolt.line).is_some() {
        return true;
    }
    bolt.vy < 0.0
        && roofs
            .iter()
            .any(|roof| crate::level::CeilingSpan::from_tuple(*roof).crossed_upward(bolt.centre, prev_line, bolt.line))
}

/// The set pieces a bolt is AIMED at, asked before the level's faces —
/// ENA.03's wall and its marked target (`gadgets::answer_shot`): they
/// stand before the faces because the wall's own face is among them,
/// and a face that swallows a bolt can never be asked what the bolt
/// was aimed at. The nearer meet first, and of two meets on one face —
/// the target's 94×69 rock drawn ON the wall's face, both west edges
/// measured at x=1807 — the smaller surface meets first, because the
/// picture says that surface is the one in front. A bolt asks EVERY
/// set piece it meets, nearest first, until one answers: a machine
/// that is asked nothing — the target once its two keyed lines have
/// run — lets the bolt go on to what stands behind it, and THAT ask,
/// the wall's own gate, is the record's third shot. One met bolt, one
/// answer; the answering meeting spends the body, as every meet does —
/// true is what the caller pays with.
fn ask_the_set_pieces(
    bolt: &Bolt,
    prev_x: f32,
    prev_line: f32,
    gadgets: &mut [crate::gadgets::Gadget],
    objects: &[ll_format::manifest::PlacedObject],
    level: &LevelAssets,
) -> bool {
    let reach = bolt.reach();
    let mut meets: Vec<((f32, f32), usize)> = Vec::new();
    for (index, gadget) in gadgets.iter().enumerate() {
        let Some(object) = objects.get(gadget.src_index) else {
            continue;
        };
        if !crate::gadgets::is_wall_family(&object.kind) {
            continue;
        }
        let Some(body) = crate::gadgets::state_box(level, object, gadget.state_index()) else {
            continue;
        };
        if !boxes_hit(reach, body) {
            continue;
        }
        let near = if bolt.vx != 0.0 {
            (if bolt.vx > 0.0 { body.0 } else { body.2 }) - prev_x
        } else {
            (if bolt.vy > 0.0 { body.1 } else { body.3 }) - prev_line
        }
        .abs();
        meets.push(((near, (body.2 - body.0) * (body.3 - body.1)), index));
    }
    meets.sort_by(|((near_a, area_a), _), ((near_b, area_b), _)| {
        near_a.total_cmp(near_b).then(area_a.total_cmp(area_b))
    });
    for (_, index) in meets {
        let object = &objects[gadgets[index].src_index];
        if gadgets[index].answer_shot(object) {
            log::info!(
                "the bolt from ({prev_x:.0},{prev_line:.0}) meets the {} at its face and its state walks",
                crate::kind_of(objects, gadgets[index].src_index)
            );
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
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
    /// axis keeps its own line; the velocity never turns. WHERE the
    /// launch stands is a separate law and has its own pin —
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

        // Straight up: the line falls and the across holds.
        let mut up = vec![Bolt::launch(&lion, ShotAxis::Up, None, 8, &props)];
        for _ in 0..12 {
            step_bolts_in(&mut up, &mut [], &mut [], &env);
        }
        let (x, line, axis) = up[0].pose();
        assert_eq!(axis, ShotAxis::Up);
        assert_eq!(
            x,
            100.0 + BODY_HALF,
            "the across holds — and with no picture to read it stands at the body's own forward edge, the same fallback point every axis gets"
        );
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
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Down, None, 7, &props)];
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
            roofs: &[(50.0, 200.0, 300.0)],
            view_left: 0.0,
            props: &props,
        };
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Up, None, 7, &props)];
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 100 {
            step_bolts_in(&mut bolts, &mut [], &mut [], &roof_env);
            ticks += 1;
        }
        assert!(bolts.is_empty() && ticks < 100, "the `sufity=` roof took it going up");

        // The map's edge: a leftward bolt from its first pixel.
        let open_env = BoltStepEnv { level: &level, terrain: &open_terrain, roofs: &[], view_left: 0.0, props: &props };
        let at_edge = Lion::new(BODY_HALF + 1.0, 500.0, props);
        let mut bolts = vec![Bolt::launch(&at_edge, ShotAxis::Across(Facing::Left), None, 7, &props)];
        step_bolts_in(&mut bolts, &mut [], &mut [], &open_env);
        assert!(bolts.is_empty(), "what leaves the map is gone, as every thrown body's law says");

        // The guard: nothing met, a short level-sized guard spent.
        let guarded = Tunables { harpoon_guard_seconds: 0.2, ..Tunables::default() };
        let guarded_env =
            BoltStepEnv { level: &level, terrain: &open_terrain, roofs: &[], view_left: 0.0, props: &guarded };
        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, 7, &guarded)];
        let mut ticks = 0;
        while !bolts.is_empty() && ticks < 40 {
            step_bolts_in(&mut bolts, &mut [], &mut [], &guarded_env);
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

    /// THE SET PIECE, END TO END, ON THE LEVEL'S OWN RECORDS: three
    /// bolts along the water line at the marked place walk the records'
    /// order — the first meets the target's nearer surface (target and
    /// wall share the face x=1807; the smaller picture is the one in
    /// front), the second meets the target again once its shake has
    /// re-armed, and the third, meeting a chain that wrote no more
    /// keyed lines, goes on and answers the wall's own gate. The wall
    /// then crumbles through its authored states and its faces follow
    /// them; after that a bolt along the same line passes the rubble
    /// top and flies on. Measured live at `--spawn 1500,500
    /// --script w2.0,x0.3,i2.5,x0.3,i2.5,x0.3` — the log named
    /// `skala_a`, `skala_a`, `skala` in that order, then the faces
    /// moving `A_RUN → A_DESTROY → A_IDLE`.
    #[test]
    // One live recipe on the shipped bundle — the level loaded, three
    // bolts walked, the wall's own gate asked. Splitting it would move
    // the bolts away from the level they cite.
    #[allow(clippy::too_many_lines)]
    fn three_bolts_at_the_marked_place_walk_the_target_and_ask_the_walls_own_gate() {
        let level = level_records("ena-03");
        let props = Tunables::default();
        let air = crate::level_build::the_air_the_level_authors(&level.manifest);
        let water = crate::level_build::the_water_the_level_authors(&level.manifest);
        let owners = crate::level_build::ownership(&level.manifest.objects, air, water);
        let mut gadgets = crate::level_build::level_gadgets(&level.manifest.objects, &owners, props);
        assert_eq!(
            gadgets.len(),
            3,
            "the wall, its marked target, and the mount the C4 law claims (it answers no bolt — `answer_shot` refuses it — so the three-shot line runs unchanged), and no other placement of this level"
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
        let state_of = |gadgets: &[crate::gadgets::Gadget], which: usize| {
            level.manifest.objects[gadgets[which].src_index].anims[gadgets[which].state_index()].state.clone()
        };

        // One bolt, fired and followed to its end. The engine's order:
        // `step_bolts` asks, `tick_gadgets` walks the rows — here the
        // rows are walked by hand, the same calls in the same order.
        let lion = Lion::new(1500.0, 500.0, props);
        let mut bolts: Vec<Bolt> = Vec::new();
        for id in 1..=3u32 {
            // …and between shots, let the machines finish what the last
            // bolt started, as the live world's clock does. A machine of
            // this family is "finished" when it is back in a waiting
            // state: the wall parks behind its `WAIT K_GEN1`, and the
            // mark — whose flash law of 2026-12-15 leaves it never held —
            // is waiting when its state is one of the `A_RUN*` states
            // whose keyed line a bolt answers. CITED AS CHANGED: this
            // asked `gadgets[target].held()` before that law, which is
            // now never true for the mark.
            for _ in 0..2_000 {
                for gadget in gadgets.iter_mut() {
                    let object = &level.manifest.objects[gadget.src_index];
                    let was = object.anims[gadget.state_index()].state.clone();
                    gadget.step(object, PHYS_DT);
                    crate::gadgets::reface_wall(gadget, &was, object, &level, &mut terrain);
                }
                if state_of(&gadgets, target).starts_with("A_RUN") && gadgets[rock].held() {
                    break;
                }
            }
            bolts.push(Bolt::launch(&lion, ShotAxis::Across(Facing::Right), None, id, &props));
            let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &[], view_left: 0.0, props: &props };
            let mut ticks = 0;
            while !bolts.is_empty() && ticks < 400 {
                step_bolts_in(&mut bolts, &mut [], &mut gadgets, &env);
                ticks += 1;
            }
            assert!(ticks < 400, "bolt {id} ended, as every meet does");
            match id {
                1 => {
                    assert_ne!(
                        state_of(&gadgets, target),
                        "A_RUN1",
                        "the first bolt walked the target's first keyed line"
                    );
                    assert!(
                        gadgets[rock].held() && state_of(&gadgets, rock) == "A_RUN",
                        "…and the wall behind was not asked"
                    );
                }
                2 => {
                    assert_eq!(
                        state_of(&gadgets, target),
                        "A_MOVE2",
                        "the target re-armed its shake — and the second bolt walked its second line"
                    );
                    assert!(gadgets[rock].held(), "…and still the wall was not asked");
                }
                _ => {
                    assert!(
                        !gadgets[rock].held(),
                        "the third bolt passed the spent target and answered the wall's own gate"
                    );
                    assert_eq!(state_of(&gadgets, rock), "A_RUN", "its `A_RUN` crack starts at that answer");
                }
            }
        }

        // The wall then walks its authored crumble, faces and all.
        for _ in 0..4_000 {
            let object = &level.manifest.objects[gadgets[rock].src_index];
            let was = object.anims[gadgets[rock].state_index()].state.clone();
            gadgets[rock].step(object, PHYS_DT);
            crate::gadgets::reface_wall(&mut gadgets[rock], &was, object, &level, &mut terrain);
            if state_of(&gadgets, rock) == "A_IDLE" {
                break;
            }
        }
        assert_eq!(state_of(&gadgets, rock), "A_IDLE", "crack → crumble → rubble, the states the record wrote");
        assert_eq!(
            terrain.wall_faces().collect::<Vec<_>>(),
            vec![209.0, 375.0, 1734.0, 1958.0, 1716.0, 2040.0],
            "the coral the owner stood at the opening, armed at the load and untouched by any of this, then the foot stone's two faces in the order the load stands them, then the rubble's — the wall's own faces are gone, x=1734..1958 to the sand is what stands"
        );

        // A bolt along the water line now passes the place entirely:
        // the target answers nothing more, and the rubble's band starts
        // below the line it flies.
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
        assert!(flown > 2_100.0, "the opened passage is open to the shot too: reached x={flown}");
    }

    #[test]
    fn ena_vertical_bolt_ignores_side_walls_and_stops_on_ceiling_span() {
        let level = level_records("ena-03");
        let props = Tunables::default();
        let mut terrain = Terrain::from_polylines(&[], 1074.0);
        // Place a vertical wall right next to the firing column; an upward bolt
        // moving along x=500 must ignore side walls and stop on the `sufity=` roof.
        terrain.add_walls(&[crate::terrain::Wall { face: 500.5, top: 0.0, bottom: 1000.0 }]);
        let roofs = [(400.0_f32, 600.0_f32, 320.0_f32)];
        let lion = Lion::new(500.0, 480.0, props);
        let env = BoltStepEnv { level: &level, terrain: &terrain, roofs: &roofs, view_left: 0.0, props: &props };

        let mut bolts = vec![Bolt::launch(&lion, ShotAxis::Up, None, 1, &props)];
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
            "upward bolt travels cleanly and ends at roof (ticks={ticks})"
        );
        assert!(highest_y >= 320.0, "bolt must stop at roof y=320, not tunnel past it (highest_y={highest_y})");
    }
}
