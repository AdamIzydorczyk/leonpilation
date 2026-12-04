//! Scripted set pieces: the level's first interactive props, driven by
//! data the cook already baked — the palm-like `KATAPULT` that flings
//! the lion skyward, the `DRABINKA` ladder and `LINA` ropes that
//! unroll downward on touch, the `PALMA` palms that shake.
//!
//! The machine is exactly the authored row semantics (drab.mov/kat.mov):
//! a state whose first row says `WAIT <cond>` holds its rest frame;
//! `K_GEN1` (lion contact) releases it. A state with a `K_GEN1`
//! transition moves to that state (ladder A_UP → A_DROP unroll → via
//! AC_BREAK_NEXT → A_DOWN, a `K_NEVER` gate = hold the extended frame
//! forever). A gated state WITHOUT transitions — the catapult, the
//! palms — plays its one-shot cycle once and re-arms. ZARIA.02 writes
//! a second shape of wound machine: no `WAIT` row, but its rest
//! state's only start is keyed to the level's ask on the transition
//! itself (`is_asked_machine`, spelled `K_GEN1` by its signs and
//! plants and `K_GEN2` by its `TREE`) — the level's `A_KONEWKA` pour
//! answers it,
//! and grown plants become ground and springs. Only the impulses are
//! engine constants: the original's throw lives in the platform
//! (SOLID-family) code the reference project still lists as unmodeled,
//! so they are clean tuned values like the lion's own.

use ll_cook::manifest::{PlacedObject, PointI32};
use ll_render::{Sprite, SpriteMode, TexId};

use crate::assets::LevelAssets;
use crate::lion::{ClimbZone, Lion, PHYS_DT};

use crate::creatures::ask_at;
use crate::frame_box;
use crate::playback;
use crate::present::sheet_frame;
use crate::rows::{self, TIME_FEED_SCALE, row_seconds};
use crate::sound;
use crate::tunables::Tunables;

/// The catapult fling: apex ≈55 px above the plant (v²/2g against
/// the lion's rise gravity) — the arc tops out at the MIDDLE of the
/// stowed ladder (y≈550, inside its box 512..560) and never rises
/// above the prop, so the lion taps the ladder and falls back down
/// beside it, instead of sailing up into the tree line.
pub const FLING_VELOCITY: f32 = 420.0;

/// The fling's AIM: up-and-LEFT just enough to cross the ladder's
/// contact window (KATAPULT at x=300, stowed DRABINKA at x=180–232)
/// around mid-arc, and to LAND the lion beside the ladder — not fly
/// it past. The player can still steer ±80 around the aim (see
/// `Lion::launch_vx`). Keep the pair (FLING_VELOCITY, FLING_DRIFT_X)
/// in balance: any retune of one shifts the crossing point.
pub const FLING_DRIFT_X: f32 = -260.0;

/// Whether a placement is a scripted set piece: a machine the level
/// wound up, whose REST state — the first one its record carries, the
/// one it is drawn in and the one `Gadget::from_placed` holds — waits
/// behind a gate for the contact that starts it. ZARIA.01's machines
/// are all shaped like that: `PALMA`/`KATAPULT` `A_RUN` behind
/// `K_GEN1`, `DRABINKA`/`LINA` `A_UP` behind `K_GEN1`, `POCISK`
/// `A_WISI` and `KORONA` `A_IDLE` behind `K_NEVER`.
///
/// A gate further down the list is NOT a wound machine: it is a
/// condition inside a state some other body drives. The level's last
/// vulture is the case — `SEP2` gates its `A_DEAD` with `K_NEVER`,
/// which is the death that holds (`Creature::death_holds`), not a
/// machine waiting to start. Claiming such an object as a gadget froze
/// it on its rest frame, drawn by a machine that never moves, while
/// its own animal body went on chasing and hitting the lion.
pub fn is_gadget(obj: &PlacedObject) -> bool {
    obj.anims.first().is_some_and(|a| a.gate.is_some()) || is_asked_machine(obj)
}

/// The other shape of a wound machine, which ZARIA.02 writes: the rest
/// state carries NO `WAIT` line — it holds its picture because its own
/// rows key their only start to the level's ask
/// (`[A_IDLE] A_GROW(1)=K_GEN1`, `[A_TO_GROW] A_GROW(1)=K_GEN2`,
/// `[A_IDLE] A_MORPH…(1)=K_GEN1`).
/// That is the same waiting the `WAIT K_GEN1` gate says in `DRAB.MOV`,
/// spelled on the transition instead of the row, and the level's
/// `A_KONEWKA` pour is its answer (the user, 2026-12-03: the can
/// "should make the JBRANCH plants grow so the lion can jump on
/// them", and "that puring close rigno should invoke growing of
/// tree_tree"). The key's own name is the record's, never the
/// engine's (see `pour_ask`). The shape alone would claim animals,
/// balloons and boxes whose laws this engine has not written (the
/// census, docs/roadmap/v0.3-0.9.md §CENSUS), so the family names it
/// out: the ZTABL sign, the JBRANCH and TREE plants, and the roped
/// spring `JROPE`, whose law is written below (`spring_the_rope`, the
/// user, 2026-12-04: "line on the top should work like trampoline,
/// throw lion up sync with animation"). Nothing else.
fn is_asked_machine(obj: &PlacedObject) -> bool {
    is_plant(&obj.kind) || is_sign(&obj.kind) || is_rope_spring(&obj.kind)
}

/// The ZARIA.02 water-raised families. `JBRANCH` grows (and, grown,
/// is the authored platform and its own `A_JUMP` spring); `TREE` —
/// the tree at (750,660) under the can-taught sign at (780,630), in
/// the rhino's ground — grows into its authored `0,0;60,0` platform
/// (the user, 2026-12-03: "that pouring close rhino should invoke
/// growing of tree_tree"); `ZTABL` morphs to its answer number. None
/// is ever asked by the lion's body — see `gadget_touches`.
fn is_plant(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("JBRANCH") || kind.eq_ignore_ascii_case("TREE")
}

fn is_sign(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("ZTABL")
}

/// The roped spring: ZARIA.02's line across the gap at the top of the
/// level (`JROPE` at (490,230), the drawn line its `collision` carries
/// from (490,235) to (695,230), tied to the level's own ledge
/// (460,235)…(495,235)). The solution glossary names this prop a rope
/// (docs/research/lew-leon-internet.md) and its record draws it as a
/// strung head — the sheets are `jrope_bat1/2/3`. It is NOT the other
/// rope in this game: `LINA` is a climbable (see `climb_zone`) and
/// never a spring, and the two families stay separate.
fn is_rope_spring(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("JROPE")
}

/// The machines a lion CLIMBS: the `DRABINKA` ladders and `LINA` ropes
/// of both levels. One definition of that set, read by the two places
/// that ask it — the rung column (`climb_zone`) and the let-down that
/// comes before any column exists (`LETDOWN_SPEEDUP`).
fn is_climbable(kind: &str) -> bool {
    kind.eq_ignore_ascii_case("LINA") || kind.eq_ignore_ascii_case("DRABINKA")
}

/// The machines the watering can owns: the plants, the sign, and the
/// ladders its water teaches. The gate is not decoration — ZARIA.02's
/// `POCISK` fruit wait on the same `K_GEN1` the sign and plants do, so
/// a pour aimed without a family gate waters fruit and puts machines
/// in flight that the level hung for a throw. A word that reaches
/// everything is not the can's word (the user, 2026-12-03: pouring
/// where none of the puzzle stands "should do nothing").
fn is_cans_machine(kind: &str) -> bool {
    is_plant(kind) || is_sign(kind) || kind.eq_ignore_ascii_case("DRABINKA")
}

/// The families the lion's BODY never asks, whatever its position:
///
/// - the plant and the sign — their `K_GEN1` is the level's pour to
///   answer (see `tick_gadgets`). Brushing one would hand over the
///   puzzle the can exists for, and the level placed both out of a
///   mere jump's reach for exactly that reason;
/// - the roped spring — it asks its OWN question, a body CROSSING the
///   middle of its line with fall on him (`spring_the_rope`). The box
///   test would answer that for a walk off the ledge the line is tied
///   to, and its art box is the whole 460 px of a frame, not the line.
fn body_never_asks(kind: &str) -> bool {
    is_plant(kind) || is_sign(kind) || is_rope_spring(kind)
}

/// When the caught lion is released: a fraction of the one-shot
/// cycle. The plant bends (0–~60%), whips back up (~60–80%) and
/// settles (last fifth). Throwing AT the end forced the impulse to
/// wait for the settle — it dragged; ~0.8 releases him WITH the
/// upswing, while the recovery frames still play behind him.
pub(crate) const FLING_MOMENT: f32 = 0.8;

/// How much faster the engine plays a climbable's LET-DOWN than the
/// record writes it. ENGINE LAW over a record, on the user's word
/// (2026-12-04, from the same ZARIA.02 play: "ladder near sep have
/// little lag since ladder roll down"). `DRAB.MOV`'s `[A_DROP]` is
/// nine rows of 500…200 ms — 2 700 source ms, 0.675 s on this engine's
/// ÷4 row clock, and 0.625 s for the 8-row ropes of ZARIA.01 — and no
/// ladder or rope is climbable before those rows END: the `K_NEVER`
/// park is the extended art, and until it is drawn the rung column
/// has not reached the lion. Measured at ZARIA.02's ladder at (180,245)
/// with the Up key held through the fall: the ask at presented frame
/// 24, the park and the grip at frame 65 — 41 frames, 0.68 s, the
/// rows exactly. Nor is there an earlier grip to be had for the asking:
/// the rung column IS the extended art (`climb_zone` asks `parked`),
/// and mid-fall the drawn column's bottom still stands tens of px
/// above the platform he stands on — only the 56 px slack of `in_reach`
/// reaches it, for a row or two, and it would hand the lion a column
/// whose rungs move under him. What answers the report is therefore
/// the clock, not a new state: the same nine frames, in half the time
/// — their order, their number and their sound row (`[A_DROP]
/// sample=6`, `drab.wav` at the second row) unchanged. The same
/// licence the climb's own pace takes on the rows that draw it (§The
/// climb), and a named property, never an edit to the cooked records.
pub(crate) const LETDOWN_SPEEDUP: f32 = 2.0;

pub struct Gadget {
    /// Index into `manifest.objects`.
    pub src_index: usize,
    /// Which baked state of the object is live (starts at 0 = rest).
    state: usize,
    /// Gate engaged: draw the rest frame, wait for contact.
    held: bool,
    /// The properties this machine runs by — the values resolved for
    /// the level that placed it, from `from_placed`.
    t: Tunables,
    /// One-shot playback clock in real seconds.
    clock: f32,
    /// A caught lion: the plant is doing its full cocking gesture;
    /// the fling fires when the one-shot animation ENDS (see
    /// `take_fling`).
    pending_fling: bool,
    /// Set the tick the one-shot gesture completes.
    fling_ready: bool,
    /// Contact state last tick — PALMA crowns answer only the edge.
    was_touching: bool,
    /// Whether the lion's feet stood on this machine's grown platform
    /// last tick — the edge of leaving it is the plant's `A_JUMP(1)=
    /// K_GEN2` ask (see `tick_gadgets`).
    stood_on: bool,
    /// Whether he was in the air and descending last tick — with
    /// `stood_on` two ticks later this is the difference between a
    /// landing (the plant's trampoline ask) and a step onto its edge.
    falling_onto: bool,
    /// Whether his feet were above a spring line last tick — the
    /// crossing edge is what makes a landing a landing for a line that
    /// is not terrain (the roped spring, `spring_the_rope`).
    feet_above_line: bool,
    /// The row of the level's sound list this machine's running state
    /// asked for on this tick (`just_asked`), from its `sample=` and the
    /// `smpauto` written on one of its rows. `asked_state_done` keeps it
    /// to one ask per run of a state — a machine re-arms, and each run
    /// of its rows is one act.
    asked: Option<u32>,
    asked_done: bool,
}

impl Gadget {
    pub fn from_placed(src_index: usize, obj: &PlacedObject, t: Tunables) -> Option<Self> {
        is_gadget(obj).then(|| Self {
            src_index,
            state: 0,
            // The rest state holds — behind a `WAIT` gate, or asked by
            // its own keyed transition (see `is_asked_machine`). The
            // key's NAME is the record's: ZTABL/JBRANCH write
            // `K_GEN1`, `TREE` writes `K_GEN2` on its `[A_TO_GROW]`;
            // the engine asks no machine by a key it never wrote.
            held: obj.anims.first().is_some_and(|a| a.gate.is_some())
                || (is_asked_machine(obj)
                    && obj.anims.first().is_some_and(|a| a.transitions.iter().any(|(_, c)| c.starts_with("K_")))),
            clock: 0.0,
            pending_fling: false,
            fling_ready: false,
            was_touching: false,
            stood_on: false,
            falling_onto: false,
            feet_above_line: false,
            asked: None,
            asked_done: false,
            t,
        })
    }

    pub fn held(&self) -> bool {
        self.held
    }

    /// Let this machine down to the state that simply STAYS — the one its
    /// record parks behind (`K_NEVER`), which is exactly the state its
    /// own trigger reaches in play: a ladder or rope extended to the
    /// ground, ready to be gripped. Asked for by `--climbs-down` and
    /// nothing else, because a mechanism the level only reaches after a
    /// long route still has to be verifiable from one command, like every
    /// other part of it. `false` is a machine with no such state.
    pub fn park(&mut self, obj: &PlacedObject) -> bool {
        let Some(at) = obj.anims.iter().position(|a| a.gate.as_deref() == Some("K_NEVER")) else {
            return false;
        };
        self.state = at;
        self.held = true;
        self.clock = 0.0;
        true
    }

    /// Which of the placement's authored states this machine is in —
    /// the one its `clock` is playing, and the one whose SHEET its
    /// frames belong to. The level's machines change state as they
    /// work (`POCISK`'s `A_RZUT` throw and its `A_DEAD` smoke are
    /// different sheets), so the draw path has to be told which one.
    pub fn state_index(&self) -> usize {
        self.state
    }

