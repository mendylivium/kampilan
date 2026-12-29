// Mga dahon at damo na gumagalaw sa hangin (depth, normal at anino).
import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, decompress_vertex},
    render::{mesh_functions, view_transformations::position_world_to_clip},
};
import bevy_render::globals::Globals;

@group(0) @binding(1) var<uniform> globals: Globals;

// x = lakas, y = 1 kung damo (nakapako ang ugat), z = bilis
@group(3) @binding(100) var<uniform> wind: vec4<f32>;

@vertex
fn vertex(raw: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(raw, raw.instance_index);
    let m = mesh_functions::get_world_from_local(raw.instance_index);
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, raw.instance_index);
    var w = mesh_functions::mesh_position_local_to_world(m, vec4<f32>(v.position, 1.0));
    let t = globals.time * wind.z;
    let gust = 0.55 + 0.45 * sin(t * 0.37 + w.x * 0.021 + w.z * 0.034);
    let ph = w.x * 0.37 + w.z * 0.29;
    let bend = vec2(sin(t * 1.3 + ph) + 0.45 * sin(t * 3.1 + ph * 2.7), cos(t * 1.1 + ph * 1.3)) * vec2(1.0, 0.6);
    let root = 1.0 - clamp(v.uv.y, 0.0, 1.0);
    let k = wind.x * gust * mix(1.0, root * root * 1.6, wind.y);
    w.x += bend.x * k;
    w.z += bend.y * k;
    w.y -= abs(bend.x) * k * 0.25 * wind.y;
    out.world_position = w;
    out.position = position_world_to_clip(w.xyz);
@if(MOTION_VECTOR_PREPASS) {
    // nasaan ang dahon noong huling frame: kung wala ito, lalabo nang todo ang mga halaman sa motion blur
    var o = mesh_functions::mesh_position_local_to_world(mesh_functions::get_previous_world_from_local(raw.instance_index), vec4<f32>(v.position, 1.0));
    let t2 = (globals.time - globals.delta_time) * wind.z;
    let gust2 = 0.55 + 0.45 * sin(t2 * 0.37 + o.x * 0.021 + o.z * 0.034);
    let ph2 = o.x * 0.37 + o.z * 0.29;
    let bend2 = vec2(sin(t2 * 1.3 + ph2) + 0.45 * sin(t2 * 3.1 + ph2 * 2.7), cos(t2 * 1.1 + ph2 * 1.3)) * vec2(1.0, 0.6);
    let k2 = wind.x * gust2 * mix(1.0, root * root * 1.6, wind.y);
    o.x += bend2.x * k2;
    o.z += bend2.y * k2;
    o.y -= abs(bend2.x) * k2 * 0.25 * wind.y;
    out.previous_world_position = o;
}
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(VERTEX_UVS_A)
    out.uv = v.uv;
@if(VERTEX_UVS_B)
    out.uv_b = v.uv_b;
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(m, v.tangent, raw.instance_index);
@if(VERTEX_COLORS)
    out.color = v.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = raw.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(raw.instance_index, m[3]);
    return out;
}
