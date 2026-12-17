//! The weapon poses a level's lion states write, and the ask those
//! poses put out at their throw row — the first full-tempo row of a
//! wind-up (see [`the_throws_rows`]), their own `smpauto` rows where
//! they write no wind-up. The model (`load_fire_family`
//! reads the family whole at load or not at all), the runtime pose
//! (`PoseRun`, one per pose), and the shot its rows asked
//! (`take_shot_ask`). `Lion` owns every field they touch; this module
//! is the weapon seen whole, in the one order its states run — the
//! named part beside its owner, as `lion/swim.rs` and `lion/ride.rs`
//! are (docs/architecture.md §Inside ll_game).
//!
//! THE ROLE, NOT THE NAME (`docs/engine-conventions.md`, §The weapon
//! is asked by the role its poses play): ENA.03's lion states author
//! no fight kit — nothing `load_fight` reads — but they DO author
//! weapon poses: `[A_FIRE_FWD]`, `[A_FIRE_UP]`, `[A_FIRE_DN]` raised
//! by the swim gait and its steers, and `[A_FIRE_WALK1]`/`[A_FIRE_WALK2]`
//! raised by the walk and the stand. Every one of them raises on the
//! tool key (`K_FIRE,K_F1`, with `K_UP`/`K_DOWN` picking between the
//! water poses when the tool key is held with them — words the records
//! write and, since 2026-12-14, play asks, see [`water_pose`]), every one names its state-header ask `sample=3` —
//! `harpun.wav` — at its first row (`smpauto` row `[0]`), and every
//! one ends by handing back to the state the body was running
//! (`AC_BREAK_NEXT` → the gait, the walk or the stand; the water
//! poses also chain to each other on the vertical keys). The engine
//! asks the ROLE — a state whose raise is the tool key, whose one
//! exit is the hand-back to its own raiser, and which ASKS the
//! moment of its own shot — the same census reading that runs the
//! belt by role (answer 5, confirmed 2026-12-06). The third clause
//! is a measured boundary, not a convenience: LONA.05's `[A_RZUT_S]`
//! is raised by its walk on the exact tool-key words and hands back
//! to it — but it asks no sound row, and the throw it winds up is
//! `[A_RZUT]`'s, which the K_ALT law already runs; a tool-key wind-up
//! that asks no shot is no weapon pose. What
//! the level does NOT author is the flying body's record: no `POCISK`
//! placement, no `launch` word. The flight's numbers are therefore
//! the engine's own, cited at the constants in `harpoon.rs` the way
//! the swim gait's are.
//!
//! THE BODY IS NOT THE POSE: no pose writes a body law of its own.
//! In the medium the three water poses carry the gait's own physics
//! pairs (`cap: (10,10)` on every pose, `G=0,0` on every row) and
//! the gait's step runs every tick a pose runs; on the ground the two
//! walk poses carry the walk class's pair (`G=0,50`, the same numbers
//! `[A_WALK]` itself writes) and the walk's step runs every tick a
//! pose runs. A pose is a PICTURE over a body the running state
//! already owns, plus the shot its first row asks — the
//! `Swimming::Entering` precedent, read from records that state it
//! themselves.

use std::collections::BTreeMap;

use super::{Action, Facing, Lion, StepInput};
use crate::rows::Tempo;
use image::RgbaImage;
use ll_format::manifest::{SpriteFrame, SpriteSheet, StateTimeline};

/// The tool-key words every one of these poses raises on, in the
/// order the condition strings write them (`"K_FIRE,K_F1"`).
const FIRE_KEYS: [&str; 2] = ["K_FIRE", "K_F1"];

