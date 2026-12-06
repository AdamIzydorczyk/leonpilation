//! Follow camera per the `camera-systems` skill: box deadzone on x,
//! lead in the direction of travel, exponential smoothing
//! (`1 - exp(-rate*dt)`, frame-rate independent), and clamping the *view*
//! to the world rectangle (centering any axis smaller than the view).
//!
//! THE FRAMING LAW: the camera is measured in SHARES OF THE PICTURE, not
//! in world px. The picture's size in world px is the zoom's
//! (`main::view_size`) and the zoom is a live control (`+`/`-`), so a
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

pub struct FollowCam {
    pub left: f32,
    pub top: f32,
    pub view_width: f32,
    pub view_height: f32,
    focus: f32,
    lead_speed: f32,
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
        let mut cam =
            Self { left: 0.0, top: 0.0, view_width, view_height, focus: target_centre, lead_speed: 0.0, tunables };
        cam.snap(target_centre, target_line, world_width, world_height);
        cam
    }

    /// Follow one step. `dt` in seconds, `speed_across` the target's velocity,
    /// `look` the vertical look intent: +1 looking up, -1 looking
    /// down, 0 not looking. The view shifts that way by
    /// `LOOK_VIEW` — and the clamp below is what keeps a look at
    /// the bottom of a level from sliding the view under it.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        target_centre: f32,
        target_line: f32,
        speed_across: f32,
        look: i32,
        world_width: f32,
        world_height: f32,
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
        self.left += (want_left - self.left) * alpha;
        self.top += (want_top - self.top) * alpha;
        self.clamp_view(world_width, world_height);
    }

    #[allow(clippy::unused_self)]
    fn snap(&mut self, tx: f32, ty: f32, world_width: f32, world_height: f32) {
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
            cam.update(dt, centre, 0.0, 300.0, 0, 5000.0, 2000.0);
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
            cam.update(1.0 / 60.0, lion_centre, 300.0, vel, 0, 20000.0, 4000.0);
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
            cam.update(dt, *centre, 300.0, direction * speed, 0, 20000.0, 4000.0);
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
            cam.update(1.0 / 60.0, 3000.0, 300.0, 0.0, 0, 20000.0, 4000.0);
        }
        let share = (3000.0 - cam.left) / 640.0;
        assert!((share - 0.5).abs() < 0.02, "standing at {share} of the picture");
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
            cam.update(dt, centre, 300.0, speed, 0, 5000.0, 2000.0);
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
            cam.update(1.0 / 60.0, 0.0, 700.0, -300.0, 0, 2240.0, 700.0);
        }
        assert_eq!(cam.left, 0.0);
        assert!((cam.top - (700.0 - 360.0)).abs() < 0.01, "settled at the bottom edge: {}", cam.top);
        for _ in 0..1200 {
            cam.update(1.0 / 60.0, 2240.0, 0.0, 300.0, 0, 2240.0, 700.0);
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
                cam.update(1.0 / 60.0, 1000.0, 400.0, 0.0, look, 5000.0, 2000.0);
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
            cam.update(1.0 / 60.0, 1000.0, 683.0, 0.0, 0, 2240.0, 700.0);
        }
        let floor = cam.top;
        assert!((floor - (700.0 - 360.0)).abs() < 0.01, "feet on the floor: the view sits on it, got {floor}");
        for _ in 0..120 {
            cam.update(1.0 / 60.0, 1000.0, 683.0, 0.0, -1, 2240.0, 700.0);
        }
        assert!((cam.top - floor).abs() < 0.01, "ofc not look below map: {} vs {}", cam.top, floor);
        for _ in 0..120 {
            cam.update(1.0 / 60.0, 1000.0, 683.0, 0.0, 1, 2240.0, 700.0);
        }
        assert!(cam.top < floor, "the look up from the same floor does move");
    }

    #[test]
    fn deadzone_ignores_small_movements() {
        let mut cam = FollowCam::new(500.0, 0.0, 640.0, 360.0, 5000.0, 2000.0, Tunables::default());
        let before = cam.left;
        for _ in 0..30 {
            cam.update(1.0 / 60.0, 520.0, 0.0, 0.0, 0, 5000.0, 2000.0);
        }
        assert_eq!(cam.left, before, "a 20px target move is inside the deadzone");
    }
}
