// Shockwave ng pagsabog: manipis na bola ng siksik na hangin na bumabaluktot sa ilaw, at init na nagpapaalon sa tanawin.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Alon {
    // camera: posisyon (w = ilan ang pagsabog), kanan x lawak, taas x lawak, harap
    eye: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    fwd: vec4<f32>,
    // bawat pagsabog: gitna at layo ng alon; x tulak (metro), y kapal, z init, w laki
    at: array<vec4<f32>, 4>,
    k: array<vec4<f32>, 4>,
}
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> g: Alon;
@group(0) @binding(3) var depth: texture_depth_2d;

// Layo ng nakikita sa pixel na ito, sa direksyon ng harap ng camera.
fn lalim(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(depth));
    let d = textureLoad(depth, vec2<i32>(clamp(uv, vec2(0.0), vec2(0.9999)) * size), 0);
    return g.up.w / max(d, 0.0000001);
}

// Hugis ng alon: matalas sa harap, unti-unting nawawala sa likod.
fn hugis(u: f32) -> f32 {
    return smoothstep(1.0, 0.0, u) * exp(min(u, 0.0) * 1.3);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let n = u32(g.eye.w + 0.5);
    if n == 0u {
        return textureLoad(screen, vec2<i32>(in.position.xy), 0);
    }
    let e = vec2(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);
    let dir = normalize(g.fwd.xyz + g.right.xyz * e.x + g.up.xyz * e.y);
    let tan2 = vec2(length(g.right.xyz), length(g.up.xyz));
    let r = g.right.xyz / tan2.x;
    let u = g.up.xyz / tan2.y;
    let slant = max(dot(dir, normalize(g.fwd.xyz)), 0.05);
    let seen = lalim(in.uv) / slant;
    var move_ = vec2(0.0);
    var near = 1e9;
    var gain = 0.0;
    for (var i = 0u; i < min(n, 4u); i++) {
        let c = g.at[i].xyz;
        let R = g.at[i].w;
        let k = g.k[i];
        let to = c - g.eye.xyz;
        let far = max(dot(to, dir), 0.5);
        // ang nasa harap ng alon ay hindi naaapektuhan
        let ahead = step(0.0, dot(to, dir)) * smoothstep(-1.0, 0.0, seen - far + min(R * 0.2, 2.0));
        near = min(near, far - min(R * 0.2, 2.0));
        // pinakamalapit na daan ng sinag sa gitna ng pagsabog
        let q = g.eye.xyz + dir * far;
        let d = q - c;
        let l = max(length(d), 0.001);
        let x = (l - R) / k.y;
        let air = hugis(x) * smoothstep(-0.8, 0.4, d.y) * ahead;
        let edge = (exp(-x * x * 7.0) * 0.30 - hugis(x + 0.6) * 0.10) * smoothstep(-0.5, 0.4, d.y) * ahead;
        var out_ = d / l * air / far;
        var lit = edge;
        // dumaraan sa lupa
        if dir.y < -0.005 {
            let tg = (c.y - g.eye.y) / dir.y;
            if tg > 0.0 {
                let h = g.eye.xyz + dir * tg - c;
                let lg = max(length(h), 0.001);
                let y = (lg - R) / (k.y * 1.4);
                let open = smoothstep(-1.6, -0.4, seen - tg);
                out_ += h / lg * hugis(y) * 0.8 / tg * open;
                lit += exp(-y * y * 6.0) * 0.16 * open;
            }
        }
        move_ += vec2(dot(out_, r), dot(out_, u)) / tan2 * k.x;
        gain += lit * min(k.x * 1.2, 1.0);
        // init sa ibabaw ng apoy
        let top = 6.5 * k.w;
        let w = 2.6 * k.w;
        let hot = k.z * exp(-dot(d.xz, d.xz) / (w * w)) * smoothstep(0.0, 1.0, d.y) * smoothstep(top, top * 0.4, d.y) * ahead;
        if hot > 0.001 {
            let z = d * 2.3 - vec3(0.0, g.fwd.w * 5.0, 0.0);
            let s = vec2(sin(z.y * 2.1 + z.x * 1.7) + sin(z.y * 4.3 - z.z * 2.9 + 1.0) * 0.5, cos(z.y * 1.9 - z.x * 2.2) * 0.6);
            move_ += s * hot * 0.018 / (far * tan2);
        }
    }
    // mga gilid ng screen: huwag kumuha sa labas
    var m = clamp(move_, vec2(-0.12), vec2(0.12)) * vec2(0.5, -0.5);
    // huwag hilahin sa alon ang kulay ng bagay na nasa harap nito
    if lalim(in.uv - m) / slant < near - 0.6 && seen > near - 0.6 {
        m = vec2(0.0);
    }
    let size = vec2<f32>(textureDimensions(screen));
    let lo = 0.5 / size;
    let a = textureSampleLevel(screen, smp, clamp(in.uv - m * 0.96, lo, 1.0 - lo), 0.0);
    let b = textureSampleLevel(screen, smp, clamp(in.uv - m, lo, 1.0 - lo), 0.0);
    let c = textureSampleLevel(screen, smp, clamp(in.uv - m * 1.04, lo, 1.0 - lo), 0.0);
    return vec4(vec3(a.r, b.g, c.b) * clamp(1.0 + gain, 0.6, 1.6), 1.0);
}
