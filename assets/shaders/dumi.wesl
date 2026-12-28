// Dumi at kupas sa mga gusali: putik sa ibaba, tulo ng ulan sa dingding, at hindi pantay na kulay.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};

// x = basa (0 tuyo, 1 umuulan)
@group(3) @binding(100) var<uniform> air: vec4<f32>;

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
    var pbr = pbr_input_from_standard_material(in, is_front);
    let w = in.world_position.xyz;
    let base = mesh_functions::get_world_from_local(in.instance_index)[3];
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
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
