#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::type_complexity, clippy::too_many_arguments)]
mod assets;
mod bc;
mod demo;
mod fx;
mod hud;
mod menu;
mod nettest;
mod session;
mod settings;
mod soldiers;
mod view;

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
    pub loadout: bool,
    pub text: String,
}

fn main() {
    // walang console sa Windows, kaya isulat sa file ang dahilan kapag nag-crash
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
        std::fs::write(dir.join("crash.txt"), format!("Kampilan {}\n{i}\n{}", env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture())).ok();
        old(i);
    }));
    let args: Vec<String> = std::env::args().collect();
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    if let Some(t) = opt("--nettest-ticket") {
        nettest::ticket(t);
        return;
    }
    if args.iter().any(|a| a == "--nettest") {
        nettest::run();
        return;
    }
    let demo = opt("--demo");
    let photo = opt("--photo");
    let settings = if demo.is_some() || photo.is_some() { settings::Settings { quality: match opt("--quality").as_deref() { Some("low") => settings::Quality::Low, Some("high") => settings::Quality::High, Some("ultra") => settings::Quality::Ultra, _ => settings::Quality::Medium }, detected: true, ..default() } } else { settings::Settings::load() };

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Kampilan".into(),
            resolution: if std::env::var("HALF").is_ok() { WindowResolution::new(960, 540) } else { WindowResolution::new(1280, 720) },
            present_mode: PresentMode::AutoNoVsync,
            ..default()
        }),
        ..default()
    }))
    .init_state::<Screen>()
    .insert_resource(ClearColor(Color::srgb(0.7, 0.72, 0.74)))
    .insert_resource(settings)
    .init_resource::<Typing>()
    .init_resource::<menu::Menu>()
    .init_resource::<session::Wish>()
    .init_resource::<session::Eye>()
    .init_resource::<session::Notice>()
    .init_resource::<view::Feel>()
    .init_resource::<fx::Holes>()
    .add_message::<session::GameMsg>()
    .add_message::<menu::Click>()
    .add_observer(menu::on_activate)
    .add_systems(Startup, ((assets::load, fx::load_sounds, fx::setup), (view::setup, hud::spawn)).chain())
    .add_systems(PreUpdate, session::receive)
    .add_systems(
        Update,
        (
            (menu::pause, menu::keyboard.run_if(menu_open), menu::clicks, menu::replies, menu::hover, hud::chat_and_loadout).chain(),
            (view::controls, session::predict).chain(),
            (soldiers::sync, soldiers::index, soldiers::animate, soldiers::blobs).chain(),
            (view::camera, view::index_nodes, view::sleeves, view::viewmodel, view::own_effects, view::own_steps, soldiers::events, fx::frags).chain(),
            (hud::events, hud::expire, hud::texts, hud::marks, hud::radar, hud::tags, hud::board, hud_visible).chain(),
            menu::draw,
            menu::cover,
        )
            .chain(),
    )
    .add_systems(Update, (assets::mipmaps, assets::lightmaps, assets::dress, assets::apply_quality, assets::reveal, view::detect, view::quality, view::cursor, fx::update, fx::volume, settings::autosave));
    if let Some(dir) = photo {
        app.insert_resource(demo::Photo::new(dir, opt("--only"))).add_systems(PostUpdate, demo::photo.before(TransformSystems::Propagate));
    }
    if let Some(dir) = demo {
        app.insert_resource(demo::Demo::new(dir, opt("--connect"))).add_systems(Update, demo::run.before(session::predict));
    }
    app.run();
}

fn menu_open(t: Res<Typing>, s: Res<State<Screen>>) -> bool {
    t.paused || *s.get() == Screen::Menu
}

fn hud_visible(s: Res<State<Screen>>, session: Option<Res<session::Session>>, mut q: Query<&mut Visibility, With<hud::HudRoot>>, demo: Option<Res<demo::Demo>>) {
    let show = *s.get() == Screen::Playing && session.is_some() && demo.is_none_or(|d| d.camera.is_none());
    for mut v in &mut q {
        v.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Pang-tune habang dine-develop: `KMP_EXPOSURE=1.2 ./client --photo ...`
pub fn knob(name: &str, default: f32) -> f32 {
    std::env::var(format!("KMP_{name}")).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}