/// The weapon family a level's lion states author, read by the shape
/// of each pose or not at all — the `load_swim_medium` convention
/// applied to the poses. What makes a pose: the state that raises it
/// names the tool-key condition, and the pose's one exit hands
/// `AC_BREAK_NEXT` back to that same raiser (water poses add only
/// the vertical-key lines that chain pose to pose, and their own
/// self-line). ENA.03 writes both halves — three water poses
/// anchored on the gait the medium read, and a walk pair anchored on
/// the walk and the stand his states form. A level whose lion writes
/// none of this (measured over the staged bundles, 2026-12-12:
/// ZARIA.01/02 and RAN.01 name no tool-key state at all) is asked
/// nothing, and its fight stays `load_fight`'s, which is what the
/// records there do write.
#[derive(Clone, Debug)]
pub struct FireFamily {
    /// `[A_FIRE_FWD]` — the pose the tool key asks on its own; the
    /// shot goes the way he faces. With a vertical steerer held beside
    /// the tool key the pose asked is the vertical pair instead
    /// (`water_pose`). `None` when
    /// this level authored no water half; the runtime never reaches
    /// those poses then, because the gait is not running.
    pub fwd: Option<StateTimeline>,
    /// `[A_FIRE_UP]` / `[A_FIRE_DN]` — the poses the records pick over
    /// the tool key on the vertical keys (`(that, 1, "K_FIRE,K_UP,K_F1")`
    /// and its `K_DOWN` twin, written on every water pose's transition
    /// list), which is how the shot goes the tilt's line — the pose art
    /// points its tool at 45° and the FLIGHT runs that same line, the
    /// owner's ask of 2026-12-16 back to the picture's angle after one
    /// sitting at 25° (`harpoon::TILT_ACROSS`; see [`ShotAxis`]). READ at
    /// the load and ASKED in play since 2026-12-14, at the key pair
    /// the records spell — the law, the one of 2026-12-13 it reverses
    /// and the records both cite are at
    /// [`water_pose`]. Their art, sound and muzzle are measured, so a
    /// bundle that states them answers every pin here.
    pub up: Option<StateTimeline>,
    pub dn: Option<StateTimeline>,
    /// The walk pair — the poses the walk and the stand raise, each
    /// handing back to its own raiser. Told apart by which raiser is
    /// the load's resolved walk state; either half may be absent.
    pub walk: Option<StateTimeline>,
    pub stand: Option<StateTimeline>,
    /// Each pose's rows at their own art clock, in fixed-step ticks —
    /// the pose and its picture end together, like every pure-art
    /// state here (`rows::row_clock_*`). Indexed by [`Pose`]'s
    /// discriminant; `0` for a pose this level did not write, and a
    /// pose with no rows is never started (see `step_firing`).
    pub cycle_ticks: [i64; 5],
    /// THE SLOT THE RECORDS ASK EACH POSE WITH, read out of the very
    /// lines that made it a pose: the `K_F<n>` word among the words of
    /// its self-line and every raiser's line (`FIRE_KEYS` is that
    /// sentence, and the frame numbers are the belt's own — the frames
    /// `ItemKind::tools_frame` counts from zero, the same reading that
    /// gives ZARIA.01's stick its `K_F3`). ENA spells `K_F1` on all of
    /// its pose rows (measured 2026-12-14), so its harpoon is the first
    /// slot's gesture and nothing else. `None` where the lines name no
    /// frame or disagree — a cited absence, never a guess. THE OWNER'S
    /// WORD OF 2026-12-14 MAKES THE SENTENCE AN ASK, NOT A DECORATION:
    /// *"when is selected harpoon x should invoke shot, if is selected
    /// reins x on seahorse should start animation"*. The ground tools
    /// already answered that rule — a wind-up is keyed to the held kind
    /// (`world::wind_ups`) and a blow to it (`combat` asks
    /// `Inventory::selected`) — and `Lion::step_firing` is where the
    /// poses now answer it too.
    pub slots: [Option<usize>; 5],
    /// The rows of a pose cycle that ASK, and what they ask: the
    /// poses' own state-header word (`sample=3` on all five of
    /// ENA's, the level's `sounds` index for `harpun.wav`) and the
    /// `smpauto` rows beside it. The shot and its sound are asked at
    /// the same row: the record says the throw and its sound are one
    /// moment. The ask is part of the role (the module header), so
    /// every pose of a read family names one; the `Option` stands
    /// because the ask is a state-header word, not an engine promise.
    pub sound_sample: Option<u32>,
    /// Per-pose shot ticks indexed by `Pose as usize`. A pose whose
    /// records hold its leading rows slower than its cycle rows winds
    /// its tool up, and its moment is the FIRST FULL-TEMPO ROW —
    /// where the pose's own picture reaches its tool out along the
    /// shot's line (see [`the_throws_row`], the owner's ask of
    /// 2026-12-17 that the bolt must not outrun the picture's shot);
    /// a pose that writes no such wind-up asks at its own `smpauto`
    /// rows, its record unchanged. The sound is asked at the same
    /// ticks as the shot — the record's one-moment law, whichever row
    /// the moment stands at.
    pub shot_ticks: [Vec<i64>; 5],
    /// THE MUZZLE IS THE PICTURE'S OWN TOOL POINT — where the tool the pose
    /// holds actually ends, read at the load out of the ink of the baked
    /// frame its THROW row draws (`Muzzle`, `the_tools_tip_point`): the
    /// outermost of that frame's drawn harpoon-tip ink along the line the
    /// shot flies — the harpoon is drawn with a tip of its own bright red,
    /// and its extreme along the shot's line is the tool's point. A frame
    /// that draws no tip ink is read by the outermost inked column, on the
    /// middle line of its last columns' ink (`the_tools_point`); the frame
    /// is the same rectangle `present::actor_sprite` paints and
    /// `present::art_anchor` stands on the body, so what is read is what
    /// is drawn. Measured at the frames these records throw at, 2026-12-17:
    /// 54 px along / 26.5 up for `[A_FIRE_FWD]` row 3, 26 along / 84 up for
    /// `[A_FIRE_UP]` row 7, 24 along / 1 up for `[A_FIRE_DN]` row 6 — and
    /// 18 along / 43 up for the walked pair at its record row 0. CITED at
    /// `the_throws_moments`, the row-0 readings of 2026-12-14 — 41 along /
    /// 10.5 up for `[A_FIRE_FWD]`, 43/10.5 and 42/10.5 for the water twins,
    /// 22/37.5 for the pair — are the wind-up frames' tool points, the
    /// picture before the throw, and what the owner's 2026-12-17 word moved
    /// the moment (and with it the point) off. CITED, NOT DROPPED, TWICE OVER: the law
    /// of 2026-12-13 that this refines — the owner asked which law the
    /// harpoon follows and answered "Leave the picture, not the body", and
    /// the launch had stood at `BODY_HALF` and `BODY_TOP / 2`, the body's
    /// own numbers, which is what made a bolt appear out of the lion's
    /// middle rather than out of the harpoon his pose is holding. That law
    /// keeps its answer and its reading of the frame's `source_anchor`
    /// wherever the ink gives no tool to read
    /// ([`MuzzleRead::PicturesBox`]: a test fixture's sheet, a frame with no
    /// ink) — and its numbers stay on the record books here: that reading
    /// asked 46.5 along and 18 up for `[A_FIRE_FWD]` row 0, which is 5.5 px
    /// past the drawn point and 7.5 px above it, and asking 18 was what the
    /// owner's next word named: *"The harpoon projectile appears too high,
    /// it should shoot out of the harpoon tip"*. Those same measurements
    /// are now the shot's LINE too: `[A_FIRE_UP]`'s tool point stands 43
    /// along and 42 above the foot line, `[A_FIRE_DN]`'s 43 and 42 below,
    /// and the bolt has flown that line since the owner's word of
    /// 2026-12-15 ("the projectile … should follow the direction the
    /// lion's animation is pointing") — the picture's own 45°, after one
    /// sitting on 2026-12-16 that lowered the angle to 25° and asked it
    /// back (cited at
    /// `harpoon::TILT_ACROSS`); the law this closes, and why the kit's
    /// axis-aligned bars still draw, is on [`ShotAxis`]. The
    /// forward pose's row-0 picture is the same weapon levelled, so its
    /// line stays the facing's.
    /// Indexed by [`Pose`]'s discriminant; `None` only for a pose whose
    /// art this bundle does not carry — no level of this repository does
    /// that (`every_lion_state_names_a_sheet_the_cook_actually_writes`),
    /// and the launch keeps the body's numbers and says so at debug if
    /// it ever happens.
    pub muzzles: [Option<Muzzle>; 5],
}

impl FireFamily {
    /// THE POSE IS ASKED BY THE SLOT IN HAND: the tool key works a pose
    /// only when the belt frame that pose's own records name is the frame
    /// the lion holds. This is the records' sentence read as what it
    /// says — `K_FIRE,K_F1` names the key AND the slot — and it is the
    /// owner's word of 2026-12-14 on what the key does with the second
    /// slot in hand. A pose whose lines name no frame is asked by the key
    /// alone, and that is a cited absence, not a default: no level of
    /// this tree writes one.
    pub(super) fn asks_with_the_slot_in_hand(&self, pose: Pose, held: Option<usize>) -> bool {
        self.slots[pose as usize].is_none_or(|frame| held == Some(frame))
    }
}

/// Where one pose's bolt leaves its lion: the POINT its own picture puts
/// it — `across` along the facing from the body's centre, and `up` above
/// the foot line the anchor stands the picture on. The launch of
/// `harpoon.rs` starts the body there for every direction the pose names:
/// the picture says where the tool is, the pose's name says which way the
/// shot goes.
///
/// THE MUZZLE IS THE TOOL'S OWN POINT (2026-12-14, the owner's ENA.03
/// list, item 3: *"The harpoon projectile appears too high, it should
/// shoot out of the harpoon tip"*). Read out of the baked ink of the frame
/// the pose asks its shot at, the way `wall_art`, `plant_art` and
/// `layer_art` read theirs: the outermost inked column of that frame is
/// the tool's point, and its line is the middle of the ink in the last
/// columns — a face stands on a pixel's OUTER boundary, never inside the
/// ink it stands for. Measured at this bundle's five ask-row frames the
/// day it landed: `[A_FIRE_FWD]` 41 px along and 10.5 px up,
/// `[A_FIRE_UP]` 43, `[A_FIRE_DN]` 42, and 22 along / 37.5 up for the
/// walked pair — while the box reading below asked 46.5 along and 18 up
/// for the first of them: 5.5 px past the drawn point and 7.5 px above it,
/// which is the "too high" he saw.
///
/// CITED, NOT DROPPED: [`MuzzleRead::PicturesBox`] keeps the reading of
/// 2026-12-13 — half the ink box's width along, and the line between the
/// frame's `anchor` (which this bake normalizes to the art's foot line)
/// and its `source_anchor` ("the point the level's object placements were
/// authored against", `ll_format::manifest::SpriteFrame`), which the owner
/// chose then with *"Leave the picture, not the body"*. That law stands
/// for what it was asked about — the bolt leaves the picture, never the
/// body's middle — and the ink reading refines where in the picture its
/// tool actually is. A frame whose source named no anchor (`source_anchor.top`
/// 0, the bake's own marker) asks nothing of the line and the launch keeps
/// the body's middle, as before.
#[derive(Clone, Copy, Debug)]
pub struct Muzzle {
    pub across: f32,
    pub up: Option<f32>,
    /// Which of the two readings a bundle gave — named because the load
    /// line tells a reader which one this level's art answered with.
    pub read: MuzzleRead,
}

