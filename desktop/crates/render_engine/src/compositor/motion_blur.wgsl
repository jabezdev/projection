@fragment
fn fs_accum(in: VOut) -> @location(0) vec4<f32> {
    return textureSampleLevel(t0, samp, in.uv, 0.0) * u.p[0].x;
}
