//! Authoritative game server. Ginagamit din ng client bilang "Practice" server sa loob ng sariling proseso.
mod bot;
mod master;

use bot::{Bot, Nav, Seen};
use rand::Rng;
use renet::{ChannelConfig, ConnectionConfig, RenetServer, SendType, ServerEvent};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use shared::net::*;
use shared::*;
use std::collections::VecDeque;
use std::net::{SocketAddr, UdpSocket};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct Config {
    pub name: String,
    pub bind: SocketAddr,
    /// host:port na ipapakita sa server list
    pub public: String,
    /// Kabuuang players na pupunan ng bots.
    pub fill: usize,
    pub goal: u16,
    pub minutes: u16,
    pub skill: f32,
    /// Kapag may master, kailangan ng join token para makapasok.
    pub master: Option<String>,
    pub official_key: Option<String>,
}
impl Default for Config {
    fn default() -> Self {
        Config {
            name: "Kampilan Server".into(),
            bind: ([0, 0, 0, 0], DEFAULT_PORT).into(),
            public: format!("127.0.0.1:{DEFAULT_PORT}"),
            fill: 10,
            goal: 50,
            minutes: 8,
            skill: 0.5,
            master: None,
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

struct Player {
    name: String,
    team: Team,
    client: Option<u64>,
    account: Option<i64>,
    bot: Option<Bot>,
    sim: PlayerSim,
    hp: f32,
    alive: bool,
    respawn: f32,
    shield: f32,
    loadout: WeaponId,
    queue: VecDeque<Input>,
    last_seq: u32,
    starve: u32,
    kills: u16,
    deaths: u16,
    history: [Option<Pose>; HISTORY],
    last_chat: f32,
}

struct Game {
    cfg: Config,
    world: World,
    nav: Nav,
    players: [Option<Player>; MAX_PLAYERS],
    frags: Vec<(u16, u8, Frag)>,
    next_frag: u16,
    tick: u32,
    score: [u16; 2],
    left: f32,
    phase: Phase,
    out: Vec<(To, bool, ServerMsg)>,
    results: Vec<api::MatchResult>,
}

enum To {
    All,
    One(u8),
    Except(u8),
}

const BOT_NAMES: [&str; 20] = [
    "Kidlat", "Agila", "Bagwis", "Lakan", "Sibat", "Habagat", "Amihan", "Balaraw", "Tamaraw", "Alon", "Bituin", "Dagitab", "Kulog", "Liwayway",
    "Magiting", "Panday", "Silakbo", "Tala", "Unos", "Bantay",
];

/// Tumakbo hanggang maging true ang `stop`. Ipinapasa sa `ready` ang totoong address.
pub fn run(cfg: Config, stop: Arc<AtomicBool>, ready: impl FnOnce(SocketAddr)) -> std::io::Result<()> {
    let socket = UdpSocket::bind(cfg.bind)?;
    let addr = socket.local_addr()?;
    let key = renet_netcode::generate_random_bytes();
    let public_addr = std::net::ToSocketAddrs::to_socket_addrs(&cfg.public).ok().and_then(|mut a| a.next()).unwrap_or(addr);
    let mut transport = NetcodeServerTransport::new(
        ServerConfig {
            current_time: unix_now(),
            max_clients: MAX_PLAYERS,
            protocol_id: PROTOCOL_ID,
            public_addresses: vec![if cfg.master.is_some() { public_addr } else { addr }],
            authentication: if cfg.master.is_some() {
                ServerAuthentication::Secure { private_key: key }
            } else {
                ServerAuthentication::Unsecure
            },
        },
        socket,
    )?;
    let link = cfg.master.clone().map(|url| master::spawn(url, cfg.official_key.clone()));
    let mut server = RenetServer::new(connection_config());
    let mut game = Game::new(cfg);
    game.fill_bots();
    ready(addr);

    let step = Duration::from_secs_f64(1.0 / TICK_HZ as f64);
    let mut next = Instant::now();
    let mut last = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now < next {
            std::thread::sleep(next - now);
            continue;
        }
        // kapag sobrang nahuli (hal. na-suspend ang PC), huwag habulin lahat
        if now - next > Duration::from_millis(250) {
            next = now;
        }
        next += step;
        let dt = now - last;
        last = now;

        server.update(dt);
        if let Err(e) = transport.update(dt, &mut server) {
            log::warn!("transport: {e}");
        }
        while let Some(ev) = server.get_event() {
            match ev {
                ServerEvent::ClientConnected { client_id } => {
                    let data = transport.user_data(client_id);
                    if !game.join(client_id, data) {
                        server.disconnect(client_id);
                    }
                }
                ServerEvent::ClientDisconnected { client_id, reason } => {
                    log::info!("client {client_id} umalis: {reason}");
                    game.leave(client_id);
                }
            }
        }
        for cid in server.clients_id() {
            for ch in [CH_UNRELIABLE, CH_RELIABLE] {
                while let Some(m) = server.receive_message(cid, ch) {
                    if let Some(m) = decode::<ClientMsg>(&m) {
                        game.message(cid, m);
                    }
                }
            }
        }
        game.step();
        if game.tick % 60 == 0 {
            let pings: Vec<(u64, u16)> = server.clients_id().iter().map(|c| (*c, (server.rtt(*c) * 1000.0) as u16)).collect();
            game.roster(&pings);
        }
        let send = |server: &mut RenetServer, to: &To, ch: u8, msg: &ServerMsg| {
            let bytes = encode(msg);
            for (i, p) in game.players.iter().enumerate() {
                let Some(cid) = p.as_ref().and_then(|p| p.client) else { continue };
                let ok = match to {
                    To::All => true,
                    To::One(id) => *id as usize == i,
                    To::Except(id) => *id as usize != i,
                };
                if ok && server.is_connected(cid) {
                    server.send_message(cid, ch, bytes.clone());
                }
            }
        };
        for (to, reliable, m) in &std::mem::take(&mut game.out) {
            send(&mut server, to, if *reliable { CH_RELIABLE } else { CH_UNRELIABLE }, m);
        }
        if game.tick % 2 == 0 {
            for (id, s) in game.snapshots() {
                send(&mut server, &To::One(id), CH_UNRELIABLE, &ServerMsg::Snapshot(s));
            }
        }
        transport.send_packets(&mut server);

        if let Some(link) = &link {
            for r in game.results.drain(..) {
                link.send(master::Job::Result(r)).ok();
            }
            if game.tick % 300 == 1 {
                link.send(master::Job::Heartbeat(game.heartbeat(&key))).ok();
            }
        }
    }
    transport.disconnect_all(&mut server);
    Ok(())
}

impl Game {
    fn new(cfg: Config) -> Game {
        let world = World::bodega();
        let nav = Nav::new(&world);
        Game {
            left: cfg.minutes as f32 * 60.0,
            cfg, world, nav, players: Default::default(), frags: vec![], next_frag: 0, tick: 0, score: [0; 2], phase: Phase::Playing,
            out: vec![], results: vec![],
        }
    }

    fn heartbeat(&self, key: &[u8]) -> api::Heartbeat {
        let n = |f: fn(&Player) -> bool| self.players.iter().flatten().filter(|p| f(p)).count() as i32;
        api::Heartbeat {
            name: self.cfg.name.clone(),
            address: self.cfg.public.clone(),
            players: n(|p| p.client.is_some()),
            bots: n(|p| p.bot.is_some()),
            max_players: MAX_PLAYERS as i32,
            key: api::to_hex(key),
        }
    }

    fn count(&self, t: Team, humans: bool) -> usize {
        self.players.iter().flatten().filter(|p| p.team == t && (!humans || p.client.is_some())).count()
    }

    fn add(&mut self, name: String, team: Team, client: Option<u64>, account: Option<i64>, bot: Option<Bot>) -> Option<u8> {
        let id = self.players.iter().position(|p| p.is_none())?;
        let loadout = if bot.is_some() {
            *[WeaponId::Ar4, WeaponId::Ar4, WeaponId::Rk7, WeaponId::Rk7, WeaponId::Sm9, WeaponId::Sm9, WeaponId::Lr7].get(rand::rng().random_range(0..7)).unwrap()
        } else {
            WeaponId::Ar4
        };
        self.players[id] = Some(Player {
            name, team, client, account, bot, sim: PlayerSim::spawn(Vec3::ZERO, team, loadout), hp: 0.0, alive: false, respawn: 0.3, shield: 0.0,
            loadout, queue: VecDeque::new(), last_seq: 0, starve: 0, kills: 0, deaths: 0, history: [None; HISTORY], last_chat: -9.0,
        });
        Some(id as u8)
    }

    fn remove(&mut self, id: usize) {
        self.players[id] = None;
        self.out.push((To::All, true, ServerMsg::Left(id as u8)));
    }

    /// Panatilihing `fill` ang kabuuan at patas ang dalawang team.
    fn fill_bots(&mut self) {
        let per = (self.cfg.fill / 2).min(MAX_PLAYERS / 2);
        for t in [Team::Alpha, Team::Bravo] {
            while self.count(t, false) > per.max(self.count(t, true)) {
                let Some(i) = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.team == t && p.bot.is_some())) else { break };
                self.remove(i);
            }
            while self.count(t, false) < per {
                let free: Vec<&str> =
                    BOT_NAMES.iter().copied().filter(|n| !self.players.iter().flatten().any(|p| p.name.ends_with(n))).collect();
                let name = format!("[BOT] {}", free[rand::rng().random_range(0..free.len())]);
                let skill = (self.cfg.skill + rand::rng().random_range(-0.2..0.2)).clamp(0.0, 1.0);
                if self.add(name, t, None, None, Some(Bot::new(skill))).is_none() {
                    break;
                }
            }
        }
        self.roster(&[]);
    }

