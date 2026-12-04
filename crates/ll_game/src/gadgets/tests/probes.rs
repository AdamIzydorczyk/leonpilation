//! The rope's numbers, printed, not asserted.
//!
//! These are the measurements the rope laws in `gadgets.rs` and
//! `docs/gameplay-mechanics.md` quote. They are `#[ignore]`d on
//! purpose: a probe answers "what is the number today", so it cannot
//! fail, and what this module keeps is a refusal — a pin. Run one by
//! hand:
//!
//! ```text
//! cargo test -q -p ll_game --lib gadgets::tests::probes -- --ignored --nocapture
//! ```
//!
//! with `PROBE_SCRIPT='i1.2,w1.6,j0.4,w2.4'` (the key script in the
//! engine's own letters — `w`/`a` hold a direction, `j` presses jump,
//! `i` asks nothing — each followed by its seconds) and
//! `PROBE_BOUNCE=300` to move one tunable for a single run. The pins
//! beside them — `the_ropes_surface_is_the_line_its_picture_draws`,
//! `the_ropes_three_deflections_answer_three_places`,
//! `the_ropes_bend_carries_him_across_to_the_ground_its_branch_stands_on`
//! — are what refuse when these numbers move.

use super::*;

#[test]
#[ignore]
fn chain_probe_prints_the_walk() {
    let level = zaria02();
    let obj = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let mut t = Tunables::default();
    if let Ok(b) = std::env::var("PROBE_BOUNCE") {
        t.rope_bounce = b.parse().unwrap();
    }
    let mut last_dir = 0i32;
    let script: Vec<(f32, i32, bool)> = std::env::var("PROBE_SCRIPT")
        .unwrap_or_else(|_| "i1.2,w1.1,j0.4,w2.4".into())
        .split(',')
        .map(|s| {
            let k = s.as_bytes();
            let dir = match k[0] as char {
                'w' => 1,
                'a' => -1,
                'j' => last_dir,
                _ => 0,
            };
            last_dir = dir;
            (s[1..].parse().unwrap(), dir, k[0] as char == 'j')
        })
        .collect();
    let (ca, cx, cy, cg) = chain_run(obj, &level, Some(&art), &t, &script);
    println!("CHAIN_RUN x={cx:.1} y={cy:.1} grounded={cg} caught={ca:?}");
    let terrain = zaria02_terrain(&level);
    let mut g = Gadget::from_placed(0, obj, t).expect("the rope is built");
    let middle = {
        let (l, r) = (obj.collision[0].x as f32, obj.collision[1].x as f32);
        l + (t.spring_start + t.spring_stop) * 0.5 * (r - l)
    };
    let mut lion = Lion::new(middle, 150.0, t);
    let mut was_ground = false;
    let mut caught = Vec::new();
    let (mut take_y, mut apex) = (0.0f32, 0.0f32);
    for (n, (seconds, dir, jump_now)) in script.iter().enumerate() {
        for i in 0..(*seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir: *dir,
                push: *dir,
                jump_pressed: *jump_now && i == 0,
                jump_held: *jump_now,
                ..StepInput::default()
            };
            let took = step_together(&mut lion, &input, &terrain, &mut g, obj, Some(&art), &t);
            if took {
                caught.push((n, lion.x));
                take_y = lion.y;
            }
            apex = apex.max(take_y - lion.y);
            if lion.on_level_ground() != was_ground {
                println!(
                    "  t={} step={} {} x={:.0} y={:.0} state={}",
                    n,
                    i,
                    if lion.on_level_ground() { "landed" } else { "left" },
                    lion.x,
                    lion.y,
                    obj.anims[g.state_index()].state
                );
                was_ground = lion.on_level_ground();
            }
        }
    }
    println!(
        "END x={:.1} y={:.1} grounded={} apex={:.0} caught={:?}",
        lion.x,
        lion.y,
        lion.on_level_ground(),
        apex,
        caught
    );
}

