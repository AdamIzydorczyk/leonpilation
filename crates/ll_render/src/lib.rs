//! 2D sprite renderer for the Lew Leon engine (wgpu).
//!
//! Design (M1): every cooked PNG is uploaded as a texture with its own bind
//! group; each frame the batcher turns sprite requests into GPU instances
//! (one instanced quad per sprite) drawn through a single pipeline behind
//! an orthographic camera matrix. Flipping is baked into the instance UVs,
//! so the game-side anchor math mirrors the original exactly.
//!
//! The surface/window lifecycle lives with the caller ([`Renderer`] works
//! fully headless via offscreen [`RenderTarget`]s).

mod camera;
mod error;
mod renderer;
mod surface;

pub use camera::{Camera, CameraUniform};
pub use error::{FrameUnavailable, RenderError};
pub use renderer::{
    DrawRect, Lens, RenderTarget, Renderer, Sprite, SpriteMode, TexId, aspect_fit,
};
pub use surface::{Frame, WindowBinding};
