use crate::Ammo;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum WeaponId {
    Ar4,
    Au5,
    Rk7,
    Sm9,
    Vk12,
    Mg5,
    Dm14,
    K30,
    Lr7,
    P12,
    S38,
    Bolo,
    Frag,
    Smoke,
    Balisong,
    Molotov,
    Rpg,
    Mortar,
    /// Kanyon ng tanke; hindi nabibitbit kaya wala sa `ALL`.
    Kanyon,
    /// Machine gun sa bubong ng tanke, at ang pampasabog ng FPV drone; wala rin sa `ALL`.
    Kal50,
    Drone,
    /// Bombang idinidikit at pinapasabog ng remote; bombang may alambre; at ang remote mismo (kusang nasa kamay kapag may nakalagay na C4, wala sa `ALL`).
    C4,
    Trip,
    Remote,
}

pub struct Weapon {
    pub name: &'static str,
    /// Pangalan ng modelo at tunog.
    pub file: &'static str,
    pub ammo: Option<Ammo>,
    pub auto: bool,
    pub damage: f32,
    pub pellets: u8,
    pub head_mult: f32,
    /// Layo kung saan nagsisimulang humina, at ang pinakamababang multiplier.
    pub falloff: (f32, f32),
    pub rpm: f32,
    pub mag: u16,
    pub reload: f32,
    pub draw: f32,
    /// Degrees: nakatayo, dagdag kapag gumagalaw, dagdag bawat putok, maximum bloom.
    pub spread: [f32; 4],
    pub aim_spread_mult: f32,
    /// Degrees bawat putok: pataas, patagilid.
    pub recoil: (f32, f32),
    /// Hilig ng sipa sa mahabang putukan: negatibo = pakaliwa.
    pub pull: f32,
    /// Bilis ng bala paglabas sa dulo (m/s), at bagal na dala ng hangin bawat metro.
    pub speed: f32,
    pub drag: f32,
    pub gravity: f32,
    /// Layo (m) kung saan nakatama ang tutukan; mula roon ay bumabagsak na ang bala.
    pub zero: f32,
    /// Sumasabog: radius, sakit sa gitna, sakit sa sasakyan.
    pub blast: Option<(f32, f32, f32)>,
    pub aim_fov: f32,
    /// May teleskopyo na tumatakip sa buong screen kapag nakatutok.
    pub scope: bool,
    /// Kailangang ikasa pagkatapos ng bawat putok.
    pub bolt: bool,
    pub move_mult: f32,
    pub range: f32,
    pub desc: &'static str,
}

impl WeaponId {
    pub const ALL: [WeaponId; 20] = [
        Self::Ar4, Self::Au5, Self::Rk7, Self::Sm9, Self::Vk12, Self::Mg5, Self::Dm14, Self::K30, Self::Lr7, Self::P12, Self::S38, Self::Bolo, Self::Frag, Self::Smoke, Self::Balisong, Self::Molotov, Self::Rpg, Self::Mortar, Self::C4, Self::Trip,
    ];
    /// Slot na kinalalagyan: 0 mahabang baril (dalawa ang lagayan), 2 pistola, 3 patalim, 4 ibinabato.
    pub const fn class(self) -> u8 {
        match self {
            Self::P12 | Self::S38 => 2,
            Self::Bolo | Self::Balisong => 3,
            Self::Frag | Self::Smoke | Self::Molotov | Self::C4 | Self::Trip | Self::Remote => 4,
            _ => 0,
        }
    }
    pub fn melee(self) -> bool {
        self.class() == 3
    }
    pub fn throwable(self) -> bool {
        self.class() == 4
    }

