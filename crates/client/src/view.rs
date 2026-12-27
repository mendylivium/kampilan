//! Camera, langit, araw, at ang baril na hawak sa unang-taong view.
use crate::assets::{Camo, InHand, Library, SUN_DIR, Sun, ViewModelRoot};
use crate::fx::{Fx, Sfx};
use crate::session::{Eye, GameMsg, Session, Wish};
use crate::settings::{Quality, Settings};
use crate::{Screen, Typing, knob};
use bevy::audio::SpatialListener;
use bevy::anti_alias::{contrast_adaptive_sharpening::ContrastAdaptiveSharpening, smaa::{Smaa, SmaaPreset}};
use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfMaterialName;
use bevy::input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, FogVolume, LightProbe, Skybox, VolumetricFog, VolumetricLight};
use bevy::pbr::{ContactShadows, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel};
use bevy::post_process::bloom::Bloom;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use shared::*;
use std::collections::HashMap;

#[derive(Component)]
pub struct MainCam;
#[derive(Component)]
pub struct MuzzleLight;

pub struct Marks {
    pub muzzle: Vec3,
    pub sight: Vec3,
    pub grip_r: Vec3,
    pub grip_l: Vec3,
}
/// Kapareho ng mga marker sa tools/blender/guns.py, nasa Bevy axes na.
pub fn marks(w: WeaponId) -> Marks {
    let m = |v: [f32; 15]| {
        let p = |i: usize| Vec3::new(v[i], v[i + 2], -v[i + 1]);
        Marks { muzzle: p(0), sight: p(3), grip_r: p(9), grip_l: p(12) }
    };
    match w {
        WeaponId::Ar4 => m([0., 0.52, 0.036, 0., -0.02, 0.093, 0.02, 0.045, 0.035, 0., -0.045, -0.05, 0., 0.235, 0.026]),
        WeaponId::Rk7 => m([0., 0.56, 0.018, 0., -0.02, 0.0835, 0.02, 0.03, 0.04, 0., -0.06, -0.055, 0., 0.235, -0.0]),
        WeaponId::Sm9 => m([0., 0.262, 0.024, 0., -0.025, 0.093, 0.022, 0.035, 0.03, 0., -0.052, -0.055, 0., 0.118, -0.055]),
        WeaponId::Lr7 => m([0., 0.68, 0.028, 0., -0.16, 0.083, 0.02, 0.02, 0.032, 0., -0.125, -0.06, 0., 0.2, -0.006]),
        WeaponId::P12 => m([0., 0.135, 0.033, 0., -0.05, 0.0555, 0.016, 0.04, 0.042, 0., -0.025, -0.045, -0.012, -0.012, -0.062]),
        WeaponId::Bolo => m([0., 0.4, 0., 0., 0., 0.05, 0., 0., 0., 0., -0.065, 0., 0., 0., 0.]),
        WeaponId::Frag => m([0., 0.05, 0., 0., 0., 0.05, 0., 0., 0., 0., 0., 0., 0., 0., 0.]),
    }
}
pub fn left_hand(w: WeaponId) -> Option<&'static str> {
    match w {
        WeaponId::Ar4 | WeaponId::Rk7 | WeaponId::Lr7 => Some("hand_l_cup"),
        WeaponId::Sm9 | WeaponId::P12 => Some("hand_l_grip"),
        _ => None,
    }
}

#[derive(Component)]
pub struct ViewModel {
    w: WeaponId,
    nodes: HashMap<String, Entity>,
}

/// Mga spring at timer ng view model.
#[derive(Resource, Default)]
pub struct Feel {
    pub kick: f32,
    kick_v: f32,
    sway: Vec2,
    bob: f32,
    pub swing: f32,
    drop: f32,
    flash: f32,
    pub shake: f32,
    dead: f32,
    pub muzzle_world: Vec3,
    pub yaw_rate: Vec2,
}

/// Ang baril ay iginuguhit na maliit at malapit sa mata para hindi tumagos sa pader; pareho lang ang itsura sa screen.
const GUN_SCALE: f32 = 0.35;
#[derive(Component)]
pub struct GunPivot;

