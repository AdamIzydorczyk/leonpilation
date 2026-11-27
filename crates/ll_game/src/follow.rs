//! Follow camera per the `camera-systems` skill: box deadzone on x,
//! lead in the direction of travel, exponential smoothing
//! (`1 - exp(-rate*dt)`, frame-rate independent), and clamping the *view*
//! to the world rectangle (centering any axis smaller than the view).

pub const DEAD_ZONE_HALF_X: f32 = 100.0;
pub const LEAD_PX: f32 = 64.0;
pub const SMOOTH_RATE: f32 = 8.0;

pub struct FollowCam {
    pub left: f32,
    pub top: f32,
    pub view_w: f32,
    pub view_h: f32,
    focus_x: f32,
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
        };
        cam.snap(target_x, target_y, world_w, world_h);
        cam
    }

    /// Follow one step. `dt` in seconds, `vel_x` the target's velocity.
    pub fn update(&mut self, dt: f32, tx: f32, ty: f32, vel_x: f32, world_w: f32, world_h: f32) {
        // Deadzone: move the focus only by the overflow beyond the box.
        let to = tx - self.focus_x;
        self.focus_x += (to.abs() - DEAD_ZONE_HALF_X).max(0.0) * to.signum();

        let lead = if vel_x == 0.0 { 0.0 } else { vel_x.signum() * LEAD_PX };
        let want_center_x = self.focus_x + lead;
        let want_left = want_center_x - self.view_w * 0.5;
        let want_top = ty - self.view_h * 0.6; // feet slightly below center

        // Exponential smoothing — identical convergence at any frame rate.
        let alpha = 1.0 - (-SMOOTH_RATE * dt).exp();
        self.left += (want_left - self.left) * alpha;
        self.top += (want_top - self.top) * alpha;
        self.clamp_view(world_w, world_h);
    }

    #[allow(clippy::unused_self)]
    fn snap(&mut self, tx: f32, ty: f32, world_w: f32, world_h: f32) {
        self.focus_x = tx;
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
            cam.update(dt, x, 0.0, 300.0, 5000.0, 2000.0);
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
    fn view_never_leaves_the_world() {
        let mut cam = FollowCam::new(10.0, 10.0, 640.0, 360.0, 2240.0, 700.0);
        for _ in 0..600 {
            cam.update(1.0/60.0, 0.0, 700.0, -300.0, 2240.0, 700.0);
        }
        assert_eq!(cam.left, 0.0);
        assert_eq!(cam.top, 700.0 - 360.0);
        for _ in 0..1200 {
            cam.update(1.0/60.0, 2240.0, 0.0, 300.0, 2240.0, 700.0);
        }
        assert_eq!(cam.left, 2240.0 - 640.0);
        assert_eq!(cam.top, 0.0);
    }

    #[test]
    fn deadzone_ignores_small_movements() {
        let mut cam = FollowCam::new(500.0, 0.0, 640.0, 360.0, 5000.0, 2000.0);
        let before = cam.left;
        for _ in 0..30 {
            cam.update(1.0/60.0, 520.0, 0.0, 0.0, 5000.0, 2000.0);
        }
        assert_eq!(cam.left, before, "a 20px target move is inside the deadzone");
    }
}
