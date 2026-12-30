// GPU particles: ang GPU ang kumukuwenta ng galaw ng bawat butil mula sa oras ng pagsilang nito. Isang draw call bawat buga.
import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    view_transformations::{position_world_to_clip, depth_ndc_to_view_z},
    mesh_view_bindings::{globals, view, lights},
};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct Buga {
    // pinagmulan, at oras ng pagsilang
    at: vec4<f32>,
    // direksyon, at bilis
    dir: vec4<f32>,
    // x uri (0 kislap, 1 tipak, 2 usok, 3 apoy, 4 singsing ng alikabok, 5 lumulutang na alikabok,
    // 6 bola ng apoy at usok (64 na larawan mula sa simulation), 7 bakas ng lumilipad na lupa), y laki, z buhay, w bigat
    p: vec4<f32>,
    color: vec4<f32>,
    // x taas ng lupa, y kalat ng direksyon, z binhi, w lawak ng pinagmulan
    q: vec4<f32>,
}
@group(3) @binding(0) var<uniform> b: Buga;
@group(3) @binding(1) var tex: texture_2d<f32>;
@group(3) @binding(2) var smp: sampler;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world: vec3<f32>,
    // x buhay 0-1, y laki, z ikot
    @location(3) k: vec3<f32>,
}
fn h3(p: vec3<f32>) -> vec3<f32> {
    let q = vec3(dot(p, vec3(127.1, 311.7, 74.7)), dot(p, vec3(269.5, 183.3, 246.1)), dot(p, vec3(113.5, 271.9, 124.6)));
    return fract(sin(q) * 43758.547);
}

