//! Bala, rocket at bala ng mortar sa screen. Pareho ang physics sa server; itsura at tunog lang ang narito.
use crate::fx::{Fx, Sfx};
use crate::isla::{Kits, spawn_parts};
use crate::session::{Session, Wish};
use crate::settings::{Quality, Settings};
use crate::view::MainCam;
use crate::assets::Library;
use bevy::audio::Volume;
use bevy::prelude::*;
use shared::net::*;
use shared::World;
use shared::*;
use std::collections::HashMap;

/// Dumaan nang malapit ang bala ng kalaban.
#[derive(Message)]
pub struct Whiz {
    pub from: Vec3,
}
struct Lipad {
    b: Bala,
    prev: Vec3,
    /// Nilipad na bago ang huling tick, at ang huling iginuhit.
    prev_far: f32,
    drawn: f32,
    acc: f32,
    by: u8,
    /// Sasakyan ng bumaril: hindi tinatamaan.
    car: Option<u8>,
    origin: Vec3,
    /// Mula mata papunta sa dulo ng baril; nawawala habang lumalayo.
    off: Vec3,
    quiet: bool,
    body: Option<Entity>,
    trail: f32,
    heard: bool,
}
#[derive(Resource, Default)]
pub struct Balas(Vec<Lipad>);
impl Balas {
    #[allow(clippy::too_many_arguments)]
    pub fn fire(&mut self, by: u8, w: WeaponId, origin: Vec3, dir: Vec3, muzzle: Vec3, car: Option<u8>, quiet: bool) {
        // mas malayo pa roon: hindi pa naiguguhit ang bumaril, kaya sa harap na lang ng mata
        let far = muzzle.distance(origin);
        let off = if matches!(w, WeaponId::Mortar | WeaponId::Kanyon) { Vec3::ZERO } else if far > 0.04 && far < 6.0 { muzzle - origin } else { dir * 0.7 - Vec3::Y * 0.12 };
        self.0.push(Lipad { b: Bala::new(w, origin, dir), prev: origin, prev_far: 0.0, drawn: 0.0, acc: 0.0, by, car, origin, off, quiet, body: None, trail: 0.0, heard: false });
    }
}
impl Lipad {
    /// Kung gaano na kalayo ang nakikitang bala. Hanggang isang tick itong huli sa `b.far`, na 14 m sa mabilis na bala:
    /// ito ang dapat gamitin sa pagguhit, kung hindi ay lalabas ang buntot sa likod ng bumaril.
    fn gone(&self) -> f32 {
        self.prev_far + (self.b.far - self.prev_far) * (self.acc / DT)
    }
    /// Lugar ng bala sa ganitong layo: sa dulo ng baril nagsisimula, saka sumasanib sa tunay na daan.
    fn spot(&self) -> Vec3 {
        self.prev.lerp(self.b.pos, self.acc / DT) + self.off * (-self.gone() / 30.0).exp()
    }
    /// Buntot at ulo ng guhit. Hindi umaatras ang buntot sa dulo ng baril.
    fn guhit(&self) -> (Vec3, Vec3) {
        let (head, gone) = (self.spot(), self.gone());
        let long = (self.b.vel.length() * 0.013).clamp(2.0, 7.5);
        let start = self.origin + self.off;
        if gone <= long { (start, head) } else { (head + (start - head).normalize_or_zero() * long, head) }
    }
}

enum Tama {
    Flesh,
    Steel,
    Wall(Vec3, Surface),
}

