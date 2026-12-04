@fragment
fn fs_down(in: VOut) -> @location(0) vec4<f32> {
    let d = u.p[0].xy * u.p[0].z;
    var sum = textureSampleLevel(t0, samp, in.uv, 0.0) * 4.0;
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(-d.x, -d.y), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(d.x, -d.y), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(-d.x, d.y), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(d.x, d.y), 0.0);
    return sum / 8.0;
}

@fragment
fn fs_up(in: VOut) -> @location(0) vec4<f32> {
    let d = u.p[0].xy * u.p[0].z;
    var sum = textureSampleLevel(t0, samp, in.uv + vec2<f32>(-2.0 * d.x, 0.0), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(2.0 * d.x, 0.0), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(0.0, -2.0 * d.y), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(0.0, 2.0 * d.y), 0.0);
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(-d.x, -d.y), 0.0) * 2.0;
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(d.x, -d.y), 0.0) * 2.0;
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(-d.x, d.y), 0.0) * 2.0;
    sum += textureSampleLevel(t0, samp, in.uv + vec2<f32>(d.x, d.y), 0.0) * 2.0;
    return sum / 12.0;
}
