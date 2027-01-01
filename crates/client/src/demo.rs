//! `--demo FOLDER`: isang bot ang naglalaro sa totoong client at kumukuha ng screenshots. Pang-test; hindi ginagamit ng players.
//! `--photo FOLDER`: mga larawan ng isla at ng mga tauhan mula sa nakatakdang camera.
use crate::isla::{Isla, Kits};
use crate::rig::{Act, PoseIn};
use crate::session::{Join, Session, Wish, connect};
use crate::soldiers::{Dummy, spawn_soldier};
use crate::view::BigMap;
use crate::{Screen, assets::Library};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use game_server::bot::{Bot, Scene, Seen};
use game_server::nav::Nav;
use shared::*;

/// Nasa pagkuha ng larawan: huwag baguhin ang settings ng tunay na player.
#[derive(Resource)]
pub struct Still;
#[derive(Resource)]
pub struct Demo {
    pub dir: String,
    pub camera: Option<Transform>,
    pub board: bool,
    pub menu: bool,
    pub connect: Option<String>,
    step: usize,
    wait: f32,
    hot: u32,
    held: f32,
    brain: Brain,
    joined: bool,
}
impl Demo {
    pub fn new(dir: String, connect: Option<String>) -> Self {
        std::fs::create_dir_all(&dir).ok();
        Demo { dir, camera: None, board: false, menu: true, connect, step: 0, wait: 0.0, hot: 0, held: 0.0, brain: None, joined: false }
    }
}
pub type Brain = Option<Box<(Bot, Nav)>>;
/// Ang utak ng bot ang humahawak ng kontrol ng client na ito.
pub fn drive(s: &mut Session, brain: &mut Brain, wish: &mut Wish) {
    let w = s.world.clone();
    let brain = brain.get_or_insert_with(|| {
        let mut b = Bot::new(0.75);
        b.reset(&w, &mut rand::rng());
        if std::env::args().any(|a| a == "--demo") {
            b.drop_at(w.pois[0].1 + Vec3::new(12.0, 0.0, 22.0));
        }
        Box::new((b, Nav::new(&w)))
    });
    wish.buttons = 0;
    let Some(me) = s.me.filter(|_| s.phase != net::Phase::Lobby) else { return };
    let seen: Vec<Seen> = s.remotes.iter().filter(|(id, _)| Some(**id) != s.id).filter_map(|(id, r)| r.now.map(|v| (*id, v))).filter(|(_, v)| v.flags & net::F_ALIVE != 0)
        .map(|(id, v)| Seen { vel: Vec3::ZERO, id, bot: false, down: v.flags & net::F_DOWN != 0, squad: s.roster.get(&id).map_or(id, |p| p.squad), pos: v.pos, chest: v.pos + Vec3::Y * 1.25, walk: v.flags & (net::F_FALL | net::F_CHUTE) == 0 }).collect();
    // may dalang bomba o magde-defuse: diretso sa site
    let busy = s.laban.laro == Laro::Bomba && (s.laban.bomb.carrier == s.id || s.laban.bomb.site.is_some());
    let scene = Scene { others: if busy { &[] } else { &seen }, world: &w, smokes: &[], zone: s.zone, tick: s.now() };
    if rand::random::<f32>() < 0.06 {
        let loot: Vec<Loot> = s.loot.values().copied().collect();
        brain.0.shop(&me, loot.iter());
    }
    if let Some(a) = crate::laro::arena(s) {
        let l = s.laban;
        let near = |k: &usize| a.points[*k].distance(me.pos) + if l.points[*k].owner == Some(s.squad()) { 60.0 } else { 0.0 };
        brain.0.utos = Some(match l.laro {
            Laro::Abc => (a.points[(0..3).min_by(|x, y| near(x).total_cmp(&near(y))).unwrap()], 4.0, false),
            Laro::Bomba if l.bomb.site.is_some() => (net::unpack_pos(l.bomb.pos), if s.squad() == l.attack { 6.0 } else { 1.2 }, s.squad() != l.attack),
            Laro::Bomba => (a.sites[l.round as usize % 2], 1.6, l.bomb.carrier == s.id),
            _ => (a.points[(s.now() / 900.0) as usize % 3], 4.0, false),
        });
    }
    let i = brain.0.think(&me, s.id.unwrap_or(0), s.squad(), s.hp as f32, &scene, &mut brain.1, &mut rand::rng());
    (wish.buttons, wish.yaw, wish.pitch) = (i.buttons, i.yaw, i.pitch);
    if i.slot != 255 {
        wish.slot = i.slot;
    }
    if let Some(l) = brain.0.pick.take() {
        s.send(net::ClientMsg::Pick(l));
    }
}
type Cond = fn(&Session, &PlayerSim) -> bool;
/// Pangalan, kailan kukunan, gaano katagal dapat totoo, at hanggang kailan maghihintay.
const SHOTS: &[(&str, Cond, f32, f32)] = &[
    ("02_lobby", |s, m| s.phase == net::Phase::Lobby && m.mode == Mode::Walk, 1.5, 20.0),
    ("03_eroplano", |_, m| m.mode == Mode::Plane, 3.5, 40.0),
    ("04_bagsak", |_, m| m.mode == Mode::Fall, 2.6, 60.0),
    ("05_parachute", |_, m| m.mode == Mode::Chute, 1.6, 60.0),
    ("06_lupa", |_, m| m.mode == Mode::Walk, 1.5, 60.0),
    ("07_mapa", |_, m| m.mode == Mode::Walk, 0.3, 20.0),
    ("08_pulot", |s, m| m.mode == Mode::Walk && s.loot.values().any(|l| net::unpack_pos(l.pos).distance(m.pos) < 2.0), 0.05, 60.0),
    ("09_baril", |_, m| m.weapon().class() == 0 && m.reload == 0.0 && m.cooldown == 0.0, 0.8, 90.0),
    ("10_takbo", |_, m| m.weapon().class() == 0 && m.sprint > 0.95, 0.4, 60.0),
    ("11_reload", |_, m| m.reload > 0.4 && m.weapon().class() == 0 && m.reload < 0.62 * m.weapon().stats().reload, 0.0, 60.0),
    ("12_tutok", |_, m| m.aim > 0.95 && m.weapon().class() == 0, 0.1, 90.0),
    ("13_listahan", |_, _| true, 0.2, 9.0),
    ("14_nood", |s, _| s.me.is_none(), 4.0, 240.0),
    ("15_resulta", |s, _| matches!(s.phase, net::Phase::Ended(_)), 1.0, 700.0),
];

/// Invasion (KMP_LARO=1).
const SALAKAY: &[(&str, Cond, f32, f32)] = &[
    ("s1_simula", |s, _| s.phase == net::Phase::Playing, 1.5, 30.0),
    ("s2_mapa", |_, _| true, 0.2, 9.0),
    ("s3_bandila", |s, m| s.phase == net::Phase::Playing && s.world.bandila.iter().any(|b| b.distance(m.pos) < 26.0), 1.0, 90.0),
    ("s4_agaw", |s, _| s.laban.salakay.kandado.iter().any(|k| *k > 0), 3.0, 240.0),
    ("s5_patay", |s, _| s.me.is_none() && s.phase == net::Phase::Playing, 2.5, 200.0),
    ("s6_kuha", |s, _| s.laban.salakay.kuha > 0, 1.2, 500.0),
    ("s7_sektor", |s, _| s.laban.salakay.sektor > 0, 1.5, 500.0),
    ("s8_patay", |s, _| s.me.is_none() && s.phase == net::Phase::Playing, 2.5, 200.0),
    ("s9_lista", |_, _| true, 0.2, 9.0),
];
/// Kapareho, para sa maliliit na mapa (KMP_LARO=2..5).
const MALIIT: &[(&str, Cond, f32, f32)] = &[
    ("a_lobby", |s, m| s.phase == net::Phase::Lobby && m.mode == Mode::Walk, 0.6, 20.0),
    ("b_simula", |s, _| s.phase == net::Phase::Playing, 1.2, 20.0),
    ("c_laban", |s, m| s.phase == net::Phase::Playing && m.vel.length() > 3.0, 4.0, 20.0),
    ("d_mapa", |_, _| true, 0.2, 9.0),
    ("e_tutok", |_, m| m.streak > 0.2, 0.1, 40.0),
    ("f_agaw", |s, _| s.laban.points.iter().any(|p| p.owner.is_some()) || s.laban.bomb.user == s.id, 0.6, 60.0),
    ("g_bomba", |s, m| s.laban.bomb.site.is_some() && m.pos.distance(net::unpack_pos(s.laban.bomb.pos)) < 22.0, 0.4, 120.0),
    ("h_lista", |_, _| true, 0.2, 9.0),
    ("i_patay", |s, _| s.me.is_none() && s.phase == net::Phase::Playing, 1.2, 60.0),
    ("j_round", |s, _| s.laban.round > 1, 1.0, 90.0),
    ("k_tapos", |s, _| matches!(s.phase, net::Phase::Ended(_)), 1.2, 700.0),
];

pub fn run(
    mut d: ResMut<Demo>, time: Res<Time>, lib: Res<Library>, kits: Res<Kits>, isla: Res<Isla>, mut commands: Commands, mut wish: ResMut<Wish>, session: Option<ResMut<Session>>, mut next: ResMut<NextState<Screen>>, mut exit: MessageWriter<AppExit>, frames: Res<bevy::diagnostic::FrameCount>,
    mut cam: Query<&mut Camera, With<crate::view::MainCam>>, mut big: ResMut<BigMap>, mut notice: ResMut<crate::session::Notice>,
) {
    // nag-iisang CPU ang test machine: i-render lang ang mga frame na kukunan
    let ready = !lib.loading() && kits.ready();
    let on = d.hot > 0 || (d.step == 0 && ready && frames.0 > 60) || std::env::var("SMOOTH").is_ok();
    if let Ok(mut c) = cam.single_mut() {
        c.is_active = on;
    }
    let dt = time.delta_secs().min(0.2);
    let shot = |commands: &mut Commands, dir: &str, n: &str| {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{dir}/{n}.png")));
    };
    if d.step == 0 {
        d.hot += on as u32;
        if d.hot == 2 {
            // iguhit muli ang menu ngayong bukas na ang camera
            notice.set_changed();
        }
        if d.hot == 34 {
            shot(&mut commands, &d.dir, "01_menu");
        }
        if d.hot > 36 {
            d.hot = 0;
            d.step = 1;
            d.wait = 0.0;
        }
        return;
    }
    if !d.joined {
        d.wait += dt;
        if d.wait > 0.8 {
            let j = d.connect.clone().map_or(Join::Practice { bots: 40, skill: 0.4, squad: crate::knob("SQUAD", 1.0) as usize, lobby: 9.0, sky: None, laro: Laro::ALL[crate::knob("LARO", 0.0) as usize], arena: crate::knob("MAPA", 255.0) as u8 }, Join::Direct);
            commands.insert_resource(connect(j, isla.0.clone()).expect("connect"));
            next.set(Screen::Playing);
            d.menu = false;
            d.joined = true;
            d.wait = 0.0;
        }
        return;
    }
    let Some(mut s) = session else { return };
    let d = &mut *d;
    drive(&mut s, &mut d.brain, &mut wish);
    // huminto muna ang server habang iginuguhit ang larawan, dahil segundo ang bawat frame sa CPU
    game_server::PAUSE.store(d.hot > 0, std::sync::atomic::Ordering::Relaxed);
    let i = d.step - 1;
    let small = !s.royale();
    let invasion = s.laban.laro == Laro::Salakay;
    let Some(&(name, cond, hold, limit)) = (if invasion { SALAKAY } else if small { MALIIT } else { SHOTS }).get(i) else {
        d.wait += dt;
        if d.wait > 2.0 {
            println!("demo tapos: corrections {} ping {} ms", s.corrections, s.ping());
            exit.write(AppExit::Success);
        }
        return;
    };
    game_server::GOD.store(if invasion { i < 4 } else if small { i < 7 } else { i < 12 }, std::sync::atomic::Ordering::Relaxed);
    let me = s.me.unwrap_or(PlayerSim::spawn(Vec3::ZERO, Vec3::ZERO, Mode::Walk));
    let ok = cond(&s, &me);
    d.wait += dt;
    d.held = if ok || d.hot > 0 { d.held + dt } else { 0.0 };
    d.board = matches!(name, "13_listahan" | "h_lista" | "s9_lista");
    big.0 = matches!(name, "07_mapa" | "d_mapa" | "s2_mapa") && d.hot > 0;
    if (d.held > hold && ok) || d.hot > 0 {
        d.hot += 1;
        game_server::PAUSE.store(true, std::sync::atomic::Ordering::Relaxed);
        if d.hot == 4 {
            shot(&mut commands, &d.dir, name);
            println!("{name}: pos {:.0} baril {:?} buhay {}", me.pos, me.weapon(), s.alive);
        }
        if d.hot > 5 {
            (d.hot, d.held, d.wait) = (0, 0.0, 0.0);
            d.step += 1;
        }
    } else if d.wait > limit {
        println!("{name}: hindi nangyari");
        (d.held, d.wait) = (0.0, 0.0);
        d.step += 1;
    }
}

