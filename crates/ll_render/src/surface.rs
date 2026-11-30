//! Window surface lifecycle: create → configure → acquire → present,
//! including the Outdated/Lost recovery path. Generic over the window
//! provider (anything convertible into `wgpu::SurfaceTarget`, e.g. a winit
//! window), so this crate never depends on a windowing library.

use wgpu::{CurrentSurfaceTexture, Surface, SurfaceConfiguration, SurfaceTarget};

use crate::camera::Camera;
use crate::error::{FrameUnavailable, RenderError};
use crate::renderer::{CLEAR_WINDOW, DrawRect, Lens, Output, Renderer, Sprite};

/// A configured surface bound to a window.
pub struct WindowBinding<'a> {
    pub(crate) surface: Surface<'a>,
    config: SurfaceConfiguration,
}

/// A frame acquired from the swapchain (ended by [`Renderer::end_frame`]).
pub struct Frame {
    surface_texture: wgpu::SurfaceTexture,
}

impl Renderer {
    /// Attach a window and choose a swapchain format. Prefers a non-sRGB
    /// format so cooked palette bytes pass through unmodified, matching the
    /// offscreen path; then rebuilds the batch pipeline for that format.
    pub async fn bind_window<'a>(
        &mut self,
        target: impl Into<SurfaceTarget<'a>>,
    ) -> Result<WindowBinding<'a>, RenderError> {
        let surface = self
            .instance
            .create_surface(target)
            .map_err(RenderError::Surface)?;
        let adapter = self
            .instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| RenderError::NoAdapter(e.to_string()))?;
        let caps = surface.get_capabilities(&adapter);
        let formats = caps.formats.clone();
        let format = formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| formats.first().copied())
            .ok_or_else(|| RenderError::SurfaceFormat("surface offers no formats".into()))?;
        let config = SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: 1,
            height: 1,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        self.set_output_format(format);
        Ok(WindowBinding { surface, config })
    }

    /// (Re)configure the surface for the current window size.
    pub fn configure(&self, binding: &mut WindowBinding<'_>, width: u32, height: u32) {
        binding.config.width = width.max(1);
        binding.config.height = height.max(1);
        binding.surface.configure(&self.device, &binding.config);
    }

    /// Acquire the next swapchain texture.
    pub fn begin_frame(&self, binding: &WindowBinding<'_>) -> Result<Frame, FrameUnavailable> {
        match binding.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture)
            | CurrentSurfaceTexture::Suboptimal(surface_texture) => Ok(Frame { surface_texture }),
            CurrentSurfaceTexture::Outdated => Err(FrameUnavailable::Outdated),
            CurrentSurfaceTexture::Lost => Err(FrameUnavailable::Lost),
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => {
                Err(FrameUnavailable::Skipped)
            }
            CurrentSurfaceTexture::Validation => {
                Err(FrameUnavailable::Skipped)
            }
        }
    }

    /// Draw one frame to an acquired swapchain image, confined to a
    /// rectangle of it (`aspect_fit`): the picture keeps ITS shape,
    /// and the surface's spare margin is cleared to black.
    pub fn draw_to_window(
        &mut self,
        frame: &Frame,
        rect: &DrawRect,
        camera: &Camera,
        sprites: &[Sprite],
    ) {
        let view = frame
            .surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let format = frame.surface_texture.texture.format();
        self.draw_to_view_at(&view, format, camera, sprites, Some(rect), CLEAR_WINDOW);
    }

    /// Draw one frame through the armor lens (see [`Renderer::draw_with_lens`])
    /// to an acquired swapchain image, confined to a rectangle of it.
    pub fn draw_to_window_with_lens(
        &mut self,
        frame: &Frame,
        rect: &DrawRect,
        camera: &Camera,
        sprites: &[Sprite],
        lens: &Lens,
    ) {
        let view = frame
            .surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let tex = &frame.surface_texture.texture;
        let out = Output::new(&view, tex.format(), tex.width(), tex.height());
        self.draw_composited(&out, camera, sprites, lens, Some(rect), CLEAR_WINDOW);
    }

    /// Present the drawn frame.
    pub fn end_frame(&self, frame: Frame) {
        self.queue.present(frame.surface_texture);
    }
}
