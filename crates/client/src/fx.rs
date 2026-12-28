//! Panandaliang effects at tunog.
use crate::assets::{Library, ViewModelRoot};
use crate::isla::{Kits, spawn_parts};
use crate::session::Session;
use crate::settings::Settings;
use crate::view::MainCam;
use bevy::audio::{PlaybackSettings, SpatialScale, Volume};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rand::Rng;
use shared::{FIRE_RADIUS, FIRE_TIME, SMOKE_RADIUS, SMOKE_TIME, Surface, WeaponId};
use std::collections::{HashMap, VecDeque};

#[derive(Resource)]
pub struct FxMeshes {
    quad: Handle<Mesh>,
    bit: Handle<Mesh>,
    beam: Handle<Mesh>,
    shell: Handle<Mesh>,
    tracer: Handle<StandardMaterial>,
    spark: Handle<StandardMaterial>,
    chip: Handle<StandardMaterial>,
    brass: Handle<StandardMaterial>,
}
#[derive(Resource, Default)]
pub struct Holes(VecDeque<Entity>);

#[derive(Component)]
pub struct Life {
    t: f32,
    max: f32,
}
#[derive(Component)]
pub struct Move {
    v: Vec3,
    g: f32,
    spin: Vec3,
    floor: f32,
}
#[derive(Component)]
pub struct Beam {
    dir: Vec3,
    left: f32,
}
#[derive(Component)]
pub struct Puff {
    grow: f32,
    alpha: f32,
    roll: f32,
}
#[derive(Component)]
pub struct Tongue {
    size: f32,
    wide: f32,
    v: Vec3,
}
/// Apoy ng molotov sa lupa.
#[derive(Component)]
pub struct Blaze {
    t: f32,
    puff: f32,
}
/// Lalagyan ng apoy sa basahan ang modelong ito.
#[derive(Component)]
pub struct WickAt;
#[derive(Component)]
pub struct Wick(f32);
#[derive(Component)]
pub struct Glow(f32);
#[derive(Component)]
pub struct Cloud {
    roll: f32,
    from: Vec3,
    to: Vec3,
    size: f32,
    spin: f32,
}

pub fn setup(mut commands: Commands, mut m: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let glow = |r: f32, g: f32, b: f32| StandardMaterial { base_color: Color::LinearRgba(LinearRgba::rgb(r, g, b)), unlit: true, fog_enabled: false, ..default() };
    commands.insert_resource(FxMeshes {
        quad: m.add(Rectangle::new(1.0, 1.0)),
        bit: m.add(Cuboid::new(1.0, 1.0, 1.0)),
        beam: m.add(Cuboid::new(0.012, 0.012, 1.0)),
        shell: m.add(Cylinder::new(0.0035, 0.02).mesh().resolution(8)),
        tracer: mats.add(StandardMaterial { alpha_mode: AlphaMode::Add, ..glow(9.0, 5.6, 2.2) }),
        spark: mats.add(glow(22.0, 11.0, 3.2)),
        chip: mats.add(StandardMaterial { base_color: Color::srgb(0.42, 0.4, 0.37), perceptual_roughness: 1.0, ..default() }),
        brass: mats.add(StandardMaterial { base_color: Color::srgb(0.85, 0.65, 0.3), metallic: 0.9, perceptual_roughness: 0.35, ..default() }),
    });
}

