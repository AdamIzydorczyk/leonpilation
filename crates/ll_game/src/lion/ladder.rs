//! The bored chain as ONE named part: the model (`load_bored_ladder`,
//! read with the water family or not at all), the phases it becomes at
//! runtime (`Ladder`, one per state of the chain), and the asking that
//! walks it (`Lion::step_bored_ladder`, asked by `step_swimming` after
//! its own state machine) with the picture it answers
//! (`Lion::ladder_playback`). The records are ENA.03's — the owner's
//! list of 2026-12-14, items 5, 7 and 8: *"idle lion animation is not
//! used, should works similar like walkman zaria animation"* (*"short
//! idle should be reprezented by that animation"*), *"add also somehow
//! that boring animation"*, his pictures `0010`, `0011`, `0012`, `0020`.
//! `Lion` owns every field they touch; this module is the chain seen
//! whole, the same convention as `lion/ride.rs` (docs/architecture.md
//! §Inside ll_game). The law and its reasons: docs/gameplay-mechanics.md
//! §The idle chain his own gait opens.
use super::{Lion, PHYS_DT, StepInput, Swimming, asked_to_go};
use crate::rows::{self, Tempo};
use ll_format::manifest::StateTimeline;

/// THE WAIT BETWEEN TWO STAGES OF THE CHAIN IS OURS, AND ITS SCALE IS
/// ZARIA.01'S. The owner asked that these waits be *longer* than the
/// gait's own entry clock and pointed at how ZARIA.01 runs an idle wait
/// — its standing state `[A_DRAP]` raising `A_TO_BOR` on `AC_TIME`, one
/// pass of its own rows, 14 504 ms (`world.standing_cycle`, pinned by
/// `the_levels_stand_is_a_measured_wait_in_fixed_steps`). ENA.03's idle
/// rows cannot carry that mechanism — they are twelve rows of 5 ms, a
/// gait cell and not a wait — so the number is this engine's, marked as
/// such (`tunables::EXCEPTIONS`) and read at the same face-value row
/// clock every art-only state here is counted at.
pub(crate) const BORED_CHAIN_GAP_SECONDS: f32 = 14.504;

/// THE STAGE THE CHAIN ENDS ON, if the level writes one: `0012`, the
/// animation the owner's pictures named (*"add also somehow that boring
/// animation"*, 2026-12-14). His settled word for that list puts it
/// always last and loops its own rows until any key ends it. CITED AS
/// OVERRIDDEN, NOT DROPPED: the record marks no last stage — the four
/// `K_GEN` words hang equal off the root — so this is an authored
/// decision, not a reading (`tunables::EXCEPTIONS`).
const LAST_BORED_STAGE: &str = "A_BORING3";

/// The chain a level's lion states author for their water gait, read
/// with the family (`lion::swim::load_swim_medium`) or not at all: the
/// gait's own `AC_TIME` word to a root, and the root's `K_GEN*` words
/// to its stages. ENA.03 writes it end to end. RAN.01's `A_BORING`
/// family hangs off its balloon's flight state — the ride's machine,
/// `lion::ride::bored` — and ZARIA's levels write no `A_BORING` at all;
/// neither is asked anything here, because neither writes the word.
#[derive(Clone, Debug)]
pub struct BoredLadder {
    /// `[A_BORING]` — the root the gait's `AC_TIME` word names. Its
    /// own rows are the picture held between stages.
    pub root: StateTimeline,
    /// The stages, in the order the root writes their words
    /// (`K_GEN1…K_GEN4` → `A_BORING1…A_BORING4` at ENA.03).
    pub stages: Vec<StateTimeline>,
    /// Which of them the chain always ends on — `LAST_BORED_STAGE`'s
    /// position — or `None` where the level writes no such stage, in
    /// which case the chain runs its course and hands back to the gait.
    pub last: Option<usize>,
    /// One pass of the rows of the state that wrote the entry word, in
    /// fixed-step ticks: `AC_TIME` read as `lib::tick_sit_trigger`
    /// reads it — the state's clock IS its rows.
    pub entry_ticks: i64,
    /// The root's own rows, and each stage's, at their face value.
    pub root_ticks: i64,
    pub stage_ticks: Vec<i64>,
    /// The wait between two stages — `BORED_CHAIN_GAP_SECONDS`, ours,
    /// in the same ticks.
    pub gap_ticks: i64,
}

