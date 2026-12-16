//! The measurement path of a run, kept out of the frame loop: the
//! settle a scripted scenario ends with, the step a run stops ON
//! (`sim_target`), the windowless `--shot` still, and the run's exit
//! condition (`Game::done`). The step boundary is ONE named function
//! so the loop and the exit check can never answer "have we reached
//! the end?" apart — the pin is `a_scripted_scenario_ends_on_one_exact_step`.
//! (This block was the measurement middle of the binary root until
//! 2026-12-01.)

use std::collections::BTreeMap;

use ll_render::{Camera, Renderer, Sprite, SpriteMode};

use crate::assets;
use crate::config::{Args, spawn_point};
use crate::creatures;
use crate::follow::FollowCam;
use crate::gadgets::{ground_line_sprites, hitbox_overlay_sprites};
use crate::inputs::Script;
use crate::level_build::{
    Owner, actors, branch_ground, level_walls, ownership, palm_platforms, seat_the_levels_own_bird,
    the_air_the_level_authors, the_water_the_level_authors, world_size,
};
use crate::lion::{Lion, PHYS_DT};
use crate::present::backdrop_tiles;
use crate::present::{
    Planes, actor_sprite, build_water_tracks, frame_body, lion_sprite, object_sprite, planes_of, sheet_frame,
    swimmer_sprites,
};
use crate::terrain;
use crate::tunables::Tunables;
use crate::{Game, creature_states, draw_order, is_decor, rides_a_plane};

/// The settle after a scripted scenario, in physics ticks.
///
/// Two seconds of the fixed step, said AS a count and not as
/// `2.0 / PHYS_DT`: that division runs at f32, which answers
/// 240.00000003, and the plain `as u64` cast then truncates it back to
/// 239 — one tick of the scenario's own end decided by a rounding
/// error.
const SCRIPT_SETTLE_TICKS: u64 = 240;

/// The step a run stops ON — its end of the simulation.
///
/// Named once on purpose: two places each answering "have we reached the
/// end?" from their own comparison let the run stop one step SHORT of
/// the scripted end on some frames and exactly on it on others, so two
/// runs of one `--script` scenario ended a step apart — the lion a fifth
/// of a pixel elsewhere, the water of a fall on another row — and their
/// `--shot` files got different hashes. A free function of two fields
/// rather than a method: `frame` must read it before the simulation's
/// field borrows begin.
pub(crate) fn sim_target(steps: Option<&u64>, script: Option<&Script>) -> u64 {
    match steps {
        Some(&max) => max,
        // A scripted scenario ends on its own: scenario + settle.
        None => script.map_or(u64::MAX, |scenario| scenario.end_tick() + SCRIPT_SETTLE_TICKS),
    }
}

impl Game {
    pub(crate) fn done(&self) -> bool {
        // A level that is winning plays its own ending out: no
        // frame count or step target cuts the departure short.
        if self.ending_level() {
            return false;
        }
        if self.app.args.frames.is_some_and(|max| self.frame_count >= max) {
            return true;
        }
        // The step boundary is the loop's to hold (`sim_target`), so by
        // the time this is read the count is exactly the target, and a
        // second capture of the same state draws the same picture.
        self.phys_steps >= sim_target(self.app.args.steps.as_ref(), self.script.as_ref())
    }
}

