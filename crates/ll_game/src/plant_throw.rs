//! HOW HARD A GROWN BRANCH THROWS is the level's next step, measured.
//!
//! WHY THIS IS A MODULE AND NOT A CONSTANT (2026-12-05, at ZARIA.02's three
//! `JBRANCH` plants, the user: "apply all behaviours of that branch to rest 2
//! branches, only check that strenght of throwing will be enought/not to big
//! to achive, from first branch second, from second third and from third
//! platform close to two parrots"; then, when one typed number was shown by
//! measurement to be unable to do both — at 400 px/s of added spring the low
//! branch skips its neighbour and lands on the top branch, while the top
//! branch needs ~600 to reach the parrots' hill — "third branch can throw
//! lion out of up line of level, but only that much as neccessary to achive
//! next platform"):
//!
//! `[A_WAIT] A_JUMP(1)=K_GEN2` names a spring and never its size, and one
//! typed size cannot stair a level whose steps are 125 px, 165 px and a 214 px
//! crossing. So the strength is READ, per plant, from the level: **a branch
//! throws with the least that carries a body to ITS next platform, and no
//! further.** That is one law, applied the same way at every plant that meets
//! it — and the ceiling the reports asked for ("not to big", "no branch on the
//! top") is not a second number: it is what a minimum is.
//!
//! THE NEXT PLATFORM IS THE NEXT BRANCH, AND ONLY WHERE THERE IS NO NEXT
//! BRANCH, A PLATFORM (2026-12-05, the user's next words: "branches must be
//! use in order, it is imposible to jump instantly form third branch, first
//! must be jump from first to second, and from second to third, but it is
//! possible to jump multiple time on same branch since jump to next, on fail
//! lion must start on first"). The cheapest surface in reach is not the
//! chain's next step — the shelf 60 px above ZARIA.02's low branch is a
//! cheaper ask than the branch 125 px above it, and the stair the user
//! described climbs the branches. So the search asks the level's other plants
//! first: a plant with another grown branch above it is sized for that branch;
//! a plant that is the LAST branch of a chain is sized for the platform beyond
//! it. Each link is then written back the other way round as
//! [`PlantThrow::previous`] — "the branch that must have thrown him here" —
//! and that is what refuses a step that skips one. The refusal itself is
//! played out at the contact, in [`crate::gadgets`]; this module only reads
//! the level and writes both halves down.
//!
//! WHAT COUNTS AS REACHABLE, in the engine's own terms:
//!
//! - a surface other than his own — another grown plant's drawn surface
//!   (`crate::plant_art`, the branch the player sees) or one of the level's
//!   own ground polylines, its shelves, hills and walkways;
//! - at his level or above it: no more than [`REACH_DROP_PX`] below the point
//!   he would leave from. A platform lower than that is the way DOWN, and
//!   falling needs no spring — that is what makes the parrots' hill the top
//!   branch's next step and not the shelf 240 px under it;
//! - a platform his own legs CANNOT reach — asked with his own `jump_velocity`
//!   from the point of his own surface nearest the target, not from the narrower
//!   part of it that throws, and asked of the platform as one platform: if any
//!   part of it is a step he can already take, the whole platform is a place he
//!   can stand and the branch is not asked for it. The branch is not asked to
//!   compete with his keys;
//! - and asked for no further than [`REACH_LIMIT_PX_PER_S`] lets him go: a
//!   platform that needs more than that is a different part of the level, not
//!   this branch's next step.
//!
//! Of those, the cheapest platform is the next one, and the strength is the
//! least its nearest point asks for. (Measured at ZARIA.02 on 2026-12-05, that
//! grouping is what sizes the top branch for the parrots' hill rather than for
//! the level's own top path 60 px west of it, whose near end is a step across a
//! gap his jump takes.) For the three plants of ZARIA.02 the reading is branch 2
//! for branch 1, the top branch for branch 2, and the hill the two `PARROT`s
//! patrol over for the top branch — the route the user named, arrived at from
//! the level's geometry with no per-placement table anywhere.
//!
//! A CHAIN STEP IS LANDED ON, NOT GRAZED (2026-12-05, later the same day, at
//! those measured minimums in the window: "first branch should throw bit
//! higher", then "first and second branch should have little buffer of jump
//! high"): the least that reaches a point is the arc whose apex grazes it, and
//! a step the stair continues from is a place he must land ON, settle, and be
//! thrown from again. So a candidate that is itself a spring plant's surface is
//! asked with [`CHAIN_STEP_BUFFER_PX`] of height over the graze. The chain's
//! LAST step keeps the bare minimum: the platform beyond the last branch is
//! where the stair ends, and "only that much as neccessary to achive next
//! platform" stands there without a buffer — the same report, its other half.
//!
//! THE BALLISTIC HALF IS THE LION'S OWN, NOT A SECOND MODEL: the arc is the
//! engine's gravity (`lion::GRAVITY_RISE`/`GRAVITY_FALL`), the reach is his air
//! steering (`lion::AIR_INTENT` at `lion::AIR_ACCEL`, read from standing still —
//! a body a branch throws arrives nearly still, and ZARIA.02's top branch runs
//! 62 px, too short to build a run on), and the margin is one walking step
//! (`lion::STEP_TOL`): his feet meet a surface within that, and a plan that
//! ignores it aims a throw at an edge he would miss by a pixel. A throw is
//! straight up (`gadgets::spring_the_jump`), so the only horizontal in the plan
//! is his own steering. That is why the top branch's crossing costs height
//! rather than a sideways half, and why its arc may stand above the level's top
//! edge: the user allowed that far, and a minimum goes no further.
//!
//! `gadgets::PLANT_SPRING` stays a named property and is what stands WHERE
//! NOTHING WAS MEASURED: a test fixture, a level that places one isolated
//! branch, a bundle whose art this repository does not carry. It is not a floor
//! over a measured size — the user's "only that much as neccessary to achive
//! next platform" is a maximum as well as a minimum, and a property that
//! over-rode the level's answer would be this engine answering instead.

