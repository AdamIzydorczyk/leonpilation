//! The balloon ride as ONE named part: the model — the chain the
//! lion's own records author (`load_balloon_ride` reads it whole at
//! load or not at all), the phases it becomes at runtime (`Ride`, one
//! per state of the chain), the arena its own bird writes, and the
//! numbers the ride is measured to — and the machinery that runs the
//! phases (`step_ride` and its walk/board/fly/wait/land/mooring
//! parts). `Lion` owns every field they touch; this module is the
//! ride seen whole, in the one order its chain states. `lion.rs`
//! re-exports the model names, so the public path stays `lion::` and
//! no caller or citation moved by the split (the same convention as
//! `menu/` and `world/`; docs/architecture.md §Inside ll_game).
use super::{Action, BODY_HALF, BODY_TOP, Bored, Facing, Lion, PHYS_DT, StepInput, asked_to_go, keys_verb};
use crate::items::ItemKind;
use crate::playback::Animator;
use crate::rows::{self, Tempo};
use crate::terrain::Terrain;
use ll_cook::manifest::StateTimeline;

/// The balloon ride a level's lion states author between them, read
/// whole at load or not at all — RAN.01 writes it end to end and the
/// engine runs it as written, inventing no gait and no step of its
/// own (the RAN.01 census answer 5, 2026-12-06). Every number the
/// ride runs by — the walk's `G=400,0`, the flight's `T=90,90
/// G=0,0`, each steer's `F=1000` thrust and per-axis cap, the
/// landing's `G=0,200` — is already carried on these timelines, in
/// `StateTimeline::physics`; the ride reads it from there.
#[derive(Clone, Debug)]
pub struct BalloonRide {
    /// The ground pose that answers the meet signal — and the pose
    /// the ride ends back at, the chain closing on the state that
    /// opened it.
    pub stand: StateTimeline,
    /// `[A_MA_KORONE]`: he wears the crown that was turned, and the
    /// balloon chain opens from inside it.
    pub wear: StateTimeline,
    /// The walks to his balloon, left and right: the wear state
    /// answers `K_GEN1` with one and `K_GEN2` with the other, and
    /// the records name them `_L` and `_R` (`A_GO_TO_BALON_L/_R`) —
    /// the engine asks the side of the balloon his own record placed
    /// and raises the matching word, and the names agree with the
    /// pairing.
    pub walk_left: StateTimeline,
    pub walk_right: StateTimeline,
    /// The boarding states between a walk and the flight, in the
    /// order the hand-offs write: `A_GO_TO_BALON_L(1)=K_GEN3 →
    /// A_GO_BALON1 → A_GO_BALON(1)=AC_BREAK_NEXT →` the flight. The
    /// two walks may reach it by different lengths (the `_L` walk
    /// plays one more arrival row than the `_R` one) but both must
    /// arrive at the SAME flight state, or the read refuses the chain.
    pub board_from_left: Vec<StateTimeline>,
    pub board_from_right: Vec<StateTimeline>,
    /// `[A_FLY_WUL]` — the ride: `G=0,0`, `T=90,90`, steered by the
    /// four control keys, left by the landing word alone.
    pub fly: StateTimeline,
    pub steer_up: StateTimeline,
    pub steer_down: StateTimeline,
    pub steer_left: StateTimeline,
    pub steer_right: StateTimeline,
    /// `[A_START_LAD1]`: the descent the landing word (`K_GEN2` —
    /// what a popped balloon's own `A_DEAD` raises from its row 6)
    /// asks for, `G=0,200`; and `[A_LADOW]`, whose rows end
    /// `unlock,ldir`, set him down and hand him back to the stand.
    pub land: StateTimeline,
    pub set_down: StateTimeline,
    /// THE PLACE THIS LEVEL MOORS THE BALLOON HIS CHAIN WALKS TO: the
    /// anchor point of its `lions_own` placement (RAN.01: `BAL_RAN` at
    /// (14 520,210)). `load_balloon_ride` reads the chain out of his states
    /// and sees no objects, so it leaves this none; the load that has both
    /// records in hand fills it (`world::level_records`), and his chain takes
    /// the line at the boarding's first row and at its last, where the arena
    /// has nothing to say: the arena is stated only while the level's bird
    /// holds his stage, and the walk back to his balloon is after that stage
    /// (the forty-third word, 2026-12-09). None for a level that moors no
    /// balloon of its own — there the boarding ends at the picture's foot as
    /// it always did.
    pub moor: Option<(f32, f32)>,
    /// THE WAIT THE FLIGHT WRITES FOR A PILOT WHO ANSWERS NOTHING: the
    /// chain his `A_FLY_WUL(1)=AC_TIME` edge opens (RAN.01: `[A_BORING]`
    /// and the two waits behind it, `docs/roadmap/v0.3-0.9.md` Pass XXIX).
    /// Read with the chain, by edges, or not at all — a flight that writes
    /// no such edge rides exactly as it did before this was read.
    pub bored: Option<BoredWait>,
}

/// The idle wait a ride's OWN flight state writes for a pilot who asks
/// nothing of the controls, read by edges exactly as the ride's chain is.
/// The entry is the state the flight's `AC_TIME` edge names; that entry
/// names two branches (`K_GEN1` and `K_GEN2`) and the record states no
/// raiser for those two words — which one runs is the engine's to raise,
/// and `Lion::step_bored_wait` says what it raises and why. Each branch
/// is the list of states its wait walks, in order: the hand-offs are the
/// edges as written (`AC_BREAK_NEXT`, or — RAN.01's `A_BOR_HUS` is the
/// one state that writes its continuation on no other word — the edge
/// only `|K_ANY` names), and every branch leads back to the flight.
/// Both of RAN.01's waits are carried in his bundle and were run by
/// nothing until the word of 2026-12-11: "uj06 animation should show up
/// when lion is not pressing keys for a while".
#[derive(Clone, Debug)]
pub struct BoredWait {
    /// `[A_BORING]`: one 300 ms row, and the two branch words it writes.
    pub entry: StateTimeline,
    /// The branches in the order the entry writes their words: RAN.01's
    /// `K_GEN1` answer is `[A_BORING1 → A_BOR_1 → A_BOR_HUS → A_BOR_END]`
    /// on `uj07`, and its `K_GEN2` answer is one long `[A_BORING2]` on
    /// `uj06` — the animation the word named.
    pub branches: [Vec<StateTimeline>; 2],
}

/// THE MOUNT A LEVEL PLACES, AND THE ARRIVAL ITS OWN ZONE ASKS: read
/// whole at load or not at all, like the balloon's chain. ENA.03 is
/// the level that writes it (the v0.4 order, C4): `KONIK` at
/// (4 996,450) — its one machine with no gate word, no `physics=`,
/// no `damage=`/`energy=` (manifest.ron:30363-30450) — and the
/// `ZONE` at (5 044,444,5 056,456) placed just east of it, which
/// the level's census reads as asking ARRIVAL WITH THE REINS AND THE
/// MOUNT: the reins the lion carries (`ItemKind::Reins`, C3) at the
/// place the level marks, next to the animal it puts there. Unlike
/// the balloon's chain, this chain is the MOUNT's machine, not his
/// own states: the ride's picture is the mount's `A_RUN` rows, run
/// for the whole ride (`gadgets::tick_gadgets` keeps them running),
/// and the body rides the gait the level already authored — the
/// water that IS the level. The second `ZONE` in that file,
/// (5 170,0,5 300,1000), stands AT the wall the level builds its
/// corridor behind; no mount is within its reach, so it is not an
/// arrival ask and this load names it nowhere. Its meaning stays
/// with the corridor's wall. The FURTHER mark of the ride is not a
/// region at all: it is the nearer thing the level itself stands east
/// of the mount, [`MountRide::arrival`].
#[derive(Clone, Debug)]
pub struct MountRide {
    /// The mount's placement — the index its machine was built from
    /// (`gadgets::Gadget::src_index`), the picture the ride draws
    /// from its live `A_RUN` rows.
    pub object: usize,
    /// The arrival the level authored, as (left, top, right, bottom).
    pub zone: (f32, f32, f32, f32),
    /// THE RIDE'S FAR MARK: the nearer end the level itself places east
    /// of the mark — the first question box its own `SURPRISE`
    /// placements stand there (`entities::is_surprise_box`). ENA.03
    /// places six boxes and exactly one of them is east of its mount:
    /// (6 515,160), on the chain in the corridor (measured at the
    /// bundle, 2026-12-13). The ride ends THERE, at that column, and
    /// the level's ending runs — the owner's word of 2026-12-13 that
    /// after the reins the pair swims right briefly and the ending
    /// movie starts, read against the recording he named
    /// (`OvbbJTmp79I`, 26:02–26:20: mounted east along the corridor,
    /// the cut landing at that box). `None` when the level places no
    /// such thing east of the mark, and then the ride runs to the
    /// world's own face as the C6 reading shipped it.
    pub arrival: Option<f32>,
}

/// THE MOUNT'S RIDE RUNS EAST AT THIS ENGINE'S PACE, in px/s. CITED,
/// NOT DROPPED: the mount's record writes no speed — `KONIK` carries
/// no `physics=` pair on the placement or in any state (measured at
/// the record, 2026-12-12), and its `A_RUN` rows' 500 ms is an art
/// clock, not a pace of travel; what its machine says about motion
/// is only which picture runs. The v0.4 order (C4) is explicit that
/// the drive comes from the Tunables the code owns with the absence
/// named — the `RIDE_VERTICAL_BOOST_PX` grammar. His word of
/// 2026-12-13 set the pace: *"after use reins lion should sit on
/// seahorse … and slowly swim … to the edge of map"* — asked which
/// number "slowly" is, he chose 120 px/s (2026-12-13): the corridor
/// crosses in about twenty seconds, barely over the swim cap — a
/// mounted body moves not much faster than the swimmer that raised
/// the ride, which is the "slowly" he asked for in the picture's own
/// 200 ms pace. A property (`tunables`, `mount_ride_speed`) with
/// this as its default.
pub const MOUNT_RIDE_SPEED: f32 = 120.0;

/// HOW FAR FROM ITS MOUNT THE LEVEL'S ZONE IS STILL AN ARRIVAL ASK:
/// the `ZONE` ENA.03 places stands 31 px east of the mount's box and
/// shares its vertical band (measured at the records). CITED, NOT
/// DROPPED: no record links the two rows — the `ZONE` names no kind
/// and the `KONIK` names no zone; their adjacency is the level's own
/// geometry, and this reach is the engine's number that keeps the
/// reading honest (an ask placed anywhere else asks some other
/// thing).
const MOUNT_ARRIVAL_REACH_PX: f32 = 120.0;

/// The mount and its arrival, read from one manifest and accepted
/// ONLY WHOLE: a placement of the mount family (`gadgets::is_mount`)
/// whose states write an `A_RUN` state — the running picture the
/// ride runs — and a `ZONE` the level places at its reach east,
/// sharing the mount's vertical band. A level missing any one of
/// the three has no mount ride, exactly as a broken balloon chain
/// answers no balloon ride; nothing partial is run. (Measured over
/// the staged bundles, 2026-12-12: ENA.03 alone writes a `ZONE` at
/// all, and one `KONIK`.)
pub(crate) fn load_mount_ride(manifest: &ll_cook::manifest::Manifest) -> Option<MountRide> {
    let object = manifest.objects.iter().position(|placed| crate::gadgets::is_mount(&placed.kind))?;
    let placed = &manifest.objects[object];
    let run = placed.anims.iter().find(|anim| anim.state == "A_RUN")?;
    let sheet = manifest.sheets.iter().find(|sheet| sheet.name == run.sheet)?;
    // The box the placement stands its picture in, the same reading
    // `level_build::level_falls` makes of a frame: the placement
    // point IS the frame's anchor — "the same point a lion's own
    // state art carries at his feet".
    let frame = sheet.frames.get(run.frame as usize)?;
    let left = placed.pos.left as f32 - frame.anchor.left as f32;
    let (right, bottom) = (left + frame.width as f32, placed.pos.top as f32);
    let top = bottom - frame.height as f32;
    let zone = manifest
        .regions
        .iter()
        .filter(|region| region.kind == "ZONE")
        .map(|r| {
            let [a, b, c, d] = r.rect;
            // Authored order, not normalized — the extent, not the points.
            (a.min(c) as f32, b.min(d) as f32, a.max(c) as f32, b.max(d) as f32)
        })
        .find(|(zl, zt, _zr, zb)| {
            // The arrival stands at the mount's reach EAST of it, in
            // its band: the rider comes from the west and the ride
            // runs east. A zone west of the mount or outside its
            // band asks something else.
            *zl >= right && *zl - right <= MOUNT_ARRIVAL_REACH_PX && *zt < bottom && *zb > top
        })?;
    // THE FAR MARK IS THE NEARER END THE LEVEL PLACES ITSELF: the first
    // question box it stands EAST of that mark, at its own column. The
    // reading and the one it replaces are cited at [`MountRide::arrival`].
    // Nothing is invented here: the box is a placement the level wrote,
    // and a level that places none east of its mark rides on to the face.
    let arrival = manifest
        .objects
        .iter()
        .filter(|placed| crate::entities::is_surprise_box(placed))
        .map(|placed| placed.pos.left as f32)
        .filter(|x| *x > zone.2)
        .reduce(f32::min);
    Some(MountRide { object, zone, arrival })
}

/// THE END THE LION'S OWN ROWS STATE — read whole or not at all, the
/// same discipline as every chain in this module. `[A_FINISH_LEVEL]`
/// is his walk to the level's end, its one exit naming the way on:
/// `A_CHANGE_LEVEL(1)=AC_BREAK_NEXT` — and `[A_CHANGE_LEVEL]` is the
/// state whose name IS its role, the change of the level itself.
/// The pair is the level's own first clause in the order an end is
/// asked (census answer 7: states, then regions, then the edge; the
/// v0.4 order's C6, ENA.03, 2026-12-12): while it walks, the far
/// face is shut (level_build::states_its_own_end reads this same
/// record), and when its rows are done the level's word has been
/// said. Measured over the staged bundles at this sitting: only
/// ENA.03's lion writes the pair — RAN.01's state table names no
/// `A_CHANGE_LEVEL` at all (the answer-7 census measured it state by
/// state on 2026-12-06, and this re-run agrees), and ZARIA.01/02
/// end by their other two shapes, untouched here. A level writing
/// one half without the walk between them is asked nothing: the
/// walk is the pair or it is nothing.
#[derive(Clone, Debug)]
pub struct LevelFinish {
    /// `[A_FINISH_LEVEL]`: the dismount and the walk, its rows at
    /// their face value — the pure-art clock every authored one-shot
    /// here runs at (`rows::row_clock_ticks`, the way-in states of
    /// this module and `lion/swim.rs` the immediate precedents).
    pub finish: StateTimeline,
    /// `[A_CHANGE_LEVEL]`: the change itself — nine 4 ms rows, the
    /// walk the original spells a screen crossing. No time is
    /// invented for it either.
    pub change: StateTimeline,
    /// The legs' lengths in fixed-step ticks, computed at the load;
    /// the caller counts them (`rows::row_clock_ticks`).
    pub finish_ticks: i64,
    pub change_ticks: i64,
}

impl LevelFinish {
    /// The legs' lengths in seconds at the fixed-step clock — the
    /// picture's one, the same reading `world.departure_seconds`
    /// gives the departure (`ticks × PHYS_DT`, asked at the load
    /// nowhere else; the ÷4 feed scale is not this walk's — its rows
    /// are pure art at their face value, the way-in states of
    /// `lion/swim.rs` the nearest precedent).
    pub(crate) fn finish_seconds(&self) -> f32 {
        self.finish_ticks as f32 * PHYS_DT
    }

