//! `--nettest`: tunay na client at server sa magkabilang dulo ng sinasadyang masamang koneksyon. Walang window.
use crate::session::{Eye, GameMsg, Join, Notice, Session, Wish, connect, predict, receive};
use crate::demo::drive;
use crate::{Screen, settings::Settings};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use rand::Rng;
use shared::net::*;
use shared::World;
use shared::*;
use std::net::{SocketAddr, UdpSocket};
use std::sync::{Arc, atomic::AtomicBool};
use std::time::{Duration, Instant};

/// UDP proxy: `ms` na delay bawat direksyon, may jitter at packet loss.
fn proxy(server: SocketAddr, ms: u64, jitter: u64, loss: f64) -> SocketAddr {
    let front = UdpSocket::bind("127.0.0.1:0").unwrap();
    let back = UdpSocket::bind("127.0.0.1:0").unwrap();
    front.set_nonblocking(true).unwrap();
    back.set_nonblocking(true).unwrap();
    let addr = front.local_addr().unwrap();
    std::thread::spawn(move || {
        let mut client = None;
        let mut q: Vec<(Instant, bool, Vec<u8>)> = vec![];
        let mut buf = [0u8; 2048];
        let mut rng = rand::rng();
        loop {
            for up in [true, false] {
                while let Ok((n, from)) = if up { front.recv_from(&mut buf) } else { back.recv_from(&mut buf) } {
                    if up { client = Some(from) }
                    if !rng.random_bool(loss) {
                        q.push((Instant::now() + Duration::from_millis(ms + rng.random_range(0..=jitter)), up, buf[..n].to_vec()));
                    }
                }
            }
            let now = Instant::now();
            q.retain(|(t, up, b)| {
                if *t > now { return true }
                if *up { back.send_to(b, server).ok(); } else if let Some(c) = client { front.send_to(b, c).ok(); }
                false
            });
            std::thread::sleep(Duration::from_micros(500));
        }
    });
    addr
}

