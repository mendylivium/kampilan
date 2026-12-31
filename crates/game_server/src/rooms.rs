//! Isang proseso at isang UDP port para sa maraming room. Bawat room ay hiwalay na laban, at sabay-sabay silang
//! pinatatakbo sa lahat ng CPU core. Iisa ang kopya ng mapa sa memory.
use crate::nav::Grid;
use crate::{Config, Game, connection_config, master, unix_now};
use crate::PAUSE;
use bytes::Bytes;
use rand::Rng;
use rayon::prelude::*;
use renet::{RenetServer, ServerEvent};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use shared::net::*;
use shared::*;
use std::collections::{BTreeMap, HashMap};
use std::net::{SocketAddr, UdpSocket};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};

/// Segundo bago isara ang room na wala nang tao.
const EMPTY: u32 = 12;
/// Segundo bago tanggalin ang nakatambay lang sa listahan.
const IDLE: u32 = 20 * 60;
/// Millisecond ng isang tick kung saan hindi na tatanggap ng bagong room (16.6 ang sagad).
const BUSY: f32 = 11.0;
const LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

struct Room {
    name: String,
    code: Option<String>,
    host: Option<u64>,
    rules: Option<Rules>,
    game: Game,
    empty: u32,
    out: Vec<(u64, u8, Bytes)>,
}
struct Guest {
    room: Option<u32>,
    who: String,
    data: Option<[u8; 256]>,
    since: u32,
    /// Pampabagal: (minuto, ilang subok), at tick ng huling listahan.
    tries: (u32, u16),
    listed: u32,
}

pub struct Hall {
    cfg: Config,
    world: Arc<World>,
    grid: Arc<Grid>,
    rooms: BTreeMap<u32, Room>,
    guests: HashMap<u64, Guest>,
    next: u32,
    tick: u32,
    out: Vec<(u64, u8, Bytes)>,
    kick: Vec<u64>,
    /// Karaniwan at pinakamatagal na tick (ms).
    pub load: (f32, f32),
}

fn clean(s: &str, n: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(n).collect::<String>().trim().to_string()
}

impl Hall {
    pub fn new(cfg: Config) -> Hall {
        let world = Arc::new(World::isla());
        let grid = Arc::new(Grid::new(&world));
        let mut h = Hall { cfg, world, grid, rooms: BTreeMap::new(), guests: HashMap::new(), next: 1, tick: 0, out: vec![], kick: vec![], load: (0.0, 0.0) };
        if h.cfg.rooms == 0 {
            // iisang laban para sa lahat
            let mut game = Game::with(h.cfg.clone(), h.world.clone(), h.grid.clone());
            game.fill_bots();
            h.rooms.insert(0, Room { name: h.cfg.name.clone(), code: None, host: None, rules: None, game, empty: 0, out: vec![] });
        }
        h
    }
    fn tell(&mut self, c: u64, m: ServerMsg) {
        self.out.push((c, CH_RELIABLE, encode(&m).into()));
    }
    fn deny(&mut self, c: u64, why: &str) {
        self.tell(c, ServerMsg::Denied(why.into()));
    }

