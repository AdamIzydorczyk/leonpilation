//! Creatures: placed objects the level authored as physics actors
//! (`bounds=` plus a BY_X walking state carrying F/T/G). They patrol
//! their authored bounds, notice the lion within `scope=`, attack
//! inside the reference project's pinned danger box, and land on the
//! same one-way terrain as the lion. Every movement number is the
//! authored F/T/G verbatim — the originals ARE the feel (worms crawl
//! at their authored 40 px/s).
//!
//! Two animation feeds, exactly as the originals control (the
//! reference's measured `obj_walk` law): a BY_X walk state is fed by
//! DISTANCE — its timeline "durations" are per-frame px thresholds
//! (2..10 px in the real data), so legs stay synced to the stride at
//! any speed and a standing creature freezes mid-pose. Time-fed states
//! (A_ATAK, A_DOSTAL, …) carry real ms and play on the clock.
//!
//! Physics body: `y` is the rest frame's bottom line (its foot). That
//! makes the resting draw position byte-identical to the authored
//! placement — `pos.y + h_rest - h_rest == pos.y` — while giving the
//! swept landing a true foot to land with.
//!
//! Facing: every walk frame in this game is authored `-n`, and play
//! shows the creatures must face their direction of travel — facing
//! left draws the art UNflipped, facing right flips it (verified
//! against the original's look: the `-n` sign marks art stored for the
//! entity's natural left-facing pose, the sign itself is then the
//! flip request for right). The draw flag is the authored sign XOR-ed
//! with "facing right": `-n` art shows unflipped facing left.

use ll_cook::manifest::{
    NO_ART_FRAME, ObjectAnim, PlacedObject, StateTimeline, frame_at,
};

use crate::lion::{Animator, Facing, STEP_TOL, Tempo, approach};
use crate::terrain::Terrain;

/// Same fall-speed cap as the lion: never tunnel through thin geometry.
const MAX_FALL: f32 = 700.0;

/// The reference recompile's pinned class attack box (0x61b6e): a
/// DANGER-flagged object enters A_ATAK when the lion is this close.
/// A named stand-in for the original per-class attack AI, same as there.
pub const ATTACK_BOX: (f32, f32) = (40.0, 50.0);

/// How far out an animal that CARRIES a thrown body reaches with its own
/// body. ENGINE LAW, read off the art the level ships for the gesture:
/// `sep_attack` is twelve rows whose `ATC_ON` row is the egg leaving the
/// hand and whose next rows are the bird throwing its whole weight after
/// it — wings out, the drawn body reaching some 60 px past its own
/// anchor where its standing art ends at 30. So a lion inside that line
/// is met by the animal, and only what is past it is answered with what
/// the animal carries: the throw's near edge IS the body's far edge, and
/// the same box is what the blow then lands in. An animal with nothing
/// to throw keeps the 40 px reach of the class box — a rhino, a lizard,
/// a fish are met at contact, which is what their rows are for.
pub const MELEE_REACH: f32 = 60.0;

/// Cooldown after an attack completes, so a creature does not stutter
/// its attack animation while the lion stands in the box.
const ATTACK_COOLDOWN: f32 = 0.8;

/// How far an animal's THROW carries, px from its hand. ENGINE LAW, and
/// nothing in the data says it: `bounds=` is the strip it walks, `scope=`
/// is what it CHASES (ZARIA.01 writes its birds 40 and 200 — body
/// ranges, and a bird that only notices a lion 40 px away has no
/// throwing range at all), and no record has a word for the reach of a
/// body it lets go of. This number is the arm, not the eye: it is what a
/// body let go at `THROW_PUSH` from a perch above the ground actually
/// carries in this level's geometry, so an animal never starts a gesture
/// at a lion the thing it carries could not reach.
pub const THROW_RANGE: f32 = 260.0;

/// How far above the lion's foot point an animal aims a throw at him:
/// his middle. The foot point itself is ON the ground he stands on, so
/// a line drawn to it is always cut by that ground — and a body let go
/// from a perch meets him somewhere in between, not at his shoes. Half
/// of the lion's authored body box (`lion_body` draws him y-92..y-32).
const LION_MID: f32 = 62.0;

/// The point an animal aims a throw at: the lion's middle.
fn lion_aim(lion: (f32, f32)) -> (f32, f32) {
    (lion.0, lion.1 - LION_MID)
}

/// Safety floor for one state's playback length when its timeline
/// carries no usable durations.
const FALLBACK_STATE_SECONDS: f32 = 1.2;

/// Row-clock playback scale for time-fed object states: their authored
/// rows are multiples of the original engine's 100-unit row clock
/// (measured by the reference project), not literal milliseconds; ÷4
/// lands them near one engine row per 100 ms. Tuning knob — raise it
/// to slow attacks/unrolls, lower it to speed them up.
pub(crate) const TIME_FEED_SCALE: f32 = 4.0;

/// When an animal's blow is out as a fraction of its own `A_ATAK` row
/// list — ONLY for a state that arms no window of its own, since every
/// attacking animal on this level writes its own `ATC_ON`…`ATC_OFF`
/// rows and those are read instead (`strike_rows`). ENGINE LAW for that
/// leftover case, and it has to be: with no rows to read, which part of
/// a state reaches the lion is unreadable and was always going to be
/// this engine's. It follows the shape every 2D action game gives an
/// attack: startup (the wind-up the player reads), active (the strike),
/// recovery (the pull-back that can be punished), and it is calibrated
/// on the art the animals actually draw — the frames they draw WIDE. A
/// worm's attack sheet goes five narrow rearing frames (20×27 … 24×36)
/// and then `52×22`, `38×19`: its 6th and 7th of eight, 0.62…0.87 of
/// the state. The sep's widest frame, 140 px across, is 6th of the
/// twelve rows its state walks. Everything the animals draw as a strike
/// falls in 0.4…0.8, so that is the window; a touch before it or after
/// it is the animal standing with its mouth open. Where the record does
/// say, that reading was wrong: it puts the spider's bite at rows
/// 7…12 of twelve, not 5…10, and the lion was being bitten a whole
/// wind-up before the spider's art reached its fangs.
const STRIKE_START: f32 = 0.4;
const STRIKE_END: f32 = 0.8;

/// How far sideways the rhinoceros at least notices the lion, px.
/// ENGINE LAW, and the record is what needs it: `NOSOROG` is the only
/// animal on this level with a `scope=` that is tall and thin —
/// `[40, 150]`: forty px along the path, a hundred and fifty up and
/// down. Read literally it can only ever see a lion that is already on
/// top of it, because the box it strikes with is 40 px wide
/// (`ATTACK_BOX`) — so the `accel: (180, 0)` its `A_RUN` carries, the
/// hardest-starting locomotion of any animal here (the spiders and the
/// lizards start at 100, the seps at 110, and every one of them caps at
/// the same 40 px/s), is never asked to do anything: a lion walking at
/// 180 px/s covers those forty px in a fifth of a second, while the
/// rhino's own horn comes out 1.2 s into its attack (rows 3…7 of nine
/// 400 ms rows). A rhino that first notices the lion when the lion is
/// inside its own reach is a prop with legs. The floor is the record's
/// OWN second number — it already claims to notice 150 px up and down —
/// and 150 is inside the range the level's other placements use
/// sideways (the spiders 100, the SEP2 on the terrace 200), and inside
/// the 270 px `bounds=` strip it was given.
pub const RHINO_NOTICE_PX: f32 = 150.0;

/// A creature that sinks this far past the world floor fell into a pit:
/// return it to its authored post.
const PIT_RESPAWN_MARGIN: f32 = 200.0;

/// Whether a placement is a walking creature (vs a prop or static):
/// authored bounds plus a BY_X state with authored locomotion.
/// Authored water life: the fish scripts carry F/T/G and a DANGER
/// flag but no `bounds=` — the pond owns them. The art (surfacing
/// ripple, leap, turn, dive — bottom-anchored frames) shows they
/// are spot loops, not side-swimmers: they hold their position and
/// their loop stages the leap itself.
pub fn is_swimmer(obj: &PlacedObject) -> bool {
    obj.kind.eq_ignore_ascii_case("RYBA")
        && !obj.raw
        && obj.physics.is_some()
        && !obj.anims.is_empty()
}

// Swimmer art has no single consistent anchor: each frame packs the
// surface ring wherever its leap needs it. The cook bakes that ring
// row into `water_line`, and the game pins it to the body line at
// the placed position (see `main.rs::swimmer_sprite`) — so a
// swimmer's body IS the placed position, and the whole loop reads
// as one fish leaping out of a single fixed hole in the water.

pub fn is_actor(obj: &PlacedObject) -> bool {
    if obj.raw || obj.anims.is_empty() {
        return false;
    }
    let moves = obj.physics.is_some_and(|p| p.accel[0] > 0.0 || p.cap[0] > 0.0);
    // Ground/air actors need authored bounds; swimmers own a default.
    moves && (obj.bounds.is_some() || is_swimmer(obj))
}

/// Which of an object's baked states is its locomotion state.
fn run_anim_index(obj: &PlacedObject) -> usize {
    obj.anims.iter().position(|a| a.state == "A_RUN").unwrap_or(0)
}

/// The rest frame an actor draws with: the first real timeline entry of
/// its standing state — authored `0,duration` pacing rows hold no art,
/// so they are skipped (or `frame` when the state is a static hold).
pub fn rest_frame(obj: &PlacedObject) -> usize {
    let anim = &obj.anims[run_anim_index(obj)];
    anim.timeline
        .iter()
        .find(|(f, _, _)| *f != NO_ART_FRAME)
        .map_or(anim.frame as usize, |(f, _, _)| *f)
}

/// The actor spawn: physics `y` at the rest frame's bottom line, so
/// the resting draw (`foot_y - frame.h`) lands exactly at the authored
/// `pos.y` — props and actors share one placement semantics.
pub fn spawn_pos(obj: &PlacedObject, rest_frame_h: i32) -> (f32, f32) {
    (obj.pos.x as f32, obj.pos.y as f32 + rest_frame_h as f32)
}

/// What a creature is doing with its body: walking, taking a hit
/// (`A_DOSTAL`, the authored `*_hit` sheets), or dying (`A_DEAD`, the
/// authored `*_death` sheets). The original's own animal scripts carry
/// all three — the same three-state law as the lion's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Alive,
    Hit,
    Dying,
}

pub struct Creature {
    /// Index into `manifest.objects`; the draw path reads art from there.
    pub src_index: usize,
    /// Foot position (physics body), world px, y down.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: Facing,

    spawn: (f32, f32),
    bounds: (f32, f32),
    scope: (f32, f32),
    /// Spot-loop water life: no patrol, no facing flips (see
    /// `is_swimmer`).
    swimmer: bool,
    accel: f32,
    cap: f32,
    gravity: f32,
    /// The `G` word of this animal's own `A_DEAD`: the gravity its body
    /// obeys WHILE IT IS DYING, which the cook keeps per state
    /// (`ObjectAnim::physics`). `SEP.MOV` writes `G=0,70` there, against
    /// the 100 of its walk. An animal whose death writes no `G` of its own
    /// is under its usual one. This is a falling body, not a slow one: the
    /// parachute is in the ART (`sep_death`), and that plays as it drops.
    dead_gravity: f32,
    /// Whether this animal's own `A_DEAD` says its dying body is not
    /// standing: it carries an `F` word of its own. `SEP.MOV` is the only
    /// animal record on this level that does (eight rows of `F 0,-70`),
    /// and it is the bird whose death art is the animal hanging under a
    /// parachute. See `left_ground`.
    death_leaves_the_ground: bool,
    /// The surface this body was standing on when its life ran out, which
    /// therefore does not catch it again on the way down.
    left_ground: Option<usize>,
    /// Last non-zero patrol intent (survives the pause at the bounds).
    dir: f32,

    /// The body the lion is blocked by: the authored sprite frame's
    /// box around the foot position. ENGINE READING: the original asks
    /// shape boxes it never wrote out numerically; what this engine
    /// uses is the drawn frame itself, inset 8 px so neighbouring art
    /// (a spider's legs) does not count as shoulders.
    half_w: f32,
    top_off: f32,

    /// Life: the authored `energy=` (worm 20, spider 50, rhino 60 —
    /// the reference's PR-551 read that these placement properties ARE
    /// applied by the class property reader), spent by what the lion's
    /// hits carry.
    hp: f32,
    /// What its own attack carries: the authored `damage=` (worm 10/15,
    /// spider 15, rhino 10 on ZARIA.01). Applied verbatim, exactly as
    /// the reference's PR-550 read does for the lion's own 22×16/10.
    damage: f32,
    /// `Alive` walks; `Hit` plays the authored `A_DOSTAL` (the `*_hit`
    /// sheets exist for every creature); `Dying` plays the authored
    /// `A_DEAD` once and asks to be removed when it ends.
    phase: Phase,
    phase_seconds: f32,
    /// Which attack (`Lion::fight_id`) last struck it: one swing lands
    /// at most one hit per creature.
    last_hit_fight: u32,
    /// Whether the blow this body is putting out may still be aimed at
    /// the lion: armed when an attack starts (and, for a body whose
    /// bite IS its body — `bites_on_contact` — when a new contact
    /// starts), spent by the first aim. One started attack puts ONE
    /// blow on him, exactly as `last_hit_fight` makes one swing of
    /// his land one hit here — one law, both directions of a hit.
    /// His own grace was the only thing standing between two aims of
    /// the SAME strike window, and this level's spiders and bird have
    /// windows longer than his reaction: "spiders and sep can do
    /// double hit" (the user, 2026-11-30).
    lion_blow_open: bool,
    /// The animal's own grace after a blow lands, in seconds: exactly
    /// the length of its `A_DOSTAL` reaction (`hit_len`), the same
    /// window the lion's body keeps over its own reaction
    /// (`Lion::hit_from`). While it runs no second blow reaches the
    /// body and it is drawn as a blink — one window, the visible part
    /// IS the invisible one (2026-11-30, the user).
    hit_cd: f32,

