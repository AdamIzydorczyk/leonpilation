//! The level's fight, in one place (moved out of `main.rs` intact,
//! docs/archive/REFACTOR-PLAN.md P1): what the lion's authored attack states
//! mean — the kit the level's records load, where each blow runs inside a
//! state, and the one tick of the whole fight as the bodies answer each other.
//! The hit law is the record's: a blow lands only inside the rows its state
//! armed with `ATC_ON`…`ATC_OFF`.

use crate::mechanics::{body_push, solid_word};
use crate::tunables::Tunables;
use ll_cook::manifest::{PlacedObject, StateTimeline};

use crate::assets::LevelAssets;
use crate::creatures::{Creature, LionBlow, Phase};
use crate::entities::{
    Balloon, Crown, SurpriseBox, balloon_pop_seconds, box_pop_seconds, crown_twist_seconds, pop_signal_delays,
};
use crate::items::{Inventory, ItemKind};
use crate::level_build::world_size;
use crate::lion::{self, Blow, ENERGY_AT_START, Facing, FightSpec, FightVariant, LION_CONTACT_DAMAGE, Lion, PHYS_DT};
use crate::playback::Animator;
use crate::powerups::{ARMOR_TOUCH, Draw, Effect, Powers};
use crate::sound;
/// Where a lion's own picture's box is: the level asks `lion_body`, a
/// test answers with a plain box. It is asked again for every body in
/// his way, because an earlier push has already moved him and the next
/// meeting is measured from where he got to.
type LionBox<'a> = &'a dyn Fn(&Lion) -> Option<(f32, f32, f32, f32)>;

use crate::playback::{find_timeline, object_state_timeline};
use crate::powerups::{grant, power_effects};
use crate::present::lion_body;
use crate::rows::{TIME_FEED_SCALE, Tempo, row_start_ticks, state_ticks};
use crate::{animal_left_behind, kind_of, lion_strike_box, lose_a_life, object_picture_box};

/// Is a clock position inside one of a state's armed windows? THE
/// one test both directions of a blow pass through: a blow is out
/// only at the rows its own state armed with `ATC_ON`…`ATC_OFF`.
/// The clock and the windows are the caller's and they differ BY
/// LAW — the lion's blows run on fixed-step ticks
/// (`state_blow_spans` → `Lion::fight_hit_open`), an animal's on
/// seconds of its own state (`strike_rows` → `Creature::striking`)
/// — this is the arithmetic they share and nothing else (the
/// feed-scale law of `docs/engine-conventions.md` keeps the feeds
/// named at the call).
pub(crate) fn blow_is_out<T: PartialOrd>(at: T, windows: &[(T, T)]) -> bool {
    windows.iter().any(|(from, to)| *from <= at && at <= *to)
}

/// One blow per gesture: the budget every started attack carries,
/// spent the moment its blow lands and never refilled inside the
/// same gesture. A clock cannot decide this — a strike window
/// outliving the reaction it armed re-lands the SAME attack
/// (the user, 2026-11-30: "spiders and sep can do double hit") —
/// so what answers is the gesture's identity. Both directions of a
/// hit keep the same budget, only keyed differently: a struck
/// creature remembers which of the lion's swings reached it
/// (`Creature::hit_by_lion`, keyed by his `fight_id`), an animal
/// counts and spends its own gestures against him
/// (`Creature::lion_bitten`, keyed by its own `gesture` count).
#[derive(Clone, Copy)]
pub(crate) struct BlowBudget {
    spent: Option<u32>,
}

impl BlowBudget {
    /// Nothing spent: any gesture may still aim its blow.
    pub(crate) const OPEN: Self = Self { spent: None };

    /// Is THIS gesture's blow still unspent?
    pub(crate) fn open(&self, gesture: u32) -> bool {
        self.spent != Some(gesture)
    }

    /// The blow landed: this gesture is spent.
    pub(crate) fn spend(&mut self, gesture: u32) {
        self.spent = Some(gesture);
    }

    /// The blow is armed again — the touch-biter's window opens when
    /// the touch ENDS, so a lion pressed against one is not drained
    /// one grace per blink (`Creature::open_touch_window`).
    pub(crate) fn rearm(&mut self) {
        self.spent = None;
    }
}

/// The lion's attacks, read from his own state records at level load:
/// both weapons he carries — the machete (`A_FIGHT` family, `seq=fight`)
/// and the packa (`A_FG_PACKA` family, `seq=fight2`) — each in the
/// three poses his script chooses between by what he is doing
/// (`A_FIGHT(1)=K_FIRE,K_F1` on the ground, `…_DOWN(1)=…,K_DOWN,…` with
/// Down held, `…_UP(1)=…,K_GEN1,…` on air), plus the recovery
/// (`A_FIGHT_END`) every hand's chain names as its exit. A level whose
/// lion has no such states has no fight at all.
#[derive(Clone, Debug)]
pub(crate) struct FightKit {
    pub(crate) hands: Vec<(ItemKind, [Option<FightSpec>; 3])>,
    /// The lion's own hit reaction (`A_DOSTAL`) in ticks. His script
    /// raises it out of EVERY state (`A_DOSTAL(1)=AC_ENEMY_ATC`), so
    /// this is how long his reel runs — and the reference build's
    /// hit gate (PR-539: the hit must not re-trigger every tick) is
    /// `Lion::hit_from`'s grace of the same length.
    pub(crate) hit_len: i64,
}

impl FightKit {
    /// The attack for the weapon in hand, in the pose the player's
    /// keys say. A hand the level never cooked cannot swing: the
    /// engine would rather do nothing than borrow the other weapon's
    /// art and call it the packa.
    pub(crate) fn spec(&self, held: ItemKind, variant: FightVariant) -> Option<&FightSpec> {
        self.hands.iter().find(|(kind, _)| *kind == held).and_then(|(_, specs)| specs[variant.index()].as_ref())
    }
}

/// The three poses, in the order the kit stores them.
impl FightVariant {
    fn index(self) -> usize {
        match self {
            FightVariant::Ground => 0,
            FightVariant::Down => 1,
            FightVariant::Up => 2,
        }
    }
}

/// The blows one attack state writes, as inclusive spans of its own row
/// list, in the order they run.
///
/// The states name their strikes — the `ATC_ON`…`ATC_OFF` pairs the cook
/// keeps as `atc` — but never say where a blow ENDS, because in the
/// original one press ran the whole state and the state cycled itself.
/// Where the division is, the rows still say it, and these two readings
/// are all it takes over the six attacks the shipped lion writes:
///
/// * A state that arms TWO windows is two blows. The row that carries
///   `ATC_OFF` is the arm coming back, the row after it is the guard he
///   stands at between swings, and everything past that guard is the
///   next blow's own wind-up: `[A_FIGHT]` writes `13,100,ATC_OFF 13,300`
///   and then `14,400 15,300,FC 100,0 17,100,ATC_ON` — a second wind-up
///   and a second strike, armed again at `15…19`.
/// * A state that arms ONE window and writes a `GOTO` has its second
///   blow in that jump. `A_FG_PACKA`'s `15,200,GOTO 8` runs the thrust
///   from row 8 again: the same cycle, which is its second blow. Its
///   first is the state up to that jump, exactly as one press has always
///   run it. `[A_FIGHT_DOWN]` (`12,200,GOTO 7`) and `A_FG_PACKA_DN`
///   (`10,200,GOTO 6`) are the same shape.
/// * A state that arms no window, or writes no second pass, has one
///   blow — the air poses `A_FIGHT_UP` and `A_FG_PACKA_UP`, and the
///   pickaxe cut, which hurt nobody anyway.
///
/// Either way a blow stops at the row the state loops FROM. The rows past
/// that one are walked only when the loop is NOT taken, which is what the
/// state does with the key let go: `[A_FG_PACKA]`'s `6,200 5,200 4,200
/// 3,200 2,200` are its own put-away, and counting them inside the swing
/// is what made the packa take it off mid-punch. See [`own_hide`].
pub(crate) fn state_blow_spans(tl: &StateTimeline) -> Vec<(usize, usize)> {
    let Some(last) = tl.timeline.len().checked_sub(1) else {
        return Vec::new();
    };
    let fork = tl.loops.iter().map(|(row, _)| *row).max().unwrap_or(last).min(last);
    if tl.atc.len() >= 2 {
        let mut spans = Vec::new();
        let mut from = 0;
        for window in &tl.atc[..tl.atc.len() - 1] {
            let cut = window.1.saturating_add(1).min(fork);
            if cut < from || cut >= fork {
                continue;
            }
            spans.push((from, cut));
            from = cut + 1;
        }
        spans.push((from, fork));
        spans
    } else if tl.loops.first().is_some_and(|&(_, target)| target > 0 && target <= last) {
        let (_, target) = tl.loops[0];
        vec![(0, fork), (target, fork)]
    } else {
        vec![(0, last)]
    }
}

/// The state's rows split into the blows [`state_blow_spans`] found:
/// each one a row list of its own, with its length, its strike windows
/// and its `FC` rows converted to ticks from ITS first row. That is what
/// lets the second blow begin in the middle of the state's list and be
/// read by the same laws as the first — the windows are still the rows
/// the state armed with `ATC_ON`…`ATC_OFF` (its one law of damage), and
/// the pull is still the rows it wrote `FC` on.
pub(crate) fn attack_blows(tl: &StateTimeline) -> Vec<Blow> {
    state_blow_spans(tl)
        .into_iter()
        .filter(|(from, to)| from <= to)
        .filter_map(|(from, to)| blow_span(tl, from, to))
        .collect()
}

/// One span of the state's row list as a [`Blow`] of its own.
pub(crate) fn blow_span(tl: &StateTimeline, from: usize, to: usize) -> Option<Blow> {
    {
        let mut rows = tl.clone();
        rows.timeline = tl.timeline[from..=to].to_vec();
        rows.atc.clear();
        rows.loops.clear();
        rows.moves.clear();
        rows.pull.clear();
        if rows.timeline.iter().all(|(_, hold)| *hold == 0) {
            return None;
        }
        // The rows this span armed: the only ticks its blow can
        // land, the original's one law of damage, at the same tick
        // clock its art plays at. A window the state never disarms
        // runs to its last row (`ATC_ON` with no `ATC_OFF`); the
        // blow ends at the row the state loops from, so the window
        // is held to the same row — the arm is still out there.
        let windows = tl
            .atc
            .iter()
            .filter(|(from_armed, _)| *from_armed >= from && *from_armed <= to)
            .map(|(from_armed, until)| {
                let until = (*until).min(to);
                (
                    row_start_ticks(&rows, from_armed - from, TIME_FEED_SCALE),
                    row_start_ticks(&rows, until - from + 1, TIME_FEED_SCALE),
                )
            })
            .collect();
        let pull = tl
            .pull
            .iter()
            .filter(|(row, _, _)| *row >= from && *row <= to)
            .map(|(row, dx, _)| {
                (
                    row_start_ticks(&rows, row - from, TIME_FEED_SCALE).max(1),
                    row_start_ticks(&rows, row - from + 1, TIME_FEED_SCALE).max(1),
                    lion::FC_PX_PER_UNIT * *dx,
                )
            })
            .collect();
        let atk_ticks = state_ticks(&rows, TIME_FEED_SCALE);
        Some(Blow { timeline: rows, atk_ticks, windows, pull })
    }
}