    fn join(&mut self, client: u64, data: Option<[u8; 256]>) -> bool {
        let team = if self.count(Team::Alpha, true) <= self.count(Team::Bravo, true) { Team::Alpha } else { Team::Bravo };
        // galing sa master ang user data kapag secure, kaya mapagkakatiwalaan ang account
        let (mut account, mut name) = (None, format!("Player{}", client % 1000));
        if self.cfg.master.is_some()
            && let Some(d) = data
        {
            account = Some(i64::from_le_bytes(d[..8].try_into().unwrap()));
            let n = (d[8] as usize).min(24);
            name = String::from_utf8_lossy(&d[9..9 + n]).into_owned();
        }
        if self.players.iter().all(|p| p.is_some()) {
            let bot = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some() && p.team == team));
            let Some(b) = bot.or_else(|| self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.bot.is_some()))) else { return false };
            self.remove(b);
        }
        let Some(id) = self.add(name.clone(), team, Some(client), account, None) else { return false };
        log::info!("{name} pumasok bilang #{id} sa {}", team.name());
        self.out.push((To::One(id), true, ServerMsg::Welcome { id, server: self.cfg.name.clone() }));
        self.fill_bots();
        self.match_state();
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
        let balance = self.count(Team::Alpha, true) as i32 - self.count(Team::Bravo, true) as i32;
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
            ClientMsg::Hello { name } => {
                if !secure {
                    let n: String = name.chars().filter(|c| !c.is_control()).take(16).collect();
                    if !n.trim().is_empty() {
                        p.name = n.trim().to_string();
                        self.roster(&[]);
                    }
                }
            }
            ClientMsg::Loadout(w) => {
                if WeaponId::PRIMARIES.contains(&w) {
                    p.loadout = w;
                    if p.alive && p.shield > 0.0 && p.sim.slots[0] != w {
                        let old = p.sim;
                        p.sim = PlayerSim { pos: old.pos, vel: old.vel, yaw: old.yaw, pitch: old.pitch, ..PlayerSim::spawn(old.pos, p.team, w) };
                    }
                }
            }
            ClientMsg::Team(t) => {
                let after = balance + if t == Team::Alpha { 2 } else { -2 };
                if t != p.team && after.abs() <= 2 {
                    p.team = t;
                    p.alive = false;
                    p.respawn = 1.0;
                    self.fill_bots();
                }
            }
            ClientMsg::Chat(text) => {
                let text: String = text.chars().filter(|c| !c.is_control()).take(120).collect();
                if now - p.last_chat > 0.7 && !text.trim().is_empty() {
                    p.last_chat = now;
                    let m = ServerMsg::Chat { from: p.name.clone(), team: p.team, text };
                    self.out.push((To::All, true, m));
                }
            }
        }
    }

    fn roster(&mut self, pings: &[(u64, u16)]) {
        let list = self
            .players
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let p = p.as_ref()?;
                Some(PlayerInfo {
                    id: i as u8,
                    name: p.name.clone(),
                    team: p.team,
                    bot: p.bot.is_some(),
                    kills: p.kills,
                    deaths: p.deaths,
                    ping: p.client.and_then(|c| pings.iter().find(|x| x.0 == c)).map_or(0, |x| x.1),
                })
            })
            .collect();
        self.out.push((To::All, true, ServerMsg::Roster(list)));
    }

    fn match_state(&mut self) {
        let m = ServerMsg::Match { score: self.score, goal: self.cfg.goal, seconds_left: self.left.max(0.0).ceil() as u16, phase: self.phase };
        self.out.push((To::All, true, m));
    }

    fn step(&mut self) {
        self.tick += 1;
        let mut rng = rand::rng();
        self.left -= DT;
        if self.left <= 0.0 {
            match self.phase {
                Phase::Playing => self.end_match(),
                Phase::Ended(_) => self.restart(),
            }
        }
        if self.tick % 60 == 0 {
            self.match_state();
        }
        self.respawns(&mut rng);

        let seen: Vec<Seen> = self
            .players
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.as_ref().map(|p| (i, p)))
            .filter(|(_, p)| p.alive)
            .map(|(i, p)| Seen {
                id: i as u8,
                team: p.team,
                pos: p.sim.pos,
                chest: p.sim.pos + Vec3::Y * p.sim.height() * 0.68,
                shield: p.shield > 0.0,
            })
            .collect();
        let frozen = self.phase != Phase::Playing;
        let mut events: Vec<(usize, f32, SimEvent)> = vec![];
        for (id, slot) in self.players.iter_mut().enumerate() {
            let Some(p) = slot else { continue };
            p.shield = (p.shield - DT).max(0.0);
            if let (Some(bot), true) = (&mut p.bot, p.alive) {
                let i = bot.think(&p.sim, p.team, &seen, &self.world, &self.nav, &mut rng);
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
                if !p.alive {
                    continue;
                }
                if frozen {
                    i.buttons = 0;
                }
                let mut ev = vec![];
                p.sim.step(&i, &self.world, &mut ev);
                let now = self.tick as f32;
                let view = if p.bot.is_some() || !i.view_tick.is_finite() { now } else { i.view_tick.clamp(now - MAX_REWIND, now) };
                events.extend(ev.into_iter().map(|e| (id, view, e)));
            }
        }
        for (id, view, e) in events {
            match e {
                SimEvent::Fire { weapon, origin, dir } => self.shoot(id, view, weapon, origin, dir),
                SimEvent::Throw { origin, vel } => {
                    self.next_frag = self.next_frag.wrapping_add(1);
                    self.frags.push((self.next_frag, id as u8, Frag { pos: origin, vel, fuse: FRAG_FUSE }));
                }
                _ => {}
            }
        }
        let mut booms = vec![];
        for (_, owner, f) in &mut self.frags {
            f.step(&self.world);
            if f.fuse <= 0.0 {
                booms.push((*owner, f.pos));
            }
        }
        self.frags.retain(|f| f.2.fuse > 0.0);
        for (owner, pos) in booms {
            self.explode(owner as usize, pos + Vec3::Y * 0.15);
        }
        let k = self.tick as usize % HISTORY;
        for p in self.players.iter_mut().flatten() {
            p.history[k] = p.alive.then_some(Pose { pos: p.sim.pos, yaw: p.sim.yaw, crouch: p.sim.crouch });
        }
    }

    fn respawns(&mut self, rng: &mut impl Rng) {
        for id in 0..MAX_PLAYERS {
            let Some(p) = &mut self.players[id] else { continue };
            if p.alive {
                continue;
            }
            p.respawn -= DT;
            if p.respawn > 0.0 || matches!(self.phase, Phase::Ended(_)) {
                continue;
            }
            let team = p.team;
            let spots = &self.world.spawns[team.index()];
            let clear = |s: &Vec3| !self.players.iter().flatten().any(|o| o.alive && o.sim.pos.distance(*s) < 1.0);
            let free: Vec<Vec3> = spots.iter().copied().filter(clear).collect();
            let list = if free.is_empty() { spots } else { &free };
            let at = list[rng.random_range(0..list.len())];
            let p = self.players[id].as_mut().unwrap();
            p.sim = PlayerSim::spawn(at, team, p.loadout);
            p.hp = 100.0;
            p.alive = true;
            p.shield = 2.5;
            p.history = [None; HISTORY];
            let yaw = p.sim.yaw;
            if let Some(b) = &mut p.bot {
                b.respawned(yaw);
            }
            self.out.push((To::All, true, ServerMsg::Spawned { id: id as u8 }));
        }
    }

    fn pose_at(p: &Player, tick: f32) -> Option<Pose> {
        let (a, f) = (tick.floor(), tick.fract());
        let get = |t: f32| p.history[t as usize % HISTORY];
        let pa = get(a)?;
        let pb = if f > 0.0 { get(a + 1.0).unwrap_or(pa) } else { pa };
        Some(Pose { pos: pa.pos.lerp(pb.pos, f), yaw: pb.yaw, crouch: pa.crouch + (pb.crouch - pa.crouch) * f })
    }

    fn shoot(&mut self, id: usize, view: f32, weapon: WeaponId, origin: Vec3, dir: Vec3) {
        let range = weapon.stats().range;
        let me = self.players[id].as_mut().unwrap();
        me.shield = 0.0;
        let team = me.team;
        let wall = self.world.raycast(origin, dir, range, true).map_or(range, |h| h.t);
        // kasalukuyang tick - 1 ang pinakabagong nasa history habang tumatakbo ang step
        let view = view.min(self.tick as f32 - 1.0).max(0.0);
        let mut best: Option<(f32, usize, Part)> = None;
        for (j, p) in self.players.iter().enumerate() {
            let Some(p) = p else { continue };
            if j == id || p.team == team || !p.alive {
                continue;
            }
            let Some(pose) = Self::pose_at(p, view) else { continue };
            let hit = hit_player(origin, dir, &pose).or_else(|| {
                // mas maluwag ang bolo: sapat na ang nakaharap at malapit
                let d = pose.pos + Vec3::Y - origin;
                (weapon == WeaponId::Bolo && d.length() < range && d.normalize().dot(dir) > 0.75).then_some((d.length(), Part::Body))
            });
            if let Some((t, part)) = hit
                && t < wall
                && best.is_none_or(|b| t < b.0)
            {
                best = Some((t, j, part));
            }
        }
        let end = origin + dir * best.map_or(wall, |b| b.0);
        self.out.push((To::Except(id as u8), false, ServerMsg::Shot { id: id as u8, weapon, origin, end, flesh: best.is_some() }));
        if weapon != WeaponId::Bolo {
            self.alert(team, origin);
        }
        if let Some((t, j, part)) = best {
            let mult = match part {
                Part::Head => weapon.stats().head_mult,
                Part::Body => 1.0,
                Part::Legs => 0.75,
            };
            let killed = self.damage(Some(id), j, weapon.damage_at(t) * mult, weapon, part, origin);
            self.out.push((To::One(id as u8), true, ServerMsg::Hit { part, killed }));
        }
    }

    /// Naririnig ng kalabang bots ang putok.
    fn alert(&mut self, team: Team, at: Vec3) {
        for p in self.players.iter_mut().flatten() {
            if p.team != team
                && let Some(b) = &mut p.bot
                && p.sim.pos.distance(at) < 22.0
            {
                b.alert = Some(at);
            }
        }
    }

    fn explode(&mut self, owner: usize, pos: Vec3) {
        self.out.push((To::All, true, ServerMsg::Boom { pos }));
        let team = self.players[owner].as_ref().map(|p| p.team);
        for j in 0..MAX_PLAYERS {
            let Some(p) = &self.players[j] else { continue };
            if !p.alive || (Some(p.team) == team && j != owner) {
                continue;
            }
            let c = p.sim.pos + Vec3::Y * p.sim.height() * 0.6;
            let d = c.distance(pos);
            if d < FRAG_RADIUS && self.world.line_of_sight(pos, c) {
                let dmg = WeaponId::Frag.stats().damage * (1.0 - d / FRAG_RADIUS).powf(0.8);
                let killed = self.damage(Some(owner), j, dmg, WeaponId::Frag, Part::Body, pos);
                if j != owner {
                    self.out.push((To::One(owner as u8), true, ServerMsg::Hit { part: Part::Body, killed }));
                }
            }
        }
    }

    fn damage(&mut self, by: Option<usize>, to: usize, dmg: f32, weapon: WeaponId, part: Part, from: Vec3) -> bool {
        if self.phase != Phase::Playing {
            return false;
        }
        let v = self.players[to].as_mut().unwrap();
        if v.shield > 0.0 {
            return false;
        }
        v.hp -= dmg;
        self.out.push((To::One(to as u8), true, ServerMsg::Hurt { from, damage: dmg.min(255.0) as u8 }));
        if let Some(b) = &mut v.bot {
            b.alert = Some(from);
        }
        if v.hp > 0.0 {
            return false;
        }
        v.alive = false;
        v.hp = 0.0;
        v.deaths += 1;
        v.respawn = 4.0;
        let vteam = v.team;
        if let Some(k) = by.filter(|k| *k != to)
            && let Some(p) = &mut self.players[k]
        {
            p.kills += 1;
        }
        if by != Some(to) {
            self.score[vteam.other().index()] += 1;
        }
        self.out.push((To::All, true, ServerMsg::Kill { killer: by.map(|b| b as u8), victim: to as u8, weapon, head: part == Part::Head }));
        self.roster(&[]);
        self.match_state();
        if self.score.iter().any(|s| *s >= self.cfg.goal) {
            self.end_match();
        }
        true
    }

    fn end_match(&mut self) {
        let [a, b] = self.score;
        let win = match a.cmp(&b) {
            std::cmp::Ordering::Greater => Some(Team::Alpha),
            std::cmp::Ordering::Less => Some(Team::Bravo),
            _ => None,
        };
        self.phase = Phase::Ended(win);
        self.left = 10.0;
        self.match_state();
        let players: Vec<_> = self
            .players
            .iter()
            .flatten()
            .filter_map(|p| Some(api::MatchPlayer { account_id: p.account?, kills: p.kills as i32, deaths: p.deaths as i32, won: Some(p.team) == win }))
            .collect();
        if !players.is_empty() {
            self.results.push(api::MatchResult { address: self.cfg.public.clone(), players });
        }
    }

    fn restart(&mut self) {
        self.phase = Phase::Playing;
        self.left = self.cfg.minutes as f32 * 60.0;
        self.score = [0; 2];
        self.frags.clear();
        for p in self.players.iter_mut().flatten() {
            (p.kills, p.deaths, p.alive, p.respawn) = (0, 0, false, 0.1);
        }
        self.roster(&[]);
        self.match_state();
    }

    fn snapshots(&self) -> Vec<(u8, Snapshot)> {
        let all: Vec<NetPlayer> = self
            .players
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let p = p.as_ref()?;
                let f = |c: bool, b: u8| if c { b } else { 0 };
                Some(NetPlayer {
                    id: i as u8,
                    pos: pack_pos(p.sim.pos),
                    yaw: pack_angle(p.sim.yaw),
                    pitch: pack_angle(p.sim.pitch),
                    crouch: (p.sim.crouch * 255.0) as u8,
                    weapon: p.sim.weapon(),
                    flags: f(p.alive, F_ALIVE) | f(!p.sim.grounded, F_AIR) | f(p.sim.reload > 0.0, F_RELOAD) | f(p.shield > 0.0, F_SHIELD),
                })
            })
            .collect();
        let frags: Vec<_> = self.frags.iter().map(|f| (f.0, pack_pos(f.2.pos))).collect();
        let mut out = vec![];
        for (i, p) in self.players.iter().enumerate() {
            let Some(p) = p.as_ref().filter(|p| p.client.is_some()) else { continue };
            let s = Snapshot {
                tick: self.tick,
                acked: p.last_seq,
                hp: p.hp.ceil() as u8,
                me: p.alive.then_some(p.sim),
                players: all.iter().filter(|n| n.id as usize != i).copied().collect(),
                frags: frags.clone(),
            };
            out.push((i as u8, s));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bots_play_a_full_match() {
        let mut g = Game::new(Config { fill: 16, ..Default::default() });
        g.fill_bots();
        let mut kills = 0;
        let mut ended = false;
        let mut dist = 0.0;
        let mut last: Vec<Vec3> = vec![Vec3::ZERO; MAX_PLAYERS];
        for _ in 0..60 * 60 * 9 {
            g.step();
            for (i, p) in g.players.iter().enumerate() {
                let p = p.as_ref().unwrap();
                let d = p.sim.pos.distance(last[i]);
                if d < 1.0 { dist += d }
                last[i] = p.sim.pos;
                assert!(p.sim.pos.y > -0.2 && p.sim.pos.x.abs() < 32.5, "nakalabas sa mapa: {}", p.sim.pos);
            }
            for (_, _, m) in g.out.drain(..) {
                match m {
                    ServerMsg::Kill { .. } => kills += 1,
                    ServerMsg::Match { phase: Phase::Ended(_), .. } => ended = true,
                    _ => {}
                }
            }
        }
        println!("kills {kills}, average speed {:.2} m/s", dist / 16.0 / 540.0);
        assert!(kills > 40 && ended);
    }
    #[test]
    fn snapshot_fits_in_a_packet() {
        let mut g = Game::new(Config { fill: 16, ..Default::default() });
        g.fill_bots();
        g.join(1, None);
        for _ in 0..60 {
            g.step();
        }
        let n = encode(&ServerMsg::Snapshot(g.snapshots().remove(0).1)).len();
        println!("snapshot {n} bytes");
        assert!(n < 1000);
    }
}
