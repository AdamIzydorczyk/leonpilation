//! The water that IS the level, and the swim family that moves in it:
//! the model — the family of lion states that answers the direction keys
//! on both axes and hands its art between two cycles (`load_swim_medium`
//! reads it whole at load or not at all) — the gait it becomes at
//! runtime (`Swimming`, one state per state of the family), and the
//! machinery that runs the gait (`step_swimming`). `Lion` owns every
//! field they touch; this module is the medium seen whole, in the one
//! order its states run. `lion.rs` re-exports the model names, so the
//! public path stays `lion::` and no caller or citation moved (the same
//! convention as `lion/ride.rs`, `menu/` and `world/`;
//! docs/architecture.md §Inside ll_game).
//!
//! THE MEDIUM LAW (`docs/engine-conventions.md`, §The water that IS the
//! level — the water that is the medium, not a place): a level whose lion
//! states write this family is under water end to end. The water is not
//! a `WATER` box the platformer steps into and it costs nothing to be
//! in it: the `DRECT`-anchored dive cost stays exactly where the records
//! put it, at the pools that author one (`WATER_DIVE_DAMAGE` is asked
//! by `step_dive` alone, and this medium authors no `DRECT`). Air never
//! threatens a body in this medium — there is no air meter in this
//! engine and none enters here (the second reading of the order,
//! 2026-12-12: the blue bar is the `energia` law, not a second gauge).
//! The medium is locomotion: it changes how the body moves, not what it
//! pays.

use super::ladder::{BoredLadder, load_bored_ladder};
use super::{Action, BODY_HALF, BODY_TOP, Facing, Lion, PHYS_DT, StepInput};
use crate::rows;
use crate::rows::Tempo;
use crate::terrain::Terrain;
use ll_format::manifest::StateTimeline;

/// The top speed of the swim gait, per axis, in this engine's px/s.
/// CITED, NOT DROPPED: ENA.03's swim states author `T=10,10`
/// (`A_SWIM.physics.cap = (10.0, 10.0)`, manifest.ron:27268 area) —
/// cap EQUAL ON BOTH AXES, a shape this law keeps, at magnitudes that
/// are the original engine's per-frame register values, not this
/// engine's px/s. No lion number in any record here is a px/s this
/// engine runs by — `RUN_SPEED` itself is an engine-tuned feel constant
/// (its header carries that law) — so the magnitude is the engine's,
/// set just under his ground speed: his own level is the tight one
/// ("narrow passages, moving hazards, and tight gaps frequently catch
/// the hitbox", the second reading of the order, 2026-12-12), and at
/// 90 px/s one physics tick is 0.75 px, which cannot carry a 1 px wall
/// face past him. A property (`tunables`, `swim_speed`) with this as
/// its default — the `RIDE_VERTICAL_BOOST_PX` grammar: the record's
/// number cited, the engine's number named, both kept.
pub const SWIM_SPEED: f32 = 90.0;

/// How hard the gait pushes toward the asked velocity, px/s². The
/// record's pair is `accel: (50.0, 40.0)` — again the original's units,
/// and an unequal pair; this engine pushes equally toward the asked
/// velocity on both axes (a body that must steer equally up and down
/// through gaps of its own height cannot be fair any other way) and
/// reaches its cap in a fifth of a second, twice the ground's 0.08 s:
/// the water holds him, which is the one feel the medium must have.
/// A property (`tunables`, `swim_accel`).
pub const SWIM_ACCEL: f32 = 450.0;

/// The glide down to rest when no key asks, px/s². The family states
/// their release by NOT naming one: `A_SWIM`/`A_SWIM_WB` answer no
/// `!K_FWD`/`!K_BKWD` word at all — the state simply keeps running —
/// and only the two steers write a release (`A_UP(1)=!K_UP →A_SWIM`,
/// `A_DOWN(1)=!K_DOWN →A_SWIM`), which is a return to the gait, never
/// a brake. So stopping is the medium's, not a state's: the body
/// coasts out over about a third of a second. A property (`tunables`,
/// `swim_drag`).
pub const SWIM_DRAG: f32 = 260.0;

/// THE CLOCK THE ONE-LIST-PER-STATE MEMBERS OF THIS FAMILY RUN AT: one
/// row list of the family per gait cycle — `playback::Animator::WALK_CYCLE_SECONDS`,
/// the one tempo in this engine that is tuned and not sourced, the one
/// `[A_WALK]` runs at. The way in, the stand, the spin and the blow taken
/// are one list of their rows per state, and their state lengths are
/// counted at this same clock (`entering_ticks`, `stand_ticks`,
/// `turn_ticks`), so their pictures end with their states. The MOVING
/// gait — the stroke's two art cycles and the two steers — is not one of
/// these: it has no length its rows state, and its picture runs at
/// `SWIM_GAIT_CYCLE_SECONDS` beside this (`swim_playback` states the split).
///
/// CITED, NOT DROPPED: ENA.03 writes `A_TO_SWIM` as eleven rows
/// totalling 2 700 ms and `A_SWIM`/`A_SWIM_WB` as twelve rows of 400 ms
/// each. Read at that face value — which is what this engine did — the
/// press off the seabed held the push-off pose for 324 ticks (2.7 s)
/// and the stroke then ran 576 ticks (4.8 s) per half cycle, measured
/// at the shipped bundle and pinned beside this clock by
/// `lion::tests::the_way_in_and_the_gait_run_at_the_gaits_clock`. That
/// is what the owner's word at his own window refused (2026-12-13:
/// "when lion walking on the bottom it is impossible to back to swim",
/// and the same day, asked what he meant: "switching between walking on
/// the bottom and swimming should be fluent"). Playability and
/// consistency outrank the literal record (AGENTS.md invariants), and
/// the record keeps its half: the row COUNTS still set the shape of
/// every state — all eleven push-off rows and all twelve stroke rows
/// still play, in their order, at the gait's rate, and each state's
/// picture ends exactly with the state (`Tempo::Cycle` divides the same
/// cycle over the same rows; §One clock for the picture and the body).
/// A gait's rows are one stroke, and how often a body strokes is the
/// medium's, not a row sheet's: §Row grammar and the two feeds keeps
/// the art clock for states whose rows ARE their length, and this
/// family's lengths are what its physics decide — the way in ends when
/// the push is over, the stroke ends at a key or at the bottom.
const GAIT_CLOCK_SECONDS: f32 = crate::playback::Animator::WALK_CYCLE_SECONDS;

/// THE CLOCK THE MOVING GAIT'S PICTURE RUNS AT: one row list of the
/// stroke — `[A_SWIM]`'s twelve rows, `[A_SWIM_WB]`'s twelve, and the two
/// steers' rows — per cycle of this many seconds. The property is
/// swim_gait_cycle_seconds and this is its default.
///
/// CITED, NOT DROPPED: this family stood on `GAIT_CLOCK_SECONDS`, the
/// ground walk's tuned cycle, because §Row grammar's rule was that "a gait
/// that is not a walk rides that same tuned clock" (2026-12-13). The
/// reason that rule was right for the STATES — a press answered by a wait
/// — still holds, and it is why the way in, the stand, the spin and the
/// blow taken keep that clock, their lengths counted at it so their
/// pictures end with their states. What it never measured is the RATE OF
/// THE STROKE: twelve rows of a paddling lion over 0.5 s is 24 frames a
/// second, and at the owner's window that is a flutter, not a stroke
/// (2026-12-16: the lion's moving animation in this level reads too fast,
/// docs/JOURNAL.md). A stride and a stroke are not one knob — a land gait
/// carries a body between footfalls, a water gait pushes a body through a
/// medium that holds it (`SWIM_DRAG` is the same distinction in the
/// physics) — so the moving picture has its own clock here.
///
/// WHY 1.2 s is measured, not tasted: this level's two stroke records each
/// write twelve rows of 400 ms, and `rows::TIME_FEED_SCALE` is the one
/// clock this engine runs the states whose length its physics decide at —
/// the gait is exactly such a state, ended by a key or by the bottom, not
/// by its rows. At that scale the records' own rows are 100 ms a frame and
/// one pass is 1.2 s, so the number is the record's rhythm at the documented
/// scale and not a new divisor. It is a property, and it moves on the
/// owner's word the way `swim_speed` and `harpoon_speed` do — no record
/// states a stroke rate (the module header, and §The water that IS the
/// level), which is precisely why the magnitude is named.
pub const SWIM_GAIT_CYCLE_SECONDS: f32 = 1.2;

