//! Headless fixed-timestep CLI simulation runner (`--headless`).
//!
//! Runs the exact same 120 Hz physics, playback, and camera loop as a
//! step-bounded windowed run (`MEASUREMENT_STEPS_PER_FRAME`), backed by
//! `World::load_headless` so scripted routes can be verified in CI or
//! from a terminal with zero display, GPU, or audio hardware.

use std::fmt;

use anyhow::{Result, bail};

use crate::config::{Args, Launch};
use crate::harness::sim_target;
use crate::inputs::Script;
use crate::items::ItemKind;
use crate::lion::Action;
use crate::state::{Game, RunState};
use crate::world::{Carry, World};
use crate::{MEASUREMENT_STEPS_PER_FRAME, PHYS_DT};

/// Structured summary of the final simulation state from a `--headless` run.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadlessReport {
    pub level_name: String,
    pub steps: u64,
    pub lion_pos: (f32, f32),
    pub action: Action,
    pub energy: f32,
    pub lives: u32,
    pub berlo: u32,
    pub crown_parts: u32,
    pub selected_item: Option<ItemKind>,
    pub level_change_asked: bool,
}

impl fmt::Display for HeadlessReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let item = self.selected_item.map_or("none", ItemKind::label);
        write!(
            f,
            "headless: level={} steps={} pos=({:.1},{:.1}) action={:?} energy={:.1} lives={} berlo={} crowns={} item={} finished={}",
            self.level_name,
            self.steps,
            self.lion_pos.0,
            self.lion_pos.1,
            self.action,
            self.energy,
            self.lives,
            self.berlo,
            self.crown_parts,
            item,
            self.level_change_asked,
        )
    }
}

/// Validate CLI flags for headless mode, load the level without GPU/audio
/// backends, advance the fixed-timestep loop until the bound or level end,
/// and return the final state summary.
pub fn run(args: &Args) -> Result<HeadlessReport> {
    let (_, report) = run_game(args)?;
    Ok(report)
}

/// Print a single compact telemetry line for `--headless --trace-every N`.
fn emit_trace_line(game: &Game) {
    let Some(lion) = &game.world.lion else {
        return;
    };
    let item = game.world.inventory.selected().map_or("none", ItemKind::label);
    println!(
        "trace: step={} pos=({:.1},{:.1}) action={:?} energy={:.1} lives={} item={}",
        game.phys_steps,
        lion.centre,
        lion.foot_line,
        lion.action(),
        lion.energy(),
        game.world.lives,
        item,
    );
}

