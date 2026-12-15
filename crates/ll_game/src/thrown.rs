//! Thrown bodies: what leaves a hand and flies.
//!
//! The authored class is `POCISK` — the fruit the level hangs on its
//! trees, and the egg each of its two birds carries inside its own
//! record (`SEP,…,300,450 / damage=… / POCISK,jajo.ani,jajo.mov,0,0`).
//! Both records are the same three states: `[A_WISI]` the body hanging
//! where it was placed, held until it is touched (`A_RZUT(1)=K_GEN1`),
//! `[A_RZUT]` the flight, and `[A_DEAD]` the smoke it turns into. What
//! the flight is made of is one row word, the same in both scripts:
//!
//! ```text
//! [A_RZUT]   T=0,0 G=0,80
//!   1,1,F 1200,-300      the body's velocity, as a one-row impulse
//!   1,1,ATC_ON           …and it reaches with its body from here on
//!   1,0,WAIT K_NEVER     …a flight that never ends by itself
//! ```
//!
//! The cooker keeps that word in `ObjectAnim::launch`. The reference
//! build applies the same pair to the object's velocity register ONCE, at
//! the moment the row becomes current, and scales its x side by the
//! object's direction word (`ll_play.c::apply_row_pull`, PR-253) — so the
//! x component here follows the thrower's facing and the y component does
//! not. The `ATC_ON` is read once too: the window opens at the second row
//! of three and is never closed, and the last row holds forever, so the
//! flight IS the window.
//!
//! RAN.01's vulture carries a fourth shape of the same class, and it is
//! the one this module reads as a DROP rather than a throw: his body's
//! `[A_RZUT]` writes no `F` impulse and no `WAIT`, only `T=0,0 G=0,65`
//! over thirteen rows of 20 ms, and ends its own flight with
//! `(1)=AC_DUP → [A_DEAD]` — the record's word for the body having
//! touched something, and its seven rows of 200 ms the burst that follows
//! (`pocisk_wybuch`). [`Thrown::dropped`] and [`ThrowRecord::of`] carry
//! that reading; everything below is about the records that DO state a
//! launch.
//!
//! Three things the record does not say, which this engine answers:
//!
//! - **how hard the throw is**. The `F` pair is a CLASS word — the same
//!   line is in the script of every one of the level's 18 fruit — so what
//!   is read from it is its LINE: the 4:1 ratio of forward to up that
//!   says what a `POCISK` throw looks like. The size of it is this
//!   engine's (`THROW_ARM`): read at full size the pair carries the fruit
//!   some 640 px, most of a screen, past anything the player is aiming at
//!   and anything that can bite him back. Either way the body falls under
//!   the WORLD's gravity — the pair the lion's own body is under — not the
//!   `G=0,80` of the state: at 80 px/s² that same launch floats for 7.5 s
//!   and crosses 9000 px, and a throw that never comes down is not a
//!   throw. ENGINE LAW both times, and the standing steer (playable
//!   before exact) chose them. For an animal's throw the word is dropped
//!   and an aim takes its place — [`Thrown::aimed_at`] says why.
//! - **what ends it**: `WAIT K_NEVER` says the flight does not stop on
//!   its own. So it ends when the body meets what it was thrown at — an
//!   animal for the lion's fruit (the reference's answer entry for
//!   `POCISK` SPENDS the object on meeting), the lion for an animal's
//!   egg — when it meets ground, when it leaves the map, or after
//!   `FLIGHT_GUARD`.
//! - **what it costs the thrower**: nothing in the record. The lion
//!   spends the fruit at the row where his hand opens, so a throw cut
//!   short by a blow costs him nothing, and nothing throws what it is not
//!   holding; an animal's ammunition is its own and is not spent.

use ll_format::manifest::{ObjectAnim, PlacedObject, PointI32};

use crate::assets::LevelAssets;
use crate::combat::boxes_hit;
use crate::creatures::{Creature, LionBlow, Phase, anim_seconds, ask_at, timeline_of};
use crate::items::{Inventory, ItemKind};
use crate::kind_of;
use crate::level_build::world_size;
use crate::lion::{Facing, Lion, PHYS_DT};
use crate::playback::{self, Animator};
use crate::powerups::Powers;
use crate::present::sheet_frame;
use crate::rows::{TIME_FEED_SCALE, Tempo};
use crate::sound;
use crate::terrain::Terrain;
use crate::tunables::Tunables;

/// Safety net on a flight that meets nothing: an authored `A_RZUT` ends
/// with `WAIT K_NEVER`, so nothing in the record would ever take the body
/// out. Nothing a player can see of this level is further away than this.
pub const FLIGHT_GUARD: f32 = 4.0;

/// How hard the lion's arm is: the speed, px/s, it sends a thrown body
/// along the ground. ENGINE LAW, and the record is why it has to be this
/// engine's: `F 1200,-300` is a CLASS word — the same line is in the
/// script of every one of the level's 18 fruit bodies, and nothing in the
/// level says the arm of a man holding a coconut is what sets that
/// number. Read verbatim it carries the fruit some 640 px, most of a
/// screen, and the player stops following it long before it lands. So the
/// word keeps its whole job here, which is to say what a `POCISK` throw
/// LOOKS like: the ratio of its two sides — a 4:1 forward-and-up line —
/// is the arc, unchanged. What is this engine's is how big that arc is,
/// and 620 px/s carries the body 207 px (measured: let go at (1932,650),
/// comes down at (2139,679)) — a little past the reach of his own
/// machete, so the throw stays a weapon he aims at what is in front of
/// him instead of a line drive he waits for out of sight.
pub const THROW_ARM: f32 = 620.0;

/// How long an animal's throw is aimed to take, seconds. ENGINE LAW, and
/// it is the whole shape of the thing: it is the time the lion has to see
/// the body leave the animal and step out of where it lands, and with the
/// world's gravity in it it is what sets the arc — at 0.55 s a body
/// thrown level rises 90 px and comes down 90 px on, an arc you can
/// watch. Shorter and it is a shot; longer and it hangs in the air.
pub const THROW_SECONDS: f32 = 0.55;

/// The numbers the level's throws count themselves by. A body remembers
/// the id of the gesture that hit it so one gesture lands one hit
/// (`BlowBudget`) — so the fruit's numbers and the lion's swings
/// (`Lion::fight_id`, which counts from 1) must never share one, or a
/// throw that spent a number silently disarms the first swing of that
/// number against that body. They collided at 1 until 2026-12-02: the
/// throw-then-machete scenario's first blow could never land, the fruit
/// having just spent the very id that swing would carry. The armor's
/// touch holds its own number for the same reason
/// (`powerups::ARMOR_TOUCH`); throws start here, far above any run's
/// swing count and below any overflow.
pub const THROW_ID_BASE: u32 = 1 << 16;

/// A thrown body of the level's own `POCISK` class: which placement's
/// record it flies under, the state that draws it, the launch the record
/// writes, and the smoke it has (if any). Found once at load, because the
/// whole class shares one script: the 16 `POCISK` placements of ZARIA.01
/// all run `KOKOS.MOV`, so the first one that carries an `A_RZUT` with a
/// launch word speaks for all of them.
pub struct ThrowRecord {
    /// The placement whose states draw this body. It stays off the map
    /// itself: it is the record, not a second fruit.
    pub src_index: usize,
    flight: usize,
    smoke: Option<usize>,
    /// The launch the record's own rows write, px/s, before the
    /// thrower's facing is applied to the x side. `(0,0)` when its rows
    /// write no impulse at all — RAN.01's `POCISK…jajo…` is that record,
    /// and `own_force` is what its flight states instead.
    pub launch: (f32, f32),
    /// The force the flight state's own `G` word states, px/s². `None`
    /// for the fruit and the egg of every other bird of this set, whose
    /// `G=0,80` this engine drops in favour of the world's gravity (the
    /// module header says why). It is asked of one record only: the bird
    /// that lets a body go without an impulse has stated one force and
    /// no other, so THAT is the fall its body has — see [`Thrown::dropped`].
    own_force: Option<(f32, f32)>,
    /// Wall-clock length of the record's `A_DEAD` rows: 0 when it writes
    /// none, and then the body simply stops being there. ZARIA.01's
    /// `JAJO.MOV` does write its seven rows; a level of the same set
    /// exists whose `JAJO.MOV` has every one of them commented out.
    pub smoke_seconds: f32,
}

