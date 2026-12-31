//! Jeepney at tricycle: takbo, banggaan at mga upuan. Kapareho ng sukat sa tools/sasakyan/hugis.py.
use crate::gusali::GUSALI;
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
    /// Backhoe at bulldozer: sa ginagawang kalsada lang.
    Hukay,
    Dozer,
    /// Double cab na pickup at truck na may bukas na kargahan.
    Pickup,
    Trak,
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
                name: "KALABAW TANK", file: "tank", hull: &[(-0.35, 1.75), (0.35, 1.75), (0.0, 0.0), (-0.35, -1.75), (0.35, -1.75)], radius: 1.15, tall: 2.5,
                wheels: &[(-1.18, 1.95, 0.34), (1.18, 1.95, 0.34), (-1.18, -1.95, 0.34), (1.18, -1.95, 0.34)], steers: 0, paints: 2, base: 3.6, top: 12.5, accel: 3.4, turn: 0.55, hp: 5600.0,
                // driver sa loob (siya rin ang sa turret), gunner na nakatayo sa hatch ng turret, at dalawang pasahero sa likod
                seats: &[(0.0, 1.30, 0.40, 0.0), (HATCH.x, HATCH.y, HATCH.z, 0.0), (0.95, 1.62, -1.95, -Q), (-0.95, 1.62, -1.95, Q)],
                plates: &[([-1.55, 0.30, -2.85], [1.55, 1.48, 2.85]), ([-1.02, 1.48, -1.05], [1.02, 2.30, 1.25])],
            },
            // unang plate: uod (hindi umiikot); ang iba ay sumasabay sa ikot ng katawan
            Ride::Hukay => &RideStats {
                name: "BACKHOE", file: "hukay", hull: &[(0.0, 0.55), (0.0, -0.55)], radius: 1.22, tall: 2.7,
                wheels: &[(-1.0, 1.15, 0.36), (1.0, 1.15, 0.36), (-1.0, -1.15, 0.36), (1.0, -1.15, 0.36)], steers: 0, paints: 2, base: 2.3, top: 6.5, accel: 2.6, turn: 0.55, hp: 3000.0,
                seats: &[(-0.75, 1.62, 0.28, 0.0)],
                plates: &[([-1.24, 0.05, -1.55], [1.24, 0.92, 1.55]), ([-1.2, 0.98, -1.95], [1.2, 1.95, -0.25]), ([0.35, 1.1, -0.25], [1.2, 1.55, 0.75]), ([-1.2, 1.0, -0.25], [-0.3, 1.45, 1.12])],
            },
            // unang plate: ang talim, na umaangat at bumababa
            Ride::Dozer => &RideStats {
                name: "BULLDOZER", file: "dozer", hull: &[(-0.72, 1.75), (0.72, 1.75), (0.0, 0.3), (0.0, -1.0)], radius: 1.02, tall: 2.7,
                wheels: &[(-1.0, 1.25, 0.40), (1.0, 1.25, 0.40), (-1.0, -1.25, 0.40), (1.0, -1.25, 0.40)], steers: 0, paints: 2, base: 2.5, top: 8.0, accel: 3.0, turn: 0.55, hp: 3800.0,
                seats: &[(0.0, 1.60, -0.55, 0.0), (1.0, 1.24, 0.20, -Q), (-1.0, 1.24, 0.20, Q)],
                plates: &[([-1.62, 0.05, 2.18], [1.62, 1.26, 2.52]), ([-0.58, 0.55, 0.05], [0.58, 1.72, 1.80]), ([-1.28, 0.05, -1.70], [1.28, 1.08, 1.70]), ([-0.85, 1.08, -1.65], [0.85, 1.75, -0.95])],
            },
            Ride::Pickup => &RideStats {
                name: "PICKUP 4x4", file: "pickup", hull: &[(0.0, 1.75), (0.0, 0.60), (0.0, -0.60), (0.0, -1.72)], radius: 0.92, tall: 1.80,
                wheels: &[(-0.79, 1.62, 0.39), (0.79, 1.62, 0.39), (-0.79, -1.55, 0.39), (0.79, -1.55, 0.39)], steers: 2, paints: 3, base: 3.17, top: 27.5, accel: 6.2, turn: 0.60, hp: 1700.0,
                seats: &[(-0.40, 0.82, 0.12, 0.0), (0.40, 0.82, 0.12, 0.0), (0.41, 0.84, -0.50, 0.0), (-0.41, 0.84, -0.50, 0.0),
                    // sa kargahan: nakaupo sa gilid, nakaharap sa gitna
                    (0.74, 1.20, -1.35, Q), (-0.74, 1.20, -1.35, -Q), (0.74, 1.20, -2.10, Q), (-0.74, 1.20, -2.10, -Q)],
                plates: &[([-0.92, 0.48, -0.86], [0.92, 1.15, 2.40]), ([-0.92, 0.55, -2.62], [-0.80, 1.20, -0.86]), ([0.80, 0.55, -2.62], [0.92, 1.20, -0.86]), ([-0.78, 0.66, -2.64], [0.78, 1.20, -2.54]), ([-0.72, 1.70, -0.80], [0.72, 1.80, 0.36])],
            },
            Ride::Trak => &RideStats {
                name: "TRUCK", file: "trak", hull: &[(0.0, 1.45), (0.0, 0.25), (0.0, -0.75), (0.0, -1.52)], radius: 0.98, tall: 2.12,
                wheels: &[(-0.80, 1.55, 0.38), (0.80, 1.55, 0.38), (-0.74, -1.45, 0.38), (0.74, -1.45, 0.38)], steers: 2, paints: 3, base: 3.0, top: 19.5, accel: 3.9, turn: 0.62, hp: 2300.0,
                seats: &[(-0.44, 1.20, 1.44, 0.0), (0.40, 1.20, 1.44, 0.0), (0.84, 1.40, 0.35, Q), (-0.84, 1.40, 0.35, -Q), (0.84, 1.40, -0.70, Q), (-0.84, 1.40, -0.70, -Q), (0.84, 1.40, -1.75, Q), (-0.84, 1.40, -1.75, -Q)],
                plates: &[([-0.95, 0.70, 1.00], [0.95, 1.32, 2.42]), ([-0.93, 1.98, 1.00], [0.93, 2.12, 2.05]), ([-1.0, 0.86, -2.52], [1.0, 0.98, 0.84]), ([-1.02, 0.97, -2.52], [-0.96, 1.37, 0.84]), ([0.96, 0.97, -2.52], [1.02, 1.37, 0.84]), ([-1.0, 0.97, -2.54], [1.0, 1.37, -2.46]), ([-0.98, 0.97, 0.78], [0.98, 1.50, 0.86])],
            },
        }
    }
    /// Gumagapang sa uod: umiikot kahit nakahinto, at hindi natutumba o nayuyupi.
    pub fn uod(self) -> bool {
        matches!(self, Ride::Tank | Ride::Hukay | Ride::Dozer)
    }
    /// Dinudurog ang nababangga.
    pub fn durog(self) -> bool {
        matches!(self, Ride::Tank | Ride::Dozer)
    }
    /// Nakaupo sa gilid ng bukas na kargahan?
    pub fn kargahan(self, seat: u8) -> bool {
        matches!((self, seat), (Ride::Pickup, 4..=7) | (Ride::Trak, 2..=7))
    }
    /// Nakabaluti: hindi tinatablan ng bala, at nakatago ang driver.
    pub fn armor(self) -> bool {
        self == Ride::Tank
    }
    /// Pinakamalakas na hatak pagilid (m/s2) bago umangat ang mga gulong; None kung hindi tumataob.
    pub fn taob(self) -> Option<f32> {
        Some(match self {
            Ride::Jeep => 10.0,
            Ride::Pickup => 13.0,
            Ride::Trak => 12.3,
            Ride::Trike => 21.5,
            Ride::Ebike => 17.0,
            _ => return None,
        })
    }
    /// Kaya bang daanan ang dingding ng gusali: pinakamababang bilis at nawawalang bahagi nito.
    pub fn lusob(self, pader: bool) -> Option<(f32, f32)> {
        match self {
            Ride::Tank | Ride::Hukay | Ride::Dozer => Some((0.0, 0.10)),
            Ride::Jeep | Ride::Pickup | Ride::Trak if pader => Some((6.0, 0.36)),
            _ => None,
        }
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
    /// Backhoe: ikot ng katawan, at ang braso (-1 nakabaon, 0 nakabitbit, 1 nakataas).
    /// Bulldozer: gustong lagay ng talim (0 o 1), at ang angat nito ngayon.
    pub turret: f32,
    pub gun: f32,
    /// Tanke: bilis ngayon ng ikot ng turret at ng angat ng kanyon (radians bawat segundo).
    pub tv: f32,
    pub gv: f32,
    /// Mga huling puno at bagay na nabangga at nasira nito; hindi na sagabal.
    pub lusot: [u16; 6],
    /// Pagtaob: anggulo sa haba ng sasakyan (0 = nakatayo sa gulong, 90 degrees = nakatagilid, 180 = nakabaligtad), at bilis nito.
    pub taob: f32,
    pub gulong: f32,
    /// Itinatayo ulit ng mga tao.
    pub tayo: bool,
}
/// Lampas dito ang anggulo ay hindi na makakaandar.
pub const TAGILID: f32 = 0.80;
/// Gitna ng turret ng tanke (kanan, taas, pasulong); layo ng bisagra ng kanyon mula rito, at haba ng kanyon.
pub const TORE: Vec3 = Vec3::new(0.0, 1.88, 0.10);
pub const KANYON: (f32, f32) = (0.92, 3.05);
/// Hatch ng gunner sa turret ng tanke (kanan, taas ng tinatapakan, pasulong), at ang upuan niya.
pub const HATCH: Vec3 = Vec3::new(0.40, 1.36, -0.12);
pub const GUNNER: u8 = 1;
/// Backhoe: gitna ng umiikot na katawan; bisagra ng braso mula rito (kanan, taas, pasulong); haba ng bisig, siko at pala.
pub const HUKAY: Vec3 = Vec3::new(0.0, 0.98, 0.0);
pub const BISIG: (Vec3, f32, f32, f32) = (Vec3::new(0.10, 0.62, 0.80), 3.0, 2.0, 0.95);
/// Tagal ng isang hampas ng pala.
pub const HAMPAS: f32 = 1.5;
/// Bulldozer: bisagra ng talim (taas, pasulong) at pinakamataas na angat nito (radians).
pub const TALIM: (f32, f32, f32) = (0.62, 0.20, 0.40);
/// Dulo ng tambutso ng jeep: kanan, taas, pasulong.
pub const TAMBUTSO: Vec3 = Vec3::new(0.62, 0.222, -4.0);

