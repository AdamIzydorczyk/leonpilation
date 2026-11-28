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

/// Cooldown after an attack completes, so a creature does not stutter
/// its attack animation while the lion stands in the box.
const ATTACK_COOLDOWN: f32 = 0.8;

/// Safety floor for one state's playback length when its timeline
/// carries no usable durations.
const FALLBACK_STATE_SECONDS: f32 = 1.2;

/// Row-clock playback scale for time-fed object states: their authored
/// rows are multiples of the original engine's 100-unit row clock
/// (measured by the reference project), not literal milliseconds; ÷4
/// lands them near one engine row per 100 ms. Tuning knob — raise it
/// to slow attacks/unrolls, lower it to speed them up.
pub(crate) const TIME_FEED_SCALE: f32 = 4.0;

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
    /// Last non-zero patrol intent (survives the pause at the bounds).
    dir: f32,

    grounding: Option<usize>,
    run_anim: usize,
    atk_anim: Option<usize>,
    attack_len: f32,
    /// True while the A_ATAK state is playing (the combat pass will
    /// read this to apply contact damage).
    pub attacking: bool,
    attack_timer: f32,
    cooldown: f32,
    animator: Animator,
    /// Horizontal px travelled since the animation was last fed
    /// (distance feed for BY_X states, `obj_walk`'s accumulator).
    moved: f32,
    /// Which anim entry the animator last advanced to; the caller
    /// resolves frame + authored mirror from the manifest with it.
    entry: usize,
}

impl Creature {
    /// Spawn an actor. `rest_frame_h` is the height of `rest_frame()`'s
    /// sprite frame (from the sheet), used only to place the foot.
    pub fn from_placed(src_index: usize, obj: &PlacedObject, rest_frame_h: i32) -> Option<Self> {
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
        let scope_x = obj.scope.first().copied().unwrap_or(0) as f32;
        let scope_y = obj.scope.get(1).map_or(scope_x, |v| *v as f32);
        let spawn = if swimmer {
            (obj.pos.x as f32, obj.pos.y as f32)
        } else {
            spawn_pos(obj, rest_frame_h)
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
            swimmer,
            dir: -1.0,
            grounding: None,
            run_anim,
            atk_anim,
            attack_len: atk_anim
                .map_or(FALLBACK_STATE_SECONDS, |i| anim_seconds(&obj.anims[i])),

            attacking: false,
            attack_timer: 0.0,
            cooldown: 0.0,
            animator: Animator::new(),
            moved: 0.0,
            entry: 0,
        })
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
        self.animator.set_timeline(&timeline_of(anim), Tempo::LegacyLoop);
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
    pub fn step(&mut self, dt: f32, terrain: &Terrain, lion: (f32, f32), world_h: f32) {
        // A creature that fell into a pit returns to its post.
        if self.y > world_h + PIT_RESPAWN_MARGIN {
            self.x = self.spawn.0;
            self.y = self.spawn.1;
            self.vx = 0.0;
            self.vy = 0.0;
            self.grounding = None;
        }

        self.cooldown = (self.cooldown - dt).max(0.0);
        if self.attacking {
            self.attack_timer -= dt;
            if self.attack_timer <= 0.0 {
                self.attacking = false;
                self.cooldown = ATTACK_COOLDOWN;
            }
        } else if self.atk_anim.is_some()
            && self.cooldown <= 0.0
            && (lion.0 - self.x).abs() < ATTACK_BOX.0
            && (lion.1 - self.y).abs() < ATTACK_BOX.1
        {
            self.attacking = true;
            self.attack_timer = self.attack_len;
        }

        // Intent: stand while attacking, chase the lion once noticed
        // (authored `scope=`), otherwise patrol the authored bounds.
        let noticed = self.scope.0 > 0.0
            && (lion.0 - self.x).abs() < self.scope.0
            && (lion.1 - self.y).abs() < self.scope.1;
        // Spot-loop swimmers hold their post: the leap lives in the
        // frames, not in travel.
        let mut dir = if self.swimmer { 0.0 } else { self.dir };
        if !self.swimmer && self.x <= self.bounds.0 {
            dir = 1.0;
        } else if !self.swimmer && self.x >= self.bounds.1 {
            dir = -1.0;
        }
        if self.attacking {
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
        if self.gravity > 0.0 {
            self.vy = (self.vy + self.gravity * dt).min(MAX_FALL);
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
                if self.vy > 0.0
                    && let Some((s, y)) = terrain.surface_below(self.x, prev_y - 0.01, self.y)
                {
                    self.y = y;
                    self.vy = 0.0;
                    self.grounding = Some(s);
                }
            }
        }
    }

