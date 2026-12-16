//! Follow camera per the `camera-systems` skill: box deadzone on x,
//! lead in the direction of travel, exponential smoothing
//! (`1 - exp(-rate*dt)`, frame-rate independent), and clamping the *view*
//! to the world rectangle (centering any axis smaller than the view).
//!
//! THE FRAMING LAW: the camera is measured in SHARES OF THE PICTURE, not
//! in world px. The picture's size in world px is the zoom's
//! (`view::view_size`) and the zoom is a live control (`+`/`-`), so a
//! camera written in world px frames the same run differently the moment
//! the player touches it, and the framing the eye asked for drifts. A
//! share is what was judged and what must not drift. Every share below is
//! written as the share of the starting view (640×360 world px at the 2×
//! opening zoom) it was tuned on, so the px number at that zoom is
//! readable in the source.
//!
//! And a share asks for a ROOM, which is also a MOVEMENT: a lead is
//! claimed every time the followed body starts, stops or turns. So the
//! framing law has a speed half — `LEAD_FOLLOW_RATE` is how fast a lead
//! is claimed, and the view is never asked to cross more than half the
//! picture in one second. Room without that bound is a swipe.
use crate::tunables::Tunables;

/// The box inside which the target may move WITHOUT moving the view, as a
/// share of the picture's width (its half-width on either side of the
/// point the camera follows).
pub const DEAD_ZONE_VIEW: f32 = 100.0 / 640.0;
/// How far the view leans AHEAD of the point it follows, as a share of
/// the picture's width — the room the target is running INTO.
///
/// The number is the user's eye at the running picture, twice over
/// (2026-11-30). First: "camera seems not enought move in direction of
/// moving what resulting bit too much space in the back and not enough in
/// the direction of travel" — the lead was a tenth of the picture while
/// the deadzone put the target the full zone on the OTHER side of the
/// focus, so at his top speed he stood 57 % from the leading edge and the
/// room BEHIND him was the wider half, which is exactly what was wrong.
/// A quarter of the picture puts him at 43 %, running into the wider half
/// (57 % of the picture ahead of him).
///
/// Then, at three times that lead: "now camera movement seem be to
/// agresive". A lead is not only a framing, it is a MOVEMENT — asked
/// every time he starts, stops or turns — so the same number is also a
/// sweep, and the calm belongs to `LEAD_FOLLOW_RATE`, how fast that
/// quarter is asked for. The two together are bounded by
/// `the_answer_to_a_turn_is_a_settle_not_a_swoop`.
pub const LEAD_VIEW: f32 = 0.25;
pub const SMOOTH_RATE: f32 = 8.0;
/// How far the view shifts when the target LOOKS somewhere (vertical), as
/// a share of the picture's HEIGHT — the look gesture asks what is up
/// there / down there, so the answer has to be on screen. The same
/// smoothing carries it, and the view clamp below keeps the shift from
/// ever showing past the world — looking down at the floor of a level
/// moves nothing, because the view already sits on its bottom edge.
pub const LOOK_VIEW: f32 = 70.0 / 360.0;
/// The speed the full lead is asked at. ENGINE LAW: the lead is not a
/// switch on the sign of the velocity, it is proportional to a FOLLOWED
/// speed — at the hero's own top speed (`lion::RUN_SPEED`) the view
/// leans the whole `LEAD_VIEW`, at half that speed it leans half as far,
/// and a shove or a step leans it a little. A raw sign does neither:
/// a blow that carries him writes its `FC` rows on some rows of the
/// swing and not on the next, so the velocity pulses forward–still–
/// forward several times a second, and a lead that flips between 0 and
/// its full value with it is the view shaking on the beat of the swing.
pub const LEAD_FULL_V: f32 = 100.0;
/// How fast that followed speed tracks the real one, per second. Slower
/// than the view itself on purpose: the pulse of one swing is smoothed
/// away, and a lead that is asked for FASTER than this is not a framing,
/// it is a swipe — at 3.0/s the widened room swept the view across a
/// whole picture in one second, which the user called aggressive
/// (2026-11-30). At 1.2/s the same room is answered at 0.41 of the
/// picture per second: in place 2.2 s into a run, 0.8 s after a turn.
pub const LEAD_FOLLOW_RATE: f32 = 1.2;
/// How far inside the picture a ride the LEVEL drives is carried to —
/// the share of the view's width the view's left edge will not leave him
/// behind (120 px of the 640-wide view it was framed on).
///
/// THE LAW: while the level drives a ride, the view advances at the
/// ride's OWN pace — the pace the ride's record caps its drive at — and
/// the ride's own motion neither speeds it nor stalls it (the user,
/// 2026-12-07, at RAN.01: "camera should move forward in own pace and
/// meantime should be possible move baloon independly, and ballon moving
/// shouldnt have influence on camera moving"). A view that keeps its
/// pace will overtake a ride that does not match it; what that means is
/// the same user's next words: "when the camera catches up to the
/// character from the left, it should stop; at the same time, it
/// shouldn't be possible to stop the camera simply by placing a balloon
/// at the left edge of the screen — the character should then be
/// pushed". So the view's left edge is a boundary the ride is held at:
/// it carries him along instead of running past him, and it stops for
/// him ONLY where the level itself is holding him — a face of its own
/// ground, which is not carried anywhere (that is the same ride's word
/// the accepted anchor keeps: "ride stops couse blocks on tree and that
/// is ok"). The margin is a share, like every other framing number here,
/// so the carry is the same at any zoom.
pub const RIDE_CARRY_VIEW: f32 = 120.0 / 640.0;

/// Where a ride the level holds stands in the picture, when the ride is
/// the engine's MOUNT — the seated pair on the level's own swimmer. THE
/// OWNER'S WORD OF 2026-12-16, docs/JOURNAL.md: the view is to stand
/// centred on the seahorse once its run begins, and to come to that
/// centre fluently, during the mounting rows themselves — not to jump
/// there. The frame loop asks this through the drive the ride reports
/// (`lion::ride::Lion::ride_drive` → [`FollowCam::set_levels_drive`]),
/// and the exponential smoothing every other camera move already runs
/// with is what makes the coming fluent: nothing is snapped, the view
/// converges.
///
/// CITED, NOT DROPPED: the share above (120/640) is the balloon ride's
/// law and stands untouched — it is the ride the LEVEL drives and the
/// player steers, and it is what the accepted anchors of that stage
/// keep. What the owner's word changes is only where a ride the engine
/// holds sits: the centre of the picture, which is where every view
/// that is not driving an auto-scroll already stands its target. That
/// centre is come to from the west only, exactly as the carry line above
/// is — a held view comes to its ride and never retreats for one — which
/// is what a mount met from the west asks: the lead already stands him
/// left of the middle, so the line he is framed at lies east of the view.
/// A named property (tunables, mount_ride_carry_view); the number
/// here is the code's own default.
pub const MOUNT_RIDE_CARRY_VIEW: f32 = 0.5;

