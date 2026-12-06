//! What one level's records say, one named part per family: the lion's
//! rows, his tools and his fight, the level's props, animals and set
//! pieces, its surface, its machinery, its water's cargo and its
//! collectibles. `World::load` calls these parts in the order the records
//! are asked — that order IS the load's law (the animals are armed before
//! the surface is built and caught after it; what the water holds is split
//! only once the machinery exists) — and they stay in this module, beside
//! the `World` they fill, because world.rs is the unit that loads and
//! unloads whole (docs/architecture.md, "Inside ll_game: the module
//! families as they are").
//!
//! Nothing here names a level and nothing here holds state: each part
//! reads its family off the bundle's manifest into the `World` the load
//! is building. That is what keeps a new level its data plus one catalog
//! entry (`tests/level_seam.rs`), and it is why twelve levels add no
//! engine code — a new mechanic family gets a part here and its own
//! module, not conditionals in the old ones.

use super::World;
use crate::PRY_PUSH_ROW;
use crate::assets::LevelAssets;
use crate::combat::load_fight;
use crate::config::{Args, spawn_point};
use crate::creatures::Creature;
use crate::entities::{
    Balloon, chisel_pass, level_balloons, level_chisel, level_crowns, level_surprises, load_wind_ups,
};
use crate::items::{self};
use crate::kind_of;
use crate::level_build::{
    actors, branch_ground, level_falls, level_gadgets, level_walls, level_water, object_animator, ownership,
    palm_platforms, split_in_the_water, throw_state_ticks,
};
use crate::lion::PHYS_DT;
use crate::mechanics::{Boulder, Supply};
use crate::playback::{find_timeline, look_timeline};
use crate::present::sheet_frame;
use crate::rows;
use crate::terrain::Terrain;
use crate::thrown::{THROW_ARM, ThrowRecord};

/// The lion's own rows, read off his script: the walk, the stand, the
/// jump, the two climbs, the two looks, the Walkman and the wait it comes
/// out of, and the stone gesture — each worth exactly what its rows say.
pub(super) fn read_the_lions_rows(wd: &mut World, level: &LevelAssets) {
    wd.walk_timeline = find_timeline(&level.manifest.animations, "A_WALK", "walk").cloned();
    // A_DRAP is the real idle performance: a long pose/breathing
    // loop (~15 s of source durations). There is no "A_IDLE" state.
    wd.idle_timeline = find_timeline(&level.manifest.animations, "A_DRAP", "idle").cloned();
    wd.jump_timeline = find_timeline(&level.manifest.animations, "A_JUMP", "jump").cloned();
    wd.ladder_timeline = find_timeline(&level.manifest.animations, "A_WSP", "climb").cloned();
    wd.rope_timeline = find_timeline(&level.manifest.animations, "A_WSP_LIN", "climb_r").cloned();
    wd.lookup_timeline = look_timeline(&level.manifest.animations, "A_LOOKUP", "look_up", None);
    wd.lookdown_timeline = look_timeline(&level.manifest.animations, "A_LOOKDOWN", "look_dn", Some(4));
    // The Walkman, and the wait it comes out of. `[A_DRAP]` writes
    // `A_TO_BOR(1)=AC_TIME`: when its own clock runs out and nothing
    // else has asked him for anything, he sits down with a radio. That
    // clock IS its row list — 30 rows of standing and breathing, which
    // the idle art cycles whole — so the wait the level states is one
    // pass of them, 14.5 s at their own pacing (pinned by
    // `the_levels_stand_is_a_measured_wait_in_fixed_steps`). `[A_TO_BOR]` and
    // `[A_BOR_END]` are art and nothing else (`F=0,0 G=0,0` on every
    // row), so their states run exactly as long as their rows play.
    wd.walkman_sit = find_timeline(&level.manifest.animations, "A_TO_BOR", "idle").cloned();
    wd.walkman_play = find_timeline(&level.manifest.animations, "A_BORRING", "borring").cloned();
    wd.walkman_end = find_timeline(&level.manifest.animations, "A_BOR_END", "borring").cloned();
    wd.walkman_sit_ticks = wd.walkman_sit.as_ref().map_or(0, rows::row_clock_ticks);
    wd.walkman_end_ticks = wd.walkman_end.as_ref().map_or(0, rows::row_clock_ticks);
    wd.standing_cycle = wd.idle_timeline.as_ref().map_or(0.0, rows::row_clock_seconds);
    // The stone gesture, at the same state-feed scale the climb
    // poses use (the .MOV rows are written 4× the state's own
    // clock): the whole gesture, and the row where the art has the
    // stick bite — frames 0..6 are the lion working at the stone,
    // frame 7 is the stone gone and the lion going over backwards.
    wd.pry_timeline = find_timeline(&level.manifest.animations, "A_KAMIEN", "stone").cloned();
    let (ticks, push) = wd.pry_timeline.as_ref().map_or((0, 0), |tl| {
        let feed_rows = |d: u32| rows::row_tick(d, rows::TIME_FEED_SCALE);
        let push: i64 = tl.timeline[..PRY_PUSH_ROW].iter().map(|(_, d)| feed_rows(*d)).sum();
        (tl.timeline.iter().map(|(_, d)| feed_rows(*d)).sum(), push)
    });
    wd.pry_ticks = ticks;
    wd.pry_push_ticks = push;
    // The lion's throw: both records his script writes the same ask
    // in — the standing gesture and its ask on air — and the
    // `POCISK` body they throw. Read in one place, because the
    // second is the first's ask taken off the ground.
    read_throw(wd, level);
}