@vertex
fn vertex(raw: Vertex) -> Out {
    let v = decompress_vertex(raw, raw.instance_index);
    let r = h3(v.position + b.q.z);
    let s = h3(v.position * 1.7 + b.q.z + 5.3);
    let kind = u32(b.p.x + 0.5);
    let e = v.uv * 2.0 - 1.0;
    var o: Out;
    let cam = view.world_position;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    if kind == 5u {
        // alikabok na kumikislap sa araw, nakapako sa mundo at umiikot sa paligid ng camera
        let box = vec3(18.0, 9.0, 18.0);
        let t = globals.time;
        let drift = vec3(0.22, -0.02, 0.12) * t + vec3(sin(t * 0.31 + r.x * 40.0), sin(t * 0.23 + r.y * 40.0), cos(t * 0.27 + r.z * 40.0)) * 0.55;
        let p = v.position * box + drift;
        let q = (fract((p - cam) / box) - 0.5) * box;
        let d = length(q);
        let L = b.dir.xyz;
        let toward = pow(clamp(dot(q / max(d, 0.01), L), 0.0, 1.0), 6.0);
        let size = b.p.y * (0.5 + s.x) * (1.0 + d * 0.12);
        let w = cam + q + (right * e.x + up * e.y) * size;
        o.pos = position_world_to_clip(w);
        o.uv = e;
        o.world = w;
        o.color = vec4(b.color.rgb * (0.25 + 3.0 * toward), b.color.a * smoothstep(0.6, 1.8, d) * (1.0 - smoothstep(6.0, 8.8, d)) * (0.45 + 0.55 * sin(t * (0.8 + s.y * 2.0) + s.z * 30.0)));
        o.k = vec3(0.0, size, 0.0);
        return o;
    }
    if kind == 6u {
        // isang nakatayong larawan na nakaharap sa camera; `w` ng p ang init, `y` ng q ang bilis ng oras
        let t = globals.time - b.at.w;
        let f = clamp((t / b.q.y - 0.012) / 2.7, 0.0, 1.0);
        let old = max(t / b.q.y - 2.7, 0.0);
        let side = select(-1.0, 1.0, fract(b.q.z * 7.31) > 0.5);
        let fwd = view.world_from_view[2].xyz;
        let ay = normalize(mix(vec3(0.0, 1.0, 0.0), up, smoothstep(0.45, 0.95, abs(fwd.y))));
        let h = (e.y * 0.5 + 0.5);
        let size = b.p.y * (1.0 + 0.07 * old);
        var p = b.at.xyz + right * (e.x * 0.5 * size) + ay * (h * size - 0.02 * size) + fwd * size * b.q.w;
        p += vec3(0.32, 0.0, 0.16) * t * h * 0.9 + vec3(0.0, 0.28 * old, 0.0);
        o.world = p;
        o.pos = position_world_to_clip(p);
        o.uv = vec2(e.x * side, e.y);
        o.color = vec4(b.color.rgb, b.color.a * (1.0 - smoothstep(0.30, 1.0, t / b.p.z)));
        // gaano kasabay ng araw sa larawan (galing sa kanan) ang tunay na araw
        o.k = vec3(63.0 * pow(f, 0.606), size, side);
        if t < 0.0 || t > b.p.z { o.pos = vec4(2.0, 2.0, 2.0, 0.0); }
        return o;
    }
    if kind == 7u {
        // sampung tipak na lumilipad nang pakurba; ang bawat butil ay usok na naiwan sa dinaanan
        let t = globals.time - b.at.w;
        let g = floor(r.x * 10.0);
        let j = h3(vec3(g * 1.37, b.q.z, 3.1));
        let a = (g + j.x * 0.8) * 0.62832;
        let el = mix(0.45, 1.30, j.y);
        let d = vec3(cos(a) * cos(el), sin(el), sin(a) * cos(el));
        let te = pow(r.y, 1.25) * 1.15;
        var p = b.at.xyz + d * b.dir.w * (0.55 + 0.55 * j.z) * (1.0 - exp(-1.1 * te)) / 1.1;
        p.y -= 0.5 * b.p.w * te * te;
        let age = t - te;
        let life = b.p.z * (0.5 + 0.5 * s.x);
        let k = clamp(age / life, 0.0, 1.0);
        p += (s - 0.5) * 0.22 * (1.0 + 2.0 * age) + vec3(0.32, 0.12, 0.16) * age;
        let size = b.p.y * (0.45 + 0.6 * j.x) * (0.45 + 1.9 * (1.0 - exp(-1.7 * age))) * (1.0 - 0.45 * te);
        let spin = r.z * 6.2832 + (s.x - 0.5) * age * 1.6;
        let q = vec2(e.x * cos(spin) - e.y * sin(spin), e.x * sin(spin) + e.y * cos(spin));
        let low = p.y < b.q.x;
        p += (right * q.x + up * q.y) * size;
        o.world = p;
        o.pos = position_world_to_clip(p);
        o.uv = e;
        o.color = vec4(b.color.rgb, b.color.a * (1.0 - k) * sqrt(1.0 - k) * (1.0 - 0.55 * te));
        o.k = vec3(k, size, spin);
        if age < 0.0 || k >= 1.0 || low { o.pos = vec4(2.0, 2.0, 2.0, 0.0); }
        return o;
    }
    let life = b.p.z * (0.45 + 0.55 * s.x);
    let t = globals.time - b.at.w - select(0.0, 0.05 * s.y, kind == 2u);
    let k = clamp(t / life, 0.0, 1.0);
    // direksyon: hugis-kono sa paligid ng b.dir
    let rnd = normalize(r * 2.0 - 1.0 + vec3(0.001));
    var d = normalize(b.dir.xyz + rnd * b.q.y);
    var speed = b.dir.w * (0.25 + 0.75 * s.y * s.y + 0.25 * s.z);
    if kind == 4u {
        let a = r.x * 6.2832;
        d = normalize(vec3(cos(a), 0.10 + 0.16 * r.y, sin(a)));
        speed = b.dir.w * (0.75 + 0.45 * s.y);
    }
    let start = b.at.xyz + rnd * b.q.w * s.z;
    // paglaban ng hangin: v(t) = v0 e^(-ct)
    let c = select(select(2.6, 1.9, kind == 4u), select(1.3, 0.5, kind == 1u), kind < 2u);
    let run = (1.0 - exp(-c * t)) / c;
    var p = start + d * speed * run;
    p.y -= 0.5 * b.p.w * t * t;
    var vel = d * speed * exp(-c * t) - vec3(0.0, b.p.w * t, 0.0);
    if kind < 2u && p.y < b.q.x && b.p.w > 0.0 {
        // tumalbog sa lupa: kuwentahin ang oras ng tama, tapos mas mababang pangalawang talon
        let vy = d.y * speed;
        let hit = (vy + sqrt(max(vy * vy + 2.0 * b.p.w * max(start.y - b.q.x, 0.0), 0.0))) / b.p.w;
        let u = max(t - hit, 0.0);
        let vb = (b.p.w * hit - vy) * 0.34;
        p.y = b.q.x + max(vb * u - 0.5 * b.p.w * u * u, 0.0) + 0.006;
        vel = vec3(vel.x * 0.6, vb - b.p.w * u, vel.z * 0.6);
        if vb * u - 0.5 * b.p.w * u * u <= 0.0 { vel = vec3(0.001, 0.0, 0.0); }
    }
    var size = b.p.y * (0.55 + 0.9 * s.z);
    var ax = right;
    var ay = up;
    var a = 1.0;
    var col = b.color.rgb;
    if kind == 0u {
        // guhit na sumusunod sa galaw; lumalamig mula puti hanggang pula
        let to = normalize(p - cam);
        ay = normalize(vel + vec3(0.0001));
        ax = normalize(cross(ay, to));
        let long = clamp(length(vel) * 0.018, 0.012, 0.42);
        size *= 1.0 - 0.6 * k;
        p += ay * e.y * long;
        p += ax * e.x * size;
        col = mix(b.color.rgb, vec3(b.color.r * 0.55, b.color.g * 0.10, 0.0), smoothstep(0.15, 0.9, k));
        a = 1.0 - k * k * k;
        o.world = p;
        o.pos = position_world_to_clip(p);
        o.uv = e;
        o.color = vec4(col * a, 0.0);
        o.k = vec3(k, size, 0.0);
        if t < 0.0 || k >= 1.0 { o.pos = vec4(2.0, 2.0, 2.0, 0.0); }
        return o;
    }
    var spin = r.z * 6.2832 + (s.x - 0.5) * t * 2.2;
    if kind == 1u {
        spin = r.z * 6.2832 + (s.x - 0.5) * run * 30.0;
        a = 1.0 - smoothstep(0.8, 1.0, k);
    } else if kind == 2u || kind == 4u {
        // lumalaki, umaakyat at kumukulot habang lumalabnaw
        size *= 0.55 + 2.4 * (1.0 - exp(-2.2 * t));
        let wob = vec3(sin(t * 1.1 + r.x * 20.0), 0.0, cos(t * 0.9 + r.y * 20.0)) * 0.22 * t;
        p += wob + vec3(0.32, 0.0, 0.16) * t;
        a = smoothstep(0.0, 0.10, k) * (1.0 - k) * (1.0 - k * 0.5);
    } else {
        size *= 0.6 + 1.5 * sqrt(k);
        a = (1.0 - k) * (1.0 - k);
        col = mix(b.color.rgb, b.color.rgb * vec3(0.55, 0.20, 0.06), k);
    }
    let cs = cos(spin);
    let sn = sin(spin);
    let q = vec2(e.x * cs - e.y * sn, e.x * sn + e.y * cs);
    p += (ax * q.x + ay * q.y) * size;
    o.world = p;
    o.pos = position_world_to_clip(p);
    o.uv = e;
    o.color = vec4(col, b.color.a * a);
    o.k = vec3(k, size, spin);
    if t < 0.0 || k >= 1.0 { o.pos = vec4(2.0, 2.0, 2.0, 0.0); }
    return o;
}

