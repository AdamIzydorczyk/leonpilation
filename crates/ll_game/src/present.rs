//! The picture this engine paints: every sprite builder, in one place (moved
//! out of `main.rs` intact, docs/archive/REFACTOR-PLAN.md P1). The physics owns
//! where things ARE; this module owns what they LOOK like — the sheet and frame
//! an action or a state draws (`sheet_frame`, the lion's mirroring law), how
//! placed art is anchored to the world (`picture_at`, `actor_sprite`, the
//! swimmer split at its water line), the level's authored interface
//! (`hud_sprites`), and the framing of a spent life (`death_screen_sprites`).
//! Nothing here changes a body's place; the builders only answer "draw it".
//!
//! The frame ASSEMBLY came here too (2026-12-01):
//! the picture half of a frame — `build_frame` and its sprite passes
//! (`backdrop_sprites`, `placement_sprites`, `air_and_ground_sprites`,
//! `figure`, `foreground_sprites`, `gas_sprites`, `interface` — in that
//! order, which IS the draw order; the one plane the level's own `speed=`
//! word puts nearer than the world is painted by the pass after the
//! figure, see `is_the_foreground_plane`), the lion's animator and its sheet-reading
//! rules (`lion_playback`, `set_lion_playback`, `lion_sheet_name`,
//! `lion_sheet`, `lion_body`, `row_art_state`), and the parallax maths
//! (`backdrop_tiles`, `backdrop_anchor`, `plane_shift`). They sit as an
//! `impl Game` block here, at `Game`'s own module distance from
//! `state.rs`; the frame loop still calls them from the root.

use std::collections::HashMap;

#[cfg(test)]
use ll_format::manifest::BakedLayer;
use ll_format::manifest::StateTimeline;
#[cfg(test)]
use ll_render::TexId;
use ll_render::{Camera, FrameUnavailable, Lens, Sprite, SpriteMode};

#[cfg(test)]
use crate::assets::{self, LevelAssets};
use crate::creatures;
#[cfg(test)]
use crate::follow::FollowCam;
#[cfg(test)]
use crate::gadgets::is_wall_target;
use crate::gadgets::{ground_line_sprites, hitbox_overlay_sprites};
#[cfg(test)]
use crate::items::{Inventory, ItemKind};
use crate::level_build::{Owner, world_size};
use crate::lion::{Action, PHYS_DT};
#[cfg(test)]
use crate::lion::{Facing, Lion};
#[cfg(test)]
use crate::mechanics;
use crate::playback::Animator;
#[cfg(test)]
use crate::playback::find_timeline;
use crate::powerups::Effect;
use crate::powerups::{ARMOR_BAND_PX, ARMOR_BEND_PX};
use crate::rows::{self, Tempo};
use crate::state::Game;
use crate::view::{frame_for, whole_level};
use crate::{draw_order, is_decor, rides_a_plane};

mod hud;
mod planes;
mod sprites;
#[cfg(test)]
mod tests;

pub(crate) use hud::*;
pub(crate) use planes::*;
pub(crate) use sprites::*;

