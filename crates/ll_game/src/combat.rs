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
use crate::lion::{self, Blow, Facing, FightSpec, FightVariant, LION_CONTACT_DAMAGE, Lion, PHYS_DT};
use crate::playback::Animator;
use crate::powerups::{ARMOR_TOUCH, Draw, Effect, Powers};
use crate::{rows, sound};
/// Where a lion's own picture's box is: the level asks `lion_body`, a
/// test answers with a plain box. It is asked again for every body in
/// his way, because an earlier push has already moved him and the next
/// meeting is measured from where he got to.
type LionBox<'a> = &'a dyn Fn(&Lion) -> Option<(f32, f32, f32, f32)>;

/// The id of one meeting with the balloon: the whole balloon with him in
/// one hit surface and one meeting is one swing, so no animal is ended
/// twice by it (`Creature::hit_by_lion`'s per-swing budget, the same
/// shape `powerups::ARMOR_TOUCH` is). An id, not a magnitude.
pub(crate) const BALLOON_MEET: u32 = u32::MAX;

/// WHAT A BODY'S `damage=` COSTS THE ONE HEALTH, AT THIS LEVEL'S SCALE.
/// The records price their bodies — RAN.01's flock is authored
/// `damage=20`, its second strip `damage=15`, its volcano columns and its
/// lava channels `damage=33` — and those numbers stay in the bundle, read
/// here and cited there. What the run pays is the record's price at this
/// level's `damage_price_scale`, to the whole point (`Tunables::price_of`
/// is that arithmetic and the rounding's why). `1.0` is this engine's own
/// number and every level's, so nothing moves anywhere that has not asked.
///
/// RAN.01 asks `0.5` at its own section of `config/levels.ron`, and the
/// word is the user's, 2026-12-11: "lion should have 100 HP, and demage
/// should be adjusted to it". Measured at the record's prices first, and
/// this is the whole of the case for the scale: that level's accepted
/// flight to its own arena pays 1 005 of them (42 blows of 20 through the
/// flocks, five burns of 33 across the volcano band), one run of 100 plus
/// every balloon the level hangs west of that arena (six at the pickup
/// path's +32) is 292, and a lost life re-opens the ride at the spot he
/// marked, where the first crown is 12.7 km east — so at the record's
/// prices the first flock spends five lives and the level's boss stage,
/// its volcano band and its whole east half cannot be reached at all.
/// Half those prices ask 500 against the same sky with its balloons
/// filling the bar, which is the course its own placements wrote. Asked
/// which scale to hold, the first answer was the record's prices; the
/// measurement above is what the second word changed, and it is cited at
/// `config/levels.ron` and docs/JOURNAL.md, not dropped. What the two
/// words agree on is what the scale buys: one blow is one frame of the
/// belt's head, so every hit the player takes is one he can see ("on hud
/// i dont see any demage when birds hit baloon with lion").
pub const DAMAGE_PRICE_SCALE: f32 = 1.0;