/// The tools the level gives its own key: the place for the pickaxe, from
/// the boxes the level wrote, and the tool states it names for the key at
/// nothing.
pub(super) fn read_the_lions_tools(wd: &mut World, level: &LevelAssets) {
    // The place for the pickaxe, from the level's own boxes: the
    // `KILOF_PL` that raises its state and the `RECT` that ends it.
    // What one pass of the climb is worth is read out of the state's
    // own rows — the loop it writes and the `m 9,-40` inside it — so
    // the engine invents neither the reach of a pull nor its pace.
    wd.chisel_timeline = find_timeline(&level.manifest.animations, "A_KILOF", "use").cloned();
    let pass = wd.chisel_timeline.as_ref().and_then(|tl| chisel_pass(tl, &wd.tunables));
    if let (Some(tl), Some(p)) = (wd.chisel_timeline.as_mut(), &pass) {
        // Keep only the rows the cycle actually runs. The authored
        // list continues past the `GOTO_REL` (the `GEN K_GEN1/K_GEN2`
        // rows the exit plays) and opens with the rdir/lock entry
        // rows; the state re-plays the loop span and nothing else
        // while it climbs, so that span alone is what the animator
        // may cycle — playing the whole list made the art walk into
        // poses it never reaches and stall a full second in them.
        tl.timeline = tl.timeline[p.from..=p.to].to_vec();
        tl.moves.retain(|(m, ..)| *m >= p.from && *m <= p.to);
        for m in &mut tl.moves {
            m.0 -= p.from;
        }
        tl.loops.clear();
    }
    wd.chisel_zone = match &pass {
        Some(p) => level_chisel(&level.manifest.regions).map(|mut z| {
            z.pass_ticks = p.ticks;
            z.chop_ticks = p.chop;
            z.step = p.step;
            z
        }),
        None => None,
    };
    wd.chisel_seconds = pass.as_ref().map_or(0.0, |p| p.ticks as f32 * PHYS_DT);
    if let Some(z) = &wd.chisel_zone {
        log::info!(
            "the level's place for the pickaxe: box ({:.0},{:.0};{:.0},{:.0}) up to y={:.0}, \
                 {} px a pull over {:.2} s, the blow at {:.2} s into each pull",
            z.left,
            z.top,
            z.right,
            z.bottom,
            z.end_line,
            z.step.1,
            wd.chisel_seconds,
            z.chop_ticks as f32 * PHYS_DT
        );
    }
    // The tool states the level writes for its tool key at nothing,
    // from the same script: the answer when neither the level's
    // stone nor its rock is here — and on ZARIA.02 the one pour of
    // its watering can. All are the level's own states on their own
    // sheets, so what they cost and look like is read, never
    // guessed (see `lion::start_wind`).
    wd.wind_ups = load_wind_ups(&level.manifest.animations);
    log::info!(
        "the level's tool wind-ups: {}",
        if wd.wind_ups.is_empty() {
            "this level's lion has none — the tool key at nothing stays silent".to_string()
        } else {
            wd.wind_ups
                .iter()
                .map(|(tool, w)| {
                    if w.runs_out {
                        format!(
                            "{} works {} once: {} rows over {:.2} s, ending where its rows do",
                            tool.label(),
                            w.state,
                            w.timeline.timeline.len(),
                            w.seconds
                        )
                    } else {
                        format!(
                            "{} holds {} out for {:.2} s with {} rows of {}",
                            tool.label(),
                            w.state,
                            w.seconds,
                            w.timeline.timeline.len(),
                            w.timeline.sheet
                        )
                    }
                })
                .collect::<Vec<_>>()
                .join("; ")
        }
    );
}

