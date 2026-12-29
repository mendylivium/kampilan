// Huling kulay ng pelikula: mainit na liwanag, malamig na anino, banayad na kurba, dilim sa gilid at pinong butil.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Kulay {
    // kulay ng liwanag (xyz) at lakas (w)
    hi: vec4<f32>,
    // kulay ng anino (xyz) at lakas (w)
    lo: vec4<f32>,
    // x saturation, y contrast, z dilim sa gilid, w butil
    k: vec4<f32>,
    // x = oras
    t: vec4<f32>,
}
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> g: Kulay;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var c = textureSample(screen, smp, in.uv);
    var x = clamp(c.rgb, vec3(0.0), vec3(1.0));
    let l = dot(x, vec3(0.2126, 0.7152, 0.0722));
    // hati ng kulay ayon sa liwanag, pinananatili ang ningning
    let p = sqrt(l);
    let hi = mix(vec3(1.0), g.hi.rgb, g.hi.w * smoothstep(0.30, 0.95, p));
    let lo = mix(vec3(1.0), g.lo.rgb, g.lo.w * (1.0 - smoothstep(0.05, 0.55, p)));
    x *= hi * lo;
    let m = dot(x, vec3(0.2126, 0.7152, 0.0722));
    x *= l / max(m, 1e-4);
    x = max(mix(vec3(l), x, g.k.x), vec3(0.0));
    // kurbang S sa espasyong malapit sa nakikita ng mata
    let q = sqrt(x);
    let s = q * q * (3.0 - 2.0 * q);
    // butil ng pelikula: dito sa espasyong nakikita ng mata, para hindi magkapantal-pantal ang madidilim
    let n = fract(sin(dot(floor(in.position.xy) + fract(g.t.x) * 91.7, vec2(12.9898, 78.233))) * 43758.547) - 0.5;
    let y = max(mix(q, s, g.k.y) + n * g.k.w, vec3(0.0));
    x = y * y;
    let v = in.uv - 0.5;
    x *= 1.0 - g.k.z * smoothstep(0.12, 0.62, dot(v, v) * 1.6);
    return vec4(max(x, vec3(0.0)), c.a);
}
