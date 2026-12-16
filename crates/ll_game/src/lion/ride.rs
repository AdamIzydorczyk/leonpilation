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
use super::{Action, PHYS_DT};
use crate::rows;
use ll_format::manifest::StateTimeline;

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
/// with the corridor's wall.
///
/// THE RIDE'S FAR MARK IS THE LEVEL'S OTHER `ZONE`. ENA.03 places two:
/// the ask at (5 044,444,5 056,456) beside the animal, and a full-height
/// band at (5 170,0,5 300,1000) stood AT the wall behind which the level
/// draws its corridor — the mouth of the corridor, 244 px east of the ask.
/// The ride runs to THAT region's east face and no further, and the end
/// his rows state is invoked there (the owner at the window, 2026-12-16,
/// his hand drawn across the picture at the meet: the ride ends at the
/// end of that line, close after the reins are used — about one screen
/// of travel, not the corridor's whole length). A level that places no
/// such region keeps its `world_size` face as the ride's end, exactly as
/// the same-day edge reading shipped it.
///
/// CITED AS REPLACED, the two readings of this same day that this
/// replaces, both at docs/JOURNAL.md 2026-12-16: the world's own far
/// face (`world_size.w`, x=7 500 for ENA.03, about twenty seconds of
/// riding), and before it `MountRide::arrival` cited as replaced — the
/// first question box the level stood east of its mount (its `SURPRISE`
/// at (6 515,160)), the owner's word of 2026-12-13 read against a named
/// recording. CITED, NOT DROPPED, what the earlier note in this type
/// said of the second `ZONE` — that "no mount is within its reach, so it
/// is not an arrival ask… its meaning stays with the corridor's wall":
/// true of the MEET's ask, which is what that sentence was about; this
/// reads the same region as the ride's far end, which is where the wall
/// and the corridor it opens on are.
#[derive(Clone, Debug)]
pub struct MountRide {
    /// The mount's placement — the index its machine was built from
    /// (`gadgets::Gadget::src_index`), the picture the ride draws
    /// from its live `A_RUN` rows.
    pub object: usize,
    /// The arrival the level authored, as (left, top, right, bottom).
    pub zone: (f32, f32, f32, f32),
    /// The east face of the region the level stands at its corridor
    /// mouth, east of the ask and beyond the ask's reach — where this
    /// ride ends. `None` where the level places no such region: the
    /// world's own face is the end then.
    pub corridor_face: Option<f32>,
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
pub(super) const MOUNT_ARRIVAL_REACH_PX: f32 = 120.0;

/// HOW FAR AROUND THE MARK A BODY MAY STAND AND STILL BE AT THE MOUNT.
/// The meet's ask was the `ZONE` extent exactly, and the level's
/// numbers leave a body almost no room in it: ENA.03's zone is 12 px
/// wide and 12 px tall, and the level's own water floats a swimming
/// lion at foot 443 — ONE PIXEL above the zone's top at 444 — so a
/// body that swam the opened corridor at the surface passed its mount
/// asking nothing, and only a held down key dipped it into the band
/// (measured and named as the open window question in
/// `docs/ENA_STATUS.md`, and refused outright by the owner on
/// 2026-12-16: the interaction area for the reins should be
/// increased). The number is the one this file already uses for what
/// counts as belonging to a mount — `MOUNT_ARRIVAL_REACH_PX`, 120 px
/// — so one distance answers both questions: a ZONE that far east is
/// this mount's arrival, and a body that far from the mark is AT it.
/// CITED, NOT DROPPED: the ZONE's own extent is the level's and stays
/// what it is; this widening is the engine's ask around it, and it
/// reaches no mount ride anywhere else — the mark's ownership is still
/// the load-time law above.
pub const MOUNT_MEET_REACH_PX: f32 = MOUNT_ARRIVAL_REACH_PX;

/// The mount and its arrival, read from one manifest and accepted
/// ONLY WHOLE: a placement of the mount family (`gadgets::is_mount`)
/// whose states write an `A_RUN` state — the running picture the
/// ride runs — and a `ZONE` the level places at its reach east,
/// sharing the mount's vertical band. A level missing any one of
/// the three has no mount ride, exactly as a broken balloon chain
/// answers no balloon ride; nothing partial is run. (Measured over
/// the staged bundles, 2026-12-12: ENA.03 alone writes a `ZONE` at
/// all, and one `KONIK`.)
pub(crate) fn load_mount_ride(manifest: &ll_format::manifest::Manifest) -> Option<MountRide> {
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
    // The level's `ZONE` regions, as extents — the corners are written
    // in authored order, not normalized, so the extent is computed,
    // never assumed. One reading of the region list feeds both questions
    // below: the meet's ask and the ride's far mark.
    let zones: Vec<(f32, f32, f32, f32)> = manifest
        .regions
        .iter()
        .filter(|region| region.kind == "ZONE")
        .map(|region| region_extent(&region.rect))
        .collect();
    let zone = zones.iter().copied().find(|(ask_left, ask_top, _ask_right, ask_bottom)| {
        // The arrival stands at the mount's reach EAST of it, in
        // its band: the rider comes from the west and the ride
        // runs east. A zone west of the mount or outside its
        // band asks something else.
        *ask_left >= right && *ask_left - right <= MOUNT_ARRIVAL_REACH_PX && *ask_top < bottom && *ask_bottom > top
    })?;
    // THE RIDE'S FAR MARK IS THE LEVEL'S OTHER `ZONE`: the region stood
    // east of the ask and BEYOND the ask's reach (`MOUNT_ARRIVAL_REACH_
    // PX` keeps the meet's ask honest — a zone that far from the animal
    // is not another way to start the ride). The nearest such region's
    // east face is where the ride ends; ENA.03's one band gives x=5 300,
    // 244 px east of the ask, at the wall its corridor is behind.
    let corridor_face = zones
        .iter()
        .copied()
        .filter(|(mark_left, _mark_top, _mark_right, _mark_bottom)| {
            *mark_left >= right && *mark_left - right > MOUNT_ARRIVAL_REACH_PX
        })
        .map(|(_mark_left, _mark_top, mark_right, _mark_bottom)| mark_right)
        // The nearest such face — `f32` is not `Ord`, so the minimum is
        // folded, not `.min()`.
        .fold(None, |nearest: Option<f32>, face: f32| Some(nearest.map_or(face, |held| held.min(face))));
    Some(MountRide { object, zone, corridor_face })
}

/// The extent one region's four authored corners describe, as (left,
/// top, right, bottom) — the box the level means, not the order its
/// record happens to write it in.
fn region_extent(rect: &[i32; 4]) -> (f32, f32, f32, f32) {
    let [corner_x_one, corner_y_one, corner_x_two, corner_y_two] = *rect;
    (
        corner_x_one.min(corner_x_two) as f32,
        corner_y_one.min(corner_y_two) as f32,
        corner_x_one.max(corner_x_two) as f32,
        corner_y_one.max(corner_y_two) as f32,
    )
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
    /// THE FIRST FRAME OF THE SEATED-RIDING CYCLE, a row index into
    /// `[A_FINISH_LEVEL]`'s own row list. The owner's word of
    /// 2026-12-16 asked that "the animation of sitting on the
    /// seahorse and [the] moving be separated": the sheet is one
    /// figure for both. It is read off its own drawn art — the
    /// getting-on frames stand the lion out wide (reaching, falling
    /// off: 88…120 px of ink a frame) and the seated-riding frames
    /// are the compact pair (62…76 px), so the cycle is the tail of
    /// frames no wider than seven-tenths of the sheet's widest
    /// frame, and the wide frames before it are the way on, played
    /// once (`finish_playback` runs it as `LegacyLoopFrom`). The
    /// picture, not the record, is what this reads: `[A_FINISH_LEVEL]`
    /// writes no loop word of its own. Measured at ENA.03 (the split
    /// lands on row 15 of 21), 2026-12-16; a sheet with no such
    /// compact tail answers its last row, the old hold.
    pub ride_cycle_start: usize,
    /// The ticks the getting-on frames run at the picture's own clock
    /// — the span of rows `0..ride_cycle_start`. The mount drives
    /// nothing until they are out (`Lion::still_boarding_the_mount`):
    /// the sit and the move are two beats, not one loop.
    pub board_ticks: i64,
    /// THE ONE HORIZONTAL REGISTRATION every row of the end sheet is
    /// drawn at, read from the row the ride actually runs — the first
    /// seated row's own recorded origin (`SpriteFrame::anchor.left`).
    /// CITED, NOT DROPPED, what the rows' own origins do: measured at
    /// ENA.03's `0021` (2026-12-16) they run from +48 px down to −11
    /// through the getting-on and back to +50 on the last row — those
    /// cells were placed for a screen-space sequence, not for a body —
    /// so drawn row by row the ANIMAL in the art stands up to 50 px
    /// off the body the physics drives and jumps sideways as the rows
    /// change. The owner's word at the window named exactly that: the
    /// lion hangs in the water apart from the seahorse, the two out of
    /// sync. One registration keeps the animal exactly at the ride's
    /// place and lets only the lion's climbing move. `None` when this
    /// load cannot read the sheet: each row then keeps its own origin,
    /// the way it was before the pair was asked to hold together.
    pub pair_registration: Option<i32>,
}

impl LevelFinish {
    /// The change leg's length in seconds at the fixed-step clock — the
    /// picture's one, `ticks × PHYS_DT`. The change's rows are pure art
    /// at their face value (this engine's row grammar for a state that
    /// writes no physics), counted once at the load.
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

pub(crate) fn load_level_finish(
    anims: &[StateTimeline],
    sheets: &[ll_format::manifest::SpriteSheet],
) -> Option<LevelFinish> {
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
    let ride_cycle_start = seated_cycle_start(finish, sheets);
    Some(LevelFinish {
        finish_ticks: rows::row_clock_ticks(finish).max(1),
        change_ticks: rows::row_clock_ticks(change).max(1),
        board_ticks: rows::row_start_clock_ticks(finish, ride_cycle_start),
        pair_registration: pair_row_registration(finish, sheets, ride_cycle_start),
        ride_cycle_start,
        finish: finish.clone(),
        change: change.clone(),
    })
}

/// THE REGISTRATION THE END SHEET'S ROWS ARE ALL DRAWN AT: the recorded
/// origin of the row the ride runs (`LevelFinish::pair_registration`) —
/// the first frame of the seated cycle, the pose the pair holds for the
/// whole crossing. Nothing is measured here that the sheet does not
/// write; a sheet this load has no row for answers `None`.
fn pair_row_registration(
    finish: &StateTimeline,
    sheets: &[ll_format::manifest::SpriteSheet],
    cycle_row: usize,
) -> Option<i32> {
    let sheet = sheets.iter().find(|sheet| sheet.name == finish.sheet)?;
    let row = finish.timeline.get(cycle_row)?.0;
    sheet.frames.get(row).map(|frame| frame.anchor.left)
}

/// THE FIRST FRAME OF THE SEATED-RIDING CYCLE, read off the finish
/// sheet's own drawn art (see [`LevelFinish::ride_cycle_start`]): the
/// widest frame of the state's own sheet is the lion at his most
/// sprawling, reaching for the mount; the seated pair is a compact
/// figure, so the cycle is the longest run of end frames no wider than
/// seven-tenths of that widest. Everything before it is the way on,
/// played once. A sheet with no compact tail answers its last row —
/// the whole list the way it was before the sit and the move were
/// asked apart.
fn seated_cycle_start(finish: &StateTimeline, sheets: &[ll_format::manifest::SpriteSheet]) -> usize {
    let Some(sheet) = sheets.iter().find(|sheet| sheet.name == finish.sheet) else {
        return finish.timeline.len().saturating_sub(1);
    };
    let ink_width = |frame: &ll_format::manifest::SpriteFrame| frame.ink.map_or(frame.width, |ink| ink.width);
    let widths: Vec<u32> = sheet.frames.iter().map(ink_width).collect();
    let widest = widths.iter().max().copied().unwrap_or(0);
    let compact = |width: u32| f64::from(width) < 0.7 * f64::from(widest);
    // Walk back from the settled frame while the pair stays compact.
    let mut start = widths.len().saturating_sub(1);
    while start > 0 && compact(widths[start - 1]) {
        start -= 1;
    }
    start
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
            let next = answered(anims, chain.last()?, "AC_BREAK_NEXT")?;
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
                let Some(next) = chain.last().and_then(|tail| {
                    tail.transitions.iter().find_map(|(to, _, cond)| {
                        if !matches!(cond.as_str(), "AC_BREAK_NEXT" | "|K_ANY")
                            || to == &fly.state
                            || to == &entry.state
                        {
                            return None;
                        }
                        anims.iter().find(|s| &s.state == to).cloned()
                    })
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
/// `crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`). ENGINE LAW, and a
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
/// `crate::bird_plate::answer_the_ground_the_levels_bird_waits_on`). One reading of one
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
    /// `machinery::answer_the_mounts_picture` takes out of the world while he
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

mod queries;
mod step;
