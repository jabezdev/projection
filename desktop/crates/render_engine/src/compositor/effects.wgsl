@fragment
fn fs_shadow_extract(in: VOut) -> @location(0) vec4<f32> {
    let s = textureSampleLevel(t0, samp, in.uv, 0.0);
    let col = u.p[0];
    let a = s.a * u.p[1].x * col.a;
    return vec4<f32>(col.rgb * a, a);
}

@fragment
fn fs_shadow_comp(in: VOut) -> @location(0) vec4<f32> {
    let s = textureSampleLevel(t0, samp, in.uv, 0.0);
    let sh = textureSampleLevel(t1, samp, in.uv - u.p[0].xy, 0.0);
    return s + sh * (1.0 - s.a);
}

@fragment
fn fs_glow_comp(in: VOut) -> @location(0) vec4<f32> {
    let s = textureSampleLevel(t0, samp, in.uv, 0.0);
    let b = textureSampleLevel(t1, samp, in.uv, 0.0);
    let col = u.p[0];
    let g = vec4<f32>(b.rgb * col.rgb, b.a) * (u.p[1].x * col.a);
    return min(s + g, vec4<f32>(1.0));
}

@fragment
fn fs_tint(in: VOut) -> @location(0) vec4<f32> {
    let s = textureSampleLevel(t0, samp, in.uv, 0.0);
    let col = u.p[0];
    let rgb = mix(s.rgb, col.rgb * s.a, u.p[1].x);
    return vec4<f32>(rgb, s.a);
}

@fragment
fn fs_gradient(in: VOut) -> @location(0) vec4<f32> {
    let s = textureSampleLevel(t0, samp, in.uv, 0.0);
    let ang = u.p[2].x;
    let t = clamp(dot(in.uv - vec2<f32>(0.5), vec2<f32>(cos(ang), sin(ang))) + 0.5, 0.0, 1.0);
    let col = mix(u.p[0], u.p[1], t);
    let a = s.a * col.a;
    return vec4<f32>(col.rgb * a, a);
}