/// One row list of the family at that clock, in fixed-step ticks.
fn gait_clock_ticks() -> i64 {
    (GAIT_CLOCK_SECONDS / PHYS_DT).round() as i64
}

/// The swim family a level's lion states author between them, read
/// whole at load or not at all. Like the balloon's chain
/// (`BalloonRide`), it is followed by the WORDS its states write, never
/// by state names: what makes this family is that the two vertical
/// steers answer the direction keys and their releases back to one
/// gait state, that that gait hands its art to a second cycle that
/// hands it back (`A_SWIM(12)=AC_BREAK_NEXT →A_SWIM_WB`, `A_SWIM_WB=
/// AC_BREAK_NEXT →A_SWIM` — the alternate paddling art, the same rows
/// counted again), and that one keyless state hands `AC_BREAK_NEXT`
/// INTO the gait (the way in from a floor: `A_TO_SWIM`, raised from
/// the walk by `|K_JUMP,K_UP`). A level whose lion writes none of
/// this — measured over the staged bundles, ZARIA.01/02 not at all and
/// RAN.01's flight answering the shape but no art pair — has no
/// medium, and `load_swim_medium` asks nothing of it.
#[derive(Clone, Debug)]
pub struct SwimMedium {
    /// The way in from standing: `[A_TO_SWIM]`'s rows run, then the
    /// gait. Its rows set the shape — every one of them plays, in
    /// order — and `GAIT_CLOCK_SECONDS` sets how long they take, so the
    /// push-off reads as a push and not as a wait.
    pub enter: StateTimeline,
    /// `[A_SWIM]` — the gait itself: `G=0,0` on every row (no gravity
    /// in this medium, the strongest authored fact of the family),
    /// steered by `K_FWD`/`K_BKWD`/`K_UP`/`K_DOWN`.
    pub swim: StateTimeline,
    /// `[A_SWIM_WB]` — the gait's second art cycle, physics identical
    /// to the gait's (`accel`/`cap`/`gravity` pairs equal); the engine
    /// hands the picture to it and back forever, because that is what
    /// the records write — `AC_BREAK_NEXT` out of one and into the other
    /// at the end of each one's rows, which is also the length each
    /// cycle stands (`cycle_ticks`/`cycle_back_ticks`). The alternate
    /// paddling art, the same rows counted again; NO direction key asks
    /// it, and the level's own `[A_DOWN]`/`A_UP` are the direction art.
    pub swim_back: StateTimeline,
    /// `[A_UP]` while the up key is held (`!K_UP →` the gait) and
    /// `[A_DOWN]` while the down key is held (`!K_DOWN →` the gait).
    pub up: StateTimeline,
    pub down: StateTimeline,
    /// The reaction these states raise with `AC_ENEMY_ATC` — ENA spells
    /// it `A_HIT` where ZARIA spells `A_DOSTAL`. The load hands it to
    /// the same `hit_timeline` the `seq=hit` word feeds elsewhere: one
    /// reaction law, read by whichever word the level uses.
    pub hit: Option<StateTimeline>,
    /// THE STAND HIS FEET ARE MET WITH: `[A_STAND]`, the state the family
    /// names at its `AC_DUP` word (`A_SWIM(1)=AC_DUP →A_STAND`, and the
    /// same word from `[A_DOWN]` and `[A_SWIM_WB]`). ENA spells it on
    /// `0004`, eleven frames that start streamlined and end upright —
    /// measured at the sheet: the cells run 94×38 to 58×59 px, the art of
    /// a body folding out of the gait into a stand. Optional, and the one
    /// half of the family that is: a level that writes the gait with no
    /// stand is stood at the bottom with no performance, which is what this
    /// engine did before the word was read. CITED, NOT DROPPED: the record
    /// carries `gravity: (0.0, 50.0)` and `cap: (10.0, 10.0)` — it is a
    /// state under the ground's laws, not a swimming one, which is exactly
    /// where the hand-off puts the body; its rows are the picture and the
    /// performance, and its physics pair is the engine's ground law already.
    pub stand: Option<StateTimeline>,
    /// THE BORED CHAIN THE GAIT'S OWN `AC_TIME` WORD OPENS: `[A_BORING]`
    /// and the stages its `K_GEN*` words name (`lion::ladder`, ENA.03,
    /// the owner's list of 2026-12-14 items 5, 7 and 8). Read with the
    /// family by the same word-reading load, and `None` for every level
    /// whose gait writes no such edge — RAN.01's `A_BORING` family hangs
    /// off its balloon's flight state and is the ride's machine
    /// (`lion::ride::bored`), and ZARIA's levels write none: neither is
    /// asked anything here. Optional, and read as a half: like `stand`,
    /// it is not part of what MAKES the family, and a level with the
    /// gait and no chain is asked the gait alone.
    pub bored: Option<BoredLadder>,
    /// THE SPIN HIS REVERSAL DRAWS, if the gait names one (`K_BKWD`
    /// → `A_TURN` at ENA.03, eight 100 ms rows on sheet `0011`, the
    /// owner's picture of 2026-12-14, item 6). Picture and picture-
    /// facing ONLY, settled by the owner the same day: *"it must not
    /// block"* — the body, the cell and the action stay the gait's
    /// every tick (`lion::ladder` and `lion::fire` are the same
    /// standing), the model's facing lands on the tick of the key,
    /// and only the drawn side runs the art's own rows
    /// (`Lion::picture_facing`).
    pub turn: Option<StateTimeline>,
    /// One pass of the spin's own rows at the family's one clock —
    /// the gait's `Cycle` divides its rows evenly, so its own count
    /// says both how long the spin runs and where its picture turns
    /// to the far side. Measured at the shipped sheet `0011` the same
    /// day: frame 0 IS the gait's pre-turn stance (IoU 0.48 with its
    /// frames) while the later rows read on that other side — the
    /// rows' own count bounds the flip at their middle, not a taste.
    pub turn_ticks: i64,
    pub turn_flip_ticks: i64,
    /// One row list each of `enter` and `stand`, at the gait clock, in
    /// fixed-step ticks — computed at the load, counted by the gait, and
    /// the same division `Tempo::Cycle` applies to their art. The caller
    /// owns every row count (the feed-scale law keeps the clock out of
    /// this module's step functions).
    ///
    /// THE GAIT'S TWO ART CYCLES are NOT counted that way: each runs the
    /// length its own rows state, because the only edge either record
    /// writes for the change is its `AC_BREAK_NEXT` hand-off at the end
    /// of those rows. Their ART still draws at the family's one clock —
    /// the tempo is `swim_playback`'s, and `GAIT_CLOCK_SECONDS` carries
    /// that law; what the face value sets is how long one cycle stands
    /// before the other takes the picture, and that hand-off answers no
    /// key and stops no body (the why, the measurement and the records
    /// are at the load, and the pin is
    /// `lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`).
    pub entering_ticks: i64,
    pub cycle_ticks: i64,
    pub cycle_back_ticks: i64,
    /// ONE PASS OF THE REACTION'S ROWS, at the family's one clock — the
    /// same pairing the way in, the stand and the spin carry, and for the
    /// same reason: `hit_playback` plays `[A_HIT]`'s list at that clock,
    /// so what makes the picture complete is a window of this many ticks,
    /// counted where a THROWING blow is armed (`Lion::hit_from`). CITED:
    /// the window the callers used to bring belongs to the ground
    /// reaction's own records — ZARIA's `[A_DOSTAL]` rows — and this
    /// family writes `A_HIT` by its own word, twelve rows of its own; a
    /// window of the caller's one tick showed none of them (the owner's
    /// ask of 2026-12-16 that the hit animation stand fully when its
    /// push effect is invoked). The no-throw form keeps the caller's
    /// window — it pushes nothing, and the school's ladder and the
    /// ride's line stay what they are (`Lion::price_without_throw`).
    /// `0` when the family names no reaction, which asks no picture of
    /// its own.
    pub reaction_ticks: i64,
    /// THE SOUND EACH ART CYCLE ASKS, indexed by the same `back` flag the
    /// state machine carries: `(row of this level's sound list, ticks into
    /// the cycle the record asks it at)`, `None` for a cycle that names
    /// nothing. `[A_SWIM]` names nothing; `[A_SWIM_WB sample=14]` writes
    /// `smpauto` on its first row, so its bubbles are asked on the tick
    /// that cycle's art takes the picture. The ask belongs to the art:
    /// `Lion::ask_his_cycles_row` asks it only while that cycle IS the
    /// picture, and the frame plays it (`Lion::take_row_sound_ask`).
    pub cycle_asks: [Option<(u32, i64)>; 2],
    pub stand_ticks: i64,
    /// THE LINES THIS LEVEL ROOFS ITS WATER WITH: the `sufity=` spans
    /// (`manifest.ceilings`), `(left, right, top)` each. ENA.03 writes
    /// one, x 0..6720 at y=20 — the top of its authored water, the
    /// same record the balloon's roof is built from
    /// (`level_build::the_skyline_over`); the swimmer is
    /// stopped at it as the ride is. `load_swim_medium` reads states
    /// only, so the load that has the ceiling records fills this in.
    pub roofs: Vec<(f32, f32, f32)>,
}

