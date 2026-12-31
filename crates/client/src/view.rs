//! Camera, langit, araw, at ang baril na hawak sa unang-taong view.
use crate::assets::{Library, SUN_DIR, Sun, ViewModelRoot};
use crate::fx::{Fx, Sfx};
use crate::session::{Eye, GameMsg, Session, Wish};
use crate::settings::{Quality, Settings};
use crate::isla::{Isla, Kits};
use crate::rig::{Bones, FpIn, Grips, first_person, marks, pulse, smooth};
use crate::{Screen, Typing, knob};
use bevy::audio::SpatialListener;
use bevy::anti_alias::{contrast_adaptive_sharpening::ContrastAdaptiveSharpening, smaa::{Smaa, SmaaPreset}};
use bevy::camera::{Exposure, Hdr, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, Skybox};
use bevy::post_process::bloom::Bloom;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use shared::*;

#[derive(Component)]
pub struct MainCam;
#[derive(Component)]
pub struct MuzzleLight;

#[derive(Component)]
pub struct ViewModel {
    w: WeaponId,
    mag: Option<Entity>,
    found: bool,
}
/// Dalawang braso ng sariling tauhan.
#[derive(Component)]
pub struct Arms {
    look: u8,
    bones: Option<Bones>,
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
    sprint: f32,
    low: f32,
    car_yaw: Option<f32>,
    pub muzzle_world: Vec3,
    pub yaw_rate: Vec2,
    /// Talbog ng baril sa kamay: pataas, patagilid, pihit; at ang bilis nito.
    jolt: Vec3,
    pub jolt_v: Vec3,
    /// Sipang nakikita ng camera, mas makinis kaysa sa bawat tick.
    punch: [f32; 2],
    /// Camera sa likod ng balikat: 0-1 (dumudulas kapag nagpapalit).
    pub back: f32,
    /// Sikip sa likod: halos nasa ulo na ang camera, kaya itago ang sariling katawan.
    pub tight: bool,
    /// Hilig ng tanaw habang nagmomotor.
    roll: f32,
    /// Nakasilip sa scope ng tanke (0-1); lampas 0.5 = nasa scope na ang tanaw.
    pub silip: f32,
    /// Tulak ng putok ng kanyon sa camera sa likod ng tanke, at ang bilis nito.
    tulak: f32,
    tulak_v: f32,
    /// Lipat mula 3rd person papuntang spanutok: natitirang ikot para manatili sa tinututukan.
    owe: Vec2,
    /// Nagbebenda o tumutulong: nakababa na ang baril at kamay na lang (0-1), gaano na, at oras.
    benda: f32,
    benda_k: f32,
    tulong: bool,
    /// Nakasakay: sariling mata sa halip na 3rd person (B habang nakasakay).
    pub sa_loob: bool,
    /// Huling ibinato, habang tinatapos ang hagis.
    thrown: Option<WeaponId>,
}

/// Lawak ng tanaw sa scope ng tanke kumpara sa karaniwan.
pub const SILIP: f32 = 0.26;
/// Ang baril ay iginuguhit na maliit at malapit sa mata para hindi tumagos sa pader; pareho lang ang itsura sa screen.
const GUN_SCALE: f32 = 0.35;
/// Para sa mga larawan ng hawak sa unang-taong view.
#[derive(Resource)]
pub struct FpShow(pub PlayerSim);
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
            // Huwag alisin ang NoIndirectDrawing: sa GPU culling ng Bevy 0.20, pasulpot-sulpot na nawawala ang anino ng araw
            // (tumatagos ang liwanag sa mga gusali at parang kumukurap ang screen).
            (MainCam, Camera3d { depth_texture_usages: (bevy::render::render_resource::TextureUsages::RENDER_ATTACHMENT | bevy::render::render_resource::TextureUsages::TEXTURE_BINDING).into(), ..default() }, bevy::render::view::NoIndirectDrawing, Hdr, Msaa::Off, Smaa { preset: SmaaPreset::High }),
            Projection::from(PerspectiveProjection { near: 0.03, far: 60000.0, ..default() }),
            Tonemapping::AgX,
            Exposure { ev100: 9.7 },
            ColorGrading {
                global: ColorGradingGlobal { exposure: knob("EXP", 0.88), post_saturation: knob("SAT", 1.16), temperature: knob("TEMP", 0.0), ..default() },
                // pare-pareho sa tatlong bahagi: kapag magkaiba, may guhit na lumalabas sa langit
                shadows: section(1.0, knob("CON", 1.015), knob("GAM", 0.98)),
                midtones: section(1.0, knob("CON", 1.015), knob("GAM", 0.98)),
                highlights: section(1.0, knob("CON", 1.015), knob("GAM", 0.98)),
            },
            DistanceFog {
                color: Color::linear_rgb(0.27, 0.355, 0.47),
                directional_light_color: Color::linear_rgba(1.0, 0.78, 0.52, 0.30),
                directional_light_exponent: 14.0,
                falloff: FogFalloff::from_visibility_squared(knob("FOG", 5200.0)),
            },
            Skybox { image: Some(server.load("env/ginto.ktx2")), brightness: knob("SKY", 640.0), ..default() },
            env("ginto", knob("ENV", 560.0)),
            SpatialListener::new(0.24),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((GunPivot, Transform::default(), Visibility::default())).with_children(|p| {
                for w in crate::rig::armas().filter(|w| *w != WeaponId::Drone) {
                    let mut e = p.spawn((ViewModelRoot, ViewModel { w, mag: None, found: false }, Transform::default(), Visibility::Hidden));
                    e.with_children(|p| {
                        p.spawn(WorldAssetRoot(lib.guns[&w].clone()));
                    });
                    if w == WeaponId::Molotov {
                        e.insert(crate::fx::WickAt);
                    }
                }
            });
            p.spawn((MuzzleLight, PointLight { color: Color::srgb(1.0, 0.8, 0.5), intensity: 0.0, range: 9.0, ..default() }, Transform::from_xyz(0.1, 0.0, -0.7)));
        });
    commands.spawn((
        Sun,
        DirectionalLight { color: Color::linear_rgb(1.0, 0.92, 0.80), illuminance: knob("SUN", 7200.0), shadow_maps_enabled: false, ..default() },
        CascadeShadowConfigBuilder::default().build(),
        Transform::default().looking_to(-SUN_DIR, Vec3::Y),
    ));
}

/// Nasasanay ang mata: lumiliwanag nang kaunti sa loob ng bahay, dumidilim paglabas.
pub fn adapt(dim: Res<crate::isla::Dim>, time: Res<Time>, mut q: Query<&mut ColorGrading, With<MainCam>>, mut now: Local<f32>, photo: Option<Res<crate::demo::Photo>>) {
    let want = dim.0 as i32 as f32;
    if (want - *now).abs() < 0.002 && *now != 0.0 || want == *now {
        return;
    }
    let k = if photo.is_some() { 1.0 } else { 1.0 - (-2.6 * time.delta_secs()).exp() };
    *now += (want - *now) * k;
    if (want - *now).abs() < 0.004 {
        *now = want;
    }
    for mut g in &mut q {
        g.global.exposure = knob("EXP", 0.88) + knob("IN", 1.4) * *now;
    }
}

/// Unang bukas: pumili ng graphics ayon sa klase ng GPU.
pub fn detect(mut s: ResMut<Settings>, info: Option<Res<RenderAdapterInfo>>) {
    if s.detected {
        return;
    }
    let Some(i) = info else { return };
    s.quality = match format!("{:?}", i.device_type).as_str() {
        "DiscreteGpu" => Quality::High,
        "Cpu" => Quality::Low,
        _ => Quality::Low,
    };
    // integrated na GPU: mas maliit nang kaunti ang render
    if s.quality == Quality::Low {
        s.render = 0.85;
    }
    s.fx = crate::settings::Effects::of(s.quality);
    s.detected = true;
}

