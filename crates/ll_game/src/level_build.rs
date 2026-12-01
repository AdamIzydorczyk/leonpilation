//! The one time a level becomes a world: everything the engine builds from the
//! cooked manifest before the first tick, and the single classification that
//! says who drives each placement (docs/archive/REFACTOR-PLAN.md P1:
//! `level_build`, absorbing the `machine_owns` scatter).

use std::collections::BTreeSet;

use ll_cook::manifest::{Manifest, PlacedObject, Region, StateTimeline};

use crate::assets::{self, LevelAssets};
use crate::creatures::{self, Creature};
use crate::entities::is_surprise_box;
use crate::gadgets::{self, Gadget};
use crate::lion::Water;
use crate::playback::Animator;
use crate::lion::PHYS_DT;
use crate::rows::{self, Tempo};
use crate::mechanics::{Boulder, Supply, Waterfall};
use crate::present;
use crate::terrain::Wall;
use crate::rows::{row_tick, TIME_FEED_SCALE};

/// Who drives a placement — the ONE answer, computed once when the level is
/// built (docs/archive/REFACTOR-PLAN.md P1: this is what replaces the
/// `machine_owns` scatter). The actor pass, the machine pass and the animator
/// pass ask this same table, so a placement can never be driven twice or not at
/// all. (The lake, boulder and crown BODIES are still built from the raw
/// predicates beside them — routing those through the `Lake`/`Boulder`/`Crown`
/// arms is P2's work, and until then the equivalence below is what keeps the
/// two answers the same.) The arms are asked IN THE ORDER THEY ARE DECLARED,
/// and that order is behaviour: a crown is also a gated prop (`KORONA`) and a
/// boulder is a gated `KAMIEN`, so `Crown` and `Boulder` must precede `Machine`
/// or the machine would claim them. The two questions the fold answers are the
/// ones these docs state: Which of the level's machines owns a placement, if
/// any: the lake or one of its boulders. Those answer to `mechanics`, not to
/// the generic object playback. Whether the set-piece machine owns this
/// placement — the one answer to who drives it, asked both when the machines
/// are built and when the plain object animator is kept away from what they
/// drive. The lake, the boulders and the animals have bodies of their own, and
/// so does a crown: leaving it to the machine armed the machine (its `A_IDLE`
/// is gated) and then nothing moved it, so the crown's twist ran on an animator
/// the placement never had.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Owner {
    /// An animal: its `Creature` body drives it.
    Actor,
    /// The lake: `mechanics::Supply` drives it.
    Lake,
    /// A boulder of the cliff head: `mechanics::Boulder` drives it.
    Boulder,
    /// A crown: `Crown` is its owner, but it draws through the
    /// placement's own animator — its `A_TWIST` IS that list's rows.
    Crown,
    /// A set-piece machine: a `Gadget` — the answer `machine_owns`
    /// used to give, now stated once.
    Machine,
    /// Everything else: its baked idle loop, when it has one.
    Plain,
}

pub(crate) fn owner_of(obj: &PlacedObject) -> Owner {
    if creatures::is_actor(obj) {
        Owner::Actor
    } else if Supply::is_water(obj) {
        Owner::Lake
    } else if Boulder::is_boulder(obj) {
        Owner::Boulder
    } else if is_crown(obj) {
        Owner::Crown
    } else if gadgets::is_gadget(obj) {
        Owner::Machine
    } else {
        Owner::Plain
    }
}

pub(crate) fn ownership(objects: &[PlacedObject]) -> Vec<Owner> {
    objects.iter().map(owner_of).collect()
}

/// The animals, read off the placements at load — the one pass both
/// the window and the `--shot` view build through, and it answers
/// from the same table as everything else here.
pub(crate) fn actors(level: &assets::LevelAssets, owners: &[Owner]) -> Vec<Creature> {
    level
        .manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(i, _)| owners[*i] == Owner::Actor)
        .filter_map(|(i, o)| {
            let anim_i = o.anims.iter().position(|a| a.state == "A_RUN").unwrap_or(0);
            let frame = present::sheet_frame(level, &o.anims[anim_i].sheet, creatures::rest_frame(o))?;
            Creature::from_placed(i, o, (frame.w as i32, frame.h as i32))
        })
        .collect()
}


