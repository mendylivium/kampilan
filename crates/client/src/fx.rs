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
use crate::ganda::{Buga, Butil, ButilMat, Uri};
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
    /// Apoy ng baril: mga buga na nakaharap, at mga dila na nagsisimula sa dulo ng baril (+X).
    buga: [Handle<Mesh>; 8],
    dila: [Handle<Mesh>; 8],
    putok: Handle<StandardMaterial>,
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

pub fn setup(mut commands: Commands, mut m: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, server: Res<AssetServer>) {
    // isang piraso ng atlas (tools/blender/putok.py)
    let cell = |k: usize, x0: f32, x1: f32| {
        let (i, j) = ((k % 4) as f32 / 4.0, (k / 4) as f32 / 4.0);
        let e = 0.25 / 128.0;
        Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[x0, -0.5, 0.0], [x1, -0.5, 0.0], [x1, 0.5, 0.0], [x0, 0.5, 0.0]])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[i + e, j + 0.25 - e], [i + 0.25 - e, j + 0.25 - e], [i + 0.25 - e, j + e], [i + e, j + e]])
            .with_inserted_indices(bevy::mesh::Indices::U32(vec![0, 1, 2, 0, 2, 3]))
    };
    let glow = |r: f32, g: f32, b: f32| StandardMaterial { base_color: Color::LinearRgba(LinearRgba::rgb(r, g, b)), unlit: true, fog_enabled: false, ..default() };
    commands.insert_resource(FxMeshes {
        buga: std::array::from_fn(|k| m.add(cell(k, -0.5, 0.5))),
        dila: std::array::from_fn(|k| m.add(cell(k + 8, 0.0, 1.0))),
        putok: mats.add(StandardMaterial { base_color_texture: Some(server.load("textures/putok.png")), alpha_mode: AlphaMode::Add, cull_mode: None, ..glow(9.0, 7.6, 6.0) }),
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
    set: Res<'w, Settings>,
    butil: Option<Res<'w, Butil>>,
    bmats: ResMut<'w, Assets<ButilMat>>,
    time: Res<'w, Time>,
    /// Gaano na katanda ang susunod na buga (0 sa laro).
    age: Local<'s, f32>,
}
impl Fx<'_, '_> {
    /// GPU particles, kung bukas sa Settings. False = gamitin ang dating paraan.
    fn gpu(&mut self, list: &[Buga]) -> bool {
        let Some(b) = self.butil.as_ref().filter(|_| self.set.fx.gpu) else { return false };
        let now = self.time.elapsed_secs_wrapped() - *self.age;
        for x in list {
            self.commands.spawn((b.make(&mut self.bmats, &self.lib, *x, now), Life { t: *self.age, max: x.life + 0.1 }));
        }
        true
    }
    fn facing(n: Vec3) -> Quat {
        Quat::from_rotation_arc(Vec3::Z, n)
    }
    /// Apoy sa dulo ng baril: iba-iba bawat putok at bawat uri ng baril. `under` = viewmodel na sinusundan nito, kung sariling mata.
    fn apoy(&mut self, w: WeaponId, at: Vec3, dir: Vec3, under: Option<Entity>) {
        let mut r = rand::rng();
        // laki ng buga; haba at lapad ng dila; ilang butas sa gilid (muzzle brake); ilang kislap
        let (core, long, wide, vents, sparks) = match w {
            WeaponId::Sm9 => (0.15, 0.13, 0.09, 0, 0),
            WeaponId::P12 => (0.17, 0.15, 0.10, 0, 0),
            WeaponId::S38 => (0.24, 0.20, 0.15, 0, 2),
            WeaponId::Rk7 => (0.27, 0.36, 0.20, 1, 3),
            WeaponId::Mg5 | WeaponId::Kal50 => (0.32, 0.42, 0.24, 2, 3),
            WeaponId::Lr7 | WeaponId::K30 | WeaponId::Dm14 => (0.30, 0.46, 0.22, 2, 3),
            WeaponId::Vk12 => (0.38, 0.52, 0.34, 0, 7),
            WeaponId::Rpg => (0.55, 0.55, 0.42, 0, 5),
            WeaponId::Mortar => (0.60, 0.80, 0.46, 0, 6),
            WeaponId::Kanyon => (1.5, 2.2, 1.2, 2, 8),
            _ => (0.22, 0.26, 0.15, 0, 1),
        };
        // sariling mata: malapit sa camera, kaya mas maliit
        let k = if under.is_some() { 0.62 } else { 1.25 } * r.random_range(0.72..1.28);
        // paminsan-minsan ay halos walang apoy, gaya ng tunay na flash hider
        let k = if vents == 0 && r.random_bool(0.14) { k * 0.45 } else { k };
        let turn = Quat::from_rotation_arc(Vec3::X, dir);
        let life = r.random_range(0.030..0.050);
        let mut parts: Vec<(Handle<Mesh>, Transform)> = vec![];
        // mga dila sa harap: dalawang magkakrus na tela
        let roll = r.random_range(0.0..std::f32::consts::PI);
        let (l, h) = (long * k * r.random_range(0.75..1.25), wide * k * 2.0 * r.random_range(0.85..1.2));
        for q in 0..2 {
            let m = self.m.dila[r.random_range(0..8)].clone();
            let flip = if r.random_bool(0.5) { -1.0 } else { 1.0 };
            parts.push((m, Transform { translation: at - dir * 0.012, rotation: turn * Quat::from_rotation_x(roll + q as f32 * std::f32::consts::FRAC_PI_2), scale: Vec3::new(l, h * flip, 1.0) }));
        }
        // buga na nakaharap sa bumaril at sa kalaban
        for q in 0..2 {
            let m = self.m.buga[r.random_range(0..8)].clone();
            let s = core * k * if q == 0 { 1.35 } else { 0.85 } * r.random_range(0.85..1.15);
            let spin = Quat::from_rotation_arc(Vec3::Z, dir) * Quat::from_rotation_z(r.random_range(0.0..std::f32::consts::TAU));
            parts.push((m, Transform { translation: at + dir * (0.01 + q as f32 * long * k * 0.22), rotation: spin, scale: Vec3::new(s * if r.random_bool(0.5) { -1.0 } else { 1.0 }, s, 1.0) }));
        }
        // tagiliran ng muzzle brake
        for q in 0..vents {
            let side = std::f32::consts::PI * q as f32 + if vents == 1 { 0.9 } else { 0.0 } + r.random_range(-0.22..0.22);
            let out = turn * Quat::from_rotation_x(side) * Quat::from_rotation_y(-(1.05 + r.random_range(-0.18..0.18)));
            let s = long * k * r.random_range(0.55..0.95);
            for z in [0.0, std::f32::consts::FRAC_PI_2] {
                parts.push((self.m.dila[r.random_range(0..8)].clone(), Transform { translation: at - dir * 0.03, rotation: out * Quat::from_rotation_x(z), scale: Vec3::new(s, s * 0.7, 1.0) }));
            }
        }
        for (m, t) in parts {
            let mut e = self.commands.spawn((Mesh3d(m), MeshMaterial3d(self.m.putok.clone()), NotShadowCaster, NoFrustumCulling, Life { t: 0.0, max: life * r.random_range(0.7..1.15) }, t));
            if let Some(p) = under { e.insert(ChildOf(p)); }
        }
        if under.is_none() {
            let glow = 26_000.0 * r.random_range(0.6..1.4) * (core * 4.0).min(3.0);
            self.commands.spawn((PointLight { color: Color::srgb(1.0, r.random_range(0.70..0.82), 0.46), intensity: glow, range: 8.0, ..default() }, Life { t: 0.0, max: life }, Transform::from_translation(at + dir * 0.2)));
            // mga kislap at manipis na usok
            if sparks > 0 {
                let n = r.random_range(0..=sparks);
                self.bits(at + dir * 0.05, dir, n, true, r.random_range(5.0..10.0));
            }
            if self.set.quality != crate::settings::Quality::Low {
                self.soot(at + dir * 0.12, dir * r.random_range(1.0..2.2) + Vec3::Y * 0.25, 0.10 + core * 0.3, 1.1, r.random_range(0.35..0.6), Color::srgba(0.62, 0.61, 0.59, r.random_range(0.05..0.13)));
            }
        }
    }
    pub fn flash_view(&mut self, w: WeaponId, at: Vec3) {
        let Some((e, _)) = self.vms.iter().find(|v| *v.1 == Visibility::Inherited) else { return };
        self.apoy(w, at - Vec3::Z * 0.01, Vec3::NEG_Z, Some(e));
    }
    pub fn flash_world(&mut self, w: WeaponId, at: Vec3, dir: Vec3) {
        self.apoy(w, at, dir, None);
    }
    /// Guhit ng isang bala; ang lipad.rs ang nagpapagalaw.
    pub fn beam(&mut self, t: Transform) -> Entity {
        self.commands.spawn((Mesh3d(self.m.beam.clone()), MeshMaterial3d(self.m.tracer.clone()), NotShadowCaster, crate::lipad::Flying, t)).id()
    }
    /// Putok ng kanyon ng tanke: malaking apoy sa dulo at usok sa magkabilang gilid.
    pub fn cannon(&mut self, at: Vec3, dir: Vec3, ground: f32) {
        self.commands.spawn(Sabog { at: at + dir * 0.6, z: 0.80, t: 0.0, heat: 0.25, tunog: false, heard: false });
        self.commands.spawn((Glow(6_500_000.0), PointLight { color: Color::srgb(1.0, 0.80, 0.52), intensity: 6_500_000.0, range: 55.0, ..default() }, Life { t: 0.0, max: 0.13 }, Transform::from_translation(at + dir)));
        let b = Buga { uri: Uri::Apoy, count: 32, at, dir, speed: 24.0, spread: 0.16, size: 0.95, life: 0.20, gravity: 0.0, color: Vec4::new(22.0, 10.5, 3.2, 1.0), floor: -99.0, wide: 0.15 };
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let smoke = Buga { uri: Uri::Usok, count: 80, speed: 12.0, spread: 0.42, size: 1.05, life: 3.2, gravity: -0.15, color: Vec4::new(0.60, 0.57, 0.52, 0.40), ..b };
        let dust = Buga { uri: Uri::Singsing, count: 80, at: at.with_y(ground + 0.25), dir: Vec3::Y, speed: 13.0, spread: 0.0, size: 0.70, life: 2.6, gravity: -0.1, color: Vec4::new(0.50, 0.43, 0.33, 0.34), floor: ground, wide: 0.5 };
        if self.gpu(&[
            b,
            // dalawang dila sa gilid mula sa muzzle brake
            Buga { count: 12, dir: (side - dir * 0.25).normalize(), speed: 13.0, size: 0.55, life: 0.15, ..b },
            Buga { count: 12, dir: (-side - dir * 0.25).normalize(), speed: 13.0, size: 0.55, life: 0.15, ..b },
            smoke,
            Buga { count: 32, dir: side, speed: 8.0, spread: 0.3, size: 0.75, life: 2.2, ..smoke },
            Buga { count: 32, dir: -side, speed: 8.0, spread: 0.3, size: 0.75, life: 2.2, ..smoke },
            Buga { uri: Uri::Kislap, count: 80, speed: 34.0, spread: 0.25, size: 0.008, life: 0.5, gravity: 9.8, color: Vec4::new(26.0, 12.0, 3.2, 1.0), ..b },
            dust,
            Buga { speed: 24.0, size: 0.5, life: 1.2, color: dust.color.with_w(0.20), ..dust },
        ]) {
            return;
        }
        for k in 0..6 {
            self.puff(at + dir * 0.6 * k as f32, dir * (15.0 - 2.0 * k as f32), 0.55 + 0.2 * k as f32, 3.4, 0.11, Color::LinearRgba(LinearRgba::new(14.0, 6.5, 2.0, 0.95)));
        }
        for k in 0..8 {
            let s = if k % 2 == 0 { side } else { -side };
            self.puff(at - dir * 0.2, s * (5.0 + k as f32 * 0.7) + dir * 2.0, 0.40, 2.6, 0.9 + 0.1 * k as f32, Color::srgba(0.70, 0.68, 0.64, 0.42));
        }
        for k in 0..12 {
            let a = k as f32 * 0.5236;
            self.puff(dust.at, Vec3::new(a.cos() * 7.0, 0.5, a.sin() * 7.0), 0.6, 2.2, 1.4, Color::srgba(0.60, 0.52, 0.40, 0.30));
        }
    }
    /// Buga sa likod ng rocket launcher.
    pub fn backblast(&mut self, at: Vec3, back: Vec3) {
        let mut r = rand::rng();
        self.commands.spawn((Glow(700_000.0), PointLight { color: Color::srgb(1.0, 0.75, 0.45), intensity: 700_000.0, range: 12.0, ..default() }, Life { t: 0.0, max: 0.12 }, Transform::from_translation(at)));
        let b = Buga { uri: Uri::Apoy, count: 12, at, dir: back, speed: 11.0, spread: 0.16, size: 0.32, life: 0.16, gravity: 0.0, color: Vec4::new(16.0, 7.5, 2.4, 1.0), floor: -99.0, wide: 0.1 };
        if self.gpu(&[b, Buga { uri: Uri::Usok, count: 80, speed: 13.0, spread: 0.30, size: 0.50, life: 2.3, gravity: -0.2, color: Vec4::new(0.62, 0.60, 0.57, 0.40), ..b }, Buga { uri: Uri::Kislap, count: 32, speed: 14.0, spread: 0.35, size: 0.005, life: 0.4, gravity: 6.0, color: Vec4::new(20.0, 10.0, 3.0, 1.0), ..b }]) {
            return;
        }
        for k in 0..5 {
            self.puff(at + back * 0.35 * k as f32, back * (9.0 - k as f32), 0.35 + 0.12 * k as f32, 3.0, 0.10, Color::LinearRgba(LinearRgba::new(13.0, 6.0, 1.8, 0.9)));
        }
        for k in 0..12 {
            let v = back * r.random_range(1.5..8.5) + Vec3::new(r.random_range(-0.9..0.9), r.random_range(-0.2..0.9), r.random_range(-0.9..0.9));
            let g = r.random_range(0.55..0.72);
            self.puff(at + back * 0.16 * k as f32, v, 0.45, 2.1, r.random_range(0.9..1.7), Color::srgba(g, g * 0.97, g * 0.93, 0.46));
        }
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
        let l = c.to_linear();
        let tint = Vec4::new(l.red, l.green, l.blue, 1.0);
        let floor = if n.y > 0.6 { at.y } else { at.y - 1.3 };
        let base = Buga { uri: Uri::Tipak, count: 12, at: at + n * 0.02, dir: n, speed: 4.2, spread: 0.75, size: 0.012, life: 1.1, gravity: 9.8, color: tint, floor, wide: 0.02 };
        let metal = s == Surface::Metal;
        let puff = Buga { uri: Uri::Usok, count: 12, dir: n, speed: 1.9, spread: 0.45, size: 0.14, life: 1.1, gravity: -0.15, color: tint.with_w(if metal { 0.16 } else { 0.42 }), wide: 0.05, ..base };
        let hot = Buga { uri: Uri::Kislap, count: 32, speed: 9.0, spread: 0.8, size: 0.0045, life: 0.42, color: Vec4::new(20.0, 10.0, 3.0, 1.0), ..base };
        if !(if metal { self.gpu(&[hot, puff]) } else { self.gpu(&[base, puff]) }) {
            self.puff(at + n * 0.05, n * 0.7, 0.12, 1.1, 0.55, c);
            self.bits(at, n, 5, metal, if metal { 5.0 } else { 2.6 });
        }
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
    /// Tilamsik ng kahoy o tangkay sa pinagbalian.
    pub fn splinters(&mut self, at: Vec3, dir: Vec3, c: Vec3) {
        let b = Buga { uri: Uri::Tipak, count: 80, at, dir: (dir + Vec3::Y * 0.8).normalize(), speed: 6.5, spread: 0.8, size: 0.030, life: 1.8, gravity: 9.8, color: c.extend(1.0), floor: at.y - 0.45, wide: 0.25 };
        if !self.gpu(&[b, Buga { uri: Uri::Usok, count: 12, speed: 2.0, spread: 0.8, size: 0.35, life: 1.3, gravity: 0.1, color: Vec4::new(0.45, 0.38, 0.28, 0.34), ..b }]) {
            self.bits(at, Vec3::Y, 12, false, 5.0);
            self.puff(at, dir, 0.4, 1.6, 0.9, Color::srgba(0.55, 0.48, 0.38, 0.4));
        }
    }
    /// Mga dahong nalalagas.
    pub fn leaves(&mut self, at: Vec3, wide: f32) {
        let b = Buga { uri: Uri::Tipak, count: 80, at, dir: Vec3::Y, speed: 2.4, spread: 1.6, size: 0.055, life: 3.8, gravity: 1.3, color: Vec4::new(0.085, 0.15, 0.035, 1.0), floor: at.y - 30.0, wide };
        self.gpu(&[b, Buga { count: 32, size: 0.08, color: Vec4::new(0.20, 0.20, 0.05, 1.0), ..b }]);
    }
    /// Alikabok ng mabigat na bagsak.
    pub fn thud(&mut self, at: Vec3, wide: f32) {
        let b = Buga { uri: Uri::Singsing, count: 32, at, dir: Vec3::Y, speed: 4.0 + wide, spread: 0.0, size: 0.7, life: 2.2, gravity: -0.05, color: Vec4::new(0.47, 0.40, 0.31, 0.28), floor: at.y - 0.3, wide };
        if !self.gpu(&[b]) {
            for k in 0..6 {
                let a = k as f32 * 1.05;
                self.puff(at, Vec3::new(a.cos() * 3.0, 0.5, a.sin() * 3.0), 0.6, 2.0, 1.2, Color::srgba(0.58, 0.51, 0.40, 0.3));
            }
        }
    }
    /// Alikabok ng gumuhong kubo.
    pub fn collapse(&mut self, at: Vec3, wide: f32, burnt: bool) {
        let c = if burnt { Vec4::new(0.16, 0.15, 0.14, 0.50) } else { Vec4::new(0.50, 0.44, 0.34, 0.42) };
        let b = Buga { uri: Uri::Singsing, count: 80, at, dir: Vec3::Y, speed: 5.0 + wide, spread: 0.0, size: 1.1, life: 3.6, gravity: -0.1, color: c, floor: at.y - 0.4, wide };
        let up = Buga { uri: Uri::Usok, count: 80, speed: 3.0, spread: 1.0, size: 1.2, life: 4.2, gravity: -0.25, wide: wide * 0.8, ..b };
        if self.gpu(&[b, up]) {
            if burnt {
                self.gpu(&[Buga { uri: Uri::Kislap, count: 200, at: at + Vec3::Y, speed: 6.5, spread: 1.0, size: 0.012, life: 2.6, gravity: -0.8, color: Vec4::new(22.0, 8.5, 2.0, 1.0), wide: wide * 0.8, ..b }]);
            }
            return;
        }
        for k in 0..14 {
            let a = k as f32 * 0.449;
            self.puff(at + Vec3::Y * 0.4, Vec3::new(a.cos() * 4.0, 1.2, a.sin() * 4.0), 1.2, 2.4, 2.2, Color::srgba(c.x * 1.2, c.y * 1.2, c.z * 1.2, 0.4));
        }
    }
    /// `z`: 1 = granada, mas malaki ang rocket at mortar.
    pub fn boom(&mut self, at: Vec3, z: f32, ground: f32) {
        self.boom_old(at, z, ground, 0.0);
    }
    /// Pagsabog na `age` segundo na ang nakalipas (sa mga larawan lang hindi 0).
    pub fn boom_old(&mut self, at: Vec3, z: f32, ground: f32, age: f32) {
        let mut r = rand::rng();
        let q = z.sqrt();
        // sasakyang sumabog: langis at gasolina, kaya maitim ang usok at mas matagal ang apoy
        let oil = (z - 1.5).abs() < 0.01;
        self.commands.spawn(Sabog { at, z, t: age, heat: 1.0, tunog: true, heard: age > 0.0 });
        // puting kidlat, tapos ang liwanag ng bolang apoy
        let light = |i: f32, range: f32, c: Color| (Glow(i), PointLight { color: c, intensity: i, range, ..default() });
        self.commands.spawn((light(8_000_000.0 * z * z, 48.0 * z, Color::srgb(1.0, 0.90, 0.74)), Life { t: age, max: 0.09 * q }, Transform::from_translation(at + Vec3::Y * 0.9)));
        self.commands.spawn((light(620_000.0 * z * z, 26.0 * z, Color::srgb(1.0, 0.60, 0.26)), Life { t: age, max: 1.15 * q }, Transform::from_translation(at + Vec3::Y * 1.8 * z)));
        // sunog na lupa, kung malapit dito ang sabog
        let low = at.y - ground < 1.7;
        let roll = r.random_range(0.0..6.28);
        if low { self.commands.spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(self.lib.scorch.clone()), NotShadowCaster, Life { t: age, max: 60.0 }, Transform { translation: at.with_y(ground + 0.025), rotation: Self::facing(Vec3::Y) * Quat::from_rotation_z(roll), scale: Vec3::splat(5.2 * z) })); }
        let floor = if low { ground } else { at.y - 0.6 * z };
        let b = Buga { uri: Uri::Kislap, count: 200, at: at + Vec3::Y * 0.15, dir: Vec3::Y, speed: 21.0 * q, spread: 1.1, size: 0.010 * q, life: 1.5 * q, gravity: 9.8, color: Vec4::new(26.0, 12.0, 3.2, 1.0), floor, wide: 0.15 };
        let soot = if oil { Vec4::new(0.115, 0.108, 0.10, 1.0) } else { Vec4::new(0.27, 0.235, 0.19, 1.0) };
        let heat = if oil { 1.35 } else { 0.85 };
        let ball = Buga { uri: Uri::Bola, count: 1, at: at.with_y(floor), dir: Vec3::Y, speed: 0.0, spread: q * if oil { 1.12 } else { 0.86 }, size: 8.6 * z, life: 6.2 * q, gravity: heat, color: soot, floor, wide: 0.05 };
        let a = r.random_range(0.0..6.28f32);
        let beside = Vec3::new(a.cos(), 0.0, a.sin()) * 0.75 * z;
        let dust = Vec4::new(0.47, 0.40, 0.31, 1.0);
        *self.age = age;
        let done = self.gpu(&[
            ball,
            Buga { count: 2, at: ball.at + beside, size: 6.4 * z, spread: ball.spread * 0.85, wide: 0.0, life: 5.0 * q, ..ball },
            b,
            // lupa at bato na tumatalsik
            Buga { uri: Uri::Tipak, count: 200, speed: 15.0 * q, spread: 0.80, size: 0.030 * q, life: 3.0, color: Vec4::new(0.16, 0.125, 0.085, 1.0), wide: 0.4 * z, ..b },
            Buga { uri: Uri::Tipak, count: 32, speed: 11.0 * q, spread: 0.55, size: 0.085 * q, life: 3.2, color: Vec4::new(0.13, 0.10, 0.07, 1.0), wide: 0.4 * z, ..b },
            // mga bakas na usok ng malalaking tipak
            Buga { uri: Uri::Bakas, count: 200, speed: 15.5 * q, size: 0.42 * q, life: 2.6, gravity: 8.0, color: (soot.lerp(dust, 0.45)).with_w(0.55), ..b },
            // alikabok na itinutulak ng hangin sa lupa: mabilis at manipis, tapos mabagal at makapal
            Buga { uri: Uri::Singsing, count: 80, speed: 25.0 * q, size: 0.55 * q, life: 1.3 * q, gravity: -0.1, color: dust.with_w(if low { 0.13 } else { 0.0 }), wide: 0.4, at: at.with_y(floor + 0.25), ..b },
            Buga { uri: Uri::Singsing, count: 80, speed: 9.5 * z, size: 0.75 * z, life: 3.4 * q, gravity: -0.1, color: dust.with_w(if low { 0.26 } else { 0.0 }), wide: 0.4, at: at.with_y(floor + 0.25), ..b },
            // naiiwang usok
            Buga { uri: Uri::Usok, count: 32, speed: 3.6 * z, spread: 0.9, size: 1.15 * z, life: 6.5 * q, gravity: -0.30, color: soot.lerp(dust, 0.4).with_w(0.30), wide: 0.8 * z, ..b },
        ]);
        *self.age = 0.0;
        if done {
            return;
        }
        // Low: iisang larawan na may kulay na, at ilang butil
        let ts = ball.spread;
        for (s, off, wide) in [(8.6, Vec3::ZERO, 1.0), (6.2, beside, -1.0)] {
            let mat = self.mats.add(StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(self.lib.sabog_low.clone()), alpha_mode: AlphaMode::Blend, unlit: true, fog_enabled: false, cull_mode: None, uv_transform: larawan(0.0), ..default() });
            self.commands.spawn((Mesh3d(self.m.quad.clone()), MeshMaterial3d(mat), NotShadowCaster, NoFrustumCulling, Life { t: age, max: 5.0 * q }, Pelikula { at: at.with_y(floor) + off, size: s * z, wide, ts, dim: if oil { 0.55 } else { 1.0 } }, Transform::from_translation(at)));
        }
        for k in 0..12 {
            let a = k as f32 * 0.5236;
            self.puff(at + Vec3::Y * 0.2, Vec3::new(a.cos() * 11.0, 0.5, a.sin() * 11.0) * z, 0.7 * z, 2.2, 1.2, Color::srgba(0.58, 0.51, 0.40, 0.30));
        }
        self.bits(at + Vec3::Y * 0.1, Vec3::Y, (20.0 * z) as usize, true, 13.0 * z);
        self.bits(at + Vec3::Y * 0.1, Vec3::Y, (22.0 * z) as usize, false, 9.0 * z);
    }
}

