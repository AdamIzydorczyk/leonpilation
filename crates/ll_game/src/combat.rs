//! The level's fight, in one place (moved out of `main.rs` intact,
//! docs/archive/REFACTOR-PLAN.md P1): what the lion's authored attack states
//! mean — the kit the level's records load, where each blow runs inside a
//! state, and the one tick of the whole fight as the bodies answer each other.
//! The hit law is the record's: a blow lands only inside the rows its state
//! armed with `ATC_ON`…`ATC_OFF`.

use ll_cook::manifest::{PlacedObject, StateTimeline};
use crate::mechanics::{body_push, solid_word};

use crate::assets::LevelAssets;
use crate::creatures::{Creature, Phase};
use crate::entities::{
    BALLOON_ENERGY, Balloon, Crown, SurpriseBox, balloon_pop_seconds, box_pop_seconds,
    crown_twist_seconds,
};
use crate::items::{Inventory, ItemKind};
use crate::lion::{
    self, Blow, ENERGY_AT_START, FightSpec, FightVariant, Facing, Lion,
    LION_CONTACT_DAMAGE, PHYS_DT,
};
use crate::playback::Animator;
use crate::powerups::{ARMOR_TOUCH, Draw, Effect, Powers};
use crate::sound;
use crate::level_build::world_size;
/// Where a lion's own picture's box is: the level asks `lion_body`, a
/// test answers with a plain box. It is asked again for every body in
/// his way, because an earlier push has already moved him and the next
/// meeting is measured from where he got to.
type LionBox<'a> = &'a dyn Fn(&Lion) -> Option<(f32, f32, f32, f32)>;

