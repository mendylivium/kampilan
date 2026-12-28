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
}

/// Isang sasakyan ayon sa huling balita ng server, at kung nasaan ito sa frame na ito.
pub struct CarSeen {
    buf: VecDeque<(f32, NetCar)>,
    pub now: Car,
    pub paint: u8,
    pub hp: u8,
}

#[derive(Resource)]
pub struct Session {
    client: RenetClient,
    transport: NetcodeClientTransport,
    local: Option<Arc<AtomicBool>>,
    hello: bool,
    auto: bool,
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
    pub loot: HashMap<u16, Loot>,
    /// Nagbago ba ang mga gamit sa lupa mula noong huling tingin.
    pub loot_rev: u32,
    pub zone: Zone,
    plane: Option<(Vec3, Vec3, u32)>,
    pub alive: u8,
    pub squads: u8,
    pub left: u16,
    pub phase: Phase,
    /// (pwesto, ilan lahat, kills) kapag tapos na ang laban para sa iyo.
    pub result: Option<(u8, u8, u16)>,
    pub watch: Option<u8>,
    pub dead_for: f32,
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
    Practice { bots: usize, skill: f32, squad: usize, lobby: f32, sky: Option<Sky> },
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
        Join::Practice { bots, skill, squad, lobby, sky } => {
            let stop = Arc::new(AtomicBool::new(false));
            let (tx, rx) = std::sync::mpsc::channel();
            let cfg = game_server::Config { name: "Practice".into(), bind: ([127, 0, 0, 1], 0).into(), fill: bots, skill, squad, lobby, sky, ..Default::default() };
            let flag = stop.clone();
            std::thread::spawn(move || {
                if let Err(e) = game_server::run(cfg, flag, move |a| { tx.send(a).ok(); }) {
                    error!("practice server: {e}");
                }
            });
            let addr = rx.recv_timeout(std::time::Duration::from_secs(5)).map_err(|_| "Hindi masimulan ang practice server")?;
            local = Some(stop);
            // nasa iisang PC ang server: huwag maputol kahit ilang segundong nakahinto ang laro habang naglo-load
            let token = ConnectToken::generate(game_server::unix_now(), PROTOCOL_ID, 300, rand::random(), 120, vec![addr], None, &[0; 32]).map_err(|e| e.to_string())?;
            ClientAuthentication::Secure { connect_token: token }
        }
        Join::Direct(a) => unsecure(resolve(&a).ok_or("Hindi mahanap ang address")?),
        Join::Ticket(hex) => {
            let raw = api::from_hex(&hex).ok_or("Sira ang join token")?;
            ClientAuthentication::Secure { connect_token: ConnectToken::read(&mut raw.as_slice()).map_err(|e| e.to_string())? }
        }
    };
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    let transport = NetcodeClientTransport::new(game_server::unix_now(), auth, socket).map_err(|e| e.to_string())?;
    Ok(Session {
        client: RenetClient::new(game_server::connection_config()),
        transport, local, hello: false, auto: true, world, id: None, server: String::new(), roster: HashMap::new(), me: None,
        prev: None, pending: VecDeque::new(), seq: 0, acc: 0.0, error: Vec3::ZERO, corrections: 0, hp: 0, tick: None, last_snap: 0,
        remotes: HashMap::new(), frags: HashMap::new(), cars: HashMap::new(), loot: HashMap::new(), loot_rev: 0, zone: Zone { from: (Vec2::ZERO, 9999.0), to: (Vec2::ZERO, 9999.0), start: 0, end: 1, stage: 0, dps: 0.0 }, plane: None, alive: 0, squads: 0, left: 0, phase: Phase::Lobby, result: None, watch: None, dead_for: 0.0,
    })
}

impl Drop for Session {
    fn drop(&mut self) {
        self.transport.disconnect();
        if let Some(s) = &self.local {
            s.store(true, Ordering::Relaxed);
        }
    }
}

