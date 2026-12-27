use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum WeaponId {
    Ar4,
    Rk7,
    Sm9,
    Lr7,
    P12,
    Bolo,
    Frag,
}

pub struct Weapon {
    pub name: &'static str,
    pub auto: bool,
    pub damage: f32,
    pub head_mult: f32,
    /// Layo kung saan nagsisimulang humina, at ang pinakamababang multiplier.
    pub falloff: (f32, f32),
    pub rpm: f32,
    pub mag: u16,
    pub reserve: u16,
    pub reload: f32,
    pub draw: f32,
    /// Degrees: nakatayo, dagdag kapag gumagalaw, dagdag bawat putok, maximum bloom.
    pub spread: [f32; 4],
    pub aim_spread_mult: f32,
    /// Degrees bawat putok: pataas, patagilid.
    pub recoil: (f32, f32),
    pub aim_fov: f32,
    pub move_mult: f32,
    pub range: f32,
}

impl WeaponId {
    pub const ALL: [WeaponId; 7] = [Self::Ar4, Self::Rk7, Self::Sm9, Self::Lr7, Self::P12, Self::Bolo, Self::Frag];
    pub const PRIMARIES: [WeaponId; 4] = [Self::Ar4, Self::Rk7, Self::Sm9, Self::Lr7];

    /// Dito binabalanse ang mga armas.
    pub const fn stats(self) -> &'static Weapon {
        const BASE: Weapon = Weapon {
            name: "",
            auto: true,
            damage: 0.0,
            head_mult: 3.0,
            falloff: (25.0, 0.7),
            rpm: 600.0,
            mag: 30,
            reserve: 90,
            reload: 2.3,
            draw: 0.6,
            spread: [0.35, 1.6, 0.16, 2.2],
            aim_spread_mult: 0.55,
            recoil: (0.55, 0.22),
            aim_fov: 0.8,
            move_mult: 1.0,
            range: 200.0,
        };
        match self {
            Self::Ar4 => &const { Weapon { name: "AR-4", damage: 27.0, rpm: 720.0, ..BASE } },
            Self::Rk7 => &const {
                Weapon { name: "RK-7", damage: 35.0, rpm: 600.0, recoil: (0.8, 0.34), spread: [0.45, 1.9, 0.22, 2.8], reload: 2.6, move_mult: 0.96, ..BASE }
            },
            Self::Sm9 => &const {
                Weapon {
                    name: "SM-9", damage: 21.0, rpm: 860.0, falloff: (12.0, 0.5), recoil: (0.36, 0.2),
                    spread: [0.7, 0.8, 0.14, 2.4], reload: 1.9, draw: 0.45, move_mult: 1.08, reserve: 120, ..BASE
                }
            },
            Self::Lr7 => &const {
                Weapon {
                    name: "LR-7", auto: false, damage: 95.0, head_mult: 2.5, falloff: (80.0, 0.9), rpm: 45.0, mag: 5, reserve: 25,
                    reload: 3.1, draw: 0.9, spread: [3.5, 3.0, 0.0, 0.0], aim_spread_mult: 0.01, recoil: (2.6, 0.5), aim_fov: 0.25,
                    move_mult: 0.9, ..BASE
                }
            },
            Self::P12 => &const {
                Weapon {
                    name: "P-12", auto: false, damage: 26.0, falloff: (14.0, 0.55), rpm: 420.0, mag: 12, reserve: 48, reload: 1.6,
                    draw: 0.35, spread: [0.5, 1.0, 0.3, 2.0], recoil: (0.9, 0.25), move_mult: 1.08, ..BASE
                }
            },
            Self::Bolo => &const {
                Weapon {
                    name: "BOLO", auto: true, damage: 60.0, head_mult: 2.0, falloff: (99.0, 1.0), rpm: 110.0, mag: 0, reserve: 0,
                    draw: 0.4, spread: [0.0; 4], recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.15, range: 2.1, ..BASE
                }
            },
            Self::Frag => &const {
                Weapon {
                    name: "FRAG", auto: false, damage: 130.0, rpm: 60.0, mag: 1, reserve: 1, reload: 0.7, draw: 0.5, spread: [0.0; 4],
                    recoil: (0.0, 0.0), aim_fov: 1.0, move_mult: 1.05, ..BASE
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

pub const FRAG_FUSE: f32 = 2.4;
pub const FRAG_RADIUS: f32 = 6.5;
