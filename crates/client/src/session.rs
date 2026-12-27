//! Koneksyon, client-side prediction at interpolation.
use crate::{Screen, settings::Settings};
use bevy::prelude::*;
use renet::RenetClient;
use renet_netcode::{ClientAuthentication, ConnectToken, NetcodeClientTransport};
use shared::net::*;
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
    pub weapon: WeaponId,
    pub flags: u8,
}

#[derive(Resource)]
pub struct Session {
    client: RenetClient,
    transport: NetcodeClientTransport,
    local: Option<Arc<AtomicBool>>,
    hello: bool,
    pub world: World_,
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
    pub frags: HashMap<u16, VecDeque<(f32, Vec3)>>,
    pub score: [u16; 2],
    pub goal: u16,
    pub left: u16,
    pub phase: Phase,
    pub dead_for: f32,
}
pub struct World_(pub shared::World);

/// Hiningi ng player sa frame na ito; pinupuno ng controls.
#[derive(Resource, Default)]
pub struct Wish {
    pub buttons: u16,
    pub slot: u8,
    pub yaw: f32,
    pub pitch: f32,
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
    Practice { bots: usize, skill: f32 },
    Direct(String),
    Ticket(String),
}

fn resolve(addr: &str) -> Option<SocketAddr> {
    let a = addr.trim();
    let full = if a.contains(':') { a.to_string() } else { format!("{a}:{DEFAULT_PORT}") };
    let list: Vec<_> = full.to_socket_addrs().ok()?.collect();
    list.iter().find(|a| a.is_ipv4()).or(list.first()).copied()
}

pub fn connect(join: Join) -> Result<Session, String> {
    let mut local = None;
    let unsecure = |server_addr| ClientAuthentication::Unsecure { protocol_id: PROTOCOL_ID, client_id: rand::random(), server_addr, user_data: None };
    let auth = match join {
        Join::Practice { bots, skill } => {
            let stop = Arc::new(AtomicBool::new(false));
            let (tx, rx) = std::sync::mpsc::channel();
            let cfg = game_server::Config { name: "Practice".into(), bind: ([127, 0, 0, 1], 0).into(), fill: bots, skill, ..Default::default() };
            let flag = stop.clone();
            std::thread::spawn(move || {
                if let Err(e) = game_server::run(cfg, flag, move |a| { tx.send(a).ok(); }) {
                    error!("practice server: {e}");
                }
            });
            let addr = rx.recv_timeout(std::time::Duration::from_secs(5)).map_err(|_| "Hindi masimulan ang practice server")?;
            local = Some(stop);
            unsecure(addr)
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
        transport, local, hello: false, world: World_(shared::World::bodega()), id: None, server: String::new(), roster: HashMap::new(), me: None,
        prev: None, pending: VecDeque::new(), seq: 0, acc: 0.0, error: Vec3::ZERO, corrections: 0, hp: 0, tick: None, last_snap: 0,
        remotes: HashMap::new(), frags: HashMap::new(), score: [0; 2], goal: 0, left: 0, phase: Phase::Playing, dead_for: 0.0,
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
    pub fn ping(&self) -> u32 {
        (self.client.rtt() * 1000.0) as u32
    }
    pub fn loss(&self) -> f64 {
        self.client.packet_loss()
    }
    pub fn team(&self) -> Team {
        self.id.and_then(|i| self.roster.get(&i)).map_or(Team::Alpha, |p| p.team)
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
        for p in s.players {
            let r = self.remotes.entry(p.id).or_default();
            // huwag i-interpolate ang pag-respawn
            if r.buf.back().is_some_and(|(_, o)| unpack_pos(o.pos).distance(unpack_pos(p.pos)) > 3.0) {
                r.buf.clear();
            }
            r.buf.push_back((t, p));
            while r.buf.len() > 40 {
                r.buf.pop_front();
            }
        }
        self.frags.retain(|id, _| s.frags.iter().any(|f| f.0 == *id));
        for (id, p) in s.frags {
            let b = self.frags.entry(id).or_default();
            b.push_back((t, unpack_pos(p)));
            while b.len() > 20 {
                b.pop_front();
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
                sim.step(i, &self.world.0, &mut sink);
                sink.clear();
            }
            sim
        });
        match (old, self.me) {
            (Some(a), Some(b)) => {
                let d = a.pos - b.pos;
                if d.length() > 0.005 {
                    self.corrections += 1;
                }
                self.error = if d.length() < 2.0 { self.error + d } else { Vec3::ZERO };
                if let Some(p) = &mut self.prev {
                    p.pos -= d;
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
        s.send(ClientMsg::Hello { name: settings.name.clone() });
    }
    if let Some(t) = &mut s.tick {
        *t += dt.as_secs_f32() * TICK_HZ as f32;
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
                ServerMsg::Match { score, goal, seconds_left, phase } => {
                    (s.score, s.goal, s.left, s.phase) = (*score, *goal, *seconds_left, *phase);
                }
                ServerMsg::Spawned { id } if Some(*id) == s.id => {
                    wish.yaw = if s.team() == Team::Alpha { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };
                    wish.pitch = 0.0;
                    wish.slot = 0;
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
            crouch: (a.crouch as f32 + (b.crouch as f32 - a.crouch as f32) * f) / 255.0,
            weapon: b.weapon,
            flags: if f > 0.5 { b.flags } else { a.flags },
        });
    }
}

/// Patakbuhin ang sariling player kaagad, bago pa sumagot ang server.
pub fn predict(session: Option<ResMut<Session>>, time: Res<Time<Real>>, mut wish: ResMut<Wish>, mut out: MessageWriter<GameMsg>, mut eye: ResMut<Eye>) {
    let Some(mut s) = session else { return };
    let s = &mut *s;
    let dt = time.delta_secs();
    s.acc = (s.acc + dt).min(0.2);
    s.dead_for = if s.me.is_some() { 0.0 } else { s.dead_for + dt };
    let mut sent = 0;
    while s.acc >= DT {
        s.acc -= DT;
        s.seq += 1;
        let i = Input {
            seq: s.seq,
            buttons: if s.phase == Phase::Playing { wish.buttons } else { 0 },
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
            s.prev = Some(*me);
            let mut ev = vec![];
            me.step(&i, &s.world.0, &mut ev);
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
    if let (Some(a), Some(b)) = (s.prev, s.me) {
        let f = s.acc / DT;
        eye.pos = a.eye().lerp(b.eye(), f) + s.error;
        eye.speed = Vec3::new(b.vel.x, 0.0, b.vel.z).length();
        eye.grounded = b.grounded;
    }
}