    pub(crate) fn change_seconds(&self) -> f32 {
        self.change_ticks as f32 * PHYS_DT
    }
}

/// Which leg of the level's own finish walk is running: the walk
/// first, then the change, and a `change` leg at zero held — the
/// last frame of the level's last state, which is what stands while
/// the ending flow takes the run (the departed lion's held last row,
/// the same picture law).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FinishLeg {
    Finish(i64),
    Change(i64),
}

pub(crate) fn load_level_finish(anims: &[StateTimeline]) -> Option<LevelFinish> {
    let named = |wanted: &str| -> Option<&StateTimeline> {
        anims.iter().find(|state| state.state.eq_ignore_ascii_case(wanted))
    };
    let finish = named("A_FINISH_LEVEL")?;
    let change = named("A_CHANGE_LEVEL")?;
    // The walk between them is the record's, not an engine order: the
    // finish state's one exit names the change by its `AC_BREAK_NEXT`
    // — the state runs its rows once and hands on (the same word this
    // engine already reads as a state's rows running out; mechanics.rs
    // quotes the shape, `A_STOP A_GO(1)=AC_BREAK_NEXT`).
    if !finish.transitions.iter().any(|(to, _, word)| to == "A_CHANGE_LEVEL" && word == "AC_BREAK_NEXT") {
        return None;
    }
    Some(LevelFinish {
        finish_ticks: rows::row_clock_ticks(finish).max(1),
        change_ticks: rows::row_clock_ticks(change).max(1),
        finish: finish.clone(),
        change: change.clone(),
    })
}

/// The ride the lion's own states author, followed as ONE chain of
/// bare signals and accepted only whole, back to the stand that
/// opened it: the stand answers `K_GEN1` with a wear state; the wear
/// answers `K_GEN1`/`K_GEN2` with two distinct walks; each walk
/// answers `K_GEN3` and its `AC_BREAK_NEXT` hand-offs lead to one
/// shared state that answers `K_UP`, `K_DOWN`, `K_FWD`, `K_BKWD` and
/// `K_GEN2` — the flight; the flight's `K_GEN2` leads to a landing
/// that answers `K_GEN2` again with the way off, and that hands
/// `AC_BREAK_NEXT` back to the stand (RAN.01 census answer 5, read
/// verbatim from `LEW.MOV`'s thirty states: `A_STAY → A_MA_KORONE →
/// A_GO_TO_BALON_L/R → [A_GO_BALON1 →] A_GO_BALON → A_FLY_WUL →
/// A_START_LAD1 → A_LADOW → A_STAY`). Measured over all thirteen
/// bundles: RAN.01 is the only lion whose states close this chain.
pub(crate) fn load_balloon_ride(anims: &[StateTimeline]) -> Option<BalloonRide> {
    fn answered<'a>(anims: &'a [StateTimeline], from: &StateTimeline, word: &str) -> Option<&'a StateTimeline> {
        let next =
            from.transitions.iter().find(|(_, _, condition)| condition == word).map(|(target, ..)| target.clone())?;
        anims.iter().find(|state| state.state == next)
    }
    fn is_flight(anims: &[StateTimeline], state: &StateTimeline) -> bool {
        ["K_UP", "K_DOWN", "K_FWD", "K_BKWD", "K_GEN2"].iter().all(|word| answered(anims, state, word).is_some())
    }
    fn boarding<'a>(
        anims: &'a [StateTimeline],
        walk: &StateTimeline,
    ) -> Option<(Vec<&'a StateTimeline>, &'a StateTimeline)> {
        let mut chain = vec![answered(anims, walk, "K_GEN3")?];
        for _ in 0..4 {
            let next = answered(anims, chain.last().unwrap(), "AC_BREAK_NEXT")?;
            if is_flight(anims, next) {
                return Some((chain, next));
            }
            chain.push(next);
        }
        None
    }
    // The wait the flight itself opens — `A_FLY_WUL(1)=AC_TIME →` its
    // `[A_BORING]`, which answers `K_GEN1` and `K_GEN2` with two waits.
    // Each branch is followed through the hand-offs as written: an
    // `AC_BREAK_NEXT` edge, or the edge only `|K_ANY` names when that is
    // how the record writes the state's continuation (`A_BOR_HUS` →
    // `A_BOR_END`); an edge back to the entry or the flight is a return,
    // not a continuation, and a branch's direction keys are ride keys,
    // honoured at runtime (`step_bored_wait`) and never followed here.
    fn bored(anims: &[StateTimeline], fly: &StateTimeline) -> Option<BoredWait> {
        let entry = answered(anims, fly, "AC_TIME")?;
        let (a, b) = (answered(anims, entry, "K_GEN1")?, answered(anims, entry, "K_GEN2")?);
        let branch = |head: &StateTimeline| -> Vec<StateTimeline> {
            let mut chain = vec![head.clone()];
            for _ in 0..8 {
                let Some(next) = chain.last().unwrap().transitions.iter().find_map(|(to, _, cond)| {
                    if !matches!(cond.as_str(), "AC_BREAK_NEXT" | "|K_ANY") || to == &fly.state || to == &entry.state {
                        return None;
                    }
                    anims.iter().find(|s| &s.state == to).cloned()
                }) else {
                    break; // the edge back to the flight: the wait ends there
                };
                if chain.iter().any(|s| s.state == next.state) {
                    return chain;
                }
                chain.push(next);
            }
            chain
        };
        Some(BoredWait { entry: entry.clone(), branches: [branch(a), branch(b)] })
    }
    for stand in anims {
        let Some(wear) = answered(anims, stand, "K_GEN1") else { continue };
        let (Some(walk_left), Some(walk_right)) = (answered(anims, wear, "K_GEN1"), answered(anims, wear, "K_GEN2"))
        else {
            continue;
        };
        if walk_left.state == walk_right.state {
            continue;
        }
        let (Some((left_board, fly)), Some((right_board, fly_right))) =
            (boarding(anims, walk_left), boarding(anims, walk_right))
        else {
            continue;
        };
        if !std::ptr::eq(fly, fly_right) {
            continue; // the two walks must reach the ONE flight state
        }
        let (Some(steer_up), Some(steer_down), Some(steer_left), Some(steer_right)) = (
            answered(anims, fly, "K_UP"),
            answered(anims, fly, "K_DOWN"),
            answered(anims, fly, "K_BKWD"),
            answered(anims, fly, "K_FWD"),
        ) else {
            continue;
        };
        let Some(land) = answered(anims, fly, "K_GEN2") else { continue };
        let Some(set_down) = answered(anims, land, "K_GEN2") else { continue };
        if answered(anims, set_down, "AC_BREAK_NEXT").is_some_and(|back| back.state == stand.state) {
            return Some(BalloonRide {
                stand: stand.clone(),
                wear: wear.clone(),
                walk_left: walk_left.clone(),
                walk_right: walk_right.clone(),
                board_from_left: left_board.into_iter().cloned().collect(),
                board_from_right: right_board.into_iter().cloned().collect(),
                fly: fly.clone(),
                steer_up: steer_up.clone(),
                steer_down: steer_down.clone(),
                steer_left: steer_left.clone(),
                steer_right: steer_right.clone(),
                land: land.clone(),
                set_down: set_down.clone(),
                // The chain is read out of his states alone; the place its
                // balloon is moored is another record's, and the load that
                // has it fills it in (`world::level_records`).
                moor: None,
                bored: bored(anims, fly),
            });
        }
    }
    None
}

/// Which steer state the flight's OWN transitions open for a word, and
/// which direction that state pushes: the flight's key map is the only
/// source, so the pair the records wrote — `|K_ANY`-style rows are not
/// ride keys and answer nothing here — is what runs, not a notion of
/// which word means which direction.
impl BalloonRide {
    pub(super) fn steer_for_word(&self, word: &str) -> Option<(RideSteer, &StateTimeline)> {
        let target = self.fly.transitions.iter().find(|(_, _, cond)| cond == word).map(|(target, ..)| target)?;
        for (which, state) in [
            (RideSteer::Up, &self.steer_up),
            (RideSteer::Down, &self.steer_down),
            (RideSteer::Left, &self.steer_left),
            (RideSteer::Right, &self.steer_right),
        ] {
            if state.state == *target {
                return Some((which, state));
            }
        }
        None
    }
}

/// Which way the held key is steering the ride right now: the state
/// the flight's record names for that key is drawn, and its `F`/`T`
/// numbers run — `K_UP` opens `[A_UP_WUL]` and nothing else does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RideSteer {
    Up,
    Down,
    Left,
    Right,
}

/// How far below a flying balloon the engine is willing to look for the
/// level's own walking ground when it asks whether the ride should be set
/// down (`Lion::ask_to_be_set_down`, and the stage law in
/// `lib::answer_the_ground_the_levels_bird_waits_on`). ENGINE LAW, and a
/// measured one: RAN.01's balloon line is y=252 and the arena's floor is
/// y=339 — 87 px — while `[A_START_LAD1]`'s own `G=0,200` under its cap
/// brings him down over seconds, not one tick. 400 px is that distance
/// with four times the room, so a ride that is climbing or high in its
/// own wave at the arena's face is still set down AT the face instead of
/// flown past it; and no ground of this level sits between the ride's
/// line and that far below it anywhere the arena's own bird is not
/// waiting (`Ride::Landing` is what reads the ground next, at its own
/// force and cap).
pub const RIDE_GROUND_REACH_PX: f32 = 400.0;

/// How long the pilot answers nothing before the flight's own
/// `A_FLY_WUL(1)=AC_TIME` edge opens: a named number at a cited record.
/// RAN.01 writes `time=90,120` beside that edge, and nothing in this
/// corpus states the unit of that pair — the only other `time=` word
/// this engine reads is a box's `A_WAIT`, and at its scale
/// (milliseconds, `entities::box_pop_seconds`) the wait would be 90 ms,
/// nobody's "a while". Read as tenths of a second the pair is 9.0 to
/// 12.0 s — the order of the only other wait this engine runs, the
/// Walkman's one pass of `[A_DRAP]`'s own rows, 14.5 s — so the engine
/// waits the first of the record's two numbers. The second is not run:
/// a wait drawn by chance between two numbers would make one `--script`
/// run differ from itself, and the measurement law says it may not
/// (docs/roadmap/v0.3-0.9.md, Pass XXIX).
pub const RIDE_IDLE_WAIT_SECONDS: f32 = 9.0;

/// What a HELD forward key is worth beyond the drive the level gives for
/// free, px/s. The record caps its forward state `[A_RIGHT_WUL]` at
/// `T=(90,1)` and the view runs at that same pace, so a player pressing
/// the state the record already runs automatically gains 0 px on screen —
/// the balloon only ever "pushed by the moving edge of screen" (the user,
/// 2026-12-08, at RAN.01 — the forward half of the 2026-12-08 "possibility
/// move forward and back", which the back key's edge had answered and this
/// had not). CITED, NOT DROPPED: `T=90` stays the DRIVE — the level's pace,
/// `Lion::ride_drive`, and the auto-forward state, unchanged. What the
/// player's held key adds is this engine's named number, and it is chosen
/// by measurement: 90 makes the key worth exactly the drive again (world
/// speed 180 against a view at 90), which takes `ran-01-ride-edge`'s east
/// leg — 14 297 px of flight — from ~159 s to ~80 s and moves the balloon
/// across the 640 px view in ~7 s. A held key is worth the same whether
/// the level drives the ride or a turned crown called it: one rule for
/// every case that meets it.
pub const RIDE_FORWARD_BOOST_PX: f32 = 90.0;

/// What the held UP or DOWN key is worth beyond its own state's cap,
/// px/s. The ride's steer states `[A_UP_WUL]`/`[A_DOWN_WUL]` cap at
/// `T=90` on that axis and the thrust (`F=1000`) reaches it in a tenth
/// of a second, so the only thing the player's vertical keys own today
/// is a 90 px/s wall — and the twenty-seventh word refused it (the
/// user, 2026-12-08, at RAN.01: "should be possible to faster move up
/// and down"). This engine's answer mirrored the forward boost above —
/// the same named number, the same doubling: 90 made a held vertical key
/// worth twice its state's cap, 180 px/s. That doubling was refused in
/// its turn (the user, 2026-12-10, at the same sky: "fying up and down
/// should be faster"), and the measure it is re-chosen against is the
/// level's own: the rider's line is held between y=96 (`flock_edge_-
/// buffer_px` plus his body's top, §THE SKY HAS THIS ENGINE'S OWN
/// CEILING — and its floor since the same sitting) and RAN.01's ground at
/// y=339, which is 243 px of sky; and that sky's danger is answered on
/// the volcano class's own row clock, rows of 500 ms
/// (§ONE CLOCK FOR THE PICTURE AND THE BODY). At 180 px/s the whole sky
/// takes 1.35 s and one row of that clock buys 90 px of movement; at 270
/// the sky takes 0.90 s and the row buys 135 px. THE NUMBER IS STILL THE
/// RECORD'S, not an invented one: 180 is this level's own vertical cap
/// twice over (`T=90` × 2), so a held key runs at three times its
/// state's cap while the state itself keeps `T=90`. CITED, NOT DROPPED:
/// `T=90` stays the cap of the states themselves and of everything the
/// LEVEL asks them for — a driven climb, a dive, an eagle's pass
/// crossing this same sky — and only a key the player holds in the
/// vertical direction rises above it, exactly as the forward key does
/// (`ride_fly`). Playability over the literal record (AGENTS.md
/// invariants), at the word's own axis.
pub const RIDE_VERTICAL_BOOST_PX: f32 = 180.0;

/// The arena of a level whose own bird writes a fight of his own, as the
/// caller said it for this tick (`Lion::arena`, set by
/// `lib::answer_the_ground_the_levels_bird_waits_on`). One reading of one
/// record — the ground the level authored under that bird — answers three
/// of the thirteenth word's orders at once (the user, 2026-12-08):
/// "since achive stage with volcanos throving lava auto camera move
/// should be stopped and camera should follow controled baloon (with no
/// possibility of go back)", "before boss fight when lion go out from
/// baloon it doing it in wrong place should at begining of platfrom", and
/// "lion shouldnt jump on the ground".
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arena {
    /// The place a ride is taken to and set down at, x: the beginning of
    /// the level's own plate (the west end of the polyline its ground
    /// record lays under its own bird — RAN.01: `ran.blk` at x=14 450…
    /// 14 950, y=339), a standing body's half inside it. Where a wall of
    /// the level's own still stands on such a plate the place moves to the
    /// first place it leaves free, flush at the face (`Terrain::first_-
    /// wall_from`; the same face `step_move` stops a body at): a body is
    /// never set down behind a face it could not walk through. The faces
    /// the level wrote INSIDE the plate are not built at all — the
    /// arena's limits are its two ends (`Terrain::take_walls_inside_arenas`).
    pub(crate) begin: f32,
    /// The line the arena's ground begins at, x: the west end of that
    /// plate, which no balloon crosses back over ("with no possibility of
    /// go back", 2026-12-08).
    pub(crate) west: f32,
    /// The line the arena's ground ends at, x: the east end of that same
    /// polyline. With `west` these are the two ends the arena's own law
    /// already named its limits ("the arena's limits are its two ends",
    /// the sixteenth word — and that word's own phrasing, "only limiting
    /// moving area", is what the thirtieth word, 2026-12-08, asked the
    /// lion's body to feel too: "movement area left and right should be
    /// limited during boss fight"). While the stage runs and his feet are
    /// on this plate, the walk answers these two lines as faces, a
    /// standing body's half inside each.
    pub(crate) east: f32,
    /// The line the arena's own ground stands at: the `y` that same
    /// polyline is drawn at (RAN.01: `ran.blk` at y=339). Said because the
    /// set-down's picture is a ladder drawn DOWN TO THE GROUND THE LEVEL
    /// DREW, and its last row stands him at its foot
    /// (`stand_at_the_ground_his_ladder_feet_reach`) — the level's own
    /// number, not a reach this engine keeps.
    pub(crate) ground_line: f32,
    /// The lion's feet are on that ground this tick.
    pub(crate) under_him: bool,
    /// THE LINE THIS LEVEL MOORS ITS OWN BALLOON AT over this plate — the
    /// `y` the level's own `lions_own` balloon placement states (RAN.01:
    /// the `BAL_RAN` at (14 520, 210), the same placement
    /// `level_build::the_mount_he_owns` gives his chain to walk to and
    /// `lib::answer_the_mounts_picture` takes out of the world while he
    /// rides and puts back when his chain ends). That `y` is the
    /// placement's ANCHOR point, "the same point a lion's own state art
    /// carries at his feet" (`level_build::the_line_the_levels_balloons_-
    /// hang_at`, where the law of that anchor is stated for the level's
    /// balloons) — so holding a ride at it hangs his balloon exactly where
    /// the level hangs its own, to the picture. `None` where the level
    /// moors nothing over this plate, and then the set-down stays what it
    /// was: `[A_START_LAD1]`'s own `G=0,200` to the ground.
    pub(crate) moor_line: Option<f32>,
}

