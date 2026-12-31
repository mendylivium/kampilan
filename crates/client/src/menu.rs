use crate::assets::Library;
use crate::hud::{DIM, GOLD, INK, PAPER, RED, abs};
use crate::isla::{Isla, Kits};
use crate::session::{Hall, Join, Notice, Session, connect};
use crate::settings::{Effects, Quality, Settings, Voice};
use crate::{Screen, Typing};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use shared::{ANY_MAP, KLASE, LOOKS, Laro, SMALL_MAX, net::{ClientMsg, MAX_PLAYERS, Phase, RoomReq, Rules, api}};
use std::sync::{Mutex, mpsc};

#[derive(Message)]
pub struct Click(pub Entity);
pub fn on_activate(a: On<Activate>, mut w: MessageWriter<Click>) {
    w.write(Click(a.entity));
}
#[derive(Component)]
pub struct MenuRoot;
#[derive(Component, Clone, Debug, PartialEq)]
pub enum Act {
    Go(Page), Practice(f32), Direct, Login, Register, Logout, Refresh, JoinServer(i64), Sens(f32), Vol(f32), Fov(f32), Qual, Full, Loot, Voice, VoiceVol(f32), Render(f32), Fps, Resume, Look(i8), Pili(u8), Squad(i8), Sky(i8), Leave, Quit,
    NewRoom, EnterRoom(u32), ByCode, Private, Seats(i8), Bots(i8), Skill(i8), Laro(i8), Mapa(i8), Klase(u8), Panig, Hangup, Start, Effect(u8), Third, Update,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Page {
    #[default]
    Main, Practice, Direct, Online, Settings, Rooms, Create, Effects, Tauhan, Klase,
}
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Name, Address, Master, User, Pass, Room, Code,
}

type Reply = Result<Got, String>;
enum Got {
    Session(api::Session),
    Servers(Vec<api::ServerRow>),
    Ticket(String),
}

#[derive(Resource)]
pub struct Menu {
    pub page: Page,
    /// Panahon sa Practice; None = random.
    pub sky: Option<shared::net::Sky>,
    /// Uri ng laro at mapa na pinili para sa Practice at sa gagawing room.
    pub laro: Laro,
    pub arena: u8,
    /// Room na gagawin: pangalan, private ba, dami ng tao, bots at husay nila.
    room: String,
    code: String,
    private: bool,
    seats: u8,
    bots: u8,
    skill: u8,
    /// Huling nakitang listahan, para iguhit muli kapag nagbago.
    seen: String,
    focus: Option<Field>,
    pass: String,
    account: Option<api::Session>,
    servers: Vec<api::ServerRow>,
    busy: bool,
    tx: mpsc::Sender<Reply>,
    rx: Mutex<mpsc::Receiver<Reply>>,
    pub dirty: bool,
    was_paused: bool,
    was_loading: bool,
}
impl Default for Menu {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Menu { page: Page::Main, sky: None, laro: Laro::Royale, arena: ANY_MAP, room: String::new(), code: String::new(), private: true, seats: 16, bots: 40, skill: 50, seen: String::new(), focus: None, pass: String::new(), account: None, servers: vec![], busy: false, tx, rx: Mutex::new(rx), dirty: true, was_paused: false, was_loading: true }
    }
}

fn field_mut<'a>(f: Field, s: &'a mut Settings, m: &'a mut Menu) -> &'a mut String {
    match f {
        Field::Name => &mut s.name,
        Field::Address => &mut s.address,
        Field::Master => &mut s.master,
        Field::User => &mut s.username,
        Field::Pass => &mut m.pass,
        Field::Room => &mut m.room,
        Field::Code => &mut m.code,
    }
}

fn call<T: serde::de::DeserializeOwned>(method: &str, url: String, token: Option<&str>, body: Option<serde_json::Value>) -> Result<T, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(8))).http_status_as_error(false).build().into();
    let auth = token.map(|t| format!("Bearer {t}"));
    let r = if method == "GET" {
        let mut q = agent.get(url);
        if let Some(a) = auth { q = q.header("authorization", a) }
        q.call()
    } else {
        let mut q = agent.post(url);
        if let Some(a) = auth { q = q.header("authorization", a) }
        q.send_json(body.unwrap_or(serde_json::json!({})))
    };
    let mut r = r.map_err(|_| "Cannot reach the master server.".to_string())?;
    let text = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(serde_json::from_str::<api::ApiError>(&text).map_or(format!("Error {}", r.status()), |e| e.error));
    }
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