/// The lion's fight kit, from his own state records: both weapons, the
/// three poses each, and the windows their rows arm.
pub(super) fn read_the_lions_fight(wd: &mut World, level: &LevelAssets) {
    // The lion's fight kit, from his own state records: both
    // weapons, the three poses each, and the windows their rows arm.
    wd.fight = load_fight(&level.manifest.animations);
    wd.hit_timeline = find_timeline(&level.manifest.animations, "A_DOSTAL", "hit").cloned();
    log::info!(
        "the lion's fight: {}",
        match &wd.fight {
            Some(f) => format!(
                "{} hand(s), {} attack state(s)",
                f.hands.len(),
                f.hands.iter().map(|(_, s)| s.iter().filter(|x| x.is_some()).count()).sum::<usize>()
            ),
            None => "this level's lion has no attack states".into(),
        }
    );
}

/// The level's props and the marks of its run: its balloons,
/// question-mark boxes and crowns, and the place a lost life comes back
/// to — the spawn it started at.
pub(super) fn read_the_levels_props(wd: &mut World, args: &Args, level: &LevelAssets) {
    // The level's balloons, question-mark boxes and crowns, and the
    // lives the HUD counts: the original's level-start verb lands
    // energy 100 and 5 lives (reference PR-550). A life comes back
    // at the level's start until a crown marks somewhere else.
    wd.balloons = level_balloons(&level.manifest.objects);
    // The difficulty word: the level's own law unless the command
    // asked for one run (`Args::easy`, `manifest.gameplay.easy`).
    let easy = args.easy.unwrap_or(level.manifest.gameplay.easy);
    wd.surprises = level_surprises(&level.manifest.objects, easy);
    if !wd.surprises.is_empty() {
        let charges: Vec<String> = wd.surprises.iter().map(|b| b.charges.to_string()).collect();
        log::info!(
            "the level's question-mark boxes: {} wearing {} {}",
            wd.surprises.len(),
            charges.join(","),
            if easy {
                "— the difficulty word has doubled what the level authored"
            } else {
                "— exactly what the level authored"
            }
        );
    }
    wd.crowns = level_crowns(&level.manifest.objects);
    wd.checkpoint = spawn_point(args, level);
}

