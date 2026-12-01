//! The picture's shape and what it shows: the letterbox/zoom law, in one place
//! (moved out of `main.rs` intact, docs/archive/REFACTOR-PLAN.md P1).
//!
//! The picture's shape is the GAME'S, never the window's; what the
//! player sees is the zoom's, never the window's. The world, a title
//! card, a chapter film and a captured window all ask [`frame_for`] —
//! they can never disagree about it.
//!
//! The picture's own key switches joined this home (structure plan
//! D8): the overlay, the backdrop and the zoom steps are handled by
//! [`Game::view_key`], and [`Game::set_view`] keeps the follow
//! camera at the CURRENT zoom. The fullscreen arm stays at the
//! window's loop: the window's shape never moves the picture —
//! that is exactly the law above.

use crate::assets::LevelAssets;
use crate::config::Args;
use crate::keymap::KeyAction;
use crate::level_build::world_size;
use crate::state::Game;
use ll_render::{DrawRect, aspect_fit};

/// The picture's shape: 16:9, static — the game's, never the
/// window's. The default window (1280×720) is exactly this shape, so
/// normally there are no bars at all; a window of another shape — a
/// fullscreen on a 16:10 panel, a dragged side — gets black margins,
/// never a stretched game.
const VIEW_ASPECT_W: u32 = 16;
const VIEW_ASPECT_H: u32 = 9;

/// THE REFERENCE PICTURE: 1280×720, the shape above at the size the
/// game opens with. It is what a zoom is measured against, and the
/// ONLY thing a zoom is measured against — `view_size` divides these
/// px, so how much of the world the player sees depends on the zoom
/// and on nothing else. The window's size then decides one thing
/// only: how big those world px are painted inside the letterbox.
const VIEW_REF_W: u32 = 1280;
const VIEW_REF_H: u32 = 720;

/// The shape of THE PICTURE inside a given window: 16:9, always, and
/// centered — whatever shape the window has (2026-11-30, the user:
/// "game by default should be in 16:9 proportion"; fullscreen used to
/// change the screen's proportions). The world, the title card, the
/// death cut and the films are all drawn into this rectangle; the
/// window's spare margin is cleared to black and nothing is ever
/// stretched. A 16:9 window — the default, 1280×720 — gets all of it.
pub(crate) fn draw_rect(surface_w: u32, surface_h: u32) -> DrawRect {
    aspect_fit(surface_w, surface_h, VIEW_ASPECT_W, VIEW_ASPECT_H)
}

/// What the picture shows, in world px: the REFERENCE picture's px
/// over the zoom — never the window's px, and never the surface's.
/// That is what makes the game static in the sense the user asked
/// for (2026-11-30: fullscreen "change[s] proportion of screen", "by
/// default it should be static"; and again the same day, on a
/// fullscreen that showed the whole level: "i see whole level,
/// inproper rendered"): the SAME world area at the SAME scale at
/// every window size, a bigger window only painting those world px
/// with bigger device px. A fullscreen on a 1920×1200 panel therefore
/// frames the picture at 1920×1080 and draws the very 640×360 world
/// px the 1280×720 window draws, three device px to the world px.
pub(crate) fn view_size(zoom: f32) -> (f32, f32) {
    (
        VIEW_REF_W as f32 / zoom,
        VIEW_REF_H as f32 / zoom,
    )
}

/// What the camera frames, in world px: the zoom's share of the
/// reference picture (the law, `view_size`) — or the WHOLE level, at
/// its own proportions, when `--world-view` was asked for (the user,
/// 2026-11-30: framing the whole world "should also be option, but
/// as parametr on run not by defaul", and that frame keeps the
/// level's shape: "whole level in its proportion not wtch changed to
/// 16:9"). The follow camera's own clamp centres an axis the view
/// covers whole, so the level sits in the middle of its frame and
/// nothing moves.
pub(crate) fn cam_view(world_view: bool, zoom: f32, world: (f32, f32)) -> (f32, f32) {
    if world_view {
        world
    } else {
        view_size(zoom)
    }
}

