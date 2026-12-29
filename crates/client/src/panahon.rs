//! Panahon ng laban: maaraw, mahamog, makulimlim o umuulan. Ang server ang pumipili; dito iginuguhit.
use crate::assets::{Library, Sun};
use crate::fx::{Fx, Sfx};
use crate::isla::{DumiMat, Isla, Kits, LupaMat};
use crate::knob;
use crate::session::{GameMsg, Session};
use crate::settings::{Quality, Settings};
use crate::view::MainCam;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver, Skybox};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use rand::{Rng, SeedableRng};
use shared::net::{ServerMsg, Sky};

/// Itsura ng isang panahon.
struct Look {
    /// Mga file sa assets/env: langit, `_spec` at `_diff`.
    sky: &'static str,
    bright: f32,
    env: f32,
    sun: f32,
    tint: [f32; 3],
    fog: [f32; 3],
    /// Kinang ng araw sa hamog.
    glow: f32,
    /// Hanggang saan nakikita (metro).
    see: f32,
    /// Liwanag sa loob ng mga gusali (naka-bake), kumpara sa maaraw.
    inside: f32,
    wet: f32,
    mist: f32,
    /// Direksyon ng araw, kapareho ng nasa larawan ng langit.
    dir: [f32; 3],
    /// Mga sanaw sa daan na naiwan ng huling ulan.
    pools: f32,
}
fn look(s: Sky) -> Look {
    let day = Look { sky: "ginto", bright: 640.0, env: 490.0, sun: 7200.0, tint: [1.0, 0.92, 0.80], fog: [0.27, 0.355, 0.47], glow: 0.30, see: 5200.0, inside: 1.0, wet: 0.0, mist: 0.0, dir: [-0.590, 0.614, 0.524], pools: 0.0 };
    match s {
        // golden hour: mababa at mainit ang araw, mahahaba ang anino
        Sky::Araw => Look { sky: "ginto", bright: 800.0, env: 900.0, sun: 8200.0, tint: [1.0, 0.70, 0.40], fog: [0.40, 0.345, 0.30], glow: 0.62, see: 4600.0, inside: 0.92, dir: [-0.715, 0.292, 0.635], pools: 0.85, ..day },
        Sky::Hamog => Look { sky: "hamog", bright: 640.0, env: 520.0, sun: 3000.0, tint: [1.0, 0.90, 0.74], fog: [0.415, 0.422, 0.419], glow: 0.55, see: 620.0, inside: 0.9, mist: 0.62, ..day },
        Sky::Kulimlim => Look { sky: "ulap", bright: 620.0, env: 640.0, sun: 1150.0, tint: [0.94, 0.97, 1.0], fog: [0.282, 0.300, 0.319], glow: 0.0, see: 1700.0, inside: 0.85, ..day },
        Sky::Ulan => Look { sky: "ulap", bright: 430.0, env: 470.0, sun: 420.0, tint: [0.90, 0.95, 1.0], fog: [0.196, 0.209, 0.221], glow: 0.0, see: 900.0, inside: 0.65, wet: 1.0, mist: 0.20, ..day },
    }
}

#[derive(Resource)]
pub struct Panahon {
    pub now: Sky,
    shown: Option<Sky>,
    skies: Vec<(&'static str, [Handle<Image>; 3])>,
    /// Kidlat: natitirang segundo ng kislap, at hanggang sa susunod.
    flash: f32,
    next: f32,
    rumble: Vec<f32>,
    /// Nasa ilalim ng bubong ang camera.
    pub roof: bool,
    check: f32,
}

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct UlanMat {
    #[uniform(0)]
    k: Vec4,
}
impl Material for UlanMat {
    fn vertex_shader() -> ShaderRef {
        "shaders/ulan.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/ulan.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
#[derive(Component)]
struct Rain;
#[derive(Component)]
struct Mist(usize);
const MISTS: usize = 49;
const LEVELS: usize = 7;
#[derive(Resource)]
struct MistMats(Vec<Handle<StandardMaterial>>);

pub struct PanahonPlugin;
impl Plugin for PanahonPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<UlanMat>::default()).add_systems(Startup, begin.after(crate::assets::load)).add_systems(Update, (change, clear, rain, mist, thunder).chain());
    }
}