impl Menu {
    pub fn redraw(&mut self) {
        self.dirty = true;
    }
    pub fn show_rooms(&mut self) {
        if !matches!(self.page, Page::Rooms | Page::Create) {
            self.page = Page::Rooms;
        }
        self.dirty = true;
    }
    pub fn back_to_address(&mut self) {
        self.page = Page::Direct;
        self.dirty = true;
    }
    fn spawn(&mut self, f: impl FnOnce() -> Reply + Send + 'static) {
        self.busy = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || drop(tx.send(f())));
    }
    fn refresh(&mut self, s: &Settings) {
        let base = s.master.trim_end_matches('/').to_string();
        self.spawn(move || call("GET", format!("{base}/v1/servers"), None, None).map(Got::Servers));
    }
}

pub fn replies(mut m: ResMut<Menu>, mut notice: ResMut<Notice>, s: Res<Settings>, mut commands: Commands, mut next: ResMut<NextState<Screen>>, isla: Res<Isla>) {
    let Ok(r) = m.rx.get_mut().unwrap().try_recv() else { return };
    m.busy = false;
    m.dirty = true;
    match r {
        Ok(Got::Session(a)) => {
            m.account = Some(a);
            m.pass.clear();
            notice.0.clear();
            m.refresh(&s);
        }
        Ok(Got::Servers(l)) => m.servers = l,
        Ok(Got::Ticket(t)) => enter(Join::Ticket(t), &mut commands, &mut next, &mut notice, &isla),
        Err(e) => notice.0 = e,
    }
}

pub fn enter(j: Join, commands: &mut Commands, next: &mut NextState<Screen>, notice: &mut Notice, isla: &Isla) {
    match connect(j, isla.0.clone()) {
        Ok(s) => {
            commands.insert_resource(s);
            notice.0.clear();
            next.set(Screen::Playing);
        }
        Err(e) => notice.0 = e,
    }
}