/// How a pose's muzzle was read; see [`Muzzle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MuzzleRead {
    /// The tool's drawn tip: the extreme, along the shot's line, of the tip
    /// ink the throw-row frame draws — the law of 2026-12-17 that a bolt
    /// starts where the held tool's own tip stands at the moment of the
    /// throw (docs/JOURNAL.md).
    ToolsTip,
    /// The tool's outer ink, out of the ink of the frame the pose throws at.
    ToolsPoint,
    /// The frame's box and its source anchor: the law of 2026-12-13, what
    /// a picture this engine cannot read still answers — a test fixture
    /// carries no PNG, and a sheet this bundle does not carry is `None`.
    PicturesBox,
}

/// Which pose. Named by what the records raise it on and to whom
/// they hand it back; the discriminant indexes
/// [`FireFamily::cycle_ticks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pose {
    Fwd = 0,
    Up = 1,
    Dn = 2,
    Walk = 3,
    Stand = 4,
}

impl Pose {
    fn is_water(self) -> bool {
        matches!(self, Pose::Fwd | Pose::Up | Pose::Dn)
    }
}

/// The running pose: which one, the rows of its cycle left, and the
/// ticks counted since its cycle began — the ask rows are read
/// against that count, and the `x` self-line restarts it. Counted in
/// the caller's ticks exactly as every other authored one-shot here
/// is (the feed-scale law).
#[derive(Clone, Copy, Debug)]
pub(super) struct PoseRun {
    which: Pose,
    left: i64,
    up: i64,
}

impl PoseRun {
    fn new(which: Pose, left: i64) -> Self {
        Self { which, left, up: 0 }
    }

    /// The pose the gait or the ground state is under IS a state to
    /// everything outside the lion (the `Swimming::action` law:
    /// `present::lion_playback` feeds the rows, `Lion::running_sheet`
    /// the art word).
    pub(super) fn action(self) -> Action {
        match self.which {
            Pose::Fwd => Action::FireFwd,
            Pose::Up => Action::FireUp,
            Pose::Dn => Action::FireDown,
            Pose::Walk => Action::FireWalk,
            Pose::Stand => Action::FireStand,
        }
    }
}

/// The direction the pose's shot goes — and since the owner's word of
/// 2026-12-15, it is the line the pose's PICTURE points, not a right
/// angle to it ("when firing the harpoon upward or downward, the
/// projectile … should follow the direction the lion's animation is
/// pointing"). The water pair's art holds the tool up-forward and
/// down-forward at the body's own tilt — measured at the ask-row
/// frames: `[A_FIRE_UP]`'s tool point stands 43 px along and 42 px
/// above the foot line, `[A_FIRE_DN]`'s 43 and 42 below the level —
/// one line at 45° either way, and the bolt flies that line — the
/// picture's own angle, the owner having asked his one-sitting 25° of
/// 2026-12-16 back to it (see `harpoon::TILT_ACROSS`).
/// CITED, NOT
/// DROPPED: the law of 2026-12-13 that this closes ("THE FLIGHT STAYS
/// ORTHOGONAL because the kit's art says so: `pocisk_harpun` carries
/// one horizontal bar and one vertical bar, and nothing in this
/// renderer turns a sprite") — its observation stands, the kit draws
/// axis-aligned bars, and the drawn bar is still the vertical one for
/// a tilted shot; what the owner refused is the TRAJECTORY at right
/// angles to the picture, which is playability's, not the kit's. It
/// also contradicts nothing earlier: his own word of 2026-12-14 that
/// installed the tilt pose already said "and projectile should follow
/// direction of tilt" — that reading stopped at the pose and never
/// reached the body; this one finishes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotAxis {
    /// Along the facing, from the leading edge of the pose's picture.
    Across(Facing),
    /// The `[A_FIRE_UP]` line: forward-and-up along the facing, at the
    /// 45° the pose art and the bullet kit are drawn at (the owner's
    /// 25° of one 2026-12-16 sitting, cited at `harpoon::TILT_ACROSS`,
    /// was asked back the same day).
    Up(Facing),
    /// The `[A_FIRE_DN]` line: forward-and-down along the facing, at
    /// the same angle below.
    Down(Facing),
}

/// One pose cycle's ask: the direction of the body it throws, the
/// sound its rows named, and where its own picture puts that body
/// (`FireFamily::muzzles`).
#[derive(Clone, Copy, Debug)]
pub struct ShotAsk {
    pub axis: ShotAxis,
    pub sound_sample: Option<u32>,
    pub muzzle: Option<Muzzle>,
}

/// The condition words of a transition, exactly as written.
fn condition_words(condition: &str) -> Vec<&str> {
    condition.split(',').map(str::trim).collect()
}

/// Does this state's own record name the tool key anywhere — the sentence
/// that makes one of its transitions a weapon ask (`FIRE_KEYS`). The
/// level's load decodes the pictures of the states this answers
/// (`assets::read_weapon_pictures`), so the words that choose what is
/// measured are the words that choose what is opened: one census, read in
/// two places.
pub(crate) fn ever_writes_the_tool_key(state: &StateTimeline) -> bool {
    state
        .transitions
        .iter()
        .any(|(_, _, condition)| condition_words(condition).iter().any(|word| FIRE_KEYS.contains(word)))
}

/// The states a level's WEAPON art is read from: every state that writes
/// the tool key itself — a water pose's self-line, and every raiser's line
/// — AND every state some record raises on it. The second half is not
/// decoration: ENA's walked pair writes only its hand-back in its own
/// record (`("A_WALK", "AC_BREAK_NEXT")`), and the tool-key sentence that
/// makes it a pose is written on its raiser, so a reader that asked only
/// the first half would have no picture to measure it against.
pub(crate) fn states_the_tool_key_reaches(anims: &[StateTimeline]) -> Vec<&StateTimeline> {
    let raised: Vec<&str> = anims
        .iter()
        .filter(|state| ever_writes_the_tool_key(state))
        .flat_map(|state| state.transitions.iter())
        .filter(|(_, _, condition)| condition_words(condition).iter().any(|word| FIRE_KEYS.contains(word)))
        .map(|(to, _, _)| to.as_str())
        .collect();
    anims.iter().filter(|state| ever_writes_the_tool_key(state) || raised.contains(&state.state.as_str())).collect()
}

