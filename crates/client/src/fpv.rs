//! FPV drone sa screen: tanaw sa goggles (static at lahat), OSD, mga drone na lumilipad, at tunog ng motor.
//! Ang lipad mismo ay nasa `shared::drone`.
use crate::assets::Library;
use crate::fx::{Fx, Sfx, Sounds};
use crate::isla::{Kits, spawn_parts};
use crate::session::{Session, Wish};
use crate::settings::Settings;
use crate::view::MainCam;
use bevy::audio::Volume;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::core_pipeline::Core3dSystems;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::shader::ShaderRef;
use shared::*;
use std::collections::HashMap;

/// Pahalang na lawak ng lente ng drone (degrees).
pub const LENTE: f32 = 112.0;
/// Tagal ng static pagkawala ng signal, at ng paghubad ng goggles.
const PUTOL: f32 = 0.85;
const HUBAD: f32 = 0.40;

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct Tanaw {
    a: Vec4,
    b: Vec4,
}
impl FullscreenMaterial for Tanaw {
    fn fragment_shader() -> ShaderRef {
        "shaders/fpv.wesl".into()
    }
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping).after(crate::ganda::Pasa::Kulay)
    }
}

/// Ano ang nakikita ng piloto ngayon.
#[derive(Resource, Default)]
pub struct Goggles {
    /// Camera ng drone; nananatili sa huling puwesto habang static na lang.
    pub cam: Option<Transform>,
    pub drone: Option<Drone>,
    /// Segundo mula nang mawala ang signal.
    lost: Option<f32>,
    /// Bukas pa lang ang video.
    age: f32,
    /// Static (0-1) at takip ng mata (0-1).
    pub snow: f32,
    cover: f32,
    /// Tingin ng katawan bago isuot ang goggles.
    face: Option<(f32, f32)>,
    /// Para sa mga larawan: itakda nang mano-mano ang lahat, at mga drone na nakalutang.
    pub still: bool,
    pub tanghal: Vec<(u8, Kita)>,
}
impl Goggles {
    /// Nakikita ba ang video ng drone (o ang static nito)?
    pub fn on(&self) -> bool {
        self.cam.is_some()
    }
    /// Nakatakdang larawan (demo): lagay ng drone, static, at takip.
    pub fn photo(&mut self, d: Option<Drone>, snow: f32, cover: f32) {
        (self.cam, self.drone, self.snow, self.cover, self.still) = (d.map(|d| lens(&d)), d, snow, cover, true);
    }
}

pub struct FpvPlugin;
impl Plugin for FpvPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<Tanaw>::default()).init_resource::<Goggles>().add_systems(Startup, (begin, osd).after(crate::assets::load)).add_systems(PostUpdate, (screen, numbers).before(TransformSystems::Propagate));
    }
}

/// Puwesto ng lente sa katawan ng drone.
pub fn lens(d: &Drone) -> Transform {
    let q = d.rot();
    Transform::from_translation(d.pos + q * Vec3::new(0.0, 0.026, -0.117)).with_rotation(q)
}