pub fn quality(mut commands: Commands, s: Res<Settings>, cams: Query<Entity, With<MainCam>>, added: Query<(), Added<Camera3d>>, mut win: Query<&mut Window, With<PrimaryWindow>>, mut map: ResMut<DirectionalLightShadowMap>) {
    if !s.is_changed() && added.is_empty() {
        return;
    }
    let q = s.quality;
    map.size = if q >= Quality::High { 4096 } else if q == Quality::Low { 1024 } else { 2048 };
    for c in &cams {
        let mut c = commands.entity(c);
        c.insert(Smaa { preset: if q == Quality::Low { SmaaPreset::Low } else { SmaaPreset::High } });
        if s.fx.bloom {
            c.insert(Bloom { intensity: 0.13, ..Bloom::NATURAL });
        } else {
            c.remove::<Bloom>();
        }
        if q >= Quality::High {
            c.insert(ContrastAdaptiveSharpening { enabled: true, sharpening_strength: 0.35, denoise: false });
        } else {
            c.remove::<ContrastAdaptiveSharpening>();
        }
    }
    if let Ok(mut w) = win.single_mut() {
        let want = if s.fullscreen { bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { bevy::window::WindowMode::Windowed };
        if w.mode != want {
            w.mode = want;
        }
    }
}

/// Mas maliit na render na pinalalaki sa buong screen; matalas pa rin ang HUD.
#[derive(Component)]
pub struct Upscale;
pub fn resolution(mut commands: Commands, s: Res<Settings>, win: Query<&Window, With<PrimaryWindow>>, cam: Query<Entity, With<MainCam>>, old: Query<Entity, With<Upscale>>, mut images: ResMut<Assets<Image>>, mut now: Local<UVec2>) {
    let (Ok(w), Ok(cam)) = (win.single(), cam.single()) else { return };
    let k = s.render.clamp(0.4, 1.0);
    let full = UVec2::new(w.physical_width(), w.physical_height());
    if full.x < 8 || full.y < 8 {
        return;
    }
    let want = if k > 0.99 { UVec2::ZERO } else { (full.as_vec2() * k).as_uvec2().max(UVec2::splat(64)) };
    if want == *now {
        return;
    }
    *now = want;
    for e in &old {
        commands.entity(e).despawn();
    }
    if want == UVec2::ZERO {
        commands.entity(cam).insert((RenderTarget::default(), bevy::ui::IsDefaultUiCamera));
        return;
    }
    let im = images.add(Image::new_target_texture(want.x, want.y, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None));
    commands.entity(cam).insert(RenderTarget::Image(im.clone().into())).remove::<bevy::ui::IsDefaultUiCamera>();
    commands.spawn((Upscale, Camera2d, Camera { order: 1, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() }, Msaa::Off, bevy::ui::IsDefaultUiCamera));
    commands.spawn((Upscale, GlobalZIndex(-100), Node { width: percent(100), height: percent(100), position_type: PositionType::Absolute, ..default() }, ImageNode { image: im, image_mode: NodeImageMode::Stretch, ..default() }));
}

/// Hangganan ng FPS para hindi uminit ang laptop; 60 lang sa menu.
pub fn pace(s: Res<Settings>, screen: Res<State<Screen>>, demo: Option<Res<crate::demo::Demo>>, photo: Option<Res<crate::demo::Photo>>, mut last: Local<Option<std::time::Instant>>) {
    let cap = if *screen.get() == Screen::Menu { if s.fps == 0 { 60 } else { s.fps.min(60) } } else { s.fps };
    let now = std::time::Instant::now();
    if cap == 0 || demo.is_some() || photo.is_some() {
        *last = None;
        return;
    }
    let step = std::time::Duration::from_secs_f64(1.0 / cap as f64);
    let next = last.map_or(now, |l| l + step);
    if next > now {
        // tulog hanggang malapit na, tapos hintayin nang eksakto
        let d = next - now;
        if d > std::time::Duration::from_millis(2) {
            std::thread::sleep(d - std::time::Duration::from_millis(1));
        }
        while std::time::Instant::now() < next {
            std::hint::spin_loop();
        }
        *last = Some(next);
    } else {
        *last = Some(now);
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

/// Mapa sa buong screen (M).
#[derive(Resource, Default)]
pub struct BigMap(pub bool);

pub fn controls(
    keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, motion: Res<AccumulatedMouseMotion>, mut wheel: MessageReader<MouseWheel>, mut wish: ResMut<Wish>, session: Option<ResMut<Session>>, typing: Res<Typing>, mut set: ResMut<Settings>,
    mut feel: ResMut<Feel>, mut last: Local<(u8, u8)>, demo: Option<Res<crate::demo::Demo>>, mut map: ResMut<BigMap>,
) {
    let Some(mut s) = session else { return };
    if demo.is_some() {
        return;
    }
    wish.buttons = 0;
    if typing.paused || typing.chat {
        wheel.clear();
        return;
    }
    let zoom = s.me.map_or(1.0, |m| 1.0 + (m.weapon().stats().aim_fov - 1.0) * m.aim);
    let zoom = if feel.silip > 0.5 { SILIP } else { zoom };
    let d = motion.delta * 0.0016 * set.sensitivity * zoom;
    wish.yaw -= d.x;
    wish.pitch = (wish.pitch - d.y).clamp(-1.53, 1.53);
    feel.yaw_rate = d;
    for (k, b) in [
        (KeyCode::KeyW, btn::FWD), (KeyCode::KeyS, btn::BACK), (KeyCode::KeyA, btn::LEFT), (KeyCode::KeyD, btn::RIGHT), (KeyCode::Space, btn::JUMP), (KeyCode::ControlLeft, btn::CROUCH), (KeyCode::KeyC, btn::CROUCH), (KeyCode::ShiftLeft, btn::SPRINT),
        (KeyCode::KeyR, btn::RELOAD),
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
    // FPV drone: K para isuot o hubarin ang goggles. Habang lumilipad, sa drone napupunta ang mga pindot.
    if let Some(m) = s.me {
        if keys.just_pressed(KeyCode::KeyK) && (m.drone.is_some() || m.drones > 0) {
            s.send(net::ClientMsg::Fly(m.drone.is_none()));
        }
        if m.drone.is_some() {
            if keys.pressed(KeyCode::KeyF) {
                wish.buttons |= btn::USE;
            }
            wish.prone = false;
            wish.slot = 255;
            feel.car_yaw = None;
            wheel.clear();
            return;
        }
    }
    let riding = s.me.is_some_and(|m| m.mode == Mode::Ride);
    feel.sa_loob &= riding;
    if keys.just_pressed(KeyCode::KeyB) {
        if riding { feel.sa_loob = !feel.sa_loob } else { set.third = !set.third }
    }
    if keys.just_pressed(KeyCode::KeyP) && s.phase == net::Phase::Lobby && s.room.as_ref().is_some_and(|r| r.host) {
        s.send(net::ClientMsg::Room(net::RoomReq::Start));
    }
    if keys.just_pressed(KeyCode::KeyM) {
        map.0 = !map.0;
    }
    let cur = s.me.map_or(0, |m| m.slot);
    if cur != last.0 {
        last.1 = last.0;
        last.0 = cur;
    }
    for (k, n) in [(KeyCode::Digit1, 0), (KeyCode::Digit2, 1), (KeyCode::Digit3, 2), (KeyCode::Digit4, 3), (KeyCode::Digit5, 4), (KeyCode::KeyG, 4), (KeyCode::Digit6, 10), (KeyCode::Digit7, 11)] {
        if keys.just_pressed(k) {
            wish.slot = n;
        }
    }
    // H: gamitin ang nararapat na gamot
    if keys.just_pressed(KeyCode::KeyH) && let Some(m) = s.me {
        wish.slot = if s.hp < 75 && m.heals[0] > 0 && (s.hp > 45 || m.heals[1] == 0) { 10 } else { 11 };
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        wish.slot = last.1;
    }
    // hawakan ang F sa tabi ng nakadown na kakampi
    let mate = s.fallen();
    if mate.is_some() && keys.pressed(KeyCode::KeyF) {
        wish.buttons |= btn::USE | btn::CROUCH;
        wish.buttons &= !(btn::AIM | btn::SPRINT);
        wish.prone = false;
    }
    if mate.is_none() && keys.pressed(KeyCode::KeyF) && crate::laro::bomba(&s).is_some() {
        wish.buttons = btn::USE | btn::CROUCH;
        wish.prone = false;
    }
    if mate.is_none() && keys.just_pressed(KeyCode::KeyF) {
        if s.me.is_some_and(|m| m.mode == Mode::Ride) {
            s.send(net::ClientMsg::Board(255));
        } else if let Some(l) = crate::soldiers::looked_at(&s, &wish) {
            s.send(net::ClientMsg::Pick(l.id));
        } else if let Some((id, _)) = crate::krate::beside(&s, &wish) {
            s.send(net::ClientMsg::Open(id));
        } else if let Some((id, ..)) = crate::cars::beside(&s, &wish) {
            s.send(net::ClientMsg::Board(id));
        }
    }
    if keys.just_pressed(KeyCode::KeyX) && cur < 3 {
        s.send(net::ClientMsg::Drop(cur));
    }
    // dapa: pindot lang; tatayo sa talon, yuko, o takbo
    let walking = s.me.is_some_and(|m| m.mode == Mode::Walk && !m.swimming());
    if keys.just_pressed(KeyCode::KeyZ) {
        wish.prone = !wish.prone;
    } else if wish.prone && [KeyCode::Space, KeyCode::ControlLeft, KeyCode::KeyC, KeyCode::ShiftLeft].into_iter().any(|k| keys.just_pressed(k)) {
        wish.prone = false;
    }
    wish.prone &= walking;
    if wish.prone {
        wish.buttons |= btn::PRONE;
        wish.buttons &= !(btn::JUMP | btn::CROUCH | btn::SPRINT);
    }
    // sakay: sumusunod ang tingin sa liko ng sasakyan; E para lumipat ng upuan
    let seat = s.me.and_then(|m| m.seat);
    let yaw = seat.and_then(|x| s.cars.get(&x.car)).map(|c| c.now.yaw);
    // tanke: nakapirme sa mundo ang tingin ng driver, para hindi nadadala ng liko ang asinta
    let pirmi = s.me.and_then(|m| m.car).is_some_and(|c| c.kind.armor());
    if let (Some(a), Some(b), false) = (feel.car_yaw, yaw, pirmi) {
        let d = b - a;
        wish.yaw += d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU;
    }
    feel.car_yaw = yaw;
    if let Some(x) = seat
        && keys.just_pressed(KeyCode::KeyE)
        && let Some(k) = s.cars.get(&x.car).map(|c| c.now.kind)
    {
        let n = k.stats().seats.len() as u8;
        let taken: Vec<u8> = s.remotes.iter().filter(|r| Some(*r.0) != s.id).filter_map(|r| r.1.now).filter_map(|v| v.seat).filter(|v| v.car == x.car).map(|v| v.seat).collect();
        if let Some(k) = (1..n).map(|k| (x.seat + k) % n).find(|k| !taken.contains(k)) {
            s.send(net::ClientMsg::Shift(k));
        }
    }
    for w in wheel.read() {
        let y = if w.unit == MouseScrollUnit::Line { w.y } else { w.y / 40.0 };
        if y.abs() > 0.1 && let Some(m) = s.me {
            let step = if y < 0.0 { 1 } else { 4 };
            let mut n = cur;
            for _ in 0..5 {
                n = (n + step) % 5;
                if m.slots[n as usize].is_some() {
                    break;
                }
            }
            wish.slot = n;
        }
    }
}

fn gun_melee(w: WeaponId) -> bool {
    w.melee() || w.throwable()
}
/// Taas at layo ng camera sa likod ng sasakyan.
fn habol(k: Option<Ride>) -> (f32, Vec3) {
    match k {
        Some(Ride::Tank) => (3.0, Vec3::new(0.0, 0.5, 9.6)),
        Some(Ride::Hukay) => (3.2, Vec3::new(2.3, 0.9, 10.2)),
        Some(Ride::Dozer) => (2.8, Vec3::new(0.0, 0.5, 8.8)),
        Some(Ride::Pickup) => (1.75, Vec3::new(0.0, 0.25, 7.4)),
        Some(Ride::Trak) => (2.1, Vec3::new(0.0, 0.3, 8.2)),
        Some(Ride::Jeep) => (2.15, Vec3::new(0.0, 0.25, 8.8)),
        Some(Ride::Motor | Ride::Scoot) => (1.35, Vec3::new(0.0, 0.15, 3.9)),
        _ => (1.45, Vec3::new(0.0, 0.2, 5.4)),
    }
}
pub fn camera(
    session: Option<Res<Session>>, mut wish: ResMut<Wish>, eye: Res<Eye>, set: Res<Settings>, time: Res<Time>, mut feel: ResMut<Feel>, isla: Res<Isla>, fpv: Res<crate::fpv::Goggles>,
    mut cam: Query<(&mut Transform, &mut Projection), With<MainCam>>, mut pivot: Query<&mut Transform, (With<GunPivot>, Without<MainCam>)>, win: Query<&Window, With<PrimaryWindow>>, demo: Option<Res<crate::demo::Demo>>, mut follow: Local<(Vec3, f32)>,
) {
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let dt = time.delta_secs();
    // sipa ng putok: pinakinis, at ibinabawas ang nailipat na sa tingin
    let given = std::mem::take(&mut wish.given);
    let kick = session.as_ref().and_then(|s| s.me).map_or([0.0; 2], |m| m.punch);
    let k = 1.0 - (-42.0 * dt).exp();
    feel.punch[0] -= given;
    feel.punch[0] += (kick[0] - feel.punch[0]) * k;
    feel.punch[1] += (kick[1] - feel.punch[1]) * k;
    let aspect = win.single().map_or(1.78, |w| w.width() / w.height().max(1.0)).max(1.0);
    let mut zoom = 1.0;
    // camera sa likuran, hindi tumatagos sa pader o lupa
    let behind = |at: Vec3, rot: Quat, off: Vec3| {
        let to = at + rot * off;
        let d = to - at;
        let len = d.length();
        let k = isla.0.raycast(at, d / len, len + 0.3, false).map_or(len, |h| (h.t - 0.3).max(0.2));
        let p = at + d / len * k;
        p.with_y(p.y.max(isla.0.height(p.x, p.z).max(0.0) + 0.35))
    };
    // 3rd person: maliban kung nakasilip sa scope o nakatayo ang mortar
    let over = session.as_ref().and_then(|s| s.me).is_some_and(|m| {
        // pagtutok: unang-taong view para magamit ang spanutok ng baril
        let sight = m.aim > 0.02 && !gun_melee(m.weapon());
        // kusang 3rd person kapag nakasakay
        let ride = m.mode == Mode::Ride && m.car.is_none();
        !sight && m.drone.is_none() && !fpv.on() && (set.third && m.mode == Mode::Walk || ride && !feel.sa_loob)
    });
    let peek = session.as_ref().and_then(|s| s.me).is_some_and(|m| m.car.is_some_and(|c| c.kind.armor())) && wish.buttons & btn::AIM != 0;
    feel.silip = if peek { (feel.silip + dt / 0.26).min(1.0) } else { (feel.silip - dt / 0.20).max(0.0) };
    let step = dt / 0.16;
    if over {
        feel.owe = Vec2::ZERO;
    } else if feel.back >= 1.0 {
        feel.owe = wish.shift;
    }
    feel.back = if over { (feel.back + step).min(1.0) } else { (feel.back - step).max(0.0) };
    if feel.owe != Vec2::ZERO {
        let pay = feel.owe * if feel.back == 0.0 { 1.0 } else { (step * 1.4).min(1.0) };
        feel.owe -= pay;
        wish.yaw += pay.x;
        wish.pitch = (wish.pitch + pay.y).clamp(-1.53, 1.53);
    }
    wish.shift = feel.owe;
    if let Some(p) = demo.as_ref().and_then(|d| d.camera) {
        *t = p;
    } else if let Some(p) = fpv.cam {
        *t = p;
        wish.shift = Vec2::ZERO;
        *follow = (t.translation, 0.0);
    } else if let Some(s) = &session {
        feel.shake = (feel.shake - dt * 2.2).max(0.0);
        let k = feel.shake * feel.shake * 0.03;
        let n = time.elapsed_secs() * 31.0;
        let jitter = Vec2::new((n * 1.3).sin() + (n * 2.1).cos(), (n * 1.7).cos() + (n * 2.6).sin()) * k;
        let look = Quat::from_euler(EulerRot::YXZ, wish.yaw + jitter.x, wish.pitch + jitter.y, 0.0);
        match s.me {
            Some(m) => {
                feel.dead = 0.0;
                let aim = m.aim;
                zoom = 1.0 + (m.weapon().stats().aim_fov - 1.0) * aim;
                match m.mode {
                    Mode::Walk => {
                        t.translation = eye.pos;
                        // mortar: ang mouse ay para sa layo, kaya nakapako sa tubo ang tingin
                        let d = if m.weapon() == WeaponId::Mortar { smooth(m.aim) } else { 0.0 };
                        // nakadown: nakatagilid at humihingal
                        let hurt = if m.down { 0.13 + 0.02 * (time.elapsed_secs() * 2.2).sin() } else { 0.0 };
                        // pag-akyat: yumuyuko at tumatagilid ang tanaw
                        let climb = m.vault.map_or(0.0, |v| (v.t * std::f32::consts::PI).sin());
                        t.rotation = Quat::from_euler(EulerRot::YXZ, wish.yaw + feel.punch[1] + jitter.x, (wish.pitch + feel.punch[0]) * (1.0 - d) - 0.10 * d + jitter.y - 0.13 * climb, feel.jolt.z * 0.10 + hurt - 0.075 * climb);
                    }
                    // pasahero: sariling mata
                    Mode::Ride if m.car.is_none() => {
                        t.translation = eye.pos;
                        t.rotation = Quat::from_euler(EulerRot::YXZ, wish.yaw + feel.punch[1] + jitter.x, wish.pitch + feel.punch[0] + jitter.y, feel.jolt.z * 0.10);
                    }
                    // scope ng tanke: periscope sa bubong ng turret, malaya ang tingin at humahabol ang kanyon
                    Mode::Ride if feel.silip > 0.5 => {
                        let c = m.seat.and_then(|x| s.cars.get(&x.car)).map_or(m.car.unwrap(), |c| c.now);
                        let top = c.rot() * Quat::from_rotation_y(c.turret) * Vec3::new(-0.42, 0.86, 0.10);
                        t.translation = c.at(TORE.x, TORE.y, TORE.z) + top;
                        let mut left = dt.min(0.1);
                        while left > 0.0 {
                            let h = left.min(0.008);
                            left -= h;
                            let acc = -110.0 * feel.tulak - 11.0 * feel.tulak_v;
                            feel.tulak_v += acc * h;
                            feel.tulak += feel.tulak_v * h;
                        }
                        t.rotation = Quat::from_euler(EulerRot::YXZ, wish.yaw + jitter.x * SILIP, wish.pitch + jitter.y * SILIP + 0.010 * feel.tulak, 0.0);
                        // papalapit pagkasilip
                        zoom = SILIP * (1.0 + 1.6 * (1.0 - smooth((feel.silip - 0.5) * 2.0)));
                    }
                    Mode::Ride => {
                        let c = m.seat.and_then(|x| s.cars.get(&x.car)).map_or(eye.pos, |c| c.now.pos);
                        let (up, off) = habol(m.car.map(|c| c.kind));
                        let pull = m.car.map_or(0.0, |c| c.speed.abs()) * 0.035;
                        // sumasabay nang kaunti ang tanaw sa hilig ng motor
                        let roll = m.car.filter(|c| c.kind.bike()).map_or(0.0, |c| c.roll);
                        feel.roll += (roll - feel.roll) * (1.0 - (-8.0 * dt).exp());
                        let mut left = dt.min(0.1);
                        while left > 0.0 {
                            let h = left.min(0.008);
                            left -= h;
                            let acc = -110.0 * feel.tulak - 11.0 * feel.tulak_v;
                            feel.tulak_v += acc * h;
                            feel.tulak += feel.tulak_v * h;
                        }
                        t.rotation = look * Quat::from_rotation_z(feel.roll * 0.22) * Quat::from_rotation_x(0.026 * feel.tulak);
                        t.translation = behind(c + Vec3::Y * up, look, off + Vec3::Z * (pull + 0.75 * feel.tulak));
                        zoom = 1.0 + pull * 0.12 + 0.05 * feel.tulak.max(0.0);
                    }
                    Mode::Plane => {
                        t.rotation = look;
                        t.translation = behind(eye.pos + Vec3::Y * 3.0, look, Vec3::new(0.0, 5.0, 40.0));
                    }
                    Mode::Fall | Mode::Chute => {
                        let far = if m.mode == Mode::Fall { Vec3::new(0.0, 1.2, 5.2) } else { Vec3::new(0.0, 3.6, 14.5) };
                        let shake = if m.mode == Mode::Fall { Vec3::new((n * 0.9).sin(), (n * 1.1).cos(), 0.0) * 0.012 } else { Vec3::ZERO };
                        t.rotation = look;
                        t.translation = behind(eye.pos - Vec3::Y * 0.4, look, far) + shake;
                    }
                }
                if feel.back > 0.0 {
                    // sa kanang balikat; lumalapit kapag tumututok
                    let k = smooth(feel.back);
                    let near = smooth(m.aim);
                    let rider = m.mode == Mode::Ride;
                    let seat = m.seat.and_then(|x| s.cars.get(&x.car)).map(|c| c.now);
                    let off = Vec3::new(0.52, 0.20 - 0.05 * near + 0.25 * m.prone, 2.45).lerp(Vec3::new(0.46, 0.10 + 0.25 * m.prone, 1.30), near);
                    let eye_at = t.translation;
                    // una pakanan, saka paurong: hindi lumulusot sa pader sa tabi
                    // hindi rin lumulusot sa mga sasakyan (maliban sa sinasakyan)
                    let clear = |a: Vec3, b: Vec3| {
                        let (d, len) = ((b - a).normalize_or_zero(), a.distance(b));
                        let k = s.cars.iter().filter(|c| m.seat.is_none_or(|x| x.car != *c.0)).filter_map(|c| c.1.now.ray(a, d, len + 0.3)).fold(len + 0.3, f32::min);
                        a + d * (k - 0.3).max(0.0)
                    };
                    let mut side = clear(eye_at, behind(eye_at, t.rotation, Vec3::new(off.x, off.y, 0.0) * k + Vec3::Z * 0.01));
                    let mut off = off;
                    if let Some(c) = seat.filter(|_| rider) {
                        // pasahero: mula sa likod ng buong sasakyan, gaya ng sa driver
                        let (up, o) = habol(Some(c.kind));
                        side = eye_at.lerp(c.pos + Vec3::Y * (up + o.y), k);
                        off = Vec3::Z * (o.z + c.speed.abs() * 0.035);
                    }
                    let back = clear(side, behind(side, t.rotation, Vec3::new(0.0, 0.0, off.z * k)));
                    feel.tight = back.distance(eye_at) < 0.80;
                    t.translation = back;
                    zoom = zoom.max(0.80);
                    // saan nakatapat ang gitna ng screen? Doon papuntahin ang bala na galing sa mata
                    let dir = look_dir(wish.yaw, wish.pitch);
                    let from = back + dir * (off.z * k).max(0.1);
                    let mut far = s.world.raycast(from, dir, 500.0, true).map_or(500.0, |h| h.t);
                    for (id, r) in &s.remotes {
                        let Some(v) = r.now.filter(|v| v.flags & net::F_ALIVE != 0 && Some(*id) != s.id) else { continue };
                        if let Some((d, _)) = hit_player(from, dir, &Pose { pos: v.pos, yaw: v.yaw, crouch: v.crouch, prone: v.prone, down: v.flags & shared::net::F_DOWN != 0, tail: 0.0 }) {
                            far = far.min(d);
                        }
                    }
                    for (id, c) in &s.cars {
                        if m.seat.is_none_or(|x| x.car != *id) && let Some(d) = c.now.ray(from, dir, far) {
                            far = d;
                        }
                    }
                    let to = from + dir * far - m.eye();
                    if over && to.length() > 1.6 && !m.weapon().melee() {
                        let yaw = (-to.x).atan2(-to.z);
                        let d = yaw - wish.yaw;
                        wish.shift = Vec2::new(d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU, (to.y / to.length()).asin() - wish.pitch);
                    }
                }
                *follow = (t.translation, 0.0);
            }
            None => {
                // pinapanood ang iba
                feel.dead = (feel.dead + dt).min(3.0);
                if let Some(v) = s.watch.and_then(|w| s.remotes.get(&w)).and_then(|r| r.now) && feel.dead > 1.6 {
                    let rot = Quat::from_euler(EulerRot::YXZ, v.yaw, v.pitch * 0.8, 0.0);
                    let car = v.seat.and_then(|x| s.cars.get(&x.car)).map(|c| c.now);
                    let v = crate::session::View { pos: car.map_or(v.pos, |c| c.pos + Vec3::Y * 0.8), ..v };
                    let high = if v.flags & net::F_FALL != 0 { 1.0 } else { 1.62 - 0.5 * v.crouch - if v.flags & net::F_DOWN != 0 { 0.20 } else { 0.45 } * v.prone };
                    let to = behind(v.pos + Vec3::Y * high, rot, Vec3::new(0.55, 0.28, if v.flags & (net::F_FALL | net::F_CHUTE) != 0 || car.is_some() { 7.0 } else { 2.5 }));
                    let k = if follow.0.distance(to) > 12.0 { 1.0 } else { 1.0 - (-14.0 * dt).exp() };
                    follow.0 = follow.0.lerp(to, k);
                    t.translation = follow.0;
                    t.rotation = if k >= 1.0 { rot } else { t.rotation.slerp(rot, 1.0 - (-12.0 * dt).exp()) };
                } else if s.id.is_some() {
                    let k = smooth(feel.dead / 1.2);
                    t.translation = (eye.pos + Vec3::Y * (0.6 * k)).with_y((eye.pos.y + 0.8 * k).max(isla.0.height(eye.pos.x, eye.pos.z) + 0.3));
                    t.rotation = Quat::from_euler(EulerRot::YXZ, wish.yaw, wish.pitch * (1.0 - k) - 0.9 * k, 0.0);
                    follow.0 = t.translation;
                }
            }
        }
    } else {
        // menu: sa harap ng mga tauhan sa dalampasigan
        let (at, yaw) = crate::soldiers::STAGE;
        let g = isla.0.height(at.x, at.z);
        let a = time.elapsed_secs() * 0.16;
        let r = Quat::from_rotation_y(yaw);
        t.translation = at.with_y(g + 1.38 + (a * 0.7).sin() * 0.03) + r * Vec3::new(-0.75 + a.sin() * 0.10, 0.0, -3.0);
        t.look_at(at.with_y(g + 1.08) + r * Vec3::new(0.62, 0.0, 0.0), Vec3::Y);
    }
    if let Projection::Perspective(p) = proj.as_mut() {
        let base = if fpv.on() && demo.as_ref().is_none_or(|d| d.camera.is_none()) { crate::fpv::LENTE } else if session.is_some() { set.fov } else { 62.0 };
        let t = (base.to_radians() / 2.0).tan() / aspect * zoom;
        p.fov = 2.0 * t.atan();
        // laging 50 degrees ang itsura ng baril kahit anong FOV o zoom
        let k = t / 25f32.to_radians().tan();
        for mut v in &mut pivot {
            v.scale = Vec3::new(GUN_SCALE * k, GUN_SCALE * k, GUN_SCALE);
        }
    }
}

/// Mga braso ng sariling tauhan, at ang magasin ng bawat baril.
pub fn index_nodes(
    mut commands: Commands, mut q: Query<(Entity, &mut ViewModel)>, mut arms: Query<(Entity, &mut Arms)>, kids: Query<&Children>, names: Query<&Name>, data: Query<(&Name, &Transform, &ChildOf)>, pivot: Query<Entity, With<GunPivot>>, session: Option<Res<Session>>,
    set: Res<Settings>, lib: Res<Library>,
) {
    for (e, mut v) in &mut q {
        if !v.found {
            for d in kids.iter_descendants(e) {
                if let Ok(n) = names.get(d) {
                    v.found |= n.as_str() == "body";
                    if n.as_str() == "mag" {
                        v.mag = Some(d);
                    }
                }
            }
        }
    }
    let look = session.as_ref().filter(|s| s.id.is_some()).map_or(set.look, |s| s.look()).min(LOOKS.len() as u8 - 1);
    let mut have = false;
    for (e, mut a) in &mut arms {
        if a.look != look {
            commands.entity(e).despawn();
            continue;
        }
        have = true;
        if a.bones.is_none() {
            a.bones = Bones::find(e, &kids, &data);
        }
    }
    if !have && let Ok(p) = pivot.single() {
        commands.spawn((ViewModelRoot, Arms { look, bones: None }, WorldAssetRoot(lib.arms[look as usize].clone()), Transform::default(), Visibility::Hidden, ChildOf(p)));
    }
}

fn wala() -> FpIn {
    FpIn { gun: Transform::IDENTITY, gamot: None, mag: 0.0, mag_at: Vec3::ZERO, bolt: 0.0, slide: Vec3::ZERO, free: Vec3::ZERO, climb: None }
}
/// Rolyo ng benda (0) at nakabalot sa bisig (1) sa unang-taong view.
#[derive(Component)]
pub struct Benda(usize, u8);
pub fn spawn_benda(mut commands: Commands, lib: Res<Library>, kits: Res<crate::isla::Kits>, pivot: Query<Entity, With<GunPivot>>, arms: Query<&Arms>, q: Query<(Entity, &Benda)>) {
    let Ok(p) = pivot.single() else { return };
    let Some(look) = arms.iter().next().map(|a| a.look) else { return };
    if !kits.ready() || q.iter().any(|b| b.1.1 == look) {
        return;
    }
    for (e, _) in &q {
        commands.entity(e).despawn();
    }
    for (i, n) in ["rolyo".to_string(), format!("nakabenda_{}", LOOKS[look as usize].0)].into_iter().enumerate() {
        let e = commands.spawn((ViewModelRoot, Benda(i, look), Transform::from_scale(Vec3::splat(0.0001)), Visibility::Inherited, ChildOf(p))).id();
        if let Some(k) = kits.all.get(&n) {
            for (m, mat) in &k.lod[0] {
                commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(lib.tinted(mat, 0)), crate::assets::InHand, bevy::light::NotShadowCaster, bevy::camera::visibility::NoFrustumCulling, bevy::camera::visibility::RenderLayers::layer(crate::ganda::HAND_LAYER), Transform::default(), ChildOf(e)));
            }
        }
    }
}

pub fn viewmodel(
    session: Option<Res<Session>>, eye: Res<Eye>, time: Res<Time>, mut feel: ResMut<Feel>, grips: Res<Grips>, mut q: Query<(&ViewModel, &mut Visibility, &mut Transform), (Without<MuzzleLight>, Without<Arms>)>, mut arms: Query<(&Arms, &mut Visibility), Without<ViewModel>>,
    mut nodes: Query<&mut Transform, (Without<ViewModel>, Without<MuzzleLight>, Without<MainCam>, Without<Benda>)>, cam: Query<&Transform, (With<MainCam>, Without<ViewModel>)>, mut light: Query<(&mut PointLight, &mut Transform), (With<MuzzleLight>, Without<ViewModel>, Without<MainCam>)>,
    demo: Option<Res<crate::demo::Demo>>, show: Option<Res<FpShow>>, mut benda: Query<(&Benda, &mut Transform), (Without<ViewModel>, Without<Arms>, Without<MuzzleLight>, Without<MainCam>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let f = &mut *feel;
    let acc = -f.kick * 420.0 - f.kick_v * 30.0;
    f.kick_v += acc * dt;
    f.kick += f.kick_v * dt;
    let acc = -f.jolt * 300.0 - f.jolt_v * 24.0;
    f.jolt_v += acc * dt;
    f.jolt += f.jolt_v * dt;
    f.swing = (f.swing - dt * 2.6).max(0.0);
    f.flash = (f.flash - dt).max(0.0);
    let rate = f.yaw_rate;
    f.sway += (Vec2::new(rate.x, rate.y).clamp_length_max(0.06) * 0.5 - f.sway) * (1.0 - (-9.0 * dt).exp());
    if let Ok((mut l, _)) = light.single_mut() {
        l.intensity = if f.flash > 0.0 { 16_000.0 } else { 0.0 };
    }
    let hide = demo.as_ref().is_some_and(|d| d.camera.is_some()) || f.back > 0.35;
    let help = session.as_ref().is_some_and(|s| s.helping().is_some());
    let me = session.as_ref().and_then(|s| s.me).filter(|m| !hide && !m.down && (m.mode == Mode::Walk && !m.swimming() || m.mode == Mode::Ride && m.car.is_none()));
    let me = me.filter(|m| m.drone.is_none_or(|_| f.drop < 0.97));
    let me = show.as_ref().map(|s| s.0).or(me);
    if let Some(s) = &show {
        (f.drop, f.kick, f.sprint) = (0.0, 0.0, s.0.sprint);
        f.benda = if s.0.heal > 0.0 { 1.0 } else { 0.0 };
    }
    if let Some(m) = &me {
        f.bob += dt * eye.speed * 1.75;
        // nakababa ang baril habang tumatawid o gumagapang
        let low = if m.vault.is_some() { 1.0 } else if m.prone > 0.5 && eye.speed > 0.4 { 0.35 } else { 0.0 };
        f.low += (low - f.low) * (1.0 - (-13.0 * dt).exp());
        f.sprint += (m.sprint - f.sprint) * (1.0 - (-14.0 * dt).exp());
        let drawing = m.cooldown / m.weapon().stats().draw.max(0.1);
        if f.drop > 0.0 {
            f.drop = f.drop.min(drawing.clamp(0.0, 1.0));
        }
        // una munang ibinababa ang baril, saka umaangat ang mga kamay; pabaligtad pagkatapos
        let busy = m.heal > 0.0 || help;
        if m.heal > 0.0 {
            f.benda_k = 1.0 - m.heal / HEALS[m.heal_kind.min(1) as usize].0;
        }
        if busy {
            f.tulong = help;
        }
        f.benda = if busy { (f.benda + dt / 0.36).min(1.0) } else { (f.benda - dt / 0.30).max(0.0) };
        if f.benda > 0.0 {
            f.drop = f.drop.max((f.benda * 2.0).min(1.0));
        }
        if m.drone.is_some() {
            f.drop = (f.drop + dt * 4.0).min(1.0);
        }
    }
    let mut shown = false;
    if f.swing <= 0.30 {
        f.thrown = None;
    }
    // umaakyat: mga kamay lang ang kita, nakakapit sa gilid
    let climb = me.and_then(|m| m.vault).map(|v| v.t);
    if let Some(t) = climb {
        for (arm, mut av) in &mut arms {
            let Some(b) = &arm.bones else { continue };
            let i = FpIn { climb: Some(t), ..wala() };
            b.apply(&first_person(&b.rest, &grips.get(arm.look, WeaponId::Ar4), &i), &mut nodes);
            av.set_if_neq(Visibility::Inherited);
            shown = true;
        }
        f.drop = 1.0;
    }
    let me = me.filter(|_| climb.is_none());
    let gamot = me.is_some() && f.benda > 0.5;
    let mut wraps = [Transform::from_scale(Vec3::splat(0.0001)); 2];
    if gamot {
        for (arm, mut av) in &mut arms {
            let Some(b) = &arm.bones else { continue };
            let i = FpIn { gamot: Some((f.tulong, time.elapsed_secs(), smooth((f.benda - 0.5) * 2.0))), ..wala() };
            let pose = first_person(&b.rest, &grips.get(arm.look, WeaponId::Ar4), &i);
            b.apply(&pose, &mut nodes);
            if !f.tulong {
                wraps = crate::rig::benda(&b.rest, &pose, f.benda_k);
            }
            av.set_if_neq(Visibility::Inherited);
            shown = true;
        }
    }
    for (b, mut t) in &mut benda {
        *t = wraps[b.0];
    }
    let me = me.filter(|_| !gamot);
    for (v, mut vis, mut t) in &mut q {
        let Some(m) = me.filter(|m| f.thrown.unwrap_or(m.weapon()) == v.w) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let k = marks(v.w);
        let st = v.w.stats();
        let scoped = st.scope && m.aim > 0.85 || v.w == WeaponId::Mortar && m.aim > 0.35;
        vis.set_if_neq(if scoped { Visibility::Hidden } else { Visibility::Inherited });
        let pistol = v.w.class() == 2;
        let hip = match v.w {
            WeaponId::P12 | WeaponId::S38 => Vec3::new(0.085, -0.115, -0.40),
            WeaponId::Bolo => Vec3::new(0.17, -0.10, -0.42),
            WeaponId::Balisong => Vec3::new(0.135, -0.088, -0.36),
            WeaponId::Frag | WeaponId::Smoke => Vec3::new(0.13, -0.12, -0.34),
            WeaponId::C4 | WeaponId::Trip => Vec3::new(0.105, -0.080, -0.36),
            WeaponId::Remote => Vec3::new(0.105, -0.105, -0.33),
            WeaponId::Molotov => Vec3::new(0.15, -0.125, -0.40),
            WeaponId::Mg5 => Vec3::new(0.115, -0.165, -0.40),
            WeaponId::Kal50 => Vec3::new(0.035, -0.190, -0.47),
            WeaponId::Rpg => Vec3::new(0.150, -0.150, -0.34),
            WeaponId::Mortar => Vec3::new(0.150, -0.215, -0.40),
            WeaponId::Au5 => Vec3::new(0.105, -0.155, -0.36),
            WeaponId::Lr7 | WeaponId::K30 | WeaponId::Dm14 => Vec3::new(0.11, -0.148, -0.40),
            _ => Vec3::new(0.105, -0.14, -0.40),
        };
        let ads = -k.sight + Vec3::new(0.0, 0.0, if pistol { -0.36 } else if k.optic { -0.18 } else { -0.20 });
        let a = m.aim * m.aim * (3.0 - 2.0 * m.aim);
        let run = (eye.speed / RUN).min(1.35) * if eye.grounded { 1.0 } else { 0.2 };
        let calm = 1.0 - 0.88 * a;
        let breathe = (time.elapsed_secs() * 1.6).sin() * 0.0016;
        let mut p = hip.lerp(ads, a);
        p += Vec3::new(f.bob.sin() * 0.009, -f.bob.cos().abs() * 0.011 + 0.005, 0.0) * run * calm * (1.0 + f.sprint) + Vec3::Y * breathe * calm;
        p += Vec3::new(f.sway.x * -0.5, f.sway.y * 0.5, 0.0) * calm;
        p.z += f.kick * (1.0 - 0.45 * a);
        p.y += f.kick * 0.08 * (1.0 - a);
        let mut r = Quat::from_euler(EulerRot::YXZ, (0.035 - f.sway.x * 1.4) * calm, (f.kick * 0.9 + f.sway.y * 1.2) * calm, (-0.03 - f.sway.x * 2.0) * calm);
        // talbog ng putok: umaangat ang dulo, bahagyang pumipihit
        let j = f.jolt * (1.0 - 0.60 * a);
        r = Quat::from_euler(EulerRot::YXZ, j.y, j.x, j.z) * r;
        p += Vec3::new(-j.y * 0.05, -j.x * 0.10, j.x * 0.16);
        // takbo: nakapahilis ang baril sa dibdib
        let sp = smooth(f.sprint);
        if v.w == WeaponId::Kal50 {
            // nakapatong sa poste: hindi umuugoy sa hakbang
        } else if v.w.class() == 0 {
            p += Vec3::new(-0.035, -0.035, 0.055) * sp;
            r = Quat::from_euler(EulerRot::YXZ, 0.62 * sp + 0.05 * f.bob.sin() * sp, -0.20 * sp, 0.22 * sp) * r;
        } else {
            p += Vec3::new(0.0, -0.05, 0.03) * sp;
            r = Quat::from_rotation_x(-0.35 * sp) * r;
        }
        p += Vec3::new(-0.03, -0.20, 0.10) * f.low;
        r = Quat::from_euler(EulerRot::YXZ, 0.5 * f.low, 0.35 * f.low, 0.3 * f.low) * r;
        // paghugot
        let dr = f.drop * f.drop;
        p += Vec3::new(0.02, -0.26, 0.06) * dr;
        r = Quat::from_rotation_x(-0.9 * dr) * r;
        let mut mag = Vec3::ZERO;
        let mut flip = 0.0f32;
        // rocket: wala sa dulo kapag naiputok na
        let mut loaded = v.w != WeaponId::Rpg || m.mag[m.slot.min(2) as usize] > 0;
        if v.w == WeaponId::Mortar {
            p += Vec3::new(0.0, -0.30, 0.05) * smooth(m.aim / 0.35);
        }
        let mut i = FpIn { free: Vec3::new(-0.20, -0.30, -0.26) + Vec3::new(0.0, f.bob.sin() * 0.02 * run, 0.03 * f.bob.cos() * run), ..wala() };
        if m.reload > 0.0 {
            let x = 1.0 - m.reload / st.reload;
            let tilt = pulse(x, 0.0, 0.18, 0.8, 1.0);
            r = Quat::from_euler(EulerRot::YXZ, 0.12 * tilt, 0.28 * tilt, -0.42 * tilt) * r;
            p += Vec3::new(-0.03, -0.02, 0.03) * tilt;
            match v.w {
                WeaponId::Lr7 | WeaponId::K30 => {
                    let b = pulse(x, 0.06, 0.18, 0.76, 0.90);
                    i.bolt = pulse(x, 0.03, 0.10, 0.16, 0.26) + pulse(x, 0.70, 0.78, 0.88, 0.96);
                    mag.z = 0.07 * b;
                    i.mag = pulse(x, 0.24, 0.36, 0.62, 0.74);
                    i.mag_at = Vec3::new(-0.01, -0.09 + 0.025 * (x * 40.0).sin(), 0.01);
                }
                WeaponId::Rpg => {
                    // isinasalpak ang rocket mula sa harap
                    let k = ((x - 0.36) / 0.30).clamp(0.0, 1.0);
                    let away = (1.0 - k) * (1.0 - k);
                    loaded = x > 0.20;
                    let up = 1.0 - ((x - 0.20) / 0.14).clamp(0.0, 1.0);
                    mag = Vec3::new(-0.05 * away - 0.10 * up, -0.05 * away - 0.34 * up, -0.17 * away);
                    i.mag = pulse(x, 0.08, 0.20, 0.70, 0.84);
                    i.mag_at = mag;
                }
                WeaponId::Mortar => {}
                WeaponId::Vk12 => {
                    // isa-isang bala sa ilalim
                    let n = (x * 6.0).fract();
                    i.mag = pulse(x, 0.05, 0.12, 0.84, 0.94);
                    i.mag_at = Vec3::new(-0.01, -0.03 - 0.07 * pulse(n, 0.0, 0.3, 0.5, 1.0), 0.03 * n);
                    let s = pulse(x, 0.88, 0.92, 0.94, 0.99);
                    mag.z = 0.07 * s;
                }
                _ => {
                    let out = pulse(x, 0.18, 0.36, 0.44, 0.62);
                    mag = Vec3::new(-0.05, -0.26, 0.05) * out;
                    i.mag = pulse(x, 0.07, 0.17, 0.68, 0.82);
                    i.mag_at = mag;
                }
            }
        } else if st.bolt && m.cooldown > 0.0 && f.drop < 0.05 {
            let x = 1.0 - m.cooldown / (60.0 / st.rpm);
            let s = pulse(x, 0.30, 0.48, 0.56, 0.76);
            mag.z = 0.075 * s;
            if v.w == WeaponId::Vk12 {
                i.slide.z = 0.075 * s;
                r = Quat::from_rotation_x(0.05 * s) * r;
            } else {
                i.bolt = pulse(x, 0.18, 0.32, 0.72, 0.88);
                i.slide = Vec3::ZERO;
                r = Quat::from_rotation_z(-0.1 * pulse(x, 0.25, 0.4, 0.65, 0.85)) * r;
            }
        }
        match v.w {
            WeaponId::Bolo => {
                let s = 1.0 - f.swing;
                let sw = if f.swing > 0.0 { pulse(s, 0.0, 0.28, 0.4, 1.0) } else { 0.0 };
                r = Quat::from_euler(EulerRot::YXZ, 0.35 + 1.25 * sw, 0.75 - 1.1 * sw, -0.35 - 0.7 * sw) * r;
                p += Vec3::new(-0.2, 0.03, -0.14) * sw;
            }
            WeaponId::Balisong => {
                let s = 1.0 - f.swing;
                let sw = if f.swing > 0.0 { pulse(s, 0.0, 0.18, 0.30, 0.85) } else { 0.0 };
                r = Quat::from_euler(EulerRot::YXZ, 0.42 - 0.30 * sw, 0.62 - 0.62 * sw, -0.30 + 0.55 * sw) * r;
                p += Vec3::new(-0.09, 0.055, -0.20) * sw;
                // pagbukas: iikot ang isang hawakan habang pumipitik ang pulso
                let o = f.drop;
                if o > 0.0 {
                    p += Vec3::new(-0.02, 0.17, -0.02) * dr;
                    r = Quat::from_rotation_z(0.9 * (o * 9.0).sin() * o) * r;
                    flip = o * (1.6 - 0.6 * o) * std::f32::consts::TAU * 1.5;
                }
            }
            WeaponId::Remote => {
                // itataas nang kaunti at pipisilin
                let k = if f.swing > 0.0 { pulse(1.0 - f.swing, 0.0, 0.16, 0.34, 0.95) } else { 0.0 };
                p += Vec3::new(-0.045, 0.030, -0.035) * k;
                r = Quat::from_euler(EulerRot::YXZ, 0.28 * k, 0.16 * k, 0.12 * k) * r;
            }
            WeaponId::Trip => {
                // idinidiin paharap at pababa
                let k = if f.swing > 0.0 { pulse(1.0 - f.swing, 0.0, 0.26, 0.36, 0.95) } else { 0.0 };
                p += Vec3::new(-0.10, 0.02, -0.30) * k;
                r = Quat::from_rotation_x(-0.45 * k) * r;
            }
            WeaponId::C4 => {
                // bwelo sa ibaba ng dibdib, saka abot paharap
                let w = smooth(m.wind);
                let s = 1.0 - f.swing;
                let (sw, left) = if f.swing > 0.0 { (pulse(s, 0.0, 0.24, 0.36, 0.95), 1.0 - smooth(s / 0.16)) } else { (0.0, w) };
                p += Vec3::new(0.025, 0.015, 0.10) * left + Vec3::new(-0.10, 0.10, -0.34) * sw;
                r = Quat::from_euler(EulerRot::YXZ, 0.0, 0.35 * left - 0.85 * sw, 0.0) * r;
            }
            WeaponId::Frag | WeaponId::Smoke | WeaponId::Molotov => {
                // hugot ng pin, bwelo sa likod ng balikat, saka hagis paharap
                let w = smooth(m.wind);
                let s = 1.0 - f.swing;
                let (sw, left) = if f.swing > 0.0 { (pulse(s, 0.0, 0.24, 0.36, 0.95), 1.0 - smooth(s / 0.16)) } else { (0.0, w) };
                p += Vec3::new(0.05, 0.135, 0.15) * left + Vec3::new(-0.11, 0.13, -0.34) * sw;
                r = Quat::from_euler(EulerRot::YXZ, 0.0, 0.75 * left - 1.15 * sw, -0.25 * left) * r;
                let pin = pulse(m.wind, 0.0, 0.25, 0.40, 0.75);
                let point = smooth((m.wind - 0.45) * 2.0).max(if f.swing > 0.0 { left } else { 0.0 });
                i.free = i.free.lerp(p + Vec3::new(-0.045, 0.02, -0.02), pin).lerp(Vec3::new(-0.15, -0.115, -0.44), point);
            }
            _ => {}
        }
        *t = Transform { translation: p, rotation: r, scale: Vec3::ONE };
        i.gun = *t;
        if v.w.throwable() && v.w != WeaponId::Remote && f.swing > 0.30 {
            // nabitawan na
            t.scale = Vec3::splat(0.0001);
        }
        if let Ok(c) = cam.single() {
            f.muzzle_world = c.transform_point(t.transform_point(k.muzzle) * GUN_SCALE);
        }
        if let Ok((_, mut lt)) = light.single_mut() {
            lt.translation = t.transform_point(k.muzzle);
        }
        if let Some(mut n) = v.mag.and_then(|e| nodes.get_mut(e).ok()) {
            n.translation = mag;
            n.scale = if loaded { Vec3::ONE } else { Vec3::splat(0.0001) };
            if v.w == WeaponId::Balisong {
                // bisagra ng hawakan
                let q = Quat::from_rotation_x(flip);
                let at = Vec3::new(0.0, 0.0088, 0.0);
                (n.translation, n.rotation) = (at - q * at, q);
            }
        }
        for (arm, mut av) in &mut arms {
            let Some(b) = &arm.bones else { continue };
            let pose = first_person(&b.rest, &grips.get(arm.look, v.w), &i);
            b.apply(&pose, &mut nodes);
            av.set_if_neq(if scoped { Visibility::Hidden } else { Visibility::Inherited });
            shown = true;
        }
    }
    if !shown {
        for (_, mut av) in &mut arms {
            av.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Tunog at effects ng sariling kilos.
pub fn own_effects(mut msgs: MessageReader<GameMsg>, session: Option<Res<Session>>, mut feel: ResMut<Feel>, mut balas: ResMut<crate::lipad::Balas>, mut recoil: ResMut<crate::yupi::Putok>, mut fx: Fx, mut sfx: Sfx, cam: Query<&Transform, With<MainCam>>, mut reload: Local<Vec<(f32, &'static str)>>, time: Res<Time>) {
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
            SimEvent::Fire { weapon, origin, dir, pellet } => {
                let st = weapon.stats();
                if weapon.melee() {
                    feel.swing = 1.0;
                    sfx.play("swing", 0.7, None);
                    continue;
                }
                let aim = s.me.map_or(0.0, |m| m.aim);
                let scoped = st.scope && aim > 0.85;
                if pellet == 0 {
                    sfx.play(st.file, 0.75, None);
                    if weapon == WeaponId::Kanyon {
                        fx.cannon(origin, dir, s.world.height(origin.x, origin.z));
                        recoil.0.push(origin);
                        feel.shake = feel.shake.max(1.25);
                        feel.tulak_v += 13.0;
                        balas.fire(s.id.unwrap_or(255), weapon, origin, dir, origin, s.me.and_then(|m| m.seat).map(|x| x.car), false);
                        continue;
                    }
                    // bawat baril ay may sariling lakas ng talbog
                    let n = s.me.map_or(0, |m| m.shots) as f32;
                    let up = (st.recoil.0 * 0.62).min(2.6);
                    feel.jolt_v += Vec3::new(up, (n * 2.3).sin() * st.recoil.1 * 0.9, (n * 1.7).cos() * (0.35 + st.recoil.1 * 1.3));
                    feel.shake = feel.shake.max((st.recoil.0 * 0.11).min(0.55));
                    feel.kick = (feel.kick + if st.blast.is_some() || st.bolt { 0.09 } else if weapon.class() == 2 { 0.035 } else { 0.03 }).min(0.1);
                    feel.flash = 0.035;
                    if weapon == WeaponId::Rpg {
                        fx.backblast(if feel.back > 0.5 { feel.muzzle_world - dir * 1.25 } else { origin - dir * 0.9 - Vec3::Y * 0.05 }, -dir);
                    }
                    if weapon == WeaponId::Mortar {
                        fx.flash_world(weapon, origin, dir);
                        for k in 0..6 {
                            fx.puff(origin + dir * 0.2 * k as f32, dir * (3.0 + k as f32), 0.28, 1.5, 1.1, Color::srgba(0.66, 0.65, 0.62, 0.40));
                        }
                    } else if !scoped && feel.back < 0.5 {
                        fx.flash_view(weapon, marks(weapon).muzzle);
                    }
                    if !st.bolt && st.blast.is_none() && let Ok(c) = cam.single() {
                        fx.shell(if feel.back > 0.5 { feel.muzzle_world - dir * 0.42 } else { c.translation + c.rotation * Vec3::new(0.13, -0.09, -0.36) }, c.rotation);
                    }
                    if st.bolt {
                        reload.push((60.0 / st.rpm * 0.36, "bolt"));
                    }
                }
                // mula sa dulo ng baril ang guhit; mula sa mata ang totoong lipad
                if feel.back > 0.5 && pellet == 0 && weapon != WeaponId::Mortar {
                    fx.flash_world(weapon, feel.muzzle_world, dir);
                }
                let muzzle = if scoped && feel.back < 0.5 { origin - Vec3::Y * 0.06 } else { feel.muzzle_world };
                balas.fire(s.id.unwrap_or(255), weapon, origin, dir, muzzle, s.me.and_then(|m| m.seat).map(|x| x.car), pellet > 1);
            }
            SimEvent::Windup => sfx.play("mag_out", 0.35, None),
            SimEvent::Throw { weapon, .. } => {
                feel.swing = 1.0;
                feel.thrown = Some(weapon);
                sfx.play("throw", 0.8, None);
            }
            SimEvent::Lagay { .. } => {
                feel.swing = 1.0;
                feel.thrown = Some(WeaponId::Trip);
            }
            SimEvent::Pasabog => {
                feel.swing = 1.0;
                feel.thrown = Some(WeaponId::Remote);
                sfx.play("pihit", 0.9, None);
            }
            SimEvent::DryFire => sfx.play("dry", 0.8, None),
            SimEvent::Reload => {
                if let Some(m) = s.me {
                    let d = m.weapon().stats().reload;
                    reload.clear();
                    if m.weapon() == WeaponId::Mortar {
                        reload.push((d * 0.30, "mortar_karga"));
                    } else if m.weapon() == WeaponId::Rpg {
                        reload.extend([(d * 0.22, "mag_out"), (d * 0.62, "mag_in")]);
                    } else if m.weapon() == WeaponId::Vk12 {
                        reload.extend((0..5).map(|k| (d * (0.14 + 0.15 * k as f32), "mag_in")));
                        reload.push((d * 0.9, "bolt"));
                    } else {
                        reload.extend([(d * 0.2, "mag_out"), (d * 0.58, "mag_in"), (d * 0.8, "bolt")]);
                    }
                }
            }
            SimEvent::Draw => {
                feel.drop = 1.0;
                reload.clear();
                sfx.play(if s.me.is_some_and(|m| m.weapon() == WeaponId::Balisong) { "balisong" } else { "draw" }, 0.7, None);
            }
            SimEvent::Jump => sfx.step(None, 0.5, s.me.map_or(Surface::Dirt, |m| s.world.surface_under(m.pos))),
            SimEvent::Land(v) => {
                if v > 3.0 {
                    sfx.play("land", (v / 12.0).min(0.8), None);
                }
            }
            SimEvent::Exit => sfx.play("throw", 0.9, None),
            SimEvent::Chute => sfx.play("chute", 0.9, None),
            SimEvent::HealStart(_) => {
                reload.clear();
                sfx.play("heal", 0.8, None);
            }
            SimEvent::Healed(_) => sfx.play("pick", 0.6, None),
            SimEvent::Splash => sfx.play("splash", 0.8, None),
            SimEvent::Vault => sfx.play("throw", 0.5, None),
            // pinapatunog ng server para sa lahat
            SimEvent::Horn | SimEvent::Rev | SimEvent::Give(_) | SimEvent::Sabog(_) | SimEvent::Bitaw => {}
            SimEvent::Sira(_) => {
                feel.shake = feel.shake.max(0.45);
                feel.tulak_v += 4.0;
            }
            SimEvent::Dig(_) => feel.jolt.y -= 0.35,
            SimEvent::Crash(v) => {
                sfx.play("impact_m", (v / 10.0).min(1.0), None);
                sfx.play("land", (v / 12.0).min(1.0), None);
                feel.shake = feel.shake.max((v / 14.0).min(0.9));
            }
        }
    }
}

pub fn own_steps(session: Option<Res<Session>>, eye: Res<Eye>, time: Res<Time>, mut sfx: Sfx, mut d: Local<f32>) {
    let Some(s) = session else { return };
    let Some(me) = s.me.filter(|m| m.mode == Mode::Walk) else { return };
    if !eye.grounded || eye.speed < 1.0 {
        return;
    }
    *d += eye.speed * time.delta_secs();
    let swim = me.swimming();
    if me.vault.is_some() {
        return;
    }
    if me.prone > 0.5 {
        if *d > 0.9 {
            *d = 0.0;
            sfx.step(None, 0.05, Surface::Dirt);
        }
        return;
    }
    if *d > if swim { 2.6 } else { 2.1 } {
        *d = 0.0;
        if swim {
            sfx.play("splash", 0.25, None);
            return;
        }
        let v = if eye.speed < RUN * 0.62 { 0.07 } else if me.sprint > 0.5 { 0.42 } else { 0.30 };
        sfx.step(None, v, s.world.surface_under(me.pos));
    }
}

/// Hangin sa pagbagsak at ugong ng eroplano: palaging tumutunog, lakas lang ang nagbabago.
#[derive(Component)]
pub struct Loop(pub &'static str);
pub fn loops(session: Option<Res<Session>>, set: Res<Settings>, cam: Query<&GlobalTransform, With<MainCam>>, mut q: Query<(&Loop, &mut AudioSink)>, time: Res<Time>, mut now: Local<[f32; 6]>, fpv: Res<crate::fpv::Goggles>, kits: Res<Kits>, sky: Res<crate::panahon::Panahon>) {
    let ear = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let (mut wind, mut hum) = (0.0, 0.0);
    if let Some(s) = &session && kits.ready() {
        if let Some(m) = s.me {
            wind = match m.mode {
                Mode::Fall => (m.vel.length() / 60.0).min(1.0),
                Mode::Chute => 0.22,
                _ => 0.0,
            };
        }
        if let Some((p, _)) = s.plane_now() {
            hum = 0.8 / (1.0 + (p.distance(ear) / 90.0).powi(2));
        }
    }
    let k = 1.0 - (-4.0 * time.delta_secs()).exp();
    // ulan: sa labas, o tumatama sa bubong sa ibabaw
    let wet = if session.is_some() && kits.ready() && sky.now == net::Sky::Ulan { 1.0 } else { 0.0 };
    let (out, under) = if sky.roof { (0.14, 0.55) } else { (0.50, 0.0) };
    for (n, v) in now.iter_mut().zip([wind, hum, wet * out, wet * under, session.as_ref().and_then(|s| s.me).map_or(0.0, |m| m.down as i32 as f32 * 0.85), if fpv.on() { 0.03 + 0.42 * fpv.snow * fpv.snow } else { 0.0 }]) {
        *n += (v - *n) * k;
    }
    for (l, mut a) in &mut q {
        a.set_volume(bevy::audio::Volume::Linear(now[["wind", "hum", "ulan", "ulan_loob", "pintig", "static"].iter().position(|n| *n == l.0).unwrap_or(0)] * set.volume));
    }
}
