// The armor lens: one fullscreen pass that shows the world already drawn
// into the scene texture, bent inside one silhouette. The figure wearing
// the armor is not drawn — the shape through which the world shows, with
// its picture pulled along the shape's edge, is the figure.

struct LensUniform {
    // The silhouette's own rectangle, in the mask texture: texels.
    src: vec4f,
    // Where that rectangle stands in the target, in target pixels:
    // top-left, and a signed size (a negative width mirrors the figure,
    // and the mask follows it).
    mask_left_top: vec2f,
    mask_width_height: vec2f,
    // The mask texture's own size, to turn texel steps into uv.
    texture_size: vec2f,
    // How far a background sample is pulled at the edge, and the band
    // along the edge it is pulled through, in target pixels.
    strength: f32,
    band: f32,
    _pad: vec4f,
};

@group(0) @binding(0)
var<uniform> lens: LensUniform;

@group(0) @binding(1)
var scene: texture_2d<f32>;

@group(0) @binding(2)
var point: sampler;

@group(0) @binding(3)
var mask: texture_2d<f32>;

@vertex
fn vs_full(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4f {
    // One triangle past the viewport's corners; the fragment works in
    // target pixels, which the same pipeline that drew the scene uses.
    var tri = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(tri[vertex_index], 0.0, 1.0);
}

/// The silhouette's alpha at a target pixel — 0.0 outside the rectangle
/// the figure stands in, and sampled inside its own sub-rect so a packed
/// sheet's neighbouring frame never bleeds into the shape.
fn mask_alpha(target_pixel: vec2f) -> f32 {
    let figure_share = (target_pixel - lens.mask_left_top) / lens.mask_width_height;
    let inside =
        step(0.0, figure_share.x) * step(figure_share.x, 1.0) * step(0.0, figure_share.y) * step(figure_share.y, 1.0);
    let mask_uv = mix(
        vec2f(lens.src.x, lens.src.y),
        vec2f(lens.src.z, lens.src.w),
        clamp(figure_share, vec2f(0.0), vec2f(1.0)),
    ) / lens.texture_size;
    return inside * textureSampleLevel(mask, point, mask_uv, 0.0).a;
}

@fragment
fn fs_lens(@builtin(position) fragment_position: vec4f) -> @location(0) vec4f {
    let target_pixel = fragment_position.xy; // already the texel centre: a fragment position is a pixel centre
    let scene_size = vec2f(textureDimensions(scene));
    let plain = textureSampleLevel(scene, point, target_pixel / scene_size, 0.0);
    if (mask_alpha(target_pixel) < 0.5) {
        // Outside the shape the world is exactly itself: the lens shows
        // nothing here, it only bends what the body covers.
        return plain;
    }
    // Straight out from the middle of the figure; the pull runs along
    // that line and only where the edge is near.
    let centre = lens.mask_left_top + lens.mask_width_height * 0.5;
    let away = target_pixel - centre;
    if (length(away) < 0.001) {
        return plain;
    }
    let dir = normalize(away);
    // Steps to the boundary along `dir`: at the edge the walk leaves at
    // once, deep inside it never does. Four probes across the band.
    let step_pixels = lens.band / 4.0;
    var inside = 0;
    loop {
        if (inside >= 4) {
            break;
        }
        if (mask_alpha(target_pixel + dir * step_pixels * f32(inside + 1)) < 0.5) {
            break;
        }
        inside = inside + 1;
    }
    let edge = 1.0 - f32(inside) / 4.0;
    // Pull the sample back INTO the shape: what shows at the edge came
    // from deeper inside, so the world reads as stretched along it, and
    // the middle — past the band — shows the world undisturbed.
    let pull_back = dir * lens.strength * edge;
    return textureSampleLevel(scene, point, (target_pixel - pull_back) / scene_size, 0.0);
}