/// Bago ang `view::camera`: sundan ang sariling drone, ang static, at ang pagsuot at paghubad.
pub fn look(session: Option<Res<Session>>, mut g: ResMut<Goggles>, mut wish: ResMut<Wish>, time: Res<Time>, mut sfx: Sfx) {
    let dt = time.delta_secs().min(0.1);
    let g = &mut *g;
    if g.still {
        return;
    }
    let Some(s) = session else {
        *g = default();
        return;
    };
    let now = s.my_drone();
    let was = g.drone;
    if let Some(d) = now {
        if was.is_none() {
            g.face = Some((wish.yaw, wish.pitch));
            sfx.play("goggles", 0.8, None);
        }
        g.lost = None;
        if d.t < SUOT {
            // ibinababa ang goggles sa mata
            g.cam = None;
            g.age = 0.0;
            g.cover = crate::rig::smooth((d.t - 0.35) / 0.55);
        } else {
            g.age += dt;
            g.cover = 0.0;
            g.cam = Some(lens(&d));
            let weak = ((0.62 - d.link) / 0.60).clamp(0.0, 0.93);
            // kumikisap ang signal kahit malapit pa
            let t = time.elapsed_secs();
            let blip = ((t * 1.7).sin() * (t * 0.61).sin() * (t * 4.3).sin() - 0.62).max(0.0) * 1.3;
            let open = (1.0 - g.age / 0.7).max(0.0);
            let want = (0.10 + weak * 0.84 + blip * (0.4 + weak)).max(open).min(0.97);
            g.snow += (want - g.snow) * (1.0 - (-18.0 * dt).exp());
            if open > 0.6 { g.snow = want }
        }
    } else if was.is_some() {
        // sumabog, nawalan ng signal, o namatay ang piloto
        g.lost = Some(if s.me.is_none() { PUTOL * 0.55 } else { 0.0 });
        if g.cam.is_some() {
            sfx.play("static", 0.35, None);
        } else {
            g.lost = Some(PUTOL);
        }
        if let (Some(f), true) = (g.face.take(), s.me.is_some()) {
            (wish.yaw, wish.pitch) = f;
        }
    }
    g.drone = now;
    if let Some(t) = &mut g.lost {
        *t += dt;
        g.snow = 1.0;
        if *t >= PUTOL {
            g.cam = None;
            g.cover = 1.0 - crate::rig::smooth((*t - PUTOL) / HUBAD);
            if *t >= PUTOL + HUBAD {
                g.lost = None;
                g.cover = 0.0;
            }
        }
    }
    if g.cam.is_none() {
        g.snow = 1.0;
    }
}

fn screen(mut commands: Commands, g: Res<Goggles>, time: Res<Time>, cam: Query<(Entity, Has<Tanaw>, &Camera), With<MainCam>>) {
    let Ok((e, has, c)) = cam.single() else { return };
    if !g.on() && g.cover < 0.002 {
        if has {
            commands.entity(e).remove::<Tanaw>();
        }
        return;
    }
    let wide = c.logical_viewport_size().map_or(1.78, |v| v.x / v.y.max(1.0));
    commands.entity(e).insert(Tanaw { a: Vec4::new(time.elapsed_secs() % 512.0, g.snow, g.on() as i32 as f32, g.cover), b: Vec4::new(wide, 0.0, 0.0, 0.0) });
}

// ---------------------------------------------------------------- mga drone sa mundo

#[derive(Resource)]
pub struct Hugis {
    blade: Handle<Mesh>,
    disc: Handle<Mesh>,
    rod: Handle<Mesh>,
    black: Handle<StandardMaterial>,
    blur: Handle<StandardMaterial>,
    wire: Handle<StandardMaterial>,
    led: Handle<StandardMaterial>,
    dot: Handle<Mesh>,
}
fn begin(mut commands: Commands, mut m: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    // tatlong talim na nakapilipit
    let (mut p, mut n, mut ix) = (vec![], vec![], vec![]);
    for k in 0..3 {
        let q = Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 3.0);
        let rows = [(0.006, 0.006, 0.62), (0.020, 0.0105, 0.52), (0.042, 0.0100, 0.34), (0.063, 0.0060, 0.22)];
        let at = p.len() as u32;
        for (r, w, a) in rows {
            let t = Quat::from_rotation_x(a);
            for s in [-1.0f32, 1.0] {
                p.push(q * (Vec3::new(r, 0.0, 0.0) + t * Vec3::new(0.0, 0.0, w * s)));
                n.push(q * (t * Vec3::Y));
            }
        }
        for i in 0..3u32 {
            let a = at + i * 2;
            ix.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
        }
    }
    let uv = vec![[0.0f32; 2]; p.len()];
    let blade = Mesh::new(PrimitiveTopology::TriangleList, default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix));
    commands.insert_resource(Hugis {
        blade: m.add(blade),
        disc: m.add(Mesh::from(Circle::new(0.065)).rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))),
        rod: m.add(Cylinder::new(0.0016, 0.15).mesh().resolution(6)),
        dot: m.add(Sphere::new(0.006).mesh().ico(1).unwrap()),
        black: mats.add(StandardMaterial { base_color: Color::srgb(0.55, 0.08, 0.05), perceptual_roughness: 0.35, cull_mode: None, ..default() }),
        blur: mats.add(StandardMaterial { base_color: Color::srgba(0.30, 0.10, 0.08, 0.20), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.6, cull_mode: None, ..default() }),
        wire: mats.add(StandardMaterial { base_color: Color::srgb(0.50, 0.24, 0.12), metallic: 0.9, perceptual_roughness: 0.35, ..default() }),
        led: mats.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(9000.0, 500.0, 200.0), ..default() }),
    });
}