    pub fn connect(&mut self, c: u64, data: Option<[u8; 256]>) -> bool {
        self.guests.insert(c, Guest { room: None, who: format!("Player{}", c % 1000), data, since: self.tick, tries: (0, 0), listed: 0 });
        if self.cfg.rooms == 0 {
            return self.enter(c, 0);
        }
        self.list(c);
        true
    }
    pub fn disconnect(&mut self, c: u64) {
        self.leave(c);
        self.guests.remove(&c);
    }
    fn leave(&mut self, c: u64) {
        let Some(id) = self.guests.get_mut(&c).and_then(|g| g.room.take()) else { return };
        let Some(r) = self.rooms.get_mut(&id) else { return };
        r.game.leave(c);
        if r.host == Some(c) {
            // ibigay sa kasunod ang pagiging host
            r.host = r.game.players.iter().flatten().find_map(|p| p.client);
            if let Some(n) = r.host {
                let m = ServerMsg::InRoom { name: r.name.clone(), code: r.code.clone(), host: true };
                self.tell(n, m);
            }
        }
        if let Some(g) = self.guests.get_mut(&c) {
            g.since = self.tick;
        }
    }
    fn enter(&mut self, c: u64, id: u32) -> bool {
        let Some(g) = self.guests.get_mut(&c) else { return false };
        let Some(r) = self.rooms.get_mut(&id) else { return false };
        if r.game.humans() >= r.game.cfg.seats {
            return false;
        }
        let m = ServerMsg::InRoom { name: r.name.clone(), code: r.code.clone(), host: r.host == Some(c) };
        // mauna ang InRoom bago ang Welcome na galing sa laban
        if r.rules.is_some() {
            self.out.push((c, CH_RELIABLE, encode(&m).into()));
        }
        if !r.game.join(c, g.data) {
            return false;
        }
        g.room = Some(id);
        r.empty = 0;
        true
    }
    fn list(&mut self, c: u64) {
        let list = self.rooms.values().zip(self.rooms.keys()).filter(|(r, _)| r.code.is_none()).map(|(r, id)| RoomInfo {
            id: *id, laro: r.game.cfg.laro, name: r.name.clone(), host: r.host.and_then(|h| self.guests.get(&h)).map_or(String::new(), |g| g.who.clone()), players: r.game.humans() as u8, max: r.game.cfg.seats as u8, bots: r.game.bots() as u8, squad: r.game.cfg.squad as u8,
            phase: r.game.phase, alive: r.game.living().0,
        }).take(60).collect();
        let m = ServerMsg::Rooms { server: self.cfg.name.clone(), list, online: self.guests.len() as u16 };
        self.tell(c, m);
    }

    pub fn message(&mut self, c: u64, m: ClientMsg) {
        let Some(g) = self.guests.get_mut(&c) else { return };
        let ClientMsg::Room(q) = m else {
            if let Some(r) = g.room.and_then(|id| self.rooms.get_mut(&id)) {
                r.game.message(c, m);
            }
            return;
        };
        if self.cfg.rooms == 0 {
            return;
        }
        // hindi puwedeng manghula ng code o magpuno ng rooms
        if !matches!(q, RoomReq::List | RoomReq::Leave | RoomReq::Start) {
            let minute = self.tick / (60 * TICK_HZ) + 1;
            if g.tries.0 != minute {
                g.tries = (minute, 0);
            }
            g.tries.1 += 1;
            if g.tries.1 > 12 {
                return self.deny(c, "Too many tries. Wait one minute.");
            }
        }
        match q {
            RoomReq::List => {
                if g.room.is_none() && self.tick >= g.listed + TICK_HZ / 2 {
                    g.listed = self.tick;
                    self.list(c);
                }
            }
            RoomReq::Leave => {
                self.leave(c);
                self.list(c);
            }
            RoomReq::Start => {
                if let Some(r) = g.room.and_then(|id| self.rooms.get_mut(&id)).filter(|r| r.host == Some(c)) {
                    r.game.start();
                }
            }
            RoomReq::Create { who, rules } => {
                if g.room.is_some() {
                    return;
                }
                g.who = clean(&who, 16);
                if self.rooms.len() >= self.cfg.rooms {
                    return self.deny(c, "The server has no free rooms. Join another one or try again later.");
                }
                if self.load.0 > BUSY {
                    return self.deny(c, "The server is busy. Try again later.");
                }
                let name = clean(&rules.name, 24);
                let name = if name.is_empty() { format!("{}'s room", g.who) } else { name };
                let rules = Rules { name: name.clone(), squad: rules.squad.clamp(1, 4), max: rules.max.clamp(2, if rules.laro.royale() { MAX_PLAYERS as u8 } else { SMALL_MAX }), bots: rules.bots.min(MAX_PLAYERS as u8), skill: rules.skill.min(100), ..rules };
                let code = rules.private.then(|| {
                    let mut rng = rand::rng();
                    loop {
                        let c: String = (0..5).map(|_| LETTERS[rng.random_range(0..LETTERS.len())] as char).collect();
                        if !self.rooms.values().any(|r| r.code.as_deref() == Some(&c)) {
                            break c;
                        }
                    }
                });
                let cfg = Config {
                    name: name.clone(), fill: rules.bots as usize, squad: if rules.laro.royale() { rules.squad as usize } else { 1 }, laro: rules.laro, arena: rules.arena, skill: rules.skill as f32 / 100.0, sky: rules.sky, seats: rules.max as usize,
                    // private: hihintayin ang host; public: kusang aalis
                    hold: rules.private, lobby: 60.0, ..self.cfg.clone()
                };
                let mut game = Game::with(cfg, self.world.clone(), self.grid.clone());
                game.fill_bots();
                let id = self.next;
                self.next += 1;
                log::info!("room #{id} '{name}' {} created by {}", if code.is_some() { "private" } else { "public" }, self.guests[&c].who);
                self.rooms.insert(id, Room { name, code, host: Some(c), rules: Some(rules), game, empty: 0, out: vec![] });
                self.enter(c, id);
            }
            RoomReq::Join { who, id } => {
                if g.room.is_some() {
                    return;
                }
                g.who = clean(&who, 16);
                match self.rooms.get(&id) {
                    Some(r) if r.code.is_none() => {
                        if !self.enter(c, id) {
                            self.deny(c, "That room is full.");
                        }
                    }
                    _ => {
                        self.deny(c, "That room has closed.");
                        self.list(c);
                    }
                }
            }
            RoomReq::Code { who, code } => {
                if g.room.is_some() {
                    return;
                }
                g.who = clean(&who, 16);
                let code = clean(&code, 8).to_uppercase();
                match self.rooms.iter().find(|(_, r)| r.code.as_deref() == Some(code.as_str())).map(|x| *x.0) {
                    Some(id) => {
                        if !self.enter(c, id) {
                            self.deny(c, "That room is full.");
                        }
                    }
                    None => self.deny(c, "No room has that code."),
                }
            }
        }
    }