use std::collections::BTreeMap;

use ll_format::manifest::{Manifest, PointI32};

use crate::lion::{AIR_ACCEL, AIR_INTENT, BODY_TOP, GRAVITY_FALL, GRAVITY_RISE, JUMP_VELOCITY, STEP_TOL};
use crate::plant_art::PlantArt;

/// How far BELOW a plant's own launch surface a platform still counts as "at
/// his level": one body of his plus the step his feet are read with
/// (`lion::BODY_TOP` + `lion::STEP_TOL`, the same two numbers the walking
/// question uses). Below that the level is asking him to go DOWN, and falling
/// needs no spring. Measured at ZARIA.02: the parrots' hill stands 6..56 px
/// under the top branch — within one body, the way a ledge is stepped down to —
/// while the branch under the middle branch stands 120 px under it, which is
/// the way back down, not a step ("branches must be use in order", 2026-12-05).
pub(crate) const REACH_DROP_PX: f32 = BODY_TOP + STEP_TOL;

/// The search stops here: a candidate that needs a faster let-go than this is
/// not the branch's next platform, it is a different part of the level. Not a
/// feel knob — a bound on the search; no shipped level asks near it (the
/// largest measured ask at ZARIA.02 is ~600 px/s of added spring).
pub(crate) const REACH_LIMIT_PX_PER_S: f32 = 1600.0;

/// The height a CHAIN STEP is measured with over the bare graze a minimum
/// gives: half the lion's body (`lion::BODY_TOP / 2`). The arc of a true
/// minimum apexes AT the platform and crosses it with no fall — fine for the
/// stair's last step, where he came to climb down anyway, but the stair's
/// middle steps are places he must land on, settle on, and be thrown from
/// again, and a graze reads as brushing the branch's end, not standing on the
/// branch. The user asked for exactly this buffer, and only for those steps
/// (2026-12-05: "first branch should throw bit higher", "first and second
/// branch should have little buffer of jump high") — the last branch of the
/// chain keeps the plain minimum, its own report's "only that much as
/// neccessary to achive next platform" being that other half. Asked only of
/// candidates that are themselves spring plants' surfaces: what makes a step
/// continue the chain is that it throws again.
pub(crate) const CHAIN_STEP_BUFFER_PX: f32 = BODY_TOP / 2.0;