/// Offscreen full-world still: draws the whole level once and saves it,
/// so placements can be checked without a window or a playtest.
// The whole-world still: open the level, draw every layer at its
// rest frame once, save it. It is the recipe docs/testing-and-harness.md
// ("Take a whole-world still with no window") and the picture half of
// the golden anchors; the order of its steps is what makes the file
// reproducible.
#[allow(clippy::too_many_lines)]
pub(crate) fn run_shot(args: &Args, path: &std::path::Path) -> anyhow::Result<()> {
    let mut renderer = pollster::block_on(Renderer::new())?;
    let level = assets::load(&mut renderer, args.bundle())?;
    let (world_width, world_height) = world_size(&level);
    let (spawn_centre, spawn_line) = spawn_point(args, &level);
    let lion = Lion::new(spawn_centre, spawn_line, Tunables::default());

    // Which of this level's planes stand behind its actors and which one
    // stands in front of them is the level's own `speed=` word answering,
    // and the still asks the SAME answer the window does
    // (`present::planes_of`, `Game::paint_planes`): a picture anchor of
    // this repository is a picture of the game, not a second drawing of it.
    // The test view (`--no-bg`) draws no planes, so it draws no near plan
    // and defers nothing — the same gate the window runs its plane passes
    // behind (`Game::paint_planes`, `show_bg`).
    let near_planes = if args.no_bg || args.no_fg {
        Vec::new()
    } else {
        planes_of(&level.manifest.layers, Planes::InFrontOfTheActors)
    };
    let mut sprites: Vec<Sprite> = Vec::new();
    // Same placement math as the window: a camera covering the whole
    // world is exactly what the still shows.
    let shot_cam = FollowCam::new(
        world_width * 0.5,
        world_height * 0.5,
        world_width,
        world_height,
        world_width,
        world_height,
        Tunables::default(),
    );
    if !args.no_bg {
        sprites.extend(shot_planes(&level, &shot_cam, &planes_of(&level.manifest.layers, Planes::BehindTheActors)));
    }
    // Optional headless simulation: advance every creature on the fixed
    // step before capturing, so movement can be verified without a
    // window (`--sim 12`).
    let water_tracks = build_water_tracks(&level);
    let mut ground = level.manifest.ground.polylines.clone();
    ground.extend(palm_platforms(&level));
    ground.extend(branch_ground(&level));
    let terrain = {
        let mut terrain = terrain::Terrain::from_polylines(&ground, level.manifest.level.world_size.height as f32);
        terrain.add_walls(&level_walls(&level));
        terrain
    };
    // The same one build pass the window runs: ownership once, animals
    // through it.
    let owners = ownership(
        &level.manifest.objects,
        the_air_the_level_authors(&level.manifest),
        the_water_the_level_authors(&level.manifest),
    );
    let mut creatures = actors(&level, &owners, Tunables::default());
    // The same seating the window does: the level's own bird, on the rock
    // its own picture draws at his column.
    seat_the_levels_own_bird(&mut creatures, &level.manifest, &level.painted_ground, &terrain);
    if args.no_creatures {
        log::info!("--no-creatures: {} animals the level placed are out of this run", creatures.len());
        creatures.clear();
    }
    for creature in &mut creatures {
        creatures::catch_in_the_ground(creature, &terrain);
    }
    let lion_pos = (lion.centre, lion.foot_line);
    let ticks = (args.sim / PHYS_DT).round() as u64;
    for tick in 0..ticks {
        for creature in &mut creatures {
            creature.step(PHYS_DT, &terrain, lion_pos, creatures::LionStance::Standing, world_height);
            if let Some(object) = level.manifest.objects.get(creature.src_index) {
                creature.advance_playback(object, PHYS_DT);
            }
        }
        if tick % 120 == 0 {
            log::debug!(
                "sim t={:.1}s creatures={}",
                tick as f32 * PHYS_DT,
                creature_states(&creatures, &level.manifest.objects)
            );
        }
    }
    log::info!("sim done t={}s {}", args.sim, creature_states(&creatures, &level.manifest.objects));

    // Everything the world holds first, and over it the near plan's own
    // picture with the placements the level hung on that plan (`plany=`):
    // the same order the window runs (`present::build_frame`,
    // `Game::foreground_sprites`), because a plane's picture is one
    // picture in both of them.
    let rides_the_near_plan = |index: usize| {
        rides_a_plane(&level.manifest.layers, &level.manifest.objects[index])
            .is_some_and(|plane| near_planes.contains(&plane))
    };
    let (the_world, the_near_plan): (Vec<usize>, Vec<usize>) =
        draw_order(&level.manifest.objects).into_iter().partition(|index| !rides_the_near_plan(*index));
    sprites.extend(shot_placements(&level, args, &owners, &creatures, &water_tracks, the_world.into_iter()));
    // Same test view as the window: with the backdrops off (or with
    // --ground asked for), the ground draws as solid lines.
    push_shot_debug_overlays(&mut renderer, args, &level, &ground, &lion, &creatures, &mut sprites);
    // A whole-level picture has no effects running: it simulates nothing.
    if let Some(sprite) = lion_sprite(&level, &lion, 0, None, SpriteMode::Normal) {
        sprites.push(sprite);
    }

    // THE NEAR PLAN IS THE FOREGROUND PLANE: what the level's `speed=`
    // word puts nearer than the world paints over everything the world
    // holds — its props, its animals and the lion himself — and the
    // placements the level hung on that plan (`plany=`) draw with it,
    // after its art. `present::is_the_foreground_plane` says which plan
    // that is; ENA.03 is the only level this repository carries that
    // writes one, and its picture anchor `ena-03-rest` is what shows the
    // difference (docs/rendering-and-camera.md §THE NEAR PLAN IS THE
    // FOREGROUND PLANE).
    if !args.no_bg && !args.no_fg {
        sprites.extend(shot_planes(&level, &shot_cam, &near_planes));
        sprites.extend(shot_placements(&level, args, &owners, &creatures, &water_tracks, the_near_plan.into_iter()));
    }

    // A whole-world picture is ONE image, but no device promises a 2D
    // texture as wide as a 28 880 px level: the picture is drawn as
    // tiles inside the device's texture ceiling and stitched on the
    // CPU. The camera moves to each tile and every sprite, coordinate
    // and blend order is untouched — and a world that fits under the
    // ceiling is exactly one tile, the same single pass as ever. The
    // identity of tiled and untiled is pinned by the ll_render test
    // `a_tiled_picture_is_the_same_picture` (2026-12-12; the law and
    // why tiling cannot move a pixel: docs/rendering-and-camera.md
    // §A whole-world picture is ONE image, whatever the card).
    let (shot_width, shot_height) = (world_width as u32, world_height as u32);
    let ceiling = renderer.max_texture_side().max(1);
    let mut picture = vec![0u8; (shot_width as usize) * (shot_height as usize) * 4];
    for tile_top in (0..shot_height).step_by(ceiling as usize) {
        for tile_left in (0..shot_width).step_by(ceiling as usize) {
            let wide = (shot_width - tile_left).min(ceiling);
            let high = (shot_height - tile_top).min(ceiling);
            let target = renderer.create_render_target("shot", wide, high);
            let camera = Camera::new(tile_left as f32, tile_top as f32, wide as f32, high as f32);
            renderer.draw(&target, &camera, &sprites);
            let tile = renderer.read_rgba(&target)?;
            for line in 0..high {
                let from = line as usize * wide as usize * 4;
                let into = ((tile_top + line) as usize * shot_width as usize + tile_left as usize) * 4;
                picture[into..into + wide as usize * 4].copy_from_slice(&tile[from..from + wide as usize * 4]);
            }
        }
    }
    image::save_buffer(path, &picture, shot_width, shot_height, image::ColorType::Rgba8)?;
    log::info!("wrote {}/{}", path.display(), shot_width);
    Ok(())
}

