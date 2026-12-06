//! Orthographic camera: maps world pixels (y down, origin at the world's
//! top-left) into clip space for the current viewport.

use glam::{Mat4, Vec3};

/// A viewport into the world, in world pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Top-left corner of the visible area, world pixels.
    pub left: f32,
    pub top: f32,
    /// Visible extent in world pixels. Setting these to a fraction of the
    /// screen size zooms in (nearest filtering keeps pixel art crisp).
    pub view_width: f32,
    pub view_height: f32,
}

impl Camera {
    pub fn new(left: f32, top: f32, view_width: f32, view_height: f32) -> Self {
        Self { left, top, view_width, view_height }
    }

    /// Clamp the camera so the visible area stays inside a world of the
    /// given size (when the view is smaller than the world).
    pub fn clamp_to_world(&mut self, world_width: f32, world_height: f32) {
        self.left = self.left.clamp(0.0, (world_width - self.view_width).max(0.0));
        self.top = self.top.clamp(0.0, (world_height - self.view_height).max(0.0));
    }

    /// Column-major world→clip matrix, the view the uniform carries.
    /// Y flips (world y-down → clip y-up).
    pub fn uniform(&self) -> CameraUniform {
        let world_to_clip = Mat4::from_translation(Vec3::new(-1.0, 1.0, 0.0))
            * Mat4::from_scale(Vec3::new(2.0 / self.view_width, -2.0 / self.view_height, 1.0))
            * Mat4::from_translation(Vec3::new(-self.left, -self.top, 0.0));
        CameraUniform { view: world_to_clip.to_cols_array_2d() }
    }
}

/// WGSL `struct CameraUniform`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    pub view: [[f32; 4]; 4],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_world_corners_to_clip_corners() {
        let camera = Camera::new(0.0, 0.0, 100.0, 50.0);
        let matrix = Mat4::from_cols_array_2d(&camera.uniform().view);
        let top_left = matrix.project_point3(Vec3::new(0.0, 0.0, 0.0));
        let bottom_right = matrix.project_point3(Vec3::new(100.0, 50.0, 0.0));
        assert_eq!(top_left, Vec3::new(-1.0, 1.0, 0.0));
        assert_eq!(bottom_right, Vec3::new(1.0, -1.0, 0.0));
    }

    #[test]
    fn world_scrolls_left_moves_world_right_on_screen() {
        let camera = Camera::new(10.0, 0.0, 100.0, 50.0);
        let matrix = Mat4::from_cols_array_2d(&camera.uniform().view);
        // x=10 is the new left edge → clip -1.
        let point = matrix.project_point3(Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(point.x, -1.0);
        assert_eq!(point.y, 1.0);
    }
}