/// Does this state name `other` under exactly the tool-key words?
/// The pose's raiser says yes, and a water pose's self-line is the
/// same sentence about itself.
fn raises_on_tool_key(state: &StateTimeline, other: &str) -> bool {
    state.transitions.iter().any(|(to, _, condition)| to == other && condition_words(condition) == FIRE_KEYS)
}

/// A pose's one exit: `AC_BREAK_NEXT` to a named state, and every
/// other line the state writes is a tool-key line or the reaction
/// ask — a pose chains to the vertical keys of its own family and
/// raises `AC_ENEMY_ATC` like every state of its medium does (C1's
/// law for ENA's family), but its body's end is the single
/// hand-back.
fn hands_back(state: &StateTimeline) -> Option<&str> {
    let breaks: Vec<&str> = state
        .transitions
        .iter()
        .filter(|(_, _, condition)| condition == "AC_BREAK_NEXT")
        .map(|(to, _, _)| to.as_str())
        .collect();
    let only_family_lines = state.transitions.iter().all(|(_, _, condition)| {
        condition == "AC_BREAK_NEXT"
            || condition == "AC_ENEMY_ATC"
            || condition_words(condition).iter().any(|word| FIRE_KEYS.contains(word))
    });
    (breaks.len() == 1 && only_family_lines).then(|| breaks[0])
}

/// Read the family out of the lion's states, by the words they write.
/// `gait` is the medium's swim state and `walk` the load's resolved
/// walk state — either `None` simply means that half has no anchor
/// and is not read. Whole halves or nothing: three mutually-chained
/// water poses whose hand-backs all name the gait for the water
/// half; an ask-and-raise-and-hand-back pair for the ground half —
/// a tool-key wind-up that asks no shot (`A_RZUT_S`, the module
/// header) is in neither.
/// `sheets` is the bundle's baked art table: it is what the poses'
/// muzzles are measured off (`FireFamily::muzzles`), and a family
/// whose poses name sheets this table has no entry for is still read —
/// its muzzles are `None` and the launch says so. `pictures` is that
/// art decoded once by the level's load
/// (`LevelAssets::weapon_pictures`), which is where the tool's own point
/// is read from; a caller with no decoded art — every test fixture of
/// this repository — still gets the frame's box and its anchor, the
/// reading of 2026-12-13, and the pin at
/// `lion::tests::the_bolt_leaves_the_picture_the_pose_draws` walks both.
pub(crate) fn load_fire_family(
    anims: &[StateTimeline],
    gait: Option<&StateTimeline>,
    walk: Option<&StateTimeline>,
    sheets: &[SpriteSheet],
    pictures: &BTreeMap<String, RgbaImage>,
) -> Option<FireFamily> {
    // The water poses: each self-loops on the tool key — ENA spells
    // FWD's self-line with the two words alone and UP/DN's with
    // their vertical key added — and hands `AC_BREAK_NEXT` to the
    // gait. The twins are told apart by the self-line's own words:
    // UP's names `K_UP`, DN's names `K_DOWN`, FWD's is exactly the
    // two tool-key words. A trio, or this half asks nothing.
    fn self_line(state: &StateTimeline) -> Option<Vec<&str>> {
        state
            .transitions
            .iter()
            .find(|(to, _, _)| to == &state.state)
            .map(|(_, _, condition)| condition_words(condition))
    }
    let water: Vec<&StateTimeline> = anims
        .iter()
        .filter(|state| {
            hands_back(state) == gait.map(|gait| gait.state.as_str())
                && self_line(state).is_some_and(|words| FIRE_KEYS.iter().all(|k| words.contains(k)))
                && state.sound.is_some() // the ask of the shot is part of the role (module header)
        })
        .collect();
    let (fwd, up, dn) = if water.len() == 3 {
        let named = |key: &str| water.iter().find(|state| self_line(state).is_some_and(|words| words.contains(&key)));
        let plain = || {
            water.iter().find(|state| self_line(state).is_some_and(|words| words.iter().all(|w| FIRE_KEYS.contains(w))))
        };
        match (named("K_UP"), named("K_DOWN"), plain()) {
            (Some(up), Some(dn), Some(fwd)) => (Some((*fwd).clone()), Some((*up).clone()), Some((*dn).clone())),
            _ => (None, None, None),
        }
    } else {
        (None, None, None)
    };
    // The ground pair: a state another of the lion's states raises on
    // the tool key, whose single hand-back names that raiser back —
    // mutual sentences, the records' own way of pairing a pose to a
    // body state. ENA spells two: `[A_WALK]→[A_FIRE_WALK1]→[A_WALK]`
    // and `[A_IDLE]→[A_FIRE_WALK2]→[A_IDLE]`. The pair whose raiser
    // is the load's walk state is the walk pose; the other raiser is
    // this level's stand, and its name is asked nowhere else.
    let pairs: Vec<(&StateTimeline, &str)> = anims
        .iter()
        .filter(|pose| !raises_on_tool_key(pose, &pose.state))
        .filter_map(|pose| {
            pose.sound.is_some().then_some(())?; // the ask of the shot is part of the role: LONA's `[A_RZUT_S]` raises and hands back and asks nothing, and its throw is `A_RZUT`'s law already
            let raiser_name = hands_back(pose)?;
            let raiser = anims.iter().find(|state| state.state == raiser_name)?;
            raises_on_tool_key(raiser, &pose.state).then_some((pose, raiser_name))
        })
        .collect();
    let walk_pose =
        walk.and_then(|w| pairs.iter().find(|(_, raiser)| *raiser == w.state)).map(|(pose, _)| (*pose).clone());
    let stand_pose =
        pairs.iter().find(|(_, raiser)| walk.is_none_or(|w| *raiser != w.state)).map(|(pose, _)| (*pose).clone());
    if fwd.is_none() && walk_pose.is_none() && stand_pose.is_none() {
        return None;
    }
    // The family's five poses, in the one order `Pose` counts and the
    // family's tables are indexed by — every number the family carries
    // is read in that order.
    let poses: [&Option<StateTimeline>; 5] = [&fwd, &up, &dn, &walk_pose, &stand_pose];
    // The ask word, from the states themselves — every pose of this
    // family writes the same one; a family that names none throws in
    // silence.
    let (sound_sample, shot_rows) = poses
        .into_iter()
        .flatten()
        .find_map(|state| state.sound.clone())
        .map(|(sample, rows)| (Some(sample), rows))
        .unwrap_or((None, Vec::new()));
    let throw_rows = the_throws_rows(poses, &shot_rows);
    let shot_ticks = the_throws_moments(poses, &throw_rows);
    let cycle_ticks = the_poses_clocks(poses);
    // The muzzle stands at the frame each pose throws from — the same
    // row the step asks its shot at (`the_throws_rows`).
    let muzzles = the_pictures_muzzles(poses, &throw_rows, sheets, pictures);
    let slots = the_poses_slots(poses, anims);
    let (walk, stand) = (walk_pose.clone(), stand_pose);
    Some(FireFamily { fwd, up, dn, walk, stand, cycle_ticks, slots, sound_sample, shot_ticks, muzzles })
}