impl ThrowRecord {
    /// The record for a thrown class, by the placement's authored kind.
    /// `None` when the level places none of it, or places it without
    /// ever writing a flight: then nothing of this class can be thrown.
    ///
    /// The free-placed ones speak: ZARIA.01 hangs 16 `POCISK` on its
    /// trees and its birds each carry one more, and a body a bird carries
    /// is that bird's own record (`carried_by`), drawn from its own art —
    /// `JAJO.MOV` runs the `pocisk_jajo` sheet, `KOKOS.MOV` the coconut's.
    pub fn find(objects: &[PlacedObject], kind: &str, props: &Tunables) -> Option<Self> {
        objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.kind.eq_ignore_ascii_case(kind) && !object.raw && object.attached_to.is_none())
            .find_map(|(index, object)| Self::of(index, object, props))
    }

    /// The record of the body one placement carries: the `POCISK,…,0,0`
    /// line written inside an animal's own record, which the cook places
    /// AT the animal with `attached_to` naming it. `None` when that
    /// animal was written with no ammunition, or with an empty slot.
    pub fn carried_by(objects: &[PlacedObject], kind: &str, parent: PointI32, props: &Tunables) -> Option<Self> {
        objects.iter().enumerate().find_map(|(index, object)| {
            (object.attached_to == Some(parent) && object.kind.eq_ignore_ascii_case(kind))
                .then(|| Self::of(index, object, props))
                .flatten()
        })
    }

    /// Read a flight out of one placement: its state list, its launch
    /// word, the smoke its `A_DEAD` rows write (none is a real answer:
    /// a level's `JAJO.MOV` exists with every smoke row commented out).
    /// A flight needs a force to move it: either the impulse its rows
    /// write (`F …`) or the force its own state states (`G …`). Neither
    /// is a flight this engine can fly.
    fn of(index: usize, object: &PlacedObject, props: &Tunables) -> Option<Self> {
        let flight = object.anims.iter().position(flight_state)?;
        let anim = &object.anims[flight];
        let launch = anim.launch.first().map_or((0.0, 0.0), |&(_, dx, dy)| (dx, dy));
        let own_force = anim.physics.filter(|ph| ph.gravity != [0.0, 0.0]).map(|ph| (ph.gravity[0], ph.gravity[1]));
        if launch == (0.0, 0.0) && own_force.is_none() {
            return None;
        }
        let smoke =
            object.anims.iter().position(|anim| anim.state.eq_ignore_ascii_case("A_DEAD") && !anim.timeline.is_empty());
        Some(Self {
            src_index: index,
            flight,
            smoke,
            launch,
            own_force,
            smoke_seconds: smoke
                .map_or(0.0, |at_index| anim_seconds(&object.anims[at_index], props.fallback_state_seconds)),
        })
    }
}

/// An `A_RZUT` this engine can fly: the state exists, and either its own
/// rows gave the body a velocity or its own state gave it a force.
fn flight_state(anim: &ObjectAnim) -> bool {
    anim.state.eq_ignore_ascii_case("A_RZUT")
        && (!anim.launch.is_empty() || anim.physics.is_some_and(|ph| ph.gravity != [0.0, 0.0]))
}

/// One body in the air (or in its smoke).
pub struct Thrown {
    centre: f32,
    foot_line: f32,
    speed_across: f32,
    speed_down: f32,
    /// Which way it was thrown: the record's x word is scaled by the
    /// thrower's direction, and the art is mirrored by it — the same
    /// reading the animals' pictures use (`creatures::current_frame`).
    facing: Facing,
    /// The placement whose states draw this body, and which of them: the
    /// flight, and the smoke the flight turns into when it stops.
    src_index: usize,
    flight: usize,
    smoke: Option<usize>,
    smoke_seconds: f32,
    /// Whether this body's BURST — the `A_DEAD` its own record draws at
    /// the spot the ground took it — may still ask its area meet. Armed
    /// when the ground ends the flight of a body whose record draws a
    /// burst and an animal threw it; spent at its first reach of the lion.
    /// (`step_throws` states the law.)
    blast_armed: bool,
    /// Whether that burst has already asked — reached or not, it asks
    /// once, the same one-meet order as a direct hit.
    blast_paid: bool,
    /// The flight state's own `G` force, when the body is let go of with
    /// no impulse at all and that force is all its record states. `None`
    /// for every thrown body of every other record of this set: those
    /// fall under the world's gravity (the module header, and
    /// [`Thrown::dropped`] for the one record this is asked of).
    own_force: Option<(f32, f32)>,
    /// The body's own strike id. `Creature::hit_by_lion` takes one hit
    /// per id, so one thrown body reaches an animal once however long it
    /// crosses it — and a second animal on the same line is still there
    /// to be reached until the body is spent.
    id: u32,
    /// What meeting the lion costs him: 0 for a body he threw himself
    /// (his own fruit cannot hurt him), the thrower's authored `damage=`
    /// for an animal's throw.
    damage: f32,
    /// The animal that let this one go, by its placement index: the body
    /// starts on top of it, and meeting the thrower is not a meeting.
    thrower: Option<usize>,
    /// Flight clock, and — once the body is spent — the smoke's own.
    elapsed: f32,
    /// The properties this body flies by — the values resolved for the
    /// level that threw it, carried from `new`/`aimed_at`.
    props: Tunables,
    /// Seconds the flight lasted, kept after it ends for whoever reports
    /// the body coming down.
    flown: f32,
    smoked: bool,
    /// False once the smoke has run out: the caller takes it out.
    alive: bool,
    /// The row clock of whichever state is drawing, shared with every
    /// other state in the game (`playback::Animator`).
    animator: Animator,
    entry: usize,
    /// Which state's sound row this body has been asked about, and whether
    /// that state's ask is done — the same one-ask-per-state order a
    /// living animal keeps (`Creature::sound_of_the_running_state`).
    asked_state: Option<usize>,
    asked_done: bool,
}

/// Common launch parameters for spawning a thrown projectile (`Thrown`).
#[derive(Clone, Copy)]
pub struct ThrowSpec<'a> {
    pub record: &'a ThrowRecord,
    pub start: (f32, f32),
    pub facing: Facing,
    pub id: u32,
    pub thrower: Option<usize>,
    pub damage: f32,
    pub props: Tunables,
}

impl Thrown {
    /// Let go with it: the record's own LINE — the ratio of its two sides,
    /// which is the whole job that word has — at the strength of the
    /// thrower's arm (`THROW_ARM`). The x side is turned by the thrower's
    /// facing exactly as the reference's direction word turns it, and the
    /// body is falling under the world's gravity from its first tick.
    pub fn new(record: &ThrowRecord, at: (f32, f32), facing: Facing, id: u32, props: Tunables) -> Self {
        let direction = if facing == Facing::Right { 1.0 } else { -1.0 };
        let (forward, up) = record.launch;
        let scale = if forward == 0.0 { 1.0 } else { props.throw_arm / forward.abs() };
        Self::launch(
            ThrowSpec { record, start: at, facing, id, thrower: None, damage: 0.0, props },
            (forward * scale * direction, up * scale),
        )
    }

    /// Let go of it, aimed where the thrower is aiming: the launch is
    /// solved so the body ARRIVES at `target` after `THROW_SECONDS` of
    /// flight under the world's gravity; the animal's facing turns the
    /// art it draws with, and its arc's x side follows the target the
    /// throw was aimed at (the same direction word the reference scales
    /// a pull by).
    ///
    /// The record's own `F` word is NOT used here, and the reason is
    /// measured, not assumed. It is a *fruit's* word: the 1200 px/s line
    /// drive of a coconut knocked off a tree at the lion's own height,
    /// and its `-300` of lift raises the body 37 px — under a bird that
    /// stands 55 px tall on the same ledge as the lion, that arc passes
    /// under him. So an animal's throw keeps from its record the class,
    /// the art, the smoke, the cost, the fact that the flight is a
    /// `POCISK` flight under the world's gravity, and the direction of
    /// its own word (forward and UP: a lob, not a shot); what it solves
    /// for is the speed, so that the thing an animal chooses to throw at
    /// is the thing its throw arrives at. ENGINE LAW, on the standing
    /// steer (playable before exact), and `THROW_SECONDS` is what keeps
    /// it an arc the lion can see and step out of.
    pub fn aimed_at(spec: ThrowSpec<'_>, target: (f32, f32)) -> Self {
        let props = spec.props;
        let start = spec.start;
        let flight_secs = props.throw_seconds;
        let delta_line = target.1 - start.1;
        let across = (target.0 - start.0) / flight_secs;
        // The vertical half of the aim, solved against the two gravities
        // this world really uses. A body thrown DOWN never stops falling,
        // so its rise is the plain one: `dy = vy·t + ½·g·t²`. A body
        // thrown UP is under `GRAVITY_RISE` to its apex and
        // `GRAVITY_FALL` from it, so its rise time and fall time
        // differ, and the flight is written as rise-then-fall:
        //
        // ```text
        //   u/gr + √(2·(u²/2gr + dy)/gf) = t
        // ```
        //
        // squared into a quadratic in the up-speed u. A target too high
        // to arrive at in `t` has no solution (a negative discriminant);
        // what is thrown then is the highest arc there is.
        let up = if delta_line > 0.5 * props.gravity_fall * flight_secs * flight_secs {
            (delta_line - 0.5 * props.gravity_fall * flight_secs * flight_secs) / flight_secs
        } else {
            let (rise_gravity, fall_gravity) = (props.gravity_rise, props.gravity_fall);
            let (quad_a, quad_b, quad_c) = (
                1.0 / (rise_gravity * fall_gravity) - 1.0 / (rise_gravity * rise_gravity),
                2.0 * flight_secs / rise_gravity,
                2.0 * delta_line / fall_gravity - flight_secs * flight_secs,
            );
            let discriminant = quad_b * quad_b - 4.0 * quad_a * quad_c;
            if discriminant < 0.0 {
                rise_gravity * flight_secs
            } else {
                (-quad_b + discriminant.sqrt()) / (2.0 * quad_a)
            }
        };
        Self::launch(spec, (across, -up))
    }