/// `--nettest-ticket HEX`: pumasok gamit ang join token ng master at maglaro hanggang matapos ang isang match.
pub fn ticket(hex: String) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin)).init_state::<Screen>().insert_resource(Settings::default()).init_resource::<Notice>().init_resource::<Wish>().init_resource::<Eye>().add_message::<GameMsg>();
    app.insert_resource(connect(Join::Ticket(hex), Arc::new(World::isla())).expect("ticket")).add_systems(Update, (receive, predict).chain());
    let start = Instant::now();
    let mut brain = None;
    let mut playing = false;
    while start.elapsed() < Duration::from_secs(900) {
        app.update();
        app.world_mut().resource_scope(|w, mut wish: Mut<Wish>| {
            if let Some(mut s) = w.get_resource_mut::<Session>() {
                drive(&mut s, &mut brain, &mut wish);
            }
        });
        let Some(s) = app.world().get_resource::<Session>() else {
            println!("hindi nakapasok: {}", app.world().resource::<Notice>().0);
            return;
        };
        playing |= s.phase == Phase::Playing;
        if let (Phase::Ended(w), true) = (s.phase, playing) {
            println!("pumasok bilang {} sa {}; tapos ang laban, panalo: {w:?}, resulta: {:?}", s.name(s.id.unwrap_or(0)), s.server, s.result);
            return;
        }
        if playing && s.me.is_none() && std::env::var("KMP_LEAVE").is_ok() {
            println!("natalo at umalis: {:?}", s.result);
            return;
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}

pub fn run() {
    println!("{:<26}{:>9}{:>9}{:>13}{:>12}{:>16}{:>8}", "koneksyon", "ping", "loss", "corrections", "pinakamali", "srv/kita/putok", "kills");
    for (name, ms, jit, loss) in [("LAN", 0, 0, 0.0), ("100 ms, 2% loss", 48, 4, 0.02), ("200 ms, 5% loss", 95, 10, 0.05)] {
        let (tx, rx) = std::sync::mpsc::channel();
        let cfg = game_server::Config { bind: ([127, 0, 0, 1], 0).into(), fill: 40, skill: 0.0, lobby: 2.0, ..Default::default() };
        std::thread::spawn(move || game_server::run(cfg, Arc::new(AtomicBool::new(false)), move |a| { tx.send(a).ok(); }));
        let addr = proxy(rx.recv().unwrap(), ms, jit, loss);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin)).init_state::<Screen>().insert_resource(Settings::default()).init_resource::<Notice>().init_resource::<Wish>().init_resource::<Eye>().add_message::<GameMsg>();
        app.insert_resource(connect(Join::Direct(addr.to_string()), Arc::new(World::isla())).unwrap()).add_systems(Update, (receive, predict).chain());
        let start = Instant::now();
        let (mut worst, mut seen, mut shots, mut hits, mut kills, mut ping, mut lost) = (0f32, 0u32, 0, 0, 0, 0u32, 0f64);
        let mut last: Option<Vec3> = None;
        let mut brain = None;
        let mut trace = 0;
        let mut air: Vec<(Bala, f32)> = vec![];
        let mut tick = Instant::now();
        while start.elapsed() < Duration::from_secs(180) {
            let t = Instant::now();
            app.world_mut().resource_scope(|w, mut wish: Mut<Wish>| {
                if let Some(mut s) = w.get_resource_mut::<Session>() {
                    drive(&mut s, &mut brain, &mut wish);
                }
            });
            app.update();
            let msgs: Vec<_> = app.world_mut().resource_mut::<Messages<GameMsg>>().drain().collect();
            for m in msgs {
                match m {
                    GameMsg::Sim(SimEvent::Fire { weapon, origin, dir, .. }) if !weapon.melee() && weapon.stats().blast.is_none() => {
                        shots += 1;
                        air.push((Bala::new(weapon, origin, dir), 0.0f32));
                    }
                    GameMsg::Net(ServerMsg::Hit { killed, .. }) => { hits += 1; kills += killed as u32 }
                    GameMsg::Net(ServerMsg::Spawned { .. }) => last = None,
                    _ => {}
                }
            }
            let Some(s) = app.world().get_resource::<Session>() else { println!("{name}: naputol"); break };
            // paliparin ang sariling mga bala sa mundong nakikita ng client, gaya ng ginagawa ng lipad.rs
            let dt = tick.elapsed().as_secs_f32();
            tick = Instant::now();
            air.retain_mut(|(b, acc)| {
                *acc += dt;
                while *acc >= DT {
                    *acc -= DT;
                    let (from, dir, len) = b.step();
                    let wall = s.world.raycast(from, dir, len, true).map_or(len, |h| h.t);
                    let hit = s.remotes.iter().filter(|(id, _)| !s.mate(**id) && Some(**id) != s.id).filter_map(|(_, r)| r.now).filter(|v| v.flags & F_ALIVE != 0)
                        .any(|v| hit_player(from, dir, &Pose { pos: v.pos, yaw: v.yaw, crouch: v.crouch, prone: v.prone, down: v.flags & shared::net::F_DOWN != 0, tail: 0.0 }).is_some_and(|h| h.0 < wall));
                    seen += hit as u32;
                    if hit || wall < len || b.spent() {
                        return false;
                    }
                }
                true
            });
            if std::env::var("KMP_TRACE").is_ok() && start.elapsed().as_millis() / 1000 != trace {
                trace = start.elapsed().as_millis() / 1000;
                println!("{trace:>4}s {:?} me {:?} hp {} buhay {} remotes {} loot {} watch {:?} tick {:.0}", s.phase, s.me.map(|m| (m.mode, m.pos.round(), m.weapon())), s.hp, s.alive, s.remotes.len(), s.loot.len(), s.watch, s.now());
            }
            ping = ping.max(s.ping());
            lost = lost.max(s.loss());
            let eye = app.world().resource::<Eye>().pos;
            // talon ng camera na higit sa kayang galaw ng isang frame
            if let (Some(l), true) = (last, s.me.is_some_and(|m| m.mode == Mode::Walk)) {
                worst = worst.max((eye.distance(l) - 0.17).max(0.0));
            }
            last = s.me.filter(|m| m.mode == Mode::Walk).map(|_| eye);
            std::thread::sleep(Duration::from_micros(16_600).saturating_sub(t.elapsed()));
        }
        let c = app.world().get_resource::<Session>().map_or(0, |s| s.corrections);
        println!("{name:<26}{:>6} ms{:>8.1}%{c:>13}{:>9.1} cm{:>16}{kills:>8}", ping, lost * 100.0, worst * 100.0, format!("{hits}/{seen}/{shots}"));
    }
}

