struct Params {
    p: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var source: texture_2d<f32>;

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32((index << 1u) & 2u);
    let y = f32(index & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

@fragment
fn fs_blur(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dir = vec2<i32>(i32(params.p.x), i32(params.p.y));
    let sigma = params.p.z;
    let radius = i32(params.p.w);
    let size = vec2<i32>(textureDimensions(source));
    let origin = vec2<i32>(frag.xy);
    var sum = 0.0;
    var total = 0.0;
    for (var i = -radius; i <= radius; i = i + 1) {
        let weight = exp(-0.5 * f32(i * i) / (sigma * sigma));
        let at = clamp(origin + dir * i, vec2<i32>(0, 0), size - vec2<i32>(1, 1));
        sum = sum + textureLoad(source, at, 0).r * weight;
        total = total + weight;
    }
    return vec4<f32>(sum / total);
}

@fragment
fn fs_composite(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    var c = textureLoad(source, vec2<i32>(frag.xy), 0).r;
    if (params.p.x > 0.5) {
        c = 1.0 - c;
    }
    let opacity = params.p.y;
    if (params.p.z > 0.5) {
        return vec4<f32>(1.0 - opacity + opacity * c);
    }
    return vec4<f32>(opacity * c);
}
