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
    // x: draw mode (0 normal, 1 outline). The rest is unused.
    @location(5) attrs: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // This sprite's own rectangle in the atlas: the outline test below
    // must not read a neighbouring frame's pixels, so its neighbour
    // probes are clamped to this rect.
    @location(1) src_min: vec2<f32>,
    @location(2) src_max: vec2<f32>,
    @location(3) attrs: vec4<f32>,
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
    out.src_min = in.uv_min;
    out.src_max = in.uv_max;
    out.attrs = in.attrs;
    return out;
}

/// Alpha one texel away from `uv`, and 0.0 when that texel is outside
/// this sprite's own rectangle: a packed sheet's neighbouring frame is
/// not part of this body, and a shape clipped by its frame still has an
/// edge there.
fn neighbour_alpha(
    uv: vec2<f32>,
    off: vec2<f32>,
    lo: vec2<f32>,
    hi: vec2<f32>,
) -> f32 {
    let at = uv + off;
    let inside = step(lo.x, at.x) * step(at.x, hi.x) * step(lo.y, at.y) * step(at.y, hi.y);
    return inside * textureSample(sprite_tex, sprite_sampler, clamp(at, lo, hi)).a;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let col = textureSample(sprite_tex, sprite_sampler, in.uv);
    // Outline mode: a body pixel that is ringed by body pixels is
    // dropped, so what stands is the shape's own edge in its own
    // colours. Written branch-free — textureSample wants uniform control
    // flow — and a normal sprite multiplies its alpha by exactly 1.0, so
    // nothing else in the game changes at all.
    let t = vec2<f32>(1.0) / vec2<f32>(textureDimensions(sprite_tex));
    let l = neighbour_alpha(in.uv, vec2<f32>(-t.x, 0.0), in.src_min, in.src_max);
    let r = neighbour_alpha(in.uv, vec2<f32>(t.x, 0.0), in.src_min, in.src_max);
    let u = neighbour_alpha(in.uv, vec2<f32>(0.0, -t.y), in.src_min, in.src_max);
    let d = neighbour_alpha(in.uv, vec2<f32>(0.0, t.y), in.src_min, in.src_max);
    let solid = step(0.5, col.a);
    let ringed = solid * step(0.5, l) * step(0.5, r) * step(0.5, u) * step(0.5, d);
    let keep = mix(1.0, solid * (1.0 - ringed), step(0.5, in.attrs.x));
    return vec4<f32>(col.rgb, col.a * keep);
}