/// A still's picture of some of the level's planes, tiled across the
/// whole-world view — the same maths the window runs (`backdrop_tiles`),
/// asked only of the planes one pass answers for (`present::planes_of`).
fn shot_planes(level: &assets::LevelAssets, camera: &FollowCam, positions: &[usize]) -> Vec<Sprite> {
    let (_, world_height) = world_size(level);
    let mut sprites = Vec::new();
    for position in positions {
        let Some(layer) = level.manifest.layers.get(*position) else {
            continue;
        };
        let Some(tex) = level.layers.get(&layer.name) else {
            continue;
        };
        let (layer_width, layer_height) = (layer.size.width, layer.size.height);
        for [across, line] in backdrop_tiles(layer, camera, world_height) {
            sprites.push(Sprite {
                tex: *tex,
                src: [0, 0, layer_width, layer_height],
                dst: [across, line, layer_width as f32, layer_height as f32],
                mode: SpriteMode::Normal,
            });
        }
    }
    sprites
}

/// Push ground polyline and hitbox wireframe debug overlays onto a `--shot` capture.
fn push_shot_debug_overlays(
    renderer: &mut Renderer,
    args: &Args,
    level: &assets::LevelAssets,
    ground: &[Vec<ll_format::manifest::PointI32>],
    lion: &crate::lion::Lion,
    creatures: &[creatures::Creature],
    sprites: &mut Vec<Sprite>,
) {
    if !args.no_bg && !args.ground && !args.hitboxes {
        return;
    }
    let debug_texture = renderer.upload_rgba("debug-px", 1, 1, &[255, 60, 60, 255]);
    if args.no_bg || args.ground {
        sprites.extend(ground_line_sprites(ground, debug_texture));
    }
    if args.hitboxes {
        let lion_box = crate::lion_body(level, lion, None);
        sprites.extend(hitbox_overlay_sprites(level, lion_box, creatures, debug_texture));
    }
}

