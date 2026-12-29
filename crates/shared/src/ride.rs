//! Jeepney at tricycle: takbo, banggaan at mga upuan. Kapareho ng sukat sa tools/sasakyan/hugis.py.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Ride {
    Jeep,
    Trike,
    Motor,
    /// Touch 150.
    Scoot,
    /// Ebike na apat ang gulong.
    Ebike,
    /// Tanke: nasa kampo, o hulog ng eroplano.
    Tank,
}
/// Pinakamaraming upuan, at ang unang upuan ng nakasabit sa likod ng jeep.
pub const SEATS: usize = 10;
pub const HANG: u8 = 8;

pub struct RideStats {
    pub name: &'static str,
    pub file: &'static str,
    /// Mga bilog na bumabangga: (kanan, pasulong), at radius ng bawat isa.
    pub hull: &'static [(f32, f32)],
    pub radius: f32,
    pub tall: f32,
    /// Mga gulong: (kanan, pasulong, radius). Lumiliko ang unang `steers`.
    pub wheels: &'static [(f32, f32, f32)],
    pub steers: usize,
    pub base: f32,
    pub top: f32,
    pub accel: f32,
    pub turn: f32,
    pub hp: f32,
    /// Bilang ng pinturang mapagpipilian.
    pub paints: u8,
    /// Upuan: (kanan, taas ng kutson, pasulong, saan nakaharap). Ang una ang driver.
    pub seats: &'static [(f32, f32, f32, f32)],
    /// Mga bahaging humaharang sa bala: min at max (kanan, taas, pasulong).
    pub plates: &'static [([f32; 3], [f32; 3])],
}