    /// Dito binabalanse ang mga armas.
    pub const fn stats(self) -> &'static Weapon {
        const BASE: Weapon = Weapon {
            name: "", file: "", ammo: None, auto: true, damage: 0.0, pellets: 1, head_mult: 2.3, falloff: (60.0, 0.7), rpm: 600.0, mag: 30, reload: 2.3, draw: 0.6,
            spread: [0.9, 1.7, 0.16, 2.2], aim_spread_mult: 0.12, recoil: (0.55, 0.22), pull: 0.0, speed: 540.0, drag: 0.00055, gravity: 9.8, zero: 100.0, blast: None, aim_fov: 0.72, scope: false, bolt: false, move_mult: 1.0, range: 500.0, desc: "",
        };
        match self {
            Self::Ar4 => &const { Weapon { name: "AR-4", file: "ar4", ammo: Some(Ammo::A556), damage: 24.0, rpm: 750.0, recoil: (0.60, 0.30), pull: 0.25, speed: 560.0, desc: "Assault rifle, balanse", ..BASE } },
            Self::Au5 => &const {
                Weapon { name: "AU-5", file: "au5", ammo: Some(Ammo::A556), damage: 23.0, rpm: 690.0, falloff: (80.0, 0.75), recoil: (0.48, 0.22), reload: 2.8, draw: 0.5, move_mult: 1.02, pull: -0.15, speed: 580.0, desc: "Bullpup, kalmado ang recoil", ..BASE }
            },
            Self::Rk7 => &const {
                Weapon { name: "RK-7", file: "rk7", ammo: Some(Ammo::A762), damage: 30.0, rpm: 600.0, recoil: (0.88, 0.50), spread: [1.0, 1.9, 0.22, 2.8], reload: 2.6, move_mult: 0.97, pull: 0.55, speed: 490.0, desc: "Assault rifle, malakas", ..BASE }
            },
            Self::Sm9 => &const {
                Weapon { name: "SM-9", file: "sm9", ammo: Some(Ammo::A9), damage: 19.0, rpm: 880.0, falloff: (18.0, 0.5), recoil: (0.38, 0.28), spread: [0.8, 0.8, 0.12, 2.0], reload: 1.9, draw: 0.45, move_mult: 1.05, pull: -0.3, speed: 370.0, drag: 0.0016, zero: 50.0, desc: "SMG, pangmalapitan", ..BASE }
            },
            Self::Vk12 => &const {
                Weapon {
                    name: "VK-12", file: "vk12", ammo: Some(Ammo::A12), auto: false, damage: 13.0, pellets: 9, head_mult: 1.5, falloff: (9.0, 0.15), rpm: 66.0, mag: 6, reload: 3.2, draw: 0.6,
                    spread: [2.6, 0.7, 0.0, 0.0], aim_spread_mult: 0.7, recoil: (4.4, 1.1), aim_fov: 0.85, bolt: true, range: 70.0, speed: 330.0, drag: 0.0050, zero: 0.0, desc: "Shotgun, 9 na bola bawat putok", ..BASE
                }
            },
            Self::Mg5 => &const {
                Weapon {
                    name: "MG-5", file: "mg5", ammo: Some(Ammo::A762), damage: 28.0, rpm: 720.0, mag: 100, reload: 5.2, draw: 1.0, spread: [1.6, 3.0, 0.10, 2.0], recoil: (0.66, 0.52), falloff: (90.0, 0.8), move_mult: 0.86,
                    pull: -0.5, speed: 510.0, desc: "Machine gun, 100 bala", ..BASE
                }
            },
            Self::Dm14 => &const {
                Weapon {
                    name: "DM-14", file: "dm14", ammo: Some(Ammo::A762), auto: false, damage: 46.0, rpm: 300.0, mag: 10, reload: 2.6, draw: 0.75, spread: [2.2, 2.6, 0.5, 2.0], aim_spread_mult: 0.03, recoil: (2.1, 0.55),
                    aim_fov: 0.24, scope: true, falloff: (150.0, 0.85), move_mult: 0.94, range: 700.0, pull: 0.3, speed: 560.0, drag: 0.00045, desc: "Marksman rifle, may scope", ..BASE
                }
            },
            Self::K30 => &const {
                Weapon {
                    name: "K-30", file: "k30", ammo: Some(Ammo::A762), auto: false, damage: 79.0, head_mult: 2.5, rpm: 48.0, mag: 5, reload: 3.0, draw: 0.85, spread: [2.8, 2.8, 0.0, 0.0], aim_spread_mult: 0.015, recoil: (3.3, 0.8),
                    aim_fov: 0.30, scope: true, bolt: true, falloff: (150.0, 0.85), move_mult: 0.95, range: 700.0, speed: 520.0, drag: 0.00045, desc: "Lumang riple, isa-isa ang putok", ..BASE
                }
            },
            Self::Lr7 => &const {
                Weapon {
                    name: "LR-7", file: "lr7", ammo: Some(Ammo::A338), auto: false, damage: 118.0, head_mult: 2.5, rpm: 40.0, mag: 5, reload: 3.4, draw: 1.0, spread: [3.5, 3.2, 0.0, 0.0], aim_spread_mult: 0.006, recoil: (4.0, 0.9),
                    aim_fov: 0.15, scope: true, bolt: true, falloff: (250.0, 0.9), move_mult: 0.88, range: 900.0, speed: 600.0, drag: 0.00035, desc: "Sniper, pinakamalakas", ..BASE
                }
            },
            Self::P12 => &const {
                Weapon { name: "P-12", file: "p12", ammo: Some(Ammo::A9), auto: false, damage: 24.0, falloff: (18.0, 0.55), rpm: 420.0, mag: 15, reload: 1.6, draw: 0.35, spread: [0.8, 1.0, 0.3, 2.0], aim_spread_mult: 0.3, recoil: (1.30, 0.40), move_mult: 1.05, speed: 340.0, drag: 0.0018, zero: 25.0, desc: "Pistola", ..BASE }
            },
            Self::S38 => &const {
                Weapon { name: "S-38", file: "s38", ammo: Some(Ammo::A9), auto: false, damage: 33.0, falloff: (24.0, 0.55), rpm: 300.0, mag: 8, reload: 1.7, draw: 0.35, spread: [0.7, 1.0, 0.4, 2.0], aim_spread_mult: 0.25, recoil: (2.0, 0.55), move_mult: 1.05, speed: 320.0, drag: 0.0018, zero: 25.0, desc: "Lumang pistola, mas malakas", ..BASE }
            },
            Self::Bolo => &const {
                Weapon { name: "BOLO", file: "bolo", damage: 55.0, head_mult: 1.8, falloff: (99.0, 1.0), rpm: 100.0, mag: 0, draw: 0.4, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.08, range: 2.2, desc: "Malakas, mabagal", ..BASE }
            },
            Self::Balisong => &const {
                Weapon { name: "BALISONG", file: "balisong", damage: 34.0, head_mult: 1.8, falloff: (99.0, 1.0), rpm: 190.0, mag: 0, draw: 0.55, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.14, range: 1.9, desc: "Mabilis; doble ang tama mula sa likod", ..BASE }
            },
            Self::Frag => &const {
                Weapon { name: "GRANADA", file: "frag", auto: false, damage: 130.0, rpm: 60.0, mag: 0, draw: 0.5, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.02, desc: "Pampasabog", ..BASE }
            },
            Self::Smoke => &const {
                Weapon { name: "SMOKE", file: "smoke", auto: false, damage: 0.0, rpm: 60.0, mag: 0, draw: 0.5, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.02, desc: "Usok na pantakip", ..BASE }
            },
            Self::Molotov => &const {
                Weapon { name: "MOLOTOV", file: "molotov", auto: false, damage: 0.0, rpm: 60.0, mag: 0, draw: 0.6, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.02, desc: "Apoy na kumakalat sa bagsakan", ..BASE }
            },
            Self::Rpg => &const {
                Weapon {
                    name: "RPG", file: "rpg", ammo: Some(Ammo::Rocket), auto: false, damage: 150.0, head_mult: 1.0, rpm: 60.0, mag: 1, reload: 3.4, draw: 0.9, spread: [2.4, 2.6, 0.0, 0.0], aim_spread_mult: 0.12, recoil: (3.2, 0.8),
                    aim_fov: 0.62, move_mult: 0.90, range: 700.0, speed: 38.0, drag: 0.0, gravity: 3.2, zero: 0.0, blast: Some((6.6, 150.0, 2700.0)), desc: "Rocket, pambasag ng sasakyan", ..BASE
                }
            },
            Self::Kanyon => &const {
                Weapon {
                    name: "KANYON", file: "kanyon", ammo: None, auto: false, damage: 170.0, head_mult: 1.0, rpm: 14.0, mag: 1, reload: 4.2, draw: 0.5, spread: [0.0; 4], recoil: (0.0, 0.0),
                    aim_fov: 1.0, move_mult: 1.0, range: 1400.0, speed: 210.0, drag: 0.0, gravity: 9.8, zero: 0.0, blast: Some((7.4, 170.0, 1500.0)), desc: "", ..BASE
                }
            },
            Self::Kal50 => &const {
                Weapon {
                    name: "KAL .50", file: "kal50", ammo: None, damage: 44.0, head_mult: 2.0, rpm: 520.0, mag: 100, reload: 5.0, draw: 0.6, spread: [0.55, 0.0, 0.07, 1.3], aim_spread_mult: 0.45, recoil: (0.42, 0.34),
                    aim_fov: 0.66, falloff: (180.0, 0.8), range: 900.0, speed: 620.0, drag: 0.0003, pull: 0.2, desc: "Machine gun ng tanke", ..BASE
                }
            },
            Self::C4 => &const {
                Weapon { name: "C4", file: "c4", auto: false, damage: 175.0, head_mult: 1.0, rpm: 90.0, mag: 0, draw: 0.55, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, blast: Some((8.4, 175.0, 2400.0)), desc: "Dumidikit kahit saan; RIGHT CLICK para pasabugin", ..BASE }
            },
            Self::Trip => &const {
                Weapon { name: "TRIP BOMB", file: "trip", auto: false, damage: 145.0, head_mult: 1.0, rpm: 80.0, mag: 0, draw: 0.55, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, blast: Some((6.6, 145.0, 900.0)), desc: "May alambre: sasabog kapag may dumaan na kalaban", ..BASE }
            },
            Self::Remote => &const { Weapon { name: "REMOTE", file: "remote", auto: false, damage: 0.0, rpm: 90.0, mag: 0, draw: 0.35, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.05, desc: "Pampasabog ng C4", ..BASE } },
            Self::Drone => &const {
                Weapon { name: "FPV DRONE", file: "drone", auto: false, damage: 155.0, head_mult: 1.0, mag: 1, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, blast: Some((6.4, 155.0, 2300.0)), desc: "Lumilipad na pampasabog", ..BASE }
            },
            Self::Mortar => &const {
                Weapon {
                    name: "MORTAR", file: "mortar", ammo: Some(Ammo::A81), auto: false, damage: 145.0, head_mult: 1.0, rpm: 60.0, mag: 1, reload: 2.1, draw: 0.9, spread: [0.0; 4], recoil: (0.0, 0.0),
                    aim_fov: 0.95, move_mult: 0.86, range: 5000.0, speed: 85.0, drag: 0.0, gravity: 18.0, zero: 0.0, blast: Some((8.2, 145.0, 1700.0)), desc: "Itayo sa bukas na lugar: hawakan ang RIGHT CLICK", ..BASE
                }
            },
        }
    }

    pub fn damage_at(self, dist: f32) -> f32 {
        let s = self.stats();
        let (start, min) = s.falloff;
        let k = ((dist - start) / (start * 1.5)).clamp(0.0, 1.0);
        s.damage * (1.0 + (min - 1.0) * k)
    }
}

pub const FRAG_FUSE: f32 = 3.0;
pub const FRAG_RADIUS: f32 = 7.0;
/// Apoy ng molotov: tagal, laki, at sakit bawat segundo.
pub const FIRE_TIME: f32 = 9.0;
pub const FIRE_RADIUS: f32 = 2.9;
pub const FIRE_DPS: f32 = 16.0;
pub const SMOKE_TIME: f32 = 22.0;
pub const SMOKE_RADIUS: f32 = 5.0;