fn run_game(args: &Args) -> Result<(Game, HeadlessReport)> {
    if args.shot.is_some() {
        bail!("--headless cannot be combined with --shot (headless runs have no GPU renderer)");
    }
    let launch = Launch::resolve(args).map_err(|cause| anyhow::anyhow!("{cause}"))?;
    let script =
        args.script.as_deref().map(Script::parse).transpose().map_err(|cause| anyhow::anyhow!("--script: {cause}"))?;
    let sim_stop = sim_target(args.steps.as_ref(), script.as_ref());
    if sim_stop == u64::MAX {
        bail!("--headless requires a step bound via --steps <N> or --script <DSL>");
    }

    let mut headless_args = args.clone();
    headless_args.mute = true;
    let world = World::load_headless(&headless_args, &launch, Carry::default())?;
    let mut game = Game::empty(headless_args);
    game.script = script;
    game.world = world;
    game.run = RunState::Playing;

    let trace_every = args.trace_every.filter(|&every| every > 0);
    let mut next_trace = trace_every;

    while game.phys_steps < sim_stop && !game.ending_level() && !matches!(game.run, RunState::Ended) {
        let before = game.phys_steps;
        let batch_cap = next_trace.map_or(MEASUREMENT_STEPS_PER_FRAME, |target| {
            target.saturating_sub(before).clamp(1, MEASUREMENT_STEPS_PER_FRAME)
        });
        let step_dt = batch_cap as f32 * PHYS_DT;
        let advanced = game.physics_tick(step_dt, sim_stop, batch_cap);
        if advanced == 0 {
            break;
        }
        game.sync_run_state();
        let sim_dt = (game.phys_steps - before) as f32 * PHYS_DT;
        if let Some((action, _)) = game.advance_playback(sim_dt) {
            game.follow_camera(sim_dt, action);
        }
        if let (Some(every), Some(target)) = (trace_every, next_trace)
            && game.phys_steps >= target
        {
            emit_trace_line(&game);
            next_trace = Some(target.saturating_add(every));
        }
    }

    let level_name =
        game.world.level.as_ref().map_or_else(|| "unknown".to_string(), |level| level.manifest.level.name.clone());
    let (lion_pos, action, energy) =
        game.world.lion.as_ref().map_or(((0.0, 0.0), Action::Idle, 0.0), |lion| {
            ((lion.centre, lion.foot_line), lion.action(), lion.energy())
        });

    let report = HeadlessReport {
        level_name,
        steps: game.phys_steps,
        lion_pos,
        action,
        energy,
        lives: game.world.lives,
        berlo: game.world.berlo,
        crown_parts: game.world.crown_parts,
        selected_item: game.world.inventory.selected(),
        level_change_asked: game.world.level_change_asked,
    };
    Ok((game, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use std::path::PathBuf;

    fn bundle_path(slug: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug)
    }

    #[test]
    fn headless_requires_a_step_bound() {
        let args = Args::parse_from(["ll-game", "--headless"]);
        let err = run(&args).expect_err("unbounded headless run must fail");
        assert!(err.to_string().contains("--steps"), "error should explain bound requirement: {err}");
    }

    #[test]
    fn headless_refuses_shot_flag() {
        assert!(
            Args::try_parse_from(["ll-game", "--headless", "--steps", "10", "--shot", "out.png"]).is_err(),
            "CLI must reject --headless combined with --shot"
        );
        let mut args = Args::parse_from(["ll-game", "--headless", "--steps", "10"]);
        args.shot = Some(PathBuf::from("out.png"));
        let err = run(&args).expect_err("headless + shot runtime guard must fail");
        assert!(err.to_string().contains("--shot"), "error should mention --shot: {err}");
    }

    #[test]
    fn headless_steps_zaria01_deterministically_without_gpu() {
        let bundle = bundle_path("zaria-01");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            "120",
            "--script",
            "w1.0",
        ]);
        let first = run(&args).expect("headless zaria-01 run");
        let second = run(&args).expect("second deterministic headless run");
        assert_eq!(first, second, "headless simulation must be bit-for-bit deterministic");
        assert_eq!(first.level_name, "ZARIA.01");
        assert_eq!(first.steps, 120);
        assert!(first.lion_pos.0 > 0.0);
    }

    #[test]
    fn headless_steps_ena03_swim_and_fire_without_gpu() {
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--no-creatures",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            "180",
            "--script",
            "u0.5,w0.5,x0.5",
        ]);
        let report = run(&args).expect("headless ena-03 run");
        assert_eq!(report.level_name, "ENA.03");
        assert_eq!(report.steps, 180);
        assert!(report.energy > 0.0);
        assert_eq!(
            report.selected_item,
            Some(ItemKind::Machete),
            "ENA.03 starts on slot 0 (harpoon/primary tool) with no packa slot"
        );
    }

    #[test]
    fn ena_headless_aquatic_cast_loads_and_steps_every_authored_species() {
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            "120",
            "--script",
            "i1",
        ]);
        let (game, report) = run_game(&args).expect("headless ena-03 cast audit");
        assert_eq!(report.level_name, "ENA.03");
        let manifest = &game.world.level.as_ref().expect("level loaded").manifest;
        let mut loaded_kinds: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for creature in &game.world.creatures {
            assert!(creature.centre.is_finite() && creature.foot_line.is_finite(), "creature coordinates stay finite");
            loaded_kinds.insert(manifest.objects[creature.src_index].kind.as_str());
        }
        for expected in
            ["KOLC", "KRAB", "PERLOPL", "PILARYB", "PIRANIA", "RBLOK", "REKIN", "RMLOT", "ROZGW", "RPILA", "RYBKA"]
        {
            assert!(loaded_kinds.contains(expected), "expected ENA.03 aquatic species {expected} in loaded creatures");
        }
        assert_eq!(game.world.anchors.len(), 2, "ENA.03 loads both chain-hung KOTWICA anchors");
        assert_eq!(game.world.drips.len(), 7, "ENA.03 loads all 7 ceiling drip points");
    }

    /// THE CORRIDOR'S OWN MIDDLE IS THEIR WATER, AND ONE OF THEM IS IN IT
    /// AT A TIME (the owner's ask of 2026-12-16, docs/JOURNAL.md). Read
    /// at the accepted `ena-03-gaps` line with that line's fauna standing:
    /// the school of 2026-12-15 crossed nothing for the first thousand
    /// pixels of the lane its lion had opened — the stream's sky gate
    /// asked a whole body west of the corridor's first lane block before
    /// it would draw a pass, and this level's camera stands short of that
    /// line through the mouth — and it then stood seven members deep on
    /// one picture, eight re-arms behind the view inside a gap shorter
    /// than a crossing being a shoal rather than a hazard. The first
    /// assertion asks the run of one; the second asks that the middle of
    /// the water is crossed again and again; the last two ask the level's
    /// own line, where the lion reaches that middle on foot. THE LANE'S
    /// OWN PRICE IS NOT WHAT THIS ASKS: since the pumped lane blocks
    /// reach to the middle of the place between them (the owner's word
    /// of the same day, `Creature::blow_box` and the lane half-step at
    /// `LANE_BLOCK_PUMPED_HALF_PX`), the lion who walks that lane is
    /// priced by every `RBLOK` line he crosses, and the knock-back of
    /// those prices keeps this script at the wall it opens — a reading
    /// that ends at the wall answers the school with an empty picture.
    /// The second reading therefore asks the lane blocks to hold their
    /// post (lane_block_notice_px tuned to nothing), which changes
    /// nothing about the school, the picture or the camera. The lane's
    /// price is pinned where it belongs, at
    /// `the_pumped_puffer_prices_the_lane_to_its_neighbour`.
    #[test]
    fn ena_headless_corridor_sawfish_crosses_the_middle_one_at_a_time() {
        let at_the_middle = school_on_picture_each_second("3200,400", "i30", 3_600, &[]);
        assert!(
            at_the_middle.iter().all(|&on_picture| on_picture <= 1),
            "one member of the school stands in the picture at a time: {at_the_middle:?}"
        );
        let crossing_seconds = at_the_middle.iter().filter(|&&on_picture| on_picture > 0).count();
        assert!(
            crossing_seconds >= at_the_middle.len() / 3,
            "a lion stood in the middle of their water is met again and again, not once: \
             {crossing_seconds} of {} seconds held one of the school",
            at_the_middle.len(),
        );
        let along_the_lane = school_on_picture_each_second(
            "1450,450",
            "w0.1,j2.9,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,i2.0,w0.1,j25.0,w0.1,j18.0",
            8_100,
            &["--tune", "lane_block_notice_px=0"],
        );
        assert!(
            along_the_lane.iter().all(|&on_picture| on_picture <= 1),
            "the level's own corridor line, fauna standing, never shows two of them at once: {along_the_lane:?}"
        );
        let past_its_wall = &along_the_lane[along_the_lane.len() / 2..];
        assert!(
            past_its_wall.iter().any(|&on_picture| on_picture > 0),
            "and the lion who opens the wall and takes that lane meets them in its middle, not only at its mouth",
        );
    }

    /// One route of this level, its fauna standing, and the number of the
    /// corridor school's members standing inside the picture's own lines
    /// at each second of it — the resolution the ask of 2026-12-16 was
    /// measured at. The loop is `run_game`'s own: physics, playback and
    /// the camera that follows it, since it is the view the school is
    /// asked at.
    fn school_on_picture_each_second(spawn: &str, script: &str, steps: u64, extra: &[&str]) -> Vec<usize> {
        let bundle = bundle_path("ena-03");
        let mut argv = vec![
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            spawn,
            "--script",
            script,
        ];
        argv.extend_from_slice(extra);
        let args = Args::parse_from(argv);
        let launch = Launch::resolve(&args).expect("launch");
        let world = World::load_headless(&args, &launch, Carry::default()).expect("world");
        let mut game = Game::empty(args);
        game.script = Some(Script::parse(script).expect("script"));
        game.world = world;
        game.run = RunState::Playing;
        let kinds: Vec<String> = game
            .world
            .level
            .as_ref()
            .expect("level")
            .manifest
            .objects
            .iter()
            .map(|object| object.kind.clone())
            .collect();
        let mut census = Vec::new();
        while game.phys_steps < steps {
            let before = game.phys_steps;
            let advanced = game.physics_tick(8.0 * PHYS_DT, steps, 8);
            if advanced == 0 {
                break;
            }
            game.sync_run_state();
            let sim_dt = (game.phys_steps - before) as f32 * PHYS_DT;
            if let Some((action, _)) = game.advance_playback(sim_dt) {
                game.follow_camera(sim_dt, action);
            }
            if !game.phys_steps.is_multiple_of(120) {
                continue;
            }
            let camera = game.world.camera.as_ref().expect("camera");
            let (left, right) = (camera.left, camera.left + camera.view_width);
            census.push(
                game.world
                    .creatures
                    .iter()
                    .filter(|fish| kinds[fish.src_index] == "PILARYB")
                    .filter(|fish| fish.centre >= left && fish.centre <= right)
                    .count(),
            );
        }
        census
    }

    #[test]
    fn ena_headless_corridor_sawfish_tracks_the_lion_inside_its_water() {
        let bundle = bundle_path("ena-03");
        let make_args = |extra: &[&str], steps: &str, script: &str| {
            let mut args = vec![
                "ll-game",
                "--headless",
                "--seed",
                "0",
                "--assets",
                bundle.to_str().expect("utf-8 bundle path"),
                "--steps",
                steps,
                "--script",
                script,
            ];
            args.extend(extra);
            Args::parse_from(args)
        };
        let (initial, _) = run_game(&make_args(&[], "1", "i1")).expect("ena-03 sawfish initial state");
        // The corridor leg aims right and drives with the swim key —
        // the syntax this level's swimmer asks (the control order of
        // 2026-12-16; `inputs.rs` §Grammar).
        let (stepped, _) =
            run_game(&make_args(&["--spawn", "2000,400"], "600", "w0.1,j5.9")).expect("ena-03 sawfish corridor state");
        let manifest = &initial.world.level.as_ref().expect("level loaded").manifest;
        let sawfish_at_spawn: Vec<_> =
            initial.world.creatures.iter().filter(|c| manifest.objects[c.src_index].kind == "PILARYB").collect();
        let sawfish_at_corridor: Vec<_> =
            stepped.world.creatures.iter().filter(|c| manifest.objects[c.src_index].kind == "PILARYB").collect();
        assert_eq!(sawfish_at_spawn.len(), 8, "unpositioned PILARYB records seed 8 corridor sawfish");
        assert_eq!(sawfish_at_corridor.len(), 8, "the school stays whole across the run");
        let lion_home = initial.world.lion.as_ref().expect("lion loaded").centre;
        for fish in &sawfish_at_spawn {
            assert!(fish.bites_on_contact(), "corridor sawfish must deal contact damage");
            assert_eq!(fish.attack_damage(), 30.0, "corridor sawfish uses unpriced hazard damage");
            assert!(fish.hp().is_infinite(), "corridor sawfish stays deathless");
            // THE OPENING IS NOT THEIRS: at the level's own spawn the
            // school is parked at its strip's far edge, east of the
            // picture — it does not patrol the opening pools the
            // level uses to teach. The school comes when the lion
            // reaches its water.
            assert!(
                fish.centre > lion_home + 640.0,
                "at spawn the school is parked east of the picture, not in the opening pools: x={} vs lion {lion_home}",
                fish.centre
            );
            // And every member is on its lane, facing its westward
            // run. Its picture is drawn UNFLIPPED that way: the
            // family's art rests west-facing, and the corridor
            // glider's draw flip follows its body alone — never the
            // row's mirror flag, which 44 of the 46 records got
            // wrong and 2 right while every sheet carries the same
            // fish (`mirrors_with_facing`, `current_frame`).
            let (_anim, _frame, mirrored) = fish.current_frame(&manifest.objects[fish.src_index]);
            assert!(!mirrored, "a west-facing run carries no drawn flip");
            assert_eq!(fish.facing, crate::lion::Facing::Left, "the authored glider runs west");
        }
        let lion_now = stepped.world.lion.as_ref().expect("lion loaded").centre;
        let mut distinct_depths = std::collections::BTreeSet::new();
        let mut on_or_near_the_picture = 0usize;
        for fish in &sawfish_at_corridor {
            // THE SCHOOL TRACKS THE LION (the owner's follow-up at the
            // corridor, 2026-12-15, docs/JOURNAL.md): the stream
            // re-arms every member around the picture he stands in —
            // no member of it stands dead water a corridor away.
            assert!(
                (fish.centre - lion_now).abs() < 1.5 * 640.0,
                "the school follows the lion's picture: x={} while the lion stands at {lion_now}",
                fish.centre
            );
            on_or_near_the_picture += 1;
            // ITS PICTURE FACES WHERE ITS BODY TRAVELS (the owner's
            // same-day follow-up: a model facing away from its motion
            // reads as swimming backwards). The family's art rests
            // west-facing; the draw flag flips it only when the body
            // faces right, whatever that body is doing — crossing or
            // hunting — and whatever its record's row flags claim.
            let (_anim, _frame, mirrored) = fish.current_frame(&manifest.objects[fish.src_index]);
            assert_eq!(mirrored, fish.facing == crate::lion::Facing::Right, "the picture turns with the body");
            distinct_depths.insert(fish.foot_line.round() as i32);
        }
        assert_eq!(on_or_near_the_picture, 8, "every member is around the lion's picture, not the map");
        assert!(distinct_depths.len() >= 4, "corridor sawfish must span upper, mid, and bottom depth lanes");
    }

    /// THE PRICE OF A MEETING, ASKED IN THE CORRIDOR'S OWN WATER: the
    /// school stands around his picture from the moment he is in it, so
    /// the ask is asked there (`ena_headless_corridor_sawfish_patrol…`
    /// walks the same run and the law of the school). A body outside the
    /// picture meets him not at all (the combat gate), so the target is
    /// a member drawn in his picture now; the price is asked per NEW
    /// meeting and the window after a hit takes the next one
    /// (`combat`'s grace law), so the walk runs until a meeting pays and
    /// the whole drop is asked — one meeting, 30 energy.
    #[test]
    fn ena_headless_corridor_sawfish_prices_one_contact_at_30() {
        // The lane is the carried water itself: stood east of the
        // corridor's first block with no key held, the current runs
        // him along his lane, the school tracks his picture, and the
        // body comes to the meet un-hit — the carry asks its price
        // exactly as the rowed lane did before the mouth moved.
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            "2100,400",
            "--steps",
            "400",
            "--script",
            "i4",
        ]);
        let (mut stepped, _) = run_game(&args).expect("ena-03 sawfish corridor state");
        let manifest = &stepped.world.level.as_ref().expect("level loaded").manifest;
        let view_left = stepped.world.camera.as_ref().map_or(0.0, |camera| camera.left);
        let fresh = stepped
            .world
            .creatures
            .iter()
            .filter(|fish| manifest.objects[fish.src_index].kind == "PILARYB")
            .find(|fish| fish.in_the_picture(view_left))
            .expect("a member of the school stands in the picture");
        let (target_x, target_y) = (fresh.centre, fresh.foot_line);
        let energy_before = stepped.world.lion.as_ref().expect("lion loaded").energy();
        let lion = stepped.world.lion.as_mut().expect("lion loaded");
        lion.centre = target_x;
        lion.foot_line = target_y;
        let mut paid = 0.0;
        for tick in 0..120 {
            let step = stepped.phys_steps + tick + 1;
            stepped.physics_tick(PHYS_DT, step, 1);
            let now = stepped.world.lion.as_ref().expect("lion loaded").energy();
            paid = energy_before - now;
            if paid > 0.0 {
                break;
            }
        }
        assert_eq!(paid, 30.0, "touching a corridor sawfish deals 30 energy damage");
    }

    /// THE CORRIDOR CARRIES HIM EAST, FROM ITS OWN MOUTH (the owner's
    /// word at this stretch, 2026-12-16, docs/JOURNAL.md, its mouth
    /// moved earlier the same day at his next word):
    /// the level's lane-block passage moves a body east at the run's
    /// corridor_current_px_s with nothing asked of him, and the passage
    /// begins at its FIRST lane block — the whole corridor is the
    /// carried second stage. Read on the body alone (`--no-creatures`),
    /// because the ask is the water's, not the fauna's: west of that
    /// line the same lion with the same stillness holds his place at
    /// the gait's own law, and east of it he crosses at the corridor's
    /// pace. The mouth this level's records give is x=1 600, its first
    /// `RBLOK`; the far wall is x=4 880, its last —
    /// `level_build::corridor_current`. The carried body stands at
    /// x=2 100 — a metre of water the old reading left calm and this
    /// one carries, which is the whole of "start earlier" at the
    /// controls.
    #[test]
    fn ena_headless_the_corridor_carries_him_from_its_mouth_and_not_before_it() {
        let west_of_the_mouth = run(&ena_headless_args(&["--no-creatures", "--spawn", "1550,480"], "600", "i5"))
            .expect("ena-03 corridor-mouth headless run");
        assert!(
            (west_of_the_mouth.lion_pos.0 - 1550.0).abs() < 1.0,
            "the water before the corridor asks nothing of a body with no key held: {:?}",
            west_of_the_mouth.lion_pos
        );
        let in_the_corridor = run(&ena_headless_args(&["--no-creatures", "--spawn", "2100,480"], "600", "i5"))
            .expect("ena-03 carried corridor headless run");
        let carried = in_the_corridor.lion_pos.0 - 2100.0;
        assert!(
            (690.0..760.0).contains(&carried),
            "five seconds of corridor is five seconds at its pace — 150 px/s less the half-second ramp: {carried}"
        );
        assert!(
            in_the_corridor.energy > 0.0,
            "the carried body pays nothing for the water itself: {}",
            in_the_corridor.energy
        );
    }

    /// THE SCHOOL BELONGS TO THE CORRIDOR AND NOT TO THE WATER EAST OF IT
    /// (the owner's word of 2026-12-16, docs/JOURNAL.md): the school's water
    /// is the lane blocks' passage, so east of its far wall no pass is drawn
    /// and none re-arms — while a body standing in the middle of that
    /// passage is still met again and again, which is the tracked-school law
    /// of 2026-12-15 standing untouched inside its own bounds.
    #[test]
    fn ena_headless_the_school_stops_at_the_corridors_far_wall() {
        let past_the_far_wall = school_on_picture_each_second("5100,450", "i20", 2_400, &[]);
        assert!(
            past_the_far_wall.iter().all(|&on_picture| on_picture == 0),
            "no member of the school crosses into a picture the corridor has left: {past_the_far_wall:?}"
        );
        let in_the_middle = school_on_picture_each_second("3200,400", "i20", 2_400, &[]);
        let crossing_seconds = in_the_middle.iter().filter(|&&on_picture| on_picture > 0).count();
        assert!(
            crossing_seconds >= in_the_middle.len() / 3,
            "the same school still comes for a body stood in its water: {crossing_seconds} of {} seconds",
            in_the_middle.len()
        );
    }

    /// PAST THE CORRIDOR'S FAR WALL THE WAY BACK IS CLOSED (the owner's
    /// word of 2026-12-16, docs/JOURNAL.md): the view gives no ground back,
    /// the same ask RAN.01's lava band already makes of `FollowCam::
    /// keep_his_ground`, and the picture's left edge becomes a face of the
    /// map for this body too (`FollowCam::his_pictures_west_face`). The run
    /// is the level's own ride route, because the level places its wall at
    /// the corridor's end and only the mount this level marks goes through
    /// it: the view runs east with the ride and the reins hold the body
    /// back at his picture's west face. Read against a control run in the
    /// level's own teaching water west of the corridor, where the view
    /// follows its lion both ways exactly as it always did.
    #[test]
    fn ena_headless_the_view_past_the_corridor_gives_no_ground_back() {
        let beyond = lion_and_camera_each_second(
            &["--no-creatures", "--give", "reins", "--spawn", "5050,480"],
            "i0.5,e0.2,i0.3,x0.5,w25.0,w25.0",
            6_000,
        );
        let (furthest_east, _) = beyond.iter().fold((0.0, 0.0), |best, &at| if at.0 > best.0 { at } else { best });
        assert!(furthest_east > 4_880.0, "the run crosses the corridor's far wall at all: {furthest_east}");
        assert!(
            beyond.windows(2).all(|pair| pair[1].1 >= pair[0].1),
            "east of the far wall the view never runs back over water he has crossed: {:?}",
            beyond.iter().map(|(_, left)| *left).collect::<Vec<_>>()
        );
        let (last_body, last_view) = *beyond.last().expect("a sampled run");
        let held_at_his_picture = last_view + 640.0 * 0.3;
        assert!(
            last_body >= held_at_his_picture - 64.0,
            "the reins row him back to his picture's west face, not into the corridor he left: {last_body} vs {held_at_his_picture}",
        );
        let teaching_water =
            lion_and_camera_each_second(&["--no-creatures", "--spawn", "1000,450"], "w0.1,j4.0,a0.1,j4.0", 960);
        assert!(
            teaching_water.windows(2).any(|pair| pair[1].1 < pair[0].1),
            "west of the corridor the view still follows its lion both ways: {:?}",
            teaching_water.iter().map(|(_, left)| *left).collect::<Vec<_>>()
        );
    }

    /// One route of this level and the pair the view and the body stand at
    /// each second of it — `(the lion's centre, the camera's left edge)`.
    /// The same loop as `school_on_picture_each_second`: it is the run the
    /// ask is made at, physics, playback and the camera that follows it.
    fn lion_and_camera_each_second(extra: &[&str], script: &str, steps: u64) -> Vec<(f32, f32)> {
        let args = ena_headless_args(extra, &steps.to_string(), script);
        let launch = Launch::resolve(&args).expect("launch");
        let world = World::load_headless(&args, &launch, Carry::default()).expect("world");
        let mut game = Game::empty(args);
        game.script = Some(Script::parse(script).expect("script"));
        game.world = world;
        game.run = RunState::Playing;
        let mut sampled = Vec::new();
        while game.phys_steps < steps {
            let before = game.phys_steps;
            let advanced = game.physics_tick(8.0 * PHYS_DT, steps, 8);
            if advanced == 0 {
                break;
            }
            game.sync_run_state();
            let sim_dt = (game.phys_steps - before) as f32 * PHYS_DT;
            if let Some((action, _)) = game.advance_playback(sim_dt) {
                game.follow_camera(sim_dt, action);
            }
            if !game.phys_steps.is_multiple_of(120) {
                continue;
            }
            let camera = game.world.camera.as_ref().expect("camera");
            let lion = game.world.lion.as_ref().expect("lion");
            sampled.push((lion.centre, camera.left));
        }
        sampled
    }

    /// The flags every headless run of this level shares: the bundle, the
    /// seed the anchors replay on, the bound and the keys.
    fn ena_headless_args(extra: &[&str], steps: &str, script: &str) -> Args {
        let bundle = bundle_path("ena-03");
        let mut args = vec![
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            steps,
            "--script",
            script,
        ];
        args.extend(extra);
        Args::parse_from(args)
    }

    /// THE REINS ROUTE, END TO END, WITH ITS RE-PINNED NUMBERS (2026-12-17).
    /// The script stands unchanged; what moved is where its one held `x` press
    /// puts its bolts. Since the shot's moment became its pose's throw row —
    /// the wind-up's END, docs/engine-conventions.md and the dated JOURNAL
    /// entry — the bolts ask while the lion is level and high at the shaft's
    /// top, their line sails over the upper perlopl rung (and reaches a
    /// `RYBKA` far out), so the route grazes five rungs where the old ask
    /// grazed four. The route still demonstrates what it was written for:
    /// the gauntlet counts its touches and the pocket's reins are collected.
    #[test]
    fn ena_headless_reins_route_collects_reins_and_counts_its_rung_grazes() {
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            "1400",
            "--script",
            "u0.05,j3.3,x1.5,w0.05,j2.2,d0.05,j3.3",
        ]);
        let (game, report) = run_game(&args).expect("ena-03-reins headless route");
        assert_eq!(game.world.inventory.count(ItemKind::Reins), 1, "route collects reins at the coral pocket");
        assert_eq!(report.energy, 75.0, "five PERLOPL rung touches cost 25 energy");
        assert!((report.lion_pos.0 - 309.6).abs() < 2.0, "lion finishes inside pocket: {:?}", report.lion_pos);
    }

    #[test]
    fn ena_headless_crown_route_breaches_skala_wall_and_reveals_checkpoint() {
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--no-creatures",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            "1500,500",
            "--steps",
            "3400",
            "--script",
            "w0.1,j5.9,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i3.0,u0.05,j1.4,a0.05,j3.0",
        ]);
        let (game, report) = run_game(&args).expect("ena-03-crown headless route");
        assert_eq!(
            game.world.checkpoint,
            (1500.0, 350.0),
            "four harpoon bolts at the mark breach SKALA and reveal the KORONA checkpoint"
        );
        assert_eq!(report.energy, 100.0);
    }

    /// THE MARK-ZONE LAW AT THE CORRIDOR'S WEST END, END TO END: four
    /// bullseye bolts (each released by an `i` leg so each is its own press)
    /// stand up the wall's stages and take it down; the corridor then opens
    /// for the swim. The lion carries no reins, so the ride's mark at
    /// (5 044,444)-(5 056,456) asks nothing of him and the east wall holds
    /// him at x=5 138 — reaching x=5 138 at all is the proof the wall fell,
    /// since a standing wall holds the approach at x=1 531 at every line of
    /// the passage (`surfaces::stair_west_line`, measured 2026-12-15). The
    /// line asked here is foot 450: the mark's band runs to y=525 and the
    /// foot stone the level set under the wall keeps its own low faces from
    /// y=499 down, so a body along the sand is held at x=1 702 whether the
    /// wall stands or not — the way the wall was taken down to open is the
    /// water above that stone (the owner's ruling of the same day).
    #[test]
    fn ena_headless_gaps_route_without_reins_refuses_mount_at_east_wall() {
        let bundle = bundle_path("ena-03");
        let script =
            "w0.1,j2.9,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,x1.5,i2.5,i2.0,w0.1,j25.0,w0.1,j25.0,w0.1,j10.0";
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--no-creatures",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            "1450,450",
            "--steps",
            "12000",
            "--script",
            script,
        ]);
        let report = run(&args).expect("ena-03-gaps headless route");
        assert!(!report.level_change_asked, "arriving without reins equipped must not start seahorse ride");
        assert_eq!(report.selected_item, Some(ItemKind::Machete));
        assert!(
            (report.lion_pos.0 - 5138.0).abs() < 2.0,
            "held at east wall past the fallen wall's line: {:?}",
            report.lion_pos
        );
    }

    /// THE RIDE'S OWN SCENARIO: the reins in hand and their key at the
    /// mark the level places beside the seahorse seats the pair
    /// (`lion/ride/step.rs`), and the ride runs east to the mark the
    /// level stands at its own corridor mouth — the east face of its
    /// `ZONE` (5 170,0,5 300,1000) at x=5 300 — the one exit the seated
    /// pair's rows walk, which ends the level. The ride law belongs to the
    /// mark and the key, not to the walk that gets a body there, so the
    /// scenario stands at the mark itself; `--no-creatures` keeps the
    /// corridor's animals out of the picture, the mount and its mark the
    /// level placed stay in it (`world/level_records.rs` clears only
    /// `world.creatures`). CITED AS REPLACED, this scenario's own earlier
    /// ends, in order (docs/JOURNAL.md, 2026-12-16): the corridor mark at
    /// x=6 515 (the owner's word of 2026-12-13) and the map's own edge at
    /// x=7 500 (his word at the window on 2026-12-16, redrawn the same
    /// day at the end of the line he drew from the meet).
    #[test]
    fn ena_headless_reins_key_at_the_mark_completes_seahorse_ride_and_level_finish() {
        let bundle = bundle_path("ena-03");
        let script = "i0.5,e0.2,i0.3,x0.5,w25.0,w25.0";
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--no-creatures",
            "--give",
            "reins",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            "5050,480",
            "--steps",
            "3600",
            "--script",
            script,
        ]);
        let report = run(&args).expect("ena-03-ride headless scenario");
        assert!(report.level_change_asked, "the ride to the corridor's mark must complete the level finish");
        assert_eq!(report.action, Action::ChangeLevel);
        assert_eq!(report.selected_item, Some(ItemKind::Reins));
        assert!(
            (report.lion_pos.0 - (5_300.0 - crate::lion::BODY_HALF)).abs() < 2.0,
            "rode to the mark the level stands at its corridor mouth: {:?}",
            report.lion_pos
        );
        assert_eq!(report.lives, 5);
    }

    /// THE DEBUG FLAGS, END TO END (vehicle re-cut 2026-12-17): the reins
    /// route above no longer reaches the pocket under `--god` because its
    /// held `x` press now asks at its pose's throw row — its bolts sail over
    /// the upper perlopl rung and the lion stands held at the shaft wall. The
    /// vehicle here sinks straight into the coral pocket instead: the `KRAB`
    /// on the pocket floor is the `--god` witness (un-guarded that dive costs
    /// 30 energy), the pocket's reins are the collection witness, and the
    /// cleared anchors and drips are the `--no-hazards` witness — the level's
    /// own ceiling points and chain-hung anchors, load-side, route-independent.
    #[test]
    fn debug_flags_god_no_hazards_and_trace_every_behave_cleanly() {
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--god",
            "--no-hazards",
            "--trace-every",
            "200",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            "309,430",
            "--steps",
            "1400",
            "--script",
            "d0.05,j3.3",
        ]);
        let (game, report) = run_game(&args).expect("ena-03 debug flags run");
        assert_eq!(report.energy, 100.0, "--god prevents the pocket KRAB's blow");
        assert_eq!(game.world.anchors.len(), 0, "--no-hazards clears ENA.03 chain-hung anchors");
        assert_eq!(game.world.drips.len(), 0, "--no-hazards clears ENA.03 ceiling drips");
        assert_eq!(game.world.inventory.count(ItemKind::Reins), 1, "debug flags preserve item collection");
    }

    #[test]
    fn ena_headless_audio_bank_and_cues_trigger() {
        let bundle = bundle_path("ena-03");
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--no-creatures",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--spawn",
            "1500,500",
            "--steps",
            "3400",
            "--script",
            "w0.1,j5.9,x0.5,i1.5,x0.5,i1.5,x0.5,i1.5,x0.5,i3.0,u0.05,j1.4,a0.05,j3.0",
        ]);
        let launch = Launch::resolve(&args).expect("launch resolves");
        let script = args.script.as_deref().map(Script::parse).transpose().expect("script parses");
        let mut world = World::load_headless(&args, &launch, Carry::default()).expect("load ena-03");
        world.sound = crate::sound::Sound::open_for_tests(&bundle);
        let mut game = Game::empty(args);
        game.script = script;
        game.world = world;
        game.run = RunState::Playing;

        let mut heard = std::collections::BTreeSet::new();
        for _ in 0..3_400 {
            let advanced = game.physics_tick(PHYS_DT, 3_400, 1);
            if advanced == 0 {
                break;
            }
            for voice in crate::sound::tests::sounding(&game.world.sound) {
                heard.insert(voice);
            }
            game.sync_run_state();
            if let Some((action, _)) = game.advance_playback(PHYS_DT) {
                game.follow_camera(PHYS_DT, action);
            }
        }
        assert!(heard.contains("harpun.wav"), "harpoon firing triggers harpun.wav; heard: {heard:?}");
        assert!(
            heard.contains("korona.wav"),
            "crossing the revealed SKALA checkpoint triggers korona.wav; heard: {heard:?}"
        );
    }

    #[test]
    fn wireframe_box_sprites_emit_four_edges_per_box() {
        let tex = ll_render::TexId::zero();
        let sprites = crate::gadgets::wireframe_box_sprites(&[(10.0, 20.0, 50.0, 80.0)], tex);
        assert_eq!(sprites.len(), 4);
        assert_eq!(sprites[0].dst, [10.0, 20.0, 40.0, 1.0]);
        assert_eq!(sprites[1].dst, [10.0, 79.0, 40.0, 1.0]);
        assert_eq!(sprites[2].dst, [10.0, 20.0, 1.0, 60.0]);
        assert_eq!(sprites[3].dst, [49.0, 20.0, 1.0, 60.0]);
    }
}