    grounding: Option<usize>,
    run_anim: usize,
    atk_anim: Option<usize>,
    hit_anim: Option<usize>,
    dead_anim: Option<usize>,
    /// The authored `A_DEAD` waits on `K_NEVER`: this animal's death is
    /// a hold, so it is never taken out (see `death_holds`).
    death_holds: bool,
    attack_len: f32,
    /// The seconds of its own `A_ATAK` when the blow is out, read from
    /// the `ATC_ON`…`ATC_OFF` rows its record writes (`strike_rows`) —
    /// except that its OPENING is never earlier than the row the animal's
    /// own art reaches on (`art_opens`): the row a record arms is often
    /// the swing under way, and the next one is the swing landed.
    /// `None` only for a state that arms no window, where the shape of
    /// an attack below is what answers.
    strike_at: Option<(f32, f32)>,
    /// Wall-clock lengths of the authored reaction and death states,
    /// at the object row-clock scale — the same clock their art plays
    /// at, so the state and the animation end together.
    hit_len: f32,
    dead_len: f32,
    /// True while the A_ATAK state is playing (the combat pass will
    /// read this to apply contact damage).
    pub attacking: bool,
    attack_timer: f32,
    cooldown: f32,
    /// Whether the level wrote this animal a body of the `POCISK` class
    /// to carry — the `POCISK,…,0,0` line inside its own record, which
    /// the cook keeps attached to it. Set once at load by
    /// [`Creature::carries_thrown_body`]; nothing else makes an animal a
    /// thrower, and an animal the level gave none of never throws.
    ammo: bool,
    /// Seconds into its own `A_ATAK` when the body it carries leaves it:
    /// the row its record writes `ATC_ON` on — the row its own reach
    /// opens — which is the same moment its blow is asked of the lion.
    /// Only asked of when the attack was aimed away from the body
    /// (see `throwing`).
    throw_at: f32,
    /// What the attack that is running now was aimed at: its body (the
    /// authored ATC window) or a lion standing out of reach below it
    /// (the throw). One throw per gesture.
    throwing: bool,
    threw: bool,
    /// What each of this animal's own states says it sounds like, and
    /// where in that state its row asks: `(row of the level's sound
    /// list, seconds into the state)`. Read from the state's `sample=`
    /// and the `smpauto` written on one of its rows — the level's own
    /// words, and the only way to know them: ZARIA.01 answers its louse
    /// with `liszka.wav` (a LIZARD's row, for a class named louse),
    /// points the louse's hurt AND its death at that one row, and gives
    /// its vulture a pain (`sep`) with no death at all.
    ask_attack: Option<(u32, f32)>,
    ask_hurt: Option<(u32, f32)>,
    ask_death: Option<(u32, f32)>,
    /// One-shot for the caller: the sound this animal's running state
    /// asked for on this tick (`just_asked`). `asked_state`/`asked_done`
    /// keep it to one ask per state — the animal's states are one shot
    /// each, and `smpauto` is written once in them.
    asked: Option<u32>,
    asked_state: u8,
    asked_done: bool,
    /// Where the aim of the attack that is running now points: the
    /// middle of the lion, as of the row the attack BEGAN on. The
    /// animal's own answer to "what am I throwing at".
    aim_at: (f32, f32),
    animator: Animator,
    /// Horizontal px travelled since the animation was last fed
    /// (distance feed for BY_X states, `obj_walk`'s accumulator).
    moved: f32,
    /// Which anim entry the animator last advanced to; the caller
    /// resolves frame + authored mirror from the manifest with it.
    entry: usize,
}

impl Creature {
    /// Spawn an actor. `rest_frame` is the size of `rest_frame()`'s
    /// sprite frame (from the sheet): its height places the foot, its
    /// width bounds the body the lion can be stopped by.
    pub fn from_placed(
        src_index: usize,
        obj: &PlacedObject,
        rest_frame: (i32, i32),
    ) -> Option<Self> {
        if !is_actor(obj) {
            return None;
        }
        let swimmer = is_swimmer(obj);
        // Swimmers hold the authored spot; their art aligns at the
        // source anchor at the placed position (see `swimmer_sprite`).
        let bounds = match obj.bounds {
            Some(b) => b,
            None if swimmer => [obj.pos.x, obj.pos.x],
            None => return None,
        };
        let phys = obj.physics?;
        let run_anim = run_anim_index(obj);
        let atk_anim = obj.anims.iter().position(|a| a.state == "A_ATAK");
        let hit_anim = obj.anims.iter().position(|a| a.state == "A_DOSTAL");
        let dead_anim = obj.anims.iter().position(|a| a.state == "A_DEAD");
        let scope_x = obj.scope.first().copied().unwrap_or(0) as f32;
        let scope_y = obj.scope.get(1).map_or(scope_x, |v| *v as f32);
        // The rhinoceros is the one animal whose authored notice box is
        // too thin sideways to play at all: it is floored at its own
        // record's other number (see `RHINO_NOTICE_PX`).
        let scope_x = if obj.kind.eq_ignore_ascii_case("NOSOROG") {
            scope_x.max(RHINO_NOTICE_PX)
        } else {
            scope_x
        };
        let spawn = if swimmer {
            (obj.pos.x as f32, obj.pos.y as f32)
        } else {
            spawn_pos(obj, rest_frame.1)
        };
        Some(Self {
            src_index,
            x: spawn.0,
            y: spawn.1,
            vx: 0.0,
            vy: 0.0,
            facing: Facing::Left, // '-n' art's natural pose faces left
            spawn,
            bounds: (bounds[0] as f32, bounds[1] as f32),
            scope: (scope_x, scope_y),
            accel: phys.accel[0],
            cap: phys.cap[0],
            gravity: phys.gravity[1],
            dead_gravity: dead_anim
                .and_then(|i| obj.anims[i].physics)
                .map_or(0.0, |p| p.gravity[1]),

            // A death state with an `F` word of its own is a body that is
            // not standing any more. What direction that word points is
            // the record's, and read literally it is not one this engine
            // can play: `SEP.MOV` sets the same `F 0,-70` at EVERY row of
            // its death, which held verbatim carries the bird off the top
            // of the level. What is taken from it is only what it says —
            // this death leaves the ground — and the body then falls under
            // the `G=0,70` the same state writes. ENGINE LAW, and the
            // standing steer (playable before exact) chose it: the player
            // watched a parachute and expects the bird to go down.
            death_leaves_the_ground: dead_anim
                .is_some_and(|i| !obj.anims[i].launch.is_empty()),
            left_ground: None,
            swimmer,
            dir: -1.0,
            half_w: ((rest_frame.0 - 16) / 2).max(8) as f32,
            top_off: (rest_frame.1 - 4).max(8) as f32,
            hp: obj.energy.unwrap_or(20) as f32,
            damage: obj.damage.unwrap_or(0) as f32,
            phase: Phase::Alive,
            phase_seconds: 0.0,
            last_hit_fight: u32::MAX,
            lion_blow_open: true,
            hit_cd: 0.0,
            grounding: None,
            run_anim,
            atk_anim,
            hit_anim,
            dead_anim,
            // Its own `A_DEAD` gated `K_NEVER`: a hold, not a death
            // animation — see `death_holds`.
            death_holds: dead_anim
                .is_some_and(|i| obj.anims[i].gate.as_deref() == Some("K_NEVER")),
            attack_len: atk_anim
                .map_or(FALLBACK_STATE_SECONDS, |i| anim_seconds(&obj.anims[i])),
            strike_at: atk_anim.and_then(|i| {
                strike_rows(&obj.anims[i]).map(|(from, to)| {
                    (art_opens(&obj.anims[i]).unwrap_or(from).max(from), to)
                })
            }),
            // What its own states say they sound like, at the second in
            // the state their own row asks — the ATTACK caught up to
            // its own strike (`ask_at_strike`), the reactions as written.
            ask_attack: atk_anim.and_then(|i| ask_at_strike(&obj.anims[i])),
            ask_hurt: ask_at(hit_anim.map(|i| &obj.anims[i])),
            ask_death: ask_at(dead_anim.map(|i| &obj.anims[i])),
            asked: None,
            asked_state: u8::MAX,
            asked_done: false,
            // Where in its own attack the throw would be let go: the row
            // its reach opens on. `strike_bounds` answers the same
            // question for the bite, fallback included.
            throw_at: atk_anim.map_or(0.0, |_| {
                strike_rows(&obj.anims[atk_anim.unwrap()]).map_or(
                    FALLBACK_STATE_SECONDS * STRIKE_START,
                    |(from, _)| from,
                )
            }),
            hit_len: hit_anim
                .map_or(FALLBACK_STATE_SECONDS, |i| anim_seconds(&obj.anims[i])),
            dead_len: dead_anim
                .map_or(FALLBACK_STATE_SECONDS, |i| anim_seconds(&obj.anims[i])),

            attacking: false,
            attack_timer: 0.0,
            cooldown: 0.0,            ammo: false,
            throwing: false,
            threw: false,
            aim_at: (0.0, 0.0),
            animator: Animator::new(),
            moved: 0.0,
            entry: 0,
        })
    }

    /// The body as the lion meets it: a rectangle standing on the foot
    /// line. WHETHER it is a body at all is the authored SOLID word of
    /// the state it is in (`ObjectAnim::solid`, asked in `main.rs`) —
    /// where it is one, the law is push-out and not damage: a touch
    /// shoves, it does not hurt. He clears it by jumping over it, and
    /// the rectangle is only as wide as the creature's own drawn frame.
    pub fn body_box(&self) -> (f32, f32, f32, f32) {
        (self.x - self.half_w, self.y - self.top_off, self.x + self.half_w, self.y)
    }

    /// Where its blow answers from while the attack runs: its own body,
    /// reached out by the same distance the lion's blow uses
    /// (`ATTACK_BOX`), or by the reach of a whole-body lunge when the
    /// animal has something to throw (`MELEE_REACH`) — the near edge of
    /// its throw is the far edge of its body, so an animal never lets go
    /// of a body at a lion it could have reached. ENGINE READING: the
    /// original arms the attack from the state and measures the hit
    /// between shape boxes whose numbers it never writes; measuring the
    /// reach from the body — not from the foot point — is what lets a
    /// wide animal still reach what it is blocking.
    pub fn attack_box(&self) -> (f32, f32, f32, f32) {
        let b = self.body_box();
        let reach = if self.ammo { MELEE_REACH } else { ATTACK_BOX.0 };
        (
            b.0 - reach,
            b.1 - 10.0,
            b.2 + reach,
            b.3 + 10.0,
        )
    }

    /// Whether the lion's foot point stands where this animal's blow
    /// would reach — the same box the hit is measured in, so an animal
    /// that can reach him does swing at him. Measuring 40 px from the
    /// animal's own centre instead made the reach smaller than a wide
    /// animal's body: a rhino could never strike what it was blocking.
    fn reach_covers(&self, lion: (f32, f32)) -> bool {
        let b = self.attack_box();
        lion.0 >= b.0 && lion.0 <= b.2 && lion.1 >= b.1 && lion.1 <= b.3
    }

    /// The reach of a THROW, for an animal the level gave ammunition: a
    /// lion STANDING on ground within the distance its arm carries
    /// (`THROW_RANGE`), with nothing of the level standing between, and
    /// not standing where the animal's own body already reaches him — a
    /// lion next to an animal is met by the animal, which is what its
    /// rows are for.
    ///
    /// ENGINE LAW, and the level is why. Both of ZARIA.01's birds stand
    /// on a ledge that runs OVER the path below them: a body let go from
    /// the perch lands on the perch, 180 px above the lion it was aimed
    /// at, and a throw that can only ever land at the thrower's own feet
    /// is not a throw — so the ground, not a distance box, is what says
    /// whether the animal has a target. And the distance is this engine's
    /// because the record gives none: the authored `scope=` says what an
    /// animal CHASES (the SEP's 40 px is a body reach, not a throwing
    /// range), and what an animal carrying ammunition reaches with it is
    /// nowhere in the data.
    ///
    /// And the target is a lion who STANDS. The playability question
    /// settled this: the player jumping up onto a terrace had the bird
    /// committed to the throw the moment his head crossed the ledge
    /// edge, a line of egg spent on a lion who only meant to arrive and
    /// often fell back off. A thrown weapon commits to the ground the
    /// target holds, not to a body in passing air: the animal waits for
    /// the landing, and a lion who never lands is never a target. (A
    /// bite keeps its answer for a lion in the air too — the body's
    /// reach is a contact, and contact does not need the landing first.)
    fn throw_reach_covers(
        &self,
        terrain: &Terrain,
        lion: (f32, f32),
        lion_grounded: bool,
    ) -> bool {
        self.ammo
            && lion_grounded
            && !self.reach_covers(lion)
            && {
                let (hx, hy) = self.throwing_hand();
                let (ax, ay) = lion_aim(lion);
                (ax - hx).hypot(ay - hy) <= THROW_RANGE
                    && !terrain.line_crosses_ground((hx, hy), (ax, ay))
            }
    }

    /// The animal carries a body of the thrown class: its record wrote
    /// the `POCISK,…,0,0` line, and the level's own art and script for
    /// that body exist. Asked of it once at load; an animal the level
    /// gave nothing to throw never throws.
    pub fn carries_thrown_body(&mut self) {
        self.ammo = true;
    }

