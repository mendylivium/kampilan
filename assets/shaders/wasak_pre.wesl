// Depth, normal at anino ng gusaling may butas: kaparehong putol ng wasak.wesl.
import bevy_pbr::{
    prepass::io as prepass_io,
    render::{pbr_functions, pbr_prepass_functions},
};

struct Wasak {
    // simula ng grid (xyz); w = 1 kung ang nahuhulog lang ang ipapakita
    lo: vec4<f32>,
    // bilang ng bahagi (xyz); w = hanggang dito lang ang ilalim
    n: vec4<f32>,
    // mula mundo pabalik sa dating puwesto
    back: mat4x4<f32>,
    // kulay ng loob; w = 1 kung may loob
    loob: vec4<f32>,
    // x = dumi, y = basa
    k: vec4<f32>,
}
@group(3) @binding(100) var<uniform> ws: Wasak;
@group(3) @binding(101) var buo: texture_3d<f32>;
@group(3) @binding(102) var buo_s: sampler;

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
// Gaano pa kabuo ang puntong ito: mas mababa sa 0.5 ay wala na. Basag-basag ang gilid.
fn natira(p: vec3<f32>) -> f32 {
    let a = vec3(noise3(p * 2.1), noise3(p * 2.1 + 17.0), noise3(p * 2.1 + 41.0)) - 0.5;
    let b = vec3(noise3(p * 6.3 + 5.0), noise3(p * 6.3 + 29.0), noise3(p * 6.3 + 53.0)) - 0.5;
    let q = (p + a * 0.85 + b * 0.34 - ws.lo.xyz) / ws.n.xyz;
    // hindi nawawasak ang pundasyon
    let v = select(textureSampleLevel(buo, buo_s, q, 0.0).r, 1.0, p.y < ws.lo.y + 1.0);
    return select(v, 1.0 - v, ws.lo.w > 0.5);
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput, @builtin(front_facing) is_front: bool) -> prepass_io::FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);
    let real = in.world_position.xyz;
    if natira((ws.back * vec4(real, 1.0)).xyz) < 0.5 || real.y < ws.n.w { discard; }
    var out: prepass_io::FragmentOutput;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(NORMAL_PREPASS)
    out.normal = vec4(select(-in.world_normal, in.world_normal, is_front) * 0.5 + vec3(0.5), 1.0);
@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(in.world_position, in.previous_world_position);
    return out;
}
@else
@fragment
fn fragment(in: prepass_io::VertexOutput) {
    let real = in.world_position.xyz;
    if natira((ws.back * vec4(real, 1.0)).xyz) < 0.5 || real.y < ws.n.w { discard; }
}