#[derive(Component)]
pub struct Lumilipad {
    id: u8,
    body: Entity,
    props: Vec<(Entity, Entity)>,
    hum: Entity,
    spin: f32,
    gas: f32,
    last: Vec3,
    smoke: f32,
}
/// Isang nakikitang drone sa frame na ito.
#[derive(Clone, Copy)]
pub struct Kita {
    pub pos: Vec3,
    pub rot: Quat,
    pub gas: f32,
    pub dead: bool,
}
pub fn drones(
    mut commands: Commands, session: Option<Res<Session>>, g: Res<Goggles>, h: Option<Res<Hugis>>, lib: Res<Library>, kits: Res<Kits>, snd: Res<Sounds>, set: Res<Settings>, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>,
    mut q: Query<(Entity, &mut Lumilipad, &mut Transform)>, mut nodes: Query<(&mut Transform, &mut Visibility), (Without<Lumilipad>, Without<crate::assets::ViewModelRoot>)>, mut sinks: Query<&mut SpatialAudioSink>, mut fx: Fx,
) {
    let Some(h) = h.filter(|_| kits.ready()) else { return };
    let dt = time.delta_secs().clamp(1e-4, 0.1);
    let mut all: HashMap<u8, Kita> = session.as_ref().map_or(default(), |s| s.drones.iter().map(|(id, d)| (*id, d.now)).collect());
    all.extend(g.tanghal.iter().copied());
    let mine = g.drone;
    if let Some(d) = mine {
        all.insert(d.id, Kita { pos: d.pos, rot: d.rot(), gas: d.gas, dead: d.dead });
    }
    let ear = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    for (e, mut l, mut t) in &mut q {
        let Some(k) = all.remove(&l.id) else {
            commands.entity(l.hum).try_despawn();
            commands.entity(e).despawn();
            continue;
        };
        let me = mine.is_some_and(|d| d.id == l.id);
        *t = Transform::from_translation(k.pos).with_rotation(k.rot);
        l.gas += (k.gas - l.gas) * (1.0 - (-14.0 * dt).exp());
        l.spin = (l.spin + dt * (12.0 + 95.0 * l.gas) * if l.gas > 0.01 { 1.0 } else { 0.0 }) % std::f32::consts::TAU;
        // sa loob ng sariling camera: mga kawad na lang sa harap ang kita
        if let Ok((_, mut v)) = nodes.get_mut(l.body) {
            v.set_if_neq(if me && g.on() { Visibility::Hidden } else { Visibility::Inherited });
        }
        for (i, (b, d)) in l.props.iter().enumerate() {
            if let Ok((mut n, _)) = nodes.get_mut(*b) {
                n.rotation = Quat::from_rotation_y(if i % 3 == 0 { l.spin } else { -l.spin } + i as f32);
            }
            if let Ok((_, mut v)) = nodes.get_mut(*d) {
                v.set_if_neq(if l.gas > 0.12 { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        // tunog: tumitinis sa bomba at sa paglapit
        let far = k.pos.distance(ear);
        let vel = (k.pos - l.last) / dt;
        l.last = k.pos;
        let near = if far > 1.0 { (vel.dot((ear - k.pos) / far) / 340.0).clamp(-0.12, 0.12) } else { 0.0 };
        if let Ok(mut a) = sinks.get_mut(l.hum) {
            a.set_speed(((0.42 + 0.95 * l.gas) * (1.0 + near)).max(0.1));
            let v = if me && g.on() { 0.26 } else { 1.05 / (1.0 + (far / 17.0).powf(1.7)) };
            a.set_volume(Volume::Linear(v * smooth01(l.gas * 5.0) * set.volume));
        }
        if let Ok((mut n, _)) = nodes.get_mut(l.hum) {
            n.translation = ear + (k.pos - ear).normalize_or(Vec3::NEG_Z);
        }
        // patay na: umuusok habang bumabagsak
        l.smoke -= dt;
        if k.dead && l.smoke <= 0.0 && far < 200.0 && vel.length() > 2.0 {
            l.smoke = 0.05;
            fx.soot(k.pos, vel * 0.15 + Vec3::Y * 0.3, 0.10, 0.45, 0.9, Color::srgba(0.16, 0.16, 0.16, 0.50));
        }
    }
    for (id, k) in all {
        let root = commands.spawn((Transform::from_translation(k.pos).with_rotation(k.rot), Visibility::Inherited)).id();
        let body = commands.spawn((Transform::default(), Visibility::Inherited, ChildOf(root))).id();
        spawn_parts(&mut commands, &lib, &kits, "drone", body, 0);
        let mut props = vec![];
        for (x, z) in [(1.0f32, -1.0f32), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = Vec3::new(x * 0.108, 0.030, z * 0.108);
            let b = commands.spawn((Mesh3d(h.blade.clone()), MeshMaterial3d(h.black.clone()), Transform::from_translation(at), Visibility::Inherited, ChildOf(body))).id();
            let d = commands.spawn((Mesh3d(h.disc.clone()), MeshMaterial3d(h.blur.clone()), NotShadowCaster, Transform::from_translation(at + Vec3::Y * 0.001), Visibility::Inherited, ChildOf(body))).id();
            props.push((b, d));
        }
        commands.spawn((Mesh3d(h.dot.clone()), MeshMaterial3d(h.led.clone()), NotShadowCaster, Transform::from_xyz(0.0, 0.024, 0.094), ChildOf(body)));
        // dalawang kawad na pampitik sa harap ng pampasabog; ito ang kita sa ibaba ng tanaw
        for m in [-1.0f32, 1.0] {
            let (a, b) = (Vec3::new(m * 0.012, -0.040, -0.150), Vec3::new(m * 0.034, -0.032, -0.292));
            commands.spawn((Mesh3d(h.rod.clone()), MeshMaterial3d(h.wire.clone()), NoFrustumCulling, Transform::from_translation((a + b) / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize())), ChildOf(root)));
        }
        let hum = commands.spawn((AudioPlayer::new(snd.get("elisi")), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)).with_spatial(true).with_spatial_scale(bevy::audio::SpatialScale::new(1.0)), Transform::from_translation(ear), Visibility::Hidden)).id();
        commands.entity(root).insert(Lumilipad { id, body, props, hum, spin: id as f32, gas: k.gas, last: k.pos, smoke: 0.0 });
    }
}
fn smooth01(x: f32) -> f32 {
    crate::rig::smooth(x)
}

// ---------------------------------------------------------------- OSD: mga numero sa video

#[derive(Component)]
struct Osd;
#[derive(Component, Clone, Copy, PartialEq)]
enum N {
    Bat, Time, Link, Speed, High, Home, Head, Hint, Warn, Mid, Hp,
}
#[derive(Component)]
struct Horizon;
#[derive(Component)]
struct Bar(usize);
#[derive(Component)]
struct Arrow;
#[derive(Component)]
struct Jit;

const WHITE: Color = Color::srgb(0.96, 0.97, 0.94);
fn osd(mut commands: Commands, lib: Res<Library>) {
    let at = |n: Node| Node { position_type: PositionType::Absolute, ..n };
    let text = |k: N, size: f32| (k, Text::new(""), lib.text(size), TextColor(WHITE), TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.95) });
    commands.spawn((Osd, Node { width: percent(100), height: percent(100), ..default() }, GlobalZIndex(3), Visibility::Hidden)).with_children(|p| {
        p.spawn((Jit, at(Node { width: percent(100), height: percent(100), ..default() }))).with_children(|p| {
            let mut put = |k: N, size: f32, n: Node| {
                p.spawn(at(n)).with_children(|p| { p.spawn(text(k, size)); });
            };
            put(N::Link, 17.0, Node { left: percent(7), top: percent(8), ..default() });
            put(N::Hp, 17.0, Node { left: percent(7), top: percent(12.5), ..default() });
            put(N::Bat, 17.0, Node { right: percent(7), top: percent(8), ..default() });
            put(N::Time, 17.0, Node { right: percent(7), top: percent(12.5), ..default() });
            put(N::Speed, 22.0, Node { left: percent(13), top: percent(48), ..default() });
            put(N::High, 22.0, Node { right: percent(13), top: percent(48), ..default() });
            put(N::Home, 17.0, Node { left: percent(7), bottom: percent(9), ..default() });
            for (k, size, n) in [(N::Head, 17.0, Node { top: percent(8), ..default() }), (N::Hint, 15.0, Node { bottom: percent(9), ..default() }), (N::Warn, 24.0, Node { top: percent(27), ..default() }), (N::Mid, 30.0, Node { top: percent(46), ..default() })] {
                p.spawn(at(Node { width: percent(100), justify_content: JustifyContent::Center, ..n })).with_children(|p| { p.spawn(text(k, size)); });
            }
            // palaso pabalik sa piloto
            p.spawn((Arrow, at(Node { left: percent(50), top: percent(14), margin: UiRect::left(px(-9)), width: px(18), height: px(22), ..default() }), UiTransform::IDENTITY)).with_children(|p| {
                p.spawn((at(Node { left: px(8), top: px(2), width: px(2.5), height: px(20), ..default() }), BackgroundColor(WHITE)));
                for r in [0.75f32, -0.75] {
                    p.spawn((at(Node { left: px(8.0 - r * 5.0), top: px(1), width: px(2.5), height: px(11), ..default() }), BackgroundColor(WHITE), UiTransform::from_rotation(Rot2::radians(r))));
                }
            });
            // gitna: krus na may puwang
            for (x, y, w, h) in [(-16.0, -1.0, 11.0, 2.0), (5.0, -1.0, 11.0, 2.0), (-1.0, 5.0, 2.0, 9.0), (-1.0, -1.0, 2.0, 2.0)] {
                p.spawn((at(Node { left: percent(50), top: percent(50), margin: UiRect { left: px(x), top: px(y), ..default() }, width: px(w), height: px(h), ..default() }), BackgroundColor(WHITE), Outline { width: px(1), offset: px(0), color: Color::srgba(0.0, 0.0, 0.0, 0.7) }));
            }
            // abot-tanaw na sumasabay sa hilig
            p.spawn((Horizon, at(Node { left: percent(50), top: percent(50), width: px(0), height: px(0), ..default() }), UiTransform::IDENTITY)).with_children(|p| {
                for x in [-190.0, -150.0, -110.0, 80.0, 120.0, 160.0] {
                    p.spawn((at(Node { left: px(x), top: px(-1), width: px(30), height: px(2), ..default() }), BackgroundColor(WHITE.with_alpha(0.85)), Outline { width: px(1), offset: px(0), color: Color::srgba(0.0, 0.0, 0.0, 0.45) }));
                }
            });
            for k in 0..5 {
                p.spawn((Bar(k), at(Node { left: percent(7), top: percent(17.5), margin: UiRect::left(px(k as f32 * 8.0)), width: px(5), height: px(5.0 + k as f32 * 3.0), ..default() }), BackgroundColor(WHITE)));
            }
        });
    });
}

