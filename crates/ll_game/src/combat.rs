//! The level's fight, in one place (moved out of `main.rs` intact,
//! docs/archive/REFACTOR-PLAN.md P1): what the lion's authored attack states
//! mean — the kit the level's records load, where each blow runs inside a
//! state, and the one tick of the whole fight as the bodies answer each other.
//! The hit law is the record's: a blow lands only inside the rows its state
//! armed with `ATC_ON`…`ATC_OFF`.

use crate::mechanics::{body_push, solid_word};
use crate::tunables::Tunables;
use ll_format::manifest::{PlacedObject, StateTimeline};

use crate::assets::LevelAssets;
use crate::creatures::{Creature, LionBlow, Phase};
use crate::entities::{Balloon, Crown, SurpriseBox};
use crate::items::{Inventory, ItemKind};
use crate::lion::{self, Blow, Facing, FightSpec, FightVariant, LION_CONTACT_DAMAGE, Lion, PHYS_DT};
use crate::playback::Animator;
use crate::powerups::{ARMOR_TOUCH, Draw, Effect, Powers};
use crate::sound;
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

use crate::playback::find_timeline;
use crate::present::lion_body;
use crate::rows::{TIME_FEED_SCALE, row_start_ticks, state_ticks};
use crate::{animal_left_behind, kind_of, lion_strike_box, lose_a_life};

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

/// The lion's own blow, only at the rows his state armed it, the
/// armor's touch while it runs, and the hand-off that drops the
/// running swing when he is out of a fight.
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
        // asks `hit_in_the_air` while a ride carries him). A ride is not
        // the water, so the throw rule of `answer_blow` never asks here.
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
        // `answer_blow` carries the one throw rule — the owner's word of
        // 2026-12-16 — and asks which form this meet takes of the
        // striker's own state.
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

/// The animals' blows against him, the life spent when his energy is
/// out, and the bodies in his way.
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
    //
    // WHAT THROWS HIM AND WHAT ONLY PRICES, ONE RULE (the owner's word of
    // 2026-12-16 at ENA.03, docs/JOURNAL.md): the throw-back belongs to
    // the ATTACK — the blow a creature armed from its own rows, which is
    // `Creature::striking` asked here, the same ask the loop above makes
    // of it, and the level's chain-hung metal, which swings at him —
    // while the price of a TOUCH asks health, window and reaction and
    // moves him nothing. So in the water his own states wrote: a body the
    // lion's meeting is the whole of — the touch-biters, asked with no
    // rows of their own — pays through `Lion::price_without_throw`, and
    // so does ANY blow inside the corridor the level's lane blocks make,
    // where the carried water owns his place and a throw would spend a
    // lane he is steering. CITED, NOT DROPPED: the give-up school's own
    // no-throw law of 2026-12-14 (`Creature::prices_without_a_throw`)
    // stands, now one named case of that one rule rather than a family
    // exception; and the ground keeps its reaction whole — his word here
    // is about the water's push, and ZARIA's and RAN's throws stand
    // exactly as pinned there. The chain-hung anchors keep their throw by
    // the same word — they attack him — and it is the anchor path
    // (`answer_the_chain_hung_anchors`) that still calls `hit_from`,
    // while the drops now pay without one.
    let landed = if lion.riding() {
        lion.hit_in_the_air(creature.centre, damage, hit_len)
    } else if creature.prices_without_a_throw()
        || !creature.striking() && lion.in_his_water()
        || lion.stands_in_his_levels_corridor()
    {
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
        // else: `Creature::is_body`, cited as replaced used to answer for any animal with rows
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
pub(super) fn separate_from_body(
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

mod hazards;
mod pickups;

use hazards::*;
use pickups::*;

#[cfg(test)]
mod tests;