/// What a CHAINED cycle replays of the state's first blow — its strike
/// without the drawing of the weapon. The opening rows of `[A_FIGHT]`
/// (`1,300 2,300 3,300`, frames 1-3 of `seq=fight`) show the lion
/// reaching into his backpack and pulling the machete out; `A_FG_PACKA`
/// opens the same way with the packa coming off his paw. Those rows
/// belong to the FIRST attack — the one that starts when the weapon
/// actually leaves the bag — and a chain cycle must never replay them,
/// because by then the weapon is in the paw already. Where the strike
/// starts the state says for itself, at the one marker this engine
/// already treats as where its attack exists: the first `ATC_ON` row.
/// The cycle variant is the first blow's span cut to begin there, read
/// by the same laws — its window opens at its first tick, its `FC`
/// carry starts with it. ENGINE LAW, named because the row list cannot
/// say which art shows the weapon in hand: the arming row is the only
/// line in the record that marks the strike as begun.
pub(crate) fn cycle_replay(tl: &StateTimeline) -> Option<Blow> {
    let armed = tl.atc.first()?.0;
    let end = state_blow_spans(tl).first()?.1;
    if armed == 0 || armed > end {
        return None;
    }
    blow_span(tl, armed, end)
}

/// The state an attack hands to when its row list runs out, exactly as
/// its own record writes it: the line whose condition is the row-list
/// break. `[A_FIGHT]` names `A_FIGHT_END` (the machete's sheathe), and
/// `[A_FG_PACKA]` names `A_DRAP` — the packa has no sheathe, because it
/// puts itself away (`own_hide`). A state naming none — the crouch poses,
/// which stand back up through their own `A_DRAP(1)=K_GEN1` — ends at its
/// last row.
pub(crate) fn hands_off(timeline: &StateTimeline) -> Option<&str> {
    timeline
        .transitions
        .iter()
        .find(|(target, _, cond)| {
            target.as_str() != timeline.state.as_str()
                && cond.split(',').any(|condition| condition.trim() == "AC_BREAK_NEXT")
        })
        .map(|(target, _, _)| target.as_str())
}

/// The rows an attack state hides its own weapon with: the rows past the
/// row it loops from. They belong to the state and are walked only when
/// the loop is NOT taken. `[A_FG_PACKA]` writes `15,200,GOTO 8` — its
/// thrust again while the key is held — and then, when it is not, walks
/// back down `6,200 5,200 4,200 3,200 2,200` of its own `fight2` sheet:
/// the packa coming off his paw. `[A_FIGHT]` has no such art — the one row
/// past its loop shows the frame it is already on — which is exactly why
/// that record names a sheathe state of its own instead.
pub(crate) fn own_hide(timeline: &StateTimeline) -> Option<StateTimeline> {
    let fork = timeline.loops.iter().map(|(row, _)| *row).max()?;
    let tail = timeline.timeline.get(fork + 1..)?.to_vec();
    let standing = timeline.timeline.get(fork)?.0;
    if tail.is_empty() || tail.iter().all(|(frame, _)| *frame == standing) {
        return None; // no picture of its own: this state hides nothing
    }
    let mut hidden = timeline.clone();
    hidden.timeline = tail;
    hidden.atc.clear();
    hidden.loops.clear();
    hidden.moves.clear();
    hidden.pull.clear();
    hidden.transitions.clear();
    Some(hidden)
}

/// What an attack does when its blows are done — its own hide, the sheathe
/// its record names, or nothing at all. Every hand used to be sent to the
/// machete's `A_FIGHT_END`, which put the packa through a `fight` sheet it
/// never draws and left the crouch poses sheathing a weapon they are not
/// holding; the records answer all three, differently.
pub(crate) fn fight_end(tl: &StateTimeline, anims: &[StateTimeline]) -> Option<(StateTimeline, i64)> {
    if let Some(hidden) = own_hide(tl) {
        let ticks = state_ticks(&hidden, TIME_FEED_SCALE);
        return Some((hidden, ticks));
    }
    if hands_off(tl) != Some("A_FIGHT_END") {
        return None;
    }
    let sheathe = find_timeline(anims, "A_FIGHT_END", "fight")?;
    Some((sheathe.clone(), state_ticks(sheathe, TIME_FEED_SCALE)))
}

pub(crate) fn load_fight(anims: &[StateTimeline]) -> Option<FightKit> {
    let hit_len = find_timeline(anims, "A_DOSTAL", "hit").map_or(1, |tl| state_ticks(tl, TIME_FEED_SCALE)).max(1);
    let mut hands = Vec::new();
    for (kind, states) in [
        (ItemKind::Machete, ["A_FIGHT", "A_FIGHT_DOWN", "A_FIGHT_UP"]),
        (ItemKind::Packa, ["A_FG_PACKA", "A_FG_PACKA_DN", "A_FG_PACKA_UP"]),
    ] {
        let specs: [Option<FightSpec>; 3] = std::array::from_fn(|variant_index| {
            let tl = find_timeline(anims, states[variant_index], "")?.clone();
            let blows = attack_blows(&tl);
            if blows.is_empty() {
                return None;
            }
            let (end_timeline, end_ticks) = match fight_end(&tl, anims) {
                Some((end, ticks)) => (Some(end), ticks),
                None => (None, 0),
            };
            // Does the state raise ITSELF on a press? Its header says:
            // `A_FIGHT(x)=K_FIRE`, `A_FIGHT_DOWN(x)=K_FIRE`,
            // `A_FG_PACKA(x)=K_FIRE`, `A_FG_PACKA_DN(x)=K_FIRE` — the
            // target is the state's own name, the row is `x` (any row
            // of the running state), the key is `K_FIRE`. All four
            // ground states write that line; `[A_FIGHT_UP]` and
            // `[A_FG_PACKA_UP]` write no self-raiser at all and end
            // at row 9 into the jump (`A_JUMP(9)=AC_BREAK_NEXT`), so
            // their attacks end at themselves. The transitions are
            // baked verbatim; this only reads them.
            let chain_on_press = tl.transitions.iter().any(|(target, row, keys)| {
                target == &tl.state && row.as_deref() == Some("x") && keys.split(',').any(|key| key.trim() == "K_FIRE")
            });
            // Whether the key HELD (not only pressed) keeps that chain
            // going. Nothing here tells: all four ground states write the
            // same `X(x)=K_FIRE` self-raiser and the reference build
            // matches such a line against the live key. The two weapons
            // feel different and the player asked for that difference
            // ("long pressing shouldnt work like packa"): the packa's
            // rows are one thrust cycling into the next (`15,200,
            // GOTO 8`) and it runs while the key is down; the machete
            // answers one press per blow. ENGINE LAW, named as one.
            let chain_on_hold = chain_on_press && matches!(kind, ItemKind::Packa);
            Some(FightSpec {
                variant: [FightVariant::Ground, FightVariant::Down, FightVariant::Up][variant_index],
                blows,
                end_timeline,
                end_ticks,
                chain_on_press,
                chain_on_hold,
                cycle_replay: chain_on_press.then(|| cycle_replay(&tl)).flatten(),
            })
        });
        if specs.iter().any(Option::is_some) {
            hands.push((kind, specs));
        }
    }
    (!hands.is_empty()).then_some(FightKit { hands, hit_len })
}

/// The lion with a weapon in hand: the authored attack. The pose is the one
/// his own raisers describe — in the air, with Down held, or the plain
/// ground blow — and the hand is whatever he is holding. The spec the
/// attack runs is left in `active` so the animation and the strike
/// windows can be read back each tick.
///
/// Whether the press BELONGS to the fight is answered, which is not the
/// same as whether it started a swing: a press that lands while a swing
/// is running is kept by `Lion::start_fight` and answered by the next
/// chained blow (or, in a state that does not chain, kept for
/// `fight_queued`), and it is still not a stone to pry or a rock to
/// put the pickaxe into.
pub(crate) fn start_fight(
    lion: &mut Lion,
    kit: &Option<FightKit>,
    inventory: &Inventory,
    down: bool,
    active: &mut Option<FightSpec>,
) -> bool {
    let Some(held) = inventory.selected() else { return false };
    if !matches!(held, ItemKind::Machete | ItemKind::Packa) {
        return false;
    }
    let variant = if !lion.grounded() {
        FightVariant::Up
    } else if down {
        FightVariant::Down
    } else {
        FightVariant::Ground
    };
    let Some(spec) = kit.as_ref().and_then(|kit| kit.spec(held, variant)).cloned() else {
        return false;
    };
    if !lion.start_fight(&spec) {
        return lion.fighting();
    }
    let blow = &spec.blows[lion.fight_blow().min(spec.blows.len() - 1)];
    log::info!(
        "{} attacks ({variant:?}): {} blows, this one {} ticks, strike open at ticks {:?}",
        held.label(),
        spec.blows.len(),
        blow.atk_ticks,
        blow.windows,
    );
    *active = Some(spec);
    true
}