    /// Let go of it and nothing more: the body starts still and falls
    /// under the force its OWN flight state states. RAN.01's vulture is
    /// the only record this is asked of, and its record is why the world's
    /// gravity is not used here: his `POCISK,jajo…,0,0` body writes no
    /// `F` impulse at all — `[A_RZUT] T=0,0 G=0,65` over thirteen rows of
    /// 20 ms is a DROP, and the `G` pair is the one and only statement in
    /// it of how the body moves. The module header's law (a thrown body
    /// falls under the world's gravity, not the state's `G=0,80`) was
    /// reasoned about records that DO state a launch and an afterthought
    /// gravity, where the gravity only has to keep the arc honest; here
    /// there is no arc to keep honest, and dropping the one force the
    /// record gives would be inventing a different one. CITED, NOT DROPPED:
    /// the world's gravity is what every other body of this class falls
    /// under, and `A_RZUT`'s `(1)=AC_DUP → [A_DEAD]` is the record's own
    /// word for the flight ending — the burst is its `A_DEAD`, which
    /// [`Thrown::spend`] already draws.
    pub fn dropped(spec: ThrowSpec<'_>) -> Self {
        let own_force = spec.record.own_force;
        let mut body = Self::launch(spec, (0.0, 0.0));
        body.own_force = own_force;
        body
    }

    fn launch(spec: ThrowSpec<'_>, (speed_across, speed_down): (f32, f32)) -> Self {
        let ThrowSpec { record, start, facing, id, thrower, damage, props } = spec;
        Self {
            props,
            centre: start.0,
            foot_line: start.1,
            speed_across,
            speed_down,
            facing,
            src_index: record.src_index,
            flight: record.flight,
            smoke: record.smoke,
            smoke_seconds: record.smoke_seconds,
            blast_armed: false,
            blast_paid: false,
            own_force: None,
            id,
            damage,
            thrower,
            elapsed: 0.0,
            flown: 0.0,
            smoked: false,
            alive: true,
            animator: Animator::new(),
            entry: 0,
            asked_state: None,
            asked_done: false,
        }
    }

    /// The body's point is its bottom-centre — the same convention the
    /// animals' bodies use (`creatures::Creature::body_box`) — so the
    /// swept landing sets the fruit down on its own bottom line.
    pub fn pos(&self) -> (f32, f32) {
        (self.centre, self.foot_line)
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// What meeting the lion costs him: 0 for a body he threw himself.
    pub fn damage(&self) -> f32 {
        self.damage
    }

    /// The animal that let this one go, by its placement index. `None`
    /// for a body the lion threw: that one is aimed at the animals, this
    /// one at him.
    pub fn thrower(&self) -> Option<usize> {
        self.thrower
    }

    /// The placement this body's art comes from.
    pub fn src_index(&self) -> usize {
        self.src_index
    }

    /// Still in the air: the only phase that reaches what it meets. A
    /// body that is gone is not in the air either — and the caller can
    /// then tell the two endings apart, a body the ground took from one
    /// that left the level.
    pub fn flying(&self) -> bool {
        self.alive && !self.smoked
    }

    /// How long the flight has lasted, or lasted before it was spent.
    pub fn flown(&self) -> f32 {
        self.flown
    }

    /// Whether the caller still has to draw it.
    pub fn alive(&self) -> bool {
        self.alive
    }

    /// Whether this body's record draws a burst at all — an `A_DEAD` with
    /// rows, like RAN.01's `POCISK` on `pocisk_wybuch`. A record with its
    /// smoke rows commented out (a `JAJO.MOV` of one level of this set)
    /// draws nothing, and nothing can hurt anyone from nothing.
    pub fn explodes(&self) -> bool {
        self.smoke.is_some()
    }

    /// This body met an animal (or the lion) and is spent: the smoke of
    /// its own record starts at the place it stopped, and the flight is
    /// over. A record that writes no smoke — the `JAJO.MOV` of one level
    /// of this set comments every `A_DEAD` row out — simply stops being
    /// there.
    pub fn spend(&mut self) {
        if self.smoked {
            return;
        }
        self.smoked = true;
        self.elapsed = 0.0;
        self.speed_across = 0.0;
        self.speed_down = 0.0;
        if self.smoke.is_none() || self.smoke_seconds <= 0.0 {
            self.alive = false;
        }
    }

    /// One physics tick: the world's gravity, the swept landing, the
    /// map's edge. False when the body is gone and the caller may drop
    /// it. `world` is the map's size; a body outside it is out of the
    /// level's world, and out of the player's sight with it.
    pub fn step(&mut self, dt: f32, terrain: &Terrain, world: (f32, f32)) -> bool {
        if !self.alive {
            return false;
        }
        self.elapsed += dt;
        if !self.smoked {
            self.flown += dt;
        }
        if self.smoked {
            if self.smoke_seconds <= 0.0 || self.elapsed >= self.smoke_seconds {
                self.alive = false;
            }
            return self.alive;
        }
        if self.elapsed >= self.props.flight_guard
            || self.centre < 0.0
            || self.centre > world.0
            || self.foot_line > world.1
        {
            // Out of the level, or a flight that met nothing for the
            // guard's length: not landed, just gone — no smoke, because
            // there is no place in the level to draw a puff at. `flying`
            // follows `alive`, so the caller can tell a body that stopped
            // being there from one that stopped on the ground.
            self.alive = false;
            return false;
        }
        let gravity = if self.speed_down < 0.0 { self.props.gravity_rise } else { self.props.gravity_fall };
        if let Some((force_across, force_down)) = self.own_force {
            // A body let go of with no impulse: its flight state's own
            // force, and nothing else (`Thrown::dropped`).
            self.speed_across += force_across * dt;
            self.speed_down += force_down * dt;
        } else {
            self.speed_down += gravity * dt;
        }
        let from = self.foot_line;
        self.centre += self.speed_across * dt;
        self.foot_line += self.speed_down * dt;
        // The ground takes it, as it takes the lion: the same swept
        // query, from where it was to where it is going.
        if self.speed_down > 0.0
            && let Some((_, y)) = terrain.surface_below(self.centre, from, self.foot_line)
        {
            self.foot_line = y;
            self.spend();
        }
        self.alive
    }

    /// Advance the state that draws this body. Fed from the physics tick
    /// rather than the render frame, so the smoke runs at the same speed
    /// in a recorded run and a live one. Both states are played ONCE and
    /// their last row held: a flight has nothing to repeat, and a puff of
    /// smoke does not start again.
    pub fn advance_playback(&mut self, object: &PlacedObject, dt: f32) {
        let Some(state) = (if self.smoked { self.smoke } else { Some(self.flight) }) else {
            return;
        };
        let anim = &object.anims[state];
        if anim.timeline.is_empty() {
            return;
        }
        self.animator.set_timeline(&timeline_of(anim), Tempo::LegacyHold);
        self.entry = self.animator.advance_entry(dt * TIME_FEED_SCALE);
    }

    /// The sound the state that is DRAWING this body asks for, at the
    /// second into that state its own row writes. RAN.01's `POCISK` is the
    /// record that names them, and it names both: `[A_RZUT] sample=7` with
    /// `1,20,ATC_ON, smpauto` on its FIRST row — the whoosh of the body
    /// leaving, on the very row its area opens — and `[A_DEAD] sample=8`
    /// with `2,200, smpauto`, the burst's bang 200 ms into its rows. The
    /// cook carries both (`ObjectAnim::sound`); nothing asked them, which
    /// is why the user heard a silent fight and asked what was left in the
    /// files (2026-12-11: "boss fight has no voices, (no attack, no pocisk
    /// fly, no explosion) check it that something leave in files").
    ///
    /// One ask per state, on the same order a living animal keeps its own
    /// (`Creature::sound_of_the_running_state`), and on the same clock:
    /// `elapsed` is the physics clock of whichever state is running, and
    /// `ask_at` answers its row in physics seconds — `rows::seconds_of_ms`
    /// divides the row's ms by the feed scale, so the two meet. This
    /// engine moves a word written before its `ATC_ON` up to the strike
    /// (`creatures::ask_at_strike`); this record writes its word ON that
    /// row, so there is nothing to move and the row is followed exactly.
    pub fn sound_of_the_running_state(&mut self, object: &PlacedObject) -> Option<u32> {
        let state = if self.smoked { self.smoke } else { Some(self.flight) }?;
        if self.asked_state != Some(state) {
            self.asked_state = Some(state);
            self.asked_done = false;
        }
        if self.asked_done {
            return None;
        }
        let (row, at) = ask_at(Some(&object.anims[state]))?;
        if self.elapsed < at {
            return None;
        }
        self.asked_done = true;
        Some(row)
    }

    /// What to draw right now: (anim index, frame index, mirror flag),
    /// in the shape the animal draw path uses. The flight is the record's
    /// one fruit frame held (`A_RZUT` draws the body itself), the smoke
    /// walks the rows of the record's `A_DEAD`.
    pub fn frame_to_draw(&self, object: &PlacedObject) -> (usize, usize, bool) {
        let state = if self.smoked { self.smoke } else { Some(self.flight) };
        let Some(state) = state else {
            let anim = &object.anims[self.flight];
            return (self.flight, anim.frame as usize, anim.mirrored);
        };
        let anim = &object.anims[state];
        // The same resolve every living body draws with (the component).
        let (frame, authored) = playback::held_frame(anim, self.entry);
        (state, frame, playback::draw_mirror(authored, self.facing == Facing::Right))
    }
}

/// Where the fruit leaves the hand, measured off the last row of the
/// `throw` sheet: that frame is 84×53 with its anchor 51,52 inside it,
/// and the arm reaches the frame's right edge — 32 px forward of the
/// anchor, 33 above it. ENGINE reading: the record gives no release
/// point, the picture does; the ROW it belongs to is the record's own
/// (see `throw_state_ticks`).
const THROW_HAND: (f32, f32) = (32.0, -33.0);

pub(crate) fn throw_hand(lion: &Lion) -> (f32, f32) {
    let dir = if lion.facing == Facing::Right { 1.0 } else { -1.0 };
    (lion.centre + THROW_HAND.0 * dir, lion.foot_line + THROW_HAND.1)
}

/// The throw asked for. He needs something to throw, and it is the fruit
/// in the bag rather than the thing in his hand: his script raises
/// `A_RZUT` on `A_RZUT(1)=K_ALT` with no tool condition and no
/// ammunition line anywhere, so the bag is the only place "he has nothing
/// in his hand" can be answered. The fruit itself is spent later, at the
/// row the hand opens (see the tick loop), so a gesture cut short by a
/// blow costs him nothing.
pub(crate) fn start_throw(lion: &mut Lion, inventory: &mut Inventory, rows: i64, release_at: i64) -> bool {
    if inventory.count(ItemKind::Coconut) == 0 {
        log::debug!("nothing to throw at ({:.0},{:.0}): the bag is empty", lion.centre, lion.foot_line);
        return false;
    }
    if !lion.start_throw(rows, release_at) {
        return false;
    }
    let state = if lion.grounded() { "A_RZUT" } else { "A_RZUT_UP" };
    log::info!("the lion draws back the fruit he carries, {} rows of {state}", rows);
    true
}

/// Immutable world/viewport environment consulted while stepping thrown bodies.
pub(crate) struct ThrowStepEnv<'a> {
    pub lion_box: Option<(f32, f32, f32, f32)>,
    pub hit_len: i64,
    pub powers: &'a Powers,
    pub level: &'a LevelAssets,
    pub terrain: &'a Terrain,
    pub sound: &'a sound::Sound,
    pub props: &'a Tunables,
    pub view_left: f32,
}