    /// Per-tick contact plumbing. `PALMA` crowns answer only the
    /// rising EDGE: one brush is exactly one sway cycle, and standing
    /// on a crown never re-arms the machine — otherwise the lion
    /// would rattle it forever. Every other family answers while
    /// contact lasts (their machines self-lock once started).
    pub fn contact(&mut self, obj: &PlacedObject, touching: bool) -> bool {
        let edge_only = obj.kind.eq_ignore_ascii_case("PALMA");
        let fire = if edge_only { touching && !self.was_touching } else { touching };
        self.was_touching = touching;
        fire
    }

    /// True once a ladder/rope has reached its fully-extended parked
    /// state (the `K_NEVER` gate). That extended art is the climbable
    /// column — its rungs span the current frame's box.
    pub fn parked(&self, obj: &PlacedObject) -> bool {
        self.held && obj.anims[self.state].gate.as_deref() == Some("K_NEVER")
    }

    /// The row clock this machine plays its CURRENT state at: the
    /// level's ÷4 feed, except for a climbable's let-down, which the
    /// engine plays faster — the law and the record it overrides are on
    /// `LETDOWN_SPEEDUP`. Read from the live state instead of stored,
    /// so the frame draw, the hand-off at the end of the rows and the
    /// state's own sound ask can never disagree about what time it is.
    fn row_feed(&self, obj: &PlacedObject) -> f32 {
        if is_climbable(&obj.kind) && obj.anims[self.state].state == "A_DROP" {
            TIME_FEED_SCALE * self.t.letdown_speedup
        } else {
            TIME_FEED_SCALE
        }
    }

    /// What to draw: (frame index, authored mirror) of the live state.
    /// Authored `0,duration` pacing rows hold the current picture
    /// (the playback component resolves them), they are never drawn
    /// as an index.
    pub fn current_frame(&self, obj: &PlacedObject) -> (usize, bool) {
        let anim = &obj.anims[self.state];
        if self.held || anim.timeline.is_empty() {
            return playback::held_frame(anim, 0);
        }
        let feed = self.row_feed(obj);
        let mut acc = 0.0;
        let mut entry = anim.timeline.len() - 1;
        for (i, (_, d, _)) in anim.timeline.iter().enumerate() {
            acc += row_seconds(*d, feed);
            if self.clock < acc {
                entry = i;
                break;
            }
        }
        playback::held_frame(anim, entry)
    }

    /// Starting a state's rows again — its one-shot, a hand-off to the
    /// next state, or a spring machine re-arming. One run of a state's
    /// rows is one act, so it asks its sound once: this is where that
    /// counter is cleared.
    fn rewind(&mut self) {
        self.clock = 0.0;
        self.asked_done = false;
    }

    /// The row of the level's sound list this machine asked for on this
    /// tick, from the state its clock is playing — taken once, like the
    /// fling.
    pub fn just_asked(&mut self) -> Option<u32> {
        self.asked.take()
    }

    /// The row of the level's sound list the live state asks for at this
    /// point of its own rows — asked once per run of the state
    /// (`rewind` clears it). `ask_at` reads the authored row-ms at the
    /// level's own feed; a state this engine re-clocks (`row_feed`) asks
    /// at the same point of ITS rows, so the word rides the picture
    /// however fast that picture runs.
    fn ask_of_state(&self, obj: &PlacedObject, anim: &ll_cook::manifest::ObjectAnim) -> Option<u32> {
        if self.asked_done {
            return None;
        }
        ask_at(Some(anim))
            .map(|(row, at)| (row, at * (TIME_FEED_SCALE / self.row_feed(obj))))
            .filter(|(_, at)| self.clock >= *at)
            .map(|(row, _)| row)
    }

    /// Advance one physics tick: play the one-shot, follow its
    /// authored `AC_BREAK_NEXT` edge, or re-arm when there is none.
    pub fn step(&mut self, obj: &PlacedObject, dt: f32) {
        if self.held {
            return;
        }
        self.clock += dt;
        let anim = &obj.anims[self.state];
        // What this machine SOUNDS like is its state's own word: `sample=`
        // names a row of the level's list and `smpauto` on one of the
        // state's rows says WHERE in the state to ask it, on the same row
        // clock `current_frame` draws these frames at. ZARIA.01 writes it
        // for two of its machines, and one of them was silent in every
        // reading this engine had: `[A_DROP] sample=6` of `DRAB.MOV` —
        // `drab.wav`, the ladder going down, asked at its SECOND row — and
        // `[A_RUN] sample=3` of `KAT.MOV`, the plant's own whip, asked at
        // the seventh row of its ten. A machine that names nothing makes
        // nothing: the palms, the rope and the parked crown are that
        // silence (`ask_of_state` is where that is read).
        if let Some(row) = self.ask_of_state(obj, anim) {
            self.asked = Some(row);
            self.asked_done = true;
        }
        let total = rows::object_span_seconds(anim, self.row_feed(obj)).max(0.05);
        // The launch moment: the upswing, a beat before the gesture
        // fully settles — full cocking motion first, but the impulse
        // rides the whip instead of waiting for it.
        if self.pending_fling && self.clock >= total * self.t.fling_moment {
            self.pending_fling = false;
            self.fling_ready = true;
        }
        if self.clock < total {
            return;
        }
        if let Some(target) = anim.transitions.iter().find(|(_, c)| c == "AC_BREAK_NEXT").map(|(t, _)| t.clone())
            && let Some(next) = obj.anims.iter().position(|a| a.state == target)
        {
            log::debug!("gadget {} state → {target}", obj.kind.to_lowercase());
            self.state = next;
            self.held = obj.anims[next].gate.is_some();
        } else if self.state != 0 {
            // A state whose rows end WITHOUT a hand-off stays: asked
            // again by its own transition lines (`[A_WAIT]`'s
            // `A_SHAKE(1)=K_GEN1`, `A_JUMP(1)=K_GEN2`) or asked by
            // nothing at all (the ZTABL's `A_NUMBER` — the answer
            // number, held for the rest of the level). The rest frame
            // is not a start line to return to; only a machine still
            // on its first state re-arms, as the catapult and the
            // palms do.
            self.held = true;
        } else {
            self.state = 0; // spring machines (catapult, palms) re-arm
            self.held = true;
        }
        self.rewind();
    }

    /// The `K_GEN1` contact edge (main verifies geometry first).
    /// Returns whether the machine started. A parked `K_NEVER` gate
    /// never fires. The catapult CATCHES the lion instead of flinging
    /// it on the spot: the throw arrives when the cocking gesture
    /// ends (see `take_fling`), keeping art and impulse in step.
    pub fn touch(&mut self, obj: &PlacedObject) -> bool {
        if !self.held {
            return false;
        }
        let anim = &obj.anims[self.state];
        if anim.gate.as_deref() == Some("K_NEVER") {
            return false;
        }
        if let Some(target) = anim.transitions.iter().find(|(_, c)| c == "K_GEN1").map(|(t, _)| t.clone())
            && let Some(next) = obj.anims.iter().position(|a| a.state == target)
        {
            self.state = next;
            self.held = false;
            self.rewind();
            return true;
        }
        self.held = false;
        self.rewind();
        self.pending_fling = obj.kind.eq_ignore_ascii_case("KATAPULT");
        true
    }

    /// Answer one named condition on the held state: the transition its
    /// own rows keyed to that condition starts, and nothing else moves.
    /// A state with no such line is not asking this thing — the level's
    /// pour answers a plant's `A_GROW(1)=K_GEN1`, the jump off a grown
    /// plant answers its `A_JUMP(1)=K_GEN2`, and neither answer reaches
    /// any other state. Unlike `touch`, there is no one-shot fallback:
    /// an ask this machine never wrote is simply not answered.
    pub fn answer(&mut self, obj: &PlacedObject, cond: &str) -> bool {
        if !self.held {
            return false;
        }
        let Some(next) = obj.anims[self.state]
            .transitions
            .iter()
            .find(|(_, c)| c == cond)
            .and_then(|(t, _)| obj.anims.iter().position(|a| &a.state == t))
        else {
            return false;
        };
        self.state = next;
        self.held = false;
        self.rewind();
        true
    }

    /// True while the plant holds a caught lion through its cocking
    /// gesture (bend and release).
    pub fn winding(&self) -> bool {
        self.pending_fling
    }

    /// Catch the lion on this machine: it holds him through the rest of
    /// its own one-shot gesture and the release edge comes at
    /// `FLING_MOMENT` into it (see `take_fling`). The catapult arms
    /// this from its `K_GEN1` contact; the roped spring arms it from
    /// the landing that just asked its `A_JUMP2`. One law for a machine
    /// that has a lion on it: the impulse rides the art, it does not
    /// arrive before it.
    pub fn catch_lion(&mut self) {
        self.pending_fling = true;
    }

    /// Consumes the release edge: true on the tick the throw
    /// animation reaches its upswing (`FLING_MOMENT`) — main
    /// launches the lion then, riding the whip of the cocking
    /// motion rather than waiting for the plant to settle.
    pub fn take_fling(&mut self) -> bool {
        std::mem::replace(&mut self.fling_ready, false)
    }
}

/// How far the level's one pour carries its ask. ENGINE LAW — no
/// record states a reach. The number is read off the level's own
/// geometry: standing on the ground it reaches the plant shelf at the
/// first tower of ZARIA.02, and standing on that shelf it reaches the
/// next step of the route.
pub(crate) const POUR_REACH: f32 = 150.0;

/// The grown plant's spring: the extra a jump is given as it leaves
/// the grown shape (`[A_WAIT] A_JUMP(1)=K_GEN2`). ENGINE LAW — the
/// record writes the spring and the row it sounds like, not its
/// size. It ADDS to the lion's own jump rather than replacing it, so
/// his control over the jump (cut, steer, chain) is kept.
pub(crate) const PLANT_SPRING: f32 = 160.0;

/// How far ABOVE the lion's own feet a pour still reaches — measured
/// to where the machine is ROOTED (its placement anchor), not to its
/// art. ENGINE LAW, no record states it, read off ZARIA.02's tower at
/// x≈1300, the level's own three placements at each side of the line:
/// the plant rooted at (1308,575) MUST answer a lion on the floor at
/// 690 — 115 px up, the level's first pour ask ("make the JBRANCH
/// plants grow so the lion can jump on them") — while the sign rooted
/// at (1310,545), 145 px up, and the ladder rooted at (1350,505),
/// 185 px up, must NOT answer that ground pour; they wait for the
/// pour poured from the grown plant up the route (the user,
/// 2026-12-03: "150 px is ok, but it shouldn't catch object when it
/// is far upper place of pouring" and "on pouring on ground nothing
/// should happen in that place"). 130 px sits between the plant and
/// the sign: water answers machines standing near the lion's level,
/// not ones rooted on a terrace above him.
pub(crate) const POUR_UP: f32 = 130.0;

/// Whether a pour from `lion` (feet) reaches the machine: the box
/// itself, or an open gap no wider than the reach (`pour_reach`), AND
/// the machine not rooted far above the lion's own level — `root_y` is
/// the placement's own anchor, what the machine stands on. What is
/// rooted higher than the pour is poured past, not over (`pour_up`).
fn pour_reaches(lion: (f32, f32), b: (f32, f32, f32, f32), root_y: f32, reach: f32, up: f32) -> bool {
    if lion.1 - root_y > up {
        return false; // the machine is rooted far above the pour
    }
    let dx = (b.0 - lion.0).max(lion.0 - b.2).max(0.0);
    let dy = (b.1 - lion.1).max(lion.1 - b.3).max(0.0);
    dx * dx + dy * dy <= reach * reach
}

/// Which part of a spring's own line throws, as a fraction of that
/// line's length from its first authored point. ENGINE LAW, and the
/// user's word for it twice over (2026-12-04: "in context o line only
/// middle part of them shoud throw lion, in place when it is scraped,
/// rest of line should not invoke animation and throwing"; then, of the
/// same rope in play: "before first knot and after last knot line
/// should be penetrable and lion shouldnt bounce"). Where a line is
/// tied and where it simply runs out the art is drawn thin against its
/// anchor and there is nothing to bend under the lion; the part that
/// BENDS is the spring, and this engine reads that off the picture
/// rather than typing a shape to it.
///
/// MEASURED off ZARIA.02's rope art the same day, and pinned by
/// `the_ropes_spring_span_is_what_its_art_draws`, which decodes the
/// cooked sheet and refuses if these numbers drift. The
/// picture is drawn 460 px wide from world x=476 with four thick tie
/// blobs (knots) at x≈491-501, 613-623, 799-805, 904-922 and its
/// sagging section between the middle two; the level authored its
/// surface as x=490..695, which runs from inside the first knot across
/// the plain rope, over the knot at 613-623, and stops 72 px into the
/// sag. So of the line this level wrote, x=623..695 is the part under
/// which anything bends: `SPRING_START` is 0.649 of that line, and the
/// line's own far end is inside the bend, so `SPRING_STOP` is its end.
/// Everything before the first free knot penetrates — no gesture, no
/// throw, the body falls through the picture.
pub(crate) const SPRING_START: f32 = 0.649;
pub(crate) const SPRING_STOP: f32 = 1.0;