/// The ride's phases, one per state of the chain, each counted in the
/// caller's ticks exactly as every other authored one-shot here is
/// (`docs/engine-conventions.md`'s feed-scale law keeps every row
/// count the caller's). `Walking` ends at the balloon's column and
/// `Landing` at the ground his landing word asked for — at his own arena,
/// at the mooring the level places its own balloon at; nothing else
/// leaves the ride.
#[derive(Clone, Copy, Debug)]
pub(super) enum Ride {
    /// `[A_MA_KORONE]`: he puts on the crown that was turned. Its rows
    /// are its whole length; the side word (`K_GEN1`/`K_GEN2` — which
    /// side of him the balloon stands on) is raised the moment they end.
    Wearing { left: i64, toward_left: bool },
    /// `[A_GO_TO_BALON_L/R]` (`G=400,0` toward the balloon, `T=90`):
    /// walked at the state's own force and cap, toward the side decided
    /// when the chain was called. The records name no way out of the
    /// walk but arrival at the balloon's column — and this engine adds
    /// none; losing the ground ends it, because his script holds no air
    /// form of the walk.
    Walking { toward_left: bool },
    /// The boarding chain, index into `board_from_left`/`_right`:
    /// the arrival hitch and the inflation, each for its own rows.
    /// His balloon is drawn by his own art from here to the end of the
    /// chain — the placement waits for it there (`take_ride_ended`).
    Boarding { from_left: bool, index: usize, left: i64 },
    /// `[A_FLY_WUL]` (`G=0,0`, `T=90,90`) and whatever key-steered
    /// state is running, each with its own `F` and caps; the roof is
    /// the level's own `sufity=` line. Left by the landing word alone.
    Flying,
    /// `[A_START_LAD1]` (`G=0,200`): down at the state's own force
    /// under its own cap, until the ground answers — its `(1)=K_GEN2`
    /// row re-asks the landing word, so the ask must still stand. AT HIS
    /// OWN ARENA the answer is the level's own MOORING, not the ground:
    /// the descent ends at `Arena::moor_line` and the balloon stays in
    /// the air (`ride_land`; the forty-first word, 2026-12-09).
    Landing,
    /// `[A_LADOW]`, `unlock,ldir`: its rows, then the stand. The state
    /// writes no motion (`F=0,0`, `G=0,0`) and its OWN frames are the
    /// going-down: the ladder unfurls from the balloon and the lion
    /// climbs it to the ground, at an anchor row every frame keeps — so
    /// the ride holds and the ART brings him down (`ride_picture`, and
    /// at the end `stand_at_the_ground_his_ladder_feet_reach`).
    /// `held` is which keys were down on the tick before this one, which
    /// is what makes "his own keys answer" mean a key he is putting down
    /// NOW and not the one that carried him here.
    GettingOff { left: i64, held: u8 },
}

impl Ride {
    /// The state a phase IS to everything outside the lion: its own
    /// name, one per state of the chain, because the states are what
    /// the body and the picture ask about (`present::lion_playback`
    /// feeds the rows, `Lion::running_sheet` the art word).
    pub(super) fn action(self) -> Action {
        match self {
            Ride::Wearing { .. } => Action::BalloonWear,
            Ride::Walking { .. } => Action::BalloonToBalloon,
            Ride::Boarding { .. } => Action::BalloonBoard,
            Ride::Flying => Action::BalloonFly,
            Ride::Landing => Action::BalloonLand,
            Ride::GettingOff { .. } => Action::BalloonSetDown,
        }
    }
}

// ── The ride at runtime: the phases as the `Lion` runs them ─────────
// The machinery that runs the model above, in the one order the chain
// states; `Lion` owns every field they touch, so these are the model's
// own methods seen from the lion's side — moved verbatim by the
// ride-machinery split (2026-12-12): no value, no arithmetic, no control
// flow changed, visibility widened only where `lion.rs` or its tests still
// ask a name. Same file-and-directory convention as the model above.
impl Lion {
    /// The balloon ride, run as the chain of states the level's lion
    /// wrote: one phase per state, each with the numbers THAT state's
    /// record carries (`F`/`T`/`G` in `StateTimeline::physics`) and every
    /// row count the caller's, as everywhere else
    /// (docs/engine-conventions.md, the feed-scale law). While the ride
    /// runs his own ride states ARE the physics and the picture: the hit
    /// counters tick (a blow still spends his energy — `combat` answers
    /// that — and the balloon carries him through the pose), the
    /// platformer's keys reach only the flight, whose steering the
    /// flight's own transitions decide, and death is the one thing that
    /// outranks the chain: the deflation runs above this in the step
    /// order and the respawn drops the ride with everything else.
    pub(super) fn step_ride(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) -> bool {
        // THE MOUNT ANSWERS THE REINS IN HIS HAND, ASKED WITH THE TOOL
        // KEY. Asked here, in the ride's own door, because this IS the
        // ride law: a body at the arrival the level authored, with the
        // reins in his hand, pressing the tool key, starts the level's
        // only mount ride (the law, docs/engine-conventions.md §THE
        // MOUNT ANSWERS THE REINS ITS LEVEL MARKS). Two halves, each
        // asked of its own owner: the mark is the level's (`MountRide`),
        // the slot in hand and its key are the player's (`Inventory` and
        // `KeyAction::Use`). THE OWNER'S WORD OF 2026-12-14, asked what
        // the second belt slot is for: *"if is selected reins x on
        // seahorse should start animation"* — and on whether arriving
        // with them still rides: only with the key. CITED, the reading
        // this replaces: the meet used to open on the carry alone,
        // because the belt was read as holding no icon for the reins;
        // the level's own `hud/tools.png` says otherwise (the note at
        // `ItemKind::tools_frame`), so the reins are a slot like a tool
        // is a slot, and their gesture is the key.
        let at_his_mark = self.his_mount.as_ref().is_some_and(|mount| {
            self.centre + BODY_HALF >= mount.zone.0
                && self.centre - BODY_HALF <= mount.zone.2
                && self.foot_line >= mount.zone.1
                && self.foot_line - BODY_TOP <= mount.zone.3
        });
        // The key AND the slot: the tool key of a different frame is a
        // spent press here, not this one's ask (the pose gate in
        // `fire::step_firing` refuses it the same way). `mounted` is in
        // the test because the ride asks once: a body already seated on
        // the mount is not meeting it.
        if let Some(mount) = &self.his_mount
            && self.mounted.is_none()
            && at_his_mark
            && input.use_pressed
            && self.held_tool == Some(ItemKind::Reins)
        {
            self.mounted = Some(mount.object);
            self.mount_boarded = true;
            log::info!(
                "the mount answers the reins at ({:.0},{:.0}) — the ride runs east",
                self.centre,
                self.foot_line
            );
            // THE SEATED PAIR RIDES FROM THE MEET — his last rows start
            // HERE, not at the far face (the owner's law, stated whole
            // at `seat_the_pair_at_the_meet`).
            self.seat_the_pair_at_the_meet();
        }
        if self.mounted.is_some() {
            return self.step_mount(input, terrain, world_width);
        }
        let Some(phase) = self.ride else {
            return false;
        };
        let Some(records) = self.ride_records.take() else {
            self.ride = None;
            return false;
        };
        // Anything but the flight ends the wait (`ends_the_bored_wait`).
        self.ends_the_bored_wait(phase);
        // The hit counters tick while the ride runs — i-frames and the
        // blink keep their clocks — but no hit pose interrupts the
        // balloon: his own ride states are the only art that carries him.
        // The blow itself, and what it costs, `combat` answers.
        self.step_hit();
        // IN HIS BALLOON HIS MODEL IS TURNED THE WAY ITS PICTURE IS
        // DRAWN: right, whatever way he is going. His ride's states name
        // ONE sheet for the hover and for both horizontal steers — at
        // RAN.01 `A_FLY_WUL`, `A_LEFT_WUL` and `A_RIGHT_WUL` all read
        // `uj01` (manifest.ron:12685,12949,12986) — the record carries no
        // turned art of a balloon, and its picture has one reading: the
        // direction of travel is carried by the motion, which the flight's
        // own `F`/`G` rows state, and the engine's mirror would only flip
        // a picture that was drawn to be read one way (the user, at
        // RAN.01, the forty-third word, first "direction of model is wrong
        // after back to air, lion is turn left" and then the law itself:
        // "lion on air should always be turned right"). Asked of every
        // phase whose art IS the balloon — the boarding, the flight, the
        // landing and the set-down — because that is one picture and not
        // four. The walk to it is on the level's ground and faces the way
        // it walks (`ride_walk`), the crown he puts on to call it stands
        // him as he came, and once his feet are back on the ground his own
        // states turn him as anywhere else (`step_walk`): this is the ride
        // and nothing else.
        if matches!(phase, Ride::Boarding { .. } | Ride::Flying | Ride::Landing | Ride::GettingOff { .. }) {
            self.facing = Facing::Right;
        }
        match phase {
            Ride::Wearing { left, toward_left } => {
                if left > 1 {
                    self.ride = Some(Ride::Wearing { left: left - 1, toward_left });
                } else {
                    // The wear state's side words — `A_MA_KORONE(1)=
                    // K_GEN1,K_GEN2`, which side of him the balloon stands
                    // on — raised by the engine asking which side it is on.
                    self.ride = Some(Ride::Walking { toward_left });
                }
            }
            Ride::Walking { toward_left } => self.ride_walk(&records, toward_left, terrain, world_width),
            Ride::Boarding { from_left, index, left } => {
                self.ride_board(&records, from_left, index, left, world_width);
            }
            Ride::Flying => self.ride_fly(&records, input, terrain, world_width),
            Ride::Landing => self.ride_land(&records, input, terrain, world_width),
            Ride::GettingOff { left, held } => {
                self.speed_across = 0.0;
                // HIS KEYS OUTRANK THE SETTLING ART (the user, 2026-12-08:
                // "lion before boss to slow going out of balloon so boss
                // start to throw pocisk before lion is on ground").
                // `[A_LADOW]` writes 46 rows of 400 ms, and RAN.01's bird is
                // raised by his FEET on the plate, not by the end of those
                // rows (`lib::answer_the_ground_the_levels_bird_waits_on`,
                // the thirteenth word), so the fight was already throwing at
                // him while he could still do nothing. CITED, NOT DROPPED:
                // those rows still run, at their own clock, for anyone who
                // lets them; what answers here is the player. The first
                // verb he asks ends the set-down and the stand runs him
                // from that tick — the same end the rows reach on their
                // own, one law, one end state.
                //
                // A VERB HE ASKS, not a key he happens to be holding: the
                // ride is brought to this arena under a held forward key
                // (`ran-01-sky`'s own last leg is that key), so a key that
                // was already down when the word was raised asks nothing
                // new — the forty-first word's ladder would never be seen
                // in play. `held` is the mask as of the tick before this
                // one; a bit that was not in it is a key going down now.
                let now = keys_verb(input);
                let asked = now & !held != 0;
                if left > 1 && !asked {
                    self.ride = Some(Ride::GettingOff { left: left - 1, held: now });
                } else {
                    if asked && left > 1 {
                        log::info!(
                            "his own keys answer before {} has run its rows: he stands at ({:.0},{:.0})",
                            records.set_down.state,
                            self.centre,
                            self.foot_line
                        );
                    }
                    // The chain closes on the state that opened it: the
                    // stand runs him from here, his balloon goes back to
                    // the world's picture, and nothing of the ride stays
                    // on him — so the stand can answer the meet again and
                    // open the same chain (`call_balloon`). A ride the
                    // level drove is set down like any other: from the
                    // ground up, the chain the records write answers the
                    // next crown, keys and all (stage two's control is
                    // the next work; nothing here reaches past this set-
                    // down).
                    self.ride = None;
                    self.ride_auto = false;
                    self.ride_parked = true;
                    // …and his feet are on the level's ground from that
                    // tick, at the foot of the ladder his own rows drew
                    // (`stand_at_the_ground_his_ladder_feet_reach`). The
                    // bird's stage is raised by his feet on this plate,
                    // so this is the tick his fight begins on.
                    self.stand_at_the_ground_his_ladder_feet_reach(terrain);
                }
            }
        }
        // The arena's claim is on the whole ride the level drove, not on
        // its flying phase only — see `hold_his_ride_at_the_arena`. The
        // claim on its LINE belongs to the set-down alone (`ride_land`,
        // `hold_his_ride_at_the_mooring`): while the level's four keys are
        // the player's, his dive down below that line is his own.
        if self.ride.is_some() {
            self.hold_his_ride_at_the_arena();
        }
        if self.ride.is_some() {
            self.ride_records = Some(records);
        } else {
            self.ride_mount = None;
            self.ride_roof.clear();
            self.ride_steer = None;
        }
        true
    }

    /// THE SEATED PAIR RIDES FROM THE MEET. The owner's law of
    /// 2026-12-13: *"after use reins lion should sit on seahorse … and
    /// slowly swim to the edge of map and should start ending movie,
    /// short sequence"* — and the level's own rows say the same picture:
    /// `A_FINISH_LEVEL` runs sheet `0021`, lion and seahorse drawn as
    /// ONE seated figure at a 200 ms pace, and `A_CHANGE_LEVEL` runs
    /// `0022`, the short leap at the edge (both read off the baked
    /// frames, 2026-12-13). So the meet puts his body into his last
    /// rows: the finish walk starts HERE, its art carries him east —
    /// `Lion::step_finish` holds the walk's last row against the clock
    /// while a mount carries him, and the arrival the level built still
    /// owns the rows' ONE exit — and the pose chain ends: a body in the
    /// level's last rows raises no weapon pose (`lion/fire.rs::poseable_
    /// state`). CITED, NOT DROPPED: the earlier law began the walk only
    /// at the far face, and the fire cycle a meet caught running outlived
    /// it, the rider posing and throwing along the ride line
    /// (`ena-03-gaps` recorded that at (5 172,548)…(6 162,568) on
    /// 2026-12-13); this law is what ends that. A level whose lion
    /// writes no such pair seats nothing and keeps riding to the clamp.
    fn seat_the_pair_at_the_meet(&mut self) {
        let Some(walk) = &self.his_finish else {
            return;
        };
        let ticks = walk.finish_ticks;
        self.firing = None;
        self.finishing = Some(FinishLeg::Finish(ticks));
        log::info!("the seated pair runs his own finish rows from the meet");
    }