/// Where the game draws inside a window. The default law: the 16:9
/// picture (`draw_rect`). With `--world-view` the frame IS the
/// level's own shape — `Some((w,h))` is fitted into the surface at
/// those proportions and centered, never stretched, and no 16:9 frame
/// is imposed on it (the user, 2026-11-30: "whole level in its
/// proportion not wtch changed to 16:9"). On a panel wider than the
/// level that is all there is to it; on a narrower one the level
/// stops at the surface's edges and the margin takes the rest.
pub(crate) fn frame_rect(world: Option<(u32, u32)>, surface_w: u32, surface_h: u32) -> DrawRect {
    match world {
        Some((ww, wh)) => aspect_fit(surface_w, surface_h, ww, wh),
        None => draw_rect(surface_w, surface_h),
    }
}

/// The whole frame for a surface in one call: WHERE the game draws and
/// WHAT it shows. One entry point on purpose — the world, a title
/// card, a chapter film and a captured window can never disagree about
/// it, because they all ask this.
pub(crate) fn frame_for(
    world: Option<(u32, u32)>,
    zoom: f32,
    surface_w: u32,
    surface_h: u32,
) -> (DrawRect, (f32, f32)) {
    let view = cam_view(
        world.is_some(),
        zoom,
        world.map_or((0.0, 0.0), |(w, h)| (w as f32, h as f32)),
    );
    (frame_rect(world, surface_w, surface_h), view)
}

/// The level's px as `frame_rect` asks for them — and only when
/// `--world-view` frames the whole level at all.
pub(crate) fn whole_level(args: &Args, level: Option<&LevelAssets>) -> Option<(u32, u32)> {
    if !args.world_view {
        return None;
    }
    level.map(|l| {
        let (w, h) = world_size(l);
        (w as u32, h as u32)
    })
}


/// The picture's own key switches, as `Game` methods (structure plan
/// D8): the overlay, the backdrop and the zoom steps. The dispatch
/// that routes a `KeyAction` stays with the state that owns the
/// window; what these intents DO is the view's law, and the zoom
/// ladder is this module's. The fullscreen arm stays there on
/// purpose: it is the WINDOW's shape, and a window never moves the
/// picture (see `set_view`).
impl Game {
    // The arms keep the exact shape every `on_key` map dispatch gave
    // them: the STATE arms act on `down`, the edge arms on `fresh`.
    // The guard form would fold the two laws into one arm header.
    #[allow(clippy::collapsible_match)]
    pub(crate) fn view_key(&mut self, action: KeyAction, down: bool) {
        match action {
            KeyAction::ToggleGround => {
                if down {
                    self.app.show_ground = !self.app.show_ground;
                }
            }
            KeyAction::ToggleBackdrop => {
                if down {
                    self.app.show_bg = !self.app.show_bg;
                    log::info!("background layers: {}", if self.app.show_bg { "on" } else { "off" });
                }
            }
            KeyAction::ZoomOut => {
                if down {
                    self.app.zoom = match self.app.zoom {
                        z if z > 4.0 => 4.0,
                        z if z > 2.0 => 2.0,
                        _ => 1.0,
                    };
                    self.set_view();
                }
            }
            KeyAction::ZoomIn => {
                if down {
                    self.app.zoom = match self.app.zoom {
                        z if z < 2.0 => 2.0,
                        z if z < 4.0 => 4.0,
                        _ => 6.0,
                    };
                    self.set_view();
                }
            }
            _ => {}
        }
    }