/// How far inside the picture a ride the LEVEL drives may be STEERED
/// back to — the share of the view's width the view's left edge will not
/// let him pass (30 px of the 640-wide view it was framed on).
///
/// THE LAW, and the line the carry is measured against: the boundary
/// above exists so the picture is never stopped by a balloon parking at
/// its left edge, and it was read as a *place to keep him at* — which it
/// still is when the level is the one holding the ride. It is not a place
/// to PIN him at. The ride's own keys are the player's, forward and back
/// both (the user, 2026-12-07 and again 2026-12-08: "control should give
/// possibility move forward and back (still with auto move camera)") — so
/// what the engine keeps is the picture's pace and the frame itself, not
/// his x. Pressing back takes him to this line inside the frame and holds
/// him no further; the view keeps running at the level's pace, exactly as
/// the same word asks. The margin is a share, like every other framing
/// number here — 30 px of the 640-wide picture the records' canvas is
/// measured against — and it is chosen by measurement, not by a body's
/// size: held at `ride_carry_line` (120/640) a back key gained 0 px in a
/// held-back second, at this line the same key gains 90 px
/// (`follow::tests::a_ride_the_level_drives_keeps_the_room_its_back_key_is_worth`).
/// Near the edge is the point of it: the ride stays inside the frame, and
/// the 30 px past this line are the player's own.
pub const RIDE_BACK_EDGE_VIEW: f32 = 30.0 / 640.0;

pub struct FollowCam {
    pub left: f32,
    pub top: f32,
    pub view_width: f32,
    pub view_height: f32,
    focus: f32,
    lead_speed: f32,
    /// The level's own drive, while it has one: `(the pace its ride
    /// record caps the drive at, where a ride the level HOLDS stands in
    /// the picture — a share of the view's width, or `None` when the
    /// level only drives the pace and the ride's own x is the player's).
    /// Said every frame by [`Self::set_levels_drive`]; `None` is a view
    /// that follows its target and nothing else.
    levels_drive: Option<(f32, Option<f32>)>,
    /// Whether this view may give ground back — said every frame by
    /// [`Self::keep_his_ground`] and false everywhere it is not named.
    holds_his_ground: bool,
    /// The camera's feel as the run resolved it (`elapsed`); the
    /// module's constants are the defaults it was built with.
    tunables: Tunables,
}

impl FollowCam {
    /// Hard-cut onto the target (level start, teleports — no whip).
    pub fn new(
        target_centre: f32,
        target_line: f32,
        view_width: f32,
        view_height: f32,
        world_width: f32,
        world_height: f32,
        tunables: Tunables,
    ) -> Self {
        let mut cam = Self {
            left: 0.0,
            top: 0.0,
            view_width,
            view_height,
            focus: target_centre,
            lead_speed: 0.0,
            levels_drive: None,
            holds_his_ground: false,
            tunables,
        };
        cam.snap(target_centre, target_line, world_width, world_height);
        cam
    }

    /// Follow one step. `dt` in seconds, `speed_across` the target's velocity,
    /// `look` the vertical look intent: +1 looking up, -1 looking
    /// down, 0 not looking. The view shifts that way by
    /// `LOOK_VIEW` — and the clamp below is what keeps a look at
    /// the bottom of a level from sliding the view under it.
    pub fn update(
        &mut self,
        dt: f32,
        (target_centre, target_line): (f32, f32),
        speed_across: f32,
        look: i32,
        (world_width, world_height): (f32, f32),
    ) {
        // Deadzone: move the focus only by the overflow beyond the box —
        // a box that is a share of the picture, so a walk costs the same
        // view at every zoom (`DEAD_ZONE_VIEW`).
        let zone = self.view_width * self.tunables.dead_zone_view;
        let off_target = target_centre - self.focus;
        self.focus += (off_target.abs() - zone).max(0.0) * off_target.signum();

        // The lead is asked of a FOLLOWED speed, never of this tick's
        // sign — see `LEAD_FULL_V`: a carrying swing's rows pulse the
        // body forward and still several times a second, and a lead that
        // follows that pulse is the view shaking on the swing. It is a
        // share of the PICTURE, which is what the eye judges and what the
        // zoom must not change (`LEAD_VIEW`).
        let beta = 1.0 - (-self.tunables.lead_follow_rate * dt).exp();
        self.lead_speed += (speed_across - self.lead_speed) * beta;
        let lead =
            (self.lead_speed / self.tunables.lead_full_v).clamp(-1.0, 1.0) * self.view_width * self.tunables.lead_view;
        let want_centre = self.focus + lead;
        let want_left = want_centre - self.view_width * 0.5;
        // The vertical aim is the target's usual line — feet slightly
        // below center — HELD inside the world first, then shifted by
        // the look. Asked the other way round (base minus look, then
        // clamp), a look up at the floor of a shallow world would be
        // swallowed whole by that clamp and move nothing; asked this
        // way the shift survives wherever the world has room for it,
        // and the last clamp is still the map.
        let mut want_top = target_line - self.view_height * 0.6;
        clamp_axis(&mut want_top, self.view_height, world_height);
        want_top -= (look.signum() as f32) * self.view_height * self.tunables.look_view;

        // Exponential smoothing — identical convergence at any frame rate.
        let alpha = 1.0 - (-self.tunables.smooth_rate * dt).exp();
        let frame_start = self.left;
        if let Some((pace, held_at_view)) = self.levels_drive {
            // THE LEVEL OWNS THE HORIZONTAL PACE while it drives a ride
            // (`set_levels_drive`, [`RIDE_CARRY_VIEW`]). The followed path
            // above is not used for that axis at all: its lead is an
            // answer to the followed body's SPEED, and on a ride the level
            // drives that answer feeds itself — the view creeps, the caller
            // carries the ride, the carried ride paces the lead, and the
            // picture's pace comes out of the balloon instead of out of
            // the record. The level's `pace` is the only pace here. Two
            // cases, one each of the user's two sentences:
            if let Some(share_of_the_view) = held_at_view {
                // "when the camera catches up to the character from the
                // left, it should stop": the view comes to him and goes no
                // further — and never retreats for him. WHERE it stands him
                // is the drive's own asking: the balloon's carry at
                // [`RIDE_CARRY_VIEW`], the engine's mount ride at the
                // middle of its picture ([`MOUNT_RIDE_CARRY_VIEW`], the
                // owner's word of 2026-12-16, cited there).
                let boundary = target_centre - self.view_width * share_of_the_view;
                self.left = frame_start + (boundary - frame_start).max(0.0) * alpha;
            } else {
                // "the camera should move forward in own pace … ballon
                // moving shouldnt have influence on camera moving": the
                // frame advances at the pace, whatever the ride does. A
                // ride that has genuinely gained on that pace is followed
                // the way any target is — only once it leaves the
                // deadzone the engine keeps for every camera — and never
                // pulled back for a ride that falls behind: the caller
                // holds him at [`Self::ride_carry_line`] instead.
                let zone = self.view_width * self.tunables.dead_zone_view;
                let gained = (target_centre - (self.left + self.view_width * 0.5 + zone)).max(0.0);
                self.left = frame_start + pace.max(0.0) * dt + gained * alpha;
            }
        } else {
            let wanted = self.left + (want_left - self.left) * alpha;
            // A VIEW THAT IS TOLD TO HOLD ITS GROUND gives none back: the
            // left edge never moves west, whatever its target does. The
            // ride the player runs himself is the case that asks it —
            // the level's drive is off there, this branch is the only one
            // that runs, and the picture would otherwise slide back over
            // ground the ride has already crossed (the user, 2026-12-08,
            // of that same segment: "camera that following character
            // shouldnt allow move camera back"). Named, not general: a
            // view that is not told keeps following both ways, which is
            // what every level's foot work and every cut-scene camera do,
            // and what `standing_still_keeps_him_centred` asks.
            self.left = if self.holds_his_ground { wanted.max(frame_start) } else { wanted };
        }
        self.top += (want_top - self.top) * alpha;
        self.clamp_view(world_width, world_height);
    }