/// The fight, then the balloons and the question-mark boxes, answered
/// once both bodies have moved this tick.
///
/// One law runs through all of it, and it is the original's rather
/// than this engine's: a hit lands only while a state holds its window
/// open — the lion's between his attack's own `ATC_ON`…`ATC_OFF` rows,
/// an animal's while its `A_ATAK` runs — and a bare touch of two
/// bodies never hurts (the reference build's PR-549/PR-553 reading of
/// the shipped lion script). Bodies are the other half of the same
/// record: WHICH ones are bodies is the authored SOLID word
/// (`mechanics::solid_word`), and where there is one the way past an
/// animal is over it.
/// The world's half of one fight tick, as ONE KIT: the state the
/// fight reads and answers, carried to `step_fight` together instead
/// of field by field. The kit's own part is `FightKit`, the level's
/// authored attacks — this borrows it and every other field the
/// fight touches, because `frame` holds `self.lion` borrowed and no
/// `&mut self` can reach this code; the caller builds it from the
/// world's disjoint fields, one borrow per field, nothing owned and
/// nothing reordered.
pub(crate) struct FightState<'a> {
    pub(crate) creatures: &'a mut Vec<Creature>,
    /// The properties this run resolved — the question box
    /// grants and the effects it starts read their numbers here.
    pub(crate) props: &'a Tunables,
    /// The level's authored attacks, if its lion's records carried
    /// any — the same kit `load_fight` wrote at level load.
    pub(crate) fight: Option<&'a FightKit>,
    /// The attack the running swing runs, left by `start_fight`.
    pub(crate) active: &'a mut Option<FightSpec>,
    pub(crate) balloons: &'a mut [Balloon],
    pub(crate) surprises: &'a mut [SurpriseBox],
    pub(crate) draw: &'a mut Draw,
    pub(crate) powers: &'a mut Powers,
    pub(crate) crowns: &'a mut [Crown],
    pub(crate) inventory: &'a mut Inventory,
    pub(crate) object_anims: &'a mut [Option<Animator>],
    pub(crate) hidden: &'a mut Vec<usize>,
    pub(crate) left_behind: &'a mut Vec<(usize, f32, f32, Facing)>,
    /// The run's word that the level is done: raised by the death of an
    /// animal whose own `A_DEAD` writes `GEN AC_XCHG_LEVEL` once that
    /// death's rows have run (`Creature::death_asks_level_change`) —
    /// the level ending itself from inside its records, where no lion
    /// departs (the ZARIA.02 census, docs/roadmap, 2026-12-03).
    pub(crate) level_change_asked: &'a mut bool,
    /// The run's crown pieces, raised by a `GEN AC_SHOW_CROWN` written on
    /// the rows of a dying animal — ZARIA.02's crocodile, and the level's
    /// own word for the crown its belt draws (see
    /// `Creature::words_of_the_running_state`).
    pub(crate) crown_parts: &'a mut u32,
    pub(crate) lives: &'a mut u32,
    pub(crate) checkpoint: &'a mut (f32, f32),
    pub(crate) departure_ticks: i64,
    pub(crate) death_ticks: i64,
    pub(crate) sound: &'a sound::Sound,
    pub(crate) level: &'a LevelAssets,
    /// The balloon ride this level's lion states author, read whole at
    /// load, and the balloon his own record placed: the turned crown
    /// asks ONE signal — `K_GEN1` — of whoever's record listens, and
    /// the RAN.01 lion's does (his census answer 6). A lion that
    /// listens to nothing has no chain, and these fields are `None`.
    pub(crate) ride: Option<&'a lion::BalloonRide>,
    pub(crate) mount: Option<usize>,
    /// The level's `sufity=` lines as `(left, right, top)` — the ride's
    /// roof is the level's own (RAN.01 census answer 5).
    pub(crate) roof: &'a [(f32, f32, f32)],
    /// Whether this level's own records state an ending — read at load
    /// with the level's other leaving records
    /// (`level_build::states_its_own_end`).
    /// The far face of the world answers only behind a `false`: the order
    /// a level's end is asked in is its states, then its regions, then
    /// its edge (the RAN.01 census answer 7, docs/roadmap/v0.3-0.9.md).
    pub(crate) states_its_own_end: bool,
}

// The lion's authored attack states, branch for branch, at the row
// the record gives each of them (docs/gameplay-mechanics.md, "Combat
// — one press, one blow, and the hands keep their own endings").
// The 2026-12-02 argument split left these branches here on purpose:
// the state machine IS this sequence of row checks. The 2026-12-06
// split kept that sequence and named its families: one `answer_the_*`
// part per family below, called in the order its rows were asked,
// every branch verbatim.
pub(crate) fn step_fight(lion: &mut Lion, state: &mut FightState<'_>) {
    // One part per family, in the order the rows are asked.
    answer_the_lions_blow(lion, state);
    answer_the_animals_rows(state);
    answer_their_blows(lion, state);
    answer_the_balloons(lion, state);
    answer_the_question_boxes(lion, state);
    answer_the_crowns(lion, state);
    answer_the_levels_endings(lion, state);
}

/// /// The lion's own blow, only at the rows his state armed it, the
/// /// armor's touch while it runs, and the hand-off that drops the
/// /// running swing when he is out of a fight.
fn answer_the_lions_blow(lion: &mut Lion, state: &mut FightState<'_>) {
    // The fields keep the names they had in one body, so every line
    // below is verbatim from it.
    let level = state.level;
    let creatures = &mut *state.creatures;
    let powers = &mut *state.powers;
    let left_behind = &mut *state.left_behind;
    let active = &mut *state.active;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // His blow, only at the rows his own state armed it.
    if lion.fight_hit_open()
        && let Some(body) = lion_body(level, lion, held)
    {
        let strike = lion_strike_box(body, lion.facing);
        for creature in creatures.iter_mut() {
            if creature.phase() == Phase::Dying || !boxes_hit(strike, creature.body_box()) {
                continue;
            }
            let before = creature.hp();
            if !creature.hit_by_lion(lion.fight_id(), LION_CONTACT_DAMAGE, LionBlow::Blade) {
                continue; // this swing already spent its hit on this body
            }
            log::info!(
                "the lion's blow lands on the {} at ({:.0},{:.0}): life {} -> {}{}",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
                before,
                creature.hp(),
                if creature.phase() == Phase::Dying { ", it dies" } else { "" }
            );
            if creature.phase() == Phase::Dying {
                // What the animal's own record carried comes down with
                // the animal. The level writes the rhino's picture inside
                // the rhino — `NOSOROG,…` then its properties then
                // `PICT,panc.seq,20,29` — and the only place that means
                // anything for the rest of the level is where the animal
                // fell: its place, the level its feet stood on, and its
                // facing, because that is the frame of art the picture
                // takes the place of (`fallen_picture_place`).
                animal_left_behind(&level.manifest, objects, creature, left_behind);
                // What its death sounds like, if the level said, is asked
                // by the dying state itself (`Creature::just_asked`).
            }
        }
    }

    // The predator's armor: while it runs, his own body is the blow. The
    // game's book says one touch ends an animal ("When invincible Leon
    // defeats enemies just by touching them once"), so the touch carries
    // that animal's own life and `hit_by_lion` ends it; `ARMOR_TOUCH` is
    // one id, so no body is ended twice. The book's exception — "bosses
    // may still require few hits" — is open work: it needs a class that
    // says it is a boss, and no readable data does (this level places
    // none).
    if powers.active(Effect::Invincibility)
        && let Some(body) = lion_body(level, lion, held)
    {
        for creature in creatures.iter_mut() {
            // The meet is the one the animal itself uses against him: its
            // own reach box against his body (`Creature::attack_box`). A
            // body that is solid against his is pushed out of his, so
            // their bodies never overlap, and this is the only reach the
            // level's own geometry has for a touch — which is also why a
            // rhino can bite him and his armor can answer it.
            if creature.phase() != Phase::Alive || !boxes_hit(creature.attack_box(), body) {
                continue;
            }
            let life = creature.hp().max(0.0);
            if !creature.hit_by_lion(ARMOR_TOUCH, life, LionBlow::Blade) {
                continue;
            }
            log::info!(
                "the lion's armor ends the {} at ({:.0},{:.0}): it reached him",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line
            );
            if creature.phase() == Phase::Dying {
                animal_left_behind(&level.manifest, objects, creature, left_behind);
            }
        }
    }
    if !lion.fighting() {
        *active = None;
    }
}

/// /// What an animal sounds like and what its rows signal: asked on the
/// /// clock its own art plays, the `GEN` words answered by name here.
fn answer_the_animals_rows(state: &mut FightState<'_>) {
    let creatures = &mut *state.creatures;
    let sound = state.sound;
    let level = state.level;
    let objects = &level.manifest.objects;
    let crown_parts = &mut *state.crown_parts;
    let level_change_asked = &mut *state.level_change_asked;
    // What an animal sounds like is written on its own state: `sample=`
    // names a row of the level's list and `smpauto` on one of the state's
    // rows says where in the state to ask it. So the animal ASKS, on the
    // clock its own art plays at, and this is where the level's rows for
    // being hit and for dying are heard at all — `nosor` is the rhino's
    // pain and `sep` the vulture's, and both are plain calls with no
    // `-at`/`-de` shape to their names, which is why the name law could
    // never reach them. An animal the level said nothing about is silent
    // (its vultures have no death row: `no sepde` is the record, not an
    // oversight here).
    for creature in creatures.iter_mut() {
        if let Some(row) = creature.just_asked() {
            sound.play_index(row);
        }
        // THE SAME ROWS ALSO SPEAK TO THE GAME. A `GEN <word>` written on
        // a state's rows is the level signalling from inside an animation
        // (`Creature::words_of_the_running_state`, `ObjectAnim::signals`),
        // and it is asked where its record puts it — no earlier, no later,
        // and once. Which words mean what is decided HERE, by name, and
        // nothing else in this engine invents a word: ZARIA.02's
        // crocodile writes `AC_SHOW_CROWN` on the FIRST row of its
        // `[A_DEAD]` — the crown, with the part that level's ending wins,
        // before its dying art has run a row (asked 2026-12-05: "after
        // defeat crocodile should appears crown on the screen with first
        // recovered part before start animation") — and
        // `AC_XCHG_LEVEL` on its LAST, the level's word that this death
        // ends the level. A word no part of this engine answers is said
        // out loud rather than kept: a clean run has no such line.
        for word in creature.just_asked_words() {
            let animal = kind_of(objects, creature.src_index);
            match word.as_str() {
                "AC_SHOW_CROWN" => {
                    *crown_parts += 1;
                    log::info!(
                        "the {animal}'s own death rows write AC_SHOW_CROWN: the crown appears on the screen, part {} of the run's crown",
                        *crown_parts
                    );
                }
                "AC_XCHG_LEVEL" if !*level_change_asked => {
                    log::info!(
                        "the lion has beaten the level's last {animal}: its own death's rows write AC_XCHG_LEVEL — the level's word to change the level",
                    );
                    *level_change_asked = true;
                }
                "AC_XCHG_LEVEL" => *level_change_asked = true,
                other => log::warn!("the {animal}'s rows write the level word {other}; nothing here answers it"),
            }
        }
    }
}

