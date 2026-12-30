// Tanaw sa goggles ng FPV drone: analog na video na may static, punit na linya, kulay na naghihiwalay, at bilog na lente.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Fpv {
    // x oras, y static (0-1), z video ba ng drone (0-1), w takip ng goggles (0-1)
    a: vec4<f32>,
    // x lapad/taas ng screen, y binhi ng kisap, zw wala
    b: vec4<f32>,
}
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> g: Fpv;

fn h1(x: f32) -> f32 {
    return fract(sin(x * 127.1 + 11.7) * 43758.547);
}
fn h2(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn alon(x: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    return mix(h1(i), h1(i + 1.0), f * f * (3.0 - 2.0 * f));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let t = g.a.x;
    let wide = g.b.x;
    var c = textureSampleLevel(screen, smp, in.uv, 0.0).rgb;
    if g.a.z > 0.5 {
        let bad = clamp(g.a.y, 0.0, 1.0);
        // 30 na larawan bawat segundo, gaya ng analog na camera
        let shot = floor(t * 30.0) + g.b.y;
        // bilog na lente
        let e = in.uv * 2.0 - 1.0;
        let r = dot(e * vec2(1.0, 1.0 / wide * 1.35), e * vec2(1.0, 1.0 / wide * 1.35));
        var p = e * (1.0 + 0.055 * r + 0.018 * r * r) * 0.878;
        // gumugulong ang larawan kapag halos wala nang signal
        let roll = max(bad - 0.62, 0.0) * 2.6;
        p.y += (alon(t * 2.3) - 0.35) * roll * step(0.55, alon(t * 1.1 + 9.0));
        if p.y > 1.0 { p.y -= 2.0; }
        if p.y < -1.0 { p.y += 2.0; }
        // punit: buong hanay ng linya ang nadudulas pakaliwa o pakanan
        let line = floor((p.y * 0.5 + 0.5) * 288.0);
        let band = floor(line / (3.0 + 9.0 * h1(shot)));
        let tear = h2(vec2(band, shot));
        let rip = step(1.0 - bad * 0.75, tear) * (h2(vec2(band, shot + 7.0)) - 0.5) * (0.03 + 0.30 * bad * bad);
        let shake = (h2(vec2(line, shot)) - 0.5) * (0.0010 + 0.020 * bad);
        // guhit na gumagapang pataas
        let bar = fract(p.y * 0.5 + 0.5 + t * 0.13);
        let hum = smoothstep(0.0, 0.10, bar) * smoothstep(0.22, 0.10, bar);
        p.x += rip + shake + hum * 0.006 * (0.4 + bad);
        let uv = p * 0.5 + 0.5;
        // malabo pahiga ang analog, at nahuhuli ang kulay sa liwanag
        let px = 1.0 / 560.0;
        let split = 0.0022 + 0.010 * bad;
        let s0 = textureSampleLevel(screen, smp, uv, 0.0).rgb;
        let s1 = textureSampleLevel(screen, smp, uv - vec2(px, 0.0), 0.0).rgb;
        let s2 = textureSampleLevel(screen, smp, uv + vec2(px, 0.0), 0.0).rgb;
        let hue = (textureSampleLevel(screen, smp, uv - vec2(split, 0.0), 0.0).rgb + textureSampleLevel(screen, smp, uv - vec2(split * 2.2, 0.0), 0.0).rgb) * 0.5;
        let w = vec3(0.30, 0.59, 0.11);
        let base = (s0 + s1 * 0.6 + s2 * 0.6) / 2.2;
        // sobrang talas ng gilid
        let y = dot(base, w) + dot(s0 * 2.0 - s1 - s2, w) * 0.45;
        // nawawala ang kulay kapag mahina ang signal
        let sat = 0.86 * (1.0 - smoothstep(0.35, 0.85, bad)) * mix(1.0, step(0.25, h2(vec2(band, shot + 3.0))), smoothstep(0.25, 0.6, bad));
        c = vec3(y) + (hue - vec3(dot(hue, w))) * sat;
        c = mix(vec3(0.045, 0.050, 0.060), c * 1.10, 0.94);
        c *= 1.0 + hum * 0.10;
        // butil na pahaba, dalawang pixel ang lapad
        let cell = vec2(floor(in.position.x / 2.5), floor(in.position.y / 1.5));
        let grain = h2(cell + vec2(h1(shot) * 913.0, h1(shot + 5.0) * 677.0));
        c += (grain - 0.5) * (0.055 + 0.12 * bad);
        // static: mga puting guhit na dumarami habang lumalayo
        let dash = h2(vec2(floor(in.position.x / 14.0) + h1(shot + 2.0) * 311.0, line + h1(shot) * 97.0));
        let spark = step(1.0 - bad * bad * 0.17 - 0.0004, dash);
        c = mix(c, vec3(0.35 + 0.65 * grain), spark * 0.85);
        let snow = smoothstep(0.42, 1.0, bad);
        let gust = mix(0.75, 1.0, h2(vec2(floor(line / 24.0), shot)));
        c = mix(c, vec3(grain * grain * 0.95 + 0.02), clamp(snow * gust * 1.12, 0.0, 1.0));
        // mga linya ng tubo, dilim sa gilid, at bilugang sulok ng display
        c *= 0.93 + 0.07 * cos(in.position.y * 3.14159);
        c *= 1.0 - 0.42 * smoothstep(0.35, 1.7, r);
        let q = abs(e) - vec2(1.0 - 0.085 / wide * 1.2, 1.0 - 0.085);
        let edge = length(max(q, vec2(0.0)) * vec2(wide, 1.0)) - 0.080;
        c *= 1.0 - smoothstep(-0.012, 0.004, edge);
        c = max(c, vec3(0.0));
    }
    // goggles na bumababa sa mata: madilim na goma na may butas para sa ilong
    let k = g.a.w;
    if k > 0.001 {
        let x = (in.uv.x - 0.5) * wide;
        let nose = 0.30 * exp(-x * x * 26.0);
        let low = -0.12 + k * 1.50 - nose * (1.0 - k * 0.6);
        let d = low - in.uv.y;
        let dark = smoothstep(-0.035, 0.10, d);
        let rim = exp(-pow((d - 0.03) * 26.0, 2.0)) * 0.05 * (1.0 - k);
        c = c * (1.0 - dark) + vec3(rim, rim * 1.03, rim * 1.08);
        c *= 1.0 - smoothstep(0.75, 1.0, k);
    }
    return vec4(c, 1.0);
}