/// Read the family out of the lion's states, by the words they write —
/// whole or not at all (the `load_balloon_ride` convention: a level
/// that writes no such thing is asked nothing, and a family that is
/// missing any half is no family). Returns `None` silently for every
/// level without one; a level with one is named by the load that
/// installs it.
pub(crate) fn load_swim_medium(anims: &[StateTimeline]) -> Option<SwimMedium> {
    fn answered<'a>(anims: &'a [StateTimeline], from: &StateTimeline, word: &str) -> Option<&'a StateTimeline> {
        let next =
            from.transitions.iter().find(|(_, _, condition)| condition == word).map(|(target, ..)| target.clone())?;
        anims.iter().find(|state| state.state == next)
    }
    /// A word of a transition line names a direction key: the key itself,
    /// its release, or the pressed-while-held form.
    fn names_a_key(word: &str) -> bool {
        let word = word.trim();
        word.starts_with('K') || word.starts_with("!K") || word.starts_with("|K")
    }
    fn asks_a_key(state: &StateTimeline) -> bool {
        state.transitions.iter().any(|(_, _, condition)| condition.split(',').any(names_a_key))
    }
    let names_reaction =
        |state: &StateTimeline| state.transitions.iter().any(|(_, _, condition)| condition == "AC_ENEMY_ATC");
    for swim in anims {
        // The gait: two distinct vertical steers, each answering its
        // own release back to it. (`A_SWIM(12)=K_UP →A_UP`,
        // `A_SWIM(…)=K_DOWN →A_DOWN`; `A_UP(1)=!K_UP →A_SWIM`,
        // `A_DOWN(1)=!K_DOWN →A_SWIM`.)
        let (Some(up), Some(down)) = (answered(anims, swim, "K_UP"), answered(anims, swim, "K_DOWN")) else {
            continue;
        };
        let releases_up = answered(anims, up, "!K_UP").is_some_and(|back| std::ptr::eq(back, swim));
        let releases_down = answered(anims, down, "!K_DOWN").is_some_and(|back| std::ptr::eq(back, swim));
        if up.state == down.state || !releases_up || !releases_down {
            continue;
        }
        // The art pair: the gait hands `AC_BREAK_NEXT` to a second
        // cycle and that cycle hands it back.
        let Some(back) = answered(anims, swim, "AC_BREAK_NEXT") else {
            continue;
        };
        if std::ptr::eq(back, swim)
            || !answered(anims, back, "AC_BREAK_NEXT").is_some_and(|again| std::ptr::eq(again, swim))
        {
            continue;
        }
        // The reaction this family raises — and the way in: one
        // keyless state — nothing but its rows and their hand-off —
        // that ends into the gait. Neither the gait's own art pair
        // nor the state its `AC_ENEMY_ATC` names (`A_HIT` ends into
        // the gait with no key of its own, exactly like an entry:
        // what marks it is being the reaction the family raises).
        let hit = answered(anims, swim, "AC_ENEMY_ATC").or_else(|| answered(anims, up, "AC_ENEMY_ATC"));
        let Some(enter) = anims.iter().find(|state| {
            !std::ptr::eq(*state, back)
                && !hit.is_some_and(|reaction| std::ptr::eq(*state, reaction))
                && !asks_a_key(state)
                && !names_reaction(state)
                && answered(anims, state, "AC_BREAK_NEXT").is_some_and(|next| std::ptr::eq(next, swim))
        }) else {
            continue;
        };
        let hit = hit.cloned();
        // THE STAND THE FAMILY HANDS HIM, by its own hand-off word — never
        // by the state's name. `AC_DUP` is what the gait writes when his
        // feet reach the bottom; ENA answers it from the gait, its art
        // cycle and its down-steer alike, all three to the one state, so
        // any of those words is the record. Read as a half, not as part of
        // what makes the family: a level that stands him with no
        // performance writes no such word and is asked for none.
        let stand = answered(anims, swim, "AC_DUP")
            .or_else(|| answered(anims, back, "AC_DUP"))
            .or_else(|| answered(anims, down, "AC_DUP"))
            .cloned();
        // THE SPIN HIS REVERSAL NAMES, if the gait names one: ENA.03
        // writes `K_BKWD → A_TURN` at both halves of the art pair and
        // the state writes its `AC_BREAK_NEXT` back. Read as a half,
        // never as part of what makes the family — and by the word,
        // not the name: ZARIA's levels spell an `A_TURN` off their
        // WALK, which is the ground's machine and its own, and RAN.01
        // spells none; a gait that writes no such word is asked none.
        // A state that is already part of the family is no spin.
        let turn = answered(anims, swim, "K_BKWD")
            .or_else(|| answered(anims, back, "K_BKWD"))
            .filter(|spin| {
                !std::ptr::eq(*spin, swim)
                    && !std::ptr::eq(*spin, back)
                    && !std::ptr::eq(*spin, up)
                    && !std::ptr::eq(*spin, down)
            })
            .cloned();
        // One clock for the whole family: the gait's (`GAIT_CLOCK_SECONDS
        // carries the law and the records it answers). The row lists
        // still say how many rows each state has and in what order;
        // their milliseconds do not set how fast those rows are drawn.
        let gait = gait_clock_ticks();
        // …AND THE HAND-OFF BETWEEN THE GAIT'S TWO ART CYCLES IS THE
        // RECORDS' OWN EDGE, not a row list of the gait clock. Measured
        // at the shipped bundle and this code on 2026-12-14, at the
        // owner's word about that very cycle (his list, item 10: *"here
        // is animation of swimming down"*, his picture `1001.png`): one
        // cycle per gait clock swapped the level stroke for the
        // bubble-trail cycle twice a second. The two records are one
        // locomotion state's alternate paddling art — `K_FWD` self-lines,
        // `AC_BREAK_NEXT` both ways, equal `F`/`T`/`G` pairs — and the
        // only edge either of them writes for the change is that hand-off
        // at the end of its own rows. CITED, NOT DROPPED: the clock of
        // 2026-12-13 stands for everything it was asked about — the art
        // rate of every state of this family, the way in and the stand,
        // whose face-value 2.7 s and 4.3 s were the waits his window
        // refused — and a hand-off between two art cycles of a state that
        // is already running answers no press and stops nothing, so the
        // reason does not reach it. Pinned by
        // `lion::tests::his_gaits_two_art_cycles_hand_over_at_the_edge_their_records_write`;
        // `rows::row_clock_ticks` is the same face-value count the bored
        // chain's entry edge is read at.
        // `max(1)` for one degenerate case, a state with no rows at all:
        // a countdown of zero would swap the pair every tick. The face
        // value itself is never raised to the gait clock — the point of
        // the law is that the records' numbers are the length.
        let (cycle_ticks, cycle_back_ticks) = (rows::row_clock_ticks(swim).max(1), rows::row_clock_ticks(back).max(1));
        // The spin is counted on the rows the record itself writes, at
        // the one clock the family runs them at — the same division
        // `Tempo::Cycle` applies, so the picture and the state end
        // together as they do everywhere here.
        let turn_rows = turn.as_ref().map_or(1, |spin| spin.timeline.len().max(1)) as i64;
        return Some(SwimMedium {
            enter: enter.clone(),
            swim: swim.clone(),
            swim_back: back.clone(),
            up: up.clone(),
            down: down.clone(),
            reaction_ticks: if hit.is_some() { gait } else { 0 },
            hit,
            stand: stand.clone(),
            bored: load_bored_ladder(anims, swim, back),
            turn_ticks: if turn.is_some() { gait } else { 0 },
            turn_flip_ticks: if turn.is_some() { gait * (turn_rows / 2) / turn_rows } else { 0 },
            turn,
            entering_ticks: gait,
            cycle_ticks,
            cycle_back_ticks,
            cycle_asks: [the_cycle_ask(swim), the_cycle_ask(back)],
            // One row list of the stand per landing — the same clock, so
            // the performance ends with the state exactly as the way in
            // does. A level that names no stand gets no count with it.
            stand_ticks: if stand.is_some() { gait } else { 0 },
            roofs: Vec::new(),
        });
    }
    None
}