/// The level's set-piece machines, read off its placements: everything
/// whose REST state waits behind a gate (`gadgets::is_gadget`) and
/// that no other body of this engine already owns — the lake and the
/// boulders answer to `mechanics`, an animal's gated death row
/// belongs to its own `Creature` body (see `is_gadget` for why that
/// one is not a machine), and a crown is driven by `Crown` below.
pub(crate) fn level_gadgets(objects: &[PlacedObject], owners: &[Owner]) -> Vec<Gadget> {
    objects
        .iter()
        .enumerate()
        .filter(|(i, _)| owners[*i] == Owner::Machine)
        .filter_map(|(i, o)| Gadget::from_placed(i, o))
        .collect()
}

/// The level's crown placements (`KORONA`). A crown's `A_IDLE` really
/// IS gated — `K_NEVER`, held until the engine says — so the data
/// alone reads it as a wound machine, and the machine is exactly what
/// kept it from moving: it draws the rest frame and waits for a
/// contact its families have no handler for, while `Crown` below ran
/// the twist on the placement's own animator. One owner per placement:
/// the crown's is `Crown`, which is what its record describes —
/// `A_IDLE`'s only transition is `A_TWIST` raised by `K_GEN1`.
pub(crate) fn is_crown(obj: &PlacedObject) -> bool {
    obj.kind.eq_ignore_ascii_case("KORONA")
}

/// The walls this level's physics asks of every mover: the records of the
/// file its own `blokady=` entry names (`zar.blk` for ZARIA.01 — the
/// world's two faces, one wall inside the third waterfall's column from
/// y=341 to 459, and three at the cliff top behind the boulders). What
/// each covers is the record's own arithmetic: `x`, its top `y`, and how
/// far down it runs. The engine has no walls of its own; a level that
/// names no file has none.
pub(crate) fn level_walls(level: &LevelAssets) -> Vec<Wall> {
    level
        .manifest
        .walls
        .iter()
        .map(|b| {
            let (x, top, bottom) = ll_format::blk::face(&ll_format::blk::Blockade {
                x: b.x,
                y: b.y,
                len: b.len,
            });
            Wall { x: x as f32, top: top as f32, bottom: bottom as f32 }
        })
        .collect()
}

/// The authored crown lines of every PALMA placement. Split out so
/// the selection rule is testable without loaded assets.
pub(crate) fn palm_crowns(
    objects: &[PlacedObject],
) -> Vec<Vec<ll_cook::manifest::PointI32>> {
    objects
        .iter()
        .filter(|o| o.kind.eq_ignore_ascii_case("PALMA") && o.collision.len() >= 2)
        .map(|o| o.collision.clone())
        .collect()
}

/// Palms are platforms in the original — literally: each placement
/// carries an authored `1 x,y;x,y` collision line (the crown surface),
/// resolved to world coordinates by the cook. Every PALMA here has
/// one, so its crown is exactly what the lion stands on — plain
/// one-way surfaces, jumped onto like every other terrace here. The
/// authored crowns chain the pond (549 rock → 475 → 380 → 320):
/// all of them hold the lion; the jump is tuned to clear those
/// authored 95 px rises (see `lion` module docs).
pub(crate) fn palm_platforms(level: &LevelAssets) -> Vec<Vec<ll_cook::manifest::PointI32>> {
    palm_crowns(&level.manifest.objects)
}

/// The animator a placement draws itself with while nothing else owns it
/// — an animal, a machine or a piece of the level's machinery has its own
/// state machine (the `Owner` arms: `Actor`, `Machine`, `Lake`, `Boulder`).
/// Its first state is its rest state and its row list is its picture.
///
/// ONE EXCEPTION, and it is a shared clock. A question-mark box TURNS:
/// its `A_IDLE` is 31 rows of 200 at the row clock — row for row what
/// the level's crown writes for the turn it makes once the lion reaches
/// it (`A_TWIST`, `Crown`) — and a crown's turn is run at the state-feed
/// clock (`crown_twist_seconds`, `creatures::anim_seconds`) while a prop's
/// rest loop plays the milliseconds exactly as written. Read that way the
/// box turned four times slower than the crown whose picture it is (the
/// user, 2026-11-30: "increasing rotation of question mark suprise box,
/// to pace like activated checkpoint crown"). One turn clock for both: the
/// box cycles its own rows in exactly the seconds the crown's twist comes
/// to, and neither number is invented — both are sums of the rows the
/// level wrote.
pub(crate) fn object_animator(obj: &PlacedObject, owner: Owner) -> Option<Animator> {
    if !matches!(owner, Owner::Crown | Owner::Plain) {
        return None; // their own state machines drive them (`Owner`)
    }
    let anim = obj.anims.first()?;
    if anim.timeline.is_empty() {
        return None;
    }
    let tl = StateTimeline {
        state: anim.state.clone(),
        sheet: anim.sheet.clone(),
        timeline: anim.timeline.iter().map(|(f, d, _)| (*f, *d)).collect(),
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
        transitions: Vec::new(),
        atc: Vec::new(),
        sound: anim.sound.clone(),
        time: anim.time,
        pull: Vec::new(),
    };
    let tempo = if is_surprise_box(obj) {
        Tempo::Cycle(creatures::anim_seconds(anim))
    } else {
        Tempo::LegacyLoop
    };
    let mut a = Animator::new();
    a.set_timeline(&tl, tempo);
    Some(a)
}