/// How hard a roped spring throws: ENGINE LAW and the user's word for
/// it (2026-12-04, same play: "rope trampoline should continously
/// bumping lion, not only once" and "rope trampoline throw lion to
/// high"). A trampoline is only a trampoline while the body comes back
/// DOWN onto it. What the pair the plant springs with (650 px/s) does
/// to a rope was measured before this number: 173 px of height and
/// ~160 px of drift per bounce — with no key held the rope does re-ask
/// (four bounces at `--spawn 592,150 --script 'i3.0'`), but a lion in
/// play carries sideways and is off the middle of a 205 px line after
/// one, which is exactly the single launch the user reported. Nothing
/// above ZARIA.02's line would catch him — no ground polyline passes
/// above any x of the span (490,235)…(695,230) in that level — so the
/// height is not the level's ceiling, it is the difference between a
/// bump and a launch. And a launch is what 320 px/s was measured to be
/// at this rope: 43 px of air, 0.53 s of it, ~50 px of sideways travel
/// per bounce against a 72 px bend — one bump of room, then the line
/// lets him go (the report: "currently still works wrong, as long as i
/// keeps bouncing around middle it shouldnt fall"). 240 px/s is the same
/// shape a fifth lower: 24 px up, 0.40 s of air. What keeps him ON the
/// bend is that height and the hold — the line stays under his feet
/// through the sag (`carry_on_rope`) — not his air, which is his own
/// (see `rope_throw`); at this height a standing body comes back down on
/// the part of the picture that bends, and measured numbers for the two
/// cases are on the pins named there. Air time and travel fall together,
/// so lowering this buys rhythm rather than more bounces; the height
/// stays far under his own jump's 100 px, where a jump, not a spring,
/// decides.
pub(crate) const ROPE_BOUNCE: f32 = 240.0;

// `ROPE_SIDEWAYS` (0.2) is GONE, superseded the same day at the same
// rope: it scaled a bouncing lion's sideways intent because a 72 px bend
// and free air cannot both be true, and the user's next report was of
// the keep itself — "when im pressing button forward on rope lion
// barerly moving forward", and asked for, "when lion is bumped
// up it should works similar like during jump in air". So his air is the
// level's one air after a rope's throw (`rope_throw`, `Lion::bounce`) and
// what bounds a bounce is the height plus the hold, which now keeps the
// LINE under him wherever he has walked (`carry_on_rope`) instead of the
// place that took him. The numbers that law is measured on are on its
// pins: `the_ropes_bump_is_vertical_and_its_hold_walks_with_him` and
// `a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it`.

/// The authored line's surface under `x`: its height there, and where
/// on the line that stands as a fraction of the line's LENGTH — `0.0`
/// at the first authored point, `1.0` at the last. `None` past either
/// end. The walk is the one `feet_on_polyline` walks, so the surface a
/// spring reads and the surface the terrain laid are the same line.
fn line_under(poly: &[PointI32], x: f32) -> Option<(f32, f32)> {
    let total: f32 = poly.windows(2).map(|w| ((w[1].x - w[0].x) as f32).hypot((w[1].y - w[0].y) as f32)).sum();
    if total <= 0.0 {
        return None;
    }
    let mut along = 0.0;
    for w in poly.windows(2) {
        let (x1, y1) = (w[0].x as f32, w[0].y as f32);
        let (x2, y2) = (w[1].x as f32, w[1].y as f32);
        if x1 != x2 && x >= x1.min(x2) && x <= x1.max(x2) {
            let t = (x - x1) / (x2 - x1);
            return Some((y1 + (y2 - y1) * t, (along + t * (x2 - x1).hypot(y2 - y1)) / total));
        }
        along += (x2 - x1).hypot(y2 - y1);
    }
    None
}

/// Whether `feet_y` stands on a point of this authored polyline —
/// the same one-way surface `Terrain::add_platforms` put down.
fn feet_on_polyline(poly: &[PointI32], x: f32, feet_y: f32) -> bool {
    poly.windows(2).any(|w| {
        let (x1, y1) = (w[0].x as f32, w[0].y as f32);
        let (x2, y2) = (w[1].x as f32, w[1].y as f32);
        x1 != x2 && x >= x1.min(x2) && x <= x1.max(x2) && {
            let t = (x - x1) / (x2 - x1);
            (y1 + (y2 - y1) * t - feet_y).abs() <= 2.0
        }
    })
}

pub(crate) fn tick_gadgets(
    gadgets: &mut [Gadget],
    level: &LevelAssets,
    lion: &mut Lion,
    terrain: &mut crate::terrain::Terrain,
    pour_ask: bool,
    sound: &sound::Sound,
    props: &Tunables,
) {
    for g in gadgets {
        let Some(obj) = level.manifest.objects.get(g.src_index) else { continue };
        let was_state = obj.anims[g.state_index()].state.clone();
        g.step(obj, PHYS_DT);
        lay_grown_plant(obj, &was_state, g.state_index(), terrain);
        // What a machine sounds like is written on its own state
        // (`sample=` + `smpauto`), so it ASKS, at the row and on the clock
        // its own art plays at: the ladder's `A_DROP` is `drab.wav` at its
        // second row, and `[A_RUN]` of `KATAPULT` asks the plant's own
        // `katapult.wav` at the seventh row of ten — the whip of the
        // throw, which is why the fling below no longer plays it. A machine
        // the level said nothing about (palms, rope, the parked crown) is
        // silent, and that is its silence.
        if let Some(row) = g.just_asked() {
            sound.play_index(row);
        }
        // The throw invokes at the END of the plant's animation —
        // and only while the lion is still on it. If he walked or
        // jumped off meanwhile, the cycle completes into nothing.
        if g.take_fling() {
            let_go(obj, level, lion, props);
            continue;
        }
        if g.winding() {
            carry(g, obj, level, lion);
            continue;
        }
        if pour_ask {
            answer_the_pour(g, obj, level, lion, props);
        }
        spring_the_jump(g, obj, lion, props);
        spring_the_rope(g, obj, lion, props);
        answer_a_body(g, obj, level, lion);
    }
}

/// The two spring families hold the lion through their own art, and the
/// surface they hold him ON is the difference: the rope has an authored
/// `collision` LINE and no body of its own in the level, so its hold is
/// that line; the catapult (and every plant that winds) carries him on
/// its PICTURE box, which is what its art moves under him.
fn carry(g: &mut Gadget, obj: &PlacedObject, level: &LevelAssets, lion: &mut Lion) {
    if is_rope_spring(&obj.kind) {
        carry_on_rope(obj, lion);
    } else {
        carry_on_winding(g, obj, level, lion);
    }
}

/// …and lets him go at the row its own gesture reaches the end of. Same
/// family split, same reason: the rope throws from its line's own
/// recoil, the plant from its art's whip.
fn let_go(obj: &PlacedObject, level: &LevelAssets, lion: &mut Lion, props: &Tunables) {
    if is_rope_spring(&obj.kind) {
        rope_throw(obj, lion, props);
    } else {
        catapult_throw(obj, level, lion, props);
    }
}

/// The machine in a WAITING state reads the lion's body against its own
/// PICTURE — the box its current frame draws, widened per family by
/// `gadget_touches` — and answers the touch its family allows. The edge
/// is `Gadget::contact`, so one brush is exactly one gesture: standing
/// on a palm never re-arms its sway.
fn answer_a_body(g: &mut Gadget, obj: &PlacedObject, level: &LevelAssets, lion: &mut Lion) {
    // A machine that is not waiting for anything — mid-gesture, or at
    // rest with nothing keyed to its state — asks nothing of a body.
    if !g.held() {
        return;
    }
    let (frame, mirrored) = g.current_frame(obj);
    let Some(b) = gadget_box(level, obj, frame, mirrored) else {
        return;
    };
    if !g.contact(obj, gadget_touches(&obj.kind, b, lion)) {
        return;
    }
    if g.touch(obj) {
        log::info!("gadget {} triggered", obj.kind.to_lowercase());
    }
}

/// The catapult lets go: the full cocking gesture first, the impulse
/// at its upswing (FLING_MOMENT) — and only while the lion is still
/// on the plant (`still_on`); if he left it mid-gesture the cycle
/// completes into nothing.
fn catapult_throw(obj: &PlacedObject, level: &LevelAssets, lion: &mut Lion, props: &Tunables) {
    let still_on = gadget_box(level, obj, 0, obj.anims[0].mirrored)
        .is_some_and(|b| lion.x + 20.0 > b.0 && lion.x - 20.0 < b.2 && lion.y > b.1 - 40.0 && lion.y < b.1 + 60.0);
    if still_on {
        lion.launch(props.fling_velocity, props.fling_drift_x);
        log::info!("catapult fling at ({:.0},{:.0})", lion.x, lion.y);
    } else {
        log::debug!("catapult throw cancelled: the lion left the plant");
    }
}

/// While the plant animates, its (moving) top is a temporary one-way
/// surface: the lion can stand on it — natural idle pose, can walk or
/// jump off like any ground — and it carries him down through the bend.
fn carry_on_winding(g: &Gadget, obj: &PlacedObject, level: &LevelAssets, lion: &mut Lion) {
    let (frame, mirrored) = g.current_frame(obj);
    let Some(b) = gadget_box(level, obj, frame, mirrored) else {
        return;
    };
    if lion.vy >= 0.0 && lion.x + 20.0 > b.0 && lion.x - 20.0 < b.2 && lion.y >= b.1 - 6.0 && lion.y <= b.1 + 30.0 {
        lion.y = b.1;
        lion.vy = 0.0;
        lion.set_temp_ground();
    }
}

/// A grown plant becomes ground. `[A_GROW]`'s rows END at the grown
/// shape — the `collide` polyline the placement carries (`0,0;45,-
/// 1;105,30;` under ZARIA.02's first plant) — and that shape IS the
/// platform the level raised the lion up to (the user, 2026-12-03:
/// "make the JBRANCH plants grow so the lion can jump on them"). The
/// boulder's `A_STAND` set this engine's precedent for a platform
/// that appears during play: `Terrain::add_platforms`, the palm
/// crown's own one-way surface. The hand-off out of `A_GROW` is the
/// one edge it happens at — laid once, not re-laid every tick.
fn lay_grown_plant(obj: &PlacedObject, was_state: &str, state: usize, terrain: &mut crate::terrain::Terrain) {
    let grown_up =
        is_plant(&obj.kind) && was_state == "A_GROW" && obj.anims[state].state != "A_GROW" && obj.collision.len() >= 2;
    if grown_up {
        terrain.add_platforms(std::slice::from_ref(&obj.collision));
        log::info!("the plant at ({},{}) stands: its authored shape is ground", obj.pos.x, obj.pos.y);
    }
}

/// The level's one pour answers the asks it raised itself for:
/// ZARIA.02 writes `[A_DRAP] A_KONEWKA(1)=K_FIRE,K_F3` — the standing
/// press with the can — and its signs, plants and ladders hold their
/// rest frames behind the level's key (gated in `DRAB.MOV`'s `[A_UP]
/// WAIT K_GEN1`, keyed on the row in the ZTABL/JBRANCH records — and
/// on `TREE`'s row as `K_GEN2`, which is that record's own name for
/// the same ask; the engine never asks a machine by a key it did not
/// write). The press is the player's word — the ask lands on the tick
/// the pose starts, the same reading the walk-ends-the-radio and the
/// blow-ends-the-radio edges use.
fn answer_the_pour(g: &mut Gadget, obj: &PlacedObject, level: &LevelAssets, lion: &Lion, props: &Tunables) {
    if !g.held() {
        return;
    }
    // The pour answers the can's own machines — the sign, the plants,
    // the ladder. A hanging fruit, a rope, a palm or a catapult was
    // wound for another body and another key; the can is not a
    // universal lever (the user, 2026-12-03: pouring where nothing of
    // the puzzle stands "should do nothing").
    if !is_cans_machine(&obj.kind) {
        return;
    }
    let (frame, mirrored) = g.current_frame(obj);
    let Some(b) = gadget_box(level, obj, frame, mirrored) else { return };
    let key = pour_ask(obj, g.state_index());
    let root_y = obj.pos.y as f32;
    if pour_reaches((lion.x, lion.y), b, root_y, props.pour_reach, props.pour_up) && g.answer(obj, key) {
        log::info!("gadget {} answered by the level's pour", obj.kind.to_lowercase());
    }
}

/// Which key the pour answers for this machine: the condition its OWN
/// held state keys its growth to — `TREE`'s `[A_TO_GROW] A_GROW(1)=
/// K_GEN2` is spelled with the level's second name, `JBRANCH`'s
/// `[A_IDLE] A_GROW(1)=K_GEN1` with the first — and otherwise the
/// level's standing key, `K_GEN1`, which is what the ladder's gate
/// and the sign's morph row carry. Two spellings of the same water,
/// each read from the record that wrote it.
fn pour_ask(obj: &PlacedObject, state: usize) -> &str {
    if is_plant(&obj.kind)
        && let Some((_, cond)) = obj.anims[state].transitions.iter().find(|(t, _)| t == "A_GROW")
    {
        return cond;
    }
    "K_GEN1"
}

/// A grown plant springs the lion that jumps off it: `[A_WAIT]
/// A_JUMP(1)=K_GEN2 sample=24` — its own art and the row it names are
/// asked when the jump leaves the grown shape. This engine reads that
/// ask as the level's second condition (`K_GEN2`), raised by the lion
/// leaving this platform by jump; walking off its edge is gravity, not
/// an ask. The answer rides the jump he already started — the plant
/// adds to it, it does not replace it.
/// The grown plant's `A_JUMP` has two asks, and both are its own
/// `K_GEN2`: the lion's jump off it (`[A_WAIT] A_JUMP(1)=K_GEN2`,
/// 2026-12-03) and the landing on it — TRAMPOLINE LAW (2026-12-04, the
/// user: "branches (jbranch_jbranch.png) should works as trempoline,
/// similar like catapolt mechanism on begining of zaria 1, but throwing
/// higher"). The record's own hand-off makes the gesture repeatable —
/// `A_JUMP` ends `AC_BREAK_NEXT` back to `A_WAIT` — so a branch that has
/// thrown once is waiting for the next landing, exactly as the catapult
/// is a trampoline. The lift is the pair this engine already named for
/// this plant: his own `jump_velocity` plus the plant's `plant_spring`,
/// 650 px/s against the catapult's 420 — the branch throws higher than the
/// cat, as asked, and no third number is invented. The landing must be a
/// landing: he came down onto the laid shape with fall on him (the
/// KATAPULT reads the same difference — a fling, not a brush), and a step
/// off its edge asks nothing.
fn spring_the_jump(g: &mut Gadget, obj: &PlacedObject, lion: &mut Lion, props: &Tunables) {
    if !is_plant(&obj.kind) || obj.collision.len() < 2 {
        return;
    }
    let on_it = lion.grounded() && feet_on_polyline(&obj.collision, lion.x, lion.y);
    let landing = on_it && g.falling_onto;
    g.falling_onto = !lion.grounded() && lion.vy > 0.0;
    let lift = props.jump_velocity + props.plant_spring;
    if landing && g.answer(obj, "K_GEN2") {
        lion.bounce(lift);
        g.stood_on = false;
        log::info!(
            "the grown plant springs: its `A_JUMP` answers the landing on it at ({:.0},{:.0}), \
             the lion let go at {lift:.0} px/s",
            lion.x,
            lion.y
        );
    } else if on_it {
        g.stood_on = true;
    } else if g.stood_on && !lion.grounded() && lion.vy < -50.0 && g.answer(obj, "K_GEN2") {
        lion.vy -= props.plant_spring;
        log::info!("the grown plant springs: its `A_JUMP` answers the jump off it at ({:.0},{:.0})", lion.x, lion.y);
    } else {
        g.stood_on = false;
    }
}

