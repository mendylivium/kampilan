//! FPV drone: isinusuot ng piloto ang goggles, at ang mga pindot niya ay napupunta sa drone habang nakaluhod ang katawan niya.
//! Kapag nawala ang piloto, signal o baterya: namamatay ang motor at bumabagsak ito nang dala pa ang bilis.
use crate::*;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Segundo ng pagsuot ng goggles bago lumipad.
pub const SUOT: f32 = 1.4;
/// Segundo ng baterya, at layo (m) kung saan nauubos ang signal.
pub const BATERYA: f32 = 80.0;
pub const ABOT: f32 = 430.0;
pub const MAX_DRONE: u8 = 2;
/// Laki ng bilog na bumabangga, at ng tinatamaan ng bala.
pub const DRONE_R: f32 = 0.17;
pub const DRONE_HIT: f32 = 0.34;
/// Banggang ganito kabilis (m/s) ay pumuputok ang dala nito.
pub const PITIK: f32 = 5.5;
/// Tulak ng motor (m/s2), dagdag ng Shift, at laban ng hangin.
const TULAK: f32 = 25.0;
const BUGSO: f32 = 1.45;
const HANGIN: f32 = 0.80;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Drone {
    pub id: u8,
    pub pos: Vec3,
    pub vel: Vec3,
    /// Tinitingnan ng camera, at hilig ng katawan (positibo = pakaliwa).
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Segundo mula nang ilabas.
    pub t: f32,
    /// Lakas ng motor (0-1), para sa tunog.
    pub gas: f32,
    /// Signal papunta sa piloto (0-1).
    pub link: f32,
    pub dead: bool,
}
/// Ano ang nangyari sa drone sa tick na ito.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tama {
    Wala,
    /// Bumangga nang ganito kabilis.
    Bangga(f32),
    /// Nakahiga na sa lupa.
    Tigil,
}