/// Where a plant's throw is aimed, how hard it must be, and which branch he
/// had to come from to be entitled to it.
#[derive(Debug, Clone, Copy)]
pub struct PlantThrow {
    /// The point of the next platform this branch is sized for.
    pub target: (f32, f32),
    /// The px/s the branch must ADD to his own jump to reach it. Below the
    /// floor `gadgets::PLANT_SPRING` the floor stands: the level's geometry
    /// states a minimum, never a maximum, about the floor itself.
    pub extra_px_per_s: f32,
    /// The OTHER plant that must have thrown him onto this one before this one
    /// throws at all — `None` for the first branch of a chain, which any
    /// arrival answers. Read back from the plans of the branches below: the
    /// same link seen from its other end ("branches must be use in order",
    /// 2026-12-05). The refusal this answers is `crate::gadgets`.
    pub previous: Option<usize>,
}

/// Every plant the level places that draws a branch, sized to its own next
/// platform and ordered by the chain those platforms make. Read at the load,
/// where the bundle's pictures and its ground polylines are both in hand —
/// the same place `plant_art` reads the surfaces, and for the same reason:
/// the engine asks the level, not a table.
pub fn measure(manifest: &Manifest, pictures: &BTreeMap<usize, PlantArt>) -> BTreeMap<usize, PlantThrow> {
    let mut plans: BTreeMap<usize, PlantThrow> = BTreeMap::new();
    for (index, art) in pictures {
        // NO THROW IN THE RECORD, NO SIZE NEEDED: the `TREE` by the rhino grows
        // a platform and never throws, and a chain is a chain of throws — its
        // crown is a step a branch may reach, never a step that reaches.
        if !crate::gadgets::is_spring(&manifest.objects[*index]) {
            continue;
        }
        let laid = art.surface();
        // Where his feet may be standing and this plant's throw still counts:
        // the run its own picture bends (`PlantArt::spring_span`), and where
        // no throw frames were measured, the whole surface it lays.
        let Some((from, to)) =
            art.spring_span().or_else(|| Some((laid.first()?.left as f32, laid.last()?.left as f32)))
        else {
            continue;
        };
        // THE NEXT BRANCH FIRST. The level's other grown plants; and only if
        // none of them is a step he could be thrown to, the level's own
        // ground — the platform beyond the last branch of the chain. A plant
        // that throws again is a step the stair continues from and is asked
        // with the landing buffer; a crown that never throws (the rhino's
        // `TREE`) and the level's ground are chain-ends and stay bare.
        let mut next: Option<PlantThrow> = None;
        for (other, art) in pictures.iter().filter(|(other, _)| *other != index) {
            let buffer = if crate::gadgets::is_spring(&manifest.objects[*other]) { CHAIN_STEP_BUFFER_PX } else { 0.0 };
            best_toward(&mut next, &art.surface(), &laid, from, to, buffer);
        }
        if next.is_none() {
            for surface in &manifest.ground.polylines {
                best_toward(&mut next, surface, &laid, from, to, 0.0);
            }
        }
        if let Some(mut next) = next {
            next.previous = None;
            plans.insert(*index, next);
        }
    }
    // THE ORDER, read back from the other end: a branch whose plan aims at
    // another branch's surface is that branch's step, so that one is not to
    // throw until this one has. Ties (two branches aiming at one) go to the
    // cheapest throw, the same yardstick as everywhere else here.
    let mut links: Vec<(usize, usize, f32)> = Vec::new();
    for (from, plan) in &plans {
        for (to, art) in pictures {
            if to != from && stands_on(&art.surface(), plan.target) {
                links.push((*from, *to, plan.extra_px_per_s));
            }
        }
    }
    for (from, to, cost) in links {
        let current = plans
            .get(&to)
            .is_some_and(|plan| plan.previous.is_some_and(|previous| plans[&previous].extra_px_per_s <= cost));
        if !current && let Some(plan) = plans.get_mut(&to) {
            plan.previous = Some(from);
        }
    }
    plans
}

