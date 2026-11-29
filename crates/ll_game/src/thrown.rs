//! Thrown bodies: what leaves a hand and flies.
//!
//! The authored class is `POCISK` — the fruit the lion picks off the
//! trees, and the eggs the `SEP` birds carry — and both records are the
//! same three states: `[A_WISI]` the body hanging where it was placed,
//! held until it is touched (`A_RZUT(1)=K_GEN1`), `[A_RZUT]` the
//! flight, and `[A_DEAD]` the smoke it turns into. What the flight is
//! made of is one row word, the same in both scripts:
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
//! Three things the record does not say, which this engine answers:
//!
//! - **how hard the throw is**. The pair is read at the unit this engine
//!   already reads the lion's own impulse words in (`I -320,-250` of
//!   `A_DOSTAL` is 320 px/s and 250 px/s, verbatim), and the fruit then
//!   falls under the WORLD's gravity — the pair the lion's own body is
//!   under — not the `G=0,80` of the state. At 80 px/s² that same launch
//!   floats for 7.5 s and crosses 9000 px: a throw that never comes down
//!   is not a throw. ENGINE LAW, and the standing steer (playable before
//!   exact) is what chooses the world's gravity here.
//! - **what ends it**: `WAIT K_NEVER` says the flight does not stop on
//!   its own. So it ends when the body meets an animal (the reference's
//!   answer entry for `POCISK` SPENDS the object on meeting), when it
//!   meets ground, when it leaves the map, or after `FLIGHT_GUARD`.
//! - **what it costs the thrower**: nothing in the record. The caller
//!   spends the fruit at the row where the hand opens, so a throw cut
//!   short by a blow costs nothing, and nothing throws what it is not
//!   holding.

use ll_cook::manifest::{ObjectAnim, PlacedObject, frame_at};

use crate::creatures::{TIME_FEED_SCALE, anim_seconds, timeline_of};
use crate::lion::{Animator, Facing, GRAVITY_FALL, GRAVITY_RISE, Tempo};
use crate::terrain::Terrain;

/// Safety net on a flight that meets nothing: an authored `A_RZUT` ends
/// with `WAIT K_NEVER`, so nothing in the record would ever take the body
/// out. Nothing a player can see of this level is further away than this.
pub const FLIGHT_GUARD: f32 = 4.0;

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
    /// thrower's facing is applied to the x side.
    pub launch: (f32, f32),
    /// Wall-clock length of the record's `A_DEAD` rows: 0 when it writes
    /// none, which is what `JAJO.MOV` does (its smoke lines are all
    /// commented out) — an egg that lands simply stops being there.
    pub smoke_seconds: f32,
}

impl ThrowRecord {
    /// The record for a thrown class, by the placement's authored kind.
    /// `None` when the level places none of it, or places it without
    /// ever writing a flight: then nothing of this class can be thrown.
    pub fn find(objects: &[PlacedObject], kind: &str) -> Option<Self> {
        for (i, o) in objects.iter().enumerate() {
            if !o.kind.eq_ignore_ascii_case(kind) || o.raw {
                continue;
            }
            let Some(flight) = o.anims.iter().position(flight_state) else {
                continue;
            };
            let launch = o.anims[flight].launch.first().map(|&(_, dx, dy)| (dx, dy))?;
            let smoke = o
                .anims
                .iter()
                .position(|a| a.state.eq_ignore_ascii_case("A_DEAD") && !a.timeline.is_empty());
            return Some(Self {
                src_index: i,
                flight,
                smoke,
                launch,
                smoke_seconds: smoke.map_or(0.0, |i| anim_seconds(&o.anims[i])),
            });
        }
        None
    }
}

/// An `A_RZUT` this engine can fly: the state exists and its own rows
/// gave the body a velocity.
fn flight_state(a: &ObjectAnim) -> bool {
    a.state.eq_ignore_ascii_case("A_RZUT") && !a.launch.is_empty()
}

/// One body in the air (or in its smoke).
pub struct Thrown {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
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
    /// The body's own strike id. `Creature::hit_by_lion` takes one hit
    /// per id, so one thrown body reaches an animal once however long it
    /// crosses it — and a second animal on the same line is still there
    /// to be reached until the body is spent.
    id: u32,
    /// Flight clock, and — once the body is spent — the smoke's own.
    elapsed: f32,
    /// Seconds the flight lasted, kept after it ends for whoever reports
    /// the body coming down.
    flown: f32,
    smoked: bool,
    /// False once the smoke has run out: the caller takes it out.
    alive: bool,
    /// The row clock of whichever state is drawing, shared with every
    /// other state in the game (`lion::Animator`).
    animator: Animator,
    entry: usize,
}

