// Instanced sprite batch: one unit quad per sprite, instance data carries
// the world rect and the texture sub-rect. Flipping is baked into the UVs.

struct CameraUniform {
    view: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(0) @binding(1)
var sprite_tex: texture_2d<f32>;

@group(0) @binding(2)
var sprite_sampler: sampler;

struct VertexInput {
    @location(0) corner: vec2<f32>,
    @location(1) pos: vec2<f32>,
    @location(2) size: vec2<f32>,
    @location(3) uv_min: vec2<f32>,
    @location(4) uv_max: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world = in.pos + in.corner * in.size;
    out.clip_pos = camera.view * vec4<f32>(world, 0.0, 1.0);
    out.uv = vec2<f32>(
        mix(in.uv_min.x, in.uv_max.x, in.corner.x),
        mix(in.uv_min.y, in.uv_max.y, in.corner.y),
    );
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(sprite_tex, sprite_sampler, in.uv);
}