    /// Where the body this animal carries leaves it: the top of its
    /// body, the end of it a creature throws with, on the side it is
    /// facing. The thrown body's point is its own bottom, so nothing of
    /// it starts inside the animal.
    pub fn throwing_hand(&self) -> (f32, f32) {
        let b = self.body_box();
        let dir = if self.facing == Facing::Right { 1.0 } else { -1.0 };
        (self.x + dir * self.half_w, b.1 + (b.3 - b.1) * 0.25)
    }

    /// The point the throw this animal is making is aimed at: the middle
    /// of the lion, as of the row the attack BEGAN on. Not where he is
    /// going — an animal that aims where its target is going cannot be
    /// avoided by walking, which is the only answer this game gives —
    /// and not where he got to while the gesture ran either: the wind-up
    /// and the aim are one gesture, so what the player sees beginning is
    /// what the animal will let go at (the user, 2026-11-30: "targeting
    /// for distance attack should be done on begining of animation, not
    /// same way like mlee attacks"). Walking is the answer twice over:
    /// during the wind-up out of the line the animal took its aim along,
    /// and during the whole of `THROW_SECONDS` out of where it lands.
    pub fn throw_aim(&self) -> (f32, f32) {
        self.aim_at
    }

    /// The body it carries is out: true once per attack, at the row its
    /// own reach opens on (`ATC_ON` of its `A_ATAK`) — the same row its
    /// blow is asked of the lion at, so the throw and the gesture are one
    /// thing. Only an attack aimed away from the body throws; the caller
    /// still has to have a record to fly it under.
    pub fn throw_due(&mut self) -> bool {
        if !self.ammo || !self.attacking || !self.throwing || self.threw {
            return false;
        }
        if self.attack_len - self.attack_timer < self.throw_at {
            return false;
        }
        self.threw = true;
        true
    }

    /// The authored life left in it.
    pub fn hp(&self) -> f32 {
        self.hp
    }

