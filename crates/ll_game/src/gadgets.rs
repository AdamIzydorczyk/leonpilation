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
//! palms — plays its one-shot cycle once and re-arms. Only the fling
//! impulse is an engine constant: the original's throw lives in the
//! platform (SOLID-family) code the reference project still lists as
//! unmodeled, so it is a clean tuned value like the lion's own.

use ll_cook::manifest::PlacedObject;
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
    obj.anims.first().is_some_and(|a| a.gate.is_some())
}

/// When the caught lion is released: a fraction of the one-shot
/// cycle. The plant bends (0–~60%), whips back up (~60–80%) and
/// settles (last fifth). Throwing AT the end forced the impulse to
/// wait for the settle — it dragged; ~0.8 releases him WITH the
/// upswing, while the recovery frames still play behind him.
pub(crate) const FLING_MOMENT: f32 = 0.8;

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
            held: obj.anims[0].gate.is_some(),
            clock: 0.0,
            pending_fling: false,
            fling_ready: false,
            was_touching: false,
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

    /// What to draw: (frame index, authored mirror) of the live state.
    /// Authored `0,duration` pacing rows hold the current picture
    /// (the playback component resolves them), they are never drawn
    /// as an index.
    pub fn current_frame(&self, obj: &PlacedObject) -> (usize, bool) {
        let anim = &obj.anims[self.state];
        if self.held || anim.timeline.is_empty() {
            return playback::held_frame(anim, 0);
        }
        let mut acc = 0.0;
        let mut entry = anim.timeline.len() - 1;
        for (i, (_, d, _)) in anim.timeline.iter().enumerate() {
            acc += row_seconds(*d, TIME_FEED_SCALE);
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
        // silence.
        if !self.asked_done
            && let Some((row, _)) = ask_at(Some(anim)).filter(|(_, at)| self.clock >= *at)
        {
            self.asked = Some(row);
            self.asked_done = true;
        }
        let total = rows::object_span_seconds(anim, TIME_FEED_SCALE).max(0.05);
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

    /// True while the plant holds a caught lion through its cocking
    /// gesture (bend and release).
    pub fn winding(&self) -> bool {
        self.pending_fling
    }

    /// Consumes the release edge: true on the tick the throw
    /// animation reaches its upswing (`FLING_MOMENT`) — main
    /// launches the lion then, riding the whip of the cocking
    /// motion rather than waiting for the plant to settle.
    pub fn take_fling(&mut self) -> bool {
        std::mem::replace(&mut self.fling_ready, false)
    }
}

pub(crate) fn tick_gadgets(
    gadgets: &mut [Gadget],
    level: &LevelAssets,
    lion: &mut Lion,
    sound: &sound::Sound,
    props: &Tunables,
) {
    for g in gadgets {
        let Some(obj) = level.manifest.objects.get(g.src_index) else { continue };
        g.step(obj, PHYS_DT);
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
            let still_on = gadget_box(level, obj, 0, obj.anims[0].mirrored).is_some_and(|b| {
                lion.x + 20.0 > b.0 && lion.x - 20.0 < b.2 && lion.y > b.1 - 40.0 && lion.y < b.1 + 60.0
            });
            if still_on {
                lion.launch(props.fling_velocity, props.fling_drift_x);
                log::info!("catapult fling at ({:.0},{:.0})", lion.x, lion.y);
            } else {
                log::debug!("catapult throw cancelled: the lion left the plant");
            }
            continue;
        }
        if g.winding() {
            // While the plant animates, its (moving) top is a
            // temporary one-way surface: the lion can stand on it —
            // natural idle pose, can walk or jump off like any
            // ground — and it carries him down through the bend.
            let (frame, mirrored) = g.current_frame(obj);
            let Some(b) = gadget_box(level, obj, frame, mirrored) else {
                continue;
            };
            if lion.vy >= 0.0
                && lion.x + 20.0 > b.0
                && lion.x - 20.0 < b.2
                && lion.y >= b.1 - 6.0
                && lion.y <= b.1 + 30.0
            {
                lion.y = b.1;
                lion.vy = 0.0;
                lion.set_temp_ground();
            }
            continue;
        }
        if !g.held() {
            continue;
        }
        let (frame, mirrored) = g.current_frame(obj);
        let Some(b) = gadget_box(level, obj, frame, mirrored) else { continue };
        // PALMA crowns answer the rising edge only — one brush is
        // exactly one sway cycle, standing on one never re-arms it.
        if !g.contact(obj, gadget_touches(&obj.kind, b, lion)) {
            continue;
        }
        if g.touch(obj) {
            log::info!("gadget {} triggered", obj.kind.to_lowercase());
        }
    }
}

/// Who may trigger a gadget, per family:
/// - `KATAPULT`: only landing ON it from above (a fling, not a brush);
/// - `PALMA`: real body contact with the art box only — one sway
///   cycle per brush (edge-triggered, see `Gadget::contact`);
/// - `LINA` ropes: any body contact — you jump up and grab the rope,
///   and it drops down to the ground where you can climb it;
/// - `DRABINKA` ladders: contact only inside a catapult-launched arc
///   (the level's opening routes the lion through the throw), so a
///   running or ordinary jump must not unroll them.
pub(crate) fn gadget_touches(kind: &str, b: (f32, f32, f32, f32), lion: &Lion) -> bool {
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
    if kind.eq_ignore_ascii_case("DRABINKA") {
        lion.launched && in_y && x_overlap(25.0)
    } else {
        in_y && x_overlap(25.0)
    }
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
        let rope = obj.kind.eq_ignore_ascii_case("LINA");
        if !rope && !obj.kind.eq_ignore_ascii_case("DRABINKA") {
            return None;
        }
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
        let at = f64::from(tick) / 120.0;
        assert!(
            (0.09..0.15).contains(&at),
            "at its second row of nine 400 ms rows on the ÷4 row clock: \
             tick {tick} is {at:.3} s in"
        );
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
    fn a_walking_or_jumping_lion_never_triggers_the_ladder() {
        let lion = lion_on_ladder();
        assert!(!lion.launched);
        assert!(
            !gadget_touches("DRABINKA", LADDER, &lion),
            "body contact on the ground or from a plain jump must not unroll it"
        );

        // Even mid-jump past it: same answer.
        let mut jumping = lion_on_ladder();
        jumping.vy = -500.0;
        assert!(!gadget_touches("DRABINKA", LADDER, &jumping));
    }

    // A rope box like the stowed LINA's art at (525, 525).
    const ROPE: (f32, f32, f32, f32) = (541.0, 532.0, 565.0, 600.0);
    #[test]
    fn a_plain_jump_drops_the_rope_the_ladder_stays_stowed() {
        // The rope hangs over the route: tapping it on the way past
        // (no launch arc) is exactly what unrolls it. The ladder, at
        // the same spot in the same jump, does NOT move.
        let mut jumping = Lion::new(550.0, 590.0, Tunables::default());
        jumping.vy = -300.0;
        assert!(!jumping.launched);
        assert!(gadget_touches("LINA", ROPE, &jumping));
        assert!(!gadget_touches("DRABINKA", LADDER, &jumping));
    }
    #[test]
    fn only_the_catapult_launch_arc_unrolls_the_ladder() {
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