/// The water the level placed and the endings its lion's script writes:
/// the dive and its exit, the departure and the cut of a lost life.
pub(super) fn read_the_lions_water_and_leaving(wd: &mut World, level: &LevelAssets) {
    // The water, from the level's own records: the `DRECT` it places
    // over its pool, the two lion states that run there, and what the
    // exit state commands. A level that places no box has no dive.
    wd.dive_timeline = find_timeline(&level.manifest.animations, "A_WPAD", "wet").cloned();
    wd.exit_timeline = find_timeline(&level.manifest.animations, "A_WYJSCIE", "dry").cloned();
    // The ending: the lion's own departure state, at the same ÷4 row
    // clock its art plays at, so the two of them leave together.
    wd.departure_timeline = find_timeline(&level.manifest.animations, "A_ODLOT", "end").cloned();
    wd.departure_ticks = wd.departure_timeline.as_ref().map_or(0, |tl| rows::state_ticks(tl, rows::TIME_FEED_SCALE));
    wd.departure_seconds = wd.departure_ticks as f32 * PHYS_DT;
    // What a life costs, in rows: the deflation played once, plus the
    // looped rows up to the state's OWN exit — `A_DEAD(33)` on a
    // 31-row state is its tail loop once more (`loops: (30,27)`),
    // read from the transitions rather than invented. The state's
    // other exit, `|K_ANY`, is the skip key, not a clock. What a lost
    // life is HEARD with is a tune of its own (see
    // `ll_cook::manifest::Manifest::death_music`), so the cut is
    // stretched to that tune's length when the life is spent —
    // `stretch_deflation`, and the frame that starts the tune is the
    // frame that asks for it.
    wd.death_rows = find_timeline(&level.manifest.animations, "A_DEAD", "death").cloned();
    wd.death_timeline = wd.death_rows.clone();
    // The row its own `GOTO_REL` cycles back to: the cut's picture is
    // played once through the puffing half and then cycles those rows
    // and only those, however many copies the tune asks for.
    wd.death_loop = wd.death_rows.as_ref().map_or(0, rows::tail_loop_start);
    wd.death_ticks = wd.death_timeline.as_ref().map_or(0, |t| {
        let all: u32 = t.timeline.iter().map(|(_, d)| *d).sum();
        let exit = t
            .transitions
            .iter()
            .find(|(st, _, cond)| st == &t.state && cond == "AC_TIME")
            .and_then(|(_, row, _)| row.as_deref()?.parse::<usize>().ok())
            .unwrap_or(t.timeline.len());
        let loop_start = rows::tail_loop_start(t);
        let extra: u32 =
            t.timeline.iter().skip(loop_start).take(exit.saturating_sub(t.timeline.len())).map(|(_, d)| *d).sum();
        rows::row_tick(all + extra, rows::TIME_FEED_SCALE)
    });
    wd.death_seconds = wd.death_ticks as f32 * PHYS_DT;
    // What stays on screen when those rows have run out: the last of
    // them, held. The state ends at `A_DEAD`, which is where the
    // shipped script stops asking about him; this engine has no
    // end-of-level to hand him to, so the last picture of the `end`
    // sheet — the two of them, gone — is what the level is left
    // showing.
    wd.departure_end = wd.departure_timeline.as_ref().map(|t| {
        let mut held = t.clone();
        held.timeline = t.timeline.last().map_or_else(Vec::new, |last| vec![*last]);
        held
    });
    wd.water_box = level_water(&level.manifest.animations, &level.manifest.regions);
    if let Some(w) = &wd.water_box {
        log::info!(
            "the level's water: box ({},{};{},{}), {} + {} rows, exit {:?}{}",
            w.left,
            w.top,
            w.right,
            w.bottom,
            w.dive_ticks,
            w.exit_ticks,
            w.exit_pos,
            if w.exit_left { ", turned left" } else { "" }
        );
        wd.dive_seconds = w.dive_ticks as f32 * PHYS_DT;
        wd.exit_seconds = w.exit_ticks as f32 * PHYS_DT;
    }
}

