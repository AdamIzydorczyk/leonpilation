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
