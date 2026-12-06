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
use crate::lion::PHYS_DT;
use crate::lion::Water;
use crate::mechanics::{Boulder, Supply, Waterfall};
use crate::playback::Animator;
use crate::playback::find_timeline;
use crate::present;
use crate::rows::{self, Tempo};
use crate::rows::{TIME_FEED_SCALE, row_tick};
use crate::terrain::Wall;
use crate::tunables::Tunables;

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
pub(crate) fn actors(level: &assets::LevelAssets, owners: &[Owner], t: Tunables) -> Vec<Creature> {
    level
        .manifest
        .objects
        .iter()
        .enumerate()
        .filter(|(i, _)| owners[*i] == Owner::Actor)
        .filter_map(|(i, o)| {
            let anim_i = o.anims.iter().position(|a| a.state == "A_RUN").unwrap_or(0);
            let frame = present::sheet_frame(level, &o.anims[anim_i].sheet, creatures::rest_frame(o))?;
            Creature::from_placed(i, o, (frame.width as i32, frame.height as i32), t)
        })
        .collect()
}

/// The level's set-piece machines, read off its placements: everything
/// whose REST state waits behind a gate (`gadgets::is_gadget`) and
/// that no other body of this engine already owns — the lake and the
/// boulders answer to `mechanics`, an animal's gated death row
/// belongs to its own `Creature` body (see `is_gadget` for why that
/// one is not a machine), and a crown is driven by `Crown` below.
pub(crate) fn level_gadgets(objects: &[PlacedObject], owners: &[Owner], t: Tunables) -> Vec<Gadget> {
    objects
        .iter()
        .enumerate()
        .filter(|(i, _)| owners[*i] == Owner::Machine)
        .filter_map(|(i, o)| Gadget::from_placed(i, o, t))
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
/// each covers is the record's own arithmetic: its face, its top line and
/// how far down it runs (the record's three columns are `x,y,len`; the
/// parsed record carries the words). The engine has no walls of its own; a level that
/// names no file has none.
pub(crate) fn level_walls(level: &LevelAssets) -> Vec<Wall> {
    level
        .manifest
        .walls
        .iter()
        .map(|b| {
            let (x, top, bottom) =
                ll_format::blk::face(&ll_format::blk::Blockade { face: b.left, top: b.top, length: b.length });
            Wall { face: x as f32, top: top as f32, bottom: bottom as f32 }
        })
        .collect()
}

/// The authored crown lines of every PALMA placement. Split out so
/// the selection rule is testable without loaded assets.
pub(crate) fn palm_crowns(objects: &[PlacedObject]) -> Vec<Vec<ll_cook::manifest::PointI32>> {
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

/// The ground line of every `BRANCH` placement — ZARIA.02's bare branch at
/// (1532,279), the one the parrots' hill ends on. The user asked for it to
/// be solid (2026-12-05: "near parrots is branch without leafs it should be
/// solid and after while of touching it should fall down with animation
/// branch_branch.png"), and its record is the level's own word for both
/// halves: `anipl2.des` writes the placement `BRANCH,dummy,branch.mov,
/// 1532,279` with the collision `1 0,-10;80,-10;`, which the cook resolves
/// to `(1532,269)-(1612,269)` — 80 px of branch continuing the hill line
/// `(1412,318)…(1538,268)` east. `PALMA` crowns are this engine's precedent
/// for a prop whose authored line is ground from the load; `gadgets::
/// tend_branch` takes that ground away while the branch is breaking and puts
/// it back when its own regrowth reaches its rest state.
///
/// The line, not a measured picture: measured off `branch_branch.png` the
/// settled `A_WAIT` frame draws its top edge at y≈265 along x 1531..1592 —
/// under 4 px from the record's 269, one picture and one record naming one
/// place. Where they disagree the picture rules (`crate::plant_art`).
pub(crate) fn branch_ground(level: &LevelAssets) -> Vec<Vec<ll_cook::manifest::PointI32>> {
    branch_lines(&level.manifest.objects)
}

/// The selection rule, split out so it is testable without loaded assets —
/// the same shape as [`palm_crowns`].
pub(crate) fn branch_lines(objects: &[PlacedObject]) -> Vec<Vec<ll_cook::manifest::PointI32>> {
    objects
        .iter()
        .filter(|o| gadgets::is_branch(&o.kind) && o.collision.len() >= 2)
        .map(|o| o.collision.clone())
        .collect()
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
pub(crate) fn object_animator(obj: &PlacedObject, owner: Owner, fallback: f32) -> Option<Animator> {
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
    let tempo =
        if is_surprise_box(obj) { Tempo::Cycle(creatures::anim_seconds(anim, fallback)) } else { Tempo::LegacyLoop };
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
    let heads: BTreeSet<(i32, i32)> =
        placed.iter().filter(|o| Waterfall::is_member(o)).filter_map(|o| o.group.map(|g| (g.left, g.top))).collect();
    heads
        .iter()
        .filter_map(|(hx, hy)| {
            let members: Vec<usize> = placed
                .iter()
                .enumerate()
                .filter(|(_, o)| o.group.is_some_and(|g| (g.left, g.top) == (*hx, *hy)))
                .map(|(i, _)| i)
                .collect();
            Waterfall::from_members(&members, placed, |i| {
                let o = placed.get(i)?;
                let anim = o.anims.first()?;
                let sheet = manifest.sheets.iter().find(|s| s.name == anim.sheet)?;
                // The same clamp `sheet_frame` applies: a frame index past
                // the end of the sheet draws its last frame.
                let f = sheet.frames.get(anim.frame as usize).or_else(|| sheet.frames.last())?;
                Some((
                    o.pos.left as f32 - f.source_anchor.left as f32,
                    o.pos.top as f32 - f.source_anchor.top as f32,
                    f.width as f32,
                    f.height as f32,
                ))
            })
        })
        .collect()
}

pub(crate) fn level_water(anims: &[StateTimeline], regions: &[Region]) -> Option<Water> {
    let region = regions.iter().find(|r| r.kind == "DRECT")?;
    let dive = find_timeline(anims, "A_WPAD", "wet")?;
    let out = find_timeline(anims, "A_WYJSCIE", "dry")?;
    let ticks = |tl: &StateTimeline| tl.timeline.iter().map(|(_, d)| row_tick(*d, TIME_FEED_SCALE)).sum();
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
    (level.manifest.level.world_size.width as f32, level.manifest.level.world_size.height as f32)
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
    let release = (1..=rows).find(|_| a.advance_entry(PHYS_DT) == last).unwrap_or(rows);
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
        let in_water = objects.get(i).is_some_and(|o| water.lives_in_the_water(&o.pos, falls));
        if in_water {
            hidden.push(i);
            wet.push(p);
        } else {
            dry.push(p);
        }
    }
    (dry, wet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tunables::Tunables;

    use crate::entities::{Crown, level_crowns};
    use crate::thrown::ThrowRecord;
    use ll_cook::manifest::Manifest;
    use std::path::Path;
    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// The level writes ammunition: both its birds end their own records
    /// with `POCISK,jajo.ani,jajo.mov,0,0`, and the cook keeps such a
    /// line AT the animal that wrote it, with `attached_to` naming that
    /// animal. The class is the fruit's — same three states, same `F
    /// 1200,-300` flight word — but the art and the script are the
    /// egg's own, and the free-placed fruit the trees hang stays what
    /// the lion's throw reads.
    #[test]
    fn the_level_s_birds_carry_their_own_eggs() {
        let m = zaria();
        for kind in ["SEP", "SEP2"] {
            let bird = m.objects.iter().find(|o| o.kind == kind).unwrap_or_else(|| panic!("ZARIA.01 places a {kind}"));
            let egg = ThrowRecord::carried_by(&m.objects, "POCISK", bird.pos, &Tunables::default())
                .unwrap_or_else(|| panic!("{kind}'s own record carries a POCISK line"));
            let obj = &m.objects[egg.src_index];
            assert_eq!(obj.attached_to, Some(bird.pos), "it belongs to that bird");
            assert_eq!((obj.pos.left, obj.pos.top), (bird.pos.left, bird.pos.top), "…and stands with it");
            assert!(
                obj.anims.iter().any(|a| a.sheet == "pocisk_jajo"),
                "drawn from the egg art its own line names, not the coconut's"
            );
            assert_eq!(egg.launch, (1200.0, -300.0), "the flight word of the class");
            assert!(egg.smoke_seconds > 0.0, "and its own smoke: this JAJO.MOV writes it");
        }
        let fruit = ThrowRecord::find(&m.objects, "POCISK", &Tunables::default()).expect("the trees hang fruit");
        assert!(
            m.objects[fruit.src_index].anims.iter().any(|a| a.sheet == "pocisk_kokos"),
            "the lion's throw still reads the free-placed record"
        );
        assert_eq!(
            m.objects.iter().filter(|o| o.attached_to.is_some() && o.kind == "POCISK").count(),
            2,
            "and only the two ammunition lines of the animals' records were re-parented"
        );
    }
    /// …and no machine may run the crown. Its rest state really IS
    /// gated, so the data reads it as a wound set piece — but the
    /// machine draws the rest frame and waits, so the twist `entities::Crown`
    /// had started on the placement's own animator was never drawn:
    /// the crown marked its spot, said so in the log, and stood there
    /// still for the whole six seconds. One owner per placement, and
    /// its own record says the crown's is the body that raises
    /// `A_TWIST` on `K_GEN1`.
    #[test]
    fn the_crown_belongs_to_its_own_body_and_never_to_the_machine() {
        let m = zaria();
        let crown = &level_crowns(&m.objects)[0];
        let obj = &m.objects[crown.src_index];
        assert_eq!(
            obj.anims[crown.showing(obj)].gate.as_deref(),
            Some("K_NEVER"),
            "its standing state IS gated — that is why the machine claimed it"
        );
        assert!(
            level_gadgets(&m.objects, &ownership(&m.objects), Tunables::default())
                .iter()
                .all(|g| g.src_index != crown.src_index),
            "and the machine does not have it"
        );

        // And nothing takes the crown back: the turning state is the
        // last state this placement has.
        let reached = Crown { turned: true, ..crown.clone() };
        assert_eq!(obj.anims[reached.showing(obj)].state, "A_TWIST", "reached, it is turning — and stays turning");
    }
    /// What drives a placement is decided by its record. The level's
    /// last vulture is the case that shows the difference: `SEP2`
    /// gates ONE row — its `A_DEAD`, behind `K_NEVER`, the death that
    /// holds — and the earlier reading, "any gated state makes a
    /// machine", claimed it for the set-piece machine. The draw path
    /// then asked the machine for a frame instead of the animal: the
    /// vulture stood on one still picture all through its own fight
    /// while its body went on hitting the lion. A machine is a
    /// placement whose REST state is gated, which is every real
    /// machine of this level and none of its animals.
    #[test]
    fn the_level_s_last_animal_is_never_run_as_a_machine() {
        let m = zaria();
        let machines = level_gadgets(&m.objects, &ownership(&m.objects), Tunables::default());
        let armed = |kind: &str| {
            m.objects.iter().enumerate().any(|(i, o)| o.kind == kind && machines.iter().any(|g| g.src_index == i))
        };
        for kind in ["PALMA", "KATAPULT", "DRABINKA", "LINA", "POCISK"] {
            assert!(armed(kind), "{kind} rests behind a gate: a machine");
        }
        for kind in ["SEP", "SEP2", "NOSOROG", "RYBA", "PAJAK", "LICHA"] {
            assert!(!armed(kind), "{kind} answers through its own animal body");
        }
        let sep2 = m.objects.iter().find(|o| o.kind == "SEP2").expect("the level's last animal");
        assert!(creatures::is_actor(sep2), "and it is an animal the level placed");
        assert_eq!(
            sep2.anims.iter().find(|a| a.state == "A_ATAK").map(|a| a.timeline.len()),
            Some(12),
            "whose attack art exists and must be the thing drawn"
        );
    }
    fn palm_at(x: i32, crown: [(i32, i32); 2]) -> ll_cook::manifest::PlacedObject {
        let pt = |p: (i32, i32)| ll_cook::manifest::PointI32 { left: p.0, top: p.1 };
        ll_cook::manifest::PlacedObject {
            kind: "PALMA".into(),
            pos: ll_cook::manifest::PointI32 { left: x, top: 0 },
            raw: false,
            collision: crown.map(pt).to_vec(),
            anims: Vec::new(),
            bounds: None,
            scope: Vec::new(),
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: None,
            group: None,
            attached_to: None,
            plane: None,
            params: vec![],
        }
    }
    #[test]
    fn the_branch_by_the_parrots_lays_its_own_record_line() {
        // The `ANIPL2` dummy the level writes as `BRANCH,dummy,branch.mov,
        // 1532,279` with the collision `1 0,-10;80,-10;` — the cook
        // resolves that to the world line below, and it is the ground the
        // user asked for ("near parrots is branch without leafs it should
        // be solid", 2026-12-05). `gadgets::tend_branch` owns the other
        // half of that record: the break, and the regrowth that lays it back.
        let mut branch = palm_at(1_532, [(1_532, 269), (1_612, 269)]);
        branch.kind = "BRANCH".into();
        assert_eq!(
            branch_lines(std::slice::from_ref(&branch)),
            vec![vec![
                ll_cook::manifest::PointI32 { left: 1_532, top: 269 },
                ll_cook::manifest::PointI32 { left: 1_612, top: 269 },
            ]],
            "the line the record wrote, at the place the cook resolved it to"
        );
        // The family is named, not the shape: a palm's crown has its own
        // path, and a branch with no authored line lays nothing.
        assert!(branch_lines(std::slice::from_ref(&palm_at(1_532, [(1_532, 269), (1_612, 269)]))).is_empty());
        let mut bare = branch;
        bare.collision = Vec::new();
        assert!(branch_lines(std::slice::from_ref(&bare)).is_empty(), "no line, no ground");
    }

    #[test]
    fn every_authored_palm_crown_is_ground() {
        // All THREE ZARIA.01 palms carry authored crown lines, and
        // all three hold the lion — the crowns ARE the pond route
        // (549 rock -> 475 -> 380 -> 320).
        let objects = [
            palm_at(820, [(838, 475), (900, 475)]),
            palm_at(965, [(885, 380), (947, 380)]),
            palm_at(1010, [(930, 320), (992, 320)]),
        ];
        let crowns = palm_crowns(&objects);
        assert_eq!(crowns.len(), 3, "every authored crown becomes terrain");
        assert_eq!(
            crowns[1],
            vec![
                ll_cook::manifest::PointI32 { left: 885, top: 380 },
                ll_cook::manifest::PointI32 { left: 947, top: 380 },
            ]
        );
        // A palm without an authored line contributes no platform.
        let mut bare = palm_at(700, [(1, 2), (3, 4)]);
        bare.collision = Vec::new();
        assert!(palm_crowns(std::slice::from_ref(&bare)).is_empty(), "no crown line, no platform");
    }
}