impl Game {
    /// The action → authored-row-list map: which timeline and which
    /// clock each state asks for; `set_lion_playback` is what feeds
    /// them to the animator. The picture follows the ARMED blow, not
    /// the spec's index — `restart_fresh_pose` copied exactly the rows
    /// the state is running, and this plays those.
    // One arm per pose the engine can be in: the record it plays and the
    // clock it plays it at. This body's length IS that list — moving a pose
    // out would take its rows away from the law that names them, which is
    // the same reason `World::boot` and the tunables tables stay whole.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn lion_playback(&mut self, action: Action, sim_dt: f32) -> (Option<(StateTimeline, Tempo)>, f32) {
        let Some(lion) = &mut self.world.lion else {
            return (None, 0.0);
        };
        // THE STAND HIS OWN FAMILY HANDS HIM AT THE BOTTOM (`[A_STAND]`,
        // the record `A_SWIM(1)=AC_DUP` names): asked once, before the
        // match, and answered only by the three ground poses below — the
        // poses the engine runs in that state's place. It outranks the
        // level's stand and the walk's cell because it is the RUNNING
        // state, and it is asked by no other pose: his walk, his blows
        // and his weapon poses are states with their own art. The picture
        // half asks the same order (`Lion::running_sheet`), so the rows
        // and the sheet can never disagree about what is playing.
        let stand = lion.stand_playback();
        let timeline = match action {
            Action::Walk => {
                self.world.walk_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(Animator::WALK_CYCLE_SECONDS)))
            }
            // HIS OWN STAND, OR THE FRAME HE STANDS ON. A level that draws a
            // standing performance of its own (`[A_DRAP]`: 30 rows, 14.5 s of
            // it on ZARIA) is played from that record at its own pacing; a
            // level that draws none is answered as its AIR pose already is —
            // the walk's held frame, held, never run: those twelve rows of
            // 4–6 ms are a gait, not a stand. CITED, NOT DROPPED: ENA.03's
            // own `[A_IDLE]` stays unread — running its rows would walk him on
            // the spot at the bottom, the fault already refused for the crouch
            // drawn walking (§A held look gesture is played once, then held),
            // and `Lion::running_sheet` is the picture half of this answer.
            // FIRST of all, the stand the water's own family hands him
            // (`[A_STAND]`, above): at that moment it IS the RUNNING state,
            // and the order this engine asks the reaches in puts the running
            // state before the level's stand (§a lion's sheet is the word its
            // own state writes) — the picture half asks it the same way, the
            // level's own `seq=idle` sheet having been answered before
            // `Lion::running_sheet` is reached at all. Measured: no level
            // writes a stand of that kind AND this family, so the two cannot
            // be asked at the same moment.
            Action::Idle => stand
                .or_else(|| self.world.idle_timeline.as_ref().map(|timeline| (timeline, Tempo::LegacyLoop)))
                .or_else(|| self.world.walk_timeline.as_ref().map(|timeline| (timeline, Tempo::LegacyHold))),
            // Working on a boulder (A_KAMIEN): the authored row list,
            // played once across exactly the ticks the physics gave the
            // gesture, so the stick bites at the row the art does it.
            Action::Pry => self
                .world
                .pry_timeline
                .as_ref()
                .map(|timeline| (timeline, Tempo::Cycle(self.world.pry_ticks as f32 * PHYS_DT))),
            // The tool held out at nothing (`A_KAMIEN_PR` with the stick,
            // `A_KILOF_PR` with the pickaxe): the level's rows, played
            // once at the same ÷4 clock the real gesture runs at, and
            // then its LAST row held — which is the frame its first row
            // is, the tool out at nothing. The pose ends when the key
            // does, not when the art does (`Lion::step`).
            Action::Wind => lion
                .wind_tool()
                .and_then(|tool| self.world.wind_ups.get(&tool))
                .map(|walkman| (&walkman.timeline, Tempo::Cycle(walkman.seconds))),
            // Letting go (A_RZUT): the authored row list, played once
            // across exactly the ticks the physics were given for it — the
            // same pairing as the stone gesture, and what makes the fruit
            // leave the hand at the row the art opens it, not before.
            Action::Throw => self
                .world
                .throw_timeline
                .as_ref()
                .map(|timeline| (timeline, Tempo::Cycle(self.world.throw_rows as f32 * PHYS_DT))),
            // Letting go on air (A_RZUT_UP, the `i` sheet): the same
            // pairing with the physics — the row list played once across
            // exactly the ticks the gesture was given — and the fruit
            // leaves at this record's own empty-hand row.
            Action::ThrowUp => self
                .world
                .air_throw_timeline
                .as_ref()
                .map(|timeline| (timeline, Tempo::Cycle(self.world.air_throw_rows as f32 * PHYS_DT))),
            // Cutting holds in the rock (A_KILOF): the authored row loop,
            // played once per pass — the same pass whose `m 9,-40` rows
            // moved him — so the chop and the pull end together.
            Action::Chisel => {
                self.world.chisel_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(self.world.chisel_seconds)))
            }
            // Sitting down with the radio (`A_TO_BOR`): its rows, once, at
            // the pacing they write — the state is nothing but its art, so
            // the two clocks are one and it ends where its rows end. Its
            // last five rows name the `borring` sheet, not `idle`;
            // `lion_sheet` draws the row he is on (`StateTimeline::art`).
            Action::Walkman => self.world.walkman_sit.as_ref().map(|timeline| (timeline, Tempo::LegacyHold)),
            // The wait (`A_BORRING`): its rows, repeating the rows its own
            // jump names and never the ones before them, at their own
            // pacing — he fiddles with the radio until he asks to go, which
            // is the only end the state has (`Lion::start_walkman`).
            Action::Boring => self.world.walkman_play.as_ref().map(|timeline| (timeline, rows::loop_rows(timeline))),
            // Putting it away (`A_BOR_END`): three rows back down, once,
            // and the standing state again.
            Action::BoringEnd => self.world.walkman_end.as_ref().map(|timeline| (timeline, Tempo::LegacyHold)),
            // In the water (A_WPAD / A_WYJSCIE): each state played once
            // across exactly the ticks its rows gave it, the same way the
            // stone gesture is played, so the art and the physics end
            // together. The body does not move while they run.
            Action::Dive => {
                self.world.dive_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(self.world.dive_seconds)))
            }
            // The ending (A_ODLOT): played once across exactly the ticks
            // its rows gave it, like every other authored one-shot here.
            // Its own record says the body is carried (`lock` on every
            // row, `G=0,0`), so it does not move while they run.
            Action::Death => {
                // Deflating: every row for the length its own record
                // wrote, at the ÷4 row clock like every other authored
                // state here — ONE pace from its first row to its last,
                // which is what reads as in time with the tune it is
                // heard with. Not stepped uniformly the way the
                // departure and the tool gestures are, because its row
                // list is longer than the state's own (`stretch_deflation`
                // adds copies to cover the tune): the rows its own
                // `GOTO_REL -3` names are the cycle, and the puffing
                // half before them is the way in, played once.
                let timeline = self.world.death_timeline.as_ref();
                timeline.map(|timeline| (timeline, Tempo::StateFeedFrom(self.world.death_loop)))
            }
            Action::Departure => {
                // While its rows run: played once across exactly the
                // ticks they gave. After them: its last row, held.
                let held = lion.departed();
                let timeline =
                    if held { self.world.departure_end.as_ref() } else { self.world.departure_timeline.as_ref() };
                let tempo = if held { Tempo::LegacyHold } else { Tempo::Cycle(self.world.departure_seconds) };
                timeline.map(|timeline| (timeline, tempo))
            }
            // The balloon ride: the state the chain puts at this point
            // draws, at the clock that state itself carries
            // (`Lion::ride_playback`) — the walk art at the gait clock,
            // the one-shot states once across their own rows, the steers
            // looping their rows while the key holds. No word is asked
            // here: RAN spells all of these `uj*`, and the state that
            // runs IS the picture.
            Action::BalloonWear
            | Action::BalloonToBalloon
            | Action::BalloonBoard
            | Action::BalloonFly
            | Action::BalloonLand
            | Action::BalloonSetDown => lion.ride_playback(),
            // The swim gait: the state the running medium puts at this
            // point draws, at the clock that state itself carries
            // (`Lion::swim_playback`) — the gait and its art pair at
            // their face value like the idle, the steers at the walk's
            // tuned cycle like the walk, the way in once across its
            // counted rows. ENA spells every sheet as a number; the
            // state that runs IS the picture.
            Action::ToSwim | Action::Swim | Action::SwimTurnBack | Action::SwimUp | Action::SwimDown => {
                lion.swim_playback()
            }
            // A weapon pose: the pose the running state is under
            // draws, at the clock its own records carry
            // (`Lion::fire_playback`) — every pose at its face
            // value, the water trio's self-line being the re-loop a
            // held key asks for and the walk pair's rows being one
            // shot. No `seq=` word names these states; the pose
            // that runs IS the picture.
            Action::FireFwd | Action::FireUp | Action::FireDown | Action::FireWalk | Action::FireStand => {
                lion.fire_playback()
            }
            // The level's own ending walk: the leg that runs draws,
            // at the clock its own rows gave it (`Lion::finish_playback`)
            // — the finish and the change once across their rows, the
            // change's last frame held while the ending flow takes the
            // run (the departure's reading). ENA spells neither with a
            // `seq=` word; the state that runs IS the picture.
            Action::FinishLevel | Action::ChangeLevel => lion.finish_playback(),
            Action::DiveOut => {
                self.world.exit_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(self.world.exit_seconds)))
            }
            // Fighting: the rows of the blow now armed (`armed_blow`,
            // taken from the lion each frame), played once across
            // exactly the ticks those rows gave them — the same way
            // the stone gesture and the water states are played —
            // then the authored end the state's chain names. The
            // strike windows were converted at this same clock, so
            // the blow lands at the rows the art has the arm out.
            Action::Fight | Action::FightDown | Action::FightUp => {
                self.world.armed_blow.as_ref().map(|blow| (&blow.timeline, Tempo::Cycle(blow.atk_seconds())))
            }
            // What the attack does after its last blow: the packa's own
            // hide rows, or the machete's sheathe. A spec that names
            // neither never reaches this pose (`Lion::start_fight` keeps
            // `fight_end` at 0), so there is nothing to draw.
            Action::FightEnd => self.world.active_fight.as_ref().and_then(|strike| {
                strike.end_timeline.as_ref().map(|timeline| (timeline, Tempo::Cycle(strike.end_seconds())))
            }),
            // The hit reaction (`A_DOSTAL`): his own nine rows, once.
            // A medium that names its reaction by its own word —
            // ENA.03's `[A_HIT]` on `0016a`, read into the swim
            // family — is asked FIRST: the family's window, the
            // family's clock (the owner's list of 2026-12-14, item 9:
            // *"should be added animation of getting hit"* — the
            // mechanism already answered, this feeds the rows).
            Action::Hit => lion
                .hit_playback()
                .or_else(|| self.world.hit_timeline.as_ref().map(|timeline| (timeline, Tempo::LegacyHold))),
            Action::Air => self
                .world
                .jump_timeline
                .as_ref()
                .or(self.world.walk_timeline.as_ref())
                .map(|timeline| (timeline, Tempo::LegacyHold)),
            // Looking up (Up held on the ground, no climbable near):
            // the authored gesture — it rises, glances, and HOLDS the
            // glance while the key is held (`rows::look_tempo`: one pass at
            // the state-feed clock, then the last frame). A level that draws
            // no look of its own is answered the ground it DOES have — the
            // stand his own family hands him at a seabed, then his stand, and
            // behind it the frame his walk stands on. That is the
            // reach `Action::Air` takes above and `Lion::running_sheet` takes
            // for the picture: one answer, never two. A pose may be played
            // from the level's stand, but it may never ask NOTHING: measured
            // at ENA.03, which writes no `A_LOOK_UP`, no `[A_DRAP]` and no
            // `seq=` sheet for any pose of his, these two empty reaches and
            // the empty one in `running_sheet` are what made a lion standing
            // on that level's seabed invisible.
            Action::LookUp => self
                .world
                .lookup_timeline
                .as_ref()
                .map(|timeline| (timeline, rows::look_tempo(timeline)))
                .or(stand)
                .or_else(|| {
                    self.world
                        .idle_timeline
                        .as_ref()
                        .or(self.world.walk_timeline.as_ref())
                        .map(|timeline| (timeline, rows::look_tempo(timeline)))
                }),
            // Crouching (Down held on the ground, no climbable near):
            // his own `A_LOOKDOWN` rows — squat to row 5 and HOLD it:
            // the record writes `WAIT !K_DOWN` right there, and the
            // way-up rows belong to letting go, which leaves for Idle
            // (`look_timeline`). The physics do not change: the state
            // is `F=0,0 G=0,200`, feet planted, no walk in it. The down key
            // is also how a body sinks in water, so this is the pose a player
            // of ENA.03 is HOLDING when he reaches its seabed — and the stand
            // his own family hands him there (`stand`, above) is what plays
            // while its rows run, before this pose's empty reaches.
            Action::LookDown => self
                .world
                .lookdown_timeline
                .as_ref()
                .map(|timeline| (timeline, rows::look_tempo(timeline)))
                .or(stand)
                .or_else(|| {
                    self.world
                        .idle_timeline
                        .as_ref()
                        .or(self.world.walk_timeline.as_ref())
                        .map(|timeline| (timeline, rows::look_tempo(timeline)))
                }),
            // Hand-over-hand: the authored rows at the state-feed clock,
            // exactly as the record wrote them (A_WSP: 300, eight rows of
            // 200, 300 = 2200 row-ms; A_WSP_LIN: 300 then seven of 200 =
            // 1700; at ÷4 that is 0.55 strike and 0.425 strike a cycle). The clock
            // is never retuned. The climb's PACE is a separate number,
            // measured off these same frames and never under the record's
            // own pace (`offered_climb_pace` → `Lion::set_climb`) — the
            // ladder pose draws 31 px/strike and was called too slow, and what
            // carries the extra distance is travel per cycle, not a
            // faster pose.
            Action::Climb => if lion.climbing_rope() { &self.world.rope_timeline } else { &self.world.ladder_timeline }
                .as_ref()
                .map(|timeline| (timeline, Tempo::StateFeedFrom(0))),
        };
        // Climb poses advance only while the grip actually MOVES:
        // hanging still (or topping out) holds the pose instead of
        // cycling it — the animation runs when the lion climbs.
        let anim_dt = if action == Action::Climb && !lion.climbing_moving() { 0.0 } else { sim_dt };
        let owned = timeline.map(|(tl, tempo)| (tl.clone(), tempo));
        (owned, anim_dt)
    }

    pub(crate) fn set_lion_playback(
        &mut self,
        picture_action: Action,
        timeline: Option<(StateTimeline, Tempo)>,
        anim_dt: f32,
    ) -> usize {
        let Some(lion) = &mut self.world.lion else {
            return 0;
        };
        if let Some((tl, tempo)) = timeline {
            lion.animator().set_timeline(&tl, tempo);
        }
        let frame_index = lion.animator().advance(anim_dt);
        // The log names the PICTURE, every frame, not every 60th: the
        // frame a transition lands on is the interesting one, and
        // 60-frame sampling walked past the sit's first picture and
        // reported the STATE instead (P1 review; read by
        // `a_standing_lion_sits_when_the_levels_own_rows_run_out`).
        {
            log::debug!(
                "frame {}: lion x={:.1} y={:.1} vy={:.0} action={:?} frame={frame_index}",
                self.frame_count,
                lion.centre,
                lion.foot_line,
                lion.speed_down,
                picture_action
            );
        }
        frame_index
    }

    /// The whole picture for this frame, back to front, and the camera
    /// it is seen through. Every pass below asks the same state for
    /// its sprites in the order the original draws them.
    pub(crate) fn build_frame(
        &mut self,
        action: Action,
        frame_index: usize,
        sim_dt: f32,
    ) -> Option<(Camera, Vec<Sprite>, Option<Lens>)> {
        let mut sprites: Vec<Sprite> = Vec::new();
        // A body that was just hit is drawn every OTHER step: the blink
        // is what this engine shows of the countdown that keeps the next
        // blow off it (`Lion::blinking`), and its period is one
        // iteration of the original's own 50 ms engine clock — the clock
        // that countdown is counted on. Without it a hit is invisible
        // except in the interface.
        let blink_off = self.phys_steps % (2 * BLINK_TICKS) >= BLINK_TICKS;
        self.backdrop_sprites(&mut sprites, sim_dt);
        self.placement_sprites(&mut sprites, blink_off, sim_dt);
        self.air_and_ground_sprites(&mut sprites);
        let armor_lens = self.figure(&mut sprites, frame_index, blink_off);
        // THE NEAR PLAN IS THE FOREGROUND PLAN: a plane the level's own
        // `speed=` word puts nearer than the world paints over everything
        // the world holds — its animals, its props and the lion himself
        // (`foreground_sprites`, `is_the_foreground_plane`). The gas, the
        // storm's light and the belt that follow are atmosphere and
        // interface, never behind anything in the level, and they stay so.
        self.foreground_sprites(&mut sprites, sim_dt);
        // THE LEVEL'S GAS LAST among its own art: smoke is what the air in
        // its volcano stage IS, so the figure inside a plume is seen
        // through it, not in front of it (`gas_sprites`). The interface
        // that follows is never behind anything, not even smoke.
        self.gas_sprites(&mut sprites, sim_dt);
        // THE STORM'S LIGHT goes over the level's own art and under the
        // interface: a bolt brightens the sky and everything in it, never the
        // HUD that counts the lion's lives.
        self.the_storms_light(&mut sprites);
        let death_cut = self.interface(&mut sprites, action);
        let Some(camera) = &self.world.camera else {
            return None;
        };
        let view = if death_cut {
            Camera::new(0.0, 0.0, camera.view_width, camera.view_height)
        } else {
            Camera::new(camera.left, camera.top, camera.view_width, camera.view_height)
        };
        Some((view, sprites, armor_lens))
    }

    /// The planes that stand BEHIND the level's actors, and the pictures
    /// the level hung on them.
    pub(crate) fn backdrop_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        self.paint_planes(sprites, Planes::BehindTheActors, sim_dt);
    }

    /// THE NEAR PLAN IS THE FOREGROUND PLANE (**ENGINE LAW**, 2026-12-15,
    /// at his own picture: "that texture should be foreground, currently
    /// other elements overlap it" — the X was on
    /// `assets_cooked/ena-03/layers/plan1a.png`). The level says which of
    /// its planes is the near one in the word it already writes for the
    /// picture: `speed=` is a percent of the camera, and a percent OVER
    /// 100 makes that plan slide past the world faster than the world
    /// does, which is what nearer means in a parallax picture
    /// (`plane_shift`). ENA.03 is the only level this repository carries
    /// that writes one — `speed=59,59;100,100;130,130` for
    /// `plan3,plan2a,plan1a` — and `docs/asset-pipeline.md` keeps the
    /// `tlo=` list's order, so its near plan is also the last plane its
    /// records name. Its art is where the level paints its own seabed: 68%
    /// of the sheet's ink lies in the lion's lane (world y 400..573) and
    /// the front strip runs the whole 6 720 px of the sheet, so the ask is
    /// the plane, not a band of it. It is therefore painted as the
    /// picture's front: after every animal, prop and the lion himself, and
    /// together with the placements the level hung on it (`plany=` — the
    /// wall and its target, the głaz under it, four plants, the chain-hung
    /// metal, the dripping ceiling and what it releases), because a plane's
    /// picture is ONE picture. Boxes, prices and physics are untouched:
    /// this moves paint and nothing else, and it is asked of the record,
    /// so the other three staged bundles paint exactly as they did
    /// (`is_the_foreground_plane` answers false for all nine of their
    /// planes — pinned below). Law and the measured numbers:
    /// docs/rendering-and-camera.md §THE NEAR PLAN IS THE FOREGROUND PLANE.
    pub(crate) fn foreground_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        self.paint_planes(sprites, Planes::InFrontOfTheActors, sim_dt);
    }

    /// One pass over the level's planes, in the order the `tlo=` list
    /// names them: a plane's picture is ONE picture — its sheet, tiled
    /// across the view, and then the placements the level hung on it at
    /// that plane's drift. Which planes a pass paints is the level's own
    /// `speed=` word answering (`is_the_foreground_plane`), never this
    /// engine's taste.
    fn paint_planes(&mut self, sprites: &mut Vec<Sprite>, which: Planes, sim_dt: f32) {
        if !self.app.show_bg || (which == Planes::InFrontOfTheActors && !self.app.show_fg) {
            return;
        }
        let Some(level) = &self.world.level else {
            return;
        };
        for position in planes_of(&level.manifest.layers, which) {
            self.plane_picture(sprites, position);
            self.plane_riders(sprites, position, sim_dt);
        }
    }

    /// A plane's own sheet, tiled across this view (`backdrop_tiles`).
    fn plane_picture(&self, sprites: &mut Vec<Sprite>, position: usize) {
        let (Some(level), Some(camera)) = (&self.world.level, &self.world.camera) else {
            return;
        };
        let Some(layer) = level.manifest.layers.get(position) else {
            return;
        };
        let Some(tex) = level.layers.get(&layer.name) else {
            return;
        };
        let (_, world_height) = world_size(level);
        let (layer_width, layer_height) = (layer.size.width, layer.size.height);
        for [left, top] in backdrop_tiles(layer, camera, world_height) {
            sprites.push(Sprite {
                tex: *tex,
                src: [0, 0, layer_width, layer_height],
                dst: [left, top, layer_width as f32, layer_height as f32],
                mode: SpriteMode::Normal,
            });
        }
    }

    /// The pictures the level hung on this plane. `plany=` says which
    /// plane a placement cell belongs to, and the engine runs each plane's
    /// art and then its objects — so ZARIA.01's background snake and
    /// spider web, which `ANI3.DES` places, draw with the mid plan and
    /// drift at its 85/66 pace, not pinned to the world where they read as
    /// props floating in the air (`plane_shift`).
    fn plane_riders(&mut self, sprites: &mut Vec<Sprite>, position: usize, sim_dt: f32) {
        let (Some(level), Some(camera)) = (&self.world.level, &self.world.camera) else {
            return;
        };
        let Some(layer) = level.manifest.layers.get(position) else {
            return;
        };
        if layer.scroll == [100, 100] {
            // A plane that moves at the world's own pace IS the world:
            // nothing drifts and nothing rides (`plane_shift`,
            // `rides_a_plane`).
            return;
        }
        let shift = plane_shift(layer, camera);
        // Who walks this plane's pictures' rows. The level's own
        // animals hung on a plane have bodies of this engine
        // standing behind them (`level_build::actors`), and their
        // rows are their records' timelines; everything else on a
        // plane is drawn by the generic placed-object animator
        // below. Named once per plane here, because the answer is
        // per placement, not per frame.
        let bodies: HashMap<usize, usize> =
            self.world.creatures.iter().enumerate().map(|(at, animal)| (animal.src_index, at)).collect();
        // THE MARK ON A PICTURE PAINTS AFTER THE PICTURE IT IS ON. A wall set
        // piece's target is drawn ON its wall's own art — measured 2026-12-15,
        // the two sheets carry the same colour at every one of the 3 119 px
        // where their ink overlaps — so the mark must be pushed after the wall
        // it sits on, whichever order the level lists them in: `ena-03-wall`
        // asks for the mark's flash and its walking frames, and with the wall
        // pushed later the accepted picture carried the WALL's colour at all
        // 80 px where the two sheets disagree. Only the mark defers; the order
        // among everything else on the plan stays the level's own.
        let riders = plane_paint_order(&level.manifest.objects, &self.world.hidden_objects, position);
        for index in riders {
            let object = &level.manifest.objects[index];
            // A chain-hung anchor draws the row of its own swing the
            // PHYSICS reached — the one row its metal's box is asked
            // at (`level_build::Anchor`, `combat::answer_the_chain_-
            // hung_anchors`), the same law the volcanoes and the
            // lightning are drawn on.
            if let Some(anchor) = self.world.anchors.iter().find(|anchor| anchor.object == index) {
                if let Some(mut sprite) = anchor_sprite(level, object, anchor) {
                    sprite.dst[0] += shift.0;
                    sprite.dst[1] += shift.1;
                    sprites.push(sprite);
                }
                continue;
            }
            // A DRIPPING CEILING draws the row of its swell the PHYSICS
            // reached, and every drop it has released at the place that
            // fall has reached — one row, one clock, the anchors' law
            // again. The drops draw with their generator, in the plane
            // pass, where the plan they were released from stands them:
            // this is the pass a falling drop is drawn in, and paint
            // order is a picture question only — the price of a drop is
            // asked in the physics, at the same row this draws
            // (`level_build::CeilingDrip`, `combat::answer_the_drip*-
            // ping_ceiling`).
            if let Some(drip) = self.world.drips.iter().find(|drip| drip.object == index) {
                if let Some((state_index, frame, mirrored)) = drip.shown_picture(object, &level.manifest)
                    && let Some(mut sprite) = object_state_sprite(level, object, state_index, frame, mirrored)
                {
                    sprite.dst[0] += shift.0;
                    sprite.dst[1] += shift.1;
                    sprites.push(sprite);
                }
                if let Some(member_index) = drip.member {
                    let member = &level.manifest.objects[member_index];
                    let post = (object.pos.left as f32 + shift.0, object.pos.top as f32 + shift.1);
                    for drop in &drip.released {
                        // A drop whose `A_DEAD` was asked draws nothing:
                        // the row it stands on has no ink in it, as the
                        // level drew it.
                        let Some((state_index, frame, mirrored)) =
                            drip.shown_drop_picture(drop, member, &level.manifest)
                        else {
                            continue;
                        };
                        if let Some(sprite) =
                            picture_at(level, member, state_index, frame, mirrored, (post.0, post.1 + drop.fallen))
                        {
                            sprites.push(sprite);
                        }
                    }
                }
                continue;
            }
            // A family member handed to a generator is not a prop at its
            // authored post either — the record does not place it, it hands
            // it to the generator. CITED: drawing these at (0,0) stacked
            // seven frozen drops at the world corner, and that is the bug
            // the machine above replaces.
            if self.world.drips.iter().any(|drip| drip.member == Some(index)) {
                continue;
            }
            // A placement this engine runs as a MACHINE draws the state its
            // machine reached — the same read `placement_sprites` makes below,
            // not its first frame. CITED, because this is where ENA.03's set
            // piece had lost its animation: the wall and its mark ride that
            // level's near plan (`plany=`), and since 2026-12-15 the near
            // plan's riders paint in this pass; the path below is the generic
            // placed-object animator, which has no animator to ask for a
            // machine-owned placement (`object_animator` refuses one) and fell
            // back to the authored first row. Measured 2026-12-15 at the
            // controls with the wall's chain run to its end — three bolts,
            // `A_RUN → A_DESTROY → A_IDLE` in the log — the picture still
            // carried 2 001/2 017 sampled ink px of the STANDING wall's frame
            // and 9/501 of the rubble's: the collapse was never drawn.
            // NO OTHER STAGED LEVEL IS REACHED HERE: a placement on a plan
            // that moves at the world's own pace does not ride it
            // (`rides_a_plane`), and RAN.01/ZARIA.01/ZARIA.02 put every
            // machine they claim on exactly that plan (their `plan1` at
            // `speed=100,100`), so they are drawn by the pass below, as they
            // have been. The census of 2026-12-15 over all four cooked
            // manifests: the only claimed machines on a drifting plan are
            // these two.
            if let Some(gadget) = self.world.gadgets.iter().find(|gadget| gadget.src_index == index) {
                if gadget.gone() {
                    // A gone mark is out of the level's picture — the wall's
                    // target after its one line (the owner's ruling,
                    // 2026-12-15).
                    continue;
                }
                let (frame, mirrored) = gadget.current_frame(object);
                if let Some(mut sprite) = object_state_sprite(level, object, gadget.state_index(), frame, mirrored) {
                    sprite.dst[0] += shift.0;
                    sprite.dst[1] += shift.1;
                    sprites.push(sprite);
                }
                continue;
            }
            let body = bodies.get(&index).map(|at| &self.world.creatures[*at]);
            let anim = &mut self.world.object_anims[index];
            if let Some(sprite) = plane_object_sprite(level, object, anim, body, sim_dt, shift) {
                sprites.push(sprite);
            }
        }
    }

    /// Every placement of the level, in the original's order
    /// (`draw_order`), each drawn through whatever body of this engine
    /// owns it (`level_build::Owner` answers who).
    // Every placement of the level pushed as a sprite in the original's
    // order, through whichever body owns it: the push order IS the draw
    // order (docs/rendering-and-camera.md, "Draw order is exactly
    // sprite-push order"), so the sequence and the branches that answer
    // for each owner belong in one function.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn placement_sprites(&mut self, sprites: &mut Vec<Sprite>, blink_off: bool, sim_dt: f32) {
        let Some(level) = &self.world.level else {
            return;
        };
        // Backdrop scenery first, interactive props/actors after
        // (see `draw_order`); within each group, manifest order.
        // Actors draw through their live Creature body; everything
        // else at the authored position.
        let order = draw_order(&level.manifest.objects);
        for &object_index in &order {
            if self.world.hidden_objects.contains(&object_index) {
                continue; // a collected authored object (fruit) is gone
            }
            if self.world.volcano_smoke.contains(&object_index) {
                continue; // the level's gas is drawn over the figure (`gas_sprites`)
            }
            let object = &level.manifest.objects[object_index];
            // THE LEVEL'S OWN BALLOON, PARKED: drawn at its mooring line
            // with its ladder NOT let down — the ladder belongs to the
            // states that let it down (`parked_balloon_sprite`). This asks
            // only which placement the level moors its lion's balloon at,
            // never whether he is riding it: the word is about the balloon
            // standing there while he walks to it.
            if self.world.balloon_mount == Some(object_index) {
                if let Some(rows) = object.anims.first()
                    && let Some(sprite) = parked_balloon_sprite(level, object, 0, rows.frame as usize, rows.mirrored)
                {
                    sprites.push(sprite);
                }
                continue;
            }
            // A volcano is drawn at the state ITS OWN RECORDS' CHAIN has
            // reached, which the physics is what runs: the column that is on
            // screen is the column that is standing, and the vent that is on
            // screen is the vent the lion can be held out at.
            if let Some(volcano) =
                self.world.volcanoes.iter().chain(self.world.lava.iter()).find(|asked| asked.object == object_index)
            {
                if let Some(sprite) = volcano_sprite(level, object, volcano) {
                    sprites.push(sprite);
                }
                continue;
            }
            // THE LEVEL'S OWN LIGHTNING is drawn at the row its own chain
            // reached, and a row the level drew with no ink in it draws
            // nothing (`lightning_sprite`).
            if let Some(flash) = self.world.lightning.iter().find(|flash| flash.object == object_index) {
                if let Some(sprite) = lightning_sprite(level, object, flash) {
                    sprites.push(sprite);
                }
                continue;
            }
            // A picture the level authored inside an animal's own record
            // (the rhino's armour, `PICT,panc.seq` under `NOSOROG`) is
            // not a thing standing at the coordinates it names, and it is
            // not a coat worn by the body: it is what that animal leaves
            // at the place it is defeated, and it is drawn there and
            // nowhere else. See `attached_pictures`.
            if object.attached_to.is_some() {
                if let Some(sprite) = left_behind_sprite(level, object, object_index, &self.world.left_behind) {
                    sprites.push(sprite);
                }
                continue;
            }
            if (!self.app.show_bg || !self.app.show_decor) && is_decor(object) {
                continue; // the test view: painted scenery out
            }
            // An object the level puts on one of its parallax planes
            // belongs with that plan and is drawn with it, above —
            // never pinned to the world at its raw coordinates.
            if rides_a_plane(&level.manifest.layers, object).is_some() {
                continue;
            }
            // A waterfall whose head a boulder has taken stops being
            // drawn at all: the column, the flow and the splash of that
            // one authored set go together.
            if self.world.falls.iter().any(|fall| fall.has_member(object_index) && !fall.flowing()) {
                continue;
            }
            // The column of a fall that still falls is one tall strip,
            // and what the level gives it is not frames but how far it
            // runs: its own rows slide down inside the same box and
            // start again at the top, which is water falling. The crest
            // over its head and the splash at its foot play their rows.
            if let Some(fall) = self.world.falls.iter().find(|fall| fall.flowing() && fall.is_column(object_index)) {
                sprites.extend(column_sprites(level, object, fall.column_scroll()));
                continue;
            }
            let anim = &mut self.world.object_anims[object_index];
            // A question-mark box in the middle of a pick is showing its
            // own `A_WAIT`, and that state has no picture of its own:
            // its one row is the pacing hold `0,100`, which on this
            // engine's rules keeps the last one drawn (`NO_ART_FRAME`).
            // So the box stands there holding still for the level's own
            // 350 ms — not wobbling its idle on, and not gone.
            if self.world.surprises.iter().any(|surprise| surprise.src_index == object_index && surprise.popping()) {
                if let Some(sprite) = shown_state_sprite(level, object, anim, 0.0, 0) {
                    sprites.push(sprite);
                }
                continue;
            }
            if let Some(gadget) = self.world.gadgets.iter().find(|gadget| gadget.src_index == object_index) {
                if gadget.gone() {
                    // A gone mark is out of the level's picture — the wall's
                    // target after its one line (the owner's ruling,
                    // 2026-12-15).
                    continue;
                }
                let (frame, mirrored) = gadget.current_frame(object);
                let state = gadget.state_index();
                if let Some(sprite) = object_state_sprite(level, object, state, frame, mirrored) {
                    sprites.push(sprite);
                }
                continue;
            }
            // The lake draws its live state — the running strip and
            // the still pool are different sheets of the same box.
            if let Some(water) = self.world.water.as_mut().filter(|water| water.src_index == object_index) {
                let (frame, mirrored) = water.step_frame(object, sim_dt);
                if let Some(sprite) = object_state_sprite(level, object, water.state_index(), frame, mirrored) {
                    sprites.push(sprite);
                }
                continue;
            }
            // …and the boulders draw at their bodies, rolling.
            if let Some(boulder) = self.world.boulders.iter().find(|boulder| boulder.src_index == object_index) {
                let (frame, mirrored) = boulder.current_frame(object);
                if let Some(sprite) =
                    actor_sprite(level, boulder.sheet(object), frame, mirrored, boulder.centre, boulder.foot_line)
                {
                    sprites.push(sprite);
                }
                continue;
            }
            // …and a placement whose own body has moved it onto one of
            // the states it carries draws through THAT state: a crown
            // he has reached plays its `A_TWIST`, a balloon he has
            // popped plays its `A_DEAD` burst. The rows read here and
            // the rows the body started the animator on must be the
            // same rows: state 0 is the rest loop, and reading a
            // burst's row numbers out of it draws the balloon
            // wobbling where the level drew a burst of smoke.
            // …and a crown the level stood behind its wall draws NOTHING
            // before that wall has come down — not a dimmed copy, not the
            // same picture with a hole in it: the pass does not reach it
            // (`entities::Crown::waits_for_wall`, opened by
            // `entities::open_the_fallen_walls_crowns` the tick the
            // wall's chain ends). His words of 2026-12-15, at the wall:
            // "a crown with a checkpoint should appear… currently the
            // crown is visible at all times".
            if self.world.crowns.iter().any(|crown| crown.src_index == object_index && crown.waits_behind_a_wall()) {
                continue;
            }
            let shown = self
                .world
                .crowns
                .iter()
                .find(|crown| crown.src_index == object_index)
                .map(|crown| crown.showing(object))
                .or_else(|| {
                    self.world
                        .balloons
                        .iter()
                        .find(|balloon| balloon.src_index == object_index)
                        .map(|balloon| balloon.showing(object))
                });
            if let Some(state) = shown {
                if let Some(sprite) = shown_state_sprite(level, object, anim, sim_dt, state) {
                    sprites.push(sprite);
                }
                continue;
            }
            if self.world.object_owners.get(object_index) == Some(&Owner::Actor) {
                // `--no-creatures`: no body, and NO picture in its place
                // either (asked 2026-12-05: "--no-creatures should also
                // disapears models of creatures, currently texture still
                // left in game"). An animal's placement is not a prop with
                // an actor bolted on: the one word that takes the animal
                // out of the run takes its picture with it, so the level
                // reads as a level with nothing moving in it. Falling
                // through to the prop path below drew its first frame at
                // its authored spot — a texture standing in for a body
                // the launch had just said was out.
                if self.world.no_creatures {
                    continue;
                }
                // EVERY body this placement stands for, drawn. A
                // generator's strip runs more birds than the level placed
                // (`level_build::birds_of_a_strip`, cited as replaced), and each copy carries
                // its member's own record and the SAME `src_index` — so one
                // placement can own ten bodies, and `World::step_bodies`
                // asks every one of them. Reading only one of them (a
                // `binary_search` for the index) drew one bird while ten
                // flew: the body the balloon met had no picture at all,
                // which is what the player saw as damage out of nowhere
                // (2026-12-08: "baloon not touching flying bird but demage
                // was counted" — and the same reason the density words of
                // 2026-12-07 and -08 kept reading as too few birds: the
                // stream's extra birds were real bodies and invisible). The
                // list is built placement by placement in manifest order
                // (`level_build::animals`) and the one later append re-sorts
                // it (`lake_answers_what_it_held`), so a placement's bodies
                // are contiguous here and a pair of partition points finds
                // the whole run.
                let bodies =
                    &self.world.creatures[body_slots(&self.world.creatures, object_index, |body| body.src_index)];
                for animal in bodies {
                    if !animal.in_the_picture(self.world.camera.as_ref().map_or(0.0, |camera| camera.left)) {
                        // The level's own bird, before its end stage: no
                        // picture at all, not a hidden body
                        // (`Creature::in_the_picture`, the user, 2026-12-07:
                        // "yellow bird should appears at the end and it is
                        // boss shouldnt appears before").
                        continue;
                    }
                    if blink_off && animal.blinking() {
                        continue; // the animal's own answer to a blow that landed
                    }
                    let (anim_index, frame, mirrored) = animal.current_frame(object);
                    if creatures::is_swimmer(object) {
                        let sheet = &object.anims[anim_index].sheet;
                        let ring =
                            self.world.water_tracks.get(sheet).and_then(|track| track.get(frame)).copied().unwrap_or(0);
                        sprites.extend(swimmer_sprites(
                            level,
                            &SwimmerDraw {
                                ring,
                                sheet_name: sheet,
                                frame_index: frame,
                                mirrored,
                                centre: animal.centre,
                                water_line: animal.foot_line,
                                stretch: self.world.tunables.swimmer_leap_stretch,
                            },
                        ));
                        continue;
                    }
                    if let Some(sprite) = actor_sprite(
                        level,
                        &object.anims[anim_index].sheet,
                        frame,
                        mirrored,
                        animal.centre,
                        animal.foot_line,
                    ) {
                        sprites.push(sprite);
                    }
                }
                if !bodies.is_empty() {
                    continue;
                }
                if creatures::is_a_corridor_sawfish(object) {
                    // THE BUILD CONSUMED THIS PLACEMENT. ENA.03's origin
                    // `PILARYB` templates stand at (0,0); the build keeps
                    // `CORRIDOR_SAWFISH_COUNT` of them for the school and
                    // drops the rest (`level_build::seed_corridor_sawfish`)
                    // — a template that owns no body draws NOTHING, or its
                    // rest picture stands in the map's corner (the owner,
                    // 2026-12-16: a sawfish visible in the left-up corner).
                    continue;
                }
                // An animal this engine never armed (the one case
                // `actors()` leaves out) still draws the picture its
                // record placed — the fallback under the actor path,
                // unchanged.
            }
            push_placed_picture(level, object, anim, sprites, sim_dt);
        }
    }

    /// THE STORM LITS THE WHOLE PICTURE while one of the level's lightnings
    /// stands: the brightness of everything the level drew goes up. That is the
    /// word for it, 2026-12-10 — "should be flash effect on whole screen", and
    /// when asked what a flash effect meant, "brightes of screen should be
    /// increase for lighting appears". The level drew no whole-screen light, so
    /// this is the one white pixel of `assets::LevelAssets::light_px` laid
    /// across the view and kept at the strength the storm carries: full at the
    /// strike, out by the end of the record's own flash
    /// (`level_build::Lightning::the_strikes_length_seconds`). The length is the
    /// striking placement's rows, and the fade is the shape those rows already
    /// have — their ink stands for one row and their next row draws none — so
    /// nothing about the light is invented but the fact that the sky can light
    /// the screen, which is what the word asked for.
    pub(crate) fn the_storms_light(&self, out: &mut Vec<Sprite>) {
        let strength = self.world.storm.how_lit();
        if strength <= 0.0 {
            return;
        }
        let (Some(level), Some(camera)) = (&self.world.level, &self.world.camera) else {
            return;
        };
        out.push(Sprite {
            tex: level.light_px,
            src: [0, 0, 1, 1],
            dst: [camera.left, camera.top, camera.view_width, camera.view_height],
            mode: SpriteMode::Lit(strength),
        });
    }

    /// THE LEVEL'S GAS, OVER THE FIGURE (the user, 2026-12-07, at the
    /// volcano stage: "balloon with lion should fly in back of smog/dym
    /// from volcanno not foreground"). A `dym` placement is the class's own
    /// word for smoke, and the level names that list itself:
    /// `animacje=none,wulkany.des,dymy.des`. This engine already says the
    /// smoke is no kind of body (`level_build::the_volcanoes`: "gas is not
    /// a thing to fly into") — and it is not behind the player either: gas
    /// is what the air there IS, so a balloon that flies into a plume is
    /// seen INSIDE it. Asked after the figure for exactly that reason, and
    /// before the interface, which is never behind anything. Measured over
    /// every staged bundle, only ran-01 holds the element — 102 of its 133
    /// `DNGANI` placements; the class's art elsewhere is `fire`, `miecz`
    /// and numbered members — so no other level's picture moves.
    pub(crate) fn gas_sprites(&mut self, sprites: &mut Vec<Sprite>, sim_dt: f32) {
        if self.world.volcano_smoke.is_empty() {
            return;
        }
        let Some(level) = &self.world.level else {
            return;
        };
        for object_index in self.world.volcano_smoke.clone() {
            let (Some(object), Some(anim)) =
                (level.manifest.objects.get(object_index), self.world.object_anims.get_mut(object_index))
            else {
                continue;
            };
            push_placed_picture(level, object, anim, sprites, sim_dt);
        }
    }

    /// What is in the air, and the ground as solid lines when the
    /// debug view asks for them.
    pub(crate) fn air_and_ground_sprites(&mut self, sprites: &mut Vec<Sprite>) {
        let Some(level) = &self.world.level else {
            return;
        };
        // What is in the air: the fruit the lion let go, flying the
        // record its own class carries, and the smoke it turned into
        // where it stopped. Drawn after the level and its animals so a
        // body that crosses them is never hidden by them.
        for thrown in &self.world.thrown {
            let object = &level.manifest.objects[thrown.src_index()];
            let (anim, frame, mirrored) = thrown.frame_to_draw(object);
            let (centre, foot_line) = thrown.pos();
            if let Some(sprite) = actor_sprite(level, &object.anims[anim].sheet, frame, mirrored, centre, foot_line) {
                sprites.push(sprite);
            }
        }
        // …and the bolts of a level whose lion throws what no record
        // places: drawn from the unclaimed kit the load named
        // (`harpoon::find_bullet_art`), the frame the direction says.
        // `bolt_sprite`, not `actor_sprite`: a bolt owns no foot line, so
        // its picture hangs with its own middle on the line it flies — the
        // same middle its box is asked with (`harpoon::Bolt::reach`).
        for bolt in &self.world.bolts {
            let Some(kit) = self.world.bolt_kit.as_deref() else { continue };
            let (centre, line, axis) = bolt.pose();
            if let Some(sprite) = bolt_sprite(level, kit, crate::harpoon::bullet_picture(axis), (centre, line)) {
                sprites.push(sprite);
            }
        }

        // The ground as SOLID lines: on with `G`, and always on when the
        // backdrops are off (`--no-bg`, `B`) — without the painted level
        // the ground line is the level, and the test view needs it.
        if (self.app.show_ground || !self.app.show_bg)
            && let Some(dtex) = self.app.debug_tex
        {
            sprites.extend(ground_line_sprites(&self.world.ground_lines, dtex));
        }
        if self.app.show_hitboxes
            && let Some(dtex) = self.app.debug_tex
        {
            let lion_box = self
                .world
                .lion
                .as_ref()
                .and_then(|lion| crate::lion_body(level, lion, self.world.inventory.selected()));
            sprites.extend(hitbox_overlay_sprites(level, lion_box, &self.world.creatures, dtex));
        }
    }

    /// The figure himself — or the armor's lens, when the mask is worn.
    /// Split from the interface because the level's GAS is drawn between
    /// them: a plume of the level's own smoke is in front of the figure it
    /// covers (`gas_sprites`, the user, 2026-12-07), while the interface is
    /// never behind anything.
    pub(crate) fn figure(&mut self, sprites: &mut Vec<Sprite>, frame_index: usize, blink_off: bool) -> Option<Lens> {
        let (Some(level), Some(lion)) = (&self.world.level, &mut self.world.lion) else {
            return None;
        };
        // THE MOUNT HE RIDES STANDS AT HIS FEET: the placement went
        // out of the world at the meet (`take_mount_boarded`), and
        // the ride draws its picture from the mount's own machine —
        // the live state and frame of the `A_RUN` rows kept running
        // by `gadgets::keep_the_mount_running` — hung from his body
        // the way an animal's art hangs from an animal
        // (`actor_sprite`, the ink-not-canvas law). Drawn FIRST: he
        // rides the animal, so the animal's picture stands under his
        // and his ink reads over it. The blink belongs to HIS body,
        // not to the mount — the i-frame flickers the lion, and the
        // ride he is on stays in the picture.
        if let Some(src) = lion.mounted_on()
            // The seated pair is ONE picture: when the level states its
            // end in that art (the meet seated him, 2026-12-13) his own
            // rows' cells carry the animal, and no separate mount may
            // stand at his feet under it.
            && !lion.ride_draws_his_own_pair()
            && let Some(gadget) = self.world.gadgets.iter().find(|gadget| gadget.src_index == src)
            && let Some(object) = level.manifest.objects.get(src)
        {
            let (frame, mirrored) = gadget.current_frame(object);
            let sheet = object.anims[gadget.state_index()].sheet.as_str();
            if let Some(sprite) = actor_sprite(level, sheet, frame, mirrored, lion.centre, lion.foot_line) {
                sprites.push(sprite);
            }
        }
        // The figure himself — unless the armor is worn. Then he is not
        // drawn at all: his silhouette becomes a lens, and the world
        // behind him shows through it, pulled along the shape's edge.
        // The mark of the armor IS the bending (the user asked it so,
        // 2026-11-30); the ring of the level's own sparkles this engine
        // borrowed as a mark before that goes, and the mask needs no
        // visible body: the frame's alpha is the shape, outline mode or
        // not.
        let mut armor_lens = None;
        if !(blink_off && lion.blinking())
            && let Some(sprite) =
                lion_sprite(level, lion, frame_index, self.world.inventory.selected(), self.world.powers.lion_mode())
        {
            if self.world.powers.active(Effect::Invincibility) {
                armor_lens = Some(Lens { mask: sprite, strength: ARMOR_BEND_PX, band: ARMOR_BAND_PX });
            } else {
                sprites.push(sprite);
            }
        }
        armor_lens
    }

    /// The authored interface, then the picture of a spent life, which
    /// replaces everything above it.
    pub(crate) fn interface(&mut self, sprites: &mut Vec<Sprite>, action: Action) -> bool {
        let (Some(level), Some(lion), Some(camera)) = (&self.world.level, &mut self.world.lion, &self.world.camera)
        else {
            return false;
        };
        // HUD: the authored interface — energy head + lives digits
        // bottom-left, the item slot bottom-right — every pixel and
        // position from this level's `belka.des` belt (see
        // `present::hud_sprites`).
        if self.app.show_hud && action != Action::Death {
            // The meter reads whichever health the run is spending: the
            // balloon shell while a ride carries him, his own energy on
            // foot (`Lion::health_at_stake`).
            let (energy, full) = lion.health_at_stake();
            let read = HudReading {
                energy,
                full,
                lives: self.world.lives,
                crown_parts: self.world.crown_parts,
                crown_won_at: self.world.crown_won_at,
                phys_steps: self.phys_steps,
            };
            sprites.extend(hud_sprites(&self.world.inventory, level, camera, &read, self.app.launch.hud_scale));
        }

        // THE PICTURE OF A SPENT LIFE — as the original game shows it
        // (the user, 2026-11-30): not inside the world at all. The
        // screen goes black and the deflation plays at the CENTRE of
        // it, at the fraction of the picture its frames held on the
        // original's screen (see `present::death_screen_sprites`). The world
        // and its clock run on behind the black — the deflation is
        // physics ticks like any other state, and animals, water and
        // script keep their seconds — only the picture is the death's.
        let death_cut = action == Action::Death;
        if death_cut {
            // The cut's own rows and the row it is on, and the seconds
            // it has been running: his picture is framed by the
            // ANIMATION's clock — those rows at the pace they are played
            // at — and never by the length the tune gave the cut, which
            // says nothing about how fast a blown lion travels.
            let (rows, row, elapsed, state_sheet) =
                self.world.death_timeline.as_ref().map_or((&[] as &[(usize, u32)], 0, 0.0, ""), |timeline| {
                    (
                        &timeline.timeline[..],
                        lion.animator().row().min(timeline.timeline.len().saturating_sub(1)),
                        lion.deflation_seconds() - deflation_way_in_seconds(&timeline.timeline[..]),
                        timeline.sheet.as_str(),
                    )
                });
            *sprites = death_screen_sprites(
                level,
                &DeathScreen {
                    black: self.app.black_tex,
                    state_sheet,
                    rows,
                    row,
                    elapsed,
                    view_width: camera.view_width,
                    view_height: camera.view_height,
                    tunables: &self.world.tunables,
                },
            );
        }
        death_cut
    }
}