impl Ride {
    pub fn stats(self) -> &'static RideStats {
        const Q: f32 = std::f32::consts::FRAC_PI_2;
        match self {
            Ride::Jeep => &RideStats {
                name: "JEEPNEY", file: "jeep", hull: &[(0.0, -2.45), (0.0, -0.95), (0.0, 0.55), (0.0, 1.95)], radius: 1.0, tall: 2.35,
                wheels: &[(-0.86, 1.95, 0.38), (0.86, 1.95, 0.38), (-0.88, -1.75, 0.38), (0.88, -1.75, 0.38)], steers: 2, paints: 10, base: 3.7, top: 21.0, accel: 4.6, turn: 0.60, hp: 1800.0,
                seats: &[(-0.47, 0.98, 0.38, 0.0), (0.47, 0.98, 0.38, 0.0), (0.74, 1.08, -0.85, Q), (-0.74, 1.08, -0.85, -Q), (0.74, 1.08, -1.6, Q), (-0.74, 1.08, -1.6, -Q), (0.74, 1.08, -2.35, Q), (-0.74, 1.08, -2.35, -Q),
                    // nakasabit sa estribo sa likod, kabilaan; taas ng tinatapakan ang nakasulat
                    (0.62, 0.44, -3.80, 0.0), (-0.62, 0.44, -3.80, 0.0)],
                plates: &[([-1.0, 0.42, -3.35], [1.0, 1.28, 1.3]), ([-0.95, 0.42, 1.3], [0.95, 1.22, 3.0]), ([-1.02, 1.9, -3.4], [1.02, 2.3, 1.6])],
            },
            Ride::Trike => &RideStats {
                name: "TRICYCLE", file: "trike", hull: &[(0.55, -0.55), (0.55, 0.25), (-0.60, 0.55), (-0.60, -0.45)], radius: 0.52, tall: 1.85,
                wheels: &[(-0.60, 0.88, 0.29), (-0.60, -0.62, 0.29), (1.12, -0.38, 0.29)], steers: 1, paints: 6, base: 1.5, top: 16.0, accel: 5.2, turn: 0.62, hp: 900.0,
                seats: &[(-0.60, 0.88, -0.18, 0.0), (-0.60, 0.90, -0.62, 0.0), (0.30, 0.76, -0.66, 0.0), (0.74, 0.76, -0.66, 0.0)],
                plates: &[([0.0, 0.36, -1.0], [1.04, 0.80, 0.76]), ([0.0, 0.8, -1.04], [1.04, 1.6, -0.95]), ([-0.72, 0.3, -0.5], [-0.48, 0.95, 0.5]), ([0.0, 1.62, -1.1], [1.06, 1.74, 0.56])],
            },
            Ride::Motor => &RideStats {
                name: "RIDER 150", file: "motor", hull: &[(0.0, 0.42), (0.0, -0.42)], radius: 0.36, tall: 1.2,
                wheels: &[(0.0, 0.64, 0.29), (0.0, -0.62, 0.29)], steers: 1, paints: 8, base: 1.26, top: 30.0, accel: 7.2, turn: 0.56, hp: 480.0,
                seats: &[(0.0, 0.79, -0.16, 0.0), (0.0, 0.84, -0.55, 0.0)],
                plates: &[([-0.14, 0.25, -0.35], [0.14, 0.78, 0.42]), ([-0.06, 0.05, 0.40], [0.06, 0.58, 0.90]), ([-0.06, 0.05, -0.88], [0.06, 0.58, -0.38])],
            },
            Ride::Scoot => &RideStats {
                name: "TOUCH 150", file: "scoot", hull: &[(0.0, 0.42), (0.0, -0.42)], radius: 0.36, tall: 1.15,
                wheels: &[(0.0, 0.66, 0.265), (0.0, -0.62, 0.275)], steers: 1, paints: 5, base: 1.28, top: 27.5, accel: 7.8, turn: 0.60, hp: 480.0,
                seats: &[(0.0, 0.76, -0.22, 0.0), (0.0, 0.81, -0.62, 0.0)],
                plates: &[([-0.17, 0.20, -0.55], [0.17, 0.74, -0.02]), ([-0.20, 0.28, 0.18], [0.20, 0.95, 0.46]), ([-0.06, 0.03, 0.44], [0.06, 0.53, 0.92]), ([-0.06, 0.03, -0.90], [0.06, 0.55, -0.40])],
            },
            Ride::Ebike => &RideStats {
                name: "TROPA EV", file: "ebike", hull: &[(0.0, 0.78), (0.0, 0.0), (0.0, -0.78)], radius: 0.60, tall: 1.75,
                wheels: &[(-0.47, 0.86, 0.23), (0.47, 0.86, 0.23), (-0.47, -0.86, 0.23), (0.47, -0.86, 0.23)], steers: 2, paints: 5, base: 1.72, top: 13.5, accel: 5.6, turn: 0.62, hp: 760.0,
                seats: &[(-0.25, 0.80, 0.02, 0.0), (0.25, 0.80, 0.02, 0.0), (0.25, 0.80, -0.88, 0.0), (-0.25, 0.80, -0.88, 0.0)],
                plates: &[([-0.52, 0.26, 0.62], [0.52, 0.90, 1.22]), ([-0.52, 0.26, -1.22], [0.52, 0.72, -0.50]), ([-0.50, 0.24, -0.50], [0.50, 0.34, 0.62]), ([-0.50, 1.66, -1.24], [0.50, 1.76, 0.62])],
            },
            Ride::Tank => &RideStats {
                name: "TANKE KALABAW", file: "tank", hull: &[(-0.35, 1.75), (0.35, 1.75), (0.0, 0.0), (-0.35, -1.75), (0.35, -1.75)], radius: 1.15, tall: 2.5,
                wheels: &[(-1.18, 1.95, 0.34), (1.18, 1.95, 0.34), (-1.18, -1.95, 0.34), (1.18, -1.95, 0.34)], steers: 0, paints: 2, base: 3.6, top: 12.5, accel: 3.4, turn: 0.55, hp: 5600.0,
                // driver sa loob; ang mga kasama ay nakasakay sa likod, puwedeng bumaril
                seats: &[(0.0, 1.30, 0.40, 0.0), (0.95, 1.62, -1.95, -Q), (-0.95, 1.62, -1.95, Q), (0.0, 1.62, -2.35, Q * 2.0)],
                plates: &[([-1.55, 0.30, -2.85], [1.55, 1.48, 2.85]), ([-1.02, 1.48, -1.05], [1.02, 2.30, 1.25])],
            },
        }
    }
    /// Nakabaluti: hindi tinatablan ng bala, at nakatago ang driver.
    pub fn armor(self) -> bool {
        self == Ride::Tank
    }
    /// Dalawang gulong: humihilig sa liko, at natutumba ang sakay sa malakas na bangga.
    pub fn bike(self) -> bool {
        matches!(self, Ride::Motor | Ride::Scoot)
    }
}