    /// Isang tick ng lahat ng room, hati-hati sa mga CPU core.
    pub fn step(&mut self) {
        self.tick += 1;
        let one = |r: &mut Room| {
            r.game.step();
            r.out = r.game.flush();
        };
        if self.rooms.len() < 3 {
            self.rooms.values_mut().for_each(one);
        } else {
            self.rooms.par_iter_mut().for_each(|(_, r)| one(r));
        }
        for r in self.rooms.values_mut() {
            self.out.append(&mut r.out);
        }
        if self.cfg.rooms > 0 && self.tick % TICK_HZ == 0 {
            self.rooms.retain(|id, r| {
                r.empty = if r.game.humans() == 0 { r.empty + 1 } else { 0 };
                if r.empty >= EMPTY {
                    log::info!("closed room #{id} '{}'", r.name);
                }
                r.empty < EMPTY
            });
            let now = self.tick;
            self.kick.extend(self.guests.iter().filter(|(_, g)| g.room.is_none() && now > g.since + IDLE * TICK_HZ).map(|g| *g.0));
        }
    }
    fn heartbeat(&self, key: &[u8]) -> api::Heartbeat {
        let sum = |f: fn(&Game) -> usize| self.rooms.values().map(|r| f(&r.game)).sum::<usize>() as i32;
        let max = if self.cfg.rooms > 0 { self.cfg.max_players } else { MAX_PLAYERS };
        api::Heartbeat { name: self.cfg.name.clone(), address: self.cfg.public.clone(), players: if self.cfg.rooms > 0 { self.guests.len() as i32 } else { sum(Game::humans) }, bots: sum(Game::bots), max_players: max as i32, key: api::to_hex(key) }
    }
}

