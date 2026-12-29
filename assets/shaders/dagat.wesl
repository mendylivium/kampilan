// Dagat, laguna at ilog: kulay ayon sa lalim, dalawang alon na gumagalaw, at bula sa dalampasigan.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, globals},
};

@group(3) @binding(100) var shape_t: texture_2d<f32>;
@group(3) @binding(101) var shape_s: sampler;
@group(3) @binding(102) var wave_t: texture_2d<f32>;
@group(3) @binding(103) var wave_s: sampler;
@group(3) @binding(104) var<uniform> mirror: mat4x4<f32>;
@group(3) @binding(105) var<uniform> glass: vec4<f32>;
@group(3) @binding(106) var mirror_t: texture_2d<f32>;
@group(3) @binding(107) var mirror_s: sampler;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xz;
    let t = globals.time;
    let uv = p / 2048.0 + 0.5;
    let inside = step(0.0, uv.x) * step(uv.x, 1.0) * step(0.0, uv.y) * step(uv.y, 1.0);
    let bed = mix(-18.0, textureSampleLevel(shape_t, shape_s, uv, 0.0).z, inside);
    let depth = max(-bed, 0.0);
    let dist = distance(in.world_position.xyz, view.world_position);

    let a = textureSample(wave_t, wave_s, p / 9.0 + vec2(t * 0.020, t * 0.013));
    let b = textureSample(wave_t, wave_s, p.yx / 23.0 - vec2(t * 0.011, -t * 0.014));
    let c = textureSample(wave_t, wave_s, p / 3.1 - vec2(t * 0.031, t * 0.022));
    let calm = smoothstep(0.0, 3.0, depth) * 0.7 + 0.3;
    var n = (a.xy * 2.0 - 1.0) * 0.55 + (b.xy * 2.0 - 1.0) * 0.8 + (c.xy * 2.0 - 1.0) * 0.30;
    n *= 0.17 * calm / (1.0 + dist * 0.004);

    // mababaw = turkesa, malalim = bughaw
    let shallow = vec3(0.045, 0.30, 0.29);
    let deep = vec3(0.004, 0.045, 0.085);
    let k = 1.0 - exp(-depth * 0.30);
    var col = mix(shallow, deep, k);
    var alpha = mix(0.10, 0.97, 1.0 - exp(-depth * 0.62));

    // bula: umuusad-urong sa dalampasigan
    let surge = sin(t * 0.55 + b.z * 5.0 + p.x * 0.02 + p.y * 0.017) * 0.22 + 0.42;
    let lace = smoothstep(0.42, 0.62, a.z * 0.55 + c.z * 0.55);
    let foam = (1.0 - smoothstep(surge * 0.55, surge, depth)) * (0.35 + 0.65 * lace) * smoothstep(0.0, 0.05, depth);
    let line = (1.0 - smoothstep(0.0, 0.10, abs(depth - surge - 0.25))) * lace * 0.55;
    let f = clamp(foam + line, 0.0, 1.0) * inside;
    col = mix(col, vec3(0.82, 0.86, 0.86), f);
    alpha = max(alpha, f * 0.9);

    pbr.material.base_color = vec4(col, alpha);
    pbr.material.perceptual_roughness = mix(0.07 + min(dist * 0.00012, 0.16), 0.75, f);
    pbr.material.metallic = 0.0;
    pbr.N = normalize(vec3(n.x, 1.0, n.y));
    var out: FragmentOutput;
    var lit = apply_pbr_lighting(pbr);
    if glass.x > 0.5 && abs(glass.y) < 0.2 {
        // ang nasa ibabaw ng tubig ay pareho ang pwesto sa salamin at sa mata, baligtad lang ang kaliwa at kanan
        let clip = view.clip_from_world * vec4(p.x, 0.0, p.y, 1.0);
        let m_uv = clip.xy / max(clip.w, 0.001) * vec2(-0.5, -0.5) + 0.5 + n * vec2(0.06, 0.09);
        let seen = textureSampleLevel(mirror_t, mirror_s, clamp(m_uv, vec2(0.002), vec2(0.998)), 0.0).rgb;
        let V = normalize(view.world_position - in.world_position.xyz);
        let k2 = 0.02 + 0.98 * pow(1.0 - clamp(dot(V, normalize(vec3(n.x, 1.0, n.y))), 0.0, 1.0), 5.0);
        let s2 = clamp(k2 * 1.1, 0.0, 0.85) * (1.0 - f) * smoothstep(0.02, 0.4, depth);
        lit = vec4(mix(lit.rgb, seen * max(lit.a, 0.5), s2), max(lit.a, s2));
    }
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}