/// Hangganan ng liko ng motor ayon sa bilis (radians), at kung gaano karami nito ang nakikitang hilig (mga 26 degrees).
pub const LEAN: f32 = 0.84;
pub const HILIG: f32 = 0.55;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Car {
    pub kind: Ride,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub speed: f32,
    pub steer: f32,
    pub vy: f32,
    pub brake: bool,
    /// Segundo bago makabomba ulit; sa tanke, bago makaputok ulit ang kanyon.
    pub rev: f32,
    /// Tanke: ikot ng turret mula sa harap ng katawan, at angat ng kanyon.
    pub turret: f32,
    pub gun: f32,
}
/// Gitna ng turret ng tanke (kanan, taas, pasulong); layo ng bisagra ng kanyon mula rito, at haba ng kanyon.
pub const TORE: Vec3 = Vec3::new(0.0, 1.88, 0.10);
pub const KANYON: (f32, f32) = (0.92, 3.05);
/// Dulo ng tambutso ng jeep: kanan, taas, pasulong.
pub const TAMBUTSO: Vec3 = Vec3::new(0.62, 0.222, -4.0);

/// Nakaupong player: aling sasakyan at upuan.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub car: u8,
    pub seat: u8,
}

impl Car {
    pub fn park(kind: Ride, x: f32, z: f32, yaw: f32, w: &World) -> Car {
        let mut c = Car { kind, pos: Vec3::new(x, w.height(x, z), z), yaw, pitch: 0.0, roll: 0.0, speed: 0.0, steer: 0.0, vy: 0.0, brake: false, rev: 0.0, turret: 0.0, gun: 0.0 };
        c.settle(w);
        c
    }
    fn flat(&self) -> (Vec3, Vec3) {
        let f = look_dir(self.yaw, 0.0);
        (Vec3::new(-f.z, 0.0, f.x), f)
    }
    /// Punto sa sasakyan (kanan, taas, pasulong) papunta sa mundo.
    pub fn at(&self, right: f32, up: f32, fwd: f32) -> Vec3 {
        self.pos + self.rot() * Vec3::new(right, up, -fwd)
    }
    /// Bunganga ng kanyon at direksyon nito.
    pub fn muzzle(&self) -> (Vec3, Vec3) {
        let q = self.rot() * glam::Quat::from_rotation_y(self.turret) * glam::Quat::from_rotation_x(self.gun);
        let pivot = self.at(TORE.x, TORE.y, TORE.z) + self.rot() * glam::Quat::from_rotation_y(self.turret) * Vec3::new(0.0, 0.0, -KANYON.0);
        (pivot + q * Vec3::new(0.0, 0.0, -KANYON.1), q * Vec3::NEG_Z)
    }
    pub fn rot(&self) -> glam::Quat {
        glam::Quat::from_euler(glam::EulerRot::YXZ, self.yaw, self.pitch, self.roll)
    }
    pub fn vel(&self) -> Vec3 {
        look_dir(self.yaw, 0.0) * self.speed + Vec3::Y * self.vy
    }
    /// Kinalalagyan ng player sa upuan (paa ng nakayukong katawan).
    pub fn seat(&self, i: u8) -> Vec3 {
        let s = self.kind.stats().seats;
        let (r, u, f, _) = s[(i as usize).min(s.len() - 1)];
        self.at(r, if i >= HANG { u } else { u - 0.42 }, f)
    }
    pub fn facing(&self, i: u8) -> f32 {
        let s = self.kind.stats().seats;
        self.yaw + s[(i as usize).min(s.len() - 1)].3
    }

    /// Taas at hilig ayon sa tinatapakan ng mga gulong. Ibinabalik ang taas ng lupa sa gitna.
    fn ground(&self, w: &World) -> (f32, f32, f32) {
        let s = self.kind.stats();
        let (r, f) = self.flat();
        let h = |x: f32, z: f32| w.floor(self.pos + r * x + f * z, 0.08, self.pos.y + 0.55 + z.abs() * 0.35).max(-1.1);
        let (mut front, mut rear, mut left, mut right) = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
        for (x, z, _) in s.wheels {
            let y = h(*x, *z);
            let a = if *z > 0.0 { &mut front } else { &mut rear };
            *a = (a.0 + y, a.1 + 1.0);
            let b = if *x < 0.0 { &mut left } else { &mut right };
            *b = (b.0 + y, b.1 + 1.0);
        }
        let m = |v: (f32, f32)| v.0 / v.1.max(1.0);
        let zf = s.wheels[0].1;
        let zr = s.wheels[s.wheels.len() - 1].1;
        let slope = (m(front) - m(rear)) / (zf - zr);
        let y = m(front) - slope * zf;
        let track = s.wheels[s.wheels.len() - 1].0 - s.wheels[0].0;
        let roll = if track.abs() < 0.1 {
            // dalawang gulong: humihilig sa liko; may side stand kapag nakahinto
            let lean = (self.speed * self.speed * self.steer.tan() / s.base / 9.8).atan().clamp(-LEAN, LEAN) * HILIG;
            if self.speed.abs() < 0.3 { 0.10 } else { lean }
        } else {
            ((m(right) - m(left)) / track.abs()).atan().clamp(-0.5, 0.5)
        };
        (y, slope.atan().clamp(-0.7, 0.7), roll)
    }
    fn settle(&mut self, w: &World) {
        let (y, p, r) = self.ground(w);
        (self.pos.y, self.pitch, self.roll) = (y, p, r);
    }

