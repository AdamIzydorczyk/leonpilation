//! The renderer: GPU setup, texture registry, and the instanced sprite
//! batcher. One pipeline, one uniform, one bind group layout; every sprite
//! is one GPU instance, batched per texture.
//!
//! A sprite also says HOW its pixels reach the screen ([`SpriteMode`] —
//! ordinary, or only the shape's edge). That is a property of the same
//! instanced quad, not a second pass: no render target, no composite, and
//! the draw order of everything else is untouched.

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

/// Identifies an uploaded texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TexId(u32);

/// How a sprite's pixels reach the screen. Everything the game draws is
/// `Normal`; one state asks for more, and it is a rule about the pixels
/// rather than about the picture — see `SpriteMode::Outline`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
    /// Sprite placed by its anchor: `(x, y)` is where the frame's anchor
    /// point lands in the world; `anchor` is the raw anchor from the cooked
    /// sheet. `flip_x` mirrors across the frame width, exactly like the
    /// original renderer.
    pub fn anchored(
        tex: TexId,
        src: [u32; 4],
        anchor: [i32; 2],
        x: f32,
        y: f32,
        flip_x: bool,
    ) -> Self {
        let [_, _, w, h] = src;
        let (ax, ay) = (anchor[0] as f32, anchor[1] as f32);
        let (dx, dw) = if flip_x {
            (x + ax, -(w as f32))
        } else {
            (x - ax, w as f32)
        };
        Sprite {
            tex,
            src,
            dst: [dx, y - ay, dw, h as f32],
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
    /// `x` is the draw mode (0 = normal, 1 = outline); the rest is
    /// unused padding kept so the instance stays a whole number of
    /// 16-byte steps.
    attrs: [f32; 4],
}

struct TextureEntry {
    _texture: wgpu::Texture,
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
    sampler: wgpu::Sampler,
    quad_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    textures: Vec<TextureEntry>,
}

impl Renderer {
    /// Create instance/adapter/device. Needs no window; errors only when no
    /// GPU backend is usable.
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
            .map_err(|e| RenderError::NoAdapter(e.to_string()))?;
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
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<CameraUniform>() as u64
                        ),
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
        let pipeline =
            Self::create_pipeline(&device, &pipeline_layout, &shader, OFFSCREEN_FORMAT);
        let pipelines = HashMap::from([(OFFSCREEN_FORMAT, pipeline)]);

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
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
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

    /// Warm the batch pipeline for an output format (e.g. the swapchain
    /// format of a window surface). Pipelines for each format coexist:
    /// window and offscreen draws interleave freely.
    pub fn set_output_format(&mut self, format: wgpu::TextureFormat) {
        self.pipeline_for(format);
    }

    fn pipeline_for(&mut self, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        self.pipelines.entry(format).or_insert_with(|| {
            let shader = self
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("sprite.wgsl"),
                    source: wgpu::ShaderSource::Wgsl(SHADER.into()),
                });
            Self::create_pipeline(&self.device, &self.pipeline_layout, &shader, format)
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
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.textures.push(TextureEntry { _texture: texture, width, height, bind_group });
        TexId(self.textures.len() as u32 - 1)
    }

    pub fn create_render_target(&self, label: &str, width: u32, height: u32) -> RenderTarget {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OFFSCREEN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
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

    /// Batch sprites by texture WITHOUT losing the game's draw order:
    /// each texture's batch runs where that sheet first appears in the
    /// list, so "later = on top" holds across batches too, not just
    /// inside one. (Sorting by texture id instead let e.g. ladder art
    /// batch after the lion and paint over him.)
    fn batch_order(sprites: &[Sprite]) -> Vec<usize> {
        let mut first: HashMap<TexId, usize> = HashMap::new();
        for (i, s) in sprites.iter().enumerate() {
            first.entry(s.tex).or_insert(i);
        }
        let mut order: Vec<usize> = (0..sprites.len()).collect();
        order.sort_by_key(|&i| (first[&sprites[i].tex], i));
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
        let order = Self::batch_order(sprites);

        let mut batched: Vec<(TexId, SpriteInstance)> = Vec::with_capacity(sprites.len());
        for &i in &order {
            let s = &sprites[i];
            let entry = &self.textures[s.tex.0 as usize];
            let [sx, sy, sw, sh] = s.src.map(|v| v as f32);
            let (tw, th) = (entry.width as f32, entry.height as f32);
            // A negative dst width mirrors the sprite: the UV interpolation
            // runs backwards with it automatically, no extra swap needed.
            let [dx, dy, dw, dh] = s.dst;
            batched.push((
                s.tex,
                SpriteInstance {
                    pos: [dx, dy],
                    size: [dw, dh],
                    uv_min: [sx / tw, sy / th],
                    uv_max: [(sx + sw) / tw, (sy + sh) / th],
                    attrs: [
                        match s.mode {
                            SpriteMode::Normal => 0.0,
                            SpriteMode::Outline => 1.0,
                        },
                        0.0,
                        0.0,
                        0.0,
                    ],
                },
            ));
        }
        let instances: Vec<SpriteInstance> = batched.iter().map(|(_, inst)| *inst).collect();

        if !instances.is_empty() {
            self.queue
                .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&camera.uniform()));
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sprite-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !instances.is_empty() {
                let instance_buffer =
                    self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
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
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: target.width,
                height: target.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));

        let (tx, rx) = mpsc::channel();
        staging.slice(..).map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|_| RenderError::Readback("channel closed".into()))?
            .map_err(|e| RenderError::Readback(e.to_string()))?;
        let mapped = staging.get_mapped_range(..).map_err(|e| RenderError::Readback(e.to_string()))?;
        let mut out = Vec::with_capacity((row_bytes * target.height) as usize);
        for y in 0..target.height {
            let row = &mapped[(y * stride) as usize..(y * stride + row_bytes) as usize];
            out.extend_from_slice(row);
        }
        drop(mapped);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sprite(tex: u32) -> Sprite {
        Sprite {
            tex: TexId(tex),
            src: [0, 0, 1, 1],
            dst: [0.0, 0.0, 1.0, 1.0],
            mode: SpriteMode::Normal,
        }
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