/// /// The animals' blows against him, the life spent when his energy is
/// /// out, and the bodies in his way.
fn answer_their_blows(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let creatures = &mut *state.creatures;
    let powers = &mut *state.powers;
    let lives = &mut *state.lives;
    let checkpoint = &mut *state.checkpoint;
    let death_ticks = state.death_ticks;
    let sound = state.sound;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Their blows. An animal with an attack state bites at the strike of
    // its own rows — the wind-up before it and the pull-back after it
    // reach nobody, whatever the animal's box says (see
    // `Creature::striking`). An animal the level wrote `damage=` for and
    // gave no attack state — every fish in this lake — has no rows to
    // carry a bite, so its body is the bite (`Creature::bites_on_
    // contact`), and what keeps it honest is the lion's own grace after
    // a hit, not a second clock. An animal still inside ITS own hurt
    // window — blinking from a blow that just landed — answers nothing
    // either: the blink means nobody is home to bite. What is NOT kept
    // off him is a gesture that was already running when the blow landed:
    // the animal began that bite before it was struck, and the gesture an
    // animal is in is its own (`Creature::may_bite_now`, 2026-12-05 —
    // the half of the crocodile's fight that lets it answer).
    if let Some(lion_box) = lion_body(level, lion, held) {
        for creature in creatures.iter_mut() {
            if !creature.may_bite_now() {
                continue;
            }
            let (from_rows, from_body) = (creature.striking(), creature.bites_on_contact());
            if !from_rows && !from_body {
                continue;
            }
            // The attack box is the reach when the rows are what put the
            // blow out; with no rows, the reach is the body he walked
            // into.
            let reach = if from_rows { creature.attack_box() } else { creature.body_box() };
            if !boxes_hit(reach, lion_box) {
                // For a touch-biter the touching IS the attack: the
                // blow is armed again when the touch ends, so one
                // press of the lion cannot be drained one hit per
                // blink. A row-armed animal re-arms at its next
                // attack, never mid-window (`Creature::open_touch_
                // window`).
                if from_body {
                    creature.open_touch_window();
                }
                continue;
            }
            // And ONE started attack puts ONE blow on the lion —
            // `hit_by_lion`'s per-swing budget, this way round. His
            // own grace window was the only thing between the aims of
            // a single strike window, and where the window outlasts
            // his reaction the same attack hit him twice: "spiders
            // and sep can do double hit" (the user, 2026-11-30).
            if creature.lion_bitten() {
                continue;
            }
            let dmg = creature.attack_damage();
            if !powers.takes_damage() {
                // Invisibility ("Enemies don't damage us with their
                // attacks or on contact") and the armor both answer here:
                // the blow reaches him and takes nothing. What is NOT an
                // animal — the water, a fall, a pit — is not this loop,
                // and no effect keeps those off him.
                log::debug!(
                    "the {} bites at the lion at ({:.0},{:.0}) and takes nothing",
                    kind_of(objects, creature.src_index),
                    creature.centre,
                    creature.foot_line
                );
                continue;
            }
            let landed = answer_blow(creature, lion, dmg, hit_len);
            if landed {
                // Row 12 of the level's list is `au.wav` — the lion's own
                // cry, and the only row in it that is a cry. It answers
                // the hit, not the animal that dealt it.
                sound.play("au.wav");
                log::info!(
                    "the {} hits the lion for {dmg:.0} at ({:.0},{:.0}): energy {:.0}",
                    kind_of(objects, creature.src_index),
                    creature.centre,
                    creature.foot_line,
                    lion.energy(),
                );
            } else {
                log::debug!(
                    "the {} bites at the lion at ({:.0},{:.0}) and his grace takes the blow",
                    kind_of(objects, creature.src_index),
                    creature.centre,
                    creature.foot_line
                );
            }
        }

        // Out of energy: a life is spent, and the next one starts again
        // at the last spot he marked — the level's start until he reaches a
        // crown, that crown's spot after — the same law the pit is answered
        // with (see `lose_a_life`).
        if lion.out_of_energy() {
            lose_a_life(lives, lion, *checkpoint, "out of energy", death_ticks);
        }

        // Bodies in the lion's way: what a meeting does is said in
        // `push_lion_off_bodies`, and his box is the one the bites
        // above already needed.
        push_lion_off_bodies(lion, creatures, objects, &|lion| lion_body(level, lion, held));
    }
}

/// /// The balloons: his box against the picture the placement draws, the
/// /// heal, the pop and its state.
fn answer_the_balloons(lion: &mut Lion, state: &mut FightState<'_>) {
    let props = state.props;
    let level = state.level;
    let balloons = &mut *state.balloons;
    let hidden = &mut *state.hidden;
    let sound = state.sound;
    let object_anims = &mut *state.object_anims;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Balloons. The reference build's shipped pickup path (PR-536) is
    // exact about these: at full energy the pickup is skipped outright,
    // it gives +32 and never past 100, and it is taken once. What it
    // asks of the balloon is a point, `pos` + (10,10) — the middle of
    // the object's box — and this engine copied that point.
    //
    // ENGINE LAW, and a stated deviation: the meet is his box against
    // the PICTURE the placement draws, which is what the crown, the
    // palm crowns and the catapult answer — all four classes the
    // reference build grounds on the same `K_GEN1` signal, "his box
    // meets the object's". A single point is not a thing the player
    // can aim at, and here it stops being a detail: the balloon at
    // (1542,272) is a 24×49 picture, its point 51 px below the end of
    // the platform beside it, and no walk, jump or drop from that
    // platform ever put that one point inside the lion. The level
    // placed a balloon that could not be reached.
    for balloon in balloons {
        if let Some(left) = &mut balloon.popped {
            *left = (*left - PHYS_DT).max(0.0);
            // The word its own pop writes on its row — RAN.01's
            // `A_DEAD` ends `6,100,GEN K_GEN2`, the very word his
            // flight asks for a landing — arrives at the clock of that
            // row, the same clock its art plays at: one signal, raised,
            // and every record that listens answers it.
            let mut asked: Vec<String> = Vec::new();
            for (due, word) in balloon.pop_signals.iter_mut() {
                *due -= PHYS_DT;
                if *due <= 0.0 {
                    asked.push(word.clone());
                }
            }
            balloon.pop_signals.retain(|(due, _)| *due > 0.0);
            for word in asked {
                lion.balloon_signal(&word);
            }
            if *left <= 0.0 && !hidden.contains(&balloon.src_index) {
                // The pop has played out: the placement is gone, the
                // way a picked-up fruit's is.
                hidden.push(balloon.src_index);
            }
            continue;
        }
        // Full, and the balloon is left hanging: the original does not
        // pop it, and it is there to be popped later. CITED OVERRIDE
        // (the RAN.01 census answer 5, 2026-12-06): while the balloon
        // ride carries him, the meet pops it whatever his energy. The
        // class script answers the meet signal with `A_DEAD` ungated;
        // the chain ends ONLY at a popped balloon's own word; and a
        // ride that cannot end is unplayable — the energy gate is the
        // PR-536 heal law, and playability outranks the literal
        // reading of it. The heal still answers wherever it can.
        let riding = lion.riding();
        if !riding && lion.energy() >= ENERGY_AT_START {
            continue;
        }
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(picture) = object_picture_box(&level.manifest, &objects[balloon.src_index]) else {
            continue;
        };
        if !boxes_hit(picture, lion_box) {
            continue;
        }
        if !lion.heal(props.balloon_energy) && !riding {
            continue;
        }
        balloon.popped = Some(balloon_pop_seconds(objects, balloon.src_index, props.fallback_state_seconds));
        balloon.pop_signals = pop_signal_delays(objects, balloon.src_index);
        // Row 14 is `balon.wav`. The class here is `BAL` and its art is
        // `balonik.ani` — `balonik`, "little balloon" — and the row is the
        // level's own word for the same thing: this is the one act a balloon
        // has, and it names its pop.
        sound.play("balon.wav");
        // The pop is the level's own state: its `A_DEAD` (`bal_dym`),
        // played once and held while its rows run out.
        let tl = object_state_timeline(&objects[balloon.src_index], "A_DEAD");
        if let (Some(tl), Some(Some(anim))) = (tl.as_ref(), object_anims.get_mut(balloon.src_index)) {
            anim.set_timeline(tl, Tempo::LegacyHold);
            anim.restart();
        }
        log::info!("the balloon at ({:.0},{:.0}) pops: energy {:.0}", balloon.centre, balloon.foot_line, lion.energy());
    }
}

/// /// The question-mark boxes: their charges, the authored pop, and the
/// /// effect drawn from what this level can honour.
fn answer_the_question_boxes(lion: &mut Lion, state: &mut FightState<'_>) {
    let props = state.props;
    let level = state.level;
    let surprises = &mut *state.surprises;
    let hidden = &mut *state.hidden;
    let sound = state.sound;
    let draw = &mut *state.draw;
    let powers = &mut *state.powers;
    let lives = &mut *state.lives;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Question-mark boxes: the level placed the box, authored what it
    // holds (`count=`, `effects=`) and authored the pop that follows a
    // pick (`A_WAIT`, `time=350`) — see `SurpriseBox`. A pick spends one
    // charge, and a box that still has one is ready again when its own
    // `A_WAIT` has run out. What it hands over is drawn from the effects
    // THIS level can honour — the game's instruction book calls it a
    // random effect — and a box that finds nothing the lion can take now
    // spends itself anyway and says so. The meet is the one every other
    // pickup on this verb uses: his box against the box of the picture
    // the level placed (see the balloons above).
    for surprise in surprises {
        if surprise.tick(PHYS_DT) && !hidden.contains(&surprise.src_index) {
            // The last pick's pop has played out: the original wrote
            // `-1` into the box's own energy when it spent that charge,
            // and an object with no energy is gone.
            log::info!(
                "the question-mark box at ({:.0},{:.0}) is out of picks and goes",
                surprise.centre,
                surprise.foot_line
            );
            hidden.push(surprise.src_index);
        }
        if surprise.popping() {
            continue;
        }
        if surprise.charges == 0 {
            continue; // `0x3e6b6`: an empty box does nothing
        }
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(picture) = object_picture_box(&level.manifest, &objects[surprise.src_index]) else {
            continue;
        };
        if !boxes_hit(picture, lion_box) {
            continue;
        }
        surprise.spend(box_pop_seconds(objects, surprise.src_index));
        // The box's sound is the one its OWN placement authored — both of
        // this level's `SURPRISE` lines write `sample=19`, and its row is
        // `surprise.wav`. It plays whether or not the box had anything to
        // hand over: the word is on the opening, not on the gift.
        if let Some(sample) = objects[surprise.src_index].sound {
            sound.play_index(sample);
        }
        let pool = power_effects(objects);
        let given = draw.give(&pool, |effect| grant(effect, lion, powers, lives, props));
        match given {
            Some(effect) => {
                log::info!(
                    "the question-mark box at ({:.0},{:.0}) opens: {} — energy {:.0}, {} lives",
                    surprise.centre,
                    surprise.foot_line,
                    effect.label(),
                    lion.energy(),
                    *lives
                );
                // What runs for a while says how long, so a scenario can
                // ask for the moment it stops.
                if let Some(seconds) = effect.duration(props) {
                    log::info!(
                        "the lion is under {} for {} steps ({:.1} s)",
                        effect.label(),
                        powers.steps_left(effect),
                        seconds
                    );
                }
            }
            None => {
                log::info!(
                    "the question-mark box at ({:.0},{:.0}) opens on nothing it can give",
                    surprise.centre,
                    surprise.foot_line
                )
            }
        }
    }
}

