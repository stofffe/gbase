diagnostic(off, derivative_uniformity);

@group(0) @binding(0)
var<uniform> projection: mat4x4f;
@group(0) @binding(1)
var font_atlas_texture: texture_2d<f32>;
@group(0) @binding(2)
var font_atlas_sampler: sampler;

struct VertexInput {
    // instance
    @interpolate(flat)
    @location(0) element_type: u32,
    @location(1) position: vec2f,
    @location(2) size: vec2f,
    @location(3) color: vec4f,
    @location(4) border_radius: vec4f,
    @location(5) font_atlas_offset: vec2f,
    @location(6) font_atlas_size: vec2f,
}

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(instance_index) instance_index: u32,
    in: VertexInput,
) -> VertexOutput {
    var out: VertexOutput;

    // Generate quad corner 0..1
    let uv = vec2f(f32(vertex_index & 1u), f32((vertex_index >> 1u) & 1u));

    let pixel_pos = in.position + (uv) * in.size;
    let center = in.position + vec2f(0.5, 0.5) * in.size;
    let pixel_pos_relative_center = pixel_pos - center;

    let position = projection * vec4f(pixel_pos, 0.0, 1.0);

    out.element_type = in.element_type;
    out.clip_position = position;
    out.uv = uv;
    out.color = in.color;
    out.pixel_pos = pixel_pos;
    out.pixel_pos_relative_center = pixel_pos_relative_center;
    out.half_size = in.size * 0.5;
    out.radius = in.border_radius;

    let atlas_offset = in.font_atlas_offset;
    let atlas_size = in.font_atlas_size;

    out.atlas_uv = atlas_offset + atlas_size * uv;

    return out;
}

struct VertexOutput {
    @builtin(position) clip_position: vec4f,
    @interpolate(flat)
    @location(0) element_type: u32,
    @location(1) uv: vec2f,
    @location(2) color: vec4f,
    @location(3) atlas_uv: vec2f,
    @location(4) pixel_pos: vec2f,
    @location(5) pixel_pos_relative_center: vec2f,
    @location(6) half_size: vec2f,
    @location(7) radius: vec4f,
}

const ELEMENT_TYPE_CONTAINER = 0u;
const ELEMENT_TYPE_GLYPH = 1u;

// can be used to control font weight
const EDGE_CUTOFF = 0.5;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
    let container_sdf = sdf_box_rounded(in.pixel_pos_relative_center, in.half_size, in.radius);
    let container_half_aa = fwidth(container_sdf) * 0.5;

    let font_sdf = textureSample(font_atlas_texture, font_atlas_sampler, in.atlas_uv).r; // stored in r channel
    let font_half_aa = fwidth(font_sdf) * 0.5;

    if in.element_type == ELEMENT_TYPE_CONTAINER {
        if container_sdf > container_half_aa {
            discard;
        }
        let anti_alias_alpha = 1.0 - smoothstep(-container_half_aa, container_half_aa, container_sdf);
        let alpha = min(anti_alias_alpha, in.color.a);
        return vec4f(in.color.xyz, alpha);
    } else if in.element_type == ELEMENT_TYPE_GLYPH {
        let glyph_alpha = smoothstep(
                EDGE_CUTOFF - font_half_aa,
                EDGE_CUTOFF + font_half_aa,
                font_sdf,
            );
        let alpha = min(glyph_alpha, in.color.a);
        return vec4f(in.color.rgb, alpha);
    } else {
        return vec4f(1.0, 0.0, 1.0, 1.0);
    }
}

// centered around 0
fn sdf_box_rounded(point: vec2f, half_size: vec2f, radius: vec4f) -> f32 {
    var r = select(
            radius.xw,
            radius.yz,
            point.x > 0.0,
        ); // Choose between left/right radii based on x
    r.x = select(r.y, r.x, point.y > 0.0); // Choose between top/bottom based on y
    let q = abs(point) - half_size + r.x;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2f(0.0))) - r.x;
}