/// The level's waterfalls, gathered the way the level placed them: every
/// `ZWODOSPD,…,wodospad.grp` header's members are one authored set — the
/// column, the flow over its head, the splash at its foot — and their
/// column is where that set's art is drawn, so the boulder that lies
/// across it is the one that closes it. `init` builds the level's falls
/// with this; the test asks the same question of the same manifest.
pub(crate) fn level_falls(manifest: &Manifest) -> Vec<Waterfall> {
    let placed = &manifest.objects;
    let heads: BTreeSet<(i32, i32)> = placed
        .iter()
        .filter(|o| Waterfall::is_member(o))
        .filter_map(|o| o.group.map(|g| (g.x, g.y)))
        .collect();
    heads
        .iter()
        .filter_map(|(hx, hy)| {
            let members: Vec<usize> = placed
                .iter()
                .enumerate()
                .filter(|(_, o)| o.group.is_some_and(|g| (g.x, g.y) == (*hx, *hy)))
                .map(|(i, _)| i)
                .collect();
            Waterfall::from_members(&members, placed, |i| {
                let o = placed.get(i)?;
                let anim = o.anims.first()?;
                let sheet = manifest.sheets.iter().find(|s| s.name == anim.sheet)?;
                // The same clamp `sheet_frame` applies: a frame index past
                // the end of the sheet draws its last frame.
                let f = sheet
                    .frames
                    .get(anim.frame as usize)
                    .or_else(|| sheet.frames.last())?;                Some((
                    o.pos.x as f32 - f.source_anchor.x as f32,
                    o.pos.y as f32 - f.source_anchor.y as f32,
                    f.w as f32,
                    f.h as f32,
                ))
            })
        })
        .collect()
}

pub(crate) fn level_water(anims: &[StateTimeline], regions: &[Region]) -> Option<Water> {
    let region = regions.iter().find(|r| r.kind == "DRECT")?;
    let dive = find_timeline(anims, "A_WPAD", "wet")?;
    let out = find_timeline(anims, "A_WYJSCIE", "dry")?;
    let ticks = |tl: &StateTimeline| {
        tl.timeline.iter().map(|(_, d)| row_tick(*d, TIME_FEED_SCALE)).sum()
    };
    let mut w = Water::from_rect(region.rect, ticks(dive), ticks(out));
    // The exit state's commands, read as written. `pos` is absolute — the
    // same world coordinates the placements and ground lines use — and
    // `ldir` is the way out's own turn: `A_WYJSCIE` always leaves him
    // facing left, while `A_WPAD`, which writes no direction, keeps the
    // direction of the fall.
    for cmd in &out.commands {
        if let Some(rest) = cmd.strip_prefix("pos ")
            && let Some((x, y)) = rest.split_once(',')
            && let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>())
        {
            w.exit_pos = Some((x, y));
        } else if cmd == "ldir" {
            w.exit_left = true;
        }
    }
    Some(w)
}

pub(crate) fn world_size(level: &LevelAssets) -> (f32, f32) {
    (
        level.manifest.level.world_size.w as f32,
        level.manifest.level.world_size.h as f32,
    )
}

/// The line a body has to fall past to be out of this level. The level's
/// own number, cooked from its own descriptor: ZARIA.01's `main_back=2` is
/// `plan1.pcm` at 2 240×700, and the line is 500 px below that picture —
/// y = 1 200, the value the reference's per-level census prints for it.
/// The engine adds nothing of its own here and, unlike the picture's
/// bottom edge, does not answer a body that is merely out of sight.
pub(crate) fn death_line(level: &LevelAssets) -> f32 {
    level.manifest.level.death_line as f32
}

pub(crate) fn find_timeline<'a>(
    anims: &'a [StateTimeline],
    state: &str,
    sheet: &str,
) -> Option<&'a StateTimeline> {
    anims
        .iter()
        .find(|a| a.state == state)
        .or_else(|| anims.iter().find(|a| a.sheet == sheet))
}

