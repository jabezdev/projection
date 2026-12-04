struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) dist: f32,
    @location(2) half_width: f32,
    @location(3) color: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) dist: f32,
    @location(1) half_width: f32,
    @location(2) color: vec4<f32>,
}

@vertex
fn vs_main(input: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(input.position, 0.0, 1.0);
    out.dist = input.dist;
    out.half_width = input.half_width;
    out.color = input.color;
    return out;
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let coverage = clamp(input.half_width + 0.5 - abs(input.dist), 0.0, 1.0);
    return input.color * coverage;
}