/// THE SLOT EACH POSE IS ASKED WITH, read out of the very lines that
/// made it a pose: every transition that names the pose — its own
/// self-line and every raiser's line — and the `K_F<n>` word among
/// their words. ENA is consistent to the letter: `K_F1` on all of them,
/// so the harpoon is the first belt frame's gesture and nothing else is.
/// `None` when no line names a frame, or when the lines name more than
/// one — a pose whose records are not one slot's is not this engine's to
/// guess.
fn the_poses_slots(poses: [&Option<StateTimeline>; 5], anims: &[StateTimeline]) -> [Option<usize>; 5] {
    let one_slot = |pose: &StateTimeline| -> Option<usize> {
        let frames: Vec<usize> = anims
            .iter()
            .flat_map(|state| state.transitions.iter())
            .filter(|(to, _, _)| to == &pose.state)
            .flat_map(|(_, _, condition)| condition_words(condition))
            .filter_map(|word| word.strip_prefix("K_F"))
            .filter_map(|digits| digits.parse::<usize>().ok())
            .filter_map(|number| number.checked_sub(1))
            .collect();
        let first = *frames.first()?;
        frames.iter().all(|frame| *frame == first).then_some(first)
    };
    poses.map(|pose| pose.as_ref().and_then(one_slot))
}

/// THE ROW EACH POSE ASKS ITS SHOT AT. A pose whose records hold their leading
/// rows at a longer tempo than their cycle rows is winding the tool up, and its
/// shot's moment is that wind-up's END — the first full-tempo row, the row the
/// pose's own picture reaches its tool out along the shot's line (measured at
/// the shipped bundle 2026-12-17: `[A_FIRE_FWD]` row 3 carries the weapon to
/// its farthest reach along the facing, `[A_FIRE_UP]` row 7 thrusts its tip
/// up-forward with its head 84 px off the line, `[A_FIRE_DN]` row 6 throws it
/// down-forward at the 45° its whole picture stands at). CITED, NOT KEPT: the
/// records' own `smpauto` rows put the
/// moment at row 0 — the first row of the wind-up, the picture BEFORE the
/// throw — and the bolt stood asked there; the fault seen at that window was
/// a bolt appearing before the picture threw (docs/JOURNAL.md), and the
/// standing invariant puts what the controls
/// do over a literal reading — the record is cited here and at
/// docs/engine-conventions.md, never quietly dropped. A pose that writes no
/// wind-up keeps its records' ask rows unchanged: ENA's walked pair holds every
/// row at one tempo and its row 0 already stands the lion at the shooting
/// position. The sound is asked at the shot's own ticks: the records' law that
/// the throw and its sound are one moment, at whichever row the moment stands.
fn the_throws_rows(poses: [&Option<StateTimeline>; 5], asked_rows: &[usize]) -> [Vec<usize>; 5] {
    poses.map(|pose| {
        let Some(pose) = pose.as_ref() else {
            return Vec::new();
        };
        if let Some(row) = the_throws_row(&pose.timeline) {
            return vec![row];
        }
        pose.sound.as_ref().map_or_else(|| asked_rows.to_vec(), |(_, rows)| rows.clone())
    })
}

/// THE WIND-UP'S SHAPE: leading rows all held at one tempo strictly longer than
/// every row after them. Answers the first full-tempo row — where the wind-up
/// ends and the throw cycle begins — and `None` for a row list that does not
/// write that sentence (one held tempo throughout, or nothing after the lead).
fn the_throws_row(timeline: &[(usize, u32)]) -> Option<usize> {
    let held = timeline.first()?.1;
    let lead = timeline.iter().take_while(|(_, hold)| *hold == held).count();
    let cycle = *timeline.get(lead..)?.iter().map(|(_, hold)| hold).min()?;
    (cycle < held).then_some(lead)
}

/// Per-pose ask ticks at each pose's own art clock: the tick its ask rows
/// BEGIN at, the start of a row being the sum of the rows before it
/// (`rows::row_start_clock_ticks` — the clock the picture plays at, so the ask
/// lands on the row it describes).
fn the_throws_moments(poses: [&Option<StateTimeline>; 5], rows_by_pose: &[Vec<usize>; 5]) -> [Vec<i64>; 5] {
    std::array::from_fn(|at| {
        let Some(pose) = poses[at].as_ref() else {
            return Vec::new();
        };
        rows_by_pose[at].iter().map(|row| crate::rows::row_start_clock_ticks(pose, *row)).collect()
    })
}

/// Each pose's cycle in the engine's clock, from its own rows; `0` for
/// a pose this level wrote no rows for, which asks nothing.
fn the_poses_clocks(poses: [&Option<StateTimeline>; 5]) -> [i64; 5] {
    poses.map(|pose| pose.as_ref().map_or(0, crate::rows::row_clock_ticks))
}

/// The muzzle of each pose in the family, measured at this load off the
/// baked frame its throw row draws — see [`FireFamily::muzzles`] for the
/// law and the numbers it reads at ENA. `pictures` is that art decoded
/// once by the level's load (`assets::LevelAssets::weapon_pictures`), the
/// same way `wall_art` and `plant_art` are handed theirs. `None` only for
/// a pose whose art this bundle does not carry, which no level of this
/// repository does; the launch keeps the body's numbers and says so.
fn the_pictures_muzzles(
    poses: [&Option<StateTimeline>; 5],
    throw_rows: &[Vec<usize>; 5],
    sheets: &[SpriteSheet],
    pictures: &BTreeMap<String, RgbaImage>,
) -> [Option<Muzzle>; 5] {
    let which: [Pose; 5] = [Pose::Fwd, Pose::Up, Pose::Dn, Pose::Walk, Pose::Stand];
    std::array::from_fn(|at| {
        let pose = poses[at].as_ref()?;
        let row = throw_rows[at].first().copied().unwrap_or(0);
        the_pictures_muzzle(pose, row, which[at], sheets, pictures).or_else(|| {
            log::debug!(
                "the {} pose's throw-row art is not in this bundle: its bolt leaves at the body's own numbers",
                pose.state
            );
            None
        })
    })
}

