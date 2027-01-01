#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::type_complexity, clippy::too_many_arguments)]
mod assets;
mod buhok;
mod bc;
mod cars;
mod demo;
mod fpv;
mod fx;
mod gait;
mod ganda;
mod bomba;
mod hagis;
mod hud;
mod isla;
mod krate;
mod lambot;
mod laro;
mod lipad;
mod menu;
mod nettest;
mod panahon;
mod rig;
mod session;
mod shockwave;
mod gusali;
mod sira;
mod settings;
mod soldiers;
mod update;
mod view;
mod voice;
mod yupi;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    #[default]
    Menu,
    Playing,
}

/// Mga estado kung saan hindi dapat gumalaw ang player.
#[derive(Resource, Default)]
pub struct Typing {
    pub paused: bool,
    pub chat: bool,
    pub text: String,
}

/// Isulat sa crash.txt, katabi ng laro, kung bakit ito nagsara.
pub fn crash(note: &str) {
    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    std::fs::write(dir.join("crash.txt"), format!("Kampilan {}\n{note}\n", env!("CARGO_PKG_VERSION"))).ok();
}

fn main() {
    // walang console sa Windows, kaya isulat sa file ang dahilan kapag nag-crash
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        crash(&format!("{i}\n{}", std::backtrace::Backtrace::force_capture()));
        old(i);
    }));
    let args: Vec<String> = std::env::args().collect();
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    if let Some(t) = opt("--nettest-ticket") {
        nettest::ticket(t);
        return;
    }
    if args.iter().any(|a| a == "--nettest-ride") {
        nettest::ride();
        return;
    }
    if args.iter().any(|a| a == "--nettest") {
        nettest::run();
        return;
    }
    // ituloy ang update na naputol, bago basahin ang anumang file ng laro
    if args.len() == 1 && update::resume() {
        return;
    }
    let demo = opt("--demo");
    let photo = opt("--photo");
    let still = photo.is_some() || demo.is_some() || (opt("--demo-ride").is_some() || opt("--demo-galaw").is_some()) || (opt("--demo-armas").or(opt("--demo-tanke")).or(opt("--demo-wasak")).or(opt("--demo-drone"))).is_some() || opt("--demo-menu").is_some();
    let mut settings = if still { settings::Settings { quality: match opt("--quality").as_deref() { Some("low") => settings::Quality::Low, Some("high") => settings::Quality::High, Some("ultra") => settings::Quality::Ultra, _ => settings::Quality::Medium }, detected: true, render: knob("RENDER", 1.0), ..default() } } else { settings::Settings::load() };

    if still {
        settings.fx = settings::Effects::of(settings.quality);
        settings.third = args.iter().any(|a| a == "--third");
        if let Some(f) = opt("--fx") {
            // --fx soft,ao,grade : ito lang ang bukas; --fx wala: sarado lahat
            settings.fx = settings::Effects::of(settings::Quality::Low);
            for (i, n) in ["soft", "ao", "sss", "reflect", "gpu", "volume", "blur", "grade", "bloom", "shock", "hair"].iter().enumerate() {
                *settings.fx.at(i) = f.split(',').any(|x| x == *n || x == "lahat");
            }
        }
    }

    let mut app = App::new();
    if still {
        app.insert_resource(demo::Still);
    }
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Kampilan".into(),
            resolution: if std::env::var("HALF").is_ok() { WindowResolution::new(960, 540) } else { WindowResolution::new(1280, 720) },
            present_mode: PresentMode::AutoNoVsync,
            ..default()
        }),
        ..default()
    }).set(hilo()))
    .init_state::<Screen>()
    .add_plugins((isla::IslaPlugin, panahon::PanahonPlugin, ganda::GandaPlugin, fpv::FpvPlugin))
    .insert_resource(ClearColor(Color::srgb(0.10, 0.11, 0.12)))
    .insert_resource(settings)
    .init_resource::<Typing>()
    .init_resource::<menu::Menu>()
    .init_resource::<update::Update>()
    .init_resource::<session::Wish>()
    .init_resource::<session::Eye>()
    .init_resource::<session::Notice>()
    .init_resource::<view::Feel>()
    .init_resource::<lambot::Falls>()
    .init_resource::<yupi::Putok>()
    .init_resource::<view::BigMap>()
    .init_resource::<rig::Grips>()
    .init_resource::<fx::Holes>()
    .init_resource::<sira::Sirain>()
    .init_resource::<gusali::Wasak>()
    .init_resource::<voice::Talk>()
    .init_resource::<session::Hall>()
    .init_resource::<lipad::Balas>()
    .init_resource::<lipad::Tutok>()
    .add_message::<lipad::Whiz>()
    .add_message::<session::GameMsg>()
    .add_message::<menu::Click>()
    .add_observer(menu::on_activate)
    .add_systems(Startup, ((assets::load, fx::load_sounds, fx::setup, cars::load, yupi::begin), (view::setup, hud::spawn)).chain())
    .add_systems(PreUpdate, (session::hall, session::receive).chain())
    .add_systems(
        Update,
        (
            (menu::pause, menu::keyboard.run_if(menu_open), menu::clicks, menu::replies, menu::hover, hud::chat).chain(),
            (view::controls, session::predict).chain(),
            (cars::sync, cars::index, cars::animate, yupi::damage, yupi::debris, yupi::show, cars::sounds, voice::update).chain(),
            (lambot::listen, soldiers::squad, soldiers::sync, soldiers::index, soldiers::animate, soldiers::own, soldiers::dummies, buhok::galaw, soldiers::blobs, soldiers::loot).chain(),
            ((fpv::look, view::camera, fpv::drones).chain(), view::index_nodes, view::spawn_benda, view::viewmodel, (hagis::iguhit, bomba::sync), view::own_effects, view::own_steps, soldiers::events, lipad::fly, lipad::aim, lipad::tubes, krate::sync, fx::alon, fx::pelikula, fx::frags, fx::fires, fx::wicks).chain(),
            (sira::update, gusali::update, sira::galaw, isla::kable, gusali::galaw, sira::sigaan).chain(),
            (hud::events, hud::whizzes, hud::expire, hud::texts, hud::marks, hud::mils, hud::maps, hud::tags, hud::kanyon, hud::silip, hud::board, (laro::show, laro::marka, laro::balita, laro::mundo, laro::saan, laro::bandila, laro::titik), hud_visible).chain(),
            update::show,
            menu::draw,
            menu::cover,
        )
            .chain(),
    )
    .add_systems(Update, (assets::mipmaps, assets::dress, assets::sun_quality, view::loops, view::detect, view::quality, view::cursor, fx::update, fx::volume, settings::autosave, hud::fit, view::resolution, view::adapt))
    .add_systems(Last, view::pace);
    if photo.is_some() || demo.is_some() || ((opt("--demo-ride").is_some() || opt("--demo-galaw").is_some()) || (opt("--demo-armas").or(opt("--demo-tanke")).or(opt("--demo-wasak")).or(opt("--demo-drone"))).is_some()) {
        // mabagal ang bawat frame sa test machine; maliliit na hakbang para natural ang usok
        app.world_mut().resource_mut::<Time<Virtual>>().set_max_delta(std::time::Duration::from_millis(60));
    }
    if !still || std::env::var("KMP_UPDATE").is_ok() {
        app.add_systems(Startup, update::begin);
    }
    if let Some(dir) = photo {
        app.add_systems(Update, ((cars::parade, cars::tikas), krate::samples));
        app.insert_resource(demo::Photo::new(dir, opt("--only"))).add_systems(PostUpdate, demo::photo.before(TransformSystems::Propagate));
    }
    if let Some(dir) = opt("--demo-ride").or(opt("--demo-armas")).or(opt("--demo-tanke")).or(opt("--demo-wasak")).or(opt("--demo-drone")).or(opt("--demo-galaw")) {
        let mut t = demo::Trip::default();
        t.armas = opt("--demo-armas").is_some();
        t.lipad = opt("--demo-drone").is_some();
        t.galaw = opt("--demo-galaw").is_some();
        t.wasak = opt("--demo-wasak").is_some();
        t.tanke = opt("--demo-tanke").is_some();
        t.third = args.iter().any(|a| a == "--third");
        app.insert_resource(demo::Demo::new(dir, None)).insert_resource(t).add_systems(Update, demo::trip.before(session::predict));
    }
    if let Some(dir) = opt("--demo-menu") {
        if let Some(a) = opt("--address") {
            app.world_mut().resource_mut::<settings::Settings>().address = a;
        }
        app.insert_resource(demo::Demo::new(dir.clone(), None)).insert_resource(demo::Pindot::new(dir)).add_systems(Update, demo::pindot.before(menu::clicks));
    }
    if let Some(dir) = demo {
        app.insert_resource(demo::Demo::new(dir, opt("--connect"))).add_systems(Update, demo::run.before(session::predict));
    }
    if std::env::var("KMP_DEBUGUI").is_ok() {
        app.add_systems(Update, |q: Query<(Entity, &ComputedNode, &InheritedVisibility, &bevy::ui::ComputedUiTargetCamera, &GlobalZIndex)>, f: Res<bevy::diagnostic::FrameCount>| {
            if f.0 % 20 == 0 {
                for (e, n, v, c, z) in &q {
                    println!("UI {} {e} {:?} {} {:?} z{}", f.0, n.size(), v.get(), c.get(), z.0);
                }
            }
        });
    }
    if std::env::var("KMP_PROF").is_ok() {
        prof(&mut app);
    }
    app.run();
}