#[derive(SystemParam)]
pub struct Fx<'w, 's> {
    commands: Commands<'w, 's>,
    m: Res<'w, FxMeshes>,
    lib: Res<'w, Library>,
    mats: ResMut<'w, Assets<StandardMaterial>>,
    holes: ResMut<'w, Holes>,
    vms: Query<'w, 's, (Entity, &'static Visibility), With<ViewModelRoot>>,
}
impl Fx<'_, '_> {
    fn facing(n: Vec3) -> Quat {
        Quat::from_rotation_arc(Vec3::Z, n)
    }
    pub fn flash_view(&mut self, w: WeaponId, at: Vec3, seed: u32) {
        let size = match w {
            WeaponId::Sm9 => 0.09,
            WeaponId::P12 | WeaponId::S38 => 0.12,
            WeaponId::Lr7 | WeaponId::K30 | WeaponId::Vk12 => 0.26,
            _ => 0.17,
        };
        let Some((e, _)) = self.vms.iter().find(|v| *v.1 == Visibility::Inherited) else { return };
        let roll = seed as f32 * 2.4;
        let id = self
            .commands
            .spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(self.lib.flash.clone()), NotShadowCaster, NoFrustumCulling, Life { t: 0.0, max: 0.035 }, Transform { translation: at - Vec3::Z * 0.02, rotation: Quat::from_rotation_z(roll), scale: Vec3::splat(size) }))
            .id();
        self.commands.entity(e).add_child(id);
    }
    pub fn flash_world(&mut self, at: Vec3, dir: Vec3) {
        for r in [0.0, 1.57] {
            let rot = Quat::from_rotation_arc(Vec3::X, dir) * Quat::from_rotation_x(r);
            self.commands.spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(self.lib.flash.clone()), NotShadowCaster, Life { t: 0.0, max: 0.05 }, Transform { translation: at + dir * 0.1, rotation: rot, scale: Vec3::splat(0.42) }));
        }
        self.commands.spawn((PointLight { color: Color::srgb(1.0, 0.8, 0.5), intensity: 26_000.0, range: 7.0, ..default() }, Life { t: 0.0, max: 0.05 }, Transform::from_translation(at + dir * 0.2)));
    }
    pub fn tracer(&mut self, from: Vec3, to: Vec3) {
        let d = to - from;
        let len = d.length();
        if len < 4.0 {
            return;
        }
        let dir = d / len;
        self.commands.spawn((Mesh3d(self.m.beam.clone()), MeshMaterial3d(self.m.tracer.clone()), NotShadowCaster, Beam { dir, left: len - 1.5 }, Transform { translation: from + dir * 1.5, rotation: Quat::from_rotation_arc(Vec3::Z, dir), scale: Vec3::new(1.0, 1.0, 2.6) }));
    }
    pub fn shell(&mut self, at: Vec3, rot: Quat) {
        let mut r = rand::rng();
        let v = rot * Vec3::new(r.random_range(1.4..2.2), r.random_range(1.2..1.9), r.random_range(-0.2..0.4));
        self.commands.spawn((Mesh3d(self.m.shell.clone()), MeshMaterial3d(self.m.brass.clone()), NotShadowCaster, Life { t: 0.0, max: 1.6 }, Move { v, g: 9.0, spin: Vec3::new(14.0, 3.0, 9.0), floor: at.y - 1.55 }, Transform { translation: at, rotation: rot * Quat::from_rotation_x(1.57), scale: Vec3::ONE }));
    }
    pub fn puff(&mut self, at: Vec3, v: Vec3, size: f32, grow: f32, life: f32, c: Color) {
        let t = self.lib.smoke.clone();
        self.cloud(t, at, v, size, grow, life, c);
    }
    pub fn soot(&mut self, at: Vec3, v: Vec3, size: f32, grow: f32, life: f32, c: Color) {
        let t = self.lib.usok.clone();
        self.cloud(t, at, v, size, grow, life, c);
    }
    fn cloud(&mut self, tex: Handle<Image>, at: Vec3, v: Vec3, size: f32, grow: f32, life: f32, c: Color) {
        let mat = self.mats.add(StandardMaterial { base_color: c, base_color_texture: Some(tex), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() });
        let roll = rand::rng().random_range(0.0..6.28);
        self.commands.spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(mat), NotShadowCaster, Life { t: 0.0, max: life }, Puff { grow, alpha: c.alpha(), roll }, Move { v, g: 0.0, spin: Vec3::ZERO, floor: -99.0 }, Transform::from_translation(at).with_scale(Vec3::splat(size))));
    }
    fn bits(&mut self, at: Vec3, n: Vec3, count: usize, spark: bool, speed: f32) {
        let mut r = rand::rng();
        let mat = if spark { self.m.spark.clone() } else { self.m.chip.clone() };
        for _ in 0..count {
            let v = (n * 0.9 + Vec3::new(r.random_range(-1.0..1.0), r.random_range(-0.5..1.0), r.random_range(-1.0..1.0)) * 0.8) * speed * r.random_range(0.4..1.0);
            let s = if spark { Vec3::new(0.007, 0.007, 0.05) } else { Vec3::splat(r.random_range(0.004..0.011)) };
            self.commands.spawn((Mesh3d(self.m.bit.clone()), MeshMaterial3d(mat.clone()), NotShadowCaster, Life { t: 0.0, max: if spark { 0.25 } else { 0.7 } }, Move { v, g: 9.0, spin: if spark { Vec3::ZERO } else { Vec3::splat(9.0) }, floor: 0.01 }, Transform { translation: at + n * 0.02, rotation: Quat::from_rotation_arc(Vec3::Z, v.normalize_or(Vec3::Z)), scale: s }));
        }
    }
    pub fn impact(&mut self, at: Vec3, n: Vec3, s: Surface) {
        let c = match s {
            Surface::Concrete => Color::srgba(0.55, 0.52, 0.47, 0.5),
            Surface::Wood => Color::srgba(0.6, 0.48, 0.34, 0.45),
            Surface::Dirt => Color::srgba(0.6, 0.5, 0.36, 0.55),
            Surface::Metal => Color::srgba(0.6, 0.6, 0.6, 0.2),
            Surface::Water => Color::srgba(0.85, 0.92, 0.95, 0.7),
        };
        if s == Surface::Water {
            self.puff(at + Vec3::Y * 0.25, Vec3::Y * 1.6, 0.25, 1.3, 0.5, c);
            return;
        }
        self.puff(at + n * 0.05, n * 0.7, 0.12, 1.1, 0.55, c);
        self.bits(at, n, 5, s == Surface::Metal, if s == Surface::Metal { 5.0 } else { 2.6 });
        let roll = rand::rng().random_range(0.0..6.28);
        let e = self
            .commands
            .spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(self.lib.hole.clone()), NotShadowCaster, Life { t: 0.0, max: 14.0 }, Transform { translation: at + n * 0.004, rotation: Self::facing(n) * Quat::from_rotation_z(roll), scale: Vec3::splat(0.085) }))
            .id();
        self.holes.0.push_back(e);
        if self.holes.0.len() > 90
            && let Some(e) = self.holes.0.pop_front()
        {
            self.commands.entity(e).try_despawn();
        }
    }
    pub fn blood(&mut self, at: Vec3, dir: Vec3) {
        self.puff(at, dir * 0.8, 0.1, 1.0, 0.3, Color::srgba(0.42, 0.05, 0.04, 0.75));
    }
    /// Usok na pantakip: makakapal na ulap na dahan-dahang lumalaki at nawawala.
    pub fn smoke_cloud(&mut self, at: Vec3) {
        let mut r = rand::rng();
        for k in 0..46 {
            let a = k as f32 * 2.399;
            let d = (k as f32 / 46.0).sqrt() * SMOKE_RADIUS * 0.85;
            let p = at + Vec3::new(a.cos() * d, r.random_range(0.4..2.6) * (1.0 - d / SMOKE_RADIUS * 0.45), a.sin() * d);
            let g = r.random_range(0.52..0.68);
            let mat = self.mats.add(StandardMaterial { base_color: Color::srgba(g, g, g * 1.02, 0.0), base_color_texture: Some(self.lib.smoke.clone()), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() });
            self.commands.spawn((
                Mesh3d(self.m.quad.clone()), MeshMaterial3d(mat), NotShadowCaster, Life { t: 0.0, max: SMOKE_TIME + r.random_range(-2.0..1.0) }, Cloud { roll: r.random_range(0.0..6.28), from: at + Vec3::Y * 0.3, to: p, size: r.random_range(2.4..3.8), spin: r.random_range(-0.06..0.06) },
                Transform::from_translation(at).with_scale(Vec3::splat(0.2)),
            ));
        }
    }
    /// Dila ng apoy: laging nakatayo.
    pub fn flame(&mut self, at: Vec3, v: Vec3, size: f32, life: f32) {
        let mut r = rand::rng();
        let h = r.random_range(0.75..1.25);
        let mat = self.mats.add(StandardMaterial { base_color: Color::LinearRgba(LinearRgba::new(2.7 * h, 1.75 * h, 0.95 * h, 0.95)), base_color_texture: Some(self.lib.flame.clone()), alpha_mode: AlphaMode::Add, unlit: true, fog_enabled: false, cull_mode: None, ..default() });
        let wide = if r.random_bool(0.5) { 1.0 } else { -1.0 };
        self.commands.spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(mat), NotShadowCaster, Life { t: 0.0, max: life }, Tongue { size: size * r.random_range(0.8..1.25), wide, v }, Transform::from_translation(at).with_scale(Vec3::splat(0.01))));
    }
    /// Basag na bote at kumalat na apoy.
    pub fn burst(&mut self, at: Vec3) {
        self.bits(at + Vec3::Y * 0.1, Vec3::Y, 16, false, 5.0);
        for k in 0..12 {
            let a = k as f32 * 2.399;
            let d = (k as f32 / 12.0).sqrt() * FIRE_RADIUS * 0.8;
            self.flame(at + Vec3::new(a.cos() * d, 0.0, a.sin() * d), Vec3::new(a.cos(), 0.8, a.sin()) * 0.8, 2.0, 0.7);
        }
        // sunog na marka
        self.commands.spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(self.lib.blob.clone()), NotShadowCaster, Life { t: 0.0, max: 40.0 }, Transform { translation: at + Vec3::Y * 0.03, rotation: Self::facing(Vec3::Y), scale: Vec3::splat(FIRE_RADIUS * 2.1) }));
    }
    pub fn boom(&mut self, at: Vec3) {
        let mut r = rand::rng();
        self.commands.spawn((Glow(2_600_000.0), PointLight { color: Color::srgb(1.0, 0.7, 0.4), intensity: 2_600_000.0, range: 22.0, ..default() }, Life { t: 0.0, max: 0.22 }, Transform::from_translation(at + Vec3::Y * 0.6)));
        for k in 0..6 {
            let v = Vec3::new(r.random_range(-2.0..2.0), r.random_range(0.4..2.6), r.random_range(-2.0..2.0));
            self.puff(at + Vec3::Y * 0.4 + v * 0.12, v * 1.4, 0.8, 4.0, 0.22, Color::LinearRgba(LinearRgba::new(12.0, 5.0 + 0.5 * k as f32, 1.3, 0.9)));
        }
        for _ in 0..12 {
            let v = Vec3::new(r.random_range(-1.6..1.6), r.random_range(0.3..1.9), r.random_range(-1.6..1.6));
            let g = r.random_range(0.2..0.42);
            self.puff(at + Vec3::Y * 0.3 + v * 0.3, v, 1.0, 1.5, r.random_range(1.1..2.3), Color::srgba(g, g * 0.95, g * 0.88, 0.62));
        }
        self.bits(at + Vec3::Y * 0.1, Vec3::Y, 26, true, 11.0);
        self.bits(at + Vec3::Y * 0.1, Vec3::Y, 14, false, 7.0);
    }
}