    /// `[A_GO_TO_BALON_L/R]`: walked at the state's own `G` — the record
    /// writes `G=400,0` on BOTH walks, so the direction is which side the
    /// balloon is on (the `_L`/`_R` pair the wear state answers, and the
    /// names agree) — capped at its own `T`, and ended standing in the
    /// balloon's column: that is the walk's only named exit (`K_GEN3`
    /// asks at the balloon it walked to), and the walk's losing the
    /// ground un-authorizes the chain, because no air form of it exists.
    fn ride_walk(&mut self, records: &BalloonRide, toward_left: bool, terrain: &Terrain, world_width: f32) {
        let walk = if toward_left { &records.walk_left } else { &records.walk_right };
        let (push, cap) = walk
            .physics
            .as_ref()
            .map_or((0.0, 0.0), |ph| (ph.gravity[0].abs().max(ph.accel[0].abs()), ph.cap[0].max(0.0)));
        let target = if toward_left { -cap } else { cap };
        if self.speed_across < target {
            self.speed_across = (self.speed_across + push * PHYS_DT).min(target);
        } else if self.speed_across > target {
            self.speed_across = (self.speed_across - push * PHYS_DT).max(target);
        }
        self.facing = if toward_left { Facing::Left } else { Facing::Right };
        self.step_move(terrain, world_width);
        if !self.grounded() {
            log::info!("the walk to his balloon lost the ground: the chain opens again from the stand");
            self.ride = None;
            return;
        }
        if let Some((left, _, right, _)) = self.ride_mount
            && self.centre + BODY_HALF >= left
            && self.centre - BODY_HALF <= right
        {
            // Reached. The still picture of his balloon goes with this
            // word: from the arrival hitch on, the balloon is drawn by
            // HIS art, and it comes back when the chain ends
            // (`take_ride_ended`). The record places it once and this
            // engine takes it at its word: one mount, walked to as many
            // times as the stand is asked.
            self.ride_boarded = true;
            self.speed_across = 0.0;
            // AND HE STEPS INTO IT AT ITS MOORING, from the first row of
            // the boarding chain — not at the end. His inflation states
            // draw the balloon WITH his body (`uj11`'s rows are the same
            // 62 × 107…206 balloon, ladder included, hung below him), so a
            // body left on the plate for 46 rows brings his level's balloon
            // DOWN to the bushes and then hands it back 129 px higher when
            // the state ends — the forty-second word's "anchor back still
            // seems bring baloon down", seen from the other side of the
            // same picture. The mooring is one line for the whole cycle:
            // the set-down holds the ride at it, the parked balloon is
            // drawn to it (`present::parked_balloon_sprite`) and the
            // boarding stands him at it. Where no mooring is told nothing
            // moves here, and the chain ends at the picture's foot as it
            // always did.
            self.stay_in_his_balloon_at_its_mooring();
            let chain = if toward_left { &records.board_from_left } else { &records.board_from_right };
            // The boarding chain is stated at the state-feed clock, the
            // same one its other half runs at — `ride_board` carries the
            // forty-second word.
            self.ride = Some(Ride::Boarding {
                from_left: toward_left,
                index: 0,
                left: chain.first().map_or(1, rows::feed_clock_ticks).max(1),
            });
        }
    }

    /// THE LINE HIS FEET STAND AT WHILE HE IS IN HIS BALLOON: the line his
    /// level moors that balloon at — its own `y`, the feet point of its own
    /// art. Asked of the arena while the level's bird holds his stage
    /// (`Arena::moor_line`), and of the chain's own balloon (`ride_moor`,
    /// carried from `BalloonRide::moor` when the ride opens), which is the
    /// half the arena never sees: the walk back to his balloon is after the
    /// bird has flown out. Asked at the boarding's first row and at its last,
    /// so the body, its own art and the level's picture are the same
    /// balloon at the same place for the whole state. Answers `None` where
    /// no mooring is told — there the picture's foot answers, at the
    /// chain's end only, exactly as before.
    fn stay_in_his_balloon_at_its_mooring(&mut self) -> Option<f32> {
        let line = self.balloon_mooring_line().or_else(|| self.his_balloons_moor().map(|(_, line)| line))?;
        self.foot_line = line;
        self.speed_down = 0.0;
        self.grounding = None;
        Some(line)
    }

    /// The boarding states, one after the other, each for its own rows
    /// (`A_GO_BALON1`'s one-row arrival hitch is the left walk's only
    /// difference from the right one — the chain runs it as written),
    /// and at the last one's end he is in the balloon: the body reaches
    /// the picture his own record placed there. The inflation writes no
    /// motion — its `M` rows are not carried, its ART is the balloon
    /// going up — so the state's end is where he is aboard.
    ///
    /// BOTH HALVES OF THE CYCLE ON ONE CLOCK, the forty-second word,
    /// 2026-12-09: "[…]animation of back to ballon after fight is too
    /// slow". `[A_GO_BALON]` writes 46 rows of 400 ms — the same row list
    /// `[A_LADOW]` writes, run backwards, and 2 208 ticks of the lion
    /// standing at his balloon at their face value. The set-down half was
    /// stated at `rows::TIME_FEED_SCALE` forty-first word ago; this is the
    /// same cycle's other half, so it is stated at that same one and its
    /// picture plays at it too (`ride_playback`). CITED, NOT DROPPED: the
    /// 46 rows still run, in order, once, and the level's own sky is not
    /// waiting on either half — a run that opens on the balloon is opened
    /// ABOARD it (`open_ride_in_air`), so no ride's own inflation was ever
    /// the pace its accepted routes carried, and nothing queues behind this
    /// state but the lion.
    fn ride_board(&mut self, records: &BalloonRide, from_left: bool, index: usize, left: i64, world_width: f32) {
        let chain = if from_left { &records.board_from_left } else { &records.board_from_right };
        if left > 1 {
            self.ride = Some(Ride::Boarding { from_left, index, left: left - 1 });
            return;
        }
        if index + 1 < chain.len() {
            self.ride = Some(Ride::Boarding {
                from_left,
                index: index + 1,
                left: rows::state_ticks(&chain[index + 1], rows::TIME_FEED_SCALE).max(1),
            });
            return;
        }
        if let Some((left, _top, right, bottom)) = self.ride_mount {
            self.centre = ((left + right) * 0.5).clamp(BODY_HALF, world_width - BODY_HALF);
            // …AND HE IS ABOARD AT THE LINE HIS LEVEL MOORS THAT BALLOON
            // AT, not at the foot of the picture: the placement's `y` IS
            // that line, and since the forty-second word the parked
            // balloon is DRAWN down to its own join (`present::parked_-
            // balloon_sprite`), so its body's foot and the ride's feet are
            // one line — the same line the set-down holds the balloon at
            // and the same line the boarding stood him at a state ago.
            // With no mooring told the picture's foot answers, as it did.
            // …and the foot of the picture answers ONLY where no mooring is
            // told at all: the forty-third word, 2026-12-09, measured this
            // engine standing him there at its own moored balloon, because
            // the arena had stopped answering and the lift above had
            // therefore done nothing. Where the lift answered, its line IS
            // the answer — the line his level's placement states and the
            // same rows his last frame draws the balloon at.
            if self.stay_in_his_balloon_at_its_mooring().is_none() {
                self.foot_line = bottom;
            }
        }
        self.grounding = None;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        log::info!("the inflation runs out and he is aboard: {}", records.fly.state);
        self.ride = Some(Ride::Flying);
    }

    /// WHOSE HANDS THIS RIDE IS IN, asked at the top of every flight tick,
    /// and said back as the answer for the tick: `true` is the player's own
    /// four keys, `false` the level's `[A_RIGHT_WUL]` driving it. THE TWO
    /// LINES ARE THE LEVEL'S OWN CROWNS, one at each end of the ground its
    /// volcano class stands on (`world::level_records::the_lava_bands_two_lines`;
    /// RAN.01 hangs a `KORONA` at x=12 760, 170 px before its first volcano
    /// machine, and another at x=16 100, 165 px past its last — the first is
    /// some 1 690 px west of the arena plate, the second east of that plate
    /// and of the bird it stands on). One
    /// answer for every ride of such a level — a ride the level opened and a
    /// ride the lion's own chain called are placed by the same lines, since
    /// the lines are about the level's ground, not about who boarded.
    ///
    /// FROM THE WEST END THE RIDE IS THE PLAYER'S: the picture has one
    /// thing to look at, this balloon (the user, 2026-12-08: "before
    /// volcanos with lava segment autoscroll level should stop", and "camera
    /// still autoscroll on vulcanos with lava segment", the second of those
    /// refusing a first reading that ended only the VIEW's pace and left the
    /// balloon driven). PAST THE EAST END THE LEVEL DRIVES AGAIN (the same
    /// day's next word: "next auto camera move should back after end of
    /// vulcanos with lava (vulcanos after boss fight)"). CITED, NOT DROPPED
    /// in both directions: the word that ended the drive at the arena
    /// ("since achive stage with volcanos throving lava auto camera move
    /// should be stopped and camera should follow controled baloon") stands
    /// for the band it describes, and `ride_drive` answers its arena half
    /// whatever this says — while the level's bird waits on his plate the
    /// view keeps the picture on the balloon. `[A_RIGHT_WUL]` and its
    /// `T=90` are the level's record and run unchanged for every key the
    /// player holds; what moves is who ASKS them.
    pub(super) fn whose_hands_his_ride_is_in(&mut self) -> bool {
        // THE ASK BELONGS TO A LEVEL THAT STATES THE BAND at all: a level
        // that places no lava-throwing volcano drives its whole sky, and
        // then nothing here changes what is held. Inside the band the ride
        // is the player's — whether the level opened it or his own chain
        // did, which is the same answer the band has always given.
        let Some(his_own_flight) = self.stands_in_his_levels_lava() else {
            return !self.ride_auto;
        };
        // THE CHANGE, not the state, is what the level says about: the flag
        // holds whose hands the ride is in, so a line is written once, at
        // the crossing.
        let driven_by_the_level = !his_own_flight;
        if driven_by_the_level != self.ride_auto {
            if his_own_flight {
                log::info!(
                    "the crown before the level's own volcanoes stands at x={:.0}: its drive ends here — the \
                     picture stays on this balloon and its four keys are the player's",
                    self.free_flight_from.unwrap_or_default()
                );
            } else {
                log::info!(
                    "the crown past the level's own lava stands at x={:.0}: its drive takes this balloon again — \
                     the view runs at its pace",
                    self.driven_again_from.unwrap_or_default()
                );
            }
        }
        self.ride_auto = driven_by_the_level;
        his_own_flight
    }