pub fn setup(mut commands: Commands, server: Res<AssetServer>, lib: Res<Library>) {
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(GlobalAmbientLight::NONE);
    let env = |n: &str, intensity: f32| EnvironmentMapLight {
        diffuse_map: server.load(format!("env/{n}_diff.ktx2")),
        specular_map: server.load(format!("env/{n}_spec.ktx2")),
        intensity,
        affects_lightmapped_mesh_diffuse: false,
        ..default()
    };
    let section = |saturation: f32, contrast: f32, gamma: f32| ColorGradingSection { saturation, contrast, gamma, ..default() };
    commands
        .spawn((
            (MainCam, Camera3d::default(), Hdr, Msaa::Off, Smaa { preset: SmaaPreset::High }),
            Projection::from(PerspectiveProjection { near: 0.02, far: 420.0, ..default() }),
            Tonemapping::AgX,
            Exposure { ev100: 9.7 },
            ColorGrading {
                global: ColorGradingGlobal { exposure: knob("EXP", 1.08), post_saturation: knob("SAT", 1.24), temperature: knob("TEMP", 0.0), ..default() },
                shadows: section(1.0, knob("CSH", 1.0), knob("GSH", 0.93)),
                midtones: section(1.04, knob("CMID", 1.12), 1.0),
                highlights: section(1.0, 1.0, 1.0),
            },
            DistanceFog {
                color: Color::linear_rgb(0.27, 0.30, 0.34),
                directional_light_color: Color::linear_rgba(1.0, 0.72, 0.42, 0.22),
                directional_light_exponent: 18.0,
                falloff: FogFalloff::from_visibility_squared(620.0),
            },
            Skybox { image: Some(server.load("env/langit.ktx2")), brightness: 300.0, ..default() },
            env("langit", 300.0),
            SpatialListener::new(0.24),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((GunPivot, Transform::default(), Visibility::default())).with_children(|p| {
                for w in WeaponId::ALL {
                    p.spawn((ViewModelRoot, ViewModel { w, nodes: HashMap::new() }, Camo("camo_alpha"), Transform::default(), Visibility::Hidden)).with_children(|p| {
                        p.spawn(WorldAssetRoot(lib.guns[&w].clone()));
                        p.spawn(WorldAssetRoot(lib.hands.clone()));
                    });
                }
            });
            p.spawn((MuzzleLight, PointLight { color: Color::srgb(1.0, 0.8, 0.5), intensity: 0.0, range: 9.0, ..default() }, Transform::from_xyz(0.1, 0.0, -0.7)));
        });
    commands.spawn((
        Sun,
        VolumetricLight,
        DirectionalLight { color: Color::linear_rgb(1.0, 0.885, 0.648), illuminance: knob("SUN", 5400.0), shadow_maps_enabled: false, contact_shadows_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, maximum_distance: 85.0, first_cascade_far_bound: 7.0, overlap_proportion: 0.25, ..default() }.build(),
        Transform::default().looking_to(-SUN_DIR, Vec3::Y),
    ));
    // reflections na kuha sa mismong mapa
    for (n, min, max) in [
        ("hilaga", Vec3::new(-32.2, -0.1, -24.2), Vec3::new(32.2, 7.1, -7.9)),
        ("timog", Vec3::new(-32.2, -0.1, 7.9), Vec3::new(32.2, 7.1, 24.2)),
        ("kanluran", Vec3::new(-32.2, -0.1, -8.1), Vec3::new(-10.8, 7.1, 8.1)),
        ("silangan", Vec3::new(10.8, -0.1, -8.1), Vec3::new(32.2, 7.1, 8.1)),
        ("loob", Vec3::new(-10.7, -0.1, -7.7), Vec3::new(10.7, 6.1, 0.3)),
        ("loob2", Vec3::new(-10.7, -0.1, -0.3), Vec3::new(10.7, 6.1, 7.7)),
    ] {
        commands.spawn((LightProbe { falloff: Vec3::splat(0.06) }, env(n, if n.starts_with("loob") { 1600.0 } else { 1350.0 }), Transform::from_translation((min + max) / 2.0).with_scale(max - min)));
    }
    let haze = |density: f32| FogVolume { fog_color: Color::linear_rgb(1.0, 0.96, 0.9), density_factor: density, absorption: 0.05, scattering: 0.5, scattering_asymmetry: 0.55, ..default() };
    commands.spawn((haze(knob("HAZEIN", 0.03)), Transform::from_xyz(0.0, 3.0, 0.0).with_scale(Vec3::new(21.2, 6.0, 15.2))));
    commands.spawn((haze(knob("HAZEOUT", 0.0016)), Transform::from_xyz(0.0, 5.0, 0.0).with_scale(Vec3::new(130.0, 12.0, 110.0))));
}