/// What the pose's OWN picture says about the body it throws: the point
/// its tool reaches, along the facing and above the foot line the anchor
/// stands the picture on. The row's sheet is the state's own unless an
/// authored `s <stem>` line names other art for that row
/// (`StateTimeline::art`), and the frame index counts that sheet's frames
/// — the same reading the draw follows. Where the frame draws the tool's
/// own tip ink, that tip along the shot's line answers
/// ([`the_tools_tip_point`]); where it draws a tool but no tip ink, the
/// frame's outermost ink does ([`the_tools_point`]); where no ink can be
/// read at all, the frame's box and its source anchor do, as the law of
/// 2026-12-13 states it ([`MuzzleRead::PicturesBox`]).
fn the_pictures_muzzle(
    pose: &StateTimeline,
    row: usize,
    which: Pose,
    sheets: &[SpriteSheet],
    pictures: &BTreeMap<String, RgbaImage>,
) -> Option<Muzzle> {
    let frame = pose.timeline.get(row).map(|(frame, _)| *frame)?;
    let sheet_name = pose.art.iter().find(|(at, _)| *at == row).map_or(pose.sheet.as_str(), |(_, name)| name.as_str());
    let sheet = sheets.iter().find(|sheet| sheet.name == sheet_name)?;
    let cell = sheet.frames.get(frame)?;
    if let Some(picture) = pictures.get(sheet_name) {
        if let Some((across, up)) = the_tools_tip_point(cell, picture, which) {
            return Some(Muzzle { across, up: Some(up), read: MuzzleRead::ToolsTip });
        }
        if let Some((across, up)) = the_tools_point(cell, picture) {
            return Some(Muzzle { across, up: Some(up), read: MuzzleRead::ToolsPoint });
        }
        log::debug!("the {} pose's throw-row frame draws no ink to read a tool in: its box answers", pose.state);
    }
    let (width, height) = cell.ink.map_or((cell.width, cell.height), |ink| (ink.width, ink.height));
    Some(match which {
        // The bake's marker for "the source named no anchor" is (0,0);
        // such a frame asks nothing of the line and the launch keeps the
        // body's own middle, as it did before this was read.
        Pose::Fwd | Pose::Walk | Pose::Stand => Muzzle {
            across: width as f32 / 2.0,
            up: (cell.source_anchor.top > 0).then(|| (cell.anchor.top - cell.source_anchor.top) as f32),
            read: MuzzleRead::PicturesBox,
        },
        // The picture's own top edge, above the foot line, is as far as
        // the box says a shot going up leaves from.
        Pose::Up => Muzzle { across: 0.0, up: Some(height as f32), read: MuzzleRead::PicturesBox },
        // The picture's lowest row IS the foot line: an anchor stands the
        // art there, so a downward bolt starts at his feet and not at his
        // middle — which is what the owner's word asks for, and it is the
        // anchor's own number, not an authored one.
        Pose::Dn => Muzzle { across: 0.0, up: Some(0.0), read: MuzzleRead::PicturesBox },
    })
}

/// A pixel belongs to the drawn picture at this opacity — the same ink
/// threshold `wall_art`, `plant_art`, `rope_art` and `layer_art` read
/// their art at, so the point a bolt leaves from and the edge that stops
/// a body are read out of one picture, by one rule.
const INK: u8 = 40;

/// THE DRAWN TIP'S OWN INK. The harpoon is drawn with a tip of bright red —
/// red at or above 120, green and blue at or below 45, and red at least 100
/// clear of green — a colour no other drawn thing of its art carries
/// (measured at this bundle 2026-12-17: the shaft's and grip's dark reds sit
/// under 120 red, the mane's and tail's oranges at greens of 50 and above).
/// So the tool's point can be read out of the picture whichever way the throw
/// points it — while the outermost ink of a frame can stand at the arm while
/// the tool aims up, which is why this tier answers before [`the_tools_point`].
fn the_tool_tip_ink(picture: &RgbaImage, column: u32, row: u32) -> bool {
    let ink = picture.get_pixel(column, row).0;
    ink[3] >= INK && ink[0] >= 120 && ink[1] <= 45 && ink[2] <= 45 && i16::from(ink[0]) - i16::from(ink[1]) >= 100
}

/// THE TOOL'S TIP IN THE PICTURE, ALONG THE LINE THE SHOT FLIES (the owner,
/// 2026-12-17: the projectile's start "should be sync with harpoon position
/// before shoot"). Of the tip ink the frame draws, the pixel furthest along
/// the shot's own line — level along the facing, or at the 45° up-forward and
/// down-forward lines the water pair's art holds its tool (`ShotAxis`) — and
/// its OUTER boundary: past the last tip-inked column, on that column's
/// tip-ink band's middle edge for a levelled shot (a drawn point is blunt)
/// and on its top edge for an up throw, bottom edge for a down one. `None`
/// where the frame draws no tip ink, and the outer ink answers instead, as
/// [`the_pictures_muzzle`] says. `pub(super)` so the pin in `lion::tests`
/// can ask the tier directly at a frame that draws no tip ink.
pub(super) fn the_tools_tip_point(cell: &SpriteFrame, picture: &RgbaImage, which: Pose) -> Option<(f32, f32)> {
    // The line each pose's picture points its tool along, unnormalised —
    // an argmax of the dot does not ask the scale.
    let (levelled, lifted) = match which {
        Pose::Fwd | Pose::Walk | Pose::Stand => (1.0_f32, 0.0_f32),
        Pose::Up => (1.0, 1.0),
        Pose::Dn => (1.0, -1.0),
    };
    if i64::from(cell.left) + i64::from(cell.width) > i64::from(picture.width())
        || i64::from(cell.top) + i64::from(cell.height) > i64::from(picture.height())
    {
        return None;
    }
    let reach = |column: u32, row: u32| {
        levelled * (i64::from(column) - i64::from(cell.left)) as f32
            + lifted * (i64::from(cell.anchor.top) - i64::from(row)) as f32
    };
    let mut extreme: Option<(f32, u32)> = None;
    for column in cell.left..cell.left + cell.width {
        let best_in_column = (cell.top..cell.top + cell.height)
            .filter(|row| the_tool_tip_ink(picture, column, *row))
            .map(|row| reach(column, row))
            .fold(f32::NEG_INFINITY, f32::max);
        if best_in_column.is_finite() && extreme.is_none_or(|(best, _)| best_in_column > best) {
            extreme = Some((best_in_column, column));
        }
    }
    let (_, edge) = extreme?;
    let band: Vec<u32> =
        (cell.top..cell.top + cell.height).filter(|row| the_tool_tip_ink(picture, edge, *row)).collect();
    let (top, lowest) = (*band.iter().min()?, *band.iter().max()?);
    // Both numbers are boundaries, not pixel indexes: the tip stands past the
    // last inked column, and its line is the edge of the tip's own band that
    // faces where the shot goes.
    let across = (i64::from(edge) + 1 - i64::from(cell.left) - i64::from(cell.anchor.left)) as f32;
    let up = match which {
        Pose::Up => (i64::from(cell.anchor.top) - i64::from(top)) as f32,
        Pose::Dn => (i64::from(cell.anchor.top) - i64::from(lowest) - 1) as f32,
        _ => {
            -((i64::from(top) + i64::from(lowest) + 1 - 2 * i64::from(cell.top) - 2 * i64::from(cell.anchor.top))
                as f32
                / 2.0)
        }
    };
    Some((across, up))
}