pub fn keyboard(mut keys: MessageReader<KeyboardInput>, mut m: ResMut<Menu>, mut s: ResMut<Settings>) {
    let Some(f) = m.focus else {
        keys.clear();
        return;
    };
    for k in keys.read().filter(|k| k.state.is_pressed()) {
        match &k.logical_key {
            Key::Enter | Key::Escape => m.focus = None,
            Key::Tab => m.focus = Some(match f { Field::User => Field::Pass, Field::Pass => Field::User, x => x }),
            Key::Backspace => drop(field_mut(f, &mut s, &mut m).pop()),
            _ => {
                if let Some(t) = &k.text {
                    let max = match f { Field::Name | Field::User => 16, Field::Code => 5, Field::Room => 24, _ => 80 };
                    let v = field_mut(f, &mut s, &mut m);
                    v.extend(t.chars().filter(|c| !c.is_control()));
                    while v.chars().count() > max { v.pop(); }
                    if f == Field::Code { *v = v.to_uppercase(); }
                }
            }
        }
        m.dirty = true;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn clicks(
    mut msgs: MessageReader<Click>, q: Query<(Option<&Act>, Option<&Field>)>, mut m: ResMut<Menu>, mut s: ResMut<Settings>, mut commands: Commands,
    mut next: ResMut<NextState<Screen>>, mut notice: ResMut<Notice>, mut typing: ResMut<Typing>, isla: Res<Isla>, mut exit: MessageWriter<AppExit>, mut sfx: crate::fx::Sfx, mut hall: ResMut<Hall>, session: Option<ResMut<Session>>, mut up: ResMut<crate::update::Update>,
) {
    let Some((act, field)) = msgs.read().last().and_then(|c| q.get(c.0).ok()) else { return };
    sfx.play("ui", 0.8, None);
    m.dirty = true;
    m.focus = field.copied();
    let Some(act) = act.cloned() else { return };
    let base = s.master.trim().trim_end_matches('/').to_string();
    match act {
        Act::Go(p) => {
            m.page = p;
            notice.0.clear();
            if p == Page::Online {
                m.refresh(&s);
            }
        }
        Act::Practice(skill) => enter(Join::Practice { bots: if m.laro.royale() { 40 } else { 12 }, skill, squad: if m.laro.royale() { s.squad.clamp(1, 4) as usize } else { 1 }, lobby: if m.laro.royale() { 14.0 } else { 6.0 }, sky: m.sky, laro: m.laro, arena: m.arena }, &mut commands, &mut next, &mut notice, &isla),
        Act::Direct => match connect(Join::Direct(s.address.clone()), isla.0.clone()) {
            Ok(x) => {
                hall.dial(x);
                notice.0.clear();
            }
            Err(e) => notice.0 = e,
        },
        Act::Hangup => {
            hall.close();
            notice.0.clear();
            m.page = Page::Direct;
        }
        Act::EnterRoom(id) => {
            notice.0.clear();
            hall.ask(RoomReq::Join { who: s.name.clone(), id });
        }
        Act::ByCode => {
            notice.0.clear();
            if m.code.chars().count() == 5 { hall.ask(RoomReq::Code { who: s.name.clone(), code: m.code.clone() }) } else { notice.0 = "A room code has five letters or numbers.".into() }
        }
        Act::NewRoom => {
            notice.0.clear();
            hall.ask(RoomReq::Create { who: s.name.clone(), rules: Rules { name: m.room.clone(), private: m.private, squad: s.squad.clamp(1, 4), max: m.seats, bots: m.bots, skill: m.skill, sky: m.sky, laro: m.laro, arena: m.arena } });
        }
        Act::Private => m.private = !m.private,
        Act::Seats(d) => { let top = if m.laro.royale() { MAX_PLAYERS as i16 } else { SMALL_MAX as i16 }; m.seats = (m.seats as i16 + d as i16).clamp(2, top) as u8 }
        Act::Bots(d) => { let (top, d) = if m.laro.royale() { (MAX_PLAYERS as i16, d as i16) } else { (SMALL_MAX as i16, d.signum() as i16 * 2) }; m.bots = (m.bots as i16 + d).clamp(0, top) as u8 }
        Act::Laro(d) => {
            let n = Laro::ALL.len() as i8;
            let old = m.laro;
            m.laro = Laro::ALL[(m.laro as i8 + d).rem_euclid(n) as usize];
            if old.royale() != m.laro.royale() { (m.seats, m.bots) = if m.laro.royale() { (16, 40) } else { (12, 12) } }
        }
        Act::Mapa(d) => {
            let n = isla.0.arenas.len() as i8 + 1;
            let i = if m.arena == ANY_MAP { 0 } else { m.arena as i8 + 1 };
            let i = (i + d).rem_euclid(n);
            m.arena = if i == 0 { ANY_MAP } else { i as u8 - 1 };
        }
        Act::Klase(k) => s.klase = k,
        Act::Panig => {
            if let Some(mut x) = session {
                x.send(ClientMsg::Panig);
            }
            typing.paused = false;
        }
        Act::Skill(d) => m.skill = (m.skill as i16 + d as i16).clamp(0, 100) as u8,
        Act::Start => {
            if let Some(mut x) = session {
                x.send(ClientMsg::Room(RoomReq::Start));
            }
            typing.paused = false;
        }
        Act::Login | Act::Register => {
            if !m.busy {
                let path = if act == Act::Login { "login" } else { "register" };
                let body = serde_json::json!({ "username": s.username.trim(), "password": m.pass });
                m.spawn(move || call("POST", format!("{base}/v1/auth/{path}"), None, Some(body)).map(Got::Session));
            }
        }
        Act::Logout => m.account = None,
        Act::Refresh => m.refresh(&s),
        Act::JoinServer(id) => match &m.account {
            None => notice.0 = "Log in before joining.".into(),
            Some(a) => {
                let t = a.token.clone();
                m.spawn(move || call::<api::JoinTicket>("POST", format!("{base}/v1/servers/{id}/join"), Some(&t), None).map(|t| Got::Ticket(t.token)));
            }
        },
        Act::Sens(d) => s.sensitivity = ((s.sensitivity + d) * 10.0).round().clamp(1.0, 50.0) / 10.0,
        Act::Vol(d) => s.volume = ((s.volume + d) * 10.0).round().clamp(0.0, 10.0) / 10.0,
        Act::Fov(d) => s.fov = (s.fov + d).clamp(70.0, 110.0),
        Act::Qual => {
            s.quality = match s.quality { Quality::Low => Quality::Medium, Quality::Medium => Quality::High, Quality::High => Quality::Ultra, Quality::Ultra => Quality::Low };
            // bagong antas, bagong ayos ng mga epekto
            s.fx = Effects::of(s.quality);
        }
        Act::Effect(i) => { let v = s.fx.at(i as usize); *v = !*v; }
        Act::Update => {
            if up.press() {
                exit.write(AppExit::Success);
            }
        }
        Act::Third => s.third = !s.third,
        Act::Full => s.fullscreen = !s.fullscreen,
        Act::Loot => s.autoloot = !s.autoloot,
        Act::Voice => s.voice = match s.voice { Voice::Off => Voice::Push, Voice::Push => Voice::Open, Voice::Open => Voice::Off },
        Act::VoiceVol(d) => s.voice_vol = ((s.voice_vol + d) * 10.0).round().clamp(0.0, 20.0) / 10.0,
        Act::Render(d) => s.render = ((s.render + d) * 20.0).round().clamp(10.0, 20.0) / 20.0,
        Act::Fps => s.fps = match s.fps { 0 => 30, 30 => 60, 60 => 90, 90 => 144, _ => 0 },
        Act::Resume => typing.paused = false,
        Act::Pili(k) => s.look = k,
        Act::Look(d) => s.look = (s.look as i8 + d).rem_euclid(LOOKS.len() as i8) as u8,
        Act::Sky(d) => {
            use shared::net::Sky;
            let n = Sky::ALL.len() as i8 + 1;
            let i = m.sky.and_then(|x| Sky::ALL.iter().position(|y| *y == x)).map_or(0, |i| i as i8 + 1);
            let i = (i + d).rem_euclid(n);
            m.sky = if i == 0 { None } else { Some(Sky::ALL[i as usize - 1]) };
            m.dirty = true;
        }
        Act::Squad(d) => s.squad = (s.squad as i8 + d).clamp(1, 4) as u8,
        Act::Leave => {
            typing.paused = false;
            // server na maraming room: bumalik sa listahan sa halip na maputol
            commands.queue(|w: &mut World| {
                if let Some(x) = w.remove_resource::<Session>() {
                    w.resource_scope(|_, mut h: Mut<Hall>| crate::session::leave_room(x, &mut h));
                }
            });
            next.set(Screen::Menu);
        }
        Act::Quit => drop(exit.write(AppExit::Success)),
    }
}

pub fn hover(mut q: Query<(&Hovered, &mut BackgroundColor, Has<crate::update::Strong>), (Changed<Hovered>, With<Act>)>) {
    for (i, mut b, strong) in &mut q {
        b.0 = if strong { if i.get() { Color::srgba(0.68, 0.50, 0.12, 0.98) } else { crate::update::STRONG } } else if !i.get() { BTN } else { Color::srgba(0.46, 0.36, 0.14, 0.95) };
    }
}
const BTN: Color = Color::srgba(0.13, 0.15, 0.14, 0.92);

pub fn pause(keys: Res<ButtonInput<KeyCode>>, mut t: ResMut<Typing>, screen: Res<State<Screen>>, mut m: ResMut<Menu>) {
    if *screen.get() == Screen::Playing && keys.just_pressed(KeyCode::Escape) && !t.chat && m.focus.is_none() {
        t.paused = !t.paused;
        m.page = Page::Main;
        m.dirty = true;
    }
}

pub fn draw(up: Res<crate::update::Update>, mut commands: Commands, mut m: ResMut<Menu>, s: Res<Settings>, notice: Res<Notice>, screen: Res<State<Screen>>, typing: Res<Typing>, hall: Res<Hall>, session: Option<Res<Session>>, lib: Res<Library>, (kits, server, isla): (Res<Kits>, Res<AssetServer>, Res<Isla>), old: Query<Entity, With<MenuRoot>>, demo: Option<Res<crate::demo::Demo>>) {
    let playing = *screen.get() == Screen::Playing;
    let show = (!playing || typing.paused) && demo.is_none_or(|d| d.menu);
    if !(m.dirty || notice.is_changed() || screen.is_changed() || typing.paused != m.was_paused || (lib.loading() || !kits.ready()) != m.was_loading) {
        return;
    }
    m.dirty = false;
    m.was_paused = typing.paused;
    m.was_loading = lib.loading() || !kits.ready();
    for e in &old {
        commands.entity(e).despawn();
    }
    if !show {
        return;
    }
    let button = |p: &mut ChildSpawnerCommands, t: &str, a: Act, w: f32| {
        p.spawn((Button, Hovered::default(), a, Node { min_width: px(w), padding: UiRect::axes(px(16), px(9)), border: UiRect::left(px(3)), ..default() }, BackgroundColor(BTN), BorderColor::all(GOLD))).with_children(|p| { p.spawn((Text::new(t), lib.text(18.0), TextColor(PAPER))); });
    };
    let text = |p: &mut ChildSpawnerCommands, t: String, size: f32, c: Color| { p.spawn((Text::new(t), lib.text(size), TextColor(c))); };
    let input = |p: &mut ChildSpawnerCommands, name: &str, f: Field| {
        let on = m.focus == Some(f);
        let v = match f { Field::Name => s.name.clone(), Field::Address => s.address.clone(), Field::Master => s.master.clone(), Field::User => s.username.clone(), Field::Pass => "*".repeat(m.pass.chars().count()), Field::Room => m.room.clone(), Field::Code => m.code.clone() };
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(3), ..default() }).with_children(|p| {
            text(p, name.into(), 13.0, DIM);
            p.spawn((Button, Hovered::default(), f, Node { width: px(300), min_height: px(38), padding: UiRect::axes(px(10), px(7)), border: UiRect::all(px(1)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), BorderColor::all(if on { GOLD } else { DIM.with_alpha(0.4) }))).with_children(|p| text(p, if on { format!("{v}|") } else { v }, 17.0, PAPER));
        });
    };
    let malaki = |n: &str| format!("{}{}", n[..1].to_uppercase(), &n[1..]);
    // larawan ng tauhan; ang napili ay may gintong gilid
    let kard = |p: &mut ChildSpawnerCommands, k: usize, w: f32, pili: bool| {
        let on = s.look as usize == k;
        let mut c = p.spawn((Node { width: px(w), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, border: UiRect::all(px(2)), padding: UiRect::bottom(px(if pili { 5 } else { 0 })), ..default() }, BackgroundColor(BTN), BorderColor::all(if on { GOLD } else { Color::srgba(1.0, 1.0, 1.0, 0.10) })));
        if pili {
            c.insert((Button, Hovered::default(), Act::Pili(k as u8)));
        }
        c.with_children(|p| {
            p.spawn((Node { width: px(w - 4.0), height: px((w - 4.0) * 1.267), ..default() }, ImageNode::new(server.load(format!("ui/mukha_{}.webp", LOOKS[k].0))), Pickable::IGNORE));
            if pili {
                p.spawn((Text::new(malaki(LOOKS[k].0)), lib.text(16.0), TextColor(if on { GOLD } else { PAPER }), Pickable::IGNORE));
            }
        });
    };
    let step = |p: &mut ChildSpawnerCommands, name: &str, v: String, a: Act, b: Act| {
        p.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|p| {
            p.spawn(Node { width: px(118), ..default() }).with_children(|p| text(p, name.into(), 16.0, DIM));
            button(p, "-", a, 0.0);
            p.spawn(Node { width: px(if name == "Mode" { 172 } else { 92 }), justify_content: JustifyContent::Center, ..default() }).with_children(|p| text(p, v, 18.0, PAPER));
            button(p, "+", b, 0.0);
        });
    };
    // uri ng laro at mapa
    let mode = |p: &mut ChildSpawnerCommands| {
        step(p, "Mode", m.laro.name().into(), Act::Laro(-1), Act::Laro(1));
        text(p, m.laro.about().into(), 13.0, DIM);
        if !m.laro.royale() {
            step(p, "Map", isla.0.arenas.get(m.arena as usize).map_or("Random".into(), |a| a.name.clone()), Act::Mapa(-1), Act::Mapa(1));
        }
    };
    commands.spawn((MenuRoot, GlobalZIndex(10), Node { width: percent(100), height: percent(100), ..abs() }, BackgroundColor(if playing { Color::srgba(0.0, 0.0, 0.0, 0.5) } else { Color::NONE }))).with_children(|r| {
        r.spawn((Node { height: percent(100), width: px(if matches!(m.page, Page::Online | Page::Rooms) { 660 } else if matches!(m.page, Page::Tauhan | Page::Klase) { 780 } else if matches!(m.page, Page::Practice | Page::Create) { 470 } else { 400 }), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, padding: UiRect::axes(px(48), px(30)), row_gap: px(if m.page == Page::Settings { 6 } else { 9 }), ..default() }, BackgroundColor(INK.with_alpha(0.80)))).with_children(|p| {
            p.spawn((Text::new("KAMPILAN"), lib.title(if m.page == Page::Settings { 38.0 } else { 66.0 }), TextColor(PAPER)));
            p.spawn(Node { margin: UiRect::bottom(px(if m.page == Page::Settings { 0 } else { 14 })), ..default() }).with_children(|p| text(p, if m.was_loading { "Loading the island...".into() } else { "Isla Kampilan".into() }, 15.0, DIM));
            match m.page {
                Page::Main if playing => {
                    if let Some(x) = session.as_ref().filter(|x| x.room.is_some()) {
                        let g = x.room.as_ref().unwrap();
                        text(p, g.name.clone(), 20.0, GOLD);
                        if let Some(c) = &g.code {
                            text(p, format!("Code for your friends:  {c}"), 18.0, PAPER);
                        }
                        if g.host && x.phase == Phase::Lobby {
                            button(p, "Start the match", Act::Start, 280.0);
                        }
                    }
                    button(p, "Resume", Act::Resume, 280.0);
                    if let Some(x) = session.as_ref().filter(|x| !x.royale()) {
                        button(p, "Choose a loadout", Act::Go(Page::Klase), 280.0);
                        if x.laban.laro.teams() { button(p, "Switch team", Act::Panig, 280.0); }
                    }
                    button(p, "Choose a character", Act::Go(Page::Tauhan), 280.0);
                    button(p, "Settings", Act::Go(Page::Settings), 280.0);
                    button(p, "Leave the match", Act::Leave, 280.0);
                }
                Page::Main => {
                    input(p, "Your name", Field::Name);
                    let k = (s.look as usize).min(LOOKS.len() - 1);
                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(12), ..default() }).with_children(|p| {
                        kard(p, k, 78.0, false);
                        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }).with_children(|p| {
                            text(p, format!("{}, {}", malaki(LOOKS[k].0), if LOOKS[k].1 { "female" } else { "male" }), 18.0, PAPER);
                            button(p, "Choose a character", Act::Go(Page::Tauhan), 208.0);
                        });
                    });
                    button(p, "Practice with bots", Act::Go(Page::Practice), 300.0);
                    button(p, "Play online (rooms)", if hall.open { Act::Go(Page::Rooms) } else { Act::Go(Page::Direct) }, 300.0);
                    button(p, "Server list", Act::Go(Page::Online), 300.0);
                    button(p, "Settings", Act::Go(Page::Settings), 300.0);
                    button(p, "Quit", Act::Quit, 300.0);
                }
                Page::Tauhan => {
                    text(p, if playing { "Changes in the lobby, or in the next match." } else { "Click the character you want." }.into(), 15.0, DIM);
                    for row in [false, true] {
                        text(p, if row { "Female" } else { "Male" }.into(), 16.0, GOLD);
                        p.spawn(Node { column_gap: px(10), ..default() }).with_children(|p| {
                            for (k, _) in LOOKS.iter().enumerate().filter(|l| l.1.1 == row) {
                                kard(p, k, 124.0, true);
                            }
                        });
                    }
                    button(p, "Back", Act::Go(Page::Main), 300.0);
                }
                Page::Klase => {
                    text(p, if playing { "You get it the next time you spawn. While dead, keys 1 to 8 pick one too." } else { "Your gear in every mode except Battle Royale." }.into(), 15.0, DIM);
                    for row in [0, 4] {
                        p.spawn(Node { column_gap: px(8), ..default() }).with_children(|p| {
                            for (k, c) in KLASE.iter().enumerate().skip(row).take(4) {
                                let on = s.klase as usize == k;
                                p.spawn((Button, Hovered::default(), Act::Klase(k as u8), Node { width: px(160), flex_direction: FlexDirection::Column, row_gap: px(2), padding: UiRect::axes(px(12), px(10)), border: UiRect::all(px(2)), ..default() }, BackgroundColor(BTN), BorderColor::all(if on { GOLD } else { Color::srgba(1.0, 1.0, 1.0, 0.10) }))).with_children(|p| {
                                    p.spawn((Text::new(c.0), lib.text(18.0), TextColor(if on { GOLD } else { PAPER }), Pickable::IGNORE));
                                    p.spawn((Text::new(format!("{} + {}\n{}\nVest {}   Helmet {}", c.1.stats().name, c.2.stats().name, c.1.stats().desc, c.3, c.4)), lib.text(12.0), TextColor(DIM), Pickable::IGNORE));
                                });
                            }
                        });
                    }
                    button(p, "Back", Act::Go(if playing { Page::Main } else { Page::Practice }), 300.0);
                }
                Page::Practice => {
                    mode(p);
                    if m.laro.royale() { step(p, "Squad size", if s.squad <= 1 { "Solo".into() } else { s.squad.to_string() }, Act::Squad(-1), Act::Squad(1)); } else { button(p, &format!("Loadout: {}", KLASE[(s.klase as usize).min(KLASE.len() - 1)].0), Act::Go(Page::Klase), 300.0); }
                    step(p, "Weather", m.sky.map_or("Any".into(), |x| x.name().to_string()), Act::Sky(-1), Act::Sky(1));
                    text(p, "How good are the bots?".into(), 17.0, PAPER);
                    button(p, "Easy", Act::Practice(0.2), 300.0);
                    button(p, "Normal", Act::Practice(0.5), 300.0);
                    button(p, "Hard", Act::Practice(0.85), 300.0);
                    button(p, "Back", Act::Go(Page::Main), 300.0);
                }
                Page::Direct => {
                    text(p, "Type the address of your friend's server.".into(), 15.0, DIM);
                    input(p, "Server address (IP or domain)", Field::Address);
                    if hall.on() { text(p, "Connecting...".into(), 17.0, GOLD) } else { button(p, "Connect", Act::Direct, 300.0) }
                    button(p, "Back", if hall.on() { Act::Hangup } else { Act::Go(Page::Main) }, 300.0);
                }
                Page::Rooms => {
                    text(p, format!("{}      {} online      You are {}", hall.server, hall.online, s.name), 16.0, GOLD);
                    p.spawn(Node { column_gap: px(10), align_items: AlignItems::End, ..default() }).with_children(|p| {
                        input(p, "Have a code? Private room", Field::Code);
                        button(p, "Enter", Act::ByCode, 110.0);
                    });
                    p.spawn(Node { margin: UiRect::vertical(px(8)), flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }).with_children(|p| {
                        text(p, "PUBLIC ROOMS".into(), 13.0, DIM);
                        if hall.rooms.is_empty() {
                            text(p, "No public rooms yet. Create one!".into(), 16.0, PAPER);
                        }
                        for x in hall.rooms.iter().take(8) {
                            let how = match x.phase { Phase::Lobby => "waiting".to_string(), Phase::Ended(_) => "ending".into(), _ => format!("playing, {} alive", x.alive) };
                            button(p, &format!("{}   {}/{}   {}   {} bots   {how}", x.name, x.players, x.max, if !x.laro.royale() { x.laro.name().to_string() } else if x.squad <= 1 { "Battle Royale, solo".into() } else { format!("Battle Royale, squads of {}", x.squad) }, x.bots), Act::EnterRoom(x.id), 540.0);
                        }
                        if hall.rooms.len() > 8 {
                            text(p, format!("and {} more", hall.rooms.len() - 8), 14.0, DIM);
                        }
                    });
                    p.spawn(Node { column_gap: px(8), ..default() }).with_children(|p| {
                        button(p, "Create a room", Act::Go(Page::Create), 180.0);
                        button(p, "Leave the server", Act::Hangup, 160.0);
                        button(p, "Menu", Act::Go(Page::Main), 90.0);
                    });
                }
                Page::Create => {
                    input(p, "Room name", Field::Room);
                    mode(p);
                    button(p, if m.private { "PRIVATE: only with a code" } else { "PUBLIC: anyone can join" }, Act::Private, 300.0);
                    step(p, "Max players", m.seats.to_string(), Act::Seats(-2), Act::Seats(2));
                    if m.laro.royale() { step(p, "Squad size", if s.squad <= 1 { "Solo".into() } else { s.squad.to_string() }, Act::Squad(-1), Act::Squad(1)); }
                    step(p, "Fill with bots", if m.bots == 0 { "No bots".into() } else { m.bots.to_string() }, Act::Bots(-5), Act::Bots(5));
                    step(p, "Bot skill", match m.skill { 0..=30 => "Easy", 31..=65 => "Normal", _ => "Hard" }.into(), Act::Skill(-30), Act::Skill(30));
                    step(p, "Weather", m.sky.map_or("Any".into(), |x| x.name().to_string()), Act::Sky(-1), Act::Sky(1));
                    text(p, if m.private { "You start the match (Esc or P)." } else { "The match starts by itself after 60 seconds." }.into(), 13.0, DIM);
                    button(p, "Create the room", Act::NewRoom, 300.0);
                    button(p, "Back", Act::Go(Page::Rooms), 300.0);
                }
                Page::Online => {
                    input(p, "Master server", Field::Master);
                    if let Some(a) = &m.account {
                        text(p, format!("{}   {}   {} EXP", a.username, a.rank, a.exp), 18.0, GOLD);
                    } else {
                        p.spawn(Node { column_gap: px(10), ..default() }).with_children(|p| { input(p, "Username", Field::User); });
                        input(p, "Password", Field::Pass);
                        p.spawn(Node { column_gap: px(8), ..default() }).with_children(|p| {
                            button(p, "Login", Act::Login, 110.0);
                            button(p, "Create account", Act::Register, 180.0);
                        });
                    }
                    p.spawn(Node { margin: UiRect::top(px(12)), flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }).with_children(|p| {
                        if m.servers.is_empty() {
                            text(p, if m.busy { "Looking for servers...".into() } else { "No servers online right now.".into() }, 16.0, DIM);
                        }
                        for x in m.servers.iter().take(8) {
                            button(p, &format!("{}{}   {}/{}   ({} bots)", if x.official { "[OFFICIAL] " } else { "" }, x.name, x.players, x.max_players, x.bots), Act::JoinServer(x.id), 520.0);
                        }
                    });
                    p.spawn(Node { column_gap: px(8), margin: UiRect::top(px(8)), ..default() }).with_children(|p| {
                        button(p, "Refresh", Act::Refresh, 110.0);
                        if m.account.is_some() { button(p, "Logout", Act::Logout, 110.0); }
                        button(p, "Back", Act::Go(Page::Main), 110.0);
                    });
                }
                Page::Effects => {
                    text(p, "Turn each effect ON or OFF. If the game is slow, turn off the starred ones first.".into(), 14.0, DIM);
                    let mut f = s.fx;
                    for (i, n) in Effects::NAMES.iter().enumerate() {
                        let on = *f.at(i);
                        let heavy = matches!(i, 0 | 1 | 3 | 5);
                        button(p, &format!("{n}{}:  {}", if heavy { " *" } else { "" }, if on { "ON" } else { "OFF" }), Act::Effect(i as u8), 300.0);
                    }
                    text(p, format!("Current level: {:?}. Changing Graphics resets these to that level's defaults.", s.quality), 13.0, DIM);
                    button(p, "Back", Act::Go(Page::Settings), 300.0);
                }
                Page::Settings => {
                    step(p, "Sensitivity", format!("{:.1}", s.sensitivity), Act::Sens(-0.1), Act::Sens(0.1));
                    step(p, "Volume", format!("{:.0}%", s.volume * 100.0), Act::Vol(-0.1), Act::Vol(0.1));
                    step(p, "FOV", format!("{:.0}", s.fov), Act::Fov(-5.0), Act::Fov(5.0));
                    button(p, &format!("Graphics: {:?}", s.quality), Act::Qual, 300.0);
                    button(p, &format!("Effects: {} of {} on", { let mut f = s.fx; (0..Effects::NAMES.len()).filter(|i| *f.at(*i)).count() }, Effects::NAMES.len()), Act::Go(Page::Effects), 300.0);
                    button(p, if s.third { "Camera: 3rd person (B)" } else { "Camera: 1st person (B)" }, Act::Third, 300.0);
                    step(p, "Render scale", format!("{:.0}%", s.render * 100.0), Act::Render(-0.05), Act::Render(0.05));
                    button(p, &if s.fps == 0 { "FPS: unlimited".into() } else { format!("FPS: up to {}", s.fps) }, Act::Fps, 300.0);
                    button(p, match s.voice { Voice::Off => "Voice: OFF", Voice::Push => "Voice: hold V", Voice::Open => "Voice: open mic" }, Act::Voice, 300.0);
                    step(p, "Voice volume", format!("{:.0}%", s.voice_vol * 100.0), Act::VoiceVol(-0.1), Act::VoiceVol(0.1));
                    button(p, if s.autoloot { "Auto pickup: ON" } else { "Auto pickup: OFF" }, Act::Loot, 300.0);
                    button(p, if s.fullscreen { "Fullscreen: ON" } else { "Fullscreen: OFF" }, Act::Full, 300.0);
                    button(p, "Back", Act::Go(Page::Main), 300.0);
                }
            }
            if !notice.0.is_empty() {
                p.spawn(Node { margin: UiRect::top(px(10)), ..default() }).with_children(|p| text(p, notice.0.clone(), 16.0, RED));
            }
        });
        if !playing || matches!(m.page, Page::Main) {
            crate::update::card(r, &up, &lib);
        }
    });
}