/// /// The crowns: `K_GEN1` answered with `A_TWIST`, and the marked spot
/// /// that becomes the checkpoint.
fn answer_the_crowns(lion: &mut Lion, state: &mut FightState<'_>) {
    let props = state.props;
    let level = state.level;
    let crowns = &mut *state.crowns;
    let checkpoint = &mut *state.checkpoint;
    let sound = state.sound;
    let object_anims = &mut *state.object_anims;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Crowns. Their own record says a crown answers `K_GEN1` — the
    // meet signal, raised when his box meets the crown's picture — with
    // `A_TWIST`, 31 rows of 200 ms, and takes nothing: its `A_DEAD`
    // names no frame. So the touch plays its rows and marks the spot
    // (see `Crown` for why that is a checkpoint here) — and since those
    // rows lead nowhere else, the marked crown goes on turning.
    for crown in crowns {
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(crown_box) = object_picture_box(&level.manifest, &objects[crown.src_index]) else {
            continue;
        };
        let met = boxes_hit(crown_box, lion_box);
        // The meet signal rings WHILE the boxes meet — it is no edge —
        // and it rings of every record that listens. The crown's own
        // answered it below with `A_TWIST`; the RAN.01 lion answers it
        // from his ground states with `A_MA_KORONE`, puts the turned
        // crown on, and from inside that state the balloon chain opens
        // (his census answer 6). A lion who reached the crown in the
        // air, where no state of his answers it, is not refused: the
        // ask stands while the meet stands, and the chain opens the
        // first tick a ground state can answer — walking away from a
        // turned crown he touched mid-hop is not a lost ride. ZARIA's
        // lions listen to nothing: no chain, no call.
        if met
            && let (Some(ride), Some(mount)) = (state.ride, state.mount)
            && let Some(mount_box) = object_picture_box(&level.manifest, &objects[mount])
        {
            lion.call_balloon(ride, mount_box, state.roof);
        }
        // A crown he has turned is finished with: `A_TWIST` writes no
        // gate and no transition of its own, so it IS the state the
        // placement is in now — its rows cycle for as long as the level
        // runs — and the spot it marked is marked. Nothing puts it back
        // and nothing re-arms it.
        if crown.turned || !met {
            continue;
        }
        crown.turned = true;
        *checkpoint = (crown.centre, crown.foot_line);
        // And the sound its placement authored: this level's `KORONA`
        // line writes `sample=18`, whose row is `korona.wav` — the file
        // is named for the thing, exactly as the placement is.
        if let Some(sample) = objects[crown.src_index].sound {
            sound.play_index(sample);
        }
        // His state, at its own row clock: the authored rows are ticks
        // of the original's 100-unit clock, not milliseconds (see
        // `TIME_FEED_SCALE`), so one turn is a uniform cycle of exactly
        // the length those rows come to — and `Tempo::Cycle` LOOPS,
        // which is what the record says to do here: the state names no
        // way out of itself, so the crown keeps turning.
        let seconds = crown_twist_seconds(objects, crown.src_index, props.fallback_state_seconds);
        let tl = object_state_timeline(&objects[crown.src_index], "A_TWIST");
        if let (Some(tl), Some(Some(anim))) = (tl.as_ref(), object_anims.get_mut(crown.src_index)) {
            anim.set_timeline(tl, Tempo::Cycle(seconds));
            anim.restart();
        }
        log::info!("the crown at ({:.0},{:.0}) turns: a lost life comes back there", crown.centre, crown.foot_line);
    }
}

/// /// The level's endings: the departure a held death asks, the two
/// /// endings for a dead animal, its `AC_XCHG_LEVEL` word, and the
/// /// removal that follows.
fn answer_the_levels_endings(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let creatures = &mut *state.creatures;
    let departure_ticks = state.departure_ticks;
    let hidden = &mut *state.hidden;
    let level_change_asked = &mut *state.level_change_asked;
    let states_its_own_end = state.states_its_own_end;
    let objects = &level.manifest.objects;
    // The level's ending. An animal whose own death state is a hold is
    // never taken out (see `Creature::death_holds`: its `A_DEAD` waits
    // on a condition that never fires), so beating it is not a kill — it
    // is the last thing the level asks of him. What answers it is the
    // lion's own record, `A_ODLOT` (`seq=end`): the departure, the
    // animal taking him and going off with him. Its frames ARE the two
    // of them together, so the animal's own placement stops being drawn
    // here — one picture of one event.
    if let Some(creature) = creatures.iter().find(|creature| creature.phase() == Phase::Dying && creature.death_holds())
        && lion.start_departure(departure_ticks)
    {
        hidden.push(creature.src_index);
        log::info!(
            "the lion has beaten the level's last {}: it takes him and flies away",
            kind_of(objects, creature.src_index),
        );
    }

    // Two endings for a dead animal, and the level decides which: the
    // body came down and its dying rows are done, or the body is still
    // falling and the bottom edge of the map is what takes it. The
    // second is the bird's: it is beaten over a gap in its own perch,
    // and the player is meant to see it drop out of the picture rather
    // than have it blink out in mid-air (`Creature::dying_finished`,
    // `Creature::left_the_level`).
    let (world_width, world_height) = world_size(level);
    for creature in creatures.iter().filter(|creature| creature.left_the_level(world_height)) {
        log::info!(
            "the {} is out of the level at ({:.0},{:.0}): the map's bottom edge took it",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line
        );
    }
    for creature in creatures.iter().filter(|creature| creature.dying_finished() && creature.death_left_the_ground()) {
        log::info!(
            "the {} comes down at ({:.0},{:.0}): its own death record took it off its perch",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line
        );
    }
    let gone: Vec<usize> = creatures
        .iter()
        .filter(|creature| creature.dying_finished() || creature.left_the_level(world_height))
        .map(|creature| creature.src_index)
        .collect();
    // The other ending, said by the animal's own record: a death whose
    // rows write `GEN AC_XCHG_LEVEL` is the level's word that beating
    // this animal ENDS the level — no departure, no lion carried off
    // (ZARIA.02's crocodile; the census, docs/roadmap, 2026-12-03). The
    // word is asked at the row it stands on, which is the last of the
    // death's rows — so the door is raised as those rows end (see
    // `Creature::words_of_the_running_state`). This half of the answer is
    // for the case where the rows never finish: a body the level took
    // away, or one that sank out of it, still carries the word, so its
    // ending asks the door too. The run-state mirror and the ending's
    // walk answer this as they answer a departure: one ending state, two
    // ways a level can say it has one.
    if let Some(creature) = creatures.iter().find(|creature| {
        creature.death_asks_level_change() && (creature.dying_finished() || creature.left_the_level(world_height))
    }) {
        if !*level_change_asked {
            log::info!(
                "the lion has beaten the level's last {}: its own death's rows write AC_XCHG_LEVEL — the level's word to change the level",
                kind_of(objects, creature.src_index),
            );
        }
        *level_change_asked = true;
    }
    // The last door in the order an end is asked in — the level's edge.
    // The clause and the whole reason it answers only here are in
    // `answer_the_levels_edge`.
    answer_the_levels_edge(lion, world_width, states_its_own_end, level_change_asked);
    if !gone.is_empty() {
        creatures.retain(|creature| !creature.dying_finished() && !creature.left_the_level(world_height));
        hidden.extend(gone);
    }
}

/// The last door in the order an end is asked in: a level's end is what
/// its STATES, then its REGIONS, then its EDGE write (docs/roadmap/
/// v0.3-0.9.md, the RAN.01 census answer 7, which states this law with
/// its why). RAN.01 states neither kind of ending — no `A_CHANGE_LEVEL`
/// in its state table, no `A_ODLOT`, no `AC_XCHG_LEVEL` in any
/// placement, and `regions: []`, measured state by state on 2026-12-06 —
/// but it DOES state where its world ends: `ran.blk`'s last face at
/// x=28880 and its own rectangle, which the cook carries as the bundle's
/// `world_size`. So reaching that face IS this level's word that it is
/// over: the same door the animal's word raises, no new state, no
/// per-level branch, and the level's own `level_end` film asked by the
/// flow that already runs. `states_its_own_end` was read at load from
/// those records, which is what keeps ZARIA.01 and ZARIA.02 ending
/// exactly as their acceptance pinned them; and a lion already carried
/// off by an ending state is not asked to end his level a second time.
fn answer_the_levels_edge(lion: &Lion, world_width: f32, states_its_own_end: bool, level_change_asked: &mut bool) {
    if *level_change_asked || states_its_own_end || lion.departing() || lion.departed() {
        return;
    }
    if !lion.reached_the_levels_far_face(world_width) {
        return;
    }
    log::info!(
        "the lion stands at the level's far face at ({:.0},{:.0}): its own edge ends it",
        lion.centre,
        lion.foot_line
    );
    *level_change_asked = true;
}

/// What an animal's blow does when its reach covers him: it lands, or
/// his grace takes it — and the gesture is spent EITHER way, so the
/// same attack has no second bite waiting for the window to close
/// (`Creature::lion_bitten`, and the record it overrides in
/// `docs/gameplay-mechanics.md` §Animals; the user, 2026-12-02:
/// "hitling lion during blinking(iframe) still invoke animation of
/// getting hit and lion is pushable").
pub(crate) fn answer_blow(creature: &mut Creature, lion: &mut Lion, damage: f32, hit_len: i64) -> bool {
    let landed = lion.hit_from(creature.centre, damage, hit_len);
    creature.note_lion_bite();
    landed
}

/// The animals' bodies against the lion's. WHICH state is WHICH kind of
/// body is authored, state by state (`solid_word`); THAT an animal on the
/// level's ground is a body at all is this engine's law, word or no word
/// (the `bites_on_contact` default below). What a meeting does is the
/// reference build's own shape push (`body_push`). Out through the
/// side he is on, and only once the meeting is really a sideways one:
/// the boxes must overlap on BOTH axes, and the axis to separate along
/// is the shallower overlap. A meeting whose shallower side is the
/// vertical one is from above or below, and these bodies never hold
/// anyone up, so it moves nobody; only a body that does NOT give way
/// stops him dead (the original counts a velocity impulse there and
/// stops nothing).
///
/// And the blink's countdown keeps those bodies off him too, not just
/// the bites: a body that is not there to hurt him is not there to
/// shove him sideways either. The engine already says the blink means
/// nobody is home to be bitten; being dragged along by the animal that
/// just hit him while his own picture was visibly flickering is what
/// the player refused ("during i-frame phisical efect should also dont
/// touch not only give no demage", the user, 2026-11-30). The window
/// IS the reaction's rows — the same one `hit_from` armed — and the
/// moment it ends, bodies meet him again.
pub(crate) fn push_lion_off_bodies(
    lion: &mut Lion,
    creatures: &mut [Creature],
    objects: &[PlacedObject],
    body_of: LionBox<'_>,
) {
    if lion.in_hit_window() {
        return;
    }
    for creature in creatures.iter_mut() {
        if creature.phase() == Phase::Dying {
            continue;
        }
        // WHICH kind of body the state says it is, as the record's
        // SOLID-family word answers it: `Some(true)` for SOLID (neither
        // side gives way), `Some(false)` for SEMI_SOLID (it gives way),
        // `None` for a state that writes no word. No word is no longer
        // no body — an animal that stands on the level's ground is one
        // whatever its record wrote, of the giving-way kind
        // (`Creature::is_body`, where the why is written).
        let authored = objects
            .get(creature.src_index)
            .and_then(|object| object.anims.get(creature.active_anim()))
            .and_then(|anim| solid_word(anim.solid.as_deref()));
        let Some(is_solid) = authored.or_else(|| creature.is_body().then_some(false)) else {
            continue;
        };
        let body = creature.body_box();
        if lion.foot_line <= body.1 {
            continue;
        }
        let here = match body_of(lion) {
            Some(body) => body,
            None => break,
        };
        let (overlap_across, overlap_line) =
            ((here.2 - body.0).min(body.2 - here.0), (here.3 - body.1).min(body.3 - here.1));
        if overlap_across <= 0.0 || overlap_line <= 0.0 || overlap_across >= overlap_line {
            continue;
        }
        let shove = if lion.centre < creature.centre { -1.0 } else { 1.0 } * body_push(is_solid, overlap_across);
        if shove == 0.0 {
            continue;
        }
        lion.centre += shove;
        if is_solid && (lion.speed_across > 0.0 && shove < 0.0 || lion.speed_across < 0.0 && shove > 0.0) {
            lion.speed_across = 0.0;
        }
    }
}

