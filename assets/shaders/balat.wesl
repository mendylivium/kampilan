// Balat ng mga tauhan: subsurface scattering. Kumakalat ang liwanag sa loob ng balat, kaya malambot at mamula-mula
// ang gilid ng anino, at tumatagos ang araw sa tenga, ilong at mga daliri kapag nasa likod.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, lights},
    shadows::fetch_directional_shadow,
};

// x = 1 kung bukas
@group(3) @binding(100) var<uniform> k: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    // walang metal sa tauhan: ang channel na ito ay maskara ng balat
    let skin = smoothstep(0.2, 0.7, pbr.material.metallic) * k.x;
    pbr.material.metallic = 0.0;
    let albedo = pbr.material.base_color.rgb;
    let N = pbr.N;
    // hindi matalas ang mga guhit ng balat sa ilalim ng malambot na liwanag
    pbr.N = normalize(mix(N, pbr.world_normal, skin * 0.30));
    var c = apply_pbr_lighting(pbr);
    if skin > 0.01 && lights.n_directional_lights > 0u {
        let L = lights.directional_lights[0].direction_to_light;
        let sun = lights.directional_lights[0].color.rgb * view.exposure;
        let z = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), pbr.world_position);
        let sh = fetch_directional_shadow(0u, pbr.world_position, pbr.world_normal, z, pbr.frag_coord.xy);
        let d = dot(N, L);
        // pula ang pinakamalayong nararating sa loob ng balat, asul ang pinakamalapit
        let w = vec3(0.48, 0.18, 0.09);
        let wrap = max((vec3(d) + w) / (vec3(1.0) + w), vec3(0.0));
        let bleed = max(wrap * wrap - vec3(max(d, 0.0)), vec3(0.0)) * vec3(1.0, 0.42, 0.25);
        let edge = sh * (1.0 - sh) * 4.0 * vec3(0.05, 0.012, 0.005) * max(d, 0.0);
        // araw sa likod: kumikinang ang manipis na bahagi at ang gilid
        let H = normalize(L + pbr.world_normal * 0.45);
        let through = pow(clamp(dot(pbr.V, -H), 0.0, 1.0), 5.0);
        let rim = pow(1.0 - clamp(dot(pbr.world_normal, pbr.V), 0.0, 1.0), 2.5) * clamp(0.35 - dot(pbr.V, L), 0.0, 1.0);
        let back = (through * 0.55 + rim * 0.35) * vec3(1.0, 0.30, 0.13);
        let e = bleed * mix(0.30, 1.0, sh) + edge + back * mix(0.25, 1.0, sh);
        c = vec4(c.rgb + albedo * sun * e * 0.3183 * skin * 1.25, c.a);
    }
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, c);
    return out;
}
