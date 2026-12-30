//! Update sa loob ng laro: tinitingnan ang GitHub sa pagbukas, kinukuha lang ang nagbagong files, saka nagre-restart.
use crate::assets::Library;
use crate::hud::{DIM, GOLD, INK, PAPER, RED, abs};
use crate::menu::{Act, Menu};
use crate::Screen;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;
use patch::{Manifest, Plan, Progress, Source, mb};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    /// Walang bago (o walang internet).
    #[default]
    None,
    /// May bagong bersyon; inaalam pa kung alin ang nagbago.
    Checking,
    Found,
    Loading,
    /// Nakahanda na: kailangan na lang mag-restart.
    Ready,
    Failed(String),
}
struct Shared {
    dir: PathBuf,
    stage: Mutex<Stage>,
    found: Mutex<Option<(Manifest, Plan)>>,
    p: Progress,
    src: Source,
}
impl Shared {
    fn set(&self, s: Stage) {
        *self.stage.lock().unwrap() = s;
    }
}
#[derive(Resource, Default)]
pub struct Update {
    s: Option<Arc<Shared>>,
    seen: Stage,
    /// Bilis ng download (bytes/s), pinakinis.
    speed: f32,
    last: u64,
}
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Bago magbukas ang laro: ituloy ang update na naputol sa pagkabit. Totoo kung kailangang magsara dahil bukas na ang bago.
pub fn resume() -> bool {
    let Some(d) = patch::home() else { return false };
    match patch::apply(&d) {
        Ok(true) => restart(&d),
        _ => {
            // baka nagsasara pa ang lumang laro: burahin ang tira nito mamaya
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(4));
                patch::clean(&d);
            });
            false
        }
    }
}
fn restart(d: &std::path::Path) -> bool {
    std::process::Command::new(d.join(patch::EXE)).current_dir(d).spawn().is_ok()
}

pub fn begin(mut u: ResMut<Update>) {
    // walang update kapag galing sa source (walang `assets` sa tabi ng program)
    let Some(dir) = patch::home() else { return };
    let s = Arc::new(Shared { dir, stage: default(), found: default(), p: default(), src: Source::default() });
    u.s = Some(s.clone());
    std::thread::spawn(move || {
        let Ok(Some(m)) = patch::latest(&s.src) else { return };
        if !patch::newer(&m.version, VERSION) {
            return;
        }
        *s.found.lock().unwrap() = Some((m.clone(), default()));
        s.set(Stage::Checking);
        match patch::plan(&s.dir, &m, &s.p) {
            Ok(p) => {
                *s.found.lock().unwrap() = Some((m, p));
                s.set(Stage::Found);
            }
            Err(e) => s.set(Stage::Failed(e)),
        }
    });
}
impl Update {
    /// Pindot sa button: i-download, o i-restart kapag handa na.
    pub fn press(&mut self) -> bool {
        let Some(s) = self.s.clone() else { return false };
        let now = s.stage.lock().unwrap().clone();
        match now {
            Stage::Found | Stage::Failed(_) => {
                let Some((m, p)) = s.found.lock().unwrap().clone() else { return false };
                if !patch::writable(&s.dir) {
                    s.set(Stage::Failed("Hindi makasulat sa folder ng laro. Ilipat ang laro sa ibang folder (huwag sa Program Files).".into()));
                    return false;
                }
                s.p.stop.store(false, Ordering::Relaxed);
                s.set(Stage::Loading);
                (self.speed, self.last) = (0.0, 0);
                std::thread::spawn(move || match patch::fetch(&s.dir, &m, &p, &s.src, &s.p) {
                    Ok(()) => s.set(Stage::Ready),
                    Err(_) if s.p.stop.load(Ordering::Relaxed) => s.set(Stage::Found),
                    Err(e) => s.set(Stage::Failed(e)),
                });
                false
            }
            Stage::Loading => {
                s.p.stop.store(true, Ordering::Relaxed);
                false
            }
            Stage::Ready => match patch::apply(&s.dir) {
                Ok(_) => restart(&s.dir),
                Err(e) => {
                    s.set(Stage::Failed(e));
                    false
                }
            },
            _ => false,
        }
    }
}

/// Pangunahing button: ginto kahit hindi nakatapat ang mouse.
#[derive(Component)]
pub struct Strong;
pub const STRONG: Color = Color::srgba(0.52, 0.38, 0.08, 0.96);
#[derive(Component)]
pub struct Card;
#[derive(Component)]
pub struct Bar;
#[derive(Component)]
pub struct Line;