/// THE CHEAPEST STEP ON ONE CANDIDATE PLATFORM, kept in `best` — and nothing at
/// all if the platform is one his own legs already reach, whatever its farther
/// points would cost. Grouping the question by platform is the law: the branch is
/// sized for its next PLATFORM, and a platform he can already stand on has no
/// part of it that needs a throw. (Asked point by point instead, ZARIA.02's top
/// branch was sized for the far end of the level's own top path — its near end
/// is a step across a gap his jump takes, and its far end a cheaper ask than the
/// parrots' hill. Measured 2026-12-05.) `laid` is the surface the body stands on
/// and `(from, to)` the part of it a throw counts from — the ask is asked of the
/// plant, so the launch point is the point of its own arm nearest where it is
/// going, and the height the arc starts from is that point's height. The
/// `buffer` is how far over the bare graze a true minimum draws this platform
/// is asked with — [`CHAIN_STEP_BUFFER_PX`] where the platform is itself a
/// spring plant's surface (a step the stair continues from is a step landed
/// ON), zero where the chain ends.
fn best_toward(
    best: &mut Option<PlantThrow>,
    surface: &[PointI32],
    laid: &[PointI32],
    from: f32,
    to: f32,
    buffer: f32,
) {
    if surface.iter().any(|point| own_jump_reaches(laid, (point.left as f32, point.top as f32))) {
        return;
    }
    for point in surface {
        let stand_across = (point.left as f32).clamp(from.min(to), from.max(to));
        let Some(stand_line) = surface_line(laid, stand_across) else { continue };
        if point.top as f32 > stand_line + REACH_DROP_PX {
            continue;
        }
        let Some(let_go) = required_let_go(stand_across, stand_line, point.left as f32, point.top as f32, buffer)
        else {
            continue;
        };
        if let_go > REACH_LIMIT_PX_PER_S {
            continue;
        }
        let next = PlantThrow {
            target: (point.left as f32, point.top as f32),
            extra_px_per_s: let_go - JUMP_VELOCITY,
            previous: None,
        };
        if best.is_none_or(|held| next.extra_px_per_s < held.extra_px_per_s) {
            *best = Some(next);
        }
    }
}

/// Does a point lie on a drawn surface — the question that makes one branch's
/// plan the next branch's step. A pixel of tolerance, because the candidates
/// this answers were taken from these same polylines and the arc's aim is
/// rounded with them.
fn stands_on(surface: &[PointI32], at: (f32, f32)) -> bool {
    surface_line(surface, at.0).is_some_and(|line| (line - at.1).abs() <= 1.0)
}

/// The line of a drawn surface at one across — the same polyline the terrain
/// was built from, read the way `Terrain` reads it. Outside its own points a
/// surface answers `None`: there is no platform there to stand on.
fn surface_line(surface: &[PointI32], at_across: f32) -> Option<f32> {
    let (first, last) = (surface.first()?, surface.last()?);
    let at_across = at_across.clamp(first.left.min(last.left) as f32, first.left.max(last.left) as f32);
    surface
        .windows(2)
        .find(|segment| {
            at_across >= segment[0].left.min(segment[1].left) as f32
                && at_across <= segment[0].left.max(segment[1].left) as f32
        })
        .map(|segment| {
            let run = segment[1].left as f32 - segment[0].left as f32;
            if run.abs() < f32::EPSILON {
                return segment[0].top as f32;
            }
            let along = (at_across - segment[0].left as f32) / run;
            segment[0].top as f32 + (segment[1].top as f32 - segment[0].top as f32) * along.clamp(0.0, 1.0)
        })
}