/// Two rectangles answering to each other — the same test the original
/// runs for every hit and every pickup, the one its own code calls
/// `rect_class_answer` (reference: ported ll_level.c). Everything the
/// lion can pick up, pop or answer is reached through this one test —
/// his box and the box of the picture the level placed, no smaller and
/// no larger (see the balloons for why a single point is not a thing a
/// player can aim at).
pub(crate) fn boxes_hit(from_box: (f32, f32, f32, f32), to_box: (f32, f32, f32, f32)) -> bool {
    from_box.0 < to_box.2 && from_box.2 > to_box.0 && from_box.1 < to_box.3 && from_box.3 > to_box.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tunables::Tunables;

    use crate::creatures;
    use crate::creatures::LionStance;
    use crate::rows;
    use crate::terrain::Terrain;
    use ll_cook::manifest::Manifest;
    use ll_cook::manifest::PointI32;
    use std::path::Path;
    #[test]
    fn the_blow_spans_his_own_rows_write() {
        // The law `state_blow_spans` answers is the one his own rows
        // write. `[A_FIGHT]`: a wind-up, an armed strike (`8,300,ATC_ON
        // … 13,100,ATC_OFF`), one guard row, then a second wind-up and a
        // second armed strike — two blows, divided where the arm comes
        // back to the guard.
        let machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        assert_eq!(state_blow_spans(&machete), vec![(0, 11), (12, 18)]);

        // `A_FG_PACKA`: one armed thrust (`8,0,ATC_ON … 14,200,ATC_OFF`)
        // and `15,200,GOTO 8`, its own cycle running that thrust again.
        // The first press is the state up to that jump; the second takes
        // the cycle from the row the jump names. Neither runs the five
        // rows past it — those are the packa putting itself away, and
        // they belong to the end of the attack, not to a blow (`own_hide`).
        let packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
        assert_eq!(state_blow_spans(&packa), vec![(0, 15), (7, 15)]);

        // The air poses arm one strike and write no second pass: one
        // blow, and the pickaxe cut, which arms nothing, is one too.
        assert_eq!(state_blow_spans(&attack_rows(6, &[(2, 5)], &[])), vec![(0, 5)]);
        assert_eq!(state_blow_spans(&attack_rows(9, &[], &[])), vec![(0, 8)]);
    }
    #[test]
    fn a_state_hides_its_weapon_with_the_rows_past_its_own_loop() {
        // The packa: the thrust and its cycle, then `6,200 5,200 4,200
        // 3,200 2,200` — the rows it walks when the cycle is NOT taken,
        // which are the packa coming off his paw.
        let mut packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
        for (index, frame) in [5usize, 4, 3, 2, 1].iter().enumerate() {
            packa.timeline[16 + index].0 = *frame;
        }
        let hidden = own_hide(&packa).expect("rows of their own art past the loop");
        assert_eq!(
            hidden.timeline.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(),
            vec![5, 4, 3, 2, 1],
            "its own rows, in the order its record wrote them"
        );
        assert!(
            hidden.atc.is_empty() && hidden.loops.is_empty() && hidden.pull.is_empty(),
            "the put-away fights nobody, cycles nothing and carries him nowhere"
        );

        // The machete's row past its loop is the frame it is already on
        // (`19,100` follows `19,200,FC 120,0`), so it hides nothing —
        // which is exactly why that record names a sheathe state instead.
        let mut machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        machete.timeline[19].0 = machete.timeline[18].0;
        assert!(own_hide(&machete).is_none(), "no picture of its own to hide with");

        // The crouch poses loop on their LAST row: there are no rows past
        // it, and their own lines stand him back up (`A_DRAP(1)=K_GEN1`).
        assert!(own_hide(&attack_rows(11, &[(6, 8)], &[(10, 6)])).is_none());
    }
    #[test]
    fn a_fight_ends_with_its_own_rows_or_with_the_state_it_names() {
        // The order is the record's: a state carrying its own put-away
        // ends with it; one that only names a sheathe state borrows that;
        // one naming neither simply stops.
        let mut sheathe = attack_rows(5, &[], &[]);
        sheathe.state = "A_FIGHT_END".to_string();
        let mut machete = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        machete.state = "A_FIGHT".to_string();
        machete.timeline[19].0 = machete.timeline[18].0;
        machete = hands_off_rows(machete, "A_FIGHT_END");

        let anims = vec![machete.clone(), sheathe.clone()];
        let (end, ticks) = fight_end(&machete, &anims).expect("the sheathe its line names");
        assert_eq!(end.timeline, sheathe.timeline, "the state it names, not its own rows");
        assert_eq!(ticks, rows::state_ticks(&sheathe, rows::TIME_FEED_SCALE), "played at its own row clock");

        let mut packa = attack_rows(21, &[(8, 14)], &[(15, 7)]);
        packa.state = "A_FG_PACKA".to_string();
        for (index, frame) in [5usize, 4, 3, 2, 1].iter().enumerate() {
            packa.timeline[16 + index].0 = *frame;
        }
        packa = hands_off_rows(packa, "A_DRAP");
        let (end, _) = fight_end(&packa, &anims).expect("its own put-away");
        assert_eq!(end.sheet, packa.sheet, "the hand it is holding, not the other one's");
        assert_eq!(end.timeline.len(), 5, "and only those rows");

        let mut plain = attack_rows(9, &[(2, 5)], &[]);
        plain.state = "A_KAMIEN".to_string();
        assert!(fight_end(&plain, &anims).is_none(), "a state writing neither ends at its last row");
    }
    #[test]
    fn the_packa_puts_itself_away_and_the_machete_has_its_sheathe() {
        // Every hand used to be sent through the machete's `A_FIGHT_END`.
        // The records answer three different ways, and the cooked level is
        // the authority: the packa ends with rows of its own sheet, the
        // machete with the state its line names, the crouch and air poses
        // with nothing at all.
        let manifest = zaria();
        let kit = load_fight(&manifest.animations).expect("the level's lion writes fight states");
        let sheathe = find_timeline(&manifest.animations, "A_FIGHT_END", "fight").expect("its sheathe");
        let machete = kit.spec(ItemKind::Machete, FightVariant::Ground).expect("the machete's ground blow");
        assert_eq!(
            machete.end_timeline.as_ref().map(|timeline| &timeline.timeline),
            Some(&sheathe.timeline),
            "the machete's own line names `A_FIGHT_END(1)=AC_BREAK_NEXT`"
        );

        let packa = kit.spec(ItemKind::Packa, FightVariant::Ground).expect("the packa's ground thrust");
        let hidden = packa.end_timeline.as_ref().expect("the packa hides itself");
        assert_eq!(hidden.sheet, "fight2", "with art of the hand it is holding");
        assert_eq!(
            hidden.timeline.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(),
            vec![5, 4, 3, 2, 1],
            "the rows past its own `GOTO`, walked back down the thrust"
        );
        assert!(packa.end_ticks > 0, "and they are played, not skipped");

        for (kind, variant) in [
            (ItemKind::Machete, FightVariant::Down),
            (ItemKind::Packa, FightVariant::Down),
            (ItemKind::Machete, FightVariant::Up),
            (ItemKind::Packa, FightVariant::Up),
        ] {
            let spec = kit.spec(kind, variant).expect("the pose the level writes");
            assert_eq!(
                spec.end_ticks, 0,
                "{kind:?} {variant:?}: its own lines stand him up or hand back \
                 to the jump — no sheathe art belongs to this pose"
            );
        }
    }
    #[test]
    fn the_cycles_of_a_chain_begin_where_the_state_arms_its_strike() {
        // The opening rows of `[A_FIGHT]` draw frames of `seq=fight`
        // that show the lion reaching an EMPTY PAW behind his back and
        // pulling the machete out; `A_FG_PACKA` opens the same way,
        // the packa coming off his paw. Those rows belong to the
        // attack that starts when the weapon leaves the bag. A chain
        // cycle back to that blow plays the state's cycle version
        // instead — the same rows cut to begin at the state's own
        // first `ATC_ON`, the one marker that says the strike has
        // begun.
        let manifest = zaria();
        let kit = load_fight(&manifest.animations).expect("the level's lion writes fight states");
        for (kind, states) in
            [(ItemKind::Machete, ["A_FIGHT", "A_FIGHT_DOWN"]), (ItemKind::Packa, ["A_FG_PACKA", "A_FG_PACKA_DN"])]
        {
            for (variant, state) in [FightVariant::Ground, FightVariant::Down].into_iter().zip(states) {
                let tl = find_timeline(&manifest.animations, state, "").expect("the state the level writes");
                let armed = tl.atc.first().expect("the state arms its strike").0;
                assert!(armed > 0, "{state} opens with rows before its strike");
                let spec = kit.spec(kind, variant).expect("the pose the level writes");
                let full = &spec.blows[0];
                assert_eq!(
                    full.timeline.timeline[0], tl.timeline[0],
                    "the FIRST press keeps the drawing-of-the-weapon opening"
                );
                let cycle = spec.cycle_replay.as_ref().expect("a chaining state has a cycle version of its first blow");
                assert_eq!(
                    cycle.timeline.timeline[0], tl.timeline[armed],
                    "{state} {variant:?}: the cycle begins at the row the state's own \
                     `ATC_ON` arms — not at the reach into the backpack"
                );
                assert_eq!(
                    cycle.windows.first().map(|window| window.0),
                    Some(0),
                    "the cycle's strike is open from its first tick"
                );
                assert!(cycle.atk_ticks < full.atk_ticks, "and it is the shorter strike, not the whole opening state");
            }
        }
        for kind in [ItemKind::Machete, ItemKind::Packa] {
            let spec = kit.spec(kind, FightVariant::Up).expect("the pose the level writes");
            assert!(spec.cycle_replay.is_none(), "the air poses never chain, so they have no cycle to trim");
        }
    }
    #[test]
    fn each_blow_carries_its_own_windows_and_its_own_pull() {
        // Split at the guard row, the second blow's numbers are relative
        // to ITS first row: its `ATC_ON…ATC_OFF` pair still opens the
        // strike at the rows the art has the arm out, and only the `FC`
        // rows inside its own span carry him. Rows of 400 ms each are
        // exactly 5 ticks, so the expected numbers are plain.
        let mut tl = attack_rows(20, &[(5, 10), (15, 19)], &[(18, 10)]);
        tl.pull = vec![(6, 100.0, 0.0), (12, 100.0, 0.0), (17, 120.0, 0.0)];
        let blows = attack_blows(&tl);
        let row = rows::row_tick(400, rows::TIME_FEED_SCALE);
        assert_eq!(blows.len(), 2);
        assert_eq!(blows[0].atk_ticks, 12 * row, "rows 0..=11");
        assert_eq!(blows[0].windows, vec![(5 * row, 11 * row)], "armed at its rows 5..=10");
        assert_eq!(blows[0].pull, vec![(6 * row, 7 * row, 100.0 * lion::FC_PX_PER_UNIT)]);
        assert_eq!(blows[1].atk_ticks, 7 * row, "rows 12..=18: the row it loops from ends the blow");
        assert_eq!(
            blows[1].windows,
            vec![(3 * row, 7 * row)],
            "its own pair, from its own row 3, held open to the last row of the blow \
             (`ATC_ON` with no `ATC_OFF` is armed until the state ends)"
        );
        assert_eq!(
            blows[1].pull,
            vec![(1, row, 100.0 * lion::FC_PX_PER_UNIT), (5 * row, 6 * row, 120.0 * lion::FC_PX_PER_UNIT),]
        );
    }
    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.01 manifest (test needs it)");
        ron::from_str(&text).expect("parse manifest.ron")
    }
    /// A state's row list of `n` rows of 400 ms (exactly 5 ticks each),
    /// arming `atc` and writing `loops` — the shapes the lion's own
    /// attack states write, without their art.
    fn attack_rows(row_count: usize, atc: &[(usize, usize)], loops: &[(usize, usize)]) -> StateTimeline {
        StateTimeline {
            state: "A_TEST".to_string(),
            sheet: "fight".to_string(),
            timeline: (0..row_count).map(|frame_number| (frame_number % 8, 400)).collect(),
            art: Vec::new(),
            commands: Vec::new(),
            moves: Vec::new(),
            loops: loops.to_vec(),
            transitions: Vec::new(),
            pull: Vec::new(),
            atc: atc.to_vec(),
            // The level's own word for what this state sounds like; these
            // fixtures are about the body, not the sound.
            sound: None,
            // The `time=` word is the box's own open-for; these fixtures are
            // about the body. (The schema fixture pins it below.)
            time: None,
            physics: None,
        }
    }
    /// The same rows with the one hand-off their record writes when they
    /// run out: `[A_FIGHT]` names `A_FIGHT_END`, `[A_FG_PACKA]` names
    /// `A_DRAP`. That line, not this engine, decides what an attack ends
    /// with.
    fn hands_off_rows(mut tl: StateTimeline, target: &str) -> StateTimeline {
        tl.transitions = vec![(target.to_string(), Some("1".to_string()), "AC_BREAK_NEXT".to_string())];
        tl
    }
    /// The row each of this level's attacks lands on, measured by the
    /// cooker off the animal's own art: the rhinoceros row 4 of its nine
    /// — a row INSIDE the window its record arms, one after `ATC_ON`,
    /// where its horn is down at ground level. The level's other three
    /// attackers (spider, louse, bird) are pinned only to the weaker law:
    /// the measured row never falls outside the authored window, so the
    /// art can only ever narrow a blow, never invent one the record did
    /// not arm. (The user, 2026-11-30: "the rhino's damage arrives
    /// before its attack art".)
    #[test]
    fn every_attack_of_this_level_names_the_row_its_art_reaches_on() {
        let manifest = zaria();
        for kind in ["NOSOROG", "PAJAK", "LICHA", "SEP", "SEP2"] {
            let placed = manifest
                .objects
                .iter()
                .find(|object| object.kind == kind)
                .unwrap_or_else(|| panic!("ZARIA.01 places a {kind}"));
            let attack = placed
                .anims
                .iter()
                .find(|anim| anim.state == "A_ATAK")
                .unwrap_or_else(|| panic!("and {kind} attacks with its own state"));
            let (on, off) = *attack.atc.first().unwrap_or_else(|| panic!("{kind}'s record arms its own window"));
            let row = attack.contact.expect("{kind}'s art moves: it names a row");
            assert!(
                on <= row && row <= off,
                "{kind}: the row its art reaches on ({row}) is inside the \
                 window its record arms ({on}…{off})"
            );
            if kind == "NOSOROG" {
                assert_eq!(
                    row, 4,
                    "the horn's tip is at ground level, in the lion's legs, \
                     one row after the record arms the blow"
                );
            }
        }
    }
    /// The same rows on the census level, ZARIA.02, and named exactly for
    /// the two animals the 2026-12-05 report is about: the snake's bite
    /// belongs on row 5 of its ten — the row its head is out on, one row
    /// EARLIER than the pose-change reading answered with — and the
    /// crocodile's on row 7 of its twelve, where its own art is out, near
    /// the end of the window its record arms (3…7). The rest of the
    /// level's attackers are held to the weaker law, as above: the row the
    /// art reaches on never falls outside the window the record armed.
    /// (The user, 2026-12-05: "check that snake attack is synced with
    /// animation and demage is taken when animation is extended as far as
    /// possible during the attack, same bahaviour like all mlee atackikng
    /// animals should have".)
    #[test]
    fn every_attack_of_the_census_level_names_the_row_its_art_reaches_on() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked ZARIA.02 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        for kind in ["CROCODIL", "SNAKE", "PARROT", "SEP", "PAJAK", "LICHA", "NOSOROG"] {
            let placed = manifest
                .objects
                .iter()
                .find(|object| object.kind == kind)
                .unwrap_or_else(|| panic!("ZARIA.02 places a {kind}"));
            let attack = placed
                .anims
                .iter()
                .find(|anim| anim.state == "A_ATAK")
                .unwrap_or_else(|| panic!("and {kind} attacks with its own state"));
            let (on, off) = *attack.atc.first().unwrap_or_else(|| panic!("{kind}'s record arms its own window"));
            let row = attack.contact.expect("{kind}'s art moves: it names a row");
            assert!(
                on <= row && row <= off,
                "{kind}: the row its art reaches on ({row}) is inside the \
                 window its record arms ({on}…{off})"
            );
            if kind == "SNAKE" {
                assert_eq!(
                    row, 5,
                    "the row its head stands furthest out on — the pose reading alone \
                                    answered 6, which is the head coming back in"
                );
            }
            if kind == "CROCODIL" {
                assert_eq!(row, 7, "its jaw is out at the last row its record arms the blow for");
            }
        }
    }

    /// The rhinoceros's blow, on the level's own animal: its record arms
    /// `ATC_ON` on row 3 of nine rows of 400 ms, and its art comes down
    /// through rows 3…5 — the horn is at ground level, in the lion's
    /// legs, at row 4. So the blow is out 0.40 s into its 0.90 s state,
    /// not 0.30 s: a tenth of a second later, which is the difference
    /// between the lion being hurt and then watching a horn arrive.
    #[test]
    fn the_rhino_s_blow_lands_where_its_horn_arrives() {
        let manifest = zaria();
        let world_height = manifest.level.world_size.height as f32;
        let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
        let (object_index, rhino) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "NOSOROG")
            .expect("ZARIA.01 places a rhinoceros");
        let run = rhino.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == rhino.anims[run].sheet).expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(rhino)];
        let mut creature = Creature::from_placed(
            object_index,
            rhino,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
        )
        .expect("the rhinoceros is placed");

        // Stand the lion right in front of it: the reach that opens the
        // gesture is the rhino's own, and it is already covering him.
        let lion = (creature.centre + 30.0, creature.foot_line);
        let mut began = None;
        let mut bit = None;
        for tick in 0..200 {
            if creature.attacking {
                let began = *began.get_or_insert(tick);
                if creature.striking() && bit.is_none() {
                    bit = Some(tick - began);
                }
            }
            creature.step(PHYS_DT, &terrain, lion, LionStance::Standing, world_height);
        }
        let began = began.expect("it attacks what stands in its reach");
        let bit = bit.expect("and its blow goes out inside its own window");
        let into = (began + bit) as f32 * PHYS_DT;
        assert!(
            (into - 0.40).abs() < 0.02,
            "the blow is out 0.40 s into the state — row 4, where the \
             horn is down at the lion'sheet legs — not the 0.30 sheet its \
             ATC_ON row alone would say: {into:.3} sheet"
        );
    }
    /// The blink is not only "no damage": while it runs the animals'
    /// bodies do not shove him either ("during i-frame phisical efect
    /// should also dont touch not only give no demage", the user,
    /// 2026-11-30). Asked on the level's own rhinoceros, whose states
    /// the record says ARE bodies (`SEMI_SOLID`): the same meeting that
    /// moves a lion who can be hurt leaves the one whose reaction is
    /// running exactly where he stands.
    #[test]
    fn a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him() {
        let manifest = zaria();
        let world_height = manifest.level.world_size.height as f32;
        let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
        let (object_index, rhino) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "NOSOROG")
            .expect("ZARIA.01 places a rhinoceros");
        let run = rhino.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == rhino.anims[run].sheet).expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(rhino)];
        let mut creature = Creature::from_placed(
            object_index,
            rhino,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
        )
        .expect("the rhinoceros is placed");
        for _ in 0..120 {
            creature.step(
                PHYS_DT,
                &terrain,
                (creature.centre + 30.0, creature.foot_line),
                LionStance::Standing,
                world_height,
            );
        }
        assert_eq!(creature.phase(), Phase::Alive, "it stands there, alive");
        let is_body = rhino.anims.get(creature.active_anim()).and_then(|anim| solid_word(anim.solid.as_deref()));
        assert_eq!(
            is_body,
            Some(false),
            "and the state it shows is a body that gives way, exactly as its \
             record writes (`SEMI_SOLID` on `[A_RUN]`)"
        );

        // Stand him inside that body: 14 px of side overlap, his feet
        // on its floor line. The boxes overlap on both axes and the
        // shallower side is x — the one meeting that pushes at all.
        let body = creature.body_box();
        let (across, line) = (body.2 - 4.0, body.3);
        let his_box =
            |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));

        // A lion who can be hurt is moved out of it, away from the
        // animal he is pressed against.
        let mut free = Lion::new(across, line, Tunables::default());
        assert!(!free.blinking(), "nothing is running yet");
        push_lion_off_bodies(&mut free, std::slice::from_mut(&mut creature), &manifest.objects, &his_box);
        let moved = free.centre - across;
        assert!(
            moved.abs() > 0.0 && moved.signum() == (across - creature.centre).signum(),
            "a body that gives way still moves a lion who can be hurt: {across} → {}",
            free.centre,
        );

        // The same meeting, the same step, with his reaction's rows
        // running: he stays exactly where the blow left him.
        let mut blind = Lion::new(across, line, Tunables::default());
        assert!(blind.hit_from(creature.centre, 10.0, 4), "the first blow lands");
        assert!(blind.blinking(), "and its rows ARE the window");
        // The blow's own knockback is not what is asked of here: put
        // him back inside the body and ask only the meeting.
        blind.centre = across;
        push_lion_off_bodies(&mut blind, std::slice::from_mut(&mut creature), &manifest.objects, &his_box);
        assert_eq!(blind.centre, across, "the blink keeps the bodies off him, not just the bites");
    }
    /// A blow his grace takes is spent on the grace. Asked on the
    /// level's bird mid-strike, with his window armed by another blow:
    /// the bite reaches a body that is not there to take it, takes
    /// nothing, and the gesture is gone with it — the same attack has no
    /// second bite when the window closes ("hitling lion during
    /// blinking(iframe) still invoke animation of getting hit and lion
    /// is pushable", the user, 2026-12-02).
    #[test]
    fn a_blow_his_grace_takes_is_spent_and_does_not_come_back() {
        let manifest = zaria();
        let world_height = manifest.level.world_size.height as f32;
        let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
        let (object_index, bird) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "SEP")
            .expect("ZARIA.01 places a bird");
        let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").unwrap();
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(bird)];
        let mut creature = Creature::from_placed(
            object_index,
            bird,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
        )
        .expect("the bird is placed");
        let mut lion = Lion::new(creature.centre + 30.0, creature.foot_line, Tunables::default());
        for _ in 0..300 {
            creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
            if creature.striking() {
                break;
            }
        }
        assert!(creature.attacking && creature.striking(), "the bird is mid-strike, its blow out");
        assert!(!creature.lion_bitten(), "and its gesture has not been spent yet");

        // His window is running — another blow armed it, which is not
        // this loop's business.
        assert!(lion.hit_from(lion.centre - 40.0, 1.0, 40), "some other blow took its energy and armed the grace");
        let energy = lion.energy();
        assert!(lion.in_hit_window(), "and the grace is what the blink shows");
        assert!(
            !answer_blow(&mut creature, &mut lion, 10.0, 8),
            "the bite reaches a body that is not there to take it"
        );
        assert_eq!(lion.energy(), energy, "and takes nothing");
        assert!(creature.striking(), "the bird's own strike window is still open");
        assert!(creature.lion_bitten(), "and the gesture is spent WITH the grace, not kept for later");

        // Out of the window the same attack still cannot reach him: what
        // keeps him clear is the spent gesture, which is exactly the
        // gate `step_fight` reads before it asks for the blow.
        let mut steps = 0;
        while lion.in_hit_window() {
            lion.step(&crate::lion::StepInput::default(), &terrain, 2240.0);
            steps += 1;
            assert!(steps < 200, "the grace ends");
        }
        assert!(creature.lion_bitten(), "and out of it, the attack he already answered is still answered");

        // A NEW attack is a new gesture, and it reaches him again.
        for _ in 0..600 {
            creature.step(PHYS_DT, &terrain, (lion.centre, lion.foot_line), LionStance::Standing, world_height);
            if !creature.lion_bitten() && creature.striking() {
                break;
            }
        }
        assert!(!creature.lion_bitten(), "its next attack asks again, as the window law has always meant");
        assert!(answer_blow(&mut creature, &mut lion, 10.0, 8), "and this one lands");
        assert_eq!(lion.energy(), energy - 10.0, "for the first time from this bird");
    }
    /// The other half of the same meeting, asked of the level's bird:
    /// its record writes no SOLID word in any state (`SEP.MOV`), and
    /// that gap is what the player saw as the model being permeable —
    /// walking into a vulture and through it ("SEP and SEP2 models are
    /// permeable", the user, 2026-12-02). An animal with rows to bite
    /// with is a body whatever its record wrote (`Creature::is_body`),
    /// and this is the meeting that says so: the same walk that carried
    /// the lion through the bird now stops at it.
    #[test]
    fn a_lion_walks_up_to_a_vulture_and_not_through_it() {
        let manifest = zaria();
        let world_height = manifest.level.world_size.height as f32;
        let terrain = Terrain::from_polylines(&manifest.ground.polylines, world_height);
        let (object_index, bird) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind == "SEP")
            .expect("ZARIA.01 places a bird");
        let run = bird.anims.iter().position(|anim| anim.state == "A_RUN").expect("and it walks");
        let sheet =
            manifest.sheets.iter().find(|sheet| sheet.name == bird.anims[run].sheet).expect("its walk sheet is baked");
        let rest = &sheet.frames[creatures::rest_frame(bird)];
        let mut creature = Creature::from_placed(
            object_index,
            bird,
            (rest.width as i32, rest.height as i32),
            Tunables::default(),
            None,
        )
        .expect("the bird is placed");
        for _ in 0..120 {
            creature.step(
                PHYS_DT,
                &terrain,
                (creature.centre + 30.0, creature.foot_line),
                LionStance::Standing,
                world_height,
            );
        }
        assert_eq!(creature.phase(), Phase::Alive, "it stands there, alive");
        // The record's own answer first, so what runs below is known to
        // be the engine's: no word, and `solid_word` has nothing to say.
        let authored = bird.anims.get(creature.active_anim()).and_then(|anim| solid_word(anim.solid.as_deref()));
        assert_eq!(authored, None, "the state it shows writes no SOLID-family word at all");

        // Stand him inside that body, exactly as the rhino case does.
        let body = creature.body_box();
        let edge = body.2;
        let (across, line) = (body.2 - 4.0, body.3);
        let his_box =
            |lion: &Lion| Some((lion.centre - 10.0, lion.foot_line - 30.0, lion.centre + 10.0, lion.foot_line));
        let mut lion = Lion::new(across, line, Tunables::default());
        push_lion_off_bodies(&mut lion, std::slice::from_mut(&mut creature), &manifest.objects, &his_box);
        let moved = lion.centre - across;
        assert!(
            moved.abs() > 0.0 && moved.signum() == (across - creature.centre).signum(),
            "the bird holds the lion out of its body, away from the animal he is \
             pressed against: {across} → {}",
            lion.centre,
        );

        // And a walk into it is a walk stopped, not a walk through: the
        // push answers every step of it, so his x never crosses the
        // body's near edge by more than the penetration one step of
        // walking can buy. Asked on a flat floor at the bird's foot
        // line, because what is under test is the meeting, not the
        // level's terrace.
        let floor = creature.foot_line as i32;
        let flat = Terrain::from_polylines(
            &[vec![PointI32 { left: 0, top: floor }, PointI32 { left: 2240, top: floor }]],
            world_height,
        );
        let still = crate::lion::StepInput::default();
        let mut walking = Lion::new(edge + 8.0, floor as f32 - 2.0, Tunables::default());
        for _ in 0..8 {
            walking.step(&still, &flat, 2240.0);
        }
        assert!((walking.foot_line - floor as f32).abs() < 2.0, "he is standing on the floor at {floor}");
        let walking_left = crate::lion::StepInput { dir: -1, push: -1, ..Default::default() };
        for _ in 0..120 {
            walking.step(&walking_left, &flat, 2240.0);
            push_lion_off_bodies(&mut walking, std::slice::from_mut(&mut creature), &manifest.objects, &his_box);
        }
        assert!(
            walking.centre > edge - 12.0,
            "120 steps of walking at a bird never carried him through it: he stopped at {}",
            walking.centre
        );
    }
    /// The bundle, held for a physics question with no picture in it:
    /// the manifest and empty texture maps. The ending pass reads the
    /// records — `world_size` and nothing else — so the test can ask it
    /// with no renderer and no window.
    fn records_only(slug: &str) -> LevelAssets {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug);
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        LevelAssets {
            manifest,
            layers: Default::default(),
            sheets: Default::default(),
            screens_art: Default::default(),
            unclaimed: Default::default(),
            rope_pictures: Default::default(),
            plant_pictures: Default::default(),
            plant_throws: Default::default(),
        }
    }

    /// Stand a lion at `across` in that level and ask the ending pass —
    /// with no animal, no balloon and no ending state anywhere near him,
    /// which is exactly the question: does the level end at its face?
    /// Answers with the door and the width the level's own records state.
    fn asked_at_the_face(level: &LevelAssets, across: f32) -> (bool, f32) {
        let mut lion = Lion::new(across, 298.0, Tunables::default());
        let mut asked = false;
        let mut creatures: Vec<Creature> = Vec::new();
        let mut balloons = Vec::new();
        let mut surprises = Vec::new();
        let mut draw = Draw::new(None, Some(0));
        let mut powers = Powers::default();
        let mut crowns = Vec::new();
        let mut inventory = Inventory::default();
        let mut object_anims = Vec::new();
        let mut hidden = Vec::new();
        let mut left_behind = Vec::new();
        let mut crown_parts = 0;
        let mut lives = 5;
        let mut checkpoint = (0.0, 0.0);
        let quiet = sound::Sound::default();
        let mut state = FightState {
            props: &Tunables::default(),
            creatures: &mut creatures,
            fight: None,
            active: &mut None,
            balloons: &mut balloons,
            surprises: &mut surprises,
            draw: &mut draw,
            powers: &mut powers,
            crowns: &mut crowns,
            inventory: &mut inventory,
            object_anims: &mut object_anims,
            hidden: &mut hidden,
            left_behind: &mut left_behind,
            level_change_asked: &mut asked,
            crown_parts: &mut crown_parts,
            lives: &mut lives,
            checkpoint: &mut checkpoint,
            departure_ticks: 0,
            death_ticks: 0,
            sound: &quiet,
            level,
            ride: None,
            mount: None,
            roof: &[],
            states_its_own_end: crate::level_build::states_its_own_end(&level.manifest),
        };
        answer_the_levels_endings(&mut lion, &mut state);
        (asked, world_size(level).0)
    }

    /// The second half of the order, at the engine's own door: a level
    /// that states NO end of its own is ended by the far face of its own
    /// world (docs/roadmap/v0.3-0.9.md, the RAN.01 census answer 7). The
    /// door is `answer_the_levels_endings` — the one place that asks
    /// whether a level is over — asked with the real bundles and a lion
    /// standing where `step_move` clamps a body that walked into the
    /// level's last wall: flush at its face. Three answers: at RAN.01's
    /// face the level IS ended; one pixel short of it nothing is; and at
    /// ZARIA.01's face nothing is either — its records state an end, and
    /// that end outranks its edge.
    #[test]
    fn the_far_face_ends_only_the_level_whose_records_state_no_end() {
        let ran = records_only("ran-01");
        let (flush_at_rans_face, ran_width) = asked_at_the_face(&ran, 28880.0 - lion::BODY_HALF);
        assert_eq!(ran_width, 28880.0, "RAN.01's world ends where its own `blokady=` states it");
        assert!(flush_at_rans_face, "standing flush at that face, the level's own edge ends it");
        let (a_step_short, _) = asked_at_the_face(&ran, 28880.0 - lion::BODY_HALF - 1.0);
        assert!(!a_step_short, "one pixel short of the face is not at it, and nothing is ended");
        let zaria = records_only("zaria-01");
        let (at_zarias_face, zaria_width) = asked_at_the_face(&zaria, 2240.0 - lion::BODY_HALF);
        assert_eq!(zaria_width, 2240.0, "ZARIA.01's world ends where its own records state it");
        assert!(!at_zarias_face, "ZARIA.01 states its end in its lion's `A_ODLOT` rows, so its edge ends nothing");
    }
}