fn begin(mut commands: Commands, server: Res<AssetServer>, lib: Res<Library>, mut meshes: ResMut<Assets<Mesh>>, mut ulan: ResMut<Assets<UlanMat>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let load = |n: &str| ["", "_diff", "_spec"].map(|e| server.load(format!("env/{n}{e}.ktx2")));
    let skies = ["ginto", "hamog", "ulap"].map(|n| (n, load(n))).to_vec();
    commands.insert_resource(Panahon { now: Sky::Araw, shown: None, skies, flash: 0.0, next: 9.0, rumble: vec![], roof: false, check: 0.0 });
    // mga patak: random na pwesto sa loob ng kahon; ang shader ang gumagalaw
    for (part, count) in [(0u64, 900), (1, 1500)] {
        let mut r = rand::rngs::StdRng::seed_from_u64(77 + part);
        let (mut p, mut uv, mut ix) = (vec![], vec![], vec![]);
        for i in 0..count as u32 {
            let c = [r.random::<f32>(), r.random(), r.random()];
            for q in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0f32]] {
                p.push(c);
                uv.push(q);
            }
            let b = i * 4;
            ix.extend([b, b + 1, b + 2, b, b + 2, b + 3, b + 2, b + 1, b, b + 3, b + 2, b]);
        }
        let n = p.len();
        let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix));
        commands.spawn((Rain, Mist(1000 + part as usize), Mesh3d(meshes.add(m)), MeshMaterial3d(ulan.add(UlanMat { k: Vec4::new(0.0, 0.5, 0.0, 0.0) })), NotShadowCaster, NotShadowReceiver, NoFrustumCulling, Transform::default(), Visibility::Hidden));
    }
    // mababang hamog: malalaking malambot na ulap na mabagal na lumulutang
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    let levels: Vec<_> = (0..LEVELS).map(|i| mats.add(StandardMaterial { base_color: Color::NONE, base_color_texture: Some(lib.smoke.clone()), alpha_mode: AlphaMode::Blend, unlit: true, fog_enabled: false, cull_mode: None, depth_bias: i as f32, ..default() })).collect();
    for i in 0..MISTS {
        commands.spawn((Mist(i), Mesh3d(quad.clone()), MeshMaterial3d(levels[0].clone()), NotShadowCaster, NotShadowReceiver, Transform::default(), Visibility::Hidden));
    }
    commands.insert_resource(MistMats(levels));
}

fn change(
    mut p: ResMut<Panahon>, photo: Option<Res<crate::demo::Photo>>, mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, kits: Res<Kits>, mists: Res<MistMats>, mut cam: Query<(&mut DistanceFog, &mut Skybox), With<MainCam>>, mut envs: Query<(&mut EnvironmentMapLight, Has<MainCam>)>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), (With<Sun>, Without<MainCam>)>, mut lupa: ResMut<Assets<LupaMat>>, mut dumi: ResMut<Assets<DumiMat>>, mut mats: ResMut<Assets<StandardMaterial>>, mut count: Local<usize>,
) {
    for m in msgs.read() {
        if let GameMsg::Net(ServerMsg::Sky(s)) = m {
            p.now = *s;
        }
    }
    if session.is_none() {
        p.now = Sky::Araw;
    }
    if let Some(x) = photo {
        p.now = x.sky;
    }
    if let Ok(v) = std::env::var("KMP_PANAHON") {
        p.now = v.parse::<usize>().ok().and_then(|i| Sky::ALL.get(i).copied()).unwrap_or(p.now);
    }
    // ang mga silid ay may sariling ilaw na nalilikha pagkatapos mag-load
    let n = envs.iter().count();
    if p.shown == Some(p.now) && n == *count || !kits.ready() {
        return;
    }
    *count = n;
    p.shown = Some(p.now);
    let l = look(p.now);
    let Some((_, [sky, diff, spec])) = p.skies.iter().find(|s| s.0 == l.sky).cloned() else { return };
    for (mut f, mut b) in &mut cam {
        f.color = Color::linear_rgb(l.fog[0], l.fog[1], l.fog[2]);
        f.directional_light_color = if p.now == Sky::Araw { Color::linear_rgba(1.0, 0.62, 0.28, l.glow) } else { Color::linear_rgba(1.0, 0.80, 0.55, l.glow) };
        f.directional_light_exponent = if p.now == Sky::Hamog { 7.0 } else if p.now == Sky::Araw { 9.0 } else { 14.0 };
        f.falloff = FogFalloff::from_visibility_squared(knob("FOG", l.see));
        (b.image, b.brightness) = (Some(sky.clone()), knob("SKY", l.bright));
    }
    for (mut e, main) in &mut envs {
        (e.diffuse_map, e.specular_map) = (diff.clone(), spec.clone());
        e.intensity = knob("ENV", l.env) * if main { 1.0 } else { 0.22 };
    }
    for (mut s, mut t) in &mut sun {
        t.look_to(-Vec3::from(l.dir), Vec3::Y);
        s.illuminance = knob("SUN", l.sun);
        s.color = Color::linear_rgb(l.tint[0], l.tint[1], l.tint[2]);
    }
    let ids: Vec<_> = lupa.ids().collect();
    for id in ids {
        if let Some(mut m) = lupa.get_mut(id) {
            m.extension.air = Vec4::new(l.wet, l.pools, 0.0, 0.0);
        }
    }
    let lm = knob("LM", 330.0) * l.inside;
    let ids: Vec<_> = dumi.ids().collect();
    for id in ids {
        if let Some(mut m) = dumi.get_mut(id) {
            m.extension.k = Vec4::new(l.wet, 0.0, 0.0, 0.0);
            m.base.lightmap_exposure = lm;
        }
    }
    for (i, h) in mists.0.iter().enumerate() {
        if let Some(mut m) = mats.get_mut(h) {
            let a = 0.20 * l.mist * (i as f32 + 0.5) / LEVELS as f32;
            m.base_color = Color::linear_rgba(l.fog[0] * 1.10, l.fog[1] * 1.10, l.fog[2] * 1.10, a);
        }
    }
}