/// What is in the air meets what is on the ground. A thrown body is a
/// body of the level's own `POCISK` class; WHICH of the class's records
/// it flies under — the fruit hung on the trees, or the egg a bird's own
/// record carries — is the body's own `src_index`, and the art it draws
/// with comes from the same place.
#[allow(clippy::too_many_lines)]
pub(crate) fn step_throws(
    thrown: &mut Vec<Thrown>,
    creatures: &mut [Creature],
    lion: &mut Lion,
    env: &ThrowStepEnv<'_>,
) {
    let ThrowStepEnv { lion_box, hit_len, powers, level, terrain, sound, props, view_left } = *env;
    let objects = &level.manifest.objects;
    let world = world_size(level);
    for item in thrown.iter_mut() {
        let object = &objects[item.src_index()];
        let what = kind_of(objects, item.src_index());
        // The state that draws it runs on the physics clock, so the
        // smoke of a body that stopped is over in the same time whether
        // this run is live or recorded.
        item.advance_playback(object, PHYS_DT);
        // The body's own record names the sounds of the two states that
        // draw it — the leave-go and the burst — and asks them at the rows
        // it writes them on. Said out loud because a sound the level paid
        // for and never hears is the complaint this answers.
        if let Some(row) = item.sound_of_the_running_state(object) {
            sound.play_row_word(row);
        }
        if item.flying() {
            let here = thrown_box(level, item);
            // An animal's throw is aimed at the lion; the lion's own
            // fruit is aimed at the animals, and the reference's answer
            // entry for `POCISK` spends it there.
            if item.thrower().is_some() {
                if let Some(lb) = lion_box
                    && item.damage() > 0.0
                    && boxes_hit(here, lb)
                {
                    // The body an animal threw is that animal's attack, so
                    // the same answer as its teeth: invisibility and the
                    // armor both take it, and it is spent either way.
                    // While a ride carries him the body still costs him
                    // the same — it is his one health either way, only
                    // without the throw-back (`Lion::hit_in_the_air`).
                    let struck = powers.takes_damage()
                        && if lion.riding() {
                            lion.hit_in_the_air(item.pos().0, item.damage(), hit_len)
                        } else {
                            lion.hit_from(item.pos().0, item.damage(), hit_len)
                        };
                    if struck {
                        // His cry: the comment above is right that an
                        // animal's throw IS that animal's attack, so it is
                        // answered as its teeth are. Row 12, `au.wav`, the
                        // only cry in the list. NOT the fruit's row: what an
                        // animal carries is its own record's body (a bird's
                        // egg among them), and `kokos` is the coconut.
                        sound.play("au.wav");
                        if lion.riding() {
                            log::info!(
                                "the thrown {what} reaches the balloon and him at ({:.0},{:.0}): energy {:.0}",
                                item.pos().0,
                                item.pos().1,
                                lion.energy()
                            );
                        } else {
                            log::info!(
                                "the thrown {what} reaches the lion at ({:.0},{:.0}): energy {:.0}",
                                item.pos().0,
                                item.pos().1,
                                lion.energy()
                            );
                        }
                    } else {
                        log::debug!(
                            "the thrown {what} reaches the lion at ({:.0},{:.0}) and takes nothing",
                            item.pos().0,
                            item.pos().1
                        );
                    }
                    item.spend();
                }
            } else {
                for animal in creatures.iter_mut() {
                    if !animal.in_the_picture(view_left) {
                        continue; // the level's own bird, before its end stage
                    }
                    if animal.phase() == Phase::Dying || !boxes_hit(here, animal.body_box()) {
                        continue;
                    }
                    let before = animal.hp();
                    if !animal.hit_by_lion(item.id(), props.lion_contact_damage, LionBlow::Thrown) {
                        continue;
                    }
                    log::info!(
                        "the thrown {what} reaches the {} at ({:.0},{:.0}): life {} -> {}{}",
                        kind_of(objects, animal.src_index),
                        animal.centre,
                        animal.foot_line,
                        before,
                        animal.hp(),
                        if animal.phase() == Phase::Dying { ", it dies" } else { "" }
                    );
                    // The animal's own answer — being hit, or dying — is
                    // asked by its own state (`Creature::just_asked`), not
                    // from here. Nothing else speaks: the fruit's row was
                    // this engine's reading for the impact, and the ear
                    // refused it (2026-11-30) — a hit that answers with
                    // the thing's own name reads as a wrong sound, and
                    // the level writes no row for an impact.
                    item.spend();
                    break;
                }
            }
        }
        // The ground, the map's edge or the guard ends the flight; only
        // the animal it met is already reported above.
        let (was_flying, flown, centre, foot_line) = (item.flying(), item.flown(), item.pos().0, item.pos().1);
        item.step(PHYS_DT, terrain, world);
        if was_flying && !item.flying() {
            if centre < 0.0 || centre > world.0 || foot_line > world.1 {
                log::info!(
                    "the thrown {what} is out of the level at ({centre:.0},{foot_line:.0}), {flown:.2} s \
                     into its flight — no ground took it"
                );
            } else if flown >= FLIGHT_GUARD {
                log::info!(
                    "the thrown {what} runs out of flight at ({centre:.0},{foot_line:.0}): the record ends \
                     nothing, so this engine does"
                );
            } else {
                // THE GROUND IS WHERE A BURST BECOMES AN AREA. Only the
                // ground ending an ANIMAL's throw arms one: a body that
                // ended on the lion or an animal already paid its direct
                // meet there, and the lion's own fruit never hurts him
                // ("his own fruit cannot hurt him", unchanged).
                if item.explodes() && item.thrower().is_some() {
                    item.blast_armed = true;
                }
                // The ground stopping the lion's own fruit makes no
                // sound: no state and no placement names a row for an
                // impact, and the fruit's row played here was this
                // engine's reading — the ear refused it (2026-11-30),
                // since a thrown thing that sounds like its own name on
                // every landing reads as the wrong sound. The level's
                // silence is the answer; what was hit, if anything was,
                // says so with its own state's word.
                log::info!(
                    "the thrown {what} comes down at ({centre:.0},{foot_line:.0}), {flown:.2} s into its flight"
                );
            }
            // THE BURST IS WHAT ANSWERS HIS CIRCLE. The bird whose leaf
            // writes a fight walks it on `K_GEN2` — `[A_FLY_L] →
            // [A_FLY_TR] → [A_FLY_R] → [A_FLY_TL]` — and nothing in his
            // record or the level says who raises that word. The body he
            // let go coming to its end is the one event of this stage
            // that IS his, so it raises it: each bomb he drops moves him
            // one state of his own circle, and a bird that drops none
            // holds the state its rows left him in. Cited as the engine's
            // answer in `creatures::BOSS_BOMB_SECONDS`'s block.
            if let Some(who) = item.thrower()
                && let Some(bird) = creatures.iter_mut().find(|bird| bird.src_index == who)
            {
                bird.fight_signal("K_GEN2");
            }
        }
        // THE BURST THE RECORD DREW IS THE AREA THE BODY DAMAGES (the
        // user, 2026-12-10, at RAN.01's vulture: "explosion after pocisk
        // hit ground should taking area damage, not only directing"). The
        // record already draws it — `[A_DEAD]` on `pocisk_wybuch`, seven
        // rows of 200 ms, sample 8 — and this engine already plays that
        // picture and sound where the ground took the body; what it paid
        // there was nothing. From now the PICTURE is the danger: the area
        // is the burst's own frame as drawn, at the spot it stands — no
        // invented radius, the same law as `thrown_box` ("what the record
        // draws is what can be met"), asked at every tick the burst is
        // drawn and paid ONCE per burst: a meet that reaches the lion is
        // spent whether his powers take it or not, exactly as a direct
        // meet is, and his own grace keeps one puff from hitting him
        // twice ("spiders and sep can do double hit", 2026-11-30). Same
        // authored damage, same shield ask while a ride carries him
        // (`Lion::hit_in_the_air`), same cry. CITED, NOT DROPPED: what the
        // word's "not only direct hits" keeps stands — the direct meet
        // above is unchanged; a body that ENDED on him or an animal does
        // not arm (it paid that meet already); the lion's own fruit
        // stays his, and silent, as the paragraph above it says; and a
        // record whose burst rows are commented out never arms, as it
        // never puffs.
        if item.blast_armed && !item.blast_paid && item.alive() {
            let burst = thrown_box(level, item);
            if let Some(lb) = lion_box
                && item.damage() > 0.0
                && boxes_hit(burst, lb)
            {
                let struck = powers.takes_damage()
                    && if lion.riding() {
                        lion.hit_in_the_air(item.pos().0, item.damage(), hit_len)
                    } else {
                        lion.hit_from(item.pos().0, item.damage(), hit_len)
                    };
                if struck {
                    sound.play("au.wav");
                    log::info!(
                        "the burst of the thrown {what} reaches the lion at ({:.0},{:.0}): energy {:.0}",
                        item.pos().0,
                        item.pos().1,
                        lion.energy()
                    );
                } else {
                    log::debug!(
                        "the burst of the thrown {what} reaches the lion at ({:.0},{:.0}) and takes nothing",
                        item.pos().0,
                        item.pos().1
                    );
                }
                item.blast_paid = true;
            }
        }
    }
    thrown.retain(|item| item.alive());
}

