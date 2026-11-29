//! Follow camera per the `camera-systems` skill: box deadzone on x,
//! lead in the direction of travel, exponential smoothing
//! (`1 - exp(-rate*dt)`, frame-rate independent), and clamping the *view*
//! to the world rectangle (centering any axis smaller than the view).

pub const DEAD_ZONE_HALF_X: f32 = 100.0;
pub const LEAD_PX: f32 = 64.0;
pub const SMOOTH_RATE: f32 = 8.0;
/// How far the view shifts when the target LOOKS somewhere (vertical):
/// the look gesture asks what is up there / down there, so the answer
/// has to be on screen. The same smoothing carries it, and the view
/// clamp below keeps the shift from ever showing past the world —
/// looking down at the floor of a level moves nothing, because the
/// view already sits on its bottom edge.
pub const LOOK_LEAD_PX: f32 = 70.0;
/// The speed the full lead is asked at. ENGINE LAW: the lead is not a
/// switch on the sign of the velocity, it is proportional to a FOLLOWED
/// speed — at the hero's own top speed (`lion::RUN_SPEED`) the view
/// leans the whole `LEAD_PX`, at half that speed it leans half as far,
/// and a shove or a step leans it a little. A raw sign does neither:
/// a blow that carries him writes its `FC` rows on some rows of the
/// swing and not on the next, so the velocity pulses forward–still–
/// forward several times a second, and a lead that flips between 0 and
/// `LEAD_PX` with it is the view shaking on the beat of the swing.
pub const LEAD_FULL_V: f32 = 100.0;
/// How fast that followed speed tracks the real one, per second. Slower
/// than the view itself on purpose: the direction is answered promptly
/// (a turn is a real change), the pulse of one swing is smoothed away.
pub const LEAD_FOLLOW_RATE: f32 = 3.0;

pub struct FollowCam {
    pub left: f32,
    pub top: f32,
    pub view_w: f32,
    pub view_h: f32,
    focus_x: f32,
    lead_vx: f32,
}

impl FollowCam {
    /// Hard-cut onto the target (level start, teleports — no whip).
    pub fn new(target_x: f32, target_y: f32, view_w: f32, view_h: f32, world_w: f32, world_h: f32) -> Self {
        let mut cam = Self {
            left: 0.0,
            top: 0.0,
            view_w,
            view_h,
            focus_x: target_x,
            lead_vx: 0.0,
        };
        cam.snap(target_x, target_y, world_w, world_h);
        cam
    }

    /// Follow one step. `dt` in seconds, `vel_x` the target's velocity,
    /// `look` the vertical look intent: +1 looking up, -1 looking
    /// down, 0 not looking. The view shifts that way by
    /// `LOOK_LEAD_PX` — and the clamp below is what keeps a look at
    /// the bottom of a level from sliding the view under it.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        tx: f32,
        ty: f32,
        vel_x: f32,
        look: i32,
        world_w: f32,
        world_h: f32,
    ) {
        // Deadzone: move the focus only by the overflow beyond the box.
        let to = tx - self.focus_x;
        self.focus_x += (to.abs() - DEAD_ZONE_HALF_X).max(0.0) * to.signum();

        // The lead is asked of a FOLLOWED speed, never of this tick's
        // sign — see `LEAD_FULL_V`: a carrying swing's rows pulse the
        // body forward and still several times a second, and a lead that
        // follows that pulse is the view shaking on the swing.
        let beta = 1.0 - (-LEAD_FOLLOW_RATE * dt).exp();
        self.lead_vx += (vel_x - self.lead_vx) * beta;
        let lead = (self.lead_vx / LEAD_FULL_V).clamp(-1.0, 1.0) * LEAD_PX;
        let want_center_x = self.focus_x + lead;
        let want_left = want_center_x - self.view_w * 0.5;
        // The vertical aim is the target's usual line — feet slightly
        // below center — HELD inside the world first, then shifted by
        // the look. Asked the other way round (base minus look, then
        // clamp), a look up at the floor of a shallow world would be
        // swallowed whole by that clamp and move nothing; asked this
        // way the shift survives wherever the world has room for it,
        // and the last clamp is still the map.
        let mut want_top = ty - self.view_h * 0.6;
        clamp_axis(&mut want_top, self.view_h, world_h);
        want_top -= (look.signum() as f32) * LOOK_LEAD_PX;

        // Exponential smoothing — identical convergence at any frame rate.
        let alpha = 1.0 - (-SMOOTH_RATE * dt).exp();
        self.left += (want_left - self.left) * alpha;
        self.top += (want_top - self.top) * alpha;
        self.clamp_view(world_w, world_h);
    }

    #[allow(clippy::unused_self)]
    fn snap(&mut self, tx: f32, ty: f32, world_w: f32, world_h: f32) {
        self.focus_x = tx;
        self.lead_vx = 0.0;
        self.left = tx - self.view_w * 0.5;
        self.top = ty - self.view_h * 0.6;
        self.clamp_view(world_w, world_h);
    }

    fn clamp_view(&mut self, world_w: f32, world_h: f32) {
        clamp_axis(&mut self.left, self.view_w, world_w);
        clamp_axis(&mut self.top, self.view_h, world_h);
    }

    pub fn set_view_size(&mut self, view_w: f32, view_h: f32, world_w: f32, world_h: f32) {
        self.view_w = view_w;
        self.view_h = view_h;
        self.clamp_view(world_w, world_h);
    }
}