    /// Isang tick. `gas` at `wheel` ay -1..1. Ibinabalik ang lakas ng bangga (m/s).
    pub fn step(&mut self, gas: f32, wheel: f32, brake: bool, w: &World) -> f32 {
        let s = self.kind.stats();
        self.brake = brake || (gas < 0.0 && self.speed > 0.3);
        // manibela: mas maliit ang liko kapag mabilis
        let mut max = if self.kind == Ride::Tank { s.turn } else { s.turn / (1.0 + (self.speed / 9.0).powi(2)) };
        if s.wheels.len() == 2 {
            // motor: hanggang sa kaya ng hilig lang ang liko, kaya tugma ang banking sa bilis
            max = max.min((LEAN.tan() * 9.8 * s.base / self.speed.powi(2).max(1.0)).atan());
        }
        let want = wheel * max;
        let rate = 2.6 * DT;
        self.steer += (want - self.steer).clamp(-rate, rate);
        let (gy, gp, gr) = self.ground(w);
        let air = self.pos.y > gy + 0.12;
        if !air {
            let v = self.speed;
            let mut a = 0.0;
            if brake {
                a = -v.signum() * 13.0;
            } else if gas > 0.0 {
                a = if v < -0.3 { 12.0 } else { s.accel * gas * (1.0 - v / s.top).clamp(0.0, 1.0).powf(0.7) };
            } else if gas < 0.0 {
                a = if v > 0.3 { -11.0 } else { s.accel * 0.8 * gas * (1.0 + (v / 6.0).min(0.0)) };
            }
            a -= 9.8 * gp.sin() * if gas == 0.0 && v.abs() < 0.6 { 0.0 } else { 0.55 };
            let drag = 0.012 * v * v.abs() / 3.0 + if gas == 0.0 { 1.4 * v.signum() * (v.abs() > 0.05) as i32 as f32 } else { 0.0 };
            // malalim na tubig
            let wet = if gy < -0.35 { v * 2.2 } else { 0.0 };
            let n = if brake && v.abs() < 0.3 { 0.0 } else { v + (a - drag - wet) * DT };
            self.speed = if (brake || gas == 0.0) && n * v < 0.0 { 0.0 } else { n };
            if self.speed.abs() < 0.04 && gas == 0.0 {
                self.speed = 0.0;
            }
            if self.kind == Ride::Tank {
                // uod: umiikot kahit nakahinto
                let rate = 0.72 - 0.25 * (v.abs() / s.top).min(1.0);
                self.yaw += self.steer / s.turn * rate * if v < -0.5 { -1.0 } else { 1.0 } * DT;
            } else {
                self.yaw += self.speed * self.steer.tan() / s.base * DT;
            }
        }
        let (_, f) = self.flat();
        self.pos += f * self.speed * DT;
        let e = MAP * 0.48;
        (self.pos.x, self.pos.z) = (self.pos.x.clamp(-e, e), self.pos.z.clamp(-e, e));
        // bangga sa mga gusali at puno
        let mut hit = 0.0f32;
        for _ in 0..2 {
            let (r, f) = self.flat();
            let mut push = Vec2::ZERO;
            for (x, z) in s.hull {
                let c = self.pos + r * *x + f * *z;
                let y = self.pos.y + z * self.pitch.sin();
                let p = w.push(c, s.radius, y + 0.56, y + s.tall);
                if p.length_squared() > push.length_squared() {
                    push = p;
                }
            }
            if push == Vec2::ZERO {
                break;
            }
            let n = Vec3::new(push.x, 0.0, push.y);
            self.pos += n;
            let n = n.normalize_or_zero();
            let into = -(f * self.speed).dot(n);
            if into > 0.0 {
                hit = hit.max(into);
                self.speed += (n * into * 1.15).dot(f);
            }
        }
        let (gy, gp, gr2) = self.ground(w);
        let _ = gr;
        if gy - self.pos.y > 0.5 {
            // masyadong mataas na baitang o tarik
            hit = hit.max(self.speed.abs() * 0.5);
            self.pos -= f * self.speed * DT;
            self.speed *= -0.15;
        } else if self.pos.y > gy + 0.12 {
            self.vy -= 14.0 * DT;
            self.pos.y = (self.pos.y + self.vy * DT).max(gy);
        } else {
            if self.vy < -7.0 {
                hit = hit.max(-self.vy * 0.8);
            }
            self.vy = 0.0;
            let k = if gy > self.pos.y { 0.45 } else { 0.35 };
            self.pos.y += (gy - self.pos.y) * k;
        }
        if self.pos.y <= gy + 0.12 {
            self.pitch += (gp - self.pitch) * 0.22;
            self.roll += (gr2 - self.roll) * if s.wheels.len() == 2 { 0.13 } else { 0.22 };
        }
        hit
    }