@fragment
fn fragment(i: Out) -> @location(0) vec4<f32> {
    let kind = u32(b.p.x + 0.5);
    let r2 = dot(i.uv, i.uv);
    if kind == 0u {
        let f = (1.0 - i.uv.x * i.uv.x) * (1.0 - abs(i.uv.y));
        return vec4(i.color.rgb * f, 0.0);
    }
    if kind == 5u {
        let f = max(1.0 - r2, 0.0);
        return vec4(i.color.rgb * i.color.a * f * f, 0.0);
    }
    let sun = lights.directional_lights[0].color.rgb * view.exposure;
    let L = lights.directional_lights[0].direction_to_light;
    if kind == 1u {
        // tipak na bato o lupa: hindi pantay ang gilid, may sikat at anino
        let ang = atan2(i.uv.y, i.uv.x);
        let edge = 0.62 + 0.16 * sin(ang * 2.0 + i.k.z * 5.0) + 0.12 * sin(ang * 5.0 + i.k.z * 11.0);
        if r2 > edge * edge || distance(i.world, view.world_position) < 0.6 { discard; }
        let c = i.color.rgb * (sun * (0.10 + 0.13 * clamp(i.uv.y + i.uv.x * 0.5, -0.6, 1.0)) + 0.09);
        return vec4(c * i.color.a, i.color.a);
    }
    if kind == 6u {
        let c0 = floor(i.k.x);
        let uv = clamp(vec2(i.uv.x, -i.uv.y) * 0.5 + 0.5, vec2(0.008), vec2(0.992));
        let c1 = min(c0 + 1.0, 63.0);
        let t0 = textureSample(tex, smp, (uv + vec2(c0 % 8.0, floor(c0 / 8.0))) / 8.0);
        let t1 = textureSample(tex, smp, (uv + vec2(c1 % 8.0, floor(c1 / 8.0))) / 8.0);
        // tanggalin ang napakanipis na ingay ng compression sa labas ng usok
        let t_ = mix(t0, t1, i.k.x - c0);
        let clean = smoothstep(0.012, 0.055, max(t_.a, t_.b * 0.5));
        let t = t_ * clean;
        var a = i.color.a;
@if(DEPTH_PREPASS) {
        let there = depth_ndc_to_view_z(prepass_depth(i.pos, 0u));
        let here = depth_ndc_to_view_z(i.pos.z);
        a *= clamp((here - there) / (0.05 + i.k.y * 0.07), 0.0, 1.0);
}
        a *= smoothstep(0.3, 1.4, distance(i.world, view.world_position));
        if t.a * a < 0.004 { discard; }
        // liwanag ng araw: diretso kung tugma ang gilid, kung hindi ay ang malambot na liwanag ng langit
        let day = mix(t.g * 0.85, t.r, clamp(0.55 + 0.75 * i.k.z * dot(view.world_from_view[0].xyz, L), 0.0, 1.0));
        let V = normalize(view.world_position - i.world);
        let through = pow(clamp(-dot(V, L), 0.0, 1.0), 5.0) * (1.0 - t.a) * t.a;
        let sky = lights.ambient_color.rgb * view.exposure + vec3(0.34, 0.37, 0.43) * dot(sun, vec3(0.05)) + 0.10;
        var c = i.color.rgb * (sun * (0.150 * day + 0.5 * through) + sky * t.g);
        // init: pula, kahel, dilaw, puti
        let h = t.b * t.b * 8.0 * b.p.w;
        c += vec3((1.0 - exp(-h * 5.0)) * (0.25 + h * 2.2), (1.0 - exp(-h * 2.2)) * h * 2.4, (1.0 - exp(-h * 0.7)) * h * 1.2) * vec3(1.35, 0.52, 0.16);
        return vec4(c * a, t.a * a);
    }
    var t = textureSample(tex, smp, i.uv * 0.5 + 0.5);
    var a = t.a * i.color.a;
    // malambot na tagpuan sa lupa at dingding
@if(DEPTH_PREPASS) {
    let there = depth_ndc_to_view_z(prepass_depth(i.pos, 0u));
    let here = depth_ndc_to_view_z(i.pos.z);
    a *= clamp((here - there) / (0.25 + i.k.y * 0.6), 0.0, 1.0);
}
    a *= smoothstep(0.25, 0.9, distance(i.world, view.world_position));
    if a < 0.004 { discard; }
    if kind == 3u {
        return vec4(i.color.rgb * t.rgb * a, a * 0.25);
    }
    // usok na may hugis: normal ng bilog, ilaw ng araw sa gilid at tagos mula sa likod
    let cs = cos(i.k.z);
    let sn = sin(i.k.z);
    let q = vec2(i.uv.x * cs - i.uv.y * sn, i.uv.x * sn + i.uv.y * cs);
    let nz = sqrt(max(1.0 - min(r2, 0.98), 0.02));
    let n = normalize(view.world_from_view[0].xyz * q.x + view.world_from_view[1].xyz * q.y + view.world_from_view[2].xyz * (nz + 0.35));
    let V = normalize(view.world_position - i.world);
    let lit = clamp(dot(n, L) * 0.55 + 0.45, 0.0, 1.0);
    let through = pow(clamp(-dot(V, L), 0.0, 1.0), 6.0) * (1.0 - t.a * 0.6);
    let sky = lights.ambient_color.rgb * view.exposure + vec3(0.34, 0.37, 0.43) * dot(sun, vec3(0.05)) + 0.10;
    let c = i.color.rgb * t.rgb * (sun * (0.085 * lit + 0.22 * through) + sky);
    return vec4(c * a, a);
}