/// The pace a climb may go at, read off the art that draws it: the pull
/// one cycle of the pose shows, over the clock those very rows run at.
///
/// A climbing hand keeps its grip while the body rises to it, so what a
/// row's successor climbs is exactly how much LOWER the gripping hand sits
/// above his feet in that successor: the top of a frame's art IS that hand
/// (`ll_cook` crops a frame to its ink and stands it on his feet), and the
/// drops around the whole cycle are that cycle's climb. Divide it by the
/// cycle's own seconds — the record's row-ms at the ÷4 state-feed clock,
/// the clock `Action::Climb` plays those rows at — and the picture pulls
/// itself up at the pace it draws. Nothing is invented: the reported
/// trouble was a body rising at 150 px/s on art that draws a third of
/// that, which reads as a lion climbing past his own hands (the user,
/// 2026-11-30: "animation of clawling is to slow").
///
/// The answer is also required to be a pace a player can steer — inside
/// the band of this level's other ways up (`manifest.gameplay`'s
/// climb pace) —
/// because art that measures outside it is art this engine should not
/// build a climb out of. `None` sends the climb to the record's own
/// climbing pace (`lion::CLIMB_PACE_FALLBACK_PX_PER_S`), as a bundle
/// with no climb art does.
/// The two look gestures as the game loads them. The rows are the
/// record's, in order, untouched — EXCEPT the crouch, whose list is a
/// there-and-back (squat to its deepest row, then the way up again):
/// the authored state writes `WAIT !K_DOWN` on that deepest row, which
/// says what a held Down MEANS — stay at the bottom of the squat
/// while the key is held — and the way-up rows belong to letting go,
/// which in this engine leaves for Idle. So `wait_at = Some(f)` cuts
/// the list at the first row drawing art frame `f` and ENDS it there:
/// the held state's last frame is the crouch itself. Look-up passes
/// `None` — its rows already end on the glance.
pub(crate) fn look_timeline(
    anims: &[StateTimeline],
    state: &str,
    art: &str,
    wait_at: Option<usize>,
) -> Option<StateTimeline> {
    let mut tl = find_timeline(anims, state, art).cloned()?;
    if let Some(frame) = wait_at
        && let Some(end) = tl.timeline.iter().position(|(f, _)| *f == frame)
    {
        tl.timeline.truncate(end + 1);
    }
    Some(tl)
}

/// The length of the throw in physics ticks, and the tick its LAST row
/// begins at. The .MOV rows are milliseconds at four times the state's
/// own clock (the same reading every other state here uses), and the
/// window plays the row list evenly across the ticks the lion's state
/// lasts — so the release tick is asked of the very animator the draw
/// path uses, and the physics and the picture cannot drift apart: the
/// fruit is let go at the first tick that draws the last frame, and not
/// one tick before it.
pub(crate) fn throw_state_ticks(tl: &StateTimeline) -> (i64, i64) {
    let feed_rows = |d: u32| rows::row_tick(d, rows::TIME_FEED_SCALE);
    let rows: i64 = tl.timeline.iter().map(|(_, d)| feed_rows(*d)).sum();
    let last = match tl.timeline.len() {
        0..=1 => return (rows, 0),
        n => n - 1,
    };
    if rows <= 0 {
        return (0, 0);
    }
    let mut a = Animator::new();
    a.set_timeline(tl, Tempo::Cycle(rows as f32 * PHYS_DT));
    let release = (1..=rows)
        .find(|_| a.advance_entry(PHYS_DT) == last)
        .unwrap_or(rows);
    (rows, release)
}

/// Splits things the level PLACED at a position into what stands and what
/// its own water hides while the supply runs. `Supply::lives_in_the_water`
/// is the one predicate for that — the level's region, or the column of
/// one of its falls — and it is the same question for a creature the level
/// set on a rock under a fall and for a balloon hanging in the middle of
/// its lake. The hidden placements go to `hidden`, which is how the object
/// pipeline stops drawing them; `src_index` says which placement each one
/// is.
pub(crate) fn split_in_the_water<T>(
    placed: Vec<T>,
    src_index: impl Fn(&T) -> usize,
    objects: &[PlacedObject],
    water: &Supply,
    falls: &[Waterfall],
    hidden: &mut Vec<usize>,
) -> (Vec<T>, Vec<T>) {
    let (mut dry, mut wet) = (Vec::new(), Vec::new());
    for p in placed {
        let i = src_index(&p);
        let in_water = objects
            .get(i)
            .is_some_and(|o| water.lives_in_the_water(&o.pos, falls));
        if in_water {
            hidden.push(i);
            wet.push(p);
        } else {
            dry.push(p);
        }
    }
    (dry, wet)
}
