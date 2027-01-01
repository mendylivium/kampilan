use crate::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub const CH_UNRELIABLE: u8 = 0;
pub const CH_RELIABLE: u8 = 1;
pub const MAX_PLAYERS: usize = 60;

pub type PlayerId = u8;
/// Panahon sa isla; isa bawat laban.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sky {
    #[default]
    Araw,
    Hamog,
    Kulimlim,
    Ulan,
}
impl Sky {
    pub const ALL: [Sky; 4] = [Sky::Araw, Sky::Hamog, Sky::Kulimlim, Sky::Ulan];
    pub fn name(self) -> &'static str {
        match self {
            Sky::Araw => "Sunny",
            Sky::Hamog => "Foggy",
            Sky::Kulimlim => "Cloudy",
            Sky::Ulan => "Rainy",
        }
    }
}
/// Layo (m) kung hanggang saan naririnig ang boses.
pub const VOICE_R: f32 = 45.0;

/// Patakaran ng isang room, pinipili ng gumawa.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Rules {
    pub name: String,
    /// Makakapasok lang ang may code, at hindi lumalabas sa listahan.
    pub private: bool,
    /// Ilan bawat squad (1-4).
    pub squad: u8,
    /// Pinakamaraming tao.
    pub max: u8,
    /// Punuin ng bots hanggang ganito karami (0 = walang bots).
    pub bots: u8,
    /// Husay ng bots, 0-100.
    pub skill: u8,
    pub sky: Option<Sky>,
    pub laro: Laro,
    /// Alin sa maliliit na mapa; ANY_MAP = pabago-bago.
    pub arena: u8,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum RoomReq {
    List,
    /// `who` = pangalan ng player.
    Create { who: String, rules: Rules },
    Join { who: String, id: u32 },
    /// Pumasok sa room gamit ang code.
    Code { who: String, code: String },
    /// Bumalik sa listahan ng rooms.
    Leave,
    /// Host lang: simulan na ang laban.
    Start,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RoomInfo {
    pub id: u32,
    pub name: String,
    pub host: String,
    pub players: u8,
    pub max: u8,
    pub bots: u8,
    pub squad: u8,
    pub laro: Laro,
    pub phase: Phase,
    /// Buhay pa sa kasalukuyang laban.
    pub alive: u8,
}
/// `Match::seconds` kapag host ang magsisimula.
pub const WAIT_HOST: u16 = u16::MAX;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMsg {
    Room(RoomReq),
    /// Unreliable: huling ilang input, para hindi mawala kapag may nalaglag na packet.
    Inputs(Vec<Input>),
    Hello { name: String, look: u8, auto: bool },
    Pick(u16),
    /// Sumakay sa sasakyang ito; bumaba kapag nakasakay na.
    Board(u8),
    /// Kusang pamumulot.
    Auto(bool),
    /// Lumipat ng upuan.
    Shift(u8),
    /// Isang piraso ng boses (Opus, 20 ms bawat isa).
    Voice { seq: u16, data: Vec<u8> },
    /// Buksan ang supply crate.
    Open(u8),
    /// Isuot ang goggles at paliparin ang drone; o hubarin at bitawan ito.
    Fly(bool),
    /// Iwan sa lupa ang nasa slot.
    Drop(u8),
    Chat(String),
    /// Klase sa susunod na buhay (KLASE).
    Klase(u8),
    /// Invasion: saan babalik (puwesto sa SUNOD, o KAHIT_SAAN).
    Saan(u8),
    /// Lumipat sa kabilang panig.
    Panig,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Snapshot {
    pub tick: u32,
    pub acked: u32,
    pub hp: u8,
    pub me: Option<PlayerSim>,
    /// Kung patay na: sino ang pinapanood.
    pub watch: Option<PlayerId>,
    pub players: Vec<NetPlayer>,
    pub frags: Vec<(u16, WeaponId, [i32; 3])>,
    pub cars: Vec<NetCar>,
    pub drones: Vec<NetDrone>,
}

/// Drone ng kahit sino; ang sarili ay nasa `me`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct NetDrone {
    pub id: u8,
    pub by: PlayerId,
    pub pos: [i32; 3],
    /// yaw, pitch, roll
    pub turn: [i8; 3],
    pub gas: u8,
    pub dead: bool,
}
impl NetDrone {
    pub fn new(by: PlayerId, d: &Drone) -> NetDrone {
        NetDrone { id: d.id, by, pos: pack_pos(d.pos), turn: [d.yaw, d.pitch, d.roll].map(pack_angle), gas: (d.gas * 200.0) as u8, dead: d.dead }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct NetCar {
    pub id: u8,
    pub kind: Ride,
    pub paint: u8,
    pub pos: [i32; 3],
    pub yaw: i16,
    pub pitch: i8,
    pub roll: i8,
    /// Pagtaob, radians x 5000
    pub taob: i16,
    /// m/s x 4
    pub speed: i8,
    /// radians x 100
    pub steer: i8,
    pub brake: bool,
    /// Porsyento; 0 = sunog na.
    pub hp: u8,
    /// Turret ng tanke, radians x 10000, at angat ng kanyon x 10000. Mabagal ang ikot, kaya kailangan ng pinong hakbang.
    pub turret: i16,
    pub gun: i16,
}
impl NetCar {
    pub fn new(id: u8, paint: u8, hp: u8, c: &Car) -> NetCar {
        let t = std::f32::consts::TAU;
        NetCar {
            id, kind: c.kind, paint, pos: pack_pos(c.pos), yaw: ((c.yaw / t - (c.yaw / t).round()) * 65534.0) as i16, pitch: (c.pitch * 100.0) as i8, roll: (c.roll * 100.0) as i8, taob: (c.taob * 5000.0) as i16,
            speed: (c.speed * 4.0).clamp(-127.0, 127.0) as i8, steer: (c.steer * 100.0) as i8, brake: c.brake, hp, turret: (c.turret * 1e4) as i16, gun: (c.gun * 1e4) as i16,
        }
    }
    pub fn car(&self) -> Car {
        Car {
            kind: self.kind, pos: unpack_pos(self.pos), yaw: self.yaw as f32 / 65534.0 * std::f32::consts::TAU, pitch: self.pitch as f32 / 100.0, roll: self.roll as f32 / 100.0, taob: self.taob as f32 / 5000.0, gulong: 0.0, tayo: false,
            speed: self.speed as f32 / 4.0, steer: self.steer as f32 / 100.0, vy: 0.0, brake: self.brake, rev: 0.0, turret: self.turret as f32 / 1e4, gun: self.gun as f32 / 1e4, tv: 0.0, gv: 0.0, lusot: [crate::WALA; 6],
        }
    }
}

/// Siniksik na estado ng ibang player (mga 18 bytes).
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct NetPlayer {
    pub id: PlayerId,
    pub pos: [i32; 3],
    pub yaw: i8,
    pub pitch: i8,
    /// 0-100 yuko; 100-200 dapa
    pub crouch: u8,
    pub seat: Option<Seat>,
    pub weapon: WeaponId,
    pub flags: u16,
    /// antas ng vest (2 bits) at helmet (2 bits)
    pub gear: u8,
}
pub const F_ALIVE: u16 = 1;
pub const F_AIR: u16 = 2;
pub const F_RELOAD: u16 = 4;
pub const F_AIM: u16 = 8;
pub const F_FALL: u16 = 16;
pub const F_CHUTE: u16 = 32;
pub const F_HEAL: u16 = 64;
pub const F_SPRINT: u16 = 128;
pub const F_SWIM: u16 = 256;
pub const F_VAULT: u16 = 512;
/// Nakadown. Ang `crouch` ng NetPlayer ay natitirang dugo (0-100) kapag ganito.
pub const F_DOWN: u16 = 1024;
/// May binubuhay na kakampi.
pub const F_HELP: u16 = 2048;
/// Bumubwelo ng granada.
pub const F_COOK: u16 = 4096;
/// Nakasuot ng goggles at may pinalilipad na drone.
pub const F_FPV: u16 = 8192;

pub fn pack_stance(crouch: f32, prone: f32) -> u8 {
    if prone > 0.0 { 100 + (prone * 100.0) as u8 } else { (crouch * 100.0) as u8 }
}
pub fn unpack_stance(s: u8) -> (f32, f32) {
    if s > 100 { (1.0, (s - 100) as f32 / 100.0) } else { (s as f32 / 100.0, 0.0) }
}

pub fn pack_pos(p: Vec3) -> [i32; 3] {
    (p * 100.0).round().to_array().map(|v| v as i32)
}
pub fn unpack_pos(p: [i32; 3]) -> Vec3 {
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
    pub squad: u8,
    pub look: u8,
    pub bot: bool,
    pub alive: bool,
    pub kills: u16,
    pub deaths: u16,
    pub ping: u16,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Naghihintay ng players; walang tama ang putok.
    Lobby,
    /// Nasa eroplano o tumatalon pa.
    Drop,
    Playing,
    Ended(Option<u8>),
}

/// Lumiliit na ligtas na lugar. Ang laki ngayon ay kinukuwenta mula sa oras.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub from: (Vec2, f32),
    pub to: (Vec2, f32),
    /// Server tick kung kailan magsisimula at matatapos ang pagliit.
    pub start: u32,
    pub end: u32,
    pub stage: u8,
    pub dps: f32,
}
impl Zone {
    pub fn now(&self, tick: f32) -> (Vec2, f32) {
        let k = ((tick - self.start as f32) / (self.end as f32 - self.start as f32).max(1.0)).clamp(0.0, 1.0);
        (self.from.0.lerp(self.to.0, k), self.from.1 + (self.to.1 - self.from.1) * k)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Cause {
    Gun(WeaponId),
    Zone,
    Fall,
    /// Nasagasaan o sumabog ang sasakyan.
    Car(Ride),
    /// Nabagsakan ng gumuhong gusali.
    Guho,
    /// Ang bomba ng Bomb Site.
    Bomba,
}

/// Nakalagay na C4 o trip bomb. Kapag nakadikit sa sasakyan, ang `a` at `n` ay ayon sa sasakyan.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct NetBomba {
    pub id: u16,
    pub by: PlayerId,
    pub c4: bool,
    pub a: Vec3,
    pub b: Vec3,
    pub n: Vec3,
    pub car: Option<u8>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMsg {
    /// Server na maraming room: pumili o gumawa muna bago makapaglaro.
    Rooms { server: String, list: Vec<RoomInfo>, online: u16 },
    /// Nasa room na ito ka na. May code lang kung private. Ipinapadala ulit kapag nagpalit ng host.
    InRoom { name: String, code: Option<String>, host: bool },
    /// Hindi natuloy ang hiningi.
    Denied(String),
    Snapshot(Snapshot),
    Welcome { id: PlayerId, server: String },
    Roster(Vec<PlayerInfo>),
    Left(PlayerId),
    Match { phase: Phase, alive: u8, squads: u8, seconds: u16 },
    /// Eroplano: simula, direksyon at tick nang pumasok. `cargo` = may dalang supply crate, walang sakay.
    Plane { from: Vec3, dir: Vec3, tick: u32, cargo: bool },
    /// Bago o binagong supply crate.
    Crate { id: u8, k: Krate },
    Zone(Zone),
    /// Kalagayan ng laban kapag hindi Battle Royale.
    Laban(Laban),
    /// Natapos ang round: sino ang nanalo at bakit.
    Round { win: u8, why: Dahilan },
    /// Patay ka; babalik ka sa tick na ito.
    Balik { tick: u32 },
    /// Mga gamit sa paligid: idagdag at alisin.
    Loot { add: Vec<Loot>, del: Vec<u16> },
    Spawned { id: PlayerId },
    /// `at` = kung saan natumba.
    Kill { killer: Option<PlayerId>, victim: PlayerId, cause: Cause, head: bool, at: Vec3 },
    /// Nakadown ang isang player; `secs` = tagal bago maubusan ng dugo.
    Down { by: Option<PlayerId>, victim: PlayerId, cause: Cause, head: bool, at: Vec3, secs: f32 },
    /// Nakabangon.
    Up { id: PlayerId, by: PlayerId },
    /// Sinimulan (tick) o natigil (None) ang pagbuhay kay `id`. Sa squad lang ipinapadala.
    Help { id: PlayerId, by: PlayerId, tick: Option<u32> },
    /// Para sa bumaril: hit marker.
    Hit { part: Part, killed: bool, damage: u8 },
    /// Para sa tinamaan: direksyon ng pinanggalingan.
    Hurt { from: Option<Vec3>, damage: u8 },
    /// Putok ng iba. Ang client ang nagpapalipad ng bala sa screen; `flesh` ay para sa patalim lang.
    Shot { id: PlayerId, weapon: WeaponId, origin: Vec3, dir: Vec3, flesh: bool },
    /// `size`: 1 = granada.
    Boom { pos: Vec3, size: f32 },
    Smoke { pos: Vec3 },
    /// Lahat ng nakalagay na bomba ngayon.
    Bomba(Vec<NetBomba>),
    Horn { car: u8 },
    /// Bomba ng makina ng jeep.
    Rev { car: u8 },
    /// Kumalat ang apoy ng molotov dito.
    Fire { pos: Vec3 },
    /// Nasira ang puno o kubong ito: direksyon ng tulak (radians), at kung nasunog muna bago gumuho.
    Sira { id: u16, yaw: f32, sunog: bool },
    /// Nagliliyab na ang kubong ito mula sa tick na ito.
    Liyab { id: u16, tick: u32 },
    /// Lahat ng sira na sa labang ito; ang wala rito ay buo.
    MgaSira(Vec<(u16, f32)>),
    /// Nawasak na bahagi ng gusali `g`: ang mga tinamaan sa may `at`, at ang mga gumuho dahil nawalan ng suporta. (simula, ilan)
    Wasak { g: u16, at: Vec3, tama: Vec<(u16, u8)>, guho: Vec<(u16, u8)> },
    /// Lahat ng wala na sa bawat gusali sa labang ito.
    MgaWasak(Vec<(u16, Vec<(u16, u8)>)>),
    Sky(Sky),
    /// Boses ng malapit na player.
    Voice { id: PlayerId, seq: u16, data: Vec<u8> },
    /// May napulot nang kusa.
    Got { item: Item, n: u16 },
    /// Ikaw ay natapos: pwesto, ilan lahat, kills.
    Result { place: u8, of: u8, kills: u16 },
    Chat { from: String, squad: u8, text: String },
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