/// Kahon sa kanang ibaba ng menu.
pub fn card(p: &mut ChildSpawnerCommands, u: &Update, lib: &Library) {
    let text = |p: &mut ChildSpawnerCommands, t: String, size: f32, c: Color| { p.spawn((Text::new(t), lib.text(size), TextColor(c))); };
    p.spawn(Node { right: px(18), bottom: px(12), ..abs() }).with_children(|p| text(p, format!("v{VERSION}"), 13.0, DIM));
    let Some(s) = &u.s else { return };
    let stage = s.stage.lock().unwrap().clone();
    if stage == Stage::None {
        return;
    }
    let Some((m, plan)) = s.found.lock().unwrap().clone() else { return };
    p.spawn((Card, Node { right: px(36), bottom: px(44), width: px(390), flex_direction: FlexDirection::Column, row_gap: px(9), padding: UiRect::all(px(18)), border: UiRect::left(px(3)), ..abs() }, BackgroundColor(INK.with_alpha(0.86)), BorderColor::all(GOLD))).with_children(|p| {
        p.spawn((Text::new(format!("BAGONG BERSYON  {}", m.version)), lib.title(25.0), TextColor(PAPER)));
        for n in m.notes.iter().take(5) {
            text(p, format!("- {n}"), 14.0, DIM);
        }
        let bar = |p: &mut ChildSpawnerCommands| {
            p.spawn((Node { width: percent(100), height: px(12), margin: UiRect::top(px(4)), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.13)))).with_children(|p| {
                p.spawn((Bar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(GOLD)));
            });
            p.spawn((Line, Text::new(""), lib.text(15.0), TextColor(PAPER)));
        };
        let button = |p: &mut ChildSpawnerCommands, t: String, strong: bool| {
            let c = if strong { STRONG } else { Color::srgba(0.13, 0.15, 0.14, 0.92) };
            let mut e = p.spawn((Button, Hovered::default(), Act::Update, Node { padding: UiRect::axes(px(16), px(10)), justify_content: JustifyContent::Center, ..default() }, BackgroundColor(c), BorderColor::all(GOLD)));
            e.with_children(|p| text(p, t, 18.0, PAPER));
            if strong {
                e.insert(Strong);
            }
        };
        match stage {
            Stage::Checking | Stage::None => bar(p),
            Stage::Found => {
                text(p, if plan.bytes == 0 { "Na-download na. Ikakabit na lang.".into() } else { format!("Ang mga nagbago lang ang ida-download: {}.", mb(plan.bytes)) }, 15.0, PAPER);
                button(p, format!("I-UPDATE  ({})", mb(plan.bytes)), true);
            }
            Stage::Loading => {
                bar(p);
                button(p, "Kanselahin".into(), false);
            }
            Stage::Ready => {
                text(p, "Handa na ang update.".into(), 15.0, PAPER);
                button(p, "I-RESTART ANG LARO".into(), true);
            }
            Stage::Failed(e) => {
                text(p, e, 15.0, RED);
                button(p, "Subukan ulit".into(), true);
            }
        }
    });
}

/// Galaw ng progress bar, at kusang restart kapag tapos na habang nasa menu.
pub fn show(mut u: ResMut<Update>, mut m: ResMut<Menu>, time: Res<Time<Real>>, screen: Res<State<Screen>>, mut bar: Query<&mut Node, With<Bar>>, mut line: Query<&mut Text, With<Line>>, mut exit: MessageWriter<AppExit>, mut commands: Commands, mut held: Local<f32>, cover: Query<(), With<crate::menu::Cover>>) {
    let u = &mut *u;
    let Some(s) = u.s.clone() else { return };
    let stage = s.stage.lock().unwrap().clone();
    let (done, all) = (s.p.done.load(Ordering::Relaxed), s.p.all.load(Ordering::Relaxed));
    if stage != u.seen {
        *held = 0.0;
        let was = std::mem::replace(&mut u.seen, stage.clone());
        m.redraw();
        // nasa menu lang: huwag putulin ang laban
        if stage == Stage::Ready && was == Stage::Loading && *screen.get() == Screen::Menu {
            if u.press() {
                exit.write(AppExit::Success);
            }
            return;
        }
    }
    // pansubok: kusang pindutin, at kunan ng larawan ang bawat yugto
    if let Ok(dir) = std::env::var("KMP_PINDUTIN") && cover.is_empty() && time.elapsed_secs() > 5.0 {
        *held += time.delta_secs();
        let name = format!("{dir}/{}.png", match &stage { Stage::Checking => "1_tingin", Stage::Found => "2_meron", Stage::Loading => "3_kuha", Stage::Ready => "4_handa", _ => "0" });
        if stage != Stage::None && !std::path::Path::new(&name).exists() && *held > if stage == Stage::Loading { 2.0 } else { 0.4 } {
            commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(name));
        } else if stage == Stage::Found && *held > 6.0 {
            u.press();
            *held = 0.0;
        }
    }
    let part = s.p.part().clamp(0.0, 1.0);
    if let Ok(mut n) = bar.single_mut() {
        n.width = percent(part * 100.0);
    }
    if stage == Stage::Loading {
        let dt = time.delta_secs().max(1e-3);
        let now = done.saturating_sub(u.last) as f32 / dt;
        u.last = done;
        u.speed += (now - u.speed) * (1.0 - (-1.2 * dt).exp());
    }
    if let Ok(mut t) = line.single_mut() {
        let v = match stage {
            Stage::Checking => format!("Tinitingnan ang mga file...  {:.0}%", part * 100.0),
            Stage::Loading if done >= all => "Tinatapos...".into(),
            Stage::Loading => {
                let left = all.saturating_sub(done) as f32 / u.speed.max(1.0);
                let left = if u.speed < 1000.0 || left > 5999.0 { String::new() } else if left >= 60.0 { format!("    {:.0} min pa", (left / 60.0).ceil()) } else { format!("    {:.0} seg pa", left.ceil()) };
                format!("{:.0}%    {} / {}    {}/s{left}", part * 100.0, mb(done), mb(all), mb(u.speed as u64))
            }
            _ => String::new(),
        };
        if t.0 != v {
            t.0 = v;
        }
    }
}
