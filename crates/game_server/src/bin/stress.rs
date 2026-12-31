//! Pagsukat ng kakayahan ng server: maraming kunwaring player sa tunay na UDP, hati-hati sa mga room.
//!   stress 127.0.0.1:27100 --clients 200 --per-room 25 --bots 40 --secs 60
use game_server::{connection_config, unix_now};
use rand::Rng;
use renet::RenetClient;
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};
use shared::net::*;
use shared::*;
use std::net::{ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

struct Tao {
    c: RenetClient,
    t: NetcodeClientTransport,
    room: usize,
    host: bool,
    asked: f32,
    inside: bool,
    seq: u32,
    input: Input,
    snaps: u32,
    bytes: u64,
    up: u64,
    last: Option<Instant>,
    gaps: u32,
    tick: f32,
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |n: &str, d: usize| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)?.parse().ok()).unwrap_or(d);
    let addr = a.first().map_or("127.0.0.1:27100", |s| s).to_socket_addrs().expect("address").next().unwrap();
    let (n, per, bots, secs) = (opt("--clients", 100), opt("--per-room", 25).max(1), opt("--bots", 40), opt("--secs", 60));
    let mut rng = rand::rng();
    let mut all: Vec<Tao> = (0..n).map(|i| Tao {
        c: RenetClient::new(connection_config()),
        t: NetcodeClientTransport::new(unix_now(), ClientAuthentication::Unsecure { protocol_id: PROTOCOL_ID, client_id: rng.random(), server_addr: addr, user_data: None }, UdpSocket::bind("0.0.0.0:0").unwrap()).unwrap(),
        room: i / per, host: i % per == 0, asked: 0.0, inside: false, seq: 0, input: Input { slot: 255, ..Default::default() }, snaps: 0, bytes: 0, up: 0, last: None, gaps: 0, tick: 0.0,
    }).collect();
    let start = Instant::now();
    let mut next = Instant::now();
    let mut measure: Option<Instant> = None;
    let tag = rng.random_range(1000..9999);
    println!("{n} player, {} rooms, {per} tao at hanggang {bots} kasama ang bots bawat isa", n.div_ceil(per));
    loop {
        let now = Instant::now();
        if now < next {
            std::thread::sleep(next - now);
            continue;
        }
        next += Duration::from_secs_f32(DT);
        let since = start.elapsed().as_secs_f32();
        let going = measure.is_some();
        // hati-hati ang mga koneksyon sa mga thread para hindi ito ang maging makitid na daanan
        let each = all.len().div_ceil(std::thread::available_parallelism().map_or(2, |x| x.get()));
        std::thread::scope(|s| {
            for part in all.chunks_mut(each) {
                s.spawn(move || {
                    let mut rng = rand::rng();
                    for p in part {
                        let dt = Duration::from_secs_f32(DT);
                        p.c.update(dt);
                        if p.t.update(dt, &mut p.c).is_err() || p.c.is_disconnected() {
                            continue;
                        }
                        for ch in [CH_RELIABLE, CH_UNRELIABLE] {
                            while let Some(b) = p.c.receive_message(ch) {
                                p.bytes += b.len() as u64;
                                match decode::<ServerMsg>(&b) {
                                    Some(ServerMsg::Rooms { list, .. }) if !p.inside => {
                                        let name = format!("{tag}-{}", p.room);
                                        if p.host && p.asked == 0.0 {
                                            p.asked = since;
                                            let rules = Rules { name, private: false, squad: 1, max: 60, bots: bots as u8, skill: 40, sky: None, laro: Default::default(), arena: shared::ANY_MAP };
                                            p.c.send_message(CH_RELIABLE, encode(&ClientMsg::Room(RoomReq::Create { who: "Host".into(), rules })));
                                        } else if !p.host && let Some(r) = list.iter().find(|r| r.name == name) {
                                            p.c.send_message(CH_RELIABLE, encode(&ClientMsg::Room(RoomReq::Join { who: format!("Tao{}", p.room), id: r.id })));
                                        }
                                    }
                                    Some(ServerMsg::Welcome { .. }) => p.inside = true,
                                    Some(ServerMsg::Snapshot(s)) => {
                                        p.snaps += 1;
                                        p.tick = s.tick as f32;
                                        let t = Instant::now();
                                        if p.last.is_some_and(|l| t - l > Duration::from_millis(100)) { p.gaps += 1 }
                                        p.last = Some(t);
                                    }
                                    _ => {}
                                }
                            }
                        }
                        if !p.inside {
                            if since - p.asked.abs() > 1.0 && !p.host || p.host && p.asked == 0.0 && since > 0.5 {
                                if !p.host { p.asked = since }
                                p.c.send_message(CH_RELIABLE, encode(&ClientMsg::Room(RoomReq::List)));
                            }
                        } else {
                            // lakad, talon, tingin at putok
                            p.seq += 1;
                            if rng.random_bool(0.02) {
                                p.input.buttons = btn::FWD | if rng.random_bool(0.4) { btn::SPRINT } else { 0 } | if rng.random_bool(0.2) { btn::JUMP } else { 0 } | if rng.random_bool(0.3) { btn::FIRE } else { 0 };
                                p.input.yaw = rng.random_range(-3.1..3.1);
                            }
                            p.input.seq = p.seq;
                            p.input.view_tick = p.tick;
                            let m = encode(&ClientMsg::Inputs((p.seq.saturating_sub(5).max(1)..=p.seq).map(|seq| Input { seq, ..p.input }).collect()));
                            p.up += m.len() as u64;
                            p.c.send_message(CH_UNRELIABLE, m);
                        }
                        p.t.send_packets(&mut p.c).ok();
                    }
                });
            }
        });
        let inside = all.iter().filter(|p| p.inside).count();
        if !going && (inside == n || since > 40.0) {
            println!("{inside}/{n} nakapasok sa loob ng {since:.0} s; sinisimulan ang laban");
            for p in all.iter_mut().filter(|p| p.host) {
                p.c.send_message(CH_RELIABLE, encode(&ClientMsg::Room(RoomReq::Start)));
            }
            for p in &mut all { (p.snaps, p.bytes, p.up, p.gaps) = (0, 0, 0, 0) }
            measure = Some(Instant::now());
        }
        if let Some(m) = measure.filter(|m| m.elapsed().as_secs() >= secs as u64) {
            let t = m.elapsed().as_secs_f32();
            let live: Vec<&Tao> = all.iter().filter(|p| p.inside && !p.c.is_disconnected()).collect();
            let k = live.len().max(1) as f32;
            let sum = |f: fn(&Tao) -> f32| live.iter().map(|p| f(p)).sum::<f32>() / k;
            let mut rtt: Vec<f64> = live.iter().map(|p| p.c.rtt() * 1000.0).collect();
            rtt.sort_by(f64::total_cmp);
            println!("natirang konektado {}/{n}", live.len());
            println!("bawat player: {:.1} snapshot/s, pababa {:.1} KB/s, paakyat {:.1} KB/s, putol na higit 100 ms: {:.2} bawat minuto, loss {:.2}%", sum(|p| p.snaps as f32) / t, sum(|p| p.bytes as f32) / t / 1024.0, sum(|p| p.up as f32) / t / 1024.0, sum(|p| p.gaps as f32) / t * 60.0, live.iter().map(|p| p.c.packet_loss()).sum::<f64>() / k as f64 * 100.0);
            println!("ping: gitna {:.0} ms, 95% {:.0} ms", rtt.get(rtt.len() / 2).unwrap_or(&0.0), rtt.get(rtt.len() * 95 / 100).unwrap_or(&0.0));
            println!("buong server pababa: {:.1} Mbit/s", sum(|p| p.bytes as f32) * k / t * 8.0 / 1e6);
            return;
        }
    }
}
