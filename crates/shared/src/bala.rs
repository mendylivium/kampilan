//! Bala, rocket at bala ng mortar habang nasa hangin, at mga supply crate.
//! Pareho ang hakbang sa client at server kaya ang nakikita ay ang tinatamaan.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug)]
pub struct Bala {
    pub weapon: WeaponId,
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    /// Metro na nalakbay.
    pub far: f32,
}
/// Pinakamabilis ng rocket, at lakas ng tulak nito.
const ROCKET_TOP: f32 = 120.0;
const ROCKET_PUSH: f32 = 170.0;

impl Bala {
    pub fn new(weapon: WeaponId, pos: Vec3, dir: Vec3) -> Bala {
        Bala { weapon, pos, vel: dir * weapon.stats().speed, age: 0.0, far: 0.0 }
    }
    /// Isang tick. Ibinabalik ang simula, direksyon at haba ng nilipad.
    pub fn step(&mut self) -> (Vec3, Vec3, f32) {
        let s = self.weapon.stats();
        let v = self.vel.length();
        let mut a = -self.vel * v * s.drag - Vec3::Y * s.gravity;
        if self.weapon == WeaponId::Rpg && v < ROCKET_TOP {
            a += self.vel / v.max(1.0) * ROCKET_PUSH;
        }
        let d = self.vel * DT + a * (DT * DT * 0.5);
        let from = self.pos;
        self.vel += a * DT;
        self.pos += d;
        self.age += DT;
        let len = d.length();
        self.far += len;
        (from, d / len.max(1e-6), len)
    }
    /// Lampas na sa abot nito o sa hangganan ng mundo.
    pub fn spent(&self) -> bool {
        self.far > self.weapon.stats().range || self.age > 16.0 || self.pos.y < -30.0
    }
}

impl WeaponId {
    /// Segundo ng lipad at bagsak (m) ng bala sa layong ito, kapag pahalang ang putok.
    pub fn flight(self, dist: f32) -> (f32, f32) {
        let s = self.stats();
        if self == WeaponId::Rpg {
            let mut b = Bala::new(self, Vec3::ZERO, Vec3::NEG_Z);
            while b.far < dist && b.age < 9.0 {
                b.step();
            }
            return (b.age, -b.pos.y);
        }
        // pagbagal ayon sa layo: v = v0 e^(-kx)
        let t = if s.drag > 0.0 { ((s.drag * dist).exp() - 1.0) / (s.drag * s.speed) } else { dist / s.speed };
        (t, 0.5 * s.gravity * t * t * (1.0 - 0.33 * (s.drag * dist).min(1.0)))
    }
    /// Gaano dapat itaas ang dulo (radians) para tamaan ang ganitong layo.
    pub fn hold(self, dist: f32) -> f32 {
        if dist < 1.0 { 0.0 } else { (self.flight(dist).1 / dist).atan() }
    }
    /// Angat na nakatakda na sa tutukan.
    pub fn zeroed(self) -> f32 {
        self.hold(self.stats().zero)
    }
}

// ---- mortar ----

