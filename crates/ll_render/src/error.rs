#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("no suitable GPU adapter: {0}")]
    NoAdapter(String),
    #[error("device request failed: {0}")]
    Device(#[source] wgpu::RequestDeviceError),
    #[error("surface creation failed: {0}")]
    Surface(#[source] wgpu::CreateSurfaceError),
    #[error("no usable surface format: {0}")]
    SurfaceFormat(String),
    #[error("texture readback failed: {0}")]
    Readback(String),
}

/// The swapchain could not yield a frame right now; the action depends on
/// the variant (reconfigure, recreate the surface, or simply skip).
#[derive(Debug, Clone, Copy)]
pub enum FrameUnavailable {
    /// Surface config is stale — call `Renderer::configure` again.
    Outdated,
    /// Surface was lost — recreate it via `Renderer::bind_window`.
    Lost,
    /// Nothing to draw this moment (minimized, timeout).
    Skipped,
}
