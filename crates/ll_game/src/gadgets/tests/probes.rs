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
    for (n, &(seconds, dir, jump_now)) in script.iter().enumerate() {
        for i in 0..(seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir,
                push: dir,
                jump_pressed: jump_now && i == 0,
                jump_held: jump_now,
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

/// The three surfaces the engine would lay for these plants, read from
/// their own grown pictures exactly as `assets::read_plants` reads them at
/// load — the order of `plants`, so a probe measures what the game does.
fn grown_surfaces(level: &ll_cook::manifest::Manifest, plants: &[&PlacedObject]) -> Vec<crate::plant_art::PlantArt> {
    let read = zaria02_plants(level);
    plants
        .iter()
        .map(|p| {
            read.iter()
                .find(|(_, o, _)| o.pos == p.pos)
                .map(|(_, _, a)| a.clone())
                .expect("this plant's grown picture is measurable")
        })
        .collect()
}

/// ZARIA.02's three `JBRANCH` plants, grown as its water grows them: the
/// can's answer, the `A_GROW` rows, and the hand-off that lays the shape.
fn grown_chain<'a>(
    level: &'a ll_cook::manifest::Manifest,
    terrain: &mut crate::terrain::Terrain,
    t: Tunables,
) -> (Vec<&'a PlacedObject>, Vec<Gadget>, Vec<crate::plant_art::PlantArt>) {
    let plants: Vec<&PlacedObject> = level.objects.iter().filter(|o| o.kind == "JBRANCH").collect();
    assert_eq!(plants.len(), 3, "the level stairs exactly three branches");
    let arts = grown_surfaces(level, &plants);
    let mut gadgets: Vec<Gadget> = Vec::new();
    for (i, obj) in plants.iter().enumerate() {
        let mut g = Gadget::from_placed(i, obj, t).expect("the plant is built");
        assert!(g.answer(obj, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
        for _ in 0..(30.0 / PHYS_DT) as u32 {
            let was = obj.anims[g.state_index()].state.clone();
            g.step(obj, PHYS_DT);
            lay_grown_plant(obj, &was, g.state_index(), Some(&arts[i]), terrain);
            if obj.anims[g.state_index()].state == "A_WAIT" && g.held() {
                break;
            }
        }
        let laid = plant_surface(obj, Some(&arts[i]));
        println!(
            "branch at ({},{}) laid {} points from ({},{}) to ({},{}) — record said ({},{})..({},{}) — state {}",
            obj.pos.x,
            obj.pos.y,
            laid.len(),
            laid.first().expect("a surface").x,
            laid.first().expect("a surface").y,
            laid.last().expect("a surface").x,
            laid.last().expect("a surface").y,
            obj.collision.first().expect("two points").x,
            obj.collision.first().expect("two points").y,
            obj.collision.last().expect("two points").x,
            obj.collision.last().expect("two points").y,
            obj.anims[g.state_index()].state
        );
        gadgets.push(g);
    }
    (plants, gadgets, arts)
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
    arts: &[crate::plant_art::PlantArt],
    terrain: &mut crate::terrain::Terrain,
    world_w: f32,
    t: Tunables,
) {
    let mut lion = Lion::new(lion_at[0], lion_at[1], t);
    let segs = keys(script);
    let mut apex = lion.y;
    let mut was_ground = lion.grounded();
    for (n, &(seconds, dir, jump)) in segs.iter().enumerate() {
        for i in 0..(seconds / PHYS_DT) as u32 {
            let input =
                StepInput { dir, push: dir, jump_pressed: jump && i == 0, jump_held: jump, ..StepInput::default() };
            lion.step(&input, terrain, world_w);
            let pre_vy = lion.vy;
            for (gi, obj) in plants.iter().enumerate() {
                let was = obj.anims[gadgets[gi].state_index()].state.clone();
                gadgets[gi].step(obj, PHYS_DT);
                lay_grown_plant(obj, &was, gadgets[gi].state_index(), Some(&arts[gi]), terrain);
                spring_the_jump(&mut gadgets[gi], obj, Some(&arts[gi]), &mut lion, &t);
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

/// The y of a grown shape at one x.
fn surface_at(poly: &[ll_cook::manifest::PointI32], x: f32) -> f32 {
    poly.windows(2)
        .find(|w| x >= w[0].x.min(w[1].x) as f32 && x <= w[0].x.max(w[1].x) as f32)
        .map(|w| {
            let t = (x - w[0].x as f32) / (w[1].x as f32 - w[0].x as f32);
            w[0].y as f32 + (w[1].y as f32 - w[0].y as f32) * t
        })
        .unwrap()
}

/// DOES THE LAID SHAPE HOLD HIM, AND DOES IT THROW HIM WHEN HE ASKS?
/// One branch, one x: an 8 px settle — too small a fall for a landing
/// ask, inside the step that keeps feet attached — so the answer to "he
/// stands there" is the walking query alone; then a jump pressed while
/// standing, the let-go and the apex. 2026-12-05, the user: "only
/// second branch is solid after grown and keep lion", "third and first
/// branch not react propertly on jump, it should throw up when lion
/// staying on them nad press jump".
#[allow(clippy::too_many_arguments)]
fn stand_probe_asks(
    which: usize,
    x: f32,
    above: f32,
    grown: &mut [(&PlacedObject, Gadget)],
    arts: &[crate::plant_art::PlantArt],
    terrain: &mut crate::terrain::Terrain,
    world_w: f32,
    t: Tunables,
) {
    let obj = grown[which].0;
    let surface = plant_surface(obj, arts.get(which));
    // A stand asked west of the shape begins on the level's ground there;
    // the height it steps down to is the shape's west end.
    let at = f32::max(x, surface[0].x as f32);
    let y = surface_at(&surface, at);
    println!(
        "branch {which} at ({},{}) laid ({},({}))..({},({})) — ask at x={x}",
        obj.pos.x,
        obj.pos.y,
        surface.first().expect("a surface").x,
        surface.first().expect("a surface").y,
        surface.last().expect("a surface").x,
        surface.last().expect("a surface").y,
    );
    let script: &str = match above {
        f if f > 0.0 => "i0.4,i0.4,i0.4",
        _ => "w0.8,i0.4",
    };
    // Asked from the west, he arrives the way the level's own approach
    // brings him: down onto its ground, then walking.
    let above = if above == 0.0 { -40.0 } else { above };
    for (label, script) in [("walk/stand", script), ("press", "i0.3,j1.5,i1.0")] {
        let mut lion = Lion::new(x, y - above, t);
        let mut apex = y - above;
        let mut let_go = 0.0f32;
        let segs = keys(script);
        for &(seconds, dir, jump) in &segs {
            for i in 0..(seconds / PHYS_DT) as u32 {
                let input =
                    StepInput { dir, push: dir, jump_pressed: jump && i == 0, jump_held: jump, ..StepInput::default() };
                lion.step(&input, terrain, world_w);
                let pre = lion.vy;
                for (gi, (o, g)) in grown.iter_mut().enumerate() {
                    let was = obj.anims[g.state_index()].state.clone();
                    g.step(o, PHYS_DT);
                    lay_grown_plant(o, &was, g.state_index(), arts.get(gi), terrain);
                    spring_the_jump(g, o, arts.get(gi), &mut lion, &t);
                }
                if jump && i == 0 {
                    let_go = lion.vy;
                }
                if lion.vy < pre - 10.0 {
                    println!("  {label}: SPRING at x={:.0} y={:.0}, let go at {:.0}", lion.x, lion.y, -lion.vy);
                }
                apex = apex.min(lion.y);
            }
        }
        println!(
            "  {label}: grounded={} x={:.0} y={:.0} press_vy={let_go:.0} apex_up={:.0} state={}",
            lion.grounded(),
            lion.x,
            lion.y,
            y - apex,
            obj.anims[grown[which].1.state_index()].state
        );
    }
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
/// `PROBE_STAND="0 1@40% 2@70%"` asks the standing question from above —
/// an 8 px settle, too small a fall for a landing ask — per branch ("does
/// the laid shape hold him, and does it throw him when he presses jump"):
/// an index, optionally `@x` (a percent of the shape's width).
/// `PROBE_WALK="0 2@-60"` asks it the way the level's own approach
/// brings him: from the level's ground `x` px west of the shape's west
/// end (a bare index is its west end), walking east.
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
    let (plants, mut gadgets, arts) = grown_chain(&level, &mut terrain, t);

    // "He walks the level's ground up to it and onto it" — the chain's
    // real approach: a step, not a fall. Same standing question after.
    if let Ok(s) = std::env::var("PROBE_WALK") {
        for spec in s.split_whitespace() {
            let (which, at) = spec.split_once('@').unwrap_or((spec, "0%"));
            let which = which.parse::<usize>().unwrap();
            let laid = plant_surface(plants[which], Some(&arts[which]));
            let l = laid[0].x as f32;
            let r = laid.last().unwrap().x as f32;
            let x = match at.strip_suffix('%') {
                Some(p) => l + (p.parse::<f32>().unwrap() / 100.0) * (r - l),
                None => l + at.parse::<f32>().unwrap(),
            };
            let mut grown: Vec<(&PlacedObject, Gadget)> = plants.iter().copied().zip(gadgets.drain(..)).collect();
            stand_probe_asks(which, x, 0.0, &mut grown, &arts, &mut terrain, world_w, t);
            gadgets = grown.into_iter().map(|(_, g)| g).collect();
        }
        return;
    }

    // "Does it hold him, and does it throw him when he asks?" — one
    // branch at a time, at the x's given.
    if let Ok(s) = std::env::var("PROBE_STAND") {
        for spec in s.split_whitespace() {
            let (which, at) = spec.split_once('@').unwrap_or((spec, "50%"));
            let which = which.parse::<usize>().unwrap();
            let x = match at.strip_suffix('%') {
                Some(p) => {
                    let f = p.parse::<f32>().unwrap() / 100.0;
                    let laid = plant_surface(plants[which], Some(&arts[which]));
                    let l = laid[0].x as f32;
                    let r = laid.last().unwrap().x as f32;
                    l + f * (r - l)
                }
                None => at.parse().unwrap(),
            };
            let mut grown: Vec<(&PlacedObject, Gadget)> = plants.iter().copied().zip(gadgets.drain(..)).collect();
            stand_probe_asks(which, x, 8.0, &mut grown, &arts, &mut terrain, world_w, t);
            gadgets = grown.into_iter().map(|(_, g)| g).collect();
        }
        return;
    }

    // A single-hop run answers one gap at a time: spawn free-air above a
    // branch (the fall onto it is the spring's landing edge) and hold the
    // steer given after `:`.
    if let Ok(d) = std::env::var("PROBE_DROP") {
        let (spawn, rest) = match d.split_once(':') {
            Some((p, s)) => (p.to_string(), s.to_string()),
            None => (d.clone(), "i3.5".to_string()),
        };
        walk_chain(pair(&spawn), &format!("i0.35,{rest}"), &plants, &mut gadgets, &arts, &mut terrain, world_w, t);
        return;
    }
    let spawn = std::env::var("PROBE_SPAWN").map(|s| pair(&s)).unwrap_or([1330.0, 570.0]);
    walk_chain(
        spawn,
        &std::env::var("PROBE_HOP").unwrap_or_else(|_| "a0.15,j0.9,i2".into()),
        &plants,
        &mut gadgets,
        &arts,
        &mut terrain,
        world_w,
        t,
    );
}