    /// Itulak palayo ang naglalakad para hindi tumagos sa sasakyan.
    pub fn bump(&self, p: Vec3, tall: f32) -> Option<Vec3> {
        let s = self.kind.stats();
        if (p - self.pos).length_squared() > 30.0 || p.y > self.pos.y + s.tall - 0.1 || p.y + tall < self.pos.y + 0.2 {
            return None;
        }
        let (r, f) = self.flat();
        let mut best = Vec3::ZERO;
        for (x, z) in s.hull {
            let c = self.pos + r * *x + f * *z;
            let d = (p - c).with_y(0.0);
            let gap = s.radius + RADIUS - d.length();
            if gap > best.length() {
                best = if d.length_squared() > 1e-6 { d.normalize() * gap } else { r * gap };
            }
        }
        (best != Vec3::ZERO).then_some(best)
    }
    /// Layo hanggang sa bakal ng sasakyan, kung tatamaan ng bala.
    pub fn ray(&self, o: Vec3, d: Vec3, limit: f32) -> Option<f32> {
        let c = self.pos + Vec3::Y - o;
        let along = c.dot(d);
        if along < -5.0 || along > limit + 5.0 || (c - d * along).length_squared() > 18.0 {
            return None;
        }
        let q = self.rot().inverse();
        let (o, d) = (q * (o - self.pos), q * d);
        let inv = d.recip();
        self.kind.stats().plates.iter().filter_map(|(a, b)| {
            let (lo, hi) = (Vec3::new(a[0], a[1], -b[2]), Vec3::new(b[0], b[1], -a[2]));
            let (t0, t1) = ((lo - o) * inv, (hi - o) * inv);
            let (n, x) = (t0.min(t1).max_element(), t0.max(t1).min_element());
            (n <= x && n > 0.0 && n < limit).then_some(n)
        }).min_by(f32::total_cmp)
    }
    /// Ligtas na lugar sa tabi para sa bumababa.
    pub fn exit(&self, seat: u8, w: &World) -> Option<Vec3> {
        let s = self.kind.stats();
        let first = s.seats[(seat as usize).min(s.seats.len() - 1)];
        let side = if first.0 < 0.0 { -1.0 } else { 1.0 };
        let wide = s.hull.iter().fold(0.0f32, |a, h| a.max(h.0.abs())) + s.radius + RADIUS + 0.12;
        let long = s.hull.iter().fold(0.0f32, |a, h| a.max(h.1.abs())) + s.radius + RADIUS + 0.12;
        let mut spots = vec![];
        for sd in [side, -side] {
            for z in [first.2, first.2 - 1.0, first.2 + 1.0, 0.0] {
                spots.push((sd * wide, z));
            }
        }
        spots.extend([(0.0, -long), (0.0, long), (wide, long), (-wide, -long)]);
        let (r, f) = self.flat();
        spots.into_iter().find_map(|(x, z)| {
            let p = self.pos + r * x + f * z;
            let p = p.with_y(w.floor(p, RADIUS, self.pos.y + 1.0).max(SWIM) + 0.02);
            let b = Vec3::new(RADIUS + 0.01, 0.0, RADIUS + 0.01);
            (!w.overlaps(p - b + Vec3::Y * 0.03, p + b + Vec3::Y * 1.75) && (p.y - self.pos.y).abs() < 1.6).then_some(p)
        })
    }
}

