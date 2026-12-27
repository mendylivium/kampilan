use crate::{Input, Part, PlayerSim, Team, WeaponId};
use glam::Vec3;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub const CH_UNRELIABLE: u8 = 0;
pub const CH_RELIABLE: u8 = 1;
pub const MAX_PLAYERS: usize = 16;

pub type PlayerId = u8;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMsg {
    /// Unreliable: huling ilang input, para hindi mawala kapag may nalaglag na packet.
    Inputs(Vec<Input>),
    Hello { name: String },
    Loadout(WeaponId),
    Team(Team),
    Chat(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Snapshot {
    pub tick: u32,
    pub acked: u32,
    pub hp: u8,
    pub me: Option<PlayerSim>,
    pub players: Vec<NetPlayer>,
    pub frags: Vec<(u16, [i16; 3])>,
}

/// Siniksik na estado ng ibang player (mga 14 bytes).
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct NetPlayer {
    pub id: PlayerId,
    pub pos: [i16; 3],
    pub yaw: i8,
    pub pitch: i8,
    pub crouch: u8,
    pub weapon: WeaponId,
    pub flags: u8,
}
pub const F_ALIVE: u8 = 1;
pub const F_AIR: u8 = 2;
pub const F_RELOAD: u8 = 4;
pub const F_SHIELD: u8 = 8;

pub fn pack_pos(p: Vec3) -> [i16; 3] {
    (p * 100.0).round().to_array().map(|v| v as i16)
}
pub fn unpack_pos(p: [i16; 3]) -> Vec3 {
    Vec3::from(p.map(|v| v as f32 / 100.0))
}
pub fn pack_angle(a: f32) -> i8 {
    let t = std::f32::consts::TAU;
    ((a / t - (a / t).round()) * 254.0).round() as i8
}
pub fn unpack_angle(a: i8) -> f32 {
    a as f32 / 254.0 * std::f32::consts::TAU
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub team: Team,
    pub bot: bool,
    pub kills: u16,
    pub deaths: u16,
    pub ping: u16,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Playing,
    Ended(Option<Team>),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMsg {
    Snapshot(Snapshot),
    Welcome { id: PlayerId, server: String },
    Roster(Vec<PlayerInfo>),
    Left(PlayerId),
    Match { score: [u16; 2], goal: u16, seconds_left: u16, phase: Phase },
    Spawned { id: PlayerId },
    Kill { killer: Option<PlayerId>, victim: PlayerId, weapon: WeaponId, head: bool },
    /// Para sa bumaril: hit marker.
    Hit { part: Part, killed: bool },
    /// Para sa tinamaan: direksyon ng pinanggalingan.
    Hurt { from: Vec3, damage: u8 },
    Shot { id: PlayerId, weapon: WeaponId, origin: Vec3, end: Vec3, flesh: bool },
    Boom { pos: Vec3 },
    Chat { from: String, team: Team, text: String },
}

pub fn encode<T: Serialize>(m: &T) -> Vec<u8> {
    postcard::to_stdvec(m).expect("encode")
}
pub fn decode<T: DeserializeOwned>(b: &[u8]) -> Option<T> {
    postcard::from_bytes(b).ok()
}

/// HTTP bodies sa pagitan ng client, game server at master.
pub mod api {
    use super::*;
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct Credentials {
        pub username: String,
        pub password: String,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct Session {
        pub token: String,
        pub username: String,
        pub exp: i64,
        pub rank: String,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct Heartbeat {
        pub name: String,
        /// host:port na dapat kontakin ng players
        pub address: String,
        pub players: i32,
        pub bots: i32,
        pub max_players: i32,
        /// Netcode private key (hex); master lang ang nakakaalam, para makagawa ng join token.
        pub key: String,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct ServerRow {
        pub id: i64,
        pub name: String,
        pub address: String,
        pub players: i32,
        pub bots: i32,
        pub max_players: i32,
        pub official: bool,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct JoinTicket {
        /// Hex ng netcode ConnectToken
        pub token: String,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct MatchResult {
        pub address: String,
        pub players: Vec<MatchPlayer>,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct MatchPlayer {
        pub account_id: i64,
        pub kills: i32,
        pub deaths: i32,
        pub won: bool,
    }
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct ApiError {
        pub error: String,
    }

    pub fn to_hex(b: &[u8]) -> String {
        b.iter().map(|b| format!("{b:02x}")).collect()
    }
    pub fn from_hex(s: &str) -> Option<Vec<u8>> {
        (s.len() % 2 == 0 && s.is_ascii()).then(|| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect())?
    }
}
