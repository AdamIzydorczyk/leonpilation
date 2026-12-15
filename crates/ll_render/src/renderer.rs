//! The renderer: GPU setup, texture registry, and the instanced sprite
//! batcher. One pipeline, one uniform, one bind group layout; every sprite
//! is one GPU instance, batched per texture.
//!
//! A sprite also says HOW its pixels reach the screen ([`SpriteMode`] —
//! ordinary, or only the shape's edge). That is a property of the same
//! instanced quad, not a second pass: no render target, no composite, and
//! the draw order of everything else is untouched.
//!
//! One thing does want a composite: the armor lens ([`Renderer::draw_with_lens`],
//! [`Lens`]). It draws the world into an offscreen scene first and then shows
//! it back through one silhouette, bent along the shape's edge — a fullscreen
//! second pass, its own pipeline and bindings, and nothing about the sprite
//! batch above it changes.

use std::collections::HashMap;
use std::sync::mpsc;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::camera::{Camera, CameraUniform};
use crate::error::RenderError;

/// Offscreen render/readback format: raw RGBA bytes, no sRGB transform, so
/// cooked palette values survive byte-for-byte through the pipeline.
const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

const SHADER: &str = include_str!("sprite.wgsl");
const LENS_SHADER: &str = include_str!("lens.wgsl");

/// Identifies an uploaded texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TexId(u32);

impl TexId {
    /// The first id a renderer hands out (`upload_rgba` counts from 0).
    /// A stand-in for code outside this crate that must HOLD an id
    /// without drawing with it — a test's placeholder picture, a value
    /// filled in later. It names no texture any renderer owns.
    pub const fn zero() -> Self {
        TexId(0)
    }
}

/// How a sprite's pixels reach the screen. Everything the game draws is
/// `Normal`; two states ask for more, and each is a rule about the pixels
/// rather than about the picture — see `SpriteMode::Outline` and
/// `SpriteMode::Lit`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SpriteMode {
    /// The frame's own pixels, alpha-blended.
    #[default]
    Normal,
    /// Only the pixels on the shape's edge. A pixel of the body that is
    /// surrounded by body is dropped; a body pixel with a transparent
    /// neighbour keeps its own authored colour, and the transparent
    /// pixels outside stay transparent. So the figure disappears and its
    /// outline stands, drawn from the character's own art: no outline
    /// colour is invented because none is authored anywhere.
    Outline,
    /// The frame's own pixels, kept at `strength` of their alpha: `Lit(0.5)`
    /// lays the picture 50% of the way over what already stands there, and
    /// `Lit(0.0)` draws nothing. This is how the game raises the brightness of
    /// the picture as a whole — the storm's strike lays one light-coloured
    /// frame across the whole view with its alpha drawn down (`ll_game`,
    /// `present::the_storms_light`) — and it is the only use of it. Every other
    /// sprite keeps its alpha multiplied by exactly 1.0, so no picture in the
    /// game changes.
    Lit(f32),
}

/// One sprite to draw.
#[derive(Debug, Clone, Copy)]
pub struct Sprite {
    /// Source texture.
    pub tex: TexId,
    /// Source rectangle inside the texture, px.
    pub src: [u32; 4],
    /// Destination rectangle in world coordinates, px (y down). A negative
    /// width mirrors the sprite horizontally.
    pub dst: [f32; 4],
    /// How the pixels reach the screen.
    pub mode: SpriteMode,
}

impl Sprite {
    /// Sprite placed by its anchor: `(left, top)` is where the frame's
    /// anchor point lands in the world; `anchor` is the raw anchor from
    /// the cooked sheet. A true `mirror` mirrors across the frame
    /// width, exactly like the original renderer.
    pub fn anchored(tex: TexId, src: [u32; 4], anchor: [i32; 2], left: f32, top: f32, mirror: bool) -> Self {
        let [_, _, frame_width, frame_height] = src;
        let (anchor_left, anchor_top) = (anchor[0] as f32, anchor[1] as f32);
        let (draw_left, draw_width) =
            if mirror { (left + anchor_left, -(frame_width as f32)) } else { (left - anchor_left, frame_width as f32) };
        Sprite {
            tex,
            src,
            dst: [draw_left, top - anchor_top, draw_width, frame_height as f32],
            mode: SpriteMode::Normal,
        }
    }