    /// THE LEVEL OWNS THE PICTURE'S PACE while it drives a ride: say it
    /// every frame with `(the pace the ride's own record caps its drive
    /// at, where the ride stands in the picture when the level is HOLDING
    /// it — a share of the view's width, or `None` when the level only
    /// drives the pace)`, and say `None` the moment the ride is not the
    /// level's drive. `update` then keeps that pace (see
    /// [`RIDE_CARRY_VIEW`] and [`MOUNT_RIDE_CARRY_VIEW`]), and
    /// [`Self::ride_carry_line`] answers where its left edge stands ready
    /// to carry the ride.
    pub fn set_levels_drive(&mut self, drive: Option<(f32, Option<f32>)>) {
        self.levels_drive = drive;
    }

    /// SAY EVERY FRAME whether this view may give ground back. `true` is a
    /// view that follows its target but keeps its left edge: it may stand
    /// still and it may run east, and it never runs west (see the branch
    /// in [`Self::update`] and the word that asked it). `false` — said by
    /// every caller that has not named the law — is a view that follows
    /// both ways.
    pub fn keep_his_ground(&mut self, holds: bool) {
        self.holds_his_ground = holds;
    }

    /// The line a ride the level drives is held at — the view's left
    /// edge plus its carry margin. The caller keeps the ride there
    /// instead of letting the view run past it; asked only while
    /// `set_levels_drive` says a drive is running and the level is not
    /// holding the ride, because a drive answered with no forward speed
    /// is a drive against a face of the level's own ground and the view
    /// stops at that, it does not push the ride through the rock.
    pub fn ride_carry_line(&self) -> f32 {
        self.left + self.view_width * self.tunables.ride_carry_view
    }

    /// The line a ride the level drives may be STEERED back to and no
    /// further — the view's left edge plus its back margin (see
    /// [`RIDE_BACK_EDGE_VIEW`], and [`Self::ride_carry_line`] for the
    /// line it is carried at when the LEVEL is the one holding it). The
    /// frame loop asks it through [`Self::his_pictures_west_face`], which
    /// says for whom this line answers at all.
    pub fn ride_back_line(&self) -> f32 {
        self.left + self.view_width * self.tunables.ride_back_edge_view
    }

    /// THE PICTURE'S LEFT EDGE IS A FACE OF THE MAP WHEN THE VIEW NEVER
    /// GIVES GROUND BACK (the user, 2026-12-10: "when autoscroll is off
    /// shouldnt be possible go out of map on left edge"). Measured at the
    /// shipped level the same day, on its own sky route: inside the volcano
    /// band the view is told to hold its ground (`keep_his_ground`) and the
    /// ride is the player's four keys, so nothing anywhere held him — a held
    /// back key carried the balloon from x=13 472 to x=11 089, 2 352 px WEST
    /// of the picture's left edge, standing on ground nobody could see. A
    /// view that may not run west has no west face for its target except the
    /// world's own edge, which in that sky is eleven thousand px away; the
    /// picture's edge is the only west face the player can SEE, and a limit
    /// two thousand px behind it is not a limit, it is a lost balloon.
    ///
    /// So the line this engine already holds a ride the LEVEL drives at —
    /// `ride_back_line`, the edge plus the 30/640 of the picture the player
    /// owns, measured for that case and unchanged here — is asked of the same
    /// view WHOEVER holds the body's keys: one line, both hands. It answers
    /// for the two views that never give ground back and for no other: a view
    /// that follows both ways (every level's ordinary foot work, and every
    /// level that throws no lava) comes with him and the map's own edge stays
    /// the face, exactly as it always was.
    ///
    /// CITED, NOT DROPPED: the driven case keeps its exact answer — the face
    /// is asked while the level drives and is NOT holding the ride, and a
    /// drive the level holds still stops at a face of its own ground instead
    /// of pushing a ride through rock. And this line only ever TIGHTENS the
    /// faces the level's own ground asks: a body is at the line it meets
    /// first, as `lion::step_move` holds it at a standing wall's face and
    /// `lion::held_to_his_arena` at an arena's two ends while its bird's
    /// stage runs; the caller keeps it off anything inside a body's half, so
    /// the world's own edge stays the harder face.
    pub fn his_pictures_west_face(&self) -> Option<f32> {
        let driven_and_not_held = self.levels_drive.is_some_and(|(_, held_at_view)| held_at_view.is_none());
        (driven_and_not_held || self.holds_his_ground).then(|| self.ride_back_line())
    }

    /// Hard-cut onto the target (level start, teleports — no whip). One more
    /// caller asks it since 2026-12-11: the place the LIFE law sent him, and
    /// the law of why a view that holds its ground must still stand there is
    /// written at that call (`lib`'s camera block, at `Lion::view_is_owed`).
    #[allow(clippy::unused_self)]
    pub(crate) fn snap(&mut self, tx: f32, ty: f32, world_width: f32, world_height: f32) {
        self.focus = tx;
        self.lead_speed = 0.0;
        self.left = tx - self.view_width * 0.5;
        self.top = ty - self.view_height * 0.6;
        self.clamp_view(world_width, world_height);
    }

    fn clamp_view(&mut self, world_width: f32, world_height: f32) {
        clamp_axis(&mut self.left, self.view_width, world_width);
        clamp_axis(&mut self.top, self.view_height, world_height);
    }

    pub fn set_view_size(&mut self, view_width: f32, view_height: f32, world_width: f32, world_height: f32) {
        self.view_width = view_width;
        self.view_height = view_height;
        self.clamp_view(world_width, world_height);
    }
}