/// Mula sa himpapawid, manipis ang hamog para kita ang babagsakan; kumakapal lang pagbaba.
fn clear(p: Res<Panahon>, isla: Res<Isla>, mut cam: Query<(&mut DistanceFog, &GlobalTransform), With<MainCam>>, mut last: Local<f32>) {
    let see = look(p.now).see;
    for (mut f, t) in &mut cam {
        let at = t.translation();
        let up = ((at.y - isla.0.height(at.x, at.z).max(0.0) - 14.0) / 110.0).clamp(0.0, 1.0);
        let want = see + (see.max(4600.0) - see) * up.sqrt();
        if (want - *last).abs() > want * 0.004 || p.is_changed() {
            *last = want;
            f.falloff = FogFalloff::from_visibility_squared(knob("FOG", want));
        }
    }
}

/// Ipakita ang patak, at tingnan kung may bubong sa ibabaw.
fn rain(mut p: ResMut<Panahon>, isla: Res<Isla>, set: Res<Settings>, cam: Query<&GlobalTransform, With<MainCam>>, mut q: Query<(&Mist, &mut Visibility, &MeshMaterial3d<UlanMat>), (With<Rain>, Without<crate::assets::ViewModelRoot>)>, mut mats: ResMut<Assets<UlanMat>>, time: Res<Time>, mut fx: Fx, mut near: Local<f32>, photo: Option<Res<crate::demo::Photo>>) {
    let on = look(p.now).wet > 0.0;
    for (m, mut v, _) in &mut q {
        v.set_if_neq(if on && (m.0 == 1000 || set.quality >= Quality::Medium) { Visibility::Inherited } else { Visibility::Hidden });
    }
    if !on {
        return;
    }
    let Ok(c) = cam.single() else { return };
    let eye = c.translation();
    let dt = time.delta_secs();
    p.check -= dt;
    if p.check <= 0.0 {
        p.check = 0.2;
        p.roof = isla.0.raycast(eye, Vec3::Y, 30.0, false).is_some();
    }
    // nasa loob: ang mga patak ay sa labas lang ng bintana makikita
    let want = if p.roof { 5.5 } else { 0.25 };
    let k = if photo.is_some() { 1.0 } else { 1.0 - (-7.0 * dt).exp() };
    if (want - *near).abs() > 0.02 {
        *near += (want - *near) * k;
        for (_, _, m) in &q {
            if let Some(mut m) = mats.get_mut(m) {
                m.k = Vec4::new(*near, 0.55, 0.0, 0.0);
            }
        }
    }
    // tilamsik sa lupa at bubong
    if set.quality >= Quality::Medium && !p.roof {
        let mut r = rand::rng();
        for _ in 0..(dt.min(0.05) * 90.0 + r.random::<f32>()) as i32 {
            let (a, d) = (r.random_range(0.0..std::f32::consts::TAU), r.random_range(0.8..7.5f32));
            let at = eye + Vec3::new(a.cos() * d, 0.0, a.sin() * d);
            let y = isla.0.floor(at, 0.02, eye.y + 6.0).max(0.0);
            if (y - eye.y).abs() < 5.0 {
                fx.puff(at.with_y(y + 0.03), Vec3::Y * 0.5, 0.025, 0.35, 0.16, Color::srgba(0.80, 0.85, 0.90, 0.30));
            }
        }
    }
}