/// THE TOOL'S OUTER INK IN THE PICTURE — the tier of 2026-12-14 (the owner's
/// ask that a bolt leave from the held tool's drawn tip, docs/JOURNAL.md),
/// which answers where the frame
/// draws a tool but no tip ink. The throw-row frame holds its
/// tool out — the tool's point is the outermost ink that frame draws along
/// the facing: the outer boundary of its rightmost inked column, on the
/// middle of the ink in its last three columns. Three columns and not one,
/// because a drawn point is blunt: at `[A_FIRE_FWD]`'s row 0 the last column
/// carries one inked row and the three before it carry three, and their
/// middle is the shaft's line. `None` where the frame draws no ink at all —
/// a test fixture's sheet, or a frame off the end of a decoded picture — and
/// then the frame's box answers, as [`the_pictures_muzzle`] says.
///
/// Measured at the shipped bundle the day this law landed — the ask row was
/// then each pose's row 0: 41 px along the facing and 10.5 px up for
/// `[A_FIRE_FWD]`, 43 and 42 for `[A_FIRE_UP]`/`[A_FIRE_DN]` at theirs, 22
/// along and 37.5 up for the walked pair, whose row 0 draws frame 10 of its
/// sheet — the frame the draw stands, not the first one. The water trio's
/// three of those are the WIND-UP frames' tool points, cited and superseded
/// by the throw-row readings at [`FireFamily::muzzles`]; the walked pair's
/// row 0 still answers, unchanged in row, its point now read by the tip tier
/// above at 18 along / 43 up.
fn the_tools_point(cell: &SpriteFrame, picture: &RgbaImage) -> Option<(f32, f32)> {
    let (across, line) = (i64::from(cell.left) + i64::from(cell.width), i64::from(cell.top) + i64::from(cell.height));
    if across > i64::from(picture.width()) || line > i64::from(picture.height()) {
        return None;
    }
    let inked =
        |column: u32| (cell.top..cell.top + cell.height).filter(move |row| picture.get_pixel(column, *row).0[3] >= INK);
    // The outermost inked column along the facing: the tool's point.
    let edge = (cell.left..cell.left + cell.width).rev().find(|column| inked(*column).next().is_some())?;
    // The last three inked columns are the point's own band — at
    // `[A_FIRE_FWD]` row 0 the last column carries one inked row and the
    // three together carry the shaft's three. Any earlier ink belongs to
    // the arm or the body, not to the point.
    let band: Vec<u32> = (cell.left.max(edge.saturating_sub(2))..=edge).flat_map(inked).collect();
    let (top, lowest) = (*band.iter().min()?, *band.iter().max()?);
    // Both numbers are boundaries, not pixel indexes: the tip stands past
    // the last inked column, and the line is the middle of the band's
    // outer edges.
    Some((
        (i64::from(edge) + 1 - i64::from(cell.left) - i64::from(cell.anchor.left)) as f32,
        -((i64::from(top) + i64::from(lowest) + 1 - 2 * i64::from(cell.top) - 2 * i64::from(cell.anchor.top)) as f32
            / 2.0),
    ))
}

/// THE TOOL KEY AND A STEERER TOGETHER ASK THE POSE THAT STEER NAMES
/// (2026-12-14, the owner's second ENA.03 list, item 3: *"When you press
/// the up and down buttons, the lion should tilt… and projectile should
/// follow direction of tilt"*). So the records' cross-lines are asked
/// after all: `K_FIRE,K_UP,K_F1` runs `[A_FIRE_UP]` and `K_FIRE,K_DOWN,K_F1`
/// runs `[A_FIRE_DN]`, each asking its shot at its own first row on the
/// axis its name says, and a held steerer carries a running cycle into
/// that pose at its loop boundary, which is the chain the records write
/// on the self-line.
///
/// CITED, NOT DROPPED — THE LAW THIS REVERSES: "THE STEERERS DO NOT AIM
/// THE WEAPON" (2026-12-13, at the first correction list, his wording
/// paraphrased there). Its tension is real and still is: in this medium
/// the vertical keys ARE the swim's steering (`A_UP`/`A_DOWN`,
/// `load_swim_medium`), and that law's reason for retiring the cross-
/// lines was that one key cannot mean two things at the player's hand.
/// His own word a day later settles which meaning wins WHEN THE TOOL KEY
/// IS DOWN — the tilt, because that is what the pose he asked for looks
/// like. And SINCE THE CONTROL ORDER OF 2026-12-16 the tension is gone:
/// the vertical keys ARE the aim — they tilt the harpoon with the tool
/// key and move the body only under the swim key (`lion::swim::gait_-
/// intent`), so aiming and driving are one clean gesture pair and nothing
/// else asks the tilt. THE ASK OF 2026-12-13 IS CITED AND NARROWED HERE:
/// the jump key is no aim at all — it is the drive of the gait, and a
/// held swim key with the tool key asks the forward pose, the shot going
/// the way he faces; the pair-ask of that day keeps its half at the
/// bottom, where the record's `|K_JUMP,K_UP` word stays the push-off
/// (`lion::swim::leaves_the_bottom`). THE BODY IS STILL NOT THE POSE, which is
/// what keeps both readings at once: a pose is a picture over the gait
/// and its own physics pair is the gait's (`cap: (10,10)`, `G=0,0`), so
/// the steerer that aimed the weapon goes on meaning its line the whole
/// time the pose runs (the standing rule: an animation must not block
/// movement). Tie, stated because the records leave it open and the two
/// chains are separate lines: both keys held asks UP, the first of the
/// two the pose list spells.
///
/// On the ground nothing changes, and the reason is the same rule read
/// off the other medium's records: the walked and stood poses are raised
/// by the tool key alone, and holding Down there is the authored
/// `A_FIGHT_DOWN(1)=K_FIRE,K_DOWN,K_F1` of the machete family, not this
/// weapon's — down is not how this lion walks.
fn water_pose(family: &FireFamily, input: &StepInput) -> Pose {
    if input.up && family.up.is_some() {
        Pose::Up
    } else if input.down && family.dn.is_some() {
        Pose::Dn
    } else {
        Pose::Fwd
    }
}

impl Lion {
    /// Install the weapon family this level authored, beside the
    /// medium and the ground states its poses anchor on.
    pub(crate) fn set_fire_family(&mut self, family: FireFamily) {
        self.fire_family = Some(std::sync::Arc::new(family));
    }

    /// The pose the body is under, with the timeline it draws, at the
    /// tempo its own records ask: every pose at its face value
    /// (`Tempo::LegacyLoop`, the gait's pacing law — these rows ARE
    /// the poses' lengths, and the water self-line IS the re-loop
    /// the held key asks for).
    pub(crate) fn fire_playback(&self) -> Option<(&StateTimeline, Tempo)> {
        let family = self.fire_family.as_ref()?;
        let run = self.firing?;
        let timeline = match run.which {
            Pose::Fwd => family.fwd.as_ref()?,
            Pose::Up => family.up.as_ref()?,
            Pose::Dn => family.dn.as_ref()?,
            Pose::Walk => family.walk.as_ref()?,
            Pose::Stand => family.stand.as_ref()?,
        };
        Some((timeline, Tempo::LegacyLoop))
    }

    /// The shot this pose cycle asked and nobody has taken yet —
    /// `take_pour_ask`'s one-shot shape: the caller puts the body
    /// where the axis says and asks the sound the same row named.
    pub(crate) fn take_shot_ask(&mut self) -> Option<ShotAsk> {
        self.shot_ask.take()
    }