/// A still's pictures for the placements it was asked to draw, in the
/// order it was asked to draw them. One body for both halves of the
/// still's pass — everything the world holds, and the placements of the
/// near plan after that plan's own art — so the two halves cannot drift
/// apart.
fn shot_placements(
    level: &assets::LevelAssets,
    args: &Args,
    owners: &[Owner],
    creatures: &[creatures::Creature],
    water_tracks: &BTreeMap<String, Vec<i32>>,
    order: impl Iterator<Item = usize>,
) -> Vec<Sprite> {
    let mut sprites = Vec::new();
    for object_index in order {
        let object = &level.manifest.objects[object_index];
        if object.attached_to.is_some() {
            // A picture authored inside an animal's own record belongs to
            // the end of that animal. Nothing is defeated in this headless
            // view — no lion, no blows — so nothing has been left behind.
            continue;
        }
        if (args.no_bg || args.no_decor) && is_decor(object) {
            continue; // the test view draws no painted scenery
        }
        if owners[object_index] == Owner::Actor {
            // `--no-creatures`: no body and NO picture in its place —
            // asked 2026-12-05 ("--no-creatures should also disapears
            // models of creatures, currently texture still left in
            // game"). An animal's placement is not a prop with an actor
            // bolted on, in the view or in the window: the one word
            // that takes the animal out of the run takes its picture
            // with it, and the level reads as a level with nothing
            // moving in it. Falling through to the prop path below drew
            // its rest frame at its authored spot — a texture standing
            // in for a body the launch had just said was out.
            if args.no_creatures {
                continue;
            }
            // Live body once simulated (`--sim`); the rest pose at the
            // authored position otherwise — the bottom-line anchor
            // reproduces the authored placement exactly.
            let creature = creatures.iter().find(|creature| creature.src_index == object_index);
            if creature.is_none() && creatures::is_a_corridor_sawfish(object) {
                // THE BUILD CONSUMED THIS PLACEMENT. ENA.03's origin
                // `PILARYB` templates stand at (0,0); the build keeps
                // `CORRIDOR_SAWFISH_COUNT` for the school and drops the
                // rest (`level_build::seed_corridor_sawfish`) — a template
                // that owns no body draws NOTHING, or its rest picture
                // stands in the map's corner (the owner, 2026-12-16; the
                // same rule `present.rs` gives the window).
                continue;
            }
            let (anim_index, frame, mirrored, centre, foot_line) = match creature {
                Some(creature) => {
                    let (anim_index, frame, mirrored) = creature.current_frame(object);
                    (anim_index, frame, mirrored, creature.centre, creature.foot_line)
                }
                None => {
                    let anim_index = object.anims.iter().position(|anim| anim.state == "A_RUN").unwrap_or(0);
                    let frame = creatures::rest_frame(object);
                    let body_height = sheet_frame(level, &object.anims[anim_index].sheet, frame)
                        .map_or(0, |listed| frame_body(listed).1);
                    // Rest pose faces left (the authored `-n` natural
                    // pose): drawn unflipped. Swimmers draw as
                    // authored, never flipped.
                    let mirrored = !creatures::is_swimmer(object) && !object.anims[anim_index].mirrored;
                    let foot = object.pos.top as f32 + body_height as f32;
                    (anim_index, frame, mirrored, object.pos.left as f32, foot)
                }
            };
            if creatures::is_swimmer(object) {
                // Swimmers are pinned to the pond line through their
                // water track; `foot_line` equals pos.top for a resting swimmer.
                let origin_line = creature.map_or(object.pos.top as f32, |_| foot_line);
                let sheet = &object.anims[anim_index].sheet;
                let ring = water_tracks.get(sheet).and_then(|track| track.get(frame)).copied().unwrap_or(0);
                sprites.extend(swimmer_sprites(
                    level,
                    &crate::present::SwimmerDraw {
                        ring,
                        sheet_name: sheet,
                        frame_index: frame,
                        mirrored,
                        centre,
                        water_line: origin_line,
                        stretch: Tunables::default().swimmer_leap_stretch,
                    },
                ));
                continue;
            }
            if let Some(sprite) =
                actor_sprite(level, &object.anims[anim_index].sheet, frame, mirrored, centre, foot_line)
            {
                sprites.push(sprite);
            }
            continue;
        }
        let anim = object.anims.first();
        let (frame, mirrored) = anim.map_or((0, false), |listed| (listed.frame as usize, listed.mirrored));
        if let Some(sprite) = object_sprite(level, object, frame, mirrored) {
            sprites.push(sprite);
        }
    }
    sprites
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::playback::{Animator, find_timeline};
    use crate::rows::{self, Tempo};
    use ll_format::manifest::Manifest;

    /// A scripted scenario ends on exactly one step — the end of its
    /// last segment plus the 2 s settle — and the loop and `done()` read
    /// that same number. They used to answer the question separately,
    /// and the run then stopped one step short of the scripted end on
    /// some frames: two runs of one scenario, same `--steps`, ended with
    /// the lion 0.2 px apart.
    #[test]
    fn a_scripted_scenario_ends_on_one_exact_step() {
        let scenario = Script::parse("e,e,x1.2,i0.2,x,i2").unwrap();
        let end = scenario.end_tick();
        assert_eq!(SCRIPT_SETTLE_TICKS, 2 * 120, "2 s of the fixed step");
        assert_eq!(
            sim_target(None, Some(&scenario)),
            end + SCRIPT_SETTLE_TICKS,
            "the settle is 2 s of the fixed step — a COUNT, and this is \
             the ONLY stop (the float form `2.0 / PHYS_DT as u64` truncates \
             to 239 and cut the scenario a tick short)"
        );
        assert_eq!(sim_target(Some(&1100), Some(&scenario)), 1100, "--steps wins, and it is the step the run stops ON");
        assert_eq!(sim_target(None, None), u64::MAX, "playing has no end");
    }

    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        crate::level::cached_manifest("zaria-01")
    }
    /// A state's own jump says which rows it wants again, and it says both
    /// ends of them: `[A_BORRING]` returns from its `12,0` marker to its
    /// fifth row, so the cycle is the dance he does with the headphones ON
    /// — never the five rows that follow the marker, the reverse pass back
    /// to the bag. Running them was the radio going back into his hands
    /// and out of sight once a cycle (the user, twice, 2026-11-30: "lion
    /// hiding headphones in loop", then "still badly looped, lion trying
    /// hide walkman during loop"). Pinned from the shipped record and from
    /// the picture the cycle actually draws.
    #[test]
    fn the_walkman_wait_cycles_only_the_rows_its_own_jump_asks() {
        let manifest = zaria();
        let timeline =
            manifest.animations.iter().find(|anim| anim.state == "A_BORRING").expect("the level's Walkman wait");
        let (at, to) = timeline.loops[0];
        let Tempo::LegacyLoopBetween(from, end) = rows::loop_rows(timeline) else {
            panic!("the wait is a state that named its own cycle");
        };
        assert_eq!((from, end), (to, at + 1), "the cycle is the jump's own span, not the rest of the list");
        let cycle: Vec<usize> = timeline.timeline[from..end].iter().map(|(frame, _)| *frame).collect();
        assert_eq!(cycle, vec![9, 10, 11, 12, 12], "the dance, at its own rows");
        let way_out: Vec<usize> = timeline.timeline[end..].iter().map(|(frame, _)| *frame).collect();
        assert_eq!(way_out, vec![8, 7, 6, 5, 4], "the reverse pass back to the bag stays outside the cycle");
        // …and the picture agrees: play the state at the clock it plays
        // them at, and once the wait is entered no frame of the way out
        // comes back — the radio stays off his hands and off his mind.
        let way_in = timeline.timeline[..from].iter().map(|(_, row_ms)| f64::from(*row_ms) / 1000.0).sum::<f64>();
        let mut animator = Animator::new();
        animator.set_timeline(timeline, rows::loop_rows(timeline));
        let mut shown = Vec::new();
        let mut clock = 0.0;
        for _ in 0..1_200 {
            let frame = animator.advance(0.05);
            clock += 0.05;
            if clock > way_in + 0.05 && way_out.contains(&frame) {
                shown.push(frame);
            }
        }
        assert!(shown.is_empty(), "the way-out frames came back: {shown:?}");
    }
    /// The wait the sit starts on, pinned from the level's own rows
    /// (P1 review: the frame's picture must be the action the STEP left
    /// him in, and the only scenario long enough to show that — a lion
    /// standing past `[A_DRAP]`'s clock — is 14.5 s of standing, which
    /// no pinned scenario reaches). `init` sets `standing_cycle` from
    /// exactly this list and `tick_sit_trigger` fires when the
    /// step-counted standing reaches it; `row_clock_ticks` is the same
    /// rounding the level's other one-shot states use. The flow test
    /// `a_standing_lion_sits_when_the_levels_own_rows_run_out` walks up
    /// to this number.
    #[test]
    fn the_levels_stand_is_a_measured_wait_in_fixed_steps() {
        let manifest = zaria();
        let idle = find_timeline(&manifest.animations, "A_DRAP", "idle")
            .expect("A_DRAP is the standing state (there is no A_IDLE)");
        assert_eq!(
            (idle.timeline.len(), rows::row_clock_seconds(idle)),
            (30, 14.5),
            "30 rows of standing and breathing: the level's own number"
        );
        assert_eq!(rows::row_clock_ticks(idle), 1_740, "14.5 s at the fixed 120 Hz step");
    }
}