/// THE SOUND ONE ART CYCLE OF THE GAIT ASKS, and how far into its own
/// cycle the record asks it: `sample=N` on the state's header names row
/// N of this level's sound list and `smpauto` on a frame row names the
/// row of the state's own list that asks it — the same two words every
/// animal state here is read by (`rows::the_sample_this_row_asks`), and
/// a state that names a sample with no such row asks at its first row,
/// the load's standing reading (`ll_format::manifest::StateTimeline::sound`).
/// ENA.03 writes `sample=14` and `1,400,smpauto` on the FIRST row of
/// `[A_SWIM_WB]` — row 14 of its list, `bombel1.wav`, 2.4 s of a bubble
/// stream — and nothing on `[A_SWIM]`. The row becomes a tick along the
/// cycle by the state's own row list, which is the length that cycle now
/// runs: row `r` of `n` is asked `cycle × r ÷ n` ticks in, the same
/// face-value count `rows::row_clock_ticks` states the cycle by. For row
/// 0 — the only row any lion state here writes `smpauto` on, and the row
/// this record writes it on — that is the first tick of the cycle, which
/// is also the tick its art takes the picture: the two readings of a row,
/// the record's timing and the moment that art stands, are one tick here.
fn the_cycle_ask(cycle: &StateTimeline) -> Option<(u32, i64)> {
    let (sample, asked_at) = cycle.sound.as_ref()?;
    let rows = cycle.timeline.len().max(1) as i64;
    let asked_row = asked_at.first().copied().unwrap_or(0).min(rows as usize - 1) as i64;
    Some((*sample, rows::row_clock_ticks(cycle).max(1) * asked_row / rows))
}

/// THE PUSH-OFF ASK OF THIS MEDIUM: either of the two keys the family's
/// own way in names — `[A_IDLE(1)]=|K_JUMP,K_UP →A_TO_SWIM` spells the
/// pair, and that word belongs to `[A_IDLE]`, the STAND, so the pair
/// stays the ask at the bottom: walking the seabed and pushing off from
/// it are the ground's laws and the owner kept them (2026-12-16, his
/// answer at the plan of that day's control order, docs/JOURNAL.md).
/// CITED, NOT DROPPED: the records write `K_UP` alone on the gait and
/// its two steers, and `K_JUMP` on no water state but the way in; the
/// engine answered the pair as one ask THROUGHOUT the medium
/// (2026-12-13, the owner: “when lion walking on the bottom it is
/// impossible to back to swim”) — the control order of 2026-12-16 narrows
/// that to this one edge: in the gait the swim key drives and the
/// direction keys aim (see [`gait_intent`]); at the bottom the pair is
/// still the record's word, with the one reading that order forces —
/// the swim key held while the vertical keys aim DOWN at the floor says
/// “stay”, not the record's `|K_JUMP` press, which asks the way UP.
pub(super) fn leaves_the_bottom(input: &StepInput) -> bool {
    // The up key is the pair's upward half as the records spell it. The
    // swim key asks it too — UNLESS the vertical keys are aimed DOWN:
    // a body being driven at the floor is staying on it, and a key held
    // through the landing must not bounce him back off (the drive is
    // held at the controls all the time now; only an ask that means
    // “off this floor” may raise the way in).
    input.up || (input.jump_held || input.jump_pressed) && !input.down
}

/// What one tick's keys mean to the gait, and the control order they
/// mean it under: **the direction keys AIM, the swim key DRIVES** (the
/// owner's order, 2026-12-16, docs/JOURNAL.md: movement on the jump key,
/// the arrows to target — left and right turn him without running him,
/// up and down tilt him without moving him, and without the swim key he
/// holds his place).
///
/// CITED, NOT DROPPED, twice over. The records make `K_FWD`/`K_BKWD`/
/// `K_UP`/`K_DOWN` the steering of the gait itself — that is what the
/// family's steer states and their `!K_UP`/`!K_DOWN` releases ARE — and
/// the pair-ask of 2026-12-13 made the jump key mean “up” in the whole
/// medium; both are the 1996 reading of the keys. Playability and
/// consistency outrank that reading (AGENTS.md invariant), the owner's
/// own hand at the window asked for this one, and the records keep their
/// half entire: the steer states still answer their own keys, at their
/// own words — the AIM draws exactly the art the steers are — and only
/// the velocity gained a gate.
struct GaitIntent {
    /// The direction key held this tick: it lands his facing (and the
    /// spin his reversal names), nothing else.
    aim_x: i32,
    /// The vertical keys: they ask the steer art and set the tilt of
    /// the harpoon; they move the body only under the swim key, except
    /// in the corridor a level's lane blocks make, where the water
    /// drives and they answer on their own (`lion::current`).
    aim_up: bool,
    aim_down: bool,
    /// Whether the swim key (the jump key) asks this tick at all.
    driven: bool,
}

fn gait_intent(input: &StepInput, blow_taken: bool) -> GaitIntent {
    // While a reaction holds the body no key is asked at all — the
    // planted shadow the ground path uses for its own reactions.
    if blow_taken {
        return GaitIntent { aim_x: 0, aim_up: false, aim_down: false, driven: false };
    }
    GaitIntent {
        aim_x: input.push,
        aim_up: input.up,
        aim_down: input.down,
        // The press edge counts: one tick of the key is one tick of
        // ask, and a key that drove nothing at all when tapped would
        // be the press answered by a wait this engine refuses.
        driven: input.jump_held || input.jump_pressed,
    }
}

/// The side the drive runs, the aimed line read whole: a held direction
/// key runs it; a purely VERTICAL aim (up or down, no side key) runs
/// that line only — a body driven at the surface or down the water with
/// the side keys let go goes straight, it does not drift to the side it
/// happens to face; and the swim key with NO direction key asked at all
/// means “go the way I stand” — the side the last aim left him facing.
fn drive_side(aim: &GaitIntent, facing: Facing) -> i32 {
    let side = aim.aim_x;
    if side > 0 {
        1
    } else if side < 0 {
        -1
    } else if aim.aim_up || aim.aim_down {
        0
    } else if facing == Facing::Right {
        1
    } else {
        -1
    }
}

/// Which state of the family the gait is in, counted in the caller's
/// ticks exactly as every other authored one-shot here is
/// (docs/engine-conventions.md, the feed-scale law). The states end as
/// their records end them — `enter` at its row list, the two art cycles
/// at theirs (and into each other), the steers at their key's release,
/// the only ends the family writes — and every row list is counted at
/// one clock, the gait's (`GAIT_CLOCK_SECONDS`).
#[derive(Clone, Copy, Debug)]
pub(super) enum Swimming {
    /// `[A_TO_SWIM]`: rows of it left. ENGINE READING, cited twice:
    /// the state's rows are `G=0,0 accel (0,0)` — the original stood
    /// him still while it played its face-value 2.7 s — but the press
    /// that raised it was a press to MOVE, and a press answered by a
    /// wait is the fault already refused at the balloon's ladder (the
    /// user, 2026-12-08); and the wait itself is the 2.7 s this
    /// engine's gait clock refuses (the user, 2026-12-13, at the
    /// switch from the seabed to the gait). The rows all run, at the
    /// gait's rate, and the picture is the state's; the body belongs
    /// to the gait from the first tick.
    Entering {
        left: i64,
    },
    /// The gait, and which half of the art pair is drawn: `[A_SWIM]`
    /// for its rows, `[A_SWIM_WB]` for its rows, on and on as the
    /// records hand them to each other. Steering keys outrank the
    /// hand-off — the records raise `K_UP`/`K_DOWN` at every row.
    Gliding {
        back: bool,
        left: i64,
    },
    /// `[A_UP]` while the up key is held; `[A_DOWN]` while the down
    /// key is held. Their release words are the way out.
    Up,
    Down,
}