/// Nakaupong player: aling sasakyan at upuan.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub car: u8,
    pub seat: u8,
}

impl Car {
    /// Mga nasira mula noong `was`.
    pub fn nasira(&self, was: &Car) -> impl Iterator<Item = u16> + use<> {
        let (a, b) = (self.lusot, was.lusot);
        a.into_iter().filter(move |x| *x != crate::WALA && !b.contains(x))
    }
    pub fn park(kind: Ride, x: f32, z: f32, yaw: f32, w: &World) -> Car {
        let mut c = Car { kind, pos: Vec3::new(x, w.height(x, z), z), yaw, pitch: 0.0, roll: 0.0, speed: 0.0, steer: 0.0, vy: 0.0, brake: false, rev: 0.0, turret: 0.0, gun: 0.0, tv: 0.0, gv: 0.0, lusot: [crate::WALA; 6], taob: 0.0, gulong: 0.0, tayo: false };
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
    /// Ikot ng turret at angat ng kanyon para tumuro ang bunganga sa direksyong ito ng mundo, kahit nakahilig ang katawan.
    pub fn tutok(&self, dir: Vec3) -> (f32, f32) {
        let l = self.rot().inverse() * dir;
        ((-l.x).atan2(-l.z), l.y.clamp(-1.0, 1.0).asin())
    }
    /// Tinging (yaw, pitch) kailangan ng kanyon para tumama sa puntong ito, kasama na ang bagsak ng bala.
    pub fn asinta(&self, to: Vec3) -> (f32, f32) {
        let mid = self.at(TORE.x, TORE.y, TORE.z);
        let mut d = (to - mid).normalize_or(self.muzzle().1);
        for _ in 0..4 {
            let hinge = mid + self.rot() * glam::Quat::from_rotation_y(self.tutok(d).0) * Vec3::new(0.0, 0.0, -KANYON.0);
            let v = to - hinge;
            let drop = crate::WeaponId::Kanyon.flight((v.length() - KANYON.1).max(0.0)).1;
            d = (v + Vec3::Y * drop).normalize_or(d);
        }
        ((-d.x).atan2(-d.z), d.y.clamp(-1.0, 1.0).asin())
    }
    /// Backhoe: anggulo ng bisig, siko at pala mula sa pahalang, ayon sa `gun`.
    pub fn arm(&self) -> [f32; 3] {
        let g = self.gun.clamp(-1.0, 1.0);
        [(0.35, 0.80, 1.13), (-1.05, -1.35, -0.45), (-1.50, -2.75, -2.0)].map(|(lo, mid, hi): (f32, f32, f32)| mid + (hi - lo) * 0.5 * g + ((hi + lo) * 0.5 - mid) * g * g)
    }
    /// Backhoe: mga dugtungan ng braso (bisig, siko, pala, ngipin) mula sa gitna ng sasakyan, axes ng laro.
    pub fn joints(&self) -> [Vec3; 4] {
        let turn = glam::Quat::from_rotation_y(self.turret);
        let (b, l) = (BISIG.0, [BISIG.1, BISIG.2, BISIG.3]);
        let mut p = [Vec3::new(b.x, b.y, -b.z); 4];
        for (k, a) in self.arm().into_iter().enumerate() {
            p[k + 1] = p[k] + Vec3::new(0.0, a.sin(), -a.cos()) * l[k];
        }
        p.map(|p| Vec3::new(HUKAY.x, HUKAY.y, -HUKAY.z) + turn * p)
    }
    /// Kung saan tatama ang pala.
    pub fn scoop(&self) -> Vec3 {
        self.pos + self.rot() * self.joints()[3]
    }
    pub fn rot(&self) -> glam::Quat {
        glam::Quat::from_euler(glam::EulerRot::YXZ, self.yaw, self.pitch, self.roll + self.taob)
    }
    /// Nakatagilid o nakabaligtad na?
    pub fn nakataob(&self) -> bool {
        self.taob.abs() > TAGILID
    }
    /// Gaano kataas ang gitna ng ilalim mula sa lupa habang nakatagilid.
    fn angat(&self) -> f32 {
        if self.taob == 0.0 { return 0.0 }
        let s = self.kind.stats();
        let (sn, cs) = self.taob.sin_cos();
        let w = s.radius * 0.95;
        -[(-w, 0.0), (w, 0.0), (-w, s.tall), (w, s.tall)].into_iter().map(|(x, y)| x * sn + y * cs).fold(f32::MAX, f32::min)
    }
    /// Isang tick ng pagtaob. `a` = hatak pagilid (positibo = pakaliwa ang tumba). Ibinabalik ang lakas ng bagsak.
    fn tumba(&mut self, a: f32, air: bool) -> f32 {
        use std::f32::consts::{FRAC_PI_2, PI};
        let Some(limit) = self.kind.taob() else { return 0.0 };
        if self.tayo {
            let step = 2.3 * DT;
            self.gulong = 0.0;
            self.taob -= self.taob.clamp(-step, step);
            self.tayo = self.taob != 0.0;
            return 0.0;
        }
        if self.taob == 0.0 && self.gulong == 0.0 {
            if a.abs() <= limit { return 0.0 }
            self.gulong = a.signum() * 0.02;
        }
        let was = self.taob;
        let s = if was != 0.0 { was.signum() } else { self.gulong.signum() };
        let th = was.abs();
        let acc = if air {
            0.0
        } else if th < FRAC_PI_2 {
            // nakasandal sa mga gulong ng isang panig
            0.62 * (((a * s).max(0.0) - limit).max(-11.0) * th.cos() + 9.8 * th.sin())
        } else if th < PI {
            if th < 2.15 { -3.2 } else { 5.0 }
        } else if th < 1.5 * PI {
            if th < 3.7 { -3.0 } else { 3.0 }
        } else {
            4.0
        };
        // nakahiga na at walang galaw
        if self.gulong == 0.0 && [FRAC_PI_2, PI, 1.5 * PI].iter().any(|r| (th - r).abs() < 1e-3) { return 0.0 }
        self.gulong += s * acc * DT;
        self.taob += self.gulong * DT;
        let now = self.taob * s;
        if now <= 0.0 && self.gulong * s <= 0.0 {
            // bumalik sa apat na gulong
            let v = self.gulong.abs();
            (self.taob, self.gulong) = (0.0, 0.0);
            return if v > 1.0 { v * 1.2 } else { 0.0 };
        }
        for (r, need) in [(FRAC_PI_2, 3.3), (PI, 2.9), (1.5 * PI, 2.6)] {
            // tumama ang gilid o bubong: tuloy ang gulong kung malakas pa
            if (th < r) != (now < r) {
                let v = self.gulong.abs();
                if v < need || self.gulong * s < 0.0 { (self.taob, self.gulong) = (r * s, 0.0); } else { self.gulong *= 0.60; }
                return 3.2 + v * 1.7;
            }
        }
        if now >= 2.0 * PI { (self.taob, self.gulong) = (0.0, 0.0); return 5.0; }
        0.0
    }
    /// Tulak ng pagsabog mula sa puntong ito: tumataob at tumatalsik ang magagaan.
    pub fn tulak(&mut self, from: Vec3, lakas: f32) {
        if self.kind.taob().is_none() { return }
        let (r, _) = self.flat();
        let k = lakas * 1500.0 / self.kind.stats().hp.max(500.0);
        // ang sabog sa kaliwa ay nagtutumba pakanan
        let side = if (from - self.pos).dot(r) < 0.0 { -1.0 } else { 1.0 };
        self.gulong += side * (3.6 * k).min(5.5);
        self.vy += (3.2 * k).min(6.0);
        self.pos.y += 0.13;
    }
    pub fn vel(&self) -> Vec3 {
        look_dir(self.yaw, 0.0) * self.speed + Vec3::Y * self.vy
    }
    /// Kinalalagyan ng player sa upuan (paa ng nakayukong katawan).
    pub fn seat(&self, i: u8) -> Vec3 {
        let s = self.kind.stats().seats;
        let (mut r, u, mut f, _) = s[(i as usize).min(s.len() - 1)];
        if self.kind == Ride::Hukay {
            // sumasabay ang upuan sa ikot ng katawan
            let (sn, cs) = self.turret.sin_cos();
            (r, f) = (r * cs - f * sn, f * cs + r * sn);
        }
        if self.gunner(i) {
            // umiikot kasabay ng turret
            let (sn, cs) = self.turret.sin_cos();
            let z = f - TORE.z;
            return self.at(r * cs - z * sn, u, TORE.z + z * cs + r * sn);
        }
        self.at(r, if i >= HANG { u } else { u - 0.42 }, f)
    }
    /// Nasa machine gun sa ibabaw ng tanke?
    pub fn gunner(&self, seat: u8) -> bool {
        self.kind == Ride::Tank && seat == GUNNER
    }
    pub fn facing(&self, i: u8) -> f32 {
        let s = self.kind.stats().seats;
        self.yaw + s[(i as usize).min(s.len() - 1)].3 + if self.kind == Ride::Hukay { self.turret } else { 0.0 }
    }

    /// Taas at hilig ayon sa tinatapakan ng mga gulong. Ibinabalik ang taas ng lupa sa gitna.
    fn ground(&self, w: &World) -> (f32, f32, f32) {
        let s = self.kind.stats();
        let (r, f) = self.flat();
        let h = |x: f32, z: f32| w.floor_but(self.pos + r * x + f * z, 0.08, self.pos.y - self.angat() + 0.55 + z.abs() * 0.35, &self.lusot).max(-1.1);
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
        let down = self.nakataob() || self.tayo;
        let (gas, wheel, brake) = if down { (0.0, 0.0, false) } else { (gas, wheel, brake) };
        self.brake = brake || (gas < 0.0 && self.speed > 0.3);
        // manibela: mas maliit ang liko kapag mabilis
        let mut max = if self.kind.uod() { s.turn } else { s.turn / (1.0 + (self.speed / 9.0).powi(2)) };
        if s.wheels.len() == 2 {
            // motor: hanggang sa kaya ng hilig lang ang liko, kaya tugma ang banking sa bilis
            max = max.min((LEAN.tan() * 9.8 * s.base / self.speed.powi(2).max(1.0)).atan());
        }
        let want = wheel * max;
        let rate = 2.6 * DT;
        self.steer += (want - self.steer).clamp(-rate, rate);
        let (gy, gp, gr) = self.ground(w);
        let air = self.pos.y > gy + self.angat() + 0.12;
        if down {
            // kaskas sa lupa
            if !air { self.speed -= self.speed.clamp(-6.5 * DT, 6.5 * DT); }
        } else if !air {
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
            if self.kind.uod() {
                // uod: umiikot kahit nakahinto
                let rate = 0.72 - 0.25 * (v.abs() / s.top).min(1.0);
                self.yaw += self.steer / s.turn * rate * if v < -0.5 { -1.0 } else { 1.0 } * DT;
            } else {
                self.yaw += self.speed * self.steer.tan() / s.base * DT;
            }
        }
        let (r, f) = self.flat();
        let old = self.taob;
        let slam = self.tumba(if air { 0.0 } else { gr.sin() * 9.8 - self.speed * self.speed * self.steer.tan() / s.base }, air);
        // umiikot sa gilid na nakadikit, hindi sa gitna
        self.pos -= r * (self.taob - old) * s.radius * if self.taob.abs() < 1.57 { self.taob.sin().abs() } else { 0.9 };
        self.pos += f * self.speed * DT;
        let e = MAP * 0.48;
        (self.pos.x, self.pos.z) = (self.pos.x.clamp(-e, e), self.pos.z.clamp(-e, e));
        // bangga sa mga gusali at puno
        let mut hit = slam;
        for _ in 0..2 {
            let (r, f) = self.flat();
            let mut push = Vec2::ZERO;
            for (x, z) in s.hull {
                let c = self.pos + r * *x + f * *z;
                let y = self.pos.y - self.angat() + z * self.pitch.sin();
                let mut p;
                loop {
                    let mut who;
                    (p, who) = w.push_but(c, s.radius, y + 0.56, y + s.tall, &self.lusot);
                    if who == crate::WALA {
                        // mababang sahig ng kubo: aakyatin sana ng gulong, pero nadudurog din
                        who = w.push_but(c, s.radius, y + 0.12, y + 0.56, &self.lusot).1;
                    }
                    if who >= GUSALI && who != crate::WALA {
                        // dingding: lumulusot ang mabibigat; ang jeep ay sa pader lang. Ang server ang bumubutas.
                        let Some((_, less)) = self.kind.lusob(w.gusali[(who - GUSALI) as usize].pader).filter(|k| self.speed.abs() >= k.0 && (self.speed != 0.0 || self.steer != 0.0)) else { break };
                        self.lusot.rotate_right(1);
                        self.lusot[0] = who;
                        let lost = self.speed * less;
                        self.speed -= lost;
                        hit = hit.max(lost.abs() * 0.8);
                        continue;
                    }
                    // puno, kubo o bakod: nababali kung sapat ang bilis, at doon napupunta ang bahagi nito
                    let Some(m) = w.marupok.get(who as usize) else { break };
                    let Some((_, less)) = m.tibay.banggain(self.kind).filter(|k| self.speed.abs() >= k.0 && (self.speed != 0.0 || self.steer != 0.0)) else { break };
                    self.lusot.rotate_right(1);
                    self.lusot[0] = who;
                    let lost = self.speed * less;
                    self.speed -= lost;
                    hit = hit.max(lost.abs() * 0.8);
                }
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
                // pahilis na bangga sa bilis: tumataob papunta sa binangga
                let side = n.dot(self.flat().0);
                if into > 6.5 && side.abs() > 0.30 && self.kind.taob().is_some() {
                    self.gulong += side.signum() * ((into - 6.5) * 0.42).min(3.6);
                }
                self.speed += (n * into * 1.15).dot(f);
            }
        }
        let (gy, gp, gr2) = self.ground(w);
        let gy = gy + self.angat();
        if gy - self.pos.y > 0.5 + self.angat() {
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
        // backhoe: sukatin ang umiikot na katawan ayon sa sarili nitong harap
        let turn = glam::Quat::from_rotation_y(-self.turret);
        let (ot, dt) = (turn * o, turn * d);
        self.kind.stats().plates.iter().enumerate().filter_map(|(n, (a, b))| {
            let (mut lo, mut hi) = (Vec3::new(a[0], a[1], -b[2]), Vec3::new(b[0], b[1], -a[2]));
            let (mut o, mut inv) = (o, inv);
            if self.kind == Ride::Hukay && n > 0 {
                (o, inv) = (ot, dt.recip());
            } else if self.kind == Ride::Dozer && n == 0 {
                let up = (self.gun * TALIM.2).sin() * 2.1;
                (lo.y, hi.y) = (lo.y + up, hi.y + up);
            }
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
            assert!(far > if kind.uod() { 9.0 } else { 15.0 }, "#{n} {kind:?} sa {start} hindi umandar: {far} m, {top} m/s");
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

    #[test]
    fn hard_turns_roll_tall_vehicles_and_people_can_right_them() {
        let w = World::isla();
        // pinakabukas na lugar: ang mga paradahan
        for (kind, slow, fast) in [(Ride::Jeep, 11.0, 20.5), (Ride::Trak, 9.0, 19.0), (Ride::Pickup, 14.0, 27.0), (Ride::Trike, 8.0, 15.8), (Ride::Ebike, 7.0, 13.4)] {
            let run = |v: f32| -> Option<f32> {
                for (_, at, yaw) in &w.cars {
                    for turn in [0.0, 1.6, 3.1, 4.7] {
                        let mut c = Car::park(kind, at.x, at.z, yaw + turn, &w);
                        c.speed = v;
                        let (mut most, mut clean) = (0.0f32, true);
                        for _ in 0..130 {
                            let was = c.taob;
                            if c.step(1.0, 1.0, false, &w) > 0.1 && was == 0.0 { clean = false; break }
                            if c.taob == 0.0 { c.speed = v; }
                            most = most.max(-c.taob);
                        }
                        if clean { return Some(most) }
                    }
                }
                None
            };
            let (a, b) = (run(slow), run(fast));
            println!("{kind:?} sagad na liko: {slow} m/s {a:?}, {fast} m/s {b:?}");
            assert!(a.unwrap() < 0.1, "{kind:?} tumaob kahit mabagal");
            assert!(b.unwrap() > 1.0, "{kind:?} hindi tumaob kahit napakabilis");
        }
        // pagsabog sa tabi, tapos itayo ulit
        let (_, at, yaw) = w.cars[0];
        let mut c = Car::park(Ride::Jeep, at.x, at.z, yaw, &w);
        c.tulak(c.at(-2.0, 0.0, 0.0), 2.0);
        for t in 0..240 { c.step(1.0, 0.0, false, &w); }
        assert!(c.nakataob() && c.gulong == 0.0 && c.speed == 0.0 && c.taob < 0.0, "{} {}", c.taob, c.speed);
        let low = [(-0.9, 0.0), (0.9, 0.0), (-0.9, 1.8), (0.9, 1.8)].map(|(x, y)| c.at(x, y, 0.0).y).into_iter().fold(f32::MAX, f32::min);
        assert!((low - w.height(c.pos.x, c.pos.z)).abs() < 0.45, "nakalutang o nakabaon: {low} {}", w.height(c.pos.x, c.pos.z));
        c.tayo = true;
        for _ in 0..200 { c.step(0.0, 0.0, false, &w); }
        assert_eq!(c.taob, 0.0);
    }
    #[test]
    fn tanks_go_through_walls_but_jeeps_do_not() {
        let w = World::isla();
        let g = w.gusali.iter().position(|g| w.objects[g.of as usize].prefab == "bahay1").unwrap();
        let b = &w.gusali[g];
        let mid = (b.min + b.max) * 0.5;
        for (kind, pass) in [(Ride::Dozer, true), (Ride::Jeep, false)] {
            let mut c = Car::park(kind, b.min.x - 7.0, mid.z, -std::f32::consts::FRAC_PI_2, &w);
            for _ in 0..60 * 14 { c.step(1.0, 0.0, false, &w); }
            assert_eq!(c.pos.x > mid.x, pass, "{kind:?} {:?} gitna {mid:?}", c.pos);
        }
    }
}