use crate::creatures::UNPRICED_HAZARD_PRICE;
use crate::playback::{find_timeline, object_state_timeline};
use crate::powerups::{grant, power_effects};
use crate::present::{lion_body, plane_shift};
use crate::rows::{TIME_FEED_SCALE, Tempo, row_start_ticks, state_ticks};
use crate::{
    animal_left_behind, kind_of, lion_strike_box, lose_a_life, object_picture_box, placed_picture_box, rides_a_plane,
};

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
    /// The volcano placements whose machine stands while it is quiet — the
    /// level's geysers and rock (`World::volcanoes`, `level_build::
    /// the_volcanoes`). Empty for every level but the RAN ones.
    pub(crate) volcanoes: &'a mut [crate::level_build::Volcano],
    /// THE LEVEL'S OWN LIGHTNING — the placements whose state chains open on a
    /// row with no art in it, which flash on their own clock and ask their
    /// thunder at the flash (`level_build::Lightning`). `World::lightning`;
    /// empty for every level that places none of them.
    pub(crate) lightning: &'a mut [crate::level_build::Lightning],
    /// THE CHAIN-HUNG ANCHORS — the level's `KOTWICA` pictures, their swing and
    /// the metal's box (`level_build::Anchor`, `answer_the_chain_hung_anchors`).
    /// Empty for a level that hangs none.
    pub(crate) anchors: &'a mut [crate::level_build::Anchor],
    /// THE DRIPPING CEILINGS — the level's `KROPLA` generators, the drops each
    /// one releases, and the box a drop's price is asked in
    /// (`level_build::CeilingDrip`, `answer_the_dripping_ceiling`). Empty for a
    /// level that drips from no point.
    pub(crate) drips: &'a mut [crate::level_build::CeilingDrip],
    /// The level's ground, asked ONE question by a released drop: which surface
    /// its own fall reaches under the standing the plan gives it — the same swept
    /// landing query an animal's body answers (`Terrain::surface_below`). A run
    /// with no terrain asks none, and the drop falls on.
    pub(crate) terrain: Option<&'a crate::terrain::Terrain>,
    /// The camera, for one question: where the level's own drifting plans stand
    /// their objects at this moment. A run with no camera has no drift, which is
    /// the same answer `view_left` takes for a level's own width.
    pub(crate) camera: Option<&'a crate::follow::FollowCam>,
    /// THE STORM: when one of those lightnings may appear at all, which one it
    /// was, and how much light it still has to give the picture. A level with
    /// no lightning has a storm that asks for nothing.
    pub(crate) storm: &'a mut crate::level_build::Storm,
    /// The level's BURNING volcano placements — its `lawa` pictures. Never
    /// a wall: a ride flies through colourful lava and the SHELL pays the
    /// class's authored `damage=` (`answer_the_volcanoes`, the user,
    /// 2026-12-07: "colorfoul lava should be penetrable but give demage
    /// to lion in baloon", and "lava should be penetrable … eruptions
    /// should be with some interval to not give demage every time").
    /// `World::lava`.
    pub(crate) lava: &'a mut [crate::level_build::Volcano],
    /// How far into the level the view has come: the western edge of what
    /// is on screen. One thing asks it — whether the level's own end-guard
    /// bird is in its picture yet (`Creature::in_the_picture`).
    pub(crate) view_left: f32,
    /// …and the eastern edge of it. The level's own lightning asks its sound
    /// of the picture it is in, not of the whole level (`answer_the_lightning`
    /// says why). A run with no camera has no picture, so its launch passes
    /// the level's own width and the whole level is "in the picture".
    pub(crate) view_right: f32,
    /// The walls the level's painted first layer stands — its drawn
    /// ground, read at load (`LevelAssets::painted_ground`,
    /// `layer_art`). Asked of a ride only (`answer_the_painted_faces`);
    /// empty for a level whose first layer drifts.
    pub(crate) painted_walls: &'a [crate::layer_art::Wall],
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
    /// THE ANIMALS' OWN CHANCE for calling: one stream per run, seeded like
    /// every other chance, drawn only when an animal starts its own call
    /// (`creatures::CallDraw` — why it is a stream of its own is stated
    /// there). `World::call_draw`.
    pub(crate) call_draw: &'a mut crate::creatures::CallDraw,
    /// The run's crown pieces, raised by a `GEN AC_SHOW_CROWN` written on
    /// the rows of a dying animal — ZARIA.02's crocodile, and the level's
    /// own word for the crown its belt draws (see
    /// `Creature::words_of_the_running_state`).
    pub(crate) crown_parts: &'a mut u32,
    /// The same ledger's other half: the step the last part was won at.
    /// Both halves move together at the two places a part is won — the
    /// count is what the interface draws, this is what ENDS its picture
    /// (`present::CROWN_SHOW_TICKS`, docs/gameplay-mechanics.md §THE CROWN
    /// THE LEVEL ASKS FOR STANDS ON THE SCREEN).
    pub(crate) crown_won_at: &'a mut Option<u64>,
    /// The run's step at this pass. Asked only to date a won crown part,
    /// above; nothing in a fight runs on it.
    pub(crate) phys_steps: u64,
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
    // The meet first: a balloon that pays for a touch is answered in the
    // same tick, and the life a run spent out costs is spent by the tail
    // of `answer_their_blows`, which every tick runs.
    answer_the_balloon_meet(lion, state);
    // …and the same meet on the ground: the bird whose own record answers
    // being met with its death is ended by the lion's body touching it, on
    // foot as well as under the balloon (the user, 2026-12-07: "bird on
    // touch should die and give demage to lion"), and it pays the touch
    // there and then, on the same window every other blow spends — so the
    // loop below, which asks the animals' gestures, is never a second
    // price for one meeting.
    answer_the_meets_on_foot(lion, state);
    answer_their_blows(lion, state);
    // The level's volcanoes, asked as the one class they are: what the
    // machine is DRAWING decides the answer — at rest it stands like a
    // wall of the level's ground, erupting it is lava nobody is stopped by
    // and it pays its authored damage once, not every touch (`answer_the_
    // volcanoes`). Asked right after the animals' bodies were asked.
    answer_the_volcanoes(lion, state);
    // THE CHAIN-HUNG ANCHORS — the same reading of a level's placed picture,
    // one step further: their swing runs on this clock, the plan they ride is
    // where they stand, and only the metal of them costs a touch
    // (`answer_the_chain_hung_anchors`).
    answer_the_chain_hung_anchors(lion, state);
    // THE DRIPPING CEILINGS — the same reading once further: the generator's swell
    // runs on this clock, the plan it rides is where it stands, the released drop
    // falls on its own numbers to the level's ground, and only the drop of it
    // costs a touch (`answer_the_dripping_ceiling`).
    answer_the_dripping_ceiling(lion, state);
    // The level's own lightning, on the same clock as its volcanoes: their
    // chains open on a row with no art in it, so they are absent between their
    // flashes, and the flash is what asks the level's thunder (`answer_the_
    // lightning`). Which flash, and when, is the storm's — one bolt at a time,
    // near the lion, at the interval the user named. No body of the lion's is
    // in this; it runs every tick.
    answer_the_lightning(lion, state);
    // …and the ground the level painted, which stops a ride and is laid
    // for a walking lion at the load, never here (`answer_the_painted_-
    // faces`).
    answer_the_painted_faces(lion, state);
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
        let view_left = state.view_left;
        for creature in creatures.iter_mut() {
            if !creature.in_the_picture(view_left) {
                continue; // the level's own bird, before its end stage
            }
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
        let view_left = state.view_left;
        for creature in creatures.iter_mut() {
            if !creature.in_the_picture(view_left) {
                continue; // the level's own bird, before its end stage
            }
            // The meet is the one the animal itself uses against him: its
            // own box against his body — the picture it stands, the same
            // box its blow is asked in (`Creature::blow_box`). A body
            // that is solid against his is pushed out of his, so their
            // bodies never overlap, and this is the only reach the level's
            // own geometry has for a touch — which is also why a rhino can
            // bite him and his armor can answer it.
            if creature.phase() != Phase::Alive || !boxes_hit(creature.blow_box(), body) {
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

/// What an animal sounds like and what its rows signal: asked on the
/// clock its own art plays, the `GEN` words answered by name here, and an
/// animal's own running-state word started as that animal's own voice at its
/// own drawn gaps (§AN ANIMAL'S OWN CALL IS ITS OWN VOICE, in
/// `docs/engine-conventions.md`).
fn answer_the_animals_rows(state: &mut FightState<'_>) {
    let creatures = &mut *state.creatures;
    let sound = state.sound;
    let level = state.level;
    let objects = &level.manifest.objects;
    let crown_parts = &mut *state.crown_parts;
    let (crown_won_at, step) = (&mut *state.crown_won_at, state.phys_steps);
    let level_change_asked = &mut *state.level_change_asked;
    let call_draw = &mut *state.call_draw;
    let props = state.props;
    let view = (state.view_left, state.view_right);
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
    let mut the_calls_taken: Vec<(usize, u32)> = Vec::new();
    for (which, creature) in creatures.iter_mut().enumerate() {
        if let Some(row) = creature.just_asked() {
            sound.play_index(row);
        }
        // THE CALL ENDS WITH THE ANIMAL THAT HOLDS IT (the fourth word about
        // this sky, point 3: "dead bird, end of sound or continue if meantime
        // appears attack"). Asked before anything else this animal is asked,
        // because the moment its own death rows begin is the moment its voice
        // stops; and asked only of the one that LAST carried the call, because a
        // bird whose call another bird's bite carried on no longer owns it and its
        // death is silent. An animal that leaves the level while it holds a call
        // is not reached here: its window's own end is the last word it said.
        if let Some(row) = creature.the_call_a_dying_animal_takes_with_it() {
            sound.end_row_word(row);
        }
        // …and the animal's own CALL — the word its running state's rows name,
        // asked at the second its own blow goes out, or at the row its record
        // names when its record gives no blow to catch
        // (`Creature::call_to_ask`, `Creature::just_asked_row_word`,
        // `creatures::fight::FightState::word`). A different slot on purpose: an
        // event is one thing that happened and gets one voice, while these are
        // words about a state the level places many times and repeats, and they
        // are asked through `Sound::play_row_word`, which will not stack the same
        // sample on itself.
        //
        // GATED TO THE PICTURE, the same rule the level's own lightning and its
        // volcanoes' bubbling are asked on (`ask_the_rows_word`), and for the same
        // reason: this engine runs every animal the level placed on every tick, so
        // a word this machinery does not gate is heard the whole way across the
        // level. Measured on the shipped bundle (2026-12-10): RAN.01's two
        // `GPTAK_RA` flocks write `sample=1 smpauto` on row 1 of `[A_RUN]`, and
        // their run rows come round about three times a second, so the ungated
        // ask played the level's 10.7 s bird call as a bed under the whole level,
        // from its first tick to its last, with the birds nowhere in sight. The
        // EVENTS above are not gated: an animal biting, being hit or dying is
        // already a thing happening to the lion.
        creature.age_the_call_clock(PHYS_DT);
        if let Some(row) = creature.call_to_ask()
            && creature.stands_in_the_view(view.0, view.1)
        {
            // THE FLOCK HOLDS ONE CALL, OPENED BY A BITE AND CARRIED ON BY THE
            // NEXT ONE. Four words about the same sky, 2026-12-10, each moving
            // one thing. The first: "currently sounds of birds sounds like
            // looped" — the one-voice filter fits a word said ABOUT A PLACED
            // STATE (52 lightnings are one thunder), but an animal is an
            // individual, and a flock run through that filter was one seamless
            // recording. The second: "mayby better sync sounds with animation of
            // attack" — `Creature::call_to_ask` moved the ask off the flight
            // cycle and onto the animal's own attack state, where the art the
            // player sees opens. The third: "currently sounds like long loop
            // after first attack and long silence event when apperas new
            // attacks", and the census said why: the level's ONE call sample runs
            // 10.75 s of continuous chorus while its whole flock encounter runs
            // 13.0 s (44 bites from 4 birds), and a per-bird 20…45 s gap then
            // answered every later bite with silence. And the fourth, which is
            // the shape this branch runs now: "1. bird sound starts at attack and
            // is continued bit longer after that 2. if other bird attack meantime
            // continue bird sound 3. dead bird, end of sound or continue if
            // meantime appears attack". So the row is played as a WINDOW of
            // itself — the animal's own `[A_ATAK]` rows plus the `attack_cooldown`
            // re-arm that follows them, no invented number — from the place in the
            // recording that bird drew once, so four birds of one file are four
            // birds; and `Sound::hold_row_word_window` makes it ONE voice: a bite
            // that lands while the call sounds carries that voice on, moving its
            // end to its own, instead of starting a second copy or being refused
            // at a cap. So the flock calls for as long as it is attacking and
            // stops when it stops, and the sound ends with the animal that last
            // held it (above). What stays: the per-animal gap and the
            // `animal_call_voices` cap for the class whose record gives no attack
            // to ride (`call_is_an_event`) — RAN.01's own bird's take-off is that
            // class — and the picture gate. The law and the measurement:
            // docs/engine-conventions.md, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.
            if creature.call_is_an_event() {
                let (from, until) =
                    creature.call_window(sound.row_seconds(row).unwrap_or(0.0), call_draw).unwrap_or((0.0, 0.0));
                if matches!(
                    sound.hold_row_word_window(row, from, until),
                    sound::CallVoice::Started | sound::CallVoice::Carried
                ) {
                    the_calls_taken.push((which, row));
                }
            } else {
                let voices = props.animal_call_voices.max(1.0) as usize;
                if creature.ready_to_call() && sound.play_row_word_voice(row, voices) {
                    creature.called_now(props, call_draw);
                }
            }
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
                    // A part won ARMS its own picture: the count and the
                    // step it was won at move together here, at the level's
                    // word, and at the stage's end below — so the interface
                    // knows when the show is over (`present::CROWN_SHOW_TICKS`)
                    // without the run being asked again.
                    *crown_won_at = Some(step);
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
    // ONE CALL, ONE HOLDER. The animal whose bite opened a call, or the one that
    // last carried it on, is the only one that holds it: every other animal of
    // that row lets go, so the death that ends the sound is that one and no
    // other (the fourth word's third point again — "or continue if meantime
    // appears attack"). Done after the walk because the hold is one and the walk
    // holds every animal of the flock at once.
    for (which, row) in the_calls_taken {
        for (other, animal) in creatures.iter_mut().enumerate() {
            if other != which {
                animal.drop_the_call_of(row);
            }
        }
        if let Some(holder) = creatures.get_mut(which) {
            holder.take_the_call(row);
        }
    }
}

/// STAGE ONE OF THE SKY — the balloon's own meet. While a balloon carries
/// him, the whole balloon with the lion under it is ONE hit surface (the
/// user, 2026-12-07, at RAN.01: "all ballon must be hitable"), and the
/// meeting is asked of the body boxes, NOT of the animal's own gesture:
/// the player is the one doing the hitting ("player must try not to hit
/// them", the same report), so a bird that never chose to attack is still
/// hit — and a bird the level wrote an `A_ATAK` for would otherwise be
/// unhittable until it felt like biting. Three things, all of them the
/// records':
///
/// - the one health pays the animal's authored `damage=` — the same
///   ledger a blow on the ground pays, from the same number, in the air
///   as on foot (`Lion::hit_in_the_air`; and a life spent in the sky is
///   the same life the pit and the gap pay, at the spot he marked: the
///   driven ride re-opens there, `Lion::ride_owed`);
/// - what being met does to the animal is what ITS OWN states say it
///   does. The bird members of `ptaki.des` key an `AC_ENEMY…` word to
///   their `A_DEAD` — the feather burst the `gptak_ra_uj03`/`_uj014`/
///   `_nowy03`/`_drugi04` sheets draw — and write no reel at all, so the
///   meet ends them and they play those rows (the user, 2026-12-07:
///   "birds shouldnt block ballon, they have animation of death after
///   hit"). The 184 clouds of `chmury.des` write no transition anywhere:
///   the level states nothing happens to a cloud, and it hangs where it
///   was, taking nothing for the meet (`Creature::dies_when_met`);
/// - and no body is ever a wall to the ride: the push asks nothing of a
///   riding lion (`push_lion_off_bodies`).
///
/// One `BALLOON_MEET` id and the blow's own grace window are what keep
/// one continuous touch from spending the same body on every tick.
fn answer_the_balloon_meet(lion: &mut Lion, state: &mut FightState<'_>) {
    if !lion.riding() {
        return;
    }
    let level = state.level;
    let creatures = &mut *state.creatures;
    let powers = &mut *state.powers;
    let lives = &mut *state.lives;
    let checkpoint = &mut *state.checkpoint;
    let sound = state.sound;
    let death_ticks = state.death_ticks;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let view_left = state.view_left;
    let Some(balloon) = lion_body(level, lion, held) else { return };
    for creature in creatures.iter_mut() {
        if creature.phase() == Phase::Dying {
            continue;
        }
        if !creature.in_the_picture(view_left) {
            continue; // a level's own end guard, before its end stage
        }
        // The whole balloon against the body as it stands: no rows are
        // asked of the animal, and its own reach is not what decides
        // this meet.
        let body = creature.body_box();
        if !boxes_hit(body, balloon) {
            continue;
        }
        log::debug!(
            "the balloon's box ({:.0},{:.0})-({:.0},{:.0}) and the {}'s ({:.0},{:.0})-({:.0},{:.0}) share {:.0}x{:.0} px",
            balloon.0,
            balloon.1,
            balloon.2,
            balloon.3,
            kind_of(objects, creature.src_index),
            body.0,
            body.1,
            body.2,
            body.3,
            (balloon.2.min(body.2) - balloon.0.max(body.0)).max(0.0),
            (balloon.3.min(body.3) - balloon.1.max(body.1)).max(0.0),
        );
        // What being met does to the animal is asked FIRST, and it is not
        // the blow's question. The blow's grace window is there so one
        // continuous touch does not spend the same body on every tick; it
        // is no reason a bird the whole balloon has already touched goes
        // on flying. The user's word at these five (2026-12-07): "if hit
        // lion should reduce amount of lion health and dead" — the paid
        // blow and the ended life are one meet, and the meet stands on
        // its own. `answer_the_meets_on_foot` asks the same meet of a
        // lion who is walking, and `answer_their_blows` then pays it in
        // the one place a blow is paid.
        if creature.dies_when_met() {
            // The life it carries is its own (`Creature::hp` — the
            // armor's touch reads it the same way), and one meet spends
            // it once. RAN's `ptaki.des` members key `AC_ENEMY` to their
            // `A_DEAD` and write no reel, so a bird that comes into the
            // balloon is ended by the meet — and the feather burst the
            // `gptak_ra_uj03`/`_uj014`/`_nowy03`/`_drugi04` sheets draw
            // is what it plays (the user, same day: "birds shouldnt block
            // ballon, they have animation of death after hit"). The 184
            // clouds of `chmury.des` write no transition anywhere, and
            // hang where they were, taking nothing (`Creature::dies_when_-
            // met`).
            let life = creature.hp().max(0.0);
            if creature.hit_by_lion(BALLOON_MEET, life, LionBlow::Blade) {
                log::info!(
                    "the balloon ends the {} at ({:.0},{:.0}): its own record answers being met with its death",
                    kind_of(objects, creature.src_index),
                    creature.centre,
                    creature.foot_line,
                );
            }
        }
        let dmg = creature.attack_damage();
        if dmg <= 0.0 {
            continue;
        }
        if !powers.takes_damage() {
            // Invisibility and the armor answer here too: the meet
            // reaches the balloon and takes nothing out of it.
            log::debug!(
                "the {} meets the balloon at ({:.0},{:.0}) and the body takes nothing",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
            );
            continue;
        }
        // The blow lands on the one health, through the same window and
        // the same one-blow budget a blow on foot spends (`answer_blow`
        // asks `hit_in_the_air` while a ride carries him).
        if !answer_blow(creature, lion, dmg, hit_len) {
            continue;
        }
        sound.play("au.wav");
        log::info!(
            "the {} hits the balloon and him for {dmg:.0} at ({:.0},{:.0}): energy {:.0}",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line,
            lion.energy(),
        );
    }
    if lion.out_of_energy() {
        // Out of energy in the sky, where it was spent: the same life law
        // the pit and the gap pay, at the spot he marked, and the driven
        // ride re-opens there when the deflation's rows run out (the
        // recordings of this level, the film reading §Q2: land, lose the
        // ride, fly again seconds later). The ride does not end at an
        // empty second pool, because there is no second pool.
        lose_a_life(lives, lion, creatures, *checkpoint, "down with the balloon, out of energy", death_ticks);
    }
}

/// THE SAME MEET ON THE GROUND (the user, 2026-12-07, at RAN.01's birds:
/// "bird on touch should die and give demage to lion"). An animal whose
/// OWN states answer being met with its death — asked from the record, by
/// `Creature::dies_when_met`, never from a kind list — is ended by the
/// lion's body coming into it on foot exactly as it is ended by the whole
/// balloon, and plays its own `A_DEAD` rows; what the touch costs him is
/// paid the way the balloon's meet pays it — through `answer_blow`, the
/// one place a blow's window and budget live, which pays the one health
/// whether a ride carries him or his own feet do.
///
/// WHY THE SAME RULE FOR BOTH: this engine applies one rule to every case
/// that meets it (AGENTS.md invariants). The meet that ends such an animal
/// is the same event — his body against its body — whether he is walking
/// or the balloon is carrying him; only the price differs, and the price
/// already has one law of its own. Measured over every staged bundle, the
/// records that answer `AC_ENEMY…` with `A_DEAD` name exactly one animal
/// class among the actors: RAN.01's five birds, so no other level's fight
/// moves.
fn answer_the_meets_on_foot(lion: &mut Lion, state: &mut FightState<'_>) {
    if lion.riding() {
        return; // the balloon has its own meet, and it runs first
    }
    let level = state.level;
    let creatures = &mut *state.creatures;
    let objects = &level.manifest.objects;
    let powers = &mut *state.powers;
    let sound = state.sound;
    let view_left = state.view_left;
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    let Some(his_body) = lion_body(level, lion, held) else {
        return;
    };
    for creature in creatures.iter_mut() {
        if !creature.dies_when_met() || creature.phase() == Phase::Dying {
            continue;
        }
        if !creature.in_the_picture(view_left) {
            continue; // the level's own bird, before its end stage
        }
        if !boxes_hit(creature.body_box(), his_body) {
            continue;
        }
        let life = creature.hp().max(0.0);
        if creature.hit_by_lion(BALLOON_MEET, life, LionBlow::Blade) {
            log::info!(
                "the lion's body ends the {} at ({:.0},{:.0}): its own record answers being met with its death",
                kind_of(objects, creature.src_index),
                creature.centre,
                creature.foot_line,
            );
        }
        // …and the touch is paid, on the same window and the same budget
        // every other blow spends. Paint pays nothing, and the armor and
        // the invisibility answer here exactly as they do at the balloon.
        let dmg = creature.attack_damage();
        if dmg <= 0.0 || !powers.takes_damage() {
            continue;
        }
        if !answer_blow(creature, lion, dmg, hit_len) {
            continue; // his grace took it: the meet is still spent, and nothing is owed twice
        }
        sound.play("au.wav");
        log::info!(
            "the {} hits the lion for {dmg:.0} at ({:.0},{:.0}): energy {:.0}",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line,
            lion.energy(),
        );
    }
}

/// /// The animals' blows against him, the life spent when his energy is
/// /// out, and the bodies in his way.
fn answer_their_blows(lion: &mut Lion, state: &mut FightState<'_>) {
    // A BALLOON carries him: the meeting with a body is not this loop's
    // business. `answer_the_balloon_meet` runs first, asks the whole
    // balloon against the body, pays for it and ends the animal whose
    // own record says being met is its death — and a run spent out there
    // is answered there, beside the place it was spent (stage one of the
    // sky, the user, 2026-12-07). Their own gestures here would be a
    // second payment for one touch, and their bodies are never a wall to
    // a ride (`push_lion_off_bodies`).
    if lion.riding() {
        return;
    }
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
        // WHILE A BALLOON CARRIES HIM an animal's own gesture is not how
        // the two of them meet: `answer_the_balloon_meet` is the one law
        // of the whole balloon against a body (stage one of the sky, the
        // user, 2026-12-07), and a bite here would be a second payment
        // for the same touch. The life a run spent out costs is still
        // spent below, in one place, for a ride and for a lion on foot.
        let their_own_blows = !lion.riding();
        let view_left = state.view_left;
        for creature in creatures.iter_mut() {
            if !their_own_blows {
                break;
            }
            if !creature.in_the_picture(view_left) {
                continue; // the level's own bird, before its end stage
            }
            if !creature.may_bite_now() {
                continue;
            }
            let (from_rows, from_body) = (creature.striking(), creature.bites_on_contact());
            if !from_rows && !from_body {
                continue;
            }
            // A BODY THAT IS HOLDING HIM IS NOT ALSO BITING HIM (the
            // owner's second ENA.03 list, 2026-12-14: "rest of enemies
            // shouldn't give damage on touch but by dedicated animation
            // and demage must be sync with giving damage (like in zaria
            // level)"). MEASURED FIRST, THE SYNC HE ASKS FOR IS ALREADY
            // TRUE, and `tell_the_blow_its_clock` below puts it on the log
            // to check: every ENA.03 blow that lands lands on the row its
            // art reaches on (`rblok` 0.43 s into its 1.23 s attack, out
            // 0.43..1.08; `krab` 0.31 of 1.00; `rekin` 1.01 of 1.25;
            // `rpila` 1.06 of 1.33; `rmlot` 0.48 of 1.62). What is NOT
            // true at this level is that the blow had anything to REACH:
            // its animals are stood in his lane and their class reach
            // wakes them the moment he is near — measured opening their
            // `A_ATAK` at 90, 75, 70, 59, 44, 40, 30, 12, 7 and 0 px
            // centre to centre, and at 40 px the two pictures already
            // overlap. So the window opens half a second late on a body he
            // has been pressed against since he arrived, and he pays for
            // what the hold already answered. The price of a row-armed
            // animal therefore asks a reach: a gesture opened on a body
            // already inside its picture plays its rows as the warning they
            // are and prices nothing (`Creature::picture_holds_him`,
            // `Creature::blow_reached_him`). WHY HIS WATER AND NOT ZARIA'S
            // GROUND: the question only exists where one body holds
            // another in the first place, which is the medium census
            // (`Lion::in_his_water`, `load_swim_medium` — measured over
            // every staged bundle to answer for ENA.03 alone). On ground a
            // body he stands inside moves him by its own `SOLID` word or
            // not at all, and its blow is asked exactly as ZARIA's always
            // was: her vulture opened her `A_ATAK` at 20 px and put the
            // blow on him at 0.85 s of her 1.20 s state, and "(like in zaria
            // level)" is the reading this keeps. Nor is it a second
            // price anywhere else: the touch-biters (`bites_on_contact` — the
            // `RYBKA` fields, the `PERLOPL` school) answer on the body by his
            // own word, and this level's chain-hung metal and ceiling drops
            // price the touch he asked each of them to price. The law, its
            // measurements and its pins: docs/gameplay-mechanics.md §Animals.
            if from_rows && lion.in_his_water() && !creature.blow_reached_him() {
                log::debug!(
                    "the {}'s gesture runs and prices nobody: his body already stood in its picture when the \
                     gesture opened, and there the body is what meets him",
                    kind_of(objects, creature.src_index)
                );
                continue;
            }
            // The attack box is the reach when the rows are what put the
            // blow out; with no rows, the reach is the body he walked
            // into. The one family that answers from its body while its
            // rows run is the level's standing blocks — `Creature::
            // blow_box` carries that law and why the block's blow is
            // asked where its hold is.
            let reach = if from_rows { creature.blow_box() } else { creature.body_box() };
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
                tell_the_blow_its_clock(objects, creature, from_rows);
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
        // with (see `lose_a_life`). A balloon's empty SHELL is not asked
        // here: it is spent and answered in one place, at the meet.
        if lion.out_of_energy() {
            lose_a_life(lives, lion, creatures, *checkpoint, "out of energy", death_ticks);
        }

        // Bodies in the lion's way: what a meeting does is said in
        // `push_lion_off_bodies`, and his box is the one the bites
        // above already needed.
        push_lion_off_bodies(lion, creatures, objects, view_left, &|lion| lion_body(level, lion, held));
    }
}

/// THE SYNC THE OWNER ASKED FOR IS A THING A READER CAN CHECK, not just
/// believe: wherever a blow lands, this names the state rows that own it
/// and where in them the blow was out — so a `hits the lion` line in a run
/// can be put against the window that armed it and the two read as one law
/// (`docs/gameplay-mechanics.md` §Animals; his words of 2026-12-14, "demage
/// must be sync with giving damage"). `debug` only: the anchors and goldens
/// run at `info`, so no recorded line moves with this.
fn tell_the_blow_its_clock(objects: &[PlacedObject], creature: &Creature, from_rows: bool) {
    if from_rows {
        let (into, len, (from, to)) = creature.blow_clock();
        log::debug!(
            "the {}'s blow lands {:.2} s into its {:.2} s attack, which is out between {:.2} and {:.2} s of \
             those rows",
            kind_of(objects, creature.src_index),
            into,
            len,
            from,
            to
        );
    } else {
        log::debug!(
            "the {}'s body is what meets the lion: its record arms no rows",
            kind_of(objects, creature.src_index)
        );
    }
}

/// A HEALTH BALLOON ENDS NO RIDE, AND THE RECORD IT REFUSES IS NAMED.
/// `pop_signal_delays` has read what the balloon's own `A_DEAD` writes —
/// RAN.01's is row 6, `GEN K_GEN2`, the word `[A_FLY_WUL]` reads toward
/// `[A_START_LAD1]` — and `answer_the_balloons` raises none of it at a lion
/// the balloon is carrying (the user, 2026-12-10, asked which of the two
/// readings to keep: "Never end the ride at a balloon"; docs/engine-conventions.md
/// §A HEALTH BALLOON ENDS NO RIDE). This function is where the refusal says
/// itself out loud: once per balloon, naming the word, the place, and which
/// ride it was refused at — the ride the level opened in its own sky, or one
/// his crown called — because a record this engine declines is named where
/// it is declined, never quietly dropped.
fn say_the_landing_word_refused(words: &[(f32, String)], balloon: &Balloon, driven: bool) {
    let Some((_, word)) = words.first() else { return };
    log::info!(
        "the balloon at ({:.0},{:.0}) wrote its landing word {word} and the ride keeps flying: a health balloon \
         ends no ride — the word is the record's, cited not dropped, and this ride is {}",
        balloon.centre,
        balloon.foot_line,
        if driven { "the level's own" } else { "one his crown called" }
    );
}

/// The balloons: his box against the picture the placement draws, the
/// heal, the pop and its state — and, since 2026-12-10, a ride that keeps
/// flying through the pop.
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
        // THE LEVEL'S OWN BALLOONS RESTORE WHAT A RIDE SPENDS (the user,
        // 2026-12-07: "balloons should restore hp"). A ride — the one the
        // level opened, or one a crown called — IS met by a `BAL` placement
        // it reaches, and what the meet gives back is the SHELL the ride
        // spends its blows on: a balloon's health is its balloon, and the
        // level's balloon line at y=252…300 is the sky stage's one
        // lifeline. CITED, NOT DROPPED: what this function first did,
        // which held a driven ride clear of every balloon it passed — the
        // pop's row-6 `GEN K_GEN2` word asks `[A_START_LAD1]` and lands
        // him (the RAN.01 census answer 5, the §Q2 cycle), and measured on
        // the sky keys the first pickup at (3424,252) ended stage one 9.3
        // km short of its crown. That ending now stands at NO balloon, for
        // no ride: asked which of the two readings to keep, the user chose
        // plainly (2026-12-10: "Never end the ride at a balloon"), and the
        // words before it, at the same sky, were the complaint ("still
        // sometimes animation of leaving baloon is invoked after get health
        // restore baloon"). What ends a ride is the level's chain: the
        // plate its own bird waits on (`Lion::ask_to_be_set_down`, which
        // raises the flight's OWN word), the crowns that hand the sky back
        // and take it, and the level's far face. What the meet keeps is the
        // fill and the pop — and on foot the pop still raises its word,
        // which is the record's reading for a lion with no ride to end.
        let riding = lion.riding();
        // WHICH ride it is — the one the LEVEL opened in its own sky, or one
        // a crown called — is no longer what the meet branches on: one rule
        // for every case that meets it. It is still named, because the log
        // that says a record is being refused should say which ride it is
        // refusing it at. Reading this off `ride_driven` was the older
        // defect, quoted at `lion::Lion::ride_is_the_levels_own`.
        let driven = lion.ride_is_the_levels_own();
        // A BALLOON IS ASKED ONLY WHERE IT HAS SOMETHING TO FILL: his
        // energy — the one health, on foot or in the air (the user,
        // 2026-12-10: "health restoring baloon shouldnt react when lion
        // have full hp"). The gate is the reference build's own pickup
        // path (PR-536: at full energy the pickup is skipped outright, and
        // the balloon is left whole to be picked up later), and since the
        // word of 2026-12-11 ("balloon shell and lion shouldnt have
        // separated hp") it is ONE gate and not one per body: the bar the
        // interface shows is the number a blow spends whatever is carrying
        // him, so a full bar has always been a full everything, and a
        // balloon that pops while filling nothing is exactly the reaction
        // the word refuses — and when this gate was written a ride his own
        // crown called was losing more than a picture at that pop, since
        // its landing word set him down (`a_health_balloon_a_called_ride_
        // reaches_at_a_full_bar_stays_hanging` measured it on RAN.01's
        // own band balloon at a full bar: burst, filled nothing, landed
        // him). That ending is refused now, at every balloon and for every
        // ride — the paragraph above, and the word that refused it is the
        // user's, not this engine's guess.
        // CITED, NOT DROPPED (the RAN.01 census answer 5, 2026-12-06):
        // its reading — a balloon a ride reaches pops whatever his energy,
        // because the chain a CROWN called ends only at that pop's word
        // and a ride that cannot end is unplayable — was kept from
        // 2026-12-06 on the strength of that last clause. The clause is
        // what was measured to be wrong: the chain has other endings, and
        // they are the level's own. Refusing the meet takes none of that
        // chain away either: the refused balloon is not spent, it hangs
        // whole and is asked again the next frame, and the first blow that
        // costs him anything gets its act. Every ride of this level runs
        // its volcano band, which spends that same energy on its own
        // columns (the accepted `ran-01-ride-edge` pays three of them
        // before the level's far face).
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(picture) = object_picture_box(&level.manifest, &objects[balloon.src_index]) else {
            continue;
        };
        if !boxes_hit(picture, lion_box) {
            continue;
        }
        // ONE BALLOON, ONE AMOUNT, WHOEVER IS HOLDING THE KEYS AND
        // WHATEVER IS CARRYING HIM: the pickup path is the only fill in
        // the game, on foot and in the air alike — the same 32, the same
        // never-past-full half of the PR-536 law, and one ledger for it
        // to fill (2026-12-11: "balloon shell and lion shouldnt have
        // separated hp"; and the day before, "demage should be tuned,
        // currently lion almost not getting demage" — a full refill made
        // every sky weightless).
        if !lion.heal(props.balloon_energy) {
            continue;
        }
        balloon.popped = Some(balloon_pop_seconds(objects, balloon.src_index, props.fallback_state_seconds));
        // A RIDE NEVER ENDS AT A HEALTH BALLOON — its own or anyone's. The
        // word this balloon's `A_DEAD` writes on its row 6 is a LANDING
        // word (`6,100,GEN K_GEN2`), and a balloon that has just filled
        // his bar is not where this level's sky ends: the ride's endings are
        // the level's chain, the plate its bird waits on, its crowns, its
        // far face (the word of 2026-12-10 above). That was already the law
        // for the drive the level owns; it is now the law for a ride his own
        // crown called too, one rule for every case that meets it. CITED,
        // NOT DROPPED: the record does write that word, and the pop still
        // pays all the rest of it — its rows play, its art goes, the
        // placement is spent — only the word is not raised at a lion who is
        // riding. It is said out loud once per balloon, with the ride named,
        // because a record refused by this engine is named where it is
        // refused. On foot the word is raised, exactly as the record reads:
        // a lion on foot has no ride for it to end.
        let words = pop_signal_delays(objects, balloon.src_index);
        if riding {
            say_the_landing_word_refused(&words, balloon, driven);
            balloon.pop_signals = Vec::new();
        } else {
            balloon.pop_signals = words;
        }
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
        // The number that was actually filled, whichever body reached it.
        log::info!(
            "the balloon at ({:.0},{:.0}) pops and fills energy by {amount:.0}: {:.0}",
            balloon.centre,
            balloon.foot_line,
            lion.energy(),
            amount = props.balloon_energy,
        );
    }
}

/// /// The question-mark boxes: their charges, the authored pop, and the
/// /// effect drawn from what this level can honour — its roster for the
/// /// prop, its own properties for which of the lion's own changes it
/// /// asks for.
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
    // pick (`A_WAIT`, `time=350`) — see `SurpriseBox`. A collect spends
    // the box: its own `A_WAIT` plays out and the box goes, which is the
    // half the sixteenth word asked for ("question marks/suprise boxes
    // should disappeard after collect", 2026-12-08). What it hands over
    // is drawn from the effects
    // THIS level can honour — the game's instruction book calls it a
    // random effect — and a box that finds nothing the lion can take now
    // spends itself anyway and says so. The meet is the one every other
    // pickup on this verb uses: his box against the box of the picture
    // the level placed (see the balloons above).
    for surprise in surprises {
        if surprise.tick(PHYS_DT) && !hidden.contains(&surprise.src_index) {
            // The pick's pop has played out: the original wrote
            // `-1` into the box's own energy when its last pick went,
            // and an object with no energy is gone.
            log::info!("the question-mark box at ({:.0},{:.0}) is spent and goes", surprise.centre, surprise.foot_line);
            hidden.push(surprise.src_index);
        }
        // ONE MEET, ONE PICK: the pick answers the CROSSING, not the
        // duration of the touch (`SurpriseBox::arrives` — the user,
        // 2026-12-07: "surprise boxes seems give rewards twice", and the
        // sky route measured exactly that, twice at each of its three
        // boxes). Asked first, before the pop and the count are read, so
        // the meet is tracked while the box is busy and the edge it answers
        // cannot be missed by a tick that had nothing else to do.
        let met =
            match (lion_body(level, lion, held), object_picture_box(&level.manifest, &objects[surprise.src_index])) {
                (Some(lion_box), Some(picture)) => boxes_hit(picture, lion_box),
                _ => false,
            };
        let arrived = surprise.arrives(met);
        if !arrived || surprise.popping() || surprise.charges == 0 {
            continue; // `0x3e6b6`: an empty box does nothing, and a busy one waits out its own `A_WAIT`
        }
        surprise.spend(box_pop_seconds(objects, surprise.src_index));
        // The box's sound is the one its OWN placement authored — both of
        // this level's `SURPRISE` lines write `sample=19`, and its row is
        // `surprise.wav`. It plays whether or not the box had anything to
        // hand over: the word is on the opening, not on the gift.
        if let Some(sample) = objects[surprise.src_index].sound {
            sound.play_index(sample);
        }
        // WHICH effects this box may hand over is asked of THIS level:
        // its roster for the prop, and its own section of
        // `config/levels.ron` for the word about what the player can see
        // (`powerups::BOX_EFFECTS_ARE_VISIBLE` — RAN.01's boxes, and no
        // others, hand over none of the two the player cannot see
        // working).
        let pool = power_effects(objects, props);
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
    let creatures = &*state.creatures;
    let sound = state.sound;
    let object_anims = &mut *state.object_anims;
    let crown_parts = &mut *state.crown_parts;
    let (crown_won_at, step) = (&mut *state.crown_won_at, state.phys_steps);
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Crowns. Their own record says a crown answers `K_GEN1` — the
    // meet signal, raised when his box meets the crown's picture — with
    // `A_TWIST`, 31 rows of 200 ms, and takes nothing: its `A_DEAD`
    // names no frame. So the touch plays its rows and marks the spot
    // (see `Crown` for why that is a checkpoint here) — and since those
    // rows lead nowhere else, the marked crown goes on turning.
    for crown in crowns {
        // A CROWN THE LEVEL STOOD BEHIND ITS WALL IS NOT THERE YET: no
        // meet of any body turns it or marks it, until the wall's own
        // chain has reached the state it never leaves
        // (`entities::Crown::waits_for_wall`, the owner's words
        // of 2026-12-15 at that set piece: "a crown with a checkpoint
        // should appear… currently the crown is visible at all times").
        // The tick the wall comes down this crown is opened
        // (`entities::open_the_fallen_walls_crowns`) and from then on it
        // behaves exactly like every other crown of every other level —
        // which is what those levels keep doing today, since none of them
        // places a wall.
        if crown.waits_behind_a_wall() {
            continue;
        }
        // THE ARENA'S CROWN STANDS WHERE THE LEVEL STOOD IT, FROM THE
        // FIRST FRAME (the thirty-first word, 2026-12-08, at RAN.01:
        // "checkpoint crown shouldnt appears at the end of fight should
        // be on beginig"). CITED, NOT DROPPED: the eleventh word ("after
        // a while, it should stop, and a crown animation should appear")
        // was read as hiding this placement until its stage ended —
        // which made the level's own checkpoint unreachable for the
        // whole fight it was the checkpoint FOR. What the stage's END
        // answers instead is the other half of the thirty-first word, in
        // the picture the seventeenth asked: the part of the level's
        // crown, restored when the bird flies out — "when boss fly out
        // should appears crown but hud element, it should appears after
        // boss fight", the cooked `hud/korona.png` pasted — and
        // `present::hud_sprites` already stands that belt part at the
        // middle of the view, blinking the part just won.
        let his_stage_runs = crown.waits_for.is_some_and(|bird| {
            creatures.iter().any(|creature| {
                creature.src_index == bird
                    && (creature.fight_waits() || (creature.fighting() && !creature.leaving_his_fight()))
            })
        });
        // THE STAGE'S END PAYS ITS PRIZE, ONCE. The bird is in his own
        // leaving states or has finished them — the boss "flies out",
        // his `A_ODLOT` rows ending the stage the record runs at
        // `BOSS_FIGHT_SECONDS` (the mechanic as the player states it:
        // "boss fight mehanic is simpy, lion must avoids bombs by some
        // time and boss fly out"). No meet of any crown is asked for
        // this. A bird that never entered the run never pays: no stage,
        // no prize — the crown stands as the plain checkpoint it is.
        if !crown.prize_paid
            && let Some(bird) =
                crown.waits_for.and_then(|bird| creatures.iter().find(|creature| creature.src_index == bird))
            && (bird.leaving_his_fight() || bird.fight_stage_over())
        {
            crown.prize_paid = true;
            *crown_parts += 1;
            // …and the part paid arms the show that draws it, on the same
            // step, for the length `present::CROWN_SHOW_TICKS` states.
            *crown_won_at = Some(step);
            log::info!(
                "the arena's own fight is over: its crown at ({:.0},{:.0}) restores a part of the level's \
                 crown: the run has won {crown_parts}, which is what the interface stands at the middle of the view",
                crown.centre,
                crown.foot_line
            );
        }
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
        // …and while the stage that owns this crown runs, the meet asks
        // no ride: the fight holds the ground. The thirty-first word says
        // "lion should go back to baloon and continue track" of the
        // fight's END — and what answers it is the level's OWN ask, the
        // meet of this crown, open again the moment the stage has ended:
        // the walk to the balloon, the inflation, the flight on
        // (`call_balloon`, the cycle the states write — land, walk, fly
        // again, roadmap §ON FILM RAN.01 Q2). The part paid is not itself
        // an ask: a chain that stood open from the stage's end would take
        // him aboard from any ground in the level, at any time after it,
        // and the walk to his crown is the walk the word describes.
        if met
            && !his_stage_runs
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
        // THE MEET MARKS THE CHECKPOINT, AND NOTHING MORE — not even for
        // the stage's crown: that prize belongs to the stage's END now
        // (the block above the meet — the thirty-first word superseded
        // this meet as the moment a stage's part was paid, cited there
        // and at `entities::Crown::waits_for`). What a LEVEL asks by its
        // own record stands untouched: ZARIA.02's crocodile writes
        // `AC_SHOW_CROWN` on the first row of its `[A_DEAD]`, and that
        // is the level's own word for a part, never a touch of a crown.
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
    // THE SKY'S FLOCK IS NOT TAKEN OUT OF THE LEVEL. A generator's bird
    // is ended by the meet — its own `AC_ENEMY → A_DEAD` rows play and
    // the body is beaten — but the flow goes on: `keep_the_flock_in_the_view`
    // winds it back at the line the flock enters behind (the user,
    // 2026-12-07: birds come in from behind the screen's right edge).
    // What a generator `GEN_RAN` words is a flow of birds, not five
    // individuals; the level's other animals keep both endings below.
    let taken_out = |creature: &Creature| {
        !creature.flies_the_screen()
            && (creature.dying_finished() || creature.left_the_level(world_height) || creature.fight_stage_over())
    };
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
    let gone: Vec<usize> = creatures.iter().filter(|creature| taken_out(creature)).map(|c| c.src_index).collect();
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
    // THE END THE LION'S OWN ROWS STATE, walked to its end (the v0.4
    // order's C6, ENA.03, 2026-12-12). His finish walk — raised only
    // by the mount ride reaching the mark the level places
    // (`lion/ride.rs`'s `step_mount`) — ends with its change state's
    // rows out; that is the level's own word that it is over, the
    // first clause of the order an end is asked in (census answer 7).
    // The SAME door the animal's word and the edge raise stands here
    // — no new state, no per-level branch — and the `level_end` film
    // and the win chain belong to the flow that already runs
    // (`walk_level_end`).
    if lion.level_finished() && !*level_change_asked {
        log::info!("the lion's stated finish rows are run: the level ends at the end his own records state");
        *level_change_asked = true;
    }
    // The last door in the order an end is asked in — the level's edge.
    // The clause and the whole reason it answers only here are in
    // `answer_the_levels_edge`.
    answer_the_levels_edge(lion, world_width, states_its_own_end, level_change_asked);
    if !gone.is_empty() {
        creatures.retain(|creature| !taken_out(creature));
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
    // The same health and the same price either way; what differs is the
    // body. A ride keeps its drive — no throw-back, no hit pose between
    // its states — and pays in the air (`Lion::hit_in_the_air`); a lion
    // standing takes it as his own (`hit_from`). One ledger for both
    // (2026-12-11: "balloon shell and lion shouldnt have separated hp").
    // And a body that GIVES UP asks its price without a throw at all
    // (`Creature::prices_without_a_throw`, the owner's order of 2026-12-14
    // at ENA.03's clam school — the touch is the only way it reaches him,
    // and it is not a blow that hurls him out of the level's opening).
    let landed = if lion.riding() {
        lion.hit_in_the_air(creature.centre, damage, hit_len)
    } else if creature.prices_without_a_throw() {
        lion.price_without_throw(damage, hit_len)
    } else {
        lion.hit_from(creature.centre, damage, hit_len)
    };
    creature.note_lion_bite();
    landed
}

/// The animals' bodies against the lion's — and THE RECORD'S WORD IS THE
/// WHOLE ANSWER (**ENGINE LAW**, 2026-12-13, at the same window that stood
/// the coral plant solid: asked what his list of that day — "for now
/// nothing is solid except that elements that i mentioned, i will tell what
/// should be solid step by step" — means for an animal's body, the answer
/// was "hurts, doesn't hold", the same words he had already given the green
/// fish and, on 2026-12-02, the birds: "SEP and SEP2 models are
/// permeable"). WHICH state is WHICH kind of body is authored, state by
/// state (`solid_word`): `SOLID` holds and neither side gives way,
/// `SEMI_SOLID` gives way, and a state that writes no word holds nothing —
/// it prices him where its picture stands and moves him not one pixel,
/// EXCEPT to a lion in the water his own rows told of, where every living
/// animal's body answers the giving-way half (the law, with the order it
/// narrows cited, is at the meeting below).
/// THE ENGINE'S OWN DEFAULT IS RETIRED, ITS MEASUREMENT KEPT: `Creature::
/// is_body` used to make any animal with rows to bite with a giving-way
/// body whatever its record wrote, so that a lion could not walk through a
/// vulture that was pecking at him (`a_lion_walks_up_to_a_vulture_and_not_
/// through_it`, the reading of 2026-12-02). That is taken back — the walk
/// through the unworded bird is what the owner asked for by name that same
/// day — and with it ENA.03's unworded `PERLOPL` school stops holding the
/// lane at its opening: measured the same day, held east against the coral
/// the owner stood, the school's fifth-of-the-penetration shoves carried
/// him back from x=220 to x=32 and the only way over the plant was a blow's
/// throw. What a meeting that IS worded does is the reference build's own
/// shape push (`body_push`). Out through the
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
///
/// And an animal the level holds out of its picture — its own end guard,
/// before its end stage — is not in the level to shove him either. The
/// `view_left` this asks is the same line the draw, the meets and the
/// flock flow ask (`Creature::in_the_picture`).
pub(crate) fn push_lion_off_bodies(
    lion: &mut Lion,
    creatures: &mut [Creature],
    objects: &[PlacedObject],
    view_left: f32,
    body_of: LionBox<'_>,
) {
    // A balloon the level drives is never shoved by a body. Its line is
    // what its own flight states' numbers give it, and `lion::ride_fly`
    // asks no body anywhere — this push is the only place one could
    // reach the ride at all. The user, 2026-12-07, at stage one of the
    // sky: "birds shouldnt block ballon". Up and down are all the player
    // has there, and a bird's body dragging the balloon off the line he
    // is steering is not a thing those two keys can answer. The record
    // this reads with is the flight's own: the ride's states ARE its
    // physics (`docs/engine-conventions.md`, §The balloon ride…).
    if lion.riding() {
        return;
    }
    if lion.in_hit_window() {
        return;
    }
    for creature in creatures.iter_mut() {
        if !creature.in_the_picture(view_left) {
            continue; // the level's own bird, before its end stage
        }
        if creature.phase() == Phase::Dying {
            continue;
        }
        // WHICH kind of body the state says it is, as the record's
        // SOLID-family word answers it: `Some(true)` for SOLID (neither
        // side gives way), `Some(false)` for SEMI_SOLID (it gives way),
        // and NOTHING for a state that writes no word — no word is no body
        // at all. THE ENGINE'S OWN DEFAULT IS RETIRED here, not somewhere
        // else: `Creature::is_body` used to answer for any animal with rows
        // to bite with, whatever its record wrote; the owner's words took
        // that back (see the law at `push_lion_off_bodies` above, and
        // `docs/gameplay-mechanics.md` §Walls and SOLID). The named
        // classes stand where they are named — the wall and its foot at
        // `gadgets::wall_faces`, the volcanoes at `level_build::
        // is_a_volcano` — and an animal stands exactly what its own states
        // write. What the unworded families of this repository are, read
        // off the bundles 2026-12-13: ENA.03's `PERLOPL`, `KOLC`, `REKIN`,
        // `RYBKA` and its 44 `RBLOK`, ZARIA.01's `SEP` and `SEP2`; what is
        // worded and keeps holding is the spider, rhinoceros, lizard,
        // vulture, crocodile, parrot and snake of ZARIA.01/02, KADMAR.07's
        // snake and cobra, KARA.07's and SADES.06's and TUNGA.11's animals.
        let authored = objects
            .get(creature.src_index)
            .and_then(|object| object.anims.get(creature.active_anim()))
            .and_then(|anim| solid_word(anim.solid.as_deref()));
        // EVERY LIVING ANIMAL IS A GIVING-WAY BODY TO A LION IN THE
        // WATER HIS OWN ROWS TOLD OF (the owner, 2026-12-14, at his
        // second ENA.03 list: *"enemies should be blocking, not
        // penetrable, same like in zarias level"*; asked at the
        // controls which of ZARIA's two effects he means — the
        // rhino's hold or the blow's throw-back — "A hold — bodies
        // physically stop him", and asked which of ENA's animals,
        // "Every living animal holds"). CARRIED, NOT INVENTED: the
        // answer is ZARIA's own `SEMI_SOLID` answer — gives way, a
        // fifth of the penetration, nothing at a touch of 5 px or
        // less — the same `separate_from_body` numbers the measured
        // rhino gave (into it at x=1645, out at 1631, the bite's
        // throw from there). CITED, NOT DROPPED — THE LAW THIS
        // NARROWS IS "nothing stands a body but the word its own
        // state writes" of 2026-12-13, and its ground half stands in
        // full: his order of 2026-12-02 that retired `Creature::
        // is_body` keeps every unworded animal of the land — ZARIA's
        // `SEP`, RAN's birds, every `KROPLA` and drop — moving him
        // not one pixel, exactly as pinned there. The scope is the
        // medium, not a level name: this widens only where a lion
        // runs the gait his own states author (`Lion::in_his_water`,
        // and the census measured 2026-12-14: ENA.03's lion rows are
        // the only ones that speak it). A dead animal is already out
        // of this loop, and one the level has taken out of its
        // picture; the reaction's window keeps bodies off him here
        // too, so a hold never stacks on a throw.
        let is_solid = match authored {
            Some(answer) => answer,
            None if lion.in_his_water() => false,
            None => continue,
        };
        let body = creature.body_box();
        if lion.foot_line <= body.1 {
            continue;
        }
        let here = match body_of(lion) {
            Some(body) => body,
            None => break,
        };
        separate_from_body(lion, here, body, is_solid, creature.centre);
    }
}

/// THE ONE LAW OF A BODY IN HIS WAY, asked alike of an animal
/// (`push_lion_off_bodies`) and of a face the level itself stands there
/// (`answer_the_volcanoes`, at their vents): the boxes must overlap on BOTH
/// axes and the axis to separate along is the shallower overlap; a meeting
/// whose
/// shallower side is the vertical one moves nobody, because these bodies
/// never hold anyone up; and only a body that does NOT give way takes the
/// speed that was pressing into it. Said once, so the two questions
/// cannot drift apart.
fn separate_from_body(
    lion: &mut Lion,
    here: (f32, f32, f32, f32),
    body: (f32, f32, f32, f32),
    is_solid: bool,
    other_side: f32,
) {
    let (overlap_across, overlap_line) =
        ((here.2 - body.0).min(body.2 - here.0), (here.3 - body.1).min(body.3 - here.1));
    if overlap_across <= 0.0 || overlap_line <= 0.0 || overlap_across >= overlap_line {
        return;
    }
    let shove = if lion.centre < other_side { -1.0 } else { 1.0 } * body_push(is_solid, overlap_across);
    if shove == 0.0 {
        return;
    }
    lion.centre += shove;
    if is_solid && (lion.speed_across > 0.0 && shove < 0.0 || lion.speed_across < 0.0 && shove > 0.0) {
        lion.speed_across = 0.0;
    }
}

/// THE LEVEL'S VOLCANOES RUN THE STATE CHAINS THEIR OWN RECORDS WRITE, AND
/// THE STATE THEY ARE ON DECIDES THE ANSWER (the user, 2026-12-07, at
/// RAN.01, in two orders the same day, the second read with the first in
/// it: "volcanos should be solid", then "now its blocking at the end on
/// lava from volcanno, but shouldn't, lava should be penetrable, but
/// eruptions should be with some interval to not give demage every time and
/// give oportunity to move without hurt").
///
/// THE INTERVAL IS IN THE LEVEL, NOT IN THIS ENGINE. `wulkany.des` and
/// `DYMY.DES` write these placements a chain of art states with hand-offs,
/// not a strip: the geyser at (12 930,230) is `[A_RUN]` — four rows of
/// 500 ms drawing 45…49 px of cone — `=AC_TIME→ [A_HIGH]`, eight rows of
/// 500 ms drawing 185…213 px of column, `=AC_TIME→ [A_RUN]` again; the lava
/// channel at (14 459,281) is `[A_RUN]`(11…14 px) `=AC_TIME→ [A_MIDDLE]`
/// (73…179) `=K_GEN1→ [A_RUN1]`(11…14) `=AC_TIME→ [A_HIGH]`(217…235)
/// `=AC_TIME→ [A_RUN]`. So a geyser is a cone for 2 s and a column for 4,
/// a channel throws a column that stands until the lion is in it, and the
/// cycles run 6 s to 25 s of the rows' own milliseconds (measured over the
/// shipped bundle's 14 volcanoes, 2026-12-07). `step_the_volcano_cycle`
/// plays those rows at those durations and follows those edges: `AC_TIME` is
/// the state's own clock running out — the reading `gadgets` already runs
/// for the level's trees — and `K_GEN1` is contact with the lion, the
/// engine's standing mapping for that key (`ll_cook::manifest::ObjectAnim::
/// transitions`), which is how the class itself says an eruption that burned
/// him has thrown what it had. A state that names no hand-off keeps its last
/// row, as `rows::Tempo::LegacyHold` means elsewhere.
///
/// ONE CLOCK FOR THE PICTURE AND THE BODY: the physics runs that chain and
/// `present::volcano_sprite` draws the row it reached, so the box below is
/// always the picture the player is steering by — the law this file has
/// always had for the class, now with the states the records authored
/// instead of the first one looped for ever.
///
/// What the state is telling, the level's own art says: the state drawing
/// the SHORTEST pictures is the placement's vent, its `cone`, and every
/// state above that line is what it throws. So ONE question, for every
/// placement of the class:
///
/// - **AT ITS VENT** the machine stands: `gejzer` and `kamole` are faces of
///   the level's ground for a walk and a ride alike, on the same
///   `separate_from_body` the animals' bodies answer, with the same
///   exception (a surface at or under his feet is a thing he is above, not a
///   thing in his way). `lawa` at its vent is a channel on the ground and
///   stops nobody: the user's word on the level's second stage was that its
///   lava is flown through.
/// - **ERUPTING** it is lava, whatever its element was. `separate_from_body`
///   is never reached — that is the block the second order refused — the
///   drive keeps its line, the lion walks through it, and the class's
///   authored `damage=` is paid through the same blow path every other
///   damaging body pays (`Lion::hit_in_the_air` for a ride, `Lion::hit_-`
///   `from` on foot).
///
/// AND ONE ERUPTION BURNS ONCE: the placement carries a `burned` word, set
/// when a blow of its lands and cleared when it is back at its vent. A ride
/// held inside a column pays for that eruption once and nothing more until
/// the cone comes back; a ride that waits the eruption out, or crosses while
/// the vent is showing, pays nothing at all — the "opportunity to move
/// without hurt" the order asks for, on the level's own timetable.
///
/// What this law still does NOT do: ask a blink. The hit-window keep-off in
/// `push_lion_off_bodies` is about a body that is not there to hurt him; a
/// face of the level's ground is not a thing his being briefly unhittable
/// can undo, and letting him stand inside a volcano for a second of flicker
/// is a picture, not a mercy. (`powers.takes_damage()` still gates the
/// blow, as it does every other one, so two things meeting him in one tick
/// are one price.)
fn answer_the_volcanoes(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let objects = &level.manifest.objects;
    let powers = &mut *state.powers;
    let sound = state.sound;
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    let (machines, channels) = (&mut *state.volcanoes, &mut *state.lava);
    let view = (state.view_left, state.view_right);
    // The class in two lists because the answer at its vent splits by the
    // element the level's own states name — the machine stands, the channel
    // does not. The answer while it throws is one law for all of them.
    for (volcanoes, stands_at_its_vent) in [(machines, true), (channels, false)] {
        for volcano in volcanoes {
            let Some(object) = objects.get(volcano.object) else {
                continue;
            };
            // AND THE WORD ITS OWN ROWS ASK, AT THE ROW THEY REACH. This class
            // writes two: measured on the shipped bundle (2026-12-10), 25 of
            // RAN.01's 133 `DNGANI` placements ask row 0 of their quiet states
            // `[A_RUN]`-family with `bulgoty.wav` — a vent bubbling — and 25
            // ask row 0 of their eruption states `[A_HIGH…]`/`[A_MIDDLE…]` with
            // `wulkan2.wav`. Nothing in this engine asked either; the class's
            // only sound was the blow it costs a body that came through it.
            // Gated to the picture by `ask_the_rows_word`, the same rule the
            // level's own lightning is asked on.
            step_the_volcano_cycle(volcano, object, PHYS_DT, |state_index, row| {
                ask_the_rows_word(sound, object, view, state_index, row)
            });
            let Some((state_index, frame, _)) = volcano.shown_picture(object) else {
                continue;
            };
            let Some(body) = placed_picture_box(&level.manifest, object, state_index, frame) else {
                continue;
            };
            if !volcano.erupting() {
                // Back at its vent: this eruption's price is done, and the
                // next one may ask its own.
                volcano.burned = false;
                if !stands_at_its_vent || lion.foot_line <= body.1 {
                    continue;
                }
                let Some(here) = lion_body(level, lion, held) else {
                    return;
                };
                separate_from_body(lion, here, body, true, (body.0 + body.2) * 0.5);
                continue;
            }
            let Some(here) = lion_body(level, lion, held) else {
                return;
            };
            if !boxes_hit(body, here) {
                continue;
            }
            // Met. Where the state names a `K_GEN1` hand-off, that is this
            // meeting: the eruption that reached him is over, and the next
            // one is the next chance it gets.
            end_the_eruption_the_lion_ends(volcano, object);
            if volcano.burned {
                continue;
            }
            // What the eruption costs is the class's authored `damage=` at
            // this level's price scale — the same ask `creatures::from_-
            // placed` makes of an animal's record, because it is one law
            // for every body the level places (`combat::DAMAGE_PRICE_-
            // SCALE`).
            let cost = state.props.price_of(object.damage.unwrap_or(0) as f32);
            if cost <= 0.0 || !powers.takes_damage() {
                continue;
            }
            // His energy, one ledger, whoever is carrying him — `answer_-
            // blow`'s two branches with no animal to keep a per-swing
            // budget, because this is not an animal: it is the level's
            // ground, and the ground is paid for the touching.
            let landed = if lion.riding() {
                lion.hit_in_the_air((body.0 + body.2) * 0.5, cost, hit_len)
            } else {
                lion.hit_from((body.0 + body.2) * 0.5, cost, hit_len)
            };
            if landed {
                volcano.burned = true;
                sound.play("au.wav");
                log::info!(
                    "the {} at ({},{}) burns the lion for {cost:.0}: energy {:.0}",
                    kind_of(objects, volcano.object),
                    object.pos.left,
                    object.pos.top,
                    lion.energy(),
                );
            }
        }
    }
}

/// THE CHAIN-HUNG ANCHORS — their swing, and what touching the metal costs.
///
/// ENA.03 hangs two `KOTWICA` pictures from the top of its opening on the
/// level's own nearest drifting plan (`level_build::Anchor` states the
/// element, the owner's word that named it, and what the records leave
/// unwritten). Three questions are answered here, in the order the records
/// can be asked:
///
/// 1. THE SWING, on this clock. Like the volcanoes and the lightning, the
///    picture is a state chain and one clock has to answer for the picture
///    and for the body, so the rows run at `PHYS_DT` and the draw asks the
///    row they reached (`present::anchor_sprite`); the row-word law asks the
///    `kotwica.wav` these two states name at rows 0 and 19, gated to the
///    picture like every other row word (`ask_the_rows_word`).
/// 2. WHERE THEY STAND. Both placements ride the level's `plan1a`, whose
///    scroll is (130,130): the plan drifts against the camera, and a body
///    meets the anchor where the plan stands it, which is where the player
///    sees it (`present::plane_shift`, the same shift the draw adds). That
///    is the moving the owner described, and it is the level's own — this
///    engine adds no motion of its own to the anchor, on either axis. CITED,
///    NOT DROPPED: since 2026-12-13 the plan's own PICTURE is pinned to the
///    world's floor (`present::the_level_leaves_this_plan_no_vertical_room`
///    — 700 px of picture standing in a 574 px world has no room to drift
///    up and down), and that pinning deliberately stops at the picture.
///    Pinning these two with it was tried and measured: their metal moved
///    into the lane every accepted route of this level swims, and no route
///    reached the mount again. The anchor law stays as accepted; if his own
///    play at the window says the anchors hang wrong over a still seabed,
///    that word moves them, and the place it lands is `present::plane_shift`.
/// 3. WHAT TOUCHING IT COSTS — at the anchor part of the picture and
///    nowhere else, so the chain a ride flies through takes nothing
///    ("only by touch anchor part not chain", 2026-12-13). The number is
///    the level's own for a hazard it did not price, at the level's own
///    scale (`creatures::UNPRICED_HAZARD_PRICE`, `Tunables::price_of`), and one
///    touch pays once: the metal is a window, and it re-arms when the touch
///    ends, exactly as a touch-biting animal does (`Creature::open_touch_
///    window`). The anchor itself is never hurt, never held and never felled:
///    the records name no life in it and the owner asked for none.
fn answer_the_chain_hung_anchors(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let objects = &level.manifest.objects;
    let sound = state.sound;
    let props = state.props;
    let view = (state.view_left, state.view_right);
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    let camera = state.camera;
    for anchor in &mut *state.anchors {
        let Some(object) = objects.get(anchor.object) else {
            continue;
        };
        // The rows, at the milliseconds they were written in. The state
        // names no hand-off and no meeting, so its rows ARE the loop — the
        // anchor swings out along its chain and back, forever (`advance_the_
        // placements_chain`, `the_state_loops_its_own_rows`).
        advance_the_placements_chain(
            object,
            &mut anchor.state,
            &mut anchor.row,
            &mut anchor.clock,
            PHYS_DT,
            true,
            |state_index, row| ask_the_rows_word(sound, object, view, state_index, row),
        );
        let Some(metal) = anchor.the_anchors_part_of_the_picture(object, &level.manifest) else {
            continue;
        };
        let shift = match (rides_a_plane(&level.manifest.layers, object), camera) {
            (Some(plane), Some(camera)) => plane_shift(&level.manifest.layers[plane], camera),
            _ => (0.0, 0.0),
        };
        let metal = (metal.0 + shift.0, metal.1 + shift.1, metal.2 + shift.0, metal.3 + shift.1);
        let Some(here) = lion_body(level, lion, held) else {
            // A body the level draws no picture of meets nothing — but its
            // swing has already run, and the next body that does arrive is
            // a fresh touch.
            anchor.met = false;
            continue;
        };
        if !boxes_hit(metal, here) {
            // Off the metal: the next touch may pay its price.
            anchor.met = false;
            continue;
        }
        if anchor.met {
            continue;
        }
        let cost = props.price_of(object.damage.unwrap_or(UNPRICED_HAZARD_PRICE) as f32);
        if cost <= 0.0 || !state.powers.takes_damage() {
            continue;
        }
        anchor.met = true;
        let landed = if lion.riding() {
            lion.hit_in_the_air((metal.0 + metal.2) * 0.5, cost, hit_len)
        } else {
            lion.hit_from((metal.0 + metal.2) * 0.5, cost, hit_len)
        };
        if landed {
            sound.play("au.wav");
            log::info!(
                "the chain-hung anchor at ({},{}) hits the lion for {cost:.0} at ({:.0},{:.0}): energy {:.0}",
                object.pos.left,
                object.pos.top,
                (metal.0 + metal.2) * 0.5,
                (metal.1 + metal.3) * 0.5,
                lion.energy(),
            );
        }
    }
}

/// THE DRIPPING CEILINGS — their swell, the drops they release, and what a drop
/// costs him.
///
/// ENA.03 hung seven `KROPLA` pictures at the roof of its mid-water run, on the
/// level's nearest drifting plan; the owner named the element in his second
/// ENA.03 list (2026-12-14): "should be implemented droped drops — dripping at
/// designated points, dealing damage on contact". CITED, NOT DROPPED: the same
/// pictures were this repository's "painted ambience" until that word
/// (`docs/engine-conventions.md`, §the swim medium). The whole law — the record,
/// what it leaves unwritten, the measured geometry of the seven columns, and the
/// scope that keeps every other level out — stands at `level_build::CeilingDrip`.
/// What this function owns is the ONE CLOCK, as for every placed chain before it:
///
/// 1. THE SWELL AND ITS RELEASE, at the milliseconds the rows were written in
///    (`advance_the_placements_chain`) and with the row-word the release names —
///    the `plum.wav` of `sample=` row 17 — asked at the row it stands on, gated
///    to the picture like every other word (`ask_the_rows_word`). At the moment
///    the chain reaches `A_GEN` the generator releases a drop AT ITS OWN POINT.
///    The release is never waited for and never synchronised: at a member's own
///    cap a fall to that floor takes ~26 s while the swell needs 13.1 s, so two
///    or three of one generator's drops stand in the air at once, and that is
///    what its records say — adding a wait would be this engine's word.
/// 2. THE FALL, on the member's `physics=` verbatim — its acceleration, its cap
///    — at the x the plan stands the generator in, the anchors' standing
///    (`plane_shift`), and this engine adds no motion of its own. It ENDS where
///    the level's ground is: the same swept landing query an animal's body
///    answers (`Terrain::surface_below`), measured as standing there — at those
///    seven columns it is the level's one sea line, y=560→570, with no other
///    horizontal surface under any of them. At that point its `A_DEAD` is asked:
///    the record's blank 1 s, drawn as nothing, and when that row has run out
///    the body is gone.
/// 3. WHAT TOUCHING IT COSTS — at the drop's picture and nowhere else, so the
///    swell on the ceiling, the plan it rides, and the paint order of it all take
///    nothing and cost nothing. The number is the level's own for a hazard its
///    records left unpriced, at the level's own scale
///    (`creatures::UNPRICED_HAZARD_PRICE` — the SAME constant the `RBLOK` lanes
///    and the chain-hung anchors pay, not a new number); one touch pays once and
///    re-arms when the touch ends, exactly as a touch-biting animal and an
///    anchor's metal do (`Creature::open_touch_window`, `Anchor::met`), and the
///    lion's grace window is the only other gap. The drop is never hurt, never
///    held and never stopped: its states write no `SOLID` word, and it stands
///    outside the 2026-12-14 body law not by an exception but by its nature —
///    that law reaches the level's animals through `world.creatures`, and no
///    drop of this family ever joined that list.
fn answer_the_dripping_ceiling(lion: &mut Lion, state: &mut FightState<'_>) {
    if state.drips.is_empty() {
        return;
    }
    let level = state.level;
    let objects = &level.manifest.objects;
    let terrain = state.terrain;
    let props = state.props;
    let sound = state.sound;
    let view = (state.view_left, state.view_right);
    let hit_len = state.fight.map_or(1, |fight| fight.hit_len);
    let held = state.inventory.selected();
    for drip in &mut *state.drips {
        let Some(object) = objects.get(drip.object) else {
            continue;
        };
        // The generator's own chain, and the release the moment it comes to the
        // row its record leaves the ceiling empty at — the same row its `sample=`
        // asks its sound on.
        let release = object.anims.iter().position(|anim| anim.state == "A_GEN");
        let mut releasing = false;
        advance_the_placements_chain(
            object,
            &mut drip.state,
            &mut drip.row,
            &mut drip.clock,
            PHYS_DT,
            true,
            |reached, row| {
                releasing |= Some(reached) == release;
                ask_the_rows_word(sound, object, view, reached, row);
            },
        );
        let Some(member) = drip.member.and_then(|index| objects.get(index)) else {
            continue;
        };
        if releasing {
            drip.released.push(crate::level_build::ReleasedDrop { fallen: 0.0, speed: 0.0, ended: None, met: false });
        }
        // Where the plan stands this generator for this camera — the same one
        // question the anchors ask, asked once for the whole column.
        let shift = match (rides_a_plane(&level.manifest.layers, object), state.camera) {
            (Some(plane), Some(camera)) => plane_shift(&level.manifest.layers[plane], camera),
            _ => (0.0, 0.0),
        };
        let post = (object.pos.left as f32 + shift.0, object.pos.top as f32 + shift.1);
        let (accelerate, cap) = crate::level_build::CeilingDrip::fall_numbers(member);
        let end_length = crate::level_build::CeilingDrip::the_end_rows_length(member);
        let base = drip.the_drops_box(member, &level.manifest, post);
        let here = lion_body(level, lion, held);
        for drop in &mut drip.released {
            if let Some(ran) = &mut drop.ended {
                *ran += PHYS_DT;
                continue;
            }
            let Some(base) = base else {
                // No picture to ask: the record still owns the fall, and the
                // drop falls on.
                drop.speed = (drop.speed + accelerate * PHYS_DT).min(cap);
                drop.fallen += drop.speed * PHYS_DT;
                continue;
            };
            let before = base.3 + drop.fallen;
            drop.speed = (drop.speed + accelerate * PHYS_DT).min(cap);
            drop.fallen += drop.speed * PHYS_DT;
            let landed =
                terrain.and_then(|ground| ground.surface_below((base.0 + base.2) * 0.5, before, base.3 + drop.fallen));
            if let Some((_, surface)) = landed {
                // Stood: the box sits on the level's ground and the record's
                // blank `A_DEAD` row begins its second of nothing. The touch is
                // still asked first — a drop ending at his feet met him.
                drop.fallen = surface - base.3;
                drop.speed = 0.0;
            }
            let Some(here) = here else {
                drop.met = false;
                continue;
            };
            let at = (base.0, base.1 + drop.fallen, base.2, base.3 + drop.fallen);
            if !boxes_hit(at, here) {
                // Off the drop: the next touch may pay its price.
                drop.met = false;
            } else if !drop.met {
                let cost = props.price_of(member.damage.unwrap_or(UNPRICED_HAZARD_PRICE) as f32);
                if cost > 0.0 && state.powers.takes_damage() {
                    drop.met = true;
                    let paid = if lion.riding() {
                        lion.hit_in_the_air((at.0 + at.2) * 0.5, cost, hit_len)
                    } else {
                        lion.hit_from((at.0 + at.2) * 0.5, cost, hit_len)
                    };
                    if paid {
                        sound.play("au.wav");
                        log::info!(
                            "the drop from the ceiling at ({},{}) hits the lion for {cost:.0} at ({:.0},{:.0}): energy {:.0}",
                            object.pos.left,
                            object.pos.top,
                            (at.0 + at.2) * 0.5,
                            (at.1 + at.3) * 0.5,
                            lion.energy(),
                        );
                    }
                }
            }
            if landed.is_some() {
                drop.ended = Some(0.0);
            }
        }
        drip.released.retain(|drop| drop.ended.is_none_or(|ran| ran < end_length));
    }
}

/// Runs one volcano's own state chain for one physics tick: the rows of the
/// state it is on, at the milliseconds those rows were written in, and at
/// the end of them the hand-off its record names. `AC_TIME` is the state's
/// clock run out and is the edge this follows; a state that names no such
/// edge keeps the last row it drew, because the level wrote no next picture
/// for it. The state names, not the row number: a hand-off is to another
/// state of the same placement, and the only ones the records write are of
/// that kind.
fn step_the_volcano_cycle(
    volcano: &mut crate::level_build::Volcano,
    object: &ll_cook::manifest::PlacedObject,
    dt: f32,
    crossed: impl FnMut(usize, usize),
) {
    // The one row clock every placed state chain runs on. Its states whose only
    // way out is the meeting loop while they wait, and the word a state's rows
    // ask is passed out to `crossed` — `answer_the_volcanoes` asks it, gated to
    // the picture like the level's own lightning.
    advance_the_placements_chain(object, &mut volcano.state, &mut volcano.row, &mut volcano.clock, dt, true, crossed);
}

/// Advances one placement's own state chain by one physics step — the one clock
/// every placed state chain in this engine runs on (`step_the_volcano_cycle`
/// and `answer_the_lightning` both call it, so the two cannot drift).
///
/// `AC_TIME` is the state's clock run out and is the edge this follows; a state
/// that names no such edge keeps the last row it drew, because the level wrote
/// no next picture for it — unless `may_loop` says otherwise, which is the volcano
/// class's answer for a state whose only way out is the meeting (`K_GEN1`).
///
/// `crossed` is called for every `(state, row)` the chain COMES TO: the first
/// row of a state it hands to, and every later row of the state it is on. A
/// state's own words — the `sample=` its rows ask — belong at that moment, and
/// this is the only place that knows it. A chain does not ask for the state it
/// was loaded standing in: only for the rows and hand-offs after it.
fn advance_the_placements_chain(
    object: &ll_cook::manifest::PlacedObject,
    state: &mut usize,
    row: &mut usize,
    clock: &mut f32,
    dt: f32,
    may_loop: bool,
    mut crossed: impl FnMut(usize, usize),
) {
    let Some(rows) = object.anims.get(*state).map(|anim| &anim.timeline) else {
        return;
    };
    if rows.is_empty() {
        return; // a state that names one still frame holds it, as written
    }
    *row = (*row).min(rows.len() - 1);
    *clock += dt;
    while *row + 1 < rows.len() && *clock >= rows[*row].1 as f32 / 1_000.0 {
        *clock -= rows[*row].1 as f32 / 1_000.0;
        *row += 1;
        crossed(*state, *row);
    }
    if *row + 1 < rows.len() || *clock < rows[*row].1 as f32 / 1_000.0 {
        return;
    }
    if let Some(next) = the_states_own_hand_off(object, *state) {
        *state = next;
        *row = 0;
        *clock = 0.0;
        crossed(next, 0);
        return;
    }
    // THE ERUPTION KEEPS ERUPTING WHILE IT WAITS FOR THE MEETING. A state
    // whose only way out is the meeting (`K_GEN1`) has no way out on the
    // clock, and holding its last row left the level's own ground standing
    // stiff: RAN.01's five channels of `lawa` and its nine `gejzer`/`kamole`
    // machines each write one such state — `[A_MIDDLE]`, eight rows of
    // eruption at 500 ms, hand-ing only `[A_RUN1]=K_GEN1` — so a plume the
    // balloon never reached froze at its last eruption frame indefinitely
    // (the user, 2026-12-10: "red lava sometimes stucking without animation
    // until touch"). The meeting still owns the way out: the touch asks
    // `end_the_eruption_the_lion_ends` at the moment of the meet, which is
    // the earlier path whenever the lion is there, and the price stays one
    // price (`volcano.burned`). What this says is only that a state's own
    // rows are a loop while it waits — the same loop the level's smoke and
    // bat pictures run on (`object_animator`'s `LegacyLoop`), applied to the
    // one class whose playback the physics owns.
    if may_loop && the_state_loops_its_own_rows(object, *state) {
        *row = 0;
        *clock = 0.0;
    }
}

/// A PLACEMENT'S ROW-WORD, ASKED IF THE PICTURE HOLDS THAT PLACEMENT. Both the
/// level's volcanoes and its own lightning run their chains on the physics'
/// clock, and a state's rows may name a sample of the level's list; the word
/// belongs at the row the chain comes to (`rows::the_sample_this_row_asks`) and
/// only for what the player is looking at. WHY THE PICTURE, measured at the
/// shipped level on 2026-12-10: the 52 lightnings stand every few hundred px
/// apart with no offset written between them, so all of them reach their bolt on
/// the same tick, and asked everywhere at once the level thunders twice a second
/// from end to end — 17 330 asks in the 175 s of its own flight route, 367 with
/// this gate on. That is a machine, not weather; the storm
/// (`level_build::Storm`) is what cut the bolts themselves after this gate cut
/// where their words could be heard. It is the same reason the level's standing
/// sounds are carried by distance (`sound::carry`) and its end-guard bird is
/// asked whether it is in the picture (`Creature::in_the_picture`).
fn ask_the_rows_word(sound: &sound::Sound, object: &PlacedObject, view: (f32, f32), at: usize, row: usize) {
    if !(view.0..=view.1).contains(&(object.pos.left as f32)) {
        return;
    }
    if let Some(sample) = object.anims.get(at).and_then(|anim| rows::the_sample_this_row_asks(anim, row)) {
        sound.play_row_word(sample);
    }
}

/// ONE BOLT AT A TIME, AND THE ONE NEAREST THE LION. The storm draws the moment
/// — `level_build::Storm` states why a clock of its own is needed, what record
/// word it overrides and at what measurement. This answers that moment at the
/// placement of the class the picture holds and that stands nearest the lion:
/// the word's "appears close to lion", with the picture — not an invented
/// distance — bounding what "close" can mean. The bolt itself is the record's,
/// unchanged: the placement runs its own chain from the blank row its chain
/// opens on, draws the ink its rows draw, asks its thunder at the row that
/// names it, and stands down when its own `AC_TIME` hand-off comes back to that
/// opening row. Only a striking placement has its clock running, so the level's
/// 52 of them are 52 chances at the storm's pace and not a strobe of 52.
fn answer_the_lightning(lion: &Lion, state: &mut FightState<'_>) {
    if state.lightning.is_empty() {
        return;
    }
    let objects = &state.level.manifest.objects;
    let view = (state.view_left, state.view_right);
    let asked_for_a_strike = state.storm.step(PHYS_DT, state.props);
    if asked_for_a_strike {
        let mut nearest: Option<(f32, usize)> = None;
        for (index, flash) in state.lightning.iter().enumerate() {
            if flash.striking {
                continue; // one bolt is the level's limit; two would be a strobe
            }
            let Some(object) = objects.get(flash.object) else {
                continue;
            };
            let stands_at = object.pos.left as f32;
            if !(view.0..=view.1).contains(&stands_at) {
                continue;
            }
            let from_the_lion = (stands_at - lion.centre).abs();
            if nearest.is_none_or(|(best, _)| from_the_lion < best) {
                nearest = Some((from_the_lion, index));
            }
        }
        if let Some((_, index)) = nearest {
            let object = &objects[state.lightning[index].object];
            let length = crate::level_build::Lightning::the_strikes_length_seconds(object, &state.level.manifest);
            state.storm.light_the_screen(length);
            let flash = &mut state.lightning[index];
            flash.state = 0;
            flash.row = 0;
            flash.clock = 0.0;
            flash.striking = true;
        }
    }
    let sound = state.sound;
    for flash in &mut *state.lightning {
        if !flash.striking {
            continue;
        }
        let Some(object) = objects.get(flash.object) else {
            continue;
        };
        // Whether the record has come round: its hand-off back to the state the
        // chain opens on is the end of one appearance, and that state's opening
        // row draws no ink — which is what this placement looks like when it is
        // not striking, and why standing down needs no other picture.
        let mut the_record_is_spent = false;
        advance_the_placements_chain(
            object,
            &mut flash.state,
            &mut flash.row,
            &mut flash.clock,
            PHYS_DT,
            false,
            |reached, row| {
                the_record_is_spent |= reached == 0;
                ask_the_rows_word(sound, object, view, reached, row);
            },
        );
        if the_record_is_spent {
            flash.striking = false;
        }
    }
}

/// True when this state's rows are a loop while the state waits: either it
/// names a way out and every way out it names is the meeting (`K_GEN1`), so
/// the clock has nothing to take, or it names no way out at all — ENA.03's
/// `KOTWICA` swing, whose single `A_RUN` state writes 31 rows and an empty
/// transition list, because the level meant it to swing out and back forever
/// (2026-12-13). Measured the day this was widened, and pinned by
/// `combat::tests::no_state_of_the_class_this_clock_runs_names_no_way_out_at_all`:
/// over every bundle this repository carries, no state of the volcano class this
/// clock runs writes no edge — RAN.01's nine machines and five lava channels
/// every name one — so the second branch reaches the anchors and nothing else.
fn the_state_loops_its_own_rows(object: &ll_cook::manifest::PlacedObject, state: usize) -> bool {
    object.anims.get(state).is_some_and(|anim| {
        anim.transitions.is_empty() || anim.transitions.iter().all(|(_, condition)| condition == "K_GEN1")
    })
}

/// The state this one hands to when its rows have run: its own
/// `AC_TIME` line, in the order the level wrote them. `None` when the
/// placement names no timed hand-off — and the states whose only edge is
/// `K_GEN1` are reached at the meeting itself, below, not by the clock.
fn the_states_own_hand_off(object: &ll_cook::manifest::PlacedObject, state: usize) -> Option<usize> {
    let anim = object.anims.get(state)?;
    let (target, _) = anim
        .transitions
        .iter()
        .find(|(_, condition)| condition == "AC_TIME")
        .or_else(|| anim.transitions.iter().find(|(_, condition)| condition != "K_GEN1"))?;
    object.anims.iter().position(|other| other.state == *target)
}

/// `K_GEN1` is contact with the lion — the engine's standing mapping for
/// that key — and the volcano class is the record that says what it is for
/// on a machine: RAN.01's lava and rock write `[A_MIDDLE]=K_GEN1→[A_RUN1]`,
/// so the eruption that reached him collapses at that touch and its next one
/// waits for the chain to come round again. Asked at the meeting, not at the
/// clock: the touch IS the condition.
fn end_the_eruption_the_lion_ends(volcano: &mut crate::level_build::Volcano, object: &ll_cook::manifest::PlacedObject) {
    let Some(anim) = object.anims.get(volcano.state) else {
        return;
    };
    let Some((target, _)) = anim.transitions.iter().find(|(_, condition)| condition == "K_GEN1") else {
        return;
    };
    if let Some(next) = object.anims.iter().position(|other| other.state == *target) {
        volcano.state = next;
        volcano.row = 0;
        volcano.clock = 0.0;
    }
}

/// THE LEVEL'S PAINTED FIRST LAYER IS A WALL FOR A RIDE (the user,
/// 2026-12-07, at RAN.01: "not all volcanos are solid … all first layer
/// should be solid", with the balloon drawn inside a painted cone). The
/// boxes are the layer's own drawn top, read at load — no table, no
/// offset, no hand-laid line (`layer_art`, which carries the measurements
/// and the reason it is a module). A cone the artist painted is a cone the
/// balloon cannot fly through: the same `separate_from_body` the animals'
/// bodies and the volcano faces answer, so the three cannot drift apart,
/// and the same exception with it — a surface at or under his feet is a
/// thing he is above, not a thing in his way, which for a balloon drawn
/// over its foot line is exactly "the whole balloon is clear of it".
///
/// A WALL, NEVER A FLOOR. The same day's play asked for the other shape —
/// a surface the ride would be held up by, which lifts a balloon over
/// rising ground and lets it sit on a cone — and the user refused it:
/// "baloon shoudnt can land, in first phase should be can to block but it
/// can not say on the top of terrain". So the mountain stops the balloon
/// and never carries it: the answer is a shape push, and the ride that
/// wants the far side of a cone has to climb over it, as its own
/// `[A_UP_WUL]` is the only way to do that anyway.
///
/// ASKED OF A RIDE. The other half of the rule is the user's answer to
/// the question the measurement forced (2026-12-07, asked twice): the
/// painted field stands up to 217 px above the level's recorded walk
/// line, and read as walls under a walking lion it blocks 2 216 of his
/// last stretch's 3 111 columns in runs up to 547 px while his own jump
/// carries his feet 56 — his level would stop being walkable. So for him
/// the picture is laid as ground once, at the load, and only over the
/// level's last repetition of itself: `layer_art::PaintedGround::walkway`,
/// in `world::level_records::build_the_ground_and_walls`. He stands on the
/// tops there and climbs them, exactly as he stands on every hill this
/// engine draws, whose sides are one-way surfaces too.
///
/// Like the volcano faces, it asks no damage and no blink: what stops the
/// ride is the rock, and `damage=` belongs to the meet of a body that can
/// be hit.
fn answer_the_painted_faces(lion: &mut Lion, state: &mut FightState<'_>) {
    if !lion.riding() || state.painted_walls.is_empty() {
        return;
    }
    let Some(here) = lion_body(state.level, lion, state.inventory.selected()) else {
        return;
    };
    // The walls are sorted by the height of their top, so this stops at
    // the first face that hangs at or below his feet: a ride above the
    // painted ground meets a handful of cone faces, not the map.
    let upto = state.painted_walls.partition_point(|wall| wall[1] < lion.foot_line);
    for &[left, top, right, bottom] in &state.painted_walls[..upto] {
        separate_from_body(lion, here, (left, top, right, bottom), true, (left + right) * 0.5);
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
mod tests;