/// Pinakamalapit at pinakamalayong abot (m).
pub const MORTAR_R: (f32, f32) = (45.0, 385.0);
/// Layo ng tutok ayon sa tingin: pababa = malapit, pataas = malayo.
pub fn mortar_range(pitch: f32) -> f32 {
    MORTAR_R.0 + (MORTAR_R.1 - MORTAR_R.0) * ((pitch + 0.85) / 1.35).clamp(0.0, 1.0)
}
/// Kabaligtaran: tingin para sa layong ito.
pub fn mortar_pitch(range: f32) -> f32 {
    ((range - MORTAR_R.0) / (MORTAR_R.1 - MORTAR_R.0)).clamp(0.0, 1.0) * 1.35 - 0.85
}
/// Direksyon ng tubo para bumagsak sa layong ito (mataas na arko).
pub fn mortar_dir(yaw: f32, range: f32) -> Vec3 {
    let s = WeaponId::Mortar.stats();
    let k = (range * s.gravity / (s.speed * s.speed)).clamp(0.0, 1.0);
    look_dir(yaw, (std::f32::consts::PI - k.asin()) * 0.5)
}
/// Bunganga ng nakatayong mortar.
pub fn mortar_mouth(pos: Vec3, yaw: f32) -> Vec3 {
    pos + look_dir(yaw, 0.0) * 1.05 + Vec3::Y * 1.15
}
/// Saan babagsak at ilang segundo ang lipad. Mahahabang hakbang ng raycast para magaan.
pub fn mortar_lands(w: &World, pos: Vec3, yaw: f32, range: f32) -> (Vec3, f32) {
    let mut b = Bala::new(WeaponId::Mortar, mortar_mouth(pos, yaw), mortar_dir(yaw, range));
    let mut from = b.pos;
    for n in 1..=960 {
        b.step();
        if n % 8 == 0 {
            let d = b.pos - from;
            let len = d.length();
            if let Some(h) = w.raycast(from, d / len, len, true) {
                return (from + d / len * h.t, b.age);
            }
            from = b.pos;
        }
    }
    (b.pos, b.age)
}

// ---- supply crate ----

