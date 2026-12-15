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
    let object = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let mut props = Tunables::default();
    if let Ok(value) = std::env::var("PROBE_BOUNCE") {
        props.rope_bounce = value.parse().unwrap();
    }
    let mut last_dir = 0i32;
    let script: Vec<(f32, i32, bool)> = std::env::var("PROBE_SCRIPT")
        .unwrap_or_else(|_| "i1.2,w1.1,j0.4,w2.4".into())
        .split(',')
        .map(|segment| {
            let bytes = segment.as_bytes();
            let dir = match bytes[0] as char {
                'w' => 1,
                'a' => -1,
                'j' => last_dir,
                _ => 0,
            };
            last_dir = dir;
            (segment[1..].parse().unwrap(), dir, bytes[0] as char == 'j')
        })
        .collect();
    let (ca, cx, cy, cg) = chain_run(object, &level, Some(&art), &props, &script);
    println!("CHAIN_RUN x={cx:.1} y={cy:.1} grounded={cg} caught={ca:?}");
    let terrain = zaria02_terrain(&level);
    let mut gadget = Gadget::from_placed(0, object, props).expect("the rope is built");
    let middle = {
        let (left_edge, right_edge) = (object.collision[0].left as f32, object.collision[1].left as f32);
        left_edge + (props.spring_start + props.spring_stop) * 0.5 * (right_edge - left_edge)
    };
    let mut lion = Lion::new(middle, 150.0, props);
    let mut was_ground = false;
    let mut caught = Vec::new();
    let (mut take_y, mut apex) = (0.0f32, 0.0f32);
    for (segment_index, &(seconds, dir, jump_now)) in script.iter().enumerate() {
        for step_index in 0..(seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir,
                push: dir,
                jump_pressed: jump_now && step_index == 0,
                jump_held: jump_now,
                ..StepInput::default()
            };
            let took = step_together(&mut lion, &input, &terrain, &mut gadget, object, Some(&art), &props);
            if took {
                caught.push((segment_index, lion.centre));
                take_y = lion.foot_line;
            }
            apex = apex.max(take_y - lion.foot_line);
            if lion.on_level_ground() != was_ground {
                println!(
                    "  t={} step={} {} x={:.0} y={:.0} state={}",
                    segment_index,
                    step_index,
                    if lion.on_level_ground() { "landed" } else { "left" },
                    lion.centre,
                    lion.foot_line,
                    object.anims[gadget.state_index()].state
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
    let object = zaria02_rope(&level);
    let sheets = zaria02_sheets(&level);
    let art = zaria02_rope_art(&level, &sheets);
    let rest = art.row(0, 0).unwrap();
    for (anim_index, anim) in object.anims.iter().enumerate() {
        let mut peak = 0.0f32;
        let mut at = 0.0f32;
        for frame_number in 0..8u32 {
            if let Some(row) = art.row(anim_index, frame_number as usize) {
                for column in 476..936 {
                    if let (Some(now), Some(was)) = (row.at(column as f32), rest.at(column as f32))
                        && now - was > peak
                    {
                        peak = now - was;
                        at = column as f32;
                    }
                }
            }
        }
        println!(
            "state {anim_index} `{}` sheet={} bend={:?} peak=+{peak:.0} at x={at:.0}",
            anim.state,
            anim.sheet,
            art.bend(anim_index),
        );
    }
    for column in [623, 640, 660, 695, 711, 730, 760, 780, 799] {
        let authored = 235.0 + (230.0 - 235.0) * (column as f32 - 490.0) / 205.0;
        println!(
            "surface at x={column}: drawn={:?} authored={authored:.1} delta={:?}",
            rest.at(column as f32),
            rest.at(column as f32).map(|bend| bend - authored)
        );
    }
    for column in [630.0, 660.0, 700.0, 711.0, 730.0, 760.0, 795.0] {
        println!("ask at x={column}: {}", deflection_ask(object, Some(&art), column));
    }
    println!("no-art ask: {}", deflection_ask(object, None, 660.0));
}

#[test]
#[ignore]
fn rope_states_print_their_keys() {
    let level = zaria02();
    for (anim_index, anim) in zaria02_rope(&level).anims.iter().enumerate() {
        println!(
            "state {anim_index} `{}` sheet={} first={:?} n={}",
            anim.state,
            anim.sheet,
            anim.transitions.first(),
            anim.transitions.len()
        );
    }
}

/// The three surfaces the engine would lay for these plants, read from
/// their own grown pictures exactly as `assets::read_plants` reads them at
/// load — the order of `plants`, so a probe measures what the game does.
pub(super) fn grown_surfaces(
    level: &ll_format::manifest::Manifest,
    plants: &[&PlacedObject],
) -> Vec<crate::plant_art::PlantArt> {
    let read = zaria02_plants(level);
    plants
        .iter()
        .map(|placed| {
            read.iter()
                .find(|(_, object, _)| object.pos == placed.pos)
                .map(|(_, _, art)| art.clone())
                .expect("this plant's grown picture is measurable")
        })
        .collect()
}

/// ZARIA.02's three `JBRANCH` plants, grown as its water grows them: the
/// can's answer, the `A_GROW` rows, and the hand-off that lays the shape —
/// numbered as the level numbers them, so the throw plans the load reads
/// (`plant_throw::measure`, printed here beside each branch) are the plans this
/// fixture runs by.
pub(super) fn grown_chain<'art>(
    level: &'art ll_format::manifest::Manifest,
    terrain: &mut crate::terrain::Terrain,
    props: Tunables,
) -> (
    Vec<&'art PlacedObject>,
    Vec<Gadget>,
    Vec<crate::plant_art::PlantArt>,
    std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
) {
    let laid_out: Vec<(usize, &PlacedObject)> =
        level.objects.iter().enumerate().filter(|(_, object)| object.kind == "JBRANCH").collect();
    assert_eq!(laid_out.len(), 3, "the level stairs exactly three branches");
    let plants: Vec<&PlacedObject> = laid_out.iter().map(|(_, object)| *object).collect();
    let arts = grown_surfaces(level, &plants);
    let plans = crate::plant_throw::measure(
        level,
        &laid_out.iter().zip(arts.iter()).map(|((object_index, _), art)| (*object_index, art.clone())).collect(),
    );
    let mut gadgets: Vec<Gadget> = Vec::new();
    for ((index, object), art) in laid_out.iter().zip(arts.iter()) {
        let mut gadget = Gadget::from_placed(*index, object, props).expect("the plant is built");
        assert!(gadget.answer(object, "K_GEN1"), "the water answers `[A_IDLE] A_GROW(1)=K_GEN1`");
        for _ in 0..(30.0 / PHYS_DT) as u32 {
            let was = object.anims[gadget.state_index()].state.clone();
            gadget.step(object, PHYS_DT);
            lay_grown_plant(object, &was, gadget.state_index(), Some(art), terrain);
            if object.anims[gadget.state_index()].state == "A_WAIT" && gadget.held() {
                break;
            }
        }
        let laid = plant_surface(object, Some(art));
        println!(
            "branch at ({},{}) laid {} points from ({},{}) to ({},{}) — record said ({},{})..({},{}) \
             — it throws {} — {} — state {}",
            object.pos.left,
            object.pos.top,
            laid.len(),
            laid.first().expect("a surface").left,
            laid.first().expect("a surface").top,
            laid.last().expect("a surface").left,
            laid.last().expect("a surface").top,
            object.collision.first().expect("two points").left,
            object.collision.first().expect("two points").top,
            object.collision.last().expect("two points").left,
            object.collision.last().expect("two points").top,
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
            object.anims[gadget.state_index()].state
        );
        gadgets.push(gadget);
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
        .map(|segment| {
            let bytes = segment.as_bytes();
            let dir = match bytes[0] as char {
                'w' | 'd' => 1,
                'a' => -1,
                'j' => last_dir,
                _ => 0,
            };
            last_dir = dir;
            (segment[1..].parse().unwrap(), dir, bytes[0] as char == 'j')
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
    world_width: f32,
    props: Tunables,
) {
    let mut lion = Lion::new(lion_at[0], lion_at[1], props);
    let segs = keys(script);
    let mut apex = lion.foot_line;
    let mut was_ground = lion.grounded();
    for (segment_index, &(seconds, dir, jump)) in segs.iter().enumerate() {
        for step_index in 0..(seconds / PHYS_DT) as u32 {
            let input = StepInput {
                dir,
                push: dir,
                jump_pressed: jump && step_index == 0,
                jump_held: jump,
                ..StepInput::default()
            };
            lion.step(&input, terrain, world_width);
            if let Some(let_go) = step_plants(&mut lion, plants, gadgets, arts, plans, terrain, &props) {
                println!(
                    "  t={segment_index} step={step_index} SPRING at x={:.0} y={:.0}, let go at {let_go:.0}",
                    lion.centre, lion.foot_line
                );
            }
            apex = apex.min(lion.foot_line);
            if lion.grounded() != was_ground {
                println!(
                    "  t={segment_index} step={step_index} {} x={:.0} y={:.0}",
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
    let mut part = text.split(',');
    [part.next().unwrap().parse().unwrap(), part.next().unwrap().parse().unwrap()]
}

/// The y of a grown shape at one x.
fn surface_at(polyline: &[ll_format::manifest::PointI32], across: f32) -> f32 {
    polyline
        .windows(2)
        .find(|segment| {
            across >= segment[0].left.min(segment[1].left) as f32
                && across <= segment[0].left.max(segment[1].left) as f32
        })
        .map(|segment| {
            let fraction = (across - segment[0].left as f32) / (segment[1].left as f32 - segment[0].left as f32);
            segment[0].top as f32 + (segment[1].top as f32 - segment[0].top as f32) * fraction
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
    across: f32,
    above: f32,
    grown: &mut [(&PlacedObject, Gadget)],
    arts: &[crate::plant_art::PlantArt],
    plans: &std::collections::BTreeMap<usize, crate::plant_throw::PlantThrow>,
    terrain: &mut crate::terrain::Terrain,
    world_width: f32,
    props: Tunables,
) {
    let object = grown[which].0;
    let surface = plant_surface(object, arts.get(which));
    // A stand asked west of the shape begins on the level's ground there;
    // the height it steps down to is the shape's west end.
    let at = f32::max(across, surface[0].left as f32);
    let line = surface_at(&surface, at);
    println!(
        "branch {which} at ({},{}) laid ({},({}))..({},({})) — ask at x={across}",
        object.pos.left,
        object.pos.top,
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
        let mut lion = Lion::new(across, line - above, props);
        let mut apex = line - above;
        let mut let_go = 0.0f32;
        let segs = keys(script);
        for &(seconds, dir, jump) in &segs {
            for step_index in 0..(seconds / PHYS_DT) as u32 {
                let input = StepInput {
                    dir,
                    push: dir,
                    jump_pressed: jump && step_index == 0,
                    jump_held: jump,
                    ..StepInput::default()
                };
                lion.step(&input, terrain, world_width);
                let in_play: Vec<(&PlacedObject, Option<&crate::plant_art::PlantArt>)> =
                    grown.iter().zip(arts.iter()).map(|((object, _), art)| (*object, Some(art))).collect();
                ends_the_flight(&mut lion, &in_play);
                let pre = lion.speed_down;
                for (gi, (object, gadget)) in grown.iter_mut().enumerate() {
                    let was = object.anims[gadget.state_index()].state.clone();
                    gadget.step(object, PHYS_DT);
                    lay_grown_plant(object, &was, gadget.state_index(), arts.get(gi), terrain);
                    let index = gadget.src_index;
                    spring_the_jump(gadget, object, arts.get(gi), plans.get(&index), &mut lion, &props);
                }
                if jump && step_index == 0 {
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
            line - apex,
            object.anims[grown[which].1.state_index()].state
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
    let world_width = level.level.world_size.width as f32;
    let mut terrain = zaria02_terrain(&level);
    let mut props = Tunables::default();
    if let Ok(spec) = std::env::var("PROBE_SPRING") {
        props.plant_spring = spec.parse().unwrap();
    }
    println!("PLANT_SPRING={} jump_velocity={}", props.plant_spring, props.jump_velocity);
    let (plants, mut gadgets, arts, mut plans) = grown_chain(&level, &mut terrain, props);
    // `PROBE_PLAN=0` takes the level's own sizes away and leaves the floor:
    // the comparison every "is that enough?" reading below is asked against.
    if std::env::var("PROBE_PLAN").is_ok_and(|spec| spec == "0") {
        println!("no plan: every branch throws at the floor");
        plans.clear();
    }

    // "He walks the level's ground up to it and onto it" — the chain's
    // real approach: a step, not a fall. Same standing question after.
    if let Ok(spec) = std::env::var("PROBE_WALK") {
        for spec in spec.split_whitespace() {
            let (which, at) = spec.split_once('@').unwrap_or((spec, "0%"));
            let which = which.parse::<usize>().unwrap();
            let laid = plant_surface(plants[which], Some(&arts[which]));
            let near_edge = laid[0].left as f32;
            let far_edge = laid.last().unwrap().left as f32;
            let across = match at.strip_suffix('%') {
                Some(percent) => near_edge + (percent.parse::<f32>().unwrap() / 100.0) * (far_edge - near_edge),
                None => near_edge + at.parse::<f32>().unwrap(),
            };
            let mut grown: Vec<(&PlacedObject, Gadget)> = plants.iter().copied().zip(gadgets.drain(..)).collect();
            stand_probe_asks(which, across, 0.0, &mut grown, &arts, &plans, &mut terrain, world_width, props);
            gadgets = grown.into_iter().map(|(_, gadget)| gadget).collect();
        }
        return;
    }

    // "Does it hold him, and does it throw him when he asks?" — one
    // branch at a time, at the x's given.
    if let Ok(spec) = std::env::var("PROBE_STAND") {
        for spec in spec.split_whitespace() {
            let (which, at) = spec.split_once('@').unwrap_or((spec, "50%"));
            let which = which.parse::<usize>().unwrap();
            let across = match at.strip_suffix('%') {
                Some(percent) => {
                    let fraction = percent.parse::<f32>().unwrap() / 100.0;
                    let laid = plant_surface(plants[which], Some(&arts[which]));
                    let near_edge = laid[0].left as f32;
                    let far_edge = laid.last().unwrap().left as f32;
                    near_edge + fraction * (far_edge - near_edge)
                }
                None => at.parse().unwrap(),
            };
            let mut grown: Vec<(&PlacedObject, Gadget)> = plants.iter().copied().zip(gadgets.drain(..)).collect();
            stand_probe_asks(which, across, 8.0, &mut grown, &arts, &plans, &mut terrain, world_width, props);
            gadgets = grown.into_iter().map(|(_, gadget)| gadget).collect();
        }
        return;
    }

    // A single-hop run answers one gap at a time: spawn free-air above a
    // branch (the fall onto it is the spring's landing edge) and hold the
    // steer given after `:`.
    if let Ok(drop) = std::env::var("PROBE_DROP") {
        let (spawn, rest) = match drop.split_once(':') {
            Some((percent, spec)) => (percent.to_string(), spec.to_string()),
            None => (drop.clone(), "i3.5".to_string()),
        };
        walk_chain(
            pair(&spawn),
            &format!("i0.35,{rest}"),
            &plants,
            &mut gadgets,
            &arts,
            &plans,
            &mut terrain,
            world_width,
            props,
        );
        return;
    }
    // The default run is the level's own route end to end: stand on the
    // can's walkway, walk west up the low branch's drawn arm, press ONCE —
    // his own jump — and after that nothing but a walk west onto branch 2
    // and the east intent through the top throw. Every climbing arc after
    // that first press is a landing the branches answered.
    let spawn = std::env::var("PROBE_SPAWN").map(|spec| pair(&spec)).unwrap_or([1330.0, 565.0]);
    walk_chain(
        spawn,
        &std::env::var("PROBE_HOP").unwrap_or_else(|_| "i0.3,a1.0,i0.2,j0.7,a0.4,i1.3,d2.2".into()),
        &plants,
        &mut gadgets,
        &arts,
        &plans,
        &mut terrain,
        world_width,
        props,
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
    for object in level.objects.iter() {
        if !crate::gadgets::is_plant(&object.kind) || object.collision.len() < 2 {
            continue;
        }
        match super::plant_picture(&level, object) {
            Some(art) => println!(
                "{} at ({},{}) lays its record's {:?} and its picture's {:?}",
                object.kind,
                object.pos.left,
                object.pos.top,
                object.collision,
                art.surface()
            ),
            None => println!(
                "{} at ({},{}) draws no surface: its record's {:?} is the ground",
                object.kind, object.pos.left, object.pos.top, object.collision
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
    for object in level.objects.iter().filter(|object| object.kind == "JBRANCH") {
        let Some(rest) = super::plant_picture(&level, object) else {
            println!("{} at ({},{}): no settled picture to measure", object.kind, object.pos.left, object.pos.top);
            continue;
        };
        let rest_edge = rest.surface();
        println!(
            "branch at ({},{}) rests on {} points ({},{})..({},{}) — the engine reads its throw span as {:?}",
            object.pos.left,
            object.pos.top,
            rest_edge.len(),
            rest_edge.first().expect("an edge").left,
            rest_edge.first().expect("an edge").top,
            rest_edge.last().expect("an edge").left,
            rest_edge.last().expect("an edge").top,
            rest.spring_span()
        );
        let pixels = plant_sheet_pixels(&level, object);
        let jump = object.anims.iter().find(|anim| anim.state == "A_JUMP");
        let Some(jump) = jump else {
            println!("  no `A_JUMP` state: the record draws no bend");
            continue;
        };
        let Some(sheet) = level.sheets.iter().find(|sheet| sheet.name == jump.sheet) else {
            println!("  `A_JUMP` sheet {} is not in this bundle", jump.sheet);
            continue;
        };
        let img = pixels.get(&sheet.name).expect("the sheet is decoded");
        let min_bend: f32 = std::env::var("PROBE_BEND").map(|sheet| sheet.parse().unwrap()).unwrap_or(3.0);
        for (row, (frame_no, _, _)) in jump.timeline.iter().enumerate() {
            let Some(frame) = sheet.frames.get(*frame_no) else { continue };
            let bent = edge_of_frame(&level, object, sheet, frame, img);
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
    level: &ll_format::manifest::Manifest,
    object: &PlacedObject,
) -> std::collections::BTreeMap<String, image::RgbaImage> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
    let mut pixels = std::collections::BTreeMap::new();
    for anim in &object.anims {
        if pixels.contains_key(&anim.sheet) {
            continue;
        }
        if let Some(sheet) = level.sheets.iter().find(|sheet| sheet.name == anim.sheet) {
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
    _level: &ll_format::manifest::Manifest,
    object: &PlacedObject,
    sheet: &ll_format::manifest::SpriteSheet,
    frame: &ll_format::manifest::SpriteFrame,
    img: &image::RgbaImage,
) -> Vec<(f32, f32)> {
    let _ = sheet;
    let (ox, oy) = (
        object.pos.left as f32 - frame.source_anchor.left as f32,
        object.pos.top as f32 - frame.source_anchor.top as f32,
    );
    let mut pts = Vec::new();
    for col in 0..frame.width {
        let (picture_across, picture_line) = (frame.left + col, frame.top);
        if picture_across >= img.width() || picture_line >= img.height() {
            break;
        }
        for row in 0..frame.height {
            if img.get_pixel(picture_across, picture_line + row).0[3] > 40 {
                pts.push((ox + col as f32, oy + row as f32));
                break;
            }
        }
    }
    pts
}

/// The y of a polyline at one x.
fn y_at(polyline: &[ll_format::manifest::PointI32], across: f32) -> Option<f32> {
    polyline.windows(2).find_map(|width| {
        let (from_point, to_point) = (width[0], width[1]);
        if from_point.left == to_point.left
            || across < from_point.left.min(to_point.left) as f32
            || across > from_point.left.max(to_point.left) as f32
        {
            return None;
        }
        let fraction = (across - from_point.left as f32) / (to_point.left as f32 - from_point.left as f32);
        Some(from_point.top as f32 + (to_point.top as f32 - from_point.top as f32) * fraction)
    })
}

/// The run of x where the bent picture stands a given number of px BELOW the
/// resting surface: the part of the branch the art moves. `(west, east,
/// deepest px)` for the widest run at least `min` px deep (`PROBE_BEND`), or
/// `None` when the frame draws nothing over the surface.
fn deepest_bend(rest: &[ll_format::manifest::PointI32], bent: &[(f32, f32)], min: f32) -> Option<(i32, i32, f32)> {
    let mut runs: Vec<(i32, i32, f32)> = Vec::new();
    let mut open: Option<(i32, f32)> = None;
    let mut last_across = i32::MIN;
    for &(across, line) in bent {
        let at = across.round() as i32;
        let deep = y_at(rest, across).map(|rest_line| line - rest_line);
        match (deep, open) {
            (Some(depth), Some((from, worst))) if depth >= min && at == last_across + 1 => {
                open = Some((from, worst.max(depth)));
                runs.last_mut().expect("an open run").1 = at;
                runs.last_mut().expect("an open run").2 = worst.max(depth);
            }
            (Some(depth), _) if depth >= min => {
                runs.push((at, at, depth));
                open = Some((at, depth));
            }
            _ => open = None,
        }
        last_across = at;
    }
    runs.into_iter().max_by_key(|(width, end, _)| (end - width, *width))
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
    props: &Tunables,
) -> Option<f32> {
    let in_play: Vec<(&PlacedObject, Option<&crate::plant_art::PlantArt>)> =
        plants.iter().zip(arts.iter()).map(|(object, art)| (*object, Some(art))).collect();
    ends_the_flight(lion, &in_play);
    let pre = lion.speed_down;
    for (gi, object) in plants.iter().enumerate() {
        let was = object.anims[gadgets[gi].state_index()].state.clone();
        gadgets[gi].step(object, PHYS_DT);
        lay_grown_plant(object, &was, gadgets[gi].state_index(), Some(&arts[gi]), terrain);
        let index = gadgets[gi].src_index;
        spring_the_jump(&mut gadgets[gi], object, Some(&arts[gi]), plans.get(&index), lion, props);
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
// A probe door (docs/testing-and-harness.md, "Where tests live"): it
// answers "what is the number today" for one throw, so the walk, the
// throw and the reading of its outcome are one script in one order —
// splitting it to fit the budget would be another script.
#[allow(clippy::too_many_lines)]
#[test]
#[ignore]
fn reach_probe_prints_where_a_throw_lands() {
    let level = zaria02();
    let world_width = level.level.world_size.width as f32;
    let world_height = level.level.world_size.height as f32;
    let mut terrain = zaria02_terrain(&level);
    let mut props = Tunables::default();
    if let Ok(spec) = std::env::var("PROBE_SPRING") {
        props.plant_spring = spec.parse().unwrap();
    }
    println!("PLANT_SPRING={} jump_velocity={}", props.plant_spring, props.jump_velocity);
    let (plants, mut gadgets, arts, plans) = grown_chain(&level, &mut terrain, props);
    // The bare branch by the parrots is ground the load lays from its own
    // record (`level_build::branch_ground`); its cycle is not what a reach
    // question asks, so it stands.
    let bare = level.objects.iter().find(|object| object.kind == "BRANCH").expect("the level places one bare branch");
    terrain.add_platforms(std::slice::from_ref(&bare.collision));
    for spec in
        std::env::var("PROBE_REACH").unwrap_or_else(|_| "1330,567@1250:w0.3,j0.9,i3.0".into()).split_whitespace()
    {
        let (place, script) = spec.split_once(':').unwrap_or((spec, "j0.9,i3.0"));
        let (start, to_centre) = place.split_once('@').expect("a start and the x he walks to");
        let start = pair(start);
        let to_centre = to_centre.parse::<f32>().expect("the x he walks to");
        println!("REACH from ({:.0},{:.0}) walking to {to_centre:.0} — script {script}", start[0], start[1]);
        let ground = terrain
            .surface_below(start[0], start[1], start[1] + 120.0)
            .expect("the level puts no ground where the probe starts him");
        let mut lion = Lion::new(start[0], ground.1 - 2.0, props);
        for _ in 0..30 {
            lion.step(&StepInput::default(), &terrain, world_width);
            step_plants(&mut lion, &plants, &mut gadgets, &arts, &plans, &mut terrain, &props);
        }
        if !lion.grounded() {
            println!("  he never settled at ({:.0},{:.0})", lion.centre, lion.foot_line);
            continue;
        }
        println!("  stands at ({:.0},{:.0})", lion.centre, lion.foot_line);
        let dir = if to_centre >= lion.centre { 1 } else { -1 };
        let mut walked = 0u32;
        while (dir > 0 && lion.centre < to_centre) || (dir < 0 && lion.centre > to_centre) {
            if walked > 2400 {
                println!(
                    "  the walk to {to_centre:.0} never came: stopped at ({:.0},{:.0})",
                    lion.centre, lion.foot_line
                );
                break;
            }
            let input = StepInput { dir, push: dir, ..StepInput::default() };
            lion.step(&input, &terrain, world_width);
            if let Some(held) = step_plants(&mut lion, &plants, &mut gadgets, &arts, &plans, &mut terrain, &props) {
                println!("  THROWN mid-walk at ({:.0},{:.0}) at {held:.0} px/s", lion.centre, lion.foot_line);
            }
            if !lion.grounded() {
                println!("  he lost his feet walking to {to_centre:.0}: ({:.0},{:.0})", lion.centre, lion.foot_line);
                break;
            }
            walked += 1;
        }
        // The script, with the same prints the chain probe gives: every
        // throw, every surface change, the top of the arc, and the end.
        let mut apex = lion.foot_line;
        let mut was_ground = lion.grounded();
        for (segment_index, &(seconds, dir, jump)) in keys(script).iter().enumerate() {
            for step_index in 0..(seconds / PHYS_DT) as u32 {
                let input = StepInput {
                    dir,
                    push: dir,
                    jump_pressed: jump && step_index == 0,
                    jump_held: jump,
                    ..StepInput::default()
                };
                lion.step(&input, &terrain, world_width);
                if let Some(held) = step_plants(&mut lion, &plants, &mut gadgets, &arts, &plans, &mut terrain, &props) {
                    println!(
                        "  t={segment_index} step={step_index} THROWN at ({:.0},{:.0}) at {held:.0} px/s",
                        lion.centre, lion.foot_line
                    );
                }
                apex = apex.min(lion.foot_line);
                if lion.grounded() != was_ground {
                    println!(
                        "  t={segment_index} step={step_index} {} x={:.0} y={:.0}",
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
            } else if lion.foot_line > world_height {
                " — down out of the level"
            } else if lion.centre < 0.0 || lion.centre > world_width {
                " — out of the level's width"
            } else {
                ""
            }
        );
        let _ = above_map;
    }
}