    /// The pose, answering the tick. It owns only the PICTURE and the
    /// ask: the running state's own step moves the body every tick a
    /// pose runs (the module header cites the records that say so),
    /// so this never ends a tick and never touches a velocity.
    ///
    /// CITED, NOT DROPPED, where a pose may NOT start: no air state
    /// of this lion names a tool key, no ride chain names one, and
    /// the fight, the pickaxe and the throw own their own states —
    /// so a pose starts only from the gait, the walk or the stand,
    /// and ends when its rows end, when the body passes to one of
    /// those other states, or when a blow takes it. The reaction
    /// outranks every pose: each pose raises `AC_ENEMY_ATC → A_HIT`,
    /// and `A_HIT` hands `AC_BREAK_NEXT` to the gait — to no pose —
    /// which is the records' own reason a blow taken ends the pose
    /// it caught.
    pub(super) fn step_firing(&mut self, input: &StepInput) {
        let Some(run) = self.firing else {
            let Some(family) = self.fire_family.as_ref() else {
                return;
            };
            if !input.use_pressed {
                return;
            }
            let Some(which) = self.pose_the_body_asks(input) else {
                return;
            };
            // THE SLOT IN HAND IS PART OF THE ASK: the records raise a
            // pose with the belt frame they name (`K_FIRE,K_F1`), so the
            // key of a level's second slot asks that slot's thing — in
            // ENA.03 the reins, and their thing is the mount at the
            // mark (`lion/ride.rs`), not a bolt. CITED: the engine used
            // to read the `K_F1` half as a description of the role and
            // ask only the key.
            if !family.asks_with_the_slot_in_hand(which, self.slot_in_his_hand()) {
                log::debug!(
                    "the tool key asks the belt's {} slot, and this pose is the {} slot's — nothing is asked",
                    self.slot_in_his_hand().map_or("no".to_string(), |slot| (slot + 1).to_string()),
                    (family.slots[which as usize].unwrap_or(0) + 1)
                );
                return;
            }
            if family.cycle_ticks[which as usize] <= 0 {
                return; // a pose this level wrote no rows for asks nothing
            }
            let family = std::sync::Arc::clone(family);
            let muzzle = family.muzzles[which as usize];
            self.firing = Some(PoseRun::new(which, family.cycle_ticks[which as usize]));
            self.ask_shot(&family.shot_ticks[which as usize], family.sound_sample, muzzle, which, 0);
            return;
        };
        // A blow taken ends the pose: its record hands back to the
        // gait, never to a weapon state (see the law above).
        if self.hit_ticks > 0 {
            self.firing = None;
            return;
        }
        let Some(family) = self.fire_family.as_ref().map(std::sync::Arc::clone) else {
            self.firing = None;
            return;
        };
        // The body left the poseable state — it climbed, rode, fell
        // into the air, took a life — so the pose ends with the
        // state that could not have raised it.
        if self.poseable_state().is_none() {
            self.firing = None;
            return;
        }
        // THE CROSS-LINES ARE ASKED, AT THE BOUNDARY AND NOT AT EVERY
        // TICK: the records chain the three water poses to each other
        // while the tool key is held and a vertical key with it, and the
        // engine followed that line at EVERY tick of a running cycle —
        // which is the one part of that reading that stays retired,
        // because it cut a pose short under a hand that was only
        // steering. A held steerer now carries the cycle into the pose it
        // names at the loop boundary, which is where the records' own
        // self-line runs; the law, the order it reverses and why are at
        // [`water_pose`]. A held tool key with no steerer re-asks the pose the
        // body is already in, which is the pose's own self-line (`x`)
        // and the walked shot every route of this level's recipe runs.
        let (left, up) = (run.left - 1, run.up + 1);
        if left > 0 {
            self.firing = Some(PoseRun { which: run.which, left, up });
            self.ask_shot(
                &family.shot_ticks[run.which as usize],
                family.sound_sample,
                family.muzzles[run.which as usize],
                run.which,
                up,
            );
            return;
        }
        // The cycle's rows are done: `AC_BREAK_NEXT` hands back to
        // the state the body runs. A water pose's self-line (`x`,
        // while the key is held) runs a pose's cycle again — and the
        // records write more on that line: every water pose also
        // chains to the other two while their key is held, and that
        // chain IS the line asked here, at this boundary, by
        // [`water_pose`]. Re-verify the held belt slot on restart so
        // cycling away from the weapon mid-burst stops firing cleanly.
        let want = if run.which.is_water() { water_pose(&family, input) } else { run.which };
        if input.use_held
            && run.which.is_water()
            && family.cycle_ticks[want as usize] > 0
            && family.asks_with_the_slot_in_hand(want, self.slot_in_his_hand())
        {
            self.firing = Some(PoseRun::new(want, family.cycle_ticks[want as usize]));
            self.ask_shot(
                &family.shot_ticks[want as usize],
                family.sound_sample,
                family.muzzles[want as usize],
                want,
                0,
            );
        } else {
            self.firing = None;
        }
    }

    /// The pose a fresh press asks RIGHT NOW, of the body this lion
    /// is running: the gait and its steers raise the water trio, the
    /// walk raises its pose, the stand raises its. `None` for a body
    /// in the air, on a rope, in a ride, under another verb, or in a
    /// state this level paired with no pose — because no record of
    /// this lion writes those raisers.
    fn pose_the_body_asks(&self, input: &StepInput) -> Option<Pose> {
        let family = self.fire_family.as_ref()?;
        self.poseable_state()?;
        if self.swimming.is_some() {
            return Some(water_pose(family, input));
        }
        if self.speed_across.abs() > self.props.walk_eps {
            family.walk.as_ref().map(|_| Pose::Walk)
        } else {
            family.stand.as_ref().map(|_| Pose::Stand)
        }
    }

    /// Is the body in a state that could have raised a pose at all:
    /// the medium's gait, or level ground under no other verb. This
    /// is the same test the records' raiser lists spell — the gait,
    /// the walk and the stand raise poses; the air, the rope, the
    /// ride, the fight, the pickaxe, the throw, a blow taken and a
    /// life lost raise none.
    fn poseable_state(&self) -> Option<()> {
        if self.death_ticks > 0
            || self.departure_ticks > 0
            || self.ride.is_some()
            // The ride raises none — and a body MOUNTED is on the ride:
            // the old guard knew only the balloon-phase field, and the
            // fire cycle a meet caught running outlived it and posed
            // the rider along the corridor (measured 2026-12-13, the
            // cited bolts at (5 172,548)… in `ena-03-gaps`).
            || self.mounted.is_some()
            // A body in the level's last rows raises no pose either —
            // the seated pair is his picture now (2026-12-13 law).
            || self.finishing.is_some()
            || self.climbing
        {
            return None;
        }
        if self.swimming.is_some() {
            return Some(());
        }
        if !self.grounded() {
            return None;
        }
        // The ground verbs own their states: their fields outlast
        // the press that started them by design, so they are asked.
        if self.hit_ticks > 0
            || self.fight_phase != 0
            || self.chisel_ticks > 0
            || self.throw_ticks > 0
            || self.wind_tool.is_some()
        {
            return None;
        }
        Some(())
    }

    /// The ask at the row the state named: the shot and the sound it
    /// carries — recorded on the lion for the caller to take. `muzzle` is
    /// where that pose's own picture puts the body it throws
    /// (`FireFamily::muzzles`): how far along the shot's direction and,
    /// for a horizontal shot, the line above the feet.
    fn ask_shot(
        &mut self,
        shot_ticks: &[i64],
        sound_sample: Option<u32>,
        muzzle: Option<Muzzle>,
        which: Pose,
        at: i64,
    ) {
        if !shot_ticks.contains(&at) {
            return;
        }
        let axis = match which {
            Pose::Fwd | Pose::Walk | Pose::Stand => ShotAxis::Across(self.facing),
            Pose::Up => ShotAxis::Up(self.facing),
            Pose::Dn => ShotAxis::Down(self.facing),
        };
        self.shot_ask = Some(ShotAsk { axis, sound_sample, muzzle });
    }
}
