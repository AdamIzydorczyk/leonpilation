//! The balloon ride and its states, as ONE model: the chain the
//! lion's own records author (`load_balloon_ride` reads it whole at
//! load or not at all), the phases it becomes at runtime (`Ride`, one
//! per state of the chain), the arena its own bird writes, and the
//! numbers the ride is measured to. `lion.rs` runs these states;
//! this module is what it runs them over — the read-only record of
//! the ride, holding no state of its own. `lion.rs` re-exports every
//! name here, so the public path stays `lion::` and no caller or
//! citation moved by the split (the same convention as `menu/` and
//! `world/`; docs/architecture.md §Inside ll_game).
use super::Action;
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