/// Kahon ng gamit: nakalapag na mula umpisa, o ibinabagsak ng eroplano.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Krate {
    /// Kung saan nakapatong o lalapag.
    pub pos: Vec3,
    pub yaw: f32,
    /// Hulog ng eroplano (malaki, may parachute).
    pub air: bool,
    /// Tick nang ibagsak.
    pub tick: u32,
    pub open: bool,
    /// Tanke ang nakasabit sa halip na kahon.
    pub tank: bool,
}
impl Krate {
    /// Kalahating sukat: lapad, taas, haba.
    pub fn half(&self) -> Vec3 {
        if self.tank { Vec3::new(1.45, 1.1, 2.7) } else if self.air { Vec3::new(0.80, 0.62, 0.62) } else { Vec3::new(0.62, 0.32, 0.34) }
    }
    /// Taas mula sa lalapagan sa oras na ito (tick).
    pub fn height(&self, now: f32) -> f32 {
        if !self.air {
            return 0.0;
        }
        let t = ((now - self.tick as f32) * DT).max(0.0);
        // saglit na bagsak bago sumalo ang parachute
        (PLANE_Y - 5.0 - self.pos.y - 10.0 * t - 16.0 * (1.0 - (-t).exp())).max(0.0)
    }
    pub fn landed(&self, now: f32) -> bool {
        self.height(now) <= 0.0
    }
    pub fn rot(&self) -> glam::Quat {
        glam::Quat::from_rotation_y(self.yaw)
    }
    /// Itulak palabas ang tumatama rito.
    pub fn push(&self, p: Vec3, tall: f32) -> Option<Vec3> {
        if self.tank {
            return None;
        }
        let h = self.half();
        if p.y > self.pos.y + h.y * 2.0 - 0.1 || p.y + tall < self.pos.y {
            return None;
        }
        let q = self.rot().inverse() * (p - self.pos).with_y(0.0);
        let (gx, gz) = (h.x + RADIUS - q.x.abs(), h.z + RADIUS - q.z.abs());
        if gx <= 0.0 || gz <= 0.0 {
            return None;
        }
        let v = if gx < gz { Vec3::X * gx * q.x.signum() } else { Vec3::Z * gz * q.z.signum() };
        Some(self.rot() * v)
    }
    pub fn ray(&self, o: Vec3, d: Vec3, limit: f32) -> Option<f32> {
        // ang tanke ay sasakyan na paglapag
        if self.tank {
            return None;
        }
        let h = self.half();
        let c = self.pos + Vec3::Y * h.y;
        if (c - o).length_squared() > (limit + 2.0).powi(2) {
            return None;
        }
        let q = self.rot().inverse();
        let (o, inv) = (q * (o - c), (q * d).recip());
        let (a, b) = ((-h - o) * inv, (h - o) * inv);
        let (n, x) = (a.min(b).max_element(), a.max(b).min_element());
        (n <= x && n > 0.0 && n < limit).then_some(n)
    }
}
/// Ilayo ang naglalakad sa mga nakalapag na crate.
pub fn bump_crates<'a>(p: &mut PlayerSim, crates: impl Iterator<Item = &'a Krate>, now: f32, w: &World) {
    if p.mode != Mode::Walk || p.vault.is_some() {
        return;
    }
    let at = p.pos;
    for c in crates.filter(|c| (c.pos - at).length_squared() < 6.0 && c.landed(now)) {
        if let Some(d) = c.push(p.pos, p.height()) {
            let (mut min, mut max) = p.bounds();
            move_axis(w, &mut min, &mut max, 0, d.x);
            move_axis(w, &mut min, &mut max, 2, d.z);
            p.pos = Vec3::new((min.x + max.x) * 0.5, p.pos.y, (min.z + max.z) * 0.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fly(w: WeaponId, dir: Vec3, far: f32) -> Bala {
        let mut b = Bala::new(w, Vec3::ZERO, dir);
        while b.pos.with_y(0.0).length() < far && b.age < 12.0 {
            b.step();
        }
        b
    }
    #[test]
    fn bullets_take_time_and_drop() {
        for w in WeaponId::ALL.into_iter().filter(|w| w.stats().ammo.is_some() && *w != WeaponId::Mortar && *w != WeaponId::Vk12) {
            for far in [50.0, 100.0, 200.0, 300.0] {
                // itutok ayon sa kuwenta ng tutukan: dapat tumama sa taas ng mata
                let b = fly(w, look_dir(0.0, w.hold(far)), far);
                let (t, _) = w.flight(far);
                assert!((b.age - t).abs() < 0.05 + t * 0.03, "{w:?} {far} m: {} vs {t}", b.age);
                assert!(b.pos.y.abs() < 0.10 + far * 0.002, "{w:?} {far} m: mali ng {} m", b.pos.y);
            }
        }
        let (t, drop) = WeaponId::Lr7.flight(300.0);
        println!("LR-7 sa 300 m: {t:.2} s, bagsak {drop:.2} m");
        assert!(t > 0.4 && t < 0.7 && drop > 0.8 && drop < 2.5);
        assert!(WeaponId::Lr7.flight(100.0).0 < 0.2);
    }
    #[test]
    fn mortar_lands_where_it_points() {
        for r in [45.0, 90.0, 150.0, 250.0, 385.0] {
            let mut b = Bala::new(WeaponId::Mortar, Vec3::ZERO, mortar_dir(0.4, r));
            let mut top = 0.0f32;
            while b.pos.y >= 0.0 {
                b.step();
                top = top.max(b.pos.y);
            }
            let got = b.pos.with_y(0.0).length();
            println!("mortar {r} m -> {got:.1} m, {:.1} s, taas {top:.0} m", b.age);
            assert!((got - r).abs() < 2.5 && b.age > 4.0 && b.age < 11.0);
            assert!((mortar_range(mortar_pitch(r)) - r).abs() < 0.1);
        }
    }
    #[test]
    fn crate_falls_and_blocks() {
        let k = Krate { pos: Vec3::new(5.0, 3.0, 5.0), yaw: 0.7, air: true, tick: 100, open: false, tank: false };
        assert!(!k.landed(100.0) && k.height(100.0) > 300.0);
        let t = (100..).find(|t| k.landed(*t as f32)).unwrap() - 100;
        assert!(t > 60 * 20 && t < 60 * 40, "{t}");
        let p = k.pos + Vec3::new(0.3, 0.0, 0.2);
        let q = p + k.push(p, 1.8).unwrap();
        assert!(k.push(q + (q - k.pos) * 0.01, 1.8).is_none());
        assert!(k.ray(k.pos + Vec3::new(9.0, 0.6, 0.0), Vec3::NEG_X, 20.0).is_some());
        assert!(k.ray(k.pos + Vec3::new(9.0, 3.6, 0.0), Vec3::NEG_X, 20.0).is_none());
    }
}