/// `KMP_PROF=1`: ilang ms ang bawat yugto ng isang frame sa CPU.
fn prof(app: &mut App) {
    use bevy::app::MainScheduleOrder;
    use bevy::ecs::schedule::ScheduleLabel;
    use std::time::Instant;
    #[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
    struct Mark(u8);
    #[derive(Resource)]
    struct Clock(Instant, [f64; 6], u32);
    app.insert_resource(Clock(Instant::now(), [0.0; 6], 0));
    for k in 0..6u8 {
        app.add_systems(Mark(k), move |mut c: ResMut<Clock>, q: Query<(), With<Mesh3d>>, v: Query<&ViewVisibility, With<Mesh3d>>| {
            let now = Instant::now();
            let ms = now.duration_since(c.0).as_secs_f64() * 1000.0;
            c.0 = now;
            c.1[k as usize] += ms;
            if k == 5 {
                c.2 += 1;
                if c.2 == 120 {
                    println!("ms: render/hintay {:.2} pre {:.2} update {:.2} post {:.2} last {:.2}   mesh {} kita {}", c.1[0] / 120.0, c.1[1] / 120.0, c.1[2] / 120.0, c.1[3] / 120.0, c.1[4] / 120.0, q.iter().count(), v.iter().filter(|v| v.get()).count());
                    (c.1, c.2) = ([0.0; 6], 0);
                }
            }
        });
    }
    let mut o = app.world_mut().resource_mut::<MainScheduleOrder>();
    o.insert_before(First, Mark(0));
    o.insert_after(PreUpdate, Mark(1));
    o.insert_after(Update, Mark(2));
    o.insert_after(PostUpdate, Mark(3));
    o.insert_after(Last, Mark(4));
    o.insert_after(Mark(4), Mark(5));
}

/// `KMP_HILO=8`: ganito karaming thread kahit kakaunti ang core, para lumabas ang mga gulo sa pagkakasabay.
fn hilo() -> bevy::app::TaskPoolPlugin {
    std::env::var("KMP_HILO").ok().and_then(|n| n.parse().ok()).map_or(default(), |n| bevy::app::TaskPoolPlugin { task_pool_options: bevy::app::TaskPoolOptions::with_num_threads(n) })
}

fn menu_open(t: Res<Typing>, s: Res<State<Screen>>) -> bool {
    t.paused || *s.get() == Screen::Menu
}

fn hud_visible(fpv: Res<fpv::Goggles>, s: Res<State<Screen>>, session: Option<Res<session::Session>>, mut q: Query<&mut Visibility, With<hud::HudRoot>>, demo: Option<Res<demo::Demo>>) {
    let show = *s.get() == Screen::Playing && session.is_some() && demo.is_none_or(|d| d.camera.is_none()) && !fpv.on();
    for mut v in &mut q {
        v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Pang-tune habang dine-develop: `KMP_EXPOSURE=1.2 ./client --photo ...`
pub fn knob(name: &str, default: f32) -> f32 {
    std::env::var(format!("KMP_{name}")).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}
