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

    #[test]
    fn ena_headless_corridor_sawfish_patrol_and_damage_on_contact() {
        let bundle = bundle_path("ena-03");
        let make_args = |steps: &str| {
            Args::parse_from([
                "ll-game",
                "--headless",
                "--seed",
                "0",
                "--assets",
                bundle.to_str().expect("utf-8 bundle path"),
                "--steps",
                steps,
                "--script",
                "i1",
            ])
        };
        let (initial, _) = run_game(&make_args("1")).expect("ena-03 sawfish initial state");
        let (mut stepped, _) = run_game(&make_args("120")).expect("ena-03 sawfish stepped state");
        let manifest = &initial.world.level.as_ref().expect("level loaded").manifest;
        let sawfish_initial: Vec<_> =
            initial.world.creatures.iter().filter(|c| manifest.objects[c.src_index].kind == "PILARYB").collect();
        let sawfish_stepped: Vec<_> =
            stepped.world.creatures.iter().filter(|c| manifest.objects[c.src_index].kind == "PILARYB").collect();
        assert_eq!(sawfish_initial.len(), 8, "unpositioned PILARYB records seed 8 corridor sawfish");
        let mut distinct_depths = std::collections::BTreeSet::new();
        for (before, after) in sawfish_initial.iter().zip(sawfish_stepped.iter()) {
            assert!(
                before.centre > 1700.0 && before.centre < 4880.0,
                "sawfish must patrol east of KORONA inside the RBLOK corridor, got x={}",
                before.centre
            );
            assert!(before.bites_on_contact(), "corridor sawfish must deal contact damage");
            assert_eq!(before.attack_damage(), 30.0, "corridor sawfish uses unpriced hazard damage");
            assert!(before.hp().is_infinite(), "corridor sawfish stays deathless");
            assert!((after.centre - before.centre).abs() > 20.0, "corridor sawfish must cruise across the corridor");
            distinct_depths.insert(before.foot_line.round() as i32);
        }
        assert!(distinct_depths.len() >= 4, "corridor sawfish must span upper, mid, and bottom depth lanes");

        // Place Leon directly on the first sawfish's body and verify body-contact damage applies.
        let target_x = sawfish_stepped[0].centre;
        let target_y = sawfish_stepped[0].foot_line;
        let lion = stepped.world.lion.as_mut().expect("lion loaded");
        lion.centre = target_x;
        lion.foot_line = target_y;
        let energy_before = lion.energy();
        let target_step = stepped.phys_steps + 10;
        stepped.physics_tick(10.0 * PHYS_DT, target_step, 10);
        let energy_after = stepped.world.lion.as_ref().expect("lion loaded").energy();
        assert_eq!(energy_before - energy_after, 30.0, "touching a corridor sawfish deals 30 energy damage");
    }

    #[test]
    fn ena_headless_reins_route_collects_reins_and_keeps_energy_80() {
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
            "u3.3,x1.5,w2.2,d3.3",
        ]);
        let (game, report) = run_game(&args).expect("ena-03-reins headless route");
        assert_eq!(game.world.inventory.count(ItemKind::Reins), 1, "route collects reins at the coral pocket");
        assert_eq!(report.energy, 80.0, "four PERLOPL rung touches cost 20 energy");
        assert!((report.lion_pos.0 - 304.6).abs() < 2.0, "lion finishes inside pocket: {:?}", report.lion_pos);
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
            "2600",
            "--script",
            "w6.0,x0.5,i1.5,x0.5,i1.5,x0.5,i3.0,u1.4,a3.0",
        ]);
        let (game, report) = run_game(&args).expect("ena-03-crown headless route");
        assert_eq!(
            game.world.checkpoint,
            (1500.0, 350.0),
            "three harpoon bolts breach SKALA and reveal the KORONA checkpoint"
        );
        assert_eq!(report.energy, 100.0);
    }

    #[test]
    fn ena_headless_gaps_route_without_reins_refuses_mount_at_east_wall() {
        let bundle = bundle_path("ena-03");
        let script = "u3.3,x1.5,w2.2,d3.3,u3.4,w1.0,a1.5,u0.5,a1.5,u0.5,a1.5,u0.5,a1.0,d3.1,d1.0,\
            W1.2,W2.0,W2.0,d0.4,u0.3,W2.0,W2.0,W2.0,W2.0,d2.0,W2.0,u1.6,W2.0,W2.0,W2.0,W2.0,\
            W2.0,W2.0,W2.0,W2.0,d0.3,W2.0,W2.0,W2.0,u0.6,W3.0,W3.0,W3.0,W3.0,W3.0,W3.0,W3.0,w25.0,w25.0";
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            "24000",
            "--script",
            script,
        ]);
        let report = run(&args).expect("ena-03-gaps headless route");
        assert!(!report.level_change_asked, "arriving without reins equipped must not start seahorse ride");
        assert_eq!(report.selected_item, Some(ItemKind::Machete));
        assert!((report.lion_pos.0 - 5138.0).abs() < 2.0, "held at east wall: {:?}", report.lion_pos);
    }

    #[test]
    fn ena_headless_corridor_route_completes_seahorse_ride_and_level_finish() {
        let bundle = bundle_path("ena-03");
        let script = "u3.3,x1.5,w2.2,d3.3,u3.4,w1.0,a1.5,u0.5,a1.5,u0.5,a1.5,u0.5,a1.0,d3.1,d1.0,\
            W1.2,W2.0,W2.0,d0.4,u0.3,W2.0,W2.0,W2.0,W2.0,d2.0,W2.0,u1.6,W2.0,W2.0,W2.0,W2.0,\
            W2.0,W2.0,W2.0,W2.0,d0.3,W2.0,W2.0,W2.0,u0.6,W3.0,W3.0,W3.0,W3.0,W3.0,W3.0,W3.0,\
            e0.2,w7.5,d1.0,u0.3,a1.0,x1.0,w4.0,u3.1,w25.0";
        let args = Args::parse_from([
            "ll-game",
            "--headless",
            "--seed",
            "0",
            "--assets",
            bundle.to_str().expect("utf-8 bundle path"),
            "--steps",
            "24000",
            "--script",
            script,
        ]);
        let report = run(&args).expect("ena-03-corridor headless route");
        assert!(report.level_change_asked, "full ENA.03 corridor route must complete level finish");
        assert_eq!(report.action, Action::ChangeLevel);
        assert_eq!(report.selected_item, Some(ItemKind::Reins));
        assert!((report.lion_pos.0 - 6515.6).abs() < 2.0, "reached corridor end mark: {:?}", report.lion_pos);
        assert_eq!(report.lives, 5);
    }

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
            "--steps",
            "1400",
            "--script",
            "u3.3,x1.5,w2.2,d3.3",
        ]);
        let (game, report) = run_game(&args).expect("ena-03 debug flags run");
        assert_eq!(report.energy, 100.0, "--god prevents all PERLOPL damage along the reins route");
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
            "2600",
            "--script",
            "w6.0,x0.5,i1.5,x0.5,i1.5,x0.5,i3.0,u1.4,a3.0",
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
        for _ in 0..2600 {
            let advanced = game.physics_tick(PHYS_DT, 2600, 1);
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
