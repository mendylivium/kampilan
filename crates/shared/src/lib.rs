//! Code na pareho ang gamit ng client at server: mapa, galaw, armas at network messages.
//! Kapag binago ito, i-rebuild ang dalawa at itaas ang `PROTOCOL_ID`.
pub mod net;
pub mod sim;
pub mod weapons;
pub mod world;

pub use glam::{Vec2, Vec3};
pub use sim::*;
pub use weapons::*;
pub use world::*;

pub const TICK_HZ: u32 = 60;
pub const DT: f32 = 1.0 / TICK_HZ as f32;
pub const PROTOCOL_ID: u64 = 0x4B41_4D50_0001;
pub const DEFAULT_PORT: u16 = 27100;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Team {
    Alpha,
    Bravo,
}
impl Team {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn other(self) -> Team {
        if self == Team::Alpha { Team::Bravo } else { Team::Alpha }
    }
    pub fn name(self) -> &'static str {
        if self == Team::Alpha { "ALPHA" } else { "BRAVO" }
    }
}