/// Ilayo ang naglalakad sa mga sasakyan. Pareho ang gamit ng client at server.
pub fn bump<'a>(p: &mut PlayerSim, cars: impl Iterator<Item = &'a Car>, w: &World) {
    if p.mode != Mode::Walk || p.vault.is_some() {
        return;
    }
    for c in cars {
        if let Some(d) = c.bump(p.pos, p.height()) {
            let (mut min, mut max) = p.bounds();
            move_axis(w, &mut min, &mut max, 0, d.x);
            move_axis(w, &mut min, &mut max, 2, d.z);
            p.pos = Vec3::new((min.x + max.x) * 0.5, p.pos.y, (min.z + max.z) * 0.5);
            let g = w.height(p.pos.x, p.pos.z).max(SWIM);
            p.pos.y = p.pos.y.max(g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drives_everywhere_without_sinking() {
        let w = World::isla();
        assert!(w.cars.len() > 30);
        for (n, (kind, at, yaw)) in w.cars.iter().enumerate() {
            let mut c = Car::park(*kind, at.x, at.z, *yaw, &w);
            let start = c.pos;
            let (mut far, mut top) = (0.0f32, 0.0f32);
            for t in 0..60 * 40 {
                let wheel = if t % 300 < 200 { 0.0 } else if (n + t / 300) % 2 == 0 { 1.0 } else { -1.0 };
                let gas = if t % 420 > 380 { -1.0 } else { 1.0 };
                c.step(gas, wheel, false, &w);
                assert!(c.pos.is_finite() && c.speed.abs() < 40.0);
                let g = w.height(c.pos.x, c.pos.z).max(-1.1);
                assert!(c.pos.y > g - 1.0, "lumubog {:?} {:?} lupa {g}", kind, c.pos);
                far = far.max(c.pos.distance(start));
                top = top.max(c.speed);
            }
            assert!(far > if kind.armor() { 9.0 } else { 15.0 }, "#{n} {kind:?} sa {start} hindi umandar: {far} m, {top} m/s");
        }
    }
    #[test]
    fn stops_brakes_and_blocks_bullets() {
        let w = World::isla();
        let (k, at, yaw) = w.cars[0];
        let mut c = Car::park(k, at.x, at.z, yaw, &w);
        for _ in 0..240 {
            c.step(1.0, 0.0, false, &w);
        }
        for _ in 0..200 {
            c.step(0.0, 0.0, true, &w);
        }
        assert_eq!(c.speed, 0.0);
        let side = c.at(6.0, 0.8, 0.0);
        let d = (c.at(0.0, 0.8, 0.0) - side).normalize();
        assert!(c.ray(side, d, 50.0).is_some());
        assert!(c.exit(0, &w).is_some());
    }
    #[test]
    fn bikes_lean_into_turns() {
        let w = World::isla();
        for kind in [Ride::Motor, Ride::Scoot] {
            for wheel in [1.0f32, -1.0] {
                // subukan sa mga paradahan hanggang makahanap ng bukas na lugar
                let (mut most, mut turned) = (0.0f32, 0.0f32);
                let mut c = Car::park(kind, 0.0, 0.0, 0.0, &w);
                for (_, at, yaw) in &w.cars {
                    c = Car::park(kind, at.x, at.z, *yaw, &w);
                    c.speed = 13.0;
                    let clear = (0..45).all(|_| c.step(1.0, wheel, false, &w) == 0.0);
                    if clear && c.speed > 12.0 {
                        (most, turned) = (c.roll, c.yaw - yaw);
                        break;
                    }
                }
                println!("{kind:?} manibela {wheel}: hilig {:.0} degrees, liko {:.0} degrees", most.to_degrees(), turned.to_degrees());
                // positibong roll = nakahilig sa kaliwa; positibong yaw = pakaliwa
                assert!(most * wheel > 0.25 && most.abs() < 0.50 && turned * wheel > 0.1, "{kind:?} {most} {turned}");
                let up = c.rot() * Vec3::Y;
                let (r, _) = c.flat();
                assert!(up.dot(r) * wheel < 0.0, "papalabas ang hilig");
            }
        }
    }
}