/// Read the chain out of the lion's states by the words they write.
/// `None` for every level whose gait names no `AC_TIME` edge, or whose
/// root names no stage behind a `K_GEN` word — those levels are asked
/// nothing, which is what every other level stands at today.
pub(crate) fn load_bored_ladder(
    anims: &[StateTimeline],
    gait: &StateTimeline,
    art_pair: &StateTimeline,
) -> Option<BoredLadder> {
    fn answered<'a>(anims: &'a [StateTimeline], from: &StateTimeline, word: &str) -> Option<&'a StateTimeline> {
        let next =
            from.transitions.iter().find(|(_, _, condition)| condition == word).map(|(target, ..)| target.clone())?;
        anims.iter().find(|state| state.state == next)
    }
    // The entry is the record's own edge, read off the gait or the
    // other half of its art pair — whichever of the two writes it, and
    // its rows ARE the wait.
    let (root, opener) = match answered(anims, gait, "AC_TIME") {
        Some(root) => (root, gait),
        None => (answered(anims, art_pair, "AC_TIME")?, art_pair),
    };
    let mut stages: Vec<&StateTimeline> = Vec::new();
    for word in ["K_GEN1", "K_GEN2", "K_GEN3", "K_GEN4"] {
        let Some(stage) = answered(anims, root, word) else {
            break;
        };
        stages.push(stage);
    }
    if stages.is_empty() {
        return None;
    }
    let last = stages.iter().position(|stage| stage.state == LAST_BORED_STAGE);
    let stage_ticks: Vec<i64> = stages.iter().map(|stage| rows::row_clock_ticks(stage)).collect();
    Some(BoredLadder {
        root: root.clone(),
        stages: stages.into_iter().cloned().collect(),
        last,
        entry_ticks: rows::row_clock_ticks(opener),
        root_ticks: rows::row_clock_ticks(root),
        stage_ticks,
        gap_ticks: (BORED_CHAIN_GAP_SECONDS / PHYS_DT).round() as i64,
    })
}

/// Which part of the chain owns the picture, counted in fixed-step
/// ticks exactly as the ride's wait and the Walkman's sit are
/// (docs/engine-conventions.md, §Row grammar: a state whose rows are
/// only art runs at its own milliseconds, once or looped as written).
#[derive(Clone, Debug)]
pub(super) enum Ladder {
    /// `[A_BORING]`: rows of it left, and the stages still to walk —
    /// the pool drawn by the run's seeded stream, the last stage (when
    /// the level writes one) always at the end (`start_bored_ladder`).
    Root { left: i64, order: Vec<usize> },
    /// One stage: its rows left, its place in the records, and the
    /// stages that follow it.
    Stage { at: usize, left: i64, order: Vec<usize> },
    /// The last stage: its rows, over and over, until any key ends it.
    Final { at: usize },
}