    /// This same sprite drawn with `mode` (see `SpriteMode`).
    pub fn with_mode(mut self, mode: SpriteMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn mode(&self) -> SpriteMode {
        self.mode
    }
}

/// The armor lens: one sprite's silhouette through which the already-drawn
/// world is shown, pulled along the shape's edge. The mask sprite's own
/// pixels are never drawn — its frame's ALPHA is the shape, and its
/// rectangle is where the lens reaches.
#[derive(Debug, Clone, Copy)]
pub struct Lens {
    /// The figure: source rectangle and world rectangle as any sprite
    /// would place them (a negative width mirrors the lens with it).
    pub mask: Sprite,
    /// How far a background sample is pulled at the shape's edge, world
    /// px. ENGINE knob: no level writes one.
    pub strength: f32,
    /// The band in from the edge that the pull reaches through, world px.
    pub band: f32,
}

/// A rectangle inside a drawing destination, in its px. The game draws
/// its picture into one of these — never the whole surface — so the
/// picture keeps ITS shape whatever shape the window has: the pass
/// runs in this rectangle (viewport + scissor) and the surface's
/// spare margin keeps only the clear colour, which for a window is
/// black (see [`aspect_fit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawRect {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

/// The largest `width:height` picture that fits in a surface, centered
/// in it: the letterbox. A surface of exactly that shape IS the whole
/// surface, bars and all; any other shape gets the margins, never a
/// stretched picture.
pub fn aspect_fit(surface_width: u32, surface_height: u32, width: u32, height: u32) -> DrawRect {
    let (room_width, room_height) = (u64::from(surface_width.max(1)), u64::from(surface_height.max(1)));
    let (ratio_width, ratio_height) = (u64::from(width.max(1)), u64::from(height.max(1)));
    let (fit_width, fit_height) = if room_width * ratio_height >= room_height * ratio_width {
        (room_height * ratio_width / ratio_height, room_height)
    } else {
        (room_width, room_width * ratio_height / ratio_width)
    };
    DrawRect {
        left: ((room_width - fit_width) / 2) as u32,
        top: ((room_height - fit_height) / 2) as u32,
        // Never an empty rectangle: a window that has no size yet
        // (a first frame before its first resize) still gets one
        // pixel to draw into, and the view maths above never divides
        // through a zero.
        width: fit_width.max(1) as u32,
        height: fit_height.max(1) as u32,
    }
}

/// What an offscreen target starts as: nothing, so a composed image
/// keeps its alpha (the cooked art and the readbacks depend on it).
const CLEAR_OFFSCREEN: wgpu::Color = wgpu::Color::TRANSPARENT;

/// What a window starts as: black. A `--shot` of a letterboxed window
/// reads the whole surface, so the margins are part of the picture.
pub(crate) const CLEAR_WINDOW: wgpu::Color = wgpu::Color::BLACK;

/// One drawing destination bundled — a swapchain image or a target — as
/// the passes below need it: the view, its format, its pixel size.
pub(crate) struct Output<'a> {
    view: &'a wgpu::TextureView,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
}

impl<'a> Output<'a> {
    pub(crate) fn new(view: &'a wgpu::TextureView, format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        Self { view, format, width, height }
    }
}

/// An offscreen render target you can draw into and read back.
pub struct RenderTarget {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SpriteInstance {
    pos: [f32; 2],
    size: [f32; 2],
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    /// `x` is the draw mode (0 = normal or lit, 1 = outline); `y` is the
    /// alpha this sprite is asked to keep — 1.0 for every sprite the game
    /// draws as itself, and the drawn-down strength of `SpriteMode::Lit`.
    /// The rest is unused padding kept so the instance stays a whole
    /// number of 16-byte steps.
    attrs: [f32; 4],
}

/// WGSL `struct LensUniform` — where the lens figure stands and how hard
/// it bends, in one 64-byte block.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LensUniform {
    src: [f32; 4],
    mask_left_top: [f32; 2],
    mask_width_height: [f32; 2],
    texture_size: [f32; 2],
    strength: f32,
    band: f32,
    _pad: [f32; 4],
}

/// Where THE PICTURE stands inside a destination: its origin in the
/// destination's px, and the picture's px per world px. Without a
/// rectangle the picture is the whole destination; with one
/// ([`aspect_fit`]) it is that rectangle, and the world's px are the
/// rectangle's px over the view — never the whole surface's, which is
/// what would stretch the game on a window of another shape.
fn picture_map(out: &Output<'_>, rect: Option<&DrawRect>) -> (f32, f32, f32, f32) {
    let (left, top, width, height) =
        rect.map_or((0, 0, out.width, out.height), |rect| (rect.left, rect.top, rect.width, rect.height));
    (left as f32, top as f32, width.max(1) as f32, height.max(1) as f32)
}

/// Where a [`Lens`]'s mask rectangle stands in a destination: the world
/// rectangle in its pixels, seen through `camera`. Signed widths are
/// kept — the shape of a mirrored figure mirrors with it, because the
/// mask uv runs backwards along with the rectangle it maps into.
fn lens_rect_pixels(camera: &Camera, picture: (f32, f32, f32, f32), dst: [f32; 4]) -> ([f32; 2], [f32; 2]) {
    let (origin_left, origin_top, picture_width, picture_height) = picture;
    let (scale_across, scale_down) = (picture_width / camera.view_width, picture_height / camera.view_height);
    (
        [origin_left + (dst[0] - camera.left) * scale_across, origin_top + (dst[1] - camera.top) * scale_down],
        [dst[2] * scale_across, dst[3] * scale_down],
    )
}

struct TextureEntry {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
    bind_group: wgpu::BindGroup,
}

/// Unit quad, triangle-strip; the corner doubles as the UV.
const QUAD: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];