    /// `[A_FLY_WUL]` steered: which state the flight's OWN transitions
    /// open for the held keys is read off the flight's record in its own
    /// row order, and the state that opens runs with its `F` (the
    /// records write its magnitude unsigned — `A_UP_WUL F=0,1000` pushes
    /// UP, the direction is the key that opened it) under its per-axis
    /// caps (`T=11,90` is what holds the drift while he climbs). The
    /// flight itself has `G=0,0`: the balloon neither falls nor slows on
    /// its own; the landing word — raised at the level's own ground and bird
    /// under this balloon (`ask_to_be_set_down`), and never at a health
    /// balloon's pop since the word of 2026-12-10 — is the way out of the
    /// sky.
    pub(super) fn ride_fly(&mut self, records: &BalloonRide, input: &StepInput, terrain: &Terrain, world_width: f32) {
        // The arena's claim on this balloon's x, read once: `(the place it
        // is taken to and set down at, the line it does not cross back
        // over)`. It decides two things below — whether nothing-held is
        // `[A_RIGHT_WUL]`, and where the x ends up.
        let arena = self.arena_claims_his_ride();
        // WHOSE HANDS THE RIDE IS IN, asked at the top of every flight
        // tick: the level's `[A_RIGHT_WUL]` up to the west end of the
        // ground its own lava stands on, this balloon's own player between
        // those two ends, the level's again past its east end. The answer
        // is kept on the ride itself (`ride_auto`), which is what the
        // steering below and `ride_drive` both read.
        self.whose_hands_his_ride_is_in();
        // Short of the place the arena set down at, the ride is still
        // driven there by its own record's forward state; at it, the drive
        // answers `K_FWD` with nothing.
        let driven_to_the_arena = arena.is_some_and(|(begin, _)| self.centre < begin);
        if self.landing_asked {
            log::info!("the popped balloon's word lands him: {}", records.land.state);
            self.ride_steer = None;
            self.ride_bored = None;
            self.ride = Some(Ride::Landing);
            return;
        }
        // THE WAIT OF A PILOT WHO ANSWERS NOTHING, then the keys: while
        // the wait runs they belong to `step_bored_wait`, which knows
        // which of its states honour them (`ride_wait_clock`).
        self.ride_wait_clock(records, input);
        let mut asked: Option<(RideSteer, &StateTimeline)> = None;
        if self.ride_bored.is_none() {
            for (_, _, cond) in records.fly.transitions.iter() {
                let held = match cond.as_str() {
                    "K_UP" => input.up,
                    "K_DOWN" => input.down,
                    // THE BALLOON STEERS ALL FOUR WAYS (the user,
                    // 2026-12-07: "change make possible to move baloon in
                    // all direction during camera move … camera should move
                    // forward in own pace and meantime should be possible
                    // move baloon independly"). CITED, NOT DROPPED: this
                    // stage's first law closed these two gates — "balloon
                    // should go forward without pressing button, only
                    // possible is controlling up and down" (2026-12-07) —
                    // and the forward half of that still holds, unchanged:
                    // nothing held IS `[A_RIGHT_WUL]`, below. What moved is
                    // who carries the forward pace: it is the VIEW that runs
                    // at the ride record's own pace now
                    // (`follow::FollowCam::set_levels_drive`), so the ride's
                    // own horizontal keys are the player's again.
                    "K_FWD" => input.push > 0,
                    "K_BKWD" => input.push < 0,
                    _ => false,
                };
                if held {
                    asked = records.steer_for_word(cond);
                    if asked.is_some() {
                        break;
                    }
                }
            }
        }
        // While the wait runs, `asked` stays none: the keys were answered
        // by `step_bored_wait` above, and the flight below is flown with
        // nothing held — a ride the level drives keeps its drive, and a
        // ride the player holds nothing for keeps its standstill clamp.
        let (which, state) = match asked {
            Some((which, state)) => {
                self.ride_steer = Some(which);
                (Some(which), state)
            }
            // Nothing held on a driven ride IS `[A_RIGHT_WUL]`: the
            // engine asks the state the record reserves for `K_FWD`, so
            // the art, the `F=1000,0` and the cap all stay the
            // record's — only the raiser of the word is the engine
            // (`open_ride_in_air`, the user 2026-12-07: "balloon should
            // go forward without pressing button"). The arena is the one
            // place that word is bounded: the engine raises it only until
            // the balloon has reached the beginning of the ground the
            // level's own bird waits on, and not past it (see the hold
            // below and `ride_drive`).
            None if self.ride_auto && (!arena.is_some() || driven_to_the_arena) => {
                self.ride_steer = Some(RideSteer::Right);
                (Some(RideSteer::Right), &records.steer_right)
            }
            None => {
                self.ride_steer = None;
                (None, &records.fly)
            }
        };
        let (accel, cap, gravity) =
            state.physics.as_ref().map_or(([0.0; 2], [0.0; 2], [0.0; 2]), |ph| (ph.accel, ph.cap, ph.gravity));
        let push = accel[0].abs().max(accel[1].abs());
        let (mut push_x, push_y) = match which {
            Some(RideSteer::Up) => (0.0, -push),
            Some(RideSteer::Down) => (0.0, push),
            Some(RideSteer::Left) => (-push, 0.0),
            Some(RideSteer::Right) => (push, 0.0),
            None => (0.0, 0.0),
        };
        let (mut cap_x, mut cap_y) = self.caps_his_own_keys_ask(which, input, cap);
        // THE DRIVE IS KEPT IN TWO CASES AND ONLY TWO: the level's own sky,
        // where nothing the player asked of x answers it, and a ride the
        // ARENA is still bringing to the beginning of the ground its own
        // bird waits on — that one is what lands him at the place the level
        // stood its crown on, and it is the level's drive, not the balloon's
        // own drift, that carries him there (the twentieth and thirteenth
        // words, 2026-12-07/08; `hold_his_ride_at_the_arena` pins the balloon
        // at that beginning). At the beginning there is no drive to keep —
        // the hold below pins the balloon there, and a body the level holds
        // has no drive in it (the code above already answers `K_FWD` with
        // nothing; this is the same answer, not a second one). A ride in the
        // player's own hands between the ends of the level's lava band keeps
        // nothing of it.
        let driven_now = (arena.is_none() && self.ride_auto) || (arena.is_some() && driven_to_the_arena);
        if driven_now && !matches!(which, Some(RideSteer::Right) | Some(RideSteer::Left)) {
            // A driven climb or dive keeps its drive: the vertical
            // state's own `T` caps the rise, and the forward line stays
            // `[A_RIGHT_WUL]`'s `F` under its own `T` — the numbers are
            // the records' to the digit. CITED, NOT DROPPED: this is
            // where "the player has one axis, the level keeps the other"
            // lived (2026-12-07, the same word that opened the ride);
            // the level keeps its axis now, and it is the VIEW that
            // carries the pace (`follow::FollowCam::set_levels_drive`),
            // so a
            // player who takes the horizontal key takes it for real and
            // is not answered by the drive pushing back.
            if let Some(ph) = records.steer_right.physics.as_ref().copied() {
                push_x = ph.accel[0] + ph.gravity[0];
                cap_x = cap_x.max(ph.cap[0].abs());
            }
        }
        // NOTHING HELD IN A SKY THE LEVEL IS NOT DRIVING STANDS THE BALLOON.
        // His flight state carries `cap=(90,90)` under `F=(0,0)` and `G=0,0`
        // — the record's letter for a ride no key asks: no thrust, no fall,
        // and whatever forward speed it already had kept. So a ride the level
        // had been driving sailed on at the level's own 90 px/s after its
        // drive ended at the lava band, and the view that follows the balloon
        // ran at that pace with nothing touched at the controls: the picture
        // changed not at all at the line. The word at that picture outranks
        // the letter here (2026-12-08: "still camera auto scrolling after
        // reach vulcanos with lava", said after that drive was ended there) —
        // a ride the player holds nothing for, in a sky the level is not
        // driving and no arena is bringing, stands in the sky, and only his
        // own keys start it again. CITED, NOT DROPPED: `G=0,0` keeps the ride
        // the level drives, and keeps this balloon's vertical axis — no key
        // asked, no fall and no sink, the record's and untouched; what this
        // takes is the FORWARD drift of a ride that is the player's own, the
        // one thing in that sky that can move the picture. The record's cap
        // stays the cap of every state it is written for: a held key, a
        // driven ride, an arena's bringing — this is a clamp of 0 on the one
        // case above, asked at the same place the drive is answered.
        // AND THE SAME LAW AXIS BY AXIS (the user, 2026-12-09: "i meaning
        // when i stop pressing key baloon moves up and down after press"):
        // one press is not a held key, and a ride the player has let go of
        // stands on the axis he let go of — so the clamp is asked of each
        // axis by that axis's own keys, not of the whole ride by the state
        // one of them opened. A held forward key leaving a vertical speed
        // behind is the same hole as a held UP leaving a forward one, and it
        // is the same one-line answer.
        if !self.ride_auto && arena.is_none() {
            if input.push == 0 {
                cap_x = 0.0;
            }
            if !input.up && !input.down {
                cap_y = 0.0;
            }
        }
        self.speed_across = (-cap_x).max(self.speed_across + (push_x + gravity[0]) * PHYS_DT).min(cap_x);
        self.speed_down = (-cap_y).max(self.speed_down + (push_y + gravity[1]) * PHYS_DT).min(cap_y);
        self.centre = (self.centre + self.speed_across * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        self.foot_line += self.speed_down * PHYS_DT;
        self.hold_his_ride_under_the_sky();
        self.hold_his_ride_on_his_levels_ground(terrain);
    }

    /// The clock the flight's own `A_FLY_WUL(1)=AC_TIME` edge runs by,
    /// advanced one tick (the word of 2026-12-11: "uj06 animation should
    /// show up when lion is not pressing keys for a while"). Counted at
    /// the controls, not by what moves the picture: a pilot who answers
    /// nothing for `RIDE_IDLE_WAIT_SECONDS` opens the wait even on a ride
    /// the LEVEL drives — what the edge asks is whether the PLAYER
    /// answers. While a wait runs its ticks belong to `step_bored_wait`;
    /// `ride_fly` then flies the body exactly as a flight with no key
    /// held, and a ride the level drives keeps its drive.
    fn ride_wait_clock(&mut self, records: &BalloonRide, input: &StepInput) {
        if self.ride_bored.is_some() {
            self.step_bored_wait(records, input);
        } else if asked_to_go(input) {
            self.ride_idle_for = 0.0;
        } else {
            self.ride_idle_for += PHYS_DT;
            if self.ride_idle_for >= RIDE_IDLE_WAIT_SECONDS
                && let Some(bored) = records.bored.as_ref()
            {
                self.start_bored_wait(bored);
            }
        }
    }

    /// Open the flight's own wait: `[A_BORING]`, its rows, once. Said
    /// out loud at `info` because a wait that starts with nobody seeing
    /// it is indistinguishable from one that never was — and the accept
    /// anchors read these lines.
    pub(super) fn start_bored_wait(&mut self, bored: &BoredWait) {
        self.ride_bored_shown += 1;
        self.ride_bored = Some(Bored::Entering { left: rows::row_clock_ticks(&bored.entry).max(1) });
        self.ride_steer = None;
        log::info!(
            "the ride has answered no key for {:.0} s: his own wait opens on {}",
            RIDE_IDLE_WAIT_SECONDS,
            bored.entry.state
        );
    }

    /// ANYTHING BUT THE FLIGHT ENDS THE WAIT: the picture belongs to the
    /// new state from its first tick, and the wait's clock starts again
    /// at the next flight. Asked by the ride's step (its own phase read
    /// there), kept here beside the wait it answers.
    fn ends_the_bored_wait(&mut self, phase: Ride) {
        if !matches!(phase, Ride::Flying) {
            self.ride_bored = None;
            self.ride_idle_for = 0.0;
        }
    }

    /// Walk the wait one physics tick: rows counted at their own
    /// milliseconds, the hand-offs raised where the record puts them,
    /// and the player's key honoured exactly where the state writes an
    /// edge for it. THE WAIT ENDS WHEN THE PLAYER ASKS — the
    /// playability law the Walkman's `[A_BORRING]` already states for its
    /// `|K_ANY` — and this level's chain says where that word is written
    /// and where it is not: `[A_BORING1]` and `[A_BOR_HUS]` answer
    /// `|K_ANY`, `[A_BORING2]` answers the four direction words with the
    /// ride states they name, and `[A_BOR_1]` writes no key at all, so
    /// its four and a half seconds are not interruptible and the record
    /// is cited saying so. `[A_BOR_HUS]` writes its way on to
    /// `[A_BOR_END]` on `|K_ANY` and on no other word, and it writes no
    /// length after its rows: held forever at its last frame it would
    /// trap the pilot in a pose the level gave no end to, so its rows
    /// running out raises that same edge — the `AC_TIME` reading this
    /// engine keeps everywhere (§Row grammar: a state's own clock),
    /// cited at the edge rather than dropped.
    ///
    /// The two branch words the entry writes — `A_BORING1(1)=K_GEN1`,
    /// `A_BORING2(1)=K_GEN2` — name no raiser, so raising them is the
    /// engine's: it alternates. Both waits are the record's, neither is
    /// its favourite, and a fixed order is no coin at all — it also keeps
    /// one `--script` run identical to itself, which the first number
    /// drawn by chance would not. The first wait a ride opens is the
    /// `K_GEN2` one, `[A_BORING2]` on `uj06`: it is the animation the
    /// word of 2026-12-11 asked for, and it ends by its own rows, so a
    /// player who does nothing sees it and gets the balloon back.
    pub(super) fn step_bored_wait(&mut self, records: &BalloonRide, input: &StepInput) {
        let Some(bored) = records.bored.as_ref() else {
            self.ride_bored = None;
            return;
        };
        let Some(phase) = self.ride_bored else {
            return;
        };
        let current = match phase {
            Bored::Entering { .. } => &bored.entry,
            Bored::Waiting { branch, at, .. } => &bored.branches[branch][at],
        };
        // A key, at the state that is running: its OWN edges decide.
        if asked_to_go(input) {
            // A direction word named by this state leads to the ride
            // state it names: end the wait and the flight's own scan,
            // still this tick, opens that very state with that very key.
            let rides_key = (input.push > 0 && current.transitions.iter().any(|(_, _, c)| c == "K_FWD"))
                || (input.push < 0 && current.transitions.iter().any(|(_, _, c)| c == "K_BKWD"))
                || (input.up && current.transitions.iter().any(|(_, _, c)| c == "K_UP"))
                || (input.down && current.transitions.iter().any(|(_, _, c)| c == "K_DOWN"));
            if rides_key {
                self.end_bored_wait(&format!("his {} opens the ride state its record names", current.state));
                return;
            }
            // `|K_ANY`: the walkman's reading, any key this engine has.
            if let Some((to, _, _)) = current.transitions.iter().find(|(_, _, c)| c == "|K_ANY") {
                if to == &records.fly.state {
                    self.end_bored_wait(&format!("{} ends at any key", current.state));
                    return;
                }
                // The edge leads on inside the wait — `[A_BOR_HUS]` to
                // its `[A_BOR_END]`. Follow it now.
                if let Bored::Waiting { branch, .. } = phase
                    && let Some(at) = bored.branches[branch].iter().position(|s| &s.state == to)
                {
                    self.ride_bored = Some(Bored::Waiting {
                        branch,
                        at,
                        left: rows::row_clock_ticks(&bored.branches[branch][at]).max(1),
                    });
                    log::info!("any key hands his wait on: {}", to);
                    return;
                }
            }
            // This state writes no word for any key — `[A_BOR_1]` is the
            // one of this set. It runs on; the record says so.
        }
        match phase {
            Bored::Entering { left } => {
                if left > 1 {
                    self.ride_bored = Some(Bored::Entering { left: left - 1 });
                    return;
                }
                let branch = if self.ride_bored_shown % 2 == 1 { 1 } else { 0 };
                let head = &bored.branches[branch][0];
                self.ride_bored = Some(Bored::Waiting { branch, at: 0, left: rows::row_clock_ticks(head).max(1) });
                log::info!("his wait goes on: {}", head.state);
            }
            Bored::Waiting { branch, at, left } => {
                if left > 1 {
                    self.ride_bored = Some(Bored::Waiting { branch, at, left: left - 1 });
                    return;
                }
                let next = bored.branches[branch].get(at + 1);
                match next {
                    Some(next) => {
                        self.ride_bored =
                            Some(Bored::Waiting { branch, at: at + 1, left: rows::row_clock_ticks(next).max(1) });
                        log::info!("his wait hands on: {}", next.state);
                    }
                    None => {
                        self.end_bored_wait(&format!("{}.{} runs its rows out", current.state, "(1)=AC_BREAK_NEXT"))
                    }
                }
            }
        }
    }

    /// Back to the flight, with the wait's clock starting again. Said
    /// out loud, like its start: the pair of lines is what the anchors
    /// and the ear have to go on.
    fn end_bored_wait(&mut self, why: &str) {
        if self.ride_bored.take().is_some() {
            self.ride_idle_for = 0.0;
            self.ride_steer = None;
            log::info!("the wait ends: {why}");
        }
    }

    /// THE SKY HAS A FLOOR AS WELL AS ITS CEILING (the user, 2026-12-10:
    /// "it is possible to fly below map"). Measured on the shipped level
    /// before this word, with the probe
    /// `lion::tests::the_floor_under_a_ride_and_the_distance_a_held_down_
    /// key_gives_it`: a held DOWN key carried the balloon from its own
    /// line at y=210 to y=1 094 in ten seconds — through the bottom of the
    /// picture the level frames (y=400) at 2.2 s, and through the level's
    /// own ground (which stands at y=339…399 under every sampled column of
    /// this level but one) as if that ground were paint, until the level's
    /// own death line at y=900 answered it. THE FLOOR IS THE LEVEL'S, not
    /// a number of this engine's: it is the SURFACE OF ITS OWN COLUMN —
    /// the same `surface_below` query `Ride::Landing` and
    /// `[A_START_LAD1]`'s descent already ask, made from the top of the
    /// sky the ride is let into, so it answers the HIGHEST ground of that
    /// column and the balloon never flies inside a hill — AND the
    /// FRAME'S OWN BOTTOM (`world_size.h`, carried by the terrain built
    /// from it) less the bird-free edge band `creatures::FLOCK_EDGE_
    /// BUFFER_PX`: the
    /// exact sky every drawn flight line of this level is already clamped
    /// inside (`Creature::band_for_line`, the user's own "there should be
    /// some buffer on bottom and on top of level without birds 40px"). The
    /// second line is not decoration: this level's ground runs out for a
    /// few dozen px near x=4 530, where its plates step down, and a ride
    /// over a gap has no surface to stand on — the frame is what keeps it
    /// in the picture. Asked of the flight only: the descent, the set-down
    /// and the mooring keep their own lines, the arena's mooring at y=210
    /// above this level's ground at y=339 exactly as §THE ARENA IS THE
    /// PLATE THE LEVEL LAID UNDER HIS STONE states. CITED, NOT DROPPED:
    /// this clamps the rider's LINE, not the whole balloon — the birds are
    /// clamped whole-body and this body is not, because the level itself
    /// places its balloon with its ladder drawn down through the ground it
    /// moors it over, so art past the frame's bottom is the level's own
    /// picture and what must not leave the frame is the body the player
    /// steers. And every state keeps its own `F`/`T`: this is a clamp at
    /// the level's surface, not a slower descent.
    fn hold_his_ride_on_his_levels_ground(&mut self, terrain: &Terrain) {
        let mut floor = terrain.world_bottom() - self.props.flock_edge_buffer_px;
        if let Some((_, under)) = terrain.surface_below(self.centre, self.props.flock_edge_buffer_px, f32::MAX) {
            floor = floor.min(under);
        }
        if self.foot_line > floor {
            self.foot_line = floor;
            self.speed_down = self.speed_down.min(0.0);
        }
    }

    /// THE CAPS HIS OWN KEYS ASK FOR, on both axes. A HELD forward key is
    /// worth more than the drive: the record's own `T=90` caps the state —
    /// the drive's pace and the view's pace both stay that — and only a key
    /// the PLAYER holds rises above it, because otherwise pressing the key
    /// that opens the state the engine already runs for free is worth 0 px
    /// on screen (the user, 2026-12-08: "when i trying press button to move
    /// forward ballon not run forward, it is only 'pushed' by moving edge of
    /// screen"). THE SAME ASK ON THE OTHER AXIS (the twenty-seventh word,
    /// the same day: "should be possible to faster move up and down"): the
    /// steer states run `F=(0,1000)` under `T=(·,90)`, which reaches its cap
    /// in a tenth of a second, so the only thing a held Up or Down key owned
    /// was that 90 px/s wall. This engine's answer is its own forward law,
    /// mirrored — a key the PLAYER holds rises above its state's cap by the
    /// named `RIDE_VERTICAL_BOOST_PX`. CITED, NOT DROPPED: `T=90` stays the
    /// cap of the STATES themselves — a driven climb, a dive, anything the
    /// level asks of them — and an unheld ride keeps it; only the held key
    /// pays for more, and the pin
    /// `the_rides_keys_answer_with_the_records_own_thrust_and_caps` asks
    /// those numbers with both properties at 0.
    fn caps_his_own_keys_ask(&self, which: Option<RideSteer>, input: &StepInput, cap: [f32; 2]) -> (f32, f32) {
        let (mut cap_x, mut cap_y) = (cap[0].abs(), cap[1].abs());
        if matches!(which, Some(RideSteer::Right)) && input.push > 0 {
            cap_x += self.props.ride_forward_boost_px;
        }
        if matches!(which, Some(RideSteer::Up | RideSteer::Down)) {
            cap_y += self.props.ride_vertical_boost_px;
        }
        (cap_x, cap_y)
    }

    /// THE ROOF IS THE LEVEL'S OWN (`ran.suf` = `20,100,28800`, the
    /// RAN.01 census answer 5): the ride's top edge asks the BODY
    /// BAND against the ceiling line, as `wall_ahead` asks the band
    /// against a side wall. The side faces are the world's own; the
    /// interior walls are not asked here — the answer's roof is the
    /// one the level wrote for the air, and the ground below is the
    /// one the landing asks for.
    /// AND THE SKY HAS THIS ENGINE'S OWN CEILING (the twenty-eighth
    /// word, 2026-12-08: "mayby it is possible to fly higher and
    /// extend up spawn area of birds?"). The height is not invented:
    /// it is the sky the level already frames for its own birds — the
    /// whole picture less the bird-free edge band
    /// (`self.props.flock_edge_buffer_px`,
    /// the same band `Creature::band_for_line` clamps every drawn
    /// flight line into since the twentieth word, and for the same
    /// reason: the level frames a whole body). The flock's spawn area
    /// always reached this sky; only the rider could not, because a
    /// painted line held him below it. CITED, NOT DROPPED: RAN.01's
    /// `ran.suf` writes `20,100,28800`, a ceiling at y=100 — 60 px
    /// below that edge. It stays as paint, and it stays in the records
    /// the ride is handed; what this word refuses is a level's line
    /// holding the rider below the sky his own stream of birds flies,
    /// so the line is asked at no lower than the edge. A line ABOVE
    /// the edge is moot rather than respected — nothing this game
    /// frames, no bird and no rider, flies outside the band.
    fn hold_his_ride_under_the_sky(&mut self) {
        let sky_top = self.props.flock_edge_buffer_px;
        for (left, right, top) in self.ride_roof.clone() {
            let top = top.min(sky_top);
            if self.centre > left && self.centre < right && self.foot_line - BODY_TOP < top {
                self.foot_line = top + BODY_TOP;
                self.speed_down = self.speed_down.max(0.0);
            }
        }
        if self.foot_line - BODY_TOP < sky_top {
            self.foot_line = sky_top + BODY_TOP;
            self.speed_down = self.speed_down.max(0.0);
        }
    }

    /// THE ARENA TAKES THE RIDE TO THE BEGINNING OF ITS OWN GROUND AND
    /// KEEPS HIM THERE. Not a wall asked of his body: the arena's
    /// beginning is a place the level authored, and what it asks is where
    /// the lion is let out. A ride the LEVEL drove is carried there by its
    /// own forward state (`A_RIGHT_WUL`, in `ride_fly`), held at it when
    /// it arrives, and never let back past the ground the arena stands on
    /// — one line for "with no possibility of go back" and "should at
    /// begining of platfrom" (the user, 2026-12-08), because both name
    /// the same place. Asked of EVERY phase of the ride, the descent and
    /// the set-down included: `[A_RIGHT_WUL]`'s own `T=90` is still in
    /// `speed_across` when `[A_START_LAD1]` begins, and a body carried
    /// down at 90 px/s walks 178 px forward before it touches the ground —
    /// which is the lion coming out in the middle of the platform, not at
    /// its beginning. CITED, NOT DROPPED: his flight's states still move
    /// him on every axis the keys open and with their own `F`/`T`; the
    /// claim is on the x the arena owns, nothing else, and the descent
    /// stays `[A_START_LAD1]`'s own force (`ask_to_be_set_down`, then
    /// `ride_land`). A ride the lion called at a turned crown is not
    /// claimed: the arena's claim is on the ride the LEVEL opened into it —
    /// asked of that, not of who is driving it, because the level may have
    /// handed its own ride to the player on the way (`free_flight_from`,
    /// `ride_fly`) and the ground it belongs to does not change.
    fn hold_his_ride_at_the_arena(&mut self) {
        let (Some((begin, west)), true) = (self.arena_claims_his_ride(), self.ride_of_the_level) else {
            return;
        };
        if self.centre > begin {
            self.centre = begin;
            self.speed_across = 0.0;
        } else if self.centre < west {
            self.centre = west;
            self.speed_across = 0.0;
        }
    }

    /// The line this arena moors its own balloon at, when it moors one
    /// over its own plate AND this is the ride the LEVEL opened into that
    /// sky — the same pairing `hold_his_ride_at_the_arena` asks before it
    /// claims his place. A balloon the lion called at a turned crown
    /// answers nothing here: the chain it ends is the popped one's, on the
    /// ground it was called at.
    fn levels_moor_line(&self) -> Option<f32> {
        self.ride_of_the_level.then(|| self.arena.and_then(|arena| arena.moor_line)).flatten()
    }

    /// THE LINE THE LEVEL'S OWN BALLOON STANDS AT, whichever chain brought
    /// him to it. Where `levels_moor_line` asks which ride the level
    /// opened into its sky — the set-down's question, the fortieth word's
    /// flag — this asks only whether this level moors a balloon over the
    /// plate it fights its bird on, because a moored balloon is moored:
    /// the forty-second word (2026-12-09) asks him to BOARD the balloon
    /// that stands in the air, after his stage is over
    /// ("…baloon not parked in air during animation"), and the level states
    /// that air by the same `BAL` placement — `Arena::moor_line`, its own
    /// `y`. A level that moors nothing over its plate answers nothing, and
    /// the boarding keeps the picture box's foot exactly as it always did.
    fn balloon_mooring_line(&self) -> Option<f32> {
        self.arena.and_then(|arena| arena.moor_line)
    }

    /// THE PLACE HIS LEVEL MOORS THE BALLOON HIS OWN CHAIN WALKS TO —
    /// the `lions_own` placement's own anchor point, taken from the ride's
    /// records when the chain opens (`BalloonRide::moor`; the arena answers
    /// the same placement as `moor_line`). The arena
    /// answers it only while the level's bird holds his stage, because that
    /// is what an arena is; and his chain walks back to that balloon AFTER
    /// the stage, where the arena says nothing at all. Measured at RAN.01
    /// (the forty-third word, 2026-12-09): the boarding chain ran its 46 rows
    /// with no mooring told, and its last word stood him at the foot of the
    /// picture — y=314, 104 px below the line the same rows had just drawn
    /// his balloon at — "baloon with lion when controls back is on the
    /// ground, not in place where animation was finished".
    pub(crate) fn his_balloons_moor(&self) -> Option<(f32, f32)> {
        self.ride_moor
    }

    /// THE SAME CLAIM, ON THE LINE: when this arena moors its own balloon
    /// over its own plate (`Arena::moor_line`), the ride is brought to
    /// that line. LIFTING ONLY: bringing a descent down to the line is
    /// `[A_START_LAD1]`'s own `G=0,200` under its own `T=90,90`, which is
    /// the state the record wrote for exactly that (`ride_land`); this
    /// only ever raises a ride that came to its arena BELOW the line its
    /// own level stands its balloon at, and does it at that same stated
    /// pace — `[A_FLY_WUL]` and `[A_START_LAD1]` write the same `T=90,90`,
    /// read from the record, never a number this engine keeps. A level
    /// that moors nothing lifts nothing.
    ///
    /// WHY THE RIDE IS HELD AND NOT SETTLED (the user, 2026-12-09:
    /// "baloon should stay in air"): the level's own balloon picture at
    /// this plate is that placement, and his ride's set-down art is the
    /// same 62×206 sheet at the same anchor row — the engine hides the
    /// placement while he rides and hands it back at the end of his chain
    /// (`lib::answer_the_mounts_picture`), so one line for both, or the
    /// balloon visibly moves at the hand-back. Holding it is also what the
    /// record's own set-down asks: `[A_LADOW]` writes `F=0,0 G=0,0`, no
    /// motion at all, and its frames carry the ladder down by themselves
    /// (`Ride::GettingOff`).
    fn hold_his_ride_at_the_mooring(&mut self, records: &BalloonRide) {
        let Some(line) = self.levels_moor_line() else { return };
        if self.foot_line <= line {
            return;
        }
        let pace = records.fly.physics.as_ref().map_or(0.0, |ph| ph.cap[1].max(0.0));
        let step = pace * PHYS_DT;
        self.foot_line = if self.foot_line - line <= step { line } else { self.foot_line - step };
        self.speed_down = 0.0;
    }

    /// Whether the ride is standing at its level's mooring this tick —
    /// the answer that ends `[A_START_LAD1]` where a mooring is told, in
    /// place of the ground (`ride_land`). Exact, because `ride_land`
    /// meets the line exactly.
    fn at_his_levels_mooring(&self) -> bool {
        self.levels_moor_line().is_some_and(|line| (self.foot_line - line).abs() < 0.001)
    }

    /// THE CHAIN ENDS WITH HIM STANDING: `[A_LADOW]`'s last row draws him
    /// at the foot of his own ladder, so the body goes to the level's
    /// ground the ladder is reaching — the plate `ran.blk` lays at y=339.
    /// How far the ladder reaches is the level's own answer when one is
    /// told (`Arena::ground_line`); with no arena, it is the same reach
    /// that ends a ride at level ground anywhere else in this game
    /// (`props.ride_ground_reach_px`). The stand's own `[A_STAY]` writes
    /// `G=0,0`, no falling in it, so this is the one place the descent can
    /// be finished: a body left at the mooring would stand there in the
    /// air for the rest of the level. A body the ground already holds is
    /// left exactly where it is, and a body over no ground at all is left
    /// to fall the way the stand itself falls.
    fn stand_at_the_ground_his_ladder_feet_reach(&mut self, terrain: &Terrain) {
        if self.grounding.is_some() {
            return;
        }
        let down_to = self.arena.map_or(self.foot_line + self.props.ride_ground_reach_px, |arena| arena.ground_line);
        let Some((surface, line)) = terrain.surface_below(self.centre, self.foot_line - 0.01, down_to) else {
            return;
        };
        self.foot_line = line;
        self.speed_down = 0.0;
        self.grounding = Some(surface);
    }

    /// `[A_START_LAD1]`: `G=0,200` under its own cap, and its
    /// `(1)=K_GEN2` row asks the landing word again — the ask must
    /// still stand when the descent ends. The word goes at
    /// `[A_LADOW]`, which ends `unlock,ldir`: he is down and out.
    ///
    /// WHERE THE DESCENT ENDS IS WHERE HIS LEVEL MOORS THAT BALLOON (the
    /// user, 2026-12-09, at RAN.01's boss: "currently baloon first land
    /// on groud and when lion throw ladder baloon rises, baloon should
    /// stay in air and ladder should reach ground"). Measured before this
    /// law: the chain let `[A_START_LAD1]` carry the body to the plate at
    /// y=339, and `[A_LADOW]`'s frames are drawn at the body's anchor, so
    /// the balloon's own art stood ON the rock — its ladder rows drawn
    /// under the ground — and at the last row the level's OWN moored
    /// balloon (`BAL_RAN` at (14 520,210), which `lib::answer_the_mounts_-
    /// picture` has been hiding since he boarded) came back 129 px higher:
    /// the balloon landing, then rising, exactly as the word says. So the
    /// descent ends at `Arena::moor_line`, the line that placement states,
    /// and the set-down runs there: `[A_LADOW]`'s frames keep their anchor
    /// at row 105 while their height grows from 107 to 206 — the record's
    /// own picture is the ladder going down to the level's ground and the
    /// lion coming down it, the balloon never moving. CITED, NOT DROPPED:
    /// `G=0,200` still brings him down, its `T=90,90` still caps that
    /// descent, and `(1)=K_GEN2` still re-asks the word; a set-down with
    /// no mooring told — a balloon that popped anywhere else in the level,
    /// a level that moors nothing at its arena — ends at the ground as it
    /// always did, which is what the chain's own test pins. The level's
    /// own moored art reaches y=312 and its `ran.blk` plate stands at
    /// y=339, 27 px below its ladder's foot: that gap is the level's own
    /// drawing, and this engine keeps the level's line for the balloon and
    /// the level's ground for the body (`stand_at_the_ground_his_ladder_-
    /// feet_reach`), which is the reading that leaves neither of them in
    /// the wrong place.
    fn ride_land(&mut self, records: &BalloonRide, input: &StepInput, terrain: &Terrain, world_width: f32) {
        let (push, cap_x, cap_y) = records
            .land
            .physics
            .as_ref()
            .map_or((0.0, 0.0, 0.0), |ph| (ph.gravity[1].max(0.0), ph.cap[0].max(0.0), ph.cap[1].max(0.0)));
        self.speed_down = (self.speed_down + push * PHYS_DT).min(cap_y);
        self.speed_across = (-cap_x).max(self.speed_across).min(cap_x);
        let above = self.levels_moor_line().is_some_and(|line| self.foot_line < line);
        self.step_move(terrain, world_width);
        if let Some(line) = self.levels_moor_line() {
            if above && self.foot_line >= line {
                // THE LINE IS MET, NEVER PASSED: `[A_START_LAD1]`'s own
                // descent crossed it on this tick, so it is met exactly —
                // which is what answers the state here (`at_his_levels_
                // mooring`), in place of the ground.
                self.foot_line = line;
                self.speed_down = 0.0;
            } else {
                // …and a ride that came to its arena BELOW its level's
                // balloon is raised to its mooring at the ride's own pace
                // before the ladder is asked to go down.
                self.hold_his_ride_at_the_mooring(records);
            }
        }
        let moored = self.at_his_levels_mooring();
        // WHERE A MOORING IS TOLD, THE MOORING IS THE ANSWER — a ride that
        // was flown down onto its own deck is lifted back to it
        // (`hold_his_ride_at_the_mooring`) before its ladder is asked to go
        // down, so the balloon is never set on the rock at the plate its own
        // level stands it at. Everywhere else the ground answers, as it
        // always did.
        let answered = if self.levels_moor_line().is_some() { moored } else { self.grounded() };
        if answered && self.landing_asked {
            self.landing_asked = false;
            self.speed_across = 0.0;
            self.speed_down = 0.0;
            log::info!(
                "{}: {}",
                if moored {
                    "the level's own balloon stands over this plate: the ride is set down AT its mooring and its ladder goes down to the ground"
                } else {
                    "the ground answers and he steps out"
                },
                records.set_down.state
            );
            // ITS ROWS AT THE CLOCK EVERY OTHER AUTHORED STATE HERE RUNS
            // AT. `[A_LADOW]` writes 46 rows of 400 ms — 18.4 s at the
            // face value — and this engine runs them at `TIME_FEED_SCALE`,
            // the ÷4 the `.MOV` row grammar is written at (rows.rs §the
            // two feeds), the same reading `look_tempo` gives the look
            // gestures after the same complaint about the same feel. CITED,
            // NOT DROPPED: every row still runs, in order, once; the state
            // and its art still end on the same tick. The word is the
            // forty-first (2026-12-09): "at begining of boss fight
            // animation of lion that leaving baloon jest to slow".
            self.ride = Some(Ride::GettingOff {
                left: rows::state_ticks(&records.set_down, rows::TIME_FEED_SCALE).max(1),
                held: keys_verb(input),
            });
        }
    }

    /// THE ARENA HOLDS HIS WALK TO ITS TWO ENDS WHILE HIS STAGE RUNS
    /// (the thirtieth word, 2026-12-08: "movement area left and right
    /// should be limited during boss fight"). The arena's own law already
    /// says its limits are the two ends of the plate the level drew —
    /// the sixteenth word took the level's inner faces out and named
    /// exactly these ends instead, in the same words ("only limiting
    /// moving area"); the balloon has answered its claim since the
    /// thirteenth. What was missing was the lion's body on foot: while
    /// the stage waits or runs and his feet are on that plate, the ends
    /// answer his walk as standing faces answer any other — a body's
    /// half inside each end, speed to zero at the line, no pose asked
    /// (these are not the level's wall records; no `AC_BLOK` stands
    /// here). When the stage ends the arena is not told any more and
    /// the level's ground runs its own life again. A walk that meets one
    /// of these lines is at the line, exactly as a walk that meets a
    /// standing wall is at its face — never a refusal of the move.
    pub(super) fn held_to_his_arena(&mut self) {
        if let Some(arena) = self.arena.filter(|arena| arena.under_him) {
            let (west, east) = (arena.west + BODY_HALF, arena.east - BODY_HALF);
            if self.centre < west || self.centre > east {
                self.centre = self.centre.clamp(west, east);
                self.speed_across = 0.0;
            }
        }
    }
}

// ── The ride's answers to the rest of the game ────────────────────
// What the ride tells the others — the balloon asked for, the ride
// driven or owned by the level, the arena and free-flight tells, the
// playback and the signals taken up. Moved verbatim by the ride-
// accessors split (2026-12-12), same visibility as before; method
// names resolve through `Lion` itself, so no caller or path changed.
impl Lion {
    /// The turned crown asking HIS record: `call_balloon` opens the ride
    /// the level's lion states author (the RAN.01 census answer 5/6), and
    /// takes the kit the load read whole — a level whose lion writes no
    /// such chain has no kit, and no ride is invented. The ask comes from
    /// `combat::answer_the_crowns`: the same meet signal, asked of
    /// whoever's record listens. The chain may be called standing on the
    /// ground and never in the middle of another state — its first link
    /// is the STAND answering `K_GEN1`, so every state that is not the
    /// stand refuses it, exactly as `start_walkman` refuses; unlike the
    /// radio it does not ask him to be still, because the crown is
    /// reached mid-walk and the records raise it there.
    ///
    /// And it may be called AGAIN. The ride is a cycle, not a run: the
    /// stand `[A_STAY]` answers `A_MA_KORONE(1)=K_GEN1` with no gate and
    /// no counter, so it answers the meet every time the meet stands, and
    /// the chain it opens ends at that same stand — `[A_LADOW]`'s one
    /// transition is `A_STAY(1)=AC_BREAK_NEXT`. Nothing in `LEW.RAN`
    /// spends a balloon or the chain, and the recordings show the cycle
    /// the way the states write it: land, walk, fly again (the film
    /// reading, docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q2,
    /// 2026-12-07). What this engine read before — a `ride_used` flag,
    /// "the record places it once" — was its own, and no record was
    /// cited, because none says it.
    pub fn call_balloon(
        &mut self,
        kit: &BalloonRide,
        mount_box: (f32, f32, f32, f32),
        roof: &[(f32, f32, f32)],
    ) -> bool {
        if self.ride.is_some()
            || self.death_ticks > 0
            || self.departure_ticks > 0
            || self.departed
            || self.dive_ticks > 0
            || self.diving_out()
            || self.chisel_ticks > 0
            || self.hit_ticks > 0
            || self.fight_phase != 0
            || self.pry_ticks > 0
            || self.throwing()
            || self.climbing
            || self.wind_tool.is_some()
            || self.walkman.is_some()
            || !self.grounded()
        {
            return false;
        }
        let toward_left = (mount_box.0 + mount_box.2) * 0.5 < self.centre;
        self.ride_records = Some(kit.clone());
        self.ride_mount = Some(mount_box);
        self.ride_moor = kit.moor;
        self.ride_roof = roof.to_vec();
        self.landing_asked = false;
        self.ride_steer = None;
        self.ride_boarded = false;
        self.ride_auto = false;
        self.ride_of_the_level = false;
        self.ride_idle_for = 0.0;
        self.ride_bored = None;
        self.ride_bored_shown = 0;
        self.ride_owed = false;
        self.ride = Some(Ride::Wearing { left: rows::row_clock_ticks(&kit.wear).max(1), toward_left });
        // Standing still when the state opens, as every `_PR`-less
        // one-shot here is: the walk's own `G` puts the speed back.
        self.speed_across = 0.0;
        log::info!(
            "the turned crown asks his own record: {} puts it on and calls the balloon {}",
            kit.wear.state,
            if toward_left { "on his left" } else { "on his right" }
        );
        true
    }