/// Isang pagsabog na may alon pa ng hangin: ginagamit ng shockwave, yanig at tunog.
#[derive(Component)]
pub struct Sabog {
    pub at: Vec3,
    pub z: f32,
    pub t: f32,
    pub heat: f32,
    /// May tunog ba ng pagsabog (ang kanyon ay may sarili), at narinig na ba.
    tunog: bool,
    heard: bool,
}
/// Larawan ng apoy at usok para sa Low.
#[derive(Component)]
pub struct Pelikula {
    at: Vec3,
    size: f32,
    wide: f32,
    ts: f32,
    dim: f32,
}
/// Puwesto ng ika-`f` na larawan sa 8x8.
fn larawan(f: f32) -> bevy::math::Affine2 {
    let k = f.floor().clamp(0.0, 63.0) as u32;
    bevy::math::Affine2::from_scale_angle_translation(Vec2::splat(0.984 / 8.0), 0.0, (Vec2::new((k % 8) as f32, (k / 8) as f32) + 0.008) / 8.0)
}
pub fn pelikula(cam: Query<&GlobalTransform, With<MainCam>>, mut mats: ResMut<Assets<StandardMaterial>>, mut q: Query<(&Pelikula, &Life, &mut Transform, &MeshMaterial3d<StandardMaterial>)>) {
    let Ok(c) = cam.single() else { return };
    for (p, l, mut t, m) in &mut q {
        let f = ((l.t / p.ts - 0.012) / 2.7).clamp(0.0, 1.0);
        let old = (l.t / p.ts - 2.7).max(0.0);
        let to = (c.translation() - p.at).with_y(0.0).normalize_or(Vec3::Z);
        let size = p.size * (1.0 + 0.07 * old);
        t.translation = p.at + Vec3::Y * (size * 0.48 + 0.28 * old) + Vec3::new(0.16, 0.0, 0.08) * l.t;
        t.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
        t.scale = Vec3::new(size * p.wide, size, 1.0);
        if let Some(mut m) = mats.get_mut(&m.0) {
            m.uv_transform = larawan(63.0 * f.powf(0.606));
            // mas maliwanag kaysa sa puti habang bago pa
            let hot = (1.0 - l.t / (0.75 * p.ts)).max(0.0);
            let d = 1.0 + (p.dim - 1.0) * (l.t * 2.0).min(1.0) + 5.0 * hot * hot;
            m.base_color = Color::LinearRgba(LinearRgba::new(d, d * (1.0 - 0.18 * hot), d * (1.0 - 0.35 * hot), 1.0 - ((l.t / l.max - 0.35) / 0.65).clamp(0.0, 1.0)));
        }
    }
}
/// Dumarating ang tunog at yanig ayon sa layo: 340 metro bawat segundo.
pub fn alon(mut commands: Commands, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>, mut feel: ResMut<crate::view::Feel>, mut sfx: Sfx, mut q: Query<(Entity, &mut Sabog)>) {
    let ear = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    for (e, mut b) in &mut q {
        let d = b.at.distance(ear);
        if !b.heard && b.t * 340.0 >= d - 4.0 {
            b.heard = true;
            let near = (1.0 - d / (13.0 * b.z)).clamp(0.0, 1.0);
            if b.tunog {
                // malapit: matalas na putok at ulan ng lupa; malayo: mahabang ugong
                let far = ((d - 60.0) / 120.0).clamp(0.0, 1.0);
                sfx.far("boom", 1.5 * b.z.sqrt() * (1.0 - 0.7 * far), b.at, 60.0 * b.z);
                sfx.far("boom_far", 1.3 * b.z.sqrt() * (0.25 + 0.75 * far), b.at, 210.0 * b.z);
                if d < 45.0 {
                    sfx.far("tilamsik", 0.55, b.at, 14.0);
                }
                if near > 0.35 {
                    sfx.play("tinig", 0.34 * near, None);
                }
            }
            feel.shake = feel.shake.max((1.7 - d / (15.0 * b.z)).clamp(0.0, 1.45));
            // tulak ng hangin sa ulo
            let side = cam.single().map_or(0.0, |c| c.right().dot((b.at - ear).normalize_or_zero()));
            feel.jolt_v += Vec3::new(5.0, 4.0 * side, -7.0 * side) * near;
        }
        b.t += time.delta_secs();
        if b.t > 3.0 {
            commands.entity(e).try_despawn();
        }
    }
}