/// `--nettest-ride`: driver at pasahero sa iisang jeep, bawat isa ay may 100 ms na ping at 2% loss.
pub fn ride() {
    let (tx, rx) = std::sync::mpsc::channel();
    let cfg = game_server::Config { bind: ([127, 0, 0, 1], 0).into(), fill: 14, skill: 0.0, lobby: 2.0, squad: 4, ..Default::default() };
    game_server::NEAR_CAR.store(true, std::sync::atomic::Ordering::Relaxed);
    game_server::GOD.store(true, std::sync::atomic::Ordering::Relaxed);
    std::thread::spawn(move || game_server::run(cfg, Arc::new(AtomicBool::new(false)), move |a| { tx.send(a).ok(); }));
    let addr = rx.recv().unwrap();
    let mut apps: Vec<App> = (0..2).map(|_| {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin)).init_state::<Screen>().insert_resource(Settings::default()).init_resource::<Notice>().init_resource::<Wish>().init_resource::<Eye>().add_message::<GameMsg>();
        app.insert_resource(connect(Join::Direct(proxy(addr, 48, 4, 0.02).to_string()), Arc::new(World::isla())).unwrap()).add_systems(Update, (receive, predict).chain());
        app
    }).collect();
    let start = Instant::now();
    let (mut go, mut far, mut top) = (None::<Instant>, [0f32; 2], 0f32);
    let mut jump = [(0f32, 0u32); 2];
    let mut last: [Option<Car>; 2] = [None; 2];
    let (mut voice, mut sent, mut revs, mut horns) = (0u32, 0u16, 0, 0);
    while start.elapsed() < Duration::from_secs(75) {
        let t = Instant::now();
        let since = go.map_or(0.0, |g| g.elapsed().as_secs_f32());
        for (k, app) in apps.iter_mut().enumerate() {
            app.world_mut().resource_scope(|w, mut wish: Mut<Wish>| {
                let Some(mut s) = w.get_resource_mut::<Session>() else { return };
                let Some(me) = s.me else { return };
                if s.phase == Phase::Lobby { return }
                if me.mode == Mode::Walk && go.is_none() {
                    if let Some((id, _)) = s.cars.iter().map(|c| (*c.0, c.1.now.pos.distance(me.pos))).min_by(|a, b| a.1.total_cmp(&b.1)) {
                        s.send(ClientMsg::Board(id));
                    }
                }
                wish.buttons = 0;
                if me.car.is_some() && since > 1.0 {
                    let x = since % 14.0;
                    wish.buttons = if x < 7.0 { btn::FWD } else if x < 9.0 { btn::FWD | btn::LEFT } else if x < 11.0 { btn::FWD | btn::RIGHT } else if x < 12.5 { btn::JUMP } else { btn::AIM };
                    if x > 5.0 && x < 5.2 { wish.buttons |= btn::FIRE }
                }
                if k == 0 && since > 1.0 && sent < 2000 {
                    sent += 1;
                    s.send_fast(ClientMsg::Voice { seq: sent, data: vec![7; 60] });
                }
            });
            app.update();
            let msgs: Vec<_> = app.world_mut().resource_mut::<Messages<GameMsg>>().drain().collect();
            if k == 1 {
                for m in msgs {
                    match m {
                        GameMsg::Net(ServerMsg::Voice { .. }) => voice += 1,
                        GameMsg::Net(ServerMsg::Rev { .. }) => revs += 1,
                        GameMsg::Net(ServerMsg::Horn { .. }) => horns += 1,
                        _ => {}
                    }
                }
            }
            let Some(s) = app.world().get_resource::<Session>() else { println!("naputol"); return };
            let car = s.me.and_then(|m| m.seat).and_then(|x| s.cars.get(&x.car)).map(|c| c.now);
            if let (Some(a), Some(b)) = (last[k], car) {
                // galaw na hindi maipapaliwanag ng bilis
                let d = (b.pos - a.pos).with_y(0.0).length() - a.speed.abs().max(b.speed.abs()) * 0.040;
                if d > jump[k].0 { jump[k].0 = d }
                jump[k].1 += (d > 0.10) as u32;
                far[k] += b.pos.distance(a.pos);
                top = top.max(b.speed);
            }
            last[k] = car;
        }
        if go.is_none() && last.iter().all(|c| c.is_some()) {
            go = Some(Instant::now());
        }
        std::thread::sleep(Duration::from_micros(16_600).saturating_sub(t.elapsed()));
    }
    println!("nakasakay {}; top {:.0} km/h", go.is_some(), top * 3.6);
    for (k, n) in ["driver", "pasahero"].iter().enumerate() {
        let c = apps[k].world().get_resource::<Session>().map_or(0, |s| s.corrections);
        println!("{n:<10} {:.0} m, pinakamalaking talon {:.0} cm, talon na higit 10 cm: {}, corrections {c}", far[k], jump[k].0 * 100.0, jump[k].1);
    }
    println!("boses: {voice}/{sent} dumating; bomba {revs}, busina {horns}");
}