impl Swimming {
    /// The state the gait IS to everything outside the lion: its own
    /// name, one per state of the family, because the states are what
    /// the body and the picture ask about (`present::lion_playback`
    /// feeds the rows, `Lion::running_sheet` the art word).
    pub(super) fn action(self) -> Action {
        match self {
            Swimming::Entering { .. } => Action::ToSwim,
            Swimming::Gliding { back: false, .. } => Action::Swim,
            Swimming::Gliding { back: true, .. } => Action::SwimTurnBack,
            Swimming::Up => Action::SwimUp,
            Swimming::Down => Action::SwimDown,
        }
    }
}

impl Lion {
    /// Install the medium this level authored. The load reads the
    /// family and the ceilings in one place (`world::level_records`);
    /// from here on the body answers it.
    pub(crate) fn set_swim_medium(&mut self, medium: SwimMedium) {
        self.swim_medium = Some(medium);
    }

    /// Whether the body is under the swim gait right now — in the
    /// medium this level's lion rows told of. This is THE record-scoped
    /// question the scope law asks instead of a level name: only a
    /// level whose lion states author the medium can ever answer true
    /// (`load_swim_medium` is the census, and measured over the staged
    /// bundles, 2026-12-14, ENA.03 is the only one), and no other
    /// lion's step reaches it. `combat::push_lion_off_bodies` asks it
    /// of every living animal's body (the owner, 2026-12-14: "enemies
    /// should be blocking, not penetrable, same like in zarias level").
    pub(crate) fn in_his_water(&self) -> bool {
        self.swimming.is_some()
    }

