struct Params {
    footprint: vec4<f32>,
    uv_rect: vec4<f32>,
    blend_edges: vec4<f32>,
    blend_meta: vec4<f32>,
    mask_edges: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var source_sampler: sampler;

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VsOut;
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

fn edge_ramp(coord: f32, width: f32, gamma: f32) -> f32 {
    if (width <= 0.0) {
        return 1.0;
    }
    let t = clamp(coord / width, 0.0, 1.0);
    let smooth_t = 0.5 - 0.5 * cos(3.14159265 * t);
    return pow(smooth_t, 1.0 / max(gamma, 0.1));
}

fn shape_mask(uv: vec2<f32>, shape: i32, feather: f32) -> f32 {
    if (shape == 0) {
        return 1.0;
    }
    let f = max(feather, 0.002);
    var dist: f32 = -1.0;
    if (shape == 1) {
        let p = abs(uv - vec2<f32>(0.5, 0.5)) - vec2<f32>(0.34, 0.34);
        dist = length(max(p, vec2<f32>(0.0))) + min(max(p.x, p.y), 0.0) - 0.16;
    } else if (shape == 2) {
        dist = (length((uv - vec2<f32>(0.5, 0.5)) * 2.0) - 1.0) * 0.5;
    } else if (shape == 3) {
        if (uv.y < 0.5) {
            dist = (length((uv - vec2<f32>(0.5, 0.5)) * 2.0) - 1.0) * 0.5;
        } else {
            let dx = abs(uv.x - 0.5) - 0.5;
            let dy = uv.y - 1.0;
            dist = max(dx, dy);
        }
    }
    return 1.0 - smoothstep(-f, 0.0, dist);
}

fn crop_mask(uv: vec2<f32>, edges: vec4<f32>, feather: f32) -> f32 {
    let f = max(feather, 0.002);
    var m: f32 = 1.0;
    if (edges.x > 0.0) {
        m *= smoothstep(edges.x, edges.x + f, uv.y);
    }
    if (edges.y > 0.0) {
        m *= smoothstep(edges.y, edges.y + f, 1.0 - uv.x);
    }
    if (edges.z > 0.0) {
        m *= smoothstep(edges.z, edges.z + f, 1.0 - uv.y);
    }
    if (edges.w > 0.0) {
        m *= smoothstep(edges.w, edges.w + f, uv.x);
    }
    return m;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let inset = params.footprint.w;
    let span = max(1.0 - 2.0 * inset, 0.01);
    let local_uv = (in.uv - vec2<f32>(inset, inset)) / span;
    if (local_uv.x < 0.0 || local_uv.x > 1.0 || local_uv.y < 0.0 || local_uv.y > 1.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }

    let sample_uv = params.uv_rect.xy + local_uv * params.uv_rect.zw;
    let taps = max(i32(params.footprint.z), 1);
    let step_uv = params.footprint.xy * abs(params.uv_rect.zw);
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < taps; i++) {
        for (var j = 0; j < taps; j++) {
            let offset = (vec2<f32>(f32(i), f32(j)) + 0.5) / f32(taps) - 0.5;
            sum += textureSampleLevel(source, source_sampler, clamp(sample_uv + offset * step_uv, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        }
    }
    var rgb = sum.rgb / f32(taps * taps);

    let gamma = params.blend_meta.x;
    var weight = edge_ramp(local_uv.x, params.blend_edges.x, gamma)
        * edge_ramp(1.0 - local_uv.x, params.blend_edges.y, gamma)
        * edge_ramp(local_uv.y, params.blend_edges.z, gamma)
        * edge_ramp(1.0 - local_uv.y, params.blend_edges.w, gamma);

    let shape = i32(params.blend_meta.y);
    let feather = params.blend_meta.z;
    weight *= shape_mask(in.uv, shape, feather) * crop_mask(in.uv, params.mask_edges, feather);
    return vec4<f32>(rgb * weight, 1.0);
}
