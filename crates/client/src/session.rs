//! Koneksyon, client-side prediction at interpolation.
use crate::{Screen, settings::Settings};
use bevy::prelude::*;
use renet::RenetClient;
use renet_netcode::{ClientAuthentication, ConnectToken, NetcodeClientTransport};
use shared::net::*;
use shared::World;
use shared::*;
use std::collections::{HashMap, VecDeque};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

/// Gaano kahuli iginuguhit ang ibang players, sa ticks (100 ms).
const INTERP: f32 = 6.0;

#[derive(Message, Clone, Debug)]
pub enum GameMsg {
    Sim(SimEvent),
    Net(ServerMsg),
}

#[derive(Default)]
pub struct Remote {
    pub buf: VecDeque<(f32, NetPlayer)>,
    pub now: Option<View>,
}
/// Interpolated na itsura ng isang remote player sa frame na ito.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub crouch: f32,
    pub prone: f32,
    pub seat: Option<Seat>,
    pub weapon: WeaponId,
    pub flags: u16,
    pub gear: u8,
    /// Natitirang dugo ng nakadown (0-1).
    pub blood: f32,
}

/// Isang sasakyan ayon sa huling balita ng server, at kung nasaan ito sa frame na ito.
pub struct CarSeen {
    buf: VecDeque<(f32, NetCar)>,
    pub now: Car,
    pub paint: u8,
    pub hp: u8,
}

/// Drone ng iba (o sariling nabitawan na) ayon sa huling balita ng server.
pub struct DroneSeen {
    buf: VecDeque<(f32, NetDrone)>,
    pub by: u8,
    pub now: crate::fpv::Kita,
}

/// Koneksyon sa server; nananatili kahit lumipat ng room.
pub struct Net {
    client: RenetClient,
    transport: NetcodeClientTransport,
    local: Option<Arc<AtomicBool>>,
}
/// Room na kinaroroonan sa server na maraming room.
#[derive(Clone, Debug)]
pub struct InRoom {
    pub name: String,
    pub code: Option<String>,
    pub host: bool,
}

#[derive(Resource)]
pub struct Session {
    net: Net,
    pub room: Option<InRoom>,
    hello: bool,
    auto: bool,
    /// Character na huling ipinaalam sa server.
    anyo: u8,
    pub world: Arc<World>,
    pub id: Option<u8>,
    pub server: String,
    pub roster: HashMap<u8, PlayerInfo>,
    pub me: Option<PlayerSim>,
    prev: Option<PlayerSim>,
    pending: VecDeque<Input>,
    seq: u32,
    acc: f32,
    error: Vec3,
    pub corrections: u32,
    pub hp: u8,
    tick: Option<f32>,
    last_snap: u32,
    pub remotes: HashMap<u8, Remote>,
    pub frags: HashMap<u16, (WeaponId, VecDeque<(f32, Vec3)>)>,
    pub cars: HashMap<u8, CarSeen>,
    pub crates: HashMap<u8, Krate>,
    pub drones: HashMap<u8, DroneSeen>,
    pub bomba: Vec<net::NetBomba>,
    pub loot: HashMap<u16, Loot>,
    /// Nagbago ba ang mga gamit sa lupa mula noong huling tingin.
    pub loot_rev: u32,
    pub zone: Zone,
    plane: Option<(Vec3, Vec3, u32)>,
    pub alive: u8,
    pub squads: u8,
    /// Kalagayan ng laban sa maliliit na mapa, at kailan nagsimula ang pagtatanim o pag-defuse (tick).
    pub laban: Laban,
    hawak: f32,
    klase: u8,
    /// Invasion: napiling lugar ng pagbalik.
    pub saan: u8,
    /// Tick ng pagbalik kapag namatay.
    pub balik: Option<u32>,
    /// Bagong buhay: humarap dito pagdating ng unang puwesto.
    humarap: Option<Vec2>,
    pub left: u16,
    pub phase: Phase,
    /// (pwesto, ilan lahat, kills) kapag tapos na ang laban para sa iyo.
    pub result: Option<(u8, u8, u16)>,
    pub watch: Option<u8>,
    pub dead_for: f32,
    /// Nakadown: tagal ng dugo mula puno hanggang ubos (segundo).
    pub bleed: HashMap<u8, f32>,
    /// Binubuhay: sino ang bumubuhay, at kailan nagsimula (tick).
    pub helps: HashMap<u8, (u8, u32)>,
}

/// Hiningi ng player sa frame na ito; pinupuno ng controls.
#[derive(Resource, Default)]
pub struct Wish {
    pub buttons: u16,
    pub slot: u8,
    pub yaw: f32,
    pub pitch: f32,
    /// Nakadapa (Z para magpalit).
    pub prone: bool,
    /// Sipa ng baril na nailipat na sa `pitch`; ibabawas ng camera.
    pub given: f32,
    /// 3rd person: pagkakaiba ng tutok ng mata sa tingin ng camera (yaw, pitch).
    pub shift: Vec2,
}