#[allow(clippy::too_many_arguments)]
pub fn fly(
    mut balas: ResMut<Balas>, session: Option<Res<Session>>, time: Res<Time>, cam: Query<&GlobalTransform, With<MainCam>>, mut fx: Fx, mut sfx: Sfx, mut whiz: MessageWriter<Whiz>, lib: Res<Library>, kits: Res<Kits>, snd: Res<crate::fx::Sounds>,
    mut commands: Commands, mut bodies: Query<&mut Transform, With<Flying>>, mut sinks: Query<&mut SpatialAudioSink>, set: Res<Settings>,
) {
    let Some(s) = session else {
        for l in balas.0.drain(..) {
            if let Some(e) = l.body { commands.entity(e).try_despawn(); }
        }
        return;
    };
    let dt = time.delta_secs().min(0.1);
    let eye = cam.single().map_or(Vec3::ZERO, |c| c.translation());
    let me = s.me.filter(|m| m.mode == Mode::Walk || m.mode == Mode::Ride);
    balas.0.retain_mut(|l| {
        let w = l.b.weapon;
        let boom = w.stats().blast.is_some();
        l.acc += dt;
        let mut done = false;
        while l.acc >= DT && !done {
            l.acc -= DT;
            (l.prev, l.prev_far) = (l.b.pos, l.b.far);
            let (from, dir, len) = l.b.step();
            let mut best: Option<(f32, Tama)> = s.world.raycast(from, dir, len, true).map(|h| (h.t, Tama::Wall(h.normal, h.surface)));
            let limit = |b: &Option<(f32, Tama)>| b.as_ref().map_or(len, |b| b.0);
            let squad = |id: u8| s.roster.get(&id).map_or(id, |p| p.squad);
            for (id, r) in &s.remotes {
                let Some(v) = r.now.filter(|v| v.flags & F_ALIVE != 0 && v.pos.distance_squared(from) < (len + 3.0).powi(2)) else { continue };
                if *id == l.by || Some(*id) == s.id || squad(*id) == squad(l.by) {
                    continue;
                }
                let tail = if v.prone > 0.5 { lying_tail(&s.world, v.pos, v.yaw) } else { 0.0 };
                if let Some((t, _)) = hit_player(from, dir, &Pose { pos: v.pos, yaw: v.yaw, crouch: v.crouch, prone: v.prone, down: v.flags & shared::net::F_DOWN != 0, tail }) && t < limit(&best) {
                    best = Some((t, Tama::Flesh));
                }
            }
            if let Some(m) = me.filter(|m| Some(l.by) != s.id && m.pos.distance_squared(from) < (len + 3.0).powi(2))
                && let Some((t, _)) = hit_player(from, dir, &Pose { pos: m.pos, yaw: m.yaw, crouch: m.crouch, prone: m.prone, down: m.down, tail: 0.0 })
                && t < limit(&best)
            {
                best = Some((t, Tama::Flesh));
            }
            for (id, c) in &s.cars {
                if Some(*id) != l.car && let Some(t) = c.now.ray(from, dir, limit(&best)) {
                    best = Some((t, Tama::Steel));
                }
            }
            for d in s.drones.values().filter(|d| squad(d.by) != squad(l.by)) {
                let k = (d.now.pos - from).dot(dir).clamp(0.0, limit(&best));
                if (from + dir * k).distance(d.now.pos) < DRONE_HIT {
                    best = Some((k, Tama::Steel));
                }
            }
            for c in s.crates.values().filter(|c| c.landed(s.now())) {
                if let Some(t) = c.ray(from, dir, limit(&best)) {
                    best = Some((t, Tama::Wall(-dir, Surface::Wood)));
                }
            }
            // lagitik ng dumadaang bala
            if let Some(m) = me.filter(|_| !l.heard && !boom && Some(l.by) != s.id && squad(l.by) != s.squad() && l.b.far > 6.0) {
                let head = m.eye();
                let k = (head - from).dot(dir).clamp(0.0, limit(&best));
                let miss = (from + dir * k).distance(head);
                if miss < 6.0 && k < len {
                    l.heard = true;
                    whiz.write(Whiz { from: l.origin });
                    if l.b.vel.length() > 200.0 {
                        sfx.near(&format!("sagitsit{}", l.b.far as u32 % 3), 0.85 * (1.0 - miss / 7.5), from + dir * k);
                    }
                }
            }
            if let Some((t, what)) = best {
                done = true;
                let at = from + dir * t;
                l.b.pos = at;
                // ang pagsabog ay galing sa server
                if boom || at.distance(eye) > 170.0 {
                    continue;
                }
                match what {
                    Tama::Flesh => fx.blood(at, dir),
                    Tama::Steel => {
                        fx.impact(at, -dir, Surface::Metal);
                        if !l.quiet { sfx.impact(at, Surface::Metal) }
                    }
                    Tama::Wall(n, sf) => {
                        fx.impact(at, n, sf);
                        if !l.quiet { sfx.impact(at, sf) }
                    }
                }
            }
        }
        // sipol ng papabagsak na mortar kapag malapit sa atin ang babagsakan
        if w == WeaponId::Mortar && !l.heard && l.b.vel.y < 0.0 {
            let high = l.b.pos.y - s.world.height(l.b.pos.x, l.b.pos.z);
            let left = high / -l.b.vel.y;
            if left < 1.66 {
                l.heard = true;
                let to = l.b.pos + l.b.vel * left;
                if to.distance(eye) < 110.0 {
                    sfx.far("sipol", 0.9, to, 26.0);
                }
            }
        }
        if done || l.b.spent() {
            if let Some(e) = l.body { commands.entity(e).try_despawn(); }
            return false;
        }
        let at = l.spot();
        let gone = l.gone();
        let flown = gone - std::mem::replace(&mut l.drawn, gone);
        let dir = l.b.vel.normalize_or(Vec3::NEG_Z);
        let far = at.distance(eye);
        let look = Transform::from_translation(at).looking_to(dir, if dir.y.abs() > 0.99 { Vec3::X } else { Vec3::Y });
        if boom {
            let e = *l.body.get_or_insert_with(|| {
                let mut e = commands.spawn((Flying, look, Visibility::Inherited));
                if w == WeaponId::Rpg {
                    e.insert((PointLight { color: Color::srgb(1.0, 0.7, 0.4), intensity: 260_000.0, range: 16.0, ..default() }, AudioPlayer::new(snd.get("rocket")), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)).with_spatial(true)));
                }
                let e = e.id();
                spawn_parts(&mut commands, &lib, &kits, if w == WeaponId::Rpg { "rocket" } else { "bala81" }, e, 0);
                e
            });
            if let Ok(mut t) = bodies.get_mut(e) {
                *t = look.with_scale(Vec3::splat(1.0 + (far / 160.0).min(1.6))) * Transform::from_rotation(Quat::from_rotation_z(l.b.age * 9.0));
            }
            if let Ok(mut k) = sinks.get_mut(e) {
                k.set_volume(Volume::Linear(set.volume * 1.1 / (1.0 + (far / 16.0).powf(1.6))));
            }
            if w == WeaponId::Kanyon && far < 500.0 {
                fx.soot(at, Vec3::ZERO, 0.10, 0.5, 0.35, Color::srgba(0.75, 0.74, 0.72, 0.35));
            }
            if w == WeaponId::Rpg && far < 420.0 {
                // apoy sa buntot at mahabang usok
                let tail = at - dir * 0.55;
                fx.puff(tail, -dir * 5.0, 0.30, 1.6, 0.05, Color::LinearRgba(LinearRgba::new(16.0, 7.5, 2.2, 0.95)));
                l.trail += flown;
                let gap = if set.quality == Quality::Low { 2.6 } else { 1.3 };
                let mut n = 0;
                while l.trail > gap && n < 12 {
                    l.trail -= gap;
                    n += 1;
                    let k = (l.b.far + n as f32 * 1.7).sin();
                    fx.puff(tail - dir * (n as f32 * gap), Vec3::new(0.35 * k, 0.35 + 0.2 * k, 0.25) - dir * 1.5, 0.34, 1.05, 1.7 + 0.4 * k, Color::srgba(0.74, 0.73, 0.71, 0.42));
                }
            }
            return true;
        }
        // guhit ng bala: mas makapal nang kaunti sa malayo para makita pa rin
        let (tail, head) = l.guhit();
        let long = tail.distance(head);
        let way = (head - tail).normalize_or(dir);
        let t = Transform { translation: (tail + head) * 0.5, rotation: Quat::from_rotation_arc(Vec3::Z, way), scale: Vec3::new(1.0 + far * 0.012, 1.0 + far * 0.012, if long > 0.3 { long } else { 0.0001 }) };
        match l.body {
            Some(e) => {
                if let Ok(mut q) = bodies.get_mut(e) { *q = t; }
            }
            None => l.body = Some(fx.beam(t)),
        }
        true
    });
}
#[derive(Component)]
pub struct Flying;