/// `--demo-ride FOLDER`: sumakay sa jeep, bomba, takbo, preno, pasahero, dapa at tawid sa totoong laban.
#[derive(Resource, Default)]
pub struct Trip {
    i: usize,
    t: f32,
    hot: u32,
    /// `--demo-armas`: scope, rocket at mortar sa halip na mga sasakyan.
    pub armas: bool,
    /// `--demo-tanke`: tanke, sabog, ragdoll at wasak na jeep.
    pub tanke: bool,
    pub wasak: bool,
    pub lipad: bool,
    /// `--demo-galaw`: granada, talon, benda, at upuan ng pasahero.
    pub galaw: bool,
    burst: u32,
    pub third: bool,
}
enum Do {
    Give(WeaponId),
    Nothing,
    Board,
    Leave,
    Shift(u8),
    Eksena(u8),
    /// Bigyan ng drone, at isuot o hubarin ang goggles.
    Drone,
    Lipad(bool),
    /// Benda at granada; 3rd person o sariling mata; gumamit ng benda.
    Gamit,
    Likod(bool),
    Gamot,
    Sandata(u8),
}
/// Pangalan ng larawan (o wala), tagal, pindot, tingin (kaugnay ng sasakyan), at gagawin sa simula.
const TRIP: &[(&str, f32, u16, (f32, f32), Do)] = &[
    ("r1_sakay", 1.0, 0, (9.0, -0.12), Do::Nothing),
    ("", 0.8, 0, (0.5, -0.1), Do::Board),
    ("r2_bomba", 0.45, btn::AIM, (0.55, -0.12), Do::Nothing),
    ("", 1.3, 0, (0.0, -0.1), Do::Nothing),
    ("r3_arangkada", 2.2, btn::FWD, (0.6, -0.14), Do::Nothing),
    ("r4_takbo", 3.5, btn::FWD, (0.0, -0.10), Do::Nothing),
    ("", 2.5, btn::JUMP, (0.0, -0.1), Do::Nothing),
    ("r5_pasahero", 1.0, 0, (0.1, -0.05), Do::Shift(1)),
    ("r5b_sabit", 1.0, 0, (0.45, -0.12), Do::Shift(8)),
    ("", 0.8, 0, (0.0, 0.0), Do::Leave),
    ("r6_dapa", 1.4, btn::PRONE, (1.0, -0.02), Do::Nothing),
];
const TANKE: &[(&str, f32, u16, (f32, f32), Do)] = &[
    ("", 0.8, 0, (0.0, 0.0), Do::Board),
    ("t1_tanke", 1.4, 0, (0.75, -0.10), Do::Nothing),
    ("t1b_gunner", 0.9, 0, (0.35, -0.06), Do::Shift(1)),
    ("t1c_gunner", 0.8, btn::FIRE, (0.35, -0.06), Do::Nothing),
    ("t1d_gunner", 0.6, btn::FIRE | btn::AIM, (0.35, -0.06), Do::Nothing),
    ("t1e_pasahero", 0.8, 0, (0.0, -0.2), Do::Shift(2)),
    ("", 0.6, 0, (0.0, -0.045), Do::Shift(0)),
    ("t1f_uod", 1.6, btn::FWD, (2.2, -0.12), Do::Nothing),
    ("t1g_scope", 1.5, btn::AIM, (0.0, -0.030), Do::Nothing),
    ("t1h_scope", 0.10, btn::AIM | btn::FIRE, (0.0, -0.030), Do::Nothing),
    ("", 4.4, 0, (0.0, -0.045), Do::Nothing),
    ("t2_putok", 0.05, btn::FIRE, (0.0, -0.045), Do::Nothing),
    ("t3_sabog", 0.25, 0, (0.0, -0.045), Do::Nothing),
    ("t4_talsik", 0.35, 0, (0.0, -0.045), Do::Nothing),
    ("t5_wasak", 2.6, 0, (0.0, -0.045), Do::Nothing),
    ("t6_takbo", 2.2, btn::FWD, (0.35, -0.08), Do::Nothing),
];
/// `--demo-drone`: goggles, lipad, mahinang signal, at pagsabog.
const LIPAD: &[(&str, f32, u16, (f32, f32), Do)] = &[
    ("", 0.7, 0, (0.4, -0.05), Do::Drone),
    ("l1_suot", 0.80, 0, (0.4, -0.05), Do::Lipad(true)),
    ("l2_bukas", 0.80, 0, (0.4, -0.05), Do::Nothing),
    ("", 1.8, btn::JUMP, (0.4, -0.10), Do::Nothing),
    ("l3_lipad", 1.6, btn::FWD | btn::LEFT, (0.8, -0.14), Do::Nothing),
    ("", 3.0, btn::FWD | btn::SPRINT, (0.9, 0.04), Do::Nothing),
    ("l4_malayo", 5.0, btn::FWD | btn::SPRINT, (0.9, -0.02), Do::Nothing),
    ("l5_bagsak", 0.9, btn::FWD, (0.9, -0.9), Do::Lipad(false)),
    ("", 1.2, 0, (0.4, -0.05), Do::Nothing),
    ("l6_hubad", 0.2, 0, (0.4, -0.05), Do::Nothing),
    ("", 2.6, 0, (0.4, -0.05), Do::Lipad(true)),
    ("", 0.9, btn::JUMP, (0.4, -0.10), Do::Nothing),
    ("l7_sabog", 0.06, btn::FIRE, (0.4, -0.10), Do::Nothing),
    ("", 1.6, 0, (0.4, -0.05), Do::Nothing),
    ("l8_tapos", 0.3, 0, (0.4, 0.05), Do::Nothing),
];
/// `--demo-wasak`: jeep laban sa puno at kubo, nagliliyab na kubo, at tankeng sumasabog. Ang 8.0 ay tingin na pinili ng server.
const WASAK: &[(&str, f32, u16, (f32, f32), Do)] = &[
    ("", 1.0, 0, (8.0, -0.05), Do::Eksena(5)),
    ("", 0.8, 0, (8.0, -0.05), Do::Board),
    ("w1_puno", 2.55, btn::FWD, (0.35, -0.06), Do::Nothing),
    ("w2_tumba", 0.5, btn::FWD, (0.35, -0.04), Do::Nothing),
    ("w3_bagsak", 1.7, btn::JUMP, (2.6, -0.10), Do::Nothing),
    ("", 1.0, 0, (8.0, -0.05), Do::Eksena(7)),
    ("", 0.8, 0, (8.0, -0.05), Do::Board),
    ("w3a_poste", 2.55, btn::FWD, (0.35, 0.02), Do::Nothing),
    ("w3b_poste", 0.6, btn::FWD, (0.35, 0.02), Do::Nothing),
    ("w3c_poste", 1.9, btn::JUMP, (2.6, -0.06), Do::Nothing),
    ("", 1.0, 0, (8.0, -0.05), Do::Eksena(2)),
    ("", 0.8, 0, (8.0, -0.05), Do::Board),
    ("w4_kubo", 2.35, btn::FWD, (0.35, -0.08), Do::Nothing),
    ("w5_guho", 0.5, btn::FWD, (0.35, -0.08), Do::Nothing),
    ("w6_labi", 1.8, btn::JUMP, (2.7, -0.12), Do::Nothing),
    ("w7_liyab", 5.0, 0, (8.0, 0.06), Do::Eksena(3)),
    ("w8_uling", 6.0, 0, (8.0, 0.06), Do::Nothing),
    ("w9_abo", 6.8, 0, (8.0, 0.02), Do::Nothing),
    ("wa_tanke", 1.2, 0, (8.0, 0.05), Do::Eksena(4)),
    ("wb_sabog", 0.18, 0, (8.0, 0.12), Do::Eksena(6)),
    ("wc_tore", 0.35, 0, (8.0, 0.20), Do::Nothing),
    ("wd_lipad", 0.5, 0, (8.0, 0.20), Do::Nothing),
    ("we_bagsak", 2.2, 0, (8.0, 0.04), Do::Nothing),
];
const GALAW: &[(&str, f32, u16, (f32, f32), Do)] = &[
    ("", 0.8, 0, (1.9, 0.0), Do::Give(WeaponId::Ar4)),
    ("", 1.0, 0, (9.0, -0.05), Do::Board),
    ("gb_pasahero", 1.2, 0, (0.4, -0.10), Do::Shift(1)),
    ("gc_tutok", 0.8, btn::AIM, (0.4, -0.05), Do::Nothing),
    ("gd_lipat", 0.9, 0, (0.4, -0.05), Do::Nothing),
    ("", 0.8, 0, (0.0, 0.0), Do::Leave),
    ("", 0.8, 0, (1.9, 0.0), Do::Give(WeaponId::Ar4)),
    ("", 0.3, 0, (1.9, 0.0), Do::Gamit),
    ("", 0.8, 0, (1.9, 0.20), Do::Sandata(4)),
    ("g1_guhit", 0.9, btn::FIRE, (1.9, 0.20), Do::Nothing),
    ("g2_talon", 0.18, btn::FIRE | btn::JUMP, (1.9, 0.20), Do::Nothing),
    ("g3_bitaw", 0.10, 0, (1.9, 0.20), Do::Nothing),
    ("", 1.6, 0, (1.9, 0.20), Do::Likod(false)),
    ("g4_mata", 0.9, btn::FIRE, (1.9, 0.12), Do::Nothing),
    ("", 1.2, 0, (1.9, 0.12), Do::Sandata(0)),
    ("g5_benda", 1.6, 0, (1.9, -0.05), Do::Gamot),
    ("", 1.8, 0, (1.9, -0.05), Do::Likod(true)),
    ("g6_benda", 1.2, 0, (1.9, -0.05), Do::Gamot),
    ("", 2.2, 0, (1.9, -0.05), Do::Nothing),
    ("g7_kanan", 0.7, btn::RIGHT, (1.9, -0.05), Do::Nothing),
    ("g8_takbo", 0.9, btn::FWD | btn::SPRINT, (1.9, -0.05), Do::Nothing),
    ("g9_ere", 0.35, btn::FWD | btn::JUMP, (1.9, -0.05), Do::Nothing),
    ("ga_pihit", 1.2, 0, (0.3, -0.05), Do::Nothing),
];
const ARMAS: &[(&str, f32, u16, (f32, f32), Do)] = &[
    ("", 1.6, 0, (1.9, -0.02), Do::Give(WeaponId::Lr7)),
    ("s1_scope", 1.0, btn::AIM, (1.9, 0.0), Do::Nothing),
    ("s2_bala", 0.05, btn::AIM | btn::FIRE, (1.9, 0.0), Do::Nothing),
    ("", 1.6, 0, (1.9, 0.0), Do::Give(WeaponId::Rk7)),
    ("s3_recoil", 0.7, btn::FIRE, (1.9, 0.02), Do::Nothing),
    ("", 1.6, 0, (1.9, 0.03), Do::Give(WeaponId::Rpg)),
    ("s4_rpg", 0.9, 0, (1.9, 0.03), Do::Nothing),
    ("s5_rpg_tutok", 1.0, btn::AIM, (1.9, 0.03), Do::Nothing),
    ("s6_rocket", 0.22, btn::AIM | btn::FIRE, (1.9, 0.03), Do::Nothing),
    ("s7_karga", 1.6, 0, (1.9, 0.03), Do::Nothing),
    ("", 1.6, 0, (1.9, -0.2), Do::Give(WeaponId::Mortar)),
    ("s8_mortar", 1.6, btn::AIM, (1.9, -0.30), Do::Nothing),
    ("s9_mortar_putok", 0.12, btn::AIM | btn::FIRE, (1.9, -0.30), Do::Nothing),
];
#[allow(clippy::too_many_arguments)]
pub fn trip(
    mut ayos: (ResMut<crate::settings::Settings>, ResMut<crate::menu::Menu>), mut out: MessageWriter<crate::session::GameMsg>,
    mut d: ResMut<Demo>, mut p: ResMut<Trip>, bodies: Query<&crate::cars::CarBody>, mut notice: ResMut<crate::session::Notice>, time: Res<Time>, lib: Res<Library>, kits: Res<Kits>, isla: Res<Isla>, mut commands: Commands, mut wish: ResMut<Wish>, session: Option<ResMut<Session>>, mut next: ResMut<NextState<Screen>>, mut exit: MessageWriter<AppExit>, mut cam: Query<&mut Camera, With<crate::view::MainCam>>,
) {
    if let Ok(mut c) = cam.single_mut() {
        c.is_active = p.hot > 0;
    }
    if !d.joined && !lib.loading() && kits.ready() && d.step < 26 {
        // muna: ang pahina ng Settings
        if let Ok(mut c) = cam.single_mut() {
            c.is_active = true;
        }
        d.step += 1;
        if d.step == 4 {
            ayos.1.page = crate::menu::Page::Settings;
            notice.set_changed();
        }
        if d.step == 23 {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/r0_settings.png", d.dir)));
        }
        return;
    }
    if !d.joined {
        d.menu = d.step < 26;
        if !lib.loading() && kits.ready() {
            game_server::NEAR_CAR.store(!p.tanke, std::sync::atomic::Ordering::Relaxed);
            game_server::TANGHAL.store(p.tanke, std::sync::atomic::Ordering::Relaxed);
            game_server::GOD.store(true, std::sync::atomic::Ordering::Relaxed);
            commands.insert_resource(connect(Join::Practice { bots: 8, skill: 0.0, squad: 1, lobby: 5.0, sky: Some(net::Sky::Araw), laro: Laro::Royale, arena: ANY_MAP }, isla.0.clone()).expect("connect"));
            next.set(Screen::Playing);
            d.joined = true;
        }
        return;
    }
    let Some(mut s) = session else { return };
    let Some(me) = s.me.filter(|_| s.phase != net::Phase::Lobby) else { return };
    let list = if p.galaw { GALAW } else if p.lipad { LIPAD } else if p.wasak { WASAK } else if p.tanke { TANKE } else if p.armas { ARMAS } else { TRIP };
    let Some((name, long, press, look, what)) = list.get(p.i) else {
        p.t += time.delta_secs();
        if p.t > 2.0 {
            exit.write(AppExit::Success);
        }
        return;
    };
    let near = s.cars.iter().filter(|c| !p.tanke || c.1.now.kind.uod()).min_by(|a, b| a.1.now.pos.distance(me.pos).total_cmp(&b.1.now.pos.distance(me.pos))).map(|c| (*c.0, c.1.now));
    let Some((id, car)) = near else { return };
    if p.t == 0.0 {
        match what {
            Do::Board => {
                s.send(net::ClientMsg::Board(id));
            }
            Do::Leave => s.send(net::ClientMsg::Board(255)),
            Do::Shift(k) => s.send(net::ClientMsg::Shift(*k)),
            Do::Give(w) => game_server::GIFT.store(WeaponId::ALL.iter().position(|x| x == w).unwrap_or(0) as u8, std::sync::atomic::Ordering::Relaxed),
            Do::Drone => game_server::GIFT.store(99, std::sync::atomic::Ordering::Relaxed),
            Do::Lipad(on) => s.send(net::ClientMsg::Fly(*on)),
            Do::Eksena(n) => game_server::EKSENA.store(*n, std::sync::atomic::Ordering::Relaxed),
            Do::Gamit => game_server::GIFT.store(98, std::sync::atomic::Ordering::Relaxed),
            Do::Likod(on) => ayos.0.third = *on,
            Do::Gamot => wish.slot = 10,
            Do::Sandata(k) => wish.slot = *k,
            Do::Nothing => {}
        }
    }
    {
        // walang console sa Windows, kaya sa file isinusulat
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}/log.txt", d.dir)) {
            writeln!(f, "{} t {:.2} hot {} {:?} {:?} sasakyan #{id} {:?} layo {:.1} hp {} tick {:.0} ping {} soot {:?} rev {:?}", p.i, p.t, p.hot, me.mode, me.seat, car.kind, car.pos.distance(me.pos), s.cars[&id].hp, s.now(), s.ping(), bodies.iter().map(|b| b.soot).fold(0.0, f32::max), me.car.map(|c| c.rev)).ok();
        }
    }
    wish.buttons = *press;
    wish.pitch = look.1;
    // 3rd person: sa hilera ng sasakyan ang tingin, para may lugar ang camera
    let turn = if p.armas && p.third { 1.35 } else { 0.0 };
    wish.yaw = if look.0 == 8.0 { f32::from_bits(game_server::TINGIN.load(std::sync::atomic::Ordering::Relaxed)) } else if look.0 > 5.0 { let t = car.pos - me.pos; (-t.x).atan2(-t.z) } else { car.yaw + look.0 + turn };
    // kunwaring putukan sa paligid, para makita ang mga marka sa mapa at compass
    if *name == "r3_arangkada" || *name == "r5_pasahero" {
        for (k, (x, z, w)) in [(60.0, -90.0, WeaponId::Ar4), (-150.0, 30.0, WeaponId::Lr7), (20.0, 120.0, WeaponId::Rk7), (260.0, 60.0, WeaponId::K30)].into_iter().enumerate() {
            let origin = me.pos + Vec3::new(x, 1.4, z);
            out.write(crate::session::GameMsg::Net(net::ServerMsg::Shot { id: 200 + k as u8, weapon: w, origin, dir: (me.pos + Vec3::new(3.0, 2.0, 3.0) - origin).normalize(), flesh: false }));
        }
        if p.t == 0.0 {
            out.write(crate::session::GameMsg::Net(net::ServerMsg::Kill { killer: None, victim: 250, cause: net::Cause::Zone, head: false, at: me.pos + Vec3::new(-60.0, 0.0, -50.0) }));
        }
    }
    // KMP_KURAP=N: sunod-sunod na larawan ng parehong tanawin, para hanapin ang pagkurap
    let burst = crate::knob("KURAP", 0.0) as u32;
    if burst > 0 && p.i == 1 {
        if let Ok(mut c) = cam.single_mut() {
            c.is_active = true;
        }
        let left = crate::ganda::compiling();
        if left == 0 {
            p.burst += 1;
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/k{:03}.png", d.dir, p.burst)));
        }
        println!("kurap {} natitira {left}", p.burst);
        if p.burst < burst {
            return;
        }
        exit.write(AppExit::Success);
        return;
    }
    p.t += time.delta_secs().min(0.1);
    if matches!(*name, "w1_puno" | "w3a_poste" | "w4_kubo") {
        // hintayin ang mismong bangga
        let n = (0..isla.0.marupok.len() as u16).filter(|i| isla.0.is_gone(*i)).count() as u32;
        if p.burst == 0 { p.burst = n + 1; }
        if n < p.burst && p.t < 9.0 { p.t = p.t.min(8.0).max(0.1); return; }
        if p.t < 20.0 { p.t = 20.0; return; }
        if p.t < 20.0 + if *name != "w4_kubo" { 0.45 } else { 0.16 } { return; }
    } else {
        p.burst = 0;
    }
    if p.t < *long {
        return;
    }
    if name.is_empty() {
        (p.i, p.t) = (p.i + 1, 0.0);
        return;
    }
    game_server::PAUSE.store(p.hot > if *name == "r2_bomba" { 16 } else { 2 }, std::sync::atomic::Ordering::Relaxed);
    p.hot += 1;
    if p.hot == if *name == "r2_bomba" { 16 } else { 9 } {
        println!("{name}: {:?} {:.1} km/h", me.mode, car.speed * 3.6);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{name}.png", d.dir)));
    }
    if p.hot > if *name == "r2_bomba" { 18 } else { 11 } {
        (p.i, p.t, p.hot) = (p.i + 1, 0.0, 0);
        game_server::PAUSE.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// `--photo FOLDER [--only a,b]`
#[derive(Resource)]
pub struct Photo {
    dir: String,
    only: Option<String>,
    i: usize,
    n: u32,
    held: u32,
    warm: bool,
    /// Huling eksenang binutasan na.
    wasak: usize,
    set: bool,
    /// Panahon ng kasalukuyang larawan.
    pub sky: net::Sky,
}
impl Photo {
    pub fn new(dir: String, only: Option<String>) -> Self {
        std::fs::create_dir_all(&dir).ok();
        Photo { dir, only, i: crate::knob("START", 0.0) as usize, n: 0, held: 0, warm: false, wasak: usize::MAX, set: false, sky: net::Sky::Araw }
    }
}
/// Pangalan, camera, tinitingnan (y ay mula sa lupa), at FOV.
const PHOTOS: &[(&str, Vec3, Vec3, f32)] = &[
    ("himpapawid", Vec3::new(560.0, 330.0, 900.0), Vec3::new(20.0, 0.0, 40.0), 62.0),
    ("bayan", Vec3::new(82.0, 1.7, 232.0), Vec3::new(82.0, 3.2, 150.0), 74.0),
    ("simbahan", Vec3::new(70.0, 2.2, 178.0), Vec3::new(40.0, 4.5, 128.0), 70.0),
    ("dagat", Vec3::new(-455.0, 2.4, 700.0), Vec3::new(-420.0, 1.2, 740.0), 72.0),
    ("nayon", Vec3::new(-440.0, 1.7, 655.0), Vec3::new(-400.0, 1.9, 622.0), 74.0),
    ("pier", Vec3::new(700.0, 11.0, 392.0), Vec3::new(630.0, 1.0, 330.0), 74.0),
    ("kampo", Vec3::new(356.0, 6.6, -367.0), Vec3::new(430.0, 1.0, -450.0), 74.0),
    ("gubat", Vec3::new(-700.0, 1.7, 300.0), Vec3::new(-680.0, 2.6, 270.0), 72.0),
    ("loob", Vec3::new(20.6, 1.75, 82.6), Vec3::new(16.0, 1.2, 80.0), 78.0),
    ("bukid", Vec3::new(-250.0, 6.0, 230.0), Vec3::new(-350.0, 0.0, 120.0), 70.0),
    ("bundok", Vec3::new(-205.0, 14.0, -190.0), Vec3::new(-478.0, 10.0, -402.0), 60.0),
    ("tao", Vec3::new(0.0, 1.30, 7.5), Vec3::new(0.0, 0.98, 0.0), 72.0),
    ("likod", Vec3::new(-0.3, 1.75, -2.6), Vec3::new(-0.3, 1.35, 0.0), 62.0),
    ("mukha", Vec3::new(-0.2, 1.62, 1.5), Vec3::new(-0.25, 1.50, 0.0), 52.0),
    ("barilan", Vec3::new(-3.0, 1.5, 13.4), Vec3::new(-0.6, 1.0, 9.6), 60.0),
    ("kamay", Vec3::new(6.35, 1.55, 1.35), Vec3::new(6.05, 1.36, 0.0), 40.0),
    ("sisid", Vec3::new(-4.2, 61.6, 26.5), Vec3::new(0.0, 60.0, 21.0), 62.0),
    ("chute1", Vec3::new(-5.4, 24.4, 13.4), Vec3::new(-2.0, 28.0, 6.0), 78.0),
    ("chute2", Vec3::new(-3.4, 24.6, 3.4), Vec3::new(-2.0, 25.1, 6.0), 50.0),
    ("benda_fp", Vec3::new(-2.0, 260.0, 24.0), Vec3::new(9.0, 266.0, 10.0), 62.0),
    ("benda", Vec3::new(-3.6, 1.55, -22.0), Vec3::new(-4.6, 1.05, -20.0), 50.0),
    ("malayo", Vec3::new(0.0, 1.7, 17.0), Vec3::new(0.0, 1.0, 0.0), 40.0),
    ("chute", Vec3::new(-14.0, 21.0, 24.0), Vec3::new(0.0, 25.5, 8.0), 60.0),
    ("jeep", Vec3::new(-5.6, 1.9, -13.4), Vec3::new(-0.6, 1.15, -20.0), 62.0),
    ("jeep_likod", Vec3::new(-6.4, 1.9, -29.6), Vec3::new(-0.4, 1.15, -23.6), 62.0),
    ("driver", Vec3::new(-2.5, 1.75, -19.0), Vec3::new(-0.3, 1.35, -20.6), 62.0),
    ("trike", Vec3::new(5.8, 1.5, -10.4), Vec3::new(2.2, 0.8, -14.0), 52.0),
    ("dapa", Vec3::new(-6.2, 1.1, -4.4), Vec3::new(-3.6, 0.15, -6.6), 62.0),
    ("dapa_harap", Vec3::new(-5.7, 0.5, -8.6), Vec3::new(-4.6, 0.2, -6.4), 50.0),
    ("tawid", Vec3::new(3.0, 1.4, -4.2), Vec3::new(1.0, 1.0, -7.4), 55.0),
    ("sabit", Vec3::new(-2.6, 1.75, -40.4), Vec3::new(0.35, 1.15, -34.9), 52.0),
    ("sabit_gilid", Vec3::new(3.6, 1.7, -37.4), Vec3::new(0.3, 1.25, -35.0), 50.0),
    ("motor", Vec3::new(-6.6, 1.25, -14.2), Vec3::new(-4.4, 0.75, -11.6), 46.0),
    ("motor_likod", Vec3::new(-2.6, 1.35, -8.6), Vec3::new(-4.5, 0.75, -11.6), 46.0),
    ("jersey", Vec3::new(-6.4, 1.45, 5.2), Vec3::new(-6.6, 1.0, 2.0), 46.0),
    ("molotov", Vec3::new(3.2, 1.5, 21.5), Vec3::new(0.0, 0.7, 16.0), 60.0),
    ("crate", Vec3::new(-3.6, 1.7, 33.6), Vec3::new(0.2, 0.75, 28.6), 60.0),
    ("crate_bukas", Vec3::new(3.0, 1.75, 38.6), Vec3::new(-0.2, 0.5, 35.4), 62.0),
    ("crate_hulog", Vec3::new(-9.0, 1.7, 41.0), Vec3::new(0.0, 13.6, 24.0), 66.0),
    ("crate_hulog2", Vec3::new(8.0, 3.0, 43.0), Vec3::new(0.0, 12.6, 24.0), 66.0),
    ("crate_hulog3", Vec3::new(-1.0, 10.0, 46.0), Vec3::new(0.0, 12.6, 24.0), 60.0),
    ("rpg", Vec3::new(-3.6, 1.45, 45.6), Vec3::new(-0.4, 1.25, 42.8), 52.0),
    ("mortar", Vec3::new(3.6, 1.35, 52.4), Vec3::new(0.2, 0.75, 49.6), 52.0),
    // mga apoy sa dulo ng baril: apat na hanay ng tatlo
    ("apoy", Vec3::new(0.45, 1.6, 52.9), Vec3::new(0.45, 1.45, 49.6), 48.0),
    ("putok", Vec3::new(-6.5, 1.9, 35.5), Vec3::new(4.5, 2.4, 19.5), 70.0),
    // pagsabog sa iba't ibang edad: sb_<laki x 100>_<milisegundo>
    ("sb_150_30", Vec3::new(14.0, 1.7, 40.0), Vec3::new(0.6, 3.8, 24.5), 75.0),
    ("sb_150_110", Vec3::new(14.0, 1.7, 40.0), Vec3::new(0.6, 3.8, 24.5), 75.0),
    ("sb_150_260", Vec3::new(14.0, 1.7, 40.0), Vec3::new(0.6, 3.8, 24.5), 75.0),
    ("sb_150_700", Vec3::new(14.0, 1.7, 40.0), Vec3::new(0.6, 3.8, 24.5), 75.0),
    ("sb_150_1300", Vec3::new(14.0, 1.7, 40.0), Vec3::new(0.6, 3.8, 24.5), 75.0),
    ("sb_150_3200", Vec3::new(14.0, 1.7, 40.0), Vec3::new(0.6, 3.8, 24.5), 75.0),
    ("sb_100_90", Vec3::new(9.0, 1.7, 36.0), Vec3::new(0.6, 2.4, 24.5), 75.0),
    ("sb_100_350", Vec3::new(9.0, 1.7, 36.0), Vec3::new(0.6, 2.4, 24.5), 75.0),
    ("sb_100_1200", Vec3::new(9.0, 1.7, 36.0), Vec3::new(0.6, 2.4, 24.5), 75.0),
    ("rocket", Vec3::new(-7.0, 1.7, 63.0), Vec3::new(4.0, 2.6, 56.0), 62.0),
    ("touch", Vec3::new(-3.7, 1.25, -57.6), Vec3::new(-0.8, 0.72, -60.7), 46.0),
    ("touch_likod", Vec3::new(2.5, 1.35, -63.8), Vec3::new(-0.5, 0.75, -60.7), 46.0),
    ("ebike", Vec3::new(-3.4, 1.65, -65.2), Vec3::new(0.9, 0.95, -69.5), 52.0),
    ("ebike_likod", Vec3::new(4.3, 1.65, -73.4), Vec3::new(0.5, 0.95, -69.8), 52.0),
    ("kulay", Vec3::new(-3.9, 1.35, -77.0), Vec3::new(-1.35, 0.62, -81.7), 52.0),
    ("headlight", Vec3::new(-0.35, 1.05, -79.75), Vec3::new(0.24, 0.80, -81.2), 40.0),
    ("backhoe", Vec3::new(34.0, 1.9, -123.8), Vec3::new(41.0, 1.7, -129.9), 60.0),
    ("dozer", Vec3::new(30.6, 1.8, -117.2), Vec3::new(24.6, 1.25, -121.7), 60.0),
    ("ws_bahay1_c4", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_bahay1_labi", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_bahay2_bubong", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_bahay2_guho", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_bahay2_labi", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_gusali3_c4", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_gusali3_guho", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_gusali3_labi", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_pader_c4", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_puregreen_bubong", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_tindahan_guho", Vec3::ZERO, Vec3::Z, 58.0),
    ("ws_eskwela_c4", Vec3::ZERO, Vec3::Z, 58.0),
    ("taob", Vec3::new(5.2, 2.2, -36.6), Vec3::new(-0.6, 0.7, -42.2), 60.0),
    ("pickup", Vec3::new(-4.6, 1.75, -162.6), Vec3::new(0.2, 0.85, -168.0), 58.0),
    ("bomba", Vec3::new(-2.5, 1.15, -165.9), Vec3::new(-0.75, 0.85, -168.0), 48.0),
    ("alambre", Vec3::new(-1.9, 0.70, -165.9), Vec3::new(-2.5, 0.30, -167.3), 50.0),
    ("maneho", Vec3::new(1.9, 1.62, -166.1), Vec3::new(0.35, 1.05, -167.6), 56.0),
    ("maneho_trak", Vec3::new(2.3, 2.05, -177.6), Vec3::new(0.5, 1.45, -179.6), 56.0),
    ("pickup_likod", Vec3::new(-2.8, 1.75, -173.6), Vec3::new(0.2, 0.90, -168.6), 58.0),
    ("trak", Vec3::new(-4.4, 2.1, -174.4), Vec3::new(0.3, 1.55, -181.0), 60.0),
    ("trak_likod", Vec3::new(-4.4, 2.3, -186.8), Vec3::new(0.3, 1.05, -181.6), 60.0),
    ("tanke", Vec3::new(-6.2, 1.9, -119.0), Vec3::new(0.2, 1.25, -126.0), 58.0),
    ("gunner", Vec3::new(-2.6, 3.3, -122.9), Vec3::new(-0.1, 2.75, -125.8), 46.0),
    ("gunner_likod", Vec3::new(3.0, 3.6, -128.2), Vec3::new(0.0, 2.65, -125.8), 50.0),
    ("piloto", Vec3::new(-6.6, 1.35, -67.6), Vec3::new(-4.9, 0.80, -70.0), 50.0),
    ("piloto_gilid", Vec3::new(-7.3, 1.1, -70.6), Vec3::new(-5.0, 0.85, -70.2), 46.0),
    ("drone", Vec3::new(-5.62, 1.55, -73.4), Vec3::new(-5.0, 1.32, -74.2), 40.0),
    ("drone_ilalim", Vec3::new(-4.25, 1.05, -73.6), Vec3::new(-5.0, 1.32, -74.2), 40.0),
    ("fpv_malinis", Vec3::ZERO, Vec3::Z, 112.0),
    ("fpv_tama", Vec3::ZERO, Vec3::Z, 112.0),
    ("fpv_hina", Vec3::ZERO, Vec3::Z, 112.0),
    ("fpv_wala", Vec3::ZERO, Vec3::Z, 112.0),
    ("fpv_suot", Vec3::ZERO, Vec3::Z, 80.0),
    ("tanke_likod", Vec3::new(5.6, 2.6, -132.4), Vec3::new(0.0, 1.2, -126.2), 56.0),
    ("wasak", Vec3::new(-6.8, 1.8, -136.5), Vec3::new(0.4, 0.9, -143.0), 60.0),
    ("ragdoll", Vec3::new(3.4, 1.8, -150.4), Vec3::new(-0.6, 1.0, -157.0), 62.0),
    ("preno", Vec3::new(-3.55, 0.42, -81.0), Vec3::new(-2.62, 0.30, -81.45), 40.0),
    ("banking", Vec3::new(2.3, 0.95, -87.4), Vec3::new(-0.1, 0.62, -91.4), 50.0),
    ("akyat", Vec3::new(3.9, 1.5, -107.0), Vec3::new(0.4, 0.75, -108.0), 62.0),
    ("hagis", Vec3::new(-4.6, 1.5, -110.6), Vec3::new(-2.6, 1.0, -114.0), 60.0),
    ("gapang", Vec3::new(-7.2, 1.15, -65.8), Vec3::new(-4.7, 0.35, -69.6), 56.0),
    ("gapang_gilid", Vec3::new(-2.3, 0.95, -80.4), Vec3::new(-4.6, 0.36, -78.6), 50.0),
    ("revive", Vec3::new(-2.6, 1.15, -97.9), Vec3::new(-0.4, 0.35, -101.0), 52.0),
];
/// Mga gusali: prefab, camera at tinitingnan sa sariling axes ng gusali (z = harap).
const PREFABS: &[(&str, &str, Vec3, Vec3, f32)] = &[
    ("hagdan", "gusali3", Vec3::new(6.5, 4.95, 4.6), Vec3::new(4.9, 4.3, 0.6), 82.0),
    ("hagdan_baba", "gusali3", Vec3::new(5.9, 1.85, 4.7), Vec3::new(5.2, 1.9, 0.4), 84.0),
    ("hagdan_gitna", "gusali3", Vec3::new(4.5, 3.4, -1.1), Vec3::new(6.3, 3.0, 3.0), 84.0),
    ("hagdan_bubong", "gusali3", Vec3::new(2.4, 11.4, 4.2), Vec3::new(5.6, 9.0, 0.2), 78.0),
    ("hagdan_likod", "gusali3", Vec3::new(4.7, 1.8, -1.9), Vec3::new(5.8, 1.2, -4.9), 84.0),
    ("gusali_silid", "gusali3", Vec3::new(-6.2, 1.8, 0.4), Vec3::new(-2.5, 1.2, 4.0), 84.0),
    ("eskwela", "eskwela", Vec3::new(-7.0, 2.1, 9.5), Vec3::new(-3.0, 1.7, 3.0), 70.0),
    ("kubo_labi", "kubo", Vec3::new(1.6, 1.8, 7.6), Vec3::new(0.0, 0.8, 0.0), 66.0),
    ("kubo_uling", "kubo", Vec3::new(1.6, 1.8, 7.6), Vec3::new(0.0, 1.7, 0.0), 66.0),
    ("kubo", "kubo", Vec3::new(1.6, 1.8, 6.6), Vec3::new(0.0, 1.7, 0.0), 62.0),
    ("sarisari", "sarisari1", Vec3::new(-3.4, 1.6, 6.4), Vec3::new(0.2, 1.4, 0.0), 66.0),
    ("sarisari_b", "sarisari2", Vec3::new(3.0, 1.6, 5.6), Vec3::new(-0.2, 1.4, 0.0), 66.0),
    ("sarisari_loob", "sarisari2", Vec3::new(1.5, 1.7, 0.6), Vec3::new(-1.2, 1.0, -1.4), 80.0),
    ("korte", "court", Vec3::new(-7.0, 3.4, 6.4), Vec3::new(0.4, 0.0, -0.6), 74.0),
    ("bodega", "bodega", Vec3::new(1.0, 1.8, 3.4), Vec3::new(7.4, 1.6, -5.5), 80.0),
    ("bodega_taas", "bodega", Vec3::new(4.8, 4.8, -1.8), Vec3::new(8.6, 4.0, -6.0), 80.0),
    ("madali", "madali", Vec3::new(-6.0, 2.0, 13.5), Vec3::new(0.0, 1.9, 3.0), 66.0),
    ("madali_loob", "madali", Vec3::new(0.2, 1.75, 4.3), Vec3::new(-0.4, 1.3, -3.0), 80.0),
    ("betamart", "betamart", Vec3::new(5.6, 2.0, 11.5), Vec3::new(0.0, 1.9, 2.0), 66.0),
    ("betamart_loob", "betamart", Vec3::new(0.8, 1.75, 3.5), Vec3::new(-0.6, 1.3, -2.5), 82.0),
    ("puregreen", "puregreen", Vec3::new(-8.5, 2.6, 18.5), Vec3::new(0.3, 2.4, 3.0), 70.0),
    ("puregreen_loob", "puregreen", Vec3::new(-3.4, 1.75, 6.0), Vec3::new(0.8, 1.5, -3.0), 82.0),
    ("mangronalds", "mangronalds", Vec3::new(-7.5, 2.2, 15.0), Vec3::new(1.0, 2.4, 2.0), 68.0),
    ("mangronalds_loob", "mangronalds", Vec3::new(-0.4, 1.75, 4.4), Vec3::new(0.5, 1.8, -3.0), 82.0),
    ("beelijins", "beelijins", Vec3::new(7.5, 2.2, 15.0), Vec3::new(-1.0, 2.4, 2.0), 68.0),
    ("beelijins_loob", "beelijins", Vec3::new(5.2, 1.75, 4.6), Vec3::new(-2.0, 1.3, -0.6), 82.0),
    ("tindahan", "tindahan", Vec3::new(-4.0, 1.7, 7.4), Vec3::new(0.0, 1.4, 0.0), 66.0),
];
/// Mga punong binali: uri, at kung nakabagsak na.
const PUNO: &[(&str, Tibay, bool)] = &[("puno_mangga", Tibay::Malaki, true), ("puno_niyog", Tibay::Niyog, true), ("puno_saging", Tibay::Saging, true), ("puno_kawayan", Tibay::Kawayan, true), ("puno_poste", Tibay::Poste, true)];
/// Puno ng uring ito sa patag at bukas na lugar.
fn puno(w: &shared::World, t: Tibay) -> Option<(u16, Marupok)> {
    let flat = |m: &Marupok| { let c = (m.min + m.max) * 0.5; let h = w.height(c.x, c.z); h > 2.0 && (0..12).all(|k| { let p = c + look_dir(k as f32 * 0.52, 0.0) * 9.0; (w.height(p.x, p.z) - h).abs() < 0.7 && !w.overlaps(p.with_y(h) - Vec3::new(2.2, 0.0, 2.2), p.with_y(h + 2.0) + Vec3::new(2.2, 0.0, 2.2)) }) };
    // poste: ang may kable sa magkabilang panig
    let kable = |m: &Marupok| t != Tibay::Poste || w.wires.iter().filter(|k| k.2 == 0 && (k.0 == m.of || k.1 == m.of)).count() == 2;
    w.marupok.iter().enumerate().find(|m| m.1.tibay == t && kable(m.1) && flat(m.1)).map(|m| (m.0 as u16, *m.1))
}
/// Mga larawang nakabase sa mapa mismo, hindi sa SPOT.
const PLACES: &[(&str, Vec3, Vec3, f32)] = &[
    ("granada", Vec3::new(-448.6, 2.3, 687.2), Vec3::new(-463.0, 0.9, 685.6), 74.0),
    ("gawaan", Vec3::new(92.0, 2.6, 99.0), Vec3::new(112.0, 0.8, 89.0), 74.0),
    ("karatula", Vec3::new(91.5, 1.8, 100.5), Vec3::new(96.5, 2.0, 95.4), 62.0),
    ("kable", Vec3::new(82.0, 2.0, 250.0), Vec3::new(84.0, 5.5, 200.0), 74.0),
    ("bayan_hamog", Vec3::new(82.0, 1.7, 246.0), Vec3::new(82.0, 2.6, 150.0), 74.0),
    ("bukid_hamog", Vec3::new(-250.0, 6.0, 230.0), Vec3::new(-350.0, 0.0, 120.0), 70.0),
    ("bayan_ulan", Vec3::new(82.0, 1.7, 246.0), Vec3::new(82.0, 2.0, 150.0), 74.0),
    ("nayon_ulan", Vec3::new(-440.0, 1.7, 655.0), Vec3::new(-400.0, 1.9, 622.0), 74.0),
    ("bayan_kulimlim", Vec3::new(82.0, 1.7, 246.0), Vec3::new(82.0, 2.6, 150.0), 74.0),
];
/// Pinagtayuan ng mga modelo sa larawan: patag na daan sa loob ng bayan.
const SPOT: Vec3 = Vec3::new(82.0, 0.0, 218.0);

pub fn photo(mut fpv: ResMut<crate::fpv::Goggles>, mut p: ResMut<Photo>, lib: Res<Library>, kits: Res<Kits>, isla: Res<Isla>, scenes: Res<crate::cars::CarScenes>, snd: Res<crate::fx::Sounds>, mut commands: Commands, mut cam: Query<(&mut Transform, &mut Camera, &mut Projection), With<crate::view::MainCam>>, mut exit: MessageWriter<AppExit>, frames: Res<bevy::diagnostic::FrameCount>, clock: Res<Time<Real>>, q: Query<Entity, With<crate::menu::MenuRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
    let up = |v: Vec3| v.with_y(v.y + isla.0.height(v.x, v.z).max(0.0));
    let ready = !lib.loading() && kits.ready();
    // walang iguguhit habang naglo-load: mas mabilis matapos
    for (_, mut c, _) in &mut cam {
        c.is_active = ready;
    }
    if ready && !p.set {
        p.set = true;
        use WeaponId as W;
        let b = PoseIn { time: 1.0, ..default() };
        let aim = |w| PoseIn { aim: 1.0, weapon: w, ..b };
        let mut put = |i: usize, look: u8, x: f32, z: f32, yaw: f32, gear: u8, p: PoseIn, y: f32| {
            let at = up(SPOT + Vec3::new(x, 0.0, z)) + Vec3::Y * y;
            let e = spawn_soldier(&mut commands, &lib, 100 + i as u8, look, at);
            commands.entity(e).insert((Dummy(p, gear), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw))));
        };
        let pi = std::f32::consts::PI;
        let gayak = std::env::var("KMP_GAYAK").is_ok();   // may vest at helmet ang nakahilera
        for (i, (l, w)) in [(0, W::Ar4), (4, W::Sm9), (1, W::Rk7), (5, W::Au5), (2, W::Vk12), (6, W::K30), (3, W::Mg5), (7, W::Dm14), (8, W::S38), (9, W::Lr7)].into_iter().enumerate() {
            put(if i < 8 { i } else { i + 20 }, l, (i as f32 - 4.5) * 0.80, 0.12 * (i % 2) as f32, pi - 0.35 + 0.1 * (i % 3) as f32, if gayak { (i % 3 + 1) as u8 * 5 } else { 0 }, PoseIn { weapon: w, ..b }, 0.0);
        }
        // eksenang barilan
        put(8, 0, 0.6, 9.4, 2.2, 0b1010, aim(W::Ar4), 0.0);
        put(9, 4, -1.0, 8.2, 2.0, 0b1111, PoseIn { crouch: 1.0, ..aim(W::Lr7) }, 0.0);
        put(10, 1, 2.6, 7.4, 2.4, 0b0101, PoseIn { fwd: 7.0, sprint: 1.0, phase: 0.7, weapon: W::Rk7, ..b }, 0.0);
        put(11, 5, -2.2, 10.6, 1.9, 0b0110, PoseIn { fwd: 4.8, phase: 2.4, aim: 0.6, weapon: W::Sm9, ..b }, 0.0);
        // malapitan ng mga kamay
        put(12, 3, 6.0, 0.0, pi - 0.5, 0, aim(W::Rk7), 0.0);
        put(13, 7, 7.1, 0.1, pi - 0.3, 0, aim(W::P12), 0.0);
        put(14, 6, -2.0, 6.0, 0.6, 0b0101, PoseIn { act: Act::Chute, ..b }, 24.0);
        put(15, 2, 5.0, 4.0, 0.3, 0b1010, PoseIn { act: Act::Chute, side: 0.5, ..b }, 19.0);
        put(16, 0, 2.5, 12.0, 0.8, 0b0101, PoseIn { act: Act::Fall, ..b }, 28.0);
        for (k, (look, x, y, z, p)) in [(4, 0.0, 60.0, 21.0, PoseIn { ..b }), (0, 1.9, 60.5, 19.6, PoseIn { side: 0.8, time: 2.0, ..b }), (5, -1.7, 59.4, 19.8, PoseIn { time: 3.0, ..b }), (2, 1.0, 58.4, 23.0, PoseIn { pitch: -1.2, ..b })].into_iter().enumerate() {
            put(50 + k, look, x, z, 0.7, 0, PoseIn { act: Act::Fall, ..p }, y);
        }
        put(55, 1, -452.0 - SPOT.x, 688.0 - SPOT.z, 1.35, 0, PoseIn { weapon: W::Frag, wind: 1.0, pitch: 0.3, ..b }, 0.0);
        put(56, 4, -4.6, -20.0, 0.45, 0, PoseIn { heal: true, time: 0.6, ..b }, 0.0);
        // dapa at tawid
        put(17, 0, -4.6, -6.4, 0.3, 0b0101, PoseIn { prone: 1.0, crouch: 1.0, weapon: W::Ar4, ..b }, 0.0);
        put(18, 4, -3.4, -6.0, 0.1, 0b1010, PoseIn { prone: 1.0, crouch: 1.0, weapon: W::Lr7, ..b }, 0.0);
        put(19, 6, -2.0, -5.6, -0.1, 0b0000, PoseIn { prone: 1.0, crouch: 1.0, fwd: 0.9, phase: 1.2, weapon: W::Vk12, ..b }, 0.0);
        put(20, 1, 1.0, -7.4, 2.2, 0b0101, PoseIn { vault: 1.0, crouch: 1.0, weapon: W::Rk7, ..b }, 0.9);
        put(21, 5, 2.2, -7.0, 2.2, 0b0000, PoseIn { prone: 0.5, crouch: 1.0, weapon: W::Sm9, ..b }, 0.0);
        // C4 sa pinto ng pickup at trip bomb sa harap nito
        let c = Car::park(Ride::Pickup, SPOT.x + 0.2, SPOT.z - 168.0, pi + 0.1, &isla.0);
        let q = |x: f32, z: f32| kawad(&isla.0, up(SPOT + Vec3::new(x, 1.5, z)), Vec3::new(0.55, -1.0, -0.35).normalize());
        let bomba = |id: u16, c4: bool, a: Vec3, b: Vec3, n: Vec3| net::NetBomba { id, by: 0, c4, a, b, n, car: None };
        let mut l = vec![bomba(1, true, c.at(0.925, 0.86, 0.45), Vec3::ZERO, c.rot() * Vec3::X), bomba(2, true, c.at(0.915, 0.80, -0.75), Vec3::ZERO, c.rot() * Vec3::X)];
        l.extend(q(-2.6, -165.6).map(|(a, b, n)| bomba(3, false, a, b, n)));
        commands.insert_resource(crate::bomba::Tanghal(l, q(-1.4, -164.6).map(|k| (k.0, k.1))));
        // mga sasakyan na may sakay
        let mut ride = |id: u8, k: Ride, paint: u8, x: f32, z: f32, yaw: f32, who: &[(u8, u8, f32, W)]| {
            let mut car = Car::park(k, SPOT.x + x, SPOT.z + z, yaw, &isla.0);
            if k == Ride::Tank {
                (car.turret, car.gun) = (-0.35, 0.07);
            } else if k == Ride::Hukay {
                (car.turret, car.gun) = (-0.55, 0.25);
            } else if k == Ride::Dozer {
                car.gun = 0.15;
            } else if id >= 14 && id < 16 {
                (car.roll, car.steer) = (0.46, 0.4);
            }
            if id == 26 || id == 27 {
                // nakatagilid at nakabaligtad
                car.taob = if id == 26 { -std::f32::consts::FRAC_PI_2 } else { pi };
                for _ in 0..120 { car.step(0.0, 0.0, false, &isla.0); }
            }
            let e = crate::cars::spawn_car(&mut commands, &scenes, id, k, paint, Transform::from_translation(car.pos).with_rotation(car.rot()));
            commands.entity(e).insert((crate::cars::Parade, crate::cars::Tikas(car)));
            if (17..20).contains(&id) {
                commands.entity(e).insert(crate::yupi::Sira(id != 18));
            }
            for (seat, look, turn, w) in who {
                let e = spawn_soldier(&mut commands, &lib, 150u8.wrapping_add(id * 10 + seat), *look, car.seat(*seat));
                let gun = car.gunner(*seat);
                let p = PoseIn { ride: if gun { None } else { Some((k, *seat, *turn)) }, lean: if k.bike() { car.roll } else { 0.0 }, side: if id == 14 || id == 15 { 0.4 } else { 0.0 }, crouch: if gun { 0.0 } else { 1.0 }, weapon: *w, aim: if *turn != 0.0 { 1.0 } else { 0.0 }, ..b };
                commands.entity(e).insert((Dummy(p, 0b0101 * (seat % 3)), Transform::from_translation(car.seat(*seat)).with_rotation(car.rot() * Quat::from_rotation_y(if gun { car.turret + crate::cars::TUTOK_MG } else { car.facing(*seat) - car.yaw + turn }))));
            }
        };
        ride(0, Ride::Jeep, 0, 0.0, -21.0, pi + 0.15, &[(0, 0, 0.0, W::Ar4), (1, 5, 0.6, W::Sm9), (2, 1, 0.0, W::Rk7), (3, 6, -0.9, W::Ar4), (6, 2, 0.0, W::Vk12)]);
        ride(1, Ride::Jeep, 4, 0.4, -31.5, pi, &[(0, 3, 0.0, W::Ar4), (4, 7, 0.0, W::Sm9), (8, 8, 0.0, W::Ar4), (9, 9, -1.1, W::Rk7)]);
        ride(2, Ride::Jeep, 6, 0.2, -51.0, pi, &[]);
        ride(3, Ride::Trike, 2, 2.6, -14.0, pi - 0.5, &[(0, 3, 0.0, W::P12), (1, 7, 0.0, W::Au5), (3, 4, 0.3, W::Ar4)]);
        ride(4, Ride::Trike, 4, 4.6, -18.0, pi - 0.2, &[]);
        ride(5, Ride::Motor, 0, -4.2, -11.4, pi - 0.75, &[(0, 8, 0.0, W::Ar4), (1, 4, 0.0, W::Sm9)]);
        ride(6, Ride::Motor, 1, -5.6, -9.6, pi - 0.55, &[]);
        ride(7, Ride::Scoot, 1, -1.6, -61.0, pi - 0.6, &[(0, 8, 0.0, W::Ar4), (1, 5, 0.0, W::Sm9)]);
        ride(8, Ride::Scoot, 2, 0.3, -60.0, pi - 0.5, &[]);
        ride(9, Ride::Ebike, 0, 0.5, -70.0, pi - 0.6, &[(0, 0, 0.0, W::Ar4), (1, 6, 0.0, W::Sm9), (2, 3, 0.0, W::Rk7), (3, 7, 0.0, W::Au5)]);
        ride(10, Ride::Ebike, 3, 3.9, -68.2, pi - 0.5, &[]);
        for (k, x) in [(5, -2.4), (6, -0.95), (7, 0.5)] {
            ride(6 + k, Ride::Motor, k, x, -82.3 + x * 0.2, pi - 0.45, &[]);
        }
        ride(16, Ride::Tank, 0, 0.0, -126.0, pi - 0.55, &[(1, 0, 0.0, W::Kal50), (2, 5, 0.3, W::Ar4), (3, 1, 0.0, W::Mg5)]);
        ride(17, Ride::Jeep, 1, 0.8, -143.0, pi - 0.8, &[]);
        ride(18, Ride::Jeep, 5, 6.2, -145.0, pi - 0.4, &[]);
        ride(19, Ride::Motor, 7, -3.4, -140.6, pi + 0.9, &[]);
        // sa ginagawang kalsada, kung saan talaga sila nakaparada
        ride(20, Ride::Hukay, 0, 42.0, -129.9, 2.1, &[(0, 1, 0.0, W::Ar4)]);
        ride(21, Ride::Dozer, 0, 24.0, -121.6, -1.45, &[(0, 7, 0.0, W::Ar4), (1, 4, 0.3, W::Sm9)]);
        // pickup at truck
        ride(22, Ride::Pickup, 0, 0.2, -168.0, pi + 0.1, &[(0, 1, 0.0, W::Ar4), (1, 4, 0.4, W::Sm9), (4, 0, 0.0, W::Rk7), (5, 6, 0.0, W::Ar4)]);
        ride(23, Ride::Trak, 0, 0.4, -181.0, pi + 0.1, &[(0, 3, 0.0, W::Ar4), (1, 7, 0.0, W::Sm9), (2, 0, 0.0, W::Rk7), (3, 9, 0.0, W::Ar4), (5, 5, 0.0, W::Mg5)]);
        ride(26, Ride::Jeep, 1, -3.4, -40.6, 0.7, &[]);
        ride(27, Ride::Pickup, 0, 3.2, -43.0, pi - 0.9, &[]);
        ride(24, Ride::Pickup, 1, 6.0, -170.0, pi - 0.5, &[]);
        ride(25, Ride::Trak, 1, 6.6, -183.0, pi - 0.5, &[]);
        // nakahilig sa liko
        ride(14, Ride::Motor, 5, -0.9, -92.0, pi + 0.5, &[(0, 8, 0.0, W::Ar4)]);
        ride(15, Ride::Scoot, 4, 0.7, -93.6, pi + 0.45, &[(0, 4, 0.0, W::Ar4)]);
        for (k, (x, t)) in [(-2.2, 0.10), (-0.9, 0.22), (0.5, 0.40), (2.0, 5.0), (3.2, 5.0)].into_iter().enumerate() {
            let z = -157.0 + (k % 2) as f32 * 0.8;
            let at = up(SPOT + Vec3::new(x, 0.0, z));
            let e = spawn_soldier(&mut commands, &lib, 180 + k as u8, [0, 5, 2, 1, 4][k], at);
            commands.entity(e).insert((Dummy(PoseIn { weapon: W::Ar4, ..b }, 0), crate::soldiers::Tapon(t, at + Vec3::new(0.9, 0.05, -0.7)), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(pi + k as f32 * 0.8))));
        }
        let mut put = |i: usize, look: u8, x: f32, z: f32, yaw: f32, p: PoseIn| {
            let at = up(SPOT + Vec3::new(x, 0.0, z));
            let e = spawn_soldier(&mut commands, &lib, 100 + i as u8, look, at);
            commands.entity(e).insert((Dummy(p, 0), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw))));
        };
        put(22, 8, -6.0, 2.0, pi - 0.1, PoseIn { weapon: W::Balisong, ..b });
        put(23, 9, -7.0, 2.1, pi + 0.25, PoseIn { weapon: W::Sm9, ..b });
        put(24, 8, -7.9, 1.6, 0.35, PoseIn { weapon: W::Ar4, ..b });
        put(25, 1, 1.9, 17.6, 1.1, PoseIn { weapon: W::Molotov, ..b });
        put(26, 0, 0.0, 43.0, pi - 0.65, aim(W::Rpg));
        put(27, 4, -1.5, 42.2, pi - 0.95, PoseIn { weapon: W::Rpg, ..b });
        put(28, 3, 0.0, 50.4, 0.5, PoseIn { crouch: 1.0, ..aim(W::Mortar) });
        put(30, 4, 0.2, -101.4, 1.15, PoseIn { down: true, prone: 1.0, crouch: 1.0, ..b });
        for (k, (x, z, go)) in [(-4.2, -68.2, 0.0f32), (-5.6, -69.4, 1.0), (-3.6, -70.2, 1.0), (-4.6, -77.0, 1.0), (-4.6, -78.4, 1.0), (-4.6, -79.8, 1.0)].into_iter().enumerate() {
            let look = [5, 0, 8, 0, 4, 1][k];
            put(45 + k, look, x, z, if k < 3 { pi + 0.5 - 0.35 * k as f32 } else { pi }, PoseIn { down: true, prone: 1.0, crouch: 1.0, fwd: 0.75 * go, phase: k as f32 * 1.35, ..b });
        }
        put(31, 0, -0.75, -101.0, -1.0, PoseIn { heal: true, crouch: 1.0, pitch: -0.7, ..b });
        // akyat: limang bahagi ng galaw, nakahanay
        for k in 0..5u8 {
            let t = [0.10, 0.28, 0.52, 0.74, 0.95][k as usize];
            let top = 1.0 - [0.0, 0.45, 1.0, 0.95, 0.25][k as usize];
            put(33 + k as usize, [0, 4, 1, 5, 2][k as usize], -2.0 + k as f32 * 1.2, -108.0, pi * 0.5, PoseIn { vault: 1.0, crouch: 1.0, climb: t, ledge: Vec3::new(0.0, top, -0.5 + 0.7 * t), ..b });
        }
        for (k, (wind, toss, w)) in [(0.5, 1.0, W::Frag), (1.0, 1.0, W::Frag), (0.0, 0.22, W::Smoke), (0.0, 0.5, W::Molotov)].into_iter().enumerate() {
            put(38 + k, [3, 0, 6, 1][k], -4.6 + k as f32 * 1.3, -114.0, pi - 0.9, PoseIn { wind, toss, weapon: w, ..b });
        }
        put(32, 6, 1.7, -104.4, 0.4, PoseIn { crouch: 1.0, ..aim(W::Ar4) });
        put(43, 0, -5.0, -70.0, pi - 0.55, PoseIn { weapon: W::Drone, crouch: 1.0, pitch: -0.15, ..b });
        put(44, 5, -3.8, -69.6, pi - 0.2, PoseIn { weapon: W::Drone, crouch: 1.0, pitch: -0.15, ..b });
        fpv.still = true;
        fpv.tanghal = vec![(200, crate::fpv::Kita { pos: up(SPOT + Vec3::new(-5.0, 0.0, -74.2)) + Vec3::Y * 1.32, rot: Quat::from_euler(EulerRot::YXZ, pi - 0.5, -0.12, 0.10), gas: 0.7, dead: false })];
        put(29, 6, -1.3, 50.9, 0.1, PoseIn { weapon: W::Mortar, ..b });
        let at = up(SPOT + Vec3::new(0.0, 0.0, 50.4));
        crate::lipad::spawn_tubo(&mut commands, &lib, &kits, crate::lipad::tubo_at(&isla.0, at, 0.5));
        let mut kit = |n: &str, at: Vec3, r: Quat| {
            let e = commands.spawn((Transform::from_translation(at).with_rotation(r), Visibility::Inherited)).id();
            crate::isla::spawn_parts(&mut commands, &lib, &kits, n, e, 0);
            e
        };
        let y = Quat::from_rotation_y;
        let c = kit("krate1", up(SPOT + Vec3::new(0.6, 0.0, 28.4)), y(0.5));
        kit("krate0", up(SPOT + Vec3::new(-1.5, 0.0, 29.4)), y(-0.4));
        kit("krate1_b", up(SPOT + Vec3::new(-0.6, 0.0, 35.2)), y(0.4));
        kit("krate0_b", up(SPOT + Vec3::new(1.4, 0.0, 35.9)), y(-0.3));
        for (n, x, z, r) in [("rpg_lo", 0.2, 36.5, 0.4), ("rocket", 0.7, 36.7, 1.1), ("rocket", 0.8, 36.95, 1.3), ("mortar_lo", -1.3, 36.4, -0.7), ("bala81", -1.6, 36.8, 0.4), ("bala81", -1.45, 36.95, 0.9), ("vest3_tupi", -2.1, 35.9, 0.3)] {
            kit(n, up(SPOT + Vec3::new(x, 0.0, z)) + Vec3::Y * if n.starts_with("vest") { 0.0 } else { 0.055 }, y(r) * if n.starts_with("vest") { Quat::IDENTITY } else if n.ends_with("_lo") { Quat::from_rotation_z(1.5708) } else { Quat::IDENTITY });
        }
        for h in ["krate1", "krate_p"] { kit(h, up(SPOT + Vec3::new(0.0, 0.0, 24.0)) + Vec3::Y * 12.0, y(0.3)); }
        let fly = kit("rocket", up(SPOT + Vec3::new(3.0, 0.0, 56.0)) + Vec3::Y * 2.6, Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::new(1.0, 0.03, -0.25).normalize()));
        commands.entity(c).insert(crate::krate::Sample(0));
        commands.entity(fly).insert(crate::krate::Sample(1));
        crate::fx::start_fire(&mut commands, &snd, 0.0, up(SPOT + Vec3::new(-0.4, 0.0, 14.8)));
    }
    let wait = !ready || frames.0 < 90;
    // huwag munang mag-render habang naglo-load: CPU lang ang gamit sa test
    if let Ok((_, mut c, _)) = cam.single_mut() {
        c.is_active = !wait;
    }
    if wait {
        return;
    }
    // mga hawak sa unang-taong view: fp_<baril>, fpa_ (nakatutok), fpr_ (reload), fps_ (takbo)
    let guns = PHOTOS.len() + PLACES.len() + PREFABS.len() + PUNO.len();
    let hands = p.i.checked_sub(guns).filter(|k| *k < 22 * 5).map(|k| (WeaponId::ALL.get(k / 5).copied().unwrap_or(if k / 5 == 21 { WeaponId::Remote } else { WeaponId::Kal50 }), ["fp", "fpa", "fpr", "fpq", "fps"][k % 5]));
    let hand_name = hands.map(|(w, k)| format!("{k}_{}", w.stats().file));
    if let Some((w, k)) = hands {
        let mut m = PlayerSim::spawn(SPOT, Vec3::ZERO, Mode::Walk);
        let s = if w.class() == 0 { 0 } else { w.class() as usize };
        (m.slots[s.min(4)], m.slot) = (Some(w), s.min(4) as u8);
        match k {
            "fpa" => m.aim = 1.0,
            "fpr" => m.reload = w.stats().reload * 0.5,
            "fpq" => if w.stats().bolt { m.cooldown = 60.0 / w.stats().rpm * 0.48 } else { m.reload = w.stats().reload * 0.75 },
            "fps" => m.sprint = 1.0,
            _ => {}
        }
        if w == WeaponId::Kal50 {
            m.mount = Some(64);
        }
        commands.insert_resource(crate::view::FpShow(m));
    }
    if PHOTOS.get(p.i).is_some_and(|x| x.0 == "benda_fp") {
        let mut m = PlayerSim::spawn(SPOT, Vec3::ZERO, Mode::Walk);
        m.heal = 1.1;
        commands.insert_resource(crate::view::FpShow(m));
    } else if hands.is_none() {
        commands.remove_resource::<crate::view::FpShow>();
    }
    if p.i.checked_sub(PHOTOS.len()).and_then(|k| PLACES.get(k)).is_some_and(|x| x.0 == "granada") {
        let at = up(Vec3::new(-452.0, 0.0, 688.0));
        commands.insert_resource(crate::hagis::Subok(WeaponId::Frag, at + Vec3::Y * 1.6, look_dir(1.35, 0.42) * 15.5, at + Quat::from_rotation_y(1.35) * Vec3::new(0.34, 1.75, 0.05)));
    } else {
        commands.remove_resource::<crate::hagis::Subok>();
    }
    let all: Vec<_> = PHOTOS.iter().chain(PLACES).map(|x| (x.0, x.1, x.2, x.3)).chain(PREFABS.iter().map(|x| {
        // ang pinakamalapit sa bayan na gusali ng ganitong uri
        let o = isla.0.objects.iter().filter(|o| o.prefab == x.1).min_by(|a, b| a.pos.distance(SPOT).total_cmp(&b.pos.distance(SPOT)));
        let at = |v: Vec3| o.map_or(v, |o| { let p = o.pos + Quat::from_rotation_y(o.rot as f32 * std::f32::consts::FRAC_PI_2) * v; p.with_y(p.y - isla.0.height(p.x, p.z).max(0.0)) });
        (x.0, at(x.2), at(x.3), x.4)
    })).chain(PUNO.iter().map(|x| {
        let p = puno(&isla.0, x.1).map_or(Vec3::ZERO, |m| (m.1.min + m.1.max) * 0.5);
        let side = look_dir(0.6 + 1.35, 0.0);
        let (a, b) = (p + side * 9.0 - look_dir(0.6, 0.0) * 1.0, p + look_dir(0.6, 0.0) * 2.6);
        (x.0, a.with_y(1.8), b.with_y(1.7), 72.0)
    })).collect();
    let hand_shot = hand_name.as_deref().map(|n| (n, Vec3::new(-2.0, 260.0, 24.0), Vec3::new(9.0, 266.0, 10.0), 62.0));
    let Some((name, a, b, fov)) = all.get(p.i).copied().or(hand_shot) else {
        p.n += 1;
        if p.n > 2 {
            exit.write(AppExit::Success);
        }
        return;
    };
    if p.only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name || x == "fp" && hands.is_some())) {
        // diretso sa susunod na hinihingi
        let o: Vec<String> = p.only.as_ref().unwrap().split(',').map(String::from).collect();
        let name_of = |i: usize| all.get(i).map(|x| x.0.to_string()).or_else(|| i.checked_sub(guns).filter(|k| *k < 22 * 5).map(|k| format!("{}_{}", ["fp", "fpa", "fpr", "fpq", "fps"][k % 5], WeaponId::ALL.get(k / 5).copied().unwrap_or(if k / 5 == 21 { WeaponId::Remote } else { WeaponId::Kal50 }).stats().file)));
        p.i += 1;
        while let Some(n) = name_of(p.i) && !o.iter().any(|x| *x == n || x == "fp" && p.i >= guns) {
            p.i += 1;
        }
        return;
    }
    if let Ok((mut t, _, mut pr)) = cam.single_mut() {
        let near = p.i >= 11 && !(PHOTOS.len()..guns).contains(&p.i);
        let g = if near { SPOT } else { Vec3::ZERO };
        let base = if matches!(name, "rocket" | "mortar" | "rpg" | "bomba" | "alambre" | "maneho" | "maneho_trak" | "pickup" | "pickup_likod" | "trak" | "trak_likod") { isla.0.height(SPOT.x + a.x, SPOT.z + a.z) } else if near { isla.0.height(SPOT.x, SPOT.z) } else { 0.0 };
        let (a, b) = if near { (a + g + Vec3::Y * base, b + g + Vec3::Y * base) } else { (up(a), up(b)) };
        p.sky = net::Sky::ALL.into_iter().zip(["_araw", "_hamog", "_kulimlim", "_ulan"]).find(|x| name.ends_with(x.1)).map_or(net::Sky::Araw, |x| x.0);
        *t = Transform::from_translation(a).looking_at(b, Vec3::Y);
        if let Projection::Perspective(p) = pr.as_mut() {
            p.fov = 2.0 * ((fov.to_radians() / 2.0).tan() / 1.778).atan();
        }
    }
    // wasak na gusali: ws_URI_PAANO
    let ws = name.strip_prefix("ws_").and_then(|x| x.split_once('_')).and_then(|(n, how)| {
        let w = &isla.0;
        let g = w.gusali.iter().enumerate().filter(|g| w.objects[g.1.of as usize].prefab == n).min_by(|a, b| w.objects[a.1.of as usize].pos.distance(SPOT).total_cmp(&w.objects[b.1.of as usize].pos.distance(SPOT)))?.0;
        Some((g, how))
    });
    if let Some((g, how)) = ws {
        let b = &isla.0.gusali[g];
        let y = b.lo.y + 0.8;
        let (mid, size) = ((b.min + b.max) * 0.5, b.max - b.min);
        // panig na pinakabukas ang tanaw
        let far = size.with_y(0.0).length() * 0.72 + 6.0;
        let eye = (0..12).map(|k| { let a = k as f32 * 0.5236 + 0.4; let d = Vec3::new(a.cos(), 0.0, a.sin()); let e = mid.with_y(y + size.y * 0.35 + 1.8) + d * far; e.with_y(e.y.max(isla.0.height(e.x, e.z) + 1.7)) })
            .max_by_key(|e| { let d = mid - *e; (isla.0.raycast(*e, d.normalize(), d.length(), false).map_or(99.0, |h| h.t) * 2.0) as i32 }).unwrap();
        if let Ok((mut t, ..)) = cam.single_mut() { *t = Transform::from_translation(eye).looking_at(mid.with_y(y + size.y * 0.42), Vec3::Y); }
        if p.warm && p.wasak != p.i {
            p.wasak = p.i;
            let face = Vec3::new(eye.x, y + 1.3, eye.z);
            let d = (mid.with_y(y + 1.3) - face).normalize();
            // tabi ng pinto, hindi sa mismong butas nito
            let side = Vec3::new(-d.z, 0.0, d.x);
            let wall = (-8..=8i32).filter_map(|k| { let o = face + side * k as f32 * 0.35; isla.0.raycast(o, d, 60.0, false).map(|h| (h.t + k.abs() as f32 * 0.05, o + d * h.t)) }).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(mid, |h| h.1);
            let list = match how {
                "c4" => vec![(g as u16, wall, 3.1)],
                "bubong" => { let p = mid.lerp(eye, 0.12).with_y(b.max.y + 2.0); vec![(g as u16, p - Vec3::Y * isla.0.raycast(p, Vec3::NEG_Y, 30.0, false).map_or(3.0, |h| h.t), 2.3)] }
                _ => (0..26).map(|k| { let a = k as f32 / 26.0 * 6.283; (g as u16, Vec3::new(mid.x + a.cos() * size.x * 0.56, y + 1.2, mid.z + a.sin() * size.z * 0.56).clamp(b.min, b.max), 2.4) }).collect(),
            };
            commands.insert_resource(crate::gusali::Subok(list));
        }
    }
    // tanaw ng drone: static, takip, at puwesto
    if let Some(k) = name.strip_prefix("fpv_") {
        let (at, yaw, pitch, roll, link, snow) = match k {
            "tama" => (Vec3::new(-1.0, 4.6, -113.0), 0.03, -0.24, 0.10, 0.66, 0.22),
            "hina" => (Vec3::new(30.0, 44.0, 40.0), 0.45, -0.42, -0.30, 0.27, 0.60),
            "wala" => (Vec3::new(30.0, 44.0, 40.0), 0.45, -0.42, -0.30, 0.10, 0.90),
            _ => (Vec3::new(16.0, 17.0, 60.0), 0.18, -0.20, 0.22, 0.93, 0.10),
        };
        let d = Drone { id: 201, pos: up(SPOT + at), vel: look_dir(yaw, pitch) * 21.0, yaw, pitch, roll, t: 19.0, gas: 0.8, link, dead: false };
        fpv.photo((k != "suot").then_some(d), snow, if k == "suot" { 0.42 } else { 0.0 });
        if let (Ok((mut t, ..)), true) = (cam.single_mut(), k != "suot") {
            *t = crate::fpv::lens(&d);
        }
    } else {
        fpv.photo(None, 0.0, 0.0);
    }
    p.n += 1;
    eprintln!("frame {name} {} {:.1}s natitira {}", p.n, clock.elapsed_secs(), crate::ganda::compiling());
    if name.starts_with("kubo_") && p.n == 1 && p.warm {
        let o = isla.0.objects.iter().enumerate().filter(|o| o.1.prefab == "kubo").min_by(|a, b| a.1.pos.distance(SPOT).total_cmp(&b.1.pos.distance(SPOT))).map(|x| x.0 as u32);
        if let Some(k) = isla.0.marupok.iter().position(|m| !m.tibay.tree() && Some(m.of) == o) {
            commands.insert_resource(if name == "kubo_labi" { crate::sira::Subok(vec![(k as u16, 0.6, false, true)], vec![]) } else { crate::sira::Subok(vec![], vec![k as u16]) });
        }
    }
    if let Some(x) = PUNO.iter().find(|x| x.0 == name).filter(|_| p.n == 1 && p.warm) {
        if let Some(m) = puno(&isla.0, x.1) {
            commands.insert_resource(crate::sira::Subok(vec![(m.0, 0.6, false, x.2)], vec![]));
        }
    }
    let sb: Option<Vec<f32>> = name.strip_prefix("sb_").map(|x| x.split('_').filter_map(|x| x.parse().ok()).collect());
    if (name == "putok" || sb.is_some()) && p.n == 2 && p.warm {
        // dalawang frame pa bago ang larawan
        let (z, age) = sb.as_ref().map_or((1.0, 0.0), |v| (v[0] / 100.0, (v[1] / 1000.0 - 0.06).max(0.001)));
        commands.insert_resource(crate::krate::Putok(up(SPOT + Vec3::new(1.2, 0.0, 24.5)) + Vec3::Y * 0.12, z, age));
    }
    if name == "apoy" {
        commands.insert_resource(crate::krate::Putok(up(SPOT + Vec3::new(-0.9, 0.0, 49.6)) + Vec3::Y * 0.15, 1.0, -1.0));
    }
    // ang unang larawan ay maghihintay na ma-compile ang mga shader
    if !p.warm {
        p.warm = p.n >= crate::knob("WARM", 26.0) as u32;
        p.n = if p.warm { 1 } else { p.n };
        return;
    }
    // hintayin ang mga shader ng eksenang ito
    p.held += 1;
    let snap = match ws { Some((_, "guho")) => 7, Some((_, "labi")) => 16, Some(_) => 9, _ if name == "putok" => 5, _ => 3 };
    if p.n + 1 == snap && crate::ganda::compiling() > 0 && p.held < 60 {
        p.n = snap - 2;
        return;
    }
    if p.n == snap {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{name}.png", p.dir)));
    }
    if p.n > snap {
        p.i += 1;
        (p.n, p.held) = (0, 0);
    }
}

