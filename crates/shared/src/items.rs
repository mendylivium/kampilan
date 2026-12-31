use crate::WeaponId;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Ammo {
    A556,
    A762,
    A9,
    A12,
    A338,
    Rocket,
    A81,
}
impl Ammo {
    pub const ALL: [Ammo; 7] = [Self::A556, Self::A762, Self::A9, Self::A12, Self::A338, Self::Rocket, Self::A81];
    pub fn name(self) -> &'static str {
        ["5.56 mm", "7.62 mm", "9 mm", "12 gauge", ".338", "Rocket", "81 mm"][self as usize]
    }
    /// Laman ng isang kahon sa lupa.
    pub fn pack(self) -> u16 {
        [30, 30, 30, 10, 5, 1, 2][self as usize]
    }
    pub fn max(self) -> u16 {
        [180, 160, 180, 50, 30, 5, 10][self as usize]
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Item {
    Gun(WeaponId),
    Ammo(Ammo),
    Vest(u8),
    Helmet(u8),
    Bandage,
    Medkit,
    Frag,
    Smoke,
    Molotov,
    Drone,
    C4,
    Trip,
}
impl Item {
    pub fn name(self) -> String {
        match self {
            Item::Gun(w) => w.stats().name.into(),
            Item::Ammo(a) => a.name().into(),
            Item::Vest(l) => format!("Vest Lv.{l}"),
            Item::Helmet(l) => format!("Helmet Lv.{l}"),
            Item::Bandage => "Bandage".into(),
            Item::Medkit => "First Aid Kit".into(),
            Item::Frag => "Granada".into(),
            Item::Smoke => "Smoke".into(),
            Item::Molotov => "Molotov".into(),
            Item::Drone => "FPV Drone".into(),
            Item::C4 => "C4".into(),
            Item::Trip => "Trip Bomb".into(),
        }
    }
}

/// Bawas ng tama at tibay ng bawat antas (index 0 = wala).
pub const VEST: [(f32, u16); 4] = [(0.0, 0), (0.30, 100), (0.40, 150), (0.52, 220)];
pub const HELMET: [(f32, u16); 4] = [(0.0, 0), (0.30, 70), (0.42, 120), (0.55, 170)];
pub const MAX_BANDAGE: u8 = 10;
pub const MAX_MEDKIT: u8 = 3;
/// Gaano katagal buhayin ang nakadown, gaano kalapit dapat, at ang HP niya pagbangon.
pub const REVIVE: f32 = 6.0;
pub const REVIVE_R: f32 = 1.9;
pub const REVIVE_HP: f32 = 30.0;
/// Segundo bago maubusan ng dugo: una, ikalawa, ikatlong down, at mga kasunod.
pub const BLEED: [f32; 4] = [60.0, 40.0, 25.0, 12.0];
pub const MAX_THROW: u8 = 4;
pub const MAX_BOMBA: u8 = 3;

/// (segundo, hanggang anong HP, dagdag)
pub const HEALS: [(f32, u8, u8); 2] = [(3.0, 75, 15), (6.0, 100, 100)];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Loot {
    pub id: u16,
    pub item: Item,
    pub n: u16,
    pub pos: [i32; 3],
}
