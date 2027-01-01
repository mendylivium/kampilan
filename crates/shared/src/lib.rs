//! Code na pareho ang gamit ng client at server: mundo, galaw, armas, gamit at network messages.
//! Kapag binago ito, i-rebuild ang dalawa at itaas ang `PROTOCOL_ID`.
pub mod bala;
pub mod drone;
pub mod items;
pub mod laro;
pub mod net;
pub mod ride;
pub mod sim;
pub mod weapons;
pub mod gusali;
mod world;

pub use glam::{Vec2, Vec3};
pub use gusali::*;
pub use bala::*;
pub use drone::*;
pub use items::*;
pub use laro::*;
pub use ride::*;
pub use sim::*;
pub use weapons::*;
pub use world::*;

pub const TICK_HZ: u32 = 60;
pub const DT: f32 = 1.0 / TICK_HZ as f32;
pub const PROTOCOL_ID: u64 = 0x4B41_4D50_0048;
pub const DEFAULT_PORT: u16 = 27100;
/// Mga character na mapipili; kapareho ng pagkakasunod sa tools/blender/people.py.
pub const LOOKS: [(&str, bool); 10] =
    [("lakan", false), ("dagitab", false), ("bantay", false), ("panday", false), ("tala", true), ("amihan", true), ("liwayway", true), ("bituin", true), ("kidlat", false), ("sinag", true)];