impl Lion {
    /// Seed the chain's draw with the run's seed, as the flock, the
    /// call and the box draws are seeded (`world`): the same `--seed`
    /// replays the same chain, and an unseeded run is as varied as the
    /// sky. Kept a stream of its own on purpose — reading the chain's
    /// draws off another would move that stream's own work, which is
    /// what `creatures::CallDraw` says of the flock's. MIXED, like
    /// `CallDraw` and not like `FlockDraw`, for the reason that
    /// comment gives: this stream's numbers are choices of which stage
    /// draws, not waits, and a bare xorshift64 seeded with a small
    /// number starts by returning small numbers. Its FIRST outputs are
    /// linear in the seed and a chain is only two draws, so the stream
    /// is run on a few steps at the seeding: measured 2026-12-14,
    /// without them one stage of ENA.03's pool never opened a chain
    /// across the first twenty-four seeds; with them every stage of
    /// the pool opens about a third of them.
    pub(crate) fn seed_bored_draw(&mut self, seed: Option<u64>) {
        let asked = seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0x9e37, |elapsed| elapsed.as_nanos() as u64)
        });
        self.ladder_draw = asked.wrapping_add(0x9e37_79b9_7f4a_7c15) | 1;
        for _ in 0..3 {
            self.ladder_draw ^= self.ladder_draw << 13;
            self.ladder_draw ^= self.ladder_draw >> 7;
            self.ladder_draw ^= self.ladder_draw << 17;
        }
    }

    /// THE CHAIN, ASKED OF THE TICK THE GAIT RUNS. The entry is the
    /// record's own edge: the gait's `AC_TIME` word, one pass of its
    /// own rows with nothing asked — the same reading of `AC_TIME` as
    /// ZARIA.01's sit trigger (`lib::tick_sit_trigger`), and the
    /// reason this engine calls it an idle clock. What ends it is any
    /// key, a wound, a mount, or any state of the family that is not
    /// the gait: the records say this at the states themselves (every
    /// one of them writes its key words, and `A_BORING1`/`A_BORING4`
    /// their `AC_BREAK_NEXT` back to the gait), and the owner's
    /// settled word makes it ANY key at the stages that write no break
    /// word — which is this engine's standing order for an animation
    /// state: picture and facing only, never movement, tools, jump,
    /// steering or the body. Between two stages the root holds the
    /// picture for `BoredLadder::gap_ticks`, the engine's wait, longer
    /// than the entry's own clock; the last stage loops its rows until
    /// a key ends it.
    pub(super) fn step_bored_ladder(&mut self, input: &StepInput) {
        let Some(medium) = self.swim_medium.as_ref() else {
            return;
        };
        let Some(chain) = medium.bored.as_ref() else {
            return;
        };
        if asked_to_go(input)
            || self.hit_ticks > 0
            || self.mounted.is_some()
            || !matches!(self.swimming, Some(Swimming::Gliding { .. }))
        {
            self.ladder_idle = 0;
            if self.ladder.take().is_some() {
                log::debug!("the bored chain ends: a key, a wound or another state asks");
            }
            return;
        }
        match self.ladder.take() {
            None => {
                self.ladder_idle += 1;
                if self.ladder_idle >= chain.entry_ticks {
                    self.ladder_idle = 0;
                    self.start_bored_ladder();
                }
            }
            Some(Ladder::Root { left, order }) => {
                if left > 1 {
                    self.ladder = Some(Ladder::Root { left: left - 1, order });
                    return;
                }
                let (Some(head), rest) = (order.first().copied(), order[1..].to_vec()) else {
                    // The pool is spent and the level wrote no last
                    // stage: the chain is over and the gait's picture
                    // stands again. ENA.03 always ends on `0012`.
                    log::debug!("his bored chain is spent: the level writes no last stage");
                    return;
                };
                if Some(head) == chain.last {
                    log::info!("his bored chain opens its last stage: {}", chain.stages[head].state);
                    self.ladder = Some(Ladder::Final { at: head });
                } else {
                    log::info!("his bored chain goes on: {}", chain.stages[head].state);
                    self.ladder = Some(Ladder::Stage { at: head, left: chain.stage_ticks[head].max(1), order: rest });
                }
            }
            Some(Ladder::Stage { at, left, order }) => {
                if left > 1 {
                    self.ladder = Some(Ladder::Stage { at, left: left - 1, order });
                    return;
                }
                if Some(at) == chain.last {
                    log::info!("{} runs its rows until a key ends it", chain.stages[at].state);
                    self.ladder = Some(Ladder::Final { at });
                } else {
                    self.ladder = Some(Ladder::Root { left: chain.gap_ticks.max(1), order });
                }
            }
            Some(ended @ Ladder::Final { .. }) => self.ladder = Some(ended),
        }
    }

    /// Open the chain: the root at its own rows, and the walk order —
    /// the stages except the last, drawn by the run's stream (a coin,
    /// not the fixed alternation the ride's wait needed: the owner
    /// asked for one of these “somehow”, and the same `--seed` still
    /// replays the same chain), then the last stage, if written. The
    /// stream runs on a local: reading the records and moving `self`
    /// are one sequence, not two owners of one fact.
    fn start_bored_ladder(&mut self) {
        let Some(chain) = self.swim_medium.as_ref().and_then(|medium| medium.bored.as_ref()) else {
            return;
        };
        let stage_count = chain.stages.len();
        let last = chain.last;
        let root_ticks = chain.root_ticks;
        let root_state = chain.root.state.as_str();
        let mut order: Vec<usize> = (0..stage_count).filter(|at| Some(*at) != last).collect();
        let mut draw = self.ladder_draw;
        let mut at = order.len();
        while at > 1 {
            at -= 1;
            draw ^= draw << 13;
            draw ^= draw >> 7;
            draw ^= draw << 17;
            let unit = ((draw >> 40) as f32) / (1u64 << 24) as f32;
            let picked = (unit * (at + 1) as f32).min(at as f32) as usize;
            order.swap(at, picked);
        }
        if let Some(last) = last {
            order.push(last);
        }
        log::info!("his gait has asked nothing for its own rows: the bored chain opens on {root_state}");
        self.ladder_draw = draw;
        self.ladder = Some(Ladder::Root { left: root_ticks.max(1), order });
    }

    /// THE CHAIN'S PICTURE, when one is running: the root at its own
    /// rows over and over — the record's picture held between stages —
    /// a stage once through its own rows at their face value, the one
    /// clock every state whose rows are only art runs at here
    /// (`rows::row_clock_ticks` counts the same rows the machine
    /// ends it at, as the ride's wait, the sit and the wear are
    /// counted), and the last stage at its rows again and again. Asked
    /// by `Lion::swim_playback` before the gait, and by nothing else:
    /// the state, the cell and the body stay the gait's throughout,
    /// exactly as a weapon pose runs under the gait (`lion::fire`).
    pub(crate) fn ladder_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let ladder = self.ladder.as_ref()?;
        let chain = self.swim_medium.as_ref()?.bored.as_ref()?;
        Some(match ladder {
            Ladder::Root { .. } => (&chain.root, rows::loop_rows(&chain.root)),
            Ladder::Stage { at, .. } => (&chain.stages[*at], Tempo::LegacyHold),
            Ladder::Final { at } => {
                let stage = &chain.stages[*at];
                (stage, rows::loop_rows(stage))
            }
        })
    }
}
