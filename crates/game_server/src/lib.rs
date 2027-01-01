//! Authoritative game server ng Battle Royale. Ginagamit din ng client bilang "Practice" server sa loob ng sariling proseso.
pub mod bot;
mod laro;
mod master;
pub mod nav;
mod rooms;
mod salakay;

use bot::{Bot, Scene, Seen};
use nav::{Grid, Nav};
use rand::Rng;
use bytes::Bytes;
use renet::{ChannelConfig, ConnectionConfig, SendType};
use shared::net::*;
use shared::*;
use std::collections::{HashSet, VecDeque};
use std::net::SocketAddr;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct Config {
    pub name: String,
    pub bind: SocketAddr,
    /// host:port na ipapakita sa server list
    pub public: String,
    /// Kabuuang players na pupunan ng bots.
    pub fill: usize,
    /// Ilan bawat squad (1 = kanya-kanya).
    pub squad: usize,
    /// Segundo ng paghihintay bago lumipad ang eroplano.
    pub lobby: f32,
    pub skill: f32,
    /// Kapag may master, kailangan ng join token para makapasok.
    pub master: Option<String>,
    pub official_key: Option<String>,
    /// None = pabago-bago bawat laban.
    pub sky: Option<Sky>,
    /// Tanke ba ang hulog ng eroplano; None = paminsan-minsan.
    pub tank: Option<bool>,
    /// 0 = iisang laban para sa lahat. Kung hindi, ganito karaming room ang puwedeng gawin ng mga player.
    pub rooms: usize,
    /// Kabuuang koneksyon sa server na maraming room.
    pub max_players: usize,
    /// Pinakamaraming tao sa isang laban.
    pub seats: usize,
    /// Host ang magsisimula ng laban, hindi ang orasan.
    pub hold: bool,
    pub laro: Laro,
    /// Alin sa maliliit na mapa; ANY_MAP = pabago-bago.
    pub arena: u8,
}
impl Default for Config {
    fn default() -> Self {
        Config {
            name: "Kampilan Server".into(),
            bind: ([0, 0, 0, 0], DEFAULT_PORT).into(),
            public: format!("127.0.0.1:{DEFAULT_PORT}"),
            fill: 40,
            squad: 1,
            lobby: 30.0,
            skill: 0.5,
            master: None,
            sky: None,
            tank: None,
            rooms: 0,
            max_players: 500,
            seats: MAX_PLAYERS,
            hold: false,
            laro: Laro::Royale,
            arena: ANY_MAP,
            official_key: None,
        }
    }
}

pub fn connection_config() -> ConnectionConfig {
    let ch = || {
        vec![
            ChannelConfig { channel_id: CH_UNRELIABLE, max_memory_usage_bytes: 5 << 20, send_type: SendType::Unreliable },
            ChannelConfig {
                channel_id: CH_RELIABLE,
                max_memory_usage_bytes: 5 << 20,
                send_type: SendType::ReliableOrdered { resend_time: Duration::from_millis(200) },
            },
        ]
    };
    ConnectionConfig { available_bytes_per_tick: 60_000, server_channels_config: ch(), client_channels_config: ch() }
}

pub fn unix_now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

const HISTORY: usize = 64;
/// Pinakamatagal na babalikan ng lag compensation (400 ms).
const MAX_REWIND: f32 = 24.0;
/// (hintay, pagliit, radius, pinsala bawat segundo)
const STAGES: [(f32, f32, f32, f32); 6] = [(95.0, 70.0, 600.0, 1.0), (60.0, 50.0, 320.0, 2.0), (45.0, 45.0, 165.0, 4.0), (35.0, 40.0, 75.0, 7.0), (25.0, 35.0, 28.0, 10.0), (18.0, 40.0, 0.5, 14.0)];
/// Layo kung saan ipinapadala ang mga gamit at ibang players.
const LOOT_R: f32 = 85.0;
const SEE_R: f32 = 460.0;

struct Player {
    name: String,
    squad: u8,
    look: u8,
    client: Option<u64>,
    account: Option<i64>,
    bot: Option<Bot>,
    sim: PlayerSim,
    hp: f32,
    alive: bool,
    /// Sumali habang may laban na: manonood muna.
    late: bool,
    queue: VecDeque<Input>,
    last_seq: u32,
    starve: u32,
    kills: u16,
    place: u8,
    history: [Option<Pose>; HISTORY],
    last_chat: f32,
    fired: f32,
    watch: Option<u8>,
    view: Vec3,
    known: HashSet<u16>,
    /// Kusang pamumulot, at mga binitawan niyang hindi muna dapat pulutin ulit.
    auto: bool,
    tossed: Vec<(u16, u32)>,
    /// Tick ng huling pagkasagasa.
    ran: u32,
    voice: (u32, u16),
    /// Kung nakadown: sino ang nagpabagsak at paano.
    fell: Option<Fell>,
    /// Ilang beses nang nadown sa laban na ito; paikli nang paikli ang oras.
    downs: u8,
    /// Binubuhay na kakampi, at ilang segundo na.
    helping: Option<(u8, f32)>,
    /// Huling pindot.
    held: u16,
    // para sa maliliit na mapa: bilang ng namatay, klase, panig, tick ng pagbalik, hanggang kailan hindi tinatablan, at huling tama
    deaths: u16,
    klase: u8,
    panig: Option<u8>,
    balik: Option<u32>,
    /// Invasion: pinili niyang babalikan; sa bot, ang lugar na inaasikaso.
    saan: u8,
    shield: u32,
    masakit: u32,
}
#[derive(Clone, Copy)]
struct Fell {
    by: Option<u8>,
    cause: Cause,
    head: bool,
}

struct Parked {
    car: Car,
    paint: u8,
    hp: f32,
    seats: [Option<u8>; SEATS],
    /// Tick kung kailan huling gumalaw o may sakay.
    awake: u32,
    /// Sino ang huling nanakit, at kailan sasabog kapag nasusunog na.
    by: Option<u8>,
    burn: Option<u32>,
    /// Tick ng huling bangga; isang bangga lang ang bilang bawat kalahating segundo.
    crash: u32,
    /// Natitirang bala sa sinturon ng machine gun sa bubong.
    belt: u16,
}

/// Layo (m) mula sa putok ng kanyon ng tanke na tiyak na patay.
const KANYON_PATAY: f32 = 5.0;
/// Bala o rocket sa hangin.
struct Lipad {
    by: u8,
    squad: u8,
    /// Gaano kahuli (ticks) ang nakikita ng bumaril. Doon sa oras na iyon sinusubok ang tama sa buong lipad,
    /// kaya ang nasa screen niya ang tinatamaan.
    lag: f32,
    /// Sariling sasakyan: hindi tinatamaan.
    mine: Option<usize>,
    from: Vec3,
    b: Bala,
}

/// Patag na lapit sa isang bagay: posisyon at yaw ng sasakyang `far` metro ang layo, nakaharap dito at walang ibang sagabal.
fn approach(g: &Game, m: &Marupok, far: f32) -> Option<(Vec3, f32)> {
    let mid = ((m.min + m.max) * 0.5).with_y(0.0);
    (0..16).map(|k| k as f32 * 0.3927).find_map(|yaw| {
        let f = look_dir(yaw, 0.0);
        let from = mid - f * far;
        let h = |d: f32| { let p = from + f * d; g.world.height(p.x, p.z) };
        let flat = (0..=(far as i32 + 6)).all(|d| (h(d as f32) - h(0.0)).abs() < 0.045 * d as f32 + 0.05 && h(d as f32) > 0.8);
        let id = g.world.marupok.iter().position(|x| x.min == m.min).unwrap() as u16;
        let clear = (0..=far as i32).all(|d| { let p = from + f * d as f32; let y = h(d as f32); g.world.push_but(p, 2.4, y + 0.4, y + 3.0, &[id]).0 == Vec2::ZERO });
        (flat && clear).then_some((from.with_y(h(0.0)), yaw))
    })
}

/// C4 o trip bomb na nakalagay na. `mula` = tick nang ilagay; `putok` = tick kung kailan sasabog.
struct Bomba {
    b: NetBomba,
    squad: u8,
    mula: u32,
    putok: Option<u32>,
}

struct Game {
    cfg: Config,
    world: Arc<World>,
    nav: Nav,
    players: [Option<Player>; MAX_PLAYERS],
    frags: Vec<(u16, u8, WeaponId, Frag)>,
    /// Apoy: gitna, hanggang anong tick, at kung sino ang bumato.
    fires: Vec<(Vec3, u32, u8)>,
    /// Mga puno at kubong nasira na (at direksyon), at mga kubong nagliliyab (mula anong tick, at kanino).
    sira: Vec<(u16, f32)>,
    liyab: Vec<(u16, u32, u8)>,
    /// Mga drone na wala nang piloto at bumabagsak: may-ari, squad, at ang drone.
    hulog: Vec<(u8, u8, Drone)>,
    next_drone: u8,
    sky: Sky,
    smokes: Vec<(Vec3, u32)>,
    bomba: Vec<Bomba>,
    bomba_bago: bool,
    shells: Vec<Lipad>,
    crates: Vec<Krate>,
    /// Kailan darating ang susunod na eroplano ng supply crate.
    supply: u32,
    /// Crate na dala ng eroplano: ibabagsak pagdating ng tick na ito.
    cargo: Option<Krate>,
    next_frag: u16,
    loot: Vec<Option<Loot>>,
    cars: Vec<Parked>,
    tick: u32,
    left: f32,
    /// Pinindot na ng host ang simula.
    go: bool,
    phase: Phase,
    zone: Zone,
    plane: Option<ServerMsg>,
    out: Vec<(To, bool, ServerMsg)>,
    results: Vec<api::MatchResult>,
    laban: Laban,
    lihim: laro::Lihim,
}

/// Mas madalas ang maaraw kaysa sa ulan.
fn pick_sky(fixed: Option<Sky>) -> Sky {
    fixed.unwrap_or_else(|| match rand::rng().random_range(0..100) {
        0..=37 => Sky::Araw,
        38..=64 => Sky::Hamog,
        65..=82 => Sky::Kulimlim,
        _ => Sky::Ulan,
    })
}

/// Pinakamalapit na agwat ng alambre (a-b) at ng katawan (p-q): puwesto sa alambre (0-1) at layo.
fn lapit(a: Vec3, b: Vec3, p: Vec3, q: Vec3) -> (f32, f32) {
    let (u, v, w) = (b - a, q - p, a - p);
    let (uu, uv, vv, uw, vw) = (u.dot(u).max(1e-6), u.dot(v), v.dot(v).max(1e-6), u.dot(w), v.dot(w));
    let den = uu * vv - uv * uv;
    let mut s = if den > 1e-6 { ((uv * vw - vv * uw) / den).clamp(0.0, 1.0) } else { 0.0 };
    let t = ((uv * s + vw) / vv).clamp(0.0, 1.0);
    s = ((uv * t - uw) / uu).clamp(0.0, 1.0);
    (s, (a + u * s).distance(p + v * t))
}

/// Ano ang unang tinamaan.
#[derive(Clone, Copy)]
enum Hit {
    Body(usize, Part),
    Car(usize),
    Bomba(usize),
    Wall,
}
fn mult(w: WeaponId, part: Part) -> f32 {
    match part {
        Part::Head => w.stats().head_mult,
        Part::Body => 1.0,
        Part::Legs => 0.75,
    }
}

enum To {
    All,
    One(u8),
    /// Sa loob ng layo, maliban sa isa.
    Near(Vec3, f32, u8),
}

const BOT_NAMES: [&str; 60] = [
    "Kidlat", "Agila", "Bagwis", "Sibat", "Habagat", "Balaraw", "Tamaraw", "Alon", "Kulog", "Magiting", "Silakbo", "Unos", "Bathala", "Malakas", "Maganda", "Haribon", "Buwaya", "Banoy", "Lawin", "Sagisag", "Makisig", "Bulalakaw",
    "Himagsik", "Dalisay", "Mayumi", "Hiraya", "Sinag", "Anino", "Kalasag", "Kampupot", "Sampaguita", "Tikbalang", "Kapre", "Diwata", "Marikit", "Hamog", "Ulan", "Baha", "Bagyo", "Lindol", "Apoy", "Uling", "Bakal", "Tanso", "Ginto", "Pilak",
    "Perlas", "Dagat", "Bundok", "Gubat", "Ilog", "Laguna", "Sultan", "Datu", "Rajah", "Maharlika", "Timawa", "Bayani", "Katipon", "Supremo",
];

/// Pansamantalang hinto ng laro sa sariling proseso; para lang sa `--demo` ng client.
pub static PAUSE: AtomicBool = AtomicBool::new(false);
/// Hindi tinatablan ang totoong player; para rin sa `--demo`.
pub static GOD: AtomicBool = AtomicBool::new(false);
/// Pang-test: sa halip na eroplano, magsisimula ang mga tao sa tabi ng unang jeep.
pub static NEAR_CAR: AtomicBool = AtomicBool::new(false);
/// Pang-test: tanke sa daan, may jeep at mga kalaban sa harap nito.
pub static TANGHAL: AtomicBool = AtomicBool::new(false);
/// Pang-test: ibigay sa mga tao ang armas na may ganitong numero (255 = wala).
pub static GIFT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(255);
/// Pang-test (`--demo-wasak`): 1 jeep sa harap ng puno, 2 jeep sa harap ng kubo, 3 nagliliyab na kubo, 4 tanke, 5 malaking puno, 6 pasabugin ang tanke.
pub static EKSENA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// Saan dapat tumingin sa eksenang iyon (bits ng f32).
pub static TINGIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Segundo mula sa pagliyab ng kubo hanggang sa pagguho nito.
const LIYAB: f32 = 17.0;
/// Segundo mula sa paglipad hanggang sa unang supply crate, at ang pagitan ng mga kasunod.
const SUPPLY: (f32, f32) = (70.0, 85.0);
/// Mga crate na nakalapag na sa umpisa.
const CACHES: usize = 26;

pub use rooms::run;

impl Game {
    #[cfg(test)]
    fn new(cfg: Config) -> Game {
        let world = Arc::new(World::isla());
        let grid = Arc::new(Grid::new(&world));
        Game::with(cfg, world, grid)
    }
    fn with(cfg: Config, world: Arc<World>, grid: Arc<Grid>) -> Game {
        let nav = Nav::with(grid);
        let world = Arc::new(world.fork());
        let cfg_sky = pick_sky(cfg.sky);
        let idle = Zone { from: (Vec2::ZERO, 1400.0), to: (Vec2::ZERO, 1400.0), start: 0, end: 1, stage: 0, dps: 0.0 };
        let mut g = Game {
            laban: Laban::default(), lihim: Default::default(), left: cfg.lobby, go: false, cfg, world, nav, players: std::array::from_fn(|_| None), frags: vec![], fires: vec![], sira: vec![], liyab: vec![], hulog: vec![], next_drone: 0, sky: cfg_sky, smokes: vec![], bomba: vec![], bomba_bago: false, shells: vec![], crates: vec![], supply: u32::MAX, cargo: None, next_frag: 0, loot: vec![], cars: vec![], tick: 0, phase: Phase::Lobby, zone: idle, plane: None, out: vec![], results: vec![],
        };
        if !g.royale() {
            // ang unang panig ang mauunang sumalakay; nagpapalitan bawat laban
            g.laban.attack = 1;
            g.pili_mapa();
        }
        g
    }

    fn humans(&self) -> usize {
        self.players.iter().flatten().filter(|p| p.client.is_some()).count()
    }
    fn bots(&self) -> usize {
        self.players.iter().flatten().filter(|p| p.bot.is_some()).count()
    }
    /// Sinimulan ng host.
    fn start(&mut self) {
        if self.phase == Phase::Lobby && !self.go {
            self.go = true;
            self.left = 6.0;
            self.match_state();
        }
    }
    /// Lahat ng ipapadala sa tick na ito, naka-encode na: (client, channel, laman).
    fn flush(&mut self) -> Vec<(u64, u8, Bytes)> {
        let mut out = vec![];
        for (to, reliable, m) in std::mem::take(&mut self.out) {
            let ch = if reliable { CH_RELIABLE } else { CH_UNRELIABLE };
            let mut bytes: Option<Bytes> = None;
            for (i, p) in self.players.iter().enumerate() {
                let Some((p, cid)) = p.as_ref().and_then(|p| Some((p, p.client?))) else { continue };
                let ok = match &to {
                    To::All => true,
                    To::One(id) => *id as usize == i,
                    To::Near(at, r, but) => *but as usize != i && p.view.distance(*at) < *r,
                };
                if ok {
                    out.push((cid, ch, bytes.get_or_insert_with(|| encode(&m).into()).clone()));
                }
            }
        }
        if self.tick % 2 == 0 {
            for (id, s) in self.snapshots() {
                if let Some(cid) = self.players[id as usize].as_ref().and_then(|p| p.client) {
                    out.push((cid, CH_UNRELIABLE, encode(&ServerMsg::Snapshot(s)).into()));
                }
            }
        }
        out
    }

    fn add(&mut self, name: String, client: Option<u64>, account: Option<i64>, bot: Option<Bot>) -> Option<u8> {
        let id = self.players.iter().position(|p| p.is_none())?;
        let look = rand::rng().random_range(0..LOOKS.len()) as u8;
        self.players[id] = Some(Player {
            name, squad: id as u8, look, client, account, bot, sim: PlayerSim::spawn(Vec3::ZERO, Vec3::ZERO, Mode::Walk), hp: 100.0, alive: false, late: false, queue: VecDeque::new(), last_seq: 0, starve: 0, kills: 0, place: 0,
            history: [None; HISTORY], last_chat: -9.0, fired: -9.0, watch: None, view: Vec3::ZERO, known: HashSet::new(), auto: true, tossed: vec![], ran: 0, voice: (0, 0), fell: None, downs: 0, helping: None, held: 0, deaths: 0, klase: 0, panig: None, balik: None, saan: KAHIT_SAAN, shield: 0, masakit: 0,
        });
        if self.phase == Phase::Lobby {
            self.lobby_spawn(id);
        } else if !self.royale() {
            self.sumali(id);
        } else {
            self.players[id].as_mut().unwrap().late = true;
        }
        Some(id as u8)
    }

    /// Sa plaza ng bayan naghihintay ang lahat.
    fn lobby_spawn(&mut self, id: usize) {
        if !self.cfg.laro.malaki() {
            return self.isalang(id);
        }
        let mut rng = rand::rng();
        let c = self.world.pois[0].1 + Vec3::new(-28.0, 0.0, 4.0);
        for _ in 0..60 {
            let p = c + Vec3::new(rng.random_range(-26.0..26.0), 0.0, rng.random_range(-9.0..11.0));
            let p = p.with_y(self.world.height(p.x, p.z) + 0.03);
            if !self.world.overlaps(p - Vec3::new(0.4, -0.05, 0.4), p + Vec3::new(0.4, 1.8, 0.4)) {
                let q = self.players[id].as_mut().unwrap();
                q.sim = PlayerSim::spawn(p, Vec3::ZERO, Mode::Walk);
                q.sim.yaw = rng.random_range(-3.0..3.0);
                (q.alive, q.hp, q.late, q.kills, q.place, q.watch) = (true, 100.0, false, 0, 0, None);
                (q.fell, q.downs, q.helping) = (None, 0, None);
                q.history = [None; HISTORY];
                self.out.push((To::All, true, ServerMsg::Spawned { id: id as u8 }));
                return;
            }
        }
    }

    fn remove(&mut self, id: usize) {
        self.shells.retain(|l| l.by as usize != id);
        self.hulog.retain(|h| h.0 as usize != id);
        self.alight(id, true);
        if !self.royale() {
            self.laglag_bomba(id);
        } else if self.players[id].as_ref().is_some_and(|p| p.alive) && matches!(self.phase, Phase::Drop | Phase::Playing) {
            self.spill(id);
        }
        // Karaniwang umaalis agad ang natalo: ibigay na ang EXP niya ngayon. Walang EXP ang umaalis nang buhay.
        if self.royale() && matches!(self.phase, Phase::Drop | Phase::Playing)
            && let Some(p) = self.players[id].as_ref().filter(|p| !p.alive && !p.late)
            && let Some(account_id) = p.account
        {
            let one = api::MatchPlayer { account_id, kills: p.kills as i32, deaths: 1, won: false };
            self.results.push(api::MatchResult { address: self.cfg.public.clone(), players: vec![one] });
        }
        let squad = self.players[id].as_ref().map(|p| p.squad);
        self.players[id] = None;
        for f in self.players.iter_mut().flatten().filter_map(|p| p.fell.as_mut()) {
            if f.by == Some(id as u8) {
                f.by = None;
            }
        }
        self.out.push((To::All, true, ServerMsg::Left(id as u8)));
        if let Some(s) = squad.filter(|_| self.royale()) {
            self.collapse(s);
        }
        self.check_end();
    }