// The picture half of a played frame and the run's end: present the
// assembled picture, and if the run has ended, let the end take the
// window. They sit here with the frame assembly they present — the
// frame loop still calls them from the root (2026-12-16, with the
// root's size payment, docs/JOURNAL.md). The state mirror
// (`sync_run_state`) and the chain edges stay with the loop.
impl Game {
    /// Hand the picture to the window. `false` = no surface to draw on,
    /// and the frame is over: no count, no end check.
    pub(super) fn present(&mut self, camera: &Camera, sprites: &[Sprite], armor_lens: &Option<Lens>) -> bool {
        // --- present
        let (Some(renderer), Some(surface), Some(window)) =
            (&mut self.app.renderer, &self.app.surface, self.app.window.as_ref())
        else {
            return false;
        };
        let size = window.inner_size();
        match renderer.begin_frame(surface) {
            Ok(frame) => {
                let (rect, _) = frame_for(
                    whole_level(&self.app.args, self.world.level.as_ref()),
                    self.app.zoom,
                    size.width,
                    size.height,
                );
                match &armor_lens {
                    Some(lens) => renderer.draw_to_window_with_lens(&frame, &rect, camera, sprites, lens),
                    None => renderer.draw_to_window(&frame, &rect, camera, sprites),
                }
                renderer.end_frame(frame);
            }
            Err(FrameUnavailable::Outdated | FrameUnavailable::Lost) => {
                let Some(surface) = &mut self.app.surface else { return false };
                renderer.configure(surface, size.width, size.height);
            }
            Err(FrameUnavailable::Skipped) => {}
        }
        true
    }