/// Tumakbo hanggang maging true ang `stop`. Ipinapasa sa `ready` ang totoong address.
pub fn run(cfg: Config, stop: Arc<AtomicBool>, ready: impl FnOnce(SocketAddr)) -> std::io::Result<()> {
    let socket = UdpSocket::bind(cfg.bind)?;
    // mas malaking pila sa kernel; sinusunod hanggang sa net.core.rmem_max ng makina
    let q = socket2::SockRef::from(&socket);
    q.set_recv_buffer_size(4 << 20).ok();
    q.set_send_buffer_size(4 << 20).ok();
    let addr = socket.local_addr()?;
    let key = renet_netcode::generate_random_bytes();
    let public_addr = std::net::ToSocketAddrs::to_socket_addrs(&cfg.public).ok().and_then(|mut a| a.next()).unwrap_or(addr);
    let mut transport = NetcodeServerTransport::new(
        ServerConfig {
            current_time: unix_now(),
            max_clients: if cfg.rooms > 0 { cfg.max_players.clamp(2, 1024) } else { MAX_PLAYERS },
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
    let mut hall = Hall::new(cfg);
    ready(addr);

    let step = Duration::from_secs_f64(1.0 / TICK_HZ as f64);
    let mut next = Instant::now();
    let mut last = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now < next {
            // basahin ang mga dumarating nang ilang beses bawat tick, para hindi umapaw ang pila ng UDP kapag marami ang player
            std::thread::sleep((next - now).min(Duration::from_micros(3500)));
            let dt = last.elapsed();
            last += dt;
            server.update(dt);
            if let Err(e) = transport.update(dt, &mut server) {
                log::warn!("transport: {e}");
            }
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
                    if !hall.connect(client_id, transport.user_data(client_id)) {
                        server.disconnect(client_id);
                    }
                }
                ServerEvent::ClientDisconnected { client_id, reason } => {
                    log::info!("client {client_id} left: {reason}");
                    hall.disconnect(client_id);
                }
            }
        }
        for cid in server.clients_id() {
            for ch in [CH_UNRELIABLE, CH_RELIABLE] {
                while let Some(m) = server.receive_message(cid, ch) {
                    if let Some(m) = decode::<ClientMsg>(&m) {
                        hall.message(cid, m);
                    }
                }
            }
        }
        if PAUSE.load(Ordering::Relaxed) {
            transport.send_packets(&mut server);
            continue;
        }
        if hall.tick % TICK_HZ == 0 {
            let pings: Vec<(u64, u16)> = server.clients_id().iter().map(|c| (*c, (server.rtt(*c) * 1000.0) as u16)).collect();
            for r in hall.rooms.values_mut() {
                r.game.roster(&pings);
            }
        }
        hall.step();
        for (cid, ch, b) in hall.out.drain(..) {
            if server.is_connected(cid) {
                server.send_message(cid, ch, b);
            }
        }
        for c in hall.kick.drain(..) {
            server.disconnect(c);
        }
        transport.send_packets(&mut server);

        let ms = now.elapsed().as_secs_f32() * 1000.0;
        hall.load = (hall.load.0 + (ms - hall.load.0) * 0.02, hall.load.1.max(ms));
        if hall.cfg.rooms > 0 && hall.tick % (TICK_HZ * 60) == 0 {
            log::info!("rooms {}  players {}  tick {:.1} ms (longest {:.1})", hall.rooms.len(), hall.guests.len(), hall.load.0, hall.load.1);
            hall.load.1 = 0.0;
        }
        if let Some(link) = &link {
            for r in hall.rooms.values_mut().flat_map(|r| r.game.results.drain(..)) {
                link.send(master::Job::Result(r)).ok();
            }
            if hall.tick % 300 == 1 {
                link.send(master::Job::Heartbeat(hall.heartbeat(&key))).ok();
            }
        } else {
            for r in hall.rooms.values_mut() {
                r.game.results.clear();
            }
        }
    }
    transport.disconnect_all(&mut server);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hall() -> Hall {
        Hall::new(Config { rooms: 3, fill: 0, ..Default::default() })
    }
    fn rules(private: bool) -> Rules {
        Rules { name: "Tropa".into(), private, squad: 2, max: 4, bots: 6, skill: 50, sky: None, laro: Laro::Royale, arena: ANY_MAP }
    }
    fn got(h: &mut Hall, c: u64) -> Vec<ServerMsg> {
        let mut v = vec![];
        h.out.retain(|(to, _, b)| { if *to == c { v.extend(decode(b)) } *to != c });
        v
    }
    fn ask(h: &mut Hall, c: u64, q: RoomReq) -> Vec<ServerMsg> {
        h.message(c, ClientMsg::Room(q));
        h.step();
        got(h, c)
    }
    #[test]
    fn private_rooms_need_the_code_and_wait_for_the_host() {
        let mut h = hall();
        for c in 1..4 { assert!(h.connect(c, None)); }
        let m = ask(&mut h, 1, RoomReq::Create { who: "Mendy".into(), rules: rules(true) });
        let code = m.iter().find_map(|m| if let ServerMsg::InRoom { code, host: true, .. } = m { code.clone() } else { None }).expect("walang code");
        assert!(m.iter().any(|m| matches!(m, ServerMsg::Welcome { .. })) && code.len() == 5);
        // wala sa listahan
        for _ in 0..40 { h.step(); }
        got(&mut h, 2);
        let m = ask(&mut h, 2, RoomReq::List);
        assert!(m.iter().any(|m| matches!(m, ServerMsg::Rooms { list, online: 3, .. } if list.is_empty())));
        assert!(ask(&mut h, 2, RoomReq::Join { who: "A".into(), id: 1 }).iter().any(|m| matches!(m, ServerMsg::Denied(_))));
        assert!(ask(&mut h, 2, RoomReq::Code { who: "A".into(), code: "ZZZZZ".into() }).iter().any(|m| matches!(m, ServerMsg::Denied(_))));
        let m = ask(&mut h, 2, RoomReq::Code { who: "A".into(), code: code.to_lowercase() });
        assert!(m.iter().any(|m| matches!(m, ServerMsg::InRoom { host: false, .. })) && m.iter().any(|m| matches!(m, ServerMsg::Welcome { .. })));
        // hindi umaalis ang eroplano hangga't hindi sinisimulan ng host
        for _ in 0..60 * 90 { h.step(); h.out.clear(); }
        assert_eq!(h.rooms[&1].game.phase, Phase::Lobby);
        ask(&mut h, 2, RoomReq::Start);
        for _ in 0..60 * 8 { h.step(); h.out.clear(); }
        assert_eq!(h.rooms[&1].game.phase, Phase::Lobby, "hindi host ang nagsimula");
        // umalis ang host: naililipat
        ask(&mut h, 1, RoomReq::Leave);
        assert!(got(&mut h, 2).iter().any(|m| matches!(m, ServerMsg::InRoom { host: true, .. })));
        ask(&mut h, 2, RoomReq::Start);
        for _ in 0..60 * 8 { h.step(); h.out.clear(); }
        assert_ne!(h.rooms[&1].game.phase, Phase::Lobby);
        // sarado kapag wala nang tao
        h.disconnect(2);
        for _ in 0..60 * 14 { h.step(); }
        assert!(h.rooms.is_empty());
    }
    #[test]
    fn public_rooms_are_listed_limited_and_separate() {
        let mut h = hall();
        for c in 1..12 { h.connect(c, None); }
        for c in 1..4 { ask(&mut h, c, RoomReq::Create { who: format!("P{c}"), rules: rules(false) }); }
        assert_eq!(h.rooms.len(), 3);
        assert!(ask(&mut h, 4, RoomReq::Create { who: "x".into(), rules: rules(false) }).iter().any(|m| matches!(m, ServerMsg::Denied(_))));
        for c in 5..8 { assert!(ask(&mut h, c, RoomReq::Join { who: "y".into(), id: 1 }).iter().any(|m| matches!(m, ServerMsg::Welcome { .. }))); }
        assert!(ask(&mut h, 8, RoomReq::Join { who: "y".into(), id: 1 }).iter().any(|m| matches!(m, ServerMsg::Denied(_))), "lampas sa 4");
        assert_eq!((h.rooms[&1].game.humans(), h.rooms[&2].game.humans()), (4, 1));
        // ang usapan ay para sa sariling room lang
        h.out.clear();
        h.message(5, ClientMsg::Chat("kumusta".into()));
        h.step();
        let chat = |v: Vec<ServerMsg>| v.iter().any(|m| matches!(m, ServerMsg::Chat { .. }));
        assert!(chat(got(&mut h, 1)));
        assert!(!chat(got(&mut h, 2)) && !chat(got(&mut h, 9)));
        // panghuhula ng code: nahihinto
        let last = (0..20).map(|_| ask(&mut h, 9, RoomReq::Code { who: "z".into(), code: "AAAAA".into() })).last().unwrap();
        assert!(last.iter().any(|m| matches!(m, ServerMsg::Denied(w) if w.contains("Too many"))));
        // public: kusang nagsisimula
        for _ in 0..60 * 63 { h.step(); h.out.clear(); }
        assert_ne!(h.rooms[&1].game.phase, Phase::Lobby);
    }
}