#[test]
#[ignore]
fn rope_bend_probe_prints_the_formats() {
    let level = zaria02();
    let obj = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let rest = art.row(0, 0).unwrap();
    for (i, a) in obj.anims.iter().enumerate() {
        let mut peak = 0.0f32;
        let mut at = 0.0f32;
        for f in 0..8u32 {
            if let Some(row) = art.row(i, f as usize) {
                for x in 476..936 {
                    if let (Some(now), Some(was)) = (row.at(x as f32), rest.at(x as f32))
                        && now - was > peak
                    {
                        peak = now - was;
                        at = x as f32;
                    }
                }
            }
        }
        println!("state {i} `{}` sheet={} bend={:?} peak=+{peak:.0} at x={at:.0}", a.state, a.sheet, art.bend(i),);
    }
    for x in [623, 640, 660, 695, 711, 730, 760, 780, 799] {
        let authored = 235.0 + (230.0 - 235.0) * (x as f32 - 490.0) / 205.0;
        println!(
            "surface at x={x}: drawn={:?} authored={authored:.1} delta={:?}",
            rest.at(x as f32),
            rest.at(x as f32).map(|v| v - authored)
        );
    }
    for x in [630.0, 660.0, 700.0, 711.0, 730.0, 760.0, 795.0] {
        println!("ask at x={x}: {}", deflection_ask(obj, Some(&art), x));
    }
    println!("no-art ask: {}", deflection_ask(obj, None, 660.0));
}

#[test]
#[ignore]
fn rope_states_print_their_keys() {
    let level = zaria02();
    for (i, a) in zaria02_rope(&level).anims.iter().enumerate() {
        println!(
            "state {i} `{}` sheet={} first={:?} n={}",
            a.state,
            a.sheet,
            a.transitions.first(),
            a.transitions.len()
        );
    }
}