/// The box a thrown body presents: the frame its own record draws, stood
/// on the body's point (bottom-centre, as every body here is measured).
/// The coconut's own picture is 12×13; what the record draws is what can
/// be met, exactly as it is for the lion (`lion_body`).
pub(crate) fn thrown_box(level: &LevelAssets, item: &Thrown) -> (f32, f32, f32, f32) {
    let object = &level.manifest.objects[item.src_index()];
    let (anim, frame, _) = item.frame_to_draw(object);
    let (centre, foot_line) = item.pos();
    let (width, height) = sheet_frame(level, &object.anims[anim].sheet, frame)
        .map_or((12.0, 13.0), |frame| (frame.width as f32, frame.height as f32));
    (centre - width / 2.0, foot_line - height, centre + width / 2.0, foot_line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_build::throw_state_ticks;
    use crate::playback::find_timeline;
    use crate::tunables::Tunables;
    use PHYS_DT;
    use ll_format::manifest::Manifest;
    use ll_format::manifest::PointI32;
    use std::path::Path;

    /// The bundle, held for a physics question with no picture in it:
    /// the manifest and empty texture maps — `thrown_box` reads frame
    /// META from the manifest, never pixels, so this is enough.
    fn level_records(slug: &str) -> LevelAssets {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked").join(slug);
        let text = std::fs::read_to_string(dir.join("manifest.ron"))
            .unwrap_or_else(|_| panic!("cooked {slug} manifest (test needs it)"));
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        LevelAssets {
            manifest,
            light_px: ll_render::TexId::zero(),
            layers: Default::default(),
            sheets: Default::default(),
            screens_art: Default::default(),
            unclaimed: Default::default(),
            rope_pictures: Default::default(),
            plant_pictures: Default::default(),
            wall_pictures: Default::default(),
            weapon_pictures: Default::default(),
            plant_throws: Default::default(),
            painted_ground: Default::default(),
        }
    }

    /// THE BURST THE RECORD DREW IS THE AREA THE BODY DAMAGES (the user,
    /// 2026-12-10: "explosion after pocisk hit ground should taking area
    /// damage, not only direct hits"). The record is RAN.01's own: the
    /// vulture carries a `POCISK` whose `A_DEAD` draws `pocisk_wybuch`
    /// for seven rows of 200 ms. Asked three ways, at the arena plate's
    /// own line: a lion standing INSIDE the drawn burst pays the authored
    /// damage once and only once — no second pay from later frames of
    /// the same burst; a lion well clear of it pays nothing; and a bomb
    /// that meets him in the air pays its direct hit once, its puff
    /// asking nothing further. The area asked is the burst's own frame
    /// box, frame by frame — no radius this engine invented.
    #[test]
    fn the_birds_burst_reaches_the_lion_where_the_ground_took_it() {
        let level = level_records("ran-01");
        let bird_index = level.manifest.objects.iter().position(|o| o.kind == "SEP_RAN").expect("the level's own bird");
        let bird = &level.manifest.objects[bird_index];
        let props = Tunables::default();
        let record = ThrowRecord::carried_by(&level.manifest.objects, "POCISK", bird.pos, &props)
            .expect("the body his own record carries");
        assert!(record.smoke.is_some(), "and that record draws its burst: [A_DEAD] on `pocisk_wybuch`");
        assert!(record.smoke_seconds > 0.0, "for the full length of its own rows");

        let terrain = Terrain::from_polylines(&[vec![pt(0, 339), pt(20_000, 339)]], 800.0);
        let quiet = sound::Sound::default();
        let powers = Powers::default();
        let damage = 20.0;
        let drop_x = 1_000.0;

        // His drop, walked as the game walks it — `Thrown::dropped` under
        // the body's own `G=0,65`, asked every tick through `step_throws`
        // — until the burst is over. Returns the energy the lion lost.
        let walk = |lion_x: f32| -> f32 {
            let mut in_air = vec![Thrown::dropped(ThrowSpec {
                record: &record,
                start: (drop_x, 240.0),
                facing: Facing::Left,
                id: 11,
                thrower: Some(bird_index),
                damage,
                props,
            })];
            let mut lion = Lion::new(lion_x, 339.0, props);
            // The body that meets the burst is the frame his own ground
            // states name — the words the load hands him, read here from
            // this level's records, not typed by hand.
            let (walk, stand) = crate::playback::walked_and_standing(&level.manifest.animations)
                .expect("RAN's lion spells his own ground states");
            lion.set_ground_picture(Some(&walk.sheet), Some(&stand.sheet));
            let before = lion.energy();
            let mut ticks = 0;
            while !in_air.is_empty() && ticks < 2000 {
                let where_he_stands = crate::present::lion_body(&level, &lion, None);
                step_throws(
                    &mut in_air,
                    &mut [],
                    &mut lion,
                    &ThrowStepEnv {
                        lion_box: where_he_stands,
                        hit_len: 1,
                        powers: &powers,
                        level: &level,
                        terrain: &terrain,
                        sound: &quiet,
                        props: &props,
                        view_left: 0.0,
                    },
                );
                ticks += 1;
            }
            assert!(ticks < 2000, "the bomb and its burst finished inside the run");
            before - lion.energy()
        };

        // INSIDE the drawn flame: the burst pays, once.
        let inside = walk(drop_x + 24.0);
        assert!(
            (inside - damage).abs() < 0.01,
            "a lion inside the drawn burst pays its authored damage exactly once, not {inside:.1}"
        );
        // CLEAR of it: his energy is his own.
        let clear = walk(drop_x + 300.0);
        assert!((clear - 0.0).abs() < 0.01, "a lion a screen-arm clear of the burst pays nothing, not {clear:.1}");
        // MET IN THE AIR: the direct hit pays once, and the puff that
        // starts at that spot does not ask him again.
        let met = walk(drop_x);
        assert!(
            (met - damage).abs() < 0.01,
            "a direct meet is one pay — the burst of the same body never doubles it, got {met:.1}"
        );
    }

    /// THE BODY'S OWN RECORD SAYS WHAT IT SOUNDS LIKE (the user,
    /// 2026-12-11, at RAN.01's arena: "boss fight has no voices, (no
    /// attack, no pocisk fly, no explosion) check it that something leave
    /// in files"). It does leave them, and this is where they are read:
    /// his `POCISK` writes `[A_RZUT] sample=7` with `1,20,ATC_ON, smpauto`
    /// on its FIRST row — `swist.wav`, the whoosh, on the very row its
    /// area opens — and `[A_DEAD] sample=8` with `2,200, smpauto` —
    /// `trzas.wav`, 200 ms into the burst's own rows. Walked as the game
    /// walks a dropped body, the asks are one per state, at the seconds
    /// those rows state, and the flight asks on the tick the body is let
    /// go. Nothing here is invented: the two numbers and the two moments
    /// are the record's, and the level's sound table carries both rows
    /// already.
    #[test]
    fn the_thrown_body_asks_the_sounds_its_own_record_writes() {
        let level = level_records("ran-01");
        let bird_index = level.manifest.objects.iter().position(|o| o.kind == "SEP_RAN").expect("the level's own bird");
        let bird = &level.manifest.objects[bird_index];
        let props = Tunables::default();
        let record = ThrowRecord::carried_by(&level.manifest.objects, "POCISK", bird.pos, &props)
            .expect("the body his own record carries");
        let object = &level.manifest.objects[record.src_index];
        let (row_fly, _) = object.anims[record.flight].sound.clone().expect("[A_RZUT] names its sample");
        let (row_burst, _) =
            object.anims[record.smoke.expect("the burst it draws")].sound.clone().expect("[A_DEAD] names its sample");
        assert_eq!(row_fly, 7, "the whoosh is row 7 of this level's list (`swist.wav`)");
        assert_eq!(row_burst, 8, "and the burst is row 8 (`trzas.wav`)");

        let terrain = Terrain::from_polylines(&[vec![pt(0, 339), pt(20_000, 339)]], 800.0);
        let mut body = Thrown::dropped(ThrowSpec {
            record: &record,
            start: (14_700.0, 240.0),
            facing: Facing::Left,
            id: 11,
            thrower: Some(bird_index),
            damage: 20.0,
            props,
        });
        let mut asked: Vec<(f32, u32)> = Vec::new();
        let mut landed_at: Option<f32> = None;
        let mut ticks = 0usize;
        while body.alive() && ticks < 2_000 {
            let at = ticks as f32 * PHYS_DT;
            body.advance_playback(object, PHYS_DT);
            if let Some(row) = body.sound_of_the_running_state(object) {
                // Stated against the state it belongs to: the flight's own
                // clock, and from the tick the ground took the body, the
                // burst's.
                asked.push((landed_at.map_or(at, |stopped| at - stopped), row));
            }
            body.step(PHYS_DT, &terrain, (30_000.0, 900.0));
            if !body.flying() && landed_at.is_none() {
                landed_at = Some((ticks as f32 + 1.0) * PHYS_DT);
            }
            ticks += 1;
        }
        assert_eq!(asked.len(), 2, "one ask for the flight and one for the burst, got {asked:?}");
        let (at_fly, row1) = asked[0];
        let (at_burst, row2) = asked[1];
        assert_eq!((row1, row2), (7, 8), "in the order the record's states run");
        assert!(at_fly < 2.0 * PHYS_DT, "the flight asks on the tick the body is let go, at {at_fly:.4} s");
        assert!(
            (at_burst - crate::rows::seconds_of_ms(200.0, TIME_FEED_SCALE)).abs() < 2.0 * PHYS_DT,
            "the burst asks 200 row-ms into its rows, as its `2,200, smpauto` says — the same \
             clock its own pictures walk on, {TIME_FEED_SCALE}× faster than the physics clock — \
             got {at_burst:.3} s"
        );
    }

    fn pt(left: i32, top: i32) -> PointI32 {
        PointI32 { left, top }
    }

    fn ground() -> Terrain {
        Terrain::from_polylines(&[vec![pt(-100, 680), pt(5000, 680)]], 700.0)
    }

    /// The class record as ZARIA.01 writes it: the fruit's own flight,
    /// its 0.35 s of smoke, and the one launch word its rows wrote.
    fn fruit() -> ThrowRecord {
        ThrowRecord {
            src_index: 0,
            flight: 0,
            smoke: Some(1),
            launch: (1200.0, -300.0),
            own_force: None,
            smoke_seconds: 0.35,
        }
    }

    /// The record's flight never ends (`WAIT K_NEVER`), so the ground is
    /// what ends it — and what it ends into is the record's `A_DEAD`.
    #[test]
    fn a_thrown_body_arcs_and_the_ground_ends_its_flight() {
        let terrain = ground();
        let world = (2240.0, 760.0);
        let mut thrown_item = Thrown::new(&fruit(), (400.0, 650.0), Facing::Right, 1, Tunables::default());
        assert!(thrown_item.flying() && thrown_item.alive());

        // It goes up first: the launch word's y side is upward, and the
        // body is under the world's gravity from its first tick.
        let mut top: f32 = 650.0;
        for _ in 0..24 {
            thrown_item.step(PHYS_DT, &terrain, world);
            top = top.min(thrown_item.pos().1);
        }
        assert!(thrown_item.pos().0 > 400.0, "it travels the way it was thrown");
        assert!(top < 650.0 - 5.0, "and it rises before it falls: apex y={top:.0}");

        // Then it comes down and the ground takes it, at the line the
        // swept query answers, and it is spent: no more travelling, and
        // the smoke of its own record begins.
        let mut steps = 0;
        while thrown_item.flying() && steps < 2000 {
            thrown_item.step(PHYS_DT, &terrain, world);
            steps += 1;
        }
        assert!(!thrown_item.flying(), "the ground ends a flight that nothing else met");
        assert!((thrown_item.pos().1 - 680.0).abs() < 0.01, "it is set down on the ground line");
        assert!(thrown_item.flown() < FLIGHT_GUARD, "and it was the ground, not the guard");
        // …inside the reach of an arm: the class word at full size would
        // carry this body off the level instead.
        assert!(
            thrown_item.pos().0 < 400.0 + 400.0,
            "and it came down within his arm: {:.0} px",
            thrown_item.pos().0 - 400.0
        );
        assert!(thrown_item.alive(), "the smoke is still to be drawn");

        // The smoke runs the length of the record's own `A_DEAD` rows,
        // then the body is gone.
        let mut smoked = 0;
        while thrown_item.alive() && smoked < 2000 {
            thrown_item.step(PHYS_DT, &terrain, world);
            smoked += 1;
        }
        assert!(!thrown_item.alive(), "the puff is over and the caller takes it out");
        assert!((smoked as f32 * PHYS_DT - 0.35).abs() < 0.02, "for exactly the rows the record writes");
    }

    /// `JAJO.MOV` of one level of this set comments every row of its
    /// `A_DEAD` out: a body of that record, once it lands, is simply
    /// gone — no smoke to wait out.
    #[test]
    fn a_record_that_writes_no_smoke_ends_at_the_ground() {
        let egg = ThrowRecord {
            src_index: 0,
            flight: 0,
            smoke: None,
            launch: (1200.0, -300.0),
            own_force: None,
            smoke_seconds: 0.0,
        };
        let terrain = ground();
        let mut thrown_item = Thrown::new(&egg, (400.0, 650.0), Facing::Right, 2, Tunables::default());
        let mut steps = 0;
        while thrown_item.flying() && steps < 2000 {
            thrown_item.step(PHYS_DT, &terrain, (2240.0, 760.0));
            steps += 1;
        }
        assert!(!thrown_item.alive(), "it is spent and there is nothing after it");
    }

    /// The record's `F` word is a CLASS word — the same line is in the
    /// script of all 18 of the level's fruit — so it says what a `POCISK`
    /// throw LOOKS like and not how hard this lion's arm is. The line is
    /// kept and the size is the engine's: the arc still rises on the
    /// record's 4:1 ratio, and the fruit comes down inside the screen the
    /// player is watching instead of two thirds of a kilometre of level.
    #[test]
    fn the_fruit_flies_the_records_line_at_the_reach_of_his_arm() {
        let terrain = ground();
        let mut thrown_item = Thrown::new(&fruit(), (400.0, 654.0), Facing::Right, 1, Tunables::default());
        let mut steps = 0;
        let mut rise: f32 = 0.0;
        while thrown_item.flying() && steps < 2000 {
            thrown_item.step(PHYS_DT, &terrain, (2240.0, 760.0));
            rise = rise.max(654.0 - thrown_item.pos().1);
            steps += 1;
        }
        let reach = thrown_item.pos().0 - 400.0;
        assert!((150.0..260.0).contains(&reach), "the reach of an arm, not of the class word: {reach:.0} px");
        // `F 1200,-300` at 620 px/s of forward is 155 px/s of lift: 9 px
        // of rise. The word's full size would be 37 px, and a throw with
        // no line in it at all would be 0 — the record's shape, at the
        // arm's size.
        assert!((7.0..13.0).contains(&rise), "the record's 4:1 line, at the arm's size: {rise:.0} px of rise");
    }

    /// The record's x word follows the thrower's direction — the same
    /// direction word the reference scales the pull by — and a body that
    /// leaves the map leaves the level with it.
    #[test]
    fn a_thrown_body_follows_the_thrower_and_the_maps_edge_ends_it() {
        let terrain = ground();
        let mut left = Thrown::new(&fruit(), (400.0, 650.0), Facing::Left, 3, Tunables::default());
        for _ in 0..20 {
            left.step(PHYS_DT, &terrain, (2240.0, 760.0));
        }
        assert!(left.pos().0 < 400.0, "thrown left, it travels left");

        let mut off = Thrown::new(&fruit(), (400.0, 650.0), Facing::Right, 4, Tunables::default());
        let mut steps = 0;
        while off.alive() && steps < 4000 {
            off.step(PHYS_DT, &terrain, (500.0, 760.0));
            steps += 1;
        }
        assert!(!off.alive(), "out of the map's width it is out of the level");
        assert!(off.pos().0 > 500.0);
    }

    /// A body that found no ground under it — a pit in the level, which
    /// this level has several — leaves the level. The flight ends as a
    /// flight, not as a landing: it is over, and there is nothing left to
    /// draw, because there is no place in the level to draw a puff at.
    #[test]
    fn a_body_that_falls_past_the_world_leaves_the_level() {
        let terrain = Terrain::from_polylines(&[vec![pt(-100, 680), pt(300, 680)]], 700.0);
        let mut thrown_item = Thrown::new(&fruit(), (290.0, 650.0), Facing::Right, 10, Tunables::default());
        let mut steps = 0;
        while thrown_item.flying() && steps < 2000 {
            thrown_item.step(PHYS_DT, &terrain, (2240.0, 760.0));
            steps += 1;
        }
        assert!(!thrown_item.flying(), "out of the bottom of the world it is gone");
        assert!(!thrown_item.alive(), "and nothing is left to draw");
        assert!(thrown_item.pos().1 > 760.0, "it left the level's height: y={:.0}", thrown_item.pos().1);
    }

    /// An animal's throw is aimed, not fired: the body is let go so that
    /// it ARRIVES at the thing the animal is aimed at. The case the
    /// record's own word cannot do is the one ZARIA.01 actually offers —
    /// a bird on a ledge throwing at a lion standing on that same ledge,
    /// whose chest is 32 px ABOVE the bird's hand and 160 px away. The
    /// arc is also an arc: it stays in the air for the time it was aimed
    /// to take, which is the time the lion has to see it and step away.
    #[test]
    fn an_animals_throw_arrives_where_it_is_aimed() {
        let terrain = ground();
        let (hand, target) = ((300.0, 650.0), (460.0, 618.0));
        let rec = fruit();
        let mut egg = Thrown::aimed_at(
            ThrowSpec {
                record: &rec,
                start: hand,
                facing: Facing::Right,
                id: 5,
                thrower: Some(7),
                damage: 10.0,
                props: Tunables::default(),
            },
            target,
        );
        assert_eq!(egg.thrower(), Some(7), "it is the animal's own body");
        assert_eq!(egg.damage(), 10.0, "and it costs the lion the animal's bite");

        let mut steps = 0;
        let (mut near, mut near_at) = (f32::MAX, 0.0);
        while egg.flying() && steps < 400 {
            egg.step(PHYS_DT, &terrain, (2240.0, 760.0));
            let distance = (egg.pos().0 - target.0).hypot(egg.pos().1 - target.1);
            if distance < near {
                (near, near_at) = (distance, steps as f32 * PHYS_DT);
            }
            steps += 1;
        }
        assert!(near < 4.0, "it arrives at what it was aimed at: {near:.1} px off");
        assert!(
            (near_at - THROW_SECONDS).abs() < 3.0 * PHYS_DT,
            "and it gets there in the time it was aimed to take: {near_at:.2} s"
        );
        assert!(egg.pos().1 > 680.0 - 1.0, "…and in the end the ground takes it");
    }

    /// A body thrown at something BELOW the thrower is the easy half of
    /// the aim: it never stops falling, and it arrives at the point too.
    #[test]
    fn a_throw_aimed_below_the_animal_arrives_there() {
        let terrain = ground();
        let (hand, target) = ((300.0, 450.0), (480.0, 618.0));
        let rec = fruit();
        let mut egg = Thrown::aimed_at(
            ThrowSpec {
                record: &rec,
                start: hand,
                facing: Facing::Right,
                id: 6,
                thrower: Some(8),
                damage: 10.0,
                props: Tunables::default(),
            },
            target,
        );
        let mut steps = 0;
        let (mut near, mut near_at) = (f32::MAX, 0.0);
        while egg.flying() && steps < 400 {
            egg.step(PHYS_DT, &terrain, (2240.0, 760.0));
            let distance = (egg.pos().0 - target.0).hypot(egg.pos().1 - target.1);
            if distance < near {
                (near, near_at) = (distance, steps as f32 * PHYS_DT);
            }
            steps += 1;
        }
        assert!(near < 4.0, "down is aimed just as well: {near:.1} px off");
        assert!((near_at - THROW_SECONDS).abs() < 3.0 * PHYS_DT);
    }

    /// What that aim buys the lion: the walk. The body is aimed at where
    /// he stands, and at the speed he walks he is 99 px down the path by
    /// the time it gets there — so an animal's throw is answered the same
    /// way every other hazard of this level is: by moving. An animal that
    /// aimed where its target was GOING would take that answer away, and
    /// that is why no lead is in this engine.
    #[test]
    fn a_lion_that_keeps_walking_is_not_met_by_the_body() {
        let terrain = ground();
        let (hand, stood) = ((300.0, 650.0), (460.0, 618.0));
        let rec = fruit();
        let mut egg = Thrown::aimed_at(
            ThrowSpec {
                record: &rec,
                start: hand,
                facing: Facing::Right,
                id: 9,
                thrower: Some(7),
                damage: 10.0,
                props: Tunables::default(),
            },
            stood,
        );
        let walk = 180.0; // the lion's own walking speed
        let mut steps = 0;
        let mut gap = f32::MAX;
        while egg.flying() && steps < 400 {
            egg.step(PHYS_DT, &terrain, (2240.0, 760.0));
            // His body, 20 px each way and from his feet up: the same
            // box the game meets a thrown body with.
            let lx = stood.0 + walk * steps as f32 * PHYS_DT;
            let (bx0, by0, bx1, by1) = (lx - 20.0, 680.0 - 92.0, lx + 20.0, 680.0 - 32.0);
            let dx = (bx0 - egg.pos().0).max(egg.pos().0 - bx1).max(0.0);
            let dy = (by0 - egg.pos().1).max(egg.pos().1 - by1).max(0.0);
            gap = gap.min((dx * dx + dy * dy).sqrt());
            steps += 1;
        }
        assert!(gap > 60.0, "he was never where it landed: closest it came was {gap:.0} px");
    }

    /// The two records of the same class are not the same record: the
    /// free-placed fruit the level hangs on its trees, and the egg a
    /// bird's own record carries at the bird. The lion's throw reads the
    /// first; the animal's reads the second, and is drawn from the art
    /// its line names.
    #[test]
    fn the_fruit_and_the_egg_a_bird_carries_are_read_apart() {
        let flight = |sheet: &str| ObjectAnim {
            state: "A_RZUT".into(),
            sheet: sheet.into(),
            frame: 0,
            mirrored: false,
            timeline: vec![(0, 1, false), (0, 1, false)],
            atc: Vec::new(),
            contact: None,
            // The level's own word for what this state sounds like; these
            // fixtures are about the body, not the sound.
            sound: None,
            // The `time=` word is the box's own open-for; these fixtures are
            // about the body. (The schema fixture pins it below.)
            time: None,
            signals: Vec::new(),
            loops: Vec::new(),
            launch: vec![(0, 1200.0, -300.0)],
            by_x: false,
            solid: None,
            gate: None,
            transitions: Vec::new(),
            physics: None,
        };
        let objects = vec![
            PlacedObject {
                kind: "POCISK".into(),
                pos: pt(85, 532),
                raw: false,
                collision: Vec::new(),
                anims: vec![flight("pocisk_kokos")],
                bounds: None,
                scope: Vec::new(),
                damage: None,
                energy: None,
                power: None,
                sound: None,
                physics: None,
                group: None,
                attached_to: None,
                plane: Some(2),
                params: Vec::new(),
                lions_own: false,
            },
            PlacedObject {
                kind: "POCISK".into(),
                pos: pt(2120, 200),
                raw: false,
                collision: Vec::new(),
                anims: vec![flight("pocisk_jajo")],
                bounds: None,
                scope: Vec::new(),
                damage: None,
                energy: None,
                power: None,
                sound: None,
                physics: None,
                group: None,
                attached_to: Some(pt(2120, 200)),
                plane: Some(2),
                params: Vec::new(),
                lions_own: false,
            },
        ];
        let fruit = ThrowRecord::find(&objects, "POCISK", &Tunables::default()).expect("the level places fruit");
        assert_eq!(fruit.src_index, 0, "the free-placed record speaks for the class");
        let egg = ThrowRecord::carried_by(&objects, "POCISK", pt(2120, 200), &Tunables::default())
            .expect("that bird's record carries one");
        assert_eq!(egg.src_index, 1, "drawn from the art its own line names");
        assert!(
            ThrowRecord::carried_by(&objects, "POCISK", pt(300, 450), &Tunables::default()).is_none(),
            "and a bird whose record wrote none carries nothing"
        );
    }

    /// The fruit is let go at the picture, not at the keypress: the tick
    /// the game releases on is the tick the window starts drawing the
    /// LAST frame of the `throw` sheet. Measured off the sheet, frames
    /// 0..6 of the gesture still carry the 12×13 fruit in the hand (it
    /// is the same sprite the level's trees hang), and the last two draw
    /// the arm finished with nothing in it — so the row the art opens
    /// the hand and the row the physics lets go are one row.
    #[test]
    fn the_fruit_is_let_go_as_the_last_picture_of_the_throw_begins() {
        let manifest = zaria();
        let timeline = find_timeline(&manifest.animations, "A_RZUT", "throw").cloned().expect("A_RZUT rows");
        let (rows, release) = throw_state_ticks(&timeline);
        assert_eq!(timeline.timeline.len(), 8, "the authored gesture is eight rows");
        assert!(timeline.timeline.iter().all(|(_, hold_ms)| *hold_ms == 300), "eight rows of 300 ms");
        assert_eq!(rows, 72, "…played at the state-feed scale this engine uses");
        assert!(
            (rows - 9..rows).contains(&release),
            "the hand opens inside the last row — the empty arm — and not before it"
        );

        // Driven exactly as the draw path drives a state, frame 7 — the
        // first empty hand — is on screen from precisely that tick and
        // from no earlier one. The release is read off the same row
        // clock on purpose: the two cannot drift apart.
        let mut animator = Animator::new();
        animator.set_timeline(&timeline, Tempo::Cycle(rows as f32 * PHYS_DT));
        let mut first_empty_hand = None;
        for tick in 1..=rows {
            if animator.advance(PHYS_DT) == timeline.timeline.len() - 1 && first_empty_hand.is_none() {
                first_empty_hand = Some(tick);
            }
        }
        assert_eq!(first_empty_hand, Some(release), "the picture opens the hand at the tick the physics lets go");
    }

    /// THE BODY THE LEVEL'S OWN BIRD CARRIES IS LET GO OF, NOT THROWN
    /// (the user's eleventh word on RAN.01, 2026-12-07: "the vulture
    /// should take flight and drop bombs on the lion walking on the
    /// ground"). RAN.01 attaches a `POCISK` to its own `SEP_RAN`, and that
    /// body's `A_RZUT` row writes no `m` word — no impulse for a throwing
    /// arm — while its state states a force of its own, `G=0,65`. A row
    /// with a force and no impulse is the record saying *let go of it*,
    /// not *throw it*, so the body is flown under what its own state
    /// states and not under the world's gravity: two seconds of its own
    /// `G` is ~130 px down, where the world's 1 800 px/s² would have put
    /// it on the arena's floor in a third of a second and the lion would
    /// never have seen it come.
    #[test]
    fn a_body_the_levels_own_bird_lets_go_of_falls_under_its_own_record() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/ran-01");
        let text = std::fs::read_to_string(dir.join("manifest.ron")).expect("cooked RAN.01 manifest (test needs it)");
        let manifest: Manifest = ron::from_str(&text).expect("parse manifest.ron");
        let (index, egg) = manifest
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.kind.eq_ignore_ascii_case("POCISK") && object.attached_to.is_some())
            .expect("RAN.01 attaches a body to its own bird");
        let props = Tunables::default();
        let record = ThrowRecord::of(index, egg, &props).expect("the attached body's flight state is readable");
        assert_eq!(record.launch, (0.0, 0.0), "its own row states no impulse for any arm");
        assert_eq!(record.own_force, Some((0.0, 65.0)), "…and states its force instead: the record's own `G`");
        // No ground: this is the fall alone, measured against the force.
        let empty = Terrain::from_polylines(&[], 1_000.0);
        let mut body = Thrown::dropped(ThrowSpec {
            record: &record,
            start: (14_800.0, 189.0),
            facing: Facing::Right,
            id: 1,
            thrower: Some(index),
            damage: 20.0,
            props,
        });
        for _ in 0..(2.0 / PHYS_DT) as u32 {
            body.step(PHYS_DT, &empty, (28_880.0, 4_000.0));
        }
        assert!(body.flying(), "what ends this flight is the ground or the map's edge, never the guard");
        let fallen = body.foot_line - 189.0;
        assert!(
            (fallen - 130.0).abs() < 5.0,
            "two seconds under its own 65 px/s² is ~130 px of fall, not {fallen:.0} — the world's gravity has no say here"
        );
    }

    /// The cooked level, read the way the game reads it: a crown's
    /// contract is its own record, not this engine's invention, so the
    /// test reads that record off the shipped bundle.
    fn zaria() -> Manifest {
        crate::level::cached_manifest("zaria-01")
    }
}