    /// What a finished run does with its last picture: the `--shot`
    /// capture it asked for, and the level's own ending.
    pub(super) fn check_run_end(&mut self, camera: &Camera, sprites: &[Sprite], armor_lens: &Option<Lens>) {
        // Last frame of a `--frames`/`--script` run with --shot:
        // save what the simulation ended looking like (visible check
        // of time-relative states, e.g. a mid-throw frame). A run that
        // asked for a window of another shape (`--window`, or the config
        // file's `window` section) saves the
        // WHOLE window instead: on such a surface the margin beside the
        // picture is part of what the player sees, and it is the thing
        // that check is about.
        if self.done()
            && let (Some(path), Some(renderer)) = (self.app.args.shot.clone(), &mut self.app.renderer)
        {
            let whole_window = self.app.launch.window.is_some();
            let (shot_width, shot_height) = if whole_window {
                let Some(window) = self.app.window.as_ref() else { return };
                let size = window.inner_size();
                (size.width.max(1), size.height.max(1))
            } else {
                (camera.view_width.max(1.0) as u32, camera.view_height.max(1.0) as u32)
            };
            let target = renderer.create_render_target("end-shot", shot_width, shot_height);
            if whole_window {
                let (rect, _) = frame_for(
                    whole_level(&self.app.args, self.world.level.as_ref()),
                    self.app.zoom,
                    shot_width,
                    shot_height,
                );
                match &armor_lens {
                    Some(lens) => renderer.draw_window_into_with_lens(&target, &rect, camera, sprites, lens),
                    None => renderer.draw_window_into(&target, &rect, camera, sprites),
                }
            } else {
                match &armor_lens {
                    Some(lens) => renderer.draw_with_lens(&target, camera, sprites, lens),
                    None => renderer.draw(&target, camera, sprites),
                }
            }
            match renderer.read_rgba(&target) {
                Ok(rgba) => {
                    let _ = image::save_buffer(&path, &rgba, shot_width, shot_height, image::ColorType::Rgba8);
                    log::info!("wrote {}/{}", path.display(), shot_width);
                }
                Err(cause) => log::warn!("end-shot failed: {cause}"),
            }
        }

        self.walk_level_end();
    }
}