/// THE ROPED SPRING — the second report of 2026-12-04, about the line
/// across the top of ZARIA.02 (the user: "line on the top should work
/// like trampoline, throw lion up sync with animation, look at video",
/// then "only middle part of them shoud throw lion … rest of line
/// should not invoke animation and throwing").
///
/// WHAT THE RECORD SAYS. `JROPE`'s `[A_IDLE]` keys three gestures to
/// the level's three conditions — `A_JUMP1(1)=K_GEN1`, `A_JUMP2(1)=
/// K_GEN2`, `A_JUMP3(1)=K_GEN3` — each on its own sheet
/// (`jrope_bat3/2/1`), each six rows (150,150,150,200,200,200 ms)
/// ending `AC_BREAK_NEXT` back to the rest. So the gesture is
/// repeatable by itself: a rope that has thrown once is waiting for the
/// next body, exactly as the cat's plant is. And the art is a spring's
/// art: frame 0 is the line at rest, frames 1-4 are the same line
/// drawn DEEPER (63→113 px below its anchor: the sag under a weight),
/// frame 5 moves the anchor up 39 px and draws the head above it (the
/// recoil), frames 6-7 are rest again.
///
/// WHAT THE ENGINE ASKS. Of the three keys, the only one a body can
/// answer is the second — the same reading this engine gave the grown
/// branch's `A_JUMP(1)=K_GEN2` (see `spring_the_jump`): the lion's own
/// jump is the level's second condition. The other two stay unasked
/// here — `K_GEN1` is the can's word and the rope is not the can's
/// machine, and what `K_GEN3` waits for is not written in this level's
/// records.
///
/// THE ASK IS A CROSSING, NOT A STAND: the rope's `collision` line is
/// not terrain, so nothing holds the lion there; the ask is his feet
/// crossing that line downward (`feet_above_line` last tick, on or past
/// it now, fall on him). Only the part of the line the picture BENDS
/// asks it — the rope between its knots, `SPRING_START`..`SPRING_STOP`;
/// its ties are silent, gesture included, and a body falls through them
/// — and the
/// throw is SYNCED: the rope keeps him on the line through its own rows
/// (`carry_on_rope`) and lets go at `FLING_MOMENT` into them, the one
/// law the cat's plant already runs. On the level's ÷4 row clock this
/// record's cycle is 263 ms — bend 163 ms, recoil row 163–213 ms — so
/// the impulse arrives at 210 ms, on that recoil row, a head shorter
/// than the gesture: the art and the impulse move together. Before this
/// the level had a picture and no body: the rope was a plain prop. The
/// throw is `ROPE_BOUNCE` — a bump sized to come back down onto the
/// line (the user asked for continuous bumping, and the measurement
/// that set the number is on that constant), not the plant's 650 px/s
/// pair, which turns a 205 px line into a one-time launch.
fn spring_the_rope(g: &mut Gadget, obj: &PlacedObject, lion: &mut Lion, props: &Tunables) {
    if !is_rope_spring(&obj.kind) {
        return;
    }
    let Some((line_y, at)) = line_under(&obj.collision, lion.x) else {
        g.feet_above_line = false;
        return;
    };
    let crossing = lion.vy > 0.0 && g.feet_above_line && lion.y >= line_y;
    g.feet_above_line = lion.y < line_y;
    let in_spring = (props.spring_start..=props.spring_stop).contains(&at);
    if !crossing || !in_spring || !g.answer(obj, "K_GEN2") {
        return;
    }
    // The rope takes him: held on the line, the throw comes with its
    // own recoil row.
    g.catch_lion();
    lion.y = line_y;
    lion.vy = 0.0;
    lion.set_temp_ground();
    log::info!(
        "the rope takes the landing at ({:.0},{:.0}): its `A_JUMP2` asks, the lion is held through the sag",
        lion.x,
        lion.y
    );
}

/// The rope carries him while its rows run: the authored line stays
/// under his feet through the sag and the recoil. The same hold the
/// catapult's art gives (`carry_on_winding`), read from the line the
/// record wrote instead of from a picture box — the rope's frames are
/// 460 px wide and their top is its anchor, not its surface.
///
/// THE LINE IS A SURFACE UNDER HIM, NOT A PIN (2026-12-04, the user, at
/// the same rope: "when im pressing button forward on rope lion barerly
/// moving forward" and, asked how it should answer, "when lion is bumped
/// up it should works similar like during jump in air"). The first
/// reading held him AT the x that took him — `A_JUMP2` is the line's own
/// motion, drawn with nothing walking along it — and that made ~210 ms of
/// every 263 ms cycle deaf to his key: a held direction carried him 8 px
/// per cycle, which is the report. His feet are on the `collision` line
/// the record wrote, and the engine's one answer for feet on a line is
/// that it is ground: so the hold keeps the LINE under him wherever he
/// has walked to, never the place. That is the same rule the catapult's
/// picture-box hold runs (it carries its box; the lion walks inside it),
/// and it costs nothing in the picture: the rope's rows are its own
/// vertical bend, and its surface is an authored polyline that does not
/// move sideways. Walking off the part the picture bends ends the cycle
/// as `rope_throw` already says — into nothing, and the fall takes him.
fn carry_on_rope(obj: &PlacedObject, lion: &mut Lion) {
    let Some((line_y, _)) = line_under(&obj.collision, lion.x) else {
        return;
    };
    if lion.y >= line_y - 2.0 {
        lion.y = line_y;
        lion.vy = 0.0;
        lion.set_temp_ground();
    }
}

/// The rope lets go at the recoil row of its own gesture, and only
/// while the lion still stands on the line; if he walked off it
/// mid-sag, the cycle completes into nothing. A BOUNCE, not a fling:
/// the height is `ROPE_BOUNCE` — a bump that brings him back down onto
/// the line, not a launch that carries him off it (the law and its
/// measurement are on the constant). AND THE BUMP IS ALONG THE ROPE'S
/// OWN LINE: the throw takes his landing speed with it, so he leaves
/// going straight up — `A_JUMP2` is a line bending back up, it has no
/// sideways word. HIS AIR IS HIS OWN, EXACTLY AS AFTER HIS OWN JUMP:
/// the throw is `Lion::bounce`, which is the one law that keeps a
/// body's air control after any impulse the level gave him, and the user
/// asked for nothing else at this rope (2026-12-04: "when lion is bumped
/// up it should works similar like during jump in air"). An earlier
/// reading scaled his sideways intent while a rope was bouncing him
/// (`rope_sideways`, `Lion::roped`), because a 72 px bend and free air
/// cannot both be true — but the bounded bounce the reports wanted comes
/// from the hold being a surface he stands on (`carry_on_rope`) and the
/// throw's height, not from taking his air away from him; the keep is
/// superseded and his air is the level's one air.
fn rope_throw(obj: &PlacedObject, lion: &mut Lion, props: &Tunables) {
    let still_on = line_under(&obj.collision, lion.x).is_some_and(|(line_y, _)| (lion.y - line_y).abs() <= 8.0);
    if !still_on {
        log::debug!("the rope's throw cancelled: the lion left the line");
        return;
    }
    let lift = props.rope_bounce;
    lion.bounce(lift);
    lion.vx = 0.0;
    let height = lift * lift / (2.0 * props.gravity_rise);
    log::info!(
        "the rope throws: its `A_JUMP2` recoil lets the lion go at ({:.0},{:.0}) at {lift:.0} px/s, {height:.0} px up",
        lion.x,
        lion.y
    );
}

/// Who may trigger a gadget, per family:
/// - `KATAPULT`: only landing ON it from above (a fling, not a brush);
/// - `PALMA`: real body contact with the art box only — one sway
///   cycle per brush (edge-triggered, see `Gadget::contact`);
/// - `LINA` ropes and `DRABINKA` ladders: any body contact — you jump up
///   and grab the rope, or reach the stowed ladder from the platform
///   under it, and it comes down to where you can climb it. The law, with
///   the records it overrode, is on the ladder branch below.
///
/// The families the body asks NOTHING of are named in `body_never_asks`.
pub(crate) fn gadget_touches(kind: &str, b: (f32, f32, f32, f32), lion: &Lion) -> bool {
    if body_never_asks(kind) {
        return false;
    }
    if kind.eq_ignore_ascii_case("KATAPULT") {
        return lion.vy > 0.0
            && lion.y > b.1 - 8.0
            && lion.y < b.1 + 24.0
            && (lion.x - (b.0 + b.2) / 2.0).abs() < ((b.2 - b.0) / 2.0 - 4.0).max(8.0);
    }
    if kind.eq_ignore_ascii_case("PALMA") {
        // Palms are platforms: their sway starts on REAL contact
        // only — body inside the art box, no halo — and
        // `Gadget::contact` fires exactly one sway cycle per brush.
        return lion.y > b.1 && lion.y - 56.0 < b.3 && lion.x + 20.0 > b.0 && lion.x - 20.0 < b.2;
    }
    // Shared body-vs-box test; `slack_x` widens the horizontal span
    // (ladders/ropes are thin props — their trigger zone reaches
    // ~25 px beyond the art box so a gentle aimed hop taps them).
    let in_y = lion.y > b.1 - 58.0 && lion.y - 56.0 < b.3;
    let x_overlap = |slack_x: f32| lion.x + 20.0 + slack_x > b.0 && lion.x - 20.0 - slack_x < b.2;
    // `DRABINKA` ladders ask the same test as the ropes: the lion's body
    // meets the hanging art, on foot or from a jump below it. That was
    // once narrowed to "only a catapult-launched arc" from ZARIA.01's
    // opening, which reaches its ladder flung off the cat at x=300 — and
    // that reading is what the user's two reports overrode (2026-12-04:
    // "ladder near sep still not roll down on touch", then "ladder should
    // roll down by jump from platform below in case of ladder below sep").
    // The level's own geometry is on their side: ZARIA.02 writes no
    // KATAPULT at all, and its ladder at (180,245) under the SEP's ledge
    // hangs its stowed bundle at (190,247)-(232,295) (the rest frame of
    // `drabinka_drabk`, 42x48 at `source_anchor (-10,-2)`) exactly one
    // held jump above the platform the level puts under it — the ground
    // line (117,384)…(456,399): from its 384 the apex carries his feet to
    // 271, inside that span. The same test is what lets him stand on the
    // walkway at (1294,569) and pull down the ladder at (1350,505), whose
    // drawn column reaches 599. A body that never meets the art still
    // asks nothing: the geometry below is the whole rule.
    in_y && x_overlap(25.0)
}

/// The ground drawn as SOLID lines: the rectangles to draw, in world
/// coordinates. A segment is walked along its longer axis, one 1px cell
/// per step — the renderer draws axis-aligned rectangles, so a slanted
/// segment otherwise becomes the box between its endpoints, and ZARIA.01's
/// ground is mostly gentle slopes (49 of its 61 segments are diagonal),
/// which is what turns into a wall of blocks. Axis-aligned runs stay one
/// rectangle each.
pub(crate) fn ground_line_rects(polylines: &[Vec<ll_cook::manifest::PointI32>]) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    for poly in polylines {
        for w in poly.windows(2) {
            let (x1, y1) = (w[0].x as f32, w[0].y as f32);
            let (x2, y2) = (w[1].x as f32, w[1].y as f32);
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dx == 0.0 || dy == 0.0 {
                out.push([x1.min(x2), y1.min(y2), dx.abs().max(1.0), dy.abs().max(1.0)]);
                continue;
            }
            let steps = dx.abs().max(dy.abs()) as u32;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                out.push([x1 + dx * t, y1 + dy * t, 1.0, 1.0]);
            }
        }
    }
    out
}

/// The solid ground lines as sprites over the debug pixel.
pub(crate) fn ground_line_sprites(polylines: &[Vec<ll_cook::manifest::PointI32>], tex: TexId) -> Vec<Sprite> {
    ground_line_rects(polylines)
        .into_iter()
        .map(|dst| Sprite { tex, src: [0, 0, 1, 1], dst, mode: SpriteMode::Normal })
        .collect()
}

/// The drawn art box of a gadget's current frame — the same geometry
/// the renderer uses, so a mirrored prop's physics sits on its art.
pub(crate) fn gadget_box(
    level: &LevelAssets,
    obj: &ll_cook::manifest::PlacedObject,
    frame_idx: usize,
    mirrored: bool,
) -> Option<(f32, f32, f32, f32)> {
    let f = sheet_frame(level, &obj.anims[0].sheet, frame_idx)?;
    Some(frame_box(obj.pos, f, mirrored))
}

