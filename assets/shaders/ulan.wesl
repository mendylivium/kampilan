// Ulan: manipis na guhit na nakapako sa mundo at umiikot sa loob ng kahon sa paligid ng camera. Isang draw call.
import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    view_transformations::position_world_to_clip,
    mesh_view_bindings::{globals, view},
};

// x = pinakamalapit na patak (metro; mas malayo kapag nasa ilalim ng bubong), y = linaw
@group(3) @binding(0) var<uniform> k: vec4<f32>;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) a: f32,
}

@vertex
fn vertex(raw: Vertex) -> Out {
    let v = decompress_vertex(raw, raw.instance_index);
    let box = vec3(26.0, 15.0, 26.0);
    let c = view.world_position;
    let fall = vec3(1.7, -15.0 - 4.5 * fract(v.position.x * 71.3), 0.8);
    // balutin ang oras para hindi maubos ang precision
    let p = v.position * box + fall * globals.time;
    let q = (fract((p - c) / box) - 0.5) * box;
    let dir = normalize(fall);
    let side = normalize(cross(dir, q));
    let d = length(q.xz);
    let e = v.uv * 2.0 - 1.0;
    let w = c + q + dir * e.y * 0.30 + side * e.x * 0.0040 * (1.0 + d * 0.16);
    var o: Out;
    o.pos = position_world_to_clip(w);
    o.uv = e;
    o.a = k.y * smoothstep(k.x, k.x + 1.2, d) * (1.0 - smoothstep(9.0, 12.8, d));
    return o;
}

@fragment
fn fragment(i: Out) -> @location(0) vec4<f32> {
    let f = (1.0 - abs(i.uv.y)) * (1.0 - i.uv.x * i.uv.x);
    return vec4(vec3(0.62, 0.66, 0.70), i.a * f);
}