use crate::playback::{find_timeline, object_state_timeline};
use crate::rows::{row_start_ticks, state_ticks, Tempo, TIME_FEED_SCALE};
use crate::powerups::{grant, power_effects};
use crate::present::lion_body;
use crate::{
    animal_left_behind, kind_of, lion_strike_box,
    lose_a_life, object_picture_box,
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
        self.hands
            .iter()
            .find(|(k, _)| *k == held)
            .and_then(|(_, specs)| specs[variant.index()].as_ref())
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
    let fork = tl
        .loops
        .iter()
        .map(|(row, _)| *row)
        .max()
        .unwrap_or(last)
        .min(last);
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
        if rows.timeline.iter().all(|(_, d)| *d == 0) {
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
pub(crate) fn hands_off(tl: &StateTimeline) -> Option<&str> {
    tl.transitions
        .iter()
        .find(|(target, _, cond)| {
            target.as_str() != tl.state.as_str()
                && cond.split(',').any(|c| c.trim() == "AC_BREAK_NEXT")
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
pub(crate) fn own_hide(tl: &StateTimeline) -> Option<StateTimeline> {
    let fork = tl.loops.iter().map(|(row, _)| *row).max()?;
    let tail = tl.timeline.get(fork + 1..)?.to_vec();
    let standing = tl.timeline.get(fork)?.0;
    if tail.is_empty() || tail.iter().all(|(frame, _)| *frame == standing) {
        return None; // no picture of its own: this state hides nothing
    }
    let mut hidden = tl.clone();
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
        let specs: [Option<FightSpec>; 3] = std::array::from_fn(|i| {
            let tl = find_timeline(anims, states[i], "")?.clone();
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
                target == &tl.state
                    && row.as_deref() == Some("x")
                    && keys.split(',').any(|key| key.trim() == "K_FIRE")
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
                variant: [FightVariant::Ground, FightVariant::Down, FightVariant::Up][i],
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

/// X with a weapon in hand: the authored attack. The pose is the one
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
    let Some(spec) = kit.as_ref().and_then(|k| k.spec(held, variant)).cloned() else {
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
// The world's fighting state is passed field by field, as the other
// step helpers here do: `frame` holds `self.lion` borrowed, so no
// `&mut self` can reach this code.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_fight(
    lion: &mut Lion,
    creatures: &mut Vec<Creature>,
    fight: Option<&FightKit>,
    active: &mut Option<FightSpec>,
    balloons: &mut [Balloon],
    surprises: &mut [SurpriseBox],
    draw: &mut Draw,
    powers: &mut Powers,
    crowns: &mut [Crown],
    inventory: &mut Inventory,
    object_anims: &mut [Option<Animator>],
    hidden: &mut Vec<usize>,
    left_behind: &mut Vec<(usize, f32, f32, Facing)>,
    lives: &mut u32,
    checkpoint: &mut (f32, f32),
    departure_ticks: i64,
    death_ticks: i64,
    sound: &sound::Sound,
    level: &LevelAssets,
) {
    let held = inventory.selected();
    let hit_len = fight.map_or(1, |f| f.hit_len);
    let objects = &level.manifest.objects;

    // His blow, only at the rows his own state armed it.
    if lion.fight_hit_open() && let Some(body) = lion_body(level, lion, held) {
        let strike = lion_strike_box(body, lion.facing);
        for c in creatures.iter_mut() {
            if c.phase() == Phase::Dying || !boxes_hit(strike, c.body_box()) {
                continue;
            }
            let before = c.hp();
            if !c.hit_by_lion(lion.fight_id(), LION_CONTACT_DAMAGE) {
                continue; // this swing already spent its hit on this body
            }
            log::info!(
                "the lion's blow lands on the {} at ({:.0},{:.0}): life {} -> {}{}",
                kind_of(objects, c.src_index),
                c.x,
                c.y,
                before,
                c.hp(),
                if c.phase() == Phase::Dying { ", it dies" } else { "" }
            );
            if c.phase() == Phase::Dying {
                // What the animal's own record carried comes down with
                // the animal. The level writes the rhino's picture inside
                // the rhino — `NOSOROG,…` then its properties then
                // `PICT,panc.seq,20,29` — and the only place that means
                // anything for the rest of the level is where the animal
                // fell: its place, the level its feet stood on, and its
                // facing, because that is the frame of art the picture
                // takes the place of (`fallen_picture_place`).
                animal_left_behind(&level.manifest, objects, c, left_behind);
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
        for c in creatures.iter_mut() {
            // The meet is the one the animal itself uses against him: its
            // own reach box against his body (`Creature::attack_box`). A
            // body that is solid against his is pushed out of his, so
            // their bodies never overlap, and this is the only reach the
            // level's own geometry has for a touch — which is also why a
            // rhino can bite him and his armor can answer it.
            if c.phase() != Phase::Alive || !boxes_hit(c.attack_box(), body) {
                continue;
            }
            let life = c.hp().max(0.0);
            if !c.hit_by_lion(ARMOR_TOUCH, life) {
                continue;
            }
            log::info!(
                "the lion's armor ends the {} at ({:.0},{:.0}): it reached him",
                kind_of(objects, c.src_index),
                c.x,
                c.y
            );
            if c.phase() == Phase::Dying {
                animal_left_behind(&level.manifest, objects, c, left_behind);
            }
        }
    }
    if !lion.fighting() {
        *active = None;
    }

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
    for c in creatures.iter_mut() {
        if let Some(row) = c.just_asked() {
            sound.play_index(row);
        }
    }

    // Their blows. An animal with an attack state bites at the strike of
    // its own rows — the wind-up before it and the pull-back after it
    // reach nobody, whatever the animal's box says (see
    // `Creature::striking`). An animal the level wrote `damage=` for and
    // gave no attack state — every fish in this lake — has no rows to
    // carry a bite, so its body is the bite (`Creature::bites_on_
    // contact`), and what keeps it honest is the lion's own grace after
    // a hit, not a second clock. An animal still inside ITS own hurt
    // window — blinking from a blow that just landed — answers nothing
    // either: the blink means nobody is home to bite.
    if let Some(lion_box) = lion_body(level, lion, held) {
        for c in creatures.iter_mut() {
            if c.phase() != Phase::Alive
                || c.hurt_window() > 0.0
                || c.attack_damage() <= 0.0
            {
                continue;
            }
            let (from_rows, from_body) = (c.striking(), c.bites_on_contact());
            if !from_rows && !from_body {
                continue;
            }
            // The attack box is the reach when the rows are what put the
            // blow out; with no rows, the reach is the body he walked
            // into.
            let reach = if from_rows { c.attack_box() } else { c.body_box() };
            if !boxes_hit(reach, lion_box) {
                // For a touch-biter the touching IS the attack: the
                // blow is armed again when the touch ends, so one
                // press of the lion cannot be drained one hit per
                // blink. A row-armed animal re-arms at its next
                // attack, never mid-window (`Creature::open_touch_
                // window`).
                if from_body {
                    c.open_touch_window();
                }
                continue;
            }
            // And ONE started attack puts ONE blow on the lion —
            // `hit_by_lion`'s per-swing budget, this way round. His
            // own grace window was the only thing between the aims of
            // a single strike window, and where the window outlasts
            // his reaction the same attack hit him twice: "spiders
            // and sep can do double hit" (the user, 2026-11-30).
            if c.lion_bitten() {
                continue;
            }
            let dmg = c.attack_damage();
            if !powers.takes_damage() {
                // Invisibility ("Enemies don't damage us with their
                // attacks or on contact") and the armor both answer here:
                // the blow reaches him and takes nothing. What is NOT an
                // animal — the water, a fall, a pit — is not this loop,
                // and no effect keeps those off him.
                log::debug!(
                    "the {} bites at the lion at ({:.0},{:.0}) and takes nothing",
                    kind_of(objects, c.src_index),
                    c.x,
                    c.y
                );
                continue;
            }
            if lion.hit_from(c.x, dmg, hit_len) {
                // The blow landed: this attack is spent against him
                // until it starts again (`Creature::lion_bitten`).
                c.note_lion_bite();
                // Row 12 of the level's list is `au.wav` — the lion's own
                // cry, and the only row in it that is a cry. It answers
                // the hit, not the animal that dealt it.
                sound.play("au.wav");
                log::info!(
                    "the {} hits the lion for {dmg:.0} at ({:.0},{:.0}): energy {:.0}",
                    kind_of(objects, c.src_index),
                    c.x,
                    c.y,
                    lion.energy(),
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
        push_lion_off_bodies(lion, creatures, objects, &|l| lion_body(level, l, held));
    }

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
    for b in balloons {
        if let Some(left) = &mut b.popped {
            *left = (*left - PHYS_DT).max(0.0);
            if *left <= 0.0 && !hidden.contains(&b.src_index) {
                // The pop has played out: the placement is gone, the
                // way a picked-up fruit's is.
                hidden.push(b.src_index);
            }
            continue;
        }
        // Full, and the balloon is left hanging: the original does not
        // pop it, and it is there to be popped later.
        if lion.energy() >= ENERGY_AT_START {
            continue;
        }
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(picture) = object_picture_box(&level.manifest, &objects[b.src_index]) else {
            continue;
        };
        if !boxes_hit(picture, lion_box) {
            continue;
        }
        if !lion.heal(BALLOON_ENERGY) {
            continue;
        }
        b.popped = Some(balloon_pop_seconds(objects, b.src_index));
        // Row 14 is `balon.wav`. The class here is `BAL` and its art is
        // `balonik.ani` — `balonik`, "little balloon" — and the row is the
        // level's own word for the same thing: this is the one act a balloon
        // has, and it names its pop.
        sound.play("balon.wav");
        // The pop is the level's own state: its `A_DEAD` (`bal_dym`),
        // played once and held while its rows run out.
        let tl = object_state_timeline(&objects[b.src_index], "A_DEAD");
        if let (Some(tl), Some(Some(a))) = (tl.as_ref(), object_anims.get_mut(b.src_index)) {
            a.set_timeline(tl, Tempo::LegacyHold);
            a.restart();
        }
        log::info!(
            "the balloon at ({:.0},{:.0}) pops: energy {:.0}",
            b.x,
            b.y,
            lion.energy()
        );
    }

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
    for s in surprises {
        if s.tick(PHYS_DT) && !hidden.contains(&s.src_index) {
            // The last pick's pop has played out: the original wrote
            // `-1` into the box's own energy when it spent that charge,
            // and an object with no energy is gone.
            log::info!(
                "the question-mark box at ({:.0},{:.0}) is out of picks and goes",
                s.x,
                s.y
            );
            hidden.push(s.src_index);
        }
        if s.popping() {
            continue;
        }
        if s.charges == 0 {
            continue; // `0x3e6b6`: an empty box does nothing
        }
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(picture) = object_picture_box(&level.manifest, &objects[s.src_index]) else {
            continue;
        };
        if !boxes_hit(picture, lion_box) {
            continue;
        }
        s.spend(box_pop_seconds(objects, s.src_index));
        // The box's sound is the one its OWN placement authored — both of
        // this level's `SURPRISE` lines write `sample=19`, and its row is
        // `surprise.wav`. It plays whether or not the box had anything to
        // hand over: the word is on the opening, not on the gift.
        if let Some(n) = objects[s.src_index].sound {
            sound.play_index(n);
        }
        let pool = power_effects(objects);
        let given = draw.give(&pool, |e| grant(e, lion, powers, lives));
        match given {
            Some(e) => {
                log::info!(
                    "the question-mark box at ({:.0},{:.0}) opens: {} — energy {:.0}, {} lives",
                    s.x,
                    s.y,
                    e.label(),
                    lion.energy(),
                    *lives
                );
                // What runs for a while says how long, so a scenario can
                // ask for the moment it stops.
                if let Some(secs) = e.duration() {
                    log::info!(
                        "the lion is under {} for {} steps ({:.1} s)",
                        e.label(),
                        powers.steps_left(e),
                        secs
                    );
                }
            }
            None => log::info!(
                "the question-mark box at ({:.0},{:.0}) opens on nothing it can give",
                s.x,
                s.y
            ),
        }
    }

    // Crowns. Their own record says a crown answers `K_GEN1` — the
    // meet signal, raised when his box meets the crown's picture — with
    // `A_TWIST`, 31 rows of 200 ms, and takes nothing: its `A_DEAD`
    // names no frame. So the touch plays its rows and marks the spot
    // (see `Crown` for why that is a checkpoint here) — and since those
    // rows lead nowhere else, the marked crown goes on turning.
    for c in crowns {
        // A crown he has reached is finished with: `A_TWIST` writes no
        // gate and no transition of its own, so it IS the state the
        // placement is in now — its rows cycle for as long as the level
        // runs — and the spot it marked is marked. Nothing puts it back
        // and nothing re-arms it.
        if c.turned {
            continue;
        }
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(crown_box) = object_picture_box(&level.manifest, &objects[c.src_index]) else {
            continue;
        };
        if !boxes_hit(crown_box, lion_box) {
            continue;
        }
        c.turned = true;
        *checkpoint = (c.x, c.y);
        // And the sound its placement authored: this level's `KORONA`
        // line writes `sample=18`, whose row is `korona.wav` — the file
        // is named for the thing, exactly as the placement is.
        if let Some(n) = objects[c.src_index].sound {
            sound.play_index(n);
        }
        // His state, at its own row clock: the authored rows are ticks
        // of the original's 100-unit clock, not milliseconds (see
        // `TIME_FEED_SCALE`), so one turn is a uniform cycle of exactly
        // the length those rows come to — and `Tempo::Cycle` LOOPS,
        // which is what the record says to do here: the state names no
        // way out of itself, so the crown keeps turning.
        let seconds = crown_twist_seconds(objects, c.src_index);
        let tl = object_state_timeline(&objects[c.src_index], "A_TWIST");
        if let (Some(tl), Some(Some(a))) = (tl.as_ref(), object_anims.get_mut(c.src_index)) {
            a.set_timeline(tl, Tempo::Cycle(seconds));
            a.restart();
        }
        log::info!(
            "the crown at ({:.0},{:.0}) turns: a lost life comes back there",
            c.x,
            c.y
        );
    }

    // The level's ending. An animal whose own death state is a hold is
    // never taken out (see `Creature::death_holds`: its `A_DEAD` waits
    // on a condition that never fires), so beating it is not a kill — it
    // is the last thing the level asks of him. What answers it is the
    // lion's own record, `A_ODLOT` (`seq=end`): the departure, the
    // animal taking him and going off with him. Its frames ARE the two
    // of them together, so the animal's own placement stops being drawn
    // here — one picture of one event.
    if let Some(c) = creatures.iter().find(|c| c.phase() == Phase::Dying && c.death_holds())
        && lion.start_departure(departure_ticks)
    {
        hidden.push(c.src_index);
        log::info!(
            "the lion has beaten the level's last {}: it takes him and flies away",
            kind_of(objects, c.src_index),
        );
    }

    // Two endings for a dead animal, and the level decides which: the
    // body came down and its dying rows are done, or the body is still
    // falling and the bottom edge of the map is what takes it. The
    // second is the bird's: it is beaten over a gap in its own perch,
    // and the player is meant to see it drop out of the picture rather
    // than have it blink out in mid-air (`Creature::dying_finished`,
    // `Creature::left_the_level`).
    let wh = world_size(level).1;
    for c in creatures.iter().filter(|c| c.left_the_level(wh)) {
        log::info!(
            "the {} is out of the level at ({:.0},{:.0}): the map's bottom edge took it",
            kind_of(objects, c.src_index),
            c.x,
            c.y
        );
    }
    for c in creatures.iter().filter(|c| c.dying_finished() && c.death_left_the_ground()) {
        log::info!(
            "the {} comes down at ({:.0},{:.0}): its own death record took it off its perch",
            kind_of(objects, c.src_index),
            c.x,
            c.y
        );
    }
    let gone: Vec<usize> = creatures
        .iter()
        .filter(|c| c.dying_finished() || c.left_the_level(wh))
        .map(|c| c.src_index)
        .collect();
    if !gone.is_empty() {
        creatures.retain(|c| !c.dying_finished() && !c.left_the_level(wh));
        hidden.extend(gone);
    }
}

/// The animals' bodies against the lion's. WHICH states are bodies is
/// authored, state by state (`solid_word`); what a meeting does is the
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
    for c in creatures.iter_mut() {
        if c.phase() == Phase::Dying {
            continue;
        }
        // `solid_word` answers whether the state IS a hard body:
        // `Some(true)` for SOLID (neither side gives way), `Some(false)`
        // for SEMI_SOLID (it gives way), `None` for a state that is not
        // a body at all.
        let Some(is_solid) = objects
            .get(c.src_index)
            .and_then(|o| o.anims.get(c.active_anim()))
            .and_then(|a| solid_word(a.solid.as_deref()))
        else {
            continue;
        };
        let body = c.body_box();
        if lion.y <= body.1 {
            continue;
        }
        let here = match body_of(lion) {
            Some(b) => b,
            None => break,
        };
        let (over_x, over_y) = (
            (here.2 - body.0).min(body.2 - here.0),
            (here.3 - body.1).min(body.3 - here.1),
        );
        if over_x <= 0.0 || over_y <= 0.0 || over_x >= over_y {
            continue;
        }
        let r = if lion.x < c.x { -1.0 } else { 1.0 } * body_push(is_solid, over_x);
        if r == 0.0 {
            continue;
        }
        lion.x += r;
        if is_solid && (lion.vx > 0.0 && r < 0.0 || lion.vx < 0.0 && r > 0.0) {
            lion.vx = 0.0;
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
pub(crate) fn boxes_hit(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.2 && a.2 > b.0 && a.1 < b.3 && a.3 > b.1
}