impl Thrown {
    /// Let go with it: the launch is the record's, the x side turned by
    /// the thrower's facing exactly as the reference's direction word
    /// turns it, and the body is already falling under the world's
    /// gravity from its first tick.
    pub fn new(record: &ThrowRecord, at: (f32, f32), facing: Facing, id: u32) -> Self {
        let dir = if facing == Facing::Right { 1.0 } else { -1.0 };
        Self {
            x: at.0,
            y: at.1,
            vx: record.launch.0 * dir,
            vy: record.launch.1,
            facing,
            src_index: record.src_index,
            flight: record.flight,
            smoke: record.smoke,
            smoke_seconds: record.smoke_seconds,
            id,
            elapsed: 0.0,
            flown: 0.0,
            smoked: false,
            alive: true,
            animator: Animator::new(),
            entry: 0,
        }
    }

    /// The body's point is its bottom-centre — the same convention the
    /// animals' bodies use (`creatures::Creature::body_box`) — so the
    /// swept landing sets the fruit down on its own bottom line.
    pub fn pos(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// The placement this body's art comes from.
    pub fn src_index(&self) -> usize {
        self.src_index
    }

    /// Still in the air: the only phase that reaches what it meets.
    pub fn flying(&self) -> bool {
        !self.smoked
    }

    /// How long the flight has lasted, or lasted before it was spent.
    pub fn flown(&self) -> f32 {
        self.flown
    }

    /// Whether the caller still has to draw it.
    pub fn alive(&self) -> bool {
        self.alive
    }

    /// This body met an animal and is spent: the smoke of its own record
    /// starts at the place it stopped, and the flight is over. A record
    /// that writes no smoke (`JAJO.MOV` comments its `A_DEAD` lines out)
    /// simply stops being there.
    pub fn spend(&mut self) {
        if self.smoked {
            return;
        }
        self.smoked = true;
        self.elapsed = 0.0;
        self.vx = 0.0;
        self.vy = 0.0;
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
        if self.elapsed >= FLIGHT_GUARD || self.x < 0.0 || self.x > world.0 || self.y > world.1 {
            self.alive = false;
            return false;
        }
        let g = if self.vy < 0.0 { GRAVITY_RISE } else { GRAVITY_FALL };
        self.vy += g * dt;
        let from = self.y;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        // The ground takes it, as it takes the lion: the same swept
        // query, from where it was to where it is going.
        if self.vy > 0.0
            && let Some((_, y)) = terrain.surface_below(self.x, from, self.y)
        {
            self.y = y;
            self.spend();
        }
        self.alive
    }

    /// Advance the state that draws this body. Fed from the physics tick
    /// rather than the render frame, so the smoke runs at the same speed
    /// in a recorded run and a live one. Both states are played ONCE and
    /// their last row held: a flight has nothing to repeat, and a puff of
    /// smoke does not start again.
    pub fn advance_playback(&mut self, obj: &PlacedObject, dt: f32) {
        let Some(state) = (if self.smoked { self.smoke } else { Some(self.flight) }) else {
            return;
        };
        let anim = &obj.anims[state];
        if anim.timeline.is_empty() {
            return;
        }
        self.animator.set_timeline(&timeline_of(anim), Tempo::LegacyHold);
        self.entry = self.animator.advance_entry(dt * TIME_FEED_SCALE);
    }

    /// What to draw right now: (anim index, frame index, mirror flag),
    /// in the shape the animal draw path uses. The flight is the record's
    /// one fruit frame held (`A_RZUT` draws the body itself), the smoke
    /// walks the rows of the record's `A_DEAD`.
    pub fn frame_to_draw(&self, obj: &PlacedObject) -> (usize, usize, bool) {
        let state = if self.smoked { self.smoke } else { Some(self.flight) };
        let Some(state) = state else {
            let anim = &obj.anims[self.flight];
            return (self.flight, anim.frame as usize, anim.mirrored);
        };
        let anim = &obj.anims[state];
        let entry = self.entry.min(anim.timeline.len().saturating_sub(1));
        // A `NO_ART` pacing entry keeps the picture on screen, as it does
        // for every other state here (`creatures::current_frame`).
        let (frame, authored) = frame_at(&anim.timeline, entry)
            .unwrap_or((anim.frame as usize, anim.mirrored));
        (state, frame, authored == (self.facing == Facing::Right))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::PHYS_DT;
    use ll_cook::manifest::PointI32;

    fn pt(x: i32, y: i32) -> PointI32 {
        PointI32 { x, y }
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
            smoke_seconds: 0.35,
        }
    }

    /// The record's flight never ends (`WAIT K_NEVER`), so the ground is
    /// what ends it — and what it ends into is the record's `A_DEAD`.
    #[test]
    fn a_thrown_body_arcs_and_the_ground_ends_its_flight() {
        let terrain = ground();
        let world = (2240.0, 760.0);
        let mut t = Thrown::new(&fruit(), (400.0, 650.0), Facing::Right, 1);
        assert!(t.flying() && t.alive());

        // It goes up first: the launch word's y side is upward, and the
        // body is under the world's gravity from its first tick.
        let mut top: f32 = 650.0;
        for _ in 0..24 {
            t.step(PHYS_DT, &terrain, world);
            top = top.min(t.pos().1);
        }
        assert!(t.pos().0 > 400.0, "it travels the way it was thrown");
        assert!(top < 650.0 - 20.0, "and it rises before it falls: apex y={top:.0}");

        // Then it comes down and the ground takes it, at the line the
        // swept query answers, and it is spent: no more travelling, and
        // the smoke of its own record begins.
        let mut steps = 0;
        while t.flying() && steps < 2000 {
            t.step(PHYS_DT, &terrain, world);
            steps += 1;
        }
        assert!(!t.flying(), "the ground ends a flight that nothing else met");
        assert!((t.pos().1 - 680.0).abs() < 0.01, "it is set down on the ground line");
        assert!(t.flown() < FLIGHT_GUARD, "and it was the ground, not the guard");
        assert!(t.alive(), "the smoke is still to be drawn");

        // The smoke runs the length of the record's own `A_DEAD` rows,
        // then the body is gone.
        let mut smoked = 0;
        while t.alive() && smoked < 2000 {
            t.step(PHYS_DT, &terrain, world);
            smoked += 1;
        }
        assert!(!t.alive(), "the puff is over and the caller takes it out");
        assert!(
            (smoked as f32 * PHYS_DT - 0.35).abs() < 0.02,
            "for exactly the rows the record writes"
        );
    }

    /// `JAJO.MOV` — the egg the SEP birds throw — has its smoke lines
    /// commented out: what lands there simply stops being there.
    #[test]
    fn an_egg_whose_record_writes_no_smoke_simply_stops() {
        let egg = ThrowRecord {
            src_index: 0,
            flight: 0,
            smoke: None,
            launch: (1200.0, -300.0),
            smoke_seconds: 0.0,
        };
        let terrain = ground();
        let mut t = Thrown::new(&egg, (400.0, 650.0), Facing::Right, 2);
        let mut steps = 0;
        while t.flying() && steps < 2000 {
            t.step(PHYS_DT, &terrain, (2240.0, 760.0));
            steps += 1;
        }
        assert!(!t.alive(), "it is spent and there is nothing after it");
    }

    /// The record's x word follows the thrower's direction — the same
    /// direction word the reference scales the pull by — and a body that
    /// leaves the map leaves the level with it.
    #[test]
    fn a_thrown_body_follows_the_thrower_and_the_maps_edge_ends_it() {
        let terrain = ground();
        let mut left = Thrown::new(&fruit(), (400.0, 650.0), Facing::Left, 3);
        for _ in 0..20 {
            left.step(PHYS_DT, &terrain, (2240.0, 760.0));
        }
        assert!(left.pos().0 < 400.0, "thrown left, it travels left");

        let mut off = Thrown::new(&fruit(), (400.0, 650.0), Facing::Right, 4);
        let mut steps = 0;
        while off.alive() && steps < 4000 {
            off.step(PHYS_DT, &terrain, (500.0, 760.0));
            steps += 1;
        }
        assert!(!off.alive(), "out of the map's width it is out of the level");
        assert!(off.pos().0 > 500.0);
    }
}
