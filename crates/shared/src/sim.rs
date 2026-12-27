//! Isang tick ng isang player. Kailangang pare-pareho ang resulta sa client at server,
//! kaya walang orasan, random device o global state dito.
use crate::{DT, Surface, Team, WeaponId, World, move_axis};
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub mod btn {
    pub const FWD: u16 = 1;
    pub const BACK: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const JUMP: u16 = 16;
    pub const CROUCH: u16 = 32;
    pub const WALK: u16 = 64;
    pub const FIRE: u16 = 128;
    pub const AIM: u16 = 256;
    pub const RELOAD: u16 = 512;
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub seq: u32,
    pub buttons: u16,
    /// 0-3 kung may gustong slot, 255 kung wala.
    pub slot: u8,
    pub yaw: f32,
    pub pitch: f32,
    /// Server tick na nakikita ng player sa ibang tao (para sa lag compensation).
    pub view_tick: f32,
}
impl Input {
    pub fn has(&self, b: u16) -> bool {
        self.buttons & b != 0
    }
}

pub const RADIUS: f32 = 0.34;
pub const STAND_H: f32 = 1.8;
pub const CROUCH_H: f32 = 1.25;
pub const RUN: f32 = 5.4;
pub const STEP_UP: f32 = 0.42;
const GRAVITY: f32 = 17.0;
const JUMP_V: f32 = 5.7;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PlayerSim {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub crouch: f32,
    pub aim: f32,
    pub grounded: bool,
    pub slots: [WeaponId; 4],
    pub slot: u8,
    pub ammo: [u16; 4],
    pub reserve: [u16; 4],
    pub cooldown: f32,
    pub reload: f32,
    pub trigger: bool,
    pub bloom: f32,
    pub punch: [f32; 2],
    pub streak: f32,
    pub shots: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum SimEvent {
    Fire { weapon: WeaponId, origin: Vec3, dir: Vec3 },
    Throw { origin: Vec3, vel: Vec3 },
    DryFire,
    Reload,
    Draw,
    Jump,
    Land(f32),
}

pub fn look_dir(yaw: f32, pitch: f32) -> Vec3 {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    Vec3::new(-sy * cp, sp, -cy * cp)
}

fn hash(mut x: u32) -> f32 {
    x = x.wrapping_add(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

impl PlayerSim {
    pub fn spawn(pos: Vec3, team: Team, primary: WeaponId) -> Self {
        let slots = [primary, WeaponId::P12, WeaponId::Bolo, WeaponId::Frag];
        PlayerSim {
            pos: pos + Vec3::Y * 0.02,
            vel: Vec3::ZERO,
            yaw: if team == Team::Alpha { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 },
            pitch: 0.0,
            crouch: 0.0,
            aim: 0.0,
            grounded: true,
            ammo: slots.map(|w| w.stats().mag),
            reserve: slots.map(|w| w.stats().reserve),
            slots,
            slot: 0,
            cooldown: 0.4,
            reload: 0.0,
            trigger: true,
            bloom: 0.0,
            punch: [0.0; 2],
            streak: 0.0,
            shots: 0,
        }
    }

    pub fn weapon(&self) -> WeaponId {
        self.slots[self.slot as usize & 3]
    }
    pub fn height(&self) -> f32 {
        STAND_H + (CROUCH_H - STAND_H) * self.crouch
    }
    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.height() - 0.16)
    }
    /// Kabuuang spread sa degrees; ito rin ang laki ng crosshair.
    pub fn spread_deg(&self) -> f32 {
        let s = self.weapon().stats();
        let speed = Vec3::new(self.vel.x, 0.0, self.vel.z).length();
        let base = s.spread[0] * (1.0 - 0.3 * self.crouch);
        let mut v = base + s.spread[1] * (speed / RUN).min(1.2) + self.bloom;
        if !self.grounded {
            v += 3.0;
        }
        v * (1.0 + (s.aim_spread_mult - 1.0) * self.aim)
    }

    pub fn step(&mut self, i: &Input, w: &World, ev: &mut Vec<SimEvent>) {
        self.yaw = if i.yaw.is_finite() { i.yaw } else { 0.0 };
        self.pitch = if i.pitch.is_finite() { i.pitch.clamp(-1.54, 1.54) } else { 0.0 };
        self.movement(i, w, ev);
        self.weapons(i, ev);
    }

    fn movement(&mut self, i: &Input, w: &World, ev: &mut Vec<SimEvent>) {
        let stats = self.weapon().stats();
        // yuko: tumayo lang kung may espasyo
        let want = i.has(btn::CROUCH);
        let old = self.crouch;
        self.crouch = (self.crouch + if want { DT / 0.14 } else { -DT / 0.14 }).clamp(0.0, 1.0);
        if self.crouch < old {
            let (min, max) = self.bounds();
            if w.overlaps(min + Vec3::Y * 0.05, max) {
                self.crouch = old;
            }
        }

        let (sy, cy) = self.yaw.sin_cos();
        let f = Vec3::new(-sy, 0.0, -cy);
        let r = Vec3::new(cy, 0.0, -sy);
        let ax = |a, b| i.has(a) as i32 as f32 - i.has(b) as i32 as f32;
        let wish = (f * ax(btn::FWD, btn::BACK) + r * ax(btn::RIGHT, btn::LEFT)).normalize_or_zero();
        let mut speed = RUN * stats.move_mult;
        if i.has(btn::BACK) {
            speed *= 0.85;
        }
        if i.has(btn::WALK) {
            speed *= 0.5;
        }
        speed *= 1.0 - 0.55 * self.crouch;
        speed *= 1.0 - 0.4 * self.aim;

        let target = wish * speed;
        let rate = match (self.grounded, wish == Vec3::ZERO) {
            (true, true) => 11.0,
            (true, false) => 13.0,
            (false, _) => 1.6,
        };
        let k = 1.0 - (-rate * DT).exp();
        self.vel.x += (target.x - self.vel.x) * k;
        self.vel.z += (target.z - self.vel.z) * k;

        if self.grounded && i.has(btn::JUMP) && self.crouch < 0.5 {
            self.vel.y = JUMP_V;
            self.grounded = false;
            ev.push(SimEvent::Jump);
        }
        self.vel.y -= GRAVITY * DT;

        let (mut min, mut max) = self.bounds();
        let start = (min, max);
        let d = self.vel * DT;
        let hx = move_axis(w, &mut min, &mut max, 0, d.x);
        let hz = move_axis(w, &mut min, &mut max, 2, d.z);
        if (hx || hz) && self.grounded {
            // subukang umakyat ng baitang
            let (mut m2, mut x2) = start;
            move_axis(w, &mut m2, &mut x2, 1, STEP_UP);
            let up = m2.y - start.0.y;
            move_axis(w, &mut m2, &mut x2, 0, d.x);
            move_axis(w, &mut m2, &mut x2, 2, d.z);
            let landed = move_axis(w, &mut m2, &mut x2, 1, -up);
            let dist = |m: Vec3| (m.x - start.0.x).powi(2) + (m.z - start.0.z).powi(2);
            if landed && dist(m2) > dist(min) + 1e-7 {
                (min, max) = (m2, x2);
            }
        }
        if min.x == start.0.x && hx {
            self.vel.x = 0.0;
        }
        if min.z == start.0.z && hz {
            self.vel.z = 0.0;
        }
        let was = self.grounded;
        // kapag pababa ng hagdan, dumikit sa lupa
        let down = if was && self.vel.y <= 0.0 { d.y.min(-0.32) } else { d.y };
        let before = (min, max);
        let hy = move_axis(w, &mut min, &mut max, 1, down);
        if was && !hy && self.vel.y <= 0.0 {
            (min, max) = before;
            move_axis(w, &mut min, &mut max, 1, d.y);
        }
        let fall = self.vel.y;
        self.grounded = hy && fall <= 0.0;
        if hy {
            self.vel.y = 0.0;
        }
        if self.grounded && !was {
            ev.push(SimEvent::Land(-fall));
        }
        self.pos = Vec3::new((min.x + max.x) * 0.5, min.y, (min.z + max.z) * 0.5);
    }

    fn bounds(&self) -> (Vec3, Vec3) {
        (self.pos - Vec3::new(RADIUS, 0.0, RADIUS), self.pos + Vec3::new(RADIUS, self.height(), RADIUS))
    }

    fn weapons(&mut self, i: &Input, ev: &mut Vec<SimEvent>) {
        self.cooldown = (self.cooldown - DT).max(0.0);
        self.streak = (self.streak - DT * 9.0).max(0.0);
        self.bloom = (self.bloom - DT * 5.0).max(0.0);
        let decay = (-9.0 * DT).exp();
        if self.cooldown < 0.02 || self.streak < 0.5 {
            self.punch = self.punch.map(|p| p * decay);
        }

        let s = self.slot as usize & 3;
        if i.slot < 4 && i.slot != self.slot && !(i.slot == 3 && self.ammo[3] + self.reserve[3] == 0) {
            self.slot = i.slot;
            self.reload = 0.0;
            self.aim = 0.0;
            self.bloom = 0.0;
            self.cooldown = self.weapon().stats().draw;
            self.trigger = true;
            ev.push(SimEvent::Draw);
            return;
        }
        let id = self.weapon();
        let st = id.stats();

        let aiming = i.has(btn::AIM) && self.reload == 0.0 && st.aim_fov < 1.0 && !(id == WeaponId::Lr7 && self.cooldown > 0.1);
        self.aim = (self.aim + if aiming { DT / 0.16 } else { -DT / 0.12 }).clamp(0.0, 1.0);

        if self.reload > 0.0 {
            self.reload = (self.reload - DT).max(0.0);
            if self.reload == 0.0 {
                let take = (st.mag - self.ammo[s]).min(self.reserve[s]);
                self.ammo[s] += take;
                self.reserve[s] -= take;
            }
            self.trigger = i.has(btn::FIRE);
            return;
        }
        let can_reload = st.mag > 0 && self.ammo[s] < st.mag && self.reserve[s] > 0 && self.cooldown == 0.0;
        if can_reload && (i.has(btn::RELOAD) || self.ammo[s] == 0) {
            self.reload = st.reload;
            ev.push(SimEvent::Reload);
            return;
        }

        let pressed = i.has(btn::FIRE);
        let fire = pressed && (st.auto || !self.trigger);
        self.trigger = pressed;
        if !fire || self.cooldown > 0.0 {
            return;
        }
        if st.mag > 0 && self.ammo[s] == 0 {
            self.cooldown = 0.3;
            ev.push(SimEvent::DryFire);
            return;
        }
        self.cooldown = 60.0 / st.rpm;
        self.shots = self.shots.wrapping_add(1);
        let origin = self.eye();
        if id == WeaponId::Frag {
            self.ammo[s] -= 1;
            let dir = (look_dir(self.yaw, self.pitch) + Vec3::Y * 0.12).normalize();
            ev.push(SimEvent::Throw { origin: origin + dir * 0.3, vel: dir * 15.0 + self.vel * 0.5 });
            return;
        }
        if st.mag > 0 {
            self.ammo[s] -= 1;
        }
        let spread = self.spread_deg().to_radians();
        let a = hash(self.shots * 2) * std::f32::consts::TAU;
        let m = hash(self.shots * 2 + 1).sqrt() * spread;
        let yaw = self.yaw + self.punch[1] + a.cos() * m;
        let pitch = self.pitch + self.punch[0] + a.sin() * m;
        ev.push(SimEvent::Fire { weapon: id, origin, dir: look_dir(yaw, pitch) });

        self.bloom = (self.bloom + st.spread[2]).min(st.spread[3]);
        // unang ilang putok paakyat, tapos lumilihis pakaliwa't kanan
        let n = self.streak;
        let side = (n * 0.55).sin() * (n / 4.0).min(1.6);
        let up = if n < 9.0 { 1.0 } else { 0.35 };
        let ease = 1.0 - 0.25 * self.crouch - 0.15 * self.aim;
        self.punch[0] = (self.punch[0] + (st.recoil.0 * up * ease).to_radians()).min(0.2);
        self.punch[1] += (st.recoil.1 * side * ease).to_radians();
        self.streak += 1.0 + self.cooldown * 9.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub pos: Vec3,
    pub yaw: f32,
    pub crouch: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    Head,
    Body,
    Legs,
}

fn ray_capsule(o: Vec3, d: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    // pinakamalapit na punto ng ray sa segment, tapos sphere test doon
    let u = b - a;
    let w = o - a;
    let (uu, ud, uw, dw) = (u.dot(u), u.dot(d), u.dot(w), d.dot(w));
    let den = uu - ud * ud;
    let s = if den.abs() < 1e-6 { 0.0 } else { ((uw - ud * dw) / den).clamp(0.0, 1.0) };
    let c = a + u * s;
    let oc = o - c;
    let bq = oc.dot(d);
    let disc = bq * bq - (oc.length_squared() - r * r);
    if disc < 0.0 {
        return None;
    }
    let t = -bq - disc.sqrt();
    (t >= 0.0).then_some(t)
}

pub fn hit_player(o: Vec3, d: Vec3, p: &Pose) -> Option<(f32, Part)> {
    let h = STAND_H + (CROUCH_H - STAND_H) * p.crouch;
    let y = |v: f32| p.pos + Vec3::Y * v;
    let fwd = look_dir(p.yaw, 0.0);
    let mut best: Option<(f32, Part)> = None;
    for (t, part) in [
        (ray_capsule(o, d, y(h - 0.17) + fwd * 0.03, y(h - 0.1) + fwd * 0.03, 0.135), Part::Head),
        (ray_capsule(o, d, y(h * 0.53), y(h - 0.46), 0.25), Part::Body),
        (ray_capsule(o, d, y(0.15), y(h * 0.45), 0.2), Part::Legs),
    ] {
        if let Some(t) = t
            && best.is_none_or(|b| t < b.0)
        {
            best = Some((t, part));
        }
    }
    best
}

pub struct Frag {
    pub pos: Vec3,
    pub vel: Vec3,
    pub fuse: f32,
}
impl Frag {
    pub fn step(&mut self, w: &World) -> Option<Surface> {
        self.fuse -= DT;
        self.vel.y -= 14.0 * DT;
        let len = self.vel.length() * DT;
        if len < 1e-5 {
            return None;
        }
        let dir = self.vel.normalize();
        if let Some(h) = w.raycast(self.pos, dir, len + 0.06, false) {
            self.pos += dir * (h.t - 0.06).max(0.0);
            let vn = self.vel.dot(h.normal);
            self.vel = (self.vel - h.normal * vn * 1.4) * if h.normal.y > 0.5 { 0.7 } else { 0.85 };
            if self.vel.length() < 0.6 {
                self.vel = Vec3::ZERO;
            }
            return (vn < -1.5).then_some(h.surface);
        }
        self.pos += dir * len;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(p: &mut PlayerSim, w: &World, b: u16, n: usize) -> Vec<SimEvent> {
        let mut e = vec![];
        for _ in 0..n {
            let i = Input { buttons: b, slot: 255, yaw: p.yaw, pitch: p.pitch, ..Default::default() };
            p.step(&i, w, &mut e);
        }
        e
    }
    #[test]
    fn spawns_are_free_and_walls_hold() {
        let w = World::bodega();
        for t in [Team::Alpha, Team::Bravo] {
            for s in &w.spawns[t.index()] {
                for k in 0..16 {
                    let mut p = PlayerSim::spawn(*s, t, WeaponId::Ar4);
                    let (a, b) = p.bounds();
                    assert!(!w.overlaps(a, b), "spawn {s} blocked");
                    p.yaw = k as f32 * 0.39;
                    run(&mut p, &w, btn::FWD | if k % 2 == 0 { btn::JUMP } else { 0 }, 1500);
                    let (a, b) = p.bounds();
                    assert!(!w.overlaps(a, b), "stuck in a wall at {}", p.pos);
                    assert!(p.pos.x.abs() < 32.0 && p.pos.z.abs() < 24.0 && p.pos.y > -0.1, "escaped {}", p.pos);
                }
            }
        }
    }
    #[test]
    fn climbs_stairs_to_catwalk() {
        let w = World::bodega();
        let mut p = PlayerSim::spawn(Vec3::new(-9.6, 0.0, -6.8), Team::Alpha, WeaponId::Ar4);
        let mut top: f32 = 0.0;
        for _ in 0..150 {
            run(&mut p, &w, btn::FWD, 1);
            top = top.max(p.pos.y);
        }
        assert!(top > 2.9, "only reached {top} at {}", p.pos);
    }
    #[test]
    fn mag_empties_then_reloads() {
        let w = World::bodega();
        let mut p = PlayerSim::spawn(w.spawns[0][0], Team::Alpha, WeaponId::Ar4);
        run(&mut p, &w, 0, 30);
        let e = run(&mut p, &w, btn::FIRE, 200);
        let shots = e.iter().filter(|e| matches!(e, SimEvent::Fire { .. })).count();
        assert_eq!(shots, 30);
        run(&mut p, &w, 0, 160);
        assert_eq!((p.ammo[0], p.reserve[0]), (30, 60));
    }
    #[test]
    fn hitboxes() {
        let p = Pose { pos: Vec3::ZERO, yaw: 0.0, crouch: 0.0 };
        let hit = |y: f32, x: f32| hit_player(Vec3::new(x, y, 10.0), Vec3::NEG_Z, &p).map(|h| h.1);
        assert_eq!(hit(1.68, 0.0), Some(Part::Head));
        assert_eq!(hit(1.2, 0.0), Some(Part::Body));
        assert_eq!(hit(0.4, 0.0), Some(Part::Legs));
        assert_eq!(hit(1.2, 0.5), None);
        assert_eq!(hit(2.0, 0.0), None);
    }
}
