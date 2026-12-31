//! Sira ng mga sasakyan: yupi sa mismong tinamaan, at pagkawasak kapag sumabog (baluktot na bakal, tanggal na gulong, mga lumilipad na piraso).
//! Galaw at bilis lang ng sasakyan ang batayan, kaya walang dagdag na mensahe sa server.
use crate::assets::Library;
use crate::cars::CarBody;
use crate::fx::{Fx, Sfx};
use crate::lambot::Falls;
use crate::session::Session;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use shared::*;

/// Isang yupi, sa axes ng sasakyan (x kanan, y taas, -z harap).
#[derive(Clone, Copy, Debug)]
pub struct Dent {
    pub at: Vec3,
    pub dir: Vec3,
    pub r: f32,
    pub deep: f32,
}
#[derive(Default)]
pub struct Yupi {
    pub dents: Vec<Dent>,
    shown: usize,
    base: Vec<Handle<Mesh>>,
    pace: f32,
    hp: u8,
    rest: f32,
    /// Oras mula nang sumabog; negatibo kung buo pa.
    boom: Option<f32>,
    seed: u32,
}
impl Yupi {
    /// Talon at tagilid ng sumabog na sasakyan.
    pub fn hop(&self, t: Transform, kind: Ride) -> Transform {
        let Some(b) = self.boom else { return t };
        let (high, long) = if kind.uod() { (0.10, 0.35) } else if kind.bike() { (1.3, 1.0) } else { (0.95, 0.88) };
        let x = (b / long).min(1.0);
        let s = if self.seed & 1 == 0 { 1.0 } else { -1.0 };
        let (lie, sink) = if kind.bike() { (1.32 * s, 0.10) } else if kind.uod() { (0.0, 0.0) } else { (0.055 * s, -0.10) };
        let spin = (x * std::f32::consts::PI).sin();
        let settle = if x >= 1.0 { (-(b - long) * 7.0).exp() * ((b - long) * 22.0).sin() * 0.05 } else { 0.0 };
        let q = Quat::from_euler(EulerRot::YXZ, 0.35 * s * x * if kind.uod() { 0.0 } else { 1.0 }, 0.16 * spin * s, lie * x + 0.22 * spin * s + settle);
        Transform { translation: t.translation + Vec3::Y * (4.0 * high * x * (1.0 - x) + sink * x), rotation: t.rotation * q, scale: t.scale }
    }
}
fn hash(p: Vec3) -> Vec3 {
    let f = |k: f32| ((p.x * 12.9898 + p.y * 78.233 + p.z * 37.719 + k) * 9.17).sin() * 43758.547;
    Vec3::new(f(0.0).fract(), f(1.7).fract(), f(3.1).fract())
}
/// Baluktutin ang mesh ayon sa lahat ng yupi.
pub fn bend(m: &mut Mesh, dents: &[Dent]) {
    let Some(VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION).cloned() else { return };
    let mut out = pos.clone();
    let mut tilt = vec![Vec3::ZERO; pos.len()];
    for (k, v) in pos.iter().enumerate() {
        let p = Vec3::from(*v);
        let mut d = Vec3::ZERO;
        for x in dents {
            let u = p.distance(x.at) / x.r;
            if u >= 1.0 {
                continue;
            }
            let f = (1.0 - u * u).powi(2);
            // kulubot: pare-pareho sa magkakatabing punto para hindi mapunit
            let n = hash((p * 5.5).round() / 5.5);
            d += (x.dir + n * 0.42) * x.deep * f;
            tilt[k] += (n * 0.9 - x.dir * 0.25) * (f * (x.deep * 7.0).min(1.0));
        }
        out[k] = (p + d).to_array();
    }
    if let Some(VertexAttributeValues::Float32x3(nor)) = m.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        for (n, t) in nor.iter_mut().zip(&tilt) {
            *n = (Vec3::from(*n) + *t * 0.75).normalize_or(Vec3::Y).to_array();
        }
    }
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, out);
}
/// Kahon ng katawan ng sasakyan: kalahating lapad, taas ng bubong, at kalahating haba.
fn size(k: Ride) -> Vec3 {
    match k {
        Ride::Jeep => Vec3::new(1.0, 2.2, 3.1),
        Ride::Trike => Vec3::new(1.0, 1.7, 1.1),
        Ride::Motor | Ride::Scoot => Vec3::new(0.16, 1.0, 0.9),
        Ride::Ebike => Vec3::new(0.5, 1.7, 1.2),
        Ride::Tank => Vec3::new(1.5, 2.2, 2.8),
        Ride::Hukay => Vec3::new(1.2, 2.6, 1.7),
        Ride::Dozer => Vec3::new(1.3, 2.6, 1.9),
        Ride::Pickup => Vec3::new(0.92, 1.8, 2.6),
        Ride::Trak => Vec3::new(1.0, 2.1, 2.5),
    }
}
/// Mga putok ng kanyon sa frame na ito, para sa urong ng baril at alikabok.
#[derive(Resource, Default)]
pub struct Putok(pub Vec<Vec3>);