/// The level's animals: who owns what picture, which bodies the engine
/// drives, and which of them the level gave something to throw.
pub(super) fn read_the_levels_animals(wd: &mut World, args: &Args, level: &LevelAssets) {
    // Placed objects animate their own baked idle loops in place;
    // whatever another body of this engine drives is kept away from
    // the generic playback by the one `Owner` table — computed
    // here, once, and asked by name everywhere else.
    wd.object_owners = ownership(&level.manifest.objects);
    wd.object_anims = level
        .manifest
        .objects
        .iter()
        .zip(&wd.object_owners)
        .map(|(o, owner)| object_animator(o, *owner, wd.tunables.fallback_state_seconds))
        .collect();
    wd.creatures = actors(level, &wd.object_owners, wd.tunables);
    // `--no-creatures`: the animals stay unarmed, so nothing walks, throws
    // or is drawn, and the count left out is said — such a run has to look
    // like one, not like a level that never had animals.
    wd.no_creatures = args.no_creatures;
    if wd.no_creatures {
        log::info!("--no-creatures: {} animals the level placed are out of this run", wd.creatures.len());
        wd.creatures.clear();
    }
    // Which of them the level gave something to throw. ZARIA.01 ends
    // both its bird records with `POCISK,jajo.ani,jajo.mov,0,0` — a
    // body of the fruit class, in that class's own egg art, standing
    // at the animal — and an animal whose record wrote no such line
    // has no ammunition and never throws.
    wd.ammo = wd
        .creatures
        .iter()
        .filter_map(|c| {
            let parent = level.manifest.objects[c.src_index].pos;
            ThrowRecord::carried_by(&level.manifest.objects, "POCISK", parent, &wd.tunables).map(|r| (c.src_index, r))
        })
        .collect();
    for c in &mut wd.creatures {
        if wd.ammo.contains_key(&c.src_index) {
            c.carries_thrown_body();
        }
    }
    if !wd.ammo.is_empty() {
        log::info!(
            "the level's animals carry {} thrown record(s): {}",
            wd.ammo.len(),
            wd.ammo
                .keys()
                .map(|i| format!(
                    "{} at ({},{})",
                    kind_of(&level.manifest.objects, *i),
                    level.manifest.objects[*i].pos.left,
                    level.manifest.objects[*i].pos.top
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

/// The level's set pieces, armed from its own placements, and the
/// `--climbs-down` word that parks its ladders and ropes first.
pub(super) fn arm_the_levels_machines(wd: &mut World, args: &Args, level: &LevelAssets) {
    wd.gadgets = level_gadgets(&level.manifest.objects, &wd.object_owners, wd.tunables);
    // `--climbs-down`: the level's ladders and ropes, already let down
    // to the state their own trigger parks them in. Nothing else is
    // arranged by hand — the grip window, the pose and the climb are
    // the level's from the first tick.
    if args.climbs_down.unwrap_or(level.manifest.gameplay.climbs_down) {
        let mut let_down = 0;
        for g in wd.gadgets.iter_mut() {
            let obj = match level.manifest.objects.get(g.src_index) {
                Some(o) => o,
                None => continue,
            };
            let climbable = obj.kind.eq_ignore_ascii_case("LINA") || obj.kind.eq_ignore_ascii_case("DRABINKA");
            if climbable && g.park(obj) {
                let_down += 1;
            }
        }
        log::info!("--climbs-down: {let_down} ladder/rope let down at start");
    }
}

/// The surface and the faces: the level's own polylines, the platforms
/// its palms and grown branches lay, and the walls of the file its
/// `blokady=` names. The one `Terrain` everything else is asked against.
pub(super) fn build_the_ground_and_walls(wd: &mut World, level: &LevelAssets) -> Terrain {
    // The level's walking surface, built first: the boulders of the
    // cliff head are placed ON it (their authored position is where
    // they are dropped from) and it is the route they roll along.
    let mut ground = level.manifest.ground.polylines.clone();
    ground.extend(palm_platforms(level));
    // …and the branch the level's hill ends on, which its own record
    // breaks off and regrows (`level_build::branch_ground`).
    ground.extend(branch_ground(level));
    let world_h = level.manifest.level.world_size.height as f32;
    let mut terrain = Terrain::from_polylines(&ground, world_h);
    // The level's own walls: the records of the file its `blokady=`
    // entry names (ZARIA.01: `zar.blk`). The original asks them of
    // every mover's box on every step, the lion's included, and its
    // lion answers by walking against the face (`A_ZABLOK(x)=
    // AC_BLOK`); they are the only walls this engine has.
    let walls = level_walls(level);
    if log::log_enabled!(log::Level::Debug) && !walls.is_empty() {
        log::debug!(
            "the level's walls: {} records: {}",
            walls.len(),
            walls.iter().map(|w| format!("x={} y={}..{}", w.face, w.top, w.bottom)).collect::<Vec<_>>().join(", ")
        );
    }
    terrain.add_walls(&walls);
    // The same lines the physics uses, for the test view.
    wd.ground_lines = ground;
    terrain
}

/// The level's machinery, built from the placements' boxes so the physics
/// bodies match the art: its lake, the boulders on its head, and the
/// falls those boulders close.
pub(super) fn build_the_levels_machinery(wd: &mut World, args: &Args, level: &LevelAssets, terrain: &Terrain) {
    let world_h = level.manifest.level.world_size.height as f32;
    // The lake and the boulders above it: the level's own
    // machinery, built from the placements' boxes so the physics
    // bodies match the art.
    wd.water = level.manifest.objects.iter().enumerate().find(|(_, o)| Supply::is_water(o)).and_then(|(i, o)| {
        let (w, h) = sheet_frame(level, &o.anims[0].sheet, 0).map(|f| (f.width, f.height))?;
        Supply::from_placed(i, o, (w, h))
    });
    wd.boulders = level
        .manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| Boulder::is_boulder(o))
        .filter_map(|(i, o)| {
            // The body a boulder blocks and stands on is the pose it
            // comes to rest in — the frame its `A_STAND` state draws
            // once seated — not the tallest pose of its roll.
            let (w, h) = Boulder::standing_box(o, &level.manifest.sheets)?;
            Boulder::from_placed(i, o, (w, h), terrain, world_h)
        })
        .collect();
    if log::log_enabled!(log::Level::Debug) && !wd.boulders.is_empty() {
        log::debug!(
            "the stones and the bodies they present: {}",
            wd.boulders
                .iter()
                .map(|b| format!("x={:.0} foot={:.0} body {:.0}x{:.0}", b.centre, b.foot_line, b.width, b.height))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    // The waterfalls: every `ZWODOSPD,…,wodospad.grp` header's
    // members are one authored set — the column, the flow over its
    // head, the splash at its foot. They are gathered by the header
    // that placed them, and their column is where its art is drawn,
    // so the boulder that lies across it is the one that closes it.
    wd.falls = level_falls(&level.manifest);
    // `--dry-falls`: the level as it stands after the three boulders
    // have been worked and seated. Nothing else is arranged by hand
    // — the supply is cut by the same first tick that cuts it in
    // play, and the creatures that wait in that water come out by
    // the same call.
    if args.dry_falls.unwrap_or(level.manifest.gameplay.dry_falls) {
        for f in wd.falls.iter_mut() {
            f.cut();
        }
    }
}

/// What the level placed in its own water waits for the supply to be cut
/// — one law, one predicate, one release (`split_in_the_water`).
pub(super) fn split_what_the_water_holds(wd: &mut World, level: &LevelAssets) {
    // The creatures the level placed IN its own water are not there
    // while that water runs: the fish of the head and the spider at
    // the foot of its falls wait, unseen, until the supply is cut
    // (`Supply::lives_in_the_water`).
    if let Some(water) = &wd.water {
        let (dry, wet) = split_in_the_water(
            std::mem::take(&mut wd.creatures),
            |c: &Creature| c.src_index,
            &level.manifest.objects,
            water,
            &wd.falls,
            &mut wd.hidden_objects,
        );
        wd.creatures = dry;
        wd.waiting_creatures = wet;
    }
    // …and the balloons the level placed in that same water wait for
    // the supply to be cut exactly the same way (the user,
    // 2026-11-30: "baloon below water should appears after water
    // dissapears same way like fishes and spider"). One law, one
    // predicate, one release: see `split_in_the_water`.
    if let Some(water) = &wd.water {
        let (dry, wet) = split_in_the_water(
            std::mem::take(&mut wd.balloons),
            |b: &Balloon| b.src_index,
            &level.manifest.objects,
            water,
            &wd.falls,
            &mut wd.hidden_objects,
        );
        wd.balloons = dry;
        wd.waiting_balloons = wet;
        if !wd.waiting_balloons.is_empty() {
            log::info!(
                "the level's balloons: {} hanging, {} waiting under its water",
                wd.balloons.len(),
                wd.waiting_balloons.len()
            );
        }
    }
}

/// Collectibles for this level: every one read off the level's own
/// authored placements — `POCISK` fruit and the expanded `GRABG` groups'
/// `GRABOBJ` tools — drawn by the object pipeline with their real sprites
/// until collected. The HUD needs nothing extra either: its art is the
/// level's cooked belt sheets (`manifest.hud`).
pub(super) fn read_the_pickables(wd: &mut World, level: &LevelAssets) {
    // Collectibles for this level: every one read off the level's
    // own authored placements — `POCISK` fruit and the expanded
    // `GRABG` groups' `GRABOBJ` tools — drawn by the object
    // pipeline with their real sprites until collected. The HUD
    // needs nothing extra either: its art is the level's cooked
    // belt sheets (`manifest.hud`).
    wd.items = items::authored_pickups(&level.manifest);
    log::info!(
        "pickables on the map: {} (all authored); interface belt items: {}",
        wd.items.len(),
        level.manifest.hud.len()
    );
}

/// The count the interface shows when a level starts, in the order the
/// words rank. The command's `--lives` first: it exists so the LAST
/// life and the frame that follows it are a scenario, not an errand
/// through the level, and it asks for one run (same shape as
/// `--energy` beside the level's own `energy_at_start`). Then `carry` —
/// the map's memory of the chapter BEFORE this one, the lives that
/// ending left (`menu::carry_for`, handed down by `flow`; asked
/// 2026-12-02: "if i finish zaria 1 with 2 lives zaria 2 starts with 2
/// lives"). The level's own `start_lives` last, which is what the
/// first chapter and every chapter whose predecessor was never finished
/// stand on. The rare middle case is named in the log, so a play reads:
/// a level that starts below its own count says whose number it wears.
/// The lion's throw, read from the two records his own script writes
/// the same ask in. The standing gesture (`A_RZUT`, `seq=throw`) is
/// eight 300 ms rows at the state-feed scale, and the tick its LAST row
/// begins at is where the fruit leaves the hand: frames 1..6 of the
/// `throw` sheet still hold the coconut (the exact 12×13 sprite is in
/// frames 3, 4 and 5), and the last two draw the arm finished with
/// nothing in it. His air ask (`A_RZUT_UP`, the `i` sheet) is the same
/// ask between jumps — its own row list at 200 ms and its own release
/// row, read off its own art by the same last-row law. A level whose
/// records carry no `i` sheet has no air throw and says nothing.
pub(super) fn read_throw(wd: &mut World, level: &LevelAssets) {
    wd.throw_timeline = find_timeline(&level.manifest.animations, "A_RZUT", "throw").cloned();
    let (rows, release) = wd.throw_timeline.as_ref().map_or((0, 0), throw_state_ticks);
    wd.throw_rows = rows;
    wd.throw_release_rows = release;
    wd.air_throw_timeline = find_timeline(&level.manifest.animations, "A_RZUT_UP", "i").cloned();
    let (air_rows, air_release) = wd.air_throw_timeline.as_ref().map_or((0, 0), throw_state_ticks);
    wd.air_throw_rows = air_rows;
    wd.air_throw_release_rows = air_release;
    // The thrown body is the level's own `POCISK`, the same class as
    // the fruit hanging on its trees: one script for the whole class,
    // so the first placement that writes a flight answers for all.
    wd.throw_record = ThrowRecord::find(&level.manifest.objects, "POCISK", &wd.tunables);
    if let (Some(tl), Some(r)) = (&wd.throw_timeline, &wd.throw_record) {
        let o = &level.manifest.objects[r.src_index];
        log::info!(
            "the lion's throw: {} rows of the `throw` sheet ({} physics ticks), the fruit let go \
             {}/{} ticks in, flying the {} record at ({},{}) — its line ({:.0},{:.0}) at his \
             arm's {:.0} px/s, {:.2}s of smoke when it lands",
            tl.timeline.len(),
            rows,
            release,
            rows,
            o.kind,
            o.pos.left,
            o.pos.top,
            r.launch.0,
            r.launch.1,
            THROW_ARM,
            r.smoke_seconds,
        );
    }
    if let (Some(tl), Some(r)) = (&wd.air_throw_timeline, &wd.throw_record) {
        log::info!(
            "the lion's throw on air: {} rows of the `i` sheet ({} physics ticks), the fruit let \
             go {}/{} ticks in, on the same {} flight the ground gesture throws",
            tl.timeline.len(),
            air_rows,
            air_release,
            air_rows,
            level.manifest.objects[r.src_index].kind,
        );
    }
}