    /// Open the level's ride IN THE AIR: the level itself puts him on
    /// his balloon at the spot its descriptor names, and the flight runs
    /// driven — STAGE ONE OF THE SKY (the user, 2026-12-07, at RAN.01:
    /// "balloon should go forward without pressing button, only possible
    /// is controlling up and down"). The record it overrules, cited and
    /// never dropped: RAN's own chain opens the ride at a turned crown,
    /// walked to at `A_GO_TO_BALON` (`G=400,0`), and §ON FILM Q1 first
    /// kept that opening at the spawn the descriptor states; the both
    /// recordings' first frames show the balloon aloft, and the user's
    /// word is the product law (playability over the literal reading,
    /// AGENTS.md invariants). Nothing here invents motion: the drive is
    /// `[A_RIGHT_WUL]`'s own `F=1000,0` under its own `T=90`, asked by
    /// the engine instead of `K_FWD`, and the roof, the corridor and the
    /// way down are the records' exactly as `call_balloon` runs them.
    /// The mount goes out of the world's picture on the first tick, as
    /// at a boarding (`take_ride_boarded`).
    pub fn open_ride_in_air(
        &mut self,
        kit: &BalloonRide,
        mount_box: Option<(f32, f32, f32, f32)>,
        roof: &[(f32, f32, f32)],
    ) {
        self.ride_records = Some(kit.clone());
        self.ride_mount = mount_box;
        self.ride_moor = kit.moor;
        self.ride_roof = roof.to_vec();
        self.landing_asked = false;
        self.ride_steer = None;
        self.ride_auto = true;
        self.ride_of_the_level = true;
        self.ride_idle_for = 0.0;
        self.ride_bored = None;
        self.ride_bored_shown = 0;
        self.ride_owed = false;
        // His balloon is drawn by HIS art from the first tick, exactly
        // as it is from the arrival hitch of a walked chain.
        self.ride_boarded = true;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        self.grounding = None;
        self.ride = Some(Ride::Flying);
        log::info!(
            "the level opens on his own balloon: {} runs driven, {} up and down steer him, and his one health stands at {}",
            kit.fly.state,
            kit.steer_up.state,
            self.energy as i64
        );
    }