fn clamp_axis(v: &mut f32, view: f32, world: f32) {
    if world <= view {
        *v = (world - view) * 0.5;
    } else {
        *v = v.clamp(0.0, world - view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follow a target moving at 300 px/s for 2 s at two frame rates and
    /// compare the trailing distance (the skill's verification step).
    fn lag_for(dt: f32) -> f32 {
        let mut cam = FollowCam::new(0.0, 0.0, 640.0, 360.0, 5000.0, 2000.0);
        let mut x = 0.0;
        let mut t = 0.0;
        while t < 2.0 {
            x += 300.0 * dt;
            cam.update(dt, x, 0.0, 300.0, 0, 5000.0, 2000.0);
            t += dt;
        }
        let screen_x = x - cam.left; // where the target sits on screen
        (screen_x - 640.0 * 0.5 - 64.0).abs() // distance from the lead point
    }

    #[test]
    fn follow_lag_is_frame_rate_independent() {
        let slow = lag_for(1.0 / 30.0);
        let fast = lag_for(1.0 / 144.0);
        assert!((slow - fast).abs() < 8.0, "lag must not depend on fps: {slow} vs {fast}");
        // And the deadzone means small target moves don't move the camera.
    }

    #[test]
    fn a_carrying_blow_does_not_shake_the_view() {
        // The shape of `[A_FIGHT]`'s `FC` rows: the body is carried on
        // some rows of the swing (the rows' own measure, ~56 px/s here)
        // and planted on the next, and a fresh blow starts from a stopped
        // body. Asked of the raw velocity sign, the lead jumps the whole
        // `LEAD_PX` at every one of those edges — several times a second,
        // which is the view shaking on the beat of the swing.
        //
        // The measure is the SHAKE, not the travel: the view's step from
        // one frame to the next, compared with its previous step. A view
        // following a body at a steady speed has a steady step, so this
        // says nothing about how far the camera goes; it catches a step
        // that JUMPS. Asked of a followed speed (`LEAD_FULL_V`) the step
        // stays steady across the edges.
        let dt = 1.0 / 60.0;
        let mut cam = FollowCam::new(1000.0, 300.0, 640.0, 360.0, 5000.0, 2000.0);
        let (mut x, mut t) = (1000.0, 0.0f32);
        let (mut prev_left, mut prev_step, mut shake) = (cam.left, 0.0f32, 0.0f32);
        while t < 4.0 {
            let carried = ((t * 2.0) as i32 % 2) == 0;
            let v = if carried { 55.0 } else { 0.0 };
            x += v * dt;
            cam.update(dt, x, 300.0, v, 0, 5000.0, 2000.0);
            let step = cam.left - prev_left;
            prev_left = cam.left;
            if t > 1.0 {
                // The first second is the lead coming in — a real camera
                // settling onto a moving body, not a shake.
                shake = shake.max((step - prev_step).abs());
            }
            prev_step = step;
            t += dt;
        }
        assert!(
            shake < 0.6,
            "the view must not jump on the edges of a swing: {shake} px of change \
             in one frame's step"
        );
    }

    #[test]
    fn view_never_leaves_the_world() {
        let mut cam = FollowCam::new(10.0, 10.0, 640.0, 360.0, 2240.0, 700.0);
        for _ in 0..600 {
            cam.update(1.0/60.0, 0.0, 700.0, -300.0, 0, 2240.0, 700.0);
        }
        assert_eq!(cam.left, 0.0);
        assert!(
            (cam.top - (700.0 - 360.0)).abs() < 0.01,
            "settled at the bottom edge: {}",
            cam.top
        );
        for _ in 0..1200 {
            cam.update(1.0/60.0, 2240.0, 0.0, 300.0, 0, 2240.0, 700.0);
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
            let mut cam = FollowCam::new(1000.0, 400.0, 640.0, 360.0, 5000.0, 2000.0);
            let before = cam.top;
            for _ in 0..120 {
                cam.update(1.0/60.0, 1000.0, 400.0, 0.0, look, 5000.0, 2000.0);
            }
            before - cam.top
        };
        assert!(mid(1) > LOOK_LEAD_PX - 1.0, "a look up lifts the view: {}", mid(1));
        assert!(mid(-1) < -(LOOK_LEAD_PX - 1.0), "a look down drops it: {}", mid(-1));
        assert_eq!(mid(0), 0.0, "and nothing moves unasked");

        // The floor of the level: let the view settle onto the bottom
        // edge first — that is where a lion standing at y 683 leaves
        // it — and the same look down then shows nothing below it.
        let mut cam = FollowCam::new(1000.0, 683.0, 640.0, 360.0, 2240.0, 700.0);
        for _ in 0..120 {
            cam.update(1.0/60.0, 1000.0, 683.0, 0.0, 0, 2240.0, 700.0);
        }
        let floor = cam.top;
        assert!(
            (floor - (700.0 - 360.0)).abs() < 0.01,
            "feet on the floor: the view sits on it, got {floor}"
        );
        for _ in 0..120 {
            cam.update(1.0/60.0, 1000.0, 683.0, 0.0, -1, 2240.0, 700.0);
        }
        assert!(
            (cam.top - floor).abs() < 0.01,
            "ofc not look below map: {} vs {}",
            cam.top,
            floor
        );
        for _ in 0..120 {
            cam.update(1.0/60.0, 1000.0, 683.0, 0.0, 1, 2240.0, 700.0);
        }
        assert!(cam.top < floor, "the look up from the same floor does move");
    }

    #[test]
    fn deadzone_ignores_small_movements() {
        let mut cam = FollowCam::new(500.0, 0.0, 640.0, 360.0, 5000.0, 2000.0);
        let before = cam.left;
        for _ in 0..30 {
            cam.update(1.0/60.0, 520.0, 0.0, 0.0, 0, 5000.0, 2000.0);
        }
        assert_eq!(cam.left, before, "a 20px target move is inside the deadzone");
    }
}