/// Unang bukas: pumili ng graphics ayon sa klase ng GPU.
pub fn detect(mut s: ResMut<Settings>, info: Option<Res<RenderAdapterInfo>>) {
    if s.detected {
        return;
    }
    let Some(i) = info else { return };
    s.quality = match format!("{:?}", i.device_type).as_str() {
        "DiscreteGpu" => Quality::Ultra,
        "Cpu" => Quality::Low,
        _ => Quality::Medium,
    };
    s.detected = true;
}

pub fn quality(mut commands: Commands, s: Res<Settings>, cams: Query<Entity, With<MainCam>>, added: Query<(), Added<Camera3d>>, mut win: Query<&mut Window, With<PrimaryWindow>>, mut map: ResMut<DirectionalLightShadowMap>) {
    if !s.is_changed() && added.is_empty() {
        return;
    }
    let q = s.quality;
    map.size = if q >= Quality::High { 4096 } else { 2048 };
    for c in &cams {
        let mut c = commands.entity(c);
        if q >= Quality::Medium {
            c.insert(Bloom { intensity: 0.13, ..Bloom::NATURAL });
        } else {
            c.remove::<Bloom>();
        }
        if q >= Quality::High {
            c.insert((
                ScreenSpaceAmbientOcclusion {
                    quality_level: if q == Quality::Ultra { ScreenSpaceAmbientOcclusionQualityLevel::Ultra } else { ScreenSpaceAmbientOcclusionQualityLevel::High },
                    radius: 0.55,
                    ..default()
                },
                ContactShadows { linear_steps: 16, thickness: 0.035, length: 0.14 },
                ContrastAdaptiveSharpening { enabled: true, sharpening_strength: 0.35, denoise: false },
            ));
        } else {
            c.remove::<(ScreenSpaceAmbientOcclusion, ContactShadows, ContrastAdaptiveSharpening)>();
        }
        if q == Quality::Ultra {
            c.insert(VolumetricFog { step_count: knob("STEPS", 72.0) as u32, jitter: 0.4, ambient_intensity: 0.0, ..default() });
        } else {
            c.remove::<VolumetricFog>();
        }
    }
    if let Ok(mut w) = win.single_mut() {
        let want = if s.fullscreen { bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { bevy::window::WindowMode::Windowed };
        if w.mode != want {
            w.mode = want;
        }
    }
}

pub fn cursor(mut q: Query<&mut CursorOptions, With<PrimaryWindow>>, screen: Res<State<Screen>>, typing: Res<Typing>, demo: Option<Res<crate::demo::Demo>>) {
    let lock = *screen.get() == Screen::Playing && !typing.paused && demo.is_none();
    if let Ok(mut c) = q.single_mut() {
        let want = if lock { CursorGrabMode::Locked } else { CursorGrabMode::None };
        if c.grab_mode != want || c.visible == lock {
            c.grab_mode = want;
            c.visible = !lock;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn controls(
    keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, motion: Res<AccumulatedMouseMotion>, mut wheel: MessageReader<MouseWheel>,
    mut wish: ResMut<Wish>, session: Option<Res<Session>>, typing: Res<Typing>, set: Res<Settings>, mut feel: ResMut<Feel>, mut last: Local<(u8, u8)>, demo: Option<Res<crate::demo::Demo>>,
) {
    let Some(s) = session else { return };
    if demo.is_some() {
        return;
    }
    wish.buttons = 0;
    if typing.paused || typing.chat {
        wheel.clear();
        return;
    }
    let zoom = s.me.map_or(1.0, |m| 1.0 + (m.weapon().stats().aim_fov - 1.0) * m.aim);
    let d = motion.delta * 0.0016 * set.sensitivity * zoom;
    wish.yaw -= d.x;
    wish.pitch = (wish.pitch - d.y).clamp(-1.53, 1.53);
    feel.yaw_rate = d;
    for (k, b) in [
        (KeyCode::KeyW, btn::FWD), (KeyCode::KeyS, btn::BACK), (KeyCode::KeyA, btn::LEFT), (KeyCode::KeyD, btn::RIGHT), (KeyCode::Space, btn::JUMP),
        (KeyCode::ControlLeft, btn::CROUCH), (KeyCode::KeyC, btn::CROUCH), (KeyCode::ShiftLeft, btn::WALK), (KeyCode::KeyR, btn::RELOAD),
    ] {
        if keys.pressed(k) {
            wish.buttons |= b;
        }
    }
    if mouse.pressed(MouseButton::Left) {
        wish.buttons |= btn::FIRE;
    }
    if mouse.pressed(MouseButton::Right) {
        wish.buttons |= btn::AIM;
    }
    let cur = s.me.map_or(0, |m| m.slot);
    if cur != last.0 {
        last.1 = last.0;
        last.0 = cur;
    }
    if !typing.loadout {
        for (k, n) in [(KeyCode::Digit1, 0), (KeyCode::Digit2, 1), (KeyCode::Digit3, 2), (KeyCode::Digit4, 3)] {
            if keys.just_pressed(k) {
                wish.slot = n;
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        wish.slot = last.1;
    }
    for w in wheel.read() {
        let y = if w.unit == MouseScrollUnit::Line { w.y } else { w.y / 40.0 };
        if y.abs() > 0.1 {
            wish.slot = (cur + if y < 0.0 { 1 } else { 3 }) % 4;
        }
    }
    // naubos ang granada: bumalik sa baril
    if let Some(m) = s.me
        && m.slot == 3
        && m.ammo[3] + m.reserve[3] == 0
        && m.cooldown < 0.5
    {
        wish.slot = 0;
    }
}

pub fn camera(
    session: Option<Res<Session>>, wish: Res<Wish>, eye: Res<Eye>, set: Res<Settings>, time: Res<Time>, mut feel: ResMut<Feel>,
    mut cam: Query<(&mut Transform, &mut Projection), With<MainCam>>, mut pivot: Query<&mut Transform, (With<GunPivot>, Without<MainCam>)>, win: Query<&Window, With<PrimaryWindow>>, demo: Option<Res<crate::demo::Demo>>,
) {
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let dt = time.delta_secs();
    let aspect = win.single().map_or(1.78, |w| w.width() / w.height().max(1.0)).max(1.0);
    let mut zoom = 1.0;
    if let Some(p) = demo.as_ref().and_then(|d| d.camera) {
        *t = p;
    } else if let Some(s) = &session {
        feel.shake = (feel.shake - dt * 2.2).max(0.0);
        let k = feel.shake * feel.shake * 0.03;
        let n = time.elapsed_secs() * 31.0;
        let jitter = Vec2::new((n * 1.3).sin() + (n * 2.1).cos(), (n * 1.7).cos() + (n * 2.6).sin()) * k;
        let (punch, aim, fov) = s.me.map_or(([0.0; 2], 0.0, 1.0), |m| (m.punch, m.aim, m.weapon().stats().aim_fov));
        feel.dead = if s.me.is_some() || s.id.is_none() { 0.0 } else { (feel.dead + dt * 2.0).min(1.0) };
        t.translation = eye.pos - Vec3::Y * 1.2 * feel.dead * feel.dead;
        t.rotation = Quat::from_euler(EulerRot::YXZ, wish.yaw + punch[1] + jitter.x, wish.pitch + punch[0] + jitter.y, feel.dead * 0.5);
        zoom = 1.0 + (fov - 1.0) * aim;
    } else {
        // menu: dahan-dahang ikot
        let a = time.elapsed_secs() * 0.02 + 2.5;
        t.translation = Vec3::new(a.cos() * 24.0, 8.5, a.sin() * 17.0);
        t.look_at(Vec3::new(0.0, 2.2, 0.0), Vec3::Y);
    }
    if let Projection::Perspective(p) = proj.as_mut() {
        let t = (set.fov.to_radians() / 2.0).tan() / aspect * zoom;
        p.fov = 2.0 * t.atan();
        // laging 50 degrees ang itsura ng baril kahit anong FOV o zoom
        let k = t / 25f32.to_radians().tan();
        for mut v in &mut pivot {
            v.scale = Vec3::new(GUN_SCALE * k, GUN_SCALE * k, GUN_SCALE);
        }
    }
}

/// Ang manggas ay sumusunod sa camo ng sariling team.
pub fn sleeves(session: Option<Res<Session>>, lib: Res<Library>, mut q: Query<(&GltfMaterialName, &mut MeshMaterial3d<StandardMaterial>), With<InHand>>) {
    let Some(s) = session else { return };
    let want = &lib.materials[if s.team() == Team::Alpha { "camo_alpha" } else { "camo_bravo" }];
    for (n, mut m) in &mut q {
        if n.0 == "camo" && m.0 != *want {
            m.0 = want.clone();
        }
    }
}

pub fn index_nodes(mut q: Query<(Entity, &mut ViewModel)>, kids: Query<&Children>, names: Query<&Name>) {
    for (e, mut v) in &mut q {
        if v.nodes.contains_key("hand_r") && v.nodes.contains_key("body") {
            continue;
        }
        let found: HashMap<String, Entity> = kids.iter_descendants(e).filter_map(|d| names.get(d).ok().map(|n| (n.to_string(), d))).collect();
        v.nodes = found;
    }
}

fn pulse(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    let up = ((t - a) / (b - a)).clamp(0.0, 1.0);
    let dn = ((d - t) / (d - c)).clamp(0.0, 1.0);
    let k = up.min(dn);
    k * k * (3.0 - 2.0 * k)
}

#[allow(clippy::too_many_arguments)]
pub fn viewmodel(
    session: Option<Res<Session>>, eye: Res<Eye>, time: Res<Time>, mut feel: ResMut<Feel>, mut q: Query<(&ViewModel, &mut Visibility, &mut Transform), Without<MuzzleLight>>,
    mut nodes: Query<(&mut Transform, &mut Visibility), (Without<ViewModel>, Without<MuzzleLight>, Without<MainCam>)>, cam: Query<&Transform, (With<MainCam>, Without<ViewModel>)>,
    mut light: Query<(&mut PointLight, &mut Transform), (With<MuzzleLight>, Without<ViewModel>, Without<MainCam>)>, demo: Option<Res<crate::demo::Demo>>,
) {
    let dt = time.delta_secs().min(0.05);
    let f = &mut *feel;
    let acc = -f.kick * 420.0 - f.kick_v * 30.0;
    f.kick_v += acc * dt;
    f.kick += f.kick_v * dt;
    f.swing = (f.swing - dt * 2.6).max(0.0);
    f.flash = (f.flash - dt).max(0.0);
    let rate = f.yaw_rate;
    f.sway += (Vec2::new(rate.x, rate.y).clamp_length_max(0.06) * 0.5 - f.sway) * (1.0 - (-9.0 * dt).exp());
    if let Ok((mut l, _)) = light.single_mut() {
        l.intensity = if f.flash > 0.0 { 16_000.0 } else { 0.0 };
    }
    let hide = demo.as_ref().is_some_and(|d| d.camera.is_some());
    let me = session.as_ref().and_then(|s| s.me).filter(|_| !hide);
    if let Some(m) = &me {
        f.bob += dt * eye.speed * 1.75;
        let drawing = m.cooldown / m.weapon().stats().draw.max(0.1);
        if f.drop > 0.0 {
            f.drop = f.drop.min(drawing.clamp(0.0, 1.0));
        }
    }
    for (v, mut vis, mut t) in &mut q {
        let Some(m) = me.filter(|m| m.weapon() == v.w) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let k = marks(v.w);
        let st = v.w.stats();
        let scoped = v.w == WeaponId::Lr7 && m.aim > 0.85;
        let gone = v.w == WeaponId::Frag && m.ammo[3] == 0 && m.reload > 0.25;
        vis.set_if_neq(if scoped || gone { Visibility::Hidden } else { Visibility::Inherited });
        let hip = match v.w {
            WeaponId::P12 => Vec3::new(0.085, -0.115, -0.40),
            WeaponId::Bolo => Vec3::new(0.17, -0.09, -0.44),
            WeaponId::Frag => Vec3::new(0.12, -0.12, -0.34),
            WeaponId::Lr7 => Vec3::new(0.11, -0.145, -0.40),
            WeaponId::Sm9 => Vec3::new(0.105, -0.14, -0.40),
            _ => Vec3::new(0.105, -0.14, -0.40),
        };
        let ads = -k.sight + Vec3::new(0.0, 0.0, if v.w == WeaponId::P12 { -0.36 } else { -0.18 });
        let a = m.aim * m.aim * (3.0 - 2.0 * m.aim);
        let run = (eye.speed / RUN).min(1.2) * if eye.grounded { 1.0 } else { 0.2 };
        let calm = 1.0 - 0.88 * a;
        let breathe = (time.elapsed_secs() * 1.6).sin() * 0.0016;
        let mut p = hip.lerp(ads, a);
        p += Vec3::new((f.bob).sin() * 0.009, -(f.bob).cos().abs() * 0.011 + 0.005, 0.0) * run * calm + Vec3::Y * breathe * calm;
        p += Vec3::new(f.sway.x * -0.5, f.sway.y * 0.5, 0.0) * calm;
        p.z += f.kick * (1.0 - 0.45 * a);
        p.y += f.kick * 0.08 * (1.0 - a);
        let mut r = Quat::from_euler(EulerRot::YXZ, (0.035 - f.sway.x * 1.4) * calm, (f.kick * 0.9 + f.sway.y * 1.2) * calm, (-0.03 - f.sway.x * 2.0) * calm);
        // paghugot
        let dr = f.drop * f.drop;
        p += Vec3::new(0.02, -0.24, 0.06) * dr;
        r = Quat::from_rotation_x(-0.9 * dr) * r;
        // reload
        let mut mag = Vec3::ZERO;
        let mut left = Vec3::ZERO;
        if m.reload > 0.0 && st.mag > 1 {
            let x = 1.0 - m.reload / st.reload;
            let tilt = pulse(x, 0.0, 0.18, 0.8, 1.0);
            r = Quat::from_euler(EulerRot::YXZ, 0.12 * tilt, 0.28 * tilt, -0.42 * tilt) * r;
            p += Vec3::new(-0.03, -0.02, 0.03) * tilt;
            if v.w == WeaponId::Lr7 {
                mag.z = 0.07 * (pulse(x, 0.15, 0.25, 0.3, 0.4) + pulse(x, 0.7, 0.78, 0.82, 0.9));
            } else {
                let out = pulse(x, 0.18, 0.36, 0.44, 0.62);
                mag = Vec3::new(-0.05, -0.26, 0.05) * out;
                left = (Vec3::new(0.0, -0.12, -0.075) - k.grip_l) * pulse(x, 0.08, 0.18, 0.66, 0.8) + mag;
            }
        } else if v.w == WeaponId::Lr7 && m.cooldown > 0.0 && f.drop < 0.05 {
            let x = 1.0 - m.cooldown / (60.0 / st.rpm);
            mag.z = 0.075 * pulse(x, 0.35, 0.5, 0.58, 0.75);
            r = Quat::from_rotation_z(-0.1 * pulse(x, 0.25, 0.4, 0.65, 0.85)) * r;
        }
        match v.w {
            WeaponId::Bolo => {
                let s = 1.0 - f.swing;
                let sw = if f.swing > 0.0 { pulse(s, 0.0, 0.28, 0.4, 1.0) } else { 0.0 };
                r = Quat::from_euler(EulerRot::YXZ, 0.35 + 1.25 * sw, 0.75 - 1.1 * sw, -0.35 - 0.7 * sw) * r;
                p += Vec3::new(-0.2, 0.03, -0.14) * sw;
            }
            WeaponId::Frag => {
                let sw = if f.swing > 0.0 { pulse(1.0 - f.swing, 0.0, 0.15, 0.2, 0.8) } else { 0.0 };
                p += Vec3::new(-0.05, 0.1, -0.25) * sw;
                r = Quat::from_rotation_x(-0.8 * sw) * r;
            }
            _ => {}
        }
        *t = Transform { translation: p, rotation: r, scale: Vec3::ONE };
        if let Ok(c) = cam.single() {
            f.muzzle_world = c.transform_point(t.transform_point(k.muzzle) * GUN_SCALE);
        }
        if let Ok((_, mut lt)) = light.single_mut() {
            lt.translation = t.transform_point(k.muzzle);
        }
        for (name, e) in &v.nodes {
            let Ok((mut nt, mut nv)) = nodes.get_mut(*e) else { continue };
            match name.as_str() {
                "mag" => nt.translation = mag,
                "hand_r" => nt.translation = k.grip_r,
                "hand_l_cup" | "hand_l_grip" => {
                    let on = left_hand(v.w) == Some(name.as_str());
                    nv.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
                    nt.translation = k.grip_l + left;
                }
                _ => {}
            }
        }
    }
}

/// Tunog at effects ng sariling kilos.
pub fn own_effects(mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, mut feel: ResMut<Feel>, mut fx: Fx, mut sfx: Sfx, cam: Query<&Transform, With<MainCam>>, mut reload: Local<Vec<(f32, &'static str)>>, time: Res<Time>) {
    let Some(s) = session else {
        msgs.clear();
        reload.clear();
        return;
    };
    reload.retain_mut(|(t, n)| {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            sfx.play(n, 0.8, None);
        }
        *t > 0.0
    });
    for m in msgs.read() {
        let GameMsg::Sim(e) = m else { continue };
        match *e {
            SimEvent::Fire { weapon, origin, dir } => {
                if weapon == WeaponId::Bolo {
                    feel.swing = 1.0;
                    sfx.play("swing", 0.7, None);
                    continue;
                }
                sfx.play(crate::assets::gun_file(weapon), 0.75, None);
                feel.kick = (feel.kick + if weapon == WeaponId::Lr7 { 0.09 } else { 0.03 }).min(0.1);
                feel.flash = 0.035;
                let aim = s.me.map_or(0.0, |m| m.aim);
                // tinatantya lang ang tama para sa itsura; server ang nagpapasya
                let wall = s.world.0.raycast(origin, dir, 200.0, true);
                let mut end = wall.map_or(200.0, |h| h.t);
                let mut flesh = false;
                for (id, r) in &s.remotes {
                    let Some(v) = r.now.filter(|v| v.flags & net::F_ALIVE != 0) else { continue };
                    if s.roster.get(id).is_some_and(|p| p.team == s.team()) {
                        continue;
                    }
                    if let Some((t, _)) = hit_player(origin, dir, &Pose { pos: v.pos, yaw: v.yaw, crouch: v.crouch })
                        && t < end
                    {
                        end = t;
                        flesh = true;
                    }
                }
                let at = origin + dir * end;
                if !(weapon == WeaponId::Lr7 && aim > 0.85) {
                    let muzzle = feel.muzzle_world;
                    fx.flash_view(weapon, marks(weapon).muzzle, s.me.map_or(0, |m| m.shots));
                    fx.tracer(muzzle, at);
                }
                if let Ok(c) = cam.single() {
                    fx.shell(c.translation + c.rotation * Vec3::new(0.13, -0.09, -0.36), c.rotation);
                }
                if flesh {
                    fx.blood(at, dir);
                } else if let Some(h) = wall {
                    fx.impact(at, h.normal, h.surface);
                    sfx.impact(at, h.surface);
                }
                if weapon == WeaponId::Lr7 {
                    reload.push((0.5, "bolt"));
                }
            }
            SimEvent::Throw { .. } => {
                feel.swing = 1.0;
                sfx.play("throw", 0.8, None);
            }
            SimEvent::DryFire => sfx.play("dry", 0.8, None),
            SimEvent::Reload => {
                if let Some(m) = s.me.filter(|m| m.slot < 2) {
                    let d = m.weapon().stats().reload;
                    reload.clear();
                    reload.extend([(d * 0.2, "mag_out"), (d * 0.58, "mag_in"), (d * 0.8, "bolt")]);
                }
            }
            SimEvent::Draw => {
                feel.drop = 1.0;
                reload.clear();
                sfx.play("draw", 0.7, None);
            }
            SimEvent::Jump => sfx.step(None, 0.5, false),
            SimEvent::Land(v) => {
                if v > 3.0 {
                    sfx.play("land", (v / 12.0).min(0.8), None);
                }
            }
        }
    }
}

pub fn own_steps(session: Option<Res<Session>>, eye: Res<Eye>, time: Res<Time>, mut sfx: Sfx, mut d: Local<f32>) {
    let Some(me) = session.as_ref().and_then(|s| s.me) else { return };
    if !eye.grounded || eye.speed < 1.0 {
        return;
    }
    *d += eye.speed * time.delta_secs();
    if *d > 2.1 {
        *d = 0.0;
        let quiet = eye.speed < RUN * 0.62;
        sfx.step(None, if quiet { 0.07 } else { 0.32 }, me.pos.y > 1.0);
    }
}