    /// The state the gait is running, with the tempo the family runs
    /// at. Two clocks, and the split is which of them a state's LENGTH
    /// belongs to: the way in, the stand, the spin and the blow taken are
    /// one row list per state and run at the walk's tuned cycle
    /// (`GAIT_CLOCK_SECONDS`), so their picture ends exactly with the state
    /// the state machine counted at that same clock; the MOVING gait — the
    /// stroke's two art cycles and the two steers — has no length its rows
    /// state (it ends at a key or at the bottom), so its picture runs at
    /// the water's own stroke clock (`SWIM_GAIT_CYCLE_SECONDS`, the property
    /// swim_gait_cycle_seconds, the reason and the measurement on both).
    /// THIS IS THE RATE OF THE ROWS: how long one of the gait's two art
    /// cycles STANDS is the records' own `AC_BREAK_NEXT` edge
    /// (`cycle_ticks`, `cycle_back_ticks`), and which cycle's art stands is
    /// what picks a `smpauto` row of theirs to sound
    /// (`ask_his_cycles_row`). The way in plays its one
    /// list in one cycle: `Cycle` would loop it, and the state never
    /// outlives the cycle it was counted at.
    pub(crate) fn swim_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let medium = self.swim_medium.as_ref()?;
        let gait = Tempo::Cycle(GAIT_CLOCK_SECONDS);
        let stroke = Tempo::Cycle(self.props.swim_gait_cycle_seconds);
        // THE BLOW TAKEN OWNS THE FAMILY'S PICTURE, not its body:
        // while the reaction's window runs, the reaction's record
        // draws — the state every one of these states names with its
        // `AC_ENEMY_ATC` word — at the family's one clock, the same
        // one-list-per-cycle pairing the way in and the stand carry.
        // The body below keeps answering the water's laws every tick,
        // the throw included (item 9 of the owner's list, 2026-12-14:
        // *"getting hit mehanism should works like in zaria"* — the
        // mechanism already did, untouched; this is the picture). It
        // outranks the spin and the chain outright: the records raise
        // their `AC_ENEMY_ATC` words above every one of those states.
        if let Some(reaction) = self.hit_playback() {
            return Some(reaction);
        }
        // THE SPIN HOLDS THE GAIT'S PLACE, ONE PICTURE AT A TIME:
        // while the reversal's spin runs, its state draws — the same
        // standing as the bored chain and the weapon poses, picture
        // and picture-facing only, the body untouched (`lion::fire`,
        // `lion::ladder`).
        if let Some(spin) = self.turn_playback() {
            return Some(spin);
        }
        // THE BORED CHAIN HOLDS THE GAIT'S PLACE, not his body: when
        // one is running it draws and the gait below keeps owning every
        // physics tick, the cell `gait_body_sheet` presents, and the
        // action every other system asks — the same standing the weapon
        // poses have under the gait (`lion::fire`), and for the same
        // reason: an animation state is picture and facing only (the
        // owner's standing rule, 2026-12-14). `Lion::ladder_playback`
        // answers the chain's rows at the clocks its own states carry;
        // `Lion::running_sheet` asks THIS function first, so the two
        // halves of the picture cannot disagree.
        if let Some(chain) = self.ladder_playback() {
            return Some(chain);
        }
        match self.swimming? {
            Swimming::Entering { .. } => Some((&medium.enter, gait)),
            Swimming::Gliding { back: false, .. } => Some((&medium.swim, stroke)),
            Swimming::Gliding { back: true, .. } => Some((&medium.swim_back, stroke)),
            Swimming::Up => Some((&medium.up, stroke)),
            Swimming::Down => Some((&medium.down, stroke)),
        }
    }

    /// THE STAND THE FAMILY HANDS HIM AT THE BOTTOM, and the clock its
    /// rows run at: `[A_STAND]`, the record the gait's own `AC_DUP` word
    /// names, played ONCE at the gait's clock, exactly like the way in
    /// (`entering_ticks` and the state's own list are the same pairing).
    /// Asked by the two halves of the picture — `present::lion_playback`
    /// for the rows, `Lion::running_sheet` for the sheet — while
    /// `stand_ticks` runs, and by nothing else: the walk, a blow and a
    /// weapon pose are states with their own art and they outrank it,
    /// which is how `Lion::action` and `lion_playback` already order them.
    ///
    /// WHY A COUNT AND NOT A STATE OF THE GAIT: the body this plays over
    /// is the ground's from that tick — `AC_DUP` ends the gait and the
    /// record it names carries `gravity: (0,50)` on every row — and the
    /// owner's word about this level is that the switch between its
    /// bottom and its water is fluent (2026-12-13). A stand that held the
    /// body for its own length would be a press answered by a wait, the
    /// fault `GAIT_CLOCK_SECONDS` already refuses. CITED, NOT DROPPED: the
    /// record's rows are eleven of 300–800 ms, 4.3 s at face value; the
    /// way in and this stand are one row list each, at that one clock.
    pub(crate) fn stand_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        if self.stand_ticks == 0 {
            return None;
        }
        let medium = self.swim_medium.as_ref()?;
        Some((medium.stand.as_ref()?, Tempo::Cycle(GAIT_CLOCK_SECONDS)))
    }

    /// THE BODY THE GAIT PRESENTS: its own cell, whichever half of the
    /// stroke is drawing. `[A_SWIM]` and `[A_SWIM_WB]` are ONE state's
    /// two art cycles — the records give them equal `accel`/`cap`/
    /// `gravity` pairs and hand one to the other with `AC_BREAK_NEXT`,
    /// and the state machine here runs them as one gait whose `back`
    /// flag picks the picture only — but ENA spells the second cycle's
    /// sheet as a taller CANVAS: `1001` is 94x66 where `0001` is 94x35
    /// (measured at the shipped bundle, and pinned by
    /// `lion::tests::the_gait_presents_one_body_in_both_of_its_art_cycles`).
    /// The body the world meets IS the drawn frame's cell inset
    /// (`present::lion_body`), so following the pair made him 58 px tall
    /// for one cycle and 27 px for the next — a body that grew and
    /// shrank with his paddling: once per 9.6 s at those rows' face
    /// value, and a pulse twice a second at any gait's own cycle. One
    /// state, one box: the extra canvas in the cycle's cell is no more
    /// lion than the balloon's envelope, rope and ladder are the
    /// balloon's body (the forty-third word, 2026-12-09, cited there).
    /// THE SCOPE IS THE GAIT'S OWN CYCLE — AND THAT INCLUDES UNDER A
    /// WEAPON POSE. The answer is `None` unless the gait is the state
    /// running: the way in and the two steers ARE other states and are
    /// met as the frames they draw, and the ride's states and the
    /// level's finish leg outrank the family exactly where the body is
    /// asked. A weapon pose run UNDER the gait takes no body either,
    /// and this engine already said so: before the picture order of
    /// 2026-12-16 (`Lion::running_sheet`, the owner's word and the pin
    /// `the_pose_run_under_the_gait_draws_its_own_pose_art`) the gait
    /// was asked first there too, so the pose never was his box; the
    /// gait's pair was, whichever half was drawing. The picture order
    /// moved; this answer, scoped to the gait's own state, did not.
    /// Measured at the gait clock,
    /// with this answer scoped to `action()` instead: the accepted
    /// `ena-03-ride` route was hit at (2660,410) by the rblok at that
    /// line while `action()` answered `A_FIRE_FWD` and the gait's taller
    /// half was drawing underneath it.
    pub(crate) fn gait_body_sheet(&self) -> Option<&str> {
        if self.finish_playback().is_some() || self.ride_playback().is_some() {
            return None;
        }
        let medium = self.swim_medium.as_ref()?;
        matches!(self.swimming, Some(Swimming::Gliding { .. })).then_some(medium.swim.sheet.as_str())
    }

    /// THE SIDE THE PICTURE DRAWS: his own facing, except while the
    /// spin his reversal names is drawing its first half — then the
    /// art's own rows say where the body turns, and the drawn side
    /// lands at their middle while the model's landed on the tick of
    /// the key. `present::lion_mirrored` asks this and nothing else
    /// does; the model's `facing` — which the steering, the aim and
    /// every meet answer — never moved (the owner's settled word of
    /// 2026-12-14, item 6: the spin *"must not block"*). `turn_run`
    /// is only Some while the spin is what draws, so no other art
    /// can meet the lagged side.
    pub(crate) fn picture_facing(&self) -> Facing {
        let lagged = self
            .turn_run
            .is_some_and(|elapsed| self.swim_medium.as_ref().is_some_and(|medium| elapsed < medium.turn_flip_ticks));
        if lagged {
            return match self.facing {
                Facing::Left => Facing::Right,
                Facing::Right => Facing::Left,
            };
        }
        self.facing
    }

    /// THE SPIN, if it is drawing: the state the gait's `K_BKWD` word
    /// names, once through its own rows at the family's one clock —
    /// the same division every state of the family runs at, so the
    /// picture and the state end together. Asked by
    /// `Lion::swim_playback` before the gait, and by nothing else:
    /// the action, the cell and the body stay the gait's throughout,
    /// as under the bored chain and a weapon pose.
    pub(crate) fn turn_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        self.turn_run?;
        let medium = self.swim_medium.as_ref()?;
        Some((medium.turn.as_ref()?, Tempo::Cycle(GAIT_CLOCK_SECONDS)))
    }

    /// The window the family's OWN reaction needs: one pass of `[A_HIT]`'s
    /// rows at the family's clock (`SwimMedium::reaction_ticks`), `0` for
    /// a lion whose states name no water reaction. The place a THROWING
    /// blow is armed (`Lion::hit_from`) takes the greater of what its
    /// striker carries and this — the picture the family draws must end
    /// with its rows, exactly as the way in, the stand and the spin's do
    /// (the owner's ask of 2026-12-16 that the hit animation stand fully
    /// on the push effect). The no-throw form asks nothing of it — see
    /// `Lion::price_without_throw`.
    pub(crate) fn his_families_reaction_ticks(&self) -> i64 {
        self.swim_medium.as_ref().map_or(0, |medium| medium.reaction_ticks)
    }

    /// THE REACTION, while the mechanism's window runs: `[A_HIT]`, the
    /// state the family's `AC_ENEMY_ATC` words name, at the family's
    /// one clock — the same one-list-per-cycle pairing the way in and
    /// the stand run at, so the rows move at the family's pace and
    /// the window the mechanism arms, not a second clock, is what
    /// ends the picture. Asked by `Lion::swim_playback` (which the
    /// picture halves ask first) and by `present::lion_playback`'s
    /// `Action::Hit` arm; the ground path is untouched.
    pub(crate) fn hit_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        if self.hit_ticks == 0 {
            return None;
        }
        let medium = self.swim_medium.as_ref()?;
        Some((medium.hit.as_ref()?, Tempo::Cycle(GAIT_CLOCK_SECONDS)))
    }

    /// THE SAMPLE ONE OF HIS OWN STATES ASKED AT ONE OF ITS ROWS, for the
    /// frame that owns the sound desk (`Game::step_lion`, beside the bolt
    /// a fire pose asks at its own row): the ask is set by
    /// `Lion::ask_his_cycles_row` and taken here, one shot per ask.
    pub(crate) fn take_row_sound_ask(&mut self) -> Option<u32> {
        self.row_sound_ask.take()
    }

    /// THE SOUND OF THE CYCLE THAT STANDS, asked at the row that record
    /// writes: `[A_SWIM_WB sample=14]` puts `smpauto` on its first row,
    /// so its bubbles are asked on the tick that cycle's art takes the
    /// picture — and by that art only. A wound, a spin, the idle chain or
    /// a tool pose over the gait draws another state's picture, and what
    /// it asks is that state's rows (`lion::fire`'s shot rows, the
    /// reaction's own `sample=`), never these. `SwimMedium::cycle_asks`
    /// carries the row→tick reading; the play itself is the frame's,
    /// because a `Lion` step has no sound desk — the ask waits beside the
    /// bolt a fire pose asks at its own row (`Lion::take_shot_ask`).
    fn ask_his_cycles_row(&mut self, entered_a_cycle: bool) {
        let Some(Swimming::Gliding { back, left }) = self.swimming else { return };
        let Some(medium) = self.swim_medium.as_ref() else { return };
        let Some((sample, at)) = medium.cycle_asks[back as usize] else { return };
        // The rows of this cycle drawn so far, at the clock its art runs
        // at. A cycle that begins on this tick is at its first row: the
        // countdown is set full on that tick and spent in the same step.
        let whole = if back { medium.cycle_back_ticks } else { medium.cycle_ticks };
        if (if entered_a_cycle { 0 } else { whole - left }) != at {
            return;
        }
        let (his_gait, his_bubbles) = (medium.swim.state.as_str(), medium.swim_back.state.as_str());
        if !self.swim_playback().is_some_and(|(drawing, _)| drawing.state == if back { his_bubbles } else { his_gait })
        {
            return;
        }
        self.row_sound_ask = Some(sample);
        log::debug!("the lion's own swim cycle asks row {sample} of this level's sound list");
    }

    /// THE SPIN, ASKED OF THE TICK THE GAIT RUNS. A fresh reversal —
    /// the model's facing landing this tick, which is the steering's
    /// own ask, not a new one — starts it; a reversal while it runs
    /// is a fresh ask and restarts it; a key merely held asks no
    /// second one. What ends it is its own rows (`SwimMedium::
    /// turn_ticks`, the one clock the family runs them at) and the
    /// states the records raise off these very rows, which outrank
    /// its picture: a wound (`AC_ENEMY_ATC`), any state of the family
    /// that is not the gait, a tool pose (`K_FIRE,K_F1`), a mount.
    /// It asks nothing of the body and runs after the state machine
    /// for that reason — the owner's settled word of 2026-12-14: the
    /// spin is *"decorative and simultaneous"*, he keeps his speed,
    /// position and box.
    fn step_turn_spin(&mut self, turned: bool) {
        let Some(medium) = self.swim_medium.as_ref() else {
            return;
        };
        if medium.turn.is_none()
            || self.hit_ticks > 0
            || self.firing.is_some()
            || self.mounted.is_some()
            || !matches!(self.swimming, Some(Swimming::Gliding { .. }))
        {
            if self.turn_run.take().is_some() {
                log::debug!("his turn ends: a wound, a pose or another state asks");
            }
            return;
        }
        if turned {
            self.turn_run = Some(0);
            log::debug!("his gait turns: the spin its own word names draws");
            return;
        }
        if let Some(elapsed) = self.turn_run {
            self.turn_run = if elapsed + 1 >= medium.turn_ticks { None } else { Some(elapsed + 1) };
        }
    }

    /// The medium, answering the tick. It owns the body whenever it is
    /// running and asks for nothing the platformer does: no gravity
    /// (every state of the family writes `G=0,0` on every row), no
    /// jump, no coyote time, no grip. The one wall law is the
    /// platformer's own — the level's `blokady=` faces stop him at
    /// their faces through `Terrain::wall_ahead`, the same ask, the
    /// same settled end — and the roof is the level's `sufity=` lines,
    /// asked as the ride asks them. The only ground law stays a ground
    /// law: feet on an authored floor end the gait standing, which is
    /// exactly what the family writes (`A_SWIM=AC_DUP →A_STAND`, the
    /// record's own word for his feet finding the bottom); ENA.03's
    /// only authored floor is its seabed — the one ground line
    /// (1,560)→(7500,570), spanned end to end — so on that level the
    /// gait ends at the bottom and begins again from it.
    pub(super) fn step_swimming(&mut self, input: &StepInput, terrain: &Terrain, world_width: f32) -> bool {
        // Whether this tick RAISES the gait: the ask of a cycle's own row
        // belongs to the tick the cycle begins, and this is that tick when
        // the gait did not exist a moment ago (`ask_his_cycles_row`).
        let was_in_his_water = self.swimming.is_some();
        // Start the gait when the medium is installed and the body is
        // not standing on a floor: the press that leaves a floor is
        // `[A_IDLE(1)]=|K_JUMP,K_UP →A_TO_SWIM`, and a body that has
        // no floor under it is in the water — one rule, applied the
        // same way at a spawn, at a crown's respawn, and at the end of
        // a stand. (CITED: no record writes an entry from walking off
        // a ledge; there is no such record because no authored floor of
        // this level has an edge to walk off. The rule is the medium
        // law's, not a scenario's.) No gravity owns a body in the
        // medium, so the footing is let go with the stance.
        if self.swimming.is_none()
            && let Some(medium) = self.swim_medium.as_ref()
            && !self.grounded()
        {
            self.grounding = None;
            self.swimming = Some(Swimming::Gliding { back: false, left: medium.cycle_ticks });
        } else if self.swimming.is_none()
            && let Some(medium) = self.swim_medium.as_ref()
            && !self.climbing
            && leaves_the_bottom(input)
        {
            self.grounding = None;
            self.speed_down = 0.0;
            self.swimming = Some(Swimming::Entering { left: medium.entering_ticks });
            log::debug!("the lion pushes off the bottom into the water at ({:.0},{:.0})", self.centre, self.foot_line);
        }
        let Some(gait) = self.swimming else {
            return false;
        };
        // A blow taken owns the picture and the i-frames — `action()`
        // already answers `A_HIT` ahead of the gait — but the body is
        // still in the medium while it plays: the gait's laws keep
        // running with no intent asked (the planted shadow the ground
        // path uses for its own reactions), and the reaction's own
        // record hands back to the gait (`A_HIT=AC_BREAK_NEXT →A_SWIM`
        // — here, the gait never left).
        self.step_hit();
        // The stand of an arrival is counted here too: a body that
        // pushes off the bottom again in the middle of it leaves that
        // performance, it does not hold the body for it (`Lion::step_stand`).
        self.step_stand();
        // THE AIM AND THE DRIVE, one reading of the tick's keys — the
        // direction keys aim, the swim key drives (`gait_intent`, the
        // owner's order of 2026-12-16). A blow taken asks nothing.
        let intent = gait_intent(input, self.hit_ticks > 0);
        // A weapon pose under the gait: the pose owns its picture and
        // its ask, the gait keeps owning the body every tick — which
        // is what the pose records' own physics pairs say (the gait's
        // `cap (10,10)`, `G=0,0` on every row; `lion/fire.rs`).
        self.step_firing(input);

        // The gait moves as its records end their states — the steers
        // at their key words, the art pair at the hand-off its own rows
        // state. THE STEERS ANSWER THE AIM: the tilt states are the
        // picture of an up-or-down ask, so they run on the direction
        // keys alone, exactly as the records raise them, driven or not —
        // the aim shows (the owner's targeting, 2026-12-16). If the
        // medium is absent, disengage cleanly rather than panicking, and
        // borrow `medium.roofs` directly below without cloning.
        let Some((cycle, cycle_back)) = self.swim_medium.as_ref().map(|m| (m.cycle_ticks, m.cycle_back_ticks)) else {
            self.swimming = None;
            return false;
        };
        let (ask_up, ask_down) = (intent.aim_up, intent.aim_down);
        self.swimming = Some(match gait {
            Swimming::Entering { left } if left > 1 => Swimming::Entering { left: left - 1 },
            Swimming::Entering { .. } => Swimming::Gliding { back: false, left: cycle },
            Swimming::Gliding { back, left } => {
                if ask_up && !ask_down {
                    Swimming::Up
                } else if ask_down && !ask_up {
                    Swimming::Down
                } else if left > 1 {
                    Swimming::Gliding { back, left: left - 1 }
                } else {
                    // `AC_BREAK_NEXT`: the cycle ends into the other
                    // half of the pair, at its first row.
                    Swimming::Gliding { back: !back, left: if back { cycle } else { cycle_back } }
                }
            }
            // `!K_UP`/`!K_DOWN`: the release is the way back, and the
            // way back is the gait at its first row — never the
            // other half of the pair (the records name `A_SWIM`).
            Swimming::Up if ask_up && !ask_down => Swimming::Up,
            Swimming::Down if ask_down && !ask_up => Swimming::Down,
            Swimming::Up | Swimming::Down => Swimming::Gliding { back: false, left: cycle },
        });

        // Which cycle draws, and the sound that cycle's own row asks.
        let entered_a_cycle = match (gait, self.swimming) {
            (Swimming::Gliding { back: was, .. }, Some(Swimming::Gliding { back: now, .. })) => was != now,
            // Raised with the gait on this very tick: the cycle starts
            // here, and its first row is this tick.
            (_, Some(Swimming::Gliding { .. })) => true,
            _ => false,
        };
        self.ask_his_cycles_row(entered_a_cycle || !was_in_his_water);

        // THE CHAIN HIS OWN GAIT OPENS WHEN NOTHING IS ASKED: the
        // gait's `AC_TIME` word, one pass of its own rows — the
        // record's entry edge, read as ZARIA.01's standing clock is
        // (`lib::tick_sit_trigger`). Picture only: this runs after the
        // state machine above and owns none of the body — the keys, the
        // cell and the gait's laws answer this same tick as ever
        // (`lion::ladder`, the owner's list of 2026-12-14, items 5, 7
        // and 8).
        self.step_bored_ladder(input);

        // A TURNED BODY, AND TURNED BY THE KEY — WITH THE SPIN HIS
        // GAIT NAMES OVER THE PICTURE. The model's facing lands on the
        // tick the key is asked, as this engine's steering law has
        // always run it — the spin never blocks the keys, the tool,
        // the throw or the body (the owner's settled word for this
        // list, 2026-12-14: *"it must not block"*). What CHANGED is
        // the sentence this arm used to end with — *"A_TURN and its
        // art stay unread here"*: ENA.03's gait names that state
        // behind its own `K_BKWD` word, eight rows of 100 ms, and
        // the spin now draws at the gait's clock, ended by its own
        // rows, with the picture's side turning where the art's rows
        // turn (`step_turn_spin`, `Lion::picture_facing`). CITED, NOT
        // DROPPED: the record's `A_TURN` would have him stand still
        // for its face-value 0.8 s before he may swim the other way;
        // a 0.8 s lockout in a level whose passages are its hard part
        // is the playability invariant refused by name (the user,
        // 2026-12-12, at the plan itself), and the owner's settled
        // word makes the spin decorative and simultaneous instead.
        // THE AIM LANDS HIS SIDE on the tick of the key, driven or not
        // — the same steering law as ever, now asked without a step:
        // left and right turn him and do not run him (2026-12-16).
        let was_facing = self.facing;
        if intent.aim_x > 0 {
            self.facing = Facing::Right;
        } else if intent.aim_x < 0 {
            self.facing = Facing::Left;
        }
        self.step_turn_spin(self.facing != was_facing);

        // The velocity, per axis, at the asked targets — while a
        // reaction holds him no key is asked and only the water's
        // drag runs (`gait_axis_targets` holds the law of the ask).
        let asked_vertical = i32::from(ask_down) - i32::from(ask_up);
        let (target_x, target_y) = self.gait_axis_targets(gait, input, &intent, asked_vertical);
        let (accel, drag) = (self.props.swim_accel, self.props.swim_drag);
        self.speed_across = steer(self.speed_across, target_x, accel, drag);
        self.speed_down = steer(self.speed_down, target_y, accel, drag);

        // Horizontal: the level's own faces, asked exactly as
        // `step_move` asks them — the `blokady=` walls stand at x 0
        // and x 5170 of this level and they are its sides.
        let next_centre = (self.centre + self.speed_across * PHYS_DT).clamp(BODY_HALF, world_width - BODY_HALF);
        self.swim_sideways(next_centre, terrain);

        // Vertical, both ways, both asked of the level's own lines.
        let prev_foot = self.foot_line;
        self.foot_line += self.speed_down * PHYS_DT;
        if self.speed_down < 0.0 {
            self.clamp_swim_roof(prev_foot);
        } else if self.speed_down > 0.0
            && let Some((surface, surface_line)) = terrain.surface_below(self.centre, prev_foot - 0.01, self.foot_line)
        {
            // Feet on the bottom: the family's own `AC_DUP` —
            // `A_SWIM=AC_DUP →A_STAND` — stands him and hands him to
            // the ground laws, which are the platformer's already.
            self.foot_line = surface_line;
            self.speed_down = 0.0;
            self.grounding = Some(surface);
            if self.mounted.is_none() {
                self.swimming = None;
                // A chain belongs to a running gait: `AC_DUP` ends the
                // gait, and with it any chain that was drawing — the
                // ground's own poses answer the bottom from here.
                self.ladder = None;
                self.ladder_idle = 0;
                self.turn_run = None;
                // AND THE STAND THAT WORD NAMES PLAYS THE ARRIVAL. The
                // record the word answers is `[A_STAND]`, and ENA spells
                // its eleven rows on `0004`: art that starts folded and
                // ends upright, which is the landing the owner asked for
                // (2026-12-14: *"i dont see animation of 'landing' at the
                // bottom"*). It runs over the body the ground laws already
                // own — a picture and its rows, never a body law, the way
                // a weapon pose runs under the gait (`lion/fire.rs`), and
                // its own record agrees: `gravity: (0,50)` on every row,
                // a state under the ground's laws. Counted here, played by
                // `Lion::stand_playback`; a key that asks him off the
                // bottom is answered the next tick, as ever.
                self.stand_ticks = self.swim_medium.as_ref().map_or(0, |medium| medium.stand_ticks);
                log::debug!("his feet find the bottom at ({:.0},{:.0}) and he stands", self.centre, self.foot_line);
            }
            // THE RIDE IS NEVER SET DOWN AT THE BOTTOM: the seabed is
            // the level's own corridor floor end to end and the ride
            // is the level's own drive; `AC_DUP`'s stand belongs to a
            // body that swims by itself, not to one being carried.
            // The feet still stop at the line — the same clamp, one
            // less hand-off.
        }
        true
    }

    /// The velocity each axis is asked for — the record's
    /// `cap: (10.0, 10.0)` shape: the cap is on each axis, so a
    /// diagonal is a diagonal; the steers push as their states'
    /// `accel` words say on the one axis they name. THE GATE IS THE
    /// SWIM KEY: no drive, no asked velocity — the body holds its
    /// place and only the water's glide runs (the control order of
    /// 2026-12-16, `gait_intent`; the record's steering pair is cited
    /// there, not dropped). THE PUSH-OFF OWNS ITS OWN THRUST: the way
    /// in at a bottom is the record's pair — `[A_IDLE(1)]=|K_JUMP,K_UP
    /// →A_TO_SWIM` — and this engine has settled twice that its rows
    /// are a push, never a wait (2026-12-08 at the balloon's ladder,
    /// 2026-12-13 at this seabed, and the owner kept that switch at
    /// the plan of the 2026-12-16 order). So while the way-in rows run
    /// (`Entering`, cited at its variant) the pair that raised the
    /// gait drives it up; the moment the stroke is the state, the
    /// order above is the whole law again.
    fn gait_axis_targets(
        &self,
        gait: Swimming,
        input: &StepInput,
        aim: &GaitIntent,
        asked_vertical: i32,
    ) -> (f32, f32) {
        let cap = self.props.swim_speed;
        let pushed_off = matches!(gait, Swimming::Entering { .. }) && leaves_the_bottom(input);
        let drive_x = drive_side(aim, self.facing);
        // THE CORRIDOR'S FLOOR IS UNDER THE ASK: in a corridor the
        // level's own lane blocks make, the water's pace is the floor of
        // the asked x whether the swim key is held or not — the key
        // gates HIS thrust, not the water (`lion::current`, the owner's
        // word of 2026-12-16). Outside that water the line is the same
        // line it was.
        let target_x = self.the_currents_ask(if aim.driven { drive_x as f32 * cap } else { 0.0 });
        // THE SAME BAND ANSWERS THE VERTICAL KEY UN-DRIVEN: where the
        // water owns his side, the arrows steer it on their own
        // (`Lion::the_currents_answer_the_vertical`, the same word);
        // outside it the gate above is the whole law.
        let vertical_asked = aim.driven || self.the_currents_answer_the_vertical();
        let target_y = if pushed_off {
            -cap
        } else if vertical_asked {
            asked_vertical as f32 * cap
        } else {
            0.0
        };
        (target_x, target_y)
    }

    /// The gait's horizontal step: to the asked line, or to the face
    /// that stops it. THE DRIVEN BODY IS CARRIED THROUGH THE FACE:
    /// ENA.03 builds the wall its ride corridor stands behind (x=5 170,
    /// y 0..1000 — the full world height, measured) and places its
    /// mount on the near side of it: the ride is the only way through
    /// the level wrote, so the face it built there cannot also be
    /// what stops it. CITED, NOT DROPPED: the `blokady=` face keeps
    /// the platformer's full law for a body on foot or swimming by
    /// itself — the same ask, the same settled end, in every other
    /// case; only the mount's drive passes, at the pace
    /// `lion::MOUNT_RIDE_SPEED` cites (docs/engine-conventions.md,
    /// §THE MOUNT ANSWERS THE REINS ITS LEVEL MARKS).
    fn swim_sideways(&mut self, next_centre: f32, terrain: &Terrain) {
        if self.mounted.is_some() {
            self.centre = next_centre;
            self.walled_at = super::NO_WALL;
            return;
        }
        match terrain.wall_ahead(self.centre, next_centre, BODY_HALF, self.foot_line - BODY_TOP, self.foot_line) {
            Some(wx) if next_centre > self.centre => {
                self.centre = wx - BODY_HALF;
                self.speed_across = 0.0;
                self.met_a_wall(wx);
            }
            Some(wx) => {
                self.centre = wx + BODY_HALF;
                self.speed_across = 0.0;
                self.met_a_wall(wx);
            }
            None => {
                self.centre = next_centre;
                self.walled_at = super::NO_WALL;
            }
        }
    }

    /// Stop a rising swimmer at any `sufity=` roof span overhead and at the
    /// world's top edge.
    fn clamp_swim_roof(&mut self, prev_foot: f32) {
        if let Some(top) = self.swim_medium.as_ref().and_then(|medium| {
            swim_roof_line(&medium.roofs, self.centre, prev_foot - BODY_TOP, self.foot_line - BODY_TOP)
        }) {
            self.foot_line = top + BODY_TOP;
            self.speed_down = 0.0;
        }
        if self.foot_line < BODY_TOP {
            self.foot_line = BODY_TOP;
            self.speed_down = 0.0;
        }
    }
}

/// The `sufity=` line a rising swimmer meets first: of the spans that
/// (the first met going up is the largest y in the crossed band — the
/// same ask `Lion::hold_his_ride_under_the_sky` makes of the same
/// records). `None` when the level roofs nothing at this strip.
fn swim_roof_line(roofs: &[(f32, f32, f32)], centre: f32, prev_top: f32, next_top: f32) -> Option<f32> {
    roofs
        .iter()
        .filter(|(left, right, _)| *left <= centre && *right >= centre)
        .map(|(_, _, top)| *top)
        .filter(|top| *top >= next_top && *top <= prev_top)
        .max_by(f32::total_cmp)
}

/// One axis of the gait: toward the asked velocity while a key asks,
/// toward rest when none does — the water's own glide, not a state's
/// brake. One rounding-free ramp on each side, the pattern the ground
/// walk uses for its own intent.
fn steer(current: f32, target: f32, accel: f32, drag: f32) -> f32 {
    let (toward, rate) = if target != 0.0 { (target, accel) } else { (0.0, drag) };
    let step = rate * PHYS_DT;
    if (toward - current).abs() <= step {
        toward
    } else if toward > current {
        current + step
    } else {
        current - step
    }
}