pub fn update(
    mut commands: Commands, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>, mut mats: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(Entity, &mut Life, &mut Transform, Option<&mut Move>, Option<&mut Puff>, Option<&MeshMaterial3d<StandardMaterial>>, Option<&Glow>, Option<&mut PointLight>, Option<&Cloud>, Option<&Tongue>)>,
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
                    t.rotate_local_x(d.length() * if *what == WeaponId::C4 { 2.2 } else { 6.0 });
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
const NAMES: [&str; 112] = [
    "bip", "kabit", "pihit", "alambre",
    "kal50", "elisi", "static", "goggles",
    "bali", "kaluskos", "bagsak", "guho",
    "boom_far", "tilamsik", "tinig", "ikot_tore",
    "sagitsit0", "sagitsit1", "sagitsit2", "rpg", "rocket", "mortar", "mortar_karga", "sipol", "crate_lapag", "crate_bukas",
    "ar4", "rk7", "sm9", "lr7", "p12", "au5", "mg5", "dm14", "k30", "vk12", "s38", "mag_out", "mag_in", "bolt", "draw", "dry", "swing", "throw", "step_c0", "step_c1", "step_c2", "step_c3", "step_m0", "step_m1", "step_m2", "step_m3", "step_d0", "step_d1",
    "step_d2", "step_d3", "step_w0", "step_w1", "step_w2", "step_w3", "land", "hit", "headshot", "kill", "hurt", "impact0", "impact1", "impact2", "impact_m", "bounce", "boom", "ui", "start", "win", "lose", "ambient", "wind", "hum", "chute", "heal", "pick",
    "splash", "hiss", "zone", "alarm", "bounce", "preno", "makina_jeep", "makina_trike", "busina_jeep", "bomba1", "bomba2", "arangkada", "busina_trike", "ulan", "ulan_loob", "kulog0", "kulog1", "apoy", "basag", "balisong", "makina_motor", "busina_motor",
    "makina_scoot", "busina_scoot", "makina_ebike", "busina_ebike", "pintig", "kanyon", "makina_tank", "atras", "kalampag",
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
    for n in ["wind", "hum", "ulan", "ulan_loob", "pintig", "static"] {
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
            _ if w == WeaponId::Rpg => (1.25, 60.0),
            _ if w == WeaponId::Mortar => (1.2, 70.0),
            _ if w == WeaponId::Kanyon => (1.5, 95.0),
            _ if w == WeaponId::Kal50 => (1.2, 65.0),
            _ if w.stats().bolt || w == WeaponId::Dm14 => (1.15, 55.0),
            _ if w == WeaponId::Sm9 => (0.85, 26.0),
            _ => (1.0, 40.0),
        };
        self.far(w.stats().file, vol, at, reach);
    }
    /// Dumaan sa tabi mismo ng tenga: walang paghina.
    pub fn near(&mut self, name: &str, vol: f32, at: Vec3) {
        let ear = self.cam.single().map_or(Vec3::ZERO, |c| c.translation());
        let Some(h) = self.sounds.0.get(name).cloned() else { return };
        let p = ear + (at - ear).normalize_or(Vec3::Z);
        self.commands.spawn((AudioPlayer::new(h), PlaybackSettings::DESPAWN.with_speed(rand::rng().random_range(0.92..1.10)).with_volume(Volume::Linear(vol.max(0.0))).with_spatial(true).with_spatial_scale(SpatialScale::new(1.0)), Transform::from_translation(p)));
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