    /// The follow camera's view for the CURRENT zoom — and for nothing
    /// else. A window resize never comes through here: what the player
    /// sees is the zoom's (see `view::view_size`), so reshaping or
    /// fullscreening the window cannot move it.
    pub(crate) fn set_view(&mut self) {
        let Some(level) = self.world.level.as_ref() else { return };
        let (ww, wh) = world_size(level);
        let (vw, vh) = cam_view(self.app.args.world_view, self.app.zoom, (ww, wh));
        if let Some(cam) = self.world.cam.as_mut() {
            cam.set_view_size(vw, vh, ww, wh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the player SEES is the zoom's, never the window's: every
    /// window size and shape shows the SAME world area at the same
    /// scale, and a bigger window only paints those world px with
    /// bigger device px (2026-11-30, the user, twice over: fullscreen
    /// "change[s] proportion of screen", "by default it should be
    /// static", and then "when i press f11 i see whole level,
    /// inproper rendered" — a fullscreen that shows MORE world is
    /// exactly the failure).
    #[test]
    fn no_window_size_shows_more_of_the_world() {
        const ZOOM: f32 = 2.0;
        let (base_w, base_h) = view_size(ZOOM);
        assert_eq!(
            (base_w, base_h),
            (640.0, 360.0),
            "the default frame shows 640x360 world px"
        );
        assert!(
            (base_w / base_h - 16.0 / 9.0).abs() < 0.01,
            "and that area is the picture's own 16:9 shape"
        );
        for (w, h) in [
            (1280, 720),
            (1920, 1080),
            (1920, 1200),
            (2560, 1440),
            (1366, 768),
            (1000, 1000),
        ] {
            // The view does not move — not by a pixel, in any direction.
            let (vw, vh) = view_size(ZOOM);
            assert_eq!(
                (vw, vh),
                (base_w, base_h),
                "{w}x{h} changed what the player sees"
            );
            // What DOES follow the window is the picture's pixels and
            // their place: a 16:10 fullscreen gets its 1920x1080 in a
            // 1920x1200 surface, three device px to the world px, and
            // the black margin the surface's shape leaves.
            let r = draw_rect(w, h);
            assert!(
                (r.width as f32 / r.height as f32 - 16.0 / 9.0).abs() < 0.01,
                "{w}x{h} framed a picture of another shape: {r:?}"
            );
            assert!(
                r.width <= w && r.height <= h,
                "{w}x{h}: the picture does not fit its window: {r:?}"
            );
            let scale = r.width as f64 / base_w as f64;
            assert!(
                scale >= 1.0 - 1e-6 && (r.height as f64 - scale * base_h as f64).abs() <= 1.0,
                "{w}x{h}: the picture's px do not scale evenly: {r:?}"
            );
        }
        // A 1920x1200 panel: the same 640x360 world px, at exactly 3×.
        let r = draw_rect(1920, 1200);
        assert_eq!((r.width, r.height, r.y), (1920, 1080, 60));
        assert_eq!(r.width, 3 * base_w as u32, "and a whole-number scale");
    }

    /// `--world-view` is the OTHER frame, and an option, never the
    /// default: it shows the whole level at once, at the level's own
    /// proportions — the level's shape is never pulled to 16:9, the
    /// margin takes the difference (the user, 2026-11-30: the whole
    /// world at once "should also be option, but as parametr on run
    /// not by defaul", "whole level in its proportion not wtch
    /// changed to 16:9").
    #[test]
    fn the_whole_level_frame_keeps_the_levels_shape() {
        let (ww, wh) = (2240u32, 700u32);
        // Off by default: the picture is the 16:9 one and the camera
        // frames the zoom's share of it.
        assert_eq!(frame_rect(None, 1280, 720), draw_rect(1280, 720));
        assert_eq!(cam_view(false, 2.0, (2240.0, 700.0)), (640.0, 360.0));
        // Asked for: the view IS the level, and the rectangle it is
        // drawn into is the level's own shape.
        assert_eq!(cam_view(true, 2.0, (2240.0, 700.0)), (2240.0, 700.0));
        let r = frame_rect(Some((ww, wh)), 1280, 720);
        assert_eq!((r.width, r.height), (1280, 400), "the level's 3.2:1 shape");
        assert_eq!((r.x, r.y), (0, 160), "and centered in the frame");
        // The scale is even on both axes — nothing is stretched — and
        // the whole level fits: world px × scale = the rectangle.
        let scale_x = r.width as f64 / f64::from(ww);
        let scale_y = r.height as f64 / f64::from(wh);
        assert!(
            (scale_x - scale_y).abs() < 1e-9,
            "the level is stretched to fit: {scale_x} vs {scale_y}"
        );
        // And it holds on any surface: the framed level stays inside
        // the picture and keeps its shape.
        for (w, h) in [(1920, 1080), (1920, 1200), (1000, 1000)] {
            let picture = draw_rect(w, h);
            let r = frame_rect(Some((ww, wh)), w, h);
            assert!(
                r.x >= picture.x
                    && r.y >= picture.y
                    && r.x + r.width <= picture.x + picture.width
                    && r.y + r.height <= picture.y + picture.height,
                "{w}x{h}: the level's frame leaves the picture: {r:?}"
            );
            let (given, asked) = (
                r.width as f64 / r.height as f64,
                f64::from(ww) / f64::from(wh),
            );
            assert!(
                (given - asked).abs() < 0.01,
                "{w}x{h}: the level's shape changed: {given} vs {asked}"
            );
        }
    }
}
