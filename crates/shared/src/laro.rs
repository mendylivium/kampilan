//! Mga uri ng laro bukod sa Battle Royale: Team Deathmatch, Free for All, Capture Points at Bomb Site, at ang maliliit na mapa nila.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Laro {
    #[default]
    Royale,
    Tdm,
    Ffa,
    Abc,
    Bomba,
}
impl Laro {
    pub const ALL: [Laro; 5] = [Laro::Royale, Laro::Tdm, Laro::Ffa, Laro::Abc, Laro::Bomba];
    pub fn name(self) -> &'static str {
        ["Battle Royale", "Team Deathmatch", "Free for All", "Capture Points", "Bomb Site"][self as usize]
    }
    pub fn about(self) -> &'static str {
        [
            "Jump from the plane, find gear, be the last one standing.",
            "Two teams. First to 40 kills wins.",
            "Everyone for themselves. First to 20 kills wins.",
            "Hold A, B and C. More points held, faster score. First to 300 wins.",
            "Attackers plant the bomb at A or B, defenders stop them. No respawn. First to 5 rounds wins.",
        ][self as usize]
    }
    pub fn royale(self) -> bool {
        self == Laro::Royale
    }
    /// Dalawang panig ba?
    pub fn teams(self) -> bool {
        matches!(self, Laro::Tdm | Laro::Abc | Laro::Bomba)
    }
    pub fn goal(self) -> u16 {
        [0, 40, 20, 300, 5][self as usize]
    }
    /// Segundo ng laban (o ng isang round sa Bomb Site).
    pub fn secs(self) -> u32 {
        [0, 480, 480, 600, 105][self as usize]
    }
}
/// Pinakamaraming tao sa maliliit na mapa.
pub const SMALL_MAX: u8 = 16;
/// Mapa na pabago-bago bawat laban.
pub const ANY_MAP: u8 = 255;

/// Isang maliit na mapa: pulo sa dagat ng isla. Gawa ng tools/isla/arena.py.
#[derive(Clone, Debug)]
pub struct Arena {
    pub name: String,
    pub mid: Vec2,
    pub r: f32,
    /// Simula ng bawat panig; ang una ay ang mga umaatake sa Bomb Site.
    pub spawns: [Vec<Vec3>; 2],
    /// Kung saan-saan sa mapa, nasa labas ng mga gusali.
    pub free: Vec<Vec3>,
    pub points: [Vec3; 3],
    pub sites: [Vec3; 2],
}

/// Dala sa simula ng bawat buhay: pangalan, mahabang baril, pistola, antas ng vest at helmet.
pub const KLASE: [(&str, WeaponId, WeaponId, u8, u8); 8] = [
    ("Assault", WeaponId::Ar4, WeaponId::P12, 2, 1),
    ("Rifleman", WeaponId::Rk7, WeaponId::P12, 2, 1),
    ("Vanguard", WeaponId::Au5, WeaponId::P12, 2, 1),
    ("Runner", WeaponId::Sm9, WeaponId::S38, 1, 1),
    ("Breacher", WeaponId::Vk12, WeaponId::P12, 3, 2),
    ("Marksman", WeaponId::Dm14, WeaponId::P12, 1, 1),
    ("Sniper", WeaponId::Lr7, WeaponId::S38, 1, 1),
    ("Support", WeaponId::Mg5, WeaponId::P12, 2, 2),
];
impl PlayerSim {
    /// Ibigay ang mga gamit ng klase.
    pub fn bihis(&mut self, klase: u8) {
        let (_, long, side, vest, helmet) = KLASE[(klase as usize).min(KLASE.len() - 1)];
        for w in [long, side] {
            self.take(Item::Gun(w), w.stats().mag);
            if let Some(a) = w.stats().ammo {
                self.take(Item::Ammo(a), a.max().min(w.stats().mag * 6));
            }
        }
        self.take(Item::Vest(vest), VEST[vest as usize].1);
        self.take(Item::Helmet(helmet), HELMET[helmet as usize].1);
        (self.frags, self.smokes, self.heals) = (2, 1, [2, 0]);
        self.sort_throw();
        (self.slot, self.cooldown) = (0, 0.3);
    }
}

/// Radius ng A, B at C, at ng lugar na puwedeng taniman ng bomba.
pub const POINT_R: f32 = 6.0;
pub const SITE_R: f32 = 4.0;
pub const PLANT: f32 = 4.0;
pub const DEFUSE: f32 = 6.0;
pub const DEFUSE_R: f32 = 1.9;
pub const BOMB_FUSE: u32 = 40;
/// Segundo bago makabalik, at gaano katagal hindi tinatablan pagbalik.
pub const RESPAWN: u32 = 4;
pub const SHIELD: f32 = 2.0;

/// Isa sa A, B, C.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct Punto {
    pub owner: Option<u8>,
    /// Sino ang umaagaw at gaano na (0-100).
    pub by: Option<u8>,
    pub k: u8,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct Pampasabog {
    pub carrier: Option<u8>,
    pub pos: [i32; 3],
    /// Alin sa A at B, kapag nakatanim na.
    pub site: Option<u8>,
    /// Tick ng pagsabog.
    pub boom: u32,
    /// Nagtatanim o nagdi-defuse, at gaano na (0-100).
    pub user: Option<u8>,
    pub k: u8,
}
/// Kalagayan ng laban sa maliit na mapa.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub struct Laban {
    pub laro: Laro,
    pub arena: u8,
    pub score: [u16; 2],
    /// Tick ng pagtatapos ng oras, at tick kung kailan puwede nang gumalaw.
    pub end: u32,
    pub freeze: u32,
    pub round: u8,
    /// Panig na umaatake sa Bomb Site.
    pub attack: u8,
    pub points: [Punto; 3],
    pub bomb: Pampasabog,
}
impl Laban {
    pub fn frozen(&self, tick: f32) -> bool {
        self.laro == Laro::Bomba && tick < self.freeze as f32
    }
}
/// Paano natapos ang isang round.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dahilan {
    Ubos,
    Oras,
    Sumabog,
    Defused,
}