fn numbers(
    session: Option<Res<Session>>, g: Res<Goggles>, hud: Res<crate::hud::HudState>, isla: Res<crate::isla::Isla>, time: Res<Time>, mut root: Query<&mut Visibility, With<Osd>>, mut q: Query<(&N, &mut Text, &mut TextColor)>, mut last: Local<Option<Drone>>,
    mut jit: Query<&mut Node, (With<Jit>, Without<Bar>)>, mut bars: Query<(&Bar, &mut BackgroundColor)>, mut tf: ParamSet<(Query<&mut UiTransform, With<Horizon>>, Query<&mut UiTransform, With<Arrow>>)>,
) {
    let Ok(mut v) = root.single_mut() else { return };
    let on = g.on() && (session.is_some() || g.still);
    v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    if !on {
        *last = None;
        return;
    }
    let live = g.drone.is_some();
    if g.drone.is_some() {
        *last = g.drone;
    }
    let Some(d) = *last else { return };
    let me = session.as_ref().and_then(|s| s.me);
    let home = me.map_or(d.pos - d.rot() * Vec3::NEG_Z * 212.0, |m| m.pos);
    let t = time.elapsed_secs();
    let blink = (t * 3.2).fract() < 0.6;
    let to = home - d.pos;
    let flat = Vec2::new(to.x, to.z).length();
    let bat = d.battery();
    let deg = (-d.yaw.to_degrees()).rem_euclid(360.0);
    for (k, mut text, mut c) in &mut q {
        let mut warn = false;
        let s = match k {
            _ if !live && *k != N::Mid => String::new(),
            N::Mid => if live { String::new() } else { "WALANG SIGNAL".into() },
            N::Bat => { warn = bat < 0.2; format!("{:.1} V   {:.0}%", 19.8 + 5.4 * bat, bat * 100.0) }
            N::Time => { let s = (d.t - SUOT).max(0.0) as u32; format!("{:02}:{:02}", s / 60, s % 60) }
            N::Link => { warn = d.link < 0.35; format!("SIGNAL {:.0}%", d.link * 100.0) }
            N::Hp => session.as_ref().map_or("KATAWAN 100".into(), |s| { warn = s.hp < 50; format!("KATAWAN {}", s.hp) }),
            N::Speed => format!("{:.0}\nkm/h", d.vel.length() * 3.6),
            N::High => format!("{:.0}\nm", (d.pos.y - isla.0.height(d.pos.x, d.pos.z).max(0.0)).max(0.0)),
            N::Home => format!("PILOTO {flat:.0} m"),
            N::Head => format!("{} {deg:03.0}", ["H", "HS", "S", "TS", "T", "TK", "K", "HK"][((deg + 22.5) / 45.0) as usize % 8]),
            N::Hint => if d.t < SUOT + 9.0 { "WASD  Lipad      Mouse  Tingin      SPACE / CTRL  Taas / Baba      SHIFT  Bilis\nCLICK  Pasabugin      F  Bitawan ang drone".into() } else { "CLICK  Pasabugin      F  Bitawan".into() },
            N::Warn => {
                warn = true;
                if hud.pain() > 0.15 { "TINATAMAAN ANG KATAWAN MO!".into() } else if !blink { String::new() } else if d.link < 0.35 { "MAHINA ANG SIGNAL: BUMALIK".into() } else if bat < 0.2 { "MAUUBOS NA ANG BATERYA".into() } else { String::new() }
            }
        };
        if text.0 != s {
            text.0 = s;
        }
        let want = if warn { Color::srgb(1.0, 0.42, 0.32) } else { WHITE };
        if c.0 != want {
            c.0 = want;
        }
    }
    for (b, mut c) in &mut bars {
        c.0 = WHITE.with_alpha(if !live { 0.0 } else if d.link * 5.0 > b.0 as f32 + 0.15 { 0.95 } else { 0.22 });
    }
    if let Ok(mut n) = jit.single_mut() {
        // sumasabay ang mga numero sa punit ng larawan
        let k = (g.snow - 0.35).max(0.0);
        let s = (t * 30.0).floor();
        let x = if (s * 12.9898).sin().fract().abs() < k { (s * 78.233).sin() * 26.0 * k } else { 0.0 };
        n.left = px(x);
    }
    let tan = (LENTE.to_radians() / 2.0).tan();
    if let Ok(mut h) = tf.p0().single_mut() {
        let up = d.pitch.clamp(-1.2, 1.2);
        // 640 = kalahating lapad ng nakaayos na UI
        let y = (up.tan() / tan * 640.0).clamp(-300.0, 300.0);
        let r = Rot2::radians(d.roll);
        let v = r * Vec2::new(0.0, y);
        *h = UiTransform { translation: Val2::px(v.x, v.y), rotation: r, scale: if live { Vec2::ONE } else { Vec2::ZERO } };
    }
    if let Ok(mut a) = tf.p1().single_mut() {
        let yaw = (-to.x).atan2(-to.z) - d.yaw;
        *a = UiTransform { rotation: Rot2::radians(-yaw), scale: if live { Vec2::ONE } else { Vec2::ZERO }, ..UiTransform::IDENTITY };
    }
}