/// The climbable the lion can grip right now, if any: a ladder/rope
/// that has REACHED its extended (parked) state, whose rung column
/// the body is inside. (Palms are NOT climbables — the authored data
/// makes their crowns plain one-way platforms, jumped onto.) Feeds
/// `Lion::set_climb` each tick.
pub(crate) fn climb_zone(gadgets: &[Gadget], level: &LevelAssets, lion: &Lion) -> Option<ClimbZone> {
    gadgets.iter().find_map(|g| {
        let obj = level.manifest.objects.get(g.src_index)?;
        if !is_climbable(&obj.kind) {
            return None; // palms, plants, props: no rung column
        }
        let rope = obj.kind.eq_ignore_ascii_case("LINA");
        if !g.parked(obj) {
            return None; // still stowed or mid-unroll
        }
        let (frame, mirrored) = g.current_frame(obj);
        let (l, t, r, b) = gadget_box(level, obj, frame, mirrored)?;
        let z = ClimbZone { left: l, right: r, top: t, bottom: b, rope };
        in_reach(lion, &z).then_some(z)
    })
}

/// Offer window for every climbable — deliberately identical to the
/// grip window inside `Lion::step` (the lesson of the ladder parity
/// bug: a narrower offer silently eats grips).
pub(crate) fn in_reach(lion: &Lion, z: &ClimbZone) -> bool {
    lion.x > z.left - 18.0 && lion.x < z.right + 18.0 && lion.y > z.top - 6.0 && lion.y - 56.0 < z.bottom + 6.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::StepInput;
    use crate::terrain::Terrain;
    use crate::tunables::Tunables;

    // A box like the stowed ladder's art at (180, 510).
    const LADDER: (f32, f32, f32, f32) = (190.0, 512.0, 232.0, 560.0);
    use ll_cook::manifest::{ObjectAnim, PointI32};

    fn anim(state: &str, gate: Option<&str>, trans: &[(&str, &str)], tl: Vec<(usize, u32, bool)>) -> ObjectAnim {
        ObjectAnim {
            state: state.into(),
            sheet: "drab".into(),
            frame: tl.first().map_or(0, |(f, _, _)| *f as u32),
            mirrored: false,
            timeline: tl,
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
            launch: Vec::new(),
            by_x: false,
            solid: None,
            gate: gate.map(str::to_string),
            transitions: trans.iter().map(|(t, c)| (t.to_string(), c.to_string())).collect(),
            physics: None,
        }
    }

    fn ladder() -> PlacedObject {
        PlacedObject {
            kind: "DRABINKA".into(),
            pos: PointI32 { x: 180, y: 510 },
            raw: false,
            collision: Vec::new(),
            anims: vec![
                anim("A_UP", Some("K_GEN1"), &[("A_DROP", "K_GEN1")], vec![(0, 0, false)]),
                anim("A_DROP", None, &[("A_DOWN", "AC_BREAK_NEXT")], (1..=9).map(|f| (f, 400, false)).collect()),
                anim("A_DOWN", Some("K_NEVER"), &[], vec![(10, 0, false)]),
            ],
            bounds: None,
            scope: vec![],
            damage: None,
            energy: None,
            power: None,
            sound: None,
            physics: None,
            group: None,
            attached_to: None,
            plane: None,
            params: vec![],
        }
    }

    fn catapult() -> PlacedObject {
        PlacedObject {
            kind: "KATAPULT".into(),
            ..{
                let mut l = ladder();
                l.anims = vec![anim(
                    "A_RUN",
                    Some("K_GEN1"),
                    &[],
                    (0..10).map(|f| (f, if f == 0 { 0 } else { 300 }, false)).collect(),
                )];
                l
            }
        }
    }

    /// A PALMA: one gated sway state (the real one is `A_RUN` with
    /// gate `K_GEN1`, no transitions — a pure spring machine).
    fn palm() -> PlacedObject {
        PlacedObject {
            kind: "PALMA".into(),
            ..{
                let mut l = ladder();
                l.anims = vec![anim("A_RUN", Some("K_GEN1"), &[], (0..14).map(|f| (f, 200, false)).collect())];
                l
            }
        }
    }

    /// A machine is a placement whose REST state is behind a gate. An
    /// animal whose DEATH row is behind one (`SEP2`'s `A_DEAD`,
    /// `K_NEVER` — the death that holds) is not: its own body drives
    /// it, and a machine claiming it froze the last vulture of the
    /// level on one standing frame.
    #[test]
    fn only_the_rest_state_being_gated_makes_a_machine() {
        let mut animal = ladder();
        animal.kind = "SEP2".into();
        animal.anims = vec![
            anim("A_RUN", None, &[("A_DOSTAL", "AC_ENEMY_ATC")], (0..11).map(|f| (f, 100, false)).collect()),
            anim("A_DEAD", Some("K_NEVER"), &[], vec![(0, 0, false)]),
        ];
        assert!(!is_gadget(&animal), "a gate on a later state is not a machine");
        assert!(Gadget::from_placed(0, &animal, Tunables::default()).is_none(), "…and nothing is built from it");
        assert!(is_gadget(&ladder()), "the ladder's `A_UP` waits behind `K_GEN1`: a machine");
    }

    /// ZARIA.02's other shape of a wound machine, verbatim from its own
    /// records (`JBRANCHL.MOV`, block ZARIA.02): no `WAIT` row — the
    /// rest state's only start is keyed on the transition itself
    /// (`[A_IDLE] A_GROW(1)=K_GEN1`), and the grown shape carries the
    /// authored platform (`collide=0,0;45,-1;105,30;`).
    fn plant() -> PlacedObject {
        PlacedObject {
            kind: "JBRANCH".into(),
            ..{
                let mut p = ladder();
                p.pos = PointI32 { x: 1308, y: 575 };
                p.collision =
                    vec![PointI32 { x: 1308, y: 575 }, PointI32 { x: 1353, y: 574 }, PointI32 { x: 1413, y: 605 }];
                p.anims = vec![
                    anim("A_IDLE", None, &[("A_GROW", "K_GEN1")], vec![(0, 100, false)]),
                    anim("A_GROW", None, &[("A_WAIT", "AC_BREAK_NEXT")], (1..=5).map(|f| (f, 500, false)).collect()),
                    anim("A_WAIT", None, &[("A_SHAKE", "K_GEN1"), ("A_JUMP", "K_GEN2")], vec![(5, 100, false)]),
                    anim("A_JUMP", None, &[("A_WAIT", "AC_BREAK_NEXT")], (6..=13).map(|f| (f, 100, false)).collect()),
                ];
                p
            }
        }
    }

    /// The keyed-transition ask IS the winding-up: the plant holds its
    /// rest frame, answers only the condition its own rows name, and
    /// stays in any state its rows end in without a hand-off — the
    /// grown plant stands at `A_WAIT` asking again, and the ZTABL's
    /// `A_NUMBER` (no transitions at all) holds for the level.
    #[test]
    fn a_plant_waits_behind_its_keyed_ask_and_answers_only_that() {
        let obj = plant();
        assert!(is_gadget(&obj), "no gate, but `[A_IDLE] A_GROW(1)=K_GEN1` is the same waiting");
        let mut deco = obj.clone();
        deco.kind = "PICT".into();
        assert!(!is_gadget(&deco), "the shape alone does not claim families this engine has not written");

        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).expect("the plant is built");
        assert!(g.held(), "its rest frame holds behind the keyed start");
        assert!(!g.answer(&obj, "K_GEN2"), "nothing it never wrote is answered");
        assert!(g.answer(&obj, "K_GEN1"), "the pour answers `[A_IDLE] A_GROW(1)=K_GEN1`");
        assert_eq!(g.state_index(), 1, "its `A_GROW` rows are what play");
        assert!(!g.held());

        let grow = rows::object_span_seconds(&obj.anims[1], TIME_FEED_SCALE);
        g.step(&obj, grow * 2.0);
        assert_eq!(g.state_index(), 2, "`A_GROW` → `A_WAIT` on its `AC_BREAK_NEXT` row");
        let wait = rows::object_span_seconds(&obj.anims[2], TIME_FEED_SCALE);
        g.step(&obj, wait * 2.0);
        assert!(g.held(), "a grown plant whose rows end without a hand-off STAYS grown");
        assert_eq!(g.current_frame(&obj).0, 5, "the grown frame");
        assert_eq!(g.state_index(), 2, "not rewound to the seedling: the rest frame is not a start line");

        assert!(g.answer(&obj, "K_GEN2"), "`[A_WAIT] A_JUMP(1)=K_GEN2` answers the jump off it");
        assert_eq!(g.state_index(), 3);
    }

    /// The trampoline law on the same `A_JUMP` the jump-off ask uses: a
    /// LANDING on the grown shape asks it and the branch throws him with
    /// the pair this engine already named (`jump_velocity` +
    /// `plant_spring` = 650 px/s, above the catapult's 420); a step onto
    /// the same shape asks nothing, and the gesture re-arms because its
    /// own rows end back at `A_WAIT`. (The user, 2026-12-04: "branches
    /// (jbranch_jbranch.png) should works as trempoline, similar like
    /// catapolt mechanism on begining of zaria 1, but throwing higher".)
    #[test]
    fn the_grown_branch_throws_the_lion_that_lands_on_it() {
        let obj = plant();
        let t = Tunables::default();
        let mut g = Gadget::from_placed(0, &obj, t).expect("the plant is built");
        assert!(g.answer(&obj, "K_GEN1"), "the pour grows it");
        let grow = rows::object_span_seconds(&obj.anims[1], TIME_FEED_SCALE);
        g.step(&obj, grow * 2.0);
        assert_eq!(g.state_index(), 2, "`A_GROW` → `A_WAIT` on its own hand-off");
        let wait = rows::object_span_seconds(&obj.anims[2], TIME_FEED_SCALE);
        g.step(&obj, wait * 2.0);
        assert!(g.held(), "the grown branch holds `A_WAIT`, asking again");

        // A step onto its own laid line asks nothing: no fall, no throw.
        let mut walked = Lion::new(1400.0, 598.0, t);
        walked.set_temp_ground();
        spring_the_jump(&mut g, &obj, &mut walked, &t);
        assert_eq!(g.state_index(), 2, "a step onto the branch is not the ask");
        assert!(walked.vy >= 0.0, "and it throws nobody");

        // The landing: fall on him the tick before, feet on the line now.
        let mut falling = Lion::new(1400.0, 560.0, t);
        falling.vy = 300.0;
        spring_the_jump(&mut g, &obj, &mut falling, &t);
        let mut landed = Lion::new(1400.0, 598.0, t);
        landed.set_temp_ground();
        spring_the_jump(&mut g, &obj, &mut landed, &t);
        assert_eq!(g.state_index(), 3, "the landing asks `[A_WAIT] A_JUMP(1)=K_GEN2`");
        let lift = t.jump_velocity + t.plant_spring;
        assert_eq!(landed.vy, -lift, "and the branch lets go upward at {lift} px/s");
        assert!(lift > t.fling_velocity, "higher than the cat, as asked: {lift} against {}", t.fling_velocity);
        let rows = rows::object_span_seconds(&obj.anims[3], TIME_FEED_SCALE);
        g.step(&obj, rows * 2.0);
        assert_eq!(g.state_index(), 2, "`A_JUMP` → `A_WAIT` on its own hand-off: a trampoline re-arms");
        g.step(&obj, wait * 2.0);
        assert!(g.held(), "and holds the grown frame again for the next ask");

        // The first ask stands with the second: a jump let go FROM the
        // grown branch keeps its spring (2026-12-03's law, unchanged).
        let mut stood = Lion::new(1400.0, 598.0, t);
        stood.set_temp_ground();
        spring_the_jump(&mut g, &obj, &mut stood, &t);
        assert!(stood.vy >= 0.0, "standing on it asks nothing yet");
        let mut leaping = Lion::new(1400.0, 590.0, t);
        leaping.vy = -t.jump_velocity;
        spring_the_jump(&mut g, &obj, &mut leaping, &t);
        assert_eq!(leaping.vy, -lift, "the jump off it adds the plant's spring to his own jump");
    }

    /// ZARIA.02's rope at (490,230), as its record reads: no `WAIT`
    /// line, three gestures keyed to the level's three conditions on
    /// the rest state, each six rows ending `AC_BREAK_NEXT` back to the
    /// rest, and the drawn line carried in `collision`.
    fn rope() -> PlacedObject {
        PlacedObject {
            kind: "JROPE".into(),
            ..{
                let mut p = ladder();
                p.pos = PointI32 { x: 490, y: 230 };
                p.collision = vec![PointI32 { x: 490, y: 235 }, PointI32 { x: 695, y: 230 }];
                let rows = || (1..=6).map(|f| (f, if f <= 3 { 150 } else { 200 }, false)).collect();
                p.anims = vec![
                    anim(
                        "A_IDLE",
                        None,
                        &[("A_JUMP1", "K_GEN1"), ("A_JUMP2", "K_GEN2"), ("A_JUMP3", "K_GEN3")],
                        vec![(0, 100, false), (0, 100, false)],
                    ),
                    anim("A_JUMP1", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                    anim("A_JUMP2", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                    anim("A_JUMP3", None, &[("A_IDLE", "AC_BREAK_NEXT")], rows()),
                ];
                p
            }
        }
    }

    /// The ask, up to the tick it lands: a body at `x` CROSSING the
    /// rope's line with fall on him. `from_placed` at rest, one step
    /// with his feet above the line (which asks nothing at any x), then
    /// the crossing. `bend_middle` is where this fixture's picture
    /// bends; x=500 and x=620 are its ties, where nothing bends.
    fn crosses_the_line(obj: &PlacedObject, x: f32, t: &Tunables) -> (Gadget, Lion) {
        let mut g = Gadget::from_placed(0, obj, *t).expect("the rope is built");
        let mut lion = Lion::new(x, 210.0, *t);
        lion.vy = 400.0;
        spring_the_rope(&mut g, obj, &mut lion, t);
        assert_eq!(g.state_index(), 0, "a body ABOVE the line is never the ask");
        lion.y = 236.0;
        spring_the_rope(&mut g, obj, &mut lion, t);
        (g, lion)
    }

    /// THE ROPED SPRING (the user, 2026-12-04: "line on the top should
    /// work like trampoline, throw lion up sync with animation"). The
    /// landing on the middle of the line asks `[A_IDLE] A_JUMP2(1)=
    /// K_GEN2`; the rope keeps the lion on its line through the sag,
    /// and the impulse arrives ON THE RECOIL ROW of its own gesture —
    /// the row its art draws the head above the anchor — never before
    /// it. Then the gesture re-arms on its own `AC_BREAK_NEXT`.
    #[test]
    fn the_rope_throws_the_lion_that_falls_on_the_middle_of_its_line() {
        let obj = rope();
        assert!(is_gadget(&obj), "the keyed `[A_IDLE] A_JUMP2(1)=K_GEN2` is the same winding-up");
        let t = Tunables::default();
        assert!(
            Gadget::from_placed(0, &obj, t).is_some_and(|g| g.held()),
            "its rest frame holds behind the keyed starts"
        );

        // The ask is a body CROSSING the line with fall on him: above
        // the line nothing was asked, and the crossing reaches `A_JUMP2`.
        let x = bend_middle(&obj, &t);
        let (mut g, mut lion) = crosses_the_line(&obj, x, &t);
        assert_eq!(g.state_index(), 2, "the crossing asks `[A_IDLE] A_JUMP2(1)=K_GEN2`");
        assert!(g.winding(), "and the rope takes him: the throw waits for its own art");
        let line_y = line_under(&obj.collision, x).expect("the line is under him").0;
        assert!((lion.y - line_y).abs() < 0.01 && lion.vy == 0.0, "held on the line, not thrown on the landing tick");

        // The rows play: through the bend nothing throws, and the
        // release lands on the record's own recoil row (row 5 of six).
        let sag: f32 = obj.anims[2].timeline[..4].iter().map(|(_, d, _)| row_seconds(*d, TIME_FEED_SCALE)).sum();
        let recoil = row_seconds(200, TIME_FEED_SCALE);
        let cycle = rows::object_span_seconds(&obj.anims[2], TIME_FEED_SCALE);
        let mut thrown_at = None;
        let mut clock = 0.0;
        while clock < cycle + PHYS_DT {
            g.step(&obj, PHYS_DT);
            clock += PHYS_DT;
            if clock < sag {
                assert!(!g.take_fling(), "no throw while the line is still bending under him");
            }
            if g.take_fling() && thrown_at.is_none() {
                rope_throw(&obj, &mut lion, &t);
                thrown_at = Some(clock);
            }
        }
        let at = thrown_at.expect("the gesture throws once");
        assert!(
            (sag - PHYS_DT..sag + recoil + PHYS_DT).contains(&at),
            "let go on its recoil row, within the tick the clock steps at: {at:.3} s into a {cycle:.3} s cycle"
        );
        let lift = t.rope_bounce;
        assert_eq!(lion.vy, -lift, "and the throw is the rope's own bump at {lift} px/s");

        // The gesture ends back at the rest, so a rope that has thrown
        // is waiting for the next body — a trampoline re-arms.
        g.step(&obj, cycle * 2.0);
        assert_eq!(g.state_index(), 0, "`A_JUMP2` → `A_IDLE` on its own `AC_BREAK_NEXT` row");
        assert!(g.held(), "and holds its rest frame for the next ask");
    }

    /// The rope mid-throw: the fixture crossed, was taken, and was run
    /// through its own gesture to the impulse — the lion leaves it at
    /// his feet on the line, going up at the rope's bump.
    fn rope_mid_throw(obj: &PlacedObject, t: &Tunables) -> (Gadget, Lion) {
        let (mut g, mut lion) = crosses_the_line(obj, bend_middle(obj, t), t);
        let cycle = rows::object_span_seconds(&obj.anims[2], TIME_FEED_SCALE);
        for _ in 0..(cycle / PHYS_DT) as u32 + 2 {
            g.step(obj, PHYS_DT);
            if g.take_fling() {
                rope_throw(obj, &mut lion, t);
                break;
            }
        }
        (g, lion)
    }

    /// ZARIA.02's OWN surface under its rope — what a body the line lets
    /// go falls onto. The level wrote it: `(520,433)…(682,446)`.
    fn floor_under_rope() -> Vec<PointI32> {
        vec![
            PointI32 { x: 520, y: 433 },
            PointI32 { x: 545, y: 430 },
            PointI32 { x: 566, y: 434 },
            PointI32 { x: 596, y: 444 },
            PointI32 { x: 682, y: 446 },
        ]
    }

    /// The part of the fixture rope's line that answers, in world x:
    /// what `spring_start`..`spring_stop` covers of it. This is derived,
    /// never typed: `the_ropes_spring_span_is_what_its_art_draws` below
    /// is what ties it to the picture.
    fn bouncable(obj: &PlacedObject, t: &Tunables) -> std::ops::RangeInclusive<f32> {
        let (l, r) = (obj.collision[0].x as f32, obj.collision[1].x as f32);
        (l + t.spring_start * (r - l))..=(l + t.spring_stop * (r - l))
    }

    /// The middle of that part of the line — where a run on the rope
    /// starts, and what the fixtures cross it at.
    fn bend_middle(obj: &PlacedObject, t: &Tunables) -> f32 {
        let b = bouncable(obj, t);
        (b.start() + b.end()) * 0.5
    }

    /// One physics tick in the order the engine runs it (`Game::frame`):
    /// the body first, then the machines it stands among. Answers whether
    /// the rope took him on this tick.
    fn step_together(
        lion: &mut Lion,
        input: &StepInput,
        terrain: &Terrain,
        g: &mut Gadget,
        obj: &PlacedObject,
        t: &Tunables,
    ) -> bool {
        lion.step(input, terrain, 2240.0);
        let was = g.winding();
        g.step(obj, PHYS_DT);
        if g.take_fling() {
            rope_throw(obj, lion, t);
        } else if g.winding() {
            carry_on_rope(obj, lion);
        } else {
            spring_the_rope(g, obj, lion, t);
        }
        g.winding() && !was
    }

    /// What a run on the rope IS: the engine's own loop, `Lion::step`
    /// with `input` held, the rope answering in the engine's own order,
    /// over the ground the level wrote under it. Starts from the throw.
    struct RopeRun {
        /// Where the line took him, in order — first the throw he starts
        /// from, then every further taking.
        caught: Vec<f32>,
        /// The highest point above the line any of it carried.
        apex: f32,
        /// Where the level's own ground caught him, `None` if the run
        /// never ended.
        floor: Option<f32>,
    }

    fn run_on_rope(obj: &PlacedObject, t: &Tunables, input: &StepInput) -> RopeRun {
        let (mut g, mut lion) = rope_mid_throw(obj, t);
        let terrain = Terrain::from_polylines(&[floor_under_rope()], 600.0);
        let line_y = line_under(&obj.collision, lion.x).expect("the line is under him").0;
        let mut run = RopeRun { caught: vec![lion.x], apex: 0.0, floor: None };
        for _ in 0..(12.0 / PHYS_DT) as u32 {
            if step_together(&mut lion, input, &terrain, &mut g, obj, t) {
                run.caught.push(lion.x);
            }
            run.apex = run.apex.max(line_y - lion.y);
            if lion.on_level_ground() {
                run.floor = Some(lion.y);
                break;
            }
        }
        run
    }

    /// THE BUMP IS ALONG THE LINE, AND ITS HOLD IS A SURFACE, NOT A
    /// PIN (the user, at this rope: "jumping on rope works only when
    /// lion is in place, any move and fall down", and four reports later
    /// the other half of it: "when im pressing button forward on rope
    /// lion barerly moving forward" / "when lion is bumped up it should
    /// works similar like during jump in air"). Both are about the same
    /// mechanism and both are now true: the throw carries no sideways
    /// speed — `A_JUMP2` is a line bending back up and has no sideways
    /// half, so he leaves going straight up (`vx == 0` at the recoil
    /// row) — and while its rows run his key answers, because what the
    /// hold keeps under him is the authored LINE, not the x that took
    /// him. Measured here at the engine's clock, from the middle of the
    /// bend with a direction held the whole time: he walks 18 px along
    /// the line through one hold and is let go at the x he reached
    /// (659 → 641 here), with `vx == 0`; if he reaches the end of the
    /// record's line first the cycle completes into nothing
    /// (`rope_throw`'s own word) and the fall takes him.
    #[test]
    fn the_ropes_bump_is_vertical_and_its_hold_walks_with_him() {
        let obj = rope();
        let t = Tunables::default();
        let (mut g, mut lion) = crosses_the_line(&obj, bend_middle(&obj, &t), &t);
        assert!(g.winding(), "the bend takes a body with a key on him the same as a still one");
        let caught_at = lion.x;

        let terrain = Terrain::from_polylines(&[floor_under_rope()], 600.0);
        let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
        let cycle = rows::object_span_seconds(&obj.anims[2], TIME_FEED_SCALE);
        let mut thrown = None;
        let mut walked: f32 = 0.0;
        for _ in 0..(cycle / PHYS_DT) as u32 + 2 {
            step_together(&mut lion, &walk, &terrain, &mut g, &obj, &t);
            walked = walked.max(caught_at - lion.x);
            if lion.vy < 0.0 {
                thrown = Some((lion.x, lion.vx));
                break;
            }
        }
        assert!(walked >= 10.0, "a held key answered through the hold and moved him {:.0} px along the line", walked);
        let (at, vx) = thrown.expect("the gesture reaches its recoil row while he is still on the line");
        assert!(
            at < caught_at - 10.0,
            "he is let go where he has walked to, not where the line took him: {caught_at:.1} → {at:.1}"
        );
        assert_eq!(vx, 0.0, "the bump carries no sideways speed");
    }

    /// A LION WALKING ON A ROPE IS CARRIED ALONG IT, AND THE ENDS LET
    /// HIM THROUGH (the user, 2026-12-04, several reports at one rope:
    /// "jumping on rope works only when lion is in place, any move and
    /// fall down", then "as long as i keeps bouncing around middle it
    /// shouldnt fall", then "before first knot and after last knot line
    /// should be penetrable and lion shouldnt bounce", and last "when im
    /// pressing button forward on rope lion barerly moving forward"). At
    /// the engine's own clock, over the level's own platform: the bend
    /// takes him, his key answers through the hold, the line he was taken
    /// on carries him to its end, and there the picture lets him through
    /// and the level's ground takes him — the cycle completing into
    /// nothing rather than throwing him off. Measured at these numbers:
    /// taken at x≈659, thrown up 23 px, and down on the platform the
    /// level wrote at y≈435. The tie end is the same law in the other
    /// direction; `the_ropes_line_asks_nothing_where_its_picture_is_tied`
    /// is that half.
    #[test]
    fn a_running_lion_bounces_along_the_bend_and_its_tie_lets_him_go() {
        let obj = rope();
        let t = Tunables::default();
        let walk = StepInput { dir: -1, push: -1, ..StepInput::default() };
        let run = run_on_rope(&obj, &t, &walk);
        let first = *run.caught.first().expect("the bend takes a falling body");
        let (_, at) = line_under(&obj.collision, first).expect("the rope's line runs under its own taking");
        assert!(
            (t.spring_start..=t.spring_stop).contains(&at),
            "the taking at x={first:.0} is not on the part of the line that bends"
        );
        assert!(run.apex > 5.0, "the rope threw him: {:.0} px up", run.apex);
        let floor =
            run.floor.expect("the line ends and the level's own platform is under it — the walk ends on ground");
        assert!(floor > 400.0, "he came down at y={floor:.0}, not on the ground the level wrote under the rope");
    }

    /// …AND A LION WHO IS NOT WALKING IS NEVER DROPPED (the same second
    /// report: "as long as i keeps bouncing around middle it shouldnt
    /// fall"). Same loop, no key: the rope takes him, throws him, and
    /// its own records re-arm it — the next fall asks it again, at the
    /// same place, as long as the run goes on. His air is free now (the
    /// 2026-12-04 law, `rope_throw`), and this is what says the free air
    /// costs nothing when he asks nothing: standing, he is never dropped.
    #[test]
    fn a_lion_at_rest_bounces_on_the_rope_for_as_long_as_he_stays_on_it() {
        let obj = rope();
        let t = Tunables::default();
        let run = run_on_rope(&obj, &t, &StepInput::default());
        assert!(
            run.caught.len() >= 10,
            "standing on the bend he was taken {} times in twelve seconds — the rope should never let him go",
            run.caught.len()
        );
        assert!(run.floor.is_none(), "the level's ground never took him: y={:?}", run.floor);
    }

    /// …AND THE BUMP IS UNDER HIS OWN JUMP (the same report: "rope
    /// trampoline throw lion to high"). A spring that out-throws a jump
    /// is a launch: the player leaves the line instead of staying on it.
    #[test]
    fn the_ropes_bump_stays_under_his_own_jump() {
        let obj = rope();
        let t = Tunables::default();
        let run = run_on_rope(&obj, &t, &StepInput::default());
        assert!(run.apex > 5.0, "a bump, not a stand: {:.0} px up", run.apex);
        let jump_high = t.jump_velocity * t.jump_velocity / (2.0 * t.gravity_rise);
        assert!(
            run.apex < jump_high,
            "the rope carried him {:.0} px above its line, past the {jump_high:.0} px his own jump reaches",
            run.apex
        );
    }

    /// THE TIES ARE SILENT (the user, 2026-12-04: "in context o line
    /// only middle part of them shoud throw lion, in place when it is
    /// scraped, rest of line should not invoke animation and throwing",
    /// and in play at the same rope: "before first knot and after last
    /// knot line should be penetrable and lion shouldnt bounce"). Where
    /// the picture is tied to its anchor, the same fall asks nothing at
    /// all: no gesture, no hold, no throw. Where it BENDS it asks — the
    /// same line, the same fixture.
    #[test]
    fn the_ropes_line_asks_nothing_where_its_picture_is_tied() {
        let obj = rope();
        let t = Tunables::default();
        let cycle = rows::object_span_seconds(&obj.anims[2], TIME_FEED_SCALE);
        let bend = bouncable(&obj, &t);
        for x in [500.0, *bend.start() - 3.0] {
            let (mut g, mut lion) = crosses_the_line(&obj, x, &t);
            for _ in 0..(cycle / PHYS_DT) as u32 + 4 {
                g.step(&obj, PHYS_DT);
                spring_the_rope(&mut g, &obj, &mut lion, &t);
                if g.take_fling() {
                    rope_throw(&obj, &mut lion, &t);
                }
            }
            assert_eq!(g.state_index(), 0, "the fall at x={x} never asked its `A_JUMP2`");
            assert!(!g.winding(), "the fall at x={x} was never caught");
            assert!(lion.vy > 0.0, "the fall at x={x} is still falling — the picture let it through");
        }
        // And the bend of the same line does ask it: the ties are a part
        // of the line, not a different rule.
        let (g, _) = crosses_the_line(&obj, bend_middle(&obj, &t), &t);
        assert_eq!(g.state_index(), 2, "the bend of the same line asks");
    }

    /// WHERE THE PICTURE BENDS IS WHAT THE ART DRAWS (2026-12-04, the
    /// user at this rope: "before first knot and after last knot line
    /// should be penetrable"). `SPRING_START` is not a typed number: it
    /// is what ZARIA.02's own rope art says, so this reads the cooked
    /// sheet back. `jrope_bat1` frame 0 is the line AT REST: the record
    /// places it at pos (490,230) with `source_anchor` (14,·), so its
    /// first column stands at world x=476. The thick blobs in it —
    /// columns of ink far deeper than the drawn line's own 5-6 px — are
    /// where it is tied and where its segments meet: x≈491-501,
    /// 613-623, 799-805, 904-922. The level authored its surface as
    /// x=490..695, so the FIRST of those knots stands inside the
    /// record's own line, and everything left of it is the tie into the
    /// ground polyline that ends at x=495. The part this engine throws
    /// from therefore begins at that knot's far edge — and this refuses
    /// the constant if either the art or the constant moves.
    #[test]
    fn the_ropes_spring_span_is_what_its_art_draws() {
        let sheet =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets_cooked/zaria-02/sheets/jrope_bat1.png");
        use image::GenericImageView as _;
        let img = image::open(&sheet).expect("the cooked rope sheet is an input this repository carries");
        let frame = image::imageops::crop_imm(&img, 0, 0, 460, 63);
        let deep = |x: u32| (0..63).filter(|y| frame.get_pixel(x, *y).0[3] > 40).count() >= 16;
        let mut blobs: Vec<(u32, u32)> = Vec::new();
        for x in 0..460 {
            if !deep(x) {
                continue;
            }
            match blobs.last_mut() {
                // A knot is read THROUGH the 1-2 px of line between the
                // rows of its wrapping, not as several knots.
                Some(b) if x <= b.1 + 4 => b.1 = x,
                _ => blobs.push((x, x)),
            }
        }
        let knots: Vec<(u32, u32)> = blobs.iter().filter(|b| b.1 - b.0 >= 4).copied().collect();
        assert!(knots.len() >= 3, "the drawn rope's knots are not there to measure: {blobs:?} in {}", sheet.display());
        // The frame's own `source_anchor` is (14,·) at pos (490,230), so
        // column 0 of the picture stands at world x=476.
        let world: Vec<(f32, f32)> = knots.iter().map(|(a, b)| (476.0 + *a as f32, 476.0 + *b as f32)).collect();

        // The blob standing ON the record's own first point is not a
        // knot: it is the line tied to the level's ground, whose polyline
        // ends at x=495. The first knot clear of that tie is the
        // boundary of what bends.
        let obj = rope();
        let t = Tunables::default();
        let (l, r) = (obj.collision[0].x as f32, obj.collision[1].x as f32);
        let first_knot = world.into_iter().find(|(a, _)| *a > l + 20.0 && *a < r).unwrap_or_else(|| {
            panic!(
                "no knot stands inside the line this level wrote ({l}..{r}): the picture reads {blobs:?} in {}",
                sheet.display()
            )
        });
        let asked_from = l + t.spring_start * (r - l);
        assert!(
            (asked_from - first_knot.1).abs() <= 3.0,
            "the ask begins at x={asked_from:.1}, but the picture bends only past x={:.1} — its knots moved, or the constant did",
            first_knot.1
        );
        assert!(
            t.spring_stop >= 1.0,
            "the record's line ends inside the drawn sag, so its own far point is the last thing the rope throws from: `spring_stop` is {}, not 1.0",
            t.spring_stop
        );
    }

    fn tree() -> PlacedObject {
        PlacedObject {
            kind: "TREE".into(),
            ..{
                let mut p = ladder();
                p.pos = PointI32 { x: 750, y: 660 };
                p.collision = vec![PointI32 { x: 750, y: 660 }, PointI32 { x: 810, y: 660 }];
                p.anims = vec![
                    anim("A_TO_GROW", None, &[("A_GROW", "K_GEN2")], vec![(0, 500, false)]),
                    anim("A_GROW", None, &[("A_WAIT", "AC_BREAK_NEXT")], (1..=8).map(|f| (f, 500, false)).collect()),
                    anim("A_WAIT", None, &[("A_SHAKE", "AC_START")], vec![(9, 500, false)]),
                    anim(
                        "A_SHAKE",
                        None,
                        &[("A_WAIT", "AC_TIME")],
                        vec![(10, 500, false), (11, 500, false), (12, 500, false), (9, 500, false)],
                    ),
                ];
                p
            }
        }
    }

    /// ZARIA.02's third water-raised machine, in the rhino's ground: the
    /// `TREE` at (750,660) asks by its OWN name — `[A_TO_GROW]
    /// A_GROW(1)=K_GEN2` — and grown, its authored `0,0;60,0` line is
    /// ground. The engine asks with the record's key, never its own
    /// (the user, 2026-12-03: "that puring close rigno should invoke
    /// growing of tree_tree").
    #[test]
    fn the_tree_answers_the_pour_by_its_own_key_and_its_trunk_becomes_ground() {
        let obj = tree();
        assert!(is_gadget(&obj), "`[A_TO_GROW] A_GROW(1)=K_GEN2` is the same waiting");
        assert_eq!(pour_ask(&obj, 0), "K_GEN2", "the key is read off the record that wrote it");
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).expect("the tree is built");
        assert!(g.held(), "its rest frame holds behind the keyed start");
        assert!(!g.answer(&obj, "K_GEN1"), "it never wrote that key: no `K_GEN1` answer");
        assert!(g.answer(&obj, "K_GEN2"), "the pour asks it by its own `K_GEN2`");
        assert_eq!(g.state_index(), 1, "its `A_GROW` rows are what play");
        let grow = rows::object_span_seconds(&obj.anims[1], TIME_FEED_SCALE);
        g.step(&obj, grow * 2.0);
        assert_eq!(g.state_index(), 2, "`A_GROW` → `A_WAIT`: the grown tree stands grown");

        let mut ground = crate::terrain::Terrain::from_polylines(&[], 800.0);
        assert!(ground.surface_below(780.0, 600.0, 700.0).is_none(), "before it grows nothing is there");
        lay_grown_plant(&obj, "A_GROW", 2, &mut ground);
        assert!(ground.surface_below(780.0, 600.0, 700.0).is_some(), "the authored `0,0;60,0` line is ground");
    }

    #[test]
    fn a_pour_reaches_exactly_its_own_distance_and_no_terrace_above() {
        let box_at = (100.0, 0.0, 200.0, 100.0);
        assert!(pour_reaches((350.0, 50.0), box_at, 50.0, 150.0, POUR_UP), "a gap of exactly the reach");
        assert!(!pour_reaches((351.0, 50.0), box_at, 50.0, 150.0, POUR_UP), "one px further is out");
        assert!(pour_reaches((150.0, 50.0), box_at, 50.0, 1.0, POUR_UP), "inside the box is always in");
        // ZARIA.02's tower at x≈1300, the three placements and the line
        // the user drew (2026-12-03): the plant rooted at (1308,575)
        // answers the lion on the floor at (1340,690) — 115 px up, the
        // level's first pour ask — while the sign rooted at (1310,545)
        // and the ladder rooted at (1350,505) do NOT: "it shouldn't
        // catch object when it is far upper place of pouring".
        assert!(pour_reaches((1340.0, 690.0), (1290.0, 545.0, 1330.0, 585.0), 575.0, POUR_REACH, POUR_UP));
        assert!(!pour_reaches((1100.0, 690.0), (1290.0, 545.0, 1330.0, 585.0), 575.0, POUR_REACH, POUR_UP));
        assert!(!pour_reaches((1340.0, 690.0), (1290.0, 545.0, 1330.0, 585.0), 545.0, POUR_REACH, POUR_UP));
        assert!(!pour_reaches((1340.0, 690.0), (1330.0, 505.0, 1370.0, 551.0), 505.0, POUR_REACH, POUR_UP));
        // and up the route they DO answer: standing on the grown plant
        // at 575, the sign 30 px above and the ladder 70 px above are
        // watered as the level's route intends.
        assert!(pour_reaches((1340.0, 575.0), (1290.0, 545.0, 1330.0, 585.0), 545.0, POUR_REACH, POUR_UP));
        assert!(pour_reaches((1340.0, 575.0), (1330.0, 505.0, 1370.0, 551.0), 505.0, POUR_REACH, POUR_UP));
    }

    #[test]
    fn the_grown_shape_reads_as_the_ground_it_was_laid_as() {
        let poly = plant().collision;
        // On the authored top: flat run at (1330, ~574.7), slope at (1390, ~593.2).
        assert!(feet_on_polyline(&poly, 1330.0, 574.5), "feet on the flat run stand on it");
        assert!(feet_on_polyline(&poly, 1390.0, 594.0), "feet on the slope stand on it");
        assert!(!feet_on_polyline(&poly, 1330.0, 600.0), "feet 25 px below the shape are on the floor, not it");
        assert!(!feet_on_polyline(&poly, 1500.0, 605.0), "past its end it is not there");
    }

    #[test]
    fn no_body_asks_a_plant_or_a_sign_they_are_the_pours() {
        let mut lion = Lion::new(1310.0, 570.0, Tunables::default());
        assert!(!gadget_touches("JBRANCH", (1290.0, 545.0, 1330.0, 585.0), &lion), "standing in it: nothing");
        let t = Tunables::default();
        lion.launch(t.fling_velocity, t.fling_drift_x);
        assert!(
            !gadget_touches("ZTABL", (1290.0, 545.0, 1330.0, 585.0), &lion),
            "not even a launched arc — the can owns these asks"
        );
    }

    /// …and the can owns only its own machines. ZARIA.02's hanging
    /// `POCISK` fruit wait behind the same `K_GEN1` its sign and plants
    /// do, so an ungated pour puts fruit in flight and calls machines
    /// the level never watered (the user, 2026-12-03: pouring where
    /// nothing of the puzzle stands "should do nothing").
    #[test]
    fn the_can_answers_only_its_own_machines_and_no_other_placement() {
        for kind in ["JBRANCH", "TREE", "ZTABL", "DRABINKA"] {
            assert!(is_cans_machine(kind), "{kind} is the can's own machine");
        }
        for kind in ["POCISK", "BAL", "PALMA", "KATAPULT", "LINA", "SEP", "SURPRISE"] {
            assert!(!is_cans_machine(kind), "{kind} is wound for another body and another key");
        }
    }

    #[test]
    fn a_palm_answers_one_brush_with_exactly_one_sway() {
        let obj = palm();
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).unwrap();
        assert!(g.contact(&obj, true), "entering contact fires");
        assert!(!g.contact(&obj, true), "staying in contact never re-arms it");
        assert!(!g.contact(&obj, false));
        assert!(g.contact(&obj, true), "a new brush fires again");
    }

    #[test]
    fn every_other_machine_answers_while_contact_lasts() {
        let obj = ladder();
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).unwrap();
        assert!(g.contact(&obj, true));
        assert!(g.contact(&obj, true), "level semantics, not edges");
    }

    #[test]
    fn ladder_holds_until_touch_then_unrolls_and_parks_extended() {
        let obj = ladder();
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).unwrap();
        assert!(g.held());
        assert_eq!(g.current_frame(&obj).0, 0, "stowed frame while gated");

        assert!(g.touch(&obj), "the ladder starts unrolling on contact");
        assert!(!g.held(), "A_UP -> A_DROP on K_GEN1");

        // Unroll plays at the row-clock scale (9 x 400 units / 4).
        let total = rows::object_span_seconds(&obj.anims[1], TIME_FEED_SCALE);
        g.step(&obj, total * 0.5);
        assert!(g.current_frame(&obj).0 > 0, "mid-unroll frames advance");
        g.step(&obj, total);
        assert!(g.held(), "A_DOWN gate (K_NEVER) parks it");
        assert_eq!(g.current_frame(&obj).0, 10, "holds the fully extended frame");
        // Parked forever: touching does nothing.
        for _ in 0..3 {
            assert!(!g.touch(&obj), "K_NEVER parks forever");
        }
        assert_eq!(g.current_frame(&obj).0, 10);
    }

    /// The ladder's drop is not a thing this engine could name its way to:
    /// `drab.wav` is row 6 of the level's list and nothing is called
    /// `drab`, so no name law reached it and the ladder fell silent. Its
    /// own `[A_DROP]` says it, at its SECOND row — one row in is where the
    /// ladder has actually started to move.
    #[test]
    fn the_ladder_is_heard_where_its_own_drop_asks_it() {
        const DT: f32 = 1.0 / 120.0;
        let mut obj = ladder();
        obj.anims[1].sound = Some((6, vec![1]));
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).unwrap();
        assert!(g.touch(&obj), "the ladder starts unrolling on contact");
        assert_eq!(g.state_index(), 1, "its `A_DROP` rows are what play");
        assert_eq!(g.just_asked(), None, "nothing is asked before its row comes");
        let mut asked = Vec::new();
        for tick in 0..200_u32 {
            g.step(&obj, DT);
            if let Some(row) = g.just_asked() {
                asked.push((tick, row));
            }
        }
        assert_eq!(asked.len(), 1, "one drop, one ask — not one per tick");
        let (tick, row) = asked[0];
        assert_eq!(row, 6, "`drab.wav`, the row its `[A_DROP]` names");
        let at = f64::from(tick + 1) / 120.0; // the clock of the step that asked it
        // The word rides the picture, and this picture runs at the
        // engine's let-down feed (`LETDOWN_SPEEDUP`): the second row of
        // nine 400 ms rows is 0.1 s on the ÷4 clock, and on the
        // let-down's own clock it is half that.
        let row2 = 400.0 / 4_000.0 / f64::from(Tunables::default().letdown_speedup);
        assert!(
            (row2 - 0.01..row2 + 0.01).contains(&at),
            "at its second row of nine 400 ms rows, at the let-down's own feed: \
             tick {tick} is {at:.3} s in, its second row is at {row2:.3} s"
        );
    }

    /// THE LET-DOWN RUNS ON THE ENGINE'S CLOCK (the user, 2026-12-04:
    /// "ladder near sep have little lag since ladder roll down"). The
    /// record's `[A_DROP]` rows — nine of them here, as in `DRAB.MOV` —
    /// are the picture of a ladder coming down to a lion; the wait they
    /// impose before anything is climbable is the complaint. The engine
    /// re-clocks that one state: same frames, same order, same sound
    /// row, in `1 / letdown_speedup` of the record's time — and the
    /// park still lands on the LAST row, because that is the extended
    /// art the rung column is.
    #[test]
    fn the_let_down_parks_on_the_records_last_row_at_the_engines_feed() {
        const DT: f32 = 1.0 / 120.0;
        let obj = ladder();
        let t = Tunables::default();
        let record = rows::object_span_seconds(&obj.anims[1], TIME_FEED_SCALE);
        let mut g = Gadget::from_placed(0, &obj, t).unwrap();
        assert!(g.touch(&obj), "the ask starts the let-down");
        let mut drawn = Vec::new();
        let mut parked_at = None;
        for tick in 0..(record / DT) as u32 + 20 {
            g.step(&obj, DT);
            drawn.push(g.current_frame(&obj).0);
            if g.parked(&obj) {
                parked_at = Some(f64::from(tick) * f64::from(DT));
                break;
            }
        }
        let at = parked_at.expect("the let-down ends at its park");
        let want = f64::from(record / t.letdown_speedup);
        assert!(
            (want - f64::from(DT)..=want + f64::from(DT)).contains(&at),
            "parked at {at:.3} s against the record's {want:.3} s"
        );
        let rows = obj.anims[1].timeline.len();
        for frame in 1..=rows {
            assert!(drawn.contains(&frame), "row {frame} of the let-down was skipped: its picture is not the record's");
        }
        assert_eq!(g.current_frame(&obj).0, rows + 1, "and it holds the fully extended frame it always held");
    }

    /// The plant asks its own row too — and this is the level replacing an
    /// ENGINE READING: the fling used to be answered by name (`katapult`
    /// for the class `KATAPULT`) at the impulse, while `[A_RUN]` asks row
    /// 3 at its SEVENTH row of ten, on the whip, before the lion is let
    /// go. The same row, at the level's second.
    #[test]
    fn the_catapult_asks_its_own_row_on_the_whip_not_at_the_impulse() {
        const DT: f32 = 1.0 / 120.0;
        let mut obj = catapult();
        obj.anims[0].sound = Some((3, vec![6]));
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).unwrap();
        assert!(g.touch(&obj), "the plant starts its gesture");
        let total = f64::from(rows::object_span_seconds(&obj.anims[0], TIME_FEED_SCALE));
        let mut asked = None;
        let mut flung_at = None;
        for tick in 0..200_u32 {
            g.step(&obj, DT);
            if let Some(row) = g.just_asked() {
                assert!(asked.is_none(), "one cycle, one ask");
                asked = Some((tick, row));
            }
            if g.take_fling() && flung_at.is_none() {
                flung_at = Some(tick);
            }
        }
        let (tick, row) = asked.expect("the plant asks for its own row");
        assert_eq!(row, 3, "`katapult.wav`, the row its `[A_RUN]` names");
        let at = f64::from(tick) / 120.0;
        assert!(
            (0.36..0.45).contains(&at),
            "at its seventh row, which is {:.2} of its 0.68 s of rows: \
             tick {tick} is {at:.3} s in",
            at / total
        );
        let fling = flung_at.expect("and it does throw");
        assert!(
            tick < fling,
            "the whip is heard before the impulse: ask tick {tick}, \
             fling tick {fling}"
        );
    }

    #[test]
    fn catapult_cocks_full_gesture_and_throws_at_its_end() {
        let obj = catapult();
        let mut g = Gadget::from_placed(0, &obj, Tunables::default()).unwrap();
        assert!(g.held());
        assert!(g.touch(&obj), "the cat fires on contact…");
        assert!(g.winding(), "…but cocks first: no impulse yet");
        assert!(!g.take_fling());
        let total = rows::object_span_seconds(&obj.anims[0], TIME_FEED_SCALE);
        g.step(&obj, total * 0.7);
        assert!(g.winding(), "still through the bend: hold");
        assert!(!g.take_fling(), "no launch during the bend");
        g.step(&obj, total * 0.15);
        assert!(g.take_fling(), "the impulse rides the upswing, before the settle");
        assert!(!g.take_fling(), "once only");
        g.step(&obj, total);
        assert!(g.held(), "no transitions: the one-shot re-arms at rest");
        assert_eq!(g.current_frame(&obj).0, 0);
        assert!(g.touch(&obj), "and fires again — it is a trampoline");
    }

    fn lion_on_ladder() -> Lion {
        Lion::new(210.0, 540.0, Tunables::default())
    }
    #[test]
    fn a_body_that_never_meets_the_ladder_asks_nothing() {
        // Short of it from below, or level with it past the side: the
        // geometry is the whole rule, and no amount of movement turns a
        // miss into an ask.
        let under = Lion::new(210.0, 620.0, Tunables::default());
        assert!(!gadget_touches("DRABINKA", LADDER, &under), "feet 60 px past its bottom: nothing");
        let past = Lion::new(330.0, 536.0, Tunables::default());
        assert!(!gadget_touches("DRABINKA", LADDER, &past), "beside it, past the slack: nothing");

        // The SEP ladder from the platform under it: standing on that
        // ledge leaves him 89 px short of the stowed bundle, and the
        // engine does not reach for him.
        let mut standing = Lion::new(210.0, 384.0, Tunables::default());
        standing.set_temp_ground();
        assert!(!gadget_touches("DRABINKA", SEP_LADDER, &standing));
    }

    #[test]
    fn the_jump_from_the_platform_below_rolls_down_the_ladder_under_the_sep() {
        // The user's route, and the level's geometry agrees (2026-12-04:
        // "ladder should roll down by jump from platform below in case of
        // ladder below sep"): the held jump from the ledge at 384 carries
        // his feet to 271 — the apex this build measures, 113 px — inside
        // the bundle at (190,247)-(295). That is the ask; and once the
        // ladder has come down to 339 the same platform is inside its
        // rungs.
        let mut reaching = Lion::new(210.0, 271.0, Tunables::default());
        reaching.vy = -20.0;
        assert!(gadget_touches("DRABINKA", SEP_LADDER, &reaching));
        let grip = Lion::new(210.0, 384.0, Tunables::default());
        let z = ClimbZone {
            left: SEP_LADDER_DOWN.0,
            right: SEP_LADDER_DOWN.2,
            top: SEP_LADDER_DOWN.1,
            bottom: SEP_LADDER_DOWN.3,
            rope: false,
        };
        assert!(in_reach(&grip, &z), "and the ladder that came down is grippable from the platform that asked it");
    }

    #[test]
    fn a_lion_standing_at_its_foot_pulls_it_down() {
        // The same test at the height the ladder hangs: ZARIA.02's one at
        // (1350,505) is stowed across the walkway at 569, so standing on
        // that walkway is the ask (the first report of this, the same
        // day: "ladder near sep still not roll down on touch").
        let mut lion = Lion::new(1370.0, 569.0, Tunables::default());
        lion.set_temp_ground();
        assert!(lion.grounded());
        assert!(gadget_touches("DRABINKA", TERRACE_LADDER, &lion));

        // And the plain body contact at a ladder hung to walking height.
        let mut at_foot = lion_on_ladder();
        at_foot.set_temp_ground();
        assert!(gadget_touches("DRABINKA", LADDER, &at_foot));
    }

    // ZARIA.02's ladder under the SEP's ledge, at the placement the level
    // writes (180,245): the rest frame of `drabinka_drabk` (42x48,
    // `source_anchor (-10,-2)`) is the bundle its stowed art draws, and
    // its parked frame — `A_DOWN`, frame 10, 42x92 — the column it hangs.
    // The ground the level puts under it is the line (117,384)…(456,399).
    const SEP_LADDER: (f32, f32, f32, f32) = (190.0, 247.0, 232.0, 295.0);
    const SEP_LADDER_DOWN: (f32, f32, f32, f32) = (192.0, 247.0, 234.0, 339.0);
    // The other one, (1350,505), hung from the edge of the upper terrace:
    // stowed (1360,507)-(1402,555), and to 675 once down — across the
    // walkway the level puts at (1294,569)-(1361,569).
    const TERRACE_LADDER: (f32, f32, f32, f32) = (1360.0, 507.0, 1402.0, 555.0);

    // A rope box like the stowed LINA's art at (525, 525).
    const ROPE: (f32, f32, f32, f32) = (541.0, 532.0, 565.0, 600.0);
    #[test]
    fn a_jump_tap_asks_the_rope_and_the_ladder_alike() {
        // Both hang over a route and both are asked by tapping them on the
        // way up — one rule for the two climbables. (The ladder's
        // arc-only reading is what this replaces; `gadget_touches` carries
        // the records it overrode.)
        let mut at_rope = Lion::new(550.0, 590.0, Tunables::default());
        at_rope.vy = -300.0;
        assert!(!at_rope.launched);
        assert!(gadget_touches("LINA", ROPE, &at_rope));
        let mut at_ladder = lion_on_ladder();
        at_ladder.vy = -300.0;
        assert!(gadget_touches("DRABINKA", LADDER, &at_ladder));
    }
    #[test]
    fn the_catapult_launch_arc_unrolls_the_ladder_too() {
        let mut lion = lion_on_ladder();
        let t = Tunables::default();
        lion.launch(t.fling_velocity, t.fling_drift_x);
        assert!(lion.launched, "the fling marks the arc");
        assert!(gadget_touches("DRABINKA", LADDER, &lion));
    }
    #[test]
    fn the_catapult_needs_a_landing_from_above() {
        let cat = (293.0, 566.0, 329.0, 642.0);
        let mut falling = Lion::new(310.0, 580.0, Tunables::default()); // feet just past the top edge
        falling.vy = 300.0;
        assert!(gadget_touches("KATAPULT", cat, &falling));
        let rising = Lion::new(310.0, 580.0, Tunables::default());
        assert!(!gadget_touches("KATAPULT", cat, &rising), "running into the plant from the side does nothing");
    }

    // The mid-map PALMA at (820,435): its unmirrored rest-frame art
    // box — the same geometry `gadget_box` yields and the renderer
    // draws. (The other two palms are the MIRRORED `palml` variant;
    // their boxes live on the other side of `pos`, see the
    // mirror test below.)
    const PALMA_BOX: (f32, f32, f32, f32) = (826.0, 447.0, 920.0, 551.0);
    #[test]
    fn the_palm_sway_starts_on_real_contact_not_near_it() {
        // Feet still above the crown: the old 58 px halo would have
        // rustled it already — now nothing happens until he touches.
        let above = Lion::new(873.0, 400.0, Tunables::default());
        assert!(!gadget_touches("PALMA", PALMA_BOX, &above));
        // Just short of the crown's side: the old 25 px slack would
        // have answered too.
        let beside = Lion::new(960.0, 500.0, Tunables::default());
        assert!(!gadget_touches("PALMA", PALMA_BOX, &beside));
        // A real brush starts it.
        let brushing = Lion::new(873.0, 460.0, Tunables::default());
        assert!(gadget_touches("PALMA", PALMA_BOX, &brushing));
    }
    /// With the backdrops off the ground IS the level, so its lines have
    /// to be solid: every step of a slope covered, nothing drawn off the
    /// line. One rectangle per endpoint pair — the old draw — turns a
    /// slope into a filled block instead.
    #[test]
    fn ground_lines_are_solid_along_a_slope() {
        let pt = |x: i32, y: i32| ll_cook::manifest::PointI32 { x, y };
        let rects = ground_line_rects(&[vec![pt(0, 100), pt(40, 120), pt(40, 150)]]);
        // Every column of the slope has a cell, and that cell sits on the
        // line it belongs to.
        for x in 0..=40 {
            let cell = rects.iter().find(|r| r[0] <= x as f32 && r[0] + r[2] > x as f32 && r[3] == 1.0);
            let Some([_, y, ..]) = cell else {
                panic!("gap in the line at x={x}");
            };
            let want = 100.0 + 20.0 * (x as f32 / 40.0);
            assert!((y - want).abs() <= 1.0, "cell at x={x} sits at {y}, off the line ({want})");
        }
        // Same down a vertical run.
        for y in 120..150 {
            assert!(
                rects.iter().any(|r| r[2] == 1.0 && r[1] <= y as f32 && r[1] + r[3] > y as f32),
                "gap in the vertical run at y={y}"
            );
        }
        // A flat run stays one rectangle — no need to walk it.
        let flat = ground_line_rects(&[vec![pt(0, 100), pt(300, 100)]]);
        assert_eq!(flat.len(), 1, "an axis-aligned run is one rectangle");
        assert_eq!(flat[0], [0.0, 100.0, 300.0, 1.0]);
    }
}
