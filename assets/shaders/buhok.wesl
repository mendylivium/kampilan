// Buhok: dalawang guhit ng kintab na sumusunod sa haba ng hibla (maputi sa ibabaw, may kulay sa loob),
// malambot na lilim, at liwanag na tumatagos sa manipis na dulo kapag nasa likod ang araw.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing, alpha_discard},
    mesh_view_bindings::{view, lights},
    shadows::fetch_directional_shadow,
};

// x = 1 kung bukas
@group(3) @binding(100) var<uniform> k: vec4<f32>;

fn guhit(t: vec3<f32>, h: vec3<f32>, e: f32) -> f32 {
    let d = dot(t, h);
    return smoothstep(-1.0, 0.0, d) * pow(sqrt(max(1.0 - d * d, 0.0)), e);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // direksyon ng hibla: ang v ng UV ay mula ugat hanggang dulo
    let p1 = dpdx(in.world_position.xyz);
    let p2 = dpdy(in.world_position.xyz);
    let u1 = dpdx(in.uv);
    let u2 = dpdy(in.uv);
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    // palabas sa ulo ang normal kahit saang panig ng laso
    let N = normalize(in.world_normal);
    pbr.world_normal = N;
    pbr.N = N;
    var lalim = 1.0;
    @if(VERTEX_COLORS) lalim = min(in.color.r, 1.0);
    var c = apply_pbr_lighting(pbr);
    if k.x > 0.5 && lights.n_directional_lights > 0u {
        var T = (p2 * u1.x - p1 * u2.x) * sign(u1.x * u2.y - u2.x * u1.y);
        let l = length(T);
        T = select(vec3(0.0, 1.0, 0.0), T / max(l, 1e-12), l > 1e-12);
        T = normalize(T - N * dot(T, N) * 0.5);
        let albedo = pbr.material.base_color.rgb;
        let kulay = sqrt(max(albedo, vec3(0.0)));
        let tint = mix(vec3(dot(kulay, vec3(0.333))), kulay, 0.45);
        let L = lights.directional_lights[0].direction_to_light;
        let sun = lights.directional_lights[0].color.rgb * view.exposure;
        let z = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), pbr.world_position);
        let sh = fetch_directional_shadow(0u, pbr.world_position, N, z, pbr.frag_coord.xy);
        // bawat kumpol ay may kaunting lihis kaya hindi tuwid ang guhit ng kintab
        let lihis = 0.055 * sin(in.uv.x * 517.0) + 0.045 * sin(in.uv.x * 1231.0 + 1.7) + 0.03 * sin(in.uv.y * 23.0 + in.uv.x * 90.0);
        let H = normalize(L + pbr.V);
        let nl = clamp(dot(N, L) * 0.70 + 0.30, 0.0, 1.0);
        let r = guhit(normalize(T + N * (0.10 + lihis)), H, 130.0) * 0.050;
        let trt = guhit(normalize(T + N * (-0.16 + lihis)), H, 26.0) * 0.105;
        // kintab mula sa langit para may buhay din sa lilim
        let S = normalize(vec3(0.0, 1.0, 0.0) + pbr.V);
        let langit = guhit(normalize(T + N * lihis), S, 30.0) * clamp(N.y * 0.4 + 0.6, 0.0, 1.0) * 0.020;
        let likod = pow(clamp(dot(-pbr.V, L), 0.0, 1.0), 5.0) * 0.10;
        let e = (vec3(r) + tint * trt) * nl * sh + tint * likod * sh + (vec3(0.30, 0.32, 0.36) + tint * 0.6) * langit + tint * 0.010 * (0.7 + 0.3 * N.y);
        c = vec4(c.rgb + sun * e * lalim, c.a);
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, c);
    return out;
}