fn clamp_axis(edge: &mut f32, view: f32, world: f32) {
    if world <= view {
        *edge = (world - view) * 0.5;
    } else {
        *edge = edge.clamp(0.0, world - view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follow a target moving at 300 px/s for 2 s at two frame rates and
    /// compare the trailing distance (the skill's verification step).
    fn lag_for(dt: f32) -> f32 {
        let mut cam = FollowCam::new(0.0, 0.0, 640.0, 360.0, 5000.0, 2000.0, Tunables::default());
        let mut centre = 0.0;
        let mut elapsed = 0.0;
        while elapsed < 2.0 {
            centre += 300.0 * dt;
            cam.update(dt, (centre, 0.0), 300.0, 0, (5000.0, 2000.0));
            elapsed += dt;
        }
        let screen_centre = centre - cam.left; // where the target sits on screen
        (screen_centre - 640.0 * (0.5 + LEAD_VIEW)).abs() // distance from the lead point
    }

    #[test]
    fn follow_lag_is_frame_rate_independent() {
        let slow = lag_for(1.0 / 30.0);
        let fast = lag_for(1.0 / 144.0);
        assert!((slow - fast).abs() < 8.0, "lag must not depend on fps: {slow} vs {fast}");
        // And the deadzone means small target moves don't move the camera.
    }

    /// Where the target stands on screen, as a share of the picture,
    /// after running that way at full speed until the view settles.
    fn screen_share_at(view_width: f32, vel: f32) -> f32 {
        let view_height = view_width * 0.5625;
        let mut cam = FollowCam::new(3000.0, 300.0, view_width, view_height, 20000.0, 4000.0, Tunables::default());
        let (mut lion_centre, mut elapsed) = (3000.0, 0.0f32);
        while elapsed < 4.0 {
            lion_centre += vel * (1.0 / 60.0);
            cam.update(1.0 / 60.0, (lion_centre, 300.0), vel, 0, (20000.0, 4000.0));
            elapsed += 1.0 / 60.0;
        }
        (lion_centre - cam.left) / view_width
    }

    #[test]
    fn running_leaves_the_room_ahead_not_behind() {
        // The user's eye on the running picture (2026-11-30): "camera
        // seems not enought move in direction of moving what resulting
        // bit too much space in the back and not enough in the direction
        // of travel". At his top speed he stands on the TRAILING side of
        // the picture and the room he runs INTO is the wider half — by a
        // tenth of the picture, which is what was asked, no more.
        for vel in [100.0, 160.0] {
            let right = screen_share_at(640.0, vel);
            let left = screen_share_at(640.0, -vel);
            assert!(1.0 - right - right > 0.10 && left - (1.0 - left) > 0.10, "at {vel} px/s: {right} / {left}");
            assert!(right > 0.25, "the lead is never the whole picture: {right}");
        }
    }

    #[test]
    fn the_room_ahead_survives_every_zoom() {
        // The lead and the deadzone are shares, so the composition is
        // asked of the picture and not of the world: at every zoom the
        // room ahead stays the wider half. What does NOT scale is the
        // smoothing's own lag — a few world px of it, because it is a
        // lag in TIME — and at a tight zoom those px are a bigger share,
        // which is why this asserts the asymmetry and not an exact
        // position. The lag can thin the room ahead, never reverse it.
        for view_width in [320.0, 640.0, 1280.0] {
            let right = screen_share_at(view_width, 100.0);
            assert!(1.0 - right - right > 0.05, "at a {view_width}-wide view he stands at {right:.3}");
        }
    }

    /// One move: `dir` at `vel` for `secs`, from wherever `cam` stands.
    /// Returns the biggest one-frame step of the view in px, and the
    /// seconds from the start of the move until he is framed the way that
    /// direction is framed (within 2 % of its settled share).
    fn run_move(
        cam: &mut FollowCam,
        centre: &mut f32,
        view_width: f32,
        speed: f32,
        direction: f32,
        secs: f32,
    ) -> (f32, f32) {
        let dt = 1.0 / 60.0;
        let want = screen_share_at(view_width, direction * speed);
        let (mut peak, mut prev, mut arrive) = (0.0f32, cam.left, secs);
        for step_index in 0..(secs / dt) as i64 {
            *centre += direction * speed * dt;
            cam.update(dt, (*centre, 300.0), direction * speed, 0, (20000.0, 4000.0));
            peak = peak.max((cam.left - prev).abs());
            prev = cam.left;
            if arrive == secs && ((*centre - cam.left) / view_width - want).abs() < 0.02 {
                arrive = (step_index + 1) as f32 * dt;
            }
        }
        (peak, arrive)
    }

    /// What a lead costs in camera motion, on the two moves a player
    /// makes constantly — starting a run, then turning. A lead is asked
    /// for by the body's own speed, so the number the room is made of is
    /// also a sweep, and the user judges that too (2026-11-30: "now
    /// camera movement seem be to agresive"). Returns the worst one-frame
    /// step of the view, and the two arrival times.
    fn camera_answer(view_width: f32, speed: f32) -> (f32, f32, f32) {
        let mut cam =
            FollowCam::new(3000.0, 300.0, view_width, view_width * 0.5625, 20000.0, 4000.0, Tunables::default());
        let mut centre = 3000.0;
        let (peak1, arrive1) = run_move(&mut cam, &mut centre, view_width, speed, 1.0, 8.0);
        let (peak2, arrive2) = run_move(&mut cam, &mut centre, view_width, speed, -1.0, 8.0);
        (peak1.max(peak2), arrive1, arrive2)
    }

    #[test]
    fn the_answer_to_a_turn_is_a_settle_not_a_swoop() {
        // The other half of the framing law: the room ahead is asked for,
        // but the view may not be THROWN at it (the user, same day, at
        // the lead as first set: "now camera movement seem be to
        // agresive"). The law is a speed: the view is never asked to
        // cross more than HALF the picture in one second. The first
        // widening broke it — 0.97 widths/s, a whole picture per second
        // of camera on every start and turn; the camera that nobody
        // complained about ran 0.30.
        let (peak, arrive_start, arrive_turn) = camera_answer(640.0, 100.0);
        let limit = 640.0 * 0.5 / 60.0;
        assert!(
            peak <= limit,
            "the view steps {peak:.2} px in one frame = {:.2} picture-widths/s",
            peak * 60.0 / 640.0
        );
        assert!(
            arrive_start < 3.0 && arrive_turn < 3.0,
            "the room is in place {arrive_start:.1} s after a start and \
             {arrive_turn:.1} s after a turn"
        );
    }

    #[test]
    fn standing_still_keeps_him_centred() {
        // A share of the picture is a lead, not an offset: nothing is
        // asked of a body that is not travelling, so a level read while
        // standing still is still framed about the middle.
        let mut cam = FollowCam::new(3000.0, 300.0, 640.0, 360.0, 20000.0, 4000.0, Tunables::default());
        for _ in 0..240 {
            cam.update(1.0 / 60.0, (3000.0, 300.0), 0.0, 0, (20000.0, 4000.0));
        }
        let share = (3000.0 - cam.left) / 640.0;
        assert!((share - 0.5).abs() < 0.02, "standing at {share} of the picture");
    }

    /// A CAMERA THAT IS TOLD TO HOLD ITS GROUND GIVES NONE BACK (the user,
    /// 2026-12-08, of the segment where the ride is the player's own and the
    /// view only follows: "control with camera following (without auto moving)
    /// … camera that following character shouldnt allow move camera back").
    /// Named per frame, never general: the view that is not told follows both
    /// ways, which is what `standing_still_keeps_him_centred` and every
    /// level's foot work ask.
    #[test]
    fn a_view_that_holds_its_ground_never_runs_west() {
        let dt = 1.0 / 60.0;
        // East for 2 s, then west for 2 s: the ride's own back key, at the
        // pace a held key is worth.
        let walk = |holds: bool| -> (f32, f32) {
            let mut cam = FollowCam::new(1_000.0, 300.0, 640.0, 360.0, 20_000.0, 4_000.0, Tunables::default());
            let (mut centre, mut at_the_turn) = (1_000.0f32, 0.0f32);
            for tick in 0..240 {
                cam.keep_his_ground(holds);
                let speed = if tick < 120 { 100.0 } else { -100.0 };
                centre += speed * dt;
                cam.update(dt, (centre, 300.0), speed, 0, (20_000.0, 4_000.0));
                if tick == 119 {
                    at_the_turn = cam.left;
                }
            }
            (at_the_turn, cam.left)
        };
        let (furthest, retreated) = walk(false);
        assert!(
            retreated < furthest - 100.0,
            "a view that is not told follows him back over ground he has crossed: {retreated} after {furthest}"
        );
        let (furthest, held) = walk(true);
        assert!(held >= furthest, "a view that is told gives no ground back: {held} after {furthest}");
    }

    /// THE VIEW OF A STANDSTILL STANDS (the user, 2026-12-08, at the
    /// picture of RAN.01's volcano band after its level's drive had been
    /// ended there: "still camera auto scrolling after reach vulcanos with
    /// lava"). Inside the band the ride's own pace is ended (`Lion::ride_drive`
    /// answers `None`), so the only thing that can run this view is the body
    /// it follows — and a ride no key holds now stands (`lion::Lion::ride_fly`,
    /// `lion::tests::the_ride_no_key_holds_in_its_levels_own_sky_stands_in_the_sky`).
    /// This is the view's half of the same ask: with no pace named and a body
    /// that does not move, the left edge must not move either — nothing in that
    /// sky runs the picture by itself.
    #[test]
    fn the_view_of_a_body_that_stands_in_a_sky_with_no_pace_stands_too() {
        let dt = 1.0 / 60.0;
        let mut cam = FollowCam::new(1_000.0, 300.0, 640.0, 360.0, 20_000.0, 4_000.0, Tunables::default());
        cam.set_levels_drive(None);
        cam.keep_his_ground(true);
        for _ in 0..120 {
            cam.update(dt, (1_300.0, 300.0), 0.0, 0, (20_000.0, 4_000.0));
        }
        let stood = cam.left;
        for _ in 0..600 {
            cam.update(dt, (1_300.0, 300.0), 0.0, 0, (20_000.0, 4_000.0));
        }
        assert_eq!(cam.left, stood, "ten seconds of a standing ride, and the view moved: {}", cam.left);
    }

    /// A CHECKPOINT IS NOT A PLACE THIS VIEW MAY REFUSE (the user,
    /// 2026-12-11: "after death lion can respawn not in baloon, it happens
    /// when die in erupting vulcano segment after boss fight, backing to
    /// checkpoint in place where was boss fight cousing respawn without
    /// baloon). The life law puts the next life at the mark the level's own
    /// crown turned at (`lose_a_life`, `Lion::respawn`) and runs its cut
    /// there; the picture is asked to stand at that mark too
    /// (`Lion::view_is_owed`). Without that ask this band's view — told to
    /// hold its ground, its edge a face of the map — keeps standing over the
    /// place he died in and its face answers the new life back to it:
    /// measured on the shipped level, sent to the crown at x=14 520, he
    /// stood at x=15 734.8 on the frame his cut ended. The face stays the
    /// answer it was to a body that steers itself west out of the map the
    /// player can see (2026-12-08, 2026-12-10); it is not a veto on a place
    /// the level named.
    #[test]
    fn the_mark_of_a_lost_life_is_where_a_held_view_stands() {
        let (dt, mark) = (1.0 / 60.0, 1_000.0f32);
        let run = |the_view_is_cut_first: bool| -> (f32, f32, f32) {
            let mut cam = FollowCam::new(mark, 300.0, 640.0, 360.0, 20_000.0, 4_000.0, Tunables::default());
            // East through the band with the view holding its ground: the
            // shape of the level's volcano segment, and the reason its edge
            // is a face at all.
            let mut centre = mark;
            for _ in 0..900 {
                cam.keep_his_ground(true);
                centre += 120.0 * dt;
                cam.update(dt, (centre, 300.0), 120.0, 0, (20_000.0, 4_000.0));
            }
            // A life is spent and the mark he is sent to is west of this view.
            if the_view_is_cut_first {
                cam.snap(mark, 300.0, 20_000.0, 4_000.0);
            }
            // The caller's law (the game's camera block): his own back key is
            // stopped at the picture's face.
            let mut at = mark;
            for _ in 0..300 {
                cam.keep_his_ground(true);
                at -= 120.0 * dt;
                if let Some(face) = cam.his_pictures_west_face() {
                    at = at.max(face);
                }
                cam.update(dt, (at, 300.0), -120.0, 0, (20_000.0, 4_000.0));
            }
            (at, cam.his_pictures_west_face().unwrap_or_default(), cam.left)
        };
        let view_centre = |left: f32| left + 640.0 * 0.5;
        // What the report measured: this view keeps standing over the place
        // he died in, and its own face carries the new life back there.
        let (refused, face, left) = run(false);
        assert!(
            view_centre(left) > mark + 1_000.0 && (refused - face).abs() < 0.001,
            "the view of a refused mark stands at {:.0}, and its face at {face:.0} carries him there",
            view_centre(left)
        );
        // What the fix pays: the view stands at the mark the level's own
        // crown turned at, and his back key is stopped inside THAT picture —
        // the words of 2026-12-10 stand untouched.
        let (kept, face, left) = run(true);
        assert!(
            (view_centre(left) - mark).abs() < 1.0,
            "the view stands at {:.0}, not his own mark",
            view_centre(left)
        );
        assert!((kept - face).abs() < 0.001, "his back key is stopped at {face:.0} of that picture");
    }

    #[test]
    fn a_carrying_blow_does_not_shake_the_view() {
        // The shape of `[A_FIGHT]`'s `FC` rows: the body is carried on
        // some rows of the swing (the rows' own measure, ~56 px/s here)
        // and planted on the next, and a fresh blow starts from a stopped
        // body. Asked of the raw velocity sign, the lead jumps the whole
        // `LEAD_VIEW` at every one of those edges — several times a second,
        // which is the view shaking on the beat of the swing.
        //
        // The measure is the SHAKE, not the travel: the view's step from
        // one frame to the next, compared with its previous step. A view
        // following a body at a steady speed has a steady step, so this
        // says nothing about how far the camera goes; it catches a step
        // that JUMPS. Asked of a followed speed (`LEAD_FULL_V`) the step
        // stays steady across the edges.
        let dt = 1.0 / 60.0;
        let mut cam = FollowCam::new(1000.0, 300.0, 640.0, 360.0, 5000.0, 2000.0, Tunables::default());
        let (mut centre, mut elapsed) = (1000.0, 0.0f32);
        let (mut prev_left, mut prev_step, mut shake) = (cam.left, 0.0f32, 0.0f32);
        while elapsed < 4.0 {
            let carried = ((elapsed * 2.0) as i32 % 2) == 0;
            let speed = if carried { 55.0 } else { 0.0 };
            centre += speed * dt;
            cam.update(dt, (centre, 300.0), speed, 0, (5000.0, 2000.0));
            let step = cam.left - prev_left;
            prev_left = cam.left;
            if elapsed > 1.0 {
                // The first second is the lead coming in — a real camera
                // settling onto a moving body, not a shake.
                shake = shake.max((step - prev_step).abs());
            }
            prev_step = step;
            elapsed += dt;
        }
        // The bound is a SHARE OF THE FULL LEAD — 1 % of it in one
        // frame — so this says the same thing however far the view leans
        // (`running_leaves_the_room_ahead_not_behind` raised the lead).
        let limit = 0.01 * 640.0 * LEAD_VIEW;
        assert!(
            shake < limit,
            "the view must not jump on the edges of a swing: {shake} px of change \
             in one frame's step, limit {limit}"
        );
    }

    #[test]
    fn view_never_leaves_the_world() {
        let mut cam = FollowCam::new(10.0, 10.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        for _ in 0..600 {
            cam.update(1.0 / 60.0, (0.0, 700.0), -300.0, 0, (2240.0, 700.0));
        }
        assert_eq!(cam.left, 0.0);
        assert!((cam.top - (700.0 - 360.0)).abs() < 0.01, "settled at the bottom edge: {}", cam.top);
        for _ in 0..1200 {
            cam.update(1.0 / 60.0, (2240.0, 0.0), 300.0, 0, (2240.0, 700.0));
        }
        assert_eq!(cam.left, 2240.0 - 640.0);
        // The vertical aim is now held inside the world BEFORE the
        // smoothing, so the view settles onto the top edge instead of
        // overshooting into the clamp: it converges, never crosses.
        assert!((cam.top - 0.0).abs() < 0.01, "settled at the top edge: {}", cam.top);
    }

    #[test]
    fn a_look_shifts_the_view_that_way_and_never_past_the_world() {
        // "look up and look down should move camera to direction of
        // looking (ofc not look below map)". Mid-air of a tall world
        // both looks move the full lead; at its floor the look down
        // is the clamp, not a slide under it.
        let mid = |look: i32| {
            let mut cam = FollowCam::new(1000.0, 400.0, 640.0, 360.0, 5000.0, 2000.0, Tunables::default());
            let before = cam.top;
            for _ in 0..120 {
                cam.update(1.0 / 60.0, (1000.0, 400.0), 0.0, look, (5000.0, 2000.0));
            }
            before - cam.top
        };
        assert!(mid(1) > 360.0 * LOOK_VIEW - 1.0, "a look up lifts the view: {}", mid(1));
        assert!(mid(-1) < -(360.0 * LOOK_VIEW - 1.0), "a look down drops it: {}", mid(-1));
        assert_eq!(mid(0), 0.0, "and nothing moves unasked");

        // The floor of the level: let the view settle onto the bottom
        // edge first — that is where a lion standing at y 683 leaves
        // it — and the same look down then shows nothing below it.
        let mut cam = FollowCam::new(1000.0, 683.0, 640.0, 360.0, 2240.0, 700.0, Tunables::default());
        for _ in 0..120 {
            cam.update(1.0 / 60.0, (1000.0, 683.0), 0.0, 0, (2240.0, 700.0));
        }
        let floor = cam.top;
        assert!((floor - (700.0 - 360.0)).abs() < 0.01, "feet on the floor: the view sits on it, got {floor}");
        for _ in 0..120 {
            cam.update(1.0 / 60.0, (1000.0, 683.0), 0.0, -1, (2240.0, 700.0));
        }
        assert!((cam.top - floor).abs() < 0.01, "ofc not look below map: {} vs {}", cam.top, floor);
        for _ in 0..120 {
            cam.update(1.0 / 60.0, (1000.0, 683.0), 0.0, 1, (2240.0, 700.0));
        }
        assert!(cam.top < floor, "the look up from the same floor does move");
    }

    /// THE LEVEL'S OWN DRIVE KEEPS ITS PACE AND CARRIES THE RIDE (the
    /// user, 2026-12-07, at a balloon ride: "camera should move forward
    /// in own pace and meantime should be possible move baloon
    /// independly, and ballon moving shouldnt have influence on camera
    /// moving" … "when the camera catches up to the character from the
    /// left, it should stop; at the same time, it shouldn't be possible
    /// to stop the camera simply by placing a balloon at the left edge of
    /// the screen — the character should then be pushed"). Three halves:
    /// a ride that does not match the pace neither stalls the view nor is
    /// left behind by it; the ride's own speed, forward or back, moves
    /// the view no more than the pace asks; and a ride the LEVEL holds —
    /// a drive answered with no forward speed, which is a face of the
    /// level's ground — is where the view catches up and stops, and
    /// nobody is pushed.
    #[test]
    fn the_levels_drive_keeps_its_pace_and_carries_a_ride_that_lags() {
        let (dt, pace, world) = (1.0 / 60.0, 90.0, 28_880.0);
        // `held_from`: the second from which the LEVEL holds the ride —
        // a drive answered with no forward speed. `f32::INFINITY` is a
        // ride the level never holds.
        let run = |ride_speed: f32, held_from: f32, seconds: f32| -> (f32, f32, f32) {
            let mut cam = FollowCam::new(3_000.0, 300.0, 640.0, 360.0, world, 400.0, Tunables::default());
            let (mut centre, mut elapsed, mut worst_step) = (3_000.0, 0.0f32, f32::MAX);
            for _ in 0..(seconds / dt) as i64 {
                centre += ride_speed * dt;
                let (before, held) = (cam.left, elapsed >= held_from);
                cam.set_levels_drive(Some((pace, held.then_some(RIDE_CARRY_VIEW))));
                cam.update(dt, (centre, 300.0), ride_speed, 0, (world, 400.0));
                if !held {
                    centre = centre.max(cam.ride_carry_line());
                }
                worst_step = worst_step.min(cam.left - before);
                elapsed += dt;
            }
            (cam.left, centre, worst_step)
        };
        // A ride that holds station in the world: the picture still runs
        // at the record's pace for the whole three seconds, and the
        // second it would pass him is the second it starts carrying him.
        let (view, carried, _) = run(0.0, f32::INFINITY, 3.0);
        assert!(view - 2_680.0 >= 3.0 * pace * 0.99, "the view ran its own pace: {}", view - 2_680.0);
        assert!(carried > 3_000.0, "and he was carried, not left at its left edge: {carried}");
        assert!((carried - (view + 640.0 * RIDE_CARRY_VIEW)).abs() < 1.0, "held AT the boundary, not past it");
        // The ride's own motion — forward at its own cap or back at the
        // same cap — never costs the view a px of its pace: every frame
        // advances at least that far, whichever way the balloon is going.
        for ride_speed in [90.0, -90.0] {
            let (_, _, worst) = run(ride_speed, f32::INFINITY, 3.0);
            assert!(worst >= pace * dt - 1e-3, "a ride at {ride_speed} px/s stalled the view to {worst} a frame");
        }
        // And a ride that outruns the level's pace is followed, not left
        // behind by it: a balloon flying twice the pace the record drives
        // at stays inside the picture.
        let (ahead_view, ahead_ride, _) = run(2.0 * pace, f32::INFINITY, 3.0);
        assert!(
            ahead_ride - ahead_view < 640.0,
            "a ride that gained left the picture: {} at view {ahead_view}",
            ahead_ride
        );
        // HELD BY THE LEVEL from the first frame — a drive asked and
        // answered with no forward speed, which is a ride against a face
        // of the level's own ground: the view comes to him and stops
        // there, and nothing is pushed through the rock. This is the
        // accepted picture ("ride stops couse blocks on tree and that is
        // ok").
        let (never_ran, held_still, _) = run(0.0, 0.0, 3.0);
        assert!(never_ran > 2_680.0, "the view catches up to a ride the level holds: {never_ran}");
        assert!(never_ran <= 2_880.0 + 0.01, "…and stops at him, not past him: {never_ran}");
        assert_eq!(held_still, 3_000.0, "…and it does not shove him along");
        // HELD only from the second second on, after the view has run its
        // pace: the view comes to the ride it was chasing, settles at him,
        // and stays there — the carry never shoves a ride the level is
        // holding.
        let (stopped, still, _) = run(0.0, 1.0, 3.0);
        assert_eq!(still, 3_000.0, "a ride the level holds is not carried anywhere");
        assert!((stopped - 2_880.0).abs() <= 1.0, "the view comes to him and stops at him, never past: {stopped}");
        let settled_longer = run(0.0, 1.0, 5.0).0;
        assert!((stopped - settled_longer).abs() <= 1.0, "…and stays there: {stopped} against {settled_longer}");
    }

    /// A RIDE THE ENGINE HOLDS STANDS AT THE MIDDLE OF THE PICTURE AND IS
    /// WALKED THERE, NOT CUT THERE (the owner's word at ENA.03's seahorse
    /// of 2026-12-16, docs/JOURNAL.md: the view is to stand centred on
    /// the mount once its run begins, and to come to that centre
    /// fluently, during the mounting rows themselves). The mount ride
    /// reports its drive with its own share — `MOUNT_RIDE_CARRY_VIEW`,
    /// cited there against the balloon's carry line it does NOT change.
    /// This asks the three halves of the word: a view that is already at
    /// the pair is not pulled away to the balloon's 120 px; a view that
    /// stands short of the pair walks to the middle over many frames at
    /// the smoothing every other camera move runs with; and a ride that
    /// then runs east at its own pace stays at that middle instead of
    /// falling to the picture's left edge.
    #[test]
    fn a_ride_the_engine_holds_is_walked_to_the_middle_and_stands_there() {
        let (dt, world) = (1.0 / 60.0, 20_000.0);
        let pair = 3_000.0f32;
        let centred_left = pair - 640.0 * MOUNT_RIDE_CARRY_VIEW;
        // THE VIEW IS ALREADY AT THE PAIR: the mount ride is asked and
        // the picture does not move, where the balloon's carry law would
        // have run it 200 px east and left the pair at the left edge.
        let mut cam = FollowCam::new(pair, 300.0, 640.0, 360.0, world, 4_000.0, Tunables::default());
        for _ in 0..(2.0 / dt) as i64 {
            cam.set_levels_drive(Some((0.0, Some(MOUNT_RIDE_CARRY_VIEW))));
            cam.update(dt, (pair, 300.0), 0.0, 0, (world, 4_000.0));
        }
        assert!(
            (cam.left - centred_left).abs() < 1.0,
            "the pair stands at {:.0} px from the picture's edge, not its middle",
            pair - cam.left
        );
        // THE VIEW STANDS SHORT OF THE PAIR: the mounting rows open, and
        // the view comes to the middle at the smoothing — never more than
        // one frame's share of the gap per frame, which is what "first be
        // centered fluently" asks and a `snap` would refuse.
        let mut behind = FollowCam::new(pair, 300.0, 640.0, 360.0, world, 4_000.0, Tunables::default());
        behind.left = pair - 640.0 * 0.9;
        let mut worst_frame_move = 0.0f32;
        for _ in 0..(3.0 / dt) as i64 {
            let before = behind.left;
            behind.set_levels_drive(Some((0.0, Some(MOUNT_RIDE_CARRY_VIEW))));
            behind.update(dt, (pair, 300.0), 0.0, 0, (world, 4_000.0));
            worst_frame_move = worst_frame_move.max(behind.left - before);
        }
        assert!(
            (behind.left - centred_left).abs() < 1.0,
            "the view did not come to the middle: it stands at {:.0}",
            behind.left
        );
        let one_frames_share = Tunables::default().smooth_rate * dt;
        assert!(
            worst_frame_move <= one_frames_share * 640.0 * (0.9 - MOUNT_RIDE_CARRY_VIEW) + 0.01,
            "the coming was a jump: one frame moved the view {worst_frame_move} px"
        );
        // THE RUN: the pair goes east at the pace the mount ride runs at
        // and the picture goes with it at that middle, not at the
        // picture's left edge.
        let pace = crate::lion::MOUNT_RIDE_SPEED;
        let mut centre = pair;
        let mut worst_share = MOUNT_RIDE_CARRY_VIEW;
        for _ in 0..(6.0 / dt) as i64 {
            centre += pace * dt;
            cam.set_levels_drive(Some((pace, Some(MOUNT_RIDE_CARRY_VIEW))));
            cam.update(dt, (centre, 300.0), pace, 0, (world, 4_000.0));
            worst_share = worst_share.min((centre - cam.left) / 640.0);
        }
        assert!(
            (worst_share - MOUNT_RIDE_CARRY_VIEW).abs() < 0.05,
            "the ride fell to {worst_share} of the picture while it ran — it was asked at {}",
            MOUNT_RIDE_CARRY_VIEW
        );
    }

    /// THE BACK KEY IS WORTH THE ROOM ITS OWN LINE GIVES (the user,
    /// 2026-12-08, on the balloon's controls: "control should give
    /// possibility move forward and back (still with auto move camera)").
    /// While the LEVEL drives the picture the ride may still be steered,
    /// and the farthest back it may be steered is the view's left edge
    /// plus the back margin — `ride_back_line`, 30 px of a 640 px view —
    /// and NOT `ride_carry_line`, the line the level's own drive holds him
    /// at, 120 px in. That second line is where the view is ready to
    /// CARRY him, and a ride pinned to it answers no back key at all: it
    /// is moved forward by the view as fast as its own drive can take it
    /// back. That is what the word refused, and it is why the frame loop
    /// asks `ride_back_line` while a drive runs. Held there the ride is
    /// still whole inside the picture while the view keeps its pace.
    #[test]
    fn a_ride_the_level_drives_keeps_the_room_its_back_key_is_worth() {
        let (dt, pace, world) = (1.0 / 60.0, 90.0, 28_880.0);
        // The frame loop's own order: a drive is named, the ride moves at
        // its cap under the back key, and then it is held at `line`.
        let run = |line: fn(&FollowCam) -> f32, seconds: f32| -> (f32, f32) {
            let mut cam = FollowCam::new(3_000.0, 300.0, 640.0, 360.0, world, 400.0, Tunables::default());
            let mut centre = 3_400.0;
            for _ in 0..(seconds / dt) as i64 {
                centre -= pace * dt;
                cam.set_levels_drive(Some((pace, None)));
                cam.update(dt, (centre, 300.0), -pace, 0, (world, 400.0));
                centre = centre.max(line(&cam));
            }
            (cam.left, centre)
        };
        let (view, at_back) = run(FollowCam::ride_back_line, 3.0);
        let (_, at_carry) = run(FollowCam::ride_carry_line, 3.0);
        let room = 640.0 * (RIDE_CARRY_VIEW - RIDE_BACK_EDGE_VIEW);
        assert!(room > 80.0, "the two shares the engine states leave real room: {room} px");
        assert!(
            (at_carry - at_back - room).abs() < 1.0,
            "the back key is worth {} px of world, not {}",
            at_carry - at_back,
            room
        );
        assert!(at_back >= view, "…and a ride at that line is still inside the picture: x={at_back} at view {view}");
    }

    /// THE PICTURE'S LEFT EDGE IS THE MAP'S WEST FACE WHEN THE VIEW GIVES NO
    /// GROUND BACK (the user, 2026-12-10: "when autoscroll is off shouldnt be
    /// possible go out of map on left edge"). Measured at the shipped level
    /// before anything was changed, on its own sky route inside its volcano
    /// band: the view stood at x=13 441 holding its ground, the ride was the
    /// player's four keys, and a held back key carried the balloon to x=11 089
    /// — 2 352 px WEST of the picture's left edge, on ground no player could
    /// see. `his_pictures_west_face` is the one ask that answers this, and
    /// what this pins is its three answers: the line the driven case already
    /// asks, for a view that may not run west, whoever holds the body's keys;
    /// nothing for a view that gives ground back, which is every level's
    /// ordinary foot work; and nothing while the LEVEL holds the ride, which is
    /// a face of the level's own ground and not the picture's business.
    #[test]
    fn a_view_that_holds_its_ground_keeps_him_inside_its_left_edge() {
        let (dt, pace, world) = (1.0 / 60.0, 90.0, 28_880.0);
        // THE FRAME LOOP'S ORDER for a sky the level no longer drives: no
        // drive is named, the view is told whether it holds its ground, the
        // body backs at the ride's own cap, and the face it is held at is
        // asked of the view. `unheld` is where the same 30 s of back key took
        // him while nothing answered — the shape of the word, measured.
        let run = |holds_his_ground: bool| -> (f32, f32, f32) {
            let mut cam = FollowCam::new(3_000.0, 300.0, 640.0, 360.0, world, 400.0, Tunables::default());
            let (mut centre, mut unheld) = (3_400.0, 3_400.0);
            for _ in 0..(30.0 / dt) as i64 {
                centre -= pace * dt;
                unheld -= pace * dt;
                cam.set_levels_drive(None);
                cam.keep_his_ground(holds_his_ground);
                cam.update(dt, (centre, 300.0), -pace, 0, (world, 400.0));
                if let Some(west) = cam.his_pictures_west_face() {
                    centre = centre.max(west);
                }
            }
            (cam.left, centre, unheld)
        };
        // A VIEW THAT GIVES GROUND BACK names no face and needs none: it comes
        // with him, so 30 s of backing leaves him framed and the map's own edge
        // is the west face, exactly as it has always been in every level's foot
        // work. `run` starts him at 3 400 and the view where it follows him;
        // both have run west 2 700 px by the end.
        let (foot_view, foot_x, _) = run(false);
        assert!(foot_view < 3_400.0 - 2_000.0, "the view ran west with him, as a following view does: {foot_view}");
        assert!(
            foot_x > foot_view && foot_x < foot_view + 640.0,
            "…and he stayed framed: x={foot_x} at view {foot_view}"
        );
        // A VIEW THAT HOLDS ITS GROUND answers the face — the same line the
        // driven case asks, one line for both hands — and holds him inside the
        // picture instead of letting him out of the map.
        let (view, at_face, unheld) = run(true);
        assert!(
            (at_face - (view + 640.0 * RIDE_BACK_EDGE_VIEW)).abs() < 1.0,
            "the face is the picture's left edge plus the back margin, the driven case's own line: x={at_face} at view {view}"
        );
        assert!(at_face > view, "…and it is not the bare edge: the back key keeps its {} px of room", at_face - view);
        assert!(
            at_face - unheld > 1_500.0,
            "…and this face, not the world, is what stopped him: with nothing answering, the same 30 s of back key leaves him at x={unheld} — {at_face} px west of where the picture's edge stands, and still inside the world, so no other face was anywhere near"
        );
        // CITED, NOT DROPPED — the driven case answers exactly as it did, in
        // both of its halves: a drive the LEVEL holds names no face, because
        // that is a ride against a face of the level's own ground and nobody is
        // pushed through the rock; a drive the level does not hold answers the
        // line the word of 2026-12-08 asked for.
        let mut driven = FollowCam::new(3_000.0, 300.0, 640.0, 360.0, world, 400.0, Tunables::default());
        driven.set_levels_drive(Some((pace, Some(RIDE_CARRY_VIEW))));
        assert!(
            driven.his_pictures_west_face().is_none(),
            "a ride the level holds is at its own ground, not at the picture's edge"
        );
        driven.set_levels_drive(Some((pace, None)));
        assert_eq!(
            driven.his_pictures_west_face(),
            Some(driven.ride_back_line()),
            "…and a drive it does not hold answers the line it always answered"
        );
        // A WORLD NARROWER THAN THE PICTURE is centred, so its view's left
        // edge stands outside the world; the caller keeps the world's own face
        // the harder one and this line only ever TIGHTENS a face, which is the
        // order `step_move` and `held_to_his_arena` already hold a body at.
        let mut narrow = FollowCam::new(250.0, 300.0, 640.0, 360.0, 500.0, 400.0, Tunables::default());
        narrow.keep_his_ground(true);
        let face =
            narrow.his_pictures_west_face().expect("a view that holds its ground answers a face in a narrow world too");
        assert!(
            face < 0.0,
            "…and its line can fall west of the world's own edge, which is why the caller takes the max: {face}"
        );
    }

    #[test]
    fn deadzone_ignores_small_movements() {
        let mut cam = FollowCam::new(500.0, 0.0, 640.0, 360.0, 5000.0, 2000.0, Tunables::default());
        let before = cam.left;
        for _ in 0..30 {
            cam.update(1.0 / 60.0, (520.0, 0.0), 0.0, 0, (5000.0, 2000.0));
        }
        assert_eq!(cam.left, before, "a 20px target move is inside the deadzone");
    }
}