/// Posisyon ng mata na iginuguhit.
#[derive(Resource, Default, Clone, Copy)]
pub struct Eye {
    pub pos: Vec3,
    pub speed: f32,
    pub grounded: bool,
}

#[derive(Resource, Default)]
pub struct Notice(pub String);

pub enum Join {
    Practice { bots: usize, skill: f32, squad: usize, lobby: f32, sky: Option<Sky>, laro: Laro, arena: u8 },
    Direct(String),
    Ticket(String),
}

fn resolve(addr: &str) -> Option<SocketAddr> {
    let a = addr.trim();
    let full = if a.contains(':') { a.to_string() } else { format!("{a}:{DEFAULT_PORT}") };
    let list: Vec<_> = full.to_socket_addrs().ok()?.collect();
    list.iter().find(|a| a.is_ipv4()).or(list.first()).copied()
}

pub fn connect(join: Join, world: Arc<World>) -> Result<Session, String> {
    let mut local = None;
    let unsecure = |server_addr| ClientAuthentication::Unsecure { protocol_id: PROTOCOL_ID, client_id: rand::random(), server_addr, user_data: None };
    let auth = match join {
        Join::Practice { bots, skill, squad, lobby, sky, laro, arena } => {
            let stop = Arc::new(AtomicBool::new(false));
            let (tx, rx) = std::sync::mpsc::channel();
            let cfg = game_server::Config { name: "Practice".into(), bind: ([127, 0, 0, 1], 0).into(), fill: bots, skill, squad, lobby, sky, laro, arena, seats: laro.max() as usize, ..Default::default() };
            let flag = stop.clone();
            std::thread::spawn(move || {
                if let Err(e) = game_server::run(cfg, flag, move |a| { tx.send(a).ok(); }) {
                    error!("practice server: {e}");
                }
            });
            let addr = rx.recv_timeout(std::time::Duration::from_secs(5)).map_err(|_| "Could not start the practice server")?;
            local = Some(stop);
            // nasa iisang PC ang server: huwag maputol kahit ilang segundong nakahinto ang laro habang naglo-load
            let token = ConnectToken::generate(game_server::unix_now(), PROTOCOL_ID, 300, rand::random(), 120, vec![addr], None, &[0; 32]).map_err(|e| e.to_string())?;
            ClientAuthentication::Secure { connect_token: token }
        }
        Join::Direct(a) => unsecure(resolve(&a).ok_or("Address not found")?),
        Join::Ticket(hex) => {
            let raw = api::from_hex(&hex).ok_or("Bad join token")?;
            ClientAuthentication::Secure { connect_token: ConnectToken::read(&mut raw.as_slice()).map_err(|e| e.to_string())? }
        }
    };
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    let transport = NetcodeClientTransport::new(game_server::unix_now(), auth, socket).map_err(|e| e.to_string())?;
    Ok(Session::over(Net { client: RenetClient::new(game_server::connection_config()), transport, local }, world))
}

impl Drop for Net {
    fn drop(&mut self) {
        self.transport.disconnect();
        if let Some(s) = &self.local {
            s.store(true, Ordering::Relaxed);
        }
    }
}

impl Session {
    /// Bagong laban sa kasalukuyang koneksyon.
    fn over(net: Net, world: Arc<World>) -> Session {
        Session {
        laban: Laban::default(), hawak: 0.0, klase: 255, saan: KAHIT_SAAN, balik: None, humarap: None, net, room: None, hello: false, auto: true, anyo: 0, world, id: None, server: String::new(), roster: HashMap::new(), me: None,
        prev: None, pending: VecDeque::new(), seq: 0, acc: 0.0, error: Vec3::ZERO, corrections: 0, hp: 0, tick: None, last_snap: 0,
        remotes: HashMap::new(), frags: HashMap::new(), cars: HashMap::new(), crates: HashMap::new(), drones: HashMap::new(), loot: HashMap::new(), bomba: vec![], loot_rev: 0, zone: Zone { from: (Vec2::ZERO, 9999.0), to: (Vec2::ZERO, 9999.0), start: 0, end: 1, stage: 0, dps: 0.0 }, plane: None, alive: 0, squads: 0, left: 0, phase: Phase::Lobby, result: None, watch: None, dead_for: 0.0, bleed: HashMap::new(), helps: HashMap::new(),
        }
    }
}