/// Bawat selda ng mundo ay may isang ulap ng hamog; ang mga malapit lang ang iginuguhit.
fn mist(p: Res<Panahon>, isla: Res<Isla>, set: Res<Settings>, mists: Res<MistMats>, cam: Query<&GlobalTransform, With<MainCam>>, mut q: Query<(&Mist, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<Rain>>, time: Res<Time>, dim: Res<crate::isla::Dim>) {
    let on = look(p.now).mist > 0.0 && set.quality >= Quality::Medium && !dim.0;
    let Ok(c) = cam.single() else { return };
    let eye = c.translation();
    const CELL: f32 = 19.0;
    let t = time.elapsed_secs();
    let drift = Vec2::new(t * 0.55, t * 0.23);
    let o = ((eye.xz() - drift) / CELL).floor();
    for (m, mut tf, mut v, mut mat) in &mut q {
        if !on {
            v.set_if_neq(Visibility::Hidden);
            continue;
        }
        let side = 7i32;
        if m.0 as i32 >= side * side {
            continue;
        }
        let cell = o + Vec2::new((m.0 as i32 % side - side / 2) as f32, (m.0 as i32 / side - side / 2) as f32);
        let h = |k: f32| ((cell.x * 12.9898 + cell.y * 78.233 + k * 37.719).sin() * 43758.547).fract().abs();
        let at = cell * CELL + drift + Vec2::new(h(1.0), h(2.0)) * CELL;
        let g = isla.0.height(at.x, at.y).max(0.0);
        let size = 13.0 + 9.0 * h(3.0);
        let pos = Vec3::new(at.x, g + size * 0.16 + 1.2 * h(4.0), at.y);
        let d = pos.distance(eye);
        // lumilitaw at nawawala nang dahan-dahan
        let a = ((d - 5.0) / 10.0).clamp(0.0, 1.0) * ((62.0 - d) / 22.0).clamp(0.0, 1.0) * (0.45 + 0.55 * h(5.0));
        let lv = (a * LEVELS as f32) as usize;
        v.set_if_neq(if a > 0.02 { Visibility::Inherited } else { Visibility::Hidden });
        let hnd = &mists.0[lv.min(LEVELS - 1)];
        if mat.0 != *hnd {
            mat.0 = hnd.clone();
        }
        let to = (eye - pos).with_y(0.0).normalize_or(Vec3::Z);
        *tf = Transform { translation: pos, rotation: Quat::from_rotation_y(to.x.atan2(to.z)), scale: Vec3::new(size * 1.7, size * 0.62, 1.0) };
    }
}

/// Haba ng kidlat (segundo).
const FLASH: f32 = 0.75;
fn thunder(mut p: ResMut<Panahon>, session: Option<Res<Session>>, time: Res<Time>, mut cam: Query<&mut Skybox, With<MainCam>>, mut sun: Query<&mut DirectionalLight, With<Sun>>, mut sfx: Sfx) {
    if p.now != Sky::Ulan || session.is_none() {
        return;
    }
    let dt = time.delta_secs();
    let mut r = rand::rng();
    let mut boom = 0;
    p.rumble.retain_mut(|t| {
        *t -= dt;
        boom += (*t <= 0.0) as i32;
        *t > 0.0
    });
    if boom > 0 {
        sfx.play(if r.random_bool(0.5) { "kulog0" } else { "kulog1" }, r.random_range(0.35..0.75), None);
    }
    p.next -= dt;
    if p.next <= 0.0 {
        p.next = r.random_range(16.0..42.0);
        p.flash = FLASH;
        let wait = r.random_range(0.7..4.0);
        p.rumble.push(wait);
    }
    if p.flash > 0.0 {
        p.flash -= dt;
        let l = look(p.now);
        // isang malambot na liwanag na dahan-dahang humihina, hindi kurap
        let x = 1.0 - (p.flash / FLASH).max(0.0);
        let k = (x / 0.12).min(1.0) * (1.0 - x).max(0.0).powf(1.6);
        for mut b in &mut cam {
            b.brightness = l.bright * (1.0 + 0.9 * k);
        }
        for mut s in &mut sun {
            s.illuminance = l.sun * (1.0 + 3.0 * k);
        }
    }
}
