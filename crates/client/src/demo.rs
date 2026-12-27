//! `--demo FOLDER`: awtomatikong laro na kumukuha ng screenshots. Pang-test lang; hindi ginagamit ng players.
use crate::session::{Join, Session, Wish, connect};
use crate::{Screen, assets::Library};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use shared::*;

#[derive(Resource)]
pub struct Demo {
    pub dir: String,
    pub camera: Option<Transform>,
    pub board: bool,
    pub menu: bool,
    pub connect: Option<String>,
    t: f32,
    step: usize,
    wait: f32,
    hot: u32,
}
impl Demo {
    pub fn new(dir: String, connect: Option<String>) -> Self {
        std::fs::create_dir_all(&dir).ok();
        Demo { dir, camera: None, board: false, menu: true, connect, t: 0.0, step: 0, wait: 0.0, hot: 0 }
    }
}
/// Tumutok sa pinakamalapit na kalabang nakikita, kung meron.
fn nearest(s: &Session) -> Option<Vec3> {
    let me = s.me?;
    s.remotes.iter().filter(|(id, _)| s.roster.get(id).is_some_and(|p| p.team != s.team())).filter_map(|(_, r)| r.now).filter(|v| v.flags & net::F_ALIVE != 0).map(|v| v.pos + Vec3::Y * 1.2).filter(|p| s.world.0.line_of_sight(me.eye(), *p)).min_by(|a, b| a.distance(me.pos).total_cmp(&b.distance(me.pos)))
}
type Shot = (&'static str, f32, Option<(Vec3, Vec3)>, u8, u16, bool);
const SHOTS: &[Shot] = &[
    // pangalan, hintay bago kumuha, camera (galing, tingin), slot, buttons, scoreboard
    ("02_map_labas", 4.0, Some((Vec3::new(-30.0, 6.5, 14.0), Vec3::new(0.0, 1.0, -4.0))), 255, 0, false),
    ("03_bodega_loob", 0.6, Some((Vec3::new(-9.8, 2.2, 6.6), Vec3::new(3.0, 1.6, -3.5))), 255, 0, false),
    ("04_hip", 1.0, None, 0, 0, false),
    ("05_ads", 1.0, None, 255, btn::AIM, false),
    ("06_fire", 0.7, None, 255, btn::FIRE, false),
    ("07_reload", 0.75, None, 255, btn::RELOAD, false),
    ("08_pistol", 1.0, None, 1, 0, false),
    ("09_bolo", 0.9, None, 2, 0, false),
    ("10_run", 2.4, None, 0, btn::FWD, false),
    ("11_run", 2.0, None, 255, btn::FWD | btn::FIRE, false),
    ("12_board", 1.0, None, 255, 0, true),
];

#[allow(clippy::too_many_arguments)]
pub fn run(mut d: ResMut<Demo>, time: Res<Time>, lib: Res<Library>, mut commands: Commands, mut wish: ResMut<Wish>, session: Option<Res<Session>>, mut next: ResMut<NextState<Screen>>, mut exit: MessageWriter<AppExit>, frames: Res<bevy::diagnostic::FrameCount>, mut cam: Query<&mut Camera, With<crate::view::MainCam>>) {
    // nag-iisang CPU ang test machine: i-render lang ang mga frame na kukunan
    let on = d.hot > 0 || (d.step == 0 && !lib.loading() && frames.0 > 60) || std::env::var("SMOOTH").is_ok();
    if let Ok(mut c) = cam.single_mut() {
        c.is_active = on;
    }
    let dt = time.delta_secs().min(0.2);
    d.t += dt;
    let shot = |commands: &mut Commands, dir: &str, n: &str| {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{dir}/{n}.png")));
    };
    if d.step == 0 {
        if on { d.hot += 1 }
        if d.hot > 9 {
            d.hot = 0;
            shot(&mut commands, &d.dir, "01_menu");
            d.step = 1;
            d.wait = 0.0;
        }
        return;
    }
    if d.step == 1 {
        d.wait += dt;
        if d.wait > 0.8 {
            let j = d.connect.clone().map_or(Join::Practice { bots: 10, skill: 0.3 }, Join::Direct);
            commands.insert_resource(connect(j).expect("connect"));
            next.set(Screen::Playing);
            d.menu = false;
            d.step = 2;
            d.wait = 0.0;
        }
        return;
    }
    let Some(s) = session else { return };
    let i = d.step - 2;
    let Some(&(name, hold, cam, slot, buttons, board)) = SHOTS.get(i) else {
        d.wait += dt;
        if d.wait > 2.0 {
            println!("demo tapos: corrections {} ping {} ms", s.corrections, s.ping());
            exit.write(AppExit::Success);
        }
        return;
    };
    d.camera = cam.map(|(a, b)| Transform::from_translation(a).looking_at(b, Vec3::Y));
    d.board = board;
    if d.wait == 0.0 && slot < 4 {
        wish.slot = slot;
    }
    wish.buttons = buttons;
    if cam.is_none() {
        if s.me.is_none() {
            return; // hintayin ang respawn
        }
        if let (Some(p), Some(me)) = (nearest(&s), s.me) {
            let v = p - me.eye();
            wish.yaw = (-v.x).atan2(-v.z);
            wish.pitch = (v.y / v.length()).asin();
        }
    }
    d.wait += dt;
    if d.wait > hold {
        d.hot += 1;
        if d.hot == 4 {
            shot(&mut commands, &d.dir, name);
        }
        if d.hot > 5 {
            d.hot = 0;
            d.step += 1;
            d.wait = 0.0;
        }
    }
}

/// `--photo FOLDER [--only a,b]`: mga larawan ng mapa mula sa nakatakdang camera, walang laban.
#[derive(Resource)]
pub struct Photo {
    dir: String,
    only: Option<String>,
    i: usize,
    n: u32,
    warm: bool,
}
impl Photo {
    pub fn new(dir: String, only: Option<String>) -> Self {
        std::fs::create_dir_all(&dir).ok();
        Photo { dir, only, i: 0, n: 0, warm: false }
    }
}
const PHOTOS: &[(&str, Vec3, Vec3)] = &[
    ("labas", Vec3::new(-30.0, 6.5, 14.0), Vec3::new(0.0, 1.0, -4.0)),
    ("lane", Vec3::new(-24.0, 1.65, -14.5), Vec3::new(10.0, 1.9, -16.5)),
    ("spawn", Vec3::new(-23.5, 1.65, 3.4), Vec3::new(0.0, 2.2, 0.0)),
    ("loob", Vec3::new(-9.8, 1.9, 6.6), Vec3::new(3.0, 1.9, -3.5)),
    ("rays", Vec3::new(9.6, 1.65, -4.2), Vec3::new(-9.0, 2.6, 2.6)),
    ("puddle", Vec3::new(-28.5, 1.3, -6.6), Vec3::new(-15.0, 0.6, -14.0)),
    ("timog", Vec3::new(27.5, 1.65, 20.5), Vec3::new(4.0, 2.4, 16.0)),
    ("catwalk", Vec3::new(9.6, 4.6, -6.7), Vec3::new(-6.0, 2.2, 3.0)),
];
pub fn photo(mut p: ResMut<Photo>, lib: Res<Library>, mut commands: Commands, mut cam: Query<(&mut Transform, &mut Camera), With<crate::view::MainCam>>, mut exit: MessageWriter<AppExit>, frames: Res<bevy::diagnostic::FrameCount>, q: Query<Entity, With<crate::menu::MenuRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
    let wait = lib.loading() || frames.0 < 90;
    // huwag munang mag-render habang naglo-load: CPU lang ang gamit sa test
    if let Ok((_, mut c)) = cam.single_mut() {
        c.is_active = !wait;
    }
    if wait {
        return;
    }
    let Some((name, a, b)) = PHOTOS.get(p.i) else {
        p.n += 1;
        if p.n > 2 {
            exit.write(AppExit::Success);
        }
        return;
    };
    if p.only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == *name)) {
        p.i += 1;
        return;
    }
    if let Ok((mut t, _)) = cam.single_mut() {
        *t = Transform::from_translation(*a).looking_at(*b, Vec3::Y);
    }
    p.n += 1;
    // ang unang larawan ay maghihintay na ma-compile ang mga shader
    if !p.warm {
        p.warm = p.n >= 12;
        p.n = if p.warm { 1 } else { p.n };
        return;
    }
    if p.n == 3 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{name}.png", p.dir)));
    }
    if p.n >= 4 {
        p.i += 1;
        p.n = 0;
    }
}