    fn active_anim(&self) -> usize {
        if self.attacking { self.atk_anim.unwrap_or(self.run_anim) } else { self.run_anim }
    }
}

fn timeline_of(anim: &ObjectAnim) -> StateTimeline {
    StateTimeline {
        state: anim.state.clone(),
        sheet: String::new(),
        timeline: anim.timeline.iter().map(|(f, d, _)| (*f, *d)).collect(),
        commands: Vec::new(),
        moves: Vec::new(),
        loops: Vec::new(),
    }
}

/// Wall-clock length of one playthrough of a time-fed state, at the
/// row-clock playback scale (this is also the attack state's lifetime,
/// keeping the state timer and the animation in lockstep).
fn anim_seconds(anim: &ObjectAnim) -> f32 {
    let total = anim.timeline.iter().map(|(_, d, _)| *d as f32 / 1000.0).sum::<f32>();
    if total <= 0.0 { FALLBACK_STATE_SECONDS } else { total / TIME_FEED_SCALE }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lion::PHYS_DT;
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
                    by_x: true,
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
                    by_x: false,
                    gate: None,
                    transitions: vec![],
                    physics: None,
                },
            ],
            bounds: Some([100, 180]),
            scope: vec![20],
            damage: Some(15),
            energy: Some(20),
            physics: Some(ObjectPhysics {
                accel: [100.0, 0.0],
                cap: [40.0, 0.0],
                gravity: [0.0, 100.0],
            }),
            group: None,
            params: vec![],
        }
    }

    /// rest frame h = 31 → spawn foot = 681 (the authored foot line).
    const FOOT: i32 = 31;

    #[test]
    fn pacing_rows_hold_the_last_frame_never_an_index() {
        // The authored fish shape: art rows then a trailing
        // `0,4400,GOTO 2` rest. During the hold the actor keeps
        // drawing the last real frame — nothing indexes frame usize::MAX.
        let mut obj = worm();
        obj.anims[0].by_x = false;
        obj.anims[0].timeline =
            vec![(0, 100, true), (1, 100, true), (NO_ART_FRAME, 4400, false)];
        let mut c = Creature::from_placed(0, &obj, FOOT).unwrap();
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
        Creature::from_placed(0, &worm(), FOOT).expect("worm is an actor")
    }

    #[test]
    fn lands_on_the_terrain_and_patrols_inside_its_bounds() {
        let mut c = spawn();
        let terrain = flat();
        let mut xs = vec![c.x];
        for _ in 0..600 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), 700.0);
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
        let mut c = Creature::from_placed(0, &wide, FOOT).unwrap();
        let terrain = flat();
        for _ in 0..120 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), 700.0); // settle + patrol left
        }
        let before = c.x;
        let lion = (before + 50.0, 680.0);
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, lion, 700.0);
        }
        assert!(c.x > before, "chases toward the lion ({before} -> {})", c.x);
    }

    #[test]
    fn attacks_when_the_lion_steps_into_the_box_then_ends() {
        let obj = worm();
        let mut c = spawn();
        let terrain = flat();
        for _ in 0..60 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), 700.0);
        }
        let lion = (c.x + 30.0, 680.0);
        c.step(PHYS_DT, &terrain, lion, 700.0);
        assert!(c.attacking, "inside the danger box: attack");

        let anim_i = c.current_frame(&obj).0;
        assert_eq!(obj.anims[anim_i].state, "A_ATAK", "attack state drives the art");

        // The lion stays in the box: the attack is time-bounded (its
        // authored durations) and ends before any re-trigger.
        let mut ended = false;
        for _ in 0..(600 + 30) {
            c.step(PHYS_DT, &terrain, lion, 700.0);
            ended |= !c.attacking;
            if ended {
                break;
            }
        }
        assert!(ended, "the attack state is time-bounded");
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
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), 700.0); // hit the bound, turn right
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
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), 700.0);
        }
        assert!(c.moved > 4.0, "steps accumulate travelled px");
    }

    #[test]
    fn zero_gravity_scripts_keep_their_authored_height() {
        let obj = PlacedObject {
            physics: Some(ObjectPhysics { accel: [100.0, 0.0], cap: [40.0, 0.0], gravity: [0.0, 0.0] }),
            ..worm()
        };
        let mut c = Creature::from_placed(0, &obj, FOOT).unwrap();
        let terrain = flat();
        for _ in 0..300 {
            c.step(PHYS_DT, &terrain, (5000.0, 680.0), 700.0);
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
            assert!(Creature::from_placed(0, o, FOOT).is_none());
        }
    }
}
