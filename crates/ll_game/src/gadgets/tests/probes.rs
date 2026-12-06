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
        let (l, r) = (obj.collision[0].left as f32, obj.collision[1].left as f32);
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
                caught.push((n, lion.centre));
                take_y = lion.foot_line;
            }
            apex = apex.max(take_y - lion.foot_line);
            if lion.on_level_ground() != was_ground {
                println!(
                    "  t={} step={} {} x={:.0} y={:.0} state={}",
                    n,
                    i,
                    if lion.on_level_ground() { "landed" } else { "left" },
                    lion.centre,
                    lion.foot_line,
                    obj.anims[g.state_index()].state
                );
                was_ground = lion.on_level_ground();
            }
        }
    }
    println!(
        "END x={:.1} y={:.1} grounded={} apex={:.0} caught={:?}",
        lion.centre,
        lion.foot_line,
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
pub(super) fn grown_surfaces(
    level: &ll_cook::manifest::Manifest,
    plants: &[&PlacedObject],
) -> Vec<crate::plant_art::PlantArt> {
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
/// can's answer, the `A_GROW` rows, and the hand-off that lays the shape —
/// numbered as the level numbers them, so the throw plans the load reads
/// (`plant_throw::measure`, printed here beside each branch) are the plans this
/// fixture runs by.
pub(super) fn grown_chain<'a>(
    level: &'a ll_cook::manifest::Manifest,
    terrain: &mut crate::terrain::Terrain,
    t: Tunables,
) -> (
    Vec<&'a PlacedObject>,
    Vec<Gadget>,
    Vec<crate::plant_art::PlantArt>,
    std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
) {
    let laid_out: Vec<(usize, &PlacedObject)> =
        level.objects.iter().enumerate().filter(|(_, o)| o.kind == "JBRANCH").collect();
    assert_eq!(laid_out.len(), 3, "the level stairs exactly three branches");
    let plants: Vec<&PlacedObject> = laid_out.iter().map(|(_, o)| *o).collect();
    let arts = grown_surfaces(level, &plants);
    let plans = crate::plant_throw::measure(
        level,
        &laid_out.iter().zip(arts.iter()).map(|((i, _), a)| (*i, a.clone())).collect(),
    );
    let mut gadgets: Vec<Gadget> = Vec::new();
    for ((index, obj), art) in laid_out.iter().zip(arts.iter()) {
        let mut g = Gadget::from_placed(*index, obj, t).expect("the plant is built");
        assert!(g.answer(obj, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
        for _ in 0..(30.0 / PHYS_DT) as u32 {
            let was = obj.anims[g.state_index()].state.clone();
            g.step(obj, PHYS_DT);
            lay_grown_plant(obj, &was, g.state_index(), Some(art), terrain);
            if obj.anims[g.state_index()].state == "A_WAIT" && g.held() {
                break;
            }
        }
        let laid = plant_surface(obj, Some(art));
        println!(
            "branch at ({},{}) laid {} points from ({},{}) to ({},{}) — record said ({},{})..({},{}) \
             — it throws {} — {} — state {}",
            obj.pos.left,
            obj.pos.top,
            laid.len(),
            laid.first().expect("a surface").left,
            laid.first().expect("a surface").top,
            laid.last().expect("a surface").left,
            laid.last().expect("a surface").top,
            obj.collision.first().expect("two points").left,
            obj.collision.first().expect("two points").top,
            obj.collision.last().expect("two points").left,
            obj.collision.last().expect("two points").top,
            // The gate every reach row below is asked inside: the part of this
            // surface its own throw art bends.
            match plant_throw_span(Some(art)) {
                Some((from, to)) => format!("{from:.0}..{to:.0}"),
                None => "its whole surface, its art drawing no bend".into(),
            },
            // What the load sized this branch for: its next step, the least
            // let-go that reaches it, and the branch that had to throw him
            // here first.
            match plans.get(index) {
                Some(plan) => format!(
                    "sized for a next step at ({:.0},{:.0}), +{:.0} px/s over his own jump, {}first",
                    plan.target.0,
                    plan.target.1,
                    plan.extra_px_per_s,
                    match plan.previous {
                        Some(from) => format!(
                            "and only after the branch at ({},{}) threw him ",
                            level.objects[from].pos.left, level.objects[from].pos.top
                        ),
                        None => "any arrival, it is the chain's ".into(),
                    }
                ),
                None => "no next step measured, the floor stands".into(),
            },
            obj.anims[g.state_index()].state
        );
        gadgets.push(g);
    }
    (plants, gadgets, arts, plans)
}

/// The engine's own script letters — `w`/`a` hold a direction, `j` presses
/// and holds jump with the last held direction, `i` asks nothing — each
/// followed by its seconds, comma-separated.
pub(super) fn keys(script: &str) -> Vec<(f32, i32, bool)> {
    let mut last_dir = 0i32;
    script
        .split(',')
        .map(|s| {
            let k = s.as_bytes();
            let dir = match k[0] as char {
                'w' | 'd' => 1,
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
    plans: &std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
    terrain: &mut crate::terrain::Terrain,
    world_w: f32,
    t: Tunables,
) {
    let mut lion = Lion::new(lion_at[0], lion_at[1], t);
    let segs = keys(script);
    let mut apex = lion.foot_line;
    let mut was_ground = lion.grounded();
    for (n, &(seconds, dir, jump)) in segs.iter().enumerate() {
        for i in 0..(seconds / PHYS_DT) as u32 {
            let input =
                StepInput { dir, push: dir, jump_pressed: jump && i == 0, jump_held: jump, ..StepInput::default() };
            lion.step(&input, terrain, world_w);
            if let Some(let_go) = step_plants(&mut lion, plants, gadgets, arts, plans, terrain, &t) {
                println!(
                    "  t={n} step={i} SPRING at x={:.0} y={:.0}, let go at {let_go:.0}",
                    lion.centre, lion.foot_line
                );
            }
            apex = apex.min(lion.foot_line);
            if lion.grounded() != was_ground {
                println!(
                    "  t={n} step={i} {} x={:.0} y={:.0}",
                    if lion.grounded() { "stood" } else { "left" },
                    lion.centre,
                    lion.foot_line
                );
                was_ground = lion.grounded();
            }
        }
    }
    println!(
        "END x={:.1} y={:.1} grounded={} apex_up={:.0}",
        lion.centre,
        lion.foot_line,
        lion.grounded(),
        lion_at[1] - apex
    );
}

/// Read a `x,y` pair out of an environment value.
fn pair(text: &str) -> [f32; 2] {
    let mut p = text.split(',');
    [p.next().unwrap().parse().unwrap(), p.next().unwrap().parse().unwrap()]
}

/// The y of a grown shape at one x.
fn surface_at(poly: &[ll_cook::manifest::PointI32], x: f32) -> f32 {
    poly.windows(2)
        .find(|w| x >= w[0].left.min(w[1].left) as f32 && x <= w[0].left.max(w[1].left) as f32)
        .map(|w| {
            let t = (x - w[0].left as f32) / (w[1].left as f32 - w[0].left as f32);
            w[0].top as f32 + (w[1].top as f32 - w[0].top as f32) * t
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
    plans: &std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
    terrain: &mut crate::terrain::Terrain,
    world_w: f32,
    t: Tunables,
) {
    let obj = grown[which].0;
    let surface = plant_surface(obj, arts.get(which));
    // A stand asked west of the shape begins on the level's ground there;
    // the height it steps down to is the shape's west end.
    let at = f32::max(x, surface[0].left as f32);
    let y = surface_at(&surface, at);
    println!(
        "branch {which} at ({},{}) laid ({},({}))..({},({})) — ask at x={x}",
        obj.pos.left,
        obj.pos.top,
        surface.first().expect("a surface").left,
        surface.first().expect("a surface").top,
        surface.last().expect("a surface").left,
        surface.last().expect("a surface").top,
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
                let in_play: Vec<(&PlacedObject, Option<&crate::plant_art::PlantArt>)> =
                    grown.iter().zip(arts.iter()).map(|((o, _), a)| (*o, Some(a))).collect();
                ends_the_flight(&mut lion, &in_play);
                let pre = lion.speed_down;
                for (gi, (o, g)) in grown.iter_mut().enumerate() {
                    let was = obj.anims[g.state_index()].state.clone();
                    g.step(o, PHYS_DT);
                    lay_grown_plant(o, &was, g.state_index(), arts.get(gi), terrain);
                    let index = g.src_index;
                    spring_the_jump(g, o, arts.get(gi), plans.get(&index), &mut lion, &t);
                }
                if jump && i == 0 {
                    let_go = lion.speed_down;
                }
                if lion.speed_down < pre - 10.0 {
                    println!(
                        "  {label}: SPRING at x={:.0} y={:.0}, let go at {:.0}",
                        lion.centre, lion.foot_line, -lion.speed_down
                    );
                }
                apex = apex.min(lion.foot_line);
            }
        }
        println!(
            "  {label}: grounded={} x={:.0} y={:.0} press_vy={let_go:.0} apex_up={:.0} state={}",
            lion.grounded(),
            lion.centre,
            lion.foot_line,
            y - apex,
            obj.anims[grown[which].1.state_index()].state
        );
    }
}

/// ZARIA.02's branch chain, printed. The three `JBRANCH` plants the level
/// stairs up the right wall — (1308,575), (1140,440), (1138,275) — grown
/// as its water grows them, then one hop taken per run. With no knob set
/// the run IS the level's route: walk west up the low branch's arm, press
/// once, and let the landings carry it — every `SPRING` line after that
/// press is a branch answering feet, and the run ends on the hill the two
/// parrots patrol. Move one knob per run with `PROBE_SPRING=500` (the
/// floor under every branch's own measured size, which `PROBE_PLAN=0`
/// takes away entirely). A probe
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
    let world_w = level.level.world_size.width as f32;
    let mut terrain = zaria02_terrain(&level);
    let mut t = Tunables::default();
    if let Ok(s) = std::env::var("PROBE_SPRING") {
        t.plant_spring = s.parse().unwrap();
    }
    println!("PLANT_SPRING={} jump_velocity={}", t.plant_spring, t.jump_velocity);
    let (plants, mut gadgets, arts, mut plans) = grown_chain(&level, &mut terrain, t);
    // `PROBE_PLAN=0` takes the level's own sizes away and leaves the floor:
    // the comparison every "is that enough?" reading below is asked against.
    if std::env::var("PROBE_PLAN").is_ok_and(|s| s == "0") {
        println!("no plan: every branch throws at the floor");
        plans.clear();
    }

    // "He walks the level's ground up to it and onto it" — the chain's
    // real approach: a step, not a fall. Same standing question after.
    if let Ok(s) = std::env::var("PROBE_WALK") {
        for spec in s.split_whitespace() {
            let (which, at) = spec.split_once('@').unwrap_or((spec, "0%"));
            let which = which.parse::<usize>().unwrap();
            let laid = plant_surface(plants[which], Some(&arts[which]));
            let l = laid[0].left as f32;
            let r = laid.last().unwrap().left as f32;
            let x = match at.strip_suffix('%') {
                Some(p) => l + (p.parse::<f32>().unwrap() / 100.0) * (r - l),
                None => l + at.parse::<f32>().unwrap(),
            };
            let mut grown: Vec<(&PlacedObject, Gadget)> = plants.iter().copied().zip(gadgets.drain(..)).collect();
            stand_probe_asks(which, x, 0.0, &mut grown, &arts, &plans, &mut terrain, world_w, t);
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
                    let l = laid[0].left as f32;
                    let r = laid.last().unwrap().left as f32;
                    l + f * (r - l)
                }
                None => at.parse().unwrap(),
            };
            let mut grown: Vec<(&PlacedObject, Gadget)> = plants.iter().copied().zip(gadgets.drain(..)).collect();
            stand_probe_asks(which, x, 8.0, &mut grown, &arts, &plans, &mut terrain, world_w, t);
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
        walk_chain(
            pair(&spawn),
            &format!("i0.35,{rest}"),
            &plants,
            &mut gadgets,
            &arts,
            &plans,
            &mut terrain,
            world_w,
            t,
        );
        return;
    }
    // The default run is the level's own route end to end: stand on the
    // can's walkway, walk west up the low branch's drawn arm, press ONCE —
    // his own jump — and after that nothing but a walk west onto branch 2
    // and the east intent through the top throw. Every climbing arc after
    // that first press is a landing the branches answered.
    let spawn = std::env::var("PROBE_SPAWN").map(|s| pair(&s)).unwrap_or([1330.0, 565.0]);
    walk_chain(
        spawn,
        &std::env::var("PROBE_HOP").unwrap_or_else(|_| "i0.3,a1.0,i0.2,j0.7,a0.4,i1.3,d2.2".into()),
        &plants,
        &mut gadgets,
        &arts,
        &plans,
        &mut terrain,
        world_w,
        t,
    );
}

/// EVERY PLANT THIS LEVEL PLACES, THE LINE ITS RECORD WROTE, AND THE SURFACE
/// ITS OWN PICTURE DRAWS — printed, not asserted, like the other probes: it
/// answers "what does the grown plant lay today" for the law in
/// `plant_art`, and it cannot fail. It reads the placements the load reads
/// (`is_plant`, the same two-line test), so the `TREE` by the rhino is here
/// with the three `JBRANCH`es: one law, every case that meets it.
///
/// `cargo test -q -p ll_game --lib gadgets::tests::probes -- --ignored --nocapture`
/// prints it, like the probes beside it.
#[test]
#[ignore]
fn plant_surface_probe_prints_every_plant() {
    let level = zaria02();
    for obj in level.objects.iter() {
        if !crate::gadgets::is_plant(&obj.kind) || obj.collision.len() < 2 {
            continue;
        }
        match super::plant_picture(&level, obj) {
            Some(art) => println!(
                "{} at ({},{}) lays its record's {:?} and its picture's {:?}",
                obj.kind,
                obj.pos.left,
                obj.pos.top,
                obj.collision,
                art.surface()
            ),
            None => println!(
                "{} at ({},{}) draws no surface: its record's {:?} is the ground",
                obj.kind, obj.pos.left, obj.pos.top, obj.collision
            ),
        }
    }
}

/// HOW FAR ALONG A BRANCH ITS OWN PICTURE BENDS — printed, not asserted.
/// 2026-12-05, the user: "bouncable branches shoud make posible throw up
/// not only at part on end of branch close leafs, from middle of branch to
/// end should make bounce", then "first lowest branch should be bouncable
/// from middle to end, two shorter should be bouncable on whole surface".
/// For every `JBRANCH` the level places: its settled `A_WAIT` edge (the
/// surface it lays), and for every frame its `A_JUMP` rows draw, the part of
/// that edge the picture moves DOWN and by how much. The span where the
/// picture bends is what the spring's span can be read from; the numbers
/// themselves belong to the sheets.
#[test]
#[ignore]
fn bend_span_probe_prints_where_a_branch_bends() {
    let level = zaria02();
    for obj in level.objects.iter().filter(|o| o.kind == "JBRANCH") {
        let Some(rest) = super::plant_picture(&level, obj) else {
            println!("{} at ({},{}): no settled picture to measure", obj.kind, obj.pos.left, obj.pos.top);
            continue;
        };
        let rest_edge = rest.surface();
        println!(
            "branch at ({},{}) rests on {} points ({},{})..({},{}) — the engine reads its throw span as {:?}",
            obj.pos.left,
            obj.pos.top,
            rest_edge.len(),
            rest_edge.first().expect("an edge").left,
            rest_edge.first().expect("an edge").top,
            rest_edge.last().expect("an edge").left,
            rest_edge.last().expect("an edge").top,
            rest.spring_span()
        );
        let pixels = plant_sheet_pixels(&level, obj);
        let jump = obj.anims.iter().find(|a| a.state == "A_JUMP");
        let Some(jump) = jump else {
            println!("  no `A_JUMP` state: the record draws no bend");
            continue;
        };
        let Some(sheet) = level.sheets.iter().find(|s| s.name == jump.sheet) else {
            println!("  `A_JUMP` sheet {} is not in this bundle", jump.sheet);
            continue;
        };
        let img = pixels.get(&sheet.name).expect("the sheet is decoded");
        let min_bend: f32 = std::env::var("PROBE_BEND").map(|s| s.parse().unwrap()).unwrap_or(3.0);
        for (row, (frame_no, _, _)) in jump.timeline.iter().enumerate() {
            let Some(frame) = sheet.frames.get(*frame_no) else { continue };
            let bent = edge_of_frame(&level, obj, sheet, frame, img);
            let Some(deepest) = deepest_bend(&rest_edge, &bent, min_bend) else {
                println!("  row {row} frame {frame_no}: draws nothing over the resting surface");
                continue;
            };
            println!("  row {row} frame {frame_no}: bends {} px over x {}..{}", deepest.2, deepest.0, deepest.1);
        }
    }
}

/// Decode the sheets one placement draws, by name (the load does the same).
fn plant_sheet_pixels(
    level: &ll_cook::manifest::Manifest,
    obj: &PlacedObject,
) -> std::collections::BTreeMap<String, image::RgbaImage> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let mut pixels = std::collections::BTreeMap::new();
    for anim in &obj.anims {
        if pixels.contains_key(&anim.sheet) {
            continue;
        }
        if let Some(sheet) = level.sheets.iter().find(|s| s.name == anim.sheet) {
            pixels.insert(
                sheet.name.clone(),
                image::open(dir.join(&sheet.png))
                    .expect("the cooked plant sheet is an input this repository carries")
                    .to_rgba8(),
            );
        }
    }
    pixels
}

/// One frame's upper edge, in world px — the renderer's own anchor rule, the
/// same `plant_art` follows.
fn edge_of_frame(
    _level: &ll_cook::manifest::Manifest,
    obj: &PlacedObject,
    sheet: &ll_cook::manifest::SpriteSheet,
    frame: &ll_cook::manifest::SpriteFrame,
    img: &image::RgbaImage,
) -> Vec<(f32, f32)> {
    let _ = sheet;
    let (ox, oy) =
        (obj.pos.left as f32 - frame.source_anchor.left as f32, obj.pos.top as f32 - frame.source_anchor.top as f32);
    let mut pts = Vec::new();
    for col in 0..frame.width {
        let (px, py) = (frame.left + col, frame.top);
        if px >= img.width() || py >= img.height() {
            break;
        }
        for row in 0..frame.height {
            if img.get_pixel(px, py + row).0[3] > 40 {
                pts.push((ox + col as f32, oy + row as f32));
                break;
            }
        }
    }
    pts
}

/// The y of a polyline at one x.
fn y_at(poly: &[ll_cook::manifest::PointI32], x: f32) -> Option<f32> {
    poly.windows(2).find_map(|w| {
        let (a, b) = (w[0], w[1]);
        if a.left == b.left || x < a.left.min(b.left) as f32 || x > a.left.max(b.left) as f32 {
            return None;
        }
        let k = (x - a.left as f32) / (b.left as f32 - a.left as f32);
        Some(a.top as f32 + (b.top as f32 - a.top as f32) * k)
    })
}

/// The run of x where the bent picture stands a given number of px BELOW the
/// resting surface: the part of the branch the art moves. `(west, east,
/// deepest px)` for the widest run at least `min` px deep (`PROBE_BEND`), or
/// `None` when the frame draws nothing over the surface.
fn deepest_bend(rest: &[ll_cook::manifest::PointI32], bent: &[(f32, f32)], min: f32) -> Option<(i32, i32, f32)> {
    let mut runs: Vec<(i32, i32, f32)> = Vec::new();
    let mut open: Option<(i32, f32)> = None;
    let mut last_x = i32::MIN;
    for &(x, y) in bent {
        let at = x.round() as i32;
        let deep = y_at(rest, x).map(|r| y - r);
        match (deep, open) {
            (Some(d), Some((from, worst))) if d >= min && at == last_x + 1 => {
                open = Some((from, worst.max(d)));
                runs.last_mut().expect("an open run").1 = at;
                runs.last_mut().expect("an open run").2 = worst.max(d);
            }
            (Some(d), _) if d >= min => {
                runs.push((at, at, d));
                open = Some((at, d));
            }
            _ => open = None,
        }
        last_x = at;
    }
    runs.into_iter().max_by_key(|(w, e, _)| (e - w, *w))
}

/// One tick of the plants' half of the world, in the engine's order — what
/// `tick_gadgets` calls for these three bundles, the chain's history
/// (`gadgets::ends_the_flight`) included, so a measured walk and a measured
/// throw are the same world. Answers the let-go speed when a plant threw him.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_plants(
    lion: &mut Lion,
    plants: &[&PlacedObject],
    gadgets: &mut [Gadget],
    arts: &[crate::plant_art::PlantArt],
    plans: &std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
    terrain: &mut crate::terrain::Terrain,
    t: &Tunables,
) -> Option<f32> {
    let in_play: Vec<(&PlacedObject, Option<&crate::plant_art::PlantArt>)> =
        plants.iter().zip(arts.iter()).map(|(o, a)| (*o, Some(a))).collect();
    ends_the_flight(lion, &in_play);
    let pre = lion.speed_down;
    for (gi, obj) in plants.iter().enumerate() {
        let was = obj.anims[gadgets[gi].state_index()].state.clone();
        gadgets[gi].step(obj, PHYS_DT);
        lay_grown_plant(obj, &was, gadgets[gi].state_index(), Some(&arts[gi]), terrain);
        let index = gadgets[gi].src_index;
        spring_the_jump(&mut gadgets[gi], obj, Some(&arts[gi]), plans.get(&index), lion, t);
    }
    (lion.speed_down < pre - 10.0).then(|| -lion.speed_down)
}

/// WHERE A THROWN LION LANDS — the reach reports of 2026-12-05 asked one
/// place at a time: "first branch throw to high, it should make achivable
/// branch 2, not branch on the top", "branch 2 should make achivable branch
/// on top, but not throw to high", "branch on top should throw bit forward
/// not out of map, but still make achivable next tree", "branch near 2
/// parrots … should make achivable next tree close of the berlo using
/// standard jump". Printed, not asserted: a probe answers "what does the
/// level reach today" and cannot fail.
///
/// `PROBE_REACH="1130,230@1170:w0.3,j0.9,i3.0"` — the pair is where he
/// starts, on the ground the level puts BESIDE the place he is going to
/// stand; `@x` is the x he walks to (a step, never a fall: that is how the
/// level's own route brings him onto a grown branch, and the only way he
/// can stand on one without the landing asking first); the part after `:`
/// is the key script. `PROBE_SPRING=500` moves the plant's half for one run.
#[test]
#[ignore]
fn reach_probe_prints_where_a_throw_lands() {
    let level = zaria02();
    let world_w = level.level.world_size.width as f32;
    let world_h = level.level.world_size.height as f32;
    let mut terrain = zaria02_terrain(&level);
    let mut t = Tunables::default();
    if let Ok(s) = std::env::var("PROBE_SPRING") {
        t.plant_spring = s.parse().unwrap();
    }
    println!("PLANT_SPRING={} jump_velocity={}", t.plant_spring, t.jump_velocity);
    let (plants, mut gadgets, arts, plans) = grown_chain(&level, &mut terrain, t);
    // The bare branch by the parrots is ground the load lays from its own
    // record (`level_build::branch_ground`); its cycle is not what a reach
    // question asks, so it stands.
    let bare = level.objects.iter().find(|o| o.kind == "BRANCH").expect("the level places one bare branch");
    terrain.add_platforms(std::slice::from_ref(&bare.collision));
    for spec in
        std::env::var("PROBE_REACH").unwrap_or_else(|_| "1330,567@1250:w0.3,j0.9,i3.0".into()).split_whitespace()
    {
        let (place, script) = spec.split_once(':').unwrap_or((spec, "j0.9,i3.0"));
        let (start, to_x) = place.split_once('@').expect("a start and the x he walks to");
        let start = pair(start);
        let to_x = to_x.parse::<f32>().expect("the x he walks to");
        println!("REACH from ({:.0},{:.0}) walking to {to_x:.0} — script {script}", start[0], start[1]);
        let ground = terrain
            .surface_below(start[0], start[1], start[1] + 120.0)
            .expect("the level puts no ground where the probe starts him");
        let mut lion = Lion::new(start[0], ground.1 - 2.0, t);
        for _ in 0..30 {
            lion.step(&StepInput::default(), &terrain, world_w);
            step_plants(&mut lion, &plants, &mut gadgets, &arts, &plans, &mut terrain, &t);
        }
        if !lion.grounded() {
            println!("  he never settled at ({:.0},{:.0})", lion.centre, lion.foot_line);
            continue;
        }
        println!("  stands at ({:.0},{:.0})", lion.centre, lion.foot_line);
        let dir = if to_x >= lion.centre { 1 } else { -1 };
        let mut walked = 0u32;
        while (dir > 0 && lion.centre < to_x) || (dir < 0 && lion.centre > to_x) {
            if walked > 2400 {
                println!("  the walk to {to_x:.0} never came: stopped at ({:.0},{:.0})", lion.centre, lion.foot_line);
                break;
            }
            let input = StepInput { dir, push: dir, ..StepInput::default() };
            lion.step(&input, &terrain, world_w);
            if let Some(v) = step_plants(&mut lion, &plants, &mut gadgets, &arts, &plans, &mut terrain, &t) {
                println!("  THROWN mid-walk at ({:.0},{:.0}) at {v:.0} px/s", lion.centre, lion.foot_line);
            }
            if !lion.grounded() {
                println!("  he lost his feet walking to {to_x:.0}: ({:.0},{:.0})", lion.centre, lion.foot_line);
                break;
            }
            walked += 1;
        }
        // The script, with the same prints the chain probe gives: every
        // throw, every surface change, the top of the arc, and the end.
        let mut apex = lion.foot_line;
        let mut was_ground = lion.grounded();
        for (n, &(seconds, dir, jump)) in keys(script).iter().enumerate() {
            for i in 0..(seconds / PHYS_DT) as u32 {
                let input =
                    StepInput { dir, push: dir, jump_pressed: jump && i == 0, jump_held: jump, ..StepInput::default() };
                lion.step(&input, &terrain, world_w);
                if let Some(v) = step_plants(&mut lion, &plants, &mut gadgets, &arts, &plans, &mut terrain, &t) {
                    println!("  t={n} step={i} THROWN at ({:.0},{:.0}) at {v:.0} px/s", lion.centre, lion.foot_line);
                }
                apex = apex.min(lion.foot_line);
                if lion.grounded() != was_ground {
                    println!(
                        "  t={n} step={i} {} x={:.0} y={:.0}",
                        if lion.grounded() { "stood" } else { "left" },
                        lion.centre,
                        lion.foot_line
                    );
                    was_ground = lion.grounded();
                }
            }
        }
        let above_map = apex < 0.0;
        println!(
            "END x={:.1} y={:.1} grounded={} apex_up={:.0} apex_y={:.0}{}",
            lion.centre,
            lion.foot_line,
            lion.grounded(),
            lion.foot_line - apex,
            apex,
            if apex < 0.0 {
                " — OUT OF MAP: the level's top is y=0"
            } else if lion.foot_line > world_h {
                " — down out of the level"
            } else if lion.centre < 0.0 || lion.centre > world_w {
                " — out of the level's width"
            } else {
                ""
            }
        );
        let _ = above_map;
    }
}