/// Subok ng menu at ng mga room sa tunay na server: --demo-menu DIR --address IP:PORT
#[derive(Resource, Default)]
pub struct Pindot {
    pub dir: String,
    i: usize,
    t: f32,
    n: u32,
}
impl Pindot {
    pub fn new(dir: String) -> Self {
        Pindot { dir, ..default() }
    }
}
enum Hakbang {
    Click(crate::menu::Act),
    Shot(&'static str),
    Room,
    Hall,
    Lipad,
    Pause(bool),
}
#[allow(clippy::too_many_arguments)]
pub fn pindot(mut p: ResMut<Pindot>, lib: Res<Library>, kits: Res<Kits>, q: Query<(Entity, &crate::menu::Act)>, mut click: MessageWriter<crate::menu::Click>, hall: Res<crate::session::Hall>, session: Option<Res<Session>>, mut typing: ResMut<crate::Typing>, mut menu: ResMut<crate::menu::Menu>, notice: Res<crate::session::Notice>, time: Res<Time<Real>>, mut commands: Commands, mut exit: MessageWriter<AppExit>, mut cam: Query<&mut Camera, With<crate::view::MainCam>>) {
    use Hakbang::*;
    use crate::menu::{Act, Page};
    let list = [
        Shot("m1_main"), Click(Act::Go(Page::Tauhan)), Click(Act::Pili(6)), Shot("m0_tauhan"), Click(Act::Go(Page::Main)), Click(Act::Go(Page::Practice)), Click(Act::Laro(1)), Click(Act::Laro(1)), Click(Act::Laro(1)), Click(Act::Mapa(1)), Shot("m7_mode"), Click(Act::Go(Page::Klase)), Click(Act::Klase(3)), Shot("m8_klase"), Click(Act::Go(Page::Main)), Click(Act::Go(Page::Settings)), Shot("m2_settings"), Click(Act::Go(Page::Effects)), Shot("m3_epekto"), Click(Act::Go(Page::Settings)), Click(Act::Go(Page::Main)),
        Click(Act::Go(Page::Direct)), Click(Act::Direct), Hall, Shot("m4_rooms"), Click(Act::Go(Page::Create)), Click(Act::Private), Shot("m5_gawa"), Click(Act::NewRoom), Room, Pause(true), Shot("m6_room"), Click(Act::Start), Pause(false), Lipad, Shot("m7_lipad"),
    ];
    let ready = !lib.loading() && kits.ready();
    if let Ok(mut c) = cam.single_mut() {
        // guhit lang kapag kukunan, para mabilis
        c.is_active = matches!(list.get(p.i), Some(Shot(_)));
    }
    if !ready {
        return;
    }
    p.t += time.delta_secs().min(3.0);
    p.n += 1;
    let mut done = false;
    match list.get(p.i) {
        None => {
            exit.write(AppExit::Success);
        }
        Some(Click(a)) => {
            if p.n >= 3 && let Some((e, _)) = q.iter().find(|x| x.1 == a) {
                println!("menu {a:?}");
                click.write(crate::menu::Click(e));
                done = true;
            }
        }
        Some(Shot(n)) => {
            if p.n == 6 {
                println!("menu {n}  {}", notice.0);
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{n}.png", p.dir)));
            }
            done = p.n >= 8;
        }
        Some(Hall) => done = hall.open && !hall.rooms.is_empty() || hall.open && p.t > 6.0,
        Some(Room) => done = session.as_ref().is_some_and(|s| s.room.is_some() && s.me.is_some()),
        Some(Lipad) => done = session.as_ref().is_some_and(|s| s.phase != shared::net::Phase::Lobby) && p.t > 4.0,
        Some(Pause(on)) => {
            typing.paused = *on;
            menu.page = Page::Main;
            menu.dirty = true;
            done = true;
        }
    }
    if done {
        (p.i, p.t, p.n) = (p.i + 1, 0.0, 0);
    } else if p.t > 60.0 {
        println!("menu NABITIN sa hakbang {}  {}", p.i, notice.0);
        exit.write(AppExit::error());
    }
}
