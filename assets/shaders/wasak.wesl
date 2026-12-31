// Gusaling may butas: gaya ng dumi.wesl, pero nawawala ang mga nawasak na bahagi, basag ang gilid at semento ang loob.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};

struct Wasak {
    // simula ng grid (xyz); w = 1 kung ang nahuhulog lang ang ipapakita
    lo: vec4<f32>,
    // bilang ng bahagi (xyz); w = hanggang dito lang ang ilalim
    n: vec4<f32>,
    // mula mundo pabalik sa dating puwesto
    back: mat4x4<f32>,
    // kulay ng loob; w = 1 kung may loob
    loob: vec4<f32>,
    // x = dumi, y = basa
    k: vec4<f32>,
}
@group(3) @binding(100) var<uniform> ws: Wasak;
@group(3) @binding(101) var buo: texture_3d<f32>;
@group(3) @binding(102) var buo_s: sampler;

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
// Gaano pa kabuo ang puntong ito: mas mababa sa 0.5 ay wala na. Basag-basag ang gilid.
fn natira(p: vec3<f32>) -> f32 {
    let a = vec3(noise3(p * 2.1), noise3(p * 2.1 + 17.0), noise3(p * 2.1 + 41.0)) - 0.5;
    let b = vec3(noise3(p * 6.3 + 5.0), noise3(p * 6.3 + 29.0), noise3(p * 6.3 + 53.0)) - 0.5;
    let q = (p + a * 0.85 + b * 0.34 - ws.lo.xyz) / ws.n.xyz;
    // hindi nawawasak ang pundasyon
    let v = select(textureSampleLevel(buo, buo_s, q, 0.0).r, 1.0, p.y < ws.lo.y + 1.0);
    return select(v, 1.0 - v, ws.lo.w > 0.5);
}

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

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let real = in.world_position.xyz;
    let w = (ws.back * vec4(real, 1.0)).xyz;
    let keep = natira(w);
    if keep < 0.5 || real.y < ws.n.w { discard; }
    var pbr = pbr_input_from_standard_material(in, is_front);
    let base = (ws.back * mesh_functions::get_world_from_local(in.instance_index)[3]);
    let air = vec4(ws.k.y, 0.0, 0.0, 0.0);
    let plain = pbr.material.base_color;
    let gloss = pbr.material.perceptual_roughness;
    let h = w.y - base.y;
    let up = abs(in.world_normal.y);
    let wall = 1.0 - smoothstep(0.35, 0.75, up);
    let side = select(w.x, w.z, abs(in.world_normal.x) > abs(in.world_normal.z));
    let p = mix(vec2(w.x, w.z), vec2(side, w.y), wall) + base.xz * 0.37;
    let far = distance(w, view.world_position);
    let fine = 1.0 - smoothstep(25.0, 90.0, far);

    // malalaking bahid ng kupas
    let big = noise(p * 0.55) * 0.6 + noise(p * 1.7 + 11.0) * 0.4;
    let small = mix(0.5, noise(p * 7.0) * 0.55 + noise(p * 23.0) * 0.45, fine);
    var c = pbr.material.base_color.rgb;
    let l = dot(c, vec3(0.30, 0.59, 0.11));
    c = mix(c, vec3(l), 0.10 + 0.22 * big);
    c *= mix(0.78, 1.06, big) * mix(0.93, 1.05, small);

    // tulo: mahabang patayong guhit na lumalabnaw pababa
    let run = noise(vec2(p.x * 5.5, p.y * 0.28 + 3.0)) * noise(vec2(p.x * 1.9 + 5.0, p.y * 0.13));
    let drip = smoothstep(0.30, 0.62, run) * wall * (0.45 + 0.55 * small);
    c = mix(c, c * vec3(0.50, 0.47, 0.42), drip * 0.60);

    // tilamsik ng putik sa ibaba ng dingding
    let mud = (1.0 - smoothstep(0.05, 0.95, h + (big - 0.5) * 0.9 + (small - 0.5) * 0.35)) * wall * step(-0.6, h);
    c = mix(c, vec3(0.19, 0.145, 0.10) * (0.7 + 0.6 * small), mud * 0.55);

    // lumot at alikabok sa mga patag na ibabaw
    let dust = smoothstep(0.55, 0.80, big + (small - 0.5) * 0.4) * (1.0 - wall);
    c = mix(c, vec3(0.23, 0.215, 0.165), dust * 0.38);

    pbr.material.base_color = vec4(c, pbr.material.base_color.a);
    pbr.material.perceptual_roughness = clamp(pbr.material.perceptual_roughness + 0.22 * max(mud, max(dust, drip * 0.5)), 0.05, 1.0);
    // basang bubong at labas na dingding
    let soak = air.x * max(smoothstep(2.2, 2.6, h) * (1.0 - wall), 0.45 * wall * drip);
    pbr.material.base_color = vec4(pbr.material.base_color.rgb * (1.0 - 0.30 * soak), pbr.material.base_color.a);
    pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.24, soak * 0.8);
    if ws.k.x < 0.5 {
        // salamin, ilaw at iba pang walang dumi
        pbr.material.base_color = plain;
        pbr.material.perceptual_roughness = gloss;
    }
    if ws.loob.w > 0.5 {
        // uling at basag malapit sa butas
        let edge = 1.0 - smoothstep(0.52, 0.86, keep);
        let grit = noise3(w * 9.0) * 0.6 + noise3(w * 31.0) * 0.4;
        var rgb = pbr.material.base_color.rgb;
        rgb = mix(rgb, rgb * 0.42, edge * (0.45 + 0.55 * noise3(w * 3.1)));
        let crack = smoothstep(0.050, 0.0, abs(noise3(w * 3.7 + 9.0) - 0.5)) * smoothstep(0.98, 0.70, keep);
        rgb *= 1.0 - 0.72 * crack;
        // lagas na palitada sa mismong gilid
        let bare = smoothstep(0.62, 0.54, keep + (grit - 0.5) * 0.12);
        rgb = mix(rgb, ws.loob.rgb * (0.55 + 0.7 * grit), bare);
        var rough = mix(pbr.material.perceptual_roughness, 0.96, max(bare, edge * 0.7));
        var metal = pbr.material.metallic * (1.0 - bare);
        if !is_front {
            // loob ng dingding: magaspang na semento, hindi guwang
            let row = smoothstep(0.42, 0.50, abs(fract(w.y * 5.0) - 0.5));
            rgb = ws.loob.rgb * (0.40 + 0.55 * grit) * (1.0 - 0.35 * row);
            let e = normalize(view.world_position - real);
            let tilt = vec3(noise3(w * 7.0), noise3(w * 7.0 + 13.0), noise3(w * 7.0 + 27.0)) - 0.5;
            pbr.N = normalize(e + vec3(0.0, 0.35, 0.0) + tilt * 1.5);
            pbr.world_normal = pbr.N;
            rough = 0.97;
            metal = 0.0;
        }
        pbr.material.base_color = vec4(rgb, 1.0);
        pbr.material.perceptual_roughness = rough;
        pbr.material.metallic = metal;
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