impl Session {
    pub fn send(&mut self, m: ClientMsg) {
        self.net.client.send_message(CH_RELIABLE, encode(&m));
    }
    /// Walang ulit kapag nawala; para sa boses.
    pub fn send_fast(&mut self, m: ClientMsg) {
        self.net.client.send_message(CH_UNRELIABLE, encode(&m));
    }
    pub fn ping(&self) -> u32 {
        (self.net.client.rtt() * 1000.0) as u32
    }
    pub fn loss(&self) -> f64 {
        self.net.client.packet_loss()
    }
    /// Tinatayang tick ng server ngayon.
    pub fn now(&self) -> f32 {
        self.tick.unwrap_or(0.0)
    }
    pub fn royale(&self) -> bool {
        self.laban.laro.royale()
    }
    /// Ilang segundo nang hinahawakan ang bomba.
    pub fn laban_age(&self) -> f32 {
        (self.now() - self.hawak).max(0.0) * DT
    }
    pub fn squad(&self) -> u8 {
        self.id.and_then(|i| self.roster.get(&i)).map_or(255, |p| p.squad)
    }
    pub fn mate(&self, id: u8) -> bool {
        Some(id) != self.id && self.roster.get(&id).is_some_and(|p| p.squad == self.squad())
    }
    /// Sariling drone sa pagitan ng dalawang tick, para makinis ang lipad.
    pub fn my_drone(&self) -> Option<Drone> {
        let b = self.me?.drone?;
        let Some(a) = self.prev.and_then(|p| p.drone).filter(|a| a.id == b.id) else { return Some(b) };
        let f = (self.acc / DT).clamp(0.0, 1.0);
        let l = |x: f32, y: f32| x + (y - x) * f;
        Some(Drone { pos: a.pos.lerp(b.pos, f), yaw: l(a.yaw, b.yaw), pitch: l(a.pitch, b.pitch), roll: l(a.roll, b.roll), t: l(a.t, b.t), ..b })
    }
    /// Binubuhay ko: sino, at gaano na (0-1).
    pub fn helping(&self) -> Option<(u8, f32)> {
        let id = self.id?;
        self.helps.iter().find(|h| h.1.0 == id).map(|h| (*h.0, self.helped(h.1.1)))
    }
    /// Gaano na ang pagbuhay na nagsimula sa tick na ito (0-1).
    pub fn helped(&self, tick: u32) -> f32 {
        ((self.now() - tick as f32) * DT / REVIVE).clamp(0.0, 1.0)
    }
    /// Ilang segundo pa bago maubusan ng dugo ang nakadown.
    pub fn left_of(&self, id: u8, blood: f32) -> f32 {
        blood * self.bleed.get(&id).copied().unwrap_or(BLEED[0])
    }
    /// Nakadown na kakampi na abot ng kamay.
    pub fn fallen(&self) -> Option<u8> {
        let me = self.me.filter(|m| m.mode == Mode::Walk && m.vault.is_none() && !m.down)?;
        self.remotes.iter().filter(|r| self.mate(*r.0)).filter_map(|(id, r)| r.now.map(|v| (*id, v))).filter(|(_, v)| v.flags & F_ALIVE != 0 && v.flags & F_DOWN != 0)
            .map(|(id, v)| (id, v.pos.distance(me.pos), v.pos)).filter(|x| x.1 < REVIVE_R && self.world.line_of_sight(me.eye(), x.2 + Vec3::Y * 0.35)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }
    pub fn look(&self) -> u8 {
        self.id.and_then(|i| self.roster.get(&i)).map_or(0, |p| p.look)
    }
    /// Nasaan ang eroplano ngayon at saan ito papunta.
    pub fn plane_now(&self) -> Option<(Vec3, Vec3)> {
        let (from, dir, t) = self.plane?;
        let at = from + dir * PLANE_V * (self.now() - t as f32) * DT;
        (at.x.abs() < MAP * 1.1 && at.z.abs() < MAP * 1.1).then_some((at, dir))
    }
    pub fn name(&self, id: u8) -> &str {
        self.roster.get(&id).map_or("?", |p| &p.name)
    }

    fn snapshot(&mut self, s: Snapshot) {
        if s.tick <= self.last_snap {
            return;
        }
        self.last_snap = s.tick;
        let t = s.tick as f32;
        self.tick = Some(match self.tick {
            Some(e) if (t - e).abs() < 15.0 => e + (t - e) * 0.1,
            _ => t,
        });
        self.hp = s.hp;
        self.watch = s.watch;
        for p in s.players {
            let r = self.remotes.entry(p.id).or_default();
            // huwag i-interpolate ang pag-respawn
            if r.buf.back().is_some_and(|(o_t, o)| unpack_pos(o.pos).distance(unpack_pos(p.pos)) > 6.0 + (t - o_t) * 1.3 || t - o_t > 40.0) {
                r.buf.clear();
            }
            r.buf.push_back((t, p));
            while r.buf.len() > 40 {
                r.buf.pop_front();
            }
        }
        self.frags.retain(|id, _| s.frags.iter().any(|f| f.0 == *id));
        for (id, what, p) in s.frags {
            let b = &mut self.frags.entry(id).or_insert((what, VecDeque::new())).1;
            b.push_back((t, unpack_pos(p)));
            while b.len() > 20 {
                b.pop_front();
            }
        }
        for c in s.cars {
            let e = self.cars.entry(c.id).or_insert_with(|| CarSeen { buf: VecDeque::new(), now: c.car(), paint: c.paint, hp: c.hp });
            if let Some((o_t, o)) = e.buf.back().copied() {
                if unpack_pos(o.pos).distance(unpack_pos(c.pos)) > 8.0 + (t - o_t) * 0.8 {
                    e.buf.clear();
                } else if t - o_t > 12.0 {
                    // matagal na nakaparada: dito lang nagsimulang gumalaw
                    e.buf.push_back((t - 2.0, o));
                }
            }
            (e.paint, e.hp) = (c.paint, c.hp);
            e.buf.push_back((t, c));
            while e.buf.len() > 40 {
                e.buf.pop_front();
            }
        }
        for d in s.drones {
            let pos = unpack_pos(d.pos);
            let kita = crate::fpv::Kita { pos, rot: turn_of(&d), gas: d.gas as f32 / 200.0, dead: d.dead };
            let e = self.drones.entry(d.id).or_insert_with(|| DroneSeen { buf: VecDeque::new(), by: d.by, now: kita });
            e.by = d.by;
            e.buf.push_back((t, d));
            while e.buf.len() > 40 {
                e.buf.pop_front();
            }
        }
        // reconciliation: ibalik sa estado ng server tapos ulitin ang mga input na hindi pa nito nakikita
        while self.pending.front().is_some_and(|i| i.seq <= s.acked) {
            self.pending.pop_front();
        }
        let old = self.me;
        self.me = s.me.map(|mut sim| {
            let mut sink = vec![];
            for i in &self.pending {
                sim.step(i, &self.world, &mut sink);
                bump(&mut sim, self.cars.values().map(|c| &c.now), &self.world);
                bump_crates(&mut sim, self.crates.values(), t, &self.world);
                sink.clear();
            }
            sim
        });
        match (old, self.me) {
            // pasahero: ang sasakyan ang nagdadala sa kaniya
            (Some(_), Some(b)) if b.seat.is_some() && b.car.is_none() => self.error = Vec3::ZERO,
            (Some(a), Some(b)) => {
                let d = a.pos - b.pos;
                if d.length() > 0.005 {
                    self.corrections += 1;
                }
                self.error = if d.length() < 2.0 { self.error + d } else { Vec3::ZERO };
                if let Some(p) = &mut self.prev {
                    p.pos -= d;
                    match (&mut p.drone, a.drone, b.drone) {
                        (Some(k), Some(x), Some(y)) => k.pos -= x.pos - y.pos,
                        _ => p.drone = b.drone,
                    }
                    if let (Some(c), Some(n)) = (&mut p.car, b.car) {
                        c.pos -= a.car.map_or(d, |a| a.pos - n.pos);
                    }
                }
            }
            _ => {
                self.prev = self.me;
                self.error = Vec3::ZERO;
            }
        }
    }
}

pub fn receive(
    session: Option<ResMut<Session>>, time: Res<Time<Real>>, mut out: MessageWriter<GameMsg>, mut commands: Commands, settings: Res<Settings>,
    mut next: ResMut<NextState<Screen>>, mut notice: ResMut<Notice>, mut wish: ResMut<Wish>,
) {
    let Some(mut s) = session else { return };
    let s = &mut *s;
    let dt = time.delta();
    s.net.client.update(dt);
    let failed = s.net.transport.update(dt, &mut s.net.client).is_err();
    if failed || s.net.client.is_disconnected() {
        notice.0 = if s.id.is_some() { "Lost connection to the server.".into() } else { "Could not connect to the server.".into() };
        commands.remove_resource::<Session>();
        next.set(Screen::Menu);
        return;
    }
    if s.net.client.is_connected() && !s.hello {
        s.hello = true;
        s.auto = settings.autoloot;
        s.anyo = settings.look;
        s.send(ClientMsg::Hello { name: settings.name.clone(), look: settings.look, auto: settings.autoloot });
    }
    if s.hello && settings.is_changed() && s.id.is_some() && s.anyo != settings.look {
        s.anyo = settings.look;
        s.send(ClientMsg::Hello { name: settings.name.clone(), look: settings.look, auto: settings.autoloot });
    }
    if s.id.is_some() && s.klase != settings.klase {
        s.klase = settings.klase;
        s.send(ClientMsg::Klase(settings.klase));
    }
    if s.hello && settings.is_changed() && s.id.is_some() && s.auto != settings.autoloot {
        s.auto = settings.autoloot;
        s.send(ClientMsg::Auto(settings.autoloot));
    }
    if let Some(t) = &mut s.tick {
        *t += dt.as_secs_f32().min(0.1) * TICK_HZ as f32;
    }
    for ch in [CH_RELIABLE, CH_UNRELIABLE] {
        while let Some(b) = s.net.client.receive_message(ch) {
            let Some(m) = decode::<ServerMsg>(&b) else { continue };
            match &m {
                ServerMsg::Snapshot(_) => {
                    if let ServerMsg::Snapshot(x) = m {
                        s.snapshot(x);
                    }
                    continue;
                }
                ServerMsg::InRoom { name, code, host } => s.room = Some(InRoom { name: name.clone(), code: code.clone(), host: *host }),
                ServerMsg::Welcome { id, server } => {
                    s.id = Some(*id);
                    s.server = server.clone();
                }
                ServerMsg::Roster(l) => s.roster = l.iter().map(|p| (p.id, p.clone())).collect(),
                ServerMsg::Left(id) => {
                    s.remotes.remove(id);
                    s.roster.remove(id);
                }
                ServerMsg::Match { phase, alive, squads, seconds } => {
                    if matches!(phase, Phase::Lobby) && s.phase != *phase {
                        s.result = None;
                        s.bleed.clear();
                        s.helps.clear();
                        s.loot.clear();
                        s.cars.clear();
                        s.crates.clear();
                        s.drones.clear();
                        s.loot_rev += 1;
                        s.plane = None;
                    }
                    (s.phase, s.alive, s.squads, s.left) = (*phase, *alive, *squads, *seconds);
                }
                ServerMsg::Plane { from, dir, tick, cargo } => {
                    s.plane = Some((*from, *dir, *tick));
                    if !cargo {
                        (wish.yaw, wish.pitch) = ((-dir.x).atan2(-dir.z), -0.12);
                        s.crates.retain(|_, c| !c.open && !c.air);
                    }
                }
                ServerMsg::Crate { id, k } => {
                    s.crates.insert(*id, *k);
                }
                ServerMsg::Down { victim, secs, .. } => {
                    s.bleed.insert(*victim, *secs);
                    // ang nakadown ay hindi na makakabuhay ng iba
                    s.helps.retain(|_, h| h.0 != *victim);
                    if Some(*victim) == s.id {
                        wish.slot = 255;
                    }
                }
                ServerMsg::Up { id, .. } | ServerMsg::Kill { victim: id, .. } => {
                    // sariling katawan: kita ng camera ang pagbagsak
                    if matches!(m, ServerMsg::Kill { .. }) && Some(*id) == s.id && let Some(b) = s.me {
                        s.remotes.insert(*id, Remote { buf: VecDeque::new(), now: Some(View { pos: b.pos, yaw: b.yaw, pitch: 0.0, crouch: b.crouch, prone: b.prone, seat: None, weapon: b.weapon(), flags: 0, gear: b.vest.0 | b.helmet.0 << 2, blood: 0.0 }) });
                    }
                    s.bleed.remove(id);
                    s.helps.retain(|k, h| k != id && h.0 != *id);
                }
                ServerMsg::Help { id, by, tick } => {
                    if s.helps.get(id).is_none_or(|h| h.0 == *by || tick.is_some()) {
                        s.helps.remove(id);
                    }
                    if let Some(t) = tick {
                        s.helps.insert(*id, (*by, *t));
                    }
                }
                ServerMsg::Laban(l) => {
                    if l.bomb.user != s.laban.bomb.user || l.bomb.site != s.laban.bomb.site { s.hawak = s.now(); }
                    s.laban = *l;
                }
                ServerMsg::Balik { tick } => s.balik = Some(*tick),
                ServerMsg::Zone(z) => s.zone = *z,
                ServerMsg::Bomba(l) => s.bomba.clone_from(l),
                ServerMsg::Loot { add, del } => {
                    for d in del {
                        s.loot.remove(d);
                    }
                    s.loot.extend(add.iter().map(|l| (l.id, *l)));
                    s.loot_rev += 1;
                }
                ServerMsg::Result { place, of, kills } => s.result = Some((*place, *of, *kills)),
                ServerMsg::Spawned { id } if Some(*id) == s.id => {
                    // sa maliit na mapa: nakaharap agad sa gitna
                    if s.laban.laro == Laro::Salakay {
                        // sa pinakamalapit na pinaglalabanan; malalaman kapag dumating na ang puwesto
                        s.humarap = Some(Vec2::INFINITY);
                    } else if let Some(a) = crate::laro::arena(s) {
                        s.humarap = Some(a.mid);
                    }
                    (s.result, s.balik) = (None, None);
                    wish.slot = 255;
                }
                _ => {}
            }
            out.write(GameMsg::Net(m));
        }
    }
    if let (Some(to), Some(m)) = (s.humarap, s.me) {
        s.humarap = None;
        let here = Vec2::new(m.pos.x, m.pos.z);
        let to = if to.is_finite() { to } else { (0..LUGAR).filter(|k| s.laban.salakay.bukas(*k)).map(|k| Vec2::new(s.world.bandila[k].x, s.world.bandila[k].z)).min_by(|a, b| a.distance(here).total_cmp(&b.distance(here))).unwrap_or(here + Vec2::NEG_Y) };
        (wish.yaw, wish.pitch) = ((m.pos.x - to.x).atan2(m.pos.z - to.y), 0.0);
    }
    // interpolation ng iba
    let at = s.tick.unwrap_or(0.0) - INTERP;
    for r in s.remotes.values_mut() {
        while r.buf.len() > 2 && r.buf[1].0 <= at {
            r.buf.pop_front();
        }
        // matagal nang walang balita: malayo na siya sa atin
        if r.buf.back().is_some_and(|b| at - b.0 > 50.0) {
            r.buf.clear();
            r.now = None;
        }
        let Some((t0, a)) = r.buf.front().copied() else { continue };
        let (t1, b) = r.buf.get(1).copied().unwrap_or((t0, a));
        let f = if t1 > t0 { ((at - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { 0.0 };
        let turn = |x: i8, y: i8| {
            let (x, y) = (unpack_angle(x), unpack_angle(y));
            let d = y - x;
            x + (d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU) * f
        };
        // ang nakadown ay laging nakadapa; ang numero ng yuko ay dugo niya
        let stance = |p: &NetPlayer| if p.flags & F_DOWN != 0 { (1.0, 1.0) } else { unpack_stance(p.crouch) };
        let (sa, sb) = (stance(&a), stance(&b));
        r.now = Some(View {
            blood: if b.flags & F_DOWN != 0 { b.crouch as f32 / 100.0 } else { 0.0 },
            pos: unpack_pos(a.pos).lerp(unpack_pos(b.pos), f),
            yaw: turn(a.yaw, b.yaw),
            pitch: turn(a.pitch, b.pitch),
            crouch: sa.0 + (sb.0 - sa.0) * f,
            prone: sa.1 + (sb.1 - sa.1) * f,
            seat: b.seat,
            weapon: b.weapon,
            flags: if f > 0.5 { b.flags } else { a.flags },
            gear: b.gear,
        });
    }
    s.drones.retain(|_, d| {
        while d.buf.len() > 2 && d.buf[1].0 <= at {
            d.buf.pop_front();
        }
        let Some((t0, a)) = d.buf.front().copied() else { return false };
        let (t1, b) = d.buf.get(1).copied().unwrap_or((t0, a));
        // wala nang balita: sumabog o malayo na
        if at - t1 > 5.0 {
            return false;
        }
        let f = if t1 > t0 { ((at - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { 0.0 };
        d.now = crate::fpv::Kita { pos: unpack_pos(a.pos).lerp(unpack_pos(b.pos), f), rot: turn_of(&a).slerp(turn_of(&b), f), gas: (a.gas as f32 + (b.gas as f32 - a.gas as f32) * f) / 200.0, dead: b.dead };
        true
    });
    let mine = s.me.filter(|m| m.car.is_some()).and_then(|m| m.seat).map(|s| s.car);
    for (id, c) in &mut s.cars {
        while c.buf.len() > 2 && c.buf[1].0 <= at {
            c.buf.pop_front();
        }
        if Some(*id) == mine {
            continue;
        }
        let Some((t0, a)) = c.buf.front().copied() else { continue };
        let (t1, b) = c.buf.get(1).copied().unwrap_or((t0, a));
        let f = if t1 > t0 { ((at - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { 0.0 };
        c.now = mix_car(&a.car(), &b.car(), f);
    }
}

fn turn_of(d: &NetDrone) -> Quat {
    let [y, p, r] = d.turn.map(unpack_angle);
    Quat::from_euler(EulerRot::YXZ, y, p, r)
}

fn mix_car(a: &Car, b: &Car, f: f32) -> Car {
    let l = |x: f32, y: f32| x + (y - x) * f;
    let d = b.yaw - a.yaw;
    Car {
        kind: b.kind, pos: a.pos.lerp(b.pos, f), yaw: a.yaw + (d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU) * f, pitch: l(a.pitch, b.pitch), roll: l(a.roll, b.roll), taob: if (a.taob - b.taob).abs() < 1.5 { l(a.taob, b.taob) } else { b.taob }, gulong: 0.0, tayo: b.tayo, speed: l(a.speed, b.speed), steer: l(a.steer, b.steer), vy: l(a.vy, b.vy),
        brake: b.brake, rev: b.rev,
        turret: a.turret + { let d = b.turret - a.turret; d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU } * f, gun: l(a.gun, b.gun), tv: 0.0, gv: 0.0, lusot: b.lusot,
    }
}

/// Tanke: ang tinititigan sa gitna ng screen ang dapat tamaan. Nasa ibang lugar ang camera kaysa sa kanyon at bumabagsak ang bala,
/// kaya ang ipinapadala ay ang tinging kailangan ng kanyon, hindi ang sa camera.
fn asinta(s: &Session, car: &Car, cam: Vec3, yaw: f32, pitch: f32) -> (f32, f32) {
    let dir = look_dir(yaw, pitch);
    let mid = car.at(TORE.x, TORE.y, TORE.z);
    // lampas sa sariling tanke magsimula
    let skip = ((mid - cam).dot(dir) + 3.2).max(0.0);
    let from = cam + dir * skip;
    let id = s.me.and_then(|m| m.seat).map(|x| x.car);
    let wall = s.world.raycast(from, dir, 700.0, true).map_or(700.0, |h| h.t);
    let far = s.cars.iter().filter(|c| Some(*c.0) != id).filter_map(|c| c.1.now.ray(from, dir, wall)).fold(wall, f32::min);
    let to = from + dir * far;
    // sobrang lapit: direksyon lang ng tingin
    if (to - mid).with_y(0.0).length() < 7.0 { (yaw, pitch) } else { car.asinta(to) }
}

/// Patakbuhin ang sariling player kaagad, bago pa sumagot ang server.
pub fn predict(session: Option<ResMut<Session>>, time: Res<Time<Real>>, mut wish: ResMut<Wish>, mut out: MessageWriter<GameMsg>, mut eye: ResMut<Eye>, set: Res<Settings>, cam: Query<&GlobalTransform, With<crate::view::MainCam>>) {
    let Some(mut s) = session else { return };
    let s = &mut *s;
    let dt = time.delta_secs();
    let mut look = (wish.yaw + wish.shift.x, wish.pitch + wish.shift.y);
    if let (Some(car), Ok(c)) = (s.me.and_then(|m| m.car).filter(|c| c.kind.armor()), cam.single()) {
        look = asinta(s, &car, c.translation(), look.0, look.1);
    }
    s.acc = (s.acc + dt).min(0.2);
    s.dead_for = if s.me.is_some() { 0.0 } else { s.dead_for + dt };
    if s.me.is_none() {
        wish.slot = 255;
    }
    let mut sent = 0;
    while s.acc >= DT {
        s.acc -= DT;
        s.seq += 1;
        let i = Input {
            seq: s.seq,
            buttons: if s.laban.frozen(s.tick.unwrap_or(0.0)) && s.phase == Phase::Playing { wish.buttons & (btn::RELOAD | btn::CROUCH) } else { wish.buttons },
            slot: wish.slot,
            yaw: look.0,
            pitch: look.1,
            view_tick: s.tick.unwrap_or(0.0) - INTERP,
        };
        s.pending.push_back(i);
        while s.pending.len() > 120 {
            s.pending.pop_front();
        }
        if let Some(me) = &mut s.me {
            // pasahero: sumusunod sa sasakyang nakikita sa screen
            if let (Some(seat), None) = (me.seat, me.car)
                && let Some(c) = s.cars.get(&seat.car)
            {
                me.pos = c.now.seat(seat.seat);
                me.vel = c.now.vel();
            }
            s.prev = Some(*me);
            let mut ev = vec![];
            me.step(&i, &s.world, &mut ev);
            bump(me, s.cars.values().map(|c| &c.now), &s.world);
            bump_crates(me, s.crates.values(), s.tick.unwrap_or(0.0), &s.world);
            if me.slot == wish.slot {
                wish.slot = 255;
            }
            for e in ev {
                if let SimEvent::Give(x) = e {
                    wish.pitch = (wish.pitch + x).min(1.53);
                    wish.given += x;
                }
                out.write(GameMsg::Sim(e));
            }
        }
        sent += 1;
    }
    if sent > 0 && s.net.client.is_connected() {
        let n = s.pending.len();
        let recent: Vec<Input> = s.pending.iter().skip(n.saturating_sub(sent + 6)).copied().collect();
        s.net.client.send_message(CH_UNRELIABLE, encode(&ClientMsg::Inputs(recent)));
    }
    s.net.transport.send_packets(&mut s.net.client).ok();

    s.error *= (-14.0 * dt).exp();
    if let (Some(me), Some(prev)) = (&mut s.me, &mut s.prev)
        && let Some(seat) = me.seat
        && let Some(c) = s.cars.get_mut(&seat.car)
    {
        match (prev.car, me.car) {
            (Some(a), Some(b)) => {
                c.now = mix_car(&a, &b, s.acc / DT);
                c.now.pos += s.error;
            }
            (None, Some(b)) => c.now = b,
            _ => {
                let p = c.now.seat(seat.seat);
                (prev.pos, me.pos) = (p, p);
            }
        }
    }
    if let (Some(a), Some(b)) = (s.prev, s.me) {
        let f = s.acc / DT;
        eye.pos = a.eye().lerp(b.eye(), f) + s.error;
        eye.speed = if b.mode == Mode::Ride { 0.0 } else { Vec3::new(b.vel.x, 0.0, b.vel.z).length() };
        eye.grounded = b.grounded;
        // sariling katawan: kita lang habang bumabagsak o nakaparachute
        if let Some(id) = s.id {
            if matches!(b.mode, Mode::Fall | Mode::Chute) {
                let r = s.remotes.entry(id).or_default();
                r.now = Some(View { pos: a.pos.lerp(b.pos, f) + s.error, yaw: b.yaw, pitch: b.pitch, crouch: 0.0, prone: 0.0, seat: None, weapon: b.weapon(), flags: F_ALIVE | if b.mode == Mode::Fall { F_FALL } else { F_CHUTE }, gear: 0, blood: 0.0 });
            } else if b.car.is_some() {
                // driver: nakikita ang sarili mula sa likod ng sasakyan
                let gear = b.vest.0 | b.helmet.0 << 2;
                let r = s.remotes.entry(id).or_default();
                r.now = Some(View { pos: b.pos, yaw: b.yaw, pitch: 0.0, crouch: 1.0, prone: 0.0, seat: b.seat, weapon: b.weapon(), flags: F_ALIVE, gear, blood: 0.0 });
            } else if (set.third || b.mode == Mode::Ride || b.drone.is_some_and(|d| d.t > SUOT)) && matches!(b.mode, Mode::Walk | Mode::Ride) {
                // 3rd person: iguhit ang sariling katawan ayon sa hula ng client
                let f_ = |c: bool, bit: u16| if c { bit } else { 0 };
                let (help, blood) = (s.helping().is_some(), if b.down { s.hp as f32 / 100.0 } else { 0.0 });
                let r = s.remotes.entry(id).or_default();
                r.now = Some(View {
                    pos: a.pos.lerp(b.pos, f) + s.error, yaw: if b.drone.is_some() { b.yaw } else { wish.yaw + wish.shift.x }, pitch: if b.drone.is_some() { -0.15 } else { wish.pitch + wish.shift.y + b.punch[0] }, crouch: a.crouch + (b.crouch - a.crouch) * f, prone: a.prone + (b.prone - a.prone) * f, seat: b.seat, weapon: b.weapon(), gear: b.vest.0 | b.helmet.0 << 2,
                    flags: F_ALIVE | f_(!b.grounded, F_AIR) | f_(b.reload > 0.0, F_RELOAD) | f_(b.aim > 0.5 || b.streak > 0.3 || wish.buttons & btn::FIRE != 0, F_AIM) | f_(b.heal > 0.0, F_HEAL) | f_(b.sprint > 0.6, F_SPRINT) | f_(b.swimming(), F_SWIM) | f_(b.vault.is_some(), F_VAULT) | f_(b.wind > 0.0, F_COOK) | f_(b.down, F_DOWN) | f_(help, F_HELP) | f_(b.drone.is_some(), F_FPV),
                    blood,
                });
            } else if s.remotes.get(&id).is_some_and(|r| r.buf.is_empty()) {
                s.remotes.remove(&id);
            }
        }
    }
}


// ---------------------------------------------------------------- tanggapan: pagpili ng room

/// Nakakonekta sa server na maraming room pero wala pa sa laban.
#[derive(Resource, Default)]
pub struct Hall {
    s: Option<Session>,
    pub server: String,
    pub online: u16,
    pub rooms: Vec<RoomInfo>,
    /// Nakatanggap na ng listahan.
    pub open: bool,
    since: f32,
    ask: f32,
}
impl Hall {
    pub fn on(&self) -> bool {
        self.s.is_some()
    }
    pub fn dial(&mut self, s: Session) {
        *self = Hall { s: Some(s), ..Default::default() };
    }
    pub fn close(&mut self) {
        *self = Hall::default();
    }
    pub fn ask(&mut self, q: RoomReq) {
        if let Some(s) = &mut self.s {
            s.send(ClientMsg::Room(q));
        }
    }
}
/// Umalis sa room pero manatili sa server. Totoo kung may babalikang listahan.
pub fn leave_room(s: Session, hall: &mut Hall) -> bool {
    if s.room.is_none() {
        return false;
    }
    let Session { net, world, .. } = s;
    hall.dial(Session::over(net, world));
    hall.ask(RoomReq::Leave);
    true
}
pub fn hall(mut h: ResMut<Hall>, mut commands: Commands, time: Res<Time<Real>>, mut next: ResMut<NextState<Screen>>, mut notice: ResMut<Notice>, mut menu: ResMut<crate::menu::Menu>) {
    let h = &mut *h.bypass_change_detection();
    let Some(s) = &mut h.s else { return };
    let dt = time.delta();
    h.since += dt.as_secs_f32();
    h.ask -= dt.as_secs_f32();
    s.net.client.update(dt);
    let failed = s.net.transport.update(dt, &mut s.net.client).is_err();
    if failed || s.net.client.is_disconnected() || h.since > 9.0 && !h.open {
        notice.0 = if h.open { "Lost connection to the server.".into() } else { "Cannot reach the server. Is the address right, and is the UDP port open?".into() };
        *h = Hall::default();
        menu.back_to_address();
        return;
    }
    let mut inside = false;
    while let Some(b) = s.net.client.receive_message(CH_RELIABLE) {
        match decode::<ServerMsg>(&b) {
            Some(ServerMsg::Rooms { server, list, online }) => {
                (h.server, h.rooms, h.online, h.open) = (server, list, online, true);
                menu.show_rooms();
            }
            Some(ServerMsg::Denied(why)) => {
                notice.0 = why;
                menu.redraw();
            }
            Some(ServerMsg::InRoom { name, code, host }) => s.room = Some(InRoom { name, code, host }),
            // simula na ng laban: ang `receive` na ang tutuloy sa mga kasunod na mensahe
            Some(ServerMsg::Welcome { id, server }) => {
                (s.id, s.server) = (Some(id), server);
                inside = true;
                break;
            }
            _ => {}
        }
    }
    if h.open && h.ask <= 0.0 && !inside {
        h.ask = 2.5;
        s.send(ClientMsg::Room(RoomReq::List));
    }
    s.net.transport.send_packets(&mut s.net.client).ok();
    if inside && let Some(s) = h.s.take() {
        *h = Hall::default();
        notice.0.clear();
        menu.redraw();
        commands.insert_resource(s);
        next.set(Screen::Playing);
    }
}