    /// Panatilihing `fill` ang kabuuan habang nasa lobby.
    fn fill_bots(&mut self) {
        if self.phase != Phase::Lobby {
            if !self.royale() && self.phase == Phase::Playing { self.punuan() }
            return;
        }
        let want = self.cfg.fill.min(if self.royale() { MAX_PLAYERS } else { self.cfg.seats.min(self.cfg.laro.max() as usize) });
        while self.players.iter().flatten().count() > want {
            let Some(i) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some())) else { break };
            self.remove(i);
        }
        while self.players.iter().flatten().count() < want {
            if !self.add_bot() {
                break;
            }
        }
        self.squads();
        self.roster(&[]);
    }
    fn add_bot(&mut self) -> bool {
            let free: Vec<&str> = BOT_NAMES.iter().copied().filter(|n| !self.players.iter().flatten().any(|p| p.name == *n)).collect();
            let name = free.get(rand::rng().random_range(0..free.len().max(1))).map_or("Bot".to_string(), |n| n.to_string());
            let skill = (self.cfg.skill + rand::rng().random_range(-0.25..0.25)).clamp(0.0, 1.0);
            self.add(name, None, None, Some(Bot::new(skill))).is_some()
    }

    /// Hatiin sa squad: magkakasama muna ang mga totoong tao.
    fn squads(&mut self) {
        if !self.royale() {
            return self.hati();
        }
        let n = self.cfg.squad.clamp(1, 4);
        let mut ids: Vec<usize> = (0..MAX_PLAYERS).filter(|i| self.players[*i].is_some()).collect();
        ids.sort_by_key(|i| self.players[*i].as_ref().unwrap().bot.is_some());
        for (k, i) in ids.into_iter().enumerate() {
            self.players[i].as_mut().unwrap().squad = (k / n) as u8;
        }
    }

    fn join(&mut self, client: u64, data: Option<[u8; 256]>) -> bool {
        // galing sa master ang user data kapag secure, kaya mapagkakatiwalaan ang account
        let (mut account, mut name) = (None, format!("Player{}", client % 1000));
        if self.cfg.master.is_some()
            && let Some(d) = data
        {
            account = Some(i64::from_le_bytes(d[..8].try_into().unwrap()));
            let n = (d[8] as usize).min(24);
            name = String::from_utf8_lossy(&d[9..9 + n]).into_owned();
        }
        if self.humans() >= self.cfg.seats {
            return false;
        }
        if self.players.iter().all(|p| p.is_some()) {
            let Some(b) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some())) else { return false };
            self.remove(b);
        }
        let Some(id) = self.add(name.clone(), Some(client), account, None) else { return false };
        log::info!("{name} joined as #{id}");
        self.out.push((To::One(id), true, ServerMsg::Welcome { id, server: self.cfg.name.clone() }));
        self.fill_bots();
        self.roster(&[]);
        self.match_state();
        self.out.push((To::One(id), true, ServerMsg::Zone(self.zone)));
        self.out.push((To::One(id), true, ServerMsg::Sky(self.sky)));
        self.sabihin_laban();
        self.out.push((To::One(id), true, ServerMsg::MgaSira(self.sira.clone())));
        let holes = (0..self.world.gusali.len()).filter(|g| self.world.may_butas(*g)).map(|g| (g as u16, hanay(&self.world.mga_wala(g)))).collect();
        self.out.push((To::One(id), true, ServerMsg::MgaWasak(holes)));
        self.bomba_bago = true;
        for (k, tick, _) in &self.liyab {
            self.out.push((To::One(id), true, ServerMsg::Liyab { id: *k, tick: *tick }));
        }
        if let Some(p) = &self.plane {
            self.out.push((To::One(id), true, p.clone()));
        }
        for (k, c) in self.crates.iter().enumerate() {
            self.out.push((To::One(id), true, ServerMsg::Crate { id: k as u8, k: *c }));
        }
        true
    }

    fn leave(&mut self, client: u64) {
        if let Some(i) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.client == Some(client))) {
            self.remove(i);
            self.fill_bots();
        }
    }

    fn message(&mut self, client: u64, m: ClientMsg) {
        let Some(id) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.client == Some(client))) else { return };
        let secure = self.cfg.master.is_some();
        let now = self.tick as f32 * DT;
        let p = self.players[id].as_mut().unwrap();
        match m {
            ClientMsg::Inputs(list) => {
                for i in list.into_iter().take(20) {
                    let newest = p.queue.back().map_or(p.last_seq, |q| q.seq);
                    if i.seq > newest && p.queue.len() < 24 {
                        p.queue.push_back(i);
                    }
                }
            }
            ClientMsg::Hello { name, look, auto } => {
                p.auto = auto;
                // hindi nagpapalit ng anyo sa gitna ng laban
                if !p.alive || !matches!(self.phase, Phase::Playing | Phase::Drop) {
                    p.look = look.min(LOOKS.len() as u8 - 1);
                }
                let n: String = name.chars().filter(|c| !c.is_control()).take(16).collect();
                if !secure && !n.trim().is_empty() {
                    p.name = n.trim().to_string();
                }
                self.roster(&[]);
            }
            ClientMsg::Pick(loot) => {
                self.pick(id, loot);
            }
            ClientMsg::Room(_) => {}
            ClientMsg::Klase(k) => p.klase = k.min(KLASE.len() as u8 - 1),
            ClientMsg::Saan(k) => p.saan = if (k as usize) < LUGAR { k } else { KAHIT_SAAN },
            ClientMsg::Panig => self.lipat_panig(id),
            ClientMsg::Open(k) => self.open(id, k as usize),
            ClientMsg::Fly(true) => self.lipad(id),
            ClientMsg::Fly(false) => self.bitaw(id),
            ClientMsg::Board(car) => self.board(id, car as usize),
            ClientMsg::Auto(on) => p.auto = on,
            ClientMsg::Shift(seat) => self.shift(id, seat),
            ClientMsg::Voice { seq, data } => {
                // hanggang 60 piraso bawat segundo, at maliliit lang
                if p.voice.0 != self.tick / 60 {
                    p.voice = (self.tick / 60, 0);
                }
                p.voice.1 += 1;
                if p.alive && p.voice.1 <= 60 && data.len() <= 300 {
                    let at = p.view;
                    self.out.push((To::Near(at, VOICE_R, id as u8), false, ServerMsg::Voice { id: id as u8, seq, data }));
                }
            }
            ClientMsg::Drop(slot) => {
                if p.alive && !p.sim.down && p.sim.mode == Mode::Walk && slot < 3 && let Some(w) = p.sim.slots[slot as usize].take() {
                    let n = std::mem::take(&mut p.sim.mag[slot as usize]);
                    p.sim.reload = 0.0;
                    p.sim.sort_throw();
                    let at = p.sim.pos + look_dir(p.sim.yaw, 0.0) * 0.7;
                    let l = self.lay(at, Item::Gun(w), n);
                    let until = self.tick + 600;
                    self.players[id].as_mut().unwrap().tossed.extend(l.map(|l| (l, until)));
                }
            }
            ClientMsg::Chat(text) => {
                let text: String = text.chars().filter(|c| !c.is_control()).take(120).collect();
                if now - p.last_chat > 0.7 && !text.trim().is_empty() {
                    p.last_chat = now;
                    let m = ServerMsg::Chat { from: p.name.clone(), squad: p.squad, text };
                    self.out.push((To::All, true, m));
                }
            }
        }
    }

    // ---- gamit sa lupa ----

    fn lay(&mut self, at: Vec3, item: Item, n: u16) -> Option<u16> {
        let y = self.world.floor(at, 0.05, at.y + 0.5).max(-0.1);
        let i = self.loot.iter().position(|l| l.is_none()).unwrap_or_else(|| {
            self.loot.push(None);
            self.loot.len() - 1
        });
        if i < u16::MAX as usize {
            // bagong id sa bawat paglatag, para hindi maghalo sa lumang alam ng clients
            for p in self.players.iter_mut().flatten() {
                p.known.remove(&(i as u16));
            }
            self.loot[i] = Some(Loot { id: i as u16, item, n, pos: pack_pos(at.with_y(y + 0.02)) });
            return Some(i as u16);
        }
        None
    }
    fn spill(&mut self, id: usize) {
        let s = &self.players[id].as_ref().unwrap().sim;
        let (at, items) = (s.pos, s.spill());
        let n = items.len().max(1) as f32;
        for (k, (i, c)) in items.into_iter().enumerate() {
            let a = k as f32 / n * std::f32::consts::TAU + 0.4;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            let r = if self.world.line_of_sight(at + Vec3::Y * 0.6, at + Vec3::Y * 0.6 + d * 1.0) { 0.85 } else { 0.25 };
            self.lay(at + d * r, i, c);
        }
    }
    fn pick(&mut self, id: usize, loot: u16) -> bool {
        let Some(l) = self.loot.get(loot as usize).copied().flatten() else { return false };
        let p = self.players[id].as_mut().unwrap();
        let at = unpack_pos(l.pos);
        if !p.alive || p.sim.down || p.sim.mode != Mode::Walk || at.distance(p.sim.pos + Vec3::Y * 0.6) > 3.4 || p.sim.room(l.item, l.n) == 0 {
            return false;
        }
        let left = p.sim.take(l.item, l.n);
        self.loot[loot as usize] = None;
        for (i, n) in left {
            let l = self.lay(at, i, n);
            let until = self.tick + 1200;
            self.players[id].as_mut().unwrap().tossed.extend(l.map(|l| (l, until)));
        }
        true
    }
    /// Kusang pamumulot ng bala, gamot, at mas magandang gamit sa paanan.
    fn auto_loot(&mut self) {
        for id in 0..MAX_PLAYERS {
            if (id as u32 + self.tick) % 6 != 0 {
                continue;
            }
            let Some(p) = self.players[id].as_mut().filter(|p| p.client.is_some() && p.auto && p.alive && !p.sim.down && p.sim.mode == Mode::Walk) else { continue };
            let now = self.tick;
            p.tossed.retain(|t| t.1 > now);
            let at = p.sim.pos;
            let best = self.loot.iter().flatten().filter(|l| {
                let q = unpack_pos(l.pos);
                (q.x - at.x).abs() < 1.7 && (q.z - at.z).abs() < 1.7 && (q.y - at.y).abs() < 1.3 && p.sim.wants(l.item, l.n) && !p.tossed.iter().any(|t| t.0 == l.id)
            }).min_by(|a, b| {
                // baril muna para malaman kung aling bala ang kukunin
                let k = |l: &Loot| unpack_pos(l.pos).distance(at) - matches!(l.item, Item::Gun(_)) as i32 as f32 * 5.0;
                k(a).total_cmp(&k(b))
            }).copied();
            let Some(l) = best else { continue };
            let eye = p.sim.eye();
            if !self.world.line_of_sight(eye, unpack_pos(l.pos) + Vec3::Y * 0.12) {
                p.tossed.push((l.id, now + 60));
                continue;
            }
            if self.pick(id, l.id) {
                self.out.push((To::One(id as u8), true, ServerMsg::Got { item: l.item, n: l.n }));
            }
        }
    }

    // ---- mga sasakyan ----

    fn fill_cars(&mut self) {
        let mut rng = rand::rng();
        self.cars.clear();
        for (kind, at, yaw) in self.world.cars.clone() {
            if self.cars.len() < 100 && (kind.uod() || rng.random_bool(0.8)) {
                self.cars.push(Parked { car: Car::park(kind, at.x, at.z, yaw, &self.world), paint: rng.random_range(0..kind.stats().paints), hp: kind.stats().hp, seats: [None; SEATS], awake: 0, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag });
            }
        }
    }
    fn board(&mut self, id: usize, car: usize) {
        let car_no = car;
        let p = self.players[id].as_mut().unwrap();
        if p.sim.mode == Mode::Ride {
            // 255 lang ang pagbaba, para hindi bumaba agad sa dobleng pindot
            if car == 255 {
                self.alight(id, false);
            }
            return;
        }
        let (alive, sim, sq) = (p.alive, p.sim, p.squad);
        let Some(c) = self.cars.get(car).filter(|c| c.hp > 0.0) else { return };
        let near = c.car.kind.stats().hull.iter().map(|(x, z)| c.car.at(*x, 0.0, *z).distance(sim.pos)).fold(f32::MAX, f32::min);
        if !alive || sim.down || sim.mode != Mode::Walk || sim.vault.is_some() || near > 3.2 {
            log::info!("#{id} could not board: alive {} {:?} distance {near:.1}", alive, sim.mode);
            return;
        }
        // nakataob: itayo muna
        if c.car.nakataob() || c.car.tayo {
            let mut car = c.seats[0].and_then(|d| self.players[d as usize].as_ref()).and_then(|p| p.sim.car).unwrap_or(c.car);
            (car.tayo, car.gulong) = (true, 0.0);
            let k = car_no;
            self.ilagay(k, car);
            return;
        }
        // huwag sumakay sa sasakyan ng kalaban
        let riders: Vec<u8> = c.seats.iter().flatten().copied().collect();
        if riders.iter().any(|r| self.players[*r as usize].as_ref().is_some_and(|q| q.squad != sq)) {
            return;
        }
        let c = &mut self.cars[car];
        // galing sa likod ng jeep na may driver: sumabit; kung hindi, unang bakanteng upuan
        let at = c.car.rot().inverse() * (sim.pos - c.car.pos);
        let n = c.car.kind.stats().seats.len();
        let mut order: Vec<usize> = (0..n).collect();
        if n > HANG as usize && at.z > 2.9 && c.seats[0].is_some() {
            let side = HANG as usize + (at.x < 0.0) as usize;
            order.retain(|i| *i < HANG as usize);
            order.splice(0..0, [side, HANG as usize * 2 + 1 - side]);
        }
        let Some(seat) = order.into_iter().find(|i| c.seats[*i].is_none()) else { return };
        c.seats[seat] = Some(id as u8);
        c.awake = self.tick;
        self.sit(id, car, seat as u8);
    }
    fn sit(&mut self, id: usize, car: usize, seat: u8) {
        let c = self.cars[car].car;
        self.bitaw(id);
        let s = &mut self.players[id].as_mut().unwrap().sim;
        s.mount = c.gunner(seat).then_some(self.cars[car].belt);
        s.cooldown = 0.5;
        (s.mode, s.seat, s.car, s.vault, s.aim, s.reload, s.heal, s.sprint) = (Mode::Ride, Some(Seat { car: car as u8, seat }), (seat == 0).then_some(c), None, 0.0, 0.0, 0.0, 0.0);
        s.pos = c.seat(seat);
        s.vel = Vec3::ZERO;
    }
    /// Bumaba. Sapilitan kapag namatay o umalis.
    fn alight(&mut self, id: usize, force: bool) {
        let Some(p) = self.players[id].as_mut() else { return };
        let Some(Seat { car, seat }) = p.sim.seat.take() else { return };
        let c = &mut self.cars[car as usize];
        c.belt = p.sim.mount.unwrap_or(c.belt);
        if let Some(mine) = p.sim.car.take() {
            c.car = mine;
        }
        let speed = c.car.speed.abs();
        let spot = c.car.exit(seat, &self.world);
        if spot.is_none() && !force {
            // walang mababaan: manatili
            p.sim.seat = Some(Seat { car, seat });
            p.sim.car = (seat == 0).then_some(c.car);
            return;
        }
        c.seats[seat as usize] = None;
        p.sim.mount = None;
        c.car.brake = false;
        c.awake = self.tick;
        p.sim.mode = Mode::Walk;
        p.sim.pos = spot.unwrap_or(c.car.pos + Vec3::Y * 0.3);
        p.sim.vel = c.car.vel() * 0.6;
        (p.sim.crouch, p.sim.grounded, p.sim.cooldown) = (1.0, false, 0.4);
        if speed > 9.0 && !force {
            self.damage(None, id, (speed - 9.0) * 6.0, Cause::Fall, Part::Legs, None);
        }
    }
    fn shift(&mut self, id: usize, seat: u8) {
        let Some(Seat { car, seat: old }) = self.players[id].as_ref().and_then(|p| p.sim.seat) else { return };
        let c = &mut self.cars[car as usize];
        if seat as usize >= c.car.kind.stats().seats.len() || c.seats[seat as usize].is_some() {
            return;
        }
        c.belt = self.players[id].as_ref().and_then(|p| p.sim.mount).unwrap_or(c.belt);
        if let Some(mine) = self.players[id].as_mut().unwrap().sim.car.take() {
            c.car = mine;
        }
        c.seats[old as usize] = None;
        c.seats[seat as usize] = Some(id as u8);
        self.sit(id, car as usize, seat);
    }
    fn add_car(&mut self, car: Car, paint: u8) {
        let hp = car.kind.stats().hp;
        self.cars.push(Parked { car, paint, hp, seats: [None; SEATS], awake: self.tick, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag });
    }
    /// Nasa loob ng nakabaluting sasakyan: hindi abot ng bala, sabog o apoy.
    fn sealed(&self, id: usize) -> bool {
        self.players[id].as_ref().and_then(|p| p.sim.seat).is_some_and(|s| s.seat == 0 && self.cars[s.car as usize].car.kind.armor())
    }
    fn hurt_car(&mut self, k: usize, dmg: f32, by: Option<u8>) {
        let c = &mut self.cars[k];
        if c.hp <= 0.0 {
            return;
        }
        c.hp -= dmg;
        c.awake = self.tick;
        c.by = by.or(c.by);
        if c.hp <= 0.0 {
            c.hp = 0.0;
            c.burn = None;
            let (at, by) = (c.car.pos + Vec3::Y * 0.9, c.by);
            for id in self.cars[k].seats.into_iter().flatten() {
                self.alight(id as usize, true);
                self.damage(by.map(|b| b as usize), id as usize, 200.0, Cause::Car(self.cars[k].car.kind), Part::Body, Some(at));
            }
            let kind = self.cars[k].car.kind;
            self.blast(by.map(|b| b as usize), at, Cause::Car(kind));
        } else if c.hp < c.car.kind.stats().hp * 0.12 && c.burn.is_none() {
            // nasusunog na: ilang segundo na lang
            c.burn = Some(self.tick + 60 * 5);
        }
    }
    fn step_cars(&mut self) {
        let live = matches!(self.phase, Phase::Playing | Phase::Drop);
        for k in 0..self.cars.len() {
            let driver = self.cars[k].seats[0].and_then(|d| self.players[d as usize].as_ref()).and_then(|p| p.sim.car);
            let c = &mut self.cars[k];
            match driver {
                Some(d) => c.car = d,
                None if c.car.speed != 0.0 || c.car.vy != 0.0 || self.tick < c.awake + 60 => {
                    let was = c.car;
                    c.car.step(0.0, 0.0, false, &self.world);
                    let (list, yaw): (Vec<u16>, f32) = (c.car.nasira(&was).collect(), was.yaw + if was.speed < 0.0 { std::f32::consts::PI } else { 0.0 });
                    for id in list { self.wasakin(id, yaw, false); }
                }
                None => {}
            }
            // mabigat na lumulusot sa dingding: butas ang bawat madaanan
            let c = self.cars[k].car;
            if c.lusot.iter().any(|l| *l >= GUSALI && *l != WALA) && (c.speed.abs() > 0.1 || c.steer != 0.0) {
                let st = c.kind.stats();
                for g in c.lusot.into_iter().filter(|l| *l >= GUSALI && *l != WALA).map(|l| (l - GUSALI) as usize).collect::<std::collections::HashSet<_>>() {
                    let mut list: Vec<u16> = st.hull.iter().flat_map(|(x, z)| {
                        let p = c.at(*x, 0.0, *z);
                        let r = st.radius + 0.12;
                        self.world.sagi(g, p + Vec3::new(-r, 0.45, -r), p + Vec3::new(r, st.tall + 0.15, r))
                    }).collect();
                    list.sort_unstable();
                    list.dedup();
                    let by = self.cars[k].seats[0].map(|d| d as usize);
                    self.gibain(g, list, c.at(0.0, 1.0, st.wheels[0].1), by);
                }
            }
            let c = &mut self.cars[k];
            if c.car.speed.abs() > 0.05 || driver.is_some() || c.car.gulong != 0.0 || c.car.tayo {
                c.awake = self.tick;
            }
            // nakataob na: tilapon ang nakasabit, at bumababa ang mga bot
            if c.car.nakataob() && c.car.gulong == 0.0 {
                for r in c.seats.into_iter().flatten().collect::<Vec<_>>() {
                    let p = self.players[r as usize].as_ref();
                    if p.is_some_and(|p| p.bot.is_some() || p.sim.seat.is_some_and(|s| s.seat >= HANG)) {
                        self.alight(r as usize, true);
                    }
                }
            }
            let c = &mut self.cars[k];
            if c.burn.is_some_and(|t| self.tick >= t) {
                self.hurt_car(k, 1e6, None);
            }
        }
        // banggaan ng dalawang sasakyan
        for a in 0..self.cars.len() {
            if self.cars[a].car.speed.abs() < 0.3 {
                continue;
            }
            for b in 0..self.cars.len() {
                if a == b || self.cars[a].car.pos.distance_squared(self.cars[b].car.pos) > 60.0 {
                    continue;
                }
                let (ca, cb) = (self.cars[a].car, self.cars[b].car);
                // lapat na ang motor sa ilalim ng tanke: hindi na ito sagabal
                if ca.kind.durog() && cb.kind.bike() && self.cars[b].hp <= 0.0 || cb.kind.durog() && ca.kind.bike() && self.cars[a].hp <= 0.0 {
                    continue;
                }
                let (sa, sb) = (ca.kind.stats(), cb.kind.stats());
                let mut push = Vec3::ZERO;
                for p in sa.hull {
                    for q in sb.hull {
                        let d = (ca.at(p.0, 0.0, p.1) - cb.at(q.0, 0.0, q.1)).with_y(0.0);
                        let gap = sa.radius + sb.radius - d.length();
                        if gap > push.length() {
                            push = d.normalize_or(Vec3::X) * gap;
                        }
                    }
                }
                if push == Vec3::ZERO {
                    continue;
                }
                if ca.kind.durog() && cb.kind.bike() {
                    let by = self.cars[a].seats[0];
                    self.hurt_car(b, 14.0, by);
                }
                let n = push.normalize();
                let rel = -(ca.vel() - cb.vel()).dot(n);
                let heavy = sa.hp / (sa.hp + sb.hp);
                let f = |c: &Car| look_dir(c.yaw, 0.0);
                self.cars[a].car.pos += push * (1.0 - heavy);
                self.cars[b].car.pos -= push * heavy;
                if rel > 0.0 {
                    self.cars[a].car.speed += (n * rel * 1.2 * (1.0 - heavy)).dot(f(&ca));
                    self.cars[b].car.speed -= (n * rel * 1.2 * heavy).dot(f(&cb));
                    if rel > if ca.kind == Ride::Dozer || cb.kind == Ride::Dozer { 2.0 } else { 5.0 } {
                        let by = self.cars[a].seats[0];
                        // nadudurog ng tanke at bulldozer ang nadaraanan
                        let (ta, tb) = (ca.kind.durog(), cb.kind.durog());
                        self.hurt_car(a, rel * 9.0 * if ta && !tb { 0.1 } else if tb { 4.0 } else { 1.0 }, None);
                        self.hurt_car(b, rel * 12.0 * if tb && !ta { 0.1 } else if ta { 6.0 } else { 1.0 }, by);
                    }
                }
                for k in [a, b] {
                    self.cars[k].awake = self.tick;
                    let car = self.cars[k].car;
                    if let Some(p) = self.cars[k].seats[0].and_then(|d| self.players[d as usize].as_mut()) {
                        p.sim.car = Some(car);
                    }
                }
            }
        }
        // mga pasahero, at mga naglalakad na nasasagi
        for id in 0..MAX_PLAYERS {
            let Some(p) = self.players[id].as_mut().filter(|p| p.alive) else { continue };
            if let Some(s) = p.sim.seat {
                p.sim.pos = self.cars[s.car as usize].car.seat(s.seat);
                p.sim.vel = self.cars[s.car as usize].car.vel();
                continue;
            }
            if p.sim.mode != Mode::Walk {
                continue;
            }
            bump(&mut p.sim, self.cars.iter().map(|c| &c.car), &self.world);
            bump_crates(&mut p.sim, self.crates.iter(), self.tick as f32, &self.world);
            if !live || self.tick < p.ran + 40 {
                continue;
            }
            let (pos, h, sq) = (p.sim.pos, p.sim.height(), p.squad);
            let hit = self.cars.iter().enumerate().find_map(|(k, c)| {
                let push = c.car.speed.abs() > if c.car.kind == Ride::Dozer { 2.2 } else { 4.0 } && c.car.kind.stats().hull.iter().any(|(x, z)| {
                    let q = c.car.at(*x, 0.0, *z);
                    (pos - q).with_y(0.0).length() < c.car.kind.stats().radius + RADIUS + 0.12 && pos.y < q.y + 1.9 && pos.y + h > q.y
                });
                let toward = (pos - c.car.pos).dot(c.car.vel()) > 0.0;
                (push && toward).then_some((k, c.car.speed.abs(), c.car.vel(), c.car.kind, c.seats[0]))
            });
            if let Some((k, v, vel, kind, driver)) = hit {
                let mate = driver.and_then(|d| self.players[d as usize].as_ref()).is_some_and(|d| d.squad == sq);
                let p = self.players[id].as_mut().unwrap();
                p.ran = self.tick;
                p.sim.vel = vel * 0.8 + Vec3::Y * 3.5;
                p.sim.grounded = false;
                if !mate {
                    self.damage(driver.map(|d| d as usize), id, if kind == Ride::Dozer { v * 14.0 } else { (v - 3.0).powi(2) * 1.1 }, Cause::Car(kind), Part::Body, None);
                    self.hurt_car(k, 8.0, None);
                }
            }
        }
    }

    fn fill_loot(&mut self) {
        let mut rng = rand::rng();
        self.loot.clear();
        for p in self.players.iter_mut().flatten() {
            p.known.clear();
        }
        let hot: Vec<Vec3> = self.world.pois.iter().filter(|p| ["Kampo", "Tore", "Minahan"].contains(&p.0.as_str())).map(|p| p.1).collect();
        for at in self.world.loot.clone() {
            if rng.random_bool(0.16) || !self.royale() && self.world.bandila.iter().all(|b| b.distance(at) > 130.0) {
                continue;
            }
            let rich = hot.iter().any(|h| h.distance(at) < 110.0);
            let k: f32 = rng.random();
            let side = |rng: &mut rand::rngs::ThreadRng| {
                let a = rng.random_range(0.0..std::f32::consts::TAU);
                Vec3::new(a.cos(), 0.0, a.sin()) * rng.random_range(0.28..0.42)
            };
            if k < 0.44 {
                use WeaponId::*;
                let table: [(WeaponId, f32); 13] = [(Sm9, 17.0), (Ar4, 14.0), (Rk7, 14.0), (Au5, 9.0), (Vk12, 13.0), (P12, 9.0), (S38, 8.0), (K30, 7.0), (Dm14, if rich { 11.0 } else { 3.5 }), (Mg5, if rich { 8.0 } else { 2.5 }), (Lr7, if rich { 8.0 } else { 1.6 }), (Rpg, if rich { 3.0 } else { 0.7 }), (Mortar, if rich { 2.2 } else { 0.5 })];
                let mut r = rng.random_range(0.0..table.iter().map(|t| t.1).sum::<f32>());
                let w = table.iter().find(|t| { r -= t.1; r <= 0.0 }).map_or(Ar4, |t| t.0);
                self.lay(at, Item::Gun(w), w.stats().mag);
                let a = w.stats().ammo.unwrap();
                for _ in 0..rng.random_range(1..=2) {
                    let o = side(&mut rng);
                    self.lay(at + o, Item::Ammo(a), a.pack());
                }
            } else {
                let lv = |rng: &mut rand::rngs::ThreadRng| { let r: f32 = rng.random(); if r < if rich { 0.22 } else { 0.07 } { 3 } else if r < 0.45 { 2 } else { 1 } };
                let (i, n) = match ((k - 0.44) / 0.56 * 100.0) as u32 {
                    0..=17 => { let l = lv(&mut rng); (Item::Vest(l), VEST[l as usize].1) }
                    18..=35 => { let l = lv(&mut rng); (Item::Helmet(l), HELMET[l as usize].1) }
                    36..=59 => (Item::Bandage, rng.random_range(2..=4)),
                    60..=70 => (Item::Medkit, 1),
                    71..=77 => (Item::Frag, 1),
                    78..=79 => (Item::C4, rng.random_range(1..=2)),
                    80..=81 => (Item::Trip, rng.random_range(1..=2)),
                    82..=86 => (Item::Smoke, 1),
                    87..=91 => (Item::Molotov, rng.random_range(1..=2)),
                    92 => (Item::Drone, 1),
                    93..=95 => (Item::Gun(WeaponId::Balisong), 0),
                    _ => { let a = Ammo::ALL[rng.random_range(0..4)]; (Item::Ammo(a), a.pack() * 2) }
                };
                self.lay(at, i, n);
            }
        }
    }
    // ---- supply crate ----

    /// Bukas at patag na lugar para sa crate.
    fn clear_spot(&self, at: Vec2, sky: f32) -> Option<Vec3> {
        let y = self.world.height(at.x, at.y);
        let p = Vec3::new(at.x, y, at.y);
        let r = 1.7;
        let flat = [(r, r), (-r, r), (r, -r), (-r, -r)].iter().all(|(x, z)| (self.world.height(at.x + x, at.y + z) - y).abs() < 0.35);
        (y > 0.6 && flat && !self.world.overlaps(p + Vec3::new(-r, 0.3, -r), p + Vec3::new(r, sky, r))).then_some(p)
    }
    fn fill_crates(&mut self) {
        let mut rng = rand::rng();
        self.crates.clear();
        self.cargo = None;
        self.supply = self.tick + (SUPPLY.0 * TICK_HZ as f32) as u32;
        // malapit sa mga gusali, pero nasa labas
        for _ in 0..4000 {
            if self.crates.len() >= CACHES {
                break;
            }
            let near = self.world.loot[rng.random_range(0..self.world.loot.len())];
            let at = Vec2::new(near.x, near.z) + Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU)) * rng.random_range(4.0..18.0);
            if self.crates.iter().any(|c| Vec2::new(c.pos.x, c.pos.z).distance(at) < 90.0) || self.cars.iter().any(|c| Vec2::new(c.car.pos.x, c.car.pos.z).distance(at) < 7.0) {
                continue;
            }
            if let Some(pos) = self.clear_spot(at, 3.0) {
                self.crates.push(Krate { pos, yaw: rng.random_range(-3.1..3.1), air: false, tick: 0, open: false, tank: false });
            }
        }
        for (k, c) in self.crates.iter().enumerate() {
            self.out.push((To::All, true, ServerMsg::Crate { id: k as u8, k: *c }));
        }
    }
    /// Magpadala ng eroplano: daraan ito sa ibabaw ng lugar sa loob ng susunod na zone.
    fn call_supply(&mut self) {
        if !self.royale() {
            return self.padala();
        }
        let mut rng = rand::rng();
        self.supply = self.tick + ((SUPPLY.1 + rng.random_range(0.0..25.0)) * TICK_HZ as f32) as u32;
        let (c, r) = self.zone.to;
        if r < 40.0 || self.crates.len() > 250 {
            self.supply = u32::MAX;
            return;
        }
        let spot = (0..300).find_map(|_| self.clear_spot(c + Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU)) * r * 0.8 * rng.random_range(0.0f32..1.0).sqrt(), 60.0));
        let Some(pos) = spot else { return };
        // minsan, tanke ang hulog: isa lang bawat laban
        let tank = self.cfg.tank.unwrap_or_else(|| rng.random_bool(0.30)) && !self.crates.iter().any(|c| c.tank) && self.cars.len() < 250;
        self.ihulog(pos, tank);
    }
    /// Eroplanong may dalang crate na lalapag dito.
    fn ihulog(&mut self, pos: Vec3, tank: bool) {
        let mut rng = rand::rng();
        let a = rng.random_range(0.0..std::f32::consts::TAU);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let wait = 15 * TICK_HZ;
        let from = pos.with_y(PLANE_Y) - dir * PLANE_V * wait as f32 * DT;
        self.cargo = Some(Krate { pos, yaw: rng.random_range(-3.1..3.1), air: true, tick: self.tick + wait, open: false, tank });
        let m = ServerMsg::Plane { from, dir, tick: self.tick, cargo: true };
        self.plane = Some(m.clone());
        self.out.push((To::All, true, m));
    }
    fn open(&mut self, id: usize, k: usize) {
        let now = self.tick as f32;
        let Some(p) = self.players[id].as_ref().filter(|p| p.alive && !p.sim.down && p.sim.mode == Mode::Walk) else { return };
        let at = p.sim.pos;
        let Some(c) = self.crates.get_mut(k).filter(|c| !c.open && !c.tank && c.landed(now) && c.pos.distance(at) < 2.9) else { return };
        c.open = true;
        if !self.cfg.laro.royale() && !c.air { c.tick = self.tick }
        let c = *c;
        self.out.push((To::All, true, ServerMsg::Crate { id: k as u8, k: c }));
        self.punuin(id);
        let mut rng = rand::rng();
        let mut out: Vec<(Item, u16)> = vec![];
        let gun = |out: &mut Vec<(Item, u16)>, w: WeaponId, packs: u16| {
            out.push((Item::Gun(w), w.stats().mag));
            if let Some(a) = w.stats().ammo {
                out.push((Item::Ammo(a), a.pack() * packs));
            }
        };
        use WeaponId::*;
        if c.air {
            match rng.random_range(0..100) {
                0..=49 => gun(&mut out, Rpg, 3),
                50..=84 => gun(&mut out, Mortar, 4),
                _ => { gun(&mut out, Rpg, 2); gun(&mut out, Mortar, 2) }
            }
            gun(&mut out, [Lr7, Lr7, Mg5, Dm14][rng.random_range(0..4)], 2);
            out.extend([(Item::Vest(3), VEST[3].1), (Item::Helmet(3), HELMET[3].1), (Item::Medkit, 2), (Item::Bandage, 5), (Item::Frag, 2), (Item::Molotov, 2)]);
            out.push(if rng.random_bool(0.55) { (Item::C4, 3) } else { (Item::Trip, 3) });
            if rng.random_bool(0.6) { out.push((Item::Drone, 1)); }
        } else {
            let w = match rng.random_range(0..100) { 0..=19 => Ar4, 20..=37 => Au5, 38..=55 => Rk7, 56..=68 => Dm14, 69..=79 => Mg5, 80..=89 => K30, 90..=95 => Rpg, _ => Mortar };
            gun(&mut out, w, 2);
            let l = if rng.random_bool(0.3) { 3 } else { 2 };
            out.push(if rng.random_bool(0.5) { (Item::Vest(l), VEST[l as usize].1) } else { (Item::Helmet(l), HELMET[l as usize].1) });
            out.push(if rng.random_bool(0.4) { (Item::Medkit, 1) } else { (Item::Bandage, 4) });
            if rng.random_bool(0.22) { out.push((Item::Drone, 1)); }
            out.push([(Item::Frag, 1), (Item::Smoke, 1), (Item::Molotov, 1), (Item::Ammo(Ammo::A762), 60), (Item::C4, 2), (Item::Trip, 2)][rng.random_range(0..6)]);
        }
        // nakahanay sa paligid ng crate
        let n = out.len() as f32;
        let h = c.half();
        for (i, (item, n_)) in out.into_iter().enumerate() {
            let a = (i as f32 + 0.5) / n * std::f32::consts::TAU;
            let d = c.rot() * Vec3::new(a.cos() * (h.x + 0.55), 0.0, a.sin() * (h.z + 0.55));
            self.lay(c.pos + d + Vec3::Y * 0.2, item, n_);
        }
    }

    /// Sabihin sa bawat client ang mga gamit na malapit sa kanya.
    fn share_loot(&mut self) {
        for id in 0..MAX_PLAYERS {
            if (id as u32 + self.tick) % 12 != 0 {
                continue;
            }
            let Some(p) = self.players[id].as_mut().filter(|p| p.client.is_some()) else { continue };
            let (mut add, mut del) = (vec![], vec![]);
            let v = p.view;
            let sees = v.y < 140.0;
            for i in p.known.iter().copied().collect::<Vec<_>>() {
                let keep = self.loot.get(i as usize).copied().flatten().is_some_and(|l| sees && unpack_pos(l.pos).distance(v) < LOOT_R + 15.0);
                if !keep {
                    p.known.remove(&i);
                    del.push(i);
                }
            }
            if sees {
                for l in self.loot.iter().flatten() {
                    if add.len() < 70 && !p.known.contains(&l.id) && unpack_pos(l.pos).distance(v) < LOOT_R {
                        p.known.insert(l.id);
                        add.push(*l);
                    }
                }
            }
            if !add.is_empty() || !del.is_empty() {
                self.out.push((To::One(id as u8), true, ServerMsg::Loot { add, del }));
            }
        }
    }

    // ---- estado ng laban ----

    fn roster(&mut self, pings: &[(u64, u16)]) {
        let list = self.players.iter().enumerate().filter_map(|(i, p)| {
            let p = p.as_ref()?;
            Some(PlayerInfo { id: i as u8, name: p.name.clone(), squad: p.squad, look: p.look, bot: p.bot.is_some(), alive: p.alive, kills: p.kills, deaths: p.deaths, ping: p.client.and_then(|c| pings.iter().find(|x| x.0 == c)).map_or(0, |x| x.1) })
        }).collect();
        self.out.push((To::All, true, ServerMsg::Roster(list)));
    }
    fn living(&self) -> (u8, u8) {
        let s: HashSet<u8> = self.players.iter().flatten().filter(|p| p.alive).map(|p| p.squad).collect();
        (self.players.iter().flatten().filter(|p| p.alive).count() as u8, s.len() as u8)
    }
    fn match_state(&mut self) {
        let (alive, squads) = self.living();
        self.out.push((To::All, true, ServerMsg::Match { phase: self.phase, alive, squads, seconds: if self.phase == Phase::Lobby && self.cfg.hold && !self.go { WAIT_HOST } else { self.left.max(0.0).ceil() as u16 } }));
    }

    fn launch(&mut self) {
        if !self.royale() {
            return self.simulan();
        }
        let mut rng = rand::rng();
        self.squads();
        self.fill_loot();
        self.fill_cars();
        self.fill_crates();
        self.shells.clear();
        self.frags.clear();
        self.smokes.clear();
        self.bomba.clear();
        self.bomba_bago = true;
        self.fires.clear();
        self.liyab.clear();
        self.hulog.clear();
        self.sira.clear();
        self.world.buo();
        self.out.push((To::All, true, ServerMsg::MgaSira(vec![])));
        self.out.push((To::All, true, ServerMsg::MgaWasak(vec![])));
        let a = rng.random_range(0.0..std::f32::consts::TAU);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let from = Vec3::new(-dir.z, 0.0, dir.x) * rng.random_range(-260.0..260.0) - dir * MAP * 0.46 + Vec3::Y * PLANE_Y;
        for id in 0..MAX_PLAYERS {
            let Some(p) = &mut self.players[id] else { continue };
            p.sim = PlayerSim::spawn(from, dir * PLANE_V, Mode::Plane);
            if p.client.is_some() && NEAR_CAR.load(Ordering::Relaxed) && let Some(c) = self.cars.iter().find(|c| c.car.kind == Ride::Jeep) {
                if let Some(at) = c.car.exit(id as u8 % 2, &self.world) {
                    p.sim = PlayerSim::spawn(at, Vec3::ZERO, Mode::Walk);
                }
            }
            if TANGHAL.load(Ordering::Relaxed) {
                if self.cars.len() != 3 {
                    self.cars.clear();
                    let main = match std::env::var("KMP_GAMIT").as_deref() { Ok("hukay") => Ride::Hukay, Ok("dozer") => Ride::Dozer, _ => Ride::Tank };
                    for (k, z, yaw) in [(main, 232.0, 0.0), (Ride::Jeep, 206.0, 1.1), (Ride::Motor, 210.5, 0.4)] {
                        let car = Car::park(k, if k == Ride::Motor { 85.0 } else { 82.0 }, z, yaw, &self.world);
                        self.cars.push(Parked { car, paint: 1, hp: k.stats().hp * if k == main { 1.0 } else { 0.5 }, seats: [None; SEATS], awake: 7, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag });
                    }
                }
                let n = id as f32;
                let at = if p.client.is_some() { Vec3::new(84.6, 0.0, 232.0) } else { Vec3::new(79.0 + n * 0.9, 0.0, 209.5 - (n * 1.7).sin().abs() * 2.2) };
                p.sim = PlayerSim::spawn(at.with_y(self.world.height(at.x, at.z) + 0.05), Vec3::ZERO, Mode::Walk);
                p.squad = if p.client.is_some() { 1 } else { 9 };
            }
            (p.hp, p.alive, p.late, p.kills, p.place, p.watch) = (100.0, true, false, 0, 0, None);
            (p.fell, p.downs, p.helping) = (None, 0, None);
            p.history = [None; HISTORY];
            if let Some(b) = &mut p.bot {
                b.reset(&self.world, &mut rng);
            }
            self.out.push((To::All, true, ServerMsg::Spawned { id: id as u8 }));
        }
        // magkakasama ang babagsakan ng isang squad ng bots
        self.phase = Phase::Drop;
        self.left = 0.0;
        let m = ServerMsg::Plane { from, dir, tick: self.tick, cargo: false };
        self.plane = Some(m.clone());
        self.out.push((To::All, true, m));
        let wide = (Vec2::ZERO, 1250.0);
        self.zone = Zone { from: wide, to: wide, start: self.tick, end: self.tick + 1, stage: 0, dps: 0.0 };
        self.next_zone(30.0);
        self.roster(&[]);
        self.match_state();
    }
    fn next_zone(&mut self, extra: f32) {
        let k = self.zone.stage as usize;
        if k >= STAGES.len() {
            return;
        }
        let (wait, shrink, r, dps) = STAGES[k];
        let (c, big) = self.zone.to;
        let mut rng = rand::rng();
        let mut at = c;
        for _ in 0..40 {
            let p = c + Vec2::from_angle(rng.random_range(0.0..std::f32::consts::TAU)) * (big.min(760.0) - r).max(0.0) * rng.random_range(0.0f32..1.0).sqrt();
            if self.world.height(p.x, p.y) > 1.5 {
                at = p;
                break;
            }
        }
        let start = self.tick + ((wait + extra) * TICK_HZ as f32) as u32;
        self.zone = Zone { from: self.zone.to, to: (at, r), start, end: start + (shrink * TICK_HZ as f32) as u32, stage: k as u8 + 1, dps };
        self.out.push((To::All, true, ServerMsg::Zone(self.zone)));
    }

    fn check_end(&mut self) {
        if !self.royale() || !matches!(self.phase, Phase::Playing | Phase::Drop) {
            return;
        }
        let (alive, squads) = self.living();
        if squads > 1 || (alive > 0 && self.players.iter().flatten().count() < 2) {
            return;
        }
        let win = self.players.iter().flatten().find(|p| p.alive).map(|p| p.squad);
        self.phase = Phase::Ended(win);
        self.left = 16.0;
        let total = self.players.iter().flatten().filter(|p| !p.late).count() as u8;
        for (i, p) in self.players.iter_mut().enumerate().filter_map(|(i, p)| p.as_mut().map(|p| (i, p))) {
            if p.alive || (Some(p.squad) == win && !p.late) {
                p.place = 1;
                self.out.push((To::One(i as u8), true, ServerMsg::Result { place: 1, of: total, kills: p.kills }));
            }
        }
        let players: Vec<_> = self.players.iter().flatten().filter(|p| !p.late).filter_map(|p| Some(api::MatchPlayer { account_id: p.account?, kills: p.kills as i32, deaths: !p.alive as i32, won: Some(p.squad) == win })).collect();
        if !players.is_empty() {
            self.results.push(api::MatchResult { address: self.cfg.public.clone(), players });
        }
        self.match_state();
        self.roster(&[]);
    }

    fn to_lobby(&mut self) {
        self.phase = Phase::Lobby;
        self.go = false;
        self.left = self.cfg.lobby;
        self.sky = pick_sky(self.cfg.sky);
        self.out.push((To::All, true, ServerMsg::Sky(self.sky)));
        self.plane = None;
        self.loot.clear();
        self.cars.clear();
        self.shells.clear();
        self.crates.clear();
        (self.supply, self.cargo) = (u32::MAX, None);
        self.zone = Zone { from: (Vec2::ZERO, 1400.0), to: (Vec2::ZERO, 1400.0), start: self.tick, end: self.tick + 1, stage: 0, dps: 0.0 };
        self.out.push((To::All, true, ServerMsg::Zone(self.zone)));
        if !self.royale() {
            self.pili_mapa();
            self.hati();
            self.sabihin_laban();
        }
        for i in 0..MAX_PLAYERS {
            if self.players[i].is_some() {
                self.lobby_spawn(i);
            }
        }
        self.fill_bots();
        self.match_state();
    }

    fn step(&mut self) {
        self.tick += 1;
        let mut rng = rand::rng();
        self.left -= DT;
        match self.phase {
            Phase::Lobby => {
                // walang tao: huwag munang magsimula
                let empty = (self.cfg.master.is_some() || self.cfg.rooms > 0) && self.humans() == 0;
                if empty || self.cfg.hold && !self.go {
                    self.left = self.cfg.lobby;
                }
                if self.left <= 0.0 {
                    self.launch();
                }
            }
            Phase::Drop => {
                if self.players.iter().flatten().all(|p| !p.alive || p.sim.mode != Mode::Plane) {
                    self.phase = Phase::Playing;
                    self.match_state();
                }
            }
            Phase::Playing => {}
            Phase::Ended(_) => {
                if self.left <= 0.0 {
                    self.to_lobby();
                }
            }
        }
        if self.tick % 60 == 0 {
            self.match_state();
        }
        let live = matches!(self.phase, Phase::Playing | Phase::Drop);
        if live && !self.royale() {
            self.step_laban();
        }
        if live && self.tick >= self.zone.end {
            self.next_zone(0.0);
        }
        if live && self.tick >= self.supply {
            self.call_supply();
        }
        if self.cargo.is_some_and(|c| self.tick >= c.tick) && let Some(c) = self.cargo.take() {
            self.out.push((To::All, true, ServerMsg::Crate { id: self.crates.len() as u8, k: c }));
            self.crates.push(c);
        }
        // lumapag na ang tanke: totoong sasakyan na ito
        if let Some(k) = self.crates.iter().position(|c| c.tank && !c.open && c.landed(self.tick as f32)) {
            self.crates[k].open = true;
            let c = self.crates[k];
            self.out.push((To::All, true, ServerMsg::Crate { id: k as u8, k: c }));
            let car = Car::park(Ride::Tank, c.pos.x, c.pos.z, c.yaw, &self.world);
            self.add_car(car, 1);
        }
        let gift = GIFT.load(Ordering::Relaxed);
        if live && gift != 255 {
            GIFT.store(255, Ordering::Relaxed);
            for p in self.players.iter_mut().flatten().filter(|p| p.client.is_some() && p.alive) {
                if gift == 98 {
                    (p.sim.frags, p.sim.heals) = (3, [3, 1]);
                    p.sim.sort_throw();
                    continue;
                }
                let Some(w) = WeaponId::ALL.get(gift as usize).copied() else { p.sim.drones = MAX_DRONE; continue };
                (p.sim.slots[0], p.sim.slot, p.sim.cooldown) = (None, 0, 0.0);
                p.sim.take(Item::Gun(w), w.stats().mag);
                if let Some(a) = w.stats().ammo { p.sim.take(Item::Ammo(a), a.max()); }
            }
        }
        if live && self.tick % 30 == 0 {
            self.bots_and_crates();
        }

        let seen: Vec<Seen> = self.players.iter().enumerate().filter_map(|(i, p)| p.as_ref().map(|p| (i, p))).filter(|(i, p)| p.alive && !self.sealed(*i)).map(|(i, p)| Seen {
            id: i as u8, squad: p.squad, pos: p.sim.pos, vel: p.sim.vel, chest: p.sim.pos + Vec3::Y * p.sim.height() * 0.70, walk: p.sim.mode == Mode::Walk, down: p.sim.down, bot: p.bot.is_some(),
        }).collect();
        let smokes: Vec<Vec3> = self.smokes.iter().filter(|s| s.1 > self.tick).map(|s| s.0).collect();
        let scene = Scene { others: if live { &seen } else { &[] }, world: &self.world, smokes: &smokes, zone: self.zone, tick: self.tick as f32 };
        let mut events: Vec<(usize, f32, SimEvent)> = vec![];
        let mut picks = vec![];
        let calm = !live;
        let frozen = self.laban.frozen(self.tick as f32) && live;
        for (id, slot) in self.players.iter_mut().enumerate() {
            let Some(p) = slot else { continue };
            if let (Some(bot), true) = (&mut p.bot, p.alive) {
                if live && (id as u32 + self.tick) % 30 == 0 {
                    let at = p.sim.pos;
                    bot.shop(&p.sim, self.loot.iter().flatten().filter(|l| { let q = unpack_pos(l.pos); (q.x - at.x).abs() < 38.0 && (q.z - at.z).abs() < 38.0 }));
                }
                let i = if self.phase == Phase::Lobby {
                    Input { slot: 255, yaw: p.sim.yaw + (self.tick as f32 * 0.01 + id as f32).sin() * 0.004, ..Default::default() }
                } else {
                    bot.think(&p.sim, id as u8, p.squad, p.hp, &scene, &mut self.nav, &mut rng)
                };
                if let Some(l) = bot.pick.take() {
                    picks.push((id, l));
                }
                p.queue.clear();
                p.queue.push_back(i);
            }
            // isang input bawat tick; dalawa kapag naipon, para makahabol nang hindi nagiging speedhack
            let n = if p.queue.len() > 3 { 2 } else { 1 };
            for _ in 0..n {
                let Some(mut i) = p.queue.pop_front() else {
                    p.starve += 1;
                    if p.starve > 20 && p.alive {
                        // nawalan ng koneksyon: ituloy ang pagbagsak pero huwag maglakad
                        let idle = Input { seq: p.last_seq, slot: 255, yaw: p.sim.yaw, pitch: p.sim.pitch, ..Default::default() };
                        p.sim.step(&idle, &self.world, &mut vec![]);
                    }
                    break;
                };
                p.starve = 0;
                p.last_seq = i.seq;
                p.held = i.buttons;
                if !p.alive {
                    continue;
                }
                if calm {
                    i.buttons &= !btn::FIRE;
                }
                if frozen {
                    i.buttons &= btn::RELOAD | btn::CROUCH;
                }
                let mut ev = vec![];
                p.sim.step(&i, &self.world, &mut ev);
                let now = self.tick as f32;
                let view = if p.bot.is_some() || !i.view_tick.is_finite() { now } else { i.view_tick.clamp(now - MAX_REWIND, now) };
                events.extend(ev.into_iter().map(|e| (id, view, e)));
            }
            // piloto: ang nakikita ng drone ang ipinapadala
            p.view = if p.alive { p.sim.drone.filter(|d| d.t > SUOT).map_or(p.sim.pos, |d| d.pos) } else { p.view };
        }
        for (id, l) in picks {
            self.pick(id, l);
        }
        for (id, view, e) in events {
            match e {
                SimEvent::Fire { weapon, origin, dir, pellet } => self.shoot(id, view, weapon, origin, dir, pellet),
                SimEvent::Throw { weapon, origin, vel } => {
                    self.next_frag = self.next_frag.wrapping_add(1);
                    let fuse = match weapon {
                        WeaponId::Smoke => 1.8,
                        WeaponId::Molotov => 7.0,
                        WeaponId::C4 => 60.0,
                        _ => FRAG_FUSE,
                    };
                    self.frags.push((self.next_frag, id as u8, weapon, Frag { pos: origin, vel, fuse }));
                }
                SimEvent::Lagay { a, b, n } => self.ikabit(id, false, a, b, n, None),
                SimEvent::Pasabog => self.pasabog(id),
                SimEvent::Horn => {
                    if let Some(s) = self.players[id].as_ref().and_then(|p| p.sim.seat) {
                        let at = self.players[id].as_ref().unwrap().sim.pos;
                        self.out.push((To::Near(at, 260.0, 255), true, ServerMsg::Horn { car: s.car }));
                    }
                }
                SimEvent::Rev => {
                    if let Some(p) = self.players[id].as_ref() && let Some(s) = p.sim.seat {
                        self.out.push((To::Near(p.sim.pos, 260.0, 255), true, ServerMsg::Rev { car: s.car }));
                    }
                }
                SimEvent::Crash(v) => self.crashed(id, v),
                SimEvent::Dig(at) => self.dig(id, at),
                SimEvent::Sabog(at) => {
                    if self.players[id].as_mut().is_some_and(|p| p.sim.drone.take().is_some()) {
                        self.explode(id, at, WeaponId::Drone);
                    }
                }
                SimEvent::Bitaw => self.bitaw(id),
                SimEvent::Sira(k) => {
                    let c = self.players[id].as_ref().and_then(|p| p.sim.car);
                    self.wasakin(k, c.map_or(0.0, |c| c.yaw + if c.speed < 0.0 { std::f32::consts::PI } else { 0.0 }), false);
                }
                SimEvent::Healed(k) => {
                    let (_, top, plus) = HEALS[k as usize];
                    let p = self.players[id].as_mut().unwrap();
                    p.hp = (p.hp + plus as f32).min((top as f32).max(p.hp));
                }
                SimEvent::Land(v) if v > 13.0 => {
                    self.damage(None, id, (v - 13.0) * 9.0, Cause::Fall, Part::Legs, None);
                }
                _ => {}
            }
        }
        if live && self.royale() {
            self.rescue();
        }
        let n = EKSENA.swap(0, Ordering::Relaxed);
        if n == 6 && let Some(k) = self.cars.len().checked_sub(1) {
            self.hurt_car(k, 1e6, None);
        } else if n > 0 {
            self.eksena(n);
        }
        self.step_cars();
        self.step_shells();
        self.step_hulog();
        self.auto_loot();
        let mut booms = vec![];
        self.dikitan();
        for (_, owner, kind, f) in &mut self.frags {
            if *kind == WeaponId::C4 {
                continue;
            }
            let hit = f.step(&self.world);
            // ang molotov ay nababasag sa unang tama, pati sa sasakyan
            let v = f.vel.length();
            if *kind == WeaponId::Molotov && (hit.is_some() || v < 1.0 || self.cars.iter().any(|c| c.car.pos.distance_squared(f.pos) < 40.0 && c.car.ray(f.pos, f.vel / v, v * DT + 0.1).is_some()) || self.crates.iter().any(|c| !c.air && c.ray(f.pos, f.vel / v, v * DT + 0.1).is_some())) {
                f.fuse = 0.0;
            }
            if f.fuse <= 0.0 {
                booms.push((*owner, *kind, f.pos));
            }
        }
        self.frags.retain(|f| f.3.fuse > 0.0);
        for (owner, kind, pos) in booms {
            if kind == WeaponId::Molotov {
                let g = self.world.floor(pos, 0.1, pos.y + 0.3);
                if g < 0.02 {
                    continue; // sa tubig: walang apoy
                }
                let pos = pos.with_y(g);
                self.fires.push((pos, self.tick + (FIRE_TIME * TICK_HZ as f32) as u32, owner));
                self.out.push((To::Near(pos, 700.0, 255), true, ServerMsg::Fire { pos }));
                let r = Vec3::new(FIRE_RADIUS * 0.7, 1.2, FIRE_RADIUS * 0.7);
                for id in self.world.marurupok(pos - r, pos + r) {
                    self.sindihan(id, owner);
                }
            } else if kind == WeaponId::Smoke {
                self.smokes.push((pos, self.tick + (SMOKE_TIME * TICK_HZ as f32) as u32));
                self.out.push((To::Near(pos, 700.0, 255), true, ServerMsg::Smoke { pos }));
            } else {
                self.explode(owner as usize, pos + Vec3::Y * 0.15, WeaponId::Frag);
            }
        }
        self.step_bomba(live);
        self.smokes.retain(|s| s.1 > self.tick);
        self.fires.retain(|f| f.1 > self.tick);
        self.burn();
        // natupok na ang kubo
        for (id, at, _) in self.liyab.clone() {
            if self.tick >= at + (LIYAB * TICK_HZ as f32) as u32 {
                self.wasakin(id, id as f32, true);
            }
        }
        // sakit sa labas ng zone, bawat segundo
        if live && self.tick % 60 == 30 {
            let (c, r) = self.zone.now(self.tick as f32);
            let dps = if self.tick < self.zone.start && self.zone.stage > 0 { STAGES[(self.zone.stage as usize - 1).saturating_sub(1)].3 } else { self.zone.dps };
            for id in 0..MAX_PLAYERS {
                let Some(p) = &self.players[id] else { continue };
                if p.alive && p.sim.mode != Mode::Plane && Vec2::new(p.sim.pos.x, p.sim.pos.z).distance(c) > r {
                    self.damage(None, id, dps, Cause::Zone, Part::Legs, None);
                }
            }
        }
        let k = self.tick as usize % HISTORY;
        for p in self.players.iter_mut().flatten() {
            let tail = if p.sim.prone > 0.5 && p.alive { lying_tail(&self.world, p.sim.pos, p.sim.yaw) } else { 0.0 };
            p.history[k] = p.alive.then_some(Pose { pos: p.sim.pos, yaw: p.sim.yaw, crouch: p.sim.crouch, prone: p.sim.prone, down: p.sim.down, tail });
        }
        self.share_loot();
        // panonood
        for id in 0..MAX_PLAYERS {
            let Some(p) = &self.players[id] else { continue };
            if p.alive || p.client.is_none() {
                continue;
            }
            let ok = |i: u8| self.players[i as usize].as_ref().is_some_and(|q| q.alive);
            let sq = p.squad;
            let w = p.watch.filter(|w| ok(*w)).or_else(|| self.players.iter().position(|q| q.as_ref().is_some_and(|q| q.alive && q.squad == sq)).map(|i| i as u8)).or_else(|| (0..MAX_PLAYERS as u8).find(|i| ok(*i)));
            let v = w.map(|w| self.players[w as usize].as_ref().unwrap().sim.pos);
            let p = self.players[id].as_mut().unwrap();
            p.watch = w;
            p.view = v.unwrap_or(p.view);
        }
    }

    fn pose_at(p: &Player, tick: f32) -> Option<Pose> {
        let (a, f) = (tick.floor(), tick.fract());
        let get = |t: f32| p.history[t as usize % HISTORY];
        let pa = get(a)?;
        let pb = if f > 0.0 { get(a + 1.0).unwrap_or(pa) } else { pa };
        Some(Pose { pos: pa.pos.lerp(pb.pos, f), yaw: pb.yaw, crouch: pa.crouch + (pb.crouch - pa.crouch) * f, prone: pa.prone + (pb.prone - pa.prone) * f, down: pb.down, tail: pb.tail })
    }

    fn shoot(&mut self, id: usize, view: f32, weapon: WeaponId, mut origin: Vec3, dir: Vec3, pellet: u8) {
        let range = weapon.stats().range;
        let me = self.players[id].as_mut().unwrap();
        me.fired = self.tick as f32;
        let squad = me.squad;
        let here = me.sim.pos;
        let rider = me.sim.seat.is_some();
        // kasalukuyang tick - 1 ang pinakabagong nasa history habang tumatakbo ang step
        let view = view.min(self.tick as f32 - 1.0).max(0.0);
        // nakasakay: mula sa kung nasaan ang sasakyan sa screen niya noong bumaril siya
        if rider && self.tick as f32 - view < 60.0 && let Some(p) = self.players[id].as_ref().and_then(|p| Self::pose_at(p, view)) {
            origin += p.pos - here;
        }
        self.out.push((To::Near(origin, if weapon == WeaponId::Mortar { 1100.0 } else { 750.0 }, id as u8), false, ServerMsg::Shot { id: id as u8, weapon, origin, dir, flesh: false }));
        if weapon.melee() {
            let hit = self.strike(id, squad, view, weapon, origin, dir, range, None);
            if let Some((t, Hit::Body(j, part))) = hit {
                if let Some((_, _, ServerMsg::Shot { flesh, .. })) = self.out.last_mut() {
                    *flesh = true;
                }
                // balisong mula sa likod
                let behind = weapon == WeaponId::Balisong && self.players[j].as_ref().is_some_and(|p| look_dir(p.sim.yaw, 0.0).dot(dir) > 0.4);
                self.hurt(id, j, weapon.damage_at(t) * mult(weapon, part) * if behind { 2.0 } else { 1.0 }, weapon, part, origin);
            }
            return;
        }
        if pellet >= 4 {
            self.out.pop();
        }
        if pellet == 0 {
            self.alert(squad, origin);
        }
        let mine = self.players[id].as_ref().and_then(|p| p.sim.seat).map(|s| s.car as usize);
        self.shells.push(Lipad { by: id as u8, squad, lag: self.tick as f32 - view, mine, from: origin, b: Bala::new(weapon, origin, dir) });
    }

    /// Unang tatamaan sa tuwid na linyang ito: tao, sasakyan, crate o pader. `view` = oras ng mga taong sinusubok.
    #[allow(clippy::too_many_arguments)]
    fn strike(&self, id: usize, squad: u8, view: f32, weapon: WeaponId, origin: Vec3, dir: Vec3, range: f32, mine: Option<usize>) -> Option<(f32, Hit)> {
        let mut best: Option<(f32, Hit)> = None;
        for (j, p) in self.players.iter().enumerate() {
            let Some(p) = p else { continue };
            if j == id || p.squad == squad || !p.alive {
                continue;
            }
            // mabilis na pagsala bago ang tumpak na kuwenta
            let far = |at: Vec3, slack: f32| {
                let c = at + Vec3::Y - origin;
                let along = c.dot(dir);
                along < -1.5 - slack || along > range + 2.0 + slack || (c - dir * along).length_squared() > (1.62 + slack).powi(2)
            };
            if far(p.sim.pos, 26.0) {
                continue;
            }
            let Some(pose) = Self::pose_at(p, view) else { continue };
            if far(pose.pos, 0.0) {
                continue;
            }
            let c = pose.pos + Vec3::Y - origin;
            let hit = hit_player(origin, dir, &pose).filter(|h| h.0 <= range).or_else(|| {
                // mas maluwag ang patalim: sapat na ang nakaharap at malapit
                (weapon.melee() && c.length() < range && c.normalize().dot(dir) > 0.75).then_some((c.length(), Part::Body))
            });
            if let Some((t, part)) = hit
                && best.is_none_or(|b| t < b.0)
            {
                best = Some((t, Hit::Body(j, part)));
            }
        }
        let limit = |b: &Option<(f32, Hit)>| b.map_or(range, |b| b.0);
        if let Some(h) = self.world.raycast(origin, dir, limit(&best), true) {
            best = Some((h.t, Hit::Wall));
        }
        if !weapon.melee() {
            // bakal ng mga sasakyan; hindi tinatamaan ng nakasakay ang sarili niyang sasakyan
            for (k, c) in self.cars.iter().enumerate().filter(|c| Some(c.0) != mine) {
                if let Some(t) = c.car.ray(origin, dir, limit(&best)) {
                    best = Some((t, Hit::Car(k)));
                }
            }
            for c in self.crates.iter().filter(|c| c.landed(self.tick as f32)) {
                if let Some(t) = c.ray(origin, dir, limit(&best)) {
                    best = Some((t, Hit::Wall));
                }
            }
            // nakalagay na bomba: puwedeng barilin para sumabog
            for (k, b) in self.bomba.iter().enumerate() {
                let (at, n) = self.bomba_sa(&b.b);
                let c = at + n * 0.04 - origin;
                let along = c.dot(dir);
                if along > 0.0 && along - 0.10 < limit(&best) && (c - dir * along).length_squared() < 0.13f32.powi(2) {
                    best = Some(((along - 0.10).max(0.0), Hit::Bomba(k)));
                }
            }
        }
        best
    }

    /// Isang tick ng lahat ng bala, rocket at bala ng mortar sa hangin.
    fn step_shells(&mut self) {
        let mut left = vec![];
        for mut l in std::mem::take(&mut self.shells) {
            let (from, dir, len) = l.b.step();
            let w = l.b.weapon;
            let id = l.by as usize;
            // kasalukuyang tick - 1 ang pinakabagong nasa history habang tumatakbo ang step
            let view = (self.tick as f32 - l.lag).min(self.tick as f32 - 1.0).max(0.0);
            let hit = self.strike(id, l.squad, view, w, from, dir, len, l.mine);
            // drone sa daan ng bala
            let near = hit.as_ref().map_or(len, |h| h.0);
            if let Some((t, k)) = self.shoot_drone(l.squad, from, dir, near, l.lag) {
                if w.stats().blast.is_some() {
                    self.explode(id, from + dir * t, w);
                }
                match k {
                    // may piloto: patay ang motor, at dala pa ang bilis
                    Ok(p) => self.bitaw(p),
                    Err(k) => { let (by, _, d) = self.hulog.remove(k); self.explode(by as usize, d.pos, WeaponId::Drone); }
                }
                self.out.push((To::One(l.by), true, ServerMsg::Hit { part: Part::Body, killed: true, damage: 0 }));
                continue;
            }
            let Some((t, what)) = hit else {
                if !l.b.spent() {
                    left.push(l);
                }
                continue;
            };
            let at = from + dir * t;
            if w.stats().blast.is_some() {
                // umurong nang kaunti para hindi pumutok sa loob ng pader
                self.explode(id, at - dir * 0.25 + Vec3::Y * 0.1, w);
                continue;
            }
            let far = l.b.far - len + t;
            match what {
                Hit::Body(j, part) => self.hurt(id, j, w.damage_at(far) * mult(w, part), w, part, l.from),
                Hit::Car(k) if self.cars[k].car.kind.armor() => {}
                Hit::Car(k) => self.hurt_car(k, w.damage_at(far) * 1.1, Some(l.by)),
                Hit::Bomba(k) => self.bomba[k].putok = Some(self.tick),
                Hit::Wall => {}
            }
        }
        self.shells.extend(left);
    }

    /// Binubuksan ng bots ang crate na nadaanan, at pinupuntahan ang malapit kapag walang ibang ginagawa.
    fn bots_and_crates(&mut self) {
        let now = self.tick as f32;
        let mut rng = rand::rng();
        let mut open = vec![];
        for (id, p) in self.players.iter_mut().enumerate().filter_map(|(i, p)| p.as_mut().map(|p| (i, p))) {
            let Some(b) = p.bot.as_mut().filter(|_| p.alive && !p.sim.down && p.sim.mode == Mode::Walk) else { continue };
            let at = p.sim.pos;
            let near = self.crates.iter().enumerate().filter(|(_, c)| !c.open && !c.tank && c.landed(now)).map(|(k, c)| (k, c.pos.distance(at), c)).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((k, d, c)) = near else { continue };
            if d < 2.8 {
                open.push((id, k));
            } else if d < if c.air { 170.0 } else { 45.0 } && b.idle() && rng.random_bool(0.12) {
                b.alert = Some(c.pos);
            }
        }
        for (id, k) in open {
            self.open(id, k);
        }
    }

    /// Naririnig ng kalabang bots ang putok.
    fn alert(&mut self, squad: u8, at: Vec3) {
        let mut rng = rand::rng();
        for p in self.players.iter_mut().flatten() {
            if p.squad != squad && p.alive && let Some(b) = &mut p.bot {
                let d = p.sim.pos.distance(at);
                if d < 26.0 || (d < 130.0 && rng.random_bool(0.004)) {
                    b.alert = Some(at);
                }
            }
        }
    }

    /// Unang drone ng kalaban na tatamaan sa daang ito: Ok = ang piloto, Err = puwesto sa mga bumabagsak.
    fn shoot_drone(&self, squad: u8, from: Vec3, dir: Vec3, len: f32, lag: f32) -> Option<(f32, Result<usize, usize>)> {
        // kung nasaan ito noong nakita ng bumaril
        let past = |d: &Drone| Drone { pos: d.pos - d.vel * lag * DT, ..*d };
        let live = self.players.iter().enumerate().filter_map(|(i, p)| p.as_ref().filter(|p| p.squad != squad).and_then(|p| p.sim.drone.as_ref()).map(|d| (Ok(i), past(d))));
        let down = self.hulog.iter().enumerate().filter(|(_, h)| h.1 != squad).map(|(i, h)| (Err(i), past(&h.2)));
        live.chain(down).filter_map(|(k, d)| Some((d.ray(from, dir, len)?, k))).min_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// Isuot ang goggles at ilabas ang drone.
    fn lipad(&mut self, id: usize) {
        let live = matches!(self.phase, Phase::Playing | Phase::Drop);
        let Some(p) = self.players[id].as_mut().filter(|p| p.alive && live) else { return };
        let s = &p.sim;
        if s.drones == 0 || s.drone.is_some() || s.down || s.mode != Mode::Walk || !s.grounded || s.vault.is_some() || s.swimming() {
            return;
        }
        self.next_drone = self.next_drone.wrapping_add(1);
        if let Some(d) = Drone::ilabas(self.next_drone, s, &self.world) {
            p.sim.drones -= 1;
            p.sim.drone = Some(d);
            (p.sim.reload, p.sim.heal, p.sim.aim, p.sim.wind, p.sim.sprint, p.sim.trigger) = (0.0, 0.0, 0.0, 0.0, 0.0, true);
        }
    }
    /// Wala nang piloto ang drone: bumabagsak na ito nang dala ang bilis. Kung hindi pa nakakalipad, ibabalik sa bag.
    fn bitaw(&mut self, id: usize) {
        let Some(p) = self.players[id].as_mut() else { return };
        let Some(d) = p.sim.drone.take() else { return };
        if d.t < SUOT {
            p.sim.drones += 1;
        } else {
            self.hulog.push((id as u8, p.squad, d));
        }
    }
    /// Tumama ba ang drone sa kalaban o sa sasakyan? Dikit na lang ang kailangan sa tao.
    fn dikit(&self, by: usize, squad: u8, d: &Drone) -> bool {
        let v = d.vel.length();
        if v < 3.0 {
            return false;
        }
        let (from, dir) = (d.pos - d.vel * DT, d.vel / v);
        self.players.iter().enumerate().any(|(i, p)| i != by && p.as_ref().is_some_and(|p| {
            let (a, h) = (p.sim.pos, p.sim.height());
            p.alive && p.squad != squad && !self.sealed(i) && d.pos.distance(d.pos.clamp(a, a + Vec3::Y * h).with_x(a.x).with_z(a.z)) < 0.80
        })) || self.cars.iter().any(|c| c.car.pos.distance_squared(d.pos) < 60.0 && c.car.ray(from, dir, v * DT + 0.25).is_some())
    }
    fn step_hulog(&mut self) {
        for id in 0..MAX_PLAYERS {
            if let Some((sq, d)) = self.players[id].as_ref().and_then(|p| Some((p.squad, p.sim.drone?))) && d.t > SUOT && self.dikit(id, sq, &d) {
                self.players[id].as_mut().unwrap().sim.drone = None;
                self.explode(id, d.pos, WeaponId::Drone);
            }
        }
        let mut left = vec![];
        for (by, squad, mut d) in std::mem::take(&mut self.hulog) {
            let hit = if self.dikit(by as usize, squad, &d) { Tama::Bangga(9.0) } else { d.fall(&self.world) };
            match hit {
                Tama::Wala if d.pos.y > -2.0 => left.push((by, squad, d)),
                Tama::Bangga(_) => self.explode(by as usize, d.pos, WeaponId::Drone),
                // mahina ang bagsak: buo pa, puwedeng pulutin
                _ => { self.lay(d.pos, Item::Drone, 1); }
            }
        }
        // may nadagdag ba habang sumasabog?
        self.hulog.splice(0..0, left);
    }

    /// Bumagsak ang pala ng backhoe: tinatamaan ang tao at sasakyan sa ilalim nito.
    fn dig(&mut self, id: usize, at: Vec3) {
        if !matches!(self.phase, Phase::Playing | Phase::Drop) {
            return;
        }
        let Some((sq, mine)) = self.players[id].as_ref().and_then(|p| p.sim.seat.map(|s| (p.squad, s.car as usize))) else { return };
        self.butasin(at, 1.25, Some(id));
        for j in 0..MAX_PLAYERS {
            let Some(p) = self.players[j].as_ref().filter(|p| p.alive && p.squad != sq && p.sim.mode == Mode::Walk) else { continue };
            let d = p.sim.pos - at;
            if d.with_y(0.0).length() < 1.7 && d.y < 1.2 && d.y > -2.2 {
                self.damage(Some(id), j, 115.0, Cause::Car(Ride::Hukay), Part::Body, Some(at));
                if let Some(p) = &mut self.players[j] {
                    p.sim.vel = d.with_y(0.0).normalize_or(Vec3::X) * 4.5 + Vec3::Y * 2.5;
                    p.sim.grounded = false;
                }
            }
        }
        let yaw = self.cars[mine].car.yaw + self.cars[mine].car.turret;
        for id in self.world.marurupok(at - Vec3::new(1.1, 1.5, 1.1), at + Vec3::new(1.1, 1.5, 1.1)) {
            self.wasakin(id, yaw, false);
        }
        for k in 0..self.cars.len() {
            let c = &self.cars[k].car;
            let st = c.kind.stats();
            if k != mine && st.hull.iter().any(|(x, z)| (c.at(*x, 0.0, *z) - at).with_y(0.0).length() < st.radius + 0.7) && (c.pos.y - at.y).abs() < 2.6 {
                self.hurt_car(k, if c.kind.armor() { 120.0 } else { 420.0 }, Some(id as u8));
            }
        }
    }

    /// Bumangga ang minamaneho ng player na ito.
    fn crashed(&mut self, id: usize, v: f32) {
        if let Some(s) = self.players[id].as_ref().and_then(|p| p.sim.seat) {
            let c = &mut self.cars[s.car as usize];
            if v > 5.0 && self.tick >= c.crash + 30 {
                c.crash = self.tick;
                let soft = if self.cars[s.car as usize].car.kind.uod() { 0.08 } else { 1.0 };
                self.hurt_car(s.car as usize, (v - 4.0) * 14.0 * soft, None);
            }
            // malakas na bangga sa dingding: nabubutas din ito
            let c = self.cars[s.car as usize].car;
            if v > 8.0 && !c.kind.bike() && !c.nakataob() {
                let f = c.kind.stats().hull.iter().fold(0.0f32, |a, h| a.max(h.1)) + c.kind.stats().radius;
                self.butasin(c.at(0.0, 0.9, f + 0.15), 0.95, Some(id));
            }
            if v > 9.0 && self.cars[s.car as usize].crash == self.tick {
                for r in self.cars[s.car as usize].seats.into_iter().flatten() {
                    self.damage(None, r as usize, (v - 8.0) * 5.0, Cause::Fall, Part::Body, None);
                    // tumitilapon ang sakay ng motor at ang nakasabit
                    let hang = self.players[r as usize].as_ref().and_then(|p| p.sim.seat).is_some_and(|x| x.seat >= HANG);
                    if self.cars[s.car as usize].car.kind.bike() || hang {
                        self.alight(r as usize, true);
                        if let Some(p) = &mut self.players[r as usize] {
                            p.sim.vel += Vec3::Y * 3.0;
                        }
                    }
                }
            }
        }
    }
    /// Sinusunog ng molotov ang nakatayo o dumadaan sa apoy, pati ang mga sasakyan.
    fn burn(&mut self) {
        if self.tick % 15 != 0 {
            return;
        }
        for (id, from, by) in self.liyab.clone() {
            // tatlong segundo bago kumalat ang apoy sa loob
            if self.tick < from + 180 {
                continue;
            }
            let m = self.world.marupok[id as usize];
            for j in 0..MAX_PLAYERS {
                let Some(p) = self.players[j].as_ref().filter(|p| p.alive && p.sim.mode == Mode::Walk) else { continue };
                let at = p.sim.pos;
                if at.x > m.min.x && at.x < m.max.x && at.z > m.min.z && at.z < m.max.z && at.y < m.max.y && at.y > m.min.y - 0.5 {
                    match self.players.get(by as usize).and_then(|b| b.as_ref()).map(|b| b.squad == p.squad) {
                        Some(false) => self.hurt(by as usize, j, FIRE_DPS * 0.13, WeaponId::Molotov, Part::Legs, at),
                        _ => { self.damage(None, j, FIRE_DPS * 0.13, Cause::Gun(WeaponId::Molotov), Part::Legs, None); }
                    }
                }
            }
        }
        for (at, _, by) in self.fires.clone() {
            for j in 0..MAX_PLAYERS {
                let Some(p) = self.players[j].as_ref().filter(|p| p.alive && p.sim.mode == Mode::Walk) else { continue };
                let d = p.sim.pos - at;
                if d.with_y(0.0).length() < FIRE_RADIUS && d.y.abs() < 1.6 && self.world.line_of_sight(at + Vec3::Y * 0.5, p.sim.pos + Vec3::Y * 0.5) {
                    let mate = j != by as usize && self.players[by as usize].as_ref().is_some_and(|b| b.squad == p.squad);
                    if !mate && !self.sealed(j) {
                        self.hurt(by as usize, j, FIRE_DPS * 0.25, WeaponId::Molotov, Part::Legs, at);
                    }
                }
            }
            for k in 0..self.cars.len() {
                if self.cars[k].car.kind.stats().hull.iter().any(|(x, z)| self.cars[k].car.at(*x, 0.0, *z).distance(at) < FIRE_RADIUS + 0.6) {
                    let soft = if self.cars[k].car.kind.armor() { 0.5 } else { 1.0 };
                    self.hurt_car(k, 22.0 * soft, Some(by));
                }
            }
        }
    }

    fn eksena(&mut self, n: u8) {
        let Some(id) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.client.is_some() && p.alive)) else { return };
        let want = match n { 1 => Tibay::Niyog, 5 => Tibay::Malaki, 7 => Tibay::Poste, _ => Tibay::Kubo };
        let near = Vec3::new(82.0, 0.0, 220.0);
        let mut list: Vec<usize> = (0..self.world.marupok.len()).filter(|i| self.world.marupok[*i].tibay == want && !self.world.is_gone(*i as u16)).collect();
        list.sort_by(|a, b| self.world.marupok[*a].min.distance(near).total_cmp(&self.world.marupok[*b].min.distance(near)));
        let far = if n >= 3 && n != 5 && n != 7 { 13.0 } else { 17.0 };
        let Some((k, at, yaw)) = list.into_iter().find_map(|i| approach(self, &self.world.marupok[i], far).map(|x| (i as u16, x.0, x.1))) else { return };
        TINGIN.store(yaw.to_bits(), Ordering::Relaxed);
        self.alight(id, true);
        if let Some(p) = &mut self.players[id] {
            p.sim = PlayerSim::spawn(at + Vec3::Y * 0.05, Vec3::ZERO, Mode::Walk);
            p.sim.yaw = yaw;
        }
        match n {
            3 => self.sindihan(k, 255),
            4 => {
                let car = Car::park(Ride::Tank, at.x + look_dir(yaw, 0.0).x * 11.0, at.z + look_dir(yaw, 0.0).z * 11.0, yaw + 0.9, &self.world);
                self.world.sira(k);
                self.cars.push(Parked { car, paint: 0, hp: 50.0, seats: [None; SEATS], awake: self.tick, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag });
            }
            _ => {
                self.cars.push(Parked { car: Car::park(Ride::Jeep, at.x, at.z, yaw, &self.world), paint: 1, hp: Ride::Jeep.stats().hp, seats: [None; SEATS], awake: self.tick, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag });
            }
        }
    }
    /// Bali na ang puno o guho na ang kubo.
    fn wasakin(&mut self, id: u16, yaw: f32, sunog: bool) {
        // sa malaking mapa lang nasisira ang mga bagay
        if !self.cfg.laro.malaki() || !self.world.sira(id) {
            return;
        }
        self.liyab.retain(|l| l.0 != id);
        self.sira.push((id, yaw));
        self.out.push((To::All, true, ServerMsg::Sira { id, yaw, sunog }));
        let m = self.world.marupok[id as usize];
        if m.tibay.tree() {
            return;
        }
        self.ibaba(m.min, m.max);
    }
    /// Ang mga gamit sa loob ng lugar na ito ay nahuhulog sa natitirang sahig o lupa.
    fn ibaba(&mut self, min: Vec3, max: Vec3) {
        for i in 0..self.loot.len() {
            let Some(l) = &mut self.loot[i] else { continue };
            let p = unpack_pos(l.pos);
            if p.x > min.x && p.x < max.x && p.z > min.z && p.z < max.z && p.y < max.y {
                let y = self.world.floor(p, 0.1, p.y + 0.1).max(self.world.floor(p, 0.1, p.y.min(min.y + 2.0))) + 0.03;
                if (y - p.y).abs() < 0.06 { continue }
                l.pos = pack_pos(p.with_y(y));
                let id = l.id;
                for (k, q) in self.players.iter_mut().enumerate() {
                    if q.as_mut().is_some_and(|q| q.known.remove(&id)) {
                        self.out.push((To::One(k as u8), true, ServerMsg::Loot { add: vec![], del: vec![id] }));
                    }
                }
            }
        }
    }
    /// Magliyab ang kubo o sari-sari store.
    fn sindihan(&mut self, id: u16, by: u8) {
        if !self.cfg.laro.malaki() || self.world.marupok[id as usize].tibay != Tibay::Kubo || self.world.is_gone(id) || self.liyab.iter().any(|l| l.0 == id) {
            return;
        }
        self.liyab.push((id, self.tick, by));
        self.out.push((To::All, true, ServerMsg::Liyab { id, tick: self.tick }));
    }
    /// Butasin ang mga gusaling abot ng pagsabog.
    fn butasin(&mut self, pos: Vec3, r: f32, by: Option<usize>) {
        if !self.cfg.laro.malaki() {
            return;
        }
        let b = Vec3::splat(r + 0.6);
        for g in self.world.mga_gusali(pos - b, pos + b) {
            let list = self.world.abot(g, pos, r);
            self.gibain(g, list, pos, by);
        }
    }
    /// Alisin ang mga bahaging ito ng gusali, at pabagsakin ang nawalan ng suporta.
    fn gibain(&mut self, g: usize, list: Vec<u16>, at: Vec3, by: Option<usize>) {
        let tama = self.world.alisin(g, list.into_iter());
        if tama.is_empty() {
            return;
        }
        let guho = self.world.alisin(g, self.world.babagsak(g).into_iter());
        self.out.push((To::All, true, ServerMsg::Wasak { g: g as u16, at, tama: hanay(&tama), guho: hanay(&guho) }));
        let world = self.world.clone();
        let b = &world.gusali[g];
        // bigat ng bumagsak sa bawat puwesto
        let fell: Vec<Vec3> = guho.iter().map(|i| b.gitna(*i as usize)).collect();
        let over = |p: Vec3, r: f32| fell.iter().filter(|c| c.y > p.y + 0.9 && (c.x - p.x).abs() < r && (c.z - p.z).abs() < r).count();
        let squad = by.and_then(|b| self.players[b].as_ref()).map(|p| p.squad);
        for j in 0..MAX_PLAYERS {
            let Some(p) = self.players[j].as_ref().filter(|p| p.alive && p.sim.mode == Mode::Walk) else { continue };
            let (q, mate) = (p.sim.pos, Some(p.squad) == squad);
            if q.x < b.min.x - 1.0 || q.x > b.max.x + 1.0 || q.z < b.min.z - 1.0 || q.z > b.max.z + 1.0 {
                continue;
            }
            let n = over(q, 0.95);
            // nawala ang tinatapakan: mas masakit kapag mas mataas ang binagsakan
            let under = fell.iter().any(|c| c.y < q.y + 0.3 && c.y > q.y - 1.7 && (c.x - q.x).abs() < 0.8 && (c.z - q.z).abs() < 0.8);
            let drop = if under { q.y - world.floor(q, RADIUS * 0.8, q.y + 0.05) } else { 0.0 };
            let dmg = if n > 0 { 22.0 + 11.0 * n as f32 } else { 0.0 } + ((drop - 1.2) * 6.0).clamp(0.0, 45.0);
            if dmg > 0.0 {
                self.damage(by.filter(|k| *k != j && !mate), j, dmg.min(130.0), Cause::Guho, Part::Body, Some(q + Vec3::Y * 2.0));
            }
            // huwag mabaon sa guho
            if let Some(p) = self.players[j].as_mut() {
                // sa ibabaw ng bunton lang, hindi sa mga istante o hagdan
                let y = world.mga_bunton(g).filter(|b| b.min.x < q.x + RADIUS && b.max.x > q.x - RADIUS && b.min.z < q.z + RADIUS && b.max.z > q.z - RADIUS).map(|b| b.max.y).fold(f32::MIN, f32::max);
                if y > q.y && y < q.y + 1.4 { p.sim.pos.y = y + 0.01; }
            }
        }
        for k in 0..self.cars.len() {
            let n = over(self.cars[k].car.pos, 1.3);
            if n > 0 {
                self.hurt_car(k, 70.0 * n as f32, by.map(|b| b as u8));
            }
        }
        self.ibaba(b.min, b.max);
        for k in 0..self.crates.len() {
            let p = self.crates[k].pos;
            if p.x > b.min.x && p.x < b.max.x && p.z > b.min.z && p.z < b.max.z && self.crates[k].landed(self.tick as f32) {
                let y = world.floor(p, 0.3, p.y + 0.1);
                if p.y - y > 0.06 {
                    self.crates[k].pos.y = y;
                    self.out.push((To::All, true, ServerMsg::Crate { id: k as u8, k: self.crates[k] }));
                }
            }
        }
    }
    /// Pagsabog na nagtutumba ng mga sasakyan sa paligid.
    fn itulak(&mut self, pos: Vec3, r: f32, lakas: f32) {
        for k in 0..self.cars.len() {
            let c = &self.cars[k];
            let d = c.car.pos.distance(pos);
            if d > r { continue }
            let f = lakas * (1.0 - d / r).sqrt();
            let mut car = c.seats[0].and_then(|d| self.players[d as usize].as_ref()).and_then(|p| p.sim.car).unwrap_or(c.car);
            car.tulak(pos, f);
            self.ilagay(k, car);
        }
    }
    /// Palitan ang galaw ng sasakyan, pati ang hawak ng driver.
    fn ilagay(&mut self, k: usize, car: Car) {
        self.cars[k].car = car;
        self.cars[k].awake = self.tick;
        if let Some(p) = self.cars[k].seats[0].and_then(|d| self.players[d as usize].as_mut()) && p.sim.car.is_some() {
            p.sim.car = Some(car);
        }
    }
    /// Epekto ng pagsabog sa mga puno at kubo sa paligid.
    fn sabugin(&mut self, pos: Vec3, z: f32, by: u8) {
        let big = z > 1.2;
        let reach = if big { 3.0 * z } else { 1.5 };
        for id in self.world.marurupok(pos - Vec3::splat(reach), pos + Vec3::splat(reach)) {
            let m = self.world.marupok[id as usize];
            let near = pos.clamp(m.min, m.max);
            let d = near.distance(pos);
            let mid = (m.min + m.max) * 0.5;
            // `look_dir(yaw)` ay palayo sa pagsabog
            let away = mid - pos;
            let yaw = (-away.x).atan2(-away.z);
            match m.tibay {
                Tibay::Kubo if big && d < 1.0 => self.wasakin(id, yaw, false),
                Tibay::Kubo => self.sindihan(id, by),
                Tibay::Malaki | Tibay::Poste if d > if big { 1.6 * z } else { -1.0 } => {}
                Tibay::Niyog | Tibay::Kawayan if !big && d > 0.8 => {}
                _ if d < reach => self.wasakin(id, yaw, false),
                _ => {}
            }
        }
    }

    // ---- C4 at trip bomb ----

    /// Nasaan ngayon ang bomba at ang tayo ng kinakabitan nito; sumasabay sa sasakyan.
    fn bomba_sa(&self, b: &NetBomba) -> (Vec3, Vec3) {
        match b.car.and_then(|c| self.cars.get(c as usize)) {
            Some(c) => (c.car.pos + c.car.rot() * b.a, c.car.rot() * b.n),
            None => (b.a, b.n),
        }
    }
    fn ikabit(&mut self, id: usize, c4: bool, a: Vec3, b: Vec3, n: Vec3, car: Option<u8>) {
        let Some(squad) = self.players[id].as_ref().map(|p| p.squad) else { return };
        // hanggang apat na trip bomb bawat tao: nawawala ang pinakaluma
        if !c4 && self.bomba.iter().filter(|x| !x.b.c4 && x.b.by as usize == id).count() >= 4 && let Some(k) = self.bomba.iter().position(|x| !x.b.c4 && x.b.by as usize == id) {
            self.bomba.remove(k);
        }
        self.next_frag = self.next_frag.wrapping_add(1);
        self.bomba.push(Bomba { b: NetBomba { id: self.next_frag, by: id as u8, c4, a, b, n, car }, squad, mula: self.tick, putok: None });
        self.bomba_bago = true;
    }
    /// Remote: sunod-sunod na putok ng lahat ng C4 niya, pati ang nasa ere pa.
    fn pasabog(&mut self, id: usize) {
        let mut k = 0;
        for b in self.bomba.iter_mut().filter(|b| b.b.c4 && b.b.by as usize == id && b.putok.is_none()) {
            b.putok = Some(self.tick + 4 + k * 6);
            k += 1;
        }
        let mut air = vec![];
        self.frags.retain(|f| {
            let mine = f.2 == WeaponId::C4 && f.1 as usize == id;
            if mine {
                air.push(f.3.pos);
            }
            !mine
        });
        for at in air {
            self.explode(id, at, WeaponId::C4);
        }
    }
    /// Lipad ng C4: dumidikit sa unang tatamaan, pati sa sasakyan.
    fn dikitan(&mut self) {
        let mut stuck = vec![];
        for i in 0..self.frags.len() {
            let (_, by, kind, mut f) = self.frags[i];
            if kind != WeaponId::C4 {
                continue;
            }
            f.fuse -= DT;
            f.vel.y -= 14.0 * DT;
            let len = f.vel.length() * DT;
            let dir = f.vel.normalize_or(Vec3::NEG_Y);
            let reach = len + 0.05;
            let car = |o: Vec3, d: Vec3, l: f32| self.cars.iter().enumerate().filter(|(_, c)| c.car.pos.distance_squared(o) < 60.0).filter_map(|(k, c)| Some((c.car.ray(o, d, l)?, k))).min_by(|a, b| a.0.total_cmp(&b.0));
            let wall = self.world.raycast(f.pos, dir, reach, false);
            let on = car(f.pos, dir, wall.as_ref().map_or(reach, |h| h.t));
            if let Some((t, k)) = on {
                // tayo ng balat ng sasakyan: tatlong magkakatabing sinag
                let at = f.pos + dir * t;
                let u = dir.any_orthonormal_vector() * 0.05;
                let v = dir.cross(u);
                let back = f.pos - dir * 0.3;
                let q = |s: Vec3| self.cars[k].car.ray(back + s, dir, t + 0.8).map(|t| back + s + dir * t);
                let n = match (q(u), q(v)) {
                    (Some(a), Some(b)) => { let n = (a - at).cross(b - at).normalize_or(-dir); if n.dot(dir) > 0.0 { -n } else { n } }
                    _ => -dir,
                };
                let c = &self.cars[k].car;
                let r = c.rot().inverse();
                stuck.push((i, by, r * (at - c.pos), r * n, Some(k as u8)));
            } else if let Some(h) = wall {
                stuck.push((i, by, f.pos + dir * h.t, h.normal, None));
            } else {
                f.pos += dir * len;
                self.frags[i].3 = f;
            }
        }
        for (i, by, a, n, car) in stuck.into_iter().rev() {
            self.frags.remove(i);
            self.ikabit(by as usize, true, a, a, n, car);
        }
    }
    /// Nadadamay ang mga bombang malapit sa ibang pagsabog.
    fn sabayan(&mut self, pos: Vec3, r: f32) {
        for k in 0..self.bomba.len() {
            let d = self.bomba_sa(&self.bomba[k].b).0.distance(pos);
            if d < r && self.bomba[k].putok.is_none() {
                self.bomba[k].putok = Some(self.tick + 3 + (d * 1.5) as u32);
            }
        }
    }
    fn step_bomba(&mut self, live: bool) {
        let n = self.bomba.len();
        // pumanaw o umalis ang may-ari: patay na ang remote; ang trip bomb ay naiiwan
        let players = &self.players;
        self.bomba.retain(|b| players[b.b.by as usize].as_ref().is_some_and(|p| p.squad == b.squad && (p.alive || !b.b.c4 || b.putok.is_some())));
        self.bomba_bago |= self.bomba.len() != n;
        for k in 0..self.bomba.len() {
            let b = &self.bomba[k];
            let (at, nn) = self.bomba_sa(&b.b);
            let age = self.tick - b.mula;
            // nawala ang kinakabitan (nabuwal na puno, gumuhong kubo)
            if b.putok.is_none() && b.b.car.is_none() && age % 20 == 19 && nn.y < 0.6 && self.world.raycast(at + nn * 0.12, -nn, 0.40, false).is_none() {
                self.bomba[k].putok = Some(self.tick);
                continue;
            }
            if b.b.c4 || b.putok.is_some() || !live || age < 75 {
                continue;
            }
            let d = b.b.b - b.b.a;
            let len = d.length().max(0.01);
            let dir = d / len;
            let near = |lo: Vec3, hi: Vec3| lapit(b.b.a, b.b.b, lo, hi);
            let tao = self.players.iter().enumerate().filter_map(|(j, p)| {
                let p = p.as_ref().filter(|p| p.alive && p.squad != b.squad && p.sim.mode == Mode::Walk && p.sim.pos.distance_squared(b.b.a) < 100.0 && !self.sealed(j))?;
                let s = &p.sim;
                let (t, r) = near(s.pos + Vec3::Y * 0.18, s.pos + Vec3::Y * (s.height() - 0.15).max(0.25));
                // nakadapa: pati ang katawan sa likod ng ulo
                let flat = near(s.pos + Vec3::Y * 0.2, s.pos + Vec3::Y * 0.2 - look_dir(s.yaw, 0.0) * LYING);
                (r < 0.30).then_some(t).or((s.prone > 0.6 && flat.1 < 0.30).then_some(flat.0))
            }).next();
            let car = || self.cars.iter().filter(|c| c.car.speed.abs() > 0.4 && c.car.pos.distance_squared(b.b.a) < 160.0 && c.seats.iter().flatten().any(|s| self.players[*s as usize].as_ref().is_some_and(|p| p.squad != b.squad))).find_map(|c| c.car.ray(b.b.a, dir, len)).map(|t| t / len);
            if let Some(t) = tao.or_else(car) {
                // papalapit sa dumaan ang sabog
                self.bomba[k].b.a = b.b.a + d * t.clamp(0.0, 1.0) * 0.5;
                self.bomba[k].putok = Some(self.tick);
            }
        }
        // isa-isa, dahil ang isa ay maaaring magpasabog sa iba
        while let Some(k) = self.bomba.iter().position(|b| b.putok.is_some_and(|t| t <= self.tick)) {
            let (at, nn) = self.bomba_sa(&self.bomba[k].b);
            let b = self.bomba.remove(k);
            self.bomba_bago = true;
            self.explode(b.b.by as usize, at + nn * 0.22, if b.b.c4 { WeaponId::C4 } else { WeaponId::Trip });
        }
        for id in 0..MAX_PLAYERS {
            let Some(p) = self.players[id].as_mut() else { continue };
            let n = self.bomba.iter().filter(|b| b.b.c4 && b.putok.is_none() && b.b.by as usize == id).count() + self.frags.iter().filter(|f| f.2 == WeaponId::C4 && f.1 as usize == id).count();
            p.sim.c4_on = n as u8;
        }
        if std::mem::take(&mut self.bomba_bago) {
            self.out.push((To::All, true, ServerMsg::Bomba(self.bomba.iter().map(|b| b.b).collect())));
        }
    }

    /// Pagsabog ng sasakyan.
    fn blast(&mut self, by: Option<usize>, pos: Vec3, cause: Cause) {
        self.out.push((To::Near(pos, 900.0, 255), true, ServerMsg::Boom { pos, size: 1.5 }));
        self.sabugin(pos, 1.5, by.map_or(255, |b| b as u8));
        self.sabayan(pos, 6.0);
        self.butasin(pos, 1.6, by);
        self.itulak(pos, 6.5, 1.5);
        for j in 0..MAX_PLAYERS {
            let Some(p) = self.players[j].as_ref().filter(|p| p.alive) else { continue };
            let c = p.sim.pos + Vec3::Y * p.sim.height() * 0.6;
            let d = c.distance(pos);
            if d < 7.5 && self.world.line_of_sight(pos + Vec3::Y * 0.8, c) {
                self.damage(by, j, 120.0 * (1.0 - d / 7.5).powf(0.8), cause, Part::Body, Some(pos));
            }
        }
    }

    /// Granada, rocket o bala ng mortar.
    /// Pagsabog ng kahit anong may `blast`.
    fn explode(&mut self, owner: usize, pos: Vec3, w: WeaponId) {
        let (radius, power, steel) = w.stats().blast.unwrap_or((FRAG_RADIUS, w.stats().damage, 620.0));
        for k in 0..self.cars.len() {
            // layo mula sa balat ng sasakyan, hindi sa gitna
            let c = &self.cars[k].car;
            let st = c.kind.stats();
            let d = st.hull.iter().map(|(x, z)| (c.at(*x, 0.7, *z).distance(pos) - st.radius).max(0.0)).fold(f32::MAX, f32::min);
            if d < radius {
                // sa baluti, ang tama mismo ang mahalaga; kaunti lang ang epekto ng granada
                let k_ = if !self.cars[k].car.kind.armor() { 1.0 } else if w == WeaponId::Frag { 0.35 } else if d < 1.0 { 1.0 } else { 0.4 };
                self.hurt_car(k, steel * k_ * (1.0 - d / radius), Some(owner as u8));
            }
        }
        let size = match w { WeaponId::Rpg | WeaponId::Drone => 1.35, WeaponId::Mortar => 1.6, WeaponId::Kanyon => 1.75, WeaponId::C4 => 1.65, WeaponId::Trip => 1.2, _ => 1.0 };
        self.out.push((To::Near(pos, 1100.0, 255), true, ServerMsg::Boom { pos, size }));
        self.sabugin(pos, size, owner as u8);
        self.sabayan(pos, radius * 0.7);
        // lawak ng butas sa gusali, at tulak sa mga sasakyan
        let (hole, shove) = match w {
            WeaponId::C4 => (3.1, 2.6),
            WeaponId::Mortar => (2.3, 1.7),
            WeaponId::Kanyon => (2.2, 1.6),
            WeaponId::Rpg => (1.9, 1.4),
            WeaponId::Drone => (1.9, 1.4),
            WeaponId::Trip => (1.3, 1.2),
            _ => (0.8, 0.0),
        };
        self.butasin(pos, hole, Some(owner));
        if shove > 0.0 { self.itulak(pos, radius * 0.75, shove); }
        if !matches!(self.phase, Phase::Playing | Phase::Drop) {
            return;
        }
        let squad = self.players[owner].as_ref().map(|p| p.squad);
        for j in 0..MAX_PLAYERS {
            let Some(p) = &self.players[j] else { continue };
            if !p.alive || (Some(p.squad) == squad && j != owner) || self.sealed(j) {
                continue;
            }
            let c = p.sim.pos + Vec3::Y * p.sim.height() * 0.6;
            let d = c.distance(pos);
            // kanyon: hindi sapat na panangga ang mababang umbok ng lupa kung kita pa ang ulo
            let ulo = p.sim.pos + Vec3::Y * p.sim.height() * 0.95;
            if d < radius && (self.world.line_of_sight(pos, c) || w == WeaponId::Kanyon && self.world.line_of_sight(pos, ulo)) {
                // kanyon: patay agad ang malapit sa putok, kahit anong vest; sa labas nito, humihina hanggang sa dulo
                let dmg = if w != WeaponId::Kanyon { power * (1.0 - d / radius).powf(0.8) } else if d < KANYON_PATAY { 500.0 } else { power * ((radius - d) / (radius - KANYON_PATAY)).powf(0.8) };
                self.hurt(owner, j, dmg, w, Part::Body, pos);
            }
        }
    }

    /// Tama ng armas: dumadaan muna sa helmet o vest.
    fn hurt(&mut self, by: usize, to: usize, dmg: f32, weapon: WeaponId, part: Part, from: Vec3) {
        if !matches!(self.phase, Phase::Playing | Phase::Drop) {
            return;
        }
        let v = self.players[to].as_mut().unwrap();
        let gear = match part {
            Part::Head => Some((&mut v.sim.helmet, &HELMET)),
            Part::Body => Some((&mut v.sim.vest, &VEST)),
            Part::Legs => None,
        };
        let mut dmg = dmg;
        if let Some((g, table)) = gear.filter(|g| g.0.0 > 0) {
            let less = dmg * table[g.0 as usize].0;
            dmg -= less;
            g.1 = g.1.saturating_sub((less * 1.3).ceil() as u16);
            if g.1 == 0 {
                *g = (0, 0);
            }
        }
        let killed = self.damage(Some(by), to, dmg, Cause::Gun(weapon), part, Some(from));
        if by != to {
            self.out.push((To::One(by as u8), true, ServerMsg::Hit { part, killed, damage: dmg.min(255.0) as u8 }));
        }
    }

    fn damage(&mut self, by: Option<usize>, to: usize, dmg: f32, cause: Cause, part: Part, from: Option<Vec3>) -> bool {
        if !matches!(self.phase, Phase::Playing | Phase::Drop) {
            return false;
        }
        if self.ligtas(to) {
            return false;
        }
        let place = self.living().1;
        let total = self.players.iter().flatten().filter(|p| !p.late).count() as u8;
        let v = self.players[to].as_mut().unwrap();
        if !v.alive || (v.client.is_some() && GOD.load(Ordering::Relaxed)) {
            return false;
        }
        v.hp -= dmg;
        v.masakit = self.tick;
        self.out.push((To::One(to as u8), true, ServerMsg::Hurt { from, damage: dmg.min(255.0).ceil() as u8 }));
        if let (Some(b), Some(f)) = (&mut v.bot, from) {
            b.alert = Some(f);
        }
        if v.hp > 0.0 {
            return false;
        }
        let squad = v.squad;
        // may nakatayo pang kakampi: down muna, hindi patay
        let stand = |g: &Game| g.players.iter().enumerate().any(|(i, p)| i != to && p.as_ref().is_some_and(|p| p.alive && !p.sim.down && p.squad == squad));
        if self.royale() && self.cfg.squad > 1 && !self.players[to].as_ref().unwrap().sim.down && stand(self) {
            self.knock(to, by.filter(|k| *k != to), cause, part == Part::Head);
            return false;
        }
        let v = self.players[to].as_mut().unwrap();
        // ang nagpabagsak ang may kill, kahit iba o ang zone ang tumapos
        let (mut by, mut cause, mut part) = (by, cause, part);
        if let Some(f) = v.fell.take() && (f.by.is_some() || by.is_none()) {
            (by, cause, part) = (f.by.map(|b| b as usize), f.cause, if f.head { Part::Head } else { Part::Body });
        }
        (v.sim.down, v.helping) = (false, None);
        v.alive = false;
        v.hp = 0.0;
        v.watch = by.filter(|k| *k != to).map(|k| k as u8);
        let at = v.sim.pos;
        let kills = v.kills;
        self.bitaw(to);
        self.alight(to, true);
        if self.royale() {
            self.spill(to);
        }
        if let Some(k) = by.filter(|k| *k != to)
            && let Some(p) = &mut self.players[k]
        {
            p.kills += 1;
        }
        self.out.push((To::All, true, ServerMsg::Kill { killer: by.map(|b| b as u8), victim: to as u8, cause, head: part == Part::Head, at }));
        if !self.royale() {
            self.patay(to, by);
            return true;
        }
        // wala nang nakatayo sa squad: tapos na rin ang mga nakadown
        if self.collapse(squad) {
            return true;
        }
        // tapos na ang squad: ibigay ang pwesto
        if !self.players.iter().flatten().any(|p| p.alive && p.squad == squad) {
            for (i, p) in self.players.iter_mut().enumerate().filter_map(|(i, p)| p.as_mut().map(|p| (i, p))) {
                if p.squad == squad && !p.late {
                    p.place = place;
                    let k = if i == to { kills } else { p.kills };
                    self.out.push((To::One(i as u8), true, ServerMsg::Result { place, of: if self.cfg.squad > 1 { total.div_ceil(self.cfg.squad as u8) } else { total }, kills: k }));
                }
            }
        }
        self.roster(&[]);
        self.match_state();
        self.check_end();
        true
    }

    /// Pabagsakin nang hindi pa patay: gagapang hanggang buhayin o maubusan ng dugo.
    fn knock(&mut self, id: usize, by: Option<usize>, cause: Cause, head: bool) {
        self.bitaw(id);
        self.alight(id, true);
        let v = self.players[id].as_mut().unwrap();
        v.sim.fall_down();
        v.hp = 100.0;
        v.downs = v.downs.saturating_add(1);
        v.helping = None;
        v.fell = Some(Fell { by: by.map(|b| b as u8), cause, head });
        let secs = BLEED[(v.downs as usize - 1).min(BLEED.len() - 1)];
        let at = v.sim.pos;
        self.out.push((To::All, true, ServerMsg::Down { by: by.map(|b| b as u8), victim: id as u8, cause, head, at, secs }));
    }
    /// Kapag puro nakadown na lang ang natitira sa squad, tapos na sila. True kung may natapos.
    fn collapse(&mut self, squad: u8) -> bool {
        let of = |p: &Option<Player>| p.as_ref().filter(|p| p.alive && p.squad == squad).map(|p| p.sim.down);
        if self.players.iter().any(|p| of(p) == Some(false)) {
            return false;
        }
        let Some(k) = self.players.iter().position(|p| of(p) == Some(true)) else { return false };
        // ang susunod ay tatapusin din nito, isa-isa
        self.damage(None, k, 1e4, Cause::Zone, Part::Legs, None)
    }
    fn tell_squad(&mut self, squad: u8, m: ServerMsg) {
        for i in 0..MAX_PLAYERS {
            if self.players[i].as_ref().is_some_and(|p| p.squad == squad && p.client.is_some()) {
                self.out.push((To::One(i as u8), true, m.clone()));
            }
        }
    }
    /// Pagdurugo ng mga nakadown, at pagbuhay sa kanila ng mga kakampi.
    fn rescue(&mut self) {
        for id in 0..MAX_PLAYERS {
            let Some(p) = self.players[id].as_ref().filter(|p| p.alive) else { continue };
            let (at, eye, squad, old) = (p.sim.pos, p.sim.eye(), p.squad, p.helping);
            let busy = btn::FIRE | btn::JUMP | btn::FWD | btn::BACK | btn::LEFT | btn::RIGHT;
            let free = !p.sim.down && p.sim.mode == Mode::Walk && p.sim.vault.is_none() && p.held & btn::USE != 0 && p.held & busy == 0;
            let taken = |k: usize| self.players.iter().enumerate().any(|(i, q)| i != id && q.as_ref().is_some_and(|q| q.helping.is_some_and(|h| h.0 as usize == k)));
            let ok = |k: usize| self.players[k].as_ref().is_some_and(|q| q.alive && q.sim.down && q.squad == squad && q.sim.pos.distance(at) < REVIVE_R + if old.is_some_and(|h| h.0 as usize == k) { 0.4 } else { 0.0 } && self.world.line_of_sight(eye, q.sim.pos + Vec3::Y * 0.35));
            let who = if !free { None } else if let Some(h) = old.filter(|h| ok(h.0 as usize)) { Some(h.0 as usize) } else {
                (0..MAX_PLAYERS).filter(|k| ok(*k) && !taken(*k)).min_by(|a, b| {
                    let d = |k: &usize| self.players[*k].as_ref().unwrap().sim.pos.distance(at);
                    d(a).total_cmp(&d(b))
                })
            };
            if old.map(|h| h.0 as usize) != who {
                if let Some(h) = old {
                    self.tell_squad(squad, ServerMsg::Help { id: h.0, by: id as u8, tick: None });
                }
                if let Some(k) = who {
                    self.tell_squad(squad, ServerMsg::Help { id: k as u8, by: id as u8, tick: Some(self.tick) });
                }
                self.players[id].as_mut().unwrap().helping = who.map(|k| (k as u8, 0.0));
            }
            let Some((k, t)) = self.players[id].as_mut().unwrap().helping.as_mut() else { continue };
            *t += DT;
            if *t < REVIVE {
                continue;
            }
            let k = *k as usize;
            self.players[id].as_mut().unwrap().helping = None;
            let q = self.players[k].as_mut().unwrap();
            (q.sim.down, q.hp, q.fell) = (false, REVIVE_HP, None);
            (q.sim.cooldown, q.sim.trigger) = (0.5, true);
            self.out.push((To::All, true, ServerMsg::Up { id: k as u8, by: id as u8 }));
        }
        for id in 0..MAX_PLAYERS {
            let helped = self.players.iter().flatten().any(|q| q.helping.is_some_and(|h| h.0 as usize == id));
            let Some(p) = self.players[id].as_mut().filter(|p| p.alive && p.sim.down && !helped) else { continue };
            p.hp -= 100.0 / BLEED[(p.downs.max(1) as usize - 1).min(BLEED.len() - 1)] * DT;
            if p.hp <= 0.0 {
                self.damage(None, id, 1.0, Cause::Zone, Part::Legs, None);
            }
        }
    }

    fn snapshots(&self) -> Vec<(u8, Snapshot)> {
        let all: Vec<(NetPlayer, Vec3, u8)> = self.players.iter().enumerate().filter_map(|(i, p)| {
            let p = p.as_ref()?;
            let s = &p.sim;
            let f = |c: bool, b: u16| if c { b } else { 0 };
            Some((NetPlayer {
                id: i as u8, pos: pack_pos(s.pos), yaw: pack_angle(s.yaw), pitch: pack_angle(s.pitch), crouch: if s.down { p.hp.ceil().clamp(0.0, 100.0) as u8 } else { pack_stance(s.crouch, s.prone) }, seat: s.seat, weapon: s.weapon(), gear: s.vest.0 | s.helmet.0 << 2,
                flags: f(p.alive, F_ALIVE) | f(!s.grounded, F_AIR) | f(s.reload > 0.0, F_RELOAD) | f(s.aim > 0.5 || self.tick as f32 - p.fired < 50.0, F_AIM) | f(matches!(s.mode, Mode::Fall), F_FALL) | f(s.mode == Mode::Chute, F_CHUTE)
                    | f(s.heal > 0.0, F_HEAL) | f(s.sprint > 0.6, F_SPRINT) | f(s.swimming(), F_SWIM) | f(s.vault.is_some(), F_VAULT) | f(s.down, F_DOWN) | f(p.helping.is_some(), F_HELP) | f(s.wind > 0.0, F_COOK) | f(s.drone.is_some(), F_FPV),
            }, s.pos, p.squad))
        }).collect();
        let mut out = vec![];
        for (i, p) in self.players.iter().enumerate() {
            let Some(p) = p.as_ref().filter(|p| p.client.is_some()) else { continue };
            let sees = |n: &(NetPlayer, Vec3, u8)| {
                let q = self.players[n.0.id as usize].as_ref().unwrap();
                if n.0.id as usize == i || q.sim.mode == Mode::Plane {
                    return false;
                }
                let d = n.1.distance(p.view);
                n.2 == p.squad || Some(n.0.id) == p.watch || d < 180.0 || (d < SEE_R && (self.tick / 2 + n.0.id as u32) % 2 == 0)
            };
            out.push((i as u8, Snapshot {
                tick: self.tick, acked: p.last_seq, hp: p.hp.ceil() as u8, me: p.alive.then_some(p.sim), watch: p.watch.filter(|_| !p.alive),
                players: all.iter().filter(|n| sees(n)).map(|n| n.0).collect(),
                frags: self.frags.iter().filter(|f| f.3.pos.distance(p.view) < 200.0).map(|f| (f.0, f.2, pack_pos(f.3.pos))).collect(),
                // mga gumagalaw: palagi; mga nakaparada: paminsan-minsan
                cars: self.cars.iter().enumerate().filter(|(k, c)| c.car.pos.distance(p.view) < SEE_R + 100.0 && (self.tick < c.awake + 90 || (self.tick / 2 + *k as u32) % 24 == 0))
                    .map(|(k, c)| NetCar::new(k as u8, c.paint, (c.hp / c.car.kind.stats().hp * 100.0).ceil() as u8, &c.car)).collect(),
                drones: self.players.iter().enumerate().filter(|(j, _)| *j != i || !p.alive).filter_map(|(j, q)| Some((j as u8, q.as_ref()?.sim.drone?))).chain(self.hulog.iter().map(|h| (h.0, h.2)))
                    .filter(|(_, d)| d.pos.distance(p.view) < 420.0).map(|(by, d)| NetDrone::new(by, &d)).collect(),
            }));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bots_play_a_full_match() {
        for squad in [1, 4] {
            let mut g = Game::new(Config { fill: 40, squad, lobby: 1.0, ..Default::default() });
            g.fill_bots();
            let (mut kills, mut zone, mut armed, mut healed) = (0, 0, 0, 0);
            let (mut downs, mut ups) = (0, 0);
            let mut win = None;
            let t0 = std::time::Instant::now();
            let mut worst = 0.0f32;
            for t in 0..60 * 60 * 13 {
                let s = std::time::Instant::now();
                g.step();
                worst = worst.max(s.elapsed().as_secs_f32() * 1000.0);
                for p in g.players.iter().flatten().filter(|p| p.alive) {
                    let h = g.world.height(p.sim.pos.x, p.sim.pos.z).max(SWIM);
                    assert!(p.sim.pos.y > h - 0.05, "lumubog: {}", p.sim.pos);
                    healed = healed.max(p.sim.heal as i32);
                }
                if t % 3600 == 0 {
                    let n = g.players.iter().flatten().filter(|p| p.alive && p.sim.slots[0].is_some()).count();
                    armed = armed.max(n);
                    println!("{} min: buhay {}, may baril {n}, zone {} r {:.0}", t / 3600, g.living().0, g.zone.stage, g.zone.now(g.tick as f32).1);
                }
                for (_, _, m) in g.out.drain(..) {
                    match m {
                        ServerMsg::Kill { cause, .. } => { kills += 1; zone += (cause == Cause::Zone) as i32 }
                        ServerMsg::Down { .. } => downs += 1,
                        ServerMsg::Up { .. } => ups += 1,
                        ServerMsg::Match { phase: Phase::Ended(w), .. } => win = Some((w, t / 60)),
                        _ => {}
                    }
                }
                if win.is_some() {
                    break;
                }
            }
            let secs = t0.elapsed().as_secs_f32();
            assert!((squad > 1) == (downs > 0));
            println!("nadown {downs}, nabuhay {ups}");
            println!("squad {squad}: kills {kills} (zone {zone}), panalo {win:?}, {secs:.1}s totoong oras, pinakamabagal na tick {worst:.1} ms");
            assert!(win.is_some() && kills > 25 && armed > 8, "armed {armed}");
        }
    }
    fn two_people() -> (Game, usize, usize) {
        let mut g = Game::new(Config { fill: 0, lobby: 1.0, squad: 2, ..Default::default() });
        NEAR_CAR.store(true, Ordering::Relaxed);
        g.join(1, None);
        g.join(2, None);
        g.join(3, None);
        for _ in 0..70 {
            g.step();
        }
        g.phase = Phase::Playing;
        NEAR_CAR.store(false, Ordering::Relaxed);
        g.cars.sort_by_key(|c| c.car.kind != Ride::Jeep);
        let car = g.cars[0].car;
        for id in 0..3 {
            let p = g.players[id].as_mut().unwrap();
            // ang ikatlo ay malayong kalaban para hindi matapos ang laban
            (p.alive, p.hp, p.squad, p.auto) = (true, 100.0, if id < 2 { 1 } else { 7 }, false);
            p.sim = PlayerSim::spawn(car.exit(id as u8 % 2, &g.world).unwrap() + Vec3::X * if id < 2 { 0.0 } else { 300.0 }, Vec3::ZERO, Mode::Walk);
        }
        g.out.clear();
        (g, 0, 1)
    }
    fn hold(g: &mut Game, id: usize, b: u16, ticks: usize) {
        for _ in 0..ticks {
            let p = g.players[id].as_mut().unwrap();
            let seq = p.queue.back().map_or(p.last_seq, |i| i.seq) + 1;
            p.queue.push_back(Input { seq, buttons: b, slot: 255, yaw: p.sim.yaw, pitch: p.sim.pitch, view_tick: g.tick as f32 });
            g.step();
        }
    }
    #[test]
    fn jeep_carries_people() {
        let (mut g, a, b) = two_people();
        let start = g.cars[0].car.pos;
        g.message(1, ClientMsg::Board(0));
        g.message(2, ClientMsg::Board(0));
        assert_eq!(g.players[a].as_ref().unwrap().sim.seat, Some(Seat { car: 0, seat: 0 }));
        assert_eq!(g.players[b].as_ref().unwrap().sim.seat, Some(Seat { car: 0, seat: 1 }));
        hold(&mut g, a, btn::FWD, 180);
        let c = g.cars[0].car;
        assert!(c.pos.distance(start) > 4.0, "{} -> {}", start, c.pos);
        let pb = g.players[b].as_ref().unwrap().sim.pos;
        assert!(pb.distance(c.seat(1)) < 0.6, "naiwan ang pasahero");
        // bomba at busina
        g.out.clear();
        hold(&mut g, a, btn::AIM, 100);
        hold(&mut g, a, btn::FIRE, 3);
        assert_eq!(g.out.iter().filter(|m| matches!(m.2, ServerMsg::Rev { .. })).count(), 2);
        assert_eq!(g.out.iter().filter(|m| matches!(m.2, ServerMsg::Horn { .. })).count(), 1);
        // lipat upuan, preno, baba
        g.message(2, ClientMsg::Shift(4));
        assert_eq!(g.cars[0].seats[4], Some(b as u8));
        hold(&mut g, a, btn::JUMP, 240);
        assert!(g.cars[0].car.speed == 0.0 && g.cars[0].car.brake);
        g.message(1, ClientMsg::Board(255));
        let p = g.players[a].as_ref().unwrap();
        assert!(p.sim.mode == Mode::Walk && p.sim.seat.is_none() && g.cars[0].seats[0].is_none());
        // sumabog: damay ang nasa loob
        let hp = g.players[b].as_ref().unwrap().hp;
        g.hurt_car(0, 1e6, None);
        let p = g.players[b].as_ref().unwrap();
        assert!(!p.alive || p.hp < hp);
        assert_eq!(g.cars[0].hp, 0.0);
        g.message(1, ClientMsg::Board(0));
        assert!(g.players[a].as_ref().unwrap().sim.seat.is_none(), "sumakay sa sunog");
    }
    #[test]
    fn mates_go_down_and_get_revived() {
        let (mut g, a, b) = two_people();
        // patag at bukas na lugar, magkatabi
        let at = g.world.pois[0].1 + Vec3::new(-28.0, 0.0, 4.0);
        for (k, id) in [a, b].into_iter().enumerate() {
            let p = at + Vec3::X * k as f32 * 1.2;
            g.players[id].as_mut().unwrap().sim = PlayerSim::spawn(p.with_y(g.world.height(p.x, p.z) + 0.02), Vec3::ZERO, Mode::Walk);
        }
        let hp = |g: &Game, id: usize| { let p = g.players[id].as_ref().unwrap(); (p.alive, p.sim.down, p.hp) };
        g.damage(Some(2), b, 500.0, Cause::Gun(WeaponId::Ar4), Part::Body, None);
        assert_eq!(hp(&g, b), (true, true, 100.0));
        assert!(g.out.iter().any(|m| matches!(m.2, ServerMsg::Down { by: Some(2), victim: 1, .. })));
        // nauubos ang dugo; hindi makabaril at mabagal gumapang
        hold(&mut g, a, 0, 120);
        assert!((95.0..98.5).contains(&hp(&g, b).2), "{:?}", hp(&g, b));
        let from = g.players[b].as_ref().unwrap().sim.pos;
        let yaw = g.players[b].as_ref().unwrap().sim.yaw;
        for (w, _) in [(btn::FWD | btn::SPRINT | btn::FIRE, 0), (btn::BACK, 0)] {
            hold(&mut g, b, w, 60);
        }
        let d = g.players[b].as_ref().unwrap().sim.pos.distance(from);
        assert!(d < 1.2 && g.shells.is_empty(), "{d} {yaw}");
        // binitawan sa kalagitnaan: walang nangyari
        hold(&mut g, a, btn::USE, 200);
        hold(&mut g, a, 0, 2);
        hold(&mut g, a, btn::USE, 200);
        assert!(hp(&g, b).1);
        hold(&mut g, a, btn::USE | btn::CROUCH, 200);
        assert_eq!(hp(&g, b), (true, false, REVIVE_HP));
        assert!(g.out.iter().any(|m| matches!(m.2, ServerMsg::Up { id: 1, by: 0 })));
        // ikalawang down ay mas maikli; kapag nadown din ang huling nakatayo, tapos ang squad at sa nagpabagsak ang kills
        g.damage(Some(2), b, 500.0, Cause::Gun(WeaponId::Ar4), Part::Head, None);
        assert_eq!(g.players[b].as_ref().unwrap().downs, 2);
        g.out.clear();
        g.damage(None, a, 500.0, Cause::Zone, Part::Legs, None);
        assert!(!hp(&g, a).0 && !hp(&g, b).0);
        assert_eq!(g.players[2].as_ref().unwrap().kills, 1);
        assert_eq!(g.out.iter().filter(|m| matches!(m.2, ServerMsg::Result { place: 2, .. })).count(), 2);
        assert!(matches!(g.phase, Phase::Ended(Some(7))));
    }
    #[test]
    fn bleeding_out_credits_the_shooter() {
        let (mut g, a, b) = two_people();
        g.damage(Some(2), b, 500.0, Cause::Gun(WeaponId::Lr7), Part::Head, None);
        hold(&mut g, a, 0, 60 * 61);
        assert!(g.players[a].as_ref().unwrap().alive && !g.players[b].as_ref().unwrap().alive);
        assert_eq!(g.players[2].as_ref().unwrap().kills, 1);
    }
    #[test]
    fn people_hang_on_the_back() {
        let (mut g, a, b) = two_people();
        g.message(1, ClientMsg::Board(0));
        let c = g.cars[0].car;
        // mula sa likod, sa kanang gilid
        g.players[b].as_mut().unwrap().sim = PlayerSim::spawn(c.at(0.7, 0.1, -4.4), Vec3::ZERO, Mode::Walk);
        g.message(2, ClientMsg::Board(0));
        assert_eq!(g.players[b].as_ref().unwrap().sim.seat, Some(Seat { car: 0, seat: HANG }));
        hold(&mut g, a, btn::FWD, 200);
        hold(&mut g, b, 0, 1);
        let p = &g.players[b].as_ref().unwrap().sim;
        assert!(p.crouch == 0.0 && p.pos.distance(g.cars[0].car.seat(HANG)) < 0.6);
        g.message(2, ClientMsg::Shift(HANG + 1));
        assert_eq!(g.cars[0].seats[HANG as usize + 1], Some(b as u8));
        g.message(2, ClientMsg::Board(255));
        assert_eq!(g.players[b].as_ref().unwrap().sim.mode, Mode::Walk);
    }
    #[test]
    fn motor_throws_riders_in_a_crash() {
        let (mut g, a, _) = two_people();
        let k = g.cars.iter().position(|c| c.car.kind == Ride::Motor).expect("walang motor sa mapa");
        let c = g.cars[k].car;
        g.players[a].as_mut().unwrap().sim = PlayerSim::spawn(c.exit(0, &g.world).unwrap(), Vec3::ZERO, Mode::Walk);
        g.message(1, ClientMsg::Board(k as u8));
        assert!(g.players[a].as_ref().unwrap().sim.car.is_some());
        hold(&mut g, a, btn::FWD, 60);
        assert!(g.cars[k].car.speed > 3.0);
        // tuluyang bangga
        g.crashed(a, 14.0);
        let p = g.players[a].as_ref().unwrap();
        assert!(p.sim.mode == Mode::Walk && p.hp < 100.0 && p.hp > 0.0, "{}", p.hp);
    }
    #[test]
    fn molotov_burns_and_goes_out() {
        let (mut g, a, _) = two_people();
        let foe = 2;
        let at = g.players[a].as_ref().unwrap().sim.pos;
        let there = (0..16).map(|k| { let d = Vec2::from_angle(k as f32 * 0.4) * 9.0; let q = at + Vec3::new(d.x, 0.0, d.y); q.with_y(g.world.height(q.x, q.z)) }).find(|q| g.world.line_of_sight(at + Vec3::Y * 1.5, *q + Vec3::Y * 0.4)).unwrap();
        g.players[foe].as_mut().unwrap().sim = PlayerSim::spawn(there, Vec3::ZERO, Mode::Walk);
        let p = &mut g.players[a].as_mut().unwrap().sim;
        p.take(Item::Molotov, 2);
        assert_eq!((p.slots[4], p.molos), (Some(WeaponId::Molotov), 2));
        p.take(Item::Frag, 1);
        p.slot = 4;
        g.frags.push((1, a as u8, WeaponId::Molotov, Frag { pos: there + Vec3::Y * 2.0, vel: Vec3::NEG_Y * 5.0, fuse: 7.0 }));
        hold(&mut g, foe, 0, 60);
        assert_eq!(g.fires.len(), 1);
        assert!(g.out.iter().any(|m| matches!(m.2, ServerMsg::Fire { .. })));
        let hp = g.players[foe].as_ref().unwrap().hp;
        assert!(hp < 95.0 && hp > 60.0, "{hp}");
        for _ in 0..(FIRE_TIME as usize + 1) * 60 { g.step(); }
        assert!(g.fires.is_empty());
    }
    /// Dalawang puntong bukas ang pagitan na may ganitong layo.
    fn open_line(g: &Game, far: f32) -> (Vec3, Vec3) {
        for k in 0..40000 {
            let a = Vec2::from_angle(k as f32 * 2.4) * (40.0 + k as f32 * 0.02);
            let b = a + Vec2::from_angle(k as f32 * 0.77) * far;
            let at = |v: Vec2| Vec3::new(v.x, g.world.height(v.x, v.y), v.y);
            let (a, b) = (at(a), at(b));
            let clear = |p: Vec3| p.y > 0.8 && !g.world.overlaps(p + Vec3::new(-0.6, 0.1, -0.6), p + Vec3::new(0.6, 60.0, 0.6));
            if clear(a) && clear(b) && g.world.line_of_sight(a + Vec3::Y * 1.6, b + Vec3::Y * 0.5) && g.world.line_of_sight(a + Vec3::Y * 1.6, b + Vec3::Y * 1.8) {
                return (a, b);
            }
        }
        panic!("walang bukas na linya");
    }
    fn stand(g: &mut Game, id: usize, at: Vec3) {
        g.players[id].as_mut().unwrap().sim = PlayerSim::spawn(at, Vec3::ZERO, Mode::Walk);
    }
    #[test]
    fn sniper_bullets_fly_and_must_lead() {
        let (mut g, a, _) = two_people();
        let foe = 2;
        let (p, q) = open_line(&g, 260.0);
        stand(&mut g, a, p);
        stand(&mut g, foe, q);
        hold(&mut g, foe, 0, 70);
        let eye = p + Vec3::Y * 1.6;
        let w = WeaponId::Lr7;
        let shot = |g: &mut Game, up: f32, side: Vec3| {
            g.players[foe].as_mut().unwrap().hp = 100.0;
            let d = g.players[foe].as_ref().unwrap().sim.pos + Vec3::Y * 1.2 + side - eye;
            let dir = look_dir((-d.x).atan2(-d.z), (d.y / d.length()).asin() + up);
            let now = g.tick as f32;
            g.shoot(a, now, w, eye, dir, 0);
            let mut n = 0;
            while !g.shells.is_empty() {
                g.step();
                n += 1;
            }
            (n, g.players[foe].as_ref().unwrap().hp)
        };
        // diretso: bumabagsak ang bala bago makarating
        let (n, hp) = shot(&mut g, 0.0, Vec3::ZERO);
        println!("260 m: {n} ticks sa hangin");
        assert!(n > 20 && n < 45, "{n}");
        assert!(hp > 0.0, "hindi dapat tumama sa katawan nang walang angat");
        // may tamang angat: tama
        let (_, hp) = shot(&mut g, w.hold(260.0), Vec3::ZERO);
        assert!(hp <= 0.0, "{hp}");
    }
    #[test]
    fn c4_sticks_waits_and_answers_only_its_remote() {
        let (mut g, a, mate) = two_people();
        let foe = 2;
        let (p, q) = open_line(&g, 60.0);
        stand(&mut g, a, p);
        stand(&mut g, foe, q);
        {
            let s = &mut g.players[a].as_mut().unwrap().sim;
            s.take(Item::C4, 2);
            (s.slot, s.pitch) = (4, -0.5);
            assert_eq!(s.weapon(), WeaponId::C4);
        }
        hold(&mut g, a, 0, 60);
        for k in 1..=2 {
            hold(&mut g, a, btn::FIRE, 60);
            hold(&mut g, a, 0, 90);
            assert_eq!((g.bomba.len(), g.players[a].as_ref().unwrap().sim.c4_on), (k, k as u8));
        }
        // ubos na ang C4: ang remote ang nasa kamay
        assert_eq!(g.players[a].as_ref().unwrap().sim.weapon(), WeaponId::Remote);
        let at = g.bomba_sa(&g.bomba[0].b).0;
        assert!(at.distance(p) > 1.0 && at.distance(p) < 14.0, "{}", at.distance(p));
        // nakalapit ang kalaban; walang mangyayari hangga't hindi pinipindot
        let near = at + (q - p).normalize() * 1.5;
        let spot = near.with_y(g.world.height(near.x, near.z));
        stand(&mut g, foe, spot);
        let spot = near.with_y(g.world.height(near.x, near.z));
        stand(&mut g, mate, spot);
        g.players[a].as_mut().unwrap().sim.pos = q;
        hold(&mut g, a, 0, 120);
        assert!(g.players[foe].as_ref().unwrap().hp == 100.0 && g.bomba.len() == 2);
        hold(&mut g, a, btn::AIM, 40);
        assert!(g.bomba.is_empty());
        let f = g.players[foe].as_ref().unwrap();
        assert!(!f.alive || f.hp < 20.0, "{}", f.hp);
        assert_eq!(g.players[mate].as_ref().unwrap().hp, 100.0);
        hold(&mut g, a, 0, 60);
        assert_ne!(g.players[a].as_ref().unwrap().sim.weapon(), WeaponId::Remote);
    }
    #[test]
    fn c4_rides_with_the_car_and_dies_with_its_owner() {
        let (mut g, a, _) = two_people();
        let c = g.cars[0].car;
        let from = c.at(3.0, 0.9, 0.0);
        let dir = (c.at(0.0, 0.9, 0.0) - from).normalize();
        let throw = |g: &mut Game| {
            g.frags.push((900 + g.tick as u16, a as u8, WeaponId::C4, Frag { pos: from, vel: dir * DIKIT_V, fuse: 60.0 }));
            for _ in 0..60 { g.step(); }
        };
        throw(&mut g);
        assert_eq!(g.bomba.len(), 1);
        assert_eq!(g.bomba[0].b.car, Some(0));
        let was = g.bomba_sa(&g.bomba[0].b);
        assert!(was.1.dot(dir) < -0.6, "{:?}", was.1);
        g.cars[0].car.pos += Vec3::X * 5.0;
        assert!((g.bomba_sa(&g.bomba[0].b).0 - was.0 - Vec3::X * 5.0).length() < 0.01);
        g.cars[0].car.pos -= Vec3::X * 5.0;
        let hp = g.cars[0].hp;
        let far = c.pos + Vec3::new(40.0, 0.0, 0.0);
        let spot = far.with_y(g.world.height(far.x, far.z));
        stand(&mut g, a, spot);
        g.pasabog(a);
        for _ in 0..30 { g.step(); }
        assert!(g.bomba.is_empty() && g.cars[0].hp < hp - 1200.0, "{hp} {}", g.cars[0].hp);
        // patay ang may-ari: patay ang remote
        g.cars[0].hp = hp;
        g.cars[0].burn = None;
        throw(&mut g);
        assert_eq!(g.bomba.len(), 1);
        g.players[a].as_mut().unwrap().alive = false;
        g.step();
        assert!(g.bomba.is_empty());
    }
    #[test]
    fn trip_bomb_knows_friend_from_foe() {
        let (mut g, a, mate) = two_people();
        let foe = 2;
        let (p, q) = open_line(&g, 60.0);
        stand(&mut g, foe, q);
        stand(&mut g, a, p);
        {
            let s = &mut g.players[a].as_mut().unwrap().sim;
            s.take(Item::Trip, 1);
            (s.slot, s.pitch) = (4, -0.8);
        }
        hold(&mut g, a, 0, 60);
        hold(&mut g, a, btn::FIRE, 5);
        hold(&mut g, a, 0, 100);
        assert_eq!(g.bomba.len(), 1);
        let b = g.bomba[0].b;
        assert!(!b.c4 && b.a.distance(b.b) > 1.5);
        let mid = (b.a + b.b) / 2.0;
        let on = |g: &Game| mid.with_y(g.world.height(mid.x, mid.z));
        let far = q + Vec3::X * 2.0;
        let spot = far.with_y(g.world.height(far.x, far.z));
        stand(&mut g, a, spot);
        // kakampi: ligtas dumaan
        let at = on(&g);
        stand(&mut g, mate, at);
        hold(&mut g, mate, 0, 60);
        assert_eq!(g.bomba.len(), 1);
        stand(&mut g, foe, at + (p - q).normalize() * 1.2);
        hold(&mut g, foe, 0, 30);
        assert_eq!(g.bomba.len(), 1, "hindi pa niya nasasagi");
        stand(&mut g, foe, at);
        hold(&mut g, foe, 0, 5);
        assert!(g.bomba.is_empty());
        let f = g.players[foe].as_ref().unwrap();
        assert!(!f.alive || f.hp < 40.0, "{}", f.hp);
        assert_eq!(g.players[mate].as_ref().unwrap().hp, 100.0);
    }
    fn gusali_na(g: &Game, name: &str) -> usize {
        g.world.gusali.iter().position(|b| g.world.objects[b.of as usize].prefab == name).unwrap()
    }
    #[test]
    fn houses_break_where_hit_and_fall_on_people() {
        let (mut g, a, _) = two_people();
        let foe = 2;
        let h = gusali_na(&g, "bahay1");
        let (min, max) = (g.world.gusali[h].min, g.world.gusali[h].max);
        let y = g.world.objects[g.world.gusali[h].of as usize].pos.y;
        let far = Vec3::new(min.x - 60.0, 0.0, min.z);
        let spot = far.with_y(g.world.height(far.x, far.z));
        stand(&mut g, a, spot);
        // mortar sa bubong: butas lang doon
        let top = Vec3::new(min.x + 2.5, max.y + 3.0, min.z + 2.5);
        let t = g.world.raycast(top, Vec3::NEG_Y, 20.0, false).unwrap().t;
        g.out.clear();
        g.explode(a, top - Vec3::Y * t, WeaponId::Mortar);
        let one = g.world.sira_na(h);
        assert!(one > 0.01 && one < 0.35, "{one}");
        let msg = g.out.iter().find_map(|m| match &m.2 { ServerMsg::Wasak { g, tama, .. } => Some((*g, kalas(tama).count())), _ => None });
        assert!(msg.is_some_and(|m| m.0 as usize == h && m.1 > 2), "{msg:?}");
        // kalaban sa loob; ubusin ang mga dingding sa ibaba
        let mid = Vec3::new((min.x + max.x) * 0.5, y + 1.0, (min.z + max.z) * 0.5);
        let spot = mid.with_y(g.world.floor(mid, 0.3, y + 1.0) + 0.02);
        stand(&mut g, foe, spot);
        for p in 0..40 {
            let t = p as f32 / 40.0 * std::f32::consts::TAU;
            let at = Vec3::new(mid.x + t.cos() * (max.x - min.x) * 0.55, y + 1.0, mid.z + t.sin() * (max.z - min.z) * 0.55).clamp(min, max);
            // ang gumuguho lang ang makakasakit, hindi ang sabog
            g.butasin(at, 2.2, Some(a));
            if g.world.sira_na(h) > 0.8 { break }
        }
        assert!(g.world.sira_na(h) > 0.8, "{}", g.world.sira_na(h));
        let f = g.players[foe].as_ref().unwrap();
        assert!(!f.alive || f.hp < 80.0 || f.sim.down, "{}", f.hp);
        assert!(g.world.mga_bunton(h).count() > 3);
        // ang huli nang pumasok ay nakakakuha ng buong listahan
        let list = hanay(&g.world.mga_wala(h));
        let w = g.world.fork();
        w.alisin(h, kalas(&list));
        assert_eq!(w.mga_wala(h), g.world.mga_wala(h));
        assert_eq!(w.mga_bunton(h).count(), g.world.mga_bunton(h).count());
    }
    /// Bilis ng isang tick na may 40 bots: buo ang isla, at pagkatapos masira ang 80 gusali. cargo test --release -- --ignored bilis_ng_sira --nocapture
    #[test]
    #[ignore]
    fn bilis_ng_sira() {
        let mut g = Game::new(Config { fill: 40, lobby: 1.0, ..Default::default() });
        g.fill_bots();
        for _ in 0..60 * 100 { g.step(); g.out.clear(); }
        let run = |g: &mut Game| {
            let (mut worst, t0) = (0.0f64, std::time::Instant::now());
            for _ in 0..1200 {
                let t = std::time::Instant::now();
                g.step();
                g.out.clear();
                worst = worst.max(t.elapsed().as_secs_f64() * 1e3);
            }
            (t0.elapsed().as_secs_f64() / 1.2, worst)
        };
        println!("buo: {:?} ms (karaniwan, pinakamabagal)", run(&mut g));
        let t = std::time::Instant::now();
        for k in 0..80 {
            let b = &g.world.gusali[k];
            let p = Vec3::new(b.min.x + 0.5, b.lo.y + 2.0, (b.min.z + b.max.z) * 0.5);
            g.butasin(p, 3.1, None);
        }
        println!("80 na butas: {:.2} ms bawat isa", t.elapsed().as_secs_f64() * 1e3 / 80.0);
        println!("sira: {:?} ms", run(&mut g));
    }
    #[test]
    fn a_jeep_dents_a_house_only_when_fast() {
        for (kind, name, v, hole) in [(Ride::Jeep, "bahay2", 5.0, false), (Ride::Jeep, "bahay2", 14.0, true), (Ride::Trak, "bahay2", 14.0, true), (Ride::Trike, "bahay2", 12.0, true), (Ride::Motor, "bahay2", 14.0, false)] {
            let (mut g, a, _) = two_people();
            let h = gusali_na(&g, name);
            let (min, max) = (g.world.gusali[h].min, g.world.gusali[h].max);
            let mut car = Car::park(kind, min.x - 7.0, min.z + (max.z - min.z) * 0.3, -std::f32::consts::FRAC_PI_2, &g.world);
            car.speed = v;
            g.add_car(car, 0);
            let k = g.cars.len() - 1;
            let full = g.cars[k].hp;
            let start = car.exit(0, &g.world).unwrap();
            stand(&mut g, a, start);
            g.message(1, ClientMsg::Board(k as u8));
            g.players[a].as_mut().unwrap().sim.car.as_mut().unwrap().speed = v;
            hold(&mut g, a, if v > 6.0 { btn::FWD } else { 0 }, 90);
            let n = g.world.mga_wala(h).len();
            let hp = g.players[a].as_ref().unwrap().hp;
            let c = g.cars[k].car;
            println!("{kind:?} {v} m/s: nawala {n} bahagi, sasakyan {:.0}%, driver {hp:.0}, x {:.1} mula dingding", g.cars[k].hp / full * 100.0, c.pos.x - min.x);
            assert_eq!(n > 0, hole, "{kind:?} {v}");
        }
    }
    #[test]
    fn collapse_hurts_by_how_much_falls_on_you() {
        for name in ["tindahan", "bahay1", "bahay2", "gusali3"] {
            for up in [false, true] {
                let (mut g, a, mate) = two_people();
                let h = gusali_na(&g, name);
                let (min, max) = (g.world.gusali[h].min, g.world.gusali[h].max);
                let y = g.world.objects[g.world.gusali[h].of as usize].pos.y;
                let far = Vec3::new(min.x - 60.0, 0.0, min.z);
                let spot = far.with_y(g.world.height(far.x, far.z));
                stand(&mut g, a, spot);
                let mid = Vec3::new((min.x + max.x) * 0.5, y + if up { 4.6 } else { 1.0 }, (min.z + max.z) * 0.5);
                let spot = mid.with_y(g.world.floor(mid, 0.3, mid.y) + 0.02);
                // kakampi ng nagpasabog, at kalaban, sa iisang puwesto
                stand(&mut g, mate, spot);
                stand(&mut g, 2, spot);
                for k in 0..60 {
                    let t = k as f32 / 40.0 * std::f32::consts::TAU;
                    let at = Vec3::new(mid.x + t.cos() * (max.x - min.x) * 0.55, y + 1.0, mid.z + t.sin() * (max.z - min.z) * 0.55).clamp(min, max);
                    g.butasin(at, 2.2, Some(a));
                    if g.world.sira_na(h) > 0.8 { break }
                }
                let hp = |g: &Game, i: usize| { let p = g.players[i].as_ref().unwrap(); (p.hp, p.alive, p.sim.down) };
                let f = hp(&g, 2);
                assert!(!f.1 || f.0 < if up { 97.0 } else { 80.0 }, "{name} {up} {f:?}");
                println!("{name} {} sira {:.2}: kakampi {:?} kalaban {:?}", if up { "taas" } else { "baba" }, g.world.sira_na(h), hp(&g, mate), hp(&g, 2));
            }
        }
    }
    #[test]
    fn a_tank_leaves_a_hole_through_the_house() {
        let (mut g, a, _) = two_people();
        let h = gusali_na(&g, "bahay2");
        let (min, max) = (g.world.gusali[h].min, g.world.gusali[h].max);
        let car = Car::park(Ride::Tank, min.x - 8.0, (min.z + max.z) * 0.5, -std::f32::consts::FRAC_PI_2, &g.world);
        g.add_car(car, 0);
        let k = g.cars.len() - 1;
        g.cars[k].car.speed = 6.0;
        let start = g.cars[k].car.exit(0, &g.world).unwrap();
        stand(&mut g, a, start);
        g.message(1, ClientMsg::Board(k as u8));
        assert_eq!(g.players[a].as_ref().unwrap().sim.mode, Mode::Ride);
        hold(&mut g, a, btn::FWD, 60 * 9);
        let c = g.players[a].as_ref().unwrap().sim.car.unwrap();
        println!("tanke {:?} dingding {min:?} {max:?} sira {:.2}", c.pos, g.world.sira_na(h));
        assert!(c.pos.x > min.x + 3.0 && g.world.sira_na(h) > 0.03);
    }
    #[test]
    fn a_blast_flips_a_parked_jeep_and_a_push_rights_it() {
        let (mut g, a, _) = two_people();
        let c = g.cars[0].car;
        assert!(c.kind.taob().is_some(), "{:?}", c.kind);
        let far = c.pos + Vec3::new(45.0, 0.0, 0.0);
        let spot = far.with_y(g.world.height(far.x, far.z));
        stand(&mut g, a, spot);
        g.cars[0].hp = 1e6;
        g.explode(a, c.at(-1.6, 0.2, 0.0), WeaponId::C4);
        for _ in 0..200 { g.step(); }
        assert!(g.cars[0].car.nakataob(), "{}", g.cars[0].car.taob);
        g.cars[0].hp = 500.0;
        let near = g.cars[0].car.exit(0, &g.world).unwrap();
        stand(&mut g, a, near);
        g.message(1, ClientMsg::Board(0));
        assert_eq!(g.players[a].as_ref().unwrap().sim.mode, Mode::Walk);
        for _ in 0..150 { g.step(); }
        assert_eq!(g.cars[0].car.taob, 0.0);
        g.message(1, ClientMsg::Board(0));
        assert_eq!(g.players[a].as_ref().unwrap().sim.mode, Mode::Ride);
    }
    #[test]
    fn rocket_breaks_a_jeep_and_hurts_people_near() {
        let (mut g, a, b) = two_people();
        let c = g.cars[0].car;
        let side = (0..40).map(|k| { let d = Vec2::from_angle(k as f32 * 0.157) * 26.0; let q = c.pos + Vec3::new(d.x, 0.0, d.y); q.with_y(g.world.height(q.x, q.z)) }).find(|q| g.world.line_of_sight(*q + Vec3::Y * 1.6, c.at(0.0, 0.9, 0.0))).unwrap();
        stand(&mut g, a, side);
        g.players[b].as_mut().unwrap().squad = 9;
        let near = c.exit(1, &g.world).unwrap();
        stand(&mut g, b, near);
        hold(&mut g, b, 0, 20);
        let eye = side + Vec3::Y * 1.6;
        let now = g.tick as f32;
        g.shoot(a, now, WeaponId::Rpg, eye, (c.at(0.0, 0.9, 0.0) - eye).normalize(), 0);
        for _ in 0..120 { g.step(); }
        assert!(g.shells.is_empty());
        assert_eq!(g.cars[0].hp, 0.0);
        let p = g.players[b].as_ref().unwrap();
        assert!(!p.alive || p.hp < 60.0, "{}", p.hp);
        assert!(g.out.iter().any(|m| matches!(m.2, ServerMsg::Boom { .. })));
    }
    #[test]
    fn mortar_shell_comes_down_on_the_target() {
        let (mut g, a, _) = two_people();
        let foe = 2;
        let (p, q) = open_line(&g, 180.0);
        stand(&mut g, foe, q);
        let d = q - p;
        let yaw = (-d.x).atan2(-d.z);
        // layo na babagsak mismo sa kaniya kahit may libis
        let range = (45..385).map(|r| r as f32).min_by(|x, y| mortar_lands(&g.world, p, yaw, *x).0.distance(q).total_cmp(&mortar_lands(&g.world, p, yaw, *y).0.distance(q))).unwrap();
        let (at, secs) = mortar_lands(&g.world, p, yaw, range);
        println!("mortar: tutok {range} m, bagsak {:.1} m mula sa kalaban, {secs:.1} s", at.distance(q));
        let now = g.tick as f32;
        g.shoot(a, now, WeaponId::Mortar, mortar_mouth(p, yaw), mortar_dir(yaw, range), 0);
        for _ in 0..(secs * 60.0) as usize - 20 { g.step(); }
        assert_eq!(g.players[foe].as_ref().unwrap().hp, 100.0);
        for _ in 0..60 { g.step(); }
        let v = g.players[foe].as_ref().unwrap();
        assert!(!v.alive || v.hp < 70.0, "{}", v.hp);
    }
    #[test]
    fn supply_crate_drops_and_opens_once() {
        let (mut g, a, _) = two_people();
        g.cfg.tank = Some(false);
        g.zone = Zone { from: (Vec2::ZERO, 900.0), to: (Vec2::ZERO, 600.0), start: u32::MAX - 9, end: u32::MAX, stage: 1, dps: 0.0 };
        assert!(g.crates.len() > 18, "{}", g.crates.len());
        g.call_supply();
        assert!(g.out.iter().any(|m| matches!(m.2, ServerMsg::Plane { cargo: true, .. })));
        let n = g.crates.len();
        for _ in 0..60 * 16 { g.step(); }
        assert_eq!(g.crates.len(), n + 1);
        assert!(!g.crates[n].landed(g.tick as f32));
        for _ in 0..60 * 34 { g.step(); }
        let c = g.crates[n];
        assert!(c.landed(g.tick as f32));
        // hindi makakatayo sa loob ng crate
        stand(&mut g, a, c.pos + Vec3::new(0.2, 0.0, 0.1));
        hold(&mut g, a, 0, 5);
        let at = g.players[a].as_ref().unwrap().sim.pos;
        assert!(c.push(at, 1.8).is_none_or(|v| v.length() < 0.02), "{}", at - c.pos);
        g.loot.iter_mut().for_each(|l| *l = None);
        g.message(1, ClientMsg::Open(n as u8));
        g.message(1, ClientMsg::Open(n as u8));
        let got: Vec<Item> = g.loot.iter().flatten().map(|l| l.item).collect();
        assert!(got.iter().any(|i| matches!(i, Item::Gun(WeaponId::Rpg | WeaponId::Mortar))) && got.contains(&Item::Vest(3)), "{got:?}");
        assert!(got.iter().filter(|i| **i == Item::Helmet(3)).count() == 1);
    }
    #[test]
    fn tank_drops_drives_and_fires() {
        let (mut g, a, b) = two_people();
        g.cfg.tank = Some(true);
        g.zone = Zone { from: (Vec2::ZERO, 900.0), to: (Vec2::ZERO, 600.0), start: u32::MAX - 9, end: u32::MAX, stage: 1, dps: 0.0 };
        g.players[b].as_mut().unwrap().squad = 9;
        let (n, crates) = (g.cars.len(), g.crates.len());
        g.call_supply();
        for _ in 0..60 * 50 { g.step(); }
        assert!(g.crates[crates].tank && g.crates[crates].open, "hindi naging sasakyan");
        assert_eq!((g.cars.len(), g.cars[n].car.kind), (n + 1, Ride::Tank));
        let tank = g.cars[n].car;
        let door = tank.exit(0, &g.world).unwrap();
        stand(&mut g, a, door);
        g.message(1, ClientMsg::Board(n as u8));
        assert!(g.players[a].as_ref().unwrap().sim.car.is_some_and(|c| c.kind == Ride::Tank));
        // hindi tinatablan ng bala
        g.hurt_car(n, 0.0, None);
        let hp = g.cars[n].hp;
        stand(&mut g, b, tank.at(0.0, 0.1, 30.0));
        for _ in 0..10 { g.shoot(b, g.tick as f32, WeaponId::Ar4, tank.at(0.0, 1.2, 28.0), (tank.at(0.0, 1.0, 0.0) - tank.at(0.0, 1.2, 28.0)).normalize(), 0); }
        for _ in 0..30 { g.step(); }
        assert_eq!(g.cars[n].hp, hp);
        // liko ng turret papunta sa tingin, tapos putok
        g.players[a].as_mut().unwrap().sim.yaw = tank.yaw;
        hold(&mut g, a, 0, 180);
        let yaw = tank.yaw + 1.2;
        g.players[a].as_mut().unwrap().sim.yaw = yaw;
        // mabigat ang turret: halos hindi pa gumagalaw sa simula, at hindi lumalampas pagdating
        let turret = |g: &Game| g.players[a].as_ref().unwrap().sim.car.unwrap().turret;
        let from = turret(&g);
        hold(&mut g, a, 0, 12);
        assert!((turret(&g) - from).abs() < 0.06, "simula {from} {}", turret(&g));
        let (mut n_ticks, mut top) = (12, 0.0f32);
        while (turret(&g) - 1.2).abs() > 0.01 && n_ticks < 600 { hold(&mut g, a, 0, 1); n_ticks += 1; top = top.max(turret(&g)); }
        hold(&mut g, a, 0, 60);
        top = top.max(turret(&g));
        println!("turret: 1.2 rad sa {:.1} s, pinakamalayo {top:.3}", n_ticks as f32 / 60.0);
        assert!((80..170).contains(&n_ticks) && top < 1.215 && (turret(&g) - 1.2).abs() < 0.01, "turret {n_ticks} {top}");
        // ang bala ay puwedeng tumama agad sa malapit na bagay, kaya ang kanyon mismo ang tinitingnan
        hold(&mut g, a, btn::FIRE, 2);
        assert!(g.players[a].as_ref().unwrap().sim.car.unwrap().rev > 3.5, "hindi pumutok ang kanyon");
        // tatlong rocket ang kailangan; buo muna ang tanke, dahil baka nadaplisan ng sariling putok
        hold(&mut g, a, 0, 240);
        g.cars[n].hp = Ride::Tank.stats().hp;
        let mut hits = 0;
        while g.cars[n].hp > 0.0 && hits < 9 { let at = g.cars[n].car.at(0.0, 1.0, 3.0); g.explode(b, at, WeaponId::Rpg); hits += 1; }
        println!("tanke: {hits} tama ng RPG bago sumabog");
        assert!((3..=4).contains(&hits));
        assert!(!g.players[a].as_ref().unwrap().alive || g.players[a].as_ref().unwrap().sim.down);
    }
    /// Tumutok sa mga puntong malapit at malayo mula sa patag at sa gilid ng burol, habang nakahinto at habang lumiliko.
    #[test]
    fn tank_aim_holds_on_slopes_and_turns() {
        let (mut g, a, _) = two_people();
        g.zone = Zone { from: (Vec2::ZERO, 2000.0), to: (Vec2::ZERO, 2000.0), start: u32::MAX - 9, end: u32::MAX, stage: 1, dps: 0.0 };
        // pinakamalapit na patag at gilid ng burol na walang sagabal
        let find = |g: &Game, lo: f32, hi: f32| (0..160_000).map(|k| Vec3::new((k % 400) as f32 * 4.0 - 800.0, 0.0, (k / 400) as f32 * 4.0 - 800.0)).find(|p| {
            let h = g.world.height(p.x, p.z);
            let c = Car::park(Ride::Tank, p.x, p.z, 0.0, &g.world);
            h > 3.0 && (lo..hi).contains(&c.roll.abs()) && c.pitch.abs() < 0.05 && g.world.push_but(p.with_y(h), 9.0, h + 0.8, h + 4.0, &[]).0 == Vec2::ZERO
        }).expect("lugar");
        for (lo, hi) in [(0.0, 0.02), (0.14, 0.24)] {
            let at = find(&g, lo, hi);
            g.cars.clear();
            g.cars.push(Parked { car: Car::park(Ride::Tank, at.x, at.z, 0.0, &g.world), paint: 0, hp: Ride::Tank.stats().hp, seats: [None; SEATS], awake: 0, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag });
            let door = g.cars[0].car.exit(0, &g.world).expect("pinto");
            stand(&mut g, a, door);
            g.message(1, ClientMsg::Board(0));
            let car = |g: &Game| g.players[a].as_ref().unwrap().sim.car.expect("sakay");
            // gaano kalayo sa target dumaan ang bala
            let miss = |g: &Game, to: Vec3| {
                let (from, dir) = car(g).muzzle();
                let mut b = Bala::new(WeaponId::Kanyon, from, dir);
                (0..240).map(|_| { let (p, d, len) = b.step(); (p + d * (to - p).dot(d).clamp(0.0, len)).distance(to) }).fold(f32::MAX, f32::min)
            };
            for (turn, far) in [(0.0f32, 40.0f32), (1.4, 120.0), (-1.4, 120.0), (3.0, 300.0)] {
                let mid = car(&g).at(TORE.x, TORE.y, TORE.z);
                // sa loob ng abot ng kanyon: kasabay ng hilig ng katawan
                let to = mid + car(&g).rot() * (look_dir(turn, 0.0) * far + Vec3::Y * far * 0.03);
                for _ in 0..360 {
                    let c = car(&g);
                    let s = &mut g.players[a].as_mut().unwrap().sim;
                    (s.yaw, s.pitch) = c.asinta(to);
                    hold(&mut g, a, 0, 1);
                }
                let still = miss(&g, to);
                let was = car(&g).yaw;
                let mut worst = 0.0f32;
                for _ in 0..40 {
                    let c = car(&g);
                    let s = &mut g.players[a].as_mut().unwrap().sim;
                    (s.yaw, s.pitch) = c.asinta(to);
                    hold(&mut g, a, btn::LEFT, 1);
                    worst = worst.max(miss(&g, to));
                }
                println!("roll {:.2} ikot {turn:.1} layo {far:.0}: {still:.2} m; habang lumiliko ng {:.2} rad {worst:.2} m", car(&g).roll, car(&g).yaw - was);
                assert!(still < 0.25, "nakahinto {still}");
                assert!((car(&g).yaw - was).abs() > 0.15 && worst < 0.5 + far * 0.012, "lumiliko {worst}");
            }
            g.alight(a, true);
        }
    }
    /// Kanyon: patay ang malapit kahit may pinakamakapal na vest, sugatan ang mas malayo, at isang tama lang ang karaniwang sasakyan, tatlo ang tanke.
    #[test]
    fn a_tank_shell_kills_everyone_close_to_it() {
        let hit = |w: WeaponId, d: f32, vest: u8| {
            let (mut g, a, b) = two_people();
            let at = Vec3::new(70.0, 0.0, 150.0);
            // sa itaas ng lahat ng bubong, para walang harang
            let p = at.with_y(g.world.height(at.x, at.z) + 60.0);
            stand(&mut g, a, p + Vec3::X * 60.0);
            stand(&mut g, b, p);
            let v = g.players[b].as_mut().unwrap();
            (v.squad, v.shield, v.sim.vest) = (99, 0, (vest, VEST[vest as usize].1));
            g.explode(a, p + Vec3::Y * 1.0 + Vec3::X * d, w);
            let v = g.players[b].as_ref().unwrap();
            if v.alive { v.hp } else { 0.0 }
        };
        for vest in 0..4 {
            let l: Vec<String> = [0.5, 3.0, 4.8, 6.0, 8.0, 10.0].iter().map(|d| format!("{d} m: {:.0}", hit(WeaponId::Kanyon, *d, vest))).collect();
            println!("vest {vest}: natirang HP {}", l.join(", "));
            assert!(hit(WeaponId::Kanyon, 0.5, vest) <= 0.0 && hit(WeaponId::Kanyon, 4.7, vest) <= 0.0);
            assert!(hit(WeaponId::Kanyon, 9.5, vest) > 20.0 && hit(WeaponId::Kanyon, 11.5, vest) == 100.0);
        }
        let shots = |w: WeaponId, k: Ride| {
            let (mut g, a, _) = two_people();
            let c = Car::park(k, 0.0, -120.0, 0.0, &g.world);
            g.cars.push(Parked { car: c, paint: 0, hp: k.stats().hp, seats: [None; SEATS], awake: 0, by: None, burn: None, crash: 0, belt: 0 });
            let i = g.cars.len() - 1;
            (1..30).find(|_| { let at = g.cars[i].car.at(0.0, 1.0, k.stats().hull[0].1 + k.stats().radius); g.explode(a, at, w); g.cars[i].hp <= 0.0 }).unwrap_or(99)
        };
        for k in [Ride::Jeep, Ride::Pickup, Ride::Trak, Ride::Dozer, Ride::Tank] {
            let (c, r) = (shots(WeaponId::Kanyon, k), shots(WeaponId::Rpg, k));
            println!("{}: kanyon {c}, rpg {r}", k.stats().name);
            assert!(c <= r && c == match k { Ride::Tank => 3, Ride::Dozer => 2, _ => 1 });
        }
    }
    /// Ang poste ay natutumba sa jeep at tanke, pero kaya nitong pigilan ang tricycle at motor; ang granada ay hindi sapat.
    #[test]
    fn poles_fall_to_heavy_vehicles_only() {
        let n = shared::World::isla().marupok.iter().filter(|m| m.tibay == Tibay::Poste).count();
        println!("poste: {n}");
        assert!(n > 150);
        for k in [Ride::Tank, Ride::Hukay, Ride::Dozer] { assert_eq!(Tibay::Poste.banggain(k).unwrap().0, 0.0); }
        for k in [Ride::Jeep, Ride::Pickup, Ride::Trak] { assert!(Tibay::Poste.banggain(k).unwrap().0 > 4.0); }
        for k in [Ride::Trike, Ride::Ebike, Ride::Motor, Ride::Scoot] { assert!(Tibay::Poste.banggain(k).is_none()); }
        let (mut g, a, _) = two_people();
        let id = (0..g.world.marupok.len() as u16).find(|i| g.world.marupok[*i as usize].tibay == Tibay::Poste).unwrap();
        let m = g.world.marupok[id as usize];
        let at = Vec3::new(m.max.x + 0.4, m.min.y + 0.6, (m.min.z + m.max.z) * 0.5);
        g.explode(a, at, WeaponId::Frag);
        assert!(!g.world.is_gone(id));
        g.explode(a, at, WeaponId::Rpg);
        assert!(g.world.is_gone(id) && !g.world.fork().is_gone(id));
    }
    #[test]
    fn tank_seats_a_gunner_and_two_passengers() {
        let (mut g, a, b) = two_people();
        let at = Vec3::new(82.0, 0.0, 232.0);
        g.add_car(Car::park(Ride::Tank, at.x, at.z, 0.0, &g.world), 0);
        let k = g.cars.len() - 1;
        assert_eq!(Ride::Tank.stats().seats.len(), 4);
        for i in [a, b] {
            let door = g.cars[k].car.exit(i as u8 % 2, &g.world).unwrap();
            stand(&mut g, i, door);
            g.board(i, k);
        }
        let seat = |g: &Game, i: usize| g.players[i].as_ref().unwrap().sim.seat.unwrap().seat;
        assert_eq!((seat(&g, a), seat(&g, b)), (0, GUNNER));
        assert_eq!(g.players[b].as_ref().unwrap().sim.weapon(), WeaponId::Kal50);
        // sumasabay sa ikot ng turret ang kinatatayuan ng gunner
        let spot = |g: &Game| g.cars[k].car.rot().inverse() * (g.players[b].as_ref().unwrap().sim.pos - g.cars[k].car.pos);
        let before = spot(&g);
        g.players[a].as_mut().unwrap().sim.yaw = 3.0;
        hold(&mut g, a, 0, 480);
        let after = spot(&g);
        println!("gunner {before:.2} -> {after:.2}");
        assert!(before.x > 0.3 && after.x < -0.2 && (before.y - after.y).abs() < 0.02);
        // putok: humahagip sa jeep, at napapalitan ang sinturon
        let shells = g.shells.len();
        hold(&mut g, b, btn::FIRE, 40);
        assert!(g.shells.len() > shells || g.players[b].as_ref().unwrap().sim.shots > 3);
        let belt = g.players[b].as_ref().unwrap().sim.mount.unwrap();
        assert!((90..100).contains(&belt), "sinturon {belt}");
        // lumipat sa likod: hindi na sa kaniya ang machine gun, at tanda ng tanke ang bala
        g.shift(b, 2);
        assert_ne!(g.players[b].as_ref().unwrap().sim.weapon(), WeaponId::Kal50);
        g.shift(b, GUNNER);
        assert_eq!(g.players[b].as_ref().unwrap().sim.mount, Some(belt));
        hold(&mut g, b, btn::RELOAD, 40);
        hold(&mut g, b, 0, 60 * 6);
        assert_eq!(g.players[b].as_ref().unwrap().sim.mount, Some(100));
        g.board(b, 255);
        assert!(g.players[b].as_ref().unwrap().sim.mount.is_none());
    }
    #[test]
    fn drone_flies_explodes_and_falls_when_the_pilot_dies() {
        let (mut g, a, b) = two_people();
        g.zone = Zone { from: (Vec2::ZERO, 2000.0), to: (Vec2::ZERO, 2000.0), start: u32::MAX - 9, end: u32::MAX, stage: 1, dps: 0.0 };
        g.players[b].as_mut().unwrap().squad = 9;
        let h = |g: &Game, x: f32, z: f32| Vec3::new(x, g.world.height(x, z), z);
        let (pa, pb) = (h(&g, 82.0, 232.0), h(&g, 82.0, 185.0));
        g.cars.clear();
        stand(&mut g, a, pa);
        stand(&mut g, b, pb);
        g.message(1, ClientMsg::Fly(true));
        assert!(g.players[a].as_ref().unwrap().sim.drone.is_none(), "wala pang dalang drone");
        g.players[a].as_mut().unwrap().sim.take(Item::Drone, 2);
        g.players[a].as_mut().unwrap().sim.yaw = 0.0;
        g.message(1, ClientMsg::Fly(true));
        let me = |g: &Game| g.players[a].as_ref().unwrap().sim;
        assert!(me(&g).drone.is_some() && me(&g).drones == 1);
        let fly = |g: &mut Game, b: u16, pitch: f32, n: usize| { g.players[a].as_mut().unwrap().sim.pitch = pitch; for _ in 0..n { let seq = g.players[a].as_ref().unwrap().last_seq + 1; g.players[a].as_mut().unwrap().queue.push_back(Input { seq, buttons: b, slot: 255, yaw: 0.0, pitch, view_tick: g.tick as f32 }); g.step(); } };
        fly(&mut g, 0, 0.0, 100);
        fly(&mut g, btn::JUMP, 0.0, 60);
        let d = me(&g).drone.unwrap();
        println!("drone {:.1} view {:.1} piloto {:.1} {pa:.1}", d.pos, g.players[a].as_ref().unwrap().view, me(&g).pos);
        assert!(d.pos.y > pa.y + 3.0 && me(&g).pos.distance(pa) < 0.5 && g.players[a].as_ref().unwrap().view.distance(d.pos) < 1.0);
        // sisid sa kalaban: sumasabog sa tama
        for _ in 0..60 {
            let Some(d) = me(&g).drone else { break };
            let to = pb + Vec3::Y * 1.0 - d.pos;
            fly(&mut g, btn::FWD, (to.y / to.with_y(0.0).length().max(1.0)).atan(), 5);
        }
        let q = g.players[b].as_ref().unwrap();
        println!("drone: natira {:.0} hp sa kalaban", q.hp);
        assert!(me(&g).drone.is_none() && (q.hp < 60.0 || !q.alive));
        // ikalawa: napatay ang piloto habang mabilis ang lipad
        let (mut g, a, b) = two_people();
        g.cars.clear();
        g.players[b].as_mut().unwrap().squad = 9;
        stand(&mut g, a, pa);
        stand(&mut g, b, pb);
        g.players[a].as_mut().unwrap().sim.take(Item::Drone, 1);
        g.players[a].as_mut().unwrap().sim.yaw = 0.0;
        g.message(1, ClientMsg::Fly(true));
        fly(&mut g, 0, 0.0, 100);
        assert!(me(&g).drone.is_some(), "hindi nailabas: {:?}", (me(&g).grounded, me(&g).drones, me(&g).mode, g.phase));
        fly(&mut g, btn::JUMP, 0.0, 90);
        assert!(me(&g).drone.is_some(), "nawala sa pag-angat {:?} {:?}", g.hulog, g.out.iter().filter(|m| matches!(m.2, ServerMsg::Boom { .. })).map(|m| &m.2).collect::<Vec<_>>());
        fly(&mut g, btn::FWD, 0.1, 50);
        let d = me(&g).drone.unwrap();
        g.damage(Some(b), a, 500.0, Cause::Gun(WeaponId::Ar4), Part::Head, None);
        assert!(me(&g).drone.is_none() && g.hulog.len() == 1);
        for _ in 0..20 { g.step(); }
        let now = g.hulog[0].2;
        println!("bilis {:.0} m/s; {:.1} m ang nilakbay sa 1/3 segundo matapos mamatay ang piloto", d.vel.length(), now.pos.distance(d.pos));
        assert!((now.pos - d.pos).dot(d.vel.normalize()) > d.vel.length() * 0.28 && now.vel.y < d.vel.y);
        g.out.clear();
        for _ in 0..600 { g.step(); }
        assert!(g.hulog.is_empty());
        // ikatlo: nabaril ang drone
        let (mut g, a, b) = two_people();
        g.cars.clear();
        g.players[b].as_mut().unwrap().squad = 9;
        stand(&mut g, a, pa);
        stand(&mut g, b, pb);
        g.players[a].as_mut().unwrap().sim.take(Item::Drone, 1);
        g.message(1, ClientMsg::Fly(true));
        fly(&mut g, 0, 0.0, 100);
        fly(&mut g, btn::JUMP, 0.0, 60);
        let d = me(&g).drone.unwrap();
        let eye = pb + Vec3::Y * 1.6;
        assert!(matches!(g.shoot_drone(9, eye, (d.pos - eye).normalize(), 200.0, 0.0), Some((_, Ok(k))) if k == a));
        assert!(g.shoot_drone(g.players[a].as_ref().unwrap().squad, eye, (d.pos - eye).normalize(), 200.0, 0.0).is_none(), "hindi tinatamaan ng kakampi");
    }
    #[test]
    fn trees_snap_and_huts_burn() {
        let (mut g, a, b) = two_people();
        g.players[b].as_mut().unwrap().squad = 9;
        g.zone = Zone { from: (Vec2::ZERO, 2000.0), to: (Vec2::ZERO, 2000.0), start: u32::MAX - 9, end: u32::MAX, stage: 1, dps: 0.0 };
        let mut n = std::collections::BTreeMap::<String, u32>::new();
        for m in &g.world.marupok { *n.entry(format!("{:?}", m.tibay)).or_default() += 1; }
        println!("nasisira: {n:?}");
        // jeep at tanke sa bawat uri: nababali, at tuloy ang takbo
        for (kind, tibay, keep) in [(Ride::Jeep, Tibay::Niyog, 0.55), (Ride::Jeep, Tibay::Malaki, 0.35), (Ride::Jeep, Tibay::Kubo, 0.4), (Ride::Tank, Tibay::Malaki, 0.6), (Ride::Tank, Tibay::Kubo, 0.6), (Ride::Jeep, Tibay::Poste, 0.45), (Ride::Tank, Tibay::Poste, 0.8)] {
            let (id, at, yaw) = (0..g.world.marupok.len()).filter(|i| g.world.marupok[*i].tibay == tibay && !g.world.is_gone(*i as u16)).find_map(|i| approach(&g, &g.world.marupok[i], 16.0).map(|x| (i as u16, x.0, x.1))).expect("lugar");
            let k = g.cars.iter().position(|c| c.car.kind == kind).unwrap_or_else(|| { g.cars.push(Parked { car: Car::park(kind, at.x, at.z, yaw, &g.world), paint: 0, hp: kind.stats().hp, seats: [None; SEATS], awake: 0, by: None, burn: None, crash: 0, belt: WeaponId::Kal50.stats().mag }); g.cars.len() - 1 });
            g.cars[k].car = Car::park(kind, at.x, at.z, yaw, &g.world);
            let door = g.cars[k].car.exit(0, &g.world).expect("pinto");
            stand(&mut g, a, door);
            g.message(1, ClientMsg::Board(k as u8));
            let mut car = g.players[a].as_ref().unwrap().sim.car.expect("sakay");
            car.speed = 9.0;
            g.players[a].as_mut().unwrap().sim.car = Some(car);
            let (mut before, mut ticks) = (0.0, 0);
            while !g.world.is_gone(id) && ticks < 240 { before = g.players[a].as_ref().unwrap().sim.car.unwrap().speed; hold(&mut g, a, btn::FWD, 1); ticks += 1; }
            let c = g.players[a].as_ref().unwrap().sim.car;
            assert!(g.world.is_gone(id), "{kind:?} hindi nakabali ng {tibay:?}: {:?} mula {at:?} papunta {:?}", c.map(|c| (c.pos, c.speed, c.lusot, g.cars.iter().map(|o| o.car.pos.distance(c.pos) as i32).min(), g.world.marupok[c.lusot[0] as usize % g.world.marupok.len()])), g.world.marupok[id as usize]);
            let after = g.players[a].as_ref().unwrap().sim.car.unwrap().speed;
            hold(&mut g, a, btn::FWD, 40);
            let c = g.players[a].as_ref().unwrap().sim.car.unwrap();
            println!("{kind:?} sa {tibay:?}: {before:.1} -> {after:.1} m/s, pagkatapos {:.1}", c.speed);
            assert!(after > before * keep && c.speed > 2.0);
            assert!(g.out.iter().any(|m| matches!(m.2, ServerMsg::Sira { id: x, .. } if x == id)));
            assert!(!g.world.overlaps(g.world.marupok[id as usize].min + 0.2, g.world.marupok[id as usize].max - 0.2) || tibay != Tibay::Kubo);
            g.alight(a, true);
            g.out.clear();
        }
        // molotov sa kubo: nagliliyab, nasusunog ang nasa loob, saka gumuguho; hindi nadadamay ang ibang room
        let id = (0..g.world.marupok.len() as u16).find(|i| g.world.marupok[*i as usize].tibay == Tibay::Kubo && !g.world.is_gone(*i)).unwrap();
        let m = g.world.marupok[id as usize];
        let mid = ((m.min + m.max) * 0.5).with_y(m.max.y);
        let y = g.world.floor(mid, 0.1, m.min.y + 1.6);
        stand(&mut g, b, mid.with_y(y));
        g.players[b].as_mut().unwrap().hp = 100.0;
        g.sindihan(id, a as u8);
        for _ in 0..60 * 8 { g.step(); }
        let hp = g.players[b].as_ref().unwrap().hp;
        println!("8 segundo sa nagliliyab na kubo: {hp:.0} hp");
        assert!(hp < 90.0);
        for _ in 0..60 * 10 { g.step(); }
        assert!(g.world.is_gone(id) && g.liyab.is_empty());
        assert!(!g.world.fork().is_gone(id));
        // rocket: sira agad ang malapit na puno; ang granada ay hindi kaya ang malaking puno
        let tree = (0..g.world.marupok.len() as u16).find(|i| g.world.marupok[*i as usize].tibay == Tibay::Malaki && !g.world.is_gone(*i)).unwrap();
        let t = g.world.marupok[tree as usize];
        let at = Vec3::new(t.max.x + 0.6, t.min.y + 1.0, (t.min.z + t.max.z) * 0.5);
        g.explode(a, at, WeaponId::Frag);
        assert!(!g.world.is_gone(tree));
        g.explode(a, at, WeaponId::Rpg);
        assert!(g.world.is_gone(tree));
        let yaw = g.sira.last().unwrap().1;
        assert!(look_dir(yaw, 0.0).x < -0.9, "palayo sa sabog dapat ang bagsak");
    }
    #[test]
    fn backhoe_digs_and_bulldozer_crushes() {
        let (mut g, a, b) = two_people();
        g.players[b].as_mut().unwrap().squad = 9;
        let find = |g: &Game, k: Ride| g.cars.iter().position(|c| c.car.kind == k).expect("laging nasa mapa");
        // laging nasa tabi ng karatula ng proyekto lang
        let site = g.world.objects.iter().find(|o| o.prefab == "gawaan").unwrap().pos;
        for k in [Ride::Hukay, Ride::Dozer] {
            let all: Vec<_> = g.cars.iter().filter(|c| c.car.kind == k).collect();
            assert!(all.len() == 1 && all[0].car.pos.distance(site) < 22.0);
        }
        // backhoe: umiikot sa tingin, at tinatamaan ng pala ang nasa harap
        let n = find(&g, Ride::Hukay);
        let c = g.cars[n].car;
        let door = c.exit(0, &g.world).expect("may mababaan");
        stand(&mut g, a, door);
        g.message(1, ClientMsg::Board(n as u8));
        assert!(g.players[a].as_ref().unwrap().sim.car.is_some_and(|c| c.kind == Ride::Hukay));
        g.players[a].as_mut().unwrap().sim.yaw = c.yaw + 0.8;
        hold(&mut g, a, 0, 120);
        let c = g.players[a].as_ref().unwrap().sim.car.unwrap();
        assert!((c.turret - 0.8).abs() < 0.06, "ikot {}", c.turret);
        let mut low = c;
        low.gun = -1.0;
        let at = low.scoop();
        println!("pala sa {:.1} m, taas {:.2} m sa lupa", at.with_y(0.0).distance(c.pos.with_y(0.0)), at.y - c.pos.y);
        let foot = at.with_y(g.world.height(at.x, at.z).max(c.pos.y));
        stand(&mut g, b, foot);
        hold(&mut g, a, btn::FIRE, 40);
        let v = g.players[b].as_ref().unwrap();
        assert!(!v.alive || v.sim.down || v.hp < 60.0, "hp {}", v.hp);
        g.message(1, ClientMsg::Board(255));
        // bulldozer: click = angat ng talim; itinutulak at dinudurog ang sasakyan sa harap
        let n = find(&g, Ride::Dozer);
        let door = g.cars[n].car.exit(0, &g.world).expect("may mababaan");
        stand(&mut g, a, door);
        for _ in 0..70 { g.step(); }
        g.message(1, ClientMsg::Board(n as u8));
        assert!(g.players[a].as_ref().unwrap().sim.car.is_some_and(|c| c.kind == Ride::Dozer));
        hold(&mut g, a, btn::FIRE, 70);
        assert!(g.players[a].as_ref().unwrap().sim.car.unwrap().gun > 0.95);
        hold(&mut g, a, 0, 2);
        hold(&mut g, a, btn::FIRE, 70);
        let c = g.players[a].as_ref().unwrap().sim.car.unwrap();
        assert!(c.gun < 0.05);
        let p = c.at(0.0, 0.3, 6.5);
        let jeep = Car::park(Ride::Jeep, p.x, p.z, c.yaw + 1.57, &g.world);
        g.add_car(jeep, 0);
        let k = g.cars.len() - 1;
        let (was, hp) = (g.cars[k].car.pos, g.cars[k].hp);
        hold(&mut g, a, btn::FWD, 150);
        println!("jeep: itinulak {:.1} m, buhay {} -> {}", g.cars[k].car.pos.distance(was), hp, g.cars[k].hp);
        assert!(g.cars[k].car.pos.distance(was) > 1.0 && g.cars[k].hp < hp);
    }
    #[test]
    fn balisong_replaces_the_bolo_only_when_asked() {
        let (mut g, a, _) = two_people();
        let p = &mut g.players[a].as_mut().unwrap().sim;
        assert!(!p.wants(Item::Gun(WeaponId::Balisong), 0));
        let left = p.take(Item::Gun(WeaponId::Balisong), 0);
        assert_eq!((p.slots[3], left), (Some(WeaponId::Balisong), vec![(Item::Gun(WeaponId::Bolo), 0)]));
    }
    #[test]
    fn jeep_runs_over_enemies() {
        let (mut g, a, b) = two_people();
        g.message(1, ClientMsg::Board(0));
        hold(&mut g, a, btn::FWD, 30);
        let c = &mut g.players[a].as_mut().unwrap().sim.car.as_mut().unwrap();
        c.speed = 14.0;
        let at = c.at(0.0, 0.1, 4.5);
        let p = g.players[b].as_mut().unwrap();
        p.squad = 9;
        p.sim = PlayerSim::spawn(at, Vec3::ZERO, Mode::Walk);
        hold(&mut g, a, btn::FWD, 40);
        let p = g.players[b].as_ref().unwrap();
        assert!(p.hp < 60.0 || !p.alive, "hp {}", p.hp);
    }
    #[test]
    fn auto_loot_takes_ammo_but_never_swaps() {
        let (mut g, a, _) = two_people();
        let at = g.players[a].as_ref().unwrap().sim.pos;
        g.loot.iter_mut().for_each(|l| *l = None);
        let p = g.players[a].as_mut().unwrap();
        p.auto = true;
        (p.sim.slots[0], p.sim.slots[1], p.sim.slot) = (Some(WeaponId::Rk7), Some(WeaponId::Vk12), 0);
        let rk = WeaponId::Rk7.stats().ammo.unwrap();
        let ar = WeaponId::Ar4.stats().ammo.unwrap();
        g.lay(at + Vec3::X * 0.6, Item::Ammo(rk), 30);
        g.lay(at + Vec3::X * 0.8, Item::Ammo(ar), 30);
        g.lay(at + Vec3::Z * 0.6, Item::Gun(WeaponId::Ar4), 30);
        g.lay(at - Vec3::X * 0.6, Item::Bandage, 5);
        hold(&mut g, a, 0, 60);
        let left: Vec<Item> = g.loot.iter().flatten().map(|l| l.item).collect();
        let p = g.players[a].as_ref().unwrap();
        assert_eq!((p.sim.slots[0], p.sim.slots[1], p.sim.slot), (Some(WeaponId::Rk7), Some(WeaponId::Vk12), 0));
        assert!(p.sim.heals[0] == 5, "{left:?}");
        assert!(left.contains(&Item::Gun(WeaponId::Ar4)) && (rk == ar || left.contains(&Item::Ammo(ar)) && !left.contains(&Item::Ammo(rk))), "{left:?}");
        // ang binitawan ay hindi agad pinupulot ulit
        g.message(1, ClientMsg::Drop(0));
        hold(&mut g, a, 0, 60);
        assert!(g.players[a].as_ref().unwrap().sim.slots[0] != Some(WeaponId::Rk7));
    }
    #[test]
    fn voice_only_reaches_the_living_nearby() {
        let (mut g, ..) = two_people();
        g.message(1, ClientMsg::Voice { seq: 1, data: vec![1; 60] });
        assert!(g.out.iter().any(|m| matches!((&m.0, &m.2), (To::Near(_, r, 0), ServerMsg::Voice { id: 0, .. }) if *r == VOICE_R)));
        g.out.clear();
        for n in 0..200 {
            g.message(1, ClientMsg::Voice { seq: n, data: vec![1; if n % 2 == 0 { 60 } else { 900 }] });
        }
        assert!(g.out.len() <= 30, "{}", g.out.len());
        g.out.clear();
        g.players[0].as_mut().unwrap().alive = false;
        g.tick += 120;
        g.message(1, ClientMsg::Voice { seq: 999, data: vec![1; 60] });
        assert!(g.out.is_empty());
    }
    /// Gaano karaming gamit sa ibabang palapag ang maaabot ng bots, bawat uri ng gusali.
    #[test]
    fn loot_is_reachable() {
        let w = World::isla();
        let mut nav = Nav::new(&w);
        let mut stat = std::collections::BTreeMap::<String, (u32, u32, u32)>::new();
        let mut bad = std::collections::BTreeMap::<String, Vec3>::new();
        for l in &w.loot {
            let o = w.objects.iter().min_by(|a, b| a.pos.distance(*l).total_cmp(&b.pos.distance(*l))).unwrap();
            let s = stat.entry(o.prefab.clone()).or_default();
            if l.y > w.height(l.x, l.z) + 1.6 {
                s.2 += 1;
                continue;
            }
            s.1 += 1;
            let mut open = None;
            for k in 0..400 {
                let q = Vec2::new(l.x, l.z) + Vec2::from_angle(k as f32 * 2.4) * (6.0 + k as f32 * 0.05);
                let p = Vec3::new(q.x, w.height(q.x, q.y), q.y);
                if p.y > 0.3 && !w.overlaps(p + Vec3::new(-1.6, 0.6, -1.6), p + Vec3::new(1.6, 14.0, 1.6)) {
                    open = Some(p);
                    break;
                }
            }
            let ok = open.is_some_and(|p| nav.local(&w, p, *l).first().is_some_and(|e| e.distance(*l) < 1.7 || e.distance(*l - Vec3::Y * 0.6) < 2.4 && w.line_of_sight(*e + Vec3::Y * 1.6, *l + Vec3::Y * 0.1)));
            s.0 += ok as u32;
            if !ok {
                bad.insert(o.prefab.clone(), *l);
            }
        }
        let (ok, all) = stat.values().fold((0, 0), |a, s| (a.0 + s.0, a.1 + s.1));
        println!("{stat:?}\n{bad:?}\nabot {ok}/{all}");
        assert!(ok * 100 > all * 85);
    }
    #[test]
    #[ignore]
    fn speed() {
        let mut g = Game::new(Config { fill: 40, lobby: 1.0, ..Default::default() });
        g.fill_bots();
        for _ in 0..60 * 60 { g.step(); g.out.clear(); }
        let t = std::time::Instant::now();
        g.nav.spent = [0.0; 4];
        for _ in 0..60 * 60 { g.step(); g.out.clear(); }
        println!("60 s laro = {:.2} s; route {:.2} s x{} local {:.2} s x{}", t.elapsed().as_secs_f32(), g.nav.spent[0], g.nav.spent[1], g.nav.spent[2], g.nav.spent[3]);
    }
    #[test]
    #[ignore]
    fn kubo() {
        let w = World::isla();
        let mut nav = Nav::new(&w);
        let o = w.objects.iter().find(|o| o.prefab == "kubo").unwrap();
        println!("{o:?} {}", w.height(o.pos.x, o.pos.z));
        for z in -9..10 {
            println!("{}", (-9..10).map(|x| {
                let c = nav.cell(&w, (o.pos.x * 2.0) as i32 + x, (o.pos.z * 2.0) as i32 + z);
                if c.0 == i16::MAX { "  ## ".to_string() } else { format!("{:4.2}{}", c.0 as f32 / 50.0 - o.pos.y, c.1) }
            }).collect::<Vec<_>>().join(" "));
        }
    }
    #[test]
    #[ignore]
    fn trace() {
        let mut g = Game::new(Config { fill: 40, lobby: 1.0, ..Default::default() });
        g.fill_bots();
        let mut far = vec![(Vec3::ZERO, 0.0f32); MAX_PLAYERS];
        for t in 0..60 * 150 {
            g.step();
            g.out.clear();
            for (i, p) in g.players.iter().enumerate() {
                let Some(p) = p else { continue };
                if p.sim.mode == Mode::Walk && far[i].0 != Vec3::ZERO { far[i].1 += p.sim.pos.distance(far[i].0) }
                far[i].0 = p.sim.pos;
            }
            if t % (60 * 30) == 60 * 29 {
                println!("--- {} s", t / 60);
                for (i, p) in g.players.iter().enumerate().take(14) {
                    let Some(p) = p.as_ref().filter(|p| p.alive) else { continue };
                    let b = p.bot.as_ref().unwrap();
                    let n = g.loot.iter().flatten().filter(|l| unpack_pos(l.pos).distance(p.sim.pos) < 30.0).count();
                    let up = p.sim.pos.y - g.world.height(p.sim.pos.x, p.sim.pos.z);
                    println!("{i} {:?} up {up:.1} guns {:?} lakad {:.0} m malapit {n} skip {} {}", p.sim.mode, p.sim.slots[0], far[i].1, b.skip.len(), b.debug());
                }
            }
        }
    }
    #[test]
    fn snapshot_fits() {
        let mut g = Game::new(Config { fill: 60, lobby: 1.0, ..Default::default() });
        g.fill_bots();
        g.join(1, None);
        for _ in 0..120 {
            g.step();
        }
        let n = encode(&ServerMsg::Snapshot(g.snapshots().remove(0).1)).len();
        println!("snapshot {n} bytes");
        assert!(n < 2000);
    }
}