/// Lumilipad na gulong o yero.
#[derive(Component)]
pub struct Piraso {
    vel: Vec3,
    spin: Vec3,
    r: f32,
    t: f32,
    /// Segundo pang nagliliyab, at oras hanggang sa susunod na dila ng apoy.
    fire: f32,
    owe: f32,
    /// Turret: pumapatag sa lupa pagbagsak.
    flat: bool,
}
#[derive(Resource)]
pub struct Scrap([Handle<Mesh>; 3]);
pub fn begin(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    // mga baluktot na yero
    let s = [(0.9f32, 0.55f32, 3.0f32), (0.55, 0.35, 5.0), (0.35, 0.9, 7.0)].map(|(w, h, k)| {
        let mut m = Mesh::from(Cuboid::new(w, 0.02, h).mesh().build().transformed_by(Transform::IDENTITY));
        if let Some(VertexAttributeValues::Float32x3(p)) = m.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            for v in p.iter_mut() {
                v[1] += (v[0] * k).sin() * 0.09 + (v[2] * k * 1.3).cos() * 0.06;
            }
        }
        m.compute_flat_normals_if_able();
        meshes.add(m)
    });
    commands.insert_resource(Scrap(s));
}
trait Flat {
    fn compute_flat_normals_if_able(&mut self);
}
impl Flat for Mesh {
    fn compute_flat_normals_if_able(&mut self) {
        self.duplicate_vertices();
        self.compute_flat_normals();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn damage(
    mut commands: Commands, session: Option<Res<Session>>, time: Res<Time>, falls: Res<Falls>, (lib, snd): (Res<Library>, Res<crate::fx::Sounds>), scrap: Res<Scrap>, mut meshes: ResMut<Assets<Mesh>>, mut q: Query<(&mut CarBody, &GlobalTransform)>, mut putok: ResMut<Putok>, mut fx: Fx, mut sfx: Sfx,
    shape: Query<&Mesh3d>, (names, up, kids): (Query<&Name>, Query<&ChildOf>, Query<&Children>), places: Query<&GlobalTransform>, mut nodes: Query<&mut Transform, (Without<CarBody>, Without<Piraso>)>,
) {
    let shots = std::mem::take(&mut putok.0);
    let Some(s) = session else { return };
    let dt = time.delta_secs().max(1e-4);
    let mut budget = 2;
    for (mut c, g) in &mut q {
        let c = &mut *c;
        let (id, kind) = c.info();
        let Some(n) = s.cars.get(&id) else { continue };
        let car = n.now;
        if kind.uod() {
            if shots.iter().any(|p| p.distance(car.muzzle().0) < 3.0) {
                // umuurong ang kanyon at umuuga ang katawan palayo sa direksyon ng putok
                c.recoil = 0.0;
                c.rock_v += Vec2::new(car.turret.cos(), -car.turret.sin()) * 0.34;
                for k in 0..14 {
                    let a = k as f32 * 0.449;
                    fx.puff(car.pos + car.rot() * Vec3::new(a.cos() * 1.7, 0.12, a.sin() * 3.0), Vec3::new(a.cos() * 2.6, 0.8, a.sin() * 2.6), 0.5, 1.9, 1.7, Color::srgba(0.62, 0.54, 0.42, 0.30));
                }
            }
        }
        if c.skin().is_empty() {
            continue;
        }
        let half = size(kind);
        let h = &mut c.hurt;
        if h.shown == 0 && h.pace == 0.0 && h.hp == 0 {
            (h.hp, h.pace, h.seed) = (n.hp, car.speed, id as u32 * 7 + 3);
            // sunog na pala bago pa natin nakita
            if n.hp == 0 {
                h.boom = Some(9.0);
                wreck(h, half, kind);
            }
        }
        h.rest = (h.rest - dt).max(0.0);
        // biglang hinto: bumangga
        let lost = h.pace.abs() - car.speed.abs();
        if lost > 4.2 && !car.brake && h.rest == 0.0 && n.hp > 0 && !kind.uod() {
            let front = if h.pace > 0.0 { -1.0 } else { 1.0 };
            let side = ((h.seed as f32 * 2.4 + time.elapsed_secs() * 3.7).sin()) * 0.65;
            h.dents.push(Dent { at: Vec3::new(half.x * side, 0.62, half.z * front), dir: Vec3::new(0.0, 0.10, -front), r: (0.55 + half.x * 0.7).min(1.2), deep: ((lost - 2.0) * 0.030).clamp(0.05, 0.34) * if kind.bike() { 0.4 } else { 1.0 } });
            h.rest = 0.7;
        }
        h.pace += (car.speed - h.pace) * (1.0 - (-9.0 * dt).exp());
        // sabog sa malapit
        let inv = car.rot().inverse();
        for b in falls.blasts.iter().filter(|b| b.age == 0.0) {
            let p = inv * (b.at - car.pos);
            let near = p.clamp(Vec3::new(-half.x, 0.3, -half.z), Vec3::new(half.x, half.y, half.z));
            let d = (p - near).length();
            let reach = 4.2 * b.size;
            if d < reach && n.hp > 0 {
                let mid = Vec3::new(0.0, half.y * 0.45, near.z * 0.6);
                h.dents.push(Dent { at: near, dir: (mid - near).normalize_or(Vec3::NEG_Y), r: 0.75 + 0.35 * b.size, deep: (0.30 * (1.0 - d / reach) * b.size).min(0.36) * if kind.uod() { 0.12 } else if kind.bike() { 0.35 } else { 1.0 } });
            }
        }
        // binangga ng iba habang nakahinto
        if h.hp >= n.hp.saturating_add(7) && n.hp > 0 && falls.blasts.is_empty() && h.rest == 0.0 && car.speed.abs() < 3.0 && !kind.uod() {
            let k = if h.seed & 1 == 0 { 1.0 } else { -1.0 };
            h.dents.push(Dent { at: Vec3::new(half.x * k, 0.8, half.z * 0.3 * k), dir: Vec3::new(-k, 0.0, 0.0), r: 0.95, deep: 0.17 });
            (h.rest, h.seed) = (0.5, h.seed + 1);
        }
        let fresh = n.hp == 0 && h.boom.is_none();
        h.hp = n.hp;
        if let Some(b) = &mut h.boom {
            *b += dt;
        }
        if h.dents.len() > 14 {
            // tama na ang yupi; panatilihin ang malalalim
            h.dents.sort_by(|a, b| b.deep.total_cmp(&a.deep));
            h.dents.truncate(12);
            h.shown = 0;
        }
        if fresh {
            h.boom = Some(0.0);
            wreck(h, half, kind);
            let seed = h.seed;
            let at = car.pos + Vec3::Y * 0.9;
            sfx.play("impact_m", 1.0, Some(at));
            let burnt = MeshMaterial3d(lib.materials["sunog_baga"].clone());
            // tanggal ang ilang gulong
            let wheels: Vec<Entity> = if kind.uod() { vec![] } else { c.wheels().iter().map(|w| w.0).collect() };
            for (k, e) in wheels.iter().enumerate().filter(|(k, _)| kind.bike() || (seed as usize + k) % 4 != 0).take(if kind.bike() { 1 } else { 4 }) {
                let Ok(gt) = places.get(*e) else { continue };
                for d in kids.iter_descendants(*e).chain([*e]) {
                    if let Ok(m) = shape.get(d) {
                        let out = (gt.translation() - car.pos).with_y(0.0).normalize_or(Vec3::X);
                        commands.spawn((Mesh3d(m.0.clone()), burnt.clone(), gt.compute_transform(), Piraso { vel: out * (4.0 + 1.3 * ((k * 5 + seed as usize) % 4) as f32) + Vec3::Y * (6.5 + 1.7 * ((k * 3 + seed as usize) % 4) as f32) + car.vel() * 0.4, spin: Vec3::new(7.0, 1.5, 4.0), r: kind.stats().wheels[0].2 * 0.7, t: 0.0, fire: 7.0 + k as f32, owe: 0.0, flat: false }));
                    }
                }
                if let Ok(mut t) = nodes.get_mut(*e) {
                    t.scale = Vec3::splat(0.0001);
                }
            }
            // tumatalsik ang turret ng tanke: sumabog ang mga bala sa loob
            if kind == Ride::Tank && let [Some(tore), Some(baril), ..] = c.tops() {
                let root = Transform::from_translation(car.at(TORE.x, TORE.y, TORE.z)).with_rotation(car.rot() * Quat::from_rotation_y(car.turret));
                let a = seed as f32 * 2.4;
                let e = commands.spawn((root, Visibility::default(), Piraso { vel: Vec3::new(a.cos() * 2.6, 13.5, a.sin() * 2.6), spin: Vec3::new(2.3 * a.sin(), 1.4, 2.3 * a.cos()), r: 0.42, t: 0.0, fire: 12.0, owe: 0.0, flat: true })).id();
                for (top, at) in [(tore, Transform::IDENTITY), (baril, Transform::from_xyz(0.0, 0.0, -KANYON.0).with_rotation(Quat::from_rotation_x(car.gun)))] {
                    for d in kids.iter_descendants(top).chain([top]) {
                        if let Ok(m) = shape.get(d) {
                            let p = commands.spawn((Mesh3d(m.0.clone()), burnt.clone(), at)).id();
                            commands.entity(e).add_child(p);
                        }
                    }
                    if let Ok(mut t) = nodes.get_mut(top) {
                        t.scale = Vec3::splat(0.0001);
                    }
                }
                // haligi ng apoy mula sa butas ng turret
                let mut s = crate::sira::Siga::new(Vec3::new(0.45, 0.2, 0.45), 7.0, 2.1, 46.0);
                (s.up, s.grow) = (7.5, 0.1);
                crate::sira::siga(&mut commands, &snd, car.at(TORE.x, TORE.y - 0.2, TORE.z), s);
            }
            // nagliliyab na katawan
            let mut s = crate::sira::Siga::new(half * Vec3::new(0.75, 0.22, 0.70), 30.0, if kind.bike() { 0.8 } else { 1.45 }, if kind.bike() { 16.0 } else { 34.0 });
            s.grow = 1.2;
            crate::sira::siga(&mut commands, &snd, car.pos + Vec3::Y * half.y * 0.42, s);
            for k in 0..if kind.bike() { 4 } else { 10 } {
                let a = k as f32 * 0.93 + seed as f32;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                commands.spawn((Mesh3d(scrap.0[k % 3].clone()), burnt.clone(), Transform::from_translation(at + dir * half.x).with_rotation(Quat::from_rotation_y(a)).with_scale(Vec3::splat(if kind.bike() { 0.5 } else { 0.7 + 0.4 * (a * 3.0).sin().abs() })), Piraso { vel: dir * (4.0 + (k % 3) as f32 * 2.2) + Vec3::Y * (6.5 + (a * 5.0).sin() * 2.5) + car.vel() * 0.3, spin: hash(dir) * 9.0, r: 0.05, t: 0.0, fire: if k % 2 == 0 { 3.5 } else { 0.0 }, owe: 0.0, flat: false }));
            }
        }
        if c.hurt.shown != c.hurt.dents.len() && budget > 0 && g.translation().distance_squared(car.pos) < 25.0 {
            budget -= 1;
            // katawan lang: ang gulong at turret ay buo pa rin
            let skin: Vec<Entity> = c.skin().iter().copied().filter(|e| std::iter::once(*e).chain(up.iter_ancestors(*e)).filter_map(|x| names.get(x).ok()).any(|x| x.starts_with("katawan") || x.starts_with("malayo"))).collect();
            let h = &mut c.hurt;
            if h.base.is_empty() {
                h.base = skin.iter().filter_map(|e| shape.get(*e).ok()).map(|m| m.0.clone()).collect();
            }
            for (e, b) in skin.iter().zip(&h.base) {
                let Some(mut m) = meshes.get(b).cloned() else { continue };
                bend(&mut m, &h.dents);
                commands.entity(*e).try_insert(Mesh3d(meshes.add(m)));
            }
            h.shown = h.dents.len();
        }
    }
}
/// Para sa larawan: sirain ang sasakyang ito (true = sumabog na).
#[derive(Component)]
pub struct Sira(pub bool);
pub fn show(mut commands: Commands, mut q: Query<(Entity, &mut CarBody, &mut Transform, &Sira)>, shape: Query<&Mesh3d>, names: Query<&Name>, up: Query<&ChildOf>, mut meshes: ResMut<Assets<Mesh>>, lib: Res<Library>, mut nodes: Query<&mut Transform, Without<CarBody>>) {
    for (e, mut c, mut t, s) in &mut q {
        if c.skin().is_empty() {
            continue;
        }
        let kind = c.info().1;
        let half = size(kind);
        if s.0 {
            c.hurt.boom = Some(9.0);
            wreck(&mut c.hurt, half, kind);
            *t = c.hurt.hop(*t, kind);
            if let Some((w, _)) = c.wheels().first() && let Ok(mut n) = nodes.get_mut(*w) {
                n.scale = Vec3::splat(0.0001);
            }
        } else {
            c.hurt.dents = vec![Dent { at: Vec3::new(0.3, 0.75, -half.z), dir: Vec3::new(0.0, 0.1, 1.0), r: 1.2, deep: 0.32 }, Dent { at: Vec3::new(-half.x, 1.0, 0.4), dir: Vec3::X, r: 1.0, deep: 0.22 }];
        }
        for d in c.skin() {
            if s.0 {
                commands.entity(*d).try_insert(MeshMaterial3d(lib.materials["sunog_baga"].clone()));
            }
            if std::iter::once(*d).chain(up.iter_ancestors(*d)).filter_map(|x| names.get(x).ok()).any(|x| x.starts_with("katawan") || x.starts_with("malayo")) && let Some(mut m) = shape.get(*d).ok().and_then(|m| meshes.get(&m.0)).cloned() {
                bend(&mut m, &c.hurt.dents);
                commands.entity(*d).try_insert(Mesh3d(meshes.add(m)));
            }
        }
        commands.entity(e).remove::<Sira>();
    }
}
/// Sumabog: laylay ang bubong, bukol ang mga gilid, baluktot ang harap at likod.
fn wreck(h: &mut Yupi, half: Vec3, kind: Ride) {
    if kind.uod() {
        h.dents.push(Dent { at: Vec3::new(half.x, 1.2, 0.6), dir: Vec3::new(0.5, 0.1, 0.0), r: 1.1, deep: 0.16 });
        return;
    }
    let k = if kind.bike() { 0.30 } else { 1.0 };
    let s = if h.seed & 1 == 0 { 1.0 } else { -1.0 };
    h.dents.extend([
        Dent { at: Vec3::new(0.25 * half.x * s, half.y, half.z * 0.1), dir: Vec3::NEG_Y, r: half.z * 0.75, deep: 0.55 * k },
        Dent { at: Vec3::new(half.x * s, half.y * 0.5, -half.z * 0.2), dir: Vec3::new(s, 0.25, 0.0), r: half.z * 0.5, deep: 0.30 * k },
        Dent { at: Vec3::new(-half.x * s, half.y * 0.55, half.z * 0.35), dir: Vec3::new(-s, 0.10, 0.1), r: half.z * 0.45, deep: 0.26 * k },
        Dent { at: Vec3::new(0.3 * half.x, 0.8, -half.z), dir: Vec3::new(0.2, -0.45, 0.8), r: half.z * 0.5, deep: 0.34 * k },
        Dent { at: Vec3::new(-0.2 * half.x, half.y * 0.6, half.z), dir: Vec3::new(-0.2, -0.3, -0.7), r: half.z * 0.42, deep: 0.28 * k },
    ]);
}
/// Mga pirasong tumatalbog at nananatili sandali sa lupa.
pub fn debris(mut fx: Fx, mut commands: Commands, session: Option<Res<Session>>, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Piraso)>, lib: Res<Library>, mut mats: Query<&mut MeshMaterial3d<StandardMaterial>>) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut t, mut p) in &mut q {
        p.t += dt;
        let Some(s) = session.as_ref().filter(|_| p.t < 45.0) else {
            commands.entity(e).try_despawn();
            continue;
        };
        if p.t > 9.0 && p.t - dt <= 9.0 && let Ok(mut m) = mats.get_mut(e) {
            m.0 = lib.materials["sunog"].clone();
        }
        // apoy at itim na usok sa likod ng lumilipad na piraso
        if p.fire > 0.0 {
            p.fire -= dt;
            p.owe -= dt;
            while p.owe <= 0.0 {
                let fast = p.vel != Vec3::ZERO;
                p.owe += if fast { 0.022 } else { 0.075 };
                let big = if p.flat { 1.5 } else { 0.62 };
                fx.flame(t.translation + Vec3::Y * 0.15 * big, p.vel * 0.12 + Vec3::Y * 0.8, big * (0.55 + 0.45 * (p.fire * 0.3).min(1.0)), 0.42);
                if fast || (p.fire * 9.0) as i32 % 3 == 0 {
                    fx.soot(t.translation, p.vel * 0.05 + Vec3::Y * 0.7, 0.5 * big, 1.1 * big, 1.9, Color::srgba(0.07, 0.066, 0.06, 0.42));
                }
            }
        }
        if p.vel == Vec3::ZERO {
            if p.flat {
                // patag o nakataob, alinman ang mas malapit
                let up = t.rotation * Vec3::Y;
                let lie = Quat::from_rotation_arc(up, if up.y < 0.0 { Vec3::NEG_Y } else { Vec3::Y } + Vec3::new(0.08, 0.0, 0.05)) * t.rotation;
                t.rotation = t.rotation.slerp(lie.normalize(), 1.0 - (-5.0 * dt).exp());
            }
            continue;
        }
        p.vel.y -= 12.0 * dt;
        t.translation += p.vel * dt;
        let turn = p.spin * dt;
        t.rotation = (Quat::from_scaled_axis(turn) * t.rotation).normalize();
        let y = s.world.floor(t.translation, 0.05, t.translation.y + 0.3) + p.r;
        if t.translation.y < y {
            t.translation.y = y;
            p.vel = Vec3::new(p.vel.x * 0.62, p.vel.y.abs() * 0.34, p.vel.z * 0.62);
            p.spin *= 0.6;
            if p.vel.length() < 0.9 {
                p.vel = Vec3::ZERO;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dents_stay_where_they_hit() {
        let mut m = Mesh::from(Cuboid::new(2.0, 1.5, 6.0).mesh().build());
        let before = m.clone();
        bend(&mut m, &[Dent { at: Vec3::new(1.0, 0.75, -3.0), dir: Vec3::Z, r: 1.0, deep: 0.3 }]);
        let get = |m: &Mesh| match m.attribute(Mesh::ATTRIBUTE_POSITION) { Some(VertexAttributeValues::Float32x3(p)) => p.clone(), _ => vec![] };
        let (a, b) = (get(&before), get(&m));
        let moved: Vec<f32> = a.iter().zip(&b).map(|(x, y)| Vec3::from(*x).distance(Vec3::from(*y))).collect();
        assert!(moved.iter().any(|d| *d > 0.2) && moved.iter().all(|d| *d < 0.5));
        // hindi nagagalaw ang kabilang dulo
        assert!(a.iter().zip(&moved).filter(|(p, _)| p[2] > 0.0).all(|(_, d)| *d == 0.0));
    }
}
