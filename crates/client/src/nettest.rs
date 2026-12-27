//! `--nettest`: tunay na client at server sa magkabilang dulo ng sinasadyang masamang koneksyon. Walang window.
use crate::session::{Eye, GameMsg, Join, Notice, Session, Wish, connect, predict, receive};
use crate::{Screen, settings::Settings};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use rand::Rng;
use shared::net::*;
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
    app.insert_resource(connect(Join::Ticket(hex)).expect("ticket")).add_systems(Update, (receive, predict).chain());
    let start = Instant::now();
    let mut playing = false;
    while start.elapsed() < Duration::from_secs(100) {
        app.update();
        let Some(s) = app.world().get_resource::<Session>() else {
            println!("hindi nakapasok: {}", app.world().resource::<Notice>().0);
            return;
        };
        playing |= s.phase == Phase::Playing && s.left > 0 && s.goal > 0;
        if let (Phase::Ended(w), true) = (s.phase, playing) {
            println!("pumasok bilang {} sa {}; tapos ang match, panalo: {w:?}", s.name(s.id.unwrap_or(0)), s.server);
            return;
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}

pub fn run() {
    println!("{:<26}{:>9}{:>9}{:>13}{:>12}{:>16}{:>8}", "koneksyon", "ping", "loss", "corrections", "pinakamali", "srv/kita/putok", "kills");
    for (name, ms, jit, loss) in [("LAN", 0, 0, 0.0), ("100 ms, 2% loss", 48, 4, 0.02), ("200 ms, 5% loss", 95, 10, 0.05)] {
        let (tx, rx) = std::sync::mpsc::channel();
        let cfg = game_server::Config { bind: ([127, 0, 0, 1], 0).into(), fill: 10, skill: 0.0, goal: 9999, ..Default::default() };
        std::thread::spawn(move || game_server::run(cfg, Arc::new(AtomicBool::new(false)), move |a| { tx.send(a).ok(); }));
        let addr = proxy(rx.recv().unwrap(), ms, jit, loss);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin)).init_state::<Screen>().insert_resource(Settings::default()).init_resource::<Notice>().init_resource::<Wish>().init_resource::<Eye>().add_message::<GameMsg>();
        app.insert_resource(connect(Join::Direct(addr.to_string())).unwrap()).add_systems(Update, (receive, predict).chain());
        let start = Instant::now();
        let (mut worst, mut seen, mut shots, mut hits, mut kills, mut ping, mut lost) = (0f32, 0u32, 0, 0, 0, 0u32, 0f64);
        let mut last: Option<Vec3> = None;
        let mut frame = 0u32;
        while start.elapsed() < Duration::from_secs(75) {
            let t = Instant::now();
            frame += 1;
            // takbo, talon at tutok sa kalabang nakikita
            let aim = app.world().get_resource::<Session>().and_then(|s| {
                let me = s.me?;
                let live = s.remotes.iter().filter(|(id, _)| s.roster.get(id).is_some_and(|p| p.team != s.team())).filter_map(|(_, r)| r.now).filter(|v| v.flags & F_ALIVE != 0 && v.flags & F_SHIELD == 0);
                let p = live.map(|v| v.pos + Vec3::Y * 1.15).filter(|p| s.world.0.line_of_sight(me.eye(), *p)).min_by(|a, b| a.distance(me.pos).total_cmp(&b.distance(me.pos)));
                Some((me, p))
            });
            let mut w = app.world_mut().resource_mut::<Wish>();
            w.buttons = btn::FWD | if frame % 200 < 100 { btn::LEFT } else { btn::RIGHT } | if frame % 90 < 4 { btn::JUMP } else { 0 };
            match aim {
                Some((me, Some(p))) => {
                    let d = p - me.eye();
                    w.yaw = (-d.x).atan2(-d.z) - me.punch[1];
                    w.pitch = (d.y / d.length()).asin() - me.punch[0];
                    w.buttons = btn::FIRE | btn::CROUCH | if frame % 200 < 100 { btn::LEFT } else { btn::RIGHT };
                }
                _ => w.yaw += 0.012,
            }
            app.update();
            let msgs: Vec<_> = app.world_mut().resource_mut::<Messages<GameMsg>>().drain().collect();
            for m in msgs {
                match m {
                    GameMsg::Sim(SimEvent::Fire { origin, dir, .. }) => {
                        shots += 1;
                        // tumama ba ayon sa nakikita ng player?
                        if let Some(s) = app.world().get_resource::<Session>() {
                            let wall = s.world.0.raycast(origin, dir, 200.0, true).map_or(200.0, |h| h.t);
                            let see = s.remotes.iter().filter(|(id, _)| s.roster.get(id).is_some_and(|p| p.team != s.team())).filter_map(|(_, r)| r.now)
                                .filter(|v| v.flags & F_ALIVE != 0 && v.flags & F_SHIELD == 0)
                                .any(|v| hit_player(origin, dir, &Pose { pos: v.pos, yaw: v.yaw, crouch: v.crouch }).is_some_and(|h| h.0 < wall));
                            seen += see as u32;
                        }
                    }
                    GameMsg::Net(ServerMsg::Hit { killed, .. }) => { hits += 1; kills += killed as u32 }
                    GameMsg::Net(ServerMsg::Spawned { .. }) => last = None,
                    _ => {}
                }
            }
            let Some(s) = app.world().get_resource::<Session>() else { println!("{name}: naputol"); break };
            ping = ping.max(s.ping());
            lost = lost.max(s.loss());
            let eye = app.world().resource::<Eye>().pos;
            // talon ng camera na higit sa kayang galaw ng isang frame
            if let (Some(l), true) = (last, s.me.is_some()) {
                worst = worst.max((eye.distance(l) - 0.17).max(0.0));
            }
            last = s.me.map(|_| eye);
            std::thread::sleep(Duration::from_micros(16_600).saturating_sub(t.elapsed()));
        }
        let c = app.world().get_resource::<Session>().map_or(0, |s| s.corrections);
        println!("{name:<26}{:>6} ms{:>8.1}%{c:>13}{:>9.1} cm{:>16}{kills:>8}", ping, lost * 100.0, worst * 100.0, format!("{hits}/{seen}/{shots}"));
    }
}
