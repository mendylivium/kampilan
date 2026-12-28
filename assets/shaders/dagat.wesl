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
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