// ---------------------------------------------------------------- mortar

/// Kung saan babagsak ang bala ng nakatayong mortar: lugar, segundo ng lipad, at layo.
#[derive(Resource, Default)]
pub struct Tutok(pub Option<(Vec3, f32, f32)>);
pub fn aim(session: Option<Res<Session>>, wish: Res<Wish>, mut t: ResMut<Tutok>) {
    t.0 = session.and_then(|s| {
        let m = s.me.filter(|m| m.weapon() == WeaponId::Mortar && m.aim > 0.5)?;
        let (at, secs) = mortar_lands(&s.world, m.pos, wish.yaw, mortar_range(wish.pitch));
        Some((at, secs, (at - m.pos).with_y(0.0).length()))
    });
}

/// Nakatayong mortar sa harap ng gumagamit nito.
#[derive(Component)]
pub struct Tubo {
    shell: Entity,
}
/// Pwesto ng nakatayong mortar.
pub fn tubo_at(w: &World, pos: Vec3, yaw: f32) -> Transform {
    let p = pos + look_dir(yaw, 0.0) * 0.86;
    Transform::from_translation(p.with_y(w.floor(p, 0.1, pos.y + 0.4).max(pos.y - 0.5))).with_rotation(Quat::from_rotation_y(yaw))
}
pub fn spawn_tubo(commands: &mut Commands, lib: &Library, kits: &Kits, at: Transform) -> Entity {
    let shell = commands.spawn((Transform::from_scale(Vec3::ZERO), Visibility::Inherited)).id();
    spawn_parts(commands, lib, kits, "bala81", shell, 0);
    let e = commands.spawn((Tubo { shell }, at, Visibility::Inherited)).add_child(shell).id();
    spawn_parts(commands, lib, kits, "mortar_t", e, 0);
    e
}
pub fn tubes(mut commands: Commands, session: Option<Res<Session>>, lib: Res<Library>, kits: Res<Kits>, mut have: Local<HashMap<u8, Entity>>, mut q: Query<(&Tubo, &mut Transform)>, mut shells: Query<&mut Transform, Without<Tubo>>) {
    let mut now: HashMap<u8, (Vec3, f32, f32)> = HashMap::new();
    if let Some(s) = &session && kits.ready() {
        if let (Some(id), Some(m)) = (s.id, s.me.filter(|m| m.weapon() == WeaponId::Mortar && m.aim > 0.35)) {
            now.insert(id, (m.pos, m.yaw, if m.reload > 0.0 { 1.0 - m.reload / m.weapon().stats().reload } else { 0.0 }));
        }
        for (id, r) in s.remotes.iter().filter(|r| Some(*r.0) != s.id) {
            if let Some(v) = r.now.filter(|v| v.weapon == WeaponId::Mortar && v.flags & F_ALIVE != 0 && v.flags & F_AIM != 0 && v.seat.is_none()) {
                now.insert(*id, (v.pos, v.yaw, 0.0));
            }
        }
    }
    have.retain(|id, e| {
        let keep = now.contains_key(id);
        if !keep { commands.entity(*e).try_despawn(); }
        keep
    });
    let Some(s) = session else { return };
    for (id, (pos, yaw, load)) in now {
        let at = tubo_at(&s.world, pos, yaw);
        let e = *have.entry(id).or_insert_with(|| spawn_tubo(&mut commands, &lib, &kits, at));
        let Ok((t, mut tf)) = q.get_mut(e) else { continue };
        *tf = at;
        if let Ok(mut sh) = shells.get_mut(t.shell) {
            // ibinababa ang bala sa bunganga ng tubo
            let a = 70f32.to_radians();
            let d = Vec3::new(0.0, a.sin(), -a.cos());
            let k = ((load - 0.30) / 0.42).clamp(0.0, 1.0);
            let show = load > 0.30 && load < 0.72;
            *sh = Transform { translation: Vec3::new(0.0, 0.075, 0.20) + d * (1.42 - 0.62 * k * k), rotation: Quat::from_rotation_arc(Vec3::NEG_Z, -d), scale: if show { Vec3::ONE } else { Vec3::ZERO } };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sa anumang FPS, baril at pwesto ng dulo: nasa harap ng dulo ng baril ang buong guhit, at doon ito nagsisimula.
    #[test]
    fn tracers_leave_from_the_muzzle() {
        let (eye, dir) = (Vec3::new(4.0, 1.6, -9.0), Vec3::new(0.6, 0.05, -0.8).normalize());
        let side = dir.cross(Vec3::Y);
        let mut old_worst = 0f32;
        for w in WeaponId::ALL.into_iter().chain([WeaponId::Kal50]).filter(|w| !w.melee() && !w.throwable() && w.stats().blast.is_none()) {
            // sariling mata, sa balikat, at kakamping mas huli sa server
            for muzzle in [eye + dir * 0.7 + side * 0.13 - Vec3::Y * 0.09, eye + dir * 0.9 + side * 0.25 - Vec3::Y * 0.2, eye - dir * 0.6 + side * 0.3] {
                for fps in [24.0, 30.0, 60.0, 75.0, 144.0, 240.0] {
                    let mut all = Balas::default();
                    all.fire(1, w, eye, dir, muzzle, None, false);
                    let l = &mut all.0[0];
                    let mut last = -1.0;
                    for _ in 0..40 {
                        l.acc += 1.0 / fps;
                        while l.acc >= DT {
                            l.acc -= DT;
                            (l.prev, l.prev_far) = (l.b.pos, l.b.far);
                            l.b.step();
                        }
                        let (tail, head) = l.guhit();
                        let (a, b) = ((tail - muzzle).dot(dir), (head - muzzle).dot(dir));
                        assert!(a > -0.02 && b >= a - 0.01, "{w:?} {fps} fps: buntot {a:.2} ulo {b:.2}");
                        assert!(b > last - 0.01, "{w:?} umatras: {last:.2} -> {b:.2}");
                        assert!(tail.distance(head) < 8.5);
                        if last < 0.0 { assert!(tail.distance(muzzle) < 0.02 || a > 0.0, "{w:?} hindi sa dulo ng baril") }
                        last = b;
                        // dating pormula
                        let long = (l.b.vel.length() * 0.013).clamp(2.0, 7.5).min(l.b.far * 0.8);
                        let at = l.prev.lerp(l.b.pos, l.acc / DT) + l.off * (-l.b.far / 30.0).exp();
                        if l.b.far > 2.0 { old_worst = old_worst.min((at - dir * long - muzzle).dot(dir)); }
                    }
                }
            }
        }
        println!("dati: hanggang {:.1} m sa likod ng dulo ng baril", -old_worst);
        assert!(old_worst < -3.0);
    }
}