pub struct Renderer {
    pub(crate) instance: wgpu::Instance,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    /// Batch pipelines, one per output color format: the window
    /// swapchain and offscreen targets have different formats, and a
    /// render pass only accepts a pipeline compiled for its own.
    pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    pipeline_layout: wgpu::PipelineLayout,
    bind_layout: wgpu::BindGroupLayout,
    /// The lens composite: its own pipeline per format, bindings, and
    /// uniform — one fullscreen pass, one figure, kept apart from the
    /// batch so nothing in the batch pays for it.
    lens_pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    lens_bind_layout: wgpu::BindGroupLayout,
    lens_uniform_buffer: wgpu::Buffer,
    /// The world of one frame while the armor lens runs: the scene it
    /// bends. Rebuilt whenever the output changes size.
    lens_scene: Option<RenderTarget>,
    sampler: wgpu::Sampler,
    quad_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    textures: Vec<TextureEntry>,
}

impl Renderer {
    /// Create instance/adapter/device. Needs no window; errors only when no
    /// GPU backend is usable.
    // The whole GPU boot in one constructor — instance, adapter, device,
    // pipelines, samplers, the quad and its uniforms. It opens before any
    // window exists and carries no game knowledge, which is the crate
    // boundary (docs/architecture.md, "Four crates, and what crosses their
    // boundaries").
    #[allow(clippy::too_many_lines)]
    pub async fn new() -> Result<Self, RenderError> {
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: None,
                ..Default::default()
            })
            .await
            .map_err(|error| RenderError::NoAdapter(error.to_string()))?;
        log::info!("ll_render adapter: {:?}", adapter.get_info());
        // Request the adapter's best limits: a desktop GPU gives us large
        // textures (the 2240px ZARIA plan layers exceed the downlevel
        // 2048 cap) and never fails validation for our feature set.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("ll_render"),
                required_features: wgpu::Features::empty(),
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await
            .map_err(RenderError::Device)?;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sprite.wgsl"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sprite-bindings"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<CameraUniform>() as u64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sprite-layout"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let pipeline = Self::create_pipeline(&device, &pipeline_layout, &shader, OFFSCREEN_FORMAT);
        let pipelines = HashMap::from([(OFFSCREEN_FORMAT, pipeline)]);

        let lens_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lens.wgsl"),
            source: wgpu::ShaderSource::Wgsl(LENS_SHADER.into()),
        });
        let lens_bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lens-bindings"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<LensUniform>() as u64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let lens_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lens-layout"),
            bind_group_layouts: &[Some(&lens_bind_layout)],
            immediate_size: 0,
        });
        let lens_pipeline = Self::create_lens_pipeline(&device, &lens_pipeline_layout, &lens_shader, OFFSCREEN_FORMAT);
        let lens_pipelines = HashMap::from([(OFFSCREEN_FORMAT, lens_pipeline)]);
        let lens_uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lens-uniform"),
            size: std::mem::size_of::<LensUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let quad_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quad"),
            contents: bytemuck::cast_slice(&QUAD),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera-uniform"),
            size: std::mem::size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Ok(Self {
            instance,
            device,
            queue,
            pipelines,
            pipeline_layout,
            bind_layout,
            lens_pipelines,
            lens_bind_layout,
            lens_uniform_buffer,
            lens_scene: None,
            sampler,
            quad_buffer,
            uniform_buffer,
            textures: Vec::new(),
        })
    }

    fn create_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sprite-batch"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                        }],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<SpriteInstance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                shader_location: 1,
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 0,
                            },
                            wgpu::VertexAttribute {
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 8,
                            },
                            wgpu::VertexAttribute {
                                shader_location: 3,
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 16,
                            },
                            wgpu::VertexAttribute {
                                shader_location: 4,
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 24,
                            },
                            wgpu::VertexAttribute {
                                shader_location: 5,
                                format: wgpu::VertexFormat::Float32x4,
                                offset: 32,
                            },
                        ],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// The lens composite pipeline: a fullscreen triangle, no vertex
    /// buffers, no blending — it re-writes every pixel it covers, the
    /// world exactly itself outside the shape and bent inside it.
    fn create_lens_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lens-composite"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_full"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_lens"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Warm the batch pipeline for an output format (e.g. the swapchain
    /// format of a window surface). Pipelines for each format coexist:
    /// window and offscreen draws interleave freely.
    pub fn set_output_format(&mut self, format: wgpu::TextureFormat) {
        self.pipeline_for(format);
    }

    fn pipeline_for(&mut self, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        self.pipelines.entry(format).or_insert_with(|| {
            let shader = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("sprite.wgsl"),
                source: wgpu::ShaderSource::Wgsl(SHADER.into()),
            });
            Self::create_pipeline(&self.device, &self.pipeline_layout, &shader, format)
        })
    }

    fn lens_pipeline_for(&mut self, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        self.lens_pipelines.entry(format).or_insert_with(|| {
            let shader = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("lens.wgsl"),
                source: wgpu::ShaderSource::Wgsl(LENS_SHADER.into()),
            });
            let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("lens-layout"),
                bind_group_layouts: &[Some(&self.lens_bind_layout)],
                immediate_size: 0,
            });
            Self::create_lens_pipeline(&self.device, &layout, &shader, format)
        })
    }

    /// Upload an RGBA8 image; returns the id used by [`Sprite`].
    pub fn upload_rgba(&mut self, label: &str, width: u32, height: u32, rgba: &[u8]) -> TexId {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OFFSCREEN_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: None },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.bind_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        self.textures.push(TextureEntry { _texture: texture, view, width, height, bind_group });
        TexId(self.textures.len() as u32 - 1)
    }

    /// Rewrite an already-uploaded image's pixels at its own size. A film
    /// presents hundreds of frames through the same rectangle: uploading
    /// each one as new would keep hundreds of textures for a single
    /// picture, so the cutscene player reuses one.
    pub fn update_rgba(&mut self, tex: TexId, rgba: &[u8]) {
        let entry = &self.textures[tex.0 as usize];
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &entry._texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(entry.width * 4), rows_per_image: None },
            wgpu::Extent3d { width: entry.width, height: entry.height, depth_or_array_layers: 1 },
        );
    }

    /// The longest side this device will make a 2D texture. A whole-world
    /// picture wider than this is drawn as tiles and stitched (the
    /// `--shot` path in `ll_game::harness`); the number is the device's
    /// own — the renderer asks each adapter for its best limits — not a
    /// choice of this crate's.
    pub fn max_texture_side(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d
    }

    pub fn create_render_target(&self, label: &str, width: u32, height: u32) -> RenderTarget {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OFFSCREEN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                // So a target can also be what a later pass reads — the
                // lens bends the scene it was just shown.
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        RenderTarget { texture, view, width, height }
    }

    /// Draw one frame into `target`, clearing it first. Sprites are drawn
    /// in the given order (later = on top), batched per texture.
    pub fn draw(&mut self, target: &RenderTarget, camera: &Camera, sprites: &[Sprite]) {
        self.draw_to_view(&target.view, target.texture.format(), camera, sprites);
    }

    /// Draw one frame into a rectangle of an offscreen target the way a
    /// WINDOW does: the whole target is cleared to black first, so the
    /// margin outside the rectangle is part of the picture. That is the
    /// only difference from [`Renderer::draw`], and it is what makes a
    /// letterboxed window verifiable from a readback.
    pub fn draw_window_into(&mut self, target: &RenderTarget, rect: &DrawRect, camera: &Camera, sprites: &[Sprite]) {
        self.draw_to_view_at(&target.view, target.texture.format(), camera, sprites, Some(rect), CLEAR_WINDOW);
    }

    /// The armor lens through the same window frame (see
    /// [`Renderer::draw_window_into`]).
    pub fn draw_window_into_with_lens(
        &mut self,
        target: &RenderTarget,
        rect: &DrawRect,
        camera: &Camera,
        sprites: &[Sprite],
        lens: &Lens,
    ) {
        let out = Output::new(&target.view, target.texture.format(), target.width, target.height);
        self.draw_composited(&out, camera, sprites, lens, Some(rect), CLEAR_WINDOW);
    }

    /// Batch sprites by texture WITHOUT losing the game's draw order:
    /// each texture's batch runs where that sheet first appears in the
    /// list, so "later = on top" holds across batches too, not just
    /// inside one. (Sorting by texture id instead let e.g. ladder art
    /// batch after the lion and paint over him.)
    fn batch_order(sprites: &[Sprite]) -> Vec<usize> {
        let mut first: HashMap<TexId, usize> = HashMap::new();
        for (position, sprite) in sprites.iter().enumerate() {
            first.entry(sprite.tex).or_insert(position);
        }
        let mut order: Vec<usize> = (0..sprites.len()).collect();
        order.sort_by_key(|&position| (first[&sprites[position].tex], position));
        order
    }

    /// Draw one frame into an arbitrary view (offscreen or swapchain
    /// image); `format` must be that view's texture format.
    pub fn draw_to_view(
        &mut self,
        view: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        camera: &Camera,
        sprites: &[Sprite],
    ) {
        self.sprite_pass(view, format, camera, &self.batched(sprites), None, CLEAR_OFFSCREEN);
    }

    /// The same, run inside `rect` when one is given: the pass'
    /// viewport and scissor are that rectangle, so the picture lands
    /// there at its own shape and the rest of the view is only what
    /// `clear` left behind. This is how a window draws: the game's
    /// picture keeps ITS shape, and the window's spare margin is
    /// black (`CLEAR_WINDOW`).
    pub(crate) fn draw_to_view_at(
        &mut self,
        view: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        camera: &Camera,
        sprites: &[Sprite],
        rect: Option<&DrawRect>,
        clear: wgpu::Color,
    ) {
        self.sprite_pass(view, format, camera, &self.batched(sprites), rect, clear);
    }

    /// Draw one frame through the armor lens: the world first as itself,
    /// into a scene target kept here, then shown back through the figure —
    /// its silhouette clear of itself, the world behind it visible, and
    /// pulled along the shape's edge. Everything in `sprites` is the world
    /// the lens bends (the mask sprite is NOT among them: it is the
    /// shape, not a picture). The final `view` is fully rewritten.
    pub fn draw_with_lens(&mut self, target: &RenderTarget, camera: &Camera, sprites: &[Sprite], lens: &Lens) {
        self.draw_composited(
            &Output { view: &target.view, format: target.texture.format(), width: target.width, height: target.height },
            camera,
            sprites,
            lens,
            None,
            CLEAR_OFFSCREEN,
        );
    }

    pub(crate) fn draw_composited(
        &mut self,
        out: &Output<'_>,
        camera: &Camera,
        sprites: &[Sprite],
        lens: &Lens,
        rect: Option<&DrawRect>,
        clear: wgpu::Color,
    ) {
        let batched = self.batched(sprites);
        // The scene target is the size of the destination, and the world
        // pass runs in the same rectangle inside it: the composite then
        // samples it by absolute pixel, so the two line up exactly and
        // the bars stay bars.
        let (width, height) = (out.width, out.height);
        let scene_view = self.ensure_lens_scene_view(width, height);
        self.sprite_pass(&scene_view, OFFSCREEN_FORMAT, camera, &batched, rect, CLEAR_OFFSCREEN);
        self.lens_pass(out, camera, lens, &scene_view, rect, clear);
    }

    fn ensure_lens_scene_view(&mut self, width: u32, height: u32) -> wgpu::TextureView {
        if let Some(existing) = self.lens_scene.as_ref()
            && existing.width == width
            && existing.height == height
        {
            return existing.view.clone();
        }
        let fresh = self.create_render_target("lens-scene", width, height);
        self.lens_scene.insert(fresh).view.clone()
    }

    /// The composite itself: one fullscreen triangle, the scene to bend,
    /// and the figure's frame as the mask.
    fn lens_pass(
        &mut self,
        out: &Output<'_>,
        camera: &Camera,
        lens: &Lens,
        scene_view: &wgpu::TextureView,
        rect: Option<&DrawRect>,
        clear: wgpu::Color,
    ) {
        let picture = picture_map(out, rect);
        let (mask_left_top, mask_width_height) = lens_rect_pixels(camera, picture, lens.mask.dst);
        let entry = &self.textures[lens.mask.tex.0 as usize];
        let [source_left, source_top, source_width, source_height] = lens.mask.src;
        // The knobs are world px; the picture speaks its own px.
        let zoom = picture.2 / camera.view_width;
        let uniform = LensUniform {
            src: [
                source_left as f32,
                source_top as f32,
                (source_left + source_width) as f32,
                (source_top + source_height) as f32,
            ],
            mask_left_top,
            mask_width_height,
            texture_size: [entry.width as f32, entry.height as f32],
            strength: lens.strength * zoom,
            band: lens.band * zoom,
            _pad: [0.0; 4],
        };
        self.queue.write_buffer(&self.lens_uniform_buffer, 0, bytemuck::bytes_of(&uniform));
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lens-frame"),
            layout: &self.lens_bind_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.lens_uniform_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(scene_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&entry.view) },
            ],
        });
        let pipeline = self.lens_pipeline_for(out.format).clone();

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("lens") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lens-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            if let Some(rect) = rect {
                pass.set_scissor_rect(rect.left, rect.top, rect.width, rect.height);
                pass.set_viewport(rect.left as f32, rect.top as f32, rect.width as f32, rect.height as f32, 0.0, 1.0);
            }
            pass.draw(0..3, 0..1);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    fn batched(&self, sprites: &[Sprite]) -> Vec<(TexId, SpriteInstance)> {
        let order = Self::batch_order(sprites);
        let mut batched: Vec<(TexId, SpriteInstance)> = Vec::with_capacity(sprites.len());
        for &position in &order {
            let sprite = &sprites[position];
            let entry = &self.textures[sprite.tex.0 as usize];
            let [source_left, source_top, source_width, source_height] = sprite.src.map(|value| value as f32);
            let (texture_width, texture_height) = (entry.width as f32, entry.height as f32);
            // A negative dst width mirrors the sprite: the UV interpolation
            // runs backwards with it automatically, no extra swap needed.
            let [draw_left, draw_top, draw_width, draw_height] = sprite.dst;
            batched.push((
                sprite.tex,
                SpriteInstance {
                    pos: [draw_left, draw_top],
                    size: [draw_width, draw_height],
                    uv_min: [source_left / texture_width, source_top / texture_height],
                    uv_max: [
                        (source_left + source_width) / texture_width,
                        (source_top + source_height) / texture_height,
                    ],
                    attrs: {
                        // The mode, and how much of this sprite's own alpha it
                        // keeps. Only `Lit` asks for less than all of it.
                        let (kind, keep) = match sprite.mode {
                            SpriteMode::Normal => (0.0, 1.0),
                            SpriteMode::Outline => (1.0, 1.0),
                            SpriteMode::Lit(strength) => (0.0, strength),
                        };
                        [kind, keep, 0.0, 0.0]
                    },
                },
            ));
        }
        batched
    }

    /// Run one batch: camera uniform, one clear, one draw call per
    /// contiguous run of same-texture sprites.
    fn sprite_pass(
        &mut self,
        view: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        camera: &Camera,
        batched: &[(TexId, SpriteInstance)],
        rect: Option<&DrawRect>,
        clear: wgpu::Color,
    ) {
        let instances: Vec<SpriteInstance> = batched.iter().map(|(_, inst)| *inst).collect();

        if !instances.is_empty() {
            self.queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&camera.uniform()));
        }

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sprite-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(rect) = rect {
                pass.set_scissor_rect(rect.left, rect.top, rect.width, rect.height);
                pass.set_viewport(rect.left as f32, rect.top as f32, rect.width as f32, rect.height as f32, 0.0, 1.0);
            }
            if !instances.is_empty() {
                let instance_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sprite-instances"),
                    contents: bytemuck::cast_slice(&instances),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                pass.set_pipeline(self.pipeline_for(format));
                pass.set_vertex_buffer(0, self.quad_buffer.slice(..));
                pass.set_vertex_buffer(1, instance_buffer.slice(..));
                // One draw call per contiguous run of same-texture sprites.
                let mut start = 0usize;
                while start < batched.len() {
                    let tex = batched[start].0;
                    let mut end = start + 1;
                    while end < batched.len() && batched[end].0 == tex {
                        end += 1;
                    }
                    pass.set_bind_group(0, &self.textures[tex.0 as usize].bind_group, &[]);
                    pass.draw(0..4, start as u32..end as u32);
                    start = end;
                }
            }
        }
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    /// Read back a render target as unpadded RGBA8 (test/debug utility).
    pub fn read_rgba(&self, target: &RenderTarget) -> Result<Vec<u8>, RenderError> {
        let row_bytes = target.width * 4;
        let stride = row_bytes.next_multiple_of(256);
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(stride * target.height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: None },
            },
            wgpu::Extent3d { width: target.width, height: target.height, depth_or_array_layers: 1 },
        );
        self.queue.submit(std::iter::once(encoder.finish()));

        let (tx, rx) = mpsc::channel();
        staging.slice(..).map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|_| RenderError::Readback("channel closed".into()))?
            .map_err(|error| RenderError::Readback(error.to_string()))?;
        let mapped = staging.get_mapped_range(..).map_err(|error| RenderError::Readback(error.to_string()))?;
        let mut out = Vec::with_capacity((row_bytes * target.height) as usize);
        for row_index in 0..target.height {
            let row = &mapped[(row_index * stride) as usize..(row_index * stride + row_bytes) as usize];
            out.extend_from_slice(row);
        }
        drop(mapped);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture's shape is the game's, not the window's: a pass
    /// confined to a `DrawRect` draws ONLY inside it — the picture
    /// keeps its shape at its own scale, and the margin keeps the
    /// clear colour. This is the viewport/scissor path a window
    /// draws through, checked against a target and a readback.
    #[test]
    fn a_letterboxed_pass_draws_only_inside_its_rectangle() {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            eprintln!("skip: no GPU adapter");
            return;
        };
        const IMAGE_WIDTH: u32 = 64;
        const IMAGE_HEIGHT: u32 = 48;
        let target = renderer.create_render_target("letterbox-test", IMAGE_WIDTH, IMAGE_HEIGHT);
        let tex = renderer.upload_rgba("white-px", 1, 1, &[255, 255, 255, 255]);
        let rect = aspect_fit(IMAGE_WIDTH, IMAGE_HEIGHT, 16, 9);
        assert_eq!((rect.width, rect.height), (64, 36));
        assert_eq!((rect.left, rect.top), (0, 6));

        // A camera for the PICTURE, exactly as the game builds one:
        // the view is the rectangle's shape, so a sprite covering the
        // view must fill the rectangle and stop dead at its edges.
        let (view_width, view_height) = (rect.width as f32, rect.height as f32);
        let camera = Camera::new(0.0, 0.0, view_width, view_height);
        let fill =
            Sprite { tex, src: [0, 0, 1, 1], dst: [0.0, 0.0, view_width, view_height], mode: SpriteMode::Normal };
        renderer.draw_to_view_at(&target.view, target.texture.format(), &camera, &[fill], Some(&rect), CLEAR_OFFSCREEN);

        let rgba = renderer.read_rgba(&target).unwrap();
        let solid = |column: u32, row: u32| {
            let pixel_index = ((row * IMAGE_WIDTH + column) as usize) * 4;
            rgba[pixel_index] == 255 && rgba[pixel_index + 3] == 255
        };
        assert!(solid(1, rect.top + 1), "inside the rect: the picture");
        assert!(solid(IMAGE_WIDTH / 2, rect.top + rect.height / 2), "the middle of it too");
        assert!(!solid(IMAGE_WIDTH / 2, 1), "above the rect: only the clear colour");
        assert!(!solid(IMAGE_WIDTH / 2, IMAGE_HEIGHT - 2), "and below it");
    }

    /// A LIT SPRITE RAISES WHAT IS ALREADY ON THE SCREEN, and only it. This is
    /// the whole mechanism behind the sky brightening at one of the level's
    /// lightnings (`ll_game::present::the_storms_light`): one frame across the
    /// view, kept at a drawn-down fraction of its own alpha. What is pinned is
    /// that the fraction does what it says — 1.0 is the frame at full, 0.0 is
    /// the screen untouched, and half is between them — and that a `Normal`
    /// sprite still keeps all of its alpha, so no other picture moved.
    #[test]
    fn a_lit_sprite_raises_the_picture_by_the_strength_it_is_given() {
        let Ok(mut renderer) = pollster::block_on(Renderer::new()) else {
            eprintln!("skip: no GPU adapter");
            return;
        };
        const WIDTH: u32 = 16;
        const HEIGHT: u32 = 16;
        let target = renderer.create_render_target("lit-test", WIDTH, HEIGHT);
        let format = target.texture.format();
        let white = renderer.upload_rgba("white-px", 1, 1, &[255, 255, 255, 255]);
        let (view_width, view_height) = (f32::from(WIDTH as u16), f32::from(HEIGHT as u16));
        let camera = Camera::new(0.0, 0.0, view_width, view_height);
        let across_the_view = |strength: f32| Sprite {
            tex: white,
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, view_width, view_height],
            mode: SpriteMode::Lit(strength),
        };
        let the_middle = |renderer: &Renderer| {
            let rgba = renderer.read_rgba(&target).unwrap();
            let at = usize::try_from((HEIGHT / 2) * WIDTH + WIDTH / 2).unwrap() * 4;
            u32::from(rgba[at])
        };

        renderer.draw_to_view_at(&target.view, format, &camera, &[], None, CLEAR_WINDOW);
        assert_eq!(the_middle(&renderer), 0, "the window starts black, and nothing has been drawn");
        renderer.draw_to_view_at(&target.view, format, &camera, &[across_the_view(0.0)], None, CLEAR_WINDOW);
        assert_eq!(the_middle(&renderer), 0, "and a lit frame asked for nothing changes nothing");
        renderer.draw_to_view_at(&target.view, format, &camera, &[across_the_view(0.5)], None, CLEAR_WINDOW);
        let half = the_middle(&renderer);
        assert!((96..=192).contains(&half), "half the strength is halfway up the screen, was {half}");
        renderer.draw_to_view_at(&target.view, format, &camera, &[across_the_view(1.0)], None, CLEAR_WINDOW);
        assert_eq!(the_middle(&renderer), 255, "and full strength at the strike is a white screen");

        // The same frame drawn as itself: every sprite the game draws keeps all
        // of its alpha, whatever this mode can do.
        renderer.draw_to_view_at(&target.view, format, &camera, &[], None, CLEAR_WINDOW);
        let itself = Sprite {
            tex: white,
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, view_width, view_height],
            mode: SpriteMode::Normal,
        };
        renderer.draw_to_view_at(&target.view, format, &camera, &[itself], None, CLEAR_WINDOW);
        assert_eq!(the_middle(&renderer), 255, "a normal sprite is undimmed");
    }

    /// The fit itself: the largest centered rectangle of the picture's
    /// shape, never a stretched one.
    #[test]
    fn a_16_9_surface_gets_the_whole_of_it() {
        let fit = aspect_fit(1280, 720, 16, 9);
        assert_eq!((fit.left, fit.top, fit.width, fit.height), (0, 0, 1280, 720));
    }

    #[test]
    fn a_taller_window_gets_black_bars_top_and_bottom() {
        let fit = aspect_fit(1000, 1000, 16, 9);
        assert_eq!((fit.width, fit.height), (1000, 562));
        assert_eq!((fit.left, fit.top), (0, 219));
    }

    #[test]
    fn a_wider_window_gets_black_bars_left_and_right() {
        let fit = aspect_fit(1920, 900, 16, 9);
        assert_eq!((fit.width, fit.height), (1600, 900));
        assert_eq!((fit.left, fit.top), (160, 0));
    }

    #[test]
    fn no_surface_shape_stretches_the_picture() {
        for (surface_width, surface_height) in [(1920, 1080), (1920, 1200), (1366, 768), (800, 600), (640, 480)] {
            let fit = aspect_fit(surface_width, surface_height, 16, 9);
            assert!(
                fit.width <= surface_width && fit.height <= surface_height,
                "{surface_width}x{surface_height} -> {fit:?}"
            );
            let given = f64::from(fit.width) / f64::from(fit.height);
            assert!((given - 16.0 / 9.0).abs() < 0.01, "{surface_width}x{surface_height} -> {fit:?}");
        }
    }

    /// Where the lens rectangle lands in target pixels, at any zoom and
    /// camera corner — and a mirrored figure (negative width) keeps its
    /// sign: the mask uv has to run backwards with it, not flip.
    #[test]
    fn the_lens_rect_follows_the_camera_and_the_mirror() {
        let camera = Camera::new(100.0, 50.0, 640.0, 360.0);
        let (figure_place, figure_size) =
            lens_rect_pixels(&camera, (0.0, 0.0, 1280.0, 720.0), [120.0, 60.0, -30.0, 50.0]);
        assert_eq!(figure_place, [40.0, 20.0], "world (120,60) is target (40,20) at 2×");
        assert_eq!(figure_size, [-60.0, 100.0], "the mirror is kept");
    }

    /// A letterboxed window moves the lens with the PICTURE, not with
    /// the surface: the figure stands inside the rectangle at the
    /// rectangle's scale, so the hole in the world lines up with the
    /// world that was drawn there instead of drifting to a corner.
    #[test]
    fn the_lens_stands_in_the_letterboxed_picture_not_the_surface() {
        let camera = Camera::new(100.0, 50.0, 800.0, 450.0);
        let fit = aspect_fit(1920, 1200, 16, 9);
        assert_eq!((fit.left, fit.top, fit.width, fit.height), (0, 60, 1920, 1080));
        let (figure_place, figure_size) = lens_rect_pixels(&camera, picture_map_of(&fit), [500.0, 300.0, 40.0, 60.0]);
        // (500-100)/800 of the picture's width, inside the rect.
        let near = |got: f32, want: f32| (got - want).abs() < 0.001;
        assert!(
            near(figure_place[0], 960.0) && near(figure_place[1], 660.0),
            "the figure sits inside the bars: {figure_place:?}"
        );
        assert!(
            near(figure_size[0], 96.0) && near(figure_size[1], 144.0),
            "at the picture's scale (2.4×): {figure_size:?}"
        );
    }

    /// The lens' view of a rectangle, as `lens_pass` builds it from an
    /// `Output` — spelled out here so the test does not need a GPU.
    fn picture_map_of(rect: &DrawRect) -> (f32, f32, f32, f32) {
        (rect.left as f32, rect.top as f32, rect.width as f32, rect.height as f32)
    }

    /// The whole law of the lens, drawn for real: outside the shape the
    /// picture is byte-for-byte the world; inside, the world SHOWS (the
    /// figure is clear of itself); at the middle it shows undisturbed;
    /// and at the edge it is pulled — the sample at the edge came from
    /// deeper inside the shape, which is what reads as stretch along it.
    #[test]
    fn the_lens_shows_the_world_through_the_shape_and_bends_it_at_the_edge() {
        let mut renderer = pollster::block_on(Renderer::new()).expect("this test draws on a GPU");
        let (width, height) = (64u32, 64u32);
        // A world that names its own column and row, so a moved sample
        // and its direction are both readable in the pixels.
        let pattern: Vec<u8> =
            (0..height).flat_map(|row| (0..width).flat_map(move |column| [column as u8, row as u8, 0, 255])).collect();
        let pat = renderer.upload_rgba("pattern", width, height, &pattern);
        // The figure: a block of pure alpha — colours mean nothing to a
        // lens, and a square keeps this law exact to the pixel.
        let (mask_width, mask_height) = (20u32, 20u32);
        let block: Vec<u8> = (0..mask_width * mask_height).flat_map(|_| [0u8, 0, 0, 255]).collect();
        let mask = renderer.upload_rgba("block", mask_width, mask_height, &block);

        let camera = Camera::new(0.0, 0.0, width as f32, height as f32);
        let world = [Sprite::anchored(pat, [0, 0, width, height], [0, 0], 0.0, 0.0, false)];
        let plain = renderer.create_render_target("plain", width, height);
        let through = renderer.create_render_target("through", width, height);
        renderer.draw(&plain, &camera, &world);
        let lens = Lens {
            mask: Sprite::anchored(mask, [0, 0, mask_width, mask_height], [0, 0], 22.0, 22.0, false),
            strength: 6.0,
            band: 8.0,
        };
        renderer.draw_with_lens(&through, &camera, &world, &lens);

        let plain_pixels = renderer.read_rgba(&plain).expect("the plain world");
        let lens_pixels = renderer.read_rgba(&through).expect("the world through the lens");
        let at = |pixels: &[u8], column: u32, row: u32| {
            (pixels[((row * width + column) * 4) as usize], pixels[((row * width + column) * 4 + 1) as usize])
        };
        for (column, row) in [(0, 0), (63, 0), (0, 63), (63, 63), (5, 32), (40, 4)] {
            assert_eq!(
                at(&plain_pixels, column, row),
                at(&lens_pixels, column, row),
                "outside the shape at ({column},{row})"
            );
        }
        assert_eq!(at(&lens_pixels, 32, 32), (32, 32), "the middle shows the world itself");
        assert_eq!(at(&lens_pixels, 32, 31), (32, 31), "and keeps showing it, undisturbed");
        // The block's top edge stands at row=22; one pixel in, the picture
        // is the world from six pixels deeper — pulled in along the edge.
        assert_eq!(at(&lens_pixels, 32, 23), (32, 29), "the edge shows what was deeper in");
    }

    fn sprite(tex: u32) -> Sprite {
        Sprite { tex: TexId(tex), src: [0, 0, 1, 1], dst: [0.0, 0.0, 1.0, 1.0], mode: SpriteMode::Normal }
    }

    #[test]
    fn batches_keep_the_draw_order_across_textures() {
        // Lion (tex 9) pushed last must batch LAST even though its
        // texture id is the smallest — batches sit where each sheet
        // first appears.
        let sprites = [sprite(3), sprite(9), sprite(3), sprite(5), sprite(9)];
        let order = Renderer::batch_order(&sprites);
        assert_eq!(order, vec![0, 2, 1, 4, 3]);
    }
}