/// ZARIA.02's three `JBRANCH` plants, grown as its water grows them: the
/// can's answer, the `A_GROW` rows, and the hand-off that lays the shape.
fn grown_chain<'a>(
    level: &'a ll_cook::manifest::Manifest,
    terrain: &mut crate::terrain::Terrain,
    t: Tunables,
) -> (Vec<&'a PlacedObject>, Vec<Gadget>) {
    let plants: Vec<&PlacedObject> = level.objects.iter().filter(|o| o.kind == "JBRANCH").collect();
    assert_eq!(plants.len(), 3, "the level stairs exactly three branches");
    let mut gadgets: Vec<Gadget> = Vec::new();
    for (i, obj) in plants.iter().enumerate() {
        let mut g = Gadget::from_placed(i, obj, t).expect("the plant is built");
        assert!(g.answer(obj, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
        for _ in 0..(30.0 / PHYS_DT) as u32 {
            let was = obj.anims[g.state_index()].state.clone();
            g.step(obj, PHYS_DT);
            lay_grown_plant(obj, &was, g.state_index(), terrain);
            if obj.anims[g.state_index()].state == "A_WAIT" && g.held() {
                break;
            }
        }
        let foot = obj.collision.iter().max_by_key(|p| p.x).expect("the grown shape");
        println!(
            "branch at ({},{}) laid ({})..({}) feet {},{:?} state {}",
            obj.pos.x,
            obj.pos.y,
            obj.collision.first().expect("two points").x,
            foot.x,
            obj.collision.first().expect("two points").y,
            foot.y,
            obj.anims[g.state_index()].state
        );
        gadgets.push(g);
    }
    (plants, gadgets)
}

/// The engine's own script letters — `w`/`a` hold a direction, `j` presses
/// and holds jump with the last held direction, `i` asks nothing — each
/// followed by its seconds, comma-separated.
fn keys(script: &str) -> Vec<(f32, i32, bool)> {
    let mut last_dir = 0i32;
    script
        .split(',')
        .map(|s| {
            let k = s.as_bytes();
            let dir = match k[0] as char {
                'w' => 1,
                'a' => -1,
                'j' => last_dir,
                _ => 0,
            };
            last_dir = dir;
            (s[1..].parse().unwrap(), dir, k[0] as char == 'j')
        })
        .collect()
}

/// One run over the grown chain: a lion at `(x,y)`, the script, and every
/// print a reading needs — the springs as they fire, every surface change,
/// the end state. This is the engine's loop in the engine's order; a probe
/// answers "what is the number today" and cannot fail.
#[allow(clippy::too_many_arguments)]
fn walk_chain(
    lion_at: [f32; 2],
    script: &str,
    plants: &[&PlacedObject],
    gadgets: &mut [Gadget],
    terrain: &mut crate::terrain::Terrain,
    world_w: f32,
    t: Tunables,
) {
    let mut lion = Lion::new(lion_at[0], lion_at[1], t);
    let segs = keys(script);
    let mut apex = lion.y;
    let mut was_ground = lion.grounded();
    for (n, (seconds, dir, jump)) in segs.iter().enumerate() {
        for i in 0..(*seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir: *dir,
                push: *dir,
                jump_pressed: *jump && i == 0,
                jump_held: *jump,
                ..StepInput::default()
            };
            lion.step(&input, terrain, world_w);
            let pre_vy = lion.vy;
            for (gi, obj) in plants.iter().enumerate() {
                let was = obj.anims[gadgets[gi].state_index()].state.clone();
                gadgets[gi].step(obj, PHYS_DT);
                lay_grown_plant(obj, &was, gadgets[gi].state_index(), terrain);
                spring_the_jump(&mut gadgets[gi], obj, &mut lion, &t);
            }
            if lion.vy < pre_vy - 10.0 {
                println!("  t={n} step={i} SPRING at x={:.0} y={:.0}, let go at {:.0}", lion.x, lion.y, -lion.vy);
            }
            apex = apex.min(lion.y);
            if lion.grounded() != was_ground {
                println!(
                    "  t={n} step={i} {} x={:.0} y={:.0}",
                    if lion.grounded() { "stood" } else { "left" },
                    lion.x,
                    lion.y
                );
                was_ground = lion.grounded();
            }
        }
    }
    println!("END x={:.1} y={:.1} grounded={} apex_up={:.0}", lion.x, lion.y, lion.grounded(), lion_at[1] - apex);
}

/// Read a `x,y` pair out of an environment value.
fn pair(text: &str) -> [f32; 2] {
    let mut p = text.split(',');
    [p.next().unwrap().parse().unwrap(), p.next().unwrap().parse().unwrap()]
}

/// ZARIA.02's branch chain, printed. The three `JBRANCH` plants the level
/// stairs up the right wall — (1308,575), (1140,440), (1138,275) — grown
/// as its water grows them, then one hop taken per run. Move one knob per
/// run with `PROBE_SPRING=500` (the plant's own `plant_spring`). A probe
/// answers "what is the number today", so it cannot fail; the reading of
/// its output — which takeoff reaches which branch at which spring — is
/// what the constant's table and the law quote.
///
/// `PROBE_DROP` asks one single-hop measurement: the pair `x,y` is a
/// free-air spawn above a branch — the fall onto it is the spring's
/// landing edge — and the part after `:` is the rest of the script (the
/// engine's own letters), prepended with a short fall. The far platform
/// a carry reaches (or the valley under a missed one) is the answer.
/// `PROBE_SPAWN`/`PROBE_HOP` run a scripted chain instead.
#[test]
#[ignore]
fn branch_chain_probe_prints_the_hops() {
    let level = zaria02();
    let world_w = level.level.world_size.w as f32;
    let mut terrain = zaria02_terrain(&level);
    let mut t = Tunables::default();
    if let Ok(s) = std::env::var("PROBE_SPRING") {
        t.plant_spring = s.parse().unwrap();
    }
    println!("PLANT_SPRING={} jump_velocity={}", t.plant_spring, t.jump_velocity);
    let (plants, mut gadgets) = grown_chain(&level, &mut terrain, t);

    // A single-hop run answers one gap at a time: spawn free-air above a
    // branch (the fall onto it is the spring's landing edge) and hold the
    // steer given after `:`.
    if let Ok(d) = std::env::var("PROBE_DROP") {
        let (spawn, rest) = match d.split_once(':') {
            Some((p, s)) => (p.to_string(), s.to_string()),
            None => (d.clone(), "i3.5".to_string()),
        };
        walk_chain(pair(&spawn), &format!("i0.35,{rest}"), &plants, &mut gadgets, &mut terrain, world_w, t);
        return;
    }
    let spawn = std::env::var("PROBE_SPAWN").map(|s| pair(&s)).unwrap_or([1330.0, 570.0]);
    walk_chain(
        spawn,
        &std::env::var("PROBE_HOP").unwrap_or_else(|_| "a0.15,j0.9,i2".into()),
        &plants,
        &mut gadgets,
        &mut terrain,
        world_w,
        t,
    );
}