    /// Whether the balloon ride is what carries him: the meet law of the
    /// balloons asks this (while riding, a balloon he reaches pops
    /// whatever his energy — a ride that cannot end is unplayable), and
    /// so does every reader that must not ask a riding lion to jump.
    pub fn riding(&self) -> bool {
        self.ride.is_some()
    }

    /// Whether the ride carrying him is one the LEVEL opened and drives —
    /// stage one of the sky (see `open_ride_in_air`). What that changes
    /// is who asks the forward word and what may end the ride: a driven
    /// ride ends at a spent life or the level's edge, never at a pickup it
    /// flies past.
    pub fn ride_driven(&self) -> bool {
        self.ride.is_some() && self.ride_auto
    }

    /// Whether the ride carrying him is the one the LEVEL opened in its own
    /// sky (`open_ride_in_air`) rather than a balloon he called at a turned
    /// crown — WHICH ride it is, for its whole life. Asked by the arena's
    /// claim, which is on that ride and not on any other, and named by the
    /// balloon meet when it refuses that meet's landing word, so the log
    /// says which ride the record is being refused at. (The meet used to
    /// branch on this and end only the called ride, on its record's
    /// `A_DEAD` word; the word of 2026-12-10 — "Never end the ride at a
    /// balloon" — made the meet one rule for both, and what ends either
    /// chain is the level's own: the plate, the crowns, the far face.) It
    /// is NOT [`Lion::ride_driven`]: since the volcano band
    /// hands the level's own ride to the player's keys
    /// (`whose_hands_his_ride_is_in`), that ride is not being driven inside
    /// the band, and the meet that read itself off the driving set a health
    /// balloon's ride down in the middle of the erupting volcanoes (the user,
    /// 2026-12-09: "i pressing key down to fly in direction of healt restore
    /// baloon, and after that lion go out") — the first of the two readings
    /// that word refused, and the second refused the rest of it. Pinned by
    /// `combat::tests::a_health_balloon_in_the_levels_free_sky_fills_and_the_ride_goes_on`.
    pub(crate) fn ride_is_the_levels_own(&self) -> bool {
        self.ride.is_some() && self.ride_of_the_level
    }

    /// What the level's own drive asks the VIEW to run at, while a drive
    /// the level opened is flying: the pace the ride's OWN record caps
    /// its forward state at — `[A_RIGHT_WUL]`'s `F=1000,0` under its
    /// `T=90` — and whether the level is holding the ride: a drive that
    /// is asked and answers with no forward speed is a drive against a
    /// face of the level's ground, and the view stops with it instead of
    /// pushing the ride through the rock (`follow::FollowCam::
    /// set_levels_drive`). A ride a crown called has no pace of its
    /// own — the player's keys run it and the view follows him there as
    /// it does on foot.
    pub fn ride_drive(&self) -> Option<(f32, bool)> {
        // THE MOUNT RIDE IS A DRIVE THE LEVEL HOLDS: it runs at the
        // engine's pace (`MOUNT_RIDE_SPEED`, its header carries the
        // citation) and never lets go, so the view carries it under
        // the same `RIDE_CARRY_VIEW` law the balloon's drive runs by
        // (`follow::FollowCam::set_levels_drive`, asked every frame
        // at `lib`'s one call).
        if self.mounted.is_some() {
            return Some((self.props.mount_ride_speed, true));
        }
        if !self.ride_auto || !matches!(self.ride, Some(Ride::Flying)) {
            return None;
        }
        // THE DRIVE ENDS WHERE THE LEVEL'S ARENA BEGINS. The level's own
        // bird waits on authored ground; the line that ground begins at is
        // the level's, and from there the picture has one thing to look at
        // — the balloon the player is steering (the user, 2026-12-08:
        // "since achive stage with volcanos throving lava auto camera move
        // should be stopped and camera should follow controled baloon").
        // CITED, NOT DROPPED: the drive is `[A_RIGHT_WUL]`'s own record,
        // and its rows run for a ride the arena has not taken; the arena
        // answers its `K_FWD` with nothing.
        if self.arena.is_some() {
            return None;
        }
        // …AND THE DRIVE ENDS AT THE CROWN THE LEVEL HANGS BEFORE ITS
        // VOLCANOES, one stage earlier than its arena, and starts again at
        // the crown it hangs past them: `whose_hands_his_ride_is_in` puts the
        // ride in the player's
        // hands between those two lines and back in the level's past them,
        // so `ride_auto` — and this answer — follow the band. The user asked
        // for exactly that picture (2026-12-08: "before volcanos with lava
        // segment autoscroll level should stop", and after a first reading
        // that stopped only at the arena: "camera still autoscroll on
        // vulcanos with lava segment"; and the same day for the far end:
        // "next auto camera move should back after end of vulcanos with
        // lava"). The lines are the level's own record —
        // `world::level_records::the_lava_bands_two_lines` reads them as the
        // crowns it hangs at the ends of that ground: RAN.01's `KORONA` at
        // x=12 760, 170 px before its first volcano machine, and its
        // `KORONA` at x=16 100, 165 px past its last (the user's next words
        // of the same sitting named those landmarks: "precisly after first
        // crown checkpoint after vulcans auto scroll should back", and "it
        // works in wrong place, to late, camera scroling now stop near to
        // baloon during vulcano eruption, should earlier, before checkpoint
        // crown").
        // CITED, NOT DROPPED: `[A_RIGHT_WUL]`'s rows run to the level's
        // own edge and are not touched here; what is taken is who ASKS
        // them. A held forward key is worth the drive again
        // (`RIDE_FORWARD_BOOST_PX`, this repository's fifteenth word), so
        // the band is crossed at the same pace — by the player.
        let pace = self.ride_records.as_ref()?.steer_right.physics.as_ref()?.cap[0].abs();
        Some((pace, self.speed_across == 0.0))
    }

    /// What the level's own bird's arena asks of this tick — said by the
    /// caller every tick, which is the only party that can know it: it is
    /// which animal of the level waits on which ground. `None` takes the
    /// ask back. See [`Arena`].
    pub(crate) fn tell_of_the_arena(&mut self, arena: Option<Arena>) {
        self.arena = arena;
    }

    /// Say where this level stops driving the ride and where it starts
    /// again: the two crowns it hangs at the ends of the ground its own
    /// volcano class stands on (`world::level_records`, which reads the
    /// level's placements). Said by the caller, like the arena, because a
    /// level's placements are not a thing this body carries.
    pub(crate) fn tell_of_his_free_flight(&mut self, from: Option<f32>, until: Option<f32>) {
        self.free_flight_from = from;
        self.driven_again_from = until;
    }

    /// The arena's claim on the balloon's x while it holds one:
    /// `(the place it is taken to and set down at, the line it does not
    /// cross back over)`. Asked by the ride itself — `hold_his_ride_at_the_arena`,
    /// which is the only thing that speaks about the x the arena owns, and
    /// `ride_fly`, which asks how far its own forward state may run.
    pub(crate) fn arena_claims_his_ride(&self) -> Option<(f32, f32)> {
        self.arena.map(|arena| (arena.begin, arena.west))
    }

    /// Whether the ride the level drove has reached the place the arena
    /// set it down at — the only place the engine then asks its landing
    /// word (`ask_to_be_set_down`, and the caller that raises it).
    pub(crate) fn ride_at_the_arena_beginning(&self) -> bool {
        self.arena.is_some_and(|arena| self.centre >= arena.begin)
    }

    /// Whether the lion's feet stand on the ground of the level's own
    /// bird's arena. There the stage is fought on foot — walk, strike and
    /// throw — and no jump and no look (the user, 2026-12-08: "lion
    /// shouldnt jump on the ground", and 2026-12-10: "lion during boss
    /// fight shouldnt have possibility of jump and looking up and down";
    /// read where they were said, at the volcano stage — the hop refuses
    /// at `step_bodies`, the look keys at `step_climb`).
    pub(crate) fn stands_on_the_levels_arena(&self) -> bool {
        self.arena.is_some_and(|arena| arena.under_him)
    }

