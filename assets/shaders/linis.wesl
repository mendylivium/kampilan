// Bantay sa sirang pixel (NaN, walang hanggan o sobrang liwanag) bago ang motion blur at bloom.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Linis {
    k: vec4<f32>,
}
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> g: Linis;

// sa mga bit tumitingin: ang `x != x` ay inaalis ng ibang driver
fn bad(x: f32) -> bool {
    return (bitcast<u32>(x) & 0x7f800000u) == 0x7f800000u;
}
fn kuha(p: vec2<i32>) -> vec4<f32> {
    let c = textureLoad(screen, clamp(p, vec2(0), vec2<i32>(textureDimensions(screen)) - 1), 0);
    if bad(c.r) || bad(c.g) || bad(c.b) {
        return vec4(0.0);
    }
    return vec4(clamp(c.rgb, vec3(0.0), vec3(g.k.x)), 1.0);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let c = kuha(p);
    if c.a > 0.5 {
        return c;
    }
    if g.k.y > 0.5 {
        return vec4(40.0, 0.0, 40.0, 1.0);
    }
    // kunin ang kulay ng mga katabi
    var s = vec4(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            s += kuha(p + vec2(x, y) * 2);
        }
    }
    return vec4(s.rgb / max(s.a, 1.0), 1.0);
}
