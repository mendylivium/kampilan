// Lupa ng isla: walong patong na hinahalo ayon sa dalisdis, taas, kagubatan at mga kalsada.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, globals},
};

@group(3) @binding(100) var color_t: texture_2d_array<f32>;
@group(3) @binding(101) var color_s: sampler;
@group(3) @binding(102) var normal_t: texture_2d_array<f32>;
@group(3) @binding(103) var splat_t: texture_2d<f32>;
@group(3) @binding(104) var splat_s: sampler;
@group(3) @binding(105) var macro_t: texture_2d<f32>;
@group(3) @binding(106) var shape_t: texture_2d<f32>;
// x = basa (0 tuyo, 1 umuulan)
// y = sanaw na naiwan kahit tuyo na ang paligid
@group(3) @binding(107) var<uniform> air: vec4<f32>;
// salamin ng tubig (planar reflection): x bukas, y taas ng ibabaw, z umuulan
@group(3) @binding(108) var<uniform> mirror: mat4x4<f32>;
@group(3) @binding(109) var<uniform> glass: vec4<f32>;
@group(3) @binding(110) var mirror_t: texture_2d<f32>;
@group(3) @binding(111) var mirror_s: sampler;

const MAP: f32 = 2048.0;

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

struct Sum { c: vec3<f32>, n: vec2<f32>, r: f32, w: f32 }