    /// Whether the picture running right now IS his balloon's own drawing
    /// — the one the ride chain runs the balloon through: `[A_LADOW]`,
    /// the set-down, and `[A_GO_BALON]`, the boarding state whose 46 rows
    /// are the same drawing run backwards (`ride_playback`, and the forty-
    /// second word's law at `present::parked_balloon_sprite`: "the ladder
    /// is not part of a parked balloon: it is the thing that goes DOWN
    /// when he leaves and comes back up when he boards, and both of those
    /// are HIS states"). The two states name ONE sheet in the
    /// level's own record (`RAN.01: uj11`), so the sheet the running state
    /// carries answers it and no state name is written here. His own body
    /// art — the flight's `A_FLY_WUL`, the crown, the walks to the
    /// balloon — is not the balloon's picture and keeps the foot line.
    pub(crate) fn runs_his_balloons_picture(&self, sheet: &str) -> bool {
        self.ride.is_some()
            && self
                .ride_records
                .as_ref()
                .is_some_and(|records| !records.set_down.sheet.is_empty() && records.set_down.sheet == sheet)
    }

    /// Whether he is standing OUTSIDE his balloon while its picture runs.
    /// The boarding chain — `[A_GO_BALON1]`, then `[A_GO_BALON]` — is the
    /// half he walks to it on foot: its rows are counted while his feet are
    /// still the level's plate, and the lift to the mooring either runs at
    /// the ride's own pace or answers nothing at all, because the arena that
    /// states the mooring stops being stated once the level's bird is down
    /// (`lib::the_plate_the_levels_bird_waits_on` asks the bird's own stage,
    /// measured: the boarding after his fight runs with no arena at all). The
    /// balloon is not with him in those rows: it stands where the level
    /// moored it — `Arena::moor_line` says that to the physics,
    /// `assets::LevelAssets::balloon_moor` to the picture. So the balloon's
    /// picture hangs at its mooring here, and hung at his feet instead it
    /// drew the ladder and the rope's anchor inside the rock under him (the
    /// forty-third word, 2026-12-09: "second animation is below map").
    pub(crate) fn stands_outside_his_balloon(&self) -> bool {
        matches!(self.ride, Some(Ride::Boarding { .. }))
    }

    /// A signal word from an object's own state — the popped balloon's
    /// `A_DEAD` writes `GEN K_GEN2` at its row 6 on RAN.01. It reaches
    /// only a chain whose flight names that word as the way to the
    /// landing, and it LATCHES: the flight asks `(1)=K_GEN2`, the
    /// landing asks `(1)=K_GEN2` again, and nothing but `[A_LADOW]`
    /// clears it — the key-map law these conditions have always run by.
    pub(crate) fn balloon_signal(&mut self, word: &str) {
        if let Some(records) = &self.ride_records
            && records.fly.transitions.iter().any(|(target, _, cond)| cond == word && *target == records.land.state)
        {
            self.landing_asked = true;
        }
    }

    /// The level's own walking ground rises under a ride that is carrying
    /// him, and the level's own bird — the one whose leaf writes a fight
    /// of its own — waits ahead on it: the engine asks the flight's OWN
    /// landing word, and the chain lands him and lets him out. RAN.01's
    /// stage is what this is for (the user, 2026-12-07: "The camera
    /// should also stop before the boss fight; in the middle of the lava
    /// volcanoes, the character should get out of the balloon").
    ///
    /// CITED, NOT DROPPED: that flight's record leads `[A_FLY_WUL]` to
    /// `[A_START_LAD1]` on `K_GEN2`, a word the shipped records raise from
    /// the popped balloon's `A_DEAD` row 6 — a raiser this engine now refuses
    /// for any lion who is riding, since the word of 2026-12-10 ("Never end
    /// the ride at a balloon", §A HEALTH BALLOON ENDS NO RIDE in
    /// docs/engine-conventions.md); the balloon's pop keeps its rows, its art
    /// and its spend, and raises the word only at a lion on foot. So while a
    /// ride carries him this is the word's raiser. The word, the landing
    /// state and the
    /// set-down stay the record's to the row; what is this engine's is
    /// raising it, exactly as `ride_fly` already raises the flight's own
    /// `[A_RIGHT_WUL]` when nothing is held. Nothing here reads the
    /// ground: the caller asks this when the level's own ground and its
    /// own bird answer together, and `[A_START_LAD1]`'s own `G=0,200`
    /// is what brings him down to it. Answers `true` the once it raises
    /// the word — the caller says its piece on that, not every tick it
    /// asks again while the descent runs.
    pub(crate) fn ask_to_be_set_down(&mut self) -> bool {
        let Some(records) = &self.ride_records else { return false };
        if !matches!(self.ride, Some(Ride::Flying)) || self.landing_asked {
            return false;
        }
        let Some((_, _, word)) = records.fly.transitions.iter().find(|(target, _, _)| *target == records.land.state)
        else {
            return false;
        };
        log::info!(
            "the level's own ground and its own bird are under the ride at ({:.0},{:.0}): the flight's own \
             word {word} lands him",
            self.centre,
            self.foot_line
        );
        self.landing_asked = true;
        true
    }

    /// Take the word that his balloon is now drawn by HIS art, not the
    /// placement's still picture: set at the boarding, read once by the
    /// caller, which takes the placement out of the world.
    pub(crate) fn take_ride_boarded(&mut self) -> bool {
        std::mem::take(&mut self.ride_boarded)
    }

    /// Take the word that his balloon is the world's picture again: set
    /// when the chain ends — the set-down's rows running out, or the fall
    /// that ends a ride for good — read once by the caller, which puts
    /// the placement back. The cycle needs it: the next ride is walked to
    /// the same balloon (`call_balloon`).
    pub(crate) fn take_ride_ended(&mut self) -> bool {
        std::mem::take(&mut self.ride_parked)
    }

    // ── The mount ride: the second ride, run on the gait ─────────────
    // Nothing here is the balloon's chain: the phases the mount has are
    // met and driven. The picture is the mount's own machine, the body
    // is the level's own gait, and what this engine adds is the drive
    // and the wall it passes through — every one of those named at its
    // record in `docs/engine-conventions.md`.

    /// The mount this level placed, if it placed one whole
    /// (`load_mount_ride`), handed over at the load like the swim
    /// medium (`world::World`).
    pub(crate) fn set_his_mount(&mut self, mount: MountRide) {
        self.his_mount = Some(mount);
    }

    /// WHAT THE BELT'S CORNER SLOT HOLDS, SAID EVERY TICK: the kind is
    /// the world's (`items::Inventory::selected`), what its key asks is
    /// the level's and the body's. The one word stands beside the
    /// mount's mark for the same reason a placement and a kit are not a
    /// thing the body model carries. Two laws answer it: the pose gate
    /// (`fire::FireFamily::asks_with_the_slot_in_hand`) and the meet at
    /// the top of this file.
    pub fn tell_of_his_tool(&mut self, held: Option<ItemKind>) {
        self.held_tool = held;
    }

    /// The belt frame the kind in his hand paints — `None` for a hand
    /// holding nothing with a frame (empty, the fruit, the scepter).
    pub(super) fn slot_in_his_hand(&self) -> Option<usize> {
        self.held_tool.and_then(ItemKind::tools_frame)
    }

    /// The placement he is riding, if he is riding one — asked by the
    /// draw (the mount's picture rides at his feet) and by the
    /// machine's own law that keeps its rows running.
    pub fn mounted_on(&self) -> Option<usize> {
        self.mounted
    }

    /// Whether the ride's picture IS the lion's own finish rows — the
    /// seated pair, animal and rider drawn as one figure. A level that
    /// states this end seats him at the meet (2026-12-13) and its
    /// `A_FINISH_LEVEL` cells carry the animal (ENA.03's sheet `0021`,
    /// read at the baked frames); the bare mount's sprite must not
    /// stand at his feet under a picture that already contains it.
    pub(crate) fn ride_draws_his_own_pair(&self) -> bool {
        self.mounted.is_some() && self.finishing.is_some()
    }

    /// The mount placement goes out of the world at the meet, like
    /// the balloon at its boarding (`take_ride_boarded`): the picture
    /// now runs at his body, and the placed one drawn there too would
    // stand his mount in the water twice.
    pub(crate) fn take_mount_boarded(&mut self) -> Option<usize> {
        std::mem::take(&mut self.mount_boarded).then_some(self.mounted).flatten()
    }

    /// The ride, run as the gait with the level's drive under it. The
    /// gait owns the vertical, the art and the hit-through law exactly
    /// as the level authored them (`step_swimming` — the medium law
    /// already keeps running under a reaction, which is this ride's
    /// hit rule too: no hit pose interrupts the ride, and the drive
    /// does not wait for one); the ride owns the way east, at the
    /// pace its header cites, and the gait's face law is set aside
    /// for the driven body inside `step_swimming` itself — the one
    /// wall this corridor has stands where the level put its own
    /// mount, and the ride is the only way through the level wrote.
    fn step_mount(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) -> bool {
        // THE RIDE RUNS EAST AND ONLY EAST: the level built its wall
        // across the whole world height (ENA.03's `blokady=` x=5 170,
        // y 0..1000, measured) and placed its mount on the near side
        // of it — the corridor has one way in, and the direction the
        // ride's art reads is its way out. CITED, NOT DROPPED: the
        // ride takes the direction keys' push back (`gait.push = 0`)
        // while keeping up/down — the same forward-key reading the
        // balloon's drive keeps (`open_ride_in_air` raises `[A_RIGHT_
        // WUL]` for the level), applied to a body the level carries.
        self.facing = Facing::Right;
        let mut gait = *input;
        gait.push = 0;
        let from = self.centre;
        self.step_swimming(&gait, terrain, world_width);
        let drive = self.props.mount_ride_speed;
        self.centre = (from + drive * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        self.speed_across = drive;
        // THE ARRIVAL IS THE MARK THE LEVEL PLACES, and it owns the
        // rows' one exit. The pair swims east from the meet at the pace
        // its header cites, the map scrolling under it, until the column
        // the level itself stands in the corridor — its question box at
        // (6 515,160), `MountRide::arrival`, the reading of the owner's
        // word of 2026-12-13 and of the recording he named for it
        // (`OvbbJTmp79I`, 26:02–26:20: mounted along the corridor, the
        // cut landing at that box). At that column the seated pair's
        // rows — started at the meet, `seat_the_pair_at_the_meet` —
        // walk their ONE recorded exit here and nowhere earlier:
        // `[A_CHANGE_LEVEL]`, the change itself, whose ending raises the
        // level's word (`step_finish` → `combat::answer_the_levels_endings`)
        // and the same door the departure and the death-word raise, the
        // `level_end` film and the chain included. CITED, NOT DROPPED,
        // both readings this replaces: the corridor's far face at
        // x=7 500 — the world's own width, the only ground line that
        // far, no region nearer (measured at the bundle, C6's grounding)
        // — asked the exit from 2026-12-12 until this word, and the
        // drive ran to it; and asked the same day, an hour earlier, a
        // closing that stopped 150 px past the mark with the map held
        // still, which the recording he pointed at does not show. A
        // level that places nothing east of its mount still rides to the
        // face it states — `arrival` is `None` there and the clamp is
        // the arrival, exactly as C6 shipped it — and a level whose lion
        // writes no finish rows never hands off at all.
        let mark = self.his_mount.as_ref().and_then(|mount| mount.arrival);
        let at_the_mark = match mark {
            Some(x) => self.centre >= x,
            None => self.centre >= world_width - BODY_HALF - 0.01,
        };
        if at_the_mark && let Some(walk) = self.his_finish.clone() {
            let seated_since_the_meet = self.finishing.is_some();
            self.mounted = None; // the ride hands him to his own rows
            self.finishing = Some(if seated_since_the_meet {
                FinishLeg::Change(walk.change_ticks)
            } else {
                // The fallback of the earlier law, kept for a level whose
                // rows state this end but whose meet did not seat him —
                // no shipped level does, and none is invented.
                FinishLeg::Finish(walk.finish_ticks)
            });
            log::info!(
                "the ride reaches the mark the level places at ({:.0},{:.0}): {}",
                self.centre,
                self.foot_line,
                if seated_since_the_meet {
                    "the seated pair's rows walk their one exit"
                } else {
                    "the lion's own finish rows run"
                }
            );
        }
        // AND THE FACE ENDS NOTHING WITHOUT A STATED WALK — the half of
        // the old reading that stands untouched: a level whose lion
        // writes no finish rows rides on at the world's own clamp with
        // no end asked, because `answer_the_levels_endings` answers a
        // stated end only where the rows exist and its edge clause is
        // open there (`level_build::states_its_own_end`). Pinned at
        // `a_ride_in_a_level_that_states_no_end_keeps_riding_at_the_face`.
        true
    }

    /// The state the ride is drawing right now, with the clock it draws
    /// at: the walk art cycles at the gait clock like every `walk` here,
    /// the one-shot states (the crown, the inflation, the way off) run
    /// their rows once across the ticks the phase gave them, and the
    /// steers loop their own rows while their key holds — no art is
    /// invented, and the sheet each state names is in its record.
    pub(crate) fn ride_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let phase = self.ride?;
        let records = self.ride_records.as_ref()?;
        Some(match phase {
            // One row of the crown going on: its row, held.
            Ride::Wearing { .. } => (&records.wear, Tempo::LegacyHold),
            Ride::Walking { toward_left } => {
                let walk = if toward_left { &records.walk_left } else { &records.walk_right };
                (walk, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS))
            }
            Ride::Boarding { from_left, index, .. } => {
                let chain = if from_left { &records.board_from_left } else { &records.board_from_right };
                // The boarding rows play at the clock `ride_board` counts
                // the state at — the state feed, `rows::feed_clock_ticks` —
                // so the balloon going up and the lion being aboard end on
                // one tick, as the set-down's half does.
                (chain.get(index)?, rows::Tempo::StateFeedFrom(0))
            }
            Ride::Flying => match (self.ride_bored, records.bored.as_ref()) {
                // The wait's state IS the picture: its rows, once, at
                // their own milliseconds — the same one clock a state
                // whose rows are only art runs by everywhere else
                // (`rows::row_clock_ticks` counts the wear and the sit
                // the same way, §A state's rows are its clock, and the
                // word of 2026-12-11 adds this chain to it).
                (Some(b), Some(bored)) => match b {
                    Bored::Entering { .. } => (&bored.entry, rows::Tempo::LegacyHold),
                    Bored::Waiting { branch, at, .. } => {
                        (bored.branches.get(branch)?.get(at)?, rows::Tempo::LegacyHold)
                    }
                },
                _ => match self.ride_steer {
                    Some(which) => {
                        let steer = match which {
                            RideSteer::Up => &records.steer_up,
                            RideSteer::Down => &records.steer_down,
                            RideSteer::Left => &records.steer_left,
                            RideSteer::Right => &records.steer_right,
                        };
                        (steer, rows::loop_rows(steer))
                    }
                    None => (&records.fly, Tempo::LegacyHold),
                },
            },
            Ride::Landing => (&records.land, Tempo::LegacyHold),
            // The picture of the set-down plays at the clock its state's
            // ticks are counted at — the ÷4 `ride_land` explains for the
            // forty-first word — each row for the milliseconds the record
            // writes divided by that scale, which is what `Tempo::State-
            // FeedFrom` is: one clock for a state and its art, the law
            // §Row grammar: `.MOV` numbers, mirroring, and the row clock
            // keeps. The same reading `lion_sprite` already gives the
            // climb's own ladder rows (`Action::Climb`), and `look_tempo`
            // is the same clock again for the look gestures.
            Ride::GettingOff { .. } => (&records.set_down, rows::Tempo::StateFeedFrom(0)),
        })
    }
}