#[derive(Component)]
pub struct Cover;
/// Takip habang naglo-load ang mapa at kino-compile ng GPU ang mga shader.
pub fn cover(mut commands: Commands, lib: Res<Library>, kits: Res<Kits>, q: Query<(Entity, &Children), With<Cover>>, mut texts: Query<&mut Text>, mut left: Local<Option<f32>>, mut held: Local<f32>, time: Res<Time<Real>>, demo: Option<Res<crate::demo::Demo>>, photo: Option<Res<crate::demo::Photo>>) {
    if demo.is_some() || photo.is_some() || left.is_some_and(|t| t <= 0.0) {
        return;
    }
    let t = left.get_or_insert(3.0);
    if q.is_empty() {
        commands.spawn((Cover, GlobalZIndex(50), Node { width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: px(10), ..abs() }, BackgroundColor(Color::srgb(0.035, 0.04, 0.038)))).with_children(|p| {
            p.spawn((Text::new("KAMPILAN"), lib.title(84.0), TextColor(PAPER)));
            p.spawn((Text::new(""), lib.text(18.0), TextColor(DIM)));
        });
        return;
    }
    let ((a, b), (l, n)) = (lib.progress(), kits.left());
    let (done, all) = (a + n - l, b + n);
    if done == all && !lib.loading() && kits.ready() {
        // hanggang tapos ang mga shader ng driver (hindi lalampas ng 25 segundo)
        *held += time.delta_secs();
        if crate::ganda::compiling() == 0 || *held > 25.0 || *t > 1.0 {
            *t -= time.delta_secs().min(0.1);
        }
    }
    let Ok((e, kids)) = q.single() else { return };
    if *t <= 0.0 {
        commands.entity(e).despawn();
    } else if let Some(mut x) = kids.get(1).and_then(|k| texts.get_mut(*k).ok()) {
        x.0 = if done < all { format!("Loading  {}%", done * 100 / all.max(1)) } else { "Preparing the island...".into() };
    }
}