// `w` ay pinatatalas ng liwanag ng texture para mukhang nagsisiksikan ang mga patong, hindi lang nagfe-fade
fn add(s: Sum, layer: i32, w: f32, p: vec2<f32>, tile: f32, dx: vec2<f32>, dy: vec2<f32>, tint: vec3<f32>, bump: f32) -> Sum {
    if w < 0.02 {
        return s;
    }
    let uv = p / tile;
    let c = textureSampleGrad(color_t, color_s, uv, layer, dx / tile, dy / tile).rgb;
    let n = textureSampleGrad(normal_t, color_s, uv, layer, dx / tile, dy / tile).rgb;
    // ikalawang laki para hindi halata ang pag-uulit
    let far = textureSampleGrad(color_t, color_s, uv.yx * 0.173 + 0.37, layer, dx.yx * 0.173 / tile, dy.yx * 0.173 / tile).rgb;
    let mean = textureSampleLevel(color_t, color_s, uv, layer, 9.0).rgb;
    let col = c * clamp(far / max(mean, vec3(0.01)), vec3(0.55), vec3(1.7)) * tint;
    let k = w * w * (0.35 + 1.6 * dot(c, vec3(0.33)) / max(dot(mean, vec3(0.33)), 0.01));
    var o = s;
    o.c += col * k;
    o.n += (n.xy * 2.0 - 1.0) * k * bump;
    o.r += n.z * k;
    o.w += k;
    return o;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xz;
    let uv = p / MAP + 0.5;
    let shape = textureSampleLevel(shape_t, splat_s, uv, 0.0);
    let N = normalize(vec3(shape.x, sqrt(max(1.0 - shape.x * shape.x - shape.y * shape.y, 0.02)), shape.y));
    let h = in.world_position.y;
    let dist = distance(in.world_position.xyz, view.world_position);
    let n1 = noise(p * 0.21) * 0.6 + noise(p * 0.83) * 0.4;
    let n2 = noise(p * 0.043 + 7.0);
    let edge = vec2(noise(p * 1.3) - 0.5, noise(p * 1.3 + 31.0) - 0.5) * 1.1 / MAP;
    let s = textureSampleLevel(splat_t, splat_s, uv + edge, 0.0);
    let m = textureSampleLevel(macro_t, splat_s, uv, 0.0).rgb;

    let slope = 1.0 - N.y;
    var rest = 1.0;
    // aspalto: may basag na gilid
    let paved = (1.0 - s.r) * 12.0;
    let asph = 1.0 - smoothstep(2.9, 3.5, paved + (n1 - 0.5) * 1.0);
    rest *= 1.0 - asph;
    let shoulder = 1.0 - smoothstep(3.4, 5.4, paved + (n1 - 0.5) * 2.4);
    let road = 1.0 - smoothstep(1.7, 3.3, (1.0 - s.g) * 8.0 + (n1 - 0.5) * 1.7);
    // damo sa gitna ng daanang lupa
    let crown = 1.0 - smoothstep(0.15, 0.65, (1.0 - s.g) * 8.0);
    let dirt = max(road * (1.0 - 0.55 * crown), shoulder) * rest;
    rest *= 1.0 - dirt;
    let sand = (1.0 - smoothstep(1.7, 3.3, h + (n2 - 0.5) * 1.8)) * rest;
    rest *= 1.0 - sand;
    let rock = smoothstep(0.24, 0.40, slope + (n1 - 0.5) * 0.10) * rest;
    rest *= 1.0 - rock;
    let mud = smoothstep(0.35, 0.75, s.a) * (1.0 - smoothstep(0.03, 0.10, slope)) * rest;
    let forest = smoothstep(0.30, 0.75, s.b + (n1 - 0.5) * 0.45) * (rest - mud);
    let dry = clamp(smoothstep(0.42, 0.80, m.r + (n1 - 0.5) * 0.5) + smoothstep(90.0, 150.0, h) * 0.5 + smoothstep(0.10, 0.22, slope) * 0.6, 0.0, 1.0) * (rest - mud - forest);
    let grass = max(rest - mud - forest - dry, 0.0);

    let dx = dpdx(p);
    let dy = dpdy(p);
    let dh = vec2(dpdx(h), dpdy(h));
    let vary = 0.86 + 0.28 * m.b;
    var q = Sum(vec3(0.0), vec2(0.0), 0.0, 0.0001);
    q = add(q, 0, grass, p, 2.6, dx, dy, vec3(1.02, 1.0, 0.92) * vary, 1.0);
    q = add(q, 1, dry, p, 3.1, dx, dy, vec3(0.98, 1.0, 0.88) * vary, 1.0);
    q = add(q, 2, forest, p, 3.4, dx, dy, vec3(0.80, 0.98, 0.68), 1.0);
    q = add(q, 4, sand, p, 3.2, dx, dy, vec3(1.0), 0.8);
    q = add(q, 5, dirt, p, 3.0, dx, dy, vec3(0.94), 1.0);
    q = add(q, 6, asph, p, 3.6, dx, dy, vec3(0.94, 0.92, 0.84), 1.0);
    q = add(q, 7, mud * 0.35, p, 3.3, dx, dy, vec3(0.70), 1.0);
    // palayan: berdeng palay na may sumisilip na putik
    q = add(q, 0, mud * 0.9, p, 1.9, dx, dy, vec3(0.85, 1.12, 0.45), 1.0);
    if rock > 0.02 {
        // bangin: ilapat mula sa gilid para hindi mabatak
        let a = abs(N);
        let side = select(vec2(in.world_position.x, -h), vec2(in.world_position.z, -h), a.x > a.z);
        let sx = select(vec2(dx.x, -dh.x), vec2(dx.y, -dh.x), a.x > a.z);
        let sy = select(vec2(dy.x, -dh.y), vec2(dy.y, -dh.y), a.x > a.z);
        q = add(q, 3, rock, side, 5.5, sx, sy, vec3(1.0, 0.97, 0.92), 1.4);
    }
    var c = q.c / max(q.w, 0.0001);
    var rough = q.r / max(q.w, 0.0001);
    let tn = q.n / max(q.w, 0.0001) * mix(1.0, 0.35, smoothstep(40.0, 220.0, dist));
    // basang buhangin sa gilid ng tubig
    let wet = 1.0 - smoothstep(0.25, 0.75, h + (n1 - 0.5) * 0.25);
    c *= 1.0 - 0.45 * wet;
    rough = mix(rough, 0.22, wet * 0.8);
    // ulan: mas madilim ang basang lupa, may mga sanaw sa mga daan at patag
    var pool = 0.0;
    if air.x + air.y > 0.0 {
        let hard = clamp(asph + dirt, 0.0, 1.0);
        let dip = noise(p * 0.33 + 3.0) * 0.6 + noise(p * 1.1 + 9.0) * 0.4;
        // tumila na ang ulan: sa mga daan at mababaw na lubak na lang may tubig, may basang gilid
        let low = mix(0.585, 0.56, air.x);
        pool = smoothstep(low, low + mix(0.045, 0.10, air.x), dip) * mix(hard, 0.35 + 0.65 * hard, air.x) * (1.0 - smoothstep(0.02, 0.06, slope)) * max(air.x, air.y);
        let damp = smoothstep(low - 0.10, low, dip) * hard * air.y * (1.0 - air.x);
        c *= mix(1.0, 0.60, damp);
        rough = mix(rough, 0.40, damp * 0.8);
        c *= mix(1.0, 0.62, air.x * (0.55 + 0.45 * hard));
        c = mix(c, c * 0.55, pool);
        rough = mix(mix(rough, 0.42, air.x * (0.45 + 0.4 * hard)), 0.07, pool);
    }

    pbr.material.base_color = vec4(c, 1.0);
    pbr.material.perceptual_roughness = clamp(max(rough, 0.62 - 0.45 * max(max(wet, pool * 1.3), air.x * 1.25)), mix(0.18, 0.06, max(air.x, pool)), 1.0);
    pbr.material.metallic = 0.0;
    pbr.material.reflectance = vec3(mix(0.16, 0.45, max(max(wet, pool), asph * 0.7)));
    pbr.diffuse_occlusion *= m.g;
    pbr.N = normalize(vec3(N.x + tn.x * (1.0 - pool), N.y, N.z - tn.y * (1.0 - pool)));
    var out: FragmentOutput;
    var lit = apply_pbr_lighting(pbr);
    if glass.x > 0.5 && max(pool, wet * 0.6 * step(0.0, h)) > 0.02 {
        // kunin ang baligtad na mundo; malumanay na alon, at talsik kapag umuulan
        let t = globals.time;
        let rip = vec2(noise(p * 5.0 + t * 0.7) - 0.5, noise(p * 5.0 - t * 0.6 + 17.0) - 0.5) * 0.010 + vec2(noise(p * 26.0 + t * 7.0) - 0.5, noise(p * 26.0 - t * 6.0) - 0.5) * 0.045 * glass.z;
        // ang nasa ibabaw ng tubig ay pareho ang pwesto sa salamin at sa mata, baligtad lang ang kaliwa at kanan
        let clip = view.clip_from_world * vec4(p.x, glass.y, p.y, 1.0);
        let m_uv = clip.xy / max(clip.w, 0.001) * vec2(-0.5, -0.5) + 0.5 + rip;
        let seen = textureSampleLevel(mirror_t, mirror_s, clamp(m_uv, vec2(0.002), vec2(0.998)), 0.0).rgb;
        let V = normalize(view.world_position - in.world_position.xyz);
        let f = 0.04 + 0.96 * pow(1.0 - clamp(V.y, 0.0, 1.0), 4.0);
        let near = 1.0 - smoothstep(0.35, 0.9, abs(h - glass.y));
        lit = vec4(mix(lit.rgb, seen, clamp(f * 1.15, 0.0, 0.92) * max(pool, wet * 0.6 * step(0.0, h)) * near), lit.a);
    }
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}
