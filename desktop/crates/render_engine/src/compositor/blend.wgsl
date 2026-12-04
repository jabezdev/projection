const OVERLAY: u32 = 4u;

struct QOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_quad(@builtin(vertex_index) i: u32) -> QOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let uv = corners[i];
    let px = uv * u.p[1].zw;
    let m = u.p[0];
    let d = vec2<f32>(m.x * px.x + m.z * px.y + u.p[1].x, m.y * px.x + m.w * px.y + u.p[1].y);
    var out: QOut;
    out.pos = vec4<f32>(d.x / u.p[2].x * 2.0 - 1.0, 1.0 - d.y / u.p[2].y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

fn overlay_channel(d: f32, s: f32) -> f32 {
    if d < 0.5 {
        return 2.0 * d * s;
    }
    return 1.0 - 2.0 * (1.0 - d) * (1.0 - s);
}

@fragment
fn fs_blend(in: QOut) -> @location(0) vec4<f32> {
    var s = textureSampleLevel(t0, samp, in.uv, 0.0);
    let screen = in.pos.xy / u.p[2].xy;
    var f = u.p[2].z;
    if u.p[3].y > 0.5 {
        let m = textureSampleLevel(t2, samp, screen, 0.0);
        let mode = u32(u.p[3].x);
        let luma = dot(m.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        if mode == 0u {
            f *= m.a;
        } else if mode == 1u {
            f *= 1.0 - m.a;
        } else if mode == 2u {
            f *= luma;
        } else {
            f *= 1.0 - luma;
        }
    }
    if u.p[3].z > 0.5 {
        f *= textureSampleLevel(t3, samp, screen, 0.0).a;
    }
    s = s * f;
    if u32(u.p[2].w) == OVERLAY {
        let d = textureSampleLevel(t1, samp, screen, 0.0);
        let cd = select(vec3<f32>(0.0), d.rgb / d.a, d.a > 0.0);
        let cs = select(vec3<f32>(0.0), s.rgb / s.a, s.a > 0.0);
        let b = vec3<f32>(overlay_channel(cd.x, cs.x), overlay_channel(cd.y, cs.y), overlay_channel(cd.z, cs.z));
        let rgb = (1.0 - d.a) * s.rgb + (1.0 - s.a) * d.rgb + s.a * d.a * b;
        return vec4<f32>(rgb, s.a + d.a - s.a * d.a);
    }
    return s;
}