impl Session {
    pub fn send(&mut self, m: ClientMsg) {
        self.client.send_message(CH_RELIABLE, encode(&m));
    }
    /// Walang ulit kapag nawala; para sa boses.
    pub fn send_fast(&mut self, m: ClientMsg) {
        self.client.send_message(CH_UNRELIABLE, encode(&m));
    }
    pub fn ping(&self) -> u32 {
        (self.client.rtt() * 1000.0) as u32
    }
    pub fn loss(&self) -> f64 {
        self.client.packet_loss()
    }
    /// Tinatayang tick ng server ngayon.
    pub fn now(&self) -> f32 {
        self.tick.unwrap_or(0.0)
    }
    pub fn squad(&self) -> u8 {
        self.id.and_then(|i| self.roster.get(&i)).map_or(255, |p| p.squad)
    }
    pub fn mate(&self, id: u8) -> bool {
        Some(id) != self.id && self.roster.get(&id).is_some_and(|p| p.squad == self.squad())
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
    s.client.update(dt);
    let failed = s.transport.update(dt, &mut s.client).is_err();
    if failed || s.client.is_disconnected() {
        notice.0 = if s.id.is_some() { "Naputol ang koneksyon sa server.".into() } else { "Hindi makakonekta sa server.".into() };
        commands.remove_resource::<Session>();
        next.set(Screen::Menu);
        return;
    }
    if s.client.is_connected() && !s.hello {
        s.hello = true;
        s.auto = settings.autoloot;
        s.send(ClientMsg::Hello { name: settings.name.clone(), look: settings.look, auto: settings.autoloot });
    }
    if s.hello && settings.is_changed() && s.id.is_some() && s.auto != settings.autoloot {
        s.auto = settings.autoloot;
        s.send(ClientMsg::Auto(settings.autoloot));
    }
    if let Some(t) = &mut s.tick {
        *t += dt.as_secs_f32().min(0.1) * TICK_HZ as f32;
    }
    for ch in [CH_RELIABLE, CH_UNRELIABLE] {
        while let Some(b) = s.client.receive_message(ch) {
            let Some(m) = decode::<ServerMsg>(&b) else { continue };
            match &m {
                ServerMsg::Snapshot(_) => {
                    if let ServerMsg::Snapshot(x) = m {
                        s.snapshot(x);
                    }
                    continue;
                }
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
                        s.loot.clear();
                        s.cars.clear();
                        s.loot_rev += 1;
                        s.plane = None;
                    }
                    (s.phase, s.alive, s.squads, s.left) = (*phase, *alive, *squads, *seconds);
                }
                ServerMsg::Plane { from, dir, tick } => {
                    s.plane = Some((*from, *dir, *tick));
                    (wish.yaw, wish.pitch) = ((-dir.x).atan2(-dir.z), -0.12);
                }
                ServerMsg::Zone(z) => s.zone = *z,
                ServerMsg::Loot { add, del } => {
                    for d in del {
                        s.loot.remove(d);
                    }
                    s.loot.extend(add.iter().map(|l| (l.id, *l)));
                    s.loot_rev += 1;
                }
                ServerMsg::Result { place, of, kills } => s.result = Some((*place, *of, *kills)),
                ServerMsg::Spawned { id } if Some(*id) == s.id => {
                    s.result = None;
                    wish.slot = 255;
                }
                _ => {}
            }
            out.write(GameMsg::Net(m));
        }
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
        r.now = Some(View {
            pos: unpack_pos(a.pos).lerp(unpack_pos(b.pos), f),
            yaw: turn(a.yaw, b.yaw),
            pitch: turn(a.pitch, b.pitch),
            crouch: unpack_stance(a.crouch).0 + (unpack_stance(b.crouch).0 - unpack_stance(a.crouch).0) * f,
            prone: unpack_stance(a.crouch).1 + (unpack_stance(b.crouch).1 - unpack_stance(a.crouch).1) * f,
            seat: b.seat,
            weapon: b.weapon,
            flags: if f > 0.5 { b.flags } else { a.flags },
            gear: b.gear,
        });
    }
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

fn mix_car(a: &Car, b: &Car, f: f32) -> Car {
    let l = |x: f32, y: f32| x + (y - x) * f;
    let d = b.yaw - a.yaw;
    Car {
        kind: b.kind, pos: a.pos.lerp(b.pos, f), yaw: a.yaw + (d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU) * f, pitch: l(a.pitch, b.pitch), roll: l(a.roll, b.roll), speed: l(a.speed, b.speed), steer: l(a.steer, b.steer), vy: l(a.vy, b.vy),
        brake: b.brake, rev: b.rev,
    }
}

/// Patakbuhin ang sariling player kaagad, bago pa sumagot ang server.
pub fn predict(session: Option<ResMut<Session>>, time: Res<Time<Real>>, mut wish: ResMut<Wish>, mut out: MessageWriter<GameMsg>, mut eye: ResMut<Eye>) {
    let Some(mut s) = session else { return };
    let s = &mut *s;
    let dt = time.delta_secs();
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
            buttons: wish.buttons,
            slot: wish.slot,
            yaw: wish.yaw,
            pitch: wish.pitch,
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
            if me.slot == wish.slot {
                wish.slot = 255;
            }
            for e in ev {
                out.write(GameMsg::Sim(e));
            }
        }
        sent += 1;
    }
    if sent > 0 && s.client.is_connected() {
        let n = s.pending.len();
        let recent: Vec<Input> = s.pending.iter().skip(n.saturating_sub(sent + 6)).copied().collect();
        s.client.send_message(CH_UNRELIABLE, encode(&ClientMsg::Inputs(recent)));
    }
    s.transport.send_packets(&mut s.client).ok();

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
                r.now = Some(View { pos: a.pos.lerp(b.pos, f) + s.error, yaw: b.yaw, pitch: b.pitch, crouch: 0.0, prone: 0.0, seat: None, weapon: b.weapon(), flags: F_ALIVE | if b.mode == Mode::Fall { F_FALL } else { F_CHUTE }, gear: 0 });
            } else if b.car.is_some() {
                // driver: nakikita ang sarili mula sa likod ng sasakyan
                let gear = b.vest.0 | b.helmet.0 << 2;
                let r = s.remotes.entry(id).or_default();
                r.now = Some(View { pos: b.pos, yaw: b.yaw, pitch: 0.0, crouch: 1.0, prone: 0.0, seat: b.seat, weapon: b.weapon(), flags: F_ALIVE, gear });
            } else if s.remotes.get(&id).is_some_and(|r| r.buf.is_empty()) {
                s.remotes.remove(&id);
            }
        }
    }
}