pub fn update(
    mut commands: Commands, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>, mut mats: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(Entity, &mut Life, &mut Transform, Option<&mut Move>, Option<&mut Puff>, Option<&MeshMaterial3d<StandardMaterial>>, Option<&Glow>, Option<&mut PointLight>, Option<&Cloud>, Option<&Tongue>), Without<Beam>>,
    mut beams: Query<(Entity, &mut Beam, &mut Transform), Without<Life>>,
) {
    let dt = time.delta_secs();
    let face = cam.single().map_or(Quat::IDENTITY, |c| c.rotation());
    for (e, mut l, mut t, mv, puff, mat, glow, light, cloud, tongue) in &mut q {
        l.t += dt;
        if l.t > l.max {
            commands.entity(e).try_despawn();
            continue;
        }
        let k = l.t / l.max;
        if let Some(f) = tongue {
            // tumataas, kumikitid, saka nawawala; nakaharap sa camera pero laging patayo
            t.translation += f.v * dt;
            let up = (k * 5.0).min(1.0) * (1.0 - 0.35 * k);
            t.scale = Vec3::new(f.size * 0.62 * f.wide * (1.0 - 0.45 * k), f.size * up * (0.75 + 0.55 * k), 1.0);
            let fwd = (face * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
            t.rotation = Quat::from_rotation_y(fwd.x.atan2(fwd.z)) * Quat::from_rotation_z((l.t * 9.0 + f.size * 40.0).sin() * 0.10);
            if let Some(mut m) = mat.and_then(|m| mats.get_mut(m)) {
                m.base_color.set_alpha(0.95 * (1.0 - k * k));
            }
            continue;
        }
        if let Some(mut m) = mv {
            m.v.y -= m.g * dt;
            t.translation += m.v * dt;
            if t.translation.y < m.floor {
                t.translation.y = m.floor;
                m.v = Vec3::new(m.v.x * 0.4, -m.v.y * 0.3, m.v.z * 0.4);
                m.spin *= 0.4;
            }
            t.rotate_local(Quat::from_scaled_axis(m.spin * dt));
            if m.g == 0.0 {
                m.v *= (-2.0 * dt).exp();
            }
        }
        if let Some(c) = cloud {
            let g = 1.0 - (-l.t * 1.1).exp();
            t.translation = c.from.lerp(c.to, g) + Vec3::Y * l.t * 0.03;
            t.scale = Vec3::splat(c.size * (0.15 + 0.85 * g) * (1.0 + l.t * 0.012));
            t.rotation = face * Quat::from_rotation_z(c.roll + c.spin * l.t);
            if let Some(mut m) = mat.and_then(|m| mats.get_mut(m)) {
                m.base_color.set_alpha(0.92 * (l.t * 0.9).min(1.0) * ((l.max - l.t) / 5.0).clamp(0.0, 1.0));
            }
            continue;
        }
        if let Some(p) = puff {
            t.scale += Vec3::splat(p.grow * dt * (1.0 - k * 0.7));
            t.rotation = face * Quat::from_rotation_z(p.roll);
            if let Some(mut m) = mat.and_then(|m| mats.get_mut(m)) {
                m.base_color.set_alpha(p.alpha * (1.0 - k) * (1.0 - k * 0.3));
            }
        }
        if let (Some(g), Some(mut p)) = (glow, light) {
            p.intensity = g.0 * (1.0 - k) * (1.0 - k);
        }
    }
    for (e, mut b, mut t) in &mut beams {
        let s = (260.0 * dt).min(b.left);
        t.translation += b.dir * s;
        b.left -= s;
        if b.left <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

/// Nasusunog na lupa pagkatapos ng molotov: dila ng apoy, usok, ilaw at tunog.
pub fn start_fire(commands: &mut Commands, snd: &Sounds, vol: f32, at: Vec3) {
    commands.spawn((Blaze { t: 0.0, puff: 0.0 }, PointLight { color: Color::srgb(1.0, 0.55, 0.20), intensity: 0.0, range: 11.0, ..default() }, AudioPlayer::new(snd.get("apoy")), PlaybackSettings::LOOP.with_volume(Volume::Linear(vol)).with_spatial(true), Transform::from_translation(at + Vec3::Y * 0.7)));
}
pub fn fires(mut q: Query<(Entity, &mut Blaze, &Transform, &mut PointLight, Option<&mut SpatialAudioSink>)>, mut fx: Fx, time: Res<Time>, set: Res<Settings>, isla: Res<crate::isla::Isla>, session: Option<Res<Session>>, cam: Query<&GlobalTransform, With<MainCam>>, photo: Option<Res<crate::demo::Photo>>) {
    let dt = time.delta_secs().min(0.1);
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let mut r = rand::rng();
    for (e, mut b, t, mut l, sink) in &mut q {
        b.t += dt;
        if b.t > FIRE_TIME || session.is_none() && photo.is_none() {
            fx.commands.entity(e).try_despawn();
            continue;
        }
        let k = (b.t * 5.0).min(1.0) * ((FIRE_TIME - b.t) / 1.6).clamp(0.0, 1.0);
        let n = b.t * 13.0;
        l.intensity = 190_000.0 * k * (0.82 + 0.12 * n.sin() + 0.08 * (n * 2.3).cos());
        let far = t.translation.distance(eye);
        if let Some(mut s) = sink {
            s.set_volume(Volume::Linear(set.volume * 0.9 * k / (1.0 + (far / 8.0).powf(1.7))));
        }
        if far > 170.0 {
            continue;
        }
        b.puff -= dt;
        let step = if set.quality == crate::settings::Quality::Low || far > 60.0 { 0.030 } else { 0.015 };
        while b.puff <= 0.0 {
            b.puff += step;
            let (a, d) = (r.random_range(0.0..std::f32::consts::TAU), r.random::<f32>().sqrt() * FIRE_RADIUS * 0.92);
            let p = t.translation + Vec3::new(a.cos() * d, 0.0, a.sin() * d);
            let y = isla.0.floor(p, 0.02, p.y + 0.2);
            if (y - p.y).abs() > 1.6 || y < 0.0 {
                continue;
            }
            let mid = 1.0 - d / FIRE_RADIUS;
            let size = (0.80 + 1.35 * mid) * (0.35 + 0.65 * k);
            fx.flame(p.with_y(y + size * 0.36), Vec3::new(0.10, 0.55 + 0.5 * mid, 0.05), size, r.random_range(0.40..0.75));
            if r.random_bool(0.10) {
                fx.soot(p.with_y(y + 1.3), Vec3::new(0.35, 1.7, 0.15), 0.55, 1.2, 1.7, Color::srgba(0.07, 0.065, 0.06, 0.34 * k));
            }
        }
    }
}
/// Maliit na apoy sa basahan ng molotov, nasa kamay man o lumilipad.
pub fn wicks(mut commands: Commands, new: Query<Entity, Added<WickAt>>, m: Res<FxMeshes>, lib: Res<Library>, mut q: Query<(&Wick, &mut Transform)>, time: Res<Time>) {
    for e in &new {
        for k in 0..2 {
            commands.spawn((Wick(k as f32), Mesh3d(m.quad.clone()), MeshMaterial3d(lib.wick.clone()), NotShadowCaster, NoFrustumCulling, Transform::from_xyz(0.0, 0.19, 0.0), ChildOf(e)));
        }
    }
    let t = time.elapsed_secs();
    for (w, mut tf) in &mut q {
        let f = 1.0 + 0.18 * (t * 23.0 + w.0 * 2.0).sin() + 0.12 * (t * 41.0 + w.0).cos();
        tf.scale = Vec3::new(0.075 * (2.0 - f), 0.125 * f, 1.0);
        tf.translation.y = 0.145 + 0.045 * f;
        tf.rotation = Quat::from_rotation_y(w.0 * std::f32::consts::FRAC_PI_2 + 0.5);
    }
}

/// Mga granada na lumilipad.
pub fn frags(mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, kits: Res<Kits>, mut live: Local<HashMap<u16, Entity>>, mut q: Query<&mut Transform>, time: Res<Time>) {
    let empty = HashMap::new();
    let now = session.as_ref().map_or(&empty, |s| &s.frags);
    live.retain(|id, e| {
        let keep = now.contains_key(id);
        if !keep {
            commands.entity(*e).try_despawn();
        }
        keep
    });
    for (id, (what, b)) in now {
        let Some((_, p)) = b.back() else { continue };
        match live.get(id) {
            Some(e) => {
                if let Ok(mut t) = q.get_mut(*e) {
                    let k = 1.0 - (-22.0 * time.delta_secs()).exp();
                    let d = *p - t.translation;
                    t.translation += d * k;
                    t.rotate_local_x(d.length() * 6.0);
                }
            }
            None => {
                let e = commands.spawn((Transform::from_translation(*p), Visibility::Inherited)).id();
                spawn_parts(&mut commands, &lib, &kits, &format!("{}_lo", what.stats().file), e, 0);
                if *what == WeaponId::Molotov {
                    commands.entity(e).insert(WickAt);
                }
                live.insert(*id, e);
            }
        }
    }
}

#[derive(Resource)]
pub struct Sounds(HashMap<String, Handle<AudioSource>>);
const NAMES: [&str; 77] = [
    "ar4", "rk7", "sm9", "lr7", "p12", "au5", "mg5", "dm14", "k30", "vk12", "s38", "mag_out", "mag_in", "bolt", "draw", "dry", "swing", "throw", "step_c0", "step_c1", "step_c2", "step_c3", "step_m0", "step_m1", "step_m2", "step_m3", "step_d0", "step_d1",
    "step_d2", "step_d3", "step_w0", "step_w1", "step_w2", "step_w3", "land", "hit", "headshot", "kill", "hurt", "impact0", "impact1", "impact2", "impact_m", "bounce", "boom", "ui", "start", "win", "lose", "ambient", "wind", "hum", "chute", "heal", "pick",
    "splash", "hiss", "zone", "alarm", "bounce", "preno", "makina_jeep", "makina_trike", "busina_jeep", "bomba1", "bomba2", "arangkada", "busina_trike", "ulan", "ulan_loob", "kulog0", "kulog1", "apoy", "basag", "balisong", "makina_motor", "busina_motor",
];
impl Sounds {
    pub fn get(&self, n: &str) -> Handle<AudioSource> {
        self.0[n].clone()
    }
}
#[derive(Component)]
pub struct Ambient;

pub fn load_sounds(mut commands: Commands, server: Res<AssetServer>) {
    let map: HashMap<_, _> = NAMES.iter().map(|n| (n.to_string(), server.load(format!("sounds/{n}.wav")))).collect();
    commands.spawn((Ambient, AudioPlayer::new(map["ambient"].clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.35))));
    for n in ["wind", "hum", "ulan", "ulan_loob"] {
        commands.spawn((crate::view::Loop(n), AudioPlayer::new(map[n].clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
    }
    commands.insert_resource(Sounds(map));
}
pub fn volume(s: Res<Settings>, mut g: ResMut<GlobalVolume>, mut amb: Query<&mut AudioSink, With<Ambient>>) {
    if s.is_changed() {
        g.volume = Volume::Linear(s.volume);
        for mut a in &mut amb {
            a.set_volume(Volume::Linear(0.35 * s.volume));
        }
    }
}

#[derive(SystemParam)]
pub struct Sfx<'w, 's> {
    commands: Commands<'w, 's>,
    sounds: Res<'w, Sounds>,
    cam: Query<'w, 's, &'static GlobalTransform, With<MainCam>>,
}
impl Sfx<'_, '_> {
    /// Putok: malayo ang abot, at nahuhuli ang tunog sa malayo.
    pub fn shot(&mut self, w: WeaponId, at: Vec3) {
        let (vol, reach) = match w.class() {
            2 => (0.9, 26.0),
            _ if w.stats().bolt || w == WeaponId::Dm14 => (1.15, 55.0),
            _ if w == WeaponId::Sm9 => (0.85, 26.0),
            _ => (1.0, 40.0),
        };
        self.far(w.stats().file, vol, at, reach);
    }
    /// Tunog na mas mabagal humina kaysa sa karaniwan.
    pub fn far(&mut self, name: &str, vol: f32, at: Vec3, reach: f32) {
        let ear = self.cam.single().map_or(Vec3::ZERO, |c| c.translation());
        let d = at.distance(ear);
        let v = vol / (1.0 + (d / reach).powf(1.6));
        if v < 0.012 {
            return;
        }
        let Some(h) = self.sounds.0.get(name).cloned() else { return };
        // mas mababa ang tono sa malayo
        let speed = rand::rng().random_range(0.97..1.03) * (1.0 - (d / 900.0).min(0.25));
        let near = ear + (at - ear).normalize_or(Vec3::Z);
        self.commands.spawn((AudioPlayer::new(h), PlaybackSettings::DESPAWN.with_speed(speed).with_volume(Volume::Linear(v)).with_spatial(true).with_spatial_scale(SpatialScale::new(1.0)), Transform::from_translation(near)));
    }
    pub fn play(&mut self, name: &str, vol: f32, at: Option<Vec3>) {
        let Some(h) = self.sounds.0.get(name).cloned() else { return };
        let speed = rand::rng().random_range(0.96..1.04);
        let base = PlaybackSettings::DESPAWN.with_speed(speed);
        match at {
            None => {
                self.commands.spawn((AudioPlayer::new(h), base.with_volume(Volume::Linear(vol))));
            }
            Some(p) => {
                // sariling paghina ayon sa layo; ang engine ay para lang sa kaliwa/kanan
                let ear = self.cam.single().map_or(Vec3::ZERO, |c| c.translation());
                let d = p.distance(ear);
                let v = vol / (1.0 + (d / 9.0).powf(1.5));
                if v < 0.012 {
                    return;
                }
                let near = ear + (p - ear).normalize_or(Vec3::Z);
                self.commands.spawn((AudioPlayer::new(h), base.with_volume(Volume::Linear(v)).with_spatial(true).with_spatial_scale(SpatialScale::new(1.0)), Transform::from_translation(near)));
            }
        }
    }
    pub fn step(&mut self, at: Option<Vec3>, vol: f32, s: Surface) {
        let k = rand::rng().random_range(0..4);
        let c = match s {
            Surface::Metal => "m",
            Surface::Wood => "w",
            Surface::Dirt | Surface::Water => "d",
            Surface::Concrete => "c",
        };
        self.play(&format!("step_{c}{k}"), vol, at);
    }
    pub fn impact(&mut self, at: Vec3, s: Surface) {
        let k = rand::rng().random_range(0..3);
        if s == Surface::Water {
            self.play("splash", 0.3, Some(at));
        } else if s == Surface::Metal { self.play("impact_m", 0.4, Some(at)) } else { self.play(&format!("impact{k}"), 0.5, Some(at)) }
    }
}