    /// What its own attack would take off the lion: the authored
    /// `damage=`, verbatim. Zero for a creature the level gave none,
    /// which is the same as not attacking at all.
    pub fn attack_damage(&self) -> f32 {
        self.damage
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Take the lion's strike: `dmg` is what his body carries
    /// (`LION_CONTACT_DAMAGE`, the value the original mirrors for
    /// him). One hit per started attack — the answer says whether this
    /// one was that hit, so the caller does not report a blow that its
    /// own state had already spent. The reaction is the creature's own
    /// `A_DOSTAL`; at zero life it plays its own `A_DEAD` instead and
    /// asks to be taken out when that ends.
    pub fn hit_by_lion(&mut self, fight_id: u32, dmg: f32) -> bool {
        // A dying animal takes no more blows; a reeling one does — and
        // neither does an animal still inside the window its last blow
        // armed, which is exactly its reaction's own rows. The lion's
        // body keeps the same window over HIS reaction
        // (`Lion::hit_from`): one law, both sides of a hit. The
        // per-swing id stays too — the strike's id, not a clock, is
        // what makes one swing land one hit.
        if self.phase == Phase::Dying
            || self.hit_cd > 0.0
            || fight_id == self.last_hit_fight
        {
            return false;
        }
        self.last_hit_fight = fight_id;
        self.hp -= dmg;
        self.attacking = false;
        self.attack_timer = 0.0;
        if self.hp <= 0.0 {
            self.phase = Phase::Dying;
            self.phase_seconds = self.dead_len;
            // A death record that carries an `F` word of its own is the
            // animal saying its body is no longer standing. It is let go
            // of the surface it died on, and that surface does not catch
            // it again: the level's bird dies 180 px above the path under
            // its perch, and the player is meant to see it drop.
            if self.death_leaves_the_ground {
                self.left_ground = self.grounding.take();
                self.vy = 0.0;
            }
        } else {
            self.phase = Phase::Hit;
            self.phase_seconds = self.hit_len;
        }
        // The blow arms the immunity for exactly the reaction's own
        // rows — the dying body arms it too and takes no more blows on
        // its own count anyway.
        self.hit_cd = self.hit_len;
        true
    }

    /// True once, on the tick its blow goes out (the first tick of its own
    /// `ATC_ON`…`ATC_OFF` window as its art opens it — see `struck`). The
    /// caller need not be in reach: a blow that reaches nothing still
    /// happened, and a row named `…at` is the level's word for the attack,
    /// not for its result.
    /// The row of the level's sound list this animal asked for on this
    /// tick, from the state it is in — taken once, like the blow.
    pub fn just_asked(&mut self) -> Option<u32> {
        self.asked.take()
    }

    /// Whether the animal is inside the part of its own attack where the
    /// blow reaches. `attacking` only says its state is running: the
    /// wind-up and the pull-back are not where anything gets bitten.
    /// The bounds are its own record's — the `ATC_ON`…`ATC_OFF` rows its
    /// `A_ATAK` writes (`strike_rows`) — with the opening held back to
    /// the row its art reaches on (`art_opens`), and the shape of an
    /// attack (`STRIKE_START`) only answers for a state that arms nothing.
    pub fn striking(&self) -> bool {
        if !self.attacking || self.attack_len <= 0.0 {
            return false;
        }
        let into = self.attack_len - self.attack_timer;
        let (from, to) = self.strike_bounds();
        into >= from && into <= to
    }

    /// The seconds of its own attack state when the blow is out: the
    /// window the record armed, with its opening never earlier than the
    /// row the animal's art reaches on. The close stays where the record
    /// wrote it — a pull-back is still touching what it bit.
    fn strike_bounds(&self) -> (f32, f32) {
        self.strike_at.unwrap_or((
            self.attack_len * STRIKE_START,
            self.attack_len * STRIKE_END,
        ))
    }

    /// Whether this animal's body IS the bite. Its record writes
    /// `damage=` — what a blow costs the lion — and gives it no attack
    /// state to spend it in: every `RYBA` of this level carries
    /// `A_RUN` and nothing else, so its authored 20 was loaded, kept,
    /// and never asked of anybody. ENGINE LAW, and a small one: the
    /// rows are what make a reach here (the strike window, the attack
    /// box), so an animal with no rows is met where it stands — his
    /// box against its body. His own grace after a hit
    /// (`Lion::hit_from`) is what stops one fish biting on every step
    /// he is touching it, and an animal he has just struck is in its
    /// `A_DOSTAL` or its `A_DEAD` and answers nothing.
    pub fn bites_on_contact(&self) -> bool {
        self.atk_anim.is_none() && self.damage > 0.0
    }

    /// Whether THIS attack (this contact, for a touch-biter) has
    /// already put its one blow on the lion. The mirror of
    /// `hit_by_lion`'s per-swing budget — one started attack lands one
    /// hit, both directions of a hit — and it is what his grace alone
    /// could not be: a strike window outlasting his reaction
    /// re-landed the SAME attack on him (the user, 2026-11-30:
    /// "spiders and sep can do double hit"). Consumed only when a
    /// blow LANDS, exactly as the swing id is: a reach swallowed whole
    /// by his grace spends nothing, and the same window may still
    /// reach him once he can take it.
    pub fn lion_bitten(&self) -> bool {
        !self.lion_blow_open
    }

    /// The blow landed: this attack has its one hit.
    pub fn note_lion_bite(&mut self) {
        self.lion_blow_open = false;
    }

    /// A touch-biter's attack is the touching: its blow is armed again
    /// when the touch ENDS, so staying pressed on the lion cannot
    /// drain him one grace per blink. A row-armed animal's window is
    /// its own attack state and re-arms at its start, never mid-way.
    pub fn open_touch_window(&mut self) {
        self.lion_blow_open = true;
    }

    /// Whether this body is inside the window a landed blow armed: its
    /// own `A_DOSTAL`, for exactly the length its rows run. The caller
    /// shows the whole window as a blink — the same answer the lion's
    /// hurt window gets — so the player can see which way a hit went
    /// and how long the next blow is kept off: the blink IS that
    /// immunity.
    pub fn blinking(&self) -> bool {
        // A body already playing its `A_DEAD` is not asked to blink on
        // top of it: the dying art IS the answer to the blow, and the
        // player asked for nothing over it (the user, 2026-12-01:
        // "death animation should cancel blinking in context of
        // creatures"). The window itself keeps running — `hit_cd` — so
        // nothing else is asked of a body that is going out of the game.
        self.phase != Phase::Dying && (self.phase == Phase::Hit || self.hit_cd > 0.0)
    }

    /// Seconds left of the window its last blow armed — its reaction's
    /// own rows. The level's bite loop asks, so an animal whose body
    /// is mid-blink answers nothing.
    pub fn hurt_window(&self) -> f32 {
        self.hit_cd
    }

    /// True once the authored death state has played out AND the body has
    /// nothing left to do with it: the caller hides the placement and
    /// drops the body. An animal whose death is a hold (`death_holds`)
    /// never finishes: its own record says the state waits on a condition
    /// that never fires, so the body stays where it stopped and the level
    /// answers with something else — see `main.rs`, the lion's authored
    /// departure.
    ///
    /// A body still in the air is not done with. ENGINE LAW: the state's
    /// clock ends the dying ART and gravity ends the falling BODY — they
    /// are not the same clock and for the level's bird they are far
    /// apart: its 14 rows of `sep_death` at the ÷4 row clock are 1.6 s,
    /// and its perch stands over 160 px above the path under it, which
    /// takes two seconds to reach. Taking the shorter of the two is what
    /// made a defeated bird vanish in mid-air with most of its parachute
    /// animation unplayed — and its own last row says `GOTO_REL -3`, so
    /// the art does not run out at all: the bird goes on swaying under
    /// the parachute until the ground or `left_the_level` ends the body.
    pub fn dying_finished(&self) -> bool {
        self.phase == Phase::Dying
            && self.phase_seconds <= 0.0
            && !self.death_holds
            // …and the body came down: a script that grounds nothing keeps
            // its authored height and is never in the air, and one that
            // does is only done when the ground has it back.
            && (self.gravity <= 0.0 || self.grounding.is_some())
    }

    /// True once the body is below the bottom edge of the map: the level
    /// has no place left to draw it. An animal that is still walking is
    /// sent back to its post instead (`Creature::step`) — falling into a
    /// pit is a hazard for the living, and the level's answer to one is
    /// to put the animal back where it belongs. A body that is already
    /// dying has no post: the player watched it go, and that is the end
    /// of it. ENGINE LAW, and the bird is the case the level actually
    /// shows — its perch has a gap in it, and its `A_DEAD` art is the
    /// animal under a parachute.
    pub fn left_the_level(&self, world_h: f32) -> bool {
        self.phase != Phase::Alive && self.y > world_h
    }

    /// Whether this body's own death took it off the ground it stood on —
    /// so a caller can say which deaths ended somewhere else than where
    /// the animal was beaten.
    pub fn death_left_the_ground(&self) -> bool {
        self.left_ground.is_some()
    }

    /// Whether this animal's authored death is a HOLD rather than an
    /// animation: its `A_DEAD` waits on `K_NEVER`, a condition that
    /// never fires, and writes no rows of dying art of its own. `SEP`
    /// is the ordinary case — 13 rows of `sep_death`, no gate; `SEP2`,
    /// the level's last one, is the other — one frame of its own
    /// `sep_move` behind that gate. The difference is in the shipped
    /// data, not in this engine's reading of it.
    pub fn death_holds(&self) -> bool {
        self.death_holds
    }

    /// Advance playback for one rendered frame (the draw path resolves
    /// the entry with `current_frame`). BY_X states are fed by the px
    /// travelled since the last call — `obj_walk`'s distance law, which
    /// keeps strides synced at any speed and freezes the pose at rest;
    /// time-fed states play on the real clock.
    pub fn advance_playback(&mut self, obj: &PlacedObject, dt: f32) {
        let anim = &obj.anims[self.active_anim()];
        let feed = if anim.by_x {
            std::mem::take(&mut self.moved) / 1000.0
        } else {
            // All time-fed object rows — water life included — ride the
            // original engine's row clock (authored durations are
            // multiples of its 100-unit tick; see `TIME_FEED_SCALE`).
            // The loops' authored trailing `0,4400`-style rest rows
            // (preserved as NO_ART holds) set the pause between cycles.
            dt * TIME_FEED_SCALE
        };
        let timeline = timeline_of(anim);
        // A state that names the rows to repeat gets exactly those rows
        // back, and never the rows before them; a state that names none
        // cycles as a whole, as it always did. `[A_DEAD]` of `SEP.MOV`
        // is the case that shows: `-12,400,GOTO_REL -3` is the bird
        // hanging under its parachute over and over, and pretending the
        // whole list was the cycle played its standing frames again
        // while it fell.
        let cycles = timeline
            .loops
            .iter()
            .find(|(_, to)| *to > 0 && *to < timeline.timeline.len())
            .map_or(Tempo::LegacyLoop, |(_, to)| Tempo::LegacyLoopFrom(*to));
        self.animator.set_timeline(&timeline, cycles);
        self.entry = self.animator.advance_entry(feed);
    }

    /// What to draw right now: (anim index, frame index, mirror flag).
    /// The authored `-n` sign marks art for the natural left-facing
    /// pose: face left and it draws unflipped, face right flips it.
    pub fn current_frame(&self, obj: &PlacedObject) -> (usize, usize, bool) {
        let anim_i = self.active_anim();
        let anim = &obj.anims[anim_i];
        let (frame, authored_mirror) = if anim.timeline.is_empty() {
            (anim.frame as usize, anim.mirrored)
        } else {
            // A `NO_ART` pacing entry keeps the picture on screen: it
            // resolves to the real frame it holds, never frame MAX.
            let e = self.entry.min(anim.timeline.len() - 1);
            frame_at(&anim.timeline, e).unwrap_or((anim.frame as usize, anim.mirrored))
        };
        // Swimmer art is drawn exactly as authored: the loop turns
        // the fish itself; there is no travel direction to sync to.
        let mirrored =
            !self.swimmer && authored_mirror == (self.facing == Facing::Right);
        (anim_i, frame, mirrored)
    }

    /// One fixed physics tick, same cadence and terrain laws as the
    /// lion (`physics-tuning`: only ever called with the fixed dt).
    /// `lion_grounded` says whether the lion's foot currently stands on
    /// ground — a thrown animal only aims at a lion who does.
    pub fn step(
        &mut self,
        dt: f32,
        terrain: &Terrain,
        lion: (f32, f32),
        lion_grounded: bool,
        world_h: f32,
    ) {
        // A creature that fell into a pit returns to its post — a body
        // that is already dying has no post, and is left to fall away
        // (`left_the_level`).
        if self.phase == Phase::Alive && self.y > world_h + PIT_RESPAWN_MARGIN {
            self.x = self.spawn.0;
            self.y = self.spawn.1;
            self.vx = 0.0;
            self.vy = 0.0;
            self.grounding = None;
        }

        self.cooldown = (self.cooldown - dt).max(0.0);
        // The window a landed blow armed falls on the same wall clock
        // the reaction's art plays at: the blink and the immunity are
        // one window and end with the animation (see `blinking`).
        self.hit_cd = (self.hit_cd - dt).max(0.0);
        // Hit and dying are the creature's own authored states, run on
        // the same row clock their art plays at; they own the body for
        // their length — no patrol, no notice, no new attack.
        if self.phase != Phase::Alive {
            self.phase_seconds -= dt;
            if self.phase == Phase::Hit && self.phase_seconds <= 0.0 {
                self.phase = Phase::Alive;
            }
        }
        // Notice: the authored `scope=` box — and, for an animal the
        // level gave a thrown body to, the lion on the far side of a
        // clear line. ENGINE LAW, and the level is why: both its birds
        // stand on a ledge that runs OVER the path below them, so a lion
        // walking that path under the ledge is something a bird on the
        // ledge has no way to answer — not with its body, not with what
        // it carries — and an animal that can only watch him walk by is
        // not aggro, it is scenery. The line is asked of a thrower only:
        // `scope=` remains the whole answer for an animal whose weapon is
        // its body, which is what the authored rows are for.
        let noticed = self.scope.0 > 0.0
            && (lion.0 - self.x).abs() < self.scope.0
            && (lion.1 - self.y).abs() < self.scope.1
            && (!self.ammo || !terrain.line_crosses_ground(self.throwing_hand(), lion_aim(lion)));
        if self.attacking {
            self.attack_timer -= dt;
            // The aim a gesture was begun with is the aim it is let go
            // with — a throw included. It was the law for a bite (the
            // rows of a BITE hold the aim they started with: a body
            // cannot turn mid-swing) and it is the law for a throw now,
            // because a player who saw the wind-up begin is playing that
            // gesture, not one whose target is chosen when the hand
            // opens: the aim is taken when the attack STARTS, and the
            // lion's chance is the flight (the user, 2026-11-30:
            // "targeting for distance attack should be done on begining
            // of animation, not same way like mlee attacks"). Nothing
            // here re-aims: while the state runs `dir` is 0, so no other
            // law turns this animal either.
            if self.attack_timer <= 0.0 {
                self.attacking = false;
                self.cooldown = ATTACK_COOLDOWN;
            }
        } else if self.phase == Phase::Alive
            && self.atk_anim.is_some()
            && self.cooldown <= 0.0
            // What opens the gesture is the animal's own reach. A throw
            // adds its ground law — a clear line, and a lion who STANDS
            // at the end of it (see `throw_reach_covers`).
            && (self.reach_covers(lion)
                || self.throw_reach_covers(terrain, lion, lion_grounded))
        {
            // An attack is aimed at the creature it attacks. ENGINE LAW:
            // `scope=` is the authored notice range, and the reach that
            // starts the swing is wider than it — an animal can strike at
            // a lion it has not noticed, and then it would play its rows
            // the way it happened to be walking, away from the blow it is
            // landing. So the first row of its own attack state turns it
            // to face the lion, and the rows hold that aim: while the
            // state runs `dir` is 0, so nothing else turns it again. This
            // is the same answer the engine already gives the catapult:
            // `Lion::launch` turns him toward what throws him.
            self.facing = if lion.0 < self.x {
                Facing::Left
            } else {
                Facing::Right
            };
            // What the gesture is aimed with: its own body when the lion
            // stands where the body reaches, the thing it carries when he
            // does not. One throw per gesture, and the throw is asked of
            // only an attack aimed away from the body — the animal a lion
            // is standing next to bites him, it does not throw at him.
            let (from, to) = self.strike_bounds();
            self.attacking = true;
            // A new attack is a new blow asked: whatever the last one
            // did to the lion is spent with it (see `lion_bitten`).
            self.lion_blow_open = true;
            self.attack_timer = self.attack_len;
            self.throwing = self.ammo && !self.reach_covers(lion);
            self.threw = false;
            self.aim_at = lion_aim(lion);
            log::debug!(
                "actor {} starts its attack at the lion {} px to its {}: \
                 {:.2} s of rows, its bite out at {:.2}..{:.2} ({}){}",
                self.src_index,
                (lion.0 - self.x).abs().round() as i32,
                if self.facing == Facing::Left {
                    "left"
                } else {
                    "right"
                },
                self.attack_len,
                from,
                to,
                if self.strike_at.is_some() {
                    "its own ATC_ON…ATC_OFF rows, opened on the row its \
                     art reaches on"
                } else {
                    "no rows armed: this engine's shape of a strike"
                },
                if self.throwing {
                    ", and the body it carries goes with it"
                } else {
                    ""
                }
            );
        }

        // WHERE an animal's attack IS its bite: the first tick of the
        // `ATC_ON`…`ATC_OFF` window its own record arms, opened no
        // earlier than the row its art reaches on — and not the wind-up
        // that leads to it. This is the window damage is spent inside,
        // and the lion's blade is taken at the same point
        // (`Lion::fight_hit_open`).

        // What the animal SOUNDS like is its state's own word, asked at
        // the state's own row, on the clock that state's art plays at —
        // with ONE exception: an ATTACK word written before its own
        // `ATC_ON` is caught up to that row (`ask_at_strike`), so the
        // hiss rides the blow, not the wind-up. That is the ear's
        // ruling of 2026-11-30 — `PAJAKZ.MOV`'s word on its first row
        // with the bite armed at row 6 reads as a desync, and
        // playability outranks the record. Hurt and death are
        // reactions, and they are heard exactly where written:
        // `NOS.MOV`'s bellows on the first row of `[A_DOSTAL]` IS the
        // tick the blow lands.
        let state = match self.phase {
            Phase::Dying => 2,
            Phase::Hit => 1,
            _ if self.attacking => 0,
            _ => u8::MAX,
        };
        if state != self.asked_state {
            self.asked_state = state;
            self.asked_done = false;
        }
        if !self.asked_done {
            let ask = match state {
                2 => self.ask_death,
                1 => self.ask_hurt,
                0 => self.ask_attack,
                _ => None,
            };
            // Where in the running state this tick is: the state's length
            // less the time it has left, the same clock `current_anim`
            // draws these rows on.
            let elapsed = match state {
                2 => self.dead_len - self.phase_seconds,
                1 => self.hit_len - self.phase_seconds,
                0 => self.attack_len - self.attack_timer,
                _ => 0.0,
            };
            if let Some((row, _)) = ask.filter(|(_, at)| elapsed >= *at) {
                self.asked = Some(row);
                self.asked_done = true;
            }
        }

        // Intent: stand while attacking, chase the lion once noticed
        // (authored `scope=`), otherwise patrol the authored bounds.
        // Spot-loop swimmers hold their post: the leap lives in the
        // frames, not in travel.
        let mut dir = if self.swimmer { 0.0 } else { self.dir };
        if !self.swimmer && self.x <= self.bounds.0 {
            dir = 1.0;
        } else if !self.swimmer && self.x >= self.bounds.1 {
            dir = -1.0;
        }
        if self.attacking || self.phase != Phase::Alive {
            dir = 0.0;
        } else if noticed {
            dir = (lion.0 - self.x).signum();
        }
        if dir != 0.0 {
            self.dir = dir;
            self.facing = if dir < 0.0 { Facing::Left } else { Facing::Right };
        }

        // Authored acceleration toward the capped intent speed.
        let prev_x = self.x;
        self.vx = approach(self.vx, dir * self.cap, self.accel * dt);
        self.x = (self.x + self.vx * dt).clamp(self.bounds.0, self.bounds.1);
        self.moved += (self.x - prev_x).abs();

        // Vertical: only for creatures the script grounds (a CHECK_LN
        // walking state carries G>0; a G=0 script keeps its height).
        // A dying body obeys the `G` its own `A_DEAD` writes, not the one
        // its walk does (`SEP.MOV`: `G=0,70` against the 100 of `A_RUN`).
        let g = if self.phase == Phase::Dying && self.dead_gravity > 0.0 {
            self.dead_gravity
        } else {
            self.gravity
        };
        if g > 0.0 {
            // No `T` limit here: the y side of a state's `T` belongs to
            // its hop, and a dying body's parachute is the ART
            // (`sep_death`'s frames ARE the bird hanging under one), not a
            // speed the engine invents for the fall.
            self.vy = (self.vy + g * dt).min(MAX_FALL);
            let prev_y = self.y;
            if self.grounding.is_some() {
                match terrain.support(self.x, prev_y, STEP_TOL) {
                    Some((s, y)) => {
                        self.grounding = Some(s);
                        self.y = y;
                        self.vy = 0.0;
                    }
                    None => self.grounding = None,
                }
            }
            if self.grounding.is_none() {
                self.y += self.vy * dt;
                let landed = if self.vy > 0.0 {
                    terrain.surface_below_ignoring(self.x, prev_y - 0.01, self.y, self.left_ground)
                } else {
                    None
                };
                if let Some((s, y)) = landed {
                    self.y = y;
                    self.vy = 0.0;
                    self.grounding = Some(s);
                }
            }
        }
    }

    /// The state it is IN right now — the one its picture comes from,
    /// and the one the body law asks its SOLID word of, because the
    /// original's solidity follows the CURRENT state of the object
    /// (`ll_level.c::FUN_00053ae0`).
    pub fn active_anim(&self) -> usize {
        match self.phase {
            Phase::Dying => self.dead_anim.unwrap_or(self.run_anim),
            Phase::Hit => self.hit_anim.unwrap_or(self.run_anim),
            Phase::Alive if self.attacking => self.atk_anim.unwrap_or(self.run_anim),
            Phase::Alive => self.run_anim,
        }
    }
}

pub(crate) fn timeline_of(anim: &ObjectAnim) -> StateTimeline {
    StateTimeline {
        state: anim.state.clone(),
        sheet: String::new(),
        timeline: anim.timeline.iter().map(|(f, d, _)| (*f, *d)).collect(),
        // No art switches: no object script of this level writes one, so
        // `ObjectAnim` has no such field (census: `ll_cook`'s
        // `examples/art_switches.rs`).
        art: Vec::new(),
        commands: Vec::new(),
        moves: Vec::new(),
        // The state's own jump words, kept with the row numbers this
        // engine plays them at: what to do with them is the caller's,
        // and for a body that is walking or dying it is "these rows
        // again" — see `Tempo::LegacyLoopFrom`.
        loops: anim.loops.clone(),
        transitions: Vec::new(),
        atc: Vec::new(),
        // What this state says it sounds like, kept with the rows it is
        // asked from: which of them is heard is the caller's business.
        sound: anim.sound.clone(),
        time: anim.time,
        pull: Vec::new(),
    }
}

/// Wall-clock length of one playthrough of a time-fed state, at the
/// row-clock playback scale (this is also the attack state's lifetime,
/// keeping the state timer and the animation in lockstep).
pub(crate) fn anim_seconds(anim: &ObjectAnim) -> f32 {
    let total = anim.timeline.iter().map(|(_, d, _)| *d as f32 / 1000.0).sum::<f32>();
    if total <= 0.0 { FALLBACK_STATE_SECONDS } else { total / TIME_FEED_SCALE }
}

/// The seconds of a state at which a given row of its own timeline starts
/// to be drawn — the row clock `anim_seconds` and `advance_playback` run
/// art at, so anything measured this way lands on the same tick the frame
/// it describes appears.
fn row_clock(anim: &ObjectAnim, row: usize) -> f32 {
    anim.timeline
        .iter()
        .take(row)
        .map(|(_, d, _)| *d as f32)
        .sum::<f32>()
        / 1000.0
        / TIME_FEED_SCALE
}

/// The row of an armed state the same animal's own ART reaches on, in
/// seconds of that state: the `contact:` the cooker measured off the
/// packed frames — how far each row's pose sits from the pose the animal
/// stands in. `None` when the state names no such row (its art never
/// moves, or the bundle predates the measurement).
///
/// This is the eye's ruling of 2026-11-30, on the rhinoceros: its record
/// arms the blow on row 3 of its nine attack rows and lets go on row 7,
/// and its art comes DOWN through rows 3, 4 and 5 — the horn's tip is at
/// ground level, in the lion's legs, only at row 4. A blow spent at the
/// arming row reached the lion a tenth of a second before the animal had
/// finished its swing ("the rhino's damage arrives before its attack
/// art"). The record says WHEN A BLOW MAY LAND; the art says WHERE IT
/// LANDS, and the two are the same row only when the art says so.
fn art_opens(anim: &ObjectAnim) -> Option<f32> {
    let row = anim.contact?;
    (row < anim.timeline.len()).then(|| row_clock(anim, row))
}

/// The part of an animal's own attack state when its blow is OUT, in
/// seconds: the rows between its `ATC_ON` and `ATC_OFF`, added up on
/// the same row clock `anim_seconds` runs the state at, so the hit and
/// the art open and shut together. Every attacking animal on this level
/// writes the pair, and they are NOT the same fraction of the state —
/// `[A_ATAK]` of `PAJAKZ.MOV` arms at `-7,400,ATC_ON` and lets go only
/// at `-12,400,ATC_OFF`, its last row (rows 6…11 of 12), while
/// `[A_ATAK]` of `LICHA3.MOV` arms at `-4,400` of eight rows (3…7).
/// The spider bites at the END of its state and the louse two rows
/// before its own end; pretending otherwise bit the lion a whole wind-up
/// before the spider had drawn its fangs out.
fn strike_rows(anim: &ObjectAnim) -> Option<(f32, f32)> {
    let (from, to) = *anim.atc.first()?;
    let (start, end) = (row_clock(anim, from), row_clock(anim, to + 1));
    (end > start).then_some((start, end))
}

/// The sound a state asks for and WHEN: its `sample=` names a row of the
/// level's list and `smpauto` names the row of its own timeline that asks,
/// which is turned into seconds of the state exactly as [`strike_rows`]
/// turns the reach window — the same clock the state's art plays at. An
/// animal's states each write one such row (`SEP.MOV`'s `[A_ATAK]` puts
/// its word on the same row as its `ATC_ON`; its `[A_DOSTAL]` one row in)
/// so the first is the one: a state that wrote two would be asking twice,
/// and that is a lion's fight state, not an animal's.
///
/// Asked at exactly that row — with one exception, an animal's ATTACK
/// word: the level does not agree with itself, `[A_ATAK]` of `SEP.MOV`
/// and `LICHA3.MOV` write `smpauto` on the row that arms `ATC_ON`,
/// while `PAJAKZ.MOV` and `NOS.MOV` write it on their FIRST row, with
/// the bite armed at rows 6 and 3. As written the hiss runs through the
/// whole wind-up and the rhino grunts 0.3 s before anything can reach
/// the lion — and asked again, the ear called that a desync, not the
/// level's timing: an earlier build moved such asks to the bite
/// (`27b16b9`), was reverted to the record (`e34959a`), and the record
/// lost to the ear when the game was played (`2026-11-30`). An ATTACK
/// is now heard by [`ask_at_strike`]. HURT and death are reactions —
/// `[A_DOSTAL]` of `NOS.MOV` bellows from its first row, which IS the
/// tick the blow lands — and a machine asks its own question of its
/// own rows (`gadgets::Gadget::step`); both stay exactly as written,
/// which is why this is crate-visible.
pub(crate) fn ask_at(anim: Option<&ObjectAnim>) -> Option<(u32, f32)> {
    let anim = anim?;
    let (row, rows) = anim.sound.clone()?;
    let at = rows.first().copied().unwrap_or(0);
    let ms: f32 = anim.timeline.iter().take(at).map(|(_, d, _)| *d as f32).sum();
    Some((row, ms / 1000.0 / TIME_FEED_SCALE))
}

/// The word of an ATTACK, caught up to the moment its own animation
/// strikes: asked at the LATER of the row the level wrote and the row
/// that opens `ATC_ON`. A state that wrote its word at the bite
/// (`SEP.MOV`, `LICHA3.MOV`) is untouched; one that wrote no `ATC_ON`
/// asks as written — there is no authored strike to catch it. ENGINE
/// LAW, and the user asked for it plainly: the attack sound belongs to
/// the moment the attack animation attacks.
pub(crate) fn ask_at_strike(anim: &ObjectAnim) -> Option<(u32, f32)> {
    let (row, at) = ask_at(Some(anim))?;
    Some((row, strike_rows(anim).map_or(at, |(from, _)| at.max(from))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::{PHYS_DT, LION_CONTACT_DAMAGE};
    use ll_cook::manifest::{ObjectPhysics, PointI32};

    fn worm() -> PlacedObject {
        PlacedObject {
            kind: "LICHA".into(),
            pos: PointI32 { x: 120, y: 650 },
            raw: false,
            collision: Vec::new(),
            anims: vec![
                ObjectAnim {
                    state: "A_RUN".into(),
                    sheet: "licha_move".into(),
                    frame: 0,
                    mirrored: true, // authored "-n": stored facing left
                    // Real authored walk rows: 4 px per frame, BY_X.
                    timeline: (0..4).map(|i| (i as usize, 4, true)).collect(),
                    atc: Vec::new(),
                    contact: None,
                    // The level's own word for what this state sounds like; these
                    // fixtures are about the body, not the sound.
                    sound: None,
                    // The `time=` word is the box's own open-for; these fixtures are
                    // about the body. (The schema fixture pins it below.)
                    time: None,
                    loops: Vec::new(),
                    launch: Vec::new(),
                    by_x: true,
                    // As `LICHA3.MOV` writes it: the moving, biting and hurt
                    // states are `SEMI_SOLID`; the death is not.
                    solid: Some("SEMI_SOLID".into()),
                    gate: None,
                    transitions: vec![],
                    physics: None,
                },
                ObjectAnim {
                    state: "A_ATAK".into(),
                    sheet: "licha_attack".into(),
                    frame: 0,
                    mirrored: true,
                    // Real authored combat rows: 300 ms per frame, time-fed.
                    timeline: vec![(0, 300, true), (1, 300, true)],
                    atc: Vec::new(),
                    contact: None,
                    // The level's own word for what this state sounds like; these
                    // fixtures are about the body, not the sound.
                    sound: None,
                    // The `time=` word is the box's own open-for; these fixtures are
                    // about the body. (The schema fixture pins it below.)
                    time: None,
                    loops: Vec::new(),
                    launch: Vec::new(),
                    by_x: false,
                    // As `LICHA3.MOV` writes it: the moving, biting and hurt
                    // states are `SEMI_SOLID`; the death is not.
                    solid: Some("SEMI_SOLID".into()),
                    gate: None,
                    transitions: vec![],
                    physics: None,
                },
                ObjectAnim {
                    state: "A_DOSTAL".into(),
                    sheet: "licha_hit".into(),
                    frame: 0,
                    mirrored: true,
                    // The real `LICHA.MOV` reaction: six rows of 200 ms.
                    timeline: (0..6).map(|i| (i as usize, 200, true)).collect(),
                    atc: Vec::new(),
                    contact: None,
                    // The level's own word for what this state sounds like; these
                    // fixtures are about the body, not the sound.
                    sound: None,
                    // The `time=` word is the box's own open-for; these fixtures are
                    // about the body. (The schema fixture pins it below.)
                    time: None,
                    loops: Vec::new(),
                    launch: Vec::new(),
                    by_x: false,
                    // As `LICHA3.MOV` writes it: the moving, biting and hurt
                    // states are `SEMI_SOLID`; the death is not.
                    solid: Some("SEMI_SOLID".into()),
                    gate: None,
                    transitions: vec![],
                    physics: None,
                },
                ObjectAnim {
                    state: "A_DEAD".into(),
                    sheet: "licha_death".into(),
                    frame: 0,
                    mirrored: true,
                    // And its death: ten rows of 400 ms.
                    timeline: (0..10).map(|i| (i as usize, 400, true)).collect(),
                    atc: Vec::new(),
                    contact: None,
                    // The level's own word for what this state sounds like; these
                    // fixtures are about the body, not the sound.
                    sound: None,
                    // The `time=` word is the box's own open-for; these fixtures are
                    // about the body. (The schema fixture pins it below.)
                    time: None,
                    loops: Vec::new(),
                    launch: Vec::new(),
                    by_x: false,
                    solid: None,
                    gate: None,
                    transitions: vec![],
                    physics: None,
                },
            ],
            bounds: Some([100, 180]),
            scope: vec![20],
            damage: Some(15),
            energy: Some(20),
            power: None,
            sound: None,            physics: Some(ObjectPhysics {
                accel: [100.0, 0.0],
                cap: [40.0, 0.0],
                gravity: [0.0, 100.0],
            }),
            group: None,
            attached_to: None,
            plane: None,
            params: vec![],
        }
    }

    /// The rest frame's size — `(w, h)` is the picture the body and the
    /// foot line are read from: h = 31 → spawn foot = 681, the authored
    /// foot line.
    const FRAME: (i32, i32) = (32, 31);

    /// A bird's ledge above the path it overlooks, and the path.
    fn perch() -> Terrain {
        Terrain::from_polylines(
            &[
                vec![PointI32 { x: 280, y: 450 }, PointI32 { x: 460, y: 450 }],
                vec![PointI32 { x: 0, y: 690 }, PointI32 { x: 2000, y: 690 }],
            ],
            760.0,
        )
    }

    /// The level's bird as `ZWIERZ1.DES` writes it: perched on a ledge
    /// above the path, its `A_ATAK` arming its reach from its own rows
    /// (`SEP.MOV`: `-5,400,ATC_ON … -10,400,ATC_OFF`), and a notice box
    /// wide enough that the authored box alone would see a lion on the
    /// path under it — which is exactly what the line law answers.
    fn bird() -> PlacedObject {
        let mut o = worm();
        o.kind = "SEP".into();
        o.pos = PointI32 { x: 300, y: 419 }; // foot line at 450, on its perch
        o.bounds = Some([290, 440]);
        o.scope = vec![300];
        o.damage = Some(10);
        o.energy = Some(40);
        o.anims[1].timeline = (0..12).map(|i| (i as usize, 400, true)).collect();
        o.anims[1].atc = vec![(4, 9)];
        // `SEP.MOV`'s `[A_DEAD]` verbatim — `G=0,70`, eight rows that each
        // write `F 0,-70`, and a last row that says `GOTO_REL -3`: the
        // only animal death record on this level with an `F` word of its
        // own (the level saying this body is not standing any more) and
        // the only one that says which rows to repeat while it falls.
        o.anims[3].timeline = vec![
            (0, 100, true),
            (0, 500, true),
            (1, 600, true),
            (2, 600, true),
            (3, 600, true),
            (4, 600, true),
            (5, 600, true),
            (6, 600, true),
            (7, 500, true),
            (7, 100, true),
            (8, 400, true),
            (9, 400, true),
            (10, 400, true),
            (11, 400, true),
        ];
        o.anims[3].loops = vec![(13, 10)];
        o.anims[3].physics = Some(ObjectPhysics {
            accel: [0.0, 0.0],
            cap: [20.0, 30.0],
            gravity: [0.0, 70.0],
        });
        o.anims[3].launch = (1..=8).map(|r| (r, 0.0, -70.0)).collect();
        o
    }

    /// A lion walking the path UNDER the perch is not a target at all:
    /// the bird's body cannot reach him, and an egg let go from the
    /// perch lands on the perch — so it neither throws at him nor leaves
    /// its perch for him. ENGINE LAW, and the level's geometry is the
    /// whole reason — see `throw_reach_covers`. Measured as "the lion
    /// under the perch changes nothing about the bird": the same bird
    /// with a lion far away walks the same path, tick for tick.
    #[test]
    fn a_lion_under_the_perch_is_no_target_at_all() {
        let terrain = perch();
        let obj = bird();
        let mut under = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        let mut away = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        under.carries_thrown_body();
        away.carries_thrown_body();
        assert!(under.y < 500.0, "it stands on its perch, above the path");

        for _ in 0..600 {
            under.step(PHYS_DT, &terrain, (330.0, 690.0), true, 760.0);
            away.step(PHYS_DT, &terrain, (1900.0, 690.0), true, 760.0);
            assert_eq!(
                (under.x, under.y, under.dir),
                (away.x, away.y, away.dir),
                "a lion under the perch moves the bird no more than no lion at all"
            );
            assert!(!under.attacking, "…and no gesture at a lion it cannot reach");
            assert!(!under.throw_due(), "…and no body let go");
        }
    }

    /// A lion standing on the perch WITH the bird, out of the body's
    /// reach but inside the arm's, is met with the body the record
    /// carries — let go at the row the animal's own reach opens on.
    #[test]
    fn an_animal_that_carries_a_body_throws_it_along_its_own_perch() {
        let terrain = perch();
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        c.carries_thrown_body();
        let target = c.x + 120.0;

        let mut at = -1.0;
        for _ in 0..600 {
            c.step(PHYS_DT, &terrain, (target, 450.0), true, 760.0);
            if c.throw_due() {
                at = c.attack_len - c.attack_timer;
                break;
            }
        }
        assert!(at >= 0.0, "the bird throws at the lion standing with it");
        assert!(c.attacking, "and the throw runs inside its own attack state");
        assert_eq!(c.facing, Facing::Right, "turned to face what it threw at");
        // `ATC_ON` is row 5 of the twelve it writes: 4 rows of 400 ms,
        // at the row-clock feed every other object state runs at.
        let authored = 4.0 * 400.0 / 1000.0 / TIME_FEED_SCALE;
        assert!(
            (at - authored).abs() < 2.0 * PHYS_DT,
            "let go at the row its reach opens on: {at:.3} s, not {authored:.3} s"
        );
        assert!(!c.throw_due(), "one body per gesture");
    }

    /// A lion in the middle of a jump is not a throw target until he
    /// LANDS — the playability law of `throw_reach_covers`. The player
    /// jumping up onto a terrace had the bird committed the moment his
    /// head crossed the ledge edge, an egg on its way to a lion who
    /// only meant to arrive and often fell back off. Same coordinates,
    /// both answers: in the air the bird never moves, standing the
    /// very same lion IS met.
    #[test]
    fn a_lion_in_the_air_waits_for_his_landing_to_be_a_target() {
        let terrain = perch();
        let obj = bird();
        // A spot the bird's arm reaches with a clear line: standing
        // there is a target in every way the landing law does not ask.
        let target = (150.0, 690.0);

        let mut air = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        air.carries_thrown_body();
        let mut landed = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        landed.carries_thrown_body();

        let mut at = -1.0;
        for _ in 0..600 {
            air.step(PHYS_DT, &terrain, target, false, 760.0);
            landed.step(PHYS_DT, &terrain, target, true, 760.0);
            assert!(!air.attacking, "no gesture at a lion in the air");
            assert!(!air.throw_due(), "…and no body let go to him");
            if landed.throw_due() {
                at = landed.attack_len - landed.attack_timer;
            }
        }
        assert!(at >= 0.0, "the same lion standing is the target");
    }

    /// The aim of a throw is taken when the attack BEGINS, not when the
    /// hand opens: the lion who walked through the wind-up is NOT the
    /// lion the egg is aimed at (the user, 2026-11-30: "targeting for
    /// distance attack should be done on begining of animation, not
    /// same way like mlee attacks"). What the player sees starting is
    /// what gets let go, and the flight leaves him the rest of the time.
    #[test]
    fn a_throwing_animal_aims_where_the_lion_was_when_the_gesture_began() {
        let terrain = perch();
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        c.carries_thrown_body();
        let mut moved = c.x + 120.0;
        loop {
            c.step(PHYS_DT, &terrain, (moved, 450.0), true, 760.0);
            if c.attacking {
                break;
            }
        }
        let aimed = c.throw_aim();
        assert_eq!(aimed.1, 450.0 - LION_MID, "at his middle, not his feet");
        // The lion walks on, a long way, while the gesture runs — and
        // the gesture still lets go of what it carries, at the point it
        // began with.
        let mut threw = false;
        for _ in 0..120 {
            moved += 8.0;
            c.step(PHYS_DT, &terrain, (moved, 450.0), true, 760.0);
            if c.throw_due() {
                threw = true;
                break;
            }
        }
        assert!(threw, "the gesture still throws what it was carrying");
        assert_eq!(
            c.throw_aim(),
            aimed,
            "aimed where he STOOD when it began, not where he got to"
        );
        assert!(
            moved > aimed.0 + 100.0,
            "and by now he is far down the ledge: {moved} vs {aimed:?}"
        );
    }

    /// A lion standing next to the animal is met by the animal: its
    /// authored window, its body, its bite — not by what it carries.
    #[test]
    fn an_animal_beside_the_lion_bites_and_does_not_throw() {
        let terrain = perch();
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        c.carries_thrown_body();
        let mut attacked = false;
        for _ in 0..600 {
            // Level with it, inside the reach its body arms.
            c.step(PHYS_DT, &terrain, (c.x + 20.0, c.y), true, 760.0);
            attacked |= c.attacking;
            assert!(!c.throw_due(), "the body answers what the body reaches");
        }
        assert!(attacked, "and it does answer");
    }

    /// The line between the two answers is the animal's own reach, not
    /// the 40 px of the class box: a lion at arm's length — a body
    /// width and a lunge away, well past what an animal with nothing to
    /// throw strikes at — is met by the animal, and the body it carries
    /// stays in its hand. A step past that line and the same animal
    /// answers with the body. ENGINE LAW (`MELEE_REACH`), read off
    /// `sep_attack`, whose rows lean the whole bird forward past its own
    /// anchor; one box decides and lands the blow, so an animal never
    /// declines to hit what it could hit.
    #[test]
    fn an_animal_meets_what_it_can_reach_and_throws_at_what_it_cannot() {
        let terrain = perch();
        let obj = bird();
        let reach = {
            let c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
            c.half_w + MELEE_REACH
        };

        let mut close = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        close.carries_thrown_body();
        let mut past = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        past.carries_thrown_body();

        let (mut close_attacked, mut threw, mut past_threw) = (false, false, false);
        for _ in 0..900 {
            close.step(PHYS_DT, &terrain, (close.x + reach - 6.0, close.y), true, 760.0);
            close_attacked |= close.attacking;
            threw |= close.throw_due();
            past.step(PHYS_DT, &terrain, (past.x + reach + 24.0, past.y), true, 760.0);
            past_threw |= past.throw_due();
        }
        assert!(close_attacked, "at arm's length: its own rows answer");
        assert!(!threw, "…and nothing is let go at a lion it could reach");
        assert!(past_threw, "one step past that line: the body it carries");
    }

    /// Nothing throws what it was not given: the same bird, with no
    /// ammunition line in its record, walks its ledge.
    #[test]
    fn an_animal_without_ammunition_never_throws() {
        let terrain = perch();
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        for _ in 0..600 {
            c.step(PHYS_DT, &terrain, (c.x + 120.0, 450.0), true, 760.0);
            assert!(!c.throw_due());
        }
    }

    #[test]
    fn pacing_rows_hold_the_last_frame_never_an_index() {
        // The authored fish shape: art rows then a trailing
        // `0,4400,GOTO 2` rest. During the hold the actor keeps
        // drawing the last real frame — nothing indexes frame usize::MAX.
        let mut obj = worm();
        obj.anims[0].by_x = false;
        obj.anims[0].timeline =
            vec![(0, 100, true), (1, 100, true), (NO_ART_FRAME, 4400, false)];
        let mut c = Creature::from_placed(0, &obj, FRAME).unwrap();
        // 40 fixed steps = 1/3 s of wall clock → row-clock feed 4/3 s:
        // deep inside the authored hold (past the 0.2 s of art rows).
        for _ in 0..40 {
            c.advance_playback(&obj, PHYS_DT);
        }
        let (_, frame, _) = c.current_frame(&obj);
        assert_eq!(frame, 1, "the hold draws the last real frame (surface ring)");
        // A leading pacing row must not become the rest pose either.
        obj.anims[0].timeline = vec![(NO_ART_FRAME, 100, false), (3, 100, false)];
        assert_eq!(rest_frame(&obj), 3, "rest pose skips pacing rows");
    }

    fn flat() -> Terrain {
        // The real ZARIA start ground sits at y≈681 for these placements
        // (`pos.y + rest-frame height`): spawn exactly on the surface.
        Terrain::from_polylines(
            &[vec![PointI32 { x: 0, y: 681 }, PointI32 { x: 900, y: 681 }]],
            700.0,
        )
    }

    fn spawn() -> Creature {
        Creature::from_placed(0, &worm(), FRAME).expect("worm is an actor")
    }

    #[test]
    fn lands_on_the_terrain_and_patrols_inside_its_bounds() {
        let mut c = spawn();
        let terrain = flat();
        let mut xs = vec![c.x];
        for _ in 0..600 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
            xs.push(c.x);
            assert!(c.y <= 681.0 + 0.01, "never sinks through the floor");
        }
        // Spawned right on the surface: it stays attached to it.
        assert!((c.y - 681.0).abs() < 0.01);
        assert!(c.x >= 100.0 - 0.01 && c.x <= 180.0 + 0.01, "stays in bounds: {}", c.x);
        assert!(xs.windows(2).any(|w| w[1] > w[0]), "turns around at the near bound");
    }

    #[test]
    fn chases_the_lion_once_inside_scope() {
        // scope=100 (like PAJAK): notice range wider than the attack
        // box, so a lion 50 px away is chased, not fought yet.
        let wide = PlacedObject { scope: vec![100], ..worm() };
        let mut c = Creature::from_placed(0, &wide, FRAME).unwrap();
        let terrain = flat();
        for _ in 0..120 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0); // settle + patrol left
        }
        let before = c.x;
        let lion = (before + 50.0, 680.0);
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
        }
        assert!(c.x > before, "chases toward the lion ({before} -> {})", c.x);
    }

    /// The rhinoceros' authored notice box is `[40, 150]`: a hundred and
    /// fifty px up and down, forty px along the path — and forty px is
    /// inside the box it strikes with (`ATTACK_BOX`), so read literally
    /// it first notices a lion that is already hitting it. The
    /// `accel: (180, 0)` its `A_RUN` carries, the hardest start of any
    /// animal on the level, is never asked to do anything: a lion
    /// walking at 180 px/s spends that forty px in a fifth of a second,
    /// while the rhino's own horn comes out 1.2 s into its attack (rows
    /// 3…7 of nine 400 ms rows). The engine floors the sideways half of
    /// the box at the record's OWN other number — see `RHINO_NOTICE_PX`
    /// — because a rhino is meant to be seen coming.
    #[test]
    fn a_rhino_notices_a_lion_the_other_end_of_its_strip_away() {
        let mut nos = worm();
        nos.kind = "NOSOROG".into();
        // The authored `scope=`, unchanged. The strip is wider here
        // than `NOS.MOV` writes only because `flat()`'s ground is.
        nos.bounds = Some([100, 400]);
        nos.scope = vec![40, 150];
        let terrain = flat();
        let mut c = Creature::from_placed(0, &nos, FRAME).expect("the rhino is an actor");
        let from = c.x;
        let lion = (from + 110.0, 680.0);
        for _ in 0..120 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
        }
        assert!(
            c.x > from + 20.0,
            "a lion 110 px along the ledge is met, not waited for: {from} → {}",
            c.x
        );
        assert_eq!(c.facing, Facing::Right, "and it turned to face him");

        // The floor is the rhino's, not a general widening: the same
        // box written for a lizard, started the same way, at the same
        // lion, does not set out along the ledge.
        let mut obj = worm();
        obj.bounds = Some([100, 400]);
        obj.scope = vec![40, 150];
        let mut lizard = Creature::from_placed(0, &obj, FRAME).expect("the lizard is an actor");
        let stood = lizard.x;
        for _ in 0..120 {
            lizard.step(PHYS_DT, &terrain, (stood + 110.0, 680.0), true, 700.0);
        }
        assert!(
            lizard.x < c.x - 20.0,
            "a lizard keeps its own forty: {stood} → {} while the rhino \
             reached {}",
            lizard.x,
            c.x
        );

        // And it is a floor, not a ceiling: a record that already asks
        // for more keeps the more.
        let wide = PlacedObject {
            scope: vec![300, 150],
            ..nos.clone()
        };
        let mut wide = Creature::from_placed(0, &wide, FRAME).expect("the rhino is an actor");
        let stood = wide.x;
        for _ in 0..120 {
            wide.step(PHYS_DT, &terrain, (stood + 250.0, 680.0), true, 700.0);
        }
        assert!(
            wide.x > stood + 20.0,
            "an authored range wider than the floor is kept: {stood} → {}",
            wide.x
        );
    }

    #[test]
    fn attacks_when_the_lion_steps_into_the_box_then_ends() {
        let obj = worm();
        let mut c = spawn();
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        c.step(PHYS_DT, &terrain, lion, true, 700.0);
        assert!(c.attacking, "inside the danger box: attack");

        let anim_i = c.current_frame(&obj).0;
        assert_eq!(obj.anims[anim_i].state, "A_ATAK", "attack state drives the art");

        // The lion stays in the box: the attack is time-bounded (its
        // authored durations) and ends before any re-trigger.
        let mut ended = false;
        for _ in 0..(600 + 30) {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
            ended |= !c.attacking;
            if ended {
                break;
            }
        }
        assert!(ended, "the attack state is time-bounded");
    }

    /// One started attack puts ONE blow on the lion — the law
    /// `hit_by_lion` keeps for his swings, this way round. His own
    /// grace was the only thing standing between two bites of the
    /// SAME attack: this level's spiders and bird carry strike windows
    /// longer than his reaction, so the same attack landed on him
    /// again the moment that grace ended ("spiders and sep can do
    /// double hit", the user, 2026-11-30). The bite is spent when it
    /// LANDS — a window wholly swallowed by his grace spends nothing,
    /// exactly like the per-swing id it mirrors.
    #[test]
    fn one_started_attack_puts_one_blow_on_the_lion() {
        let mut c = spawn();
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        c.step(PHYS_DT, &terrain, lion, true, 700.0);
        assert!(c.attacking, "inside the danger box: attack");
        assert!(!c.lion_bitten(), "a started attack may put its blow out");

        // The first landing spends it. The rest of that window, with
        // the lion STILL in the box, has no second one.
        c.note_lion_bite();
        let mut still_open = true;
        while still_open {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
            still_open = c.attacking;
            if still_open {
                assert!(c.lion_bitten(), "one attack, one blow — the window is not a clock");
            }
        }
        // A NEW attack asks again: its blow comes armed.
        let mut next = false;
        for _ in 0..1_200 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
            if c.attacking {
                next = !c.lion_bitten();
                break;
            }
        }
        assert!(next, "the next attack re-arms the blow");
    }

    /// …and an animal whose record writes `damage=` but carries no
    /// attack state — every `RYBA` in this level's lake — has no rows
    /// at all to spend its bite in. Its body is what meets the lion;
    /// the lion's own grace after a hit is what keeps that to one bite
    /// per touch. ENGINE LAW, named in `Creature::bites_on_contact`.
    #[test]
    fn an_animal_with_no_attack_rows_bites_with_its_body() {
        let mut fish = worm();
        fish.kind = "RYBA".into();
        fish.anims.retain(|a| a.state != "A_ATAK");
        fish.damage = Some(20);
        let c = Creature::from_placed(0, &fish, FRAME).expect("a fish is an actor");
        assert_eq!(c.attack_damage(), 20.0, "the authored bite is loaded");
        assert!(
            c.bites_on_contact(),
            "and its body is the only thing that can pay it"
        );

        // The worm that DOES have `A_ATAK` is not met that way: its
        // bite belongs to the strike of its rows, and the rows say when
        // the body counts.
        let mut w = spawn();
        let terrain = flat();
        for _ in 0..60 {
            w.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        assert!(!w.bites_on_contact(), "rows exist, so the rows decide");
        w.step(PHYS_DT, &terrain, (w.x + 30.0, 680.0), true, 700.0);
        assert!(w.attacking, "its own state answers the lion");
        assert!(
            !w.striking() && !w.bites_on_contact(),
            "and its wind-up bites nobody — that is the old rule, kept"
        );
    }

    /// The notice range this level authors (`scope=40`) is smaller than
    /// the reach that starts a swing, so an animal can be biting a lion
    /// it has not noticed — and then its rows played facing wherever its
    /// patrol happened to be going: art turned away from the creature
    /// whose energy it was taking. The first row of its own attack state
    /// aims it, and `current_frame` is what the draw reads.
    #[test]
    fn its_attack_turns_to_face_the_lion_it_is_biting() {
        let narrow = PlacedObject {
            scope: vec![10],
            ..worm()
        };
        let mut c = Creature::from_placed(0, &narrow, FRAME).expect("worm is an actor");
        let terrain = flat();
        for _ in 0..400 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
            if c.facing == Facing::Left {
                break;
            }
        }
        assert_eq!(c.facing, Facing::Left, "its patrol is walking left");
        // Just outside the notice range, inside the reach.
        let lion = (c.x + 24.0, c.y);
        c.step(PHYS_DT, &terrain, lion, true, 700.0);
        assert!(c.attacking, "the reach still starts the attack");
        assert_eq!(c.facing, Facing::Right, "and the attack aims at him");
        let (_, _, mirrored) = c.current_frame(&narrow);
        assert!(mirrored, "the attack art is drawn facing him");
    }

    #[test]
    fn its_bite_is_out_at_the_strike_of_its_rows_not_the_first_one() {
        // Startup, active, recovery: the shape every 2D action game
        // gives an attack, and this engine's law ONLY for a state that
        // arms no window of its own — which this fixture does not
        // (see `STRIKE_START`, and `its_bite_is_open_where_its_own_rows
        // _arm_it` for an animal whose rows do arm one). A touch during
        // the wind-up or the pull-back is an animal standing with its
        // mouth open.
        let mut c = spawn();
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        c.step(PHYS_DT, &terrain, lion, true, 700.0);
        assert!(c.attacking, "inside the danger box: the state is up");
        assert!(!c.striking(), "its first row is the wind-up");

        let mut bit = false;
        for _ in 0..17 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
            bit |= c.striking();
        }
        assert!(bit, "the middle of the state is the blow");
        assert!(c.attacking, "and the state is still running");
        assert!(!c.striking(), "its last rows are the pull-back");
    }

    #[test]
    fn its_bite_is_open_where_its_own_rows_arm_it() {
        // The spider's `[A_ATAK]` (`PAJAKZ.MOV`): twelve rows of 400 ms,
        // the bite armed at `-7,400,ATC_ON` and let go at
        // `-12,400,ATC_OFF`, its last row. The rows play at the ÷4 row
        // clock their art plays at, so the hit is out 0.60 s into a
        // 1.20 s state — the whole last half of it, which is where the
        // web draws its fangs. The shape this engine guessed instead
        // (0.4…0.8) opened the hit at 0.48 s, before the art was out,
        // and shut it at 0.96 s, while the spider's bite was still in
        // the air. That is the desync: the lion was hurt first and saw
        // the attack afterwards.
        let mut spider = worm();
        spider.kind = "PAJAK".into();
        spider.anims[1].sheet = "pajak_0002".into();
        spider.anims[1].timeline = (0..12).map(|i| (i as usize, 400, true)).collect();
        spider.anims[1].atc = vec![(6, 11)];
        let mut c = Creature::from_placed(0, &spider, FRAME).expect("the spider is an actor");
        assert_eq!(
            c.strike_at,
            Some((0.6, 1.2)),
            "rows 6…11 of twelve, in the seconds its own state runs them"
        );

        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        c.step(PHYS_DT, &terrain, lion, true, 700.0);
        assert!(c.attacking, "inside its reach: the state is up");

        for _ in 0..66 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
        }
        assert!(
            c.attacking && !c.striking(),
            "0.55 s in: the old shape would have bitten here, and the \
             spider has not armed a blow yet"
        );
        for _ in 0..8 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
        }
        assert!(
            c.striking(),
            "0.62 s in: its `ATC_ON` row is reached, the art has its fangs \
             out, and only now does the hit land"
        );
    }

    /// What an animal sounds like is its state's own word: `sample=` names
    /// a row of the level's list and `smpauto` on one of the state's rows
    /// says WHERE in the state it is asked. The level's animals do not
    /// agree with each other: `[A_ATAK]` of `SEP.MOV` writes the word on
    /// the same row that arms `ATC_ON`, while `PAJAKZ.MOV` writes it on
    /// its first row a whole wind-up before its bite. Both are the level,
    /// and one state asks once.
    #[test]
    fn an_animal_asks_for_its_sound_at_the_row_its_own_state_writes() {
        let mut sep = worm();
        sep.kind = "SEP".into();
        sep.anims[1].timeline = (0..12).map(|i| (i as usize, 400, true)).collect();
        sep.anims[1].atc = vec![(4, 9)];
        sep.anims[1].sound = Some((21, vec![4]));
        let mut c = Creature::from_placed(0, &sep, FRAME).expect("the vulture is an actor");
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        let mut asked = Vec::new();
        for tick in 0..120_u32 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
            if let Some(row) = c.just_asked() {
                asked.push((tick, row));
            }
        }
        assert_eq!(asked.len(), 1, "one state, one ask — not one per tick");
        let (tick, row) = asked[0];
        assert_eq!(row, 21, "row 21 is `sepat`, the row its header names");
        let at = f64::from(tick) * f64::from(PHYS_DT);
        assert!(
            (0.4..0.55).contains(&at),
            "asked from the fifth of twelve 400 ms rows, the row its own \
             `ATC_ON` arms: tick {tick} is {at:.2} s in"
        );
    }

    /// …and the case the ear was asked about, twice. `PAJAKZ.MOV` writes
    /// `smpauto` on its FIRST row and arms its bite at row 6, so taken
    /// as written the hiss runs through the whole wind-up. Asked whether
    /// the record outranks the moment, the ear answered NO
    /// (2026-11-30): the ATTACK word is asked at the LATER of the row
    /// written and the row that opens the reach — heard exactly as the
    /// spider strikes, riding its own animation. The BITE stays at row
    /// 6 (`strike_rows`), and now the word rides it.
    #[test]
    fn an_ask_written_before_its_bite_is_caught_up_to_the_bite() {
        let mut spider = worm();
        spider.kind = "PAJAK".into();
        spider.anims[1].timeline = (0..12).map(|i| (i as usize, 400, true)).collect();
        spider.anims[1].atc = vec![(6, 11)];
        spider.anims[1].sound = Some((15, vec![0]));
        let mut c = Creature::from_placed(0, &spider, FRAME).expect("the spider is an actor");
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        let mut asked = Vec::new();
        let mut bite_at = None;
        for tick in 0..120_u32 {
            c.step(PHYS_DT, &terrain, lion, true, 700.0);
            if let Some(row) = c.just_asked() {
                asked.push((tick, row));
            }
            if c.striking() && bite_at.is_none() {
                bite_at = Some(tick);
            }
        }
        assert_eq!(asked.len(), 1, "one attack, one ask");
        let (tick, row) = asked[0];
        assert_eq!(row, 15, "`pajakat`, the row its `[A_ATAK]` names");
        let bite = bite_at.expect("the spider does bite, at its own rows");
        assert_eq!(
            tick, bite,
            "the hiss is caught up to the strike: asked at tick {tick}, the \
             very tick the bite opens at — not a whole wind-up early"
        );
    }

    /// The other half of the census: being hit and dying are SEPARATE
    /// states with separate rows. `[A_DOSTAL] sample=11` of `NOS.MOV` is
    /// asked from its first row — the rhino bellows as soon as the blow
    /// lands — and its `[A_DEAD] sample=23` four rows into dying. Before
    /// this, being hit made no sound at all: the level had said so in
    /// 1993 and nothing read it.
    #[test]
    fn being_hit_has_its_own_state_and_its_own_sound() {
        let mut nos = worm();
        nos.kind = "NOSOROG".into();
        nos.anims[2].timeline = (0..11).map(|i| (i as usize, 400, true)).collect();
        nos.anims[2].sound = Some((11, vec![0]));
        nos.anims[3].timeline = (0..17).map(|i| (i as usize, 400, true)).collect();
        nos.anims[3].sound = Some((23, vec![4]));
        let mut c = Creature::from_placed(0, &nos, FRAME).expect("the rhino is an actor");
        let terrain = flat();
        let far = (c.x + 400.0, c.y);
        c.hit_by_lion(1, 5.0);
        assert_eq!(c.phase(), Phase::Hit);
        c.step(PHYS_DT, &terrain, far, true, 700.0);
        assert_eq!(c.just_asked(), Some(11), "asked on the first row of being hit");
        assert_eq!(c.just_asked(), None, "once");
        // Its last life: the death state asks its own row, four in.
        // A window stands between the blows — exactly the reaction's
        // own rows, blink and immunity together (the lion's law too,
        // `Lion::hit_from`): step it out, and the second swing reaches.
        while c.blinking() {
            c.step(PHYS_DT, &terrain, far, true, 700.0);
        }
        assert!(c.hit_by_lion(2, 1_000.0), "the window is over: it lands");
        assert_eq!(c.phase(), Phase::Dying);
        let mut asked = None;
        for tick in 0..60_u32 {
            c.step(PHYS_DT, &terrain, far, true, 700.0);
            if let Some(row) = c.just_asked() {
                assert!(asked.is_none(), "one ask per state");
                asked = Some((tick, row));
            }
        }
        let (tick, row) = asked.expect("its death asks too");
        assert_eq!(row, 23, "`nosode`, the row its `[A_DEAD]` names");
        let at = f64::from(tick) * f64::from(PHYS_DT);
        assert!((0.4..0.55).contains(&at), "four rows of 400 ms in: {at:.2} s");
    }

    /// An animal the level gave no `sample=` to is silent, and that is the
    /// level's silence: ZARIA.01's `SEP.MOV` writes no `A_DEAD` sound at
    /// all, so its vultures die without a sound while a rhino roars.
    #[test]
    fn an_animal_the_level_says_nothing_about_makes_nothing() {
        let mut sep = worm();
        sep.kind = "SEP".into();
        sep.anims[3].timeline = (0..17).map(|i| (i as usize, 400, true)).collect();
        sep.anims[3].sound = None;
        let mut c = Creature::from_placed(0, &sep, FRAME).expect("the vulture is an actor");
        let terrain = flat();
        c.hit_by_lion(1, 1_000.0);
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (c.x + 400.0, c.y), true, 700.0);
            assert_eq!(c.just_asked(), None, "no word, no sound");
        }
    }

    #[test]
    fn mirror_flag_tracks_facing_against_the_authored_sign() {
        let obj = worm();
        let mut c = spawn();
        let terrain = flat();
        c.advance_playback(&obj, 0.05);
        let (_, _, mirrored_left) = c.current_frame(&obj);
        assert!(!mirrored_left, "'-n' art is the natural left-facing pose: draws unflipped left");
        for _ in 0..300 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0); // hit the bound, turn right
        }
        assert_eq!(c.facing, Facing::Right);
        let (_, _, mirrored_right) = c.current_frame(&obj);
        assert!(mirrored_right, "facing right flips it");
    }

    #[test]
    fn walk_animation_is_fed_by_distance_not_time() {
        let obj = worm();
        let mut c = spawn();
        // Time passes but nothing moved: a BY_X state holds its pose
        // (this is what made worms buzz at 36 ms/cycles before).
        for _ in 0..10 {
            c.advance_playback(&obj, 1.0);
        }
        assert_eq!(c.current_frame(&obj).1, 0, "a standing creature holds its pose");
        // The travelled-px accumulator drives the frames: 4 px each,
        // 12 px lands on the fourth entry.
        c.moved = 12.0;
        c.advance_playback(&obj, 0.0);
        assert_eq!(c.current_frame(&obj).1, 3);
        // And the physics step accumulates travel into it.
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        assert!(c.moved > 4.0, "steps accumulate travelled px");
    }

    #[test]
    fn zero_gravity_scripts_keep_their_authored_height() {
        let obj = PlacedObject {
            physics: Some(ObjectPhysics { accel: [100.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 0.0] }),
            ..worm()
        };
        let mut c = Creature::from_placed(0, &obj, FRAME).unwrap();
        let terrain = flat();
        for _ in 0..300 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        assert!((c.y - 681.0).abs() < 0.01, "G=0 means no falling");
    }

    #[test]
    fn statics_and_props_are_not_actors() {
        let statics = [
            PlacedObject { bounds: None, ..worm() },
            PlacedObject { physics: None, ..worm() },
            PlacedObject { raw: true, ..worm() },
        ];
        for o in &statics {
            assert!(!is_actor(o));
            assert!(Creature::from_placed(0, o, FRAME).is_none());
        }
    }

    /// The placement's authored `energy=` is the animal's life (the
    /// reference's PR-551 read: the class property reader applies these
    /// values), and the `*_hit` / `*_death` sheets its `.MOV` carries
    /// are what it plays when the lion's blow lands.
    #[test]
    fn a_worm_takes_two_blow_and_then_its_own_death() {
        let mut c = Creature::from_placed(0, &worm(), FRAME).expect("worm is an actor");
        assert_eq!(c.hp(), 20.0, "authored energy= is its life");
        assert_eq!(c.attack_damage(), 15.0, "and authored damage= is its bite");
        // A worm (authored life 20) cannot take the lion's whole 35;
        // the tougher animals the level places — the rhino at 60 — can.
        c.hit_by_lion(7, 5.0);
        assert_eq!(c.phase(), Phase::Hit, "its `A_DOSTAL` answers the blow");
        assert_eq!(c.hp(), 15.0);
        // One swing, one hit: the same attack id cannot strike twice.
        c.hit_by_lion(7, LION_CONTACT_DAMAGE);
        assert_eq!(c.hp(), 15.0);
        assert!(c.blinking(), "the body blinks through its whole window");
        // …and neither can the next swing, until the window its first
        // blow armed has run — the reaction's own rows, the lion's law.
        c.hit_by_lion(8, LION_CONTACT_DAMAGE);
        assert_eq!(c.hp(), 15.0, "the second swing is kept off by the window");
        let terrain = flat();
        let far = (c.x + 400.0, c.y);
        while c.blinking() {
            c.step(PHYS_DT, &terrain, far, true, 700.0);
        }
        assert!(!c.blinking(), "the blink is the whole window, and ends with it");
        c.hit_by_lion(8, LION_CONTACT_DAMAGE);
        assert_eq!(c.phase(), Phase::Dying, "out of life: its `A_DEAD` plays");
        assert!(!c.dying_finished(), "and it plays to the end of its rows");
        // …and a dying body does not blink on top of its own death art:
        // the `A_DEAD` rows ARE the answer to the blow that ended it (the
        // user, 2026-12-01: "death animation should cancel blinking in
        // context of creatures"). The window it armed still runs —
        // nothing else is asked of a body that is going out.
        assert!(!c.blinking(), "the death art is shown whole, no blink over it");
        assert!(
            !c.hit_by_lion(9, LION_CONTACT_DAMAGE),
            "and the killing blow's window still keeps the next one off"
        );
    }

    /// The rows a dying body repeats are the rows its own death names.
    /// `[A_DEAD]` of `SEP.MOV` ends its last row `-12,400,GOTO_REL -3`,
    /// and the cook keeps that word (`ObjectAnim::loops`): the body plays
    /// its standing and tumbling rows once, on the way in, and after
    /// that only the rows of the bird hanging under its parachute.
    /// Cycling the whole row list instead is what sent the level's bird
    /// back onto its feet, mid-air, while it was still falling.
    #[test]
    fn a_dying_body_repeats_the_rows_its_own_death_asks_for() {
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        let terrain = flat();
        let far = (c.x + 400.0, c.y);
        for id in 1..=3 {
            // The next swing waits out the hurt window the last blow
            // armed — the reaction's own rows, both sides of a hit.
            // The last blow is not stepped: its death rows are
            // measured from their first tick.
            if id > 1 {
                while c.blinking() {
                    c.step(PHYS_DT, &terrain, far, true, 700.0);
                }
            }
            c.hit_by_lion(id, LION_CONTACT_DAMAGE);
        }
        assert_eq!(c.phase(), Phase::Dying);

        // Rows 10..13 of the fixture are the authored rows the jump word
        // names back to; the frames they draw are the last four of the
        // sheet — the parachute — and rows 0..9 are the way in.
        let (mut way_in, mut after) = (Vec::new(), Vec::new());
        let mut clock = 0.0;
        while clock < 4.0 {
            c.advance_playback(&obj, PHYS_DT);
            let frame = c.current_frame(&obj).1;
            if clock < 1.8 {
                way_in.push(frame);
            } else {
                after.push(frame);
            }
            clock += PHYS_DT;
        }
        assert!(
            way_in.contains(&0) && way_in.contains(&7),
            "the way in plays the opening rows once: {way_in:?}"
        );
        assert!(
            after.iter().all(|f| *f >= 8),
            "and those rows do not come back: {after:?}"
        );
        assert!(
            after.contains(&11) && after.contains(&8),
            "the rows it asked for cycle, in order: {after:?}"
        );
    }

    /// A body that is already dying falls: the level's pits do not send it
    /// back to its post. ENGINE LAW, and the bird's own `A_DEAD` is what
    /// asks for it — `sep.mov`'s death rows carry `F 0,-70` at
    /// `G=0,70`, the record of a body let go of the perch, and the art is
    /// the animal under a parachute. An animal that has run out of life
    /// has no post to return to: it leaves the level, and until then the
    /// player is allowed to watch it go.
    #[test]
    fn a_dead_body_falls_out_of_the_level_instead_of_returning_to_its_post() {
        // A perch with nothing under it: the level's bird dies on a ledge
        // whose ground line stops before the path under it does, and the
        // two do not meet over most of the bird's own bounds.
        let terrain = Terrain::from_polylines(
            &[vec![PointI32 { x: 280, y: 450 }, PointI32 { x: 400, y: 450 }]],
            700.0,
        );
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        let perch_y = c.y;
        for _ in 0..120 {
            c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, 700.0);
        }
        assert!(
            (c.y - perch_y).abs() < 2.0,
            "alive, it stands on its perch: y={:.0}",
            c.y
        );

        // Two blows and the bird is beaten — and its own record, which
        // writes `F 0,-70` rows into `[A_DEAD]`, takes it off the perch.
        // The second swing first waits out the hurt window the first
        // armed; the killing blow is not stepped, so the death art
        // starts full.
        for id in 1..=2 {
            if id > 1 {
                while c.blinking() {
                    c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, 700.0);
                }
            }
            assert!(
                c.hit_by_lion(id, LION_CONTACT_DAMAGE),
                "the swing at {id} lands: its window has run"
            );
        }
        assert_eq!(c.phase(), Phase::Dying, "out of life: its `A_DEAD` plays");

        let mut lowest = c.y;
        let mut fastest: f32 = 0.0;
        let mut steps = 0;
        let mut seen = Vec::new();
        while !c.left_the_level(700.0) && steps < 4000 {
            let before = c.y;
            c.advance_playback(&obj, PHYS_DT);
            let (anim_i, frame, _) = c.current_frame(&obj);
            assert_eq!(obj.anims[anim_i].state, "A_DEAD", "its dying art owns the body");
            seen.push(frame);
            c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, 700.0);
            assert!(
                c.y > perch_y - 1.0,
                "a dying body is never back on its perch: y={:.0}",
                c.y
            );
            assert!(
                !c.dying_finished(),
                "and it is not taken out in mid-air: y={:.0}, {:.2} s of rows left",
                c.y,
                c.phase_seconds
            );
            fastest = fastest.max((c.y - before) / PHYS_DT);
            lowest = lowest.max(c.y);
            steps += 1;
        }
        assert!(
            c.left_the_level(700.0),
            "it falls to the bottom edge of the map, not back to its post: {lowest:.0}"
        );
        // The fall is a fall: it is under the `G` its own `A_DEAD` writes
        // (0,70) and nothing holds it back — the parachute is the ART, and
        // that art is still playing all the way down. `sep_death` has ten
        // frames of it; a body removed in mid-air showed none of them.
        let distinct = {
            let mut u = seen.clone();
            u.sort_unstable();
            u.dedup();
            u.len()
        };
        assert!(
            distinct >= 4,
            "its dying art keeps cycling down the whole way: {} frames",
            distinct
        );
        assert!(
            fastest > 100.0,
            "nothing slows the body artificially: {fastest:.0} px/s"
        );
        let secs = f64::from(steps) * f64::from(PHYS_DT);
        assert!(
            secs > 1.5,
            "and it takes the level's whole height to get there: {secs:.1} s"
        );
    }

    /// The other side of that law: an animal that is still ALIVE and fell
    /// into a pit is put back on its post, because the level's hazard is
    /// answered by the animal's own record (it is placed there, and the
    /// player has not beaten it).
    #[test]
    fn a_living_animal_that_falls_out_of_the_map_is_back_at_its_post() {
        let terrain = Terrain::from_polylines(
            &[vec![PointI32 { x: 0, y: 450 }, PointI32 { x: 300, y: 450 }]],
            700.0,
        );
        let obj = bird();
        let mut c = Creature::from_placed(0, &obj, FRAME).expect("the bird is placed");
        let perch_y = c.y;
        c.x = 420.0;
        c.grounding = None;
        let mut fell = false;
        let mut back_on_perch = false;
        let mut deepest = c.y;
        for _ in 0..1200 {
            c.step(PHYS_DT, &terrain, (5000.0, 690.0), true, 700.0);
            deepest = deepest.max(c.y);
            fell |= c.y > 600.0;
            if fell && c.y <= perch_y + 1.0 {
                back_on_perch = true;
            }
        }
        assert_eq!(c.phase(), Phase::Alive, "falling is not how an animal dies here");
        assert!(fell, "walking off the end of its ledge it does fall");
        assert!(
            back_on_perch,
            "and the pit sends it back to its perch, deepest {deepest:.0}"
        );
        assert!(
            deepest < 700.0 + PIT_RESPAWN_MARGIN + 10.0,
            "it is never left below the level's pit line: {deepest:.0}"
        );
    }

    #[test]
    fn a_struck_animal_stands_until_its_own_reaction_is_done() {
        // The reaction is its state, on its own clock: the six authored
        // rows of 200 ms at the object row-clock scale — the same clock
        // its art plays at, so the pose and the state end together.
        let obj = worm();
        let mut c = Creature::from_placed(0, &obj, FRAME).unwrap();
        let terrain = flat();
        let (x0, y0) = (c.x, c.y);
        let far = (x0 + 400.0, y0);
        c.hit_by_lion(1, 5.0);
        assert_eq!(c.phase(), Phase::Hit);
        for _ in 0..30 {
            c.step(PHYS_DT, &terrain, far, true, 700.0);
            assert_eq!(c.x, x0, "the animal holds through its `A_DOSTAL`");
        }
        assert_eq!(c.phase(), Phase::Hit, "0.25 s of steps: still reeling");
        // 6 × 200 ms at the ÷4 row clock is 0.3 s: past that the animal
        // is itself again — the hit is not a death.
        for _ in 0..15 {
            c.step(PHYS_DT, &terrain, far, true, 700.0);
        }
        assert_eq!(c.phase(), Phase::Alive, "its rows are done: the worm walks again");
        assert!(c.x < x0, "back on its patrol, x={}", c.x);
    }

    /// The body the lion is stopped by: the creature's own drawn frame,
    /// standing on its foot line — and its blow reaches from the same
    /// box that raised its `A_ATAK`.
    #[test]
    fn an_animal_has_a_body_that_stands_on_its_foot_line() {
        let c = Creature::from_placed(0, &worm(), FRAME).unwrap();
        let (x1, y1, x2, y2) = c.body_box();
        assert_eq!(y2, c.y, "the box stands on the foot line");
        assert!(y1 < y2, "and rises to the top of its art");
        assert!(x1 < c.x && x2 > c.x, "and the foot is inside it");
        assert!(x2 - x1 < FRAME.0 as f32, "narrower than the picture: legs are not shoulders");
        let (a1, _b1, a2, b2) = c.attack_box();
        assert!(a1 < x1 && a2 > x2 && b2 > y2, "its blow reaches past its body");
    }

    /// The level's last vulture (`SEP2`) does not die the way the others
    /// do. Its authored `A_DEAD` is ONE row of its own walk sheet behind
    /// `K_NEVER` — a condition that never fires — which is the record
    /// saying this is a hold, not dying art. That difference is in the
    /// shipped data (`assets_cooked/zaria-01/manifest.ron`), and it is
    /// what tells the level to answer with the lion's own departure.
    #[test]
    fn the_level_s_last_animal_holds_at_its_death_instead_of_dying() {
        let mut obj = worm();
        obj.energy = Some(80);
        obj.anims[3].gate = Some("K_NEVER".into());
        obj.anims[3].timeline = vec![(0, 200, true)];
        let mut last = Creature::from_placed(0, &obj, FRAME).expect("an animal is an actor");
        assert!(last.death_holds(), "its `A_DEAD` waits on a condition that never fires");

        let mut ordinary = Creature::from_placed(0, &worm(), FRAME).unwrap();
        assert!(!ordinary.death_holds(), "the others die in the open: rows of their own");

        // The blow order a live fight runs: three swings, and the third
        // is the one that ends it. Between them stands the window each
        // blow arms — exactly the reaction's own rows, the same law
        // the lion's body keeps, shown as the blink the player sees.
        let terrain = flat();
        assert!(last.hit_by_lion(1, LION_CONTACT_DAMAGE), "80 - 35 = 45");
        assert_eq!(last.hp(), 45.0);
        assert!(!last.hit_by_lion(1, LION_CONTACT_DAMAGE), "one swing, one hit");
        assert!(
            !last.hit_by_lion(2, LION_CONTACT_DAMAGE),
            "and the next swing is kept off by the window"
        );
        assert!(last.blinking(), "the struck body blinks while the window runs");
        let step_past_window = |c: &mut Creature| {
            while c.blinking() {
                c.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
            }
        };
        step_past_window(&mut last);
        assert!(!last.blinking(), "the blink IS the window, and ends with it");
        assert!(last.hit_by_lion(2, LION_CONTACT_DAMAGE));
        step_past_window(&mut last);
        assert!(last.hit_by_lion(3, LION_CONTACT_DAMAGE), "the last of its life");
        assert_eq!(last.phase(), Phase::Dying);
        for _ in 0..600 {
            last.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        assert_eq!(last.phase(), Phase::Dying, "a hold does not wear off");
        assert!(!last.dying_finished(), "so it is never taken out");

        ordinary.hit_by_lion(1, LION_CONTACT_DAMAGE);
        assert_eq!(ordinary.phase(), Phase::Dying);
        for _ in 0..300 {
            ordinary.step(PHYS_DT, &terrain, (5000.0, 680.0), true, 700.0);
        }
        assert!(ordinary.dying_finished(), "a real death ends at its rows");
    }
}