impl Drone {
    /// Nasa lupa sa harap ng piloto. None kung walang lugar.
    pub fn ilabas(id: u8, p: &PlayerSim, w: &World) -> Option<Drone> {
        let f = look_dir(p.yaw, 0.0);
        let eye = p.pos + Vec3::Y * 0.7;
        [1.1f32, 0.7, 0.45].into_iter().find_map(|d| {
            let q = p.pos + f * d;
            let y = w.floor(q, 0.12, p.pos.y + 0.8).max(0.0);
            let at = q.with_y(y + DRONE_R);
            (w.line_of_sight(eye, at + Vec3::Y * 0.15) && !w.overlaps(at - Vec3::splat(0.14), at + Vec3::splat(0.14))).then_some(Drone { id, pos: at, vel: Vec3::ZERO, yaw: p.yaw, pitch: 0.0, roll: 0.0, t: 0.0, gas: 0.0, link: 1.0, dead: false })
        })
    }
    pub fn battery(&self) -> f32 {
        (1.0 - (self.t - SUOT).max(0.0) / BATERYA).clamp(0.0, 1.0)
    }
    /// Lipad habang may piloto.
    pub fn step(&mut self, i: &Input, pilot: Vec3, w: &World) -> Tama {
        self.t += DT;
        if self.t < SUOT {
            // umiikot na ang mga elisi habang isinusuot ang goggles
            self.gas = (self.t / SUOT * 0.4).min(0.4);
            return Tama::Wala;
        }
        let turn = {
            let t = std::f32::consts::TAU;
            let d = if i.yaw.is_finite() { i.yaw - self.yaw } else { 0.0 };
            let d = d - (d / t).round() * t;
            // mabilis pumihit pero hindi agad-agad
            let k = d * (1.0 - (-16.0 * DT).exp());
            self.yaw += k;
            k / DT
        };
        let want = if i.pitch.is_finite() { i.pitch.clamp(-1.45, 1.3) } else { 0.0 };
        self.pitch += (want - self.pitch) * (1.0 - (-16.0 * DT).exp());
        let ax = |a, b| i.has(a) as i32 as f32 - i.has(b) as i32 as f32;
        let look = look_dir(self.yaw, self.pitch);
        let side = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
        let (go, slip, lift) = (ax(btn::FWD, btn::BACK), ax(btn::RIGHT, btn::LEFT), ax(btn::JUMP, btn::CROUCH));
        let push = look * go * if go < 0.0 { 0.7 } else { 1.0 } + side * slip * 0.75 + Vec3::Y * lift * 0.75;
        let boost = if i.has(btn::SPRINT) && go > 0.0 { BUGSO } else { 1.0 };
        let idle = push == Vec3::ZERO;
        self.vel += push * TULAK * boost * DT;
        if go > 0.0 {
            // sumusunod ang lipad sa tinititigan: unti-unting nawawala ang dulas patagilid
            let slip = self.vel - look * self.vel.dot(look);
            self.vel -= slip * (1.0 - (-3.0 * DT).exp());
        }
        // walang pindot: kusang humihinto sa ere, pero may dulas
        self.vel *= (-(if idle { 1.35 } else { HANGIN }) * DT).exp();
        let lean = (-slip * 0.42 + turn * 0.17).clamp(-0.95, 0.95);
        self.roll += (lean - self.roll) * (1.0 - (-7.0 * DT).exp());
        let gas = (0.42 + 0.38 * push.length().min(1.4) * boost).min(1.0);
        self.gas += (gas - self.gas) * (1.0 - (-10.0 * DT).exp());
        // hangganan ng taas
        let top = w.height(self.pos.x, self.pos.z).max(0.0) + 170.0;
        if self.pos.y > top {
            self.vel.y = self.vel.y.min(0.0);
        }
        // signal: humihina sa layo at kapag may nakaharang
        let d = self.pos.distance(pilot);
        let open = if w.line_of_sight(pilot + Vec3::Y * 0.4, self.pos + Vec3::Y * 0.1) { 1.0 } else { 0.50 };
        let link = (1.0 - (d / ABOT).powi(2)).max(0.0) * if d < 14.0 { 1.0 } else { open };
        self.link += (link - self.link) * (1.0 - (-2.4 * DT).exp());
        if self.link < 0.05 || self.battery() <= 0.0 {
            self.dead = true;
        }
        self.glide(w)
    }
    /// Patay na ang motor: tuloy ang dating takbo, hinihila ng lupa, at umiikot.
    pub fn fall(&mut self, w: &World) -> Tama {
        self.dead = true;
        self.t += DT;
        self.gas = (self.gas - DT * 2.5).max(0.0);
        self.vel.y -= 9.8 * DT;
        self.vel *= (-0.10 * DT).exp();
        // mas mabilis ang takbo, mas mabilis ang ikot
        let spin = 2.5 + self.vel.length() * 0.22;
        let s = if self.id & 1 == 0 { 1.0 } else { -1.0 };
        self.roll += s * spin * DT;
        self.pitch -= spin * 0.45 * DT;
        self.yaw += s * spin * 0.7 * DT;
        self.glide(w)
    }
    /// Igalaw at ibangga sa mundo.
    fn glide(&mut self, w: &World) -> Tama {
        let v = self.vel.length();
        let sea = self.pos.y < 0.05;
        if sea {
            return Tama::Bangga(v.max(PITIK));
        }
        if v < 1e-3 {
            return Tama::Wala;
        }
        let d = self.vel / v;
        let far = v * DT;
        if let Some(h) = w.raycast(self.pos, d, far + DRONE_R, false) {
            let into = -self.vel.dot(h.normal);
            self.pos += d * (h.t - DRONE_R).clamp(0.0, far) + h.normal * 0.004;
            if into > PITIK {
                return Tama::Bangga(into);
            }
            // mahina lang: tumatalbog
            self.vel += h.normal * into.max(0.0) * 1.35;
            self.vel *= if self.dead { 0.55 } else { 0.85 };
            if self.dead && h.normal.y > 0.5 && self.vel.length() < 1.1 {
                self.vel = Vec3::ZERO;
                return Tama::Tigil;
            }
            return Tama::Wala;
        }
        self.pos += self.vel * DT;
        let floor = w.height(self.pos.x, self.pos.z);
        if self.pos.y < floor + DRONE_R {
            self.pos.y = floor + DRONE_R;
        }
        Tama::Wala
    }
    /// Tinamaan ba ng ray?
    pub fn ray(&self, o: Vec3, d: Vec3, limit: f32) -> Option<f32> {
        let t = (self.pos - o).dot(d).clamp(0.0, limit);
        ((o + d * t).distance(self.pos) < DRONE_HIT).then_some(t)
    }
    pub fn rot(&self) -> glam::Quat {
        glam::Quat::from_euler(glam::EulerRot::YXZ, self.yaw, self.pitch, self.roll)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fly(d: &mut Drone, w: &World, b: u16, pitch: f32, n: usize) -> Tama {
        let (yaw, pilot) = (d.yaw, Vec3::new(82.0, 12.0, 220.0));
        for _ in 0..n {
            let t = d.step(&Input { buttons: b, slot: 255, yaw, pitch, ..Default::default() }, pilot, w);
            if t != Tama::Wala { return t; }
        }
        Tama::Wala
    }
    #[test]
    fn flies_then_keeps_its_momentum_when_the_pilot_dies() {
        let w = World::isla();
        let mut p = PlayerSim::spawn(Vec3::new(82.0, w.height(82.0, 220.0), 220.0), Vec3::ZERO, Mode::Walk);
        p.yaw = 0.0;
        let mut d = Drone::ilabas(0, &p, &w).expect("lugar");
        let start = d.pos;
        fly(&mut d, &w, btn::FWD, 0.0, (SUOT / DT) as usize - 2);
        assert_eq!(d.pos, start, "hindi muna lumilipad habang isinusuot ang goggles");
        fly(&mut d, &w, btn::JUMP, 0.0, 150);
        assert!(d.pos.y > start.y + 15.0);
        fly(&mut d, &w, btn::FWD, 0.0, 120);
        let v = d.vel.length();
        println!("bilis {:.0} km/h, taas {:.0} m, signal {:.2}", v * 3.6, d.pos.y - start.y, d.link);
        assert!((20.0..34.0).contains(&v) && d.link > 0.7);
        // namatay ang piloto: hindi diretso ang bagsak
        let (at, dir) = (d.pos, d.vel.normalize());
        let mut hit = Tama::Wala;
        let mut n = 0;
        while hit == Tama::Wala && n < 900 { hit = d.fall(&w); n += 1; }
        let on = (d.pos - at).with_y(0.0);
        println!("bumagsak {:.0} m sa unahan makalipas ang {:.1} s: {hit:?}", on.dot(dir), n as f32 * DT);
        assert!(on.dot(dir) > 25.0 && matches!(hit, Tama::Bangga(v) if v > PITIK));
    }
    #[test]
    fn signal_and_battery_run_out() {
        let w = World::isla();
        let mut d = Drone { id: 1, pos: Vec3::new(82.0, 90.0, 220.0), vel: Vec3::ZERO, yaw: 0.0, pitch: 0.0, roll: 0.0, t: SUOT, gas: 0.5, link: 1.0, dead: false };
        fly(&mut d, &w, btn::FWD | btn::SPRINT, 0.0, 60 * 14);
        assert!(d.dead && d.pos.distance(Vec3::new(82.0, 12.0, 220.0)) > 380.0, "{d:?}");
        let mut d = Drone { id: 1, pos: Vec3::new(82.0, 90.0, 220.0), vel: Vec3::ZERO, yaw: 0.0, pitch: 0.0, roll: 0.0, t: SUOT, gas: 0.5, link: 1.0, dead: false };
        for _ in 0..(BATERYA / DT) as usize + 5 { fly(&mut d, &w, 0, 0.0, 1); }
        assert!(d.dead && d.battery() == 0.0 && d.link > 0.9);
    }
}