/// HIS OWN LEGS, ASKED OVER THE WHOLE SURFACE HE STANDS ON — the point of it
/// nearest the target, his own `jump_velocity`, the reach his body gives him. A
/// body walking a branch may stand anywhere on it; only the part its picture
/// bends throws, and the two are not the same run. A step this reaches is a step
/// the level already gave him and no branch is asked for it: measured at
/// ZARIA.02 on 2026-12-05, this is the difference between sizing the top branch
/// for the level's own top path 60 px west of it — a step across a gap, which
/// his own jump takes — and sizing it for the parrots' hill, which is the step
/// the user named.
fn own_jump_reaches(laid: &[PointI32], at: (f32, f32)) -> bool {
    let (left, right) = laid
        .iter()
        .fold((f32::MAX, f32::MIN), |(left, right), point| (left.min(point.left as f32), right.max(point.left as f32)));
    let stand_across = at.0.clamp(left, right);
    let Some(stand_line) = surface_line(laid, stand_across) else { return false };
    required_let_go(stand_across, stand_line, at.0, at.1, 0.0).is_some_and(|let_go| let_go <= JUMP_VELOCITY)
}

/// The least let-go, straight up from `(lx, ly)`, whose arc comes down through
/// `(tx, ty)` with his own body able to reach it: the arc must clear the
/// target's height by one step (`STEP_TOL`) plus `buffer` — zero for a
/// chain-end, [`CHAIN_STEP_BUFFER_PX`] for a step that throws again, the two
/// cases the caller knows apart — and by the time it crosses that height it
/// must have carried him the horizontal distance plus that same step. Both
/// halves grow with the let-go, so the answer is the higher of two floors, the
/// second found by bisection on the reach.
fn required_let_go(lx: f32, ly: f32, tx: f32, ty: f32, buffer: f32) -> Option<f32> {
    let dx = (tx - lx).abs() + STEP_TOL;
    let rise = (ly + STEP_TOL + buffer - ty).max(0.0);
    let floor = (2.0 * GRAVITY_RISE * rise).sqrt();
    if own_reach(crossing_time(floor, ly, ty)?) >= dx {
        return Some(floor);
    }
    let (mut lo, mut hi) = (floor, REACH_LIMIT_PX_PER_S);
    if own_reach(crossing_time(hi, ly, ty)?) < dx {
        return None;
    }
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if own_reach(crossing_time(mid, ly, ty)?) >= dx {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(hi)
}

/// When a body let go straight up at `let_go` from height `ly` comes back
/// DOWN through height `ty` — the engine's own rise and fall gravities.
/// `None` when the arc never gets that high.
fn crossing_time(let_go: f32, ly: f32, ty: f32) -> Option<f32> {
    let apex = ly - let_go * let_go / (2.0 * GRAVITY_RISE);
    if apex > ty {
        return None;
    }
    let rising = let_go / GRAVITY_RISE;
    let falling = ((ty - apex) * 2.0 / GRAVITY_FALL).sqrt();
    Some(rising + falling)
}

/// How far his air steering carries a body sideways in `time` — `lion::AIR_ACCEL`
/// up to `lion::AIR_INTENT`, the two numbers the air-intent law runs on, and
/// nothing else. Read from standing still on purpose (2026-12-05, measuring the
/// top branch's crossing at the map's top edge): a body a branch throws arrives
/// nearly still, and a plan that credited him a running start promised a reach
/// the branch it stands on does not give him — ZARIA.02's top branch runs 62 px
/// and he lands at its end. The most he can do with what he has: the plan asks
/// whether the throw makes the crossing POSSIBLE for a body he is steering, not
/// whether he will. It is also the yardstick of the paragraph above: measured
/// with this same function, a step that needs no more than `JUMP_VELOCITY` is
/// one his own jump takes, and the branch is not asked for it.
fn own_reach(time: f32) -> f32 {
    let ramp = AIR_INTENT / AIR_ACCEL;
    if time <= ramp {
        AIR_ACCEL * time * time / 2.0
    } else {
        AIR_ACCEL * ramp * ramp / 2.0 + AIR_INTENT * (time - ramp)
    }
}
